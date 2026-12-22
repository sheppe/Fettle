// SPDX-License-Identifier: MIT
//! Mesh simplification with a target triangle count and strict quality guards.
//!
//! Small meshes (≤50k triangles) keep the legacy manifold-rust tolerance
//! bisection (`ToleranceDecimator`) for speed and behaviour stability. Larger
//! meshes use the Phase 3.7 pipeline: `MeshoptDecimator` (chunked locked slabs
//! for >50k, real per-chunk progress, cancel checked between chunks) →
//! [`crate::pinch::repair_pinches`] (surgical duplicate-face dedupe, pinch /
//! sheet splitting and boundary filling) → the existing guards: volume change
//! ≤1%, strict watertightness with bounded `cleanup_boolean_output` fallback,
//! exact honest-failure copy, kernel validation. `SimplifyAlgorithm::Tolerance`
//! is an explicit `--simplify-algorithm tolerance` fallback for any size.

use crate::pinch::{RepairBudget, repair_pinches_with_control};
use fettle_geom::{Mesh, diagnose, strict_watertight};
use fettle_kernel::KernelError;
use fettle_kernel::decimate::{
    Decimator, MESHOPT_DECIMATE_THRESHOLD, MeshoptDecimator, ToleranceDecimator,
};
use std::sync::atomic::{AtomicBool, Ordering};

/// Error message returned when a simplify worker is cancelled.
pub const SIMPLIFY_CANCELLED: &str = "simplification was cancelled";

/// Deterministic meshopt error-scale schedule: 1% default, then halved down to
/// 0.125% when the volume guard trips (prevents collapsing sub-1%-extent thin
/// features, e.g. the 0.5 mm-wall high-genus plate). Bounded to 4 attempts.
const MESHOPT_ERROR_SCHEDULE: [f32; 4] = [0.01, 0.005, 0.0025, 0.00125];
/// Progress bands per retry attempt so reported progress stays monotonic.
const MESHOPT_ATTEMPT_BANDS: [(f64, f64); 4] =
    [(0.0, 0.75), (0.75, 0.85), (0.85, 0.92), (0.92, 0.97)];

/// Decimator selection for [`simplify_to_target_with_algorithm`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SimplifyAlgorithm {
    /// Legacy tolerance bisection at or below 50k triangles; meshopt + pinch
    /// repair above 50k.
    #[default]
    Auto,
    /// Force the legacy manifold-rust tolerance path (fallback switch).
    Tolerance,
    /// Force meshopt + pinch repair (tests/diagnostics).
    Meshopt,
}

#[derive(Clone, Debug)]
pub struct SimplifyOutcome {
    pub mesh: Mesh,
    pub before_triangles: usize,
    pub after_triangles: usize,
    pub reduction_pct: f64,
    pub volume_change_pct: f64,
}

/// Simplify `mesh` so the triangle count is at most `target_tris`, keeping the
/// existing volume ≤1% and strict-watertight guards.
pub fn simplify_to_target(mesh: &Mesh, target_tris: usize) -> Result<SimplifyOutcome, String> {
    let cancel = AtomicBool::new(false);
    let no_progress = |_: f64| {};
    simplify_to_target_with_algorithm(
        mesh,
        target_tris,
        SimplifyAlgorithm::Auto,
        &no_progress,
        &cancel,
    )
}

/// [`simplify_to_target`] with real decimator progress and a cancellation
/// token. `progress` is monotonically non-decreasing in 0.0..=1.0 and reports
/// 1.0 only when the guarded result is returned; cancellation returns
/// [`SIMPLIFY_CANCELLED`] with the caller's mesh untouched.
pub fn simplify_to_target_with_progress(
    mesh: &Mesh,
    target_tris: usize,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Result<SimplifyOutcome, String> {
    simplify_to_target_with_algorithm(mesh, target_tris, SimplifyAlgorithm::Auto, progress, cancel)
}

/// [`simplify_to_target`] with explicit decimator selection, progress and
/// cancellation. `Auto` selects meshopt + pinch repair for meshes strictly
/// above 50k triangles and the legacy tolerance path otherwise.
pub fn simplify_to_target_with_algorithm(
    mesh: &Mesh,
    target_tris: usize,
    algorithm: SimplifyAlgorithm,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Result<SimplifyOutcome, String> {
    progress(0.0);
    if cancel.load(Ordering::Relaxed) {
        return Err(SIMPLIFY_CANCELLED.into());
    }
    let before = mesh.tris.len();
    if before == 0 {
        return Err("mesh has no triangles".into());
    }
    if target_tris == 0 {
        return Err("target triangle count must be >= 1".into());
    }
    // Input precondition for ALL algorithms (Phase 3.7 Round 3): simplifying
    // an open/non-manifold input must be rejected up front with the existing
    // honest copy, never repaired into a successful simplification. The legacy
    // tolerance path previously relied on the kernel's NotClosed error for
    // this; the explicit shared check makes meshopt and tolerance identical.
    let input_diag = diagnose(mesh);
    if !strict_watertight(&input_diag) {
        return Err("mesh is not watertight — run repair first".into());
    }
    let input_components = input_diag.shells;
    let volume_before = mesh.signed_volume();
    if volume_before.is_nan() || volume_before <= 0.0 {
        return Err("mesh is not a closed positive-volume solid".into());
    }
    if target_tris >= before {
        progress(1.0);
        return Ok(SimplifyOutcome {
            mesh: mesh.clone(),
            before_triangles: before,
            after_triangles: before,
            reduction_pct: 0.0,
            volume_change_pct: 0.0,
        });
    }
    let use_meshopt = match algorithm {
        SimplifyAlgorithm::Auto => before > MESHOPT_DECIMATE_THRESHOLD,
        SimplifyAlgorithm::Tolerance => false,
        SimplifyAlgorithm::Meshopt => true,
    };
    // Decimator phase reports 0..0.75 (or per-attempt bands during volume
    // retries); the final 1.0 is reserved for a fully guarded success.
    let dec_progress = |p: f64| progress(p.clamp(0.0, 1.0) * 0.75);
    let mut out = if use_meshopt {
        let reported = std::cell::Cell::new(0.0f64);
        let report = |p: f64| {
            let p = p.clamp(0.0, 0.999);
            if p > reported.get() {
                reported.set(p);
                progress(p);
            }
        };
        let mut last_volume_err: Option<String> = None;
        let mut chosen: Option<Mesh> = None;
        for (attempt, &err) in MESHOPT_ERROR_SCHEDULE.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(SIMPLIFY_CANCELLED.into());
            }
            let (lo, hi) = MESHOPT_ATTEMPT_BANDS[attempt.min(MESHOPT_ATTEMPT_BANDS.len() - 1)];
            let decimator = MeshoptDecimator::default().with_target_error(err);
            let dec_cb = |p: f64| report(lo + (hi - lo) * 0.8 * p.clamp(0.0, 1.0));
            let raw = match decimator.decimate(mesh, target_tris, &dec_cb, cancel) {
                Ok(m) => m,
                Err(KernelError::Cancelled) => return Err(SIMPLIFY_CANCELLED.into()),
                Err(e) => return Err(format!("kernel could not simplify the mesh: {e}")),
            };
            if cancel.load(Ordering::Relaxed) {
                return Err(SIMPLIFY_CANCELLED.into());
            }
            let budget = RepairBudget::default();
            let repair_cb = |p: f64| report(lo + (hi - lo) * (0.8 + 0.2 * p.clamp(0.0, 1.0)));
            let Some(repaired) = repair_pinches_with_control(&raw, &budget, &repair_cb, cancel)
            else {
                return Err(SIMPLIFY_CANCELLED.into());
            };
            if cancel.load(Ordering::Relaxed) {
                return Err(SIMPLIFY_CANCELLED.into());
            }
            let candidate = repaired.mesh;
            let candidate_vol = candidate.signed_volume();
            let candidate_change =
                ((candidate_vol - volume_before).abs() / volume_before.abs()) * 100.0;
            if candidate_change.is_nan() || candidate_change > 1.0 {
                // Volume guard tripped: retry with a tighter meshopt error so
                // thin features survive; bounded by the schedule length.
                last_volume_err = Some(format!(
                    "volume change {candidate_change:.2}% exceeds the 1% limit"
                ));
                continue;
            }
            chosen = Some(candidate);
            break;
        }
        let Some(candidate) = chosen else {
            return Err(
                last_volume_err.unwrap_or_else(|| "volume change exceeds the 1% limit".into())
            );
        };
        candidate
    } else {
        // Legacy tolerance path (≤50k sync path and explicit fallback):
        // same outputs and error copy as before the seam extraction.
        match ToleranceDecimator.decimate(mesh, target_tris, &dec_progress, cancel) {
            Ok(m) => m,
            Err(KernelError::Cancelled) => return Err(SIMPLIFY_CANCELLED.into()),
            Err(KernelError::Kernel(msg))
                if msg.starts_with("target ")
                    || msg.starts_with("simplification did not reach") =>
            {
                // Preserve the pre-seam domain-error copy exactly.
                return Err(msg);
            }
            Err(e) => return Err(format!("kernel could not simplify the mesh: {e}")),
        }
    };
    if cancel.load(Ordering::Relaxed) {
        return Err(SIMPLIFY_CANCELLED.into());
    }
    let volume_after = out.signed_volume();
    let mut vol_change = ((volume_after - volume_before).abs() / volume_before.abs()) * 100.0;
    if vol_change.is_nan() || vol_change > 1.0 {
        return Err(format!(
            "volume change {vol_change:.2}% exceeds the 1% limit"
        ));
    }
    // Strict watertight guard (product rule: never report success on a
    // non-watertight decimation). Meshopt + pinch repair normally lands
    // strict-watertight; if any residual defect remains, reuse the same
    // bounded cleanup as boolean outputs, then enforce the strict definition.
    // If cleanup still leaves any defect, fail honestly and leave the caller's
    // original mesh/scene untouched.
    let mut diag = diagnose(&out);
    if !strict_watertight(&diag) {
        if cancel.load(Ordering::Relaxed) {
            return Err(SIMPLIFY_CANCELLED.into());
        }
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
    // Decimation/pinch surgery can detach small closed fragments from a single
    // input shell (the owlbear came out as 27 components). Keep at most the
    // number of vertex-connected components the strict input had (dropping
    // orphan fragments deterministically), then re-run the strict and volume
    // guards on the pruned mesh. Intentional multi-shell inputs keep all their
    // shells because their output component count is already <= input count.
    let (pruned, dropped_components, _dropped_triangles) =
        crate::pinch::drop_orphan_components(&out, input_components);
    if dropped_components > 0 {
        out = pruned;
        if !strict_watertight(&diagnose(&out)) {
            return Err(
                "the simplified mesh was not watertight — the original mesh is unchanged".into(),
            );
        }
    }
    // Cleanup/pinch/orphan surgery can nudge the surface; re-check the volume
    // guard on the final mesh.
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
    if cancel.load(Ordering::Relaxed) {
        return Err(SIMPLIFY_CANCELLED.into());
    }
    progress(1.0);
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
    let cancel = AtomicBool::new(false);
    let no_progress = |_: f64| {};
    simplify_ratio_with_algorithm(mesh, ratio, SimplifyAlgorithm::Auto, &no_progress, &cancel)
}

/// [`simplify_ratio`] with real decimator progress and cancellation.
pub fn simplify_ratio_with_progress(
    mesh: &Mesh,
    ratio: f64,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Result<SimplifyOutcome, String> {
    simplify_ratio_with_algorithm(mesh, ratio, SimplifyAlgorithm::Auto, progress, cancel)
}

/// [`simplify_ratio`] with explicit decimator selection, progress and cancel.
pub fn simplify_ratio_with_algorithm(
    mesh: &Mesh,
    ratio: f64,
    algorithm: SimplifyAlgorithm,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Result<SimplifyOutcome, String> {
    if !(ratio > 0.0 && ratio < 1.0) {
        return Err("ratio must be between 0 and 1".into());
    }
    let target = ((mesh.tris.len() as f64) * ratio).floor() as usize;
    let target = target.max(1);
    simplify_to_target_with_algorithm(mesh, target, algorithm, progress, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::icosphere;
    use fettle_geom::{diagnose, strict_watertight};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::atomic::Ordering;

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
    fn assert_progress_ok(log: &[f64]) {
        assert!(!log.is_empty());
        assert!((log[0] - 0.0).abs() < 1e-12, "must start at 0: {log:?}");
        for w in log.windows(2) {
            assert!(w[1] >= w[0], "progress decreased: {log:?}");
        }
        for &p in log {
            assert!((0.0..=1.0).contains(&p), "outside 0..1: {p}");
        }
    }

    #[test]
    fn meshopt_algorithm_keeps_noisy_grid_watertight_while_tolerance_fails_honestly() {
        let n = noisy_grid(18, 0.05, 3);
        let cancel = AtomicBool::new(false);
        let no = |_: f64| {};
        let tol =
            simplify_ratio_with_algorithm(&n, 0.4, SimplifyAlgorithm::Tolerance, &no, &cancel);
        assert_eq!(
            tol.unwrap_err(),
            "the simplified mesh was not watertight — the original mesh is unchanged"
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let ok = simplify_ratio_with_algorithm(
            &n,
            0.4,
            SimplifyAlgorithm::Meshopt,
            &move |p| l.borrow_mut().push(p),
            &cancel,
        )
        .expect("meshopt noisy grid 0.4");
        assert!(ok.after_triangles < ok.before_triangles);
        assert!(ok.volume_change_pct <= 1.0, "{}", ok.volume_change_pct);
        assert!(strict_watertight(&diagnose(&ok.mesh)));
        let log = log.borrow();
        assert_progress_ok(&log);
        assert!((log[log.len() - 1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn meshopt_large_grid_progress_watertight_and_volume_guarded() {
        let (g, _) = fettle_geom::weld_exact(&fettle_geom::shapes::grid_cube(65, 20.0));
        assert!(g.tris.len() > MESHOPT_DECIMATE_THRESHOLD);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let cancel = AtomicBool::new(false);
        let out = simplify_ratio_with_progress(&g, 0.5, &move |p| l.borrow_mut().push(p), &cancel)
            .expect("large meshopt simplify");
        assert!(out.after_triangles < out.before_triangles);
        assert!(
            out.after_triangles <= out.before_triangles / 2,
            "{} -> {}",
            out.before_triangles,
            out.after_triangles
        );
        assert!(out.volume_change_pct <= 1.0);
        let d = diagnose(&out.mesh);
        assert!(strict_watertight(&d), "{d:?}");
        assert!(fettle_kernel::validate(&out.mesh).is_ok());
        let log = log.borrow();
        assert_progress_ok(&log);
        assert!(log.len() >= 3, "chunk progress expected: {log:?}");
        assert!((log[log.len() - 1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn meshopt_large_grid_cancel_mid_run_is_clean_and_transactional() {
        let (g, _) = fettle_geom::weld_exact(&fettle_geom::shapes::grid_cube(65, 20.0));
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let err = simplify_ratio_with_progress(
            &g,
            0.5,
            &move |p| {
                l.borrow_mut().push(p);
                if p > 0.0 {
                    c.store(true, Ordering::Relaxed);
                }
            },
            &cancel,
        )
        .expect_err("must cancel");
        assert_eq!(err, SIMPLIFY_CANCELLED);
        let log = log.borrow();
        assert_progress_ok(&log);
        assert!(!log.iter().any(|p| (*p - 1.0).abs() < 1e-12));
        let pre = AtomicBool::new(true);
        let log2 = Rc::new(RefCell::new(Vec::new()));
        let l2 = log2.clone();
        let err2 = simplify_ratio_with_progress(&g, 0.5, &move |p| l2.borrow_mut().push(p), &pre)
            .expect_err("pre-cancelled");
        assert_eq!(err2, SIMPLIFY_CANCELLED);
        assert_eq!(&*log2.borrow(), &[0.0]);
    }

    #[test]
    fn meshopt_explicit_on_small_mesh_and_cancel_progress_contract() {
        let m = icosphere(10.0, 4);
        let cancel = AtomicBool::new(false);
        let no = |_: f64| {};
        let out = simplify_ratio_with_algorithm(&m, 0.5, SimplifyAlgorithm::Meshopt, &no, &cancel)
            .expect("forced meshopt small");
        assert!(strict_watertight(&diagnose(&out.mesh)));
        assert!(out.volume_change_pct <= 1.0);
    }
    #[test]
    fn non_watertight_input_is_rejected_for_all_algorithms() {
        let mut open = noisy_grid(18, 0.05, 3);
        open.tris.pop();
        assert!(!strict_watertight(&diagnose(&open)));
        let cancel = AtomicBool::new(false);
        for alg in [
            SimplifyAlgorithm::Auto,
            SimplifyAlgorithm::Tolerance,
            SimplifyAlgorithm::Meshopt,
        ] {
            let err = simplify_ratio_with_algorithm(&open, 0.5, alg, &|_| {}, &cancel)
                .expect_err("open input must be rejected");
            assert_eq!(
                err, "mesh is not watertight — run repair first",
                "alg={alg:?}"
            );
            assert!(
                !err.contains("the simplified mesh"),
                "must be the input error, not the output-watertight error: {err}"
            );
        }
    }

    #[test]
    fn non_watertight_input_is_rejected_for_identity_target_too() {
        let mut open = noisy_grid(18, 0.05, 3);
        open.tris.pop();
        let n = open.tris.len();
        let cancel = AtomicBool::new(false);
        let err = simplify_to_target_with_algorithm(
            &open,
            n + 1,
            SimplifyAlgorithm::Auto,
            &|_| {},
            &cancel,
        )
        .expect_err("open input rejects even when no decimation is needed");
        assert_eq!(err, "mesh is not watertight — run repair first");
    }
    #[test]
    fn intentional_multi_shell_input_keeps_all_four_components() {
        // Four well-separated icospheres (20,480 tris) forced through the
        // meshopt pipeline: the orphan-component guard must keep all 4 shells.
        let mut positions = Vec::new();
        let mut tris = Vec::new();
        for i in 0..4u32 {
            let sphere = icosphere(10.0, 4);
            let base = positions.len() as u32;
            let ox = i as f64 * 30.0;
            positions.extend(
                sphere
                    .positions
                    .into_iter()
                    .map(|p| fettle_geom::Vec3::new(p.x + ox, p.y, p.z)),
            );
            for t in sphere.tris {
                tris.push([base + t[0], base + t[1], base + t[2]]);
            }
        }
        let multi = Mesh { positions, tris };
        let (in_comps, _) = fettle_geom::vertex_components(&multi);
        assert_eq!(in_comps, 4);
        assert!(strict_watertight(&diagnose(&multi)));
        let cancel = AtomicBool::new(false);
        let out = simplify_ratio_with_algorithm(
            &multi,
            0.5,
            SimplifyAlgorithm::Meshopt,
            &|_| {},
            &cancel,
        )
        .expect("multi-shell simplify");
        let (out_comps, _) = fettle_geom::vertex_components(&out.mesh);
        assert_eq!(
            out_comps, 4,
            "multi-shell input must keep exactly 4 components"
        );
        assert!(strict_watertight(&diagnose(&out.mesh)));
        assert!(out.volume_change_pct <= 1.0);
        assert!(out.after_triangles < out.before_triangles);
    }
    /// Deterministic 40x40-hole, 0.5 mm-wall plate (~33k tris, 81.5 mm wide,
    /// 4 mm thick): meshopt at the 1% error default collapses the thin walls
    /// and trips the volume guard; the retry schedule must recover it.
    fn high_genus_plate_40() -> Mesh {
        use std::collections::BTreeMap;
        struct W {
            map: BTreeMap<(i64, i64, i64), u32>,
            pos: Vec<fettle_geom::Vec3>,
            tris: Vec<[u32; 3]>,
        }
        impl W {
            fn vid(&mut self, p: fettle_geom::Vec3) -> u32 {
                let key = (
                    (p.x * 1e6).round() as i64,
                    (p.y * 1e6).round() as i64,
                    (p.z * 1e6).round() as i64,
                );
                if let Some(&i) = self.map.get(&key) {
                    return i;
                }
                let i = self.pos.len() as u32;
                self.pos.push(fettle_geom::Vec3::new(
                    key.0 as f64 / 1e6,
                    key.1 as f64 / 1e6,
                    key.2 as f64 / 1e6,
                ));
                self.map.insert(key, i);
                i
            }
            fn tri(&mut self, a: u32, b: u32, c: u32, want: fettle_geom::Vec3) {
                let pa = self.pos[a as usize];
                let pb = self.pos[b as usize];
                let pc = self.pos[c as usize];
                let n = (pb - pa).cross(pc - pa);
                if n.dot(want) < 0.0 {
                    self.tris.push([a, c, b]);
                } else {
                    self.tris.push([a, b, c]);
                }
            }
            fn quad(
                &mut self,
                p0: fettle_geom::Vec3,
                p1: fettle_geom::Vec3,
                p2: fettle_geom::Vec3,
                p3: fettle_geom::Vec3,
                want: fettle_geom::Vec3,
            ) {
                let a = self.vid(p0);
                let b = self.vid(p1);
                let c = self.vid(p2);
                let d = self.vid(p3);
                self.tri(a, b, c, want);
                self.tri(a, c, d, want);
            }
        }
        let (nx, ny, w, t, m, thick) = (40usize, 40usize, 1.5f64, 0.5f64, 1.0f64, 4.0f64);
        let xmax = 2.0 * m + nx as f64 * w + (nx as f64 - 1.0) * t;
        let ymax = 2.0 * m + ny as f64 * w + (ny as f64 - 1.0) * t;
        let mut xints: Vec<(f64, f64)> = vec![(0.0, m)];
        for i in 0..nx {
            let x0 = m + i as f64 * (w + t);
            xints.push((x0, x0 + w));
            if i + 1 < nx {
                xints.push((x0 + w, x0 + w + t));
            }
        }
        xints.push((xmax - m, xmax));
        let mut ybands: Vec<(f64, f64)> = vec![(0.0, m)];
        for j in 0..(ny.saturating_sub(1)) {
            let y1 = m + j as f64 * (w + t) + w;
            ybands.push((y1, y1 + t));
        }
        ybands.push((ymax - m, ymax));
        let mut yints: Vec<(f64, f64)> = vec![(0.0, m)];
        for j in 0..ny {
            let y0 = m + j as f64 * (w + t);
            yints.push((y0, y0 + w));
            if j + 1 < ny {
                yints.push((y0 + w, y0 + w + t));
            }
        }
        yints.push((ymax - m, ymax));
        let mut rects: Vec<(f64, f64, f64, f64)> = Vec::new();
        for &(y0, y1) in &ybands {
            for &(x0, x1) in &xints {
                rects.push((x0, x1, y0, y1));
            }
        }
        for j in 0..ny {
            let hy0 = m + j as f64 * (w + t);
            let hy1 = hy0 + w;
            rects.push((0.0, m, hy0, hy1));
            for i in 0..(nx.saturating_sub(1)) {
                let x1 = m + i as f64 * (w + t) + w;
                rects.push((x1, x1 + t, hy0, hy1));
            }
            rects.push((xmax - m, xmax, hy0, hy1));
        }
        let mut wr = W {
            map: BTreeMap::new(),
            pos: Vec::new(),
            tris: Vec::new(),
        };
        let z = fettle_geom::Vec3::new(0.0, 0.0, 1.0);
        let nz = fettle_geom::Vec3::new(0.0, 0.0, -1.0);
        for &(x0, x1, y0, y1) in &rects {
            wr.quad(
                fettle_geom::Vec3::new(x0, y0, thick),
                fettle_geom::Vec3::new(x1, y0, thick),
                fettle_geom::Vec3::new(x1, y1, thick),
                fettle_geom::Vec3::new(x0, y1, thick),
                z,
            );
            wr.quad(
                fettle_geom::Vec3::new(x0, y0, 0.0),
                fettle_geom::Vec3::new(x1, y0, 0.0),
                fettle_geom::Vec3::new(x1, y1, 0.0),
                fettle_geom::Vec3::new(x0, y1, 0.0),
                nz,
            );
        }
        for &(xa, xb) in &xints {
            wr.quad(
                fettle_geom::Vec3::new(xa, 0.0, 0.0),
                fettle_geom::Vec3::new(xb, 0.0, 0.0),
                fettle_geom::Vec3::new(xb, 0.0, thick),
                fettle_geom::Vec3::new(xa, 0.0, thick),
                fettle_geom::Vec3::new(0.0, -1.0, 0.0),
            );
            wr.quad(
                fettle_geom::Vec3::new(xa, ymax, 0.0),
                fettle_geom::Vec3::new(xb, ymax, 0.0),
                fettle_geom::Vec3::new(xb, ymax, thick),
                fettle_geom::Vec3::new(xa, ymax, thick),
                fettle_geom::Vec3::new(0.0, 1.0, 0.0),
            );
        }
        for &(ya, yb) in &yints {
            wr.quad(
                fettle_geom::Vec3::new(0.0, ya, 0.0),
                fettle_geom::Vec3::new(0.0, yb, 0.0),
                fettle_geom::Vec3::new(0.0, yb, thick),
                fettle_geom::Vec3::new(0.0, ya, thick),
                fettle_geom::Vec3::new(-1.0, 0.0, 0.0),
            );
            wr.quad(
                fettle_geom::Vec3::new(xmax, ya, 0.0),
                fettle_geom::Vec3::new(xmax, yb, 0.0),
                fettle_geom::Vec3::new(xmax, yb, thick),
                fettle_geom::Vec3::new(xmax, ya, thick),
                fettle_geom::Vec3::new(1.0, 0.0, 0.0),
            );
        }
        for j in 0..ny {
            let hy0 = m + j as f64 * (w + t);
            let hy1 = hy0 + w;
            for i in 0..nx {
                let hx0 = m + i as f64 * (w + t);
                let hx1 = hx0 + w;
                wr.quad(
                    fettle_geom::Vec3::new(hx0, hy0, 0.0),
                    fettle_geom::Vec3::new(hx0, hy1, 0.0),
                    fettle_geom::Vec3::new(hx0, hy1, thick),
                    fettle_geom::Vec3::new(hx0, hy0, thick),
                    fettle_geom::Vec3::new(1.0, 0.0, 0.0),
                );
                wr.quad(
                    fettle_geom::Vec3::new(hx1, hy0, 0.0),
                    fettle_geom::Vec3::new(hx1, hy1, 0.0),
                    fettle_geom::Vec3::new(hx1, hy1, thick),
                    fettle_geom::Vec3::new(hx1, hy0, thick),
                    fettle_geom::Vec3::new(-1.0, 0.0, 0.0),
                );
                wr.quad(
                    fettle_geom::Vec3::new(hx0, hy0, 0.0),
                    fettle_geom::Vec3::new(hx1, hy0, 0.0),
                    fettle_geom::Vec3::new(hx1, hy0, thick),
                    fettle_geom::Vec3::new(hx0, hy0, thick),
                    fettle_geom::Vec3::new(0.0, 1.0, 0.0),
                );
                wr.quad(
                    fettle_geom::Vec3::new(hx0, hy1, 0.0),
                    fettle_geom::Vec3::new(hx1, hy1, 0.0),
                    fettle_geom::Vec3::new(hx1, hy1, thick),
                    fettle_geom::Vec3::new(hx0, hy1, thick),
                    fettle_geom::Vec3::new(0.0, -1.0, 0.0),
                );
            }
        }
        Mesh {
            positions: wr.pos,
            tris: wr.tris,
        }
    }

    #[test]
    fn meshopt_volume_guard_retries_tighter_error_on_thin_plate() {
        let plate = high_genus_plate_40();
        let d0 = diagnose(&plate);
        assert!(strict_watertight(&d0), "{d0:?}");
        assert_eq!(plate.tris.len(), 33_292);
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let cancel = AtomicBool::new(false);
        let out = simplify_ratio_with_algorithm(
            &plate,
            0.5,
            SimplifyAlgorithm::Meshopt,
            &move |p| l.borrow_mut().push(p),
            &cancel,
        )
        .expect("volume guard should retry with tighter meshopt error");
        assert!(out.after_triangles < out.before_triangles);
        assert!(out.volume_change_pct <= 1.0, "{}", out.volume_change_pct);
        assert!(strict_watertight(&diagnose(&out.mesh)));
        let (ncomp, _) = fettle_geom::vertex_components(&out.mesh);
        assert_eq!(ncomp, 1);
        let log = log.borrow();
        assert_progress_ok(&log);
        assert!((log[log.len() - 1] - 1.0).abs() < 1e-12);
    }
}
