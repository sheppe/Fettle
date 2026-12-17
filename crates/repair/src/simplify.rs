// SPDX-License-Identifier: MIT
//! Mesh simplification via manifold-rust's topology collapse, with a target
//! triangle count and a volume-error guard (<=1%).

use fettle_geom::Mesh;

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
    // Verify the input is kernel-importable and get the achievable minimum.
    let diag = mesh.bbox().diagonal().max(1e-9);
    let hi_tol = diag;
    let min_mesh = fettle_kernel::simplify(mesh, hi_tol)
        .map_err(|e| format!("kernel could not simplify the mesh: {e}"))?;
    let min_tris = min_mesh.tris.len();
    if min_tris > target_tris {
        return Err(format!(
            "target {target_tris} triangles is below the achievable minimum ({min_tris})"
        ));
    }
    let mut lo = 0.0f64;
    let mut hi = hi_tol;
    let mut best: Option<Mesh> = None;
    for _ in 0..28 {
        let mid = (lo + hi) * 0.5;
        let cand = fettle_kernel::simplify(mesh, mid)
            .map_err(|e| format!("kernel could not simplify the mesh: {e}"))?;
        if cand.tris.len() <= target_tris {
            hi = mid;
            best = Some(cand);
        } else {
            lo = mid;
        }
    }
    let Some(out) = best else {
        return Err("simplification did not reach the requested triangle count".into());
    };
    let volume_after = out.signed_volume();
    let vol_change = ((volume_after - volume_before).abs() / volume_before.abs()) * 100.0;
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
