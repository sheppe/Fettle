// SPDX-License-Identifier: MIT
//! DR9-F1 cavity parity: nesting depth, expected sign, diagnostics and
//! normalization preserve legitimate cavities and still fix wrong shells.

use fettle_geom::{
    DiagnoseOptions, Mesh, Vec3, diagnose_welded, diagnose_welded_with,
    normalize_shell_orientation,
    shapes::{box_mesh, icosphere},
    shell_nesting, strict_watertight,
};

fn append(dst: &mut Mesh, src: &Mesh) {
    let base = dst.positions.len() as u32;
    dst.positions.extend_from_slice(&src.positions);
    dst.tris.extend(
        src.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
}

fn cube(lo: f64, hi: f64, reversed: bool) -> Mesh {
    let mut m = box_mesh(Vec3::splat(lo), Vec3::splat(hi - lo));
    if reversed {
        for t in &mut m.tris {
            t.swap(1, 2);
        }
    }
    m
}

fn nested(shells: &[(f64, f64, bool)]) -> Mesh {
    let mut m = Mesh::default();
    for &(lo, hi, reversed) in shells {
        append(&mut m, &cube(lo, hi, reversed));
    }
    m
}

#[test]
fn disjoint_solids_are_depth_zero_positive_and_not_inverted() {
    let mut m = cube(-5.0, -1.0, false);
    let other = box_mesh(Vec3::splat(2.0), Vec3::splat(4.0));
    append(&mut m, &other);
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 2, "{info:?}");
    for s in &info {
        assert!(s.closed, "{s:?}");
        assert_eq!(s.depth, 0, "{s:?}");
        assert!(s.expected_positive);
        assert!(!s.inverted);
        assert!(!s.legitimate_cavity);
    }
    let d = diagnose_welded(&m);
    assert_eq!(d.shells, 2);
    assert_eq!(d.inverted_shells, 0);
    assert!(strict_watertight(&d));
}

#[test]
fn valid_cavity_at_depth_one_is_negative_expected_and_preserved() {
    // Outer cube [-5,5], reversed inner cavity cube [-2,2].
    let mut m = nested(&[(-5.0, 5.0, false), (-2.0, 2.0, true)]);
    let before = m.signed_volume();
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 2, "{info:?}");
    let outer = info.iter().find(|s| s.volume > 0.0).unwrap();
    let cavity = info.iter().find(|s| s.volume < 0.0).unwrap();
    assert_eq!(outer.depth, 0);
    assert!(outer.expected_positive && !outer.inverted);
    assert_eq!(cavity.depth, 1);
    assert!(!cavity.expected_positive);
    assert!(
        !cavity.inverted,
        "negative at odd depth is legitimate: {cavity:?}"
    );
    assert!(cavity.legitimate_cavity);
    let d = diagnose_welded(&m);
    assert_eq!(
        d.inverted_shells, 0,
        "valid cavity must not count inverted: {d:?}"
    );
    assert!(strict_watertight(&d));
    assert!((d.volume - (1000.0 - 64.0)).abs() < 1e-6, "{}", d.volume);

    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells, 2);
    assert_eq!(stats.shells_flipped, 0);
    assert_eq!(stats.faces_flipped, 0);
    assert_eq!(stats.legitimate_cavities, 1);
    assert!((m.signed_volume() - before).abs() < 1e-9);
    let after = diagnose_welded(&m);
    assert_eq!(after.inverted_shells, 0);
    assert_eq!(after.shells, 2);
}

#[test]
fn positive_shell_at_odd_depth_is_never_inverted_or_flipped() {
    // Negative-root parity (D-F13-8): outer solid + positive embedded solid at
    // depth 1 + a legitimate negative cavity at depth 1. The positive shell has
    // the "wrong" sign for odd depth but must never be counted or flipped.
    let mut m = nested(&[(-10.0, 10.0, false), (-4.0, 4.0, false), (-9.0, -8.0, true)]);
    let before = m.signed_volume();
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 3, "{info:?}");
    let positive = info
        .iter()
        .find(|s| s.volume > 0.0 && s.depth == 1)
        .expect("positive depth-1 shell");
    assert!(!positive.expected_positive);
    assert!(
        !positive.inverted,
        "positive shells are never inverted: {positive:?}"
    );
    assert!(!positive.legitimate_cavity);
    let cavity = info
        .iter()
        .find(|s| s.volume < 0.0 && s.depth == 1)
        .expect("negative cavity shell");
    assert!(cavity.legitimate_cavity && !cavity.inverted, "{cavity:?}");
    let d = diagnose_welded(&m);
    assert_eq!(d.inverted_shells, 0, "{d:?}");
    assert_eq!(d.shells, 3);
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0);
    assert_eq!(stats.faces_flipped, 0);
    assert_eq!(stats.legitimate_cavities, 1);
    assert!((m.signed_volume() - before).abs() < 1e-9);
}

#[test]
fn nested_solid_in_cavity_has_depth_two_and_expects_positive() {
    // outer solid depth0, reversed cavity depth1, inner solid depth2.
    let mut m = nested(&[(-10.0, 10.0, false), (-7.0, 7.0, true), (-2.0, 2.0, false)]);
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 3, "{info:?}");
    let mut by_depth: Vec<_> = info.iter().collect();
    by_depth.sort_by_key(|s| s.depth);
    assert_eq!(
        by_depth.iter().map(|s| s.depth).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert!(by_depth[0].expected_positive && !by_depth[0].inverted);
    assert!(
        !by_depth[1].expected_positive && !by_depth[1].inverted && by_depth[1].legitimate_cavity
    );
    assert!(by_depth[2].expected_positive && !by_depth[2].inverted);
    let d = diagnose_welded(&m);
    assert_eq!(d.inverted_shells, 0, "{d:?}");
    let before = m.signed_volume();
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0);
    assert_eq!(stats.legitimate_cavities, 1);
    assert!((m.signed_volume() - before).abs() < 1e-9);

    // Flipping the depth-2 inner solid (negative volume) must be corrected.
    let mut bad = nested(&[(-10.0, 10.0, false), (-7.0, 7.0, true), (-2.0, 2.0, true)]);
    let bad_info = shell_nesting(&bad);
    let inner = bad_info.iter().find(|s| s.depth == 2).unwrap();
    assert!(
        inner.inverted,
        "signed volume at depth 2 must be positive: {inner:?}"
    );
    assert_eq!(diagnose_welded(&bad).inverted_shells, 1);
    let fix = normalize_shell_orientation(&mut bad);
    assert_eq!(fix.shells_flipped, 1);
    let fixed_info = shell_nesting(&bad);
    let inner_fixed = fixed_info.iter().find(|s| s.depth == 2).unwrap();
    assert!(inner_fixed.volume > 0.0 && !inner_fixed.inverted);
    assert_eq!(diagnose_welded(&bad).inverted_shells, 0);
}

#[test]
fn three_level_nesting_expects_alternating_signs() {
    // Depth 0 (+), 1 (- cavity), 2 (+ solid in cavity), 3 (- cavity in that solid).
    let mut m = nested(&[
        (-20.0, 20.0, false),
        (-16.0, 16.0, true),
        (-10.0, 10.0, false),
        (-4.0, 4.0, true),
    ]);
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 4, "{info:?}");
    let mut by_depth: Vec<_> = info.iter().collect();
    by_depth.sort_by_key(|s| s.depth);
    assert_eq!(
        by_depth.iter().map(|s| s.depth).collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    for s in &by_depth {
        assert!(s.closed);
        assert_eq!(s.expected_positive, s.depth % 2 == 0, "{s:?}");
        assert!(
            !s.inverted,
            "correctly signed shell must not be inverted: {s:?}"
        );
        assert_eq!(s.legitimate_cavity, s.depth % 2 == 1, "{s:?}");
    }
    let d = diagnose_welded(&m);
    assert_eq!(d.inverted_shells, 0);
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0);
    assert_eq!(stats.legitimate_cavities, 2);
}

#[test]
fn open_shell_is_not_a_cavity_container_and_keeps_legacy_handling() {
    // Open outer cube (one face missing) with a small closed cube inside. The
    // open shell is not closed, so it cannot make the inner shell a cavity.
    let mut open = cube(-10.0, 10.0, false);
    open.tris.pop();
    let mut m = open.clone();
    append(&mut m, &cube(-2.0, 2.0, false));
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 2, "{info:?}");
    let open_info = info.iter().find(|s| !s.closed).expect("open shell");
    let inner = info.iter().find(|s| s.closed).expect("closed inner shell");
    assert_eq!(open_info.depth, 0);
    assert!(!open_info.legitimate_cavity);
    assert_eq!(inner.depth, 0, "open shell must not contain another shell");
    assert!(inner.expected_positive && !inner.inverted);
    let d = diagnose_welded(&m);
    assert_eq!(d.shells, 2);
    assert_eq!(d.inverted_shells, 0, "{d:?}");

    // Open shell with negative signed volume retains the legacy inverted flag
    // (not a parity cavity), and normalization still flips it.
    let mut neg_open = open;
    for t in &mut neg_open.tris {
        t.swap(1, 2);
    }
    let info = shell_nesting(&neg_open);
    assert!(
        info.iter()
            .any(|s| !s.closed && s.volume < 0.0 && s.inverted)
    );
    assert!(info.iter().all(|s| !s.legitimate_cavity));
    let mut m2 = neg_open;
    let stats = normalize_shell_orientation(&mut m2);
    assert_eq!(stats.shells_flipped, 1);
    assert_eq!(stats.legitimate_cavities, 0);
    assert!(m2.signed_volume() > 0.0);
}

#[test]
fn diagnose_options_bound_is_explicit_and_default_stays_50k() {
    // Two overlapping closed cubes: strict topology but non-adjacent faces cross.
    let mut mesh = cube(-5.0, 5.0, false);
    append(&mut mesh, &cube(-2.0, 8.0, false));
    assert_eq!(
        DiagnoseOptions::default().self_intersection_max_tris,
        50_000
    );
    let d = diagnose_welded(&mesh);
    assert!(d.self_intersections_checked);
    assert!(d.self_intersections > 0, "{d:?}");
    let n = mesh.tris.len();
    // A caller can raise the bound without changing the global default.
    let raised = diagnose_welded_with(
        &mesh,
        &DiagnoseOptions {
            self_intersection_max_tris: n,
            ..DiagnoseOptions::default()
        },
    );
    assert!(raised.self_intersections_checked);
    assert_eq!(raised.self_intersections, d.self_intersections);
    // Below the configured bound the check is skipped (Branch B shape).
    let skipped = diagnose_welded_with(
        &mesh,
        &DiagnoseOptions {
            self_intersection_max_tris: n - 1,
            ..DiagnoseOptions::default()
        },
    );
    assert!(!skipped.self_intersections_checked);
    assert_eq!(skipped.self_intersections, 0);
    let disabled = diagnose_welded_with(
        &mesh,
        &DiagnoseOptions {
            check_self_intersections: false,
            ..DiagnoseOptions::default()
        },
    );
    assert!(!disabled.self_intersections_checked);
    assert_eq!(disabled.self_intersections, 0);
    // The default entry point still keeps its 50k policy.
    assert!(diagnose_welded(&mesh).self_intersections_checked);
}

#[test]
fn tiny_positive_inner_debris_is_never_flagged_even_beside_a_cavity() {
    // Owlbear-like tiny positive inner components: negative-root parity must
    // ignore them (no flip, no inverted count) regardless of tiny volume.
    let mut m = nested(&[(-5.0, 5.0, false), (-2.0, -1.98, false), (-4.5, -4.0, true)]);
    let before = m.signed_volume();
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 3, "{info:?}");
    let tiny = info
        .iter()
        .min_by(|a, b| a.volume.abs().total_cmp(&b.volume.abs()))
        .unwrap();
    assert!(tiny.volume > 0.0 && tiny.closed);
    assert!(
        !tiny.inverted,
        "positive debris must not be inverted: {tiny:?}"
    );
    assert!(!tiny.legitimate_cavity);
    let d = diagnose_welded(&m);
    assert_eq!(d.inverted_shells, 0, "{d:?}");
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0, "{stats:?}");
    assert_eq!(stats.faces_flipped, 0);
    assert!((m.signed_volume() - before).abs() < 1e-9);
}

#[test]
fn tangent_cavity_is_classified_by_majority_samples() {
    let mut m = icosphere(10.0, 2);
    let mut inner = icosphere(4.0, 2);
    for p in &mut inner.positions {
        p.z -= 6.0; // touches the outer south pole at z = -10
        // Pitfall: modifying then flipping below; translate only here.
    }
    for t in &mut inner.tris {
        t.swap(1, 2);
    }
    append(&mut m, &inner);
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 2, "{info:?}");
    let cavity = info
        .iter()
        .find(|s| s.volume < 0.0)
        .expect("negative shell");
    assert_eq!(
        cavity.depth, 1,
        "tangent cavity is still inside: {cavity:?}"
    );
    assert!(cavity.legitimate_cavity && !cavity.inverted, "{cavity:?}");
    assert!(
        !cavity.ambiguous,
        "majority samples clear tangency: {cavity:?}"
    );
    assert_eq!(diagnose_welded(&m).inverted_shells, 0);
    let before = m.signed_volume();
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0);
    assert!((m.signed_volume() - before).abs() < 1e-9);
}

#[test]
fn coincident_opposite_shells_are_ambiguous_and_left_unchanged() {
    let mut m = cube(-5.0, 5.0, false);
    append(&mut m, &cube(-5.0, 5.0, true));
    let info = shell_nesting(&m);
    assert_eq!(info.len(), 2, "{info:?}");
    let negative = info
        .iter()
        .find(|s| s.volume < 0.0)
        .expect("negative shell");
    assert!(
        negative.ambiguous,
        "coincident boundary samples are ambiguous: {negative:?}"
    );
    assert!(!negative.inverted);
    assert!(!negative.legitimate_cavity);
    let d = diagnose_welded(&m);
    assert_eq!(d.inverted_shells, 0, "{d:?}");
    let before = m.tris.clone();
    let stats = normalize_shell_orientation(&mut m);
    assert_eq!(stats.shells_flipped, 0, "{stats:?}");
    assert_eq!(stats.faces_flipped, 0);
    assert_eq!(m.tris, before);
}
