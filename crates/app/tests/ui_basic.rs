// SPDX-License-Identifier: MIT
mod common;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::FettleApp;

fn harness() -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new())
}

#[test]
fn shell_renders_widgets() {
    let mut h = harness();
    h.run();
    for l in [
        "File",
        "Edit",
        "Add",
        "Combine",
        "Modify",
        "Help",
        "Objects",
        "Properties",
        "Repair summary",
        "Diagnostics",
        "Viewport",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing label {l}");
    }
    for l in [
        "Import",
        "Repair",
        "Export",
        "Undo",
        "Redo",
        "Fit view",
        "Flat",
        "Smooth",
        "Move",
        "Rotate",
        "Scale",
        "+ Add ▾",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing toolbar {l}");
    }
}

#[test]
fn add_box_and_cylinder_toolbar() {
    let mut h = harness();
    common::add_primitive(&mut h, "Box");
    assert_eq!(h.state().scene().objects.len(), 1);
    assert_eq!(
        h.state().status_message(),
        "Added Box \"Box 1\" — 20 × 20 × 20 mm."
    );
    common::add_primitive(&mut h, "Cylinder");
    assert_eq!(h.state().scene().objects.len(), 2);
    assert_eq!(
        h.state().status_message(),
        "Added Cylinder \"Cylinder 1\" — radius 5 mm, height 10 mm, 32 segments."
    );
}

#[test]
fn add_via_menu_and_about() {
    let mut h = harness();
    // Populate first so the onboarding chip row is gone and the Add menu's
    // primitive label is unique in the accessibility tree.
    common::add_primitive(&mut h, "Box");
    h.get_by_label("Add").click();
    h.run();
    h.get_by_label("Sphere").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 2);
    h.get_by_label("Help").click();
    h.run();
    h.get_by_label("About Fettle").click();
    h.run();
    assert_eq!(h.state().dialog, Some(fettle_app::Dialog::About));
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
}

#[test]
fn context_entry_ui_compat_and_accessors() {
    let mut app = fettle_app::FettleApp::new_for_test();
    assert_eq!(app.scene_digest().len(), 16);
    app.queue_dialog_path("/tmp/nonexistent-dialog-path.stl");
    assert_eq!(app.async_progress(), None);
    assert_eq!(app.pick_at(10.0, 10.0), None);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_ui_state(
            |ui, app: &mut fettle_app::FettleApp| {
                let ctx = ui.ctx().clone();
                app.ui(&ctx);
            },
            app,
        );
    common::add_primitive(&mut h, "Box");
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(h.state().frame_counter() >= 1);
    assert_eq!(h.state().scene_digest(), h.state().scene().content_digest());
}

#[test]
fn theme_installs_explicit_palette_type_scale_and_spacing() {
    use fettle_app::theme;
    let mut h = harness();
    h.run();
    let style = h.ctx.style_of(egui::Theme::Dark);
    assert_eq!(style.visuals.panel_fill, theme::PANEL_BG);
    assert_eq!(style.visuals.window_fill, theme::WINDOW_BG);
    assert_eq!(style.visuals.extreme_bg_color, theme::VIEWPORT_BG);
    assert_eq!(style.visuals.widgets.inactive.bg_fill, theme::RAISED);
    assert_eq!(style.visuals.widgets.hovered.bg_fill, theme::HOVER);
    assert_eq!(
        style.visuals.widgets.inactive.bg_stroke.color,
        theme::BORDER
    );
    assert_eq!(style.visuals.error_fg_color, theme::ERROR);
    assert_eq!(style.visuals.warn_fg_color, theme::WARNING);
    assert_eq!(style.visuals.hyperlink_color, theme::ACCENT);
    assert_eq!(style.visuals.selection.stroke.color, theme::ACCENT);
    assert!((style.text_styles[&egui::TextStyle::Body].size - 13.5).abs() < 1e-6);
    assert!((style.text_styles[&egui::TextStyle::Heading].size - 15.0).abs() < 1e-6);
    assert!((style.text_styles[&egui::TextStyle::Button].size - 12.5).abs() < 1e-6);
    assert!((style.text_styles[&egui::TextStyle::Small].size - 11.5).abs() < 1e-6);
    assert!((style.text_styles[&egui::TextStyle::Monospace].size - 12.5).abs() < 1e-6);
    assert_eq!(style.spacing.item_spacing, egui::vec2(8.0, 6.0));
    assert_eq!(style.spacing.button_padding, egui::vec2(8.0, 6.0));
    assert_eq!(style.spacing.interact_size.y, 30.0);
    // Root re-export shared helper installs the same theme.
    let ctx = egui::Context::default();
    fettle_app::install_ui_theme(&ctx);
    let s2 = ctx.style_of(egui::Theme::Dark);
    assert_eq!(s2.visuals.panel_fill, theme::PANEL_BG);
    assert_eq!(s2.spacing.item_spacing, egui::vec2(8.0, 6.0));
    // Explicit instruction roles exist at the documented sizes/colours; the
    // UI code uses them instead of `.weak()` for instruction copy.
    assert_eq!(theme::BODY_SIZE, 13.5);
    assert_eq!(theme::PANEL_TITLE_SIZE, 15.0);
    assert_eq!(theme::DIALOG_TITLE_SIZE, 17.0);
    assert_ne!(theme::TEXT_SECONDARY, theme::TEXT_MUTED);
    let _ = theme::body("instruction");
    let _ = theme::secondary("instruction");
    let _ = theme::small_muted("label");
    let _ = theme::dialog_title("title");
    let _ = theme::panel_title("title");
}
