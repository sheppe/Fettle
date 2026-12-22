// SPDX-License-Identifier: MIT
//! Mesh simplification via manifold-rust's topology collapse, with a target
//! triangle count and a volume-error guard (<=1%).

use fettle_geom::{Mesh, diagnose, strict_watertight};
use fettle_kernel::decimate::{Decimator, ToleranceDecimator};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug)]
pub struct SimplifyOutcome {
    pub mesh: Mesh,
    pub before_triangles: usize,
    pub after_triangles: usize,
    pub reduction_pct: f64,
    pub volume_change_pct: f64,
}

/// Simplify `mesh` so the triangle count is at most `target_tris`. Uses a
/// bisection over manifold-rust's collapse tolerance, picks the minimal
/// tolerance that reaches the target, and rejects results whose volume change
/// exceeds 1%. The output is a closed manifold solid (kernel-exported).
pub fn simplify_to_target(mesh: &Mesh, target_tris: usize) -> Result<SimplifyOutcome, String> {
    let before = mesh.tris.len();
    if before == 0 {
        return Err("mesh has no triangles".into());
    }
    if target_tris == 0 {
        return Err("target triangle count must be >= 1".into());
    }
    let volume_before = mesh.signed_volume();
    if volume_before.is_nan() || volume_before <= 0.0 {
        return Err("mesh is not a closed positive-volume solid".into());
    }
    if target_tris >= before {
        return Ok(SimplifyOutcome {
            mesh: mesh.clone(),
            before_triangles: before,
            after_triangles: before,
            reduction_pct: 0.0,
            volume_change_pct: 0.0,
        });
    }
    // Decimator seam (Phase 3.7): tolerance bisection lives in the kernel's
    // `ToleranceDecimator`; guards below remain caller-side and unchanged.
    // Round 1 keeps the synchronous signature with a no-op progress callback
    // and a never-flipped cancel token (zero behaviour change).
    let no_progress = |_: f64| {};
    let cancel = AtomicBool::new(false);
    let mut out = match ToleranceDecimator.decimate(mesh, target_tris, &no_progress, &cancel) {
        Ok(m) => m,
        Err(fettle_kernel::KernelError::Kernel(msg))
            if msg.starts_with("target ") || msg.starts_with("simplification did not reach") =>
        {
            // Preserve the pre-seam domain-error copy exactly.
            return Err(msg);
        }
        Err(e) => return Err(format!("kernel could not simplify the mesh: {e}")),
    };
    let volume_after = out.signed_volume();
    let mut vol_change = ((volume_after - volume_before).abs() / volume_before.abs()) * 100.0;
    if vol_change.is_nan() || vol_change > 1.0 {
        return Err(format!(
            "volume change {vol_change:.2}% exceeds the 1% limit"
        ));
    }
    // Strict watertight guard (product rule: never report success on a
    // non-watertight decimation). Kernel simplify can leave tiny residual
    // boundary/degenerate/non-manifold-vertex defects on real meshes; reuse
    // the same bounded cleanup as boolean outputs (deep repair with kernel
    // validation deferred), then enforce the strict definition. If cleanup
    // still leaves any defect, fail honestly and leave the caller's original
    // mesh/scene untouched.
    let mut diag = diagnose(&out);
    if !strict_watertight(&diag) {
        let cleaned = crate::cleanup_boolean_output(&out);
        if cleaned.watertight {
            let cleaned_diag = diagnose(&cleaned.mesh);
            if strict_watertight(&cleaned_diag) {
                out = cleaned.mesh;
                diag = cleaned_diag;
            }
        }
    }
    if !strict_watertight(&diag) {
        return Err(
            "the simplified mesh was not watertight — the original mesh is unchanged".into(),
        );
    }
    // Cleanup can nudge the surface; re-check the volume guard on the final mesh.
    let volume_after = out.signed_volume();
    vol_change = ((volume_after - volume_before).abs() / volume_before.abs()) * 100.0;
    if vol_change.is_nan() || vol_change > 1.0 {
        return Err(format!(
            "volume change {vol_change:.2}% exceeds the 1% limit"
        ));
    }
    if fettle_kernel::validate(&out).is_err() {
        return Err("simplified mesh failed kernel validation".into());
    }
    let after = out.tris.len();
    Ok(SimplifyOutcome {
        mesh: out,
        before_triangles: before,
        after_triangles: after,
        reduction_pct: 100.0 * (before - after) as f64 / before as f64,
        volume_change_pct: vol_change,
    })
}

/// Keep `ratio` of the input triangles (0 < ratio < 1).
pub fn simplify_ratio(mesh: &Mesh, ratio: f64) -> Result<SimplifyOutcome, String> {
    if !(ratio > 0.0 && ratio < 1.0) {
        return Err("ratio must be between 0 and 1".into());
    }
    let target = ((mesh.tris.len() as f64) * ratio).floor() as usize;
    let target = target.max(1);
    simplify_to_target(mesh, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::icosphere;
    use fettle_geom::{diagnose, strict_watertight};

    #[test]
    fn icosphere_reduced_by_at_least_half_within_one_percent_volume() {
        let m = icosphere(10.0, 4); // 5120 triangles
        let out = simplify_ratio(&m, 0.5).expect("simplify 50%");
        assert!(
            out.after_triangles <= out.before_triangles / 2,
            "{} -> {}",
            out.before_triangles,
            out.after_triangles
        );
        assert!(out.volume_change_pct <= 1.0, "{}", out.volume_change_pct);
        let d = diagnose(&out.mesh);
        assert!(strict_watertight(&d), "{d:?}");
        assert!(fettle_kernel::validate(&out.mesh).is_ok());
    }

    #[test]
    fn impossible_target_is_rejected() {
        let m = icosphere(10.0, 2); // 320 tris
        assert!(simplify_to_target(&m, 4).is_err());
    }

    fn hash3(x: f64, y: f64, z: f64, seed: u64) -> f64 {
        let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for v in [x, y, z] {
            h ^= (v * 100_000.0).round() as i64 as u64;
            h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            h ^= h >> 27;
        }
        ((h & 0xffff) as f64 / 32767.5) - 1.0
    }

    fn noisy_grid(n: usize, amp: f64, seed: u64) -> Mesh {
        let mut mesh = fettle_geom::shapes::grid_cube(n, n as f64);
        for p in &mut mesh.positions {
            let s = 1.0 + amp * hash3(p.x, p.y, p.z, seed);
            p.x *= s;
            p.y *= s;
            p.z *= s;
        }
        let (welded, _) = fettle_geom::weld_exact(&mesh);
        welded
    }

    #[test]
    fn tolerance_outputs_match_phase36_baseline_exactly() {
        // Captured from baseline HEAD e052bd7 before the decimator seam was
        // extracted; proves the move is output- and error-identical.
        let ico = icosphere(10.0, 4);
        let out = simplify_ratio(&ico, 0.5).expect("ico .5");
        assert_eq!(out.before_triangles, 5120);
        assert_eq!(out.after_triangles, 2240);
        assert!((out.reduction_pct - 56.25).abs() < 1e-12);
        assert!((out.volume_change_pct - 0.437145).abs() < 5e-6);
        assert_eq!(
            simplify_ratio(&ico, 0.25).unwrap_err(),
            "volume change 1.55% exceeds the 1% limit"
        );
        assert_eq!(
            simplify_to_target(&ico, 0).unwrap_err(),
            "target triangle count must be >= 1"
        );
        let id = simplify_to_target(&ico, 6000).expect("target>=input identity");
        assert_eq!(id.before_triangles, 5120);
        assert_eq!(id.after_triangles, 5120);
        assert_eq!(id.reduction_pct, 0.0);
        assert_eq!(id.volume_change_pct, 0.0);
        let raw = fettle_geom::shapes::grid_cube(32, 10.0);
        let (g, _) = fettle_geom::weld_exact(&raw);
        let gs = simplify_ratio(&g, 0.5).expect("grid32 .5");
        assert_eq!(gs.before_triangles, 12288);
        assert_eq!(gs.after_triangles, 12);
        assert_eq!(gs.volume_change_pct, 0.0);
        let n = noisy_grid(18, 0.05, 3);
        let ns = simplify_ratio(&n, 0.5).expect("noisy .5");
        assert_eq!(ns.before_triangles, 3888);
        assert_eq!(ns.after_triangles, 1944);
        assert!((ns.volume_change_pct - 0.017297).abs() < 5e-6);
        assert_eq!(
            simplify_ratio(&n, 0.4).unwrap_err(),
            "the simplified mesh was not watertight — the original mesh is unchanged"
        );
    }

    #[test]
    fn non_watertight_decimation_is_cleaned_or_rejected_honestly() {
        // Deterministic noisy grid whose kernel decimation at ratio 0.4 leaves
        // residual boundary/degenerate/non-manifold-vertex defects (empirically
        // boundary 6, non-manifold vertices 6, degenerate 2 before the guard).
        let m = noisy_grid(18, 0.05, 3);
        assert_eq!(m.tris.len(), 3888);
        assert!(strict_watertight(&diagnose(&m)));
        let res = simplify_ratio(&m, 0.4);
        match res {
            Ok(out) => {
                let d = diagnose(&out.mesh);
                assert!(
                    strict_watertight(&d),
                    "simplify must never return a non-watertight mesh: {d:?}"
                );
                assert!(out.volume_change_pct <= 1.0);
            }
            Err(e) => {
                assert!(
                    e.contains("the simplified mesh was not watertight"),
                    "unexpected simplify error: {e}"
                );
                assert!(
                    e.contains("the original mesh is unchanged"),
                    "error must state the original is unchanged: {e}"
                );
            }
        }
        // A less aggressive ratio on the same fixture succeeds and stays strict.
        let ok = simplify_ratio(&m, 0.5).expect("ratio 0.5 should succeed");
        assert!(strict_watertight(&diagnose(&ok.mesh)));
    }

    #[test]
    fn subdivided_grid_cube_simplifies_after_weld() {
        // 32x32 quads per face = 12,288 triangles; the raw grid_cube has
        // duplicate seam vertices, so weld first (as import/repair does).
        let raw = fettle_geom::shapes::grid_cube(32, 10.0);
        assert_eq!(raw.tris.len(), 12_288);
        let (m, _) = fettle_geom::weld_exact(&raw);
        let out = simplify_ratio(&m, 0.5).expect("grid32 simplify 50%");
        assert!(
            out.after_triangles <= out.before_triangles / 2,
            "{} -> {}",
            out.before_triangles,
            out.after_triangles
        );
        assert!(out.volume_change_pct <= 1.0, "{}", out.volume_change_pct);
        let d = diagnose(&out.mesh);
        assert!(strict_watertight(&d), "{d:?}");
        assert!(fettle_kernel::validate(&out.mesh).is_ok());
    }
}
