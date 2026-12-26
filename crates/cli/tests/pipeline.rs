// SPDX-License-Identifier: MIT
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
    let ver = format!("fettle {}", env!("CARGO_PKG_VERSION"));
    let o = run(&["--help"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("fettle repair"));
    for c in ["repair", "combine", "convert"] {
        let o = run(&[c, "--help"]);
        assert!(o.status.success(), "{c} --help");
        assert!(!o.stdout.is_empty());
        let o = run(&[c, "--version"]);
        assert!(o.status.success());
        assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), ver.as_str());
    }
    let o = run(&["--version"]);
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), ver.as_str());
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
    assert!(
        out.contains("Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight."),
        "{out}"
    );
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(d["result"]["issues_remaining"], 0);
    assert_eq!(d["result"]["issues_found"], 0);
    assert_eq!(d["result"]["issues_fixed"], 0);
    assert_eq!(d["result"]["warnings"], 1);
    assert_eq!(d["result"]["status"], "checked");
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
    let fail_out = String::from_utf8_lossy(&o.stdout);
    assert!(fail_out.contains("Could not simplify:"), "{fail_out}");
    let result_pos = fail_out.find("Result:").expect("Result line printed");
    let fail_pos = fail_out.find("Could not simplify:").unwrap();
    assert!(
        result_pos < fail_pos,
        "Result line must print before the simplify failure: {fail_out}"
    );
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

#[test]
fn flipped_face_uses_one_unit_faces_across_found_fixed_result() {
    let dir = tmp_dir("flip");
    let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    m.tris[0].swap(1, 2);
    let stl = dir.join("flip.stl");
    fs::write(&stl, fettle_io::stl::write_binary(&m)).unwrap();
    let json = dir.join("flip.json");
    let o = run(&[
        "repair",
        stl.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("Found 1 flipped face (warning)"), "{out}");
    assert!(out.contains("Fixed: reoriented 1 face."), "{out}");
    assert!(
        out.contains("Result: Repaired — 1 found, 1 fixed, 0 remaining."),
        "{out}"
    );
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    let i = d["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["category"] == "flipped_normals")
        .unwrap();
    assert_eq!(i["count"], 1);
    assert_eq!(i["outcome"], "fixed");
    assert!(i["detail"]["inconsistent_edges"].as_u64().unwrap() > 0);
    assert_eq!(d["result"]["issues_found"], 1);
    assert_eq!(d["result"]["issues_fixed"], 1);
    assert_eq!(d["result"]["issues_remaining"], 0);
    assert_eq!(d["result"]["warnings"], 0);
}

#[test]
fn disconnected_advisory_is_warning_not_issue_and_status_checked() {
    let dir = tmp_dir("disconnected");
    let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let b = box_mesh(Vec3::new(30.0, 0.0, 0.0), Vec3::splat(10.0));
    let mut m = a.clone();
    let off = m.positions.len() as u32;
    m.positions.extend_from_slice(&b.positions);
    for t in &b.tris {
        m.tris.push([t[0] + off, t[1] + off, t[2] + off]);
    }
    let stl = dir.join("two.stl");
    fs::write(&stl, fettle_io::stl::write_binary(&m)).unwrap();
    let json = dir.join("two.json");
    let o = run(&[
        "repair",
        stl.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("disconnected pieces (warning)"), "{out}");
    assert!(
        out.contains("Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight."),
        "{out}"
    );
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(d["result"]["status"], "checked");
    assert_eq!(d["result"]["issues_found"], 0);
    assert_eq!(d["result"]["issues_fixed"], 0);
    assert_eq!(d["result"]["issues_remaining"], 0);
    assert_eq!(d["result"]["warnings"], 1);
    let issue = &d["issues"][0];
    assert_eq!(issue["category"], "disconnected_pieces");
    assert_eq!(issue["outcome"], "unchanged");
}

#[test]
fn io_error_copy_is_plain_with_fix_hints_and_no_os_error() {
    let dir = tmp_dir("ioerr");
    // missing input
    let missing = dir.join("nope.stl");
    let o = run(&["repair", missing.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(
        e.contains("no such file. Check the path and try again."),
        "{e}"
    );
    assert!(!e.contains("os error") && !e.contains("io error:"), "{e}");

    // unwritable destination folder does not exist
    let ok = dir.join("ok.stl");
    write_box_stl(&ok, Vec3::ZERO, Vec3::splat(2.0));
    let bad_out = dir.join("no_such_folder").join("out.stl");
    let o = run(&[
        "repair",
        ok.to_str().unwrap(),
        "-o",
        bad_out.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(
        e.contains("the folder does not exist. Create it or choose another -o <out>."),
        "{e}"
    );
    assert!(!e.contains("os error") && !e.contains("io error:"), "{e}");

    // corrupt STL copy mentions truncated or corrupt
    let corrupt = dir.join("corrupt.stl");
    fs::write(&corrupt, b"garbage bytes").unwrap();
    let o = run(&["repair", corrupt.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("truncated or corrupt"), "{e}");
    assert!(!e.contains("os error") && !e.contains("io error:"), "{e}");
}

#[test]
fn incomplete_3mf_is_tolerated_with_note_code_and_singular_colour() {
    use std::io::{Cursor, Read, Write};
    let dir = tmp_dir("3mfincomplete");
    let m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let colors: Vec<[u8; 4]> = vec![[200, 50, 20, 255]; m.positions.len()];
    let full = fettle_io::threemf::write(&m, Some(&colors)).unwrap();
    // Extract the model XML and rebuild a zip with only 3D/3dmodel.model.
    let mut zin = zip::ZipArchive::new(Cursor::new(&full)).unwrap();
    let mut xml = Vec::new();
    zin.by_name("3D/3dmodel.model")
        .unwrap()
        .read_to_end(&mut xml)
        .unwrap();
    let mut out = Cursor::new(Vec::new());
    {
        let mut zw = zip::write::SimpleFileOptions::default();
        zw = zw.compression_method(zip::CompressionMethod::Deflated);
        let mut w = zip::ZipWriter::new(&mut out);
        w.start_file("3D/3dmodel.model", zw).unwrap();
        w.write_all(&xml).unwrap();
        w.finish().unwrap();
    }
    let path = dir.join("incomplete.3mf");
    fs::write(&path, out.into_inner()).unwrap();
    let json = dir.join("incomplete.json");
    let o = run(&[
        "repair",
        path.to_str().unwrap(),
        "--json",
        json.to_str().unwrap(),
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(
        stdout.contains(
            "Note: 3MF package is missing [Content_Types].xml or _rels/.rels — imported tolerantly."
        ),
        "{stdout}"
    );
    assert!(stdout.contains("Colours imported: 1 colour."), "{stdout}");
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    let notes = d["notes"].as_array().unwrap();
    assert!(
        notes.iter().any(|n| n["code"] == "3mf_package_incomplete"
            && n["message"]
                .as_str()
                .unwrap()
                .contains("imported tolerantly")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|n| n["code"] == "3mf_colours_imported"
            && n["message"] == "Colours imported: 1 colour."),
        "{notes:?}"
    );
    // convert singular colour copy as well
    let f3 = dir.join("one.3mf");
    let o = run(&[
        "convert",
        path.to_str().unwrap(),
        "-o",
        f3.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    let stdout = String::from_utf8_lossy(&o.stdout);
    assert!(stdout.contains("colours preserved (1 colour)"), "{stdout}");
    assert!(stdout.contains("Colours imported: 1 colour."), "{stdout}");
}

#[test]
fn app_repair_result_line_matches_cli_result_line_for_same_fixture() {
    use fettle_geom::Mesh;
    use fettle_scene::command::Command;
    use fettle_scene::engine::Engine;

    let dir = tmp_dir("resultline");
    let fixtures: Vec<(&str, Mesh)> = vec![
        ("broken_box", {
            let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
            m.tris.remove(3);
            m
        }),
        (
            "open_squares",
            Mesh {
                positions: vec![
                    Vec3::new(-2.0, -2.0, -2.0),
                    Vec3::new(2.0, -2.0, -2.0),
                    Vec3::new(2.0, 2.0, -2.0),
                    Vec3::new(-2.0, 2.0, -2.0),
                    Vec3::new(-2.0, -2.0, 2.0),
                    Vec3::new(2.0, -2.0, 2.0),
                    Vec3::new(2.0, 2.0, 2.0),
                    Vec3::new(-2.0, 2.0, 2.0),
                ],
                tris: vec![[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7]],
            },
        ),
    ];
    for (tag, mesh) in fixtures {
        let stl = dir.join(format!("{tag}.stl"));
        fs::write(&stl, fettle_io::stl::write_binary(&mesh)).unwrap();
        let cli = run(&["repair", stl.to_str().unwrap()]);
        let out = String::from_utf8_lossy(&cli.stdout);
        let cli_result = out
            .lines()
            .find(|l| l.starts_with("Result: "))
            .unwrap_or_else(|| panic!("{tag}: CLI Result line missing in {out}"));
        let mut engine = Engine::new();
        engine
            .execute(&Command::Import {
                path_display: stl.to_string_lossy().into_owned(),
                path: stl.clone(),
                name: None,
            })
            .expect("import fixture");
        let name = engine.scene.objects[0].name.clone();
        let mut noop = |_: &str, _: usize, _: usize, _: usize| {};
        let outcome = engine
            .repair_for_ui(Some(&name), 0.8, false, 5, 600.0, &mut noop)
            .expect("repair_for_ui");
        let meta = outcome.repair.expect("repair meta");
        let app_result = format!("Result: {}", meta.result_line);
        assert_eq!(app_result, cli_result, "{tag}: dialog vs CLI result line");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_boolean_inherited_note_in_stdout_and_json_extra_lines() {
    use fettle_geom::Vec3;
    let dir = tmp_dir("boolnote");
    let dirty_stl = dir.join("dirty.stl");
    // Two overlapping closed cubes (separate shells): strict topology but
    // self-intersecting; no repair pass can remove the crossings.
    let mut a = box_mesh(Vec3::new(-5.0, -5.0, -5.0), Vec3::splat(10.0));
    let mut b = box_mesh(Vec3::new(-2.0, -1.0, -2.5), Vec3::splat(10.0));
    let base = a.positions.len() as u32;
    a.positions.append(&mut b.positions);
    a.tris.extend(
        b.tris
            .iter()
            .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
    );
    fs::write(&dirty_stl, fettle_io::stl::write_binary(&a)).unwrap();
    let script = dir.join("note.json");
    let report = dir.join("note.report.json");
    let out_stl = dir.join("note_out.stl");
    let s = serde_json::json!({
        "version": 1,
        "unit": "mm",
        "commands": [
            {"cmd": "import", "path": dirty_stl.to_string_lossy()},
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [100, 0, 0]},
            {"cmd": "boolean", "op": "merge", "targets": ["dirty", "Box 1"]},
            {"cmd": "export", "path": out_stl.to_string_lossy()},
        ],
    });
    fs::write(&script, serde_json::to_string_pretty(&s).unwrap()).unwrap();
    let o = run(&[
        "run",
        script.to_str().unwrap(),
        "--json",
        report.to_str().unwrap(),
    ]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let stdout = String::from_utf8_lossy(&o.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let bool_idx = lines
        .iter()
        .position(|l| l.starts_with("Boolean: Merge (2 operands)"))
        .expect("boolean result line");
    let note = "Note: the result inherits self-intersections from \"dirty\".";
    assert_eq!(lines.get(bool_idx + 1).copied(), Some(note), "{stdout}");
    assert!(out_stl.is_file());
    let d: serde_json::Value = serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
    let bcmd = d["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["cmd"] == "boolean")
        .unwrap();
    assert_eq!(bcmd["status"], "ok");
    assert_eq!(bcmd["extra_lines"], serde_json::json!([note]));
    let _ = fs::remove_dir_all(&dir);
}
