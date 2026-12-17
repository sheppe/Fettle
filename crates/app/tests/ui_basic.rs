// SPDX-License-Identifier: MIT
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
        "Status",
        "Repair summary",
        "Diagnostics",
        "Viewport",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing label {l}");
    }
    for l in [
        "Import",
        "Undo",
        "Redo",
        "Fit view",
        "Shading: Flat",
        "Add Box",
    ] {
        assert!(h.query_by_label(l).is_some(), "missing toolbar {l}");
    }
}

#[test]
fn add_box_and_cylinder_toolbar() {
    let mut h = harness();
    h.get_by_label("Add Box").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert_eq!(
        h.state().status_message(),
        "Added Box \"Box 1\" — 20 × 20 × 20 mm."
    );
    h.get_by_label("Add Cylinder").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 2);
    assert_eq!(
        h.state().status_message(),
        "Added Cylinder \"Cylinder 1\" — radius 5 mm, height 10 mm, 32 segments."
    );
}

#[test]
fn add_via_menu_and_about() {
    let mut h = harness();
    h.get_by_label("Add").click();
    h.run();
    h.get_by_label("Sphere").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    h.get_by_label("Help").click();
    h.run();
    h.get_by_label("About").click();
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
    h.get_by_label("Add Box").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(h.state().frame_counter() >= 1);
    assert_eq!(h.state().scene_digest(), h.state().scene().content_digest());
}
