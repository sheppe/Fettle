// SPDX-License-Identifier: MIT
//! CLI paths for the simplify strict-watertight guard: `fettle repair
//! --simplify` and `fettle run` script simplify both surface the honest error
//! with exit 1 and never write/keep a non-watertight decimation.

use fettle_geom::{Mesh, diagnose, shapes::grid_cube, strict_watertight, weld_exact};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command as Proc;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-sg-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn hash3(x: f64, y: f64, z: f64, seed: u64) -> f64 {
    let mut h = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for v in [x, y, z] {
        h ^= (v * 100_000.0).round() as i64 as u64;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 27;
    }
    ((h & 0xffff) as f64 / 32767.5) - 1.0
}

fn noisy_mesh() -> Mesh {
    let mut mesh = grid_cube(18, 18.0);
    for p in &mut mesh.positions {
        let s = 1.0 + 0.05 * hash3(p.x, p.y, p.z, 3);
        p.x *= s;
        p.y *= s;
        p.z *= s;
    }
    let (welded, _) = weld_exact(&mesh);
    welded
}

fn write_fixture(dir: &Path) -> PathBuf {
    let m = noisy_mesh();
    assert_eq!(m.tris.len(), 3888);
    assert!(strict_watertight(&diagnose(&m)));
    let p = dir.join("noisy.stl");
    fs::write(&p, fettle_io::stl::write_binary(&m)).unwrap();
    p
}

#[test]
fn repair_simplify_nonwatertight_decimation_exits_1_and_keeps_original() {
    let dir = tmpdir("repair");
    let stl = write_fixture(&dir);
    let out = dir.join("out.stl");
    let json = dir.join("report.json");
    let o = Proc::new(env!("CARGO_BIN_EXE_fettle"))
        .args([
            "repair",
            stl.to_str().unwrap(),
            "--simplify",
            "0.4",
            "-o",
            out.to_str().unwrap(),
            "--json",
            json.to_str().unwrap(),
        ])
        .output()
        .expect("run fettle repair");
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "stdout={stdout}\nstderr={stderr}");
    assert!(
        stdout.contains(
            "Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged."
        ),
        "stdout={stdout}"
    );
    let rep: serde_json::Value =
        serde_json::from_slice(&fs::read(&json).expect("report written")).unwrap();
    let simp = &rep["result"]["simplify"];
    assert_eq!(simp["applied"], false, "simp={simp}");
    assert!(
        simp["reason"]
            .as_str()
            .is_some_and(|r| r.contains("the simplified mesh was not watertight")),
        "simp={simp}"
    );
    // Output (if written) must be the original/repaired mesh, never a broken decimation.
    assert!(out.is_file(), "repaired mesh should still be written");
    let kept = fettle_io::read_mesh(&out).unwrap();
    let d = diagnose(&kept);
    assert!(
        strict_watertight(&d),
        "kept output must stay strict watertight: {d:?}"
    );
    assert_eq!(kept.tris.len(), 3888);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_script_simplify_guard_is_transactional_and_exits_1() {
    let dir = tmpdir("script");
    let stl = write_fixture(&dir);
    let script = dir.join("simplify.json");
    let report = dir.join("report.json");
    fs::write(
        &script,
        serde_json::to_string_pretty(&serde_json::json!({
            "version": 1,
            "unit": "mm",
            "commands": [
                {"cmd": "import", "path": stl.to_str().unwrap(), "name": "noisy"},
                {"cmd": "simplify", "ratio": 0.4}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let o = Proc::new(env!("CARGO_BIN_EXE_fettle"))
        .args([
            "run",
            script.to_str().unwrap(),
            "--json",
            report.to_str().unwrap(),
        ])
        .output()
        .expect("run fettle run");
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "stdout={stdout}\nstderr={stderr}");
    assert!(
        stderr.contains("the simplified mesh was not watertight — the original mesh is unchanged"),
        "stderr={stderr}"
    );
    let rep: serde_json::Value =
        serde_json::from_slice(&fs::read(&report).expect("report written")).unwrap();
    assert_eq!(rep["status"], "operation_failed");
    assert_eq!(rep["failed_command"], 2);
    let objs = rep["scene"]["objects"].as_array().expect("objects");
    assert_eq!(objs.len(), 1);
    assert_eq!(
        objs[0]["triangles"].as_u64(),
        Some(3888),
        "scene object must be unchanged after simplify error: {}",
        objs[0]
    );
    let _ = fs::remove_dir_all(&dir);
}
