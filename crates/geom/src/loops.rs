// SPDX-License-Identifier: MIT
//! Boundary loop extraction for hole filling.

use crate::edge::{build_edges, edge_groups};
use crate::hash::FxHashMap;
use crate::mesh::Mesh;

/// Find directed boundary loops. Each returned loop lists vertex ids in the
/// direction a filling triangle must traverse them (opposite to the adjacent
/// existing face's winding), so stitching is consistent with the surface.
pub fn boundary_loops(mesh: &Mesh) -> Vec<Vec<u32>> {
    let edges = build_edges(mesh);
    let mut half: Vec<(u32, u32)> = Vec::new();
    for g in edge_groups(&edges) {
        if g.len() == 1 {
            let r = g[0];
            // Face traverses a->b if r.dir, else b->a. Fill loop traverses the
            // opposite direction.
            if r.dir {
                half.push((r.b, r.a));
            } else {
                half.push((r.a, r.b));
            }
        }
    }
    let mut adj: FxHashMap<u32, Vec<usize>> = FxHashMap::default();
    for (i, &(u, _)) in half.iter().enumerate() {
        adj.entry(u).or_default().push(i);
    }
    let mut used = vec![false; half.len()];
    let mut loops = Vec::new();
    for start_idx in 0..half.len() {
        if used[start_idx] {
            continue;
        }
        let start_v = half[start_idx].0;
        let mut cur = start_idx;
        let mut verts: Vec<u32> = Vec::new();
        let mut closed = false;
        loop {
            if used[cur] {
                break;
            }
            used[cur] = true;
            let (u, v) = half[cur];
            verts.push(u);
            if v == start_v {
                closed = true;
                break;
            }
            let next = adj
                .get(&v)
                .and_then(|list| list.iter().copied().find(|&j| !used[j]));
            match next {
                Some(j) => cur = j,
                None => break,
            }
        }
        if closed && verts.len() >= 3 {
            loops.push(verts);
        }
    }
    loops
}
