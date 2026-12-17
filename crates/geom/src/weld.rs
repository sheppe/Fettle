// SPDX-License-Identifier: MIT
//! Vertex welding: exact (fast path for STL soup) and tolerance-based
//! (spatial hash, for near-coincident vertices).

use crate::hash::FxHashMap;
use crate::mesh::Mesh;
use crate::vec::Vec3;
use std::collections::hash_map::Entry;

#[derive(Clone, Copy, Debug, Default)]
pub struct WeldStats {
    pub input_vertices: usize,
    pub unique_vertices: usize,
    pub merged: usize,
    pub loose_input_vertices: usize,
    pub invalid_triangles_skipped: usize,
}

#[inline]
fn canon_bits(v: f64) -> u64 {
    // Fold -0.0 into +0.0 so identical positions hash identically.
    if v == 0.0 { 0 } else { v.to_bits() }
}

#[inline]
fn pos_key(p: Vec3) -> [u64; 3] {
    [canon_bits(p.x), canon_bits(p.y), canon_bits(p.z)]
}

/// Weld vertices with bit-exact positions and drop vertices that are not
/// referenced by any triangle. Keeps degenerate (repeated-index) triangles so
/// diagnostics can count them.
pub fn weld_exact(mesh: &Mesh) -> (Mesh, WeldStats) {
    let n_pos = mesh.positions.len();
    let mut referenced = vec![false; n_pos];
    for t in &mesh.tris {
        for &i in t {
            if (i as usize) < n_pos {
                referenced[i as usize] = true;
            }
        }
    }
    let loose_input_vertices = referenced.iter().filter(|r| !**r).count();
    let referenced_count = n_pos - loose_input_vertices;

    let mut map: FxHashMap<[u64; 3], u32> = FxHashMap::default();
    let mut remap = vec![u32::MAX; n_pos];
    let mut positions: Vec<Vec3> = Vec::with_capacity(referenced_count);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
    let mut invalid_triangles_skipped = 0usize;

    for t in &mesh.tris {
        let mut nt = [0u32; 3];
        let mut ok = true;
        for k in 0..3 {
            let idx = t[k] as usize;
            if idx >= n_pos {
                ok = false;
                break;
            }
            if remap[idx] == u32::MAX {
                let p = mesh.positions[idx];
                let key = pos_key(p);
                let id = match map.entry(key) {
                    Entry::Occupied(e) => *e.get(),
                    Entry::Vacant(e) => {
                        let id = positions.len() as u32;
                        positions.push(p);
                        e.insert(id);
                        id
                    }
                };
                remap[idx] = id;
            }
            nt[k] = remap[idx];
        }
        if ok {
            tris.push(nt);
        } else {
            invalid_triangles_skipped += 1;
        }
    }

    let unique_vertices = positions.len();
    let merged = referenced_count.saturating_sub(unique_vertices);
    (
        Mesh { positions, tris },
        WeldStats {
            input_vertices: n_pos,
            unique_vertices,
            merged,
            loose_input_vertices,
            invalid_triangles_skipped,
        },
    )
}

#[inline]
fn cell_coord(p: f64, inv_cell: f64) -> i64 {
    let v = (p * inv_cell).floor();
    if v.is_finite() {
        v.clamp(-4.0e18, 4.0e18) as i64
    } else {
        0
    }
}

/// Merge vertices within `eps` (Euclidean distance). Uses a uniform spatial
/// hash with 27-neighbour probing; intended for meshes small enough that the
/// O(27 n) probe cost is negligible relative to other repair steps.
pub fn weld_tolerance(mesh: &Mesh, eps: f64) -> (Mesh, usize) {
    let n = mesh.positions.len();
    if eps <= 0.0 || n == 0 {
        return (mesh.clone(), 0);
    }
    let inv = 1.0 / eps;
    let eps_sq = eps * eps;
    let mut grid: FxHashMap<[i64; 3], Vec<u32>> = FxHashMap::default();
    let mut rep_of: Vec<u32> = vec![u32::MAX; n];
    let mut new_pos: Vec<Vec3> = Vec::with_capacity(n);

    for (i, &p) in mesh.positions.iter().enumerate() {
        let cx = cell_coord(p.x, inv);
        let cy = cell_coord(p.y, inv);
        let cz = cell_coord(p.z, inv);
        let mut found = u32::MAX;
        'outer: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = grid.get(&[cx + dx, cy + dy, cz + dz]) {
                        for &cand in list {
                            if (new_pos[cand as usize] - p).length_sq() <= eps_sq {
                                found = cand;
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
        let id = if found != u32::MAX {
            found
        } else {
            let id = new_pos.len() as u32;
            new_pos.push(p);
            grid.entry([cx, cy, cz]).or_default().push(id);
            id
        };
        rep_of[i] = id;
    }

    let remap = |i: u32| -> u32 {
        let idx = i as usize;
        if idx < n { rep_of[idx] } else { i }
    };
    let tris: Vec<[u32; 3]> = mesh
        .tris
        .iter()
        .map(|t| [remap(t[0]), remap(t[1]), remap(t[2])])
        .collect();
    let merged = n.saturating_sub(new_pos.len());
    (
        Mesh {
            positions: new_pos,
            tris,
        },
        merged,
    )
}
