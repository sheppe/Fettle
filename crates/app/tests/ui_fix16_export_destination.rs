// SPDX-License-Identifier: MIT
//! DR10-T2: Export dialog destination row, resolver-backed browsing/typing,
//! long-path truncation, and post-export destination status.

mod common;

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, ExportDlg, FettleApp};
use fettle_geom::{Vec3, shapes::box_mesh};
use fettle_scene::command::Command;
use std::path::PathBuf;

fn tmpdir(tag: &str) -> PathBuf {
    // Short path under /tmp so the row shows the full folder without the
    // long scratch TMPDIR prefix; the long-path test covers truncation.
    let dir = PathBuf::from("/tmp").join(format!("fettle-fx16-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn harness() -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::with_options(AppOptions::default()))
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

fn painted_texts(h: &Harness<'static, FettleApp>) -> Vec<String> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<String>) {
        match s {
            egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn painted_rects(h: &Harness<'static, FettleApp>) -> Vec<egui::Rect> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::Rect>) {
        match s {
            egui::epaint::Shape::Rect(r) => out.push(r.rect),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn export_card_rect(h: &Harness<'static, FettleApp>) -> egui::Rect {
    painted_rects(h)
        .into_iter()
        .filter(|r| (r.width() - 520.0).abs() <= 4.0 && r.height() > 80.0)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .expect("Export dialog card")
}

fn file_name_focused(h: &Harness<'static, FettleApp>) -> bool {
    h.query_all_by_label("File name")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .map(|n| n.accesskit_node().is_focused())
        .unwrap_or(false)
}

fn dialog_button<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let card = export_card_rect(h).expand(4.0);
    h.get_all_by_label(label)
        .find(|n| {
            n.accesskit_node().role() == egui::Role::Button
                && !n.accesskit_node().is_disabled()
                && card.contains_rect(n.rect())
        })
        .unwrap_or_else(|| panic!("enabled dialog button {label} not found inside {card:?}"))
}

#[test]
fn export_dialog_shows_destination_on_open_and_after_browse() {
    let root = tmpdir("browse");
    let project = root.join("project");
    let browsed = root.join("browsed");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::create_dir_all(&browsed).unwrap();
    let project_s = project.to_string_lossy().into_owned();
    let browsed_s = browsed.to_string_lossy().into_owned();

    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().project_dir = project.clone();
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
    assert!(h.query_by_label("Save to").is_some(), "destination label");
    assert!(
        h.query_by_label(&project_s).is_some(),
        "destination folder must be visible on first open: {project_s}"
    );
    {
        let card = export_card_rect(&h);
        let btn = dialog_button(&h, "Export").rect();
        assert!(
            card.contains_rect(btn),
            "Export button must not clip outside the dialog card: btn={btn:?} card={card:?}"
        );
    }
    // The row is read-only text: no focus stop and no input; clicking it keeps
    // focus on the autofocused File name field.
    assert!(file_name_focused(&h), "File name should be autofocused");
    let value_center = h.query_by_label(&project_s).unwrap().rect().center();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(value_center));
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos: value_center,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.step();
    h.step();
    assert!(
        file_name_focused(&h),
        "clicking the destination row must not move focus off File name"
    );

    // Inject a Browse… answer: the row must follow the chosen folder.
    h.state_mut().file_dialog.push_paths(vec![
        browsed.join("picked.stl").to_string_lossy().into_owned(),
    ]);
    enabled_node(&h, "Browse…").click();
    h.run();
    match h.state().dialog.clone() {
        Some(Dialog::Export(d)) => {
            assert_eq!(d.file_name, "picked.stl");
            assert_eq!(d.browse_dir, browsed_s);
        }
        other => panic!("expected Export dialog, got {other:?}"),
    }
    assert!(
        h.query_by_label(&browsed_s).is_some(),
        "destination row must show the Browse folder: {browsed_s}"
    );
    assert!(
        h.query_by_label(&project_s).is_none(),
        "old project folder must not linger in the row"
    );

    dialog_button(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    let written = browsed.join("picked.stl");
    assert!(
        written.is_file(),
        "Browse destination not written: {written:?}"
    );
    let status = h.state().status_message();
    let full = written.to_string_lossy();
    assert!(
        status.contains(&*full),
        "outside-cwd status must name the full destination; got {status:?}"
    );
    assert!(
        status.starts_with("Exported \"Box 1\" → "),
        "unexpected status: {status:?}"
    );
    // D-F10-7: the painted status line keeps the resolved destination path,
    // and its accessible name is the complete message (not folded/truncated).
    assert!(
        painted_texts(&h).iter().any(|t| t.as_str() == status),
        "painted status must keep the full export path: {status:?}"
    );
    assert!(
        h.query_by_label(status).is_some(),
        "status accessible name must be the full export message"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_row_follows_file_name_edits_and_absolute_path_wins() {
    let root = tmpdir("typed");
    let project = root.join("project");
    let browsed = root.join("browsed");
    let absolute_dir = root.join("absolute");
    for d in [&project, &browsed, &absolute_dir] {
        std::fs::create_dir_all(d).unwrap();
    }
    let browsed_s = browsed.to_string_lossy().into_owned();
    let absolute_dir_s = absolute_dir.to_string_lossy().into_owned();

    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().project_dir = browsed.clone();
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));

    // Relative subpath shows the effective folder (base + sub).
    fill_field(&mut h, "File name", "sub/typed.stl");
    let sub_folder = browsed.join("sub").to_string_lossy().into_owned();
    assert!(
        h.query_by_label(&sub_folder).is_some(),
        "relative subpath must show effective folder {sub_folder:?}"
    );
    assert!(h.query_by_label(&browsed_s).is_none());

    // Typed absolute path wins over the hidden browse_dir.
    let typed = absolute_dir.join("abs.stl");
    fill_field(&mut h, "File name", typed.to_str().unwrap());
    assert!(
        h.query_by_label(&absolute_dir_s).is_some(),
        "absolute File name must drive the destination row"
    );
    dialog_button(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(typed.is_file(), "typed absolute path not written");
    let status = h.state().status_message();
    let typed_s = typed.to_string_lossy();
    assert!(
        status.contains(&*typed_s),
        "external absolute destination must be shown in full: {status:?}"
    );

    // Empty/whitespace browse_dir falls back to project_dir in the row.
    h.state_mut().project_dir = project.clone();
    h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "model.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: "   ".into(),
    }));
    h.run();
    assert!(
        h.query_by_label(&project.to_string_lossy()).is_some(),
        "whitespace browse_dir must fall back to project_dir in the row"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn export_row_survives_warning_repair_first_and_empty_scope_states() {
    let root = tmpdir("states");
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let project_s = project.to_string_lossy().into_owned();
    let broken = root.join("broken.stl");
    let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(20.0));
    mesh.tris.pop();
    std::fs::write(&broken, fettle_io::stl::write_binary(&mesh)).unwrap();

    let mut h = harness();
    h.run();
    h.state_mut().project_dir = project.clone();
    h.state_mut()
        .engine
        .execute(&Command::Import {
            path_display: broken.to_string_lossy().into_owned(),
            path: broken.clone(),
            name: Some("broken".into()),
        })
        .unwrap();
    h.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "broken.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: project_s.clone(),
    }));
    h.run();
    assert!(h.query_by_label("Repair first").is_some());
    assert!(h.query_by_label("Export anyway").is_some());
    assert!(h.query_by_label("Save to").is_some());
    assert!(
        h.query_by_label(&project_s).is_some(),
        "warning state must keep the destination row"
    );
    // Repair first must not rebuild/lose the dialog's destination state.
    enabled_node(&h, "Repair first").click();
    h.run();
    match h.state().dialog.clone() {
        Some(Dialog::Export(d)) => {
            assert_eq!(d.browse_dir, project_s);
            assert_eq!(d.file_name, "broken.stl");
        }
        other => panic!("Repair first closed/changed the dialog: {other:?}"),
    }
    assert!(
        h.query_by_label(&project_s).is_some(),
        "destination row must survive Repair first refresh"
    );

    // Empty-scope state (no visible objects) still renders the destination row.
    let mut empty = harness();
    empty.run();
    empty.state_mut().project_dir = project.clone();
    empty.state_mut().dialog = Some(Dialog::Export(ExportDlg {
        file_name: "model.stl".into(),
        format: "STL".into(),
        units: "mm".into(),
        scope_all: true,
        error: String::new(),
        browse_dir: project_s.clone(),
    }));
    empty.run();
    assert!(
        empty
            .query_by_label("Nothing to export — the scene is empty.")
            .is_some(),
        "expected empty-scope state"
    );
    assert!(empty.query_by_label("Save to").is_some());
    assert!(
        empty.query_by_label(&project_s).is_some(),
        "empty-scope state must keep the destination row"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn long_destination_middle_truncates_with_full_path_tooltip() {
    let long_dir: PathBuf = std::env::temp_dir()
        .join("fettle-fix16-long")
        .join("a".repeat(48))
        .join("b".repeat(48))
        .join("c".repeat(48));
    let long_s = long_dir.to_string_lossy().into_owned();

    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().project_dir = long_dir;
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
    // Accessible name carries the untruncated folder path.
    let node = h
        .query_by_label(&long_s)
        .expect("accessible name must be the full destination folder");
    assert_eq!(node.accesskit_node().role(), egui::Role::Label);
    let r = node.rect();
    assert!(
        r.width() <= 420.5 && r.height() <= 24.0,
        "destination value exceeds UX budget: {r:?}"
    );
    let card = export_card_rect(&h);
    assert!(
        r.left() >= card.left() - 0.5 && r.right() <= card.right() + 0.5,
        "destination row overflows the dialog card: row={r:?} card={card:?}"
    );

    // Visible painted text is middle-truncated (accessible name stays full).
    let painted = painted_texts(&h);
    let visible = painted
        .iter()
        .find(|t| t.starts_with("/") && t.contains('…') && t.ends_with("ccc"))
        .expect("visible destination must be middle-truncated with ellipsis");
    assert!(visible.chars().count() <= 56, "{visible:?}");
    assert_ne!(visible, &long_s);

    // Hovering the truncated row exposes the complete path in a tooltip too.
    let before = h.query_all_by_label(&long_s).count();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(r.center()));
    h.step();
    h.run();
    assert!(
        h.query_all_by_label(&long_s).count() > before,
        "hover tooltip must carry the full destination path"
    );
}

#[test]
fn export_inside_cwd_status_is_cwd_relative_for_browse_and_typed_absolute() {
    let cwd = std::env::current_dir().unwrap();
    let inside = cwd
        .join("target")
        .join(format!("fettle-fx16-inside-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&inside);
    std::fs::create_dir_all(&inside).unwrap();
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    h.state_mut().project_dir = inside.clone();
    open_menu(&mut h, "File", "Export…");
    assert!(matches!(h.state().dialog, Some(Dialog::Export(_))));
    let inside_s = inside.to_string_lossy().into_owned();
    assert!(
        h.query_by_label(&inside_s).is_some(),
        "row should show the inside-cwd project folder"
    );
    dialog_button(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    let file1 = inside.join("model.stl");
    assert!(file1.is_file(), "model.stl not written");
    let rel1 = file1
        .strip_prefix(&cwd)
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let status1 = h.state().status_message().to_string();
    assert!(
        status1.contains(&format!("→ {rel1} (12 tris).")),
        "inside-cwd export must use cwd-relative display; got {status1:?}"
    );
    assert!(
        !status1.contains(cwd.to_string_lossy().as_ref()),
        "inside-cwd status must not print the absolute cwd: {status1:?}"
    );
    assert!(
        painted_texts(&h).iter().any(|t| t == &status1),
        "painted inside-cwd status must keep the relative path: {status1:?}"
    );
    assert!(
        h.query_by_label(&status1).is_some(),
        "status accessible name must be the complete inside-cwd message"
    );

    // Typed absolute path that is still under cwd also reports cwd-relative.
    open_menu(&mut h, "File", "Export…");
    let typed = inside.join("typed.stl");
    fill_field(&mut h, "File name", typed.to_str().unwrap());
    dialog_button(&h, "Export").click();
    h.run();
    assert_eq!(
        h.state().dialog,
        None,
        "status={}",
        h.state().status_message()
    );
    assert!(typed.is_file(), "typed.stl not written");
    let rel2 = typed
        .strip_prefix(&cwd)
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let status2 = h.state().status_message().to_string();
    assert!(
        status2.contains(&format!("→ {rel2} (12 tris).")),
        "absolute-under-cwd export must use cwd-relative display; got {status2:?}"
    );
    let _ = std::fs::remove_dir_all(&inside);
}
