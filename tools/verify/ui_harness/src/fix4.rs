//! Phase 3.4 independent harness scenarios — drag-and-drop import (D1–D5).
//! Owned by @application-tester. Uses the real eframe `show()` path via
//! `Harness::build_eframe`, injecting `RawInput.dropped_files` /
//! `hovered_files` through `Harness::input_mut()` (egui 0.37).
//! Cases compile against baseline a852239 and fail loudly until engineer lands.

use crate::adapter::*;
use crate::HarnessReport;
use egui::epaint::Shape;
use egui_kittest::Harness as KHarness;
use fettle_app::{AppOptions, FettleApp};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

type AppHarness = KHarness<'static, FettleApp>;

fn chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f4_abs(out_dir: &Path, sub: &str) -> PathBuf {
    let base = if out_dir.is_absolute() {
        out_dir.to_path_buf()
    } else {
        std::env::current_dir().unwrap().join(out_dir)
    };
    let d = base.join(sub);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn f4_harness(open: Option<PathBuf>, settings: Option<PathBuf>) -> AppHarness {
    KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                open_path: open.clone(),
                settings_path: settings.clone(),
                ..Default::default()
            })
        })
}

/// Context-entry harness: calls `FettleApp::ui(ctx)` (the old smoke/kittest entry)
/// instead of eframe's `App::ui -> FettleApp::show()` path.
fn f4_ctx_harness(settings: Option<PathBuf>) -> AppHarness {
    let app = FettleApp::with_options(AppOptions {
        settings_path: settings,
        ..Default::default()
    });
    KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_ui_state(
            |ui, app: &mut FettleApp| {
                app.ui(ui.ctx());
            },
            app,
        )
}

// ---------------------------------------------------------------------------
// Drop injection for egui 0.37 (RawInput.dropped_files is Vec<Arc<dyn DroppedFile>>)
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct F4Drop(PathBuf);

impl egui::DroppedFile for F4Drop {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

fn f4_inject_drop(h: &mut AppHarness, paths: &[PathBuf]) {
    let handles: Vec<Arc<dyn egui::DroppedFile + Send + Sync>> = paths
        .iter()
        .map(|p| Arc::new(F4Drop(p.clone())) as Arc<dyn egui::DroppedFile + Send + Sync>)
        .collect();
    h.input_mut().dropped_files = handles;
    h.step();
    h.run();
}

fn f4_inject_hover(h: &mut AppHarness, paths: &[PathBuf]) {
    h.input_mut().hovered_files = paths
        .iter()
        .map(|p| egui::HoveredFile {
            path: Some(p.clone()),
            mime: String::new(),
        })
        .collect();
}

fn f4_wait_import(h: &mut AppHarness, want_objects: usize, secs: f64) {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        h.step();
        if has_label_contains(h, "Import STL — units") {
            break;
        }
        if h.state().scene().objects.len() >= want_objects
            && !h.state().is_busy()
            && !has_label_contains(h, "Importing…")
        {
            break;
        }
    }
    h.step();
}

// ---------------------------------------------------------------------------
// Runtime fixtures (small, generated in scratch — never committed)
// ---------------------------------------------------------------------------

fn f4_stl(path: &Path, size: f64) {
    let mesh = grid_cube_mesh(1, size);
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).unwrap();
}

fn f4_obj(path: &Path, size: f64) {
    let mesh = grid_cube_mesh(1, size);
    let mut s = String::new();
    for p in &mesh.positions {
        s.push_str(&format!("v {} {} {}\n", p.x, p.y, p.z));
    }
    for t in &mesh.tris {
        s.push_str(&format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
    }
    std::fs::write(path, s).unwrap();
}

fn f4_project_copy(dst: &Path) -> bool {
    let src = repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle");
    if src.is_file() {
        std::fs::copy(&src, dst).map(|_| true).unwrap_or(false)
    } else {
        false
    }
}

fn f4_add_box(h: &mut AppHarness) {
    if let Some(nd) = enabled_node(h, "Add Box") {
        nd.click();
        h.run();
    }
}

fn f4_painted_contains(shapes: &[egui::epaint::ClippedShape], needle: &str) -> bool {
    shapes.iter().any(|cs| f4_shape_contains(&cs.shape, needle))
}

fn f4_shape_contains(shape: &Shape, needle: &str) -> bool {
    match shape {
        Shape::Text(t) => t.galley.text().contains(needle),
        Shape::Vec(v) => v.iter().any(|s| f4_shape_contains(s, needle)),
        _ => false,
    }
}

fn f4_painted_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(s: &Shape, out: &mut Vec<String>) {
        match s {
            Shape::Text(t) => out.push(t.galley.text().to_string()),
            Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    for cs in shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn f4_has_dialog(h: &AppHarness, title_needle: &str) -> bool {
    has_label_contains(h, title_needle)
}

fn f4_objects_names(h: &AppHarness) -> Vec<String> {
    h.state().scene().objects.iter().map(|o| o.name.clone()).collect()
}

// ---------------------------------------------------------------------------
// Case: baseline repro — show() path vs context-entry path on baseline build.
// ---------------------------------------------------------------------------

pub fn drop_repro_baseline(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drop_repro");
    let stl = dir.join("repro_drop.stl");
    let obj = dir.join("repro_drop.obj");
    f4_stl(&stl, 10.0);
    f4_obj(&obj, 12.0);

    // (A) Real show() path (build_eframe -> eframe::App::ui -> FettleApp::show).
    let mut hs = f4_harness(None, Some(dir.join("show_settings.json")));
    hs.run();
    f4_add_box(&mut hs);
    let o0 = hs.state().scene().objects.len();
    let d0 = hs.state().scene_digest();
    f4_inject_drop(&mut hs, &[stl.clone()]);
    let show_stl_objects = hs.state().scene().objects.len();
    let show_stl_digest = hs.state().scene_digest();
    let show_stl_units_dialog = f4_has_dialog(&hs, "Import STL — units");
    let show_stl_status = hs.state().status_message().to_string();
    // dismiss a units dialog if baseline opened one, then test OBJ drop
    if show_stl_units_dialog {
        hs.key_press(egui::Key::Escape);
        hs.run();
    }
    let mut ho = f4_harness(None, Some(dir.join("show_obj_settings.json")));
    ho.run();
    f4_add_box(&mut ho);
    let oo0 = ho.state().scene().objects.len();
    let do0 = ho.state().scene_digest();
    f4_inject_drop(&mut ho, &[obj.clone()]);
    f4_wait_import(&mut ho, oo0 + 1, 8.0);
    let show_obj_objects = ho.state().scene().objects.len();
    let show_obj_digest = ho.state().scene_digest();
    let show_obj_status = ho.state().status_message().to_string();

    // (B) Context-entry path (build_ui_state closure calling FettleApp::ui(ctx)).
    let mut hc = f4_ctx_harness(Some(dir.join("ctx_settings.json")));
    hc.run();
    f4_add_box(&mut hc);
    let c0 = hc.state().scene().objects.len();
    let dc0 = hc.state().scene_digest();
    f4_inject_drop(&mut hc, &[stl.clone()]);
    let ctx_stl_objects = hc.state().scene().objects.len();
    let ctx_stl_digest = hc.state().scene_digest();
    let ctx_stl_units_dialog = f4_has_dialog(&hc, "Import STL — units");
    let ctx_stl_status = hc.state().status_message().to_string();

    let show_stl_handled = show_stl_objects != o0 || show_stl_digest != d0 || show_stl_units_dialog;
    let show_obj_handled = show_obj_objects != oo0 || show_obj_digest != do0;
    let ctx_stl_handled = ctx_stl_objects != c0 || ctx_stl_digest != dc0 || ctx_stl_units_dialog;
    chk(
        r,
        "f4_repro_show_path_dropped_stl_reaches_handler",
        show_stl_handled,
        Some(json!({
            "route": "build_eframe -> eframe::App::ui -> FettleApp::show (real path)",
            "objects_before": o0, "objects_after": show_stl_objects,
            "digest_before": d0, "digest_after": show_stl_digest,
            "units_dialog_open": show_stl_units_dialog, "status": show_stl_status,
            "note": "baseline show() calls smoke_step (lib.rs:2612); see repro log for whether drops reach it"
        })),
    );
    chk(
        r,
        "f4_repro_show_path_dropped_obj_reaches_handler",
        show_obj_handled,
        Some(json!({
            "objects_before": oo0, "objects_after": show_obj_objects,
            "digest_before": do0, "digest_after": show_obj_digest,
            "status": show_obj_status
        })),
    );
    chk(
        r,
        "f4_repro_ctx_entry_dropped_stl_handled",
        ctx_stl_handled,
        Some(json!({
            "route": "build_ui_state -> FettleApp::ui(ctx) context entry",
            "objects_before": c0, "objects_after": ctx_stl_objects,
            "digest_before": dc0, "digest_after": ctx_stl_digest,
            "units_dialog_open": ctx_stl_units_dialog, "status": ctx_stl_status
        })),
    );
    chk(
        r,
        "f4_repro_paths_equivalent",
        show_stl_handled == ctx_stl_handled
            && show_stl_objects == ctx_stl_objects
            && show_stl_units_dialog == ctx_stl_units_dialog,
        Some(json!({
            "show_path": {"objects": show_stl_objects, "units_dialog": show_stl_units_dialog, "status": show_stl_status},
            "ctx_path": {"objects": ctx_stl_objects, "units_dialog": ctx_stl_units_dialog, "status": ctx_stl_status},
            "note": "Expected PASS when the shared handler is invoked from both entries with identical semantics"
        })),
    );
    r.data = json!({
        "show_stl": {"objects_before": o0, "objects_after": show_stl_objects, "digest_changed": show_stl_digest != d0,
                      "units_dialog": show_stl_units_dialog, "status": show_stl_status},
        "show_obj": {"objects_before": oo0, "objects_after": show_obj_objects, "digest_changed": show_obj_digest != do0,
                      "status": show_obj_status},
        "ctx_stl": {"objects_before": c0, "objects_after": ctx_stl_objects, "digest_changed": ctx_stl_digest != dc0,
                     "units_dialog": ctx_stl_units_dialog, "status": ctx_stl_status},
        "injection": "Harness::input_mut().dropped_files = Vec<Arc<dyn egui::DroppedFile + Send + Sync>>; h.step(); h.run()"
    });
}

// ---------------------------------------------------------------------------
// Case: drag_drop_import — G1/G3 model drop adds to existing scene, direct mm.
// ---------------------------------------------------------------------------

pub fn drag_drop_import(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drag_drop_import");
    let stl = dir.join("drop_a.stl");
    let obj = dir.join("drop_b.obj");
    f4_stl(&stl, 10.0);
    f4_obj(&obj, 15.0);
    let mut h = f4_harness(None, Some(dir.join("settings.json")));
    h.run();
    f4_add_box(&mut h);
    let o0 = h.state().scene().objects.len();
    let d0 = h.state().scene_digest();
    let tris_box = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    f4_inject_drop(&mut h, &[stl.clone(), obj.clone()]);
    f4_wait_import(&mut h, o0 + 2, 10.0);
    let names = f4_objects_names(&h);
    let o1 = names.len();
    let d1 = h.state().scene_digest();
    let status = h.state().status_message().to_string();
    let units_dialog = f4_has_dialog(&h, "Import STL — units");
    let first_is_box = names.first().map(|n| n == "Box 1").unwrap_or(false)
        && h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0) == tris_box;
    let stl_ok = names.iter().any(|n| n == "drop_a");
    let obj_ok = names.iter().any(|n| n == "drop_b");
    let stl_extents = h
        .state()
        .scene()
        .objects
        .iter()
        .find(|o| o.name == "drop_a")
        .map(|o| {
            let e = o.world_bbox().extents();
            [e.x, e.y, e.z]
        });
    let mm_ok = stl_extents.map(|e| (e[0] - 10.0).abs() < 0.01 && (e[1] - 10.0).abs() < 0.01 && (e[2] - 10.0).abs() < 0.01).unwrap_or(false);
    let status_ok = status.starts_with("Imported \"") && !status.is_empty()
        && (status.contains("drop_a") || status.contains("drop_b"));
    chk(
        r,
        "f4_drop_import_adds_to_existing_scene",
        o0 == 1 && first_is_box && o1 == 3 && stl_ok && obj_ok && d1 != d0 && status_ok,
        Some(json!({
            "objects_before": o0, "objects_after": o1, "names": names,
            "digest_before": d0, "digest_after": d1, "existing_box_untouched": first_is_box,
            "status": status, "units_dialog_shown": units_dialog
        })),
    );
    chk(
        r,
        "f4_drop_import_no_units_dialog_direct_mm",
        !units_dialog && mm_ok,
        Some(json!({"units_dialog": units_dialog, "stl_extents_mm": stl_extents, "expected": [10.0, 10.0, 10.0]})),
    );
    chk(
        r,
        "f4_drop_import_status_never_cleared",
        !status.is_empty() && status != "Ready." && !status.starts_with("Selection cleared"),
        Some(json!({"status": status})),
    );
    r.data = json!({"objects": names, "status": status, "stl_extents": stl_extents});
}

// ---------------------------------------------------------------------------
// Case: drag_drop_overlay — G2 hover overlay copy + suppression.
// ---------------------------------------------------------------------------

pub fn drag_drop_overlay(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drag_drop_overlay");
    let stl = dir.join("overlay.stl");
    f4_stl(&stl, 10.0);
    let mut h = f4_harness(None, Some(dir.join("settings.json")));
    h.run();
    f4_add_box(&mut h);

    // 1 hovered file -> "Drop to import"
    f4_inject_hover(&mut h, &[stl.clone()]);
    h.step();
    let painted_1: Vec<String> = f4_painted_texts(&h.output().shapes);
    let one_ok = painted_1.iter().any(|s| s.contains("Drop to import"));
    // egui requests repaint while hovered; clear explicitly before settling.
    h.input_mut().hovered_files.clear();
    h.step();

    // 3 hovered files -> "Drop 3 files to import" (plural + count)
    f4_inject_hover(&mut h, &[stl.clone(), stl.clone(), stl.clone()]);
    h.step();
    let painted_3: Vec<String> = f4_painted_texts(&h.output().shapes);
    let three_ok = painted_3.iter().any(|s| s.contains("Drop 3 files to import"));
    h.input_mut().hovered_files.clear();
    h.step();

    // Post-drop flash must be gone: drop 1 STL, after import completes no overlay text painted.
    let mut hd = f4_harness(None, Some(dir.join("settings_drop.json")));
    hd.run();
    f4_add_box(&mut hd);
    let o0 = hd.state().scene().objects.len();
    f4_inject_drop(&mut hd, &[stl.clone()]);
    f4_wait_import(&mut hd, o0 + 1, 8.0);
    let post_drop_painted: Vec<String> = f4_painted_texts(&hd.output().shapes);
    let no_post_flash = !post_drop_painted.iter().any(|s| s.contains("Drop to import") || s.contains("files to import"));

    // Dialog open -> overlay suppressed (hover injected while Preferences dialog open).
    let mut hm = f4_harness(None, Some(dir.join("settings_modal.json")));
    hm.run();
    f4_add_box(&mut hm);
    let menu_ok = open_menu(&mut hm, "Edit", "Preferences…");
    let prefs_open = menu_ok && f4_has_dialog(&hm, "Preferences");
    f4_inject_hover(&mut hm, &[stl.clone()]);
    hm.step();
    let modal_painted: Vec<String> = f4_painted_texts(&hm.output().shapes);
    let suppressed = !modal_painted.iter().any(|s| s.contains("Drop to import") || s.contains("files to import"));
    hm.input_mut().hovered_files.clear();
    hm.step();
    chk(
        r,
        "f4_overlay_single_hover_copy",
        one_ok,
        Some(json!({"expected": "Drop to import", "painted_texts": painted_1})),
    );
    chk(
        r,
        "f4_overlay_multi_hover_copy",
        three_ok,
        Some(json!({"expected": "Drop 3 files to import", "painted_texts": painted_3})),
    );
    chk(
        r,
        "f4_overlay_no_post_drop_flash",
        no_post_flash,
        Some(json!({"painted_after_drop": post_drop_painted})),
    );
    chk(
        r,
        "f4_overlay_suppressed_with_dialog_open",
        prefs_open && suppressed,
        Some(json!({"preferences_open": prefs_open, "painted_while_dialog_open": modal_painted})),
    );
    // Drops while modal open are ignored silently.
    let md0 = hm.state().scene_digest();
    let mo0 = hm.state().scene().objects.len();
    let mstatus0 = hm.state().status_message().to_string();
    // (dialog still open: inject drop single-frame; inspect immediately, no h.run settle)
    hm.input_mut().dropped_files = vec![Arc::new(F4Drop(stl.clone())) as Arc<dyn egui::DroppedFile + Send + Sync>];
    hm.step();
    let mo1 = hm.state().scene().objects.len();
    let md1 = hm.state().scene_digest();
    let mstatus1 = hm.state().status_message().to_string();
    chk(
        r,
        "f4_drop_ignored_while_dialog_open",
        mo1 == mo0 && md1 == md0 && mstatus1 == mstatus0,
        Some(json!({"objects_before": mo0, "objects_after": mo1, "digest_before": md0, "digest_after": md1,
                    "status_before": mstatus0, "status_after": mstatus1})),
    );
    r.data = json!({"painted_1": painted_1, "painted_3": painted_3, "post_drop": post_drop_painted,
                    "modal": modal_painted, "prefs_open": prefs_open});
}

// ---------------------------------------------------------------------------
// Case: drag_drop_project_open — G3 .fettle open, dirty guard, mixed note.
// ---------------------------------------------------------------------------

pub fn drag_drop_project_open(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drag_drop_project");
    let proj = dir.join("drop_project.fettle");
    let proj2 = dir.join("drop_project2.fettle");
    let stl = dir.join("mixed_a.stl");
    let obj = dir.join("mixed_b.obj");
    let have_proj = f4_project_copy(&proj);
    let _ = f4_project_copy(&proj2);
    f4_stl(&stl, 10.0);
    f4_obj(&obj, 12.0);
    if !have_proj {
        chk(r, "f4_fixture_project_present", false, Some(json!({"path": proj})));
        return;
    }

    // (A) Clean scene: drop project -> opens (scene replaced by box+cylinder from boxcyl.fettle).
    let mut h = f4_harness(None, Some(dir.join("settings_clean.json")));
    h.run();
    let d_before = h.state().scene_digest();
    f4_inject_drop(&mut h, &[proj.clone()]);
    let names = f4_objects_names(&h);
    let status = h.state().status_message().to_string();
    chk(
        r,
        "f4_project_drop_opens_clean_scene",
        names.len() == 2 && names.iter().any(|n| n == "box") && names.iter().any(|n| n == "cylinder")
            && h.state().scene_digest() != d_before && status.starts_with("Opened "),
        Some(json!({"objects": names, "status": status, "digest_changed": h.state().scene_digest() != d_before})),
    );

    // (B) Dirty scene: add Box 1 (dirty), drop project -> Save changes? dialog; Cancel keeps scene; Discard opens.
    let mut hd = f4_harness(None, Some(dir.join("settings_dirty.json")));
    hd.run();
    f4_add_box(&mut hd);
    let obj0 = hd.state().scene().objects.len();
    let dig0 = hd.state().scene_digest();
    f4_inject_drop(&mut hd, &[proj.clone()]);
    let dialog_shown = f4_has_dialog(&hd, "Save changes?")
        && has_label(&hd, "Save") && has_label(&hd, "Discard") && has_label(&hd, "Cancel");
    let unchanged_while_dialog = hd.state().scene().objects.len() == obj0 && hd.state().scene_digest() == dig0;
    let cancel_ok = click_enabled(&mut hd, "Cancel");
    hd.run();
    let after_cancel_same = hd.state().scene().objects.len() == obj0 && hd.state().scene_digest() == dig0;
    // drop again, this time Discard
    f4_inject_drop(&mut hd, &[proj.clone()]);
    let disc_ok = click_enabled(&mut hd, "Discard");
    hd.run();
    let names_after_discard = f4_objects_names(&hd);
    chk(
        r,
        "f4_project_drop_dirty_guard_cancel",
        dialog_shown && unchanged_while_dialog && cancel_ok && after_cancel_same,
        Some(json!({"save_changes_dialog": dialog_shown, "objects_before": obj0,
                    "objects_after_cancel": hd.state().scene().objects.len(),
                    "same_after_cancel": after_cancel_same, "cancel_clicked": cancel_ok})),
    );
    chk(
        r,
        "f4_project_drop_dirty_guard_discard_opens",
        disc_ok && names_after_discard.len() == 2 && names_after_discard.iter().any(|n| n == "box")
            && names_after_discard.iter().any(|n| n == "cylinder"),
        Some(json!({"discard_clicked": disc_ok, "objects": names_after_discard,
                    "status": hd.state().status_message()})),
    );

    // (C) Mixed drop: project + 2 models -> project opens, models skipped with exact note.
    let mut hm = f4_harness(None, Some(dir.join("settings_mixed.json")));
    hm.run();
    f4_inject_drop(&mut hm, &[proj.clone(), stl.clone(), obj.clone()]);
    let mixed_names = f4_objects_names(&hm);
    let mixed_status = hm.state().status_message().to_string();
    chk(
        r,
        "f4_project_drop_mixed_project_opens_models_skipped_note",
        mixed_names.len() == 2 && !mixed_names.iter().any(|n| n.starts_with("mixed_"))
            && mixed_status == "Project opened — 2 dropped model files skipped.",
        Some(json!({"objects": mixed_names, "status": mixed_status,
                    "expected_status": "Project opened — 2 dropped model files skipped."})),
    );

    // (C2) Mixed drop from a dirty scene: dirty guard Cancel keeps scene; Discard opens project
    // and the mixed note survives the dirty-guard flow.
    let mut hmd = f4_harness(None, Some(dir.join("settings_mixed_dirty.json")));
    hmd.run();
    f4_add_box(&mut hmd);
    let md_obj0 = hmd.state().scene().objects.len();
    let md_dig0 = hmd.state().scene_digest();
    f4_inject_drop(&mut hmd, &[proj.clone(), stl.clone(), obj.clone()]);
    let md_dialog = f4_has_dialog(&hmd, "Save changes?");
    let md_cancel = click_enabled(&mut hmd, "Cancel");
    hmd.run();
    let md_after_cancel_ok = hmd.state().scene().objects.len() == md_obj0
        && hmd.state().scene_digest() == md_dig0;
    f4_inject_drop(&mut hmd, &[proj.clone(), stl.clone(), obj.clone()]);
    let md_dialog2 = f4_has_dialog(&hmd, "Save changes?");
    let md_discard = click_enabled(&mut hmd, "Discard");
    hmd.run();
    let md_names = f4_objects_names(&hmd);
    let md_status = hmd.state().status_message().to_string();
    chk(
        r,
        "f4_project_drop_mixed_dirty_guard_cancel_discard_note",
        md_dialog && md_cancel && md_after_cancel_ok && md_dialog2 && md_discard
            && md_names.len() == 2
            && md_names.iter().any(|n| n == "box")
            && md_names.iter().any(|n| n == "cylinder")
            && md_status == "Project opened — 2 dropped model files skipped.",
        Some(json!({"dialog_shown": md_dialog, "cancel_clicked": md_cancel,
                    "unchanged_after_cancel": md_after_cancel_ok, "dialog_shown_2": md_dialog2,
                    "discard_clicked": md_discard, "objects": md_names,
                    "status": md_status,
                    "expected_status": "Project opened — 2 dropped model files skipped."})),
    );

    // (D) Two projects in one drop -> first opens, second ignored.
    let mut h2 = f4_harness(None, Some(dir.join("settings_two.json")));
    h2.run();
    f4_inject_drop(&mut h2, &[proj.clone(), proj2.clone()]);
    let two_names = f4_objects_names(&h2);
    chk(
        r,
        "f4_project_drop_multiple_opens_first_only",
        two_names.len() == 2 && two_names.iter().any(|n| n == "box") && two_names.iter().any(|n| n == "cylinder")
            && !h2.state().status_message().contains("2 dropped model files skipped"),
        Some(json!({"objects": two_names, "status": h2.state().status_message()})),
    );
    r.data = json!({"clean_status": status, "mixed_status": mixed_status, "mixed_objects": mixed_names});
}

// ---------------------------------------------------------------------------
// Case: drag_drop_unsupported — G3 unsupported copy + 32-file cap.
// ---------------------------------------------------------------------------

pub fn drag_drop_unsupported(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drag_drop_unsupported");
    let xyz = dir.join("foo.xyz");
    let noext = dir.join("noextension");
    let txt = dir.join("bar.txt");
    std::fs::write(&xyz, "xyz data").unwrap();
    std::fs::write(&noext, "no ext data").unwrap();
    std::fs::write(&txt, "text").unwrap();
    let mut h = f4_harness(None, Some(dir.join("settings.json")));
    h.run();
    f4_add_box(&mut h);
    let o0 = h.state().scene().objects.len();
    let d0 = h.state().scene_digest();
    f4_inject_drop(&mut h, &[xyz.clone()]);
    let status = h.state().status_message().to_string();
    let expected = "Unsupported file: foo.xyz (supported: .stl, .obj, .ply, .3mf, .fettle).";
    chk(
        r,
        "f4_unsupported_exact_error_scene_unchanged",
        status == expected && h.state().scene().objects.len() == o0 && h.state().scene_digest() == d0,
        Some(json!({"status": status, "expected": expected,
                    "objects_before": o0, "objects_after": h.state().scene().objects.len(),
                    "digest_same": h.state().scene_digest() == d0})),
    );
    // Several unsupported: names first skipped file, skips rest, scene unchanged.
    let mut hm = f4_harness(None, Some(dir.join("settings_multi.json")));
    hm.run();
    f4_add_box(&mut hm);
    let dm0 = hm.state().scene_digest();
    f4_inject_drop(&mut hm, &[noext.clone(), xyz.clone(), txt.clone()]);
    let mstatus = hm.state().status_message().to_string();
    let expected_first = "Unsupported file: noextension (supported: .stl, .obj, .ply, .3mf, .fettle).";
    chk(
        r,
        "f4_unsupported_multiple_names_first_skips_rest",
        mstatus == expected_first && hm.state().scene().objects.len() == 1 && hm.state().scene_digest() == dm0,
        Some(json!({"status": mstatus, "expected": expected_first, "objects": hm.state().scene().objects.len()})),
    );

    // 40 valid model files -> 32 imported, 8 ignored with exact cap note.
    let capdir = dir.join("cap");
    let _ = std::fs::create_dir_all(&capdir);
    let mut caps = Vec::new();
    for i in 0..40 {
        let p = capdir.join(format!("cap_{i:02}.stl"));
        f4_stl(&p, 5.0 + i as f64 * 0.1);
        caps.push(p);
    }
    let mut hc = f4_harness(None, Some(dir.join("settings_cap.json")));
    hc.run();
    f4_inject_drop(&mut hc, &caps);
    f4_wait_import(&mut hc, 32, 20.0);
    let cap_objs = hc.state().scene().objects.len();
    let cap_status = hc.state().status_message().to_string();
    let cap_note = "8 more files ignored (32-file drop limit).";
    chk(
        r,
        "f4_cap_40_files_32_handled_8_ignored_note",
        cap_objs == 32 && cap_status.contains(cap_note),
        Some(json!({"objects": cap_objs, "expected_objects": 32, "status": cap_status, "expected_note": cap_note})),
    );
    // Exactly 32 files -> no cap note.
    let mut h32 = f4_harness(None, Some(dir.join("settings_cap32.json")));
    h32.run();
    f4_inject_drop(&mut h32, &caps[0..32]);
    f4_wait_import(&mut h32, 32, 20.0);
    let objs32 = h32.state().scene().objects.len();
    let status32 = h32.state().status_message().to_string();
    chk(
        r,
        "f4_cap_32_files_no_cap_note",
        objs32 == 32 && !status32.contains("32-file drop limit"),
        Some(json!({"objects": objs32, "status": status32})),
    );
    r.data = json!({"unsupported_status": status, "multi_status": mstatus, "cap_status": cap_status,
                    "cap_objects": cap_objs, "objs32": objs32, "status32": status32});
}

// ---------------------------------------------------------------------------
// Case: independent probes — uppercase extensions, public handle, empty path.
// ---------------------------------------------------------------------------

pub fn drag_drop_probes(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f4_abs(out_dir, "drag_drop_probes");
    let upper_proj = dir.join("UPPER.FETTLE");
    let upper_stl = dir.join("UPPER.STL");
    let have_proj = f4_project_copy(&upper_proj);
    f4_stl(&upper_stl, 12.0);

    // Uppercase .FETTLE opens project; injection via public fettle_app::dropped_file_handle.
    let mut hu = f4_harness(None, Some(dir.join("settings_upper_proj.json")));
    hu.run();
    if have_proj {
        hu.input_mut().dropped_files = vec![fettle_app::dropped_file_handle(upper_proj.clone())];
        hu.step();
        hu.input_mut().hovered_files.clear();
        hu.run();
    }
    let upper_names = f4_objects_names(&hu);
    let upper_status = hu.state().status_message().to_string();
    chk(
        r,
        "f4_probe_uppercase_fettle_opens_project",
        have_proj && upper_names.len() == 2
            && upper_names.iter().any(|n| n == "box")
            && upper_names.iter().any(|n| n == "cylinder")
            && upper_status.starts_with("Opened "),
        Some(json!({"objects": upper_names, "status": upper_status,
                    "handle": "fettle_app::dropped_file_handle(PathBuf)"})),
    );

    // Uppercase .STL adds directly at mm (no units dialog).
    let mut hs = f4_harness(None, Some(dir.join("settings_upper_stl.json")));
    hs.run();
    f4_add_box(&mut hs);
    hs.input_mut().dropped_files = vec![fettle_app::dropped_file_handle(upper_stl.clone())];
    hs.step();
    hs.run();
    f4_wait_import(&mut hs, 2, 8.0);
    let stl_names = f4_objects_names(&hs);
    let stl_status = hs.state().status_message().to_string();
    let stl_units = f4_has_dialog(&hs, "Import STL — units");
    chk(
        r,
        "f4_probe_uppercase_stl_direct_mm_import",
        stl_names.len() == 2 && stl_names.iter().any(|n| n == "UPPER")
            && !stl_units && stl_status.starts_with("Imported \"UPPER\""),
        Some(json!({"objects": stl_names, "status": stl_status, "units_dialog": stl_units})),
    );

    // Empty path payload (egui 0.37 DroppedFile::path() is &Path; empty path = no real path):
    // ignored silently, no panic, scene/digest/status unchanged.
    let mut he = f4_harness(None, Some(dir.join("settings_empty.json")));
    he.run();
    f4_add_box(&mut he);
    let e0 = he.state().scene().objects.len();
    let ed0 = he.state().scene_digest();
    let es0 = he.state().status_message().to_string();
    he.input_mut().dropped_files = vec![Arc::new(F4Drop(PathBuf::new())) as Arc<dyn egui::DroppedFile + Send + Sync>];
    he.step();
    he.run();
    chk(
        r,
        "f4_probe_empty_path_payload_ignored_no_panic",
        he.state().scene().objects.len() == e0
            && he.state().scene_digest() == ed0
            && he.state().status_message() == es0,
        Some(json!({"objects_before": e0, "objects_after": he.state().scene().objects.len(),
                    "digest_before": ed0, "digest_after": he.state().scene_digest(),
                    "status_before": es0, "status_after": he.state().status_message()})),
    );
    r.data = json!({"upper_project": upper_names, "upper_project_status": upper_status,
                    "upper_stl": stl_names, "upper_stl_status": stl_status,
                    "empty_path_checked": true});
}
