//! Verification-only dumper used by @application-tester (Round 2).
//!
//! The engineer's bench harness scores in-memory and does not write repaired
//! or boolean output meshes. This helper calls the same public library entry
//! points to WRITE those meshes to disk so tools/verify/check_mesh.py can
//! validate the actual geometry independently.
//!
//! Modes:
//!   repair <in.stl|in.obj> <out.stl>
//!       -> writes repaired mesh, prints JSON {report, triangles_after, volume_after}
//!   pairs <pairs.json> <out_dir>
//!       -> writes {id}_a_repaired.stl, _b_repaired.stl, _merge.stl, _subtract.stl
//!          and prints one JSON object per pair + summary
//! Exit codes: 0 ok, 2 read/write/CLI error. A panic (e.g. on hostile input)
//! surfaces as a non-zero exit code with panic text on stderr.

use fettle_repair::{RepairOptions, repair_with_options};
use fettle_geom::shapes::{grid_cube, to_soup};
use serde_json::{Value, json};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn report_summary(r: &fettle_repair::RepairReport) -> Value {
    json!({
        "verdict": r.verdict,
        "issues_found": r.issues_found,
        "actions_taken": r.actions_taken,
        "warnings": r.warnings,
        "triangles_before": r.triangles_before,
        "triangles_after": r.triangles_after,
        "volume_before": r.volume_before,
        "volume_after": r.volume_after,
        "geometry_changed": r.geometry_changed,
        "kernel_valid": r.kernel_valid,
        "kernel_checked": r.kernel_checked,
        "kernel_status": r.kernel_status,
        "pre": r.pre,
        "post": r.post,
    })
}

fn cmd_repair(input: &Path, output: &Path) -> ExitCode {
    let mesh = match fettle_io::read_mesh(input) {
        Ok(m) => m,
        Err(e) => {
            println!("{}", json!({"input": input, "error": format!("read: {e}")}));
            return ExitCode::from(2);
        }
    };
    let outcome = repair_with_options(&mesh, &RepairOptions::default());
    if let Err(e) = fettle_io::write_mesh(output, &outcome.mesh) {
        println!("{}", json!({"input": input, "error": format!("write: {e}")}));
        return ExitCode::from(2);
    }
    let out = json!({
        "input": input,
        "output": output,
        "triangles_after": outcome.mesh.tris.len(),
        "volume_after": outcome.mesh.signed_volume(),
        "report": report_summary(&outcome.report),
    });
    println!("{out}");
    ExitCode::SUCCESS
}

fn cmd_pairs(manifest: &Path, out_dir: &Path) -> ExitCode {
    let raw = match fs::read(manifest) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {}: {e}", manifest.display());
            return ExitCode::from(2);
        }
    };
    let v: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("bad pairs json: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = fs::create_dir_all(out_dir) {
        eprintln!("cannot create {}: {e}", out_dir.display());
        return ExitCode::from(2);
    }
    let base = manifest.parent().unwrap_or_else(|| Path::new("."));
    let pairs = v["pairs"].as_array().cloned().unwrap_or_default();
    let opts = RepairOptions::default();
    let mut out_records = Vec::new();
    let mut both_ok = 0usize;
    let mut merge_ok = 0usize;
    let mut sub_ok = 0usize;
    for p in &pairs {
        let id = p["id"].as_str().unwrap_or("pair").to_string();
        let mut rec = json!({
            "id": id,
            "a_path": base.join(p["a"]["path"].as_str().unwrap_or("")).display().to_string(),
            "b_path": base.join(p["b"]["path"].as_str().unwrap_or("")).display().to_string(),
        });
        let a_rep = p["a"]["path"].as_str().and_then(|rel| {
            fettle_io::read_mesh(&base.join(rel)).ok().map(|m| repair_with_options(&m, &opts))
        });
        let b_rep = p["b"]["path"].as_str().and_then(|rel| {
            fettle_io::read_mesh(&base.join(rel)).ok().map(|m| repair_with_options(&m, &opts))
        });
        let a_ok = a_rep.is_some();
        let b_ok = b_rep.is_some();
        rec["a_read_repair_ok"] = json!(a_ok);
        rec["b_read_repair_ok"] = json!(b_ok);
        if let Some(rep) = &a_rep {
            let path = out_dir.join(format!("{id}_a_repaired.stl"));
            let _ = fettle_io::write_mesh(&path, &rep.mesh);
            rec["a_out"] = json!(path.display().to_string());
            rec["a_report"] = report_summary(&rep.report);
        }
        if let Some(rep) = &b_rep {
            let path = out_dir.join(format!("{id}_b_repaired.stl"));
            let _ = fettle_io::write_mesh(&path, &rep.mesh);
            rec["b_out"] = json!(path.display().to_string());
            rec["b_report"] = report_summary(&rep.report);
        }
        let mut pair_ok = a_ok && b_ok;
        for (name, op) in [
            ("merge", fettle_kernel::BoolOp::Union),
            ("subtract", fettle_kernel::BoolOp::Subtract),
        ] {
            let expected = if name == "merge" {
                p["expected_merge_volume"].as_f64().unwrap_or(0.0)
            } else {
                p["expected_subtract_volume"].as_f64().unwrap_or(0.0)
            };
            match (a_rep.as_ref(), b_rep.as_ref()) {
                (Some(ra), Some(rb)) => match fettle_kernel::boolean_with_volume(&ra.mesh, &rb.mesh, op) {
                    Ok((mesh, volume)) => {
                        let path = out_dir.join(format!("{id}_{name}.stl"));
                        let write_res = fettle_io::write_mesh(&path, &mesh);
                        let write_err = match &write_res {
                            Ok(()) => None,
                            Err(e) => Some(e.to_string()),
                        };
                        let write_ok = write_res.is_ok();
                        rec[name] = json!({
                            "out": path.display().to_string(),
                            "write_error": write_err,
                            "triangles": mesh.tris.len(),
                            "volume": volume,
                            "expected_volume": expected,
                        });
                        if write_ok {
                            if name == "merge" { merge_ok += 1; } else { sub_ok += 1; }
                        } else {
                            pair_ok = false;
                        }
                    }
                    Err(e) => {
                        rec[name] = json!({"error": format!("boolean: {e}"), "expected_volume": expected});
                        pair_ok = false;
                    }
                },
                _ => {
                    rec[name] = json!({"error": "input read/repair failed", "expected_volume": expected});
                    pair_ok = false;
                }
            }
        }
        rec["inputs_ok"] = json!(a_ok && b_ok);
        rec["pair_ok"] = json!(pair_ok);
        if pair_ok { both_ok += 1; }
        out_records.push(rec);
    }
    let summary = json!({
        "pairs_total": pairs.len(),
        "inputs_repaired": both_ok,
        "merge_outputs_written": merge_ok,
        "subtract_outputs_written": sub_ok,
        "pairs": out_records,
    });
    println!("{summary}");
    ExitCode::SUCCESS
}

fn cmd_gen_grid(n: usize, output: &Path) -> ExitCode {
    let indexed = grid_cube(n, 10.0);
    let soup = to_soup(&indexed);
    if let Err(e) = fettle_io::write_mesh(output, &soup) {
        eprintln!("write {}: {e}", output.display());
        return ExitCode::from(2);
    }
    println!("{}", json!({
        "output": output, "n": n, "triangles": soup.tris.len(),
        "volume": soup.signed_volume(),
    }));
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("repair") if args.len() == 3 => {
            cmd_repair(&PathBuf::from(&args[1]), &PathBuf::from(&args[2]))
        }
        Some("pairs") if args.len() == 3 => {
            cmd_pairs(&PathBuf::from(&args[1]), &PathBuf::from(&args[2]))
        }
        Some("gen-grid") if args.len() == 3 => {
            match args[1].parse::<usize>() {
                Ok(n) => cmd_gen_grid(n, &PathBuf::from(&args[2])),
                Err(_) => {
                    eprintln!("gen-grid: N must be an integer");
                    ExitCode::from(2)
                }
            }
        }
        _ => {
            eprintln!("usage: fettle-verify-dump repair <in> <out.stl> | pairs <pairs.json> <out_dir> | gen-grid <N> <out.stl>");
            ExitCode::from(2)
        }
    }
}
