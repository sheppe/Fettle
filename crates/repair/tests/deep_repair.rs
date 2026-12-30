// SPDX-License-Identifier: MIT
//! Deep repair regression tests: iterative convergence, honest non-convergence,
//! report fields and bounded budgets. Uses synthetic sliver-box fixtures so the
//! suite stays fast and deterministic.

use fettle_geom::{
    Mesh, Vec3, count_self_intersections, diagnose_welded, shapes::box_mesh, shapes::grid_cube,
    strict_watertight, weld_exact,
};
use fettle_repair::{
    DeepRepairOptions, RepairOptions, ReportIssue, deep_repair, deep_repair_with_control,
    deep_repair_with_options, deep_stopped_note, repair_with_control, repair_with_options,
    report_result_sentence,
};
use std::sync::atomic::{AtomicBool, Ordering};

/// Replace one face triangle `[a,b,c]` with a 3-triangle fan around a new
/// interior point `p` near the midpoint of edge a-b (long-edge sliver: all
/// edges are long, so the sliver-collapse pass cannot fix it).
fn long_sliver_box() -> Mesh {
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(20.0));
    let t = m.tris[0];
    let a = m.positions[t[0] as usize];
    let b = m.positions[t[1] as usize];
    let c = m.positions[t[2] as usize];
    let p = a * 0.5 + b * 0.5 + (c - a * 0.5 - b * 0.5) * 1e-12;
    let pi = m.positions.len() as u32;
    m.positions.push(p);
    m.tris[0] = [t[0], t[1], pi];
    m.tris.push([t[1], t[2], pi]);
    m.tris.push([t[2], t[0], pi]);
    m
}

/// Replace one face triangle with an inner near-collinear sliver triangle
/// (short edges, tiny area) and a ring of six triangles. Topologically closed
/// with no boundary; single-pass repair removes the sliver, the fill recreates
/// it (remaining degenerate/boundary), and the deep sliver-collapse closes it.
fn sliver_face_box() -> Mesh {
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(20.0));
    let t = m.tris[0];
    let a = m.positions[t[0] as usize];
    let b = m.positions[t[1] as usize];
    let c = m.positions[t[2] as usize];
    let map = |x: f64, y: f64| a + (b - a) * x + (c - a) * y;
    let cx = 1.0 / 3.0;
    let cy = 1.0 / 3.0;
    let (dx, dy) = (1e-5, 1e-9);
    let iu = m.positions.len() as u32;
    m.positions.push(map(cx - dx, cy));
    m.positions.push(map(cx + dx, cy));
    m.positions.push(map(cx, cy + dy));
    let iv = iu + 1;
    let iw = iu + 2;
    m.tris[0] = [t[0], t[1], iv];
    m.tris.push([t[0], iv, iu]);
    m.tris.push([t[1], t[2], iw]);
    m.tris.push([t[1], iw, iv]);
    m.tris.push([t[2], t[0], iu]);
    m.tris.push([t[2], iu, iw]);
    m.tris.push([iu, iv, iw]);
    m
}

fn opts() -> RepairOptions {
    RepairOptions {
        validate_with_kernel: false,
        ..Default::default()
    }
}

/// Topology-clean self-intersecting fixture with one fixable duplicate face:
/// the folded grid keeps checked residual pairs after repair; the duplicate
/// gives round 1 a real fix so the honest verdict is partially_repaired.
fn folded_grid_with_duplicate() -> Mesh {
    let n = 24usize;
    let s = 20.0f64;
    let mut mesh = grid_cube(n, s);
    for p in &mut mesh.positions {
        if (p.z - s).abs() < 1e-9 && p.x > 1.0 && p.x < 19.0 && p.y > 1.0 && p.y < 19.0 {
            p.z = -4.0;
            p.x += 0.137;
            p.y += 0.071;
        }
    }
    mesh.tris.push(mesh.tris[0]);
    mesh
}

#[test]
fn deep_repair_converges_where_single_pass_leaves_a_sliver() {
    let mesh = sliver_face_box();
    let single = repair_with_options(&mesh, &opts());
    let single_diag = diagnose_welded(&single.mesh);
    assert!(
        !strict_watertight(&single_diag),
        "fixture should not be strictly watertight after one normal pass: {single_diag:?}"
    );
    let deep = deep_repair(&mesh, &opts());
    assert!(
        deep.deep.watertight,
        "deep repair must converge: {:?}",
        deep.deep
    );
    assert!(
        (1..=5).contains(&deep.deep.rounds),
        "rounds {}",
        deep.deep.rounds
    );
    assert!(strict_watertight(&diagnose_welded(&deep.outcome.mesh)));
    assert_eq!(deep.outcome.report.result.status, "repaired");
    assert_eq!(deep.outcome.report.result.issues_remaining, 0);
    assert!(deep.outcome.report.deep.is_some());
    assert_eq!(deep.deep.stopped, "clean");
    // Volume must stay that of the 20 mm box.
    assert!((deep.outcome.report.result.volume_mm3 - 8000.0).abs() < 1.0);
}

#[test]
fn deep_repair_nonconverging_fixture_stays_honest() {
    // Long-edge sliver: the short edge is > 3e-4 * bbox diagonal, so the
    // sliver-collapse pass refuses it and the fill cycles; deep must stop and
    // report the residual honestly, never claim watertight.
    let mesh = long_sliver_box();
    assert!(!strict_watertight(&diagnose_welded(&mesh)));
    let deep = deep_repair_with_options(
        &mesh,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 3,
            max_time_s: 60.0,
        },
        &mut |_phase, _round, _done, _total| {},
    );
    assert!(!deep.deep.watertight);
    assert!(deep.deep.rounds <= 3);
    assert_ne!(deep.outcome.report.result.status, "repaired");
    assert!(deep.outcome.report.result.issues_remaining > 0);
    assert!(!strict_watertight(&diagnose_welded(&deep.outcome.mesh)));
    assert!(deep.outcome.report.deep.is_some());
    assert!(
        deep.deep.stopped == "no_progress" || deep.deep.stopped == "round_budget",
        "unexpected stop reason: {:?}",
        deep.deep
    );
}

#[test]
fn deep_repair_respects_round_and_time_budgets_and_reports_progress() {
    let mesh = sliver_face_box();
    let mut phases = Vec::new();
    let out = deep_repair_with_options(
        &mesh,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 1,
            max_time_s: 600.0,
        },
        &mut |phase, round, done, total| {
            phases.push((phase.to_string(), round, done, total));
        },
    );
    assert_eq!(out.deep.rounds, 1);
    assert!(
        out.deep.stopped == "round_budget" || out.deep.stopped == "clean",
        "{:?}",
        out.deep
    );
    assert!(out.deep.elapsed_s >= 0.0 && out.deep.elapsed_s.is_finite());
    assert!(
        phases
            .iter()
            .any(|p| p.0 == "repair" && p.1 == 1 && p.3 == 1)
    );
    assert!(phases.iter().any(|p| p.0 == "clean"));
    assert!(phases.iter().any(|p| p.0 == "diagnose"));
}

#[test]
fn deep_report_json_shape_and_single_pass_omits_deep() {
    let mesh = sliver_face_box();
    let normal = repair_with_options(&mesh, &opts()).report;
    let normal_json = serde_json::to_value(&normal).unwrap();
    assert!(
        normal_json.get("deep").is_none(),
        "normal report must omit deep"
    );

    let deep = deep_repair(&mesh, &opts());
    let v = serde_json::to_value(&deep.outcome.report).unwrap();
    let d = v.get("deep").expect("deep object present");
    assert!(d.get("rounds").unwrap().is_u64());
    assert!(d.get("watertight").unwrap().is_boolean());
    assert!(d.get("elapsed_s").unwrap().is_number());
    assert!(d.get("stopped").unwrap().is_string());
    assert_eq!(d["stopped"].as_str(), Some(deep.deep.stopped.as_str()));
    assert_eq!(d["watertight"].as_bool(), Some(deep.deep.watertight));
}

#[test]
fn deep_repair_empty_and_tiny_budgets_do_not_panic() {
    let empty = Mesh::default();
    let out = deep_repair_with_options(
        &empty,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 0,
            max_time_s: f64::NAN,
        },
        &mut |_, _, _, _| {},
    );
    assert!(!out.deep.watertight);
    let mesh = sliver_face_box();
    let out = deep_repair_with_options(
        &mesh,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 5,
            max_time_s: 1e-9,
        },
        &mut |_, _, _, _| {},
    );
    assert!(
        out.deep.rounds <= 1,
        "tiny time budget should stop after at most one round"
    );
    assert_eq!(out.deep.stopped, "time_budget");
    assert!(out.deep.elapsed_s.is_finite());
}

/// Box plus one isolated single-triangle flake. Old behaviour kept the flake
/// and hole-filled its 3-edge loop with an opposite-winding duplicate face
/// (a zero-volume 2-triangle pillow that survived every deep round).
#[test]
fn repair_removes_dangling_single_triangle_flake() {
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let base = m.positions.len() as u32;
    m.positions.extend_from_slice(&[
        Vec3::new(40.0, 0.0, 0.0),
        Vec3::new(41.0, 0.0, 0.0),
        Vec3::new(40.0, 1.0, 0.0),
    ]);
    m.tris.push([base, base + 1, base + 2]);
    let out = repair_with_options(&m, &opts());
    assert_eq!(
        out.mesh.tris.len(),
        12,
        "isolated flake must be removed, not wrapped in a duplicate pillow"
    );
    let d = diagnose_welded(&out.mesh);
    assert!(strict_watertight(&d), "{d:?}");
    assert_eq!(d.duplicate_faces, 0);
    assert_eq!(d.shells, 1);
    assert!((d.volume - 1000.0).abs() < 1e-6);
}

/// Box plus an isolated opposite-winding duplicate face pair: the pair is
/// zero-volume dust and must disappear completely (old code kept one face and
/// fill recreated its twin).
#[test]
fn repair_removes_isolated_opposite_duplicate_pair() {
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let base = m.positions.len() as u32;
    let p = [
        Vec3::new(40.0, 0.0, 0.0),
        Vec3::new(41.0, 0.0, 0.0),
        Vec3::new(40.0, 1.0, 1.0),
    ];
    m.positions.extend_from_slice(&p);
    m.tris.push([base, base + 1, base + 2]);
    m.tris.push([base, base + 2, base + 1]);
    let out = repair_with_options(&m, &opts());
    assert_eq!(out.mesh.tris.len(), 12);
    let d = diagnose_welded(&out.mesh);
    assert!(strict_watertight(&d), "{d:?}");
    assert_eq!(d.duplicate_faces, 0);
    assert_eq!(d.shells, 1);
}

fn oriented_tetra(pts: [Vec3; 4]) -> Vec<[u32; 3]> {
    let mut tris = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let vol = |tris: &[[u32; 3]]| -> f64 {
        tris.iter()
            .map(|t| pts[t[0] as usize].dot(pts[t[1] as usize].cross(pts[t[2] as usize])) / 6.0)
            .sum()
    };
    if vol(&tris) < 0.0 {
        for t in &mut tris {
            t.swap(1, 2);
        }
    }
    tris
}

/// Two closed tetrahedra sharing edge (0,1): a winding-balanced degree-4
/// pinch edge. Old deep repair cycled remove-non-manifold-faces → fill and
/// stopped non-watertight; the pinch split now separates the two sheets.
#[test]
fn deep_repair_separates_two_sheet_pinch_edge() {
    let positions = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.25, 0.0),
        Vec3::new(0.0, 0.0, 0.25),
        Vec3::new(0.0, -0.25, 0.0),
        Vec3::new(0.0, 0.0, -0.25),
    ];
    let mut tris = oriented_tetra([positions[0], positions[1], positions[2], positions[3]]);
    for t in oriented_tetra([positions[0], positions[1], positions[4], positions[5]]) {
        tris.push(t.map(|i| match i {
            2 => 4,
            3 => 5,
            other => other,
        }));
    }
    let mesh = weld_exact(&Mesh { positions, tris }).0;
    let d0 = diagnose_welded(&mesh);
    assert!(d0.non_manifold_edges >= 1, "fixture must pinch: {d0:?}");
    let out = deep_repair(&mesh, &opts());
    let d = diagnose_welded(&out.outcome.mesh);
    assert!(
        out.deep.watertight && strict_watertight(&d),
        "pinch must resolve to a strict manifold: deep={:?} d={:?}",
        out.deep,
        d
    );
    assert_eq!(out.outcome.report.result.status, "repaired");
    assert_eq!(out.outcome.report.result.issues_remaining, 0);
    assert_eq!(d.non_manifold_edges, 0);
    assert_eq!(d.boundary_edges, 0);
    let expected = 2.0 * (0.25 * 0.25 / 6.0);
    assert!(
        (d.volume - expected).abs() < expected * 1e-3,
        "volume {} vs {expected}",
        d.volume
    );
}

/// The deep time budget is honored inside a round, not only between rounds:
/// an already-expired deadline stops before the first repair pass and returns
/// an honest unchanged-mesh report with rounds = 0.
#[test]
fn deep_time_budget_is_honoured_inside_round() {
    let mesh = sliver_face_box();
    let out = deep_repair_with_options(
        &mesh,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 5,
            max_time_s: 1e-9,
        },
        &mut |_, _, _, _| {},
    );
    assert_eq!(
        out.deep.rounds, 0,
        "round must not complete past the budget"
    );
    assert!(!out.deep.watertight);
    assert_eq!(out.deep.stopped, "time_budget");
    assert_eq!(out.outcome.report.result.status, "could_not_repair");
    assert_eq!(out.outcome.mesh.tris.len(), mesh.tris.len());
    assert!(
        out.outcome
            .report
            .warnings
            .iter()
            .any(|w| w.contains("time budget")),
        "{:?}",
        out.outcome.report.warnings
    );
}

/// Cancellation mid-deep-repair returns None (distinct from a failed repair)
/// and stops before the next round/pass.
#[test]
fn deep_repair_cancels_cleanly_mid_run() {
    let mesh = sliver_face_box();
    let cancel = AtomicBool::new(false);
    let out = deep_repair_with_control(
        &mesh,
        &opts(),
        &DeepRepairOptions {
            max_rounds: 5,
            max_time_s: 600.0,
        },
        &mut |phase, _round, _done, _total| {
            if phase == "clean" {
                cancel.store(true, Ordering::Relaxed);
            }
        },
        &cancel,
    );
    assert!(
        out.is_none(),
        "cancelled deep repair must not return a partial report"
    );
    // Pre-set token also cancels immediately.
    let cancel = AtomicBool::new(true);
    assert!(
        deep_repair_with_control(
            &mesh,
            &opts(),
            &DeepRepairOptions::default(),
            &mut |_, _, _, _| {},
            &cancel,
        )
        .is_none()
    );
}

/// Cancellation between repair passes returns None and never a partial report.
#[test]
fn repair_with_control_cancels_between_passes() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let cancel = AtomicBool::new(false);
    let out = repair_with_control(
        &mesh,
        &opts(),
        &mut |phase| {
            if phase == "fill" {
                cancel.store(true, Ordering::Relaxed);
            }
        },
        &cancel,
    );
    assert!(out.is_none(), "cancelled repair must not return a report");
    let cancel = AtomicBool::new(true);
    assert!(
        repair_with_control(&mesh, &opts(), &mut |_| {}, &cancel).is_none(),
        "pre-set token must cancel before any pass"
    );
}

#[test]
fn deep_runs_again_and_reports_no_progress_on_checked_residual_pairs() {
    let mesh = folded_grid_with_duplicate();
    let out = deep_repair(&mesh, &opts());
    let report = &out.outcome.report;
    let post = diagnose_welded(&out.outcome.mesh);
    assert!(
        out.deep.rounds >= 2,
        "deep must continue past a topology-clean round with residual pairs: {:?}",
        out.deep
    );
    assert_eq!(out.deep.stopped, "no_progress");
    assert!(out.deep.watertight, "strict topology flag should be true");
    assert!(strict_watertight(&post), "{post:?}");
    assert!(post.self_intersections_checked);
    assert!(post.self_intersections > 0, "{post:?}");
    assert_ne!(report.result.status, "repaired");
    assert_eq!(report.result.status, "partially_repaired");
    let note = report
        .notes
        .iter()
        .find(|n| n.code == "deep_repair_no_progress")
        .unwrap_or_else(|| panic!("missing honest no-progress note: {:?}", report.notes));
    assert_eq!(note.level, "info");
    assert!(
        note.message
            .starts_with("Note: deep repair stopped after 2 rounds — no further progress:")
            && note.message.contains("self-intersection"),
        "unexpected sentence: {}",
        note.message
    );
    assert!(
        !report
            .warnings
            .iter()
            .any(|w| w.contains("no further progress")),
        "no-progress sentence must not duplicate in warnings: {:?}",
        report.warnings
    );
    assert!(
        report_result_sentence(report, report.result.watertight).ends_with(&note.message),
        "Result sentence must append the shared note clause: {}",
        report_result_sentence(report, report.result.watertight)
    );
    assert_eq!(
        report.deep.as_ref().map(|d| d.stopped.as_str()),
        Some("no_progress")
    );
}

#[test]
fn deep_clean_mesh_stops_clean_in_one_round() {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let out = deep_repair(&mesh, &opts());
    assert_eq!(out.deep.rounds, 1);
    assert_eq!(out.deep.stopped, "clean");
    assert!(out.deep.watertight);
    assert_eq!(out.outcome.report.result.status, "clean");
    assert!(
        !out.outcome
            .report
            .notes
            .iter()
            .any(|n| n.code == "deep_repair_no_progress"),
        "{:?}",
        out.outcome.report.notes
    );
    assert!(
        !out.outcome
            .report
            .warnings
            .iter()
            .any(|w| w.contains("no further progress")),
        "{:?}",
        out.outcome.report.warnings
    );
}

#[test]
fn deep_unchecked_self_intersections_fall_back_to_strict_topology() {
    // Low bound simulates an unchecked >2M mesh without allocating it: the
    // done predicate must fall back to strict topology as before D-F14-3.
    let mesh = folded_grid_with_duplicate();
    let limited = RepairOptions {
        self_intersection_max_tris: 1,
        ..opts()
    };
    let out = deep_repair(&mesh, &limited);
    let report = &out.outcome.report;
    assert_eq!(out.deep.rounds, 1, "{:?}", out.deep);
    assert_eq!(out.deep.stopped, "clean");
    assert!(out.deep.watertight);
    assert!(!report.post.self_intersections_checked);
    assert!(
        report
            .notes
            .iter()
            .any(|n| n.code == "self_intersections_unchecked"),
        "missing unchecked disclosure: {:?}",
        report.notes
    );
    assert!(
        count_self_intersections(&weld_exact(&out.outcome.mesh).0, None, 100_000) > 0,
        "fixture really has pairs; they are just unchecked"
    );
}

#[test]
fn deep_stopped_note_sentence_contract() {
    let issue = |category: &str, count: usize, outcome: &str| ReportIssue {
        category: category.to_string(),
        severity: "blocking".to_string(),
        count,
        outcome: outcome.to_string(),
        found: String::new(),
        fixed: None,
        detail: Default::default(),
    };
    let two = vec![
        issue("self_intersections", 25, "unfixed"),
        issue("nonmanifold_vertices", 6, "partial"),
    ];
    assert_eq!(
        deep_stopped_note("no_progress", 2, &two).as_deref(),
        Some(
            "Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain."
        )
    );
    let one = vec![issue("self_intersections", 1, "unfixed")];
    assert_eq!(
        deep_stopped_note("no_progress", 1, &one).as_deref(),
        Some(
            "Note: deep repair stopped after 1 round — no further progress: 1 self-intersection (blocking) remains."
        )
    );
    assert_eq!(deep_stopped_note("clean", 2, &two), None);
    assert_eq!(deep_stopped_note("round_budget", 1, &two), None);
    assert_eq!(deep_stopped_note("time_budget", 1, &two), None);
    let nonblocking = vec![ReportIssue {
        severity: "warning".to_string(),
        ..issue("self_intersections", 3, "unfixed")
    }];
    assert_eq!(deep_stopped_note("no_progress", 2, &nonblocking), None);
}
