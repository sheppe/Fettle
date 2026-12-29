// SPDX-License-Identifier: MIT
//! DR12-T2: the empty-scene start card's lithophane entry, its geometry and
//! the full start-card → Image to Lithophane → empty scene flow.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp, LithophaneDlg};
use std::path::{Path, PathBuf};

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::vec2(w, h))
        .build_eframe(|_cc| FettleApp::with_options(AppOptions::default()))
}

fn painted_rects(h: &Harness<'static, FettleApp>) -> Vec<egui::Rect> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<egui::Rect>) {
        match s {
            egui::epaint::Shape::Rect(r) if r.fill.a() > 0 => out.push(r.rect),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn painted_texts(h: &Harness<'static, FettleApp>) -> Vec<String> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<String>) {
        match s {
            egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for cs in &h.output().shapes {
        walk(&cs.shape, &mut out);
    }
    out
}

fn card_rect(h: &Harness<'static, FettleApp>, expected_w: f32) -> egui::Rect {
    painted_rects(h)
        .into_iter()
        .filter(|r| {
            (r.width() - expected_w).abs() <= 2.0
                && (r.height() - 264.0).abs() <= 1.0
                && r.width() > 300.0
        })
        .max_by(|a, b| (a.width() * a.height()).total_cmp(&(b.width() * b.height())))
        .unwrap_or_else(|| panic!("no onboarding card near width {expected_w}"))
}

fn button_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    h.query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap_or_else(|| panic!("missing button {label:?}"))
}

fn modal_rect(h: &Harness<'static, FettleApp>, width: f32) -> egui::Rect {
    painted_rects(h)
        .into_iter()
        .filter(|r| (r.width() - width).abs() <= 4.0 && r.height() > 100.0 && r.center().x > 100.0)
        .max_by(|a, b| a.height().total_cmp(&b.height()))
        .unwrap_or_else(|| panic!("no modal near width {width}"))
}

fn union(a: egui::Rect, b: egui::Rect) -> egui::Rect {
    a.union(b)
}

fn fill_text(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    let node = h
        .query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .unwrap_or_else(|| panic!("missing text field {label:?}"));
    node.click();
    h.run();
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    h.get_by_label(label).type_text(text);
    h.run();
}

fn tmpdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fettle-fx18-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_png(path: &Path) {
    let img = image::RgbImage::from_fn(6, 6, |x, y| {
        image::Rgb([(x * 40) as u8, (y * 40) as u8, 128])
    });
    img.save(path).expect("write PNG fixture");
}

fn card_rows(h: &Harness<'static, FettleApp>) -> Vec<(&'static str, egui::Rect)> {
    let logo = union(h.get_by_label("◆").rect(), h.get_by_label("Fettle").rect());
    let chips = ["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"]
        .iter()
        .map(|l| button_node(h, l).rect())
        .reduce(union)
        .expect("chips");
    vec![
        ("logo", logo),
        ("title", h.get_by_label("Start a model").rect()),
        (
            "subtitle",
            h.get_by_label("Import a model or drop a file here").rect(),
        ),
        ("import", button_node(h, "Import a model…").rect()),
        ("lithophane", button_node(h, "Make a lithophane…").rect()),
        ("add primitive", h.get_by_label("Add primitive").rect()),
        ("chips", chips),
        (
            "formats",
            h.get_by_label("STL · OBJ · PLY · 3MF · .fettle").rect(),
        ),
    ]
}

#[test]
fn start_card_layout_at_1280x800_and_960x600() {
    for (vw, vh) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(vw, vh);
        h.run();
        let vp = h.get_by_label("Viewport").rect();
        let expected_w = 440.0f32.min((vp.width() - 32.0).max(280.0));
        let card = card_rect(&h, expected_w);
        assert!(
            (card.width() - expected_w).abs() <= 1.0,
            "{vw}×{vh}: card width {:?} != expected {expected_w}",
            card.width()
        );
        assert!(
            (card.height() - 264.0).abs() <= 0.5,
            "{vw}×{vh}: card height {:?} != 264",
            card.height()
        );
        assert!(
            vp.contains_rect(card),
            "{vw}×{vh}: card {card:?} must be inside viewport {vp:?}"
        );
        assert!(
            (card.center().x - vp.center().x).abs() <= 1.0,
            "{vw}×{vh}: card must be horizontally centred"
        );
        let anchor_y = vp.top() + vp.height() * 0.46;
        assert!(
            (card.center().y - anchor_y).abs() <= 1.0,
            "{vw}×{vh}: card center y {} != 46% anchor {anchor_y}",
            card.center().y
        );
        let content = card.shrink2(egui::vec2(24.0, 16.0));
        let rows = card_rows(&h);
        for (name, r) in &rows {
            assert!(
                content.expand(0.75).contains_rect(*r),
                "{vw}×{vh}: row {name} {r:?} outside inner content {content:?}"
            );
            assert!(
                vp.contains_rect(*r),
                "{vw}×{vh}: row {name} {r:?} outside viewport"
            );
            assert!(
                r.left() >= card.left() + 8.0
                    && r.right() <= card.right() - 8.0
                    && r.top() >= card.top() + 8.0
                    && r.bottom() <= card.bottom() - 8.0,
                "{vw}×{vh}: row {name} {r:?} within 8 px of card border {card:?}"
            );
        }
        for pair in rows.windows(2) {
            let (prev_name, prev) = pair[0];
            let (next_name, next) = pair[1];
            assert!(
                prev.bottom() <= next.top() + 0.5,
                "{vw}×{vh}: rows {prev_name} and {next_name} overlap or are out of order: {prev:?} vs {next:?}"
            );
        }
        let import = button_node(&h, "Import a model…").rect();
        let lith = button_node(&h, "Make a lithophane…").rect();
        assert!((import.width() - 176.0).abs() <= 0.5 && (import.height() - 32.0).abs() <= 0.5);
        assert!((lith.width() - 176.0).abs() <= 0.5 && (lith.height() - 32.0).abs() <= 0.5);
        assert!(
            (lith.top() - import.bottom() - 6.0).abs() <= 0.5,
            "new entry must sit 6 px under Import: import={import:?} lith={lith:?}"
        );
        assert!((lith.center().x - vp.center().x).abs() <= 1.0);
        // Chips stay one row with room to spare at 960x600.
        let chip_rects: Vec<egui::Rect> = ["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"]
            .iter()
            .map(|l| button_node(&h, l).rect())
            .collect();
        let first_y = chip_rects[0].center().y;
        for (label, r) in ["Box", "Cylinder", "Sphere", "Cone", "Torus", "Wedge"]
            .iter()
            .zip(&chip_rects)
        {
            assert!(
                (r.center().y - first_y).abs() <= 0.5,
                "{vw}×{vh}: chip {label} wrapped to another row"
            );
        }
        let span = chip_rects
            .iter()
            .map(|r| r.right())
            .fold(f32::MIN, f32::max)
            - chip_rects.iter().map(|r| r.left()).fold(f32::MAX, f32::min);
        assert!(
            content.width() - span >= 20.0,
            "{vw}×{vh}: chips span {span} leaves <20 px in inner width {}",
            content.width()
        );
        // Single-line text rows (headline/subtitle/labels).
        for (name, r) in &rows {
            if matches!(*name, "title" | "subtitle" | "add primitive" | "formats") {
                assert!(r.height() <= 24.0, "{vw}×{vh}: row {name} wrapped: {r:?}");
            }
        }
    }
}

#[test]
fn start_card_lithophane_entry_a11y_tooltip_and_keyboard() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    let node = button_node(&h, "Make a lithophane…");
    assert_eq!(node.accesskit_node().role(), egui::Role::Button);
    assert!(!node.accesskit_node().is_disabled());
    // Tooltip is hover-only and does not replace the accessible label.
    assert!(
        h.query_by_label("Make a lithophane from an image (PNG)")
            .is_none(),
        "tooltip must be hidden before hover"
    );
    assert!(
        h.query_all_by_label("Make a lithophane…")
            .filter(|n| n.accesskit_node().role() == egui::Role::Button)
            .count()
            == 1
    );
    let rect = node.rect();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(rect.center()));
    h.step();
    h.run();
    assert!(
        h.query_by_label("Make a lithophane from an image (PNG)")
            .is_some(),
        "hover tooltip must appear"
    );
    assert!(
        h.query_by_label("Make a lithophane…").is_some(),
        "accessible name must stay the label while hovering"
    );

    // Tab from Import goes immediately to the new entry, before the chips.
    let import = button_node(&h, "Import a model…");
    import.focus();
    h.run();
    assert!(
        button_node(&h, "Import a model…")
            .accesskit_node()
            .is_focused()
    );
    h.key_press(egui::Key::Tab);
    h.run();
    assert!(
        button_node(&h, "Make a lithophane…")
            .accesskit_node()
            .is_focused(),
        "Tab must land on Make a lithophane… after Import a model…"
    );
    assert!(!button_node(&h, "Box").accesskit_node().is_focused());
    h.key_press(egui::Key::Enter);
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Lithophane(_))));

    // Space also activates the focused entry on a fresh card.
    let mut hs = harness_at(1280.0, 800.0);
    hs.run();
    button_node(&hs, "Make a lithophane…").focus();
    hs.run();
    assert!(
        button_node(&hs, "Make a lithophane…")
            .accesskit_node()
            .is_focused()
    );
    hs.key_press(egui::Key::Space);
    hs.run();
    assert!(matches!(hs.state().dialog, Some(Dialog::Lithophane(_))));
}

#[test]
fn start_card_lithophane_flow_cancel_invalid_create_and_menu_defaults() {
    let mut h = harness_at(1280.0, 800.0);
    h.run();
    assert_eq!(h.state().scene().objects.len(), 0);
    assert!(painted_texts(&h).iter().any(|t| t == "Start a model"));
    button_node(&h, "Make a lithophane…").click();
    h.run();
    match h.state().dialog.clone() {
        Some(Dialog::Lithophane(d)) => assert_eq!(d, LithophaneDlg::default()),
        other => panic!("expected Lithophane dialog with shared defaults, got {other:?}"),
    }
    assert_eq!(h.state().scene().objects.len(), 0);
    // Image file is focused on open; card is not painted behind the modal.
    let image = h
        .query_all_by_label("Image file")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .expect("Image file field");
    assert!(
        image.accesskit_node().is_focused(),
        "image field must be focused"
    );
    let painted = painted_texts(&h);
    assert!(
        !painted.iter().any(|t| t == "Start a model"),
        "card painted behind dialog"
    );
    assert!(!painted.iter().any(|t| t == "Make a lithophane…"));
    // Footer Create/Cancel are visible inside the fix11 modal.
    let modal = modal_rect(&h, 560.0);
    for label in ["Create", "Cancel"] {
        let r = button_node(&h, label).rect();
        assert!(
            modal.expand(0.5).contains_rect(r),
            "{label} {r:?} clipped by {modal:?}"
        );
    }

    // Cancel closes, restores the card and leaves the scene untouched.
    button_node(&h, "Cancel").click();
    h.run();
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
    assert_eq!(h.state().scene().objects.len(), 0);
    assert!(painted_texts(&h).iter().any(|t| t == "Start a model"));
    assert!(painted_texts(&h).iter().any(|t| t == "Make a lithophane…"));

    // Reopen and Esc: same Cancel contract.
    button_node(&h, "Make a lithophane…").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Lithophane(_))));
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
    assert_eq!(h.state().scene().objects.len(), 0);
    assert!(painted_texts(&h).iter().any(|t| t == "Start a model"));

    // Empty image path -> inline error, dialog stays, footer fixed, no card.
    button_node(&h, "Make a lithophane…").click();
    h.run();
    button_node(&h, "Create").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Lithophane(_))));
    assert_eq!(h.state().scene().objects.len(), 0);
    assert!(
        h.query_all_by_label_contains("Cannot read image")
            .any(|n| !n.accesskit_node().is_disabled()),
        "empty image path must show inline error"
    );
    let painted = painted_texts(&h);
    assert!(!painted.iter().any(|t| t == "Start a model"));
    let modal = modal_rect(&h, 560.0);
    for label in ["Create", "Cancel"] {
        let r = button_node(&h, label).rect();
        assert!(
            modal.expand(0.5).contains_rect(r),
            "footer {label} clipped after error"
        );
    }

    // Nonexistent image path -> inline error stays in the body above footer.
    fill_text(&mut h, "Image file", "/nonexistent/fx18-missing.png");
    button_node(&h, "Create").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Lithophane(_))));
    assert!(
        h.query_all_by_label_contains("Cannot read image")
            .any(|n| !n.accesskit_node().is_disabled())
    );
    assert!(!painted_texts(&h).iter().any(|t| t == "Start a model"));

    // Invalid thickness (max <= min) also stays inline above the fixed footer.
    fill_text(&mut h, "Max thickness (mm)", "0.5");
    button_node(&h, "Create").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Lithophane(_))));
    assert_eq!(h.state().scene().objects.len(), 0);
    assert!(
        h.query_all_by_label("Max thickness must be greater than min thickness.")
            .any(|n| !n.accesskit_node().is_disabled()),
        "invalid thickness must show inline error"
    );
    assert!(!painted_texts(&h).iter().any(|t| t == "Start a model"));
    fill_text(&mut h, "Max thickness (mm)", "3.0");

    // Valid PNG via Browse… -> Create adds the object, closes dialog, card gone.
    let dir = tmpdir("create");
    let png = dir.join("relief.png");
    write_png(&png);
    h.state_mut()
        .file_dialog
        .push_paths(vec![png.to_string_lossy().into_owned()]);
    button_node(&h, "Browse…").click();
    h.run();
    match h.state().dialog.clone() {
        Some(Dialog::Lithophane(d)) => assert_eq!(d.image, png.to_string_lossy()),
        other => panic!("dialog changed after Browse: {other:?}"),
    }
    button_node(&h, "Create").click();
    h.run();
    // Small default-resolution lithophane runs synchronously; if the engine
    // ever moves it async, let the worker finish before assertions.
    for _ in 0..80 {
        if h.state().dialog.is_none() && !h.state().is_busy() {
            break;
        }
        h.step();
    }
    assert!(h.state().dialog.is_none(), "Create must close the dialog");
    assert!(
        !h.state().scene().objects.is_empty(),
        "Create must add an object"
    );
    assert!(
        h.state()
            .scene()
            .objects
            .iter()
            .any(|o| o.name.contains("Lithophane")),
        "object should be named Lithophane*; got {:?}",
        h.state()
            .scene()
            .objects
            .iter()
            .map(|o| o.name.clone())
            .collect::<Vec<_>>()
    );
    assert!(
        !painted_texts(&h).iter().any(|t| t == "Start a model"),
        "start card must disappear once the scene is non-empty"
    );
    assert!(h.query_by_label("Start a model").is_none());
    let _ = std::fs::remove_dir_all(&dir);

    // Modify ▸ Image to Lithophane… remains the same shared-default path.
    let mut hm = harness_at(1280.0, 800.0);
    hm.run();
    hm.get_by_label("Modify").click();
    hm.run();
    hm.get_by_label("Image to Lithophane…").click();
    hm.run();
    match hm.state().dialog.clone() {
        Some(Dialog::Lithophane(d)) => assert_eq!(d, LithophaneDlg::default()),
        other => panic!("menu entry opened {other:?}"),
    }
}
