//! Phase 3.6 D9 — long operations run async with live feedback.
//! Independent harness cases owned by @application-tester.

use crate::adapter::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness as KHarness;
use fettle_app::{AppOptions, Dialog, FettleApp};
use fettle_geom::strict_watertight;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type AppHarness = KHarness<'static, FettleApp>;

pub(crate) fn chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

pub(crate) fn f6_abs(out_dir: &Path, sub: &str) -> PathBuf {
    let base = if out_dir.is_absolute() { out_dir.to_path_buf() } else { std::env::current_dir().unwrap().join(out_dir) };
    let d = base.join(sub);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// §13 busy text for non-Simplify modify ops: `{Label}… {elapsed:.1} s` (no `%`).
pub(crate) fn f6_plain_busy_matches(text: &str, label: &str) -> bool {
    if !text.starts_with(&format!("{label}… ")) || !text.ends_with(" s") || text.contains('%') {
        return false;
    }
    let mid = text.trim_start_matches(&format!("{label}… ")).trim_end_matches(" s");
    let parts: Vec<&str> = mid.split('.').collect();
    parts.len() == 2 && !parts[0].is_empty() && parts[1].len() == 1
        && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
}

/// §14 busy text for Simplify: `Simplifying… {pct}% · {elapsed:.1} s`.
pub(crate) fn f6_simplify_busy_matches(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("Simplifying… ") else { return false; };
    let Some((pct, time)) = rest.split_once("% · ") else { return false; };
    let Some(time) = time.strip_suffix(" s") else { return false; };
    let pct_ok = !pct.is_empty() && pct.chars().all(|c| c.is_ascii_digit())
        && pct.parse::<u32>().map(|p| p <= 100).unwrap_or(false);
    let tparts: Vec<&str> = time.split('.').collect();
    let time_ok = tparts.len() == 2 && !tparts[0].is_empty() && tparts[1].len() == 1
        && tparts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()));
    pct_ok && time_ok
}

pub(crate) fn f6_busy_matches(text: &str, label: &str) -> bool {
    if label == "Simplifying" {
        f6_simplify_busy_matches(text)
    } else {
        f6_plain_busy_matches(text, label)
    }
}

pub(crate) fn f7_check_mesh(path: &Path) -> Option<Value> {
    let root = std::env::current_dir().ok()?;
    let script = root.join("tools/verify/check_mesh.py");
    let out = std::process::Command::new("python3")
        .arg(script)
        .arg(path)
        .arg("--json")
        .output()
        .ok()?;
    if !out.status.success() { return None; }
    serde_json::from_slice(&out.stdout).ok()
}

pub(crate) fn f6_make_harness(import_path: Option<PathBuf>, settings: PathBuf) -> AppHarness {
    let dialogs: Vec<String> = import_path
        .map(|p| vec![p.to_string_lossy().into_owned()])
        .unwrap_or_default();
    KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: dialogs.clone(),
                settings_path: Some(settings),
                ..Default::default()
            })
        })
}

fn f6_grid_fixture(dir: &Path, n: usize) -> Option<PathBuf> {
    let path = dir.join(format!("grid{n}.stl"));
    if path.is_file() {
        return Some(path);
    }
    let mesh = grid_cube_mesh(n, n as f64);
    std::fs::write(&path, fettle_io::stl::write_binary(&mesh)).ok()?;
    Some(path)
}

pub(crate) fn f6_bumpy_fixture(dir: &Path, n: usize) -> Option<PathBuf> {
    let path = dir.join(format!("bumpy{n}.stl"));
    if path.is_file() {
        return Some(path);
    }
    let mut mesh = grid_cube_mesh(n, n as f64);
    for p in &mut mesh.positions {
        let s = 1.0 + 0.03 * ((p.x * 0.23).sin() + (p.y * 0.19).cos() + (p.z * 0.29).sin()) / 3.0;
        p.x *= s;
        p.y *= s;
        p.z *= s;
    }
    std::fs::write(&path, fettle_io::stl::write_binary(&mesh)).ok()?;
    Some(path)
}

pub(crate) fn f6_import_fixture_path(dir: &Path, path: &Path, want: usize) -> Option<(AppHarness, usize, f64, usize, bool)> {
    let mut h = f6_make_harness(Some(path.to_path_buf()), dir.join("settings.json"));
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let clicked = if let Some(nd) = enabled_node(&h, "Import") { nd.click(); true } else { false };
    let t0 = Instant::now();
    let mut steps = 0usize;
    let mut saw_busy = false;
    while t0.elapsed().as_secs_f64() < 60.0 {
        h.step();
        steps += 1;
        if h.state().is_busy() || has_label_contains(&h, "Importing…") { saw_busy = true; }
        if h.state().scene().objects.len() == 1 && !h.state().is_busy() && !has_label_contains(&h, "Importing…") {
            break;
        }
    }
    h.run();
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let tris = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    if !clicked || tris != want { return None; }
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) { nd.click(); h.run(); }
        }
    }
    Some((h, tris, ms, steps, saw_busy))
}

fn f6_import_grid(dir: &Path, n: usize) -> Option<(AppHarness, usize, f64, usize, bool)> {
    let path = f6_grid_fixture(dir, n)?;
    let want = 12 * n * n;
    f6_import_fixture_path(dir, &path, want)
}

pub(crate) fn f6_open_simplify(h: &mut AppHarness) -> bool {
    if !has_label(h, "Modify") { return false; }
    h.get_by_label("Modify").click();
    h.run();
    let c = if let Some(n) = enabled_node(h, "Simplify…") { n.click(); h.run(); true } else { false };
    c && matches!(h.state().dialog, Some(Dialog::Simplify(_)))
}

pub(crate) fn f6_scene_tris(h: &AppHarness) -> usize {
    h.state().scene().objects.iter().map(|o| o.mesh.tris.len()).sum()
}

pub(crate) fn f6_diag_json(d: &fettle_geom::Diagnostics) -> Value {
    json!({
        "triangles": d.triangles,
        "boundary_edges": d.boundary_edges,
        "non_manifold_edges": d.non_manifold_edges,
        "non_manifold_vertices": d.non_manifold_vertices,
        "inconsistent_edges": d.inconsistent_edges,
        "degenerate_triangles": d.degenerate_triangles,
        "duplicate_faces": d.duplicate_faces,
        "shells": d.shells,
        "inverted_shells": d.inverted_shells,
        "volume": d.volume,
        "strict_watertight": strict_watertight(d),
        "diagnostics_watertight": d.watertight
    })
}

pub(crate) fn f6_mesh_diag(mesh: &fettle_geom::Mesh) -> (fettle_geom::Diagnostics, bool, f64) {
    let d = fettle_geom::diagnose(mesh);
    let wt = strict_watertight(&d);
    let vol = mesh.signed_volume();
    (d, wt, vol)
}

struct OpRun {
    dispatch_ms: f64,
    dialog_closed: bool,
    busy_first: Option<String>,
    busy_regex_seen: bool,
    cancel_unavailable_seen: bool,
    cancel_operation_seen: bool,
    steps_during: usize,
    max_step_ms: f64,
    wall_s: f64,
    status: String,
    tris_before: usize,
    tris_after: usize,
    undo_before: usize,
    undo_after: usize,
    digest_before: String,
    digest_after: String,
    elapsed_samples: Vec<String>,
}

fn f6_run_op_after_dispatch(h: &mut AppHarness, label: &str, tris_before: usize, undo_before: usize, digest_before: String) -> OpRun {
    let t0 = Instant::now();
    let busy_first = h.state().async_progress();
    let dialog_closed = matches!(h.state().dialog, None);
    let mut busy_regex_seen = false;
    let mut cancel_unavailable_seen = false;
    let mut cancel_operation_seen = false;
    let mut steps = 0usize;
    let mut max_step_ms: f64 = 0.0;
    let mut samples: Vec<String> = Vec::new();
    let mut last_progress: Option<String> = None;
    let t_wait = Instant::now();
    while t_wait.elapsed().as_secs_f64() < 1250.0 {
        let ts = Instant::now();
        h.step();
        let step_ms = ts.elapsed().as_secs_f64() * 1000.0;
        if step_ms > max_step_ms { max_step_ms = step_ms; }
        steps += 1;
        if let Some(p) = h.state().async_progress() {
            if f6_busy_matches(&p, label) { busy_regex_seen = true; }
            if last_progress.as_deref() != Some(p.as_str()) {
                samples.push(p.clone());
                last_progress = Some(p);
            }
            if has_label(h, "Cancel unavailable") { cancel_unavailable_seen = true; }
            if has_label(h, "Cancel operation") { cancel_operation_seen = true; }
            std::thread::sleep(Duration::from_millis(2));
        }
        if !h.state().is_busy() && !has_label_contains(h, &format!("{label}…")) {
            break;
        }
    }
    h.run();
    let wall_s = t_wait.elapsed().as_secs_f64();
    let dispatch_ms = t0.elapsed().as_secs_f64() * 1000.0;
    OpRun {
        dispatch_ms,
        dialog_closed,
        busy_first,
        busy_regex_seen,
        cancel_unavailable_seen,
        cancel_operation_seen,
        steps_during: steps,
        max_step_ms,
        wall_s,
        status: h.state().status_message().to_string(),
        tris_before,
        tris_after: f6_scene_tris(h),
        undo_before,
        undo_after: h.state().engine().undo_depth(),
        digest_before,
        digest_after: h.state().scene_digest(),
        elapsed_samples: samples,
    }
}

pub fn async_simplify(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "async_simplify");
    let n = 100usize; // 120,000 tris (>50k) bumpy (non-planar) grid so ratio decimation is meaningful
    let want_tris = 12 * n * n;
    let Some(bpath) = f6_bumpy_fixture(&dir, n) else {
        chk(r, "f6_simplify_fixture_imported", false, Some(json!({"n": n, "expected_tris": want_tris})));
        return;
    };
    let Some((mut h, tris_before, import_ms, import_steps, imp_busy)) = f6_import_fixture_path(&dir, &bpath, want_tris) else {
        chk(r, "f6_simplify_fixture_imported", false, Some(json!({"n": n, "expected_tris": want_tris})));
        return;
    };
    chk(r, "f6_simplify_fixture_imported_120k_tris",
        tris_before == 120_000 && h.state().scene().objects.len() == 1,
        Some(json!({"tris": tris_before, "import_ms": import_ms, "import_steps": import_steps, "import_busy": imp_busy})));

    let digest_before = h.state().scene_digest();
    let undo_before = h.state().engine().undo_depth();
    let opened = f6_open_simplify(&mut h);
    let ratio_default_ok = has_label_contains(&h, "Ratio (%)");
    chk(r, "f6_simplify_dialog_opens_default_ratio_50",
        opened && ratio_default_ok,
        Some(json!({"opened": opened, "ratio_label_present": ratio_default_ok, "dialog": format!("{:?}", h.state().dialog)})));
    if !opened { return; }

    // Dispatch: click Simplify and take one step; measure step wall time (must not block).
    let t_click = Instant::now();
    let clicked = if let Some(nd) = enabled_node(&h, "Simplify") { nd.click(); true } else { false };
    h.step();
    let click_step_ms = t_click.elapsed().as_secs_f64() * 1000.0;

    let op = f6_run_op_after_dispatch(&mut h, "Simplifying", tris_before, undo_before, digest_before.clone());
    chk(r, "f6_simplify_dispatches_async_dialog_closes_immediately",
        clicked && click_step_ms < 500.0 && op.dialog_closed && op.busy_first.is_some(),
        Some(json!({"clicked": clicked, "click_step_ms": click_step_ms, "dialog_closed": op.dialog_closed,
                    "busy_first": op.busy_first, "busy_after": op.status.clone()})));

    // UX §14 / check 63: before the first progress tick the elapsed-only
    // fallback `Simplifying… {t:.1} s` is explicitly allowed transiently;
    // every percent-bearing busy string must match the §14 format and
    // percents must be monotonic non-decreasing.
    let first_pct_idx = op.elapsed_samples.iter().position(|s| f6_simplify_busy_matches(s));
    let all_after_pct = first_pct_idx.map(|i| op.elapsed_samples[i..].iter().all(|s| f6_simplify_busy_matches(s))).unwrap_or(false);
    let prefix_fallback = first_pct_idx.map(|i| op.elapsed_samples[..i].iter().all(|s| f6_plain_busy_matches(s, "Simplifying"))).unwrap_or(false);
    let busy_ok = op.busy_regex_seen && first_pct_idx.is_some() && all_after_pct && prefix_fallback && !op.elapsed_samples.is_empty();
    let mut pcts: Vec<u32> = Vec::new();
    for smp in &op.elapsed_samples {
        if let Some(rest) = smp.strip_prefix("Simplifying… ") {
            if let Some(p) = rest.split('%').next().and_then(|x| x.parse::<u32>().ok()) { pcts.push(p); }
        }
    }
    let monotonic = pcts.windows(2).all(|w| w[1] >= w[0]);
    chk(r, "f6_simplify_busy_text_exact_regex_percent_timer",
        busy_ok && monotonic,
        Some(json!({"busy_first": op.busy_first, "busy_samples": op.elapsed_samples,
                    "first_percent_sample_index": first_pct_idx, "prefix_elapsed_fallback_allowed": true,
                    "pct_samples": pcts, "percent_monotonic_non_decreasing": monotonic,
                    "format": "^Simplifying… \\d+% · \\d+\\.\\d s$ (transient fallback ^Simplifying… \\d+\\.\\d s$ before first tick per UX §14)"})));

    chk(r, "f6_simplify_ui_steps_during_op_no_stall",
        op.steps_during >= 2 && op.max_step_ms < 500.0,
        Some(json!({"steps_during": op.steps_during, "max_step_ms": op.max_step_ms,
                    "wall_s": op.wall_s, "dispatch_wait_ms": op.dispatch_ms})));

    let status_ok = op.status.starts_with("Simplified \"") && op.status.contains(" → ")
        && op.status.contains(" tris (") && op.status.contains("volume change ");
    let small_diag = h.state().scene().objects.first().map(|o| f6_mesh_diag(&o.mesh));
    let small_diag_json = small_diag.as_ref().map(|(d, _, _)| f6_diag_json(d)).unwrap_or(Value::Null);
    let small_strict = small_diag.as_ref().map(|(_, w, _)| *w).unwrap_or(false);
    let saved = dir.join("result.stl");
    let saved_ok = if let Some(o) = h.state().scene().objects.first() {
        std::fs::write(&saved, fettle_io::stl::write_binary(&o.mesh)).is_ok()
    } else { false };
    let cm = if saved_ok { f7_check_mesh(&saved) } else { None };
    let cm_wt = cm.as_ref().and_then(|v| v.get("watertight")).and_then(|v| v.as_bool()).unwrap_or(false);
    let cm_clean = cm.as_ref().map(|v| {
        ["boundary_edges", "non_manifold_edges", "non_manifold_vertices",
         "orientation_inconsistent_edges", "degenerate_triangles", "non_finite_triangles"]
            .iter().all(|k| v.get(*k).and_then(|x| x.as_i64()) == Some(0))
            && v.get("duplicate_faces").and_then(|x| x.as_i64()) == Some(0)
    }).unwrap_or(false);
    let cm_tris = cm.as_ref().and_then(|v| v.get("triangles")).and_then(|x| x.as_u64()).unwrap_or(0) as usize;
    let ratio_ok = op.tris_after > 0 && op.tris_after < op.tris_before
        && (op.tris_after as f64 - op.tris_before as f64 * 0.5).abs() <= (op.tris_before as f64 * 0.05).max(32.0)
        && op.digest_after != op.digest_before;
    chk(r, "f6_simplify_result_status_and_ratio_triangle_count",
        status_ok && ratio_ok && small_strict && cm_wt && cm_clean && cm_tris == op.tris_after,
        Some(json!({"status": op.status, "tris_before": op.tris_before, "tris_after": op.tris_after,
                    "ratio_actual": if op.tris_before > 0 { op.tris_after as f64 / op.tris_before as f64 } else { 0.0 },
                    "digest_changed": op.digest_after != op.digest_before,
                    "result_diag": small_diag_json,
                    "saved_output": saved.to_string_lossy(),
                    "check_mesh": cm})));

    let undo_plus_one = op.undo_after == op.undo_before + 1;
    chk(r, "f6_simplify_cancel_operation_wired_no_unavailable",
        op.cancel_operation_seen && !op.cancel_unavailable_seen,
        Some(json!({"cancel_unavailable_seen": op.cancel_unavailable_seen,
                    "cancel_operation_seen": op.cancel_operation_seen,
                    "note": "Phase 3.7 R2: Simplify busy state shows wired Cancel operation button; no Cancel unavailable label"})));

    // One Ctrl+Z restores the pre-simplify mesh/digest/tri count.
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    let tris_after_undo = f6_scene_tris(&h);
    let digest_after_undo = h.state().scene_digest();
    chk(r, "f6_simplify_one_undo_restores_presimplify",
        undo_plus_one && tris_after_undo == tris_before && digest_after_undo == digest_before,
        Some(json!({"undo_before": op.undo_before, "undo_after": op.undo_after,
                    "tris_after_undo": tris_after_undo, "tris_before": tris_before,
                    "digest_restored": digest_after_undo == digest_before,
                    "tris_after_simplify": op.tris_after, "tris_final_after_undo": tris_after_undo})));

    r.data = json!({
        "grid_n": n, "import_ms": import_ms, "import_steps": import_steps,
        "click_step_ms": click_step_ms, "dispatch_ms": op.dispatch_ms,
        "steps_during": op.steps_during, "max_step_ms": op.max_step_ms, "wall_s": op.wall_s,
        "busy_first": op.busy_first, "busy_samples": op.elapsed_samples,
        "status": op.status, "tris_before": op.tris_before, "tris_after": op.tris_after,
        "undo_before": op.undo_before, "undo_after": op.undo_after,
        "tris_after_undo": tris_after_undo
    });
}

/// Large-mesh async Simplify (D-F8-5): generated 172,800-tri watertight grid
/// cube (no scratch fixture needed), 50% simplify via the real UI.
pub fn owlbear_simplify_async(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "owlbear_simplify");
    let owl = dir.join("large_simplify.stl");
    let want = 12 * 120 * 120usize;
    if !owl.is_file() {
        let mesh = grid_cube_mesh(120, 32.0);
        std::fs::write(&owl, fettle_io::stl::write_binary(&mesh)).expect("write simplify fixture");
    }
    chk(r, "f6_large_simplify_fixture_present", owl.is_file(), Some(json!({"path": owl})));
    let bytes = std::fs::metadata(&owl).map(|m| m.len()).unwrap_or(0);
    let mut h = f6_make_harness(Some(owl), dir.join("settings.json"));
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let clicked = if let Some(nd) = enabled_node(&h, "Import") { nd.click(); true } else { false };
    let t_imp = Instant::now();
    let mut imp_steps = 0usize;
    let mut imp_busy = false;
    while t_imp.elapsed().as_secs_f64() < 120.0 {
        h.step();
        imp_steps += 1;
        if h.state().is_busy() || has_label_contains(&h, "Importing…") { imp_busy = true; }
        if h.state().scene().objects.len() == 1 && !h.state().is_busy() && !has_label_contains(&h, "Importing…") {
            break;
        }
    }
    h.run();
    let import_s = t_imp.elapsed().as_secs_f64();
    let tris_before = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    chk(r, "f6_large_simplify_imported_tris",
        clicked && tris_before == want && h.state().scene().objects.len() == 1,
        Some(json!({"tris": tris_before, "expected": want, "bytes": bytes,
                    "import_s": import_s, "import_steps": imp_steps, "import_busy": imp_busy})));
    if tris_before != want { return; }
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) { nd.click(); h.run(); }
        }
    }
    let digest_before = h.state().scene_digest();
    let undo_before = h.state().engine().undo_depth();
    let (diag_before, wt_before, volume_before) = h.state().scene().objects.first().map(|o| f6_mesh_diag(&o.mesh)).unwrap_or_else(|| (fettle_geom::diagnose(&fettle_geom::Mesh::default()), false, 0.0));
    let opened = f6_open_simplify(&mut h);
    if !opened {
        chk(r, "f6_large_simplify_dialog_opens", false, Some(json!(format!("{:?}", h.state().dialog))));
        return;
    }
    // Default ratio 50% as in UX walkthrough.
    let t_click = Instant::now();
    let clicked_s = if let Some(nd) = enabled_node(&h, "Simplify") { nd.click(); true } else { false };
    h.step();
    let click_step_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    let op = f6_run_op_after_dispatch(&mut h, "Simplifying", tris_before, undo_before, digest_before.clone());

    let obj = h.state().scene().objects.first();
    let (diag_after, watertight, volume_after) = obj.map(|o| f6_mesh_diag(&o.mesh)).unwrap_or_else(|| (fettle_geom::diagnose(&fettle_geom::Mesh::default()), false, 0.0));
    let vol_change_pct = if volume_before.abs() > 0.0 { ((volume_after - volume_before).abs() / volume_before.abs()) * 100.0 } else { 999.0 };
    let success = op.status.starts_with("Simplified \"") && op.status.contains(" → ")
        && op.status.contains(" tris (") && op.status.contains("volume change ");
    let honest_fail = op.status.contains("Could not simplify:") || op.status.contains("not watertight") || op.status.contains("volume change");
    let fail_unchanged = op.tris_after == op.tris_before && op.digest_after == digest_before && op.undo_after == undo_before;
    let success_ok = success && op.tris_after > 0 && op.tris_after < op.tris_before
        && (op.tris_after as f64 - op.tris_before as f64 * 0.5).abs() <= op.tris_before as f64 * 0.05
        && watertight && vol_change_pct <= 1.0 && op.undo_after == op.undo_before + 1;
    let fail_ok = honest_fail && fail_unchanged && !success;
    chk(r, "f6_large_simplify_async_responsive_correct",
        clicked_s && click_step_ms < 500.0 && op.dialog_closed
            && op.busy_regex_seen
            && op.elapsed_samples.iter().any(|s| f6_busy_matches(s, "Simplifying"))
            && op.steps_during >= 2 && op.max_step_ms < 500.0
            && (success_ok || fail_ok),
        Some(json!({"outcome": if success { "success" } else if honest_fail { "honest_failure" } else { "unexpected" },
                    "click_step_ms": click_step_ms, "dispatch_ms": op.dispatch_ms,
                    "busy_first": op.busy_first, "busy_samples": op.elapsed_samples,
                    "steps_during": op.steps_during, "max_step_ms": op.max_step_ms,
                    "wall_s": op.wall_s, "status": op.status,
                    "tris_before": op.tris_before, "tris_after": op.tris_after,
                    "ratio_actual": op.tris_after as f64 / op.tris_before as f64,
                    "strict_watertight_before": wt_before, "diag_before": f6_diag_json(&diag_before),
                    "strict_watertight_after": watertight, "diag_after": f6_diag_json(&diag_after),
                    "volume_before_mm3": volume_before, "volume_after_mm3": volume_after,
                    "volume_change_pct_independent": vol_change_pct,
                    "success_ok": success_ok, "honest_fail_ok": fail_ok,
                    "cancel_unavailable_seen": op.cancel_unavailable_seen,
                    "cancel_operation_seen": op.cancel_operation_seen,
                    "undo_before": op.undo_before, "undo_after": op.undo_after})));
    // Only a successful simplify creates an undo entry to test; an honest
    // failure must add no undo entry and must not have altered the scene.
    let undo_ok;
    let tris_undo;
    if success {
        h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        h.run();
        tris_undo = f6_scene_tris(&h);
        undo_ok = op.undo_after == op.undo_before + 1 && tris_undo == tris_before
            && h.state().scene_digest() == digest_before;
    } else {
        tris_undo = f6_scene_tris(&h);
        undo_ok = op.undo_after == op.undo_before && tris_undo == tris_before
            && h.state().scene_digest() == digest_before;
    }
    chk(r, "f6_large_simplify_one_undo_restores_tris",
        undo_ok,
        Some(json!({"outcome": if success { "success" } else { "honest_failure" },
                    "undo_before": op.undo_before, "undo_after": op.undo_after,
                    "tris_after_undo": tris_undo, "tris_before": tris_before,
                    "digest_restored": h.state().scene_digest() == digest_before})));
    r.data = json!({
        "owlbear_bytes": bytes, "import_s": import_s, "click_step_ms": click_step_ms,
        "steps_during": op.steps_during, "max_step_ms": op.max_step_ms, "wall_s": op.wall_s,
        "busy_first": op.busy_first, "busy_samples": op.elapsed_samples,
        "status": op.status, "tris_before": op.tris_before, "tris_after": op.tris_after,
        "watertight": watertight, "volume_mm3": volume_after,
        "diag_after": f6_diag_json(&diag_after), "volume_change_pct_independent": vol_change_pct,
        "cancel_unavailable_seen": op.cancel_unavailable_seen,
        "cancel_operation_seen": op.cancel_operation_seen,
        "undo_before": op.undo_before, "undo_after": op.undo_after
    });
}

// ---------------------------------------------------------------------------
// Other audited ops routed async (>50k): Hollow, Cut, Emboss (independent).
// ---------------------------------------------------------------------------

pub(crate) fn f6_open_dialog_via_menu(h: &mut AppHarness, item: &str, expect: &str) -> bool {
    if !has_label(h, "Modify") { return false; }
    h.get_by_label("Modify").click();
    h.run();
    let c = if let Some(n) = enabled_node(h, item) { n.click(); h.run(); true } else { false };
    c && has_label_contains(h, expect)
}

pub fn async_modify_ops(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "async_modify_ops");
    // Use a 52k-tri grid (n=66 -> 12*66^2=52,272 > 50,000) so destructive kernel ops
    // finish promptly while still crossing the async threshold.
    let n = 66usize;
    let Some((mut hc, tris_before, _, _, _)) = f6_import_grid(&dir, n) else {
        chk(r, "f6_ops_fixture_imported", false, Some(json!({"n": n, "expected_tris": 12 * n * n})));
        return;
    };
    // Cut: default plane Z position centre -> should split box; async.
    let opened_cut = f6_open_dialog_via_menu(&mut hc, "Cut…", "Cut");
    if opened_cut {
        let d0 = hc.state().scene_digest();
        let u0 = hc.state().engine().undo_depth();
        let clicked = if let Some(nd) = enabled_node(&hc, "Cut") { nd.click(); true } else { false };
        let t0 = Instant::now();
        hc.step();
        let click_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let op = f6_run_op_after_dispatch(&mut hc, "Cutting", tris_before, u0, d0.clone());
        chk(r, "f6_cut_async_dispatch_busy_result",
            opened_cut && clicked && click_ms < 500.0 && op.dialog_closed && op.busy_regex_seen
                && op.cancel_unavailable_seen && !op.cancel_operation_seen
                && op.steps_during >= 1 && op.max_step_ms < 500.0
                && op.status.starts_with("Cut:") && op.status.contains(" tris, "),
            Some(json!({"click_ms": click_ms, "dialog_closed": op.dialog_closed, "busy_first": op.busy_first,
                        "busy_samples": op.elapsed_samples, "steps_during": op.steps_during,
                        "max_step_ms": op.max_step_ms, "status": op.status,
                        "tris_before": op.tris_before, "tris_after": op.tris_after,
                        "cancel_unavailable": op.cancel_unavailable_seen,
                        "cancel_operation": op.cancel_operation_seen})));
    } else {
        chk(r, "f6_cut_async_dispatch_busy_result", false, Some(json!("Cut dialog not opened")));
    }
    drop(hc);

    // Hollow: default wall thickness 2 mm on fresh 52k grid; async.
    let Some((mut hh, tris_before_h, _, _, _)) = f6_import_grid(&dir, n) else { return; };
    let opened_hollow = f6_open_dialog_via_menu(&mut hh, "Hollow…", "Hollow");
    if opened_hollow {
        let d0 = hh.state().scene_digest();
        let u0 = hh.state().engine().undo_depth();
        let clicked = if let Some(nd) = enabled_node(&hh, "Hollow") { nd.click(); true } else { false };
        let t0 = Instant::now();
        hh.step();
        let click_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let op = f6_run_op_after_dispatch(&mut hh, "Hollowing", tris_before_h, u0, d0.clone());
        chk(r, "f6_hollow_async_dispatch_busy_result",
            opened_hollow && clicked && click_ms < 500.0 && op.dialog_closed && op.busy_regex_seen
                && op.cancel_unavailable_seen && !op.cancel_operation_seen
                && op.steps_during >= 1 && op.max_step_ms < 500.0
                && (op.status.starts_with("Hollowed ") || op.status.contains("Hollow")),
            Some(json!({"click_ms": click_ms, "dialog_closed": op.dialog_closed, "busy_first": op.busy_first,
                        "busy_samples": op.elapsed_samples, "steps_during": op.steps_during,
                        "max_step_ms": op.max_step_ms, "status": op.status,
                        "tris_before": op.tris_before, "tris_after": op.tris_after,
                        "cancel_unavailable": op.cancel_unavailable_seen,
                        "cancel_operation": op.cancel_operation_seen})));
    } else {
        chk(r, "f6_hollow_async_dispatch_busy_result", false, Some(json!("Hollow dialog not opened")));
    }
    drop(hh);
    r.data = json!({"n": n, "tris": tris_before});
}

// ---------------------------------------------------------------------------
// G3 closures: Emboss, Image to Lithophane, Settle (>50k async path).
// ---------------------------------------------------------------------------

fn f6_crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn f6_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_in = Vec::with_capacity(4 + data.len());
    crc_in.extend_from_slice(kind);
    crc_in.extend_from_slice(data);
    out.extend_from_slice(&f6_crc32(&crc_in).to_be_bytes());
}

pub(crate) fn f6_write_gray_png(path: &Path, w: u32, h: u32) -> bool {
    let mut raw = Vec::new();
    for y in 0..h {
        raw.push(0u8); // filter none
        for x in 0..w {
            raw.push(((x * 255 / (w.max(2) - 1)) + (y * 40)) as u8);
        }
    }
    let mut z = vec![0x78, 0x01, 0x01];
    let len = raw.len() as u16;
    z.extend_from_slice(&len.to_le_bytes());
    z.extend_from_slice(&(!len).to_le_bytes());
    z.extend_from_slice(&raw);
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in &raw {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 0, 0, 0, 0]);
    f6_png_chunk(&mut png, b"IHDR", &ihdr);
    f6_png_chunk(&mut png, b"IDAT", &z);
    f6_png_chunk(&mut png, b"IEND", &[]);
    std::fs::write(path, png).is_ok()
}

pub fn async_emboss(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "g3_emboss");
    let n = 71usize; // 60,492 tris > 50k
    let Some((mut h, tris_before, _, _, _)) = f6_import_grid(&dir, n) else {
        chk(r, "f6_emboss_fixture_imported", false, Some(json!({"n": n, "expected": 12 * n * n})));
        return;
    };
    let opened = f6_open_dialog_via_menu(&mut h, "Emboss…", "Emboss");
    let text_ok = opened && fill_field(&mut h, "Text", "Fettle");
    let d0 = h.state().scene_digest();
    let u0 = h.state().engine().undo_depth();
    let t_click = Instant::now();
    let clicked = if let Some(nd) = enabled_node(&h, "Apply") { nd.click(); true } else { false };
    h.step();
    let click_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    if !(opened && clicked) {
        chk(r, "f6_emboss_async_dispatch_busy_result", false,
            Some(json!({"opened": opened, "text_set": text_ok, "clicked": clicked, "dialog": format!("{:?}", h.state().dialog)})));
        return;
    }
    let op = f6_run_op_after_dispatch(&mut h, "Embossing", tris_before, u0, d0.clone());
    let status_ok = op.status.starts_with("Embossed \"Fettle\" on ") && op.status.contains("raised 1 mm, 6 glyphs.");
    chk(r, "f6_emboss_async_dispatch_busy_result",
        opened && text_ok && clicked && click_ms < 500.0 && op.dialog_closed && op.busy_regex_seen
            && op.cancel_unavailable_seen && !op.cancel_operation_seen
            && op.steps_during >= 1 && op.max_step_ms < 500.0
            && status_ok && op.tris_after > op.tris_before,
        Some(json!({"click_ms": click_ms, "dialog_closed": op.dialog_closed, "busy_first": op.busy_first,
                    "busy_samples": op.elapsed_samples, "steps_during": op.steps_during,
                    "max_step_ms": op.max_step_ms, "wall_s": op.wall_s, "status": op.status,
                    "tris_before": op.tris_before, "tris_after": op.tris_after,
                    "cancel_unavailable": op.cancel_unavailable_seen,
                    "cancel_operation": op.cancel_operation_seen})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    chk(r, "f6_emboss_one_undo_restores",
        op.undo_after == op.undo_before + 1 && f6_scene_tris(&h) == tris_before
            && h.state().scene_digest() == d0,
        Some(json!({"undo_before": op.undo_before, "undo_after": op.undo_after,
                    "tris_after_undo": f6_scene_tris(&h), "tris_before": tris_before})));
    r.data = json!({"status": op.status, "wall_s": op.wall_s, "steps_during": op.steps_during,
                    "busy_samples": op.elapsed_samples, "tris_before": op.tris_before, "tris_after": op.tris_after});
}

pub fn async_lithophane(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "g3_lithophane");
    let png = dir.join("quad.png");
    let png_ok = f6_write_gray_png(&png, 8, 8);
    let mut h = f6_make_harness(None, dir.join("settings.json"));
    h.run();
    let opened = f6_open_dialog_via_menu(&mut h, "Image to Lithophane…", "Image to Lithophane");
    let dialog_ok = matches!(h.state().dialog, Some(Dialog::Lithophane(_)));
    let path_s = png.to_string_lossy().into_owned();
    let img_set = fill_field(&mut h, "Image file", &path_s);
    let res_set = fill_field(&mut h, "Resolution (mm)", "0.25");
    let u0 = h.state().engine().undo_depth();
    let d0 = h.state().scene_digest();
    let t_click = Instant::now();
    let clicked = if let Some(nd) = enabled_node(&h, "Create") { nd.click(); true } else { false };
    h.step();
    let click_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    if !(opened && dialog_ok && img_set && res_set && clicked) {
        chk(r, "f6_lithophane_async_dispatch_busy_result", false,
            Some(json!({"png_ok": png_ok, "opened": opened, "dialog_ok": dialog_ok, "img_set": img_set,
                        "res_set": res_set, "clicked": clicked, "dialog": format!("{:?}", h.state().dialog),
                        "status": h.state().status_message()})));
        return;
    }
    let op = f6_run_op_after_dispatch(&mut h, "Creating lithophane", 0, u0, d0.clone());
    let objs = h.state().scene().objects.len();
    let status_ok = op.status.starts_with("Lithophane \"") && op.status.contains("from ");
    chk(r, "f6_lithophane_async_dispatch_busy_result",
        clicked && click_ms < 500.0 && op.dialog_closed && op.busy_regex_seen
            && op.cancel_unavailable_seen && !op.cancel_operation_seen
            && op.steps_during >= 1 && op.max_step_ms < 500.0
            && status_ok && objs == 1 && op.tris_after > 50_000,
        Some(json!({"png_ok": png_ok, "click_ms": click_ms, "dialog_closed": op.dialog_closed,
                    "busy_first": op.busy_first, "busy_samples": op.elapsed_samples,
                    "steps_during": op.steps_during, "max_step_ms": op.max_step_ms,
                    "wall_s": op.wall_s, "status": op.status, "objects": objs,
                    "tris_after": op.tris_after,
                    "cancel_unavailable": op.cancel_unavailable_seen,
                    "cancel_operation": op.cancel_operation_seen})));
    let tris_created = f6_scene_tris(&h);
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    chk(r, "f6_lithophane_one_undo_restores_empty_scene",
        op.undo_after == op.undo_before + 1 && h.state().scene().objects.is_empty()
            && h.state().scene_digest() == d0,
        Some(json!({"undo_before": op.undo_before, "undo_after": op.undo_after,
                    "objects_after_undo": h.state().scene().objects.len(), "tris_created": tris_created})));
    r.data = json!({"status": op.status, "wall_s": op.wall_s, "steps_during": op.steps_during,
                    "busy_samples": op.elapsed_samples, "tris_created": tris_created});
}

pub fn async_settle(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "g3_settle");
    let n = 100usize; // 120,000 tris flat-bottomed grid
    let Some((mut h, tris_before, _, _, _)) = f6_import_grid(&dir, n) else {
        chk(r, "f6_settle_fixture_imported", false, Some(json!({"n": n, "expected": 12 * n * n})));
        return;
    };
    let d0 = h.state().scene_digest();
    let u0 = h.state().engine().undo_depth();
    let menu_opened = has_label(&h, "Modify");
    let t_click = Instant::now();
    let mut clicked = false;
    if menu_opened {
        h.get_by_label("Modify").click();
        h.run();
        if let Some(nd) = enabled_node(&h, "Settle") {
            nd.click();
            h.run();
            if let Some(auto) = enabled_node(&h, "Auto") {
                auto.click();
                clicked = true;
            }
        }
    }
    h.step();
    let click_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    if !clicked {
        chk(r, "f6_settle_async_dispatch_busy_result", false,
            Some(json!({"menu_opened": menu_opened, "clicked": clicked, "status": h.state().status_message()})));
        return;
    }
    let op = f6_run_op_after_dispatch(&mut h, "Settling", tris_before, u0, d0.clone());
    let status_ok = op.status.starts_with("Settled \"") && op.status.contains("grounded at z = 0.");
    chk(r, "f6_settle_async_dispatch_busy_result",
        clicked && click_ms < 500.0 && op.dialog_closed && op.busy_regex_seen
            && op.cancel_unavailable_seen && !op.cancel_operation_seen
            && op.steps_during >= 1 && op.max_step_ms < 500.0
            && status_ok && op.undo_after == op.undo_before + 1,
        Some(json!({"click_ms": click_ms, "dialog_closed": op.dialog_closed, "busy_first": op.busy_first,
                    "busy_samples": op.elapsed_samples, "steps_during": op.steps_during,
                    "max_step_ms": op.max_step_ms, "wall_s": op.wall_s, "status": op.status,
                    "undo_before": op.undo_before, "undo_after": op.undo_after,
                    "cancel_unavailable": op.cancel_unavailable_seen,
                    "cancel_operation": op.cancel_operation_seen})));
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    chk(r, "f6_settle_one_undo_restores",
        h.state().scene_digest() == d0 && f6_scene_tris(&h) == tris_before,
        Some(json!({"digest_restored": h.state().scene_digest() == d0, "tris_after_undo": f6_scene_tris(&h)})));
    r.data = json!({"status": op.status, "wall_s": op.wall_s, "steps_during": op.steps_during,
                    "busy_samples": op.elapsed_samples});
}

// ---------------------------------------------------------------------------
// Guard non-regression: raw owlbear rejected; small sync simplify watertight.
// ---------------------------------------------------------------------------

fn f6_open_import_dialog(h: &mut AppHarness) -> bool {
    if !has_label(h, "Import") { return false; }
    h.get_by_label("Import").click();
    h.run();
    let ok = if let Some(nd) = enabled_node(h, "Import") { nd.click(); true } else { false };
    h.run();
    ok
}

pub fn simplify_guard_checks(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "simplify_guard_checks");

    // 1. Raw non-watertight large mesh (generated 76,798 tris > 50k) must still
    //    be rejected up front by the async simplify guard (D-F8-5).
    let raw = dir.join("large_open_guard.stl");
    let want_raw = 12 * 80 * 80usize - 2;
    if !raw.is_file() {
        let mut mesh = grid_cube_mesh(80, 32.0);
        let keep = mesh.tris.len() - 2;
        mesh.tris.truncate(keep);
        std::fs::write(&raw, fettle_io::stl::write_binary(&mesh)).expect("write guard fixture");
    }
    if !raw.is_file() {
        chk(r, "f6_guard_raw_open_fixture_present", false, Some(json!({"path": raw})));
    } else {
        chk(r, "f6_guard_raw_open_fixture_present", true, Some(json!({"path": raw, "expected_tris": want_raw})));
        let mut h = f6_make_harness(Some(raw), dir.join("raw_settings.json"));
        h.run();
        let clicked_imp = f6_open_import_dialog(&mut h);
        let t_imp = Instant::now();
        while t_imp.elapsed().as_secs_f64() < 120.0 {
            h.step();
            if h.state().scene().objects.len() == 1 && !h.state().is_busy()
                && !has_label_contains(&h, "Importing…") { break; }
        }
        h.run();
        let tris_before = f6_scene_tris(&h);
        if h.state().scene().selection.is_empty() {
            if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
                if let Some(nd) = enabled_node(&h, &name) { nd.click(); h.run(); }
            }
        }
        let d0 = h.state().scene_digest();
        let u0 = h.state().engine().undo_depth();
        let (_, wt_before, vol_before) = h.state().scene().objects.first().map(|o| f6_mesh_diag(&o.mesh))
            .unwrap_or_else(|| (fettle_geom::diagnose(&fettle_geom::Mesh::default()), false, 0.0));
        let opened = f6_open_simplify(&mut h);
        let t_click = Instant::now();
        let clicked = if let Some(nd) = enabled_node(&h, "Simplify") { nd.click(); true } else { false };
        h.step();
        let click_ms = t_click.elapsed().as_secs_f64() * 1000.0;
        let dialog_closed = matches!(h.state().dialog, None);
        let mut busy_seen = false;
        let mut cancel_unavail = false;
        let mut cancel_op = false;
        let t_wait = Instant::now();
        let mut steps = 0usize;
        while t_wait.elapsed().as_secs_f64() < 60.0 {
            h.step();
            steps += 1;
            if h.state().is_busy() {
                if let Some(p) = h.state().async_progress() {
                    if f6_busy_matches(&p, "Simplifying") { busy_seen = true; }
                }
                if has_label(&h, "Cancel unavailable") { cancel_unavail = true; }
                if has_label(&h, "Cancel operation") { cancel_op = true; }
                std::thread::sleep(Duration::from_millis(2));
            } else {
                break;
            }
        }
        h.run();
        let status = h.state().status_message().to_string();
        let expected = "Could not simplify: mesh is not watertight — run repair first.";
        let tris_after = f6_scene_tris(&h);
        let u_after = h.state().engine().undo_depth();
        chk(r, "f6_guard_raw_open_large_rejected_up_front",
            clicked_imp && opened && clicked && click_ms < 500.0 && dialog_closed
                && busy_seen && cancel_op && !cancel_unavail
                && status == expected && tris_after == tris_before && tris_before == want_raw
                && h.state().scene_digest() == d0 && u_after == u0 && !wt_before,
            Some(json!({"status": status, "expected": expected, "click_ms": click_ms,
                        "dialog_closed": dialog_closed, "busy_seen": busy_seen,
                        "steps_during": steps, "wall_s": t_wait.elapsed().as_secs_f64(),
                        "tris_before": tris_before, "tris_after": tris_after,
                        "digest_same": h.state().scene_digest() == d0,
                        "undo_before": u0, "undo_after": u_after,
                        "raw_strict_watertight_before": wt_before})));

        // 2. Small (<=50k) sync Simplify on icosphere (5120 tris): no busy, result, strict, undo.
        let mut ico = fettle_geom::shapes::icosphere(10.0, 4);
        ico = fettle_geom::weld_exact(&ico).0;
        let ico_tris = ico.tris.len();
        let ico_path = dir.join("small_ico.stl");
        std::fs::write(&ico_path, fettle_io::stl::write_binary(&ico)).unwrap();
        let Some((mut hs, tris_s, _, _, _)) = f6_import_fixture_path(&dir, &ico_path, ico_tris) else {
            chk(r, "f6_guard_small_sync_simplify_watertight_undo", false, Some(json!({"fixture": "small_ico.stl", "expected_tris": ico_tris})));
            return;
        };
        let (diag_s0, wt_s0, vol_s0) = hs.state().scene().objects.first().map(|o| f6_mesh_diag(&o.mesh))
            .unwrap_or_else(|| (fettle_geom::diagnose(&fettle_geom::Mesh::default()), false, 0.0));
        let ds0 = hs.state().scene_digest();
        let us0 = hs.state().engine().undo_depth();
        let sopened = f6_open_simplify(&mut hs);
        let ts_click = Instant::now();
        let sclick = if let Some(nd) = enabled_node(&hs, "Simplify") { nd.click(); true } else { false };
        hs.step();
        let sc_click_ms = ts_click.elapsed().as_secs_f64() * 1000.0;
        let busy_after_sync = hs.state().is_busy();
        let dlg_closed_sync = matches!(hs.state().dialog, None);
        let sstatus = hs.state().status_message().to_string();
        let (diag_s1, wt_s1, vol_s1) = hs.state().scene().objects.first().map(|o| f6_mesh_diag(&o.mesh))
            .unwrap_or_else(|| (fettle_geom::diagnose(&fettle_geom::Mesh::default()), false, 0.0));
        let tris_s1 = f6_scene_tris(&hs);
        let us1 = hs.state().engine().undo_depth();
        let vol_chg_s = if vol_s0.abs() > 0.0 { ((vol_s1 - vol_s0).abs() / vol_s0.abs()) * 100.0 } else { 999.0 };
        let sync_ok = sopened && sclick && !busy_after_sync && dlg_closed_sync && wt_s0 && wt_s1
            && sstatus.starts_with("Simplified \"small_ico\"") && sstatus.contains(" → ")
            && sstatus.contains(" tris (") && sstatus.contains("volume change ")
            && tris_s1 > 0 && tris_s1 < tris_s && ((tris_s1 as f64) - (tris_s as f64 * 0.5)).abs() <= (tris_s as f64 * 0.05).max(8.0)
            && vol_chg_s <= 1.0 && us1 == us0 + 1;
        chk(r, "f6_guard_small_sync_simplify_watertight_undo",
            sync_ok,
            Some(json!({"status": sstatus, "click_step_ms": sc_click_ms, "busy_after_sync": busy_after_sync,
                        "dialog_closed": dlg_closed_sync, "tris_before": tris_s, "tris_after": tris_s1,
                        "strict_before": wt_s0, "diag_before": f6_diag_json(&diag_s0),
                        "strict_after": wt_s1, "diag_after": f6_diag_json(&diag_s1),
                        "volume_before": vol_s0, "volume_after": vol_s1, "volume_change_pct": vol_chg_s,
                        "undo_before": us0, "undo_after": us1})));
        hs.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
        hs.run();
        chk(r, "f6_guard_small_sync_simplify_undo_restores",
            f6_scene_tris(&hs) == tris_s && hs.state().scene_digest() == ds0,
            Some(json!({"tris_after_undo": f6_scene_tris(&hs), "tris_before": tris_s,
                        "digest_restored": hs.state().scene_digest() == ds0})));
        r.data = json!({
            "raw_owl": {"status": status, "tris_before": tris_before, "undo_before": u0, "undo_after": u_after},
            "small_sync": {"file": ico_path, "status": sstatus, "tris_before": tris_s, "tris_after": tris_s1,
                           "strict_before": wt_s0, "strict_after": wt_s1,
                           "diag_before": f6_diag_json(&diag_s0), "diag_after": f6_diag_json(&diag_s1),
                           "volume_before": vol_s0, "volume_after": vol_s1, "volume_change_pct": vol_chg_s}
        });
    }
}
