//! Phase 3.8-fix (phase3-fix8) — DR8-T2/T3 acceptance through the real widgets.
//! Independent harness cases owned by @application-tester.
//!
//! Cases:
//!   ui_fix14_repair_dialog_states  sync (<=50k) dialog matrix:
//!        (i)  repaired small mesh -> report dialog, Result: Repaired, no
//!             `Try deep repair (slower)` and deep_offer == false;
//!        (ii) partial/could-not with residue even when issues_remaining == 0
//!             (open-squares fixture, the dragon-head class) -> report dialog
//!             with honest accounting and the deep offer present + enabled;
//!        (iii) repair Err on the sync path (stale repair-banner name after
//!             the object is deleted) -> report dialog opens with the error
//!             sentence item, `Result: Could not repair — ...`, deep offer.
//!   ui_fix14_recovery_deep  partial generated fixture -> offer -> click
//!        `Try deep repair (slower)` -> completes repaired (strict, undo +1).
//!   ui_fix14_dragon_repair  async (>50k) dragon-head flow: open the scratch
//!        copy -> Repair -> honest report dialog; repaired => no offer,
//!        otherwise offer present. Also covers the async Err path via a
//!        stale multi-name repair banner whose total tris > 50k.

use crate::HarnessReport;
use crate::adapter::*;
use crate::fix6::*;
use crate::fix10::f10_frame;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, RepairReportDlg};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) const F14_DEEP_LABEL: &str = "Try deep repair (slower)";
pub(crate) const F14_DRAGON: &str =
    "/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl";
const F14_DRAGON_BYTES: u64 = 25_001_934;
const F14_DRAGON_TRIS: usize = 500_037;

// ---------------------------------------------------------------------------
// Fixtures (all generated deterministically in the case output dir)
// ---------------------------------------------------------------------------

fn f14_write_stl(path: &Path, mesh: &fettle_geom::Mesh) {
    let bytes = fettle_io::stl::write_binary(mesh);
    std::fs::write(path, bytes).expect("write fixture STL");
}

/// Small repairable mesh: grid cube with deleted faces, flipped faces and a
/// few duplicate triangles -> sync repair reaches `repaired` + strict.
fn f14_make_damaged_cube(dir: &Path) -> PathBuf {
    let path = dir.join("f14_damaged_cube.stl");
    if !path.is_file() {
        let mut mesh = grid_cube_mesh(8, 8.0);
        let mut tris: Vec<[u32; 3]> = mesh
            .tris
            .iter()
            .enumerate()
            .filter(|(k, _)| k % 37 != 0 && k % 41 != 5)
            .map(|(_, t)| *t)
            .collect();
        for (k, t) in tris.iter_mut().enumerate() {
            if k % 23 == 0 {
                t.swap(1, 2);
            }
        }
        let dup: Vec<[u32; 3]> = tris.iter().take(3).copied().collect();
        tris.extend(dup);
        mesh.tris = tris;
        f14_write_stl(&path, &mesh);
    }
    path
}

/// Two disconnected double-sided squares (8 tris). Repair closes each sheet
/// into a zero-volume closed shell: partial outcome with strict watertight
/// false while the report can say `0 remaining` (dragon-head class, sync).
fn f14_make_open_squares(dir: &Path) -> PathBuf {
    let path = dir.join("f14_open_squares.stl");
    if !path.is_file() {
        let mesh = fettle_geom::Mesh {
            positions: vec![
                fettle_geom::Vec3::new(-2.0, -2.0, -2.0),
                fettle_geom::Vec3::new(2.0, -2.0, -2.0),
                fettle_geom::Vec3::new(2.0, 2.0, -2.0),
                fettle_geom::Vec3::new(-2.0, 2.0, -2.0),
                fettle_geom::Vec3::new(-2.0, -2.0, 2.0),
                fettle_geom::Vec3::new(2.0, -2.0, 2.0),
                fettle_geom::Vec3::new(2.0, 2.0, 2.0),
                fettle_geom::Vec3::new(-2.0, 2.0, 2.0),
            ],
            tris: vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7]],
        };
        f14_write_stl(&path, &mesh);
    }
    path
}

/// Grid cube with the last `drop` triangles removed -> non-watertight (so the
/// import banner offers repair) and deterministic tri count.
fn f14_make_open_grid(
    dir: &Path,
    name: &str,
    n: usize,
    size: f64,
    drop: usize,
) -> (PathBuf, usize) {
    let path = dir.join(name);
    let mut mesh = grid_cube_mesh(n, size);
    let total = mesh.tris.len() - drop;
    if !path.is_file() {
        mesh.tris.truncate(total);
        f14_write_stl(&path, &mesh);
    }
    (path, total)
}

/// Grid cube n=20 (4800 tris) + one small closed cube touching a top-face grid
/// vertex + every 53rd triangle deleted. Normal repair leaves a boundary
/// residue (partial, deep offer); deep repair converges to strict repaired.
fn f14_make_recovery_fixture(dir: &Path) -> PathBuf {
    let path = dir.join("f14_recovery.stl");
    if !path.is_file() {
        let n = 20usize;
        let size = 20.0f64;
        let step = size / n as f64;
        let mut mesh = grid_cube_mesh(n, size);
        let (cx, cy, cz, s) = (3.0 * step, 4.0 * step, size, 0.5 * step);
        let base = mesh.positions.len() as u32;
        mesh.positions.extend([
            fettle_geom::Vec3::new(cx, cy, cz),
            fettle_geom::Vec3::new(cx + 2.0 * s, cy, cz),
            fettle_geom::Vec3::new(cx + 2.0 * s, cy + 2.0 * s, cz),
            fettle_geom::Vec3::new(cx, cy + 2.0 * s, cz),
            fettle_geom::Vec3::new(cx, cy, cz + 2.0 * s),
            fettle_geom::Vec3::new(cx + 2.0 * s, cy, cz + 2.0 * s),
            fettle_geom::Vec3::new(cx + 2.0 * s, cy + 2.0 * s, cz + 2.0 * s),
            fettle_geom::Vec3::new(cx, cy + 2.0 * s, cz + 2.0 * s),
        ]);
        const FACES: [[u32; 3]; 12] = [
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [2, 3, 7],
            [2, 7, 6],
            [1, 2, 6],
            [1, 6, 5],
            [3, 0, 4],
            [3, 4, 7],
        ];
        mesh.tris.extend(
            FACES
                .iter()
                .map(|f| [f[0] + base, f[1] + base, f[2] + base]),
        );
        let tris: Vec<[u32; 3]> = mesh
            .tris
            .iter()
            .enumerate()
            .filter(|(k, _)| k % 53 != 0)
            .map(|(_, t)| *t)
            .collect();
        mesh.tris = tris;
        f14_write_stl(&path, &mesh);
    }
    path
}

/// Dragon-head scratch copy when present (size pinned); otherwise a generated
/// ~475k-tri damaged grid cube so the case is runnable on a clean machine.
fn f14_dragon_fixture(dir: &Path) -> (PathBuf, usize, String) {
    let copy = PathBuf::from(F14_DRAGON);
    if copy.is_file() && std::fs::metadata(&copy).map(|m| m.len()).unwrap_or(0) == F14_DRAGON_BYTES
    {
        return (
            copy,
            F14_DRAGON_TRIS,
            "dragon_head_1 scratch copy".to_string(),
        );
    }
    let path = dir.join("f14_large_async_fallback.stl");
    if !path.is_file() {
        let mut mesh = grid_cube_mesh(200, 100.0);
        let tris: Vec<[u32; 3]> = mesh
            .tris
            .iter()
            .enumerate()
            .filter(|(k, _)| k % 97 != 0)
            .map(|(_, t)| *t)
            .collect();
        mesh.tris = tris;
        f14_write_stl(&path, &mesh);
    }
    let tris = std::fs::read(&path)
        .ok()
        .map(|b| {
            if b.len() >= 84 {
                u32::from_le_bytes([b[80], b[81], b[82], b[83]]) as usize
            } else {
                0
            }
        })
        .unwrap_or(0);
    (
        path,
        tris,
        "generated large fallback (dragon copy missing)".to_string(),
    )
}

fn f14_sha256(path: &Path) -> Option<String> {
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

// ---------------------------------------------------------------------------
// Widget / state probes
// ---------------------------------------------------------------------------

/// Visible label containing `needle` inside the modal dialog frame only (so a
/// status-bar string with the same words cannot satisfy the check).
fn f14_label_contains_in_dialog(h: &AppHarness, needle: &str) -> bool {
    let Some(frame) = f10_frame(h) else {
        return false;
    };
    h.query_all_by_label_contains(needle)
        .any(|n| frame.expand(4.0).contains(n.rect().center()))
}

fn f14_report(h: &AppHarness) -> Option<RepairReportDlg> {
    match &h.state().dialog {
        Some(Dialog::RepairReport(d)) => Some(d.clone()),
        _ => None,
    }
}

/// (button present in the widget tree, button enabled)
fn f14_deep_button(h: &AppHarness) -> (bool, bool) {
    (
        has_label(h, F14_DEEP_LABEL),
        enabled_node(h, F14_DEEP_LABEL).is_some(),
    )
}

fn f14_click_in_dialog(h: &mut AppHarness, label: &str) -> bool {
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

fn f14_open_menu(h: &mut AppHarness, menu: &str, item: &str) -> bool {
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

fn f14_wait_idle(h: &mut AppHarness, timeout: Duration) -> (bool, f64, Vec<String>) {
    let t0 = Instant::now();
    let mut samples = Vec::new();
    let mut last = String::new();
    let mut timed_out = false;
    let mut guard = 0usize;
    loop {
        h.step();
        guard += 1;
        if let Some(p) = h.state().async_progress() {
            if p != last {
                samples.push(p.clone());
                last = p;
            }
        }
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
    (timed_out, t0.elapsed().as_secs_f64(), samples)
}

fn f14_import(h: &mut AppHarness, want_objects: usize, timeout: Duration) -> (bool, bool, f64) {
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
        f14_click_in_dialog(h, "Import")
    } else {
        false
    };
    let (to, _, _) = f14_wait_idle(h, timeout);
    let ok = opened
        && clicked
        && !to
        && h.state().scene().objects.len() == want_objects
        && !has_label_contains(h, "Importing…");
    (ok, to, t0.elapsed().as_secs_f64())
}

fn f14_select(h: &mut AppHarness, name: &str) -> bool {
    if let Some(nd) = enabled_node(h, name) {
        nd.click();
        h.step();
        h.step();
        h.state()
            .scene()
            .objects
            .iter()
            .any(|o| o.name == name && h.state().scene().selection.contains(&o.id))
    } else {
        false
    }
}

fn f14_scene_diag(h: &AppHarness) -> (bool, serde_json::Value, usize) {
    if let Some(o) = h.state().scene().objects.first() {
        let (d, wt, _) = f6_mesh_diag(&o.mesh);
        (wt, f6_diag_json(&d), o.mesh.tris.len())
    } else {
        (false, json!(null), 0)
    }
}

fn f14_check_mesh(path: &Path) -> Option<serde_json::Value> {
    let script = repo_root().join("tools/verify/check_mesh.py");
    let out = std::process::Command::new("python3")
        .arg(&script)
        .arg(path)
        .arg("--json")
        .output()
        .ok()?;
    serde_json::from_slice(&out.stdout).ok()
}

fn f14_strict_cm(cm: &serde_json::Value) -> bool {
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

fn f14_save_scene(h: &AppHarness, path: &Path) -> bool {
    if let Some(o) = h.state().scene().objects.first() {
        std::fs::write(path, fettle_io::stl::write_binary(&o.mesh)).is_ok()
    } else {
        false
    }
}

/// A report is clean only when it says Repaired/Checked + watertight.
fn f14_clean(d: &RepairReportDlg) -> bool {
    (d.result.starts_with("Result: Repaired") || d.result.starts_with("Result: Checked"))
        && d.after.contains(", watertight, ")
        && !d.after.contains("not watertight")
        && !d.result.contains("NOT watertight")
}

fn f14_report_json(d: &RepairReportDlg) -> serde_json::Value {
    json!({
        "title": d.title, "before": d.before, "after": d.after,
        "result": d.result, "deep_offer": d.deep_offer, "items": d.items
    })
}

// ---------------------------------------------------------------------------
// Case: ui_fix14_repair_dialog_states
// ---------------------------------------------------------------------------

pub fn repair_dialog_states(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix14_repair_dialog_states");

    // ---- (i) repaired small mesh: report dialog, no deep offer -----------
    let rep_fix = f14_make_damaged_cube(&dir);
    let mut h = f6_make_harness(Some(rep_fix.clone()), dir.join("settings_repaired.json"));
    h.step();
    h.step();
    let (imp_ok, _, imp_wall) = f14_import(&mut h, 1, Duration::from_secs(90));
    let tri = f6_scene_tris(&h);
    if !imp_ok || tri == 0 {
        for name in [
            "f14_repaired_dialog_opens",
            "f14_repaired_result_and_scene_strict",
            "f14_repaired_no_deep_offer",
        ] {
            chk(
                r,
                name,
                false,
                Some(json!({"reason": "repaired fixture import failed", "tris": tri})),
            );
        }
    } else {
        let _ = f14_select(&mut h, "f14_damaged_cube");
        let opened = f14_open_menu(&mut h, "Modify", "Repair");
        h.step();
        h.step();
        let rep = f14_report(&h);
        let (strict_scene, diag, tris_after) = f14_scene_diag(&h);
        let (present, enabled) = f14_deep_button(&h);
        chk(
            r,
            "f14_repaired_dialog_opens",
            opened && rep.is_some(),
            Some(
                json!({"menu_opened": opened, "import_wall_s": imp_wall, "tris_before": tri,
                        "dialog": format!("{:?}", h.state().dialog).chars().take(120).collect::<String>()}),
            ),
        );
        let clean_ok = rep.as_ref().map(f14_clean).unwrap_or(false);
        chk(
            r,
            "f14_repaired_result_and_scene_strict",
            clean_ok
                && strict_scene
                && !rep
                    .as_ref()
                    .map(|d| d.result.contains("NOT watertight"))
                    .unwrap_or(true)
                && tris_after > 0,
            Some(
                json!({"report": rep.as_ref().map(f14_report_json), "strict_scene": strict_scene,
                        "scene_diag": diag, "tris_after": tris_after, "clean_ok": clean_ok}),
            ),
        );
        chk(
            r,
            "f14_repaired_no_deep_offer",
            rep.as_ref().map(|d| !d.deep_offer).unwrap_or(false) && !present && !enabled,
            Some(json!({"report": rep.as_ref().map(f14_report_json),
                        "deep_button_present": present, "deep_button_enabled": enabled})),
        );
    }

    // ---- (ii) partial with 0 remaining (open squares): residue => offer ---
    let sq = f14_make_open_squares(&dir);
    let mut h2 = f6_make_harness(Some(sq.clone()), dir.join("settings_open_squares.json"));
    h2.step();
    h2.step();
    let (imp2_ok, _, _) = f14_import(&mut h2, 1, Duration::from_secs(60));
    if !imp2_ok || f6_scene_tris(&h2) != 4 {
        for name in [
            "f14_partial_zero_remaining_dialog_opens",
            "f14_partial_zero_remaining_report_consistent",
            "f14_partial_zero_remaining_no_zero_remaining_nonwatertight",
            "f14_partial_zero_remaining_deep_offer_present_enabled",
        ] {
            chk(
                r,
                name,
                false,
                Some(
                    json!({"reason": "open-squares fixture import failed", "tris": f6_scene_tris(&h2)}),
                ),
            );
        }
    } else {
        let _ = f14_select(&mut h2, "f14_open_squares");
        let opened = f14_open_menu(&mut h2, "Modify", "Repair");
        h2.step();
        h2.step();
        let rep = f14_report(&h2);
        let (strict_scene, diag, tris_after) = f14_scene_diag(&h2);
        let (present, enabled) = f14_deep_button(&h2);
        let clean = rep.as_ref().map(f14_clean).unwrap_or(false);
        chk(
            r,
            "f14_partial_zero_remaining_dialog_opens",
            opened && rep.is_some(),
            Some(json!({"menu_opened": opened, "tris_after": tris_after,
                        "dialog": format!("{:?}", h2.state().dialog).chars().take(120).collect::<String>()})),
        );
        // Honesty: a clean claim must match independent strict diagnostics.
        let consistent = rep
            .as_ref()
            .map(|d| {
                let says_wt =
                    d.after.contains(", watertight, ") && !d.after.contains("not watertight");
                (clean == strict_scene) && (says_wt == strict_scene)
            })
            .unwrap_or(false);
        chk(
            r,
            "f14_partial_zero_remaining_report_consistent",
            consistent,
            Some(
                json!({"report": rep.as_ref().map(f14_report_json), "strict_scene": strict_scene,
                        "scene_diag": diag, "clean": clean, "consistent": consistent}),
            ),
        );
        // DoD #3: never `0 remaining` with a non-watertight result.
        let not_wt_text = rep
            .as_ref()
            .map(|d| d.result.contains("NOT watertight") || d.after.contains("not watertight"))
            .unwrap_or(false);
        let zero_rem = rep
            .as_ref()
            .map(|d| d.result.contains("0 remaining"))
            .unwrap_or(false);
        chk(
            r,
            "f14_partial_zero_remaining_no_zero_remaining_nonwatertight",
            rep.is_some() && (!(not_wt_text || !strict_scene) || !zero_rem),
            Some(
                json!({"report": rep.as_ref().map(f14_report_json), "strict_scene": strict_scene,
                        "not_watertight_text": not_wt_text, "says_0_remaining": zero_rem}),
            ),
        );
        // D-F8-1: not clean => deep offer present and enabled.
        let offer_ok = rep
            .as_ref()
            .map(|d| {
                if clean {
                    !d.deep_offer && !present
                } else {
                    d.deep_offer && present && enabled
                }
            })
            .unwrap_or(false);
        chk(
            r,
            "f14_partial_zero_remaining_deep_offer_present_enabled",
            offer_ok,
            Some(
                json!({"report": rep.as_ref().map(f14_report_json), "clean": clean,
                        "deep_button_present": present, "deep_button_enabled": enabled}),
            ),
        );
    }

    // ---- (iii-sync) repair Err: stale repair-banner name after delete -----
    let (small, _small_tris) = f14_make_open_grid(&dir, "f14_err_small.stl", 2, 4.0, 2);
    let mut h3 = f6_make_harness(Some(small.clone()), dir.join("settings_err_sync.json"));
    h3.step();
    h3.step();
    let (imp3_ok, _, _) = f14_import(&mut h3, 1, Duration::from_secs(60));
    let banner_before = has_label(&h3, "Repair now");
    let _ = f14_select(&mut h3, "f14_err_small");
    h3.key_press(egui::Key::Delete);
    h3.step();
    h3.step();
    let deleted = h3.state().scene().objects.is_empty();
    let banner_after = has_label(&h3, "Repair now");
    let setup_ok = imp3_ok && banner_before && deleted && banner_after;
    let digest_before = h3.state().scene_digest();
    let undo_before = h3.state().engine().undo_depth();
    let clicked = if let Some(n) = enabled_node(&h3, "Repair now") {
        n.click();
        h3.step();
        h3.step();
        true
    } else {
        false
    };
    let (to3, wall3, _) = f14_wait_idle(&mut h3, Duration::from_secs(30));
    let rep = f14_report(&h3);
    let status3 = h3.state().status_message().to_string();
    let (present, enabled) = f14_deep_button(&h3);
    let detail3 = json!({
        "setup_ok": setup_ok, "import_ok": imp3_ok, "banner_before": banner_before,
        "deleted": deleted, "banner_after": banner_after, "clicked": clicked,
        "timed_out": to3, "wall_s": wall3, "status": status3,
        "report": rep.as_ref().map(f14_report_json),
        "deep_button_present": present, "deep_button_enabled": enabled,
        "objects_after": h3.state().scene().objects.len(),
        "scene_unchanged": h3.state().scene_digest() == digest_before
            && h3.state().engine().undo_depth() == undo_before
    });
    let sentence = rep.as_ref().and_then(|d| {
        d.items
            .iter()
            .find(|s| s.to_lowercase().contains("unknown object"))
            .cloned()
    });
    let sentence_ok = sentence
        .as_ref()
        .map(|s| s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
        .unwrap_or(false);
    let error_sentence = sentence.clone().unwrap_or_default();
    chk(
        r,
        "f14_error_sync_dialog_opens",
        setup_ok && clicked && !to3 && rep.is_some(),
        Some(detail3.clone()),
    );
    chk(
        r,
        "f14_error_sync_result_line",
        rep.as_ref()
            .map(|d| {
                d.result.starts_with("Result: Could not repair — ")
                    && d.result.to_lowercase().contains("unknown object")
            })
            .unwrap_or(false),
        Some(detail3.clone()),
    );
    chk(
        r,
        "f14_error_sync_error_sentence_item_visible",
        sentence_ok
            && f14_label_contains_in_dialog(&h3, "Unknown object")
            && error_sentence.to_lowercase().contains("f14_err_small"),
        Some(json!({"sentence": sentence,
                    "visible_in_dialog": f14_label_contains_in_dialog(&h3, "Unknown object"),
                    "report": rep.as_ref().map(f14_report_json)})),
    );
    chk(
        r,
        "f14_error_sync_deep_offer_enabled",
        rep.as_ref().map(|d| d.deep_offer).unwrap_or(false) && present && enabled,
        Some(json!({"report": rep.as_ref().map(f14_report_json),
                    "deep_button_present": present, "deep_button_enabled": enabled})),
    );
    let no_fake_zeros = rep
        .as_ref()
        .map(|d| {
            !d.before.contains("0 tris")
                && !d.after.contains("0 tris")
                && !d.result.contains("0 found")
                && !d.result.contains("0 remaining")
                && !f14_fake_metric(d)
        })
        .unwrap_or(false);
    chk(
        r,
        "f14_error_sync_no_invented_numbers",
        no_fake_zeros,
        Some(
            json!({"report": rep.as_ref().map(f14_report_json), "no_fake_zeros": no_fake_zeros,
                    "scene_unchanged": detail3["scene_unchanged"]}),
        ),
    );
    // UX 75 / D-F8-2: metrics are unknown on an Err -> Before:/After: omitted.
    let no_metrics3 = rep
        .as_ref()
        .map(|d| {
            d.before.trim().is_empty()
                && d.after.trim().is_empty()
                && !f14_label_contains_in_dialog(&h3, "Before:")
                && !f14_label_contains_in_dialog(&h3, "After:")
        })
        .unwrap_or(false);
    chk(
        r,
        "f14_error_sync_no_metrics_lines",
        no_metrics3,
        Some(json!({"report": rep.as_ref().map(f14_report_json),
                    "before_label_visible": f14_label_contains_in_dialog(&h3, "Before:"),
                    "after_label_visible": f14_label_contains_in_dialog(&h3, "After:")})),
    );
    // UX 75: deep repair from the error dialog runs and re-renders honestly
    // (the still-missing target errors again; dialog + enabled offer return).
    let deep_clicked3 = f14_click_in_dialog(&mut h3, F14_DEEP_LABEL);
    let (to3d, wall3d, samples3d) = f14_wait_idle(&mut h3, Duration::from_secs(30));
    let rep3d = f14_report(&h3);
    let (present3d, enabled3d) = f14_deep_button(&h3);
    chk(
        r,
        "f14_error_sync_deep_retry_rerenders_error_honestly",
        deep_clicked3
            && !to3d
            && rep3d
                .as_ref()
                .map(|d| {
                    d.result.starts_with("Result: Could not repair — ")
                        && d.result.to_lowercase().contains("unknown object")
                })
                .unwrap_or(false)
            && present3d
            && enabled3d,
        Some(
            json!({"deep_clicked": deep_clicked3, "timed_out": to3d, "wall_s": wall3d,
                    "busy_samples": samples3d,
                    "report_after_deep": rep3d.as_ref().map(f14_report_json),
                    "deep_button_present": present3d, "deep_button_enabled": enabled3d}),
        ),
    );

    // ---- (iii-async) repair Err on the >50k path -------------------------
    let (large, large_tris) = f14_make_open_grid(&dir, "f14_err_large.stl", 80, 32.0, 2);
    let mut h4 = f6_make_harness(Some(small.clone()), dir.join("settings_err_async.json"));
    h4.step();
    h4.step();
    let (imp4a_ok, _, _) = f14_import(&mut h4, 1, Duration::from_secs(60));
    let _ = f14_select(&mut h4, "f14_err_small");
    h4.state_mut().queue_dialog_path(large.clone());
    let (imp4b_ok, _, _) = f14_import(&mut h4, 2, Duration::from_secs(120));
    let banner_all = has_label(&h4, "Repair all");
    let _ = f14_select(&mut h4, "f14_err_small");
    h4.key_press(egui::Key::Delete);
    h4.step();
    h4.step();
    let deleted4 = h4.state().scene().objects.len() == 1;
    let banner_all_after = has_label(&h4, "Repair all");
    let setup4 = imp4a_ok
        && imp4b_ok
        && banner_all
        && deleted4
        && banner_all_after
        && f6_scene_tris(&h4) == large_tris
        && large_tris > 50_000;
    let digest4_before = h4.state().scene_digest();
    let undo4_before = h4.state().engine().undo_depth();
    let mut busy_seen = false;
    let clicked4 = if let Some(n) = enabled_node(&h4, "Repair all") {
        n.click();
        h4.step();
        busy_seen |= h4.state().is_busy();
        true
    } else {
        false
    };
    let t4 = Instant::now();
    let mut samples4 = Vec::new();
    let mut timed_out4 = false;
    loop {
        h4.step();
        if h4.state().is_busy() {
            busy_seen = true;
        }
        if let Some(p) = h4.state().async_progress() {
            if !samples4.contains(&p) {
                samples4.push(p);
            }
        }
        if !h4.state().is_busy() {
            break;
        }
        if t4.elapsed() >= Duration::from_secs(60) {
            timed_out4 = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h4.step();
    h4.step();
    let rep4 = f14_report(&h4);
    let status4 = h4.state().status_message().to_string();
    let (present4, enabled4) = f14_deep_button(&h4);
    let detail4 = json!({
        "setup_ok": setup4, "import_a": imp4a_ok, "import_b": imp4b_ok,
        "banner_all_before": banner_all, "deleted_small": deleted4,
        "banner_all_after": banner_all_after, "large_tris": large_tris,
        "clicked": clicked4, "busy_seen": busy_seen, "busy_samples": samples4,
        "timed_out": timed_out4, "wall_s": t4.elapsed().as_secs_f64(),
        "status": status4, "report": rep4.as_ref().map(f14_report_json),
        "deep_button_present": present4, "deep_button_enabled": enabled4,
        "scene_unchanged": h4.state().scene_digest() == digest4_before
            && h4.state().engine().undo_depth() == undo4_before
            && f6_scene_tris(&h4) == large_tris
    });
    let sentence4 = rep4.as_ref().and_then(|d| {
        d.items
            .iter()
            .find(|s| s.to_lowercase().contains("unknown object"))
            .cloned()
    });
    let sentence4_ok = sentence4
        .as_ref()
        .map(|s| s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false))
        .unwrap_or(false);
    chk(
        r,
        "f14_error_async_dialog_opens",
        setup4 && clicked4 && !timed_out4 && rep4.is_some(),
        Some(detail4.clone()),
    );
    chk(
        r,
        "f14_error_async_branch_async_total_over_50k",
        setup4 && busy_seen && large_tris > 50_000,
        Some(
            json!({"busy_seen": busy_seen, "busy_samples": samples4, "large_tris": large_tris,
                    "setup_ok": setup4}),
        ),
    );
    chk(
        r,
        "f14_error_async_result_line",
        rep4.as_ref()
            .map(|d| {
                d.result.starts_with("Result: Could not repair — ")
                    && d.result.to_lowercase().contains("unknown object")
            })
            .unwrap_or(false),
        Some(detail4.clone()),
    );
    chk(
        r,
        "f14_error_async_error_sentence_item_visible",
        sentence4_ok && f14_label_contains_in_dialog(&h4, "Unknown object"),
        Some(json!({"sentence": sentence4,
                    "visible_in_dialog": f14_label_contains_in_dialog(&h4, "Unknown object"),
                    "report": rep4.as_ref().map(f14_report_json)})),
    );
    chk(
        r,
        "f14_error_async_deep_offer_enabled",
        rep4.as_ref().map(|d| d.deep_offer).unwrap_or(false) && present4 && enabled4,
        Some(json!({"report": rep4.as_ref().map(f14_report_json),
                    "deep_button_present": present4, "deep_button_enabled": enabled4})),
    );
    let no_fake4 = rep4
        .as_ref()
        .map(|d| {
            !d.before.contains("0 tris")
                && !d.after.contains("0 tris")
                && !d.result.contains("0 found")
                && !d.result.contains("0 remaining")
        })
        .unwrap_or(false);
    chk(
        r,
        "f14_error_async_no_invented_numbers",
        no_fake4,
        Some(
            json!({"report": rep4.as_ref().map(f14_report_json), "no_fake": no_fake4,
                    "scene_unchanged": detail4["scene_unchanged"]}),
        ),
    );
    let no_metrics4 = rep4
        .as_ref()
        .map(|d| {
            d.before.trim().is_empty()
                && d.after.trim().is_empty()
                && !f14_label_contains_in_dialog(&h4, "Before:")
                && !f14_label_contains_in_dialog(&h4, "After:")
        })
        .unwrap_or(false);
    chk(
        r,
        "f14_error_async_no_metrics_lines",
        no_metrics4,
        Some(json!({"report": rep4.as_ref().map(f14_report_json),
                    "before_label_visible": f14_label_contains_in_dialog(&h4, "Before:"),
                    "after_label_visible": f14_label_contains_in_dialog(&h4, "After:")})),
    );

    r.data = json!({"repaired_fixture": rep_fix.to_string_lossy(), "open_squares": sq.to_string_lossy(),
                    "err_small": small.to_string_lossy(), "err_large": large.to_string_lossy()});
}

/// Guard against an error dialog inventing zero before/after metrics.
fn f14_fake_metric(d: &RepairReportDlg) -> bool {
    let b = d.before.trim();
    let a = d.after.trim();
    (!b.is_empty() && b.contains("0 tris")) || (!a.is_empty() && a.contains("0 tris"))
}

// ---------------------------------------------------------------------------
// Case: ui_fix14_recovery_deep
// ---------------------------------------------------------------------------

pub fn recovery_deep(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix14_recovery_deep");
    let fix_path = f14_make_recovery_fixture(&dir);
    let mut h = f6_make_harness(Some(fix_path.clone()), dir.join("settings.json"));
    h.step();
    h.step();
    let (imp_ok, _, _) = f14_import(&mut h, 1, Duration::from_secs(90));
    let tris_before = f6_scene_tris(&h);
    if !imp_ok || tris_before == 0 {
        for name in [
            "f14_recovery_partial_report_offers_deep",
            "f14_recovery_deep_click_dispatches_async",
            "f14_recovery_completes_repaired_no_offer",
            "f14_recovery_scene_strict_check_mesh",
        ] {
            chk(
                r,
                name,
                false,
                Some(
                    json!({"reason": "recovery fixture import failed", "tris_before": tris_before}),
                ),
            );
        }
        return;
    }
    let _ = f14_select(&mut h, "f14_recovery");
    let digest0 = h.state().scene_digest();
    let undo0 = h.state().engine().undo_depth();
    let opened = f14_open_menu(&mut h, "Modify", "Repair");
    h.step();
    h.step();
    let rep0 = f14_report(&h);
    let (present0, enabled0) = f14_deep_button(&h);
    let clean0 = rep0.as_ref().map(f14_clean).unwrap_or(false);
    let partial_offer_ok = opened
        && rep0.is_some()
        && !clean0
        && rep0.as_ref().map(|d| d.deep_offer).unwrap_or(false)
        && present0
        && enabled0;
    chk(
        r,
        "f14_recovery_partial_report_offers_deep",
        partial_offer_ok,
        Some(
            json!({"menu_opened": opened, "report": rep0.as_ref().map(f14_report_json),
                    "deep_button_present": present0, "deep_button_enabled": enabled0,
                    "clean": clean0, "tris_before": tris_before}),
        ),
    );
    // Click the deep offer in the report dialog.
    let clicked = if partial_offer_ok {
        f14_click_in_dialog(&mut h, F14_DEEP_LABEL)
    } else {
        false
    };
    let busy_after_click = h.state().is_busy();
    let (to, wall, samples) = f14_wait_idle(&mut h, Duration::from_secs(180));
    let rep1 = f14_report(&h);
    let (strict_scene, diag, tris_after) = f14_scene_diag(&h);
    let (present1, enabled1) = f14_deep_button(&h);
    let saved = dir.join("f14_recovery_out.stl");
    let saved_ok = f14_save_scene(&h, &saved);
    let cm = if saved_ok {
        f14_check_mesh(&saved)
    } else {
        None
    };
    let cm_strict = cm.as_ref().map(f14_strict_cm).unwrap_or(false);
    let clean1 = rep1.as_ref().map(f14_clean).unwrap_or(false);
    chk(
        r,
        "f14_recovery_deep_click_dispatches_async",
        clicked
            && (busy_after_click
                || !samples.is_empty()
                || samples.iter().any(|s| s.starts_with("Deep repairing"))),
        Some(
            json!({"clicked": clicked, "busy_after_click": busy_after_click,
                    "busy_samples": samples, "wall_s": wall, "timed_out": to}),
        ),
    );
    chk(
        r,
        "f14_recovery_completes_repaired_no_offer",
        clicked
            && !to
            && rep1.is_some()
            && clean1
            && rep1.as_ref().map(|d| !d.deep_offer).unwrap_or(false)
            && !present1
            && !enabled1
            && h.state().engine().undo_depth() == undo0 + 1
            && h.state().scene_digest() != digest0,
        Some(
            json!({"report": rep1.as_ref().map(f14_report_json), "clean": clean1,
                    "deep_button_present": present1, "deep_button_enabled": enabled1,
                    "undo_before": undo0, "undo_after": h.state().engine().undo_depth(),
                    "digest_changed": h.state().scene_digest() != digest0,
                    "busy_samples": samples, "wall_s": wall}),
        ),
    );
    chk(
        r,
        "f14_recovery_scene_strict_check_mesh",
        strict_scene
            && cm_strict
            && cm
                .as_ref()
                .and_then(|v| v.get("triangles"))
                .and_then(|v| v.as_u64())
                == Some(tris_after as u64),
        Some(
            json!({"strict_scene": strict_scene, "scene_diag": diag, "check_mesh": cm,
                    "check_mesh_strict": cm_strict, "tris_after": tris_after,
                    "saved": saved.to_string_lossy()}),
        ),
    );
    r.data = json!({"fixture": fix_path.to_string_lossy(), "tris_before": tris_before,
                    "tris_after": tris_after, "deep_wall_s": wall,
                    "report_before": rep0.as_ref().map(f14_report_json),
                    "report_after": rep1.as_ref().map(f14_report_json),
                    "check_mesh": cm});
}

// ---------------------------------------------------------------------------
// Case: ui_fix14_dragon_repair
// ---------------------------------------------------------------------------

pub fn dragon_repair(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "ui_fix14_dragon_repair");
    let (fixture, want_tris, fixture_label) = f14_dragon_fixture(&dir);
    let sha = f14_sha256(&fixture);
    let mut h = f6_make_harness(Some(fixture.clone()), dir.join("settings.json"));
    h.step();
    h.step();
    let (imp_ok, imp_to, imp_wall) = f14_import(&mut h, 1, Duration::from_secs(360));
    let tris0 = f6_scene_tris(&h);
    chk(
        r,
        "f14_dragon_fixture_loaded",
        imp_ok && !imp_to && tris0 == want_tris && tris0 > 50_000,
        Some(
            json!({"fixture": fixture.to_string_lossy(), "fixture_label": fixture_label,
                    "sha256": sha, "bytes": std::fs::metadata(&fixture).map(|m| m.len()).unwrap_or(0),
                    "tris": tris0, "expected_tris": want_tris, "import_wall_s": imp_wall,
                    "import_timed_out": imp_to}),
        ),
    );
    if !imp_ok || tris0 != want_tris {
        for name in [
            "f14_dragon_repair_report_opens",
            "f14_dragon_report_honest_vs_scene",
            "f14_dragon_no_zero_remaining_nonwatertight",
            "f14_dragon_deep_offer_rule",
            "f14_dragon_status_thin_wall_digits",
        ] {
            chk(
                r,
                name,
                false,
                Some(json!({"reason": "fixture import failed", "tris": tris0})),
            );
        }
        return;
    }
    let obj_name = h
        .state()
        .scene()
        .objects
        .first()
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let _ = f14_select(&mut h, &obj_name);
    let opened = f14_open_menu(&mut h, "Modify", "Repair");
    // Async path: busy while the 500k repair runs.
    let mut busy_seen = false;
    let t0 = Instant::now();
    let mut samples = Vec::new();
    let mut timed_out = false;
    loop {
        h.step();
        if h.state().is_busy() {
            busy_seen = true;
        }
        if let Some(p) = h.state().async_progress() {
            if !samples.contains(&p) {
                samples.push(p);
            }
        }
        if !h.state().is_busy()
            && (matches!(h.state().dialog, Some(Dialog::RepairReport(_)))
                || t0.elapsed() > Duration::from_secs(3))
        {
            break;
        }
        if t0.elapsed() >= Duration::from_secs(360) {
            timed_out = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    h.step();
    h.step();
    let wall = t0.elapsed().as_secs_f64();
    let rep = f14_report(&h);
    let (strict_scene, diag, tris_after) = f14_scene_diag(&h);
    let (present, enabled) = f14_deep_button(&h);
    let saved = dir.join("f14_dragon_scene.stl");
    let saved_ok = f14_save_scene(&h, &saved);
    let cm = if saved_ok {
        f14_check_mesh(&saved)
    } else {
        None
    };
    let cm_strict = cm.as_ref().map(f14_strict_cm).unwrap_or(false);
    let clean = rep.as_ref().map(f14_clean).unwrap_or(false);
    let status = h.state().status_message().to_string();
    // N1 (D-F8-13): close the report dialog and record the status bar in both
    // states — the completion line set when the report opened (shown behind
    // the modal) and the line after `Close` (the dialog Result verbatim).
    let closed = f14_click_in_dialog(&mut h, "Close");
    let dialog_after_close = !matches!(h.state().dialog, Some(Dialog::RepairReport(_)));
    let status_after_close = h.state().status_message().to_string();
    let detail = json!({
        "fixture_label": fixture_label, "sha256": sha, "tris_before": tris0,
        "tris_after": tris_after, "opened": opened, "busy_seen": busy_seen,
        "busy_samples": samples, "wall_s": wall, "timed_out": timed_out,
        "report": rep.as_ref().map(f14_report_json), "clean": clean,
        "strict_scene": strict_scene, "scene_diag": diag,
        "check_mesh": cm, "check_mesh_strict": cm_strict,
        "deep_button_present": present, "deep_button_enabled": enabled,
        "status": status, "closed": closed, "dialog_after_close": dialog_after_close,
        "status_after_close": status_after_close
    });
    chk(
        r,
        "f14_dragon_repair_report_opens",
        opened && !timed_out && busy_seen && rep.is_some(),
        Some(detail.clone()),
    );
    // The report verdict must agree with the independent scene diagnostics
    // and check_mesh.py on the saved scene mesh. phase3-fix13 Branch A: a
    // watertight mesh that still carries residual self-intersections is
    // `Result: Partially repaired` / `Could not repair ... Mesh is watertight
    // but not cleanly printable.` — not a `clean` (Repaired/Checked) report.
    let residual_report = rep
        .as_ref()
        .map(|d| {
            d.result.starts_with("Result: Partially repaired")
                || d.result.starts_with("Result: Could not repair")
        })
        .unwrap_or(false);
    // Under Branch A the raw dragon repair is `Partially repaired` (residual
    // self-intersections): per the engine's repair_for_ui contract the scene is
    // mutated only when the repair succeeds, so the scene keeps the raw mesh
    // (500,037 tris, not strict) while the dialog shows the computed result
    // (After: 500,040 tris, watertight) and offers deep repair. Honest then
    // means: report not clean, scene unchanged, scene measurement consistent.
    let cm_tris = cm
        .as_ref()
        .and_then(|v| v.get("triangles"))
        .and_then(|v| v.as_u64())
        .unwrap_or(u64::MAX);
    let honest = if residual_report {
        !clean && tris_after == tris0 && !strict_scene && cm_strict == strict_scene
            && cm_tris == tris_after as u64
    } else {
        rep.as_ref()
            .map(|d| {
                let says_wt = d.after.contains(", watertight, ") && !d.after.contains("not watertight");
                (clean == strict_scene)
                    && (says_wt == strict_scene)
                    && (cm_strict == strict_scene)
                    && cm_tris == tris_after as u64
            })
            .unwrap_or(false)
    };
    chk(
        r,
        "f14_dragon_report_honest_vs_scene",
        honest,
        Some(
            json!({"report": rep.as_ref().map(f14_report_json), "clean": clean,
                    "strict_scene": strict_scene, "scene_diag": diag,
                    "check_mesh_strict": cm_strict, "check_mesh": cm, "honest": honest}),
        ),
    );
    let not_wt_text = rep
        .as_ref()
        .map(|d| d.result.contains("NOT watertight") || d.after.contains("not watertight"))
        .unwrap_or(false);
    let zero_rem = rep
        .as_ref()
        .map(|d| d.result.contains("0 remaining"))
        .unwrap_or(false);
    chk(
        r,
        "f14_dragon_no_zero_remaining_nonwatertight",
        rep.is_some() && (!(not_wt_text || !strict_scene) || !zero_rem),
        Some(
            json!({"report": rep.as_ref().map(f14_report_json), "strict_scene": strict_scene,
                    "not_watertight_text": not_wt_text, "says_0_remaining": zero_rem}),
        ),
    );
    let offer_ok = rep
        .as_ref()
        .map(|d| {
            if clean {
                !d.deep_offer && !present
            } else {
                d.deep_offer && present && enabled
            }
        })
        .unwrap_or(false);
    chk(
        r,
        "f14_dragon_deep_offer_rule",
        offer_ok,
        Some(
            json!({"report": rep.as_ref().map(f14_report_json), "clean": clean,
                    "deep_button_present": present, "deep_button_enabled": enabled,
                    "outcome": if clean { "repaired_no_offer_expected" } else { "residue_offer_expected" }}),
        ),
    );
    // N1 (D-F8-13): the status-bar thin-wall suffix must carry the same digits
    // as the dialog Result (`0.01 mm < 0.8 mm`, never the old `0 mm`) both on
    // the completion line and after closing the dialog; the gate compares the
    // dialog Result against the CLI Result line verbatim.
    // phase3-fix13 Branch A: the raw dragon repair reports residual
    // self-intersections (`Partially repaired — 5 found, 4 fixed, 1 remaining
    // (self-intersections). Mesh is watertight but not cleanly printable.`) and
    // NO unchecked-note suffix; the app status bar shows the canonical `Result:`
    // sentence at completion and after Close (one sentence source).
    const THIN_SUFFIX: &str = " Warning: thin walls — thinnest 0.01 mm < 0.8 mm.";
    let suffix = rep.as_ref().and_then(|d| {
        d.result
            .find(" Warning: thin walls")
            .map(|i| d.result[i..].to_string())
    });
    let thin_tail_exact = suffix.as_deref().map(|s| s == THIN_SUFFIX).unwrap_or(false);
    let n1_ok = thin_tail_exact
        && !suffix.as_deref().unwrap_or("").contains("thinnest 0 mm")
        && !status.contains("not checked")
        && status.starts_with("Result: Partially repaired — ")
        && status.ends_with(THIN_SUFFIX)
        && rep
            .as_ref()
            .map(|d| status == d.result && status_after_close == d.result)
            .unwrap_or(false);
    chk(
        r,
        "f14_dragon_status_thin_wall_digits",
        closed && dialog_after_close && n1_ok,
        Some(json!({
            "suffix": suffix, "status_at_completion": status,
            "status_after_close": status_after_close,
            "dialog_result": rep.as_ref().map(|d| d.result.clone()),
            "closed": closed, "dialog_after_close": dialog_after_close,
            "n1_ok": n1_ok
        })),
    );
    r.data = detail;
}
