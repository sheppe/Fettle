// SPDX-License-Identifier: MIT
//! F13-4 / D-F13-10: CLI combine must proceed on inherited residual
//! self-intersections (unit gate decision tests live in
//! `crates/ops/tests/operand_gate.rs`; owner-fixture repro is run on scratch).

use fettle_geom::Vec3;
use fettle_geom::shapes::{box_mesh, grid_cube};
use std::fs;
use std::path::Path;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fettle")
}

fn tmp_dir(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!(
        "fettle-cli-combine-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

/// Closed single-shell grid cube whose top patch is pushed through the bottom
/// face (x/y shifted off the bottom grid diagonals so the strict detector sees
/// crossing pairs). Small deterministic inherited-self-intersection operand.
fn self_intersecting_fold() -> fettle_geom::Mesh {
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
    mesh
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

#[test]
fn combine_proceeds_on_inherited_self_intersecting_operand() {
    let dir = tmp_dir("inherited");
    let fold = dir.join("fold.stl");
    let b = dir.join("box.stl");
    let out = dir.join("out.stl");
    let json = dir.join("rep.json");
    fs::write(
        &fold,
        fettle_io::stl::write_binary(&self_intersecting_fold()),
    )
    .unwrap();
    let mut bm = box_mesh(Vec3::new(200.0, 0.0, 0.0), Vec3::splat(10.0));
    // Ensure a clean disjoint box; append a far cube is unnecessary.
    fs::write(&b, fettle_io::stl::write_binary(&bm)).unwrap();
    bm.tris.clear();
    let o = run(&[
        "combine",
        fold.to_str().unwrap(),
        b.to_str().unwrap(),
        "--op",
        "merge",
        "-o",
        out.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "stdout={stdout}\nstderr={stderr}");
    assert!(out.is_file(), "output must be written");
    assert!(
        stdout.contains("Note: the result inherits self-intersections from \"fold\"."),
        "inherited note missing: {stdout}"
    );
    assert!(!stdout.contains("Combine blocked"), "{stdout}");
    let rep: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(rep["result"]["status"], "combined");
    assert_eq!(rep["result"]["watertight"], true);
    let notes = rep["notes"].as_array().unwrap();
    assert!(
        notes
            .iter()
            .any(|n| n["code"] == "inherited_self_intersections"),
        "{notes:?}"
    );
    // The operand repair report is honest and checked/counted (Branch A).
    let inputs = rep["combine"]["inputs"].as_array().unwrap();
    assert_eq!(inputs[0]["pre"]["self_intersections_checked"], true);
    assert_eq!(inputs[0]["post"]["self_intersections_checked"], true);
    assert!(inputs[0]["post"]["self_intersections"].as_u64().unwrap() > 0);
    let out_mesh = fettle_io::read_mesh(&out).unwrap();
    let d = fettle_geom::diagnose(&out_mesh);
    assert!(
        fettle_geom::strict_watertight(&d),
        "output must be strict: {d:?}"
    );
    let _ = fs::remove_dir_all(&dir);
    let _ = Path::new(".");
}
