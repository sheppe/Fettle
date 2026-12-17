// SPDX-License-Identifier: MIT
//! Fettle geometry operations for the Phase 2 modeling core: watertight
//! primitives, transforms/snapping, n-ary booleans, plane cut, hollow (offset
//! with an SDF level-set fallback), text emboss, settle on plane, and
//! image-to-lithophane. No UI or file-format dependencies.

pub mod booleans;
pub mod cut;
pub mod emboss;
pub mod hollow;
pub mod primitives;
pub mod relief;
pub mod settle;
pub mod transforms;

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct OpError(pub String);

impl OpError {
    pub fn new(msg: impl Into<String>) -> Self {
        OpError(msg.into())
    }
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for OpError {}

pub type OpResult<T> = Result<T, OpError>;

/// Strict watertight check used by modeling ops before returning a solid.
pub fn is_strict_solid(mesh: &fettle_geom::Mesh) -> bool {
    let d = fettle_geom::diagnose(mesh);
    fettle_geom::strict_watertight(&d)
}

/// Build a scaled copy (uniform about the origin).
pub fn scale_mesh(mesh: &fettle_geom::Mesh, s: f64) -> fettle_geom::Mesh {
    fettle_geom::Mesh {
        positions: mesh.positions.iter().map(|p| *p * s).collect(),
        tris: mesh.tris.clone(),
    }
}

/// Scale x/y about the z axis (keeps z extents exact for cylinders/cones).
pub fn scale_xy(mesh: &fettle_geom::Mesh, s: f64) -> fettle_geom::Mesh {
    fettle_geom::Mesh {
        positions: mesh
            .positions
            .iter()
            .map(|p| fettle_geom::Vec3::new(p.x * s, p.y * s, p.z))
            .collect(),
        tris: mesh.tris.clone(),
    }
}

/// Ensure a closed mesh has positive signed volume (flip all faces if not).
pub fn ensure_positive(mesh: &mut fettle_geom::Mesh) {
    if mesh.signed_volume() < 0.0 {
        for t in &mut mesh.tris {
            t.swap(1, 2);
        }
    }
}

/// Residual fraction of the polyhedral approximation error left after the
/// analytic volume correction on curved primitives (keeps error small at
/// default segment counts while still shrinking as segments grow).
pub(crate) const VOLUME_RESIDUAL: f64 = 0.02;
