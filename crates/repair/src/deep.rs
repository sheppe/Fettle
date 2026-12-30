// SPDX-License-Identifier: MIT
//! Deep (iterative) repair: repeat the single-pass repair pipeline until the
//! mesh is strictly watertight, no progress is made, the round budget is
//! exhausted or the wall-clock budget is reached. A targeted sliver-collapse
//! pass removes tiny degenerate triangles left by bowtie-split offsets and
//! nearly-collinear boundary loops so the residuals can actually clear.

use crate::{
    DeepRepairOptions, DeepRepairOutcome, DeepRepairSummary, RepairControl, RepairItem,
    RepairOptions, RepairReport, RepairStop, ReportInput, ReportIssue, ReportNote, ReportResult,
    item, plural,
};
use fettle_geom::{
    DiagnoseOptions, Diagnostics, Mesh, normalize_shell_orientation, orient_consistent,
    strict_watertight, triangle_area, weld_exact,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Collapse near-degenerate (sliver) triangles by merging the endpoints of
/// their shortest edge to the midpoint. Only edges at most `3e-4 * bbox_diag`
/// are collapsed; returns the number of collapses performed. Bounded (64
/// iterations per call), deterministic, and safe on hostile/degenerate input.
/// Polls `ctl` between iterations and inside the scan so cancellation and the
/// wall-clock deadline stop it promptly.
pub(crate) fn collapse_sliver_triangles(
    mesh: &mut Mesh,
    ctl: &RepairControl<'_>,
) -> Result<usize, RepairStop> {
    let mut total = 0usize;
    for _ in 0..64 {
        ctl.poll()?;
        let diag = mesh.bbox().diagonal();
        if !diag.is_finite() || diag <= 0.0 {
            break;
        }
        let area_eps = diag * diag * 1e-12;
        let max_edge = diag * 3e-4;
        let mut found: Option<(usize, [u32; 3])> = None;
        for (fi, t) in mesh.tris.iter().enumerate() {
            if fi & 0x3fff == 0 {
                ctl.poll()?;
            }
            let n = mesh.positions.len();
            let in_range = (t[0] as usize) < n && (t[1] as usize) < n && (t[2] as usize) < n;
            if !in_range {
                continue;
            }
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                found = Some((fi, *t));
                break;
            }
            let a = mesh.positions[t[0] as usize];
            let b = mesh.positions[t[1] as usize];
            let c = mesh.positions[t[2] as usize];
            let area = triangle_area(a, b, c);
            if area.is_nan() || area <= area_eps {
                found = Some((fi, *t));
                break;
            }
        }
        let Some((fi, t)) = found else {
            break;
        };
        // Repeated-index triangle: drop it directly.
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            mesh.tris.remove(fi);
            total += 1;
            continue;
        }
        let pts = [
            mesh.positions[t[0] as usize],
            mesh.positions[t[1] as usize],
            mesh.positions[t[2] as usize],
        ];
        let mut best = (0usize, 1usize);
        let mut best_len = f64::INFINITY;
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let l = (pts[i] - pts[j]).length();
            if l < best_len {
                best_len = l;
                best = (i, j);
            }
        }
        if !(best_len.is_finite() && best_len <= max_edge) {
            // Cannot safely collapse a long edge; leave it for the regular
            // hole-fill path and let the outer round/no-progress guard decide.
            break;
        }
        let a = t[best.0];
        let b = t[best.1];
        let mid = (pts[best.0] + pts[best.1]) * 0.5;
        mesh.positions[a as usize] = mid;
        for (ti, tri) in mesh.tris.iter_mut().enumerate() {
            if ti & 0x3fff == 0 {
                ctl.poll()?;
            }
            for v in tri.iter_mut() {
                if *v == b {
                    *v = a;
                }
            }
        }
        mesh.tris
            .retain(|tri| tri[0] != tri[1] && tri[1] != tri[2] && tri[0] != tri[2]);
        total += 1;
    }
    if total > 0 {
        ctl.poll()?;
        // Compact unused vertices and merge any exact duplicates created by
        // moving collapsed vertices onto the midpoint.
        let (m, _) = weld_exact(mesh);
        ctl.poll()?;
        *mesh = m;
    }
    Ok(total)
}

type DeepSignature = (
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    usize,
    bool,
    usize,
);

fn residual_for(category: &str, post: &Diagnostics) -> Option<usize> {
    match category {
        "open_holes" => Some(post.boundary_edges),
        "flipped_normals" => Some(post.inconsistent_edges + post.inverted_shells),
        "duplicate_shells" => Some(post.duplicate_faces),
        "self_intersections" => {
            if post.self_intersections_checked {
                Some(post.self_intersections)
            } else {
                None
            }
        }
        "degenerate_triangles" => Some(post.degenerate_triangles),
        "nonmanifold_edges" => Some(post.non_manifold_edges),
        "nonmanifold_vertices" => Some(post.non_manifold_vertices),
        "loose_vertices" => Some(post.loose_vertices),
        _ => None,
    }
}

fn fixed_message(category: &str, count: usize) -> String {
    match category {
        "open_holes" => format!(
            "Fixed: closed {} during deep repair.",
            plural(count, "open hole", "open holes")
        ),
        "flipped_normals" => format!(
            "Fixed: reoriented {} during deep repair.",
            plural(count, "face", "faces")
        ),
        "duplicate_shells" => format!(
            "Fixed: removed {} during deep repair.",
            plural(count, "duplicate face", "duplicate faces")
        ),
        "self_intersections" => format!(
            "Fixed: resolved {} during deep repair.",
            plural(count, "self-intersection", "self-intersections")
        ),
        "degenerate_triangles" => format!(
            "Fixed: removed {} during deep repair.",
            plural(count, "degenerate triangle", "degenerate triangles")
        ),
        "nonmanifold_edges" => format!(
            "Fixed: resolved {} during deep repair.",
            plural(count, "non-manifold edge", "non-manifold edges")
        ),
        "nonmanifold_vertices" => format!(
            "Fixed: separated {} into independent surface fans during deep repair.",
            plural(count, "bowtie vertex", "bowtie vertices")
        ),
        "loose_vertices" => format!(
            "Fixed: removed {} during deep repair.",
            plural(count, "loose vertex", "loose vertices")
        ),
        _ => "Fixed: resolved during deep repair.".to_string(),
    }
}

fn partial_message(category: &str, count: usize, remaining: usize, post: &Diagnostics) -> String {
    match category {
        "open_holes" => format!(
            "Could not fix: {} (blocking) — {} boundary edges remain after deep repair. Still the mesh is not watertight. Try: inspect remaining boundary loops for self-intersection or pinched rings.",
            plural(count, "open hole", "open holes"),
            post.boundary_edges
        ),
        "flipped_normals" => format!(
            "Could not fix: {} (blocking) — orientation repair left {} conflicting edge(s) and {} inside-out shell(s) after deep repair. Still inside/outside is wrong. Try: inspect non-orientable connections and re-run repair.",
            plural(count, "flipped face", "flipped faces"),
            post.inconsistent_edges,
            post.inverted_shells
        ),
        "duplicate_shells" => format!(
            "Could not fix: {} (warning) — {} remain after deep repair. Still duplicate surfaces may break slicing.",
            plural(count, "duplicate face", "duplicate faces"),
            remaining
        ),
        "self_intersections" => format!(
            "Could not fix: {} (blocking) — {} intersecting pair(s) remain after deep repair. Still the mesh is not a clean solid.",
            plural(count, "self-intersection", "self-intersections"),
            remaining
        ),
        "degenerate_triangles" => format!(
            "Could not fix: {} (info) — {} zero-area triangles remain after deep repair. Still they can confuse downstream tools.",
            plural(count, "degenerate triangle", "degenerate triangles"),
            remaining
        ),
        "nonmanifold_edges" => format!(
            "Could not fix: {} (blocking) — {} remain after deep repair. Still the mesh is not watertight.",
            plural(count, "non-manifold edge", "non-manifold edges"),
            remaining
        ),
        "nonmanifold_vertices" => {
            let split = count.saturating_sub(remaining);
            if split > 0 {
                format!(
                    "Could not fix: {} non-manifold vertices (blocking) — separated {} of {}; {} still {} touching fans after export. Still the exported mesh is not watertight. Try: inspect the remaining bowtie vertices and re-run repair.",
                    count,
                    split,
                    count,
                    remaining,
                    if remaining == 1 { "has" } else { "have" }
                )
            } else {
                format!(
                    "Could not fix: {} non-manifold vertices (blocking) — fans were not separated ({} remain). Still the exported mesh is not watertight. Try: inspect bowtie vertex fans and re-run repair.",
                    count, remaining
                )
            }
        }
        "loose_vertices" => format!(
            "Could not fix: {} (info) — {} remain after deep repair.",
            plural(count, "loose vertex", "loose vertices"),
            remaining
        ),
        _ => format!(
            "Could not fix: {} issue(s) remain after deep repair.",
            remaining
        ),
    }
}

/// D-F16-10: the forced bowtie-completion gate. General and scale-free: only
/// when the mesh is closed-edge clean and consistently wound but still has
/// checked self-intersections and bowtie (vertex-only non-manifold) pins.
fn completion_gate(d: &Diagnostics) -> bool {
    d.boundary_edges == 0
        && d.non_manifold_edges == 0
        && d.inconsistent_edges == 0
        && d.degenerate_triangles == 0
        && d.duplicate_faces == 0
        && d.self_intersections_checked
        && d.self_intersections > 0
        && d.non_manifold_vertices > 0
}

/// Complete residual bowtie vertices at deep finalization when
/// [`completion_gate`] holds (D-F16-10). Splits all remaining fans with the
/// existing durable, deterministic geometry splitter, re-diagnoses with the
/// repair-budget polled diagnostician, and accepts only a fully closed strict
/// topology (NM vertices 0 and all topology counters 0). Any failure restores
/// the pre-pass mesh and diagnostics unchanged (rollback), returning `None`.
/// Residual self-intersections are recomputed honestly in `diag`; they are
/// never cleared or hidden here.
fn complete_residual_bowties_if_topology_closed(
    mesh: &mut Mesh,
    diag: &mut Diagnostics,
    diag_opts: &DiagnoseOptions,
    ctl: &RepairControl<'_>,
) -> Result<Option<usize>, RepairStop> {
    complete_residual_bowties_with(
        mesh,
        diag,
        diag_opts,
        ctl,
        fettle_geom::split_nonmanifold_vertices,
    )
}

fn complete_residual_bowties_with(
    mesh: &mut Mesh,
    diag: &mut Diagnostics,
    diag_opts: &DiagnoseOptions,
    ctl: &RepairControl<'_>,
    split: impl FnOnce(&mut Mesh) -> usize,
) -> Result<Option<usize>, RepairStop> {
    ctl.poll()?;
    if !completion_gate(diag) {
        return Ok(None);
    }
    // Rollback snapshot without duplicating the position table:
    // `split_nonmanifold_vertices` only appends new fan-copy positions and
    // rewrites triangle vertex slots; it never mutates existing positions or
    // face order. Keep the original triangle array and position length so a
    // rejected split restores both tables exactly.
    let before_pos_len = mesh.positions.len();
    let mut before_tris = mesh.tris.clone();
    let before_diag = diag.clone();
    let restore = |mesh: &mut Mesh, diag: &mut Diagnostics, tris: &mut Vec<[u32; 3]>| {
        mesh.positions.truncate(before_pos_len);
        mesh.tris = std::mem::take(tris);
        *diag = before_diag.clone();
    };
    let split_vertices = split(mesh);
    if split_vertices == 0 {
        restore(mesh, diag, &mut before_tris);
        return Ok(None);
    }
    let after = match crate::topology::diagnose_welded_polled(mesh, ctl, diag_opts) {
        Ok(d) => d,
        Err(e) => {
            restore(mesh, diag, &mut before_tris);
            return Err(e);
        }
    };
    if ctl.poll().is_err() {
        restore(mesh, diag, &mut before_tris);
        return Err(RepairStop::Cancelled);
    }
    let accepted = after.non_manifold_vertices == 0
        && after.boundary_edges == 0
        && after.non_manifold_edges == 0
        && after.inconsistent_edges == 0
        && after.degenerate_triangles == 0
        && after.duplicate_faces == 0
        && after.self_intersections_checked
        && strict_watertight(&after);
    if !accepted {
        restore(mesh, diag, &mut before_tris);
        return Ok(None);
    }
    *diag = after;
    Ok(Some(split_vertices))
}

fn patch_issues(
    issues: Vec<ReportIssue>,
    post: &Diagnostics,
    completion_splits: Option<usize>,
) -> Vec<ReportIssue> {
    let mut out = Vec::with_capacity(issues.len());
    for mut issue in issues {
        if issue.category == "disconnected_pieces"
            && issue.outcome == "fixed"
            && let (Some(before), Some(after)) = (
                issue.detail.get("shells_before").and_then(|v| v.as_u64()),
                issue.detail.get("shells_after").and_then(|v| v.as_u64()),
            )
            && before > after
            && (post.shells as u64) != after
            && (post.shells as u64) < before
        {
            let cleanup = issue
                .fixed
                .as_deref()
                .and_then(|s| s.strip_prefix("Fixed: "))
                .and_then(|s| s.rsplit_once("; ").map(|(c, _)| c.to_string()))
                .unwrap_or_else(|| "cleaned up shell fragments".to_string());
            issue.count = before as usize - post.shells;
            issue.fixed = Some(format!(
                "Fixed: {cleanup}; {} remain.",
                plural(post.shells, "shell", "shells")
            ));
            issue
                .detail
                .insert("shells_after".to_string(), serde_json::json!(post.shells));
        }
        let found_for_self = if issue.category == "self_intersections" {
            issue
                .detail
                .get("found_pairs")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(issue.count)
        } else {
            issue.count
        };
        match residual_for(&issue.category, post) {
            Some(0) => {
                if issue.category == "nonmanifold_vertices"
                    && let Some(n) = completion_splits
                {
                    issue.fixed = Some(format!(
                        "Fixed: resolved {} ({} split at completion to close topology).",
                        plural(issue.count, "non-manifold vertex", "non-manifold vertices"),
                        n
                    ));
                } else if issue.outcome == "partial" || issue.outcome == "unfixed" {
                    issue.fixed = Some(fixed_message(&issue.category, found_for_self));
                }
                issue.outcome = "fixed".to_string();
                for k in ["remaining", "boundary_edges"] {
                    if issue.detail.contains_key(k) {
                        issue.detail.insert(k.to_string(), serde_json::json!(0));
                    }
                }
                if issue.category == "self_intersections" {
                    // D-F13-9: count / intersecting_pairs are remaining pairs;
                    // preserve the pre-repair count when it differs. The seam
                    // splice contract (DR15-T2/UX §2) keeps the found count on
                    // its seam-rebuilt fixed line instead of zeroing it.
                    let seam_fixed = issue
                        .fixed
                        .as_deref()
                        .is_some_and(|s| s.contains("(rebuilt "));
                    if !seam_fixed {
                        issue.count = 0;
                    }
                    issue
                        .detail
                        .insert("intersecting_pairs".to_string(), serde_json::json!(0));
                    if found_for_self != 0 {
                        issue
                            .detail
                            .insert("found_pairs".to_string(), serde_json::json!(found_for_self));
                    }
                } else if issue.detail.contains_key("intersecting_pairs") {
                    issue
                        .detail
                        .insert("intersecting_pairs".to_string(), serde_json::json!(0));
                }
                if issue.category == "flipped_normals" {
                    for k in [
                        "inconsistent_edges",
                        "inverted_shells",
                        "remaining_inconsistent_edges",
                        "remaining_inverted_shells",
                    ] {
                        if issue.detail.contains_key(k) {
                            issue.detail.insert(k.to_string(), serde_json::json!(0));
                        }
                    }
                }
                out.push(issue);
            }
            Some(rem) => {
                if issue.outcome == "fixed" {
                    issue.outcome = "partial".to_string();
                }
                if issue.outcome == "partial" || issue.outcome == "unfixed" {
                    issue.fixed = Some(if issue.category == "self_intersections" {
                        crate::self_intersection_residual_sentence(found_for_self, rem)
                    } else {
                        partial_message(&issue.category, issue.count, rem, post)
                    });
                }
                for k in ["remaining", "boundary_edges"] {
                    if issue.detail.contains_key(k) {
                        issue.detail.insert(k.to_string(), serde_json::json!(rem));
                    }
                }
                if issue.category == "self_intersections" {
                    issue.count = rem;
                    issue
                        .detail
                        .insert("intersecting_pairs".to_string(), serde_json::json!(rem));
                    if found_for_self != rem {
                        issue
                            .detail
                            .insert("found_pairs".to_string(), serde_json::json!(found_for_self));
                    }
                } else if issue.detail.contains_key("intersecting_pairs") {
                    issue
                        .detail
                        .insert("intersecting_pairs".to_string(), serde_json::json!(rem));
                }
                if issue.category == "flipped_normals" {
                    if issue.detail.contains_key("inconsistent_edges")
                        || issue.detail.contains_key("remaining_inconsistent_edges")
                    {
                        issue.detail.insert(
                            "inconsistent_edges".to_string(),
                            serde_json::json!(post.inconsistent_edges),
                        );
                        issue.detail.insert(
                            "remaining_inconsistent_edges".to_string(),
                            serde_json::json!(post.inconsistent_edges),
                        );
                    }
                    if issue.detail.contains_key("inverted_shells")
                        || issue.detail.contains_key("remaining_inverted_shells")
                    {
                        issue.detail.insert(
                            "inverted_shells".to_string(),
                            serde_json::json!(post.inverted_shells),
                        );
                        issue.detail.insert(
                            "remaining_inverted_shells".to_string(),
                            serde_json::json!(post.inverted_shells),
                        );
                    }
                }
                out.push(issue);
            }
            None => {
                // Advisory/unchanged/flagged entries stay as they were.
                out.push(issue);
            }
        }
    }
    out
}

fn legacy_code(category: &str) -> &'static str {
    match category {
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
    }
}

/// Run the iterative deep-repair loop with default options and no progress
/// callback.
pub fn deep_repair(input: &Mesh, opts: &RepairOptions) -> DeepRepairOutcome {
    let deep = DeepRepairOptions::default();
    let mut noop = |_phase: &str, _round: usize, _done: usize, _total: usize| {};
    deep_repair_with_options(input, opts, &deep, &mut noop)
}

/// Run the iterative deep-repair loop.
///
/// `progress(phase, round, done, total)` is called with phase `"repair"`,
/// `"clean"` or `"diagnose"` and the 1-based round index; `done`/`total` are
/// the current round and the round budget. Iterates up to `max_rounds`,
/// stopping early when strict topology is clean AND checked self-intersections
/// are clean (or unchecked, D-F14-3), on a round with no progress, or when the
/// wall-clock budget is reached. The returned report describes the original
/// input and the final state; `report.deep` records the summary (including
/// `stopped`: `clean`, `no_progress`, `round_budget`, or `time_budget`).
pub fn deep_repair_with_options(
    input: &Mesh,
    opts: &RepairOptions,
    deep: &DeepRepairOptions,
    progress: &mut dyn FnMut(&str, usize, usize, usize),
) -> DeepRepairOutcome {
    let cancel = AtomicBool::new(false);
    deep_repair_with_control(input, opts, deep, progress, &cancel)
        .expect("non-cancellable deep repair cannot be cancelled")
}

/// [`deep_repair_with_options`] with a cancellation token. Returns `None`
/// when the token flips: the active round stops at the next pass boundary or
/// inner-loop poll and no partial report is produced (distinct from a failed
/// repair, which returns `Some` with an honest report). The wall-clock budget
/// is also honoured inside a round, not only between rounds.
pub fn deep_repair_with_control(
    input: &Mesh,
    opts: &RepairOptions,
    deep: &DeepRepairOptions,
    progress: &mut dyn FnMut(&str, usize, usize, usize),
    cancel: &AtomicBool,
) -> Option<DeepRepairOutcome> {
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    deep_repair_impl(input, opts, deep, progress, cancel).ok()
}

fn deep_repair_impl(
    input: &Mesh,
    opts: &RepairOptions,
    deep: &DeepRepairOptions,
    progress: &mut dyn FnMut(&str, usize, usize, usize),
    cancel: &AtomicBool,
) -> Result<DeepRepairOutcome, RepairStop> {
    let start = Instant::now();
    let diag_opts = crate::repair_diagnose_options(opts);
    let max_rounds = deep.max_rounds.max(1);
    let max_time = if deep.max_time_s.is_finite() && deep.max_time_s > 0.0 {
        deep.max_time_s
    } else {
        DeepRepairOptions::default().max_time_s
    };
    // Clamp so a hostile/huge --max-time can never overflow Instant.
    let deadline = start + Duration::from_secs_f64(max_time.clamp(1e-9, 1e9));
    let mut first_report: Option<RepairReport> = None;
    let mut last_warnings: Vec<String> = Vec::new();
    let mut actions_all: Vec<RepairItem> = Vec::new();
    let mut current: Option<Mesh> = None;
    let mut rounds = 0usize;
    let mut stopped_by_time = false;
    let mut stopped = "round_budget";
    let mut prev_sig: Option<DeepSignature> = None;
    // Intermediate rounds only need topology/geometry clearing: kernel
    // validation and wall-thickness checks are advisory and run once on the
    // final mesh below (skipping them per round keeps a pathological round
    // bounded and the cancellation poll gap short).
    let round_opts = RepairOptions {
        validate_with_kernel: false,
        wall_thickness_mm: None,
        ..opts.clone()
    };

    for round in 1..=max_rounds {
        if round > 1 && (Instant::now() >= deadline || cancel.load(Ordering::Relaxed)) {
            if cancel.load(Ordering::Relaxed) {
                return Err(RepairStop::Cancelled);
            }
            stopped_by_time = true;
            stopped = "time_budget";
            break;
        }
        progress("repair", round, round, max_rounds);
        let ctl = RepairControl::with_deadline(cancel, deadline);
        let mut pass_noop = |_: &str| {};
        let repaired = match &current {
            Some(m) => {
                crate::repair_with_deadline(m, &round_opts, &mut pass_noop, cancel, deadline)
            }
            None => {
                crate::repair_with_deadline(input, &round_opts, &mut pass_noop, cancel, deadline)
            }
        };
        let out = match repaired {
            Ok(out) => out,
            Err(RepairStop::Cancelled) => return Err(RepairStop::Cancelled),
            Err(RepairStop::TimedOut) => {
                stopped_by_time = true;
                stopped = "time_budget";
                break;
            }
        };
        let mut mesh = out.mesh;
        let report = out.report;
        actions_all.extend(report.actions_taken.iter().cloned());
        last_warnings = report.warnings.clone();
        if first_report.is_none() {
            first_report = Some(report);
        }
        rounds = round;

        progress("clean", round, round, max_rounds);
        let collapsed = match collapse_sliver_triangles(&mut mesh, &ctl) {
            Ok(c) => c,
            Err(RepairStop::Cancelled) => return Err(RepairStop::Cancelled),
            Err(RepairStop::TimedOut) => {
                current = Some(mesh);
                stopped_by_time = true;
                stopped = "time_budget";
                break;
            }
        };
        if collapsed > 0 {
            actions_all.push(item(
                "collapse_sliver_triangles",
                collapsed,
                format!(
                    "Collapsed {} tiny degenerate sliver triangle(s) by merging near-coincident edge endpoints.",
                    collapsed
                ),
            ));
            // Collapsing vertices rewrites face connectivity; restore winding
            // consistency before the final diagnostics of this round.
            let oriented = orient_consistent(&mut mesh);
            if oriented.faces_flipped > 0 {
                actions_all.push(item(
                    "reorient_faces",
                    oriented.faces_flipped,
                    format!(
                        "Reoriented {} faces after sliver cleanup so shared edges run in opposite directions.",
                        oriented.faces_flipped
                    ),
                ));
            }
            let normalized = normalize_shell_orientation(&mut mesh);
            if normalized.shells_flipped > 0 {
                actions_all.push(item(
                    "flip_shells",
                    normalized.shells_flipped,
                    format!(
                        "Flipped {} inside-out shell(s) after sliver cleanup so their faces point outward.",
                        normalized.shells_flipped
                    ),
                ));
            }
        }
        progress("diagnose", round, round, max_rounds);
        if ctl.should_stop() == Some(RepairStop::Cancelled) {
            return Err(RepairStop::Cancelled);
        }
        let diag = match crate::topology::diagnose_welded_polled(&mesh, &ctl, &diag_opts) {
            Ok(d) => d,
            Err(RepairStop::Cancelled) => return Err(RepairStop::Cancelled),
            Err(RepairStop::TimedOut) => {
                current = Some(mesh);
                stopped_by_time = true;
                stopped = "time_budget";
                break;
            }
        };
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
        let sig = (
            diag.boundary_edges,
            diag.non_manifold_edges,
            diag.non_manifold_vertices,
            diag.inconsistent_edges,
            diag.degenerate_triangles,
            diag.duplicate_faces,
            diag.triangles,
            diag.inverted_shells,
            diag.shells,
            diag.self_intersections_checked,
            diag.self_intersections,
        );
        current = Some(mesh);
        let self_checked_clean = !diag.self_intersections_checked || diag.self_intersections == 0;
        if strict_watertight(&diag) && self_checked_clean {
            stopped = "clean";
            break;
        }
        if Instant::now() >= deadline {
            stopped_by_time = true;
            stopped = "time_budget";
            break;
        }
        if prev_sig == Some(sig) && collapsed == 0 {
            stopped = "no_progress";
            break;
        }
        prev_sig = Some(sig);
    }

    // Finalisation: kernel validation and thickness are monolithic calls, so
    // poll cancellation around them and before mutating any report state.
    if cancel.load(Ordering::Relaxed) {
        return Err(RepairStop::Cancelled);
    }
    let elapsed_s = start.elapsed().as_secs_f64();
    let mut final_mesh = current.unwrap_or_else(|| input.clone());
    let have_round = first_report.is_some();
    let final_ctl = RepairControl::new(cancel);
    let mut final_diag = if have_round {
        crate::topology::diagnose_welded_polled(&final_mesh, &final_ctl, &diag_opts)
            .map_err(|_| RepairStop::Cancelled)?
    } else {
        let welded = weld_exact(&final_mesh).0;
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
        crate::topology::diagnose_welded_polled(&welded, &final_ctl, &diag_opts)
            .map_err(|_| RepairStop::Cancelled)?
    };
    // D-F16-10: deep-only finalization fallback. When topology is otherwise
    // closed (edge-manifold, consistently wound, no degenerate/duplicate
    // faces) but checked residual pairs coexist with bowtie vertices, split
    // the remaining fans so topology closes; accept only a fully validated
    // strict result, otherwise roll back. Never hides residual pairs.
    let mut completion_splits = None;
    if have_round && completion_gate(&final_diag) {
        completion_splits = complete_residual_bowties_if_topology_closed(
            &mut final_mesh,
            &mut final_diag,
            &diag_opts,
            &final_ctl,
        )?;
        if let Some(n) = completion_splits {
            actions_all.push(item(
                "complete_bowtie_splits",
                n,
                format!(
                    "Split {} to close topology; intersecting pairs remain blocking.",
                    plural(n, "remaining bowtie vertex", "remaining bowtie vertices")
                ),
            ));
        }
    }
    let strict_post = strict_watertight(&final_diag);
    let mut report = match first_report {
        Some(report) => report,
        None => timeout_report(input, &final_diag, opts, max_time, elapsed_s),
    };

    // Update the report to describe original input -> final deep result.
    report.actions_taken = actions_all;
    report.issues = patch_issues(
        std::mem::take(&mut report.issues),
        &final_diag,
        completion_splits,
    );

    // Advisory wall-thickness check on the final closed, consistently wound,
    // positive-volume mesh (vertex-only non-manifold pins allowed, D-F14-10).
    if have_round
        && let Some(threshold_mm) = opts.wall_thickness_mm
        && !final_diag.scale_warning
        && crate::thickness_ready(&final_diag)
    {
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
        report.issues.retain(|i| i.category != "thin_walls");
        let Some(tr) =
            crate::thickness::check_wall_thickness_with_control(&final_mesh, threshold_mm, &|| {
                !cancel.load(Ordering::Relaxed)
            })
        else {
            return Err(RepairStop::Cancelled);
        };
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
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
            report.issues.push(ReportIssue {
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

    // Kernel validation reflects the final mesh, not an intermediate round.
    let mut warnings = if strict_post {
        Vec::new()
    } else if have_round {
        last_warnings
    } else {
        report.warnings.clone()
    };
    if stopped_by_time && have_round {
        warnings.push(format!(
            "Deep repair stopped at the time budget ({max_time:.1} s) after {rounds} round(s)."
        ));
    }
    let mut kernel_valid = false;
    let mut kernel_checked = false;
    let kernel_status;
    if have_round
        && opts.validate_with_kernel
        && final_mesh.tris.len() <= opts.kernel_validate_max_tris
    {
        kernel_checked = true;
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
        match fettle_kernel::validate_with_volume(&final_mesh) {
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
        if cancel.load(Ordering::Relaxed) {
            return Err(RepairStop::Cancelled);
        }
    } else if !have_round {
        kernel_status = "skipped (time budget reached)".to_string();
    } else if !opts.validate_with_kernel {
        kernel_status = "skipped (kernel validation disabled)".to_string();
    } else {
        kernel_status = "skipped (mesh above validation limit)".to_string();
    }

    if !strict_post
        && !report
            .issues
            .iter()
            .any(|i| i.outcome == "partial" || i.outcome == "unfixed")
        && let Some(issue) = crate::residual_post_issue(&final_mesh, &final_diag)
    {
        report.issues.push(issue);
    }
    report.issues_found = report
        .issues
        .iter()
        .map(|i| item(legacy_code(&i.category), i.count, i.found.clone()))
        .collect();
    let fixed_count = report
        .issues
        .iter()
        .filter(|i| i.outcome == "fixed")
        .count();
    let remaining_count = report
        .issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .count();
    let flagged_count = report
        .issues
        .iter()
        .filter(|i| i.outcome == "flagged")
        .count();
    let warnings_count = report
        .issues
        .iter()
        .filter(|i| i.outcome == "unchanged")
        .count();
    let found_count = fixed_count + remaining_count + flagged_count;
    let partial_progress = report.issues.iter().any(|i| i.outcome == "partial");
    let progressed = fixed_count > 0 || partial_progress;
    let status = if remaining_count > 0 {
        if progressed {
            "partially_repaired".to_string()
        } else {
            "could_not_repair".to_string()
        }
    } else if strict_post {
        if fixed_count > 0 {
            "repaired".to_string()
        } else if flagged_count > 0 {
            "flagged".to_string()
        } else if found_count == 0 && warnings_count == 0 {
            "clean".to_string()
        } else {
            "checked".to_string()
        }
    } else if progressed {
        "partially_repaired".to_string()
    } else {
        "could_not_repair".to_string()
    };
    report.result.status = status.clone();
    report.verdict = status;
    report.result.triangles = final_diag.triangles;
    report.result.watertight = strict_post;
    report.result.volume_mm3 = final_diag.volume;
    report.result.issues_found = found_count;
    report.result.issues_fixed = fixed_count;
    report.result.issues_remaining = remaining_count;
    report.result.warnings = warnings_count;
    report.triangles_after = final_diag.triangles;
    report.volume_after = final_diag.volume;
    report.geometry_changed =
        !report.actions_taken.is_empty() || final_diag.triangles != report.triangles_before;
    report.kernel_valid = kernel_valid;
    report.kernel_checked = kernel_checked;
    report.kernel_status = kernel_status;
    report.warnings = warnings;
    let mut notes = std::mem::take(&mut report.notes);
    if let Some(message) = crate::deep_stopped_note(stopped, rounds, &report.issues) {
        notes.retain(|n| n.code != "deep_repair_no_progress");
        notes.push(ReportNote {
            code: "deep_repair_no_progress".to_string(),
            level: "info".to_string(),
            message,
        });
    }
    crate::sync_self_intersection_disclosure(&mut notes, &final_diag);
    report.notes = notes;
    report.post = final_diag;
    let summary = DeepRepairSummary {
        rounds,
        watertight: strict_post,
        elapsed_s: (elapsed_s * 1000.0).round() / 1000.0,
        stopped: stopped.to_string(),
    };
    report.deep = Some(summary.clone());
    Ok(DeepRepairOutcome {
        outcome: crate::RepairOutcome {
            mesh: final_mesh,
            report,
        },
        deep: summary,
    })
}

/// Honest report when the time budget fires before the first round finishes:
/// the mesh is unchanged and the status never claims a repair happened.
fn timeout_report(
    input: &Mesh,
    diag: &Diagnostics,
    opts: &RepairOptions,
    max_time: f64,
    elapsed_s: f64,
) -> RepairReport {
    let strict = strict_watertight(diag);
    let status = if strict { "clean" } else { "could_not_repair" }.to_string();
    let warnings = vec![format!(
        "Deep repair stopped at the time budget ({max_time:.1} s) before the first round completed; the mesh was left unchanged."
    )];
    let issues: Vec<ReportIssue> = if strict {
        Vec::new()
    } else {
        // Diagnostics are computed on the welded copy; give the residual
        // helper the same topology so boundary-loop counts are meaningful.
        let welded = weld_exact(input).0;
        crate::residual_post_issue(&welded, diag)
            .into_iter()
            .collect()
    };
    let remaining = issues
        .iter()
        .filter(|i| i.outcome == "partial" || i.outcome == "unfixed")
        .count();
    let fixed = issues.iter().filter(|i| i.outcome == "fixed").count();
    let flagged = issues.iter().filter(|i| i.outcome == "flagged").count();
    let warnings_count = issues.iter().filter(|i| i.outcome == "unchanged").count();
    let legacy_issues: Vec<RepairItem> = issues
        .iter()
        .map(|i| item(legacy_code(&i.category), i.count, i.found.clone()))
        .collect();
    let mut notes: Vec<ReportNote> = Vec::new();
    crate::sync_self_intersection_disclosure(&mut notes, diag);
    RepairReport {
        schema: "fettle.repair-report/1".to_string(),
        file: None,
        command: None,
        combine: None,
        notes,
        input: ReportInput {
            triangles: input.tris.len(),
            watertight: strict,
            volume_mm3: diag.volume,
        },
        result: ReportResult {
            status: status.clone(),
            triangles: diag.triangles,
            watertight: strict,
            volume_mm3: diag.volume,
            issues_found: fixed + remaining + flagged,
            issues_fixed: fixed,
            issues_remaining: remaining,
            warnings: warnings_count,
            simplify: None,
        },
        issues,
        issues_found: legacy_issues,
        verdict: status,
        actions_taken: Vec::new(),
        warnings,
        triangles_before: input.tris.len(),
        triangles_after: diag.triangles,
        volume_before: diag.volume,
        volume_after: diag.volume,
        geometry_changed: false,
        kernel_valid: false,
        kernel_checked: false,
        kernel_status: if opts.validate_with_kernel {
            "skipped (time budget reached)".to_string()
        } else {
            "skipped (kernel validation disabled)".to_string()
        },
        pre: diag.clone(),
        post: diag.clone(),
        deep: Some(DeepRepairSummary {
            rounds: 0,
            watertight: strict,
            elapsed_s: (elapsed_s * 1000.0).round() / 1000.0,
            stopped: "time_budget".to_string(),
        }),
    }
}

#[cfg(test)]
mod completion_tests {
    use super::*;
    use fettle_geom::{Vec3, shapes::box_mesh, weld_exact};
    use std::sync::atomic::AtomicBool;

    fn append(dst: &mut Mesh, src: &Mesh) {
        let base = dst.positions.len() as u32;
        dst.positions.extend(src.positions.iter().copied());
        dst.tris.extend(
            src.tris
                .iter()
                .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
        );
    }

    /// Closed edge-manifold triple-box fixture: two cubes touch only at one
    /// corner (one 2-fan bowtie vertex) and a small third cube pokes through
    /// the first cube's top face (checked self-intersections > 0).
    fn closed_bowtie_with_pairs() -> Mesh {
        let mut m = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        append(&mut m, &box_mesh(Vec3::splat(10.0), Vec3::splat(10.0)));
        append(
            &mut m,
            &box_mesh(Vec3::new(4.0, 4.0, 9.0), Vec3::splat(2.0)),
        );
        let (welded, _) = weld_exact(&m);
        welded
    }

    fn diag_for(mesh: &Mesh, cancel: &AtomicBool) -> Diagnostics {
        let ctl = RepairControl::new(cancel);
        let opts = crate::repair_diagnose_options(&RepairOptions::default());
        crate::topology::diagnose_welded_polled(mesh, &ctl, &opts).unwrap()
    }

    #[test]
    fn gate_truth_table() {
        let base = Diagnostics {
            triangles: 12,
            volume: 1.0,
            boundary_edges: 0,
            non_manifold_edges: 0,
            inconsistent_edges: 0,
            degenerate_triangles: 0,
            duplicate_faces: 0,
            self_intersections_checked: true,
            self_intersections: 3,
            non_manifold_vertices: 1,
            ..Diagnostics::default()
        };
        assert!(completion_gate(&base));
        type GateCase = (&'static str, Box<dyn Fn(&mut Diagnostics)>);
        let cases: Vec<GateCase> = vec![
            ("nm0", Box::new(|d| d.non_manifold_vertices = 0)),
            ("boundary", Box::new(|d| d.boundary_edges = 1)),
            ("nm_edges", Box::new(|d| d.non_manifold_edges = 1)),
            ("inconsistent", Box::new(|d| d.inconsistent_edges = 1)),
            ("degenerate", Box::new(|d| d.degenerate_triangles = 1)),
            ("duplicate", Box::new(|d| d.duplicate_faces = 1)),
            ("pairs0", Box::new(|d| d.self_intersections = 0)),
            (
                "unchecked",
                Box::new(|d| d.self_intersections_checked = false),
            ),
        ];
        for (name, mutate) in cases {
            let mut d = base.clone();
            mutate(&mut d);
            assert!(!completion_gate(&d), "gate must be false for {name}");
        }
    }

    #[test]
    fn accepted_completion_closes_topology_honestly_and_is_deterministic() {
        let mesh = closed_bowtie_with_pairs();
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let opts = crate::repair_diagnose_options(&RepairOptions::default());
        let pre = diag_for(&mesh, &cancel);
        assert!(completion_gate(&pre), "{pre:?}");
        assert!(pre.non_manifold_vertices >= 1);
        assert!(pre.self_intersections > 0);
        let mut m1 = mesh.clone();
        let mut d1 = pre.clone();
        let n1 = complete_residual_bowties_if_topology_closed(&mut m1, &mut d1, &opts, &ctl)
            .unwrap()
            .expect("completion should accept");
        assert_eq!(n1, pre.non_manifold_vertices);
        assert_eq!(d1.non_manifold_vertices, 0);
        assert_eq!(d1.boundary_edges, 0);
        assert_eq!(d1.non_manifold_edges, 0);
        assert_eq!(d1.inconsistent_edges, 0);
        assert_eq!(d1.degenerate_triangles, 0);
        assert_eq!(d1.duplicate_faces, 0);
        assert!(d1.self_intersections_checked);
        assert!(strict_watertight(&d1), "{d1:?}");
        assert_eq!(d1.triangles, pre.triangles);
        assert!(d1.self_intersections > 0, "pairs must stay honest");
        // Determinism: second fresh fixture yields identical mesh and diag.
        let mut m2 = mesh.clone();
        let mut d2 = pre.clone();
        let n2 = complete_residual_bowties_if_topology_closed(&mut m2, &mut d2, &opts, &ctl)
            .unwrap()
            .expect("second completion should accept");
        assert_eq!(n1, n2);
        assert_eq!(m1.positions, m2.positions);
        assert_eq!(m1.tris, m2.tris);
        assert_eq!(d1.self_intersections, d2.self_intersections);
        // Running completion again on the now-closed result is a no-op (gate
        // requires NM vertices > 0).
        let mut m3 = m1.clone();
        let mut d3 = d1.clone();
        assert_eq!(
            complete_residual_bowties_if_topology_closed(&mut m3, &mut d3, &opts, &ctl).unwrap(),
            None
        );
        assert_eq!(m3.positions, m1.positions);
    }

    #[test]
    fn rollback_on_zero_split_and_failed_validation_restores_mesh_and_diag() {
        let mesh = closed_bowtie_with_pairs();
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let opts = crate::repair_diagnose_options(&RepairOptions::default());
        let pre = diag_for(&mesh, &cancel);
        assert!(completion_gate(&pre));

        // Splitter does nothing -> reject without change.
        let mut m = mesh.clone();
        let mut d = pre.clone();
        let out = complete_residual_bowties_with(&mut m, &mut d, &opts, &ctl, |_| 0).unwrap();
        assert_eq!(out, None);
        assert_eq!(m.positions, mesh.positions);
        assert_eq!(m.tris, mesh.tris);
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            serde_json::to_value(&pre).unwrap()
        );

        // Splitter corrupts topology (opens a boundary) -> post diagnosis not
        // strict-closed -> rollback to the exact pre-pass mesh and diag.
        let mut m = mesh.clone();
        let mut d = pre.clone();
        let out = complete_residual_bowties_with(&mut m, &mut d, &opts, &ctl, |mesh| {
            mesh.positions.push(Vec3::new(1.0, 2.0, 3.0));
            mesh.tris.pop();
            1
        })
        .unwrap();
        assert_eq!(out, None);
        assert_eq!(m.positions, mesh.positions);
        assert_eq!(m.tris, mesh.tris);
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            serde_json::to_value(&pre).unwrap()
        );
    }
    #[test]
    fn completion_patch_updates_nm_and_disconnected_ux_copy() {
        let mut nm_detail = BTreeMap::new();
        nm_detail.insert("remaining".to_string(), serde_json::json!(12));
        nm_detail.insert("separated".to_string(), serde_json::json!(8));
        let nm = ReportIssue {
            category: "nonmanifold_vertices".to_string(),
            severity: "blocking".to_string(),
            count: 24,
            outcome: "partial".to_string(),
            found: "Found 24 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).".to_string(),
            fixed: Some("Could not fix: 24 non-manifold vertices (blocking) — separated 8 of 24; 12 still have touching fans after export. Still the exported mesh is not watertight. Try: inspect the remaining bowtie vertices and re-run repair.".to_string()),
            detail: nm_detail,
        };
        let mut disc_detail = BTreeMap::new();
        disc_detail.insert("shells_before".to_string(), serde_json::json!(14));
        disc_detail.insert("shells_after".to_string(), serde_json::json!(3));
        let disc = ReportIssue {
            category: "disconnected_pieces".to_string(),
            severity: "warning".to_string(),
            count: 11,
            outcome: "fixed".to_string(),
            found: "Found 14 overlapping/disconnected pieces (warning) — separate shells in one file; may be intentional.".to_string(),
            fixed: Some("Fixed: removed isolated single-triangle flakes and separated pinched sheets; 3 shells remain.".to_string()),
            detail: disc_detail,
        };
        let post = Diagnostics {
            triangles: 1_600_010,
            shells: 4,
            self_intersections: 1029,
            self_intersections_checked: true,
            volume: 4378.051471398,
            ..Diagnostics::default()
        };
        let patched = patch_issues(vec![nm, disc], &post, Some(12));
        let nm = patched
            .iter()
            .find(|i| i.category == "nonmanifold_vertices")
            .unwrap();
        assert_eq!(nm.outcome, "fixed");
        assert_eq!(
            nm.fixed.as_deref(),
            Some(
                "Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology)."
            )
        );
        assert_eq!(nm.detail.get("remaining").and_then(|v| v.as_u64()), Some(0));
        let disc = patched
            .iter()
            .find(|i| i.category == "disconnected_pieces")
            .unwrap();
        assert_eq!(disc.count, 10);
        assert_eq!(
            disc.fixed.as_deref(),
            Some(
                "Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain."
            )
        );
        assert_eq!(
            disc.detail.get("shells_after").and_then(|v| v.as_u64()),
            Some(4)
        );
        assert_eq!(
            disc.detail.get("shells_before").and_then(|v| v.as_u64()),
            Some(14)
        );
    }
}
