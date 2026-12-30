// SPDX-License-Identifier: MIT
//! `fettle` — headless Phase 1 CLI: repair, combine (merge/subtract/intersect),
//! convert. Human output follows docs/phase0/ux.md + docs/phase1/ux.md;
//! `--json` writes `fettle.repair-report/1` / `fettle.convert-report/1`.

use fettle_geom::{
    DiagnoseOptions, Diagnostics, Mesh, diagnose_welded, diagnose_with, strict_watertight,
};
use fettle_io::{Format, IoError, IoNote, ReadMesh, read_mesh_ex, write_mesh_colored};
use fettle_ops::OpReason;
use fettle_repair::{
    DeepRepairOptions, RepairOptions, RepairReport, ReportIssue, ReportNote,
    deep_repair_with_options, repair_with_options, simplify,
};
use serde_json::json;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn usage_main() -> String {
    format!(
        r#"fettle {VERSION} — Repair. Reshape. Print.

USAGE:
fettle repair <in> [-o <out>] [--json <path>] [--thickness <mm>] [--simplify <ratio|target>] [--simplify-algorithm auto|tolerance|meshopt] [--deep [--max-rounds N] [--max-time S]]
fettle combine <a> <b> --op merge|subtract|intersect -o <out> [--json <path>]
fettle convert <in> -o <out> [--json <path>]
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
fettle --help | -h | --version
fettle <command> --help | -h | --version

COMMANDS:
repair    Repair a mesh (STL/OBJ/PLY/3MF), report found/fixed issues in plain
language, optionally write the repaired mesh (-o), simplify it, and
warn about thin walls (default threshold 0.8 mm, --thickness).
combine   Repair two meshes and boolean them. --op subtract computes a − b
(the second input is cut out of the first); merge and intersect use
the same a/b order. -o is required.
convert   Convert between STL, OBJ, PLY and 3MF without repairing. Colours are
preserved for 3MF/PLY targets when the source has them.
run       Execute a Fettle script: import, primitives, transforms, snap,
group, n-ary booleans, cut, hollow, simplify, emboss, settle, lithophane,
colour, undo/redo, save/open .fettle, export. Prints one result line per
command; the script is the command log.

OPTIONS:
-o <out>          Output file for repair/combine/convert
-o <dir>          Run only: base directory for saved/exported files (default: script folder)
--json <path>     Write machine-readable JSON report to this file
--thickness <mm>  Thin-wall threshold in mm (repair; default 0.8)
--simplify <v>    After repair: decimal in (0,1) = fraction of triangles to
keep; integer >= 1 = target triangle count
--simplify-algorithm <a>  auto (default: tolerance <=50k tris, meshopt above),
tolerance (legacy fallback), or meshopt (force)
--deep            Iterative deep repair for blocking issues (repair; also
auto-run by combine when the normal pass leaves blocking issues)
--max-rounds <n>  Deep repair round budget (default 5)
--max-time <s>    Deep repair wall-clock budget in seconds (default 600)
--op <op>         merge | subtract | intersect (combine)
--font-dir <dir>  Run only: extra folder to search for bare font file names
--help, -h        Show help (exit 0); also works per subcommand
--version         Print one line `fettle {VERSION}` (exit 0)

EXIT CODES:
0  all measured gates PASS / all script commands succeeded
1  gate FAILS, remaining issues, combine blocked/failed, or a script command failed
2  bad arguments, missing/unreadable files, invalid script, or parse error

Human output goes to stdout; progress ([repair] ..., [run] ...) and warnings
(warning: ...) go to stderr."#
    )
}

fn usage_repair() -> &'static str {
    "fettle repair — repair a mesh and print the plain-language report\n\
\n\
USAGE: fettle repair <in> [-o <out>] [--json <path>] [--thickness <mm>] [--simplify <ratio|target>]\n\
              [--simplify-algorithm auto|tolerance|meshopt] [--deep [--max-rounds N] [--max-time S]]\n\
\n\
Without -o the report is printed and nothing is written. --thickness sets the\n\
thin-wall warning threshold (default 0.8 mm). --simplify runs after repair:\n\
a decimal in (0,1) is the fraction of triangles to keep; an integer >= 1 is the\n\
target triangle count. --simplify-algorithm selects the decimator (auto uses\n\
tolerance at <=50k tris and chunked meshopt + pinch repair above; tolerance is\n\
the legacy fallback; meshopt forces the new path). --deep runs the iterative repair loop (defaults: 5\n\
rounds / 600 s; --max-rounds / --max-time override) and adds a top-level\n\
`deep: {rounds, watertight, elapsed_s, stopped}` object to the JSON report. Exit: 0\n\
clean/repaired, 1 remaining issues/rejected simplify/dropped below watertight,\n\
2 usage/IO/parse error.\n"
}

fn usage_combine() -> String {
    "fettle combine — boolean two meshes (inputs repaired first)\n\
\n\
USAGE: fettle combine <a> <b> --op merge|subtract|intersect -o <out> [--json <path>]\n\
\n\
--op subtract computes a − b: the second input <b> is cut out of the first\n\
input <a>. -o is required. If either input still has issues after repair the\n\
combine is blocked (no output, exit 1); if the boolean produces no valid solid\n\
it fails (no output, exit 1).\n"
        .to_string()
}

fn usage_convert() -> String {
    "fettle convert — convert mesh formats without repairing\n\
\n\
USAGE: fettle convert <in> -o <out> [--json <path>]\n\
\n\
Formats from extension: .stl (binary+ASCII), .obj, .ply (ASCII+binary), .3mf\n\
(geometry + colours). 3MF/PLY target preserves colours when source has them;\n\
dropping colours prints a warning on stderr and exit stays 0.\n"
        .to_string()
}

fn usage_run() -> String {
    "fettle run — execute a Fettle script (headless modeling)\n\nUSAGE: fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]\n\nRelative input paths (import, open, image, font) resolve against the script\nfolder first, then the -o folder when given; absolute paths are used as-is.\nRelative save/export outputs resolve under -o (default: the script folder).\nResult lines print paths as given or resolved-relative (not absolute unless the\nscript gave an absolute path).\n--font-dir adds a folder searched for bare emboss font names.\n--json writes fettle.run-report/1 to that path (cwd-relative).\n\nExit: 0 all commands succeeded, 1 a command failed at runtime,\n2 usage/script validation/IO error (nothing executed).\nSee docs/phase2/ux.md for the full script schema.\n".to_string()
}

fn fail(msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(2);
}

fn fail_usage(msg: &str) -> ! {
    fail(&format!("{msg} Run 'fettle --help' for usage."));
}

fn ext_of(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

fn format_name(f: Format) -> &'static str {
    match f {
        Format::Stl => "STL",
        Format::Obj => "OBJ",
        Format::Ply => "PLY",
        Format::ThreeMf => "3MF",
    }
}

fn format_short(f: Format) -> &'static str {
    match f {
        Format::Stl => "stl",
        Format::Obj => "obj",
        Format::Ply => "ply",
        Format::ThreeMf => "3mf",
    }
}

fn parse_format(path: &str) -> Result<Format, String> {
    match ext_of(path).as_str() {
        "stl" => Ok(Format::Stl),
        "obj" => Ok(Format::Obj),
        "ply" => Ok(Format::Ply),
        "3mf" => Ok(Format::ThreeMf),
        ext => Err(format!(
            "cannot read {path}: unsupported format '.{ext}'. Fettle reads STL, OBJ, PLY, and 3MF."
        )),
    }
}

fn parse_output_format(path: &str) -> Result<Format, String> {
    match ext_of(path).as_str() {
        "stl" => Ok(Format::Stl),
        "obj" => Ok(Format::Obj),
        "ply" => Ok(Format::Ply),
        "3mf" => Ok(Format::ThreeMf),
        ext => Err(format!(
            "cannot write {path}: unsupported format '.{ext}'. Fettle writes STL, OBJ, PLY, and 3MF."
        )),
    }
}

fn io_kind_sentence(e: &std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::NotFound => "no such file or directory",
        std::io::ErrorKind::PermissionDenied => "permission denied",
        std::io::ErrorKind::AlreadyExists => "the destination already exists",
        std::io::ErrorKind::InvalidInput => "the path is not valid",
        _ => "the file could not be accessed",
    }
}

fn map_read_error(path: &str, fmt: Format, e: IoError) -> String {
    match e {
        IoError::Io(ioe) => match ioe.kind() {
            std::io::ErrorKind::NotFound => {
                format!("cannot read {path}: no such file. Check the path and try again.")
            }
            std::io::ErrorKind::PermissionDenied => {
                format!(
                    "cannot read {path}: permission denied. Check that you can read the file and try again."
                )
            }
            _ => format!(
                "cannot read {path}: {}. Check the path and try again.",
                io_kind_sentence(&ioe)
            ),
        },
        IoError::Unsupported(s) => {
            format!(
                "cannot read {path}: unsupported format ({s}). Fettle reads STL, OBJ, PLY, and 3MF."
            )
        }
        IoError::Parse(msg) => {
            if msg.contains("unsafe path") {
                format!("cannot read {path}: {msg}.")
            } else if msg.contains("exceeds")
                || msg.contains("zip has ")
                || msg.contains("total uncompressed")
                || msg.contains("size limit")
            {
                format!(
                    "cannot read {path}: the archive expands beyond the safety limit ({msg}) and was rejected. Re-export the 3MF without embedded slicer data."
                )
            } else if msg.contains("no .model part") {
                format!(
                    "cannot read {path}: no 3D model part (3D/3dmodel.model) was found in the archive. Re-export it as a 3MF with geometry."
                )
            } else if msg.contains("3MF XML") || msg.contains("model XML") {
                format!(
                    "cannot read {path}: the model XML is malformed or truncated. The archive is corrupt; re-export it."
                )
            } else if msg.contains("3MF") || msg.contains("zip") {
                format!(
                    "cannot read {path}: the file is not a valid 3MF (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool."
                )
            } else {
                format!(
                    "cannot read {path}: the file is not a valid {} (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.",
                    format_name(fmt)
                )
            }
        }
    }
}

fn read_input(path: &str) -> Result<ReadMesh, String> {
    let fmt = parse_format(path)?;
    match read_mesh_ex(Path::new(path)) {
        Ok(rm) => Ok(rm),
        Err(e) => Err(map_read_error(path, fmt, e)),
    }
}

fn write_output(path: &str, mesh: &Mesh, colors: Option<&[[u8; 4]]>) -> Result<(), String> {
    parse_output_format(path)?;
    match write_mesh_colored(Path::new(path), mesh, colors) {
        Ok(()) => Ok(()),
        Err(IoError::Io(ioe)) => match ioe.kind() {
            std::io::ErrorKind::PermissionDenied => Err(format!(
                "cannot write {path}: permission denied. Choose a writable path with -o <out>."
            )),
            std::io::ErrorKind::NotFound => Err(format!(
                "cannot write {path}: the folder does not exist. Create it or choose another -o <out>."
            )),
            std::io::ErrorKind::IsADirectory => Err(format!(
                "cannot write {path}: that path is a folder. Choose a file path with -o <out>."
            )),
            _ => Err(format!(
                "cannot write {path}: {}. Choose another -o <out>.",
                io_kind_sentence(&ioe)
            )),
        },
        Err(_) => Err(format!(
            "cannot write {path}: the output could not be written. Choose another -o <out>."
        )),
    }
}

// ---------------------------------------------------------------------------
// Artifact checks + report reconciliation
// ---------------------------------------------------------------------------

struct Artifact {
    diag: Diagnostics,
    strict: bool,
    /// Distinct faces involved in inconsistent winding / inverted shells in
    /// the re-read exported artifact (D11 face unit for `flipped_normals`).
    unoriented_faces: usize,
    error: Option<String>,
}

/// D5-style artifact check: serialize to binary STL and re-read in memory.
fn artifact_from_mesh_with(mesh: &Mesh, diag_opts: &DiagnoseOptions) -> Artifact {
    let bytes = fettle_io::stl::write_binary(mesh);
    match fettle_io::stl::read_ex(&bytes) {
        Ok((m, _)) => {
            let diag = diagnose_with(&m, diag_opts);
            let unoriented_faces = fettle_repair::count_unoriented_faces(&m, &diag);
            Artifact {
                strict: strict_watertight(&diag),
                diag,
                unoriented_faces,
                error: None,
            }
        }
        Err(e) => Artifact {
            diag: Diagnostics::default(),
            strict: false,
            unoriented_faces: 0,
            error: Some(format!("exported STL could not be re-read: {e}")),
        },
    }
}

fn artifact_from_file(path: &str) -> Result<Artifact, String> {
    artifact_from_file_with(path, &DiagnoseOptions::default())
}

fn artifact_from_file_with(path: &str, diag_opts: &DiagnoseOptions) -> Result<Artifact, String> {
    let rm = read_input(path)?;
    let diag = diagnose_with(&rm.mesh, diag_opts);
    let unoriented_faces = fettle_repair::count_unoriented_faces(&rm.mesh, &diag);
    Ok(Artifact {
        strict: strict_watertight(&diag),
        diag,
        unoriented_faces,
        error: None,
    })
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn artifact_issue(a: &Artifact) -> Option<ReportIssue> {
    let d = &a.diag;
    let (category, severity, count, found, fixed): (&str, &str, usize, String, String) = if d
        .non_manifold_vertices
        > 0
    {
        (
            "nonmanifold_vertices",
            "blocking",
            d.non_manifold_vertices,
            format!(
                "Found {} (blocking) — two surface sheets touch at one vertex (bowtie) in the exported mesh.",
                plural(
                    d.non_manifold_vertices,
                    "non-manifold vertex",
                    "non-manifold vertices"
                )
            ),
            format!(
                "Could not fix: {} (blocking) — the defect remains in the exported mesh. Still the mesh is not watertight. Try: inspect bowtie vertex fans and re-export.",
                plural(
                    d.non_manifold_vertices,
                    "non-manifold vertex",
                    "non-manifold vertices"
                )
            ),
        )
    } else if d.non_manifold_edges > 0 {
        (
            "nonmanifold_edges",
            "blocking",
            d.non_manifold_edges,
            format!(
                "Found {} (blocking) — more than two faces meet at the same edge in the exported mesh.",
                plural(
                    d.non_manifold_edges,
                    "non-manifold edge",
                    "non-manifold edges"
                )
            ),
            format!(
                "Could not fix: {} (blocking) — the defect remains in the exported mesh. Still the mesh is not watertight. Try: resolve 3+-face edges before hole fill and re-export.",
                plural(
                    d.non_manifold_edges,
                    "non-manifold edge",
                    "non-manifold edges"
                )
            ),
        )
    } else if d.boundary_edges > 0 {
        (
            "open_holes",
            "blocking",
            d.boundary_edges,
            format!(
                "Found {} in the exported mesh (blocking) — the mesh is not closed.",
                plural(d.boundary_edges, "boundary edge", "boundary edges")
            ),
            format!(
                "Could not fix: open holes (blocking) — {} remain in the exported mesh. Still the mesh is not watertight. Try: inspect remaining boundary loops for self-intersection or pinched rings.",
                plural(d.boundary_edges, "boundary edge", "boundary edges")
            ),
        )
    } else if d.inconsistent_edges > 0 || d.inverted_shells > 0 {
        let faces = a.unoriented_faces.max(1);
        (
            "flipped_normals",
            "blocking",
            faces,
            format!(
                "Found {} (blocking) — faces point in conflicting directions in the exported mesh.",
                plural(faces, "flipped face", "flipped faces")
            ),
            format!(
                "Could not fix: {} (blocking) — {} conflicting edge(s) and {} inside-out shell(s) remain in the exported mesh. Try: inspect orientation propagation and re-export.",
                plural(faces, "flipped face", "flipped faces"),
                d.inconsistent_edges,
                d.inverted_shells
            ),
        )
    } else if d.degenerate_triangles > 0 {
        (
            "degenerate_triangles",
            "info",
            d.degenerate_triangles,
            format!(
                "Found {} (info) — zero-area or collapsed faces in the exported mesh.",
                plural(
                    d.degenerate_triangles,
                    "degenerate triangle",
                    "degenerate triangles"
                )
            ),
            format!(
                "Could not fix: {} (info) — still present in the exported mesh. Try: inspect coordinate precision and repeated vertices.",
                plural(
                    d.degenerate_triangles,
                    "degenerate triangle",
                    "degenerate triangles"
                )
            ),
        )
    } else if let Some(e) = &a.error {
        (
            "open_holes",
            "blocking",
            1,
            "Found 1 exported-mesh read error (blocking) — the exported mesh could not be re-read."
                .to_string(),
            format!(
                "Could not fix: exported-mesh read error (blocking) — {e}. Try: check the output format writer."
            ),
        )
    } else if d.volume <= 0.0 {
        (
            "flipped_normals",
            "blocking",
            1,
            "Found 1 flipped face (blocking) — the exported mesh has non-positive signed volume.".to_string(),
            "Could not fix: 1 flipped face (blocking) — the exported mesh is inside-out or empty. Try: check shell orientation.".to_string(),
        )
    } else {
        return None;
    };
    Some(ReportIssue {
        category: category.to_string(),
        severity: severity.to_string(),
        count,
        outcome: "unfixed".to_string(),
        found,
        fixed: Some(fixed),
        detail: Default::default(),
    })
}

fn recompute_status(report: &mut RepairReport, strict: bool) {
    report.result.watertight = strict;
    let fixed = report
        .issues
        .iter()
        .filter(|i| i.outcome == "fixed")
        .count();
    let remaining = report
        .issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .count();
    let flagged = report
        .issues
        .iter()
        .filter(|i| i.outcome == "flagged")
        .count();
    // D9: advisory `unchanged` entries are warnings, excluded from issue counts.
    let warnings = report
        .issues
        .iter()
        .filter(|i| i.outcome == "unchanged")
        .count();
    let found = fixed + remaining + flagged;
    report.result.issues_fixed = fixed;
    report.result.issues_remaining = remaining;
    report.result.warnings = warnings;
    report.result.issues_found = found;
    let partial_progress = report.issues.iter().any(|i| i.outcome == "partial");
    let progressed = fixed > 0 || partial_progress;
    let status = if remaining > 0 {
        if progressed {
            "partially_repaired"
        } else {
            "could_not_repair"
        }
    } else if strict {
        if fixed > 0 {
            "repaired"
        } else if flagged > 0 {
            "flagged"
        } else if found == 0 && warnings == 0 {
            "clean"
        } else {
            "checked"
        }
    } else if progressed {
        "partially_repaired"
    } else {
        "could_not_repair"
    };
    report.result.status = status.to_string();
    report.verdict = status.to_string();
}

fn reconcile_report(
    report: &mut RepairReport,
    artifact: &Artifact,
    read_warnings: &[String],
    notes: &[IoNote],
    input_path: &str,
    command: &str,
) {
    report.file = Some(input_path.to_string());
    report.command = Some(command.to_string());
    for n in notes {
        let note = ReportNote {
            code: n.code.clone(),
            level: n.level.clone(),
            message: n.message.clone(),
        };
        if !report
            .notes
            .iter()
            .any(|e| e.code == note.code && e.message == note.message)
        {
            report.notes.push(note);
        }
    }
    if !read_warnings.is_empty() {
        report.pre.warnings = read_warnings.to_vec();
        for w in read_warnings {
            if !report.warnings.contains(w) {
                report.warnings.push(w.clone());
            }
        }
    }
    // Strict-watertight failure in the exported artifact.
    if !artifact.strict
        && let Some(issue) = artifact_issue(artifact)
        && !report.issues.iter().any(|i| {
            i.category == issue.category && (i.outcome == "unfixed" || i.outcome == "partial")
        })
    {
        report.issues.push(issue);
    }
    // Self-intersection re-check after export (D5/Phase 1 carry-over, now
    // Branch A/D-F13-9: the exported STL is the authoritative post state, and
    // its pair count must be reflected in the issue copy/detail and counts).
    if artifact.diag.self_intersections_checked {
        let post_pairs = artifact.diag.self_intersections;
        let pre_pairs = if report.pre.self_intersections_checked {
            report.pre.self_intersections
        } else {
            report
                .issues
                .iter()
                .find(|i| i.category == "self_intersections")
                .and_then(|i| i.detail.get("found_pairs"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize
        };
        let existing = report
            .issues
            .iter()
            .position(|i| i.category == "self_intersections");
        if post_pairs > 0 {
            let found = pre_pairs;
            let found_phrase = plural(found, "self-intersection", "self-intersections");
            let fixed_msg = fettle_repair::self_intersection_residual_sentence(found, post_pairs);
            let mut detail = std::collections::BTreeMap::new();
            detail.insert("intersecting_pairs".to_string(), json!(post_pairs));
            if found != post_pairs {
                detail.insert("found_pairs".to_string(), json!(found));
            }
            if let Some(idx) = existing {
                let issue = &mut report.issues[idx];
                if issue.outcome == "fixed" {
                    issue.outcome = "unfixed".to_string();
                }
                if post_pairs < found {
                    issue.outcome = "partial".to_string();
                }
                issue.count = post_pairs;
                issue.fixed = Some(fixed_msg);
                issue.detail = detail;
            } else {
                report.issues.push(ReportIssue {
                    category: "self_intersections".to_string(),
                    severity: "blocking".to_string(),
                    count: post_pairs,
                    outcome: "unfixed".to_string(),
                    found: format!(
                        "Found {} (blocking) — faces pass through each other.",
                        found_phrase
                    ),
                    fixed: Some(fixed_msg),
                    detail,
                });
            }
        } else if let Some(idx) = existing {
            let issue = &mut report.issues[idx];
            if issue.outcome == "partial" || issue.outcome == "unfixed" {
                let found = pre_pairs.max(issue.count);
                issue.outcome = "fixed".to_string();
                issue.count = 0;
                issue.fixed = Some("Fixed: self-intersections resolved.".to_string());
                issue
                    .detail
                    .insert("intersecting_pairs".to_string(), json!(0));
                if found > 0 {
                    issue.detail.insert("found_pairs".to_string(), json!(found));
                }
            }
        }
    }
    report.result.triangles = artifact.diag.triangles;
    report.result.volume_mm3 = artifact.diag.volume;
    // P1-D honesty: post diagnostics must describe the re-read exported
    // artifact, not the in-memory mesh (e.g. residual self-intersections).
    report.post = artifact.diag.clone();
    report.triangles_after = artifact.diag.triangles;
    report.volume_after = artifact.diag.volume;
    recompute_status(report, artifact.strict);
}

// ---------------------------------------------------------------------------
// Human report rendering
// ---------------------------------------------------------------------------

fn fmt_int(v: usize) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn fmt_vol(v: f64) -> String {
    let s = format!("{v:.1}");
    let (int_part, frac) = s.split_once('.').unwrap_or((&s, "0"));
    let neg = int_part.starts_with('-');
    let digits = int_part.trim_start_matches('-');
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let rev: String = out.chars().rev().collect();
    format!("{}{}.{}", if neg { "-" } else { "" }, rev, frac)
}

fn warnings_phrase(n: usize) -> String {
    format!("{n} {}", if n == 1 { "warning" } else { "warnings" })
}

fn status_sentence(report: &RepairReport) -> String {
    format!(
        "Result: {}",
        fettle_repair::report_result_sentence(report, report.result.watertight)
    )
}

fn simplify_suffix(report: &RepairReport) -> String {
    let Some(s) = &report.result.simplify else {
        return String::new();
    };
    if s.get("applied").and_then(|v| v.as_bool()) == Some(true) {
        let before = s
            .get("before_triangles")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let after = s
            .get("after_triangles")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let pct = s
            .get("reduction_pct")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let vol = s
            .get("volume_change_pct")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        format!(
            " Reduced: {} → {} triangles (−{:.1}%) — volume change {:.1}%.",
            fmt_int(before as usize),
            fmt_int(after as usize),
            pct,
            vol
        )
    } else {
        String::new()
    }
}

fn print_issue_block(report: &RepairReport) {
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
}

fn short_status(report: &RepairReport) -> String {
    let f = report.result.issues_found;
    let x = report.result.issues_fixed;
    let r = report.result.issues_remaining;
    let w = report.result.warnings;
    match report.result.status.as_str() {
        "clean" => "Already clean — 0 issues found.".to_string(),
        "repaired" => format!("Repaired — {f} found, {x} fixed, {r} remaining."),
        "partially_repaired" => {
            format!("Partially repaired — {f} found, {x} fixed, {r} remaining.")
        }
        "flagged" => "Flagged — 1 wrong unit scale; nothing changed.".to_string(),
        "checked" => format!("Checked — {}, 0 issues to fix.", warnings_phrase(w)),
        _ => format!("Could not repair — {f} found, {x} fixed, {r} remaining."),
    }
}

fn category_label(cat: &str) -> &'static str {
    match cat {
        "open_holes" => "open holes",
        "flipped_normals" => "flipped normals",
        "duplicate_shells" => "duplicate shells",
        "self_intersections" => "self-intersections",
        "degenerate_triangles" => "degenerate triangles",
        "nonmanifold_edges" => "non-manifold edges",
        "nonmanifold_vertices" => "non-manifold vertices",
        "disconnected_pieces" => "disconnected pieces",
        "loose_vertices" => "loose vertices",
        "wrong_scale" => "wrong unit scale",
        "thin_walls" => "thin walls",
        _ => "issues",
    }
}
// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn cmd_repair(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage_repair());
        return 0;
    }
    if args.iter().any(|a| a == "--version") {
        println!("fettle {VERSION}");
        return 0;
    }
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut thickness: f64 = 0.8;
    let mut simplify_arg: Option<String> = None;
    let mut simplify_algorithm = simplify::SimplifyAlgorithm::Auto;
    let mut simplify_algorithm_set = false;
    let mut deep = false;
    let mut max_rounds: usize = 5;
    let mut max_time_s: f64 = 600.0;
    let mut max_rounds_set = false;
    let mut max_time_set = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                match args.get(i) {
                    Some(v) => output = Some(v.clone()),
                    None => fail_usage("option '-o' needs a value."),
                }
            }
            "--json" => {
                i += 1;
                match args.get(i) {
                    Some(v) => json_out = Some(v.clone()),
                    None => fail_usage("option '--json' needs a value."),
                }
            }
            "--thickness" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    fail_usage("option '--thickness' needs a value.");
                };
                match v.parse::<f64>() {
                    Ok(x) if x.is_finite() && x > 0.0 => thickness = x,
                    _ => fail_usage(&format!(
                        "invalid --thickness value '{v}'. Use a positive number in mm."
                    )),
                }
            }
            "--simplify" => {
                i += 1;
                match args.get(i) {
                    Some(v) => simplify_arg = Some(v.clone()),
                    None => fail_usage("option '--simplify' needs a value."),
                }
            }
            "--simplify-algorithm" => {
                i += 1;
                match args.get(i) {
                    Some(v) => {
                        simplify_algorithm_set = true;
                        simplify_algorithm = match v.to_ascii_lowercase().as_str() {
                            "auto" => simplify::SimplifyAlgorithm::Auto,
                            "tolerance" => simplify::SimplifyAlgorithm::Tolerance,
                            "meshopt" => simplify::SimplifyAlgorithm::Meshopt,
                            other => fail_usage(&format!(
                                "invalid --simplify-algorithm value '{other}'. Use auto, tolerance, or meshopt."
                            )),
                        };
                    }
                    None => fail_usage("option '--simplify-algorithm' needs a value."),
                }
            }
            "--deep" => deep = true,
            "--max-rounds" => {
                i += 1;
                match args.get(i) {
                    Some(v) => match v.parse::<usize>() {
                        Ok(n) if n >= 1 => {
                            max_rounds = n;
                            max_rounds_set = true;
                        }
                        _ => fail_usage(&format!(
                            "invalid --max-rounds value '{v}'. Use an integer >= 1."
                        )),
                    },
                    None => fail_usage("option '--max-rounds' needs a value."),
                }
            }
            "--max-time" => {
                i += 1;
                match args.get(i) {
                    Some(v) => match v.parse::<f64>() {
                        Ok(x) if x.is_finite() && x > 0.0 => {
                            max_time_s = x;
                            max_time_set = true;
                        }
                        _ => fail_usage(&format!(
                            "invalid --max-time value '{v}'. Use a positive number of seconds."
                        )),
                    },
                    None => fail_usage("option '--max-time' needs a value."),
                }
            }
            other if other.starts_with('-') => {
                fail_usage(&format!("unknown option '{other}'."));
            }
            other => {
                if input.is_none() {
                    input = Some(other.to_string());
                } else {
                    fail_usage("repair takes exactly one input file.");
                }
            }
        }
        i += 1;
    }
    let Some(input_path) = input else {
        eprintln!("error: repair needs an input file.\n\n{}", usage_repair());
        std::process::exit(2);
    };
    if (max_rounds_set || max_time_set) && !deep {
        fail_usage("--max-rounds/--max-time require --deep.");
    }
    // Validate output format early (nothing written on error).
    if let Some(out) = &output
        && let Err(e) = parse_output_format(out)
    {
        fail(&e);
    }
    // Parse --simplify spec: decimal (0,1) = ratio, integer >= 1 = target.
    enum SimplifySpec {
        Ratio(f64),
        Target(usize),
    }
    let simplify_spec = match simplify_arg.as_deref() {
        None => None,
        Some(v) => {
            if v.contains('.') {
                match v.parse::<f64>() {
                    Ok(r) if r.is_finite() && r > 0.0 && r < 1.0 => Some(SimplifySpec::Ratio(r)),
                    _ => fail_usage(&format!(
                        "invalid --simplify value '{v}'. Use a decimal in (0,1) (keep fraction) or an integer >= 1 (target triangles)."
                    )),
                }
            } else {
                match v.parse::<usize>() {
                    Ok(t) if t >= 1 => Some(SimplifySpec::Target(t)),
                    _ => fail_usage(&format!(
                        "invalid --simplify value '{v}'. Use a decimal in (0,1) (keep fraction) or an integer >= 1 (target triangles)."
                    )),
                }
            }
        }
    };
    if simplify_algorithm_set && simplify_spec.is_none() {
        fail_usage("--simplify-algorithm requires --simplify.");
    }
    let command = std::env::args().collect::<Vec<_>>().join(" ");
    eprintln!("[repair] reading {input_path}");
    let rm = match read_input(&input_path) {
        Ok(r) => r,
        Err(e) => fail(&e),
    };
    if rm.mesh.tris.is_empty() {
        fail(&format!(
            "cannot repair {input_path}: the mesh has 0 triangles. Check that you exported the model and not only the build plate."
        ));
    }
    for w in &rm.warnings {
        eprintln!("warning: {w}");
    }
    let n_in = rm.mesh.tris.len();
    eprintln!("[repair] repairing {n_in} triangles");
    let opts = RepairOptions {
        wall_thickness_mm: Some(thickness),
        ..RepairOptions::default()
    };
    let diag_opts = fettle_repair::repair_diagnose_options(&opts);
    let (mut report, mut final_mesh) = if deep {
        let deep_opts = DeepRepairOptions {
            max_rounds,
            max_time_s,
        };
        eprintln!("[repair] deep repair (max {max_rounds} rounds, {max_time_s:.0} s)");
        let mut progress = |phase: &str, _round: usize, done: usize, total: usize| {
            if phase == "repair" {
                eprintln!("[repair] deep round {done}/{total}");
            }
        };
        let out = deep_repair_with_options(&rm.mesh, &opts, &deep_opts, &mut progress);
        eprintln!(
            "[repair] deep repair finished: {} round(s), {:.1} s, watertight={}",
            out.deep.rounds, out.deep.elapsed_s, out.deep.watertight
        );
        (out.outcome.report, out.outcome.mesh)
    } else {
        let outcome = repair_with_options(&rm.mesh, &opts);
        (outcome.report, outcome.mesh)
    };
    let mut exit = 0i32;
    let mut simplify_fail_line: Option<String> = None;

    if let Some(spec) = &simplify_spec {
        if report.result.issues_remaining > 0 || !report.result.watertight {
            let reason = "the mesh still has remaining issues";
            simplify_fail_line = Some(format!("Simplification skipped: {reason}."));
            report.result.simplify = Some(json!({
                "requested": true,
                "applied": false,
                "reason": reason,
            }));
            exit = 1;
        } else {
            let cancel = std::sync::atomic::AtomicBool::new(false);
            let no_progress = |_: f64| {};
            let res = match spec {
                SimplifySpec::Ratio(r) => simplify::simplify_ratio_with_algorithm(
                    &final_mesh,
                    *r,
                    simplify_algorithm,
                    &no_progress,
                    &cancel,
                ),
                SimplifySpec::Target(t) => simplify::simplify_to_target_with_algorithm(
                    &final_mesh,
                    *t,
                    simplify_algorithm,
                    &no_progress,
                    &cancel,
                ),
            };
            match res {
                Ok(s) => {
                    final_mesh = s.mesh;
                    report.result.simplify = Some(json!({
                        "requested": true,
                        "applied": true,
                        "before_triangles": s.before_triangles,
                        "after_triangles": s.after_triangles,
                        "reduction_pct": (s.reduction_pct * 10.0).round() / 10.0,
                        "volume_change_pct": (s.volume_change_pct * 100.0).round() / 100.0,
                    }));
                }
                Err(reason) => {
                    simplify_fail_line = Some(
                        if reason.contains("the simplified mesh was not watertight")
                            || reason.contains("mesh is not watertight — run repair first")
                        {
                            format!("Could not simplify: {reason}.")
                        } else {
                            format!(
                                "Could not simplify: {reason}; kept the repaired mesh ({} triangles).",
                                final_mesh.tris.len()
                            )
                        },
                    );
                    report.result.simplify = Some(json!({
                        "requested": true,
                        "applied": false,
                        "reason": reason,
                    }));
                    exit = 1;
                }
            }
        }
    }

    // Write output if requested, then score the written artifact.
    let artifact = if let Some(out) = &output {
        eprintln!("[repair] writing {out}");
        if let Err(e) = write_output(out, &final_mesh, None) {
            fail(&e);
        }
        match artifact_from_file_with(out, &diag_opts) {
            Ok(a) => a,
            Err(e) => {
                let _ = std::fs::remove_file(out);
                fail(&e);
            }
        }
    } else {
        artifact_from_mesh_with(&final_mesh, &diag_opts)
    };
    reconcile_report(
        &mut report,
        &artifact,
        &rm.warnings,
        &rm.notes,
        &input_path,
        &command,
    );
    if let Some(d) = &mut report.deep {
        d.watertight = artifact.strict;
    }
    if !artifact.strict && report.result.issues_remaining == 0 {
        // Safety net: never print success while the exported artifact fails.
        exit = 1;
    }
    if report.result.issues_remaining > 0 {
        exit = 1;
    }

    // Human output.
    for note in &rm.notes {
        println!("{}", note.message);
    }
    print_issue_block(&report);
    let mut result_line = status_sentence(&report);
    result_line.push_str(&simplify_suffix(&report));
    if !artifact.strict && report.result.status.as_str() != "clean" {
        // status_sentence already says NOT watertight for partial/unfixed; if
        // status is checked/repaired but artifact failed, mark it explicitly.
        if !result_line.contains("NOT watertight") && !report.result.watertight {
            result_line.push_str(" Mesh is NOT watertight.");
        }
    }
    println!("{result_line}");
    if let Some(line) = &simplify_fail_line {
        println!("{line}");
    }
    if output.is_none() {
        println!("Output: not written (pass -o <out> to save the repaired mesh).");
    }
    if let Some(path) = &json_out
        && let Err(e) = write_json_file(path, &report)
    {
        fail(&e);
    }
    exit
}

fn write_json_file(path: &str, value: &impl serde::Serialize) -> Result<(), String> {
    let s =
        serde_json::to_string_pretty(value).map_err(|e| format!("cannot serialize JSON: {e}"))?;
    std::fs::write(path, s).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => format!(
            "cannot write {path}: permission denied. Choose a writable path with --json <path>."
        ),
        std::io::ErrorKind::NotFound => format!(
            "cannot write {path}: the folder does not exist. Create it or choose another --json <path>."
        ),
        _ => format!(
            "cannot write {path}: {}. Choose another --json <path>.",
            io_kind_sentence(&e)
        ),
    })
}

fn cmd_combine(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage_combine());
        return 0;
    }
    if args.iter().any(|a| a == "--version") {
        println!("fettle {VERSION}");
        return 0;
    }
    let mut files: Vec<String> = Vec::new();
    let mut output: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut op: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                match args.get(i) {
                    Some(v) => output = Some(v.clone()),
                    None => fail_usage("option '-o' needs a value."),
                }
            }
            "--json" => {
                i += 1;
                match args.get(i) {
                    Some(v) => json_out = Some(v.clone()),
                    None => fail_usage("option '--json' needs a value."),
                }
            }
            "--op" => {
                i += 1;
                match args.get(i) {
                    Some(v) => {
                        if !matches!(v.as_str(), "merge" | "subtract" | "intersect") {
                            fail_usage(&format!(
                                "invalid --op value '{v}'. Use merge, subtract, or intersect."
                            ));
                        }
                        op = Some(v.clone());
                    }
                    None => fail_usage("option '--op' needs a value."),
                }
            }
            other if other.starts_with('-') => fail_usage(&format!("unknown option '{other}'.")),
            other => files.push(other.to_string()),
        }
        i += 1;
    }
    if files.len() != 2 {
        eprintln!(
            "error: combine needs exactly two input files (<a> <b>).\n\n{}",
            usage_combine()
        );
        std::process::exit(2);
    }
    let Some(op) = op else {
        fail_usage("combine needs --op merge|subtract|intersect.");
    };
    let Some(out_path) = output else {
        fail_usage("combine needs -o <out>.");
    };
    if let Err(e) = parse_output_format(&out_path) {
        fail(&e);
    }
    let (a_path, b_path) = (files[0].clone(), files[1].clone());
    let command = std::env::args().collect::<Vec<_>>().join(" ");
    let combine_diag_opts = fettle_repair::repair_diagnose_options(&RepairOptions::default());

    let repair_one = |label: &str, path: &str| -> (Mesh, RepairReport) {
        eprintln!("[combine] {label}: reading {path}");
        let rm = match read_input(path) {
            Ok(r) => r,
            Err(e) => fail(&e),
        };
        if rm.mesh.tris.is_empty() {
            fail(&format!(
                "cannot repair {path}: the mesh has 0 triangles. Check that you exported the model and not only the build plate."
            ));
        }
        for w in &rm.warnings {
            eprintln!("warning: {w}");
        }
        eprintln!(
            "[combine] {label}: repairing {} triangles",
            rm.mesh.tris.len()
        );
        let opts = RepairOptions::default();
        let mut outcome = repair_with_options(&rm.mesh, &opts);
        let mut used_deep = false;
        let normal_blocking = outcome.report.result.issues_remaining > 0
            || !strict_watertight(&diagnose_welded(&outcome.mesh));
        if normal_blocking && !rm.mesh.tris.is_empty() {
            eprintln!("[combine] {label}: normal repair left blocking issues; running deep repair");
            let mut progress = |phase: &str, _round: usize, done: usize, total: usize| {
                if phase == "repair" {
                    eprintln!("[combine] {label}: deep round {done}/{total}");
                }
            };
            let dout = deep_repair_with_options(
                &rm.mesh,
                &opts,
                &DeepRepairOptions::default(),
                &mut progress,
            );
            eprintln!(
                "[combine] {label}: deep repair finished: {} round(s), {:.1} s, watertight={}",
                dout.deep.rounds, dout.deep.elapsed_s, dout.deep.watertight
            );
            outcome = dout.outcome;
            used_deep = true;
        }
        let mut report = outcome.report;
        let artifact = artifact_from_mesh_with(&outcome.mesh, &combine_diag_opts);
        reconcile_report(
            &mut report,
            &artifact,
            &rm.warnings,
            &rm.notes,
            path,
            &command,
        );
        if used_deep {
            if let Some(d) = &mut report.deep {
                d.watertight = artifact.strict;
            }
            let name = Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(path);
            report.notes.push(ReportNote {
                code: "deep_repair".to_string(),
                level: "info".to_string(),
                message: format!("Deep repair was used for {name}."),
            });
        }
        (outcome.mesh, report)
    };
    let (mesh_a, report_a) = repair_one("a", &a_path);
    let (mesh_b, report_b) = repair_one("b", &b_path);

    let blocked = |which: &str, path: &str, report: &RepairReport| -> Option<i32> {
        match fettle_ops::booleans::operand_repair_gate(report) {
            fettle_ops::booleans::OperandGateDecision::Proceed
            | fettle_ops::booleans::OperandGateDecision::ProceedWithInheritedSelfIntersections {
                ..
            } => None,
            fettle_ops::booleans::OperandGateDecision::Block {
                remaining,
                category,
            } => {
                let n = remaining.max(1);
                let issue_word = if n == 1 { "issue" } else { "issues" };
                let label = category.as_deref().map(category_label).unwrap_or("issues");
                println!(
                    "Combine blocked: input {which} ({path}) still has {n} {issue_word} after repair ({label}). No output written."
                );
                for note in report_a
                    .notes
                    .iter()
                    .chain(report_b.notes.iter())
                    .filter(|n| n.code == "deep_repair")
                {
                    println!("{}", note.message);
                }
                Some(1)
            }
        }
    };
    if let Some(code) = blocked("a", &a_path, &report_a) {
        if let Some(path) = &json_out {
            let _ = write_combine_json(
                path,
                &command,
                &out_path,
                &op,
                &a_path,
                &b_path,
                &report_a,
                &report_b,
                None,
                &[],
                None,
            );
        }
        return code;
    }
    if let Some(code) = blocked("b", &b_path, &report_b) {
        if let Some(path) = &json_out {
            let _ = write_combine_json(
                path,
                &command,
                &out_path,
                &op,
                &a_path,
                &b_path,
                &report_a,
                &report_b,
                None,
                &[],
                None,
            );
        }
        return code;
    }

    let (bool_op, bool_kind, op_label) = match op.as_str() {
        "merge" => (
            fettle_kernel::BoolOp::Union,
            fettle_ops::booleans::BoolKind::Merge,
            "Merge",
        ),
        "subtract" => (
            fettle_kernel::BoolOp::Subtract,
            fettle_ops::booleans::BoolKind::Subtract,
            "Subtract",
        ),
        _ => (
            fettle_kernel::BoolOp::Intersect,
            fettle_ops::booleans::BoolKind::Intersect,
            "Intersect",
        ),
    };
    eprintln!("[combine] boolean {op} ({a_path}, {b_path})");
    let combine_error_sentence = |reason: OpReason| -> (&'static str, String) {
        match reason {
            OpReason::OperandNotClosed => (
                "operand_not_closed",
                format!(
                    "{op_label} could not finish: an operand is not a closed solid. Nothing was changed."
                ),
            ),
            OpReason::SelfIntersectingResult => (
                "self_intersecting_result",
                format!(
                    "{op_label} could not finish: the result would self-intersect. Nothing was changed."
                ),
            ),
            OpReason::KernelRejectedGeometry => (
                "kernel_rejected_geometry",
                format!(
                    "{op_label} could not finish: the kernel could not handle this geometry. Nothing was changed."
                ),
            ),
            OpReason::Other => (
                "boolean_failed",
                format!("{op_label} could not finish. Nothing was changed."),
            ),
        }
    };
    let combine_failed = |json_out: &Option<String>, code: &str, sentence: String| -> i32 {
        println!("Combine failed: {sentence}");
        if let Some(path) = json_out {
            let _ = write_combine_json(
                path,
                &command,
                &out_path,
                &op,
                &a_path,
                &b_path,
                &report_a,
                &report_b,
                None,
                &[],
                Some((code, &sentence)),
            );
        }
        1
    };
    let combined = fettle_kernel::boolean_with_volume(&mesh_a, &mesh_b, bool_op);
    let (out_mesh, _kvol) = match combined {
        Ok(v) => v,
        Err(_) => {
            let (code, sentence) = combine_error_sentence(OpReason::KernelRejectedGeometry);
            return combine_failed(&json_out, code, sentence);
        }
    };
    let finished =
        match fettle_ops::booleans::finish_result(out_mesh, bool_kind, &[&mesh_a, &mesh_b]) {
            Ok(v) => v,
            Err(e) => {
                let (code, sentence) = combine_error_sentence(e.reason);
                return combine_failed(&json_out, code, sentence);
            }
        };
    let Some(out_mesh) = finished.mesh else {
        return combine_failed(
            &json_out,
            "boolean_failed",
            format!("{op_label} could not finish. Nothing was changed."),
        );
    };
    let operand_names = [&a_path, &b_path]
        .iter()
        .map(|p| {
            Path::new(p)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(str::to_string)
                .unwrap_or_else(|| (*p).to_string())
        })
        .collect::<Vec<_>>();
    let inherited_note = fettle_ops::booleans::inherited_self_intersections_note(
        &operand_names,
        &finished.inherited_operands,
    );
    let mut combine_notes: Vec<ReportNote> = Vec::new();
    if let Some(note) = &inherited_note {
        combine_notes.push(ReportNote {
            code: "inherited_self_intersections".to_string(),
            level: "info".to_string(),
            message: note.clone(),
        });
    }
    let artifact = artifact_from_mesh_with(&out_mesh, &combine_diag_opts);
    if !artifact.strict || artifact.diag.volume <= 0.0 {
        let (code, sentence) = combine_error_sentence(OpReason::KernelRejectedGeometry);
        return combine_failed(&json_out, code, sentence);
    }
    eprintln!("[combine] writing {out_path}");
    if let Err(e) = write_output(&out_path, &out_mesh, None) {
        fail(&e);
    }
    let reread = match artifact_from_file_with(&out_path, &combine_diag_opts) {
        Ok(a) => a,
        Err(e) => {
            let _ = std::fs::remove_file(&out_path);
            fail(&e);
        }
    };
    if !reread.strict || reread.diag.volume <= 0.0 {
        let _ = std::fs::remove_file(&out_path);
        let (code, sentence) = combine_error_sentence(OpReason::KernelRejectedGeometry);
        return combine_failed(&json_out, code, sentence);
    }
    let vol = reread.diag.volume;
    let tris = reread.diag.triangles;

    println!("  a: {a_path} — {}", short_status(&report_a));
    println!("  b: {b_path} — {}", short_status(&report_b));
    let op_desc = if op == "subtract" {
        "subtract (a − b)"
    } else {
        op.as_str()
    };
    let pair_desc = match op.as_str() {
        "subtract" => format!("{a_path} − {b_path}"),
        _ => format!("{a_path}, {b_path}"),
    };
    if op == "subtract" {
        println!("Combine: {op_desc}: {pair_desc}");
    } else {
        println!("Combine: {op} (a, b): {pair_desc}");
    }
    println!(
        "Result: Combined — {op_desc}; {} triangles; volume {} mm³; watertight.",
        fmt_int(tris),
        fmt_vol(vol)
    );
    if let Some(note) = &inherited_note {
        println!("{note}");
    }
    for note in report_a
        .notes
        .iter()
        .chain(report_b.notes.iter())
        .filter(|n| n.code == "deep_repair")
    {
        println!("{}", note.message);
    }
    if let Some(path) = &json_out
        && let Err(e) = write_combine_json(
            path,
            &command,
            &out_path,
            &op,
            &a_path,
            &b_path,
            &report_a,
            &report_b,
            Some((tris, vol)),
            &combine_notes,
            None,
        )
    {
        fail(&e);
    }
    0
}

#[allow(clippy::too_many_arguments)]
fn write_combine_json(
    path: &str,
    command: &str,
    out_path: &str,
    op: &str,
    a_path: &str,
    b_path: &str,
    report_a: &RepairReport,
    report_b: &RepairReport,
    result: Option<(usize, f64)>,
    combine_notes: &[ReportNote],
    error_reason: Option<(&str, &str)>,
) -> Result<(), String> {
    let (triangles, volume, watertight, status) = match result {
        Some((t, v)) => (t, v, true, "combined"),
        None => (0, 0.0, false, "failed"),
    };
    let total_found = report_a.result.issues_found + report_b.result.issues_found;
    let total_fixed = report_a.result.issues_fixed + report_b.result.issues_fixed;
    let total_remaining = report_a.result.issues_remaining + report_b.result.issues_remaining;
    let total_warnings = report_a.result.warnings + report_b.result.warnings;
    let mut issues: Vec<serde_json::Value> = Vec::new();
    for (side, rep) in [("a", report_a), ("b", report_b)] {
        for i in &rep.issues {
            let mut v = serde_json::to_value(i).map_err(|e| e.to_string())?;
            if let Some(obj) = v.as_object_mut() {
                obj.insert("input".into(), json!(side));
            }
            issues.push(v);
        }
    }
    let doc = json!({
        "schema": "fettle.repair-report/1",
        "file": out_path,
        "command": command,
        "input": {
            "triangles": report_a.input.triangles + report_b.input.triangles,
            "watertight": report_a.input.watertight && report_b.input.watertight,
            "volume_mm3": report_a.input.volume_mm3 + report_b.input.volume_mm3,
        },
        "result": {
            "status": status,
            "triangles": triangles,
            "watertight": watertight,
            "volume_mm3": volume,
            "issues_found": total_found,
            "issues_fixed": total_fixed,
            "issues_remaining": total_remaining,
            "warnings": total_warnings,
            "simplify": null,
        },
        "issues": issues,
        "combine": {
            "op": op,
            "minus": if op == "subtract" { Some("a-b") } else { None },
            "a": a_path,
            "b": b_path,
            "inputs": [report_a, report_b],
            "result": {
                "triangles": triangles,
                "volume_mm3": volume,
                "watertight": watertight,
            },
            "error_reason": error_reason.map(|(code, _)| code),
            "error": error_reason.map(|(_, msg)| msg),
        },
        "notes": report_a.notes.iter().chain(report_b.notes.iter()).chain(combine_notes.iter()).map(|n| json!({"code": n.code, "level": n.level, "message": n.message})).collect::<Vec<_>>(),
        "simplify": null,
    });
    write_json_file(path, &doc)
}

fn cmd_convert(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage_convert());
        return 0;
    }
    if args.iter().any(|a| a == "--version") {
        println!("fettle {VERSION}");
        return 0;
    }
    let mut input: Option<String> = None;
    let mut output: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                match args.get(i) {
                    Some(v) => output = Some(v.clone()),
                    None => fail_usage("option '-o' needs a value."),
                }
            }
            "--json" => {
                i += 1;
                match args.get(i) {
                    Some(v) => json_out = Some(v.clone()),
                    None => fail_usage("option '--json' needs a value."),
                }
            }
            other if other.starts_with('-') => fail_usage(&format!("unknown option '{other}'.")),
            other => {
                if input.is_none() {
                    input = Some(other.to_string());
                } else {
                    fail_usage("convert takes exactly one input file.");
                }
            }
        }
        i += 1;
    }
    let Some(input_path) = input else {
        fail_usage("convert needs an input file and -o <out>.");
    };
    let Some(out_path) = output else {
        fail_usage("convert needs -o <out>.");
    };
    let in_fmt = match parse_format(&input_path) {
        Ok(f) => f,
        Err(e) => fail(&e),
    };
    let out_fmt = match parse_output_format(&out_path) {
        Ok(f) => f,
        Err(e) => fail(&e),
    };
    let command = std::env::args().collect::<Vec<_>>().join(" ");
    eprintln!("[convert] reading {input_path}");
    let rm = match read_input(&input_path) {
        Ok(r) => r,
        Err(e) => fail(&e),
    };
    if rm.mesh.tris.is_empty() {
        fail(&format!(
            "cannot read {input_path}: the mesh has 0 triangles. Check that you exported the model and not only the build plate."
        ));
    }
    for w in &rm.warnings {
        eprintln!("warning: {w}");
    }
    for n in &rm.notes {
        println!("{}", n.message);
    }
    let src_colors = rm.colors.as_ref();
    let src_has_colors = src_colors.is_some();
    let src_color_count = src_colors
        .map(|c| c.iter().copied().collect::<BTreeSet<_>>().len())
        .unwrap_or(0);
    let target_supports = matches!(out_fmt, Format::Ply | Format::ThreeMf);
    let preserve = src_has_colors && target_supports;
    if src_has_colors && !target_supports {
        eprintln!(
            "warning: colours dropped — {} cannot store colours.",
            format_short(out_fmt)
        );
    }
    let out_colors: Option<&[[u8; 4]]> = if preserve {
        src_colors.map(|v| v.as_slice())
    } else {
        None
    };
    eprintln!("[convert] writing {out_path}");
    if let Err(e) = write_output(&out_path, &rm.mesh, out_colors) {
        fail(&e);
    }
    let out_tris = rm.mesh.tris.len();
    // Verify the written file can be read back.
    match artifact_from_file(&out_path) {
        Ok(_) => {}
        Err(e) => {
            let _ = std::fs::remove_file(&out_path);
            fail(&e);
        }
    }
    let out_color_count = if preserve { src_color_count } else { 0 };
    let colour_text = if !src_has_colors {
        "colours not applicable (source has none)".to_string()
    } else if preserve {
        format!(
            "colours preserved ({})",
            plural(src_color_count, "colour", "colours")
        )
    } else {
        "colours not preserved".to_string()
    };
    println!(
        "Result: Converted {} → {} — {} triangles; {}.",
        format_short(in_fmt),
        format_short(out_fmt),
        fmt_int(out_tris),
        colour_text
    );
    if let Some(path) = &json_out {
        let doc = json!({
            "schema": "fettle.convert-report/1",
            "command": command,
            "input": {
                "path": input_path,
                "format": format_short(in_fmt),
                "triangles": out_tris,
                "colours": src_color_count,
            },
            "output": {
                "path": out_path,
                "format": format_short(out_fmt),
                "triangles": out_tris,
                "colours": out_color_count,
                "colours_preserved": preserve,
            },
        });
        if let Err(e) = write_json_file(path, &doc) {
            fail(&e);
        }
    }
    0
}

fn cmd_run(args: &[String]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{}", usage_run());
        return 0;
    }
    if args.iter().any(|a| a == "--version") {
        println!("fettle {VERSION}");
        return 0;
    }
    let mut script: Option<String> = None;
    let mut out_dir: Option<String> = None;
    let mut json_out: Option<String> = None;
    let mut font_dirs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "-o" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    fail("run -o needs a folder");
                };
                out_dir = Some(v.clone());
            }
            "--json" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    fail("run --json needs a path");
                };
                json_out = Some(v.clone());
            }
            "--font-dir" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    fail("run --font-dir needs a folder");
                };
                font_dirs.push(v.clone());
            }
            "--version" | "--help" | "-h" => {
                println!("fettle {VERSION}");
                return 0;
            }
            other if other.starts_with('-') => {
                fail_usage(&format!("unknown option '{other}' for run."));
            }
            other => {
                if script.is_some() {
                    fail_usage("run takes exactly one script file.");
                }
                script = Some(other.to_string());
            }
        }
        i += 1;
    }
    let Some(script_display) = script else {
        eprintln!("error: run needs a script file. Run 'fettle run --help' for usage.");
        return 2;
    };
    let opts = fettle_scene::script::RunOptions {
        script_path: std::path::PathBuf::from(&script_display),
        script_display: script_display.clone(),
        out_dir: out_dir.as_ref().map(std::path::PathBuf::from),
        out_dir_display: out_dir.clone(),
        font_dirs: font_dirs.iter().map(std::path::PathBuf::from).collect(),
    };
    match fettle_scene::script::run_script(opts) {
        Ok(res) => {
            for line in &res.stdout {
                println!("{line}");
            }
            for line in &res.stderr {
                eprintln!("{line}");
            }
            if let Some(path) = &json_out
                && let Err(e) = write_json_file(path, &res.report)
            {
                eprintln!("error: {e}");
                return 2;
            }
            res.exit_code
        }
        Err(fettle_scene::script::RunFailure::Cli(msg)) => {
            eprintln!("error: {msg}");
            2
        }
        Err(fettle_scene::script::RunFailure::Script(msg)) => {
            eprintln!("error: {script_display}: {msg}");
            2
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.is_empty() {
        eprintln!("{}", usage_main());
        std::process::exit(2);
    }
    let cmd = raw[0].as_str();
    match cmd {
        "--help" | "-h" | "help" => {
            println!("{}", usage_main());
            std::process::exit(0);
        }
        "--version" | "-V" => {
            println!("fettle {VERSION}");
            std::process::exit(0);
        }
        "repair" => {
            let code = cmd_repair(&raw[1..]);
            let _ = std::io::stdout().flush();
            std::process::exit(code);
        }
        "combine" => {
            let code = cmd_combine(&raw[1..]);
            let _ = std::io::stdout().flush();
            std::process::exit(code);
        }
        "convert" => {
            let code = cmd_convert(&raw[1..]);
            let _ = std::io::stdout().flush();
            std::process::exit(code);
        }
        "run" => {
            let code = cmd_run(&raw[1..]);
            let _ = std::io::stdout().flush();
            std::process::exit(code);
        }
        other => fail_usage(&format!("unknown command '{other}'.")),
    }
}
