//! `fettle-bench` — Phase 0 repair / boolean / performance benchmark.
//!
//! Subcommands:
//!   repair --corpus <dir> [--jobs N] [--json <path>]
//!   pairs  --manifest <pairs.json> [--json <path>]
//!   perf   [--reps N] [--json <path>]
//!   all    --corpus <dir> [--jobs N] [--reps N] [--json <path>]
//!   report <file> [--json <path>]
//!
//! Scoring (coordinator rulings D3/D5):
//! * A repaired file is scored on the EXPORTED artifact: write binary STL,
//!   re-read it, and require the strict watertight definition (0 boundary
//!   edges, 0 non-manifold edges, 0 non-manifold vertices, 0 orientation-
//!   inconsistent edges, 0 degenerate triangles, positive signed volume).
//! * Gate 1 denominator is generated defect cases only; real Thingi10K models
//!   are reported separately as INFO.
//!
//! Exit codes: 0 all measured gates pass, 1 a measured gate fails / report
//! not watertight, 2 harness/corpus/argument error.

use fettle_geom::shapes::{grid_cube, to_soup};
use fettle_geom::{Diagnostics, Mesh, diagnose};
use fettle_io::read_mesh_ex;
use fettle_repair::{
    RepairOptions, RepairReport, ReportIssue, repair_with_options, strict_watertight,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const SCHEMA: &str = "fettle.bench-report/1";
const DEFAULT_REPS: usize = 5;

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

fn usage_main() -> &'static str {
    "fettle-bench — Fettle Phase 0 benchmark harness\n\
\n\
USAGE:\n\
  fettle-bench <command> [options]\n\
\n\
COMMANDS:\n\
  repair --corpus <dir> [--jobs N] [--json <path>]\n\
      Repair every case in corpus/ (generated defects, controls, real models),\n\
      score the exported STL artifact, print gate verdict + summary.\n\
  pairs --manifest <pairs.json> [--json <path>]\n\
      Repair both meshes of each pair, run Merge + Subtract, check closed output.\n\
  perf [--reps N] [--json <path>]\n\
      End-to-end STL read + repair + STL write wall-clock timing on ~100k, ~1M\n\
      and ~5M triangle grid cubes; 1 warm-up + N timed reps (default N=5).\n\
  all --corpus <dir> [--jobs N] [--reps N] [--json <path>] [--skip-perf]\n\
      Run repair + pairs + perf and print the full four-gate verdict.\n\
  report <file> [--json <path>]\n\
      Run repair on one mesh and print the human repair report\n\
      (fettle.repair-report/1 vocabulary: FOUND / FIXED / Could not fix /\n\
      Already clean / Result). --json writes the report JSON.\n\
  --help, -h\n\
      Show this help (exit 0).\n\
\n\
OPTIONS:\n\
  --corpus <dir>    Corpus root (contains generated/manifest.json, real/)\n\
  --manifest <path> Pairs manifest JSON\n\
  --jobs N          Parallel corpus workers for `repair`/`all` (default 1;\n\
                    perf is always single-threaded, jobs=1)\n\
  --reps N          Timed perf repetitions after 1 warm-up (default 5)\n\
  --json <path>     Write machine-readable JSON to this path (stdout stays human)\n\
  --skip-perf       In `all`, skip the perf section\n\
\n\
EXIT CODES:\n\
  0  all measured gates PASS (or report mesh is strictly watertight)\n\
  1  at least one measured gate FAILS / report has remaining issues\n\
  2  bad arguments, missing corpus/manifest, or harness error\n\
\n\
Progress lines for `perf` go to stderr ([perf] ...); human output goes to stdout.\n"
}

fn usage_sub(cmd: &str) -> &'static str {
    match cmd {
        "repair" => {
            "fettle-bench repair — repair + honesty benchmark\n\
\n\
USAGE: fettle-bench repair --corpus <dir> [--jobs N] [--json <path>]\n\
\n\
Scores repaired files on the exported STL artifact (strict watertight:\n\
0 boundary edges, 0 non-manifold edges, 0 non-manifold vertices, consistent\n\
orientation, 0 degenerate triangles, positive signed volume) and volume error\n\
<=1% vs ground truth. Gate 1 denominator = generated defect cases only; real\n\
Thingi10K models are printed separately as INFO.\n\
Exit: 0 all measured gates pass, 1 gate fails, 2 harness error.\n"
        }
        "pairs" => {
            "fettle-bench pairs — boolean pair benchmark\n\
\n\
USAGE: fettle-bench pairs --manifest <pairs.json> [--json <path>]\n\
\n\
Repairs both meshes of every pair, runs Merge (union) and Subtract through the\n\
kernel, and validates each output via STL round-trip + kernel re-import.\n\
Exit: 0 merge+subtract >=80% valid, 1 otherwise, 2 harness error.\n"
        }
        "perf" => {
            "fettle-bench perf — end-to-end repair throughput\n\
\n\
USAGE: fettle-bench perf [--reps N] [--json <path>]\n\
\n\
For ~100k, ~1M and ~5M triangle grid cubes: 1 warm-up + N timed reps (default\n\
5) of STL read + repair + STL write, wall-clock timed, single-threaded. Median\n\
<=5000 ms at ~1M and <=30000 ms at ~5M pass gate 2. Progress on stderr.\n\
Exit: 0 gates pass, 1 fail, 2 error.\n"
        }
        "all" => {
            "fettle-bench all — full Phase 0 benchmark\n\
\n\
USAGE: fettle-bench all --corpus <dir> [--jobs N] [--reps N] [--json <path>] [--skip-perf]\n\
\n\
Runs repair + pairs + perf, prints VERDICT with G1-G4 and writes JSON.\n\
Exit: 0 all four gates pass, 1 any gate fails, 2 harness error.\n"
        }
        "report" => {
            "fettle-bench report — human repair report for one mesh\n\
\n\
USAGE: fettle-bench report <file.stl|file.obj> [--json <path>]\n\
\n\
Repairs one mesh, re-reads the exported STL to score the artifact, and prints\n\
FOUND / FIXED / Could not fix / Left unchanged / Flagged lines followed by one\n\
Result line. --json writes the fettle.repair-report/1 JSON.\n\
Exit: 0 strictly watertight with no remaining issues, 1 remaining issues /\n\
not watertight, 2 read/argument error (including zero-triangle input).\n"
        }
        _ => usage_main(),
    }
}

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
                let v: usize = raw
                    .get(i)
                    .ok_or("--reps needs a value")?
                    .parse()
                    .map_err(|_| "--reps must be an integer")?;
                if v == 0 {
                    return Err("--reps must be >= 1".into());
                }
                a.reps = Some(v);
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

fn cpu_model() -> String {
    let txt = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("model name")
            && let Some(v) = rest.split(':').nth(1)
        {
            return v.trim().to_string();
        }
    }
    "unknown".to_string()
}

fn ram_total_gb() -> f64 {
    let txt = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:")
            && let Some(kb) = rest.split_whitespace().next()
            && let Ok(kb) = kb.parse::<f64>()
        {
            return kb / 1024.0 / 1024.0;
        }
    }
    0.0
}

fn os_pretty() -> String {
    let txt = fs::read_to_string("/etc/os-release").unwrap_or_default();
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            return rest.trim_matches('"').to_string();
        }
    }
    std::env::consts::OS.to_string()
}

fn kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into())
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 {
        return format!("{n}/{d} (n/a)");
    }
    format!("{n}/{d} ({:.1}%)", 100.0 * n as f64 / d as f64)
}

fn gate_mark(denom: usize, pass: bool) -> &'static str {
    if denom == 0 {
        "N/A"
    } else if pass {
        "PASS"
    } else {
        "FAIL"
    }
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
// Strict artifact check (D5)
// ---------------------------------------------------------------------------

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path(tag: &str) -> PathBuf {
    let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "fettle-bench-{}-{}-{}.stl",
        std::process::id(),
        tag,
        n
    ))
}

#[derive(Clone, Debug, Default, Serialize)]
struct ArtifactCheck {
    triangles: usize,
    boundary_edges: usize,
    non_manifold_edges: usize,
    non_manifold_vertices: usize,
    inconsistent_edges: usize,
    degenerate_triangles: usize,
    inverted_shells: usize,
    shells: usize,
    self_intersections: usize,
    volume: f64,
    strict_watertight: bool,
    warnings: Vec<String>,
    error: Option<String>,
}

/// Serialize `mesh` to binary STL, re-read it, and run strict diagnostics.
fn strict_check_mesh(mesh: &Mesh, tag: &str) -> ArtifactCheck {
    let path = temp_path(tag);
    let bytes = fettle_io::stl::write_binary(mesh);
    if let Err(e) = fs::write(&path, bytes) {
        return ArtifactCheck {
            error: Some(format!("could not write exported STL: {e}")),
            ..Default::default()
        };
    }
    let res = read_mesh_ex(&path);
    let _ = fs::remove_file(&path);
    match res {
        Ok(rm) => {
            let d = diagnose(&rm.mesh);
            ArtifactCheck {
                triangles: d.triangles,
                boundary_edges: d.boundary_edges,
                non_manifold_edges: d.non_manifold_edges,
                non_manifold_vertices: d.non_manifold_vertices,
                inconsistent_edges: d.inconsistent_edges,
                degenerate_triangles: d.degenerate_triangles,
                inverted_shells: d.inverted_shells,
                shells: d.shells,
                self_intersections: d.self_intersections,
                volume: d.volume,
                strict_watertight: strict_watertight(&d),
                warnings: rm.warnings,
                error: None,
            }
        }
        Err(e) => ArtifactCheck {
            error: Some(format!("re-reading exported STL failed: {e}")),
            ..Default::default()
        },
    }
}

fn artifact_issue(a: &ArtifactCheck) -> Option<(&'static str, &'static str, String, String)> {
    let (category, severity, what, next) = if a.non_manifold_vertices > 0 {
        (
            "nonmanifold_vertices",
            "blocking",
            format!(
                "{} non-manifold vertex/vertices remain in the exported STL (touching surface fans)",
                a.non_manifold_vertices
            ),
            "offset the extra fan during bowtie splitting so STL welding cannot re-merge it",
        )
    } else if a.non_manifold_edges > 0 {
        (
            "nonmanifold_edges",
            "blocking",
            format!(
                "{} non-manifold edge(s) remain in the exported STL",
                a.non_manifold_edges
            ),
            "resolve 3+-face edges before hole fill and re-verify the exported STL",
        )
    } else if a.boundary_edges > 0 {
        (
            "open_holes",
            "blocking",
            format!(
                "{} boundary edge(s) remain in the exported STL",
                a.boundary_edges
            ),
            "inspect remaining boundary loops for self-intersection or pinched rings",
        )
    } else if a.inconsistent_edges > 0 {
        (
            "flipped_normals",
            "warning",
            format!(
                "{} edge(s) with inconsistent winding remain in the exported STL",
                a.inconsistent_edges
            ),
            "inspect orientation propagation across non-manifold connections",
        )
    } else if a.degenerate_triangles > 0 {
        (
            "degenerate_triangles",
            "info",
            format!(
                "{} degenerate triangle(s) remain in the exported STL",
                a.degenerate_triangles
            ),
            "inspect coordinate precision and repeated vertices",
        )
    } else if a.error.is_some() {
        (
            "open_holes",
            "blocking",
            "the exported STL could not be re-read".to_string(),
            "check STL writer/reader round-trip",
        )
    } else if a.volume <= 0.0 {
        (
            "flipped_normals",
            "warning",
            "the exported STL has non-positive signed volume".to_string(),
            "check shell orientation before export",
        )
    } else {
        return None;
    };
    Some((
        category,
        severity,
        format!(
            "Found 1 {} issue ({severity}) — {what}.",
            category.replace('_', " ")
        ),
        format!(
            "Could not fix: 1 {category} ({severity}) — the defect remains in the exported STL. Still the exported mesh is not strictly watertight. Try: {next}."
        ),
    ))
}

fn recompute_status(report: &mut RepairReport, strict: bool) {
    report.result.watertight = strict;
    report.result.issues_found = report.issues.len();
    report.result.issues_fixed = report
        .issues
        .iter()
        .filter(|i| i.outcome == "fixed")
        .count();
    report.result.issues_remaining = report
        .issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .count();
    let flagged = report
        .issues
        .iter()
        .filter(|i| i.outcome == "flagged")
        .count();
    let status = if report.result.issues_remaining > 0 {
        if report.result.issues_fixed > 0 {
            "partially_repaired"
        } else {
            "could_not_repair"
        }
    } else if strict {
        if report.result.issues_fixed > 0 {
            "repaired"
        } else if flagged > 0 {
            "flagged"
        } else if report.issues.is_empty() {
            "clean"
        } else {
            "checked"
        }
    } else if report.result.issues_fixed > 0 {
        "partially_repaired"
    } else {
        "could_not_repair"
    };
    report.result.status = status.to_string();
    report.verdict = status.to_string();
}

/// Make the repair report reflect the exported-artifact strict check (D5/D6):
/// never let the report claim watertight/repaired while the exported STL still
/// has a defect.
fn reconcile_report(
    report: &mut RepairReport,
    artifact: &ArtifactCheck,
    path: &str,
    read_warnings: &[String],
) {
    report.file = Some(path.to_string());
    if !read_warnings.is_empty() {
        report.pre.warnings = read_warnings.to_vec();
        for w in read_warnings {
            if !report.warnings.contains(w) {
                report.warnings.push(w.clone());
            }
        }
    }
    if report.result.watertight
        && !artifact.strict_watertight
        && let Some((category, severity, found, fixed)) = artifact_issue(artifact)
        && !report
            .issues
            .iter()
            .any(|i| i.category == category && (i.outcome == "unfixed" || i.outcome == "partial"))
    {
        report.issues.push(ReportIssue {
            category: category.to_string(),
            severity: severity.to_string(),
            count: 1,
            outcome: "unfixed".to_string(),
            found,
            fixed: Some(fixed),
            detail: BTreeMap::new(),
        });
    }
    report.result.triangles = artifact.triangles;
    report.result.volume_mm3 = artifact.volume;
    recompute_status(report, artifact.strict_watertight);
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
    read_warnings: Vec<String>,
    artifact: ArtifactCheck,
    remaining_defects: Vec<String>,
    volume_after: f64,
    volume_error_pct: Option<f64>,
    volume_ok: Option<bool>,
    pass_gate1: bool,
    full_valid: bool,
    control_pass: Option<bool>,
    read_ms: f64,
    repair_ms: f64,
    artifact_ms: f64,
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
    // G1 (D3: generated defect cases only)
    g1_generated_total: usize,
    g1_generated_pass: usize,
    g1_watertight: usize,
    g1_volume_checked: usize,
    g1_volume_within_1pct: usize,
    // Real corpus: informational only, never in the G1 ratio.
    real_total: usize,
    real_pass: usize,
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
    // gates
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

fn remaining_defects(
    a: &ArtifactCheck,
    kernel_valid: bool,
    kernel_checked: bool,
    report: &RepairReport,
) -> Vec<String> {
    let mut v = Vec::new();
    if a.boundary_edges > 0 {
        v.push(format!("open_boundary({})", a.boundary_edges));
    }
    if a.non_manifold_edges > 0 {
        v.push(format!("non_manifold_edges({})", a.non_manifold_edges));
    }
    if a.non_manifold_vertices > 0 {
        v.push(format!(
            "non_manifold_vertices({})",
            a.non_manifold_vertices
        ));
    }
    if a.inconsistent_edges > 0 {
        v.push(format!("inconsistent_edges({})", a.inconsistent_edges));
    }
    if a.degenerate_triangles > 0 {
        v.push(format!("degenerate_triangles({})", a.degenerate_triangles));
    }
    if a.inverted_shells > 0 {
        v.push(format!("inverted_shells({})", a.inverted_shells));
    }
    if a.self_intersections > 0 {
        v.push(format!("self_intersections({})", a.self_intersections));
    }
    if a.volume <= 0.0 {
        v.push("non_positive_volume".into());
    }
    if let Some(e) = &a.error {
        v.push(format!("artifact_error({e})"));
    }
    if kernel_checked && !kernel_valid {
        v.push("kernel_invalid".to_string());
    }
    if report.result.issues_remaining > 0 && v.is_empty() {
        v.push("unresolved_issue".to_string());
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
    let read_res = read_mesh_ex(&job.path);
    let read_ms = t_read.elapsed().as_secs_f64() * 1000.0;
    let rm = match read_res {
        Ok(r) => r,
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
                read_warnings: Vec::new(),
                artifact: ArtifactCheck::default(),
                remaining_defects: vec!["read_error".into()],
                volume_after: 0.0,
                volume_error_pct: None,
                volume_ok: None,
                pass_gate1: false,
                full_valid: false,
                control_pass: Some(false),
                read_ms,
                repair_ms: 0.0,
                artifact_ms: 0.0,
                error: Some(format!("read error: {e}")),
                repair: None,
            };
        }
    };
    let warnings = rm.warnings.clone();
    if rm.mesh.tris.is_empty() {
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
            read_warnings: warnings,
            artifact: ArtifactCheck::default(),
            remaining_defects: vec!["empty_input(0 triangles)".into()],
            volume_after: 0.0,
            volume_error_pct: None,
            volume_ok: None,
            pass_gate1: false,
            full_valid: false,
            control_pass: Some(false),
            read_ms,
            repair_ms: 0.0,
            artifact_ms: 0.0,
            error: Some("input mesh contains zero triangles; nothing to repair".into()),
            repair: None,
        };
    }
    let triangles_before = rm.mesh.tris.len();
    let opts = RepairOptions::default();
    let t = Instant::now();
    let outcome = repair_with_options(&rm.mesh, &opts);
    let repair_ms = t.elapsed().as_secs_f64() * 1000.0;

    // D5: score the exported/reloaded STL artifact, not the in-memory mesh.
    let t_art = Instant::now();
    let artifact = strict_check_mesh(&outcome.mesh, "repair");
    let artifact_ms = t_art.elapsed().as_secs_f64() * 1000.0;

    let mut report = outcome.report;
    reconcile_report(&mut report, &artifact, &job.display_path, &warnings);

    let watertight = artifact.strict_watertight;
    let volume_after = artifact.volume;
    let (volume_error_pct, volume_ok) = match job.gt {
        Some(gt) if gt != 0.0 => {
            let err = ((volume_after - gt).abs() / gt.abs()) * 100.0;
            (Some(err), Some(err <= 1.0))
        }
        _ => (None, None),
    };
    let pass_gate1 = artifact.error.is_none() && watertight && volume_ok.unwrap_or(true);
    let full_valid = pass_gate1
        && artifact.self_intersections == 0
        && artifact.degenerate_triangles == 0
        && (!report.kernel_checked || report.kernel_valid);
    let remaining = remaining_defects(
        &artifact,
        report.kernel_valid,
        report.kernel_checked,
        &report,
    );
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
                && watertight
                && artifact.triangles == triangles_before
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
        read_warnings: warnings,
        artifact,
        remaining_defects: remaining,
        volume_after,
        volume_error_pct,
        volume_ok,
        pass_gate1,
        full_valid,
        control_pass,
        read_ms,
        repair_ms,
        artifact_ms,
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
    for c in manifest.cases.iter().filter(|c| c.is_control) {
        repair_jobs.push(RepairJob {
            id: c.id.clone(),
            display_path: format!("{}/{}", generated_dir.display(), c.path),
            path: generated_dir.join(&c.path),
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
        repair_jobs.push(RepairJob {
            id: c.id.clone(),
            display_path: format!("{}/{}", generated_dir.display(), c.path),
            path: generated_dir.join(&c.path),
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
            let shown = format!("{}/{}", corpus.display(), rel);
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
        scope: "full corpus (generated defects + controls + real Thingi10K downloads); scored on exported STL artifacts".into(),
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
        if r.artifact.strict_watertight {
            summary.watertight_after_all += 1;
        }
        times.push(r.repair_ms);
        if r.kind == "generated_defect" {
            summary.g1_generated_total += 1;
            if r.pass_gate1 {
                summary.g1_generated_pass += 1;
            }
            if r.artifact.strict_watertight {
                summary.g1_watertight += 1;
            }
            if r.volume_ok.is_some() {
                summary.g1_volume_checked += 1;
                if r.volume_ok == Some(true) {
                    summary.g1_volume_within_1pct += 1;
                }
            }
            if let Some(det) = r.detected {
                summary.detection_total += 1;
                if det {
                    summary.detection_detected += 1;
                }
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
                    .map(|rep| {
                        rep.pre.scale_warning
                            || rep
                                .issues
                                .iter()
                                .any(|i| i.category == "wrong_scale" && i.outcome == "flagged")
                    })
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
            if r.artifact.strict_watertight {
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
            summary.real_total += 1;
            if r.pass_gate1 {
                summary.real_pass += 1;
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
    times.sort_by(|a, b| a.total_cmp(b));
    summary.p50_ms = percentile(&times, 0.5);
    summary.p95_ms = percentile(&times, 0.95);

    summary.gate1_repair = summary.g1_generated_total > 0
        && (summary.g1_generated_pass as f64 / summary.g1_generated_total as f64) >= 0.90;
    summary.gate1_volume = summary.g1_volume_checked > 0
        && (summary.g1_volume_within_1pct as f64 / summary.g1_volume_checked as f64) >= 0.90;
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
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for f in &summary.failures {
        *counts.entry(failure_category(f)).or_insert(0) += 1;
    }
    summary.failures.sort_by(|a, b| {
        let ca = failure_category(a);
        let cb = failure_category(b);
        counts
            .get(&cb)
            .cmp(&counts.get(&ca))
            .then_with(|| ca.cmp(&cb))
            .then_with(|| a.path.cmp(&b.path))
    });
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
        Ok((out, kernel_volume)) => {
            let artifact = strict_check_mesh(&out, "boolean");
            let kernel_valid = fettle_kernel::validate(&out).is_ok();
            let vol_err = if expected != 0.0 {
                ((artifact.volume - expected).abs() / expected.abs()) * 100.0
            } else {
                0.0
            };
            let volume_ok = vol_err <= 1.0;
            let ok = artifact.error.is_none()
                && artifact.strict_watertight
                && kernel_valid
                && kernel_volume > 0.0
                && artifact.volume > 0.0
                && volume_ok;
            OpResult {
                ok,
                closed_watertight: artifact.strict_watertight,
                non_manifold_edges: artifact.non_manifold_edges,
                non_manifold_vertices: artifact.non_manifold_vertices,
                kernel_valid,
                volume: artifact.volume,
                expected_volume: expected,
                volume_error_pct: vol_err,
                volume_ok,
                error: artifact.error,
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

fn repaired_mesh_watertight(mesh: &Mesh) -> bool {
    strict_check_mesh(mesh, "pair-input").strict_watertight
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
            .map(|r| repaired_mesh_watertight(&r.mesh))
            .unwrap_or(false);
        let b_ok = b_rep
            .as_ref()
            .map(|r| repaired_mesh_watertight(&r.mesh))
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
// Perf benchmark (D7)
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
struct PerfSizeResult {
    label: String,
    target: String,
    triangles: usize,
    soup_vertices: usize,
    input_file_bytes: u64,
    warmup_ms: f64,
    reps: usize,
    times_ms: Vec<f64>,
    median_ms: f64,
    p95_ms: f64,
    min_ms: f64,
    max_ms: f64,
    last_read_ms: f64,
    last_repair_ms: f64,
    last_write_ms: f64,
    strict_watertight_after: bool,
    kernel_valid: bool,
    volume_error_pct: f64,
    threshold_ms: f64,
    gate_pass: bool,
}

#[derive(Serialize, Clone, Default)]
struct PerfSummary {
    protocol: String,
    jobs: usize,
    reps: usize,
    warm_up_runs: usize,
    results: Vec<PerfSizeResult>,
    gate2_perf_100k: bool,
    gate2_perf_1m: bool,
    gate2_perf_5m: bool,
    gate2_perf_all: bool,
}

struct OnePerfRun {
    total_ms: f64,
    read_ms: f64,
    repair_ms: f64,
    write_ms: f64,
    kernel_valid: bool,
}

fn run_perf(reps: usize) -> PerfSummary {
    let specs: [(usize, &str, &str, f64); 3] = [
        (
            91,
            "100k",
            "~100k triangles (subdivided grid cube N=91)",
            5_000.0,
        ),
        (
            289,
            "1M",
            "~1M triangles (subdivided grid cube N=289)",
            5_000.0,
        ),
        (
            645,
            "5M",
            "~5M triangles (subdivided grid cube N=645)",
            30_000.0,
        ),
    ];
    let mut summary = PerfSummary {
        protocol: "end-to-end STL read + repair + STL write, wall-clock timed, single-threaded (jobs=1), 1 warm-up + N timed reps, median reported".to_string(),
        jobs: 1,
        reps,
        warm_up_runs: 1,
        ..PerfSummary::default()
    };
    let opts = RepairOptions::default();
    for (n, label, target, threshold_ms) in specs {
        let t_gen = Instant::now();
        let indexed = grid_cube(n, 10.0);
        let gt_volume = indexed.signed_volume();
        let soup = to_soup(&indexed);
        let input_path = temp_path("perf-in");
        let output_path = temp_path("perf-out");
        let input_bytes = fettle_io::stl::write_binary(&soup);
        let input_file_bytes = input_bytes.len() as u64;
        fs::write(&input_path, &input_bytes).expect("write perf input STL");
        drop(input_bytes);
        let gen_ms = t_gen.elapsed().as_secs_f64() * 1000.0;
        eprintln!(
            "[perf] {} input STL: {} triangles, {:.1} MB, generated in {:.0} ms",
            label,
            indexed.tris.len(),
            input_file_bytes as f64 / 1e6,
            gen_ms
        );

        let run_once = |tag: &str| -> Result<OnePerfRun, String> {
            let t0 = Instant::now();
            let t_r = Instant::now();
            let rm = read_mesh_ex(&input_path).map_err(|e| format!("read input: {e}"))?;
            let read_ms = t_r.elapsed().as_secs_f64() * 1000.0;
            let t_rep = Instant::now();
            let out = repair_with_options(&rm.mesh, &opts);
            let repair_ms = t_rep.elapsed().as_secs_f64() * 1000.0;
            let t_w = Instant::now();
            let bytes = fettle_io::stl::write_binary(&out.mesh);
            fs::write(&output_path, &bytes).map_err(|e| format!("write output: {e}"))?;
            let write_ms = t_w.elapsed().as_secs_f64() * 1000.0;
            let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
            eprintln!(
                "[perf] {} {}: {:.1} ms total (read {:.1}, repair {:.1}, write {:.1})",
                label, tag, total_ms, read_ms, repair_ms, write_ms
            );
            Ok(OnePerfRun {
                total_ms,
                read_ms,
                repair_ms,
                write_ms,
                kernel_valid: out.report.kernel_valid,
            })
        };

        // 1 warm-up (excluded from the timed median).
        let warm = match run_once("warm-up") {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[perf] {} failed: {e}", label);
                let _ = fs::remove_file(&input_path);
                let _ = fs::remove_file(&output_path);
                continue;
            }
        };
        let mut times = Vec::with_capacity(reps);
        let mut last_run: Option<OnePerfRun> = None;
        for rep in 1..=reps {
            match run_once(&format!("rep {rep}/{reps}")) {
                Ok(r) => {
                    times.push(r.total_ms);
                    last_run = Some(r);
                }
                Err(e) => {
                    eprintln!("[perf] {} rep {rep} failed: {e}", label);
                }
            }
        }
        // Score the final exported output artifact (outside the timed loop).
        let artifact = if output_path.exists() {
            match read_mesh_ex(&output_path) {
                Ok(rm) => {
                    let d = diagnose(&rm.mesh);
                    ArtifactCheck {
                        triangles: d.triangles,
                        boundary_edges: d.boundary_edges,
                        non_manifold_edges: d.non_manifold_edges,
                        non_manifold_vertices: d.non_manifold_vertices,
                        inconsistent_edges: d.inconsistent_edges,
                        degenerate_triangles: d.degenerate_triangles,
                        inverted_shells: d.inverted_shells,
                        shells: d.shells,
                        self_intersections: d.self_intersections,
                        volume: d.volume,
                        strict_watertight: strict_watertight(&d),
                        warnings: rm.warnings,
                        error: None,
                    }
                }
                Err(e) => ArtifactCheck {
                    error: Some(format!("read output: {e}")),
                    ..Default::default()
                },
            }
        } else {
            ArtifactCheck {
                error: Some("no output file".into()),
                ..Default::default()
            }
        };
        let _ = fs::remove_file(&input_path);
        let _ = fs::remove_file(&output_path);
        let mut sorted = times.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let median_ms = percentile(&sorted, 0.5);
        let p95_ms = percentile(&sorted, 0.95);
        let min_ms = sorted.first().copied().unwrap_or(0.0);
        let max_ms = sorted.last().copied().unwrap_or(0.0);
        let volume_error_pct = if gt_volume != 0.0 {
            ((artifact.volume - gt_volume).abs() / gt_volume.abs()) * 100.0
        } else {
            0.0
        };
        let gate_pass = median_ms <= threshold_ms && !times.is_empty();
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
            target: target.into(),
            triangles: indexed.tris.len(),
            soup_vertices: soup.positions.len(),
            input_file_bytes,
            warmup_ms: warm.total_ms,
            reps: times.len(),
            times_ms: times,
            median_ms,
            p95_ms,
            min_ms,
            max_ms,
            last_read_ms: last_run.as_ref().map(|r| r.read_ms).unwrap_or(0.0),
            last_repair_ms: last_run.as_ref().map(|r| r.repair_ms).unwrap_or(0.0),
            last_write_ms: last_run.as_ref().map(|r| r.write_ms).unwrap_or(0.0),
            strict_watertight_after: artifact.strict_watertight,
            kernel_valid: last_run.as_ref().map(|r| r.kernel_valid).unwrap_or(false),
            volume_error_pct,
            threshold_ms,
            gate_pass,
        });
    }
    summary.gate2_perf_all =
        summary.gate2_perf_100k && summary.gate2_perf_1m && summary.gate2_perf_5m;
    summary
}

// ---------------------------------------------------------------------------
// JSON + human output
// ---------------------------------------------------------------------------

#[derive(Serialize, Default)]
struct Environment {
    os: String,
    os_pretty: String,
    kernel: String,
    arch: String,
    cpu_model: String,
    ram_total_gb: f64,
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

fn write_json(path: &str, report: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    let s = serde_json::to_string_pretty(report).map_err(|e| format!("json: {e}"))?;
    fs::write(path, s).map_err(|e| format!("write {path}: {e}"))
}

fn failure_category(rec: &FileRecord) -> String {
    if let Some(e) = &rec.error {
        if e.contains("zero triangles") || e.contains("empty") {
            return "open_holes".into();
        }
        return "read_error".into();
    }
    if rec.artifact.strict_watertight && rec.volume_ok == Some(false) {
        return "wrong_scale".into();
    }
    if let Some(c) = rec.classes.first() {
        let cat = match c.as_str() {
            "deleted_faces" => "open_holes",
            "flipped_face" | "flipped_shell" | "wrong_winding" => "flipped_normals",
            "duplicate_shell" => "duplicate_shells",
            "self_intersecting" => "self_intersections",
            "zero_area" | "ascii_precision" => "degenerate_triangles",
            "non_manifold_edge" => "nonmanifold_edges",
            "bowtie_vertex" => "nonmanifold_vertices",
            "disconnected_components" => "disconnected_pieces",
            "loose_vertices" => "loose_vertices",
            "extreme_scale" | "wrong_unit_scale" => "wrong_scale",
            _ => "open_holes",
        };
        if rec.kind == "generated_defect" && (!rec.pass_gate1 || rec.detected == Some(false)) {
            return cat.into();
        }
    }
    if let Some(d) = rec.remaining_defects.first() {
        let prefix = d.split('(').next().unwrap_or(d);
        let cat = match prefix {
            "open_boundary" => "open_holes",
            "non_manifold_edges" | "kernel_invalid" => "nonmanifold_edges",
            "non_manifold_vertices" => "nonmanifold_vertices",
            "inconsistent_edges" | "inverted_shells" | "non_positive_volume" => "flipped_normals",
            "degenerate_triangles" => "degenerate_triangles",
            "duplicate_faces" => "duplicate_shells",
            "self_intersections" => "self_intersections",
            _ => "open_holes",
        };
        return cat.into();
    }
    if rec.kind == "control" {
        return "control_changed".into();
    }
    "open_holes".into()
}

fn failure_reason(rec: &FileRecord) -> String {
    if let Some(e) = &rec.error {
        return e.clone();
    }
    let a = &rec.artifact;
    if !a.strict_watertight {
        let mut parts: Vec<String> = Vec::new();
        if a.boundary_edges > 0 {
            parts.push(format!(
                "{} boundary edge(s) remain after hole filling",
                a.boundary_edges
            ));
        }
        if a.non_manifold_edges > 0 {
            parts.push(format!(
                "{} non-manifold edge(s) remain after fin removal and hole filling",
                a.non_manifold_edges
            ));
        }
        if a.non_manifold_vertices > 0 {
            parts.push(format!(
                "{} non-manifold vertex/vertices remain — touching fans still share a point in the exported STL",
                a.non_manifold_vertices
            ));
        }
        if a.inconsistent_edges > 0 {
            parts.push(format!(
                "{} edge(s) with inconsistent winding remain",
                a.inconsistent_edges
            ));
        }
        if a.degenerate_triangles > 0 {
            parts.push(format!(
                "{} degenerate triangle(s) remain",
                a.degenerate_triangles
            ));
        }
        if a.volume <= 0.0 {
            parts.push("signed volume is not positive".to_string());
        }
        if let Some(e) = &a.error {
            parts.push(e.clone());
        }
        if parts.is_empty() {
            parts.push("exported STL is not strictly watertight".to_string());
        }
        return format!("exported STL is not watertight: {}", parts.join("; "));
    }
    if rec.volume_ok == Some(false) {
        return format!(
            "volume error {:.3}% exceeds 1% vs ground truth ({:.6} vs {:.6})",
            rec.volume_error_pct.unwrap_or(0.0),
            rec.volume_after,
            rec.ground_truth_volume.unwrap_or(0.0)
        );
    }
    if rec.detected == Some(false) {
        return format!(
            "injected defect was not detected pre-repair (missing: {})",
            rec.missing_signals.join("; ")
        );
    }
    if rec.control_pass == Some(false) {
        return "control was modified or failed strict validation".into();
    }
    "failed strict validation".into()
}

fn failure_next(cat: &str) -> &'static str {
    match cat {
        "open_holes" => {
            "inspect the remaining boundary loops; check hole-fill projection/self-intersection and add a regression case"
        }
        "nonmanifold_edges" => {
            "resolve 3+-face edges before hole fill, then re-verify the exported STL (D6 regression)"
        }
        "nonmanifold_vertices" => {
            "offset the extra bowtie fan so STL welding cannot re-merge it; keep the round-trip test"
        }
        "flipped_normals" => {
            "inspect orientation propagation across shared edges and shell-volume normalization"
        }
        "duplicate_shells" => "check duplicate-face removal and overlapping-shell union merge",
        "self_intersections" => {
            "check overlapping-shell boolean union; add the shell to the regression corpus"
        }
        "degenerate_triangles" => {
            "inspect zero-area faces / coordinate precision; re-check after STL export"
        }
        "wrong_scale" => "check units and volume error against the manifest ground truth",
        "control_changed" => {
            "a clean control must pass through with no actions; inspect the repair action log"
        }
        "read_error" => "verify the file is a valid STL/OBJ and the parser handles its edge case",
        _ => "inspect the per-file report in JSON and add a regression case",
    }
}

fn print_failures(r: &RepairSummary) {
    if r.failures.is_empty() {
        println!("FAILING FILES: none");
        return;
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for f in &r.failures {
        *counts.entry(failure_category(f)).or_insert(0) += 1;
    }
    let mut sorted = r.failures.clone();
    sorted.sort_by(|a, b| {
        let ca = failure_category(a);
        let cb = failure_category(b);
        counts
            .get(&cb)
            .cmp(&counts.get(&ca))
            .then_with(|| ca.cmp(&cb))
            .then_with(|| a.path.cmp(&b.path))
    });
    let total = sorted.len();
    let shown = total.min(20);
    println!("FAILING FILES — {total} need action ({shown} shown of {total})");
    for f in sorted.iter().take(shown) {
        let cat = failure_category(f);
        println!("  [{cat}] {}", f.path);
        println!("      reason: {}", failure_reason(f));
        println!("      next:   {}", failure_next(&cat));
    }
    if total > shown {
        println!(
            "  ... {} more failing files — see JSON report ({shown} shown of {total})",
            total - shown
        );
    } else {
        println!("  ({shown} shown of {total})");
    }
}

fn print_latency(r: &RepairSummary, perf: Option<&PerfSummary>) {
    println!("LATENCY (repair, wall clock)");
    println!(
        "  {:<8} {:>16} {:>12} {:>12}  note",
        "bucket", "files/reps", "p50", "p95"
    );
    match perf {
        Some(p) => {
            for res in &p.results {
                println!(
                    "  {:<8} {:>16} {:>10.1} ms {:>10.1} ms  median of {} reps + 1 warm-up, end-to-end STL read+repair+write",
                    res.label,
                    format!("reps={}", res.reps),
                    res.median_ms,
                    res.p95_ms,
                    res.reps
                );
            }
        }
        None => {
            for label in ["100k", "1M", "5M"] {
                println!(
                    "  {:<8} {:>16} {:>12} {:>12}  not measured in this subcommand (run `fettle-bench perf`)",
                    label, "-", "-", "-"
                );
            }
        }
    }
    println!(
        "  {:<8} {:>16} {:>10.2} ms {:>10.2} ms  all corpus files (per-file repair call)",
        "corpus",
        format!("files={}", r.total_files),
        r.p50_ms,
        r.p95_ms
    );
}

fn print_repair_body(r: &RepairSummary) {
    println!(
        "  generated defect cases: {} | controls: {} | real models: {} (real INFO, not part of G1)",
        r.generated_defect_files, r.control_files, r.real_files
    );
    println!(
        "  G1 Repair watertight        {}  {}   threshold >=90%  (generated defect cases only)",
        gate_mark(r.g1_generated_total, r.gate1_repair),
        pct(r.g1_generated_pass, r.g1_generated_total)
    );
    println!(
        "     generated watertight     INFO  {}",
        pct(r.g1_watertight, r.g1_generated_total)
    );
    println!(
        "     real Thingi10K models    INFO  {}   (separate, not in G1)",
        pct(r.real_pass, r.real_total)
    );
    println!(
        "     volume error <=1%        {}  {}   ground-truth cases",
        gate_mark(r.g1_volume_checked, r.gate1_volume),
        pct(r.g1_volume_within_1pct, r.g1_volume_checked)
    );
    println!(
        "  G4 Honesty controls unchanged {}  {}   threshold =100%",
        gate_mark(r.controls_total, r.gate4_controls),
        pct(r.controls_unchanged, r.controls_total)
    );
    println!(
        "     defects detected pre-repair {}  {}   threshold >=95%",
        gate_mark(r.detection_total, r.gate4_detection),
        pct(r.detection_detected, r.detection_total)
    );
    println!(
        "     wrong unit scale flagged {}  {}   threshold =100%",
        gate_mark(r.wrong_unit_total, r.gate4_wrong_unit),
        pct(r.wrong_unit_flagged, r.wrong_unit_total)
    );
    println!("PER-DEFECT-CLASS SUCCESS (generated, primary class)");
    println!(
        "  {:<26} {:>6} {:>16} {:>10}",
        "class", "files", "pass (n/N)", "p50 ms"
    );
    for (class, st) in &r.per_class {
        println!(
            "  {:<26} {:>6} {:>16} {:>10.2}",
            class,
            st.files,
            pct(st.pass_gate1, st.files),
            st.p50_ms
        );
    }
    println!("PRE-REPAIR DETECTION BY CLASS");
    for (class, [det, tot]) in &r.detection_by_class {
        println!("  {:<26} {:>16}", class, pct(*det, *tot));
    }
    print_failures(r);
}

fn print_pairs_human(p: &PairsSummary) {
    println!(
        "fettle-bench pairs — {} — {} pairs — p50 total repair {:.2} ms",
        p.manifest, p.pairs_total, p.p50_ms
    );
    println!(
        "  G3 Booleans {}  merge {}  subtract {}  (threshold >=80% each; outputs scored via STL round-trip)",
        gate_mark(p.pairs_total, p.gate3_booleans),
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
    println!(
        "fettle-bench perf — end-to-end STL read+repair+write, jobs=1, 1 warm-up + {} timed reps",
        p.reps
    );
    println!(
        "  {:<6} {:>10} {:>10} {:>6} {:>10} {:>10} {:>15} {:>8} {:>6}",
        "label", "tris", "warmup ms", "reps", "p50 ms", "p95 ms", "min/max ms", "wt", "gate"
    );
    for r in &p.results {
        println!(
            "  {:<6} {:>10} {:>10.1} {:>6} {:>10.1} {:>10.1} {:>15} {:>8} {:>6}",
            r.label,
            r.triangles,
            r.warmup_ms,
            r.reps,
            r.median_ms,
            r.p95_ms,
            format!("{:.1}/{:.1}", r.min_ms, r.max_ms),
            r.strict_watertight_after,
            if r.gate_pass { "PASS" } else { "FAIL" }
        );
    }
    println!(
        "  G2 Perf  ~100k <=5s ({} reps): {} | ~1M <=5s ({} reps): {} | ~5M <=30s ({} reps): {}",
        p.reps,
        if p.gate2_perf_100k { "PASS" } else { "FAIL" },
        p.reps,
        if p.gate2_perf_1m { "PASS" } else { "FAIL" },
        p.reps,
        if p.gate2_perf_5m { "PASS" } else { "FAIL" }
    );
}

// ---------------------------------------------------------------------------
// Single-file report subcommand
// ---------------------------------------------------------------------------

fn print_report_human(report: &RepairReport) {
    for i in &report.issues {
        println!("{}", i.found);
        if let Some(f) = &i.fixed {
            println!("{f}");
        }
    }
    for w in &report.warnings {
        let covered = report.issues.iter().any(|i| {
            (i.category == "wrong_scale" && report.pre.unit_warning.as_deref() == Some(w.as_str()))
                || i.found.contains(w)
                || i.fixed.as_deref().is_some_and(|f| f.contains(w))
        });
        if !covered {
            println!("Warning: {w}");
        }
    }
    let status = report.result.status.as_str();
    let f = report.result.issues_found;
    let x = report.result.issues_fixed;
    let r = report.result.issues_remaining;
    let line = match status {
        "clean" => format!(
            "Result: Already clean — 0 issues found. Checked {} triangles; the model was not changed.",
            report.result.triangles
        ),
        "repaired" => {
            format!("Result: Repaired — {f} found, {x} fixed, {r} remaining. Mesh is watertight.")
        }
        "partially_repaired" => format!(
            "Result: Partially repaired — {f} found, {x} fixed, {r} remaining. Mesh is NOT watertight."
        ),
        "flagged" => "Result: Flagged — 1 wrong unit scale; nothing changed.".to_string(),
        "checked" => {
            format!("Result: Checked — {f} found, 0 fixed, 0 remaining. Mesh is watertight.")
        }
        _ => format!(
            "Result: Could not repair — {f} found, {x} fixed, {r} remaining. Mesh is NOT watertight."
        ),
    };
    println!("{line}");
}

fn run_report(file: &Path, json_out: Option<&str>) -> i32 {
    let rm = match read_mesh_ex(file) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: could not read {}: {e}", file.display());
            return 2;
        }
    };
    if rm.mesh.tris.is_empty() {
        eprintln!(
            "Error: input mesh contains zero triangles; nothing to repair: {}",
            file.display()
        );
        return 2;
    }
    let opts = RepairOptions::default();
    let outcome = repair_with_options(&rm.mesh, &opts);
    let artifact = strict_check_mesh(&outcome.mesh, "report");
    let mut report = outcome.report;
    let display = file.display().to_string();
    reconcile_report(&mut report, &artifact, &display, &rm.warnings);
    print_report_human(&report);
    if let Some(path) = json_out
        && let Err(e) = write_json(path, &report)
    {
        eprintln!("error: {e}");
        return 2;
    }
    let ok = report.result.watertight && report.result.issues_remaining == 0;
    if ok { 0 } else { 1 }
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.is_empty() {
        eprintln!("error: missing command\n\n{}", usage_main());
        std::process::exit(2);
    }
    let cmd = raw[0].clone();
    if cmd == "--help" || cmd == "-h" || cmd == "help" {
        println!("{}", usage_main());
        std::process::exit(0);
    }
    if !matches!(cmd.as_str(), "repair" | "pairs" | "perf" | "all" | "report") {
        eprintln!("error: unknown subcommand '{cmd}'\n\n{}", usage_main());
        std::process::exit(2);
    }
    if raw[1..].iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage_sub(&cmd));
        std::process::exit(0);
    }

    if cmd == "report" {
        let mut file: Option<String> = None;
        let mut json_out: Option<String> = None;
        let mut i = 1;
        while i < raw.len() {
            match raw[i].as_str() {
                "--json" => {
                    i += 1;
                    match raw.get(i) {
                        Some(v) => json_out = Some(v.clone()),
                        None => {
                            eprintln!("error: --json needs a value");
                            std::process::exit(2);
                        }
                    }
                }
                other if other.starts_with('-') => {
                    eprintln!("error: unknown argument for report: {other}");
                    std::process::exit(2);
                }
                other => {
                    if file.is_none() {
                        file = Some(other.to_string());
                    } else {
                        eprintln!("error: report takes exactly one file path");
                        std::process::exit(2);
                    }
                }
            }
            i += 1;
        }
        let Some(file) = file else {
            eprintln!("error: report needs a file path\n\n{}", usage_sub("report"));
            std::process::exit(2);
        };
        let code = run_report(Path::new(&file), json_out.as_deref());
        std::process::exit(code);
    }

    let args = match parse_args(&raw[1..]) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\n\n{}", usage_sub(&cmd));
            std::process::exit(2);
        }
    };
    let environment = Environment {
        os: std::env::consts::OS.into(),
        os_pretty: os_pretty(),
        kernel: kernel_release(),
        arch: std::env::consts::ARCH.into(),
        cpu_model: cpu_model(),
        ram_total_gb: ram_total_gb(),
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
                eprintln!(
                    "error: repair needs --corpus <dir>\n\n{}",
                    usage_sub("repair")
                );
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
                        "fettle-bench repair — corpus {} — {} — commit {} — {} files",
                        s.corpus, report.timestamp_utc, report.commit, s.total_files
                    );
                    println!(
                        "VERDICT: {} — scope: G1 repair + G4 honesty (G2 perf, G3 booleans not run by this subcommand)",
                        if s.all_measured_gates_pass {
                            "PASS"
                        } else {
                            "FAIL"
                        }
                    );
                    print_repair_body(&s);
                    print_latency(&s, None);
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
            let reps = args.reps.unwrap_or(DEFAULT_REPS).max(1);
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
                eprintln!("error: all needs --corpus <dir>\n\n{}", usage_sub("all"));
                std::process::exit(2);
            };
            let reps = args.reps.unwrap_or(DEFAULT_REPS).max(1);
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
                "  G1 Repair watertight       {}  {}   threshold >=90%  (generated defect cases only)",
                gate_mark(repair.g1_generated_total, repair.gate1_repair),
                pct(repair.g1_generated_pass, repair.g1_generated_total)
            );
            println!(
                "     volume error <=1%       {}  {}   ground-truth cases",
                gate_mark(repair.g1_volume_checked, repair.gate1_volume),
                pct(repair.g1_volume_within_1pct, repair.g1_volume_checked)
            );
            println!(
                "     real Thingi10K models   INFO  {}   (report separately; NOT part of G1)",
                pct(repair.real_pass, repair.real_total)
            );
            if let Some(p) = &perf {
                for r in &p.results {
                    if r.label == "1M" || r.label == "5M" {
                        println!(
                            "  G2 Perf p50 @ {} tris     {}  {:.1} ms ({} tris; {} reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= {:.0} ms",
                            r.label,
                            if r.gate_pass { "PASS" } else { "FAIL" },
                            r.median_ms,
                            r.triangles,
                            r.reps,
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
                    gate_mark(p.pairs_total, p.gate3_booleans),
                    pct(p.merge_pass, p.pairs_total),
                    pct(p.subtract_pass, p.pairs_total)
                );
            } else {
                println!("  G3 Booleans                NOT RUN (no pairs manifest)");
            }
            println!(
                "  G4 Honesty                 {}  controls unchanged {} ({}), detected {} ({}), wrong scale flagged {} ({})",
                if repair.gate4_honesty { "PASS" } else { "FAIL" },
                pct(repair.controls_unchanged, repair.controls_total),
                gate_mark(repair.controls_total, repair.gate4_controls),
                pct(repair.detection_detected, repair.detection_total),
                gate_mark(repair.detection_total, repair.gate4_detection),
                pct(repair.wrong_unit_flagged, repair.wrong_unit_total),
                gate_mark(repair.wrong_unit_total, repair.gate4_wrong_unit)
            );
            println!();
            print_repair_body(&repair);
            print_latency(&repair, perf.as_ref());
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
        _ => unreachable!(),
    }
    std::process::exit(exit);
}
