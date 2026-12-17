// SPDX-License-Identifier: MIT
//! Phase 3.1 Workstream A: camera navigation, presets, preferences, box select.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp, NavPreset};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p31-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn harness_with(opts: AppOptions) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| FettleApp::with_options(opts.clone()))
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

fn vp_rect(h: &Harness<'static, FettleApp>) -> egui::Rect {
    h.get_by_label("Viewport").rect()
}

fn set_mods(h: &mut Harness<'static, FettleApp>, m: Modifiers) {
    h.input_mut().events.push(egui::Event::ModifiersChanged(m));
}

fn pointer_drag(
    h: &mut Harness<'static, FettleApp>,
    button: egui::PointerButton,
    from: egui::Pos2,
    to: egui::Pos2,
    mods: Modifiers,
    steps: usize,
) {
    set_mods(h, mods);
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
    set_mods(h, Modifiers::NONE);
    h.run();
}

fn pointer_click(
    h: &mut Harness<'static, FettleApp>,
    button: egui::PointerButton,
    pos: egui::Pos2,
    mods: Modifiers,
) {
    set_mods(h, mods);
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos,
        button,
        pressed: true,
        modifiers: mods,
    });
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos,
        button,
        pressed: false,
        modifiers: mods,
    });
    h.step();
    set_mods(h, Modifiers::NONE);
    h.run();
}

fn double_click(h: &mut Harness<'static, FettleApp>, button: egui::PointerButton, pos: egui::Pos2) {
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    h.step();
    for _ in 0..2 {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run();
}

fn scroll_at(h: &mut Harness<'static, FettleApp>, pos: egui::Pos2, dy: f32) {
    h.input_mut().events.push(egui::Event::PointerMoved(pos));
    h.step();
    h.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::Vec2::new(0.0, dy),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    h.step();
    h.run();
}

fn cam_tuple(h: &Harness<'static, FettleApp>) -> ([f32; 3], f32, f32, f32) {
    let c = &h.state().camera;
    (c.target, c.yaw, c.pitch, c.distance)
}

fn close3(a: [f32; 3], b: [f32; 3], eps: f32) -> bool {
    (a[0] - b[0]).abs() <= eps && (a[1] - b[1]).abs() <= eps && (a[2] - b[2]).abs() <= eps
}

fn cursor_plane_point(h: &Harness<'static, FettleApp>, pos: egui::Pos2) -> [f32; 3] {
    let cam = &h.state().camera;
    let rect = vp_rect(h);
    let (eye, dir) = cam.ray_pixel(rect, pos);
    let (f, _, _) = cam.basis();
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let t = dot(
        [
            cam.target[0] - eye[0],
            cam.target[1] - eye[1],
            cam.target[2] - eye[2],
        ],
        f,
    ) / dot(dir, f);
    [
        eye[0] + dir[0] * t,
        eye[1] + dir[1] * t,
        eye[2] + dir[2] * t,
    ]
}

#[test]
fn lens_is_published_and_fields_constructible() {
    let c = fettle_app::viewport::Camera {
        target: [0.0, 0.0, 10.0],
        yaw: 0.65,
        pitch: 0.42,
        distance: 160.0,
        fov_y: 45.0f32.to_radians(),
    };
    let e = c.eye();
    assert!(e.iter().all(|v| v.is_finite()));
    // pure camera math unit tests live in viewport.rs
}

#[test]
fn lmb_drag_never_moves_camera_and_box_selects() {
    let mut h = harness_with(AppOptions::default());
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    // Deselect first so the gizmo does not capture the drag.
    h.key_press(egui::Key::Escape);
    h.run();
    let vr = vp_rect(&h);
    let cam0 = cam_tuple(&h);
    // LMB drag starting on the model: camera unchanged, box select selects on release.
    let p0 = h.state().camera.project(vr, [0.0, 0.0, 10.0]).unwrap();
    pointer_drag(
        &mut h,
        egui::PointerButton::Primary,
        p0,
        p0 + egui::Vec2::new(30.0, 20.0),
        Modifiers::NONE,
        8,
    );
    assert_eq!(cam_tuple(&h), cam0, "LMB drag must not move the camera");
    // Enclosed box select around the whole box (L→R) selects it.
    let corners: Vec<egui::Pos2> = [
        [-10.0, -10.0, 0.0],
        [10.0, -10.0, 0.0],
        [10.0, 10.0, 0.0],
        [-10.0, 10.0, 0.0],
        [-10.0, -10.0, 20.0],
        [10.0, -10.0, 20.0],
        [10.0, 10.0, 20.0],
        [-10.0, 10.0, 20.0],
    ]
    .iter()
    .filter_map(|p| h.state().camera.project(vr, *p))
    .collect();
    let x0 = corners.iter().map(|p| p.x).fold(f32::INFINITY, f32::min) - 10.0;
    let x1 = corners
        .iter()
        .map(|p| p.x)
        .fold(f32::NEG_INFINITY, f32::max)
        + 10.0;
    let y0 = corners.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - 10.0;
    let y1 = corners
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
        + 10.0;
    assert!(x0 > vr.left() && y0 > vr.top() && x1 < vr.right() && y1 < vr.bottom());
    h.key_press(egui::Key::Escape);
    h.run();
    pointer_drag(
        &mut h,
        egui::PointerButton::Primary,
        egui::pos2(x0, y0),
        egui::pos2(x1, y1),
        Modifiers::NONE,
        8,
    );
    assert_eq!(cam_tuple(&h), cam0);
    let sel = &h.state().scene().selection;
    eprintln!(
        "L2R rect=({x0},{y0})-({x1},{y1}) vr={vr:?} sel={sel:?} status={:?} objects={}",
        h.state().status_message(),
        h.state().scene().objects.len()
    );
    assert_eq!(sel.len(), 1, "L→R enclosed box select should select Box 1");
    assert_eq!(h.state().scene().objects[0].name, "Box 1");
    // R→L crossing drag across part of the box also selects it.
    h.key_press(egui::Key::Escape);
    h.run();
    pointer_drag(
        &mut h,
        egui::PointerButton::Primary,
        egui::pos2(x1, y0),
        egui::pos2(x0 + (x1 - x0) * 0.4, y1),
        Modifiers::NONE,
        8,
    );
    assert_eq!(cam_tuple(&h), cam0);
    assert_eq!(
        h.state().scene().selection.len(),
        1,
        "R→L crossing selects box"
    );
    // LMB drag on empty space: camera unchanged.
    pointer_drag(
        &mut h,
        egui::PointerButton::Primary,
        egui::pos2(vr.left() + 20.0, vr.bottom() - 20.0),
        egui::pos2(vr.left() + 70.0, vr.bottom() - 50.0),
        Modifiers::NONE,
        8,
    );
    assert_eq!(cam_tuple(&h), cam0);
}

#[test]
fn fusion_rmb_orbits_mmb_zooms_and_shift_drags_pan() {
    let mut h = harness_with(AppOptions::default());
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let vr = vp_rect(&h);
    let centre = vr.center();
    assert_eq!(h.state().navigation_preset(), NavPreset::Fusion360);
    // RMB drag: horizontal changes yaw only
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        centre + egui::Vec2::new(80.0, 0.0),
        Modifiers::NONE,
        10,
    );
    let a = cam_tuple(&h);
    assert!((a.1 - b.1).abs() > 1e-4);
    assert!((a.2 - b.2).abs() <= 1e-4);
    assert!(close3(a.0, b.0, 1e-4));
    assert!((a.3 - b.3).abs() <= 1e-4);
    // RMB drag vertical changes pitch only
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        centre + egui::Vec2::new(0.0, 70.0),
        Modifiers::NONE,
        10,
    );
    let a = cam_tuple(&h);
    assert!((a.2 - b.2).abs() > 1e-4);
    assert!((a.1 - b.1).abs() <= 1e-4);
    assert!(close3(a.0, b.0, 1e-4));
    assert!((a.3 - b.3).abs() <= 1e-4);
    // RMB click (no drag) does nothing
    let b = cam_tuple(&h);
    pointer_click(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        Modifiers::NONE,
    );
    assert_eq!(cam_tuple(&h), b);
    // MMB drag up (negative dy) zooms in; yaw/pitch unchanged; cursor anchored.
    let anchor = egui::pos2(vr.left() + vr.width() * 0.35, vr.top() + vr.height() * 0.4);
    let aw = cursor_plane_point(&h, anchor);
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Middle,
        anchor,
        anchor + egui::Vec2::new(0.0, -50.0),
        Modifiers::NONE,
        10,
    );
    let a = cam_tuple(&h);
    assert!(
        a.3 < b.3 - 1e-3,
        "MMB drag up must zoom in: {} -> {}",
        b.3,
        a.3
    );
    assert!((a.1 - b.1).abs() <= 1e-4 && (a.2 - b.2).abs() <= 1e-4);
    let after = h.state().camera.project(vr, aw).unwrap();
    assert!(
        (after - anchor).length() <= 0.5,
        "MMB zoom anchor {:?} vs {:?}",
        after,
        anchor
    );
    // MMB horizontal-only drag does nothing
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Middle,
        anchor,
        anchor + egui::Vec2::new(60.0, 0.0),
        Modifiers::NONE,
        10,
    );
    assert_eq!(cam_tuple(&h), b);
    // Shift+RMB and Shift+MMB pan: target moves, angles/distance fixed, cursor grab.
    for btn in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
        let ppos = egui::pos2(vr.left() + vr.width() * 0.4, vr.top() + vr.height() * 0.45);
        let pworld = cursor_plane_point(&h, ppos);
        let b = cam_tuple(&h);
        let delta = egui::Vec2::new(35.0, -20.0);
        pointer_drag(&mut h, btn, ppos, ppos + delta, Modifiers::SHIFT, 10);
        let a = cam_tuple(&h);
        assert!(!close3(a.0, b.0, 1e-4), "pan must move target");
        assert!(
            (a.1 - b.1).abs() <= 1e-4 && (a.2 - b.2).abs() <= 1e-4 && (a.3 - b.3).abs() <= 1e-4
        );
        // D1: vertical pan is inverted by default, so the grabbed world point
        // appears at the mirrored vertical offset (horizontal is unchanged).
        let p = h.state().camera.project(vr, pworld).unwrap();
        let expected = ppos + egui::Vec2::new(delta.x, -delta.y);
        assert!(
            (p - expected).length() <= 0.5,
            "pan inverted grab {:?} vs {:?}",
            p,
            expected
        );
    }
}

#[test]
fn wheel_zoom_anchor_fit_shortcuts_and_shift_mmb_pivot() {
    let mut h = harness_with(AppOptions::default());
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let vr = vp_rect(&h);
    // Wheel zoom cursor anchored
    let wpos = egui::pos2(vr.left() + vr.width() * 0.62, vr.top() + vr.height() * 0.55);
    let wworld = cursor_plane_point(&h, wpos);
    let bd = h.state().camera.distance;
    scroll_at(&mut h, wpos, 80.0);
    assert!((h.state().camera.distance - bd).abs() > 1e-4);
    let p = h.state().camera.project(vr, wworld).unwrap();
    assert!(
        (p - wpos).length() <= 0.5,
        "wheel anchor {:?} vs {:?}",
        p,
        wpos
    );
    // F6 fits
    let centre = vr.center();
    pointer_drag(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        centre + egui::Vec2::new(50.0, 30.0),
        Modifiers::NONE,
        8,
    );
    h.key_press(egui::Key::F6);
    h.run();
    assert!(close3(h.state().camera.target, [0.0, 0.0, 10.0], 0.05));
    // double-click MMB fits
    pointer_drag(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        centre + egui::Vec2::new(50.0, 30.0),
        Modifiers::NONE,
        8,
    );
    double_click(&mut h, egui::PointerButton::Middle, centre);
    assert!(close3(h.state().camera.target, [0.0, 0.0, 10.0], 0.05));
    // Shift+MMB click on top of box sets pivot near [0,0,20]
    h.key_press(egui::Key::F6);
    h.run();
    let front_px = h
        .state()
        .camera
        .project(vr, [0.0, -10.0, 10.0])
        .expect("front face visible");
    pointer_click(
        &mut h,
        egui::PointerButton::Middle,
        front_px,
        Modifiers::SHIFT,
    );
    assert!(
        close3(h.state().camera.target, [0.0, -10.0, 10.0], 0.1),
        "target={:?}",
        h.state().camera.target
    );
    // orbit after pivot keeps target fixed
    let t = h.state().camera.target;
    pointer_drag(
        &mut h,
        egui::PointerButton::Secondary,
        centre,
        centre + egui::Vec2::new(40.0, 12.0),
        Modifiers::NONE,
        8,
    );
    assert!(close3(h.state().camera.target, t, 1e-4));
    // Shift+MMB click on empty ground sets target on z=0 (reset to a normal above-ground camera first).
    h.state_mut().camera = Default::default();
    h.run();
    let vr = vp_rect(&h);
    let cam_now = h.state().camera.clone();
    let gpos = (0..20)
        .flat_map(|iy| (0..20).map(move |ix| (ix, iy)))
        .map(|(ix, iy)| {
            egui::pos2(
                vr.left() + vr.width() * (0.05 + 0.03 * ix as f32),
                vr.top() + vr.height() * (0.55 + 0.02 * iy as f32),
            )
        })
        .find(|p| {
            fettle_app::viewport::pick_point(h.state().scene(), &cam_now, vr, *p).is_none()
                && fettle_app::viewport::ground_plane_hit(&cam_now, vr, *p).is_some()
        })
        .expect("an empty ground point in front of the camera");
    let expected = fettle_app::viewport::ground_plane_hit(&cam_now, vr, gpos).unwrap();
    pointer_click(&mut h, egui::PointerButton::Middle, gpos, Modifiers::SHIFT);
    assert!(
        close3(
            h.state().camera.target,
            [expected[0] as f32, expected[1] as f32, 0.0],
            0.05
        ),
        "target={:?} expected={expected:?}",
        h.state().camera.target
    );
}

#[test]
fn preferences_dialog_presets_and_settings_persistence() {
    let dir = tmpdir("prefs");
    let settings_path = dir.join("fettle/settings.json");
    let mut h = harness_with(AppOptions {
        settings_path: Some(settings_path.clone()),
        ..Default::default()
    });
    h.run();
    assert_eq!(h.state().navigation_preset(), NavPreset::Fusion360);
    // Edit -> Preferences… works with no selection.
    h.get_by_label("Edit").click();
    h.run();
    let item = enabled_node(&h, "Preferences…").expect("Preferences… menu item");
    item.click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Preferences)));
    assert!(h.query_by_label("Preferences").is_some());
    assert!(h.query_by_label("Navigation preset").is_some());
    assert!(h.query_by_label_contains("Applies immediately.").is_some());
    assert!(h.query_by_label_contains("Orbit: right-drag").is_some());
    // Open combo and choose Blender.
    enabled_node(&h, "Fusion 360")
        .expect("combo showing default")
        .click();
    h.run();
    enabled_node(&h, "Blender").expect("Blender option").click();
    h.run();
    assert_eq!(h.state().navigation_preset(), NavPreset::Blender);
    assert!(
        h.query_by_label_contains("Select: left-click, drag = box select")
            .is_some()
    );
    let saved = std::fs::read_to_string(&settings_path).expect("settings saved");
    assert!(
        saved.contains("\"navigation_preset\": \"blender\""),
        "saved={saved}"
    );
    enabled_node(&h, "Close").expect("Close button").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    // Blender: MMB drag now orbits (yaw changes, distance unchanged).
    let vr = vp_rect(&h);
    h.get_by_label("Add Box").click();
    h.run();
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Middle,
        vr.center(),
        vr.center() + egui::Vec2::new(70.0, 0.0),
        Modifiers::NONE,
        10,
    );
    let a = cam_tuple(&h);
    assert!(
        (a.1 - b.1).abs() > 1e-4 && (a.3 - b.3).abs() <= 1e-4,
        "Blender MMB should orbit: {b:?} -> {a:?}"
    );
    // Ctrl+MMB drag zooms.
    let b = cam_tuple(&h);
    pointer_drag(
        &mut h,
        egui::PointerButton::Middle,
        vr.center(),
        vr.center() + egui::Vec2::new(0.0, -40.0),
        Modifiers::CTRL,
        8,
    );
    let a = cam_tuple(&h);
    assert!(
        a.3 < b.3 - 1e-4 && (a.1 - b.1).abs() <= 1e-4,
        "Blender Ctrl+MMB should zoom: {b:?} -> {a:?}"
    );
    // New app with same settings path loads Blender.
    let mut h2 = harness_with(AppOptions {
        settings_path: Some(settings_path.clone()),
        ..Default::default()
    });
    h2.run();
    assert_eq!(h2.state().navigation_preset(), NavPreset::Blender);
    // Corrupt JSON falls back to Fusion 360 silently.
    let bad = dir.join("bad/settings.json");
    std::fs::create_dir_all(bad.parent().unwrap()).unwrap();
    std::fs::write(&bad, b"{ this is not json").unwrap();
    let mut h3 = harness_with(AppOptions {
        settings_path: Some(bad),
        ..Default::default()
    });
    h3.run();
    assert_eq!(h3.state().navigation_preset(), NavPreset::Fusion360);
    // Explicit setter persists and applies immediately.
    let p = dir.join("direct/settings.json");
    let mut app = FettleApp::with_options(AppOptions {
        settings_path: Some(p.clone()),
        ..Default::default()
    });
    app.set_navigation_preset(NavPreset::SolidWorks);
    assert_eq!(app.navigation_preset(), NavPreset::SolidWorks);
    assert!(std::fs::read_to_string(&p).unwrap().contains("solidworks"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn diagnostics_idle_active_format_and_renderer_tooltip() {
    let mut h = harness_with(AppOptions::default());
    h.run();
    assert!(
        h.query_by_label("idle | 0 tris | 0 objects").is_some(),
        "fresh idle diagnostics missing"
    );
    // Continuous frames switch to the active readout with ms and fps.
    for _ in 0..6 {
        h.step();
    }
    assert!(
        h.query_by_label_contains(" fps · ").is_some(),
        "active fps diagnostics missing"
    );
    assert!(
        h.query_by_label_contains(" ms | 0 tris | 0 objects")
            .is_some(),
        "active diagnostics ms/tris/objects missing"
    );
    // Idle gap (>250 ms) drops the stale average and returns to idle.
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.step();
    assert!(
        h.query_by_label_contains("idle | ").is_some(),
        "diagnostics must return to idle after a gap"
    );
    // Hover tooltip shows Renderer: adapter (backend).
    let node = h.query_by_label_contains("idle | ").unwrap();
    let rect = node.rect();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rect.center()));
    h.step();
    h.run();
    assert!(
        h.query_by_label_contains("Renderer:").is_some(),
        "renderer tooltip missing"
    );
}
