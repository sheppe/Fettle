// SPDX-License-Identifier: MIT
//! Phase 3.6 D9 / Phase 3.7: >50k-triangle Simplify dispatches to the
//! background worker immediately (dialog closes, busy text with real chunk
//! progress and a working Cancel control visible, UI keeps stepping), applies
//! the meshopt+pinch result asynchronously, and keeps undo intact.

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fettle_app::{AppOptions, Dialog, FettleApp};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p36-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn enabled_node<'a>(h: &'a Harness<'static, FettleApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let all: Vec<_> = h.get_all_by_label(label).collect();
    assert!(!all.is_empty(), "no node labelled {label}");
    let mut enabled: Vec<_> = all
        .into_iter()
        .filter(|n| !n.accesskit_node().is_disabled())
        .collect();
    if let Some(pos) = enabled
        .iter()
        .position(|n| n.accesskit_node().role() == egui::Role::Button)
    {
        return enabled.swap_remove(pos);
    }
    enabled
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no enabled node labelled {label}"))
}

#[test]
fn large_simplify_dispatches_immediately_runs_async_and_undoes() {
    let dir = tmpdir("simplify");
    let stl = dir.join("grid65.stl");
    // 12 * 65^2 = 50,700 tris (> 50,000 threshold).
    let mesh = fettle_geom::shapes::grid_cube(65, 20.0);
    assert_eq!(mesh.tris.len(), 50_700);
    std::fs::write(&stl, fettle_io::stl::write_binary(&mesh)).unwrap();

    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1280.0, 800.0))
        .build_eframe(move |_cc| {
            FettleApp::with_options(AppOptions {
                dialog_paths: vec![stl.to_string_lossy().into_owned()],
                ..Default::default()
            })
        });
    h.run();
    h.get_by_label("Import").click();
    h.run();
    enabled_node(&h, "Import").click();
    h.run();
    assert_eq!(h.state().scene().objects.len(), 1);
    assert!(h.state().scene().objects[0].mesh.tris.len() > 50_000);
    let before_tris = h.state().scene().objects[0].mesh.tris.len();
    let before_digest = h.state().scene_digest();

    h.get_by_label("Modify").click();
    h.run();
    enabled_node(&h, "Simplify…").click();
    h.run();
    assert!(matches!(h.state().dialog, Some(Dialog::Simplify(_))));

    // Dispatch must return to the UI immediately, close the dialog, and show
    // busy feedback while the worker runs.
    let t_dispatch = Instant::now();
    enabled_node(&h, "Simplify").click();
    h.step();
    let dispatch_ms = t_dispatch.elapsed().as_secs_f64() * 1000.0;
    eprintln!("PHASE36 dispatch_ms={dispatch_ms:.1}");
    assert!(
        dispatch_ms < 1000.0,
        "async simplify dispatch blocked UI for {dispatch_ms:.1} ms"
    );
    assert!(
        h.state().is_busy(),
        "large simplify must be running asynchronously (dialog should have closed at dispatch)"
    );
    assert_eq!(h.state().dialog, None, "dialog closes at dispatch");
    let progress = h.state().async_progress().expect("busy progress text");
    eprintln!("PHASE36 busy_text={progress:?}");
    assert!(
        progress.starts_with("Simplifying… "),
        "progress={progress:?}"
    );
    assert!(progress.ends_with(" s"), "progress={progress:?}");
    // The dialog click is handled after this frame's status bar was drawn;
    // one more frame paints the busy bar.
    h.step();
    if h.state().is_busy() {
        assert!(
            h.query_by_label("Cancel operation").is_some(),
            "Simplify now polls the worker cancel token between chunks"
        );
        assert!(h.query_by_label("Cancel unavailable").is_none());
    }
    // Scene unchanged until the worker result applies.
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), before_tris);

    // Keep driving UI frames while busy; the scene applies when done.
    let t_run = Instant::now();
    let mut steps = 0usize;
    let mut busy_texts = vec![progress];
    while h.state().is_busy() && steps < 20000 {
        h.step();
        if let Some(t) = h.state().async_progress()
            && t.starts_with("Simplifying… ")
            && busy_texts.last() != Some(&t)
        {
            busy_texts.push(t);
        }
        std::thread::sleep(Duration::from_millis(2));
        steps += 1;
    }
    let run_s = t_run.elapsed().as_secs_f64();
    eprintln!(
        "PHASE36 run_s={run_s:.2} steps={steps} status={:?}",
        h.state().status_message()
    );
    assert!(
        !h.state().is_busy(),
        "worker did not finish in {steps} steps"
    );
    let status = h.state().status_message().to_string();
    assert!(
        status.starts_with("Simplified \"grid65\" — 50,700 → "),
        "status={status}"
    );
    let after_tris = h.state().scene().objects[0].mesh.tris.len();
    assert!(
        after_tris <= before_tris / 2 && after_tris > 0,
        "tris {before_tris} -> {after_tris}"
    );
    assert!(h.state().scene_digest() != before_digest);
    assert!(h.query_by_label("Cancel unavailable").is_none());

    // Undo restores the pre-simplify mesh in one step.
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    h.run();
    assert_eq!(h.state().scene().objects[0].mesh.tris.len(), before_tris);
    assert_eq!(h.state().scene_digest(), before_digest);
    let _ = std::fs::remove_dir_all(&dir);
}
