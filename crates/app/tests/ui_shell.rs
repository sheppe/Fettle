// SPDX-License-Identifier: MIT
//! UI shell pass regression tests (UI-T0 … UI-T4): layout invariants at the
//! 960x600 minimum and 1280x800 default, onboarding card, toolbar grouping and
//! status/progress surfaces.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fettle_app::FettleApp;

fn harness_at(w: f32, h: f32) -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(w, h))
        .build_eframe(|_cc| FettleApp::new())
}

fn harness() -> Harness<'static, FettleApp> {
    harness_at(1280.0, 800.0)
}

fn add_box_from_onboarding(h: &mut Harness<'static, FettleApp>) {
    h.get_by_label("Box").click();
    h.run();
}

#[test]
fn objects_panel_is_fixed_240_px_empty_and_populated() {
    let mut h = harness();
    h.run();
    let empty_left = h.get_by_label("Viewport").rect().left();
    assert!(
        (empty_left - 240.0).abs() <= 0.5,
        "empty Objects panel boundary = {empty_left} (expected 240)"
    );
    assert!(h.query_by_label("No objects yet.").is_some());
    assert!(
        h.query_by_label("Imported models and primitives appear here.")
            .is_some()
    );
    add_box_from_onboarding(&mut h);
    assert_eq!(h.state().scene().objects.len(), 1);
    let populated_left = h.get_by_label("Viewport").rect().left();
    assert!(
        (populated_left - 240.0).abs() <= 0.5,
        "populated Objects panel boundary = {populated_left} (expected 240)"
    );
}

#[test]
fn first_run_onboarding_card_has_single_centred_surface_and_actions() {
    let mut h = harness();
    h.run();
    for label in [
        "Start a model",
        "Import a model or drop a file here",
        "Import a model…",
        "Make a lithophane…",
        "Add primitive",
        "Box",
        "Cylinder",
        "Sphere",
        "Cone",
        "Torus",
        "Wedge",
        "STL · OBJ · PLY · 3MF · .fettle",
    ] {
        assert!(
            h.query_by_label(label).is_some(),
            "missing onboarding {label}"
        );
    }
    assert!(
        h.query_by_label("Drag a model here, or use File ▸ Import…")
            .is_none(),
        "old dim onboarding line must be gone"
    );
    // No label anywhere repeats the old File > Import instruction.
    let vp = h.get_by_label("Viewport").rect();
    let title = h.get_by_label("Start a model").rect();
    assert!(
        vp.contains_rect(title),
        "card text must be inside viewport: {title:?} vs {vp:?}"
    );
    assert!(
        (title.center().x - vp.center().x).abs() < 8.0,
        "onboarding card must be horizontally centred (title {:?}, viewport {:?})",
        title.center(),
        vp.center()
    );
    // Primitive chip works.
    h.get_by_label("Box").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(h.query_by_label("Start a model").is_none());
    assert!(h.query_by_label("No objects yet.").is_none());
}

#[test]
fn first_run_primary_import_button_opens_import_dialog() {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| {
            FettleApp::with_options(fettle_app::AppOptions {
                dialog_paths: vec!["/tmp/first_run_import.stl".to_string()],
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import a model…").click();
    h.run();
    assert!(matches!(
        h.state().dialog,
        Some(fettle_app::Dialog::ImportStl(_))
    ));
}

#[test]
fn toolbar_groups_are_present_and_do_not_wrap_at_960() {
    use fettle_app::GizmoMode;
    let mut h = harness_at(960.0, 600.0);
    h.run();
    let labels = [
        "Import",
        "Repair",
        "Export",
        "Undo",
        "Redo",
        "Fit view",
        "Flat",
        "Smooth",
        "Move",
        "Rotate",
        "Scale",
        "+ Add ▾",
    ];
    let mut rects = Vec::new();
    for l in labels {
        let node = h
            .query_by_label(l)
            .unwrap_or_else(|| panic!("missing toolbar control {l}"));
        let r = node.rect();
        assert!(
            r.left() >= 0.0 && r.right() <= 960.0,
            "{l} outside 960px window: {r:?}"
        );
        assert!(
            r.height() >= 26.0 && r.height() <= 34.0,
            "{l} control height {} not 28-30",
            r.height()
        );
        rects.push((l, r));
    }
    let first_y = rects[0].1.center().y;
    for (l, r) in &rects {
        assert!(
            (r.center().y - first_y).abs() <= 1.5,
            "toolbar wrapped at 960px: {l} y={} vs Import y={first_y}",
            r.center().y
        );
    }
    // Old flat wall labels are gone: no colon-shading button and no bare
    // primitive buttons in the toolbar.
    assert!(h.query_by_label("Shading: Flat").is_none());
    assert!(h.query_by_label("Compass").is_none());
    assert!(h.query_by_label("Add Box").is_none());
    assert!(h.query_by_label("Add Cylinder").is_none());
    // Add palette opens as a 2x3 primitive palette and adds a primitive.
    h.get_by_label("Box").click(); // onboarding chip -> populated scene
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    h.get_by_label("+ Add ▾").click();
    h.run();
    for p in [
        "Add Box",
        "Add Cylinder",
        "Add Sphere",
        "Add Cone",
        "Add Torus",
        "Add Wedge",
    ] {
        assert!(h.query_by_label(p).is_some(), "palette missing {p}");
    }
    h.get_by_label("Add Cylinder").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 2);
    // Transform segmented control is persistent (even with empty scene) and
    // switches mode when clicked.
    let mut e = harness();
    e.run();
    for m in ["Move", "Rotate", "Scale"] {
        assert!(
            e.query_by_label(m).is_some(),
            "persistent transform missing {m}"
        );
    }
    e.get_by_label("Rotate").click();
    e.run();
    assert_eq!(e.state().gizmo_mode(), GizmoMode::Rotate);
    assert!(e.query_by_label("Compass").is_none());
}

#[test]
fn status_bar_is_30px_three_zone_and_error_banner_dismisses() {
    let mut h = harness();
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    // The status bar is the bottom 30 px strip; the viewport ends at its top.
    assert!(
        (800.0 - vp.bottom() - 30.0).abs() <= 1.0,
        "status bar height = {} (viewport bottom {})",
        800.0 - vp.bottom(),
        vp.bottom()
    );
    // No visible micro-labels in the status strip; accessible names remain.
    assert!(h.query_by_label("Status").is_none());
    for label in ["Repair summary", "Diagnostics"] {
        let r = h
            .query_by_label(label)
            .unwrap_or_else(|| panic!("missing status accessible zone {label}"))
            .rect();
        assert!(r.center().y >= vp.bottom() && r.center().y <= 800.0);
    }
    assert!(
        h.query_by_label("Dismiss").is_none(),
        "no error banner on clean startup"
    );
    // Actions errors surface as a dismissible banner in the viewport while
    // the status bar keeps the short error summary.
    h.key_press(egui::Key::Delete);
    h.run();
    assert!(h.state().status_error);
    assert_eq!(h.state().status_message(), "Nothing selected.");
    assert!(h.query_by_label("Error").is_none());
    let dismiss = h.get_by_label("Dismiss");
    assert!(
        vp.contains_rect(dismiss.rect()),
        "error banner must be in viewport"
    );
    dismiss.click();
    h.run();
    assert!(h.query_by_label("Dismiss").is_none(), "banner dismissed");
    assert!(h.state().status_error, "status bar keeps the error summary");
    assert_eq!(h.state().status_message(), "Nothing selected.");
    // A new error re-surfaces the banner; Esc dismisses it without clearing
    // the status error summary.
    h.key_press(egui::Key::Delete);
    h.run();
    assert!(h.query_by_label("Dismiss").is_some());
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.query_by_label("Dismiss").is_none());
    assert!(h.state().status_error);
}

#[test]
fn shell_fixes_tooltip_banner_anchor_and_status_zones() {
    // SHELL-1: hovering the viewport must not raise a tooltip over the toolbar.
    let mut h = harness();
    h.run();
    let vp = h.get_by_label("Viewport").rect();
    h.input_mut()
        .events
        .push(egui::Event::PointerMoved(egui::pos2(
            vp.left() + 12.0,
            vp.bottom() - 80.0,
        )));
    h.step();
    std::thread::sleep(std::time::Duration::from_millis(650));
    h.step();
    assert_eq!(
        h.query_all_by_label_contains("Navigate:").count(),
        1,
        "viewport hover must not raise a second nav-hint tooltip (only the inline hint line)"
    );

    for (w, hgt) in [(1280.0f32, 800.0f32), (960.0, 600.0)] {
        let mut h = harness_at(w, hgt);
        h.run();
        h.get_by_label("Box").click(); // onboarding chip -> populated (orientation visible)
        h.run();
        // Clear selection, then Delete yields the error "Nothing selected."
        h.key_press(egui::Key::Escape);
        h.run();
        h.key_press(egui::Key::Delete);
        h.run();
        let vp = h.get_by_label("Viewport").rect();
        for view in [
            "View from right (+X)",
            "View from left (−X)",
            "View from front (+Y)",
            "View from back (−Y)",
            "View from top (+Z)",
            "View from bottom (−Z)",
        ] {
            assert!(
                h.query_by_label(view).is_some(),
                "missing orientation {view}"
            );
        }
        assert!(h.query_by_label("+X").is_none(), "old +X pill must be gone");
        let dismiss = h.get_by_label("Dismiss");
        let dr = dismiss.rect();
        // Banner sits below the orientation row and never invades the reserved
        // right column; its Dismiss button is inside the viewport.
        assert!(
            vp.contains_rect(dr),
            "dismiss outside viewport: {dr:?} vp={vp:?}"
        );
        assert!(
            dr.right() <= vp.right() - 112.0 + 1.0,
            "banner enters reserve column: dismiss right {} vp right {}",
            dr.right(),
            vp.right()
        );
        let msg_nodes: Vec<_> = h.query_all_by_label("Nothing selected.").collect();
        let msg = msg_nodes
            .into_iter()
            .find(|n| {
                let r = n.rect();
                r.top() > vp.top() + 20.0 && r.bottom() < vp.bottom() - 40.0
            })
            .expect("error banner message");
        assert!(
            msg.rect().left() >= vp.left() + 12.0 - 1.0,
            "banner left inset: {:?}",
            msg.rect()
        );
        // The banner never invades the reserved right orientation column.
        assert!(
            msg.rect().right() <= vp.right() - 112.0 + 1.0,
            "error text enters orientation reserve column: msg={:?}",
            msg.rect()
        );

        // SHELL-3: Diagnostics right-anchored, centre fixed, independent of the
        // status message length.
        h.state_mut().status = "Ready.".to_string();
        h.run();
        let diag_before = h
            .query_all_by_label_contains("tris |")
            .find(|n| n.rect().top() >= vp.bottom())
            .expect("diagnostics value")
            .rect();
        let rep_icon_before = h.get_by_label("Repair summary").rect();
        assert!(
            (diag_before.right() - (w - 8.0)).abs() <= 2.0,
            "diagnostics not right anchored at {w}: right={} expected={}",
            diag_before.right(),
            w - 8.0
        );
        h.state_mut().status = format!(
            "Opened {} — long status message for zone anchoring test.",
            "very_long_file_name_that_should_truncate_inside_the_left_zone_with_a_full_tooltip"
                .repeat(3)
        );
        h.run();
        let diag_after = h
            .query_all_by_label_contains("tris |")
            .find(|n| n.rect().top() >= vp.bottom())
            .expect("diagnostics value")
            .rect();
        let rep_icon_after = h.get_by_label("Repair summary").rect();
        assert!(
            (diag_after.center().x - diag_before.center().x).abs() <= 0.5,
            "diagnostics moved with status length at {w}: {diag_before:?} -> {diag_after:?}"
        );
        assert!(
            (rep_icon_after.center().x - rep_icon_before.center().x).abs() <= 0.5,
            "centre zone moved with status length at {w}"
        );
        assert!(
            rep_icon_after.left() < diag_after.left() - 200.0,
            "centre/right zones overlap at {w}"
        );
    }
}
