// SPDX-License-Identifier: MIT
//! Thin wrapper over `manifold-rust`. This is the only crate that names the
//! boolean kernel, so kernel API churn has a one-crate blast radius.

use fettle_geom::{Mesh, Vec3};
use manifold_rust::manifold::Manifold;
use manifold_rust::types::{Error as MError, MeshGL64};
use std::fmt;

pub mod decimate;
pub use decimate::{Decimator, ToleranceDecimator};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelError {
    /// Input is not a closed, oriented, manifold solid (manifold-rust
    /// `NotManifold` / `NotClosed`).
    NotClosed,
    NonFinite,
    /// The operation was cancelled before completion; no partial output is
    /// produced.
    Cancelled,
    Kernel(String),
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::NotClosed => write!(f, "mesh is not closed and manifold"),
            KernelError::NonFinite => write!(f, "mesh has non-finite vertex coordinates"),
            KernelError::Cancelled => write!(f, "operation was cancelled"),
            KernelError::Kernel(s) => write!(f, "kernel error: {s}"),
        }
    }
}

impl std::error::Error for KernelError {}

fn map_status(e: MError) -> KernelError {
    match e {
        MError::NotManifold | MError::NotClosed => KernelError::NotClosed,
        MError::NonFiniteVertex => KernelError::NonFinite,
        other => KernelError::Kernel(other.to_str().to_string()),
    }
}

pub fn to_mesh_gl(mesh: &Mesh) -> Result<MeshGL64, KernelError> {
    if mesh.positions.iter().any(|p| !p.is_finite()) {
        return Err(KernelError::NonFinite);
    }
    let mut m = MeshGL64 {
        num_prop: 3,
        vert_properties: Vec::with_capacity(mesh.positions.len() * 3),
        tri_verts: Vec::with_capacity(mesh.tris.len() * 3),
        ..Default::default()
    };
    for p in &mesh.positions {
        m.vert_properties.extend_from_slice(&[p.x, p.y, p.z]);
    }
    for t in &mesh.tris {
        m.tri_verts
            .extend_from_slice(&[t[0] as u64, t[1] as u64, t[2] as u64]);
    }
    Ok(m)
}

pub fn from_mesh_gl(m: &MeshGL64) -> Mesh {
    let np = m.num_prop.max(3) as usize;
    let nv = m.vert_properties.len() / np;
    let mut positions = Vec::with_capacity(nv);
    for i in 0..nv {
        let o = i * np;
        positions.push(Vec3::new(
            m.vert_properties[o],
            m.vert_properties[o + 1],
            m.vert_properties[o + 2],
        ));
    }
    let mut tris = Vec::with_capacity(m.tri_verts.len() / 3);
    for c in m.tri_verts.as_chunks::<3>().0 {
        tris.push([c[0] as u32, c[1] as u32, c[2] as u32]);
    }
    Mesh { positions, tris }
}

/// Import a mesh as a solid. Rejects non-closed / non-manifold inputs with
/// `KernelError::NotClosed`.
pub fn import(mesh: &Mesh) -> Result<Manifold, KernelError> {
    if mesh.positions.is_empty() || mesh.tris.is_empty() {
        return Err(KernelError::Kernel("empty mesh".into()));
    }
    let gl = to_mesh_gl(mesh)?;
    let m = Manifold::from_mesh_gl64(&gl);
    let st = m.status();
    if st != MError::NoError {
        return Err(map_status(st));
    }
    Ok(m)
}

/// Export a manifold solid as an indexed mesh (f64, u64 indices narrowed to
/// u32; the kernel itself indexes with 32 bits).
pub fn export(m: &Manifold) -> Mesh {
    let st = m.status();
    debug_assert_eq!(st, MError::NoError, "exporting manifold with status {st:?}");
    let gl = m.get_mesh_gl64(-1);
    from_mesh_gl(&gl)
}

pub fn validate(mesh: &Mesh) -> Result<(), KernelError> {
    let m = import(mesh)?;
    if m.is_empty() && !mesh.tris.is_empty() {
        return Err(KernelError::Kernel("kernel produced an empty solid".into()));
    }
    Ok(())
}

pub fn validate_with_volume(mesh: &Mesh) -> Result<f64, KernelError> {
    let m = import(mesh)?;
    Ok(m.volume())
}

pub fn boolean(a: &Mesh, b: &Mesh, op: BoolOp) -> Result<Mesh, KernelError> {
    let (m, _) = boolean_with_volume(a, b, op)?;
    Ok(m)
}

pub fn boolean_with_volume(a: &Mesh, b: &Mesh, op: BoolOp) -> Result<(Mesh, f64), KernelError> {
    let ma = import(a)?;
    let mb = import(b)?;
    let r = match op {
        BoolOp::Union => ma.union(&mb),
        BoolOp::Subtract => ma.difference(&mb),
        BoolOp::Intersect => ma.intersection(&mb),
    };
    let st = r.status();
    if st != MError::NoError {
        return Err(map_status(st));
    }
    let vol = r.volume();
    Ok((export(&r), vol))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolOp {
    Union,
    Subtract,
    Intersect,
}

/// Union a set of solids sequentially (used to merge overlapping shells).
pub fn union_all(meshes: &[Mesh]) -> Result<(Mesh, f64), KernelError> {
    if meshes.is_empty() {
        return Err(KernelError::Kernel("union_all with no meshes".into()));
    }
    let mut acc = import(&meshes[0])?;
    for m in &meshes[1..] {
        let other = import(m)?;
        acc = acc.union(&other);
        let st = acc.status();
        if st != MError::NoError {
            return Err(map_status(st));
        }
    }
    let vol = acc.volume();
    Ok((export(&acc), vol))
}

/// Simplify a closed solid (manifold-rust `Manifold::simplify`). The
/// tolerance controls how aggressively short edges are collapsed.
pub fn simplify(mesh: &Mesh, tolerance: f64) -> Result<Mesh, KernelError> {
    let m = import(mesh)?;
    let s = m.simplify(tolerance);
    let st = s.status();
    if st != MError::NoError {
        return Err(map_status(st));
    }
    Ok(export(&s))
}

/// Kernel validity plus self-intersection flag, for benchmarks that want both.
pub fn inspect(mesh: &Mesh) -> Result<KernelInspect, KernelError> {
    let m = import(mesh)?;
    Ok(KernelInspect {
        volume: m.volume(),
        tris: m.num_tri(),
        verts: m.num_vert(),
        self_intersecting: m.has_self_intersections(),
    })
}

/// Generate a closed mesh from a signed distance function via manifold-rust's
/// marching-tetrahedra level set. `f(p) > 0` is inside the solid.
pub fn sdf_level_set<F: Fn(Vec3) -> f64 + Sync>(
    f: F,
    min: Vec3,
    max: Vec3,
    edge_length: f64,
) -> Result<Mesh, KernelError> {
    if edge_length.is_nan() || edge_length <= 0.0 || !min.is_finite() || !max.is_finite() {
        return Err(KernelError::Kernel(
            "invalid SDF bounds or edge length".into(),
        ));
    }
    let bounds = manifold_rust::types::Box::from_points(
        manifold_rust::linalg::Vec3::new(min.x, min.y, min.z),
        manifold_rust::linalg::Vec3::new(max.x, max.y, max.z),
    );
    let imp =
        manifold_rust::sdf::level_set_simple(|p| f(Vec3::new(p.x, p.y, p.z)), bounds, edge_length);
    let m = Manifold::from_impl(imp);
    let st = m.status();
    if st != MError::NoError {
        return Err(map_status(st));
    }
    if m.is_empty() {
        return Err(KernelError::Kernel("SDF produced an empty mesh".into()));
    }
    Ok(export(&m))
}

/// Inward offset of a solid by a ball of `radius` (Minkowski erosion):
/// returns the set of points at distance >= radius from the boundary, or
/// `None` when the solid vanishes at that radius. Uses manifold-rust's convex
/// erosion tree for bounded cost on modest meshes; callers should gate the
/// input triangle count.
pub fn erode_by_ball(mesh: &Mesh, radius: f64, segments: u32) -> Result<Option<Mesh>, KernelError> {
    if !radius.is_finite() || radius <= 0.0 {
        return Err(KernelError::Kernel(
            "erosion radius must be a positive number".into(),
        ));
    }
    let m = import(mesh)?;
    let ball = Manifold::sphere(radius, segments.clamp(4, 32) as i32);
    let Some(inner) = m.try_erode_by_convex(&ball, None, None) else {
        return Ok(None);
    };
    let st = inner.status();
    if st != MError::NoError {
        return Err(map_status(st));
    }
    if inner.is_empty() {
        return Ok(None);
    }
    let out = export(&inner);
    if out.tris.is_empty() || out.positions.is_empty() {
        return Ok(None);
    }
    Ok(Some(out))
}

/// Kernel genus if the mesh is a valid closed manifold solid.
pub fn genus(mesh: &Mesh) -> Result<i32, KernelError> {
    let m = import(mesh)?;
    Ok(m.genus())
}

#[derive(Clone, Copy, Debug)]
pub struct KernelInspect {
    pub volume: f64,
    pub tris: usize,
    pub verts: usize,
    pub self_intersecting: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box(origin: Vec3, size: Vec3) -> Mesh {
        let p = |x: f64, y: f64, z: f64| origin + Vec3::new(x * size.x, y * size.y, z * size.z);
        let positions = vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 0.0, 1.0),
            p(1.0, 0.0, 1.0),
            p(1.0, 1.0, 1.0),
            p(0.0, 1.0, 1.0),
        ];
        let tris = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        Mesh { positions, tris }
    }

    #[test]
    fn imports_and_volumes_a_box() {
        let b = unit_box(Vec3::ZERO, Vec3::new(2.0, 3.0, 4.0));
        let v = validate_with_volume(&b).unwrap();
        assert!((v - 24.0).abs() < 1e-9, "volume {v}");
        assert!(!inspect(&b).unwrap().self_intersecting);
    }

    #[test]
    fn rejects_open_mesh() {
        let mut b = unit_box(Vec3::ZERO, Vec3::splat(1.0));
        b.tris.pop();
        let err = validate(&b).unwrap_err();
        assert!(
            matches!(err, KernelError::NotClosed | KernelError::Kernel(_)),
            "unexpected {err:?}"
        );
    }

    #[test]
    fn union_and_subtract_overlapping_boxes() {
        let a = unit_box(Vec3::ZERO, Vec3::splat(10.0));
        let b = unit_box(Vec3::new(5.0, 2.0, 3.0), Vec3::splat(10.0));
        let (u, vu) = boolean_with_volume(&a, &b, BoolOp::Union).unwrap();
        // overlap: 5 * 8 * 7 = 280
        assert!((vu - 1720.0).abs() < 1e-6, "union volume {vu}");
        let v = validate_with_volume(&u).unwrap();
        assert!((v - 1720.0).abs() < 1e-6);
        let (d, vd) = boolean_with_volume(&a, &b, BoolOp::Subtract).unwrap();
        assert!((vd - 720.0).abs() < 1e-6, "subtract volume {vd}");
        validate(&d).unwrap();
    }
}
