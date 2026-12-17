// SPDX-License-Identifier: MIT
//! Hole filling: project a boundary loop to its best-fit plane, run a
//! constrained Delaunay triangulation with the loop edges as constraints
//! (Liepa-style), and stitch the resulting triangles into the mesh.
//!
//! Interior-point refinement (true Liepa) is not needed for the Phase 0
//! corpus (holes are small); planar CDT keeps existing boundary vertices only,
//! so a flat hole is restored exactly and a curved hole gets a flat-ish patch.

use fettle_geom::{Mesh, Vec3, build_edges, edge_groups};
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
use std::collections::HashSet;

#[inline]
fn edge_pair(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// Existing manifold/mesh edges between non-consecutive loop vertices must not
/// be used as fill diagonals: adding a triangle on such an edge recreates a
/// non-manifold edge (e.g. a 4-face edge in a pinched hole).
fn forbidden_loop_diagonals(
    mesh: &Mesh,
    loop_verts: &[u32],
    consecutive: &HashSet<(u32, u32)>,
) -> HashSet<(u32, u32)> {
    let loop_set: HashSet<u32> = loop_verts.iter().copied().collect();
    let mut forbidden = HashSet::new();
    for g in edge_groups(&build_edges(mesh)) {
        if g.len() >= 2 {
            let a = g[0].a;
            let b = g[0].b;
            if loop_set.contains(&a) && loop_set.contains(&b) {
                let p = edge_pair(a, b);
                if !consecutive.contains(&p) {
                    forbidden.insert(p);
                }
            }
        }
    }
    forbidden
}

fn min_area_fill(
    pts2: &[Point2<f64>],
    loop_verts: &[u32],
    forbidden: &HashSet<(u32, u32)>,
) -> Option<Vec<[u32; 3]>> {
    let n = loop_verts.len();
    if !(3..=256).contains(&n) {
        return None;
    }
    let diag_forbidden = |i: usize, j: usize| -> bool {
        if j == i + 1 || (i == 0 && j == n - 1) {
            return false;
        }
        forbidden.contains(&edge_pair(loop_verts[i], loop_verts[j]))
    };
    let area2 = |i: usize, k: usize, j: usize| -> f64 {
        let a = pts2[i];
        let b = pts2[k];
        let c = pts2[j];
        ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs()
    };
    let mut dp = vec![vec![f64::INFINITY; n]; n];
    let mut split = vec![vec![usize::MAX; n]; n];
    for i in 0..n.saturating_sub(1) {
        dp[i][i + 1] = 0.0;
    }
    for len in 2..n {
        for i in 0..n - len {
            let j = i + len;
            if diag_forbidden(i, j) {
                continue;
            }
            for k in (i + 1)..j {
                if !dp[i][k].is_finite() || !dp[k][j].is_finite() {
                    continue;
                }
                if diag_forbidden(i, k) || diag_forbidden(k, j) {
                    continue;
                }
                let cost = dp[i][k] + dp[k][j] + area2(i, k, j);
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
    fn reconstruct(
        i: usize,
        j: usize,
        split: &[Vec<usize>],
        pts2: &[Point2<f64>],
        loop_verts: &[u32],
        out: &mut Vec<[u32; 3]>,
    ) {
        if j <= i + 1 {
            return;
        }
        let k = split[i][j];
        if k == usize::MAX {
            return;
        }
        let a = pts2[i];
        let b = pts2[k];
        let c = pts2[j];
        let area2 = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area2.abs() > 1e-24 {
            if area2 > 0.0 {
                out.push([loop_verts[i], loop_verts[k], loop_verts[j]]);
            } else {
                out.push([loop_verts[i], loop_verts[j], loop_verts[k]]);
            }
        }
        reconstruct(i, k, split, pts2, loop_verts, out);
        reconstruct(k, j, split, pts2, loop_verts, out);
    }
    let mut out = Vec::new();
    reconstruct(0, n - 1, &split, pts2, loop_verts, &mut out);
    if out.is_empty() { None } else { Some(out) }
}

/// Simple fan triangulation fallback for loops where planar CDT fails.
pub fn fan_fill(loop_verts: &[u32]) -> Vec<[u32; 3]> {
    let n = loop_verts.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    for i in 1..n - 1 {
        out.push([loop_verts[0], loop_verts[i], loop_verts[i + 1]]);
    }
    out
}

/// Fill one boundary loop (vertices in the direction fill triangles must
/// traverse them). Returns `None` if the loop cannot be projected or
/// triangulated; callers fall back to `fan_fill`.
pub fn fill_loop(mesh: &Mesh, loop_verts: &[u32]) -> Option<Vec<[u32; 3]>> {
    let n = loop_verts.len();
    if n < 3 {
        return None;
    }
    let mut pts3: Vec<Vec3> = Vec::with_capacity(n);
    for &vi in loop_verts {
        let p = *mesh.positions.get(vi as usize)?;
        if !p.is_finite() {
            return None;
        }
        pts3.push(p);
    }
    // Newell's method: robust polygon normal.
    let mut normal = Vec3::ZERO;
    for i in 0..n {
        let a = pts3[i];
        let b = pts3[(i + 1) % n];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    let nlen = normal.length();
    if nlen <= 0.0 || !nlen.is_finite() {
        return None;
    }
    let normal = normal / nlen;
    // Orthonormal basis with u x v = normal.
    let helper = if normal.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u = normal.cross(helper).normalized();
    let v = normal.cross(u);
    let pts2: Vec<Point2<f64>> = pts3
        .iter()
        .map(|p| Point2::new(p.dot(u), p.dot(v)))
        .collect();
    for p in &pts2 {
        if !p.x.is_finite() || !p.y.is_finite() {
            return None;
        }
    }
    let consecutive: HashSet<(u32, u32)> = (0..n)
        .map(|i| edge_pair(loop_verts[i], loop_verts[(i + 1) % n]))
        .collect();
    let forbidden = forbidden_loop_diagonals(mesh, loop_verts, &consecutive);
    // Spade's coordinate bounds are huge (2^201); our coordinates are mm.
    let edges: Vec<[usize; 2]> = (0..n).map(|i| [i, (i + 1) % n]).collect();
    // `bulk_load_cdt` panics when projected loop constraints intersect (e.g. a
    // non-planar / pinched hole seen from the best-fit plane; found by
    // fuzz_repair). Use the non-panicking loader, reject any conflict or
    // duplicate-point collapse, and let the caller fall back to fan_fill.
    let mut conflicted = false;
    let cdt = ConstrainedDelaunayTriangulation::<Point2<f64>>::try_bulk_load_cdt(
        pts2.clone(),
        edges,
        |_| conflicted = true,
    )
    .ok()?;
    if conflicted || cdt.num_vertices() != n {
        return None;
    }
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for face in cdt.inner_faces() {
        let vs = face.vertices();
        let idx = [
            vs[0].fix().index(),
            vs[1].fix().index(),
            vs[2].fix().index(),
        ];
        if idx.iter().any(|&i| i >= n) {
            return None;
        }
        let a = pts2[idx[0]];
        let b = pts2[idx[1]];
        let c = pts2[idx[2]];
        let area2 = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area2.abs() <= 1e-24 {
            continue;
        }
        // Orient every fill triangle CCW in the projection, matching the
        // boundary loop direction (and therefore the existing surface winding).
        let t = if area2 > 0.0 {
            [loop_verts[idx[0]], loop_verts[idx[1]], loop_verts[idx[2]]]
        } else {
            [loop_verts[idx[0]], loop_verts[idx[2]], loop_verts[idx[1]]]
        };
        // Skip fill triangles that project to zero area in 3D.
        let p0 = pts3[idx[0]];
        let p1 = pts3[idx[1]];
        let p2 = pts3[idx[2]];
        if (p1 - p0).cross(p2 - p0).length_sq() <= 0.0 {
            continue;
        }
        tris.push(t);
    }
    if tris.is_empty() {
        return None;
    }
    let uses_forbidden = tris.iter().any(|t| {
        (0..3).any(|k| {
            let p = edge_pair(t[k], t[(k + 1) % 3]);
            !consecutive.contains(&p) && forbidden.contains(&p)
        })
    });
    if uses_forbidden {
        // CDT picked an already-existing mesh edge as a diagonal; switch to a
        // minimum-area triangulation that avoids forbidden diagonals.
        return min_area_fill(&pts2, loop_verts, &forbidden);
    }
    Some(tris)
}
