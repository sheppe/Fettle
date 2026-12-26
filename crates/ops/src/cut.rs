// SPDX-License-Identifier: MIT
//! Plane cut / split via half-space kernel intersections.

use crate::{OpError, OpResult};
use fettle_geom::{Aabb, Mesh, Vec3};
use fettle_kernel::BoolOp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutKeep {
    Top,
    Bottom,
    Both,
}

fn basis(normal: Vec3) -> (Vec3, Vec3, Vec3) {
    let n = normal.normalized();
    let reference = if n.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u = reference.cross(n).normalized();
    let v = n.cross(u); // u x v = n
    (u, v, n)
}

/// Large closed box occupying the half-space on the +normal side of the
/// plane through `point` (i.e. points with dot(p - point, normal) >= 0).
pub fn halfspace_box(point: Vec3, normal: Vec3, bounds: &Aabb) -> OpResult<Mesh> {
    let n = normal.normalized();
    if n.length_sq() == 0.0 {
        return Err(OpError::new("plane normal must be non-zero"));
    }
    let diag = bounds.diagonal().max(1.0);
    let l = diag * 4.0 + 100.0;
    let (u, v, n) = basis(n);
    let local =
        fettle_geom::shapes::box_mesh(Vec3::new(-l, -l, 0.0), Vec3::new(2.0 * l, 2.0 * l, 2.0 * l));
    let positions = local
        .positions
        .iter()
        .map(|&p| point + u * p.x + v * p.y + n * p.z)
        .collect();
    Ok(Mesh {
        positions,
        tris: local.tris,
    })
}

fn intersect_half(mesh: &Mesh, point: Vec3, normal: Vec3, bounds: &Aabb) -> OpResult<Option<Mesh>> {
    let half = halfspace_box(point, normal, bounds)?;
    let out = fettle_kernel::boolean(mesh, &half, BoolOp::Intersect)
        .map_err(|e| OpError::new(format!("plane cut failed: {e}")))?;
    if out.tris.is_empty() || out.positions.is_empty() || out.signed_volume() <= 0.0 {
        return Ok(None);
    }
    // Reuse the boolean post-processing path (bounded cleanup + strict
    // watertight + kernel validation + self-intersection policy). Kernel
    // intersection of a complex mesh can leave a handful of boundary edges /
    // non-manifold vertices / slivers even when the inputs are strict solids.
    let finished = crate::booleans::finish(out, "plane cut", &[mesh]).map_err(|e| {
        if e.to_string().contains("not strict watertight") {
            OpError::with_reason("plane cut produced a non-watertight part", e.reason)
        } else {
            e
        }
    })?;
    Ok(finished.mesh)
}

#[derive(Clone, Debug)]
pub struct CutParts {
    /// Part on the side the normal points to.
    pub top: Option<Mesh>,
    /// Part on the opposite side.
    pub bottom: Option<Mesh>,
}

/// Cut `mesh` by the plane through `point` with `normal`.
/// `top` is the side the normal points to. A plane that does not cross the
/// mesh interior is an error.
pub fn cut_mesh(mesh: &Mesh, point: Vec3, normal: Vec3, keep: CutKeep) -> OpResult<CutParts> {
    let n = normal.normalized();
    if n.length_sq() == 0.0 {
        return Err(OpError::new("plane normal must be non-zero"));
    }
    let bounds = mesh.bbox();
    if bounds.is_empty() {
        return Err(OpError::new("mesh is empty"));
    }
    let mut min_d = f64::INFINITY;
    let mut max_d = f64::NEG_INFINITY;
    for p in &mesh.positions {
        let d = (*p - point).dot(n);
        min_d = min_d.min(d);
        max_d = max_d.max(d);
    }
    let eps = bounds.diagonal().max(1.0) * 1e-9;
    if !(min_d < -eps && max_d > eps) {
        return Err(OpError::new("the plane does not cross the mesh interior"));
    }
    let top = if matches!(keep, CutKeep::Top | CutKeep::Both) {
        intersect_half(mesh, point, n, &bounds)?
    } else {
        None
    };
    let bottom = if matches!(keep, CutKeep::Bottom | CutKeep::Both) {
        intersect_half(mesh, point, -n, &bounds)?
    } else {
        None
    };
    if matches!(keep, CutKeep::Top) && top.is_none() {
        return Err(OpError::new("the plane cut produced an empty top part"));
    }
    if matches!(keep, CutKeep::Bottom) && bottom.is_none() {
        return Err(OpError::new("the plane cut produced an empty bottom part"));
    }
    if matches!(keep, CutKeep::Both) && (top.is_none() || bottom.is_none()) {
        return Err(OpError::new("the plane cut produced an empty part"));
    }
    Ok(CutParts { top, bottom })
}
