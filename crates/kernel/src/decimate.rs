// SPDX-License-Identifier: MIT
//! Decimator seam (Phase 3.7 Round 1): the narrow contract that the repair
//! simplify pipeline calls to reduce a mesh to a target triangle count.
//!
//! `ToleranceDecimator` wraps the existing manifold-rust tolerance-bisection
//! path with zero output change; a topology-preserving winner can replace it
//! in Round 2 without touching the caller's guards (volume ≤1%, strict
//! watertightness + bounded cleanup, honest failure copy), which stay in
//! `fettle_repair::simplify::simplify_to_target`.

use crate::{KernelError, simplify};
use fettle_geom::Mesh;
use std::sync::atomic::{AtomicBool, Ordering};

/// Number of bisection iterations used by the legacy tolerance path.
const TOLERANCE_BISECT_STEPS: usize = 28;

pub trait Decimator {
    /// Decimate `mesh` toward `target_tris`. `progress` is called with a monotonically
    /// non-decreasing 0.0..=1.0 estimate (0.0 at start, 1.0 only on success).
    /// Returns `KernelError::Cancelled` if `cancel` flips, leaving no partial state.
    fn decimate(
        &self,
        mesh: &Mesh,
        target_tris: usize,
        progress: &dyn Fn(f64),
        cancel: &AtomicBool,
    ) -> Result<Mesh, KernelError>;
}

/// Legacy decimator: bisection over manifold-rust's collapse tolerance, picking
/// the minimal tolerance that reaches `target_tris`. Returns the raw decimated
/// mesh; caller-side quality guards are intentionally not applied here.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToleranceDecimator;

impl Decimator for ToleranceDecimator {
    fn decimate(
        &self,
        mesh: &Mesh,
        target_tris: usize,
        progress: &dyn Fn(f64),
        cancel: &AtomicBool,
    ) -> Result<Mesh, KernelError> {
        // Contract start: report 0.0 before any work; 1.0 only on success.
        progress(0.0);
        if cancel.load(Ordering::Relaxed) {
            return Err(KernelError::Cancelled);
        }
        let before = mesh.tris.len();
        if before == 0 {
            return Err(KernelError::Kernel("mesh has no triangles".into()));
        }
        if target_tris == 0 {
            return Err(KernelError::Kernel(
                "target triangle count must be >= 1".into(),
            ));
        }
        // Chosen policy (documented): a target at or above the input size is
        // already satisfied -> identity copy, matching the pre-seam sync path.
        if target_tris >= before {
            progress(1.0);
            return Ok(mesh.clone());
        }

        // Get the achievable minimum at full bounding-box tolerance.
        let hi_tol = mesh.bbox().diagonal().max(1e-9);
        let min_mesh = simplify(mesh, hi_tol)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(KernelError::Cancelled);
        }
        let min_tris = min_mesh.tris.len();
        if min_tris > target_tris {
            return Err(KernelError::Kernel(format!(
                "target {target_tris} triangles is below the achievable minimum ({min_tris})"
            )));
        }

        let mut lo = 0.0f64;
        let mut hi = hi_tol;
        let mut best: Option<Mesh> = None;
        for step in 0..TOLERANCE_BISECT_STEPS {
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            let mid = (lo + hi) * 0.5;
            let cand = simplify(mesh, mid)?;
            // A cancel that flips during a kernel call discards the candidate
            // (no partial state is returned).
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            if cand.tris.len() <= target_tris {
                hi = mid;
                best = Some(cand);
            } else {
                lo = mid;
            }
            // Keep strictly below 1.0 until success is certain.
            let frac = (step + 1) as f64 / (TOLERANCE_BISECT_STEPS + 1) as f64;
            progress(frac.clamp(0.0, 1.0));
        }
        let Some(out) = best else {
            return Err(KernelError::Kernel(
                "simplification did not reach the requested triangle count".into(),
            ));
        };
        if cancel.load(Ordering::Relaxed) {
            return Err(KernelError::Cancelled);
        }
        progress(1.0);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::icosphere;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    fn progress_log() -> (Rc<RefCell<Vec<f64>>>, impl Fn(f64) + 'static) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        (log, move |p: f64| l.borrow_mut().push(p))
    }

    fn assert_monotonic_0_to_1(points: &[f64], expect_success: bool) {
        assert!(
            !points.is_empty(),
            "progress must be called at least at start"
        );
        assert!(
            (points[0] - 0.0).abs() < 1e-12,
            "must start at 0.0: {points:?}"
        );
        for w in points.windows(2) {
            assert!(w[1] >= w[0], "progress decreased: {points:?}");
        }
        for &p in points {
            assert!(
                (0.0..=1.0).contains(&p),
                "progress outside 0..=1: {points:?}"
            );
        }
        if expect_success {
            assert!(
                (points[points.len() - 1] - 1.0).abs() < 1e-12,
                "success must end at 1.0: {points:?}"
            );
        } else {
            assert!(
                !points.iter().any(|p| (*p - 1.0).abs() < 1e-12),
                "failure/cancel must not report 1.0: {points:?}"
            );
        }
    }

    #[test]
    fn target_zero_is_honest_error_not_panic() {
        let mesh = icosphere(10.0, 3);
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let err = ToleranceDecimator
            .decimate(&mesh, 0, &progress, &cancel)
            .expect_err("target 0 must error");
        assert!(
            matches!(&err, KernelError::Kernel(msg) if msg.contains("target triangle count")),
            "unexpected error: {err:?}"
        );
        assert!(!err.to_string().is_empty());
        assert_monotonic_0_to_1(&log.borrow(), false);
        // No zero-length/partial output is returned; input untouched.
        assert_eq!(mesh.tris.len(), icosphere(10.0, 3).tris.len());
    }

    #[test]
    fn empty_mesh_is_honest_error_not_panic() {
        let mesh = Mesh {
            positions: Vec::new(),
            tris: Vec::new(),
        };
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let err = ToleranceDecimator
            .decimate(&mesh, 10, &progress, &cancel)
            .expect_err("empty mesh must error");
        assert!(matches!(err, KernelError::Kernel(_)), "unexpected {err:?}");
        assert_monotonic_0_to_1(&log.borrow(), false);
    }

    #[test]
    fn target_at_or_above_input_returns_identity() {
        let mesh = icosphere(10.0, 2); // 320 tris
        let cancel = AtomicBool::new(false);
        for target in [mesh.tris.len(), mesh.tris.len() + 50] {
            let (log, progress) = progress_log();
            let out = ToleranceDecimator
                .decimate(&mesh, target, &progress, &cancel)
                .expect("identity target must succeed");
            assert_eq!(out.positions, mesh.positions);
            assert_eq!(out.tris, mesh.tris);
            assert_monotonic_0_to_1(&log.borrow(), true);
        }
    }

    #[test]
    fn successful_decimation_progress_is_monotonic_bounded_and_ends_at_one() {
        let mesh = icosphere(10.0, 3); // 1280 tris
        let target = 640;
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let out = ToleranceDecimator
            .decimate(&mesh, target, &progress, &cancel)
            .expect("decimation");
        assert!(!out.tris.is_empty());
        assert!(
            out.tris.len() <= target,
            "target {target}, got {}",
            out.tris.len()
        );
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, true);
        assert!(log.len() >= 2, "expected start + final progress: {log:?}");
    }

    #[test]
    fn cancel_before_start_returns_cancelled_immediately_without_kernel_work() {
        let mesh = icosphere(10.0, 3);
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(true);
        let err = ToleranceDecimator
            .decimate(&mesh, 640, &progress, &cancel)
            .expect_err("pre-cancelled call must return Cancelled");
        assert_eq!(err, KernelError::Cancelled);
        assert_eq!(err.to_string(), "operation was cancelled");
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, false);
        assert_eq!(
            log.len(),
            1,
            "cancel before start should stop at the 0.0 start report: {log:?}"
        );
    }

    #[test]
    fn cancel_mid_run_tolerance_decimator_returns_cancelled_no_partial() {
        let mesh = icosphere(10.0, 3);
        let before_positions = mesh.positions.clone();
        let before_tris = mesh.tris.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let c = cancel.clone();
        // Flip the token from the progress callback after the first bisection
        // iteration; the next loop check must abort cleanly.
        let res = ToleranceDecimator.decimate(
            &mesh,
            640,
            &move |p| {
                l.borrow_mut().push(p);
                if p > 0.0 {
                    c.store(true, Ordering::Relaxed);
                }
            },
            &cancel,
        );
        assert!(
            matches!(res, Err(KernelError::Cancelled)),
            "expected Cancelled, got {res:?}"
        );
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, false);
        assert!(
            log.len() < TOLERANCE_BISECT_STEPS,
            "must stop early: {} progress calls",
            log.len()
        );
        // Input unchanged; caller receives no mesh on cancellation.
        assert_eq!(mesh.positions, before_positions);
        assert_eq!(mesh.tris, before_tris);
    }

    /// Stub decimator used to prove the caller-facing trait contract: flipping
    /// `cancel` mid-run yields `Cancelled`, drops all local partial state, never
    /// reports 1.0, and never returns a partial mesh.
    struct StubDecimator {
        steps: usize,
        finished: Arc<AtomicBool>,
        cancel_after_step: usize,
    }

    impl Decimator for StubDecimator {
        fn decimate(
            &self,
            mesh: &Mesh,
            target_tris: usize,
            progress: &dyn Fn(f64),
            cancel: &AtomicBool,
        ) -> Result<Mesh, KernelError> {
            progress(0.0);
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            let mut partial = mesh.clone();
            partial.tris.truncate(target_tris.min(partial.tris.len()));
            for step in 1..=self.steps {
                if cancel.load(Ordering::Relaxed) {
                    // Local `partial` is dropped; nothing escapes on cancel.
                    return Err(KernelError::Cancelled);
                }
                progress(step as f64 / (self.steps + 1) as f64);
                if step == self.cancel_after_step {
                    cancel.store(true, Ordering::Relaxed);
                }
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            self.finished.store(true, Ordering::Relaxed);
            progress(1.0);
            Ok(partial)
        }
    }

    #[test]
    fn stub_decimator_cancel_mid_run_leaves_no_partial_state() {
        let mesh = icosphere(10.0, 2);
        let before_tris = mesh.tris.len();
        let cancel = AtomicBool::new(false);
        let finished = Arc::new(AtomicBool::new(false));
        let (log, progress) = progress_log();
        let stub = StubDecimator {
            steps: 6,
            finished: finished.clone(),
            cancel_after_step: 3,
        };
        let err = stub
            .decimate(&mesh, before_tris / 2, &progress, &cancel)
            .expect_err("mid-run cancellation must error");
        assert_eq!(err, KernelError::Cancelled);
        assert!(!finished.load(Ordering::Relaxed), "stub must not complete");
        assert_eq!(mesh.tris.len(), before_tris, "input mesh unchanged");
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, false);
        assert_eq!(log.len(), 4, "0.0 + 3 step updates then cancel: {log:?}");
    }
}
