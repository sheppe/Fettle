//! Phase 3.7 R2 — simplify cancel (G2) independent harness case.

use crate::adapter::*;
use crate::fix6::*;
use crate::HarnessReport;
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
