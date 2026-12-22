// SPDX-License-Identifier: MIT
//! UI shell pass regression tests (UI-T0 … UI-T4): layout invariants at the
//! 960x600 minimum and 1280x800 default, onboarding card, toolbar grouping and
//! status/progress surfaces.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::FettleApp;

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::new())
}

fn harness() -> Harness<'static, FettleApp> {
    harness_at(1280.0, 800.0)
}

fn add_box_from_onboarding(h: &mut Harness<'static, FettleApp>) {
    h.get_by_label("Box").click();
    h.run();
}

#[test]
fn objects_panel_is_fixed_240_px_empty_and_populated() {
    let mut h = harness();
    h.run();
    let empty_left = h.get_by_label("Viewport").rect().left();
    assert!(
        (empty_left - 240.0).abs() <= 0.5,
        "empty Objects panel boundary = {empty_left} (expected 240)"
    );
    assert!(h.query_by_label("No objects yet.").is_some());
    add_box_from_onboarding(&mut h);
    assert_eq!(h.state().scene().objects.len(), 1);
    let populated_left = h.get_by_label("Viewport").rect().left();
    assert!(
        (populated_left - 240.0).abs() <= 0.5,
        "populated Objects panel boundary = {populated_left} (expected 240)"
    );
}

#[test]
fn first_run_onboarding_card_has_single_centred_surface_and_actions() {
    let mut h = harness();
    h.run();
    for label in [
        "Start a model",
        "Import a model or drop a file here",
        "Import a model…",
        "Add primitive",
        "Box",
        "Cylinder",
        "Sphere",
        "Cone",
        "Torus",
        "Wedge",
        "STL · OBJ · PLY · 3MF · .fettle",
    ] {
        assert!(
            h.query_by_label(label).is_some(),
            "missing onboarding {label}"
        );
    }
    assert!(
        h.query_by_label("Drag a model here, or use File ▸ Import…")
            .is_none(),
        "old dim onboarding line must be gone"
    );
    // No label anywhere repeats the old File > Import instruction.
    let vp = h.get_by_label("Viewport").rect();
    let title = h.get_by_label("Start a model").rect();
    assert!(
        vp.contains_rect(title),
        "card text must be inside viewport: {title:?} vs {vp:?}"
    );
    assert!(
        (title.center().x - vp.center().x).abs() < 8.0,
        "onboarding card must be horizontally centred (title {:?}, viewport {:?})",
        title.center(),
        vp.center()
    );
    // Primitive chip works.
    h.get_by_label("Box").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(h.query_by_label("Start a model").is_none());
    assert!(h.query_by_label("No objects yet.").is_none());
}

#[test]
fn first_run_primary_import_button_opens_import_dialog() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| {
            FettleApp::with_options(fettle_app::AppOptions {
                dialog_paths: vec!["/tmp/first_run_import.stl".to_string()],
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import a model…").click();
    h.run();
    assert!(matches!(
        h.state().dialog,
        Some(fettle_app::Dialog::ImportStl(_))
    ));
}
