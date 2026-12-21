// SPDX-License-Identifier: MIT
//! Phase 3.5 invert-pan investigation.
//!
//! Live-toggle proof through the real Preferences dialog widgets: open
//! `Edit ▸ Preferences…`, click the `Invert pan (up-down)` checkbox, close the
//! dialog and immediately pan with Shift+RMB and Shift+MMB without reload —
//! direction must flip, then flip back on re-check. Also proves plain RMB in
//! Fusion 360 is Orbit and is unaffected by the invert-pan preference (H2).

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp, NavAction, NavPreset, resolve_nav};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p35-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn harness(settings_path: PathBuf) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                settings_path: Some(settings_path.clone()),
                ..Default::default()
            })
        })
}

fn enabled_node<'a>(
    h: &'a Harness<'static, FettleApp>,
    label: &'a str,
) -> Option<egui_kittest::Node<'a>> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    let mut enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    if let Some(pos) = enabled
        .iter()
        .position(|n| n.accesskit_node().role() == egui::Role::Button)
    {
        return Some(enabled.swap_remove(pos));
    }
    enabled.into_iter().next()
}

fn node_toggled(h: &Harness<'static, FettleApp>, label: &str) -> Option<bool> {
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

fn open_preferences(h: &mut Harness<'static, FettleApp>) -> bool {
    h.get_by_label("Edit").click();
    h.run();
    if let Some(n) = enabled_node(h, "Preferences…") {
        n.click();
        h.run();
    }
    matches!(h.state().dialog, Some(Dialog::Preferences))
}

fn close_preferences(h: &mut Harness<'static, FettleApp>) {
    enabled_node(h, "Close")
        .expect("Preferences Close button")
        .click();
    h.run();
    assert_eq!(h.state().dialog, None);
}

fn click_invert_checkbox(h: &mut Harness<'static, FettleApp>) {
    let n = enabled_node(h, "Invert pan (up-down)").expect("Invert pan checkbox");
    n.click();
    h.run();
    assert!(
        matches!(h.state().dialog, Some(Dialog::Preferences)),
        "Preferences must stay open after toggling"
    );
}

fn vp_rect(h: &Harness<'static, FettleApp>) -> egui::Rect {
    h.get_by_label("Viewport").rect()
}

fn set_mods(h: &mut Harness<'static, FettleApp>, m: Modifiers) {
    h.input_mut().events.push(egui::Event::ModifiersChanged(m));
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

struct PanResult {
    before: [f32; 3],
    after: [f32; 3],
    up_dot: f32,
    right_dot: f32,
}

/// Shift + button vertical pan drag (`dy > 0` = pointer dragged down).
fn vertical_pan(
    h: &mut Harness<'static, FettleApp>,
    button: egui::PointerButton,
    dy: f32,
) -> PanResult {
    let vr = vp_rect(h);
    let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.42);
    let (_, r, u) = h.state().camera.basis();
    let before = h.state().camera.target;
    set_mods(h, Modifiers::SHIFT);
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: p,
        button,
        pressed: true,
        modifiers: Modifiers::SHIFT,
    });
    h.step();
    let end = p + egui::Vec2::new(0.0, dy);
    for i in 1..=8 {
        let q = p + (end - p) * (i as f32 / 8.0);
        h.input_mut().events.push(egui::Event::PointerMoved(q));
        h.step();
    }
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end,
        button,
        pressed: false,
        modifiers: Modifiers::SHIFT,
    });
    h.step();
    set_mods(h, Modifiers::NONE);
    h.run();
    let after = h.state().camera.target;
    let d = [
        after[0] - before[0],
        after[1] - before[1],
        after[2] - before[2],
    ];
    PanResult {
        before,
        after,
        up_dot: dot3(d, u),
        right_dot: dot3(d, r),
    }
}

#[test]
fn live_checkbox_click_flips_both_shift_pan_gestures_without_reload() {
    let dir = tmpdir("live");
    let settings = dir.join("settings.json");
    let mut h = harness(settings.clone());
    h.run();
    assert!(h.state().invert_pan(), "default must be inverted (checked)");

    // Open the real Preferences dialog through Edit -> Preferences….
    assert!(open_preferences(&mut h));
    assert_eq!(node_toggled(&h, "Invert pan (up-down)"), Some(true));
    close_preferences(&mut h);

    // Pre-toggle: default inverted -> dragging down moves target along -up.
    let rmb0 = vertical_pan(&mut h, egui::PointerButton::Secondary, 40.0);
    let mmb0 = vertical_pan(&mut h, egui::PointerButton::Middle, 40.0);
    assert!(
        rmb0.up_dot < -1e-4 && rmb0.right_dot.abs() < 1e-3,
        "default Shift+RMB down should pan -up: up={} right={}",
        rmb0.up_dot,
        rmb0.right_dot
    );
    assert!(
        mmb0.up_dot < -1e-4 && mmb0.right_dot.abs() < 1e-3,
        "default Shift+MMB down should pan -up: up={} right={}",
        mmb0.up_dot,
        mmb0.right_dot
    );
    assert!(
        (rmb0.after[0] - rmb0.before[0]).abs()
            + (rmb0.after[1] - rmb0.before[1]).abs()
            + (rmb0.after[2] - rmb0.before[2]).abs()
            > 1e-3
    );

    eprintln!(
        "PAN pre-toggle (invert=true): Shift+RMB up_dot={:.6} right_dot={:.6}; Shift+MMB up_dot={:.6} right_dot={:.6}",
        rmb0.up_dot, rmb0.right_dot, mmb0.up_dot, mmb0.right_dot
    );

    // Live toggle OFF through the actual checkbox widget.
    assert!(open_preferences(&mut h));
    click_invert_checkbox(&mut h);
    assert!(
        !h.state().invert_pan(),
        "checkbox click must update app state"
    );
    assert_eq!(node_toggled(&h, "Invert pan (up-down)"), Some(false));
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&settings).expect("settings saved")).unwrap();
    assert_eq!(saved.get("invert_pan"), Some(&serde_json::json!(false)));
    close_preferences(&mut h);

    // No reload: both Shift gestures now move target along +up (direction flipped).
    let rmb1 = vertical_pan(&mut h, egui::PointerButton::Secondary, 40.0);
    let mmb1 = vertical_pan(&mut h, egui::PointerButton::Middle, 40.0);
    assert!(
        rmb1.up_dot > 1e-4 && rmb1.right_dot.abs() < 1e-3 && rmb1.up_dot * rmb0.up_dot < 0.0,
        "unchecked Shift+RMB must flip: before={} after={}",
        rmb0.up_dot,
        rmb1.up_dot
    );
    assert!(
        mmb1.up_dot > 1e-4 && mmb1.right_dot.abs() < 1e-3 && mmb1.up_dot * mmb0.up_dot < 0.0,
        "unchecked Shift+MMB must flip: before={} after={}",
        mmb0.up_dot,
        mmb1.up_dot
    );

    eprintln!(
        "PAN unchecked (invert=false): Shift+RMB up_dot={:.6} right_dot={:.6}; Shift+MMB up_dot={:.6} right_dot={:.6}",
        rmb1.up_dot, rmb1.right_dot, mmb1.up_dot, mmb1.right_dot
    );

    // Re-check through the real checkbox widget: flips back and persists.
    assert!(open_preferences(&mut h));
    click_invert_checkbox(&mut h);
    assert!(h.state().invert_pan());
    assert_eq!(node_toggled(&h, "Invert pan (up-down)"), Some(true));
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&settings).expect("settings saved")).unwrap();
    assert_eq!(saved.get("invert_pan"), Some(&serde_json::json!(true)));
    close_preferences(&mut h);
    let rmb2 = vertical_pan(&mut h, egui::PointerButton::Secondary, 40.0);
    let mmb2 = vertical_pan(&mut h, egui::PointerButton::Middle, 40.0);
    assert!(
        rmb2.up_dot < -1e-4 && rmb2.up_dot * rmb1.up_dot < 0.0,
        "rechecked Shift+RMB must flip back: {} vs {}",
        rmb2.up_dot,
        rmb1.up_dot
    );
    assert!(
        mmb2.up_dot < -1e-4 && mmb2.up_dot * mmb1.up_dot < 0.0,
        "rechecked Shift+MMB must flip back: {} vs {}",
        mmb2.up_dot,
        mmb1.up_dot
    );

    eprintln!(
        "PAN rechecked (invert=true): Shift+RMB up_dot={:.6}; Shift+MMB up_dot={:.6}",
        rmb2.up_dot, mmb2.up_dot
    );

    // Settings round-trip: new app instance reloads checked + inverted pan.
    drop(h);
    let mut h2 = harness(settings.clone());
    h2.run();
    assert!(h2.state().invert_pan());
    assert!(open_preferences(&mut h2));
    assert_eq!(node_toggled(&h2, "Invert pan (up-down)"), Some(true));
    close_preferences(&mut h2);
    let reloaded = vertical_pan(&mut h2, egui::PointerButton::Middle, 40.0);
    assert!(
        reloaded.up_dot < -1e-4,
        "reloaded default should stay inverted: {}",
        reloaded.up_dot
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn plain_rmb_is_orbit_in_fusion_and_unaffected_by_invert_preference() {
    use egui::PointerButton::{Middle, Secondary};
    // Exact nav.rs bindings for Fusion 360:
    //   Secondary (RMB): Shift => Pan, else Orbit
    //   Middle (MMB):    Shift => Pan, else ZoomDrag
    let plain = Modifiers::NONE;
    let shift = Modifiers::SHIFT;
    assert_eq!(
        resolve_nav(NavPreset::Fusion360, Secondary, plain, true),
        NavAction::Orbit
    );
    assert_eq!(
        resolve_nav(NavPreset::Fusion360, Secondary, shift, true),
        NavAction::Pan
    );
    assert_eq!(
        resolve_nav(NavPreset::Fusion360, Middle, plain, true),
        NavAction::ZoomDrag
    );
    assert_eq!(
        resolve_nav(NavPreset::Fusion360, Middle, shift, true),
        NavAction::Pan
    );

    let dir = tmpdir("orbit");
    let settings = dir.join("settings.json");
    let mut h = harness(settings);
    h.run();
    let vr = vp_rect(&h);

    let plain_rmb_orbit =
        |h: &mut Harness<'static, FettleApp>| -> ([f32; 3], [f32; 3], f32, f32, f32) {
            let p = egui::pos2(vr.left() + vr.width() * 0.42, vr.top() + vr.height() * 0.42);
            let before = h.state().camera.target;
            let yaw0 = h.state().camera.yaw;
            let pitch0 = h.state().camera.pitch;
            let dist0 = h.state().camera.distance;
            set_mods(h, Modifiers::NONE);
            h.input_mut().events.push(egui::Event::PointerMoved(p));
            h.step();
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: p,
                button: Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            });
            h.step();
            let end = p + egui::Vec2::new(0.0, 30.0);
            for i in 1..=8 {
                let q = p + (end - p) * (i as f32 / 8.0);
                h.input_mut().events.push(egui::Event::PointerMoved(q));
                h.step();
            }
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: end,
                button: Secondary,
                pressed: false,
                modifiers: Modifiers::NONE,
            });
            h.step();
            h.run();
            let c = &h.state().camera;
            (
                c.target,
                before,
                c.yaw - yaw0,
                c.pitch - pitch0,
                c.distance - dist0,
            )
        };

    // Default (invert_pan true): plain RMB orbits around a fixed target.
    let (target_a, target_before_a, dyaw_a, dpitch_a, ddist_a) = plain_rmb_orbit(&mut h);
    assert!(
        dot3(
            [
                target_a[0] - target_before_a[0],
                target_a[1] - target_before_a[1],
                target_a[2] - target_before_a[2]
            ],
            [1.0, 1.0, 1.0]
        )
        .abs()
            < 1e-4,
        "orbit must not pan the target"
    );
    assert!(dyaw_a.abs() < 1e-4, "vertical-only drag should not yaw");
    assert!(
        dpitch_a.abs() > 0.1,
        "plain RMB vertical drag must change pitch"
    );
    assert!(ddist_a.abs() < 1e-4, "orbit must not zoom");

    eprintln!(
        "ORBIT plain RMB (invert=true): yaw_delta={:.6} pitch_delta={:.6} dist_delta={:.6} target=({:.3},{:.3},{:.3})->({:.3},{:.3},{:.3})",
        dyaw_a,
        dpitch_a,
        ddist_a,
        target_before_a[0],
        target_before_a[1],
        target_before_a[2],
        target_a[0],
        target_a[1],
        target_a[2]
    );

    // Toggle invert_pan OFF through the real Preferences checkbox.
    assert!(open_preferences(&mut h));
    click_invert_checkbox(&mut h);
    assert!(!h.state().invert_pan());
    close_preferences(&mut h);

    // Same plain RMB drag: orbit pitch delta identical; invert_pan has no effect.
    let (target_c, target_before_c, dyaw_c, dpitch_c, ddist_c) = plain_rmb_orbit(&mut h);
    assert!(
        dot3(
            [
                target_c[0] - target_before_c[0],
                target_c[1] - target_before_c[1],
                target_c[2] - target_before_c[2]
            ],
            [1.0, 1.0, 1.0]
        )
        .abs()
            < 1e-4,
        "unchecked invert_pan must not make plain RMB pan"
    );
    assert!(
        (dyaw_c - dyaw_a).abs() < 1e-5
            && (dpitch_c - dpitch_a).abs() < 1e-5
            && (ddist_c - ddist_a).abs() < 1e-5,
        "plain RMB orbit delta changed with invert_pan: before=({dyaw_a},{dpitch_a},{ddist_a}) after=({dyaw_c},{dpitch_c},{ddist_c})"
    );
    eprintln!(
        "ORBIT plain RMB (invert=false): yaw_delta={:.6} pitch_delta={:.6} dist_delta={:.6} target=({:.3},{:.3},{:.3})->({:.3},{:.3},{:.3})",
        dyaw_c,
        dpitch_c,
        ddist_c,
        target_before_c[0],
        target_before_c[1],
        target_before_c[2],
        target_c[0],
        target_c[1],
        target_c[2]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_or_missing_settings_fallback_to_inverted_default() {
    let dir = tmpdir("fallback");
    let missing = dir.join("missing.json");
    let mut h = harness(missing);
    h.run();
    assert!(h.state().invert_pan());
    assert!(open_preferences(&mut h));
    assert_eq!(node_toggled(&h, "Invert pan (up-down)"), Some(true));
    close_preferences(&mut h);
    let v = vertical_pan(&mut h, egui::PointerButton::Middle, 40.0).up_dot;
    assert!(v < -1e-4, "missing settings should pan inverted: {v}");

    for (i, body) in [
        "",
        "null",
        "[]",
        "{ not json",
        r#"{"invert_pan":"garbage"}"#,
        r#"{"invert_pan":123}"#,
        r#"{"invert_pan":null}"#,
    ]
    .iter()
    .enumerate()
    {
        let p = dir.join(format!("corrupt_{i}.json"));
        std::fs::write(&p, body).unwrap();
        let mut hc = harness(p);
        hc.run();
        assert!(hc.state().invert_pan(), "body={body:?} must fall back true");
        assert!(open_preferences(&mut hc));
        assert_eq!(
            node_toggled(&hc, "Invert pan (up-down)"),
            Some(true),
            "body={body:?}"
        );
        close_preferences(&mut hc);
        let vc = vertical_pan(&mut hc, egui::PointerButton::Secondary, 40.0).up_dot;
        assert!(vc < -1e-4, "body={body:?} should pan inverted: {vc}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
