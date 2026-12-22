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

fn add_via_menu(h: &mut Harness<'static, FettleApp>, item: &str) {
    h.get_by_label("Add").click();
    h.run();
    h.get_by_label(item).click();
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
    add_via_menu(&mut h, "Box");
    assert_eq!(h.state().scene().objects.len(), 1);
    let populated_left = h.get_by_label("Viewport").rect().left();
    assert!(
        (populated_left - 240.0).abs() <= 0.5,
        "populated Objects panel boundary = {populated_left} (expected 240)"
    );
}
