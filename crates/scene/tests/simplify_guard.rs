// SPDX-License-Identifier: MIT
//! Simplify strict-watertight guard at the engine layer: a decimation that
//! would open holes must fail transactionally (scene/digest/undo unchanged),
//! never apply a broken mesh; clean decimation still succeeds with one undo.

use fettle_geom::{Mat4, Mesh, diagnose, shapes::grid_cube, strict_watertight, weld_exact};
use fettle_scene::command::{Command, SimplifySpec};
use fettle_scene::engine::Engine;
use fettle_scene::model::Object;

fn hash3(x: f64, y: f64, z: f64, seed: u64) -> f64 {
    let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for v in [x, y, z] {
        h ^= (v * 100_000.0).round() as i64 as u64;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 27;
    }
    ((h & 0xffff) as f64 / 32767.5) - 1.0
}

fn noisy_grid(n: usize, amp: f64, seed: u64) -> Mesh {
    let mut mesh = grid_cube(n, n as f64);
    for p in &mut mesh.positions {
        let s = 1.0 + amp * hash3(p.x, p.y, p.z, seed);
        p.x *= s;
        p.y *= s;
        p.z *= s;
    }
    let (welded, _) = weld_exact(&mesh);
    welded
}

fn engine_with(mesh: Mesh) -> Engine {
    let mut e = Engine::new();
    let id = e.scene.alloc_id();
    e.scene.objects.push(Object::new(
        id,
        "noisy".to_string(),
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

#[test]
fn non_watertight_decimation_errors_transactionally_no_undo() {
    let mesh = noisy_grid(18, 0.05, 3);
    assert!(strict_watertight(&diagnose(&mesh)));
    let before_tris = mesh.tris.len();
    let mut e = engine_with(mesh);
    let before_digest = e.scene.digest();
    let before_selection = e.scene.selection.clone();
    let before_undo = e.undo_depth();
    let before_redo = e.redo_depth();
    let err = e
        .execute(&Command::Simplify {
            spec: SimplifySpec::Ratio(0.4),
            target: None,
        })
        .expect_err("non-watertight decimation must be rejected");
    assert!(
        err.message
            .contains("the simplified mesh was not watertight")
            && err.message.contains("the original mesh is unchanged"),
        "error={}",
        err.message
    );
    assert_eq!(e.scene.digest(), before_digest, "scene must be unchanged");
    assert_eq!(e.scene.objects[0].mesh.tris.len(), before_tris);
    assert!(strict_watertight(&diagnose(&e.scene.objects[0].mesh)));
    assert_eq!(e.scene.selection, before_selection);
    assert_eq!(e.undo_depth(), before_undo, "no undo entry on failure");
    assert_eq!(e.redo_depth(), before_redo, "no redo entry on failure");
}

#[test]
fn clean_decimation_still_succeeds_with_one_undo() {
    let mesh = noisy_grid(18, 0.05, 3);
    let before_tris = mesh.tris.len();
    let mut e = engine_with(mesh);
    let before_digest = e.scene.digest();
    let out = e
        .execute(&Command::Simplify {
            spec: SimplifySpec::Ratio(0.5),
            target: None,
        })
        .expect("ratio 0.5 should succeed");
    assert!(out.result.starts_with("Simplified \"noisy\" — "));
    assert!(e.scene.digest() != before_digest);
    let d = diagnose(&e.scene.objects[0].mesh);
    assert!(
        strict_watertight(&d),
        "result must be strict watertight: {d:?}"
    );
    assert!(e.scene.objects[0].mesh.tris.len() < before_tris);
    assert_eq!(e.undo_depth(), 1);
    let _ = e.execute(&Command::Undo).expect("undo");
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.scene.objects[0].mesh.tris.len(), before_tris);
}

#[test]
fn meshopt_large_simplify_progress_and_cancel_are_transactional() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    let mesh = weld_exact(&grid_cube(65, 20.0)).0;
    let before_tris = mesh.tris.len();
    assert!(before_tris > 50_000);
    let mut e = engine_with(mesh);
    let before_digest = e.scene.digest();
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let cancel = AtomicBool::new(false);
    let out = e
        .execute_with_cancel(
            &Command::Simplify {
                spec: SimplifySpec::Ratio(0.5),
                target: None,
            },
            &cancel,
            &move |p| l.borrow_mut().push(p),
        )
        .expect("large meshopt simplify");
    assert!(out.result.starts_with("Simplified \"noisy\" — "));
    assert!(e.scene.digest() != before_digest);
    let after = &e.scene.objects[0].mesh;
    assert!(after.tris.len() <= before_tris / 2);
    let d = diagnose(after);
    assert!(strict_watertight(&d), "{d:?}");
    let log = log.borrow();
    assert!(!log.is_empty());
    assert!((log[0] - 0.0).abs() < 1e-12);
    for w in log.windows(2) {
        assert!(w[1] >= w[0], "progress decreased: {log:?}");
    }
    assert!((log[log.len() - 1] - 1.0).abs() < 1e-12);
    assert_eq!(e.undo_depth(), 1);
    let _ = e.execute(&Command::Undo).expect("undo");
    assert_eq!(e.scene.digest(), before_digest);

    // Cancel before start: error, scene/digest/undo unchanged, no progress 1.0.
    let pre = AtomicBool::new(true);
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let l2 = log2.clone();
    let err = e
        .execute_with_cancel(
            &Command::Simplify {
                spec: SimplifySpec::Ratio(0.5),
                target: None,
            },
            &pre,
            &move |p| l2.borrow_mut().push(p),
        )
        .expect_err("pre-cancelled simplify must error");
    assert!(err.message.contains("cancelled"), "error={}", err.message);
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.undo_depth(), 0);
    assert!(!log2.borrow().iter().any(|p| (*p - 1.0).abs() < 1e-12));

    // Cancel mid-run from the progress callback (after first chunk): clean
    // transactional error, scene and undo untouched.
    let cancel3 = Arc::new(AtomicBool::new(false));
    let c3 = cancel3.clone();
    let err = e
        .execute_with_cancel(
            &Command::Simplify {
                spec: SimplifySpec::Ratio(0.5),
                target: None,
            },
            &cancel3,
            &move |p| {
                if p > 0.0 {
                    c3.store(true, Ordering::Relaxed);
                }
            },
        )
        .expect_err("mid-run cancel must error");
    assert!(err.message.contains("cancelled"), "error={}", err.message);
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.scene.objects[0].mesh.tris.len(), before_tris);
    assert_eq!(e.undo_depth(), 0);
}

#[test]
fn non_watertight_input_is_rejected_up_front_transactionally() {
    let mut open = noisy_grid(18, 0.05, 3);
    open.tris.pop();
    assert!(!strict_watertight(&diagnose(&open)));
    let mut e = engine_with(open);
    let before_digest = e.scene.digest();
    let before_tris = e.scene.objects[0].mesh.tris.len();
    let err = e
        .execute(&Command::Simplify {
            spec: SimplifySpec::Ratio(0.5),
            target: None,
        })
        .expect_err("open input must be rejected up front");
    assert_eq!(
        err.message,
        "Could not simplify: mesh is not watertight — run repair first."
    );
    assert!(
        !err.message.contains("the simplified mesh"),
        "must be the input error, not the output-watertight error"
    );
    assert_eq!(e.scene.digest(), before_digest);
    assert_eq!(e.scene.objects[0].mesh.tris.len(), before_tris);
    assert_eq!(e.undo_depth(), 0);
    assert_eq!(e.redo_depth(), 0);
}
