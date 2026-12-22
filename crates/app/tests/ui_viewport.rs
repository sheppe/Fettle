// SPDX-License-Identifier: MIT
//! UI-T7 viewport orientation kit: pitch 0.32, 70% fit, compass views,
//! legend/scale, grid framing and dismissible navigation hint.

mod common;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::FettleApp;

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::new())
}

#[test]
fn default_camera_pitch_032_and_fit_fills_70_percent() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    assert!((h.state().camera.pitch - 0.32).abs() < 1e-6);
    assert!((h.state().camera.yaw - 0.65).abs() < 1e-6);
    common::add_primitive(&mut h, "Box");
    h.key_press(egui::Key::F6);
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    let bb = h.state().scene().objects[0].world_bbox();
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for x in [bb.min.x, bb.max.x] {
        for y in [bb.min.y, bb.max.y] {
            for z in [bb.min.z, bb.max.z] {
                let p = h
                    .state()
                    .camera
                    .project(vp, [x as f32, y as f32, z as f32])
                    .expect("bbox corner visible");
                xs.push(p.x);
                ys.push(p.y);
            }
        }
    }
    let span_x =
        xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min);
    let span_y =
        ys.iter().cloned().fold(f32::MIN, f32::max) - ys.iter().cloned().fold(f32::MAX, f32::min);
    let frac = span_x.max(span_y) / vp.width().min(vp.height());
    assert!(
        (frac - 0.70).abs() <= 0.06,
        "fit should fill ~70% of min viewport dim, got {frac:.3}"
    );
    let c = bb.center();
    assert!(close3(
        h.state().camera.target,
        [c.x as f32, c.y as f32, c.z as f32],
        0.05
    ));
}

fn close3(a: [f32; 3], b: [f32; 3], eps: f32) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() <= eps)
}

#[test]
fn compass_replaces_pills_and_snaps_canonical_views() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    for old in ["+X", "+Y", "+Z"] {
        assert!(h.query_by_label(old).is_none(), "old pill {old} remains");
    }
    let views = [
        ("View from right (+X)", std::f32::consts::FRAC_PI_2, 0.0),
        ("View from left (−X)", -std::f32::consts::FRAC_PI_2, 0.0),
        (
            "View from front (+Y)",
            0.0,
            fettle_app::viewport::PITCH_LIMIT * 0.999,
        ),
        (
            "View from back (−Y)",
            std::f32::consts::PI,
            fettle_app::viewport::PITCH_LIMIT * 0.999,
        ),
        ("View from top (+Z)", 0.0, 1.2),
        ("View from bottom (−Z)", 0.0, -1.2),
    ];
    for (label, yaw, pitch) in views {
        let node = h
            .query_by_label(label)
            .unwrap_or_else(|| panic!("missing compass target {label}"));
        let r = node.rect();
        assert!(
            vp.contains_rect(r) && r.right() <= vp.right() - 8.0,
            "{label} outside compass area: {r:?} vp={vp:?}"
        );
        node.click();
        h.run();
        assert!(
            (h.state().camera.yaw - yaw).abs() < 1e-4
                && (h.state().camera.pitch - pitch).abs() < 1e-4,
            "{label}: got yaw={} pitch={}",
            h.state().camera.yaw,
            h.state().camera.pitch
        );
    }
}

#[test]
fn legend_scale_and_dismissible_navigation_hint() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    for l in [
        "Bed 200 × 200 mm · Grid 10 mm",
        "50 mm",
        "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing viewport info {l}");
    }
    let vp = h.get_by_label("Viewport").rect();
    let legend = h.get_by_label("Bed 200 × 200 mm · Grid 10 mm").rect();
    let scale = h.get_by_label("50 mm").rect();
    assert!(vp.contains_rect(legend) && vp.contains_rect(scale));
    assert!(
        legend.left() < vp.center().x,
        "legend should be bottom-left"
    );
    assert!(
        scale.top() > legend.bottom(),
        "scale bar row sits below legend"
    );
    let hint = h
        .get_by_label("Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.")
        .rect();
    let hint_pill = hint.expand2(egui::vec2(8.0, 10.5));
    assert!(
        hint_pill.left() >= legend.right() + 8.0,
        "hint must clear legend by >=8px: hint={hint_pill:?} legend={legend:?}"
    );
    assert!(
        hint_pill.left() >= scale.right() + 8.0,
        "hint must clear scale label by >=8px: hint={hint_pill:?} scale={scale:?}"
    );
    assert!(!hint_pill.intersects(legend) && !hint_pill.intersects(scale));
    let dismiss = h.get_by_label("Dismiss navigation hint");
    let dr = dismiss.rect();
    assert!(dr.width() >= 24.0 && dr.height() >= 24.0);
    dismiss.click();
    h.run();
    assert!(
        h.query_by_label("Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.")
            .is_none(),
        "hint must hide after dismiss"
    );
    // Session-scoped: a fresh launch shows it again.
    let mut fresh = harness_at(1280.0, 800.0);
    fresh.run();
    assert!(
        fresh
            .query_by_label("Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.")
            .is_some()
    );
    // Hidden while a modal dialog is open.
    fresh.get_by_label("Help").click();
    fresh.run();
    fresh.get_by_label("Keyboard shortcuts").click();
    fresh.run();
    assert!(
        fresh
            .query_by_label("Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.")
            .is_none(),
        "hint must hide while a modal is open"
    );
}

#[test]
fn viewport_kit_fits_at_960x600() {
    let mut h = harness_at(960.0, 600.0);
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    for l in [
        "Bed 200 × 200 mm · Grid 10 mm",
        "50 mm",
        "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.",
        "View from top (+Z)",
    ] {
        let r = h
            .query_by_label(l)
            .unwrap_or_else(|| panic!("missing at 960: {l}"))
            .rect();
        assert!(
            vp.contains_rect(r),
            "{l} clipped at 960x600: {r:?} vp={vp:?}"
        );
    }
}

#[test]
fn nav_hint_clears_legend_and_scale_at_960x600() {
    let mut h = harness_at(960.0, 600.0);
    h.run();
    let legend = h.get_by_label("Bed 200 × 200 mm · Grid 10 mm").rect();
    let scale = h.get_by_label("50 mm").rect();
    let hint = h
        .get_by_label("Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.")
        .rect();
    let hint_pill = hint.expand2(egui::vec2(8.0, 10.5));
    assert!(
        !hint_pill.intersects(legend),
        "hint overlaps legend: {hint_pill:?} {legend:?}"
    );
    assert!(
        !hint_pill.intersects(scale),
        "hint overlaps scale: {hint_pill:?} {scale:?}"
    );
    let gap_y = (legend.top() - hint_pill.bottom()).max(scale.top() - hint_pill.bottom());
    assert!(
        gap_y >= 8.0 || hint_pill.left() >= legend.right().max(scale.right()) + 8.0,
        "hint must keep >=8 px clear of legend/scale block: hint={hint_pill:?} legend={legend:?} scale={scale:?}"
    );
}
