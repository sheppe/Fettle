//! Phase 3.8-fix 5 (phase3-fix12) — "Start a model" card: lithophane entry.
//! Independent harness cases owned by @application-tester (DR12-T3).
//!
//! Contract: docs/phase3-fix12/PLAN.md D-F12-1…5 + docs/phase3-fix12/UX_DELTA.md
//! §1–§3 (checks 91–93). Measurement is on the REAL widgets: painted
//! `RectShape`s give the card frame (`CARD_SCRIM` fill + `BORDER` 1 px stroke)
//! and the button fills (`ACCENT` primary, `RAISED` secondary/chips); AccessKit
//! `Button` / `Label` nodes give the accessible names and extents; painted
//! text inside a button rect proves the button copy is actually visible
//! (single line — a wrapped or clipped label fails).
//!
//! Cases:
//!   ui_fix18_start_card_lithophane_entry  empty-scene card at 1280×800 and
//!       960×600: `Make a lithophane…` Button exists under `Import a model…`
//!       (176×32 RAISED, 6 px gap, centred), tooltip on hover only, Tab order
//!       after Import, Enter/Space activates, existing rows/labels unchanged,
//!       all rows inside the inner content rect with no overlap, formats line
//!       last, card 440×264 / 408×264 at the 46 % anchor; click opens
//!       `Dialog::Lithophane` with the stock defaults; `Modify ▸ Image to
//!       Lithophane…` still opens the same dialog.
//!   ui_fix18_start_card_lithophane_flow   from the empty start card at both
//!       sizes: entry -> dialog (card not painted behind it) -> Cancel (card
//!       back, 0 objects, status `Cancelled. Scene unchanged.`) -> entry ->
//!       invalid image path (inline error in the body, footer Create/Cancel
//!       inside the modal + painted + full 32 px fill, dialog open, card
//!       hidden) -> invalid thickness (Max 0.5 < Min 0.8, inline error) ->
//!       valid 8×8 PNG + Create (dialog closes, exactly 1 object
//!       `Lithophane 1`, card gone) -> undo (empty scene, card back).

use crate::adapter::*;
use crate::fix6::{f6_abs, f6_open_dialog_via_menu, f6_write_gray_png};
use crate::fix8::{f8_harness, f8_viewport};
use crate::HarnessReport;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::Dialog;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type KHarness = egui_kittest::Harness<'static, fettle_app::FettleApp>;

// UX_DELTA.md §1–§2 normative values (D-F12-2).
const F18_LABEL: &str = "Make a lithophane…";
const F18_TOOLTIP: &str = "Make a lithophane from an image (PNG)";
const F18_CARD_H: f32 = 264.0;
const F18_ENTRY_W: f32 = 176.0;
const F18_ENTRY_H: f32 = 32.0;
const F18_IMPORT_ENTRY_GAP: f32 = 6.0;
const F18_ANCHOR: f32 = 0.46;

const F18_CHIPS: &[&str] = &["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"];
const F18_EXISTING_TEXT: &[&str] = &[
    "Start a model",
    "Import a model or drop a file here",
    "Import a model…",
    "Add primitive",
    "STL · OBJ · PLY · 3MF · .fettle",
];

fn f18_chk(r: &mut HarnessReport, name: &str, ok: bool, detail: Option<Value>) {
    r.check(name, ok, detail);
}

fn f18_rect_json(r: egui::Rect) -> Value {
    json!({"l": r.min.x, "t": r.min.y, "r": r.max.x, "b": r.max.y, "w": r.width(), "h": r.height()})
}

// ---------------------------------------------------------------------------
// Shape collection / colour predicates
// ---------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct F18Shape {
    rect: egui::Rect,
    fill: egui::Color32,
    stroke: egui::Stroke,
    clip: egui::Rect,
}

fn f18_walk(
    s: &egui::epaint::Shape,
    clip: egui::Rect,
    texts: &mut Vec<(String, egui::Rect)>,
    rects: &mut Vec<F18Shape>,
) {
    match s {
        egui::epaint::Shape::Text(t) => {
            let r = t.galley.rect.translate(t.pos.to_vec2());
            texts.push((t.galley.text().to_string(), r));
        }
        egui::epaint::Shape::Rect(r) => rects.push(F18Shape {
            rect: r.rect,
            fill: r.fill,
            stroke: r.stroke,
            clip,
        }),
        egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| f18_walk(x, clip, texts, rects)),
        _ => {}
    }
}

fn f18_shapes(h: &KHarness) -> (Vec<(String, egui::Rect)>, Vec<F18Shape>) {
    let mut t = Vec::new();
    let mut r = Vec::new();
    for cs in &h.output().shapes {
        f18_walk(&cs.shape, cs.clip_rect, &mut t, &mut r);
    }
    (t, r)
}

fn f18_is_card_scrim(f: egui::Color32) -> bool {
    // theme::CARD_SCRIM = from_rgba_premultiplied(18, 22, 30, 235)
    f.r() == 18 && f.g() == 22 && f.b() == 30 && f.a() == 235
}

fn f18_is_border(st: &egui::Stroke) -> bool {
    (st.width - 1.0).abs() < 0.01
        && st.color.r() == 44
        && st.color.g() == 50
        && st.color.b() == 60
}

fn f18_is_panel_bg(f: egui::Color32) -> bool {
    f.r() == 28 && f.g() == 31 && f.b() == 37 && f.a() == 255
}

fn f18_is_accent(f: egui::Color32) -> bool {
    f.r() == 47 && f.g() == 182 && f.b() == 168 && f.a() == 255
}

fn f18_is_raised(f: egui::Color32) -> bool {
    f.r() == 38 && f.g() == 43 && f.b() == 52 && f.a() == 255
}

fn f18_area(r: egui::Rect) -> f32 {
    r.width() * r.height()
}

fn f18_inside(inner: egui::Rect, outer: egui::Rect, tol: f32) -> bool {
    inner.min.x >= outer.min.x - tol
        && inner.min.y >= outer.min.y - tol
        && inner.max.x <= outer.max.x + tol
        && inner.max.y <= outer.max.y + tol
}

/// Painted card frame: `CARD_SCRIM` fill rect with a matching 1 px `BORDER`
/// stroke rect (onboarding_card paints fill and stroke as two shapes).
fn f18_card(h: &KHarness, vp: egui::Rect) -> Option<egui::Rect> {
    let (_, rects) = f18_shapes(h);
    rects
        .iter()
        .filter(|s| {
            f18_is_card_scrim(s.fill)
                && s.rect.width() >= 280.0
                && s.rect.width() <= 460.0
                && s.rect.height() >= 150.0
                && s.rect.height() <= 420.0
                && vp.expand(4.0).contains(s.rect.center())
        })
        .filter(|s| {
            rects.iter().any(|o| {
                f18_is_border(&o.stroke)
                    && (o.rect.min - s.rect.min).length() <= 2.0
                    && (o.rect.max - s.rect.max).length() <= 2.0
            })
        })
        .max_by(|a, b| {
            f18_area(a.rect)
                .partial_cmp(&f18_area(b.rect))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|s| s.rect)
}

/// Painted modal frame: PANEL_BG fill + BORDER 1 px stroke containing the
/// window centre (same method as phase3-fix11 `ui_fix17_*`).
fn f18_modal(h: &KHarness) -> Option<egui::Rect> {
    let (_, rects) = f18_shapes(h);
    let center = h.ctx.content_rect().center();
    rects
        .iter()
        .filter(|s| {
            f18_is_panel_bg(s.fill)
                && f18_is_border(&s.stroke)
                && s.rect.width() >= 300.0
                && s.rect.width() <= 720.0
                && s.rect.height() >= 40.0
                && s.rect.height() <= 900.0
                && s.rect.expand(4.0).contains(center)
        })
        .max_by(|a, b| {
            f18_area(a.rect)
                .partial_cmp(&f18_area(b.rect))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|s| s.rect)
}

fn f18_text_rects(texts: &[(String, egui::Rect)], want: &str, within: egui::Rect) -> Vec<egui::Rect> {
    texts
        .iter()
        .filter(|(t, r)| t.trim() == want && within.expand(2.0).contains(r.center()))
        .map(|(_, r)| *r)
        .collect()
}

// ---------------------------------------------------------------------------
// Node helpers
// ---------------------------------------------------------------------------
fn f18_button(h: &KHarness, label: &str, area: Option<egui::Rect>) -> Option<(egui::Rect, bool, String)> {
    for n in h.query_all_by_label(label) {
        let an = n.accesskit_node();
        let role = format!("{:?}", an.role());
        if !role.contains("Button") {
            continue;
        }
        let rc = n.rect();
        if let Some(a) = area {
            if !a.expand(3.0).contains(rc.center()) {
                continue;
            }
        }
        return Some((rc, an.is_disabled(), role));
    }
    None
}

fn f18_label_rect(h: &KHarness, label: &str, area: Option<egui::Rect>) -> Option<egui::Rect> {
    for n in h.query_all_by_label(label) {
        let rc = n.rect();
        if let Some(a) = area {
            if !a.expand(3.0).contains(rc.center()) {
                continue;
            }
        }
        return Some(rc);
    }
    None
}

fn f18_focused_label(h: &KHarness) -> Option<String> {
    h.query_all_by(|an: &egui_kittest::kittest::AccessKitNode| an.is_focused())
        .next()
        .map(|n| {
            let an = n.accesskit_node();
            an.label()
                .or_else(|| an.value())
                .unwrap_or_else(|| format!("{:?}", an.role()))
        })
}

fn f18_dialog_json(h: &KHarness) -> Value {
    match &h.state().dialog {
        None => json!({"kind": "None"}),
        Some(Dialog::Lithophane(d)) => json!({
            "kind": "Lithophane",
            "image": d.image, "width": d.width, "height": d.height,
            "min_t": d.min_t, "max_t": d.max_t, "resolution": d.resolution,
            "invert": d.invert, "error": d.error,
        }),
        Some(other) => json!({"kind": format!("{other:?}").split('(').next().unwrap_or("?")}),
    }
}

fn f18_is_litho(h: &KHarness) -> bool {
    matches!(h.state().dialog, Some(Dialog::Lithophane(_)))
}

fn f18_defaults_ok(h: &KHarness) -> bool {
    match &h.state().dialog {
        Some(Dialog::Lithophane(d)) => {
            d.image.is_empty()
                && d.width == "50"
                && d.height == "50"
                && d.min_t == "0.8"
                && d.max_t == "3.0"
                && d.resolution == "0.5"
                && !d.invert
                && d.error.is_empty()
        }
        _ => false,
    }
}

struct F18Btn {
    rect: egui::Rect,
    inside_modal: bool,
    inside_window: bool,
    painted: bool,
    fill_h: f32,
    fill_full: bool,
}

impl F18Btn {
    fn ok(&self) -> bool {
        self.inside_modal && self.inside_window && self.painted && self.fill_full
    }
    fn json(&self) -> Value {
        json!({"rect": f18_rect_json(self.rect), "inside_modal": self.inside_modal,
               "inside_window": self.inside_window, "painted": self.painted,
               "fill_h": self.fill_h, "fill_full": self.fill_full})
    }
}

/// Footer button in the modal: Button node nearest the modal centre, painted
/// label text inside its rect, painted fill rect (ACCENT for the primary,
/// RAISED for the secondary) matching the node rect and not cut by its clip.
fn f18_footer_btn(h: &KHarness, modal: egui::Rect, label: &str, accent: bool) -> Option<F18Btn> {
    let (texts, rects) = f18_shapes(h);
    let win = h.ctx.content_rect();
    let mut rc: Option<egui::Rect> = None;
    for n in h.query_all_by_label(label) {
        let an = n.accesskit_node();
        if !format!("{:?}", an.role()).contains("Button") {
            continue;
        }
        let r = n.rect();
        if !modal.expand(40.0).contains(r.center()) {
            continue;
        }
        rc = Some(r);
        break;
    }
    let rc = rc?;
    let inside_modal = f18_inside(rc, modal, 1.5);
    let inside_window = f18_inside(rc, win, 0.5);
    let painted = texts
        .iter()
        .any(|(t, r)| t.trim() == label && rc.expand(3.0).contains(r.center()));
    let fill = rects.iter().find(|s| {
        (if accent { f18_is_accent(s.fill) } else { f18_is_raised(s.fill) })
            && (s.rect.min.x - rc.min.x).abs() <= 5.0
            && (s.rect.max.x - rc.max.x).abs() <= 5.0
            && (s.rect.min.y - rc.min.y).abs() <= 5.0
            && (s.rect.max.y - rc.max.y).abs() <= 5.0
    });
    let fill_h = fill.map(|s| s.rect.height()).unwrap_or(0.0);
    let fill_full = fill.map(|s| s.clip.contains_rect(s.rect)).unwrap_or(false);
    Some(F18Btn { rect: rc, inside_modal, inside_window, painted, fill_h, fill_full })
}

fn f18_click(h: &mut KHarness, label: &str, area: Option<egui::Rect>) -> bool {
    let mut hit = false;
    for n in h.query_all_by_label(label) {
        let an = n.accesskit_node();
        if !format!("{:?}", an.role()).contains("Button") {
            continue;
        }
        if let Some(a) = area {
            if !a.expand(3.0).contains(n.rect().center()) {
                continue;
            }
        }
        if an.is_disabled() {
            continue;
        }
        n.click();
        hit = true;
        break;
    }
    if hit {
        h.run();
    }
    hit
}

fn f18_click_modal(h: &mut KHarness, modal: egui::Rect, label: &str) -> bool {
    let win = h.ctx.content_rect();
    let _ = win;
    f18_click(h, label, Some(modal))
}

/// Hover the point; step frames until a painted or a11y text contains `needle`.
fn f18_hover_until(h: &mut KHarness, at: egui::Pos2, needle: &str, max_steps: usize) -> bool {
    h.hover_at(at);
    for _ in 0..max_steps {
        h.step();
        let (texts, _) = f18_shapes(h);
        if texts.iter().any(|(t, _)| t.contains(needle)) || has_label_contains(h, needle) {
            h.run();
            return true;
        }
    }
    h.run();
    false
}

fn f18_move_away(h: &mut KHarness) {
    h.hover_at(egui::pos2(2.0, 2.0));
    for _ in 0..5 {
        h.step();
    }
    h.run();
}

struct F18Card {
    card: Option<egui::Rect>,
    vp: egui::Rect,
    title: Option<egui::Rect>,
    hint: Option<egui::Rect>,
    import: Option<egui::Rect>,
    entry: Option<egui::Rect>,
    add: Option<egui::Rect>,
    chips: Option<egui::Rect>,
    formats: Option<egui::Rect>,
    logo: Option<egui::Rect>,
    chip_rects: Vec<(String, egui::Rect)>,
}

fn f18_measure_card(h: &KHarness) -> F18Card {
    let vp = f8_viewport(h);
    let card = f18_card(h, vp);
    let scope = card;
    let title = f18_label_rect(h, "Start a model", scope);
    let hint = f18_label_rect(h, "Import a model or drop a file here", scope);
    let import = f18_button(h, "Import a model…", scope).map(|(r, _, _)| r)
        .or_else(|| f18_label_rect(h, "Import a model…", scope));
    let entry = f18_button(h, F18_LABEL, scope).map(|(r, _, _)| r);
    let add = f18_label_rect(h, "Add primitive", scope);
    let formats = f18_label_rect(h, "STL · OBJ · PLY · 3MF · .fettle", scope);
    let logo = f18_label_rect(h, "Fettle", scope);
    let mut chip_rects = Vec::new();
    for c in F18_CHIPS {
        if let Some((r, _, _)) = f18_button(h, c, scope) {
            chip_rects.push(((*c).to_string(), r));
        }
    }
    let chips = if chip_rects.is_empty() {
        None
    } else {
        let mut u = chip_rects[0].1;
        for (_, r) in &chip_rects[1..] {
            u = u.union(*r);
        }
        Some(u)
    };
    F18Card { card, vp, title, hint, import, entry, add, chips, formats, logo, chip_rects }
}

impl F18Card {
    fn rows(&self) -> Vec<(&'static str, egui::Rect)> {
        let mut v = Vec::new();
        if let Some(r) = self.logo { v.push(("logo", r)); }
        if let Some(r) = self.title { v.push(("title", r)); }
        if let Some(r) = self.hint { v.push(("hint", r)); }
        if let Some(r) = self.import { v.push(("import", r)); }
        if let Some(r) = self.entry { v.push(("entry", r)); }
        if let Some(r) = self.add { v.push(("add_primitive", r)); }
        if let Some(r) = self.chips { v.push(("chips", r)); }
        if let Some(r) = self.formats { v.push(("formats", r)); }
        v
    }
    fn rows_json(&self) -> Value {
        let rows: Vec<Value> = self.rows().iter()
            .map(|(k, r)| json!({"row": k, "rect": f18_rect_json(*r)})).collect();
        json!({"card": self.card.map(f18_rect_json), "viewport": f18_rect_json(self.vp),
               "rows": rows, "chips": self.chip_rects.iter()
                   .map(|(c, r)| json!({"chip": c, "rect": f18_rect_json(*r)})).collect::<Vec<_>>()})
    }
}

fn f18_rects_overlap(a: egui::Rect, b: egui::Rect) -> f32 {
    let v = (a.max.y.min(b.max.y) - a.min.y.max(b.min.y)).min(a.max.x.min(b.max.x) - a.min.x.max(b.min.x));
    v.max(0.0)
}

fn f18_overlaps(rows: &[(&'static str, egui::Rect)]) -> Vec<Value> {
    let mut out = Vec::new();
    for i in 0..rows.len() {
        for j in (i + 1)..rows.len() {
            let ov = f18_rects_overlap(rows[i].1, rows[j].1);
            if ov > 0.5 {
                out.push(json!({"a": rows[i].0, "b": rows[j].0, "overlap_px": ov}));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Case 1 — ui_fix18_start_card_lithophane_entry
// ---------------------------------------------------------------------------
pub fn start_card_lithophane_entry(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix18_entry");
    let mut sizes_json = Vec::new();
    for &(w, h) in &[(1280.0f32, 800.0f32), (960.0f32, 600.0f32)] {
        let tag = format!("{}x{}", w as i32, h as i32);
        let mut cfg = f8_harness(dir.join(format!("settings_entry_{tag}.json")), w, h);
        cfg.run();
        let vp = f8_viewport(&cfg);
        let card = f18_measure_card(&cfg);
        let expect_w = if w == 1280.0 { 440.0 } else { 408.0 };

        let empty = cfg.state().dialog.is_none() && cfg.state().scene().objects.is_empty();
        let card_visible = card.card.is_some()
            && card.title.is_some()
            && has_label(&cfg, "Start a model");
        let (texts0, _) = f18_shapes(&cfg);
        let title_painted = card.card.map(|c| {
            !f18_text_rects(&texts0, "Start a model", c).is_empty()
        }).unwrap_or(false);
        f18_chk(
            r,
            &format!("f18_{tag}_card_visible_empty_scene"),
            empty && card_visible && title_painted,
            Some(json!({"empty_scene": empty, "card": card.card.map(f18_rect_json),
                        "title": card.title.map(f18_rect_json), "title_painted": title_painted,
                        "dialog": f18_dialog_json(&cfg)})),
        );

        // Card geometry (UX_DELTA §2): 440×264 / 408×264, centred x, anchor 46 %.
        let anchor_y = vp.top() + vp.height() * F18_ANCHOR;
        let (rect_ok, rect_detail) = match card.card {
            Some(c) => {
                let ok = (c.width() - expect_w).abs() <= 2.0
                    && (c.height() - F18_CARD_H).abs() <= 2.0
                    && (c.center().x - vp.center().x).abs() <= 2.0
                    && (c.center().y - anchor_y).abs() <= 3.0
                    && f18_inside(c, vp, 1.0);
                (ok, json!({"card": f18_rect_json(c),
                            "want_w": expect_w, "got_w": c.width(),
                            "want_h": F18_CARD_H, "got_h": c.height(),
                            "center_x": c.center().x, "vp_center_x": vp.center().x,
                            "center_y": c.center().y, "anchor_y": anchor_y,
                            "inside_viewport": f18_inside(c, vp, 1.0)}))
            }
            None => (false, json!({"card": null})),
        };
        f18_chk(r, &format!("f18_{tag}_card_rect_440x264_or_408x264_46pct"), rect_ok, Some(rect_detail));

        // Existing labels/copy still present and painted inside the card.
        let mut missing = Vec::new();
        for lab in F18_EXISTING_TEXT {
            if !has_label(&cfg, lab) {
                missing.push(format!("a11y:{lab}"));
            }
            if let Some(c) = card.card {
                if f18_text_rects(&texts0, lab, c).is_empty() {
                    missing.push(format!("painted:{lab}"));
                }
            }
        }
        if !has_label(&cfg, "Fettle") {
            missing.push("a11y:Fettle".into());
        }
        let chips_missing: Vec<&str> = F18_CHIPS
            .iter()
            .filter(|c| !card.chip_rects.iter().any(|(n, _)| n == *c))
            .copied()
            .collect();
        f18_chk(
            r,
            &format!("f18_{tag}_existing_rows_labels_unchanged"),
            missing.is_empty() && chips_missing.is_empty() && card.chip_rects.len() == 6,
            Some(json!({"missing": missing, "chips_missing": chips_missing,
                        "chips": card.chip_rects.len()})),
        );

        // Entry button: Button role, exact accessible name, rect inside card
        // and viewport, painted single-line label inside its rect.
        let entry_node = f18_button(&cfg, F18_LABEL, card.card);
        let entry_ok = match (entry_node.clone(), card.card) {
            (Some((er, disabled, role)), Some(c)) => {
                let painted = f18_text_rects(&texts0, F18_LABEL, er);
                let single_line = painted.len() == 1
                    && painted.iter().all(|t| t.height() <= 22.0 && f18_inside(*t, er, 3.0));
                let ok = role == "Button"
                    && !disabled
                    && f18_inside(er, c, 1.0)
                    && f18_inside(er, vp, 1.0)
                    && single_line;
                (ok, json!({"role": role, "disabled": disabled, "rect": f18_rect_json(er),
                            "painted_rects": painted.iter().map(|t| f18_rect_json(*t)).collect::<Vec<_>>(),
                            "painted_count": painted.len(), "single_line": single_line,
                            "inside_card": f18_inside(er, c, 1.0),
                            "inside_viewport": f18_inside(er, vp, 1.0)}))
            }
            _ => (false, json!({"entry_node": entry_node.is_some(), "card": card.card.is_some(),
                                "dialog": f18_dialog_json(&cfg)})),
        };
        f18_chk(r, &format!("f18_{tag}_entry_button_a11y_painted_single_line"), entry_ok.0, Some(entry_ok.1));

        // Entry button style: 176×32 RAISED fill (not accent), centred;
        // `Import a model…` stays the single ACCENT primary in the card.
        let style_ok = match (card.entry, card.import, card.card) {
            (Some(er), Some(ir), Some(c)) => {
                let (_, rects0) = f18_shapes(&cfg);
                let raised = rects0.iter().find(|s| f18_is_raised(s.fill)
                    && (s.rect.min.x - er.min.x).abs() <= 4.0 && (s.rect.max.x - er.max.x).abs() <= 4.0
                    && (s.rect.min.y - er.min.y).abs() <= 4.0 && (s.rect.max.y - er.max.y).abs() <= 4.0);
                let accent_on_entry = rects0.iter().any(|s| f18_is_accent(s.fill)
                    && s.rect.intersects(er.shrink(2.0)));
                let accent_btns: Vec<egui::Rect> = rects0.iter()
                    .filter(|s| f18_is_accent(s.fill) && s.rect.width() >= 100.0
                        && s.rect.height() >= 28.0 && s.rect.height() <= 36.0
                        && f18_inside(s.rect, c, 2.0))
                    .map(|s| s.rect).collect();
                let ok = (er.width() - F18_ENTRY_W).abs() <= 2.0
                    && (er.height() - F18_ENTRY_H).abs() <= 2.0
                    && raised.map(|s| s.clip.contains_rect(s.rect)).unwrap_or(false)
                    && !accent_on_entry
                    && accent_btns.len() == 1
                    && (accent_btns[0].center().x - ir.center().x).abs() <= 4.0
                    && (er.center().x - vp.center().x).abs() <= 2.0;
                (ok, json!({"entry_rect": f18_rect_json(er),
                            "raised_fill": raised.map(|s| f18_rect_json(s.rect)),
                            "raised_fill_unclipped": raised.map(|s| s.clip.contains_rect(s.rect)),
                            "accent_touches_entry": accent_on_entry,
                            "accent_button_fills_in_card": accent_btns.len(),
                            "import_rect": f18_rect_json(ir),
                            "entry_center_x": er.center().x, "vp_center_x": vp.center().x}))
            }
            _ => (false, json!({"entry": card.entry.map(f18_rect_json),
                                "import": card.import.map(f18_rect_json)})),
        };
        f18_chk(r, &format!("f18_{tag}_entry_secondary_176x32_single_primary"), style_ok.0, Some(style_ok.1));

        // Placement: entry directly under Import, 6 px gap, above Add primitive.
        let placement_ok = match (card.entry, card.import, card.add) {
            (Some(er), Some(ir), Some(ar)) => {
                let gap = er.top() - ir.bottom();
                let ok = (gap - F18_IMPORT_ENTRY_GAP).abs() <= 1.5
                    && (er.center().x - ir.center().x).abs() <= 2.0
                    && ar.top() > er.bottom() - 1.0;
                (ok, json!({"import": f18_rect_json(ir), "entry": f18_rect_json(er),
                            "add_primitive": f18_rect_json(ar), "gap_px": gap,
                            "want_gap_px": F18_IMPORT_ENTRY_GAP,
                            "entry_center_x": er.center().x, "import_center_x": ir.center().x}))
            }
            _ => (false, json!({"entry": card.entry.map(f18_rect_json),
                                "import": card.import.map(f18_rect_json),
                                "add_primitive": card.add.map(f18_rect_json)})),
        };
        f18_chk(r, &format!("f18_{tag}_entry_under_import_6px_above_add_primitive"), placement_ok.0, Some(placement_ok.1));

        // Layout: every row inside the inner content rect (card shrunk 24×16)
        // and the viewport, no two rows overlap, order preserved, formats last.
        let rows = card.rows();
        let (layout_ok, layout_detail) = match card.card {
            Some(c) => {
                let inner = c.shrink2(egui::vec2(24.0, 16.0));
                let margins_min = rows.iter()
                    .map(|(_, r0)| (r0.min.x - c.min.x).min(c.max.x - r0.max.x)
                        .min(r0.min.y - c.min.y).min(c.max.y - r0.max.y))
                    .fold(f32::INFINITY, f32::min);
                let outside_inner: Vec<&str> = rows.iter()
                    .filter(|(_, r0)| !f18_inside(*r0, inner, 1.0))
                    .map(|(k, _)| *k).collect();
                let outside_vp: Vec<&str> = rows.iter()
                    .filter(|(_, r0)| !f18_inside(*r0, vp, 0.0))
                    .map(|(k, _)| *k).collect();
                let overlaps = f18_overlaps(&rows);
                let order_ok = card.logo.map(|l| l.top() < card.title.map(|t| t.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.title.map(|t| t.top() < card.hint.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.hint.map(|t| t.top() < card.import.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.import.map(|t| t.top() < card.entry.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.entry.map(|t| t.top() < card.add.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.add.map(|t| t.top() < card.chips.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false)
                    && card.chips.map(|t| t.top() < card.formats.map(|x| x.top()).unwrap_or(f32::MAX)).unwrap_or(false);
                let formats_last = card.formats.map(|f| rows.iter().all(|(k, r0)| *k == "formats" || r0.bottom() <= f.bottom() + 0.5))
                    .unwrap_or(false);
                let chips_one_row = !card.chip_rects.is_empty() && card.chip_rects.iter().all(|(_, r0)|
                    (r0.center().y - card.chips.map(|u| u.center().y).unwrap_or(-1.0)).abs() <= 2.0);
                let ok = outside_inner.is_empty() && outside_vp.is_empty() && overlaps.is_empty()
                    && order_ok && formats_last && chips_one_row && margins_min >= 8.0;
                (ok, json!({"card": f18_rect_json(c), "inner": f18_rect_json(inner),
                            "outside_inner": outside_inner, "outside_viewport": outside_vp,
                            "overlaps": overlaps, "order_ok": order_ok,
                            "formats_last": formats_last, "chips_one_row": chips_one_row,
                            "min_margin_to_card_px": margins_min,
                            "rows": rows.iter().map(|(k, r0)| json!({"row": k, "rect": f18_rect_json(*r0)})).collect::<Vec<_>>()}))
            }
            None => (false, json!({"card": null})),
        };
        f18_chk(r, &format!("f18_{tag}_rows_inside_card_no_overlap_formats_last"), layout_ok, Some(layout_detail));

        // Tooltip on hover only; accessible name stays the label.
        let tip_absent_before = !has_label_contains(&cfg, F18_TOOLTIP)
            && !texts0.iter().any(|(t, _)| t.contains(F18_TOOLTIP));
        let mut tip_seen = false;
        let mut tip_painted: Vec<String> = Vec::new();
        if let Some(er) = card.entry {
            tip_seen = f18_hover_until(&mut cfg, er.center(), F18_TOOLTIP, 90);
            let (texts1, _) = f18_shapes(&cfg);
            tip_painted = texts1.iter().filter(|(t, _)| t.contains("lithophane from") || t.contains("(PNG)"))
                .map(|(t, _)| t.clone()).collect();
            f18_move_away(&mut cfg);
        }
        let (texts2, _) = f18_shapes(&cfg);
        let tip_after_away = texts2.iter().any(|(t, _)| t.contains(F18_TOOLTIP)) || has_label_contains(&cfg, F18_TOOLTIP);
        let tip_a11y_button = cfg.query_all_by_label(F18_TOOLTIP)
            .any(|n| format!("{:?}", n.accesskit_node().role()).contains("Button"));
        f18_chk(
            r,
            &format!("f18_{tag}_tooltip_hover_only_exact_copy"),
            tip_absent_before && tip_seen && !tip_after_away && !tip_a11y_button,
            Some(json!({"expected": F18_TOOLTIP, "absent_before_hover": tip_absent_before,
                        "seen_on_hover": tip_seen, "painted_on_hover": tip_painted,
                        "still_present_after_move_away": tip_after_away,
                        "tooltip_is_button_a11y_name": tip_a11y_button})),
        );

        // Tab order: focus Import, Tab -> entry; Entry focus + Enter / Space activates.
        let mut tab_ok = false;
        let mut tab_detail = json!({"import": card.import.map(f18_rect_json),
                                    "entry": card.entry.map(f18_rect_json)});
        if card.import.is_some() && card.entry.is_some() {
            for n in cfg.query_all_by_label("Import a model…") {
                if format!("{:?}", n.accesskit_node().role()).contains("Button")
                    && card.card.map(|c| c.expand(3.0).contains(n.rect().center())).unwrap_or(false) {
                    n.focus();
                    break;
                }
            }
            cfg.run();
            let f0 = f18_focused_label(&cfg);
            cfg.key_press(egui::Key::Tab);
            cfg.run();
            let f1 = f18_focused_label(&cfg);
            tab_ok = f0.as_deref() == Some("Import a model…") && f1.as_deref() == Some(F18_LABEL);
            tab_detail = json!({"focused_after_focus_import": f0, "focused_after_tab": f1,
                                "expected": F18_LABEL});
        }
        f18_chk(r, &format!("f18_{tag}_tab_order_after_import"), tab_ok, Some(tab_detail));

        let mut enter_ok = false;
        let mut space_ok = false;
        let mut kb_detail = json!({});
        {
            // focus via AccessKit action, Enter opens the dialog
            for n in cfg.query_all_by_label(F18_LABEL) {
                if format!("{:?}", n.accesskit_node().role()).contains("Button") {
                    n.focus();
                    break;
                }
            }
            cfg.run();
            let focused = f18_focused_label(&cfg);
            let focused_is_entry = focused.as_deref() == Some(F18_LABEL);
            cfg.key_press(egui::Key::Enter);
            cfg.run();
            enter_ok = focused_is_entry && f18_is_litho(&cfg) && f18_defaults_ok(&cfg);
            let after_enter = f18_dialog_json(&cfg);
            // close via Cancel (if open) and test Space on the focused entry
            if f18_is_litho(&cfg) {
                if let Some(m) = f18_modal(&cfg) {
                    f18_click_modal(&mut cfg, m, "Cancel");
                }
            }
            let back_at_card = f18_card(&cfg, vp).is_some() && has_label(&cfg, "Start a model");
            let mut focused2 = None;
            if f18_is_litho(&cfg) || !back_at_card {
                kb_detail = json!({"focused": focused, "focused_is_entry": focused_is_entry,
                                   "after_enter": after_enter, "back_at_card": back_at_card});
            } else {
                for n in cfg.query_all_by_label(F18_LABEL) {
                    if format!("{:?}", n.accesskit_node().role()).contains("Button") {
                        n.focus();
                        break;
                    }
                }
                cfg.run();
                focused2 = f18_focused_label(&cfg);
                cfg.key_press(egui::Key::Space);
                cfg.run();
                space_ok = focused2.as_deref() == Some(F18_LABEL) && f18_is_litho(&cfg) && f18_defaults_ok(&cfg);
                kb_detail = json!({"focused": focused, "focused_is_entry": focused_is_entry,
                                   "after_enter": after_enter,
                                   "focused_for_space": focused2, "after_space": f18_dialog_json(&cfg)});
            }
        }
        f18_chk(r, &format!("f18_{tag}_keyboard_enter_and_space_activate"),
                enter_ok && space_ok, Some(kb_detail));

        // Ensure the dialog is closed before the click test; reopen from the card fresh.
        if f18_is_litho(&cfg) {
            if let Some(m) = f18_modal(&cfg) {
                f18_click_modal(&mut cfg, m, "Cancel");
            } else {
                cfg.key_press(egui::Key::Escape);
                cfg.run();
            }
        }
        let card_now = f18_measure_card(&cfg);
        let clicked = f18_click(&mut cfg, F18_LABEL, card_now.card);
        let modal = f18_modal(&cfg);
        let defaults = f18_defaults_ok(&cfg);
        let dialog_title = has_label(&cfg, "Image to Lithophane");
        let (texts3, _) = f18_shapes(&cfg);
        let card_hidden = card_now.card.map(|c0| {
            f18_text_rects(&texts3, "Start a model", c0).is_empty() && f18_card(&cfg, vp).is_none()
        }).unwrap_or(false) && !has_label(&cfg, "Start a model");
        let footer_ok = match modal {
            Some(m) => {
                let c = f18_footer_btn(&cfg, m, "Create", true);
                let x = f18_footer_btn(&cfg, m, "Cancel", false);
                (c.as_ref().map(|b| b.ok()).unwrap_or(false), x.as_ref().map(|b| b.ok()).unwrap_or(false))
            }
            None => (false, false),
        };
        f18_chk(
            r,
            &format!("f18_{tag}_click_entry_opens_lithophane_defaults"),
            clicked && f18_is_litho(&cfg) && defaults && dialog_title && card_hidden
                && footer_ok.0 && footer_ok.1,
            Some(json!({"clicked": clicked, "dialog": f18_dialog_json(&cfg), "defaults_ok": defaults,
                        "dialog_title_present": dialog_title, "card_hidden_under_dialog": card_hidden,
                        "modal": modal.map(f18_rect_json),
                        "create_ok": footer_ok.0, "cancel_ok": footer_ok.1})),
        );

        // Close the dialog -> card returns; Modify ▸ Image to Lithophane… unchanged.
        if let Some(m) = f18_modal(&cfg) {
            f18_click_modal(&mut cfg, m, "Cancel");
        }
        let card_back = f18_measure_card(&cfg).card.is_some() && has_label(&cfg, "Start a model");
        let menu_opened = f6_open_dialog_via_menu(&mut cfg, "Image to Lithophane…", "Image to Lithophane");
        f18_chk(
            r,
            &format!("f18_{tag}_menu_path_unchanged_same_defaults"),
            card_back && menu_opened && f18_is_litho(&cfg) && f18_defaults_ok(&cfg),
            Some(json!({"card_back_after_cancel": card_back, "menu_opened": menu_opened,
                        "dialog": f18_dialog_json(&cfg)})),
        );

        sizes_json.push(json!({"size": tag,
            "rows": card.rows_json(),
            "flags": {"card": card.card.map(f18_rect_json),
                      "import": card.import.map(f18_rect_json),
                      "entry": card.entry.map(f18_rect_json)}}));
    }
    r.data = json!({"sizes": sizes_json, "label": F18_LABEL, "tooltip": F18_TOOLTIP,
                    "card_h": F18_CARD_H, "entry_size": [F18_ENTRY_W, F18_ENTRY_H]});
}

// ---------------------------------------------------------------------------
// Case 2 — ui_fix18_start_card_lithophane_flow
// ---------------------------------------------------------------------------
fn f18_pump_until_created(h: &mut KHarness, max_s: f64) -> (bool, f64, usize) {
    let t0 = Instant::now();
    let mut steps = 0usize;
    let mut idle = 0usize;
    while t0.elapsed().as_secs_f64() < max_s {
        h.step();
        steps += 1;
        let busy = h.state().is_busy();
        let objs = h.state().scene().objects.len();
        if !busy && objs >= 1 && h.state().dialog.is_none() {
            break;
        }
        // No operation was dispatched at all (e.g. the Create click never
        // happened): stop after a short grace instead of waiting max_s.
        if !busy && objs == 0 && h.state().dialog.is_none() {
            idle += 1;
            if idle >= 8 {
                break;
            }
        } else {
            idle = 0;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    h.run();
    (h.state().scene().objects.len() == 1 && h.state().dialog.is_none(),
     t0.elapsed().as_secs_f64(), steps)
}

pub fn start_card_lithophane_flow(r: &mut HarnessReport, out_dir: &Path) {
    let dir = f6_abs(out_dir, "fix18_flow");
    let png = dir.join("gray8.png");
    let png_ok = f6_write_gray_png(&png, 8, 8);
    let png_s = png.to_string_lossy().into_owned();
    let bad_s = "/nonexistent/fettle-fix12-missing.png".to_string();
    let mut sizes_json = Vec::new();
    for &(w, h) in &[(1280.0f32, 800.0f32), (960.0f32, 600.0f32)] {
        let tag = format!("{}x{}", w as i32, h as i32);
        let mut harness = f8_harness(dir.join(format!("settings_flow_{tag}.json")), w, h);
        harness.run();
        let vp = f8_viewport(&harness);
        let d0 = harness.state().scene_digest();
        let tris0 = harness.state().scene().objects.iter().map(|o| o.mesh.tris.len()).sum::<usize>();

        // 1. empty start card with the entry
        let card0 = f18_measure_card(&harness);
        let start_ok = has_label(&harness, "Start a model")
            && card0.card.is_some()
            && card0.entry.is_some()
            && harness.state().scene().objects.is_empty()
            && harness.state().dialog.is_none();
        f18_chk(
            r,
            &format!("f18_flow_{tag}_start_empty_card_with_entry"),
            start_ok,
            Some(json!({"card": card0.card.map(f18_rect_json), "entry": card0.entry.map(f18_rect_json),
                        "objects": harness.state().scene().objects.len(),
                        "dialog": f18_dialog_json(&harness)})),
        );

        // 2. click entry -> dialog, defaults, card not painted behind it
        let clicked = f18_click(&mut harness, F18_LABEL, card0.card);
        let modal1 = f18_modal(&harness);
        let (texts1, _) = f18_shapes(&harness);
        let card_hidden1 = card0.card.map(|c| f18_text_rects(&texts1, "Start a model", c).is_empty()
            && f18_card(&harness, vp).is_none()).unwrap_or(false)
            && !has_label(&harness, "Start a model");
        let footer1 = modal1.map(|m| {
            (f18_footer_btn(&harness, m, "Create", true).map(|b| b.ok()).unwrap_or(false),
             f18_footer_btn(&harness, m, "Cancel", false).map(|b| b.ok()).unwrap_or(false))
        }).unwrap_or((false, false));
        f18_chk(
            r,
            &format!("f18_flow_{tag}_entry_opens_dialog_card_hidden"),
            clicked && f18_is_litho(&harness) && f18_defaults_ok(&harness)
                && modal1.is_some() && card_hidden1 && footer1.0 && footer1.1,
            Some(json!({"clicked": clicked, "dialog": f18_dialog_json(&harness),
                        "modal": modal1.map(f18_rect_json), "card_hidden": card_hidden1,
                        "footer_create_ok": footer1.0, "footer_cancel_ok": footer1.1})),
        );

        // 3. Cancel -> dialog closed, scene unchanged (0 objects), card back, status
        let cancelled = modal1.map(|m| f18_click_modal(&mut harness, m, "Cancel")).unwrap_or(false);
        harness.run();
        let card_after_cancel = f18_measure_card(&harness);
        let status1 = harness.state().status_message().to_string();
        let cancel_ok = cancelled
            && harness.state().dialog.is_none()
            && harness.state().scene().objects.is_empty()
            && harness.state().scene_digest() == d0
            && harness.state().engine().undo_depth() == 0
            && status1 == "Cancelled. Scene unchanged."
            && has_label(&harness, "Start a model")
            && card_after_cancel.card.is_some()
            && card_after_cancel.entry.is_some();
        f18_chk(
            r,
            &format!("f18_flow_{tag}_cancel_returns_card_scene_unchanged"),
            cancel_ok,
            Some(json!({"cancelled": cancelled, "dialog": f18_dialog_json(&harness),
                        "objects": harness.state().scene().objects.len(),
                        "digest_same": harness.state().scene_digest() == d0,
                        "undo_depth": harness.state().engine().undo_depth(),
                        "status": status1,
                        "card": card_after_cancel.card.map(f18_rect_json),
                        "entry": card_after_cancel.entry.map(f18_rect_json)})),
        );

        // 4a. entry again -> invalid image path -> inline error, dialog stays
        //     open, card hidden, footer inside the modal + painted + full fill
        let clicked2 = f18_click(&mut harness, F18_LABEL, card_after_cancel.card);
        let filled_bad = fill_field(&mut harness, "Image file", &bad_s);
        let modal2 = f18_modal(&harness);
        let created_bad = modal2.map(|m| f18_click_modal(&mut harness, m, "Create")).unwrap_or(false);
        harness.run();
        let modal3 = f18_modal(&harness);
        let err_json = f18_dialog_json(&harness);
        let err_text = err_json["error"].as_str().unwrap_or("").to_string();
        let (texts_err, _) = f18_shapes(&harness);
        let err_painted = modal3.map(|m| texts_err.iter()
            .any(|(t, r0)| t.contains("Cannot read image") && m.expand(2.0).contains(r0.center())))
            .unwrap_or(false);
        let card_hidden_err = !has_label(&harness, "Start a model") && f18_card(&harness, vp).is_none();
        let footer_err = modal3.map(|m| {
            (f18_footer_btn(&harness, m, "Create", true),
             f18_footer_btn(&harness, m, "Cancel", false))
        });
        let footer_err_ok = footer_err.as_ref().map(|(c, x)|
            c.as_ref().map(|b| b.ok()).unwrap_or(false) && x.as_ref().map(|b| b.ok()).unwrap_or(false))
            .unwrap_or(false);
        f18_chk(
            r,
            &format!("f18_flow_{tag}_invalid_image_inline_error_footer_inside_modal"),
            clicked2 && filled_bad && created_bad && f18_is_litho(&harness)
                && err_text.contains("Cannot read image") && err_text.contains("no such file")
                && err_painted && card_hidden_err && footer_err_ok
                && harness.state().scene().objects.is_empty(),
            Some(json!({"clicked": clicked2, "filled_field": filled_bad, "clicked_create": created_bad,
                        "dialog": err_json, "error_painted_in_modal": err_painted,
                        "card_hidden": card_hidden_err,
                        "create": footer_err.as_ref().and_then(|(c, _)| c.as_ref().map(|b| b.json())),
                        "cancel": footer_err.as_ref().and_then(|(_, x)| x.as_ref().map(|b| b.json())),
                        "objects": harness.state().scene().objects.len()})),
        );

        // 4b. valid image but Max thickness 0.5 < Min 0.8 -> inline error
        let filled_img = fill_field(&mut harness, "Image file", &png_s);
        let filled_max = fill_field(&mut harness, "Max thickness (mm)", "0.5");
        let modal4 = f18_modal(&harness);
        let created_thin = modal4.map(|m| f18_click_modal(&mut harness, m, "Create")).unwrap_or(false);
        harness.run();
        let thin_json = f18_dialog_json(&harness);
        let thin_err = thin_json["error"].as_str().unwrap_or("").to_string();
        let (texts_thin, _) = f18_shapes(&harness);
        let thin_painted = f18_modal(&harness).map(|m| texts_thin.iter()
            .any(|(t, r0)| t.contains("Max thickness") && m.expand(2.0).contains(r0.center())
                && t.contains("greater")))
            .unwrap_or(false);
        f18_chk(
            r,
            &format!("f18_flow_{tag}_invalid_thickness_inline_error"),
            png_ok && filled_img && filled_max && created_thin && f18_is_litho(&harness)
                && thin_err == "Max thickness must be greater than min thickness."
                && thin_painted && harness.state().scene().objects.is_empty(),
            Some(json!({"png_ok": png_ok, "filled_image": filled_img, "filled_max": filled_max,
                        "clicked_create": created_thin, "dialog": thin_json,
                        "error_painted_in_modal": thin_painted,
                        "objects": harness.state().scene().objects.len()})),
        );

        // 5. valid PNG + Max 3.0 + Create -> 1 object, dialog closed, card gone
        let fixed_max = fill_field(&mut harness, "Max thickness (mm)", "3.0");
        let modal5 = f18_modal(&harness);
        let clicked_create = modal5.map(|m| f18_click_modal(&mut harness, m, "Create")).unwrap_or(false);
        let (created, wall_s, steps) = f18_pump_until_created(&mut harness, 120.0);
        let objs_after = harness.state().scene().objects.clone();
        let obj_name = objs_after.first().map(|o| o.name.clone()).unwrap_or_default();
        let obj_tris = objs_after.first().map(|o| o.mesh.tris.len()).unwrap_or(0);
        let status2 = harness.state().status_message().to_string();
        let (texts5, _) = f18_shapes(&harness);
        let card_after_create = f18_measure_card(&harness);
        let card_gone = card_after_create.card.is_none()
            && !texts5.iter().any(|(t, _)| t.trim() == "Start a model")
            && !has_label(&harness, "Start a model")
            && card0.card.map(|c| f18_text_rects(&texts5, "Start a model", c).is_empty()).unwrap_or(true);
        let panel_label = has_label(&harness, "Lithophane 1");
        f18_chk(
            r,
            &format!("f18_flow_{tag}_valid_png_create_adds_object_card_gone"),
            png_ok && fixed_max && clicked_create && created
                && objs_after.len() == 1 && obj_name == "Lithophane 1" && obj_tris > 1000
                && (status2.starts_with("Lithophane \"Lithophane 1\" from ") || status2.contains("Lithophane"))
                && card_gone && panel_label && harness.state().dialog.is_none(),
            Some(json!({"png_ok": png_ok, "fixed_max": fixed_max, "clicked_create": clicked_create,
                        "created": created, "wall_s": wall_s, "steps": steps,
                        "objects": objs_after.len(), "name": obj_name, "tris": obj_tris,
                        "status": status2, "card_gone": card_gone,
                        "objects_panel_label": panel_label,
                        "dialog": f18_dialog_json(&harness)})),
        );

        // 6. undo -> empty scene, start card back
        harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        harness.run();
        let card_undo = f18_measure_card(&harness);
        f18_chk(
            r,
            &format!("f18_flow_{tag}_undo_restores_empty_card"),
            harness.state().scene().objects.is_empty()
                && harness.state().scene_digest() == d0
                && has_label(&harness, "Start a model")
                && card_undo.card.is_some()
                && card_undo.entry.is_some(),
            Some(json!({"objects": harness.state().scene().objects.len(),
                        "digest_same": harness.state().scene_digest() == d0,
                        "card": card_undo.card.map(f18_rect_json),
                        "entry": card_undo.entry.map(f18_rect_json),
                        "tris_initial": tris0})),
        );

        sizes_json.push(json!({"size": tag, "png": png_s}));
    }
    r.data = json!({"png": png_s, "bad_path": bad_s, "sizes": sizes_json});
}
