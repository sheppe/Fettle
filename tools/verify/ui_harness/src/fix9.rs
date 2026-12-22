//! UI Fix Phase R3 — independent checks for shell fixes (SHELL-1/2/3),
//! UI-T5 Properties, and UI-T6 menus / Help / Keyboard shortcuts.

use crate::adapter::*;
use crate::fix6::*;
use crate::fix8::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::NodeT;
use fettle_app::Dialog;
use serde_json::json;
use std::path::{Path, PathBuf};

fn f9_harness(settings: PathBuf, w: f32, h: f32) -> AppHarness {
    f8_harness_open(None, settings, w, h)
}

fn f9_dir(out_dir: &Path, name: &str) -> PathBuf {
    let d = out_dir.join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn f9_click(h: &mut AppHarness, label: &str) -> bool {
    if let Some(nd) = enabled_node(h, label) {
        nd.click();
        h.run();
        true
    } else {
        click_enabled(h, label)
    }
}

fn f9_has(h: &AppHarness, texts: &[(String, egui::Rect)], s: &str) -> bool {
    has_label(h, s) || has_label_contains(h, s) || texts.iter().any(|(t, _)| t.contains(s))
}

fn f9_has_exact(h: &AppHarness, texts: &[(String, egui::Rect)], s: &str) -> bool {
    has_label(h, s) || texts.iter().any(|(t, _)| t.trim() == s)
}

fn f9_rect_for(h: &AppHarness, texts: &[(String, egui::Rect)], s: &str) -> Option<egui::Rect> {
    if let Some(r) = f8_node_rect(h, s) {
        return Some(r);
    }
    texts.iter().find(|(t, _)| t == s).map(|(_, r)| *r)
        .or_else(|| texts.iter().find(|(t, _)| t.contains(s)).map(|(_, r)| *r))
}

// ---------------------------------------------------------------------------
// UI-T5 — Properties panel: 280 px fixed, empty state, sections, Snapping
// collapsed default, and scrolling at 960x600.
// ---------------------------------------------------------------------------
pub fn properties(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f9_dir(out_dir, "ui_fix_t5_properties");
    // Empty state at 1280x800.
    let mut he = f9_harness(dir.join("settings_empty.json"), 1280.0, 800.0);
    he.run();
    let (te, _) = f8_texts_rects(&he);
    let empty_copy = [
        "Nothing selected",
        "Select an object in the viewport or list to edit its properties.",
        "M Move · R Rotate · S Scale · Ctrl+D Duplicate",
    ];
    let mut empty_found = serde_json::Map::new();
    for s in empty_copy {
        empty_found.insert(s.to_string(), json!(f9_has(&he, &te, s)));
    }
    let empty_ok = empty_copy.iter().all(|s| empty_found.get(*s).and_then(|v| v.as_bool()).unwrap_or(false));
    let no_sections_empty = ["Object", "Transform", "Snapping", "Colour"]
        .iter().all(|s| !f9_has_exact(&he, &te, s));
    let vp_e = f8_viewport(&he);
    let empty_prop_w = 1280.0 - vp_e.max.x;
    chk(r, "f9_t5_empty_copy_exact",
        empty_ok && no_sections_empty,
        Some(json!({"copy": empty_found, "no_section_headers_when_nothing_selected": no_sections_empty,
                    "method": "AccessKit label/painted text contains, empty scene 1280x800"})));
    chk(r, "f9_t5_properties_width_280_empty",
        (empty_prop_w - 280.0).abs() <= 2.0,
        Some(json!({"method": "1280 - Viewport node rect.right() = Properties panel width",
                    "viewport_rect": [vp_e.min.x, vp_e.min.y, vp_e.max.x, vp_e.max.y],
                    "properties_width_px": empty_prop_w, "expected": 280.0, "tolerance_px": 2.0})));

    // Selected object at 1280x800: sections + collapsed Snapping default.
    let added = add_primitive(&mut he, "Add Box");
    he.run();
    if !added || he.state().scene().selection.is_empty() {
        if let Some(nd) = enabled_node(&he, "Box 1") { nd.click(); he.run(); }
    }
    let (ts, _) = f8_texts_rects(&he);
    let mut sections = serde_json::Map::new();
    for s in ["Object", "Transform", "Snapping", "Colour"] {
        sections.insert(s.to_string(), json!(f9_has(&he, &ts, s)));
    }
    let sections_ok = sections.values().all(|v| v.as_bool().unwrap_or(false));
    let fields_labels = ["Position X (mm)", "Position Y (mm)", "Position Z (mm)",
                         "Rotation X (deg)", "Scale X", "Scale Z", "Lock proportions", "Hex colour"];
    let mut fields = serde_json::Map::new();
    for s in fields_labels {
        fields.insert(s.to_string(), json!(f9_has(&he, &ts, s)));
    }
    let fields_ok = fields_labels.iter().all(|s| fields.get(*s).and_then(|v| v.as_bool()).unwrap_or(false));
    let snapping_collapsed = !has_label(&he, "Snap now") && !has_label(&he, "Snap mode")
        && !has_label_contains(&he, "Snap step");
    let vp_s = f8_viewport(&he);
    let prop_w = 1280.0 - vp_s.max.x;
    chk(r, "f9_t5_sections_defaults",
        sections_ok && fields_ok && snapping_collapsed,
        Some(json!({"sections": sections, "fields": fields,
                    "snapping_collapsed_default": snapping_collapsed,
                    "snap_now_visible": has_label(&he, "Snap now"),
                    "snap_mode_visible": has_label(&he, "Snap mode")})));
    chk(r, "f9_t5_properties_width_280_populated",
        (prop_w - 280.0).abs() <= 2.0,
        Some(json!({"method": "1280 - Viewport node rect.right() = Properties panel width",
                    "viewport_rect": [vp_s.min.x, vp_s.min.y, vp_s.max.x, vp_s.max.y],
                    "properties_width_px": prop_w, "expected": 280.0, "tolerance_px": 2.0})));

    // Expand Snapping: controls become present; collapse again hides them.
    let snap_open_click = f9_click(&mut he, "Snapping");
    let snap_open = json!({
        "snap_mode": has_label(&he, "Snap mode"),
        "snap_step": has_label(&he, "Snap step (mm)"),
        "snap_to_object": has_label(&he, "Snap to object"),
        "snap_now": has_label(&he, "Snap now"),
    });
    let snap_visible = snap_open.as_object().map(|o| o.values().all(|v| v.as_bool().unwrap_or(false))).unwrap_or(false);
    let _ = f9_click(&mut he, "Snapping");
    let snap_closed_again = !has_label(&he, "Snap now");
    chk(r, "f9_t5_snapping_expand_collapse",
        snap_open_click && snap_visible && snap_closed_again,
        Some(json!({"clicked": snap_open_click, "when_expanded": snap_open,
                    "snap_now_visible_after_collapse": has_label(&he, "Snap now"),
                    "collapsed_again_hides_snap_now": snap_closed_again})));

    // 960x600: width 280, Object+Transform visible, lower sections reachable by scrolling.
    let mut h6 = f9_harness(dir.join("settings_600.json"), 960.0, 600.0);
    h6.run();
    let added6 = add_primitive(&mut h6, "Add Box");
    h6.run();
    if !added6 || h6.state().scene().selection.is_empty() {
        if let Some(nd) = enabled_node(&h6, "Box 1") { nd.click(); h6.run(); }
    }
    let vp6 = f8_viewport(&h6);
    let prop_w6 = 960.0 - vp6.max.x;
    let (t6, _) = f8_texts_rects(&h6);
    let px6 = f9_rect_for(&h6, &t6, "Position X (mm)");
    let sx6 = f9_rect_for(&h6, &t6, "Scale X");
    let top_fields_visible = px6.map(|r| r.min.y >= vp6.min.y && r.max.y <= vp6.max.y).unwrap_or(false)
        && sx6.map(|r| r.min.y >= vp6.min.y && r.max.y <= vp6.max.y).unwrap_or(false);
    let colour_before = f9_rect_for(&h6, &t6, "Colour");
    let hex_before = f9_rect_for(&h6, &t6, "Hex colour");
    let mut scroll_trace = Vec::new();
    let body_bottom = vp6.max.y;
    let mut colour_after = colour_before;
    let mut hex_after = hex_before;
    for step in 0..10 {
        let before_y = f9_rect_for(&h6, &f8_texts_rects(&h6).0, "Colour").map(|r| r.min.y);
        h6.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(960.0 - 140.0, 300.0)));
        h6.step();
        h6.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -4.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        h6.step();
        h6.run();
        let (tt, _) = f8_texts_rects(&h6);
        colour_after = f9_rect_for(&h6, &tt, "Colour");
        hex_after = f9_rect_for(&h6, &tt, "Hex colour");
        scroll_trace.push(json!({"step": step, "colour_y_before": before_y,
                                 "colour_y_after": colour_after.map(|r| r.min.y),
                                 "hex_y_after": hex_after.map(|r| r.min.y)}));
        if colour_after.map(|r| r.max.y < body_bottom && r.min.y > vp6.min.y).unwrap_or(false)
            && hex_after.map(|r| r.max.y < body_bottom && r.min.y > vp6.min.y).unwrap_or(false)
        {
            break;
        }
    }
    let colour_visible_after = colour_after.map(|r| r.min.y >= vp6.min.y && r.max.y <= body_bottom).unwrap_or(false);
    let hex_visible_after = hex_after.map(|r| r.min.y >= vp6.min.y && r.max.y <= body_bottom).unwrap_or(false);
    let scrolled = colour_before.zip(colour_after).map(|(a, b)| b.min.y < a.min.y - 4.0).unwrap_or(false);
    chk(r, "f9_t5_properties_960x600_width_and_scroll",
        (prop_w6 - 280.0).abs() <= 2.0 && top_fields_visible && colour_visible_after && hex_visible_after && scrolled,
        Some(json!({"method": "Viewport.right() width check; wheel over Properties at 960x600",
                    "viewport_rect": [vp6.min.x, vp6.min.y, vp6.max.x, vp6.max.y],
                    "properties_width_px": prop_w6,
                    "position_x_rect": px6.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "scale_x_rect": sx6.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "top_fields_visible": top_fields_visible,
                    "colour_before": colour_before.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "hex_before": hex_before.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "colour_after": colour_after.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "hex_after": hex_after.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "colour_visible_after": colour_visible_after,
                    "hex_visible_after": hex_visible_after,
                    "scrolled_up": scrolled, "scroll_trace": scroll_trace})));
}

// ---------------------------------------------------------------------------
// UI-T6 — Menus, Help entries, Keyboard shortcuts dialog, Settle gating.
// ---------------------------------------------------------------------------
pub fn menus(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f9_dir(out_dir, "ui_fix_menus");
    let mut h = f9_harness(dir.join("settings.json"), 1280.0, 800.0);
    h.run();

    // Help menu inventory + About rename.
    let _ = f9_click(&mut h, "Help");
    let help_items = ["User guide", "Keyboard shortcuts", "Troubleshooting", "Report an issue", "About Fettle"];
    let mut help_found = serde_json::Map::new();
    for s in help_items { help_found.insert(s.to_string(), json!(has_label(&h, s))); }
    let old_about = has_label(&h, "About");
    chk(r, "f9_t6_help_menu_items",
        help_items.iter().all(|s| help_found.get(*s).and_then(|v| v.as_bool()).unwrap_or(false)) && !old_about,
        Some(json!({"items": help_found, "old_About_exact_label_present": old_about})));
    // Open Keyboard shortcuts from Help.
    let ks_open_click = f9_click(&mut h, "Keyboard shortcuts");
    let dialog_open = matches!(h.state().dialog, Some(Dialog::KeyboardShortcuts));
    let (ts, _) = f8_texts_rects(&h);
    let title_ok = f9_has(&h, &ts, "Keyboard shortcuts");
    let actions = [
        "Undo", "Redo", "New scene", "Open .fettle project", "Save", "Save As…", "Import", "Export",
        "Duplicate selection", "Delete selection", "Select all (primary = first)", "Move mode",
        "Rotate mode", "Scale mode", "Fit all visible objects", "Close dialog, or clear selection",
        "Trigger the primary dialog button",
    ];
    let keys = [
        "Ctrl+Z", "Ctrl+Y / Ctrl+Shift+Z", "Ctrl+N", "Ctrl+O", "Ctrl+S", "Ctrl+Shift+S", "Ctrl+I",
        "Ctrl+E", "Ctrl+D", "Delete / Backspace", "Ctrl+A", "M", "R", "S",
        "F / F6 / double-click MMB", "Esc", "Enter",
    ];
    let mut missing_actions: Vec<&str> = Vec::new();
    for a in actions { if !f9_has(&h, &ts, a) { missing_actions.push(a); } }
    let mut missing_keys: Vec<&str> = Vec::new();
    for k in keys { if !ts.iter().any(|(t, _)| t.trim() == k) && !f9_has(&h, &ts, k) { missing_keys.push(k); } }
    let close_present = has_label(&h, "Close");
    chk(r, "f9_t6_keyboard_shortcuts_dialog_rows",
        ks_open_click && dialog_open && title_ok && close_present && missing_actions.is_empty() && missing_keys.is_empty(),
        Some(json!({"menu_click": ks_open_click, "dialog_open": dialog_open,
                    "dialog": format!("{:?}", h.state().dialog), "title_painted_or_label": title_ok,
                    "rows_expected": actions.len(), "missing_actions": missing_actions,
                    "missing_keys": missing_keys, "close_present": close_present,
                    "painted_text_count": ts.len()})));
    let close_clicked = f9_click(&mut h, "Close");
    let closed_by_close = matches!(h.state().dialog, None);
    chk(r, "f9_t6_keyboard_shortcuts_close_button",
        close_clicked && closed_by_close,
        Some(json!({"clicked": close_clicked, "dialog_after": format!("{:?}", h.state().dialog)})));
    // Reopen and close with Esc.
    let _ = f9_click(&mut h, "Help");
    let _ = f9_click(&mut h, "Keyboard shortcuts");
    let reopened = matches!(h.state().dialog, Some(Dialog::KeyboardShortcuts));
    h.key_press(egui::Key::Escape); h.run();
    let closed_by_esc = matches!(h.state().dialog, None);
    chk(r, "f9_t6_keyboard_shortcuts_escape_closes",
        reopened && closed_by_esc,
        Some(json!({"reopened": reopened, "dialog_after_escape": format!("{:?}", h.state().dialog)})));

    // Menu structure: plain accessible item labels, visual-only hints.
    let _ = f9_click(&mut h, "File");
    let (tf, _) = f8_texts_rects(&h);
    let file_items = ["New", "Open…", "Open Recent", "Save", "Save As…", "Import…", "Export…", "Quit"];
    let file_plain = file_items.iter().all(|s| has_label(&h, s));
    let hints = ["Ctrl+N", "Ctrl+O", "Ctrl+S", "Ctrl+Shift+S", "Ctrl+I", "Ctrl+E", "Ctrl+Q"];
    let mut hint_found = serde_json::Map::new();
    for s in hints { hint_found.insert(s.to_string(), json!(tf.iter().any(|(t, _)| t.trim() == s))); }
    let recent_arrow_label = has_label(&h, "Open Recent ▸");
    chk(r, "f9_t6_file_menu_plain_labels_and_hints",
        file_plain && hints.iter().all(|s| hint_found.get(*s).and_then(|v| v.as_bool()).unwrap_or(false))
            && !recent_arrow_label,
        Some(json!({"plain_items": file_plain, "hints": hint_found,
                    "open_recent_arrow_in_accesskit_label": recent_arrow_label})));
    h.key_press(egui::Key::Escape); h.run();

    // Modify menu: Settle accessible plain; Settle parent disabled with 0 selection + tooltip.
    let _ = f9_click(&mut h, "Modify");
    let settle_plain = has_label(&h, "Settle");
    let settle_arrow_label = has_label(&h, "Settle ▸");
    let disabled0 = all_disabled(&h, "Settle");
    // Control probe: a sibling disabled menu item (Cut…) should show its
    // disabled tooltip through the same hover path.
    let mut cut_tip = false;
    if let Some(rc) = f8_node_rect(&h, "Cut…") {
        h.input_mut().events.push(egui::Event::PointerMoved(rc.center()));
        h.step();
        h.run();
        for _ in 0..3 { h.step(); }
        let (ct, _) = f8_texts_rects(&h);
        cut_tip = has_label_contains(&h, "Select one object first.")
            || ct.iter().any(|(t, _)| t.contains("Select one object first."));
    }
    let settle_rect = f8_node_rect(&h, "Settle");
    let mut tooltip_seen = false;
    let mut tooltip_painted = false;
    let mut tooltip_label = false;
    if let Some(rc) = settle_rect {
        h.input_mut().events.push(egui::Event::PointerMoved(rc.center()));
        h.step();
        h.run();
        for _ in 0..3 { h.step(); }
        let (tt, _) = f8_texts_rects(&h);
        tooltip_painted = tt.iter().any(|(t, _)| t.contains("Select one object first."));
        tooltip_label = has_label_contains(&h, "Select one object first.");
        tooltip_seen = tooltip_painted || tooltip_label;
    }
    let (tm, _) = f8_texts_rects(&h);
    let settle_visual_arrow = tm.iter().any(|(t, _)| t.contains("Settle ▸"));
    chk(r, "f9_t6_settle_disabled_zero_selection_with_tooltip",
        settle_plain && !settle_arrow_label && disabled0 == Some(true) && tooltip_seen,
        Some(json!({"settle_plain_label": settle_plain, "settle_arrow_accesskit_label": settle_arrow_label,
                    "settle_visual_arrow_painted": settle_visual_arrow,
                    "settle_disabled_zero_selection": disabled0,
                    "tooltip_select_one_object_first_visible": tooltip_seen,
                    "tooltip_painted": tooltip_painted,
                    "tooltip_accesskit_label": tooltip_label,
                    "settle_node_rect": settle_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "sibling_disabled_cut_tooltip_visible": cut_tip})));
    h.key_press(egui::Key::Escape); h.run();

    add_primitive(&mut h, "Add Box");
    h.run();
    let _ = f9_click(&mut h, "Modify");
    let disabled1 = all_disabled(&h, "Settle");
    chk(r, "f9_t6_settle_enabled_one_selection",
        disabled1 == Some(false),
        Some(json!({"settle_disabled_one_selection": disabled1,
                    "selection_len": h.state().scene().selection.len()})));
    h.key_press(egui::Key::Escape); h.run();
}

// ---------------------------------------------------------------------------
// Shell fixes — SHELL-1 (no viewport hover tooltip), SHELL-2 (error banner
// right inset), SHELL-3 (status diagnostics right anchor at 1280 and 960).
// ---------------------------------------------------------------------------
pub fn shell_fixes(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f9_dir(out_dir, "ui_fix_shell_fixes");
    for (w, hgt) in [(1280.0f32, 800.0f32), (960.0f32, 600.0f32)] {
        let tag = format!("{}x{}", w as u32, hgt as u32);
        let mut h = f9_harness(dir.join(format!("settings_{tag}.json")), w, hgt);
        h.run();
        let vp = f8_viewport(&h);
        // SHELL-3: diagnostics value right-aligned 8 px from window edge.
        let (ts, _) = f8_texts_rects(&h);
        let diag = ts.iter().filter(|(t, _)| t.contains("tris |")).map(|(_, r)| *r)
            .max_by(|a, b| a.max.x.partial_cmp(&b.max.x).unwrap_or(std::cmp::Ordering::Equal));
        let expected = w - 8.0;
        let delta = diag.map(|r| (r.max.x - expected).abs());
        let has_repair_summary = has_label(&h, "Repair summary") || has_label_contains(&h, "Repair summary");
        let has_diag_label = has_label(&h, "Diagnostics") || has_label_contains(&h, "Diagnostics");
        chk(r, &format!("f9_shell3_status_diagnostics_right_edge_{tag}"),
            diag.is_some() && delta.map(|d| d <= 6.0).unwrap_or(false) && has_repair_summary && has_diag_label,
            Some(json!({"method": "rightmost painted status text containing 'tris |' vs window width - 8",
                        "window": [w, hgt], "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                        "diagnostics_value_rect": diag.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "diagnostics_text": diag.map(|_| ts.iter().filter(|(t, _)| t.contains("tris |")).map(|(t, _)| t.clone()).collect::<Vec<_>>()),
                        "expected_right_edge": expected, "delta_px": delta,
                        "tolerance_px": 6.0, "repair_summary_label": has_repair_summary,
                        "diagnostics_label": has_diag_label})));

        // SHELL-1 + T7: hover must not create a transient tooltip. The only
        // nav-hint text may be the persistent bottom-centre hint pill, whose
        // painted rect stays fixed before/after hover and sits near the bottom.
        let nav_rects = |h: &AppHarness| -> Vec<egui::Rect> {
            f8_texts_rects(h).0.into_iter()
                .filter(|(t, _)| t.contains("Navigate:") || t.contains("RMB orbit"))
                .map(|(_, r)| r).collect()
        };
        let before = nav_rects(&h);
        h.input_mut().events.push(egui::Event::PointerMoved(vp.center()));
        h.step(); h.step(); h.run();
        let after = nav_rects(&h);
        let central: Vec<egui::Rect> = after.iter().copied()
            .filter(|r| r.center().y > vp.top() + 100.0 && r.center().y < vp.bottom() - 100.0)
            .collect();
        let unchanged = before.len() == after.len()
            && before.iter().zip(after.iter()).all(|(a, b)| (a.min.x - b.min.x).abs() <= 0.5 && (a.min.y - b.min.y).abs() <= 0.5);
        let nav_label = has_label_contains(&h, "Navigate:");
        chk(r, &format!("f9_shell1_no_viewport_hover_navigate_tooltip_{tag}"),
            unchanged && central.is_empty(),
            Some(json!({"hover_pos": [vp.center().x, vp.center().y],
                        "navigate_text_count_before": before.len(), "after": after.len(),
                        "rects_after": after.iter().map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]).collect::<Vec<_>>(),
                        "central_tooltip_rects": central.iter().map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]).collect::<Vec<_>>(),
                        "unchanged_by_hover": unchanged,
                        "persistent_hint_accesskit_label_present": nav_label,
                        "method": "PointerMoved over viewport centre; painted Navigate/RMB orbit rects compared before/after; persistent bottom-centre hint exempt"})));

        // SHELL-2: trigger an error banner and measure its right inset.
        add_primitive(&mut h, "Add Box");
        h.run();
        let invalid = fill_enter(&mut h, "Position X (mm)", "s");
        h.run();
        let (tb, rb) = f8_texts_rects(&h);
        let dismiss = f8_button_rect(&h, "Dismiss");
        let banner_rect = dismiss.as_ref().and_then(|(dr, _, _)| {
            let _ = (tb.len(), rb.len());
            // Find painted frame rect containing the Dismiss button; banner is
            // wide (>= 200 px) and shallow (<= 120 px).
            let (_, rects) = f8_texts_rects(&h);
            rects.into_iter()
                .filter(|r| r.contains(dr.center()) && r.width() >= 200.0 && r.height() >= 24.0 && r.height() <= 120.0)
                .max_by(|a, b| (a.width() * a.height()).partial_cmp(&(b.width() * b.height())).unwrap_or(std::cmp::Ordering::Equal))
        });
        let expected_banner_right = vp.max.x - 112.0;
        let banner_right = banner_rect.map(|r| r.max.x);
        let banner_inset_ok = banner_right.map(|x| (x - expected_banner_right).abs() <= 2.0).unwrap_or(false);
        let banner_top_ok = banner_rect.map(|r| r.min.y >= vp.min.y + 40.0).unwrap_or(false);
        let status = h.state().status_message().to_string();
        chk(r, &format!("f9_shell2_error_banner_right_inset_{tag}"),
            invalid && dismiss.is_some() && banner_rect.is_some() && banner_inset_ok && banner_top_ok,
            Some(json!({"invalid_enter": invalid, "status": status,
                        "dismiss_button": dismiss.as_ref().map(|(r, d, role)| json!({"rect": [r.min.x, r.min.y, r.max.x, r.max.y], "disabled": *d, "role": role})),
                        "banner_rect": banner_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                        "banner_right_px": banner_right, "expected_right_px": expected_banner_right,
                        "tolerance_px": 2.0, "banner_right_inset_ok": banner_inset_ok,
                        "banner_top_ok": banner_top_ok,
                        "method": "largest painted banner RectShape containing AccessKit Dismiss button; right = viewport.right - 112"})));
    }
}
