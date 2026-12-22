// SPDX-License-Identifier: MIT
//! UI-T5 Properties panel: fixed 280 px, collapsible sections, grouped
//! coloured transform fields with stable accessible names, inline validation,
//! colour swatches and 960x600 scroll fit.

mod common;

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::FettleApp;

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::new())
}

fn harness() -> Harness<'static, FettleApp> {
    harness_at(1280.0, 800.0)
}

fn has_label(h: &Harness<'static, FettleApp>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

fn has_error_stroke(h: &Harness<'static, FettleApp>) -> bool {
    fn walk(s: &egui::epaint::Shape) -> bool {
        match s {
            egui::epaint::Shape::Rect(r) => {
                r.stroke.color == fettle_app::theme::ERROR && r.stroke.width >= 1.4
            }
            egui::epaint::Shape::Vec(v) => v.iter().any(walk),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|cs| walk(&cs.shape))
}

fn fill(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    h.get_by_label(label).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn properties_panel_empty_state_and_fixed_width_280() {
    let mut h = harness();
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    assert!(
        (vp.right() - (1280.0 - 280.0)).abs() <= 1.5,
        "Properties panel must be fixed 280 px: viewport right {}",
        vp.right()
    );
    for l in [
        "Properties",
        "Nothing selected",
        "Select an object in the viewport or list to edit its properties.",
        "M Move · R Rotate · S Scale · Ctrl+D Duplicate",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing empty-state {l}");
    }
    // Section headers are hidden when nothing is selected.
    for l in ["Object", "Transform", "Snapping", "Colour"] {
        assert!(
            h.query_by_label(l).is_none(),
            "section header {l} must be hidden with no selection"
        );
    }
    // Exact old single-sentence copy is gone.
    assert!(
        h.query_by_label_contains("Nothing selected. Click an object")
            .is_none()
    );
}

#[test]
fn properties_sections_collapse_and_field_names_are_stable() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    for l in ["Object", "Transform", "Colour"] {
        assert!(h.query_by_label(l).is_some(), "missing section {l}");
    }
    for l in [
        "Selected: 1 object",
        "Name",
        "Bounding box",
        "Volume",
        "Triangles",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing Object copy {l}");
    }
    for l in [
        "Position X (mm)",
        "Position Y (mm)",
        "Position Z (mm)",
        "Rotation X (deg)",
        "Rotation Y (deg)",
        "Rotation Z (deg)",
        "Scale X",
        "Scale Y",
        "Scale Z",
        "Lock proportions",
    ] {
        assert!(
            h.query_by_label(l).is_some(),
            "missing transform control {l}"
        );
    }
    // Snapping is collapsed by default; header click opens/closes it.
    assert!(has_label(&h, "Snapping"));
    for l in ["Snap mode", "Snap step (mm)", "Snap to object", "Snap now"] {
        assert!(h.query_by_label(l).is_none(), "{l} must start collapsed");
    }
    h.get_by_label("Snapping").click();
    h.run();
    for l in ["Snap mode", "Snap step (mm)", "Snap to object", "Snap now"] {
        assert!(
            h.query_by_label(l).is_some(),
            "expanded Snapping missing {l}"
        );
    }
    // Everything fits at 1280x800 without scrolling (even with Snapping open).
    let status_top = 800.0 - 30.0;
    for l in ["Snap now", "Colour"] {
        let r = h.get_by_label(l).rect();
        assert!(
            r.bottom() <= status_top + 1.0,
            "{l} clipped under status bar at 1280x800: {r:?}"
        );
    }
    h.get_by_label("Snapping").click();
    h.run();
    assert!(!has_label(&h, "Snap now"));
    // Object section collapsible.
    h.get_by_label("Object").click();
    h.run();
    assert!(!has_label(&h, "Bounding box"));
    h.get_by_label("Object").click();
    h.run();
    assert!(has_label(&h, "Bounding box"));
}

#[test]
fn properties_inline_validation_borders_copy_and_focus() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    fill(&mut h, "Position X (mm)", "not-a-number");
    assert_eq!(
        h.state().status_message(),
        "Position X (mm) must be a number."
    );
    assert!(has_label(&h, "Position X (mm) must be a number."));
    assert!(
        h.get_by_label("Position X (mm)")
            .accesskit_node()
            .is_focused(),
        "invalid field focus must return to the field"
    );
    // Valid edit clears the inline error.
    fill(&mut h, "Position X (mm)", "10");
    assert!(!has_label(&h, "Position X (mm) must be a number."));
    assert!(h.state().status_message().starts_with("Moved \"Box 1\""));
    // Invalid scale copy and no geometry change.
    let before = h.state().scene().objects[0].world_bbox().extents();
    fill(&mut h, "Scale X", "0");
    assert_eq!(
        h.state().status_message(),
        "Scale factors must be positive numbers."
    );
    assert!(has_label(&h, "Scale factors must be positive numbers."));
    assert!(has_error_stroke(&h), "error border must be painted");
    for _ in 0..3 {
        h.step();
    }
    assert!(
        has_label(&h, "Scale factors must be positive numbers."),
        "inline error label must persist across frames"
    );
    assert!(
        has_error_stroke(&h),
        "invalid field error border must persist across frames"
    );
    let after = h.state().scene().objects[0].world_bbox().extents();
    assert!((before.x - after.x).abs() < 1e-9);
    fill(&mut h, "Scale X", "2");
    assert!(!has_label(&h, "Scale factors must be positive numbers."));
    // Colour hex error: inline message + field focus returns; colour unchanged.
    fill(&mut h, "Hex colour", "#12G");
    assert!(
        h.query_all_by_label("Colour must be a hex value like #C0392B.")
            .next()
            .is_some()
    );
    assert!(h.get_by_label("Hex colour").accesskit_node().is_focused());
    assert_eq!(h.state().scene().objects[0].color, None);
    fill(&mut h, "Hex colour", "#C0392B");
    assert!(
        h.query_all_by_label("Colour must be a hex value like #C0392B.")
            .next()
            .is_none()
    );
    assert_eq!(
        h.state().scene().objects[0].color,
        Some(fettle_scene::model::Rgb([192, 57, 43]))
    );
}

#[test]
fn colour_swatch_popup_presets_are_28px_and_apply() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.get_by_label("Colour swatch").click();
    h.run();
    for hex in [
        "#C0392B", "#2E86DE", "#27AE60", "#F39C12", "#8E44AD", "#7F8C8D",
    ] {
        let l = format!("Colour {hex}");
        let r = h
            .query_by_label(&l)
            .unwrap_or_else(|| panic!("missing preset {l}"))
            .rect();
        assert!(
            r.width() >= 28.0 && r.height() >= 28.0,
            "preset {l} too small: {r:?}"
        );
    }
    h.get_by_label("Colour #2E86DE").click();
    h.run();
    assert_eq!(
        h.state().scene().objects[0].color,
        Some(fettle_scene::model::Rgb([46, 134, 222]))
    );
    // Popup closes after applying a preset.
    assert!(!has_label(&h, "Colour #2E86DE"));
}

#[test]
fn properties_panel_scrolls_at_960x600_without_clipping_header_or_fields() {
    let mut h = harness_at(960.0, 600.0);
    h.run();
    common::add_primitive(&mut h, "Box");
    let vp = h.get_by_label("Viewport").rect();
    assert!(
        (vp.right() - (960.0 - 280.0)).abs() <= 1.5,
        "960 Properties width: viewport right {}",
        vp.right()
    );
    for l in ["Object", "Transform", "Position X (mm)", "Scale Z"] {
        let r = h
            .query_by_label(l)
            .unwrap_or_else(|| panic!("missing at 960x600: {l}"))
            .rect();
        assert!(
            r.bottom() <= 600.0 - 30.0 + 1.0,
            "{l} overlaps status bar: {r:?}"
        );
        assert!(r.top() >= vp.top(), "{l} above panel: {r:?}");
    }
}
