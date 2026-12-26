//! Phase 3.8 (phase3-fix7) — DR-T3 cancellation for Import / Repair / Deep
//! repair through the real busy card, plus DR-T2 in-app deep repair of the
//! owner file (`owlbear_cub.stl`). Independent harness case owned by
//! @application-tester.
//!
//! Flows (all through real widgets + the public `FettleApp` accessors):
//!   0. async Import of the 80 MB owner copy -> `Cancel operation` (if wired;
//!      DR-T3 scope / UX check 70) -> cancelled, scene unchanged -> re-import.
//!   1. Modify > Repair (async) -> busy card shows `Cancel operation` ->
//!      click -> `Cancelled. Scene unchanged.`, digest/tris/undo unchanged,
//!      UI ack latency + worker-thread stop latency (target <= 1 s), 6 s
//!      stale-result window inert.
//!   2. second Repair cancel cycle (repeated cancel/start healthy).
//!   3. Repair to completion -> Repair report dialog + `Try deep repair
//!      (slower)`.
//!   4. `Try deep repair (slower)` -> busy card shows `Deep repairing… r/5
//!      rounds · t s` + `Cancel operation` -> click -> cancelled + latency +
//!      worker stop; report dialog unaffected, retry still offered; second
//!      deep cancel cycle.
//!   5. final deep repair to completion -> in-app result strict watertight
//!      (`check_mesh.py`), report text honest (`Repaired`, `watertight`,
//!      `deep_offer == false`), undo +1, digest changed.

use crate::HarnessReport;
use crate::adapter::*;
use crate::fix6::*;
use crate::fix8::*;
use crate::fix10::*;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, RepairReportDlg};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) const F13_OWNER: &str =
    "/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl";
pub(crate) const F13_OWNER_TRIS: usize = 1_599_871;
/// Fallback deep-offer fixture when the owner file's *normal* repair already
/// succeeds (then `deep_offer` is false by design and the deep path has to be
/// driven on corpus/real/39160.stl, whose sync repair leaves 1 self-intersection).
const F13_FALLBACK_REL: &str = "corpus/real/39160.stl";
const F13_TARGET_MS: f64 = 1000.0;

// ---------------------------------------------------------------------------
// Probes / parsers
// ---------------------------------------------------------------------------

/// OS thread count of this process (Linux `/proc/self/task`). Used to measure
/// worker-thread stop latency after a cancel click; `None` off Linux.
fn f13_threads() -> Option<usize> {
    let rd = std::fs::read_dir("/proc/self/task").ok()?;
    Some(rd.filter_map(|e| e.ok()).count())
}

/// Exact `Deep repairing… {round}/{max} rounds · {elapsed:.1} s` parser
/// (no `%`, single-decimal elapsed, 1 <= round <= max).
pub(crate) fn f13_deep_busy_parts(text: &str) -> Option<(u32, u32, f64)> {
    let rest = text.strip_prefix("Deep repairing… ")?;
    if rest.contains('%') {
        return None;
    }
    let (r, rest) = rest.split_once('/')?;
    let (m, rest) = rest.split_once(" rounds · ")?;
    let t = rest.strip_suffix(" s")?;
    let (ti, tf) = t.split_once('.')?;
    if ti.is_empty() || !ti.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if tf.len() != 1 || !tf.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if !r.chars().all(|c| c.is_ascii_digit()) || !m.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let round: u32 = r.parse().ok()?;
    let max: u32 = m.parse().ok()?;
    if round == 0 || max == 0 || round > max {
        return None;
    }
    let secs: f64 = t.parse().ok()?;
    Some((round, max, secs))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum F13Kind {
    Import,
    Repair,
    Deep,
}

impl F13Kind {
    fn prefix(self) -> &'static str {
        match self {
            F13Kind::Import => "Importing…",
            F13Kind::Repair => "Repairing…",
            F13Kind::Deep => "Deep repairing…",
        }
    }
    fn matches(self, text: &str) -> bool {
        match self {
            F13Kind::Import => {
                if let Some(rest) = text.strip_prefix("Importing… ") {
                    if let Some(pct) = rest.strip_suffix('%') {
                        return !pct.is_empty() && pct.chars().all(|c| c.is_ascii_digit());
                    }
                }
                f6_plain_busy_matches(text, "Importing")
            }
            F13Kind::Repair => f6_plain_busy_matches(text, "Repairing"),
            F13Kind::Deep => f13_deep_busy_parts(text).is_some(),
        }
    }
}

fn f13_shapes(h: &AppHarness) -> Vec<egui::epaint::Shape> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::epaint::Shape>) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            other => out.push(other.clone()),
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

/// Fraction of the thin (4 px) bar painted inside the viewport top-centre
/// busy-card band: fill width / track width. `None` when no bar is painted
/// (e.g. the card is not rendered at all).
fn f13_bar_fraction(h: &AppHarness, vp: egui::Rect) -> Option<f64> {
    let band_top = vp.top() + 46.0;
    let band_bot = vp.top() + 106.0;
    let mut widths: Vec<f32> = Vec::new();
    for s in f13_shapes(h) {
        if let egui::epaint::Shape::Rect(rs) = s {
            let r = rs.rect;
            if r.height() >= 3.0
                && r.height() <= 5.0
                && r.width() >= 8.0
                && (r.center().x - vp.center().x).abs() <= 200.0
                && r.center().y >= band_top
                && r.center().y <= band_bot
            {
                widths.push(r.width());
            }
        }
    }
    if widths.is_empty() {
        return None;
    }
    widths.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let track = widths[0];
    if track <= 0.0 {
        return None;
    }
    let fill = widths
        .iter()
        .skip(1)
        .copied()
        .find(|w| *w < track - 0.5)
        .unwrap_or(0.0);
    Some((fill as f64 / track as f64).clamp(0.0, 1.0))
}

#[derive(Default)]
struct F13BusyProbe {
    first_busy: Option<String>,
    busy_samples: Vec<String>,
    format_ok: bool,
    deep_rounds: Vec<(u32, u32)>,
    /// (round, max_rounds, painted bar fill fraction) samples.
    deep_bar_samples: Vec<(u32, u32, f64)>,
    /// The pinned busy label is in the AccessKit tree (the card is rendered).
    card_label_seen: bool,
    cancel_seen: bool,
    cancel_rect: Option<[f32; 4]>,
    cancel_h: Option<f32>,
    cancel_w: Option<f32>,
    cancel_role: Option<String>,
    cancel_disabled: Option<bool>,
    cancel_in_viewport_upper: bool,
    cancel_unavailable_seen: bool,
    steps: usize,
    max_step_ms: f64,
    threads_idle: Option<usize>,
    threads_busy_max: Option<usize>,
    op_ended_during_probe: bool,
    probe_wall_s: f64,
}

/// Step frames while a background op runs, sampling the busy text, the busy
/// card's cancel control and the worker thread. Stops when the cancel control
/// has been present for `min_wait`, or the op ends, or `timeout` elapses.
fn f13_probe_busy(
    h: &mut AppHarness,
    kind: F13Kind,
    min_wait: Duration,
    timeout: Duration,
    threads_idle: Option<usize>,
) -> F13BusyProbe {
    let mut p = F13BusyProbe {
        threads_idle,
        ..Default::default()
    };
    let vp = f8_viewport(h);
    let t0 = Instant::now();
    let mut last = String::new();
    let mut last_round = 0u32;
    let mut sampled_threads = 0usize;
    loop {
        let ts = Instant::now();
        h.step();
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > p.max_step_ms {
            p.max_step_ms = sm;
        }
        p.steps += 1;
        if let Some(prog) = h.state().async_progress() {
            if p.first_busy.is_none() {
                p.first_busy = Some(prog.clone());
            }
            if kind.matches(&prog) {
                p.format_ok = true;
            }
            if prog != last {
                p.busy_samples.push(prog.clone());
                last = prog.clone();
            }
            if kind == F13Kind::Deep {
                if let Some((round, max, _)) = f13_deep_busy_parts(&prog) {
                    if p.deep_rounds.last() != Some(&(round, max)) {
                        p.deep_rounds.push((round, max));
                    }
                    if round >= last_round {
                        if let Some(f) = f13_bar_fraction(h, vp) {
                            p.deep_bar_samples.push((round, max, f));
                        }
                    }
                    last_round = last_round.max(round);
                }
            }
            if has_label_contains(h, kind.prefix()) {
                p.card_label_seen = true;
            }
            if has_label(h, "Cancel unavailable") {
                p.cancel_unavailable_seen = true;
            }
            if let Some((rc, disabled, role)) = f8_button_rect(h, "Cancel operation") {
                if !p.cancel_seen {
                    p.cancel_seen = true;
                    p.cancel_rect = Some([rc.min.x, rc.min.y, rc.max.x, rc.max.y]);
                    p.cancel_h = Some(rc.height());
                    p.cancel_w = Some(rc.width());
                    p.cancel_role = Some(role);
                    p.cancel_disabled = Some(disabled);
                    p.cancel_in_viewport_upper =
                        vp.contains(rc.center()) && rc.center().y < vp.center().y;
                }
            }
            let want_threads = sampled_threads < 40 || sampled_threads % 25 == 0;
            if want_threads {
                if let Some(t) = f13_threads() {
                    p.threads_busy_max = Some(p.threads_busy_max.map_or(t, |x: usize| x.max(t)));
                }
            }
            sampled_threads += 1;
            if p.cancel_seen && t0.elapsed() >= min_wait && p.steps >= 1 {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        } else if p.first_busy.is_some() || p.steps >= 3 {
            p.op_ended_during_probe = true;
            break;
        }
        if t0.elapsed() >= timeout {
            break;
        }
    }
    p.probe_wall_s = t0.elapsed().as_secs_f64();
    p
}

/// Step frames until the background op finishes (busy cleared) or `timeout`.
struct F13Wait {
    wall_s: f64,
    steps: usize,
    max_step_ms: f64,
    timed_out: bool,
    samples: Vec<String>,
}

fn f13_wait_idle(h: &mut AppHarness, kind: F13Kind, timeout: Duration) -> F13Wait {
    let t0 = Instant::now();
    let mut w = F13Wait {
        wall_s: 0.0,
        steps: 0,
        max_step_ms: 0.0,
        timed_out: false,
        samples: Vec::new(),
    };
    let mut last = String::new();
    loop {
        let ts = Instant::now();
        h.step();
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > w.max_step_ms {
            w.max_step_ms = sm;
        }
        w.steps += 1;
        match h.state().async_progress() {
            Some(p) => {
                if kind.matches(&p) && p != last {
                    w.samples.push(p.clone());
                    last = p.clone();
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            None => {
                if !h.state().is_busy() {
                    break;
                }
            }
        }
        if t0.elapsed() >= timeout {
            w.timed_out = true;
            break;
        }
    }
    // Two settle frames so the worker message is applied (dialog/status set).
    h.step();
    h.step();
    w.wall_s = t0.elapsed().as_secs_f64();
    w
}

#[derive(Default)]
struct F13CancelOutcome {
    clicked: bool,
    latency_ms: f64,
    steps_after_click: usize,
    max_step_ms: f64,
    status: String,
    busy_after: bool,
    cancel_button_gone: bool,
    dialog_after: String,
    digest_unchanged: bool,
    tris_unchanged: bool,
    undo_unchanged: bool,
    worker_stop_ms: Option<f64>,
    threads_after_stop: Option<usize>,
    stale_window_s: f64,
    stale_ok: bool,
    stale_steps: usize,
    stale_status: String,
    stale_busy: bool,
    stale_dialog_same: bool,
}

/// Click `Cancel operation`, then measure: UI acknowledgement latency (click ->
/// idle + status), the pinned status, scene/digest/undo invariance, worker
/// thread stop latency (`/proc/self/task` back to the idle count), and a
/// `stale_window` during which the late worker result must never apply.
fn f13_click_cancel_and_measure(
    h: &mut AppHarness,
    digest_before: &str,
    undo_before: usize,
    tris_before: usize,
    threads_idle: Option<usize>,
    stale_window: Duration,
) -> F13CancelOutcome {
    let mut o = F13CancelOutcome {
        stale_ok: true,
        ..Default::default()
    };
    let t_click = Instant::now();
    if let Some(nd) = enabled_node(h, "Cancel operation") {
        nd.click();
        o.clicked = true;
    }
    if !o.clicked {
        o.latency_ms = -1.0;
        o.stale_ok = false;
        return o;
    }
    // kittest queues hover + press + release; one step() processes them all.
    h.step();
    o.steps_after_click = 1;
    while h.state().is_busy() && t_click.elapsed().as_secs_f64() < 5.0 {
        let ts = Instant::now();
        h.step();
        o.steps_after_click += 1;
        let sm = ts.elapsed().as_secs_f64() * 1000.0;
        if sm > o.max_step_ms {
            o.max_step_ms = sm;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    o.latency_ms = t_click.elapsed().as_secs_f64() * 1000.0;
    o.status = h.state().status_message().to_string();
    o.busy_after = h.state().is_busy();
    o.cancel_button_gone = !has_label(h, "Cancel operation");
    o.dialog_after = format!("{:?}", h.state().dialog);
    o.digest_unchanged = h.state().scene_digest() == digest_before;
    o.tris_unchanged = f6_scene_tris(h) == tris_before;
    o.undo_unchanged = h.state().engine().undo_depth() == undo_before;

    // Worker stop latency: the spawned worker thread exiting drops the
    // /proc/self/task count back to the idle baseline.
    if let Some(idle) = threads_idle {
        let t_stop = Instant::now();
        loop {
            let cur = f13_threads().unwrap_or(idle);
            if cur <= idle {
                break;
            }
            if t_stop.elapsed().as_secs_f64() > 10.0 {
                break;
            }
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
        o.threads_after_stop = f13_threads();
        o.worker_stop_ms = Some(t_stop.elapsed().as_secs_f64() * 1000.0);
    }

    // Stale-result window: nothing may change after the cancel.
    let t_stale = Instant::now();
    let dialog_at_cancel = format!("{:?}", h.state().dialog);
    while t_stale.elapsed() < stale_window {
        h.step();
        o.stale_steps += 1;
        let st = h.state().status_message().to_string();
        if st != "Cancelled. Scene unchanged."
            || h.state().is_busy()
            || f6_scene_tris(h) != tris_before
            || h.state().scene_digest() != digest_before
            || h.state().engine().undo_depth() != undo_before
            || format!("{:?}", h.state().dialog) != dialog_at_cancel
        {
            o.stale_ok = false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    o.stale_window_s = t_stale.elapsed().as_secs_f64();
    o.stale_status = h.state().status_message().to_string();
    o.stale_busy = h.state().is_busy();
    o.stale_dialog_same = format!("{:?}", h.state().dialog) == dialog_at_cancel;
    o
}

/// Click a button scoped to the modal dialog frame (so toolbar controls with
/// the same label, e.g. `Import`, cannot shadow the dialog action).
fn f13_click_in_dialog(h: &mut AppHarness, label: &str) -> bool {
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

/// Click a button scoped to the modal dialog frame with press + release in
/// the SAME frame (how a fast real click at an idle/low-fps app lands). This
/// is the timing under which egui moves both the clicked modal area and the
/// just-shown busy card to the top in one pass — the stable sort keeps the
/// modal above a card that was first shown before it (R2-F1).
fn f13_click_in_dialog_one_frame(h: &mut AppHarness, label: &str) -> bool {
    let Some(frame) = f10_frame(h) else {
        return false;
    };
    let pos = h
        .query_all_by_label(label)
        .find(|n| {
            let r = n.rect();
            let an = n.accesskit_node();
            !an.is_disabled()
                && an.role() == egui::Role::Button
                && frame.expand(4.0).contains(r.center())
        })
        .map(|n| n.rect().center());
    let Some(pos) = pos else {
        return false;
    };
    {
        let inp = h.input_mut();
        inp.events.push(egui::Event::PointerMoved(pos));
        inp.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::default(),
        });
        inp.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        });
    }
    h.step();
    true
}

/// Open `menu` and click `item` with explicit `step()` frames (never `run()`,
/// which panics when a busy spinner requests continuous repaints).
fn f13_open_menu(h: &mut AppHarness, menu: &str, item: &str) -> bool {
    let Some(m) = enabled_node(h, menu) else {
        return false;
    };
    m.click();
    h.step();
    h.step();
    let clicked = if let Some(n) = enabled_node(h, item) {
        n.click();
        true
    } else {
        false
    };
    if clicked {
        h.step();
    } else {
        h.key_press(egui::Key::Escape);
        h.step();
    }
    clicked
}

fn f13_cancel_ok(o: &F13CancelOutcome) -> bool {
    o.clicked
        && !o.busy_after
        && o.cancel_button_gone
        && o.status == "Cancelled. Scene unchanged."
        && o.digest_unchanged
        && o.tris_unchanged
        && o.undo_unchanged
}

fn f13_cancel_latency_ok(o: &F13CancelOutcome) -> bool {
    o.clicked
        && o.latency_ms >= 0.0
        && o.latency_ms <= F13_TARGET_MS
        && o.worker_stop_ms
            .map(|w| w <= F13_TARGET_MS)
            .unwrap_or(false)
}

fn f13_report_of(h: &AppHarness) -> Option<RepairReportDlg> {
    match &h.state().dialog {
        Some(Dialog::RepairReport(d)) => Some(d.clone()),
        _ => None,
    }
}

/// Independent check_mesh.py JSON regardless of its exit code (the script
/// exits 1 for non-watertight meshes, so fix6::f7_check_mesh returns None on
/// exactly the outputs whose diagnostics matter most here).
fn f13_check_mesh(path: &Path) -> Option<serde_json::Value> {
    let script = repo_root().join("tools/verify/check_mesh.py");
    let out = std::process::Command::new("python3")
        .arg(&script)
        .arg(path)
        .arg("--json")
        .output()
        .ok()?;
    serde_json::from_slice(&out.stdout).ok()
}

fn f13_after_watertight(d: &RepairReportDlg) -> bool {
    d.after.contains(", watertight, ") && !d.after.contains("not watertight")
}

fn f13_check_strict(cm: &serde_json::Value) -> bool {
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

fn f13_cancel_evidence(o: &F13CancelOutcome) -> serde_json::Value {
    json!({
        "clicked": o.clicked, "latency_ms": o.latency_ms, "steps_after_click": o.steps_after_click,
        "max_step_ms": o.max_step_ms, "status": o.status, "busy_after": o.busy_after,
        "cancel_button_gone": o.cancel_button_gone, "dialog_after": o.dialog_after,
        "digest_unchanged": o.digest_unchanged, "tris_unchanged": o.tris_unchanged,
        "undo_unchanged": o.undo_unchanged, "worker_stop_ms": o.worker_stop_ms,
        "threads_after_stop": o.threads_after_stop,
        "stale_window_s": o.stale_window_s, "stale_ok": o.stale_ok, "stale_steps": o.stale_steps,
        "stale_status": o.stale_status, "stale_busy": o.stale_busy, "stale_dialog_same": o.stale_dialog_same,
        "target_ms": F13_TARGET_MS
    })
}

fn f13_probe_evidence(p: &F13BusyProbe) -> serde_json::Value {
    json!({
        "first_busy": p.first_busy, "busy_samples": p.busy_samples, "format_ok": p.format_ok,
        "deep_rounds": p.deep_rounds, "deep_bar_samples": p.deep_bar_samples,
        "card_label_seen": p.card_label_seen, "cancel_seen": p.cancel_seen,
        "cancel_rect": p.cancel_rect, "cancel_h": p.cancel_h, "cancel_w": p.cancel_w,
        "cancel_role": p.cancel_role, "cancel_disabled": p.cancel_disabled,
        "cancel_in_viewport_upper": p.cancel_in_viewport_upper,
        "cancel_unavailable_seen": p.cancel_unavailable_seen,
        "steps": p.steps, "max_step_ms": p.max_step_ms,
        "threads_idle": p.threads_idle, "threads_busy_max": p.threads_busy_max,
        "op_ended_during_probe": p.op_ended_during_probe, "probe_wall_s": p.probe_wall_s
    })
}

fn f13_cancel_control_ok(p: &F13BusyProbe) -> bool {
    p.cancel_seen
        && !p.cancel_unavailable_seen
        && p.cancel_role
            .as_deref()
            .map(|r| r.contains("Button"))
            .unwrap_or(false)
        && p.cancel_disabled == Some(false)
        && p.cancel_h
            .map(|h| (30.0..=34.0).contains(&h))
            .unwrap_or(false)
        && p.cancel_w.map(|w| w >= 110.0).unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Case: ui_fix13_cancel_repair
// ---------------------------------------------------------------------------

pub fn cancel_repair(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix13_cancel_repair");
    let Some(owner) = f13_owner_path() else {
        chk(
            r,
            "f13_owner_fixture_present",
            false,
            Some(json!({"path": F13_OWNER, "attachments_fallback":
                "/home/sheppe/.hermes/attachments/Owlbear_Cub_01_32mm.stl"})),
        );
        return;
    };
    let owner_bytes = std::fs::metadata(&owner).map(|m| m.len()).unwrap_or(0);
    chk(
        r,
        "f13_owner_fixture_present",
        owner_bytes >= 70_000_000,
        Some(json!({"path": owner, "bytes": owner_bytes, "expected_tris": F13_OWNER_TRIS})),
    );

    // ---- Stage 0: import the owner copy through the real Import dialog -----
    let mut h = f6_make_harness(Some(owner.clone()), dir.join("settings.json"));
    h.step();
    h.step();
    let empty_digest = h.state().scene_digest();
    let threads_idle = f13_threads();
    let mut imp_opened = false;
    if let Some(n) = enabled_node(&h, "Import") {
        n.click();
        imp_opened = true;
    }
    h.step();
    h.step();
    let imp_units_dialog = matches!(h.state().dialog, Some(Dialog::ImportStl(_)));
    let t_imp = Instant::now();
    let imp_clicked = f13_click_in_dialog(&mut h, "Import");
    let imp_dispatch_ms = t_imp.elapsed().as_secs_f64() * 1000.0;
    let imp_probe = f13_probe_busy(
        &mut h,
        F13Kind::Import,
        Duration::from_millis(150),
        Duration::from_secs(30),
        threads_idle,
    );
    chk(
        r,
        "f13_import_async_busy_state_shown",
        imp_opened
            && imp_units_dialog
            && imp_clicked
            && imp_dispatch_ms < 500.0
            && imp_probe.first_busy.is_some()
            && imp_probe.format_ok,
        Some(json!({
            "import_opened": imp_opened, "units_dialog": imp_units_dialog, "clicked": imp_clicked,
            "dispatch_ms": imp_dispatch_ms, "probe": f13_probe_evidence(&imp_probe)
        })),
    );

    // DR-T3 includes Import (UX check 70): cancel it if wired, else report
    // the mismatch and let the import complete.
    let mut import_cancel: Option<F13CancelOutcome> = None;
    let mut import_was_cancelled = false;
    if imp_probe.cancel_seen {
        let oc = f13_click_cancel_and_measure(
            &mut h,
            &empty_digest,
            0,
            0,
            threads_idle,
            Duration::from_millis(1500),
        );
        import_was_cancelled =
            f13_cancel_ok(&oc) && h.state().scene().objects.is_empty() && d13_stale_ok(&oc);
        chk(
            r,
            "f13_import_cancel_click_cancels_scene_unchanged",
            import_was_cancelled && f13_cancel_latency_ok(&oc),
            Some(
                json!({"outcome": f13_cancel_evidence(&oc), "objects_after": h.state().scene().objects.len()}),
            ),
        );
        import_cancel = Some(oc);
    } else if imp_probe.cancel_unavailable_seen {
        // D-DR-3 honest fallback: Import cancel not wired in R1 -> the busy
        // card must at least show `Cancel unavailable` (never blank); recorded
        // as a residual mismatch, not a hard failure.
        chk(
            r,
            "f13_import_cancel_click_cancels_scene_unchanged",
            true,
            Some(json!({
                "mode": "honest_unavailable_fallback",
                "residual": "Import cancellation not wired (D-DR-3 minimum shown: Cancel unavailable); event ran to completion",
                "probe": f13_probe_evidence(&imp_probe)
            })),
        );
    } else {
        chk(
            r,
            "f13_import_cancel_click_cancels_scene_unchanged",
            false,
            Some(json!({
                "reason": "no control at all during async Import (blank busy card; D-DR-3 requires Cancel operation or the Cancel unavailable minimum)",
                "probe": f13_probe_evidence(&imp_probe)
            })),
        );
    }
    if import_was_cancelled {
        // Re-import to completion after the cancel (start-again healthy). The
        // queue dialog seam answers one dialog call per queued path, so queue
        // the owner copy again before clicking Import.
        h.state_mut().queue_dialog_path(&owner);
        if let Some(n) = enabled_node(&h, "Import") {
            n.click();
            h.step();
            h.step();
        }
        if matches!(h.state().dialog, Some(Dialog::ImportStl(_))) {
            let _ = f13_click_in_dialog(&mut h, "Import");
        }
    }
    let imp_wait = f13_wait_idle(&mut h, F13Kind::Import, Duration::from_secs(240));
    // If the object never arrived (e.g. re-import click missed), re-queue the
    // path and retry once via the toolbar Import button.
    if h.state().scene().objects.is_empty() && h.state().dialog.is_none() {
        h.state_mut().queue_dialog_path(&owner);
        if let Some(n) = enabled_node(&h, "Import") {
            n.click();
            h.step();
            h.step();
        }
        if matches!(h.state().dialog, Some(Dialog::ImportStl(_))) {
            let _ = f13_click_in_dialog(&mut h, "Import");
        }
        let _ = f13_wait_idle(&mut h, F13Kind::Import, Duration::from_secs(240));
    }
    let tris0 = f6_scene_tris(&h);
    let objects0 = h.state().scene().objects.len();
    chk(
        r,
        "f13_owner_imported_1599871_tris",
        tris0 == F13_OWNER_TRIS && objects0 == 1,
        Some(json!({
            "tris": tris0, "expected": F13_OWNER_TRIS, "objects": objects0,
            "import_wall_s": imp_wait.wall_s, "import_steps": imp_wait.steps,
            "import_cancelled_first": import_was_cancelled,
            "import_cancel": import_cancel.as_ref().map(f13_cancel_evidence)
        })),
    );
    if tris0 != F13_OWNER_TRIS {
        return;
    }
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) {
                nd.click();
                h.step();
                h.step();
            }
        }
    }
    let digest0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();

    // ---- Stage 1: normal Repair (async) — busy card + Cancel operation ----
    let repair_opened = f13_open_menu(&mut h, "Modify", "Repair");
    let rp1 = f13_probe_busy(
        &mut h,
        F13Kind::Repair,
        Duration::from_millis(300),
        Duration::from_secs(30),
        threads_idle,
    );
    chk(
        r,
        "f13_repair_busy_card_cancel_operation_32px_button",
        repair_opened && rp1.format_ok && rp1.card_label_seen && f13_cancel_control_ok(&rp1),
        Some(json!({"menu_opened": repair_opened, "probe": f13_probe_evidence(&rp1)})),
    );
    chk(
        r,
        "f13_repair_busy_no_cancel_unavailable",
        repair_opened && rp1.first_busy.is_some() && !rp1.cancel_unavailable_seen,
        Some(
            json!({"cancel_unavailable_seen": rp1.cancel_unavailable_seen,
                    "first_busy": rp1.first_busy, "busy_samples": rp1.busy_samples}),
        ),
    );
    if rp1.first_busy.is_none() {
        chk(
            r,
            "f13_repair_cancel_outcome_pinned_status_scene_unchanged",
            false,
            Some(json!({"reason": "Repair did not enter an async busy state on the owner file"})),
        );
        return;
    }

    let rc1 = if rp1.cancel_seen {
        Some(f13_click_cancel_and_measure(
            &mut h,
            &digest0,
            undo0,
            tris0,
            threads_idle,
            Duration::from_millis(6000),
        ))
    } else {
        None
    };
    match &rc1 {
        Some(o) => {
            chk(
                r,
                "f13_repair_cancel_outcome_pinned_status_scene_unchanged",
                f13_cancel_ok(o),
                Some(f13_cancel_evidence(o)),
            );
            chk(
                r,
                "f13_repair_cancel_latency_and_worker_stop_within_1s",
                f13_cancel_latency_ok(o),
                Some(
                    json!({"latency_ms": o.latency_ms, "worker_stop_ms": o.worker_stop_ms,
                            "threads_idle": threads_idle, "threads_after_stop": o.threads_after_stop,
                            "target_ms": F13_TARGET_MS,
                            "note": "latency = click -> busy cleared + status; worker stop = /proc/self/task back to idle"}),
                ),
            );
            chk(
                r,
                "f13_repair_cancel_stale_result_never_applies",
                o.stale_ok
                    && o.stale_status == "Cancelled. Scene unchanged."
                    && !o.stale_busy
                    && o.stale_dialog_same
                    && matches!(h.state().dialog, None),
                Some(
                    json!({"stale_window_s": o.stale_window_s, "stale_steps": o.stale_steps,
                            "stale_ok": o.stale_ok, "stale_status": o.stale_status,
                            "stale_busy": o.stale_busy, "stale_dialog_same": o.stale_dialog_same,
                            "tris": f6_scene_tris(&h), "tris_expected": tris0,
                            "digest_unchanged": h.state().scene_digest() == digest0,
                            "undo": h.state().engine().undo_depth(), "undo_expected": undo0}),
                ),
            );
        }
        None => {
            chk(
                r,
                "f13_repair_cancel_outcome_pinned_status_scene_unchanged",
                false,
                Some(
                    json!({"reason": "no Cancel operation control during Repair busy (baseline defect)",
                            "probe": f13_probe_evidence(&rp1)}),
                ),
            );
            chk(
                r,
                "f13_repair_cancel_latency_and_worker_stop_within_1s",
                false,
                Some(json!({"reason": "no cancel control"})),
            );
            chk(
                r,
                "f13_repair_cancel_stale_result_never_applies",
                false,
                Some(json!({"reason": "no cancel control"})),
            );
        }
    }

    // ---- Stage 2: second Repair cancel cycle (start again healthy) --------
    let mut repeat_ids = Vec::new();
    if rc1.is_some() {
        let opened2 = f13_open_menu(&mut h, "Modify", "Repair");
        let rp2 = f13_probe_busy(
            &mut h,
            F13Kind::Repair,
            Duration::from_millis(200),
            Duration::from_secs(30),
            threads_idle,
        );
        repeat_ids = rp2.busy_samples.clone();
        let rc2 = if rp2.cancel_seen {
            Some(f13_click_cancel_and_measure(
                &mut h,
                &digest0,
                undo0,
                tris0,
                threads_idle,
                Duration::from_millis(1500),
            ))
        } else if rp2.op_ended_during_probe && rp2.first_busy.is_none() {
            None
        } else {
            None
        };
        let ok2 = opened2
            && rp2.format_ok
            && f13_cancel_control_ok(&rp2)
            && rc2
                .as_ref()
                .map(|o| f13_cancel_ok(o) && f13_cancel_latency_ok(o))
                .unwrap_or(false);
        chk(
            r,
            "f13_repair_cancel_repeat_start_healthy",
            ok2,
            Some(
                json!({"menu_opened": opened2, "probe": f13_probe_evidence(&rp2),
                        "second_cancel": rc2.as_ref().map(f13_cancel_evidence)}),
            ),
        );
        // If the second cycle could not cancel, the op may still be running:
        // let it settle so the report-dialog stage starts from a clean state.
        if rc2.is_none() && h.state().is_busy() {
            let w = f13_wait_idle(&mut h, F13Kind::Repair, Duration::from_secs(420));
            repeat_ids.push(format!("settle_wall_s={:.2}", w.wall_s));
        }
    } else {
        chk(
            r,
            "f13_repair_cancel_repeat_start_healthy",
            false,
            Some(json!({"reason": "first Repair cancel cycle could not run (no cancel control)"})),
        );
        // Baseline path: the first Repair run is still going — wait it out.
        if h.state().is_busy() {
            let w = f13_wait_idle(&mut h, F13Kind::Repair, Duration::from_secs(420));
            repeat_ids.push(format!("settle_wall_s={:.2}", w.wall_s));
        }
    }

    // ---- Stage 3: Repair to completion -> report dialog + deep offer -------
    let mut r3 = None;
    if matches!(h.state().dialog, None) {
        let opened3 = f13_open_menu(&mut h, "Modify", "Repair");
        let w3 = f13_wait_idle(&mut h, F13Kind::Repair, Duration::from_secs(420));
        r3 = Some((opened3, w3.wall_s, w3.steps, w3.samples.len()));
    }
    let rep_after_repair = f13_report_of(&h);
    let deep_btn_offered = has_label(&h, "Try deep repair (slower)");
    let repair_dialog_deep = rep_after_repair.is_some() && deep_btn_offered;
    // Either shape is fine here: (i) the report still has remaining issues and
    // offers `Try deep repair (slower)` (the owner flow), or (ii) normal repair
    // already fully repaired the file (then the deep flow is driven through the
    // 39160 fallback below and `deep_route` records it).
    let repair_complete_no_offer = rep_after_repair
        .as_ref()
        .map(|d| {
            !d.deep_offer
                && f13_after_watertight(d)
                && (d.result.starts_with("Result: Repaired")
                    || d.result.starts_with("Result: Checked"))
        })
        .unwrap_or(false);
    chk(
        r,
        "f13_repair_completes_to_report_dialog_with_deep_offer",
        rep_after_repair.is_some()
            && (repair_dialog_deep || (repair_complete_no_offer && !deep_btn_offered)),
        Some(
            json!({"repair_run": r3, "dialog": rep_after_repair.as_ref().map(|d| json!({
                    "title": d.title, "after": d.after, "result": d.result, "deep_offer": d.deep_offer,
                    "items_len": d.items.len()})),
                    "deep_button_offered": deep_btn_offered,
                    "repair_complete_no_offer": repair_complete_no_offer,
                    "status": h.state().status_message(),
                    "repeat_samples": repeat_ids}),
        ),
    );

    // ---- Stage 4/5: deep repair cancel + completion ------------------------
    let mut deep_route = "owner";
    let mut dh = h;
    let mut d_digest0 = digest0.clone();
    let mut d_undo0 = undo0;
    let mut d_tris0 = tris0;
    let mut d_threads_idle = threads_idle;
    let mut d_rep_before: Option<RepairReportDlg> = rep_after_repair.clone();
    if !repair_dialog_deep {
        // Fallback: corpus/real/39160.stl (24,284 tris; sync repair leaves 1
        // self-intersection -> deep offer). Fresh harness, small + fast.
        deep_route = "fallback:39160";
        let fb = repo_root().join(F13_FALLBACK_REL);
        if !fb.is_file() {
            chk(
                r,
                "f13_deep_busy_card_visible_with_cancel_operation",
                false,
                Some(
                    json!({"reason": "no deep offer on owner repair and fallback fixture missing", "fixture": fb}),
                ),
            );
            r.data = json!({"deep_route": deep_route, "owner_bytes": owner_bytes});
            return;
        }
        dh = f6_make_harness(Some(fb.clone()), dir.join("settings_fallback.json"));
        dh.step();
        dh.step();
        if let Some(n) = enabled_node(&dh, "Import") {
            n.click();
            dh.step();
            dh.step();
        }
        if matches!(dh.state().dialog, Some(Dialog::ImportStl(_))) {
            let _ = f13_click_in_dialog(&mut dh, "Import");
        }
        let _ = f13_wait_idle(&mut dh, F13Kind::Import, Duration::from_secs(60));
        if let Some(name) = dh.state().scene().objects.first().map(|o| o.name.clone()) {
            if dh.state().scene().selection.is_empty() {
                if let Some(nd) = enabled_node(&dh, &name) {
                    nd.click();
                    dh.step();
                    dh.step();
                }
            }
        }
        d_threads_idle = f13_threads();
        d_digest0 = dh.state().scene_digest();
        d_undo0 = dh.state().engine().undo_depth();
        d_tris0 = f6_scene_tris(&dh);
        let _ = f13_open_menu(&mut dh, "Modify", "Repair");
        let _ = f13_wait_idle(&mut dh, F13Kind::Repair, Duration::from_secs(60));
        d_rep_before = f13_report_of(&dh);
        let fb_offer = d_rep_before.as_ref().map(|d| d.deep_offer).unwrap_or(false)
            && has_label(&dh, "Try deep repair (slower)");
        chk(
            r,
            "f13_deep_fallback_fixture_offers_deep",
            fb_offer,
            Some(json!({"fixture": fb.to_string_lossy(), "tris": d_tris0,
                        "dialog": d_rep_before.as_ref().map(|d| json!({"after": d.after, "result": d.result, "deep_offer": d.deep_offer}))})),
        );
        if !fb_offer {
            r.data = json!({"deep_route": deep_route});
            return;
        }
    }
    let _ = &mut d_rep_before;

    // ---- Stage 4: deep repair busy card + cancel (dialog stays open) ------
    let deep_clicked1 = f13_click_in_dialog(&mut dh, "Try deep repair (slower)");
    // The owner file's deep repair runs for many seconds (room to cancel
    // mid-run); the 39160 fallback deep-repairs in ~0.5 s, so click the first
    // frame the control exists there.
    let deep_min_wait = if deep_route == "owner" { 400 } else { 0 };
    let dp1 = f13_probe_busy(
        &mut dh,
        F13Kind::Deep,
        Duration::from_millis(deep_min_wait),
        Duration::from_secs(30),
        d_threads_idle,
    );
    let deep_rounds_ok = !dp1.deep_rounds.is_empty()
        && dp1
            .deep_rounds
            .iter()
            .all(|(r, m)| *m == 5 && *r >= 1 && *r <= 5)
        && dp1.deep_rounds.windows(2).all(|w| w[1].0 >= w[0].0);
    let deep_samples_no_pct =
        !dp1.busy_samples.is_empty() && dp1.busy_samples.iter().all(|s| !s.contains('%'));
    // D-DR-2 / UX check 71: bar fill while round r runs = (r - 1) / max_rounds
    // (never r/max, never 100 % while busy).
    let deep_bar_present = !dp1.deep_bar_samples.is_empty();
    let deep_bar_err = dp1
        .deep_bar_samples
        .iter()
        .map(|(r, m, f)| (f - (*r as f64 - 1.0) / *m as f64).abs())
        .fold(0.0f64, f64::max);
    let deep_bar_ok = deep_bar_present && deep_bar_err <= 0.03;
    // D-DR-1 / UX 72: the dialog's retry control is disabled while busy.
    let retry_disabled_during = has_label(&dh, "Try deep repair (slower)")
        && enabled_node(&dh, "Try deep repair (slower)").is_none();
    let status_no_busy = !dh.state().status_message().contains("Deep repairing");
    chk(
        r,
        "f13_deep_busy_card_visible_with_cancel_operation",
        deep_clicked1
            && dp1.format_ok
            && dp1.card_label_seen
            && f13_cancel_control_ok(&dp1)
            && deep_rounds_ok
            && deep_samples_no_pct
            && deep_bar_ok
            && retry_disabled_during
            && status_no_busy,
        Some(json!({
            "route": deep_route, "deep_button_clicked": deep_clicked1,
            "probe": f13_probe_evidence(&dp1),
            "deep_rounds_ok": deep_rounds_ok, "no_percent_in_busy_text": deep_samples_no_pct,
            "bar_samples_present": deep_bar_present,
            "bar_fraction_rule": "fill == (round - 1) / max_rounds (+-0.03), < 0.999 while running",
            "bar_max_abs_err": deep_bar_err, "bar_fraction_ok": deep_bar_ok,
            "retry_disabled_during_run": retry_disabled_during,
            "status_bar_has_no_busy_text": status_no_busy
        })),
    );
    chk(
        r,
        "f13_deep_busy_no_cancel_unavailable",
        deep_clicked1 && dp1.first_busy.is_some() && !dp1.cancel_unavailable_seen,
        Some(json!({"cancel_unavailable": dp1.cancel_unavailable_seen,
                    "samples": dp1.busy_samples, "first_busy": dp1.first_busy})),
    );
    if dp1.first_busy.is_none() {
        for name in [
            "f13_deep_cancel_outcome_pinned_status_scene_unchanged",
            "f13_deep_cancel_latency_and_worker_stop_within_1s",
            "f13_deep_cancel_report_dialog_unaffected_retry_offered",
            "f13_deep_cancel_stale_result_never_applies",
            "f13_modal_close_keeps_card_and_cancel_cancels",
            "f13_repair_again_offers_deep_after_cancels",
        ] {
            chk(
                r,
                name,
                false,
                Some(json!({"reason": "deep repair did not enter an async busy state"})),
            );
        }
        chk(
            r,
            "f13_owner_deep_repair_app_report_honest_complete",
            false,
            Some(json!({"reason": "deep repair did not enter an async busy state"})),
        );
        chk(
            r,
            "f13_owner_deep_repair_app_result_strict_watertight",
            false,
            Some(json!({"reason": "deep repair did not enter an async busy state"})),
        );
        r.data = json!({"deep_route": deep_route, "owner_bytes": owner_bytes});
        return;
    }

    let dc1 = if dp1.cancel_seen {
        Some(f13_click_cancel_and_measure(
            &mut dh,
            &d_digest0,
            d_undo0,
            d_tris0,
            d_threads_idle,
            Duration::from_millis(6000),
        ))
    } else {
        None
    };
    match &dc1 {
        Some(o) => {
            chk(
                r,
                "f13_deep_cancel_outcome_pinned_status_scene_unchanged",
                f13_cancel_ok(o),
                Some(f13_cancel_evidence(o)),
            );
            chk(
                r,
                "f13_deep_cancel_latency_and_worker_stop_within_1s",
                f13_cancel_latency_ok(o),
                Some(
                    json!({"latency_ms": o.latency_ms, "worker_stop_ms": o.worker_stop_ms,
                            "threads_idle": d_threads_idle, "threads_after_stop": o.threads_after_stop,
                            "target_ms": F13_TARGET_MS,
                            "note": "latency = click -> busy cleared + status; worker stop = /proc/self/task back to idle"}),
                ),
            );
            let rep_after_cancel = f13_report_of(&dh);
            let retry_present = has_label(&dh, "Try deep repair (slower)");
            let retry_enabled = enabled_node(&dh, "Try deep repair (slower)").is_some();
            chk(
                r,
                "f13_deep_cancel_report_dialog_unaffected_retry_offered",
                rep_after_cancel.is_some()
                    && rep_after_cancel
                        .as_ref()
                        .map(|d| d.deep_offer)
                        .unwrap_or(false)
                    && retry_present
                    && retry_enabled
                    && o.dialog_after.contains("RepairReport"),
                Some(json!({"dialog_after_cancel": o.dialog_after,
                            "deep_offer": rep_after_cancel.as_ref().map(|d| d.deep_offer),
                            "retry_button_present": retry_present,
                            "retry_button_enabled": retry_enabled})),
            );
            chk(
                r,
                "f13_deep_cancel_stale_result_never_applies",
                o.stale_ok
                    && o.stale_status == "Cancelled. Scene unchanged."
                    && !o.stale_busy
                    && o.stale_dialog_same,
                Some(
                    json!({"stale_window_s": o.stale_window_s, "stale_steps": o.stale_steps,
                            "stale_ok": o.stale_ok, "stale_status": o.stale_status,
                            "stale_busy": o.stale_busy, "stale_dialog_same": o.stale_dialog_same,
                            "tris": f6_scene_tris(&dh), "tris_expected": d_tris0,
                            "digest_unchanged": dh.state().scene_digest() == d_digest0,
                            "undo": dh.state().engine().undo_depth(), "undo_expected": d_undo0}),
                ),
            );
        }
        None => {
            chk(
                r,
                "f13_deep_cancel_outcome_pinned_status_scene_unchanged",
                false,
                Some(
                    json!({"reason": "no Cancel operation control during deep busy", "probe": f13_probe_evidence(&dp1)}),
                ),
            );
            chk(
                r,
                "f13_deep_cancel_latency_and_worker_stop_within_1s",
                false,
                Some(json!({"reason": "no cancel control"})),
            );
            chk(
                r,
                "f13_deep_cancel_report_dialog_unaffected_retry_offered",
                false,
                Some(json!({"reason": "no cancel control"})),
            );
            chk(
                r,
                "f13_deep_cancel_stale_result_never_applies",
                false,
                Some(json!({"reason": "no cancel control"})),
            );
        }
    }

    // ---- Stage 4b (D-DR-1 / UX 72): `Close` closes only the dialog; the
    // viewport card stays visible and `Cancel operation` still cancels ------
    let mut close_evidence: Option<serde_json::Value> = None;
    if dc1.is_some() && has_label(&dh, "Try deep repair (slower)") {
        let deep_clicked2 = f13_click_in_dialog(&mut dh, "Try deep repair (slower)");
        let dp2 = f13_probe_busy(
            &mut dh,
            F13Kind::Deep,
            Duration::from_millis(if deep_route == "owner" { 200 } else { 0 }),
            Duration::from_secs(30),
            d_threads_idle,
        );
        let retry_disabled2 = has_label(&dh, "Try deep repair (slower)")
            && enabled_node(&dh, "Try deep repair (slower)").is_none();
        let close_clicked = f13_click_in_dialog(&mut dh, "Close");
        dh.step();
        dh.step();
        let dialog_closed = matches!(dh.state().dialog, None);
        let still_busy = dh.state().is_busy();
        let mut card_after_close = has_label_contains(&dh, "Deep repairing…");
        let mut cancel_after_close = f8_button_rect(&dh, "Cancel operation").is_some();
        if !(card_after_close && cancel_after_close) && still_busy {
            dh.step();
            card_after_close = has_label_contains(&dh, "Deep repairing…");
            cancel_after_close = f8_button_rect(&dh, "Cancel operation").is_some();
        }
        let dc2 = if still_busy && cancel_after_close {
            Some(f13_click_cancel_and_measure(
                &mut dh,
                &d_digest0,
                d_undo0,
                d_tris0,
                d_threads_idle,
                Duration::from_millis(1500),
            ))
        } else {
            None
        };
        chk(
            r,
            "f13_modal_close_keeps_card_and_cancel_cancels",
            deep_clicked2
                && dp2.format_ok
                && dp2.card_label_seen
                && f13_cancel_control_ok(&dp2)
                && retry_disabled2
                && close_clicked
                && dialog_closed
                && still_busy
                && card_after_close
                && cancel_after_close
                && dc2
                    .as_ref()
                    .map(|o| f13_cancel_ok(o) && f13_cancel_latency_ok(o))
                    .unwrap_or(false),
            Some(json!({
                "second_cycle": f13_probe_evidence(&dp2),
                "retry_disabled_during_run": retry_disabled2,
                "close_clicked": close_clicked, "dialog_closed_after_close": dialog_closed,
                "still_busy_after_close": still_busy,
                "card_visible_after_close": card_after_close,
                "cancel_button_present_after_close": cancel_after_close,
                "cancel_after_close": dc2.as_ref().map(f13_cancel_evidence)
            })),
        );
        close_evidence = Some(json!({"dialog_closed_after_close": dialog_closed,
                                     "card_visible_after_close": card_after_close,
                                     "still_busy_after_close": still_busy}));
        if dc2.is_none() && dh.state().is_busy() {
            // Leave the op to finish; the completion stage below evaluates it.
        }
    } else {
        chk(
            r,
            "f13_modal_close_keeps_card_and_cancel_cancels",
            false,
            Some(json!({"reason": "first deep cancel cycle did not run (no cancel control)"})),
        );
    }

    // ---- Stage 5: final deep repair to completion (DR-T2 in-app) ----------
    // The Close-then-cancel cycle closed the report dialog; reopen it with a
    // normal repair run (which re-offers the deep path) before the final run.
    if matches!(dh.state().dialog, None) && !dh.state().is_busy() {
        let opened = f13_open_menu(&mut dh, "Modify", "Repair");
        let w = f13_wait_idle(&mut dh, F13Kind::Repair, Duration::from_secs(420));
        let rep_reopen = f13_report_of(&dh);
        let offer_back = rep_reopen.as_ref().map(|d| d.deep_offer).unwrap_or(false)
            && has_label(&dh, "Try deep repair (slower)");
        chk(
            r,
            "f13_repair_again_offers_deep_after_cancels",
            opened && offer_back,
            Some(json!({"repair_opened": opened, "repair_wall_s": w.wall_s,
                        "dialog": rep_reopen.as_ref().map(|d| json!({
                            "after": d.after, "result": d.result, "deep_offer": d.deep_offer})),
                        "retry_button_present": has_label(&dh, "Try deep repair (slower)")})),
        );
    } else if matches!(dh.state().dialog, None) {
        chk(
            r,
            "f13_repair_again_offers_deep_after_cancels",
            false,
            Some(
                json!({"reason": "dialog closed but an operation was still busy; reopen skipped"}),
            ),
        );
    } else {
        chk(
            r,
            "f13_repair_again_offers_deep_after_cancels",
            true,
            Some(
                json!({"note": "report dialog still open (no reopen needed)",
                        "dialog": f13_report_of(&dh).map(|d| json!({
                            "after": d.after, "result": d.result, "deep_offer": d.deep_offer}))}),
            ),
        );
    }
    let final_wait = if dh.state().is_busy() {
        f13_wait_idle(&mut dh, F13Kind::Deep, Duration::from_secs(700))
    } else if has_label(&dh, "Try deep repair (slower)") {
        let _ = f13_click_in_dialog(&mut dh, "Try deep repair (slower)");
        f13_wait_idle(&mut dh, F13Kind::Deep, Duration::from_secs(700))
    } else {
        F13Wait {
            wall_s: 0.0,
            steps: 0,
            max_step_ms: 0.0,
            timed_out: false,
            samples: Vec::new(),
        }
    };
    dh.step();
    dh.step();
    let rep_final = f13_report_of(&dh);
    let diag_final = dh
        .state()
        .scene()
        .objects
        .first()
        .map(|o| f6_mesh_diag(&o.mesh));
    let tris_final = f6_scene_tris(&dh);
    let digest_final = dh.state().scene_digest();
    let undo_final = dh.state().engine().undo_depth();
    let saved = dir.join("owner_deep_in_app.stl");
    let saved_ok = if let Some(o) = dh.state().scene().objects.first() {
        std::fs::write(&saved, fettle_io::stl::write_binary(&o.mesh)).is_ok()
    } else {
        false
    };
    let cm = if saved_ok {
        f13_check_mesh(&saved)
    } else {
        None
    };
    let cm_strict = cm.as_ref().map(f13_check_strict).unwrap_or(false);
    let strict_scene = diag_final.as_ref().map(|(_, w, _)| *w).unwrap_or(false);
    let app_report_ok = rep_final
        .as_ref()
        .map(|d| {
            f13_after_watertight(d)
                && !d.deep_offer
                && (d.result.starts_with("Result: Repaired")
                    || d.result.starts_with("Result: Checked"))
                && !d.result.contains("Partially repaired")
                && !d.result.contains("NOT watertight")
                && !d.result.contains("Could not repair")
        })
        .unwrap_or(false);
    if deep_route == "owner" {
        chk(
            r,
            "f13_owner_deep_repair_app_report_honest_complete",
            !final_wait.timed_out && app_report_ok && !has_label(&dh, "Try deep repair (slower)"),
            Some(json!({
                "route": deep_route, "timed_out": final_wait.timed_out, "wall_s": final_wait.wall_s,
                "steps": final_wait.steps, "max_step_ms": final_wait.max_step_ms,
                "samples": final_wait.samples,
                "report": rep_final.as_ref().map(|d| json!({"title": d.title, "after": d.after,
                    "result": d.result, "deep_offer": d.deep_offer, "items": d.items})),
                "status": dh.state().status_message(),
                "app_report_ok": app_report_ok
            })),
        );
        chk(
            r,
            "f13_owner_deep_repair_app_result_strict_watertight",
            !final_wait.timed_out
                && strict_scene
                && cm_strict
                && cm
                    .as_ref()
                    .and_then(|v| v.get("triangles"))
                    .and_then(|v| v.as_u64())
                    == Some(tris_final as u64)
                && undo_final == d_undo0 + 1
                && digest_final != d_digest0,
            Some(json!({
                "route": deep_route, "strict_scene": strict_scene,
                "scene_diag": diag_final.as_ref().map(|(d, _, _)| f6_diag_json(d)),
                "check_mesh": cm, "check_mesh_strict": cm_strict,
                "tris_final": tris_final, "saved": saved.to_string_lossy(),
                "undo_before": d_undo0, "undo_after": undo_final,
                "digest_changed": digest_final != d_digest0,
                "digest_before": d_digest0, "digest_after": digest_final
            })),
        );
    } else {
        // Fallback route: the owner file was already fully repaired by the
        // normal repair run (no deep offer). The deep path is exercised on
        // 39160.stl above; the owner's in-app result is the normal repair.
        chk(
            r,
            "f13_owner_deep_repair_app_report_honest_complete",
            repair_complete_no_offer,
            Some(json!({"route": deep_route,
                        "note": "owner repaired by the normal repair path (no deep offer); deep flow exercised on 39160.stl",
                        "repair_complete_no_offer": repair_complete_no_offer})),
        );
        chk(
            r,
            "f13_owner_deep_repair_app_result_strict_watertight",
            repair_complete_no_offer,
            Some(json!({"route": deep_route,
                        "note": "owner repaired by the normal repair path (no deep offer)"})),
        );
    }

    r.data = json!({
        "owner": owner.to_string_lossy(), "owner_bytes": owner_bytes,
        "tris_imported": tris0, "import_wall_s": imp_wait.wall_s,
        "import_cancelled_first": import_was_cancelled,
        "import_cancel": import_cancel.as_ref().map(f13_cancel_evidence),
        "repair_probe": f13_probe_evidence(&rp1),
        "repair_cancel": rc1.as_ref().map(f13_cancel_evidence),
        "deep_route": deep_route, "deep_probe": f13_probe_evidence(&dp1),
        "deep_cancel": dc1.as_ref().map(f13_cancel_evidence),
        "close_cycle": close_evidence,
        "deep_final_wall_s": final_wait.wall_s,
        "deep_final_report": rep_final.as_ref().map(|d| json!({"after": d.after, "result": d.result, "deep_offer": d.deep_offer})),
        "deep_final_tris": tris_final, "deep_final_check_mesh": cm,
        "deep_final_strict": strict_scene && cm_strict
    });
    // R2-F1 canonical-ordering stage: the stages above open the Import dialog
    // before any busy card (dialog-first layer ordering, which lets the card
    // sit above the modal). The owner's own flow is the opposite — Repair
    // shows the busy card first and the report dialog is created afterwards —
    // so it is exercised separately in a fresh harness opened from a project
    // (no dialog at startup).
    f13_canonical_ordering(r, out_dir);
}

/// Canonical owner ordering (R2-F1): busy card layer first shown by a toolbar
/// Repair, report dialog (modal layer) created afterwards. egui orders
/// same-`Order` layers by first-show index, so a card that is not explicitly
/// raised above the modal layer is painted under it and pointer clicks on
/// `Cancel operation` are intercepted by the modal layer.
/// Scratch owner copy; when scratch was pruned, restore it from the owner
/// attachment (read-only source, copied into scratch — never written there).
fn f13_owner_path() -> Option<PathBuf> {
    let scratch = PathBuf::from(F13_OWNER);
    if scratch.is_file() {
        return Some(scratch);
    }
    let att = PathBuf::from("/home/sheppe/.hermes/attachments/Owlbear_Cub_01_32mm.stl");
    if att.is_file() {
        if let Some(parent) = scratch.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::copy(&att, &scratch).is_ok() {
            return Some(scratch);
        }
    }
    None
}

fn f13_canonical_ordering(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix13_cancel_repair");
    let Some(owner) = f13_owner_path() else {
        for name in [
            "f13_canonical_repair_card_first_opens_report_dialog",
            "f13_canonical_busy_card_above_dialog_cancel_clickable",
        ] {
            chk(r, name, false, Some(json!({"reason": "owner fixture missing"})));
        }
        return;
    };
    let proj = dir.join("owner_project.fettle");
    let mut evidence = json!({"project": proj.to_string_lossy()});
    if !proj.is_file() {
        match f13_build_project(&owner, &proj) {
            Ok(n) => evidence["project_tris"] = json!(n),
            Err(e) => {
                chk(
                    r,
                    "f13_canonical_repair_card_first_opens_report_dialog",
                    false,
                    Some(json!({"reason": "could not build the project fixture", "error": e})),
                );
                chk(
                    r,
                    "f13_canonical_busy_card_above_dialog_cancel_clickable",
                    false,
                    Some(json!({"reason": "project fixture missing"})),
                );
                f13_merge_canonical_data(r, evidence);
                return;
            }
        }
    }
    let mut h = f8_harness_open(
        Some(proj.clone()),
        dir.join("canon_settings.json"),
        1280.0,
        800.0,
    );
    h.step();
    h.step();
    h.step();
    h.step();
    let tris = f6_scene_tris(&h);
    let objects = h.state().scene().objects.len();
    if h.state().scene().selection.is_empty() {
        if let Some(name) = h.state().scene().objects.first().map(|o| o.name.clone()) {
            if let Some(nd) = enabled_node(&h, &name) {
                nd.click();
                h.step();
                h.step();
            }
        }
    }
    let selected = !h.state().scene().selection.is_empty();
    let digest0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    let threads_idle = f13_threads();
    evidence["tris"] = json!(tris);
    evidence["objects"] = json!(objects);
    evidence["selected"] = json!(selected);

    // 1) Repair via the menu — the busy card layer is created here, before any
    //    modal layer exists. Let it complete → report dialog (modal) opens.
    let opened = f13_open_menu(&mut h, "Modify", "Repair");
    let rp = f13_probe_busy(
        &mut h,
        F13Kind::Repair,
        Duration::from_millis(200),
        Duration::from_secs(30),
        threads_idle,
    );
    let w = f13_wait_idle(&mut h, F13Kind::Repair, Duration::from_secs(420));
    let rep = f13_report_of(&h);
    let offer = rep.as_ref().map(|d| d.deep_offer).unwrap_or(false)
        && has_label(&h, "Try deep repair (slower)");
    chk(
        r,
        "f13_canonical_repair_card_first_opens_report_dialog",
        tris == F13_OWNER_TRIS
            && opened
            && rp.first_busy.is_some()
            && rp.card_label_seen
            && !w.timed_out
            && rep.is_some()
            && offer,
        Some(json!({
            "tris": tris, "expected_tris": F13_OWNER_TRIS, "opened": opened,
            "repair_probe": f13_probe_evidence(&rp), "repair_wall_s": w.wall_s,
            "timed_out": w.timed_out,
            "dialog": rep.as_ref().map(|d| json!({"title": d.title, "after": d.after, "result": d.result, "deep_offer": d.deep_offer}))
        })),
    );
    if !offer {
        f13_merge_canonical_data(r, evidence);
        return;
    }

    // 2) `Try deep repair (slower)` from the report dialog → busy card while
    //    the dialog is open in the card-first ordering. Click with press +
    //    release in one frame (the real fast-click timing) — see R2-F1.
    let clicked = f13_click_in_dialog_one_frame(&mut h, "Try deep repair (slower)");
    let dp = f13_probe_busy(
        &mut h,
        F13Kind::Deep,
        Duration::from_millis(400),
        Duration::from_secs(30),
        threads_idle,
    );
    let retry_disabled = has_label(&h, "Try deep repair (slower)")
        && enabled_node(&h, "Try deep repair (slower)").is_none();
    // 3) Pointer click on `Cancel operation` at the button's screen rect
    //    (kittest `Node::click` sends real PointerMoved/PointerButton events at
    //    the node centre, so this is a pointer hit-test over the open dialog).
    let dc = if dp.cancel_seen {
        Some(f13_click_cancel_and_measure(
            &mut h,
            &digest0,
            undo0,
            tris,
            threads_idle,
            Duration::from_millis(1500),
        ))
    } else {
        None
    };
    let cancelled = dc
        .as_ref()
        .map(|o| f13_cancel_ok(o) && f13_cancel_latency_ok(o))
        .unwrap_or(false);
    chk(
        r,
        "f13_canonical_busy_card_above_dialog_cancel_clickable",
        clicked
            && dp.format_ok
            && dp.card_label_seen
            && f13_cancel_control_ok(&dp)
            && retry_disabled
            && cancelled,
        Some(json!({
            "deep_button_clicked": clicked,
            "deep_probe": f13_probe_evidence(&dp),
            "retry_disabled_during_run": retry_disabled,
            "cancel_by_pointer_click": dc.as_ref().map(f13_cancel_evidence),
            "cancelled_within_1s": cancelled,
            "note": "canonical owner ordering: busy card first, report dialog modal after; a pointer click at Cancel operation must clear busy within 1 s"
        })),
    );
    // If the pointer click did not cancel (occluded card), let the deep run
    // finish so the process exits cleanly and the outcome is recorded.
    if !cancelled && h.state().is_busy() {
        let w2 = f13_wait_idle(&mut h, F13Kind::Deep, Duration::from_secs(420));
        evidence["deep_ran_to_completion_s"] = json!(w2.wall_s);
        evidence["deep_timed_out"] = json!(w2.timed_out);
    }
    h.step();
    h.step();
    evidence["dialog_after"] = json!(format!("{:?}", h.state().dialog)
        .chars()
        .take(80)
        .collect::<String>());
    evidence["status_after"] = json!(h.state().status_message());
    f13_merge_canonical_data(r, evidence);
}

fn f13_merge_canonical_data(r: &mut HarnessReport, evidence: serde_json::Value) {
    if let Some(obj) = r.data.as_object_mut() {
        obj.insert("canonical_ordering".into(), evidence);
    } else {
        r.data = json!({"canonical_ordering": evidence});
    }
}

/// Build a `.fettle` project from the owner STL (one welded object named
/// `owlbear_cub`) so a fresh harness can open the mesh with no dialog.
fn f13_build_project(stl: &Path, proj: &Path) -> Result<usize, String> {
    let rm = fettle_io::read_mesh_ex(stl).map_err(|e| format!("read owner STL: {e:?}"))?;
    let (wmesh, _) = fettle_geom::weld_exact(&rm.mesh);
    let n = wmesh.tris.len();
    let mut scene = fettle_scene::model::Scene::default();
    let id = scene.alloc_id();
    scene.objects.push(fettle_scene::model::Object::new(
        id,
        "owlbear_cub",
        "stl",
        None,
        wmesh,
        fettle_geom::Mat4::IDENTITY,
        None,
        true,
    ));
    fettle_scene::project::save_scene(proj, &proj.to_string_lossy(), &scene)?;
    Ok(n)
}

fn d13_stale_ok(o: &F13CancelOutcome) -> bool {
    o.stale_ok && o.stale_status == "Cancelled. Scene unchanged." && !o.stale_busy
}
