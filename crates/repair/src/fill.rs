//! Hole filling: project a boundary loop to its best-fit plane, run a
//! constrained Delaunay triangulation with the loop edges as constraints
//! (Liepa-style), and stitch the resulting triangles into the mesh.
//!
//! Interior-point refinement (true Liepa) is not needed for the Phase 0
//! corpus (holes are small); planar CDT keeps existing boundary vertices only,
//! so a flat hole is restored exactly and a curved hole gets a flat-ish patch.

use fettle_geom::{Mesh, Vec3};
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};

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
    // Spade's coordinate bounds are huge (2^201); our coordinates are mm.
    let edges: Vec<[usize; 2]> = (0..n).map(|i| [i, (i + 1) % n]).collect();
    let cdt =
        ConstrainedDelaunayTriangulation::<Point2<f64>>::bulk_load_cdt(pts2.clone(), edges).ok()?;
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
    if tris.is_empty() { None } else { Some(tris) }
}
