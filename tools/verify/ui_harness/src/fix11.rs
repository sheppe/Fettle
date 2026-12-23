//! UI-1 R5 — final checks: R3-1-PROPS persistence, T8-D1 shrink-wrap,
//! T7-D1 hint layout, UI-T9 selection feedback/gizmo, UI-T10 Simplify dialog.

use crate::adapter::*;
use crate::fix6::*;
use crate::fix8::*;
use crate::fix10::*;
use crate::HarnessReport;
use egui::epaint::Shape;
use egui::{Color32, Pos2, Stroke};
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, FettleApp, GizmoMode};
use serde_json::json;
use std::path::{Path, PathBuf};

fn f11_dir(out_dir: &Path, name: &str) -> PathBuf {
    let d = out_dir.join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn f11_harness(settings: PathBuf, w: f32, h: f32) -> AppHarness {
    f10_harness(Vec::new(), None, settings, w, h)
}

fn f11_shapes(h: &AppHarness) -> Vec<Shape> {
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

fn f11_stroke_matches(s: &Stroke, c: Color32, w: f32, w_tol: f32) -> bool {
    s.color == c && (s.width - w).abs() <= w_tol
}

fn f11_text_at(h: &AppHarness, needle: &str) -> Option<egui::Rect> {
    let (t, _) = f8_texts_rects(h);
    f10_exact_text_rect(&t, needle)
}

/// Fill text entry field whose visible label may duplicate another node; pick
/// the tallest matching node (the 32 px input) and commit with Enter.
fn f11_fill_enter_field(h: &mut AppHarness, label: &str, text: &str) -> bool {
    let node = h.query_all_by_label(label).max_by(|a, b| {
        a.rect().height().partial_cmp(&b.rect().height()).unwrap_or(std::cmp::Ordering::Equal)
    });
    let Some(nd) = node else { return false; };
    nd.click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    let n2 = h.query_all_by_label(label).max_by(|a, b| {
        a.rect().height().partial_cmp(&b.rect().height()).unwrap_or(std::cmp::Ordering::Equal)
    });
    if let Some(nd) = n2 { nd.type_text(text); } else { return false; }
    h.step();
    h.key_press(egui::Key::Enter);
    h.run();
    true
}

fn f11_fill_no_enter(h: &mut AppHarness, label: &str, text: &str) -> Option<egui::Rect> {
    let node = h.query_all_by_label(label).max_by(|a, b| {
        a.rect().height().partial_cmp(&b.rect().height()).unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let fr = node.rect();
    node.click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    let n2 = h.query_all_by_label(label).max_by(|a, b| {
        a.rect().height().partial_cmp(&b.rect().height()).unwrap_or(std::cmp::Ordering::Equal)
    })?;
    n2.type_text(text);
    h.run();
    Some(fr)
}

fn f11_field_text(h: &AppHarness, field: egui::Rect) -> Option<String> {
    let (t, _) = f8_texts_rects(h);
    t.iter().filter(|(_, r)| field.expand(3.0).contains(r.center()) && !r.width().is_nan())
        .map(|(s, _)| s.trim().to_string())
        .find(|s| !s.is_empty() && s.chars().any(|c| c.is_ascii_digit()))
}

// ---------------------------------------------------------------------------
// R3-1-PROPS — invalid Transform field latches inline error + red 1.5 px
// stroke across frames; clears on valid commit.
// ---------------------------------------------------------------------------
pub fn r3_props_persist(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f11_dir(out_dir, "ui_fix_r3_props");
    let mut h = f11_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    add_primitive(&mut h, "Add Box");
    h.run();
    let sorted = fill_field(&mut h, "Position X (mm)", "s");
    h.key_press(egui::Key::Enter);
    let msg = "Position X (mm) must be a number.";
    let mut frames = Vec::new();
    let mut all_ok = sorted;
    for i in 0..4 {
        h.step();
        let (tt, _) = f8_texts_rects(&h);
        let field = f8_node_rect(&h, "Position X (mm)");
        let inline = field.and_then(|f| {
            tt.iter().filter(|(t, _)| t.contains(msg)).map(|(_, r)| *r)
                .find(|r| r.min.x >= 1000.0 && r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 48.0)
        });
        let red = field.and_then(|f| f10_error_stroke_on(&h, f));
        let ok = inline.is_some() && red.is_some();
        all_ok &= ok;
        frames.push(json!({"frame": i, "inline_rect": inline.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                           "red_stroke": red, "ok": ok}));
    }
    // Stable after h.run() (many frames) as well.
    h.run();
    let field_stable = f8_node_rect(&h, "Position X (mm)");
    let red_stable = field_stable.and_then(|f| f10_error_stroke_on(&h, f));
    let (ts, _) = f8_texts_rects(&h);
    let inline_stable = field_stable.and_then(|f| {
        ts.iter().filter(|(t, _)| t.contains(msg)).map(|(_, r)| *r)
            .find(|r| r.min.x >= 1000.0 && r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 48.0)
    });
    // Valid commit clears.
    let valid = fill_enter(&mut h, "Position X (mm)", "12");
    h.run();
    let (tv, _) = f8_texts_rects(&h);
    let msg_after = tv.iter().any(|(t, _)| t.contains(msg)) || has_label_contains(&h, msg);
    let field_valid = f8_node_rect(&h, "Position X (mm)");
    let red_after = field_valid.and_then(|f| f10_error_stroke_on(&h, f));
    let cx = h.state().scene().objects[0].world_bbox().center().x;
    chk(r, "f11_r3_1_props_inline_error_persists_across_frames_and_clears_on_valid",
        all_ok && red_stable.is_some() && inline_stable.is_some() && valid
            && !msg_after && red_after.is_none() && (cx - 12.0).abs() <= 1e-4,
        Some(json!({"typed": sorted, "message": msg, "frames": frames,
                    "stable_after_run": {"red_stroke": red_stable,
                                          "inline_rect": inline_stable.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y])},
                    "valid_enter": valid, "message_after_valid": msg_after,
                    "red_after_valid": red_after, "centre_x_after_valid": cx,
                    "frames_checked": 4, "min_persistence_frames": 4})));
}

// ---------------------------------------------------------------------------
// T8-D1 — shrink-wrap cards; tall dialogs still scroll with fixed footer.
// ---------------------------------------------------------------------------
pub fn t8_shrinkwrap(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f11_dir(out_dir, "ui_fix_t8_shrinkwrap");
    let mut rows = Vec::new();
    let mut all_ok = true;
    for name in ["Preferences", "About", "KeyboardShortcuts"] {
        let settings = dir.join(format!("settings_{name}.json"));
        let mut h = f11_harness(settings, 1280.0, 800.0);
        h.run();
        let opened = match name {
            "Preferences" => f10_open_preferences(&mut h),
            "About" => f10_open_help_dialog(&mut h, "About Fettle"),
            _ => f10_open_help_dialog(&mut h, "Keyboard shortcuts"),
        };
        let frame = f10_frame(&h);
        let close = frame.and_then(|fr| f8_button_rect_in(&h, "Close", fr));
        let gap = frame.zip(close.as_ref().map(|(r, _, _)| *r)).map(|(f, b)| f.max.y - b.max.y);
        let ok = opened && frame.is_some() && close.is_some() && gap.map(|g| g >= 0.0 && g <= 28.0).unwrap_or(false);
        all_ok &= ok;
        rows.push(json!({"dialog": name, "opened": opened,
                         "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                         "frame_height_px": frame.map(|r| r.height()),
                         "close_rect": close.as_ref().map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y]),
                         "bottom_gap_below_footer_px": gap, "max_gap_px": 28.0, "ok": ok}));
    }
    chk(r, "f11_t8_d1_shrinkwrap_bottom_hugs_footer_three_dialogs", all_ok, Some(json!(rows)));

    // Tall dialog at 960x600: Keyboard shortcuts must scroll while footer stays fixed.
    let mut hs = f11_harness(dir.join("settings_shortcuts_480.json"), 960.0, 480.0);
    hs.run();
    let opened = f10_open_help_dialog(&mut hs, "Keyboard shortcuts");
    let frame = f10_frame(&hs);
    let close_before = frame.and_then(|fr| f8_button_rect_in(&hs, "Close", fr));
    let row_text = "Trigger the primary dialog button";
    let row_before = f11_text_at(&hs, row_text);
    let body_bottom = close_before.as_ref().map(|(r, _, _)| r.min.y);
    let mut trace = Vec::new();
    let mut row_after = row_before;
    for i in 0..10 {
        if let Some(fr) = frame {
            hs.input_mut().events.push(egui::Event::PointerMoved(fr.center()));
            hs.step();
            hs.input_mut().events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, -4.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
            hs.step();
            hs.run();
        }
        row_after = f11_text_at(&hs, row_text);
        trace.push(json!({"step": i, "row_rect": row_after.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                          "visible_above_footer": row_after.zip(body_bottom).map(|(r, b)| r.max.y <= b + 1.0 && r.min.y >= fr_top(frame)).unwrap_or(false)}));
        if row_after.zip(body_bottom).map(|(r, b)| r.max.y <= b + 1.0 && r.min.y >= fr_top(frame)).unwrap_or(false) {
            break;
        }
    }
    let close_after = f10_frame(&hs).and_then(|fr| f8_button_rect_in(&hs, "Close", fr));
    let close_fixed = close_before.as_ref().map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y])
        == close_after.map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y]);
    let row_visible_after = row_after.zip(body_bottom)
        .map(|(r, b)| r.max.y <= b + 1.0 && r.min.y >= fr_top(frame)).unwrap_or(false);
    chk(r, "f11_t8_d1_tall_dialog_scrolls_with_fixed_footer",
        opened && frame.is_some() && close_before.is_some() && close_fixed && row_visible_after,
        Some(json!({"opened": opened, "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "frame_height_px": frame.map(|r| r.height()),
                    "close_rect": close_before.as_ref().map(|(r, _, _)| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "close_fixed": close_fixed, "row_text": row_text,
                    "row_before": row_before.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "row_after": row_after.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "row_visible_above_footer": row_visible_after, "scroll_trace": trace})));
}

fn fr_top(frame: Option<egui::Rect>) -> f32 { frame.map(|r| r.min.y).unwrap_or(0.0) }

// ---------------------------------------------------------------------------
// T7-D1 — nav hint separated from legend/scale stack at 1280 and 960.
// ---------------------------------------------------------------------------
pub fn t7_hint_layout(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f11_dir(out_dir, "ui_fix_t7_hint_layout");
    let legend_text = "Bed 200 × 200 mm · Grid 10 mm";
    let hint_text = "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.";
    for (w, hgt) in [(1280.0f32, 800.0f32), (960.0f32, 600.0f32)] {
        let tag = format!("{}x{}", w as u32, hgt as u32);
        let mut h = f11_harness(dir.join(format!("settings_{tag}.json")), w, hgt);
        h.run();
        let vp = f8_viewport(&h);
        let (t, rects) = f8_texts_rects(&h);
        let legend = f8_node_rect(&h, legend_text).or_else(|| f10_exact_text_rect(&t, legend_text));
        let scale = f8_node_rect(&h, "50 mm").or_else(|| f10_exact_text_rect(&t, "50 mm"));
        let bar = rects.iter().copied().find(|r| {
            r.width() >= 31.0 && r.width() <= 161.0 && (r.height() - 4.0).abs() <= 1.5
                && r.min.x >= vp.min.x + 8.0 && r.min.x <= vp.min.x + 40.0 && r.min.y >= vp.center().y
        });
        let stack = match (legend, scale, bar) {
            (Some(a), Some(b), Some(c)) => Some(a.union(b).union(c)),
            _ => None,
        };
        let hint = f10_exact_text_rect(&t, hint_text);
        let dismiss = f8_button_rect(&h, "Dismiss navigation hint").map(|(r, _, _)| r);
        let content_pill = hint.zip(dismiss).map(|(a, b)| a.union(b));
        // Prefer the painted pill background rect (includes icon/padding) so
        // centring is measured on the actual card, not just text+button bbox.
        let pill_bg = hint.and_then(|hr| rects.iter().copied()
            .filter(|r| r.contains(hr.center()) && r.width() >= 250.0 && r.width() <= 460.0
                && r.height() >= 28.0 && r.height() <= 46.0 && r.min.y >= vp.center().y)
            .max_by(|a, b| (a.width() * a.height()).partial_cmp(&(b.width() * b.height())).unwrap_or(std::cmp::Ordering::Equal)));
        let pill = pill_bg.or(content_pill);
        let (ok, gap, extra) = match (stack, pill) {
            (Some(st), Some(hb)) if w == 1280.0 => {
                let gap = hb.min.x - st.max.x;
                let free_l = st.max.x;
                let free_r = vp.max.x - 12.0;
                let free_c = (free_l + free_r) * 0.5;
                let centre_err = (hb.center().x - free_c).abs();
                (gap >= 8.0 && centre_err <= 15.0 && !hb.intersects(st),
                 Some(gap), json!({"free_span": [free_l, free_r], "hint_center_x": hb.center().x,
                                   "free_center_x": free_c, "centre_err_px": centre_err}))
            }
            (Some(st), Some(hb)) => {
                let gap = st.min.y - hb.max.y;
                (gap >= 8.0 && hb.max.y <= st.min.y && !hb.intersects(st), Some(gap),
                 json!({"expected": "hint stacked ~12 px above legend/scale stack"}))
            }
            _ => (false, None, json!({})),
        };
        chk(r, &format!("f11_t7_d1_hint_separated_from_legend_scale_{tag}"), ok,
            Some(json!({"legend_rect": legend.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "scale_rect": scale.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "bar_rect": bar.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "stack_rect": stack.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "hint_text_rect": hint.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "dismiss_rect": dismiss.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "hint_pill_rect": pill.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "gap_px": gap, "min_gap_px": 8.0, "extra": extra,
                        "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y]})));
    }
}

// ---------------------------------------------------------------------------
// UI-T9 — selection chip, rows, rim/hover paint probe, gizmo geometry.
// ---------------------------------------------------------------------------
pub fn t9_selection(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f11_dir(out_dir, "ui_fix_t9_selection");
    let accent = Color32::from_rgb(0x2f, 0xb6, 0xa8);
    let soft = Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 41);
    let axis = [Color32::from_rgb(0xe5, 0x53, 0x4b), Color32::from_rgb(0x57, 0xb8, 0x5c), Color32::from_rgb(0x4a, 0x8f, 0xe7)];
    let hover = Color32::from_rgba_unmultiplied(0xe7, 0xea, 0xf0, 153);
    let old_orange = Color32::from_rgb(0xff, 0x8f, 0x1f);

    let mut h = f11_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    add_primitive(&mut h, "Add Box");
    h.run();
    let vp = f8_viewport(&h);
    let (t, _) = f8_texts_rects(&h);
    let chip_text = "Box 1 — selected · primary · 20 × 20 × 20 mm";
    let chip = f10_exact_text_rect(&t, chip_text);
    let chip_top_left = chip.map(|r| {
        r.min.x >= vp.min.x + 12.0 && r.min.x <= vp.min.x + 64.0
            && r.min.y >= vp.min.y + 12.0 && r.min.y <= vp.min.y + 52.0
    }).unwrap_or(false);
    // Old bottom-left unlabeled bbox text must be gone.
    let bl_candidates: Vec<String> = t.iter().filter(|(s, r)| {
        !s.contains("Bed") && !s.contains("Navigate")
            && (s.trim() == "20 × 20 × 20 mm" || (!s.contains("selected") && s.contains("20 × 20 × 20 mm")))
            && r.min.x >= vp.min.x && r.max.x <= vp.max.x
            && r.min.y > vp.center().y && r.max.y <= vp.max.y
    }).map(|(s, r)| format!("{s} @ {:?}", [r.min.x, r.min.y, r.max.x, r.max.y])).collect();
    let old_bbox_bottom_left = !bl_candidates.is_empty();
    let shapes = f11_shapes(&h);
    let soft_row = shapes.iter().find_map(|s| match s {
        Shape::Rect(rs) if rs.fill == soft && (rs.rect.height() - 28.0).abs() <= 1.0
            && rs.rect.max.x <= 250.0 => Some(rs.rect),
        _ => None,
    });
    let accent_bar = shapes.iter().find_map(|s| match s {
        Shape::Rect(rs) if rs.fill == accent && (rs.rect.width() - 3.0).abs() <= 0.5
            && (rs.rect.height() - 28.0).abs() <= 1.0 && rs.rect.max.x <= 250.0 => Some(rs.rect),
        _ => None,
    });
    let primary_badge = has_label(&h, "primary") || t.iter().any(|(s, _)| s.trim() == "primary");
    let show_checkbox = f8_node_rect(&h, "Show Box 1");
    let row_28_ok = soft_row.is_some() && accent_bar.is_some();
    chk(r, "f11_t9_single_chip_copy_top_left_rows_28px_accent_bar",
        chip.is_some() && chip_top_left && !old_bbox_bottom_left && row_28_ok && primary_badge
            && show_checkbox.is_some(),
        Some(json!({"chip_text": chip_text, "chip_rect": chip.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "chip_top_left_inset_ok": chip_top_left,
                    "old_bottom_left_bbox_text_present": old_bbox_bottom_left,
                    "bottom_left_bbox_candidates": bl_candidates,
                    "selected_row_soft_bg_rect": soft_row.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "selected_row_height_px": soft_row.map(|r| r.height()),
                    "accent_bar_rect": accent_bar.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "accent_bar_width_px": accent_bar.map(|r| r.width()),
                    "primary_badge_present": primary_badge,
                    "show_checkbox_rect": show_checkbox.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y])})));

    // Selection paint-list probe: accent 2.5 px rim present, no old orange fill.
    let rim_found = shapes.iter().any(|s| match s {
        Shape::Path(p) => (p.stroke.width - 2.5).abs() <= 0.2
            && matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == accent),
        Shape::LineSegment { stroke, .. } => f11_stroke_matches(stroke, accent, 2.5, 0.2),
        _ => false,
    });
    let orange_found = shapes.iter().any(|s| match s {
        Shape::Rect(rs) => rs.fill == old_orange || rs.stroke.color == old_orange,
        Shape::Path(p) => p.fill == old_orange
            || matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == old_orange),
        Shape::LineSegment { stroke, .. } => stroke.color == old_orange,
        _ => false,
    });
    chk(r, "f11_t9_selection_rim_accent_2_5px_no_orange_fill_paint_probe",
        rim_found && !orange_found,
        Some(json!({"method": "egui paint-list probe: stroke/fill colour scan of real FettleApp output shapes (viewport GPU shader not pixel-read by kittest)",
                    "accent_2_5px_rim_stroke_present": rim_found,
                    "old_orange_rgb_255_143_31_present": orange_found,
                    "accent_rgb": [47, 182, 168], "orange_rgb": [255, 143, 31]})));

    // Hover outline (no selection): 1.5 px #E7EAF0 60%.
    h.key_press(egui::Key::Escape); h.run();
    let centre3 = h.state().scene().objects[0].world_bbox().center();
    if let Some(p) = h.state().camera.project(vp, [centre3.x as f32, centre3.y as f32, centre3.z as f32]) {
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step(); h.run();
    }
    let sh2 = f11_shapes(&h);
    let hover_found = sh2.iter().any(|s| match s {
        Shape::Path(p) => (p.stroke.width - 1.5).abs() <= 0.2
            && matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == hover),
        Shape::LineSegment { stroke, .. } => f11_stroke_matches(stroke, hover, 1.5, 0.2),
        _ => false,
    });
    chk(r, "f11_t9_hover_outline_1_5px_white_60pct", hover_found,
        Some(json!({"hover_stroke_present": hover_found, "expected_rgba": [231, 234, 240, 153], "width": 1.5})));

    // Multi-select chip copy + single format absent.
    let mut hm = f11_harness(dir.join("settings_multi.json"), 1280.0, 800.0);
    hm.run();
    add_primitive(&mut hm, "Add Box"); hm.run();
    add_primitive(&mut hm, "Add Cylinder"); hm.run();
    if let Some(n) = hm.query_all_by_label("Box 1").find(|n| n.rect().left() < 240.0) { n.click(); }
    hm.run();
    let mut ctrl_clicked = false;
    if let Some(n) = hm.query_all_by_label("Cylinder 1").find(|n| n.rect().left() < 240.0) {
        n.click_modifiers(egui::Modifiers::COMMAND); ctrl_clicked = true;
    }
    if ctrl_clicked { hm.run(); }
    let sel = hm.state().scene().selection.clone();
    let primary_name = sel.first().and_then(|id| hm.state().scene().object(*id)).map(|o| o.name.clone()).unwrap_or_default();
    let (tm, _) = f8_texts_rects(&hm);
    let multi_expected = format!("{} selected · primary: {} · 20 × 20 × 20 mm", sel.len(), primary_name);
    let multi_chip = f10_exact_text_rect(&tm, &multi_expected);
    let single_clause_present = tm.iter().any(|(s, _)| s.contains(" — selected · primary · "));
    chk(r, "f11_t9_multi_chip_copy",
        sel.len() == 2 && primary_name == "Box 1" && multi_chip.is_some() && !single_clause_present,
        Some(json!({"selection_len": sel.len(), "primary_name": primary_name,
                    "expected_chip": multi_expected, "chip_rect": multi_chip.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "single_format_present": single_clause_present,
                    "chip_texts": tm.iter().filter(|(s, _)| s.contains("selected")).map(|(s, r)| json!({"text": s, "rect": [r.min.x, r.min.y, r.max.x, r.max.y]})).collect::<Vec<_>>()})));

    // Gizmo geometry in a clean single-selection scene.
    let mut hg = f11_harness(dir.join("settings_gizmo.json"), 1280.0, 800.0);
    hg.run();
    add_primitive(&mut hg, "Add Box"); hg.run();
    let vpg = f8_viewport(&hg);
    let c3 = hg.state().scene().objects[0].world_bbox().center();
    let origin = hg.state().camera.project(vpg, [c3.x as f32, c3.y as f32, c3.z as f32]);
    let sh = f11_shapes(&hg);
    let mut shafts = Vec::new();
    let mut cones = Vec::new();
    for (i, col) in axis.iter().enumerate() {
        let shaft = sh.iter().find_map(|s| match s {
            Shape::LineSegment { points, stroke } if f11_stroke_matches(stroke, *col, 3.0, 0.2) => {
                let dmin = origin.map(|o| points[0].distance(o).min(points[1].distance(o))).unwrap_or(-1.0);
                let len = points[0].distance(points[1]);
                if dmin <= 3.5 && (len - 30.0).abs() <= 1.5 { Some((points[0], points[1], len)) } else { None }
            }
            _ => None,
        });
        let shaft_rect = shaft.map(|(a, b, l)| json!({"a": [a.x, a.y], "b": [b.x, b.y], "len": l}));
        let cone = sh.iter().find_map(|s| match s {
            Shape::Path(p) if p.closed && p.fill == *col && p.points.len() == 3 => {
                let o = origin?;
                let dists: Vec<f32> = p.points.iter().map(|q| q.distance(o)).collect();
                let maxd = dists.iter().cloned().fold(0.0f32, f32::max);
                let base: Vec<Pos2> = p.points.iter().copied().filter(|q| q.distance(o) < 35.0).collect();
                let base_w = if base.len() == 2 { base[0].distance(base[1]) } else { 0.0 };
                if (maxd - 44.0).abs() <= 1.5 && (base_w - 10.0).abs() <= 2.0 { Some((maxd, base_w)) } else { None }
            }
            _ => None,
        });
        let ax_name = ["X", "Y", "Z"][i];
        shafts.push(json!({"axis": ax_name, "shaft": shaft_rect,
                            "cone_tip_dist_px": cone.map(|c| c.0), "cone_base_width_px": cone.map(|c| c.1)}));
        if len_ok(&shaft) { } // keep shape helper local; evaluate below
        cones.push(cone.is_some());
    }
    let shafts_ok = shafts.iter().all(|s| !s["shaft"].is_null() && !s["cone_tip_dist_px"].is_null());
    let mut labels = Vec::new();
    for l in ["X", "Y", "Z"] {
        let found = sh.iter().filter_map(|s| match s {
            Shape::Text(ts) if ts.galley.text() == l => {
                let rect = ts.galley.rect.translate(ts.pos.to_vec2());
                let dist = origin.map(|o| rect.center().distance(o)).unwrap_or(0.0);
                if dist >= 35.0 && dist <= 76.0 { Some((rect, dist)) } else { None }
            }
            _ => None,
        }).next();
        let ok = found.map(|(r, d)| d >= 38.0 && d <= 72.0 && r.height() >= 10.0 && r.height() <= 18.0).unwrap_or(false);
        labels.push(json!({"letter": l, "rect": found.map(|(r, _)| [r.min.x, r.min.y, r.max.x, r.max.y]),
                           "dist_from_origin_px": found.map(|(_, d)| d), "height_px": found.map(|(r, _)| r.height()), "ok": ok}));
    }
    let translate_ok = shafts_ok && labels.iter().all(|v| v["ok"] == json!(true));
    chk(r, "f11_t9_gizmo_translate_44px_arrows_14x10_cones_3px_axis_shafts_xyz_labels",
        translate_ok,
        Some(json!({"axis_expect": {"X": [229, 83, 75], "Y": [87, 184, 92], "Z": [74, 143, 231]},
                    "expected_shaft_px": 30.0, "expected_cone_tip_px": 44.0, "expected_cone_base_width_px": 10.0,
                    "axes": shafts, "labels": labels, "all_axes_ok": shafts_ok})));

    // Scale mode: 10x10 axis cubes + 12 px centre handle (r=6, accent 2 px border).
    let scale_clicked = hg.query_all_by_label("Scale")
        .find(|n| format!("{:?}", n.accesskit_node().role()).contains("Button"))
        .map(|n| { n.click(); true }).unwrap_or(false);
    hg.run();
    let status_scale = hg.state().status_message().to_string();
    let shs = f11_shapes(&hg);
    let mut cube_counts = Vec::new();
    for col in axis {
        let n = shs.iter().filter(|s| match s {
            Shape::Rect(rs) => rs.fill == col && (rs.rect.width() - 10.0).abs() <= 1.1
                && (rs.rect.height() - 10.0).abs() <= 1.1,
            _ => false,
        }).count();
        cube_counts.push(n);
    }
    let centre_handle = shs.iter().any(|s| match s {
        Shape::Circle(c) => (c.radius - 6.0).abs() <= 0.5 && f11_stroke_matches(&c.stroke, accent, 2.0, 0.2),
        _ => false,
    });
    chk(r, "f11_t9_gizmo_scale_10px_cubes_12px_centre_handle",
        scale_clicked && hg.state().gizmo_mode() == GizmoMode::Scale
            && cube_counts.iter().all(|n| *n >= 1) && centre_handle,
        Some(json!({"scale_click": scale_clicked, "gizmo_mode": format!("{:?}", hg.state().gizmo_mode()),
                    "status": status_scale,
                    "cube_counts_10x10_axis_colors": cube_counts, "centre_circle_radius_6_accent_2px": centre_handle})));

    // Rotate mode: ring radius 58 px, 3 px axis-colour strokes.
    let rot_clicked = hg.query_all_by_label("Rotate")
        .find(|n| format!("{:?}", n.accesskit_node().role()).contains("Button"))
        .map(|n| { n.click(); true }).unwrap_or(false);
    hg.run();
    let status_rot = hg.state().status_message().to_string();
    let shr = f11_shapes(&hg);
    let mut ring_segs = 0usize;
    if let Some(o) = origin {
        for s in &shr {
            if let Shape::LineSegment { points, stroke } = s {
                if axis.iter().any(|c| f11_stroke_matches(stroke, *c, 3.0, 0.2)) {
                    let d0 = points[0].distance(o);
                    let d1 = points[1].distance(o);
                    if (d0 - 58.0).abs() <= 1.0 && (d1 - 58.0).abs() <= 1.0 { ring_segs += 1; }
                }
            }
        }
    }
    chk(r, "f11_t9_gizmo_rotate_ring_radius_58px_3px_axis_strokes",
        rot_clicked && hg.state().gizmo_mode() == GizmoMode::Rotate && ring_segs >= 24,
        Some(json!({"rotate_click": rot_clicked, "gizmo_mode": format!("{:?}", hg.state().gizmo_mode()),
                    "status": status_rot,
                    "ring_segments_at_radius_58_px": ring_segs,
                    "expected": "3 axis-colour arcs, 3 px stroke, radius 58 px"})));
    let _ = h.state().scene_digest();
    let _ = hm.state().scene_digest();
}

fn len_ok(shaft: &Option<(Pos2, Pos2, f32)>) -> bool { shaft.is_some() }

fn f11_slider_value(h: &AppHarness) -> Option<f64> {
    h.query_all_by_label("Ratio slider").next()
        .and_then(|n| n.accesskit_node().numeric_value())
}

// ---------------------------------------------------------------------------
// UI-T10 — Simplify two-tab dialog.
// ---------------------------------------------------------------------------
pub fn t10_simplify(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f11_dir(out_dir, "ui_fix_t10_simplify");
    let mut h = f11_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();
    let opened = f10_open_modify_dialog(&mut h, "Simplify…");
    let frame = f10_frame(&h);
    let (t, _) = f8_texts_rects(&h);
    let summary_ok = t.iter().any(|(s, _)| s.trim() == "Current: 12 triangles");
    let tabs_ok = f10_has(&h, &t, "Keep ratio") && f10_has(&h, &t, "Set target");
    let slider_rect = f8_node_rect(&h, "Ratio slider");
    let ratio_label_present = f10_has(&h, &t, "Ratio (%)");
    let target_absent_in_ratio = !f10_has(&h, &t, "Target triangles") && !has_label(&h, "Target triangles");
    let ratio_field = h.query_all_by_label("Ratio (%)")
        .find(|n| n.rect().height() >= 28.0 && frame.map(|f| f.contains(n.rect().center())).unwrap_or(true))
        .map(|n| n.rect());
    let val50 = ratio_field.and_then(|f| f11_field_text(&h, f));
    let default50 = val50.as_deref().map(|s| s.trim() == "50").unwrap_or(false);
    let footer = frame.map(|fr| {
        let c = f8_button_rect_in(&h, "Cancel", fr);
        let s = f8_button_rect_in(&h, "Simplify", fr);
        c.zip(s).map(|(c, s)| s.0.left() >= c.0.right() && (s.0.center().y - c.0.center().y).abs() <= 10.0).unwrap_or(false)
    }).unwrap_or(false);
    chk(r, "f11_t10_ratio_tab_default_controls_and_footer",
        opened && summary_ok && tabs_ok && slider_rect.is_some() && ratio_label_present
            && ratio_field.is_some() && default50 && target_absent_in_ratio && footer,
        Some(json!({"opened": opened, "summary_ok": summary_ok, "tabs": tabs_ok,
                    "ratio_label": ratio_label_present, "ratio_slider_rect": slider_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "ratio_field_rect": ratio_field.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "ratio_field_value": val50, "default_50": default50,
                    "target_controls_absent": target_absent_in_ratio,
                    "footer_cancel_left_simplify_right": footer,
                    "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y])})));

    // Two-way binding: click slider at 75% -> field updates; type 25 -> thumb moves.
    let mut field_from_slider: Option<String> = None;
    let mut thumb_frac_type: Option<f32> = None;
    let mut field_after_type: Option<String> = None;
    if let (Some(sr), Some(fld)) = (slider_rect, ratio_field) {
        let click75 = egui::pos2(sr.left() + sr.width() * 0.75, sr.center().y);
        h.input_mut().events.push(egui::Event::PointerMoved(click75));
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton { pos: click75, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton { pos: click75, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE });
        h.step();
        h.run();
        field_from_slider = f11_field_text(&h, fld);
        // Type 25 into the field (no Enter; Enter would submit).
        let f2 = f11_fill_no_enter(&mut h, "Ratio (%)", "25");
        if let Some(ff) = f2 {
            field_after_type = f11_field_text(&h, ff);
            let sh = f11_shapes(&h);
            let accent = Color32::from_rgb(0x2f, 0xb6, 0xa8);
            let thumb = sh.iter().filter_map(|s| match s {
                Shape::Rect(rs) if rs.fill == accent && sr.expand(4.0).contains(rs.rect.center()) => Some(rs.rect.center()),
                Shape::Circle(c) if c.fill == accent && sr.expand(4.0).contains(c.center) => Some(c.center),
                _ => None,
            }).next();
            if let Some(c) = thumb {
                let frac = ((c.x - sr.left()) / sr.width()).clamp(0.0, 1.0);
                thumb_frac_type = Some(frac);
            }
            if thumb_frac_type.is_none() {
                if let Some(v) = f11_slider_value(&h) {
                    thumb_frac_type = Some(((v - 1.0) / 98.0) as f32);
                }
            }
        }
    }
    let slider_val = field_from_slider.as_deref().and_then(|s| s.parse::<f32>().ok());
    let type_val = field_after_type.as_deref().and_then(|s| s.parse::<f32>().ok());
    let two_way_ok = slider_val.map(|v| v >= 55.0 && v <= 95.0 && (v - 50.0).abs() > 5.0).unwrap_or(false)
        && type_val.map(|v| (v - 25.0).abs() <= 0.5).unwrap_or(false)
        && thumb_frac_type.map(|f| (f - (24.0 / 98.0)).abs() <= 0.12).unwrap_or(false);
    chk(r, "f11_t10_two_way_slider_field_binding",
        two_way_ok,
        Some(json!({"slider_track_click_75pct_field_value": field_from_slider,
                    "field_typed_25_value": field_after_type,
                    "slider_thumb_fraction_after_25": thumb_frac_type,
                    "expected_thumb_fraction": 24.0 / 98.0, "tolerance": 0.12,
                    "slider_rect": slider_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y])})));

    // Set target tab: only target controls; default target = 6 for 12 tris.
    let tab_clicked = f10_click(&mut h, "Set target");
    let (tt, _) = f8_texts_rects(&h);
    let target_field = h.query_all_by_label("Target triangles")
        .find(|n| n.rect().height() >= 28.0)
        .map(|n| n.rect());
    let target_val = target_field.and_then(|f| f11_field_text(&h, f));
    let ratio_absent = !f10_has(&h, &tt, "Ratio (%)") && !has_label(&h, "Ratio slider");
    let helper_ok = tt.iter().any(|(s, _)| s.trim() == "≈ 50% of current");
    let preview_ok = tt.iter().any(|(s, _)| s.trim() == "12 → 6 triangles");
    chk(r, "f11_t10_set_target_tab_active_controls_only",
        tab_clicked && target_field.is_some() && target_val.as_deref().map(|s| s.trim() == "6").unwrap_or(false)
            && ratio_absent && helper_ok && preview_ok,
        Some(json!({"tab_clicked": tab_clicked,
                    "target_field_rect": target_field.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "target_field_value": target_val, "expected_default": 6,
                    "ratio_controls_absent": ratio_absent,
                    "helper_approx_50pct": helper_ok, "preview_12_to_6": preview_ok,
                    "painted_texts_sample": tt.iter().filter(|(s, _)| s.contains("≈") || s.contains("→") || s.contains("Target") || s.contains("Current")).map(|(s, _)| s.clone()).collect::<Vec<_>>()})));

    // Switching back to Keep ratio keeps its last value (25).
    let back = f10_click(&mut h, "Keep ratio");
    let field_back = h.query_all_by_label("Ratio (%)")
        .find(|n| n.rect().height() >= 28.0).map(|n| n.rect()).and_then(|f| f11_field_text(&h, f));
    chk(r, "f11_t10_mode_switch_keeps_last_values",
        back && field_back.as_deref().map(|s| s.trim() == "25").unwrap_or(false),
        Some(json!({"switched_back": back, "ratio_field_value_after_switch": field_back, "expected": "25"})));

    // Ratio validation: exact new copy, red border, inline message, dialog stays open, focus returns.
    let bad_ratio = f11_fill_enter_field(&mut h, "Ratio (%)", "0");
    let ratio_err = "Ratio must be a number between 1 and 99.";
    let (tr, _) = f8_texts_rects(&h);
    let r_field = h.query_all_by_label("Ratio (%)")
        .find(|n| n.rect().height() >= 28.0).map(|n| n.rect());
    let r_msg = r_field.and_then(|f| tr.iter().filter(|(s, _)| s.contains(ratio_err)).map(|(_, r)| *r)
        .find(|r| r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 52.0));
    let r_red = r_field.and_then(|f| f10_error_stroke_on(&h, f));
    let focus_ratio = h.query_all_by_label("Ratio (%)")
        .find(|n| n.rect().height() >= 28.0)
        .map(|n| n.accesskit_node().is_focused()).unwrap_or(false);
    chk(r, "f11_t10_ratio_validation_copy_inline_red_border_focus_stays_open",
        bad_ratio && matches!(h.state().dialog, Some(Dialog::Simplify(_)))
            && r_msg.is_some() && r_red.is_some() && focus_ratio
            && tr.iter().any(|(s, _)| s.contains(ratio_err)),
        Some(json!({"entered": "0", "dialog_still_open": matches!(h.state().dialog, Some(Dialog::Simplify(_))),
                    "message": ratio_err,
                    "painted_rects": tr.iter().filter(|(s, _)| s.contains(ratio_err)).map(|(_, r)| [r.min.x, r.min.y, r.max.x, r.max.y]).collect::<Vec<_>>(),
                    "inline_under_field": r_msg.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "field_rect": r_field.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "red_1_5px_border": r_red, "field_focused": focus_ratio})));

    // Target validation: exact copy, inline, red border, stays open, focus returns.
    let _ = f10_click(&mut h, "Set target");
    let bad_target = f11_fill_enter_field(&mut h, "Target triangles", "1");
    let target_err = "Target triangles must be a whole number of at least 2.";
    let (tt2, _) = f8_texts_rects(&h);
    let t_field = h.query_all_by_label("Target triangles").find(|n| n.rect().height() >= 28.0).map(|n| n.rect());
    let t_msg = t_field.and_then(|f| tt2.iter().filter(|(s, _)| s.contains(target_err)).map(|(_, r)| *r)
        .find(|r| r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 56.0));
    let t_red = t_field.and_then(|f| f10_error_stroke_on(&h, f));
    let focus_target = h.query_all_by_label("Target triangles").find(|n| n.rect().height() >= 28.0)
        .map(|n| n.accesskit_node().is_focused()).unwrap_or(false);
    chk(r, "f11_t10_target_validation_copy_inline_red_border_focus_stays_open",
        bad_target && matches!(h.state().dialog, Some(Dialog::Simplify(_)))
            && t_msg.is_some() && t_red.is_some() && focus_target,
        Some(json!({"entered": "1", "dialog_still_open": matches!(h.state().dialog, Some(Dialog::Simplify(_))),
                    "message": target_err, "inline_under_field": t_msg.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "field_rect": t_field.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "red_1_5px_border": t_red, "field_focused": focus_target})));

    // Esc cancels with pinned copy and unchanged scene.
    let digest0 = h.state().scene_digest();
    h.key_press(egui::Key::Escape); h.run();
    let esc_closed = matches!(h.state().dialog, None);
    let esc_status = h.state().status_message().to_string();
    let digest1 = h.state().scene_digest();
    chk(r, "f11_t10_escape_cancels_pinned_copy_scene_unchanged",
        esc_closed && esc_status == "Cancelled. Scene unchanged." && digest0 == digest1,
        Some(json!({"dialog_after": format!("{:?}", h.state().dialog), "status": esc_status,
                    "scene_digest_unchanged": digest0 == digest1})));

    // Enter submits from the focused numeric field (default Keep ratio 50).
    let mut he = f11_harness(dir.join("settings_enter.json"), 1280.0, 800.0);
    he.run();
    add_primitive(&mut he, "Add Box"); he.run();
    let eopened = f10_open_modify_dialog(&mut he, "Simplify…");
    he.key_press(egui::Key::Enter); he.run();
    for _ in 0..80 { if !he.state().is_busy() && he.state().dialog.is_none() { break; } he.step(); }
    let closed_enter = matches!(he.state().dialog, None);
    let status_enter = he.state().status_message().to_string();
    let submitted = closed_enter || status_enter.starts_with("Could not simplify")
        || status_enter.starts_with("Simplified") || status_enter.starts_with("Simplification skipped");
    chk(r, "f11_t10_enter_submits_from_ratio_field",
        eopened && submitted && status_enter != "Cancelled. Scene unchanged."
            && status_enter != "Added Box \"Box 1\" — 20 × 20 × 20 mm.",
        Some(json!({"dialog_opened": eopened, "dialog_closed": closed_enter,
                    "status_after_enter": status_enter, "submission_evidenced": submitted,
                    "note": "valid ratio 50 on a 12-tri Box dispatches simplify; honest result/error or close counts as submitted"})));
    let _ = ph_hint(he.state());
}

fn ph_hint(_: &FettleApp) {}
