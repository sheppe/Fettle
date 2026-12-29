//! Phase 3.8-fix 4 (phase3-fix11) — dialog action buttons are never clipped.
//! Independent harness cases owned by @application-tester (DR11-T3).
//!
//! Contract (docs/phase3-fix11/PLAN.md D-F11-1..3 + UX_DELTA checks 87–90):
//!   - every dialog action row is a fixed footer, fully inside the modal and
//!     the window on every frame and at every supported size (960×600 min,
//!     1280×800 default) — regardless of body content (long inline error lines,
//!     warning banners, long lists);
//!   - only the body scrolls (wheel) while the footer stays put and its
//!     buttons stay clickable;
//!   - the modal never extends past the viewport; heights re-measure on
//!     resize / content change; the first painted frame is already correct.
//!
//! Measurement is on the REAL widgets: painted `RectShape`s give the visible
//! modal frame (PANEL_BG fill + BORDER 1 px stroke), AccessKit `Button` nodes
//! give the action-button rects, and painted label text inside a button rect
//! proves the button is actually visible (a button scrolled out of the body
//! viewport keeps its AccessKit node but its label is not painted).
//!
//! Cases:
//!   ui_fix17_dialog_footer_inside_modal  18 dialog states × 1280×800 / 960×600
//!   ui_fix17_dialog_tall_body_scrolls    wheel over tall body: body moves,
//!                                        footer fixed, Cancel/Close clickable
//!   ui_fix17_dialog_error_line_keeps_footer  inline errors (short + long path)
//!   ui_fix17_dialog_resize_relayout      1280→960→1280 and back, footer inside
//!   ui_fix17_dialog_first_frame_geometry first painted frame already complete

use crate::adapter::*;
use crate::fix6::f6_abs;
use crate::HarnessReport;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, EmbossDlg, FettleApp, RepairReportDlg};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type KHarness = egui_kittest::Harness<'static, FettleApp>;

fn f17_chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f17_harness(paths: Vec<String>, settings: PathBuf, w: f32, h: f32) -> KHarness {
    egui_kittest::Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: paths.clone(),
                settings_path: Some(settings.clone()),
                ..Default::default()
            })
        })
}

// ---------------------------------------------------------------------------
// Shape / geometry helpers
// ---------------------------------------------------------------------------

/// Painted rect shape with its clip rect: a button inside a ScrollArea is
/// painted at its full rect but clipped by the scroll viewport, so the
/// visible extent is `rect.intersect(clip)` (painted-fill height).
#[derive(Clone, Copy)]
struct F17Shape {
    rect: egui::Rect,
    fill: egui::Color32,
    stroke: egui::Stroke,
    clip: egui::Rect,
}

fn f17_collect(
    shapes: &[egui::epaint::ClippedShape],
    texts: &mut Vec<(String, egui::Rect)>,
    rects: &mut Vec<F17Shape>,
) {
    fn walk(
        s: &egui::epaint::Shape,
        clip: egui::Rect,
        texts: &mut Vec<(String, egui::Rect)>,
        rects: &mut Vec<F17Shape>,
    ) {
        match s {
            egui::epaint::Shape::Text(t) => {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                texts.push((t.galley.text().to_string(), r));
            }
            egui::epaint::Shape::Rect(r) => rects.push(F17Shape { rect: r.rect, fill: r.fill, stroke: r.stroke, clip }),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, texts, rects)),
            _ => {}
        }
    }
    for cs in shapes {
        walk(&cs.shape, cs.clip_rect, texts, rects);
    }
}

fn f17_shapes(h: &KHarness) -> (Vec<(String, egui::Rect)>, Vec<F17Shape>) {
    let mut t = Vec::new();
    let mut r = Vec::new();
    f17_collect(&h.output().shapes, &mut t, &mut r);
    (t, r)
}

fn f17_is_panel_fill(f: egui::Color32) -> bool {
    f.r() == 28 && f.g() == 31 && f.b() == 37 && f.a() == 255
}

fn f17_is_border_stroke(st: &egui::Stroke) -> bool {
    (st.width - 1.0).abs() < 0.01 && st.color.r() == 44 && st.color.g() == 50 && st.color.b() == 60
}

fn f17_is_button_fill(f: egui::Color32) -> bool {
    // primary (ACCENT 47,182,168), secondary (RAISED 38,43,52), danger (179,58,48);
    // a disabled button is dimmed: RAISED @50% = (19,22,26,128) premultiplied.
    (f.r() == 47 && f.g() == 182 && f.b() == 168)
        || (f.r() == 38 && f.g() == 43 && f.b() == 52)
        || (f.r() == 179 && f.g() == 58 && f.b() == 48)
        || (f.r() == 19 && f.g() == 22 && f.b() == 26 && f.a() == 128)
}

/// Visible modal frame: the painted RectShape with the dialog frame style
/// (`theme::PANEL_BG` fill 0x1c1f25 + 1 px `theme::BORDER` 0x2c323c stroke)
/// containing the window centre (the modal is anchored centre-centre).
fn f17_modal_rect(h: &KHarness) -> Option<egui::Rect> {
    let (_, rects) = f17_shapes(h);
    let center = h.ctx.content_rect().center();
    rects
        .iter()
        .filter(|sh| {
            let r = sh.rect;
            f17_is_panel_fill(sh.fill)
                && f17_is_border_stroke(&sh.stroke)
                && r.width() >= 300.0
                && r.width() <= 720.0
                && r.height() >= 40.0
                && r.height() <= 900.0
                && r.expand(4.0).contains(center)
        })
        .max_by(|a, b| {
            (a.rect.width() * a.rect.height())
                .partial_cmp(&(b.rect.width() * b.rect.height()))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|sh| sh.rect)
}

fn f17_inside(inner: egui::Rect, outer: egui::Rect, tol: f32) -> bool {
    inner.min.x >= outer.min.x - tol
        && inner.min.y >= outer.min.y - tol
        && inner.max.x <= outer.max.x + tol
        && inner.max.y <= outer.max.y + tol
}

fn f17_rect_json(r: egui::Rect) -> Value {
    json!({"l": r.min.x, "t": r.min.y, "r": r.max.x, "b": r.max.y, "w": r.width(), "h": r.height()})
}

fn f17_dialog_name(h: &KHarness) -> String {
    match &h.state().dialog {
        None => "None".to_string(),
        Some(d) => {
            let s = format!("{d:?}");
            s.split('(').next().unwrap_or("Some").to_string()
        }
    }
}

struct F17Btn {
    label: String,
    node: Option<egui::Rect>,
    disabled: bool,
    in_modal: bool,
    visible: bool,
    /// The button's painted fill rect is not cut by any clip rect (e.g. the
    /// body ScrollArea viewport): visible height == full button height.
    fill_full: bool,
    clip_cut_px: f32,
    bottom_gap: f32,
    right_gap: f32,
}

fn f17_dist_to_rect(p: egui::Pos2, r: egui::Rect) -> f32 {
    let q = egui::pos2(p.x.clamp(r.min.x, r.max.x), p.y.clamp(r.min.y, r.max.y));
    p.distance(q)
}

fn f17_rect_close(a: egui::Rect, b: egui::Rect, tol: f32) -> bool {
    (a.min.x - b.min.x).abs() <= tol
        && (a.min.y - b.min.y).abs() <= tol
        && (a.max.x - b.max.x).abs() <= tol
        && (a.max.y - b.max.y).abs() <= tol
}

/// Measure the dialog's action buttons: the `Button`-role node with `label`
/// nearest to the modal rect (a clipped button can sit just below the modal
/// bottom; toolbar twins such as `Export` are > 200 px away and ignored), the
/// painted label text inside that button rect, and the button's painted fill
/// rect clipped by the painter clip rect (a button inside the body ScrollArea
/// is painted full-size but cut by the scroll viewport — painted fill height
/// < 32 px is the "clipped buttons" defect).
fn f17_measure_buttons(h: &KHarness, modal: egui::Rect, labels: &[&str]) -> Vec<F17Btn> {
    let (texts, rects) = f17_shapes(h);
    let win = h.ctx.content_rect();
    labels
        .iter()
        .map(|lab| {
            let mut best: Option<(egui::Rect, f32, bool)> = None;
            for n in h.query_all_by_label(*lab) {
                let an = n.accesskit_node();
                if !format!("{:?}", an.role()).contains("Button") {
                    continue;
                }
                let rc = n.rect();
                let d = f17_dist_to_rect(rc.center(), modal);
                if d > 90.0 {
                    continue;
                }
                if best.map_or(true, |(_, bd, _)| d < bd) {
                    best = Some((rc, d, an.is_disabled()));
                }
            }
            match best {
                Some((rc, _, dis)) => {
                    let vis = texts.iter().any(|(t, r)| {
                        t.trim() == *lab && rc.expand(6.0).contains(r.center()) && r.width() > 1.0
                    });
                    // painted fill rect of this button (full button rect, any clip)
                    let fill_sh = rects
                        .iter()
                        .find(|sh| f17_is_button_fill(sh.fill) && f17_rect_close(sh.rect, rc, 2.5));
                    let (fill_full, cut) = match fill_sh {
                        Some(sh) => {
                            let visible = sh.rect.intersect(sh.clip);
                            let cut_h = (sh.rect.height() - visible.height()).max(0.0);
                            let cut_w = (sh.rect.width() - visible.width()).max(0.0);
                            (cut_h <= 0.5 && cut_w <= 0.5, cut_h.max(cut_w))
                        }
                        None => (false, rc.height()),
                    };
                    F17Btn {
                        label: lab.to_string(),
                        node: Some(rc),
                        disabled: dis,
                        in_modal: f17_inside(rc, modal, 1.0) && f17_inside(rc, win, 1.0),
                        visible: vis,
                        fill_full,
                        clip_cut_px: cut,
                        bottom_gap: modal.max.y - rc.max.y,
                        right_gap: modal.max.x - rc.max.x,
                    }
                }
                None => F17Btn {
                    label: lab.to_string(),
                    node: None,
                    disabled: false,
                    in_modal: false,
                    visible: false,
                    fill_full: false,
                    clip_cut_px: 0.0,
                    bottom_gap: -1.0,
                    right_gap: -1.0,
                },
            }
        })
        .collect()
}

fn f17_btn_json(b: &F17Btn) -> Value {
    json!({
        "label": b.label, "node": b.node.map(f17_rect_json), "disabled": b.disabled,
        "in_modal_and_window": b.in_modal, "visible": b.visible,
        "fill_full": b.fill_full, "clip_cut_px": b.clip_cut_px,
        "bottom_gap": b.bottom_gap, "right_gap": b.right_gap,
    })
}

fn f17_all_ok(bs: &[F17Btn]) -> bool {
    !bs.is_empty() && bs.iter().all(|b| b.in_modal && b.visible && b.fill_full)
}

/// Footer geometry per UX_DELTA §2: every action button bottom ≤ modal.bottom
/// − 12 (allow 1 px rounding: ≥ 11.0), and the rightmost button's right edge
/// = modal.right − 16 (±1.5; the 1 px border + 16 px frame margin).
fn f17_gaps_ok(bs: &[F17Btn]) -> bool {
    if bs.is_empty() || bs.iter().any(|b| b.node.is_none()) {
        return false;
    }
    let bottom_ok = bs.iter().all(|b| b.bottom_gap >= 11.0);
    let rightmost = bs.iter().max_by(|a, b| {
        a.node
            .map(|r| r.max.x)
            .unwrap_or(f32::MIN)
            .partial_cmp(&b.node.map(|r| r.max.x).unwrap_or(f32::MIN))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let right_ok = rightmost
        .map(|b| (14.5..=18.5).contains(&b.right_gap))
        .unwrap_or(false);
    bottom_ok && right_ok
}

/// First painted frame helper: steps `frames` frames and calls `f` on the
/// first frame where the modal frame is painted. Returns (frame_index, value).
fn f17_first_painted_frame<T>(
    h: &mut KHarness,
    frames: usize,
    mut f: impl FnMut(&KHarness, egui::Rect) -> T,
) -> Option<(usize, T)> {
    for i in 0..frames {
        h.step();
        if let Some(m) = f17_modal_rect(h) {
            return Some((i, f(h, m)));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Fixtures + dialog openers
// ---------------------------------------------------------------------------

fn f17_write_cube(path: &Path) {
    let mesh = grid_cube_mesh(1, 20.0);
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).expect("write f17 cube stl");
}

/// 10-triangle 20 mm cube with the bottom face missing (non-watertight).
fn f17_write_holey(path: &Path) {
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
        quad(4, 5, 6, 7),
        quad(0, 1, 5, 4),
        quad(2, 3, 7, 6),
        quad(0, 4, 7, 3),
        quad(1, 2, 6, 5),
    ];
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for fc in &faces {
        for t in fc {
            tris.push([t.0 as u32, t.1 as u32, t.2 as u32]);
        }
    }
    let mesh = fettle_geom::Mesh {
        positions: v.iter().map(|p| fettle_geom::Vec3::new(p.0, p.1, p.2)).collect(),
        tris,
    };
    std::fs::write(path, fettle_io::stl::write_binary(&mesh)).expect("write f17 holey stl");
}

/// A long (non-existent) path: the resulting inline error (`Cannot read font
/// "<path>": no such file. ...`) wraps over many lines — the realistic
/// "tall body" state (long user-typed path in the field).
fn f17_long_font() -> String {
    // long enough that the wrapped `Cannot read font "<path>" ...` error makes
    // the body exceed the 428 px body budget at 960x600 (body scrolls; footer
    // must stay fixed) while still fitting at 1280x800 (628 px budget).
    format!("/nonexistent/{}/font.ttf", "x".repeat(1200))
}
fn f17_long_image() -> String {
    format!("/nonexistent/{}/image.png", "x".repeat(1200))
}

fn f17_click(h: &mut KHarness, label: &str) -> bool {
    let clicked = enabled_node(h, label).map(|n| n.click()).is_some();
    if clicked {
        h.run();
    }
    clicked
}

/// Click an enabled `Button`-role node with `label` whose centre is inside the
/// modal frame (never a toolbar/menu twin with the same text).
fn f17_click_in_modal(h: &mut KHarness, label: &str) -> bool {
    let Some(modal) = f17_modal_rect(h) else {
        return false;
    };
    let clicked = h.query_all_by_label(label).any(|n| {
        let an = n.accesskit_node();
        if an.is_disabled() || !format!("{:?}", an.role()).contains("Button") {
            return false;
        }
        if !modal.expand(2.0).contains(n.rect().center()) {
            return false;
        }
        n.click();
        true
    });
    if clicked {
        h.run();
    }
    clicked
}

fn f17_wait_idle(h: &mut KHarness, timeout: Duration) {
    let t0 = Instant::now();
    loop {
        h.step();
        if !h.state().is_busy() && t0.elapsed() > Duration::from_millis(40) {
            break;
        }
        if t0.elapsed() >= timeout {
            break;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    h.step();
    h.step();
}

fn f17_report_long_dialog() -> Dialog {
    Dialog::RepairReport(RepairReportDlg {
        title: "Repair report — \"box\"".into(),
        before: "Before: 12 triangles, volume 1,000 mm³, 1 open hole".into(),
        after: "After: 12 triangles, volume 1,000 mm³, watertight".into(),
        items: (0..60).map(|i| format!("Fixing thin wall area {i}")).collect(),
        result: "Result: Repaired — 1 found, 1 fixed, 0 remaining.".into(),
        target_name: Some("box".into()),
        deep_offer: false,
        error: false,
    })
}

/// Open one dialog state in a fresh window of `size` (w, h).
fn f17_open(tag: &str, dir: &Path, size: (f32, f32)) -> KHarness {
    let (w, hgt) = size;
    let key = format!("{}_{}x{}", tag, w as i32, hgt as i32);
    let settings = dir.join(format!("settings_{key}.json"));
    let _ = std::fs::remove_file(&settings);
    let cube = dir.join("cube.stl");
    if !cube.is_file() {
        f17_write_cube(&cube);
    }
    let holey = dir.join("holey.stl");
    if !holey.is_file() {
        f17_write_holey(&holey);
    }
    let cube_s = cube.to_string_lossy().into_owned();
    let holey_s = holey.to_string_lossy().into_owned();
    let mut h = match tag {
        "importstl" => {
            let mut h = f17_harness(vec![cube_s.clone()], settings, w, hgt);
            h.run();
            let _ = f17_click(&mut h, "Import");
            h
        }
        "export" | "exportwarn" | "exportempty" => {
            let mut h = if tag == "exportwarn" {
                let mut h = f17_harness(vec![holey_s.clone()], settings, w, hgt);
                h.run();
                let _ = f17_click(&mut h, "Import");
                let _ = f17_click_in_modal(&mut h, "Import");
                f17_wait_idle(&mut h, Duration::from_secs(20));
                h
            } else {
                let mut h = f17_harness(vec![], settings, w, hgt);
                h.run();
                let _ = add_primitive(&mut h, "Add Box");
                h.run();
                h
            };
            let _ = open_menu(&mut h, "File", "Export…");
            h.run();
            if tag == "exportempty" {
                let st = h.state_mut();
                st.engine.scene.objects.clear();
                st.engine.scene.selection.clear();
                h.run();
            }
            h
        }
        "cut" | "cutcustom" | "hollow" | "simplify" | "emboss" | "lithophane" | "emboss_long_err"
        | "lithophane_long_err" => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            let _ = add_primitive(&mut h, "Add Box");
            h.run();
            let item = match tag {
                "cut" | "cutcustom" => "Cut…",
                "hollow" => "Hollow…",
                "simplify" => "Simplify…",
                "emboss" | "emboss_long_err" => "Emboss…",
                _ => "Image to Lithophane…",
            };
            let _ = open_menu(&mut h, "Modify", item);
            h.run();
            match tag {
                "cutcustom" => {
                    let cl = h.query_all_by_label("Custom").next().map(|n| n.click()).is_some();
                    if cl {
                        h.run();
                        h.run();
                    }
                }
                "emboss_long_err" => {
                    if let Some(Dialog::Emboss(d)) = h.state_mut().dialog.as_mut() {
                        d.text = "HELLO".into();
                        d.font = f17_long_font();
                    }
                    h.run();
                    let _ = f17_click_in_modal(&mut h, "Apply");
                    h.run();
                    h.run();
                }
                "lithophane_long_err" => {
                    if let Some(Dialog::Lithophane(d)) = h.state_mut().dialog.as_mut() {
                        d.image = f17_long_image();
                    }
                    h.run();
                    let _ = f17_click_in_modal(&mut h, "Create");
                    h.run();
                    h.run();
                }
                _ => {}
            }
            h
        }
        "about" | "kbdshortcuts" => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            let item = if tag == "about" { "About Fettle" } else { "Keyboard shortcuts" };
            let _ = open_menu(&mut h, "Help", item);
            h.run();
            h
        }
        "preferences" => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            let _ = open_menu(&mut h, "Edit", "Preferences…");
            h.run();
            h
        }
        "repairreport" => {
            let broken = repo_root().join("corpus/real/39160.stl");
            let src = if broken.is_file() { broken } else { cube.clone() };
            let mut h = f17_harness(vec![src.to_string_lossy().into_owned()], settings, w, hgt);
            h.run();
            let _ = f17_click(&mut h, "Import");
            let _ = f17_click_in_modal(&mut h, "Import");
            f17_wait_idle(&mut h, Duration::from_secs(20));
            let _ = open_menu(&mut h, "Modify", "Repair");
            for _ in 0..300 {
                h.step();
                if matches!(h.state().dialog, Some(Dialog::RepairReport(_))) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(4));
            }
            h.run();
            h
        }
        "repairreport_long" => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            h.state_mut().dialog = Some(f17_report_long_dialog());
            h.run();
            h
        }
        "savechanges" => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            let _ = add_primitive(&mut h, "Add Box");
            h.run();
            let _ = open_menu(&mut h, "File", "New");
            h.run();
            h
        }
        _ => {
            let mut h = f17_harness(vec![], settings, w, hgt);
            h.run();
            h
        }
    };
    h.run();
    h
}

const F17_SCENARIOS: &[(&str, &str, &[&str])] = &[
    ("importstl", "ImportStl", &["Import", "Cancel"]),
    ("export", "Export", &["Export", "Cancel"]),
    ("exportwarn", "Export", &["Repair first", "Export anyway", "Cancel"]),
    ("exportempty", "Export", &["Export", "Cancel"]),
    ("cut", "Cut", &["Cut", "Cancel"]),
    ("cutcustom", "Cut", &["Cut", "Cancel"]),
    ("hollow", "Hollow", &["Hollow", "Cancel"]),
    ("simplify", "Simplify", &["Simplify", "Cancel"]),
    ("emboss", "Emboss", &["Apply", "Cancel"]),
    ("lithophane", "Lithophane", &["Create", "Cancel"]),
    ("about", "About", &["Close"]),
    ("preferences", "Preferences", &["Reset to defaults", "Close"]),
    ("kbdshortcuts", "KeyboardShortcuts", &["Close"]),
    ("repairreport", "RepairReport", &["Try deep repair (slower)", "Close"]),
    ("savechanges", "SaveChanges", &["Save", "Discard", "Cancel"]),
    ("emboss_long_err", "Emboss", &["Apply", "Cancel"]),
    ("lithophane_long_err", "Lithophane", &["Create", "Cancel"]),
    ("repairreport_long", "RepairReport", &["Close"]),
];

// ---------------------------------------------------------------------------
// Case: ui_fix17_dialog_footer_inside_modal
// ---------------------------------------------------------------------------

pub fn dialog_footer_inside_modal(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix17_footer");
    let sizes = [(1280.0_f32, 800.0_f32), (960.0_f32, 600.0_f32)];
    let mut all_1280 = true;
    let mut all_960 = true;
    let mut modal_all = true;
    let mut gaps_1280: Vec<String> = Vec::new();
    let mut gaps_960: Vec<String> = Vec::new();
    let mut fails: Vec<String> = Vec::new();
    for (tag, expect_state, buttons) in F17_SCENARIOS {
        for &(w, hgt) in &sizes {
            let h = f17_open(tag, &dir, (w, hgt));
            let win = h.ctx.content_rect();
            let state = f17_dialog_name(&h);
            let modal = f17_modal_rect(&h);
            let modal_in_win = modal.map(|m| f17_inside(m, win, 1.0)).unwrap_or(false);
            let bs = modal.map(|m| f17_measure_buttons(&h, m, buttons)).unwrap_or_default();
            let mut btns_ok = f17_all_ok(&bs) && bs.len() == buttons.len();
            let mut disabled_ok = true;
            let mut disabled_note = Value::Null;
            if *tag == "exportempty" {
                let ex = bs.iter().find(|b| b.label == "Export");
                disabled_ok = ex.map(|b| b.disabled).unwrap_or(false);
                disabled_note = json!(ex.map(|b| b.disabled));
            }
            btns_ok &= disabled_ok;
            let state_ok = state == *expect_state;
            let ok = state_ok && modal_in_win && btns_ok;
            if !ok {
                fails.push(format!("{}@{}x{}", tag, w as i32, hgt as i32));
            }
            if (w as i32) == 1280 {
                all_1280 &= ok;
            } else {
                all_960 &= ok;
            }
            let gaps_ok = modal.map(|_| f17_gaps_ok(&bs)).unwrap_or(false);
            if !gaps_ok {
                if (w as i32) == 1280 {
                    gaps_1280.push(format!("{}@{}x{}", tag, w as i32, hgt as i32));
                } else {
                    gaps_960.push(format!("{}@{}x{}", tag, w as i32, hgt as i32));
                }
            }
            modal_all &= modal_in_win;
            let name = format!("f17_inside_{}_{}x{}", tag, w as i32, hgt as i32);
            f17_chk(
                r,
                &name,
                ok,
                Some(json!({
                    "dialog_state": state, "expected_state": expect_state,
                    "window": f17_rect_json(win),
                    "modal": modal.map(f17_rect_json),
                    "modal_in_window": modal_in_win,
                    "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>(),
                    "export_disabled_expected_ok": disabled_note,
                    "footer_gaps_ok": gaps_ok,
                })),
            );
        }
    }
    f17_chk(
        r,
        "f17_inside_all_1280x800",
        all_1280,
        Some(json!({"failing": fails.iter().filter(|s| s.ends_with("1280x800")).collect::<Vec<_>>()})),
    );
    f17_chk(
        r,
        "f17_inside_all_960x600",
        all_960,
        Some(json!({"failing": fails.iter().filter(|s| s.ends_with("960x600")).collect::<Vec<_>>()})),
    );
    f17_chk(r, "f17_modal_fits_viewport_all", modal_all, Some(json!({"all_inside_window": modal_all})));
    f17_chk(
        r,
        "f17_footer_gaps_1280x800",
        gaps_1280.is_empty(),
        Some(json!({"rule": "bottom_gap >= 11 px (UX §2: <= modal.bottom-12); rightmost right_gap 16 +/-1.5", "failing": gaps_1280})),
    );
    f17_chk(
        r,
        "f17_footer_gaps_960x600",
        gaps_960.is_empty(),
        Some(json!({"rule": "bottom_gap >= 11 px (UX §2: <= modal.bottom-12); rightmost right_gap 16 +/-1.5", "failing": gaps_960})),
    );
    r.data = json!({"scenarios": F17_SCENARIOS.len(), "sizes": ["1280x800", "960x600"], "failures": fails,
                    "gap_failures_1280": gaps_1280, "gap_failures_960": gaps_960});
}

// ---------------------------------------------------------------------------
// Case: ui_fix17_dialog_tall_body_scrolls
// ---------------------------------------------------------------------------

/// Wheel-scroll over `pos` (inside the body) and report whether the painted
/// text `marker` moved (or disappeared) relative to `before`.
fn f17_scroll_body(h: &mut KHarness, pos: egui::Pos2, marker: &str, before: Option<egui::Rect>) -> (bool, Option<egui::Rect>, f32) {
    let mut moved = false;
    let mut after = before;
    for delta in [-160.0_f32, -160.0, -160.0, 160.0, 160.0, 160.0] {
        h.input_mut().events.push(egui::Event::PointerMoved(pos));
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::Vec2::new(0.0, delta),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        for _ in 0..3 {
            h.step();
        }
        let (texts, _) = f17_shapes(h);
        after = texts.iter().find(|(t, _)| t.trim() == marker).map(|(_, r)| *r);
        let shift = match (before, after) {
            (Some(b), Some(a)) => (a.min.y - b.min.y).abs(),
            (Some(_), None) => 999.0,
            _ => 0.0,
        };
        if shift > 6.0 {
            moved = true;
            break;
        }
    }
    let shift = match (before, after) {
        (Some(b), Some(a)) => (a.min.y - b.min.y).abs(),
        (Some(_), None) => 999.0,
        _ => 0.0,
    };
    (moved, after, shift)
}

pub fn dialog_tall_body_scrolls(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix17_scroll");
    // --- (1) Emboss with a long inline error (long font path) at 960x600 ---
    let mut h = f17_open("emboss_long_err", &dir, (960.0, 600.0));
    h.run();
    let win = h.ctx.content_rect();
    let modal = f17_modal_rect(&h);
    let btns_before = modal.map(|m| f17_measure_buttons(&h, m, &["Apply", "Cancel"])).unwrap_or_default();
    let inside_ok = modal.map(|m| f17_inside(m, win, 1.0)).unwrap_or(false) && f17_all_ok(&btns_before);
    f17_chk(
        r,
        "f17_tall_emboss_footer_inside",
        inside_ok,
        Some(json!({
            "modal": modal.map(f17_rect_json), "window": f17_rect_json(win),
            "buttons": btns_before.iter().map(f17_btn_json).collect::<Vec<_>>(),
        })),
    );
    let (texts, _) = f17_shapes(&h);
    let marker_before = texts.iter().find(|(t, _)| t.trim() == "Text").map(|(_, rc)| *rc);
    let body_pos = modal.map(|m| egui::pos2(m.center().x, m.min.y + 120.0)).unwrap_or(egui::pos2(480.0, 180.0));
    let (moved, marker_after, shift) = f17_scroll_body(&mut h, body_pos, "Text", marker_before);
    f17_chk(
        r,
        "f17_tall_emboss_body_scrolls",
        marker_before.is_some() && moved,
        Some(json!({"marker": "Text", "before": marker_before.map(f17_rect_json),
                    "after": marker_after.map(f17_rect_json), "shift_px": shift, "body_pos": [body_pos.x, body_pos.y]})),
    );
    let modal2 = f17_modal_rect(&h);
    let btns_after = modal2.map(|m| f17_measure_buttons(&h, m, &["Apply", "Cancel"])).unwrap_or_default();
    let fixed_ok = f17_all_ok(&btns_after)
        && btns_before.len() == btns_after.len()
        && btns_before.iter().zip(btns_after.iter()).all(|(a, b)| match (a.node, b.node) {
            (Some(x), Some(y)) => (x.min.y - y.min.y).abs() <= 0.5 && (x.min.x - y.min.x).abs() <= 0.5,
            _ => false,
        });
    f17_chk(
        r,
        "f17_tall_emboss_footer_fixed_after_scroll",
        fixed_ok,
        Some(json!({"before": btns_before.iter().map(f17_btn_json).collect::<Vec<_>>(),
                    "after": btns_after.iter().map(f17_btn_json).collect::<Vec<_>>()})),
    );
    let cancel_clicked = f17_click_in_modal(&mut h, "Cancel");
    let closed = matches!(h.state().dialog, None);
    f17_chk(
        r,
        "f17_tall_emboss_cancel_click_closes",
        cancel_clicked && closed,
        Some(json!({"clicked": cancel_clicked, "dialog_after": f17_dialog_name(&h)})),
    );

    // --- (2) 60-item Repair report at 960x600 (long list) ---
    let mut hr = f17_open("repairreport_long", &dir, (960.0, 600.0));
    hr.run();
    let win_r = hr.ctx.content_rect();
    let modal_r = f17_modal_rect(&hr);
    let btns_r = modal_r.map(|m| f17_measure_buttons(&hr, m, &["Close"])).unwrap_or_default();
    let inside_r = modal_r.map(|m| f17_inside(m, win_r, 1.0)).unwrap_or(false) && f17_all_ok(&btns_r);
    f17_chk(
        r,
        "f17_tall_report_footer_inside",
        inside_r,
        Some(json!({"modal": modal_r.map(f17_rect_json), "buttons": btns_r.iter().map(f17_btn_json).collect::<Vec<_>>()})),
    );
    let (tr, _) = f17_shapes(&hr);
    let marker_name = tr
        .iter()
        .map(|(t, _)| t.clone())
        .find(|t| t.starts_with("Fixing thin wall area "))
        .unwrap_or_else(|| "Fixing thin wall area 0".to_string());
    let marker_before_r = tr
        .iter()
        .find(|(t, _)| t.trim() == marker_name.trim())
        .map(|(_, rc)| *rc);
    let body_pos_r = modal_r.map(|m| egui::pos2(m.center().x, m.min.y + 100.0)).unwrap_or(egui::pos2(480.0, 150.0));
    let (moved_r, marker_after_r, shift_r) = f17_scroll_body(&mut hr, body_pos_r, marker_name.trim(), marker_before_r);
    f17_chk(
        r,
        "f17_tall_report_body_scrolls",
        marker_before_r.is_some() && moved_r,
        Some(json!({"marker": marker_name, "before": marker_before_r.map(f17_rect_json),
                    "after": marker_after_r.map(f17_rect_json), "shift_px": shift_r})),
    );
    let modal_r2 = f17_modal_rect(&hr);
    let btns_r2 = modal_r2.map(|m| f17_measure_buttons(&hr, m, &["Close"])).unwrap_or_default();
    let fixed_r = f17_all_ok(&btns_r2)
        && btns_r.iter().zip(btns_r2.iter()).all(|(a, b)| match (a.node, b.node) {
            (Some(x), Some(y)) => (x.min.y - y.min.y).abs() <= 0.5,
            _ => false,
        });
    f17_chk(
        r,
        "f17_tall_report_footer_fixed_after_scroll",
        fixed_r,
        Some(json!({"before": btns_r.iter().map(f17_btn_json).collect::<Vec<_>>(),
                    "after": btns_r2.iter().map(f17_btn_json).collect::<Vec<_>>()})),
    );
    let close_clicked = f17_click_in_modal(&mut hr, "Close");
    let closed_r = matches!(hr.state().dialog, None);
    f17_chk(
        r,
        "f17_tall_report_close_click_closes",
        close_clicked && closed_r,
        Some(json!({"clicked": close_clicked, "dialog_after": f17_dialog_name(&hr)})),
    );
    r.data = json!({"emboss_shift_px": shift, "report_shift_px": shift_r});
}

// ---------------------------------------------------------------------------
// Case: ui_fix17_dialog_error_line_keeps_footer
// ---------------------------------------------------------------------------

pub fn dialog_error_line_keeps_footer(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix17_errors");
    // (tag, buttons, error label probe text, expect_error_label)
    let cases: &[(&str, &str, &[&str], &str)] = &[
        ("emboss_err_empty", "f17_err_emboss_empty_footer_inside", &["Apply", "Cancel"], "Enter some text to emboss."),
        ("emboss_long_err", "f17_err_emboss_long_footer_inside", &["Apply", "Cancel"], "Cannot read font"),
        ("hollow_err", "f17_err_hollow_footer_inside", &["Hollow", "Cancel"], "Wall thickness must be a positive number."),
        ("simplify_err", "f17_err_simplify_footer_inside", &["Simplify", "Cancel"], "Target triangles must be a whole number of at least 2."),
        ("lithophane_long_err", "f17_err_lithophane_long_footer_inside", &["Create", "Cancel"], "Cannot read image"),
        ("export_err", "f17_err_export_footer_inside", &["Export", "Cancel"], "Cannot write"),
    ];
    for (tag, check_name, buttons, needle) in cases {
        let mut h = match *tag {
            "emboss_err_empty" => {
                let mut h = f17_open("emboss", &dir, (960.0, 600.0));
                let _ = f17_click_in_modal(&mut h, "Apply");
                h.run();
                h
            }
            "hollow_err" => {
                let mut h = f17_open("hollow", &dir, (960.0, 600.0));
                if let Some(Dialog::Hollow(d)) = h.state_mut().dialog.as_mut() {
                    d.thickness = "0".into();
                }
                h.run();
                let _ = f17_click_in_modal(&mut h, "Hollow");
                h.run();
                h
            }
            "simplify_err" => {
                let mut h = f17_open("simplify", &dir, (960.0, 600.0));
                let cl = h.query_all_by_label("Set target").next().map(|n| n.click()).is_some();
                if cl {
                    h.run();
                }
                if let Some(Dialog::Simplify(d)) = h.state_mut().dialog.as_mut() {
                    d.target_mode = true;
                    d.target_text = "1".into();
                }
                h.run();
                let _ = f17_click_in_modal(&mut h, "Simplify");
                h.run();
                h
            }
            "export_err" => {
                let mut h = f17_open("export", &dir, (960.0, 600.0));
                if let Some(Dialog::Export(d)) = h.state_mut().dialog.as_mut() {
                    d.file_name = "/dev/null/nope/model.stl".into();
                }
                h.run();
                let _ = f17_click_in_modal(&mut h, "Export");
                h.run();
                h.run();
                h
            }
            other => f17_open(other, &dir, (960.0, 600.0)),
        };
        h.run();
        let win = h.ctx.content_rect();
        let modal = f17_modal_rect(&h);
        let bs = modal.map(|m| f17_measure_buttons(&h, m, buttons)).unwrap_or_default();
        let labels_has = has_label_contains(&h, needle);
        let (texts, _) = f17_shapes(&h);
        let painted_has = texts.iter().any(|(t, _)| t.contains(needle));
        let ok = modal.map(|m| f17_inside(m, win, 1.0)).unwrap_or(false) && f17_all_ok(&bs) && (labels_has || painted_has);
        f17_chk(
            r,
            check_name,
            ok,
            Some(json!({
                "dialog_state": f17_dialog_name(&h), "modal": modal.map(f17_rect_json), "window": f17_rect_json(win),
                "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>(),
                "error_needle": needle, "error_label_present": labels_has, "error_painted": painted_has,
            })),
        );
    }
}

// ---------------------------------------------------------------------------
// Case: ui_fix17_dialog_resize_relayout
// ---------------------------------------------------------------------------

pub fn dialog_resize_relayout(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix17_resize");
    // --- Emboss with long inline error: 1280x800 -> 960x600 -> 1280x800 ---
    let mut h = f17_open("emboss_long_err", &dir, (1280.0, 800.0));
    h.run();
    let labels: &[&str] = &["Apply", "Cancel"];
    let check = |h: &KHarness, labels: &[&str]| -> (bool, Value) {
        let win = h.ctx.content_rect();
        let modal = f17_modal_rect(h);
        let bs = modal.map(|m| f17_measure_buttons(h, m, labels)).unwrap_or_default();
        let ok = modal.map(|m| f17_inside(m, win, 1.0)).unwrap_or(false) && f17_all_ok(&bs);
        (
            ok,
            json!({"window": f17_rect_json(win), "modal": modal.map(f17_rect_json),
                   "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>()}),
        )
    };
    let (ok0, d0) = check(&h, labels);
    f17_chk(r, "f17_resize_emboss_1280_ok", ok0, Some(d0));
    h.set_size(egui::Vec2::new(960.0, 600.0));
    for _ in 0..4 {
        h.step();
    }
    let (ok1, d1) = check(&h, labels);
    f17_chk(r, "f17_resize_emboss_to_960_ok", ok1, Some(d1));
    // every frame while settled at 960 (after the sizing pass) stays ok
    let mut all_frames = true;
    let mut frame_rows = Vec::new();
    for i in 0..6 {
        h.step();
        let (ok, d) = check(&h, labels);
        all_frames &= ok;
        frame_rows.push(json!({"frame": i, "ok": ok, "modal": d["modal"].clone()}));
    }
    f17_chk(r, "f17_resize_emboss_960_all_frames_ok", all_frames, Some(json!(frame_rows)));
    h.set_size(egui::Vec2::new(1280.0, 800.0));
    for _ in 0..4 {
        h.step();
    }
    let (ok2, d2) = check(&h, labels);
    f17_chk(r, "f17_resize_emboss_back_1280_ok", ok2, Some(d2));

    // --- Preferences: 960x600 -> 1280x800 -> 960x600 ---
    let mut hp = f17_open("preferences", &dir, (960.0, 600.0));
    hp.run();
    let plabels: &[&str] = &["Reset to defaults", "Close"];
    let (poke, pd) = check(&hp, plabels);
    f17_chk(r, "f17_resize_prefs_960_ok", poke, Some(pd));
    hp.set_size(egui::Vec2::new(1280.0, 800.0));
    for _ in 0..4 {
        hp.step();
    }
    let (pok2, pd2) = check(&hp, plabels);
    f17_chk(r, "f17_resize_prefs_1280_ok", pok2, Some(pd2));
    hp.set_size(egui::Vec2::new(960.0, 600.0));
    for _ in 0..4 {
        hp.step();
    }
    let (pok3, pd3) = check(&hp, plabels);
    f17_chk(r, "f17_resize_prefs_back_960_ok", pok3, Some(pd3));
}

// ---------------------------------------------------------------------------
// Case: ui_fix17_dialog_first_frame_geometry
// ---------------------------------------------------------------------------

pub fn dialog_first_frame_geometry(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix17_first_frame");
    // --- (1) Menu-opened Emboss (default state) at 960x600, frame by frame ---
    let settings = dir.join("settings_ff_menu.json");
    let _ = std::fs::remove_file(&settings);
    let mut h = f17_harness(vec![], settings, 960.0, 600.0);
    h.run();
    let _ = add_primitive(&mut h, "Add Box");
    h.run();
    let menu_cl = h.query_all_by_label("Modify").next().map(|n| n.click()).is_some();
    if menu_cl {
        h.run();
    }
    let item_cl = enabled_node(&h, "Emboss…").map(|n| n.click()).is_some();
    let labels: &[&str] = &["Apply", "Cancel"];
    let mut first_frame: Option<usize> = None;
    let mut first_ok = false;
    let mut first_detail = Value::Null;
    let mut following_ok = true;
    let mut frame_rows: Vec<Value> = Vec::new();
    if item_cl {
        for i in 0..10 {
            h.step();
            let win = h.ctx.content_rect();
            if let Some(m) = f17_modal_rect(&h) {
                let bs = f17_measure_buttons(&h, m, labels);
                let ok = f17_inside(m, win, 1.0) && f17_all_ok(&bs);
                frame_rows.push(json!({"frame": i, "modal": f17_rect_json(m), "ok": ok}));
                if first_frame.is_none() {
                    first_frame = Some(i);
                    first_ok = ok;
                    first_detail = json!({"frame": i, "dialog": f17_dialog_name(&h), "modal": f17_rect_json(m),
                                         "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>()});
                } else if !ok {
                    following_ok = false;
                }
            }
        }
    }
    f17_chk(
        r,
        "f17_first_emboss_first_painted_frame",
        item_cl && first_frame.map(|i| i <= 2).unwrap_or(false),
        Some(json!({"menu_clicked": menu_cl, "item_clicked": item_cl, "first_painted_frame": first_frame, "frames": frame_rows})),
    );
    f17_chk(r, "f17_first_emboss_footer_inside_on_first_frame", first_ok, Some(first_detail));
    f17_chk(r, "f17_first_emboss_following_frames_ok", first_frame.is_some() && following_ok, Some(json!({"frames": frame_rows})));

    // --- (2) Tall content already present when the dialog first paints ---
    let settings2 = dir.join("settings_ff_tall.json");
    let _ = std::fs::remove_file(&settings2);
    let mut h2 = f17_harness(vec![], settings2, 960.0, 600.0);
    h2.run();
    let _ = add_primitive(&mut h2, "Add Box");
    h2.run();
    h2.state_mut().dialog = Some(Dialog::Emboss(EmbossDlg {
        text: "HELLO".into(),
        font: f17_long_font(),
        size: "5".into(),
        depth: "1".into(),
        raised: true,
        face: "Top".into(),
        error: format!(
            "Cannot read font \"{}\": no such file. Check the path and try again.",
            f17_long_font()
        ),
    }));
    let mut tall_first_ok = false;
    let mut tall_detail = Value::Null;
    for i in 0..8 {
        h2.step();
        let win = h2.ctx.content_rect();
        if let Some(m) = f17_modal_rect(&h2) {
            let bs = f17_measure_buttons(&h2, m, labels);
            tall_first_ok = f17_inside(m, win, 1.0) && f17_all_ok(&bs);
            tall_detail = json!({"frame": i, "modal": f17_rect_json(m), "window": f17_rect_json(win),
                                 "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>()});
            break;
        }
    }
    f17_chk(r, "f17_first_tall_emboss_footer_inside", tall_first_ok, Some(tall_detail));

    // --- (3) Long Repair report (60 items) painted for the first time ---
    let settings3 = dir.join("settings_ff_report.json");
    let _ = std::fs::remove_file(&settings3);
    let mut h3 = f17_harness(vec![], settings3, 960.0, 600.0);
    h3.run();
    h3.state_mut().dialog = Some(f17_report_long_dialog());
    let mut rep_first_ok = false;
    let mut rep_detail = Value::Null;
    for i in 0..8 {
        h3.step();
        let win = h3.ctx.content_rect();
        if let Some(m) = f17_modal_rect(&h3) {
            let bs = f17_measure_buttons(&h3, m, &["Close"]);
            rep_first_ok = f17_inside(m, win, 1.0) && f17_all_ok(&bs);
            rep_detail = json!({"frame": i, "modal": f17_rect_json(m), "window": f17_rect_json(win),
                                "buttons": bs.iter().map(f17_btn_json).collect::<Vec<_>>()});
            break;
        }
    }
    f17_chk(r, "f17_first_long_report_footer_inside", rep_first_ok, Some(rep_detail));
}
