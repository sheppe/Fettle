// SPDX-License-Identifier: MIT
//! UI-T6 menus, shortcut hints, Help entries and Keyboard shortcuts dialog.

mod common;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, FettleApp};

fn harness() -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new())
}

fn painted_texts(h: &Harness<'static, FettleApp>) -> Vec<String> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<String>) {
        match s {
            egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn menu_item_rect(h: &Harness<'static, FettleApp>, label: &str) -> egui::Rect {
    h.query_all_by_label(label)
        .next()
        .unwrap_or_else(|| panic!("missing menu item {label}"))
        .rect()
}

#[test]
fn file_menu_order_shortcuts_pitch_and_disabled_rules() {
    let mut h = harness();
    h.run();
    h.get_by_label("File").click();
    h.run();
    let file_items = [
        "New",
        "Open…",
        "Save",
        "Save As…",
        "Import…",
        "Export…",
        "Quit",
    ];
    for l in file_items {
        assert!(h.query_by_label(l).is_some(), "File menu missing {l}");
    }
    // Row pitch is 24 px.
    for l in file_items {
        let r = menu_item_rect(&h, l);
        assert!(
            (r.height() - 24.0).abs() <= 1.0,
            "menu row {l} height {} != 24",
            r.height()
        );
    }
    let texts = painted_texts(&h);
    for hint in [
        "Ctrl+N",
        "Ctrl+O",
        "Ctrl+S",
        "Ctrl+Shift+S",
        "Ctrl+I",
        "Ctrl+E",
        "Ctrl+Q",
    ] {
        assert!(
            texts.iter().any(|t| t == hint),
            "File menu missing painted shortcut hint {hint}"
        );
    }
    // Export disabled when nothing visible; enabled after adding a box.
    let exp = h
        .query_all_by_label("Export…")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .expect("Export… row");
    assert!(exp.accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    h.run();
    common::add_primitive(&mut h, "Box");
    h.get_by_label("File").click();
    h.run();
    let exp = h
        .query_all_by_label("Export…")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .expect("Export… row");
    assert!(!exp.accesskit_node().is_disabled());
}

#[test]
fn edit_combine_modify_disabled_hints_and_settle_gating() {
    let mut h = harness();
    h.run();
    h.get_by_label("Edit").click();
    h.run();
    for l in ["Undo", "Redo", "Duplicate", "Delete", "Preferences…"] {
        assert!(h.query_all_by_label(l).next().is_some(), "Edit missing {l}");
    }
    for l in ["Undo", "Redo", "Duplicate", "Delete"] {
        let nodes: Vec<_> = h.query_all_by_label(l).collect();
        let n = nodes.last().unwrap_or_else(|| panic!("button {l}"));
        assert!(n.accesskit_node().is_disabled(), "{l} should be disabled");
    }
    let texts = painted_texts(&h);
    for hint in ["Ctrl+Z", "Ctrl+Y", "Ctrl+D", "Del"] {
        assert!(
            texts.iter().any(|t| t == hint),
            "Edit missing shortcut hint {hint}"
        );
    }
    h.key_press(egui::Key::Escape);
    h.run();
    // Combine gated at <2 selected.
    h.get_by_label("Combine").click();
    h.run();
    let merge = h
        .query_all_by_label("Merge")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap();
    assert!(merge.accesskit_node().is_disabled());
    h.key_press(egui::Key::Escape);
    h.run();
    // Settle parent gated by the one-selection rule.
    h.get_by_label("Modify").click();
    h.run();
    let settle = h
        .query_all_by_label("Settle")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap();
    assert!(
        settle.accesskit_node().is_disabled(),
        "Settle parent must be disabled with no selection"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    common::add_primitive(&mut h, "Box");
    h.get_by_label("Modify").click();
    h.run();
    let settle = h
        .query_all_by_label("Settle")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap();
    assert!(
        !settle.accesskit_node().is_disabled(),
        "Settle parent enabled with one selection"
    );
}

#[test]
fn help_menu_and_keyboard_shortcuts_dialog_rows() {
    let mut h = harness();
    h.run();
    h.get_by_label("Help").click();
    h.run();
    for l in [
        "User guide",
        "Keyboard shortcuts",
        "Troubleshooting",
        "Report an issue",
        "About Fettle",
    ] {
        assert!(h.query_by_label(l).is_some(), "Help missing {l}");
    }
    assert!(
        h.query_by_label("About").is_none(),
        "old About item must be renamed"
    );
    h.get_by_label("Keyboard shortcuts").click();
    h.run();
    assert_eq!(h.state().dialog, Some(Dialog::KeyboardShortcuts));
    assert!(h.query_by_label("Keyboard shortcuts").is_some());
    for (shortcut, action) in [
        ("Ctrl+Z", "Undo"),
        ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
        ("Ctrl+N", "New scene"),
        ("Ctrl+O", "Open .fettle project"),
        ("Ctrl+S", "Save"),
        ("Ctrl+Shift+S", "Save As…"),
        ("Ctrl+I", "Import"),
        ("Ctrl+E", "Export"),
        ("Ctrl+D", "Duplicate selection"),
        ("Delete / Backspace", "Delete selection"),
        ("Ctrl+A", "Select all (primary = first)"),
        ("M", "Move mode"),
        ("R", "Rotate mode"),
        ("S", "Scale mode"),
        ("F / F6 / double-click MMB", "Fit all visible objects"),
        ("Esc", "Close dialog, or clear selection"),
        ("Enter", "Trigger the primary dialog button"),
    ] {
        assert!(
            h.query_all_by_label(shortcut).next().is_some(),
            "missing shortcut {shortcut}"
        );
        assert!(
            h.query_all_by_label(action)
                .any(|n| n.accesskit_node().role() == egui::Role::Label),
            "missing action label {action}"
        );
    }
    for (shortcut, action) in [
        ("Delete / Backspace", "Delete selection"),
        ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
        ("F / F6 / double-click MMB", "Fit all visible objects"),
    ] {
        let sr = h
            .query_all_by_label(shortcut)
            .next()
            .unwrap_or_else(|| panic!("missing shortcut {shortcut}"))
            .rect();
        let ar = h
            .query_all_by_label(action)
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .unwrap_or_else(|| panic!("missing action {action}"))
            .rect();
        assert!(
            ar.left() >= sr.right() + 12.0,
            "shortcut/action columns crowded: {shortcut} right={} action left={}",
            sr.right(),
            ar.left()
        );
    }
    let close = h.get_by_label("Close");
    let r = close.rect();
    assert!(
        r.right() > 1280.0 * 0.5,
        "Close must be at the right side of the modal: {r:?}"
    );
    close.click();
    h.run();
    assert_eq!(h.state().dialog, None);
    // Esc also closes.
    h.get_by_label("Help").click();
    h.run();
    h.get_by_label("Keyboard shortcuts").click();
    h.run();
    assert_eq!(h.state().dialog, Some(Dialog::KeyboardShortcuts));
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().dialog, None);
}

#[test]
fn about_fettle_menu_item_opens_about_dialog() {
    let mut h = harness();
    h.run();
    h.get_by_label("Help").click();
    h.run();
    h.get_by_label("About Fettle").click();
    h.run();
    assert_eq!(h.state().dialog, Some(Dialog::About));
}
