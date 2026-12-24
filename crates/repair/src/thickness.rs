// SPDX-License-Identifier: MIT
//! Advisory wall-thickness check using parry3d BVH raycasts.
//!
//! Samples triangle centroids (evenly strided, capped) and casts a ray inward
//! along the negative face normal. If the ray hits the opposite surface closer
//! than the threshold, the wall is reported as thin. Never modifies the mesh
//! and never blocks; a clean solid produces no findings.

use fettle_geom::Mesh;
use parry3d_f64::math::Vector;
use parry3d_f64::query::{Ray, RayCast};
use parry3d_f64::shape::TriMesh;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ThicknessReport {
    pub threshold_mm: f64,
    pub sampled_faces: usize,
    pub thin_faces: usize,
    /// Number of thin-wall areas (clusters of thin sampled faces; currently
    /// reported as the count of thin sampled faces, capped for readability).
    pub thin_areas: usize,
    pub min_thickness_mm: Option<f64>,
    pub flagged: bool,
}

/// Check wall thickness. Returns `flagged: false` when no inward ray found a
/// hit below `threshold_mm` (e.g. thick solids, open meshes, or tiny samples).
pub fn check_wall_thickness(mesh: &Mesh, threshold_mm: f64) -> ThicknessReport {
    let always = || true;
    check_wall_thickness_with_control(mesh, threshold_mm, &always).unwrap_or_else(|| {
        ThicknessReport {
            threshold_mm,
            ..ThicknessReport::default()
        }
    })
}

/// [`check_wall_thickness`] with a cooperative poll (`should_continue` is
/// called before building the BVH and every 64 raycast samples). Returns
/// `None` when the poll returns false so callers can stop promptly on cancel
/// or a deep-repair time budget.
pub(crate) fn check_wall_thickness_with_control(
    mesh: &Mesh,
    threshold_mm: f64,
    should_continue: &dyn Fn() -> bool,
) -> Option<ThicknessReport> {
    let mut rep = ThicknessReport {
        threshold_mm,
        ..ThicknessReport::default()
    };
    if threshold_mm.is_nan() || threshold_mm <= 0.0 || mesh.tris.is_empty() {
        return Some(rep);
    }
    if !should_continue() {
        return None;
    }
    let verts: Vec<Vector> = mesh
        .positions
        .iter()
        .map(|p| Vector::new(p.x, p.y, p.z))
        .collect();
    let Ok(trimesh) = TriMesh::new(verts, mesh.tris.clone()) else {
        return Some(rep);
    };
    if !should_continue() {
        return None;
    }
    let n = mesh.tris.len();
    let max_samples = 4000usize;
    let stride = n.div_ceil(max_samples).max(1);
    let bbox = mesh.bbox();
    let eps = (bbox.diagonal() * 1e-9).max(1e-12);
    let mut min_t: Option<f64> = None;
    let mut thin_list: Vec<u32> = Vec::new();
    let mut sampled = 0usize;

    let mut idx = 0usize;
    while idx < n {
        if sampled.is_multiple_of(64) && !should_continue() {
            return None;
        }
        let idx_before = idx;
        let t = mesh.tris[idx];
        idx += stride;
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        let normal = (b - a).cross(c - a).normalized();
        if normal.length_sq() == 0.0 {
            continue;
        }
        sampled += 1;
        let centroid = (a + b + c) / 3.0;
        // Start slightly inside the solid along -normal and cast further in.
        let origin = centroid - normal * eps;
        let dir = -normal;
        let max_toi = threshold_mm + eps * 4.0;
        let ray = Ray::new(
            Vector::new(origin.x, origin.y, origin.z),
            Vector::new(dir.x, dir.y, dir.z),
        );
        if let Some(toi) = trimesh.cast_local_ray(&ray, max_toi, true) {
            let thickness = eps + toi;
            // Ignore numerical/adjacent-surface self-hits well below any
            // plausible printable wall (1% of the threshold, e.g. 0.008 mm).
            let floor = threshold_mm * 0.01;
            if thickness.is_finite() && thickness >= floor && thickness < threshold_mm - 1e-9 {
                if min_t.is_none_or(|m| thickness < m) {
                    min_t = Some(thickness);
                }
                thin_list.push(idx_before as u32);
            }
        }
    }
    // Cluster thin sampled faces into connected areas via shared vertices.
    let thin_faces = thin_list.len();
    let mut parent: Vec<usize> = (0..thin_faces).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut first_at_vertex = vec![u32::MAX; mesh.positions.len()];
    for (i, &fi) in thin_list.iter().enumerate() {
        for &v in &mesh.tris[fi as usize] {
            let vi = v as usize;
            if vi < first_at_vertex.len() {
                if first_at_vertex[vi] == u32::MAX {
                    first_at_vertex[vi] = i as u32;
                } else {
                    let ra = find(&mut parent, i);
                    let rb = find(&mut parent, first_at_vertex[vi] as usize);
                    if ra != rb {
                        parent[rb] = ra;
                    }
                }
            }
        }
    }
    let mut roots: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    for i in 0..thin_faces {
        let r = find(&mut parent, i);
        roots.insert(r);
    }
    rep.sampled_faces = sampled;
    rep.thin_faces = thin_faces;
    rep.thin_areas = roots.len();
    rep.min_thickness_mm = min_t;
    rep.flagged = thin_faces > 0;
    Some(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::Vec3;
    use fettle_geom::shapes::{box_mesh, cylinder, icosphere};

    #[test]
    fn thin_plate_is_flagged_and_thick_solid_is_not() {
        let plate = box_mesh(Vec3::ZERO, Vec3::new(20.0, 20.0, 0.4));
        let r = check_wall_thickness(&plate, 0.8);
        assert!(r.flagged, "{r:?}");
        let m = r.min_thickness_mm.unwrap();
        assert!((m - 0.4).abs() < 0.05, "min thickness {m}");

        let cube = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let r = check_wall_thickness(&cube, 0.8);
        assert!(!r.flagged, "{r:?}");
        // Rays only search the threshold distance, so a thick solid has no hit.
        assert!(r.min_thickness_mm.is_none(), "{r:?}");
    }

    #[test]
    fn threshold_is_configurable_and_controls_pass() {
        let cube = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        assert!(!check_wall_thickness(&cube, 5.0).flagged);
        assert!(check_wall_thickness(&cube, 12.0).flagged);
        for m in [
            box_mesh(Vec3::ZERO, Vec3::new(20.0, 15.0, 10.0)),
            cylinder(5.0, 10.0, 24),
            icosphere(8.0, 2),
        ] {
            let r = check_wall_thickness(&m, 0.8);
            assert!(!r.flagged, "false thin-wall warning: {r:?}");
        }
        // Cooperative control: a false poll stops before sampling; a true
        // poll matches the plain report.
        assert!(check_wall_thickness_with_control(&cube, 0.8, &|| false).is_none());
        let gated = check_wall_thickness_with_control(&cube, 0.8, &|| true).unwrap();
        assert_eq!(
            serde_json::to_value(gated).unwrap(),
            serde_json::to_value(check_wall_thickness(&cube, 0.8)).unwrap()
        );
    }
}
