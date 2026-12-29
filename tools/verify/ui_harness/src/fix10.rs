//! UI-1 R4 — independent checks for UI-T7 (viewport orientation kit, framing,
//! nav hint), UI-T8 (dialog shell, Preferences, About), and R3-1/R3-3 fixes.

use crate::adapter::*;
use crate::fix6::*;
use crate::fix8::*;
use crate::HarnessReport;
use egui::epaint::ClippedShape;
use egui::Stroke;
use egui_kittest::kittest::NodeT;
use fettle_app::{AppOptions, Dialog, FettleApp};
use serde_json::json;
use std::path::{Path, PathBuf};

pub(crate) fn f10_harness(paths: Vec<String>, open: Option<PathBuf>, settings: PathBuf, w: f32, h: f32) -> AppHarness {
    egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                open_path: open.clone(),
                settings_path: Some(settings.clone()),
                ..Default::default()
            })
        })
}

fn f10_dir(out_dir: &Path, name: &str) -> PathBuf {
    let d = out_dir.join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(crate) fn f10_click(h: &mut AppHarness, label: &str) -> bool {
    if let Some(nd) = enabled_node(h, label) {
        nd.click();
        h.run();
        true
    } else {
        click_enabled(h, label)
    }
}

pub(crate) fn f10_has(h: &AppHarness, texts: &[(String, egui::Rect)], s: &str) -> bool {
    has_label(h, s) || has_label_contains(h, s) || texts.iter().any(|(t, _)| t.contains(s))
}

pub(crate) fn f10_exact_text_rect(texts: &[(String, egui::Rect)], s: &str) -> Option<egui::Rect> {
    texts.iter().find(|(t, _)| t.trim() == s).map(|(_, r)| *r)
        .or_else(|| texts.iter().find(|(t, _)| t.contains(s)).map(|(_, r)| *r))
}

pub(crate) fn f10_frame(h: &AppHarness) -> Option<egui::Rect> {
    let (_, rects) = f8_texts_rects(h);
    let center = h.ctx.content_rect().center();
    rects.into_iter()
        // Height bound covers the modal's full viewport budget (V-24: up to 776 at
        // 1280x800, 876 at 1440x900) — phase3-fix11 D-F11-2; was 720 before the fix.
        .filter(|r| r.width() >= 300.0 && r.width() <= 700.0 && r.height() >= 60.0 && r.height() <= 900.0 && r.contains(center))
        .max_by(|a, b| (a.width() * a.height()).partial_cmp(&(b.width() * b.height())).unwrap_or(std::cmp::Ordering::Equal))
}

fn f10_collect_strokes(shapes: &[ClippedShape], out: &mut Vec<(egui::Rect, Stroke)>) {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<(egui::Rect, Stroke)>) {
        match s {
            egui::epaint::Shape::Rect(r) => out.push((r.rect, r.stroke)),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    for cs in shapes { walk(&cs.shape, out); }
}

pub(crate) fn f10_rect_strokes(h: &AppHarness) -> Vec<(egui::Rect, Stroke)> {
    let mut out = Vec::new();
    f10_collect_strokes(&h.output().shapes, &mut out);
    out
}

pub(crate) fn f10_is_error_stroke(s: &Stroke) -> bool {
    (s.width - 1.5).abs() <= 0.35
        && (s.color.r() as i32 - 255).abs() <= 8
        && (s.color.g() as i32 - 107).abs() <= 8
        && (s.color.b() as i32 - 90).abs() <= 8
}

pub(crate) fn f10_error_stroke_on(h: &AppHarness, field: egui::Rect) -> Option<[f32; 3]> {
    let target = field.expand(4.0);
    f10_rect_strokes(h).into_iter()
        .find(|(r, s)| f10_is_error_stroke(s) && r.intersects(target)
            && (r.center().x - field.center().x).abs() <= 24.0
            && (r.center().y - field.center().y).abs() <= 24.0)
        .map(|(r, s)| [r.min.x, r.min.y, s.width])
}

pub(crate) fn f10_open_help_dialog(h: &mut AppHarness, item: &str) -> bool {
    let _ = f10_click(h, "Help");
    f10_click(h, item)
}

pub(crate) fn f10_open_modify_dialog(h: &mut AppHarness, item: &str) -> bool {
    let _ = f10_click(h, "Modify");
    f10_click(h, item)
}

pub(crate) fn f10_open_preferences(h: &mut AppHarness) -> bool {
    let _ = f10_click(h, "Edit");
    f10_click(h, "Preferences…")
}

fn f10_open_export(h: &mut AppHarness) -> bool {
    let _ = f10_click(h, "File");
    f10_click(h, "Export…")
}

fn f10_tiny_stl(dir: &Path) -> Option<PathBuf> {
    let mesh = fettle_geom::Mesh {
        positions: vec![
            fettle_geom::Vec3::new(0.0, 0.0, 0.0),
            fettle_geom::Vec3::new(10.0, 0.0, 0.0),
            fettle_geom::Vec3::new(0.0, 10.0, 0.0),
        ],
        tris: vec![[0, 1, 2]],
    };
    let p = dir.join("tiny.stl");
    std::fs::write(&p, fettle_io::stl::write_binary(&mesh)).ok()?;
    Some(p)
}

// ---------------------------------------------------------------------------
// UI-T7 — compass, canonical views, legend/scale, nav hint, default pitch &
// 70% framing.
// ---------------------------------------------------------------------------
pub fn viewport_kit(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f10_dir(out_dir, "ui_fix_t7_viewport");
    let settings = dir.join("settings.json");
    let mut h = f10_harness(Vec::new(), None, settings.clone(), 1280.0, 800.0);
    h.run();
    let vp = f8_viewport(&h);
    // Default camera orientation (D-UI-2).
    let yaw0 = h.state().camera.yaw;
    let pitch0 = h.state().camera.pitch;
    chk(r, "f10_t7_default_camera_yaw_0_65_pitch_0_32",
        (yaw0 - 0.65).abs() <= 0.005 && (pitch0 - 0.32).abs() <= 0.005,
        Some(json!({"yaw": yaw0, "pitch": pitch0, "expected_yaw": 0.65, "expected_pitch": 0.32, "tolerance": 0.005})));

    // Compass frame = union of six 24x24 targets; expect 96x96 at 12 px inset.
    let targets: [(&str, f32, f32); 6] = [
        ("View from right (+X)", std::f32::consts::FRAC_PI_2, 0.0),
        ("View from left (−X)", -std::f32::consts::FRAC_PI_2, 0.0),
        ("View from front (+Y)", 0.0, fettle_app::viewport::PITCH_LIMIT * 0.999),
        ("View from back (−Y)", std::f32::consts::PI, fettle_app::viewport::PITCH_LIMIT * 0.999),
        ("View from top (+Z)", 0.0, 1.2),
        ("View from bottom (−Z)", 0.0, -1.2),
    ];
    let mut boxes: Vec<egui::Rect> = Vec::new();
    let mut missing_targets: Vec<&str> = Vec::new();
    for (label, _, _) in targets {
        if let Some(rc) = f8_node_rect(&h, label) { boxes.push(rc); } else { missing_targets.push(label); }
    }
    let compass_bbox = boxes.iter().fold(None::<egui::Rect>, |acc, r| Some(match acc {
        Some(a) => a.union(*r), None => *r,
    }));
    let expected_compass = egui::Rect::from_min_size(
        egui::pos2(vp.right() - 12.0 - 96.0, vp.top() + 12.0),
        egui::vec2(96.0, 96.0),
    );
    let compass_ok = compass_bbox.map(|b| (b.width() - 96.0).abs() <= 2.0
        && (b.height() - 96.0).abs() <= 2.0
        && (b.min.x - expected_compass.min.x).abs() <= 2.0
        && (b.min.y - expected_compass.min.y).abs() <= 2.0).unwrap_or(false);
    let old_pills = has_label(&h, "+X") || has_label(&h, "+Y") || has_label(&h, "+Z");
    chk(r, "f10_t7_compass_96x96_top_right_12px_six_targets",
        missing_targets.is_empty() && compass_ok && !old_pills,
        Some(json!({"viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                    "targets_missing": missing_targets,
                    "compass_bbox": compass_bbox.map(|b| [b.min.x, b.min.y, b.max.x, b.max.y]),
                    "expected_bbox": [expected_compass.min.x, expected_compass.min.y, expected_compass.max.x, expected_compass.max.y],
                    "width": compass_bbox.map(|b| b.width()), "height": compass_bbox.map(|b| b.height()),
                    "old_plus_pills_present": old_pills})));

    // Hover background tooltip copy.
    let mut tip_seen = false;
    if let Some(b) = compass_bbox {
        h.input_mut().events.push(egui::Event::PointerMoved(b.center()));
        h.step(); h.run();
        for _ in 0..3 { h.step(); }
        let (t, _) = f8_texts_rects(&h);
        tip_seen = has_label_contains(&h, "View orientation — click a face to snap the camera")
            || t.iter().any(|(x, _)| x.contains("View orientation — click a face to snap the camera"));
    }
    chk(r, "f10_t7_compass_background_tooltip_copy", tip_seen,
        Some(json!({"expected": "View orientation — click a face to snap the camera", "seen": tip_seen})));

    // Click each canonical view target and verify yaw/pitch.
    let mut view_rows = Vec::new();
    let mut views_ok = true;
    for (label, want_yaw, want_pitch) in targets {
        let clicked = f10_click(&mut h, label);
        let (yaw, pitch) = (h.state().camera.yaw, h.state().camera.pitch);
        let ok = clicked && (yaw - want_yaw).abs() <= 0.02 && (pitch - want_pitch).abs() <= 0.02;
        views_ok &= ok;
        view_rows.push(json!({"label": label, "clicked": clicked, "yaw": yaw, "pitch": pitch,
                              "want_yaw": want_yaw, "want_pitch": want_pitch, "ok": ok}));
    }
    chk(r, "f10_t7_compass_click_six_canonical_views", views_ok, Some(json!(view_rows)));

    // Legend + scale bar + nav hint.
    let (t, rects) = f8_texts_rects(&h);
    let legend_text = "Bed 200 × 200 mm · Grid 10 mm";
    let legend_rect = f8_node_rect(&h, legend_text).or_else(|| f10_exact_text_rect(&t, legend_text));
    let scale_rect = f8_node_rect(&h, "50 mm").or_else(|| f10_exact_text_rect(&t, "50 mm"));
    let legend_ok = f10_has(&h, &t, legend_text);
    let scale_ok = f10_has(&h, &t, "50 mm") && scale_rect.is_some();
    let lower_left = |rc: Option<egui::Rect>| rc.map(|r| {
        r.min.x >= vp.min.x && r.min.x <= vp.min.x + 80.0
            && r.max.y <= vp.max.y && r.min.y >= vp.center().y
    }).unwrap_or(false);
    let bar_rect = rects.iter().copied().find(|r| {
        r.width() >= 31.0 && r.width() <= 161.0 && (r.height() - 4.0).abs() <= 1.5
            && r.min.x >= vp.min.x + 8.0 && r.min.x <= vp.min.x + 40.0 && r.min.y >= vp.center().y
    });
    chk(r, "f10_t7_legend_and_50mm_scale_bar_bottom_left",
        legend_ok && scale_ok && lower_left(legend_rect) && lower_left(scale_rect) && bar_rect.is_some(),
        Some(json!({"legend_text": legend_ok, "legend_rect": legend_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "scale_label_present": f10_has(&h, &t, "50 mm"),
                    "scale_label_rect": scale_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "bar_rect": bar_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "bar_len_px": bar_rect.map(|r| r.width()), "bar_len_range": [32.0, 160.0],
                    "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y],
                    "lower_left_checks": [lower_left(legend_rect), lower_left(scale_rect)]})));

    let hint_text = "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.";
    let hint_present = f10_has(&h, &t, hint_text);
    let hint_rect = f10_exact_text_rect(&t, hint_text);
    let dismiss_btn = f8_button_rect(&h, "Dismiss navigation hint");
    let hint_in_viewport_bottom = hint_rect.map(|r| {
        vp.contains(r.center()) && r.max.y <= vp.max.y - 8.0 && r.min.y >= vp.bottom() - 110.0
    }).unwrap_or(false);
    chk(r, "f10_t7_nav_hint_text_and_dismiss_present_bottom",
        hint_present && dismiss_btn.is_some() && hint_in_viewport_bottom,
        Some(json!({"text_present": hint_present, "text_rect": hint_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "dismiss_button": dismiss_btn.as_ref().map(|(r, d, role)| json!({"rect": [r.min.x, r.min.y, r.max.x, r.max.y], "disabled": *d, "role": role})),
                    "in_viewport_bottom_band": hint_in_viewport_bottom,
                    "note": "T7-D1 moved the hint out of viewport centre at 1280; exact separation checked by ui_fix_t7_hint_layout",
                    "viewport_rect": [vp.min.x, vp.min.y, vp.max.x, vp.max.y]})));

    // Modal hides the nav hint.
    let prefs_open = f10_open_preferences(&mut h);
    let (td, _) = f8_texts_rects(&h);
    let hidden_modal = matches!(h.state().dialog, Some(Dialog::Preferences))
        && !has_label(&h, "Dismiss navigation hint") && !td.iter().any(|(x, _)| x.contains(hint_text));
    h.key_press(egui::Key::Escape); h.run();
    let visible_after_modal = has_label(&h, "Dismiss navigation hint");
    chk(r, "f10_t7_nav_hint_hidden_while_modal_open",
        prefs_open && hidden_modal && visible_after_modal,
        Some(json!({"preferences_opened": prefs_open, "hidden_with_modal": hidden_modal,
                    "visible_after_escape": visible_after_modal})));

    // Hover dismiss button tooltip.
    let mut hide_tip = false;
    if let Some((r, _, _)) = dismiss_btn {
        h.input_mut().events.push(egui::Event::PointerMoved(r.center()));
        h.step(); h.run();
        for _ in 0..3 { h.step(); }
        let (tt, _) = f8_texts_rects(&h);
        hide_tip = has_label_contains(&h, "Hide navigation hint")
            || tt.iter().any(|(x, _)| x.contains("Hide navigation hint"));
    }
    chk(r, "f10_t7_dismiss_button_tooltip_hide_navigation_hint", hide_tip,
        Some(json!({"expected": "Hide navigation hint", "seen": hide_tip})));

    // Dismiss: hidden for session, not persisted, fresh launch shows it again.
    let dismissed_click = f10_click(&mut h, "Dismiss navigation hint");
    let (ta, _) = f8_texts_rects(&h);
    let hidden_after_click = !has_label(&h, "Dismiss navigation hint") && !ta.iter().any(|(x, _)| x.contains(hint_text));
    let settings_txt = std::fs::read_to_string(&settings).unwrap_or_default();
    let persisted = settings_txt.to_lowercase().contains("nav_hint") || settings_txt.to_lowercase().contains("hint_dismiss");
    let mut h2 = f10_harness(Vec::new(), None, settings.clone(), 1280.0, 800.0);
    h2.run();
    let returns_next_launch = has_label(&h2, "Dismiss navigation hint");
    chk(r, "f10_t7_nav_hint_dismiss_session_only_not_persisted",
        dismissed_click && hidden_after_click && !persisted && returns_next_launch,
        Some(json!({"clicked": dismissed_click, "hidden_after_click": hidden_after_click,
                    "settings_mentions_hint": persisted, "settings_tail": settings_txt.chars().rev().take(160).collect::<String>().chars().rev().collect::<String>(),
                    "visible_fresh_launch": returns_next_launch})));

    // 70% framing on the boxcyl fixture: target = bbox centre; largest bbox
    // projected extent = 70% of min(viewport.w, viewport.h) (±5%); Fit preserves yaw/pitch.
    let fixture = repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle");
    if fixture.is_file() {
        let mut hf = f10_harness(Vec::new(), Some(fixture), dir.join("settings_fit.json"), 1280.0, 800.0);
        hf.run();
        let vpf = f8_viewport(&hf);
        let (bbox_min, bbox_max, centre) = {
            let mut mn = [f32::MAX; 3];
            let mut mx = [f32::MIN; 3];
            for o in &hf.state().scene().objects {
                let bb = o.world_bbox();
                let lo = [bb.min.x, bb.min.y, bb.min.z];
                let hi = [bb.max.x, bb.max.y, bb.max.z];
                for i in 0..3 {
                    mn[i] = mn[i].min(lo[i] as f32);
                    mx[i] = mx[i].max(hi[i] as f32);
                }
            }
            let c = [(mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, (mn[2] + mx[2]) * 0.5];
            (mn, mx, c)
        };
        let measure_fit = |h: &AppHarness| -> (f64, f64) {
            let vp = f8_viewport(h);
            let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for &x in &[bbox_min[0], bbox_max[0]] {
                for &y in &[bbox_min[1], bbox_max[1]] {
                    for &z in &[bbox_min[2], bbox_max[2]] {
                        if let Some(p) = h.state().camera.project(vp, [x, y, z]) {
                            x0 = x0.min(p.x); x1 = x1.max(p.x); y0 = y0.min(p.y); y1 = y1.max(p.y);
                        }
                    }
                }
            }
            let extent = (x1 - x0).max(y1 - y0) as f64;
            let ratio = extent / vp.width().min(vp.height()) as f64;
            (ratio, extent)
        };
        let (ratio0, extent0) = measure_fit(&hf);
        let t0 = hf.state().camera.target;
        let target_err0 = ((t0[0]-centre[0]).powi(2) + (t0[1]-centre[1]).powi(2) + (t0[2]-centre[2]).powi(2)).sqrt();
        chk(r, "f10_t7_default_fit_70pct_at_bbox_centre",
            (ratio0 - 0.70).abs() <= 0.05 && target_err0 <= 0.05,
            Some(json!({"ratio": ratio0, "extent_px": extent0, "expected_ratio": 0.70,
                        "tolerance": 0.05, "camera_target": t0, "bbox_centre": centre,
                        "target_err": target_err0,
                        "viewport_rect": [vpf.min.x, vpf.min.y, vpf.max.x, vpf.max.y]})));
        // Orbit away, then F6: yaw/pitch preserved, target re-centred, 70% again.
        let c = vpf.center();
        for e in [
            egui::Event::PointerMoved(c),
            egui::Event::PointerButton { pos: c, button: egui::PointerButton::Secondary, pressed: true, modifiers: egui::Modifiers::NONE },
            egui::Event::PointerMoved(c + egui::vec2(30.0, 20.0)),
            egui::Event::PointerButton { pos: c + egui::vec2(30.0, 20.0), button: egui::PointerButton::Secondary, pressed: false, modifiers: egui::Modifiers::NONE },
        ] { hf.input_mut().events.push(e); }
        hf.run();
        let yaw_before = hf.state().camera.yaw;
        let pitch_before = hf.state().camera.pitch;
        hf.key_press(egui::Key::F6); hf.run();
        let (ratio1, extent1) = measure_fit(&hf);
        let yaw_after = hf.state().camera.yaw;
        let pitch_after = hf.state().camera.pitch;
        let t1 = hf.state().camera.target;
        let target_err1 = ((t1[0]-centre[0]).powi(2) + (t1[1]-centre[1]).powi(2) + (t1[2]-centre[2]).powi(2)).sqrt();
        chk(r, "f10_t7_fit_view_f6_70pct_preserves_yaw_pitch",
            (yaw_after - yaw_before).abs() <= 1e-4 && (pitch_after - pitch_before).abs() <= 1e-4
                && (ratio1 - 0.70).abs() <= 0.05 && target_err1 <= 0.05,
            Some(json!({"ratio": ratio1, "extent_px": extent1,
                        "yaw_before": yaw_before, "yaw_after": yaw_after,
                        "pitch_before": pitch_before, "pitch_after": pitch_after,
                        "target_err": target_err1, "viewport_rect": [vpf.min.x, vpf.min.y, vpf.max.x, vpf.max.y]})));
    } else {
        chk(r, "f10_t7_default_fit_70pct_at_bbox_centre", false, Some(json!({"missing_fixture": fixture})));
        chk(r, "f10_t7_fit_view_f6_70pct_preserves_yaw_pitch", false, None);
    }
}

// ---------------------------------------------------------------------------
// UI-T8 — dialog shell widths/footers for all 12 states, Preferences reset,
// About labels, Enter/Esc.
// ---------------------------------------------------------------------------
pub fn dialogs(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f10_dir(out_dir, "ui_fix_t8_dialogs");
    let tiny = f10_tiny_stl(&dir).unwrap_or_else(|| repo_root().join("corpus/real/39160.stl"));
    let fixture = repo_root().join("tools/verify/phase3-fix1/boxcyl.fettle");
    let mut rows = Vec::new();
    let mut widths_ok = true;
    let mut orders_ok = true;

    // (name, nominal width, expected footer buttons left->right)
    let cases: Vec<(&str, f32, Vec<&str>)> = vec![
        ("ImportStl", 480.0, vec!["Cancel", "Import"]),
        ("Export", 520.0, vec!["Cancel", "Export"]),
        ("Cut", 520.0, vec!["Cancel", "Cut"]),
        ("Hollow", 480.0, vec!["Cancel", "Hollow"]),
        ("Simplify", 520.0, vec!["Cancel", "Simplify"]),
        ("Emboss", 560.0, vec!["Cancel", "Apply"]),
        ("Lithophane", 560.0, vec!["Cancel", "Create"]),
        ("RepairReport", 560.0, vec!["Try deep repair (slower)", "Close"]),
        ("Preferences", 520.0, vec!["Reset to defaults", "Close"]),
        ("About", 480.0, vec!["Close"]),
        ("SaveChanges", 480.0, vec!["Cancel", "Discard", "Save"]),
        ("KeyboardShortcuts", 520.0, vec!["Close"]),
    ];
    for (name, nominal, buttons) in cases {
        let settings = dir.join(format!("settings_{name}.json"));
        let mut h = match name {
            "ImportStl" => {
                let mut h = f10_harness(vec![tiny.to_string_lossy().into_owned()], None, settings, 1280.0, 800.0);
                h.run();
                // Toolbar Import opens the queued Import STL — units dialog.
                if let Some(nd) = enabled_node(&h, "Import") { nd.click(); h.run(); }
                h
            }
            "RepairReport" => {
                let broken = repo_root().join("corpus/real/39160.stl");
                let src = if broken.is_file() { broken } else { tiny.clone() };
                let mut h = f10_harness(vec![src.to_string_lossy().into_owned()], None, settings, 1280.0, 800.0);
                h.run();
                if let Some(nd) = enabled_node(&h, "Import") { nd.click(); h.run(); }
                let _ = f10_click(&mut h, "Import");
                h.run();
                let _ = f10_open_modify_dialog(&mut h, "Repair");
                for _ in 0..50 { if matches!(h.state().dialog, Some(Dialog::RepairReport(_))) { break; } h.step(); }
                h
            }
            _ => {
                let open_fixture = if name == "Export" && fixture.is_file() { Some(fixture.clone()) } else { None };
                let mut h = f10_harness(Vec::new(), open_fixture, settings, 1280.0, 800.0);
                h.run();
                match name {
                    "Export" => { let _ = f10_open_export(&mut h); }
                    "Cut" => { add_primitive(&mut h, "Add Box"); h.run(); let _ = f10_open_modify_dialog(&mut h, "Cut…"); }
                    "Hollow" => { add_primitive(&mut h, "Add Box"); h.run(); let _ = f10_open_modify_dialog(&mut h, "Hollow…"); }
                    "Simplify" => { add_primitive(&mut h, "Add Box"); h.run(); let _ = f10_open_modify_dialog(&mut h, "Simplify…"); }
                    "Emboss" => { add_primitive(&mut h, "Add Box"); h.run(); let _ = f10_open_modify_dialog(&mut h, "Emboss…"); }
                    "Lithophane" => { add_primitive(&mut h, "Add Box"); h.run(); let _ = f10_open_modify_dialog(&mut h, "Image to Lithophane…"); }
                    "Preferences" => { let _ = f10_open_preferences(&mut h); }
                    "About" => { let _ = f10_open_help_dialog(&mut h, "About Fettle"); }
                    "SaveChanges" => {
                        add_primitive(&mut h, "Add Box"); h.run();
                        let _ = f10_click(&mut h, "File");
                        let _ = f10_click(&mut h, "New");
                        h.run();
                    }
                    "KeyboardShortcuts" => { let _ = f10_open_help_dialog(&mut h, "Keyboard shortcuts"); }
                    _ => {}
                }
                h
            }
        };
        let dlg = format!("{:?}", h.state().dialog);
        let frame = f10_frame(&h);
        let width = frame.map(|r| r.width());
        let expected_w = nominal + 2.0;
        let width_ok = width.map(|w| (w - expected_w).abs() <= 2.0).unwrap_or(false);
        widths_ok &= width_ok;
        let mut btn_rows = Vec::new();
        let mut rects: Vec<(String, egui::Rect, bool)> = Vec::new();
        let mut missing = Vec::new();
        for b in &buttons {
            let br = frame.and_then(|fr| f8_button_rect_in(&h, b, fr));
            match br {
                Some((rc, disabled, role)) => {
                    btn_rows.push(json!({"label": b, "rect": [rc.min.x, rc.min.y, rc.max.x, rc.max.y],
                                        "disabled": disabled, "role": role}));
                    rects.push((b.to_string(), rc, disabled));
                }
                None => { missing.push(b.to_string()); }
            }
        }
        let mut order_ok = missing.is_empty();
        for w in rects.windows(2) {
            if w[0].1.right() > w[1].1.left() + 0.5 || (w[0].1.center().y - w[1].1.center().y).abs() > 10.0 {
                order_ok = false;
            }
        }
        orders_ok &= order_ok;
        rows.push(json!({
            "dialog": name, "state": dlg, "nominal_width": nominal, "expected_painted_width": expected_w,
            "frame_rect": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
            "frame_width_px": width, "width_ok": width_ok,
            "buttons_expected_left_to_right": buttons, "buttons": btn_rows,
            "missing_buttons": missing, "order_ok": order_ok
        }));
        if name == "KeyboardShortcuts" {
            let (tt, _) = f8_texts_rects(&h);
            let sb = f10_exact_text_rect(&tt, "Delete / Backspace");
            let ab = f10_exact_text_rect(&tt, "Delete selection");
            let close_clicked = f10_click(&mut h, "Close");
            let closed = matches!(h.state().dialog, None);
            rows.last_mut().unwrap()["delete_row_shortcut_rect"] = json!(sb.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]));
            rows.last_mut().unwrap()["delete_row_action_rect"] = json!(ab.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]));
            rows.last_mut().unwrap()["delete_row_gap_px"] = json!(sb.zip(ab).map(|(s, a)| a.min.x - s.max.x));
            rows.last_mut().unwrap()["close_click_closed"] = json!(closed);
            chk(r, "f10_t8_keyboard_shortcuts_close_button_works", close_clicked && closed,
                Some(json!({"clicked": close_clicked, "dialog_after": format!("{:?}", h.state().dialog)})));
        }
    }
    chk(r, "f10_t8_all_12_dialog_widths",
        widths_ok,
        Some(json!({"method": "largest painted modal RectShape containing window centre; expected = nominal + 2 px (outer border), tolerance ±2",
                    "widths_ok": widths_ok, "dialogs": rows})));
    chk(r, "f10_t8_all_12_dialog_footer_orders_primary_right",
        orders_ok,
        Some(json!({"orders_ok": orders_ok,
                    "dialogs": rows.iter().map(|x| json!({"dialog": x["dialog"], "expected": x["buttons_expected_left_to_right"],
                                                          "buttons": x["buttons"], "missing": x["missing_buttons"], "order_ok": x["order_ok"]})).collect::<Vec<_>>()})));

    // Preferences behaviour: labels, preset/invert, reset, stays open, Close closes.
    let mut hp = f10_harness(Vec::new(), None, dir.join("settings_prefs_behavior.json"), 1280.0, 800.0);
    hp.run();
    let opened = f10_open_preferences(&mut hp);
    let (tp, _) = f8_texts_rects(&hp);
    let prefs_labels = ["Navigation", "Camera", "Navigation preset", "Fusion 360",
                        "Invert vertical camera motion (pan & orbit)", "Applies immediately.",
                        "Reset to defaults", "Close"];
    let mut missing_prefs: Vec<&str> = Vec::new();
    for s in prefs_labels { if !f10_has(&hp, &tp, s) { missing_prefs.push(s); } }
    let default_fusion = hp.state().navigation_preset().label() == "Fusion 360";
    let default_inv = hp.state().invert_pan();
    // Change preset to Blender and toggle invert off, then reset.
    let combo_clicked = f10_click(&mut hp, "Navigation preset");
    if !has_label(&hp, "Blender") {
        let _ = f10_click(&mut hp, "Fusion 360");
    }
    let blender_clicked = if has_label(&hp, "Blender") { f10_click(&mut hp, "Blender") } else { false };
    let toggle_clicked = f10_click(&mut hp, "Invert vertical camera motion (pan & orbit)");
    let changed_preset = hp.state().navigation_preset().label().to_string();
    let changed_inv = hp.state().invert_pan();
    let reset_clicked = f10_click(&mut hp, "Reset to defaults");
    let after_reset_preset = hp.state().navigation_preset().label().to_string();
    let after_reset_inv = hp.state().invert_pan();
    let after_reset_status = hp.state().status_message().to_string();
    let still_open = matches!(hp.state().dialog, Some(Dialog::Preferences));
    let close_clicked = f10_click(&mut hp, "Close");
    let closed = matches!(hp.state().dialog, None);
    chk(r, "f10_t8_preferences_labels_and_reset_to_defaults",
        opened && missing_prefs.is_empty() && default_fusion && default_inv
            && blender_clicked && toggle_clicked && changed_preset == "Blender" && !changed_inv
            && reset_clicked && after_reset_preset == "Fusion 360" && after_reset_inv
            && after_reset_status == "Preferences reset to defaults." && still_open && close_clicked && closed,
        Some(json!({"opened": opened, "missing_labels": missing_prefs,
                    "default_preset": "Fusion 360", "default_invert": default_inv,
                    "combo_clicked": combo_clicked, "blender_clicked": blender_clicked,
                    "toggle_clicked": toggle_clicked, "changed_preset": changed_preset,
                    "changed_invert": changed_inv, "reset_clicked": reset_clicked,
                    "after_reset_preset": after_reset_preset, "after_reset_invert": after_reset_inv,
                    "after_reset_status": after_reset_status, "dialog_still_open": still_open,
                    "close_clicked": close_clicked, "dialog_after_close": format!("{:?}", hp.state().dialog)})));

    // About Fettle labels + version format + Esc closes.
    let mut ha = f10_harness(Vec::new(), None, dir.join("settings_about.json"), 1280.0, 800.0);
    ha.run();
    let about_open = f10_open_help_dialog(&mut ha, "About Fettle");
    let (ta, _) = f8_texts_rects(&ha);
    let version_text = ta.iter().map(|(t, _)| t.clone()).find(|t| t.starts_with("Version 0.2.0 (commit "));
    let version_label_ok = has_label_contains(&ha, "Version 0.2.0 (commit ");
    let version_fmt_ok = version_text.as_deref().map(|v| {
        let inner = v.trim_start_matches("Version 0.2.0 (commit ").trim_end_matches(')');
        inner == "unknown" || (inner.len() == 7 && inner.chars().all(|c| c.is_ascii_hexdigit()))
    }).unwrap_or(false);
    let about_labels = ["Fettle", "Repair. Reshape. Print.",
                        "Open-source software for fixing, combining, and editing 3D-printable models.",
                        "MIT License", "Copyright © 2026 Fettle contributors", "Close"];
    let mut missing_about: Vec<&str> = Vec::new();
    for s in about_labels { if !f10_has(&ha, &ta, s) { missing_about.push(s); } }
    let old_version_exact = ta.iter().any(|(t, _)| t.trim() == "Version 0.2.0");
    ha.key_press(egui::Key::Escape); ha.run();
    chk(r, "f10_t8_about_labels_version_and_escape",
        about_open && matches!(ha.state().dialog, None) && missing_about.is_empty() && version_label_ok
            && version_text.is_some() && version_fmt_ok && !old_version_exact,
        Some(json!({"opened": about_open, "missing_labels": missing_about,
                    "version_text": version_text, "version_accesskit_label": version_label_ok,
                    "version_format_ok": version_fmt_ok, "old_exact_Version_0_2_0_present": old_version_exact,
                    "dialog_after_escape": format!("{:?}", ha.state().dialog)})));

    // Enter submits primary (Hollow on a clean box) and Esc cancels (Preferences).
    let mut he = f10_harness(Vec::new(), None, dir.join("settings_enter_esc.json"), 1280.0, 800.0);
    he.run();
    add_primitive(&mut he, "Add Box"); he.run();
    let hollow_open = f10_open_modify_dialog(&mut he, "Hollow…");
    he.key_press(egui::Key::Enter); he.run();
    for _ in 0..60 { if !he.state().is_busy() && he.state().dialog.is_none() { break; } he.step(); }
    let enter_closed = matches!(he.state().dialog, None);
    let enter_status = he.state().status_message().to_string();
    let cancel_open = f10_open_preferences(&mut he);
    he.key_press(egui::Key::Escape); he.run();
    let esc_closed = matches!(he.state().dialog, None);
    chk(r, "f10_t8_enter_submits_primary_escape_cancels",
        hollow_open && enter_closed && (enter_status.starts_with("Hollowed") || enter_status.contains("Hollow"))
            && cancel_open && esc_closed,
        Some(json!({"hollow_dialog_open": hollow_open, "enter_closed_dialog": enter_closed,
                    "status_after_enter": enter_status, "preferences_opened": cancel_open,
                    "dialog_after_escape": format!("{:?}", he.state().dialog), "esc_closed": esc_closed})));
}

// ---------------------------------------------------------------------------
// R3-1 inline validation (Properties + dialog) and R3-3 shortcut column gap.
// ---------------------------------------------------------------------------
pub fn r3_fixes(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f10_dir(out_dir, "ui_fix_r3_fixes");
    // --- R3-1 Properties: invalid Position X -> inline error near field + red
    // 1.5 px border; valid value clears both.
    let mut h = f10_harness(Vec::new(), None, dir.join("settings_props.json"), 1280.0, 800.0);
    h.run();
    add_primitive(&mut h, "Add Box"); h.run();
    let field_before = f8_node_rect(&h, "Position X (mm)");
    let invalid = fill_enter(&mut h, "Position X (mm)", "s");
    h.run();
    let msg = "Position X (mm) must be a number.";
    let (ti, _) = f8_texts_rects(&h);
    let msg_rects: Vec<egui::Rect> = ti.iter().filter(|(t, _)| t.contains(msg)).map(|(_, r)| *r).collect();
    let field_after = f8_node_rect(&h, "Position X (mm)");
    let inline_rect = msg_rects.iter().copied().find(|r| r.min.x >= 1000.0 && r.max.x <= 1280.0
        && field_after.map(|f| r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 48.0).unwrap_or(false));
    let red_border = field_after.and_then(|f| f10_error_stroke_on(&h, f));
    let status_or_banner = has_label_contains(&h, msg);
    let prop_texts: Vec<String> = ti.iter().filter(|(t, r)| r.min.x >= 1000.0 && t.contains("must") || (r.min.x >= 1000.0 && t.contains("Position")))
        .map(|(t, r)| format!("{t} @ {:?}", [r.min.x, r.min.y, r.max.x, r.max.y])).collect();
    let all_strokes_err: Vec<[f32; 5]> = f10_rect_strokes(&h).into_iter()
        .filter(|(_, s)| f10_is_error_stroke(s))
        .map(|(r, s)| [r.min.x, r.min.y, r.max.x, r.max.y, s.width]).collect();
    let inline_ok = invalid && inline_rect.is_some() && red_border.is_some() && msg_rects.len() >= 1;
    // Diagnostic trace: dispatch Enter without h.run() and watch the next
    // frames for the inline label/red border (to distinguish transient flash
    // from stable inline error).
    let mut trace = Vec::new();
    {
        let mut ht = f10_harness(Vec::new(), None, dir.join("settings_props_trace.json"), 1280.0, 800.0);
        ht.run();
        add_primitive(&mut ht, "Add Box"); ht.run();
        let typed = fill_field(&mut ht, "Position X (mm)", "s");
        ht.key_press(egui::Key::Enter);
        for i in 0..4 {
            ht.step();
            let (tt, _) = f8_texts_rects(&ht);
            let ms: Vec<[f32; 4]> = tt.iter().filter(|(t, _)| t.contains(msg))
                .map(|(_, r)| [r.min.x, r.min.y, r.max.x, r.max.y]).collect();
            let errs: Vec<[f32; 4]> = f10_rect_strokes(&ht).into_iter().filter(|(_, s)| f10_is_error_stroke(s))
                .map(|(r, _)| [r.min.x, r.min.y, r.max.x, r.max.y]).collect();
            trace.push(json!({"frame": i, "typed": typed, "msg_rects": ms, "error_strokes": errs}));
        }
    }
    // Valid correction clears the error and red border.
    let valid = fill_enter(&mut h, "Position X (mm)", "12");
    h.run();
    let (tv, _) = f8_texts_rects(&h);
    let msg_after = tv.iter().any(|(t, _)| t.contains(msg)) || has_label_contains(&h, msg);
    let field_valid = f8_node_rect(&h, "Position X (mm)");
    let red_after = field_valid.and_then(|f| f10_error_stroke_on(&h, f));
    let centre_x = h.state().scene().objects[0].world_bbox().center().x;
    chk(r, "f10_r3_1_properties_inline_error_and_red_border_clears_on_valid",
        inline_ok && !msg_after && red_after.is_none() && valid && (centre_x - 12.0).abs() <= 1e-4,
        Some(json!({"invalid_enter": invalid, "field_rect_before": field_before.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "field_rect_after": field_after.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "message": msg, "painted_message_rects": msg_rects.iter().map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]).collect::<Vec<_>>(),
                    "inline_message_rect_in_properties": inline_rect.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "red_1_5px_border_on_field": red_border,
                    "prop_texts_sample": prop_texts, "all_error_strokes": all_strokes_err, "frame_trace": trace,
                    "message_also_in_status_or_banner": status_or_banner,
                    "valid_enter": valid, "message_after_valid": msg_after,
                    "red_border_after_valid": red_after,
                    "centre_x_after_valid": centre_x, "expected_centre_x": 12.0})));

    // --- R3-1 dialog: Hollow invalid thickness -> inline error near field +
    // red border, dialog stays open; valid submit closes and clears.
    let mut hd = f10_harness(Vec::new(), None, dir.join("settings_dialog.json"), 1280.0, 800.0);
    hd.run();
    add_primitive(&mut hd, "Add Box"); hd.run();
    let opened = f10_open_modify_dialog(&mut hd, "Hollow…");
    let hollow_field = f8_node_rect(&hd, "Wall thickness (mm)");
    let inv = fill_enter(&mut hd, "Wall thickness (mm)", "abc");
    hd.run();
    let dmsg = "Wall thickness must be a positive number.";
    let (td, _) = f8_texts_rects(&hd);
    let dmsg_rects: Vec<egui::Rect> = td.iter().filter(|(t, _)| t.contains(dmsg)).map(|(_, r)| *r).collect();
    let frame = f10_frame(&hd);
    let field_inv = f8_node_rect(&hd, "Wall thickness (mm)");
    let inline_dialog = msg_rects_in(dmsg_rects.clone(), field_inv);
    let red_dialog = field_inv.and_then(|f| f10_error_stroke_on(&hd, f));
    let dialog_open_after_invalid = matches!(hd.state().dialog, Some(Dialog::Hollow(_)));
    let val = fill_enter(&mut hd, "Wall thickness (mm)", "2");
    hd.run();
    for _ in 0..80 { if !hd.state().is_busy() && hd.state().dialog.is_none() { break; } hd.step(); }
    let (td2, _) = f8_texts_rects(&hd);
    let dmsg_after = td2.iter().any(|(t, _)| t.contains(dmsg)) || has_label_contains(&hd, dmsg);
    let dialog_closed_valid = matches!(hd.state().dialog, None);
    chk(r, "f10_r3_1_dialog_inline_error_and_red_border_clears_on_valid",
        opened && inv && dialog_open_after_invalid && inline_dialog.is_some() && red_dialog.is_some()
            && val && dialog_closed_valid && !dmsg_after,
        Some(json!({"opened": opened, "invalid_enter": inv, "dialog_stays_open_invalid": dialog_open_after_invalid,
                    "dialog_frame": frame.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "field_rect": field_inv.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "message": dmsg, "message_rects": dmsg_rects.iter().map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]).collect::<Vec<_>>(),
                    "inline_message_under_field": inline_dialog.map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
                    "red_1_5px_border_on_field": red_dialog,
                    "valid_enter": val, "dialog_closed_after_valid": dialog_closed_valid,
                    "message_after_valid": dmsg_after})));

    // --- R3-3 Keyboard shortcuts: shortcut column no longer abuts Action.
    let mut hk = f10_harness(Vec::new(), None, dir.join("settings_shortcuts.json"), 1280.0, 800.0);
    hk.run();
    let ks_open = f10_open_help_dialog(&mut hk, "Keyboard shortcuts");
    let (tk, _) = f8_texts_rects(&hk);
    let pairs = [
        ("Delete / Backspace", "Delete selection"),
        ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
        ("F / F6 / double-click MMB", "Fit all visible objects"),
        ("Ctrl+Shift+S", "Save As…"),
    ];
    let mut gaps = Vec::new();
    let mut min_gap: Option<f32> = None;
    for (sc, act) in pairs {
        let sr = f10_exact_text_rect(&tk, sc);
        let ar = f10_exact_text_rect(&tk, act);
        if let (Some(s), Some(a)) = (sr, ar) {
            let gap = a.min.x - s.max.x;
            min_gap = Some(min_gap.map(|m| m.min(gap)).unwrap_or(gap));
            gaps.push(json!({"shortcut": sc, "action": act, "shortcut_rect": [s.min.x, s.min.y, s.max.x, s.max.y],
                             "action_rect": [a.min.x, a.min.y, a.max.x, a.max.y], "gap_px": gap}));
        }
    }
    chk(r, "f10_r3_3_shortcut_column_gap_not_abutting_action",
        ks_open && gaps.len() == pairs.len() && min_gap.map(|g| g >= 12.0).unwrap_or(false),
        Some(json!({"dialog_opened": ks_open, "pairs_measured": gaps.len(), "min_gap_px": min_gap,
                    "threshold_px": 12.0, "rows": gaps})));
}

fn msg_rects_in(msg_rects: Vec<egui::Rect>, field: Option<egui::Rect>) -> Option<egui::Rect> {
    let f = field?;
    msg_rects.into_iter().find(|r| r.min.y >= f.max.y - 6.0 && r.min.y <= f.max.y + 56.0
        && (r.center().x - f.center().x).abs() <= 220.0)
}
