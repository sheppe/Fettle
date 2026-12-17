// SPDX-License-Identifier: MIT
//! Remaining dialog/copy/stress tests: D8 hollow, simplify guard, emboss font,
//! STL units, Cut cancel, export empty, 3MF import, corrupt import, undo×100.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use fettle_geom::Vec3;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p3dlg-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn harness_with(paths: Vec<String>) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                ..Default::default()
            })
        })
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
        .unwrap_or_else(|| panic!("all nodes labelled {label} are disabled"))
}

fn open_menu(h: &mut Harness<'static, FettleApp>, menu: &str, item: &str) {
    h.get_by_label(menu).click();
    h.run();
    enabled_node(h, item).click();
    h.run();
}

fn fill_field(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    h.get_by_label(label).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.run();
}

fn add_box_and_select(h: &mut Harness<'static, FettleApp>) {
    h.get_by_label("Add Box").click();
    h.run();
}

#[test]
fn hollow_d8_rejection_then_success_and_cancel() {
    let mut h = harness_with(Vec::new());
    add_box_and_select(&mut h);
    open_menu(&mut h, "Modify", "Hollow…");
    assert!(matches!(h.state().dialog, Some(Dialog::Hollow(_))));
    fill_field(&mut h, "Wall thickness (mm)", "12");
    enabled_node(&h, "Hollow").click();
    h.run();
    let want = "Wall thickness 12 mm leaves no cavity in \"Box 1\". Use a thinner wall.";
    assert!(
        matches!(h.state().dialog, Some(Dialog::Hollow(_))),
        "dialog must stay open"
    );
    assert_eq!(h.state().status_message(), want);
    assert!(
        h.get_all_by_label(want).count() >= 1,
        "inline + status copy"
    );
    assert_eq!(h.state().scene().objects.len(), 1);
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), 12);
    // non-numeric
    fill_field(&mut h, "Wall thickness (mm)", "abc");
    enabled_node(&h, "Hollow").click();
    h.run();
    assert_eq!(
        h.state().status_message(),
        "Wall thickness must be a positive number."
    );
    // valid 2 mm
    fill_field(&mut h, "Wall thickness (mm)", "2");
    enabled_node(&h, "Hollow").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert_eq!(
        h.state().status_message(),
        "Hollowed \"Box 1\" — 2 mm wall (method: offset)."
    );
    let vol = h.state().scene().objects[0].world_mesh().signed_volume();
    assert!((vol - 3904.0).abs() < 5.0, "vol={vol}");
    // Cancel on a fresh dialog leaves the scene untouched
    let before = h.state().digest();
    open_menu(&mut h, "Modify", "Hollow…");
    fill_field(&mut h, "Wall thickness (mm)", "1");
    enabled_node(&h, "Cancel").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().digest(), before);
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
}

#[test]
fn simplify_guard_keeps_dialog_unchanged() {
    let mut h = harness_with(Vec::new());
    h.get_by_label("Add Sphere").click();
    h.run();
    let before = h.state().digest();
    open_menu(&mut h, "Modify", "Simplify…");
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));
    // Ratio 50 on a default 32x16 sphere exceeds the 1% volume guard.
    enabled_node(&h, "Simplify").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));
    let st = h.state().status_message().to_string();
    assert!(
        st.starts_with("Could not simplify: volume change "),
        "status={st}"
    );
    assert!(st.contains("exceeds the 1% limit."), "status={st}");
    assert_eq!(h.state().digest(), before);
    enabled_node(&h, "Cancel").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().digest(), before);
}

#[test]
fn emboss_inline_errors_and_invalid_font() {
    let dir = tmpdir("emboss");
    let bad = dir.join("notafont.ttf");
    std::fs::write(&bad, b"this is not a font").unwrap();
    let mut h = harness_with(Vec::new());
    add_box_and_select(&mut h);
    let before = h.state().digest();
    open_menu(&mut h, "Modify", "Emboss…");
    assert!(matches!(h.state().dialog, Some(Dialog::Emboss(_))));
    // empty text
    enabled_node(&h, "Apply").click();
    h.run();
    assert_eq!(h.state().status_message(), "Enter some text to emboss.");
    assert!(matches!(h.state().dialog, Some(Dialog::Emboss(_))));
    // invalid font content
    fill_field(&mut h, "Text", "A");
    fill_field(&mut h, "Font file", bad.to_str().unwrap());
    enabled_node(&h, "Apply").click();
    h.run();
    let want = format!(
        "Cannot read font \"{}\": not a valid TrueType/OpenType font.",
        bad.display()
    );
    assert_eq!(h.state().status_message(), want);
    assert!(matches!(h.state().dialog, Some(Dialog::Emboss(_))));
    assert_eq!(h.state().digest(), before);
    enabled_node(&h, "Cancel").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cut_cancel_and_export_empty_shortcut() {
    let mut h = harness_with(Vec::new());
    // Export shortcut on empty scene
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::E);
    h.run();
    assert_eq!(
        h.state().status_message(),
        "Nothing to export — the scene is empty."
    );
    add_box_and_select(&mut h);
    let before = h.state().digest();
    open_menu(&mut h, "Modify", "Cut…");
    assert!(matches!(h.state().dialog, Some(Dialog::Cut(_))));
    fill_field(&mut h, "Position (mm)", "10");
    enabled_node(&h, "Cancel").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().digest(), before);
    // Successful cut at centre z=10 keep Top
    open_menu(&mut h, "Modify", "Cut…");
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
            .starts_with("Cut: keep top at z = 10 mm — \"Box 1\" → \"Box 1 top\""),
        "{}",
        h.state().status_message()
    );
    assert_eq!(h.state().scene().objects.len(), 1);
}

#[test]
fn stl_units_change_physical_scale_and_clean_import() {
    let dir = tmpdir("units");
    let stl = dir.join("control.stl");
    let m = fettle_geom::shapes::box_mesh(Vec3::new(0.0, 0.0, 0.0), Vec3::splat(20.0));
    std::fs::write(&stl, fettle_io::stl::write_binary(&m)).unwrap();
    let mut h = harness_with(vec![
        stl.to_string_lossy().into_owned(),
        stl.to_string_lossy().into_owned(),
    ]);
    // First import default mm: no repair banner; status Imported.
    h.get_by_label("Import").click();
    h.run();
    assert!(h.query_by_label("Import STL — units").is_some());
    assert!(h.query_by_label("Repair after import").is_some());
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert!(
        h.query_by_label("Repair now").is_none(),
        "watertight STL must not show repair banner"
    );
    assert!(
        !h.state().status_message().contains("Not watertight"),
        "{}",
        h.state().status_message()
    );
    let e_mm = h.state().scene().objects[0].world_bbox().extents().x;
    assert!((e_mm - 20.0).abs() < 1e-4, "e_mm={e_mm}");
    // Second import with Units = in: 20 in = 508 mm.
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "in").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    let objs = &h.state().scene().objects;
    assert_eq!(objs.len(), 2);
    let e_in = objs[1].world_bbox().extents().x;
    assert!((e_in - 508.0).abs() < 0.01, "e_in={e_in}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_stl_and_real_3mf_import_via_seam() {
    let dir = tmpdir("files");
    let corrupt = dir.join("corrupt.stl");
    std::fs::write(
        &corrupt,
        b"solid broken\nfacet normal 0 0 1\nvertex 0 0 0\nendsolid",
    )
    .unwrap();
    let real3mf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/3mf-samples/bambu-flowrate-pass1.3mf");
    if !real3mf.is_file() {
        eprintln!("skipping 3MF import check: sample missing");
        return;
    }
    let mut h = harness_with(vec![
        corrupt.to_string_lossy().into_owned(),
        real3mf.to_string_lossy().into_owned(),
    ]);
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 0);
    let want = format!(
        "Cannot read {}: the file is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.",
        corrupt.display()
    );
    assert_eq!(h.state().status_message(), want);
    assert!(
        !h.state().status_message().contains("unrecognized"),
        "{}",
        h.state().status_message()
    );
    assert!(!h.state().status_message().contains("panicked"));
    // 3MF imports directly (no STL units dialog) via the seam.
    h.get_by_label("Import").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(
        h.state().scene().objects.len(),
        1,
        "status={}",
        h.state().status_message()
    );
    assert!(h.state().scene().objects[0].mesh.tris.len() > 1000);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn undo_redo_100_pairs_stable() {
    let mut h = harness_with(Vec::new());
    add_box_and_select(&mut h);
    h.get_by_label("Add Cylinder").click();
    h.run();
    enabled_node(&h, "Box 1").click();
    h.run();
    h.get_by_label("Cylinder 1")
        .click_modifiers(Modifiers::COMMAND);
    h.run();
    open_menu(&mut h, "Combine", "Subtract");
    let after = h.state().digest();
    for _ in 0..100 {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.step();
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
        h.step();
    }
    h.run();
    assert_eq!(h.state().digest(), after);
    assert_eq!(h.state().scene().objects.len(), 1);
}

#[test]
fn repair_advisory_checked_line_and_clean_line() {
    let dir = tmpdir("d9");
    let thin = dir.join("thin_plate.stl");
    let clean = dir.join("clean_plate.stl");
    let tm = fettle_geom::shapes::box_mesh(Vec3::new(0.0, 0.0, 0.0), Vec3::new(20.0, 20.0, 0.4));
    let cm = fettle_geom::shapes::box_mesh(Vec3::new(0.0, 0.0, 0.0), Vec3::splat(20.0));
    std::fs::write(&thin, fettle_io::stl::write_binary(&tm)).unwrap();
    std::fs::write(&clean, fettle_io::stl::write_binary(&cm)).unwrap();
    let mut h = harness_with(vec![
        thin.to_string_lossy().into_owned(),
        clean.to_string_lossy().into_owned(),
    ]);
    // Import thin plate, select, Repair -> report dialog + Checked copy.
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    enabled_node(&h, "thin_plate").click();
    h.run();
    open_menu(&mut h, "Modify", "Repair");
    let dialog_line = "Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.";
    assert!(
        matches!(h.state().dialog, Some(Dialog::RepairReport(_))),
        "status={}",
        h.state().status_message()
    );
    assert!(
        h.get_all_by_label(dialog_line).count() >= 1,
        "dialog missing Checked result line"
    );
    assert!(
        h.query_by_label_contains("Already clean").is_none(),
        "advisory dialog must not say Already clean"
    );
    let main_line = "Checked \"thin_plate\" — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.";
    assert_eq!(h.state().status_message(), main_line);
    enabled_node(&h, "Close").click();
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().status_message(), dialog_line);
    // Clean control: no dialog, Already clean + Checked N triangles line.
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    enabled_node(&h, "clean_plate").click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    enabled_node(&h, "clean_plate").click();
    h.run();
    open_menu(&mut h, "Modify", "Repair");
    assert_eq!(
        h.state().dialog,
        None,
        "clean repair must not open a report dialog"
    );
    assert_eq!(
        h.state().status_message(),
        "Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed."
    );
    assert!(h.query_by_label_contains("Warning: thin walls").is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn async_boolean_progress_label_timing_and_completion() {
    let dir = tmpdir("async");
    let a = dir.join("grid_a.stl");
    let b = dir.join("grid_b.stl");
    let g1 = fettle_geom::shapes::grid_cube(32, 20.0);
    let g2 = fettle_geom::shapes::grid_cube(32, 20.0);
    assert!(g1.tris.len() > 10_000);
    std::fs::write(&a, fettle_io::stl::write_binary(&g1)).unwrap();
    std::fs::write(&b, fettle_io::stl::write_binary(&g2)).unwrap();
    let mut h = harness_with(vec![
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    ]);
    for _ in 0..2 {
        h.get_by_label("Import").click();
        h.run();
        enabled_node(&h, "Import").click();
        h.run();
    }
    assert_eq!(
        h.state().scene().objects.len(),
        2,
        "status={}",
        h.state().status_message()
    );
    enabled_node(&h, "grid_a").click();
    h.run();
    enabled_node(&h, "grid_b").click_modifiers(Modifiers::COMMAND);
    h.run();
    assert_eq!(h.state().scene().selection.len(), 2);
    h.get_by_label("Combine").click();
    h.run();
    assert!(h.state().last_boolean_ms.is_none());
    enabled_node(&h, "Merge").click();
    h.step();
    let mut seen_progress: Option<String> = None;
    let mut seen_cancel = false;
    let mut guard = 0;
    while h.state().is_busy() && guard < 6000 {
        if seen_progress.is_none() {
            seen_progress = h.state().async_progress();
        }
        if h.query_by_label("Cancel operation").is_some() {
            seen_cancel = true;
        }
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(2));
        guard += 1;
    }
    assert!(
        !h.state().is_busy(),
        "async boolean did not finish in {guard} steps"
    );
    let prog = seen_progress.expect("progress text observed while busy");
    assert!(prog.starts_with("Merging… "), "progress={prog}");
    assert!(prog.ends_with(" s"), "progress={prog}");
    let elapsed_part = prog.trim_start_matches("Merging… ").trim_end_matches(" s");
    assert!(elapsed_part.parse::<f64>().is_ok(), "progress={prog}");
    assert!(
        seen_cancel,
        "Cancel operation button must be present while busy"
    );
    let ms = h
        .state()
        .last_boolean_ms
        .expect("last_boolean_ms set on async completion");
    assert!(ms > 0.0, "async boolean timing {ms}");
    assert_eq!(
        h.state().scene().objects.len(),
        1,
        "status={}",
        h.state().status_message()
    );
    assert!(
        h.state()
            .status_message()
            .starts_with("Boolean: Merge (2 operands) — \"grid_a\" + \"grid_b\" → \"grid_a\""),
        "{}",
        h.state().status_message()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
