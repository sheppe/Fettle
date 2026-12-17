// SPDX-License-Identifier: MIT
//! Phase 3.2 app-level edge cases: pan preference persistence/corruption,
//! scale-factor validation, and M/R/S focus/dialog guards.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p32-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn harness(opts: AppOptions) -> Harness<'static, FettleApp> {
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

fn fill_enter(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) -> bool {
    if h.query_by_label(label).is_none() {
        return false;
    }
    h.get_by_label(label).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.step();
    h.key_press(egui::Key::Enter);
    h.run();
    true
}

#[test]
fn corrupt_or_missing_invert_pan_falls_back_true_silently() {
    let dir = tmpdir("invert");
    for (i, body) in [
        "",
        "null",
        "[]",
        "{ not json",
        r#"{"invert_pan":"garbage"}"#,
        r#"{"invert_pan":123}"#,
        r#"{"navigation_preset":"blender"}"#,
    ]
    .iter()
    .enumerate()
    {
        let p = dir.join(format!("s{i}.json"));
        std::fs::write(&p, body).unwrap();
        let mut h = harness(AppOptions {
            settings_path: Some(p),
            ..Default::default()
        });
        h.run();
        assert!(
            h.state().invert_pan(),
            "body={body:?} must fall back to true"
        );
        h.get_by_label("Add Box").click();
        h.run();
        assert_eq!(h.state().scene().objects.len(), 1);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invert_pan_persists_and_roundtrips() {
    let dir = tmpdir("invert-persist");
    let settings = dir.join("settings.json");
    let mut h = harness(AppOptions {
        settings_path: Some(settings.clone()),
        ..Default::default()
    });
    h.run();
    assert!(h.state().invert_pan());
    h.state_mut().set_invert_pan(false);
    let saved = std::fs::read_to_string(&settings).unwrap();
    assert!(saved.contains("\"invert_pan\": false"), "saved={saved}");
    drop(h);
    let mut h2 = harness(AppOptions {
        settings_path: Some(settings),
        ..Default::default()
    });
    h2.run();
    assert!(!h2.state().invert_pan());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invalid_scale_factors_are_rejected_without_scene_change() {
    let dir = tmpdir("scale");
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("settings.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let before = h.state().scene_digest();
    let ext0 = extents(&h);
    for bad in ["NaN", "0", "-1", "-2.5", "inf"] {
        assert!(
            fill_enter(&mut h, "Scale X", bad),
            "field present for {bad}"
        );
        assert_eq!(
            h.state().scene_digest(),
            before,
            "bad scale {bad} changed scene"
        );
        let e = extents(&h);
        for (a, b) in e.iter().zip(ext0.iter()) {
            assert!((a - b).abs() < 1e-6, "bad scale {bad} changed extents");
        }
        assert_eq!(h.state().scene().objects.len(), 1);
        assert_eq!(
            h.state().status_message(),
            "Scale factors must be positive numbers.",
            "bad scale {bad}"
        );
    }
    // Valid factor still works after rejections.
    assert!(fill_enter(&mut h, "Scale X", "2"));
    assert!(extents(&h)[0] > ext0[0] + 1.0);
    let _ = std::fs::remove_dir_all(&dir);
}

fn extents(h: &Harness<'static, FettleApp>) -> [f64; 3] {
    let e = h.state().scene().objects[0].world_bbox().extents();
    [e.x, e.y, e.z]
}

#[test]
fn m_r_s_shortcuts_are_inert_while_typing_or_in_a_dialog() {
    let dir = tmpdir("shortcuts");
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("settings.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    h.key_press(egui::Key::M);
    h.run();
    assert_eq!(h.state().status_message(), "Move mode.");
    // Typing "s" in a focused numeric field must not switch to Scale mode.
    let focused = fill_enter(&mut h, "Position X (mm)", "s");
    assert!(focused);
    assert_ne!(h.state().status_message(), "Scale mode.");
    assert_ne!(h.state().status_message(), "Rotate mode.");
    // With Preferences open, R and S are inert and the dialog stays open.
    h.get_by_label("Edit").click();
    h.run();
    if let Some(n) = enabled_node(&h, "Preferences…") {
        n.click();
        h.run();
    }
    assert!(matches!(h.state().dialog, Some(Dialog::Preferences)));
    let status = h.state().status_message().to_string();
    h.key_press(egui::Key::R);
    h.run();
    h.key_press(egui::Key::S);
    h.run();
    assert_eq!(h.state().status_message(), status);
    assert!(matches!(h.state().dialog, Some(Dialog::Preferences)));
    let _ = std::fs::remove_dir_all(&dir);
}

fn set_mods(h: &mut Harness<'static, FettleApp>, m: Modifiers) {
    h.input_mut().events.push(egui::Event::ModifiersChanged(m));
}

#[test]
fn escape_cancels_live_gizmo_drag_without_undo_or_selection_change() {
    let dir = tmpdir("escape");
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("settings.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let vr = h.get_by_label("Viewport").rect();
    let id = h.state().scene().objects[0].id;
    let center = {
        let b = h.state().scene().objects[0].world_bbox();
        (b.min + b.max) * 0.5
    };
    set_mods(&mut h, Modifiers::NONE);
    for (mode_key, label) in [
        (egui::Key::M, "Move"),
        (egui::Key::R, "Rotate"),
        (egui::Key::S, "Scale"),
    ] {
        h.key_press(mode_key);
        h.run();
        let digest_before = h.state().scene_digest();
        let undo_before = h.state().engine.undo_depth();
        let o3 = [center.x as f32, center.y as f32, center.z as f32];
        let c = h.state().camera.project(vr, o3).expect("project origin");
        let tip = h
            .state()
            .camera
            .project(vr, [o3[0] + 10.0, o3[1], o3[2]])
            .expect("project axis tip");
        let dir = (tip - c).normalized();
        let start = c + dir * 48.0;
        h.input_mut().events.push(egui::Event::PointerMoved(start));
        h.step();
        h.input_mut().events.push(egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.step();
        for i in 1..=6 {
            let p = start + dir * (20.0 * i as f32 / 6.0);
            h.input_mut().events.push(egui::Event::PointerMoved(p));
            h.step();
        }
        assert_ne!(
            h.state().scene_digest(),
            digest_before,
            "{label}: drag must change the scene live before Escape"
        );
        h.key_press(egui::Key::Escape);
        h.step();
        h.run();
        h.input_mut().events.push(egui::Event::PointerButton {
            pos: start + dir * 20.0,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.step();
        assert_eq!(
            h.state().scene_digest(),
            digest_before,
            "{label}: Escape must restore the pre-drag pose and selection"
        );
        assert_eq!(
            h.state().engine.undo_depth(),
            undo_before,
            "{label}: Escape cancel must not push an undo checkpoint"
        );
        assert_eq!(
            h.state().scene().selection,
            vec![id],
            "{label}: Escape must not clear the selection"
        );
        assert_eq!(
            h.state().status_message(),
            "Drag cancelled.",
            "{label}: cancel status"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
