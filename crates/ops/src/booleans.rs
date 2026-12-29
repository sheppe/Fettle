// SPDX-License-Identifier: MIT
//! N-ary booleans with 3D Builder semantics:
//! merge = union of all; subtract = primary - union(rest);
//! intersect = fold pairwise in operand order. Empty results are reported as
//! `None` (no object), never as a bogus zero-volume solid.

use crate::{OpError, OpReason, OpResult};
use fettle_geom::{Mesh, Vec3, diagnose, find_intersecting_pairs, strict_watertight};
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
        return Err(OpError::with_reason(
            format!(
                "{what} is not a closed solid mesh (boundary {}, non-manifold edges {}, inconsistent {})",
                d.boundary_edges, d.non_manifold_edges, d.inconsistent_edges
            ),
            OpReason::OperandNotClosed,
        ));
    }
    fettle_kernel::validate(mesh).map_err(|e| {
        OpError::with_reason(
            format!("{what} is not a valid solid: {e}"),
            OpReason::KernelRejectedGeometry,
        )
    })?;
    Ok(())
}

/// Outcome of a boolean before names are attached: the result mesh (if not
/// empty) plus the operand indices whose inherited self-intersections remain in
/// it (0-based, matching the input order). Callers use the indices to emit the
/// UX inherited-intersections note without re-scanning geometry.
#[derive(Clone, Debug)]
pub struct BooleanResult {
    pub mesh: Option<Mesh>,
    pub inherited_operands: Vec<usize>,
}

const PAIR_AUDIT_CAP: usize = 100_000;

type TriKey = [[i64; 3]; 3];
type PairKey = (TriKey, TriKey);

fn quantized(p: Vec3) -> [i64; 3] {
    [
        (p.x * 1e6).round() as i64,
        (p.y * 1e6).round() as i64,
        (p.z * 1e6).round() as i64,
    ]
}

fn triangle_key(mesh: &Mesh, face: u32) -> TriKey {
    let t = mesh.tris[face as usize];
    let mut keys = [
        quantized(mesh.positions[t[0] as usize]),
        quantized(mesh.positions[t[1] as usize]),
        quantized(mesh.positions[t[2] as usize]),
    ];
    keys.sort_unstable();
    keys
}

fn pair_key(mesh: &Mesh, pair: (u32, u32)) -> PairKey {
    let a = triangle_key(mesh, pair.0);
    let b = triangle_key(mesh, pair.1);
    if a <= b { (a, b) } else { (b, a) }
}

/// Conservatively verify that every self-intersecting pair in a strict result
/// is geometrically inherited from an operand. Returns the contributing
/// operand indices, or `None` when any result pair is unexplained (a new
/// self-intersection) or the pair audit hits its safety cap.
///
/// Strict results matched by exact triangle coordinates (pair keys). Results
/// whose topology needed the bounded cleanup pass may have had sliver vertices
/// collapsed, shifting a handful of inherited triangles slightly; for those,
/// an unmatched pair is accepted only when both of its triangle centroids lie
/// within a small scale-relative tolerance of the same operand pair.
fn inherited_intersections(result: &Mesh, operands: &[&Mesh], cleaned: bool) -> Option<Vec<usize>> {
    let result_pairs = find_intersecting_pairs(result, None, PAIR_AUDIT_CAP);
    if result_pairs.len() >= PAIR_AUDIT_CAP {
        // Unverified volume of intersections: conservatively treat as new.
        return None;
    }
    if result_pairs.is_empty() {
        let mut flagged = Vec::new();
        for (i, op) in operands.iter().enumerate() {
            match fettle_kernel::inspect(op) {
                Ok(info) if info.self_intersecting => flagged.push(i),
                Ok(_) => {}
                // Cannot attribute an unverified kernel-flagged result.
                Err(_) => return None,
            }
        }
        return if flagged.is_empty() {
            None
        } else {
            Some(flagged)
        };
    }
    let mut allowed: std::collections::HashSet<PairKey> = std::collections::HashSet::new();
    let mut sources: Vec<usize> = Vec::new();
    let mut source_sets: Vec<std::collections::HashSet<PairKey>> = Vec::new();
    // Fuzzy pair table for cleanup-shifted geometry: (local source index,
    // centroid of triangle 0, centroid of triangle 1).
    let mut fuzzy_pairs: Vec<(usize, Vec3, Vec3)> = Vec::new();
    for (i, mesh) in operands.iter().enumerate() {
        let pairs = find_intersecting_pairs(mesh, None, PAIR_AUDIT_CAP);
        if pairs.len() >= PAIR_AUDIT_CAP {
            return None;
        }
        if pairs.is_empty() {
            continue;
        }
        let local_source = sources.len();
        let mut keys = std::collections::HashSet::with_capacity(pairs.len());
        for &p in &pairs {
            let k = pair_key(mesh, p);
            if cleaned {
                fuzzy_pairs.push((
                    local_source,
                    tri_centroid(mesh, p.0),
                    tri_centroid(mesh, p.1),
                ));
            }
            keys.insert(k);
            allowed.insert(k);
        }
        sources.push(i);
        source_sets.push(keys);
    }
    let tol = (result.bbox().diagonal() * 1e-3).max(1e-4);
    // Spatial hash of fuzzy operand pair centroids for bounded lookup.
    let cell_of = |p: Vec3| -> (i64, i64, i64) {
        (
            (p.x / tol).floor() as i64,
            (p.y / tol).floor() as i64,
            (p.z / tol).floor() as i64,
        )
    };
    let mut grid: std::collections::HashMap<(i64, i64, i64), Vec<usize>> =
        std::collections::HashMap::new();
    if cleaned {
        for (pid, &(_, c0, c1)) in fuzzy_pairs.iter().enumerate() {
            grid.entry(cell_of(c0)).or_default().push(pid);
            grid.entry(cell_of(c1)).or_default().push(pid);
        }
    }
    let nearby = |c: Vec3| -> Vec<usize> {
        let (gx, gy, gz) = cell_of(c);
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = grid.get(&(gx + dx, gy + dy, gz + dz)) {
                        for &pid in list {
                            let (_, a, b) = fuzzy_pairs[pid];
                            if (c - a).length() <= tol || (c - b).length() <= tol {
                                out.push(pid);
                            }
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    };
    let mut matched = vec![false; sources.len()];
    for p in &result_pairs {
        let k = pair_key(result, *p);
        if allowed.contains(&k) {
            for (si, set) in source_sets.iter().enumerate() {
                if set.contains(&k) {
                    matched[si] = true;
                }
            }
            continue;
        }
        if !cleaned {
            return None;
        }
        let c0 = tri_centroid(result, p.0);
        let c1 = tri_centroid(result, p.1);
        let n0 = nearby(c0);
        if n0.is_empty() {
            return None;
        }
        let n1 = nearby(c1);
        let mut found = false;
        for &pid in &n0 {
            if n1.binary_search(&pid).is_ok() {
                matched[fuzzy_pairs[pid].0] = true;
                found = true;
            }
        }
        if !found {
            return None;
        }
    }
    let contributors: Vec<usize> = sources
        .into_iter()
        .zip(matched)
        .filter_map(|(i, m)| m.then_some(i))
        .collect();
    if contributors.is_empty() {
        None
    } else {
        Some(contributors)
    }
}

fn tri_centroid(mesh: &Mesh, face: u32) -> Vec3 {
    let t = mesh.tris[face as usize];
    (mesh.positions[t[0] as usize] + mesh.positions[t[1] as usize] + mesh.positions[t[2] as usize])
        / 3.0
}

/// Shared post-boolean validation used by booleans and plane cut: reject empty
/// results, re-orient positive, run bounded boolean cleanup when strict
/// watertightness fails, enforce strict watertightness and kernel validation,
/// and apply D-F9-1's inherited-self-intersection policy (never block on an
/// operand's own defect; explicitly report it; reject new intersections).
pub(crate) fn finish(mesh: Mesh, what: &str, operands: &[&Mesh]) -> OpResult<BooleanResult> {
    if empty_mesh(&mesh) {
        return Ok(BooleanResult {
            mesh: None,
            inherited_operands: Vec::new(),
        });
    }
    let mut mesh = mesh;
    crate::ensure_positive(&mut mesh);
    let mut d = diagnose(&mesh);
    let mut cleaned = false;
    if !strict_watertight(&d) {
        // Kernel re-triangulation can leave residual slivers/tiny loops even
        // for clean inputs; use the same bounded cleanup as CLI `combine`.
        // Cleanup is only for topology, never merely because a strict result
        // carries inherited self-intersections (it cannot remove those and can
        // corrupt legitimate internal cavities).
        let outcome = fettle_repair::cleanup_boolean_output(&mesh);
        if outcome.watertight {
            mesh = outcome.mesh;
            d = diagnose(&mesh);
            cleaned = true;
        }
    }
    if !strict_watertight(&d) {
        return Err(OpError::with_reason(
            format!("{what} produced a mesh that is not strict watertight"),
            OpReason::KernelRejectedGeometry,
        ));
    }
    let inspect = fettle_kernel::inspect(&mesh).map_err(|e| {
        OpError::with_reason(
            format!("{what} output failed kernel validation: {e}"),
            OpReason::KernelRejectedGeometry,
        )
    })?;
    let inherited_operands = if inspect.self_intersecting {
        match inherited_intersections(&mesh, operands, cleaned) {
            Some(sources) => sources,
            None => {
                return Err(OpError::with_reason(
                    format!("{what} produced a self-intersecting result"),
                    OpReason::SelfIntersectingResult,
                ));
            }
        }
    } else {
        Vec::new()
    };
    Ok(BooleanResult {
        mesh: Some(mesh),
        inherited_operands,
    })
}

/// Decision for a combine/boolean-repair operand after repair (D-F13-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperandGateDecision {
    Proceed,
    /// Only pre-existing self-intersections remain; proceed and let the
    /// inherited-intersections note path fire with this pair count.
    ProceedWithInheritedSelfIntersections {
        pairs: usize,
    },
    /// A blocking issue remains; report `remaining` issues of `category`
    /// (None when the report has no categorized blocking issue).
    Block {
        remaining: usize,
        category: Option<String>,
    },
}

/// Shared combine operand-repair gate (D-F9-1 / D-F13-10).
///
/// Residual self-intersections that were already present before repair
/// (`pre.self_intersections_checked && pre.self_intersections > 0`) never block
/// a boolean as long as the repaired mesh is strict-watertight and no other
/// blocking issue remains and the post count is non-zero/checked. New
/// self-intersections (`pre == 0`, `post > 0`) and every other blocking issue
/// still block; unchecked post diagnostics are treated as blocking.
pub fn operand_repair_gate(report: &fettle_repair::RepairReport) -> OperandGateDecision {
    let blocking: Vec<&fettle_repair::ReportIssue> = report
        .issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .collect();
    let pre_pairs = report.pre.self_intersections_checked && report.pre.self_intersections > 0;
    let post_pairs = report.post.self_intersections_checked && report.post.self_intersections > 0;
    if report.result.issues_remaining == 0 && report.result.watertight {
        if report.post.self_intersections_checked
            && report.post.self_intersections > 0
            && !pre_pairs
        {
            // Genuinely new self-intersections must block even if the repair
            // report did not carry a blocking issue block.
            return OperandGateDecision::Block {
                remaining: 1,
                category: Some("self_intersections".to_string()),
            };
        }
        return OperandGateDecision::Proceed;
    }
    let only_inherited_self = report.result.watertight
        && report.result.issues_remaining > 0
        && !blocking.is_empty()
        && blocking.iter().all(|i| i.category == "self_intersections")
        && pre_pairs
        && post_pairs;
    if only_inherited_self {
        return OperandGateDecision::ProceedWithInheritedSelfIntersections {
            pairs: report.post.self_intersections,
        };
    }
    OperandGateDecision::Block {
        remaining: report.result.issues_remaining.max(1),
        category: blocking.first().map(|i| i.category.clone()),
    }
}

/// UX D-F9-1 inherited-self-intersections note (target order, straight quotes).
pub fn inherited_self_intersections_note(names: &[String], indices: &[usize]) -> Option<String> {
    let mut idx: Vec<usize> = indices.to_vec();
    idx.sort_unstable();
    idx.dedup();
    let quoted: Vec<String> = idx
        .iter()
        .filter_map(|&i| names.get(i))
        .map(|n| format!("\"{n}\""))
        .collect();
    let joined = match quoted.len() {
        0 => return None,
        1 => quoted[0].clone(),
        2 => format!("{} and {}", quoted[0], quoted[1]),
        n => format!("{} and {}", quoted[..n - 1].join(", "), quoted[n - 1]),
    };
    Some(format!(
        "Note: the result inherits self-intersections from {joined}."
    ))
}

/// Run the boolean post-processing policy (strict check, topology cleanup only
/// when needed, kernel validation, inherited-vs-new self-intersection audit)
/// on an already-computed boolean result. Shared with CLI `combine`, which
/// drives the kernel directly.
pub fn finish_result(mesh: Mesh, kind: BoolKind, operands: &[&Mesh]) -> OpResult<BooleanResult> {
    finish(mesh, &format!("boolean {}", kind.as_str()), operands)
}

/// Apply an n-ary boolean and report inherited self-intersection sources.
/// `operands[0]` is the primary. Requires >= 2 meshes.
pub fn nary_boolean_detailed(kind: BoolKind, meshes: &[Mesh]) -> OpResult<BooleanResult> {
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
            let (m, _) = fettle_kernel::union_all(meshes).map_err(|e| {
                OpError::with_reason(
                    format!("boolean merge failed: {e}"),
                    OpReason::KernelRejectedGeometry,
                )
            })?;
            m
        }
        BoolKind::Subtract => {
            let (u, _) = fettle_kernel::union_all(rest).map_err(|e| {
                OpError::with_reason(
                    format!("boolean subtract failed to union operands: {e}"),
                    OpReason::KernelRejectedGeometry,
                )
            })?;
            if empty_mesh(&u) {
                primary.clone()
            } else {
                fettle_kernel::boolean(primary, &u, BoolOp::Subtract).map_err(|e| {
                    OpError::with_reason(
                        format!("boolean subtract failed: {e}"),
                        OpReason::KernelRejectedGeometry,
                    )
                })?
            }
        }
        BoolKind::Intersect => {
            let mut acc = primary.clone();
            for op in rest {
                if empty_mesh(&acc) {
                    return Ok(BooleanResult {
                        mesh: None,
                        inherited_operands: Vec::new(),
                    });
                }
                let next = fettle_kernel::boolean(&acc, op, BoolOp::Intersect).map_err(|e| {
                    OpError::with_reason(
                        format!("boolean intersect failed: {e}"),
                        OpReason::KernelRejectedGeometry,
                    )
                })?;
                if empty_mesh(&next) {
                    return Ok(BooleanResult {
                        mesh: None,
                        inherited_operands: Vec::new(),
                    });
                }
                acc = next;
            }
            acc
        }
    };
    let operand_refs: Vec<&Mesh> = meshes.iter().collect();
    finish(result, &format!("boolean {}", kind.as_str()), &operand_refs)
}

/// Apply an n-ary boolean (compatibility wrapper; drops the inherited-note
/// attribution). Callers that surface user output should use
/// [`nary_boolean_detailed`].
pub fn nary_boolean(kind: BoolKind, meshes: &[Mesh]) -> OpResult<Option<Mesh>> {
    nary_boolean_detailed(kind, meshes).map(|r| r.mesh)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn overlapping_cubes(by: Vec3) -> Mesh {
        let a = crate::primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
        let mut b = crate::primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
        for p in &mut b.positions {
            *p += by;
        }
        let base = a.positions.len() as u32;
        let mut positions = a.positions.clone();
        positions.extend(b.positions.iter().copied());
        let mut tris = a.tris.clone();
        tris.extend(
            b.tris
                .iter()
                .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
        );
        Mesh { positions, tris }
    }

    #[test]
    fn cleanup_shifted_inherited_pairs_require_fuzzy_scale_tolerance() {
        let operand = overlapping_cubes(Vec3::new(3.0, 4.0, 2.5));
        let mut result = operand.clone();
        for p in &mut result.positions {
            *p += Vec3::splat(0.01);
        }
        assert!(inherited_intersections(&result, &[&operand], false).is_none());
        assert_eq!(
            inherited_intersections(&result, &[&operand], true),
            Some(vec![0])
        );
        let mut far = result.clone();
        for p in &mut far.positions {
            *p += Vec3::new(5.0, 0.0, 0.0);
        }
        assert!(inherited_intersections(&far, &[&operand], true).is_none());
    }
}
