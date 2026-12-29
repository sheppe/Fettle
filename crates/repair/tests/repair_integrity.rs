// SPDX-License-Identifier: MIT
//! Phase 3.8-fix (DR8-T2) repair-integrity regressions: a non-planar hole
//! whose fill used to leave introduced inconsistent edges on a clean pre mesh,
//! plus honest blocking accounting for genuinely residual orientation defects.

use fettle_geom::{Mesh, Vec3, diagnose_welded, strict_watertight};
use fettle_repair::{RepairOptions, repair_with_options};

fn opts() -> RepairOptions {
    RepairOptions::default()
}

/// Closed tetrahedron missing two faces: existing faces [0,1,2] and [0,2,3]
/// share diagonal 0-2 (forbidding the fill from duplicating it) and the four
/// boundary vertices project folded. The correct fill patch uses diagonal 1-3
/// and must be wound in loop order; the old min-area fill flipped one triangle
/// by projected area sign, leaving 3 inconsistent edges and
/// `partially_repaired` with `issues_remaining == 0` (the dragon-head class).
fn folded_tetra() -> Mesh {
    Mesh {
        positions: vec![
            Vec3::new(0.1, 0.2, 0.0),
            Vec3::new(1.3, 0.1, 0.2),
            Vec3::new(-0.2, 1.1, 0.1),
            Vec3::new(0.3, 0.2, 1.4),
        ],
        tris: vec![[0, 1, 2], [0, 2, 3]],
    }
}

#[test]
fn single_pass_repairs_folded_nonplanar_hole_to_strict_kernel_valid() {
    let out = repair_with_options(&folded_tetra(), &opts());
    let r = &out.report;
    assert_eq!(r.result.status, "repaired", "{r:?}");
    assert!(r.result.watertight, "{r:?}");
    assert!(r.kernel_valid, "{}", r.kernel_status);
    assert_eq!(r.result.issues_remaining, 0);
    assert_eq!(r.post.boundary_edges, 0);
    assert_eq!(r.post.inconsistent_edges, 0);
    assert_eq!(r.post.inverted_shells, 0);
    assert_eq!(out.mesh.tris.len(), 4);
    let d = diagnose_welded(&out.mesh);
    assert!(strict_watertight(&d), "{d:?}");
    assert!(d.volume > 0.0, "volume {}", d.volume);
    let flagged = r.issues.iter().filter(|i| i.outcome == "flagged").count();
    assert_eq!(
        r.result.issues_found,
        r.result.issues_fixed + r.result.issues_remaining + flagged
    );
}

/// Minimal 6-vertex, 10-triangle triangulation of the real projective plane
/// (every edge has exactly two faces; non-orientable). Winding cannot be made
/// globally consistent, so the post-repair residual must be counted as a
/// blocking `flipped_normals` issue rather than `issues_remaining == 0`.
fn projective_plane() -> Mesh {
    let positions = vec![
        Vec3::new(0.11, 0.23, 0.97),
        Vec3::new(0.71, -0.51, 0.29),
        Vec3::new(-0.43, 0.62, 0.83),
        Vec3::new(-0.77, -0.19, -0.55),
        Vec3::new(0.29, -0.88, -0.64),
        Vec3::new(-0.58, 0.31, -0.75),
    ];
    let tris = vec![
        [0, 1, 2],
        [0, 1, 3],
        [0, 2, 4],
        [0, 3, 5],
        [0, 4, 5],
        [1, 2, 5],
        [1, 3, 4],
        [1, 4, 5],
        [2, 3, 4],
        [2, 3, 5],
    ];
    Mesh { positions, tris }
}

#[test]
fn residual_orientation_is_counted_as_blocking_remaining_issue() {
    let mut o = opts();
    o.validate_with_kernel = false;
    let out = repair_with_options(&projective_plane(), &o);
    let r = &out.report;
    assert!(
        r.post.inconsistent_edges > 0,
        "fixture must retain conflicting winding: {:?}",
        r.post
    );
    assert!(!r.result.watertight);
    assert_ne!(r.result.status, "repaired");
    assert!(r.result.issues_remaining > 0, "{r:?}");
    let issue = r
        .issues
        .iter()
        .find(|i| i.category == "flipped_normals")
        .expect("blocking flipped_normals issue must be present");
    assert_eq!(issue.severity, "blocking");
    assert!(matches!(issue.outcome.as_str(), "partial" | "unfixed"));
    assert!(issue.found.contains("flipped face") && issue.found.contains("(blocking)"));
    assert!(issue.count >= 1);
    let flag = |outcome: &str| r.issues.iter().filter(|i| i.outcome == outcome).count();
    assert_eq!(
        r.result.issues_found,
        flag("fixed") + flag("partial") + flag("unfixed") + flag("flagged")
    );
    assert_eq!(r.result.issues_remaining, flag("partial") + flag("unfixed"));
}

#[test]
fn large_mesh_above_configured_bound_discloses_unchecked_self_intersections() {
    let mesh = fettle_geom::shapes::grid_cube(65, 20.0);
    assert!(mesh.tris.len() > 50_000, "fixture tris {}", mesh.tris.len());
    let mut o = opts();
    o.validate_with_kernel = false;
    // Branch A's repair bound is 2,000,000 triangles by default; lower it for
    // this fixture so the above-bound Branch B disclosure path stays covered
    // without allocating a multi-million-triangle mesh.
    o.self_intersection_max_tris = fettle_geom::diagnose::SELF_INTERSECTION_MAX_TRIS;
    let out = repair_with_options(&mesh, &o);
    let r = &out.report;
    assert!(!r.post.self_intersections_checked);
    let note = r
        .notes
        .iter()
        .find(|n| n.code == "self_intersections_unchecked")
        .expect("large mesh must disclose skipped self-intersection check");
    assert_eq!(note.level, "info");
    assert_eq!(
        note.message,
        "Note: self-intersections were not checked for meshes above 2,000,000 triangles."
    );
    let sentence = fettle_repair::report_result_sentence(r, r.result.watertight);
    assert!(
        sentence.ends_with(
            " Note: self-intersections were not checked for meshes above 2,000,000 triangles."
        ),
        "{sentence}"
    );
    let json = serde_json::to_value(r).unwrap();
    assert_eq!(
        json["notes"][0]["code"], "self_intersections_unchecked",
        "{json}"
    );
    assert_eq!(
        json["notes"][0]["message"],
        "Note: self-intersections were not checked for meshes above 2,000,000 triangles."
    );
    assert_eq!(json["post"]["self_intersections_checked"], false);

    // Small meshes stay checked and never show the disclosure.
    let small = repair_with_options(
        &fettle_geom::shapes::box_mesh(fettle_geom::Vec3::ZERO, fettle_geom::Vec3::splat(10.0)),
        &o,
    );
    assert!(small.report.post.self_intersections_checked);
    assert!(
        small
            .report
            .notes
            .iter()
            .all(|n| n.code != "self_intersections_unchecked")
    );
    let small_sentence =
        fettle_repair::report_result_sentence(&small.report, small.report.result.watertight);
    assert!(
        !small_sentence.contains("self-intersections were not checked"),
        "{small_sentence}"
    );
}
