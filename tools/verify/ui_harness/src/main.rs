//! CLI entry point for the independent UI harness (tester-owned).
//! Usage:
//!   cargo run --manifest-path tools/verify/ui_harness/Cargo.toml -- <case> [options]
//!   cargo run --manifest-path ... -- --case <case> [options]
//!   cargo run --manifest-path ... -- list
//! Options: --out-dir <dir> --fettle-bin <fettle> --app-bin <fettle-app>
//!          --report <json>

use fettle_ui_harness::scenarios::{run_case, CASES};
use std::path::PathBuf;
use std::time::Instant;

struct Args {
    case: String,
    out_dir: PathBuf,
    fettle_bin: PathBuf,
    app_bin: PathBuf,
    report: Option<PathBuf>,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn parse_args() -> Args {
    let root = repo_root();
    let mut a = Args {
        case: "panels".into(),
        out_dir: std::env::temp_dir().join("fettle_ui_harness"),
        fettle_bin: root.join("target/release/fettle"),
        app_bin: root.join("target/release/fettle-app"),
        report: None,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--case" if i + 1 < args.len() => { a.case = args[i + 1].clone(); i += 1; }
            "--out-dir" if i + 1 < args.len() => { a.out_dir = PathBuf::from(&args[i + 1]); i += 1; }
            "--fettle-bin" if i + 1 < args.len() => { a.fettle_bin = PathBuf::from(&args[i + 1]); i += 1; }
            "--app-bin" if i + 1 < args.len() => { a.app_bin = PathBuf::from(&args[i + 1]); i += 1; }
            "--report" if i + 1 < args.len() => { a.report = Some(PathBuf::from(&args[i + 1])); i += 1; }
            "--help" | "-h" => {
                println!("usage: fettle-ui-harness <case> [--out-dir dir] [--fettle-bin path] [--app-bin path] [--report json]\nlist: {}", CASES.join(", "));
                std::process::exit(0);
            }
            other if !other.starts_with('-') && a.case == "panels" => { a.case = other.to_string(); }
            other => { eprintln!("unknown or incomplete argument: {other}"); std::process::exit(2); }
        }
        i += 1;
    }
    a
}

fn main() {
    let a = parse_args();
    if a.case == "list" {
        println!("{}", CASES.join("\n"));
        return;
    }
    let t0 = Instant::now();
    std::fs::create_dir_all(&a.out_dir).expect("create out dir");
    let mut r = run_case(&a.case, &a.out_dir, &a.fettle_bin, &a.app_bin);
    r.elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let json = serde_json::to_string_pretty(&r).expect("serialize report");
    if let Some(p) = &a.report {
        if let Some(parent) = p.parent() { let _ = std::fs::create_dir_all(parent); }
        std::fs::write(p, &json).expect("write report");
    } else {
        println!("{json}");
    }
    std::process::exit(if r.passed { 0 } else { 1 });
}
