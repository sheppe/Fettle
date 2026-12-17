// SPDX-License-Identifier: MIT
//! Round 3 fix tests: D8 hollow no-cavity rejection, D10/D11 paths and
//! relative result lines, invalid-font copy, pluralization, JSON bbox
//! rounding and the dense grid simplify regression (import weld).

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fettle")
}

fn run_raw(
    script: &Path,
    out_dir: Option<&Path>,
    json_path: &Path,
) -> (i32, String, String, Value) {
    let mut c = Command::new(bin());
    c.arg("run").arg(script);
    if let Some(d) = out_dir {
        c.arg("-o").arg(d);
    }
    c.arg("--json").arg(json_path);
    let o = c.output().unwrap();
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    let report: Value = fs::read(json_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null);
    (o.status.code().unwrap_or(-1), stdout, stderr, report)
}

fn write_script(dir: &Path, name: &str, commands: Vec<Value>) -> PathBuf {
    let p = dir.join(name);
    let s = json!({"version":1,"unit":"mm","commands":commands});
    fs::write(&p, serde_json::to_string_pretty(&s).unwrap()).unwrap();
    p
}

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fettle-p2r3-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn hollow_no_cavity_exact_error_and_transactional() {
    let dir = tmpdir("hollow");
    let s = write_script(
        &dir,
        "hollow.json",
        vec![
            json!({"cmd":"add","kind":"box","size":[20,20,20]}),
            json!({"cmd":"hollow","thickness":12}),
        ],
    );
    let (code, out, err, rep) = run_raw(&s, None, &dir.join("r.json"));
    assert_eq!(code, 1, "out={out}\nerr={err}");
    assert_eq!(
        err.trim(),
        "error: command 2 (hollow): wall thickness 12 mm leaves no cavity in \"Box 1\". Use a thinner wall."
    );
    assert!(
        out.ends_with("Script stopped at command 2 of 2 — 1 command run, 1 error.\n"),
        "out={out}"
    );
    assert!(out.starts_with("fettle run — "), "out={out}");
    assert!(
        out.contains("2 commands)."),
        "header keeps plural for 2: {out}"
    );
    assert_eq!(rep["status"], "operation_failed");
    assert_eq!(rep["failed_command"], 2);
    assert_eq!(rep["scene"]["objects"].as_array().unwrap().len(), 1);
    for t in [10, 15, 25] {
        let s = write_script(
            &dir,
            &format!("h{t}.json"),
            vec![
                json!({"cmd":"add","kind":"box","size":[20,20,20]}),
                json!({"cmd":"hollow","thickness":t}),
            ],
        );
        let (code, _out, err, rep) = run_raw(&s, None, &dir.join(format!("r{t}.json")));
        assert_eq!(code, 1, "t={t}");
        assert!(
            err.contains(&format!(
                "wall thickness {t} mm leaves no cavity in \"Box 1\". Use a thinner wall."
            )),
            "t={t} err={err}"
        );
        assert_eq!(rep["scene"]["objects"].as_array().unwrap().len(), 1);
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn save_then_open_finds_out_dir_and_prints_relative_paths() {
    let root = tmpdir("paths");
    let scripts = root.join("scripts");
    let work = root.join("work");
    fs::create_dir_all(&scripts).unwrap();
    fs::create_dir_all(&work).unwrap();
    let s = write_script(
        &scripts,
        "paths.json",
        vec![
            json!({"cmd":"add","kind":"box","size":[30,20,10],"at":[5,0,0]}),
            json!({"cmd":"scale","factor":1.27}),
            json!({"cmd":"save","path":"out/scene.fettle"}),
            json!({"cmd":"open","path":"out/scene.fettle"}),
            json!({"cmd":"export","path":"out/final.stl"}),
        ],
    );
    let (code, out, err, rep) = run_raw(&s, Some(&work), &root.join("r.json"));
    assert_eq!(code, 0, "out={out}\nerr={err}");
    assert!(work.join("out/scene.fettle").is_file());
    assert!(work.join("out/final.stl").is_file());
    let abs = root.to_string_lossy();
    for line in out.lines().filter(|l| !l.starts_with("fettle run")) {
        assert!(
            !line.contains(abs.as_ref()),
            "result line must not be absolute: {line}"
        );
    }
    assert!(
        out.contains("Saved scene: 1 object → work/out/scene.fettle."),
        "{out}"
    );
    assert!(
        out.contains("Opened out/scene.fettle — 1 object, format version 1."),
        "{out}"
    );
    assert!(
        out.contains("Exported \"Box 1\" → work/out/final.stl (12 tris)."),
        "{out}"
    );
    // JSON bbox rounded to 3 decimals.
    let bbox = rep["scene"]["objects"][0]["bbox_mm"].as_array().unwrap();
    let vals: Vec<f64> = bbox.iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(vals, vec![-14.05, -12.7, 0.0, 24.05, 12.7, 12.7]);
    let text = serde_json::to_string(&rep["scene"]["objects"][0]["bbox_mm"]).unwrap();
    assert!(
        !text.contains("000000") && !text.contains("999999"),
        "bbox text {text}"
    );
    // JSON outputs are the relative display paths.
    assert_eq!(
        rep["outputs"],
        json!(["work/out/scene.fettle", "work/out/final.stl"])
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn single_command_pluralization() {
    let dir = tmpdir("plural");
    let s = write_script(
        &dir,
        "one.json",
        vec![json!({"cmd":"add","kind":"box","size":[20,20,20]})],
    );
    let (code, out, _err, _rep) = run_raw(&s, None, &dir.join("r.json"));
    assert_eq!(code, 0);
    assert!(
        out.lines()
            .next()
            .unwrap()
            .ends_with("(unit mm, 1 command)."),
        "{out}"
    );
    assert!(
        out.lines().last().unwrap() == "Script finished — 1 command, 0 errors.",
        "{out}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn invalid_font_copy_is_plain() {
    let dir = tmpdir("font");
    fs::write(
        dir.join("bad.ttf"),
        b"this is definitely not a TrueType font",
    )
    .unwrap();
    let s = write_script(
        &dir,
        "font.json",
        vec![
            json!({"cmd":"add","kind":"box","size":[20,20,20]}),
            json!({"cmd":"emboss","text":"A","font":"bad.ttf","size":5,"depth":1,"mode":"raised"}),
        ],
    );
    let (code, out, err, rep) = run_raw(&s, None, &dir.join("r.json"));
    assert_eq!(code, 1, "out={out}\nerr={err}");
    assert_eq!(
        err.trim(),
        "error: command 2 (emboss): cannot read font \"bad.ttf\": not a valid TrueType/OpenType font."
    );
    assert!(!err.contains("UnknownMagic") && !err.contains("invalid font file"));
    assert_eq!(rep["status"], "operation_failed");
    assert_eq!(rep["scene"]["objects"].as_array().unwrap().len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn imported_grid32_is_welded_and_simplifies() {
    let dir = tmpdir("grid");
    let grid = fettle_geom::shapes::grid_cube(32, 10.0);
    assert_eq!(grid.tris.len(), 12_288);
    fs::write(dir.join("grid32.stl"), fettle_io::stl::write_binary(&grid)).unwrap();
    let s = write_script(
        &dir,
        "grid.json",
        vec![
            json!({"cmd":"import","path":"grid32.stl","name":"grid"}),
            json!({"cmd":"simplify","ratio":0.5}),
        ],
    );
    let (code, out, err, rep) = run_raw(&s, None, &dir.join("r.json"));
    assert_eq!(code, 0, "out={out}\nerr={err}\nrep={rep}");
    assert!(out.contains("Simplified \"grid\" — 12,288 → "), "{out}");
    assert!(rep["status"] == "ok" && rep["errors"] == 0);
    let _ = fs::remove_dir_all(&dir);
}
