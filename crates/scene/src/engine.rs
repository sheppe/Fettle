// SPDX-License-Identifier: MIT
//! Command execution engine: every mutation goes through `execute`, failures
//! are transactional, and undo/redo checkpoints are snapshots of the scene.

use crate::command::*;
use crate::model::{Group, ObjId, Object, Rgb, Scene};
use crate::project;
use fettle_geom::{Mat4, Mesh, Vec3, diagnose, strict_watertight};
use fettle_ops::OpReason;
use fettle_ops::{booleans, cut, emboss, hollow, primitives, relief, settle, transforms};
use fettle_repair::{
    DeepRepairOptions, ReportIssue, deep_repair_with_control, deep_repair_with_options,
    simplify as repair_simplify,
};
use std::sync::atomic::{AtomicBool, Ordering};

pub fn fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    let bytes = s.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

fn comma_fixed(v: f64, decimals: usize) -> String {
    let s = format!("{:.*}", decimals, v);
    let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
        ("-", r)
    } else {
        ("", s.as_str())
    };
    let (int_part, frac) = match rest.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    let mut grouped = String::new();
    let ib = int_part.as_bytes();
    for (i, b) in ib.iter().enumerate() {
        if i > 0 && (ib.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(*b as char);
    }
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

/// Length in mm: 1 decimal, trailing .0 trimmed (matches the UX examples).
pub fn fmt_len(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    let r = if r == 0.0 { 0.0 } else { r };
    if (r - r.round()).abs() < 1e-9 {
        format!("{:.0}", r)
    } else {
        format!("{:.1}", r)
    }
}

/// Advisory thin-wall suffix from a repair report, using the shared short-mm
/// formatter (D-F8-13) so status bar, dialog result and CLI show identical
/// digits (e.g. `0.01 mm < 0.8 mm`).
fn thin_wall_suffix(issues: &[ReportIssue], thickness_mm: f64) -> Option<String> {
    issues.iter().find(|i| i.category == "thin_walls").map(|i| {
        let min = i
            .detail
            .get("min_thickness_mm")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let thr = i
            .detail
            .get("threshold_mm")
            .and_then(|v| v.as_f64())
            .unwrap_or(thickness_mm);
        format!(
            " Warning: thin walls — thinnest {} mm < {} mm.",
            fettle_repair::fmt_mm_short(min),
            fettle_repair::fmt_mm_short(thr)
        )
    })
}

/// Volume in mm^3: 1 decimal with thousands separators.
pub fn fmt_vol(v: f64) -> String {
    if v.abs() < 0.05 {
        "0.0".to_string()
    } else {
        comma_fixed(v, 1)
    }
}

pub fn fmt_pct(v: f64) -> String {
    format!("{:.1}", v)
}

pub fn fmt_point(v: Vec3) -> String {
    format!("({}, {}, {})", fmt_len(v.x), fmt_len(v.y), fmt_len(v.z))
}

fn fmt_plain_tuple(v: Vec3) -> String {
    fmt_point(v)
}

#[derive(Clone, Debug, Default)]
pub struct RepairMeta {
    pub before_tris: usize,
    pub before_watertight: bool,
    pub before_volume: f64,
    pub after_tris: usize,
    pub after_watertight: bool,
    pub after_volume: f64,
    pub status: String,
    pub found: usize,
    pub fixed: usize,
    pub remaining: usize,
    pub warnings: usize,
    pub remaining_category: Option<String>,
    pub item_lines: Vec<String>,
    pub result_line: String,
    /// True only when kernel validation ran and rejected the mesh
    /// (`kernel_checked && !kernel_valid`); false when accepted or skipped
    /// (the UI repair path skips the monolithic kernel check).
    pub kernel_rejected: bool,
    /// Whether post-repair self-intersection diagnostics ran (false above the
    /// 50,000-triangle diagnostic bound; UX D-F9-4 Branch B disclosure).
    pub self_intersections_checked: bool,
}

impl RepairMeta {
    /// D-F8-1: offer `Try deep repair (slower)` whenever the repair did not
    /// reach a clean, watertight, kernel-valid outcome. Never gate the offer
    /// on `remaining` alone — a partial or kernel-rejected result can carry a
    /// zero issue counter and must not dead-end.
    pub fn deep_offer(&self) -> bool {
        self.remaining > 0
            || !self.after_watertight
            || !matches!(
                self.status.as_str(),
                "clean" | "checked" | "repaired" | "flagged"
            )
            || self.kernel_rejected
    }
}

/// Result of a cancellable UI repair run. Cancellation is explicitly distinct
/// from a failed repair (which returns `Err`), so a cancelled run is never
/// reported as a partial repair and never applied to the scene.
#[derive(Clone, Debug)]
pub enum RepairUiOutcome {
    Done(Box<Outcome>),
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub result: String,
    pub object_ids: Vec<ObjId>,
    pub extra_lines: Vec<String>,
    /// Non-modal notice lines for app banners (e.g. inherited self-intersections).
    pub notes: Vec<String>,
    pub inputs: Option<Vec<String>>,
    pub empty: Option<bool>,
    pub title: Option<String>,
    pub undoable: bool,
    pub repair: Option<RepairMeta>,
}

impl Outcome {
    fn ok(result: String, object_ids: Vec<ObjId>) -> Self {
        Self {
            result,
            object_ids,
            extra_lines: Vec::new(),
            notes: Vec::new(),
            inputs: None,
            empty: None,
            title: None,
            undoable: false,
            repair: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ExecError {
    pub message: String,
    pub exit_code: i32,
    /// Stable failure cause for structured UI/JSON mapping (D-F9-2).
    pub reason: Option<OpReason>,
}

impl ExecError {
    pub fn op(msg: impl Into<String>) -> Self {
        ExecError {
            message: msg.into(),
            exit_code: 1,
            reason: None,
        }
    }
    pub fn op_reason(msg: impl Into<String>, reason: OpReason) -> Self {
        ExecError {
            message: msg.into(),
            exit_code: 1,
            reason: Some(reason),
        }
    }
    pub fn fatal(msg: impl Into<String>) -> Self {
        ExecError {
            message: msg.into(),
            exit_code: 2,
            reason: None,
        }
    }
}

#[derive(Clone)]
struct HistoryEntry {
    title: String,
    scene: Scene,
    last_ref: Option<ObjId>,
}

#[derive(Clone)]
struct GestureState {
    before_scene: Scene,
    before_last: Option<ObjId>,
    title: String,
    last_result: String,
    last_ids: Vec<ObjId>,
    changed: bool,
}

#[derive(Clone)]
pub struct Engine {
    pub scene: Scene,
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    pub last_ref: Option<ObjId>,
    pub outputs: Vec<String>,
    gesture: Option<GestureState>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Result-line text for a repair UI report (also used for deep/failed runs).
/// Delegates to the shared repair-report sentence so the app dialog and the
/// CLI `Result:` line always agree for the same report (D9 / D-F8-11).
fn partial_result_line(report: &fettle_repair::RepairReport, after_watertight: bool) -> String {
    fettle_repair::report_result_sentence(report, after_watertight)
}

/// CLI-style exported-artifact re-check: a shell-merged repair can look
/// clean in memory yet leave a self-intersection in the binary STL that is
/// written. Surface that as an honest blocking issue in the UI report too
/// (matches CLI `reconcile_report`, e.g. corpus/real/39160.stl).
fn add_export_self_intersection_issue(report: &mut fettle_repair::RepairReport, mesh: &Mesh) {
    if report.issues.iter().any(|i| {
        i.category == "self_intersections" && (i.outcome == "unfixed" || i.outcome == "partial")
    }) {
        return;
    }
    let bytes = fettle_io::stl::write_binary(mesh);
    let Ok((rm, _)) = fettle_io::stl::read_ex(&bytes) else {
        return;
    };
    let d = diagnose(&rm);
    if !d.self_intersections_checked || d.self_intersections == 0 {
        return;
    }
    let n = d.self_intersections;
    let phrase = if n == 1 {
        "1 self-intersection".to_string()
    } else {
        format!("{n} self-intersections")
    };
    report.issues.push(ReportIssue {
        category: "self_intersections".to_string(),
        severity: "blocking".to_string(),
        count: n,
        outcome: "unfixed".to_string(),
        found: format!(
            "Found {} (blocking) — faces pass through each other in the exported mesh.",
            phrase
        ),
        fixed: Some(format!(
            "Could not fix: {} (blocking) — self-intersection(s) remain in the exported mesh after shell merging. Still the mesh is not a clean printable solid. Try: inspect the mesh for self-intersections within a single shell.",
            phrase
        )),
        detail: Default::default(),
    });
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
    let warnings = report
        .issues
        .iter()
        .filter(|i| i.outcome == "unchanged")
        .count();
    report.result.issues_fixed = fixed;
    report.result.issues_remaining = remaining;
    report.result.issues_found = fixed + remaining + flagged;
    report.result.warnings = warnings;
    let partial_progress = report.issues.iter().any(|i| i.outcome == "partial");
    let progressed = fixed > 0 || partial_progress;
    let status = if remaining > 0 || !report.result.watertight {
        if progressed {
            "partially_repaired"
        } else {
            "could_not_repair"
        }
    } else if fixed > 0 {
        "repaired"
    } else if flagged > 0 {
        "flagged"
    } else if warnings > 0 {
        "checked"
    } else {
        "clean"
    };
    report.result.status = status.to_string();
    report.verdict = status.to_string();
}

fn bool_op_gerund(op: &BoolOpSpec) -> &'static str {
    match op {
        BoolOpSpec::Merge => "merging",
        BoolOpSpec::Subtract => "subtracting",
        BoolOpSpec::Intersect => "intersecting",
    }
}

/// Map an ops-layer boolean failure to the UX D-F9-2 sentence and stable reason.
/// UX D-F9-1 inherited-self-intersections note (shared formatter).
fn boolean_inherited_note(names: &[String], indices: &[usize]) -> Option<String> {
    fettle_ops::booleans::inherited_self_intersections_note(names, indices)
}

fn boolean_op_error(op: &BoolOpSpec, err: &fettle_ops::OpError) -> ExecError {
    let label = op.label();
    let (msg, reason) = match err.reason {
        OpReason::OperandNotClosed => (
            format!(
                "{label} could not finish: an operand is not a closed solid. Nothing was changed."
            ),
            OpReason::OperandNotClosed,
        ),
        OpReason::SelfIntersectingResult => (
            format!(
                "{label} could not finish: the result would self-intersect. Nothing was changed."
            ),
            OpReason::SelfIntersectingResult,
        ),
        OpReason::KernelRejectedGeometry => (
            format!(
                "{label} could not finish: the kernel could not handle this geometry. Nothing was changed."
            ),
            OpReason::KernelRejectedGeometry,
        ),
        OpReason::Other => (
            format!("{label} could not finish. Nothing was changed."),
            OpReason::Other,
        ),
    };
    ExecError::op_reason(msg, reason)
}

impl Engine {
    pub fn new() -> Self {
        Self {
            scene: Scene::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            last_ref: None,
            outputs: Vec::new(),
            gesture: None,
        }
    }
    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }
    pub fn redo_depth(&self) -> usize {
        self.redo.len()
    }

    /// True while a gesture transaction (live gizmo drag) is in progress.
    pub fn gesture_active(&self) -> bool {
        self.gesture.is_some()
    }

    /// Begin a gesture transaction: capture the pre-gesture scene once and
    /// suppress undo checkpoints for all `gesture_delta` calls until
    /// `end_gesture` (or `cancel_gesture`). Calling this while a gesture is
    /// active is a no-op so the original starting pose is preserved.
    pub fn begin_gesture(&mut self) {
        if self.gesture.is_some() {
            return;
        }
        self.gesture = Some(GestureState {
            before_scene: self.scene.clone(),
            before_last: self.last_ref,
            title: "Command".to_string(),
            last_result: String::new(),
            last_ids: Vec::new(),
            changed: false,
        });
    }

    /// Apply a command inside the active gesture without pushing undo history
    /// or clearing redo. Transform commands are transactional by construction
    /// (target resolution fails before mutation); other commands take a
    /// snapshot so a failure still restores the scene. Fails cleanly when no
    /// gesture is active.
    pub fn gesture_delta(&mut self, cmd: &Command) -> Result<Outcome, ExecError> {
        if self.gesture.is_none() {
            return Err(ExecError::op("no active gesture"));
        }
        let transform_only = matches!(
            cmd,
            Command::Move { .. } | Command::Rotate { .. } | Command::Scale { .. }
        );
        let backup_scene = if transform_only {
            None
        } else {
            Some(self.scene.clone())
        };
        let backup_last = self.last_ref;
        match self.exec_undoable(cmd) {
            Ok(out) => {
                if let Some(g) = self.gesture.as_mut() {
                    g.changed = true;
                    if let Some(t) = &out.title {
                        g.title = t.clone();
                    }
                    g.last_result = out.result.clone();
                    g.last_ids = out.object_ids.clone();
                }
                Ok(out)
            }
            Err(e) => {
                if let Some(scene) = backup_scene {
                    self.scene = scene;
                }
                self.last_ref = backup_last;
                Err(e)
            }
        }
    }

    /// Commit the active gesture as exactly one undo checkpoint (if any delta
    /// changed the scene) and return the last delta's result line. `title`
    /// overrides the checkpoint label (defaults to the last command title).
    pub fn end_gesture(&mut self, title: Option<&str>) -> Outcome {
        let Some(g) = self.gesture.take() else {
            return Outcome::ok(
                "Nothing to commit.".to_string(),
                self.scene.selection.clone(),
            );
        };
        if !g.changed {
            return Outcome::ok("No change.".to_string(), self.scene.selection.clone());
        }
        let title = title.unwrap_or(&g.title).to_string();
        self.undo.push(HistoryEntry {
            title: title.clone(),
            scene: g.before_scene,
            last_ref: g.before_last,
        });
        self.redo.clear();
        let mut out = Outcome::ok(g.last_result, g.last_ids);
        out.title = Some(title);
        out.undoable = true;
        out
    }

    /// Abort a gesture: restore the pre-gesture scene and push no history.
    pub fn cancel_gesture(&mut self) {
        if let Some(g) = self.gesture.take() {
            self.scene = g.before_scene;
            self.last_ref = g.before_last;
        }
    }

    /// Execute a command transactionally (undoable commands push history on
    /// success and clear redo; a failure leaves scene, selection and stacks
    /// unchanged).
    pub fn execute(&mut self, cmd: &Command) -> Result<Outcome, ExecError> {
        let cancel = AtomicBool::new(false);
        let no_progress = |_: f64| {};
        self.execute_with_cancel(cmd, &cancel, &no_progress)
    }

    /// Execute a command with a cancellation token and progress callback.
    /// Simplify uses these for its chunked decimator + pinch-repair pipeline;
    /// all other commands ignore the hooks. Transactional semantics are
    /// identical to [`Engine::execute`]: a cancelled or failed command leaves
    /// the scene and undo history unchanged.
    pub fn execute_with_cancel(
        &mut self,
        cmd: &Command,
        cancel: &AtomicBool,
        progress: &dyn Fn(f64),
    ) -> Result<Outcome, ExecError> {
        match cmd {
            Command::Undo => return self.exec_undo(),
            Command::Redo => return self.exec_redo(),
            Command::Open { .. } => return self.exec_open(cmd),
            Command::Save { .. } | Command::Export { .. } => return self.exec_side_effect(cmd),
            _ => {}
        }
        let before_scene = self.scene.clone();
        let before_last = self.last_ref;
        match self.exec_undoable_with(cmd, cancel, progress) {
            Ok(mut out) => {
                if cancel.load(Ordering::Relaxed) {
                    self.scene = before_scene;
                    self.last_ref = before_last;
                    return Err(ExecError::op("command was cancelled"));
                }
                let title = out.title.clone().unwrap_or_else(|| "Command".to_string());
                self.undo.push(HistoryEntry {
                    title: title.clone(),
                    scene: before_scene,
                    last_ref: before_last,
                });
                self.redo.clear();
                out.title = Some(title);
                out.undoable = true;
                Ok(out)
            }
            Err(e) => {
                self.scene = before_scene;
                self.last_ref = before_last;
                Err(e)
            }
        }
    }

    fn exec_undo(&mut self) -> Result<Outcome, ExecError> {
        let Some(entry) = self.undo.pop() else {
            return Ok(Outcome::ok("Nothing to undo.".to_string(), Vec::new()));
        };
        let cur_scene = self.scene.clone();
        let cur_last = self.last_ref;
        self.scene = entry.scene.clone();
        self.last_ref = entry.last_ref;
        self.redo.push(HistoryEntry {
            title: entry.title.clone(),
            scene: cur_scene,
            last_ref: cur_last,
        });
        Ok(Outcome::ok(
            format!("Undo: {}.", entry.title),
            self.scene.selection.clone(),
        ))
    }

    fn exec_redo(&mut self) -> Result<Outcome, ExecError> {
        let Some(entry) = self.redo.pop() else {
            return Ok(Outcome::ok("Nothing to redo.".to_string(), Vec::new()));
        };
        let cur_scene = self.scene.clone();
        let cur_last = self.last_ref;
        self.scene = entry.scene.clone();
        self.last_ref = entry.last_ref;
        self.undo.push(HistoryEntry {
            title: entry.title.clone(),
            scene: cur_scene,
            last_ref: cur_last,
        });
        Ok(Outcome::ok(
            format!("Redo: {}.", entry.title),
            self.scene.selection.clone(),
        ))
    }

    fn exec_open(&mut self, cmd: &Command) -> Result<Outcome, ExecError> {
        let Command::Open { path, display_path } = cmd else {
            unreachable!()
        };
        // Loading errors are fatal script errors (exit 2), scene unchanged.
        let mut scene = project::load_scene(path, display_path).map_err(ExecError::fatal)?;
        scene.selection.clear();
        let n = scene.objects.len();
        self.scene = scene;
        self.last_ref = None;
        self.undo.clear();
        self.redo.clear();
        Ok(Outcome::ok(
            format!(
                "Opened {display_path} — {}, format version {}.",
                Self::word_objects(n),
                project::PROJECT_VERSION
            ),
            Vec::new(),
        ))
    }

    fn exec_side_effect(&mut self, cmd: &Command) -> Result<Outcome, ExecError> {
        match cmd {
            Command::Save { path, display_path } => {
                project::save_scene(path, display_path, &self.scene).map_err(ExecError::fatal)?;
                let n = self.scene.objects.len();
                self.outputs.push(display_path.clone());
                Ok(Outcome::ok(
                    format!("Saved scene: {} → {display_path}.", Self::word_objects(n)),
                    Vec::new(),
                ))
            }
            Command::Export {
                path,
                display_path,
                targets,
            } => self.exec_export(path, display_path, targets.as_ref()),
            _ => unreachable!(),
        }
    }

    fn resolve_ref(&self, s: &str) -> Result<ObjId, ExecError> {
        if s == "last" {
            if let Some(id) = self.last_ref
                && (self.scene.object(id).is_some() || self.scene.group(id).is_some())
            {
                return Ok(id);
            }
            return Err(ExecError::op("no object has been created or selected yet"));
        }
        if let Some(rest) = s.strip_prefix('#') {
            let id: ObjId = rest
                .parse()
                .map_err(|_| ExecError::op(format!("invalid object reference \"{s}\"")))?;
            if self.scene.object(id).is_some() || self.scene.group(id).is_some() {
                return Ok(id);
            }
            return Err(ExecError::op(format!("no object with id #{id}")));
        }
        self.scene
            .any_name(s)
            .ok_or_else(|| ExecError::op(format!("unknown object \"{s}\"")))
    }

    fn resolve_targets(&self, refs: Option<&Vec<String>>) -> Result<Vec<ObjId>, ExecError> {
        let mut ids = Vec::new();
        match refs {
            Some(list) => {
                for r in list {
                    let id = self.resolve_ref(r)?;
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            None => {
                for &id in &self.scene.selection {
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
        }
        if ids.is_empty() {
            return Err(ExecError::op("nothing is selected"));
        }
        Ok(ids)
    }

    fn single_object(
        &self,
        refs: Option<&Vec<String>>,
        single: Option<&String>,
    ) -> Result<ObjId, ExecError> {
        if let Some(t) = single {
            let id = self.resolve_ref(t)?;
            self.require_object(id)?;
            return Ok(id);
        }
        let ids = self.resolve_targets(refs)?;
        let id = ids[0];
        self.require_object(id)?;
        Ok(id)
    }

    fn require_object(&self, id: ObjId) -> Result<&Object, ExecError> {
        if let Some(o) = self.scene.object(id) {
            Ok(o)
        } else if let Some(g) = self.scene.group(id) {
            Err(ExecError::op(format!(
                "\"{}\" is a group; ungroup it or target its objects",
                g.name
            )))
        } else {
            Err(ExecError::op(format!("no object with id #{id}")))
        }
    }

    fn object_name(&self, id: ObjId) -> String {
        self.scene
            .object(id)
            .map(|o| o.name.clone())
            .or_else(|| self.scene.group(id).map(|g| g.name.clone()))
            .unwrap_or_else(|| format!("#{id}"))
    }

    fn exec_undoable(&mut self, cmd: &Command) -> Result<Outcome, ExecError> {
        let cancel = AtomicBool::new(false);
        let no_progress = |_: f64| {};
        self.exec_undoable_with(cmd, &cancel, &no_progress)
    }

    fn exec_undoable_with(
        &mut self,
        cmd: &Command,
        cancel: &AtomicBool,
        progress: &dyn Fn(f64),
    ) -> Result<Outcome, ExecError> {
        match cmd {
            Command::Import {
                path_display,
                path,
                name,
            } => self.exec_import(path_display, path, name.as_deref()),
            Command::Add { spec, name, at_mm } => self.exec_add(spec, name.as_deref(), *at_mm),
            Command::Repair {
                targets,
                thickness_mm,
            } => self.exec_repair(targets.as_ref(), *thickness_mm, cancel),
            Command::Duplicate { targets } => self.exec_duplicate(targets.as_ref()),
            Command::Delete { targets } => self.exec_delete(targets.as_ref()),
            Command::Select { targets } => self.exec_select(targets),
            Command::Move { by_mm, targets } => self.exec_move(*by_mm, targets.as_ref()),
            Command::Rotate {
                rotation,
                degrees,
                targets,
            } => self.exec_rotate(rotation, *degrees, targets.as_ref()),
            Command::Scale { factors, targets } => self.exec_scale(*factors, targets.as_ref()),
            Command::Snap {
                mode,
                step_mm,
                to,
                targets,
            } => self.exec_snap(mode, *step_mm, to.as_deref(), targets.as_ref()),
            Command::Group { targets, name } => self.exec_group(targets.as_ref(), name.as_deref()),
            Command::Ungroup { target } => self.exec_ungroup(target.as_ref()),
            Command::Boolean { op, targets, name } => {
                self.exec_boolean(op, targets.as_ref(), name.as_deref())
            }
            Command::Cut {
                plane,
                keep,
                target,
            } => self.exec_cut(plane, keep, target.as_ref()),
            Command::Hollow {
                thickness_mm,
                target,
            } => self.exec_hollow(*thickness_mm, target.as_ref()),
            Command::Simplify { spec, target } => {
                self.exec_simplify(spec, target.as_ref(), cancel, progress)
            }
            Command::Emboss {
                text,
                font_path,
                font_display,
                size_mm,
                depth_mm,
                raised,
                placement,
                target,
            } => self.exec_emboss(
                text,
                font_path,
                font_display,
                *size_mm,
                *depth_mm,
                *raised,
                placement,
                target.as_ref(),
            ),
            Command::Settle { face, target } => self.exec_settle(face.as_ref(), target.as_ref()),
            Command::Lithophane {
                image_path,
                image_display,
                width_mm,
                height_mm,
                min_thickness_mm,
                max_thickness_mm,
                resolution_mm,
                invert,
                name,
            } => self.exec_lithophane(
                image_path,
                image_display,
                *width_mm,
                *height_mm,
                *min_thickness_mm,
                *max_thickness_mm,
                *resolution_mm,
                *invert,
                name.as_deref(),
            ),
            Command::SetColor { color, targets } => self.exec_set_color(*color, targets.as_ref()),
            Command::Rename { target, name } => self.exec_rename(target.as_ref(), name),
            Command::SetVisible { visible, targets } => {
                self.exec_set_visible(*visible, targets.as_ref())
            }
            _ => unreachable!(),
        }
    }

    fn exec_import(
        &mut self,
        path_display: &str,
        path: &std::path::Path,
        name: Option<&str>,
    ) -> Result<Outcome, ExecError> {
        match self.exec_import_inner(path_display, path, name, &mut |_, _| {}, None)? {
            Some(out) => Ok(out),
            None => Err(ExecError::op("command was cancelled")),
        }
    }

    /// Execute an Import with a coarse `(done, total)` progress callback
    /// (STL triangle count when known). Transactional and undoable like
    /// `execute`, intended for background UI workers.
    pub fn execute_import_with_progress(
        &mut self,
        path_display: &str,
        path: &std::path::Path,
        name: Option<&str>,
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<Outcome, ExecError> {
        let before_scene = self.scene.clone();
        let before_last = self.last_ref;
        match self.exec_import_inner(path_display, path, name, progress, None) {
            Ok(Some(mut out)) => {
                let title = out.title.clone().unwrap_or_else(|| "Command".to_string());
                self.undo.push(HistoryEntry {
                    title: title.clone(),
                    scene: before_scene,
                    last_ref: before_last,
                });
                self.redo.clear();
                out.title = Some(title);
                out.undoable = true;
                Ok(out)
            }
            Ok(None) => Err(ExecError::op("command was cancelled")),
            Err(e) => {
                self.scene = before_scene;
                self.last_ref = before_last;
                Err(e)
            }
        }
    }

    /// [`Engine::execute_import_with_progress`] with a cancellation token.
    /// The token is checked at import start, inside the parser progress
    /// callback, and before any scene mutation; cancellation returns `Ok(None)`
    /// with scene/selection/undo/history untouched.
    pub fn execute_import_with_progress_cancel(
        &mut self,
        path_display: &str,
        path: &std::path::Path,
        name: Option<&str>,
        progress: &mut dyn FnMut(usize, usize),
        cancel: &AtomicBool,
    ) -> Result<Option<Outcome>, ExecError> {
        let before_scene = self.scene.clone();
        let before_last = self.last_ref;
        match self.exec_import_inner(path_display, path, name, progress, Some(cancel)) {
            Ok(Some(mut out)) => {
                if cancel.load(Ordering::Relaxed) {
                    self.scene = before_scene;
                    self.last_ref = before_last;
                    return Ok(None);
                }
                let title = out.title.clone().unwrap_or_else(|| "Command".to_string());
                self.undo.push(HistoryEntry {
                    title: title.clone(),
                    scene: before_scene,
                    last_ref: before_last,
                });
                self.redo.clear();
                out.title = Some(title);
                out.undoable = true;
                Ok(Some(out))
            }
            Ok(None) => {
                self.scene = before_scene;
                self.last_ref = before_last;
                Ok(None)
            }
            Err(e) => {
                self.scene = before_scene;
                self.last_ref = before_last;
                Err(e)
            }
        }
    }

    fn exec_import_inner(
        &mut self,
        path_display: &str,
        path: &std::path::Path,
        name: Option<&str>,
        progress: &mut dyn FnMut(usize, usize),
        cancel: Option<&AtomicBool>,
    ) -> Result<Option<Outcome>, ExecError> {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        let mut aborted = false;
        let rm = fettle_io::read_mesh_ex_progress(path, &mut |done, total| {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                aborted = true;
            }
            progress(done, total);
        })
        .map_err(|e| {
            let msg = match e {
                fettle_io::IoError::Io(ioe) => match ioe.kind() {
                    std::io::ErrorKind::NotFound => format!(
                        "cannot read {path_display}: no such file. Check the path and try again."
                    ),
                    std::io::ErrorKind::PermissionDenied => format!(
                        "cannot read {path_display}: permission denied. Check that you can read the file and try again."
                    ),
                    _ => format!("cannot read {path_display}: the file could not be accessed."),
                },
                fettle_io::IoError::Unsupported(s) => format!(
                    "cannot read {path_display}: unsupported format '{s}'. Fettle reads STL, OBJ, PLY, and 3MF."
                ),
                fettle_io::IoError::Parse(_m) => {
                    let kind = match path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.to_ascii_lowercase())
                        .as_deref()
                    {
                        Some("stl") => "STL",
                        Some("obj") => "OBJ",
                        Some("ply") => "PLY",
                        Some("3mf") => "3MF",
                        _ => "model",
                    };
                    format!(
                        "cannot read {path_display}: the file is not a valid {kind} (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool."
                    )
                }
            };
            ExecError::fatal(msg)
        })?;
        if aborted || cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        if rm.mesh.tris.is_empty() {
            return Err(ExecError::fatal(format!(
                "cannot read {path_display}: the mesh has 0 triangles. Check that you exported the model and not only the build plate."
            )));
        }
        let default_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Imported")
            .to_string();
        let chosen = match name {
            Some(n) => {
                if self.scene.name_exists(n, None) {
                    return Err(ExecError::op(format!(
                        "an object named \"{n}\" already exists"
                    )));
                }
                n.to_string()
            }
            None => self.scene.unique_name(&default_name),
        };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        // STL readers return a triangle soup; weld exact duplicates so the
        // stored scene object is an indexed manifold mesh usable by the kernel.
        let (wmesh, _) = fettle_geom::weld_exact(&rm.mesh);
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        let d = diagnose(&wmesh);
        let strict = strict_watertight(&d);
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        let id = self.scene.alloc_id();
        let tris = wmesh.tris.len();
        let color = rm.colors.as_ref().and_then(|cols| {
            // Use the first vertex colour if all vertices share it.
            let first = cols.first().copied().unwrap_or([255, 255, 255, 255]);
            if cols.iter().all(|c| *c == first) {
                Some(Rgb([first[0], first[1], first[2]]))
            } else {
                None
            }
        });
        self.scene.objects.push(Object::new(
            id,
            chosen.clone(),
            "import",
            None,
            wmesh,
            Mat4::IDENTITY,
            color,
            true,
        ));
        self.scene.selection = vec![id];
        self.last_ref = Some(id);
        let mut line = format!("Imported \"{chosen}\" — {} tris ({ext}).", fmt_int(tris));
        if !strict {
            line.push_str(" Not watertight (run repair).");
        }
        let mut out = Outcome::ok(line, vec![id]);
        out.extra_lines = rm
            .notes
            .iter()
            .map(|n| format!("  {}", n.message))
            .collect();
        out.title = Some("Import".to_string());
        Ok(Some(out))
    }

    fn exec_add(
        &mut self,
        spec: &PrimSpec,
        name: Option<&str>,
        at_mm: Option<Vec3>,
    ) -> Result<Outcome, ExecError> {
        let mesh: Mesh = match spec {
            PrimSpec::Box { size } => primitives::box_mesh(*size),
            PrimSpec::Wedge { size } => primitives::wedge_mesh(*size),
            PrimSpec::Cylinder {
                radius,
                height,
                segments,
            } => primitives::cylinder_mesh(*radius, *height, *segments),
            PrimSpec::Cone {
                radius,
                top_radius,
                height,
                segments,
            } => primitives::cone_mesh(*radius, *top_radius, *height, *segments),
            PrimSpec::Sphere {
                radius,
                segments,
                rings,
            } => primitives::sphere_mesh(*radius, *segments, *rings),
            PrimSpec::Torus {
                major_radius,
                minor_radius,
                segments,
                tube_segments,
            } => primitives::torus_mesh(*major_radius, *minor_radius, *segments, *tube_segments),
        }
        .map_err(|e| ExecError::op(e.to_string()))?;
        let kind_key = spec.kind_key();
        let default_name = {
            let n = self.scene.next_counter(kind_key);
            format!("{kind_key} {n}")
        };
        let chosen = match name {
            Some(n) => {
                if self.scene.name_exists(n, None) {
                    return Err(ExecError::op(format!(
                        "an object named \"{n}\" already exists"
                    )));
                }
                n.to_string()
            }
            None => default_name,
        };
        let id = self.scene.alloc_id();
        let transform = at_mm.map(Mat4::translation).unwrap_or(Mat4::IDENTITY);
        self.scene.objects.push(Object::new(
            id,
            chosen.clone(),
            spec.kind_lower(),
            None,
            mesh,
            transform,
            None,
            true,
        ));
        self.scene.selection = vec![id];
        self.last_ref = Some(id);
        let line = match spec {
            PrimSpec::Box { size } => format!(
                "Added Box \"{chosen}\" — {} × {} × {} mm.",
                fmt_len(size[0]),
                fmt_len(size[1]),
                fmt_len(size[2])
            ),
            PrimSpec::Wedge { size } => format!(
                "Added Wedge \"{chosen}\" — {} × {} × {} mm.",
                fmt_len(size[0]),
                fmt_len(size[1]),
                fmt_len(size[2])
            ),
            PrimSpec::Cylinder {
                radius,
                height,
                segments,
            } => format!(
                "Added Cylinder \"{chosen}\" — radius {} mm, height {} mm, {} segments.",
                fmt_len(*radius),
                fmt_len(*height),
                segments
            ),
            PrimSpec::Cone {
                radius,
                height,
                segments,
                ..
            } => format!(
                "Added Cone \"{chosen}\" — radius {} mm, height {} mm, {} segments.",
                fmt_len(*radius),
                fmt_len(*height),
                segments
            ),
            PrimSpec::Sphere {
                radius,
                segments,
                rings,
            } => format!(
                "Added Sphere \"{chosen}\" — radius {} mm, {} × {} segments.",
                fmt_len(*radius),
                segments,
                rings
            ),
            PrimSpec::Torus {
                major_radius,
                minor_radius,
                segments,
                tube_segments,
            } => format!(
                "Added Torus \"{chosen}\" — major radius {} mm, minor radius {} mm, {} × {} segments.",
                fmt_len(*major_radius),
                fmt_len(*minor_radius),
                segments,
                tube_segments
            ),
        };
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some(format!("Add {kind_key}"));
        Ok(out)
    }

    fn exec_repair(
        &mut self,
        targets: Option<&Vec<String>>,
        thickness_mm: f64,
        cancel: &AtomicBool,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(targets, None)?;
        let world = self.scene.object(id).unwrap().world_mesh();
        let opts = fettle_repair::RepairOptions {
            wall_thickness_mm: Some(thickness_mm),
            ..Default::default()
        };
        let mut noop = |_: &str| {};
        let Some(outcome) = fettle_repair::repair_with_control(&world, &opts, &mut noop, cancel)
        else {
            return Err(ExecError::op("command was cancelled"));
        };
        let report = outcome.report;
        if report.result.issues_remaining > 0 || !report.result.watertight {
            return Err(ExecError::op(format!(
                "repair still has {} remaining issue(s)",
                report.result.issues_remaining
            )));
        }
        let name = self.scene.object(id).unwrap().name.clone();
        let fixed = report.result.issues_fixed;
        let found = report.result.issues_found;
        let before_tris = world.tris.len();
        let before_diag = diagnose(&world);
        let before_watertight = strict_watertight(&before_diag);
        let before_volume = world.signed_volume();
        let thin_warning = thin_wall_suffix(&report.issues, thickness_mm);
        let warnings = report.result.warnings;
        let mut line = if found == 0 && warnings > 0 {
            format!(
                "Checked \"{name}\" — {} warning{}, 0 issues to fix. Mesh is watertight.",
                warnings,
                if warnings == 1 { "" } else { "s" }
            )
        } else if found == 0 {
            format!("Already clean \"{name}\" — 0 issues found. Mesh is watertight.")
        } else {
            format!(
                "Repaired \"{name}\" — {found} found, {fixed} fixed, 0 remaining. Mesh is watertight."
            )
        };
        if let Some(w) = &thin_warning {
            line.push_str(w);
        }
        let after_mesh = outcome.mesh.clone();
        if let Some(o) = self.scene.object_mut(id) {
            o.set_mesh(outcome.mesh);
            o.transform = Mat4::IDENTITY;
        }
        let mut extra = Vec::new();
        for issue in &report.issues {
            extra.push(issue.found.clone());
            if let Some(f) = &issue.fixed {
                extra.push(f.clone());
            }
        }
        let mut out = Outcome::ok(line.clone(), vec![id]);
        out.title = Some("Repair".to_string());
        let remaining_category = report
            .issues
            .iter()
            .find(|i| matches!(i.outcome.as_str(), "unfixed" | "partial" | "flagged"))
            .map(|i| i.category.clone());
        let after_diag = diagnose(&after_mesh);
        let result_line = if found == 0 && warnings == 0 {
            format!(
                "Already clean — 0 issues found. Checked {} triangles; the model was not changed.",
                fmt_int(after_mesh.tris.len())
            )
        } else if found == 0 || (warnings > 0 && fixed == 0 && report.result.issues_remaining == 0)
        {
            let mut s = format!(
                "Checked — {} warning{}, 0 issues to fix. Mesh is watertight.",
                warnings,
                if warnings == 1 { "" } else { "s" }
            );
            if let Some(suffix) = thin_wall_suffix(&report.issues, thickness_mm) {
                s.push_str(&suffix);
            }
            s
        } else {
            format!(
                "Repaired — {found} found, {fixed} fixed, {} remaining. Mesh is watertight.",
                report.result.issues_remaining
            )
        };
        out.repair = Some(RepairMeta {
            before_tris,
            before_watertight,
            before_volume,
            after_tris: after_mesh.tris.len(),
            after_watertight: strict_watertight(&after_diag),
            after_volume: after_mesh.signed_volume(),
            status: report.result.status.clone(),
            found,
            fixed,
            remaining: report.result.issues_remaining,
            warnings: report.result.warnings,
            remaining_category,
            item_lines: extra,
            result_line,
            kernel_rejected: report.kernel_checked && !report.kernel_valid,
            self_intersections_checked: report.post.self_intersections_checked,
        });
        Ok(out)
    }

    /// Non-cancellable wrapper around [`Engine::repair_for_ui_with_cancel`] for
    /// synchronous UI paths (a cancel token that is never set).
    #[allow(clippy::too_many_arguments)]
    pub fn repair_for_ui(
        &mut self,
        target: Option<&str>,
        thickness_mm: f64,
        deep: bool,
        max_rounds: usize,
        max_time_s: f64,
        progress: &mut dyn FnMut(&str, usize, usize, usize),
    ) -> Result<Outcome, ExecError> {
        let cancel = AtomicBool::new(false);
        match self.repair_for_ui_with_cancel(
            target,
            thickness_mm,
            deep,
            max_rounds,
            max_time_s,
            progress,
            &cancel,
        )? {
            RepairUiOutcome::Done(out) => Ok(*out),
            // The local token is never set.
            RepairUiOutcome::Cancelled => Err(ExecError::op("repair was cancelled")),
        }
    }

    /// Repair (or deep-repair) one object for the UI. Unlike `Command::Repair`
    /// (which fails transactionally and leaves the scene unchanged when issues
    /// remain, per the script/CLI contract), a completed run returns an Outcome
    /// carrying `RepairMeta` so the Repair report dialog can show the honest
    /// partial result and offer deep repair. The scene is mutated and exactly
    /// one undo checkpoint is pushed only when the repair succeeds. A
    /// cancelled run returns `Cancelled` and leaves the scene, selection and
    /// undo history untouched (never reported as a partial repair).
    #[allow(clippy::too_many_arguments)]
    pub fn repair_for_ui_with_cancel(
        &mut self,
        target: Option<&str>,
        thickness_mm: f64,
        deep: bool,
        max_rounds: usize,
        max_time_s: f64,
        progress: &mut dyn FnMut(&str, usize, usize, usize),
        cancel: &AtomicBool,
    ) -> Result<RepairUiOutcome, ExecError> {
        let refs = target.map(|t| vec![t.to_string()]);
        let id = self.single_object(refs.as_ref(), None)?;
        let world = self.scene.object(id).unwrap().world_mesh();
        // The UI reports strict watertightness / issue counts, not the kernel
        // status; skipping the monolithic kernel validation keeps the tail of
        // a large repair cancellable within the latency target.
        let opts = fettle_repair::RepairOptions {
            validate_with_kernel: false,
            wall_thickness_mm: Some(thickness_mm),
            ..Default::default()
        };
        let outcome = if deep {
            let d = DeepRepairOptions {
                max_rounds,
                max_time_s,
            };
            match deep_repair_with_control(&world, &opts, &d, progress, cancel) {
                Some(out) => out.outcome,
                None => return Ok(RepairUiOutcome::Cancelled),
            }
        } else {
            let mut pass_progress = |phase: &str| progress(phase, 1, 1, 1);
            match fettle_repair::repair_with_control(&world, &opts, &mut pass_progress, cancel) {
                Some(out) => out,
                None => return Ok(RepairUiOutcome::Cancelled),
            }
        };
        if cancel.load(Ordering::Relaxed) {
            return Ok(RepairUiOutcome::Cancelled);
        }
        let fettle_repair::RepairOutcome {
            mesh: after_mesh,
            mut report,
        } = outcome;
        add_export_self_intersection_issue(&mut report, &after_mesh);
        let name = self.scene.object(id).unwrap().name.clone();
        let before_tris = world.tris.len();
        let before_diag = diagnose(&world);
        let before_watertight = strict_watertight(&before_diag);
        let before_volume = world.signed_volume();
        let after_diag = diagnose(&after_mesh);
        let after_watertight = strict_watertight(&after_diag);
        let after_volume = after_mesh.signed_volume();
        let found = report.result.issues_found;
        let fixed = report.result.issues_fixed;
        let remaining = report.result.issues_remaining;
        let warnings = report.result.warnings;
        let ok = remaining == 0 && after_watertight;
        let thin_warning = thin_wall_suffix(&report.issues, thickness_mm);
        let mut line = if ok {
            if found == 0 && warnings > 0 {
                format!(
                    "Checked \"{name}\" — {} warning{}, 0 issues to fix. Mesh is watertight.",
                    warnings,
                    if warnings == 1 { "" } else { "s" }
                )
            } else if found == 0 {
                format!("Already clean \"{name}\" — 0 issues found. Mesh is watertight.")
            } else {
                format!(
                    "Repaired \"{name}\" — {found} found, {fixed} fixed, 0 remaining. Mesh is watertight."
                )
            }
        } else {
            format!("Result: {}", partial_result_line(&report, after_watertight))
        };
        if ok && let Some(w) = &thin_warning {
            line.push_str(w);
        }
        let mut extra = Vec::new();
        for issue in &report.issues {
            extra.push(issue.found.clone());
            if let Some(f) = &issue.fixed {
                extra.push(f.clone());
            }
        }
        let remaining_category = report
            .issues
            .iter()
            .find(|i| matches!(i.outcome.as_str(), "unfixed" | "partial" | "flagged"))
            .map(|i| i.category.clone());
        if ok {
            let before_scene = self.scene.clone();
            let before_last = self.last_ref;
            if let Some(o) = self.scene.object_mut(id) {
                o.set_mesh(after_mesh.clone());
                o.transform = Mat4::IDENTITY;
            }
            let title = if deep { "Deep repair" } else { "Repair" }.to_string();
            self.undo.push(HistoryEntry {
                title: title.clone(),
                scene: before_scene,
                last_ref: before_last,
            });
            self.redo.clear();
            let mut out = Outcome::ok(line, vec![id]);
            out.title = Some(title);
            out.undoable = true;
            out.repair = Some(RepairMeta {
                before_tris,
                before_watertight,
                before_volume,
                after_tris: after_mesh.tris.len(),
                after_watertight,
                after_volume,
                status: report.result.status.clone(),
                found,
                fixed,
                remaining,
                warnings,
                remaining_category,
                item_lines: extra,
                result_line: partial_result_line(&report, after_watertight),
                kernel_rejected: report.kernel_checked && !report.kernel_valid,
                self_intersections_checked: report.post.self_intersections_checked,
            });
            Ok(RepairUiOutcome::Done(Box::new(out)))
        } else {
            let mut out = Outcome::ok(line, vec![id]);
            out.title = Some(if deep { "Deep repair" } else { "Repair" }.into());
            out.repair = Some(RepairMeta {
                before_tris,
                before_watertight,
                before_volume,
                after_tris: after_mesh.tris.len(),
                after_watertight,
                after_volume,
                status: report.result.status.clone(),
                found,
                fixed,
                remaining,
                warnings,
                remaining_category,
                item_lines: extra,
                result_line: partial_result_line(&report, after_watertight),
                kernel_rejected: report.kernel_checked && !report.kernel_valid,
                self_intersections_checked: report.post.self_intersections_checked,
            });
            Ok(RepairUiOutcome::Done(Box::new(out)))
        }
    }

    fn exec_duplicate(&mut self, targets: Option<&Vec<String>>) -> Result<Outcome, ExecError> {
        let ids = self.resolve_targets(targets)?;
        let mut created = Vec::new();
        let mut pairs = Vec::new();
        for id in ids {
            let Some(orig) = self.scene.object(id).cloned() else {
                return Err(ExecError::op("cannot duplicate a group"));
            };
            let base = format!("{} copy", orig.name);
            let new_name = if !self.scene.name_exists(&base, None) {
                base
            } else {
                let mut n = 2;
                loop {
                    let cand = format!("{} copy {n}", orig.name);
                    if !self.scene.name_exists(&cand, None) {
                        break cand;
                    }
                    n += 1;
                }
            };
            let new_id = self.scene.alloc_id();
            self.scene.objects.push(Object::new(
                new_id,
                new_name.clone(),
                orig.kind.clone(),
                orig.parent,
                orig.mesh.clone(),
                orig.transform,
                orig.color,
                orig.visible,
            ));
            if let Some(pid) = orig.parent
                && let Some(g) = self.scene.group_mut(pid)
            {
                g.children.push(new_id);
            }
            pairs.push((orig.name, new_name));
            created.push(new_id);
        }
        self.scene.selection = created.clone();
        self.last_ref = created.first().copied();
        let line = if pairs.len() == 1 {
            format!("Duplicated \"{}\" → \"{}\".", pairs[0].0, pairs[0].1)
        } else {
            let names: Vec<String> = pairs
                .iter()
                .map(|(a, b)| format!("\"{a}\" → \"{b}\""))
                .collect();
            format!("Duplicated {} objects: {}.", pairs.len(), names.join(", "))
        };
        let mut out = Outcome::ok(line, created);
        out.title = Some("Duplicate".to_string());
        Ok(out)
    }

    fn exec_delete(&mut self, targets: Option<&Vec<String>>) -> Result<Outcome, ExecError> {
        let ids = self.resolve_targets(targets)?;
        if ids.len() == 1 {
            let id = ids[0];
            if let Some(g) = self.scene.group(id).cloned() {
                let objs = self.scene.descendants_of_group(id);
                let mut all_groups = vec![id];
                // remove descendant groups
                let mut stack = vec![id];
                while let Some(gid) = stack.pop() {
                    if let Some(gg) = self.scene.group(gid) {
                        for &c in &gg.children {
                            if self.scene.is_group(c) {
                                all_groups.push(c);
                                stack.push(c);
                            }
                        }
                    }
                }
                self.scene.remove_objects(&objs);
                self.scene.groups.retain(|g| !all_groups.contains(&g.id));
                self.scene.selection.clear();
                if self.last_ref.is_some_and(|l| {
                    !self.scene.object(l).is_some() && !self.scene.group(l).is_some()
                }) {
                    self.last_ref = None;
                }
                let line = format!(
                    "Deleted \"{}\" ({}).",
                    g.name,
                    Self::word_objects(objs.len())
                );
                let mut out = Outcome::ok(line, objs);
                out.title = Some("Delete".to_string());
                return Ok(out);
            }
        }
        let mut names = Vec::new();
        let mut all_obj_ids = Vec::new();
        for &id in &ids {
            if self.scene.is_group(id) {
                let objs = self.scene.descendants_of_group(id);
                names.push(self.object_name(id));
                all_obj_ids.extend(objs);
            } else if let Some(o) = self.scene.object(id) {
                names.push(o.name.clone());
                all_obj_ids.push(id);
            }
        }
        for &id in &ids {
            if self.scene.is_group(id) {
                // detach and prune descendant groups
                let mut gids = vec![id];
                let mut stack = vec![id];
                while let Some(gid) = stack.pop() {
                    if let Some(gg) = self.scene.group(gid) {
                        for &c in &gg.children {
                            if self.scene.is_group(c) {
                                gids.push(c);
                                stack.push(c);
                            }
                        }
                    }
                }
                self.scene.groups.retain(|g| !gids.contains(&g.id));
            }
        }
        // detach groups from parents
        for g in &mut self.scene.groups {
            g.children.retain(|c| !all_obj_ids.contains(c));
        }
        self.scene.remove_objects(&all_obj_ids);
        self.scene.selection.clear();
        if self
            .last_ref
            .is_some_and(|l| self.scene.object(l).is_none() && self.scene.group(l).is_none())
        {
            self.last_ref = None;
        }
        let line = if names.len() == 1 && !ids.iter().any(|&i| self.scene.is_group(i)) {
            format!("Deleted \"{}\".", names[0])
        } else {
            let quoted: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
            format!("Deleted {} objects: {}.", names.len(), quoted.join(", "))
        };
        let mut out = Outcome::ok(line, all_obj_ids);
        out.title = Some("Delete".to_string());
        Ok(out)
    }

    fn exec_select(&mut self, targets: &SelectSpec) -> Result<Outcome, ExecError> {
        let ids: Vec<ObjId> = match targets {
            SelectSpec::Clear => Vec::new(),
            SelectSpec::All => self.scene.all_object_ids(),
            SelectSpec::Last => {
                let id = self.resolve_ref("last")?;
                vec![id]
            }
            SelectSpec::List(list) => {
                let mut v = Vec::new();
                for r in list {
                    let id = self.resolve_ref(r)?;
                    if !v.contains(&id) {
                        v.push(id);
                    }
                }
                v
            }
        };
        self.scene.selection = ids.clone();
        self.last_ref = ids.first().copied();
        let line = if ids.is_empty() {
            "Selection cleared.".to_string()
        } else if ids.len() == 1 {
            format!("Selected \"{}\".", self.object_name(ids[0]))
        } else {
            let mut parts = Vec::new();
            for (i, &id) in ids.iter().enumerate() {
                let n = self.object_name(id);
                if i == 0 {
                    parts.push(format!("\"{n}\" (primary)"));
                } else {
                    parts.push(format!("\"{n}\""));
                }
            }
            format!("Selected {} objects: {}.", ids.len(), parts.join(", "))
        };
        let mut out = Outcome::ok(line, ids);
        out.title = Some("Select".to_string());
        Ok(out)
    }

    fn object_targets_expanded(
        &self,
        targets: Option<&Vec<String>>,
    ) -> Result<Vec<ObjId>, ExecError> {
        let ids = self.resolve_targets(targets)?;
        let mut objs = Vec::new();
        for id in ids {
            if self.scene.is_group(id) {
                objs.extend(self.scene.expand_objects(id));
            } else {
                objs.push(id);
            }
        }
        objs.sort_by_key(|id| {
            self.scene
                .objects
                .iter()
                .position(|o| o.id == *id)
                .unwrap_or(usize::MAX)
        });
        Ok(objs)
    }

    fn word_objects(n: usize) -> String {
        if n == 1 {
            "1 object".to_string()
        } else {
            format!("{n} objects")
        }
    }

    fn word_glyphs(n: usize) -> String {
        if n == 1 {
            "1 glyph".to_string()
        } else {
            format!("{n} glyphs")
        }
    }

    fn exec_move(&mut self, by: Vec3, targets: Option<&Vec<String>>) -> Result<Outcome, ExecError> {
        let ids = self.object_targets_expanded(targets)?;
        for &id in &ids {
            if let Some(o) = self.scene.object_mut(id) {
                o.transform = Mat4::translation(by).mul(&o.transform);
            }
        }
        if ids.len() == 1 {
            let o = self.scene.object(ids[0]).unwrap();
            let origin = Vec3::new(
                o.transform.m[0][3],
                o.transform.m[1][3],
                o.transform.m[2][3],
            );
            let mut out = Outcome::ok(
                format!(
                    "Moved \"{}\" by {} mm — origin {} mm.",
                    o.name,
                    fmt_point(by),
                    fmt_point(origin)
                ),
                ids,
            );
            out.title = Some("Move".to_string());
            Ok(out)
        } else {
            let mut out = Outcome::ok(
                format!(
                    "Moved {} by {} mm.",
                    Self::word_objects(ids.len()),
                    fmt_point(by)
                ),
                ids,
            );
            out.title = Some("Move".to_string());
            Ok(out)
        }
    }

    fn exec_rotate(
        &mut self,
        rotation: &RotateSpec,
        degrees: f64,
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        let ids = self.object_targets_expanded(targets)?;
        let r = match rotation {
            RotateSpec::Axis { axis, .. } => Mat4::rotation_axis(*axis, degrees),
            RotateSpec::Euler(e) => Mat4::rotation_euler_deg(e[0], e[1], e[2]),
        };
        for &id in &ids {
            if let Some(o) = self.scene.object_mut(id) {
                o.transform = o.transform.mul(&r);
            }
        }
        let line = if ids.len() == 1 {
            let name = self.object_name(ids[0]);
            match rotation {
                RotateSpec::Euler(e) => format!(
                    "Rotated \"{name}\" by euler ({}, {}, {}) deg.",
                    fmt_len(e[0]),
                    fmt_len(e[1]),
                    fmt_len(e[2])
                ),
                RotateSpec::Axis { label, axis } => match label {
                    Some(l) => format!("Rotated \"{name}\" {} deg about {l}.", fmt_len(degrees)),
                    None => format!(
                        "Rotated \"{name}\" {} deg about axis {}.",
                        fmt_len(degrees),
                        fmt_plain_tuple(*axis)
                    ),
                },
            }
        } else {
            match rotation {
                RotateSpec::Euler(e) => format!(
                    "Rotated {} by euler ({}, {}, {}) deg.",
                    Self::word_objects(ids.len()),
                    fmt_len(e[0]),
                    fmt_len(e[1]),
                    fmt_len(e[2])
                ),
                RotateSpec::Axis { label, .. } => match label {
                    Some(l) => format!(
                        "Rotated {} {} deg about {l}.",
                        Self::word_objects(ids.len()),
                        fmt_len(degrees)
                    ),
                    None => format!(
                        "Rotated {} {} deg about axis.",
                        Self::word_objects(ids.len()),
                        fmt_len(degrees)
                    ),
                },
            }
        };
        let mut out = Outcome::ok(line, ids);
        out.title = Some("Rotate".to_string());
        Ok(out)
    }

    fn exec_scale(
        &mut self,
        factors: [f64; 3],
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        let ids = self.object_targets_expanded(targets)?;
        let s = Mat4::scale(Vec3::new(factors[0], factors[1], factors[2]));
        for &id in &ids {
            if let Some(o) = self.scene.object_mut(id) {
                o.transform = o.transform.mul(&s);
            }
        }
        let ft = format!(
            "({}, {}, {})",
            fmt_len(factors[0]),
            fmt_len(factors[1]),
            fmt_len(factors[2])
        );
        if ids.len() == 1 {
            let name = self.object_name(ids[0]);
            let bb = self.scene.object(ids[0]).unwrap().world_bbox();
            let e = bb.extents();
            let mut out = Outcome::ok(
                format!(
                    "Scaled \"{name}\" by {ft} — bbox {} × {} × {} mm.",
                    fmt_len(e.x),
                    fmt_len(e.y),
                    fmt_len(e.z)
                ),
                ids,
            );
            out.title = Some("Scale".to_string());
            Ok(out)
        } else {
            let mut out = Outcome::ok(
                format!("Scaled {} by {ft}.", Self::word_objects(ids.len())),
                ids,
            );
            out.title = Some("Scale".to_string());
            Ok(out)
        }
    }

    fn exec_snap(
        &mut self,
        mode: &SnapMode,
        step_mm: f64,
        to: Option<&str>,
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        match mode {
            SnapMode::Grid => {
                let ids = self.object_targets_expanded(targets)?;
                let mut changed = 0usize;
                for &id in &ids {
                    let delta = {
                        let o = self.scene.object(id).unwrap();
                        let origin = Vec3::new(
                            o.transform.m[0][3],
                            o.transform.m[1][3],
                            o.transform.m[2][3],
                        );
                        transforms::snap_grid_delta(origin, step_mm)
                    };
                    if delta.length() < 1e-9 {
                        changed += 0;
                    } else {
                        changed += 1;
                        if let Some(o) = self.scene.object_mut(id) {
                            o.transform = Mat4::translation(delta).mul(&o.transform);
                        }
                    }
                }
                let line = if ids.len() == 1 {
                    let o = self.scene.object(ids[0]).unwrap();
                    let origin = Vec3::new(
                        o.transform.m[0][3],
                        o.transform.m[1][3],
                        o.transform.m[2][3],
                    );
                    let mut s = format!(
                        "Snapped \"{}\" to grid {} mm — origin {} mm.",
                        self.object_name(ids[0]),
                        fmt_len(step_mm),
                        fmt_point(origin)
                    );
                    if changed == 0 {
                        s.push_str(" (unchanged)");
                    }
                    s
                } else {
                    format!(
                        "Snapped {} to grid {} mm.{}",
                        Self::word_objects(ids.len()),
                        fmt_len(step_mm),
                        if changed == 0 { " (unchanged)" } else { "" }
                    )
                };
                let mut out = Outcome::ok(line, ids);
                out.title = Some("Snap".to_string());
                Ok(out)
            }
            SnapMode::Vertex | SnapMode::Centre => {
                let Some(to_ref) = to else {
                    return Err(ExecError::op("snap mode needs a \"to\" object"));
                };
                let to_id = self.resolve_ref(to_ref)?;
                self.require_object(to_id)?;
                let ids = self.object_targets_expanded(targets)?;
                let id = ids[0];
                let a_bbox = self.scene.object(id).unwrap().world_bbox();
                let b_bbox = self.scene.object(to_id).unwrap().world_bbox();
                let delta = match mode {
                    SnapMode::Vertex => transforms::snap_vertex_delta(&a_bbox, &b_bbox),
                    SnapMode::Centre => transforms::snap_centre_delta(&a_bbox, &b_bbox),
                    SnapMode::Grid => unreachable!(),
                };
                let unchanged = delta.length() < 1e-9;
                if let Some(o) = self.scene.object_mut(id) {
                    o.transform = Mat4::translation(delta).mul(&o.transform);
                }
                let to_name = self.object_name(to_id);
                let name = self.object_name(id);
                let line = match mode {
                    SnapMode::Vertex => {
                        let o = self.scene.object(id).unwrap();
                        let origin = Vec3::new(
                            o.transform.m[0][3],
                            o.transform.m[1][3],
                            o.transform.m[2][3],
                        );
                        let mut s = format!(
                            "Snapped \"{name}\" vertex to \"{to_name}\" — origin {} mm.",
                            fmt_point(origin)
                        );
                        if unchanged {
                            s.push_str(" (unchanged)");
                        }
                        s
                    }
                    SnapMode::Centre => {
                        let c = self.scene.object(id).unwrap().world_bbox().center();
                        let mut s = format!(
                            "Snapped \"{name}\" centre to \"{to_name}\" — bbox centre {} mm.",
                            fmt_point(c)
                        );
                        if unchanged {
                            s.push_str(" (unchanged)");
                        }
                        s
                    }
                    SnapMode::Grid => unreachable!(),
                };
                let mut out = Outcome::ok(line, vec![id]);
                out.title = Some("Snap".to_string());
                Ok(out)
            }
        }
    }

    fn exec_group(
        &mut self,
        targets: Option<&Vec<String>>,
        name: Option<&str>,
    ) -> Result<Outcome, ExecError> {
        let ids = self.resolve_targets(targets)?;
        let chosen = match name {
            Some(n) => {
                if self.scene.name_exists(n, None) {
                    return Err(ExecError::op(format!(
                        "an object named \"{n}\" already exists"
                    )));
                }
                n.to_string()
            }
            None => {
                let n = self.scene.next_counter("Group");
                format!("Group {n}")
            }
        };
        let gid = self.scene.alloc_id();
        let mut children = Vec::new();
        for id in &ids {
            // avoid grouping a group into its own descendant
            if self.scene.is_group(*id) && self.scene.is_ancestor(*id, gid) {
                return Err(ExecError::op("cannot group a group into itself"));
            }
            self.scene.detach_object(*id);
            self.scene.detach_group(*id);
            children.push(*id);
        }
        let group = Group {
            id: gid,
            name: chosen.clone(),
            parent: None,
            children: children.clone(),
            visible: true,
        };
        self.scene.groups.push(group);
        for &c in &children {
            if let Some(o) = self.scene.object_mut(c) {
                o.parent = Some(gid);
            } else if let Some(g) = self.scene.group_mut(c) {
                g.parent = Some(gid);
            }
        }
        self.scene.selection = vec![gid];
        self.last_ref = Some(gid);
        let line = format!(
            "Grouped {} into \"{chosen}\".",
            Self::word_objects(children.len())
        );
        let mut out = Outcome::ok(line, vec![gid]);
        out.title = Some("Group".to_string());
        Ok(out)
    }

    fn exec_ungroup(&mut self, target: Option<&String>) -> Result<Outcome, ExecError> {
        let gid = if let Some(t) = target {
            self.resolve_ref(t)?
        } else {
            let ids = self.resolve_targets(None)?;
            ids[0]
        };
        let Some(g) = self.scene.group(gid).cloned() else {
            return Err(ExecError::op(format!(
                "\"{}\" is not a group",
                self.object_name(gid)
            )));
        };
        let children = g.children.clone();
        for &c in &children {
            if let Some(o) = self.scene.object_mut(c) {
                o.parent = g.parent;
            } else if let Some(gg) = self.scene.group_mut(c) {
                gg.parent = g.parent;
            }
        }
        if let Some(pid) = g.parent
            && let Some(pg) = self.scene.group_mut(pid)
        {
            // replace group id by its children in the parent's child list
            if let Some(pos) = pg.children.iter().position(|&c| c == gid) {
                pg.children.remove(pos);
                for (i, &c) in children.iter().enumerate() {
                    pg.children.insert(pos + i, c);
                }
            }
        }
        self.scene.groups.retain(|x| x.id != gid);
        self.scene.selection = children.clone();
        self.last_ref = children.first().copied();
        let line = format!(
            "Ungrouped \"{}\" into {}.",
            g.name,
            Self::word_objects(children.len())
        );
        let mut out = Outcome::ok(line, children);
        out.title = Some("Ungroup".to_string());
        Ok(out)
    }

    fn exec_boolean(
        &mut self,
        op: &BoolOpSpec,
        targets: Option<&Vec<String>>,
        name: Option<&str>,
    ) -> Result<Outcome, ExecError> {
        let raw_ids = self.resolve_targets(targets)?;
        for &id in &raw_ids {
            if self.scene.is_group(id) {
                return Err(ExecError::op(format!(
                    "group \"{}\" cannot be a boolean operand; ungroup it first",
                    self.object_name(id)
                )));
            }
        }
        if raw_ids.len() < 2 {
            return Err(ExecError::op(format!(
                "needs at least 2 solid objects; selection has {}",
                raw_ids.len()
            )));
        }
        let names: Vec<String> = raw_ids.iter().map(|&id| self.object_name(id)).collect();
        let mut meshes = Vec::new();
        let mut deep_notes: Vec<String> = Vec::new();
        for &id in &raw_ids {
            let o = self.scene.object(id).unwrap();
            let world = o.world_mesh();
            let d = diagnose(&world);
            let mut mesh = world;
            if !strict_watertight(&d) {
                // D7: combine automatically runs repair, and deep repair when
                // the normal pass leaves blocking issues (fettle run booleans
                // and UI Combine actions share this engine path).
                let opts = fettle_repair::RepairOptions::default();
                let mut outcome = fettle_repair::repair_with_options(&mesh, &opts);
                let normal_ok = outcome.report.result.issues_remaining == 0
                    && strict_watertight(&diagnose(&outcome.mesh));
                if !normal_ok {
                    let mut noop = |_p: &str, _r: usize, _d: usize, _t: usize| {};
                    let dout = deep_repair_with_options(
                        &mesh,
                        &opts,
                        &DeepRepairOptions::default(),
                        &mut noop,
                    );
                    let deep_ok =
                        dout.deep.watertight && dout.outcome.report.result.issues_remaining == 0;
                    if deep_ok
                        || dout.outcome.report.result.issues_remaining
                            < outcome.report.result.issues_remaining
                    {
                        outcome = dout.outcome;
                        deep_notes.push(format!("Deep repair was used for {}.", o.name));
                    }
                }
                let gate = fettle_ops::booleans::operand_repair_gate(&outcome.report);
                mesh = outcome.mesh;
                if let fettle_ops::booleans::OperandGateDecision::Block {
                    category: Some(category),
                    ..
                } = gate
                    && category == "self_intersections"
                    && strict_watertight(&diagnose(&mesh))
                {
                    // D-F13-10: a repair-introduced (pre == 0, post > 0)
                    // self-intersection must block even though strict topology
                    // ignores self-intersections.
                    return Err(ExecError::op_reason(
                        format!(
                            "\"{}\" has new self-intersections after repair — repair it before {}.",
                            o.name,
                            bool_op_gerund(op)
                        ),
                        OpReason::SelfIntersectingResult,
                    ));
                }
            }
            if !strict_watertight(&diagnose(&mesh)) {
                return Err(ExecError::op_reason(
                    format!(
                        "\"{}\" is not a closed solid — repair it before {}.",
                        o.name,
                        bool_op_gerund(op)
                    ),
                    OpReason::OperandNotClosed,
                ));
            }
            meshes.push(mesh);
        }
        let boolean_result = booleans::nary_boolean_detailed(op.to_ops(), &meshes)
            .map_err(|e| boolean_op_error(op, &e))?;
        let result_mesh = boolean_result.mesh;
        let inherited_note = boolean_inherited_note(&names, &boolean_result.inherited_operands);
        let formula = match op {
            BoolOpSpec::Merge => names
                .iter()
                .map(|n| format!("\"{n}\""))
                .collect::<Vec<_>>()
                .join(" + "),
            BoolOpSpec::Intersect => names
                .iter()
                .map(|n| format!("\"{n}\""))
                .collect::<Vec<_>>()
                .join(" & "),
            BoolOpSpec::Subtract => {
                if names.len() == 2 {
                    format!("\"{}\" − \"{}\"", names[0], names[1])
                } else {
                    let rest: Vec<String> = names[1..].iter().map(|n| format!("\"{n}\"")).collect();
                    format!("\"{}\" − ({})", names[0], rest.join(" + "))
                }
            }
        };
        let title = format!("Boolean — {}", op.label());
        let prefix = format!(
            "Boolean: {} ({} operands) — {formula} → ",
            op.label(),
            names.len()
        );
        let primary_id = raw_ids[0];
        match result_mesh {
            None => {
                // Empty result: operands removed, no object created, selection cleared.
                let objs: Vec<ObjId> = raw_ids.clone();
                for &id in &objs {
                    self.scene.detach_object(id);
                }
                self.scene.remove_objects(&objs);
                self.scene.selection.clear();
                if self.last_ref.is_some_and(|l| objs.contains(&l)) {
                    self.last_ref = None;
                }
                let mut out = Outcome::ok(format!("{prefix}empty — nothing remains."), Vec::new());
                out.inputs = Some(names);
                out.empty = Some(true);
                out.title = Some(title);
                out.extra_lines = deep_notes;
                Ok(out)
            }
            Some(mesh) => {
                let orig_name = self.object_name(primary_id);
                let result_name = match name {
                    Some(n) => {
                        if self.scene.name_exists(n, Some(primary_id))
                            && !raw_ids.iter().any(|&id| self.object_name(id) == n)
                        {
                            return Err(ExecError::op(format!(
                                "an object named \"{n}\" already exists"
                            )));
                        }
                        n.to_string()
                    }
                    None => orig_name,
                };
                let tris = mesh.tris.len();
                let primary_obj = self.scene.object(primary_id).unwrap().clone();
                // Remove other operands
                for &id in &raw_ids[1..] {
                    self.scene.detach_object(id);
                }
                self.scene.remove_objects(&raw_ids[1..]);
                if let Some(o) = self.scene.object_mut(primary_id) {
                    o.set_mesh(mesh);
                    o.transform = Mat4::IDENTITY;
                    o.name = result_name.clone();
                    o.kind = "boolean".to_string();
                    o.color = primary_obj.color;
                    o.visible = primary_obj.visible;
                }
                self.scene.selection = vec![primary_id];
                self.last_ref = Some(primary_id);
                let mut out = Outcome::ok(
                    format!(
                        "{prefix}\"{result_name}\" (1 object, {} tris).",
                        fmt_int(tris)
                    ),
                    vec![primary_id],
                );
                out.inputs = Some(names);
                out.empty = Some(false);
                out.title = Some(title);
                if let Some(note) = inherited_note {
                    out.notes.push(note.clone());
                    out.extra_lines.push(note);
                }
                out.extra_lines.extend(deep_notes);
                Ok(out)
            }
        }
    }

    fn replace_object_with_parts(
        &mut self,
        target_id: ObjId,
        mut parts: Vec<(String, Mesh, Vec3)>,
    ) -> Vec<ObjId> {
        let target = self.scene.object(target_id).unwrap().clone();
        let pos = self
            .scene
            .objects
            .iter()
            .position(|o| o.id == target_id)
            .unwrap_or(self.scene.objects.len());
        self.scene.detach_object(target_id);
        // remove from parent's children at slot, remember slot
        let mut parent_slot = None;
        if let Some(pid) = target.parent
            && let Some(g) = self.scene.group_mut(pid)
            && let Some(p) = g.children.iter().position(|&c| c == target_id)
        {
            g.children.remove(p);
            parent_slot = Some((pid, p));
        }
        self.scene.objects.remove(pos);
        let mut new_ids = Vec::new();
        for (i, (name, mesh, _bbox_min)) in parts.drain(..).enumerate() {
            let id = self.scene.alloc_id();
            let obj = Object::new(
                id,
                name,
                "cut",
                target.parent,
                mesh,
                Mat4::IDENTITY,
                target.color,
                target.visible,
            );
            self.scene.objects.insert(pos + i, obj);
            if let Some((pid, p)) = parent_slot
                && let Some(g) = self.scene.group_mut(pid)
            {
                g.children.insert(p + i, id);
            }
            new_ids.push(id);
        }
        new_ids
    }

    fn exec_cut(
        &mut self,
        plane: &PlaneSpec,
        keep: &str,
        target: Option<&String>,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let name = self.object_name(id);
        let world = self.scene.object(id).unwrap().world_mesh();
        let (point, normal) = match plane {
            PlaneSpec::Axis { axis, offset_mm } => {
                let n = match axis.as_str() {
                    "x" => Vec3::new(1.0, 0.0, 0.0),
                    "y" => Vec3::new(0.0, 1.0, 0.0),
                    _ => Vec3::new(0.0, 0.0, 1.0),
                };
                (n * *offset_mm, n)
            }
            PlaneSpec::PointNormal { point, normal } => (*point, *normal),
        };
        let keep_enum = match keep {
            "top" => cut::CutKeep::Top,
            "bottom" => cut::CutKeep::Bottom,
            _ => cut::CutKeep::Both,
        };
        let parts = cut::cut_mesh(&world, point, normal, keep_enum).map_err(|e| {
            if e.reason == OpReason::Other {
                ExecError::op(e.message)
            } else {
                ExecError::op_reason(e.message, e.reason)
            }
        })?;
        let mut new_parts: Vec<(String, Mesh, Vec3)> = Vec::new();
        let top_name = format!("{name} top");
        let bottom_name = format!("{name} bottom");
        if parts.bottom.is_some() && self.scene.name_exists(&bottom_name, Some(id)) {
            return Err(ExecError::op(format!(
                "an object named \"{bottom_name}\" already exists"
            )));
        }
        if parts.top.is_some() && self.scene.name_exists(&top_name, Some(id)) {
            return Err(ExecError::op(format!(
                "an object named \"{top_name}\" already exists"
            )));
        }
        if let Some(m) = &parts.bottom {
            new_parts.push((bottom_name.clone(), m.clone(), Vec3::ZERO));
        }
        if let Some(m) = &parts.top {
            new_parts.push((top_name.clone(), m.clone(), Vec3::ZERO));
        }
        let ids = self.replace_object_with_parts(id, new_parts.clone());
        self.scene.selection = ids.clone();
        self.last_ref = ids.first().copied();
        let desc = |mesh: &Mesh| {
            format!(
                "({} tris, {} mm³)",
                fmt_int(mesh.tris.len()),
                fmt_vol(mesh.signed_volume())
            )
        };
        let parts_line = match (keep, &parts.bottom, &parts.top) {
            ("both", Some(b), Some(t)) => {
                format!("\"{bottom_name}\" {}, \"{top_name}\" {}", desc(b), desc(t))
            }
            ("top", _, Some(t)) => format!("\"{top_name}\" {}", desc(t)),
            ("bottom", Some(b), _) => format!("\"{bottom_name}\" {}", desc(b)),
            _ => String::new(),
        };
        let where_str = match plane {
            PlaneSpec::Axis { axis, offset_mm } => {
                format!("at {axis} = {} mm", fmt_len(*offset_mm))
            }
            PlaneSpec::PointNormal { point, normal } => format!(
                "at plane through {} mm, normal {}",
                fmt_point(*point),
                fmt_point(*normal)
            ),
        };
        let line = format!("Cut: keep {keep} {where_str} — \"{name}\" → {parts_line}.");
        let mut out = Outcome::ok(line, ids);
        out.title = Some("Cut".to_string());
        Ok(out)
    }

    fn exec_hollow(
        &mut self,
        thickness_mm: f64,
        target: Option<&String>,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let name = self.object_name(id);
        let world = self.scene.object(id).unwrap().world_mesh();
        let no_cavity = || {
            ExecError::op(format!(
                "wall thickness {} mm leaves no cavity in \"{name}\". Use a thinner wall.",
                fmt_len(thickness_mm)
            ))
        };
        if !hollow::has_cavity_room(&world, thickness_mm) {
            return Err(no_cavity());
        }
        let res = hollow::hollow_mesh(&world, thickness_mm).map_err(|e| {
            let m = e.to_string();
            if m.contains("no cavity") {
                no_cavity()
            } else {
                ExecError::op(m)
            }
        })?;
        if let Some(o) = self.scene.object_mut(id) {
            o.set_mesh(res.mesh);
            o.transform = Mat4::IDENTITY;
        }
        let line = format!(
            "Hollowed \"{name}\" — {} mm wall (method: {}).",
            fmt_len(thickness_mm),
            res.method.as_str()
        );
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some("Hollow".to_string());
        Ok(out)
    }

    fn exec_simplify(
        &mut self,
        spec: &SimplifySpec,
        target: Option<&String>,
        cancel: &AtomicBool,
        progress: &dyn Fn(f64),
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let name = self.object_name(id);
        let world = self.scene.object(id).unwrap().world_mesh();
        let res = match spec {
            SimplifySpec::Ratio(r) => {
                repair_simplify::simplify_ratio_with_progress(&world, *r, progress, cancel)
            }
            SimplifySpec::Target(t) => {
                repair_simplify::simplify_to_target_with_progress(&world, *t, progress, cancel)
            }
        }
        .map_err(|msg: String| {
            if msg == repair_simplify::SIMPLIFY_CANCELLED {
                ExecError::op("simplification was cancelled")
            } else if msg.contains("not closed and manifold")
                || msg.contains("mesh is not watertight — run repair first")
            {
                // Canonical user-facing copy so engine, CLI/script and UI all
                // surface the same input-watertight error.
                ExecError::op("Could not simplify: mesh is not watertight — run repair first.")
            } else if msg.starts_with("kernel could not simplify") {
                ExecError::op("the mesh could not be simplified (kernel rejected it)")
            } else {
                ExecError::op(msg)
            }
        })?;
        if cancel.load(Ordering::Relaxed) {
            return Err(ExecError::op("simplification was cancelled"));
        }
        if let Some(o) = self.scene.object_mut(id) {
            o.set_mesh(res.mesh);
            o.transform = Mat4::IDENTITY;
        }
        let line = format!(
            "Simplified \"{name}\" — {} → {} tris (−{}%), volume change {}%.",
            fmt_int(res.before_triangles),
            fmt_int(res.after_triangles),
            fmt_pct(res.reduction_pct),
            fmt_pct(res.volume_change_pct)
        );
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some("Simplify".to_string());
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn exec_emboss(
        &mut self,
        text: &str,
        font_path: &std::path::Path,
        font_display: &str,
        size_mm: f64,
        depth_mm: f64,
        raised: bool,
        placement: &EmbossPlacement,
        target: Option<&String>,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let name = self.object_name(id);
        let world = self.scene.object(id).unwrap().world_mesh();
        let p = match placement {
            EmbossPlacement::Named(f) => emboss::FacePlacement::Named(f.clone()),
            EmbossPlacement::Plane { point, normal } => emboss::FacePlacement::Plane {
                point: *point,
                normal: *normal,
            },
        };
        let (mesh, glyphs, _area) = emboss::emboss_mesh(
            &world, font_path, text, size_mm, depth_mm, raised, &p,
        )
        .map_err(|e| {
            let m = e.to_string();
            if m.contains("not a valid TrueType/OpenType font") {
                ExecError::op(format!(
                    "cannot read font \"{font_display}\": not a valid TrueType/OpenType font"
                ))
            } else {
                ExecError::op(m)
            }
        })?;
        if let Some(o) = self.scene.object_mut(id) {
            o.set_mesh(mesh);
            o.transform = Mat4::IDENTITY;
        }
        let mode = if raised { "raised" } else { "engraved" };
        let line = format!(
            "Embossed \"{text}\" on \"{name}\" — {mode} {} mm, {}.",
            fmt_len(depth_mm),
            Self::word_glyphs(glyphs)
        );
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some("Emboss".to_string());
        Ok(out)
    }

    fn exec_settle(
        &mut self,
        face: Option<&SettleFace>,
        target: Option<&String>,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let name = self.object_name(id);
        let world = self.scene.object(id).unwrap().world_mesh();
        let selector = match face {
            None => None,
            Some(SettleFace::Index(i)) => Some(*i),
            Some(SettleFace::Named(dir)) => {
                let faces = settle::planar_faces(&world);
                let want = match dir.as_str() {
                    "top" => Vec3::new(0.0, 0.0, 1.0),
                    "bottom" => Vec3::new(0.0, 0.0, -1.0),
                    "right" => Vec3::new(1.0, 0.0, 0.0),
                    "left" => Vec3::new(-1.0, 0.0, 0.0),
                    "back" => Vec3::new(0.0, 1.0, 0.0),
                    "front" => Vec3::new(0.0, -1.0, 0.0),
                    _ => {
                        return Err(ExecError::op(format!("unknown settle face \"{dir}\"")));
                    }
                };
                let found = faces
                    .iter()
                    .filter(|f| f.normal.dot(want) > 0.999)
                    .max_by(|a, b| {
                        a.area
                            .partial_cmp(&b.area)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then_with(|| b.index.cmp(&a.index))
                    });
                match found {
                    Some(f) => Some(f.index),
                    None => {
                        return Err(ExecError::op(format!(
                            "no planar {dir} face was found to settle on"
                        )));
                    }
                }
            }
        };
        let res =
            settle::settle_mesh(&world, selector).map_err(|e| ExecError::op(e.to_string()))?;
        if let Some(o) = self.scene.object_mut(id) {
            o.set_mesh(res.mesh);
            o.transform = Mat4::IDENTITY;
        }
        let line = format!(
            "Settled \"{name}\" on face {} — height {} mm, grounded at z = 0.",
            res.face_index,
            fmt_len(res.height_mm)
        );
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some("Settle".to_string());
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn exec_lithophane(
        &mut self,
        image_path: &std::path::Path,
        image_display: &str,
        width_mm: f64,
        height_mm: f64,
        min_thickness_mm: f64,
        max_thickness_mm: f64,
        resolution_mm: f64,
        invert: bool,
        name: Option<&str>,
    ) -> Result<Outcome, ExecError> {
        let params = relief::LithophaneParams {
            image_path: image_path.to_path_buf(),
            width_mm,
            height_mm,
            min_thickness_mm,
            max_thickness_mm,
            resolution_mm,
            invert,
        };
        let res = relief::lithophane(&params).map_err(|e| ExecError::op(e.to_string()))?;
        let chosen = match name {
            Some(n) => {
                if self.scene.name_exists(n, None) {
                    return Err(ExecError::op(format!(
                        "an object named \"{n}\" already exists"
                    )));
                }
                n.to_string()
            }
            None => {
                let n = self.scene.next_counter("Lithophane");
                format!("Lithophane {n}")
            }
        };
        let id = self.scene.alloc_id();
        self.scene.objects.push(Object::new(
            id,
            chosen.clone(),
            "lithophane",
            None,
            res.mesh,
            Mat4::IDENTITY,
            None,
            true,
        ));
        self.scene.selection = vec![id];
        self.last_ref = Some(id);
        let line = format!(
            "Lithophane \"{chosen}\" from {image_display} — {} × {} mm, thickness {:.1}–{:.1} mm, {} × {} grid.",
            fmt_len(width_mm),
            fmt_len(height_mm),
            min_thickness_mm,
            max_thickness_mm,
            res.grid_x,
            res.grid_y
        );
        let mut out = Outcome::ok(line, vec![id]);
        out.title = Some("Lithophane".to_string());
        Ok(out)
    }

    fn exec_rename(
        &mut self,
        target: Option<&String>,
        new_name: &str,
    ) -> Result<Outcome, ExecError> {
        let id = self.single_object(None, target)?;
        let old = self.object_name(id);
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err(ExecError::op("name cannot be empty"));
        }
        if self.scene.name_exists(new_name, Some(id)) {
            return Err(ExecError::op(format!(
                "Name \"{new_name}\" is already used."
            )));
        }
        if let Some(o) = self.scene.object_mut(id) {
            o.name = new_name.to_string();
        }
        let mut out = Outcome::ok(format!("Renamed \"{old}\" → \"{new_name}\"."), vec![id]);
        out.title = Some("Rename".to_string());
        Ok(out)
    }

    fn exec_set_visible(
        &mut self,
        visible: bool,
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        let ids = self.resolve_targets(targets)?;
        let mut names = Vec::new();
        for &id in &ids {
            if let Some(o) = self.scene.object_mut(id) {
                o.visible = visible;
                names.push(o.name.clone());
            } else if let Some(g) = self.scene.group_mut(id) {
                g.visible = visible;
                names.push(g.name.clone());
            }
        }
        let line = if names.len() == 1 {
            format!(
                "{} \"{}\".",
                if visible { "Shown" } else { "Hidden" },
                names[0]
            )
        } else {
            format!(
                "{} {} objects.",
                if visible { "Shown" } else { "Hidden" },
                names.len()
            )
        };
        let mut out = Outcome::ok(line, ids);
        out.title = Some("Set visibility".to_string());
        Ok(out)
    }

    fn exec_set_color(
        &mut self,
        color: Rgb,
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        let ids = self.object_targets_expanded(targets)?;
        for &id in &ids {
            if let Some(o) = self.scene.object_mut(id) {
                o.color = Some(color);
            }
        }
        let line = if ids.len() == 1 {
            format!(
                "Set colour \"{}\" → {}.",
                self.object_name(ids[0]),
                color.to_hex()
            )
        } else {
            format!(
                "Set colour {} → {}.",
                Self::word_objects(ids.len()),
                color.to_hex()
            )
        };
        let mut out = Outcome::ok(line, ids);
        out.title = Some("Set colour".to_string());
        Ok(out)
    }

    fn exec_export(
        &mut self,
        path: &std::path::Path,
        display_path: &str,
        targets: Option<&Vec<String>>,
    ) -> Result<Outcome, ExecError> {
        let ids: Vec<ObjId> = if let Some(refs) = targets {
            let mut v = Vec::new();
            for r in refs {
                let id = self.resolve_ref(r)?;
                if self.scene.is_group(id) {
                    for oid in self.scene.expand_objects(id) {
                        if !v.contains(&oid) {
                            v.push(oid);
                        }
                    }
                } else if !v.contains(&id) {
                    v.push(id);
                }
            }
            v
        } else if !self.scene.selection.is_empty() {
            let sel = self.scene.selection.clone();
            let mut v = Vec::new();
            for id in sel {
                if self.scene.is_group(id) {
                    for oid in self.scene.expand_objects(id) {
                        if !v.contains(&oid) {
                            v.push(oid);
                        }
                    }
                } else if !v.contains(&id) {
                    v.push(id);
                }
            }
            v
        } else {
            self.scene.visible_object_ids()
        };
        if ids.is_empty() {
            return Err(ExecError::op("nothing to export (the scene is empty)"));
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mut positions: Vec<Vec3> = Vec::new();
        let mut tris: Vec<[u32; 3]> = Vec::new();
        let mut colors: Vec<[u8; 4]> = Vec::new();
        let mut any_color = false;
        let mut distinct_colors: std::collections::BTreeSet<[u8; 3]> =
            std::collections::BTreeSet::new();
        for &id in &ids {
            let o = self.scene.object(id).unwrap();
            let wm = o.world_mesh();
            let off = positions.len() as u32;
            positions.extend_from_slice(&wm.positions);
            for t in &wm.tris {
                tris.push([t[0] + off, t[1] + off, t[2] + off]);
            }
            let rgba = o.color.map(|c| c.to_rgba()).unwrap_or([255, 255, 255, 255]);
            if let Some(c) = o.color {
                any_color = true;
                distinct_colors.insert(c.0);
            }
            for _ in 0..wm.positions.len() {
                colors.push(rgba);
            }
        }
        let mesh = Mesh { positions, tris };
        let supports_color = matches!(ext.as_str(), "3mf" | "ply");
        let write_colors: Option<&[[u8; 4]]> = if supports_color && any_color {
            Some(colors.as_slice())
        } else {
            None
        };
        fettle_io::write_mesh_colored(path, &mesh, write_colors).map_err(|e| match e {
            fettle_io::IoError::Io(ioe) => match ioe.kind() {
                std::io::ErrorKind::PermissionDenied => ExecError::fatal(format!(
                    "cannot write {display_path}: permission denied. Choose a writable path with -o <dir> or fix the script path."
                )),
                std::io::ErrorKind::NotFound => ExecError::fatal(format!(
                    "cannot write {display_path}: the folder does not exist. Create it or choose another path with -o <dir>."
                )),
                _ => ExecError::fatal(format!(
                    "cannot write {display_path}: the output could not be written. Choose another path."
                )),
            },
            _ => ExecError::fatal(format!(
                "cannot write {display_path}: the output could not be written. Choose another path."
            )),
        })?;
        self.outputs.push(display_path.to_string());
        let tris_n = mesh.tris.len();
        let color_part = if ext == "3mf" && any_color {
            let n = distinct_colors.len();
            format!(", {} {}", n, if n == 1 { "colour" } else { "colours" })
        } else {
            String::new()
        };
        let line = if ids.len() == 1 {
            format!(
                "Exported \"{}\" → {display_path} ({} tris{color_part}).",
                self.object_name(ids[0]),
                fmt_int(tris_n)
            )
        } else {
            format!(
                "Exported {} objects → {display_path} ({} tris{color_part}).",
                ids.len(),
                fmt_int(tris_n)
            )
        };
        Ok(Outcome::ok(line, ids))
    }
}

#[cfg(test)]
mod thin_wall_format_tests {
    use super::*;
    use std::collections::BTreeMap;

    fn thin_wall_issue(min_mm: f64, threshold_mm: f64) -> ReportIssue {
        let mut detail = BTreeMap::new();
        detail.insert("min_thickness_mm".to_string(), serde_json::json!(min_mm));
        detail.insert("threshold_mm".to_string(), serde_json::json!(threshold_mm));
        ReportIssue {
            category: "thin_walls".to_string(),
            severity: "warning".to_string(),
            count: 19,
            outcome: "unchanged".to_string(),
            found: "Found 19 thin-wall areas (warning).".to_string(),
            fixed: None,
            detail,
        }
    }

    fn thin_wall_report(issue: ReportIssue) -> fettle_repair::RepairReport {
        fettle_repair::RepairReport {
            schema: "fettle.repair-report/1".to_string(),
            file: None,
            command: None,
            combine: None,
            notes: Vec::new(),
            input: fettle_repair::ReportInput::default(),
            result: fettle_repair::ReportResult {
                status: "checked".to_string(),
                triangles: 12,
                watertight: true,
                volume_mm3: 1.0,
                issues_found: 0,
                issues_fixed: 0,
                issues_remaining: 0,
                warnings: 1,
                simplify: None,
            },
            issues: vec![issue],
            issues_found: Vec::new(),
            verdict: "checked".to_string(),
            actions_taken: Vec::new(),
            warnings: Vec::new(),
            triangles_before: 12,
            triangles_after: 12,
            volume_before: 1.0,
            volume_after: 1.0,
            geometry_changed: false,
            kernel_valid: true,
            kernel_checked: true,
            kernel_status: "NoError".to_string(),
            pre: fettle_geom::Diagnostics::default(),
            post: fettle_geom::Diagnostics::default(),
            deep: None,
        }
    }

    #[test]
    fn thin_wall_status_suffix_matches_repair_result_sentence_digits() {
        // Dragon-head class thickness: 0.014 mm must read 0.01, never 0.
        let issue = thin_wall_issue(0.014, 0.8);
        let suffix = thin_wall_suffix(std::slice::from_ref(&issue), 0.8).expect("thin-wall suffix");
        assert_eq!(suffix, " Warning: thin walls — thinnest 0.01 mm < 0.8 mm.");
        let report = thin_wall_report(issue);
        let sentence = fettle_repair::report_result_sentence(&report, true);
        assert!(
            sentence.ends_with(&suffix),
            "dialog result must carry the same thin-wall digits: {sentence:?}"
        );
        assert!(sentence.contains("thinnest 0.01 mm < 0.8 mm"), "{sentence}");
    }

    #[test]
    fn thin_wall_suffix_absent_without_thin_wall_issue() {
        assert!(thin_wall_suffix(&[], 0.8).is_none());
        let mut other = thin_wall_issue(0.014, 0.8);
        other.category = "disconnected_pieces".to_string();
        assert!(thin_wall_suffix(std::slice::from_ref(&other), 0.8).is_none());
    }
}
