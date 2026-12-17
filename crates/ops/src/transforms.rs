// SPDX-License-Identifier: MIT
//! Transform helpers and snapping (pure functions so property tests can
//! exercise them directly).

use fettle_geom::{Aabb, Mesh, Vec3};

/// Snap a scalar to a grid step. Idempotent; snaps within half a step.
pub fn snap_grid_value(v: f64, step: f64) -> f64 {
    if step.is_nan() || step <= 0.0 || !step.is_finite() || !v.is_finite() {
        return v;
    }
    let r = (v / step).round() * step;
    if r == 0.0 { 0.0 } else { r }
}

/// Translation delta that snaps an origin to the grid.
pub fn snap_grid_delta(origin: Vec3, step: f64) -> Vec3 {
    let sx = snap_grid_value(origin.x, step);
    let sy = snap_grid_value(origin.y, step);
    let sz = snap_grid_value(origin.z, step);
    Vec3::new(sx - origin.x, sy - origin.y, sz - origin.z)
}

/// Translation that aligns A's min bbox corner to B's min bbox corner.
pub fn snap_vertex_delta(a_bbox: &Aabb, target_bbox: &Aabb) -> Vec3 {
    target_bbox.min - a_bbox.min
}

/// Translation that aligns A's bbox centre to B's bbox centre.
pub fn snap_centre_delta(a_bbox: &Aabb, target_bbox: &Aabb) -> Vec3 {
    target_bbox.center() - a_bbox.center()
}

/// World-space mesh under an affine transform. If the determinant is negative
/// the winding is reversed so the result stays outward.
pub fn transformed_mesh(mesh: &Mesh, m: &fettle_geom::Mat4) -> Mesh {
    let det = m.determinant3();
    let positions = mesh
        .positions
        .iter()
        .map(|&p| m.transform_point(p))
        .collect();
    let mut tris = mesh.tris.clone();
    if det < 0.0 {
        for t in &mut tris {
            t.swap(1, 2);
        }
    }
    Mesh { positions, tris }
}

/// Rigid rotation matrix mapping unit vector `from` onto unit vector `to`.
pub fn rotation_between(from: Vec3, to: Vec3) -> fettle_geom::Mat4 {
    let a = from.normalized();
    let b = to.normalized();
    if a.length_sq() == 0.0 || b.length_sq() == 0.0 {
        return fettle_geom::Mat4::IDENTITY;
    }
    let d = a.dot(b).clamp(-1.0, 1.0);
    if d > 1.0 - 1e-12 {
        return fettle_geom::Mat4::IDENTITY;
    }
    if d < -1.0 + 1e-12 {
        // 180 degrees around a deterministic perpendicular axis
        let axis = if a.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0).cross(a)
        } else {
            Vec3::new(0.0, 1.0, 0.0).cross(a)
        };
        return fettle_geom::Mat4::rotation_axis(axis, 180.0);
    }
    let axis = a.cross(b);
    let angle = d.acos().to_degrees();
    fettle_geom::Mat4::rotation_axis(axis, angle)
}

/// Apply a triangle-soup transform to mesh vertices only (used by tests).
pub fn translate_mesh(mesh: &mut Mesh, delta: Vec3) {
    let m = fettle_geom::Mat4::translation(delta);
    for p in &mut mesh.positions {
        *p = m.transform_point(*p);
    }
}
