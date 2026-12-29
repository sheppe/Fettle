//! UI-1 R6 — R5-2 Ctrl shortcuts after click, and P2 polish checks
//! (dialog scrollbar, compass triad span, onboarding 408 at 960, Esc menu
//! preserves selection).

use crate::adapter::*;
use crate::fix6::*;
use crate::fix8::*;
use crate::fix10::*;
use crate::HarnessReport;
use egui::epaint::Shape;
use egui::Color32;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, FettleApp};
use serde_json::json;
use std::path::{Path, PathBuf};

fn f12_dir(out_dir: &Path, name: &str) -> PathBuf {
    let d = out_dir.join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn f12_harness(settings: PathBuf, w: f32, h: f32) -> AppHarness {
    f10_harness(Vec::new(), None, settings, w, h)
}

fn f12_shapes(h: &AppHarness) -> Vec<Shape> {
    fn walk(s: &Shape, out: &mut Vec<Shape>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes { walk(&cs.shape, &mut out); }
    out
}

pub fn r5_2_shortcuts(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f12_dir(out_dir, "ui_fix_r5_2_shortcuts");
    let mut h = f12_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    add_primitive(&mut h, "Add Box");
    h.run();
    // Click the object row first (non-text widget holds focus after click).
    let row_clicked = if let Some(n) = h.query_all_by_label("Box 1").find(|n| n.rect().left() < 240.0) {
        n.click(); true
    } else { false };
    h.run();

    // Ctrl+E after clicking the row -> Export dialog.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    h.run();
    let export_open = matches!(h.state().dialog, Some(Dialog::Export(_)));
    let export_state = format!("{:?}", h.state().dialog);
    h.key_press(egui::Key::Escape); h.run();
    let esc_closed = matches!(h.state().dialog, None);

    // Click a toolbar button, then Ctrl+D duplicates.
    let fit_clicked = f10_click(&mut h, "Fit view");
    h.run();
    let before_dup = h.state().scene().objects.len();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::D);
    h.run();
    let after_dup = h.state().scene().objects.len();
    let dup_status = h.state().status_message().to_string();
    let dup_ok = after_dup == before_dup + 1;

    // Ctrl+N on dirty scene -> Save changes? dialog.
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    let save_dialog = matches!(h.state().dialog, Some(Dialog::SaveChanges(_)));
    let save_state = format!("{:?}", h.state().dialog);
    let save_title = has_label_contains(&h, "Save changes?");
    let save_buttons = ["Cancel", "Discard", "Save"].iter().all(|l| has_label(&h, l));
    h.key_press(egui::Key::Escape); h.run();
    let cancel_save_closed = matches!(h.state().dialog, None);

    // Text-field focus still blocks Ctrl shortcuts.
    let field_rect = h.query_all_by_label("Position X (mm)")
        .find(|n| n.rect().height() >= 28.0).map(|n| n.rect());
    let focused_field = fill_field(&mut h, "Position X (mm)", "5");
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::D);
    h.run();
    let blocked_dup = h.state().scene().objects.len() == after_dup;
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    h.run();
    let blocked_export = h.state().dialog.is_none();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    let blocked_new = h.state().dialog.is_none()
        && h.state().scene().objects.len() == after_dup;
    let _ = FettleApp::new();

    chk(r, "f12_r5_2_ctrl_e_after_row_click_opens_export",
        row_clicked && export_open,
        Some(json!({"row_clicked": row_clicked, "dialog_after_ctrl_e": export_state,
                    "esc_closed": esc_closed, "expected": "Some(Dialog::Export(_))"})));
    chk(r, "f12_r5_2_ctrl_d_after_toolbar_click_duplicates",
        fit_clicked && dup_ok,
        Some(json!({"fit_clicked": fit_clicked, "objects_before": before_dup,
                    "objects_after": after_dup, "status": dup_status})));
    chk(r, "f12_r5_2_ctrl_n_dirty_opens_save_changes",
        save_dialog && save_title && save_buttons && cancel_save_closed,
        Some(json!({"dialog_after_ctrl_n": save_state, "title_present": save_title,
                    "buttons_cancel_discard_save_present": save_buttons,
                    "escape_cancelled": cancel_save_closed})));
    chk(r, "f12_r5_2_text_field_focus_blocks_ctrl_shortcuts",
        focused_field && field_rect.is_some() && blocked_dup && blocked_export && blocked_new,
        Some(json!({"field_focused": focused_field,
                    "field_rect": field_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "ctrl_d_blocked": blocked_dup, "ctrl_e_blocked": blocked_export,
                    "ctrl_n_blocked": blocked_new,
                    "objects": h.state().scene().objects.len(),
                    "dialog": format!("{:?}", h.state().dialog)})));
}

pub fn p2_polish(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f12_dir(out_dir, "ui_fix_p2_polish");

    // P2: Simplify dialog has no scrollbar handle when content fits.
    let mut hs = f12_harness(dir.join("settings_simplify.json"), 1280.0, 800.0);
    hs.run();
    add_primitive(&mut hs, "Add Box"); hs.run();
    let opened = f10_open_modify_dialog(&mut hs, "Simplify…");
    let frame = f10_frame(&hs);
    let (_, rects) = f8_texts_rects(&hs);
    let strip: Vec<egui::Rect> = frame.map(|fr| rects.iter().copied().filter(|r| {
        r.min.x >= fr.right() - 22.0 && r.max.x <= fr.right() - 3.0
            && r.min.y >= fr.min.y + 56.0 && r.max.y <= fr.max.y - 44.0
            && r.width() >= 2.0 && r.width() <= 10.0 && r.height() >= 20.0
    }).collect()).unwrap_or_default();
    let fit_dialog_open = opened && matches!(hs.state().dialog, Some(Dialog::Simplify(_)));
    chk(r, "f12_p2_simplify_dialog_no_scrollbar_when_content_fits",
        fit_dialog_open && strip.is_empty(),
        Some(json!({"dialog_open": fit_dialog_open, "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "right_strip_rects": strip.iter().map(|r| [r.min.x, r.min.y, r.max.x, r.max.y, r.width(), r.height()]).collect::<Vec<_>>(),
                    "method": "scan painted rects in dialog right-edge strip (frame.right-22..-3, body y range, width 2..10, height>=20)"})));

    // P2: compass triad span ~64 px in 96 px frame; X/Y/Z labels.
    let mut hc = f12_harness(dir.join("settings_compass.json"), 1280.0, 800.0);
    hc.run();
    let vp = f8_viewport(&hc);
    let names = ["View from right (+X)", "View from left (−X)", "View from front (+Y)",
                 "View from back (−Y)", "View from top (+Z)", "View from bottom (−Z)"];
    let cb = names.iter().filter_map(|n| f8_node_rect(&hc, n)).fold(None::<egui::Rect>, |acc, r| {
        Some(match acc { Some(a) => a.union(r), None => r })
    });
    let axis = [Color32::from_rgb(0xe5, 0x53, 0x4b), Color32::from_rgb(0x57, 0xb8, 0x5c),
                Color32::from_rgb(0x4a, 0x8f, 0xe7)];
    let shapes = f12_shapes(&hc);
    let mut triad = cb.map(|r| r.expand(8.0));
    let mut span_pts: Vec<egui::Pos2> = Vec::new();
    let mut labels = Vec::new();
    if let Some(cf) = cb {
        for s in &shapes {
            match s {
                Shape::LineSegment { points, stroke } => {
                    if axis.contains(&stroke.color) && (stroke.width - 1.5).abs() <= 0.2
                        && cf.expand(8.0).contains(points[0]) && cf.expand(8.0).contains(points[1])
                    {
                        span_pts.push(points[0]); span_pts.push(points[1]);
                    }
                }
                Shape::Text(ts) if ["X", "Y", "Z"].contains(&ts.galley.text()) => {
                    let rect = ts.galley.rect.translate(ts.pos.to_vec2());
                    if cf.expand(12.0).contains(rect.center()) {
                        span_pts.push(rect.min); span_pts.push(rect.max);
                        labels.push(json!({"text": ts.galley.text(), "rect": [rect.min.x, rect.min.y, rect.max.x, rect.max.y],
                                           "height_px": rect.height()}));
                    }
                }
                _ => {}
            }
        }
        triad = Some(egui::Rect::from_points(&span_pts));
    }
    let tri_span = triad.map(|r| r.width().max(r.height()));
    // Halo labels paint 5 offset text copies per letter; require the three
    // distinct letters and acceptable 13 px font ink box height.
    let label_letters: std::collections::BTreeSet<String> = labels.iter()
        .filter_map(|l| l["text"].as_str().map(|s| s.to_string())).collect();
    let tri_ok = tri_span.map(|s| (s - 64.0).abs() <= 8.0).unwrap_or(false)
        && label_letters.len() == 3
        && labels.iter().all(|l| l["height_px"].as_f64().map(|h| (13.0..=17.0).contains(&h)).unwrap_or(false));
    chk(r, "f12_p2_compass_triad_span_approx_64px_in_96px_frame",
        cb.map(|r| (r.width() - 96.0).abs() <= 2.0 && (r.height() - 96.0).abs() <= 2.0).unwrap_or(false) && tri_ok,
        Some(json!({"compass_bbox": cb.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "triad_bbox": triad.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "triad_width_px": triad.map(|r| r.width()), "triad_height_px": triad.map(|r| r.height()),
                    "span_px": tri_span, "expected_span_px": 64.0, "tolerance_px": 8.0,
                    "distinct_label_letters": label_letters, "label_text_copies": labels.len(),
                    "labels": labels, "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y]})));

    // P2: onboarding card 408 px wide at 960x600, centred. Deliberate pin
    // change (phase3-fix12, D-F12-2): the card HEIGHT grew 220 -> 264 to fit
    // the new `Make a lithophane…` row; the height assertion now lives in
    // ui_fix18_start_card_lithophane_entry (card 408×264, 46 % anchor). This
    // case keeps the width (408) + centring pin.
    let mut ho = f12_harness(dir.join("settings_onboarding.json"), 960.0, 600.0);
    ho.run();
    let vpo = f8_viewport(&ho);
    let (to, ro) = f8_texts_rects(&ho);
    let card = ro.iter().copied().filter(|r| {
        r.width() >= 380.0 && r.width() <= 440.0 && r.height() >= 200.0 && r.height() <= 280.0
            && r.center().x > vpo.min.x && r.center().x < vpo.max.x
            && r.center().y > vpo.min.y && r.center().y < vpo.max.y
    }).max_by(|a, b| (a.width() * a.height()).partial_cmp(&(b.width() * b.height())).unwrap_or(std::cmp::Ordering::Equal));
    let title_rect = f10_exact_text_rect(&to, "Start a model");
    let centre_err = card.map(|r| (r.center().x - vpo.center().x).abs());
    chk(r, "f12_p2_onboarding_card_408px_centred_at_960x600",
        card.map(|r| (r.width() - 408.0).abs() <= 2.0 && (200.0..=280.0).contains(&r.height())).unwrap_or(false)
            && centre_err.map(|e| e <= 2.0).unwrap_or(false) && title_rect.is_some(),
        Some(json!({"card_rect": card.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "card_width_px": card.map(|r| r.width()), "expected_width": 408.0,
                    "card_height_px": card.map(|r| r.height()),
                    "height_pin": "ui_fix18_start_card_lithophane_entry (264 after D-F12-2; was 220)",
                    "viewport_rect": [vpo.min.x, vpo.min.y, vpo.max.x, vpo.max.y],
                    "card_centre_x": card.map(|r| r.center().x), "viewport_centre_x": vpo.center().x,
                    "centre_err_px": centre_err, "tolerance_px": 2.0,
                    "title_rect": title_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y])})));

    // P2: Esc closing a menu does not clear selection.
    let mut hm = f12_harness(dir.join("settings_menu_esc.json"), 1280.0, 800.0);
    hm.run();
    add_primitive(&mut hm, "Add Box"); hm.run();
    let sel_before = hm.state().scene().selection.clone();
    let _ = f10_click(&mut hm, "File");
    let menu_open = has_label(&hm, "New");
    hm.key_press(egui::Key::Escape); hm.run();
    let menu_closed = !has_label(&hm, "New");
    let sel_after = hm.state().scene().selection.clone();
    let chip_after = f8_texts_rects(&hm).0.iter().any(|(t, _)| t.contains("— selected · primary ·"));
    chk(r, "f12_p2_escape_closes_menu_preserves_selection",
        menu_open && menu_closed && !sel_before.is_empty() && sel_after == sel_before && chip_after,
        Some(json!({"menu_open": menu_open, "menu_closed_after_escape": menu_closed,
                    "selection_before": sel_before, "selection_after": sel_after,
                    "selection_preserved": sel_after == sel_before,
                    "selection_chip_still_present": chip_after})));
}
