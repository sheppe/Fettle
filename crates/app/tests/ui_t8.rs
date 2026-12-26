// SPDX-License-Identifier: MIT
//! UI-T8 dialog shell, Preferences, About, dialog widths/footers/focus/errors.

mod common;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{
    AppOptions, CutDlg, Dialog, EmbossDlg, ExportDlg, FettleApp, HollowDlg, ImportStlDlg,
    LithophaneDlg, NavPreset, PendingFileAction, RepairReportDlg, SaveChangesDlg, SimplifyDlg,
};

fn harness_with(options: AppOptions) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| FettleApp::with_options(options))
}

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::new())
}

fn harness() -> Harness<'static, FettleApp> {
    harness_with(AppOptions::default())
}

fn painted_rects(h: &Harness<'static, FettleApp>) -> Vec<egui::Rect> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::Rect>) {
        match s {
            egui::epaint::Shape::Rect(r) => out.push(r.rect),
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

fn card_rect(h: &Harness<'static, FettleApp>, expected_w: f32) -> egui::Rect {
    let candidates: Vec<egui::Rect> = painted_rects(h)
        .into_iter()
        .filter(|r| {
            (r.width() - expected_w).abs() <= 4.0 && r.height() > 80.0 && r.center().x > 100.0
        })
        .collect();
    assert!(
        !candidates.is_empty(),
        "no dialog card near width {expected_w}; rects={:?}",
        painted_rects(h)
            .into_iter()
            .filter(|r| r.width() > 300.0 && r.height() > 100.0)
            .collect::<Vec<_>>()
    );
    *candidates
        .iter()
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .unwrap()
}

fn button<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    h.query_all_by_label(label)
        .find(|n| {
            n.accesskit_node().role() == egui::Role::Button && !n.accesskit_node().is_disabled()
        })
        .unwrap_or_else(|| panic!("enabled button {label} not found"))
}

fn dialog_sample(dlg: &Dialog) -> String {
    format!("{dlg:?}")
}

fn all_dialogs() -> Vec<(Dialog, f32)> {
    vec![
        (
            Dialog::ImportStl(ImportStlDlg {
                paths: Vec::new(),
                units: "mm".into(),
                repair_after: false,
            }),
            480.0,
        ),
        (
            Dialog::RepairReport(RepairReportDlg {
                title: "Repair report — \"box\"".into(),
                before: "Before".into(),
                after: "After".into(),
                items: Vec::new(),
                result: "Result: ok".into(),
                target_name: None,
                deep_offer: false,
                error: false,
            }),
            560.0,
        ),
        (
            Dialog::Export(ExportDlg {
                file_name: "model.stl".into(),
                format: "STL".into(),
                units: "mm".into(),
                scope_all: true,
                error: String::new(),
                browse_dir: String::new(),
            }),
            520.0,
        ),
        (
            Dialog::Cut(CutDlg {
                plane: "Z".into(),
                position: "10".into(),
                nx: "0".into(),
                ny: "0".into(),
                nz: "1".into(),
                px: "0".into(),
                py: "0".into(),
                pz: "10".into(),
                keep: "Top".into(),
                error: String::new(),
            }),
            520.0,
        ),
        (
            Dialog::Hollow(HollowDlg {
                thickness: "1".into(),
                error: String::new(),
            }),
            480.0,
        ),
        (
            Dialog::Simplify(SimplifyDlg {
                target_mode: false,
                ratio: 50.0,
                ratio_text: "50".into(),
                target_text: "100".into(),
                error: String::new(),
                current_tris: 100,
            }),
            520.0,
        ),
        (
            Dialog::Emboss(EmbossDlg {
                text: "F".into(),
                font: String::new(),
                size: "5".into(),
                depth: "1".into(),
                raised: true,
                face: "Top".into(),
                error: String::new(),
            }),
            560.0,
        ),
        (
            Dialog::Lithophane(LithophaneDlg {
                image: String::new(),
                width: "50".into(),
                height: "50".into(),
                min_t: "0.8".into(),
                max_t: "3.0".into(),
                resolution: "0.5".into(),
                invert: false,
                error: String::new(),
            }),
            560.0,
        ),
        (Dialog::About, 480.0),
        (Dialog::Preferences, 520.0),
        (Dialog::KeyboardShortcuts, 520.0),
        (
            Dialog::SaveChanges(SaveChangesDlg {
                action: PendingFileAction::New,
                error: String::new(),
            }),
            480.0,
        ),
    ]
}

#[test]
fn every_dialog_card_matches_spec_width_and_fits_window() {
    let mut h = harness();
    h.run();
    for (dlg, width) in all_dialogs() {
        let desc = dialog_sample(&dlg);
        h.state_mut().dialog = Some(dlg);
        h.run();
        let card = card_rect(&h, width);
        assert!(
            (card.width() - width).abs() <= 2.0,
            "{desc}: card width {} != {width}",
            card.width()
        );
        assert!(
            card.top() >= 0.0
                && card.bottom() <= 800.0
                && card.left() >= 0.0
                && card.right() <= 1280.0,
            "{desc}: card outside window {card:?}"
        );
        h.state_mut().dialog = None;
        h.run();
    }
}

#[test]
fn dialog_footer_order_and_autofocus() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    // Export: Cancel left, primary Export right; File name autofocused.
    h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "model.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: String::new(),
    }));
    h.run();
    let fname = h
        .query_all_by_label("File name")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .expect("File name field");
    assert!(
        fname.accesskit_node().is_focused(),
        "Export first editable field must be focused"
    );
    let cancel = button(&h, "Cancel").rect();
    let export = button(&h, "Export").rect();
    assert!(
        cancel.left() < export.left() && (cancel.center().y - export.center().y).abs() <= 2.0,
        "Export footer order Cancel left / Export right: cancel={cancel:?} export={export:?}"
    );
    assert!(export.right() > 1280.0 * 0.5);
    h.state_mut().dialog = None;
    h.run();

    // Save changes?: Cancel / Discard / Save left-to-right.
    h.state_mut().dialog = Some(Dialog::SaveChanges(SaveChangesDlg {
        action: PendingFileAction::New,
        error: String::new(),
    }));
    h.run();
    let c = button(&h, "Cancel").rect();
    let d = button(&h, "Discard").rect();
    let s = button(&h, "Save").rect();
    assert!(
        c.left() < d.left() && d.left() < s.left(),
        "Save changes order must be Cancel / Discard / Save: {c:?} {d:?} {s:?}"
    );
    assert!(
        (c.center().y - d.center().y).abs() <= 2.0 && (d.center().y - s.center().y).abs() <= 2.0
    );
    assert!(s.right() > d.right() && d.right() > c.right());
    h.state_mut().dialog = None;
    h.run();

    // About: single primary Close right of centre; Preferences: Reset left of Close.
    h.state_mut().dialog = Some(Dialog::About);
    h.run();
    let close = button(&h, "Close").rect();
    assert!(close.right() > 1280.0 * 0.5);
    let card = card_rect(&h, 480.0);
    assert!(card.contains_rect(close));
    h.state_mut().dialog = Some(Dialog::Preferences);
    h.run();
    let reset = button(&h, "Reset to defaults").rect();
    let close = button(&h, "Close").rect();
    assert!(reset.left() < close.left() && (reset.center().y - close.center().y).abs() <= 2.0);
    // Preferences autofocuses the preset dropdown.
    let combo = h
        .query_all_by_label("Fusion 360")
        .find(|n| n.accesskit_node().role() == egui::Role::ComboBox)
        .expect("preset combo");
    assert!(combo.accesskit_node().is_focused());
}

#[test]
fn preferences_sections_reset_to_defaults_live_and_persists() {
    let dir = std::env::temp_dir().join(format!("fettle-ui-t8-prefs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let settings = dir.join("settings.json");
    let mut h = harness_with(AppOptions {
        settings_path: Some(settings.clone()),
        ..Default::default()
    });
    h.run();
    h.state_mut().dialog = Some(Dialog::Preferences);
    h.run();
    for l in [
        "Navigation",
        "Camera",
        "Navigation preset",
        "Invert vertical camera motion (pan & orbit)",
        "Reset to defaults",
        "Applies immediately.",
    ] {
        assert!(
            h.query_by_label(l).is_some(),
            "missing Preferences label {l}"
        );
    }
    assert!(h.query_by_label_contains("Orbit: right-drag").is_some());
    h.get_by_label("Fusion 360").click();
    h.run();
    button(&h, "Blender").click();
    h.run();
    assert_eq!(h.state().navigation_preset(), NavPreset::Blender);
    h.get_by_label("Invert vertical camera motion (pan & orbit)")
        .click();
    h.run();
    assert!(!h.state().invert_pan());
    button(&h, "Reset to defaults").click();
    h.run();
    assert!(
        matches!(h.state().dialog, Some(Dialog::Preferences)),
        "Reset must keep Preferences open"
    );
    assert_eq!(h.state().navigation_preset(), NavPreset::Fusion360);
    assert!(h.state().invert_pan());
    assert_eq!(h.state().status_message(), "Preferences reset to defaults.");
    assert!(
        h.query_by_label_contains("Orbit: right-drag").is_some(),
        "hint paragraph must update live after reset"
    );
    let saved = std::fs::read_to_string(&settings).expect("settings written");
    assert!(
        saved.contains("\"navigation_preset\": \"fusion\"") || saved.contains("fusion"),
        "saved={saved}"
    );
    assert!(saved.contains("\"invert_pan\": true"), "saved={saved}");
    button(&h, "Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn about_dialog_content_and_close() {
    let mut h = harness();
    h.run();
    h.state_mut().dialog = Some(Dialog::About);
    h.run();
    let prefix = format!("Version {} (commit ", env!("CARGO_PKG_VERSION"));
    assert!(
        h.query_all_by_label_contains(&prefix).next().is_some(),
        "missing About version line starting {prefix}"
    );
    for l in [
        "Fettle",
        "Repair. Reshape. Print.",
        "Open-source software for fixing, combining, and editing 3D-printable models.",
        "MIT License",
        "Copyright © 2026 Fettle contributors",
        "Close",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing About label {l}");
    }
    let link = h
        .query_all_by_label("MIT License")
        .find(|n| n.accesskit_node().role() == egui::Role::Link)
        .expect("MIT License link role");
    assert!(link.rect().width() > 0.0);
    let close = button(&h, "Close").rect();
    let card = card_rect(&h, 480.0);
    assert!(card.contains_rect(close));
    button(&h, "Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
}

#[test]
fn keyboard_shortcuts_shared_shell_close_and_esc_at_800_and_600() {
    for (w, hgt) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut h = harness_at(w, hgt);
        h.run();
        h.state_mut().dialog = Some(Dialog::KeyboardShortcuts);
        h.run();
        let card = card_rect(&h, 520.0);
        assert!(
            card.top() >= 0.0 && card.bottom() <= hgt,
            "card {card:?} at {w}x{hgt}"
        );
        let close = button(&h, "Close").rect();
        assert!(
            card.contains_rect(close),
            "Close {close:?} clipped outside card {card:?}"
        );
        assert!(close.right() > w * 0.5);
        button(&h, "Close").click();
        h.run();
        assert_eq!(h.state().dialog, None, "Close click at {w}x{hgt}");
        // Reopen and close with Esc.
        h.state_mut().dialog = Some(Dialog::KeyboardShortcuts);
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
        assert_eq!(h.state().dialog, None, "Esc at {w}x{hgt}");
    }
}

#[test]
fn hollow_inline_error_marks_field_focuses_it_and_keeps_dialog_open() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().dialog = Some(Dialog::Hollow(HollowDlg {
        thickness: "0".into(),
        error: String::new(),
    }));
    h.run();
    button(&h, "Hollow").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Hollow(_))));
    assert_eq!(
        h.state().status_message(),
        "Wall thickness must be a positive number."
    );
    let field = h
        .query_all_by_label("Wall thickness (mm)")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .expect("Hollow field");
    assert!(
        field.accesskit_node().is_focused(),
        "invalid dialog field must regain focus"
    );
    let err = h
        .query_all_by_label("Wall thickness must be a positive number.")
        .find(|n| {
            let r = n.rect();
            r.center().x < 900.0
                && r.top() >= field.rect().bottom() - 4.0
                && r.top() <= field.rect().bottom() + 30.0
        })
        .expect("inline dialog error under field");
    assert!(
        err.rect().top() >= field.rect().bottom() - 4.0
            && err.rect().top() <= field.rect().bottom() + 30.0,
        "dialog error must render directly under field: field={:?} err={:?}",
        field.rect(),
        err.rect()
    );
}

#[test]
fn export_enter_submits_primary_and_esc_cancels() {
    let dir = std::env::temp_dir().join(format!("fettle-ui-t8-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "enter.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: dir.to_string_lossy().into_owned(),
    }));
    h.run();
    let fname = h
        .query_all_by_label("File name")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .unwrap();
    fname.click();
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "Enter in File name must submit Export"
    );
    assert!(
        dir.join("enter.stl").is_file(),
        "Enter export should write file"
    );
    let _ = std::fs::remove_dir_all(&dir);
    // Esc closes a dialog without acting.
    h.state_mut().dialog = Some(Dialog::Preferences);
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().dialog, None);
}

#[test]
fn every_dialog_fits_and_buttons_stay_inside_960x600_card() {
    let mut h = harness_at(960.0, 600.0);
    h.run();
    for (dlg, width) in all_dialogs() {
        let desc = dialog_sample(&dlg);
        h.state_mut().dialog = Some(dlg);
        h.run();
        let card = card_rect(&h, width);
        assert!(
            card.top() >= 0.0 && card.bottom() <= 600.0,
            "{desc}: card outside 960x600 {card:?}"
        );
        for n in h.query_all_by_label_contains("") {
            let ak = n.accesskit_node();
            if ak.role() == egui::Role::Button && !ak.is_disabled() {
                let label = format!("{ak:?}");
                let r = n.rect();
                assert!(
                    r.width() == 0.0 || card.contains_rect(r),
                    "{desc}: enabled button clipped outside card: {label} rect={r:?} card={card:?}"
                );
            }
        }
        h.state_mut().dialog = None;
        h.run();
    }
}

#[test]
fn short_dialogs_shrink_wrap_footer_and_tall_repair_scrolls() {
    for (w, hgt) in [(1280.0, 800.0), (960.0, 600.0)] {
        let mut h = harness_at(w, hgt);
        h.run();
        for (dlg, width) in [
            (Dialog::Preferences, 520.0),
            (Dialog::About, 480.0),
            (Dialog::KeyboardShortcuts, 520.0),
        ] {
            let desc = format!("{dlg:?}");
            h.state_mut().dialog = Some(dlg);
            h.run();
            let card = card_rect(&h, width);
            let close = button(&h, "Close").rect();
            let gap = card.bottom() - close.bottom();
            assert!(
                (0.0..=24.0).contains(&gap),
                "{desc} at {w}x{hgt}: footer must hug card bottom (gap={gap}, card={card:?}, close={close:?})"
            );
            // Preferences/About are short: the card must not be padded out
            // to the body cap. Keyboard shortcuts is genuinely tall and may
            // sit at the cap (still hugging its fixed footer above).
            if !desc.contains("KeyboardShortcuts") {
                assert!(
                    card.height() < hgt * 0.7,
                    "{desc} at {w}x{hgt}: short dialog not shrink-wrapped: {card:?}"
                );
            }
            h.state_mut().dialog = None;
            h.run();
        }
    }
    // A 30-item repair report is taller than the 420 px body cap at 960x600:
    // it must cap, scroll its body, and keep the fixed Close footer visible.
    let mut h = harness_at(960.0, 600.0);
    h.run();
    h.state_mut().dialog = Some(Dialog::RepairReport(RepairReportDlg {
        title: "Repair report — \"box\"".into(),
        before: "Before".into(),
        after: "After".into(),
        items: (0..30)
            .map(|i| format!("Fixing thin wall area {i}"))
            .collect(),
        result: "Result: Repaired.".into(),
        target_name: None,
        deep_offer: false,
        error: false,
    }));
    h.run();
    let card = card_rect(&h, 560.0);
    assert!(
        card.top() >= 0.0 && card.bottom() <= 600.0 && card.height() <= 580.0,
        "tall repair card must cap within viewport: {card:?}"
    );
    let close = button(&h, "Close").rect();
    assert!(
        card.contains_rect(close),
        "Close footer must stay fixed inside card: {close:?} {card:?}"
    );
    assert!(
        h.query_all_by_label("Fixing thin wall area 29")
            .next()
            .is_some(),
        "last repair item must remain in the scroll body"
    );
}
