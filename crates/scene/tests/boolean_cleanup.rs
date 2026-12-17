// SPDX-License-Identifier: MIT
//! Regression for Round 3 P1: engine booleans on non-watertight operands must
//! auto-repair operands and apply the shared bounded post-boolean cleanup, so
//! kernel re-triangulation slivers do not leave the result non-watertight.

use fettle_geom::{Vec3, diagnose, strict_watertight};
use fettle_scene::command::{BoolOpSpec, Command, PrimSpec};
use fettle_scene::engine::Engine;

#[test]
fn engine_boolean_auto_repairs_operands_and_cleans_sliver_result() {
    let mut eng = Engine::new();
    eng.execute(&Command::Add {
        spec: PrimSpec::Box {
            size: [10.0, 10.0, 10.0],
        },
        name: Some("A".to_string()),
        at_mm: None,
    })
    .expect("add A");
    eng.execute(&Command::Add {
        spec: PrimSpec::Box {
            size: [10.0, 10.0, 10.0],
        },
        name: Some("B".to_string()),
        at_mm: None,
    })
    .expect("add B");
    // Near-coincident faces trigger kernel slivers (boundary edges + zero-area
    // triangles in the raw union); one operand is also non-watertight.
    eng.execute(&Command::Move {
        by_mm: Vec3::new(1e-6, 0.0, 0.0),
        targets: Some(vec!["B".to_string()]),
    })
    .expect("move B");
    let b = eng
        .scene
        .objects
        .iter_mut()
        .find(|o| o.name == "B")
        .expect("B object");
    b.mesh.tris.pop();
    b.refresh_mesh_cache();
    assert!(
        !strict_watertight(&diagnose(
            &eng.scene
                .objects
                .iter()
                .find(|o| o.name == "B")
                .unwrap()
                .world_mesh()
        )),
        "fixture operand B must start non-watertight"
    );

    let out = eng
        .execute(&Command::Boolean {
            op: BoolOpSpec::Merge,
            targets: Some(vec!["A".to_string(), "B".to_string()]),
            name: None,
        })
        .expect("boolean merge must auto-repair operands and clean result");
    assert!(!out.object_ids.is_empty());
    let merged = eng
        .scene
        .objects
        .iter()
        .find(|o| o.name == "A")
        .expect("merged object");
    let d = diagnose(&merged.world_mesh());
    assert!(
        strict_watertight(&d),
        "merged output must be strict watertight: boundary={} nm={} deg={}",
        d.boundary_edges,
        d.non_manifold_edges,
        d.degenerate_triangles
    );
    assert_eq!(merged.mesh.tris.len(), 12, "clean two-box union is 12 tris");
}
