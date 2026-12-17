// SPDX-License-Identifier: MIT
//! Deep repair regression tests: iterative convergence, honest non-convergence,
//! report fields and bounded budgets. Uses synthetic sliver-box fixtures so the
//! suite stays fast and deterministic.

use fettle_geom::{Mesh, Vec3, diagnose_welded, shapes::box_mesh, strict_watertight};
use fettle_repair::{
    DeepRepairOptions, RepairOptions, deep_repair, deep_repair_with_options, repair_with_options,
};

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
    assert!(out.deep.rounds >= 1 && out.deep.rounds <= 1);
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
    assert!(out.deep.elapsed_s.is_finite());
}
