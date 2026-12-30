// SPDX-License-Identifier: MIT
//! D-F14-10: thickness advisories stay on closed meshes with residual
//! vertex-only non-manifold pins, normal and deep paths.

use fettle_geom::{Vec3, diagnose_welded, shapes::box_mesh, strict_watertight, thickness_ready};
use fettle_repair::{
    DeepRepairOptions, RepairOptions, deep_repair_with_options, repair_with_options,
    report_result_sentence,
};

fn append_mesh(dst: &mut fettle_geom::Mesh, src: &fettle_geom::Mesh, offset: Vec3) {
    let base = dst.positions.len() as u32;
    dst.positions
        .extend(src.positions.iter().map(|&p| p + offset));
    dst.tris.extend(
        src.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
}

/// Two closed boxes touching only at a corner (2-fan bowtie) with a closed
/// wall cube inside the second box that rejects every ladder placement of its
/// moved fan, so repair honestly leaves the vertex unsplit. The wall itself
/// is far thinner than 0.8 mm, so thickness must flag it.
fn closed_bowtie_with_blocking_thin_wall() -> fettle_geom::Mesh {
    let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    append_mesh(
        &mut mesh,
        &box_mesh(Vec3::splat(10.0), Vec3::splat(10.0)),
        Vec3::ZERO,
    );
    append_mesh(
        &mut mesh,
        &box_mesh(Vec3::new(10.0001, 10.0001, 10.0001), Vec3::splat(0.03)),
        Vec3::ZERO,
    );
    fettle_geom::weld_exact(&mesh).0
}

fn opts() -> RepairOptions {
    RepairOptions {
        validate_with_kernel: false,
        wall_thickness_mm: Some(0.8),
        ..RepairOptions::default()
    }
}

fn thin_issue(report: &fettle_repair::RepairReport) -> &fettle_repair::ReportIssue {
    report
        .issues
        .iter()
        .find(|i| i.category == "thin_walls")
        .unwrap_or_else(|| panic!("thin_walls issue missing; issues={:?}", report.issues))
}

#[test]
fn closed_mesh_with_residual_nm_vertex_still_gets_thin_wall_advisory() {
    let mesh = closed_bowtie_with_blocking_thin_wall();
    let out = repair_with_options(&mesh, &opts());
    let r = &out.report;
    let post = diagnose_welded(&out.mesh);
    assert_eq!(post.non_manifold_vertices, 1, "{post:?}");
    assert!(!strict_watertight(&post), "{post:?}");
    assert!(thickness_ready(&post), "{post:?}");
    assert_eq!(post.boundary_edges, 0);
    assert_eq!(post.non_manifold_edges, 0);
    assert_eq!(post.inconsistent_edges, 0);
    assert_eq!(post.degenerate_triangles, 0);
    assert!(post.volume > 0.0);

    let thin = thin_issue(r);
    assert_eq!(thin.severity, "warning");
    assert_eq!(thin.outcome, "unchanged");
    assert!(thin.count >= 1);
    let sentence = report_result_sentence(r, r.result.watertight);
    assert!(
        sentence.contains("Warning: thin walls — thinnest "),
        "{sentence}"
    );
    assert!(
        sentence.ends_with("mm."),
        "thin suffix must be last for normal repair: {sentence}"
    );
    // Advisory only: blocking counters/verdict are unchanged; warnings count
    // includes the disconnected-piece warning plus the restored thin-wall one.
    assert_eq!(r.result.warnings, 2);
    assert_eq!(r.result.issues_remaining, 1);
    assert_eq!(r.result.issues_fixed, 0);
}

#[test]
fn deep_path_with_residual_nm_vertex_still_gets_thin_wall_advisory() {
    let mesh = closed_bowtie_with_blocking_thin_wall();
    let deep_opts = DeepRepairOptions {
        max_rounds: 2,
        max_time_s: 60.0,
    };
    let out = deep_repair_with_options(&mesh, &opts(), &deep_opts, &mut |_, _, _, _| {});
    let r = &out.outcome.report;
    let post = diagnose_welded(&out.outcome.mesh);
    assert_eq!(post.non_manifold_vertices, 1, "{post:?}");
    assert!(thickness_ready(&post), "{post:?}");
    assert!(!out.deep.watertight);
    assert_eq!(out.deep.stopped, "no_progress");
    assert_eq!(out.deep.rounds, 2);

    let thin = thin_issue(r);
    assert_eq!(thin.outcome, "unchanged");
    assert!(thin.count >= 1);
    let sentence = report_result_sentence(r, r.result.watertight);
    let warn_pos = sentence
        .find("Warning: thin walls — thinnest ")
        .unwrap_or_else(|| panic!("thin suffix missing: {sentence}"));
    let note_pos = sentence
        .find(" Note: deep repair stopped after 2 rounds — no further progress:")
        .unwrap_or_else(|| panic!("deep note missing: {sentence}"));
    assert!(
        warn_pos < note_pos,
        "thin-wall suffix must precede the deep Note clause: {sentence}"
    );
    let note = r
        .notes
        .iter()
        .find(|n| n.code == "deep_repair_no_progress")
        .expect("deep no-progress note");
    assert!(sentence.ends_with(&note.message), "{sentence}");
}

#[test]
fn clean_thick_control_is_unchanged() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let out = repair_with_options(&mesh, &opts());
    let r = &out.report;
    assert_eq!(r.result.status, "clean");
    assert!(r.issues.iter().all(|i| i.category != "thin_walls"));
    let sentence = report_result_sentence(r, r.result.watertight);
    assert!(!sentence.contains("Warning: thin walls"), "{sentence}");
    assert!(strict_watertight(&diagnose_welded(&out.mesh)));
}

#[test]
fn boundary_edges_suppress_thin_wall_advisory() {
    // Unit-level predicate guard (open/edge-manifold failures): the normal
    // repair thickness gate uses this exact predicate, so an open post mesh
    // cannot get an advisory even when a 0.4 mm slab would otherwise be thin.
    let mut d = fettle_geom::Diagnostics {
        triangles: 12,
        volume: 16.0,
        ..Default::default()
    };
    assert!(thickness_ready(&d));
    d.boundary_edges = 3;
    assert!(!thickness_ready(&d));
}
