//! UI Fix Phase (UI-1) — independent verification cases for the shell pass
//! (UI-T0 … UI-T4, plus UI-T8 dialog shell written early for R2/R3).
//!
//! Cases intentionally fail at the baseline before the engineer's UI work
//! lands; the R1 baseline records that state honestly. Measurements use real
//! AccessKit node rects and egui painted shape rects from the live FettleApp.

use crate::adapter::*;
use crate::fix6::*;
use crate::HarnessReport;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) fn f8_harness(settings: PathBuf, w: f32, h: f32) -> AppHarness {
    f8_harness_open(None, settings, w, h)
}

pub(crate) fn f8_harness_open(open_path: Option<PathBuf>, settings: PathBuf, w: f32, h: f32) -> AppHarness {
    egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(move |_cc| {
            fettle_app::FettleApp::with_options(fettle_app::AppOptions {
                open_path: open_path.clone(),
                settings_path: Some(settings.clone()),
                ..Default::default()
            })
        })
}

pub(crate) fn f8_node_rect(h: &AppHarness, label: &str) -> Option<egui::Rect> {
    h.query_all_by_label(label).next().map(|n| n.rect())
}

pub(crate) fn f8_button_rect(h: &AppHarness, label: &str) -> Option<(egui::Rect, bool, String)> {
    let mut best: Option<(egui::Rect, bool, String)> = None;
    for n in h.query_all_by_label(label) {
        let an = n.accesskit_node();
        let role = format!("{:?}", an.role());
        let disabled = an.is_disabled();
        let r = n.rect();
        if role.contains("Button") || role.contains("Toggle") || role.contains("Radio") {
            return Some((r, disabled, role));
        }
        if best.is_none() {
            best = Some((r, disabled, role));
        }
    }
    best
}

/// Button lookup scoped to a modal frame so toolbar controls with the same
/// label (e.g. Export) cannot shadow the dialog's footer action.
pub(crate) fn f8_button_rect_in(h: &AppHarness, label: &str, area: egui::Rect) -> Option<(egui::Rect, bool, String)> {
    let mut fallback: Option<(egui::Rect, bool, String)> = None;
    for n in h.query_all_by_label(label) {
        let rc = n.rect();
        if !area.expand(2.0).contains(rc.center()) { continue; }
        let an = n.accesskit_node();
        let role = format!("{:?}", an.role());
        let disabled = an.is_disabled();
        if role.contains("Button") || role.contains("Toggle") || role.contains("Radio") {
            return Some((rc, disabled, role));
        }
        if fallback.is_none() { fallback = Some((rc, disabled, role)); }
    }
    fallback
}

/// Recursively collect painted text (string, rect) and large rect shapes.
fn f8_collect(shapes: &[egui::epaint::ClippedShape],
              texts: &mut Vec<(String, egui::Rect)>,
              rects: &mut Vec<egui::Rect>) {
    fn walk(s: &egui::epaint::Shape,
            texts: &mut Vec<(String, egui::Rect)>,
            rects: &mut Vec<egui::Rect>) {
        match s {
            egui::epaint::Shape::Text(t) => {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                texts.push((t.galley.text().to_string(), r));
            }
            egui::epaint::Shape::Rect(r) => rects.push(r.rect),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, texts, rects)),
            _ => {}
        }
    }
    for cs in shapes {
        walk(&cs.shape, texts, rects);
    }
}

pub(crate) fn f8_texts_rects(h: &AppHarness) -> (Vec<(String, egui::Rect)>, Vec<egui::Rect>) {
    let mut texts = Vec::new();
    let mut rects = Vec::new();
    f8_collect(&h.output().shapes, &mut texts, &mut rects);
    (texts, rects)
}

fn f8_has_visible(texts: &[(String, egui::Rect)], needle: &str) -> bool {
    texts.iter().any(|(t, _)| t.contains(needle))
}

fn f8_any_label_or_text(h: &AppHarness, texts: &[(String, egui::Rect)], needle: &str) -> bool {
    has_label(h, needle) || f8_has_visible(texts, needle)
}

pub(crate) fn f8_viewport(h: &AppHarness) -> egui::Rect {
    f8_node_rect(h, "Viewport").unwrap_or(egui::Rect::from_min_size(
        egui::pos2(240.0, 60.0), egui::vec2(h.ctx.content_rect().width() - 480.0, h.ctx.content_rect().height() - 90.0)))
}

// ---------------------------------------------------------------------------
// T1 / P0-1 — Objects panel width 240 px in empty and populated states.
// Method: left panel width is read from the AccessKit "Viewport" node's left
// edge (viewport begins exactly where the Objects panel ends). egui may round
// by 1 px, so the acceptance band is 240 ± 2 px.
// ---------------------------------------------------------------------------
pub fn panel_width(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix_panel_width");
    let mut h = f8_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    let empty_vp = f8_viewport(&h);
    let empty_w = empty_vp.left();
    // Populated: add a Box through the real Add menu (fallback to legacy toolbar button).
    let added = open_menu(&mut h, "Add", "Box") || click_enabled(&mut h, "Add Box");
    h.run();
    let pop_vp = f8_viewport(&h);
    let pop_w = pop_vp.left();
    let objs = h.state().scene().objects.len();
    let method = "AccessKit 'Viewport' node rect.left() = Objects panel width; 1280x800";
    chk(r, "f8_objects_panel_width_240_empty",
        (empty_w - 240.0).abs() <= 2.0,
        Some(json!({"method": method, "viewport_rect": [empty_vp.min.x, empty_vp.min.y, empty_vp.max.x, empty_vp.max.y],
                    "panel_width_px": empty_w, "expected": 240.0, "tolerance_px": 2.0})));
    chk(r, "f8_objects_panel_width_240_populated",
        added && objs >= 1 && (pop_w - 240.0).abs() <= 2.0,
        Some(json!({"method": method, "added": added, "objects": objs,
                    "viewport_rect": [pop_vp.min.x, pop_vp.min.y, pop_vp.max.x, pop_vp.max.y],
                    "panel_width_px": pop_w, "expected": 240.0, "tolerance_px": 2.0})));
    r.data = json!({
        "method": method, "empty_panel_width_px": empty_w, "populated_panel_width_px": pop_w,
        "empty_ok": (empty_w - 240.0).abs() <= 2.0,
        "populated_ok": added && objs >= 1 && (pop_w - 240.0).abs() <= 2.0
    });
}

// ---------------------------------------------------------------------------
// T3 / P0-3 — toolbar at 960x600: no second row; Export + Move|Rotate|Scale
// controls present and vertically aligned in the toolbar band.
// ---------------------------------------------------------------------------
pub fn toolbar_960(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix_toolbar_960");
    let mut h = f8_harness(dir.join("settings.json"), 960.0, 600.0);
    h.run();
    let labels = ["Import", "Export", "Move", "Rotate", "Scale"];
    let mut rects = serde_json::Map::new();
    let mut missing = Vec::new();
    let mut present: Vec<egui::Rect> = Vec::new();
    for label in labels {
        if let Some(rc) = f8_node_rect(&h, label) {
            rects.insert(label.to_string(), json!([rc.min.x, rc.min.y, rc.max.x, rc.max.y]));
            present.push(rc);
        } else {
            missing.push(label);
        }
    }
    let all_present = missing.is_empty() && present.len() == labels.len();
    let (mut min_top, mut max_bottom, mut min_c, mut max_c) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for rc in &present {
        min_top = min_top.min(rc.min.y);
        max_bottom = max_bottom.max(rc.max.y);
        let cy = rc.center().y;
        min_c = min_c.min(cy);
        max_c = max_c.max(cy);
    }
    // One 28-30 px toolbar row: vertical band <= 40 px and all centres aligned
    // within 8 px; toolbar sits below the menu bar and inside the top 100 px.
    let no_wrap = all_present && (max_bottom - min_top) <= 40.0
        && (max_c - min_c) <= 8.0 && min_top < 80.0 && max_bottom < 100.0;
    let vp = f8_viewport(&h);
    chk(r, "f8_toolbar_960_controls_present",
        all_present,
        Some(json!({"viewport": [960.0, 600.0], "labels": labels, "missing": missing,
                    "rects": rects, "method": "AccessKit exact label rects at 960x600"})));
    chk(r, "f8_toolbar_960_no_wrap_single_row",
        no_wrap,
        Some(json!({"all_present": all_present, "min_top": min_top, "max_bottom": max_bottom,
                    "band_height_px": max_bottom - min_top, "max_center_delta_px": max_c - min_c,
                    "limit_band_px": 40.0, "limit_center_delta_px": 8.0,
                    "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                    "rects": rects})));
    r.data = json!({"labels": labels, "missing": missing, "rects": rects,
                    "band_height_px": if all_present { Some(max_bottom - min_top) } else { None },
                    "no_wrap": no_wrap});
}

// ---------------------------------------------------------------------------
// T2 / P0-2 — first-run onboarding card copy and placement.
// ---------------------------------------------------------------------------
pub fn onboarding_card(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix_onboarding_card");
    let mut h = f8_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    let (texts, _) = f8_texts_rects(&h);
    let vp = f8_viewport(&h);
    let required = ["Fettle", "Start a model", "Import a model or drop a file here", "Import a model…",
                    "Add primitive", "STL · OBJ · PLY · 3MF · .fettle"];
    let mut found = serde_json::Map::new();
    for s in required {
        let ok = f8_any_label_or_text(&h, &texts, s);
        found.insert(s.to_string(), json!(ok));
    }
    let chips = ["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"];
    let mut chip_found = serde_json::Map::new();
    for s in chips {
        let ok = has_label(&h, s) || f8_has_visible(&texts, s);
        chip_found.insert(s.to_string(), json!(ok));
    }
    let duplicate = f8_has_visible(&texts, "File ▸ Import…")
        || f8_has_visible(&texts, "Drag a model here")
        || f8_has_visible(&texts, "or add a primitive:");
    let title_rect = texts.iter().find(|(t, _)| t.contains("Start a model")).map(|(_, r)| *r);
    let centered = title_rect.map(|rc| {
        (rc.center().x - vp.center().x).abs() <= vp.width() * 0.12
            && rc.center().y > vp.min.y && rc.center().y < vp.max.y
    }).unwrap_or(false);
    let copy_ok = required.iter().all(|s| found.get(*s).and_then(|v| v.as_bool()).unwrap_or(false));
    let chips_ok = chips.iter().all(|s| chip_found.get(*s).and_then(|v| v.as_bool()).unwrap_or(false));
    chk(r, "f8_onboarding_card_copy_complete",
        copy_ok && chips_ok && !duplicate,
        Some(json!({"required": found, "primitive_chips": chip_found,
                    "duplicate_file_import_line_painted": duplicate,
                    "painted_text_sample": texts.iter().map(|(t, _)| t.clone()).take(30).collect::<Vec<_>>()})));
    chk(r, "f8_onboarding_card_centred_in_viewport",
        centered,
        Some(json!({"title_rect": title_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                    "center_tolerance_px": vp.width() * 0.12})));
    r.data = json!({"required": found, "chips": chip_found, "duplicate": duplicate,
                    "title_rect": title_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "centered": centered});
}

// ---------------------------------------------------------------------------
// T4 / P0-4 / P1-10 — busy progress card: percent number + real enabled Cancel
// control located in the viewport top-centre; cancel yields pinned copy.
// Uses the same 750k-tri runtime bumpy fixture as simplify_cancel but keeps
// that existing case untouched. Card placement is measured from the painted
// "Simplifying…" text rect and the AccessKit Cancel button rect.
// ---------------------------------------------------------------------------
pub fn busy_card(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix_busy_card");
    let n = 250usize;
    let want = 12 * n * n;
    let Some(bpath) = f6_bumpy_fixture(&dir, n) else {
        chk(r, "f8_busy_card_fixture", false, Some(json!({"n": n, "want_tris": want})));
        return;
    };
    let Some((mut h, tris_before, _, _, _)) = f6_import_fixture_path(&dir, &bpath, want) else {
        chk(r, "f8_busy_card_fixture", false, Some(json!({"n": n, "want_tris": want})));
        return;
    };
    let digest0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    if !f6_open_simplify(&mut h) {
        chk(r, "f8_busy_card_dialog_opens", false, Some(json!({"dialog": format!("{:?}", h.state().dialog)})));
        return;
    }
    let clicked = click_enabled(&mut h, "Simplify");
    if !clicked {
        chk(r, "f8_busy_card_clicked", false, None);
        return;
    }
    h.step();
    let vp = f8_viewport(&h);
    let mut progress_text: Option<String> = None;
    let mut cancel_info: Option<(egui::Rect, bool, String)> = None;
    let mut busy_samples: Vec<String> = Vec::new();
    let mut steps = 0usize;
    let mut max_step_ms: f64 = 0.0;
    let mut progress_rect: Option<egui::Rect> = None;
    let t_wait = Instant::now();
    while t_wait.elapsed().as_secs_f64() < 25.0 {
        let ts = Instant::now();
        h.step();
        let ms = ts.elapsed().as_secs_f64() * 1000.0;
        if ms > max_step_ms { max_step_ms = ms; }
        steps += 1;
        if let Some(p) = h.state().async_progress() {
            if busy_samples.last() != Some(&p) { busy_samples.push(p.clone()); }
            if f6_simplify_busy_matches(&p) { progress_text = Some(p); }
            let (texts, _) = f8_texts_rects(&h);
            if let Some((_, r)) = texts.iter().find(|(t, _)| t.contains("Simplifying…")) {
                progress_rect = Some(*r);
            }
            if let Some(c) = f8_button_rect(&h, "Cancel operation") {
                cancel_info = Some(c);
            }
            let pct_positive = progress_text.as_deref()
                .and_then(|s| s.strip_prefix("Simplifying… "))
                .and_then(|s| s.split('%').next())
                .and_then(|s| s.parse::<u32>().ok())
                .map(|p| p > 0).unwrap_or(false);
            if pct_positive && cancel_info.is_some() && progress_rect.is_some() { break; }
            if !h.state().is_busy() { break; }
            std::thread::sleep(Duration::from_millis(2));
        } else if !h.state().is_busy() {
            break;
        }
    }
    let in_vp_upper = |rc: egui::Rect| -> bool {
        vp.contains(rc.center()) && rc.center().y < vp.center().y
            && (rc.center().x - vp.center().x).abs() <= vp.width() * 0.35
    };
    let cancel_ok = cancel_info.as_ref().map(|(rc, disabled, role)| {
        in_vp_upper(*rc) && rc.height() >= 30.0 && !*disabled && role.contains("Button")
    }).unwrap_or(false);
    let progress_ok = progress_text.as_deref().map(f6_simplify_busy_matches).unwrap_or(false)
        && progress_rect.map(in_vp_upper).unwrap_or(false);
    chk(r, "f8_busy_card_percent_number_in_viewport_top_centre",
        progress_ok,
        Some(json!({"progress_text": progress_text, "view_progress_rect": progress_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                    "busy_samples_first_last": [busy_samples.first(), busy_samples.last()],
                    "steps_during": steps, "max_step_ms": max_step_ms,
                    "method": "painted 'Simplifying…' text rect + AccessKit Cancel rect inside viewport upper half, centre ±35% width"})));
    chk(r, "f8_busy_card_real_enabled_cancel_control_32px",
        cancel_info.as_ref().map(|(rc, disabled, role)| {
            cancel_ok && rc.height() >= 30.0 && !*disabled && role.contains("Button")
        }).unwrap_or(false) && cancel_info.is_some(),
        Some(json!({"cancel_button_rect": cancel_info.as_ref().map(|(rc, _, _)| [rc.min.x, rc.min.y, rc.max.x, rc.max.y]),
                    "cancel_height_px": cancel_info.as_ref().map(|(rc, _, _)| rc.height()),
                    "cancel_disabled": cancel_info.as_ref().map(|(_, d, _)| *d),
                    "cancel_role": cancel_info.as_ref().map(|(_, _, role)| role.clone()),
                    "threshold_height_px": 30.0,
                    "in_viewport_upper_centre": cancel_info.as_ref().map(|(rc, _, _)| in_vp_upper(*rc)).unwrap_or(false)})));

    // Click the card Cancel control and verify the pinned outcome copy + scene unchanged.
    let t_cancel = Instant::now();
    let cancel_clicked = if cancel_info.is_some() {
        if let Some(nd) = enabled_node(&h, "Cancel operation") { nd.click(); true } else { click_enabled(&mut h, "Cancel operation") }
    } else { false };
    h.step();
    let mut cancel_steps = 1usize;
    while h.state().is_busy() && t_cancel.elapsed().as_secs_f64() < 5.0 {
        h.step();
        cancel_steps += 1;
        std::thread::sleep(Duration::from_millis(1));
    }
    h.step();
    let cancel_latency_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;
    let status = h.state().status_message().to_string();
    let tris_after = f6_scene_tris(&h);
    let digest_after = h.state().scene_digest();
    let undo_after = h.state().engine().undo_depth();
    chk(r, "f8_busy_card_cancel_pinned_copy_scene_unchanged",
        cancel_clicked && !h.state().is_busy()
            && status == "Cancelled. Scene unchanged."
            && tris_after == tris_before && digest_after == digest0 && undo_after == undo0,
        Some(json!({"cancel_clicked": cancel_clicked, "cancel_latency_ms": cancel_latency_ms,
                    "cancel_steps": cancel_steps, "status": status,
                    "expected_status": "Cancelled. Scene unchanged.",
                    "tris_before": tris_before, "tris_after": tris_after,
                    "digest_unchanged": digest_after == digest0,
                    "undo_before": undo0, "undo_after": undo_after})));
    r.data = json!({"progress_text": progress_text, "progress_rect": progress_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "cancel_rect": cancel_info.as_ref().map(|(rc, _, _)| [rc.min.x, rc.min.y, rc.max.x, rc.max.y]),
                    "steps_during": steps, "max_step_ms": max_step_ms,
                    "status": status, "cancel_latency_ms": cancel_latency_ms});
}

// ---------------------------------------------------------------------------
// T8 / P1-5 / P1-8 (written in R1; expected to fail until T8 lands) —
// dialog shell: width 480–560 px, primary action right-most in footer, Esc
// closes. Measured on the Export dialog (two actions: Export primary, Cancel
// secondary) opened from the real File menu on boxcyl.fettle.
// ---------------------------------------------------------------------------
pub fn dialog_shell(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix_dialog_shell");
    let fixture = repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle");
    let mut h = f8_harness_open(
        if fixture.is_file() { Some(fixture.clone()) } else { None },
        dir.join("settings.json"),
        1280.0,
        800.0,
    );
    h.run();
    let opened = open_menu(&mut h, "File", "Export…") || click_enabled(&mut h, "Export…");
    h.run();
    let dialog_after_open = format!("{:?}", h.state().dialog);
    let (texts, rects) = f8_texts_rects(&h);
    // Modal frame is the largest painted Rect shape containing the screen centre
    // within the dialog width class (300..700 px; excludes full-width chrome).
    let screen_center = h.ctx.content_rect().center();
    let frame = rects.into_iter()
        .filter(|r| r.width() >= 300.0 && r.width() <= 700.0 && r.height() >= 80.0 && r.contains(screen_center))
        .max_by(|a, b| (a.width() * a.height()).partial_cmp(&(b.width() * b.height())).unwrap_or(std::cmp::Ordering::Equal));
    // Scope footer lookups to the painted modal frame (toolbar also has an
    // Export button at y~40; the dialog lives inside `frame`).
    let export_btn = frame.and_then(|fr| f8_button_rect_in(&h, "Export", fr));
    let cancel_btn = frame.and_then(|fr| f8_button_rect_in(&h, "Cancel", fr));
    let primary_rightmost = match (export_btn.as_ref(), cancel_btn.as_ref()) {
        (Some((pe, _, _)), Some((pc, _, _))) => {
            pe.left() > pc.right() - 0.5 && (pe.center().y - pc.center().y).abs() <= 10.0
        }
        _ => false,
    };
    let width_ok = frame.map(|r| r.width() >= 480.0 && r.width() <= 560.0).unwrap_or(false);
    chk(r, "f8_dialog_shell_width_480_560",
        opened && width_ok,
        Some(json!({"opened": opened, "dialog": dialog_after_open,
                    "method": "largest painted modal RectShape containing screen centre (300..700 px pre-filter)",
                    "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "frame_width_px": frame.map(|r| r.width()),
                    "expected_min": 480.0, "expected_max": 560.0,
                    "painted_text_count": texts.len()})));
    chk(r, "f8_dialog_shell_primary_rightmost_footer",
        opened && primary_rightmost,
        Some(json!({"export_rect": export_btn.as_ref().map(|(r, d, role)| json!({"rect": [r.min.x, r.min.y, r.max.x, r.max.y], "disabled": *d, "role": role})),
                    "cancel_rect": cancel_btn.as_ref().map(|(r, d, role)| json!({"rect": [r.min.x, r.min.y, r.max.x, r.max.y], "disabled": *d, "role": role})),
                    "primary_right_of_secondary": primary_rightmost,
                    "same_row_tolerance_px": 10.0})));
    // Escape closes the dialog.
    h.key_press(egui::Key::Escape);
    h.run();
    let esc_closed = matches!(h.state().dialog, None);
    chk(r, "f8_dialog_shell_escape_closes",
        opened && esc_closed,
        Some(json!({"opened": opened, "dialog_after_escape": format!("{:?}", h.state().dialog),
                    "escape_closed": esc_closed})));
    r.data = json!({"opened": opened, "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "frame_width_px": frame.map(|r| r.width()), "width_ok": width_ok,
                    "primary_rightmost": primary_rightmost, "escape_closed": esc_closed,
                    "export_rect": export_btn.as_ref().map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "cancel_rect": cancel_btn.as_ref().map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y])});
}
