// SPDX-License-Identifier: MIT
//! Bounded pinch-defect repair for decimated meshes (Phase 3.7).
//!
//! meshopt's topology-preserving decimator can leave a small number of
//! non-manifold artifacts on organic meshes (upstream meshoptimizer #699):
//! opposite-winding duplicate faces, degree-4 winding-balanced pinch edges
//! (two sheets sharing an edge) and non-manifold vertices (multiple fans).
//! This module performs deterministic surgery without moving visible geometry
//! beyond a bounded, minimal, f32-durable inward offset (see
//! `fettle_geom::split_offset`, 0.25x base `diag * 1e-4` ladder) needed to keep
//! split vertices distinct under exact re-welding:
//!
//! 1. **Surgical dedupe** (`dedupe_duplicate_faces`): group faces by sorted
//!    vertex triple; drop both faces of an opposite-winding pair and all faces
//!    of a group of 3+; keep one face of a same-winding pair.
//! 2. **Zero-area sliver repair**: meshopt's collapse step can leave
//!    combinatorially manifold triangles whose three vertices are collinear
//!    (meshopt output is closed, but `diagnose` masks zero-area faces and then
//!    reports boundary/non-manifold vertices). Dropping them would open real
//!    holes, so valid distinct-index zero-area triangles are nudged: their
//!    remaining vertex is moved by `bbox_diagonal * 1e-4` perpendicular to the
//!    longest edge (volume drift negligible), preserving topology. Repeated-
//!    index/invalid triangles are filtered; hostile leftovers fail honestly.
//! 3. **Fan/sheet split**: for each vertex, partition incident faces into
//!    connected fans across degree-2 edges only. Degree-4 pinch edges do not
//!    connect the two sheets, so both endpoints split consistently; vertices
//!    incident to >1 fan (bowties, pinch endpoints, and folded pinches whose
//!    endpoint pairings disagree) get one copy per extra fan. Copies are
//!    offset toward the fan's interior with the bounded f32-durable ladder
//!    (`SplitOffsetIndex`, 0.25x..8x base `bbox_diagonal * 1e-4`) so binary
//!    STL round-trips cannot merge them back.
//!    Iterates to a fixpoint (bounded passes).
//! 4. **Boundary fill**: remaining boundary loops are closed with a
//!    minimal-area dynamic-programming triangulation in loop winding order
//!    (no projection ambiguity, no degenerate or already-existing chords);
//!    loops larger than 128 vertices or with repeated vertices are left
//!    unfilled and reported honestly via `watertight = false`.
//!
//! 5. **Orphan component pruning** (`drop_orphan_components`, applied by
//!    `simplify_to_target` after the strict guard): decimation/pinch surgery
//!    can leave detached closed fragments (the owlbear output had 27
//!    components: main 837,836 tris plus 26 closed shells). When the output has
//!    more vertex-connected components than the strict input had, keep the N
//!    largest components (N = input component count, deterministic tie-break)
//!    and drop the rest. Intentional multi-shell inputs therefore keep all
//!    their shells; the caller re-runs the strict and volume guards afterward.
//!
//! Limits (`RepairBudget`): passes, splits, fill loops, defect-edge count and
//! wall time are all bounded; exceeding a limit returns an honest
//! `watertight = false` outcome (caller decides whether to reject). No RNG,
//! no unsafe, deterministic for the same input. Callers must still apply the
//! product guards (volume ≤1%, strict watertightness, cleanup fallback).

use fettle_geom::{
    EdgeRec, Mesh, SplitOffsetIndex, boundary_loops, build_edges, diagnose, edge_groups,
    strict_watertight, vertex_components, weld_exact,
};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Bounded work budget for [`repair_pinches`].
#[derive(Clone, Copy, Debug)]
pub struct RepairBudget {
    /// Maximum fan-splitting passes (default 8).
    pub max_passes: usize,
    /// Maximum duplicated vertices across all passes (default 4096).
    pub max_splits: usize,
    /// Maximum boundary loops filled (default 512).
    pub max_fills: usize,
    /// Wall-clock cap in seconds (default 20 s; leaves room in a 60 s simplify).
    pub max_seconds: f64,
    /// Quick-reject threshold on initial non-manifold edges (default 2048);
    /// sloppy decimation outputs with tens of thousands of defects are rejected
    /// rather than interpreted as repairable pinches.
    pub max_defect_edges: usize,
}

impl Default for RepairBudget {
    fn default() -> Self {
        Self {
            max_passes: 8,
            max_splits: 4096,
            max_fills: 512,
            max_seconds: 20.0,
            max_defect_edges: 2048,
        }
    }
}

/// Result of bounded pinch repair surgery.
#[derive(Clone, Debug)]
pub struct PinchRepairOutcome {
    pub mesh: Mesh,
    pub watertight: bool,
    pub splits: usize,
    pub fills: usize,
    pub elapsed_s: f64,
}

fn parity(t: [u32; 3]) -> u8 {
    ((t[0] > t[1]) as u8) ^ ((t[1] > t[2]) as u8) ^ ((t[0] > t[2]) as u8)
}

/// Surgical duplicate-face removal (see module docs), followed by exact weld.
/// Public so callers/tests can inspect the dedupe step on its own.
pub fn dedupe_duplicate_faces(mesh: &Mesh) -> Mesh {
    let mut groups: HashMap<[u32; 3], Vec<usize>> = HashMap::new();
    for (fi, t) in mesh.tris.iter().enumerate() {
        let mut k = *t;
        k.sort_unstable();
        groups.entry(k).or_default().push(fi);
    }
    let mut drop = vec![false; mesh.tris.len()];
    for v in groups.values() {
        if v.len() == 2 {
            if parity(mesh.tris[v[0]]) != parity(mesh.tris[v[1]]) {
                drop[v[0]] = true;
                drop[v[1]] = true;
            } else {
                drop[v[1]] = true;
            }
        } else if v.len() >= 3 {
            for &f in v {
                drop[f] = true;
            }
        }
    }
    let kept: Vec<[u32; 3]> = mesh
        .tris
        .iter()
        .enumerate()
        .filter(|(i, _)| !drop[*i])
        .map(|(_, t)| *t)
        .collect();
    let out = Mesh {
        positions: mesh.positions.clone(),
        tris: kept,
    };
    weld_exact(&out).0
}

fn valid_tri(mesh: &Mesh, t: [u32; 3]) -> bool {
    let n = mesh.positions.len() as u32;
    t[0] != t[1] && t[1] != t[2] && t[0] != t[2] && t[0] < n && t[1] < n && t[2] < n
}

fn fan_inward_dir(mesh: &Mesh, faces: &[u32], v: u32) -> fettle_geom::Vec3 {
    let p = mesh.positions[v as usize];
    let mut sum = fettle_geom::Vec3::ZERO;
    let mut count = 0u32;
    for &f in faces {
        for &x in &mesh.tris[f as usize] {
            if x != v {
                sum += mesh.positions[x as usize];
                count += 1;
            }
        }
    }
    if count == 0 {
        return fettle_geom::Vec3::new(1.0, 1.0, 1.0).normalized();
    }
    let avg = sum / count as f64;
    let d = avg - p;
    if d.length_sq() > 0.0 && d.is_finite() {
        d.normalized()
    } else {
        fettle_geom::Vec3::new(1.0, 1.0, 1.0).normalized()
    }
}

/// All edge records sharing the undirected edge `(a, b)` in a sorted edge
/// table (`build_edges` order). Empty when the edge does not exist.
fn edge_group_for(edges: &[EdgeRec], a: u32, b: u32) -> &[EdgeRec] {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    let key = ((lo as u64) << 32) | hi as u64;
    let start = edges.partition_point(|r| (((r.a as u64) << 32) | r.b as u64) < key);
    if start >= edges.len() {
        return &[];
    }
    let first = edges[start];
    if first.a != lo || first.b != hi {
        return &[];
    }
    let mut end = start + 1;
    while end < edges.len() && edges[end].a == lo && edges[end].b == hi {
        end += 1;
    }
    &edges[start..end]
}

/// Split vertices at winding-balanced non-manifold edges into one vertex copy
/// per edge-connected face fan across edges with exactly two incident faces.
///
/// Unlike bowtie splitting (which connects faces through every shared edge), a
/// degree-4 pinch edge does not join its two sheets, so each endpoint splits
/// into two fans and the shared edge becomes two independent manifold edges.
/// Only endpoints of balanced non-manifold edges (even degree, equal forward
/// and backward windings) are considered; unbalanced fins are left to the
/// fin-removal pass. Copies are offset toward their fan interior with the
/// bounded f32-durable [`fettle_geom::SplitOffsetIndex`] ladder (same as
/// [`repair_pinches`]). Bounded by `max_passes`/`max_splits`;
/// `should_continue` is polled between passes and per candidate vertex; an
/// abort never applies a partial pass. Deterministic; no RNG.
pub fn split_pinch_vertices(
    mesh: &mut Mesh,
    max_passes: usize,
    max_splits: usize,
    should_continue: &dyn Fn() -> bool,
) -> usize {
    if max_passes == 0 || max_splits == 0 {
        return 0;
    }
    let diag = mesh.bbox().diagonal();
    if !diag.is_finite() || diag <= 0.0 {
        return 0;
    }
    let mut total_splits = 0usize;
    for _pass in 0..max_passes {
        if total_splits >= max_splits || !should_continue() {
            break;
        }
        let edges = build_edges(mesh);
        if !should_continue() {
            break;
        }
        let mut candidates: BTreeSet<u32> = BTreeSet::new();
        for g in edge_groups(&edges) {
            if g.len() < 4 || !g.len().is_multiple_of(2) {
                continue;
            }
            let forward = g.iter().filter(|r| r.dir).count();
            if forward * 2 != g.len() {
                continue;
            }
            for r in g {
                candidates.insert(r.a);
                candidates.insert(r.b);
            }
        }
        if candidates.is_empty() {
            break;
        }
        let n_verts = mesh.positions.len();
        let mut vfaces: HashMap<u32, Vec<u32>> = HashMap::with_capacity(candidates.len());
        for (fi, t) in mesh.tris.iter().enumerate() {
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                continue;
            }
            for &v in t {
                if (v as usize) < n_verts && candidates.contains(&v) {
                    vfaces.entry(v).or_default().push(fi as u32);
                }
            }
        }
        let mut split_offsets = SplitOffsetIndex::from_positions(&mesh.positions);
        struct Plan {
            old_v: u32,
            faces: Vec<u32>,
            new_pos: fettle_geom::Vec3,
        }
        let mut plans: Vec<Plan> = Vec::new();
        let mut aborted = false;
        for &v in &candidates {
            if !should_continue() {
                aborted = true;
                break;
            }
            let Some(fs) = vfaces.get(&v) else { continue };
            if fs.len() < 2 {
                continue;
            }
            // vfaces was filled in face order, so fs is sorted for binary_search.
            let mut visited = vec![false; fs.len()];
            let mut comps: Vec<Vec<u32>> = Vec::new();
            for start in 0..fs.len() {
                if visited[start] {
                    continue;
                }
                visited[start] = true;
                let mut q = VecDeque::new();
                q.push_back(start);
                let mut comp: Vec<u32> = Vec::new();
                while let Some(idx) = q.pop_front() {
                    let f = fs[idx];
                    comp.push(f);
                    let t = mesh.tris[f as usize];
                    for s in 0..3 {
                        let a = t[s];
                        let b = t[(s + 1) % 3];
                        if a != v && b != v {
                            continue;
                        }
                        let group = edge_group_for(&edges, a, b);
                        if group.len() != 2 {
                            continue;
                        }
                        let g = if group[0].face == f {
                            group[1].face
                        } else if group[1].face == f {
                            group[0].face
                        } else {
                            continue;
                        };
                        if let Ok(pos) = fs.binary_search(&g)
                            && !visited[pos]
                        {
                            visited[pos] = true;
                            q.push_back(pos);
                        }
                    }
                }
                comp.sort_unstable();
                comps.push(comp);
            }
            if comps.len() <= 1 {
                continue;
            }
            comps.sort_by_key(|c| c[0]);
            for comp in comps.into_iter().skip(1) {
                let dir = fan_inward_dir(mesh, &comp, v);
                let base = mesh.positions[v as usize];
                let Some(new_pos) = split_offsets.place(base, dir, diag) else {
                    aborted = true;
                    break;
                };
                plans.push(Plan {
                    old_v: v,
                    faces: comp,
                    new_pos,
                });
            }
            if aborted {
                break;
            }
        }
        if aborted || plans.is_empty() {
            break;
        }
        if total_splits + plans.len() > max_splits {
            // Refuse a partial split so both endpoint fans stay consistent;
            // the caller's diagnose reports any residual honestly.
            break;
        }
        let mut assignments: Vec<(usize, u32, u32)> = Vec::new();
        for plan in &plans {
            let new_v = mesh.positions.len() as u32;
            mesh.positions.push(plan.new_pos);
            for &f in &plan.faces {
                assignments.push((f as usize, plan.old_v, new_v));
            }
            total_splits += 1;
        }
        for (f, old_v, new_v) in assignments {
            if let Some(t) = mesh.tris.get_mut(f) {
                for slot in t.iter_mut() {
                    if *slot == old_v {
                        *slot = new_v;
                    }
                }
            }
        }
    }
    total_splits
}

/// Minimal-area DP triangulation of a boundary loop. `lp` is ordered in the
/// direction fill triangles must traverse it (as returned by
/// `fettle_geom::boundary_loops`), so every outer boundary edge gets the
/// opposite winding to its existing face. Chords that already exist in the
/// mesh are forbidden. Returns `None` (honest failure) for >128 vertices,
/// repeated loop vertices, or an untriangulable/degenerate loop.
fn triangulate_loop(
    mesh: &Mesh,
    lp: &[u32],
    edges: &HashSet<(u32, u32)>,
    area_min: f64,
) -> Option<Vec<[u32; 3]>> {
    let n = lp.len();
    if !(3..=128).contains(&n) {
        return None;
    }
    let mut seen = HashSet::with_capacity(n);
    for &v in lp {
        if !seen.insert(v) || (v as usize) >= mesh.positions.len() {
            return None;
        }
    }
    let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
    let chord_ok = |i: usize, j: usize| -> bool {
        if j == i + 1 || (i == 0 && j == n - 1) {
            return true;
        }
        !edges.contains(&key(lp[i], lp[j]))
    };
    let mut dp = vec![vec![f64::INFINITY; n]; n];
    let mut split = vec![vec![usize::MAX; n]; n];
    for i in 0..n.saturating_sub(1) {
        dp[i][i + 1] = 0.0;
    }
    for len in 2..n {
        for i in 0..(n - len) {
            let j = i + len;
            if !(i == 0 && j == n - 1) && !chord_ok(i, j) {
                continue;
            }
            for k in (i + 1)..j {
                if !dp[i][k].is_finite() || !dp[k][j].is_finite() {
                    continue;
                }
                if !chord_ok(i, k) || !chord_ok(k, j) {
                    continue;
                }
                let a = lp[i] as usize;
                let b = lp[k] as usize;
                let c = lp[j] as usize;
                if a == b || b == c || a == c {
                    continue;
                }
                let p0 = mesh.positions[a];
                let p1 = mesh.positions[b];
                let p2 = mesh.positions[c];
                let area = (p1 - p0).cross(p2 - p0).length() * 0.5;
                if !area.is_finite() || area <= area_min {
                    continue;
                }
                let cost = dp[i][k] + dp[k][j] + area;
                if cost < dp[i][j] {
                    dp[i][j] = cost;
                    split[i][j] = k;
                }
            }
        }
    }
    if !dp[0][n - 1].is_finite() {
        return None;
    }
    fn rebuild(i: usize, j: usize, split: &[Vec<usize>], lp: &[u32], out: &mut Vec<[u32; 3]>) {
        if j <= i + 1 {
            return;
        }
        let k = split[i][j];
        if k == usize::MAX {
            return;
        }
        out.push([lp[i], lp[k], lp[j]]);
        rebuild(i, k, split, lp, out);
        rebuild(k, j, split, lp, out);
    }
    let mut out = Vec::new();
    rebuild(0, n - 1, &split, lp, &mut out);
    if out.is_empty() { None } else { Some(out) }
}

/// Nudge valid distinct-index zero-area triangles off their line so they
/// become genuinely non-degenerate without changing combinatorial topology.
/// Returns the number of vertex nudges applied (bounded passes).
fn repair_zero_area_triangles(mesh: &mut Mesh, diag: f64) -> usize {
    let area_eps = diag * diag * 1e-12;
    let target_area = area_eps * 8.0;
    let base_disp = diag * 1e-4;
    let mut moves = 0usize;
    for pass in 0..6 {
        let mut any = false;
        for fi in 0..mesh.tris.len() {
            let t = mesh.tris[fi];
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                continue;
            }
            let n = mesh.positions.len() as u32;
            if t[0] >= n || t[1] >= n || t[2] >= n {
                continue;
            }
            let area = mesh.triangle_area(t);
            if area.is_finite() && area > area_eps {
                continue;
            }
            // Pick the longest edge and move the opposite vertex perpendicular
            // to it; any perpendicular displacement guarantees positive area.
            let pairs = [(t[0], t[1], t[2]), (t[1], t[2], t[0]), (t[2], t[0], t[1])];
            let mut best = pairs[0];
            let mut best_len = -1.0f64;
            for (i, (a, b, _)) in pairs.iter().enumerate() {
                let l = (mesh.positions[*b as usize] - mesh.positions[*a as usize]).length_sq();
                if l.is_finite() && l > best_len {
                    best_len = l;
                    best = pairs[i];
                }
            }
            let pa = mesh.positions[best.0 as usize];
            let pb = mesh.positions[best.1 as usize];
            let pc = mesh.positions[best.2 as usize];
            let line = pb - pa;
            let len = line.length();
            if !(len > 0.0 && len.is_finite()) {
                // Coincident distinct indices (shouldn't happen after weld):
                // move the third vertex along a fixed axis by a tiny amount.
                let newp = pc + fettle_geom::Vec3::new(base_disp, 0.0, 0.0);
                if newp.is_finite() {
                    mesh.positions[best.2 as usize] = newp;
                    moves += 1;
                    any = true;
                }
                continue;
            }
            let dir_line = line / len;
            let helper = if dir_line.x.abs() < 0.9 {
                fettle_geom::Vec3::new(1.0, 0.0, 0.0)
            } else {
                fettle_geom::Vec3::new(0.0, 1.0, 0.0)
            };
            let perp = dir_line.cross(helper).normalized();
            let need = (2.0 * target_area / len).max(base_disp);
            let scale = 1.0 + 0.17 * (pass as f64) + 0.013 * (moves % 7) as f64;
            let newp = pc + perp * (need * scale);
            if newp.is_finite() {
                mesh.positions[best.2 as usize] = newp;
                moves += 1;
                any = true;
            }
        }
        if !any {
            break;
        }
        let remaining = mesh.tris.iter().any(|t| {
            let n = mesh.positions.len() as u32;
            t[0] != t[1]
                && t[1] != t[2]
                && t[0] != t[2]
                && t[0] < n
                && t[1] < n
                && t[2] < n
                && mesh.triangle_area(*t) <= area_eps
        });
        if !remaining {
            break;
        }
    }
    moves
}

/// Bounded, deterministic pinch repair (see module docs). Returns an honest
/// outcome; never panics on hostile indices/geometry (invalid triangles are
/// filtered before surgery).
pub fn repair_pinches(mesh: &Mesh, budget: &RepairBudget) -> PinchRepairOutcome {
    let cancel = AtomicBool::new(false);
    let no_progress = |_: f64| {};
    repair_pinches_with_control(mesh, budget, &no_progress, &cancel).unwrap_or_else(|| {
        PinchRepairOutcome {
            mesh: mesh.clone(),
            watertight: false,
            splits: 0,
            fills: 0,
            elapsed_s: 0.0,
        }
    })
}

/// Same as [`repair_pinches`] with optional progress/cancel hooks for worker
/// paths. Returns `None` only when `cancel` flips (no partial result escapes);
/// budget exhaustion returns `Some(outcome)` with `watertight = false`.
/// `progress` is monotonically non-decreasing in 0.0..=1.0, ending at 1.0 only
/// when the returned mesh is strict watertight.
pub fn repair_pinches_with_control(
    mesh: &Mesh,
    budget: &RepairBudget,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Option<PinchRepairOutcome> {
    let t0 = Instant::now();
    progress(0.0);
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    let mut last_p = 0.0f64;
    let mut tick = |p: f64| {
        let p = p.clamp(0.0, 0.999);
        if p > last_p {
            last_p = p;
            progress(p);
        }
    };
    let fail = |mesh: Mesh, splits: usize, fills: usize| {
        Some(PinchRepairOutcome {
            mesh,
            watertight: false,
            splits,
            fills,
            elapsed_s: t0.elapsed().as_secs_f64(),
        })
    };

    // Step 1+2: surgical dedupe, invalid-triangle filter, zero-area sliver
    // repair (nudge rather than drop so closed topology stays closed).
    let mut mesh = dedupe_duplicate_faces(mesh);
    let diag0 = mesh.bbox().diagonal().max(1e-9);
    let old_tris = std::mem::take(&mut mesh.tris);
    mesh.tris = old_tris
        .into_iter()
        .filter(|t| valid_tri(&mesh, *t))
        .collect();
    let _nudges = repair_zero_area_triangles(&mut mesh, diag0);
    let mut splits = 0usize;
    let mut fills = 0usize;

    for pass in 0..budget.max_passes {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        if t0.elapsed().as_secs_f64() > budget.max_seconds || splits >= budget.max_splits {
            return fail(mesh, splits, fills);
        }
        let n_verts = mesh.positions.len();
        let n_tris = mesh.tris.len();
        if n_verts == 0 || n_tris == 0 {
            break;
        }
        let mut emap: HashMap<(u32, u32), Vec<u32>> = HashMap::with_capacity((n_tris * 3) / 2 + 1);
        for (fi, t) in mesh.tris.iter().enumerate() {
            if !valid_tri(&mesh, *t) {
                continue;
            }
            for s in 0..3 {
                let a = t[s];
                let b = t[(s + 1) % 3];
                let key = (a.min(b), a.max(b));
                emap.entry(key).or_default().push(fi as u32);
            }
        }
        if pass == 0 {
            let nm_count = emap.values().filter(|v| v.len() > 2).count();
            if nm_count > budget.max_defect_edges {
                return fail(mesh, splits, fills);
            }
        }
        let mut vfaces: Vec<Vec<u32>> = vec![Vec::new(); n_verts];
        for (fi, t) in mesh.tris.iter().enumerate() {
            if !valid_tri(&mesh, *t) {
                continue;
            }
            for &v in t {
                vfaces[v as usize].push(fi as u32);
            }
        }
        struct Plan {
            old_v: u32,
            faces: Vec<u32>,
            new_pos: fettle_geom::Vec3,
        }
        let mut plans: Vec<Plan> = Vec::new();
        let mut split_offsets = SplitOffsetIndex::from_positions(&mesh.positions);
        for v in 0..n_verts as u32 {
            let fs = &vfaces[v as usize];
            if fs.len() < 2 {
                continue;
            }
            let mut visited = vec![false; fs.len()];
            let mut comps: Vec<Vec<u32>> = Vec::new();
            for start in 0..fs.len() {
                if visited[start] {
                    continue;
                }
                visited[start] = true;
                let mut q = VecDeque::new();
                q.push_back(start);
                let mut comp: Vec<u32> = Vec::new();
                while let Some(idx) = q.pop_front() {
                    let f = fs[idx];
                    comp.push(f);
                    let t = mesh.tris[f as usize];
                    for s in 0..3 {
                        let a = t[s];
                        let b = t[(s + 1) % 3];
                        if a != v && b != v {
                            continue;
                        }
                        let key = (a.min(b), a.max(b));
                        let Some(list) = emap.get(&key) else { continue };
                        if list.len() != 2 {
                            continue;
                        }
                        let g = if list[0] == f {
                            list[1]
                        } else if list[1] == f {
                            list[0]
                        } else {
                            continue;
                        };
                        if let Ok(pos) = fs.binary_search(&g)
                            && !visited[pos]
                        {
                            visited[pos] = true;
                            q.push_back(pos);
                        }
                    }
                }
                comp.sort_unstable();
                comps.push(comp);
            }
            if comps.len() <= 1 {
                continue;
            }
            comps.sort_by_key(|c| c[0]);
            for comp in comps.into_iter().skip(1) {
                let dir = fan_inward_dir(&mesh, &comp, v);
                let base = mesh.positions[v as usize];
                let Some(new_pos) = split_offsets.place(base, dir, diag0) else {
                    return fail(mesh, splits, fills);
                };
                plans.push(Plan {
                    old_v: v,
                    faces: comp,
                    new_pos,
                });
            }
        }
        if plans.is_empty() {
            break;
        }
        if splits + plans.len() > budget.max_splits {
            return fail(mesh, splits, fills);
        }
        let mut assignments: Vec<(usize, u32, u32)> = Vec::new();
        for plan in &plans {
            let new_v = mesh.positions.len() as u32;
            mesh.positions.push(plan.new_pos);
            for &f in &plan.faces {
                assignments.push((f as usize, plan.old_v, new_v));
            }
            splits += 1;
        }
        for (f, old_v, new_v) in assignments {
            for slot in &mut mesh.tris[f] {
                if *slot == old_v {
                    *slot = new_v;
                }
            }
        }
        tick(if budget.max_passes > 0 {
            (pass + 1) as f64 / (budget.max_passes as f64 + 1.0) * 0.75
        } else {
            0.0
        });
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }

    // Re-weld -> new offset copies survive; unreferenced vertices drop.
    mesh = weld_exact(&mesh).0;
    let loops = boundary_loops(&mesh);
    if loops.len() > budget.max_fills {
        return fail(mesh, splits, fills);
    }
    if !loops.is_empty() {
        let diag = mesh.bbox().diagonal().max(1e-9);
        let area_min = diag * diag * 1e-11;
        let mut edges: HashSet<(u32, u32)> = HashSet::new();
        for t in &mesh.tris {
            for s in 0..3 {
                let a = t[s];
                let b = t[(s + 1) % 3];
                edges.insert((a.min(b), a.max(b)));
            }
        }
        let total_loops = loops.len().max(1) as f64;
        for (i, lp) in loops.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            if t0.elapsed().as_secs_f64() > budget.max_seconds {
                return fail(mesh, splits, fills);
            }
            if let Some(tris) = triangulate_loop(&mesh, lp, &edges, area_min) {
                for t in tris {
                    for s in 0..3 {
                        let a = t[s];
                        let b = t[(s + 1) % 3];
                        edges.insert((a.min(b), a.max(b)));
                    }
                    mesh.tris.push(t);
                }
                fills += 1;
            }
            tick(0.75 + 0.2 * ((i + 1) as f64 / total_loops));
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    if fills > 0 {
        // Filled pinch loops are triangulated combinatorially in loop order;
        // still re-propagate winding so a patch can never leave conflicting
        // edges for downstream strict checks.
        let _ = fettle_geom::orient_consistent(&mut mesh);
    }
    mesh = weld_exact(&mesh).0;
    let d = diagnose(&mesh);
    let watertight = strict_watertight(&d);
    if watertight {
        progress(1.0);
    }
    Some(PinchRepairOutcome {
        mesh,
        watertight,
        splits,
        fills,
        elapsed_s: t0.elapsed().as_secs_f64(),
    })
}

/// Drop detached orphan components when decimation/repair fragmented the
/// output beyond the input's component count.
///
/// Keeps the `expected_components` largest vertex-connected components
/// (deterministic tie-break: component triangle count desc, lowest face index,
/// component id) and removes all others; output vertices are re-welded to drop
/// unreferenced positions. When the mesh already has at most
/// `expected_components` components this is a no-op (returns a clone and zero
/// drops), preserving intentional multi-shell inputs. Returns
/// `(mesh, dropped_components, dropped_triangles)`.
pub fn drop_orphan_components(mesh: &Mesh, expected_components: usize) -> (Mesh, usize, usize) {
    let keep = expected_components.max(1);
    let (ncomp, comp_of) = vertex_components(mesh);
    if ncomp <= keep {
        return (mesh.clone(), 0, 0);
    }
    let mut sizes = vec![0usize; ncomp];
    let mut min_face = vec![usize::MAX; ncomp];
    for (fi, &c) in comp_of.iter().enumerate() {
        if c != u32::MAX && fi < mesh.tris.len() {
            sizes[c as usize] += 1;
            if fi < min_face[c as usize] {
                min_face[c as usize] = fi;
            }
        }
    }
    let mut ids: Vec<(u32, usize, usize)> = (0..ncomp as u32)
        .map(|c| (c, sizes[c as usize], min_face[c as usize]))
        .collect();
    ids.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    let keep_set: HashSet<u32> = ids.iter().take(keep).map(|x| x.0).collect();
    let mut kept: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
    let mut dropped_tris = 0usize;
    for (fi, t) in mesh.tris.iter().enumerate() {
        let c = comp_of.get(fi).copied().unwrap_or(u32::MAX);
        if c != u32::MAX && keep_set.contains(&c) {
            kept.push(*t);
        } else {
            dropped_tris += 1;
        }
    }
    let dropped_components = ids.len().saturating_sub(keep);
    let raw = Mesh {
        positions: mesh.positions.clone(),
        tris: kept,
    };
    (weld_exact(&raw).0, dropped_components, dropped_tris)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::{Vec3, shapes::box_mesh};

    fn volume_drift_pct(a: &Mesh, b: &Mesh) -> f64 {
        let va = a.signed_volume();
        let vb = b.signed_volume();
        ((vb - va).abs() / va.abs().max(1e-12)) * 100.0
    }

    fn oriented_tetra(u: Vec3, v: Vec3, a: Vec3, b: Vec3) -> Vec<[u32; 3]> {
        // Temporary local mesh to normalize winding to positive volume.
        let pts = [u, v, a, b];
        let mut tris = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let vol = |tris: &[[u32; 3]]| -> f64 {
            tris.iter()
                .map(|t| pts[t[0] as usize].dot(pts[t[1] as usize].cross(pts[t[2] as usize])) / 6.0)
                .sum()
        };
        if vol(&tris) < 0.0 {
            for t in &mut tris {
                t.swap(1, 2);
            }
        }
        tris
    }

    fn two_tetra_pinch() -> Mesh {
        // Two closed tetrahedra sharing edge (0,1) -> one degree-4 pinch edge,
        // 2 forward + 2 backward faces.
        let positions = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.25, 0.0),
            Vec3::new(0.0, 0.0, 0.25),
            Vec3::new(0.0, -0.25, 0.0),
            Vec3::new(0.0, 0.0, -0.25),
        ];
        let mut tris = oriented_tetra(positions[0], positions[1], positions[2], positions[3]);
        for t in oriented_tetra(positions[0], positions[1], positions[4], positions[5]) {
            tris.push(t.map(|i| match i {
                2 => 4,
                3 => 5,
                other => other,
            }));
        }
        weld_exact(&Mesh { positions, tris }).0
    }

    #[test]
    fn two_sheets_sharing_edge_are_split_to_strict_watertight() {
        let mesh = two_tetra_pinch();
        let d = diagnose(&mesh);
        assert!(
            d.non_manifold_edges >= 1,
            "fixture must contain a pinch edge: {d:?}"
        );
        let out = repair_pinches(&mesh, &RepairBudget::default());
        assert!(
            out.watertight,
            "repaired outcome must be watertight: {out:?}"
        );
        assert!(
            out.splits >= 2,
            "expected both edge endpoints split, got {}",
            out.splits
        );
        assert!(strict_watertight(&diagnose(&out.mesh)));
        let drift = volume_drift_pct(&mesh, &out.mesh);
        assert!(drift <= 0.1, "repair volume drift {drift:.4}% > 0.1%");
        // Deterministic: running again produces identical topology/positions.
        let out2 = repair_pinches(&mesh, &RepairBudget::default());
        assert_eq!(out.mesh.tris, out2.mesh.tris);
        assert_eq!(out.mesh.positions, out2.mesh.positions);
    }

    #[test]
    fn split_pinch_vertices_separates_pinch_endpoints() {
        let mut mesh = two_tetra_pinch();
        let splits = split_pinch_vertices(&mut mesh, 8, 4096, &|| true);
        assert!(splits >= 2, "expected both endpoints split, got {splits}");
        let d = diagnose(&mesh);
        assert!(
            strict_watertight(&d),
            "pinch split must leave a strict manifold: {d:?}"
        );
        assert_eq!(d.non_manifold_edges, 0);
        assert_eq!(d.boundary_edges, 0);
        // Aborting before work never mutates the mesh.
        let mut untouched = two_tetra_pinch();
        assert_eq!(split_pinch_vertices(&mut untouched, 8, 4096, &|| false), 0);
        assert_eq!(untouched.tris, two_tetra_pinch().tris);
    }

    #[test]
    fn pinch_offsets_are_bounded_and_stl_durable() {
        let mut mesh = two_tetra_pinch();
        let diag = mesh.bbox().diagonal();
        let old_len = mesh.positions.len();
        let splits = split_pinch_vertices(&mut mesh, 8, 4096, &|| true);
        assert!(splits >= 2, "expected endpoint splits, got {splits}");
        assert_eq!(mesh.positions.len(), old_len + splits);
        for p in &mesh.positions[old_len..] {
            let nearest = mesh.positions[..old_len]
                .iter()
                .min_by(|a, b| (**a - *p).length_sq().total_cmp(&(**b - *p).length_sq()))
                .copied()
                .unwrap();
            let len = (*p - nearest).length();
            assert!(len > 0.0, "pinch copy must move");
            assert!(
                len <= diag * 1e-4 * 0.26,
                "pinch offset {len} must be bounded near 0.25x base eps"
            );
            assert_ne!(
                fettle_geom::split_offset::f32_key(*p),
                fettle_geom::split_offset::f32_key(nearest),
                "pinch offset must survive binary-STL f32 rounding"
            );
        }
        let bytes = fettle_io::stl::write_binary(&mesh);
        let (reread, _) = fettle_io::stl::read_ex(&bytes).unwrap();
        let (welded, _) = weld_exact(&reread);
        let d = diagnose(&welded);
        assert_eq!(d.non_manifold_edges, 0, "pinch split re-welded: {d:?}");
        assert!(strict_watertight(&d), "{d:?}");
    }

    #[test]
    fn boundary_hole_is_filled_with_consistent_winding() {
        let mut mesh = box_mesh(Vec3::ZERO, Vec3::new(10.0, 10.0, 10.0));
        mesh.tris.remove(0);
        let d0 = diagnose(&mesh);
        assert!(d0.boundary_edges >= 3 && !strict_watertight(&d0));
        let out = repair_pinches(&mesh, &RepairBudget::default());
        assert!(
            out.watertight,
            "outcome={out:?} diag={:?}",
            diagnose(&out.mesh)
        );
        assert!(out.fills >= 1, "expected a filled loop");
        assert!(strict_watertight(&diagnose(&out.mesh)));
        assert_eq!(out.mesh.tris.len(), 12);
        assert!(volume_drift_pct(&mesh, &out.mesh) < 1e-6);
    }

    #[test]
    fn flap_pair_is_deduped_and_hole_refilled() {
        let mut mesh = box_mesh(Vec3::ZERO, Vec3::new(10.0, 10.0, 10.0));
        // Add an opposite-winding copy (two-sided flap) of face 0.
        let f = mesh.tris[0];
        mesh.tris.push([f[0], f[2], f[1]]);
        let deduped = dedupe_duplicate_faces(&mesh);
        assert_eq!(deduped.tris.len(), 11, "opposite pair must drop both faces");
        let d0 = diagnose(&deduped);
        assert!(!strict_watertight(&d0), "dropping the pair opens a hole");
        let out = repair_pinches(&mesh, &RepairBudget::default());
        assert!(out.watertight, "flap pair must be repaired: {out:?}");
        assert!(out.fills >= 1);
        assert!(strict_watertight(&diagnose(&out.mesh)));
        assert_eq!(out.mesh.tris.len(), 12);
        assert!(volume_drift_pct(&mesh, &out.mesh) < 1e-6);
    }

    #[test]
    fn hostile_inputs_and_tiny_budgets_do_not_panic() {
        let empty = Mesh {
            positions: Vec::new(),
            tris: Vec::new(),
        };
        let out = repair_pinches(&empty, &RepairBudget::default());
        assert!(!out.watertight);
        let bad = Mesh {
            positions: vec![Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0)],
            tris: vec![[0, 1, 999_999], [0, 0, 1]],
        };
        let out = repair_pinches(&bad, &RepairBudget::default());
        assert!(!out.watertight);
        let mut nan = two_tetra_pinch();
        nan.positions[0].x = f64::NAN;
        let out = repair_pinches(&nan, &RepairBudget::default());
        assert!(!out.watertight);
        let tiny = RepairBudget {
            max_defect_edges: 0,
            ..RepairBudget::default()
        };
        let out = repair_pinches(&two_tetra_pinch(), &tiny);
        assert!(!out.watertight, "defect-edge cap must reject pinch budget");
        assert_eq!(out.splits, 0);
    }
    #[test]
    fn fragmented_output_drops_orphan_components_to_input_count() {
        let main = box_mesh(Vec3::ZERO, Vec3::new(10.0, 10.0, 10.0)); // 12 tris
        let mut positions = main.positions.clone();
        let mut tris = main.tris.clone();
        // Tiny detached closed tetra (4 tris) = fragment.
        let base = positions.len() as u32;
        positions.extend([
            Vec3::new(50.0, 0.0, 0.0),
            Vec3::new(51.0, 0.0, 0.0),
            Vec3::new(50.0, 1.0, 0.0),
            Vec3::new(50.0, 0.0, 1.0),
        ]);
        for t in oriented_tetra(
            Vec3::new(50.0, 0.0, 0.0),
            Vec3::new(51.0, 0.0, 0.0),
            Vec3::new(50.0, 1.0, 0.0),
            Vec3::new(50.0, 0.0, 1.0),
        ) {
            tris.push([base + t[0], base + t[1], base + t[2]]);
        }
        let fragmented = Mesh { positions, tris };
        let (n, _) = vertex_components(&fragmented);
        assert_eq!(n, 2, "fixture must have main + 1 detached fragment");
        let (cleaned, dropped_comps, dropped_tris) = drop_orphan_components(&fragmented, 1);
        assert_eq!(dropped_comps, 1);
        assert_eq!(dropped_tris, 4);
        let (n2, _) = vertex_components(&cleaned);
        assert_eq!(n2, 1, "fragment must be dropped");
        assert_eq!(cleaned.tris.len(), 12);
        assert!(strict_watertight(&diagnose(&cleaned)));
        let v_main = main.signed_volume();
        let v_clean = cleaned.signed_volume();
        assert!((v_clean - v_main).abs() < 1e-9, "main volume preserved");
        // Deterministic + no-op when already at/below expected count.
        let (again, dc2, dt2) = drop_orphan_components(&cleaned, 1);
        assert_eq!((dc2, dt2), (0, 0));
        assert_eq!(again.tris, cleaned.tris);
        assert_eq!(again.positions, cleaned.positions);
    }

    #[test]
    fn intentional_multi_shell_components_are_preserved() {
        // Four equally sized separated boxes = 4 intentional shells.
        let mut positions = Vec::new();
        let mut tris = Vec::new();
        for i in 0..4u32 {
            let ox = i as f64 * 30.0;
            let m = box_mesh(Vec3::new(ox, 0.0, 0.0), Vec3::new(10.0, 10.0, 10.0));
            let base = positions.len() as u32;
            positions.extend(m.positions);
            for t in m.tris {
                tris.push([base + t[0], base + t[1], base + t[2]]);
            }
        }
        let multi = Mesh { positions, tris };
        let (n, _) = vertex_components(&multi);
        assert_eq!(n, 4);
        let (kept, dropped, dropped_tris) = drop_orphan_components(&multi, 4);
        assert_eq!((dropped, dropped_tris), (0, 0));
        let (n2, _) = vertex_components(&kept);
        assert_eq!(
            n2, 4,
            "intentional multi-shell input must stay 4 components"
        );
        assert_eq!(kept.tris.len(), 48);
        // With one extra tiny fragment and expected=4, only the fragment drops.
        let base = multi.positions.len() as u32;
        let mut p5 = multi.positions.clone();
        let mut t5 = multi.tris.clone();
        p5.extend([
            Vec3::new(200.0, 0.0, 0.0),
            Vec3::new(201.0, 0.0, 0.0),
            Vec3::new(200.0, 1.0, 0.0),
            Vec3::new(200.0, 0.0, 1.0),
        ]);
        for t in oriented_tetra(
            Vec3::new(200.0, 0.0, 0.0),
            Vec3::new(201.0, 0.0, 0.0),
            Vec3::new(200.0, 1.0, 0.0),
            Vec3::new(200.0, 0.0, 1.0),
        ) {
            t5.push([base + t[0], base + t[1], base + t[2]]);
        }
        let fragmented = Mesh {
            positions: p5,
            tris: t5,
        };
        let (cleaned, dropped, dropped_tris) = drop_orphan_components(&fragmented, 4);
        assert_eq!((dropped, dropped_tris), (1, 4));
        let (n3, _) = vertex_components(&cleaned);
        assert_eq!(n3, 4);
        assert!(strict_watertight(&diagnose(&cleaned)));
    }
}
