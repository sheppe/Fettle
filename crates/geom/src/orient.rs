// SPDX-License-Identifier: MIT
//! Orientation and connected-component analysis.
//!
//! `orient_consistent` propagates a consistent winding across manifold edge
//! adjacency using BFS parity, so no two faces traverse a shared edge in the
//! same direction. `normalize_shell_orientation` then flips any closed
//! component whose signed volume is negative (inside-out shell).
//!
//! `face_components_masked` finds face connected components via shared edges
//! with a union-find.

use crate::edge::{build_edges_masked, edge_groups};
use crate::mesh::Mesh;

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
pub fn face_components_masked(mesh: &Mesh, active: Option<&[bool]>) -> (usize, Vec<u32>) {
    let n = mesh.tris.len();
    let mut uf = UnionFind::new(n);
    let edges = build_edges_masked(mesh, active);
    for g in edge_groups(&edges) {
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
}

/// Flip any closed component with negative signed volume so all outward
/// normals point out. Returns counts.
pub fn normalize_shell_orientation(mesh: &mut Mesh) -> NormalizeStats {
    let (ncomp, comp_of) = face_components(mesh);
    if ncomp == 0 {
        return NormalizeStats::default();
    }
    let mut vols = vec![0.0f64; ncomp];
    for (fi, t) in mesh.tris.iter().enumerate() {
        let c = comp_of[fi];
        if c == u32::MAX {
            continue;
        }
        let (Some(&a), Some(&b), Some(&cpos)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        vols[c as usize] += a.dot(b.cross(cpos));
    }
    for v in &mut vols {
        *v /= 6.0;
    }
    let diag = mesh.bbox().diagonal();
    let eps = (diag * diag * diag) * 1e-12;
    let mut inverted = 0usize;
    for v in &vols {
        if *v < -eps {
            inverted += 1;
        }
    }
    let mut faces_flipped = 0usize;
    for (fi, t) in mesh.tris.iter_mut().enumerate() {
        let c = comp_of[fi];
        if c != u32::MAX && vols[c as usize] < -eps {
            t.swap(1, 2);
            faces_flipped += 1;
        }
    }
    NormalizeStats {
        shells: ncomp,
        shells_flipped: inverted,
        inverted_shells: inverted,
        faces_flipped,
    }
}
