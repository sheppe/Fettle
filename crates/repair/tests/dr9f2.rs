// SPDX-License-Identifier: MIT
//! DR9-F2 per-pass pair-count regression tests on small deterministic meshes.

use fettle_geom::shapes::{box_mesh, grid_cube};
use fettle_geom::{
    Mesh, Vec3, count_self_intersections, diagnose_welded, strict_watertight, weld_exact,
};
use fettle_repair::{RepairOptions, repair_with_options};

fn opts() -> RepairOptions {
    RepairOptions {
        validate_with_kernel: false,
        ..RepairOptions::default()
    }
}

fn append(dst: &mut Mesh, src: &Mesh) {
    let base = dst.positions.len() as u32;
    dst.positions.extend_from_slice(&src.positions);
    dst.tris.extend(
        src.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
}

fn roundtrip_strict(mesh: &Mesh) -> fettle_geom::Diagnostics {
    let bytes = fettle_io::stl::write_binary(mesh);
    let (reread, _) = fettle_io::stl::read_ex(&bytes).unwrap();
    let (welded, _) = weld_exact(&reread);
    let d = diagnose_welded(&welded);
    assert!(strict_watertight(&d), "STL round-trip not strict: {d:?}");
    d
}

fn oriented_tetra(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> [[u32; 3]; 4] {
    // Outward winding for tetra (0,1,2,3) in the fixture orientation.
    let mut tris = [[0u32, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let vol = (b - a).dot((c - a).cross(d - a));
    if vol < 0.0 {
        for t in &mut tris {
            t.swap(1, 2);
        }
    }
    tris
}

fn two_tetra_pinch() -> Mesh {
    let positions = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.25, 0.0),
        Vec3::new(0.0, 0.0, 0.25),
        Vec3::new(0.0, -0.25, 0.0),
        Vec3::new(0.0, 0.0, -0.25),
    ];
    let mut tris: Vec<[u32; 3]> =
        oriented_tetra(positions[0], positions[1], positions[2], positions[3]).to_vec();
    for t in oriented_tetra(positions[0], positions[1], positions[4], positions[5]) {
        tris.push(t.map(|i| match i {
            2 => 4,
            3 => 5,
            other => other,
        }));
    }
    weld_exact(&Mesh { positions, tris }).0
}

#[test]
fn bowtie_split_adds_no_pairs_and_survives_stl_roundtrip() {
    let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    append(&mut mesh, &box_mesh(Vec3::splat(10.0), Vec3::splat(10.0)));
    let out = repair_with_options(&mesh, &opts());
    let r = &out.report;
    assert_eq!(r.pre.non_manifold_vertices, 1, "{:?}", r.pre);
    assert_eq!(r.post.non_manifold_vertices, 0, "{:?}", r.post);
    assert!(strict_watertight(&r.post));
    assert!(count_self_intersections(&out.mesh, None, 100) == 0);
    assert!(
        r.actions_taken
            .iter()
            .any(|a| a.code == "split_bowtie_vertices")
    );
    let d = roundtrip_strict(&out.mesh);
    assert_eq!(d.non_manifold_vertices, 0, "{d:?}");
    assert_eq!(count_self_intersections(&weld_exact(&mesh).0, None, 100), 0);
}

#[test]
fn pinch_split_adds_no_pairs_and_survives_stl_roundtrip() {
    let mesh = two_tetra_pinch();
    let out = repair_with_options(&mesh, &opts());
    let r = &out.report;
    assert!(r.pre.non_manifold_edges >= 1, "{:?}", r.pre);
    assert_eq!(r.post.non_manifold_edges, 0, "{:?}", r.post);
    assert!(strict_watertight(&r.post));
    assert_eq!(count_self_intersections(&out.mesh, None, 100), 0);
    assert!(
        r.actions_taken
            .iter()
            .any(|a| a.code == "split_pinch_vertices")
    );
    let d = roundtrip_strict(&out.mesh);
    assert_eq!(d.non_manifold_edges, 0, "{d:?}");
}

#[test]
fn square_hole_fill_adds_no_pairs_and_survives_stl_roundtrip() {
    let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    mesh.tris.pop(); // remove second top triangle
    mesh.tris.pop(); // remove first top triangle -> 4-vertex loop
    let out = repair_with_options(&mesh, &opts());
    let r = &out.report;
    assert!(r.pre.boundary_edges >= 3, "{:?}", r.pre);
    assert_eq!(r.post.boundary_edges, 0, "{:?}", r.post);
    assert!(strict_watertight(&r.post));
    assert_eq!(count_self_intersections(&out.mesh, None, 100), 0);
    assert!(r.actions_taken.iter().any(|a| a.code == "fill_holes"));
    let d = roundtrip_strict(&out.mesh);
    assert_eq!(d.boundary_edges, 0, "{d:?}");
}

#[test]
fn small_self_intersecting_fold_does_not_grow_pairs() {
    let n = 24usize;
    let s = 20.0f64;
    let mut mesh = grid_cube(n, s);
    for p in &mut mesh.positions {
        if (p.z - s).abs() < 1e-9 && p.x > 1.0 && p.x < 19.0 && p.y > 1.0 && p.y < 19.0 {
            p.z = -4.0;
            p.x += 0.137;
            p.y += 0.071;
        }
    }
    let pre_pairs = count_self_intersections(&weld_exact(&mesh).0, None, 100_000);
    assert!(pre_pairs > 0, "fixture must self-intersect");
    let out = repair_with_options(&mesh, &opts());
    let post_pairs = count_self_intersections(&out.mesh, None, 100_000);
    assert!(
        post_pairs <= pre_pairs,
        "repair added pairs: {pre_pairs} -> {post_pairs}"
    );
    assert!(strict_watertight(&out.report.post));
    let d = roundtrip_strict(&out.mesh);
    assert_eq!(d.non_manifold_vertices, 0);
}
