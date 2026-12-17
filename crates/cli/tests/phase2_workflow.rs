// SPDX-License-Identifier: MIT
//! Phase 2 full workflow integration test (P2-F): two broken models ->
//! repair -> merge -> subtract hole -> emboss -> cut -> colour -> export
//! STL+3MF + save .fettle; double-run byte hashes; undo-all/redo-all.

use fettle_geom::{Vec3, diagnose, strict_watertight};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_fettle")
}

fn hash_bytes(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn write_broken_stl(path: &Path, origin: Vec3, size: Vec3, drop_tris: usize) {
    let mut m = fettle_geom::shapes::box_mesh(origin, size);
    for _ in 0..drop_tris {
        m.tris.pop();
    }
    fs::write(path, fettle_io::stl::write_binary(&m)).unwrap();
}

fn repair_cmds(font: &Path) -> Vec<Value> {
    vec![
        json!({"cmd":"import","path":"body.stl","name":"body"}),
        json!({"cmd":"import","path":"cap.stl","name":"cap"}),
        json!({"cmd":"repair","target":"body"}),
        json!({"cmd":"repair","target":"cap"}),
        json!({"cmd":"boolean","op":"merge","targets":["body","cap"]}),
        json!({"cmd":"add","kind":"cylinder","radius":2,"height":30,"at":[7,7,0]}),
        json!({"cmd":"boolean","op":"subtract","targets":["body","Cylinder 1"]}),
        json!({"cmd":"emboss","text":"A8O","font":font.display().to_string(),"size":5,"depth":1,"mode":"raised"}),
        json!({"cmd":"cut","plane":{"axis":"z","offset":10},"keep":"top"}),
        json!({"cmd":"set-color","color":"#C0392B"}),
    ]
}

/// Bundled DejaVu Sans first, then common Linux locations. Keeping the font in
/// the repo lets the full workflow test run on Linux, macOS and Windows.
fn font() -> Option<std::path::PathBuf> {
    let bundled =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/DejaVuSans.ttf");
    if bundled.exists() {
        return Some(bundled);
    }
    for c in [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/Vera.ttf",
    ] {
        if std::path::Path::new(c).exists() {
            return Some(std::path::PathBuf::from(c));
        }
    }
    None
}

fn write_script(dir: &Path, name: &str, commands: Vec<Value>) {
    let script = json!({"version":1,"unit":"mm","commands":commands});
    fs::write(
        dir.join(name),
        serde_json::to_string_pretty(&script).unwrap(),
    )
    .unwrap();
}

fn run(script: &Path, out_dir: &Path, json_path: &Path) -> (i32, String, String, Value) {
    let o = Command::new(bin())
        .args([
            "run",
            script.to_str().unwrap(),
            "-o",
            out_dir.to_str().unwrap(),
            "--json",
            json_path.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&o.stdout).to_string();
    let stderr = String::from_utf8_lossy(&o.stderr).to_string();
    let report: Value = fs::read(json_path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null);
    (o.status.code().unwrap_or(-1), stdout, stderr, report)
}

fn read_hash(p: &Path) -> String {
    hash_bytes(&fs::read(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display())))
}

#[test]
fn full_workflow_double_run_and_undo_redo() {
    let Some(font) = font() else {
        eprintln!("skipping full workflow test: no test font found");
        return;
    };
    let dir = std::env::temp_dir().join(format!("fettle-p2-workflow-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    // body: 20^3 box at origin with two faces removed; cap: 10^3 box
    // overlapping body, one face removed.
    write_broken_stl(
        &dir.join("body.stl"),
        Vec3::new(-10.0, -10.0, 0.0),
        Vec3::splat(20.0),
        2,
    );
    write_broken_stl(
        &dir.join("cap.stl"),
        Vec3::new(0.0, -5.0, 0.0),
        Vec3::splat(10.0),
        1,
    );

    // Forward script: 10 undoable commands + exports + save.
    let mut forward = repair_cmds(&font);
    forward.push(json!({"cmd":"export","path":"final.stl"}));
    forward.push(json!({"cmd":"export","path":"final.3mf"}));
    forward.push(json!({"cmd":"save","path":"model.fettle"}));
    write_script(&dir, "forward.json", forward);

    let out1 = dir.join("out1");
    let out2 = dir.join("out2");
    let (code1, stdout1, stderr1, rep1) =
        run(&dir.join("forward.json"), &out1, &dir.join("run1.json"));
    assert_eq!(
        code1, 0,
        "run1 failed\nstdout:\n{stdout1}\nstderr:\n{stderr1}"
    );
    let (code2, stdout2, stderr2, _rep2) =
        run(&dir.join("forward.json"), &out2, &dir.join("run2.json"));
    assert_eq!(
        code2, 0,
        "run2 failed\nstdout:\n{stdout2}\nstderr:\n{stderr2}"
    );
    assert_eq!(
        stdout1.replace("out1", "out"),
        stdout2.replace("out2", "out"),
        "deterministic stdout (modulo -o folder)"
    );
    assert_eq!(rep1["schema"], "fettle.run-report/1");
    assert_eq!(rep1["status"], "ok");
    assert_eq!(rep1["commands_total"], 13);
    assert_eq!(rep1["errors"], 0);
    assert_eq!(rep1["undo_depth"], 10);
    assert_eq!(rep1["redo_depth"], 0);
    assert!(stdout1.contains("Imported \"body\" — "), "{stdout1}");
    assert!(
        stdout1.contains("Not watertight (run repair)."),
        "{stdout1}"
    );
    assert!(stdout1.contains("Repaired \"body\" — "), "{stdout1}");
    assert!(
        stdout1.contains("Boolean: Merge (2 operands) — \"body\" + \"cap\" → \"body\""),
        "{stdout1}"
    );
    assert!(
        stdout1.contains("Boolean: Subtract (2 operands) — \"body\" − \"Cylinder 1\" → \"body\""),
        "{stdout1}"
    );
    assert!(
        stdout1.contains("Embossed \"A8O\" on \"body\" — raised 1 mm, 3 glyphs."),
        "{stdout1}"
    );
    assert!(
        stdout1.contains("Cut: keep top at z = 10 mm — \"body\" → \"body top\""),
        "{stdout1}"
    );
    assert!(
        stdout1.contains("Set colour \"body top\" → #C0392B."),
        "{stdout1}"
    );
    assert!(
        stdout1.contains("Script finished — 13 commands, 0 errors."),
        "{stdout1}"
    );

    // Double-run byte-identical outputs.
    for name in ["final.stl", "final.3mf", "model.fettle"] {
        let a = read_hash(&out1.join(name));
        let b = read_hash(&out2.join(name));
        assert_eq!(a, b, "double-run hash mismatch for {name}");
        assert!(!a.is_empty());
    }

    // Exported artifacts strict watertight + colour preserved.
    let stl = fettle_io::read_mesh_ex(&out1.join("final.stl")).unwrap();
    let d_stl = diagnose(&stl.mesh);
    assert!(strict_watertight(&d_stl), "final.stl not strict: {d_stl:?}");
    let f3 = fettle_io::read_mesh_ex(&out1.join("final.3mf")).unwrap();
    let d3 = diagnose(&f3.mesh);
    assert!(strict_watertight(&d3), "final.3mf not strict: {d3:?}");
    assert!((stl.mesh.signed_volume() - f3.mesh.signed_volume()).abs() < 1e-3);
    let vol = stl.mesh.signed_volume();
    assert!(
        vol > 2500.0 && vol < 8000.0,
        "workflow final volume sanity: {vol}"
    );
    let cols = f3.colors.expect("3MF colours");
    let unique: BTreeSet<[u8; 4]> = cols.iter().copied().collect();
    assert!(
        unique.contains(&[192, 57, 43, 255]),
        "colour #C0392B in 3MF: {unique:?}"
    );
    let proj_bytes = fs::read(out1.join("model.fettle")).unwrap();
    assert!(proj_bytes.starts_with(b"FETTLEP1"));
    assert!(String::from_utf8_lossy(&proj_bytes[24..]).contains("\"format\":\"fettle-project\""));
    assert!(String::from_utf8_lossy(&proj_bytes[24..]).contains("\"version\":1"));

    // Undo-all -> save empty scene, then redo-all -> export hash matches.
    let mut rollback = repair_cmds(&font);
    for _ in 0..10 {
        rollback.push(json!({"cmd":"undo"}));
    }
    rollback.push(json!({"cmd":"save","path":"empty.fettle"}));
    for _ in 0..10 {
        rollback.push(json!({"cmd":"redo"}));
    }
    rollback.push(json!({"cmd":"export","path":"final_redo.stl"}));
    write_script(&dir, "rollback.json", rollback);
    let out3 = dir.join("out3");
    let (code3, stdout3, stderr3, rep3) =
        run(&dir.join("rollback.json"), &out3, &dir.join("run3.json"));
    assert_eq!(
        code3, 0,
        "rollback failed\nstdout:\n{stdout3}\nstderr:\n{stderr3}"
    );
    assert!(stdout3.contains("Undo: Set colour."), "{stdout3}");
    assert!(stdout3.contains("Undo: Cut."), "{stdout3}");
    assert!(stdout3.contains("Undo: Import."), "{stdout3}");
    assert!(stdout3.contains("Redo: Set colour."), "{stdout3}");
    assert!(stdout3.contains("Saved scene: 0 objects → "), "{stdout3}");
    assert_eq!(rep3["status"], "ok");
    assert_eq!(rep3["errors"], 0);
    assert_eq!(rep3["undo_depth"], 10);
    assert_eq!(rep3["redo_depth"], 0);
    let empty =
        fettle_scene::project::load_scene(&out3.join("empty.fettle"), "empty.fettle").unwrap();
    assert!(empty.objects.is_empty() && empty.groups.is_empty());
    assert_eq!(
        read_hash(&out1.join("final.stl")),
        read_hash(&out3.join("final_redo.stl")),
        "redo-all export must match forward export"
    );
    let _ = fs::remove_dir_all(&dir);
}
