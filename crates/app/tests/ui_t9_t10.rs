// SPDX-License-Identifier: MIT
//! UI-T9 selection feedback + gizmo geometry, UI-T10 Simplify two-tab dialog.

mod common;

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{Dialog, FettleApp, theme};

fn harness() -> Harness<'static, FettleApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(|_cc| FettleApp::new())
}

fn shapes(h: &Harness<'static, FettleApp>) -> Vec<egui::epaint::Shape> {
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

fn has_stroke(h: &Harness<'static, FettleApp>, color: egui::Color32, width: f32) -> bool {
    shapes(h).iter().any(|s| match s {
        egui::epaint::Shape::LineSegment { stroke, .. } => {
            stroke.color == color && (stroke.width - width).abs() < 0.15
        }
        egui::epaint::Shape::Path(p) => {
            matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == color)
                && (p.stroke.width - width).abs() < 0.15
        }
        _ => false,
    })
}

#[test]
fn selection_keeps_base_colour_adds_accent_rim_and_chip() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    let vp = h.get_by_label("Viewport").rect();
    // Unselected hover outline: 1.5 px white 60% around the object.
    // Newly added objects start selected; clear so hover outline is exercised.
    h.key_press(egui::Key::Escape);
    h.run();
    let centre3 = h.state().scene().objects[0].world_bbox().center();
    let p = h
        .state()
        .camera
        .project(vp, [centre3.x as f32, centre3.y as f32, centre3.z as f32])
        .unwrap();
    h.input_mut().events.push(egui::Event::PointerMoved(p));
    h.step();
    h.run();
    let hover = egui::Color32::from_rgba_unmultiplied(0xe7, 0xea, 0xf0, 153);
    assert!(
        has_stroke(&h, hover, 1.5),
        "unselected hover outline must be 1.5 px #E7EAF0 at 60%"
    );
    // Select: accent 2.5 px rim; no old orange fill.
    h.get_by_label("Box 1").click();
    h.run();
    assert!(
        has_stroke(&h, theme::ACCENT, 2.5),
        "selected object must draw a 2.5 px accent rim"
    );
    let old_orange = egui::Color32::from_rgb(245, 160, 60);
    assert!(
        !shapes(&h)
            .iter()
            .any(|s| matches!(s, egui::epaint::Shape::Path(p) if matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == old_orange))),
        "selection must not replace the fill/stroke with orange"
    );
    // Chip top-left 12 px inset with exact single-selection copy.
    let chip = h
        .query_all_by_label_contains("— selected · primary ·")
        .find(|n| n.rect().top() < vp.center().y && n.rect().left() < vp.center().x)
        .expect("single selection chip");
    assert!(
        (chip.rect().left() - (vp.left() + 12.0 + 8.0)).abs() <= 4.0
            && (chip.rect().top() - (vp.top() + 12.0 + 4.0)).abs() <= 6.0,
        "chip must sit top-left inset 12px: chip={:?} vp={:?}",
        chip.rect(),
        vp
    );
    assert!(
        h.query_by_label_contains("Box 1 — selected · primary · 20 × 20 × 20 mm")
            .is_some()
    );
    // Objects row: selected row background accent.soft + 3 px accent bar,
    // 28 px row height, primary amber pill and Show checkbox label.
    let soft = egui::Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 41);
    let row_bg = shapes(&h).into_iter().any(|s| match s {
        egui::epaint::Shape::Rect(r) => r.fill == soft && (r.rect.height() - 28.0).abs() <= 1.0,
        _ => false,
    });
    assert!(
        row_bg,
        "selected Objects row needs accent.soft 28 px background"
    );
    let bar = shapes(&h).into_iter().any(|s| match s {
        egui::epaint::Shape::Rect(r) => {
            r.fill == theme::ACCENT
                && (r.rect.width() - 3.0).abs() <= 0.5
                && (r.rect.height() - 28.0).abs() <= 1.0
        }
        _ => false,
    });
    assert!(
        bar,
        "selected Objects row needs a full-height 3 px accent bar"
    );
    assert!(h.query_by_label("primary").is_some());
    assert!(h.query_by_label("Show Box 1").is_some());
}

#[test]
fn multi_selection_chip_copy_and_gizmo_geometry() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    common::add_primitive(&mut h, "Cylinder");
    // Add a second box and ctrl-click Box 1 so primary remains first selected.
    common::add_primitive(&mut h, "Box");
    h.query_all_by_label("Box 1")
        .find(|n| n.rect().left() < 240.0)
        .unwrap()
        .click();
    h.run();
    h.get_by_label("Box 2")
        .click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert!(
        h.query_by_label_contains("2 selected · primary: Box 1 · 20 × 20 × 20 mm")
            .is_some(),
        "multi-selection chip copy mismatch; selection={:?} labels={:?}",
        h.state().scene().selection,
        h.query_all_by_label_contains("primary")
            .map(|n| n.rect())
            .collect::<Vec<_>>()
    );
    // Select only Box 1 and check translate gizmo: 3 px axis shafts and
    // 11 px X/Y/Z tip letters.
    h.query_all_by_label("Box 1")
        .find(|n| n.rect().left() < 240.0)
        .unwrap()
        .click();
    h.run();
    for col in [theme::AXIS_X, theme::AXIS_Y, theme::AXIS_Z] {
        assert!(
            has_stroke(&h, col, 3.0),
            "translate gizmo needs 3 px axis shaft colour {col:?}"
        );
    }
    let texts: Vec<String> = shapes(&h)
        .into_iter()
        .filter_map(|s| match s {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect();
    for letter in ["X", "Y", "Z"] {
        assert!(
            texts.iter().any(|t| t == letter),
            "missing gizmo letter {letter}"
        );
    }
    // Scale mode draws 10x10 cubes in axis colours.
    h.query_all_by_label("Scale")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap()
        .click();
    h.run();
    let cubes = shapes(&h)
        .into_iter()
        .filter(|s| match s {
            egui::epaint::Shape::Rect(r) => {
                r.rect.width() >= 9.9
                    && r.rect.width() <= 11.1
                    && r.rect.height() >= 9.9
                    && r.rect.height() <= 11.1
                    && [theme::AXIS_X, theme::AXIS_Y, theme::AXIS_Z].contains(&r.fill)
            }
            _ => false,
        })
        .count();
    assert!(
        cubes >= 3,
        "scale gizmo needs three 10 px axis cubes, got {cubes}"
    );
    let centre3 = h
        .state()
        .scene()
        .objects
        .iter()
        .find(|o| o.name == "Box 1")
        .unwrap()
        .world_bbox()
        .center();
    // Rotate mode draws the 58 px ring arc strokes in axis colours.
    h.query_all_by_label("Rotate")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap()
        .click();
    h.run();
    assert!(has_stroke(&h, theme::AXIS_X, 3.0));
    let vp = h.get_by_label("Viewport").rect();
    let c = h
        .state()
        .camera
        .project(vp, [centre3.x as f32, centre3.y as f32, centre3.z as f32])
        .unwrap();
    assert!(
        shapes(&h).iter().any(|s| match s {
            egui::epaint::Shape::LineSegment { stroke, points } if stroke.width >= 3.0 => {
                (points[0].distance(c) - 58.0).abs() < 2.0
                    || (points[1].distance(c) - 58.0).abs() < 2.0
            }
            _ => false,
        }),
        "rotate ring should be ~58 px radius"
    );
}

fn input_node_label(h: &Harness<'static, FettleApp>, label: &str) -> bool {
    h.query_all_by_label(label)
        .any(|n| n.accesskit_node().role() == egui::Role::TextInput)
}

fn input_focused(h: &Harness<'static, FettleApp>, label: &str) -> bool {
    h.query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .is_some_and(|n| n.accesskit_node().is_focused())
}

fn input_value(h: &Harness<'static, FettleApp>, label: &str) -> Option<String> {
    h.query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
        .and_then(|n| n.accesskit_node().value())
}

fn submit_field(h: &mut Harness<'static, FettleApp>, label: &str, text: &str) {
    {
        let n = h
            .query_all_by_label(label)
            .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
            .unwrap();
        n.click();
    }
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.step();
    h.key_press(egui::Key::Backspace);
    h.step();
    {
        let n = h
            .query_all_by_label(label)
            .find(|n| n.accesskit_node().role() == egui::Role::TextInput)
            .unwrap_or_else(|| {
                eprintln!(
                    "NOINPUT label={label} labels={:?}",
                    h.query_all_by_label_contains("")
                        .filter(|n| n.accesskit_node().role() == egui::Role::TextInput)
                        .map(|n| (n.accesskit_node().value(), n.rect()))
                        .collect::<Vec<_>>()
                );
                panic!("no input {label}");
            });
        n.type_text(text);
    }
    h.step();
    h.key_press(egui::Key::Enter);
    h.run();
}

#[test]
fn simplify_two_tabs_validation_enter_and_esc() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Sphere");
    h.get_by_label("Modify").click();
    h.run();
    h.get_by_label("Simplify…").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));
    assert!(h.query_by_label("Current: 960 triangles").is_some());
    assert!(h.query_by_label("Keep ratio").is_some());
    assert!(h.query_by_label("Set target").is_some());
    assert!(h.query_by_label("Ratio (%)").is_some());
    assert!(
        h.query_by_label("Target triangles").is_none(),
        "inactive target field must be hidden"
    );
    assert!(h.query_by_label("Ratio slider").is_some());
    assert!(input_node_label(&h, "Ratio (%)"));
    assert_eq!(input_value(&h, "Ratio (%)").as_deref(), Some("50"));
    assert!(
        input_focused(&h, "Ratio (%)"),
        "first focus = active numeric field"
    );
    // Valid ratio field -> state/slider value updated; Enter submits (dispatch may
    // reject on the volume guard but leaves the dialog open and the ratio value set).
    submit_field(&mut h, "Ratio (%)", "25");
    let Dialog::Simplify(d) = h.state().dialog.clone().unwrap() else {
        panic!()
    };
    assert!(
        (d.ratio - 25.0).abs() < 1e-6,
        "ratio field must update slider value: {}",
        d.ratio
    );
    // Switch to Set target: only target controls visible.
    h.get_by_label("Set target").click();
    h.run();
    assert!(h.query_by_label("Target triangles").is_some());
    assert!(
        h.query_by_label("Ratio (%)").is_none(),
        "inactive ratio controls must be hidden"
    );
    assert!(h.query_by_label("≈ 50% of current").is_some());
    assert!(h.query_by_label("960 → 480 triangles").is_some());
    assert_eq!(input_value(&h, "Target triangles").as_deref(), Some("480"));
    // Invalid target -> exact copy, focus returns, dialog stays, no dispatch.
    let digest = h.state().scene_digest();
    submit_field(&mut h, "Target triangles", "1");
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));
    assert!(
        h.query_all_by_label("Target triangles must be a whole number of at least 2.")
            .next()
            .is_some()
    );
    assert!(
        input_focused(&h, "Target triangles"),
        "invalid target field must regain focus"
    );
    assert_eq!(
        h.state().scene_digest(),
        digest,
        "invalid dialog input must not dispatch"
    );
    // Switch back: ratio value preserved; invalid ratio triggers new copy.
    h.get_by_label("Keep ratio").click();
    h.run();
    assert_eq!(
        input_value(&h, "Ratio (%)").as_deref(),
        Some("25"),
        "ratio value preserved across tab switch"
    );
    submit_field(&mut h, "Ratio (%)", "0");
    assert!(
        h.query_all_by_label("Ratio must be a number between 1 and 99.")
            .next()
            .is_some()
    );
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));
    assert_eq!(h.state().scene_digest(), digest);
    // Esc cancels with pinned status.
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().dialog, None);
    assert_eq!(h.state().status_message(), "Cancelled. Scene unchanged.");
}

fn polygon_fills(h: &Harness<'static, FettleApp>) -> Vec<egui::Color32> {
    let mut v: Vec<egui::Color32> = shapes(h)
        .into_iter()
        .filter_map(|s| match s {
            egui::epaint::Shape::Path(p) if p.points.len() >= 3 && p.fill.a() == 90 => Some(p.fill),
            _ => None,
        })
        .collect();
    v.sort_by_key(|c| (c.r(), c.g(), c.b(), c.a()));
    v.dedup();
    v
}

#[test]
fn selected_and_multi_interior_pixels_keep_base_colour_with_accent_rim() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    common::add_primitive(&mut h, "Cylinder");
    // Clear selection and snapshot unselected base polygon fills.
    h.key_press(egui::Key::Escape);
    h.run();
    let base_fills = polygon_fills(&h);
    assert!(
        !base_fills.is_empty(),
        "headless viewport must paint object fills"
    );
    // Single selection: all interior polygon fills stay identical (no teal
    // replacement) and the 2.5 px accent silhouette rim is painted on top.
    h.query_all_by_label("Box 1")
        .find(|n| n.rect().left() < 240.0)
        .unwrap()
        .click();
    h.run();
    assert_eq!(
        polygon_fills(&h),
        base_fills,
        "selected interior fill must equal the unselected base material"
    );
    assert!(
        has_stroke(&h, theme::ACCENT, 2.5),
        "selected box must have accent 2.5 px rim"
    );
    assert!(
        !polygon_fills(&h)
            .iter()
            .any(|c| *c == egui::Color32::from_rgb(58, 175, 165)
                || c.g() > 160 && c.b() > 150 && c.r() < 80),
        "no saturated teal fill is allowed"
    );
    // Multi-select: both objects keep their fills and each gets a rim.
    h.query_all_by_label("Cylinder 1")
        .find(|n| n.rect().left() < 240.0)
        .unwrap()
        .click_modifiers(egui::Modifiers::COMMAND);
    h.run();
    assert_eq!(
        polygon_fills(&h),
        base_fills,
        "multi-select interior fills must stay the base material colours"
    );
}

#[test]
fn ctrl_shortcuts_fire_after_clicking_row_and_toolbar() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    // Click an Objects row first (previously left egui keyboard focus on a
    // non-text widget and killed every Ctrl shortcut via the old guard).
    h.query_all_by_label("Box 1")
        .find(|n| n.rect().left() < 240.0)
        .unwrap()
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    h.run();
    assert!(
        matches!(h.state().dialog, Some(Dialog::Export(_))),
        "Ctrl+E after clicking the object row must open Export"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(h.state().scene().selection.len() == 1);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::D);
    h.run();
    assert_eq!(
        h.state().scene().objects.len(),
        2,
        "Ctrl+D after row click must duplicate"
    );
    // Click a toolbar button too, then Ctrl+N on the dirty scene.
    h.query_all_by_label("Fit view")
        .find(|n| n.accesskit_node().role() == egui::Role::Button)
        .unwrap()
        .click();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::N);
    h.run();
    assert!(
        matches!(h.state().dialog, Some(Dialog::SaveChanges(_))),
        "Ctrl+N on a dirty scene after toolbar click must show Save changes?"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    // Text-edit focus still owns Ctrl keys: Ctrl+E inside a Properties field
    // must not open the Export dialog.
    let field = h
        .query_all_by_label("Position X (mm)")
        .find(|n| n.accesskit_node().role() == egui::Role::TextInput);
    if let Some(f) = field {
        f.click();
        h.run();
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
        h.run();
        assert!(
            h.state().dialog.is_none(),
            "Ctrl+E typed in a text field must stay inert"
        );
    }
}

#[test]
fn esc_closes_menu_without_clearing_selection() {
    let mut h = harness();
    h.run();
    common::add_primitive(&mut h, "Box");
    let sel = h.state().scene().selection.clone();
    assert!(!sel.is_empty());
    h.get_by_label("Edit").click();
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(
        h.state().scene().selection,
        sel,
        "Esc that dismisses an open menu must not also clear viewport selection"
    );
}
