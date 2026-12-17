// SPDX-License-Identifier: MIT
//! Undirected edge table for an indexed mesh, built by sorting half-edges.
//!
//! Edge entries store the undirected key `(a, b)` with `a < b`, the owning
//! face, the face-local slot (edge from vertex `slot` to `(slot+1)%3`), and
//! whether the face traverses the edge `a -> b` (`dir = true`).

use crate::mesh::Mesh;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeRec {
    pub a: u32,
    pub b: u32,
    pub face: u32,
    pub slot: u8,
    pub dir: bool,
}

#[inline]
pub fn edge_key(a: u32, b: u32) -> u64 {
    ((a as u64) << 32) | b as u64
}

#[inline]
pub fn edge_key_of(e: &EdgeRec) -> u64 {
    edge_key(e.a, e.b)
}

#[inline]
pub fn collapsed(t: [u32; 3]) -> bool {
    t[0] == t[1] || t[1] == t[2] || t[0] == t[2]
}

/// Build the sorted edge table. Collapsed faces are skipped; when `active` is
/// given, faces with `active[f] == false` are skipped as well.
pub fn build_edges_masked(mesh: &Mesh, active: Option<&[bool]>) -> Vec<EdgeRec> {
    let mut edges = Vec::with_capacity(mesh.tris.len() * 3);
    for (fi, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(fi).copied().unwrap_or(false)
        {
            continue;
        }
        if collapsed(*t) {
            continue;
        }
        for k in 0..3 {
            let p = t[k];
            let q = t[(k + 1) % 3];
            let (a, b, dir) = if p < q { (p, q, true) } else { (q, p, false) };
            edges.push(EdgeRec {
                a,
                b,
                face: fi as u32,
                slot: k as u8,
                dir,
            });
        }
    }
    edges.sort_unstable_by_key(edge_key_of);
    edges
}

pub fn build_edges(mesh: &Mesh) -> Vec<EdgeRec> {
    build_edges_masked(mesh, None)
}

/// Ranges of equal-key records within a sorted edge table.
pub struct EdgeGroups<'a> {
    edges: &'a [EdgeRec],
    pos: usize,
}

impl<'a> Iterator for EdgeGroups<'a> {
    type Item = &'a [EdgeRec];
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.edges.len() {
            return None;
        }
        let start = self.pos;
        let key = edge_key_of(&self.edges[start]);
        let mut end = start + 1;
        while end < self.edges.len() && edge_key_of(&self.edges[end]) == key {
            end += 1;
        }
        self.pos = end;
        Some(&self.edges[start..end])
    }
}

pub fn edge_groups(edges: &[EdgeRec]) -> EdgeGroups<'_> {
    EdgeGroups { edges, pos: 0 }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeSummary {
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub inconsistent_edges: usize,
    pub manifold_edges: usize,
    pub max_incident: usize,
}

pub fn edge_summary(edges: &[EdgeRec]) -> EdgeSummary {
    let mut s = EdgeSummary::default();
    for g in edge_groups(edges) {
        s.max_incident = s.max_incident.max(g.len());
        match g.len() {
            1 => s.boundary_edges += 1,
            2 => {
                if g[0].face == g[1].face {
                    // Degenerate self-fold; treat as boundary-ish noise rather
                    // than a real shared edge.
                    s.boundary_edges += 1;
                } else {
                    s.manifold_edges += 1;
                    if g[0].dir == g[1].dir {
                        s.inconsistent_edges += 1;
                    }
                }
            }
            _ => s.non_manifold_edges += 1,
        }
    }
    s
}

/// Per-face count of boundary edges and non-manifold edges.
pub fn face_edge_flags(mesh: &Mesh, active: Option<&[bool]>) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let n = mesh.tris.len();
    let mut boundary = vec![0u32; n];
    let mut nonmanifold = vec![0u32; n];
    let mut incident_nm = vec![0u32; n];
    let edges = build_edges_masked(mesh, active);
    for g in edge_groups(&edges) {
        match g.len() {
            1 => boundary[g[0].face as usize] += 1,
            2 => {}
            _ => {
                for r in g {
                    nonmanifold[r.face as usize] += 1;
                }
                incident_nm[g[0].face as usize] = g.len() as u32;
            }
        }
    }
    (boundary, nonmanifold, incident_nm)
}

/// Edge table plus a face-local lookup `face_edge_group[face * 3 + slot]`
/// and group ranges, used for vertex-fan (bowtie) analysis.
pub struct EdgeIndex {
    pub edges: Vec<EdgeRec>,
    pub group_starts: Vec<u32>,
    pub face_edge_group: Vec<u32>,
}

impl EdgeIndex {
    pub fn build(mesh: &Mesh, active: Option<&[bool]>) -> Self {
        let edges = build_edges_masked(mesh, active);
        let mut group_starts = Vec::new();
        let mut face_edge_group = vec![u32::MAX; mesh.tris.len() * 3];
        let mut i = 0;
        let mut gid = 0u32;
        while i < edges.len() {
            let key = edge_key_of(&edges[i]);
            let mut j = i + 1;
            while j < edges.len() && edge_key_of(&edges[j]) == key {
                j += 1;
            }
            group_starts.push(i as u32);
            for r in &edges[i..j] {
                face_edge_group[r.face as usize * 3 + r.slot as usize] = gid;
            }
            gid += 1;
            i = j;
        }
        group_starts.push(edges.len() as u32);
        Self {
            edges,
            group_starts,
            face_edge_group,
        }
    }

    #[inline]
    pub fn group(&self, gid: u32) -> &[EdgeRec] {
        let g = gid as usize;
        &self.edges[self.group_starts[g] as usize..self.group_starts[g + 1] as usize]
    }

    #[inline]
    pub fn num_groups(&self) -> usize {
        self.group_starts.len().saturating_sub(1)
    }

    /// Build the lookup index from an already sorted edge table.
    pub fn from_sorted_edges(edges: Vec<EdgeRec>, n_tris: usize) -> Self {
        let mut group_starts = Vec::new();
        let mut face_edge_group = vec![u32::MAX; n_tris * 3];
        let mut i = 0;
        let mut gid = 0u32;
        while i < edges.len() {
            let key = edge_key_of(&edges[i]);
            let mut j = i + 1;
            while j < edges.len() && edge_key_of(&edges[j]) == key {
                j += 1;
            }
            group_starts.push(i as u32);
            for r in &edges[i..j] {
                face_edge_group[r.face as usize * 3 + r.slot as usize] = gid;
            }
            gid += 1;
            i = j;
        }
        group_starts.push(edges.len() as u32);
        Self {
            edges,
            group_starts,
            face_edge_group,
        }
    }
}

/// Gate definition: zero boundary edges and zero non-manifold edges.
pub fn is_watertight(mesh: &Mesh) -> bool {
    let s = edge_summary(&build_edges(mesh));
    s.boundary_edges == 0 && s.non_manifold_edges == 0
}
