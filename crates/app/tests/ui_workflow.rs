// SPDX-License-Identifier: MIT
//! P3-C full scripted workflow through real widgets: two broken models ->
//! repair report -> merge -> add cylinder -> subtract -> emboss -> cut ->
//! export STL + 3MF -> save .fettle; digest equals the headless command
//! sequence; Ctrl+Z undo-all / Ctrl+Y redo-all.

mod common;
use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use fettle_geom::{Vec3, diagnose, strict_watertight};
use fettle_scene::command::*;
use fettle_scene::engine::Engine;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p3wf-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_box(path: &std::path::Path, origin: Vec3, size: Vec3, drop_tris: usize) {
    let mut m = fettle_geom::shapes::box_mesh(origin, size);
    for _ in 0..drop_tris {
        m.tris.pop();
    }
    std::fs::write(path, fettle_io::stl::write_binary(&m)).unwrap();
}

fn enabled_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "no node labelled {label}");
    let mut enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    // Prefer actual buttons over headings/labels with the same text (e.g. Cut).
    if let Some(pos) = enabled
        .iter()
        .position(|n| n.accesskit_node().role() == egui::Role::Button)
    {
        return enabled.swap_remove(pos);
    }
    enabled
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("all nodes labelled {label} are disabled"))
}

fn open_menu(h: &mut Harness<'static, FettleApp>, menu: &str, item: &str) {
    h.get_by_label(menu).click();
    h.run();
    enabled_node(h, item).click();
    h.run();
}

fn fill_field(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    {
        let n = h.get_by_label(label);
        n.click();
    }
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    {
        let n = h.get_by_label(label);
        n.type_text(text);
    }
    h.run();
}

/// Bundled DejaVu Sans first (keeps the test runnable on every OS), then
/// common Linux locations.
fn test_font() -> Option<PathBuf> {
    let bundled =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/DejaVuSans.ttf");
    if bundled.exists() {
        return Some(bundled);
    }
    for c in [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/Vera.ttf",
    ] {
        if std::path::Path::new(c).exists() {
            return Some(PathBuf::from(c));
        }
    }
    None
}

#[test]
fn full_workflow_via_widgets_digest_and_export() {
    let Some(font) = test_font() else {
        eprintln!("skipping workflow test: no test font found");
        return;
    };
    let dir = tmpdir("main");
    let body = dir.join("body.stl");
    let cap = dir.join("cap.stl");
    write_box(&body, Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0), 2);
    write_box(&cap, Vec3::new(0.0, -5.0, 0.0), Vec3::splat(10.0), 1);
    let out_stl = dir.join("final.stl");
    let out_3mf = dir.join("final.3mf");
    let out_fettle = dir.join("model.fettle");
    let import_arg = format!("{};{}", body.display(), cap.display());
    let save_arg = out_fettle.to_string_lossy().into_owned();
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: vec![import_arg.clone(), save_arg.clone()],
                ..Default::default()
            })
        });
    h.run();
    let empty_digest = h.state().digest();

    // 1. Import two broken STLs (one dialog, multi-select)
    h.get_by_label("Import").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::ImportStl(_))));
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 2);
    assert!(
        h.query_by_label_contains("2 imported models are not watertight — repair them now?")
            .is_some()
    );

    // 2. Repair all -> report -> Close
    h.get_by_label("Repair all").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::RepairReport(_))));
    enabled_node(&h, "Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    for o in &h.state().scene().objects {
        let wm = o.world_mesh();
        assert!(strict_watertight(&diagnose(&wm)), "{} still broken", o.name);
    }

    // 3. Select both rows and Merge
    enabled_node(&h, "body").click();
    h.run();
    enabled_node(&h, "cap").click_modifiers(Modifiers::COMMAND);
    h.run();
    assert!(
        h.state()
            .status_message()
            .contains("Subtract: \"body\" − \"cap\"")
    );
    open_menu(&mut h, "Combine", "Merge");
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(
        h.state()
            .status_message()
            .starts_with("Boolean: Merge (2 operands) — \"body\" + \"cap\" → \"body\""),
        "{}",
        h.state().status_message()
    );

    // 4. Add Cylinder, select body + Cylinder 1, Subtract
    common::add_primitive(&mut h, "Cylinder");
    enabled_node(&h, "body").click();
    h.run();
    h.get_by_label("Cylinder 1")
        .click_modifiers(Modifiers::COMMAND);
    h.run();
    open_menu(&mut h, "Combine", "Subtract");
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(
        h.state()
            .status_message()
            .starts_with("Boolean: Subtract (2 operands) — \"body\" − \"Cylinder 1\" → \"body\""),
        "{}",
        h.state().status_message()
    );

    // 5. Emboss "Fettle" (size 5) raised on Top
    open_menu(&mut h, "Modify", "Emboss…");
    assert!(matches!(h.state().dialog, Some(Dialog::Emboss(_))));
    fill_field(&mut h, "Text", "Fettle");
    fill_field(&mut h, "Font file", &font.display().to_string());
    fill_field(&mut h, "Size (mm)", "5");
    enabled_node(&h, "Apply").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(
        h.state()
            .status_message()
            .starts_with("Embossed \"Fettle\" on \"body\" — raised 1 mm, 6 glyphs."),
        "{}",
        h.state().status_message()
    );

    // 6. Cut plane z=10 keep top
    open_menu(&mut h, "Modify", "Cut…");
    assert!(matches!(h.state().dialog, Some(Dialog::Cut(_))));
    fill_field(&mut h, "Position (mm)", "10");
    enabled_node(&h, "Cut").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(
        h.state()
            .status_message()
            .starts_with("Cut: keep top at z = 10 mm — \"body\" → \"body top\""),
        "{}",
        h.state().status_message()
    );
    assert_eq!(h.state().scene().objects.len(), 1);
    assert_eq!(h.state().scene().objects[0].name, "body top");
    let final_digest = h.state().digest();

    // 7. Export STL
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
    fill_field(&mut h, "File name", out_stl.to_str().unwrap());
    enabled_node(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(out_stl.is_file(), "STL not written");
    let stl = fettle_io::read_mesh_ex(&out_stl).unwrap();
    assert!(
        strict_watertight(&diagnose(&stl.mesh)),
        "exported STL not strict"
    );
    let stl_vol = stl.mesh.signed_volume();

    // 8. Export 3MF (radio Format 3MF updates default extension, then type path)
    open_menu(&mut h, "File", "Export…");
    h.get_by_label("3MF").click();
    h.run();
    fill_field(&mut h, "File name", out_3mf.to_str().unwrap());
    enabled_node(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(out_3mf.is_file(), "3MF not written");
    let f3 = fettle_io::read_mesh_ex(&out_3mf).unwrap();
    assert!(
        strict_watertight(&diagnose(&f3.mesh)),
        "exported 3MF not strict"
    );
    assert!(
        (f3.mesh.signed_volume() - stl_vol).abs() < 1e-3,
        "STL/3MF volume mismatch"
    );

    // 9. Save .fettle (queued Save As path)
    open_menu(&mut h, "File", "Save");
    assert!(
        out_fettle.is_file(),
        "fettle not written; status={}",
        h.state().status_message()
    );
    let loaded = fettle_scene::project::load_scene(&out_fettle, "model.fettle").unwrap();
    assert_eq!(
        loaded.digest(),
        final_digest,
        "saved project digest mismatch"
    );
    assert_eq!(loaded.objects.len(), 1);

    // 10. Digest equals the headless command sequence.
    let mut eng = Engine::new();
    eng.execute(&Command::Import {
        path_display: body.to_string_lossy().into(),
        path: body.clone(),
        name: None,
    })
    .unwrap();
    eng.execute(&Command::Import {
        path_display: cap.to_string_lossy().into(),
        path: cap.clone(),
        name: None,
    })
    .unwrap();
    eng.execute(&Command::Repair {
        targets: Some(vec!["body".into()]),
        thickness_mm: 0.8,
    })
    .unwrap();
    eng.execute(&Command::Repair {
        targets: Some(vec!["cap".into()]),
        thickness_mm: 0.8,
    })
    .unwrap();
    eng.execute(&Command::Select {
        targets: SelectSpec::List(vec!["body".into(), "cap".into()]),
    })
    .unwrap();
    eng.execute(&Command::Boolean {
        op: BoolOpSpec::Merge,
        targets: None,
        name: None,
    })
    .unwrap();
    eng.execute(&Command::Add {
        spec: PrimSpec::Cylinder {
            radius: 5.0,
            height: 10.0,
            segments: 32,
        },
        name: None,
        at_mm: None,
    })
    .unwrap();
    eng.execute(&Command::Select {
        targets: SelectSpec::List(vec!["body".into(), "Cylinder 1".into()]),
    })
    .unwrap();
    eng.execute(&Command::Boolean {
        op: BoolOpSpec::Subtract,
        targets: None,
        name: None,
    })
    .unwrap();
    eng.execute(&Command::Emboss {
        text: "Fettle".into(),
        font_path: font.clone(),
        font_display: font.display().to_string(),
        size_mm: 5.0,
        depth_mm: 1.0,
        raised: true,
        placement: EmbossPlacement::Named("top".into()),
        target: None,
    })
    .unwrap();
    eng.execute(&Command::Cut {
        plane: PlaneSpec::Axis {
            axis: "z".into(),
            offset_mm: 10.0,
        },
        keep: "top".into(),
        target: None,
    })
    .unwrap();
    assert_eq!(
        eng.scene.digest(),
        final_digest,
        "UI digest differs from headless fettle run sequence"
    );

    // 11. Ctrl+Z undo-all -> initial empty digest; Ctrl+Y redo-all -> final digest.
    let mut steps = 0;
    while h.state().engine().undo_depth() > 0 && steps < 200 {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.run();
        steps += 1;
    }
    assert_eq!(
        h.state().scene().objects.len(),
        0,
        "undo-all did not empty scene after {steps} steps"
    );
    assert_eq!(h.state().digest(), empty_digest, "undo-all digest");
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(h.state().status_message(), "Nothing to undo.");
    assert_eq!(h.state().digest(), empty_digest);
    let redo_n = h.state().engine().redo_depth();
    assert!(redo_n > 10, "redo depth {redo_n}");
    for _ in 0..redo_n {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
        h.run();
    }
    assert_eq!(h.state().digest(), final_digest, "redo-all digest");
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
    h.run();
    assert_eq!(h.state().status_message(), "Nothing to redo.");
    let _ = std::fs::remove_dir_all(&dir);
}
