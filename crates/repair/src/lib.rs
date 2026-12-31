// SPDX-License-Identifier: MIT
//! Fettle repair pipeline v1.
//!
//! Order of operations:
//! 1. exact weld of STL-style triangle soup (plus optional tolerance weld for
//!    near-coincident vertices when a boundary is present);
//! 2. remove degenerate (zero-area / collapsed) triangles and duplicate faces;
//! 3. remove non-manifold fins / excess faces on 3+-face edges;
//! 4. make winding consistent across shared edges;
//! 5. fill boundary loops with a spade constrained Delaunay triangulation
//!    (planar projection, Liepa-style);
//! 6. split bowtie (non-manifold) vertices;
//! 7. normalize shell orientation by signed volume (flip inside-out shells);
//! 8. merge overlapping shells with a kernel boolean union;
//! 9. validate the result with manifold-rust and report every finding/action
//!    in plain language.

pub mod deep;
pub mod fill;
pub mod pinch;
mod seam;
pub mod simplify;
pub mod thickness;
mod topology;

pub use deep::{deep_repair, deep_repair_with_control, deep_repair_with_options};
pub use pinch::{
    PinchRepairOutcome, RepairBudget, dedupe_duplicate_faces, drop_orphan_components,
    repair_pinches, split_pinch_vertices,
};

use fettle_geom::{
    Diagnostics, FxHashMap, FxHashSet, Mesh, TriangleIndex, boundary_loops, build_edges,
    build_edges_masked, diagnose_welded, edge_groups, face_components,
    face_components_masked_with_edges, find_intersecting_pairs, normalize_shell_orientation,
    orient_consistent, shell_nesting_for_components, tri_tri_intersect, weld_exact, weld_tolerance,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Repair's default self-intersection diagnostic triangle bound (D-F13-1
/// Branch A). Non-repair callers keep the geometry crate's 50,000 default.
pub const REPAIR_SELF_INTERSECTION_MAX_TRIS: usize = 2_000_000;

/// Why a cancellable repair stopped before producing a result (internal; the
/// public cancellable entry points return `None` for cancellation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RepairStop {
    Cancelled,
    TimedOut,
}

/// Cooperative control for long repair passes: a cancellation token plus an
/// optional wall-clock deadline (used by the deep-repair time budget to stop a
/// pathological round between passes rather than only between rounds).
#[derive(Clone, Copy)]
pub(crate) struct RepairControl<'a> {
    cancel: &'a AtomicBool,
    deadline: Option<Instant>,
}

impl<'a> RepairControl<'a> {
    pub(crate) fn new(cancel: &'a AtomicBool) -> Self {
        Self {
            cancel,
            deadline: None,
        }
    }

    pub(crate) fn with_deadline(cancel: &'a AtomicBool, deadline: Instant) -> Self {
        Self {
            cancel,
            deadline: Some(deadline),
        }
    }

    /// True when neither cancellation nor the deadline has fired.
    pub(crate) fn running(&self) -> bool {
        self.should_stop().is_none()
    }

    pub(crate) fn should_stop(&self) -> Option<RepairStop> {
        if self.cancel.load(Ordering::Relaxed) {
            Some(RepairStop::Cancelled)
        } else if self.deadline.is_some_and(|d| Instant::now() >= d) {
            Some(RepairStop::TimedOut)
        } else {
            None
        }
    }

    /// Poll at pass boundaries and inside long inner loops.
    pub(crate) fn poll(&self) -> Result<(), RepairStop> {
        match self.should_stop() {
            Some(stop) => Err(stop),
            None => Ok(()),
        }
    }
}

#[inline]
fn edge_key_u64(a: u32, b: u32) -> u64 {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    ((lo as u64) << 32) | hi as u64
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepairItem {
    pub code: String,
    pub count: usize,
    pub message: String,
}

/// One issue in the Phase 0 repair-report vocabulary (ux.md).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportIssue {
    pub category: String,
    pub severity: String,
    pub count: usize,
    /// fixed | partial | unfixed | flagged | unchanged
    pub outcome: String,
    pub found: String,
    /// Paired action sentence (FIXED / Could not fix / Left unchanged / Flagged),
    /// or None when an issue is unfixed and no explicit sentence applies.
    pub fixed: Option<String>,
    #[serde(default)]
    pub detail: BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReportInput {
    pub triangles: usize,
    pub watertight: bool,
    pub volume_mm3: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReportResult {
    pub status: String,
    pub triangles: usize,
    pub watertight: bool,
    pub volume_mm3: f64,
    pub issues_found: usize,
    pub issues_fixed: usize,
    pub issues_remaining: usize,
    /// Advisory unchanged entries (thin walls, disconnected pieces): kept in
    /// `issues[]` but excluded from issues_found/fixed/remaining (D9).
    #[serde(default)]
    pub warnings: usize,
    #[serde(default)]
    pub simplify: Option<serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ReportNote {
    pub code: String,
    pub level: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepairReport {
    pub schema: String,
    pub file: Option<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub combine: Option<serde_json::Value>,
    #[serde(default)]
    pub notes: Vec<ReportNote>,
    pub input: ReportInput,
    pub result: ReportResult,
    pub issues: Vec<ReportIssue>,
    /// Legacy compatibility list (code/count/message) mirroring `issues`;
    /// kept so older verification tools and consumers keep working.
    pub issues_found: Vec<RepairItem>,
    pub verdict: String,
    pub actions_taken: Vec<RepairItem>,
    pub warnings: Vec<String>,
    pub triangles_before: usize,
    pub triangles_after: usize,
    pub volume_before: f64,
    pub volume_after: f64,
    pub geometry_changed: bool,
    pub kernel_valid: bool,
    pub kernel_checked: bool,
    pub kernel_status: String,
    pub pre: Diagnostics,
    pub post: Diagnostics,
    /// Present only when the report came from a deep (iterative) repair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deep: Option<DeepRepairSummary>,
}

pub use fettle_geom::{strict_watertight, thickness_ready};

fn empty_report(input: &Mesh) -> RepairOutcome {
    let pre = diagnose_welded(&Mesh::default());
    let post = pre.clone();
    let mut warnings = vec!["Input mesh has zero triangles; nothing to repair.".to_string()];
    let status = "failed".to_string();
    let report = RepairReport {
        schema: "fettle.repair-report/1".to_string(),
        file: None,
        command: None,
        combine: None,
        notes: Vec::new(),
        input: ReportInput {
            triangles: input.tris.len(),
            watertight: false,
            volume_mm3: 0.0,
        },
        result: ReportResult {
            status: status.clone(),
            triangles: 0,
            watertight: false,
            volume_mm3: 0.0,
            issues_found: 0,
            issues_fixed: 0,
            issues_remaining: 0,
            warnings: 0,
            simplify: None,
        },
        issues: Vec::new(),
        issues_found: Vec::new(),
        verdict: status,
        actions_taken: Vec::new(),
        warnings: std::mem::take(&mut warnings),
        triangles_before: input.tris.len(),
        triangles_after: 0,
        volume_before: 0.0,
        volume_after: 0.0,
        geometry_changed: false,
        kernel_valid: false,
        kernel_checked: false,
        kernel_status: "skipped (empty input)".to_string(),
        pre,
        post,
        deep: None,
    };
    RepairOutcome {
        mesh: Mesh::default(),
        report,
    }
}

#[derive(Clone, Debug)]
pub struct RepairOptions {
    /// Relative weld tolerance for the near-coincident vertex pass (fraction
    /// of the bounding-box diagonal).
    pub weld_rel_tol: f64,
    /// Relative zero-area threshold (fraction of bbox_diag^2).
    pub degenerate_rel_area: f64,
    /// Validate the repaired mesh with manifold-rust.
    pub validate_with_kernel: bool,
    /// Upper triangle bound for kernel validation (keeps the 5M-mesh perf run
    /// bounded; set to usize::MAX to always validate).
    pub kernel_validate_max_tris: usize,
    /// Upper triangle bound for the overlapping-shell merge (BVH intersection
    /// scan), keeping huge clean meshes on the fast path.
    pub overlap_merge_max_tris: usize,
    /// Upper triangle bound for repair's self-intersection diagnostic check
    /// (D-F13-1 Branch A). Non-repair diagnostics keep the 50,000 default.
    pub self_intersection_max_tris: usize,
    /// Optional advisory wall-thickness threshold in millimetres. `None`
    /// disables the check (default); the CLI enables 0.8 mm by default.
    pub wall_thickness_mm: Option<f64>,
}

impl Default for RepairOptions {
    fn default() -> Self {
        Self {
            weld_rel_tol: 1e-6,
            degenerate_rel_area: 1e-12,
            validate_with_kernel: true,
            kernel_validate_max_tris: 6_000_000,
            overlap_merge_max_tris: 500_000,
            self_intersection_max_tris: REPAIR_SELF_INTERSECTION_MAX_TRIS,
            wall_thickness_mm: None,
        }
    }
}

/// Explicit diagnostic options used by every repair pass (D-F13-1).
pub fn repair_diagnose_options(opts: &RepairOptions) -> fettle_geom::DiagnoseOptions {
    fettle_geom::DiagnoseOptions {
        check_self_intersections: true,
        self_intersection_max_tris: opts.self_intersection_max_tris,
        self_intersection_max_pairs: fettle_geom::diagnose::SELF_INTERSECTION_MAX_PAIRS,
    }
}

#[derive(Clone, Debug)]
pub struct RepairOutcome {
    pub mesh: Mesh,
    pub report: RepairReport,
}

/// Options for iterative deep repair (D4 defaults: 5 rounds / 600 s).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeepRepairOptions {
    pub max_rounds: usize,
    pub max_time_s: f64,
}

impl Default for DeepRepairOptions {
    fn default() -> Self {
        Self {
            max_rounds: 5,
            max_time_s: 600.0,
        }
    }
}

/// Summary attached to a deep repair report (`deep` object in JSON).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeepRepairSummary {
    pub rounds: usize,
    /// Strict topological watertightness of the final mesh (D-F14-3). This is
    /// NOT a clean verdict: checked self-intersections are tracked separately
    /// by the report issues/verdict (and cause `stopped = "no_progress"`).
    pub watertight: bool,
    pub elapsed_s: f64,
    /// Why the deep loop ended: `clean`, `no_progress`, `round_budget`, or
    /// `time_budget` (D-F14-3). Additive in JSON; older reports omit it.
    #[serde(default)]
    pub stopped: String,
}

#[derive(Clone, Debug)]
pub struct DeepRepairOutcome {
    pub outcome: RepairOutcome,
    pub deep: DeepRepairSummary,
}

/// Result of the shared bounded cleanup applied to a boolean output whose
/// kernel re-triangulation left residual slivers / tiny non-watertight loops.
#[derive(Clone, Debug)]
pub struct BooleanCleanupOutcome {
    pub mesh: Mesh,
    pub watertight: bool,
    pub rounds: usize,
    pub elapsed_s: f64,
}

/// Bounded post-boolean cleanup shared by CLI `combine` and engine booleans:
/// run the deep repair pass with kernel validation deferred (the caller
/// performs its own authoritative strict/kernel checks) and report whether
/// the cleaned mesh is strictly watertight. Never unbounded: default deep
/// budgets (5 rounds / 600 s) and no progress output.
pub fn cleanup_boolean_output(input: &Mesh) -> BooleanCleanupOutcome {
    let opts = RepairOptions {
        validate_with_kernel: false,
        // Boolean cleanup is called by non-repair callers (booleans::finish);
        // keep the historical 50k diagnostic budget instead of Branch A's
        // larger repair bound.
        self_intersection_max_tris: fettle_geom::diagnose::SELF_INTERSECTION_MAX_TRIS,
        ..RepairOptions::default()
    };
    let mut noop = |_phase: &str, _round: usize, _done: usize, _total: usize| {};
    let cleaned = deep_repair_with_options(input, &opts, &DeepRepairOptions::default(), &mut noop);
    BooleanCleanupOutcome {
        mesh: cleaned.outcome.mesh,
        watertight: cleaned.deep.watertight,
        rounds: cleaned.deep.rounds,
        elapsed_s: cleaned.deep.elapsed_s,
    }
}

fn item(code: &str, count: usize, message: impl Into<String>) -> RepairItem {
    RepairItem {
        code: code.to_string(),
        count,
        message: message.into(),
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn fmt_count(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Short millimetre formatting (2 decimals, trailing zeros trimmed) shared
/// by repair result sentences and the scene status thin-wall suffix (D-F8-13).
pub fn fmt_mm_short(v: f64) -> String {
    let mut s = format!("{v:.2}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".to_string() } else { s }
}

fn result_category_label(category: &str, singular: bool) -> &'static str {
    match (category, singular) {
        ("open_holes", false) => "open holes",
        ("open_holes", true) => "open hole",
        ("flipped_normals", false) => "flipped normals",
        ("flipped_normals", true) => "flipped faces",
        ("duplicate_shells", false) => "duplicate shells",
        ("duplicate_shells", true) => "duplicate shell",
        ("self_intersections", false) => "self-intersections",
        ("self_intersections", true) => "self-intersection",
        ("degenerate_triangles", false) => "degenerate triangles",
        ("degenerate_triangles", true) => "degenerate triangle",
        ("nonmanifold_edges", false) => "non-manifold edges",
        ("nonmanifold_edges", true) => "non-manifold edge",
        ("nonmanifold_vertices", false) => "non-manifold vertices",
        // UX_DELTA §2: Result category label stays plural even when one
        // remaining non-manifold vertex drives the category clause.
        ("nonmanifold_vertices", true) => "non-manifold vertices",
        ("disconnected_pieces", false) => "disconnected pieces",
        ("disconnected_pieces", true) => "disconnected piece",
        ("loose_vertices", false) => "loose vertices",
        ("loose_vertices", true) => "loose vertex",
        ("wrong_scale", _) => "wrong unit scale",
        ("thin_walls", false) => "thin walls",
        ("thin_walls", true) => "thin wall",
        (_, false) => "issues",
        (_, true) => "issue",
    }
}

fn result_remaining_reason(report: &RepairReport) -> String {
    let rem: Vec<&ReportIssue> = report
        .issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .collect();
    let single = rem.len() == 1;
    let mut labels: Vec<String> = Vec::new();
    for i in rem {
        let one = single && i.count <= 1;
        let lab = result_category_label(&i.category, one);
        if !labels.iter().any(|l| l == lab) {
            labels.push(lab.to_string());
        }
    }
    if labels.is_empty() {
        "issues".to_string()
    } else {
        labels.join(", ")
    }
}

fn result_warnings_phrase(n: usize) -> String {
    format!("{n} {}", if n == 1 { "warning" } else { "warnings" })
}

fn result_thin_wall_suffix(report: &RepairReport) -> String {
    for i in &report.issues {
        if i.category == "thin_walls" {
            let min = i
                .detail
                .get("min_thickness_mm")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            let th = i
                .detail
                .get("threshold_mm")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            return format!(
                " Warning: thin walls — thinnest {} mm < {} mm.",
                fmt_mm_short(min),
                fmt_mm_short(th)
            );
        }
    }
    String::new()
}

/// Exact UX D-F13-1 Branch B disclosure for meshes whose self-intersection
/// check was skipped because the triangle count exceeds repair's 2,000,000
/// triangle bound.
pub const SELF_INTERSECTIONS_UNCHECKED_NOTE: &str =
    "Note: self-intersections were not checked for meshes above 2,000,000 triangles.";

pub(crate) fn sync_self_intersection_disclosure(notes: &mut Vec<ReportNote>, post: &Diagnostics) {
    notes.retain(|n| n.code != "self_intersections_unchecked");
    if !post.self_intersections_checked {
        notes.push(ReportNote {
            code: "self_intersections_unchecked".to_string(),
            level: "info".to_string(),
            message: SELF_INTERSECTIONS_UNCHECKED_NOTE.to_string(),
        });
    }
}

/// Shared honest note for a deep loop stopped with no further progress while
/// blocking residual issues remain (D-F14-3 / UX_DELTA §1). Returns `None`
/// when the stop reason is not `no_progress` or nothing blocking remains.
/// The returned message includes the `Note: ` prefix and is placed in
/// `report.notes[]` with code `deep_repair_no_progress` and appended to the
/// canonical Result sentence (CLI == dialog == status).
pub fn deep_stopped_note(stopped: &str, rounds: usize, issues: &[ReportIssue]) -> Option<String> {
    if stopped != "no_progress" {
        return None;
    }
    let remaining: Vec<&ReportIssue> = issues
        .iter()
        .filter(|i| i.severity == "blocking" && (i.outcome == "partial" || i.outcome == "unfixed"))
        .collect();
    if remaining.is_empty() {
        return None;
    }
    let category_name = |cat: &str| -> String {
        match cat {
            "open_holes" => "open holes".to_string(),
            "self_intersections" => "self-intersections".to_string(),
            "nonmanifold_vertices" => "non-manifold vertices".to_string(),
            "nonmanifold_edges" => "non-manifold edges".to_string(),
            "flipped_normals" => "flipped normals".to_string(),
            "degenerate_triangles" => "degenerate triangles".to_string(),
            "duplicate_shells" => "duplicate shells".to_string(),
            other => other.replace('_', " "),
        }
    };
    let si = remaining
        .iter()
        .find(|i| i.category == "self_intersections");
    let others: Vec<String> = remaining
        .iter()
        .filter(|i| i.category != "self_intersections")
        .map(|i| category_name(&i.category))
        .collect();
    let residual = if let Some(si) = si {
        let n = si.count;
        let word = if n == 1 {
            "self-intersection"
        } else {
            "self-intersections"
        };
        let verb = if n == 1 { "remains" } else { "remain" };
        if others.is_empty() {
            format!("{n} {word} (blocking) {verb}.")
        } else {
            format!("{n} {word} (blocking) and {} remain.", others.join(", "))
        }
    } else {
        format!("blocking issues remain ({}).", others.join(", "))
    };
    let rs = if rounds == 1 { "round" } else { "rounds" };
    Some(format!(
        "Note: deep repair stopped after {rounds} {rs} — no further progress: {residual}"
    ))
}

/// Shared residual self-intersection copy for a checked repair (D-F13-2).
/// `found` is the pre-repair pair count and `remaining` the post count.
pub fn self_intersection_residual_sentence(found: usize, remaining: usize) -> String {
    if remaining == found {
        format!(
            "Could not fix: {found} self-intersections (blocking) — repair left all {found} intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
        )
    } else if remaining < found {
        format!(
            "Could not fix: {remaining} self-intersections (blocking) — {} of {found} intersecting triangle pairs resolved; {remaining} remain. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.",
            found - remaining
        )
    } else {
        // Repair's own passes increased the pair count (e.g. before DR9-F2
        // tuning lands): report both found and remaining explicitly.
        format!(
            "Could not fix: {found} found, {remaining} remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
        )
    }
}

/// The canonical plain result sentence for a repair report (without the
/// leading `Result: `). Shared by CLI output and the app's Repair report
/// dialog so both show identical copy for the same report (D9 / D-F8-11).
/// `after_watertight` is the strict watertightness of the repaired mesh (the
/// CLI passes `report.result.watertight`; the UI passes its post-check).
pub fn report_result_sentence(report: &RepairReport, after_watertight: bool) -> String {
    let st = report.result.status.as_str();
    let f = report.result.issues_found;
    let x = report.result.issues_fixed;
    let r = report.result.issues_remaining;
    let w = report.result.warnings;
    let kernel_rejected = report.kernel_checked && !report.kernel_valid;
    let not_clean = if after_watertight && !kernel_rejected {
        "Mesh is watertight but not cleanly printable."
    } else {
        "Mesh is NOT watertight."
    };
    // Defensive zero-count residue (UX state 3b / D-F8-3): never claim
    // "0 remaining" beside a non-watertight or kernel-rejected mesh.
    if r == 0 && (!after_watertight || kernel_rejected) {
        let prefix = if x > 0 {
            "Partially repaired"
        } else {
            "Could not repair"
        };
        let residue = if kernel_rejected {
            "kernel rejected the repaired mesh"
        } else if report.post.inconsistent_edges > 0 || report.post.inverted_shells > 0 {
            "flipped normals remain"
        } else {
            "the mesh is still not watertight"
        };
        return format!("{prefix} — {f} found, {x} fixed; {residue}. {not_clean}");
    }
    let base = match st {
        "clean" => format!(
            "Already clean — 0 issues found. Checked {} triangles; the model was not changed.",
            fmt_count(report.result.triangles)
        ),
        "repaired" => {
            format!("Repaired — {f} found, {x} fixed, {r} remaining. Mesh is watertight.")
        }
        "partially_repaired" => format!(
            "Partially repaired — {f} found, {x} fixed, {r} remaining ({}). {not_clean}",
            result_remaining_reason(report)
        ),
        "could_not_repair" => format!(
            "Could not repair — {f} found, {x} fixed, {r} remaining ({}). {not_clean}",
            result_remaining_reason(report)
        ),
        "flagged" => "Flagged — 1 wrong unit scale; nothing changed.".to_string(),
        "checked" => format!(
            "Checked — {}, 0 issues to fix. Mesh is watertight.",
            result_warnings_phrase(w)
        ),
        _ => format!(
            "Could not repair — {f} found, {x} fixed, {r} remaining ({}). {not_clean}",
            result_remaining_reason(report)
        ),
    };
    let mut out = format!("{base}{}", result_thin_wall_suffix(report));
    for note in &report.notes {
        if (note.code == "self_intersections_unchecked" || note.code == "deep_repair_no_progress")
            && !note.message.is_empty()
        {
            out.push(' ');
            out.push_str(&note.message);
        }
    }
    out
}

fn tri_winding_parity(t: [u32; 3]) -> u8 {
    let inv = ((t[0] > t[1]) as u8) ^ ((t[1] > t[2]) as u8) ^ ((t[0] > t[2]) as u8);
    inv & 1
}

fn sorted_tri(t: [u32; 3]) -> [u32; 3] {
    let mut s = t;
    s.sort_unstable();
    s
}

/// Count faces whose winding (cyclic orientation) differs from `reference`,
/// matching triangles by their sorted vertex triple. Added triangles and
/// re-indexed faces are ignored.
fn count_winding_changes(reference: &[[u32; 3]], current: &[[u32; 3]]) -> usize {
    let mut map: FxHashMap<[u32; 3], u8> = FxHashMap::default();
    for t in reference {
        map.insert(sorted_tri(*t), tri_winding_parity(*t));
    }
    let mut changed = 0usize;
    for t in current {
        if let Some(&p0) = map.get(&sorted_tri(*t))
            && p0 != tri_winding_parity(*t)
        {
            changed += 1;
        }
    }
    changed
}

pub fn repair(input: &Mesh) -> RepairOutcome {
    repair_with_options(input, &RepairOptions::default())
}

pub fn repair_with_options(input: &Mesh, opts: &RepairOptions) -> RepairOutcome {
    let cancel = AtomicBool::new(false);
    let ctl = RepairControl::new(&cancel);
    let mut noop = |_: &str| {};
    match repair_with_control_impl(input, opts, &mut noop, &ctl) {
        Ok(outcome) => outcome,
        Err(_) => {
            // RepairControl::new never cancels and has no deadline.
            unreachable!("non-cancellable repair cannot stop")
        }
    }
}

/// Repair with a cancellation token (same cooperative model as simplify and
/// pinch repair). Returns `None` when `cancel` is set; that is distinct from a
/// failed repair, which returns `Some` with an honest `could_not_repair` /
/// `partially_repaired` report and no partial mesh applied by callers.
/// `progress` receives pass names at pass boundaries.
pub fn repair_with_control(
    input: &Mesh,
    opts: &RepairOptions,
    progress: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Option<RepairOutcome> {
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    let ctl = RepairControl::new(cancel);
    repair_with_control_impl(input, opts, progress, &ctl).ok()
}

/// Repair with both a cancellation token and a wall-clock deadline (the deep
/// loop uses this to honour its time budget inside a round).
pub(crate) fn repair_with_deadline(
    input: &Mesh,
    opts: &RepairOptions,
    progress: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
    deadline: Instant,
) -> Result<RepairOutcome, RepairStop> {
    let ctl = RepairControl::with_deadline(cancel, deadline);
    repair_with_control_impl(input, opts, progress, &ctl)
}

/// Final repair diagnostics: when no pass touched the welded mesh since the
/// pre-diagnose, mirror `pre` instead of re-running the expensive topology +
/// self-intersection diagnostic (CI-BENCH-1 / D-F18-2). The two report-owned
/// fields are always applied here exactly as the recomputed path did, so
/// `post` is field-identical either way.
fn repair_post_diagnostics(
    mesh: &Mesh,
    pre: &Diagnostics,
    mesh_dirty: bool,
    ctl: &RepairControl<'_>,
    diag_opts: &fettle_geom::DiagnoseOptions,
) -> Result<Diagnostics, RepairStop> {
    let mut post = if mesh_dirty {
        topology::diagnose_welded_polled(mesh, ctl, diag_opts)?
    } else {
        ctl.poll()?;
        pre.clone()
    };
    ctl.poll()?;
    post.input_vertices = mesh.positions.len();
    post.loose_vertices = 0;
    Ok(post)
}

fn repair_with_control_impl(
    input: &Mesh,
    opts: &RepairOptions,
    progress: &mut dyn FnMut(&str),
    ctl: &RepairControl<'_>,
) -> Result<RepairOutcome, RepairStop> {
    ctl.poll()?;
    if input.tris.is_empty() || input.positions.is_empty() {
        return Ok(empty_report(input));
    }
    // Weld once; pre-repair diagnostics run on the welded indexed mesh.
    progress("weld");
    let (mut mesh, wstats) = weld_exact(input);
    ctl.poll()?;
    progress("diagnose");
    let diag_opts = repair_diagnose_options(opts);
    let mut pre = topology::diagnose_welded_polled(&mesh, ctl, &diag_opts)?;
    ctl.poll()?;
    pre.input_vertices = input.positions.len();
    pre.loose_vertices = wstats.loose_input_vertices;
    let pre_holes = if pre.boundary_edges > 0 {
        ctl.poll()?;
        let n = boundary_loops(&mesh).len();
        ctl.poll()?;
        n
    } else {
        0
    };
    let mut actions: Vec<RepairItem> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    // True only when a pass actually changed the welded mesh; gates the
    // post-diagnose reuse below (CI-BENCH-1).
    let mut mesh_dirty = false;
    if let Some(w) = &pre.unit_warning {
        warnings.push(w.clone());
    }

    // ---- 0. local seam-zone splice (D-F15-9/D-F15-10) ----
    // Guarded early pass: the kernel clean reference is only an oracle; the
    // shipped mesh replaces just the tiny raw zone components and keeps every
    // face outside it bit-identically. On any failure the mesh is untouched.
    let seam_result = seam::try_rebuild_seam_zones(&mesh, &pre, ctl);
    ctl.poll()?;
    let mut seam_applied = false;
    let mut seam_clusters = 0usize;
    if let Some(seam_out) = seam_result {
        mesh = seam_out.mesh;
        mesh_dirty = true;
        seam_clusters = seam_out.clusters;
        actions.push(item(
            "remesh_seam_zones",
            seam_out.clusters,
            format!(
                "Rebuilt {} — replaced {} with {}.",
                plural(seam_out.clusters, "seam zone", "seam zones"),
                plural(seam_out.removed_faces, "face", "faces"),
                plural(seam_out.new_faces, "clean face", "clean faces")
            ),
        ));
        // components/reference are kept on SeamOutcome for tests and reports
        // (no extra report schema); read them so the fields stay live.
        let _stats = (seam_out.components, seam_out.reference);
        seam_applied = true;
    }

    // ---- 1. weld ----
    if wstats.loose_input_vertices > 0 {
        actions.push(item(
            "remove_loose_vertices",
            wstats.loose_input_vertices,
            format!(
                "Removed {} stray vertices that were not part of any triangle.",
                wstats.loose_input_vertices
            ),
        ));
    }

    // Optional tolerance weld when the raw mesh is open (near-coincident
    // vertices from noisy exporters), limited to small/medium meshes.
    let mut tolerance_merged = 0usize;
    if !seam_applied && pre.boundary_edges > 0 && mesh.tris.len() <= 300_000 {
        let diag = mesh.bbox().diagonal();
        let eps = diag * opts.weld_rel_tol;
        if eps > 0.0 {
            progress("weld_tolerance");
            let (m2, merged) = weld_tolerance(&mesh, eps);
            ctl.poll()?;
            if merged > 0 {
                mesh = m2;
                mesh_dirty = true;
                tolerance_merged = merged;
                actions.push(item(
                    "weld_near_vertices",
                    merged,
                    format!("Welded {} near-coincident vertices.", merged),
                ));
            }
        }
    }

    // ---- 2. degenerate + duplicate faces ----
    progress("dedupe");
    let diag = mesh.bbox().diagonal();
    let area_eps = diag * diag * opts.degenerate_rel_area;
    let before_degen = mesh.tris.len();
    let positions_len = mesh.positions.len();
    let mut kept_tris: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
    for (i, t) in mesh.tris.iter().enumerate() {
        if i & 0x3fff == 0 {
            ctl.poll()?;
        }
        let valid = t[0] != t[1]
            && t[1] != t[2]
            && t[0] != t[2]
            && (t[0] as usize) < positions_len
            && (t[1] as usize) < positions_len
            && (t[2] as usize) < positions_len;
        if !valid {
            continue;
        }
        let a = mesh.positions[t[0] as usize];
        let b = mesh.positions[t[1] as usize];
        let c = mesh.positions[t[2] as usize];
        if fettle_geom::triangle_area(a, b, c) > area_eps {
            kept_tris.push(*t);
        }
    }
    mesh.tris = kept_tris;
    let removed_degen = before_degen - mesh.tris.len();
    if removed_degen > 0 {
        mesh_dirty = true;
        actions.push(item(
            "remove_degenerate_triangles",
            removed_degen,
            format!(
                "Removed {} zero-area or collapsed triangles.",
                removed_degen
            ),
        ));
    }

    // A duplicate face always produces a non-manifold or inconsistent edge, so
    // the hash scan can be skipped when pre-repair analysis saw none and no
    // faces were removed.
    let need_dup_scan = pre.duplicate_faces > 0
        || pre.non_manifold_edges > 0
        || pre.inconsistent_edges > 0
        || pre.boundary_edges > 0
        || removed_degen > 0;
    let mut removed_dup = 0usize;
    if need_dup_scan {
        let before_dup = mesh.tris.len();
        let mut seen: FxHashMap<[u32; 3], ()> = FxHashMap::default();
        let mut kept: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
        for (i, t) in mesh.tris.iter().enumerate() {
            if i & 0x3fff == 0 {
                ctl.poll()?;
            }
            let mut k = *t;
            k.sort_unstable();
            if seen.insert(k, ()).is_none() {
                kept.push(*t);
            }
        }
        mesh.tris = kept;
        removed_dup = before_dup - mesh.tris.len();
        if removed_dup > 0 {
            mesh_dirty = true;
            actions.push(item(
                "remove_duplicate_faces",
                removed_dup,
                format!("Removed {} duplicate faces.", removed_dup),
            ));
        }
    }

    // ---- 3. non-manifold fins / excess faces ----
    progress("nonmanifold");
    let removed_nm = if !seam_applied && (pre.non_manifold_edges > 0 || tolerance_merged > 0) {
        remove_non_manifold_faces(&mut mesh, ctl)?
    } else {
        0
    };
    if removed_nm > 0 {
        mesh_dirty = true;
        actions.push(item(
            "remove_nonmanifold_faces",
            removed_nm,
            format!(
                "Removed {} triangles that made edges non-manifold (fins/excess faces).",
                removed_nm
            ),
        ));
    }

    // Snapshot winding before orientation repair so the report can count the
    // faces whose net orientation differs from the input (one unit: faces).
    let winding_ref = mesh.tris.clone();

    // ---- 4. consistent orientation ----
    progress("orient");
    let topology_removed = removed_degen > 0 || removed_dup > 0 || tolerance_merged > 0;
    let orient =
        if !seam_applied && (pre.inconsistent_edges > 0 || removed_nm > 0 || topology_removed) {
            let s = orient_consistent(&mut mesh);
            ctl.poll()?;
            s
        } else {
            fettle_geom::OrientStats::default()
        };
    if orient.faces_flipped > 0 {
        mesh_dirty = true;
        actions.push(item(
            "reorient_faces",
            orient.faces_flipped,
            format!(
                "Reoriented {} faces so shared edges run in opposite directions.",
                orient.faces_flipped
            ),
        ));
    }

    // ---- 4b. dangling single-triangle flakes ----
    // A face whose three edges are all boundary is an isolated zero-volume
    // flake (typical STL dust, or the last face of an opposite-winding
    // duplicate pair after dedupe). Hole filling would close it with a
    // duplicate opposite face, recreating the defect on every round, so drop
    // it instead. Closed shells of any size are untouched. Skip the edge-table
    // pass on a clean single-shell mesh with no topology signals.
    let dangling_relevant = pre.boundary_edges > 0
        || pre.duplicate_faces > 0
        || pre.non_manifold_edges > 0
        || pre.non_manifold_vertices > 0
        || pre.inconsistent_edges > 0
        || pre.degenerate_triangles > 0
        || pre.shells > 1
        || removed_degen > 0
        || removed_dup > 0
        || removed_nm > 0
        || tolerance_merged > 0;
    progress("dangling");
    let removed_dangling = if !seam_applied && dangling_relevant {
        remove_dangling_faces(&mut mesh, ctl)?
    } else {
        0
    };
    if removed_dangling > 0 {
        mesh_dirty = true;
        actions.push(item(
            "remove_dangling_faces",
            removed_dangling,
            format!(
                "Removed {} isolated flake or zero-volume duplicate fragment(s).",
                removed_dangling
            ),
        ));
    }

    // ---- 5. hole filling ----
    progress("fill");
    let fill_relevant = !seam_applied
        && (pre.boundary_edges > 0
            || removed_degen > 0
            || removed_dup > 0
            || removed_nm > 0
            || removed_dangling > 0
            || tolerance_merged > 0);
    let loops = if fill_relevant {
        ctl.poll()?;
        let l = boundary_loops(&mesh);
        ctl.poll()?;
        l
    } else {
        Vec::new()
    };
    let mut filled_loops = 0usize;
    let mut filled_tris_added = 0usize;
    let mut fill_alts_chosen = 0usize;
    let mut fill_conflict_patches = 0usize;
    let mut fill_conflict_pairs = 0usize;
    if !loops.is_empty() {
        let mut filled = 0usize;
        let mut added = 0usize;
        let mut failed = 0usize;
        // Precompute edge face counts and face keys once, then update them as
        // patches are stitched so every loop sees the same topology as a fresh
        // edge build (and the fill guard can reject patches that would create
        // duplicate faces or >2-face edges).
        let mut edge_counts = fill::edge_counts(&mesh);
        let mut face_keys = face_key_set(&mesh);
        // One reusable BVH over the pre-fill mesh validates candidate fill
        // triangles geometrically (D-F13-7); accepted patches are checked
        // against each other pairwise because the mesh only grows.
        let fill_index = TriangleIndex::build(&mesh, None);
        let mut accepted_patch_tris: Vec<[u32; 3]> = Vec::new();
        for lp in &loops {
            ctl.poll()?;
            let default_tris = match fill::fill_loop_with_counts(&mesh, lp, &edge_counts) {
                Some(t) => t,
                None => fill::fan_fill(lp),
            };
            let alternatives = fill::alternate_loop_triangulations(&mesh, lp, &edge_counts);
            let mut stop: Option<RepairStop> = None;
            let chosen_result = fill::choose_fill_candidate(
                &default_tris,
                &alternatives,
                |tris| {
                    !tris.is_empty()
                        && fill::patch_is_loop_triangulation(tris, lp)
                        && fill_patch_is_valid(tris, &edge_counts, &face_keys)
                },
                |tris| {
                    patch_geometry_conflicts(fill_index.as_ref(), &mesh, &accepted_patch_tris, tris)
                },
                || {
                    if stop.is_some() {
                        return false;
                    }
                    match ctl.poll() {
                        Ok(()) => true,
                        Err(s) => {
                            stop = Some(s);
                            false
                        }
                    }
                },
            );
            if let Some(s) = stop {
                return Err(s);
            }
            let Ok((chosen_opt, chosen_is_alt, chosen_conflicts)) = chosen_result else {
                return Err(RepairStop::Cancelled);
            };
            let Some(chosen) = chosen_opt else {
                failed += 1;
                continue;
            };
            if chosen_conflicts > 0 {
                fill_conflict_patches += 1;
                fill_conflict_pairs += chosen_conflicts;
            }
            if chosen_is_alt {
                fill_alts_chosen += 1;
            }
            accepted_patch_tris.extend_from_slice(&chosen);
            for t in &chosen {
                face_keys.insert(sorted_tri(*t));
                for k in 0..3 {
                    let key = edge_key_u64(t[k], t[(k + 1) % 3]);
                    *edge_counts.entry(key).or_insert(0) += 1;
                }
            }
            filled += 1;
            added += chosen.len();
            mesh.tris.extend(chosen);
        }
        ctl.poll()?;
        filled_loops = filled;
        filled_tris_added = added;
        if filled > 0 {
            mesh_dirty = true;
            actions.push(item(
                "fill_holes",
                filled,
                format!("Filled {} hole(s) with {} new triangles.", filled, added),
            ));
        }
        if failed > 0 {
            warnings.push(format!(
                "Could not close {} boundary loop(s); remaining open boundary may persist.",
                failed
            ));
        }
        if fill_alts_chosen > 0 || fill_conflict_patches > 0 {
            actions.push(item(
                "fill_geometry_validation",
                fill_conflict_patches + fill_alts_chosen,
                format!(
                    "Validated fill patches against the mesh and accepted patches: chose {} clean alternative triangulation(s); {} patch(es) retain {} intersecting pair(s) to keep the mesh watertight.",
                    fill_alts_chosen, fill_conflict_patches, fill_conflict_pairs
                ),
            ));
        }
    }

    // ---- 6. bowtie vertices + pinch edges ----
    progress("bowtie");
    let faces_changed = removed_degen > 0
        || removed_dup > 0
        || removed_nm > 0
        || removed_dangling > 0
        || tolerance_merged > 0
        || filled_loops > 0
        || orient.faces_flipped > 0;
    let split = if !seam_applied && (pre.non_manifold_vertices > 0 || faces_changed) {
        topology::split_nonmanifold_vertices_polled(&mut mesh, ctl)?
    } else {
        0
    };
    if split > 0 {
        mesh_dirty = true;
        actions.push(item(
            "split_bowtie_vertices",
            split,
            format!(
                "Separated {} bowtie vertices into independent surface fans (small inward offset so the split survives STL export).",
                split
            ),
        ));
    }

    // Winding-balanced non-manifold edges (two surface sheets sharing an edge,
    // e.g. a pinched hole fill or a self-touching wall) are separated by
    // splitting each endpoint into one vertex per fan across degree-2 edges.
    // Unlike bowtie splitting, faces are not connected through non-manifold
    // edges, so the two sheets become independent manifold edges.
    progress("pinch");
    let pinch_splits = if !seam_applied
        && (pre.non_manifold_edges > 0 || removed_nm > 0 || faces_changed || split > 0)
    {
        let should_continue = || ctl.running();
        let s = split_pinch_vertices(&mut mesh, 8, 4096, &should_continue);
        ctl.poll()?;
        s
    } else {
        0
    };
    if pinch_splits > 0 {
        mesh_dirty = true;
        actions.push(item(
            "split_pinch_vertices",
            pinch_splits,
            format!(
                "Separated {} pinch-edge vertex fan(s) so non-manifold edges became independent surface sheets.",
                pinch_splits
            ),
        ));
    }

    // ---- 6b. restore winding consistency after topology repair ----
    // Hole filling and vertex splits change face adjacency; re-propagate
    // orientation before shell normalization and diagnostics so a patch cannot
    // leave conflicting winding behind.
    progress("orient_after");
    let topology_touched = filled_loops > 0
        || removed_dangling > 0
        || split > 0
        || pinch_splits > 0
        || orient.faces_flipped > 0;
    let orient_after = if topology_touched {
        let s = orient_consistent(&mut mesh);
        ctl.poll()?;
        s
    } else {
        fettle_geom::OrientStats::default()
    };
    if orient_after.faces_flipped > 0 {
        mesh_dirty = true;
        actions.push(item(
            "reorient_faces",
            orient_after.faces_flipped,
            format!(
                "Reoriented {} faces after topology repair so shared edges run in opposite directions.",
                orient_after.faces_flipped
            ),
        ));
    }

    // ---- 7. shell orientation by signed volume ----
    progress("orient_shells");
    let norm = if !seam_applied
        && (pre.inverted_shells > 0
            || faces_changed
            || split > 0
            || pinch_splits > 0
            || orient_after.faces_flipped > 0)
    {
        let s = normalize_shell_orientation(&mut mesh);
        ctl.poll()?;
        s
    } else {
        fettle_geom::NormalizeStats::default()
    };
    if norm.shells_flipped > 0 {
        mesh_dirty = true;
        actions.push(item(
            "flip_shells",
            norm.shells_flipped,
            format!(
                "Flipped {} inside-out shell(s) so their faces point outward.",
                norm.shells_flipped
            ),
        ));
    }

    // ---- 8. merge overlapping shells via kernel union ----
    progress("merge");
    let overlap_relevant = !seam_applied
        && (pre.shells > 1
            || split > 0
            || pinch_splits > 0
            || (pre.self_intersections_checked && pre.self_intersections > 0)
            || pre.non_manifold_edges > 0);
    let mut merge_groups = 0usize;
    if overlap_relevant {
        ctl.poll()?;
        merge_groups = merge_overlapping_shells(&mut mesh, opts, &mut actions, &mut warnings);
        ctl.poll()?;
    }
    let mut merge_orient = fettle_geom::OrientStats::default();
    let mut merge_norm = fettle_geom::NormalizeStats::default();
    if merge_groups > 0 {
        mesh_dirty = true;
        progress("orient_merge");
        merge_orient = orient_consistent(&mut mesh);
        ctl.poll()?;
        if merge_orient.faces_flipped > 0 {
            actions.push(item(
                "reorient_faces",
                merge_orient.faces_flipped,
                format!(
                    "Reoriented {} faces after shell merge so shared edges run in opposite directions.",
                    merge_orient.faces_flipped
                ),
            ));
        }
        merge_norm = normalize_shell_orientation(&mut mesh);
        ctl.poll()?;
        if merge_norm.shells_flipped > 0 {
            actions.push(item(
                "flip_shells",
                merge_norm.shells_flipped,
                format!(
                    "Flipped {} inside-out shell(s) after shell merge so their faces point outward.",
                    merge_norm.shells_flipped
                ),
            ));
        }
    }

    // ---- 9. validate + report ----
    progress("validate");
    let post = repair_post_diagnostics(&mesh, &pre, mesh_dirty, ctl, &diag_opts)?;
    let strict_post = strict_watertight(&post);

    let mut kernel_valid = false;
    let mut kernel_checked = false;
    let mut kernel_status;
    if opts.validate_with_kernel && mesh.tris.len() <= opts.kernel_validate_max_tris {
        kernel_checked = true;
        ctl.poll()?;
        match fettle_kernel::validate_with_volume(&mesh) {
            Ok(v) => {
                kernel_valid = true;
                kernel_status = format!("NoError (volume {v:.6})");
            }
            Err(e) => {
                kernel_valid = false;
                kernel_status = e.to_string();
                warnings.push(format!("Kernel rejected repaired mesh: {e}"));
            }
        }
        ctl.poll()?;
    } else if !opts.validate_with_kernel {
        kernel_status = "skipped (kernel validation disabled)".to_string();
    } else {
        kernel_status = "skipped (mesh above validation limit)".to_string();
    }
    if post.boundary_edges == 0 && post.non_manifold_edges == 0 && !kernel_valid && kernel_checked {
        kernel_status.push_str("; mesh is edge-watertight but kernel-invalid");
    }

    let geometry_changed = !actions.is_empty();

    // ---- build UX repair-report issues (fettle.repair-report/1) ----
    let mut issues: Vec<ReportIssue> = Vec::new();
    {
        let mut push = |category: &str,
                        severity: &str,
                        count: usize,
                        outcome: &str,
                        found: String,
                        fixed: Option<String>,
                        detail: &[(&str, serde_json::Value)]| {
            let mut d = BTreeMap::new();
            for (k, v) in detail {
                d.insert((*k).to_string(), v.clone());
            }
            issues.push(ReportIssue {
                category: category.to_string(),
                severity: severity.to_string(),
                count,
                outcome: outcome.to_string(),
                found,
                fixed,
                detail: d,
            });
        };

        if pre.boundary_edges > 0 {
            let holes = pre_holes.max(1);
            let remaining = post.boundary_edges > 0;
            let (outcome, fixed) = if !remaining {
                (
                    "fixed",
                    if filled_loops > 0 {
                        Some(format!(
                            "Fixed: filled {} ({}).",
                            plural(filled_loops, "open hole", "open holes"),
                            plural(filled_tris_added, "triangle", "triangles")
                        ))
                    } else {
                        Some(format!(
                            "Fixed: closed {} by welding/cleaning the boundary.",
                            plural(holes, "open hole", "open holes")
                        ))
                    },
                )
            } else if filled_loops > 0 {
                (
                    "partial",
                    Some(format!(
                        "Could not fix: {} open holes (blocking) — {} hole(s) filled ({} triangles added), {} boundary edges remain. Still the mesh is not watertight. Try: inspect remaining boundary loops for self-intersection or pinched rings.",
                        holes, filled_loops, filled_tris_added, post.boundary_edges
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} open holes (blocking) — hole filling did not close the boundary ({} boundary edges remain). Still the mesh is not watertight. Try: inspect boundary loops for pinched or self-intersecting rings.",
                        holes, post.boundary_edges
                    )),
                )
            };
            push(
                "open_holes",
                "blocking",
                holes,
                outcome,
                format!(
                    "Found {} (blocking) — the mesh is not closed; it cannot be sliced as one solid.",
                    plural(holes, "open hole", "open holes")
                ),
                fixed,
                &[
                    ("boundary_edges", serde_json::json!(pre.boundary_edges)),
                    ("triangles_added", serde_json::json!(filled_tris_added)),
                ],
            );
        }

        let pre_orient = pre.inconsistent_edges > 0 || pre.inverted_shells > 0;
        let post_orient = post.inconsistent_edges > 0 || post.inverted_shells > 0;
        if pre_orient || post_orient {
            let flipped_faces = count_winding_changes(&winding_ref, &mesh.tris);
            let post_faces = if post_orient {
                count_unoriented_faces(&mesh, &post)
            } else {
                0
            };
            let count = if post_orient {
                post_faces.max(1)
            } else if flipped_faces > 0 {
                flipped_faces
            } else {
                1
            };
            let face_phrase = plural(count, "flipped face", "flipped faces");
            let severity = if post_orient { "blocking" } else { "warning" };
            let progressed = orient.faces_flipped > 0
                || orient_after.faces_flipped > 0
                || norm.faces_flipped > 0
                || merge_orient.faces_flipped > 0
                || merge_norm.faces_flipped > 0;
            let (outcome, fixed) = if !post_orient {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: reoriented {}.",
                        plural(count, "face", "faces")
                    )),
                )
            } else if progressed {
                (
                    "partial",
                    Some(format!(
                        "Could not fix: {face_phrase} (blocking) — orientation repair left {} conflicting edge(s) and {} inside-out shell(s). Still inside/outside is wrong. Try: run deep repair or inspect non-orientable connections.",
                        post.inconsistent_edges, post.inverted_shells
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {face_phrase} (blocking) — winding repair made no progress; {} conflicting edge(s) and {} inside-out shell(s) remain. Still inside/outside is wrong. Try: run deep repair or inspect non-orientable connections.",
                        post.inconsistent_edges, post.inverted_shells
                    )),
                )
            };
            let found = if post_orient {
                format!(
                    "Found {face_phrase} (blocking) — faces point inward or have conflicting winding, so inside and outside are wrong."
                )
            } else {
                format!(
                    "Found {face_phrase} (warning) — faces point inward or have conflicting winding, so inside and outside are wrong."
                )
            };
            push(
                "flipped_normals",
                severity,
                count,
                outcome,
                found,
                fixed,
                &[
                    (
                        "inconsistent_edges",
                        serde_json::json!(pre.inconsistent_edges),
                    ),
                    ("inverted_shells", serde_json::json!(pre.inverted_shells)),
                    (
                        "remaining_inconsistent_edges",
                        serde_json::json!(post.inconsistent_edges),
                    ),
                    (
                        "remaining_inverted_shells",
                        serde_json::json!(post.inverted_shells),
                    ),
                    ("faces_flipped", serde_json::json!(flipped_faces)),
                ],
            );
        }

        if pre.duplicate_faces > 0 {
            let remaining = post.duplicate_faces > 0;
            let (outcome, fixed) = if !remaining {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: removed {}.",
                        plural(removed_dup, "duplicate face", "duplicate faces")
                    )),
                )
            } else if removed_dup > 0 {
                (
                    "partial",
                    Some(format!(
                        "Could not fix: {} duplicate faces (warning) — removed {} but {} remain. Still duplicate surfaces may break slicing. Try: check for coincident shells with different tessellation.",
                        pre.duplicate_faces, removed_dup, post.duplicate_faces
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} duplicate faces (warning) — no duplicate faces were removed. Still duplicate surfaces may break slicing. Try: inspect coincident faces and shell merging.",
                        pre.duplicate_faces
                    )),
                )
            };
            push(
                "duplicate_shells",
                "warning",
                pre.duplicate_faces,
                outcome,
                format!(
                    "Found {} (warning) — the same surface appears more than once.",
                    plural(pre.duplicate_faces, "duplicate face", "duplicate faces")
                ),
                fixed,
                &[("duplicate_faces", serde_json::json!(pre.duplicate_faces))],
            );
        }

        if pre.self_intersections > 0 {
            let remaining = post.self_intersections > 0;
            let (outcome, fixed) = if !remaining && seam_applied {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: resolved {} (rebuilt {}).",
                        plural(
                            pre.self_intersections,
                            "self-intersection",
                            "self-intersections"
                        ),
                        plural(seam_clusters, "seam zone", "seam zones")
                    )),
                )
            } else if !remaining && merge_groups > 0 {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: resolved {} (merged {} into single solids with boolean union).",
                        plural(
                            pre.self_intersections,
                            "self-intersection",
                            "self-intersections"
                        ),
                        plural(
                            merge_groups,
                            "overlapping shell group",
                            "overlapping shell groups"
                        )
                    )),
                )
            } else if remaining {
                if merge_groups > 0 {
                    (
                        "partial",
                        Some(format!(
                            "Could not fix: {} self-intersections (blocking) — merged {} overlapping shell group(s) but {} intersecting triangle pair(s) remain. Still the mesh is not a clean solid. Try: check for self-intersections within a single shell.",
                            pre.self_intersections, merge_groups, post.self_intersections
                        )),
                    )
                } else if post.self_intersections < pre.self_intersections {
                    // D-F14-8: a decreased pair count is partial progress.
                    (
                        "partial",
                        Some(self_intersection_residual_sentence(
                            pre.self_intersections,
                            post.self_intersections,
                        )),
                    )
                } else {
                    (
                        "unfixed",
                        Some(self_intersection_residual_sentence(
                            pre.self_intersections,
                            post.self_intersections,
                        )),
                    )
                }
            } else {
                (
                    "fixed",
                    Some("Fixed: self-intersections resolved.".to_string()),
                )
            };
            let found_pairs = pre.self_intersections;
            let remaining_pairs = post.self_intersections;
            let mut detail: Vec<(&str, serde_json::Value)> =
                vec![("intersecting_pairs", serde_json::json!(remaining_pairs))];
            if found_pairs != remaining_pairs {
                detail.push(("found_pairs", serde_json::json!(found_pairs)));
            }
            push(
                "self_intersections",
                "blocking",
                if seam_applied && !remaining {
                    found_pairs
                } else {
                    remaining_pairs
                },
                outcome,
                format!(
                    "Found {} (blocking) — faces pass through each other.",
                    plural(found_pairs, "self-intersection", "self-intersections")
                ),
                fixed,
                &detail,
            );
        }

        if pre.degenerate_triangles > 0 {
            let remaining = post.degenerate_triangles > 0;
            let degen_found = if !remaining {
                pre.degenerate_triangles.max(removed_degen)
            } else {
                pre.degenerate_triangles
            };
            let (outcome, fixed) = if !remaining {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: removed {}.",
                        plural(degen_found, "degenerate triangle", "degenerate triangles")
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} degenerate triangles (info) — {} zero-area triangles remain. Still they can confuse downstream tools. Try: inspect coordinate precision and repeated vertices.",
                        pre.degenerate_triangles, post.degenerate_triangles
                    )),
                )
            };
            push(
                "degenerate_triangles",
                "info",
                degen_found,
                outcome,
                format!(
                    "Found {} (info) — zero-area or collapsed faces.",
                    plural(degen_found, "degenerate triangle", "degenerate triangles")
                ),
                fixed,
                &[("removed", serde_json::json!(removed_degen))],
            );
        }

        if pre.non_manifold_edges > 0 {
            let remaining = post.non_manifold_edges > 0;
            let (outcome, fixed) = if !remaining {
                let mut parts: Vec<String> = Vec::new();
                if removed_nm > 0 {
                    parts.push(format!(
                        "removed {}",
                        plural(removed_nm, "fin/excess triangle", "fin/excess triangles")
                    ));
                }
                if filled_loops > 0 {
                    parts.push(format!("filled {}", plural(filled_loops, "hole", "holes")));
                }
                let detail = if parts.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", parts.join(", "))
                };
                (
                    "fixed",
                    Some(format!(
                        "Fixed: resolved {}{detail}.",
                        plural(
                            pre.non_manifold_edges,
                            "non-manifold edge",
                            "non-manifold edges"
                        )
                    )),
                )
            } else if removed_nm > 0 {
                let mut parts: Vec<String> = vec![format!(
                    "removed {}",
                    plural(removed_nm, "fin/excess triangle", "fin/excess triangles")
                )];
                if filled_loops > 0 {
                    parts.push(format!("filled {}", plural(filled_loops, "hole", "holes")));
                }
                (
                    "partial",
                    Some(format!(
                        "Could not fix: {} (blocking) — {} but {} remain. Still the mesh is not watertight. Try: resolve 3+-face edges before hole fill and re-verify the exported STL.",
                        plural(
                            pre.non_manifold_edges,
                            "non-manifold edge",
                            "non-manifold edges"
                        ),
                        parts.join(" and "),
                        plural(
                            post.non_manifold_edges,
                            "non-manifold edge",
                            "non-manifold edges"
                        )
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} non-manifold edges (blocking) — no fin/excess faces were removed ({} remain). Still the mesh is not watertight. Try: resolve 3+-face edges and re-verify the exported STL.",
                        pre.non_manifold_edges, post.non_manifold_edges
                    )),
                )
            };
            push(
                "nonmanifold_edges",
                "blocking",
                pre.non_manifold_edges,
                outcome,
                format!(
                    "Found {} (blocking) — more than two faces meet at the same edge.",
                    plural(
                        pre.non_manifold_edges,
                        "non-manifold edge",
                        "non-manifold edges"
                    )
                ),
                fixed,
                &[
                    ("removed_triangles", serde_json::json!(removed_nm)),
                    ("remaining", serde_json::json!(post.non_manifold_edges)),
                ],
            );
        }

        if pre.non_manifold_vertices > 0 {
            let remaining = post.non_manifold_vertices > 0;
            let (outcome, fixed) = if !remaining {
                {
                    let msg = if split > 0 {
                        format!(
                            "Fixed: separated {} into independent surface fans (small inward offset so the split survives STL export).",
                            plural(split, "bowtie vertex", "bowtie vertices")
                        )
                    } else {
                        format!(
                            "Fixed: resolved {}.",
                            plural(
                                pre.non_manifold_vertices,
                                "non-manifold vertex",
                                "non-manifold vertices"
                            )
                        )
                    };
                    ("fixed", Some(msg))
                }
            } else if split > 0 {
                (
                    "partial",
                    Some(format!(
                        "Could not fix: {} non-manifold vertices (blocking) — separated {} of {}; {} still {} touching fans after export. Still the exported mesh is not watertight. Try: inspect the remaining bowtie vertices and re-run repair.",
                        pre.non_manifold_vertices,
                        split,
                        pre.non_manifold_vertices,
                        post.non_manifold_vertices,
                        if post.non_manifold_vertices == 1 {
                            "has"
                        } else {
                            "have"
                        }
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} non-manifold vertices (blocking) — fans were not separated ({} remain). Still the exported mesh is not watertight. Try: inspect bowtie vertex fans and re-run repair.",
                        pre.non_manifold_vertices, post.non_manifold_vertices
                    )),
                )
            };
            push(
                "nonmanifold_vertices",
                "blocking",
                pre.non_manifold_vertices,
                outcome,
                format!(
                    "Found {} (blocking) — two surface sheets touch at one vertex (bowtie).",
                    plural(
                        pre.non_manifold_vertices,
                        "non-manifold vertex",
                        "non-manifold vertices"
                    )
                ),
                fixed,
                &[
                    ("separated", serde_json::json!(split)),
                    ("remaining", serde_json::json!(post.non_manifold_vertices)),
                ],
            );
        }

        if pre.shells > 1 {
            let shells_before = pre.shells;
            let shells_after = post.shells;
            if shells_after < shells_before && shells_after > 0 {
                let mut cleanup: Vec<&str> = Vec::new();
                if merge_groups > 0 {
                    cleanup.push("merged overlapping shells via boolean union");
                }
                if removed_dangling > 0 {
                    cleanup.push("removed isolated single-triangle flakes");
                }
                if pinch_splits > 0 {
                    cleanup.push("separated pinched sheets");
                }
                if cleanup.is_empty() {
                    cleanup.push("cleaned up shell fragments");
                }
                push(
                    "disconnected_pieces",
                    "warning",
                    shells_before - shells_after,
                    "fixed",
                    format!(
                        "Found {} (warning) — separate shells in one file; may be intentional.",
                        plural(
                            shells_before,
                            "overlapping/disconnected piece",
                            "overlapping/disconnected pieces"
                        )
                    ),
                    Some(format!(
                        "Fixed: {}; {} remain.",
                        cleanup.join(" and "),
                        plural(shells_after, "shell", "shells")
                    )),
                    &[
                        ("shells_before", serde_json::json!(shells_before)),
                        ("shells_after", serde_json::json!(shells_after)),
                    ],
                );
            } else {
                push(
                    "disconnected_pieces",
                    "warning",
                    shells_before,
                    "unchanged",
                    format!(
                        "Found {} (warning) — separate shells in one file; may be intentional.",
                        plural(shells_before, "disconnected piece", "disconnected pieces")
                    ),
                    Some(format!(
                        "Left unchanged: {} (warning) — removing them could delete intended parts.",
                        plural(shells_before, "disconnected piece", "disconnected pieces")
                    )),
                    &[("shells", serde_json::json!(shells_before))],
                );
            }
        }

        if pre.loose_vertices > 0 {
            let remaining = post.loose_vertices > 0;
            let (outcome, fixed) = if !remaining {
                (
                    "fixed",
                    Some(format!(
                        "Fixed: removed {}.",
                        plural(
                            wstats.loose_input_vertices,
                            "loose vertex",
                            "loose vertices"
                        )
                    )),
                )
            } else {
                (
                    "unfixed",
                    Some(format!(
                        "Could not fix: {} loose vertices (info) — {} remain. Still they can confuse downstream tools. Try: remove unreferenced vertices.",
                        pre.loose_vertices, post.loose_vertices
                    )),
                )
            };
            push(
                "loose_vertices",
                "info",
                pre.loose_vertices,
                outcome,
                format!(
                    "Found {} (info) — vertices not used by any triangle.",
                    plural(pre.loose_vertices, "loose vertex", "loose vertices")
                ),
                fixed,
                &[("removed", serde_json::json!(wstats.loose_input_vertices))],
            );
        }

        if pre.scale_warning {
            push(
                "wrong_scale",
                "warning",
                1,
                "flagged",
                "Found 1 wrong unit scale (warning) — the model is ~1000x too small/large for mm; check before slicing.".to_string(),
                Some("Flagged: wrong unit scale — nothing was rescaled; verify the file's units (metres vs inches).".to_string()),
                &[(
                    "unit_warning",
                    serde_json::json!(pre.unit_warning.clone().unwrap_or_default()),
                )],
            );
        }
    }

    // Advisory wall-thickness check (never blocking, never auto-fixed). Runs
    // on a closed, consistently wound, positive-volume repaired mesh; vertex-only
    // non-manifold pins are allowed (D-F14-10). Skips wrong-scale files.
    if let Some(threshold_mm) = opts.wall_thickness_mm
        && !pre.scale_warning
        && thickness_ready(&post)
    {
        progress("thickness");
        ctl.poll()?;
        let Some(tr) =
            thickness::check_wall_thickness_with_control(&mesh, threshold_mm, &|| ctl.running())
        else {
            return Err(ctl.should_stop().unwrap_or(RepairStop::Cancelled));
        };
        ctl.poll()?;
        if tr.flagged {
            let areas = tr.thin_areas.max(1);
            let min = tr.min_thickness_mm.unwrap_or(0.0);
            let label = if areas == 1 {
                "thin-wall area"
            } else {
                "thin-wall areas"
            };
            let mut d = BTreeMap::new();
            d.insert("areas".to_string(), serde_json::json!(areas));
            d.insert(
                "min_thickness_mm".to_string(),
                serde_json::json!((min * 1000.0).round() / 1000.0),
            );
            d.insert("threshold_mm".to_string(), serde_json::json!(threshold_mm));
            issues.push(ReportIssue {
                category: "thin_walls".to_string(),
                severity: "warning".to_string(),
                count: areas,
                outcome: "unchanged".to_string(),
                found: format!(
                    "Found {areas} {label} (warning) — thinnest wall {min:.2} mm, below the {threshold_mm:.2} mm threshold; the print may be fragile or fail."
                ),
                fixed: None,
                detail: d,
            });
        }
    }

    // D-F8-3 invariant: never report `issues_remaining == 0` with a
    // non-watertight mesh. The pre-conditioned issue blocks above cover every
    // pre-existing defect; this guard catches any residue introduced by a
    // repair pass (e.g. a new boundary, non-manifold edge or degenerate face)
    // that has no pre-repair counterpart to attach an issue to.
    if !strict_post
        && !issues
            .iter()
            .any(|i| i.outcome == "partial" || i.outcome == "unfixed")
        && let Some(issue) = residual_post_issue(&mesh, &post)
    {
        issues.push(issue);
    }

    let legacy_issues: Vec<RepairItem> = issues
        .iter()
        .map(|i| {
            let code = match i.category.as_str() {
                "open_holes" => "open_boundary",
                "flipped_normals" => "orientation",
                "duplicate_shells" => "duplicate_faces",
                "self_intersections" => "self_intersection",
                "degenerate_triangles" => "degenerate_triangles",
                "nonmanifold_edges" => "non_manifold_edge",
                "nonmanifold_vertices" => "non_manifold_vertex",
                "disconnected_pieces" => "multiple_shells",
                "loose_vertices" => "loose_vertices",
                "wrong_scale" => "wrong_scale",
                _ => "issue",
            };
            item(code, i.count, i.found.clone())
        })
        .collect();
    let issues_fixed_count = issues.iter().filter(|i| i.outcome == "fixed").count();
    let issues_remaining_count = issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .count();
    let issues_flagged_count = issues.iter().filter(|i| i.outcome == "flagged").count();
    let warnings_count = issues.iter().filter(|i| i.outcome == "unchanged").count();
    // D9: advisory unchanged entries are warnings, not issues. Arithmetic:
    // issues_found = fixed + partial + unfixed + flagged.
    let issues_found_count = issues_fixed_count + issues_remaining_count + issues_flagged_count;
    let strict_pre = strict_watertight(&pre);
    let mut notes: Vec<ReportNote> = Vec::new();
    sync_self_intersection_disclosure(&mut notes, &post);
    let partial_progress = issues.iter().any(|i| i.outcome == "partial");
    let progressed = issues_fixed_count > 0 || partial_progress;
    let status = if issues_remaining_count > 0 {
        if progressed {
            "partially_repaired".to_string()
        } else {
            "could_not_repair".to_string()
        }
    } else if strict_post {
        if issues_fixed_count > 0 {
            "repaired".to_string()
        } else if issues_flagged_count > 0 {
            "flagged".to_string()
        } else if issues_found_count == 0 && warnings_count == 0 {
            "clean".to_string()
        } else {
            "checked".to_string()
        }
    } else if progressed {
        "partially_repaired".to_string()
    } else {
        "could_not_repair".to_string()
    };

    let report = RepairReport {
        schema: "fettle.repair-report/1".to_string(),
        file: None,
        command: None,
        combine: None,
        notes,
        input: ReportInput {
            triangles: input.tris.len(),
            watertight: strict_pre,
            volume_mm3: pre.volume,
        },
        result: ReportResult {
            status: status.clone(),
            triangles: mesh.tris.len(),
            watertight: strict_post,
            volume_mm3: post.volume,
            issues_found: issues_found_count,
            issues_fixed: issues_fixed_count,
            issues_remaining: issues_remaining_count,
            warnings: warnings_count,
            simplify: None,
        },
        issues,
        issues_found: legacy_issues,
        verdict: status,
        actions_taken: actions,
        warnings,
        triangles_before: input.tris.len(),
        triangles_after: mesh.tris.len(),
        volume_before: pre.volume,
        volume_after: post.volume,
        geometry_changed,
        kernel_valid,
        kernel_checked,
        kernel_status,
        pre,
        post,
        deep: None,
    };
    ctl.poll()?;
    Ok(RepairOutcome { mesh, report })
}

/// Count faces involved in residual orientation defects (unit: faces, D11):
/// the faces whose own winding conflicts on the most edges (or all incident
/// faces when no face dominates) plus faces in inside-out shells. Used for the
/// blocking residual `flipped_normals` issue count.
pub fn count_unoriented_faces(mesh: &Mesh, post: &Diagnostics) -> usize {
    let mut flagged: FxHashSet<u32> = FxHashSet::default();
    let n_tris = mesh.tris.len();
    let n_verts = mesh.positions.len();
    let diag = mesh.bbox().diagonal();
    let area_eps = diag * diag * 1e-12;
    let mut active = vec![true; n_tris];
    for (fi, t) in mesh.tris.iter().enumerate() {
        active[fi] = t[0] != t[1]
            && t[1] != t[2]
            && t[0] != t[2]
            && (t[0] as usize) < n_verts
            && (t[1] as usize) < n_verts
            && (t[2] as usize) < n_verts
            && mesh.triangle_area(*t) > area_eps;
    }
    if post.inconsistent_edges > 0 {
        let edges = fettle_geom::build_edges_masked(mesh, Some(&active));
        let mut conflict_count: FxHashMap<u32, usize> = FxHashMap::default();
        for g in edge_groups(&edges) {
            if g.len() == 2 && g[0].face != g[1].face && g[0].dir == g[1].dir {
                for r in g {
                    *conflict_count.entry(r.face).or_insert(0) += 1;
                }
            }
        }
        let strong: Vec<u32> = conflict_count
            .iter()
            .filter(|(_, n)| **n >= 2)
            .map(|(&f, _)| f)
            .collect();
        if strong.is_empty() {
            for f in conflict_count.keys() {
                flagged.insert(*f);
            }
        } else {
            for f in strong {
                flagged.insert(f);
            }
        }
    }
    if post.inverted_shells > 0 {
        // Flag only parity-mismatched shells (negative at even depth), not
        // legitimate negative-volume cavities (D-F13-8).
        let edges = build_edges_masked(mesh, Some(&active));
        let (ncomp, comp_of) = face_components_masked_with_edges(mesh, Some(&active), &edges);
        let nesting = shell_nesting_for_components(mesh, Some(&active), &comp_of, ncomp, &edges);
        let wrong: Vec<bool> = nesting
            .iter()
            .map(|s| (s.closed && s.inverted) || (!s.closed && s.volume < 0.0))
            .collect();
        for (fi, &c) in comp_of.iter().enumerate() {
            if active[fi] && c != u32::MAX && wrong.get(c as usize).copied().unwrap_or(false) {
                flagged.insert(fi as u32);
            }
        }
    }
    flagged.len()
}

/// Last-resort honest blocking issue when the repaired mesh fails the strict
/// watertight check but no pre-conditioned issue block produced a remaining
/// entry (D-F8-3 invariant).
fn residual_post_issue(mesh: &Mesh, post: &Diagnostics) -> Option<ReportIssue> {
    let (category, severity, count, found, fixed): (&str, &str, usize, String, String) = if post
        .boundary_edges
        > 0
    {
        let holes = boundary_loops(mesh).len().max(1);
        (
            "open_holes",
            "blocking",
            holes,
            format!(
                "Found {} (blocking) — the repaired mesh still has {} boundary edges and is not closed.",
                plural(holes, "open hole", "open holes"),
                post.boundary_edges
            ),
            format!(
                "Could not fix: {} (blocking) — {} boundary edges remain. Still the mesh is not watertight. Try: inspect remaining boundary loops for self-intersection or pinched rings.",
                plural(holes, "open hole", "open holes"),
                post.boundary_edges
            ),
        )
    } else if post.non_manifold_edges > 0 {
        (
            "nonmanifold_edges",
            "blocking",
            post.non_manifold_edges,
            format!(
                "Found {} (blocking) — more than two faces still meet at the same edge.",
                plural(
                    post.non_manifold_edges,
                    "non-manifold edge",
                    "non-manifold edges"
                )
            ),
            format!(
                "Could not fix: {} (blocking) — {} remain. Still the mesh is not watertight. Try: resolve 3+-face edges and re-verify the exported mesh.",
                plural(
                    post.non_manifold_edges,
                    "non-manifold edge",
                    "non-manifold edges"
                ),
                post.non_manifold_edges
            ),
        )
    } else if post.non_manifold_vertices > 0 {
        (
            "nonmanifold_vertices",
            "blocking",
            post.non_manifold_vertices,
            format!(
                "Found {} (blocking) — two surface sheets still touch at one vertex (bowtie).",
                plural(
                    post.non_manifold_vertices,
                    "non-manifold vertex",
                    "non-manifold vertices"
                )
            ),
            format!(
                "Could not fix: {} (blocking) — {} remain. Still the mesh is not watertight. Try: inspect bowtie vertex fans and re-run repair.",
                plural(
                    post.non_manifold_vertices,
                    "non-manifold vertex",
                    "non-manifold vertices"
                ),
                post.non_manifold_vertices
            ),
        )
    } else if post.degenerate_triangles > 0 {
        (
            "degenerate_triangles",
            "info",
            post.degenerate_triangles,
            format!(
                "Found {} (info) — zero-area or collapsed faces remain after repair.",
                plural(
                    post.degenerate_triangles,
                    "degenerate triangle",
                    "degenerate triangles"
                )
            ),
            format!(
                "Could not fix: {} (info) — {} remain. Still they can confuse downstream tools. Try: inspect coordinate precision and repeated vertices.",
                plural(
                    post.degenerate_triangles,
                    "degenerate triangle",
                    "degenerate triangles"
                ),
                post.degenerate_triangles
            ),
        )
    } else if post.inconsistent_edges > 0 || post.inverted_shells > 0 {
        let faces = count_unoriented_faces(mesh, post).max(1);
        (
            "flipped_normals",
            "blocking",
            faces,
            format!(
                "Found {} (blocking) — faces point inward or have conflicting winding, so inside and outside are wrong.",
                plural(faces, "flipped face", "flipped faces")
            ),
            format!(
                "Could not fix: {} (blocking) — {} conflicting edge(s) and {} inside-out shell(s) remain after repair. Still inside/outside is wrong. Try: run deep repair or inspect non-orientable connections.",
                plural(faces, "flipped face", "flipped faces"),
                post.inconsistent_edges,
                post.inverted_shells
            ),
        )
    } else if post.volume <= 0.0 {
        (
                "flipped_normals",
                "blocking",
                1,
                "Found 1 flipped face (blocking) — the repaired mesh has non-positive signed volume, so it is inside-out or empty.".to_string(),
                "Could not fix: 1 flipped face (blocking) — the repaired mesh is inside-out or empty. Try: check shell orientation.".to_string(),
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
        detail: BTreeMap::new(),
    })
}

fn tris_share_vertex(a: [u32; 3], b: [u32; 3]) -> bool {
    a.iter().any(|v| b.contains(v))
}

fn tri_positions(mesh: &Mesh, t: [u32; 3]) -> Option<[fettle_geom::Vec3; 3]> {
    Some([
        *mesh.positions.get(t[0] as usize)?,
        *mesh.positions.get(t[1] as usize)?,
        *mesh.positions.get(t[2] as usize)?,
    ])
}

fn tri_pair_conflicts(mesh: &Mesh, a: [u32; 3], b: [u32; 3]) -> bool {
    if tris_share_vertex(a, b) {
        return false;
    }
    let (Some(pa), Some(pb)) = (tri_positions(mesh, a), tri_positions(mesh, b)) else {
        return false;
    };
    tri_tri_intersect(pa, pb)
}

/// Count geometric conflicts of a candidate fill patch against the old mesh
/// (BVH), previously accepted patches, and within the candidate itself.
fn patch_geometry_conflicts(
    index: Option<&TriangleIndex>,
    mesh: &Mesh,
    accepted: &[[u32; 3]],
    candidate: &[[u32; 3]],
) -> usize {
    let mut conflicts = 0usize;
    for &t in candidate {
        if let Some(idx) = index {
            conflicts += idx.count_intersections(mesh, t);
        }
        for &a in accepted {
            if tri_pair_conflicts(mesh, t, a) {
                conflicts += 1;
            }
        }
    }
    for i in 0..candidate.len() {
        for j in (i + 1)..candidate.len() {
            if tri_pair_conflicts(mesh, candidate[i], candidate[j]) {
                conflicts += 1;
            }
        }
    }
    conflicts
}

/// Face keys (sorted vertex triples) for the current mesh.
fn face_key_set(mesh: &Mesh) -> FxHashSet<[u32; 3]> {
    mesh.tris.iter().map(|t| sorted_tri(*t)).collect()
}

/// Reject a hole-fill patch that would recreate a defect: a duplicate face
/// (same sorted vertex triple), or any edge that would end up with more than
/// two incident faces, except the winding-balanced degree-4 pinch (an existing
/// interior edge used by two opposite-winding fill triangles) which the pinch
/// split pass immediately separates into two sheets. A blind rejection here
/// would leave tiny holes open forever when no chord-free triangulation exists.
fn fill_patch_is_valid(
    tris: &[[u32; 3]],
    edge_counts: &FxHashMap<u64, u32>,
    face_keys: &FxHashSet<[u32; 3]>,
) -> bool {
    let mut used: FxHashMap<u64, u32> = FxHashMap::default();
    for t in tris {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            return false;
        }
        if face_keys.contains(&sorted_tri(*t)) {
            return false;
        }
        for k in 0..3 {
            let key = edge_key_u64(t[k], t[(k + 1) % 3]);
            let add = used.entry(key).or_insert(0);
            *add += 1;
            if *add > 2 {
                return false;
            }
        }
    }
    for (key, add) in used {
        let existing = edge_counts.get(&key).copied().unwrap_or(0);
        let total = existing + add;
        // A closed fill patch gives every touched edge exactly two incident
        // faces: loop boundary edge (1 existing + 1 fill) or new interior
        // diagonal (0 + 2). The only allowed exception is a winding-balanced
        // degree-4 pinch on an existing interior edge (2 + 2), separated by
        // the pinch-split pass. Fewer than 2 leaves an open boundary; 3 is
        // non-manifold; both are rejected.
        let balanced_pinch = existing == 2 && add == 2;
        if total != 2 && !balanced_pinch {
            return false;
        }
    }
    true
}

/// Remove zero-volume dangling fragments: isolated single-triangle flakes
/// (all three edges boundary) and closed two-face duplicate "pillows" (two
/// faces sharing all three edges, enclosing no volume). Such fragments enclose
/// no solid; leaving a flake makes hole filling close it with an
/// opposite-winding duplicate face, and a pillow is a duplicated surface pair
/// with no interior. Bounded single pass, deterministic.
fn remove_dangling_faces(mesh: &mut Mesh, ctl: &RepairControl<'_>) -> Result<usize, RepairStop> {
    ctl.poll()?;
    let edges = build_edges(mesh);
    ctl.poll()?;
    let n = mesh.tris.len();
    let mut boundary_edges = vec![0u8; n];
    let mut edges_seen = vec![0u8; n];
    let mut partner = vec![u32::MAX; n];
    let mut partner_consistent = vec![true; n];
    for g in edge_groups(&edges) {
        match g.len() {
            1 => boundary_edges[g[0].face as usize] += 1,
            2 => {
                let (f0, f1) = (g[0].face, g[1].face);
                if f0 == f1 {
                    continue;
                }
                for (f, other) in [(f0, f1), (f1, f0)] {
                    let fi = f as usize;
                    if edges_seen[fi] == 0 {
                        partner[fi] = other;
                    } else if partner[fi] != other {
                        partner_consistent[fi] = false;
                    }
                    edges_seen[fi] += 1;
                }
            }
            _ => {}
        }
    }
    let before = n;
    let mut remove = vec![false; n];
    for fi in 0..n {
        let isolated_flake = boundary_edges[fi] == 3;
        let p = partner[fi];
        let two_face_pillow = edges_seen[fi] == 3
            && boundary_edges[fi] == 0
            && partner_consistent[fi]
            && p != u32::MAX
            && (p as usize) < n
            && sorted_tri(mesh.tris[fi]) == sorted_tri(mesh.tris[p as usize]);
        remove[fi] = isolated_flake || two_face_pillow;
    }
    let mut i = 0usize;
    mesh.tris.retain(|_| {
        let keep = !remove[i];
        i += 1;
        keep
    });
    ctl.poll()?;
    Ok(before - mesh.tris.len())
}

/// Remove faces on non-manifold edges (edges with >2 incident faces).
/// First pass removes fin triangles (faces with >=2 boundary edges hanging off
/// a non-manifold edge); if that cannot resolve an edge, keep the best
/// opposite-winding pair and drop the rest.
fn remove_non_manifold_faces(
    mesh: &mut Mesh,
    ctl: &RepairControl<'_>,
) -> Result<usize, RepairStop> {
    let mut total_removed = 0usize;
    for _round in 0..16 {
        ctl.poll()?;
        let edges = build_edges(mesh);
        ctl.poll()?;
        let mut any_nm = false;
        for g in edge_groups(&edges) {
            if g.len() > 2 {
                any_nm = true;
                break;
            }
        }
        if !any_nm {
            break;
        }
        let n = mesh.tris.len();
        let mut boundary_count = vec![0u32; n];
        let mut on_nm = vec![false; n];
        for g in edge_groups(&edges) {
            if g.len() == 1 {
                boundary_count[g[0].face as usize] += 1;
            } else if g.len() > 2 {
                for r in g {
                    on_nm[r.face as usize] = true;
                }
            }
        }
        let mut remove = vec![false; n];
        let mut candidates = 0usize;
        for f in 0..n {
            if on_nm[f] && boundary_count[f] >= 2 {
                remove[f] = true;
                candidates += 1;
            }
        }
        if candidates == 0 {
            // Keep the best pair on each non-manifold edge.
            for g in edge_groups(&edges) {
                if g.len() <= 2 {
                    continue;
                }
                let mut recs: Vec<_> = g
                    .iter()
                    .copied()
                    .filter(|r| !remove[r.face as usize])
                    .collect();
                if recs.len() <= 2 {
                    continue;
                }
                // Prefer an opposite-direction pair, then largest area.
                recs.sort_by(|a, b| {
                    let area = |f: u32| mesh.triangle_area(mesh.tris[f as usize]);
                    area(b.face).total_cmp(&area(a.face))
                });
                let mut keep = [u32::MAX; 2];
                'pick: for i in 0..recs.len() {
                    for j in (i + 1)..recs.len() {
                        if recs[i].dir != recs[j].dir && recs[i].face != recs[j].face {
                            keep = [recs[i].face, recs[j].face];
                            break 'pick;
                        }
                    }
                }
                if keep[0] == u32::MAX {
                    keep = [recs[0].face, recs[1].face];
                }
                for r in recs {
                    if r.face != keep[0] && r.face != keep[1] {
                        remove[r.face as usize] = true;
                    }
                }
            }
        }
        let before = mesh.tris.len();
        let mut i = 0usize;
        mesh.tris.retain(|_| {
            let keep = !remove[i];
            i += 1;
            keep
        });
        let removed = before - mesh.tris.len();
        if removed == 0 {
            break;
        }
        total_removed += removed;
        ctl.poll()?;
    }
    Ok(total_removed)
}

fn submesh_for_faces(mesh: &Mesh, faces: &[u32]) -> Mesh {
    let mut remap: FxHashMap<u32, u32> = FxHashMap::default();
    let mut positions = Vec::new();
    let mut tris = Vec::with_capacity(faces.len());
    for &fi in faces {
        let t = mesh.tris[fi as usize];
        let mut nt = [0u32; 3];
        for k in 0..3 {
            let old = t[k];
            let new = *remap.entry(old).or_insert_with(|| {
                let id = positions.len() as u32;
                positions.push(mesh.positions[old as usize]);
                id
            });
            nt[k] = new;
        }
        tris.push(nt);
    }
    Mesh { positions, tris }
}

fn merge_overlapping_shells(
    mesh: &mut Mesh,
    opts: &RepairOptions,
    actions: &mut Vec<RepairItem>,
    warnings: &mut Vec<String>,
) -> usize {
    if mesh.tris.len() > opts.overlap_merge_max_tris {
        return 0;
    }
    let (ncomp, comp_of) = face_components(mesh);
    if ncomp <= 1 {
        return 0;
    }
    let pairs = find_intersecting_pairs(mesh, None, 20_000);
    if pairs.is_empty() {
        return 0;
    }
    let mut parent: Vec<u32> = (0..ncomp as u32).collect();
    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        while parent[x as usize] != x {
            let p = parent[x as usize];
            parent[x as usize] = parent[p as usize];
            x = p;
        }
        x
    }
    let mut any_cross = false;
    for &(fa, fb) in &pairs {
        let ca = comp_of[fa as usize];
        let cb = comp_of[fb as usize];
        if ca != u32::MAX && cb != u32::MAX && ca != cb {
            let ra = find(&mut parent, ca);
            let rb = find(&mut parent, cb);
            if ra != rb {
                parent[rb as usize] = ra;
            }
            any_cross = true;
        }
    }
    if !any_cross {
        return 0;
    }
    let mut comps: Vec<Vec<u32>> = vec![Vec::new(); ncomp];
    for (fi, &c) in comp_of.iter().enumerate() {
        if c != u32::MAX {
            comps[c as usize].push(fi as u32);
        }
    }
    let mut groups: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for c in 0..ncomp as u32 {
        let r = find(&mut parent, c);
        groups.entry(r).or_default().push(c);
    }
    let mut replacements: Vec<Mesh> = Vec::new();
    let mut merged_groups = 0usize;
    for (_root, comp_ids) in groups {
        if comp_ids.len() == 1 {
            let c = comp_ids[0] as usize;
            replacements.push(submesh_for_faces(mesh, &comps[c]));
            continue;
        }
        let subs: Vec<Mesh> = comp_ids
            .iter()
            .map(|&c| submesh_for_faces(mesh, &comps[c as usize]))
            .collect();
        match fettle_kernel::union_all(&subs) {
            Ok((merged, _vol)) => {
                replacements.push(merged);
                merged_groups += 1;
            }
            Err(e) => {
                warnings.push(format!(
                    "Could not merge {} overlapping shells with the kernel ({}); kept them separate.",
                    subs.len(),
                    e
                ));
                replacements.extend(subs);
            }
        }
    }
    if merged_groups == 0 {
        return 0;
    }
    // Reassemble the mesh from replacement shells.
    let mut positions = Vec::new();
    let mut tris = Vec::new();
    for sub in &replacements {
        let base = positions.len() as u32;
        positions.extend_from_slice(&sub.positions);
        for t in &sub.tris {
            tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
    }
    *mesh = Mesh { positions, tris };
    actions.push(item(
        "merge_overlapping_shells",
        merged_groups,
        format!(
            "Merged {} group(s) of overlapping shells into single solids with boolean union.",
            merged_groups
        ),
    ));
    merged_groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::Vec3;

    fn box_mesh(origin: Vec3, size: Vec3) -> Mesh {
        let p = |x: f64, y: f64, z: f64| origin + Vec3::new(x * size.x, y * size.y, z * size.z);
        let positions = vec![
            p(0., 0., 0.),
            p(1., 0., 0.),
            p(1., 1., 0.),
            p(0., 1., 0.),
            p(0., 0., 1.),
            p(1., 0., 1.),
            p(1., 1., 1.),
            p(0., 1., 1.),
        ];
        let tris = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        Mesh { positions, tris }
    }

    fn soup(m: &Mesh) -> Mesh {
        let mut positions = Vec::with_capacity(m.tris.len() * 3);
        let mut tris = Vec::with_capacity(m.tris.len());
        for t in &m.tris {
            let b = positions.len() as u32;
            positions.push(m.positions[t[0] as usize]);
            positions.push(m.positions[t[1] as usize]);
            positions.push(m.positions[t[2] as usize]);
            tris.push([b, b + 1, b + 2]);
        }
        Mesh { positions, tris }
    }

    #[test]
    fn clean_box_is_untouched() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let out = repair(&soup(&b));
        assert!(
            out.report.actions_taken.is_empty(),
            "{:?}",
            out.report.actions_taken
        );
        assert_eq!(out.report.verdict, "clean");
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn fills_deleted_face() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        b.tris.remove(1); // remove one top triangle
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "fill_holes")
        );
        // One boundary loop expected.
        let loops = boundary_loops(&weld_exact(&soup(&b)).0);
        assert_eq!(loops.len(), 1);
    }

    #[test]
    fn fills_square_hole() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        b.tris.remove(1);
        b.tris.remove(0); // whole top face gone
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn fixes_flipped_faces_and_shells() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mut f = b.clone();
        f.tris[0].swap(1, 2);
        let out = repair(&soup(&f));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);

        let mut inv = b.clone();
        for t in &mut inv.tris {
            t.swap(1, 2);
        }
        let out = repair(&soup(&inv));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn removes_duplicate_shell() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mut d = b.clone();
        d.tris.extend_from_slice(&b.tris);
        let out = repair(&soup(&d));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn removes_nonmanifold_fin() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let fin_v = b.positions.len() as u32;
        b.positions.push(Vec3::new(15.0, 5.0, 5.0));
        // Edge (0,1) is shared by faces 0 ([0,2,1]) and 4 ([0,1,5]); add fin.
        b.tris.push([1, 0, fin_v]);
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn splits_bowtie_vertex() {
        let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::splat(10.0), Vec3::splat(10.0)); // touches a at (10,10,10)
        let mut m = a.clone();
        let base = a.positions.len() as u32;
        m.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let out = repair(&soup(&m));
        assert_eq!(out.report.post.non_manifold_vertices, 0);
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        // The bounded durable split moves one corner slightly inward (0.25x
        // base eps = diag * 2.5e-5, f32-round-trip validated).
        assert!(
            (out.report.volume_after - 2000.0).abs() < 1.0,
            "{}",
            out.report.volume_after
        ); // 0.008%
        // Round-trip regression (D6): export to binary STL, re-read, and verify
        // the split survives STL welding under the strict watertight definition.
        let bytes = fettle_io::stl::write_binary(&out.mesh);
        let re = fettle_io::stl::read(&bytes).unwrap();
        let d = fettle_geom::diagnose(&re);
        assert_eq!(
            d.non_manifold_vertices, 0,
            "bowtie re-merged after STL round-trip"
        );
        assert_eq!(d.non_manifold_edges, 0);
        assert_eq!(d.boundary_edges, 0);
        assert_eq!(d.inconsistent_edges, 0);
        assert_eq!(d.degenerate_triangles, 0);
        assert!(d.volume > 0.0);
        assert!(strict_watertight(&d), "{d:?}");
    }

    #[test]
    fn strict_watertight_rejects_nonmanifold_vertices_and_negative_volume() {
        let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::splat(10.0), Vec3::splat(10.0));
        let mut m = a.clone();
        let base = a.positions.len() as u32;
        m.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let d = fettle_geom::diagnose(&m);
        assert_eq!(d.non_manifold_vertices, 1);
        assert!(!strict_watertight(&d));
        let mut neg = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        for t in &mut neg.tris {
            t.swap(1, 2);
        }
        let dn = fettle_geom::diagnose(&neg);
        assert!(dn.volume < 0.0);
        assert!(!strict_watertight(&dn));
    }

    #[test]
    fn merges_overlapping_boxes() {
        let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::new(5.0, 2.0, 3.0), Vec3::splat(10.0));
        let mut m = a.clone();
        let base = a.positions.len() as u32;
        m.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let out = repair(&soup(&m));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1720.0).abs() < 1e-4);
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "merge_overlapping_shells")
        );
    }

    #[test]
    fn self_intersection_residual_copy_contract() {
        assert_eq!(
            self_intersection_residual_sentence(785, 785),
            "Could not fix: 785 self-intersections (blocking) — repair left all 785 intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
        );
        assert_eq!(
            self_intersection_residual_sentence(900, 100),
            "Could not fix: 100 self-intersections (blocking) — 800 of 900 intersecting triangle pairs resolved; 100 remain. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
        );
        assert_eq!(
            self_intersection_residual_sentence(785, 1037),
            "Could not fix: 785 found, 1037 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair."
        );
    }
    fn expected_post(input: &Mesh, opts: &RepairOptions) -> Diagnostics {
        let (welded, _) = weld_exact(input);
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let mut want =
            topology::diagnose_welded_polled(&welded, &ctl, &repair_diagnose_options(opts))
                .expect("recompute post diagnostics");
        want.input_vertices = welded.positions.len();
        want.loose_vertices = 0;
        want
    }

    fn assert_same_diagnostics(label: &str, got: &Diagnostics, want: &Diagnostics) {
        assert_eq!(
            serde_json::to_value(got).unwrap(),
            serde_json::to_value(want).unwrap(),
            "{label}: post diagnostics must be field-identical to recompute"
        );
    }

    #[test]
    fn reused_clean_post_matches_recomputed_including_checked_path() {
        let input = soup(&box_mesh(Vec3::ZERO, Vec3::splat(10.0)));
        let opts = RepairOptions {
            validate_with_kernel: false,
            ..Default::default()
        };
        let out = repair_with_options(&input, &opts);
        assert!(
            out.report.actions_taken.is_empty(),
            "{:?}",
            out.report.actions_taken
        );
        let want = expected_post(&input, &opts);
        assert!(want.self_intersections_checked);
        assert_same_diagnostics("clean checked", &out.report.post, &want);
        assert!(out.report.post.self_intersections_checked);
        assert_eq!(out.report.post.input_vertices, 8);
        assert_eq!(out.report.post.loose_vertices, 0);
    }

    #[test]
    fn reused_clean_post_matches_recomputed_on_unchecked_bound() {
        let input = soup(&box_mesh(Vec3::ZERO, Vec3::splat(10.0)));
        let opts = RepairOptions {
            validate_with_kernel: false,
            self_intersection_max_tris: 1,
            ..Default::default()
        };
        let out = repair_with_options(&input, &opts);
        assert!(out.report.actions_taken.is_empty());
        let want = expected_post(&input, &opts);
        assert!(!want.self_intersections_checked);
        assert_same_diagnostics("clean unchecked", &out.report.post, &want);
        assert!(!out.report.post.self_intersections_checked);
        assert!(
            out.report
                .notes
                .iter()
                .any(|n| n.code == "self_intersections_unchecked")
        );
    }

    #[test]
    fn reused_post_with_loose_input_vertices_matches_recomputed() {
        // A loose (unreferenced) input position makes repair emit the
        // remove_loose_vertices action, but weld_exact already removed it
        // before pre; the welded mesh is unchanged, so post is reused and
        // must still report loose_vertices=0 and the welded vertex count.
        let mut input = soup(&box_mesh(Vec3::ZERO, Vec3::splat(10.0)));
        input.positions.push(Vec3::new(99.0, 0.0, 0.0));
        let opts = RepairOptions {
            validate_with_kernel: false,
            ..Default::default()
        };
        let out = repair_with_options(&input, &opts);
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "remove_loose_vertices")
        );
        assert_eq!(out.report.pre.loose_vertices, 1);
        assert_eq!(out.report.post.loose_vertices, 0);
        let want = expected_post(&input, &opts);
        assert_same_diagnostics("loose input", &out.report.post, &want);
        assert_eq!(
            out.report.post.input_vertices,
            weld_exact(&input).0.positions.len()
        );
    }

    #[test]
    fn repair_post_diagnostics_recomputes_when_mesh_dirty() {
        let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let opts = repair_diagnose_options(&RepairOptions::default());
        let pre = topology::diagnose_welded_polled(&mesh, &ctl, &opts).unwrap();
        assert_eq!(pre.boundary_edges, 0);
        let reused = repair_post_diagnostics(&mesh, &pre, false, &ctl, &opts).unwrap();
        assert_same_diagnostics("reused helper", &reused, &pre);
        let mut changed = mesh;
        changed.tris.pop();
        let recomputed = repair_post_diagnostics(&changed, &pre, true, &ctl, &opts).unwrap();
        assert!(recomputed.boundary_edges > 0);
        assert_ne!(
            serde_json::to_value(&recomputed).unwrap(),
            serde_json::to_value(&pre).unwrap()
        );
    }

    #[test]
    fn changed_repairs_recompute_post_instead_of_reusing_pre() {
        // Fill path: pre sees an open boundary; post must see it closed.
        let mut open = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        open.tris.remove(1);
        let out = repair(&soup(&open));
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "fill_holes")
        );
        assert!(out.report.pre.boundary_edges > 0);
        assert_eq!(out.report.post.boundary_edges, 0);

        // Orientation path: pre sees inconsistent winding; post must see 0.
        let mut flipped = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        flipped.tris[0].swap(1, 2);
        let out = repair(&soup(&flipped));
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "reorient_faces")
        );
        assert!(out.report.pre.inconsistent_edges > 0);
        assert_eq!(out.report.post.inconsistent_edges, 0);
    }
}
