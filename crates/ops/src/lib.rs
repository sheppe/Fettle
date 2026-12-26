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

/// Stable failure cause carried by modelling operations so callers (scene/UI,
/// CLI, JSON reports) can map causes to fixed copy without substring matching.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpReason {
    #[default]
    Other,
    /// A boolean operand is not a closed solid.
    OperandNotClosed,
    /// A boolean result would self-intersect (new intersections, not inherited).
    SelfIntersectingResult,
    /// The shape kernel could not handle the geometry.
    KernelRejectedGeometry,
}

impl OpReason {
    pub fn code(self) -> &'static str {
        match self {
            OpReason::Other => "boolean_failed",
            OpReason::OperandNotClosed => "operand_not_closed",
            OpReason::SelfIntersectingResult => "self_intersecting_result",
            OpReason::KernelRejectedGeometry => "kernel_rejected_geometry",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpError {
    pub message: String,
    pub reason: OpReason,
}

impl OpError {
    pub fn new(msg: impl Into<String>) -> Self {
        OpError {
            message: msg.into(),
            reason: OpReason::Other,
        }
    }

    pub fn with_reason(msg: impl Into<String>, reason: OpReason) -> Self {
        OpError {
            message: msg.into(),
            reason,
        }
    }
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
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
