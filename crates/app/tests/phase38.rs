// SPDX-License-Identifier: MIT
//! Phase 3.8-fix (DR8-T3): repair report deep-offer rendering across states,
//! sync repair-error dialog from a stale repair banner, and deep repair
//! started from the error dialog.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp, RepairReportDlg};
use fettle_geom::Vec3;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p38-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn enabled_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "no node labelled {label}");
    let enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    enabled
        .into_iter()
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap_or_else(|| panic!("no enabled button labelled {label}"))
}

fn harness_with(paths: Vec<String>) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                ..Default::default()
            })
        })
}

fn report_dlg(
    before: &str,
    after: &str,
    result: &str,
    deep_offer: bool,
    error: bool,
) -> RepairReportDlg {
    RepairReportDlg {
        title: "Repair report — \"part\"".to_string(),
        before: before.to_string(),
        after: after.to_string(),
        items: vec!["Found 1 open hole (blocking) — the mesh is not closed.".to_string()],
        result: result.to_string(),
        target_name: Some("part".to_string()),
        deep_offer,
        error,
    }
}

#[test]
fn report_dialog_states_render_deep_offer_per_predicate() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new());
    h.run();
    let clean_before = "Before: 24 tris, not watertight, volume 8,000.0 mm³";
    let clean_after = "After: 24 tris, watertight, volume 8,000.0 mm³";
    let cases = [
        // (before, after, result, deep_offer, error, want_offer)
        (
            clean_before,
            clean_after,
            "Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.",
            false,
            false,
            false,
        ),
        (
            clean_before,
            clean_after,
            "Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.",
            false,
            false,
            false,
        ),
        (
            "Before: 500,037 tris, not watertight, volume 352,045.8 mm³",
            "After: 500,040 tris, not watertight, volume 352,046.9 mm³",
            "Result: Partially repaired — 4 found, 4 fixed; flipped normals remain. Mesh is NOT watertight.",
            true,
            false,
            true,
        ),
        (
            "Before: 20 tris, not watertight, volume 100.0 mm³",
            "After: 20 tris, not watertight, volume 100.0 mm³",
            "Result: Could not repair — 1 found, 0 fixed; flipped normals remain. Mesh is NOT watertight.",
            true,
            false,
            true,
        ),
        (
            "",
            "",
            "Result: Could not repair — Unknown object \"part\".",
            true,
            true,
            true,
        ),
    ];
    for (before, after, result, deep_offer, error, want_offer) in cases {
        h.state_mut().dialog = Some(Dialog::RepairReport(report_dlg(
            before, after, result, deep_offer, error,
        )));
        h.run();
        let buttons: Vec<_> = h.query_all_by_label("Try deep repair (slower)").collect();
        if want_offer {
            assert!(!buttons.is_empty(), "deep offer must render for {result:?}");
            assert!(
                buttons.iter().any(|n| !n.accesskit_node().is_disabled()
                    && n.accesskit_node().role() == egui::Role::Button),
                "deep offer must be enabled for {result:?}"
            );
        } else {
            assert!(
                buttons.is_empty(),
                "clean/repaired report must not offer deep repair: {result:?}"
            );
        }
        assert!(
            h.query_by_label_contains(result).is_some(),
            "result line missing for {result:?}"
        );
        if error {
            assert!(
                h.query_by_label_contains("Before:").is_none(),
                "error dialog must omit Before line"
            );
            assert!(
                h.query_by_label_contains("After:").is_none(),
                "error dialog must omit After line"
            );
            assert!(
                h.query_by_label_contains("Unknown object \"part\".")
                    .is_some(),
                "error sentence item missing"
            );
        }
        h.state_mut().dialog = None;
        h.run();
    }
}

#[test]
fn stale_repair_banner_error_opens_dialog_with_offer_and_close_keeps_red_status() {
    let dir = tmpdir("stale");
    let stl = dir.join("part.stl");
    let mut mesh = fettle_geom::shapes::box_mesh(Vec3::new(-5.0, -5.0, 0.0), Vec3::splat(10.0));
    mesh.tris.pop();
    mesh.tris.pop();
    std::fs::write(&stl, fettle_io::stl::write_binary(&mesh)).unwrap();
    let mut h = harness_with(vec![stl.to_string_lossy().into_owned()]);
    h.run();
    h.get_by_label("Import").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::ImportStl(_))));
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(
        h.query_by_label("Repair now").is_some(),
        "non-watertight import must offer repair"
    );
    let id = h.state().scene().objects[0].id;
    h.state_mut().engine.scene.selection = vec![id];
    h.key_press(egui::Key::Delete);
    h.run();
    assert!(h.state().scene().objects.is_empty());
    assert!(
        h.query_by_label("Repair now").is_some(),
        "stale repair banner should remain after delete"
    );
    enabled_node(&h, "Repair now").click();
    h.run();
    let dlg = match &h.state().dialog {
        Some(Dialog::RepairReport(d)) => d.clone(),
        other => panic!("expected repair error dialog, got {other:?}"),
    };
    assert_eq!(dlg.title, "Repair report — \"part\"");
    assert!(dlg.before.is_empty() && dlg.after.is_empty());
    assert_eq!(dlg.items, vec!["Unknown object \"part\".".to_string()]);
    assert_eq!(
        dlg.result,
        "Result: Could not repair — Unknown object \"part\"."
    );
    assert_eq!(dlg.target_name.as_deref(), Some("part"));
    assert!(dlg.deep_offer);
    assert!(dlg.error);
    assert!(h.state().status_error);
    assert_eq!(h.state().status_message(), "Unknown object \"part\".");
    assert!(
        h.query_by_label_contains("Before:").is_none(),
        "error dialog must omit Before line"
    );
    assert!(
        h.query_by_label_contains("After:").is_none(),
        "error dialog must omit After line"
    );
    let offered: Vec<_> = h.query_all_by_label("Try deep repair (slower)").collect();
    assert!(
        offered
            .iter()
            .any(|n| n.accesskit_node().role() == egui::Role::Button
                && !n.accesskit_node().is_disabled()),
        "deep offer must be rendered and enabled on the error dialog"
    );
    enabled_node(&h, "Close").click();
    h.run();
    assert!(h.state().dialog.is_none());
    assert!(
        h.state().status_error,
        "closing the error report must keep red error styling"
    );
    assert_eq!(h.state().status_message(), "Unknown object \"part\".");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deep_repair_click_from_error_dialog_runs_and_replaces_report() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new());
    h.run();
    // Add a primitive so the error dialog target resolves for deep repair.
    h.get_by_label("Add").click();
    h.run();
    enabled_node(&h, "Box").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    let name = h.state().scene().objects[0].name.clone();
    h.state_mut().dialog = Some(Dialog::RepairReport(RepairReportDlg {
        title: format!("Repair report — \"{name}\""),
        before: String::new(),
        after: String::new(),
        items: vec![format!("Unknown object \"{name}\".")],
        result: format!("Result: Could not repair — Unknown object \"{name}\"."),
        target_name: Some(name.clone()),
        deep_offer: true,
        error: true,
    }));
    h.run();
    enabled_node(&h, "Try deep repair (slower)").click();
    h.step();
    let deadline = Instant::now() + Duration::from_secs(10);
    while h.state().is_busy() && Instant::now() < deadline {
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    for _ in 0..5 {
        h.step();
    }
    assert!(!h.state().is_busy(), "deep repair worker must finish");
    match &h.state().dialog {
        Some(Dialog::RepairReport(d)) => {
            assert_eq!(d.title, format!("Repair report — \"{name}\""));
            assert!(
                !d.error,
                "deep repair replaces the error dialog with a real report"
            );
            assert!(
                !d.result
                    .starts_with("Result: Could not repair — Unknown object"),
                "unexpected result: {}",
                d.result
            );
        }
        other => panic!("expected replacement repair report, got {other:?}"),
    }
}
