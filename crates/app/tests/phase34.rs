// SPDX-License-Identifier: MIT
//! Phase 3.4 drag-and-drop acceptance tests: real `show()` path via
//! egui_kittest RawInput injection (`Harness::input_mut().dropped_files`
//! using `fettle_app::dropped_file_handle`), hover overlay, dirty-guard
//! project open, mixed/unsupported/cap semantics.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp, dropped_file_handle};
use fettle_geom::{Mesh, Vec3, shapes::box_mesh};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p34-{tag}-{}", std::process::id()));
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

fn write_stl(path: &Path, size: f64) {
    let mesh: Mesh = box_mesh(
        Vec3::new(-size / 2.0, -size / 2.0, -size / 2.0),
        Vec3::splat(size),
    );
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).unwrap();
}

/// Tester mechanism: `Harness::input_mut()` exposes `egui::RawInput`; set
/// `dropped_files` to real-path `DroppedFileHandle`s (our helper wraps a
/// `PathBuf` in a `DroppedFile` impl), then `step()`/`run()`.
/// `RawInput::take()` moves dropped_files, so dropping happens once.
fn inject_drop(h: &mut Harness<'static, FettleApp>, paths: &[PathBuf]) {
    let handles: Vec<Arc<dyn egui::DroppedFile + Send + Sync>> = paths
        .iter()
        .map(|p| dropped_file_handle(p.clone()))
        .collect();
    h.input_mut().dropped_files = handles;
    h.step();
    h.run();
}

fn inject_hover(h: &mut Harness<'static, FettleApp>, paths: &[PathBuf]) {
    h.input_mut().hovered_files = paths
        .iter()
        .map(|p| egui::HoveredFile {
            path: Some(p.clone()),
            mime: String::new(),
        })
        .collect();
}

fn painted_contains(h: &Harness<'static, FettleApp>, needle: &str) -> bool {
    fn walk(s: &egui::epaint::Shape, needle: &str) -> bool {
        match s {
            egui::epaint::Shape::Text(t) => t.galley.text().contains(needle),
            egui::epaint::Shape::Vec(v) => v.iter().any(|x| walk(x, needle)),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|cs| walk(&cs.shape, needle))
}

fn extents(h: &Harness<'static, FettleApp>, name: &str) -> [f64; 3] {
    let o = h
        .state()
        .scene()
        .objects
        .iter()
        .find(|o| o.name == name)
        .expect("object");
    let e = o.world_bbox().extents();
    [e.x, e.y, e.z]
}

#[test]
fn drag_drop_import_adds_to_existing_scene_via_show_path() {
    let dir = tmpdir("import");
    let stl = dir.join("dropped.stl");
    let stl2 = dir.join("dropped_two.stl");
    write_stl(&stl, 10.0);
    write_stl(&stl2, 20.0);
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("settings.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let box_tris = h.state().scene().objects[0].mesh.tris.len();
    let box_digest = h.state().scene_digest();
    inject_drop(&mut h, std::slice::from_ref(&stl));
    assert_eq!(h.state().scene().objects.len(), 2);
    assert_eq!(h.state().scene().objects[0].name, "Box 1");
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), box_tris);
    assert!(h.state().scene_digest() != box_digest);
    assert!(h.state().status_message().starts_with("Imported \""));
    assert!(h.state().dialog.is_none(), "no units modal for drop");
    assert!((extents(&h, "dropped")[0] - 10.0).abs() < 1e-3);
    // Second drop adds again (existing objects stay).
    inject_drop(&mut h, std::slice::from_ref(&stl2));
    assert_eq!(h.state().scene().objects.len(), 3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn drag_drop_overlay_hover_copy_and_suppression() {
    let dir = tmpdir("overlay");
    let stl = dir.join("overlay.stl");
    write_stl(&stl, 10.0);
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("settings.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();

    inject_hover(&mut h, std::slice::from_ref(&stl));
    h.step();
    assert!(
        painted_contains(&h, "Drop to import"),
        "single hover overlay copy missing"
    );
    // Clear hover before settling (egui requests immediate repaints while
    // RawInput.hovered_files stays populated; kittest clones it each step).
    h.input_mut().hovered_files.clear();
    h.step();
    assert!(!painted_contains(&h, "Drop to import"));

    inject_hover(&mut h, &[stl.clone(), stl.clone(), stl.clone()]);
    h.step();
    assert!(
        painted_contains(&h, "Drop 3 files to import"),
        "plural hover overlay copy missing"
    );

    // Leaving (hover cleared) removes the overlay.
    h.input_mut().hovered_files.clear();
    h.step();
    assert!(!painted_contains(&h, "Drop 3 files to import"));

    // Modal dialog suppresses overlay and ignores drops silently.
    h.state_mut().dialog = Some(Dialog::About);
    h.step();
    inject_hover(&mut h, std::slice::from_ref(&stl));
    h.step();
    assert!(!painted_contains(&h, "Drop to import"));
    h.input_mut().hovered_files.clear();
    h.step();
    let objects_before = h.state().scene().objects.len();
    let digest_before = h.state().scene_digest();
    let status_before = h.state().status_message().to_string();
    inject_drop(&mut h, std::slice::from_ref(&stl));
    assert_eq!(h.state().scene().objects.len(), objects_before);
    assert_eq!(h.state().scene_digest(), digest_before);
    assert_eq!(h.state().status_message(), status_before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn drag_drop_project_open_dirty_guard_and_mixed_note() {
    let dir = tmpdir("project");
    let src =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/verify/phase3-fix1/boxcyl.fettle");
    assert!(src.is_file(), "fixture missing: {src:?}");
    let proj = dir.join("scene.fettle");
    std::fs::copy(&src, &proj).unwrap();
    let stl = dir.join("m1.stl");
    let stl2 = dir.join("m2.stl");
    write_stl(&stl, 8.0);
    write_stl(&stl2, 9.0);

    // Clean scene: project opens, replacing the scene.
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("clean.json")),
        ..Default::default()
    });
    h.run();
    inject_drop(&mut h, std::slice::from_ref(&proj));
    let names: Vec<String> = h
        .state()
        .scene()
        .objects
        .iter()
        .map(|o| o.name.clone())
        .collect();
    assert!(names.contains(&"box".to_string()));
    assert!(names.contains(&"cylinder".to_string()));
    assert!(h.state().status_message().starts_with("Opened "));

    // Dirty guard: Save changes?; Cancel keeps scene; Discard opens project.
    let mut hd = harness(AppOptions {
        settings_path: Some(dir.join("dirty.json")),
        ..Default::default()
    });
    hd.run();
    hd.get_by_label("Add Box").click();
    hd.run();
    let d0 = hd.state().scene_digest();
    inject_drop(&mut hd, std::slice::from_ref(&proj));
    assert!(hd.query_by_label("Save changes?").is_some());
    assert_eq!(hd.state().scene_digest(), d0);
    enabled_node(&hd, "Cancel").expect("Cancel").click();
    hd.run();
    assert_eq!(hd.state().scene_digest(), d0);
    inject_drop(&mut hd, std::slice::from_ref(&proj));
    enabled_node(&hd, "Discard").expect("Discard").click();
    hd.run();
    let names: Vec<String> = hd
        .state()
        .scene()
        .objects
        .iter()
        .map(|o| o.name.clone())
        .collect();
    assert!(names.contains(&"box".to_string()));

    // Mixed drop: project opens, model files skipped with exact note.
    let mut hm = harness(AppOptions {
        settings_path: Some(dir.join("mixed.json")),
        ..Default::default()
    });
    hm.run();
    inject_drop(&mut hm, &[proj.clone(), stl.clone(), stl2.clone()]);
    assert_eq!(
        hm.state().status_message(),
        "Project opened — 2 dropped model files skipped."
    );
    let names: Vec<String> = hm
        .state()
        .scene()
        .objects
        .iter()
        .map(|o| o.name.clone())
        .collect();
    assert_eq!(names.len(), 2);
    assert!(
        !names
            .iter()
            .any(|n| n.starts_with("m1") || n.starts_with("m2"))
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn drag_drop_unsupported_copy_and_cap() {
    let dir = tmpdir("unsupported");
    let xyz = dir.join("foo.xyz");
    let noext = dir.join("noextension");
    let txt = dir.join("bar.txt");
    std::fs::write(&xyz, "x").unwrap();
    std::fs::write(&noext, "x").unwrap();
    std::fs::write(&txt, "x").unwrap();
    let mut h = harness(AppOptions {
        settings_path: Some(dir.join("s.json")),
        ..Default::default()
    });
    h.run();
    h.get_by_label("Add Box").click();
    h.run();
    let d0 = h.state().scene_digest();
    inject_drop(&mut h, std::slice::from_ref(&xyz));
    assert_eq!(
        h.state().status_message(),
        "Unsupported file: foo.xyz (supported: .stl, .obj, .ply, .3mf, .fettle)."
    );
    assert_eq!(h.state().scene_digest(), d0);

    let mut hm = harness(AppOptions {
        settings_path: Some(dir.join("m.json")),
        ..Default::default()
    });
    hm.run();
    inject_drop(&mut hm, &[noext.clone(), xyz.clone(), txt.clone()]);
    assert_eq!(
        hm.state().status_message(),
        "Unsupported file: noextension (supported: .stl, .obj, .ply, .3mf, .fettle)."
    );

    // 34 valid model files: 32 imported + exact cap note.
    let capdir = dir.join("cap");
    std::fs::create_dir_all(&capdir).unwrap();
    let mut files = Vec::new();
    for i in 0..34 {
        let p = capdir.join(format!("c{i:02}.stl"));
        write_stl(&p, 4.0 + i as f64 * 0.05);
        files.push(p);
    }
    let mut hc = harness(AppOptions {
        settings_path: Some(dir.join("cap.json")),
        ..Default::default()
    });
    hc.run();
    inject_drop(&mut hc, &files);
    assert_eq!(hc.state().scene().objects.len(), 32);
    assert!(
        hc.state()
            .status_message()
            .contains("2 more files ignored (32-file drop limit)."),
        "status={}",
        hc.state().status_message()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
