// SPDX-License-Identifier: MIT
//! R1 regression: `fettle run --json` command entries carry `extra_lines`
//! whenever the outcome produced extra stdout lines (e.g. boolean deep-repair
//! notes), without changing existing report fields.

use fettle_geom::{Mesh, Vec3, shapes::box_mesh};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command as Proc;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-r1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Closed 20 mm box with one face replaced by a near-collinear sliver fan:
/// single-pass repair leaves it non-watertight, deep repair converges.
fn sliver_face_box() -> Mesh {
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(20.0));
    let t = m.tris[0];
    let a = m.positions[t[0] as usize];
    let b = m.positions[t[1] as usize];
    let c = m.positions[t[2] as usize];
    let map = |x: f64, y: f64| a + (b - a) * x + (c - a) * y;
    let (cx, cy) = (1.0 / 3.0, 1.0 / 3.0);
    let (dx, dy) = (1e-5, 1e-9);
    let iu = m.positions.len() as u32;
    m.positions.push(map(cx - dx, cy));
    m.positions.push(map(cx + dx, cy));
    m.positions.push(map(cx, cy + dy));
    let (iv, iw) = (iu + 1, iu + 2);
    m.tris[0] = [t[0], t[1], iv];
    m.tris.push([t[0], iv, iu]);
    m.tris.push([t[1], t[2], iw]);
    m.tris.push([t[1], iw, iv]);
    m.tris.push([t[2], t[0], iu]);
    m.tris.push([t[2], iu, iw]);
    m.tris.push([iu, iv, iw]);
    m
}

fn write_stl(path: &Path, mesh: &Mesh) {
    std::fs::write(path, fettle_io::stl::write_binary(mesh)).unwrap();
}

#[test]
fn run_report_includes_deep_repair_extra_lines_for_boolean() {
    let dir = tmpdir("boolean-note");
    let sliver = dir.join("sliver.stl");
    let clean = dir.join("clean.stl");
    write_stl(&sliver, &sliver_face_box());
    write_stl(
        &clean,
        &box_mesh(Vec3::new(8.0, 0.0, 0.0), Vec3::splat(20.0)),
    );
    let script = dir.join("script.json");
    let report = dir.join("report.json");
    std::fs::write(
        &script,
        serde_json::to_string_pretty(&json!({
            "version": 1,
            "unit": "mm",
            "commands": [
                {"cmd": "import", "path": sliver, "name": "s"},
                {"cmd": "import", "path": clean, "name": "b"},
                {"cmd": "boolean", "op": "merge", "targets": ["s", "b"]}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let out = Proc::new(env!("CARGO_BIN_EXE_fettle"))
        .args([
            "run",
            script.to_str().unwrap(),
            "--json",
            report.to_str().unwrap(),
        ])
        .output()
        .expect("run fettle");
    assert!(
        out.status.success(),
        "fettle run failed: stdout={}\nstderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Deep repair was used for s."),
        "stdout={stdout}"
    );
    let rep: Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(rep["schema"], "fettle.run-report/1");
    assert_eq!(rep["status"], "ok");
    let cmds = rep["commands"].as_array().unwrap();
    assert_eq!(cmds.len(), 3);
    // Import commands produced no extra lines, so the key stays absent.
    assert!(cmds[0].get("extra_lines").is_none());
    assert!(cmds[1].get("extra_lines").is_none());
    let bool_cmd = &cmds[2];
    assert_eq!(bool_cmd["status"], "ok");
    assert!(
        bool_cmd["result"]
            .as_str()
            .is_some_and(|r| r.starts_with("Boolean: Merge")),
        "result={}",
        bool_cmd["result"]
    );
    assert_eq!(
        bool_cmd["extra_lines"],
        json!(["Deep repair was used for s."]),
        "boolean command entry must carry the deep-repair note"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
