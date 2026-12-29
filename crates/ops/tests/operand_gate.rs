// SPDX-License-Identifier: MIT
//! F13-4 / D-F13-10 combine operand-repair gate decision tests.

use fettle_geom::Vec3;
use fettle_geom::shapes::box_mesh;
use fettle_ops::booleans::{OperandGateDecision, operand_repair_gate};
use fettle_repair::{RepairOptions, RepairReport, ReportIssue, repair_with_options};
use std::collections::BTreeMap;

fn clean_report() -> RepairReport {
    let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let opts = RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    };
    repair_with_options(&mesh, &opts).report
}

fn set_inherited(report: &mut RepairReport, pre: usize, post: usize) {
    report.pre.self_intersections_checked = true;
    report.pre.self_intersections = pre;
    report.post.self_intersections_checked = true;
    report.post.self_intersections = post;
    report.result.watertight = true;
    report.result.issues_remaining = 1;
    let mut detail = BTreeMap::new();
    detail.insert("intersecting_pairs".to_string(), serde_json::json!(post));
    if pre != post {
        detail.insert("found_pairs".to_string(), serde_json::json!(pre));
    }
    report.issues.push(ReportIssue {
        category: "self_intersections".to_string(),
        severity: "blocking".to_string(),
        count: post,
        outcome: "unfixed".to_string(),
        found: format!("Found {pre} self-intersections (blocking)."),
        fixed: Some("Could not fix.".to_string()),
        detail,
    });
}

#[test]
fn clean_operand_proceeds() {
    let r = clean_report();
    assert_eq!(operand_repair_gate(&r), OperandGateDecision::Proceed);
}

#[test]
fn inherited_residual_self_intersections_proceed_with_count() {
    let mut r = clean_report();
    set_inherited(&mut r, 1401, 1401);
    assert_eq!(
        operand_repair_gate(&r),
        OperandGateDecision::ProceedWithInheritedSelfIntersections { pairs: 1401 }
    );
    let mut r2 = clean_report();
    set_inherited(&mut r2, 785, 1037);
    assert_eq!(
        operand_repair_gate(&r2),
        OperandGateDecision::ProceedWithInheritedSelfIntersections { pairs: 1037 }
    );
}

#[test]
fn other_blocking_issue_still_blocks_even_with_inherited_self_intersections() {
    let mut r = clean_report();
    set_inherited(&mut r, 1401, 1401);
    r.result.issues_remaining = 2;
    r.issues.push(ReportIssue {
        category: "open_holes".to_string(),
        severity: "blocking".to_string(),
        count: 2,
        outcome: "partial".to_string(),
        found: "Found 2 open holes.".to_string(),
        fixed: Some("Could not fix.".to_string()),
        detail: BTreeMap::new(),
    });
    assert!(matches!(
        operand_repair_gate(&r),
        OperandGateDecision::Block { remaining: 2, .. }
    ));
}

#[test]
fn non_watertight_operand_blocks_even_with_inherited_self_intersections() {
    let mut r = clean_report();
    set_inherited(&mut r, 1401, 1401);
    r.result.watertight = false;
    assert!(matches!(
        operand_repair_gate(&r),
        OperandGateDecision::Block { remaining: 1, .. }
    ));
}

#[test]
fn genuinely_new_self_intersections_block() {
    // Pre zero, post > 0: never treated as inherited, even if report has no
    // blocking issue block at all.
    let mut r = clean_report();
    r.pre.self_intersections_checked = true;
    r.pre.self_intersections = 0;
    r.post.self_intersections_checked = true;
    r.post.self_intersections = 5;
    r.result.watertight = true;
    r.result.issues_remaining = 0;
    assert_eq!(
        operand_repair_gate(&r),
        OperandGateDecision::Block {
            remaining: 1,
            category: Some("self_intersections".to_string())
        }
    );
    // Also with an explicit blocking issue carrying the new count.
    let mut r2 = clean_report();
    set_inherited(&mut r2, 0, 5);
    r2.issues[0].detail.remove("found_pairs");
    assert!(matches!(
        operand_repair_gate(&r2),
        OperandGateDecision::Block { .. }
    ));
}

#[test]
fn unchecked_post_diagnostics_block_instead_of_assuming_inherited() {
    let mut r = clean_report();
    set_inherited(&mut r, 1401, 1401);
    r.post.self_intersections_checked = false;
    r.post.self_intersections = 0;
    assert!(matches!(
        operand_repair_gate(&r),
        OperandGateDecision::Block { remaining: 1, .. }
    ));
    let mut r2 = clean_report();
    r2.post.self_intersections_checked = false;
    r2.post.self_intersections = 0;
    r2.result.issues_remaining = 1;
    r2.issues.push(ReportIssue {
        category: "self_intersections".to_string(),
        severity: "blocking".to_string(),
        count: 1401,
        outcome: "unfixed".to_string(),
        found: String::new(),
        fixed: None,
        detail: BTreeMap::new(),
    });
    assert!(matches!(
        operand_repair_gate(&r2),
        OperandGateDecision::Block { .. }
    ));
}
