// SPDX-License-Identifier: MIT
//! DR11-T2: every dialog pins its action row in a fixed footer outside the
//! body ScrollArea; the modal is capped to the viewport and never clips its
//! buttons at 1280×800 or 960×600, on the first painted frame, after state
//! changes and after resize.

mod common;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{
    AppOptions, CutDlg, Dialog, EmbossDlg, ExportDlg, FettleApp, HollowDlg, ImportStlDlg,
    LithophaneDlg, PendingFileAction, RepairReportDlg, SaveChangesDlg, SimplifyDlg,
};
use fettle_geom::{Vec3, shapes::box_mesh};
use fettle_scene::command::Command;
use std::path::PathBuf;

struct DialogCase {
    dlg: Dialog,
    width: f32,
    buttons: &'static [&'static str],
}

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::with_options(AppOptions::default()))
}

fn painted_rects(h: &Harness<'static, FettleApp>) -> Vec<egui::Rect> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::Rect>) {
        match s {
            // Sizing-pass frames are invisible (opacity 0); only count visible
            // frame rectangles as painted frames.
            egui::epaint::Shape::Rect(r) if r.fill.a() > 0 => out.push(r.rect),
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

fn try_card_rect(h: &Harness<'static, FettleApp>, width: f32) -> Option<egui::Rect> {
    painted_rects(h)
        .into_iter()
        .filter(|r| (r.width() - width).abs() <= 4.0 && r.height() > 80.0 && r.center().x > 100.0)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
}

fn card_rect(h: &Harness<'static, FettleApp>, width: f32) -> egui::Rect {
    try_card_rect(h, width).unwrap_or_else(|| {
        let candidates: Vec<egui::Rect> = painted_rects(h)
            .into_iter()
            .filter(|r| r.width() > 300.0 && r.height() > 80.0)
            .collect();
        panic!("no dialog card near width {width}; candidates={candidates:?}");
    })
}

fn find_button<'a>(
    h: &'a Harness<'static, FettleApp>,
    label: &'a str,
    card: egui::Rect,
) -> egui_kittest::Node<'a> {
    h.query_all_by_label(label)
        .filter(|n| n.accesskit_node().role() == egui::Role::Button)
        .min_by(|a, b| {
            let da = a.rect().center().distance(card.center());
            let db = b.rect().center().distance(card.center());
            da.total_cmp(&db)
        })
        .unwrap_or_else(|| panic!("missing dialog action button {label:?}"))
}

fn button_rect(
    h: &Harness<'static, FettleApp>,
    label: &str,
    card: egui::Rect,
) -> (egui::Rect, bool) {
    let node = find_button(h, label, card);
    (node.rect(), node.accesskit_node().is_disabled())
}

fn click_button(h: &mut Harness<'static, FettleApp>, label: &str, card: egui::Rect) {
    find_button(h, label, card).click();
}

fn rect_delta(a: egui::Rect, b: egui::Rect) -> f32 {
    [
        (a.min.x - b.min.x).abs(),
        (a.min.y - b.min.y).abs(),
        (a.max.x - b.max.x).abs(),
        (a.max.y - b.max.y).abs(),
    ]
    .into_iter()
    .fold(0.0, f32::max)
}

fn first_painted_card_after(
    h: &mut Harness<'static, FettleApp>,
    width: f32,
    desc: &str,
) -> egui::Rect {
    for _ in 0..6 {
        h.step();
        if let Some(card) = try_card_rect(h, width) {
            return card;
        }
    }
    panic!("{desc}: modal never painted after state change");
}

fn assert_modal_bounds(card: egui::Rect, vw: f32, vh: f32, desc: &str) {
    assert!(
        card.left() >= 8.0
            && card.right() <= vw - 8.0
            && card.top() >= 8.0
            && card.bottom() <= vh - 8.0,
        "{desc}: modal {card:?} must fit inside {vw}×{vh} with a margin"
    );
}

fn assert_footer_inside(
    h: &Harness<'static, FettleApp>,
    card: egui::Rect,
    vw: f32,
    vh: f32,
    buttons: &[&str],
    desc: &str,
) {
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(vw, vh));
    for label in buttons {
        let (rect, _disabled) = button_rect(h, label, card);
        assert!(
            rect.width() > 0.0 && rect.height() > 0.0,
            "{desc}: button {label:?} has empty rect {rect:?}"
        );
        assert!(
            card.expand(0.5).contains_rect(rect),
            "{desc}: button {label:?} rect {rect:?} clipped outside modal {card:?}"
        );
        assert!(
            window.contains_rect(rect),
            "{desc}: button {label:?} rect {rect:?} outside window {vw}×{vh}"
        );
    }
}

fn report(title: &str, items: Vec<String>, deep_offer: bool, target: Option<&str>) -> Dialog {
    Dialog::RepairReport(RepairReportDlg {
        title: title.into(),
        before: "Before".into(),
        after: "After".into(),
        items,
        result: "Result: Repaired.".into(),
        target_name: target.map(str::to_string),
        deep_offer,
        error: false,
    })
}

fn all_dialogs() -> Vec<DialogCase> {
    vec![
        DialogCase {
            dlg: Dialog::ImportStl(ImportStlDlg {
                paths: Vec::new(),
                units: "mm".into(),
                repair_after: false,
            }),
            width: 480.0,
            buttons: &["Import", "Cancel"],
        },
        DialogCase {
            dlg: report("Repair report — \"box\"", Vec::new(), false, None),
            width: 560.0,
            buttons: &["Close"],
        },
        DialogCase {
            dlg: report(
                "Repair report — \"box\"",
                vec!["Found 1 open hole".into()],
                true,
                Some("Box 1"),
            ),
            width: 560.0,
            buttons: &["Close", "Try deep repair (slower)"],
        },
        DialogCase {
            dlg: Dialog::Export(ExportDlg {
                file_name: "model.stl".into(),
                format: "STL".into(),
                units: "mm".into(),
                scope_all: true,
                error: String::new(),
                browse_dir: String::new(),
            }),
            width: 520.0,
            buttons: &["Export", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Cut(CutDlg {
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
            width: 520.0,
            buttons: &["Cut", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Cut(CutDlg {
                plane: "Custom".into(),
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
            width: 520.0,
            buttons: &["Cut", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Hollow(HollowDlg {
                thickness: "1".into(),
                error: String::new(),
            }),
            width: 480.0,
            buttons: &["Hollow", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Simplify(SimplifyDlg {
                target_mode: false,
                ratio: 50.0,
                ratio_text: "50".into(),
                target_text: "100".into(),
                error: String::new(),
                current_tris: 100,
            }),
            width: 520.0,
            buttons: &["Simplify", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Simplify(SimplifyDlg {
                target_mode: true,
                ratio: 50.0,
                ratio_text: "50".into(),
                target_text: "100".into(),
                error: String::new(),
                current_tris: 100,
            }),
            width: 520.0,
            buttons: &["Simplify", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Emboss(EmbossDlg {
                text: "F".into(),
                font: String::new(),
                size: "5".into(),
                depth: "1".into(),
                raised: true,
                face: "Top".into(),
                error: String::new(),
            }),
            width: 560.0,
            buttons: &["Apply", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::Lithophane(LithophaneDlg {
                image: String::new(),
                width: "50".into(),
                height: "50".into(),
                min_t: "0.8".into(),
                max_t: "3.0".into(),
                resolution: "0.5".into(),
                invert: false,
                error: String::new(),
            }),
            width: 560.0,
            buttons: &["Create", "Cancel"],
        },
        DialogCase {
            dlg: Dialog::About,
            width: 480.0,
            buttons: &["Close"],
        },
        DialogCase {
            dlg: Dialog::Preferences,
            width: 520.0,
            buttons: &["Reset to defaults", "Close"],
        },
        DialogCase {
            dlg: Dialog::KeyboardShortcuts,
            width: 520.0,
            buttons: &["Close"],
        },
        DialogCase {
            dlg: Dialog::SaveChanges(SaveChangesDlg {
                action: PendingFileAction::New,
                error: String::new(),
            }),
            width: 480.0,
            buttons: &["Save", "Discard", "Cancel"],
        },
    ]
}

fn tmpdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fettle-fx17-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn broken_box_obj(h: &mut Harness<'static, FettleApp>) -> PathBuf {
    let dir = tmpdir("broken");
    let path = dir.join("broken.stl");
    let mut m = box_mesh(Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0));
    m.tris.pop();
    m.tris.pop();
    std::fs::write(&path, fettle_io::stl::write_binary(&m)).unwrap();
    let outcome = h.state_mut().engine.execute(&Command::Import {
        path_display: path.to_string_lossy().into_owned(),
        path: path.clone(),
        name: None,
    });
    assert!(outcome.is_ok(), "import broken box: {outcome:?}");
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    dir
}

#[test]
fn every_dialog_footer_is_inside_modal_at_1280x800_and_960x600() {
    for (vw, vh) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(vw, vh);
        h.run();
        common::add_primitive(&mut h, "Box");
        for case in all_dialogs() {
            let desc = format!("{:?} at {vw}×{vh}", case.dlg);
            h.state_mut().dialog = Some(case.dlg);
            h.run();
            let card = card_rect(&h, case.width);
            assert_modal_bounds(card, vw, vh, &desc);
            assert_footer_inside(&h, card, vw, vh, case.buttons, &desc);
            h.state_mut().dialog = None;
            h.run();
        }
    }
}

#[test]
fn export_empty_scope_disabled_footer_stays_inside_modal() {
    for (vw, vh) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(vw, vh);
        h.run();
        h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
            file_name: "model.stl".into(),
            format: "STL".into(),
            units: "mm".into(),
            scope_all: true,
            error: String::new(),
            browse_dir: String::new(),
        }));
        h.run();
        let card = card_rect(&h, 520.0);
        let desc = format!("empty-scope Export at {vw}×{vh}");
        assert_modal_bounds(card, vw, vh, &desc);
        assert_footer_inside(&h, card, vw, vh, &["Export", "Cancel"], &desc);
        let (_, disabled) = button_rect(&h, "Export", card);
        assert!(disabled, "{desc}: Export must stay disabled on empty scope");
        assert!(
            h.query_by_label("Nothing to export — the scene is empty.")
                .is_some()
        );
    }
}

#[test]
fn export_warning_and_inline_error_together_keep_footer_inside_modal() {
    for (vw, vh) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(vw, vh);
        h.run();
        let dir = broken_box_obj(&mut h);
        h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
            file_name: "bad.txt".into(),
            format: "STL".into(),
            units: "mm".into(),
            scope_all: true,
            error: String::new(),
            browse_dir: dir.to_string_lossy().into_owned(),
        }));
        h.run();
        assert!(h.query_by_label("Repair first").is_some());
        let card = card_rect(&h, 520.0);
        let desc = format!("warning+error Export at {vw}×{vh}");
        assert_modal_bounds(card, vw, vh, &desc);
        assert_footer_inside(
            &h,
            card,
            vw,
            vh,
            &["Repair first", "Export anyway", "Cancel"],
            &desc,
        );
        // Attempt the export with an invalid extension: the inline error and
        // the watertight warning are both in the body, above the fixed footer.
        let (_, disabled) = button_rect(&h, "Export anyway", card);
        assert!(!disabled);
        click_button(&mut h, "Export anyway", card);
        h.run();
        assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
        assert!(
            h.query_all_by_label("Choose a file name ending in .stl, .obj, .ply, or .3mf.")
                .any(|n| !n.accesskit_node().is_disabled()),
            "inline error label missing"
        );
        assert!(h.query_by_label_contains("not watertight").is_some());
        let card = card_rect(&h, 520.0);
        assert_modal_bounds(card, vw, vh, &desc);
        assert_footer_inside(
            &h,
            card,
            vw,
            vh,
            &["Repair first", "Export anyway", "Cancel"],
            &desc,
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

fn painted_text_rect(h: &Harness<'static, FettleApp>, text: &str) -> Option<egui::Rect> {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut Option<egui::Rect>) {
        match s {
            egui::epaint::Shape::Text(t) => {
                if t.galley.text() == text {
                    let r = t.visual_bounding_rect();
                    *out = Some(match *out {
                        Some(prev) => prev.union(r),
                        None => r,
                    });
                }
            }
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, text, out)),
            _ => {}
        }
    }
    let mut out = None;
    for cs in &h.output().shapes {
        walk(&cs.shape, text, &mut out);
    }
    out
}

fn scroll_until_moved(
    h: &mut Harness<'static, FettleApp>,
    card: egui::Rect,
    marker: &str,
    footer_buttons: &[&str],
    desc: &str,
) {
    let before = painted_text_rect(h, marker)
        .unwrap_or_else(|| panic!("{desc}: marker {marker:?} not painted before scroll"));
    let footer_before: Vec<egui::Rect> = footer_buttons
        .iter()
        .map(|l| button_rect(h, l, card).0)
        .collect();
    let footer_top = footer_before
        .iter()
        .map(|r| r.top())
        .fold(f32::INFINITY, f32::min);
    let pos = egui::pos2(card.center().x, (card.top() + footer_top) * 0.5);
    let mut moved = false;
    for _ in 0..12 {
        h.input_mut().events.push(egui::Event::PointerMoved(pos));
        h.step();
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -4.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
        h.run();
        if painted_text_rect(h, marker).is_none_or(|r| r.top() < before.top() - 1.0) {
            moved = true;
            break;
        }
    }
    assert!(
        moved,
        "{desc}: body did not scroll (marker {marker:?} never moved)"
    );
    let card_after = card_rect(h, card.width() - 2.0); // painted width includes 2 px stroke
    assert!(
        rect_delta(card_after, card) <= 1.0,
        "{desc}: modal moved while scrolling: {card:?} -> {card_after:?}"
    );
    for (label, before_rect) in footer_buttons.iter().zip(footer_before.iter()) {
        let after = button_rect(h, label, card).0;
        assert!(
            rect_delta(after, *before_rect) <= 0.5,
            "{desc}: footer button {label:?} moved during body scroll: {before_rect:?} -> {after:?}"
        );
        assert!(
            card.expand(0.5).contains_rect(after),
            "{desc}: footer button {label:?} left the modal after scrolling: {after:?} {card:?}"
        );
    }
}

#[test]
fn tall_bodies_scroll_body_while_footer_stays_fixed_at_960x600() {
    let long = "Size must be a positive number. ".repeat(80);
    let cases: Vec<(Dialog, f32, &[&str], &str)> = vec![
        (
            Dialog::Emboss(EmbossDlg {
                text: "F".into(),
                font: String::new(),
                size: "5".into(),
                depth: "1".into(),
                raised: true,
                face: "Top".into(),
                error: long.clone(),
            }),
            560.0,
            &["Apply", "Cancel"],
            "Text",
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
                error: "Resolution must be a positive number. ".repeat(80),
            }),
            560.0,
            &["Create", "Cancel"],
            "Image file",
        ),
        (
            Dialog::Cut(CutDlg {
                plane: "Custom".into(),
                position: "10".into(),
                nx: "0".into(),
                ny: "0".into(),
                nz: "1".into(),
                px: "0".into(),
                py: "0".into(),
                pz: "10".into(),
                keep: "Top".into(),
                error: "Position must be a number. ".repeat(80),
            }),
            520.0,
            &["Cut", "Cancel"],
            "Plane",
        ),
        (
            report(
                "Repair report — \"box\"",
                (0..60)
                    .map(|i| format!("Fixing thin wall area {i}"))
                    .collect(),
                false,
                None,
            ),
            560.0,
            &["Close"],
            "Before",
        ),
    ];
    let mut h = harness_at(960.0, 600.0);
    h.run();
    common::add_primitive(&mut h, "Box");
    for (dlg, width, buttons, marker) in cases {
        let desc = format!("tall {:?}", dlg);
        h.state_mut().dialog = Some(dlg);
        h.run();
        let card = card_rect(&h, width);
        assert_modal_bounds(card, 960.0, 600.0, &desc);
        assert!(
            card.height() <= 577.0,
            "{desc}: tall modal must be capped to viewport minus margins: {card:?}"
        );
        assert!(
            card.height() >= 500.0,
            "{desc}: test fixture should exceed the body cap: {card:?}"
        );
        assert_footer_inside(&h, card, 960.0, 600.0, buttons, &desc);
        scroll_until_moved(&mut h, card, marker, buttons, &desc);
        h.state_mut().dialog = None;
        h.run();
    }
}

#[test]
fn preferences_scrolls_at_small_viewport_with_footer_fixed() {
    let mut h = harness_at(960.0, 320.0);
    h.run();
    h.state_mut().dialog = Some(Dialog::Preferences);
    h.run();
    let card = card_rect(&h, 520.0);
    assert_modal_bounds(card, 960.0, 320.0, "Preferences at 960×320");
    assert!(
        card.height() <= 297.0,
        "Preferences at 960×320 must fit viewport minus margins: {card:?}"
    );
    let buttons = ["Reset to defaults", "Close"];
    assert_footer_inside(&h, card, 960.0, 320.0, &buttons, "Preferences at 960×320");
    scroll_until_moved(
        &mut h,
        card,
        "Navigation",
        &buttons,
        "Preferences at 960×320",
    );
}

#[test]
fn compact_dialogs_fit_tall_windows_without_scrolling() {
    // At the supported minimum the previously-named "tall" dialogs still fit
    // their body space; their footer stays pinned and no body scroll is needed.
    let mut h = harness_at(960.0, 600.0);
    h.run();
    for dlg in [
        Dialog::Emboss(EmbossDlg {
            text: "F".into(),
            font: String::new(),
            size: "5".into(),
            depth: "1".into(),
            raised: true,
            face: "Top".into(),
            error: String::new(),
        }),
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
        Dialog::Cut(CutDlg {
            plane: "Custom".into(),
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
        Dialog::Preferences,
    ] {
        let desc = format!("{dlg:?} at 960×600");
        let width = match &dlg {
            Dialog::Emboss(_) | Dialog::Lithophane(_) => 560.0,
            _ => 520.0,
        };
        let buttons: &[&str] = match &dlg {
            Dialog::Emboss(_) => &["Apply", "Cancel"],
            Dialog::Lithophane(_) => &["Create", "Cancel"],
            Dialog::Cut(_) => &["Cut", "Cancel"],
            _ => &["Reset to defaults", "Close"],
        };
        h.state_mut().dialog = Some(dlg);
        h.run();
        let card = card_rect(&h, width);
        assert_modal_bounds(card, 960.0, 600.0, &desc);
        assert!(
            card.height() < 500.0,
            "{desc}: compact dialog should shrink to content: {card:?}"
        );
        assert_footer_inside(&h, card, 960.0, 600.0, buttons, &desc);
        h.state_mut().dialog = None;
        h.run();
    }
}

#[test]
fn first_painted_frame_has_footer_inside_modal_for_every_dialog() {
    for (vw, vh) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(vw, vh);
        h.run();
        common::add_primitive(&mut h, "Box");
        for case in all_dialogs() {
            let desc = format!("first frame {:?} at {vw}×{vh}", case.dlg);
            h.state_mut().dialog = Some(case.dlg);
            let mut first = None;
            for _ in 0..5 {
                h.step();
                if let Some(card) = try_card_rect(&h, case.width) {
                    first = Some(card);
                    break;
                }
            }
            let card = first.unwrap_or_else(|| panic!("{desc}: modal never painted"));
            assert_modal_bounds(card, vw, vh, &desc);
            assert_footer_inside(&h, card, vw, vh, case.buttons, &desc);
            // The next frames must not clip the footer or oscillate in size
            // (egui may settle the centered y by a pixel on the frame after
            // the sizing pass; the footer must stay inside throughout).
            h.step();
            h.step();
            let later = card_rect(&h, case.width);
            assert!(
                (later.height() - card.height()).abs() <= 1.0,
                "{desc}: modal height changed after first painted frame: {card:?} -> {later:?}"
            );
            assert_footer_inside(&h, later, vw, vh, case.buttons, &desc);
            h.step();
            let even_later = card_rect(&h, case.width);
            assert!(
                rect_delta(even_later, later) <= 1.0,
                "{desc}: modal geometry oscillates between frames: {later:?} -> {even_later:?}"
            );
            h.state_mut().dialog = None;
            h.run();
        }
    }
}

#[test]
fn inline_error_and_preset_change_remeasure_modal_with_footer_inside() {
    // Inline error appears in the body: modal re-measures, footer stays inside.
    let mut h = harness_at(960.0, 600.0);
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().dialog = Some(Dialog::Hollow(HollowDlg {
        thickness: "0".into(),
        error: String::new(),
    }));
    h.run();
    let card_before = card_rect(&h, 480.0);
    assert_footer_inside(
        &h,
        card_before,
        960.0,
        600.0,
        &["Hollow", "Cancel"],
        "Hollow before error",
    );
    click_button(&mut h, "Hollow", card_before);
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Hollow(_))));
    assert!(
        h.query_all_by_label("Wall thickness must be a positive number.")
            .next()
            .is_some()
    );
    let card_after = card_rect(&h, 480.0);
    assert!(
        card_after.height() > card_before.height(),
        "inline error must grow/re-measure the modal: {card_before:?} -> {card_after:?}"
    );
    assert_modal_bounds(card_after, 960.0, 600.0, "Hollow after error");
    assert_footer_inside(
        &h,
        card_after,
        960.0,
        600.0,
        &["Hollow", "Cancel"],
        "Hollow after error",
    );

    // Preferences description height changes with the preset: re-measured.
    h.state_mut().dialog = Some(Dialog::Preferences);
    h.run();
    h.get_by_label("Fusion 360").click();
    h.run();
    h.get_by_label("Blender").click();
    h.run();
    assert_eq!(
        h.state().navigation_preset(),
        fettle_app::NavPreset::Blender
    );
    let prefs_after = card_rect(&h, 520.0);
    assert_modal_bounds(prefs_after, 960.0, 600.0, "Preferences after preset change");
    assert_footer_inside(
        &h,
        prefs_after,
        960.0,
        600.0,
        &["Reset to defaults", "Close"],
        "Preferences after preset change",
    );
}

#[test]
fn export_first_frame_after_browse_warning_and_error_keeps_footer_inside() {
    // Fresh Export at 960×600 with the Save-to row workaround removed.
    let mut h = harness_at(960.0, 600.0);
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "model.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: String::new(),
    }));
    let card = first_painted_card_after(&mut h, 520.0, "Export fresh");
    assert_modal_bounds(card, 960.0, 600.0, "Export fresh first frame");
    assert_footer_inside(
        &h,
        card,
        960.0,
        600.0,
        &["Export", "Cancel"],
        "Export fresh first frame",
    );
    h.step();
    let settled = card_rect(&h, 520.0);
    assert!(
        (settled.height() - card.height()).abs() <= 1.0,
        "Export fresh first frame height must match settled: {card:?} -> {settled:?}"
    );

    // After Browse… (folder changes, Save-to row updates).
    let dir = tmpdir("export-first");
    let picked = dir.join("picked.stl");
    h.state_mut()
        .file_dialog
        .push_paths(vec![picked.to_string_lossy().into_owned()]);
    click_button(&mut h, "Browse…", card);
    let card = first_painted_card_after(&mut h, 520.0, "Export after Browse");
    assert_modal_bounds(card, 960.0, 600.0, "Export after Browse first frame");
    assert_footer_inside(
        &h,
        card,
        960.0,
        600.0,
        &["Export", "Cancel"],
        "Export after Browse first frame",
    );
    assert!(
        h.query_by_label("Save to").is_some(),
        "destination row must survive Browse"
    );

    // Inline error appears from a bad extension: next painted frame is valid.
    if let Some(Dialog::Export(d)) = h.state_mut().dialog.as_mut() {
        d.file_name = "bad.txt".into();
    }
    h.run();
    let card = card_rect(&h, 520.0);
    click_button(&mut h, "Export", card);
    let mut saw_error = false;
    let mut error_card = None;
    for _ in 0..6 {
        h.step();
        if let Some(card) = try_card_rect(&h, 520.0) {
            assert_modal_bounds(card, 960.0, 600.0, "Export error transition frame");
            assert_footer_inside(
                &h,
                card,
                960.0,
                600.0,
                &["Export", "Cancel"],
                "Export error transition frame",
            );
            error_card = Some(card);
        }
        if h.query_all_by_label("Choose a file name ending in .stl, .obj, .ply, or .3mf.")
            .any(|n| !n.accesskit_node().is_disabled())
        {
            saw_error = true;
            break;
        }
    }
    assert!(saw_error, "inline export error must be visible");
    let card = error_card.expect("painted modal after export error");
    assert_modal_bounds(card, 960.0, 600.0, "Export error first frame");
    let _ = std::fs::remove_dir_all(&dir);

    // Warning state present at first paint (broken imported mesh).
    let mut hw = harness_at(960.0, 600.0);
    hw.run();
    let broken_dir = broken_box_obj(&mut hw);
    hw.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "model.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: String::new(),
    }));
    let card = first_painted_card_after(&mut hw, 520.0, "Export warning");
    assert_modal_bounds(card, 960.0, 600.0, "Export warning first frame");
    assert_footer_inside(
        &hw,
        card,
        960.0,
        600.0,
        &["Repair first", "Export anyway", "Cancel"],
        "Export warning first frame",
    );
    assert!(hw.query_by_label_contains("not watertight").is_some());
    let _ = std::fs::remove_dir_all(&broken_dir);
}

#[test]
fn resize_between_1280x800_and_960x600_and_narrow_width_keeps_footer_inside() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().dialog = Some(Dialog::Emboss(EmbossDlg {
        text: "F".into(),
        font: String::new(),
        size: "5".into(),
        depth: "1".into(),
        raised: true,
        face: "Top".into(),
        error: String::new(),
    }));
    h.run();
    let buttons = ["Apply", "Cancel"];
    let card = card_rect(&h, 560.0);
    assert_modal_bounds(card, 1280.0, 800.0, "Emboss 1280×800");
    assert_footer_inside(&h, card, 1280.0, 800.0, &buttons, "Emboss 1280×800");

    h.set_size(egui::vec2(960.0, 600.0));
    h.run();
    let card = card_rect(&h, 560.0);
    assert_modal_bounds(card, 960.0, 600.0, "Emboss 960×600");
    assert_footer_inside(&h, card, 960.0, 600.0, &buttons, "Emboss 960×600");

    // Narrower than the dialog's natural width: the modal clamps its width,
    // text re-wraps, and the height must re-measure with the footer intact.
    h.set_size(egui::vec2(560.0, 600.0));
    h.run();
    let narrow = card_rect(&h, 536.0);
    assert!(
        (narrow.width() - 538.0).abs() <= 4.0,
        "narrow modal must clamp to viewport width: {narrow:?}"
    );
    assert_modal_bounds(narrow, 560.0, 600.0, "Emboss 560×600");
    assert_footer_inside(&h, narrow, 560.0, 600.0, &buttons, "Emboss 560×600");

    h.set_size(egui::vec2(1280.0, 800.0));
    h.run();
    let card = card_rect(&h, 560.0);
    assert_modal_bounds(card, 1280.0, 800.0, "Emboss back at 1280×800");
    assert_footer_inside(&h, card, 1280.0, 800.0, &buttons, "Emboss back at 1280×800");

    // Tall dialog survives both resize directions with its footer pinned.
    h.state_mut().dialog = Some(report(
        "Repair report — \"box\"",
        (0..60)
            .map(|i| format!("Fixing thin wall area {i}"))
            .collect(),
        false,
        None,
    ));
    h.run();
    let tall = card_rect(&h, 560.0);
    assert_modal_bounds(tall, 1280.0, 800.0, "tall repair 1280×800");
    assert_footer_inside(&h, tall, 1280.0, 800.0, &["Close"], "tall repair 1280×800");
    h.set_size(egui::vec2(960.0, 600.0));
    h.run();
    let tall = card_rect(&h, 560.0);
    assert_modal_bounds(tall, 960.0, 600.0, "tall repair 960×600");
    assert_footer_inside(&h, tall, 960.0, 600.0, &["Close"], "tall repair 960×600");
    h.set_size(egui::vec2(1280.0, 800.0));
    h.run();
    let tall = card_rect(&h, 560.0);
    assert_modal_bounds(tall, 1280.0, 800.0, "tall repair back at 1280×800");
    assert_footer_inside(
        &h,
        tall,
        1280.0,
        800.0,
        &["Close"],
        "tall repair back at 1280×800",
    );
}
