// SPDX-License-Identifier: MIT
//! Cancellable UI repair at the engine layer: a cancelled normal or deep
//! repair is distinct from a failed repair, never mutates the scene, never
//! pushes undo/redo history and never reports a partial repair.

use fettle_geom::{Mat4, Mesh, Vec3, shapes::box_mesh};
use fettle_scene::engine::{Engine, RepairUiOutcome};
use fettle_scene::model::Object;
use std::sync::atomic::{AtomicBool, Ordering};

fn engine_with(mesh: Mesh) -> Engine {
    let mut e = Engine::new();
    let id = e.scene.alloc_id();
    e.scene.objects.push(Object::new(
        id,
        "part".to_string(),
        "test",
        None,
        mesh,
        Mat4::IDENTITY,
        None,
        true,
    ));
    e.scene.selection = vec![id];
    e.last_ref = Some(id);
    e
}

/// Box missing one top triangle: repairable in one pass (and by deep repair).
fn open_box() -> Mesh {
    let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    b.tris.remove(1);
    b
}

#[test]
fn cancel_mid_deep_repair_leaves_scene_digest_selection_undo_untouched() {
    // Control: an uncancelled deep repair on this fixture succeeds and
    // mutates the scene with exactly one undo entry, proving a cancelled run
    // below really prevented a change.
    let mut control = engine_with(open_box());
    let before_control = control.scene.digest();
    let mut noop = |_: &str, _: usize, _: usize, _: usize| {};
    let ok = control
        .repair_for_ui(Some("part"), 0.0, true, 5, 60.0, &mut noop)
        .expect("control repair");
    let meta = ok.repair.as_ref().expect("repair meta");
    assert!(meta.after_watertight);
    assert_eq!(meta.remaining, 0);
    assert_ne!(control.scene.digest(), before_control);
    assert_eq!(control.undo_depth(), 1);

    let mut e = engine_with(open_box());
    let before_digest = e.scene.digest();
    let before_selection = e.scene.selection.clone();
    let before_undo = e.undo_depth();
    let before_redo = e.redo_depth();
    let cancel = AtomicBool::new(false);
    let mut progress = |phase: &str, _round: usize, _done: usize, _total: usize| {
        if phase == "clean" {
            cancel.store(true, Ordering::Relaxed);
        }
    };
    let out = e
        .repair_for_ui_with_cancel(Some("part"), 0.0, true, 5, 60.0, &mut progress, &cancel)
        .expect("no engine error");
    assert!(matches!(out, RepairUiOutcome::Cancelled));
    assert_eq!(e.scene.digest(), before_digest, "scene must be unchanged");
    assert_eq!(e.scene.selection, before_selection);
    assert_eq!(e.undo_depth(), before_undo);
    assert_eq!(e.redo_depth(), before_redo);
}

#[test]
fn cancel_mid_normal_repair_leaves_scene_untouched() {
    let mut e = engine_with(open_box());
    let before_digest = e.scene.digest();
    let before_selection = e.scene.selection.clone();
    let before_undo = e.undo_depth();
    let cancel = AtomicBool::new(false);
    let mut progress = |phase: &str, _round: usize, _done: usize, _total: usize| {
        if phase == "fill" {
            cancel.store(true, Ordering::Relaxed);
        }
    };
    let out = e
        .repair_for_ui_with_cancel(Some("part"), 0.0, false, 5, 60.0, &mut progress, &cancel)
        .expect("no engine error");
    assert!(matches!(out, RepairUiOutcome::Cancelled));
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.scene.selection, before_selection);
    assert_eq!(e.undo_depth(), before_undo);
}

#[test]
fn cancelled_command_repair_is_transactional() {
    let mut e = engine_with(open_box());
    let before_digest = e.scene.digest();
    let before_undo = e.undo_depth();
    let cancel = AtomicBool::new(true);
    let progress = |_: f64| {};
    let cmd = fettle_scene::command::Command::Repair {
        targets: Some(vec!["part".to_string()]),
        thickness_mm: 0.0,
    };
    let err = e
        .execute_with_cancel(&cmd, &cancel, &progress)
        .expect_err("cancelled command must fail");
    assert!(
        err.message.contains("cancelled"),
        "unexpected error: {}",
        err.message
    );
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.undo_depth(), before_undo);
}

#[test]
fn repair_with_tiny_deep_budget_reports_honestly_and_keeps_scene() {
    let mut e = engine_with(open_box());
    let before_digest = e.scene.digest();
    let before_undo = e.undo_depth();
    let mut noop = |_: &str, _: usize, _: usize, _: usize| {};
    let out = e
        .repair_for_ui(Some("part"), 0.0, true, 5, 1e-9, &mut noop)
        .expect("budget exhaustion is a completed honest report");
    let meta = out.repair.as_ref().expect("repair meta");
    assert!(!meta.after_watertight);
    assert_eq!(meta.status, "could_not_repair");
    assert!(out.result.contains("NOT watertight"), "{}", out.result);
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.undo_depth(), before_undo);
}

#[test]
fn cancelled_import_returns_none_and_leaves_scene_unchanged() {
    let path =
        std::env::temp_dir().join(format!("fettle_import_cancel_{}.stl", std::process::id()));
    let box_ = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    std::fs::write(&path, fettle_io::stl::write_binary(&box_)).expect("write fixture");
    let mut e = Engine::new();
    let before_digest = e.scene.digest();
    let before_undo = e.undo_depth();
    let cancel = AtomicBool::new(true);
    let mut progress = |_: usize, _: usize| {};
    let out = e
        .execute_import_with_progress_cancel("cancel_test.stl", &path, None, &mut progress, &cancel)
        .expect("cancelled import is not an error");
    assert!(out.is_none());
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.undo_depth(), before_undo);
    assert!(e.scene.objects.is_empty());
    let _ = std::fs::remove_file(&path);
}
