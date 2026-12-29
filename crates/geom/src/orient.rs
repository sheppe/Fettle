// SPDX-License-Identifier: MIT
//! Orientation and connected-component analysis.
//!
//! `orient_consistent` propagates a consistent winding across manifold edge
//! adjacency using BFS parity, so no two faces traverse a shared edge in the
//! same direction. `normalize_shell_orientation` then flips any closed
//! component whose signed volume contradicts its nesting parity: closed shells
//! at even nesting depth are expected to point outward (positive volume) and
//! shells at odd depth are legitimate cavities (negative volume).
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
    /// Closed shells at odd nesting depth whose negative volume is legitimate.
    pub legitimate_cavities: usize,
}

/// Per-shell nesting/orientation facts used by diagnostics and normalization.
/// Numerical tolerances for parity classification:
/// - closed shells with |volume| below `max(diag^3 * SCALE_EPS, total * REL)`
///   are treated as degenerate debris (no flip, no inverted count);
/// - containment requires a solid-angle winding magnitude above this margin
///   to keep touching/coincident surfaces outside.
const SHELL_DEGENERATE_SCALE_EPS: f64 = 1e-12;
const SHELL_DEGENERATE_REL_VOL: f64 = 1e-7;
const SHELL_CONTAINMENT_WINDING_THRESHOLD: f64 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellNesting {
    /// Every active edge in the component belongs to exactly two faces of this
    /// component and the component has a valid non-degenerate triangle.
    pub closed: bool,
    /// Number of other closed shells containing a representative point on this
    /// shell (0 = outermost/disjoint solid).
    pub depth: usize,
    pub volume: f64,
    /// Even nesting depth expects positive volume; odd depth expects negative.
    pub expected_positive: bool,
    /// Sign contradicts the nesting expectation (closed shells), or negative
    /// volume for open shells (legacy handling; open shells are not cavities).
    pub inverted: bool,
    /// Closed odd-depth shell whose negative volume matches its expectation.
    pub legitimate_cavity: bool,
}

/// Point-in-closed-shell test by signed solid angle (winding number).
/// The representative point lies on another shell, so for nested disjoint
/// shells it is strictly inside its ancestors and strictly outside its
/// descendants. `|winding| > 0.75` leaves a wide margin around the 0.5
/// boundary value for touching/coincident surfaces (treated as outside).
fn point_in_closed_shell(
    point: Vec3,
    mesh: &Mesh,
    active: Option<&[bool]>,
    comp_of: &[u32],
    target: u32,
) -> bool {
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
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
            // Coincident with a triangle vertex: boundary case, treat outside.
            return false;
        }
        let num = a.dot(b.cross(c));
        let den = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        let term = 2.0 * num.atan2(den);
        if !term.is_finite() {
            continue;
        }
        // Kahan summation keeps a 1.6M-triangle closed shell well conditioned.
        let y = term - compensation;
        let next = sum + y;
        compensation = (next - sum) - y;
        sum = next;
    }
    (sum / (4.0 * std::f64::consts::PI)).abs() > SHELL_CONTAINMENT_WINDING_THRESHOLD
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

/// Shared parity analysis for a set of component ids.
///
/// `edges` must be the sorted edge table for `mesh` under the same `active`
/// mask; `comp_of` maps each face to `0..ncomp` (or `u32::MAX` for ignored
/// faces). Closedness is topological (every edge has exactly two incident
/// faces in the same component). Open and degenerate components keep the
/// legacy signed-volume rule and are never counted as cavities.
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
    let mut reps: Vec<Option<Vec3>> = vec![None; ncomp];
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
        if reps[ci].is_none() && (b - a).cross(c - a).length_sq() > 0.0 {
            reps[ci] = Some(Vec3::new(
                (a.x + b.x + c.x) / 3.0,
                (a.y + b.y + c.y) / 3.0,
                (a.z + b.z + c.z) / 3.0,
            ));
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
        if !has_face[c] || reps[c].is_none() {
            closed[c] = false;
        }
    }
    let diag = mesh.bbox().diagonal();
    let total_abs_vol: f64 = vols.iter().map(|v| v.abs()).sum();
    let eps = if diag.is_finite() && diag > 0.0 {
        (diag * diag * diag * SHELL_DEGENERATE_SCALE_EPS)
            .max(total_abs_vol * SHELL_DEGENERATE_REL_VOL)
    } else {
        0.0
    };
    // Degenerate / numerically negligible closed components (e.g. tiny debris
    // shells inside a large solid) are not cavities and never drive flips.
    let closed_ids: Vec<usize> = (0..ncomp)
        .filter(|&c| closed[c] && vols[c].abs() > eps && vols[c].is_finite())
        .collect();
    let mut depths = vec![0usize; ncomp];
    for &a in &closed_ids {
        let p = reps[a].expect("closed shell has a representative point");
        let mut depth = 0usize;
        for &b in &closed_ids {
            if a == b || !bbox_contains_point(&bboxes[b], p) {
                continue;
            }
            if point_in_closed_shell(p, mesh, active, comp_of, b as u32) {
                depth += 1;
            }
        }
        depths[a] = depth;
    }
    (0..ncomp)
        .map(|c| {
            let volume = vols[c];
            let depth = depths[c];
            let expected_positive = depth.is_multiple_of(2);
            let degenerate = !volume.is_finite() || volume.abs() <= eps;
            let (inverted, legitimate_cavity) = if closed[c] {
                if degenerate {
                    (false, false)
                } else if expected_positive {
                    (volume < -eps, false)
                } else {
                    (volume > eps, volume < -eps)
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

/// Flip only closed shells whose signed volume contradicts their nesting
/// parity (and negative-volume open shells, preserving legacy handling).
/// Legitimate cavities (odd depth, negative volume) are left untouched.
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
    // Count cavities after normalization: an odd-depth closed shell that was
    // already negative or was flipped to negative is a legitimate cavity.
    let legitimate_cavities = shells
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            s.closed
                && !s.expected_positive
                && s.volume.abs() > eps
                && (s.volume < -eps || flip[*i])
        })
        .count();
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
