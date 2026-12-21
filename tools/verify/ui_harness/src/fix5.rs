//! Phase 3.5 independent investigation — invert-pan live checkbox toggle + gesture matrix.
//! Owned by @application-tester. Drives real Preferences dialog widgets via egui_kittest.

use crate::adapter::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::Harness as KHarness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type AppHarness = KHarness<'static, FettleApp>;

fn chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f5_abs(out_dir: &Path, sub: &str) -> PathBuf {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let d = base.join(sub);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn f5_harness(settings: Option<PathBuf>) -> AppHarness {
    KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                settings_path: settings.clone(),
                ..Default::default()
            })
        })
}

fn f5_cam_up_right(h: &AppHarness) -> ([f32; 3], [f32; 3]) {
    let (_, r, u) = h.state().camera.basis();
    (u, r)
}

fn f5_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn f5_node_checked(h: &AppHarness, label: &str) -> Option<bool> {
    let n = h.query_all_by_label(label).next()?;
    let a = n.accesskit_node();
    if let Some(sel) = a.is_selected() {
        return Some(sel);
    }
    let dbg = format!("{:?}", a.toggled());
    if dbg.contains("True") { Some(true) } else if dbg.contains("False") { Some(false) } else { None }
}

fn f5_open_prefs(h: &mut AppHarness) -> bool {
    if !has_label(h, "Edit") { return false; }
    h.get_by_label("Edit").click();
    h.run();
    let clicked = if let Some(n) = enabled_node(h, "Preferences…") { n.click(); h.run(); true } else { false };
    clicked && matches!(h.state().dialog, Some(Dialog::Preferences))
}

/// Click the real `Invert vertical camera motion (pan & orbit)` checkbox by AccessKit label, then close via `Close`.
fn f5_click_invert_and_close(h: &mut AppHarness) -> (bool, Option<bool>, bool, bool, String) {
    let opened = f5_open_prefs(h);
    if !opened {
        return (false, None, false, false, format!("{:?}", h.state().dialog));
    }
    let clicked = if let Some(n) = enabled_node(h, "Invert vertical camera motion (pan & orbit)") { n.click(); h.run(); true } else { false };
    let state = f5_node_checked(h, "Invert vertical camera motion (pan & orbit)");
    let applies = has_label_contains(h, "Applies immediately.");
    let still_open = matches!(h.state().dialog, Some(Dialog::Preferences));
    let close_clicked = if still_open { click_enabled(h, "Close") } else { false };
    h.run();
    let closed = !matches!(h.state().dialog, Some(Dialog::Preferences)) && !has_label(h, "Invert vertical camera motion (pan & orbit)");
    (clicked && close_clicked && closed, state, applies, closed, format!("{:?}", h.state().dialog))
}

/// Drag from viewport with given button/mods: 12 px horizontal to cross drag threshold, then dy vertical.
fn f5_pan(h: &mut AppHarness, button: egui::PointerButton, mods: Modifiers, dy: f32) -> Value {
    let vr = h.get_by_label("Viewport").rect();
    let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.46);
    h.input_mut().events.push(egui::Event::ModifiersChanged(mods));
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton { pos: p, button, pressed: true, modifiers: mods });
    h.step();
    let p_active = p + egui::Vec2::new(12.0, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(p_active));
    h.step();
    let before = h.state().camera.target;
    let (u, r) = f5_cam_up_right(h);
    let p_end = p_active + egui::Vec2::new(0.0, dy);
    for i in 1..=8 {
        let q = p_active + (p_end - p_active) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton { pos: p_end, button, pressed: false, modifiers: mods });
    h.step();
    h.input_mut().events.push(egui::Event::ModifiersChanged(Modifiers::NONE));
    h.run();
    let after = h.state().camera.target;
    let d = [after[0] - before[0], after[1] - before[1], after[2] - before[2]];
    json!({"before": before, "after": after, "delta": d,
           "up_dot": f5_dot(d, u), "right_dot": f5_dot(d, r),
           "delta_norm": (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()})
}

/// Plain RMB (no modifiers) vertical drag: Orbit in every preset.
fn f5_plain_rmb_drag(h: &mut AppHarness, dx: f32, dy: f32) -> Value {
    let vr = h.get_by_label("Viewport").rect();
    let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.46);
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let p_active = p + egui::Vec2::new(dx, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(p_active));
    h.step();
    let before_t = h.state().camera.target;
    let before_yaw = h.state().camera.yaw;
    let before_pitch = h.state().camera.pitch;
    let p_end = p_active + egui::Vec2::new(0.0, dy);
    for i in 1..=8 {
        let q = p_active + (p_end - p_active) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton { pos: p_end, button: egui::PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    h.run();
    let after_t = h.state().camera.target;
    let dt = [after_t[0] - before_t[0], after_t[1] - before_t[1], after_t[2] - before_t[2]];
    let target_norm = (dt[0] * dt[0] + dt[1] * dt[1] + dt[2] * dt[2]).sqrt();
    json!({"target_before": before_t, "target_after": after_t, "target_delta_norm": target_norm,
           "yaw_before": before_yaw, "yaw_after": h.state().camera.yaw,
           "d_yaw": h.state().camera.yaw - before_yaw,
           "pitch_before": before_pitch, "pitch_after": h.state().camera.pitch,
           "d_pitch": h.state().camera.pitch - before_pitch})
}

pub fn live_pan_toggle(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f5_abs(out_dir, "live_pan_toggle");
    let settings = dir.join("fusion_settings.json");
    let mut h = f5_harness(Some(settings.clone()));
    h.run();

    // 1. Default (missing settings): checked/inverted; Shift+RMB and Shift+MMB pan negative-up.
    let opened0 = f5_open_prefs(&mut h);
    let default_checked = f5_node_checked(&h, "Invert vertical camera motion (pan & orbit)");
    let copy_ok = has_label_contains(&h, "Applies immediately.");
    if matches!(h.state().dialog, Some(Dialog::Preferences)) {
        click_enabled(&mut h, "Close");
        h.run();
    }
    chk(r, "f5_prefs_default_checked_true", opened0 && default_checked == Some(true) && copy_ok,
        Some(json!({"opened": opened0, "checked": default_checked, "applies_copy": copy_ok})));

    let p_rmb_default = f5_pan(&mut h, egui::PointerButton::Secondary, Modifiers::SHIFT, 40.0);
    let p_mmb_default = f5_pan(&mut h, egui::PointerButton::Middle, Modifiers::SHIFT, 40.0);
    let v_rmb0 = p_rmb_default["up_dot"].as_f64().unwrap_or(0.0);
    let v_mmb0 = p_mmb_default["up_dot"].as_f64().unwrap_or(0.0);
    chk(r, "f5_fusion_default_shift_rmb_pan_negative_up",
        v_rmb0 < -1e-4 && p_rmb_default["right_dot"].as_f64().unwrap_or(1.0).abs() <= 1e-3,
        Some(p_rmb_default.clone()));
    chk(r, "f5_fusion_default_shift_mmb_pan_negative_up",
        v_mmb0 < -1e-4 && p_mmb_default["right_dot"].as_f64().unwrap_or(1.0).abs() <= 1e-3,
        Some(p_mmb_default.clone()));

    // 2. Plain RMB (no mods) = Orbit: vertical drag changes pitch, target unchanged.
    let orb0 = f5_plain_rmb_drag(&mut h, 0.0, 40.0);
    let dp0 = orb0["d_pitch"].as_f64().unwrap_or(0.0);
    chk(r, "f5_plain_rmb_is_orbit_target_unchanged",
        orb0["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-3 && dp0.abs() > 1e-4,
        Some(orb0.clone()));

    // 3. Live checkbox click OFF (through real Preferences widgets), close via Close; no reload.
    let (toggled_off, state_off, applies_off, closed_off, dlg_off) = f5_click_invert_and_close(&mut h);
    let file_after_off = std::fs::read_to_string(&settings).unwrap_or_default();
    chk(r, "f5_live_checkbox_click_off_closes_prefs",
        toggled_off && state_off == Some(false) && applies_off && closed_off
            && file_after_off.contains("\"invert_pan\": false"),
        Some(json!({"toggled": toggled_off, "checked_after": state_off, "applies_copy": applies_off,
                    "closed": closed_off, "dialog_state": dlg_off, "settings_file": file_after_off.trim()})));

    let p_rmb_off = f5_pan(&mut h, egui::PointerButton::Secondary, Modifiers::SHIFT, 40.0);
    let p_mmb_off = f5_pan(&mut h, egui::PointerButton::Middle, Modifiers::SHIFT, 40.0);
    let v_rmb1 = p_rmb_off["up_dot"].as_f64().unwrap_or(0.0);
    let v_mmb1 = p_mmb_off["up_dot"].as_f64().unwrap_or(0.0);
    chk(r, "f5_live_toggle_off_flips_shift_rmb_immediate",
        v_rmb1 > 1e-4 && (v_rmb1 * v_rmb0) < 0.0,
        Some(json!({"up_dot_on": v_rmb0, "up_dot_off": v_rmb1, "detail": p_rmb_off})));
    chk(r, "f5_live_toggle_off_flips_shift_mmb_immediate",
        v_mmb1 > 1e-4 && (v_mmb1 * v_mmb0) < 0.0,
        Some(json!({"up_dot_on": v_mmb0, "up_dot_off": v_mmb1, "detail": p_mmb_off})));

    // 4. Plain RMB orbit after flip: same direction/sign, target still unchanged.
    let orb1 = f5_plain_rmb_drag(&mut h, 0.0, 40.0);
    let dp1 = orb1["d_pitch"].as_f64().unwrap_or(0.0);
    chk(r, "f5_plain_rmb_orbit_vertical_flips_with_toggle",
        orb1["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-3
            && dp1.abs() > 1e-4 && dp0 * dp1 < 0.0,
        Some(json!({"orbit_default": orb0, "orbit_after_toggle_off": orb1})));

    // 5. Re-toggle ON live → flips back immediately.
    let (toggled_on, state_on, _applies_on, closed_on, _dlg_on) = f5_click_invert_and_close(&mut h);
    let p_rmb_on2 = f5_pan(&mut h, egui::PointerButton::Secondary, Modifiers::SHIFT, 40.0);
    let p_mmb_on2 = f5_pan(&mut h, egui::PointerButton::Middle, Modifiers::SHIFT, 40.0);
    let v_rmb2 = p_rmb_on2["up_dot"].as_f64().unwrap_or(0.0);
    let v_mmb2 = p_mmb_on2["up_dot"].as_f64().unwrap_or(0.0);
    chk(r, "f5_re_toggle_on_flips_back_immediate",
        toggled_on && state_on == Some(true) && closed_on && v_rmb2 < -1e-4 && v_mmb2 < -1e-4
            && (v_rmb2 * v_rmb1) < 0.0 && (v_mmb2 * v_mmb1) < 0.0,
        Some(json!({"clicked": toggled_on, "checked_after": state_on, "closed": closed_on,
                    "rmb_up_dot_off": v_rmb1, "rmb_up_dot_on2": v_rmb2,
                    "mmb_up_dot_off": v_mmb1, "mmb_up_dot_on2": v_mmb2})));
    drop(h);

    // 6. Missing + corrupt settings fallback = inverted true (fresh harnesses, no reload path).
    let missing = dir.join("missing.json");
    let mut hm = f5_harness(Some(missing));
    hm.run();
    let pm = f5_pan(&mut hm, egui::PointerButton::Middle, Modifiers::SHIFT, 40.0);
    chk(r, "f5_missing_settings_falls_back_inverted_true",
        pm["up_dot"].as_f64().unwrap_or(0.0) < -1e-4, Some(pm.clone()));
    let mut corrupt_details = Vec::new();
    let mut corrupt_ok = true;
    for (i, body) in ["{ not json", "{\"invert_pan\":\"garbage\"}", "{\"invert_pan\":123}"].iter().enumerate() {
        let p = dir.join(format!("corrupt_{i}.json"));
        std::fs::write(&p, body).unwrap();
        let mut hc = f5_harness(Some(p));
        hc.run();
        let pc = f5_pan(&mut hc, egui::PointerButton::Middle, Modifiers::SHIFT, 40.0);
        let v = pc["up_dot"].as_f64().unwrap_or(0.0);
        let ok = v < -1e-4;
        corrupt_ok &= ok;
        corrupt_details.push(json!({"body": body, "up_dot": v, "ok": ok}));
    }
    chk(r, "f5_corrupt_settings_fall_back_inverted_true", corrupt_ok, Some(json!(corrupt_details)));

    // 7. Blender preset (MMB only): Shift+MMB pan respects live toggle.
    let bset = dir.join("blender_settings.json");
    std::fs::write(&bset, r#"{"navigation_preset":"blender","invert_pan":true}"#).unwrap();
    let mut hb = f5_harness(Some(bset));
    hb.run();
    let pb_on = f5_pan(&mut hb, egui::PointerButton::Middle, Modifiers::SHIFT, 30.0);
    let (btog, bstate, _, bclosed, _) = f5_click_invert_and_close(&mut hb);
    let pb_off = f5_pan(&mut hb, egui::PointerButton::Middle, Modifiers::SHIFT, 30.0);
    let bv0 = pb_on["up_dot"].as_f64().unwrap_or(0.0);
    let bv1 = pb_off["up_dot"].as_f64().unwrap_or(0.0);
    chk(r, "f5_blender_shift_mmb_pan_respects_live_toggle",
        bv0 < -1e-4 && bv1 > 1e-4 && bv0 * bv1 < 0.0 && btog && bstate == Some(false) && bclosed,
        Some(json!({"preset": "blender", "gesture": "Shift+MMB", "up_dot_on": bv0, "up_dot_off": bv1,
                    "toggled": btog, "checked_after": bstate, "closed": bclosed,
                    "detail_on": pb_on, "detail_off": pb_off})));
    drop(hb);

    // 8. SolidWorks preset (MMB only): Ctrl+MMB pan respects live toggle.
    let sset = dir.join("solidworks_settings.json");
    std::fs::write(&sset, r#"{"navigation_preset":"solidworks","invert_pan":true}"#).unwrap();
    let mut hsw = f5_harness(Some(sset));
    hsw.run();
    let ps_on = f5_pan(&mut hsw, egui::PointerButton::Middle, Modifiers { ctrl: true, ..Default::default() }, 30.0);
    let (stog, sstate, _, sclosed, _) = f5_click_invert_and_close(&mut hsw);
    let ps_off = f5_pan(&mut hsw, egui::PointerButton::Middle, Modifiers { ctrl: true, ..Default::default() }, 30.0);
    let sv0 = ps_on["up_dot"].as_f64().unwrap_or(0.0);
    let sv1 = ps_off["up_dot"].as_f64().unwrap_or(0.0);
    chk(r, "f5_solidworks_ctrl_mmb_pan_respects_live_toggle",
        sv0 < -1e-4 && sv1 > 1e-4 && sv0 * sv1 < 0.0 && stog && sstate == Some(false) && sclosed,
        Some(json!({"preset": "solidworks", "gesture": "Ctrl+MMB", "up_dot_on": sv0, "up_dot_off": sv1,
                    "toggled": stog, "checked_after": sstate, "closed": sclosed,
                    "detail_on": ps_on, "detail_off": ps_off})));

    r.data = json!({
        "fusion": {"up_dot_default_rmb": v_rmb0, "up_dot_default_mmb": v_mmb0,
                   "up_dot_off_rmb": v_rmb1, "up_dot_off_mmb": v_mmb1,
                   "up_dot_on2_rmb": v_rmb2, "up_dot_on2_mmb": v_mmb2,
                   "orbit_default": orb0, "orbit_after_off": orb1},
        "blender": {"up_dot_on": bv0, "up_dot_off": bv1},
        "solidworks": {"up_dot_on": sv0, "up_dot_off": sv1}
    });
}

// ---------------------------------------------------------------------------
// D8: single invert preference covers orbit pitch; zoom unaffected.
// ---------------------------------------------------------------------------

fn f5_orbit_button(h: &mut AppHarness, button: egui::PointerButton, dx: f32, dy: f32) -> Value {
    let vr = h.get_by_label("Viewport").rect();
    let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.46);
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton { pos: p, button, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let p_active = p + egui::Vec2::new(12.0, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(p_active));
    h.step();
    let before_t = h.state().camera.target;
    let before_d = h.state().camera.distance;
    let before_yaw = h.state().camera.yaw;
    let before_pitch = h.state().camera.pitch;
    let p_end = p_active + egui::Vec2::new(dx, dy);
    for i in 1..=8 {
        let q = p_active + (p_end - p_active) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton { pos: p_end, button, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    h.run();
    let after_t = h.state().camera.target;
    let dt = [after_t[0] - before_t[0], after_t[1] - before_t[1], after_t[2] - before_t[2]];
    let target_delta = (dt[0] * dt[0] + dt[1] * dt[1] + dt[2] * dt[2]).sqrt();
    json!({"target_before": before_t, "target_after": after_t, "target_delta_norm": target_delta,
           "distance_before": before_d, "distance_after": h.state().camera.distance,
           "d_distance": h.state().camera.distance - before_d,
           "yaw_before": before_yaw, "yaw_after": h.state().camera.yaw,
           "d_yaw": h.state().camera.yaw - before_yaw,
           "pitch_before": before_pitch, "pitch_after": h.state().camera.pitch,
           "d_pitch": h.state().camera.pitch - before_pitch})
}

fn f5_wheel_zoom(h: &mut AppHarness, pos: egui::Pos2, dy: f32) -> Value {
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    h.step();
    let before_t = h.state().camera.target;
    let before_d = h.state().camera.distance;
    h.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::Vec2::new(0.0, dy),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    });
    h.step();
    h.run();
    let after_t = h.state().camera.target;
    json!({"distance_before": before_d, "distance_after": h.state().camera.distance,
           "d_distance": h.state().camera.distance - before_d,
           "target_before": before_t, "target_after": after_t,
           "target_shift": ((after_t[0]-before_t[0]).powi(2)+(after_t[1]-before_t[1]).powi(2)+(after_t[2]-before_t[2]).powi(2)).sqrt()})
}

fn f5_mmb_zoom(h: &mut AppHarness, dy: f32) -> Value {
    let vr = h.get_by_label("Viewport").rect();
    let p = egui::pos2(vr.left() + vr.width() * 0.58, vr.top() + vr.height() * 0.54);
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Middle, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let p_active = p + egui::Vec2::new(12.0, 0.0);
    h.input_mut().events.push(egui::Event::PointerMoved(p_active));
    h.step();
    let before_t = h.state().camera.target;
    let before_d = h.state().camera.distance;
    let p_end = p_active + egui::Vec2::new(0.0, dy);
    for i in 1..=8 {
        let q = p_active + (p_end - p_active) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton { pos: p_end, button: egui::PointerButton::Middle, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    h.run();
    let after_t = h.state().camera.target;
    json!({"distance_before": before_d, "distance_after": h.state().camera.distance,
           "d_distance": h.state().camera.distance - before_d,
           "target_before": before_t, "target_after": after_t,
           "target_shift": ((after_t[0]-before_t[0]).powi(2)+(after_t[1]-before_t[1]).powi(2)+(after_t[2]-before_t[2]).powi(2)).sqrt()})
}

fn f5_close_prefs_if_open(h: &mut AppHarness) {
    if matches!(h.state().dialog, Some(Dialog::Preferences)) {
        click_enabled(h, "Close");
        h.run();
    }
}

pub fn live_invert_orbit(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f5_abs(out_dir, "live_invert_orbit");
    let settings = dir.join("fusion_settings.json");
    let label = "Invert vertical camera motion (pan & orbit)";
    let old_label = "Invert pan (up-down)";
    let mut h = f5_harness(Some(settings.clone()));
    h.run();

    // 1. New label exact, old label absent, default checked, position below preset hint/above Applies immediately.
    let opened = f5_open_prefs(&mut h);
    let new_present = has_label(&h, label);
    let old_absent = !has_label(&h, old_label);
    let default_checked = f5_node_checked(&h, label);
    let applies_present = has_label_contains(&h, "Applies immediately.");
    let label_rect = h.query_all_by_label(label).next().map(|n| n.rect());
    let note_rect = h.query_all_by_label("Applies immediately.").next().map(|n| n.rect());
    let order_ok = match (label_rect, note_rect) {
        (Some(l), Some(n)) => l.top() < n.top(),
        _ => false,
    };
    let lr = label_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]);
    let nr = note_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]);
    chk(r, "f5_d8_prefs_label_new_exact_old_absent_default_checked",
        opened && new_present && old_absent && default_checked == Some(true) && applies_present && order_ok,
        Some(json!({"opened": opened, "new_label": label, "new_present": new_present, "old_label_absent": old_absent,
                    "checked": default_checked, "applies_immediately": applies_present,
                    "label_above_applies_note": order_ok,
                    "label_rect": lr, "note_rect": nr})));
    f5_close_prefs_if_open(&mut h);

    // 2. Default ON: plain RMB vertical drag dy=+40 → inverted pitch (positive d_pitch per D8).
    let base_pitch = h.state().camera.pitch;
    let orb_on = f5_orbit_button(&mut h, egui::PointerButton::Secondary, 0.0, 40.0);
    let dp_on = orb_on["d_pitch"].as_f64().unwrap_or(0.0);
    chk(r, "f5_d8_orbit_vertical_on_inverted_pitch_positive_target_fixed",
        dp_on > 1e-4 && orb_on["d_yaw"].as_f64().unwrap_or(1.0).abs() <= 1e-4
            && orb_on["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-4
            && orb_on["d_distance"].as_f64().unwrap_or(1.0).abs() <= 1e-4,
        Some(json!({"baseline_pitch": base_pitch, "detail": orb_on})));

    // Horizontal-only plain RMB orbit (dx=+40, dy=0) with toggle ON.
    let hor_on = f5_orbit_button(&mut h, egui::PointerButton::Secondary, 40.0, 0.0);
    let dyaw_on = hor_on["d_yaw"].as_f64().unwrap_or(0.0);
    chk(r, "f5_d8_orbit_horizontal_yaw_unchanged_by_toggle_on",
        dyaw_on.abs() > 1e-4 && hor_on["d_pitch"].as_f64().unwrap_or(1.0).abs() <= 1e-4
            && hor_on["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-4,
        Some(hor_on.clone()));

    // 3. Live toggle OFF via real checkbox + Close: plain RMB pitch flips negative (natural grab).
    let (toggled_off, state_off, _applies_off, closed_off, _dlg_off) = f5_click_invert_and_close(&mut h);
    let file_off = std::fs::read_to_string(&settings).unwrap_or_default();
    let orb_off = f5_orbit_button(&mut h, egui::PointerButton::Secondary, 0.0, 40.0);
    let dp_off = orb_off["d_pitch"].as_f64().unwrap_or(0.0);
    chk(r, "f5_d8_live_toggle_off_flips_orbit_pitch_negative",
        toggled_off && state_off == Some(false) && closed_off && file_off.contains("\"invert_pan\": false")
            && dp_off < -1e-4 && dp_on * dp_off < 0.0
            && orb_off["d_yaw"].as_f64().unwrap_or(1.0).abs() <= 1e-4
            && orb_off["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-4
            && orb_off["d_distance"].as_f64().unwrap_or(1.0).abs() <= 1e-4,
        Some(json!({"toggled": toggled_off, "checked_after": state_off, "closed": closed_off,
                    "settings_file": file_off.trim(),
                    "d_pitch_on": dp_on, "detail_off": orb_off})));

    // Horizontal-only orbit with toggle OFF: same yaw sign/magnitude as ON.
    let hor_off = f5_orbit_button(&mut h, egui::PointerButton::Secondary, 40.0, 0.0);
    let dyaw_off = hor_off["d_yaw"].as_f64().unwrap_or(0.0);
    chk(r, "f5_d8_orbit_horizontal_yaw_same_when_toggle_off",
        dyaw_off * dyaw_on > 0.0 && (dyaw_off - dyaw_on).abs() < 1e-3
            && hor_off["d_pitch"].as_f64().unwrap_or(1.0).abs() <= 1e-4,
        Some(json!({"d_yaw_on": dyaw_on, "d_yaw_off": dyaw_off, "detail_off": hor_off})));
    drop(h);

    // 4. Relaunch with persisted false → checkbox unchecked + orbit natural; then re-toggle ON live.
    let mut h2 = f5_harness(Some(settings.clone()));
    h2.run();
    let opened2 = f5_open_prefs(&mut h2);
    let reloaded_checked = f5_node_checked(&h2, label);
    f5_close_prefs_if_open(&mut h2);
    let orb_reload_off = f5_orbit_button(&mut h2, egui::PointerButton::Secondary, 0.0, 40.0);
    let dp_reload_off = orb_reload_off["d_pitch"].as_f64().unwrap_or(0.0);
    let (re_toggled, re_state, _, re_closed, _) = f5_click_invert_and_close(&mut h2);
    let orb_on2 = f5_orbit_button(&mut h2, egui::PointerButton::Secondary, 0.0, 40.0);
    let dp_on2 = orb_on2["d_pitch"].as_f64().unwrap_or(0.0);
    chk(r, "f5_d8_persist_relaunch_false_then_live_retoggle_on_flips_back",
        opened2 && reloaded_checked == Some(false) && dp_reload_off < -1e-4 && dp_on * dp_reload_off < 0.0
            && re_toggled && re_state == Some(true) && re_closed && dp_on2 > 1e-4 && dp_on2 * dp_reload_off < 0.0,
        Some(json!({"reloaded_checked": reloaded_checked, "d_pitch_reloaded_off": dp_reload_off,
                    "d_pitch_after_live_on": dp_on2, "re_toggled": re_toggled, "checked_after": re_state})));

    // 5. Zoom unaffected: identical distance/target changes with toggle ON vs OFF (fresh harnesses).
    let set_on = dir.join("zoom_on.json");
    let set_off = dir.join("zoom_off.json");
    std::fs::write(&set_on, r#"{"navigation_preset":"fusion","invert_pan":true}"#).unwrap();
    std::fs::write(&set_off, r#"{"navigation_preset":"fusion","invert_pan":false}"#).unwrap();
    let mut hz_on = f5_harness(Some(set_on));
    hz_on.run();
    let vr = hz_on.get_by_label("Viewport").rect();
    let zoom_pos = egui::pos2(vr.left() + vr.width() * 0.33, vr.top() + vr.height() * 0.37);
    let wheel_on = f5_wheel_zoom(&mut hz_on, zoom_pos, 3.0);
    let mmb_on = f5_mmb_zoom(&mut hz_on, 40.0);
    let mut hz_off = f5_harness(Some(set_off));
    hz_off.run();
    let wheel_off = f5_wheel_zoom(&mut hz_off, zoom_pos, 3.0);
    let mmb_off = f5_mmb_zoom(&mut hz_off, 40.0);
    let d1 = wheel_on["d_distance"].as_f64().unwrap_or(0.0);
    let d2 = wheel_off["d_distance"].as_f64().unwrap_or(0.0);
    let m1 = mmb_on["d_distance"].as_f64().unwrap_or(0.0);
    let m2 = mmb_off["d_distance"].as_f64().unwrap_or(0.0);
    let shift_close = |a: &Value, b: &Value| {
        (a["target_shift"].as_f64().unwrap_or(99.0) - b["target_shift"].as_f64().unwrap_or(0.0)).abs() < 1e-4
    };
    chk(r, "f5_d8_zoom_wheel_and_mmb_distance_identical_on_off",
        d1.abs() > 1e-4 && (d1 - d2).abs() < 1e-4 && m1.abs() > 1e-4 && (m1 - m2).abs() < 1e-4
            && shift_close(&wheel_on, &wheel_off) && shift_close(&mmb_on, &mmb_off),
        Some(json!({"wheel_on": wheel_on, "wheel_off": wheel_off,
                    "mmb_on": mmb_on, "mmb_off": mmb_off})));
    drop(hz_on);
    drop(hz_off);

    // 6. Blender / SolidWorks orbit gestures (plain MMB) flip pitch with live toggle.
    for (preset, tag) in [("blender", "blender"), ("solidworks", "solidworks")] {
        let ps = dir.join(format!("{tag}_orbit_settings.json"));
        std::fs::write(&ps, format!(r#"{{"navigation_preset":"{preset}","invert_pan":true}}"#)).unwrap();
        let mut hp = f5_harness(Some(ps));
        hp.run();
        let o_on = f5_orbit_button(&mut hp, egui::PointerButton::Middle, 0.0, 40.0);
        let p_on = o_on["d_pitch"].as_f64().unwrap_or(0.0);
        let (tg, st, _, cl, _) = f5_click_invert_and_close(&mut hp);
        let o_off = f5_orbit_button(&mut hp, egui::PointerButton::Middle, 0.0, 40.0);
        let p_off = o_off["d_pitch"].as_f64().unwrap_or(0.0);
        chk(r, &format!("f5_d8_{tag}_plain_mmb_orbit_pitch_flips_live"),
            p_on > 1e-4 && p_off < -1e-4 && p_on * p_off < 0.0 && tg && st == Some(false) && cl
                && o_off["target_delta_norm"].as_f64().unwrap_or(1.0) <= 1e-4,
            Some(json!({"preset": preset, "gesture": "plain MMB (orbit)", "d_pitch_on": p_on,
                        "d_pitch_off": p_off, "toggled": tg, "checked_after": st, "closed": cl,
                        "detail_on": o_on, "detail_off": o_off})));
    }

    r.data = json!({
        "label": {"new": label, "new_present": new_present, "old_label_absent": old_absent,
                  "checked_default": default_checked, "label_above_applies_note": order_ok},
        "fusion": {"baseline_pitch": base_pitch,
                   "d_pitch_on": dp_on, "d_pitch_off": dp_off, "d_pitch_on2": dp_on2,
                   "d_yaw_on": dyaw_on, "d_yaw_off": dyaw_off,
                   "detail_on": orb_on, "detail_off": orb_off},
        "zoom": {"wheel_on": wheel_on, "wheel_off": wheel_off, "mmb_on": mmb_on, "mmb_off": mmb_off}
    });
}
