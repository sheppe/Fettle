// SPDX-License-Identifier: MIT
//! DR15-T2 seam-zone splice tests: trigger/guard negatives, rollback fallback
//! (reference/splice mismatch must not add the remesh action), deterministic
//! helpers, and clean-control/no-op behavior.
//!
//! A synthetic end-to-end seam fixture that both passes the pair-cluster gate
//! and matches raw boundary loops 1:1 in the kernel reference was not
//! constructible here (grid/icosphere dent references cut new intersection
//! vertices so loop sets do not match, and planar grids are re-triangulated
//! wholesale by the kernel); the owner-ship clean splice is verified by the
//! tester probe. Internal face/edge-map/trigger/rollback paths are unit-tested
//! in `crates/repair/src/seam.rs`.

use fettle_geom::{
    Mesh, Vec3, diagnose_welded,
    shapes::{box_mesh, grid_cube},
    strict_watertight, weld_exact,
};
use fettle_repair::{RepairOptions, repair_with_options};

fn repair(mesh: &Mesh) -> fettle_repair::RepairOutcome {
    repair_with_options(
        mesh,
        &RepairOptions {
            validate_with_kernel: true,
            wall_thickness_mm: Some(0.8),
            ..RepairOptions::default()
        },
    )
}

fn had_remesh(out: &fettle_repair::RepairOutcome) -> bool {
    out.report
        .actions_taken
        .iter()
        .any(|a| a.code == "remesh_seam_zones")
}

/// Wavy thin slab with a central dent through the bottom: passes the seam
/// scalar+cluster trigger and gets a strict clean kernel reference, but the
/// reference cuts new intersections so the raw boundary loop set does not
/// match 1:1. The seam pass must return None and leave the normal pipeline in
/// charge (no `remesh_seam_zones` action, no geometry from the reference).
fn wavy_dented_grid_cube(n: usize) -> Mesh {
    let s = 20.0f64;
    let raw = grid_cube(n, s);
    let (mut mesh, _) = weld_exact(&raw);
    let step = s / n as f64;
    let cx = s * 0.5;
    for (i, p) in mesh.positions.iter_mut().enumerate() {
        let t = i as f64;
        p.x += 0.02 * (t * 0.713).sin();
        p.y += 0.02 * (t * 1.171).cos();
        p.z += 0.5 * (t * 0.317).sin();
        if (p.z - s).abs() < 0.6 && (p.x - cx).abs() < step * 0.25 && (p.y - cx).abs() < step * 0.25
        {
            p.z = -4.0;
            p.x += 0.0137;
            p.y += 0.0071;
        }
        *p = Vec3::new(p.x as f32 as f64, p.y as f32 as f64, p.z as f32 as f64);
    }
    for p in &mut mesh.positions {
        p.z = (p.z * 0.01) as f32 as f64;
    }
    mesh
}

#[test]
fn splice_mismatch_rolls_back_without_remesh_action() {
    let mesh = wavy_dented_grid_cube(10);
    let d = diagnose_welded(&mesh);
    assert!(d.self_intersections > 0 && d.boundary_edges == 0, "{d:?}");
    assert!(strict_watertight(&d));
    let out = repair(&mesh);
    assert!(
        !had_remesh(&out),
        "mismatched reference must roll back: {:?}",
        out.report.actions_taken
    );
    assert!(
        out.report
            .issues
            .iter()
            .any(|i| i.category == "self_intersections"
                && matches!(i.outcome.as_str(), "unfixed" | "partial")),
        "{:?}",
        out.report.issues
    );
    assert_eq!(mesh.tris.len(), 1200);
}

#[test]
fn trigger_negatives_never_remesh() {
    // clean box: 0 pairs -> skipped.
    let clean = repair(&box_mesh(Vec3::ZERO, Vec3::splat(10.0)));
    assert!(!had_remesh(&clean));
    assert_eq!(clean.report.result.status, "clean");

    // Open mesh (boundary edges after weld): skipped.
    let mut open = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    open.tris.pop();
    let o = repair(&open);
    assert!(!had_remesh(&o), "{:?}", o.report.actions_taken);

    // Duplicate face (duplicate_faces > 0 in pre): skipped.
    let mut dup = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let t = dup.tris[0];
    dup.tris.push(t);
    let o = repair(&dup);
    assert!(!had_remesh(&o), "{:?}", o.report.actions_taken);

    // Inconsistent winding: skipped.
    let mut flip = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    flip.tris[0].swap(1, 2);
    let o = repair(&flip);
    assert!(!had_remesh(&o), "{:?}", o.report.actions_taken);

    // Two overlapping boxes: pair cluster spans far beyond 25% of diagonal /
    // pairs belong to intersecting shell pairs -> never remeshed.
    let mut two = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let other = box_mesh(Vec3::new(5.0, 2.0, 3.0), Vec3::new(15.0, 12.0, 13.0));
    let base = two.positions.len() as u32;
    two.positions.extend(other.positions.iter().copied());
    two.tris.extend(
        other
            .tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
    let o = repair(&two);
    assert!(!had_remesh(&o), "{:?}", o.report.actions_taken);
}

#[test]
fn clean_box_repair_is_deterministic_and_deep_clean_noop() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let a = repair(&mesh);
    let b = repair(&mesh);
    assert_eq!(a.mesh.positions, b.mesh.positions);
    assert_eq!(a.mesh.tris, b.mesh.tris);
    assert_eq!(
        serde_json::to_string(&a.report.result).unwrap(),
        serde_json::to_string(&b.report.result).unwrap()
    );
    let deep = fettle_repair::deep_repair_with_options(
        &mesh,
        &RepairOptions::default(),
        &fettle_repair::DeepRepairOptions::default(),
        &mut |_, _, _, _| {},
    );
    assert_eq!(deep.deep.stopped, "clean");
    assert_eq!(deep.deep.rounds, 1);
    assert!(deep.outcome.report.actions_taken.is_empty());
}
