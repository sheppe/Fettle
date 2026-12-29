// SPDX-License-Identifier: MIT
//! DR13-T2 Branch A (large-mesh self-intersection honesty) + DR9-F1 cavity
//! parity through the repair pipeline.

use fettle_geom::{
    Mesh, Vec3, count_self_intersections, diagnose_welded,
    shapes::{box_mesh, grid_cube, icosphere},
    strict_watertight, weld_exact,
};
use fettle_repair::{
    DeepRepairOptions, RepairOptions, deep_repair_with_options, repair_with_options,
    report_result_sentence,
};

fn append_mesh(dst: &mut Mesh, src: &Mesh, offset: Vec3) -> u32 {
    let base = dst.positions.len() as u32;
    dst.positions
        .extend(src.positions.iter().map(|&p| p + offset));
    dst.tris.extend(
        src.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
    base
}

fn flip_all(mesh: &mut Mesh) {
    for t in &mut mesh.tris {
        t.swap(1, 2);
    }
}

/// One closed thin grid cube (>50k triangles) whose top face is pushed down
/// through the bottom face: a deterministic single-shell self-intersection
/// fixture, plus one duplicate face so repair has a fixed issue alongside the
/// residual intra-shell intersections.
fn self_intersecting_thin_grid_cube() -> Mesh {
    let n = 65usize;
    let s = 20.0f64;
    let mut mesh = grid_cube(n, s);
    for p in &mut mesh.positions {
        if (p.z - s).abs() < 1e-9 && p.x > 1.0 && p.x < 19.0 && p.y > 1.0 && p.y < 19.0 {
            // Dent through the bottom plane; slight x/y shift keeps crossing
            // lines off the bottom grid's exact diagonals so the strict
            // segment/triangle detector sees them.
            p.z = -4.0;
            p.x += 0.137;
            p.y += 0.071;
        }
    }
    for p in &mut mesh.positions {
        p.z *= 0.01; // 0.2 mm thin slab; dent reaches -0.04
    }
    let dup = mesh.tris[0];
    mesh.tris.push(dup);
    assert!(mesh.tris.len() > 50_000, "fixture tris={}", mesh.tris.len());
    mesh
}

fn cavity_mesh(inner_negative: bool) -> Mesh {
    let outer = icosphere(10.0, 2);
    let mut inner = icosphere(5.0, 2);
    if inner_negative {
        // Legitimate cavity: reversed inner shell has negative signed volume.
        flip_all(&mut inner);
    }
    let mut mesh = outer;
    append_mesh(&mut mesh, &inner, Vec3::ZERO);
    mesh
}

#[test]
fn branch_a_checks_large_mesh_and_keeps_residual_intersections_blocking() {
    let mesh = self_intersecting_thin_grid_cube();
    let o = RepairOptions {
        validate_with_kernel: false,
        wall_thickness_mm: Some(0.8),
        ..RepairOptions::default()
    };
    assert_eq!(o.self_intersection_max_tris, 2_000_000);
    let out = repair_with_options(&mesh, &o);
    let r = &out.report;
    assert!(r.pre.self_intersections_checked, "{:?}", r.pre);
    assert!(r.post.self_intersections_checked, "{:?}", r.post);
    let (welded, _) = weld_exact(&mesh);
    let expected_pre = count_self_intersections(&welded, None, 100_000);
    assert!(
        expected_pre > 0,
        "fixture must self-intersect; got {expected_pre}"
    );
    assert_eq!(r.pre.self_intersections, expected_pre);
    let expected_post = count_self_intersections(&out.mesh, None, 100_000);
    assert_eq!(r.post.self_intersections, expected_post);
    assert!(expected_post > 0, "residual intersections must remain");

    let issue = r
        .issues
        .iter()
        .find(|i| i.category == "self_intersections")
        .expect("self-intersection issue must be reported");
    assert_eq!(issue.severity, "blocking");
    assert_eq!(issue.count, expected_pre);
    assert!(matches!(issue.outcome.as_str(), "partial" | "unfixed"));
    assert_eq!(
        issue
            .detail
            .get("intersecting_pairs")
            .and_then(|v| v.as_u64()),
        Some(expected_pre as u64)
    );
    let expected_found = format!(
        "Found {expected_pre} self-intersections (blocking) — faces pass through each other."
    );
    assert_eq!(issue.found, expected_found);
    let fixed_msg = issue.fixed.as_deref().expect("residual sentence");
    assert!(
        !fixed_msg.contains("overlapping shells were not merged"),
        "intra-shell copy must not talk about merging shells: {fixed_msg}"
    );
    if expected_post == expected_pre {
        assert_eq!(
            fixed_msg,
            format!(
                "Could not fix: {expected_pre} self-intersections (blocking) — repair left all {expected_pre} intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
            )
        );
    } else if expected_post < expected_pre {
        assert_eq!(
            fixed_msg,
            format!(
                "Could not fix: {expected_post} self-intersections (blocking) — {} of {expected_pre} intersecting triangle pairs resolved; {expected_post} remain. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.",
                expected_pre - expected_post
            )
        );
    }
    assert!(
        r.notes
            .iter()
            .all(|n| n.code != "self_intersections_unchecked"),
        "checked large mesh must not emit the unchecked note: {:?}",
        r.notes
    );
    let sentence = report_result_sentence(r, r.result.watertight);
    assert!(
        !sentence.contains("self-intersections were not checked"),
        "{sentence}"
    );
    assert!(
        !matches!(r.result.status.as_str(), "repaired" | "clean"),
        "residual intersections must block a Repaired verdict, got {sentence}"
    );
    assert_eq!(
        r.result.status, "partially_repaired",
        "duplicate fixed + residual blocking issue => partially_repaired: {sentence}"
    );
    assert!(r.result.issues_remaining >= 1, "{:?}", r.result);
    assert_eq!(
        r.result.issues_found,
        r.result.issues_fixed
            + r.result.issues_remaining
            + r.issues.iter().filter(|i| i.outcome == "flagged").count()
    );
    // Thin-wall warnings must still be computed despite residual intersections.
    let thin = r
        .issues
        .iter()
        .find(|i| i.category == "thin_walls")
        .expect("thin walls must be reported under Branch A");
    assert_eq!(thin.outcome, "unchanged");
    assert!(sentence.contains("Warning: thin walls"), "{sentence}");
}

#[test]
fn branch_a_thin_mesh_without_residual_still_has_no_unchecked_note() {
    // A >50k clean mesh is now checked (Branch A) with no Branch B note.
    let mesh = grid_cube(65, 20.0);
    assert!(mesh.tris.len() > 50_000);
    let o = RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    };
    let out = repair_with_options(&mesh, &o);
    let r = &out.report;
    assert!(r.post.self_intersections_checked, "{:?}", r.post);
    assert_eq!(r.post.self_intersections, 0);
    assert!(
        r.notes
            .iter()
            .all(|n| n.code != "self_intersections_unchecked")
    );
    let sentence = report_result_sentence(r, r.result.watertight);
    assert!(
        !sentence.contains("self-intersections were not checked"),
        "{sentence}"
    );
}

#[test]
fn cavity_repair_preserves_volume_and_winding() {
    // Legitimate cavity: outer sphere positive, inner reversed (negative).
    let mesh = cavity_mesh(true);
    let before_vol = mesh.signed_volume();
    let outer_vol = icosphere(10.0, 2).signed_volume();
    let inner_vol = icosphere(5.0, 2).signed_volume();
    assert!(before_vol > 0.0);
    assert!((before_vol - (outer_vol - inner_vol)).abs() < 1e-6);

    let o = RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    };
    let out = repair_with_options(&mesh, &o);
    let r = &out.report;
    assert_eq!(r.pre.shells, 2, "{:?}", r.pre);
    assert_eq!(r.pre.inverted_shells, 0, "{:?}", r.pre);
    assert_eq!(r.post.shells, 2, "{:?}", r.post);
    assert_eq!(r.post.inverted_shells, 0, "{:?}", r.post);
    assert!(strict_watertight(&r.post), "{:?}", r.post);
    let after_vol = out.mesh.signed_volume();
    assert!(
        (after_vol - before_vol).abs() < 1e-4,
        "cavity repair changed volume: {before_vol} -> {after_vol}"
    );
    assert!(
        r.actions_taken.iter().all(|a| a.code != "flip_shells"),
        "legitimate cavity must not be flipped: {:?}",
        r.actions_taken
    );
    assert!(
        !matches!(
            r.result.status.as_str(),
            "partially_repaired" | "could_not_repair"
        ),
        "valid cavity must not look broken: {:?}",
        r.result
    );
}

#[test]
fn embedded_positive_inner_shell_is_left_unchanged() {
    // Negative-root parity (D-F13-8): a positive inner shell at odd depth is
    // not a parity mismatch and must not be flipped into a cavity.
    let mesh = cavity_mesh(false);
    let outer_vol = icosphere(10.0, 2).signed_volume();
    let inner_vol = icosphere(5.0, 2).signed_volume();
    let before_vol = mesh.signed_volume();
    assert!((before_vol - (outer_vol + inner_vol)).abs() < 1e-6);
    let o = RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    };
    let out = repair_with_options(&mesh, &o);
    let after_vol = out.mesh.signed_volume();
    assert!(
        (after_vol - before_vol).abs() < 1e-4,
        "positive embedded shell must keep its sign: {before_vol} -> {after_vol}"
    );
    assert_eq!(out.report.pre.inverted_shells, 0);
    assert_eq!(out.report.post.inverted_shells, 0);
    assert!(
        out.report
            .actions_taken
            .iter()
            .all(|a| a.code != "flip_shells"),
        "positive shell must not be flipped: {:?}",
        out.report.actions_taken
    );
    let info = fettle_geom::shell_nesting(&out.mesh);
    assert_eq!(info.len(), 2);
    assert!(info.iter().all(|s| !s.inverted));
    assert!(info.iter().all(|s| s.volume > 0.0));
}

#[test]
fn truly_inverted_outer_shell_is_fixed_by_repair() {
    // A closed negative shell at even depth (depth 0) is a real inverted root
    // and must still be flipped outward.
    let mut mesh = icosphere(10.0, 2);
    flip_all(&mut mesh);
    let before_vol = mesh.signed_volume();
    assert!(before_vol < 0.0);
    let o = RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    };
    let out = repair_with_options(&mesh, &o);
    let after_vol = out.mesh.signed_volume();
    assert!(
        (after_vol + before_vol).abs() < 1e-4,
        "inverted root must be flipped outward: {before_vol} -> {after_vol}"
    );
    assert!(after_vol > 0.0);
    assert_eq!(out.report.pre.inverted_shells, 1);
    assert_eq!(out.report.post.inverted_shells, 0);
    let issue = out
        .report
        .issues
        .iter()
        .find(|i| i.category == "flipped_normals")
        .expect("inverted root must be fixed via flipped_normals");
    assert_eq!(issue.outcome, "fixed");
    assert!(
        out.report
            .actions_taken
            .iter()
            .any(|a| a.code == "flip_shells"),
        "{:?}",
        out.report.actions_taken
    );
}

#[test]
fn deep_residual_intersections_keep_shared_copy_and_pre_pair_detail() {
    // Two overlapping closed cubes, merge disabled: deep repair keeps the
    // residual intersections and must reuse the canonical residual sentence.
    let mut mesh = fettle_geom::shapes::box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let mut b = fettle_geom::shapes::box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    for p in &mut b.positions {
        *p += Vec3::new(3.0, 2.0, 1.0);
    }
    append_mesh(&mut mesh, &b, Vec3::ZERO);
    let opts = RepairOptions {
        validate_with_kernel: false,
        overlap_merge_max_tris: 1,
        ..RepairOptions::default()
    };
    let mut noop = |_: &str, _: usize, _: usize, _: usize| {};
    let out = deep_repair_with_options(&mesh, &opts, &DeepRepairOptions::default(), &mut noop);
    let r = &out.outcome.report;
    assert!(r.deep.is_some());
    assert!(r.pre.self_intersections_checked && r.post.self_intersections_checked);
    let pre = r.pre.self_intersections;
    let post = r.post.self_intersections;
    assert!(pre > 0 && post > 0, "fixture pre={pre} post={post}");
    let issue = r
        .issues
        .iter()
        .find(|i| i.category == "self_intersections")
        .expect("deep self-intersection issue");
    let msg = issue.fixed.as_deref().unwrap_or("");
    assert!(
        !msg.contains("after deep repair") && !msg.contains("overlapping shells were not merged"),
        "deep must not invent residual copy: {msg}"
    );
    if pre == post {
        assert!(msg.contains("repair left all"), "{msg}");
    }
    assert!(
        msg.contains(&pre.to_string()) && msg.contains(&post.to_string()),
        "{msg}"
    );
    assert_eq!(
        issue
            .detail
            .get("intersecting_pairs")
            .and_then(|v| v.as_u64()),
        Some(pre as u64),
        "JSON detail must keep the pre-repair pair count: {:?}",
        issue.detail
    );
    assert!(
        r.notes
            .iter()
            .all(|n| n.code != "self_intersections_unchecked")
    );
    assert_ne!(r.result.status, "repaired");
}

#[test]
fn boolean_cleanup_preserves_legitimate_cavity() {
    let mesh = cavity_mesh(true);
    let before = mesh.signed_volume();
    let out = fettle_repair::cleanup_boolean_output(&mesh);
    assert!(out.watertight, "cleanup must stay watertight: {out:?}");
    let after = out.mesh.signed_volume();
    assert!(
        (after - before).abs() < 1e-4,
        "cleanup changed cavity volume: {before} -> {after}"
    );
    let info = fettle_geom::shell_nesting(&out.mesh);
    assert_eq!(info.len(), 2, "{info:?}");
    let cavity = info.iter().find(|s| s.depth == 1).expect("cavity shell");
    assert!(cavity.closed && cavity.volume < 0.0 && !cavity.inverted);
    assert_eq!(info.iter().filter(|s| s.inverted).count(), 0);
}

#[test]
fn unoriented_face_count_skips_legitimate_cavity_but_flags_real_inversion() {
    let mut m = box_mesh(Vec3::splat(-10.0), Vec3::splat(20.0));
    let mut cavity = box_mesh(Vec3::splat(-7.0), Vec3::splat(14.0));
    flip_all(&mut cavity);
    append_mesh(&mut m, &cavity, Vec3::ZERO);
    let mut separate = box_mesh(Vec3::new(25.0, 0.0, 0.0), Vec3::splat(2.0));
    flip_all(&mut separate);
    append_mesh(&mut m, &separate, Vec3::ZERO);
    let d = diagnose_welded(&m);
    assert_eq!(
        d.inverted_shells, 1,
        "only the separate depth-0 shell is inverted: {d:?}"
    );
    // Exactly the 12 faces of the separate inverted cube; the 12-face
    // legitimate cavity must not be flagged.
    assert_eq!(fettle_repair::count_unoriented_faces(&m, &d), 12, "{d:?}");
    let stats = fettle_geom::normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 1);
    assert_eq!(stats.legitimate_cavities, 1);
    assert_eq!(stats.faces_flipped, 12);
}
