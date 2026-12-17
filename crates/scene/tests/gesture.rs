// SPDX-License-Identifier: MIT
//! Gesture transaction tests: live deltas mutate without history and commit as
//! exactly one undo checkpoint; abort restores the pre-gesture scene.

use fettle_geom::Vec3;
use fettle_scene::command::*;
use fettle_scene::engine::Engine;

fn add_box(e: &mut Engine) {
    e.execute(&Command::Add {
        spec: PrimSpec::Box {
            size: [10.0, 10.0, 10.0],
        },
        name: Some("Box 1".into()),
        at_mm: None,
    })
    .unwrap();
}

#[test]
fn gesture_move_commits_once_and_undoes_to_start() {
    let mut e = Engine::new();
    add_box(&mut e);
    let d0 = e.scene.content_digest();
    let u0 = e.undo_depth();
    e.begin_gesture();
    assert!(e.gesture_active());
    for _ in 0..3 {
        e.gesture_delta(&Command::Move {
            by_mm: Vec3::new(3.0, 0.0, 0.0),
            targets: Some(vec!["Box 1".into()]),
        })
        .unwrap();
    }
    assert_eq!(e.undo_depth(), u0, "deltas must not push undo");
    assert_ne!(e.scene.content_digest(), d0);
    let out = e.end_gesture(Some("Move"));
    assert!(out.undoable);
    assert!(!e.gesture_active());
    assert_eq!(e.undo_depth(), u0 + 1);
    let moved = e.scene.content_digest();
    e.execute(&Command::Undo).unwrap();
    assert_eq!(e.scene.content_digest(), d0);
    e.execute(&Command::Redo).unwrap();
    assert_eq!(e.scene.content_digest(), moved);
}

#[test]
fn gesture_rotate_and_scale_accumulate_and_commit_once() {
    let mut e = Engine::new();
    add_box(&mut e);
    let u0 = e.undo_depth();
    // Rotate gesture
    e.begin_gesture();
    for _ in 0..2 {
        e.gesture_delta(&Command::Rotate {
            rotation: RotateSpec::Axis {
                axis: Vec3::new(0.0, 0.0, 1.0),
                label: Some("z".into()),
            },
            degrees: 15.0,
            targets: Some(vec!["Box 1".into()]),
        })
        .unwrap();
    }
    e.end_gesture(None);
    assert_eq!(e.undo_depth(), u0 + 1);
    // Scale gesture
    e.begin_gesture();
    e.gesture_delta(&Command::Scale {
        factors: [1.2, 1.0, 1.0],
        targets: Some(vec!["Box 1".into()]),
    })
    .unwrap();
    e.gesture_delta(&Command::Scale {
        factors: [1.2, 1.0, 1.0],
        targets: Some(vec!["Box 1".into()]),
    })
    .unwrap();
    assert_eq!(e.undo_depth(), u0 + 1);
    e.end_gesture(Some("Scale"));
    assert_eq!(e.undo_depth(), u0 + 2);
}

#[test]
fn gesture_no_delta_no_history_and_cancel_restores() {
    let mut e = Engine::new();
    add_box(&mut e);
    let d0 = e.scene.content_digest();
    let u0 = e.undo_depth();
    e.begin_gesture();
    let out = e.end_gesture(Some("Move"));
    assert!(!out.undoable);
    assert_eq!(e.undo_depth(), u0);

    e.begin_gesture();
    e.gesture_delta(&Command::Move {
        by_mm: Vec3::new(5.0, 0.0, 0.0),
        targets: Some(vec!["Box 1".into()]),
    })
    .unwrap();
    assert_ne!(e.scene.content_digest(), d0);
    e.cancel_gesture();
    assert_eq!(e.scene.content_digest(), d0);
    assert_eq!(e.undo_depth(), u0);
    assert!(!e.gesture_active());
}

#[test]
fn gesture_delta_failure_leaves_scene_and_outside_gesture_errors() {
    let mut e = Engine::new();
    add_box(&mut e);
    let d0 = e.scene.content_digest();
    // No active gesture -> clean error, scene unchanged.
    assert!(
        e.gesture_delta(&Command::Move {
            by_mm: Vec3::new(1.0, 0.0, 0.0),
            targets: None,
        })
        .is_err()
    );
    assert_eq!(e.scene.content_digest(), d0);
    // Active gesture with missing target -> error, scene and history unchanged.
    e.begin_gesture();
    let u0 = e.undo_depth();
    assert!(
        e.gesture_delta(&Command::Move {
            by_mm: Vec3::new(1.0, 0.0, 0.0),
            targets: Some(vec!["Nope".into()]),
        })
        .is_err()
    );
    assert_eq!(e.scene.content_digest(), d0);
    assert_eq!(e.undo_depth(), u0);
    e.cancel_gesture();
}
