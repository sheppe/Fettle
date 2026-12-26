//! Phase 3.8-fix 2 (phase3-fix9) — booleans on repaired models through the
//! real widgets. Independent harness cases owned by @application-tester.
//!
//! Cases:
//!   ui_fix15_boolean_dragon_subtract  async (>20k): load dragon_repaired
//!        (scratch fixture pinned by sha256; missing => fixture-present check
//!        fails, never a silent skip), Add Box at (50,100,50), select
//!        [dragon, Box] primary first, Combine ▸ Subtract -> result object,
//!        changed tris/volume, Boolean success line (not the generic error),
//!        no error styling, strict watertight + kernel valid, honest
//!        self-intersection status (clean, or explicit inherited note).
//!   ui_fix15_boolean_owlbear_sphere   async: owlbear_repaired + Sphere r4 at
//!        (-52.7,-13.8,12) (default r5 scaled 0.8) subtract -> succeeds, strict
//!        + kernel valid; self-intersection honesty: inherited note when the
//!        result still carries inherited intersections (D-F9-1), none if clean.
//!   ui_fix15_boolean_error_copy       specific error copy: an operand that is
//!        not a closed solid shows the named sentence, not the collapsed
//!        generic one; empty result stays the honest non-error line.
//!   ui_fix15_boolean_sync_small       small clean meshes subtract
//!        synchronously (<=20k) with the success line and correct volume.

use crate::HarnessReport;
use crate::adapter::*;
use crate::fix6::{f6_abs, f6_make_harness, f6_mesh_diag};
use crate::fix10::f10_frame;
use egui::Modifiers;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::Dialog;
use fettle_geom::Mesh;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) const F15_BOOL_DIR: &str = "/home/sheppe/.hermes/cache/scratch/fettle-bool";
const F15_DRAGON_SHA: &str = "b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0";
const F15_DRAGON_BYTES: u64 = 25_002_084;
const F15_DRAGON_TRIS: usize = 500_040;
const F15_OWL_SHA: &str = "b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf";
const F15_OWL_BYTES: u64 = 80_000_584;
const F15_OWL_TRIS: usize = 1_600_010;
pub(crate) const F15_GENERIC_ERR: &str = "the boolean could not produce a valid solid";

fn f15_chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

// ---------------------------------------------------------------------------
// Fixtures / probes
// ---------------------------------------------------------------------------

fn f15_sha256(path: &Path) -> Option<String> {
    let out = std::process::Command::new("sha256sum")
        .arg(path)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(str::to_string)
}

/// Scratch owner fixture pinned by size + sha256. `present == false` means the
/// case must fail its fixture-present check (never a silent skip).
fn f15_fixture(name: &str, sha: &str, bytes: u64) -> (PathBuf, bool, Option<String>, u64) {
    let p = PathBuf::from(F15_BOOL_DIR).join(name);
    if !p.is_file() {
        return (p, false, None, 0);
    }
    let sz = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let got = f15_sha256(&p);
    let ok = sz == bytes && got.as_deref() == Some(sha);
    (p, ok, got, sz)
}

/// Small deterministic fixtures (generated in the case dir; no scratch
/// dependency).
fn f15_write_stl(path: &Path, mesh: &Mesh) {
    let bytes = fettle_io::stl::write_binary(mesh);
    std::fs::write(path, bytes).expect("write fixture STL");
}

/// A single 10×10 quad sheet (2 triangles) — not closed; repair cannot make
/// it a strict positive-volume solid, so a boolean on it hits the
/// operand-not-closed error path.
fn f15_make_open_sheet(dir: &Path) -> PathBuf {
    let path = dir.join("f15_open_sheet.stl");
    let mesh = fettle_geom::Mesh {
        positions: vec![
            fettle_geom::Vec3::new(0.0, 0.0, 0.0),
            fettle_geom::Vec3::new(10.0, 0.0, 0.0),
            fettle_geom::Vec3::new(10.0, 10.0, 0.0),
            fettle_geom::Vec3::new(0.0, 10.0, 0.0),
        ],
        tris: vec![[0, 1, 2], [0, 2, 3]],
    };
    f15_write_stl(&path, &mesh);
    path
}

fn f15_check_mesh(path: &Path) -> Option<Value> {
    let script = repo_root().join("tools/verify/check_mesh.py");
    let out = std::process::Command::new("python3")
        .arg(&script)
        .arg(path)
        .arg("--json")
        .output()
        .ok()?;
    serde_json::from_slice(&out.stdout).ok()
}

fn f15_strict_cm(cm: &Value) -> bool {
    let zero = |k: &str| cm.get(k).and_then(|x| x.as_i64()) == Some(0);
    let wt = cm.get("watertight").and_then(|x| x.as_bool()) == Some(true);
    let vol = cm
        .get("signed_volume")
        .and_then(|x| x.as_f64())
        .map(|v| v > 0.0)
        .unwrap_or(false);
    let tris = cm.get("triangles").and_then(|x| x.as_u64()).unwrap_or(0) > 0;
    wt && tris
        && vol
        && zero("boundary_edges")
        && zero("non_manifold_edges")
        && zero("non_manifold_vertices")
        && zero("degenerate_triangles")
        && zero("non_finite_triangles")
        && zero("orientation_inconsistent_edges")
        && zero("duplicate_faces")
        && zero("inverted_shells")
        && zero("loose_vertices")
}

fn f15_kernel_json(mesh: &Mesh) -> Value {
    let v = fettle_kernel::validate(mesh);
    let i = fettle_kernel::inspect(mesh);
    json!({
        "validate_ok": v.is_ok(),
        "validate_err": v.err().map(|e| e.to_string()),
        "inspect_ok": i.is_ok(),
        "inspect_self_intersecting": i.as_ref().ok().map(|x| x.self_intersecting),
        "inspect_volume": i.as_ref().ok().map(|x| x.volume),
        "inspect_tris": i.as_ref().ok().map(|x| x.tris),
    })
}

fn f15_bbox_center_size(mesh: &Mesh) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in &mesh.positions {
        let a = [p.x, p.y, p.z];
        for k in 0..3 {
            if a[k] < min[k] {
                min[k] = a[k];
            }
            if a[k] > max[k] {
                max[k] = a[k];
            }
        }
    }
    let c = [
        (min[0] + max[0]) / 2.0,
        (min[1] + max[1]) / 2.0,
        (min[2] + max[2]) / 2.0,
    ];
    let s = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    (c, s)
}

fn f15_approx(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() <= tol)
}

fn f15_click_in_dialog(h: &mut AppHarness, label: &str) -> bool {
    let Some(frame) = f10_frame(h) else {
        return false;
    };
    let hit = {
        h.query_all_by_label(label)
            .find(|n| {
                let r = n.rect();
                let an = n.accesskit_node();
                !an.is_disabled()
                    && an.role() == egui::Role::Button
                    && frame.expand(4.0).contains(r.center())
            })
            .map(|n| n.click())
    };
    if hit.is_some() {
        h.step();
        true
    } else {
        false
    }
}

fn f15_wait_idle(h: &mut AppHarness, timeout: Duration) -> (bool, f64) {
    let t0 = Instant::now();
    let mut timed_out = false;
    let mut guard = 0usize;
    loop {
        h.step();
        guard += 1;
        if !h.state().is_busy() {
            break;
        }
        if t0.elapsed() >= timeout || guard > 5_000_000 {
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.step();
    h.step();
    (timed_out, t0.elapsed().as_secs_f64())
}

fn f15_import(h: &mut AppHarness, want_objects: usize, timeout: Duration) -> (bool, bool, f64) {
    let t0 = Instant::now();
    let opened = if let Some(n) = enabled_node(h, "Import") {
        n.click();
        true
    } else {
        false
    };
    h.step();
    h.step();
    let clicked = if matches!(h.state().dialog, Some(Dialog::ImportStl(_))) {
        f15_click_in_dialog(h, "Import")
    } else {
        false
    };
    let (to, _) = f15_wait_idle(h, timeout);
    let ok = opened
        && clicked
        && !to
        && h.state().scene().objects.len() == want_objects
        && !has_label_contains(h, "Importing…");
    (ok, to, t0.elapsed().as_secs_f64())
}

fn f15_click_object(h: &mut AppHarness, name: &str, ctrl: bool) -> bool {
    let clicked = if ctrl {
        if let Some(n) = enabled_node(h, name) {
            n.click_modifiers(Modifiers::COMMAND);
            true
        } else {
            false
        }
    } else if let Some(n) = enabled_node(h, name) {
        n.click();
        true
    } else {
        false
    };
    if clicked {
        h.step();
        h.step();
    }
    clicked
}

fn f15_selection_names(h: &AppHarness) -> Vec<String> {
    let scene = h.state().scene();
    scene
        .selection
        .iter()
        .filter_map(|id| scene.object(*id).map(|o| o.name.clone()))
        .collect()
}

/// Click Combine ▸ `item` and step frames until the async busy state clears
/// (or, for a sync command, until the status/dialog settles).
/// Returns (clicked, busy_seen, timed_out, wall_s, progress_samples).
fn f15_combine(
    h: &mut AppHarness,
    item: &str,
    timeout: Duration,
) -> (bool, bool, bool, f64, Vec<String>) {
    if h.query_by_label("Combine").is_none() {
        return (false, false, false, 0.0, Vec::new());
    }
    h.get_by_label("Combine").click();
    h.run();
    let clicked = if let Some(n) = enabled_node(h, item) {
        n.click();
        true
    } else {
        h.key_press(egui::Key::Escape);
        h.run();
        false
    };
    if !clicked {
        return (false, false, false, 0.0, Vec::new());
    }
    let t0 = Instant::now();
    let mut busy_seen = false;
    let mut samples: Vec<String> = Vec::new();
    let mut timed_out = false;
    let mut guard = 0usize;
    loop {
        h.step();
        guard += 1;
        if h.state().is_busy() {
            busy_seen = true;
            if let Some(p) = h.state().async_progress() {
                if !samples.contains(&p) {
                    samples.push(p);
                }
            }
        } else if busy_seen {
            break;
        } else if t0.elapsed() > Duration::from_millis(80) || guard > 200 {
            // sync completion (nothing became busy)
            break;
        }
        if t0.elapsed() >= timeout || guard > 5_000_000 {
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let wall = t0.elapsed().as_secs_f64();
    for _ in 0..4 {
        h.step();
    }
    (true, busy_seen, timed_out, wall, samples)
}

fn f15_fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Exact UX-contract success line (§1 UX_DELTA): unchanged format.
fn f15_expected_success_line(
    op_label: &str,
    sym: &str,
    a: &str,
    b: &str,
    out: &str,
    tris: usize,
) -> String {
    format!(
        "Boolean: {op_label} (2 operands) — \"{a}\" {sym} \"{b}\" → \"{out}\" (1 object, {} tris).",
        f15_fmt_int(tris)
    )
}

/// Collect visible text labels containing `needle` (status pill, viewport
/// banner, note banner, dialog labels). In AccessKit an egui `Role::Label`
/// widget stores its text in `value()`, other widgets in `label()`; kittest's
/// label filter already handles both, so mirror that here.
fn f15_labels_containing(h: &AppHarness, needle: &str) -> Vec<String> {
    h.query_all_by_label_contains(needle)
        .filter_map(|n| {
            let an = n.accesskit_node();
            if an.role() == egui::Role::Label {
                an.value()
            } else {
                an.label().map(|s| s.to_string())
            }
        })
        .collect()
}

fn f15_save_and_check(dir: &Path, tag: &str, mesh: &Mesh) -> (bool, Option<Value>, bool) {
    let path = dir.join(format!("{tag}_result.stl"));
    let saved = std::fs::write(&path, fettle_io::stl::write_binary(mesh)).is_ok();
    let cm = if saved { f15_check_mesh(&path) } else { None };
    let strict = cm.as_ref().map(f15_strict_cm).unwrap_or(false);
    (saved, cm, strict)
}

fn f15_obj_obj_json(h: &AppHarness) -> Value {
    let mut arr = Vec::new();
    for o in &h.state().scene().objects {
        let wm = o.world_mesh();
        let (d, strict, vol) = f6_mesh_diag(&wm);
        let (c, s) = f15_bbox_center_size(&wm);
        arr.push(json!({
            "name": o.name, "kind": o.kind, "tris": o.mesh.tris.len(),
            "strict": strict, "volume": vol, "bbox_center": c, "bbox_size": s,
            "boundary_edges": d.boundary_edges, "non_manifold_edges": d.non_manifold_edges,
            "inconsistent_edges": d.inconsistent_edges, "inverted_shells": d.inverted_shells
        }));
    }
    json!(arr)
}

fn f15_fail_rest(r: &mut HarnessReport, names: &[&str], reason: &str, detail: Value) {
    for n in names {
        f15_chk(
            r,
            n,
            false,
            Some(json!({"reason": reason, "detail": detail})),
        );
    }
}

// ---------------------------------------------------------------------------
// Case: ui_fix15_boolean_dragon_subtract
// ---------------------------------------------------------------------------

pub fn boolean_dragon_subtract(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix15_boolean_dragon_subtract");
    let (fixture, present, got_sha, bytes) =
        f15_fixture("dragon_repaired.stl", F15_DRAGON_SHA, F15_DRAGON_BYTES);
    f15_chk(
        r,
        "f15_dragon_fixture_present",
        present,
        Some(
            json!({"path": fixture, "sha256": got_sha, "expected_sha256": F15_DRAGON_SHA,
                    "bytes": bytes, "expected_bytes": F15_DRAGON_BYTES}),
        ),
    );
    let rest = [
        "f15_dragon_imported",
        "f15_dragon_box_added_positioned",
        "f15_dragon_selected_primary_first",
        "f15_dragon_subtract_ran_async",
        "f15_dragon_result_object_changed",
        "f15_dragon_result_line_success",
        "f15_dragon_result_strict_check_mesh",
        "f15_dragon_kernel_valid",
        "f15_dragon_self_intersection_honest",
        "f15_dragon_timing_sane",
    ];
    if !present {
        f15_fail_rest(
            r,
            &rest,
            "dragon_repaired fixture missing or sha/size mismatch",
            json!({"sha": got_sha}),
        );
        return;
    }

    let settings = dir.join("settings.json");
    let mut h = f6_make_harness(Some(fixture.clone()), settings);
    h.step();
    h.step();
    let (imp_ok, imp_to, imp_wall) = f15_import(&mut h, 1, Duration::from_secs(360));
    let imported = {
        let scene = h.state().scene();
        let o = scene.objects.first();
        imp_ok
            && !imp_to
            && scene.objects.len() == 1
            && o.map(|o| o.name == "dragon_repaired").unwrap_or(false)
            && o.map(|o| o.mesh.tris.len() == F15_DRAGON_TRIS)
                .unwrap_or(false)
    };
    let (tris_before, vol_before) = {
        let o = h.state().scene().objects.first().cloned();
        match o {
            Some(o) => {
                let (_, _, vol) = f6_mesh_diag(&o.world_mesh());
                (o.mesh.tris.len(), vol)
            }
            None => (0, 0.0),
        }
    };
    f15_chk(
        r,
        "f15_dragon_imported",
        imported,
        Some(
            json!({"import_wall_s": imp_wall, "timed_out": imp_to, "tris": tris_before,
                    "objects": f15_obj_obj_json(&h)}),
        ),
    );
    if !imported {
        f15_fail_rest(r, &rest[1..], "import failed", json!(f15_obj_obj_json(&h)));
        return;
    }

    // Add Box (default 20×20×20 mm) and place it inside the dragon bbox.
    let added = add_primitive(&mut h, "Add Box");
    h.step();
    let mut fills = Vec::new();
    for (f, v) in [
        ("Position X (mm)", "50"),
        ("Position Y (mm)", "100"),
        ("Position Z (mm)", "50"),
    ] {
        fills.push((f, fill_enter(&mut h, f, v)));
    }
    h.step();
    let box_check = {
        let scene = h.state().scene();
        match scene.objects.iter().find(|o| o.name == "Box 1") {
            Some(o) => {
                let wm = o.world_mesh();
                let (c, s) = f15_bbox_center_size(&wm);
                let ok = f15_approx(c, [50.0, 100.0, 50.0], 0.05)
                    && f15_approx(s, [20.0, 20.0, 20.0], 0.05);
                (
                    ok,
                    json!({"center": c, "size": s, "tris": o.mesh.tris.len()}),
                )
            }
            None => (false, json!(null)),
        }
    };
    f15_chk(
        r,
        "f15_dragon_box_added_positioned",
        added && box_check.0,
        Some(json!({"added": added, "fills": fills, "box": box_check.1,
                    "objects": f15_obj_obj_json(&h)})),
    );

    // Select the dragon first, then the box (primary first).
    let s1 = f15_click_object(&mut h, "dragon_repaired", false);
    let s2 = f15_click_object(&mut h, "Box 1", true);
    let selection = f15_selection_names(&h);
    let sel_ok = s1
        && s2
        && selection.len() == 2
        && selection[0] == "dragon_repaired"
        && selection[1] == "Box 1";
    f15_chk(
        r,
        "f15_dragon_selected_primary_first",
        sel_ok,
        Some(json!(selection)),
    );

    let (clicked, busy_seen, to, wall, samples) =
        f15_combine(&mut h, "Subtract", Duration::from_secs(180));
    let status = h.state().status_message().to_string();
    let status_error = h.state().status_error;
    let digest = h.state().scene_digest();
    f15_chk(
        r,
        "f15_dragon_subtract_ran_async",
        clicked && !to && busy_seen,
        Some(
            json!({"clicked": clicked, "busy_seen": busy_seen, "timed_out": to,
                    "wall_s": wall, "progress_samples": samples}),
        ),
    );

    // Result object: primary keeps its name; box removed; kind boolean.
    let result = {
        let scene = h.state().scene();
        let objs = scene.objects.clone();
        let result = objs.iter().find(|o| o.name == "dragon_repaired").cloned();
        let box_gone = !objs.iter().any(|o| o.name == "Box 1");
        (objs.len(), result, box_gone)
    };
    let (obj_count, result_obj, box_gone) = result;
    let mut changed = false;
    let mut tris_after = 0usize;
    let mut vol_after = 0.0f64;
    let mut result_line_ok = false;
    let mut cm_json: Option<Value> = None;
    let mut cm_strict = false;
    let mut kernel_valid = false;
    let mut kernel_json = json!(null);
    let mut inspect_si: Option<bool> = None;
    let mut honest = false;
    if let Some(o) = &result_obj {
        let wm = o.world_mesh();
        let (_, strict_scene, vol) = f6_mesh_diag(&wm);
        tris_after = o.mesh.tris.len();
        vol_after = vol;
        // Only the actual boolean output object counts as the result — the
        // unchanged operand (baseline failure leaves the scene untouched) must
        // never satisfy result/strict/kernel/honesty checks.
        let is_result = obj_count == 1 && box_gone && o.kind == "boolean";
        changed = is_result
            && tris_after != tris_before
            && vol_after < vol_before - 0.5
            && strict_scene;
        result_line_ok = is_result
            && !status_error
            && status
                == f15_expected_success_line(
                    "Subtract",
                    "−",
                    "dragon_repaired",
                    "Box 1",
                    "dragon_repaired",
                    tris_after,
                );
        let (saved, cm, strict_cm) = f15_save_and_check(&dir, "f15_dragon", &wm);
        cm_json = cm;
        cm_strict = saved && is_result && strict_scene && strict_cm;
        kernel_json = f15_kernel_json(&wm);
        kernel_valid = is_result
            && kernel_json["validate_ok"].as_bool() == Some(true)
            && kernel_json["inspect_ok"].as_bool() == Some(true);
        inspect_si = kernel_json["inspect_self_intersecting"].as_bool();
        let note_labels = f15_labels_containing(&h, "inherits self-intersections");
        let note_expected = "Note: the result inherits self-intersections from \"dragon_repaired\".";
        let note_present = note_labels.iter().any(|s| s == note_expected);
        honest = is_result
            && match inspect_si {
                Some(true) => note_present,
                Some(false) => note_labels.is_empty(),
                None => false,
            };
    }
    let data = json!({
        "tris_before": tris_before, "vol_before": vol_before,
        "tris_after": tris_after, "vol_after": vol_after,
        "objects_after": f15_obj_obj_json(&h), "status": status, "status_error": status_error,
        "wall_s": wall, "busy_seen": busy_seen, "digest": digest,
        "check_mesh": cm_json, "kernel": kernel_json,
        "inspect_self_intersecting": inspect_si,
        "self_intersection_note_labels": f15_labels_containing(&h, "inherits self-intersections")
    });
    f15_chk(
        r,
        "f15_dragon_result_object_changed",
        changed,
        Some(json!({"object_count": obj_count, "box_gone": box_gone,
                    "kind": result_obj.as_ref().map(|o| o.kind.clone()),
                    "tris_before": tris_before, "tris_after": tris_after,
                    "vol_before": vol_before, "vol_after": vol_after,
                    "objects_after": f15_obj_obj_json(&h)})),
    );
    f15_chk(
        r,
        "f15_dragon_result_line_success",
        result_line_ok,
        Some(json!({"status": status, "status_error": status_error})),
    );
    f15_chk(
        r,
        "f15_dragon_result_strict_check_mesh",
        cm_strict,
        Some(json!({"check_mesh": cm_json})),
    );
    f15_chk(
        r,
        "f15_dragon_kernel_valid",
        kernel_valid,
        Some(kernel_json),
    );
    f15_chk(
        r,
        "f15_dragon_self_intersection_honest",
        honest,
        Some(json!({"inspect_self_intersecting": inspect_si,
                    "note_labels": f15_labels_containing(&h, "inherits self-intersections"),
                    "note_colon_labels": f15_labels_containing(&h, "Note:"),
                    "dismiss_labels": f15_labels_containing(&h, "Dismiss"),
                    "dialog_none": h.state().dialog.is_none(),
                    "status": status})),
    );
    f15_chk(
        r,
        "f15_dragon_timing_sane",
        !to && wall <= 45.0,
        Some(json!({"wall_s": wall, "target_s": 10.0, "limit_s": 45.0})),
    );
    r.data = data;
}

// ---------------------------------------------------------------------------
// Case: ui_fix15_boolean_owlbear_sphere
// ---------------------------------------------------------------------------

pub fn boolean_owlbear_sphere(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix15_boolean_owlbear_sphere");
    let (fixture, present, got_sha, bytes) =
        f15_fixture("owlbear_repaired.stl", F15_OWL_SHA, F15_OWL_BYTES);
    f15_chk(
        r,
        "f15_owl_fixture_present",
        present,
        Some(
            json!({"path": fixture, "sha256": got_sha, "expected_sha256": F15_OWL_SHA,
                    "bytes": bytes, "expected_bytes": F15_OWL_BYTES}),
        ),
    );
    let rest = [
        "f15_owl_imported",
        "f15_owl_sphere_added_r4_positioned",
        "f15_owl_selected_primary_first",
        "f15_owl_subtract_ran_async",
        "f15_owl_result_object_changed",
        "f15_owl_result_line_success",
        "f15_owl_result_strict_check_mesh",
        "f15_owl_kernel_valid",
        "f15_owl_self_intersection_honest",
        "f15_owl_timing_sane",
    ];
    if !present {
        f15_fail_rest(
            r,
            &rest,
            "owlbear_repaired fixture missing or sha/size mismatch",
            json!({"sha": got_sha}),
        );
        return;
    }

    let mut h = f6_make_harness(Some(fixture.clone()), dir.join("settings.json"));
    h.step();
    h.step();
    let (imp_ok, imp_to, imp_wall) = f15_import(&mut h, 1, Duration::from_secs(360));
    let imported = {
        let scene = h.state().scene();
        let o = scene.objects.first();
        imp_ok
            && !imp_to
            && scene.objects.len() == 1
            && o.map(|o| o.name == "owlbear_repaired").unwrap_or(false)
            && o.map(|o| o.mesh.tris.len() == F15_OWL_TRIS)
                .unwrap_or(false)
    };
    let (tris_before, vol_before) = {
        let o = h.state().scene().objects.first().cloned();
        match o {
            Some(o) => {
                let (_, _, vol) = f6_mesh_diag(&o.world_mesh());
                (o.mesh.tris.len(), vol)
            }
            None => (0, 0.0),
        }
    };
    f15_chk(
        r,
        "f15_owl_imported",
        imported,
        Some(json!({"import_wall_s": imp_wall, "timed_out": imp_to, "tris": tris_before})),
    );
    if !imported {
        f15_fail_rest(r, &rest[1..], "import failed", json!(f15_obj_obj_json(&h)));
        return;
    }

    // Add Sphere (default r5) -> scale 0.8 (r4) -> place at (-52.7,-13.8,12).
    let added = add_primitive(&mut h, "Add Sphere");
    h.step();
    let mut fills = Vec::new();
    for (f, v) in [
        ("Scale X", "0.8"),
        ("Scale Y", "0.8"),
        ("Scale Z", "0.8"),
        ("Position X (mm)", "-52.7"),
        ("Position Y (mm)", "-13.8"),
        ("Position Z (mm)", "12"),
    ] {
        fills.push((f, fill_enter(&mut h, f, v)));
    }
    h.step();
    let sphere_check = {
        let scene = h.state().scene();
        match scene.objects.iter().find(|o| o.name == "Sphere 1") {
            Some(o) => {
                let wm = o.world_mesh();
                let (c, s) = f15_bbox_center_size(&wm);
                let ok = f15_approx(c, [-52.7, -13.8, 12.0], 0.1)
                    && f15_approx(s, [8.0, 8.0, 8.0], 0.25);
                (
                    ok,
                    json!({"center": c, "size": s, "tris": o.mesh.tris.len()}),
                )
            }
            None => (false, json!(null)),
        }
    };
    f15_chk(
        r,
        "f15_owl_sphere_added_r4_positioned",
        added && sphere_check.0,
        Some(
            json!({"added": added, "fills": fills, "sphere": sphere_check.1,
                    "objects": f15_obj_obj_json(&h)}),
        ),
    );

    let s1 = f15_click_object(&mut h, "owlbear_repaired", false);
    let s2 = f15_click_object(&mut h, "Sphere 1", true);
    let selection = f15_selection_names(&h);
    let sel_ok = s1
        && s2
        && selection.len() == 2
        && selection[0] == "owlbear_repaired"
        && selection[1] == "Sphere 1";
    f15_chk(
        r,
        "f15_owl_selected_primary_first",
        sel_ok,
        Some(json!(selection)),
    );

    let (clicked, busy_seen, to, wall, samples) =
        f15_combine(&mut h, "Subtract", Duration::from_secs(240));
    let status = h.state().status_message().to_string();
    let status_error = h.state().status_error;
    f15_chk(
        r,
        "f15_owl_subtract_ran_async",
        clicked && !to && busy_seen,
        Some(
            json!({"clicked": clicked, "busy_seen": busy_seen, "timed_out": to,
                    "wall_s": wall, "progress_samples": samples}),
        ),
    );

    let (obj_count, result_obj, sphere_gone) = {
        let scene = h.state().scene();
        let objs = scene.objects.clone();
        let result = objs.iter().find(|o| o.name == "owlbear_repaired").cloned();
        let gone = !objs.iter().any(|o| o.name == "Sphere 1");
        (objs.len(), result, gone)
    };
    let mut changed = false;
    let mut tris_after = 0usize;
    let mut vol_after = 0.0f64;
    let mut result_line_ok = false;
    let mut cm_json: Option<Value> = None;
    let mut cm_strict = false;
    let mut kernel_valid = false;
    let mut kernel_json = json!(null);
    let mut inspect_si: Option<bool> = None;
    let mut honest = false;
    if let Some(o) = &result_obj {
        let wm = o.world_mesh();
        let (_, strict_scene, vol) = f6_mesh_diag(&wm);
        tris_after = o.mesh.tris.len();
        vol_after = vol;
        let is_result = obj_count == 1 && sphere_gone && o.kind == "boolean";
        changed = is_result
            && tris_after != tris_before
            && vol_after < vol_before - 0.5
            && strict_scene;
        result_line_ok = is_result
            && !status_error
            && status
                == f15_expected_success_line(
                    "Subtract",
                    "−",
                    "owlbear_repaired",
                    "Sphere 1",
                    "owlbear_repaired",
                    tris_after,
                );
        let (saved, cm, strict_cm) = f15_save_and_check(&dir, "f15_owl", &wm);
        cm_json = cm;
        cm_strict = saved && is_result && strict_scene && strict_cm;
        kernel_json = f15_kernel_json(&wm);
        kernel_valid = is_result
            && kernel_json["validate_ok"].as_bool() == Some(true)
            && kernel_json["inspect_ok"].as_bool() == Some(true);
        inspect_si = kernel_json["inspect_self_intersecting"].as_bool();
        // D-F9-1: the repaired owlbear input carries inherited intersections;
        // a result that still carries them must show the exact inherited note
        // banner, a genuinely clean result must show none.
        let note_labels = f15_labels_containing(&h, "inherits self-intersections");
        let note_expected =
            "Note: the result inherits self-intersections from \"owlbear_repaired\".";
        let note_present = note_labels.iter().any(|s| s == note_expected);
        honest = is_result
            && match inspect_si {
                Some(true) => note_present,
                Some(false) => note_labels.is_empty(),
                None => false,
            };
    }
    let data = json!({
        "tris_before": tris_before, "vol_before": vol_before,
        "tris_after": tris_after, "vol_after": vol_after,
        "objects_after": f15_obj_obj_json(&h), "status": status, "status_error": status_error,
        "wall_s": wall, "busy_seen": busy_seen,
        "check_mesh": cm_json, "kernel": kernel_json,
        "inspect_self_intersecting": inspect_si
    });
    f15_chk(
        r,
        "f15_owl_result_object_changed",
        changed,
        Some(
            json!({"object_count": obj_count, "sphere_gone": sphere_gone,
                    "kind": result_obj.as_ref().map(|o| o.kind.clone()),
                    "tris_before": tris_before, "tris_after": tris_after,
                    "vol_before": vol_before, "vol_after": vol_after,
                    "objects_after": f15_obj_obj_json(&h)}),
        ),
    );
    f15_chk(
        r,
        "f15_owl_result_line_success",
        result_line_ok,
        Some(json!({"status": status, "status_error": status_error})),
    );
    f15_chk(
        r,
        "f15_owl_result_strict_check_mesh",
        cm_strict,
        Some(json!({"check_mesh": cm_json})),
    );
    f15_chk(r, "f15_owl_kernel_valid", kernel_valid, Some(kernel_json));
    f15_chk(
        r,
        "f15_owl_self_intersection_honest",
        honest,
        Some(json!({"inspect_self_intersecting": inspect_si,
                    "note_labels": f15_labels_containing(&h, "inherits self-intersections"),
                    "status": status})),
    );
    f15_chk(
        r,
        "f15_owl_timing_sane",
        !to && wall <= 90.0,
        Some(json!({"wall_s": wall, "target_s": 30.0, "limit_s": 90.0})),
    );
    r.data = data;
}

// ---------------------------------------------------------------------------
// Case: ui_fix15_boolean_error_copy
// ---------------------------------------------------------------------------

pub fn boolean_error_copy(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix15_boolean_error_copy");

    // ---- (a) operand not a closed solid: named specific sentence, not the
    // collapsed generic one; sync path (2 + 12 tris <= 20k); scene unchanged.
    let sheet = f15_make_open_sheet(&dir);
    let mut h = f6_make_harness(Some(sheet.clone()), dir.join("settings_a.json"));
    h.step();
    h.step();
    let (imp_ok, imp_to, _) = f15_import(&mut h, 1, Duration::from_secs(60));
    let sheet_ok = imp_ok
        && !imp_to
        && h.state()
            .scene()
            .objects
            .iter()
            .any(|o| o.name == "f15_open_sheet");
    f15_chk(
        r,
        "f15_err_open_sheet_imported",
        sheet_ok,
        Some(json!(f15_obj_obj_json(&h))),
    );
    if !sheet_ok {
        for n in [
            "f15_err_operand_not_closed_specific",
            "f15_err_operand_not_closed_names_operand",
            "f15_err_operand_not_closed_scene_unchanged",
        ] {
            f15_chk(
                r,
                n,
                false,
                Some(json!({"reason": "open sheet import failed"})),
            );
        }
    } else {
        let added = add_primitive(&mut h, "Add Box");
        h.step();
        let s1 = f15_click_object(&mut h, "f15_open_sheet", false);
        let s2 = f15_click_object(&mut h, "Box 1", true);
        let selection = f15_selection_names(&h);
        let digest_before = h.state().scene_digest();
        let objs_before = h.state().scene().objects.len();
        let (clicked, busy_seen, to, wall, _) =
            f15_combine(&mut h, "Subtract", Duration::from_secs(60));
        let status = h.state().status_message().to_string();
        let status_error = h.state().status_error;
        let low = status.to_lowercase();
        let generic = low.contains(F15_GENERIC_ERR);
        // UX_DELTA §2(a) exact sentence for a named non-closed operand.
        let expected = "\"f15_open_sheet\" is not a closed solid — repair it before subtracting.";
        let specific = clicked && !to && status_error && !generic && status == expected;
        let names = status.contains("\"f15_open_sheet\"");
        let unchanged = h.state().scene().objects.len() == objs_before
            && h.state().scene_digest() == digest_before
            && h.state().dialog.is_none();
        let sentence_nodes = f15_labels_containing(&h, "is not a closed solid");
        f15_chk(
            r,
            "f15_err_operand_not_closed_specific",
            specific,
            Some(
                json!({"selected": selection, "added": added, "clicked": clicked, "timed_out": to,
                        "busy_seen": busy_seen, "wall_s": wall, "status": status,
                        "expected": expected, "status_error": status_error,
                        "contains_generic": generic, "sentence_label_count": sentence_nodes.len(),
                        "sentence_labels": sentence_nodes}),
            ),
        );
        f15_chk(
            r,
            "f15_err_operand_not_closed_names_operand",
            specific && names,
            Some(json!({"status": status, "names_operand": names})),
        );
        f15_chk(
            r,
            "f15_err_operand_not_closed_scene_unchanged",
            specific && unchanged,
            Some(
                json!({"objects_before": objs_before, "objects_after": h.state().scene().objects.len(),
                        "digest_before": digest_before, "digest_after": h.state().scene_digest()}),
            ),
        );
    }

    // ---- (b) empty result: honest non-error line, nothing remains.
    let sheet2 = dir.join("f15_empty_scene.stl");
    let _ = sheet2; // fresh blank scene: Add primitives via UI
    let mut h2 = f6_make_harness(None, dir.join("settings_b.json"));
    h2.step();
    h2.step();
    let a1 = add_primitive(&mut h2, "Add Box");
    h2.step();
    let a2 = add_primitive(&mut h2, "Add Box");
    h2.step();
    // Box 2 default 20^3; scale 2 -> 40^3 centred at origin covers Box 1.
    let mut fills = Vec::new();
    for f in ["Scale X", "Scale Y", "Scale Z"] {
        fills.push((f, fill_enter(&mut h2, f, "2")));
    }
    h2.step();
    let c1 = f15_click_object(&mut h2, "Box 1", false);
    let c2 = f15_click_object(&mut h2, "Box 2", true);
    let selection = f15_selection_names(&h2);
    let (clicked, busy_seen, to, wall, _) =
        f15_combine(&mut h2, "Subtract", Duration::from_secs(60));
    let status = h2.state().status_message().to_string();
    let status_error = h2.state().status_error;
    let empty_line = clicked
        && !to
        && !status_error
        && status.starts_with("Boolean: Subtract (2 operands) — ")
        && status.contains("→ empty — nothing remains.")
        && !status.to_lowercase().contains(F15_GENERIC_ERR);
    let none_left = h2.state().scene().objects.is_empty();
    f15_chk(
        r,
        "f15_err_empty_result_honest_line",
        empty_line,
        Some(
            json!({"added": [a1, a2], "fills": fills, "selected": selection,
                    "clicked": clicked, "busy_seen": busy_seen, "wall_s": wall,
                    "status": status, "status_error": status_error}),
        ),
    );
    f15_chk(
        r,
        "f15_err_empty_result_no_objects",
        empty_line && none_left,
        Some(json!({"objects_after": h2.state().scene().objects.len()})),
    );

    r.data = json!({
        "note_self_intersect_path": "No synthetic clean-operand fixture producing a self-intersecting result was found at baseline; the result-would-self-intersect copy mapping is verified via the engineer's unit tests and code inspection in VERIFICATION.md."
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix15_boolean_sync_small
// ---------------------------------------------------------------------------

pub fn boolean_sync_small(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix15_boolean_sync_small");
    let mut h = f6_make_harness(None, dir.join("settings.json"));
    h.step();
    h.step();
    let a1 = add_primitive(&mut h, "Add Box");
    h.step();
    let a2 = add_primitive(&mut h, "Add Box");
    h.step();
    // Box 2 default 20^3: place it at (5,0,10) so it overlaps Box 1
    // (both z 0..20) by 15 x 20 x 20 = 6000 mm^3 -> result 2000 mm^3.
    let mut fills = Vec::new();
    for (f, v) in [
        ("Position X (mm)", "5"),
        ("Position Y (mm)", "0"),
        ("Position Z (mm)", "10"),
    ] {
        fills.push((f, fill_enter(&mut h, f, v)));
    }
    h.step();
    let added_ok = a1
        && a2
        && h.state().scene().objects.len() == 2
        && h.state().scene().objects.iter().any(|o| o.name == "Box 1")
        && h.state().scene().objects.iter().any(|o| o.name == "Box 2");
    f15_chk(
        r,
        "f15_sync_two_boxes_added",
        added_ok,
        Some(json!({"added": [a1, a2], "fills": fills, "objects": f15_obj_obj_json(&h)})),
    );
    let c1 = f15_click_object(&mut h, "Box 1", false);
    let c2 = f15_click_object(&mut h, "Box 2", true);
    let selection = f15_selection_names(&h);
    let sel_ok = c1 && c2 && selection == vec!["Box 1".to_string(), "Box 2".to_string()];
    f15_chk(
        r,
        "f15_sync_selected_primary_first",
        sel_ok,
        Some(json!(selection)),
    );

    let digest_before = h.state().scene_digest();
    let (clicked, busy_seen, to, wall, _) =
        f15_combine(&mut h, "Subtract", Duration::from_secs(60));
    let status = h.state().status_message().to_string();
    let status_error = h.state().status_error;
    let digest_after = h.state().scene_digest();
    f15_chk(
        r,
        "f15_sync_runs_without_busy",
        clicked && !to && !busy_seen,
        Some(json!({"busy_seen": busy_seen, "wall_s": wall})),
    );
    // Result: 1 object kind boolean, 12 tris, volume = 20^3 - 15*20*20 = 2000.
    let (changed, vol_ok, strict_ok, kernel_ok, detail) = {
        let scene = h.state().scene();
        let objs = scene.objects.clone();
        let o = objs.iter().find(|o| o.name == "Box 1");
        match o {
            Some(o) => {
                let wm = o.world_mesh();
                let (_, strict, vol) = f6_mesh_diag(&wm);
                let kj = f15_kernel_json(&wm);
                let (saved, cm, cm_strict) = f15_save_and_check(&dir, "f15_sync", &wm);
                (
                    objs.len() == 1
                        && o.kind == "boolean"
                        && o.mesh.tris.len() != 24
                        && digest_after != digest_before,
                    (vol - 2000.0).abs() <= 1.0,
                    strict && saved && cm_strict,
                    kj["validate_ok"].as_bool() == Some(true)
                        && kj["inspect_ok"].as_bool() == Some(true),
                    json!({"objects": f15_obj_obj_json(&h), "check_mesh": cm, "kernel": kj,
                           "vol": vol, "tris": o.mesh.tris.len()}),
                )
            }
            None => (
                false,
                false,
                false,
                false,
                json!({"objects": f15_obj_obj_json(&h)}),
            ),
        }
    };
    let sync_tris = detail.get("tris").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let result_line_ok = clicked
        && !status_error
        && status
            == f15_expected_success_line("Subtract", "−", "Box 1", "Box 2", "Box 1", sync_tris);
    f15_chk(
        r,
        "f15_sync_result_line_success",
        result_line_ok,
        Some(
            json!({"status": status, "status_error": status_error, "wall_s": wall,
                    "busy_seen": busy_seen, "timed_out": to, "tris": sync_tris}),
        ),
    );
    f15_chk(
        r,
        "f15_sync_result_object_changed",
        changed,
        Some(detail.clone()),
    );
    f15_chk(
        r,
        "f15_sync_result_volume_2000",
        vol_ok,
        Some(json!({"detail": detail})),
    );
    f15_chk(
        r,
        "f15_sync_result_strict_and_kernel",
        strict_ok && kernel_ok,
        Some(detail),
    );
    r.data = json!({
        "status": status, "status_error": status_error, "wall_s": wall,
        "busy_seen": busy_seen, "selection": selection
    });
}
