//! fettle-app binary: real eframe window + automation flags
//! (`--smoke-frames/--screenshot`, `--perf`, `--open`, `--dialog-paths`).

use fettle_app::{AppOptions, FettleApp, run_perf};
use std::path::PathBuf;
use std::time::Duration;

const TITLE: &str = "Fettle — Repair. Reshape. Print.";

fn usage() -> String {
    format!(
        "{TITLE}\n\nUSAGE:\n  fettle-app [--open <file>] [--dialog-paths <p1;p2;...>] [--font-dir <dir>]\n  fettle-app --smoke-frames <N> --screenshot <png> [--open <file>]\n  fettle-app --perf [--tris <n>] [--frames <n>] [--adapter <substr>] [--json <path>]\n  fettle-app --help | -h | --version\n\nOPTIONS:\n  --open <file>           Open a .fettle project at launch\n  --dialog-paths <list>   Automation: queued file-dialog answers separated by ';'\n  --font-dir <dir>        Extra folder searched for bare emboss font names\n  --smoke-frames <N>      Render N frames on the real window, then close\n  --screenshot <png>      Save a window screenshot PNG (used with --smoke-frames)\n  --perf                  Run the offscreen wgpu viewport benchmark\n  --tris <n>              Perf scene triangle target (default 2000000)\n  --frames <n>            Perf measured frames (default 600)\n  --adapter <substr>      Perf adapter name substring (e.g. llvmpipe)\n  --json <path>           Write the perf JSON report to this path\n  --help, -h              Show this help (exit 0)\n  --version               Print version (exit 0)\n\nExit codes: 0 ok, 1 runtime/measurement failure, 2 bad arguments.\n"
    )
}

fn err_exit(msg: &str, code: i32) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(code);
}

fn default_recent_path() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(x).join("fettle/recent.json");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config/fettle/recent.json");
    }
    PathBuf::from("recent.json")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut open: Option<PathBuf> = None;
    let mut dialog_paths: Vec<String> = Vec::new();
    let mut font_dirs: Vec<PathBuf> = Vec::new();
    let mut smoke_frames: Option<usize> = None;
    let mut screenshot: Option<PathBuf> = None;
    let mut perf = false;
    let mut tris: usize = 2_000_000;
    let mut frames: usize = 600;
    let mut adapter: Option<String> = None;
    let mut json_path: Option<PathBuf> = None;
    if let Ok(env_paths) = std::env::var("FETTLE_DIALOG_PATHS") {
        for p in env_paths.split(';') {
            let p = p.trim();
            if !p.is_empty() {
                dialog_paths.push(p.to_string());
            }
        }
    }
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let need = |i: &mut usize| -> String {
            *i += 1;
            args.get(*i)
                .cloned()
                .unwrap_or_else(|| err_exit(&format!("{a} needs a value"), 2))
        };
        match a {
            "--help" | "-h" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            "--version" => {
                println!("fettle-app {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--open" => open = Some(PathBuf::from(need(&mut i))),
            "--dialog-paths" => {
                let v = need(&mut i);
                for p in v.split(';') {
                    let p = p.trim();
                    if !p.is_empty() {
                        dialog_paths.push(p.to_string());
                    }
                }
            }
            "--dialog-path" => dialog_paths.push(need(&mut i)),
            "--font-dir" => font_dirs.push(PathBuf::from(need(&mut i))),
            "--smoke-frames" => {
                let v = need(&mut i);
                smoke_frames = Some(v.parse().unwrap_or_else(|_| {
                    err_exit("--smoke-frames must be a non-negative integer", 2)
                }));
            }
            "--screenshot" => screenshot = Some(PathBuf::from(need(&mut i))),
            "--perf" => perf = true,
            "--tris" => {
                let v = need(&mut i);
                tris = v
                    .parse()
                    .unwrap_or_else(|_| err_exit("--tris must be a positive integer", 2));
            }
            "--frames" => {
                let v = need(&mut i);
                frames = v
                    .parse()
                    .unwrap_or_else(|_| err_exit("--frames must be a positive integer", 2));
            }
            "--adapter" => adapter = Some(need(&mut i)),
            "--json" => json_path = Some(PathBuf::from(need(&mut i))),
            other => err_exit(
                &format!("unknown argument '{other}'. Run 'fettle-app --help'."),
                2,
            ),
        }
        i += 1;
    }
    if perf {
        run_perf_cli(tris, frames, adapter.as_deref(), json_path.as_deref());
        return;
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let smoke = smoke_frames;
    let shot = screenshot.clone();
    let res = eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            let mut app = FettleApp::with_options(AppOptions {
                dialog_paths: dialog_paths.clone(),
                recent_path: Some(default_recent_path()),
                font_dirs: font_dirs.clone(),
                open_path: open.clone(),
                smoke_frames: smoke,
                screenshot_path: shot.clone(),
                native_dialog: true,
                settings_path: Some(default_recent_path().with_file_name("settings.json")),
            });
            if let Some(rs) = cc.wgpu_render_state.clone() {
                app.attach_render_state(rs);
            }
            Ok(Box::new(app))
        }),
    );
    match res {
        Ok(()) => {
            if let Some(n) = smoke_frames {
                println!("SMOKE closing after {n} requested frames");
            }
        }
        Err(e) => {
            eprintln!("error: the Fettle window could not start: {e}");
            std::process::exit(1);
        }
    }
}

fn run_perf_cli(
    tris: usize,
    frames: usize,
    adapter: Option<&str>,
    json_path: Option<&std::path::Path>,
) {
    if tris == 0 || frames == 0 {
        err_exit("--tris and --frames must be positive", 2);
    }
    let t0 = std::time::Instant::now();
    match run_perf(tris, frames, adapter) {
        Ok(report) => {
            let wall = t0.elapsed();
            let _ = wall;
            let json = serde_json::json!({
                "protocol": report.protocol,
                "adapter": {
                    "name": report.adapter_name,
                    "backend": report.backend,
                    "device_type": report.device_type,
                    "driver": report.driver
                },
                "target_format": "Rgba8Unorm",
                "mode": "offscreen-poll",
                "viewport": report.viewport,
                "tri_count": report.triangles,
                "warmup_frames": 1,
                "frames": report.frames,
                "samples_ms": report.samples_ms,
                "mean_ms": report.mean_ms,
                "p50_ms": report.p50_ms,
                "p95_ms": report.p95_ms,
                "min_ms": report.min_ms,
                "max_ms": report.max_ms,
                "timestamp_unix": report.timestamp_unix
            });
            let text = serde_json::to_string_pretty(&json).unwrap();
            if let Some(p) = json_path
                && let Err(e) = std::fs::write(p, text + "\n")
            {
                err_exit(&format!("cannot write {}: {e}", p.display()), 1);
            }
            println!(
                "perf: adapter=\"{}\" backend={} tris={} frames={} mean={:.3} ms p50={:.3} ms p95={:.3} ms max={:.3} ms",
                report.adapter_name,
                report.backend,
                report.triangles,
                report.frames,
                report.mean_ms,
                report.p50_ms,
                report.p95_ms,
                report.max_ms
            );
            if report.frames < frames {
                err_exit("perf run produced fewer samples than requested", 1);
            }
            // Let the harness enforce the fps gate; this command only measures.
            let _ = Duration::from_millis(0);
        }
        Err(e) => err_exit(&format!("perf failed: {e}"), 1),
    }
}
