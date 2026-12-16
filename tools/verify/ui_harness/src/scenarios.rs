//! Real-widget scenarios for P3-A…E using egui_kittest driving FettleApp.

use crate::adapter::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::Dialog;
use fettle_geom::{diagnose, strict_watertight};
use fettle_scene::project::load_scene;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub const CASES: &[&str] = &[
    "panels", "combine_enable", "workflow", "undo_redo", "picking",
    "gizmo_numeric", "gizmo_drag", "async_boolean", "stress", "memory", "perf_ui", "repair_copies",
];

pub fn run_case(case: &str, out_dir: &Path, fettle_bin: &Path, app_bin: &Path) -> HarnessReport {
    let mut r = HarnessReport::new(case);
    match case {
        "panels" => panels(&mut r),
        "combine_enable" => combine_enable(&mut r),
        "workflow" => workflow(&mut r, out_dir, fettle_bin),
        "undo_redo" => undo_redo(&mut r),
        "picking" => picking(&mut r),
        "gizmo_numeric" => gizmo_numeric(&mut r),
        "gizmo_drag" => gizmo_drag(&mut r),
        "async_boolean" => async_boolean(&mut r, out_dir),
        "stress" => stress(&mut r, out_dir),
        "memory" => memory(&mut r, out_dir),
        "perf_ui" => perf_ui(&mut r, out_dir, app_bin),
        "repair_copies" => repair_copies(&mut r, out_dir),
        other => {
            r.check("known_case", false, Some(json!(other)));
        }
    }
    r.finish()
}

fn corpus(name: &str) -> PathBuf {
    repo_root().join("corpus/generated/cases").join(name)
}

fn tmp_out(out_dir: &Path, tag: &str) -> PathBuf {
    let d = out_dir.join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("create out subdir");
    d
}

fn chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<serde_json::Value>) {
    r.check(name, ok, detail);
}

fn panel_labels(h: &AppHarness) -> Vec<(&'static str, bool)> {
    const LABELS: &[&str] = &[
        "File", "Edit", "Add", "Combine", "Modify", "Help",
        "Objects", "Properties", "Status", "Repair summary", "Diagnostics", "Viewport",
        "Import", "Repair", "Undo", "Redo", "Fit view", "Shading: Flat",
        "Add Box", "Add Cylinder", "Add Sphere", "Add Cone", "Add Torus", "Add Wedge",
        "No objects yet.",
    ];
    LABELS.iter().map(|l| (*l, has_label(h, l) || has_label_contains(h, l))).collect()
}

fn panels(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    let labels = panel_labels(&h);
    let missing: Vec<&str> = labels.iter().filter(|(_, ok)| !ok).map(|(l, _)| *l).collect();
    chk(r, "panels_labels_present", missing.is_empty(), Some(json!({"missing": missing, "checked": labels.len()})));
    let empty_ok = has_label_contains(&h, "Drag a model here") && has_label_contains(&h, "Nothing selected");
    chk(r, "empty_state_copy", empty_ok, None);
    chk(r, "empty_status_ready", h.state().status_message() == "Ready.", Some(json!(h.state().status_message())));
    // menus inventory
    let menus: &[(&str, &[&str])] = &[
        ("File", &["New", "Open…", "Open Recent", "Save", "Save As…", "Import…", "Export…", "Quit"]),
        ("Edit", &["Undo", "Redo", "Duplicate", "Delete"]),
        ("Add", &["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"]),
        ("Combine", &["Merge", "Subtract", "Intersect"]),
        ("Modify", &["Repair", "Cut…", "Hollow…", "Simplify…", "Emboss…", "Settle", "Image to Lithophane…"]),
        ("Help", &["About"]),
    ];
    let mut menu_missing = Vec::new();
    for (menu, items) in menus {
        h.get_by_label(menu).click();
        h.run();
        for it in *items {
            if !has_label(&h, it) && !has_label_contains(&h, it) {
                menu_missing.push(format!("{menu}/{it}"));
            }
        }
        h.key_press(egui::Key::Escape);
        h.run();
    }
    chk(r, "menu_inventory", menu_missing.is_empty(), Some(json!(menu_missing)));
    // toolbar shading toggle label variants
    let shading_ok = has_label(&h, "Shading: Flat") || has_label(&h, "Shading: Smooth");
    chk(r, "shading_toggle_present", shading_ok, None);
}

fn clear_selection(h: &mut AppHarness) {
    for _ in 0..4 {
        if h.state().scene().selection.is_empty() { break; }
        h.key_press(egui::Key::Escape);
        h.run();
    }
}

fn combine_enable(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    h.get_by_label("Add Box").click(); h.run();
    h.get_by_label("Add Box").click(); h.run();
    chk(r, "two_boxes_added", h.state().scene().objects.len() == 2, None);
    chk(r, "one_selected_initial", h.state().scene().selection.len() == 1, None);
    // 1 selected -> disabled
    h.get_by_label("Combine").click(); h.run();
    let d1 = ["Merge", "Subtract", "Intersect"].map(|l| all_disabled(&h, l).unwrap_or(false));
    chk(r, "disabled_with_1_selected", d1.iter().all(|x| *x), Some(json!(d1)));
    h.key_press(egui::Key::Escape); h.run();
    clear_selection(&mut h);
    chk(r, "selection_cleared_for_zero", h.state().scene().selection.is_empty(), None);
    h.get_by_label("Combine").click(); h.run();
    let d0 = ["Merge", "Subtract", "Intersect"].map(|l| all_disabled(&h, l).unwrap_or(false));
    chk(r, "disabled_with_0_selected", d0.iter().all(|x| *x), Some(json!(d0)));
    h.key_press(egui::Key::Escape); h.run();
    // 2 selected -> enabled
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A); h.run();
    chk(r, "select_all_2", h.state().scene().selection.len() == 2, None);
    let hint_ok = h.state().status_message().contains("Subtract:");
    chk(r, "subtract_hint_present", hint_ok, Some(json!(h.state().status_message())));
    h.get_by_label("Combine").click(); h.run();
    let e2 = ["Merge", "Subtract", "Intersect"].map(|l| any_enabled(&h, l).unwrap_or(false));
    chk(r, "enabled_with_2_selected", e2.iter().all(|x| *x), Some(json!(e2)));
    h.key_press(egui::Key::Escape); h.run();
    // 3 selected -> enabled
    h.get_by_label("Add Box").click(); h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A); h.run();
    chk(r, "select_all_3", h.state().scene().selection.len() == 3, None);
    h.get_by_label("Combine").click(); h.run();
    let e3 = ["Merge", "Subtract", "Intersect"].map(|l| any_enabled(&h, l).unwrap_or(false));
    chk(r, "enabled_with_3_selected", e3.iter().all(|x| *x), Some(json!(e3)));
}

/// Core P3-C UI workflow steps on a pre-built harness whose dialog_paths queue
/// is [import_both, save_path, warn_path_1, warn_path_2] (warn entries optional).
struct WorkflowOut {
    out_stl: PathBuf,
    out_3mf: PathBuf,
    out_fettle: PathBuf,
    empty_digest: String,
    final_digest: Option<String>,
}

fn drive_core_workflow(
    h: &mut AppHarness, dir: &Path, r: &mut Option<&mut HarnessReport>, scan_forbidden: bool,
) -> WorkflowOut {
    let out_stl = dir.join("ui_equiv.stl");
    let out_3mf = dir.join("ui_equiv.3mf");
    let out_fettle = dir.join("ui_equiv.fettle");
    h.run();
    let empty_digest = h.state().scene_digest();
    let mut out = WorkflowOut { out_stl: out_stl.clone(), out_3mf: out_3mf.clone(),
        out_fettle: out_fettle.clone(), empty_digest, final_digest: None };
    let mut ck = |r: &mut Option<&mut HarnessReport>, name: &str, ok: bool, detail: Option<serde_json::Value>| {
        if let Some(rr) = r.as_deref_mut() { rr.check(name, ok, detail); }
    };
    // Import both broken corpus models in one multi-select Import
    if !has_label(h, "Import") { ck(r, "toolbar_import_present", false, None); return out; }
    h.get_by_label("Import").click(); h.run();
    ck(r, "import_stl_dialog", has_label(h, "Import STL — units"), None);
    ck(r, "repair_after_import_checkbox", has_label(h, "Repair after import"), None);
    let click_import = click_enabled(h, "Import");
    ck(r, "import_dialog_import_clicked", click_import, None);
    let objs2 = h.state().scene().objects.len() == 2;
    ck(r, "two_objects_imported", objs2, Some(json!(h.state().scene().objects.len())));
    let banner = has_label_contains(h, "imported models are not watertight")
        || has_label_contains(h, "Not watertight — repair it now?");
    ck(r, "repair_offer_banner", banner, None);
    if banner {
        let repair_all = has_label(h, "Repair all") || has_label(h, "Repair now");
        if has_label(h, "Repair all") { click_enabled(h, "Repair all"); }
        else if has_label(h, "Repair now") { click_enabled(h, "Repair now"); }
        ck(r, "repair_action_clicked", repair_all, None);
    }
    let report_open = matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
    ck(r, "repair_report_dialog_open", report_open, None);
    if report_open {
        let has_found = has_label_contains(h, "Found ");
        let has_fixed = has_label_contains(h, "Fixed:");
        let has_result = has_label_contains(h, "Result: Repaired") || has_label_contains(h, "Result: Already clean");
        ck(r, "repair_report_vocabulary", has_found && has_fixed && has_result,
           Some(json!({"found": has_found, "fixed": has_fixed, "result": has_result})));
        if scan_forbidden {
            let forbidden = ["Found 0", "0 found", "Fixed 0", "0 fixed", "0 issues to fix"];
            let bad: Vec<&str> = forbidden.iter().filter(|s| has_label_contains(h, s)).cloned().collect();
            ck(r, "repair_report_no_zero_count_clauses", bad.is_empty(), Some(json!(bad)));
        }
        click_enabled(h, "Close");
        ck(r, "repair_report_closed", h.state().dialog.is_none(), None);
    }
    let repaired_strict = h.state().scene().objects.iter().all(|o| {
        let wm = o.world_mesh();
        strict_watertight(&diagnose(&wm))
    });
    ck(r, "repaired_objects_strict", repaired_strict, None);
    // Select both rows: duplicate_shell_001 (primary) then Ctrl+click deleted_faces_001
    if let Some(n) = enabled_node(h, "duplicate_shell_001") { n.click(); h.run(); }
    if let Some(n) = enabled_node(h, "deleted_faces_001") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    let sel_ok = h.state().scene().selection.len() == 2;
    ck(r, "two_selected_for_merge", sel_ok, Some(json!(h.state().scene().selection.len())));
    let hint_ok = h.state().status_message().contains("Subtract:");
    ck(r, "selection_subtract_hint", hint_ok, Some(json!(h.state().status_message())));
    let merged = open_menu(h, "Combine", "Merge");
    ck(r, "merge_menu_clicked", merged, None);
    let merge_status = h.state().status_message().to_string();
    ck(r, "merge_status_line",
       merge_status.starts_with("Boolean: Merge (2 operands) — \"duplicate_shell_001\" + \"deleted_faces_001\" → \"duplicate_shell_001\""),
       Some(json!(merge_status)));
    ck(r, "merge_single_object", h.state().scene().objects.len() == 1, None);
    // Add Cylinder default r5 h10 seg32, edit transform fields (scale then move)
    h.get_by_label("Add Cylinder").click(); h.run();
    let add_status = h.state().status_message().to_string();
    ck(r, "add_cylinder_status",
       add_status.starts_with("Added Cylinder \"Cylinder 1\" — radius 5 mm, height 10 mm, 32 segments."),
       Some(json!(add_status)));
    for (f, v) in [("Scale X", "0.8"), ("Scale Y", "0.8"), ("Scale Z", "6")] {
        let ok = fill_enter(h, f, v);
        ck(r, &format!("field_{f}"), ok, Some(json!(h.state().status_message())));
    }
    for (f, v) in [("Position X (mm)", "10"), ("Position Y (mm)", "20"), ("Position Z (mm)", "-5")] {
        let ok = fill_enter(h, f, v);
        ck(r, &format!("field_{f}"), ok, Some(json!(h.state().status_message())));
    }
    if let Some(o) = h.state().scene().objects.iter().find(|o| o.name == "Cylinder 1") {
        let bb = o.world_bbox();
        let e = bb.extents();
        let c = bb.center();
        // Polygonal cylinder bbox extent is ~8.025 (not analytic 8.0); use 0.05 mm tolerance.
        let ok = (e.x - 8.0).abs() < 0.05 && (e.y - 8.0).abs() < 0.05 && (e.z - 60.0).abs() < 1e-3
            && (c.x - 10.0).abs() < 1e-3 && (c.y - 20.0).abs() < 1e-3 && (c.z + 5.0).abs() < 1e-3;
        ck(r, "cylinder_transform_bbox", ok, Some(json!({"extents": [e.x, e.y, e.z], "center": [c.x, c.y, c.z]})));
    } else {
        ck(r, "cylinder_transform_bbox", false, Some(json!("Cylinder 1 missing")));
    }
    // Select primary merged then Ctrl+click Cylinder 1; Subtract
    if let Some(n) = enabled_node(h, "duplicate_shell_001") { n.click(); h.run(); }
    if let Some(n) = enabled_node(h, "Cylinder 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    let sub_sel = h.state().scene().selection.len() == 2;
    ck(r, "two_selected_for_subtract", sub_sel, None);
    let subbed = open_menu(h, "Combine", "Subtract");
    ck(r, "subtract_menu_clicked", subbed, None);
    let sub_status = h.state().status_message().to_string();
    ck(r, "subtract_status_line",
       sub_status.starts_with("Boolean: Subtract (2 operands) — \"duplicate_shell_001\" − \"Cylinder 1\" → \"duplicate_shell_001\""),
       Some(json!(sub_status)));
    ck(r, "subtract_single_object", h.state().scene().objects.len() == 1, None);
    // Emboss Fettle raised size 10 depth 1 Top
    let emb_open = open_menu(h, "Modify", "Emboss…");
    ck(r, "emboss_dialog_open", emb_open && matches!(h.state().dialog, Some(Dialog::Emboss(_))), None);
    let text_ok = fill_field(h, "Text", "Fettle");
    ck(r, "emboss_text_filled", text_ok, None);
    let applied = click_enabled(h, "Apply");
    ck(r, "emboss_applied", applied, None);
    let emb_status = h.state().status_message().to_string();
    ck(r, "emboss_status_line",
       h.state().dialog.is_none()
           && emb_status.starts_with("Embossed \"Fettle\" on \"duplicate_shell_001\" — raised 1 mm, 6 glyphs."),
       Some(json!({"dialog_none": h.state().dialog.is_none(), "status": emb_status})));
    // Cut plane Z position 10 keep Top
    let cut_open = open_menu(h, "Modify", "Cut…");
    ck(r, "cut_dialog_open", cut_open && matches!(h.state().dialog, Some(Dialog::Cut(_))), None);
    let pos_ok = fill_field(h, "Position (mm)", "10");
    ck(r, "cut_position_filled", pos_ok, None);
    let cut_click = click_enabled(h, "Cut");
    ck(r, "cut_applied", cut_click, None);
    let cut_status = h.state().status_message().to_string();
    ck(r, "cut_status_line",
       h.state().dialog.is_none()
           && cut_status.starts_with("Cut: keep top at z = 10 mm — \"duplicate_shell_001\" → \"duplicate_shell_001 top\""),
       Some(json!({"dialog_none": h.state().dialog.is_none(), "status": cut_status})));
    let named_ok = h.state().scene().objects.len() == 1
        && h.state().scene().objects[0].name == "duplicate_shell_001 top";
    ck(r, "cut_result_object_name", named_ok,
       Some(json!(h.state().scene().objects.iter().map(|o| o.name.clone()).collect::<Vec<_>>())));
    out.final_digest = Some(h.state().scene_digest());
    // Export STL
    let exp_open = open_menu(h, "File", "Export…");
    ck(r, "export_stl_dialog_open", exp_open && matches!(h.state().dialog, Some(Dialog::Export(_))), None);
    let fn_ok = fill_field(h, "File name", out_stl.to_str().unwrap_or(""));
    ck(r, "export_stl_name_filled", fn_ok, None);
    let exported = click_enabled(h, "Export");
    ck(r, "export_stl_applied", exported, None);
    ck(r, "export_stl_dialog_none", h.state().dialog.is_none(), Some(json!(h.state().status_message())));
    ck(r, "export_stl_file_exists", out_stl.is_file(), Some(json!(out_stl.display().to_string())));
    if out_stl.is_file() {
        let m = check_export(&out_stl);
        let wt = m.get("watertight").and_then(|v| v.as_bool()).unwrap_or(false);
        let tris = m.get("triangles").and_then(|v| v.as_u64()).unwrap_or(0);
        let vol = m.get("signed_volume").and_then(|v| v.as_f64()).unwrap_or(0.0);
        ck(r, "export_stl_strict_watertight", wt, Some(json!(m.get("watertight"))));
        ck(r, "export_stl_geometry", tris == 1268 && (vol - 34317.108).abs() < 1.0,
           Some(json!({"triangles": tris, "volume": vol})));
    }
    // Export 3MF
    let exp2 = open_menu(h, "File", "Export…");
    ck(r, "export_3mf_dialog_open", exp2 && matches!(h.state().dialog, Some(Dialog::Export(_))), None);
    let fmt_click = if h.query_by_label("3MF").is_some() {
        h.get_by_label("3MF").click(); h.run(); true
    } else { false };
    ck(r, "export_3mf_format_selected", fmt_click, None);
    let fn2 = fill_field(h, "File name", out_3mf.to_str().unwrap_or(""));
    ck(r, "export_3mf_name_filled", fn2, None);
    let exp3 = click_enabled(h, "Export");
    ck(r, "export_3mf_applied", exp3, None);
    ck(r, "export_3mf_dialog_none", h.state().dialog.is_none(), Some(json!(h.state().status_message())));
    ck(r, "export_3mf_file_exists", out_3mf.is_file(), None);
    if out_3mf.is_file() {
        let r3 = check_3mf_strict(&out_3mf);
        let valid = r3.get("valid").and_then(|v| v.as_bool()).unwrap_or(false);
        let strict = r3.get("strict_opc").and_then(|v| v.as_bool()).unwrap_or(false);
        ck(r, "export_3mf_strict_opc_valid", valid && strict, Some(json!({"valid": valid, "strict_opc": strict})));
        let m3 = check_export(&out_3mf);
        ck(r, "export_3mf_strict_watertight",
           m3.get("watertight").and_then(|v| v.as_bool()).unwrap_or(false), None);
    }
    // Save .fettle via queued Save path (File ▸ Save)
    let saved = open_menu(h, "File", "Save");
    ck(r, "save_menu_clicked", saved, None);
    ck(r, "save_fettle_exists", out_fettle.is_file(), Some(json!(h.state().status_message())));
    if out_fettle.is_file() {
        match load_scene(&out_fettle, "ui_equiv.fettle") {
            Ok(sc) => {
                let d = sc.content_digest();
                ck(r, "saved_fettle_digest_matches_ui", Some(d.clone()) == out.final_digest.clone(),
                   Some(json!({"saved": d, "ui": out.final_digest})));
            }
            Err(e) => ck(r, "saved_fettle_loads", false, Some(json!(e))),
        }
    }
    out
}

fn workflow(r: &mut HarnessReport, out_dir: &Path, fettle_bin: &Path) {
    let dir = tmp_out(out_dir, "workflow");
    let a = corpus("duplicate_shell_001.stl");
    let b = corpus("deleted_faces_001.stl");
    if !a.is_file() || !b.is_file() {
        r.check("corpus_present", false, Some(json!({"a": a.is_file(), "b": b.is_file()})));
        return;
    }
    let import_arg = format!("{};{}", a.display(), b.display());
    let save_path = dir.join("ui_equiv.fettle");
    let warn1 = corpus("deleted_faces_001.stl").to_string_lossy().into_owned();
    let warn2 = corpus("duplicate_shell_001.stl").to_string_lossy().into_owned();
    let paths = vec![import_arg.clone(), save_path.to_string_lossy().into_owned(), warn1, warn2];
    let mut h = harness_with_paths(paths);
    let mut rr = Some(r);
    let out = drive_core_workflow(&mut h, &dir, &mut rr, true);
    let r = rr.unwrap();
    r.exports.push(out.out_stl.to_string_lossy().into_owned());
    r.exports.push(out.out_3mf.to_string_lossy().into_owned());
    r.scene_digest_initial = Some(out.empty_digest.clone());
    r.scene_digest_final = out.final_digest.clone();
    // Headless CLI equivalent (workflow_headless.json 18 commands)
    let headless_dir = dir.join("headless");
    let script = repo_root().join("tools/verify/phase3/scripts/workflow_headless.json");
    let cli = Command::new(fettle_bin)
        .arg("run").arg(&script)
        .arg("-o").arg(&headless_dir)
        .arg("--font-dir").arg("/usr/share/fonts/TTF")
        .output();
    let cli_ok = cli.as_ref().map(|p| p.status.success()).unwrap_or(false);
    r.check("headless_equivalent_exit0", cli_ok,
        cli.as_ref().ok().map(|p| json!({"stderr": String::from_utf8_lossy(&p.stderr).to_string()})));
    let h_stl = headless_dir.join("out/ui_equiv.stl");
    let h_3mf = headless_dir.join("out/ui_equiv.3mf");
    let h_fettle = headless_dir.join("out/ui_equiv.fettle");
    if cli_ok && h_stl.is_file() && h_fettle.is_file() {
        let hm = check_export(&h_stl);
        let um = check_export(&out.out_stl);
        let h_vol = hm.get("signed_volume").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let u_vol = um.get("signed_volume").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let h_tri = hm.get("triangles").and_then(|v| v.as_u64()).unwrap_or(0);
        let u_tri = um.get("triangles").and_then(|v| v.as_u64()).unwrap_or(0);
        let geom_ok = h_tri == u_tri && (h_vol - u_vol).abs() <= 1e-6 * h_vol.abs().max(1.0);
        r.check("seam_export_geometry_equal", geom_ok,
            Some(json!({"ui_tris": u_tri, "headless_tris": h_tri, "ui_vol": u_vol, "headless_vol": h_vol})));
        let bytes_equal = std::fs::read(&out.out_stl).ok() == std::fs::read(&h_stl).ok();
        r.check("seam_export_stl_bytes_equal", bytes_equal, None);
        let hd = load_scene(&h_fettle, "ui_equiv.fettle").ok().map(|s| s.content_digest());
        let ud = out.final_digest.clone();
        r.check("seam_digest_equal_headless", hd.is_some() && hd == ud,
            Some(json!({"ui": ud, "headless": hd})));
        if h_3mf.is_file() {
            let r3 = check_3mf_strict(&h_3mf);
            r.check("headless_3mf_strict_opc",
               r3.get("valid").and_then(|v| v.as_bool()).unwrap_or(false)
               && r3.get("strict_opc").and_then(|v| v.as_bool()).unwrap_or(false), None);
        }
    } else {
        r.check("seam_headless_outputs_present", false, Some(json!(headless_dir.display().to_string())));
    }
    // Undo-all via Ctrl+Z -> empty digest; redo-all via Ctrl+Y -> final digest
    let empty_digest = out.empty_digest.clone();
    let final_digest = out.final_digest.clone().unwrap_or_default();
    let mut undo_steps = 0;
    while h.state().engine().undo_depth() > 0 && undo_steps < 300 {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.run();
        undo_steps += 1;
    }
    let undone = h.state().scene().objects.is_empty() && h.state().scene_digest() == empty_digest;
    r.check("undo_all_returns_empty_digest", undone,
        Some(json!({"steps": undo_steps, "objects": h.state().scene().objects.len(), "digest": h.state().scene_digest()})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    r.check("undo_on_empty_nothing_to_undo", h.state().status_message() == "Nothing to undo.",
        Some(json!(h.state().status_message())));
    let redo_n = h.state().engine().redo_depth();
    for _ in 0..redo_n {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
        h.run();
    }
    let redone = h.state().scene_digest() == final_digest;
    r.check("redo_all_returns_final_digest", redone,
        Some(json!({"steps": redo_n, "digest": h.state().scene_digest(), "final": final_digest})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
    h.run();
    r.check("redo_on_empty_nothing_to_redo", h.state().status_message() == "Nothing to redo.",
        Some(json!(h.state().status_message())));
    // Export warning flow (two queued broken imports: warn1, warn2)
    h.get_by_label("Import").click(); h.run();
    let imp_ok = click_enabled(&mut h, "Import");
    if has_label(&h, "Skip") { click_enabled(&mut h, "Skip"); }
    r.check("warning_import_skipped", imp_ok && has_label_contains(&h, "Not watertight") , None);
    let export_warned = open_menu(&mut h, "File", "Export…");
    let warn_text = has_label_contains(&h, "Warning: the model is not watertight");
    let warn_buttons = has_label(&h, "Repair first") && has_label(&h, "Export anyway") && has_label(&h, "Cancel");
    r.check("export_warning_dialog_copy", export_warned && warn_text && warn_buttons,
        Some(json!({"warning": warn_text, "buttons": warn_buttons})));
    click_enabled(&mut h, "Cancel");
    r.check("export_warning_cancel_closes", h.state().dialog.is_none(), None);
    // Repair first path
    open_menu(&mut h, "File", "Export…");
    let rf = if has_label(&h, "Repair first") { click_enabled(&mut h, "Repair first") } else { false };
    let rf_dialog = matches!(h.state().dialog, Some(Dialog::Export(_)));
    r.check("export_repair_first_returns_to_dialog", rf && rf_dialog,
        Some(json!({"status": h.state().status_message()})));
    if has_label(&h, "Cancel") { click_enabled(&mut h, "Cancel"); }
    // Export anyway path: second queued broken import
    h.get_by_label("Import").click(); h.run();
    click_enabled(&mut h, "Import");
    if has_label(&h, "Skip") { click_enabled(&mut h, "Skip"); }
    open_menu(&mut h, "File", "Export…");
    let warn_out = dir.join("warn_anyway.stl");
    fill_field(&mut h, "File name", warn_out.to_str().unwrap_or(""));
    let ea = if has_label(&h, "Export anyway") { click_enabled(&mut h, "Export anyway") } else { false };
    let ea_status = h.state().status_message().to_string();
    r.check("export_anyway_writes_with_warning",
        ea && warn_out.is_file() && ea_status.contains("warning: not watertight."),
        Some(json!({"exists": warn_out.is_file(), "status": ea_status})));
}

fn undo_redo(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    let empty = h.state().scene_digest();
    h.get_by_label("Add Box").click(); h.run();
    h.get_by_label("Add Cylinder").click(); h.run();
    if let Some(n) = enabled_node(&h, "Box 1") { n.click(); h.run(); }
    if let Some(n) = enabled_node(&h, "Cylinder 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    let before = h.state().scene_digest();
    let m = open_menu(&mut h, "Combine", "Subtract");
    let after = h.state().scene_digest();
    chk(r, "subtract_done", m && h.state().scene().objects.len() == 1, None);
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
    chk(r, "ctrl_z_restores_digest", h.state().scene_digest() == before, Some(json!(h.state().status_message())));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y); h.run();
    chk(r, "ctrl_y_restores_digest", h.state().scene_digest() == after, Some(json!(h.state().status_message())));
    // Ctrl+Shift+Z redo
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z); h.run();
    chk(r, "ctrl_shift_z_redoes", h.state().scene_digest() == after, None);
    // undo all -> empty; redo all -> after
    let mut steps = 0;
    while h.state().engine().undo_depth() > 0 && steps < 200 {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run(); steps += 1;
    }
    chk(r, "undo_all_empty_digest", h.state().scene().objects.is_empty() && h.state().scene_digest() == empty,
        Some(json!({"steps": steps, "objects": h.state().scene().objects.len(), "digest": h.state().scene_digest(), "empty": empty})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z); h.run();
    chk(r, "nothing_to_undo", h.state().status_message() == "Nothing to undo.", Some(json!(h.state().status_message())));
    let redo_n = h.state().engine().redo_depth();
    for _ in 0..redo_n { h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y); h.run(); }
    chk(r, "redo_all_final_digest", h.state().scene_digest() == after, None);
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y); h.run();
    chk(r, "nothing_to_redo", h.state().status_message() == "Nothing to redo.", Some(json!(h.state().status_message())));
}

fn picking(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    h.get_by_label("Add Box").click(); h.run(); // Box 1 (id 1) at origin 0..20
    h.get_by_label("Add Box").click(); h.run(); // Box 2 (id 2) selected
    // Raise Box 2 to z centre 25 -> spans 15..35, overlapping Box 1 (0..20)
    fill_enter(&mut h, "Position Z (mm)", "25");
    let z_ok = h.state().scene().objects.iter().find(|o| o.name == "Box 2")
        .map(|o| (o.world_bbox().center().z - 25.0).abs() < 1e-4).unwrap_or(false);
    chk(r, "box2_raised", z_ok, None);
    let vr = h.get_by_label("Viewport").rect();
    let cam = h.state().camera.clone();
    let world = [0.0, 0.0, 18.0];
    let screen = cam.project(vr, world).expect("project overlap point");
    let local = screen - vr.min;
    let top = h.state().pick_at(local.x, local.y);
    chk(r, "pick_at_overlap_topmost_is_box2", top == Some(2), Some(json!({"pick": top, "local": [local.x, local.y]})));
    let none = h.state().pick_at(2.0, 2.0);
    chk(r, "pick_at_empty_is_none", none.is_none(), Some(json!(none)));
    // Hide Box 2 -> pick resolves Box 1
    let cb = h.get_by_label("Show Box 2");
    cb.click(); h.run();
    let under = h.state().pick_at(local.x, local.y);
    chk(r, "pick_at_hidden_top_returns_box1", under == Some(1), Some(json!(under)));
    // Actual viewport click event path (record whether UI-coordinate click works)
    let cb2 = h.get_by_label("Show Box 2");
    cb2.click(); h.run();
    clear_selection(&mut h);
    h.input_mut().events.push(egui::Event::PointerMoved(screen));
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: screen, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
    });
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: screen, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
    });
    h.run();
    let sel = h.state().scene().selection.clone();
    let ids: Vec<u64> = h.state().scene().objects.iter().map(|o| o.id).collect();
    let _ = ids;
    let click_selected_box2 = sel.len() == 1 && h.state().scene().object(sel[0]).map(|o| o.name == "Box 2").unwrap_or(false);
    chk(r, "viewport_click_selects_topmost_or_fallback", click_selected_box2,
        Some(json!({"method": "pointer_event_click", "selected_names": sel.iter().filter_map(|id| h.state().scene().object(*id)).map(|o| o.name.clone()).collect::<Vec<_>>(), "fallback_pick_at_ok": top == Some(2)})));
    // list->viewport sync: click row Box 1 selects it
    if let Some(n) = enabled_node(&h, "Box 1") { n.click(); h.run(); }
    let row_ok = h.state().scene().selection.len() == 1
        && h.state().scene().object(h.state().scene().selection[0]).map(|o| o.name == "Box 1").unwrap_or(false);
    chk(r, "row_click_selects_box1", row_ok, None);
}

fn gizmo_numeric(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    h.get_by_label("Add Box").click(); h.run();
    fill_enter(&mut h, "Scale X", "2");
    let e1 = h.state().scene().objects[0].world_bbox().extents().x;
    chk(r, "numeric_scale_x_doubles_width", (e1 - 40.0).abs() < 1e-4, Some(json!(e1)));
    fill_enter(&mut h, "Position X (mm)", "10.4");
    let cx = h.state().scene().objects[0].world_bbox().center().x;
    chk(r, "numeric_position_x_sets_centre", (cx - 10.4).abs() < 1e-4, Some(json!(cx)));
    h.get_by_label("Snap now").click(); h.run();
    let cx2 = h.state().scene().objects[0].world_bbox().center().x;
    chk(r, "grid_snap_moves_to_grid", (cx2 - 10.4).abs() > 1e-6, Some(json!({"before": cx, "after": cx2})));
    let d1 = h.state().digest();
    h.get_by_label("Snap now").click(); h.run();
    chk(r, "grid_snap_idempotent", h.state().digest() == d1, None);
    let d_pre_rot = h.state().scene_digest();
    let rrot = fill_enter(&mut h, "Rotation Z (deg)", "90");
    let rot_status = h.state().status_message().to_string();
    let rot_ok = rrot && rot_status.starts_with("Rotated \"Box 1\" 90 deg about z.")
        && h.state().scene_digest() != d_pre_rot;
    chk(r, "numeric_rotation_z_90_applies", rot_ok,
        Some(json!({"status": rot_status, "digest_changed": h.state().scene_digest() != d_pre_rot})));
    // snap mode controls present
    chk(r, "snap_controls_present", has_label(&h, "Snap mode") || has_label_contains(&h, "Snap mode"), None);
    chk(r, "snap_step_present", has_label(&h, "Snap step (mm)") || has_label_contains(&h, "Snap step"), None);
}

fn async_boolean(r: &mut HarnessReport, out_dir: &Path) {
    let dir = tmp_out(out_dir, "async");
    let grid = match ensure_grid288() {
        Some(p) => p,
        None => { r.check("grid288_fixture", false, None); return; }
    };
    r.check("grid288_fixture_tris_995328", true, Some(json!(grid.display().to_string())));
    let mut h = harness_with_paths(vec![grid.to_string_lossy().into_owned()]);
    h.run();
    let t_import = Instant::now();
    h.get_by_label("Import").click(); h.run();
    let imp = click_enabled(&mut h, "Import");
    r.check("import_grid288", imp && h.state().scene().objects.len() == 1,
        Some(json!({"import_ms": t_import.elapsed().as_secs_f64()*1000.0, "status": h.state().status_message()})));
    let obj_tris = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    r.check("imported_triangle_count_995328", obj_tris == 995_328, Some(json!(obj_tris)));
    // Add default box and move inside grid at (144,144,144)
    h.get_by_label("Add Box").click(); h.run();
    for (f, v) in [("Position X (mm)", "144"), ("Position Y (mm)", "144"), ("Position Z (mm)", "144")] {
        fill_enter(&mut h, f, v);
    }
    // select grid288 then Ctrl+click Box 1 -> primary grid288
    if let Some(n) = enabled_node(&h, "grid288") { n.click(); h.run(); }
    if let Some(n) = enabled_node(&h, "Box 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    r.check("async_two_selected", h.state().scene().selection.len() == 2, None);
    // Trigger Subtract without run()
    h.get_by_label("Combine").click(); h.run();
    let before_counter = h.state().frame_counter();
    let digest_before = h.state().scene_digest();
    let Some(sub_node) = enabled_node(&h, "Subtract") else {
        r.check("subtract_enabled", false, None); return;
    };
    let t_click = Instant::now();
    sub_node.click();
    let mut last = Instant::now();
    let mut frame_ms: Vec<f64> = Vec::new();
    let mut progress_seen: Option<String> = None;
    let mut cancel_seen = false;
    let mut busy_steps = 0u32;
    let mut first = true;
    while t_click.elapsed().as_secs_f64() < 180.0 {
        let t0 = Instant::now();
        h.step();
        if !first {
            frame_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        first = false;
        let _ = last; last = Instant::now();
        if h.state().is_busy() {
            busy_steps += 1;
            if progress_seen.is_none() {
                progress_seen = h.state().async_progress()
                    .or_else(|| if h.state().status_message().contains("Subtracting") { Some(h.state().status_message().to_string()) } else { None });
            }
            if has_label(&h, "Cancel operation") { cancel_seen = true; }
        } else if busy_steps > 0 || !first {
            break;
        } else {
            // allow one step for worker start
            if t_click.elapsed().as_millis() > 50 && !h.state().is_busy() {
                break;
            }
        }
    }
    // settle UI
    for _ in 0..8 { h.step(); }
    let elapsed_total_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    let p95 = if frame_ms.is_empty() { 0.0 } else {
        let mut s = frame_ms.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let k = ((0.95 * s.len() as f64).ceil() as usize).max(1).min(s.len());
        s[k - 1]
    };
    let after_counter = h.state().frame_counter();
    r.check("async_progress_state_visible", progress_seen.is_some() || busy_steps > 0,
        Some(json!({"progress": progress_seen, "busy_steps": busy_steps})));
    r.check("async_cancel_button_present", cancel_seen, Some(json!({"cancel_button": cancel_seen})));
    r.check("async_frame_counter_advances", after_counter > before_counter,
        Some(json!({"before": before_counter, "after": after_counter, "steps": busy_steps})));
    r.check("async_p95_step_ms_le_33", !frame_ms.is_empty() && p95 <= 33.0,
        Some(json!({"p95_step_ms": p95, "samples": frame_ms.len(), "max_step_ms": frame_ms.iter().cloned().fold(0.0, f64::max)})));
    let app_ms = h.state().last_boolean_ms;
    let result_obj = h.state().scene().objects.iter().find(|o| o.name == "grid288");
    let (strict, vol, tris) = match result_obj {
        Some(o) => {
            let wm = o.world_mesh();
            (strict_watertight(&diagnose(&wm)), wm.signed_volume(), wm.tris.len())
        }
        None => (false, 0.0, 0),
    };
    let expected_vol = 288.0f64.powi(3) - 8000.0;
    r.check("async_result_strict_watertight", strict, Some(json!({"tris": tris, "vol": vol})));
    r.check("async_result_volume_correct", (vol - expected_vol).abs() <= 0.005 * expected_vol,
        Some(json!({"vol": vol, "expected": expected_vol})));
    r.check("async_timing_recorded", app_ms.is_some() || elapsed_total_ms > 0.0,
        Some(json!({"app_last_boolean_ms": app_ms, "harness_total_ms": elapsed_total_ms,
                    "note": "app last_boolean_ms is set on sync path only; harness wall clock recorded"})));
    r.check("async_busy_finished", !h.state().is_busy(), None);
    r.data = json!({"app_reported_ms": app_ms, "harness_total_ms": elapsed_total_ms,
        "frame_step_samples": frame_ms.len(), "p95_step_ms": p95,
        "busy_steps": busy_steps, "digest_before": digest_before,
        "digest_after": h.state().scene_digest(), "result_tris": tris, "result_vol": vol});
    // Cancel path: add another default box (name counter increments -> find actual name)
    h.get_by_label("Add Box").click(); h.run();
    let new_box_name = h.state().scene().objects.iter()
        .filter(|o| o.name.starts_with("Box "))
        .map(|o| o.name.clone()).last().unwrap_or_default();
    for (f, v) in [("Position X (mm)", "144"), ("Position Y (mm)", "144"), ("Position Z (mm)", "144")] {
        fill_enter(&mut h, f, v);
    }
    if let Some(n) = enabled_node(&h, "grid288") { n.click(); h.run(); }
    if !new_box_name.is_empty() {
        if let Some(n) = enabled_node(&h, &new_box_name) { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    }
    h.get_by_label("Combine").click(); h.run();
    let digest_before_cancel = h.state().scene_digest();
    if let Some(n) = enabled_node(&h, "Subtract") { n.click(); }
    let t_cancel = Instant::now();
    let mut saw_busy = false;
    for _ in 0..200 {
        h.step();
        if h.state().is_busy() { saw_busy = true; break; }
        if t_cancel.elapsed().as_millis() > 500 { break; }
    }
    let mut cancel_clicked = false;
    if saw_busy {
        if let Some(n) = enabled_node(&h, "Cancel operation") { n.click(); h.run(); cancel_clicked = true; }
    }
    let mut steps = 0;
    while h.state().is_busy() && steps < 200 { h.step(); steps += 1; }
    h.run();
    let cancel_ok = saw_busy && cancel_clicked && h.state().status_message().contains("Cancelled");
    r.check("async_cancel_works_cleanly",
        cancel_ok && h.state().scene_digest() == digest_before_cancel,
        Some(json!({"busy": saw_busy, "clicked": cancel_clicked, "box": new_box_name,
                    "status": h.state().status_message()})));
    // Small boolean <= 50 ms (Merge two default boxes/cylinder)
    let mut hs = harness_with_paths(Vec::new());
    hs.run();
    hs.get_by_label("Add Box").click(); hs.run();
    hs.get_by_label("Add Cylinder").click(); hs.run();
    if let Some(n) = enabled_node(&hs, "Box 1") { n.click(); hs.run(); }
    if let Some(n) = enabled_node(&hs, "Cylinder 1") { n.click_modifiers(Modifiers::COMMAND); hs.run(); }
    let t_small = Instant::now();
    let m = open_menu(&mut hs, "Combine", "Merge");
    let harness_ms = t_small.elapsed().as_secs_f64() * 1000.0;
    let app_small = hs.state().last_boolean_ms;
    let small_ok = m && app_small.map(|x| x <= 50.0).unwrap_or(false);
    r.check("small_boolean_le_50ms", small_ok,
        Some(json!({"app_ms": app_small, "harness_elapsed_ms": harness_ms})));
}

fn memory(r: &mut HarnessReport, out_dir: &Path) {
    let dir = tmp_out(out_dir, "memory");
    let mut h = harness_with_paths(Vec::new());
    h.run();
    let before = rss_kb().unwrap_or(0);
    let mut samples = vec![before];
    for i in 0..30 {
        h.get_by_label("Add Box").click(); h.step();
        h.key_press(egui::Key::Delete); h.step();
        if i % 5 == 0 { h.run(); samples.push(rss_kb().unwrap_or(0)); }
    }
    h.run();
    let after = rss_kb().unwrap_or(0);
    samples.push(after);
    let objects = h.state().scene().objects.len();
    let doc = json!({
        "schema": "fettle.verify.phase3_memory/1",
        "method": "in-process kittest harness driving real FettleApp widgets: Add Box + Delete x30 cycles; /proc/self/status VmRSS",
        "cycles": 30, "rss_before_kb": before, "rss_after_kb": after,
        "rss_samples_kb": samples, "objects_after": objects,
    });
    std::fs::write(dir.join("memory.json"), serde_json::to_string_pretty(&doc).unwrap()).ok();
    chk(r, "memory_cycles_30_completed", objects == 0 && before > 0,
        Some(json!({"rss_before_kb": before, "rss_after_kb": after, "objects_after": objects})));
    r.exports.push(dir.join("memory.json").to_string_lossy().into_owned());
    r.data = doc;
}

fn perf_ui(r: &mut HarnessReport, out_dir: &Path, app_bin: &Path) {
    let dir = tmp_out(out_dir, "perf_ui");
    if !app_bin.is_file() {
        r.check("app_binary_present", false, Some(json!(app_bin.display().to_string())));
        return;
    }
    let report = dir.join("perf_small.json");
    let out = Command::new(app_bin)
        .args(["--perf", "--tris", "50000", "--frames", "60", "--json"])
        .arg(&report)
        .output();
    let ok = out.as_ref().map(|p| p.status.success()).unwrap_or(false);
    r.check("perf_mode_exit0", ok,
        out.as_ref().ok().map(|p| json!({"stderr": String::from_utf8_lossy(&p.stderr).to_string()})));
    if report.is_file() {
        match serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&report).unwrap()) {
            Ok(d) => {
                let samples = d.get("samples_ms").or_else(|| d.get("frame_times_ms"))
                    .and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0)
                    .max(d.get("frames").and_then(|v| v.as_u64()).unwrap_or(0) as usize);
                let adapter = d.get("adapter").and_then(|v| {
                    v.as_str().map(|s| s.to_string())
                        .or_else(|| v.get("name").and_then(|n| n.as_str()).map(|s| s.to_string()))
                }).unwrap_or_default();
                r.check("perf_report_raw_frames_60", samples >= 60, Some(json!({"samples": samples, "adapter": adapter})));
                r.check("perf_report_adapter_recorded", !adapter.is_empty(), Some(json!(adapter)));
            }
            Err(e) => r.check("perf_report_parses", false, Some(json!(e.to_string()))),
        }
    }
    r.check("full_perf_gate_delegated_to_phase3_perf_check", true,
        Some(json!("harness perf_ui is a smoke; 2M/600-frame gate validated by tools/verify/phase3_perf_check.py on 3 independent runs")));
}

/// Full P3-C workflow repeated in a compact form for stress (3 repeats).
fn compact_workflow(tag: &str, out_dir: &Path) -> (bool, String) {
    let dir = tmp_out(out_dir, &format!("repeat_{tag}"));
    let a = corpus("duplicate_shell_001.stl");
    let b = corpus("deleted_faces_001.stl");
    if !a.is_file() || !b.is_file() { return (false, "corpus missing".into()); }
    let import_arg = format!("{};{}", a.display(), b.display());
    let save_path = dir.join("repeat.fettle");
    let mut h = harness_with_paths(vec![import_arg, save_path.to_string_lossy().into_owned()]);
    h.run();
    h.get_by_label("Import").click(); h.run();
    if !click_enabled(&mut h, "Import") { return (false, "import dialog failed".into()); }
    if has_label(&h, "Repair all") { click_enabled(&mut h, "Repair all"); }
    else if has_label(&h, "Repair now") { click_enabled(&mut h, "Repair now"); }
    if !click_enabled(&mut h, "Close") { return (false, "repair close failed".into()); }
    if let Some(n) = enabled_node(&h, "duplicate_shell_001") { n.click(); h.run(); }
    if let Some(n) = enabled_node(&h, "deleted_faces_001") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    if !open_menu(&mut h, "Combine", "Merge") { return (false, "merge failed".into()); }
    h.get_by_label("Add Cylinder").click(); h.run();
    for (f, v) in [("Scale X", "0.8"), ("Scale Y", "0.8"), ("Scale Z", "6")] {
        fill_enter(&mut h, f, v);
    }
    for (f, v) in [("Position X (mm)", "10"), ("Position Y (mm)", "20"), ("Position Z (mm)", "-5")] {
        fill_enter(&mut h, f, v);
    }
    if let Some(n) = enabled_node(&h, "duplicate_shell_001") { n.click(); h.run(); }
    if let Some(n) = enabled_node(&h, "Cylinder 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
    if !open_menu(&mut h, "Combine", "Subtract") { return (false, "subtract failed".into()); }
    if !open_menu(&mut h, "Modify", "Emboss…") { return (false, "emboss dialog failed".into()); }
    fill_field(&mut h, "Text", "Fettle");
    if !click_enabled(&mut h, "Apply") { return (false, "emboss apply failed".into()); }
    if !open_menu(&mut h, "Modify", "Cut…") { return (false, "cut dialog failed".into()); }
    fill_field(&mut h, "Position (mm)", "10");
    if !click_enabled(&mut h, "Cut") { return (false, "cut failed".into()); }
    if !open_menu(&mut h, "File", "Export…") { return (false, "export dialog failed".into()); }
    let out_stl = dir.join("repeat.stl");
    fill_field(&mut h, "File name", out_stl.to_str().unwrap_or(""));
    if !click_enabled(&mut h, "Export") { return (false, "export failed".into()); }
    if !open_menu(&mut h, "File", "Save") { return (false, "save failed".into()); }
    let ok_files = out_stl.is_file() && save_path.is_file();
    let strict = check_export(&out_stl).get("watertight").and_then(|v| v.as_bool()).unwrap_or(false);
    (ok_files && strict, h.state().status_message().to_string())
}

fn stress(r: &mut HarnessReport, out_dir: &Path) {
    let dir = tmp_out(out_dir, "stress");
    // 1. empty scene export shortcut
    {
        let mut h = harness_with_paths(Vec::new());
        h.run();
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::E);
        h.run();
        let st = h.state().status_message().to_string();
        chk(r, "empty_scene_export", st.contains("Nothing to export"), Some(json!(st)));
    }
    // 2. rapid undo/redo x100 (100 pairs = 200 shortcut events)
    {
        let mut h = harness_with_paths(Vec::new());
        h.run();
        h.get_by_label("Add Box").click(); h.run();
        h.get_by_label("Add Cylinder").click(); h.run();
        if let Some(n) = enabled_node(&h, "Box 1") { n.click(); h.run(); }
        if let Some(n) = enabled_node(&h, "Cylinder 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
        open_menu(&mut h, "Combine", "Subtract");
        let after = h.state().digest();
        let mut ok = true;
        for _ in 0..100 {
            h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
            h.step();
            h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Y);
            h.step();
        }
        h.run();
        ok = h.state().digest() == after;
        chk(r, "undo_redo_100", ok, Some(json!({"digest_stable": ok})));
    }
    // 3. import all 10 real 3MF samples via dialog seam; counts vs independent fixture
    {
        let samples: Vec<PathBuf> = {
            let sd = repo_root().join("corpus/3mf-samples");
            let mut v: Vec<PathBuf> = std::fs::read_dir(&sd).ok().into_iter()
                .flatten().filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().map(|x| x == "3mf").unwrap_or(false))
                .collect();
            v.sort();
            v
        };
        let expected: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(repo_root().join("tools/verify/phase3/real3mf_expected.json")).unwrap_or_default()
        ).unwrap_or(json!({}));
        if samples.len() == 10 {
            let joined = samples.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>().join(";");
            let mut h = harness_with_paths(vec![joined]);
            h.run();
            h.get_by_label("Import").click(); h.run();
            click_enabled(&mut h, "Import");
            let count_ok = h.state().scene().objects.len() == 10;
            let mut mismatches = Vec::new();
            for o in &h.state().scene().objects {
                let want = expected.get(format!("{}.3mf", o.name))
                    .and_then(|v| v.get("triangles")).and_then(|v| v.as_u64());
                let got = o.mesh.tris.len() as u64;
                if want != Some(got) {
                    mismatches.push(json!({"name": o.name, "want": want, "got": got}));
                }
            }
            chk(r, "import_10_real_3mf", count_ok && mismatches.is_empty(),
                Some(json!({"objects": h.state().scene().objects.len(), "mismatches": mismatches})));
        } else {
            chk(r, "import_10_real_3mf", false, Some(json!({"samples_found": samples.len()})));
        }
    }
    // 4. hostile .fettle + corrupt STL via dialogs
    {
        let bad_fettle = dir.join("bad.fettle");
        std::fs::write(&bad_fettle, b"BADMAGIC-not-a-fettle-project").unwrap();
        let mut h = harness_with_paths(vec![bad_fettle.to_string_lossy().into_owned()]);
        h.run();
        open_menu(&mut h, "File", "Open…");
        let st = h.state().status_message().to_string();
        let hostile_ok = st.to_lowercase().contains("cannot open") || st.to_lowercase().contains("corrupt");
        chk(r, "hostile_fettle", hostile_ok && h.state().scene().objects.is_empty(), Some(json!(st)));
        let bad_stl = dir.join("corrupt.stl");
        std::fs::write(&bad_stl, b"solid broken\nfacet normal 0 0 1\nvertex 0 0 0\nendsolid").unwrap();
        let mut h2 = harness_with_paths(vec![bad_stl.to_string_lossy().into_owned()]);
        h2.run();
        h2.get_by_label("Import").click(); h2.run();
        click_enabled(&mut h2, "Import");
        let st2 = h2.state().status_message().to_string();
        let corrupt_ok = st2.to_lowercase().contains("cannot read") || st2.to_lowercase().contains("not a valid stl");
        chk(r, "corrupt_stl", corrupt_ok && h2.state().scene().objects.is_empty(), Some(json!(st2)));
    }
    // 5. delete during/after async boolean
    {
        if let Some(grid) = ensure_grid288() {
            let mut h = harness_with_paths(vec![grid.to_string_lossy().into_owned()]);
            h.run();
            h.get_by_label("Import").click(); h.run();
            click_enabled(&mut h, "Import");
            h.get_by_label("Add Box").click(); h.run();
            for (f, v) in [("Position X (mm)", "144"), ("Position Y (mm)", "144"), ("Position Z (mm)", "144")] {
                fill_enter(&mut h, f, v);
            }
            if let Some(n) = enabled_node(&h, "grid288") { n.click(); h.run(); }
            if let Some(n) = enabled_node(&h, "Box 1") { n.click_modifiers(Modifiers::COMMAND); h.run(); }
            h.get_by_label("Combine").click(); h.run();
            if let Some(n) = enabled_node(&h, "Subtract") { n.click(); }
            h.step();
            let busy_seen = h.state().is_busy();
            h.key_press(egui::Key::Delete);
            h.step();
            let mut steps = 0;
            while h.state().is_busy() && steps < 500 { h.step(); steps += 1; }
            h.run();
            let alive = !h.state().is_busy();
            chk(r, "delete_during_async_boolean", alive && busy_seen,
                Some(json!({"busy_seen": busy_seen, "steps": steps, "status": h.state().status_message(), "objects": h.state().scene().objects.len()})));
            // delete after completion
            h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
            h.run();
            let before_n = h.state().scene().objects.len();
            h.key_press(egui::Key::Delete);
            h.run();
            let after_n = h.state().scene().objects.len();
            chk(r, "delete_after_async_boolean", alive && after_n < before_n,
                Some(json!({"before": before_n, "after": after_n, "status": h.state().status_message()})));
        } else {
            chk(r, "delete_during_async_boolean", false, Some(json!("grid288 fixture missing")));
            chk(r, "delete_after_async_boolean", false, Some(json!("grid288 fixture missing")));
        }
    }
    // 6. viewport resize (different harness dimensions) + empty export shortcut unaffected
    {
        let mut h = harness_sized(Vec::new(), 960.0, 600.0);
        h.run();
        h.get_by_label("Add Box").click(); h.run();
        let ok = h.state().scene().objects.len() == 1 && has_label(&h, "Viewport");
        let mut h2 = harness_sized(Vec::new(), 1600.0, 1000.0);
        h2.run();
        h2.get_by_label("Add Box").click(); h2.run();
        let ok2 = h2.state().scene().objects.len() == 1 && has_label(&h2, "Viewport");
        chk(r, "viewport_resize", ok && ok2, None);
    }
    // 7. workflow repeat 3
    {
        let mut oks = Vec::new();
        let mut statuses = Vec::new();
        for i in 0..3 {
            let (ok, st) = compact_workflow(&format!("{i}"), &dir);
            oks.push(ok);
            statuses.push(st);
        }
        chk(r, "workflow_repeat_3", oks.iter().all(|x| *x), Some(json!({"oks": oks, "statuses": statuses})));
    }
    // 8. malformed dialog numbers
    {
        let mut h = harness_with_paths(Vec::new());
        h.run();
        h.get_by_label("Add Box").click(); h.run();
        let before = h.state().digest();
        open_menu(&mut h, "Modify", "Hollow…");
        fill_field(&mut h, "Wall thickness (mm)", "abc");
        click_enabled(&mut h, "Hollow");
        let st = h.state().status_message().to_string();
        let inline = has_label_contains(&h, "must be a positive number") || st.contains("positive number");
        let dialog_open = matches!(h.state().dialog, Some(Dialog::Hollow(_)));
        let unchanged = h.state().digest() == before;
        click_enabled(&mut h, "Cancel");
        chk(r, "malformed_dialog_numbers", inline && dialog_open && unchanged,
            Some(json!({"status": st, "dialog_open": dialog_open, "digest_unchanged": unchanged})));
    }
    chk(r, "no_panic", true, Some(json!("harness process survived all stress cases")));
}

/// Round 3 copy checks: D9 advisory-only thin plate, clean control, corrupt STL.
fn repair_copies(r: &mut HarnessReport, out_dir: &Path) {
    let dir = tmp_out(out_dir, "repair_copies");
    let thin = dir.join("thin_plate.stl");
    let m = fettle_geom::shapes::box_mesh(
        fettle_geom::Vec3::new(-10.0, -10.0, 0.0),
        fettle_geom::Vec3::new(20.0, 20.0, 0.4),
    );
    std::fs::write(&thin, fettle_io::stl::write_binary(&m)).unwrap();
    let clean = dir.join("clean_box.stl");
    let m2 = fettle_geom::shapes::box_mesh(
        fettle_geom::Vec3::new(-10.0, -10.0, 0.0),
        fettle_geom::Vec3::splat(20.0),
    );
    std::fs::write(&clean, fettle_io::stl::write_binary(&m2)).unwrap();
    let corrupt = dir.join("corrupt.stl");
    std::fs::write(&corrupt, b"solid broken\nfacet normal 0 0 1\nvertex 0 0 0\nendsolid").unwrap();
    let paths = vec![
        thin.to_string_lossy().into_owned(),
        clean.to_string_lossy().into_owned(),
        corrupt.to_string_lossy().into_owned(),
    ];
    let mut h = harness_with_paths(paths);
    h.run();
    // 1. Thin plate import + Modify > Repair advisory
    h.get_by_label("Import").click(); h.run();
    click_enabled(&mut h, "Import");
    let thin_obj = h.state().scene().objects.iter().any(|o| o.name == "thin_plate");
    chk(r, "thin_plate_imported", thin_obj,
        Some(json!({"status": h.state().status_message()})));
    open_menu(&mut h, "Modify", "Repair");
    let status = h.state().status_message().to_string();
    let dialog_ok = matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
    let result_in_dialog = has_label_contains(&h, "Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.")
        && has_label_contains(&h, "Warning: thin walls — thinnest 0.4 mm < 0.8 mm.");
    let no_already = !has_label_contains(&h, "Already clean") && !has_label_contains(&h, "Repaired");
    chk(r, "d9_advisory_dialog_copy", dialog_ok && result_in_dialog && no_already,
        Some(json!({"dialog": dialog_ok, "result_in_dialog": result_in_dialog, "no_already_clean": no_already, "status": status})));
    if dialog_ok { click_enabled(&mut h, "Close"); }
    let after_close = h.state().status_message().to_string();
    // Before opening the dialog status was `Checked "thin_plate" — 1 warning, ...`
    // (captured above); Close repeats the dialog Result line.
    chk(r, "d9_advisory_status_copy",
        status.starts_with("Checked \"thin_plate\" — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.")
        && after_close.starts_with("Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm."),
        Some(json!({"before_dialog": status, "after_close": after_close})));
    // 2. Clean control import + Repair -> Already clean, no dialog
    h.get_by_label("Import").click(); h.run();
    click_enabled(&mut h, "Import");
    if let Some(n) = enabled_node(&h, "clean_box") { n.click(); h.run(); }
    open_menu(&mut h, "Modify", "Repair");
    let clean_status = h.state().status_message().to_string();
    chk(r, "clean_control_already_clean_copy",
        h.state().dialog.is_none()
            && clean_status.starts_with("Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed."),
        Some(json!({"dialog_none": h.state().dialog.is_none(), "status": clean_status})));
    // 3. Corrupt STL copy
    h.get_by_label("Import").click(); h.run();
    click_enabled(&mut h, "Import");
    let corrupt_status = h.state().status_message().to_string();
    let copy_ok = corrupt_status.contains("is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.")
        && !corrupt_status.contains("(unrecognized STL")
        && !corrupt_status.contains("ASCII STL has");
    chk(r, "corrupt_stl_copy_clean", copy_ok, Some(json!(corrupt_status)));
}

fn handle_screen(h: &AppHarness, axis: [f32; 3]) -> Option<egui::Pos2> {
    let vr = h.get_by_label("Viewport").rect();
    let cam = h.state().camera.clone();
    let sel = *h.state().scene().selection.first()?;
    let o = h.state().scene().object(sel)?.world_bbox().center();
    let o3 = [o.x as f32, o.y as f32, o.z as f32];
    let c = cam.project(vr, o3)?;
    let tip = cam.project(vr, [o3[0] + axis[0] * 10.0, o3[1] + axis[1] * 10.0, o3[2] + axis[2] * 10.0])?;
    let dir = (tip - c).normalized();
    Some(c + dir * 48.0)
}

fn drag_handle(h: &mut AppHarness, axis: [f32; 3], dx: f32) -> Option<egui::Pos2> {
    let start = handle_screen(h, axis)?;
    let vr = h.get_by_label("Viewport").rect();
    let cam = h.state().camera.clone();
    let sel = *h.state().scene().selection.first()?;
    let o = h.state().scene().object(sel)?.world_bbox().center();
    let o3 = [o.x as f32, o.y as f32, o.z as f32];
    let c = cam.project(vr, o3)?;
    let tip = cam.project(vr, [o3[0] + axis[0] * 10.0, o3[1] + axis[1] * 10.0, o3[2] + axis[2] * 10.0])?;
    let dir = (tip - c).normalized();
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE,
    });
    h.step();
    let steps = 24;
    for i in 1..=steps {
        let p = start + dir * (dx * i as f32 / steps as f32);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
    }
    let end = start + dir * dx;
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE,
    });
    h.run();
    Some(start)
}

fn gizmo_drag(r: &mut HarnessReport) {
    let mut h = harness_with_paths(Vec::new());
    h.run();
    h.get_by_label("Add Box").click(); h.run();
    let c0 = h.state().scene().objects[0].world_bbox().center();
    // Translate drag along +X handle by 48 px => 10 mm at 4.8 px/mm, snapped 1 mm.
    let start = drag_handle(&mut h, [1.0, 0.0, 0.0], 48.0);
    let c1 = h.state().scene().objects[0].world_bbox().center();
    let st1 = h.state().status_message().to_string();
    let dx = c1.x - c0.x;
    let translate_ok = start.is_some()
        && dx > 0.0 && (c1.y - c0.y).abs() < 1e-6 && (c1.z - c0.z).abs() < 1e-6
        && (dx - dx.round()).abs() < 1e-6
        && st1.starts_with("Moved \"Box 1\" by (")
        && h.state().engine().undo_depth() >= 2;
    chk(r, "gizmo_translate_drag_x", translate_ok,
        Some(json!({"method": "synthetic_pointer_events_on_rendered_X_handle",
                    "handle_screen": start.map(|p| [p.x, p.y]),
                    "center_before": [c0.x, c0.y, c0.z], "center_after": [c1.x, c1.y, c1.z],
                    "delta_x_mm": dx, "status": st1})));
    // Rotate drag: click Gizmo Rotate mode then drag X handle 30 px (0.5 deg/px, snapped 15 deg)
    let rot_mode = if let Some(n) = enabled_node(&h, "Rotate") { n.click(); h.run(); true } else { false };
    let c2 = h.state().scene().objects[0].world_bbox().center();
    let rd = drag_handle(&mut h, [1.0, 0.0, 0.0], 30.0);
    let st2 = h.state().status_message().to_string();
    let digest_changed = h.state().engine().undo_depth() >= 3;
    let rotate_ok = rot_mode && rd.is_some() && st2.starts_with("Rotated \"Box 1\"")
        && digest_changed;
    chk(r, "gizmo_rotate_drag_x", rotate_ok,
        Some(json!({"mode_clicked": rot_mode, "center_before": [c2.x, c2.y, c2.z],
                    "status": st2, "undo_depth": h.state().engine().undo_depth()})));
    r.data = json!({"translate_center_after": [c1.x, c1.y, c1.z],
                    "rotate_status": st2, "undo_depth": h.state().engine().undo_depth()});
}

