// SPDX-License-Identifier: MIT
//! fettle-app binary: real eframe window + automation flags
//! (`--smoke-frames/--screenshot`, `--perf`, `--open`, `--dialog-paths`).

use egui_wgpu::{SurfaceConfig, WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use fettle_app::{AppOptions, FettleApp, run_perf};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const TITLE: &str = "Fettle — Repair. Reshape. Print.";

fn usage() -> String {
    format!(
        "{TITLE}\n\nUSAGE:\n  fettle-app [--open <file>] [--dialog-paths <p1;p2;...>] [--font-dir <dir>]\n  fettle-app --smoke-frames <N> --screenshot <png> [--open <file>] [--stats <json>]\n  fettle-app --fps-probe <N> [--stats <json>] [--open <file>] [render knobs]\n  fettle-app --perf [--tris <n>] [--frames <n>] [--adapter <substr>] [--json <path>]\n  fettle-app --help | -h | --version\n\nOPTIONS:\n  --open <file>           Open a .fettle project at launch\n  --dialog-paths <list>   Automation: queued file-dialog answers separated by ';'\n  --font-dir <dir>        Extra folder searched for bare emboss font names\n  --smoke-frames <N>      Render N frames on the real window, then close\n  --screenshot <png>      Save a window screenshot PNG (used with --smoke-frames)\n  --fps-probe <N>         Continuous-repaint real-window probe for N frames, then exit 0\n  --stats <path>          Write fettle.framestats/1 JSON (probe, smoke or interactive run)\n  --present-mode <mode>   auto | fifo | mailbox | immediate (default auto = AutoVsync)\n  --frame-latency <1|2>   desired_maximum_frame_latency (default 1)\n  --gpu <substr>          Prefer a wgpu adapter whose name contains <substr>\n  --no-software           Exclude CPU/software adapters (never pick llvmpipe)\n  --perf                  Run the offscreen wgpu viewport benchmark\n  --tris <n>              Perf scene triangle target (default 2000000)\n  --frames <n>            Perf measured frames (default 600)\n  --adapter <substr>      Perf adapter name substring (e.g. llvmpipe)\n  --json <path>           Write the perf JSON report to this path\n  --help, -h              Show this help (exit 0)\n  --version               Print version (exit 0)\n\nExit codes: 0 ok, 1 runtime/measurement failure, 2 bad arguments.\n"
    )
}

fn err_exit(msg: &str, code: i32) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(code);
}

fn build_wgpu_options(
    present_mode: wgpu::PresentMode,
    latency: Option<u32>,
    gpu_substr: Option<String>,
    no_software: bool,
) -> WgpuConfiguration {
    let selector: egui_wgpu::NativeAdapterSelectorMethod = Arc::new(move |adapters, surface| {
        let mut cands: Vec<&wgpu::Adapter> = adapters
            .iter()
            .filter(|a| {
                let info = a.get_info();
                if no_software && info.device_type == wgpu::DeviceType::Cpu {
                    return false;
                }
                match &gpu_substr {
                    Some(sub) => info.name.to_lowercase().contains(&sub.to_lowercase()),
                    None => true,
                }
            })
            .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
            .collect();
        cands.sort_by_key(|a| match a.get_info().device_type {
            wgpu::DeviceType::DiscreteGpu => 0,
            wgpu::DeviceType::IntegratedGpu => 1,
            wgpu::DeviceType::VirtualGpu => 2,
            wgpu::DeviceType::Cpu => 4,
            _ => 3,
        });
        cands
            .first()
            .map(|a| (*a).clone())
            .ok_or_else(|| "no suitable wgpu adapter".to_owned())
    });
    WgpuConfiguration {
        surface: SurfaceConfig {
            present_mode,
            desired_maximum_frame_latency: latency,
        },
        wgpu_setup: WgpuSetup::CreateNew(WgpuSetupCreateNew {
            native_adapter_selector: Some(selector),
            ..WgpuSetupCreateNew::without_display_handle()
        }),
        ..Default::default()
    }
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
    let mut probe_frames: Option<usize> = None;
    let mut stats_path: Option<PathBuf> = None;
    let mut present_arg = "auto".to_string();
    let mut frame_latency: u32 = 1;
    let mut gpu: Option<String> = None;
    let mut no_software = false;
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
            "--fps-probe" => {
                let v = need(&mut i);
                let n: usize = v
                    .parse()
                    .unwrap_or_else(|_| err_exit("--fps-probe must be a positive integer", 2));
                if n == 0 {
                    err_exit("--fps-probe must be at least 1", 2);
                }
                probe_frames = Some(n);
            }
            "--stats" => stats_path = Some(PathBuf::from(need(&mut i))),
            "--present-mode" => {
                present_arg = need(&mut i).to_ascii_lowercase();
                if !matches!(
                    present_arg.as_str(),
                    "auto" | "fifo" | "mailbox" | "immediate"
                ) {
                    err_exit("--present-mode must be auto, fifo, mailbox or immediate", 2);
                }
            }
            "--frame-latency" => {
                let v = need(&mut i);
                frame_latency = v
                    .parse()
                    .ok()
                    .filter(|n| *n == 1 || *n == 2)
                    .unwrap_or_else(|| err_exit("--frame-latency must be 1 or 2", 2));
            }
            "--gpu" => gpu = Some(need(&mut i)),
            "--no-software" => no_software = true,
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
    if probe_frames.is_some() && smoke_frames.is_some() {
        err_exit("--fps-probe and --smoke-frames cannot be combined", 2);
    }
    let (present_mode, present_label) = match present_arg.as_str() {
        "fifo" => (wgpu::PresentMode::Fifo, "Fifo"),
        "mailbox" => (wgpu::PresentMode::Mailbox, "Mailbox"),
        "immediate" => (wgpu::PresentMode::Immediate, "Immediate"),
        _ => (wgpu::PresentMode::AutoVsync, "AutoVsync"),
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(TITLE)
            .with_app_id("org.fettle.Fettle")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0]),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: build_wgpu_options(
            present_mode,
            Some(frame_latency),
            gpu.clone(),
            no_software,
        ),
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
                probe_frames,
                stats_path: stats_path.clone(),
                present_mode: present_label.to_string(),
                frame_latency: Some(frame_latency),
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
