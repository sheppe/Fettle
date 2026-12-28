//! Phase 3.8-fix 3 (phase3-fix10) — Export dialog destination visibility.
//! Independent harness cases owned by @application-tester (DR10-T3).
//!
//! Contract: docs/phase3-fix10/UX_DELTA.md (normative):
//!   - destination row label `Save to`, read-only Label (no focus stop),
//!     directly below the `File name` row and above `Format`;
//!   - value = resolved destination folder (absolute, lexical clean); accessible
//!     name = full folder path (untruncated); hover tooltip = full folder path;
//!   - >56 chars or >420 px: visible value = middle ellipsis, `/` prefix and
//!     folder-name tail kept, single line, right edge inside the dialog;
//!   - post-export status: cwd-relative inside cwd, full absolute outside cwd
//!     (never the bare file name); absolute-typed path under cwd -> relative.
//!
//! Cases:
//!   ui_fix16_export_destination_on_open      row visible on first open, exact
//!        placement/read-only/no focus stop, autofocus + Enter export, status.
//!   ui_fix16_export_destination_after_browse `Browse…` seam moves the row and
//!        export writes to the chosen folder (not the old one).
//!   ui_fix16_export_absolute_filename        relative `sub/part.stl` and typed
//!        absolute path: row reflects each; exports land at the right paths.
//!   ui_fix16_export_status_full_path         outside cwd -> full path; inside
//!        cwd -> relative; absolute-typed under cwd -> relative; a non-Export
//!        `Opened <path>` status still folds to the display name (UI-T4).
//!   ui_fix16_export_long_path_row            >56 chars: middle ellipsis <= 56
//!        chars / <= 420 px, tail kept, a11y name + tooltip full path.
//!   ui_fix16_export_destination_states       watertight-warning state + row;
//!        `Repair first` keeps row/file name; empty-scope state shows row.
//!
//! Fixtures are synthetic (12-tri 20 mm cube; 10-tri open cube) in short
//! scratch dirs under the phase scratch and under `<cwd>/target/` for the
//! inside-cwd case. No owner files; nothing written into tracked repo files.

use crate::HarnessReport;
use crate::adapter::*;
use crate::fix6::{f6_abs, f6_make_harness};
use crate::fix10::f10_frame;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::Dialog;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// UX_DELTA §1 label of the destination row.
const F16_DEST_LABEL: &str = "Save to";
/// UX_DELTA §3 visible-width cap and char budget.
const F16_MAX_PX: f32 = 420.0;
const F16_MAX_CHARS: usize = 56;
/// Phase scratch root (short dirs keep paths <= 56 chars for the un-truncated
/// cases): `/home/sheppe/.hermes/cache/scratch/fettle-fix10` is 47 chars.
const F16_SCRATCH: &str = "/home/sheppe/.hermes/cache/scratch/fettle-fix10";
/// Fixture STL name (object after import = `f16_cube`, 12 tris).
const F16_CUBE: &str = "f16_cube.stl";
/// 10-triangle cube (one face missing) -> non-watertight; repair fills the hole.
const F16_HOLE: &str = "f16_hole.stl";
const F16_OBJ: &str = "f16_cube";

fn f16_chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f16_fail_rest(r: &mut HarnessReport, names: &[&str], reason: &str, detail: Value) {
    for n in names {
        f16_chk(
            r,
            n,
            false,
            Some(json!({"reason": reason, "detail": detail})),
        );
    }
}

fn f16_fresh_dir(p: &Path) -> bool {
    if p.exists() {
        let _ = std::fs::remove_dir_all(p);
    }
    std::fs::create_dir_all(p).is_ok()
}

fn f16_write_cube(path: &Path) {
    let mesh = grid_cube_mesh(1, 20.0);
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).expect("write f16 cube stl");
}

/// 10-triangle 20 mm cube with the bottom face missing (one open hole).
fn f16_write_holey_cube(path: &Path) {
    let v: [(f64, f64, f64); 8] = [
        (0.0, 0.0, 0.0),
        (20.0, 0.0, 0.0),
        (20.0, 20.0, 0.0),
        (0.0, 20.0, 0.0),
        (0.0, 0.0, 20.0),
        (20.0, 0.0, 20.0),
        (20.0, 20.0, 20.0),
        (0.0, 20.0, 20.0),
    ];
    let quad = |a: usize, b: usize, c: usize, d: usize| [(a, b, c), (a, c, d)];
    let faces = [
        quad(4, 5, 6, 7), // top
        quad(0, 1, 5, 4), // front
        quad(2, 3, 7, 6), // back
        quad(0, 4, 7, 3), // left
        quad(1, 2, 6, 5), // right
    ];
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for f in &faces {
        for t in f {
            tris.push([t.0 as u32, t.1 as u32, t.2 as u32]);
        }
    }
    let mesh = fettle_geom::Mesh {
        positions: v
            .iter()
            .map(|p| fettle_geom::Vec3::new(p.0, p.1, p.2))
            .collect(),
        tris,
    };
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).expect("write f16 holey cube stl");
}

/// Click a button inside the modal dialog frame (never a toolbar twin).
fn f16_click_in_dialog(h: &mut AppHarness, label: &str) -> bool {
    let Some(frame) = f10_frame(h) else {
        return false;
    };
    let hit = h
        .query_all_by_label(label)
        .find(|n| {
            let an = n.accesskit_node();
            !an.is_disabled()
                && an.role() == egui::Role::Button
                && frame.expand(4.0).contains(n.rect().center())
        })
        .map(|n| n.click());
    if hit.is_some() {
        h.step();
        true
    } else {
        false
    }
}

fn f16_wait_idle(h: &mut AppHarness, timeout: Duration) -> (bool, f64) {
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

/// Import a synthetic fixture through the real toolbar `Import` path with the
/// fixture queued in `dialog_paths`. Importing from `proj` sets the app's
/// `project_dir` to `proj` (the app's own rule) — the destination on open.
fn f16_build_imported(
    r: &mut HarnessReport,
    case: &str,
    out_dir: &Path,
    proj: &Path,
    fixture_name: &str,
    want_tris: usize,
    want_name: &str,
    check_name: &str,
) -> Option<AppHarness> {
    let settings = out_dir.join(format!("settings_{case}.json"));
    let _ = std::fs::remove_file(&settings);
    if !f16_fresh_dir(proj) {
        f16_chk(
            r,
            check_name,
            false,
            Some(json!({"reason": "cannot create proj dir", "proj": proj})),
        );
        return None;
    }
    let fixture = proj.join(fixture_name);
    if fixture_name == F16_HOLE {
        f16_write_holey_cube(&fixture);
    } else {
        f16_write_cube(&fixture);
    }
    let mut h = f6_make_harness(Some(fixture.clone()), settings);
    h.step();
    h.step();
    let t0 = Instant::now();
    let opened = if let Some(n) = enabled_node(&h, "Import") {
        n.click();
        true
    } else {
        false
    };
    h.step();
    h.step();
    let clicked = if matches!(h.state().dialog, Some(Dialog::ImportStl(_))) {
        f16_click_in_dialog(&mut h, "Import")
    } else {
        false
    };
    let (to, _) = f16_wait_idle(&mut h, Duration::from_secs(120));
    let wall = t0.elapsed().as_secs_f64();
    let (n_objects, tris, obj_name) = {
        let scene = h.state().scene();
        let o = scene.objects.first();
        (
            scene.objects.len(),
            o.map(|o| o.mesh.tris.len()),
            o.map(|o| o.name.clone()),
        )
    };
    let pdir_ok = h.state().project_dir == proj;
    let ok = opened
        && clicked
        && !to
        && n_objects == 1
        && tris == Some(want_tris)
        && obj_name.as_deref() == Some(want_name)
        && pdir_ok
        && !has_label_contains(&h, "Importing…");
    f16_chk(
        r,
        check_name,
        ok,
        Some(json!({
            "case": case, "fixture": fixture, "opened": opened, "clicked": clicked,
            "timed_out": to, "wall_s": wall, "objects": n_objects, "tris": tris,
            "object_name": obj_name, "project_dir": h.state().project_dir,
            "project_dir_ok": pdir_ok,
        })),
    );
    if ok { Some(h) } else { None }
}

fn f16_open_export(h: &mut AppHarness) -> bool {
    open_menu(h, "File", "Export…") && matches!(h.state().dialog, Some(Dialog::Export(_)))
}

/// Fresh harness whose startup mirrors `fettle-app --open <project>`: the app
/// opens the `.fettle` project on its first frame (`AppOptions.open_path`).
fn f16_make_open_harness(open_path: PathBuf, settings: PathBuf) -> AppHarness {
    egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            fettle_app::FettleApp::with_options(fettle_app::AppOptions {
                open_path: Some(open_path.clone()),
                settings_path: Some(settings.clone()),
                ..Default::default()
            })
        })
}

/// All `Role::Label` texts inside the dialog frame with their widget rects.
/// (AccessKit stores an egui label's text in `value()`; kittest mirrors that.
/// After the fix the destination value node's accessible name is the full
/// folder path even when the visible text is truncated.)
fn f16_dialog_labels(h: &AppHarness) -> Vec<(String, egui::Rect)> {
    let Some(frame) = f10_frame(h) else {
        return Vec::new();
    };
    h.query_all_by_role(egui::Role::Label)
        .filter_map(|n| {
            let an = n.accesskit_node();
            let t = an.value().or_else(|| an.label()).unwrap_or_default();
            if t.is_empty() {
                return None;
            }
            let rc = n.rect();
            frame.expand(2.0).contains(rc.center()).then_some((t, rc))
        })
        .collect()
}

/// All painted text shapes (visible glyphs) in the window with their rects.
/// Used to check what is *visibly* rendered (truncation / no overflow).
fn f16_painted_texts(h: &AppHarness) -> Vec<(String, egui::Rect)> {
    let mut out: Vec<(String, egui::Rect)> = Vec::new();
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match s {
            egui::epaint::Shape::Text(t) => {
                let txt = t.galley.text().to_string();
                if !txt.is_empty() {
                    let sz = t.galley.size();
                    out.push((txt, egui::Rect::from_min_size(t.pos, sz)));
                }
            }
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn f16_painted_in_frame(h: &AppHarness) -> Vec<(String, egui::Rect)> {
    let Some(frame) = f10_frame(h) else {
        return Vec::new();
    };
    f16_painted_texts(h)
        .into_iter()
        .filter(|(_, rc)| frame.expand(6.0).contains(rc.center()))
        .collect()
}

fn f16_dialog_painted_with(h: &AppHarness, text: &str) -> Option<egui::Rect> {
    f16_painted_in_frame(h)
        .into_iter()
        .find(|(t, _)| t == text)
        .map(|(_, rc)| rc)
}

/// Visible status-bar texts painted as "Exported …" (what the user reads).
fn f16_painted_status_texts(h: &AppHarness) -> Vec<String> {
    f16_painted_texts(h)
        .into_iter()
        .map(|(t, _)| t)
        .filter(|t| t.starts_with("Exported"))
        .collect()
}

/// The `File name` text field: (value, rect, focused).
fn f16_file_name_field(h: &AppHarness) -> Option<(String, egui::Rect, bool)> {
    h.query_all_by_label("File name")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .map(|n| {
            let an = n.accesskit_node();
            (an.value().unwrap_or_default(), n.rect(), an.is_focused())
        })
}

fn f16_dialog_export_file_name(h: &AppHarness) -> Option<String> {
    match h.state().dialog.as_ref() {
        Some(Dialog::Export(d)) => Some(d.file_name.clone()),
        _ => None,
    }
}

/// All `Role::Button` nodes with `label` inside the dialog frame are disabled?
/// `None` when there is no such button in the dialog.
fn f16_dialog_buttons_disabled(h: &AppHarness, label: &str) -> Option<bool> {
    let frame = f10_frame(h)?;
    let nodes: Vec<_> = h
        .query_all_by_label(label)
        .filter(|n| {
            let an = n.accesskit_node();
            an.role() == egui::Role::Button && frame.expand(4.0).contains(n.rect().center())
        })
        .collect();
    if nodes.is_empty() {
        None
    } else {
        Some(nodes.iter().all(|n| n.accesskit_node().is_disabled()))
    }
}

/// Focused nodes: (role debug, a11y text).
fn f16_focused_nodes(h: &AppHarness) -> Vec<(String, String)> {
    h.query_all_by(|an: &egui_kittest::kittest::AccessKitNode| an.is_focused())
        .map(|n| {
            let an = n.accesskit_node();
            (
                format!("{:?}", an.role()),
                an.value().or_else(|| an.label()).unwrap_or_default(),
            )
        })
        .collect()
}

/// Count `Role::TextInput` nodes inside the dialog frame (only `File name`
/// should be one; the destination row adds no input / focus stop).
fn f16_dialog_text_inputs(h: &AppHarness) -> Vec<(String, bool)> {
    let Some(frame) = f10_frame(h) else {
        return Vec::new();
    };
    h.query_all_by_role(egui::Role::TextInput)
        .filter(|n| frame.expand(4.0).contains(n.rect().center()))
        .map(|n| {
            let an = n.accesskit_node();
            (
                an.value().or_else(|| an.label()).unwrap_or_default(),
                an.is_focused(),
            )
        })
        .collect()
}

fn f16_all_label_texts(h: &AppHarness) -> Vec<String> {
    h.query_all_by_role(egui::Role::Label)
        .filter_map(|n| {
            let an = n.accesskit_node();
            an.value().or_else(|| an.label())
        })
        .collect()
}

fn f16_rect_json(rc: egui::Rect) -> Value {
    json!({"left": rc.left(), "top": rc.top(), "right": rc.right(), "bottom": rc.bottom(),
           "width": rc.width(), "height": rc.height()})
}

fn f16_labels_json(labels: &[(String, egui::Rect)]) -> Value {
    json!(
        labels
            .iter()
            .map(|(t, rc)| json!({"text": t, "rect": f16_rect_json(*rc)}))
            .collect::<Vec<_>>()
    )
}

fn f16_painted_json(p: &[(String, egui::Rect)]) -> Value {
    json!(
        p.iter()
            .map(|(t, rc)| json!({"text": t, "rect": f16_rect_json(*rc)}))
            .collect::<Vec<_>>()
    )
}

fn f16_expected_export_status(name: &str, display: &str, tris: usize) -> String {
    format!("Exported \"{name}\" → {display} ({tris} tris).")
}

/// `truncate_middle` as referenced by UX_DELTA §3 (pre-existing app helper
/// semantics: prefix (max-1)/2, U+2026, trailing rest; unchanged if <= max).
fn f16_truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return s.to_string();
    }
    let keep = max_chars - 1;
    let left = keep / 2;
    let right = keep - left;
    let mut out: String = chars[..left].iter().collect();
    out.push('…');
    out.extend(chars[chars.len() - right..].iter());
    out
}

/// True when `text` is a middle-ellipsis rendering of `full` within the char
/// budget: one `…`, kept prefix + kept suffix are both contiguous parts of
/// `full`, total length <= max_chars.
fn f16_is_middle_truncation(text: &str, full: &str, max_chars: usize) -> bool {
    let n = text.chars().count();
    if n > max_chars || n < 6 {
        return false;
    }
    let Some(pos) = text.find('…') else {
        return false;
    };
    let (l, r) = (&text[..pos], &text[pos + '…'.len_utf8()..]);
    if l.is_empty() || r.is_empty() {
        return false;
    }
    full.starts_with(l) && full.ends_with(r) && l.chars().count() + 1 + r.chars().count() == n
}

/// Destination row snapshot for a short-path folder (<= 56 chars, <= 420 px):
/// label node + value node (accessible name == full folder) + painted value.
struct F16Row {
    label_present: bool,
    label_rect: Option<egui::Rect>,
    a11y_value: Option<(String, egui::Rect)>,
    painted_value: Option<(String, egui::Rect)>,
    labels: Vec<(String, egui::Rect)>,
    painted: Vec<(String, egui::Rect)>,
}

fn f16_row(h: &AppHarness, folder: &Path) -> F16Row {
    let want = folder.to_string_lossy().into_owned();
    let labels = f16_dialog_labels(h);
    let painted = f16_painted_in_frame(h);
    let label_rect = labels
        .iter()
        .find(|(t, _)| t == F16_DEST_LABEL)
        .map(|(_, rc)| *rc);
    let a11y_value = labels.iter().find(|(t, _)| t == &want).cloned();
    let painted_value = painted.iter().find(|(t, _)| t == &want).cloned();
    F16Row {
        label_present: label_rect.is_some(),
        label_rect,
        a11y_value,
        painted_value,
        labels,
        painted,
    }
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_destination_on_open
// ---------------------------------------------------------------------------

pub fn export_destination_on_open(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "on_open");
    let proj = PathBuf::from(F16_SCRATCH).join("t16a");
    let checks = [
        "f16_onopen_fixture_imported",
        "f16_onopen_dialog_open",
        "f16_onopen_row_label_present",
        "f16_onopen_row_value_full_path",
        "f16_onopen_row_placement",
        "f16_onopen_row_no_focus_stop",
        "f16_onopen_filename_autofocus",
        "f16_onopen_enter_submits_export",
        "f16_onopen_status_full_path",
        "f16_onopen_status_visible_full_path",
    ];
    let Some(mut h) = f16_build_imported(
        r, "on_open", out_dir, &proj, F16_CUBE, 12, F16_OBJ, checks[0],
    ) else {
        f16_fail_rest(r, &checks[1..], "import failed", json!({"proj": proj}));
        return;
    };
    let open = f16_open_export(&mut h);
    f16_chk(
        r,
        checks[1],
        open,
        Some(json!({"project_dir": h.state().project_dir})),
    );
    if !open {
        f16_fail_rest(r, &checks[2..], "export dialog did not open", json!({}));
        return;
    }
    let folder = proj.to_string_lossy().into_owned();
    let row = f16_row(&h, &proj);
    f16_chk(
        r,
        checks[2],
        row.label_present,
        Some(json!({"expected_label": F16_DEST_LABEL, "labels": f16_labels_json(&row.labels)})),
    );
    let value_ok = row.label_present && row.a11y_value.is_some() && row.painted_value.is_some();
    f16_chk(
        r,
        checks[3],
        value_ok,
        Some(json!({
            "folder": folder, "a11y_value": row.a11y_value.as_ref().map(|(t, _)| t.clone()),
            "a11y_value_rect": row.a11y_value.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
            "painted_value": row.painted_value.as_ref().map(|(t, _)| t.clone()),
            "painted_value_rect": row.painted_value.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
            "labels": f16_labels_json(&row.labels),
        })),
    );
    // Placement: row below File name row, above Format row, label left-aligned
    // with File name, value on the same line right of the label.
    let fname = f16_file_name_field(&h);
    let format_rect = row
        .labels
        .iter()
        .find(|(t, _)| t == "Format")
        .map(|(_, rc)| *rc);
    let file_label_rect = row
        .labels
        .iter()
        .find(|(t, _)| t == "File name")
        .map(|(_, rc)| *rc);
    let placement_ok = {
        match (
            row.label_rect,
            row.a11y_value.as_ref().map(|(_, rc)| *rc),
            fname.as_ref().map(|(_, rc, _)| *rc),
            format_rect,
            file_label_rect,
        ) {
            (Some(lr), Some(vr), Some(fr), Some(fmt), Some(fl)) => {
                let below = lr.top() >= fr.bottom() - 1.0;
                let above = lr.bottom() <= fmt.top() + 1.0;
                let left_ok = (lr.left() - fl.left()).abs() <= 2.0;
                let same_row =
                    (vr.center().y - lr.center().y).abs() <= 8.0 && vr.left() >= lr.right() + 2.0;
                below && above && left_ok && same_row
            }
            _ => false,
        }
    };
    f16_chk(
        r,
        checks[4],
        placement_ok,
        Some(json!({
            "save_to": row.label_rect.map(f16_rect_json),
            "value_rect": row.a11y_value.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
            "file_name_field": fname.as_ref().map(|(_, rc, _)| f16_rect_json(*rc)),
            "file_name_label": file_label_rect.map(f16_rect_json),
            "format": format_rect.map(f16_rect_json),
            "placed_below_filename_above_format": placement_ok,
        })),
    );
    // Read-only + no focus stop: the value node is a Label (not a TextInput),
    // the dialog has exactly one TextInput (`File name`), and clicking the
    // destination value leaves focus on `File name`.
    let before_focus = f16_file_name_field(&h).map(|(_, _, f)| f).unwrap_or(false);
    let inputs = f16_dialog_text_inputs(&h);
    // Click the painted destination value: a read-only Label must not take
    // focus, must not become an editable field, and the dialog must stay open.
    let clicked_label = {
        // Click the painted destination text center (falls back to a11y rect).
        let pos = row
            .painted_value
            .as_ref()
            .map(|(_, rc)| rc.center())
            .or_else(|| row.a11y_value.as_ref().map(|(_, rc)| rc.center()));
        match pos {
            Some(p) => {
                h.event(egui::Event::PointerMoved(p));
                h.event(egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                });
                h.event(egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                });
                h.step();
                h.step();
                true
            }
            None => false,
        }
    };
    let clicked_value_label = clicked_label;
    h.step();
    let focused_after_click = f16_focused_nodes(&h);
    let value_focused_after_click = focused_after_click.iter().any(|(_, t)| t == &folder);
    let inputs_after_click = f16_dialog_text_inputs(&h);
    let no_focus_stop = inputs.len() == 1
        && inputs[0].0 == "model.stl"
        && row.a11y_value.is_some()
        && !value_focused_after_click
        && matches!(h.state().dialog, Some(Dialog::Export(_)));
    f16_chk(
        r,
        checks[5],
        no_focus_stop,
        Some(
            json!({"text_inputs_in_dialog": inputs, "clicked_value_label": clicked_value_label,
                    "focused_after_click": focused_after_click,
                    "value_focused_after_click": value_focused_after_click,
                    "text_inputs_after_click": inputs_after_click,
                    "dialog_still_export": matches!(h.state().dialog, Some(Dialog::Export(_)))}),
        ),
    );
    f16_chk(
        r,
        checks[6],
        before_focus,
        Some(
            json!({"file_name_field": fname.as_ref().map(|(v, rc, f)| json!({"value": v, "focused": f, "rect": f16_rect_json(*rc)}))}),
        ),
    );
    // Re-focus `File name` (click the field) and submit with Enter.
    let refocused = h
        .query_all_by_label("File name")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .map(|n| n.click())
        .is_some();
    if refocused {
        h.run();
    }
    h.key_press(egui::Key::Enter);
    h.run();
    let dialog_closed = h.state().dialog.is_none();
    let exported = proj.join("model.stl");
    let file_ok = exported.is_file();
    let status = h.state().status_message().to_string();
    let expected = f16_expected_export_status(F16_OBJ, &format!("{folder}/model.stl"), 12);
    let status_ok = status == expected;
    f16_chk(
        r,
        checks[7],
        dialog_closed && file_ok,
        Some(
            json!({"dialog_closed": dialog_closed, "file": exported, "exists": file_ok, "status": status}),
        ),
    );
    f16_chk(
        r,
        checks[8],
        status_ok,
        Some(json!({"status": status, "expected": expected})),
    );
    let painted_status = f16_painted_status_texts(&h);
    let visible_ok = painted_status.iter().any(|t| t == &expected);
    f16_chk(
        r,
        checks[9],
        visible_ok,
        Some(json!({"painted_status": painted_status, "expected": expected})),
    );
    r.data = json!({
        "painted_status": painted_status,
        "folder": folder, "labels": f16_labels_json(&row.labels),
        "painted": f16_painted_json(&row.painted),
        "placement_ok": placement_ok, "status": status, "status_error": h.state().status_error,
        "enter_exported": file_ok, "dialog_closed": dialog_closed,
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_destination_after_browse
// ---------------------------------------------------------------------------

pub fn export_destination_after_browse(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "after_browse");
    let proj = PathBuf::from(F16_SCRATCH).join("t16b");
    let browse = PathBuf::from(F16_SCRATCH).join("t16c");
    let checks = [
        "f16_browse_fixture_imported",
        "f16_browse_dialog_open",
        "f16_browse_row_project_dir_on_open",
        "f16_browse_button_clicked",
        "f16_browse_row_updates_to_browse_dir",
        "f16_browse_field_keeps_base_name",
        "f16_browse_export_writes_browse_dir",
        "f16_browse_status_full_path",
        "f16_browse_status_visible_full_path",
    ];
    let Some(mut h) = f16_build_imported(
        r,
        "after_browse",
        out_dir,
        &proj,
        F16_CUBE,
        12,
        F16_OBJ,
        checks[0],
    ) else {
        f16_fail_rest(r, &checks[1..], "import failed", json!({"proj": proj}));
        return;
    };
    let open = f16_open_export(&mut h);
    f16_chk(
        r,
        checks[1],
        open,
        Some(json!({"project_dir": h.state().project_dir})),
    );
    if !open {
        f16_fail_rest(r, &checks[2..], "export dialog did not open", json!({}));
        return;
    }
    let row0 = f16_row(&h, &proj);
    f16_chk(
        r,
        checks[2],
        row0.label_present && row0.a11y_value.is_some() && row0.painted_value.is_some(),
        Some(json!({"project_dir": proj, "labels": f16_labels_json(&row0.labels)})),
    );
    // Queue the native save-picker answer and click `Browse…`.
    let browse_target = browse.join("out.stl");
    if !f16_fresh_dir(&browse) {
        f16_fail_rest(
            r,
            &checks[3..],
            "cannot create browse dir",
            json!({"browse": browse}),
        );
        return;
    }
    h.state_mut()
        .file_dialog
        .push_paths(vec![browse_target.to_string_lossy().into_owned()]);
    let clicked = f16_click_in_dialog(&mut h, "Browse…");
    h.step();
    h.step();
    let dlg_name = f16_dialog_export_file_name(&h).unwrap_or_default();
    let field = f16_file_name_field(&h);
    f16_chk(
        r,
        checks[3],
        clicked && h.state().dialog.is_some(),
        Some(
            json!({"clicked": clicked, "dialog_still_open": h.state().dialog.is_some(), "dialog_file_name": dlg_name}),
        ),
    );
    let row1 = f16_row(&h, &browse);
    let row1_old = f16_row(&h, &proj);
    let row1_ok = row1.label_present
        && row1.a11y_value.is_some()
        && row1.painted_value.is_some()
        && row1_old.a11y_value.is_none()
        && row1_old.painted_value.is_none();
    f16_chk(
        r,
        checks[4],
        row1_ok,
        Some(json!({
            "browse_dir": browse,
            "a11y_value": row1.a11y_value.as_ref().map(|(t, _)| t.clone()),
            "painted_value": row1.painted_value.as_ref().map(|(t, _)| t.clone()),
            "old_dir_still_shown": row1_old.a11y_value.is_some() || row1_old.painted_value.is_some(),
            "labels": f16_labels_json(&row1.labels),
        })),
    );
    let base_ok =
        field.as_ref().map(|(v, _, _)| v.as_str()) == Some("out.stl") || dlg_name == "out.stl";
    f16_chk(
        r,
        checks[5],
        base_ok,
        Some(
            json!({"field_value": field.as_ref().map(|(v, _, _)| v.clone()), "dialog_file_name": dlg_name}),
        ),
    );
    let exported = f16_click_in_dialog(&mut h, "Export");
    h.step();
    h.step();
    let dialog_closed = h.state().dialog.is_none();
    let file_new = browse_target.is_file();
    let file_old = proj.join("out.stl").is_file();
    let status = h.state().status_message().to_string();
    let expected = f16_expected_export_status(
        F16_OBJ,
        &format!("{}/out.stl", browse.to_string_lossy()),
        12,
    );
    let status_ok = status == expected;
    f16_chk(
        r,
        checks[6],
        exported && dialog_closed && file_new && !file_old,
        Some(json!({"exported": exported, "dialog_closed": dialog_closed,
                    "file_in_browse_dir": file_new, "file_in_old_dir": file_old, "status": status})),
    );
    f16_chk(
        r,
        checks[7],
        status_ok,
        Some(json!({"status": status, "expected": expected})),
    );
    let painted_status = f16_painted_status_texts(&h);
    f16_chk(
        r,
        checks[8],
        painted_status.iter().any(|t| t == &expected),
        Some(json!({"painted_status": painted_status, "expected": expected})),
    );
    r.data = json!({
        "painted_status": painted_status,
        "proj": proj, "browse_dir": browse, "labels_after": f16_labels_json(&row1.labels),
        "painted_after": f16_painted_json(&row1.painted),
        "status": status, "status_error": h.state().status_error,
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_absolute_filename
// ---------------------------------------------------------------------------

pub fn export_absolute_filename(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "absolute");
    let proj = PathBuf::from(F16_SCRATCH).join("t16d");
    let absdir = PathBuf::from(F16_SCRATCH).join("t16e");
    let abs_file = absdir.join("typed.stl");
    let sub_dir = proj.join("sub");
    let checks = [
        "f16_abs_fixture_imported",
        "f16_abs_dialog_open",
        "f16_abs_subpath_typed_in_field",
        "f16_abs_subpath_row_shows_subfolder",
        "f16_abs_subpath_export_writes",
        "f16_abs_dialog_open_again",
        "f16_abs_typed_in_field",
        "f16_abs_row_shows_typed_folder",
        "f16_abs_export_writes_typed_path",
        "f16_abs_status_full_path",
        "f16_abs_status_visible_full_path",
    ];
    let Some(mut h) = f16_build_imported(
        r, "absolute", out_dir, &proj, F16_CUBE, 12, F16_OBJ, checks[0],
    ) else {
        f16_fail_rest(r, &checks[1..], "import failed", json!({"proj": proj}));
        return;
    };
    let open = f16_open_export(&mut h);
    f16_chk(
        r,
        checks[1],
        open,
        Some(json!({"project_dir": h.state().project_dir})),
    );
    if !open {
        f16_fail_rest(r, &checks[2..], "export dialog did not open", json!({}));
        return;
    }
    // Relative subpath `sub/part.stl`: folder becomes <proj>/sub (56 chars:
    // exactly the display budget, untruncated), export writes there.
    if !f16_fresh_dir(&sub_dir) {
        f16_fail_rest(
            r,
            &checks[2..],
            "cannot create sub dir",
            json!({"sub_dir": sub_dir}),
        );
        return;
    }
    let typed_sub = fill_field(&mut h, "File name", "sub/part.stl");
    h.step();
    let fld = f16_file_name_field(&h);
    let dlg_name = f16_dialog_export_file_name(&h).unwrap_or_default();
    let typed_sub_ok = typed_sub
        && (dlg_name == "sub/part.stl"
            || fld.as_ref().map(|(v, _, _)| v.as_str()) == Some("sub/part.stl"));
    f16_chk(
        r,
        checks[2],
        typed_sub_ok,
        Some(
            json!({"typed": typed_sub, "dialog_file_name": dlg_name, "field_value": fld.as_ref().map(|(v, _, _)| v.clone())}),
        ),
    );
    let row_sub = f16_row(&h, &sub_dir);
    let row_sub_ok =
        row_sub.label_present && row_sub.a11y_value.is_some() && row_sub.painted_value.is_some();
    f16_chk(
        r,
        checks[3],
        row_sub_ok,
        Some(json!({
            "expected_folder": sub_dir, "folder_len": sub_dir.to_string_lossy().chars().count(),
            "a11y_value": row_sub.a11y_value.as_ref().map(|(t, _)| t.clone()),
            "painted_value": row_sub.painted_value.as_ref().map(|(t, _)| t.clone()),
            "labels": f16_labels_json(&row_sub.labels),
        })),
    );
    let exp_sub = f16_click_in_dialog(&mut h, "Export");
    h.step();
    h.step();
    let sub_file = sub_dir.join("part.stl");
    let sub_status = h.state().status_message().to_string();
    let sub_expected = f16_expected_export_status(
        F16_OBJ,
        &format!("{}/part.stl", sub_dir.to_string_lossy()),
        12,
    );
    let sub_ok =
        exp_sub && h.state().dialog.is_none() && sub_file.is_file() && sub_status == sub_expected;
    f16_chk(
        r,
        checks[4],
        sub_ok,
        Some(
            json!({"exported": exp_sub, "dialog_closed": h.state().dialog.is_none(),
                    "file": sub_file, "exists": sub_file.is_file(),
                    "status": sub_status, "expected": sub_expected}),
        ),
    );
    // Second dialog: type an absolute path (absolute wins over browse_dir;
    // the File name field text is not rewritten).
    let open2 = f16_open_export(&mut h);
    f16_chk(
        r,
        checks[5],
        open2,
        Some(json!({"project_dir_after_export": h.state().project_dir})),
    );
    if !open2 {
        f16_fail_rest(
            r,
            &checks[6..],
            "second export dialog did not open",
            json!({}),
        );
        return;
    }
    if !f16_fresh_dir(&absdir) {
        f16_fail_rest(
            r,
            &checks[6..],
            "cannot create abs dir",
            json!({"absdir": absdir}),
        );
        return;
    }
    let want = abs_file.to_string_lossy().into_owned();
    let typed = fill_field(&mut h, "File name", &want);
    h.step();
    let fld2 = f16_file_name_field(&h);
    let dlg_name2 = f16_dialog_export_file_name(&h).unwrap_or_default();
    let typed_ok = typed
        && (dlg_name2 == want || fld2.as_ref().map(|(v, _, _)| v.as_str()) == Some(want.as_str()));
    f16_chk(
        r,
        checks[6],
        typed_ok,
        Some(json!({"typed": typed, "dialog_file_name": dlg_name2,
                    "field_value": fld2.as_ref().map(|(v, _, _)| v.clone()), "want": want})),
    );
    let row_abs = f16_row(&h, &absdir);
    let row_abs_ok =
        row_abs.label_present && row_abs.a11y_value.is_some() && row_abs.painted_value.is_some();
    f16_chk(
        r,
        checks[7],
        row_abs_ok,
        Some(json!({
            "expected_folder": absdir,
            "a11y_value": row_abs.a11y_value.as_ref().map(|(t, _)| t.clone()),
            "painted_value": row_abs.painted_value.as_ref().map(|(t, _)| t.clone()),
            "labels": f16_labels_json(&row_abs.labels),
        })),
    );
    let exp_abs = f16_click_in_dialog(&mut h, "Export");
    h.step();
    h.step();
    let status = h.state().status_message().to_string();
    let expected = f16_expected_export_status(F16_OBJ, &want, 12);
    let abs_ok = exp_abs
        && h.state().dialog.is_none()
        && abs_file.is_file()
        && !sub_dir.join("typed.stl").is_file();
    f16_chk(
        r,
        checks[8],
        abs_ok,
        Some(
            json!({"exported": exp_abs, "dialog_closed": h.state().dialog.is_none(),
                    "file_at_typed_path": abs_file.is_file(),
                    "file_in_old_dir": sub_dir.join("typed.stl").is_file(), "status": status}),
        ),
    );
    f16_chk(
        r,
        checks[9],
        status == expected,
        Some(json!({"status": status, "expected": expected})),
    );
    let painted_status = f16_painted_status_texts(&h);
    f16_chk(
        r,
        checks[10],
        painted_status.iter().any(|t| t == &expected),
        Some(json!({"painted_status": painted_status, "expected": expected})),
    );
    r.data = json!({
        "painted_status": painted_status,
        "proj": proj, "sub_dir": sub_dir, "abs_file": abs_file,
        "sub_status": sub_status, "status": status, "status_error": h.state().status_error,
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_status_full_path
// ---------------------------------------------------------------------------

pub fn export_status_full_path(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "status_path");
    let outside = PathBuf::from(F16_SCRATCH).join("t16f");
    let cwd = std::env::current_dir().unwrap_or_default();
    let inside = cwd.join("target").join("fix16_status_inside");
    let abs_inside = cwd.join("target").join("fix16_abs_inside");
    let rel_of = |p: &Path| {
        p.strip_prefix(&cwd)
            .map(|r| r.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    // --- Part 1: outside cwd -> full absolute path in the status line ------
    let out_checks = [
        "f16_status_out_fixture_imported",
        "f16_status_out_exported",
        "f16_status_out_status_full_path",
        "f16_status_out_status_not_bare",
        "f16_status_out_status_visible_full_path",
        "f16_status_out_status_a11y_full",
    ];
    let mut out_status = String::new();
    let mut out_expected = String::new();
    let mut fold_data = json!(null);
    if let Some(mut h) = f16_build_imported(
        r,
        "status_out",
        out_dir,
        &outside,
        F16_CUBE,
        12,
        F16_OBJ,
        out_checks[0],
    ) {
        let open = f16_open_export(&mut h);
        let clicked = open && f16_click_in_dialog(&mut h, "Export");
        h.step();
        h.step();
        let out_file = outside.join("model.stl");
        let ok = clicked && h.state().dialog.is_none() && out_file.is_file();
        out_status = h.state().status_message().to_string();
        out_expected = f16_expected_export_status(
            F16_OBJ,
            &format!("{}/model.stl", outside.to_string_lossy()),
            12,
        );
        let status_ok = out_status == out_expected;
        f16_chk(
            r,
            out_checks[1],
            ok,
            Some(
                json!({"open": open, "clicked": clicked, "dialog_closed": h.state().dialog.is_none(),
                        "file": out_file, "exists": out_file.is_file(), "status": out_status}),
            ),
        );
        f16_chk(
            r,
            out_checks[2],
            status_ok,
            Some(json!({"status": out_status, "expected": out_expected})),
        );
        f16_chk(
            r,
            out_checks[3],
            !out_status.is_empty()
                && !out_status.contains("→ model.stl (")
                && !out_status.contains("→ model.stl "),
            Some(json!({"status": out_status})),
        );
        let painted_status = f16_painted_status_texts(&h);
        f16_chk(
            r,
            out_checks[4],
            painted_status.iter().any(|t| t == &out_expected),
            Some(json!({"painted_status": painted_status, "expected": out_expected})),
        );
        let out_labels = f16_all_label_texts(&h);
        let out_a11y = out_labels.iter().any(|t| t == &out_expected);
        f16_chk(
            r,
            out_checks[5],
            out_a11y,
            Some(json!({"a11y_full": out_a11y, "expected": out_expected,
                        "labels_with_exported": out_labels.iter().filter(|t| t.starts_with("Exported")).collect::<Vec<_>>()})),
        );
    } else {
        f16_fail_rest(
            r,
            &out_checks[1..],
            "import failed",
            json!({"outside": outside}),
        );
    }

    // --- Part 4: a non-Export status with a path still folds (D-F10-7) -----
    // Opening a .fettle project outside cwd through the same `--open` startup
    // path the real app uses sets a status naming the full path; the visible
    // bar must show the display name only (UI-T4 fold kept for non-Export
    // lines), while accessible name + hover tooltip carry the full message.
    let fold_checks = [
        "f16_regress_open_status_full_path",
        "f16_regress_open_visible_folded",
        "f16_regress_open_a11y_full",
        "f16_regress_open_tooltip_full",
    ];
    let src_proj = repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle");
    let open_proj = outside.join("opened_after_export.fettle");
    let copied = src_proj.is_file() && std::fs::copy(&src_proj, &open_proj).is_ok();
    if copied {
        let settings = out_dir.join("settings_status_fold.json");
        let _ = std::fs::remove_file(&settings);
        let mut ho = f16_make_open_harness(open_proj.clone(), settings);
        ho.run();
        ho.step();
        ho.step();
        let open_full = open_proj.to_string_lossy().into_owned();
        let raw = ho.state().status_message().to_string();
        let want_raw = format!("Opened {open_full} — 2 objects, format version 1.");
        let n_obj = ho.state().scene().objects.len();
        f16_chk(
            r,
            fold_checks[0],
            raw == want_raw && n_obj == 2,
            Some(json!({"status": raw, "expected": want_raw, "objects": n_obj})),
        );
        let painted = f16_painted_texts(&ho);
        let open_painted: Vec<String> = painted
            .iter()
            .map(|(t, _)| t.clone())
            .filter(|t| t.starts_with("Opened "))
            .collect();
        let want_visible = "Opened opened_after_export.fettle — 2 objects, format version 1.";
        let full_painted: Vec<String> = painted
            .iter()
            .filter(|(t, _)| t.contains(&open_full))
            .map(|(t, _)| t.clone())
            .collect();
        let visible_ok =
            open_painted.iter().any(|t| t == want_visible) && full_painted.is_empty();
        f16_chk(
            r,
            fold_checks[1],
            visible_ok,
            Some(json!({"painted_status": open_painted, "expected": want_visible,
                        "full_path_painted": full_painted})),
        );
        let labels = f16_all_label_texts(&ho);
        let a11y_full = labels.iter().any(|t| t == &raw);
        f16_chk(
            r,
            fold_checks[2],
            a11y_full,
            Some(json!({"a11y_full": a11y_full, "expected_label": raw,
                        "labels_with_opened": labels.iter().filter(|t| t.starts_with("Opened")).collect::<Vec<_>>()})),
        );
        // Hover tooltip over the visible (folded) status text carries the
        // complete message with the full path.
        let vis_rect = painted
            .iter()
            .find(|(t, _)| t == want_visible)
            .map(|(_, rc)| *rc);
        let mut tooltip_texts: Vec<String> = Vec::new();
        if let Some(rc) = vis_rect {
            ho.hover_at(rc.center());
            for _ in 0..90 {
                ho.step();
            }
            for t in f16_all_label_texts(&ho)
                .into_iter()
                .chain(f16_painted_texts(&ho).into_iter().map(|(t, _)| t))
            {
                if t.contains(&open_full)
                    && t.contains("Opened")
                    && !tooltip_texts.contains(&t)
                {
                    tooltip_texts.push(t);
                }
            }
            ho.hover_at(egui::pos2(4.0, 4.0));
            for _ in 0..4 {
                ho.step();
            }
        }
        f16_chk(
            r,
            fold_checks[3],
            !tooltip_texts.is_empty(),
            Some(json!({"hover_rect": vis_rect.map(f16_rect_json),
                        "tooltip_texts_with_full_message": tooltip_texts})),
        );
        fold_data = json!({
            "open_status": raw, "open_expected": want_raw,
            "open_painted": open_painted, "open_visible_expected": want_visible,
            "open_a11y_full": a11y_full, "open_tooltip": tooltip_texts,
        });
    } else {
        f16_fail_rest(
            r,
            &fold_checks,
            "cannot copy boxcyl.fettle",
            json!({"src": src_proj, "dst": open_proj}),
        );
    }

    // --- Part 2: inside cwd -> cwd-relative (regression guard) ------------
    let in_checks = [
        "f16_status_in_fixture_imported",
        "f16_status_in_exported",
        "f16_status_in_status_relative",
        "f16_status_in_status_not_absolute",
        "f16_status_in_status_visible_relative",
        "f16_status_in_status_a11y_full",
    ];
    let mut in_status = String::new();
    let mut in_expected = String::new();
    let cwd_ok = cwd.is_dir() && inside.starts_with(&cwd);
    if !cwd_ok {
        f16_fail_rest(r, &in_checks, "cwd unusable", json!({"cwd": cwd}));
    } else if let Some(mut h) = f16_build_imported(
        r,
        "status_in",
        out_dir,
        &inside,
        F16_CUBE,
        12,
        F16_OBJ,
        in_checks[0],
    ) {
        let open = f16_open_export(&mut h);
        let clicked = open && f16_click_in_dialog(&mut h, "Export");
        h.step();
        h.step();
        let in_file = inside.join("model.stl");
        let ok = clicked && h.state().dialog.is_none() && in_file.is_file();
        in_status = h.state().status_message().to_string();
        in_expected =
            f16_expected_export_status(F16_OBJ, &format!("{}/model.stl", rel_of(&inside)), 12);
        let status_ok = in_status == in_expected;
        f16_chk(
            r,
            in_checks[1],
            ok,
            Some(
                json!({"open": open, "clicked": clicked, "dialog_closed": h.state().dialog.is_none(),
                        "file": in_file, "exists": in_file.is_file(), "status": in_status}),
            ),
        );
        f16_chk(
            r,
            in_checks[2],
            status_ok,
            Some(json!({"status": in_status, "expected": in_expected})),
        );
        f16_chk(
            r,
            in_checks[3],
            !in_status.is_empty() && !in_status.contains(&cwd.to_string_lossy().into_owned()),
            Some(json!({"status": in_status, "cwd": cwd})),
        );
        let painted_in = f16_painted_status_texts(&h);
        f16_chk(
            r,
            in_checks[4],
            painted_in.iter().any(|t| t == &in_expected),
            Some(json!({"painted_status": painted_in, "expected": in_expected})),
        );
        let in_labels = f16_all_label_texts(&h);
        let in_a11y = in_labels.iter().any(|t| t == &in_expected);
        f16_chk(
            r,
            in_checks[5],
            in_a11y,
            Some(json!({"a11y_full": in_a11y, "expected": in_expected,
                        "labels_with_exported": in_labels.iter().filter(|t| t.starts_with("Exported")).collect::<Vec<_>>()})),
        );
        // --- Part 3: absolute path typed under cwd -> cwd-relative --------
        // (UX_DELTA §4: supersedes the old "absolute as typed" branch.)
        let open3 = f16_open_export(&mut h);
        let abs_plain_file = abs_inside.join("typed.stl");
        let mut typed_ok3 = false;
        let mut exp3 = false;
        let mut status3 = String::new();
        let mut expected3 = String::new();
        if open3 && f16_fresh_dir(&abs_inside) {
            let want = abs_plain_file.to_string_lossy().into_owned();
            let _ = fill_field(&mut h, "File name", &want);
            h.step();
            let dlg3 = f16_dialog_export_file_name(&h).unwrap_or_default();
            typed_ok3 = dlg3 == want;
            exp3 = f16_click_in_dialog(&mut h, "Export");
            h.step();
            h.step();
            status3 = h.state().status_message().to_string();
            expected3 = f16_expected_export_status(
                F16_OBJ,
                &format!("{}/typed.stl", rel_of(&abs_inside)),
                12,
            );
        }
        f16_chk(
            r,
            "f16_status_abs_inside_typed_row_exported",
            open3 && typed_ok3 && exp3 && h.state().dialog.is_none() && abs_plain_file.is_file(),
            Some(
                json!({"open": open3, "typed_ok": typed_ok3, "exported": exp3,
                        "file_exists": abs_plain_file.is_file(), "status": status3}),
            ),
        );
        f16_chk(
            r,
            "f16_status_abs_inside_status_relative",
            status3 == expected3 && !expected3.is_empty(),
            Some(json!({"status": status3, "expected": expected3})),
        );
        let painted3 = f16_painted_status_texts(&h);
        f16_chk(
            r,
            "f16_status_abs_inside_status_visible_relative",
            painted3.iter().any(|t| t == &expected3),
            Some(json!({"painted_status": painted3, "expected": expected3})),
        );
        for p in [&inside, &abs_inside] {
            let _ = std::fs::remove_dir_all(p);
        }
    } else {
        f16_fail_rest(
            r,
            &in_checks[1..],
            "import failed",
            json!({"inside": inside}),
        );
    }
    r.data = json!({
        "outside_status": out_status, "outside_expected": out_expected,
        "inside_status": in_status, "inside_expected": in_expected, "cwd": cwd,
        "fold": fold_data,
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_long_path_row
// ---------------------------------------------------------------------------

pub fn export_long_path_row(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "long_path");
    let seg = |i: usize| format!("f16-long-folder-segment-{i:02}-xxxxxxxxxxxxxxxxxxxx");
    // 28-char last segment: the 56-char middle truncation keeps a 28-char
    // suffix, so the entire folder-name tail stays visible (UX_DELTA §3).
    let last_seg = "f16-long-path-tail-MARKER-04";
    let long = PathBuf::from(F16_SCRATCH)
        .join("t16long")
        .join(seg(1))
        .join(seg(2))
        .join(seg(3))
        .join(last_seg);
    let full = long.to_string_lossy().into_owned();
    let checks = [
        "f16_long_fixture_imported",
        "f16_long_dialog_open",
        "f16_long_row_label_present",
        "f16_long_row_a11y_name_full_path",
        "f16_long_row_visible_truncated",
        "f16_long_row_fits_dialog",
        "f16_long_row_keeps_tail",
        "f16_long_row_tooltip_full_path",
        "f16_long_export_writes_full_path",
    ];
    let Some(mut h) = f16_build_imported(
        r,
        "long_path",
        out_dir,
        &long,
        F16_CUBE,
        12,
        F16_OBJ,
        checks[0],
    ) else {
        f16_fail_rest(r, &checks[1..], "import failed", json!({"long_dir": full}));
        return;
    };
    let open = f16_open_export(&mut h);
    f16_chk(
        r,
        checks[1],
        open,
        Some(json!({"long_dir_len": full.chars().count()})),
    );
    if !open {
        f16_fail_rest(r, &checks[2..], "export dialog did not open", json!({}));
        return;
    }
    let frame = f10_frame(&h);
    let labels = f16_dialog_labels(&h);
    let painted = f16_painted_in_frame(&h);
    let label_present = labels.iter().any(|(t, _)| t == F16_DEST_LABEL);
    let a11y_value = labels.iter().find(|(t, _)| t == &full).cloned();
    f16_chk(
        r,
        checks[2],
        label_present,
        Some(
            json!({"expected_label": F16_DEST_LABEL, "labels_n": labels.len(),
                    "labels_head": f16_labels_json(&labels.iter().take(24).cloned().collect::<Vec<_>>())}),
        ),
    );
    f16_chk(
        r,
        checks[3],
        label_present && a11y_value.is_some(),
        Some(
            json!({"a11y_value_full": a11y_value.as_ref().map(|(t, _)| t.clone()),
                    "a11y_value_rect": a11y_value.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
                    "a11y_has_full_path": a11y_value.is_some(), "full_len": full.chars().count()}),
        ),
    );
    // Visible value: the painted text that is a middle-truncated full path.
    let visible = painted
        .iter()
        .find(|(t, _)| f16_is_middle_truncation(t, &full, F16_MAX_CHARS))
        .cloned();
    f16_chk(
        r,
        checks[4],
        visible.is_some() && visible.as_ref().map(|(t, _)| t.as_str()) != Some(full.as_str()),
        Some(json!({
            "visible": visible.as_ref().map(|(t, _)| t.clone()),
            "visible_rect": visible.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
            "expected_56": f16_truncate_middle(&full, F16_MAX_CHARS),
            "full": full, "max_chars": F16_MAX_CHARS,
            "painted_long_paths": painted.iter().filter(|(t, _)| t.contains('…') || t.contains("t16long")).map(|(t, rc)| json!({"text": t, "rect": f16_rect_json(*rc)})).collect::<Vec<_>>(),
        })),
    );
    // Fits: <= 420 px wide, single 16 px line, inside the dialog frame; no
    // painted dialog text overflows the dialog right edge.
    let fits = {
        let frame_ok = match frame {
            Some(fr) => painted.iter().all(|(_, rc)| {
                fr.expand(8.0).contains(rc.center()) && rc.right() <= fr.right() + 1.0
            }),
            None => false,
        };
        let value_ok = visible
            .as_ref()
            .map(|(_, rc)| {
                rc.width() <= F16_MAX_PX + 0.5
                    && rc.height() <= 24.0
                    && frame
                        .map(|fr| rc.right() <= fr.right() - 8.0)
                        .unwrap_or(false)
                    && frame.map(|fr| rc.left() >= fr.left()).unwrap_or(false)
            })
            .unwrap_or(false);
        frame_ok && value_ok
    };
    f16_chk(
        r,
        checks[5],
        fits,
        Some(json!({
            "frame": frame.map(f16_rect_json),
            "visible_rect": visible.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
            "max_px": F16_MAX_PX,
            "painted": f16_painted_json(&painted),
        })),
    );
    let tail_seg = long.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let tail12: String = tail_seg
        .chars()
        .rev()
        .take(12)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let keeps_tail = visible
        .as_ref()
        .map(|(t, _)| t.starts_with('/') && (t.ends_with(&tail12) || t.contains(tail_seg)))
        .unwrap_or(false);
    f16_chk(
        r,
        checks[6],
        keeps_tail,
        Some(json!({"visible": visible.as_ref().map(|(t, _)| t.clone()),
                    "tail_segment": tail_seg, "tail12": tail12})),
    );
    // Full path reachable via hover tooltip (UX_DELTA §3).
    let hover_pos = visible
        .as_ref()
        .map(|(_, rc)| rc.center())
        .or_else(|| a11y_value.as_ref().map(|(_, rc)| rc.center()));
    let mut tooltip_texts: Vec<String> = Vec::new();
    if let Some(pos) = hover_pos {
        h.hover_at(pos);
        for _ in 0..90 {
            h.step();
        }
        // Tooltip may be painted and/or exposed as a label anywhere.
        let all_labels = f16_all_label_texts(&h);
        let all_painted = f16_painted_texts(&h);
        for t in all_labels
            .into_iter()
            .chain(all_painted.into_iter().map(|(t, _)| t))
        {
            if t.contains(&full) && !tooltip_texts.contains(&t) {
                tooltip_texts.push(t);
            }
        }
        h.hover_at(egui::pos2(4.0, 4.0));
        for _ in 0..4 {
            h.step();
        }
    }
    f16_chk(
        r,
        checks[7],
        !tooltip_texts.is_empty(),
        Some(json!({"hover_pos": hover_pos.map(|p| json!([p.x, p.y])),
                    "tooltip_texts_with_full_path": tooltip_texts})),
    );
    // Displayed == written: Export writes to the full nested folder.
    let exported = f16_click_in_dialog(&mut h, "Export");
    h.step();
    h.step();
    let out_file = long.join("model.stl");
    let status = h.state().status_message().to_string();
    let expected = f16_expected_export_status(F16_OBJ, &format!("{full}/model.stl"), 12);
    let file_ok =
        exported && h.state().dialog.is_none() && out_file.is_file() && status == expected;
    f16_chk(
        r,
        checks[8],
        file_ok,
        Some(
            json!({"exported": exported, "dialog_closed": h.state().dialog.is_none(),
                    "file": out_file, "exists": out_file.is_file(),
                    "status": status, "expected": expected}),
        ),
    );
    r.data = json!({
        "long_dir": full, "visible": visible.as_ref().map(|(t, _)| t.clone()),
        "visible_rect": visible.as_ref().map(|(_, rc)| f16_rect_json(*rc)),
        "frame": frame.map(f16_rect_json), "tooltip_texts": tooltip_texts,
        "status": status, "status_error": h.state().status_error,
    });
}

// ---------------------------------------------------------------------------
// Case: ui_fix16_export_destination_states
// ---------------------------------------------------------------------------

pub fn export_destination_states(r: &mut HarnessReport, out_dir: &Path) {
    let _case_dir = f6_abs(out_dir, "states");
    let proj = PathBuf::from(F16_SCRATCH).join("t16g");
    let checks = [
        "f16_states_fixture_imported",
        "f16_states_warning_dialog",
        "f16_states_warning_row_shows_project_dir",
        "f16_states_repair_first_keeps_row",
        "f16_states_after_repair_export_state",
        "f16_states_empty_scope_row_present",
    ];
    let Some(mut h) = f16_build_imported(
        r, "states", out_dir, &proj, F16_HOLE, 10, "f16_hole", checks[0],
    ) else {
        f16_fail_rest(r, &checks[1..], "import failed", json!({"proj": proj}));
        return;
    };
    let open = f16_open_export(&mut h);
    let warn_banner = has_label_contains(&h, "the model is not watertight");
    let buttons =
        has_label(&h, "Repair first") && has_label(&h, "Export anyway") && has_label(&h, "Cancel");
    f16_chk(
        r,
        checks[1],
        open && warn_banner && buttons,
        Some(
            json!({"open": open, "banner": warn_banner, "buttons": buttons,
                    "labels": f16_labels_json(&f16_dialog_labels(&h))}),
        ),
    );
    if !open || !warn_banner {
        f16_fail_rest(r, &checks[2..], "warning state not reached", json!({}));
        return;
    }
    let row_warn = f16_row(&h, &proj);
    f16_chk(
        r,
        checks[2],
        row_warn.label_present && row_warn.a11y_value.is_some() && row_warn.painted_value.is_some(),
        Some(json!({"project_dir": proj, "labels": f16_labels_json(&row_warn.labels)})),
    );
    // `Repair first`: fixes the holey cube in place; the dialog refreshes in
    // place — row, file name and browse_dir stay intact.
    let name_before = f16_dialog_export_file_name(&h).unwrap_or_default();
    let clicked = f16_click_in_dialog(&mut h, "Repair first");
    h.step();
    h.step();
    let dialog_still_export = matches!(h.state().dialog, Some(Dialog::Export(_)));
    let name_after = f16_dialog_export_file_name(&h).unwrap_or_default();
    let row_after = f16_row(&h, &proj);
    let row_intact = clicked
        && dialog_still_export
        && name_before == name_after
        && name_after == "model.stl"
        && row_after.label_present
        && row_after.a11y_value.is_some()
        && row_after.painted_value.is_some();
    f16_chk(
        r,
        checks[3],
        row_intact,
        Some(
            json!({"clicked": clicked, "dialog_still_export": dialog_still_export,
                    "file_name_before": name_before, "file_name_after": name_after,
                    "labels": f16_labels_json(&row_after.labels), "status": h.state().status_message()}),
        ),
    );
    let status_repaired = h.state().status_message().to_string();
    let after_ok = dialog_still_export
        && status_repaired == "Repaired — ready to export."
        && has_label(&h, "Export")
        && !has_label_contains(&h, "the model is not watertight");
    f16_chk(
        r,
        checks[4],
        after_ok,
        Some(
            json!({"status": status_repaired, "export_button": has_label(&h, "Export"),
                    "warning_banner": has_label_contains(&h, "the model is not watertight"),
                    "labels": f16_labels_json(&f16_dialog_labels(&h))}),
        ),
    );
    // Empty-scope state: dialog was opened through the UI; clearing the scene
    // (public Engine.scene) makes the dialog body show the empty-scope state.
    // UX_DELTA §1: the Save to row stays visible there too.
    {
        let st = h.state_mut();
        st.engine.scene.objects.clear();
        st.engine.scene.selection.clear();
    }
    h.step();
    h.step();
    let empty_msg = has_label_contains(&h, "Nothing to export — the scene is empty.");
    let row_empty = f16_row(&h, &proj);
    let export_disabled = f16_dialog_buttons_disabled(&h, "Export") == Some(true);
    f16_chk(
        r,
        checks[5],
        empty_msg
            && export_disabled
            && row_empty.label_present
            && row_empty.a11y_value.is_some()
            && row_empty.painted_value.is_some(),
        Some(
            json!({"empty_message": empty_msg, "export_disabled": export_disabled,
                    "row_label_present": row_empty.label_present,
                    "a11y_value": row_empty.a11y_value.as_ref().map(|(t, _)| t.clone()),
                    "painted_value": row_empty.painted_value.as_ref().map(|(t, _)| t.clone()),
                    "labels": f16_labels_json(&row_empty.labels)}),
        ),
    );
    r.data = json!({
        "proj": proj, "warning_row": f16_labels_json(&row_warn.labels),
        "status_after_repair": status_repaired, "empty_row": f16_labels_json(&row_empty.labels),
    });
}
