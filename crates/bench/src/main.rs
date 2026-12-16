//! `fettle-bench` — Phase 0 repair / boolean / performance benchmark.
//!
//! Subcommands:
//!   repair --corpus <dir> [--jobs N] [--json <path>]
//!   pairs  --manifest <pairs.json> [--json <path>]
//!   perf   [--reps N] [--json <path>]
//!   all    --corpus <dir> [--jobs N] [--reps N] [--json <path>]
//!
//! Exit codes: 0 all measured gates pass, 1 a measured gate fails,
//! 2 harness/corpus error.

use fettle_geom::shapes::{icosphere, to_soup};
use fettle_geom::{Diagnostics, Mesh, count_nonmanifold_vertices, is_watertight};
use fettle_repair::{RepairOptions, RepairReport, repair_with_options};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const SCHEMA: &str = "fettle.bench-report/1";

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Args {
    corpus: Option<String>,
    manifest: Option<String>,
    json: Option<String>,
    jobs: usize,
    reps: Option<usize>,
    skip_perf: bool,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut a = Args {
        jobs: 1,
        ..Args::default()
    };
    let mut i = 0;
    while i < raw.len() {
        match raw[i].as_str() {
            "--corpus" => {
                i += 1;
                a.corpus = Some(raw.get(i).ok_or("--corpus needs a value")?.clone());
            }
            "--manifest" => {
                i += 1;
                a.manifest = Some(raw.get(i).ok_or("--manifest needs a value")?.clone());
            }
            "--json" => {
                i += 1;
                a.json = Some(raw.get(i).ok_or("--json needs a value")?.clone());
            }
            "--jobs" => {
                i += 1;
                a.jobs = raw
                    .get(i)
                    .ok_or("--jobs needs a value")?
                    .parse()
                    .map_err(|_| "--jobs must be an integer")?;
                if a.jobs == 0 {
                    return Err("--jobs must be >= 1".into());
                }
            }
            "--reps" => {
                i += 1;
                a.reps = Some(
                    raw.get(i)
                        .ok_or("--reps needs a value")?
                        .parse()
                        .map_err(|_| "--reps must be an integer")?,
                );
            }
            "--skip-perf" => a.skip_perf = true,
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    Ok(a)
}

fn now_utc() -> String {
    Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                String::from_utf8(o.stdout)
                    .ok()
                    .map(|s| s.trim().to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "unknown".into())
}

fn rustc_version() -> String {
    Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 {
        return format!("{n}/{d} (n/a)");
    }
    format!("{n}/{d} ({:.1}%)", 100.0 * n as f64 / d as f64)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((p * sorted.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    sorted[idx]
}

// ---------------------------------------------------------------------------
// Repair benchmark
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct Manifest {
    cases: Vec<ManifestCase>,
}

#[derive(Deserialize, Clone)]
struct ManifestCase {
    id: String,
    path: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    classes: Vec<String>,
    #[serde(default)]
    expected_signature: BTreeMap<String, u32>,
    ground_truth_volume: f64,
    #[serde(default)]
    is_control: bool,
    #[serde(default)]
    unit_negative_control: bool,
}

#[derive(Deserialize)]
struct RealManifest {
    models: Vec<RealModel>,
}

#[derive(Deserialize, Clone)]
struct RealModel {
    id: String,
    #[serde(default)]
    local_path: Option<String>,
    #[serde(default)]
    file_id: Option<u64>,
    #[serde(default)]
    license: Option<String>,
}

#[derive(Serialize, Clone)]
struct FileRecord {
    id: String,
    path: String,
    kind: String, // "generated_defect" | "control" | "real"
    format: String,
    source: String,
    classes: Vec<String>,
    expected_signature: BTreeMap<String, u32>,
    unit_negative_control: bool,
    license: Option<String>,
    ground_truth_volume: Option<f64>,
    detected: Option<bool>,
    missing_signals: Vec<String>,
    watertight_after: bool,
    boundary_edges_after: usize,
    non_manifold_edges_after: usize,
    non_manifold_vertices_after: usize,
    remaining_defects: Vec<String>,
    volume_after: f64,
    volume_error_pct: Option<f64>,
    volume_ok: Option<bool>,
    pass_gate1: bool,
    full_valid: bool,
    control_pass: Option<bool>,
    read_ms: f64,
    repair_ms: f64,
    error: Option<String>,
    repair: Option<RepairReport>,
}

#[derive(Serialize, Clone, Default)]
struct ClassStats {
    files: usize,
    watertight_after: usize,
    pass_gate1: usize,
    p50_ms: f64,
}

#[derive(Serialize, Clone, Default)]
struct RepairSummary {
    corpus: String,
    scope: String,
    total_files: usize,
    generated_defect_files: usize,
    control_files: usize,
    real_files: usize,
    real_models_with_license: usize,
    watertight_after_all: usize,
    // G1
    g1_common_total: usize,
    g1_common_pass: usize,
    g1_generated_total: usize,
    g1_generated_pass: usize,
    g1_real_total: usize,
    g1_real_pass: usize,
    volume_checked: usize,
    volume_within_1pct: usize,
    // G4
    controls_total: usize,
    controls_unchanged: usize,
    detection_total: usize,
    detection_detected: usize,
    detection_by_class: BTreeMap<String, [usize; 2]>,
    wrong_unit_total: usize,
    wrong_unit_flagged: usize,
    // latency
    p50_ms: f64,
    p95_ms: f64,
    // gate outcomes
    gate1_repair: bool,
    gate1_volume: bool,
    gate4_controls: bool,
    gate4_detection: bool,
    gate4_wrong_unit: bool,
    gate4_honesty: bool,
    all_measured_gates_pass: bool,
    per_class: BTreeMap<String, ClassStats>,
    failures: Vec<FileRecord>,
    files: Vec<FileRecord>,
}

fn diag_value(d: &Diagnostics, key: &str) -> Option<u64> {
    Some(match key {
        "boundary_edges_min" => d.boundary_edges as u64,
        "non_manifold_edges_min" => d.non_manifold_edges as u64,
        "non_manifold_vertices_min" => d.non_manifold_vertices as u64,
        "inconsistent_edges_min" => d.inconsistent_edges as u64,
        "inverted_shells_min" => d.inverted_shells as u64,
        "degenerate_triangles_min" => d.degenerate_triangles as u64,
        "duplicate_faces_min" => d.duplicate_faces as u64,
        "self_intersections_min" => d.self_intersections as u64,
        "shells_min" => d.shells as u64,
        "loose_vertices_min" => d.loose_vertices as u64,
        "scale_warning_min" => u64::from(d.scale_warning),
        _ => return None,
    })
}

fn check_signature(d: &Diagnostics, sig: &BTreeMap<String, u32>) -> (bool, Vec<String>) {
    let mut ok = true;
    let mut missing = Vec::new();
    for (k, &min) in sig {
        match diag_value(d, k) {
            Some(v) if v >= min as u64 => {}
            Some(v) => {
                ok = false;
                missing.push(format!("{k}: got {v}, expected >= {min}"));
            }
            None => {
                ok = false;
                missing.push(format!("{k}: unknown signature key"));
            }
        }
    }
    (ok, missing)
}

fn remaining_defects(post: &Diagnostics, kernel_valid: bool, kernel_checked: bool) -> Vec<String> {
    let mut v = Vec::new();
    if post.boundary_edges > 0 {
        v.push(format!("open_boundary({})", post.boundary_edges));
    }
    if post.non_manifold_edges > 0 {
        v.push(format!("non_manifold_edges({})", post.non_manifold_edges));
    }
    if post.non_manifold_vertices > 0 {
        v.push(format!(
            "non_manifold_vertices({})",
            post.non_manifold_vertices
        ));
    }
    if post.inconsistent_edges > 0 {
        v.push(format!("inconsistent_edges({})", post.inconsistent_edges));
    }
    if post.inverted_shells > 0 {
        v.push(format!("inverted_shells({})", post.inverted_shells));
    }
    if post.degenerate_triangles > 0 {
        v.push(format!(
            "degenerate_triangles({})",
            post.degenerate_triangles
        ));
    }
    if post.duplicate_faces > 0 {
        v.push(format!("duplicate_faces({})", post.duplicate_faces));
    }
    if post.self_intersections > 0 {
        v.push(format!("self_intersections({})", post.self_intersections));
    }
    if kernel_checked && !kernel_valid {
        v.push("kernel_invalid".to_string());
    }
    v
}

struct RepairJob {
    id: String,
    path: PathBuf,
    display_path: String,
    kind: String,
    format: String,
    source: String,
    classes: Vec<String>,
    expected_signature: BTreeMap<String, u32>,
    unit_negative_control: bool,
    gt: Option<f64>,
    license: Option<String>,
}

fn run_repair_job(job: &RepairJob) -> FileRecord {
    let t_read = Instant::now();
    let read_res = fettle_io::read_mesh(&job.path);
    let read_ms = t_read.elapsed().as_secs_f64() * 1000.0;
    let mesh: Mesh = match read_res {
        Ok(m) => m,
        Err(e) => {
            return FileRecord {
                id: job.id.clone(),
                path: job.display_path.clone(),
                kind: job.kind.clone(),
                format: job.format.clone(),
                source: job.source.clone(),
                classes: job.classes.clone(),
                expected_signature: job.expected_signature.clone(),
                unit_negative_control: job.unit_negative_control,
                license: job.license.clone(),
                ground_truth_volume: job.gt,
                detected: None,
                missing_signals: Vec::new(),
                watertight_after: false,
                boundary_edges_after: 0,
                non_manifold_edges_after: 0,
                non_manifold_vertices_after: 0,
                remaining_defects: vec!["read_error".into()],
                volume_after: 0.0,
                volume_error_pct: None,
                volume_ok: None,
                pass_gate1: false,
                full_valid: false,
                control_pass: Some(false),
                read_ms,
                repair_ms: 0.0,
                error: Some(format!("read error: {e}")),
                repair: None,
            };
        }
    };
    let triangles_before = mesh.tris.len();
    let opts = RepairOptions::default();
    let t = Instant::now();
    let outcome = repair_with_options(&mesh, &opts);
    let repair_ms = t.elapsed().as_secs_f64() * 1000.0;
    let report = outcome.report;
    let post = &report.post;
    let watertight_after = post.boundary_edges == 0 && post.non_manifold_edges == 0;
    let volume_after = outcome.mesh.signed_volume();
    let (volume_error_pct, volume_ok) = match job.gt {
        Some(gt) if gt != 0.0 => {
            let err = ((volume_after - gt).abs() / gt.abs()) * 100.0;
            (Some(err), Some(err <= 1.0))
        }
        _ => (None, None),
    };
    let pass_gate1 = watertight_after && volume_ok.unwrap_or(true);
    let full_valid = pass_gate1
        && post.non_manifold_vertices == 0
        && post.self_intersections == 0
        && (!report.kernel_checked || report.kernel_valid);
    let remaining = remaining_defects(post, report.kernel_valid, report.kernel_checked);
    let (detected, missing_signals) = if job.kind == "generated_defect" {
        let (ok, missing) = check_signature(&report.pre, &job.expected_signature);
        (Some(ok), missing)
    } else {
        (None, Vec::new())
    };
    let control_pass = if job.kind == "control" {
        let vol_ok_unchanged = match job.gt {
            Some(gt) if gt != 0.0 => ((volume_after - gt).abs() / gt.abs()) <= 1e-4,
            _ => false,
        };
        Some(
            !report.geometry_changed
                && report.actions_taken.is_empty()
                && watertight_after
                && outcome.mesh.tris.len() == triangles_before
                && vol_ok_unchanged
                && report.kernel_valid,
        )
    } else {
        None
    };
    FileRecord {
        id: job.id.clone(),
        path: job.display_path.clone(),
        kind: job.kind.clone(),
        format: job.format.clone(),
        source: job.source.clone(),
        classes: job.classes.clone(),
        expected_signature: job.expected_signature.clone(),
        unit_negative_control: job.unit_negative_control,
        license: job.license.clone(),
        ground_truth_volume: job.gt,
        detected,
        missing_signals,
        watertight_after,
        boundary_edges_after: post.boundary_edges,
        non_manifold_edges_after: post.non_manifold_edges,
        non_manifold_vertices_after: post.non_manifold_vertices,
        remaining_defects: remaining,
        volume_after,
        volume_error_pct,
        volume_ok,
        pass_gate1,
        full_valid,
        control_pass,
        read_ms,
        repair_ms,
        error: None,
        repair: Some(report),
    }
}

fn run_repair(corpus: &Path, jobs: usize) -> Result<RepairSummary, String> {
    let generated_dir = if corpus.join("generated/manifest.json").exists() {
        corpus.join("generated")
    } else if corpus.join("manifest.json").exists() {
        corpus.to_path_buf()
    } else {
        return Err(format!(
            "no manifest found under {} (looked for generated/manifest.json and manifest.json)",
            corpus.display()
        ));
    };
    let manifest_bytes = fs::read(generated_dir.join("manifest.json"))
        .map_err(|e| format!("cannot read manifest: {e}"))?;
    let manifest: Manifest =
        serde_json::from_slice(&manifest_bytes).map_err(|e| format!("bad manifest: {e}"))?;

    let mut repair_jobs: Vec<RepairJob> = Vec::new();
    // Controls first, then defect cases, then real models.
    for c in manifest.cases.iter().filter(|c| c.is_control) {
        let path = generated_dir.join(&c.path);
        repair_jobs.push(RepairJob {
            id: c.id.clone(),
            display_path: format!("{}/{}", generated_dir.display(), c.path),
            path,
            kind: "control".into(),
            format: c.format.clone(),
            source: c.source.clone(),
            classes: c.classes.clone(),
            expected_signature: c.expected_signature.clone(),
            unit_negative_control: c.unit_negative_control,
            gt: Some(c.ground_truth_volume),
            license: None,
        });
    }
    for c in manifest.cases.iter().filter(|c| !c.is_control) {
        let path = generated_dir.join(&c.path);
        repair_jobs.push(RepairJob {
            id: c.id.clone(),
            display_path: format!("{}/{}", generated_dir.display(), c.path),
            path,
            kind: "generated_defect".into(),
            format: c.format.clone(),
            source: c.source.clone(),
            classes: c.classes.clone(),
            expected_signature: c.expected_signature.clone(),
            unit_negative_control: c.unit_negative_control,
            gt: Some(c.ground_truth_volume),
            license: None,
        });
    }

    // Real models (optional).
    let real_manifest_path = corpus.join("real/manifest.json");
    if real_manifest_path.exists()
        && let Ok(bytes) = fs::read(&real_manifest_path)
        && let Ok(rm) = serde_json::from_slice::<RealManifest>(&bytes)
    {
        for m in rm.models {
            let rel = m
                .local_path
                .clone()
                .or_else(|| m.file_id.map(|f| format!("real/{f}.stl")))
                .unwrap_or_else(|| format!("real/{}.stl", m.id));
            let path = corpus.join(&rel);
            let shown = if path.starts_with(corpus) {
                format!("{}/{}", corpus.display(), rel)
            } else {
                path.display().to_string()
            };
            repair_jobs.push(RepairJob {
                id: m.id.clone(),
                path,
                display_path: shown,
                kind: "real".into(),
                format: Path::new(&rel)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("stl")
                    .to_string(),
                source: format!("Thingi10K file {}", m.file_id.unwrap_or(0)),
                classes: vec![],
                expected_signature: BTreeMap::new(),
                unit_negative_control: false,
                gt: None,
                license: m.license.clone(),
            });
        }
    }

    let results: Vec<FileRecord> = if jobs <= 1 {
        repair_jobs.iter().map(run_repair_job).collect()
    } else {
        use rayon::prelude::*;
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(jobs)
            .build()
            .map_err(|e| format!("rayon pool: {e}"))?;
        pool.install(|| repair_jobs.par_iter().map(run_repair_job).collect())
    };

    let mut summary = RepairSummary {
        corpus: corpus.display().to_string(),
        scope: "full corpus (generated defects + controls + real Thingi10K downloads)".into(),
        ..RepairSummary::default()
    };
    let mut times: Vec<f64> = Vec::new();
    let mut class_times: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in &results {
        summary.total_files += 1;
        match r.kind.as_str() {
            "control" => summary.control_files += 1,
            "generated_defect" => summary.generated_defect_files += 1,
            "real" => {
                summary.real_files += 1;
                if r.license.is_some() {
                    summary.real_models_with_license += 1;
                }
            }
            _ => {}
        }
        if r.watertight_after {
            summary.watertight_after_all += 1;
        }
        times.push(r.repair_ms);
        if r.kind == "generated_defect" {
            summary.g1_generated_total += 1;
            if r.pass_gate1 {
                summary.g1_generated_pass += 1;
            }
            if r.volume_ok.is_some() {
                summary.volume_checked += 1;
                if r.volume_ok == Some(true) {
                    summary.volume_within_1pct += 1;
                }
            }
            if r.detected == Some(true) {
                summary.detection_detected += 1;
            }
            if let Some(det) = r.detected {
                summary.detection_total += 1;
                for c in &r.classes {
                    let e = summary
                        .detection_by_class
                        .entry(c.clone())
                        .or_insert([0, 0]);
                    e[0] += usize::from(det);
                    e[1] += 1;
                }
            }
            if r.unit_negative_control {
                summary.wrong_unit_total += 1;
                let flagged = r
                    .repair
                    .as_ref()
                    .map(|rep| rep.pre.scale_warning || !rep.warnings.is_empty())
                    .unwrap_or(false);
                if flagged {
                    summary.wrong_unit_flagged += 1;
                }
            }
            let class = r
                .classes
                .first()
                .cloned()
                .unwrap_or_else(|| "uncategorized".into());
            let st = summary.per_class.entry(class.clone()).or_default();
            st.files += 1;
            if r.watertight_after {
                st.watertight_after += 1;
            }
            if r.pass_gate1 {
                st.pass_gate1 += 1;
            }
            class_times.entry(class).or_default().push(r.repair_ms);
            if !r.pass_gate1 || r.detected == Some(false) {
                summary.failures.push(r.clone());
            }
        } else if r.kind == "control" {
            summary.controls_total += 1;
            if r.control_pass == Some(true) {
                summary.controls_unchanged += 1;
            } else {
                summary.failures.push(r.clone());
            }
        } else if r.kind == "real" {
            summary.g1_real_total += 1;
            if r.pass_gate1 {
                summary.g1_real_pass += 1;
            } else {
                summary.failures.push(r.clone());
            }
        }
    }
    for (class, mut ts) in class_times {
        ts.sort_by(|a, b| a.total_cmp(b));
        if let Some(st) = summary.per_class.get_mut(&class) {
            st.p50_ms = percentile(&ts, 0.5);
        }
    }
    summary.g1_common_total = summary.g1_generated_total + summary.g1_real_total;
    summary.g1_common_pass = summary.g1_generated_pass + summary.g1_real_pass;
    times.sort_by(|a, b| a.total_cmp(b));
    summary.p50_ms = percentile(&times, 0.5);
    summary.p95_ms = percentile(&times, 0.95);

    let common_ok = summary.g1_common_total > 0
        && (summary.g1_common_pass as f64 / summary.g1_common_total as f64) >= 0.90;
    let volume_ok = summary.volume_checked > 0
        && (summary.volume_within_1pct as f64 / summary.volume_checked as f64) >= 0.90;
    summary.gate1_repair = common_ok;
    summary.gate1_volume = volume_ok;
    summary.gate4_controls =
        summary.controls_total > 0 && summary.controls_unchanged == summary.controls_total;
    summary.gate4_detection = summary.detection_total > 0
        && (summary.detection_detected as f64 / summary.detection_total as f64) >= 0.95;
    summary.gate4_wrong_unit =
        summary.wrong_unit_total > 0 && summary.wrong_unit_flagged == summary.wrong_unit_total;
    summary.gate4_honesty =
        summary.gate4_controls && summary.gate4_detection && summary.gate4_wrong_unit;
    summary.all_measured_gates_pass =
        summary.gate1_repair && summary.gate1_volume && summary.gate4_honesty;
    summary
        .failures
        .sort_by(|a, b| b.classes.first().cmp(&a.classes.first()));
    summary.files = results;
    Ok(summary)
}

// ---------------------------------------------------------------------------
// Pairs benchmark
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct PairsManifest {
    pairs: Vec<PairEntry>,
}

#[derive(Deserialize)]
struct PairEntry {
    id: String,
    a: PairSide,
    b: PairSide,
    expected_merge_volume: f64,
    expected_subtract_volume: f64,
    #[serde(default)]
    expected_intersect_volume: Option<f64>,
    #[serde(default)]
    notes: String,
}

#[derive(Deserialize)]
struct PairSide {
    path: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    defects: Vec<String>,
    ground_truth_volume: f64,
}

#[derive(Serialize, Clone)]
struct OpResult {
    ok: bool,
    closed_watertight: bool,
    non_manifold_edges: usize,
    non_manifold_vertices: usize,
    kernel_valid: bool,
    volume: f64,
    expected_volume: f64,
    volume_error_pct: f64,
    volume_ok: bool,
    error: Option<String>,
    elapsed_ms: f64,
}

#[derive(Serialize, Clone)]
struct PairRecord {
    id: String,
    a_path: String,
    b_path: String,
    a_defects: Vec<String>,
    b_defects: Vec<String>,
    a_repaired_watertight: bool,
    b_repaired_watertight: bool,
    a_repair_ms: f64,
    b_repair_ms: f64,
    merge: OpResult,
    subtract: OpResult,
    pass: bool,
}

#[derive(Serialize, Clone, Default)]
struct PairsSummary {
    manifest: String,
    pairs_total: usize,
    pairs_pass: usize,
    merge_pass: usize,
    subtract_pass: usize,
    gate3_booleans: bool,
    p50_ms: f64,
    pairs: Vec<PairRecord>,
}

fn eval_boolean(a: &Mesh, b: &Mesh, op: fettle_kernel::BoolOp, expected: f64) -> OpResult {
    let t = Instant::now();
    let res = fettle_kernel::boolean_with_volume(a, b, op);
    let elapsed_ms = t.elapsed().as_secs_f64() * 1000.0;
    match res {
        Ok((out, volume)) => {
            let wt = is_watertight(&out);
            let nmv = count_nonmanifold_vertices(&out);
            let kernel_valid = fettle_kernel::validate(&out).is_ok();
            let vol_err = if expected != 0.0 {
                ((volume - expected).abs() / expected.abs()) * 100.0
            } else {
                0.0
            };
            let volume_ok = vol_err <= 1.0;
            OpResult {
                ok: wt && kernel_valid && volume > 0.0 && volume_ok,
                closed_watertight: wt,
                non_manifold_edges: fettle_geom::edge_summary(&fettle_geom::build_edges(&out))
                    .non_manifold_edges,
                non_manifold_vertices: nmv,
                kernel_valid,
                volume,
                expected_volume: expected,
                volume_error_pct: vol_err,
                volume_ok,
                error: None,
                elapsed_ms,
            }
        }
        Err(e) => OpResult {
            ok: false,
            closed_watertight: false,
            non_manifold_edges: 0,
            non_manifold_vertices: 0,
            kernel_valid: false,
            volume: 0.0,
            expected_volume: expected,
            volume_error_pct: f64::INFINITY,
            volume_ok: false,
            error: Some(e.to_string()),
            elapsed_ms,
        },
    }
}

fn run_pairs(manifest_path: &Path) -> Result<PairsSummary, String> {
    let bytes = fs::read(manifest_path)
        .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
    let manifest: PairsManifest =
        serde_json::from_slice(&bytes).map_err(|e| format!("bad pairs manifest: {e}"))?;
    let base = manifest_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let mut summary = PairsSummary {
        manifest: manifest_path.display().to_string(),
        ..PairsSummary::default()
    };
    let opts = RepairOptions::default();
    let mut times = Vec::new();
    for p in &manifest.pairs {
        let ta = Instant::now();
        let a_mesh = fettle_io::read_mesh(&base.join(&p.a.path));
        let a_rep = a_mesh.as_ref().map(|m| repair_with_options(m, &opts)).ok();
        let a_ms = ta.elapsed().as_secs_f64() * 1000.0;
        let tb = Instant::now();
        let b_mesh = fettle_io::read_mesh(&base.join(&p.b.path));
        let b_rep = b_mesh.as_ref().map(|m| repair_with_options(m, &opts)).ok();
        let b_ms = tb.elapsed().as_secs_f64() * 1000.0;
        times.push(a_ms + b_ms);
        let a_ok = a_rep
            .as_ref()
            .map(|r| r.report.post.boundary_edges == 0 && r.report.post.non_manifold_edges == 0)
            .unwrap_or(false);
        let b_ok = b_rep
            .as_ref()
            .map(|r| r.report.post.boundary_edges == 0 && r.report.post.non_manifold_edges == 0)
            .unwrap_or(false);
        let (merge, subtract) = match (a_rep.as_ref(), b_rep.as_ref()) {
            (Some(ra), Some(rb)) => (
                eval_boolean(
                    &ra.mesh,
                    &rb.mesh,
                    fettle_kernel::BoolOp::Union,
                    p.expected_merge_volume,
                ),
                eval_boolean(
                    &ra.mesh,
                    &rb.mesh,
                    fettle_kernel::BoolOp::Subtract,
                    p.expected_subtract_volume,
                ),
            ),
            _ => {
                let mk_err = |expected: f64, msg: &str| OpResult {
                    ok: false,
                    closed_watertight: false,
                    non_manifold_edges: 0,
                    non_manifold_vertices: 0,
                    kernel_valid: false,
                    volume: 0.0,
                    expected_volume: expected,
                    volume_error_pct: f64::INFINITY,
                    volume_ok: false,
                    error: Some(msg.to_string()),
                    elapsed_ms: 0.0,
                };
                (
                    mk_err(p.expected_merge_volume, "input read/repair failed"),
                    mk_err(p.expected_subtract_volume, "input read/repair failed"),
                )
            }
        };
        let pass = a_ok && b_ok && merge.ok && subtract.ok;
        summary.pairs_total += 1;
        if merge.ok {
            summary.merge_pass += 1;
        }
        if subtract.ok {
            summary.subtract_pass += 1;
        }
        if pass {
            summary.pairs_pass += 1;
        }
        summary.pairs.push(PairRecord {
            id: p.id.clone(),
            a_path: format!("{}/{}", base.display(), p.a.path),
            b_path: format!("{}/{}", base.display(), p.b.path),
            a_defects: p.a.defects.clone(),
            b_defects: p.b.defects.clone(),
            a_repaired_watertight: a_ok,
            b_repaired_watertight: b_ok,
            a_repair_ms: a_ms,
            b_repair_ms: b_ms,
            merge,
            subtract,
            pass,
        });
        let _ = (
            &p.notes,
            &p.a.source,
            &p.a.ground_truth_volume,
            &p.b.ground_truth_volume,
            p.expected_intersect_volume,
        );
    }
    times.sort_by(|a, b| a.total_cmp(b));
    summary.p50_ms = percentile(&times, 0.5);
    let merge_rate = if summary.pairs_total > 0 {
        summary.merge_pass as f64 / summary.pairs_total as f64
    } else {
        0.0
    };
    let sub_rate = if summary.pairs_total > 0 {
        summary.subtract_pass as f64 / summary.pairs_total as f64
    } else {
        0.0
    };
    summary.gate3_booleans = summary.pairs_total > 0 && merge_rate >= 0.80 && sub_rate >= 0.80;
    Ok(summary)
}

// ---------------------------------------------------------------------------
// Perf benchmark
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
struct PerfSizeResult {
    label: String,
    subdivisions: u32,
    target: String,
    triangles: usize,
    soup_vertices: usize,
    reps: usize,
    times_ms: Vec<f64>,
    median_ms: f64,
    min_ms: f64,
    max_ms: f64,
    watertight_after: bool,
    kernel_valid: bool,
    volume_error_pct: f64,
    threshold_ms: f64,
    gate_pass: bool,
}

#[derive(Serialize, Clone, Default)]
struct PerfSummary {
    reps: usize,
    results: Vec<PerfSizeResult>,
    gate2_perf_100k: bool,
    gate2_perf_1m: bool,
    gate2_perf_5m: bool,
    gate2_perf_all: bool,
}

fn run_perf(reps: usize) -> PerfSummary {
    let specs: [(u32, &str, &str, f64); 3] = [
        (6, "100k", "~100k triangles (subdiv 6)", 5_000.0),
        (8, "1M", "~1M triangles (subdiv 8)", 5_000.0),
        (9, "5M", "~5M triangles (subdiv 9)", 30_000.0),
    ];
    let mut summary = PerfSummary {
        reps,
        ..PerfSummary::default()
    };
    for (sub, label, target, threshold_ms) in specs {
        let t_gen = Instant::now();
        let indexed = icosphere(10.0, sub);
        let gt_volume = indexed.signed_volume();
        let soup = to_soup(&indexed);
        let gen_ms = t_gen.elapsed().as_secs_f64() * 1000.0;
        eprintln!(
            "[perf] {} generated: {} tris in {:.0} ms",
            label,
            indexed.tris.len(),
            gen_ms
        );
        let opts = RepairOptions::default();
        let mut times = Vec::new();
        let mut last_ok = true;
        let mut last_kernel = false;
        let mut last_vol_err = f64::INFINITY;
        for rep in 0..reps {
            let t = Instant::now();
            let out = repair_with_options(&soup, &opts);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            times.push(ms);
            if rep == reps - 1 {
                let post = &out.report.post;
                last_ok = post.boundary_edges == 0 && post.non_manifold_edges == 0;
                last_kernel = out.report.kernel_valid;
                let vol = out.mesh.signed_volume();
                last_vol_err = if gt_volume != 0.0 {
                    ((vol - gt_volume).abs() / gt_volume.abs()) * 100.0
                } else {
                    0.0
                };
            }
            eprintln!(
                "[perf] {} rep {}/{}: {:.1} ms (watertight={})",
                label,
                rep + 1,
                reps,
                ms,
                out.report.post.watertight
            );
        }
        let mut sorted = times.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let median_ms = percentile(&sorted, 0.5);
        let min_ms = sorted.first().copied().unwrap_or(0.0);
        let max_ms = sorted.last().copied().unwrap_or(0.0);
        let gate_pass = median_ms <= threshold_ms;
        if label == "100k" {
            summary.gate2_perf_100k = gate_pass;
        }
        if label == "1M" {
            summary.gate2_perf_1m = gate_pass;
        }
        if label == "5M" {
            summary.gate2_perf_5m = gate_pass;
        }
        summary.results.push(PerfSizeResult {
            label: label.into(),
            subdivisions: sub,
            target: target.into(),
            triangles: indexed.tris.len(),
            soup_vertices: soup.positions.len(),
            reps,
            times_ms: times,
            median_ms,
            min_ms,
            max_ms,
            watertight_after: last_ok,
            kernel_valid: last_kernel,
            volume_error_pct: last_vol_err,
            threshold_ms,
            gate_pass,
        });
    }
    summary.gate2_perf_all =
        summary.gate2_perf_1m && summary.gate2_perf_5m && summary.gate2_perf_100k;
    summary
}

// ---------------------------------------------------------------------------
// JSON + human output
// ---------------------------------------------------------------------------

#[derive(Serialize, Default)]
struct Environment {
    os: String,
    arch: String,
    rustc: String,
    cpu_threads: usize,
}

#[derive(Serialize, Default)]
struct Gates {
    g1_repair: Option<bool>,
    g1_volume: Option<bool>,
    g2_perf_1m: Option<bool>,
    g2_perf_5m: Option<bool>,
    g3_booleans: Option<bool>,
    g4_controls: Option<bool>,
    g4_detection: Option<bool>,
    g4_wrong_unit: Option<bool>,
    overall_pass: Option<bool>,
}

#[derive(Serialize)]
struct JsonReport {
    schema: &'static str,
    command: String,
    timestamp_utc: String,
    commit: String,
    environment: Environment,
    gates: Gates,
    repair: Option<RepairSummary>,
    pairs: Option<PairsSummary>,
    perf: Option<PerfSummary>,
}

fn write_json(path: &str, report: &JsonReport) -> Result<(), String> {
    if let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    let s = serde_json::to_string_pretty(report).map_err(|e| format!("json: {e}"))?;
    fs::write(path, s).map_err(|e| format!("write {path}: {e}"))
}

fn print_repair_human(r: &RepairSummary) {
    println!(
        "fettle-bench repair — corpus {} — {} files",
        r.corpus, r.total_files
    );
    println!(
        "  generated defect cases: {} | controls: {} | real models: {}",
        r.generated_defect_files, r.control_files, r.real_files
    );
    println!(
        "  G1 Repair watertight        {}  {}   threshold >=90%  (common = defects + real)",
        if r.gate1_repair { "PASS" } else { "FAIL" },
        pct(r.g1_common_pass, r.g1_common_total)
    );
    println!(
        "     generated defects only   {}  {}",
        if r.g1_generated_total > 0 && r.g1_generated_pass == r.g1_generated_total {
            "PASS"
        } else {
            "INFO"
        },
        pct(r.g1_generated_pass, r.g1_generated_total)
    );
    println!(
        "     real Thingi10K models    INFO  {}",
        pct(r.g1_real_pass, r.g1_real_total)
    );
    println!(
        "     volume error <=1%        {}  {}   ground-truth cases",
        if r.gate1_volume { "PASS" } else { "FAIL" },
        pct(r.volume_within_1pct, r.volume_checked)
    );
    println!(
        "  G4 Honesty controls unchanged {}  {}   threshold =100%",
        if r.gate4_controls { "PASS" } else { "FAIL" },
        pct(r.controls_unchanged, r.controls_total)
    );
    println!(
        "     defects detected pre-repair {}  {}   threshold >=95%",
        if r.gate4_detection { "PASS" } else { "FAIL" },
        pct(r.detection_detected, r.detection_total)
    );
    println!(
        "     wrong unit scale flagged {}  {}   threshold =100%",
        if r.gate4_wrong_unit { "PASS" } else { "FAIL" },
        pct(r.wrong_unit_flagged, r.wrong_unit_total)
    );
    println!(
        "LATENCY (repair wall clock) p50 {:.2} ms | p95 {:.2} ms",
        r.p50_ms, r.p95_ms
    );
    println!("PER-DEFECT-CLASS SUCCESS (primary class; watertight after repair)");
    println!(
        "  {:<26} {:>5} {:>12} {:>10} {:>10}",
        "class", "files", "after repair", "pass", "p50 ms"
    );
    for (class, st) in &r.per_class {
        println!(
            "  {:<26} {:>5} {:>12} {:>10} {:>10.2}",
            class,
            st.files,
            pct(st.watertight_after, st.files),
            pct(st.pass_gate1, st.files),
            st.p50_ms
        );
    }
    println!("PRE-REPAIR DETECTION BY CLASS");
    for (class, [det, tot]) in &r.detection_by_class {
        println!("  {:<26} {:>12}", class, pct(*det, *tot));
    }
    if r.failures.is_empty() {
        println!("FAILING FILES: none");
    } else {
        println!(
            "FAILING FILES — {} need action (showing up to 20)",
            r.failures.len()
        );
        for f in r.failures.iter().take(20) {
            let class = f.classes.first().cloned().unwrap_or_else(|| f.kind.clone());
            println!("  [{}] {}", class, f.path);
            let reason = if let Some(e) = &f.error {
                e.clone()
            } else {
                format!(
                    "watertight={} remaining={:?} volume_err={:?} detected={:?}",
                    f.watertight_after, f.remaining_defects, f.volume_error_pct, f.detected
                )
            };
            println!("      reason: {reason}");
            println!(
                "      next:   inspect repair report in JSON; add regression case if confirmed"
            );
        }
        if r.failures.len() > 20 {
            println!(
                "  ... {} more failing files — see JSON report",
                r.failures.len() - 20
            );
        }
    }
}

fn print_pairs_human(p: &PairsSummary) {
    println!(
        "fettle-bench pairs — {} — {} pairs — p50 total repair {:.2} ms",
        p.manifest, p.pairs_total, p.p50_ms
    );
    println!(
        "  G3 Booleans {}  merge {}  subtract {}  (threshold >=80% each)",
        if p.gate3_booleans { "PASS" } else { "FAIL" },
        pct(p.merge_pass, p.pairs_total),
        pct(p.subtract_pass, p.pairs_total)
    );
    println!(
        "  both merge and subtract valid: {}",
        pct(p.pairs_pass, p.pairs_total)
    );
    for rec in p.pairs.iter().filter(|r| !r.pass) {
        println!(
            "  FAIL {} merge_ok={} subtract_ok={} merge_err={:?} subtract_err={:?}",
            rec.id, rec.merge.ok, rec.subtract.ok, rec.merge.error, rec.subtract.error
        );
    }
}

fn print_perf_human(p: &PerfSummary) {
    println!("fettle-bench perf — {} reps per size", p.reps);
    println!(
        "  {:<6} {:>10} {:>12} {:>10} {:>10} {:>8} {:>8}",
        "label", "tris", "median ms", "min ms", "max ms", "wt", "gate"
    );
    for r in &p.results {
        println!(
            "  {:<6} {:>10} {:>12.1} {:>10.1} {:>10.1} {:>8} {:>8}",
            r.label,
            r.triangles,
            r.median_ms,
            r.min_ms,
            r.max_ms,
            r.watertight_after,
            if r.gate_pass { "PASS" } else { "FAIL" }
        );
    }
    println!(
        "  G2 Perf  ~100k <=5s: {} | ~1M <=5s: {} | ~5M <=30s: {}",
        if p.gate2_perf_100k { "PASS" } else { "FAIL" },
        if p.gate2_perf_1m { "PASS" } else { "FAIL" },
        if p.gate2_perf_5m { "PASS" } else { "FAIL" }
    );
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.is_empty() {
        eprintln!("usage: fettle-bench <repair|pairs|perf|all> [options]");
        std::process::exit(2);
    }
    let cmd = raw[0].clone();
    let args = match parse_args(&raw[1..]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };
    let environment = Environment {
        os: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        rustc: rustc_version(),
        cpu_threads: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0),
    };
    let mut report = JsonReport {
        schema: SCHEMA,
        command: std::env::args().collect::<Vec<_>>().join(" "),
        timestamp_utc: now_utc(),
        commit: git_commit(),
        environment,
        gates: Gates::default(),
        repair: None,
        pairs: None,
        perf: None,
    };

    let mut exit = 0i32;
    match cmd.as_str() {
        "repair" => {
            let Some(corpus) = args.corpus.clone() else {
                eprintln!("error: repair needs --corpus <dir>");
                std::process::exit(2);
            };
            match run_repair(Path::new(&corpus), args.jobs) {
                Ok(s) => {
                    report.gates.g1_repair = Some(s.gate1_repair);
                    report.gates.g1_volume = Some(s.gate1_volume);
                    report.gates.g4_controls = Some(s.gate4_controls);
                    report.gates.g4_detection = Some(s.gate4_detection);
                    report.gates.g4_wrong_unit = Some(s.gate4_wrong_unit);
                    report.gates.overall_pass = Some(s.all_measured_gates_pass);
                    println!(
                        "fettle-bench repair — corpus {} — {} — commit {}",
                        s.corpus, report.timestamp_utc, report.commit
                    );
                    println!(
                        "VERDICT: {} — scope: G1 repair + G4 honesty (G2/G3 not run by this subcommand)",
                        if s.all_measured_gates_pass {
                            "PASS"
                        } else {
                            "FAIL"
                        }
                    );
                    print_repair_human(&s);
                    report.repair = Some(s);
                    if let Some(path) = &args.json
                        && let Err(e) = write_json(path, &report)
                    {
                        eprintln!("error: {e}");
                        exit = 2;
                    }
                    if exit == 0 && report.gates.overall_pass != Some(true) {
                        exit = 1;
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            }
        }
        "pairs" => {
            let Some(manifest) = args.manifest.clone() else {
                eprintln!("error: pairs needs --manifest <pairs.json>");
                std::process::exit(2);
            };
            match run_pairs(Path::new(&manifest)) {
                Ok(s) => {
                    report.gates.g3_booleans = Some(s.gate3_booleans);
                    report.gates.overall_pass = Some(s.gate3_booleans);
                    print_pairs_human(&s);
                    if let Some(path) = &args.json {
                        report.pairs = Some(s.clone());
                        if let Err(e) = write_json(path, &report) {
                            eprintln!("error: {e}");
                            exit = 2;
                        }
                    }
                    if exit == 0 && !s.gate3_booleans {
                        exit = 1;
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            }
        }
        "perf" => {
            let reps = args.reps.unwrap_or(3).max(1);
            let s = run_perf(reps);
            report.gates.g2_perf_1m = Some(s.gate2_perf_1m);
            report.gates.g2_perf_5m = Some(s.gate2_perf_5m);
            report.gates.overall_pass = Some(s.gate2_perf_all);
            print_perf_human(&s);
            if let Some(path) = &args.json {
                report.perf = Some(s);
                if let Err(e) = write_json(path, &report) {
                    eprintln!("error: {e}");
                    exit = 2;
                }
            }
            if exit == 0 && !report.gates.overall_pass.unwrap_or(false) {
                exit = 1;
            }
        }
        "all" => {
            let Some(corpus) = args.corpus.clone() else {
                eprintln!("error: all needs --corpus <dir>");
                std::process::exit(2);
            };
            let reps = args.reps.unwrap_or(3).max(1);
            let repair = match run_repair(Path::new(&corpus), args.jobs) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(2);
                }
            };
            let pairs_manifest = Path::new(&corpus).join("generated/pairs.json");
            let pairs = if pairs_manifest.exists() {
                match run_pairs(&pairs_manifest) {
                    Ok(s) => Some(s),
                    Err(e) => {
                        eprintln!("error: pairs: {e}");
                        std::process::exit(2);
                    }
                }
            } else {
                None
            };
            let perf = if args.skip_perf {
                None
            } else {
                Some(run_perf(reps))
            };
            let g1 = repair.gate1_repair && repair.gate1_volume;
            let g2 = perf.as_ref().map(|p| p.gate2_perf_1m && p.gate2_perf_5m);
            let g3 = pairs.as_ref().map(|p| p.gate3_booleans);
            let g4 = repair.gate4_honesty;
            report.gates = Gates {
                g1_repair: Some(repair.gate1_repair),
                g1_volume: Some(repair.gate1_volume),
                g2_perf_1m: perf.as_ref().map(|p| p.gate2_perf_1m),
                g2_perf_5m: perf.as_ref().map(|p| p.gate2_perf_5m),
                g3_booleans: g3,
                g4_controls: Some(repair.gate4_controls),
                g4_detection: Some(repair.gate4_detection),
                g4_wrong_unit: Some(repair.gate4_wrong_unit),
                overall_pass: None,
            };
            let all_pass = g1 && g2.unwrap_or(false) && g3.unwrap_or(false) && g4;
            report.gates.overall_pass = Some(all_pass);

            println!(
                "fettle-bench all — corpus {} — {} — commit {}",
                repair.corpus, report.timestamp_utc, report.commit
            );
            println!("VERDICT: {}", if all_pass { "PASS" } else { "FAIL" });
            println!("GATE CRITERIA");
            println!(
                "  G1 Repair watertight       {}  {}   threshold >=90%",
                if repair.gate1_repair { "PASS" } else { "FAIL" },
                pct(repair.g1_common_pass, repair.g1_common_total)
            );
            println!(
                "     volume error <=1%       {}  {}   ground-truth cases",
                if repair.gate1_volume { "PASS" } else { "FAIL" },
                pct(repair.volume_within_1pct, repair.volume_checked)
            );
            if let Some(p) = &perf {
                for r in &p.results {
                    if r.label == "1M" || r.label == "5M" {
                        println!(
                            "  G2 Perf p50 @ {} tris     {}  {:.1} ms ({} tris)  threshold <= {:.0} ms",
                            r.label,
                            if r.gate_pass { "PASS" } else { "FAIL" },
                            r.median_ms,
                            r.triangles,
                            r.threshold_ms
                        );
                    }
                }
            } else {
                println!("  G2 Perf                    NOT RUN (--skip-perf)");
            }
            if let Some(p) = &pairs {
                println!(
                    "  G3 Booleans ({} pairs)     {}  merge {}, subtract {}  threshold >=80% each",
                    p.pairs_total,
                    if p.gate3_booleans { "PASS" } else { "FAIL" },
                    pct(p.merge_pass, p.pairs_total),
                    pct(p.subtract_pass, p.pairs_total)
                );
            } else {
                println!("  G3 Booleans                NOT RUN (no pairs manifest)");
            }
            println!(
                "  G4 Honesty                 {}  controls unchanged {}, detected {}, wrong scale flagged {}",
                if repair.gate4_honesty { "PASS" } else { "FAIL" },
                pct(repair.controls_unchanged, repair.controls_total),
                pct(repair.detection_detected, repair.detection_total),
                pct(repair.wrong_unit_flagged, repair.wrong_unit_total)
            );
            println!();
            print_repair_human(&repair);
            println!();
            if let Some(p) = &pairs {
                print_pairs_human(p);
                println!();
            }
            if let Some(p) = &perf {
                print_perf_human(p);
            }
            report.repair = Some(repair);
            report.pairs = pairs;
            report.perf = perf;
            if let Some(path) = &args.json
                && let Err(e) = write_json(path, &report)
            {
                eprintln!("error: {e}");
                exit = 2;
            }
            if exit == 0 && !all_pass {
                exit = 1;
            }
        }
        other => {
            eprintln!("error: unknown subcommand '{other}'");
            std::process::exit(2);
        }
    }
    std::process::exit(exit);
}
