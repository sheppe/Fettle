// SPDX-License-Identifier: MIT
//! Orientation and connected-component analysis.
//!
//! `orient_consistent` propagates a consistent winding across manifold edge
//! adjacency using BFS parity, so no two faces traverse a shared edge in the
//! same direction. `normalize_shell_orientation` uses negative-root nesting
//! parity (D-F13-8): a closed negative-volume shell at odd nesting depth is a
//! legitimate cavity; one at even depth is inverted and gets flipped;
//! positive-volume shells are never flipped or counted inverted.
//!
//! `face_components_masked` finds face connected components via shared edges
//! with a union-find.

use crate::edge::{EdgeRec, build_edges, build_edges_masked, edge_groups};
use crate::mesh::{Aabb, Mesh};
use crate::vec::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct OrientStats {
    pub faces_flipped: usize,
    pub contradictions: usize,
    pub visited: usize,
}

/// Make winding consistent across shared edges (ignores volume sign).
pub fn orient_consistent(mesh: &mut Mesh) -> OrientStats {
    let n = mesh.tris.len();
    if n == 0 {
        return OrientStats::default();
    }
    let edges = build_edges_masked(mesh, None);
    // Collect manifold adjacency pairs (exactly two distinct faces).
    let mut deg = vec![0u32; n];
    let mut pairs: Vec<(u32, u32, bool)> = Vec::new();
    for g in edge_groups(&edges) {
        if g.len() == 2 && g[0].face != g[1].face {
            let same_dir = g[0].dir == g[1].dir;
            pairs.push((g[0].face, g[1].face, same_dir));
            deg[g[0].face as usize] += 1;
            deg[g[1].face as usize] += 1;
        }
    }
    // CSR adjacency: (neighbour, need_flip_relative)
    let mut offs = vec![0u32; n + 1];
    for i in 0..n {
        offs[i + 1] = offs[i] + deg[i];
    }
    let total = offs[n] as usize;
    let mut adj_nb = vec![0u32; total];
    let mut adj_flip = vec![0u8; total];
    let mut cursor = offs.clone();
    for &(f, g, same_dir) in &pairs {
        let cf = cursor[f as usize] as usize;
        adj_nb[cf] = g;
        adj_flip[cf] = u8::from(same_dir);
        cursor[f as usize] += 1;
        let cg = cursor[g as usize] as usize;
        adj_nb[cg] = f;
        adj_flip[cg] = u8::from(same_dir);
        cursor[g as usize] += 1;
    }

    let mut parity = vec![2u8; n]; // 2 = unvisited
    let mut stack: Vec<u32> = Vec::new();
    let mut stats = OrientStats::default();
    let mut visited = 0usize;
    let mut contradictions = 0usize;

    for start in 0..n {
        if parity[start] != 2 {
            continue;
        }
        parity[start] = 0;
        stack.push(start as u32);
        while let Some(f) = stack.pop() {
            visited += 1;
            let pf = parity[f as usize];
            let begin = offs[f as usize] as usize;
            let end = offs[f as usize + 1] as usize;
            for k in begin..end {
                let nb = adj_nb[k] as usize;
                let want = pf ^ adj_flip[k];
                if parity[nb] == 2 {
                    parity[nb] = want;
                    stack.push(nb as u32);
                } else if parity[nb] != want {
                    contradictions += 1;
                }
            }
        }
    }

    let mut faces_flipped = 0usize;
    for (i, t) in mesh.tris.iter_mut().enumerate() {
        if parity[i] == 1 {
            t.swap(1, 2);
            faces_flipped += 1;
        }
    }
    stats.faces_flipped = faces_flipped;
    stats.contradictions = contradictions;
    stats.visited = visited;
    stats
}

struct UnionFind {
    parent: Vec<u32>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n as u32).collect(),
        }
    }
    fn find(&mut self, mut x: u32) -> u32 {
        while self.parent[x as usize] != x {
            let p = self.parent[x as usize];
            self.parent[x as usize] = self.parent[p as usize];
            x = p;
        }
        x
    }
    fn union(&mut self, a: u32, b: u32) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            if ra < rb {
                self.parent[rb as usize] = ra;
            } else {
                self.parent[ra as usize] = rb;
            }
        }
    }
}

/// Face connected components via shared edges. `active` restricts to active
/// faces; inactive faces get component id `u32::MAX`. Returns the number of
/// components and the dense component id per face.
fn face_components_from_edges(
    n: usize,
    active: Option<&[bool]>,
    edges: &[EdgeRec],
) -> (usize, Vec<u32>) {
    let mut uf = UnionFind::new(n);
    for g in edge_groups(edges) {
        if g.len() >= 2 {
            let f0 = g[0].face;
            for r in &g[1..] {
                if r.face != f0 {
                    uf.union(f0, r.face);
                }
            }
        }
    }
    let mut root_to_id: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    let mut comp = vec![u32::MAX; n];
    let mut next = 0u32;
    for (f, comp_slot) in comp.iter_mut().enumerate() {
        if let Some(a) = active
            && !a.get(f).copied().unwrap_or(false)
        {
            continue;
        }
        let r = uf.find(f as u32);
        let id = *root_to_id.entry(r).or_insert_with(|| {
            let id = next;
            next += 1;
            id
        });
        *comp_slot = id;
    }
    (next as usize, comp)
}

pub fn face_components_masked(mesh: &Mesh, active: Option<&[bool]>) -> (usize, Vec<u32>) {
    let edges = build_edges_masked(mesh, active);
    face_components_from_edges(mesh.tris.len(), active, &edges)
}

/// [`face_components_masked`] reusing an already-built sorted edge table
/// (keeps large repair diagnostics from sorting the same edges twice).
pub fn face_components_masked_with_edges(
    mesh: &Mesh,
    active: Option<&[bool]>,
    edges: &[EdgeRec],
) -> (usize, Vec<u32>) {
    face_components_from_edges(mesh.tris.len(), active, edges)
}

pub fn face_components(mesh: &Mesh) -> (usize, Vec<u32>) {
    face_components_masked(mesh, None)
}

/// Vertex-connected face components (faces that share at least one vertex are
/// in the same component). This matches the independent checker's
/// `connected_components` definition; `face_components_masked` is
/// edge-connected (used internally for orientation/shell merging). For a
/// closed manifold mesh both definitions agree; they differ for bowtie
/// vertices (two shells touching at a point) and non-manifold edges.
pub fn vertex_components_masked(mesh: &Mesh, active: Option<&[bool]>) -> (usize, Vec<u32>) {
    let n = mesh.tris.len();
    let nv = mesh.positions.len();
    let mut uf = UnionFind::new(n);
    let mut first_face = vec![u32::MAX; nv];
    for (f, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(f).copied().unwrap_or(false)
        {
            continue;
        }
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        for &v in t {
            let vi = v as usize;
            if vi >= nv {
                continue;
            }
            if first_face[vi] == u32::MAX {
                first_face[vi] = f as u32;
            } else if first_face[vi] != f as u32 {
                uf.union(first_face[vi], f as u32);
            }
        }
    }
    let mut root_to_id: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    let mut comp = vec![u32::MAX; n];
    let mut next = 0u32;
    for (f, comp_slot) in comp.iter_mut().enumerate() {
        if let Some(a) = active
            && !a.get(f).copied().unwrap_or(false)
        {
            continue;
        }
        let t = mesh.tris[f];
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let r = uf.find(f as u32);
        let id = *root_to_id.entry(r).or_insert_with(|| {
            let id = next;
            next += 1;
            id
        });
        *comp_slot = id;
    }
    (next as usize, comp)
}

pub fn vertex_components(mesh: &Mesh) -> (usize, Vec<u32>) {
    vertex_components_masked(mesh, None)
}

/// Signed volume of a subset of faces given as face indices (relative to the
/// origin; only meaningful for closed components or when the origin is inside
/// a consistent surface, which is enough for a sign test).
pub fn signed_volume_faces(mesh: &Mesh, faces: impl Iterator<Item = u32>) -> f64 {
    let mut v = 0.0;
    for fi in faces {
        if let Some(t) = mesh.tris.get(fi as usize) {
            let (Some(&a), Some(&b), Some(&c)) = (
                mesh.positions.get(t[0] as usize),
                mesh.positions.get(t[1] as usize),
                mesh.positions.get(t[2] as usize),
            ) else {
                continue;
            };
            v += a.dot(b.cross(c));
        }
    }
    v / 6.0
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NormalizeStats {
    pub shells: usize,
    pub shells_flipped: usize,
    pub inverted_shells: usize,
    pub faces_flipped: usize,
    /// Closed negative shells at odd nesting depth (legitimate cavities).
    pub legitimate_cavities: usize,
}

/// Numerical tolerances and sampling for negative-root parity (D-F13-8):
/// - closed shells with |volume| <= diag^3 * 1e-12 are treated as degenerate
///   (no flip / no cavity classification);
/// - depth samples the 5 largest-triangle centroids of each closed shell and
///   classifies each candidate container by exact solid-angle winding
///   (magnitude > 0.9 inside, < 0.1 outside, otherwise boundary/ambiguous);
///   a strict majority of samples decides containment, ties/disagreement mark
///   the shell ambiguous and leave its orientation untouched.
const SHELL_DEGENERATE_SCALE_EPS: f64 = 1e-12;
const SHELL_SAMPLE_COUNT: usize = 5;
const SHELL_INSIDE_WINDING: f64 = 0.9;
const SHELL_OUTSIDE_WINDING: f64 = 0.1;

/// Containment classification for one sample point against one closed shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PointClass {
    Inside,
    Outside,
    Ambiguous,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellNesting {
    /// Every active edge in the component belongs to exactly two faces of this
    /// component and the component has a valid non-degenerate triangle.
    pub closed: bool,
    /// Number of other closed shells containing this shell (majority of the
    /// 5 largest-triangle centroid samples; 0 = outermost/disjoint solid).
    /// Computed only when at least one negative closed shell exists; otherwise
    /// the fast path leaves depths at 0 (positive shells need no containment).
    pub depth: usize,
    pub volume: f64,
    /// Even nesting depth expects positive volume; odd depth expects negative.
    pub expected_positive: bool,
    /// Negative-root mismatch (D-F13-8): a closed **negative-volume** shell at
    /// even depth is inverted and gets flipped; positive closed shells are
    /// never inverted. Negative open shells keep legacy inversion handling.
    pub inverted: bool,
    /// Closed odd-depth shell with negative volume (legitimate cavity).
    pub legitimate_cavity: bool,
    /// Multi-sample containment could not reach a clear majority for some
    /// closed candidate container; orientation is left unchanged.
    pub ambiguous: bool,
}

/// Point-in-closed-shell test by signed solid angle (winding number).
/// The sample point lies on another shell, so for nested disjoint shells it is
/// strictly inside its ancestors and strictly outside its descendants.
fn classify_point_in_closed_shell(
    point: Vec3,
    mesh: &Mesh,
    active: Option<&[bool]>,
    comp_of: &[u32],
    target: u32,
) -> PointClass {
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    let mut numeric_ambiguity = false;
    for (fi, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(fi).copied().unwrap_or(false)
        {
            continue;
        }
        if comp_of.get(fi).copied() != Some(target) {
            continue;
        }
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let (Some(&va), Some(&vb), Some(&vc)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        let a = va - point;
        let b = vb - point;
        let c = vc - point;
        let la = a.length();
        let lb = b.length();
        let lc = c.length();
        if !(la > 0.0 && lb > 0.0 && lc > 0.0) {
            // Coincident with a triangle vertex: boundary/ambiguous.
            return PointClass::Ambiguous;
        }
        let num = a.dot(b.cross(c));
        let den = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        let term = 2.0 * num.atan2(den);
        if !term.is_finite() {
            numeric_ambiguity = true;
            continue;
        }
        // Kahan summation keeps a 1.6M-triangle closed shell well conditioned.
        let y = term - compensation;
        let next = sum + y;
        compensation = (next - sum) - y;
        sum = next;
    }
    let winding = (sum / (4.0 * std::f64::consts::PI)).abs();
    if numeric_ambiguity {
        PointClass::Ambiguous
    } else if winding > SHELL_INSIDE_WINDING {
        PointClass::Inside
    } else if winding < SHELL_OUTSIDE_WINDING {
        // A boundary point of a coincident/intersecting shell can integrate
        // to ~0; distinguish it from a true outside point so coincident
        // surfaces stay ambiguous instead of being flipped.
        if point_on_shell_surface(point, mesh, active, comp_of, target) {
            PointClass::Ambiguous
        } else {
            PointClass::Outside
        }
    } else {
        PointClass::Ambiguous
    }
}

/// True when `point` lies within a tiny scale-relative tolerance of any
/// triangle of the target closed shell (boundary/coincident detection).
fn point_on_shell_surface(
    point: Vec3,
    mesh: &Mesh,
    active: Option<&[bool]>,
    comp_of: &[u32],
    target: u32,
) -> bool {
    let eps = (mesh.bbox().diagonal() * 1e-9).max(1e-9);
    for (fi, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(fi).copied().unwrap_or(false)
        {
            continue;
        }
        if comp_of.get(fi).copied() != Some(target) {
            continue;
        }
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        let min = a.min(b).min(c);
        let max = a.max(b).max(c);
        if point.x < min.x - eps
            || point.x > max.x + eps
            || point.y < min.y - eps
            || point.y > max.y + eps
            || point.z < min.z - eps
            || point.z > max.z + eps
        {
            continue;
        }
        let ab = b - a;
        let ac = c - a;
        let n = ab.cross(ac);
        let n_len = n.length();
        if n_len <= 0.0 {
            continue;
        }
        let ap = point - a;
        if ap.dot(n).abs() / n_len > eps {
            continue;
        }
        let d00 = ab.dot(ab);
        let d01 = ab.dot(ac);
        let d11 = ac.dot(ac);
        let denom = d00 * d11 - d01 * d01;
        if denom <= 0.0 {
            continue;
        }
        let d20 = ap.dot(ab);
        let d21 = ap.dot(ac);
        let u = (d11 * d20 - d01 * d21) / denom;
        let v = (d00 * d21 - d01 * d20) / denom;
        let tol = 1e-7;
        if u >= -tol && v >= -tol && u + v <= 1.0 + tol {
            return true;
        }
    }
    false
}

fn bbox_contains_point(b: &Aabb, p: Vec3) -> bool {
    !b.is_empty()
        && p.x >= b.min.x
        && p.x <= b.max.x
        && p.y >= b.min.y
        && p.y <= b.max.y
        && p.z >= b.min.z
        && p.z <= b.max.z
}

/// Shared negative-root parity analysis for a set of component ids.
///
/// `edges` must be the sorted edge table for `mesh` under the same `active`
/// mask; `comp_of` maps each face to `0..ncomp` (or `u32::MAX` for ignored
/// faces). Closedness is topological (every edge has exactly two incident
/// faces in the same component). Only closed negative-volume shells are
/// examined: negative at odd depth is a cavity, negative at even depth is
/// inverted; positive closed shells are never inverted. Open and degenerate
/// components keep legacy handling and are never cavities.
pub fn shell_nesting_for_components(
    mesh: &Mesh,
    active: Option<&[bool]>,
    comp_of: &[u32],
    ncomp: usize,
    edges: &[EdgeRec],
) -> Vec<ShellNesting> {
    if ncomp == 0 {
        return Vec::new();
    }
    let mut closed = vec![true; ncomp];
    let mut has_face = vec![false; ncomp];
    // Largest-triangle centroid samples (descending area^2) per component.
    let mut samples: Vec<Vec<(f64, Vec3)>> = vec![Vec::new(); ncomp];
    let mut vols = vec![0.0f64; ncomp];
    let mut bboxes = vec![Aabb::empty(); ncomp];
    for (fi, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(fi).copied().unwrap_or(false)
        {
            continue;
        }
        let Some(&comp) = comp_of.get(fi) else {
            continue;
        };
        if comp == u32::MAX || comp as usize >= ncomp {
            continue;
        }
        let ci = comp as usize;
        has_face[ci] = true;
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            closed[ci] = false;
            continue;
        }
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            closed[ci] = false;
            continue;
        };
        if !a.is_finite() || !b.is_finite() || !c.is_finite() {
            closed[ci] = false;
            continue;
        }
        vols[ci] += a.dot(b.cross(c)) / 6.0;
        bboxes[ci].expand_point(a);
        bboxes[ci].expand_point(b);
        bboxes[ci].expand_point(c);
        let area_sq = (b - a).cross(c - a).length_sq();
        if area_sq > 0.0 && area_sq.is_finite() {
            let centroid = Vec3::new(
                (a.x + b.x + c.x) / 3.0,
                (a.y + b.y + c.y) / 3.0,
                (a.z + b.z + c.z) / 3.0,
            );
            let list = &mut samples[ci];
            if list.len() < SHELL_SAMPLE_COUNT {
                list.push((area_sq, centroid));
                list.sort_by(|x, y| y.0.total_cmp(&x.0));
            } else if area_sq > list[SHELL_SAMPLE_COUNT - 1].0 {
                list[SHELL_SAMPLE_COUNT - 1] = (area_sq, centroid);
                list.sort_by(|x, y| y.0.total_cmp(&x.0));
            }
        }
    }
    for g in edge_groups(edges) {
        let mut good = g.len() == 2 && g[0].face != g[1].face;
        if good {
            let c0 = comp_of.get(g[0].face as usize).copied().unwrap_or(u32::MAX);
            let c1 = comp_of.get(g[1].face as usize).copied().unwrap_or(u32::MAX);
            good = c0 != u32::MAX && c0 == c1 && (c0 as usize) < ncomp;
        }
        if !good {
            for r in g {
                if let Some(&c) = comp_of.get(r.face as usize)
                    && c != u32::MAX
                    && (c as usize) < ncomp
                {
                    closed[c as usize] = false;
                }
            }
        }
    }
    for c in 0..ncomp {
        if !has_face[c] || samples[c].is_empty() {
            closed[c] = false;
        }
    }
    let diag = mesh.bbox().diagonal();
    let eps = if diag.is_finite() && diag > 0.0 {
        diag * diag * diag * SHELL_DEGENERATE_SCALE_EPS
    } else {
        0.0
    };
    let closed_ids: Vec<usize> = (0..ncomp)
        .filter(|&c| closed[c] && vols[c].abs() > eps && vols[c].is_finite())
        .collect();
    // Negative-root semantics (D-F13-8): only negative closed shells need a
    // containment decision. Positive closed shells are never flipped/flagged,
    // so skip all nesting queries when every closed shell is positive.
    let has_negative_closed = closed_ids.iter().any(|&c| vols[c] < -eps);
    let mut depths = vec![0usize; ncomp];
    let mut ambiguous = vec![false; ncomp];
    if has_negative_closed {
        for &a in &closed_ids {
            let mut depth = 0usize;
            let mut amb = false;
            let n = samples[a].len();
            for &b in &closed_ids {
                if a == b {
                    continue;
                }
                let mut inside = 0usize;
                let mut outside = 0usize;
                for &(_, p) in &samples[a] {
                    if !bbox_contains_point(&bboxes[b], p) {
                        outside += 1;
                        continue;
                    }
                    match classify_point_in_closed_shell(p, mesh, active, comp_of, b as u32) {
                        PointClass::Inside => inside += 1,
                        PointClass::Outside => outside += 1,
                        PointClass::Ambiguous => {}
                    }
                }
                if inside * 2 > n {
                    depth += 1;
                } else if outside * 2 > n {
                    // Clear outside majority.
                } else {
                    // Tie / insufficient clear votes: touching or coincident
                    // geometry (or samples disagreeing across a fold); leave
                    // this shell's orientation untouched.
                    amb = true;
                }
            }
            depths[a] = depth;
            ambiguous[a] = amb;
        }
    }
    (0..ncomp)
        .map(|c| {
            let volume = vols[c];
            let depth = depths[c];
            let expected_positive = depth.is_multiple_of(2);
            let degenerate = !volume.is_finite() || volume.abs() <= eps;
            let (inverted, legitimate_cavity) = if closed[c] {
                // Negative-root rule: positive closed shells are never
                // inverted or flipped, even when nested at odd depth.
                if degenerate || ambiguous[c] || volume >= -eps {
                    (false, false)
                } else if expected_positive {
                    (true, false)
                } else {
                    (false, true)
                }
            } else {
                // Open shells are not cavities; retain legacy negative-volume
                // inversion handling.
                (volume < 0.0, false)
            };
            ShellNesting {
                closed: closed[c],
                depth,
                volume,
                expected_positive,
                inverted,
                legitimate_cavity,
                ambiguous: closed[c] && ambiguous[c],
            }
        })
        .collect()
}

/// Convenience parity analysis over the mesh's edge-connected face shells
/// (no active-face mask). Used by tests and callers that want nesting depths.
pub fn shell_nesting(mesh: &Mesh) -> Vec<ShellNesting> {
    let edges = build_edges(mesh);
    let (ncomp, comp_of) = face_components_from_edges(mesh.tris.len(), None, &edges);
    shell_nesting_for_components(mesh, None, &comp_of, ncomp, &edges)
}

/// Flip negative-volume closed shells at even nesting depth (negative-root
/// parity, D-F13-8) and negative-volume open shells (legacy handling).
/// Legitimate cavities (negative at odd depth) and positive closed shells are
/// left untouched.
pub fn normalize_shell_orientation(mesh: &mut Mesh) -> NormalizeStats {
    let edges = build_edges(mesh);
    let (ncomp, comp_of) = face_components_from_edges(mesh.tris.len(), None, &edges);
    if ncomp == 0 {
        return NormalizeStats::default();
    }
    let shells = shell_nesting_for_components(mesh, None, &comp_of, ncomp, &edges);
    let diag = mesh.bbox().diagonal();
    let eps = if diag.is_finite() && diag > 0.0 {
        diag * diag * diag * SHELL_DEGENERATE_SCALE_EPS
    } else {
        0.0
    };
    let flip: Vec<bool> = shells
        .iter()
        .map(|s| {
            if s.closed {
                s.inverted
            } else {
                // Legacy open-shell rule: flip only clearly negative volume.
                s.volume < -eps
            }
        })
        .collect();
    let shells_flipped = flip.iter().filter(|&&b| b).count();
    let legitimate_cavities = shells.iter().filter(|s| s.legitimate_cavity).count();
    let mut faces_flipped = 0usize;
    for (fi, t) in mesh.tris.iter_mut().enumerate() {
        let c = comp_of[fi];
        if c != u32::MAX && flip.get(c as usize).copied().unwrap_or(false) {
            t.swap(1, 2);
            faces_flipped += 1;
        }
    }
    NormalizeStats {
        shells: ncomp,
        shells_flipped,
        inverted_shells: shells_flipped,
        faces_flipped,
        legitimate_cavities,
    }
}
