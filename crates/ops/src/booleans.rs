// SPDX-License-Identifier: MIT
//! N-ary booleans with 3D Builder semantics:
//! merge = union of all; subtract = primary - union(rest);
//! intersect = fold pairwise in operand order. Empty results are reported as
//! `None` (no object), never as a bogus zero-volume solid.

use crate::{OpError, OpResult};
use fettle_geom::{Mesh, diagnose, strict_watertight};
use fettle_kernel::BoolOp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolKind {
    Merge,
    Subtract,
    Intersect,
}

impl BoolKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BoolKind::Merge => "merge",
            BoolKind::Subtract => "subtract",
            BoolKind::Intersect => "intersect",
        }
    }
}

fn empty_mesh(mesh: &Mesh) -> bool {
    mesh.tris.is_empty() || mesh.positions.is_empty() || mesh.signed_volume() <= 0.0
}

fn check_solid(mesh: &Mesh, what: &str) -> OpResult<()> {
    let d = diagnose(mesh);
    if !strict_watertight(&d) {
        return Err(OpError::new(format!(
            "{what} is not a closed solid mesh (boundary {}, non-manifold edges {}, inconsistent {})",
            d.boundary_edges, d.non_manifold_edges, d.inconsistent_edges
        )));
    }
    fettle_kernel::validate(mesh)
        .map_err(|e| OpError::new(format!("{what} is not a valid solid: {e}")))?;
    Ok(())
}

/// Shared post-boolean validation used by booleans and plane cut: reject empty
/// results, re-orient positive, run bounded boolean cleanup when strict
/// watertightness fails, then enforce strict watertightness and kernel
/// validation. Kept pub(crate) so cut validates its kernel output identically.
pub(crate) fn finish(mesh: Mesh, what: &str) -> OpResult<Option<Mesh>> {
    if empty_mesh(&mesh) {
        return Ok(None);
    }
    let mut mesh = mesh;
    crate::ensure_positive(&mut mesh);
    let mut d = diagnose(&mesh);
    let mut cleaned_applied = false;
    if !strict_watertight(&d) {
        // Kernel re-triangulation can leave residual slivers/tiny loops even
        // for clean inputs; use the same bounded cleanup as CLI `combine`.
        let cleaned = fettle_repair::cleanup_boolean_output(&mesh);
        if cleaned.watertight {
            mesh = cleaned.mesh;
            d = diagnose(&mesh);
            cleaned_applied = true;
        }
    }
    if !strict_watertight(&d) {
        return Err(OpError::new(format!(
            "{what} produced a mesh that is not strict watertight"
        )));
    }
    let inspect = fettle_kernel::inspect(&mesh)
        .map_err(|e| OpError::new(format!("{what} output failed kernel validation: {e}")))?;
    if inspect.self_intersecting && !cleaned_applied {
        return Err(OpError::new(format!(
            "{what} produced a self-intersecting result"
        )));
    }
    Ok(Some(mesh))
}

/// Apply an n-ary boolean. `operands[0]` is the primary. Requires >= 2 meshes.
pub fn nary_boolean(kind: BoolKind, meshes: &[Mesh]) -> OpResult<Option<Mesh>> {
    if meshes.len() < 2 {
        return Err(OpError::new("boolean needs at least 2 solids"));
    }
    for (i, m) in meshes.iter().enumerate() {
        check_solid(m, &format!("operand {}", i + 1))?;
    }
    let primary = &meshes[0];
    let rest = &meshes[1..];
    let result = match kind {
        BoolKind::Merge => {
            let (m, _) = fettle_kernel::union_all(meshes)
                .map_err(|e| OpError::new(format!("boolean merge failed: {e}")))?;
            m
        }
        BoolKind::Subtract => {
            let (u, _) = fettle_kernel::union_all(rest).map_err(|e| {
                OpError::new(format!("boolean subtract failed to union operands: {e}"))
            })?;
            if empty_mesh(&u) {
                primary.clone()
            } else {
                fettle_kernel::boolean(primary, &u, BoolOp::Subtract)
                    .map_err(|e| OpError::new(format!("boolean subtract failed: {e}")))?
            }
        }
        BoolKind::Intersect => {
            let mut acc = primary.clone();
            for (i, op) in rest.iter().enumerate() {
                if empty_mesh(&acc) {
                    return Ok(None);
                }
                let next = fettle_kernel::boolean(&acc, op, BoolOp::Intersect)
                    .map_err(|e| OpError::new(format!("boolean intersect failed: {e}")))?;
                if empty_mesh(&next) {
                    return Ok(None);
                }
                acc = next;
                let _ = i;
            }
            acc
        }
    };
    finish(result, &format!("boolean {}", kind.as_str()))
}

pub fn merge(meshes: &[Mesh]) -> OpResult<Option<Mesh>> {
    nary_boolean(BoolKind::Merge, meshes)
}

pub fn subtract(meshes: &[Mesh]) -> OpResult<Option<Mesh>> {
    nary_boolean(BoolKind::Subtract, meshes)
}

pub fn intersect(meshes: &[Mesh]) -> OpResult<Option<Mesh>> {
    nary_boolean(BoolKind::Intersect, meshes)
}
