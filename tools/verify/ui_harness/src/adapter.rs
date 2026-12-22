//! Real `FettleApp` adapter helpers and independent artifact checks.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, FettleApp};
use std::path::{Path, PathBuf};
use std::process::Command;

pub type AppHarness = Harness<'static, FettleApp>;

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

pub fn harness_with_paths(paths: Vec<String>) -> AppHarness {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                ..Default::default()
            })
        })
}

pub fn harness_sized(paths: Vec<String>, w: f32, h: f32) -> AppHarness {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                ..Default::default()
            })
        })
}

pub fn enabled_node<'a>(h: &'a AppHarness, label: &'a str) -> Option<egui_kittest::Node<'a>> {
    let all: Vec<_> = h.query_all_by_label(label).collect();
    let mut enabled: Vec<_> = all.into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    if let Some(pos) = enabled.iter().position(|n| n.accesskit_node().role() == egui::Role::Button) {
        return Some(enabled.swap_remove(pos));
    }
    enabled.into_iter().next()
}

pub fn click_enabled(h: &mut AppHarness, label: &str) -> bool {
    if let Some(n) = enabled_node(h, label) {
        n.click();
        h.run();
        true
    } else {
        false
    }
}

/// UI-T5: Properties starts with the `Snapping` section collapsed. Expand it
/// before querying or clicking snap controls (`Snap mode`, `Snap now`, ...).
pub fn ensure_snapping_open(h: &mut AppHarness) -> bool {
    if has_label(h, "Snap now") || has_label_contains(h, "Snap step") {
        return true;
    }
    if has_label(h, "Snapping") {
        if let Some(nd) = enabled_node(h, "Snapping") {
            nd.click();
        } else {
            let _ = click_enabled(h, "Snapping");
        }
        h.run();
    }
    has_label(h, "Snap now") || has_label_contains(h, "Snap mode")
}

/// Add a primitive through the current UI: direct click if the label is
/// already visible (legacy toolbar/inline path), otherwise open the T3
/// `+ Add ▾` palette first and click the palette item (`Add Box` etc.).
pub fn add_primitive(h: &mut AppHarness, label: &str) -> bool {
    if !has_label(h, label) && has_label(h, "+ Add ▾") {
        if let Some(nd) = enabled_node(h, "+ Add ▾") {
            nd.click();
        } else {
            h.get_by_label("+ Add ▾").click();
        }
        h.run();
    }
    if has_label(h, label) {
        if let Some(nd) = enabled_node(h, label) {
            nd.click();
            h.run();
            return true;
        }
    }
    false
}

pub fn open_menu(h: &mut AppHarness, menu: &str, item: &str) -> bool {
    if h.query_by_label(menu).is_none() {
        return false;
    }
    h.get_by_label(menu).click();
    h.run();
    let ok = if let Some(n) = enabled_node(h, item) {
        n.click();
        h.run();
        true
    } else {
        false
    };
    if !ok {
        h.key_press(egui::Key::Escape);
        h.run();
    }
    ok
}

pub fn all_disabled(h: &AppHarness, label: &str) -> Option<bool> {
    let all: Vec<_> = h.query_all_by_label(label).collect();
    if all.is_empty() {
        return None;
    }
    Some(all.iter().all(|n| n.accesskit_node().is_disabled()))
}

pub fn any_enabled(h: &AppHarness, label: &str) -> Option<bool> {
    let all: Vec<_> = h.query_all_by_label(label).collect();
    if all.is_empty() {
        return None;
    }
    Some(all.iter().any(|n| !n.accesskit_node().is_disabled()))
}

/// Focus field, select-all/delete, type text, Enter commit (numeric properties).
pub fn fill_enter(h: &mut AppHarness, label: &str, text: &str) -> bool {
    if h.query_by_label(label).is_none() {
        return false;
    }
    h.get_by_label(label).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.step();
    h.key_press(egui::Key::Enter);
    h.run();
    true
}

/// Focus field, select-all/delete, type text (dialog fields; no Enter).
pub fn fill_field(h: &mut AppHarness, label: &str, text: &str) -> bool {
    if h.query_by_label(label).is_none() {
        return false;
    }
    h.get_by_label(label).click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.run();
    true
}

pub fn has_label(h: &AppHarness, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

pub fn has_label_contains(h: &AppHarness, s: &str) -> bool {
    h.query_all_by_label_contains(s).next().is_some()
}

/// Independent strict check via tools/verify/check_model.py.
pub fn check_export(path: &Path) -> serde_json::Value {
    let script = repo_root().join("tools/verify/check_model.py");
    match Command::new("python3").arg(&script).arg("--json").arg(path).output() {
        Ok(p) if p.status.success() => serde_json::from_slice(&p.stdout)
            .unwrap_or_else(|e| serde_json::json!({"error": e.to_string()})),
        Ok(p) => serde_json::json!({"error": String::from_utf8_lossy(&p.stderr).to_string()}),
        Err(e) => serde_json::json!({"error": e.to_string()}),
    }
}

pub fn check_3mf_strict(path: &Path) -> serde_json::Value {
    let script = repo_root().join("tools/verify/check_3mf.py");
    match Command::new("python3")
        .arg(&script).arg("--json").arg("--strict-opc").arg(path).output()
    {
        Ok(p) => serde_json::from_slice(&p.stdout)
            .unwrap_or_else(|e| serde_json::json!({"error": e.to_string(), "exit": p.status.code()})),
        Err(e) => serde_json::json!({"error": e.to_string()}),
    }
}

pub fn rss_kb() -> Option<u64> {
    let txt = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    None
}

/// Deterministic exact-integer grid cube: 12*n^2 triangles, coordinates 0..size.
pub fn grid_cube_mesh(n: usize, size: f64) -> fettle_geom::Mesh {
    use fettle_geom::{Mesh, Vec3};
    let step = size / n as f64;
    let mut positions: Vec<Vec3> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for axis in 0..3 {
        let (ua, va) = ((axis + 1) % 3, (axis + 2) % 3);
        for high in [false, true] {
            let base = positions.len() as u32;
            let plane = if high { size } else { 0.0 };
            for j in 0..=n {
                for i in 0..=n {
                    let mut p = [0.0f64; 3];
                    p[axis] = plane;
                    p[ua] = i as f64 * step;
                    p[va] = j as f64 * step;
                    positions.push(Vec3::new(p[0], p[1], p[2]));
                }
            }
            let idx = |i: usize, j: usize| base + (j * (n + 1) + i) as u32;
            for j in 0..n {
                for i in 0..n {
                    let a = idx(i, j);
                    let b = idx(i + 1, j);
                    let c = idx(i + 1, j + 1);
                    let d = idx(i, j + 1);
                    if high {
                        tris.push([a, b, c]);
                        tris.push([a, c, d]);
                    } else {
                        tris.push([a, c, b]);
                        tris.push([a, d, c]);
                    }
                }
            }
        }
    }
    Mesh { positions, tris }
}

/// Cached ~1M-triangle async fixture grid288.stl (12*288^2 = 995,328 tris).
pub fn ensure_grid288() -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("fettle_verify_grid");
    let path = dir.join("grid288.stl");
    if path.is_file() {
        return Some(path);
    }
    let _ = std::fs::create_dir_all(&dir);
    let mesh = grid_cube_mesh(288, 288.0);
    let bytes = fettle_io::stl::write_binary(&mesh);
    std::fs::write(&path, bytes).ok()?;
    Some(path)
}
