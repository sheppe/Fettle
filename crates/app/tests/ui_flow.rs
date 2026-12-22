// SPDX-License-Identifier: MIT
//! Phase 3 real-widget UI tests (egui_kittest drives FettleApp via eframe).

mod common;
use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use fettle_geom::Vec3;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p3-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_broken_box(path: &std::path::Path, origin: Vec3, size: Vec3, drop_tris: usize) {
    let mut m = fettle_geom::shapes::box_mesh(origin, size);
    for _ in 0..drop_tris {
        m.tris.pop();
    }
    std::fs::write(path, fettle_io::stl::write_binary(&m)).unwrap();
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

fn enabled_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "no node labelled {label}");
    let mut enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    // Prefer actual buttons over headings/labels with the same text (e.g. Cut).
    if let Some(pos) = enabled
        .iter()
        .position(|n| n.accesskit_node().role() == egui::Role::Button)
    {
        return enabled.swap_remove(pos);
    }
    enabled
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("all nodes labelled {label} are disabled"))
}

fn open_menu(h: &mut Harness<'static, FettleApp>, menu: &str, item: &str) {
    h.get_by_label(menu).click();
    h.run();
    enabled_node(h, item).click();
    h.run();
}

#[test]
fn combine_enablement_and_subtract_primary() {
    let mut h = harness_with(Vec::new());
    common::add_primitive(&mut h, "Box");
    common::add_primitive(&mut h, "Cylinder");
    // select only second object (primary = Cylinder 1)
    enabled_node(&h, "Cylinder 1").click();
    h.run();
    h.get_by_label("Combine").click();
    h.run();
    // all disabled with 1 selection
    let merge: Vec<_> = h.get_all_by_label("Merge").collect();
    assert!(!merge.is_empty());
    assert!(
        merge.iter().all(|n| n.accesskit_node().is_disabled()),
        "Merge should be disabled with 1 selected"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    // menu closed by Esc; reopen with nothing selected
    h.get_by_label("Combine").click();
    h.run();
    let merge: Vec<_> = h.get_all_by_label("Merge").collect();
    assert!(!merge.is_empty() && merge.iter().all(|n| n.accesskit_node().is_disabled()));
    h.get_by_label("Combine").click();
    h.run();
    enabled_node(&h, "Box 1").click();
    h.run();
    h.get_by_label("Cylinder 1")
        .click_modifiers(Modifiers::COMMAND);
    h.run();
    assert_eq!(h.state().scene().selection.len(), 2);
    assert!(
        h.state()
            .status_message()
            .contains("Subtract: \"Box 1\" − \"Cylinder 1\"")
    );
    open_menu(&mut h, "Combine", "Subtract");
    assert_eq!(
        h.state().scene().objects.len(),
        1,
        "{}",
        h.state().status_message()
    );
    assert!(
        h.state()
            .status_message()
            .starts_with("Boolean: Subtract (2 operands) — \"Box 1\" − \"Cylinder 1\" → \"Box 1\"")
    );
}

#[test]
fn import_repair_offer_report_and_skip() {
    let dir = tmpdir("repair");
    let broken = dir.join("broken.stl");
    write_broken_box(&broken, Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0), 2);
    let mut h = harness_with(vec![broken.to_string_lossy().into_owned()]);
    h.get_by_label("Import").click();
    h.run();
    // STL units dialog
    assert!(matches!(h.state().dialog, Some(Dialog::ImportStl(_))));
    assert!(h.query_by_label("Import STL — units").is_some());
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(
        h.state().scene().objects.len(),
        1,
        "status={}",
        h.state().status_message()
    );
    // repair offer banner
    h.get_by_label("Repair now").click();
    h.run();
    let dlg_title = match &h.state().dialog {
        Some(Dialog::RepairReport(d)) => d.title.clone(),
        other => panic!(
            "expected repair report, got {other:?}; status={}",
            h.state().status_message()
        ),
    };
    assert!(
        dlg_title.contains("Repair report — \"broken\""),
        "{dlg_title}"
    );
    assert!(
        h.query_by_label_contains("Result: Repaired — 1 found, 1 fixed, 0 remaining.")
            .is_some(),
        "missing Result label"
    );
    assert!(h.query_by_label_contains("Found 1 open hole").is_some());
    enabled_node(&h, "Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert!(
        h.state()
            .status_message()
            .starts_with("Result: Repaired — ")
    );
    assert!(
        h.query_by_label("Repair: \"broken\" — watertight")
            .is_some()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn import_skip_then_export_warning_anyway() {
    let dir = tmpdir("exportwarn");
    let broken = dir.join("bow.stl");
    write_broken_box(&broken, Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0), 2);
    let out = dir.join("model.stl");
    let mut h = harness_with(vec![broken.to_string_lossy().into_owned()]);
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    h.get_by_label("Skip").click();
    h.run();
    assert!(h.state().repair_offer.is_none());
    assert!(
        h.state()
            .status_message()
            .ends_with("Not watertight (run repair).")
    );
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
    assert!(h.query_by_label("Repair first").is_some());
    assert!(h.query_by_label("Export anyway").is_some());
    // type an absolute file name into File name field
    {
        let field = h.get_by_label("File name");
        field.focus();
        h.run();
        let field = h.get_by_label("File name");
        field.type_text(out.to_str().unwrap());
        h.run();
    }
    // clear default text? type_text appends; use accesskit SetValue instead
    {
        let field = h.get_by_label("File name");
        field.set_text_value_accesskit(out.to_str().unwrap());
        h.run();
    }
    if let Some(Dialog::Export(d)) = h.state().dialog.clone()
        && d.file_name != out.to_str().unwrap()
        && let Some(Dialog::Export(dm)) = h.state_mut().dialog.as_mut()
    {
        dm.file_name = out.to_str().unwrap().to_string();
        h.run();
    }
    enabled_node(&h, "Export anyway").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(out.is_file(), "exported file missing");
    assert!(
        h.state()
            .status_message()
            .contains("warning: not watertight."),
        "{}",
        h.state().status_message()
    );
    // Cancel writes nothing
    open_menu(&mut h, "File", "Export…");
    let before = std::fs::metadata(&out).unwrap().len();
    enabled_node(&h, "Cancel").click();
    h.run();
    assert_eq!(std::fs::metadata(&out).unwrap().len(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn undo_redo_shortcuts_and_stress() {
    let mut h = harness_with(Vec::new());
    common::add_primitive(&mut h, "Box");
    common::add_primitive(&mut h, "Cylinder");
    let two_objs = h.state().digest();
    enabled_node(&h, "Box 1").click();
    h.run();
    h.get_by_label("Cylinder 1")
        .click_modifiers(Modifiers::COMMAND);
    h.run();
    let before_bool = h.state().digest();
    open_menu(&mut h, "Combine", "Subtract");
    assert_eq!(h.state().scene().objects.len(), 1);
    let after_bool = h.state().digest();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(h.state().digest(), before_bool);
    let _ = two_objs;
    assert!(
        h.state()
            .status_message()
            .starts_with("Undo: Boolean — Subtract.")
    );
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
    h.run();
    assert_eq!(h.state().digest(), after_bool);
    assert!(
        h.state()
            .status_message()
            .starts_with("Redo: Boolean — Subtract.")
    );
    // rapid undo/redo x50 via shortcuts does not panic
    for _ in 0..50 {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.step();
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
        h.step();
    }
    h.run();
    assert_eq!(h.state().digest(), after_bool);
}

#[test]
fn about_dialog_and_esc_cancel() {
    let mut h = harness_with(Vec::new());
    open_menu(&mut h, "Help", "About Fettle");
    let about = format!("Version {} (commit ", env!("CARGO_PKG_VERSION"));
    assert!(
        h.query_by_label_contains(&about).is_some(),
        "missing About version line starting {about}"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
}
