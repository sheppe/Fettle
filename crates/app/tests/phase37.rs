// SPDX-License-Identifier: MIT
//! Phase 3.7: the large-mesh Simplify worker exposes a working Cancel
//! control (chunked meshopt polls the token) and cancelling leaves the scene
//! and undo history untouched.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use std::path::PathBuf;
use std::time::Duration;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p37-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn enabled_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "no node labelled {label}");
    let mut enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    if let Some(pos) = enabled
        .iter()
        .position(|n| n.accesskit_node().role() == egui::Role::Button)
    {
        return enabled.swap_remove(pos);
    }
    enabled
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no enabled node labelled {label}"))
}

#[test]
fn large_simplify_cancel_is_available_and_leaves_scene_unchanged() {
    let dir = tmpdir("cancel");
    let stl = dir.join("grid65.stl");
    let mesh = fettle_geom::shapes::grid_cube(65, 20.0);
    std::fs::write(&stl, fettle_io::stl::write_binary(&mesh)).unwrap();
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: vec![stl.to_string_lossy().into_owned()],
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    let before_tris = h.state().scene().objects[0].mesh.tris.len();
    let before_digest = h.state().scene_digest();
    h.get_by_label("Modify").click();
    h.run();
    enabled_node(&h, "Simplify…").click();
    h.run();
    assert!(
        matches!(h.state().dialog, Some(Dialog::Simplify(_))),
        "simplify dialog open"
    );
    enabled_node(&h, "Simplify").click();
    h.step();
    assert!(
        !h.state().dialog.is_some(),
        "dialog should close at dispatch"
    );
    assert!(
        h.state().is_busy(),
        "large simplify should be busy after dispatch"
    );
    h.step();
    // The worker must offer a working cancel control (no fake unavailable).
    assert!(h.query_by_label("Cancel unavailable").is_none());
    let vp = h.get_by_label("Viewport").rect();
    let prog = h.state().async_progress().expect("busy progress");
    assert!(
        prog.starts_with("Simplifying… ") && prog.contains("% · ") && prog.ends_with(" s"),
        "pinned progress string changed: {prog:?}"
    );
    let pinned = h
        .query_by_label_contains("Simplifying…")
        .expect("progress card must show the pinned Simplifying string");
    let pr = pinned.rect();
    assert!(
        vp.contains_rect(pr) && pr.center().y < vp.center().y,
        "progress card text must sit inside the viewport top half: {pr:?} vp={vp:?}"
    );
    let cancel_btn = h.get_by_label("Cancel operation");
    let cr = cancel_btn.rect();
    assert!(
        cr.height() >= 31.0 && cr.height() <= 34.0,
        "Cancel operation must be a real ~32 px target, got {:?}",
        cr
    );
    assert!(
        vp.contains_rect(cr) && cr.center().y < vp.center().y,
        "Cancel button must be in the viewport progress card, not the status bar: {cr:?}"
    );
    cancel_btn.click();
    h.step();
    assert!(!h.state().is_busy(), "cancel must clear busy immediately");
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
    assert_eq!(h.state().scene_digest(), before_digest);
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), before_tris);
    // Let any in-flight worker finish/discard; nothing may apply later.
    for _ in 0..40 {
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(h.state().scene_digest(), before_digest);
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), before_tris);
    assert!(!h.state().is_busy());
    let _ = std::fs::remove_dir_all(&dir);
}
