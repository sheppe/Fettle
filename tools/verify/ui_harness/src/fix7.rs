//! Phase 3.7 R2 — simplify cancel (G2) independent harness case.

use crate::adapter::*;
use crate::fix6::*;
use crate::HarnessReport;
use egui::Modifiers;
use egui_kittest::kittest::Queryable;
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant};

fn f7_pct(text: &str) -> Option<u32> {
    text.strip_prefix("Simplifying… ")?.split('%').next()?.parse().ok()
}

pub fn simplify_cancel(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "simplify_cancel");
    // 750,000-tri bumpy synthetic mesh: big enough that meshopt runs for
    // several seconds, giving a deterministic window to click Cancel.
    let n = 250usize;
    let want_tris = 12 * n * n;
    let Some(bpath) = f6_bumpy_fixture(&dir, n) else {
        chk(r, "f7_cancel_fixture_created", false, Some(json!({"n": n, "expected_tris": want_tris})));
        return;
    };
    let Some((mut h, tris_before, import_ms, import_steps, imp_busy)) =
        f6_import_fixture_path(&dir, &bpath, want_tris)
    else {
        chk(r, "f7_cancel_fixture_imported_750k", false, Some(json!({"n": n, "expected_tris": want_tris})));
        return;
    };
    chk(r, "f7_cancel_fixture_imported_750k",
        tris_before == want_tris && h.state().scene().objects.len() == 1,
        Some(json!({"tris": tris_before, "import_ms": import_ms, "import_steps": import_steps,
                    "import_busy": imp_busy})));

    let digest_before = h.state().scene_digest();
    let undo_before = h.state().engine().undo_depth();
    let opened = f6_open_simplify(&mut h);
    if !opened {
        chk(r, "f7_cancel_dialog_opens", false, Some(json!({"dialog": format!("{:?}", h.state().dialog)})));
        return;
    }
    chk(r, "f7_cancel_dialog_opens", true, Some(json!({"dialog": "Simplify", "ratio": 50})));

    let t_click = Instant::now();
    let clicked = if let Some(nd) = enabled_node(&h, "Simplify") { nd.click(); true } else { false };
    h.step();
    let dispatch_click_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    let dialog_closed = matches!(h.state().dialog, None);
    let busy_first = h.state().async_progress();
    chk(r, "f7_cancel_dispatches_async_dialog_closes",
        clicked && dispatch_click_ms < 500.0 && dialog_closed && busy_first.is_some(),
        Some(json!({"clicked": clicked, "dispatch_click_ms": dispatch_click_ms,
                    "dialog_closed": dialog_closed, "busy_first": busy_first})));

    // Step until the wired Cancel operation button is visible and the op is
    // genuinely running (progress present), while recording busy samples.
    let mut busy_samples: Vec<String> = Vec::new();
    let mut last_p = String::new();
    let mut cancel_button_seen = false;
    let mut cancel_unavailable_seen = false;
    let mut max_step_ms: f64 = 0.0;
    let mut steps_pre = 0usize;
    let mut progress_pct_before: Option<u32> = None;
    let t_wait = Instant::now();
    while t_wait.elapsed().as_secs_f64() < 30.0 {
        let ts = Instant::now();
        h.step();
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > max_step_ms { max_step_ms = sm; }
        steps_pre += 1;
        if let Some(p) = h.state().async_progress() {
            if p != last_p { busy_samples.push(p.clone()); last_p = p.clone(); }
            if let Some(pc) = f7_pct(&p) {
                progress_pct_before = Some(pc);
                if pc > 0 && has_label(&h, "Cancel operation") {
                    cancel_button_seen = true;
                    if has_label(&h, "Cancel unavailable") { cancel_unavailable_seen = true; }
                    break;
                }
            }
            if has_label(&h, "Cancel operation") { cancel_button_seen = true; }
            if has_label(&h, "Cancel unavailable") { cancel_unavailable_seen = true; }
            std::thread::sleep(Duration::from_millis(2));
        } else if !h.state().is_busy() {
            break;
        }
    }
    let pre_cancel_status = h.state().status_message().to_string();
    let pre_cancel_progress = h.state().async_progress();
    let op_still_busy = h.state().is_busy();

    // Click Cancel operation; measure latency from click to idle + status.
    let t_cancel_click = Instant::now();
    let cancel_clicked = if op_still_busy && cancel_button_seen {
        if let Some(nd) = enabled_node(&h, "Cancel operation") { nd.click(); true } else { false }
    } else { false };
    h.step();
    let mut cancel_steps = 1usize;
    let mut max_cancel_step_ms = 0.0f64;
    let t_cancel_wait = Instant::now();
    while h.state().is_busy() && t_cancel_wait.elapsed().as_secs_f64() < 5.0 {
        let ts = Instant::now();
        h.step();
        cancel_steps += 1;
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > max_cancel_step_ms { max_cancel_step_ms = sm; }
        std::thread::sleep(Duration::from_millis(1));
    }
    let cancel_latency_ms = t_cancel_click.elapsed().as_secs_f64() * 1000.0;
    // One settle frame so the accesskit tree drops the busy-state cancel button.
    h.step();
    let status_cancelled = h.state().status_message().to_string();
    let tris_after_cancel = f6_scene_tris(&h);
    let digest_after_cancel = h.state().scene_digest();
    let undo_after_cancel = h.state().engine().undo_depth();
    let busy_after_cancel = h.state().is_busy();
    let cancel_button_gone = !has_label(&h, "Cancel operation");
    let digest_cancel_ok = digest_after_cancel == digest_before;
    chk(r, "f7_cancel_click_cancels_scene_unchanged",
        cancel_clicked && cancel_button_seen && !cancel_unavailable_seen && op_still_busy
            && !busy_after_cancel && cancel_button_gone
            && status_cancelled == "Cancelled. Scene unchanged."
            && tris_after_cancel == tris_before && digest_cancel_ok && undo_after_cancel == undo_before,
        Some(json!({"cancel_clicked": cancel_clicked, "cancel_button_seen": cancel_button_seen,
                    "cancel_unavailable_seen": cancel_unavailable_seen, "op_still_busy_at_click": op_still_busy,
                    "pre_cancel_progress": pre_cancel_progress, "pre_cancel_status": pre_cancel_status,
                    "progress_pct_before_cancel": progress_pct_before,
                    "cancel_latency_ms": cancel_latency_ms, "cancel_steps": cancel_steps,
                    "max_cancel_step_ms": max_cancel_step_ms,
                    "status": status_cancelled, "busy_after_cancel": busy_after_cancel,
                    "cancel_button_gone": cancel_button_gone,
                    "tris_before": tris_before, "tris_after_cancel": tris_after_cancel,
                    "digest_unchanged": digest_cancel_ok, "undo_before": undo_before,
                    "undo_after_cancel": undo_after_cancel})));

    // Stale-result window: keep stepping for 8 s (> expected full op duration)
    // to prove a late worker result can never apply after cancellation.
    let t_stale = Instant::now();
    let mut stale_steps = 0usize;
    let mut stale_changed = false;
    let mut stale_status = String::new();
    let mut stale_max_step: f64 = 0.0;
    while t_stale.elapsed().as_secs_f64() < 8.0 {
        let ts = Instant::now();
        h.step();
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > stale_max_step { stale_max_step = sm; }
        stale_steps += 1;
        let st = h.state().status_message().to_string();
        if st != stale_status { stale_status = st; }
        if f6_scene_tris(&h) != tris_before || h.state().scene_digest() != digest_before
            || h.state().engine().undo_depth() != undo_before
            || h.state().status_message() != "Cancelled. Scene unchanged."
            || h.state().is_busy()
        {
            stale_changed = true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let stale_wait_s = t_stale.elapsed().as_secs_f64();
    chk(r, "f7_cancel_stale_result_never_applies",
        !stale_changed && stale_status == "Cancelled. Scene unchanged."
            && f6_scene_tris(&h) == tris_before && h.state().scene_digest() == digest_before
            && h.state().engine().undo_depth() == undo_before && !h.state().is_busy(),
        Some(json!({"stale_wait_s": stale_wait_s, "stale_steps": stale_steps,
                    "stale_changed": stale_changed, "stale_status": stale_status,
                    "stale_max_step_ms": stale_max_step,
                    "tris_final": f6_scene_tris(&h), "tris_before": tris_before,
                    "digest_unchanged": h.state().scene_digest() == digest_before,
                    "undo_final": h.state().engine().undo_depth(), "undo_before": undo_before})));

    r.data = json!({
        "grid_n": n, "tris": tris_before, "import_ms": import_ms, "import_steps": import_steps,
        "dispatch_click_ms": dispatch_click_ms, "busy_first": busy_first,
        "busy_samples": busy_samples, "steps_pre_cancel": steps_pre,
        "max_step_ms_pre_cancel": max_step_ms, "progress_pct_before_cancel": progress_pct_before,
        "cancel_latency_ms": cancel_latency_ms, "cancel_steps": cancel_steps,
        "status": status_cancelled, "stale_result_applied": stale_changed,
        "stale_wait_s": stale_wait_s
    });
}


// ---------------------------------------------------------------------------
// Phase 3.7 T4.1 — complex-op success paths through the real UI dialogs on
// multi_shell_80k.stl (81,920 tris: cut / emboss / hollow / settle).
// ---------------------------------------------------------------------------

pub fn complex_op(r: &mut HarnessReport, out_dir: &Path, op: &str) {
    let dir = f6_abs(out_dir, &format!("complex_{op}"));
    // D-F8-5: generated multi-shell fixture (4 disjoint icospheres, 81,920
    // tris) — no scratch dependency on fettle-p37-corpus.
    let fixture_path = dir.join("multi_shell_80k.stl");
    if !fixture_path.is_file() {
        let mut mesh = fettle_geom::Mesh {
            positions: Vec::new(),
            tris: Vec::new(),
        };
        for (cx, cy, cz) in [(0.0, 0.0, 0.0), (50.0, 0.0, 0.0), (0.0, 50.0, 0.0), (50.0, 50.0, 0.0)] {
            let ico = fettle_geom::shapes::icosphere(10.0, 5);
            let base = mesh.positions.len() as u32;
            for p in &ico.positions {
                mesh.positions.push(fettle_geom::Vec3::new(p.x + cx, p.y + cy, p.z + cz));
            }
            for t in &ico.tris {
                mesh.tris.push([t[0] + base, t[1] + base, t[2] + base]);
            }
        }
        std::fs::write(&fixture_path, fettle_io::stl::write_binary(&mesh))
            .expect("write multi_shell fixture");
    }
    let fixture = fixture_path.as_path();
    let prefix = format!("f7_complex_{op}");
    if !fixture.is_file() {
        chk(r, &format!("{prefix}_fixture_present"), false, Some(json!({"path": fixture})));
        return;
    }
    let want_tris = 81_920usize;
    let Some((mut h, tris_before, import_ms, import_steps, imp_busy)) =
        f6_import_fixture_path(&dir, fixture, want_tris)
    else {
        chk(r, &format!("{prefix}_fixture_imported"), false, Some(json!({"path": fixture, "want_tris": want_tris})));
        return;
    };
    chk(r, &format!("{prefix}_fixture_imported"),
        tris_before == want_tris && h.state().scene().objects.len() == 1,
        Some(json!({"tris": tris_before, "import_ms": import_ms, "import_steps": import_steps, "import_busy": imp_busy})));
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) { nd.click(); h.run(); }
        }
    }
    let d0 = h.state().scene_digest();
    let u0 = h.state().engine().undo_depth();

    let opened;
    let clicked;
    let click_ms;
    let dialog_closed;
    match op {
        "cut" => {
            opened = f6_open_dialog_via_menu(&mut h, "Cut…", "Cut");
            let field_ok = fill_field(&mut h, "Position (mm)", "0");
            let t = Instant::now();
            clicked = opened && field_ok && click_enabled(&mut h, "Cut");
            click_ms = t.elapsed().as_secs_f64() * 1000.0;
            dialog_closed = matches!(h.state().dialog, None);
        }
        "emboss" => {
            opened = f6_open_dialog_via_menu(&mut h, "Emboss…", "Emboss");
            let field_ok = fill_field(&mut h, "Text", "F");
            let t = Instant::now();
            clicked = opened && field_ok && click_enabled(&mut h, "Apply");
            click_ms = t.elapsed().as_secs_f64() * 1000.0;
            dialog_closed = matches!(h.state().dialog, None);
        }
        "hollow" => {
            opened = f6_open_dialog_via_menu(&mut h, "Hollow…", "Hollow");
            let field_ok = fill_field(&mut h, "Wall thickness (mm)", "1");
            let t = Instant::now();
            clicked = opened && field_ok && click_enabled(&mut h, "Hollow");
            click_ms = t.elapsed().as_secs_f64() * 1000.0;
            dialog_closed = matches!(h.state().dialog, None);
        }
        "settle" => {
            let t = Instant::now();
            let menu_ok = has_label(&h, "Modify");
            if menu_ok { h.get_by_label("Modify").click(); h.run(); }
            let settle_ok = if let Some(nd) = enabled_node(&h, "Settle") { nd.click(); h.run(); true } else { false };
            let auto_ok = if let Some(nd) = enabled_node(&h, "Auto") { nd.click(); true } else { false };
            opened = menu_ok && settle_ok && auto_ok;
            clicked = opened;
            click_ms = t.elapsed().as_secs_f64() * 1000.0;
            dialog_closed = matches!(h.state().dialog, None);
        }
        _ => {
            chk(r, &format!("{prefix}_known_op"), false, Some(json!({"op": op})));
            return;
        }
    }
    h.step();
    let label = match op {
        "cut" => "Cutting", "emboss" => "Embossing", "hollow" => "Hollowing", "settle" => "Settling",
        _ => "Cutting",
    };
    let busy_first = h.state().async_progress();
    let t_wait = Instant::now();
    let mut steps = 0usize;
    let mut max_step_ms: f64 = 0.0;
    let mut samples: Vec<String> = Vec::new();
    let mut last_p = String::new();
    let mut busy_regex_seen = false;
    let mut cancel_unavail = false;
    let mut cancel_op = false;
    while t_wait.elapsed().as_secs_f64() < 120.0 {
        let ts = Instant::now();
        h.step();
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > max_step_ms { max_step_ms = sm; }
        steps += 1;
        if let Some(p) = h.state().async_progress() {
            if f6_plain_busy_matches(&p, label) { busy_regex_seen = true; }
            if p != last_p { samples.push(p.clone()); last_p = p.clone(); }
            if has_label(&h, "Cancel unavailable") { cancel_unavail = true; }
            if has_label(&h, "Cancel operation") { cancel_op = true; }
            std::thread::sleep(Duration::from_millis(2));
        }
        if !h.state().is_busy() && !has_label_contains(&h, &format!("{label}…")) { break; }
    }
    h.run();
    let wall_s = t_wait.elapsed().as_secs_f64();
    let status = h.state().status_message().to_string();
    let tris_after = f6_scene_tris(&h);
    let digest_after = h.state().scene_digest();
    let undo_after = h.state().engine().undo_depth();

    let status_ok = match op {
        "cut" => status.starts_with("Cut:") && status.contains("multi_shell_80k") && status.contains(" tris, "),
        "emboss" => status.starts_with("Embossed \"F\" on \"multi_shell_80k\"") && status.contains("raised 1 mm, 1 glyph."),
        "hollow" => status.starts_with("Hollowed \"multi_shell_80k\"") && status.contains("1 mm wall"),
        "settle" => status.starts_with("Settled \"multi_shell_80k\"") && status.contains("grounded at z = 0."),
        _ => false,
    };
    // Settle is rigid re-orientation: triangle count stays the same, but the
    // scene digest/transform must change; destructive ops change both.
    let geom_changed = if op == "settle" { digest_after != d0 } else { tris_after != tris_before && digest_after != d0 };
    chk(r, &format!("{prefix}_dispatch_busy_result"),
        opened && clicked && click_ms < 500.0 && dialog_closed && busy_first.is_some()
            && busy_regex_seen && cancel_unavail && !cancel_op
            && steps >= 1 && max_step_ms < 500.0
            && status_ok && geom_changed
            && undo_after == u0 + 1,
        Some(json!({"opened": opened, "clicked": clicked, "click_ms": click_ms,
                    "dialog_closed": dialog_closed, "busy_first": busy_first,
                    "busy_regex_seen": busy_regex_seen, "busy_samples": samples,
                    "cancel_unavailable_seen": cancel_unavail, "cancel_operation_seen": cancel_op,
                    "steps_during": steps, "max_step_ms": max_step_ms, "wall_s": wall_s,
                    "status": status, "tris_before": tris_before, "tris_after": tris_after,
                    "undo_before": u0, "undo_after": undo_after})));

    // Save the resulting mesh and verify independently with check_mesh.py.
    let saved = dir.join(format!("{op}_out.stl"));
    let saved_ok = if let Some(o) = h.state().scene().objects.first() {
        std::fs::write(&saved, fettle_io::stl::write_binary(&o.mesh)).is_ok()
    } else { false };
    let cm = if saved_ok { f7_check_mesh(&saved) } else { None };
    let cm_wt = cm.as_ref().and_then(|v| v.get("watertight")).and_then(|v| v.as_bool()).unwrap_or(false);
    let cm_clean = cm.as_ref().map(|v| {
        ["boundary_edges", "non_manifold_edges", "non_manifold_vertices",
         "orientation_inconsistent_edges", "degenerate_triangles", "non_finite_triangles"]
            .iter().all(|k| v.get(*k).and_then(|x| x.as_i64()) == Some(0))
    }).unwrap_or(false);
    let cm_tris = cm.as_ref().and_then(|v| v.get("triangles")).and_then(|x| x.as_u64()).unwrap_or(0) as usize;
    let cm_comps = cm.as_ref().and_then(|v| v.get("connected_components")).and_then(|x| x.as_u64()).unwrap_or(0);
    let cm_vol = cm.as_ref().and_then(|v| v.get("signed_volume")).and_then(|x| x.as_f64());
    chk(r, &format!("{prefix}_output_watertight_check_mesh"),
        saved_ok && cm_wt && cm_clean && cm_tris == tris_after && cm_comps >= 1,
        Some(json!({"saved": saved.to_string_lossy(), "triangles": cm_tris, "scene_tris": tris_after,
                    "watertight": cm_wt, "clean_diagnostics": cm_clean,
                    "connected_components": cm_comps, "signed_volume": cm_vol,
                    "check_mesh": cm})));

    // One undo restores the pre-op mesh/digest/tri count.
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    let tris_undo = f6_scene_tris(&h);
    let digest_undo = h.state().scene_digest();
    chk(r, &format!("{prefix}_undo_restores"),
        tris_undo == tris_before && digest_undo == d0 && undo_after == u0 + 1,
        Some(json!({"tris_after_undo": tris_undo, "tris_before": tris_before,
                    "digest_restored": digest_undo == d0,
                    "undo_before": u0, "undo_after_op": undo_after,
                    "undo_depth_after_undo": h.state().engine().undo_depth()})));

    r.data = json!({
        "op": op, "fixture": fixture.to_string_lossy(), "tris_before": tris_before,
        "tris_after": tris_after, "wall_s": wall_s, "steps_during": steps,
        "max_step_ms": max_step_ms, "busy_first": busy_first, "busy_samples": samples,
        "status": status, "check_mesh_tris": cm_tris, "watertight": cm_wt,
        "connected_components": cm_comps, "volume": cm_vol
    });
}
