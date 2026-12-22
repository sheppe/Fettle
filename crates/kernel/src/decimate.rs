// SPDX-License-Identifier: MIT
//! Decimator seam (Phase 3.7 Round 1): the narrow contract that the repair
//! simplify pipeline calls to reduce a mesh to a target triangle count.
//!
//! `ToleranceDecimator` wraps the legacy manifold-rust tolerance-bisection path
//! (kept for the ≤50k sync path and explicit fallback); `MeshoptDecimator`
//! wraps meshopt 0.7.0 (single-shot and chunked locked slabs for large meshes)
//! and is the default for meshes above 50k triangles. Both return the raw
//! decimated mesh; the caller's guards (volume ≤1%, strict watertightness +
//! bounded cleanup, honest failure copy) stay in
//! `fettle_repair::simplify::simplify_to_target`.

use crate::{KernelError, simplify};
use fettle_geom::{Mesh, weld_exact};
use meshopt::{
    SimplifyOptions, VertexDataAdapter, simplify as meshopt_simplify, simplify_with_locks,
};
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

/// Default number of spatial slabs for the chunked locked decimator.
pub const MESHOPT_DEFAULT_CHUNKS: usize = 12;
/// Inputs strictly above this triangle count use meshopt by default and the
/// chunked locked variant; at or below it the legacy tolerance path is kept.
pub const MESHOPT_DECIMATE_THRESHOLD: usize = 50_000;
/// meshopt's target error is relative to mesh extents unless `ErrorAbsolute`
/// is set. 1% matches the P0-C probe and the volume guard's tolerance.
const MESHOPT_TARGET_ERROR: f32 = 0.01;

/// Topology-preserving decimator backed by meshopt 0.7.0.
///
/// With `chunked = true` (the default), meshes above
/// `MESHOPT_DECIMATE_THRESHOLD` are partitioned into `chunks` slabs along their
/// longest axis and each slab is simplified with `simplify_with_locks`; border
/// vertices are locked so seams stay watertight by construction. Progress is
/// reported per completed chunk and `cancel` is polled between chunks (the
/// chunk cost ceiling measured on the owlbear is ~0.16 s at K=12), giving
/// bounded cancellation latency. Smaller meshes and `single_shot()` use one
/// meshopt call (progress 0.0 then 1.0 on success, cancel checked before/after
/// the monolithic call).
#[derive(Clone, Debug)]
pub struct MeshoptDecimator {
    pub chunked: bool,
    pub chunks: usize,
    /// Relative geometric error budget handed to meshopt (1% default,
    /// matching the P0-C probe/volume guard). Callers may retry with a tighter
    /// budget when the volume guard trips on thin-feature meshes.
    pub target_error: f32,
}

impl Default for MeshoptDecimator {
    fn default() -> Self {
        Self {
            chunked: true,
            chunks: MESHOPT_DEFAULT_CHUNKS,
            target_error: MESHOPT_TARGET_ERROR,
        }
    }
}

impl MeshoptDecimator {
    pub fn single_shot() -> Self {
        Self {
            chunked: false,
            chunks: 1,
            target_error: MESHOPT_TARGET_ERROR,
        }
    }

    pub fn chunked(chunks: usize) -> Self {
        Self {
            chunked: true,
            chunks: chunks.clamp(1, 64),
            target_error: MESHOPT_TARGET_ERROR,
        }
    }

    /// Override the relative error budget (must be finite and positive;
    /// otherwise the 1% default is kept).
    pub fn with_target_error(mut self, error: f32) -> Self {
        if error.is_finite() && error > 0.0 {
            self.target_error = error;
        }
        self
    }

    fn validate_mesh(mesh: &Mesh) -> Result<(), KernelError> {
        if mesh.positions.iter().any(|p| !p.is_finite()) {
            return Err(KernelError::NonFinite);
        }
        if mesh.positions.len() > u32::MAX as usize {
            return Err(KernelError::Kernel(
                "mesh has too many vertices for the decimator".into(),
            ));
        }
        let n = mesh.positions.len() as u32;
        for t in &mesh.tris {
            if t[0] >= n || t[1] >= n || t[2] >= n {
                return Err(KernelError::Kernel(
                    "mesh has out-of-range triangle indices".into(),
                ));
            }
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                return Err(KernelError::Kernel(
                    "mesh has degenerate triangle indices".into(),
                ));
            }
        }
        if mesh.positions.len().saturating_mul(12) > isize::MAX as usize {
            return Err(KernelError::Kernel(
                "mesh is too large for the decimator vertex buffer".into(),
            ));
        }
        // meshopt reads positions as f32; reject a non-finite conversion
        // before crossing the FFI boundary.
        if mesh.positions.iter().any(|p| {
            !(p.x as f32).is_finite() || !(p.y as f32).is_finite() || !(p.z as f32).is_finite()
        }) {
            return Err(KernelError::NonFinite);
        }
        Ok(())
    }

    fn decimate_single(
        &self,
        adapter: &VertexDataAdapter<'_>,
        indices: &[u32],
        target_count: usize,
    ) -> Vec<u32> {
        let mut result_error = 0.0f32;
        meshopt_simplify(
            indices,
            adapter,
            target_count,
            self.target_error,
            SimplifyOptions::None,
            Some(&mut result_error),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn decimate_chunked(
        &self,
        mesh: &Mesh,
        adapter: &VertexDataAdapter<'_>,
        target_tris: usize,
        progress: &dyn Fn(f64),
        cancel: &AtomicBool,
    ) -> Result<Vec<u32>, KernelError> {
        let n_tris = mesh.tris.len();
        let k = self.chunks.clamp(1, 64).min(n_tris.max(1));
        if k <= 1 || target_tris < k {
            // Too small to partition meaningfully; use one call (still checked
            // for cancellation before/after).
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            let indices: Vec<u32> = mesh.tris.iter().flatten().copied().collect();
            let out = self.decimate_single(adapter, &indices, target_tris * 3);
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            return Ok(out);
        }
        let bbox = mesh.bbox();
        let extents = bbox.max - bbox.min;
        let axis = if extents.x >= extents.y && extents.x >= extents.z {
            0
        } else if extents.y >= extents.z {
            1
        } else {
            2
        };
        let coord = |i: u32| -> f64 {
            let p = mesh.positions[i as usize];
            match axis {
                0 => p.x,
                1 => p.y,
                _ => p.z,
            }
        };
        let mut min_c = f64::INFINITY;
        let mut max_c = f64::NEG_INFINITY;
        let mut centroids: Vec<f64> = Vec::with_capacity(n_tris);
        for t in &mesh.tris {
            let c = (coord(t[0]) + coord(t[1]) + coord(t[2])) / 3.0;
            min_c = min_c.min(c);
            max_c = max_c.max(c);
            centroids.push(c);
        }
        let span = max_c - min_c;
        let mut cell_tris: Vec<Vec<u32>> = vec![Vec::new(); k];
        let mut vertex_cells: Vec<u64> = vec![0u64; mesh.positions.len()];
        for (fi, t) in mesh.tris.iter().enumerate() {
            let cell = if span.is_finite() && span > 1e-12 {
                let f = ((centroids[fi] - min_c) / span) * k as f64;
                (f.floor() as usize).min(k - 1)
            } else {
                (fi * k) / n_tris.max(1)
            };
            cell_tris[cell].extend_from_slice(t);
            let bit = 1u64 << cell;
            for &v in t {
                vertex_cells[v as usize] |= bit;
            }
        }
        // Allocate per-chunk targets proportionally, keeping every non-empty
        // chunk >= 1 and matching target_tris exactly when no chunk is capped.
        let mut targets = vec![0usize; k];
        let mut fractions: Vec<(f64, usize)> = Vec::new();
        let mut allocated = 0usize;
        for (cell, idxs) in cell_tris.iter().enumerate() {
            let tris = idxs.len() / 3;
            let ideal = if n_tris > 0 {
                tris as f64 * target_tris as f64 / n_tris as f64
            } else {
                0.0
            };
            let mut whole = ideal.floor() as usize;
            if tris > 0 && whole == 0 {
                whole = 1;
            }
            targets[cell] = whole;
            allocated += whole;
            fractions.push((ideal - ideal.floor(), cell));
        }
        if allocated > target_tris {
            // Tiny target relative to chunk count: fall back to single-shot.
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            let indices: Vec<u32> = mesh.tris.iter().flatten().copied().collect();
            let out = self.decimate_single(adapter, &indices, target_tris * 3);
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            return Ok(out);
        }
        let mut remaining = target_tris - allocated;
        fractions.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1))
        });
        while remaining > 0 {
            let mut progressed = false;
            for &(_, cell) in &fractions {
                let cap = cell_tris[cell].len() / 3;
                if remaining > 0 && targets[cell] < cap {
                    targets[cell] += 1;
                    remaining -= 1;
                    progressed = true;
                }
            }
            if !progressed {
                break;
            }
        }
        let mut out_idx: Vec<u32> = Vec::with_capacity(target_tris * 3 + 3);
        let mut any = false;
        for cell in 0..k {
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            if !cell_tris[cell].is_empty() && targets[cell] > 0 {
                any = true;
                let bit = 1u64 << cell;
                let locks: Vec<bool> = vertex_cells
                    .iter()
                    .map(|&mask| (mask & !bit) != 0)
                    .collect();
                let mut result_error = 0.0f32;
                let reduced = simplify_with_locks(
                    &cell_tris[cell],
                    adapter,
                    &locks,
                    targets[cell].saturating_mul(3),
                    self.target_error,
                    SimplifyOptions::None,
                    Some(&mut result_error),
                );
                if cancel.load(Ordering::Relaxed) {
                    return Err(KernelError::Cancelled);
                }
                out_idx.extend_from_slice(&reduced);
            }
            let done = cell + 1;
            if done < k {
                progress(done as f64 / k as f64);
            }
        }
        if !any {
            return Err(KernelError::Kernel(
                "simplification produced no triangles".into(),
            ));
        }
        Ok(out_idx)
    }
}

impl Decimator for MeshoptDecimator {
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
        let before = mesh.tris.len();
        if before == 0 {
            return Err(KernelError::Kernel("mesh has no triangles".into()));
        }
        if target_tris == 0 {
            return Err(KernelError::Kernel(
                "target triangle count must be >= 1".into(),
            ));
        }
        Self::validate_mesh(mesh)?;
        if target_tris >= before {
            progress(1.0);
            return Ok(mesh.clone());
        }
        let Some(target_count) = target_tris.checked_mul(3) else {
            return Err(KernelError::Kernel(
                "target triangle count is too large".into(),
            ));
        };
        // Weld exact positions before handing the topology to meshopt.
        // Imported STL soups have per-triangle vertex indices with no shared
        // edges; without welding meshopt sees every triangle as a boundary
        // island and cannot collapse them. Already-welded meshes are
        // unchanged, so this is safe for engine/CLI inputs too.
        let (welded_in, _) = weld_exact(mesh);
        if welded_in.tris.is_empty() {
            return Err(KernelError::Kernel("mesh has no triangles".into()));
        }
        let mesh = &welded_in;
        let mut buf: Vec<u8> = Vec::with_capacity(mesh.positions.len().saturating_mul(12));
        for p in &mesh.positions {
            for c in [p.x as f32, p.y as f32, p.z as f32] {
                buf.extend_from_slice(&c.to_le_bytes());
            }
        }
        let adapter = VertexDataAdapter::new(&buf, 12, 0)
            .map_err(|e| KernelError::Kernel(format!("meshopt vertex adapter failed: {e}")))?;
        let raw = if self.chunked && before > MESHOPT_DECIMATE_THRESHOLD {
            self.decimate_chunked(mesh, &adapter, target_tris, progress, cancel)?
        } else {
            let indices: Vec<u32> = mesh.tris.iter().flatten().copied().collect();
            let out = self.decimate_single(&adapter, &indices, target_count);
            if cancel.load(Ordering::Relaxed) {
                return Err(KernelError::Cancelled);
            }
            out
        };
        if cancel.load(Ordering::Relaxed) {
            return Err(KernelError::Cancelled);
        }
        let (chunks, _) = raw.as_chunks::<3>();
        let mut tris = Vec::with_capacity(chunks.len());
        for c in chunks {
            tris.push(*c);
        }
        let out = Mesh {
            positions: mesh.positions.clone(),
            tris,
        };
        let (welded, _) = weld_exact(&out);
        if welded.tris.is_empty() {
            return Err(KernelError::Kernel(
                "simplification produced no triangles".into(),
            ));
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(KernelError::Cancelled);
        }
        progress(1.0);
        Ok(welded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::{grid_cube, icosphere};
    use fettle_geom::{diagnose, strict_watertight, weld_exact};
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
    fn hash3(x: f64, y: f64, z: f64, seed: u64) -> f64 {
        let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for v in [x, y, z] {
            h ^= (v * 100_000.0).round() as i64 as u64;
            h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
            h ^= h >> 27;
        }
        ((h & 0xffff) as f64 / 32767.5) - 1.0
    }

    fn noisy_mesh() -> Mesh {
        let mut mesh = grid_cube(18, 18.0);
        for p in &mut mesh.positions {
            let s = 1.0 + 0.05 * hash3(p.x, p.y, p.z, 3);
            p.x *= s;
            p.y *= s;
            p.z *= s;
        }
        weld_exact(&mesh).0
    }

    fn large_grid() -> Mesh {
        // 12 * 65^2 = 50,700 tris (> 50k threshold) -> chunked path.
        weld_exact(&grid_cube(65, 20.0)).0
    }

    #[test]
    fn meshopt_defaults_are_chunked_and_small_uses_single() {
        let d = MeshoptDecimator::default();
        assert!(d.chunked);
        assert_eq!(d.chunks, MESHOPT_DEFAULT_CHUNKS);
        assert!(!MeshoptDecimator::single_shot().chunked);
        assert_eq!(MeshoptDecimator::chunked(0).chunks, 1);
        assert_eq!(MeshoptDecimator::chunked(999).chunks, 64);
    }

    #[test]
    fn meshopt_noisy_grid_single_shot_stays_watertight() {
        let mesh = noisy_mesh();
        let before_vol = mesh.signed_volume();
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let out = MeshoptDecimator::single_shot()
            .decimate(&mesh, 1555, &progress, &cancel)
            .expect("meshopt decimation");
        assert!(!out.tris.is_empty());
        assert!(
            out.tris.len() < mesh.tris.len(),
            "tris {} -> {}",
            mesh.tris.len(),
            out.tris.len()
        );
        assert!(
            strict_watertight(&diagnose(&out)),
            "noisy grid must stay watertight"
        );
        let dvol = ((out.signed_volume() - before_vol).abs() / before_vol.abs()) * 100.0;
        assert!(dvol <= 1.0, "volume drift {dvol:.3}%");
        assert_monotonic_0_to_1(&log.borrow(), true);
    }

    #[test]
    fn meshopt_target_error_override_tightens_quality() {
        let mesh = noisy_mesh();
        let (_log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let default_out = MeshoptDecimator::single_shot()
            .decimate(&mesh, 1555, &progress, &cancel)
            .expect("default error decimation");
        let log_t = Rc::new(RefCell::new(Vec::new()));
        let lt = log_t.clone();
        let tight_out = MeshoptDecimator::single_shot()
            .with_target_error(0.0005)
            .decimate(&mesh, 1555, &move |p| lt.borrow_mut().push(p), &cancel)
            .expect("tight error decimation");
        assert!(
            tight_out.tris.len() >= default_out.tris.len(),
            "tighter error must not be more aggressive: {} vs {}",
            tight_out.tris.len(),
            default_out.tris.len()
        );
        assert!(strict_watertight(&diagnose(&tight_out)));
        assert_monotonic_0_to_1(&log_t.borrow(), true);
        // Invalid overrides fall back to the 1% default.
        assert_eq!(
            MeshoptDecimator::default()
                .with_target_error(-1.0)
                .target_error,
            MESHOPT_TARGET_ERROR
        );
        assert_eq!(
            MeshoptDecimator::default()
                .with_target_error(f32::NAN)
                .target_error,
            MESHOPT_TARGET_ERROR
        );
        assert_eq!(
            MeshoptDecimator::default()
                .with_target_error(0.002)
                .target_error,
            0.002
        );
    }

    #[test]
    fn meshopt_hostile_inputs_are_honest_errors_not_panics() {
        let ico = icosphere(10.0, 2);
        let cancel = AtomicBool::new(false);
        let no = |_: f64| {};
        // target 0
        let e = MeshoptDecimator::single_shot()
            .decimate(&ico, 0, &no, &cancel)
            .expect_err("target 0");
        assert!(matches!(e, KernelError::Kernel(_)));
        // empty mesh
        let empty = Mesh {
            positions: Vec::new(),
            tris: Vec::new(),
        };
        let e = MeshoptDecimator::single_shot()
            .decimate(&empty, 10, &no, &cancel)
            .expect_err("empty");
        assert!(matches!(e, KernelError::Kernel(_)));
        // out-of-range index
        let bad = Mesh {
            positions: ico.positions.clone(),
            tris: vec![[0, 1, 999_999]],
        };
        let e = MeshoptDecimator::single_shot()
            .decimate(&bad, 5, &no, &cancel)
            .expect_err("bad index");
        assert!(matches!(e, KernelError::Kernel(_)));
        // degenerate repeated index
        let deg = Mesh {
            positions: ico.positions.clone(),
            tris: vec![[0, 0, 1]],
        };
        let e = MeshoptDecimator::single_shot()
            .decimate(&deg, 1, &no, &cancel)
            .expect_err("degenerate");
        assert!(matches!(e, KernelError::Kernel(_)));
        // non-finite position
        let mut nonfinite = ico.clone();
        nonfinite.positions[0].x = f64::NAN;
        let e = MeshoptDecimator::single_shot()
            .decimate(&nonfinite, 5, &no, &cancel)
            .expect_err("nan");
        assert_eq!(e, KernelError::NonFinite);
    }

    #[test]
    fn meshopt_handles_unwelded_stl_soup() {
        // grid_cube(65) raw has per-face duplicate vertices; the decimator
        // must weld before meshopt or every triangle is an isolated island.
        let soup = fettle_geom::shapes::to_soup(&grid_cube(65, 20.0));
        assert!(soup.positions.len() > 40_000);
        let cancel = AtomicBool::new(false);
        let (log, progress) = progress_log();
        let out = MeshoptDecimator::single_shot()
            .decimate(&soup, 25_350, &progress, &cancel)
            .expect("soup decimation");
        assert!(
            out.tris.len() < soup.tris.len(),
            "{} -> {}",
            soup.tris.len(),
            out.tris.len()
        );
        assert!(out.positions.len() < soup.positions.len());
        assert_monotonic_0_to_1(&log.borrow(), true);
    }

    #[test]
    fn meshopt_target_at_or_above_input_returns_identity() {
        let mesh = icosphere(10.0, 2);
        let cancel = AtomicBool::new(false);
        let (log, progress) = progress_log();
        let out = MeshoptDecimator::default()
            .decimate(&mesh, mesh.tris.len() + 1, &progress, &cancel)
            .expect("identity");
        assert_eq!(out.positions, mesh.positions);
        assert_eq!(out.tris, mesh.tris);
        assert_monotonic_0_to_1(&log.borrow(), true);
    }

    #[test]
    fn meshopt_chunked_large_mesh_progress_monotonic_and_final_one() {
        let mesh = large_grid();
        assert!(mesh.tris.len() > MESHOPT_DECIMATE_THRESHOLD);
        let target = mesh.tris.len() / 2;
        let (log, progress) = progress_log();
        let cancel = AtomicBool::new(false);
        let out = MeshoptDecimator::default()
            .decimate(&mesh, target, &progress, &cancel)
            .expect("chunked decimation");
        assert!(!out.tris.is_empty());
        assert!(out.tris.len() < mesh.tris.len());
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, true);
        // Chunked path reports at least one intermediate progress step.
        assert!(log.len() >= 3, "expected chunk progress steps: {log:?}");
        for &p in log.iter() {
            assert!((0.0..=1.0).contains(&p), "bad progress {p}");
        }
    }

    #[test]
    fn meshopt_chunked_cancel_mid_run_returns_cancelled_no_partial() {
        let mesh = large_grid();
        let before_tris = mesh.tris.len();
        let cancel = Arc::new(AtomicBool::new(false));
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let c = cancel.clone();
        let res = MeshoptDecimator::default().decimate(
            &mesh,
            before_tris / 2,
            &move |p| {
                l.borrow_mut().push(p);
                if p > 0.0 {
                    c.store(true, Ordering::Relaxed);
                }
            },
            &cancel,
        );
        assert!(matches!(res, Err(KernelError::Cancelled)), "got {res:?}");
        let log = log.borrow();
        assert_monotonic_0_to_1(&log, false);
        assert!(log.len() <= 2, "must stop after first chunk: {log:?}");
        assert_eq!(mesh.tris.len(), before_tris);
    }
}
