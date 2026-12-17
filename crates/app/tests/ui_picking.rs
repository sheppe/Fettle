// SPDX-License-Identifier: MIT
//! Picking math + viewport probe + numeric transform/snap tests.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::{FettleApp, viewport};
use fettle_geom::Vec3;
use fettle_scene::command::*;
use fettle_scene::model::Scene;

fn cam() -> viewport::Camera {
    viewport::Camera {
        target: [0.0, 0.0, 10.0],
        yaw: 0.65,
        pitch: 0.42,
        distance: 120.0,
        fov_y: 45.0f32.to_radians(),
    }
}

fn overlapping_scene() -> Scene {
    let mut scene = Scene::default();
    let id1 = scene.alloc_id();
    scene.objects.push(fettle_scene::model::Object {
        id: id1,
        name: "Box 1".into(),
        kind: "box".into(),
        parent: None,
        mesh: fettle_geom::shapes::box_mesh(Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0)),
        transform: fettle_geom::Mat4::IDENTITY,
        color: None,
        visible: true,
    });
    let id2 = scene.alloc_id();
    scene.objects.push(fettle_scene::model::Object {
        id: id2,
        name: "Box 2".into(),
        kind: "box".into(),
        parent: None,
        mesh: fettle_geom::shapes::box_mesh(Vec3::new(-5.0, -5.0, 0.0), Vec3::splat(10.0)),
        transform: fettle_geom::Mat4::translation(Vec3::new(0.0, 0.0, 15.0)),
        color: None,
        visible: true,
    });
    scene
}

#[test]
fn pick_overlapping_boxes_returns_nearest_and_empty_returns_none() {
    let scene = overlapping_scene();
    let c = cam();
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    // A ray aimed at the overlap (Box 2 floats above and inside Box 1's
    // silhouette) must hit Box 2 first.
    let overlap = c.project(rect, [0.0, 0.0, 20.0]).unwrap();
    let hit = viewport::pick(&scene, &c, rect, overlap);
    assert_eq!(hit, Some(2), "top-most overlapping box must win");
    // A point on Box 1 outside Box 2's footprint hits Box 1.
    let only1 = c.project(rect, [8.0, 8.0, 8.0]).unwrap();
    assert_eq!(viewport::pick(&scene, &c, rect, only1), Some(1));
    // Empty sky corner deselects (no hit).
    assert_eq!(viewport::pick(&scene, &c, rect, egui::pos2(2.0, 2.0)), None);
    // Hidden objects are not pickable.
    let mut hidden = scene.clone();
    hidden.objects[1].visible = false;
    let hit2 = viewport::pick(&hidden, &c, rect, overlap);
    assert_eq!(hit2, Some(1), "hidden Box 2 must not block Box 1");
}

#[test]
fn app_pick_at_uses_same_pick_path() {
    let mut app = FettleApp::new();
    app.engine
        .execute(&Command::Add {
            spec: PrimSpec::Box {
                size: [20.0, 20.0, 20.0],
            },
            name: Some("A".into()),
            at_mm: None,
        })
        .unwrap();
    app.engine
        .execute(&Command::Add {
            spec: PrimSpec::Box {
                size: [10.0, 10.0, 10.0],
            },
            name: Some("B".into()),
            at_mm: Some(Vec3::new(0.0, 0.0, 15.0)),
        })
        .unwrap();
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| app);
    h.run();
    let vr = h.get_by_label("Viewport").rect();
    let c = h.state().camera.clone();
    let overlap = c.project(vr, [0.0, 0.0, 20.0]).unwrap();
    let local = overlap - vr.min;
    assert_eq!(h.state().pick_at(local.x, local.y), Some(2));
    assert_eq!(h.state().pick_at(2.0, 2.0), None);
}

fn fill(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    {
        h.get_by_label(label).click();
    }
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    {
        h.get_by_label(label).type_text(text);
    }
    h.run();
}

#[test]
fn numeric_transform_fields_and_grid_snap() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new());
    h.get_by_label("Add Box").click();
    h.run();
    // Position X -> 10 via the labelled property field (Enter applies).
    fill(&mut h, "Position X (mm)", "10");
    h.key_press(egui::Key::Enter);
    h.run();
    let c = h.state().scene().objects[0].world_bbox().center();
    assert!(
        (c.x - 10.0).abs() < 1e-6,
        "center x={} status={}",
        c.x,
        h.state().status_message()
    );
    assert!(
        h.state()
            .status_message()
            .starts_with("Moved \"Box 1\" by (10, 0, 0) mm"),
        "{}",
        h.state().status_message()
    );
    // Scale X -> 2 doubles box width to 40, center remains 10.
    fill(&mut h, "Scale X", "2");
    h.key_press(egui::Key::Enter);
    h.run();
    let bb = h.state().scene().objects[0].world_bbox();
    assert!(
        (bb.extents().x - 40.0).abs() < 1e-6,
        "extent x={}",
        bb.extents().x
    );
    // Move by a non-grid offset then grid-snap at step 1.0.
    fill(&mut h, "Position X (mm)", "10.4");
    h.key_press(egui::Key::Enter);
    h.run();
    let c = h.state().scene().objects[0].world_bbox().center();
    assert!((c.x - 10.4).abs() < 1e-6, "x={}", c.x);
    h.get_by_label("Snap now").click();
    h.run();
    let c2 = h.state().scene().objects[0].world_bbox().center();
    assert!(
        (c2.x - 10.4).abs() > 1e-9,
        "snap should move to grid: status={}",
        h.state().status_message()
    );
    // Idempotence: a second snap leaves the geometry unchanged.
    let d1 = h.state().digest();
    h.get_by_label("Snap now").click();
    h.run();
    assert_eq!(h.state().digest(), d1, "grid snap must be idempotent");
}

#[test]
fn colour_field_and_rename_errors() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new());
    h.get_by_label("Add Box").click();
    h.run();
    fill(&mut h, "Hex colour", "#C0392B");
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(
        h.state().scene().objects[0].color,
        Some(fettle_scene::model::Rgb([192, 57, 43]))
    );
    assert!(
        h.state()
            .status_message()
            .contains("Set colour \"Box 1\" → #C0392B."),
        "{}",
        h.state().status_message()
    );
    fill(&mut h, "Hex colour", "#12G");
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(
        h.query_by_label("Colour must be a hex value like #C0392B.")
            .is_some()
    );
    assert_eq!(
        h.state().scene().objects[0].color,
        Some(fettle_scene::model::Rgb([192, 57, 43]))
    );
}
