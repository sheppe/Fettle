//! Phase 3.3 independent harness scenarios (drag perf / GPU transforms, Lock proportions).
//! Owned by @application-tester. W-A/W-B features are concurrent-engineer work; cases
//! fail gracefully (with explicit gating detail) until the features land.

use crate::adapter::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness as KHarness;
use fettle_app::{AppOptions, FettleApp};
use fettle_geom::{Mesh, Vec3};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

type AppHarness = KHarness<'static, FettleApp>;

fn chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f3_harness(open: Option<PathBuf>, settings: Option<PathBuf>) -> AppHarness {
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

fn f3_abs(out_dir: &Path, sub: &str) -> PathBuf {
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

fn f3_node_state(h: &AppHarness, label: &str) -> Option<bool> {
    let n = h.query_all_by_label(label).next()?;
    let a = n.accesskit_node();
    if let Some(s) = a.is_selected() {
        return Some(s);
    }
    let dbg = format!("{:?}", a.toggled());
    if dbg.contains("True") {
        Some(true)
    } else if dbg.contains("False") {
        Some(false)
    } else {
        None
    }
}

fn f3_node_disabled(h: &AppHarness, label: &str) -> Option<bool> {
    let n = h.query_all_by_label(label).next()?;
    Some(n.accesskit_node().is_disabled())
}

fn f3_node_rect(h: &AppHarness, label: &str) -> Option<egui::Rect> {
    h.query_all_by_label(label).next().map(|n| n.rect())
}

fn f3_click(h: &mut AppHarness, label: &str) -> bool {
    if let Some(n) = enabled_node(h, label) {
        n.click();
        h.run();
        true
    } else {
        false
    }
}

fn f3_vp_rect(h: &AppHarness) -> egui::Rect {
    h.get_by_label("Viewport").rect()
}

fn f3_cam_target(h: &AppHarness) -> [f32; 3] {
    h.state().camera.target
}

fn f3_handle_axis_start(h: &AppHarness, axis: [f32; 3]) -> Option<(egui::Pos2, egui::Vec2)> {
    let vr = f3_vp_rect(h);
    let cam = h.state().camera.clone();
    let sel = *h.state().scene().selection.first()?;
    let o = h.state().scene().object(sel)?.world_bbox().center();
    let o3 = [o.x as f32, o.y as f32, o.z as f32];
    let c = cam.project(vr, o3)?;
    let tip = cam.project(
        vr,
        [
            o3[0] + axis[0] * 10.0,
            o3[1] + axis[1] * 10.0,
            o3[2] + axis[2] * 10.0,
        ],
    )?;
    let dir = (tip - c).normalized();
    Some((c + dir * 48.0, dir))
}

fn f3_drag_handle_axis(h: &mut AppHarness, axis: [f32; 3], dx: f32) -> bool {
    let Some((start, dir)) = f3_handle_axis_start(h, axis) else {
        return false;
    };
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: start,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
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
        pos: end,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    true
}

fn f3_drag_center_horizontal(h: &mut AppHarness, dx: f32) -> bool {
    let vr = f3_vp_rect(h);
    let cam = h.state().camera.clone();
    let Some(sel) = h.state().scene().selection.first().copied() else {
        return false;
    };
    let Some(o) = h.state().scene().object(sel) else {
        return false;
    };
    let c = o.world_bbox().center();
    let Some(p0) = cam.project(vr, [c.x as f32, c.y as f32, c.z as f32]) else {
        return false;
    };
    h.input_mut().events.push(egui::Event::PointerMoved(p0));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: p0,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    let steps = 24;
    for i in 1..=steps {
        let p = p0 + egui::Vec2::new(dx * i as f32 / steps as f32, 0.0);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
    }
    let end = p0 + egui::Vec2::new(dx, 0.0);
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    true
}

fn f3_scales(h: &AppHarness) -> [f64; 3] {
    match h.state().scene().objects.first() {
        Some(o) => [o.transform.m[0][0], o.transform.m[1][1], o.transform.m[2][2]],
        None => [0.0; 3],
    }
}

fn f3_extents(h: &AppHarness) -> [f64; 3] {
    match h.state().scene().objects.first() {
        Some(o) => {
            let e = o.world_bbox().extents();
            [e.x, e.y, e.z]
        }
        None => [0.0; 3],
    }
}

fn f3_local_center_world(h: &AppHarness) -> [f64; 3] {
    // Uses the cached O(1) world_bbox path (does not add O(mesh) work to drag timings).
    match h.state().scene().objects.first() {
        Some(o) => {
            let c = o.world_bbox().center();
            [c.x, c.y, c.z]
        }
        None => [0.0; 3],
    }
}

fn f3_fold(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= b as u64;
        *h = h.wrapping_mul(0x100000001b3);
    }
}

fn f3_mesh_digest(m: &Mesh) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    f3_fold(&mut h, &(m.positions.len() as u64).to_le_bytes());
    for p in &m.positions {
        for v in [p.x, p.y, p.z] {
            f3_fold(&mut h, &v.to_bits().to_le_bytes());
        }
    }
    f3_fold(&mut h, &(m.tris.len() as u64).to_le_bytes());
    for t in &m.tris {
        for &i in t {
            f3_fold(&mut h, &i.to_le_bytes());
        }
    }
    format!("{h:016x}")
}

fn f3_state(h: &AppHarness) -> Value {
    let cam = &h.state().camera;
    let vr = f3_vp_rect(h);
    let (f, r, u) = cam.basis();
    let mut objs = Vec::new();
    for o in &h.state().scene().objects {
        let wm = o.world_mesh();
        let wb = wm.bbox();
        let lb = o.mesh.bbox();
        let wc = wb.center();
        let we = wb.extents();
        let lc = lb.center();
        let le = lb.extents();
        objs.push(json!({
            "id": o.id,
            "name": o.name,
            "kind": o.kind,
            "tris": o.mesh.tris.len(),
            "transform_m": o.transform.m,
            "local_bbox_center": [lc.x, lc.y, lc.z],
            "local_bbox_extents": [le.x, le.y, le.z],
            "world_bbox_center": [wc.x, wc.y, wc.z],
            "world_bbox_extents": [we.x, we.y, we.z],
            "world_mesh_digest": f3_mesh_digest(&wm),
        }));
    }
    json!({
        "scene_digest": h.state().scene_digest(),
        "selection": h.state().scene().selection,
        "camera": {
            "target": cam.target,
            "yaw": cam.yaw,
            "pitch": cam.pitch,
            "distance": cam.distance,
            "fov_y": cam.fov_y,
            "basis_f": f, "basis_r": r, "basis_u": u
        },
        "window_logical": [1280.0, 800.0],
        "viewport_rect": {"x": vr.left(), "y": vr.top(), "w": vr.width(), "h": vr.height()},
        "objects": objs,
    })
}

fn f3_approx(a: &Value, b: &Value, tol: f64) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= tol * (1.0 + x.abs().max(y.abs())),
            _ => false,
        },
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(u, v)| f3_approx(u, v, tol))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| f3_approx(v, w, tol)))
        }
        _ => a == b,
    }
}

// ---------------------------------------------------------------------------
// Baseline render state + render-correctness regression (W-A)
// ---------------------------------------------------------------------------
fn fixture_path() -> PathBuf {
    repo_root().join("tools/verify/phase3-fix3/render_scene.fettle")
}

pub fn capture_render_baseline(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f3_abs(out_dir, "baseline_capture");
    let fixture = fixture_path();
    let fixture_exists = fixture.is_file();
    let mut h = f3_harness(Some(fixture.clone()), Some(dir.join("settings.json")));
    h.run();
    let state = f3_state(&h);
    let objs = state["objects"].as_array().cloned().unwrap_or_default();
    let non_identity = objs
        .iter()
        .filter(|o| {
            let m = o["transform_m"].as_array().cloned().unwrap_or_default();
            let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
            !(0..4).all(|i| {
                let row = m[i].as_array().cloned().unwrap_or_default();
                (0..4).all(|j| (row[j].as_f64().unwrap_or(0.0) - ident[i][j]).abs() < 1e-12)
            })
        })
        .count();
    let names: Vec<String> = objs.iter().filter_map(|o| o["name"].as_str().map(|s| s.to_string())).collect();
    let state_path = dir.join("baseline_render_state.json");
    std::fs::write(&state_path, serde_json::to_string_pretty(&state).unwrap() + "\n").unwrap();
    chk(r, "f3_baseline_fixture_exists", fixture_exists, Some(json!({"path": fixture})));
    chk(r, "f3_baseline_three_objects", objs.len() == 3 && names.iter().any(|n| n == "Box A")
        && names.iter().any(|n| n == "Cylinder B") && names.iter().any(|n| n == "Sphere C"),
        Some(json!({"names": names, "tris": objs.iter().map(|o| o["tris"].clone()).collect::<Vec<_>>()})));
    chk(r, "f3_baseline_non_identity_transforms", non_identity >= 2,
        Some(json!({"non_identity_objects": non_identity})));
    chk(r, "f3_baseline_selection_recorded",
        state["selection"].as_array().is_some(),
        Some(json!({"selection": state["selection"],
                    "note": "CLI --open clears selection by design; baseline capture is unselected"})));
    chk(r, "f3_baseline_camera_and_viewport_recorded",
        state["viewport_rect"]["w"].as_f64().unwrap_or(0.0) > 100.0
            && state["camera"]["distance"].as_f64().unwrap_or(0.0) > 0.0,
        Some(json!({"camera": state["camera"], "viewport_rect": state["viewport_rect"]})));
    r.scene_digest_initial = Some(h.state().scene_digest());
    r.scene_digest_final = Some(h.state().scene_digest());
    r.data = json!({"state_path": state_path, "state": state});
}

pub fn render_correctness_regression(r: &mut HarnessReport, out_dir: &Path, app_bin: &Path) {
    let dir = f3_abs(out_dir, "render_regression");
    // UI-1 shell pass re-baseline (ruling D-UI-4): prefer the deliberate
    // post-shell baseline under results/ui-fix when present; the historical
    // phase3-fix3 baseline stays untouched.
    let shell_json = repo_root().join("tools/verify/results/ui-fix/render_baseline_shell.json");
    let shell_png = repo_root().join("tools/verify/results/ui-fix/render_baseline_shell.png");
    let (baseline_json_path, baseline_png_path) = if shell_json.is_file() && shell_png.is_file() {
        (shell_json.clone(), shell_png.clone())
    } else {
        (repo_root().join("tools/verify/results/phase3-fix3/round1/baseline_render.json"),
         repo_root().join("tools/verify/results/phase3-fix3/round1/baseline_render.png"))
    };
    let baseline_ok = baseline_json_path.is_file() && baseline_png_path.is_file();
    let baseline: Value = if baseline_ok {
        serde_json::from_str(&std::fs::read_to_string(&baseline_json_path).unwrap_or_default()).unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    let fixture = fixture_path();
    let mut h = f3_harness(Some(fixture.clone()), Some(dir.join("settings.json")));
    h.run();
    let cur = f3_state(&h);
    chk(r, "f3_baseline_reference_present", baseline_ok,
        Some(json!({"json": baseline_json_path, "png": baseline_png_path})));
    // The renderer refactor must not change scene/world_mesh/bbox/camera/viewport.
    let state_same = baseline_ok
        && cur["scene_digest"] == baseline["scene_digest"]
        && cur["selection"] == baseline["selection"];
    let world_same = baseline_ok
        && cur["objects"].as_array().zip(baseline["objects"].as_array()).map(|(a, b)| {
            a.len() == b.len()
                && a.iter().zip(b.iter()).all(|(x, y)| {
                    x["name"] == y["name"]
                        && x["tris"] == y["tris"]
                        && x["world_mesh_digest"] == y["world_mesh_digest"]
                        && f3_approx(&x["transform_m"], &y["transform_m"], 1e-9)
                        && f3_approx(&x["world_bbox_extents"], &y["world_bbox_extents"], 1e-9)
                })
        })
        .unwrap_or(false);
    let cam_view_same = baseline_ok
        && f3_approx(&cur["camera"], &baseline["camera"], 1e-9)
        && f3_approx(&cur["viewport_rect"], &baseline["viewport_rect"], 1e-9)
        && cur["scene_digest"] == baseline["scene_digest"];
    chk(r, "f3_render_state_camera_viewport_match_baseline", state_same && cam_view_same,
        Some(json!({"state_match": state_same, "camera_view": cam_view_same,
                    "current_scene_digest": cur["scene_digest"], "baseline_scene_digest": baseline.get("scene_digest"),
                    "current_viewport": cur["viewport_rect"], "baseline_viewport": baseline.get("viewport_rect"),
                    "current_camera": cur["camera"], "baseline_camera": baseline.get("camera")})));
    chk(r, "f3_render_world_mesh_and_transforms_match_baseline", world_same,
        Some(json!({"current_objects": cur["objects"], "baseline_objects": baseline.get("objects")})));
    r.scene_digest_initial = Some(h.state().scene_digest());
    r.scene_digest_final = Some(h.state().scene_digest());

    // Re-render via the real app binary (same smoke frames / window) and compare viewport crop pixels.
    let cand_png = dir.join("render_current.png");
    let cand_stats = dir.join("render_current_stats.json");
    let app_out = Command::new(app_bin)
        .arg("--open").arg(&fixture)
        .arg("--smoke-frames").arg("20")
        .arg("--screenshot").arg(&cand_png)
        .arg("--stats").arg(&cand_stats)
        .output();
    let (app_exit_ok, app_log) = match &app_out {
        Ok(o) => (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))),
        Err(e) => (false, format!("spawn error: {e}")),
    };
    let stats: Value = std::fs::read_to_string(&cand_stats)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    chk(r, "f3_render_app_smoke_exit_0_png_written",
        app_exit_ok && cand_png.is_file() && cand_png.metadata().map(|m| m.len() > 10_000).unwrap_or(false),
        Some(json!({"exit_ok": app_exit_ok, "png_bytes": cand_png.metadata().map(|m| m.len()).unwrap_or(0),
                    "log_tail": app_log.chars().rev().take(300).collect::<String>().chars().rev().collect::<String>()})));
    chk(r, "f3_render_candidate_stats_window_size_tris",
        stats["header"]["window_inner_size"] == json!([1280, 800])
            && stats["header"]["native_pixels_per_point"].as_f64() == Some(1.0)
            && stats["header"]["objects"] == json!(3)
            && stats["header"]["scene_tris"] == json!(2408),
        Some(json!({"header": stats.get("header")})));
    // Deliberate post-shell re-baseline (D-UI-4): only when the legacy
    // baseline is still the reference, scene/world/camera are identical, and
    // the tester sets FETTLE_REBASELINE_RENDER=1 (layout/theme-only change).
    let rebaseline = std::env::var("FETTLE_REBASELINE_RENDER").ok().as_deref() == Some("1");
    if rebaseline && app_exit_ok && cand_png.is_file() && state_same && world_same
    {
        let _ = std::fs::write(&shell_json, serde_json::to_string_pretty(&cur).unwrap() + "\n");
        let _ = std::fs::copy(&cand_png, &shell_png);
    }
    let cmp_out = dir.join("render_compare.json");
    let cmp = Command::new("python3")
        .arg(repo_root().join("tools/verify/phase3_fix3_render_compare.py"))
        .arg("--baseline").arg(&baseline_png_path)
        .arg("--candidate").arg(&cand_png)
        .arg("--baseline-json").arg(&baseline_json_path)
        .arg("--out").arg(&cmp_out)
        .output();
    let cmp_json: Value = cmp
        .ok()
        .and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok())
        .or_else(|| std::fs::read_to_string(&cmp_out).ok().and_then(|s| serde_json::from_str(&s).ok()))
        .unwrap_or_else(|| json!({"error": "render compare failed to run"}));
    chk(r, "f3_render_viewport_pixels_identical_to_baseline",
        baseline_ok && cmp_json["viewport_pixel_identical"] == json!(true) && cmp_json["diff_pixels"] == json!(0),
        Some(cmp_json.clone()));
    r.data = json!({"state": cur, "stats_header": stats.get("header"), "render_compare": cmp_json,
                    "candidate_png": cand_png, "baseline_png": baseline_png_path});
}

// ---------------------------------------------------------------------------
// G1 large mesh drag perf (W-A)
// ---------------------------------------------------------------------------
fn f3_grid_fixture(n: usize) -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("fettle_verify_grid");
    let path = dir.join(format!("grid{n}.stl"));
    if path.is_file() {
        return Some(path);
    }
    let _ = std::fs::create_dir_all(&dir);
    let mesh = grid_cube_mesh(n, n as f64);
    let bytes = fettle_io::stl::write_binary(&mesh);
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}

pub fn large_mesh_drag_perf(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f3_abs(out_dir, "large_mesh_drag");
    let n = 224usize;
    let expected_tris = 12 * n * n; // 602,112 tris (~500k–1M range)
    let Some(path) = f3_grid_fixture(n) else {
        chk(r, "f3_large_mesh_fixture_generated", false, Some(json!("grid fixture generation failed")));
        return;
    };
    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let path_s = path.to_string_lossy().into_owned();
    let mut h = KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: vec![path_s.clone()],
                settings_path: Some(dir.join("settings.json")),
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let clicked = if let Some(nd) = enabled_node(&h, "Import") { nd.click(); true } else { false };
    let t_imp = Instant::now();
    let mut imp_steps = 0usize;
    let mut saw_busy = false;
    while t_imp.elapsed().as_secs_f64() < 60.0 {
        h.step();
        imp_steps += 1;
        if h.state().is_busy() || h.state().async_progress().is_some_and(|p| p.starts_with("Importing"))
            || has_label_contains(&h, "Importing…")
        {
            saw_busy = true;
        }
        if h.state().scene().objects.len() == 1 && !h.state().is_busy()
            && !has_label_contains(&h, "Importing…")
        {
            break;
        }
    }
    h.run();
    let import_ms = t_imp.elapsed().as_secs_f64() * 1000.0;
    let objs = h.state().scene().objects.len();
    let tris = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    chk(r, "f3_large_mesh_imported_602k_tris",
        clicked && objs == 1 && tris == expected_tris,
        Some(json!({"objects": objs, "tris": tris, "expected_tris": expected_tris,
                    "bytes": bytes, "saw_busy": saw_busy, "import_ms": import_ms, "import_steps": imp_steps})));
    if objs != 1 || tris != expected_tris {
        return;
    }
    // Ensure selected.
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) {
                nd.click();
                h.run();
            }
        }
    }
    // Fit view so the newly imported 224 mm object is inside the viewport for the gizmo drag.
    h.key_press(egui::Key::F6);
    h.run();
    let Some((start, axdir)) = f3_handle_axis_start(&h, [1.0, 0.0, 0.0]) else {
        chk(r, "f3_large_mesh_handle_found", false,
            Some(json!({"selection": h.state().scene().selection, "vp": format!("{:?}", f3_vp_rect(&h))})));
        return;
    };
    let c0 = f3_local_center_world(&h);
    let d0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    let frames0 = h.state().frame_counter();
    let rebuild0 = h.state().mesh_rebuild_count();
    let md0 = h.state().mesh_rebuild_digest();
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: start,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    let n_steps = 40usize;
    let total_px = 48.0f32;
    let mut live_centers = Vec::new();
    let t_drag = Instant::now();
    for i in 1..=n_steps {
        let p = start + axdir * (total_px * i as f32 / n_steps as f32);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
        if i == 10 || i == 20 || i == 30 || i == 40 {
            live_centers.push(f3_local_center_world(&h));
        }
    }
    let drag_s = t_drag.elapsed().as_secs_f64();
    let frames_after = h.state().frame_counter();
    let rebuild_during = h.state().mesh_rebuild_count();
    let md_during = h.state().mesh_rebuild_digest();
    let live_changed = live_centers.iter().any(|c| (c[0] - c0[0]).abs() > 1e-3);
    let live_digest_changed = h.state().scene_digest() != d0;
    let end = start + axdir * total_px;
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: end,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run();
    let c1 = f3_local_center_world(&h);
    let undo1 = h.state().engine().undo_depth();
    let status = h.state().status_message().to_string();
    let dx = c1[0] - c0[0];
    let dy = c1[1] - c0[1];
    let dz = c1[2] - c0[2];
    chk(r, "f3_large_mesh_live_transform_before_release",
        live_changed && live_digest_changed,
        Some(json!({"center_before": c0, "live_centers": live_centers,
                    "digest_changed_before_release": live_digest_changed})));
    chk(r, "f3_large_mesh_drag_delta_expected",
        (dx - 10.0).abs() < 0.5 && dy.abs() < 0.05 && dz.abs() < 0.05
            && undo1 == undo0 + 1 && status.starts_with("Moved \"grid224\""),
        Some(json!({"center_before": c0, "center_after": c1, "delta": [dx, dy, dz],
                    "expected_dx": 10.0, "tolerance": 0.5, "undo_before": undo0, "undo_after": undo1,
                    "status": status})));
    chk(r, "f3_large_mesh_40_steps_under_5s", drag_s < 5.0 && n_steps == 40,
        Some(json!({"steps": n_steps, "drag_s": drag_s, "budget_s": 5.0,
                    "frame_counter_delta": frames_after - frames0, "tris": tris})));
    // G1 rebuild counter: transform-only drag must not rebuild any mesh buffers.
    // FettleApp::mesh_rebuild_count() reads the viewport renderer's counter (0 in the
    // headless kittest harness where no wgpu render state exists; never increases);
    // mesh_rebuild_digest() is the pure scene cache key and must stay invariant.
    let rebuild_after = h.state().mesh_rebuild_count();
    let md_after = h.state().mesh_rebuild_digest();
    let rebuild_unchanged = rebuild_after == rebuild0 && rebuild_during == rebuild0;
    let digest_unchanged = md_after == md0 && md_during == md0;
    // Extra invariant probes on a small scene: transform + selection clear keep the
    // digest, while a mesh change (Add Cylinder) changes it.
    let mut hp = f3_harness(None, None);
    hp.run();
    add_primitive(&mut hp, "Add Box");
    hp.run();
    let pd0 = hp.state().mesh_rebuild_digest();
    let pr0 = hp.state().mesh_rebuild_count();
    let _ = fill_enter(&mut hp, "Position X (mm)", "5");
    hp.run();
    let pd1 = hp.state().mesh_rebuild_digest();
    hp.key_press(egui::Key::Escape);
    hp.run();
    let pd2 = hp.state().mesh_rebuild_digest();
    add_primitive(&mut hp, "Add Cylinder");
    hp.run();
    let pd3 = hp.state().mesh_rebuild_digest();
    let pr1 = hp.state().mesh_rebuild_count();
    let digest_probe_ok = pd1 == pd0 && pd2 == pd0 && pd3 != pd0 && pr1 == pr0;
    chk(
        r,
        "f3_large_mesh_zero_full_mesh_rebuilds_transform_only",
        rebuild_unchanged && digest_unchanged && digest_probe_ok,
        Some(
            json!({"rebuild_before": rebuild0, "rebuild_during": rebuild_during, "rebuild_after": rebuild_after,
                    "mesh_digest_before": md0, "mesh_digest_during": md_during, "mesh_digest_after": md_after,
                    "harness_note": "kittest has no wgpu render state (counter stays 0); invariant digest + real renderer unit tests cover rebuild cache",
                    "small_probe": {"digest_transform": pd1, "digest_after_escape": pd2, "digest_after_add_cylinder": pd3,
                                    "base_digest": pd0, "rebuild_delta": pr1.saturating_sub(pr0), "ok": digest_probe_ok}}),
        ),
    );
    r.scene_digest_initial = Some(d0);
    r.scene_digest_final = Some(h.state().scene_digest());
    r.data = json!({"tris": tris, "tris_expected": expected_tris, "bytes": bytes,
                    "import_ms": import_ms, "drag_s": drag_s, "steps": n_steps,
                    "frame_counter_delta": frames_after - frames0,
                    "center_before": c0, "center_after": c1, "live_centers": live_centers,
                    "status": status, "rebuild_before": rebuild0, "rebuild_after": rebuild_after,
                    "mesh_digest_before": md0, "mesh_digest_after": md_after});
}

/// Generated large-mesh drag smoke (D-F8-5): no scratch fixture needed.
/// 172,800 tris (120x120 grid cube, 32 mm, 8.6 MB -> async import path).
pub fn owlbear_drag_smoke(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f3_abs(out_dir, "owlbear_drag");
    let want = 12 * 120 * 120;
    let path = dir.join("large_drag_smoke.stl");
    if !path.is_file() {
        let mesh = grid_cube_mesh(120, 32.0);
        std::fs::write(&path, fettle_io::stl::write_binary(&mesh)).expect("write drag fixture");
    }
    chk(r, "f3_large_drag_fixture_present",
        path.is_file() && std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > 8 * 1024 * 1024,
        Some(json!({"path": path.to_string_lossy(), "expected_tris": want})));
    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let path_s = path.to_string_lossy().into_owned();
    let mut h = KHarness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: vec![path_s.clone()],
                settings_path: Some(dir.join("settings.json")),
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import").click();
    h.run();
    let clicked = if let Some(nd) = enabled_node(&h, "Import") { nd.click(); true } else { false };
    let t_imp = Instant::now();
    while t_imp.elapsed().as_secs_f64() < 90.0 {
        h.step();
        if h.state().scene().objects.len() == 1 && !h.state().is_busy()
            && !has_label_contains(&h, "Importing…")
        {
            break;
        }
    }
    h.run();
    let tris = h.state().scene().objects.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
    chk(r, "f3_large_drag_fixture_imported", clicked && tris == want && h.state().scene().objects.len() == 1,
        Some(json!({"tris": tris, "expected": want, "bytes": bytes, "import_ms": t_imp.elapsed().as_secs_f64()*1000.0})));
    if tris != want { return; }
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) { nd.click(); h.run(); }
        }
    }
    h.key_press(egui::Key::F6);
    h.run();
    let Some((start, axdir)) = f3_handle_axis_start(&h, [1.0, 0.0, 0.0]) else {
        chk(r, "f3_large_drag_30_steps", false, Some(json!("X handle not found")));
        return;
    };
    let c0 = f3_local_center_world(&h);
    let d0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    let rb0 = h.state().mesh_rebuild_count();
    let md0 = h.state().mesh_rebuild_digest();
    h.input_mut().events.push(egui::Event::PointerMoved(start));
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton { pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let n_steps = 30usize;
    let total_px = 38.4f32; // 8 mm at the viewport's drag scale (4.8 px/mm)
    let expected_dx = 8.0f64;
    let mut live_changed = false;
    let mut live_c = c0;
    let t_drag = Instant::now();
    for i in 1..=n_steps {
        let p = start + axdir * (total_px * i as f32 / n_steps as f32);
        h.input_mut().events.push(egui::Event::PointerMoved(p));
        h.step();
        live_c = f3_local_center_world(&h);
        if (live_c[0] - c0[0]).abs() > 1e-3 { live_changed = true; }
    }
    let drag_s = t_drag.elapsed().as_secs_f64();
    let rb_during = h.state().mesh_rebuild_count();
    let md_during = h.state().mesh_rebuild_digest();
    let end = start + axdir * total_px;
    h.input_mut().events.push(egui::Event::PointerButton { pos: end, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run();
    let c1 = f3_local_center_world(&h);
    let status = h.state().status_message().to_string();
    let dx = c1[0] - c0[0];
    chk(r, "f3_large_drag_30_steps",
        live_changed && (dx - expected_dx).abs() < 0.5 && h.state().engine().undo_depth() == undo0 + 1
            && h.state().scene_digest() != d0            && status.starts_with("Moved \"large_drag_smoke")
            && h.state().mesh_rebuild_count() == rb0 && rb_during == rb0
            && h.state().mesh_rebuild_digest() == md0 && md_during == md0,
        Some(json!({"steps": n_steps, "drag_s": drag_s, "dx": dx, "expected_dx": expected_dx,
                    "total_px": total_px,
                    "center_before": c0, "center_after": c1, "status": status,
                    "live_changed": live_changed, "undo_before": undo0, "undo_after": h.state().engine().undo_depth(),
                    "rebuild_before": rb0, "rebuild_during": rb_during, "rebuild_after": h.state().mesh_rebuild_count(),
                    "mesh_digest_before": md0, "mesh_digest_after": h.state().mesh_rebuild_digest(),
                    "tris": tris})));
    r.scene_digest_initial = Some(d0);
    r.scene_digest_final = Some(h.state().scene_digest());
}

// ---------------------------------------------------------------------------
// G2 uniform scale link (W-B)
// ---------------------------------------------------------------------------
pub fn uniform_scale_link(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f3_abs(out_dir, "uniform_scale_link");
    let settings = dir.join("settings.json");
    let mut h = f3_harness(None, Some(settings.clone()));
    h.run();
    add_primitive(&mut h, "Add Box");
    h.run();
    let link_present = has_label(&h, "Lock proportions");
    let old_absent = !has_label(&h, "Lock X") && !has_label(&h, "Lock Y") && !has_label(&h, "Lock Z");
    let default_state = f3_node_state(&h, "Lock proportions");
    chk(r, "f3_wb_lock_proportions_toggle_present_default_off",
        link_present && old_absent && default_state == Some(false),
        Some(json!({"link_present": link_present, "old_lock_labels_absent": old_absent,
                    "default_toggled": default_state, "status": h.state().status_message()})));
    if !link_present || !old_absent {
        for nm in ["f3_wb_lock_proportions_tooltip_copy", "f3_uniform_scale_2_1_1_to_4_2_2",
                   "f3_uniform_scale_4_to_8_gives_8_4_4", "f3_uniform_scale_status_copy",
                   "f3_link_off_independent_axes", "f3_link_session_scoped_not_in_settings",
                   "f3_link_validation_rejects_invalid"] {
            chk(r, nm, false, Some(json!("requires W-B (Lock proportions not present at baseline)")));
        }
        return;
    }
    // Tooltip copy.
    if let Some(rect) = f3_node_rect(&h, "Lock proportions") {
        h.input_mut().events.push(egui::Event::PointerMoved(rect.center()));
        h.step();
        h.run();
        for _ in 0..3 { h.step(); }
    }
    let tip_ok = has_label_contains(
        &h,
        "When on, editing any scale axis scales all three proportionally (ratios preserved) and the scale gizmo shows only the centre handle.",
    );
    chk(r, "f3_wb_lock_proportions_tooltip_copy", tip_ok, Some(json!({"seen": tip_ok})));
    // Set independent scale X to 2.0 with link off: (1,1,1) -> (2,1,1)
    let _ = fill_enter(&mut h, "Scale X", "2");
    h.run();
    let s0 = f3_scales(&h);
    chk(r, "f3_scale_x_2_link_off_gives_2_1_1",
        (s0[0] - 2.0).abs() < 1e-6 && (s0[1] - 1.0).abs() < 1e-6 && (s0[2] - 1.0).abs() < 1e-6,
        Some(json!({"scales": s0, "status": h.state().status_message()})));
    // Link ON, edit Scale X 2.0 -> 4.0 => (4,2,2)
    let link_on = f3_click(&mut h, "Lock proportions");
    let on_state = f3_node_state(&h, "Lock proportions");
    let _ = fill_enter(&mut h, "Scale X", "4");
    h.run();
    let s1 = f3_scales(&h);
    let st1 = h.state().status_message().to_string();
    chk(r, "f3_uniform_scale_2_1_1_to_4_2_2",
        link_on && on_state == Some(true)
            && (s1[0] - 4.0).abs() < 1e-6 && (s1[1] - 2.0).abs() < 1e-6 && (s1[2] - 2.0).abs() < 1e-6,
        Some(json!({"link_on": link_on, "toggled": on_state, "before": s0, "after": s1,
                    "expected": [4.0, 2.0, 2.0]})));
    chk(r, "f3_uniform_scale_status_copy", st1 == "Scaled \"Box 1\" (uniform) — factor 2.00.",
        Some(json!({"status": st1, "expected": "Scaled \"Box 1\" (uniform) — factor 2.00."})));
    // Second linked edit 4.0 -> 8.0 => (8,4,4)
    let _ = fill_enter(&mut h, "Scale X", "8");
    h.run();
    let s2 = f3_scales(&h);
    let st2 = h.state().status_message().to_string();
    chk(r, "f3_uniform_scale_4_to_8_gives_8_4_4",
        (s2[0] - 8.0).abs() < 1e-6 && (s2[1] - 4.0).abs() < 1e-6 && (s2[2] - 4.0).abs() < 1e-6
            && st2 == "Scaled \"Box 1\" (uniform) — factor 2.00.",
        Some(json!({"before": s1, "after": s2, "expected": [8.0, 4.0, 4.0], "status": st2})));
    // Uncheck => independent per-axis: Scale X 8 -> 2 leaves Y/Z at 4
    let link_off = f3_click(&mut h, "Lock proportions");
    let off_state = f3_node_state(&h, "Lock proportions");
    let _ = fill_enter(&mut h, "Scale X", "2");
    h.run();
    let s3 = f3_scales(&h);
    let st3 = h.state().status_message().to_string();
    chk(r, "f3_link_off_independent_axes",
        link_off && off_state == Some(false)
            && (s3[0] - 2.0).abs() < 1e-6 && (s3[1] - 4.0).abs() < 1e-6 && (s3[2] - 4.0).abs() < 1e-6
            && st3 == "Scaled \"Box 1\" (x) — factor 0.25.",
        Some(json!({"link_off": link_off, "toggled": off_state, "scales": s3,
                    "status": st3, "expected_status": "Scaled \"Box 1\" (x) — factor 0.25."})));
    // Session-scoped: settings.json has no lock key; fresh app defaults off.
    let _ = f3_click(&mut h, "Lock proportions"); // back ON, then verify not persisted
    let settings_txt = std::fs::read_to_string(&settings).unwrap_or_default();
    let no_lock_in_settings = !settings_txt.to_lowercase().contains("lock");
    drop(h);
    let mut h2 = f3_harness(None, Some(settings.clone()));
    h2.run();
    add_primitive(&mut h2, "Add Box");
    h2.run();
    let reload_state = f3_node_state(&h2, "Lock proportions");
    chk(r, "f3_link_session_scoped_not_in_settings",
        no_lock_in_settings && reload_state == Some(false),
        Some(json!({"settings": settings_txt.trim(), "reloaded_toggled": reload_state})));
    // Invalid input while linked: exact copy, no scene change.
    let _ = f3_click(&mut h2, "Lock proportions");
    let mut probes = Vec::new();
    let mut all_ok = true;
    for bad in ["0", "NaN", "-1", "inf"] {
        h2.key_press(egui::Key::M);
        h2.run();
        let before = h2.state().scene_digest();
        let e_before = f3_scales(&h2);
        let _ = fill_enter(&mut h2, "Scale X", bad);
        h2.run();
        let after_digest = h2.state().scene_digest();
        let e_after = f3_scales(&h2);
        let st = h2.state().status_message().to_string();
        let ok = after_digest == before
            && (0..3).all(|i| (e_after[i] - e_before[i]).abs() < 1e-9)
            && st == "Scale factors must be positive numbers.";
        all_ok &= ok;
        probes.push(json!({"input": bad, "ok": ok, "status": st, "before": e_before, "after": e_after,
                           "digest_same": after_digest == before}));
    }
    chk(r, "f3_link_validation_rejects_invalid", all_ok, Some(json!({"probes": probes})));
    r.scene_digest_initial = Some(h2.state().scene_digest());
    r.scene_digest_final = Some(h2.state().scene_digest());
}

pub fn scale_gizmo_linked_centre_only(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f3_abs(out_dir, "scale_gizmo_link");
    let mut h = f3_harness(None, Some(dir.join("settings.json")));
    h.run();
    add_primitive(&mut h, "Add Box");
    h.run();
    let link_present = has_label(&h, "Lock proportions");
    let _ = f3_click(&mut h, "Scale");
    h.run();
    if !link_present {
        chk(r, "f3_gizmo_wb_link_toggle_present", false, Some(json!("requires W-B")));
        return;
    }
    // Link OFF: per-axis X handle active.
    let e0 = f3_extents(&h);
    let ok_x = f3_drag_handle_axis(&mut h, [1.0, 0.0, 0.0], 48.0);
    let e1 = f3_extents(&h);
    let st1 = h.state().status_message().to_string();
    chk(r, "f3_gizmo_link_off_x_handle_active",
        ok_x && e1[0] > e0[0] + 1e-3 && (e1[1] - e0[1]).abs() < 1e-6 && (e1[2] - e0[2]).abs() < 1e-6
            && st1.starts_with("Scaled \"Box 1\" (x) — factor "),
        Some(json!({"before": e0, "after": e1, "status": st1})));
    // Link ON: per-axis X/Y/Z handles inert.
    let on = f3_click(&mut h, "Lock proportions");
    let mut per_axis_inert = true;
    let mut per_axis_details = Vec::new();
    for (axis, name) in [([1.0, 0.0, 0.0], "x"), ([0.0, 1.0, 0.0], "y"), ([0.0, 0.0, 1.0], "z")] {
        if h.state().scene().selection.is_empty() {
            if let Some(nd) = enabled_node(&h, "Box 1") { nd.click(); h.run(); }
        }
        let d0 = h.state().scene_digest();
        let eb = f3_extents(&h);
        let _ = f3_drag_handle_axis(&mut h, axis, 48.0);
        let ea = f3_extents(&h);
        let inert = h.state().scene_digest() == d0
            && (0..3).all(|i| (ea[i] - eb[i]).abs() < 1e-6)
            && !h.state().status_message().starts_with("Scaled");
        per_axis_inert &= inert;
        per_axis_details.push(json!({"axis": name, "inert": inert, "status": h.state().status_message(), "extents": ea}));
    }
    chk(r, "f3_gizmo_linked_per_axis_handles_absent_inert",
        on && f3_node_state(&h, "Lock proportions") == Some(true) && per_axis_inert,
        Some(json!(per_axis_details)));
    // Centre uniform handle: horizontal drag +30 px => factor 1.30 uniformly, exact status copy.
    if h.state().scene().selection.is_empty() {
        if let Some(nd) = enabled_node(&h, "Box 1") { nd.click(); h.run(); }
    }
    let s0 = f3_scales(&h);
    let centre_ok = f3_drag_center_horizontal(&mut h, 30.0);
    let s1 = f3_scales(&h);
    let st2 = h.state().status_message().to_string();
    let ratio_ok = s1[0] > 0.0 && s1[1] > 0.0 && s1[2] > 0.0
        && ((s1[0] / s1[1]) - (s0[0] / s0[1])).abs() < 1e-6
        && ((s1[0] / s1[2]) - (s0[0] / s0[2])).abs() < 1e-6;
    chk(r, "f3_gizmo_linked_centre_drag_uniform_status_copy",
        centre_ok && ratio_ok && (s1[0] - s0[0] * 1.3).abs() < 1e-3
            && st2 == "Scaled \"Box 1\" (uniform) — factor 1.30.",
        Some(json!({"before": s0, "after": s1, "expected_factor": 1.3, "ratios_preserved": ratio_ok,
                    "status": st2, "expected_status": "Scaled \"Box 1\" (uniform) — factor 1.30."})));
    // Uncheck => per-axis handles return (X changes X only).
    let off = f3_click(&mut h, "Lock proportions");
    let eb = f3_extents(&h);
    let ok_back = f3_drag_handle_axis(&mut h, [1.0, 0.0, 0.0], 24.0);
    let ea = f3_extents(&h);
    let st3 = h.state().status_message().to_string();
    chk(r, "f3_gizmo_unlink_restores_per_axis_handles",
        off && f3_node_state(&h, "Lock proportions") == Some(false) && ok_back
            && ea[0] > eb[0] + 1e-3 && (ea[1] - eb[1]).abs() < 1e-6 && (ea[2] - eb[2]).abs() < 1e-6
            && st3.starts_with("Scaled \"Box 1\" (x) — factor "),
        Some(json!({"before": eb, "after": ea, "status": st3})));
    r.scene_digest_initial = Some(h.state().scene_digest());
    r.scene_digest_final = Some(h.state().scene_digest());
}
