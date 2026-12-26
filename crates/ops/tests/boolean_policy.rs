// SPDX-License-Identifier: MIT
//! D-F9-1 inherited-self-intersection policy and D-F9-2 typed boolean errors.

use fettle_geom::{Mesh, Vec3, diagnose, strict_watertight};
use fettle_ops::booleans::{
    BoolKind, finish_result, inherited_self_intersections_note, nary_boolean_detailed,
};
use fettle_ops::{OpReason, primitives};

fn translated(mut mesh: Mesh, by: Vec3) -> Mesh {
    for p in &mut mesh.positions {
        *p += by;
    }
    mesh
}

fn combine_meshes(a: &Mesh, b: &Mesh) -> Mesh {
    let base = a.positions.len() as u32;
    let mut positions = a.positions.clone();
    positions.extend(b.positions.iter().copied());
    let mut tris = a.tris.clone();
    tris.extend(
        b.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
    Mesh { positions, tris }
}

/// Two closed cubes overlapping in space, kept as separate shells: strict
/// watertight by topology, but each cube's surface crosses the other's.
fn overlapping_cubes(by: Vec3) -> Mesh {
    let a = primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
    let b = translated(primitives::box_mesh([10.0, 10.0, 10.0]).unwrap(), by);
    combine_meshes(&a, &b)
}

fn far_box(dx: f64) -> Mesh {
    translated(
        primitives::box_mesh([10.0, 10.0, 10.0]).unwrap(),
        Vec3::new(dx, 0.0, 0.0),
    )
}

#[test]
fn inherited_self_intersections_are_accepted_with_sources() {
    let dirty = overlapping_cubes(Vec3::new(3.0, 4.0, 2.5));
    let d = diagnose(&dirty);
    assert!(
        strict_watertight(&d),
        "fixture must be topologically closed: {d:?}"
    );
    assert!(fettle_kernel::inspect(&dirty).unwrap().self_intersecting);

    let clean = far_box(100.0);
    let out = nary_boolean_detailed(BoolKind::Merge, &[dirty.clone(), clean.clone()])
        .expect("inherited intersections must not reject the boolean");
    let mesh = out.mesh.expect("merge produces a mesh");
    assert_eq!(out.inherited_operands, vec![0]);
    assert!(strict_watertight(&diagnose(&mesh)));
    assert!(fettle_kernel::inspect(&mesh).unwrap().self_intersecting);
    assert_eq!(
        inherited_self_intersections_note(&["A".to_string(), "B".to_string()], &[0]),
        Some("Note: the result inherits self-intersections from \"A\".".to_string())
    );

    // A disjoint subtract that returns the primary unchanged keeps the same
    // inherited attribution.
    let sub = nary_boolean_detailed(BoolKind::Subtract, &[dirty, clean]).unwrap();
    assert_eq!(sub.inherited_operands, vec![0]);
    assert!(strict_watertight(&diagnose(&sub.mesh.unwrap())));
}

#[test]
fn new_self_intersections_from_clean_operands_are_rejected() {
    let clean = far_box(100.0);
    let bad_result = overlapping_cubes(Vec3::new(3.0, 4.0, 2.5));
    let err = finish_result(bad_result, BoolKind::Merge, &[&clean])
        .expect_err("clean operands must not excuse a self-intersecting result");
    assert_eq!(err.reason, OpReason::SelfIntersectingResult);
    assert_eq!(err.reason.code(), "self_intersecting_result");
    assert!(err.message.contains("self-intersecting"));
}

#[test]
fn unmatched_new_pairs_are_rejected_even_when_an_operand_is_dirty() {
    let dirty = overlapping_cubes(Vec3::new(3.0, 4.0, 2.5));
    // Result contains the dirty operand's inherited pairs plus a brand-new
    // overlapping pair far away, not explained by either operand's pairs.
    let extra_bad = translated(
        overlapping_cubes(Vec3::new(3.0, 4.0, 2.5)),
        Vec3::new(100.0, 0.0, 0.0),
    );
    let result = combine_meshes(&dirty, &extra_bad);
    assert!(strict_watertight(&diagnose(&result)));
    let clean = far_box(300.0);
    let err = finish_result(result, BoolKind::Merge, &[&dirty, &clean])
        .expect_err("unmatched result pairs must be rejected as new");
    assert_eq!(err.reason, OpReason::SelfIntersectingResult);
}

#[test]
fn operand_not_closed_carries_stable_reason() {
    let open = Mesh {
        positions: vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ],
        tris: vec![[0, 1, 2], [0, 2, 3]],
    };
    let boxm = far_box(10.0);
    let err = nary_boolean_detailed(BoolKind::Subtract, &[open, boxm])
        .expect_err("open operand must fail");
    assert_eq!(err.reason, OpReason::OperandNotClosed);
    assert_eq!(err.reason.code(), "operand_not_closed");
}

#[test]
fn inherited_note_formats_target_order_and_plural_lists() {
    let one = vec!["Main".to_string(), "Box 1".to_string()];
    assert_eq!(
        inherited_self_intersections_note(&one, &[0]).as_deref(),
        Some("Note: the result inherits self-intersections from \"Main\".")
    );
    assert_eq!(
        inherited_self_intersections_note(&one, &[1, 0]).as_deref(),
        Some("Note: the result inherits self-intersections from \"Main\" and \"Box 1\".")
    );
    let three = vec!["A".to_string(), "B".to_string(), "C".to_string()];
    assert_eq!(
        inherited_self_intersections_note(&three, &[0, 1, 2]).as_deref(),
        Some("Note: the result inherits self-intersections from \"A\", \"B\" and \"C\".")
    );
    assert_eq!(inherited_self_intersections_note(&three, &[]), None);
    assert_eq!(OpReason::Other.code(), "boolean_failed");
    assert_eq!(
        OpReason::KernelRejectedGeometry.code(),
        "kernel_rejected_geometry"
    );
}
