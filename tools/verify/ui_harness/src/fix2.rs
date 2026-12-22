//! Phase 3.2 (UI feedback round 2) independent harness scenarios.
//! Owned by @application-tester; drives the real FettleApp widgets via egui_kittest.

use crate::adapter::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness as KHarness;
use fettle_app::{AppOptions, Dialog, FettleApp, GizmoMode};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

type AppHarness = KHarness<'static, FettleApp>;

fn chk_name(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<serde_json::Value>) {
    r.check(name, ok, detail);
}

fn f2_harness(paths: Vec<String>, settings: Option<PathBuf>, open_fixture: bool) -> AppHarness {
    let fixture = if open_fixture {
        Some(repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle"))
    } else {
        None
    };
    KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                settings_path: settings.clone(),
                open_path: fixture.clone(),
                ..Default::default()
            })
        })
}

fn f2_set_mods(h: &mut AppHarness, m: Modifiers) {
    h.input_mut().events.push(egui::Event::ModifiersChanged(m));
}

fn f2_pointer_drag(
    h: &mut AppHarness,
    button: egui::PointerButton,
    from: egui::Pos2,
    to: egui::Pos2,
    mods: Modifiers,
    steps: usize,
) {
    f2_set_mods(h, mods);
    h.input_mut().events.push(egui::Event::PointerMoved(from));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: from,
        button,
        pressed: true,
        modifiers: mods,
    });
    h.step();
    for i in 1..=steps.max(1) {
        let u = i as f32 / steps.max(1) as f32;
        let p = from + (to - from) * u;
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: to,
        button,
        pressed: false,
        modifiers: mods,
    });
    h.step();
    f2_set_mods(h, Modifiers::NONE);
    h.run();
}

fn f2_vp_rect(h: &AppHarness) -> egui::Rect {
    h.get_by_label("Viewport").rect()
}

fn f2_cam_target(h: &AppHarness) -> [f32; 3] {
    h.state().camera.target
}

fn f2_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn f2_node_state(h: &AppHarness, label: &str) -> Option<bool> {
    let n = h.query_all_by_label(label).next()?;
    let a = n.accesskit_node();
    if let Some(s) = a.is_selected() {
        return Some(s);
    }
    let dbg = format!("{:?}", a.toggled());
    if dbg.contains("True") {
        Some(true)
    } else if dbg.contains("False") {
        Some(false)
    } else {
        None
    }
}

fn f2_node_disabled(h: &AppHarness, label: &str) -> Option<bool> {
    let n = h.query_all_by_label(label).next()?;
    Some(n.accesskit_node().is_disabled())
}

fn f2_node_rect(h: &AppHarness, label: &str) -> Option<egui::Rect> {
    h.query_all_by_label(label).next().map(|n| n.rect())
}

fn f2_click_label(h: &mut AppHarness, label: &str) -> bool {
    click_enabled(h, label)
}

fn f2_has_prefix(h: &AppHarness, prefix: &str) -> bool {
    // AccessKit label text for busy status (e.g. `Importing… 42%`).
    has_label_contains(h, prefix)
}

/// Actual busy text from the T4 progress card (or AccessKit label) so format
/// checks see `Importing… 42%` / `Repairing… 0.0 s` rather than a placeholder.
fn f2_busy_text(h: &AppHarness, prefix: &str) -> Option<String> {
    if let Some(p) = h.state().async_progress() {
        if p.starts_with(prefix) { return Some(p); }
    }
    h.query_all_by_label_contains(prefix).next().map(|n| {
        n.accesskit_node().label().map(|s| s.to_string()).unwrap_or_else(|| prefix.to_string())
    })
}

fn f2_vertical_pan(
    h: &mut AppHarness,
    button: egui::PointerButton,
    dy: f32,
) -> ([f32; 3], [f32; 3], f32, f32) {
    let vr = f2_vp_rect(h);
    let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.46);
    f2_set_mods(h, Modifiers::SHIFT);
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: p,
        button,
        pressed: true,
        modifiers: Modifiers::SHIFT,
    });
    h.step();
    let p_active = p + egui::Vec2::new(12.0, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(p_active));
    h.step();
    let before = f2_cam_target(h);
    let (_, r, u) = h.state().camera.basis();
    let p_end = p_active + egui::Vec2::new(0.0, dy);
    for i in 1..=8 {
        let q = p_active + (p_end - p_active) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: p_end,
        button,
        pressed: false,
        modifiers: Modifiers::SHIFT,
    });
    h.step();
    f2_set_mods(h, Modifiers::NONE);
    h.run();
    let after = f2_cam_target(h);
    let d = [after[0] - before[0], after[1] - before[1], after[2] - before[2]];
    (before, after, f2_dot(d, u), f2_dot(d, r))
}

// ---------------------------------------------------------------------------
// pan_invert_toggle (D1 / check 41)
// ---------------------------------------------------------------------------
pub fn pan_invert_toggle(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("pan_invert");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings.json");

    // 1. Fresh app with missing settings: default inverted (checked), Fusion preset.
    let mut h = f2_harness(Vec::new(), Some(settings.clone()), true);
    h.run();
    let pref_opened = {
        h.get_by_label("Edit").click();
        h.run();
        if let Some(n) = enabled_node(&h, "Preferences…") { n.click(); h.run(); true } else { false }
    };
    let checkbox_present = has_label(&h, "Invert vertical camera motion (pan & orbit)");
    let applies_copy = has_label_contains(&h, "Applies immediately.");
    let default_checked = f2_node_state(&h, "Invert vertical camera motion (pan & orbit)");
    chk_name(r, "f41_preferences_checkbox_default_checked",
        pref_opened && checkbox_present && applies_copy && default_checked == Some(true),
        Some(json!({"pref_opened": pref_opened, "checkbox": checkbox_present, "applies_copy": applies_copy,
                    "toggled": default_checked, "status": h.state().status_message()})));
    if matches!(h.state().dialog, Some(Dialog::Preferences)) {
        h.key_press(egui::Key::Escape);
        h.run();
    }
    let (b0, a0, v0, h0) = f2_vertical_pan(&mut h, egui::PointerButton::Middle, 40.0);
    chk_name(r, "f41_default_shift_mmb_down_moves_target_negative_up",
        v0 < -1e-4 && h0.abs() <= 1e-3,
        Some(json!({"before": b0, "after": a0, "up_dot": v0, "right_dot": h0})));
    let (b1, a1, v1, h1) = f2_vertical_pan(&mut h, egui::PointerButton::Secondary, 40.0);
    chk_name(r, "f41_default_shift_rmb_down_moves_target_negative_up",
        v1 < -1e-4 && h1.abs() <= 1e-3,
        Some(json!({"before": b1, "after": a1, "up_dot": v1, "right_dot": h1})));

    // 2. Open Preferences and toggle off: dialog stays open, Applies immediately stays, persists.
    let opened_again = {
        h.get_by_label("Edit").click();
        h.run();
        if let Some(n) = enabled_node(&h, "Preferences…") { n.click(); h.run(); true } else { false }
    };
    let toggled_click = if checkbox_present && opened_again {
        if let Some(n) = enabled_node(&h, "Invert vertical camera motion (pan & orbit)") { n.click(); h.run(); true } else { false }
    } else { false };
    let after_toggle_state = f2_node_state(&h, "Invert vertical camera motion (pan & orbit)");
    let stays_open = matches!(h.state().dialog, Some(Dialog::Preferences));
    let applies_after = has_label_contains(&h, "Applies immediately.");
    let file_txt = std::fs::read_to_string(&settings).unwrap_or_default();
    let file_json: serde_json::Value = serde_json::from_str(&file_txt).unwrap_or(serde_json::Value::Null);
    let persisted_false = file_json.get("invert_pan") == Some(&json!(false));
    chk_name(r, "f41_uncheck_flips_applies_persists",
        toggled_click && after_toggle_state == Some(false) && stays_open && applies_after
            && persisted_false && file_txt.contains("\"invert_pan\": false"),
        Some(json!({"clicked": toggled_click, "toggled": after_toggle_state, "dialog_stays_open": stays_open,
                    "applies_copy": applies_after, "file": file_txt.trim()})));
    chk_name(r, "f41_dialog_stays_open_on_toggle", stays_open, Some(json!({"dialog": format!("{:?}", h.state().dialog)})));
    if stays_open {
        h.key_press(egui::Key::Escape);
        h.run();
    }
    let (b2, a2, v2, h2) = f2_vertical_pan(&mut h, egui::PointerButton::Middle, 40.0);
    chk_name(r, "f41_unchecked_shift_mmb_down_positive_up",
        v2 > 1e-4 && h2.abs() <= 1e-3 && (v2 * v0) < 0.0,
        Some(json!({"before": b2, "after": a2, "up_dot": v2, "right_dot": h2, "default_up_dot": v0})));

    // 3. Reload: persisted unchecked survives restart and behaviour is opposite.
    drop(h);
    let mut h2 = f2_harness(Vec::new(), Some(settings.clone()), true);
    h2.run();
    let mut reloaded_toggled = None;
    if has_label(&h2, "Edit") {
        h2.get_by_label("Edit").click(); h2.run();
        if let Some(n) = enabled_node(&h2, "Preferences…") { n.click(); h2.run(); }
        reloaded_toggled = f2_node_state(&h2, "Invert vertical camera motion (pan & orbit)");
        if matches!(h2.state().dialog, Some(Dialog::Preferences)) { h2.key_press(egui::Key::Escape); h2.run(); }
    }
    let (b3, a3, v3, h3) = f2_vertical_pan(&mut h2, egui::PointerButton::Middle, 40.0);
    chk_name(r, "f41_settings_roundtrip_reload_unchecked_positive",
        persisted_false && reloaded_toggled == Some(false) && v3 > 1e-4 && h3.abs() <= 1e-3,
        Some(json!({"reloaded_toggled": reloaded_toggled, "before": b3, "after": a3, "up_dot": v3, "right_dot": h3})));

    // 4. Missing settings -> default true; corrupt values -> silent fallback true.
    let missing = dir.join("missing.json");
    let mut hm = f2_harness(Vec::new(), Some(missing), true);
    hm.run();
    let (_, _, vm, _) = f2_vertical_pan(&mut hm, egui::PointerButton::Middle, 40.0);
    chk_name(r, "f41_missing_settings_falls_back_inverted_true", vm < -1e-4, Some(json!({"up_dot": vm})));
    let mut corrupt_ok = true;
    let mut corrupt_detail = Vec::new();
    for (i, body) in ["{ not json", r#"{"invert_pan":"garbage"}"#, r#"{"invert_pan":123}"#].iter().enumerate() {
        let p = dir.join(format!("corrupt_{i}.json"));
        std::fs::write(&p, body).unwrap();
        let mut hc = f2_harness(Vec::new(), Some(p), true);
        hc.run();
        let (_, _, vc, _) = f2_vertical_pan(&mut hc, egui::PointerButton::Middle, 40.0);
        // Missing or corrupt values must silently behave as true (inverted/negative).
        let ok = vc < -1e-4;
        corrupt_ok &= ok;
        corrupt_detail.push(json!({"body": body, "up_dot": vc, "ok": ok}));
    }
    chk_name(r, "f41_corrupt_invert_pan_falls_back_true_silently", corrupt_ok, Some(json!(corrupt_detail)));
    r.scene_digest_initial = Some(h2.state().scene_digest());
    r.scene_digest_final = Some(h2.state().scene_digest());
}

// ---------------------------------------------------------------------------
// gizmo_shortcuts (D2 / check 42)
// ---------------------------------------------------------------------------
fn f2_hover_contains(h: &mut AppHarness, label: &str, needle: &str) -> bool {
    let Some(rect) = f2_node_rect(h, label) else { return false; };
    h.input_mut().events.push(egui::Event::PointerMoved(rect.center()));
    h.step();
    h.run();
    for _ in 0..3 { h.step(); }
    has_label_contains(h, needle)
}

pub fn gizmo_shortcuts(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("gizmo_shortcuts");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let save_path = dir.join("shortcut_save.fettle");
    let mut h = f2_harness(vec![save_path.to_string_lossy().into_owned()], Some(dir.join("settings.json")), false);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();

    // Toolbar labels + tooltips.
    let labels = ["Move", "Rotate", "Scale"];
    let labels_ok = labels.iter().all(|l| has_label(&h, l));
    chk_name(r, "f42_toolbar_labels_present", labels_ok, Some(json!({"labels": labels})));
    let tips = [("Move", "Move — M"), ("Rotate", "Rotate — R"), ("Scale", "Scale — S")];
    let mut tips_seen = Vec::new();
    for (l, tip) in tips {
        let ok = f2_hover_contains(&mut h, l, tip);
        tips_seen.push(json!({"label": l, "tooltip": tip, "seen": ok}));
    }
    chk_name(r, "f42_toolbar_tooltips_exact",
        tips_seen.iter().all(|t| t["seen"] == json!(true)),
        Some(json!({"tooltips": tips_seen})));

    // Plain M/R/S switches mode + exact status.
    h.key_press(egui::Key::R); h.run();
    let r_status = h.state().status_message().to_string();
    let r_state = f2_node_state(&h, "Rotate");
    chk_name(r, "f42_R_sets_rotate_mode_status",
        r_status == "Rotate mode.",
        Some(json!({"status": r_status, "rotate_selected": r_state,
                    "note": "toolbar segmented buttons expose no AccessKit selected state; exact status is authoritative"})));
    h.key_press(egui::Key::S); h.run();
    let s_status = h.state().status_message().to_string();
    let s_state = f2_node_state(&h, "Scale");
    chk_name(r, "f42_S_sets_scale_mode_status",
        s_status == "Scale mode.",
        Some(json!({"status": s_status, "scale_selected": s_state})));
    h.key_press(egui::Key::M); h.run();
    let m_status = h.state().status_message().to_string();
    let m_state = f2_node_state(&h, "Move");
    chk_name(r, "f42_M_sets_move_mode_status",
        m_status == "Move mode.",
        Some(json!({"status": m_status, "move_selected": m_state})));

    // Toolbar buttons still switch modes.
    let clicked = f2_click_label(&mut h, "Rotate");
    let after_click = h.state().status_message().to_string();
    chk_name(r, "f42_toolbar_rotate_button_still_switches",
        clicked && h.state().gizmo_mode() == GizmoMode::Rotate,
        Some(json!({"clicked": clicked, "gizmo_mode": format!("{:?}", h.state().gizmo_mode()),
                    "status": after_click, "selected": f2_node_state(&h, "Rotate")})));

    // Focus guard: typing into Position X field must not change mode/status.
    h.key_press(egui::Key::M); h.run();
    let status_before = h.state().status_message().to_string();
    let focused = fill_field(&mut h, "Position X (mm)", "s");
    let after_focus_status = h.state().status_message().to_string();
    let scale_after_typing = f2_node_state(&h, "Scale");
    chk_name(r, "f42_typing_s_in_focused_field_does_not_change_mode",
        focused && status_before == "Move mode." && after_focus_status == status_before
            && scale_after_typing != Some(true),
        Some(json!({"focused": focused, "status_before": status_before, "status_after": after_focus_status,
                    "scale_selected": scale_after_typing, "move_selected": f2_node_state(&h, "Move")})));
    // Click empty viewport/label to defocus field before next checks.
    if let Some(rect) = f2_node_rect(&h, "Objects") {
        h.input_mut().events.push(egui::Event::PointerMoved(rect.left_top() + egui::Vec2::new(4.0, 4.0)));
        h.step();
    }
    h.key_press(egui::Key::Escape); h.run();
    h.key_press(egui::Key::M); h.run();

    // Dialog guard: with Preferences open, R/M/S are inert and dialog stays open.
    let opened = {
        h.get_by_label("Edit").click(); h.run();
        if let Some(n) = enabled_node(&h, "Preferences…") { n.click(); h.run(); true } else { false }
    };
    let dialog_status = h.state().status_message().to_string();
    h.key_press(egui::Key::R); h.run();
    h.key_press(egui::Key::S); h.run();
    let after_dialog_status = h.state().status_message().to_string();
    let dialog_still = matches!(h.state().dialog, Some(Dialog::Preferences));
    chk_name(r, "f42_shortcuts_inert_when_dialog_open",
        opened && dialog_still && after_dialog_status == dialog_status && f2_node_state(&h, "Rotate") != Some(true)
            && f2_node_state(&h, "Scale") != Some(true),
        Some(json!({"opened": opened, "dialog_still": dialog_still, "status_before": dialog_status,
                    "status_after": after_dialog_status, "rotate": f2_node_state(&h, "Rotate"), "scale": f2_node_state(&h, "Scale")})));
    if matches!(h.state().dialog, Some(Dialog::Preferences)) { h.key_press(egui::Key::Escape); h.run(); }

    // Ctrl+S still saves (baseline behaviour with queued save path).
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::S); h.run();
    let saved_ok = save_path.is_file();
    let save_status = h.state().status_message().to_string();
    chk_name(r, "f42_ctrl_s_still_saves", saved_ok && save_status.starts_with("Saved"),
        Some(json!({"file_exists": saved_ok, "status": save_status})));
}

// ---------------------------------------------------------------------------
// gizmo_live_preview (D3 / check 43)
// ---------------------------------------------------------------------------
fn f2_handle_axis_start(h: &AppHarness, axis: [f32; 3]) -> Option<(egui::Pos2, egui::Vec2)> {
    let vr = f2_vp_rect(h);
    let cam = h.state().camera.clone();
    let sel = *h.state().scene().selection.first()?;
    let o = h.state().scene().object(sel)?.world_bbox().center();
    let o3 = [o.x as f32, o.y as f32, o.z as f32];
    let c = cam.project(vr, o3)?;
    let tip = cam.project(vr, [o3[0] + axis[0] * 10.0, o3[1] + axis[1] * 10.0, o3[2] + axis[2] * 10.0])?;
    let dir = (tip - c).normalized();
    Some((c + dir * 48.0, dir))
}

fn f2_center(h: &AppHarness) -> Option<[f64; 3]> {
    let o = h.state().scene().objects.first()?;
    let c = o.world_bbox().center();
    Some([c.x, c.y, c.z])
}

pub fn gizmo_live_preview(r: &mut HarnessReport) {
    let mut h = f2_harness(Vec::new(), None, false);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();
    let c0 = f2_center(&h).unwrap_or([0.0; 3]);
    let d0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    let Some((start, dir)) = f2_handle_axis_start(&h, [1.0, 0.0, 0.0]) else {
        chk_name(r, "f43_live_preview_translate", false, Some(json!("X handle not found")));
        return;
    };
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
    });
    h.step();
    let total_px = 48.0f32;
    let steps = 6;
    let mut mid_centers = Vec::new();
    let mut mid_digests = Vec::new();
    let mut end_pos = start;
    for i in 1..=steps {
        let p = start + dir * (total_px * i as f32 / steps as f32);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
        end_pos = p;
        if i == 2 || i == 4 {
            mid_centers.push(f2_center(&h).unwrap_or([0.0; 3]));
            mid_digests.push(h.state().scene_digest());
        }
    }
    // NO release yet: model must already differ from start (live preview).
    let live_changed = mid_digests.iter().any(|d| *d != d0)
        && mid_centers.iter().any(|c| (c[0] - c0[0]).abs() > 1e-3);
    chk_name(r, "f43_live_preview_translate_before_release", live_changed,
        Some(json!({"before_center": c0, "mid_centers": mid_centers, "mid_digests_differ": mid_digests.iter().map(|d| *d != d0).collect::<Vec<_>>()})));

    // Release: one gesture -> exactly one undo step, existing wording.
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end_pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
    });
    h.run();
    let undo_after_release = h.state().engine().undo_depth();
    let status = h.state().status_message().to_string();
    let final_digest = h.state().scene_digest();
    let final_center = f2_center(&h).unwrap_or([0.0; 3]);
    chk_name(r, "f43_release_one_undo_step_and_result_copy",
        undo_after_release == undo0 + 1
            && status.starts_with("Moved \"Box 1\" by (")
            && final_digest != d0
            && (final_center[0] - c0[0]).abs() > 1e-3,
        Some(json!({"undo_before": undo0, "undo_after": undo_after_release, "status": status,
                    "center_before": c0, "center_after": final_center})));

    // One Ctrl+Z restores start pose; redo restores final.
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
    let after_undo_digest = h.state().scene_digest();
    chk_name(r, "f43_single_undo_restores_start_pose",
        after_undo_digest == d0 && f2_center(&h).map(|c| (c[0] - c0[0]).abs() < 1e-6).unwrap_or(false),
        Some(json!({"digest_restored": after_undo_digest == d0, "undo_depth": h.state().engine().undo_depth()})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y); h.run();
    chk_name(r, "f43_redo_restores_final_pose", h.state().scene_digest() == final_digest,
        Some(json!({"redo_restored": h.state().scene_digest() == final_digest})));

    // Spot-check Rotate and Scale live-preview + single undo.
    // Start from Box 1 selected after redo.
    let _ = f2_click_label(&mut h, "Rotate");
    let rd0 = h.state().scene_digest();
    let ru0 = h.state().engine().undo_depth();
    if let Some((rs, rdir)) = f2_handle_axis_start(&h, [1.0, 0.0, 0.0]) {
        h.input_mut().events.push(egui::Event::PointerMoved(rs));
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton { pos: rs, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.step();
        let mut live_rot = false;
        let mut rend = rs;
        for i in 1..=6 {
            rend = rs + rdir * (30.0 * i as f32 / 6.0);
            h.input_mut().events.push(egui::Event::PointerMoved(rend));
            h.step();
            if h.state().scene_digest() != rd0 { live_rot = true; }
        }
        let rot_live_ok = live_rot;
        h.input_mut().events.push(egui::Event::PointerButton { pos: rend, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        h.run();
        let rot_one = h.state().engine().undo_depth() == ru0 + 1;
        let rot_status = h.state().status_message().to_string();
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
        chk_name(r, "f43_live_preview_rotate_single_undo",
            rot_live_ok && rot_one && h.state().scene_digest() == rd0 && rot_status.starts_with("Rotated \"Box 1\""),
            Some(json!({"live_before_release": rot_live_ok, "undo_delta": h.state().engine().undo_depth() as i64 - ru0 as i64,
                        "status": rot_status, "restored": h.state().scene_digest() == rd0})));
    } else {
        chk_name(r, "f43_live_preview_rotate_single_undo", false, Some(json!("X handle missing (rotate)")));
    }
    let _ = f2_click_label(&mut h, "Scale");
    let sd0 = h.state().scene_digest();
    let su0 = h.state().engine().undo_depth();
    if let Some((ss, sdir)) = f2_handle_axis_start(&h, [1.0, 0.0, 0.0]) {
        h.input_mut().events.push(egui::Event::PointerMoved(ss));
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton { pos: ss, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.step();
        let mut live_scale = false;
        let mut send = ss;
        for i in 1..=6 {
            send = ss + sdir * (24.0 * i as f32 / 6.0);
            h.input_mut().events.push(egui::Event::PointerMoved(send));
            h.step();
            if h.state().scene_digest() != sd0 { live_scale = true; }
        }
        let scale_live_ok = live_scale;
        h.input_mut().events.push(egui::Event::PointerButton { pos: send, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        h.run();
        let scale_one = h.state().engine().undo_depth() == su0 + 1;
        let scale_status = h.state().status_message().to_string();
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
        chk_name(r, "f43_live_preview_scale_single_undo",
            scale_live_ok && scale_one && h.state().scene_digest() == sd0 && scale_status.starts_with("Scaled \"Box 1\""),
            Some(json!({"live_before_release": scale_live_ok, "undo_depth": h.state().engine().undo_depth(),
                        "status": scale_status, "restored": h.state().scene_digest() == sd0})));
    } else {
        chk_name(r, "f43_live_preview_scale_single_undo", false, Some(json!("X handle missing (scale)")));
    }

    // Escape during an active live drag cancels: restores pre-gesture pose, adds no undo step.
    // Fresh harness per mode (and drop the main harness first so only one kittest harness is live).
    drop(h);
    let mut cancel_results = Vec::new();
    let mut cancel_all = true;
    let mut cancel_no_undo_all = true;
    for mode in ["Move", "Rotate", "Scale"] {
        let mut hc = f2_harness(Vec::new(), None, false);
        hc.run();
        add_primitive(&mut hc, "Add Box");
        hc.run();
        let mode_key = match mode {
            "Move" => egui::Key::M,
            "Rotate" => egui::Key::R,
            _ => egui::Key::S,
        };
        hc.key_press(mode_key);
        hc.run();
        // New toolbar segments expose no AccessKit selected state; the exact
        // mode status copy proves the switch before the drag.
        let clicked = hc.state().status_message() == format!("{mode} mode.");
        let d_before = hc.state().scene_digest();
        let u_before = hc.state().engine().undo_depth();
        let c_before = f2_center(&hc);
        let sel_before = hc.state().scene().selection.clone();
        let Some((s, dir)) = f2_handle_axis_start(&hc, [1.0, 0.0, 0.0]) else {
            cancel_all = false;
            cancel_results.push(json!({"mode": mode, "handle": false}));
            continue;
        };
        hc.input_mut().events.push(egui::Event::PointerMoved(s));
        hc.step();
        hc.input_mut().events.push(egui::Event::PointerButton {
            pos: s, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
        });
        hc.step();
        let mut changed = false;
        let mut end = s;
        for i in 1..=6 {
            end = s + dir * (48.0 * i as f32 / 6.0);
            hc.input_mut().events.push(egui::Event::PointerMoved(end));
            hc.step();
            if hc.state().scene_digest() != d_before {
                changed = true;
            }
        }
        hc.key_press(egui::Key::Escape);
        hc.step();
        hc.input_mut().events.push(egui::Event::PointerButton {
            pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
        });
        hc.step();
        hc.run();
        let restored = hc.state().scene_digest() == d_before;
        let same_undo = hc.state().engine().undo_depth() == u_before;
        let same_center = f2_center(&hc)
            .zip(c_before)
            .map(|(c, b)| c.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-6))
            .unwrap_or(false);
        let undo_ok = same_undo && hc.state().status_message() == "Drag cancelled.";
        cancel_no_undo_all &= undo_ok;
        let ok = clicked && changed && restored && same_center && hc.state().scene().selection == sel_before;
        cancel_all &= ok;
        cancel_results.push(json!({"mode": mode, "clicked": clicked, "changed_before_escape": changed,
            "restored": restored, "undo_depth_unchanged": same_undo, "center_restored": same_center,
            "undo_before": u_before, "undo_after": hc.state().engine().undo_depth(),
            "sel_before": sel_before, "sel_after": hc.state().scene().selection.clone(),
            "status": hc.state().status_message()}));
    }
    chk_name(r, "f43_escape_cancels_restores_pose_all_modes", cancel_all, Some(json!(cancel_results)));
    chk_name(r, "f43_escape_cancel_no_spurious_undo_step", cancel_no_undo_all, Some(json!(cancel_results)));
}

// ---------------------------------------------------------------------------
// scale_axis_locks (D6 / check 46) + invalid numeric factor probes
// ---------------------------------------------------------------------------
pub fn scale_axis_locks(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("scale_locks");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings.json");
    let mut h = f2_harness(Vec::new(), Some(settings.clone()), false);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();
    // Phase 3.3 W-B replaces Lock X/Y/Z with a single `Lock proportions` toggle.
    // Baseline (Phase 3.2) runs the old per-axis lock assertions below; once W-B lands,
    // delegate to the new proportional-link case (Round 2 flip).
    if has_label(&h, "Lock proportions") {
        drop(h);
        crate::fix3::uniform_scale_link(r, out_dir);
        return;
    }
    let ext = |hh: &AppHarness| -> [f64; 3] {
        let e = hh.state().scene().objects[0].world_bbox().extents();
        [e.x, e.y, e.z]
    };
    let e0 = ext(&h);
    let locks_present = ["Lock X", "Lock Y", "Lock Z"].iter().all(|l| has_label(&h, l));
    let defaults_unchecked = ["Lock X", "Lock Y", "Lock Z"].iter().all(|l| f2_node_state(&h, l) == Some(false));
    let lock_default_states: Vec<Option<bool>> = ["Lock X", "Lock Y", "Lock Z"].iter().map(|l| f2_node_state(&h, l)).collect();
    chk_name(r, "f46_lock_checkboxes_present_unchecked", locks_present && defaults_unchecked,
        Some(json!({"present": locks_present, "states": lock_default_states})));
    if !locks_present {
        // Still run invalid-factor probes below before returning.
        f2_invalid_scale_probes(r, &mut h, e0);
        return;
    }
    // Put gizmo in Scale mode.
    let _ = f2_click_label(&mut h, "Scale");
    h.run();
    let lock_y_click = f2_click_label(&mut h, "Lock Y");
    let y_locked = f2_node_state(&h, "Lock Y");
    let sy_disabled = f2_node_disabled(&h, "Scale Y");
    chk_name(r, "f46_lock_y_disables_scale_y_field",
        lock_y_click && y_locked == Some(true) && sy_disabled == Some(true),
        Some(json!({"clicked": lock_y_click, "lock_y": y_locked, "scale_y_disabled": sy_disabled, "status": h.state().status_message()})));
    // Typing into disabled Scale Y must not change geometry.
    let d_before_field = h.state().scene_digest();
    let _ = fill_enter(&mut h, "Scale Y", "2");
    let e_after_field = ext(&h);
    chk_name(r, "f46_disabled_scale_y_ignores_typed_factor",
        h.state().scene_digest() == d_before_field && (e_after_field[1] - e0[1]).abs() < 1e-6,
        Some(json!({"before": e0, "after": e_after_field, "digest_same": h.state().scene_digest() == d_before_field})));

    // Drag X handle: X changes, Y unchanged; status lists only x.
    let d_pre_x = h.state().scene_digest();
    let handle_x = drag_handle_ui(&mut h, [1.0, 0.0, 0.0], 48.0);
    let e_x = ext(&h);
    let st_x = h.state().status_message().to_string();
    let exp_factor = 1.0 + 48.0 * 0.01;
    let status_ok = st_x == format!("Scaled \"Box 1\" (x) — factor {:.2}.", exp_factor);
    chk_name(r, "f46_drag_x_with_y_locked_scales_x_only_status_copy",
        handle_x && e_x[0] > e0[0] + 1e-3 && (e_x[1] - e0[1]).abs() < 1e-6 && (e_x[2] - e0[2]).abs() < 1e-6
            && h.state().scene_digest() != d_pre_x && status_ok,
        Some(json!({"handled": handle_x, "before": e0, "after": e_x, "status": st_x,
                    "expected": format!("Scaled \"Box 1\" (x) — factor {:.2}.", exp_factor)})));

    // Y handle must be hidden/non-interactive: dragging at its would-be location changes nothing.
    let e_pre_y = ext(&h);
    let d_pre_y = h.state().scene_digest();
    let _ = drag_handle_ui(&mut h, [0.0, 1.0, 0.0], 24.0);
    let e_y_try = ext(&h);
    chk_name(r, "f46_y_handle_hidden_inert_while_locked",
        (e_y_try[1] - e_pre_y[1]).abs() < 1e-6 && h.state().scene_digest() == d_pre_y,
        Some(json!({"before": e_pre_y, "after": e_y_try, "status": h.state().status_message()})));

    // Unlock Y -> field enabled, Y handle scales Y only.
    let unlock_click = f2_click_label(&mut h, "Lock Y");
    let y_unlocked = f2_node_state(&h, "Lock Y");
    let sy_enabled = f2_node_disabled(&h, "Scale Y").map(|d| !d);
    let e_pre_unlock_drag = ext(&h);
    let _ = drag_handle_ui(&mut h, [0.0, 1.0, 0.0], 24.0);
    let e_unlock = ext(&h);
    let st_unlock = h.state().status_message().to_string();
    let exp_unlock = 1.0 + 24.0 * 0.01;
    chk_name(r, "f46_unlock_restores_field_and_y_handle",
        unlock_click && y_unlocked == Some(false) && sy_enabled == Some(true)
            && (e_unlock[1] - e_pre_unlock_drag[1]).abs() > 1e-3
            && (e_unlock[0] - e_pre_unlock_drag[0]).abs() < 1e-6
            && st_unlock == format!("Scaled \"Box 1\" (y) — factor {:.2}.", exp_unlock),
        Some(json!({"unlocked": y_unlocked, "scale_y_enabled": sy_enabled,
                    "before": e_pre_unlock_drag, "after": e_unlock, "status": st_unlock,
                    "expected": format!("Scaled \"Box 1\" (y) — factor {:.2}.", exp_unlock)})));

    // Session-scoped: no lock keys persisted in settings.json.
    let settings_txt = std::fs::read_to_string(&settings).unwrap_or_default();
    let no_lock_persist = !settings_txt.to_lowercase().contains("lock");
    chk_name(r, "f46_locks_session_scoped_not_in_settings", no_lock_persist,
        Some(json!({"settings": settings_txt.trim()})));

    let e_cur = ext(&h);
    f2_invalid_scale_probes(r, &mut h, e_cur);
}

fn f2_invalid_scale_probes(r: &mut HarnessReport, h: &mut AppHarness, e_before: [f64; 3]) {
    let mut results = Vec::new();
    let mut all_ok = true;
    for bad in ["NaN", "0", "-1", "-2.5", "inf"] {
        // Reset status to a neutral Scale result with valid factor 1.0 before each hostile probe,
        // so a stale error message from the previous probe cannot mask a silently ignored value.
        let _ = fill_enter(h, "Scale X", "1");
        let before = h.state().scene_digest();
        let _ = fill_enter(h, "Scale X", bad);
        let after_digest = h.state().scene_digest();
        let e = h.state().scene().objects.first().map(|o| {
            let e = o.world_bbox().extents();
            [e.x, e.y, e.z]
        }).unwrap_or([0.0; 3]);
        let st = h.state().status_message().to_string();
        let sl = st.to_lowercase();
        let errorish = ["must", "positive", "greater", "invalid", "cannot", "number"].iter().any(|k| sl.contains(k));
        let unchanged = after_digest == before && (e[0] - e_before[0]).abs() < 1e-6;
        let alive = h.state().scene().objects.len() == 1;
        let ok = unchanged && alive && errorish && e.iter().all(|v| v.is_finite());
        all_ok &= ok;
        results.push(json!({"input": bad, "ok": ok, "unchanged": unchanged, "error_status": errorish, "status": st, "extents": e}));
    }
    chk_name(r, "robust_scale_nan_zero_negative_rejected", all_ok, Some(json!({"before_extents": e_before, "probes": results})));
}

fn drag_handle_ui(h: &mut AppHarness, axis: [f32; 3], dx: f32) -> bool {
    let Some((start, dir)) = f2_handle_axis_start(h, axis) else { return false; };
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
    });
    h.step();
    let steps = 24;
    for i in 1..=steps {
        let p = start + dir * (dx * i as f32 / steps as f32);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
    }
    let end = start + dir * dx;
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
    });
    h.run();
    true
}

// ---------------------------------------------------------------------------
// busy_indicator (D5 / check 45)
// ---------------------------------------------------------------------------
pub fn busy_indicator(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("busy_indicator");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // 160x160 grid cube = 307,200 triangles (≈25.8 MB binary STL) — in the requested 300k–1M range.
    let big = dir.join("busy_grid160.stl");
    if !big.is_file() {
        let mesh = grid_cube_mesh(160, 160.0);
        let bytes = fettle_io::stl::write_binary(&mesh);
        std::fs::write(&big, &bytes).unwrap();
    }
    let tris_expected = 307_200usize;
    let bytes = std::fs::metadata(&big).map(|m| m.len()).unwrap_or(0);
    let mut h = f2_harness(vec![big.to_string_lossy().into_owned()], Some(dir.join("settings.json")), false);
    h.run();
    // Open Import dialog via toolbar button (queued path -> Import STL — units).
    h.get_by_label("Import").click();
    h.run();
    let dialog_open = matches!(h.state().dialog, Some(Dialog::ImportStl(_)));
    // Click the dialog Import button without h.run(); step frame by frame to catch busy text.
    let clicked = if let Some(n) = enabled_node(&h, "Import") { n.click(); true } else { false };
    let t0 = Instant::now();
    let mut busy_seen = false;
    let mut busy_samples: Vec<String> = Vec::new();
    let mut settle = 0;
    let mut steps = 0usize;
    while steps < 1500 && t0.elapsed() < Duration::from_secs(75) {
        h.step();
        steps += 1;
        let st = h.state().status_message().to_string();
        let busy_label = f2_has_prefix(&h, "Importing…");
        if busy_label || st.contains("Importing…") || st.starts_with("Importing") {
            busy_seen = true;
            let sample = if st.contains("Importing") { st } else {
                f2_busy_text(&h, "Importing…").unwrap_or_else(|| "status-label:Importing…".to_string())
            };
            if !busy_samples.contains(&sample) && busy_samples.len() < 8 { busy_samples.push(sample); }
        }
        let busy = h.state().is_busy();
        if h.state().scene().objects.len() >= 1 && !busy && !busy_label {
            settle += 1;
            if settle >= 3 { break; }
        } else {
            settle = 0;
        }
        if !busy && !busy_label && h.state().scene().objects.is_empty() && steps > 60 {
            break;
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let objs = h.state().scene().objects.len();
    let final_status = h.state().status_message().to_string();
    let still_busy = h.state().is_busy() || f2_has_prefix(&h, "Importing…");
    let has_importing_format = busy_samples.iter().any(|s| {
        let t = s.trim();
        t.starts_with("Importing…") && (t.contains('%') || t.ends_with('s'))
    }) || has_label_contains(&h, "Importing…");
    chk_name(r, "f45_busy_import_phase_text_observed",
        dialog_open && clicked && busy_seen && has_importing_format,
        Some(json!({"dialog_open": dialog_open, "clicked": clicked, "busy_seen": busy_seen,
                    "samples": busy_samples, "steps": steps, "elapsed_ms": elapsed_ms})));
    chk_name(r, "f45_import_completes_and_busy_clears",
        objs >= 1 && !still_busy && !final_status.contains("Importing") && steps < 1500,
        Some(json!({"objects": objs, "still_busy": still_busy, "final_status": final_status,
                    "file_bytes": bytes, "expected_tris": tris_expected, "steps": steps, "elapsed_ms": elapsed_ms})));

    // Optional repair busy check on the same large fixture (if selected).
    let mut saw_repair_busy = false;
    let mut repair_samples = Vec::new();
    let repair_attempted = objs >= 1 && has_label(&h, "Modify");
    if repair_attempted {
        // Ensure first object selected.
        if h.state().scene().selection.is_empty() {
            if let Some(o) = h.state().scene().objects.first() {
                let name = o.name.clone();
                if let Some(n) = enabled_node(&h, &name) { n.click(); h.run(); }
            }
        }
        h.get_by_label("Modify").click(); h.run();
        let repair_clicked = if let Some(n) = enabled_node(&h, "Repair") { n.click(); true } else { false };
        if repair_clicked {
            let tr = Instant::now();
            let mut settle_r = 0;
            let mut rs = 0usize;
            while rs < 200_000 && tr.elapsed() < Duration::from_secs(60) {
                h.step();
                rs += 1;
                let st = h.state().status_message().to_string();
                let busy_label = f2_has_prefix(&h, "Repairing…");
                let busy = h.state().is_busy();
                if busy_label || busy || st.contains("Repairing") {
                    saw_repair_busy = true;
                    let sample = if st.contains("Repairing") { st } else {
                        f2_busy_text(&h, "Repairing…").unwrap_or_else(|| "status-label:Repairing…".to_string())
                    };
                    if !repair_samples.contains(&sample) && repair_samples.len() < 8 { repair_samples.push(sample); }
                }
                if !busy && !busy_label {
                    settle_r += 1;
                    if settle_r >= 4 { break; }
                } else { settle_r = 0; }
            }
        }
    }
    let repair_has_format = repair_samples.iter().any(|s| {
        let t = s.trim();
        t.starts_with("Repairing…") && (t.contains('%') || t.ends_with('s'))
    });
    chk_name(r, "f45_busy_repair_phase_text_reachable",
        repair_attempted && saw_repair_busy && repair_has_format,
        Some(json!({"attempted": repair_attempted, "busy_seen": saw_repair_busy,
                    "samples": repair_samples, "final_status": h.state().status_message(),
                    "objects": h.state().scene().objects.len()})));
    let repair_final_status = h.state().status_message().to_string();
    let repair_still_busy = h.state().is_busy() || f2_has_prefix(&h, "Repairing…");
    chk_name(r, "f45_repair_completes_and_busy_clears",
        repair_attempted && !repair_still_busy && !repair_final_status.contains("Repairing"),
        Some(json!({"still_busy": repair_still_busy, "final_status": repair_final_status,
                    "objects": h.state().scene().objects.len()})));
}

// ---------------------------------------------------------------------------
// deep_repair_offer (D4 / check 44)
// ---------------------------------------------------------------------------
pub fn deep_repair_offer(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("deep_repair");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // corpus/real/39160.stl: baseline repair ends Partially repaired with 1 blocking
    // self-intersection remaining (issues_remaining = 1) — exactly the deep-repair offer case.
    let fixture = repo_root().join("corpus/real/39160.stl");
    if !fixture.is_file() {
        let fallback = dir.join("single_tri.stl");
        let mesh = fettle_geom::Mesh {
            positions: vec![
                fettle_geom::Vec3::new(0.0, 0.0, 0.0),
                fettle_geom::Vec3::new(10.0, 0.0, 0.0),
                fettle_geom::Vec3::new(0.0, 10.0, 0.0),
            ],
            tris: vec![[0, 1, 2]],
        };
        std::fs::write(&fallback, fettle_io::stl::write_binary(&mesh)).unwrap();
        return f2_deep_repair_with_fixture(r, &dir, &fallback);
    }
    f2_deep_repair_with_fixture(r, &dir, &fixture);
}

fn f2_deep_repair_with_fixture(r: &mut HarnessReport, dir: &Path, fixture: &Path) {
    let mut h = f2_harness(vec![fixture.to_string_lossy().into_owned()], Some(dir.join("settings.json")), false);
    h.run();
    h.get_by_label("Import").click(); h.run();
    let imported = click_enabled(&mut h, "Import") && h.state().scene().objects.len() == 1;
    if imported {
        // Select object (import selects it) and open Modify > Repair.
        open_menu(&mut h, "Modify", "Repair");
        h.run();
    }
    let dialog_ok = matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
    let btn_present = has_label(&h, "Try deep repair (slower)");
    let close_present = has_label(&h, "Close");
    let dialog_text_ok = has_label_contains(&h, "Result:") && !has_label_contains(&h, "Already clean");
    chk_name(r, "f44_repair_report_offer_button_visible",
        imported && dialog_ok && btn_present && close_present && dialog_text_ok,
        Some(json!({"imported": imported, "dialog_open": dialog_ok, "button": btn_present,
                    "close": close_present, "honest_result": dialog_text_ok, "status": h.state().status_message()})));

    // Clean control: repair of a clean box must not show the deep button.
    let mut hc = f2_harness(Vec::new(), Some(dir.join("settings_clean.json")), false);
    hc.run();
    add_primitive(&mut hc, "Add Box"); hc.run();
    open_menu(&mut hc, "Modify", "Repair"); hc.run();
    let clean_no_button = !has_label(&hc, "Try deep repair (slower)")
        && (hc.state().dialog.is_none() || has_label(&hc, "Close"));
    chk_name(r, "f44_clean_or_fully_repaired_has_no_deep_button", clean_no_button,
        Some(json!({"dialog": format!("{:?}", hc.state().dialog), "status": hc.state().status_message()})));

    // If the button is present, clicking it must keep dialog open, show deep busy text,
    // then update the report in place honestly.
    if btn_present {
        let clicked = click_enabled(&mut h, "Try deep repair (slower)");
        let t0 = Instant::now();
        let mut deep_busy_seen = false;
        let mut deep_samples = Vec::new();
        let mut steps = 0usize;
        while steps < 1500 && t0.elapsed() < Duration::from_secs(60) {
            h.step();
            steps += 1;
            let st = h.state().status_message().to_string();
            let label_busy = f2_has_prefix(&h, "Deep repairing…");
            let busy = h.state().is_busy();
            if label_busy || busy || st.contains("Deep repairing") {
                deep_busy_seen = true;
                let s = if st.contains("Deep repairing") { st } else {
                    f2_busy_text(&h, "Deep repairing…").unwrap_or_else(|| "status-label:Deep repairing…".to_string())
                };
                if !deep_samples.contains(&s) && deep_samples.len() < 8 { deep_samples.push(s); }
            }
            if !busy && !label_busy && steps > 5 {
                // Wait until dialog updated/not busy; break after settle.
                let settle_ok = matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
                if settle_ok { break; }
            }
        }
        let dialog_still = matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
        let after_honest = has_label_contains(&h, "Result:") && !has_label_contains(&h, "Already clean");
        let deep_progress_format = deep_samples.iter().any(|s| s.starts_with("Deep repairing…"));
        chk_name(r, "f44_click_deep_runs_busy_and_updates_in_place",
            clicked && dialog_still && deep_busy_seen && deep_progress_format && after_honest,
            Some(json!({"clicked": clicked, "dialog_still_open": dialog_still, "busy_seen": deep_busy_seen,
                        "samples": deep_samples, "honest_after": after_honest,
                        "status": h.state().status_message(), "steps": steps})));
    } else {
        chk_name(r, "f44_click_deep_runs_busy_and_updates_in_place", false,
            Some(json!("awaiting engineer: Try deep repair (slower) button not present")));
    }
}

// ---------------------------------------------------------------------------
// combine_fallback_copy (D7 / check 47) — only applies if voxel fallback ships
// ---------------------------------------------------------------------------
pub fn combine_fallback_copy(r: &mut HarnessReport, out_dir: &Path, fettle_bin: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("combine_fallback");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.stl");
    let b = dir.join("b.stl");
    let ma = fettle_geom::shapes::box_mesh(fettle_geom::Vec3::new(0.0, 0.0, 0.0), fettle_geom::Vec3::splat(20.0));
    let mb = fettle_geom::shapes::box_mesh(fettle_geom::Vec3::new(10.0, 0.0, 0.0), fettle_geom::Vec3::splat(20.0));
    std::fs::write(&a, fettle_io::stl::write_binary(&ma)).unwrap();
    std::fs::write(&b, fettle_io::stl::write_binary(&mb)).unwrap();
    let merged = dir.join("merged.stl");
    let report = dir.join("merge_report.json");
    let out = Command::new(fettle_bin)
        .arg("combine").arg(&a).arg(&b).arg("--op").arg("merge")
        .arg("-o").arg(&merged).arg("--json").arg(&report)
        .output();
    let (exit_ok, notes, stdout) = match out {
        Ok(o) => {
            let notes: Vec<String> = std::fs::read(&report).ok()
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                .and_then(|v| v.get("notes").and_then(|n| n.as_array().cloned()))
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            let stdout = String::from_utf8_lossy(&o.stdout).to_string();
            (o.status.success(), notes, stdout)
        }
        Err(e) => (false, Vec::new(), format!("spawn error: {e}")),
    };
    let voxel_note = "Exact boolean failed — used voxel fallback (grid 0.1 mm; some detail loss).";
    let fallback_shipped = notes.iter().any(|n| n == voxel_note) || stdout.contains(voxel_note);
    if fallback_shipped {
        let report_note_ok = notes.iter().any(|n| n == voxel_note);
        chk_name(r, "f47_voxel_fallback_note_exact",
            exit_ok && merged.is_file() && report_note_ok,
            Some(json!({"exit_ok": exit_ok, "merged_exists": merged.is_file(), "notes": notes, "stdout": stdout})));
    } else {
        // No fallback note: exact boolean path. G0.2 only required if exact still errors.
        let exact_ok = exit_ok && merged.is_file();
        chk_name(r, "f47_voxel_fallback_not_applicable_exact_boolean_passed",
            exact_ok,
            Some(json!({"not_applicable": exact_ok,
                        "reason": "no voxel fallback note; exact boolean succeeded on overlapping boxes",
                        "exit_ok": exit_ok, "merged_exists": merged.is_file(), "notes": notes,
                        "stdout_tail": stdout.chars().rev().take(200).collect::<String>().chars().rev().collect::<String>()})));
    }
}

// ---------------------------------------------------------------------------
// Extra robustness probes (corrupt settings handled in pan_invert_toggle;
// invalid numeric scale handled in scale_axis_locks). This case covers focus
// guards / hostile UI states for the round.
// ---------------------------------------------------------------------------
pub fn fix2_robustness(r: &mut HarnessReport, out_dir: &Path) {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let dir = base.join("fix2_robustness");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Corrupt settings variants: no panic, Preferences opens, app functional.
    let mut ok = true;
    let mut det = Vec::new();
    for (i, body) in ["", "null", "[]", "{\"invert_pan\": \"yes\", \"navigation_preset\": 42}", "{\"invert_pan\": true, \"invert_pan\": false}"].iter().enumerate() {
        let p = dir.join(format!("s{i}.json"));
        std::fs::write(&p, body).unwrap();
        let mut h = f2_harness(Vec::new(), Some(p), false);
        h.run();
        add_primitive(&mut h, "Add Box"); h.run();
        let alive = h.state().scene().objects.len() == 1;
        ok &= alive;
        det.push(json!({"body": body, "alive": alive, "status": h.state().status_message()}));
    }
    chk_name(r, "robust_corrupt_settings_app_alive", ok, Some(json!(det)));

    // 2. M/R/S while a dialog is open and while typing: mode/status untouched.
    let mut h = f2_harness(Vec::new(), None, false);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();
    h.key_press(egui::Key::M); h.run();
    let st0 = h.state().status_message().to_string();
    let _ = fill_field(&mut h, "Scale X", "r");
    let st1 = h.state().status_message().to_string();
    let still_move = f2_node_state(&h, "Move");
    chk_name(r, "robust_shortcut_focus_guard",
        st0 == "Move mode." && st1 == st0 && still_move != Some(false) && f2_node_state(&h, "Rotate") != Some(true),
        Some(json!({"before": st0, "after_typing_r": st1, "move": still_move, "rotate": f2_node_state(&h, "Rotate")})));
    // 3. Empty scene: M/R/S no panic and clear selection / no dialog crash.
    let mut he = f2_harness(Vec::new(), None, false);
    he.run();
    for k in [egui::Key::M, egui::Key::R, egui::Key::S, egui::Key::Escape, egui::Key::Delete] {
        he.key_press(k); he.run();
    }
    chk_name(r, "robust_shortcuts_empty_scene_no_panic",
        he.state().scene().objects.is_empty(),
        Some(json!({"status": he.state().status_message()})));
    // 4. Escape when NOT dragging still clears selection (Round-3 Escape-guard regression).
    let mut hs = f2_harness(Vec::new(), None, false);
    hs.run();
    add_primitive(&mut hs, "Add Box"); hs.run();
    let sel_before_esc = hs.state().scene().selection.clone();
    hs.key_press(egui::Key::Escape); hs.run();
    chk_name(r, "robust_escape_without_drag_clears_selection",
        !sel_before_esc.is_empty() && hs.state().scene().selection.is_empty(),
        Some(json!({"sel_before": sel_before_esc, "sel_after": hs.state().scene().selection,
                    "status": hs.state().status_message()})));
}
