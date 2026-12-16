use fettle_geom::shapes::{box_mesh, icosphere};
use fettle_geom::{Vec3, diagnose, strict_watertight};
use std::fs;
use std::path::Path;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fettle")
}

fn tmp_dir(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!(
        "fettle-cli-test-{}-{}-{}",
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

fn write_box_stl(path: &Path, origin: Vec3, size: Vec3) {
    let m = box_mesh(origin, size);
    fs::write(path, fettle_io::stl::write_binary(&m)).unwrap();
}

fn write_broken_box_stl(path: &Path) {
    // cube 10 with one top triangle deleted
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    m.tris.remove(3);
    fs::write(path, fettle_io::stl::write_binary(&m)).unwrap();
}

fn strict_file(path: &Path) -> (bool, f64, usize) {
    let m = fettle_io::read_mesh(path).unwrap();
    let d = diagnose(&m);
    (strict_watertight(&d), d.volume, d.triangles)
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().unwrap()
}

#[test]
fn help_version_and_errors_contract() {
    let o = run(&["--help"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("fettle repair"));
    for c in ["repair", "combine", "convert"] {
        let o = run(&[c, "--help"]);
        assert!(o.status.success(), "{c} --help");
        assert!(!o.stdout.is_empty());
        let o = run(&[c, "--version"]);
        assert!(o.status.success());
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "fettle 0.1.0");
    }
    let o = run(&["--version"]);
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "fettle 0.1.0");
    let o = run(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("USAGE"));
    let o = run(&["bogus"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&o.stderr)
            .trim()
            .ends_with("Run 'fettle --help' for usage.")
    );
    let o = run(&["repair", "/tmp/x.stl", "--nope"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&o.stderr)
            .trim()
            .ends_with("Run 'fettle --help' for usage.")
    );
}

#[test]
fn repair_clean_control_and_json_contract() {
    let dir = tmp_dir("clean");
    let stl = dir.join("clean.stl");
    write_box_stl(&stl, Vec3::ZERO, Vec3::splat(10.0));
    let json = dir.join("r.json");
    let o = run(&[
        "repair",
        stl.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(
        out.contains("Result: Already clean — 0 issues found."),
        "{out}"
    );
    assert!(out.contains("Output: not written (pass -o <out> to save the repaired mesh)."));
    assert!(!out.contains("Fixed:"));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("[repair]"), "{err}");
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(d["schema"], "fettle.repair-report/1");
    assert_eq!(d["result"]["status"], "clean");
    assert_eq!(d["result"]["issues_found"], 0);
    assert!(d["result"]["watertight"].as_bool().unwrap());
    assert!(d["command"].as_str().unwrap().contains("repair"));
}

#[test]
fn repair_then_merge_and_subtract_export_stl_and_3mf_strict() {
    let dir = tmp_dir("pipeline");
    let broken = dir.join("broken.stl");
    let anchor = dir.join("anchor.stl");
    write_broken_box_stl(&broken);
    // cube 10 overlapping cube 10 shifted (5,2,3): union 1720, a-b 720
    write_box_stl(&anchor, Vec3::new(5.0, 2.0, 3.0), Vec3::splat(10.0));

    let repaired_stl = dir.join("repaired.stl");
    let rep_json = dir.join("repair.json");
    let o = run(&[
        "repair",
        broken.to_str().unwrap(),
        "-o",
        repaired_stl.to_str().unwrap(),
        "--json",
        rep_json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("Found 1 open hole"), "{out}");
    assert!(out.contains("Fixed: filled 1 open hole"), "{out}");
    assert!(out.contains("Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight."));
    let (wt, vol, _) = strict_file(&repaired_stl);
    assert!(wt);
    assert!((vol - 1000.0).abs() < 1e-3, "{vol}");
    let rep: serde_json::Value = serde_json::from_slice(&fs::read(&rep_json).unwrap()).unwrap();
    assert_eq!(rep["result"]["status"], "repaired");
    assert_eq!(rep["result"]["issues_remaining"], 0);
    assert_eq!(rep["issues"][0]["category"], "open_holes");

    // repair output as 3MF too
    let repaired_3mf = dir.join("repaired.3mf");
    let o = run(&[
        "repair",
        broken.to_str().unwrap(),
        "-o",
        repaired_3mf.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    let (wt, vol, _) = strict_file(&repaired_3mf);
    assert!(wt);
    assert!((vol - 1000.0).abs() < 1e-3);

    for (op, expect_vol) in [("merge", 1720.0), ("subtract", 720.0)] {
        for ext in ["stl", "3mf"] {
            let out_path = dir.join(format!("{op}.{ext}"));
            let j = dir.join(format!("{op}_{ext}.json"));
            let o = run(&[
                "combine",
                repaired_stl.to_str().unwrap(),
                anchor.to_str().unwrap(),
                "--op",
                op,
                "-o",
                out_path.to_str().unwrap(),
                "--json",
                j.to_str().unwrap(),
            ]);
            assert!(
                o.status.success(),
                "{op} {ext}: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            let stdout = String::from_utf8_lossy(&o.stdout);
            assert!(stdout.contains("Result: Combined —"), "{stdout}");
            assert!(stdout.contains("watertight."), "{stdout}");
            let (wt, vol, tris) = strict_file(&out_path);
            assert!(wt, "{op} {ext} not strict watertight");
            assert!((vol - expect_vol).abs() < 1.0, "{op} {ext} volume {vol}");
            assert!(tris > 0);
            let cj: serde_json::Value = serde_json::from_slice(&fs::read(&j).unwrap()).unwrap();
            assert_eq!(cj["schema"], "fettle.repair-report/1");
            assert_eq!(cj["combine"]["op"], op);
            assert_eq!(cj["combine"]["result"]["watertight"], true);
            if op == "subtract" {
                assert_eq!(cj["combine"]["minus"], "a-b");
            }
        }
    }
    // intersect too
    let inter = dir.join("intersect.stl");
    let o = run(&[
        "combine",
        repaired_stl.to_str().unwrap(),
        anchor.to_str().unwrap(),
        "--op",
        "intersect",
        "-o",
        inter.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    let (wt, vol, _) = strict_file(&inter);
    assert!(wt);
    assert!((vol - 280.0).abs() < 1.0, "{vol}");
}

#[test]
fn thin_walls_warning_threshold_and_no_false_positive_on_thick() {
    let dir = tmp_dir("thin");
    let thin = dir.join("thin.stl");
    fs::write(
        &thin,
        fettle_io::stl::write_binary(&box_mesh(Vec3::ZERO, Vec3::new(20.0, 20.0, 0.4))),
    )
    .unwrap();
    let json = dir.join("thin.json");
    let o = run(&[
        "repair",
        thin.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "thin-wall-only exits 0");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("thin-wall area"), "{out}");
    assert!(out.contains("Warning: thin walls"), "{out}");
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(d["result"]["issues_remaining"], 0);
    assert_eq!(d["result"]["watertight"], true);
    let iw = d["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["category"] == "thin_walls")
        .unwrap();
    assert_eq!(iw["severity"], "warning");
    assert_eq!(iw["outcome"], "unchanged");
    assert_eq!(iw["detail"]["threshold_mm"], 0.8);

    // Changing threshold to 0.2 mm removes the flag.
    let o = run(&["repair", thin.to_str().unwrap(), "--thickness", "0.2"]);
    assert!(o.status.success());
    assert!(!String::from_utf8_lossy(&o.stdout).contains("thin-wall"));

    // Thick solid: no thin-wall line.
    let thick = dir.join("thick.stl");
    write_box_stl(&thick, Vec3::ZERO, Vec3::splat(10.0));
    let o = run(&["repair", thick.to_str().unwrap()]);
    assert!(o.status.success());
    assert!(!String::from_utf8_lossy(&o.stdout).contains("thin-wall"));
}

#[test]
fn simplify_reduces_at_least_half_within_one_percent_and_watertight() {
    let dir = tmp_dir("simplify");
    let dense = dir.join("dense.stl");
    let m = icosphere(10.0, 4); // 5120 triangles
    let vol_before = m.signed_volume();
    fs::write(&dense, fettle_io::stl::write_binary(&m)).unwrap();
    let out = dir.join("out.stl");
    let json = dir.join("simp.json");
    let o = run(&[
        "repair",
        dense.to_str().unwrap(),
        "--simplify",
        "0.5",
        "-o",
        out.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.contains("Reduced:"), "{stdout}");
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    let s = &d["result"]["simplify"];
    assert_eq!(s["applied"], true);
    assert!(s["after_triangles"].as_u64().unwrap() <= 5120 / 2);
    assert!(s["volume_change_pct"].as_f64().unwrap() <= 1.0);
    let (wt, vol, tris) = strict_file(&out);
    assert!(wt);
    assert!((vol - vol_before).abs() / vol_before <= 0.01);
    assert_eq!(tris as u64, s["after_triangles"].as_u64().unwrap());
    // Impossible target is rejected with exit 1 and keeps the repaired mesh.
    let o = run(&[
        "repair",
        dense.to_str().unwrap(),
        "--simplify",
        "3",
        "-o",
        dir.join("out2.stl").to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stdout).contains("Could not simplify:"));
}

#[test]
fn convert_preserves_colors_for_3mf_and_warns_when_dropping() {
    let dir = tmp_dir("convert");
    let ply = dir.join("col.ply");
    // 2 triangles, 3 colours
    let ply_txt = "ply\nformat ascii 1.0\nelement vertex 4\nproperty float x\nproperty float y\nproperty float z\nproperty uchar red\nproperty uchar green\nproperty uchar blue\nelement face 2\nproperty list uchar int vertex_indices\nend_header\n0 0 0 255 0 0\n10 0 0 255 0 0\n10 10 0 0 255 0\n0 10 0 0 0 255\n3 0 1 2\n3 0 2 3\n";
    fs::write(&ply, ply_txt).unwrap();
    let f3 = dir.join("col.3mf");
    let o = run(&["convert", ply.to_str().unwrap(), "-o", f3.to_str().unwrap()]);
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("colours preserved (3 colours)"), "{out}");
    let rm = fettle_io::read_mesh_ex(&f3).unwrap();
    assert_eq!(rm.colors.as_ref().unwrap().len(), rm.mesh.positions.len());

    // 3MF -> 3MF keeps colours
    let f3b = dir.join("col2.3mf");
    let j = dir.join("conv.json");
    let o = run(&[
        "convert",
        f3.to_str().unwrap(),
        "-o",
        f3b.to_str().unwrap(),
        "--json",
        j.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("colours preserved (3 colours)"));
    let cj: serde_json::Value = serde_json::from_slice(&fs::read(&j).unwrap()).unwrap();
    assert_eq!(cj["schema"], "fettle.convert-report/1");
    assert_eq!(cj["input"]["colours"], 3);
    assert_eq!(cj["output"]["colours_preserved"], true);

    // 3MF -> STL drops colours with a warning
    let stl = dir.join("col.stl");
    let o = run(&["convert", f3.to_str().unwrap(), "-o", stl.to_str().unwrap()]);
    assert!(o.status.success());
    assert!(
        String::from_utf8_lossy(&o.stderr)
            .contains("warning: colours dropped — stl cannot store colours.")
    );
    assert!(String::from_utf8_lossy(&o.stdout).contains("colours not preserved."));

    // STL -> 3MF: colours not applicable
    let o = run(&[
        "convert",
        stl.to_str().unwrap(),
        "-o",
        dir.join("plain.3mf").to_str().unwrap(),
    ]);
    assert!(o.status.success());
    assert!(
        String::from_utf8_lossy(&o.stdout).contains("colours not applicable (source has none)")
    );
}

#[test]
fn error_copy_for_unsupported_zero_triangle_and_missing_output() {
    let dir = tmp_dir("errors");
    let step = dir.join("part.step");
    fs::write(&step, b"solid").unwrap();
    let o = run(&[
        "convert",
        step.to_str().unwrap(),
        "-o",
        dir.join("x.stl").to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("cannot read"), "{e}");
    assert!(
        e.contains("unsupported format '.step'. Fettle reads STL, OBJ, PLY, and 3MF."),
        "{e}"
    );
    assert!(!dir.join("x.stl").exists());

    // zero-triangle binary STL
    let empty = dir.join("empty.stl");
    let mut bytes = vec![0u8; 80];
    bytes[..6].copy_from_slice(b"Fettle");
    bytes.extend_from_slice(&0u32.to_le_bytes());
    fs::write(&empty, &bytes).unwrap();
    let o = run(&[
        "repair",
        empty.to_str().unwrap(),
        "-o",
        dir.join("empty_out.stl").to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(
        e.contains("cannot repair") && e.contains("0 triangles"),
        "{e}"
    );
    assert!(!dir.join("empty_out.stl").exists());

    // convert missing -o
    let ok = dir.join("ok.stl");
    write_box_stl(&ok, Vec3::ZERO, Vec3::splat(2.0));
    let o = run(&["convert", ok.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("convert needs -o"), "{e}");
}
