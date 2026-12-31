// SPDX-License-Identifier: MIT
//! Fettle desktop application library.
//!
//! The UI is thin: every scene mutation goes through `fettle_scene::Engine`
//! commands. `FettleApp::ui(&mut Ui)` renders the complete real-widget UI and
//! is driven headlessly by `egui_kittest` harnesses (`build_ui_state`); the
//! `eframe::App` impl is a thin wrapper around it.

pub mod nav;
pub mod theme;
pub mod viewport;

pub use nav::{NavAction, NavPreset, resolve_nav};
pub use theme::install as install_ui_theme;

use eframe::egui;
use egui::{Align2, Color32, Key, Pos2, RichText, Sense, Stroke, Ui, Vec2};
use fettle_geom::{Mat4, Vec3, diagnose, strict_watertight};
use fettle_ops::OpReason;
use fettle_scene::command::*;
use fettle_scene::engine::{Engine, Outcome, RepairMeta, RepairUiOutcome};
use fettle_scene::model::{ObjId, Object, Rgb, Scene};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use viewport::{Camera, PerfReport, ViewportRenderer};

/// Persisted app preferences (`<config>/fettle/settings.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub navigation_preset: NavPreset,
    /// Invert vertical pan (up-down) relative to grab direction (D1 default true).
    #[serde(default = "default_invert_pan")]
    pub invert_pan: bool,
}

fn default_invert_pan() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            navigation_preset: NavPreset::default(),
            invert_pan: true,
        }
    }
}

fn load_settings(path: Option<&Path>) -> Settings {
    let Some(p) = path else {
        return Settings::default();
    };
    let Ok(bytes) = std::fs::read(p) else {
        return Settings::default();
    };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

fn save_settings(path: Option<&Path>, settings: &Settings) {
    let Some(p) = path else {
        return;
    };
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(settings) {
        let _ = std::fs::write(p, bytes);
    }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn stats_summary(values: &[f64]) -> (f64, f64, f64) {
    // p50, p95, max
    if values.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut s = values.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (
        percentile(&s, 50.0),
        percentile(&s, 95.0),
        *s.last().unwrap(),
    )
}

fn fmt_len(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    let r = if r == 0.0 { 0.0 } else { r };
    if (r - r.round()).abs() < 1e-9 {
        format!("{:.0}", r)
    } else {
        format!("{:.1}", r)
    }
}

fn fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    let b = s.as_bytes();
    for (i, c) in b.iter().enumerate() {
        if i > 0 && (b.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*c as char);
    }
    out
}

fn fmt_vol(v: f64) -> String {
    if v.abs() < 0.05 {
        "0.0".to_string()
    } else {
        let s = format!("{v:.1}");
        let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
            ("-", r)
        } else {
            ("", s.as_str())
        };
        let (ip, fp) = rest.split_once('.').unwrap_or((rest, "0"));
        let mut g = String::new();
        for (i, ch) in ip.chars().enumerate() {
            if i > 0 && (ip.len() - i).is_multiple_of(3) {
                g.push(',');
            }
            g.push(ch);
        }
        format!("{sign}{g}.{fp}")
    }
}

fn fmt_bbox(b: &fettle_geom::Aabb) -> String {
    let e = b.extents();
    format!("{} × {} × {} mm", fmt_len(e.x), fmt_len(e.y), fmt_len(e.z))
}

/// Busy-card pinned text layout: body-strong 14 px with the percent token
/// coloured accent (UX_SPEC §5.2).
fn pinned_job(text: &str) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    let base = egui::TextFormat {
        font_id: egui::FontId::proportional(14.0),
        color: theme::TEXT_PRIMARY,
        ..Default::default()
    };
    if let Some(pct_pos) = text.find('%') {
        let bytes = text.as_bytes();
        let mut start = pct_pos;
        while start > 0 && bytes[start - 1].is_ascii_digit() {
            start -= 1;
        }
        if start < pct_pos {
            job.append(&text[..start], 0.0, base.clone());
            job.append(
                &text[start..=pct_pos],
                0.0,
                egui::TextFormat {
                    color: theme::ACCENT,
                    ..base.clone()
                },
            );
            job.append(&text[pct_pos + 1..], 0.0, base);
            return job;
        }
    }
    job.append(text, 0.0, base);
    job
}

/// Visible status-bar line for `raw` (D-F10-7): Export result lines keep the
/// resolved destination path verbatim; every other line uses the UI-T4
/// display-name fold. The tooltip/accessible name always carry `raw`.
fn status_visible_text(raw: &str, keep_paths: bool) -> String {
    if keep_paths {
        raw.to_string()
    } else {
        status_display_names(raw)
    }
}

/// Status-bar label: visible text may be folded/truncated, while the hover
/// tooltip and accessible name always carry the complete status message.
fn status_message_label(ui: &mut Ui, text: RichText, full: &str) -> egui::Response {
    let resp = ui
        .add(egui::Label::new(text).truncate().selectable(false))
        .on_hover_text(full.to_string());
    let full = full.to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, full.clone()));
    resp
}

/// Status-bar display line: keep the full status in the tooltip, but show
/// just the file name for any path token in the line (UI-T4).
fn status_display_names(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while !rest.is_empty() {
        let tok_end = rest
            .char_indices()
            .find(|&(_, c)| c.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(rest.len());
        let (tok, tail) = rest.split_at(tok_end);
        let trailing = tok
            .char_indices()
            .rev()
            .take_while(|&(_, c)| matches!(c, '.' | ',' | ':' | ';' | ')' | ']' | '"'))
            .count();
        let (core, suffix) = tok.split_at(tok.len() - trailing);
        if (core.contains('/') || core.contains('\\'))
            && let Some(name) = Path::new(core).file_name().and_then(|n| n.to_str())
        {
            out.push_str(name);
            out.push_str(suffix);
        } else {
            out.push_str(tok);
        }
        let ws_end = tail
            .char_indices()
            .find(|&(_, c)| !c.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(tail.len());
        out.push_str(&tail[..ws_end]);
        rest = &tail[ws_end..];
    }
    out
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn sentence(mut s: String) -> String {
    if s.is_empty() {
        return s;
    }
    if !s.ends_with('.') && !s.ends_with('!') && !s.ends_with('?') {
        s.push('.');
    }
    s
}

/// Plain house-style sentence for a repair error item / Result line.
fn repair_error_sentence(raw: &str) -> String {
    capitalize(&sentence(raw.to_string()))
}

fn parse_f64(s: &str) -> Option<f64> {
    let v: f64 = s.trim().parse().ok()?;
    v.is_finite().then_some(v)
}

// ---------------------------------------------------------------------------
// File-dialog seam (native rfd in the real app; queued paths in automation)
// ---------------------------------------------------------------------------

pub trait FileDialog {
    /// Multi-select open dialog. Returns display paths (as chosen).
    fn pick_files(&mut self, title: &str, extensions: &[&str]) -> Vec<String>;
    /// Single-file open dialog.
    fn pick_file(&mut self, title: &str, extensions: &[&str]) -> Option<String>;
    /// Save dialog with default name.
    fn pick_save(&mut self, title: &str, default_name: &str, extensions: &[&str])
    -> Option<String>;
    /// Automation seam: queue raw dialog answers (no-op for native dialogs).
    fn push_paths(&mut self, _paths: Vec<String>) {}
}

#[derive(Default)]
pub struct QueueFileDialog {
    /// Each queued entry answers one dialog call; `;` separates multi-select paths.
    pub queue: VecDeque<String>,
}

impl QueueFileDialog {
    fn pop(&mut self) -> Option<String> {
        self.queue.pop_front()
    }
}

impl FileDialog for QueueFileDialog {
    fn pick_files(&mut self, _title: &str, _extensions: &[&str]) -> Vec<String> {
        match self.pop() {
            None => Vec::new(),
            Some(s) => s
                .split(';')
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect(),
        }
    }
    fn pick_file(&mut self, _title: &str, _extensions: &[&str]) -> Option<String> {
        self.pop()
            .map(|s| s.split(';').next().unwrap_or("").trim().to_string())
    }
    fn pick_save(&mut self, _title: &str, _default: &str, _extensions: &[&str]) -> Option<String> {
        self.pop()
    }
    fn push_paths(&mut self, paths: Vec<String>) {
        for p in paths {
            self.queue.push_back(p);
        }
    }
}

pub struct NativeFileDialog;

impl FileDialog for NativeFileDialog {
    fn pick_files(&mut self, title: &str, extensions: &[&str]) -> Vec<String> {
        let d = rfd::FileDialog::new().set_title(title);
        let d = if extensions.is_empty() {
            d
        } else {
            d.add_filter("3D models", extensions)
        };
        d.pick_files()
            .unwrap_or_default()
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }
    fn pick_file(&mut self, title: &str, extensions: &[&str]) -> Option<String> {
        let d = rfd::FileDialog::new().set_title(title);
        let d = if extensions.is_empty() {
            d
        } else {
            d.add_filter("Files", extensions)
        };
        d.pick_file().map(|p| p.to_string_lossy().into_owned())
    }
    fn pick_save(
        &mut self,
        title: &str,
        default_name: &str,
        extensions: &[&str],
    ) -> Option<String> {
        let d = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(default_name);
        let d = if extensions.is_empty() {
            d
        } else {
            d.add_filter("Files", extensions)
        };
        d.save_file().map(|p| p.to_string_lossy().into_owned())
    }
}

// ---------------------------------------------------------------------------
// Recent files
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecentFiles {
    pub paths: Vec<String>,
    #[serde(skip)]
    pub store_path: Option<PathBuf>,
}

impl RecentFiles {
    pub fn load(store_path: Option<PathBuf>) -> Self {
        let mut r = RecentFiles {
            paths: Vec::new(),
            store_path: store_path.clone(),
        };
        if let Some(p) = store_path
            && let Ok(bytes) = std::fs::read(&p)
            && let Ok(mut loaded) = serde_json::from_slice::<RecentFiles>(&bytes)
        {
            loaded.store_path = Some(p);
            loaded.paths.truncate(8);
            r = loaded;
        }
        r
    }
    pub fn add(&mut self, path: &str) {
        self.paths.retain(|p| p != path);
        self.paths.insert(0, path.to_string());
        self.paths.truncate(8);
        self.save();
    }
    pub fn clear(&mut self) {
        self.paths.clear();
        self.save();
    }
    fn save(&self) {
        if let Some(p) = &self.store_path {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, json);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Dialog state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    ImportStl(ImportStlDlg),
    RepairReport(RepairReportDlg),
    Export(ExportDlg),
    Cut(CutDlg),
    Hollow(HollowDlg),
    Simplify(SimplifyDlg),
    Emboss(EmbossDlg),
    Lithophane(LithophaneDlg),
    About,
    Preferences,
    KeyboardShortcuts,
    SaveChanges(SaveChangesDlg),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveChangesDlg {
    pub action: PendingFileAction,
    pub error: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PendingFileAction {
    New,
    Open(String),
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportStlDlg {
    pub paths: Vec<String>,
    pub units: String, // mm | cm | in
    pub repair_after: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RepairReportDlg {
    pub title: String,
    /// Empty when metrics are unknown (repair error path); rendered omitted.
    pub before: String,
    /// Empty when metrics are unknown (repair error path); rendered omitted.
    pub after: String,
    pub items: Vec<String>,
    pub result: String,
    pub target_name: Option<String>,
    /// D-F8-1: the repair did not reach a clean, watertight, kernel-valid
    /// outcome; offer the iterative deep repair pass.
    pub deep_offer: bool,
    /// Repair returned `Err` (D-F8-2): keep the status bar error styling.
    pub error: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExportDlg {
    pub file_name: String,
    pub format: String, // STL | OBJ | 3MF
    pub units: String,  // mm | cm | in
    pub scope_all: bool,
    pub error: String,
    pub browse_dir: String,
}

/// Resolved export target shared by the Export dialog's destination row and
/// `try_export` (D-F10-1): what the user reads is exactly where bytes land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportDestination {
    /// Exact cleaned absolute path written (lexical normalisation only; same
    /// join/absolute-name precedence as before).
    pub path: PathBuf,
    /// Resolved folder shown in the dialog (absolute, normalised for display).
    pub folder_display: String,
    /// Destination shown in the post-export status line: cwd-relative when
    /// inside the working directory, otherwise the full absolute path.
    pub status_display: String,
}

/// Resolve an Export dialog's destination. Pure: no filesystem access, no
/// symlink/canonicalisation, no `~` expansion, and no change to the write-path
/// join semantics (absolute `file_name` wins; else trimmed non-empty
/// `browse_dir`; else `project_dir`). Display paths are lexically normalised
/// so a `.`/relative project dir still shows a visible, non-empty folder.
pub fn resolve_export_destination(
    dlg: &ExportDlg,
    project_dir: &Path,
    cwd: &Path,
) -> ExportDestination {
    let cwd_abs = lexical_absolute(cwd, cwd);
    let browse = dlg.browse_dir.trim();
    let base_raw: &Path = if !browse.is_empty() {
        Path::new(browse)
    } else if !project_dir.as_os_str().is_empty() {
        project_dir
    } else {
        Path::new("")
    };
    let base_folder = lexical_absolute(base_raw, &cwd_abs);

    let name_text = dlg.file_name.as_str();
    let name_path = Path::new(name_text);
    let (path, folder_abs) = if name_path.is_absolute() {
        let dest = lexical_absolute(name_path, &cwd_abs);
        let folder = dest
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("/"))
            .to_path_buf();
        (dest, folder)
    } else if name_text.trim().is_empty() {
        // No file name yet: keep the base folder visible; validation rejects
        // the empty/whitespace name before any write happens.
        (base_folder.clone(), base_folder)
    } else if let Some(rel_parent) = name_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        let folder = lexical_absolute(&base_folder.join(rel_parent), &cwd_abs);
        let dest = match name_path.file_name() {
            Some(name) => folder.join(name),
            None => lexical_absolute(&base_folder.join(name_path), &cwd_abs),
        };
        (dest, folder)
    } else {
        let dest = match name_path.file_name() {
            Some(name) => base_folder.join(name),
            None => lexical_absolute(&base_folder.join(name_path), &cwd_abs),
        };
        (dest, base_folder)
    };

    let folder_display = if folder_abs.as_os_str().is_empty() {
        cwd_abs.to_string_lossy().into_owned()
    } else {
        folder_abs.to_string_lossy().into_owned()
    };
    let status_display = match path.strip_prefix(&cwd_abs) {
        Ok(rel) if !rel.as_os_str().is_empty() => clean_relative_path(rel),
        _ => path.to_string_lossy().into_owned(),
    };
    ExportDestination {
        path,
        folder_display,
        status_display,
    }
}

/// Lexically normalise `path` against `cwd` for display/write resolution:
/// collapse `.`/`..` and duplicate separators without touching the disk.
fn lexical_absolute(path: &Path, cwd: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = if path.is_absolute() {
        PathBuf::new()
    } else {
        cwd.to_path_buf()
    };
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() && !path.is_absolute() && !out.is_absolute() {
                    out.push("..");
                }
            }
            Component::Normal(part) => out.push(part),
        }
    }
    if out.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        out
    }
}

fn clean_relative_path(path: &Path) -> String {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        ".".to_string()
    } else {
        out.to_string_lossy().into_owned()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CutDlg {
    pub plane: String, // X | Y | Z | Custom
    pub position: String,
    pub nx: String,
    pub ny: String,
    pub nz: String,
    pub px: String,
    pub py: String,
    pub pz: String,
    pub keep: String, // Top | Bottom | Both
    pub error: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HollowDlg {
    pub thickness: String,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimplifyDlg {
    pub target_mode: bool,
    pub ratio: f32,
    pub ratio_text: String,
    pub target_text: String,
    pub error: String,
    pub current_tris: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmbossDlg {
    pub text: String,
    pub font: String,
    pub size: String,
    pub depth: String,
    pub raised: bool,
    pub face: String,
    pub error: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LithophaneDlg {
    pub image: String,
    pub width: String,
    pub height: String,
    pub min_t: String,
    pub max_t: String,
    pub resolution: String,
    pub invert: bool,
    pub error: String,
}

impl Default for LithophaneDlg {
    /// Shared image-to-lithophane defaults for the start card and the Modify
    /// menu entry (D-F12-1): 50×50 mm, 0.8–3.0 mm thickness, 0.5 mm resolution.
    fn default() -> Self {
        Self {
            image: String::new(),
            width: "50".into(),
            height: "50".into(),
            min_t: "0.8".into(),
            max_t: "3.0".into(),
            resolution: "0.5".into(),
            invert: false,
            error: String::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapChoice {
    Grid,
    Vertex,
    Centre,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GizmoMode {
    Translate,
    Rotate,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis3 {
    X,
    Y,
    Z,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum GizmoHandle {
    Axis(Axis3),
    /// Centre uniform-scale handle (D6: skips locked axes).
    Uniform,
}

impl Axis3 {
    fn vec(self) -> Vec3 {
        match self {
            Axis3::X => Vec3::new(1.0, 0.0, 0.0),
            Axis3::Y => Vec3::new(0.0, 1.0, 0.0),
            Axis3::Z => Vec3::new(0.0, 0.0, 1.0),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Axis3::X => "X",
            Axis3::Y => "Y",
            Axis3::Z => "Z",
        }
    }
    fn color(self) -> Color32 {
        match self {
            Axis3::X => theme::AXIS_X,
            Axis3::Y => theme::AXIS_Y,
            Axis3::Z => theme::AXIS_Z,
        }
    }
}

#[derive(Clone, Debug)]
struct BoxSelect {
    start: Pos2,
    current: Pos2,
    additive: bool,
}

#[derive(Clone, Debug)]
struct GizmoDrag {
    mode: GizmoMode,
    axis: Axis3,
    uniform: bool,
    /// Pointer press position (drag origin), used for cumulative displacement.
    start_mouse: Pos2,
    /// Last pointer position processed by the live-preview loop.
    last_mouse: Pos2,
    axis_screen_dir: Vec2, // pixels per world unit
    start_names: Vec<String>,
    applied_world: f64,
    applied_deg: f64,
    applied_factor: f64,
}

#[derive(Clone, Debug)]
struct FrameRecord {
    dt_ms: Option<f64>,
    ui_ms: f64,
    submit_ms: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BusyKind {
    Boolean,
    Import,
    Repair,
    DeepRepair,
    Simplify,
    Hollow,
    Cut,
    Emboss,
    Lithophane,
    Settle,
}

impl BusyKind {
    /// Boolean, Simplify, Repair, DeepRepair and Import expose a working
    /// Cancel control. Simplify's chunked meshopt decimator polls the worker's
    /// token between chunks (real cancel latency ~one chunk); its pinch-repair
    /// pass also checks the token between bounded passes. Repair and DeepRepair
    /// thread the token through every repair pass and inner loop and through
    /// the deep round loop (including the time budget). Import polls the token
    /// in the parser progress callback and before any scene mutation. The
    /// remaining kernel modify ops still run monolithic manifold-rust calls
    /// with no cancellation hooks, so their busy state says cancel is
    /// unavailable honestly.
    fn cancellable(self) -> bool {
        matches!(
            self,
            BusyKind::Boolean
                | BusyKind::Simplify
                | BusyKind::Repair
                | BusyKind::DeepRepair
                | BusyKind::Import
        )
    }

    /// Modify ops without cancellation hooks show an explicit unavailable
    /// indicator (Simplify, Repair and DeepRepair are cancellable).
    fn shows_cancel_unavailable(self) -> bool {
        matches!(
            self,
            BusyKind::Hollow
                | BusyKind::Cut
                | BusyKind::Emboss
                | BusyKind::Lithophane
                | BusyKind::Settle
        )
    }
}

/// Palette presentation shared by the toolbar `+ Add ▾` popover (UX_SPEC §4).
fn palette_catalog() -> [(&'static str, &'static str, &'static str, PrimSpec); 6] {
    [
        (
            "Add Box",
            "20 × 20 × 20 mm",
            "Add Box — default 20 × 20 × 20 mm",
            PrimSpec::Box {
                size: [20.0, 20.0, 20.0],
            },
        ),
        (
            "Add Cylinder",
            "r 5 · h 10 mm",
            "Add Cylinder — default radius 5 mm, height 10 mm",
            PrimSpec::Cylinder {
                radius: 5.0,
                height: 10.0,
                segments: 32,
            },
        ),
        (
            "Add Sphere",
            "r 5 mm",
            "Add Sphere — default radius 5 mm",
            PrimSpec::Sphere {
                radius: 5.0,
                segments: 32,
                rings: 16,
            },
        ),
        (
            "Add Cone",
            "r 5 × h 10 mm",
            "Add Cone — default radius 5 mm, height 10 mm",
            PrimSpec::Cone {
                radius: 5.0,
                top_radius: 0.0,
                height: 10.0,
                segments: 32,
            },
        ),
        (
            "Add Torus",
            "R 10 · r 3 mm",
            "Add Torus — default major radius 10 mm, minor radius 3 mm",
            PrimSpec::Torus {
                major_radius: 10.0,
                minor_radius: 3.0,
                segments: 32,
                tube_segments: 16,
            },
        ),
        (
            "Add Wedge",
            "20 × 20 × 10 mm",
            "Add Wedge — default 20 × 20 × 10 mm",
            PrimSpec::Wedge {
                size: [20.0, 20.0, 10.0],
            },
        ),
    ]
}

fn dimmed(color: Color32, enabled: bool) -> Color32 {
    if enabled {
        color
    } else {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 97)
    }
}

/// Button with an exact accessible/test label independent of its visual
/// glyph+text content (UX_SPEC §4).
fn accessible_button(
    ui: &mut Ui,
    enabled: bool,
    visible: RichText,
    label: &'static str,
    tip_enabled: &'static str,
    tip_disabled: &'static str,
) -> egui::Response {
    let resp = ui.add_enabled(
        enabled,
        egui::Button::new(visible).min_size(Vec2::new(0.0, theme::CONTROL_H)),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled {
        resp.on_hover_text(tip_enabled)
    } else {
        resp.on_hover_text(tip_disabled)
    }
}

fn icon_button(
    ui: &mut Ui,
    enabled: bool,
    glyph: &'static str,
    label: &'static str,
    tip_enabled: &'static str,
    tip_disabled: &'static str,
) -> egui::Response {
    let text = RichText::new(glyph)
        .size(16.0)
        .color(dimmed(theme::TEXT_PRIMARY, enabled));
    let resp = ui.add_enabled(
        enabled,
        egui::Button::new(text).min_size(Vec2::new(30.0, theme::CONTROL_H)),
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if enabled {
        resp.on_hover_text(tip_enabled)
    } else {
        resp.on_hover_text(tip_disabled)
    }
}

fn segmented_button(
    ui: &mut Ui,
    label: &'static str,
    selected: bool,
    min_w: f32,
) -> egui::Response {
    let text = RichText::new(label)
        .size(theme::BUTTON_SIZE)
        .color(if selected {
            theme::ACCENT_ON
        } else {
            theme::TEXT_SECONDARY
        });
    let text = if selected { text.strong() } else { text };
    let mut b = egui::Button::new(text)
        .min_size(Vec2::new(min_w, theme::CONTROL_H))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8));
    if selected {
        b = b
            .fill(theme::ACCENT)
            .stroke(Stroke::new(1.0, theme::ACCENT));
    }
    let resp = ui.add(b);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    resp
}

fn paint_primitive_glyph(p: &egui::Painter, r: egui::Rect, idx: usize, color: Color32) {
    let s = Stroke::new(1.4, color);
    let c = r.center();
    match idx {
        0 => {
            p.rect_stroke(r, 2.0, s, egui::StrokeKind::Inside);
        }
        1 => {
            p.rect_stroke(r, 2.0, s, egui::StrokeKind::Inside);
            p.hline(r.x_range(), r.top() + r.height() * 0.28, s);
            p.hline(r.x_range(), r.bottom() - r.height() * 0.28, s);
        }
        2 => {
            p.circle_stroke(c, r.width() * 0.5, s);
        }
        3 => {
            p.line_segment([egui::pos2(c.x, r.top()), r.right_bottom()], s);
            p.line_segment([egui::pos2(c.x, r.top()), r.left_bottom()], s);
            p.line_segment([r.left_bottom(), r.right_bottom()], s);
        }
        4 => {
            p.circle_stroke(c, r.width() * 0.5, s);
            p.circle_stroke(c, r.width() * 0.22, s);
        }
        _ => {
            p.line_segment([r.left_bottom(), r.right_bottom()], s);
            p.line_segment([r.left_bottom(), egui::pos2(c.x, r.top())], s);
            p.line_segment([egui::pos2(c.x, r.top()), r.right_bottom()], s);
            p.line_segment([r.left_top(), r.left_bottom()], s);
            p.line_segment([r.right_top(), r.right_bottom()], s);
            p.line_segment([r.left_top(), r.right_top()], s);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusLevel {
    Info,
    Success,
    Warning,
    Error,
}

/// D9 threshold: operations targeting a primary mesh with more than this
/// many triangles run on the background worker (same rule as repair).
const LONG_OP_TRI_THRESHOLD: usize = 50_000;

/// Start-card outer dimensions (D-F12-2): 440 px wide at the default window
/// and 264 px tall at both supported sizes, clamped to tiny viewports.
const ONBOARDING_CARD_W: f32 = 440.0;
const ONBOARDING_CARD_H: f32 = 264.0;

/// Primitive palette shared by onboarding chips and the toolbar Add menu.
fn primitive_catalog() -> [(&'static str, &'static str, PrimSpec); 6] {
    [
        (
            "Box",
            "Add Box — default 20 × 20 × 20 mm",
            PrimSpec::Box {
                size: [20.0, 20.0, 20.0],
            },
        ),
        (
            "Cylinder",
            "Add Cylinder — default radius 5 mm, height 10 mm",
            PrimSpec::Cylinder {
                radius: 5.0,
                height: 10.0,
                segments: 32,
            },
        ),
        (
            "Sphere",
            "Add Sphere — default radius 5 mm",
            PrimSpec::Sphere {
                radius: 5.0,
                segments: 32,
                rings: 16,
            },
        ),
        (
            "Cone",
            "Add Cone — default radius 5 mm, height 10 mm",
            PrimSpec::Cone {
                radius: 5.0,
                top_radius: 0.0,
                height: 10.0,
                segments: 32,
            },
        ),
        (
            "Torus",
            "Add Torus — default major radius 10 mm, minor radius 3 mm",
            PrimSpec::Torus {
                major_radius: 10.0,
                minor_radius: 3.0,
                segments: 32,
                tube_segments: 16,
            },
        ),
        (
            "Wedge",
            "Add Wedge — default 20 × 20 × 10 mm",
            PrimSpec::Wedge {
                size: [20.0, 20.0, 10.0],
            },
        ),
    ]
}

fn op_needs_async(tris: usize) -> bool {
    tris > LONG_OP_TRI_THRESHOLD
}

/// Estimated output triangle count for a lithophane grid (mirrors
/// `fettle_ops::relief::lithophane` grid clamp + `heightfield_mesh` layout).
fn lithophane_estimated_tris(width_mm: f64, height_mm: f64, resolution_mm: f64) -> usize {
    if !width_mm.is_finite()
        || !height_mm.is_finite()
        || !resolution_mm.is_finite()
        || width_mm <= 0.0
        || height_mm <= 0.0
        || resolution_mm <= 0.0
    {
        return 0;
    }
    let nx = ((width_mm / resolution_mm).round() as usize).clamp(2, 2048);
    let ny = ((height_mm / resolution_mm).round() as usize).clamp(2, 2048);
    let cells = (nx - 1).saturating_mul(ny - 1);
    cells
        .saturating_mul(4)
        .saturating_add((nx + ny).saturating_sub(2).saturating_mul(4))
}

#[derive(Clone, Copy, Debug, Default)]
struct BusyProgress {
    pct: Option<f32>,
    round: usize,
    max_rounds: usize,
}

struct PendingImport {
    paths: Vec<String>,
    before_ids: Vec<ObjId>,
    repair_after: bool,
}

struct Worker {
    rx: Receiver<WorkerMsg>,
    started: Instant,
    label: String,
    cancel: Arc<AtomicBool>,
    kind: BusyKind,
    progress: Arc<Mutex<BusyProgress>>,
    err_cmd: Command,
    /// Target object name for repair/deep-repair workers (D-F8-2 error dialog).
    repair_target: Option<String>,
    _thread: std::thread::JoinHandle<()>,
}

struct WorkerMsg {
    generation: u64,
    result: Result<(Engine, Outcome), (String, Option<OpReason>)>,
    elapsed_ms: f64,
}

#[derive(Clone)]
struct CachedObject {
    id: ObjId,
    visible: bool,
    color: Option<Rgb>,
    bbox: fettle_geom::Aabb,
    small_mesh: Option<fettle_geom::Mesh>,
}

#[derive(Clone)]
struct CachedSelection {
    count: usize,
    primary_id: ObjId,
    primary_name: String,
    primary_color: Option<Rgb>,
    bbox_txt: String,
    vol_txt: String,
    tris_txt: String,
    center: Vec3,
}

/// Per-frame display cache, rebuilt only when the scene/selection changes.
/// Building it is O(mesh) (diagnose/bbox/volume); reading it per frame is O(1),
/// which keeps UI frames cheap while a 1M-triangle async boolean runs.
struct UiCache {
    objects: Vec<CachedObject>,
    selection: Option<CachedSelection>,
    repair_summary: String,
}

/// Last repair report's blocking-issue state for an object, tied to the exact
/// mesh content it describes (UX-16-1). The map entry is only used while the
/// object's current mesh digest matches; edits invalidate it automatically.
#[derive(Clone, Debug)]
struct RepairSummaryState {
    object_id: ObjId,
    mesh_digest: String,
    remaining: usize,
    remaining_category: Option<String>,
}

impl RepairSummaryState {
    fn matches(&self, o: &Object) -> bool {
        self.object_id == o.id && self.mesh_digest == o.mesh_digest()
    }
}

fn diag_summary_category(diag: &fettle_geom::Diagnostics) -> &'static str {
    if diag.self_intersections > 0 {
        "self-intersection"
    } else if diag.non_manifold_vertices > 0 {
        "non-manifold vertex"
    } else if diag.boundary_edges > 0 {
        "open hole"
    } else if diag.non_manifold_edges > 0 {
        "non-manifold edge"
    } else {
        "issue"
    }
}

fn report_summary_category(
    category: Option<&str>,
    diag: &fettle_geom::Diagnostics,
) -> &'static str {
    match category {
        Some("self_intersections") => "self-intersection",
        Some("non_manifold_vertices") => "non-manifold vertex",
        Some("open_holes") => "open hole",
        Some("non_manifold_edges") => "non-manifold edge",
        Some(_) => "issue",
        None => diag_summary_category(diag),
    }
}

fn remaining_issue_phrase(remaining: usize) -> String {
    if remaining == 1 {
        "1 issue remaining".to_string()
    } else {
        format!("{remaining} issues remaining")
    }
}

fn axis_index(ax: Axis3) -> usize {
    match ax {
        Axis3::X => 0,
        Axis3::Y => 1,
        Axis3::Z => 2,
    }
}

fn fmt_tuple(v: Vec3) -> String {
    format!("({}, {}, {})", fmt_len(v.x), fmt_len(v.y), fmt_len(v.z))
}

/// D6 subset-scale wording when 1–2 axes changed; None when all three (keep
/// the existing full-scale wording) or no axis changed.
fn subset_scale_status(name: &str, factors: &[f64; 3], factor: f64) -> Option<String> {
    let axes: Vec<&str> = ["x", "y", "z"]
        .iter()
        .enumerate()
        .filter(|(i, _)| (factors[*i] - 1.0).abs() > 1e-9)
        .map(|(_, a)| *a)
        .collect();
    if axes.is_empty() || axes.len() == 3 {
        None
    } else {
        Some(format!(
            "Scaled \"{name}\" ({}) — factor {:.2}.",
            axes.iter()
                .map(|a| a.to_string())
                .collect::<Vec<_>>()
                .join(","),
            factor
        ))
    }
}

/// Derive per-axis scale magnitudes from an object's affine transform:
/// lengths of the upper-3x3 columns (rotation invariant for diagonal scales;
/// exact for axis-aligned numeric/gizmo scaling). Returns zeros if singular.
fn object_scale_factors(o: &Object) -> [f64; 3] {
    let m = &o.transform.m;
    let mut out = [1.0f64; 3];
    for (c, slot) in out.iter_mut().enumerate() {
        let l = (m[0][c] * m[0][c] + m[1][c] * m[1][c] + m[2][c] * m[2][c]).sqrt();
        *slot = if l.is_finite() { l } else { 0.0 };
    }
    out
}

fn fmt_scale(v: f64) -> String {
    let r = (v * 1_000_000.0).round() / 1_000_000.0;
    let r = if r == 0.0 { 0.0 } else { r };
    if (r - r.round()).abs() < 1e-9 {
        format!("{:.0}", r)
    } else {
        let s = format!("{r:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// W-B scale-field math: editing one field of `current` to `new_value`.
/// Returns `(command_factors, resulting_displayed_scales)`.
/// Linked ON applies the same factor `new_value/current[idx]` to all three
/// axes (ratios preserved); OFF scales only the edited axis. Rejects
/// non-finite/non-positive new values and a zero/near-zero current axis
/// without dividing.
fn scale_field_apply(
    current: [f64; 3],
    idx: usize,
    new_value: f64,
    linked: bool,
) -> Result<([f64; 3], [f64; 3]), &'static str> {
    if idx > 2 || !new_value.is_finite() || new_value <= 0.0 {
        return Err("Scale factors must be positive numbers.");
    }
    let cur = current[idx];
    if !cur.is_finite() || cur <= 1e-12 {
        return Err("Scale factors must be positive numbers.");
    }
    let factor = new_value / cur;
    if !factor.is_finite() || factor <= 0.0 {
        return Err("Scale factors must be positive numbers.");
    }
    let mut factors = [1.0f64; 3];
    let mut result = current;
    if linked {
        factors = [factor; 3];
        for (i, r) in result.iter_mut().enumerate() {
            *r = current[i] * factor;
        }
    } else {
        factors[idx] = factor;
        result[idx] = new_value;
    }
    Ok((factors, result))
}

fn transform_is_identity(m: &Mat4) -> bool {
    m.m == Mat4::IDENTITY.m
}

/// O(8) world bbox via the object's cached local bbox (never touches
/// vertices). Kept as a helper for existing call sites.
fn world_bbox_fast(o: &Object) -> fettle_geom::Aabb {
    o.world_bbox()
}

// ---------------------------------------------------------------------------
// Drag-and-drop (Phase 3.4)
// ---------------------------------------------------------------------------

const MAX_DROP_FILES: usize = 32;
const SUPPORTED_DROP_LIST: &str = ".stl, .obj, .ply, .3mf, .fettle";

/// Classification of a dropped path list (after filtering empty/non-path
/// payloads and applying the 32-file cap). Pure so it is unit-testable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DropPlan {
    project: Option<String>,
    models: Vec<String>,
    unsupported: Vec<String>,
    extra_ignored: usize,
}

fn drop_file_label(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(path)
        .to_string()
}

fn classify_dropped_paths(paths: Vec<String>) -> DropPlan {
    let real: Vec<String> = paths
        .into_iter()
        .filter(|p| !p.is_empty() && !Path::new(p).as_os_str().is_empty())
        .collect();
    let extra_ignored = real.len().saturating_sub(MAX_DROP_FILES);
    let mut plan = DropPlan {
        extra_ignored,
        ..Default::default()
    };
    for p in real.into_iter().take(MAX_DROP_FILES) {
        let ext = Path::new(&p)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        match ext.as_deref() {
            Some("fettle") => {
                if plan.project.is_none() {
                    plan.project = Some(p);
                }
            }
            Some("stl" | "obj" | "ply" | "3mf") => plan.models.push(p),
            _ => plan.unsupported.push(drop_file_label(&p)),
        }
    }
    plan
}

/// Status error naming the first skipped unsupported file + supported list
/// (UX §11): additional unsupported files are skipped too.
fn unsupported_drop_message(unsupported: &[String]) -> String {
    let first = unsupported.first().cloned().unwrap_or_default();
    format!("Unsupported file: {first} (supported: {SUPPORTED_DROP_LIST}).")
}

/// Cap note appended after the result line (or as the status line when
/// nothing else was reported): `{n} more files ignored (32-file drop limit).`
fn drop_cap_note(extra_ignored: usize) -> String {
    if extra_ignored == 0 {
        String::new()
    } else {
        format!("{extra_ignored} more files ignored (32-file drop limit).")
    }
}

fn mixed_project_note(skipped_models: usize) -> String {
    // Exact UX §11 template (`{n} dropped model files skipped.`).
    format!("Project opened — {skipped_models} dropped model files skipped.")
}

/// Follow-up suffix applied after an import finishes (cap / unsupported notes).
#[derive(Clone, Debug, Default)]
struct PendingDropFollowup {
    suffix: String,
    error: bool,
}

/// Native test/harness helper for injecting a real-path dropped file through
/// `egui::RawInput::dropped_files` via `Harness::input_mut()`:
/// `h.input_mut().dropped_files = vec![fettle_app::dropped_file_handle(path)]`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct PathDroppedFile(pub PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl egui::DroppedFile for PathDroppedFile {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Build an `egui::DroppedFileHandle` for a real local path (native).
#[cfg(not(target_arch = "wasm32"))]
pub fn dropped_file_handle(path: impl Into<PathBuf>) -> egui::DroppedFileHandle {
    Arc::new(PathDroppedFile(path.into()))
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

/// Whether a repair outcome must surface the Repair report dialog: any
/// finding/warning, a deep offer, an explicit deep pass, or a skipped
/// self-intersection check (D-F9-4 Branch B disclosure must never be hidden).
fn should_open_repair_report(meta: &RepairMeta, force: bool) -> bool {
    force
        || meta.found > 0
        || meta.warnings > 0
        || meta.deep_offer()
        || !meta.self_intersections_checked
}

pub struct FettleApp {
    pub engine: Engine,
    pub camera: Camera,
    pub smooth_shading: bool,
    pub status: String,
    pub status_error: bool,
    /// D-F10-7: the current status is an Export result line whose resolved
    /// destination path must stay visible in the status bar (no UI-T4 fold).
    /// Only the export success helper sets this; every other status update
    /// clears it so the exemption cannot leak to a later message.
    status_keep_paths: bool,
    /// True after the user dismissed the current top-of-viewport error banner;
    /// reset whenever a new status/error is set.
    error_dismissed: bool,
    /// Non-modal warning banner for an informational note attached to a
    /// successful command (e.g. inherited self-intersections). Cleared by
    /// Dismiss, Esc (no dialog), or the next status change.
    note_banner: Option<String>,
    pub dialog: Option<Dialog>,
    pub repair_offer: Option<Vec<String>>,
    pub recent: RecentFiles,
    pub file_dialog: Box<dyn FileDialog>,
    pub font_dirs: Vec<PathBuf>,
    pub project_dir: PathBuf,
    pub last_save_path: Option<PathBuf>,
    pub dirty: bool,
    pub renderer: Option<ViewportRenderer>,
    pub adapter_name: String,
    busy: Option<Worker>,
    gen_counter: u64,
    last_ui_ms: f64,
    frame_times: VecDeque<f64>,
    last_frame: Instant,
    had_frame: bool,
    fps_idle: bool,
    current_dt_ms: Option<f64>,
    current_submit_ms: f64,
    // B1 windowed instrumentation
    probe_frames: Option<usize>,
    probe_frame_no: usize,
    stats_path: Option<PathBuf>,
    stats_records: Vec<FrameRecord>,
    stats_start: Option<Instant>,
    stats_written: bool,
    adapter_backend: String,
    adapter_device_type: String,
    adapter_driver: String,
    present_mode: String,
    frame_latency: Option<u32>,
    window_inner_size: [u32; 2],
    native_ppp: f32,
    pub last_digest: String,
    pub scene_tris_visible: usize,
    // inline object rename / color edit state
    rename: Option<(ObjId, String)>,
    color_hex: String,
    color_error: String,
    color_for: Option<(ObjId, String)>,
    show_color_popup: bool,
    // transform fields
    tf_fields: [String; 9],
    tf_owner: Option<(ObjId, String)>,
    tf_rotation: [f64; 3],
    // snapping
    pub snap_mode: SnapChoice,
    pub snap_step: String,
    pub snap_to: String,
    snap_error: String,
    /// Properties-panel collapsible sections (Object, Transform, Snapping, Colour).
    prop_open: [bool; 4],
    /// Inline transform-field error (field index, message) shown in red.
    tf_error: Option<(usize, String)>,
    /// True once the user edits the field after an inline error was reverted;
    /// suppresses the synthetic lost_focus re-apply that would clear the error.
    tf_dirty_since_error: bool,
    /// One-shot focus request for an invalid transform field.
    tf_focus: Option<usize>,
    /// One-shot focus request for the invalid colour hex field.
    color_focus: bool,
    /// UI-T7 session-scoped navigation hint dismissal (not persisted).
    nav_hint_dismissed: bool,
    /// Title of the dialog that already received first-control focus.
    dialog_focus_title: Option<String>,
    /// Structural layout key of the open dialog (forces one Area sizing pass on change).
    dialog_layout_key: Option<u64>,
    /// Pending focus target after an inline dialog validation error.
    dialog_error_focus: Option<egui::Id>,
    /// Lazily loaded 64x64 About icon texture.
    about_icon: Option<egui::TextureHandle>,
    // expanded groups
    expanded: std::collections::BTreeSet<ObjId>,
    // async boolean timing
    pub last_boolean_ms: Option<f64>,
    pending_import: Option<PendingImport>,
    /// Mixed drop note applied as the status after `open_project` succeeds
    /// (survives the dirty-guard SaveChanges dialog).
    pending_drop_note: Option<String>,
    /// Cap/unsupported suffix applied after an async drop import completes.
    pending_drop_followup: Option<PendingDropFollowup>,
    /// Frame guard so `show()` and `smoke_step()` process raw drops once.
    drop_frame_handled: u64,
    // smoke / automation
    pub smoke_frames: Option<usize>,
    pub screenshot_path: Option<PathBuf>,
    smoke_frame_no: usize,
    screenshot_requested: bool,
    screenshot_done: Arc<AtomicBool>,
    screenshot_sent: bool,
    pub should_close: bool,
    pub exit_code: i32,
    pub initial_open: Option<PathBuf>,
    opened_initial: bool,
    // gizmo
    gizmo_mode: GizmoMode,
    gizmo_drag: Option<GizmoDrag>,
    /// W-B proportional scale link (R2/R3); session-scoped, default off.
    scale_link: bool,
    // object-list double-click tracking
    // pending file op after save prompt
    pub render_target: [u32; 2],
    pub last_render_ok: bool,
    viewport_rect: Option<egui::Rect>,
    frame_counter: u64,
    fonts_installed: bool,
    ui_cache: Option<UiCache>,
    repair_summaries: Vec<RepairSummaryState>,
    scene_version: u64,
    tf_stale: bool,
    navigation_preset: NavPreset,
    pub invert_pan: bool,
    settings_path: Option<PathBuf>,
    box_select: Option<BoxSelect>,
    nav_drag_anchor: Option<Pos2>,
    nav_last_pos: Option<Pos2>,
    gizmo_hover: bool,
    /// Object under the cursor (UI-T9 hover outline for unselected objects).
    hover_object: Option<ObjId>,
}

#[derive(Clone, Default)]
pub struct AppOptions {
    pub dialog_paths: Vec<String>,
    pub recent_path: Option<PathBuf>,
    pub font_dirs: Vec<PathBuf>,
    pub open_path: Option<PathBuf>,
    pub smoke_frames: Option<usize>,
    pub screenshot_path: Option<PathBuf>,
    pub native_dialog: bool,
    pub settings_path: Option<PathBuf>,
    pub probe_frames: Option<usize>,
    pub stats_path: Option<PathBuf>,
    pub present_mode: String,
    pub frame_latency: Option<u32>,
}

const USER_GUIDE_URL: &str = "https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md";
const TROUBLESHOOTING_URL: &str =
    "https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md#troubleshooting--faq";
const REPORT_ISSUE_URL: &str = "https://github.com/sheppe/Fettle/issues/new/choose";

const SHORTCUT_ROWS: [(&str, &str); 17] = [
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
    ("Ctrl+N", "New scene"),
    ("Ctrl+O", "Open .fettle project"),
    ("Ctrl+S", "Save"),
    ("Ctrl+Shift+S", "Save As…"),
    ("Ctrl+I", "Import"),
    ("Ctrl+E", "Export"),
    ("Ctrl+D", "Duplicate selection"),
    ("Delete / Backspace", "Delete selection"),
    ("Ctrl+A", "Select all (primary = first)"),
    ("M", "Move mode"),
    ("R", "Rotate mode"),
    ("S", "Scale mode"),
    ("F / F6 / double-click MMB", "Fit all visible objects"),
    ("Esc", "Close dialog, or clear selection"),
    ("Enter", "Trigger the primary dialog button"),
];

fn open_external_url(url: &str) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg(url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars || max_chars < 6 {
        return s.to_string();
    }
    let keep = max_chars - 1;
    let left = keep / 2;
    let right = keep - left;
    let mut out: String = chars[..left].iter().collect();
    out.push('…');
    out.extend(chars[chars.len() - right..].iter());
    out
}

/// Export destination folder formatting (UX_DELTA §3 / D-F10-3): cap at 56
/// characters and 420 px inside the 488 px dialog; middle ellipsis keeps the
/// `/`-rooted prefix and the folder tail readable. Never wraps or clips.
const EXPORT_FOLDER_MAX_CHARS: usize = 56;
const EXPORT_FOLDER_MAX_WIDTH: f32 = 420.0;

fn truncate_export_folder(ui: &Ui, text: &str) -> String {
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(
                s.to_string(),
                egui::FontId::proportional(theme::BODY_SIZE),
                theme::TEXT_PRIMARY,
            )
            .size()
            .x
    };
    let chars = text.chars().count();
    let initial = if chars > EXPORT_FOLDER_MAX_CHARS {
        truncate_middle(text, EXPORT_FOLDER_MAX_CHARS)
    } else {
        text.to_string()
    };
    if width(&initial) <= EXPORT_FOLDER_MAX_WIDTH {
        return initial;
    }
    let mut best = "…".to_string();
    let mut lo = 6usize;
    let mut hi = initial.chars().count().saturating_sub(1);
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let candidate = truncate_middle(text, mid);
        if width(&candidate) <= EXPORT_FOLDER_MAX_WIDTH {
            best = candidate;
            lo = mid + 1;
        } else if mid == 6 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    best
}

fn menu_separator(ui: &mut egui::Ui) {
    ui.add_space(6.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(220.0, 1.0), Sense::empty());
    ui.painter().rect_filled(r, 0.0, theme::BORDER);
    ui.add_space(6.0);
}

fn menu_item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: Option<&str>,
    enabled: bool,
    disabled_tip: Option<&str>,
    tooltip: Option<&str>,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(220.0, 24.0), Sense::click());
    if enabled && response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(4), theme::HOVER);
    }
    let p = ui.painter_at(rect);
    p.text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(theme::BUTTON_SIZE),
        if enabled {
            theme::TEXT_PRIMARY
        } else {
            dimmed(theme::TEXT_PRIMARY, false)
        },
    );
    if let Some(sc) = shortcut {
        p.text(
            egui::pos2(rect.right() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            sc,
            egui::FontId::monospace(11.5),
            theme::TEXT_MUTED,
        );
    }
    let owned = label.to_string();
    response
        .widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, enabled, owned.clone()));
    let response = if !enabled {
        if let Some(t) = disabled_tip {
            response.on_disabled_hover_text(t)
        } else {
            response
        }
    } else if let Some(t) = tooltip {
        response.on_hover_text(t)
    } else {
        response
    };
    enabled && response.clicked()
}

/// 2D convex hull (monotone chain) used to draw selection/hover silhouettes
/// as a screen-space overlay that never alters the shaded base material.
fn convex_hull_2d(mut pts: Vec<Pos2>) -> Vec<Pos2> {
    pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    pts.dedup_by(|a, b| a.distance(*b) < 1e-4);
    if pts.len() <= 2 {
        return pts;
    }
    let cross = |o: Pos2, a: Pos2, b: Pos2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut lower: Vec<Pos2> = Vec::with_capacity(pts.len());
    for &q in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<Pos2> = Vec::with_capacity(pts.len());
    for &q in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Vertical space kept between the modal and the top/bottom viewport edges.
const DIALOG_VIEWPORT_MARGIN_Y: f32 = 12.0;

/// Vertical chrome outside the scrolling dialog body (D-F11-2):
/// frame visual padding (2 × (15 margin + 1 stroke) = 32), title row (24),
/// the header separator/spaces (6 + 6 + 8), and the fixed footer (spacing 6 +
/// space 8 + separator 6 + spacing 6 + space 8 + 32 px action row) = 148.
/// Keep in sync with `show_dialog` and `dialog_row`; the 960×600 layout tests
/// pin the footer inside the modal.
const DIALOG_CHROME_H: f32 = 148.0;

/// Maximum outer modal height for a viewport height: leaves a 12 px margin
/// top and bottom so the modal never touches or crosses the window edge.
fn dialog_modal_max_height(viewport_h: f32) -> f32 {
    (viewport_h - 2.0 * DIALOG_VIEWPORT_MARGIN_Y).max(0.0)
}

/// Maximum height available to the scrolling body; the header and fixed
/// footer always fit inside `dialog_modal_max_height`.
fn dialog_body_max_height(viewport_h: f32) -> f32 {
    (dialog_modal_max_height(viewport_h) - DIALOG_CHROME_H).max(0.0)
}

fn dialog_layout_key(dlg: &Dialog, viewport_w: f32, viewport_h: f32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    viewport_w.round().to_bits().hash(&mut h);
    viewport_h.round().to_bits().hash(&mut h);
    match dlg {
        Dialog::ImportStl(d) => (1u8, &d.units, d.repair_after, d.paths.len()).hash(&mut h),
        Dialog::RepairReport(d) => (
            2u8,
            &d.title,
            &d.before,
            &d.after,
            &d.items,
            &d.result,
            d.deep_offer,
            d.error,
        )
            .hash(&mut h),
        Dialog::Export(d) => (3u8, d.scope_all, &d.error, d.browse_dir.is_empty()).hash(&mut h),
        Dialog::Cut(d) => (4u8, &d.plane, &d.error).hash(&mut h),
        Dialog::Hollow(d) => (5u8, &d.error).hash(&mut h),
        Dialog::Simplify(d) => (6u8, d.target_mode, &d.error, d.current_tris).hash(&mut h),
        Dialog::Emboss(d) => (7u8, &d.error).hash(&mut h),
        Dialog::Lithophane(d) => (8u8, &d.error).hash(&mut h),
        Dialog::About => 9u8.hash(&mut h),
        Dialog::Preferences => 10u8.hash(&mut h),
        Dialog::KeyboardShortcuts => 11u8.hash(&mut h),
        Dialog::SaveChanges(d) => (12u8, &d.error).hash(&mut h),
    }
    h.finish()
}

/// Stable per-dialog-kind tag used to give each dialog body its own
/// ScrollArea state (switching dialogs starts at the top instead of
/// inheriting the previous dialog's scroll offset).
fn dialog_kind_id(dlg: &Dialog) -> u8 {
    match dlg {
        Dialog::ImportStl(_) => 1,
        Dialog::RepairReport(_) => 2,
        Dialog::Export(_) => 3,
        Dialog::Cut(_) => 4,
        Dialog::Hollow(_) => 5,
        Dialog::Simplify(_) => 6,
        Dialog::Emboss(_) => 7,
        Dialog::Lithophane(_) => 8,
        Dialog::About => 9,
        Dialog::Preferences => 10,
        Dialog::KeyboardShortcuts => 11,
        Dialog::SaveChanges(_) => 12,
    }
}

fn dialog_width(dlg: &Dialog) -> f32 {
    match dlg {
        Dialog::ImportStl(_) => 480.0,
        Dialog::Export(_) => 520.0,
        Dialog::Cut(_) => 520.0,
        Dialog::Hollow(_) => 480.0,
        Dialog::Simplify(_) => 520.0,
        Dialog::Emboss(_) => 560.0,
        Dialog::Lithophane(_) => 560.0,
        Dialog::RepairReport(_) => 560.0,
        Dialog::Preferences => 520.0,
        Dialog::About => 480.0,
        Dialog::SaveChanges(_) => 480.0,
        Dialog::KeyboardShortcuts => 520.0,
    }
}

fn dialog_primary_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let text = RichText::new(label)
        .size(theme::BUTTON_SIZE)
        .strong()
        .color(if enabled {
            theme::ACCENT_ON
        } else {
            theme::TEXT_MUTED
        });
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(if enabled {
                theme::ACCENT
            } else {
                theme::RAISED
            })
            .stroke(Stroke::new(
                1.0,
                if enabled {
                    theme::ACCENT
                } else {
                    theme::BORDER
                },
            ))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8))
            .min_size(Vec2::new(88.0, 32.0)),
    )
}

fn dialog_secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    dialog_secondary_button_enabled(ui, label, true)
}

fn dialog_secondary_button_enabled(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(
            RichText::new(label)
                .size(theme::BUTTON_SIZE)
                .color(if enabled {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_MUTED
                }),
        )
        .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8))
        .min_size(Vec2::new(88.0, 32.0)),
    )
}

fn dialog_danger_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(theme::BUTTON_SIZE)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(Color32::from_rgb(0xb3, 0x3a, 0x30))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0xb3, 0x3a, 0x30)))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8))
        .min_size(Vec2::new(88.0, 32.0)),
    )
}

/// Separator + spacing that starts every fixed dialog footer.
fn dialog_footer_separator(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
}

fn dialog_row<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    dialog_footer_separator(ui);
    ui.spacing_mut().interact_size.y = 32.0;
    ui.spacing_mut().button_padding = Vec2::new(12.0, 7.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            add(ui)
        })
    })
    .inner
    .inner
}

fn dialog_error_label(ui: &mut egui::Ui, msg: &str) {
    ui.label(RichText::new(msg).size(11.5).color(theme::ERROR));
}

const LICENSE_URL: &str = "https://github.com/sheppe/Fettle/blob/main/LICENSE";

fn collapsible_header(ui: &mut egui::Ui, label: &'static str, open: &mut bool) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(4), theme::HOVER);
    }
    let p = ui.painter_at(rect);
    p.text(
        egui::pos2(rect.left() + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        if *open { "▾" } else { "▸" },
        egui::FontId::proportional(14.0),
        theme::TEXT_SECONDARY,
    );
    p.text(
        egui::pos2(rect.left() + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        theme::TEXT_PRIMARY,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    if response.clicked() {
        *open = !*open;
    }
    ui.add_space(8.0);
}

const PROP_TF_LABELS: [&str; 9] = [
    "Position X (mm)",
    "Position Y (mm)",
    "Position Z (mm)",
    "Rotation X (deg)",
    "Rotation Y (deg)",
    "Rotation Z (deg)",
    "Scale X",
    "Scale Y",
    "Scale Z",
];

impl Default for FettleApp {
    fn default() -> Self {
        Self::new()
    }
}

impl FettleApp {
    /// Headless/test constructor: empty scene, queued dialog seam, in-memory
    /// recent files.
    pub fn new() -> Self {
        Self::with_options(AppOptions::default())
    }

    /// Convenience constructor for headless/kittest harnesses (same as Default).
    pub fn new_for_test() -> Self {
        Self::new()
    }

    /// Canonical scene digest (objects/groups/transforms/colours/meshes only;
    /// excludes selection, counters and next_id) for UI ↔ headless seam checks.
    pub fn scene_digest(&self) -> String {
        self.engine.scene.content_digest()
    }

    /// Queue one automation file-dialog answer (rfd seam bypass).
    pub fn queue_dialog_path(&mut self, path: impl Into<PathBuf>) {
        self.file_dialog
            .push_paths(vec![path.into().to_string_lossy().into_owned()]);
    }

    /// Active camera navigation preset.
    pub fn navigation_preset(&self) -> NavPreset {
        self.navigation_preset
    }

    /// Change the navigation preset: applies immediately and persists to
    /// `settings.json` when a settings path is configured.
    pub fn set_navigation_preset(&mut self, p: NavPreset) {
        self.navigation_preset = p;
        self.save_app_settings();
    }

    /// Current invert-pan preference (D1).
    pub fn invert_pan(&self) -> bool {
        self.invert_pan
    }

    /// Toggle/assign invert-pan immediately and persist it.
    pub fn set_invert_pan(&mut self, invert: bool) {
        self.invert_pan = invert;
        self.save_app_settings();
    }

    fn save_app_settings(&self) {
        save_settings(
            self.settings_path.as_deref(),
            &Settings {
                navigation_preset: self.navigation_preset,
                invert_pan: self.invert_pan,
            },
        );
    }

    /// Monotonic UI pass counter (useful for frame/async progress probes).
    pub fn frame_counter(&self) -> u64 {
        self.frame_counter
    }

    /// Visible progress text while a long operation runs, else None.
    pub fn async_progress(&self) -> Option<String> {
        self.busy_text()
    }

    /// Status-left busy text for the current long operation (D5).
    fn busy_text(&self) -> Option<String> {
        let w = self.busy.as_ref()?;
        let elapsed = w.started.elapsed().as_secs_f64();
        match w.kind {
            BusyKind::Simplify => {
                let pct = w
                    .progress
                    .lock()
                    .ok()
                    .and_then(|g| g.pct)
                    .map(|p| p.clamp(0.0, 100.0));
                let p = pct.unwrap_or(0.0);
                Some(format!("Simplifying… {p:.0}% · {elapsed:.1} s"))
            }
            BusyKind::Boolean
            | BusyKind::Repair
            | BusyKind::Hollow
            | BusyKind::Cut
            | BusyKind::Emboss
            | BusyKind::Lithophane
            | BusyKind::Settle => Some(format!("{}… {:.1} s", w.label, elapsed)),
            BusyKind::Import => {
                let pct = w
                    .progress
                    .lock()
                    .ok()
                    .and_then(|g| g.pct)
                    .map(|p| p.clamp(0.0, 100.0));
                if let Some(p) = pct {
                    Some(format!("Importing… {p:.0}%"))
                } else {
                    Some(format!("Importing… {elapsed:.1} s"))
                }
            }
            BusyKind::DeepRepair => {
                let (round, max_rounds) = w
                    .progress
                    .lock()
                    .ok()
                    .map(|g| (g.round.max(1), g.max_rounds.max(1)))
                    .unwrap_or((1, 5));
                Some(format!(
                    "Deep repairing… {round}/{max_rounds} rounds · {elapsed:.1} s"
                ))
            }
        }
    }

    /// Picking probe: object under (x, y) in viewport-local egui points,
    /// using the same camera + ray/triangle path as viewport clicks.
    pub fn pick_at(&self, x: f32, y: f32) -> Option<u64> {
        let rect = self.viewport_rect?;
        viewport::pick(
            &self.engine.scene,
            &self.camera,
            rect,
            rect.min + Vec2::new(x, y),
        )
    }

    pub fn with_options(opts: AppOptions) -> Self {
        let settings = load_settings(opts.settings_path.as_deref());
        let settings_path = opts.settings_path.clone();
        let present_mode = if opts.present_mode.is_empty() {
            "AutoVsync".to_string()
        } else {
            opts.present_mode.clone()
        };
        let frame_latency = opts.frame_latency.or(Some(1));
        let probe_frames = opts.probe_frames;
        let stats_path = opts.stats_path.clone();
        let file_dialog: Box<dyn FileDialog> = if opts.native_dialog {
            Box::new(NativeFileDialog)
        } else {
            Box::new(QueueFileDialog {
                queue: opts.dialog_paths.into_iter().collect(),
            })
        };
        FettleApp {
            engine: Engine::new(),
            camera: Camera::default(),
            smooth_shading: false,
            status: "Ready.".to_string(),
            status_error: false,
            status_keep_paths: false,
            error_dismissed: false,
            note_banner: None,
            dialog: None,
            repair_offer: None,
            recent: RecentFiles::load(opts.recent_path),
            file_dialog,
            font_dirs: opts.font_dirs,
            project_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            last_save_path: None,
            dirty: false,
            renderer: None,
            adapter_name: "no gpu".to_string(),
            busy: None,
            gen_counter: 0,
            last_ui_ms: 0.0,
            frame_times: VecDeque::with_capacity(30),
            last_frame: Instant::now(),
            had_frame: false,
            fps_idle: true,
            current_dt_ms: None,
            current_submit_ms: 0.0,
            probe_frames,
            probe_frame_no: 0,
            stats_path,
            stats_records: Vec::new(),
            stats_start: None,
            stats_written: false,
            adapter_backend: "none".to_string(),
            adapter_device_type: "none".to_string(),
            adapter_driver: String::new(),
            present_mode,
            frame_latency,
            window_inner_size: [1280, 800],
            native_ppp: 1.0,
            last_digest: String::new(),
            scene_tris_visible: 0,
            rename: None,
            color_hex: String::new(),
            color_error: String::new(),
            color_for: None,
            show_color_popup: false,
            tf_fields: std::array::from_fn(|_| "0".to_string()),
            tf_owner: None,
            tf_rotation: [0.0; 3],
            snap_mode: SnapChoice::Grid,
            snap_step: "1.0".to_string(),
            snap_to: String::new(),
            snap_error: String::new(),
            prop_open: [true, true, false, true],
            tf_error: None,
            tf_dirty_since_error: false,
            tf_focus: None,
            color_focus: false,
            nav_hint_dismissed: false,
            dialog_focus_title: None,
            dialog_layout_key: None,
            dialog_error_focus: None,
            about_icon: None,
            expanded: std::collections::BTreeSet::new(),
            last_boolean_ms: None,
            pending_import: None,
            pending_drop_note: None,
            pending_drop_followup: None,
            drop_frame_handled: 0,
            smoke_frames: opts.smoke_frames,
            screenshot_path: opts.screenshot_path,
            smoke_frame_no: 0,
            screenshot_requested: false,
            screenshot_done: Arc::new(AtomicBool::new(false)),
            screenshot_sent: false,
            should_close: false,
            exit_code: 0,
            initial_open: opts.open_path,
            opened_initial: false,
            gizmo_mode: GizmoMode::Translate,
            gizmo_drag: None,
            scale_link: false,
            render_target: [1280, 800],
            last_render_ok: false,
            viewport_rect: None,
            frame_counter: 0,
            fonts_installed: false,
            ui_cache: None,
            repair_summaries: Vec::new(),
            scene_version: 0,
            tf_stale: false,
            navigation_preset: settings.navigation_preset,
            invert_pan: settings.invert_pan,
            settings_path,
            box_select: None,
            nav_drag_anchor: None,
            nav_last_pos: None,
            gizmo_hover: false,
            hover_object: None,
        }
    }

    /// Attach eframe's wgpu RenderState (real window) to the viewport renderer.
    pub fn attach_render_state(&mut self, rs: egui_wgpu::RenderState) {
        let info = rs.adapter.get_info();
        self.adapter_name = info.name.clone();
        self.adapter_backend = format!("{:?}", info.backend);
        self.adapter_device_type = format!("{:?}", info.device_type);
        self.adapter_driver = info.driver.clone();
        self.renderer = Some(ViewportRenderer::new(rs, self.smooth_shading));
    }

    pub fn queue_dialog_paths(&mut self, paths: impl IntoIterator<Item = String>) {
        self.file_dialog.push_paths(paths.into_iter().collect());
    }

    pub fn scene(&self) -> &Scene {
        &self.engine.scene
    }

    pub fn digest(&self) -> String {
        self.engine.scene.digest()
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn status_message(&self) -> &str {
        &self.status
    }

    pub fn is_busy(&self) -> bool {
        self.busy.is_some()
    }

    /// Active transform mode (Move/Rotate/Scale), exposed for UI tests.
    pub fn gizmo_mode(&self) -> GizmoMode {
        self.gizmo_mode
    }

    fn set_status(&mut self, line: impl Into<String>, error: bool) {
        self.apply_status(line, error, false);
    }

    /// Set an Export result status (D-F10-7): the status bar renders its
    /// resolved destination path without the UI-T4 file-name fold.
    fn set_status_keep_paths(&mut self, line: impl Into<String>, error: bool) {
        self.apply_status(line, error, true);
    }

    fn apply_status(&mut self, line: impl Into<String>, error: bool, keep_paths: bool) {
        self.status = line.into();
        self.status_error = error;
        self.status_keep_paths = keep_paths;
        self.error_dismissed = false;
        self.note_banner = None;
    }

    fn status_level(&self) -> StatusLevel {
        if self.status_error {
            return StatusLevel::Error;
        }
        let s = self.status.as_str();
        if s.contains("warning") && (s.starts_with("Checked — ") || s.contains("Warning:")) {
            return StatusLevel::Warning;
        }
        if s.starts_with("Result: Repaired")
            || s.starts_with("Result: Already clean")
            || s.starts_with("Result: Checked")
        {
            return StatusLevel::Success;
        }
        StatusLevel::Info
    }

    fn error_banner_active(&self) -> bool {
        self.dialog.is_none()
            && !self.error_dismissed
            && matches!(
                self.status_level(),
                StatusLevel::Error | StatusLevel::Warning
            )
    }

    fn selected_objects(&self) -> Vec<&Object> {
        self.engine
            .scene
            .selection
            .iter()
            .filter_map(|&id| self.engine.scene.object(id))
            .collect()
    }

    fn primary_object(&self) -> Option<&Object> {
        let id = *self.engine.scene.selection.first()?;
        self.engine.scene.object(id)
    }

    fn primary_object_name(&self) -> Option<String> {
        self.primary_object().map(|o| o.name.clone())
    }

    fn solid_selection_count(&self) -> usize {
        self.engine
            .scene
            .selection
            .iter()
            .filter(|id| self.engine.scene.object(**id).is_some())
            .count()
    }

    fn selected_solid_names(&self) -> Vec<String> {
        self.engine
            .scene
            .selection
            .iter()
            .filter_map(|&id| self.engine.scene.object(id).map(|o| o.name.clone()))
            .collect()
    }

    fn world_watertight(&self, o: &Object) -> bool {
        if o.mesh.tris.is_empty() {
            return false;
        }
        let wm = o.world_mesh();
        strict_watertight(&diagnose(&wm))
    }

    fn push_recent(&mut self, path: &str) {
        self.recent.add(path);
    }

    /// Run an engine command, updating status/dirty/last outcome. Errors are
    /// plain sentences (no raw Rust errors).
    fn run_command(&mut self, cmd: Command) -> Result<Outcome, String> {
        if self.busy.is_some() && !matches!(cmd, Command::Undo | Command::Redo) {
            self.set_status(
                "Busy — wait for the operation to finish or cancel it.",
                true,
            );
            return Err("Busy — wait for the operation to finish or cancel it.".to_string());
        }
        let started = Instant::now();
        match self.engine.execute(&cmd) {
            Ok(out) => {
                if cmd.cmd_name() == "boolean" {
                    self.last_boolean_ms = Some(started.elapsed().as_secs_f64() * 1000.0);
                }
                self.record_repair_outcome(&out);
                let note = out.notes.first().cloned();
                self.set_status(out.result.clone(), false);
                self.note_banner = note;
                self.dirty = true;
                self.sync_after_change();
                Ok(out)
            }
            Err(e) => {
                let msg = self.map_engine_error_reason(&cmd, &e.message, e.reason);
                self.set_status(msg.clone(), true);
                Err(msg)
            }
        }
    }

    fn map_engine_error(&self, cmd: &Command, raw: &str) -> String {
        self.map_engine_error_reason(cmd, raw, None)
    }

    fn map_engine_error_reason(
        &self,
        cmd: &Command,
        raw: &str,
        reason: Option<OpReason>,
    ) -> String {
        let primary = self
            .primary_object_name()
            .unwrap_or_else(|| "object".into());
        match cmd {
            Command::Hollow { thickness_mm, .. }
                if raw.to_ascii_lowercase().contains("no cavity") =>
            {
                format!(
                    "Wall thickness {} mm leaves no cavity in \"{primary}\". Use a thinner wall.",
                    fmt_len(*thickness_mm)
                )
            }
            Command::Cut { .. }
                if raw.to_ascii_lowercase().contains("cross")
                    || raw.to_ascii_lowercase().contains("interior") =>
            {
                "Cut: the plane does not cross the mesh interior.".to_string()
            }
            Command::Simplify { .. } => {
                if raw.contains("the simplified mesh was not watertight") {
                    "Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.".to_string()
                } else if raw.contains("not closed") || raw.contains("not watertight") {
                    "Could not simplify: mesh is not watertight — run repair first.".to_string()
                } else if raw.contains("kernel could not") || raw.contains("kernel rejected") {
                    "Could not simplify: the mesh could not be simplified (kernel rejected it)."
                        .to_string()
                } else {
                    format!("Could not simplify: {}.", raw.trim_end_matches('.'))
                }
            }
            Command::Emboss { .. } if raw.to_ascii_lowercase().contains("cannot read font") => {
                capitalize(raw).trim_end_matches('.').to_string() + "."
            }
            Command::Emboss { .. } if raw.to_ascii_lowercase().contains("planar") => {
                let face = match cmd {
                    Command::Emboss {
                        placement: EmbossPlacement::Named(f),
                        ..
                    } => capitalize(f),
                    _ => "selected".to_string(),
                };
                format!(
                    "No planar {face} face was found on \"{primary}\" — rotate the part or choose another face."
                )
            }
            Command::Emboss { .. } if raw.starts_with("no ") || raw.starts_with("No ") => {
                capitalize(raw)
            }
            Command::Settle { face, .. }
                if raw.to_ascii_lowercase().contains("planar")
                    || raw.to_ascii_lowercase().contains("no face") =>
            {
                let face = match face {
                    Some(SettleFace::Named(f)) => f.clone(),
                    _ => "planar".to_string(),
                };
                format!("No planar {face} face was found to settle on \"{primary}\".")
            }
            Command::Boolean { op, .. } => {
                let label = op.label();
                match reason {
                    Some(OpReason::OperandNotClosed) => sentence(raw.to_string()),
                    Some(OpReason::SelfIntersectingResult) => format!(
                        "{label} could not finish: the result would self-intersect. Nothing was changed."
                    ),
                    Some(OpReason::KernelRejectedGeometry) => format!(
                        "{label} could not finish: the kernel could not handle this geometry. Nothing was changed."
                    ),
                    Some(OpReason::Other) => {
                        format!("{label} could not finish. Nothing was changed.")
                    }
                    // Non-geometry validation errors (name conflict, group
                    // operand, selection size) carry no boolean reason and
                    // keep their plain capitalised engine sentence.
                    None => capitalize(&sentence(raw.to_string())),
                }
            }
            Command::Rename { name, .. } if raw.contains("already used") => {
                format!("Name \"{name}\" is already used.")
            }
            Command::Import { .. } => capitalize(raw).trim_end_matches('.').to_string() + ".",
            Command::Export { .. } if raw.contains("nothing to export") => {
                "Nothing to export — the scene is empty.".to_string()
            }
            Command::Lithophane { image_display, .. } => {
                if raw.contains("No such file")
                    || raw.contains("not found")
                    || raw.contains("cannot read")
                {
                    format!(
                        "Cannot read image \"{image_display}\": no such file. Check the path and try again."
                    )
                } else if raw.contains("png") || raw.contains("image") {
                    format!("Cannot read image \"{image_display}\": not a valid PNG file.")
                } else {
                    capitalize(raw)
                }
            }
            _ => {
                let mut s = sentence(raw.to_string());
                if let Some(c) = s.chars().next() {
                    s.replace_range(0..c.len_utf8(), &c.to_uppercase().to_string());
                }
                s
            }
        }
    }

    fn sync_after_change(&mut self) {
        // Clear stale inline editors when selection/digest changed.
        let sel = self.engine.scene.selection.clone();
        let primary_id = sel.first().copied();
        if self.tf_owner.as_ref().map(|(id, _)| *id) != primary_id {
            self.tf_owner = None;
            self.tf_error = None;
            self.tf_dirty_since_error = false;
            self.tf_focus = None;
        }
        if self.color_for.as_ref().map(|(id, _)| *id) != primary_id {
            self.color_for = None;
            self.color_error.clear();
            self.color_focus = false;
        }
        self.update_scene_cache();
    }

    /// Cheap live-drag refresh: bump the scene version for repaint/harness
    /// observers and update cached bboxes/centres/small previews in O(objects)
    /// without rebuilding the heavy UiCache (diagnose/volume/world_mesh for
    /// large meshes waits until drag release). Properties fields deliberately
    /// stay at their pre-drag values until `sync_after_change` on release.
    fn sync_during_gesture(&mut self) {
        self.scene_version = self.scene_version.wrapping_add(1);
        let scene = &self.engine.scene;
        if let Some(cache) = &mut self.ui_cache {
            for co in &mut cache.objects {
                if let Some(o) = scene.object(co.id) {
                    co.visible = o.visible;
                    co.color = o.color;
                    co.bbox = o.world_bbox();
                    if o.visible && !o.mesh.tris.is_empty() && o.mesh.tris.len() <= 6000 {
                        co.small_mesh = Some(o.world_mesh());
                    } else {
                        co.small_mesh = None;
                    }
                }
            }
            if let Some(sel) = &mut cache.selection
                && let Some(o) = scene.object(sel.primary_id)
            {
                let bb = o.world_bbox();
                sel.center = bb.center();
                sel.bbox_txt = fmt_bbox(&bb);
                sel.primary_color = o.color;
            }
        }
    }

    /// Observable W-A metric: number of GPU mesh vertex/index buffer builds
    /// (normal recomputes). Transform-only changes keep this constant.
    /// Current W-B proportional-scale link state (session-scoped).
    pub fn scale_link(&self) -> bool {
        self.scale_link
    }

    pub fn mesh_rebuild_count(&self) -> u64 {
        self.renderer
            .as_ref()
            .map(|r| r.mesh_rebuild_count)
            .unwrap_or(0)
    }

    /// Geometry-cache key for the current scene (excludes transforms/colour/
    /// selection; identical for transform-only changes).
    pub fn mesh_rebuild_digest(&self) -> u64 {
        crate::viewport::mesh_rebuild_digest(&self.engine.scene, self.smooth_shading)
    }

    fn update_scene_cache(&mut self) {
        self.scene_tris_visible = self
            .engine
            .scene
            .objects
            .iter()
            .filter(|o| o.visible)
            .map(|o| o.mesh.tris.len())
            .sum();
        // Cheap invalidation: the UI cache is rebuilt lazily on the next frame
        // that needs it (status/properties/viewport), never on every command
        // path with a full-mesh hash.
        self.ui_cache = None;
        self.tf_stale = true;
        self.scene_version = self.scene_version.wrapping_add(1);
        let scene = &self.engine.scene;
        self.repair_summaries
            .retain(|r| scene.object(r.object_id).is_some_and(|o| r.matches(o)));
    }

    /// Record the last repair report only when it describes the object's
    /// current mesh. A partial repair leaves the scene mesh unchanged, so its
    /// candidate report is only tied to this object when the candidate's
    /// triangle/volume state equals the current mesh; otherwise it is stale
    /// and must not drive the selection summary (UX-16-1).
    fn record_repair_outcome(&mut self, out: &Outcome) {
        let Some(meta) = &out.repair else {
            return;
        };
        for &id in &out.object_ids {
            let Some(o) = self.engine.scene.object(id) else {
                self.repair_summaries.retain(|r| r.object_id != id);
                continue;
            };
            let tris = o.mesh.tris.len();
            let volume = if transform_is_identity(&o.transform) {
                o.mesh.signed_volume()
            } else {
                o.world_mesh().signed_volume()
            };
            let tol = 1e-6 * meta.after_volume.abs().max(1.0);
            let same_state = tris == meta.after_tris && (volume - meta.after_volume).abs() <= tol;
            self.repair_summaries.retain(|r| r.object_id != id);
            if same_state && meta.remaining > 0 {
                self.repair_summaries.push(RepairSummaryState {
                    object_id: id,
                    mesh_digest: o.mesh_digest().to_string(),
                    remaining: meta.remaining,
                    remaining_category: meta.remaining_category.clone(),
                });
            }
        }
    }

    fn repair_summary_for(&self, o: &Object) -> Option<&RepairSummaryState> {
        self.repair_summaries.iter().rev().find(|r| r.matches(o))
    }

    fn ensure_ui_cache(&mut self) {
        if self.ui_cache.is_none() {
            self.ui_cache = Some(self.build_ui_cache());
            self.refresh_tf_fields_from_cache();
            self.tf_stale = false;
        }
    }

    fn build_ui_cache(&self) -> UiCache {
        let scene = &self.engine.scene;
        let mut objects = Vec::with_capacity(scene.objects.len());
        for o in &scene.objects {
            let bbox = world_bbox_fast(o);
            let small_mesh = if o.visible && !o.mesh.tris.is_empty() && o.mesh.tris.len() <= 6000 {
                Some(o.world_mesh())
            } else {
                None
            };
            objects.push(CachedObject {
                id: o.id,
                visible: o.visible,
                color: o.color,
                bbox,
                small_mesh,
            });
        }
        let sel_objs: Vec<&Object> = scene
            .selection
            .iter()
            .filter_map(|&id| scene.object(id))
            .collect();
        let mut repair_summary = "Repair: none selected".to_string();
        let mut selection = None;
        if !sel_objs.is_empty() {
            let primary = sel_objs[0];
            let bbox = objects
                .iter()
                .find(|c| c.id == primary.id)
                .map(|c| c.bbox)
                .unwrap_or_default();
            let center = bbox.center();
            let (primary_diag, volume) = if transform_is_identity(&primary.transform) {
                (diagnose(&primary.mesh), primary.mesh.signed_volume())
            } else {
                let wm = primary.world_mesh();
                (diagnose(&wm), wm.signed_volume())
            };
            let total_tris: usize = sel_objs.iter().map(|o| o.mesh.tris.len()).sum();
            selection = Some(CachedSelection {
                count: sel_objs.len(),
                primary_id: primary.id,
                primary_name: primary.name.clone(),
                primary_color: primary.color,
                bbox_txt: fmt_bbox(&bbox),
                vol_txt: format!("{} mm³", fmt_vol(volume)),
                tris_txt: fmt_int(total_tris),
                center,
            });
            let primary_report = self.repair_summary_for(primary);
            let primary_report_blocking = primary_report.is_some_and(|r| r.remaining > 0);
            let wt_primary = !primary_report_blocking && strict_watertight(&primary_diag);
            if sel_objs.len() == 1 {
                if wt_primary {
                    repair_summary = format!("Repair: \"{}\" — watertight", primary.name);
                } else if let Some(r) = primary_report.filter(|r| r.remaining > 0) {
                    // A current report's blocking issues remain even when the
                    // fast diagnostic skipped self-intersections (>size bound).
                    let cat =
                        report_summary_category(r.remaining_category.as_deref(), &primary_diag);
                    repair_summary = format!(
                        "Repair: \"{}\" — {} ({cat})",
                        primary.name,
                        remaining_issue_phrase(r.remaining)
                    );
                } else {
                    let cat = diag_summary_category(&primary_diag);
                    repair_summary =
                        format!("Repair: \"{}\" — 1 issue remaining ({cat})", primary.name);
                }
            } else {
                let mut ok = 0usize;
                for (i, o) in sel_objs.iter().enumerate() {
                    let wt = if i == 0 {
                        wt_primary
                    } else if self.repair_summary_for(o).is_some_and(|r| r.remaining > 0) {
                        false
                    } else if transform_is_identity(&o.transform) {
                        strict_watertight(&diagnose(&o.mesh))
                    } else {
                        strict_watertight(&diagnose(&o.world_mesh()))
                    };
                    if wt {
                        ok += 1;
                    }
                }
                repair_summary = format!(
                    "Repair: {ok} of {} selected objects watertight",
                    sel_objs.len()
                );
            }
        }
        UiCache {
            objects,
            selection,
            repair_summary,
        }
    }

    fn refresh_tf_fields(&mut self) {
        let Some((id, name, c)) = self
            .primary_object()
            .map(|o| (o.id, o.name.clone(), world_bbox_fast(o).center()))
        else {
            self.tf_owner = None;
            return;
        };
        self.set_tf_fields(id, name, c);
    }

    fn refresh_tf_fields_from_cache(&mut self) {
        let Some((id, name, c)) = self.ui_cache.as_ref().and_then(|c| {
            c.selection
                .as_ref()
                .map(|s| (s.primary_id, s.primary_name.clone(), s.center))
        }) else {
            self.tf_owner = None;
            return;
        };
        self.set_tf_fields(id, name, c);
    }

    fn set_tf_fields(&mut self, id: ObjId, name: String, c: Vec3) {
        if self.tf_owner.as_ref().map(|(i, n)| (*i, n.clone())) != Some((id, name.clone())) {
            self.tf_rotation = [0.0, 0.0, 0.0];
        }
        let scales = self
            .engine
            .scene
            .object(id)
            .map(object_scale_factors)
            .unwrap_or([1.0; 3]);
        self.tf_fields = [
            fmt_len(c.x),
            fmt_len(c.y),
            fmt_len(c.z),
            fmt_len(self.tf_rotation[0]),
            fmt_len(self.tf_rotation[1]),
            fmt_len(self.tf_rotation[2]),
            fmt_scale(scales[0]),
            fmt_scale(scales[1]),
            fmt_scale(scales[2]),
        ];
        self.tf_owner = Some((id, name));
    }

    // -----------------------------------------------------------------------
    // Actions (every mutation calls an engine command)
    // -----------------------------------------------------------------------

    fn act_add(&mut self, spec: PrimSpec) {
        if self
            .run_command(Command::Add {
                spec,
                name: None,
                at_mm: None,
            })
            .is_ok()
        {}
    }

    fn act_undo(&mut self) {
        let _ = self.run_command(Command::Undo);
    }
    fn act_redo(&mut self) {
        let _ = self.run_command(Command::Redo);
    }
    fn act_duplicate(&mut self) {
        if self.engine.scene.selection.is_empty() {
            self.set_status("Nothing selected.", true);
            return;
        }
        let _ = self.run_command(Command::Duplicate { targets: None });
    }
    fn act_delete(&mut self) {
        if self.engine.scene.selection.is_empty() {
            self.set_status("Nothing selected.", true);
            return;
        }
        let _ = self.run_command(Command::Delete { targets: None });
    }
    fn act_select_all(&mut self) {
        if self
            .run_command(Command::Select {
                targets: SelectSpec::All,
            })
            .is_ok()
            && self.solid_selection_count() >= 2
        {
            self.status_keep_paths = false;
            self.status
                .push_str(&format!(" Subtract: {}.", self.subtract_hint()));
        }
    }
    fn act_clear_selection(&mut self) {
        let _ = self.run_command(Command::Select {
            targets: SelectSpec::Clear,
        });
    }
    fn act_fit_view(&mut self) {
        let b = self
            .engine
            .scene
            .visible_object_ids()
            .into_iter()
            .filter_map(|id| self.engine.scene.object(id).map(|o| o.world_bbox()))
            .fold(None, |acc: Option<fettle_geom::Aabb>, b| {
                Some(match acc {
                    None => b,
                    Some(a) => fettle_geom::Aabb {
                        min: a.min.min(b.min),
                        max: a.max.max(b.max),
                    },
                })
            });
        if let Some(b) = b {
            let (w, h) = self
                .viewport_rect
                .map(|r| (r.width(), r.height()))
                .unwrap_or((640.0, 480.0));
            self.camera.fit_in_view(b.min, b.max, w, h);
        } else {
            self.camera = Camera::default();
        }
    }

    fn export_scope_objects(&self, scope_all: bool) -> Vec<&Object> {
        if scope_all || self.engine.scene.selection.is_empty() {
            self.engine
                .scene
                .objects
                .iter()
                .filter(|o| o.visible)
                .collect()
        } else {
            self.selected_objects()
        }
    }

    fn export_scope_names(&self, scope_all: bool) -> Option<Vec<String>> {
        if scope_all || self.engine.scene.selection.is_empty() {
            None // engine exports all visible
        } else {
            Some(
                self.selected_objects()
                    .iter()
                    .map(|o| o.name.clone())
                    .collect(),
            )
        }
    }

    fn act_repair(&mut self, names: Option<Vec<String>>) {
        let targets = names.unwrap_or_else(|| {
            self.selected_objects()
                .iter()
                .map(|o| o.name.clone())
                .collect()
        });
        if targets.is_empty() {
            self.set_status("Nothing selected.", true);
            return;
        }
        // Larger meshes run on a background worker so the status bar can show
        // the busy/progress state (D5); small repairs complete synchronously
        // so existing widget flows see the report immediately.
        let total_tris: usize = targets
            .iter()
            .filter_map(|n| {
                self.engine
                    .scene
                    .objects
                    .iter()
                    .find(|o| &o.name == n)
                    .map(|o| o.mesh.tris.len())
            })
            .sum();
        if total_tris > 50_000 && !self.busy.is_some() {
            if let Some(name) = targets.first().cloned() {
                self.start_async_repair(name, false, 5, 600.0);
            }
            return;
        }
        let mut last_report: Option<RepairReportDlg> = None;
        let mut any = false;
        let mut noop = |_phase: &str, _round: usize, _done: usize, _total: usize| {};
        for name in &targets {
            match self
                .engine
                .repair_for_ui(Some(name), 0.8, false, 5, 600.0, &mut noop)
            {
                Ok(out) => {
                    any |= out.undoable;
                    self.record_repair_outcome(&out);
                    if let Some(meta) = &out.repair
                        && should_open_repair_report(meta, false)
                    {
                        self.set_status(out.result.clone(), false);
                        last_report = Some(self.report_dialog(name, meta));
                    } else if let Some(meta) = &out.repair {
                        self.set_status(format!("Result: {}", meta.result_line), false);
                    } else {
                        self.set_status(out.result.clone(), false);
                    }
                }
                Err(e) => {
                    let msg = repair_error_sentence(&e.message);
                    self.set_status(msg.clone(), true);
                    last_report = Some(self.repair_error_dialog(name, &msg));
                }
            }
        }
        self.dirty |= any;
        if let Some(dlg) = last_report {
            self.dialog = Some(Dialog::RepairReport(dlg));
        }
        self.sync_after_change();
    }

    fn report_dialog(&self, name: &str, meta: &RepairMeta) -> RepairReportDlg {
        let before = format!(
            "Before: {} tris, {}, volume {} mm³",
            fmt_int(meta.before_tris),
            if meta.before_watertight {
                "watertight"
            } else {
                "not watertight"
            },
            fmt_vol(meta.before_volume)
        );
        let after = format!(
            "After: {} tris, {}, volume {} mm³",
            fmt_int(meta.after_tris),
            if meta.after_watertight {
                "watertight"
            } else {
                "not watertight"
            },
            fmt_vol(meta.after_volume)
        );
        RepairReportDlg {
            title: format!("Repair report — \"{name}\""),
            before,
            after,
            items: meta.item_lines.clone(),
            result: format!("Result: {}", meta.result_line),
            target_name: Some(name.to_string()),
            deep_offer: meta.deep_offer(),
            error: false,
        }
    }

    /// D-F8-2: a repair that fails opens the report dialog for that object
    /// instead of dead-ending on a red status line. Metrics are unknown, so
    /// `before`/`after` stay empty (the renderer omits them), the plain error
    /// sentence is the item line, and deep repair remains offerable.
    fn repair_error_dialog(&self, name: &str, msg: &str) -> RepairReportDlg {
        RepairReportDlg {
            title: format!("Repair report — \"{name}\""),
            before: String::new(),
            after: String::new(),
            items: vec![msg.to_string()],
            result: format!("Result: Could not repair — {msg}"),
            target_name: Some(name.to_string()),
            deep_offer: true,
            error: true,
        }
    }

    fn start_import(&mut self) {
        self.pending_drop_note = None;
        let picked = self
            .file_dialog
            .pick_files("Import", &["stl", "obj", "ply", "3mf"]);
        if picked.is_empty() {
            self.set_status("Cancelled. Scene unchanged.", false);
            return;
        }
        let any_stl = picked.iter().any(|p| {
            Path::new(p)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("stl"))
        });
        if any_stl {
            self.dialog = Some(Dialog::ImportStl(ImportStlDlg {
                paths: picked,
                units: "mm".to_string(),
                repair_after: false,
            }));
        } else {
            self.perform_import(picked, "mm", false);
        }
    }

    fn perform_import(&mut self, paths: Vec<String>, units: &str, repair_after: bool) {
        let scale = match units {
            "cm" => 10.0,
            "in" => 25.4,
            _ => 1.0,
        };
        // Large imports run on a background worker with a chunked STL
        // progress callback so the status bar shows D5 busy text; small files
        // stay synchronous for existing widget workflows.
        let total_bytes: u64 = paths
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
            .sum();
        if total_bytes > 8 * 1024 * 1024 && self.busy.is_none() {
            self.start_async_import(paths, scale, repair_after);
            return;
        }
        let mut non_watertight: Vec<String> = Vec::new();
        let mut imported_ids: Vec<ObjId> = Vec::new();
        let mut last_line = String::new();
        let mut error_line: Option<String> = None;
        for p in paths {
            let display = p.clone();
            let path = PathBuf::from(&p);
            match self.engine.execute(&Command::Import {
                path_display: display.clone(),
                path,
                name: None,
            }) {
                Ok(out) => {
                    self.dirty = true;
                    last_line = out.result.clone();
                    let id = out.object_ids.first().copied();
                    if let Some(id) = id {
                        if scale != 1.0 {
                            let targets =
                                self.engine.scene.object(id).map(|o| vec![o.name.clone()]);
                            let _ = self.engine.execute(&Command::Scale {
                                factors: [scale, scale, scale],
                                targets,
                            });
                        }
                        imported_ids.push(id);
                        let bad_name = self
                            .engine
                            .scene
                            .object(id)
                            .filter(|o| !self.world_watertight(o))
                            .map(|o| o.name.clone());
                        if let Some(n) = bad_name {
                            non_watertight.push(n);
                        }
                    }
                    self.push_recent(&display);
                    let pd = Path::new(&display)
                        .parent()
                        .filter(|x| !x.as_os_str().is_empty())
                        .map(|x| x.to_path_buf());
                    if let Some(d) = pd {
                        self.project_dir = d;
                    }
                }
                Err(e) => {
                    error_line = Some(self.map_engine_error(
                        &Command::Import {
                            path_display: display.clone(),
                            path: PathBuf::new(),
                            name: None,
                        },
                        &e.message,
                    ));
                    break;
                }
            }
        }
        if let Some(e) = error_line {
            self.set_status(e, true);
            self.sync_after_change();
            return;
        }
        self.set_status(last_line, false);
        if repair_after {
            // Repair every imported object; open report for the first with issues.
            let names: Vec<String> = imported_ids
                .iter()
                .filter_map(|&id| self.engine.scene.object(id).map(|o| o.name.clone()))
                .collect();
            self.repair_offer = None;
            self.act_repair(Some(names));
        } else if !non_watertight.is_empty() {
            let offer = self.repair_offer.get_or_insert_with(Vec::new);
            for n in non_watertight {
                if !offer.contains(&n) {
                    offer.push(n);
                }
            }
        } else if self.repair_offer.as_ref().is_some_and(|v| v.is_empty()) {
            self.repair_offer = None;
        }
        self.sync_after_change();
    }

    fn import_repair_offer(&mut self) {
        let Some(names) = self.repair_offer.take() else {
            return;
        };
        if names.is_empty() {
            return;
        }
        self.act_repair(Some(names));
    }

    fn act_file_new(&mut self) {
        self.pending_drop_note = None;
        if self.scene_has_unsaved() {
            self.dialog = Some(Dialog::SaveChanges(SaveChangesDlg {
                action: PendingFileAction::New,
                error: String::new(),
            }));
        } else {
            self.do_file_new();
        }
    }
    fn scene_has_unsaved(&self) -> bool {
        self.dirty && !self.engine.scene.objects.is_empty()
    }
    fn do_file_new(&mut self) {
        self.pending_drop_note = None;
        self.pending_drop_followup = None;
        self.engine = Engine::new();
        self.repair_offer = None;
        self.dialog = None;
        self.dirty = false;
        self.last_save_path = None;
        self.set_status("New scene.", false);
        self.sync_after_change();
    }

    fn act_file_open(&mut self) {
        self.pending_drop_note = None;
        let Some(p) = self.file_dialog.pick_file("Open", &["fettle"]) else {
            self.set_status("Cancelled. Scene unchanged.", false);
            return;
        };
        if self.scene_has_unsaved() {
            self.dialog = Some(Dialog::SaveChanges(SaveChangesDlg {
                action: PendingFileAction::Open(p),
                error: String::new(),
            }));
        } else {
            self.open_project(&p);
        }
    }

    fn open_project(&mut self, display: &str) {
        let path = PathBuf::from(display);
        match self.engine.execute(&Command::Open {
            path,
            display_path: display.to_string(),
        }) {
            Ok(out) => {
                self.dirty = false;
                self.last_save_path = Some(PathBuf::from(display));
                self.set_status(out.result, false);
                self.push_recent(display);
                if let Some(parent) = Path::new(display).parent()
                    && !parent.as_os_str().is_empty()
                {
                    self.project_dir = parent.to_path_buf();
                }
                self.repair_offer = None;
                self.act_fit_view();
                self.sync_after_change();
                if let Some(note) = self.pending_drop_note.take() {
                    self.set_status(note, false);
                }
                if let Some(f) = self.pending_drop_followup.take() {
                    self.apply_drop_followup(&f);
                }
            }
            Err(e) => {
                self.pending_drop_note = None;
                self.pending_drop_followup = None;
                let m = if e.message.contains("newer Fettle") || e.message.contains("corrupt") {
                    capitalize(&e.message)
                } else {
                    capitalize(&self.map_engine_error(
                        &Command::Open {
                            path: PathBuf::new(),
                            display_path: display.to_string(),
                        },
                        &e.message,
                    ))
                };
                self.set_status(m, true);
            }
        }
    }

    fn act_file_save(&mut self) {
        if let Some(p) = self.last_save_path.clone() {
            self.save_project_to(&p.to_string_lossy());
        } else {
            self.act_file_save_as();
        }
    }

    fn act_file_save_as(&mut self) {
        let Some(p) = self
            .file_dialog
            .pick_save("Save As", "model.fettle", &["fettle"])
        else {
            self.set_status("Cancelled. Scene unchanged.", false);
            return;
        };
        self.save_project_to(&p);
    }

    fn save_project_to(&mut self, path: &str) {
        let path_buf = if Path::new(path).is_absolute() {
            PathBuf::from(path)
        } else {
            self.project_dir.join(path)
        };
        match self.engine.execute(&Command::Save {
            path: path_buf,
            display_path: path.to_string(),
        }) {
            Ok(out) => {
                self.dirty = false;
                self.last_save_path = Some(PathBuf::from(path));
                self.set_status(out.result, false);
                self.push_recent(path);
                if let Some(parent) = Path::new(path).parent()
                    && !parent.as_os_str().is_empty()
                {
                    self.project_dir = parent.to_path_buf();
                }
            }
            Err(e) => {
                let msg = capitalize(&sentence(e.message.replace("cannot write", "Cannot write")));
                self.set_status(msg, true);
            }
        }
    }

    fn open_export_dialog(&mut self) {
        if self.engine.scene.objects.is_empty() {
            self.set_status("Nothing to export — the scene is empty.", true);
            return;
        }
        let fmt = match self
            .last_save_path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
        {
            Some("3mf") => "3MF",
            Some("obj") => "OBJ",
            _ => "STL",
        };
        self.dialog = Some(Dialog::Export(ExportDlg {
            file_name: format!("model.{}", fmt.to_ascii_lowercase()),
            format: fmt.to_string(),
            units: "mm".to_string(),
            scope_all: self.engine.scene.selection.is_empty(),
            error: String::new(),
            browse_dir: self.project_dir.to_string_lossy().into_owned(),
        }));
    }

    fn act_combine(&mut self, op: BoolOpSpec) {
        let solids = self.selected_solid_names();
        if solids.len() < 2 {
            self.set_status(
                "Subtract needs at least 2 selected objects.".to_string(),
                true,
            );
            return;
        }
        let total_tris: usize = self
            .selected_objects()
            .iter()
            .map(|o| o.mesh.tris.len())
            .sum();
        let cmd = Command::Boolean {
            op: op.clone(),
            targets: None,
            name: None,
        };
        if total_tris > 20_000 {
            let label = match op {
                BoolOpSpec::Merge => "Merging",
                BoolOpSpec::Subtract => "Subtracting",
                BoolOpSpec::Intersect => "Intersecting",
            };
            self.start_async_boolean(cmd, label.to_string());
        } else {
            let _ = self.run_command(cmd);
        }
    }

    fn start_async_boolean(&mut self, cmd: Command, label: String) {
        self.start_async_command(cmd, BusyKind::Boolean, &label);
    }

    /// Generic off-thread command worker (D9): clone the engine, execute on a
    /// background thread with the worker's cancel token and a progress
    /// callback, apply the result in `poll_async` only if the worker generation
    /// is still current and not cancelled. Simplify now reports real chunk
    /// progress and exposes Cancel; other audited modify/lithophane/settle ops
    /// stay elapsed-only + `Cancel unavailable` (no fake progress/cancel).
    fn start_async_command(&mut self, cmd: Command, kind: BusyKind, label: &str) {
        self.gen_counter += 1;
        let generation = self.gen_counter;
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_thread = cancel.clone();
        let progress = Arc::new(Mutex::new(BusyProgress::default()));
        let progress_thread = progress.clone();
        let mut engine = self.engine.clone();
        let (tx, rx) = channel();
        let label_thread = label.to_string();
        let err_cmd = cmd.clone();
        let thread = std::thread::spawn(move || {
            if cancel_thread.load(Ordering::Relaxed) {
                return;
            }
            let started = Instant::now();
            let progress_cb = |p: f64| {
                if !p.is_finite() {
                    return;
                }
                if let Ok(mut g) = progress_thread.lock() {
                    let pct = (p.clamp(0.0, 1.0) * 100.0) as f32;
                    g.pct = Some(g.pct.map_or(pct, |old| old.max(pct)));
                }
            };
            let res = engine
                .execute_with_cancel(&cmd, &cancel_thread, &progress_cb)
                .map(|o| (engine.clone(), o))
                .map_err(|e| (e.message, e.reason));
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let _ = tx.send(WorkerMsg {
                generation,
                result: res,
                elapsed_ms,
            });
        });
        self.busy = Some(Worker {
            rx,
            started: Instant::now(),
            label: label_thread,
            cancel,
            kind,
            progress,
            err_cmd,
            repair_target: None,
            _thread: thread,
        });
    }

    /// Current primary object's triangle count, using the same target
    /// resolution as the synchronous `single_object(None, None)` path:
    /// `scene.selection[0]`. Returns 0 when nothing is selected (sync path
    /// then reports the existing selection error).
    fn selected_primary_tris(&self) -> usize {
        self.engine
            .scene
            .selection
            .first()
            .and_then(|id| self.engine.scene.object(*id))
            .map(|o| o.mesh.tris.len())
            .unwrap_or(0)
    }

    /// Route a dialog command synchronously when its target is small, or to
    /// the background worker when `tris` exceeds the D9 threshold. On the
    /// async path the busy conflict copy matches `run_command`'s existing
    /// guard and keeps the dialog open with the inline error.
    fn dispatch_command(
        &mut self,
        cmd: Command,
        kind: BusyKind,
        label: &str,
        tris: usize,
    ) -> Result<(), String> {
        if op_needs_async(tris) {
            if self.busy.is_some() {
                let msg = "Busy — wait for the operation to finish or cancel it.".to_string();
                self.set_status(msg.clone(), true);
                return Err(msg);
            }
            self.start_async_command(cmd, kind, label);
            Ok(())
        } else {
            self.run_command(cmd).map(|_| ())
        }
    }

    /// Background import for large files (D5): parses with a chunked STL
    /// progress callback, applies unit scaling and finalizes UI state in
    /// `poll_async` using `pending_import`.
    fn start_async_import(&mut self, paths: Vec<String>, scale: f64, repair_after: bool) {
        let before_ids: Vec<ObjId> = self.engine.scene.objects.iter().map(|o| o.id).collect();
        let first = paths.first().cloned().unwrap_or_default();
        let err_cmd = Command::Import {
            path_display: first.clone(),
            path: PathBuf::from(&first),
            name: None,
        };
        self.pending_import = Some(PendingImport {
            paths: paths.clone(),
            before_ids,
            repair_after,
        });
        self.gen_counter += 1;
        let generation = self.gen_counter;
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_thread = cancel.clone();
        let mut engine = self.engine.clone();
        let (tx, rx) = channel();
        let progress = Arc::new(Mutex::new(BusyProgress::default()));
        let progress_thread = progress.clone();
        let thread = std::thread::spawn(move || {
            if cancel_thread.load(Ordering::Relaxed) {
                return;
            }
            let started = Instant::now();
            let mut last_out: Option<Outcome> = None;
            let mut error: Option<String> = None;
            let mut cancelled = false;
            for p in paths {
                if cancel_thread.load(Ordering::Relaxed) {
                    cancelled = true;
                    break;
                }
                let display = p.clone();
                let path = PathBuf::from(&p);
                let prog = progress_thread.clone();
                let mut cb = move |done: usize, total: usize| {
                    if total > 0
                        && let Ok(mut g) = prog.lock()
                    {
                        g.pct = Some(((done as f32 / total as f32) * 100.0).clamp(0.0, 100.0));
                    }
                };
                match engine.execute_import_with_progress_cancel(
                    &display,
                    &path,
                    None,
                    &mut cb,
                    &cancel_thread,
                ) {
                    Ok(Some(out)) => {
                        if (scale - 1.0).abs() > 1e-12
                            && let Some(id) = out.object_ids.first().copied()
                            && let Some(name) = engine.scene.object(id).map(|o| o.name.clone())
                        {
                            let _ = engine.execute(&Command::Scale {
                                factors: [scale, scale, scale],
                                targets: Some(vec![name]),
                            });
                        }
                        last_out = Some(out);
                    }
                    Ok(None) => {
                        cancelled = true;
                        break;
                    }
                    Err(e) => {
                        error = Some(e.message);
                        break;
                    }
                }
                if cancel_thread.load(Ordering::Relaxed) {
                    cancelled = true;
                    break;
                }
            }
            if cancelled {
                return;
            }
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let res = match (last_out, error) {
                (_, Some(err)) => Err((err, None)),
                (Some(out), None) => Ok((engine, out)),
                (None, None) => Err(("No files to import.".to_string(), None)),
            };
            let _ = tx.send(WorkerMsg {
                generation,
                result: res,
                elapsed_ms,
            });
        });
        self.busy = Some(Worker {
            rx,
            started: Instant::now(),
            label: "Importing".to_string(),
            cancel,
            kind: BusyKind::Import,
            progress,
            err_cmd,
            repair_target: None,
            _thread: thread,
        });
    }

    /// Background repair / deep repair for large meshes (D4/D5). Uses the
    /// engine's `repair_for_ui` so partial results stay honest (scene
    /// unchanged, report dialog opens, deep repair can be offered/retried).
    fn start_async_repair(&mut self, name: String, deep: bool, max_rounds: usize, max_time_s: f64) {
        self.gen_counter += 1;
        let generation = self.gen_counter;
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_thread = cancel.clone();
        let mut engine = self.engine.clone();
        let (tx, rx) = channel();
        let kind = if deep {
            BusyKind::DeepRepair
        } else {
            BusyKind::Repair
        };
        let label = if deep {
            "Deep repairing".to_string()
        } else {
            "Repairing".to_string()
        };
        let progress = Arc::new(Mutex::new(BusyProgress {
            pct: None,
            round: 1,
            max_rounds: max_rounds.max(1),
        }));
        let progress_thread = progress.clone();
        let name_thread = name.clone();
        let thread = std::thread::spawn(move || {
            if cancel_thread.load(Ordering::Relaxed) {
                return;
            }
            let started = Instant::now();
            let mut cb = |phase: &str, _round: usize, done: usize, total: usize| {
                if deep
                    && phase == "repair"
                    && let Ok(mut g) = progress_thread.lock()
                {
                    g.round = done.max(1);
                    g.max_rounds = total.max(1);
                }
            };
            let res = match engine.repair_for_ui_with_cancel(
                Some(&name_thread),
                0.8,
                deep,
                max_rounds,
                max_time_s,
                &mut cb,
                &cancel_thread,
            ) {
                Ok(RepairUiOutcome::Done(o)) => Ok((engine, *o)),
                Ok(RepairUiOutcome::Cancelled) => Err(("repair was cancelled".to_string(), None)),
                Err(e) => Err((e.message, e.reason)),
            };
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let _ = tx.send(WorkerMsg {
                generation,
                result: res,
                elapsed_ms,
            });
        });
        let err_cmd = Command::Repair {
            targets: Some(vec![name.clone()]),
            thickness_mm: 0.8,
        };
        self.busy = Some(Worker {
            rx,
            started: Instant::now(),
            label,
            cancel,
            kind,
            progress,
            err_cmd,
            repair_target: Some(name),
            _thread: thread,
        });
    }

    fn cancel_async(&mut self) {
        if let Some(w) = &self.busy {
            w.cancel.store(true, Ordering::Relaxed);
        }
        // Bump the generation so any in-flight worker result is stale even if
        // it already reached the channel while the busy state is dropped.
        self.gen_counter += 1;
        self.busy = None;
        self.pending_import = None;
        self.pending_drop_followup = None;
        self.set_status("Cancelled. Scene unchanged.", false);
    }

    fn poll_async(&mut self) {
        let Some(w) = &self.busy else {
            return;
        };
        match w.rx.try_recv() {
            Ok(msg) => {
                let cancelled =
                    w.cancel.load(Ordering::Relaxed) || msg.generation != self.gen_counter;
                let kind = w.kind;
                let err_cmd = w.err_cmd.clone();
                let repair_target = w.repair_target.clone();
                self.busy = None;
                if cancelled {
                    self.pending_import = None;
                    self.pending_drop_followup = None;
                    return;
                }
                match msg.result {
                    Ok((engine, out)) => {
                        self.engine = engine;
                        self.record_repair_outcome(&out);
                        let out_note = out.notes.first().cloned();
                        let mut open_report: Option<RepairReportDlg> = None;
                        if let Some(meta) = &out.repair {
                            let name = out
                                .object_ids
                                .first()
                                .and_then(|id| self.engine.scene.object(*id))
                                .map(|o| o.name.clone())
                                .unwrap_or_else(|| "object".to_string());
                            if should_open_repair_report(meta, kind == BusyKind::DeepRepair) {
                                open_report = Some(self.report_dialog(&name, meta));
                            }
                        }
                        if kind == BusyKind::Boolean
                            && out
                                .title
                                .as_deref()
                                .is_some_and(|t| t.starts_with("Boolean"))
                        {
                            self.last_boolean_ms = Some(msg.elapsed_ms);
                        }
                        if out.undoable {
                            self.dirty = true;
                        }
                        match kind {
                            BusyKind::Import => {
                                if let Some(p) = self.pending_import.take() {
                                    for path in &p.paths {
                                        self.push_recent(path);
                                        if let Some(pd) = Path::new(path)
                                            .parent()
                                            .filter(|x| !x.as_os_str().is_empty())
                                        {
                                            self.project_dir = pd.to_path_buf();
                                        }
                                    }
                                    let added: Vec<(ObjId, String)> = self
                                        .engine
                                        .scene
                                        .objects
                                        .iter()
                                        .filter(|o| !p.before_ids.contains(&o.id))
                                        .map(|o| (o.id, o.name.clone()))
                                        .collect();
                                    let non_watertight: Vec<String> = added
                                        .iter()
                                        .filter(|(id, _)| {
                                            self.engine
                                                .scene
                                                .object(*id)
                                                .is_some_and(|o| !self.world_watertight(o))
                                        })
                                        .map(|(_, n)| n.clone())
                                        .collect();
                                    self.set_status(out.result, false);
                                    if let Some(f) = self.pending_drop_followup.take() {
                                        self.apply_drop_followup(&f);
                                    }
                                    self.sync_after_change();
                                    if p.repair_after && !added.is_empty() {
                                        let names: Vec<String> =
                                            added.iter().map(|(_, n)| n.clone()).collect();
                                        self.repair_offer = None;
                                        self.act_repair(Some(names));
                                    } else if !non_watertight.is_empty() {
                                        let offer = self.repair_offer.get_or_insert_with(Vec::new);
                                        for n in non_watertight {
                                            if !offer.contains(&n) {
                                                offer.push(n);
                                            }
                                        }
                                    } else if self
                                        .repair_offer
                                        .as_ref()
                                        .is_some_and(|v| v.is_empty())
                                    {
                                        self.repair_offer = None;
                                    }
                                    self.sync_after_change();
                                }
                            }
                            _ => {
                                if open_report.is_none()
                                    && let Some(meta) = &out.repair
                                    && meta.found == 0
                                {
                                    self.set_status(format!("Result: {}", meta.result_line), false);
                                } else {
                                    self.set_status(out.result, false);
                                }
                                self.note_banner = out_note;
                                self.sync_after_change();
                                if let Some(dlg) = open_report {
                                    self.dialog = Some(Dialog::RepairReport(dlg));
                                }
                            }
                        }
                    }
                    Err((raw, reason)) => {
                        self.pending_import = None;
                        self.pending_drop_followup = None;
                        let cmd = err_cmd;
                        let is_repair = matches!(kind, BusyKind::Repair | BusyKind::DeepRepair);
                        if is_repair && raw == "repair was cancelled" {
                            // Defensive: cancellation is not an error report.
                            return;
                        }
                        let msg = if is_repair {
                            repair_error_sentence(&raw)
                        } else {
                            self.map_engine_error_reason(&cmd, &raw, reason)
                        };
                        self.set_status(msg.clone(), true);
                        if is_repair {
                            let name = repair_target.unwrap_or_else(|| "object".to_string());
                            self.dialog =
                                Some(Dialog::RepairReport(self.repair_error_dialog(&name, &msg)));
                        }
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.busy = None;
                self.pending_import = None;
                self.pending_drop_followup = None;
            }
        }
    }

    fn try_export(&mut self, dlg: &mut ExportDlg, anyway: bool) -> bool {
        // Decide scope and validate.
        let scope_all = dlg.scope_all || self.engine.scene.selection.is_empty();
        let (scope_objs, targets, name_label): (Vec<&Object>, Option<Vec<String>>, String) = {
            let objs = self.export_scope_objects(scope_all);
            let names = self.export_scope_names(scope_all);
            let label = if objs.len() == 1 {
                format!("\"{}\"", objs[0].name)
            } else {
                format!("{} objects", objs.len())
            };
            (objs, names, label)
        };
        if scope_objs.is_empty() {
            dlg.error = "Nothing to export — the scene is empty.".to_string();
            self.set_status(dlg.error.clone(), true);
            return false;
        }
        let ext = dlg
            .file_name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !matches!(ext.as_str(), "stl" | "obj" | "ply" | "3mf") {
            dlg.error = "Choose a file name ending in .stl, .obj, .ply, or .3mf.".to_string();
            self.set_status(dlg.error.clone(), true);
            return false;
        }
        let watertight = scope_objs.iter().all(|o| self.world_watertight(o));
        if !watertight && !anyway {
            dlg.error =
                "Warning: the model is not watertight — slicers may fail or produce bad prints."
                    .to_string();
            return false;
        }
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let destination = resolve_export_destination(dlg, &self.project_dir, &cwd);
        let path = destination.path;
        let display = destination.status_display;
        let scale: f64 = match dlg.units.as_str() {
            "cm" => 10.0,
            "in" => 25.4,
            _ => 1.0,
        };
        let res = if (scale - 1.0).abs() < 1e-12 {
            self.engine.execute(&Command::Export {
                path: path.clone(),
                display_path: display.clone(),
                targets,
            })
        } else {
            // Units conversion is an export-time copy scale; the scene is not mutated.
            let mut mesh = fettle_geom::Mesh {
                positions: Vec::new(),
                tris: Vec::new(),
            };
            for o in &scope_objs {
                let wm = o.world_mesh();
                let off = mesh.positions.len() as u32;
                mesh.positions
                    .extend(wm.positions.iter().map(|p| *p * scale));
                mesh.tris
                    .extend(wm.tris.iter().map(|t| [t[0] + off, t[1] + off, t[2] + off]));
            }
            match fettle_io::write_mesh(&path, &mesh) {
                Ok(()) => Ok(Outcome {
                    result: format!(
                        "Exported {name_label} → {display} ({} tris).",
                        fmt_int(mesh.tris.len())
                    ),
                    object_ids: Vec::new(),
                    extra_lines: Vec::new(),
                    notes: Vec::new(),
                    inputs: None,
                    empty: None,
                    title: None,
                    undoable: false,
                    repair: None,
                }),
                Err(e) => Err(fettle_scene::engine::ExecError::fatal(format!(
                    "cannot write {display}: {e}"
                ))),
            }
        };
        match res {
            Ok(out) => {
                let mut line = out.result;
                if !watertight {
                    line = line.trim_end_matches('.').to_string() + " — warning: not watertight.";
                }
                if let Some(parent) = path.parent() {
                    self.project_dir = parent.to_path_buf();
                }
                // D-F10-7: keep the resolved export destination path visible.
                self.set_status_keep_paths(line, false);
                true
            }
            Err(e) => {
                dlg.error = capitalize(&sentence(
                    e.message.replace("cannot write", "Cannot write").replace(
                        "Choose a writable path with -o <dir> or fix the script path",
                        "Choose a writable path",
                    ),
                ));
                self.set_status(dlg.error.clone(), true);
                false
            }
        }
    }

    fn act_snap_now(&mut self) {
        let Some((primary_id, primary_name)) =
            self.primary_object().map(|o| (o.id, o.name.clone()))
        else {
            self.set_status("Nothing selected.", true);
            return;
        };
        let step = parse_f64(&self.snap_step).unwrap_or(1.0);
        if step.is_nan() || step <= 0.0 {
            self.snap_error = "Snap step must be a positive number.".to_string();
            self.set_status(self.snap_error.clone(), true);
            return;
        }
        self.snap_error.clear();
        let mode = match self.snap_mode {
            SnapChoice::Grid => SnapMode::Grid,
            SnapChoice::Vertex => SnapMode::Vertex,
            SnapChoice::Centre => SnapMode::Centre,
        };
        let to = if self.snap_mode == SnapChoice::Grid {
            None
        } else {
            let target = if !self.snap_to.trim().is_empty() {
                Some(self.snap_to.trim().to_string())
            } else {
                self.engine
                    .scene
                    .objects
                    .iter()
                    .find(|o| o.id != primary_id)
                    .map(|o| o.name.clone())
            };
            match target {
                Some(t) => Some(t),
                None => {
                    let e = "Snap needs another object to snap to.".to_string();
                    self.snap_error = e.clone();
                    self.set_status(e, true);
                    return;
                }
            }
        };
        let cmd = Command::Snap {
            mode,
            step_mm: step,
            to,
            targets: Some(vec![primary_name]),
        };
        let _ = self.run_command(cmd);
    }

    // -----------------------------------------------------------------------
    // Frame loop
    // -----------------------------------------------------------------------

    /// Context-entry UI (compatibility for harness adapters that only hold a
    /// `Context`): builds a root-like Ui covering the viewport and calls `show`.
    pub fn ui(&mut self, ctx: &egui::Context) {
        let mut ui = Ui::new(
            ctx.clone(),
            egui::Id::unique("fettle-app-root"),
            egui::UiBuilder::new()
                .layer_id(egui::LayerId::background())
                .max_rect(ctx.content_rect()),
        );
        self.show(&mut ui);
    }

    /// The complete UI. Call from `eframe::App::ui` or a kittest harness.
    pub fn show(&mut self, ui: &mut Ui) {
        let t0 = Instant::now();
        let ctx = ui.ctx().clone();
        self.frame_counter += 1;
        if !self.fonts_installed {
            self.fonts_installed = true;
            install_fallback_font(&ctx);
            theme::install(&ctx);
        }
        let dt_ms = if self.had_frame {
            Some(t0.duration_since(self.last_frame).as_secs_f64() * 1000.0)
        } else {
            None
        };
        self.last_frame = t0;
        self.had_frame = true;
        self.current_dt_ms = dt_ms;
        self.current_submit_ms = 0.0;
        if let Some(dt) = dt_ms {
            if dt.is_finite() && dt <= 250.0 {
                if self.frame_times.len() >= 30 {
                    self.frame_times.pop_front();
                }
                self.frame_times.push_back(dt);
                self.fps_idle = false;
            } else {
                self.frame_times.clear();
                self.fps_idle = true;
            }
        }
        self.update_viewport_metrics(&ctx);
        self.poll_async();
        if !self.opened_initial {
            self.opened_initial = true;
            if let Some(p) = self.initial_open.take() {
                self.open_project(&p.to_string_lossy());
            }
        }
        if self.dialog.is_none() {
            self.dialog_focus_title = None;
            self.dialog_layout_key = None;
        }
        self.process_dropped_input(&ctx);
        self.handle_shortcuts(&ctx);
        // Modal dialogs disable the background in AccessKit and pointer input.
        if self.dialog.is_some() {
            ui.disable();
        }
        self.menu_bar(ui);
        self.toolbar(ui);
        self.status_bar(ui);
        self.objects_panel(ui);
        self.properties_panel(ui);
        self.central_viewport(ui);
        if let Some(mut dlg) = self.dialog.take() {
            let keep = self.show_dialog(&ctx, &mut dlg);
            if keep {
                self.dialog = Some(dlg);
            }
        }
        // The busy/progress card lives in its own foreground layer above any
        // modal dialog so Repair/DeepRepair (reachable from the report dialog)
        // stay visible and cancellable, per the Phase 3.8 UX contract.
        self.show_busy_card_layer(&ctx);
        let ui_ms = t0.elapsed().as_secs_f64() * 1000.0;
        self.last_ui_ms = ui_ms;
        if self.current_frame_tracked() {
            if self.stats_start.is_none() {
                self.stats_start = Some(t0);
            }
            self.stats_records.push(FrameRecord {
                dt_ms,
                ui_ms,
                submit_ms: self.current_submit_ms,
            });
        }
        // Wake once after 500 ms when active so Diagnostics can fall back to `idle`.
        if self.fps_stats().is_some() && self.renderer.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        // Keep progress/spinner ticking during long operations (without an
        // immediate repaint loop, so kittest `run()` still settles promptly).
        if self.busy.is_some() {
            // Keep progress/spinner ticking during long operations without an
            // immediate repaint loop (kittest `run()` settles after a frame).
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        self.probe_step(&ctx);
        self.smoke_step(&ctx);
    }

    fn current_frame_tracked(&self) -> bool {
        self.stats_path.is_some() || self.probe_frames.is_some()
    }

    fn update_viewport_metrics(&mut self, ctx: &egui::Context) {
        let content = ctx.content_rect();
        let (inner, native_ppp, ppp) = ctx.input(|i| {
            let vp = i.viewport();
            let inner = vp
                .inner_rect
                .map(|r| (r.width(), r.height()))
                .unwrap_or((content.width(), content.height()));
            (inner, vp.native_pixels_per_point, i.pixels_per_point())
        });
        let scale = native_ppp.unwrap_or(ppp).max(0.1);
        self.window_inner_size = [
            (inner.0 * scale).round().max(1.0) as u32,
            (inner.1 * scale).round().max(1.0) as u32,
        ];
        self.native_ppp = scale;
    }

    fn fps_stats(&self) -> Option<(u32, f64)> {
        // Require a short run of continuous frames before showing an fps value;
        // this keeps the initial/on-demand idle state as `idle`.
        if self.fps_idle || self.frame_times.len() < 4 {
            return None;
        }
        let mean = self.frame_times.iter().sum::<f64>() / self.frame_times.len() as f64;
        if mean <= 0.0 || !mean.is_finite() {
            None
        } else {
            Some(((1000.0 / mean).round() as u32, mean))
        }
    }

    fn write_stats(&mut self) {
        let records = &self.stats_records;
        if records.is_empty() {
            return;
        }
        let frames = records.len();
        let intervals: Vec<f64> = records
            .iter()
            .filter_map(|r| r.dt_ms)
            .filter(|v| v.is_finite() && *v > 0.0)
            .collect();
        let mut isorted = intervals.clone();
        isorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let i_p50 = percentile(&isorted, 50.0);
        let i_p95 = percentile(&isorted, 95.0);
        let i_p99 = percentile(&isorted, 99.0);
        let i_max = isorted.last().copied().unwrap_or(0.0);
        let over_budget_pct = if isorted.is_empty() {
            0.0
        } else {
            let limit = 1.5 * i_p50;
            isorted.iter().filter(|v| **v > limit).count() as f64 / isorted.len() as f64 * 100.0
        };
        let ui_vals: Vec<f64> = records.iter().map(|r| r.ui_ms).collect();
        let sub_vals: Vec<f64> = records.iter().map(|r| r.submit_ms).collect();
        let (ui_p50, ui_p95, ui_max) = stats_summary(&ui_vals);
        let (sub_p50, sub_p95, sub_max) = stats_summary(&sub_vals);
        let mut elapsed_s = intervals.iter().sum::<f64>() / 1000.0;
        if elapsed_s <= 0.0 {
            elapsed_s = self
                .stats_start
                .map(|t| t.elapsed().as_secs_f64())
                .unwrap_or(0.0)
                .max(1e-6);
        }
        let fps_mean = frames as f64 / elapsed_s.max(1e-9);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let header = serde_json::json!({
            "adapter_name": self.adapter_name,
            "backend": self.adapter_backend,
            "device_type": self.adapter_device_type,
            "driver": self.adapter_driver,
            "present_mode": self.present_mode,
            "desired_maximum_frame_latency": self.frame_latency,
            "window_inner_size": self.window_inner_size,
            "native_pixels_per_point": self.native_ppp,
            "scene_tris": self.scene_tris_visible,
            "objects": self.engine.scene.objects.len(),
            "version": env!("CARGO_PKG_VERSION"),
            "timestamp": timestamp,
        });
        let summary = serde_json::json!({
            "frames": frames,
            "elapsed_s": elapsed_s,
            "fps_mean": fps_mean,
            "over_budget_pct": over_budget_pct,
            "interval_ms": { "p50_ms": i_p50, "p95_ms": i_p95, "p99_ms": i_p99, "max_ms": i_max },
            "ui_ms": { "p50_ms": ui_p50, "p95_ms": ui_p95, "max_ms": ui_max },
            "submit_ms": { "p50_ms": sub_p50, "p95_ms": sub_p95, "max_ms": sub_max },
        });
        let doc = serde_json::json!({
            "schema": "fettle.framestats/1",
            "header": header,
            "summary": summary,
        });
        if let Some(path) = &self.stats_path {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(bytes) = serde_json::to_vec_pretty(&doc) {
                let _ = std::fs::write(path, bytes);
            }
        }
        eprintln!(
            "framestats: adapter=\"{}\" backend={} {} frames {:.1}s {:.1} fps | interval p50 {:.1} p95 {:.1} max {:.1} ms | ui p50 {:.2} ms | submit p50 {:.2} ms",
            self.adapter_name,
            self.adapter_backend,
            frames,
            elapsed_s,
            fps_mean,
            i_p50,
            i_p95,
            i_max,
            ui_p50,
            sub_p50
        );
        self.stats_written = true;
    }

    fn probe_step(&mut self, ctx: &egui::Context) {
        let Some(n) = self.probe_frames else {
            return;
        };
        if self.should_close {
            return;
        }
        self.probe_frame_no += 1;
        if self.probe_frame_no < n {
            ctx.request_repaint();
        } else {
            self.write_stats();
            self.should_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn repair_summary(&self) -> String {
        self.ui_cache
            .as_ref()
            .map(|c| c.repair_summary.clone())
            .unwrap_or_else(|| "Repair: none selected".to_string())
    }

    fn diagnostics(&self) -> String {
        let tris = fmt_int(self.scene_tris_visible);
        let n = self.engine.scene.objects.len();
        match self.fps_stats() {
            Some((fps, ms)) => format!("{fps} fps · {ms:.1} ms | {tris} tris | {n} objects"),
            None => format!("idle | {tris} tris | {n} objects"),
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (keys, mods) = ctx.input(|i| {
            let mut pressed = Vec::new();
            for k in [
                Key::Z,
                Key::Y,
                Key::S,
                Key::O,
                Key::N,
                Key::I,
                Key::E,
                Key::D,
                Key::A,
                Key::F,
                Key::F6,
                Key::Delete,
                Key::Backspace,
                Key::Escape,
                Key::Enter,
                Key::M,
                Key::R,
                Key::S,
            ] {
                if i.key_pressed(k) {
                    pressed.push(k);
                }
            }
            (pressed, i.modifiers)
        });
        let ctrl = mods.ctrl || mods.command;
        let shift = mods.shift;
        let dialog_open = self.dialog.is_some() || self.repair_offer.is_some();
        // An active live gizmo drag owns Escape: cancel the gesture and
        // consume the key (no selection change, no undo checkpoint).
        if keys.contains(&Key::Escape)
            && (self.gizmo_drag.is_some() || self.engine.gesture_active())
        {
            self.gizmo_drag = None;
            self.engine.cancel_gesture();
            self.sync_after_change();
            self.set_status("Drag cancelled.", false);
            return;
        }
        // Esc always cancels the top dialog / banner first.
        if keys.contains(&Key::Escape) {
            if self.dialog.is_some() {
                self.dialog = None;
                self.pending_drop_note = None;
                self.pending_drop_followup = None;
                self.set_status("Cancelled. Scene unchanged.", false);
                return;
            }
            if self.repair_offer.take().is_some() {
                return;
            }
            if self.error_banner_active() {
                self.error_dismissed = true;
                return;
            }
            if self.note_banner.is_some() {
                self.note_banner = None;
                return;
            }
            if !dialog_open {
                // Let an open menu/popup consume Esc first; don't also clear
                // the viewport selection in the same key press.
                if egui::Popup::is_any_open(ctx) {
                    return;
                }
                self.act_clear_selection();
                return;
            }
        }
        if self.dialog.is_some() {
            return; // modal: shortcuts behind the dialog are disabled
        }
        // Only an active text edit owns the keyboard (typing Ctrl+A/letters in
        // Properties/Objects must not fire shortcuts). Clicking the viewport,
        // an Objects row or a toolbar button leaves keyboard focus on a
        // non-text widget; egui_wants_keyboard_input() would wrongly block all
        // Ctrl shortcuts after that click, so check text-edit focus specifically.
        if ctx.text_edit_focused() {
            return;
        }
        if self.busy.is_some() {
            return;
        }
        if self.repair_offer.is_some() && !keys.contains(&Key::Enter) {
            // banner is non-modal; shortcuts still work except delete/undo noise
        }
        if ctrl && keys.contains(&Key::Z) && !shift {
            self.act_undo();
        }
        if ctrl && (keys.contains(&Key::Y) || (shift && keys.contains(&Key::Z))) {
            self.act_redo();
        }
        if ctrl && keys.contains(&Key::S) {
            if shift {
                self.act_file_save_as();
            } else {
                self.act_file_save();
            }
        }
        if ctrl && keys.contains(&Key::O) {
            self.act_file_open();
        }
        if ctrl && keys.contains(&Key::N) {
            self.act_file_new();
        }
        if ctrl && keys.contains(&Key::I) {
            self.start_import();
        }
        if ctrl && keys.contains(&Key::E) {
            if self.engine.scene.objects.is_empty() {
                self.set_status("Nothing to export — the scene is empty.", true);
            } else {
                self.open_export_dialog();
            }
        }
        if ctrl && keys.contains(&Key::D) {
            self.act_duplicate();
        }
        if ctrl && keys.contains(&Key::A) {
            self.act_select_all();
        }
        // D2: plain M/R/S switch the active gizmo mode (guards above kept
        // typing fields, open dialogs and modifier combos inert).
        if !ctrl && !shift && !mods.alt {
            if keys.contains(&Key::M) {
                self.gizmo_mode = GizmoMode::Translate;
                self.set_status("Move mode.", false);
            } else if keys.contains(&Key::R) {
                self.gizmo_mode = GizmoMode::Rotate;
                self.set_status("Rotate mode.", false);
            } else if keys.contains(&Key::S) {
                self.gizmo_mode = GizmoMode::Scale;
                self.set_status("Scale mode.", false);
            }
        }
        if (keys.contains(&Key::Delete) || keys.contains(&Key::Backspace)) && !ctrl {
            self.act_delete();
        }
        if (keys.contains(&Key::F) || keys.contains(&Key::F6)) && !ctrl {
            self.act_fit_view();
        }
    }

    // ---- menu bar ---------------------------------------------------------

    fn menu_bar(&mut self, ui: &mut Ui) {
        egui::Panel::top("menu_bar")
            .exact_size(28.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL_BG)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 24.0;
                ui.spacing_mut().button_padding = Vec2::new(8.0, 2.0);
                egui::MenuBar::new().ui(ui, |ui| {
                    // ---- File ----
                    ui.menu_button("File", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if menu_item(ui, "New", Some("Ctrl+N"), true, None, None) {
                            ui.close();
                            self.act_file_new();
                        }
                        if menu_item(ui, "Open…", Some("Ctrl+O"), true, None, None) {
                            ui.close();
                            self.act_file_open();
                        }
                        let has_recent = !self.recent.paths.is_empty();
                        let recent = ui.add_enabled_ui(has_recent, |ui| {
                            ui.menu_button("Open Recent ▸", |ui| {
                                ui.set_min_width(220.0);
                                ui.spacing_mut().item_spacing.y = 0.0;
                                if self.recent.paths.is_empty() {
                                    let _ = menu_item(ui, "No recent files", None, false, None, None);
                                } else {
                                    let items = self.recent.paths.clone();
                                    for p in items {
                                        let display = truncate_middle(&p, 52);
                                        if menu_item(ui, &display, None, true, None, Some(&p)) {
                                            ui.close();
                                            self.open_project(&p);
                                        }
                                    }
                                    menu_separator(ui);
                                    if menu_item(ui, "Clear Recent", None, true, None, None) {
                                        self.recent.clear();
                                        ui.close();
                                    }
                                }
                            })
                        });
                        let recent_resp = recent.inner.response;
                        recent_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                has_recent,
                                "Open Recent",
                            )
                        });
                        if !has_recent {
                            recent_resp.on_disabled_hover_text("No recent files");
                        }
                        menu_separator(ui);
                        if menu_item(ui, "Save", Some("Ctrl+S"), true, None, None) {
                            ui.close();
                            self.act_file_save();
                        }
                        if menu_item(ui, "Save As…", Some("Ctrl+Shift+S"), true, None, None) {
                            ui.close();
                            self.act_file_save_as();
                        }
                        menu_separator(ui);
                        if menu_item(ui, "Import…", Some("Ctrl+I"), true, None, None) {
                            ui.close();
                            self.start_import();
                        }
                        let can_export = self.engine.scene.objects.iter().any(|o| o.visible);
                        if menu_item(
                            ui,
                            "Export…",
                            Some("Ctrl+E"),
                            can_export,
                            Some("Nothing to export — the scene is empty."),
                            None,
                        ) {
                            ui.close();
                            self.open_export_dialog();
                        }
                        menu_separator(ui);
                        if menu_item(ui, "Quit", Some("Ctrl+Q"), true, None, None) {
                            ui.close();
                            self.request_quit();
                        }
                    });
                    // ---- Edit ----
                    ui.menu_button("Edit", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let can_undo = self.engine.undo_depth() > 0;
                        if menu_item(
                            ui,
                            "Undo",
                            Some("Ctrl+Z"),
                            can_undo,
                            Some("Nothing to undo"),
                            None,
                        ) {
                            ui.close();
                            self.act_undo();
                        }
                        let can_redo = self.engine.redo_depth() > 0;
                        if menu_item(
                            ui,
                            "Redo",
                            Some("Ctrl+Y"),
                            can_redo,
                            Some("Nothing to redo"),
                            None,
                        ) {
                            ui.close();
                            self.act_redo();
                        }
                        menu_separator(ui);
                        let has_sel = !self.engine.scene.selection.is_empty();
                        if menu_item(
                            ui,
                            "Duplicate",
                            Some("Ctrl+D"),
                            has_sel,
                            Some("Select an object first."),
                            None,
                        ) {
                            ui.close();
                            self.act_duplicate();
                        }
                        if menu_item(
                            ui,
                            "Delete",
                            Some("Del"),
                            has_sel,
                            Some("Select an object first."),
                            None,
                        ) {
                            ui.close();
                            self.act_delete();
                        }
                        menu_separator(ui);
                        if menu_item(ui, "Preferences…", None, true, None, None) {
                            ui.close();
                            self.dialog = Some(Dialog::Preferences);
                        }
                    });
                    // ---- Add ----
                    ui.menu_button("Add", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (label, tip, spec) in primitive_catalog() {
                            if menu_item(ui, label, None, true, None, Some(tip)) {
                                ui.close();
                                self.act_add(spec);
                            }
                        }
                    });
                    // ---- Combine ----
                    ui.menu_button("Combine", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let can = self.solid_selection_count() >= 2;
                        for (label, op) in [
                            ("Merge", BoolOpSpec::Merge),
                            ("Subtract", BoolOpSpec::Subtract),
                            ("Intersect", BoolOpSpec::Intersect),
                        ] {
                            let disabled_tip = format!("Select at least 2 objects to {label}.");
                            let tip = match op {
                                BoolOpSpec::Merge => {
                                    "Merge selected objects into one (union).".to_string()
                                }
                                BoolOpSpec::Subtract => format!(
                                    "Subtract the other selected objects from the primary object ({} − others).",
                                    self.primary_object_name().unwrap_or_default()
                                ),
                                BoolOpSpec::Intersect => {
                                    "Keep only the overlapping volume of the selected objects."
                                        .to_string()
                                }
                            };
                            if menu_item(
                                ui,
                                label,
                                None,
                                can,
                                Some(&disabled_tip),
                                Some(&tip),
                            ) {
                                ui.close();
                                self.act_combine(op);
                            }
                        }
                    });
                    // ---- Modify ----
                    ui.menu_button("Modify", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let sel_any = !self.engine.scene.selection.is_empty();
                        let one = self.selected_objects().len() == 1
                            && self.engine.scene.selection.len() == 1;
                        if menu_item(
                            ui,
                            "Repair",
                            None,
                            sel_any,
                            Some("Select an object first."),
                            Some("Repair the selected object"),
                        ) {
                            ui.close();
                            self.act_repair(None);
                        }
                        for (label, which) in [
                            ("Cut…", 0),
                            ("Hollow…", 1),
                            ("Simplify…", 2),
                            ("Emboss…", 3),
                        ] {
                            if menu_item(
                                ui,
                                label,
                                None,
                                one,
                                Some("Select one object first."),
                                None,
                            ) {
                                ui.close();
                                self.open_modify_dialog(which);
                            }
                        }
                        menu_separator(ui);
                        let settle = ui.add_enabled_ui(one, |ui| {
                            ui.menu_button("Settle ▸", |ui| {
                                ui.set_min_width(220.0);
                                ui.spacing_mut().item_spacing.y = 0.0;
                                let faces = [
                                    ("Auto", None),
                                    ("Top", Some("top")),
                                    ("Bottom", Some("bottom")),
                                    ("Left", Some("left")),
                                    ("Right", Some("right")),
                                    ("Front", Some("front")),
                                    ("Back", Some("back")),
                                ];
                                for (label, face) in faces {
                                    if menu_item(
                                        ui,
                                        label,
                                        None,
                                        one,
                                        Some("Select one object first."),
                                        None,
                                    ) {
                                        ui.close();
                                        let sf = face
                                            .map(|f| SettleFace::Named(f.to_string()));
                                        let tris = self.selected_primary_tris();
                                        let _ = self.dispatch_command(
                                            Command::Settle {
                                                face: sf,
                                                target: None,
                                            },
                                            BusyKind::Settle,
                                            "Settling",
                                            tris,
                                        );
                                    }
                                }
                            })
                        });
                        let settle_resp = settle.inner.response;
                        settle_resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Button,
                                one,
                                "Settle",
                            )
                        });
                        if !one {
                            settle_resp.on_disabled_hover_text("Select one object first.");
                        }
                        if menu_item(ui, "Image to Lithophane…", None, true, None, None) {
                            ui.close();
                            self.dialog = Some(Dialog::Lithophane(LithophaneDlg::default()));
                        }
                    });
                    // ---- Help ----
                    ui.menu_button("Help", |ui| {
                        ui.set_min_width(220.0);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if menu_item(ui, "User guide", None, true, None, None) {
                            ui.close();
                            open_external_url(USER_GUIDE_URL);
                        }
                        if menu_item(ui, "Keyboard shortcuts", None, true, None, None) {
                            ui.close();
                            self.dialog = Some(Dialog::KeyboardShortcuts);
                        }
                        if menu_item(ui, "Troubleshooting", None, true, None, None) {
                            ui.close();
                            open_external_url(TROUBLESHOOTING_URL);
                        }
                        if menu_item(ui, "Report an issue", None, true, None, None) {
                            ui.close();
                            open_external_url(REPORT_ISSUE_URL);
                        }
                        menu_separator(ui);
                        if menu_item(ui, "About Fettle", None, true, None, None) {
                            ui.close();
                            self.dialog = Some(Dialog::About);
                        }
                    });
                });
            });
    }

    fn open_modify_dialog(&mut self, which: usize) {
        let Some(o) = self.primary_object() else {
            self.set_status("Select one object first.", true);
            return;
        };
        let name = o.name.clone();
        let bbox = o.world_bbox();
        let center = bbox.center();
        let tris = o.mesh.tris.len();
        match which {
            0 => {
                self.dialog = Some(Dialog::Cut(CutDlg {
                    plane: "Z".into(),
                    position: fmt_len(center.z),
                    nx: "0".into(),
                    ny: "0".into(),
                    nz: "1".into(),
                    px: fmt_len(center.x),
                    py: fmt_len(center.y),
                    pz: fmt_len(center.z),
                    keep: "Top".into(),
                    error: String::new(),
                }));
            }
            1 => {
                self.dialog = Some(Dialog::Hollow(HollowDlg {
                    thickness: "2.0".into(),
                    error: String::new(),
                }));
            }
            2 => {
                self.dialog = Some(Dialog::Simplify(SimplifyDlg {
                    target_mode: false,
                    ratio: 50.0,
                    ratio_text: "50".into(),
                    target_text: (((tris as f64) * 0.5).round() as usize).max(2).to_string(),
                    error: String::new(),
                    current_tris: tris,
                }));
            }
            3 => {
                self.dialog = Some(Dialog::Emboss(EmbossDlg {
                    text: String::new(),
                    font: default_emboss_font(),
                    size: "10".into(),
                    depth: "1".into(),
                    raised: true,
                    face: "Top".into(),
                    error: String::new(),
                }));
            }
            _ => {}
        }
        let _ = name;
    }

    fn request_quit(&mut self) {
        if self.scene_has_unsaved() {
            self.dialog = Some(Dialog::SaveChanges(SaveChangesDlg {
                action: PendingFileAction::Quit,
                error: String::new(),
            }));
        } else {
            self.should_close = true;
        }
    }

    // ---- toolbar ----------------------------------------------------------

    fn toolbar(&mut self, ui: &mut Ui) {
        // UI-T3: grouped toolbar (File / Edit / View / Transform / Add), 40 px
        // bar, 30 px controls, 8 px gaps and 1 px separators. Non-wrapping at
        // the 960 px minimum width; no compass control (orientation is UI-T7).
        egui::Panel::top("toolbar")
            .exact_size(theme::TOOLBAR_H)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL_BG)
                    .inner_margin(egui::Margin::symmetric(8, 5)),
            )
            .show(ui, |ui| {
                // Bottom 1 px border.subtle.
                let line_y = ui.max_rect().bottom() - 0.5;
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    line_y,
                    Stroke::new(1.0, theme::BORDER),
                );
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                let sep = |ui: &mut Ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 20.0), Sense::empty());
                    ui.painter().rect_filled(r, 0.0, theme::BORDER);
                    ui.add_space(0.0);
                };
                ui.horizontal(|ui| {
                    // ---- File: Import, Repair, Export ----
                    let import = accessible_button(
                        ui,
                        true,
                        RichText::new("↓ Import")
                            .size(theme::BUTTON_SIZE)
                            .color(theme::TEXT_PRIMARY),
                        "Import",
                        "Import a model (Ctrl+I)",
                        "Import a model (Ctrl+I)",
                    );
                    if import.clicked() {
                        self.start_import();
                    }
                    let has_sel = !self.engine.scene.selection.is_empty();
                    let rep_text = RichText::new("Repair")
                        .size(theme::BUTTON_SIZE)
                        .strong()
                        .color(dimmed(theme::TEXT_PRIMARY, has_sel));
                    let rep = ui.add_enabled(
                        has_sel,
                        egui::Button::new(rep_text)
                            .fill(if has_sel {
                                theme::RAISED
                            } else {
                                theme::PANEL_BG
                            })
                            .stroke(Stroke::new(
                                1.0,
                                if has_sel {
                                    theme::ACCENT
                                } else {
                                    theme::BORDER
                                },
                            ))
                            .min_size(Vec2::new(0.0, theme::CONTROL_H)),
                    );
                    rep.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, has_sel, "Repair")
                    });
                    let rep = if has_sel {
                        rep.on_hover_text("Repair the selected object")
                    } else {
                        rep.on_hover_text("Select an object first.")
                    };
                    if rep.clicked() {
                        self.act_repair(None);
                    }
                    let can_export = self.engine.scene.objects.iter().any(|o| o.visible);
                    let exp = accessible_button(
                        ui,
                        can_export,
                        RichText::new("↑ Export")
                            .size(theme::BUTTON_SIZE)
                            .color(dimmed(theme::TEXT_PRIMARY, can_export)),
                        "Export",
                        "Export the scene (Ctrl+E)",
                        "Nothing to export — the scene is empty.",
                    );
                    if exp.clicked() {
                        self.open_export_dialog();
                    }
                    sep(ui);

                    // ---- Edit: icon-only Undo / Redo ----
                    let can_undo = self.engine.undo_depth() > 0;
                    let u = icon_button(
                        ui,
                        can_undo,
                        "↶",
                        "Undo",
                        "Undo (Ctrl+Z)",
                        "Nothing to undo",
                    );
                    if u.clicked() {
                        self.act_undo();
                    }
                    let can_redo = self.engine.redo_depth() > 0;
                    let r = icon_button(
                        ui,
                        can_redo,
                        "↷",
                        "Redo",
                        "Redo (Ctrl+Y)",
                        "Nothing to redo",
                    );
                    if r.clicked() {
                        self.act_redo();
                    }
                    sep(ui);

                    // ---- View: Fit view, Flat | Smooth segmented ----
                    let fit = accessible_button(
                        ui,
                        true,
                        RichText::new("▣ Fit view")
                            .size(theme::BUTTON_SIZE)
                            .color(theme::TEXT_PRIMARY),
                        "Fit view",
                        "Fit view (F6 or F)",
                        "Fit view (F6 or F)",
                    );
                    if fit.clicked() {
                        self.act_fit_view();
                    }
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let flat = segmented_button(ui, "Flat", !self.smooth_shading, 42.0);
                        if flat.on_hover_text("Flat shading").clicked() {
                            self.smooth_shading = false;
                            if let Some(r) = &mut self.renderer {
                                r.smooth = false;
                            }
                        }
                        let smooth = segmented_button(ui, "Smooth", self.smooth_shading, 52.0);
                        if smooth.on_hover_text("Smooth shading").clicked() {
                            self.smooth_shading = true;
                            if let Some(r) = &mut self.renderer {
                                r.smooth = true;
                            }
                        }
                    });
                    sep(ui);

                    // ---- Transform: persistent Move | Rotate | Scale ----
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (label, mode, tip) in [
                            ("Move", GizmoMode::Translate, "Move — M"),
                            ("Rotate", GizmoMode::Rotate, "Rotate — R"),
                            ("Scale", GizmoMode::Scale, "Scale — S"),
                        ] {
                            let selected = self.gizmo_mode == mode;
                            let b = segmented_button(ui, label, selected, 48.0);
                            if b.on_hover_text(tip).clicked() {
                                self.gizmo_mode = mode;
                            }
                        }
                    });
                    sep(ui);

                    // ---- Add: + Add ▾ 2x3 popover palette ----
                    let add = ui
                        .menu_button(
                            RichText::new("+ Add ▾")
                                .size(theme::BUTTON_SIZE)
                                .color(theme::TEXT_PRIMARY),
                            |ui| {
                                ui.set_min_width(280.0);
                                egui::Grid::new("toolbar_add_palette")
                                    .num_columns(2)
                                    .spacing([theme::ROW_GAP, theme::ROW_GAP])
                                    .show(ui, |ui| {
                                        for (i, (label, sublabel, tip, spec)) in
                                            palette_catalog().into_iter().enumerate()
                                        {
                                            let (rect, response) = ui.allocate_exact_size(
                                                Vec2::new(132.0, 60.0),
                                                Sense::click(),
                                            );
                                            let hovered = response.hovered();
                                            let p = ui.painter_at(rect);
                                            p.rect(
                                                rect,
                                                egui::CornerRadius::same(6),
                                                if hovered { theme::HOVER } else { theme::RAISED },
                                                Stroke::new(1.0, theme::BORDER),
                                                egui::StrokeKind::Inside,
                                            );
                                            let glyph_rect = egui::Rect::from_min_size(
                                                rect.min + Vec2::new(10.0, 20.0),
                                                Vec2::splat(20.0),
                                            );
                                            paint_primitive_glyph(
                                                &p,
                                                glyph_rect,
                                                i,
                                                theme::TEXT_SECONDARY,
                                            );
                                            p.text(
                                                rect.min + Vec2::new(40.0, 14.0),
                                                Align2::LEFT_TOP,
                                                label,
                                                egui::FontId::proportional(theme::BUTTON_SIZE),
                                                theme::TEXT_PRIMARY,
                                            );
                                            p.text(
                                                rect.min + Vec2::new(40.0, 36.0),
                                                Align2::LEFT_TOP,
                                                sublabel,
                                                egui::FontId::proportional(theme::SMALL_SIZE),
                                                theme::TEXT_MUTED,
                                            );
                                            response.widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::Role::Button,
                                                    true,
                                                    label,
                                                )
                                            });
                                            if response.on_hover_text(tip).clicked() {
                                                self.act_add(spec);
                                                ui.close();
                                            }
                                            if i % 2 == 1 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            },
                        )
                        .response
                        .on_hover_text(
                            "Add a primitive (Box, Cylinder, Sphere, Cone, Torus, Wedge)",
                        );
                    let _ = add;
                });
            });
    }

    // ---- objects panel ----------------------------------------------------

    fn objects_panel(&mut self, ui: &mut Ui) {
        // UI-T1: fixed 240 px in BOTH empty and populated states. The width is
        // applied before any content branch and the ScrollArea (with the empty
        // placeholder inside it) stays mounted, so the panel never auto-shrinks
        // to its content or jumps when the first object appears.
        egui::Panel::left("objects_panel")
            .exact_size(theme::PANEL_W)
            .resizable(false)
            .frame(egui::Frame::new().fill(theme::PANEL_BG))
            .show(ui, |ui| {
                ui.set_min_width(theme::PANEL_W);
                ui.set_max_width(theme::PANEL_W);
                let empty =
                    self.engine.scene.objects.is_empty() && self.engine.scene.groups.is_empty();
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.set_min_height(24.0);
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(theme::panel_title("Objects"));
                            ui.label(theme::small_muted(format!(
                                "({})",
                                self.engine.scene.objects.len()
                            )));
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if empty {
                                    ui.add_space(4.0);
                                    ui.label(theme::secondary("No objects yet."));
                                    ui.add(
                                        egui::Label::new(theme::small_muted(
                                            "Imported models and primitives appear here.",
                                        ))
                                        .wrap(),
                                    );
                                } else {
                                    let root_ids: Vec<ObjId> = {
                                        let scene = &self.engine.scene;
                                        let mut ids = Vec::new();
                                        for o in &scene.objects {
                                            if o.parent.is_none() {
                                                ids.push(o.id);
                                            }
                                        }
                                        for g in &scene.groups {
                                            if g.parent.is_none() {
                                                ids.push(g.id);
                                            }
                                        }
                                        ids
                                    };
                                    for id in root_ids {
                                        self.object_row(ui, id, 0);
                                    }
                                }
                            });
                    });
            });
    }

    fn object_row(&mut self, ui: &mut Ui, id: ObjId, depth: usize) {
        if let Some(g) = self.engine.scene.group(id).cloned() {
            let expanded = self.expanded.contains(&id);
            ui.horizontal(|ui| {
                ui.add_space(depth as f32 * 12.0);
                let arrow = if expanded { "▾" } else { "▸" };
                let lab = format!("{} {}", arrow, g.name);
                let resp = ui.selectable_label(self.engine.scene.selection.contains(&id), lab);
                let acc_name = format!(
                    "{} {}",
                    if expanded { "Collapse" } else { "Expand" },
                    g.name
                );
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, acc_name.clone())
                });
                if resp.clicked() {
                    if expanded {
                        self.expanded.remove(&id);
                    } else {
                        self.expanded.insert(id);
                    }
                }
                let mut vis = g.visible;
                let cb = ui.checkbox(&mut vis, "");
                cb.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::CheckBox,
                        true,
                        format!("Show {}", g.name),
                    )
                });
                if cb.changed() {
                    let _ = self.run_command(Command::SetVisible {
                        visible: vis,
                        targets: Some(vec![g.name.clone()]),
                    });
                }
                if self.engine.scene.selection.contains(&id) {
                    ui.label(
                        RichText::new("primary")
                            .small()
                            .color(Color32::from_rgb(240, 160, 60)),
                    );
                }
            });
            if expanded {
                let children = g.children.clone();
                for c in children {
                    self.object_row(ui, c, depth + 1);
                }
            }
            return;
        }
        let Some((obj_name, obj_visible, _obj_color)) = self
            .engine
            .scene
            .object(id)
            .map(|o| (o.name.clone(), o.visible, o.color))
        else {
            return;
        };
        let is_selected = self.engine.scene.selection.contains(&id);
        let is_primary = self.engine.scene.selection.first() == Some(&id);
        let renaming = self.rename.as_ref().is_some_and(|(rid, _)| *rid == id);
        let row_w = ui.available_width().max(120.0);
        let (row_rect, _) = ui.allocate_exact_size(Vec2::new(row_w, 28.0), Sense::hover());
        let row_hovered = ui.rect_contains_pointer(row_rect);
        let p = ui.painter_at(row_rect);
        if is_selected {
            p.rect_filled(
                row_rect,
                0.0,
                Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 41),
            );
        } else if row_hovered {
            p.rect_filled(row_rect, 0.0, theme::HOVER);
        }
        if is_selected {
            p.rect_filled(
                egui::Rect::from_min_size(row_rect.min, Vec2::new(3.0, row_rect.height())),
                0.0,
                theme::ACCENT,
            );
        }
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.add_space(depth as f32 * 12.0 + 12.0);
        if renaming {
            let buf = &mut self.rename.as_mut().unwrap().1;
            let resp = child.add(egui::TextEdit::singleline(buf).desired_width(100.0));
            let acc = format!("Rename {}", obj_name);
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::TextInput, true, acc.clone())
            });
            if resp.lost_focus() || child.input(|i| i.key_pressed(Key::Enter)) {
                let new_name = self.rename.take().unwrap().1;
                if !child.input(|i| i.key_pressed(Key::Escape))
                    && self
                        .run_command(Command::Rename {
                            target: Some(obj_name.clone()),
                            name: new_name,
                        })
                        .is_ok()
                {
                    self.dirty = true;
                }
            } else if child.input(|i| i.key_pressed(Key::Escape)) {
                self.rename = None;
            }
            return;
        }
        let rich = if is_selected || is_primary {
            RichText::new(&obj_name)
                .size(theme::BODY_SIZE)
                .strong()
                .color(theme::TEXT_PRIMARY)
        } else if obj_visible {
            RichText::new(&obj_name)
                .size(theme::BODY_SIZE)
                .color(theme::TEXT_PRIMARY)
        } else {
            RichText::new(&obj_name)
                .size(theme::BODY_SIZE)
                .color(theme::TEXT_MUTED)
        };
        let resp = child
            .add(
                egui::Label::new(rich)
                    .sense(Sense::click())
                    .selectable(false),
            )
            .on_hover_text(
                "Click to select. Ctrl+click to add/remove. The first selected object is the primary (Subtract cuts from it).",
            );
        if resp.clicked() {
            let mods = child.input(|i| i.modifiers);
            self.click_select_object(id, mods.ctrl || mods.command || mods.shift);
        }
        if resp.double_clicked() {
            self.rename = Some((id, obj_name.clone()));
        }
        if is_primary {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(240, 165, 60, 31))
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(240, 165, 60, 128),
                ))
                .corner_radius(egui::CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(3, 1))
                .show(&mut child, |ui| {
                    ui.label(
                        RichText::new("primary")
                            .size(10.5)
                            .strong()
                            .color(theme::WARNING),
                    );
                });
        }
        let remain = (child.available_width() - 22.0).max(0.0);
        child.add_space(remain);
        let mut vis = obj_visible;
        let cb = child.checkbox(&mut vis, "");
        cb.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::CheckBox, true, format!("Show {}", obj_name))
        });
        if cb.changed() {
            let _ = self.run_command(Command::SetVisible {
                visible: vis,
                targets: Some(vec![obj_name.clone()]),
            });
        }
    }

    fn click_select_object(&mut self, id: ObjId, additive: bool) {
        if self.engine.scene.object(id).is_none() && self.engine.scene.group(id).is_none() {
            return;
        }
        let mut sel: Vec<ObjId> = self.engine.scene.selection.clone();
        if additive {
            if let Some(pos) = sel.iter().position(|&x| x == id) {
                sel.remove(pos);
            } else {
                sel.push(id);
            }
        } else {
            sel = vec![id];
        }
        let names: Vec<String> = sel
            .iter()
            .filter_map(|&i| {
                self.engine
                    .scene
                    .object(i)
                    .map(|o| o.name.clone())
                    .or_else(|| self.engine.scene.group(i).map(|g| g.name.clone()))
            })
            .collect();
        if names.is_empty() {
            let _ = self.run_command(Command::Select {
                targets: SelectSpec::Clear,
            });
        } else {
            let _ = self.run_command(Command::Select {
                targets: SelectSpec::List(names),
            });
        }
        if sel.len() >= 2 {
            self.status_keep_paths = false;
            self.status
                .push_str(&format!(" Subtract: {}.", self.subtract_hint()));
        }
        self.color_for = None;
        self.color_error.clear();
        self.tf_owner = None;
    }

    fn subtract_hint(&self) -> String {
        let names = self.selected_solid_names();
        if names.len() < 2 {
            return String::new();
        }
        if names.len() == 2 {
            format!("\"{}\" − \"{}\"", names[0], names[1])
        } else {
            let rest: Vec<String> = names[1..].iter().map(|n| format!("\"{n}\"")).collect();
            format!("\"{}\" − ({})", names[0], rest.join(" + "))
        }
    }

    // ---- properties panel -------------------------------------------------

    fn properties_panel(&mut self, ui: &mut Ui) {
        egui::Panel::right("properties_panel")
            .exact_size(280.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(theme::PANEL_BG))
            .show(ui, |ui| {
                ui.set_min_width(280.0);
                ui.set_max_width(280.0);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 12))
                    .show(ui, |ui| {
                        ui.label(theme::panel_title("Properties"));
                        ui.add_space(6.0);
                        self.ensure_ui_cache();
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                let Some(sel) =
                                    self.ui_cache.as_ref().and_then(|c| c.selection.clone())
                                else {
                                    self.properties_empty_state(ui);
                                    return;
                                };
                                let primary_id = sel.primary_id;
                                let primary_name = sel.primary_name.clone();
                                let primary_color = sel.primary_color;
                                let primary_center = sel.center;

                                // ---- Object ----
                                let mut open = self.prop_open[0];
                                collapsible_header(ui, "Object", &mut open);
                                self.prop_open[0] = open;
                                if open {
                                    if sel.count == 1 {
                                        ui.label(theme::body("Selected: 1 object"));
                                    } else {
                                        ui.label(theme::body(format!(
                                            "Selected: {} objects",
                                            sel.count
                                        )));
                                        ui.label(theme::body(format!(
                                            "Primary: {primary_name}"
                                        )));
                                    }
                                    egui::Grid::new("prop_object_grid")
                                        .num_columns(2)
                                        .spacing([8.0, 4.0])
                                        .show(ui, |ui| {
                                            for (label, value) in [
                                                ("Name", primary_name.clone()),
                                                ("Bounding box", sel.bbox_txt.clone()),
                                                ("Volume", sel.vol_txt.clone()),
                                                ("Triangles", sel.tris_txt.clone()),
                                            ] {
                                                ui.add_sized(
                                                    [96.0, 22.0],
                                                    egui::Label::new(
                                                        RichText::new(label)
                                                            .size(12.0)
                                                            .color(theme::TEXT_SECONDARY),
                                                    )
                                                    .selectable(false),
                                                );
                                                ui.add_sized(
                                                    [140.0, 22.0],
                                                    egui::Label::new(
                                                        RichText::new(&value)
                                                            .size(12.5)
                                                            .monospace()
                                                            .color(theme::TEXT_PRIMARY),
                                                    )
                                                    .truncate()
                                                    .selectable(false),
                                                )
                                                .on_hover_text(value.clone());
                                                ui.end_row();
                                            }
                                        });
                                    if sel.count > 1 {
                                        ui.label(theme::body(format!("{} objects", sel.count)));
                                    }
                                }

                                // ---- Transform ----
                                let mut open = self.prop_open[1];
                                collapsible_header(ui, "Transform", &mut open);
                                self.prop_open[1] = open;
                                if open {
                                    if self.tf_owner.is_none() || self.tf_stale {
                                        self.refresh_tf_fields_from_cache();
                                        self.tf_stale = false;
                                    }
                                    let tf_error = self.tf_error.clone();
                                    let mut apply_tf: Option<usize> = None;
                                    let mut focus_next: Option<egui::Id> = None;
                                    let mut scale_link = self.scale_link;
                                    for group in 0..3 {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(
                                                    ["Position", "Rotation", "Scale"][group],
                                                )
                                                .size(12.0)
                                                .strong()
                                                .color(theme::TEXT_SECONDARY),
                                            );
                                            match group {
                                                0 => {
                                                    ui.label(theme::small_muted("mm"));
                                                }
                                                1 => {
                                                    ui.label(theme::small_muted("°"));
                                                }
                                                _ => {
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.visuals_mut().widgets.inactive.bg_stroke =
                                                                Stroke::new(1.0, theme::BORDER_STRONG);
                                                            ui.checkbox(
                                                                &mut scale_link,
                                                                "Lock proportions",
                                                            )
                                                            .on_hover_text(
                                                                "When on, editing any scale axis scales all three proportionally (ratios preserved) and the scale gizmo shows only the centre handle.",
                                                            );
                                                        },
                                                    );
                                                }
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            for ax in 0..3 {
                                                let i = group * 3 + ax;
                                                let (chip, _) = ui.allocate_exact_size(
                                                    Vec2::new(14.0, 28.0),
                                                    Sense::empty(),
                                                );
                                                let p = ui.painter_at(chip);
                                                p.rect_filled(
                                                    chip,
                                                    egui::CornerRadius::same(3),
                                                    theme::RAISED,
                                                );
                                                p.text(
                                                    chip.center(),
                                                    Align2::CENTER_CENTER,
                                                    ["X", "Y", "Z"][ax],
                                                    egui::FontId::proportional(11.0),
                                                    [theme::AXIS_X, theme::AXIS_Y, theme::AXIS_Z]
                                                        [ax],
                                                );
                                                let id = ui.make_persistent_id(("prop_tf", i));
                                                let is_err = tf_error
                                                    .as_ref()
                                                    .is_some_and(|(ei, _)| *ei == i);
                                                let resp = ui
                                                    .scope(|ui| {
                                                        if is_err {
                                                            ui.visuals_mut().selection.stroke =
                                                                Stroke::new(1.5, theme::ERROR);
                                                            ui.visuals_mut().widgets.active.bg_stroke =
                                                                Stroke::new(1.5, theme::ERROR);
                                                        }
                                                        ui.add_sized(
                                                            Vec2::new(68.0, 28.0),
                                                            egui::TextEdit::singleline(
                                                                &mut self.tf_fields[i],
                                                            )
                                                            .id(id)
                                                            .font(egui::TextStyle::Monospace)
                                                            .align(egui::Align2::RIGHT_CENTER),
                                                        )
                                                    })
                                                    .inner;
                                                let lbl = PROP_TF_LABELS[i];
                                                resp.widget_info(|| {
                                                    egui::WidgetInfo::labeled(
                                                        egui::Role::TextInput,
                                                        true,
                                                        lbl,
                                                    )
                                                });
                                                if is_err {
                                                    ui.painter().rect_stroke(
                                                        resp.rect.expand(1.0),
                                                        egui::CornerRadius::same(4),
                                                        Stroke::new(1.5, theme::ERROR),
                                                        egui::StrokeKind::Outside,
                                                    );
                                                    if resp.changed() {
                                                        self.tf_dirty_since_error = true;
                                                    }
                                                    if self.tf_focus == Some(i) {
                                                        focus_next = Some(resp.id);
                                                        resp.scroll_to_me(Some(egui::Align::Center));
                                                    }
                                                }
                                                if resp.lost_focus() {
                                                    apply_tf = Some(i);
                                                }
                                            }
                                        });
                                        if let Some((i, msg)) =
                                            tf_error.as_ref().filter(|(ei, _)| ei / 3 == group)
                                        {
                                            let err = ui.label(
                                                RichText::new(msg)
                                                    .size(12.0)
                                                    .color(theme::ERROR),
                                            );
                                            if self.tf_focus == Some(*i) {
                                                err.scroll_to_me(Some(egui::Align::Center));
                                            }
                                        }
                                    }
                                    if let Some(id) = focus_next {
                                        ui.ctx()
                                            .memory_mut(|m| m.request_focus(id));
                                        self.tf_focus = None;
                                    }
                                    if self.scale_link != scale_link {
                                        self.scale_link = scale_link;
                                    }
                                    if let Some(i) = apply_tf {
                                        self.apply_tf_field(i, &primary_name, &primary_center);
                                    }
                                }

                                // ---- Snapping (collapsed by default) ----
                                let mut open = self.prop_open[2];
                                collapsible_header(ui, "Snapping", &mut open);
                                self.prop_open[2] = open;
                                if open {
                                    ui.horizontal(|ui| {
                                        let l = ui.label(theme::small_muted("Snap mode"));
                                        egui::ComboBox::from_id_salt("snap_mode")
                                            .selected_text(match self.snap_mode {
                                                SnapChoice::Grid => "Grid",
                                                SnapChoice::Vertex => "Vertex",
                                                SnapChoice::Centre => "Centre",
                                            })
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(
                                                    &mut self.snap_mode,
                                                    SnapChoice::Grid,
                                                    "Grid",
                                                );
                                                ui.selectable_value(
                                                    &mut self.snap_mode,
                                                    SnapChoice::Vertex,
                                                    "Vertex",
                                                );
                                                ui.selectable_value(
                                                    &mut self.snap_mode,
                                                    SnapChoice::Centre,
                                                    "Centre",
                                                );
                                            })
                                            .response
                                            .labelled_by(l.id);
                                    });
                                    ui.horizontal(|ui| {
                                        let l = ui.label(theme::small_muted("Snap step (mm)"));
                                        let r = ui.add(
                                            egui::TextEdit::singleline(&mut self.snap_step)
                                                .desired_width(70.0),
                                        );
                                        r.labelled_by(l.id);
                                    });
                                    ui.horizontal(|ui| {
                                        let l = ui.label(theme::small_muted("Snap to object"));
                                        let r = ui.add(
                                            egui::TextEdit::singleline(&mut self.snap_to)
                                                .desired_width(120.0),
                                        );
                                        r.labelled_by(l.id);
                                    });
                                    let btn = ui.add(
                                        egui::Button::new(
                                            RichText::new("Snap now")
                                                .size(theme::BUTTON_SIZE)
                                                .color(theme::TEXT_PRIMARY),
                                        )
                                        .min_size(Vec2::new(0.0, 30.0)),
                                    );
                                    if btn.clicked() {
                                        self.act_snap_now();
                                    }
                                    if !self.snap_error.is_empty() {
                                        ui.label(
                                            RichText::new(&self.snap_error)
                                                .size(theme::SMALL_SIZE)
                                                .color(theme::ERROR),
                                        );
                                    }
                                }

                                // ---- Colour ----
                                let mut open = self.prop_open[3];
                                collapsible_header(ui, "Colour", &mut open);
                                self.prop_open[3] = open;
                                if open {
                                    let current_hex = self
                                        .color_for
                                        .as_ref()
                                        .filter(|(id, _)| *id == primary_id)
                                        .map(|(_, h)| h.clone())
                                        .unwrap_or_else(|| {
                                            primary_color
                                                .map(|c| c.to_hex())
                                                .unwrap_or_else(|| "#B8C2D4".to_string())
                                        });
                                    let mut apply_color = false;
                                    ui.horizontal(|ui| {
                                        let rgb = Rgb::parse_hex(&current_hex)
                                            .unwrap_or(Rgb([184, 194, 212]));
                                        let (rect, sw_resp) = ui.allocate_exact_size(
                                            Vec2::new(28.0, 28.0),
                                            Sense::click(),
                                        );
                                        ui.painter().rect_filled(
                                            rect,
                                            4.0,
                                            Color32::from_rgb(rgb.0[0], rgb.0[1], rgb.0[2]),
                                        );
                                        ui.painter().rect_stroke(
                                            rect,
                                            4.0,
                                            Stroke::new(1.0, theme::BORDER),
                                            egui::StrokeKind::Inside,
                                        );
                                        sw_resp.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::Role::Button,
                                                true,
                                                "Colour swatch",
                                            )
                                        });
                                        let sw_resp = sw_resp.on_hover_text("Choose a colour");
                                        if sw_resp.clicked() {
                                            self.show_color_popup = !self.show_color_popup;
                                            self.color_for =
                                                Some((primary_id, current_hex.clone()));
                                        }
                                        let l = ui.label(theme::small_muted("Hex colour"));
                                        if self.color_for.as_ref().map(|(id, _)| *id)
                                            != Some(primary_id)
                                        {
                                            self.color_hex = current_hex.clone();
                                            self.color_for =
                                                Some((primary_id, primary_name.clone()));
                                        }
                                        let id = ui.make_persistent_id("prop_hex_field");
                                        let r = ui.add_sized(
                                            Vec2::new(96.0, 28.0),
                                            egui::TextEdit::singleline(&mut self.color_hex)
                                                .id(id)
                                                .font(egui::TextStyle::Monospace),
                                        );
                                        let r = r.labelled_by(l.id);
                                        if !self.color_error.is_empty() {
                                            ui.painter().rect_stroke(
                                                r.rect.expand(1.0),
                                                egui::CornerRadius::same(4),
                                                Stroke::new(1.5, theme::ERROR),
                                                egui::StrokeKind::Inside,
                                            );
                                            if self.color_focus {
                                                ui.ctx().memory_mut(|m| m.request_focus(id));
                                                self.color_focus = false;
                                            }
                                        }
                                        if r.lost_focus()
                                            && ui.input(|i| i.key_pressed(Key::Enter))
                                        {
                                            apply_color = true;
                                        }
                                    });
                                    if apply_color {
                                        self.apply_color_hex(&primary_name);
                                    }
                                    if self.show_color_popup {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            for hex in [
                                                "#C0392B", "#2E86DE", "#27AE60", "#F39C12",
                                                "#8E44AD", "#7F8C8D",
                                            ] {
                                                let rgb = Rgb::parse_hex(hex).unwrap();
                                                let (rect, resp) = ui.allocate_exact_size(
                                                    Vec2::new(28.0, 28.0),
                                                    Sense::click(),
                                                );
                                                ui.painter().rect_filled(
                                                    rect,
                                                    4.0,
                                                    Color32::from_rgb(
                                                        rgb.0[0], rgb.0[1], rgb.0[2],
                                                    ),
                                                );
                                                let selected = current_hex
                                                    .eq_ignore_ascii_case(hex);
                                                if selected {
                                                    ui.painter().rect_stroke(
                                                        rect.expand(1.0),
                                                        4.0,
                                                        Stroke::new(2.0, theme::ACCENT),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                } else if resp.hovered() {
                                                    ui.painter().rect_stroke(
                                                        rect,
                                                        4.0,
                                                        Stroke::new(1.0, theme::TEXT_PRIMARY),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                }
                                                resp.widget_info(|| {
                                                    egui::WidgetInfo::labeled(
                                                        egui::Role::Button,
                                                        true,
                                                        format!("Colour {hex}"),
                                                    )
                                                });
                                                if resp.clicked() {
                                                    self.color_hex = hex.to_string();
                                                    self.apply_color_hex(&primary_name);
                                                    self.show_color_popup = false;
                                                }
                                            }
                                        });
                                    }
                                    if !self.color_error.is_empty() {
                                        ui.label(
                                            RichText::new(&self.color_error)
                                                .size(theme::SMALL_SIZE)
                                                .color(theme::ERROR),
                                        );
                                    }
                                }
                            });
                    });
            });
    }

    fn properties_empty_state(&self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(24.0);
            ui.add(
                egui::Label::new(RichText::new("⬚").size(24.0).color(theme::TEXT_MUTED))
                    .selectable(false),
            );
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new("Nothing selected")
                        .size(theme::BODY_SIZE)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                )
                .selectable(false),
            );
            ui.add_space(2.0);
            ui.allocate_ui_with_layout(
                Vec2::new(180.0, 0.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.set_width(180.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Select an object in the viewport or list to edit its properties.",
                            )
                            .size(12.5)
                            .color(theme::TEXT_SECONDARY),
                        )
                        .wrap()
                        .selectable(false),
                    );
                },
            );
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new("M Move · R Rotate · S Scale · Ctrl+D Duplicate")
                        .size(theme::SMALL_SIZE)
                        .color(theme::TEXT_MUTED),
                )
                .selectable(false),
            );
        });
    }

    fn apply_tf_field(&mut self, i: usize, name: &str, current_center: &Vec3) {
        // After an invalid commit we revert the field text and re-focus it.
        // That synthetic focus churn can raise one more lost_focus on the next
        // frame; ignore it until the user actually edits the field again so
        // the inline error stays latched instead of clearing itself.
        if self.tf_error.as_ref().is_some_and(|(ei, _)| *ei == i) && !self.tf_dirty_since_error {
            return;
        }
        self.tf_dirty_since_error = false;
        let label = PROP_TF_LABELS[i];
        let Some(val) = parse_f64(&self.tf_fields[i]).filter(|v| v.is_finite()) else {
            let msg = if i >= 6 {
                "Scale factors must be positive numbers.".to_string()
            } else {
                format!("{label} must be a number.")
            };
            self.set_status(msg.clone(), true);
            self.tf_error = Some((i, msg));
            self.tf_dirty_since_error = false;
            self.tf_focus = Some(i);
            self.refresh_tf_fields();
            return;
        };
        self.tf_error = None;
        self.tf_dirty_since_error = false;
        match i {
            0..=2 => {
                let mut delta = [0.0f64; 3];
                delta[i] = val - current_center.to_array()[i];
                if delta[i].abs() > 1e-12 {
                    let _ = self.run_command(Command::Move {
                        by_mm: Vec3::new(delta[0], delta[1], delta[2]),
                        targets: Some(vec![name.to_string()]),
                    });
                }
            }
            3..=5 => {
                let axis_idx = i - 3;
                let delta = val - self.tf_rotation[axis_idx];
                if delta.abs() > 1e-12 {
                    let axis = match axis_idx {
                        0 => Vec3::new(1.0, 0.0, 0.0),
                        1 => Vec3::new(0.0, 1.0, 0.0),
                        _ => Vec3::new(0.0, 0.0, 1.0),
                    };
                    let label = ["x", "y", "z"][axis_idx].to_string();
                    if self
                        .run_command(Command::Rotate {
                            rotation: RotateSpec::Axis {
                                axis,
                                label: Some(label),
                            },
                            degrees: delta,
                            targets: Some(vec![name.to_string()]),
                        })
                        .is_ok()
                    {
                        self.tf_rotation[axis_idx] = val;
                    }
                }
            }
            6..=8 => {
                let idx = i - 6;
                let current = self
                    .engine
                    .scene
                    .objects
                    .iter()
                    .find(|o| o.name == name)
                    .map(object_scale_factors)
                    .unwrap_or([1.0; 3]);
                match scale_field_apply(current, idx, val, self.scale_link) {
                    Err(msg) => {
                        let msg = msg.to_string();
                        self.set_status(msg.clone(), true);
                        self.tf_error = Some((i, msg));
                        self.tf_dirty_since_error = false;
                        self.tf_focus = Some(i);
                    }
                    Ok((f, _result)) => {
                        if f.iter().any(|x| (x - 1.0).abs() > 1e-9) {
                            let actors = self.selected_solid_names();
                            if self
                                .run_command(Command::Scale {
                                    factors: f,
                                    targets: Some(vec![name.to_string()]),
                                })
                                .is_ok()
                            {
                                if self.scale_link {
                                    self.set_status(
                                        format!(
                                            "Scaled \"{name}\" (uniform) — factor {:.2}.",
                                            f[idx]
                                        ),
                                        false,
                                    );
                                } else if actors.len() == 1
                                    && let Some(line) = subset_scale_status(&actors[0], &f, f[idx])
                                {
                                    self.set_status(line, false);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        self.refresh_tf_fields();
    }

    fn apply_color_hex(&mut self, name: &str) {
        let txt = self.color_hex.trim().to_string();
        match Rgb::parse_hex(&txt) {
            Some(rgb) => {
                self.color_error.clear();
                if self
                    .run_command(Command::SetColor {
                        color: rgb,
                        targets: Some(vec![name.to_string()]),
                    })
                    .is_ok()
                    && let Some((_, n)) = &mut self.color_for
                {
                    *n = txt.to_uppercase();
                }
            }
            None => {
                self.color_error = "Colour must be a hex value like #C0392B.".to_string();
                self.color_focus = true;
                // revert to the object's current colour
                let cur = self
                    .engine
                    .scene
                    .objects
                    .iter()
                    .find(|o| o.name == name)
                    .and_then(|o| o.color)
                    .map(|c| c.to_hex())
                    .unwrap_or_else(|| "#B8C2D4".into());
                self.color_hex = cur;
            }
        }
    }

    // ---- status bar -------------------------------------------------------

    fn status_bar(&mut self, ui: &mut Ui) {
        self.ensure_ui_cache();
        let level = self.status_level();
        let busy = self.busy.is_some();
        egui::Panel::bottom("status_bar")
            .exact_size(theme::STATUS_H)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL_BG)
                    .inner_margin(egui::Margin::symmetric(8, 0)),
            )
            .show(ui, |ui| {
                // Top 1 px border.subtle.
                let top = ui.max_rect().top();
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    top + 0.5,
                    Stroke::new(1.0, theme::BORDER),
                );
                ui.set_min_height(theme::STATUS_H - 1.0);
                let total_w = ui.available_width().max(240.0);
                let center_w = 220.0f32;
                let right_w = 270.0f32;
                let seps = 2.0 * (16.0 + 1.0); // 1 px rule + 8 px each side
                let left_w = (total_w - center_w - right_w - seps).max(220.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    // ---- left: status dot + message / pill ----
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, theme::STATUS_H - 1.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(left_w);
                            ui.set_max_width(left_w);
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let dot_col = match level {
                                StatusLevel::Error => theme::ERROR,
                                StatusLevel::Warning => theme::WARNING,
                                StatusLevel::Success => theme::SUCCESS,
                                StatusLevel::Info => theme::TEXT_MUTED,
                            };
                            let (dr, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::empty());
                            ui.painter().circle_filled(dr.center(), 4.0, dot_col);
                            let display = status_visible_text(&self.status, self.status_keep_paths);
                            let full = self.status.clone();
                            let text = if busy {
                                theme::secondary(&display)
                            } else if level == StatusLevel::Error {
                                RichText::new(&display)
                                    .size(theme::BODY_SIZE)
                                    .color(Color32::from_rgb(0xff, 0xd7, 0xd2))
                            } else {
                                RichText::new(&display)
                                    .size(theme::BODY_SIZE)
                                    .color(theme::TEXT_PRIMARY)
                            };
                            match (busy, level) {
                                (false, StatusLevel::Error) => {
                                    egui::Frame::new()
                                        .fill(theme::ERROR_BG)
                                        .stroke(Stroke::new(
                                            1.0,
                                            Color32::from_rgba_unmultiplied(0xff, 0x6b, 0x5a, 115),
                                        ))
                                        .corner_radius(egui::CornerRadius::same(4))
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            ui.set_max_width((left_w - 32.0).max(40.0));
                                            status_message_label(ui, text, &full);
                                        });
                                }
                                (false, StatusLevel::Warning) => {
                                    egui::Frame::new()
                                        .fill(theme::WARNING_BG)
                                        .stroke(Stroke::new(
                                            1.0,
                                            Color32::from_rgba_unmultiplied(0xf0, 0xb2, 0x4a, 115),
                                        ))
                                        .corner_radius(egui::CornerRadius::same(4))
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .show(ui, |ui| {
                                            ui.set_max_width((left_w - 32.0).max(40.0));
                                            status_message_label(ui, text, &full);
                                        });
                                }
                                _ => {
                                    status_message_label(ui, text, &full);
                                }
                            }
                        },
                    );
                    // separator rule 16 px tall, 8 px each side
                    ui.add_space(8.0);
                    let (sr, _) = ui.allocate_exact_size(Vec2::new(1.0, 16.0), Sense::empty());
                    ui.painter().rect_filled(sr, 0.0, theme::BORDER);
                    ui.add_space(8.0);
                    // ---- centre: repair summary (fixed 220 px) ----
                    ui.allocate_ui_with_layout(
                        Vec2::new(center_w, theme::STATUS_H - 1.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(center_w);
                            ui.set_max_width(center_w);
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let rep = self.repair_summary();
                            let watertight = rep.contains("watertight")
                                && !rep.contains("not cleanly")
                                && !rep.contains("issue");
                            let (glyph, gcol) = if rep.contains("none selected") {
                                ("○", theme::TEXT_MUTED)
                            } else if watertight {
                                ("✓", theme::SUCCESS)
                            } else {
                                ("!", theme::WARNING)
                            };
                            let icon = ui.add(
                                egui::Label::new(RichText::new(glyph).size(14.0).color(gcol))
                                    .selectable(false),
                            );
                            icon.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Label, true, "Repair summary")
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&rep).size(12.5).color(theme::TEXT_SECONDARY),
                                )
                                .truncate()
                                .selectable(false),
                            )
                            .on_hover_text(rep.clone());
                        },
                    );
                    ui.add_space(8.0);
                    let (sr2, _) = ui.allocate_exact_size(Vec2::new(1.0, 16.0), Sense::empty());
                    ui.painter().rect_filled(sr2, 0.0, theme::BORDER);
                    ui.add_space(8.0);
                    // ---- right: diagnostics (fixed 270 px, right aligned) ----
                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, theme::STATUS_H - 1.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(right_w);
                            ui.set_max_width(right_w);
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let diag = self.diagnostics();
                            let adapter =
                                format!("{} ({})", self.adapter_name, self.adapter_backend);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&diag)
                                        .size(12.0)
                                        .monospace()
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .selectable(false),
                            )
                            .on_hover_text(format!("Renderer: {adapter}"));
                            let icon = ui.add(
                                egui::Label::new(
                                    RichText::new("▤").size(14.0).color(theme::TEXT_MUTED),
                                )
                                .selectable(false),
                            );
                            icon.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Label, true, "Diagnostics")
                            });
                        },
                    );
                });
            });
    }

    // ---- central viewport -------------------------------------------------

    fn central_viewport(&mut self, ui: &mut Ui) {
        self.ensure_ui_cache();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::VIEWPORT_BG)
                    .inner_margin(0.0),
            )
            .show(ui, |ui| {
                // Non-modal repair offer banner at the top of the viewport.
                if let Some(names) = self.repair_offer.clone() {
                    if names.is_empty() {
                        self.repair_offer = None;
                    } else {
                        egui::Frame::new()
                            .fill(Color32::from_rgb(70, 52, 22))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(200, 150, 60)))
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                let busy = self.busy.is_some();
                                ui.horizontal_wrapped(|ui| {
                                let text = if names.len() == 1 {
                                    "Not watertight — repair it now?".to_string()
                                } else {
                                    format!(
                                        "{} imported models are not watertight — repair them now?",
                                        names.len()
                                    )
                                };
                                ui.label(text);
                                let btn = if names.len() == 1 {
                                    "Repair now"
                                } else {
                                    "Repair all"
                                };
                                if ui.add_enabled(!busy, egui::Button::new(btn)).clicked() {
                                    self.import_repair_offer();
                                }
                                if ui.button("Skip").clicked() {
                                    self.repair_offer = None;
                                }
                            });
                            });
                    }
                }
                let avail = ui.available_size();
                let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Canvas, true, "Viewport")
                });
                self.viewport_rect = Some(rect);
                // Render offscreen with wgpu when attached (real window), else paint
                // headless fallback for kittest.
                let ppp = ui.ctx().pixels_per_point();
                let size_px = [
                    (rect.width() * ppp).round().max(1.0) as u32,
                    (rect.height() * ppp).round().max(1.0) as u32,
                ];
                self.render_target = size_px;
                let cam = self.camera.clone();
                let mut rendered = false;
                let mut submit_ms = 0.0;
                if let Some(r) = &mut self.renderer {
                    let t_submit = Instant::now();
                    let tex = r.render(
                        &self.engine.scene,
                        &cam,
                        size_px,
                        self.smooth_shading,
                        self.scene_version,
                    );
                    submit_ms = t_submit.elapsed().as_secs_f64() * 1000.0;
                    if let Some(tex) = tex {
                        ui.painter().image(
                            tex,
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        rendered = true;
                    }
                }
                self.current_submit_ms = submit_ms;
                self.last_render_ok = rendered;
                if !rendered {
                    self.paint_headless_viewport(ui, rect, &cam);
                }
                self.viewport_overlays(ui, rect, &cam);
                // SHELL-1: no hover tooltip on the viewport (it covered the
                // toolbar). The navigation hint is the UI-T7 bottom-centre line.
                self.viewport_interaction(ui, &response, rect, &cam);
                if !self.smooth_shading {
                    // default flat shading: wgpu path uses smooth_shading=false; label works
                }
            });
    }

    fn paint_headless_viewport(&self, ui: &Ui, rect: egui::Rect, cam: &Camera) {
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, theme::VIEWPORT_BG);
        // projected grid/bed/axes at z=0 (UI-T7 palette)
        let proj = |pt: [f32; 3]| cam.project(rect, pt);
        let bed = [
            [-100.0, -100.0, 0.0],
            [100.0, -100.0, 0.0],
            [100.0, 100.0, 0.0],
            [-100.0, 100.0, 0.0],
        ];
        let bed_pts: Vec<Pos2> = bed.iter().filter_map(|&q| proj(q)).collect();
        if bed_pts.len() == 4 {
            p.add(egui::Shape::convex_polygon(
                bed_pts.clone(),
                Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 10),
                Stroke::NONE,
            ));
            for i in 0..4 {
                p.line_segment(
                    [bed_pts[i], bed_pts[(i + 1) % 4]],
                    Stroke::new(1.5, Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 102)),
                );
            }
        }
        let mut v = -100.0;
        let mut n = -10i32;
        while v <= 100.0 + 0.01 {
            let alpha = if n % 5 == 0 { 56 } else { 31 };
            let col = Color32::from_rgba_unmultiplied(0x9f, 0xb3, 0xc8, alpha);
            if let (Some(a), Some(b)) = (proj([v, -100.0, 0.0]), proj([v, 100.0, 0.0])) {
                p.line_segment([a, b], Stroke::new(1.0, col));
            }
            if let (Some(a), Some(b)) = (
                proj([-100.0, v, 0.0]),
                Some(proj([100.0, v, 0.0])).flatten(),
            ) {
                p.line_segment([a, b], Stroke::new(1.0, col));
            }
            v += 10.0;
            n += 1;
        }
        let axis_alpha = 140;
        for (a, b, col) in [
            (
                [0.0, 0.0, 0.0],
                [30.0, 0.0, 0.0],
                Color32::from_rgba_unmultiplied(0xe5, 0x53, 0x4b, axis_alpha),
            ),
            (
                [0.0, 0.0, 0.0],
                [0.0, 30.0, 0.0],
                Color32::from_rgba_unmultiplied(0x57, 0xb8, 0x5c, axis_alpha),
            ),
            (
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 30.0],
                Color32::from_rgba_unmultiplied(0x4a, 0x8f, 0xe7, axis_alpha),
            ),
        ] {
            if let (Some(a), Some(b)) = (proj(a), proj(b)) {
                p.line_segment([a, b], Stroke::new(1.5, col));
            }
        }
        // objects: draw edges (wireframe) colored; selected highlighted.
        // Uses the per-change UI cache so large meshes are never touched per frame.
        let empty = Vec::new();
        let cached = self.ui_cache.as_ref().map(|c| &c.objects).unwrap_or(&empty);
        for co in cached {
            if !co.visible {
                continue;
            }
            if co.small_mesh.is_none() && co.bbox.is_empty() {
                continue;
            }
            let col = co
                .color
                .map(|c| Color32::from_rgb(c.0[0], c.0[1], c.0[2]))
                .unwrap_or(Color32::from_rgb(170, 185, 205));
            if let Some(wm) = &co.small_mesh {
                for t in &wm.tris {
                    let pts: Vec<Pos2> = t
                        .iter()
                        .filter_map(|&i| {
                            let q = wm.positions[i as usize];
                            proj([q.x as f32, q.y as f32, q.z as f32])
                        })
                        .collect();
                    if pts.len() == 3 {
                        p.add(egui::Shape::convex_polygon(
                            pts.clone(),
                            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 90),
                            Stroke::new(0.6, col),
                        ));
                    }
                }
            } else {
                // large mesh: bbox outline
                let bb = co.bbox;
                let corners = [
                    [bb.min.x, bb.min.y, bb.min.z],
                    [bb.max.x, bb.min.y, bb.min.z],
                    [bb.max.x, bb.max.y, bb.min.z],
                    [bb.min.x, bb.max.y, bb.min.z],
                    [bb.min.x, bb.min.y, bb.max.z],
                    [bb.max.x, bb.min.y, bb.max.z],
                    [bb.max.x, bb.max.y, bb.max.z],
                    [bb.min.x, bb.max.y, bb.max.z],
                ]
                .map(|c| c.map(|x| x as f32));
                let edges = [
                    (0, 1),
                    (1, 2),
                    (2, 3),
                    (3, 0),
                    (4, 5),
                    (5, 6),
                    (6, 7),
                    (7, 4),
                    (0, 4),
                    (1, 5),
                    (2, 6),
                    (3, 7),
                ];
                for (a, b) in edges {
                    if let (Some(pa), Some(pb)) = (proj(corners[a]), proj(corners[b])) {
                        p.line_segment([pa, pb], Stroke::new(1.5, col));
                    }
                }
            }
        }
    }

    fn paint_selection_outlines(&self, ui: &mut Ui, rect: egui::Rect, cam: &Camera) {
        let Some(cache) = &self.ui_cache else { return };
        let p = ui.painter_at(rect);
        for co in &cache.objects {
            if !co.visible {
                continue;
            }
            let selected = self.engine.scene.selection.contains(&co.id);
            let hovered = self.hover_object == Some(co.id) && !selected;
            if !selected && !hovered {
                continue;
            }
            let mut pts: Vec<Pos2> = Vec::new();
            if let Some(wm) = &co.small_mesh {
                for q in &wm.positions {
                    if let Some(q) = cam.project(rect, [q.x as f32, q.y as f32, q.z as f32]) {
                        pts.push(q);
                    }
                }
            } else if !co.bbox.is_empty() {
                let bb = co.bbox;
                for x in [bb.min.x, bb.max.x] {
                    for y in [bb.min.y, bb.max.y] {
                        for z in [bb.min.z, bb.max.z] {
                            if let Some(q) = cam.project(rect, [x as f32, y as f32, z as f32]) {
                                pts.push(q);
                            }
                        }
                    }
                }
            }
            let hull = convex_hull_2d(pts);
            if hull.len() < 3 {
                continue;
            }
            let mut line = hull.clone();
            line.push(hull[0]);
            if selected {
                p.add(egui::Shape::line(
                    line.clone(),
                    Stroke::new(4.5, Color32::from_rgba_unmultiplied(12, 15, 20, 220)),
                ));
                p.add(egui::Shape::line(line, Stroke::new(2.5, theme::ACCENT)));
            } else {
                p.add(egui::Shape::line(
                    line,
                    Stroke::new(1.5, Color32::from_rgba_unmultiplied(0xe7, 0xea, 0xf0, 153)),
                ));
            }
        }
    }

    fn viewport_overlays(&mut self, ui: &mut Ui, rect: egui::Rect, cam: &Camera) {
        self.gizmo_hover = false;
        // Drop-target overlay: shown while files hover over the window (D2),
        // suppressed while a modal dialog is open (D4).
        let (hovered, just_dropped) = ui
            .ctx()
            .input(|i| (i.raw.hovered_files.len(), !i.raw.dropped_files.is_empty()));
        if hovered > 0 && !just_dropped && self.dialog.is_none() {
            let t = if hovered == 1 {
                "Drop to import".to_string()
            } else {
                format!("Drop {hovered} files to import")
            };
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(20, 40, 70, 180));
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &t,
                egui::FontId::proportional(24.0),
                Color32::WHITE,
            );
        }
        let empty = self.engine.scene.objects.is_empty() && self.engine.scene.groups.is_empty();
        // UI-T7 legend + scale stay above the grid, below floating overlays.
        let legend_block = self.viewport_legend_and_scale(ui, rect, cam);
        // First-run onboarding card (UI-T2): one centred card painted on the
        // viewport overlay after the grid/axes texture, so the axes never cross
        // the copy. Replaces the three dim floating labels.
        if empty && self.dialog.is_none() {
            self.onboarding_card(ui, rect);
        }
        // UI-T7 orientation compass replaces the old +X/+Y/+Z pills.
        self.compass(ui, rect, cam);
        // UI-T9 selection/hover silhouette outlines over the viewport image.
        self.paint_selection_outlines(ui, rect, cam);
        // Rubber-band box-select rectangle (L→R enclosed = blue, R→L crossing = green).
        if let Some(bs) = &self.box_select {
            let p = ui.painter_at(rect);
            let sr = egui::Rect::from_two_pos(bs.start, bs.current);
            let enclosed = bs.current.x >= bs.start.x;
            let col = if enclosed {
                Color32::from_rgb(90, 160, 240)
            } else {
                Color32::from_rgb(90, 210, 130)
            };
            p.rect_filled(
                sr,
                0.0,
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28),
            );
            p.rect_stroke(sr, 0.0, Stroke::new(1.0, col), egui::StrokeKind::Inside);
        }
        // UI-T9 selection chip (top-left) and primary amber outline dot.
        if let Some(sel) = self.ui_cache.as_ref().and_then(|c| c.selection.clone()) {
            let text = if sel.count == 1 {
                format!(
                    "{} — selected · primary · {}",
                    sel.primary_name, sel.bbox_txt
                )
            } else {
                format!(
                    "{} selected · primary: {} · {}",
                    sel.count, sel.primary_name, sel.bbox_txt
                )
            };
            if let Some(bb) = self
                .ui_cache
                .as_ref()
                .and_then(|c| c.objects.iter().find(|o| o.id == sel.primary_id))
                .map(|o| o.bbox)
                .filter(|b| !b.is_empty())
            {
                let mut best: Option<Pos2> = None;
                for x in [bb.min.x, bb.max.x] {
                    for y in [bb.min.y, bb.max.y] {
                        for z in [bb.min.z, bb.max.z] {
                            if let Some(p) = cam.project(rect, [x as f32, y as f32, z as f32]) {
                                let better = match best {
                                    None => true,
                                    Some(q) => {
                                        p.x > q.x + 1e-3 || ((p.x - q.x).abs() <= 1e-3 && p.y < q.y)
                                    }
                                };
                                if better {
                                    best = Some(p);
                                }
                            }
                        }
                    }
                }
                if let Some(p) = best {
                    ui.painter_at(rect).circle_filled(p, 3.0, theme::WARNING);
                }
            }
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(egui::Rect::from_min_size(
                        egui::pos2(rect.left() + 12.0, rect.top() + 12.0),
                        Vec2::new(360.0, 40.0),
                    ))
                    .layout(egui::Layout::left_to_right(egui::Align::Min)),
            );
            egui::Frame::new()
                .fill(theme::CARD_SCRIM)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(&mut child, |ui| {
                    ui.set_max_width(344.0);
                    let label = ui.add(
                        egui::Label::new(
                            RichText::new(&text).size(12.0).color(theme::TEXT_PRIMARY),
                        )
                        .truncate()
                        .selectable(false),
                    );
                    label.on_hover_text(&text);
                });
        }
        // Gizmo + selection outline overlay
        if !self.engine.scene.selection.is_empty() {
            self.draw_gizmo(ui, rect, cam);
        }
        // UI-T7 dismissible bottom-centre navigation hint (session-scoped).
        if self.dialog.is_none() && !self.nav_hint_dismissed {
            self.nav_hint(ui, rect, legend_block);
        }
        // UI-T4: long-op progress card lives over the viewport (top-centre),
        // not in the status bar; errors/warnings surface as a dismissible
        // banner below it. The card is rendered by `show_busy_card_layer` in a
        // foreground layer above modal dialogs; the banner sits below it.
        let busy_offset = if self.busy.is_some() { 92.0 } else { 0.0 };
        if self.dialog.is_none()
            && let Some(note) = self.note_banner.clone()
        {
            self.status_banner(ui, rect, busy_offset, &note, true, false);
        }
        if self.error_banner_active() {
            self.error_banner(ui, rect, busy_offset);
        }
    }

    fn viewport_legend_and_scale(&self, ui: &mut Ui, rect: egui::Rect, cam: &Camera) -> egui::Rect {
        let legend_text = "Bed 200 × 200 mm · Grid 10 mm";
        let galley = ui.painter().layout_no_wrap(
            legend_text.to_string(),
            egui::FontId::proportional(theme::SMALL_SIZE),
            theme::TEXT_SECONDARY,
        );
        let pad_x = 6.0f32;
        let pad_y = 4.0f32;
        let pill_w = galley.size().x + 2.0 * pad_x;
        let pill_h = galley.size().y + 2.0 * pad_y;
        let px_per_mm = rect.height() / (2.0 * cam.distance.max(1.0) * (cam.fov_y * 0.5).tan());
        let bar_len = (50.0 * px_per_mm).clamp(32.0, 160.0);
        let bottom_y = rect.bottom() - 12.0;
        let bar_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 12.0, bottom_y - 4.0),
            Vec2::new(bar_len, 4.0),
        );
        let label_size = ui.painter().layout_no_wrap(
            "50 mm".to_string(),
            egui::FontId::proportional(11.0),
            theme::TEXT_MUTED,
        );
        let label_pos = egui::pos2(bar_rect.left(), bar_rect.top() - 3.0 - label_size.size().y);
        let legend_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 12.0, label_pos.y - 8.0 - pill_h),
            Vec2::new(pill_w, pill_h),
        );
        let p = ui.painter_at(rect);
        p.rect(
            legend_rect,
            egui::CornerRadius::same(6),
            theme::CARD_SCRIM,
            Stroke::new(1.0, theme::BORDER),
            egui::StrokeKind::Inside,
        );
        p.text(
            legend_rect.left_top() + Vec2::new(pad_x, pad_y),
            Align2::LEFT_TOP,
            legend_text,
            egui::FontId::proportional(theme::SMALL_SIZE),
            theme::TEXT_SECONDARY,
        );
        p.text(
            label_pos,
            Align2::LEFT_TOP,
            "50 mm",
            egui::FontId::proportional(11.0),
            theme::TEXT_MUTED,
        );
        p.rect_filled(bar_rect, 0.0, theme::TEXT_SECONDARY);
        for x in [bar_rect.left(), bar_rect.right() - 1.0] {
            p.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(x, bar_rect.top() - 2.0),
                    Vec2::new(1.0, bar_rect.height() + 4.0),
                ),
                0.0,
                theme::TEXT_SECONDARY,
            );
        }
        // Accessible labels for the painted legend/scale text (static).
        let _ = ui.put(
            egui::Rect::from_min_size(
                legend_rect.left_top() + Vec2::new(pad_x, pad_y),
                galley.size(),
            ),
            egui::Label::new(
                RichText::new(legend_text)
                    .size(theme::SMALL_SIZE)
                    .color(Color32::TRANSPARENT),
            )
            .selectable(false)
            .sense(Sense::empty()),
        );
        let _ = ui.put(
            egui::Rect::from_min_size(label_pos, label_size.size()),
            egui::Label::new(
                RichText::new("50 mm")
                    .size(11.0)
                    .color(Color32::TRANSPARENT),
            )
            .selectable(false)
            .sense(Sense::empty()),
        );
        legend_rect
            .union(egui::Rect::from_min_size(label_pos, label_size.size()))
            .union(bar_rect)
    }

    fn compass(&mut self, ui: &mut Ui, rect: egui::Rect, cam: &Camera) {
        let frame = egui::Rect::from_min_size(
            egui::pos2(rect.right() - 12.0 - 96.0, rect.top() + 12.0),
            Vec2::splat(96.0),
        );
        {
            let p = ui.painter_at(rect);
            p.rect(
                frame,
                egui::CornerRadius::same(10),
                Color32::from_rgba_premultiplied(24, 27, 32, 224),
                Stroke::new(1.0, theme::BORDER),
                egui::StrokeKind::Inside,
            );
        }
        let bg = ui.interact(
            frame,
            ui.make_persistent_id("compass_background"),
            Sense::hover(),
        );
        let _ = bg.on_hover_text("View orientation — click a face to snap the camera");
        let center = frame.center();
        let (_, r, u) = cam.basis();
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let axes = [
            ([1.0f32, 0.0, 0.0], "X", theme::AXIS_X),
            ([0.0f32, 1.0, 0.0], "Y", theme::AXIS_Y),
            ([0.0f32, 0.0, 1.0], "Z", theme::AXIS_Z),
        ];
        // Six canonical view targets around the compass (24x24 each).
        let targets: [(&'static str, f32, f32, Vec2); 6] = [
            (
                "View from right (+X)",
                std::f32::consts::FRAC_PI_2,
                0.0,
                Vec2::new(36.0, 0.0),
            ),
            (
                "View from left (−X)",
                -std::f32::consts::FRAC_PI_2,
                0.0,
                Vec2::new(-36.0, 0.0),
            ),
            (
                "View from front (+Y)",
                0.0,
                viewport::PITCH_LIMIT * 0.999,
                Vec2::new(0.0, -36.0),
            ),
            (
                "View from back (−Y)",
                std::f32::consts::PI,
                viewport::PITCH_LIMIT * 0.999,
                Vec2::new(0.0, 36.0),
            ),
            ("View from top (+Z)", 0.0, 1.2, Vec2::new(24.0, -24.0)),
            ("View from bottom (−Z)", 0.0, -1.2, Vec2::new(-24.0, 24.0)),
        ];
        let mut chosen: Option<(f32, f32)> = None;
        for (i, (label, yaw, pitch, off)) in targets.into_iter().enumerate() {
            let tr = egui::Rect::from_center_size(center + off, Vec2::splat(24.0));
            let resp = ui.interact(
                tr,
                ui.make_persistent_id(("compass_target", i)),
                Sense::click(),
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.hovered() {
                ui.painter()
                    .circle_stroke(tr.center(), 10.0, Stroke::new(1.0, theme::ACCENT));
            }
            if resp.has_focus() {
                ui.painter()
                    .circle_stroke(tr.center(), 12.0, Stroke::new(2.0, theme::ACCENT));
            }
            let activate = resp.clicked()
                || (resp.has_focus()
                    && ui.input(|inp| inp.key_pressed(Key::Enter) || inp.key_pressed(Key::Space)));
            if activate {
                chosen = Some((yaw, pitch));
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
            let _ = resp.on_hover_text(label);
        }
        let p = ui.painter_at(frame);
        for (v, label, col) in axes {
            let dx = dot(v, r);
            let dy = -dot(v, u);
            let dir = Vec2::new(dx, dy);
            let len = dir.length();
            let unit = if len > 1e-4 {
                dir / len
            } else {
                Vec2::new(0.0, -1.0)
            };
            let tip = center + unit * 32.0;
            p.line_segment([center, tip], Stroke::new(2.0, col));
            // Dark halo under the coloured label keeps it readable over lines.
            for off in [
                Vec2::new(-1.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, -1.0),
                Vec2::new(0.0, 1.0),
            ] {
                p.text(
                    tip + unit * 7.0 + off,
                    Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(13.0),
                    Color32::from_rgba_unmultiplied(10, 12, 16, 220),
                );
            }
            p.text(
                tip + unit * 7.0,
                Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(13.0),
                col,
            );
        }
        p.circle_filled(center, 3.5, theme::TEXT_SECONDARY);
        if let Some((yaw, pitch)) = chosen {
            self.camera.yaw = yaw;
            self.camera.pitch = pitch;
        }
    }

    fn nav_hint(&mut self, ui: &mut Ui, rect: egui::Rect, avoid: egui::Rect) {
        let text = "Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.";
        let galley = ui.painter().layout_no_wrap(
            text.to_string(),
            egui::FontId::proportional(theme::SMALL_SIZE),
            theme::TEXT_SECONDARY,
        );
        let w = (8.0 + 14.0 + 8.0 + galley.size().x + 8.0 + 24.0 + 8.0).min(rect.width() - 24.0);
        let h = (galley.size().y + 10.0).max(34.0);
        // Keep the hint clear of the bottom-left legend/scale stack: use the
        // free span to its right when it fits, otherwise stack above it.
        let free_left = avoid.right() + 12.0;
        let free_right = rect.right() - 12.0;
        let (x, bottom) = if free_right - free_left >= w {
            (
                free_left + (free_right - free_left - w) * 0.5,
                rect.bottom() - 12.0,
            )
        } else {
            (
                (rect.center().x - w * 0.5).clamp(rect.left() + 12.0, rect.right() - 12.0 - w),
                avoid.top() - 12.0,
            )
        };
        let area = egui::Rect::from_min_size(egui::pos2(x, bottom - h), Vec2::new(w, h));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(area)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        let mut dismiss = false;
        egui::Frame::new()
            .fill(theme::CARD_SCRIM)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::empty());
                    let p = ui.painter_at(ir);
                    p.rect_stroke(
                        ir.shrink(3.0),
                        egui::CornerRadius::same(4),
                        Stroke::new(1.0, theme::TEXT_MUTED),
                        egui::StrokeKind::Inside,
                    );
                    p.line_segment(
                        [
                            egui::pos2(ir.center().x, ir.top() + 5.0),
                            egui::pos2(ir.center().x, ir.top() + 8.0),
                        ],
                        Stroke::new(1.0, theme::TEXT_MUTED),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(text)
                                .size(theme::SMALL_SIZE)
                                .color(theme::TEXT_SECONDARY),
                        )
                        .selectable(false),
                    );
                    let b = ui.add(
                        egui::Button::new(RichText::new("✕").size(11.0).color(theme::TEXT_MUTED))
                            .frame(false)
                            .min_size(Vec2::new(24.0, 24.0)),
                    );
                    b.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            true,
                            "Dismiss navigation hint",
                        )
                    });
                    if b.on_hover_text("Hide navigation hint").clicked() {
                        dismiss = true;
                    }
                });
            });
        if dismiss {
            self.nav_hint_dismissed = true;
        }
    }

    fn show_busy_card_layer(&mut self, ctx: &egui::Context) {
        if self.busy.is_none() {
            return;
        }
        let Some(rect) = self.viewport_rect else {
            return;
        };
        let card_w = (rect.width() - 32.0).clamp(320.0, 380.0);
        let card_h = 84.0f32;
        let card_pos = egui::pos2(rect.center().x - card_w * 0.5, rect.top() + 12.0);
        let card_id = egui::Id::unique("fettle_busy_progress_card");
        egui::Area::new(card_id)
            .order(egui::Order::Foreground)
            .fixed_pos(card_pos)
            .default_size(Vec2::new(card_w, card_h))
            .interactable(true)
            .show(ctx, |ui| {
                self.busy_progress_card(ui, rect);
            });
        // egui resolves same-Order layers by the order in which they were
        // first shown, so a report modal opened after the card would paint
        // over it and intercept its pointer input. Re-assert top foreground
        // order every frame while busy so the card stays above the top modal
        // in every ordering (card-first, dialog-first, same-frame click).
        ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, card_id));
    }

    fn busy_progress_card(&mut self, ui: &mut Ui, rect: egui::Rect) {
        let Some(w) = self.busy.as_ref() else {
            return;
        };
        let kind = w.kind;
        let kind_label = w.label.clone();
        let cancellable = kind.cancellable();
        let unavailable = kind.shows_cancel_unavailable();
        let (pct, deep_frac) = {
            let g = w.progress.lock().ok();
            let pct = g.as_ref().and_then(|g| g.pct).map(|p| p.clamp(0.0, 100.0));
            let deep = g.as_ref().and_then(|g| {
                if kind == BusyKind::DeepRepair {
                    // Honest round-budget bar: completed rounds / max rounds
                    // (while round r runs, completed = r - 1), so it never
                    // reaches 100% while work is still running.
                    let max = g.max_rounds.max(1);
                    let completed = g.round.saturating_sub(1).min(max);
                    Some(completed as f32 / max as f32)
                } else {
                    None
                }
            });
            (pct, deep)
        };
        let pinned = self.busy_text().unwrap_or_default();
        let elapsed = w.started.elapsed().as_secs_f64();
        let _ = kind_label;
        let frac: Option<f32> = match kind {
            BusyKind::Simplify | BusyKind::Import => pct.map(|p| p / 100.0),
            BusyKind::DeepRepair => deep_frac,
            _ => None,
        };
        // UX_SPEC §5.2 geometry: width 380 (min 320/max 420), top = viewport
        // top + 12 px, min height 84 px, 14x12 px padding, radius 10.
        let card_w = (rect.width() - 32.0).clamp(320.0, 380.0);
        let card_h = 84.0f32;
        let card_rect = egui::Rect::from_min_size(
            egui::pos2(rect.center().x - card_w * 0.5, rect.top() + 12.0),
            Vec2::new(card_w, card_h),
        );
        {
            let p = ui.painter_at(rect);
            let r = egui::CornerRadius::same(10);
            p.rect_filled(card_rect, r, theme::CARD_SCRIM);
            p.rect_stroke(
                card_rect,
                r,
                Stroke::new(1.0, theme::BORDER),
                egui::StrokeKind::Inside,
            );
        }
        let inner_w = card_w - 28.0;
        let content = card_rect.shrink2(Vec2::new(14.0, 12.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.set_width(inner_w);
        child.spacing_mut().item_spacing.y = 0.0;
        let mut cancel_clicked = false;
        child.allocate_ui_with_layout(
            Vec2::new(inner_w, 32.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let spin = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]
                    [(elapsed * 10.0) as usize % 10];
                ui.add(
                    egui::Label::new(RichText::new(spin).size(16.0).color(theme::ACCENT))
                        .selectable(false),
                );
                ui.add(
                    egui::Label::new(pinned_job(&pinned))
                        .selectable(false)
                        .truncate(),
                )
                .on_hover_text(pinned.clone());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if cancellable {
                        // Custom-drawn button so the click frame can drop the
                        // AccessKit "Cancel operation" node immediately after
                        // cancelling (the busy card is already gone in state).
                        let size = Vec2::new(112.0, 32.0);
                        let (b, response) = ui.allocate_exact_size(size, Sense::click());
                        let clicked = response.clicked();
                        if !clicked {
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Button,
                                    true,
                                    "Cancel operation",
                                )
                            });
                        }
                        let fill = if response.is_pointer_button_down_on() {
                            theme::PRESSED
                        } else if response.hovered() {
                            theme::HOVER
                        } else {
                            theme::RAISED
                        };
                        let radius = egui::CornerRadius::same(theme::RADIUS as u8);
                        let p = ui.painter();
                        p.rect_filled(b, radius, fill);
                        p.rect_stroke(
                            b,
                            radius,
                            Stroke::new(1.0, theme::ACCENT),
                            egui::StrokeKind::Inside,
                        );
                        let galley = p.layout_no_wrap(
                            "Cancel operation".to_string(),
                            egui::FontId::proportional(theme::BUTTON_SIZE),
                            theme::TEXT_PRIMARY,
                        );
                        let text_pos = b.center() - galley.size() * 0.5;
                        p.galley(text_pos, galley, theme::TEXT_PRIMARY);
                        if clicked {
                            cancel_clicked = true;
                        }
                    } else if unavailable {
                        ui.add(
                            egui::Label::new(
                                RichText::new("Cancel unavailable")
                                    .size(12.0)
                                    .color(theme::TEXT_MUTED),
                            )
                            .selectable(false),
                        )
                        .on_hover_text("This operation cannot be cancelled.");
                    }
                });
            },
        );
        child.add_space(10.0);
        let (bar_rect, _) = child.allocate_exact_size(Vec2::new(inner_w, 4.0), Sense::empty());
        let p = child.painter();
        p.rect_filled(bar_rect, 2.0, theme::BORDER);
        if let Some(f) = frac {
            let f = f.clamp(0.0, 1.0);
            let fill = egui::Rect::from_min_size(
                bar_rect.min,
                Vec2::new(bar_rect.width() * f, bar_rect.height()),
            );
            p.rect_filled(fill, 2.0, theme::ACCENT);
        } else {
            // Indeterminate highlight band sweeping 20-35% of the track.
            let t = (elapsed * 0.6).fract() as f32;
            let band_w = bar_rect.width() * 0.27;
            let x = bar_rect.left() + (bar_rect.width() - band_w) * t;
            let band = egui::Rect::from_min_size(
                egui::pos2(x, bar_rect.top()),
                Vec2::new(band_w, bar_rect.height()),
            );
            p.rect_filled(band, 2.0, theme::ACCENT);
        }
        if cancel_clicked {
            self.cancel_async();
        }
    }

    fn error_banner(&mut self, ui: &mut Ui, rect: egui::Rect, busy_offset: f32) {
        let msg = self.status.clone();
        let warning = self.status_level() == StatusLevel::Warning;
        self.status_banner(ui, rect, busy_offset, &msg, warning, true);
    }

    fn status_banner(
        &mut self,
        ui: &mut Ui,
        rect: egui::Rect,
        busy_offset: f32,
        msg: &str,
        warning: bool,
        error: bool,
    ) {
        let border = if warning {
            theme::WARNING
        } else {
            theme::ERROR
        };
        let fill = if warning {
            theme::WARNING_BG
        } else {
            theme::ERROR_BG
        };
        // SHELL-2: reserve the right-side orientation column (banner right
        // stops 112 px short of the viewport edge) and sit below the toolbar /
        // orientation row unless the busy card already pushes it down.
        let banner_w = (rect.width() - 124.0).clamp(260.0, 680.0);
        let top = if busy_offset > 0.0 {
            rect.top() + 12.0 + busy_offset
        } else {
            rect.top() + 48.0
        };
        let area = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 12.0, top),
            Vec2::new(banner_w, 180.0),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(area)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let mut dismiss = false;
        egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(egui::CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(&mut child, |ui| {
                ui.set_width(banner_w - 20.0);
                ui.horizontal(|ui| {
                    ui.set_min_height(28.0);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let icon = if warning { "⚠" } else { "!" };
                    ui.add(
                        egui::Label::new(RichText::new(icon).size(16.0).strong().color(border))
                            .selectable(false),
                    );
                    let msg_w = (banner_w - 20.0 - 16.0 - 8.0 - 28.0 - 8.0).max(80.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(msg_w, 28.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_max_width(msg_w);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(msg)
                                        .size(theme::BODY_SIZE)
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .wrap()
                                .selectable(false),
                            )
                            .on_hover_text(msg.to_string());
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let b = ui.add(
                            egui::Button::new(
                                RichText::new("✕").size(13.0).color(theme::TEXT_MUTED),
                            )
                            .frame(false)
                            .min_size(Vec2::new(28.0, 28.0)),
                        );
                        b.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, "Dismiss")
                        });
                        if b.on_hover_text("Dismiss notification").clicked() {
                            dismiss = true;
                        }
                    });
                });
            });
        if dismiss {
            if error {
                self.error_dismissed = true;
            } else {
                self.note_banner = None;
            }
        }
    }

    fn onboarding_card(&mut self, ui: &mut Ui, rect: egui::Rect) {
        // UX_SPEC §3: 440×264 card (extra height for the lithophane entry,
        // D-F12-2), centred horizontally and vertically at 46% of the
        // viewport height; 8 px radius, card scrim + subtle border.
        let card_w = ONBOARDING_CARD_W.min((rect.width() - 32.0).max(280.0));
        let card_h = ONBOARDING_CARD_H.min((rect.height() - 16.0).max(180.0));
        let center = egui::pos2(rect.center().x, rect.top() + rect.height() * 0.46);
        let card_rect = egui::Rect::from_center_size(center, Vec2::new(card_w, card_h));
        {
            let p = ui.painter_at(rect);
            let r = egui::CornerRadius::same(8);
            p.rect_filled(card_rect, r, theme::CARD_SCRIM);
            p.rect_stroke(
                card_rect,
                r,
                Stroke::new(1.0, theme::BORDER),
                egui::StrokeKind::Inside,
            );
        }
        let inner_w = card_w - 48.0;
        let content_rect = card_rect.shrink2(Vec2::new(24.0, 16.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        child.set_width(inner_w);
        child.vertical_centered(|ui| {
            // Static card copy is pointer-transparent: only the real buttons /
            // chips below participate in hit-testing, so camera drags over the
            // empty viewport still work.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(((inner_w - 54.0) * 0.5).max(0.0));
                ui.add(
                    egui::Label::new(RichText::new("◆").size(15.0).color(theme::ACCENT))
                        .selectable(false)
                        .sense(Sense::empty()),
                );
                ui.add(
                    egui::Label::new(
                        RichText::new("Fettle")
                            .size(theme::SMALL_SIZE)
                            .strong()
                            .color(theme::ACCENT),
                    )
                    .selectable(false)
                    .sense(Sense::empty()),
                );
            });
            ui.add(
                egui::Label::new(theme::dialog_title("Start a model"))
                    .selectable(false)
                    .sense(Sense::empty()),
            );
            ui.add(
                egui::Label::new(theme::secondary("Import a model or drop a file here"))
                    .selectable(false)
                    .sense(Sense::empty()),
            );
            let import_text = RichText::new("Import a model…")
                .size(theme::BUTTON_SIZE)
                .strong()
                .color(theme::ACCENT_ON);
            let import_btn = ui.add(
                egui::Button::new(import_text)
                    .fill(theme::ACCENT)
                    .stroke(Stroke::new(1.0, theme::ACCENT))
                    .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8))
                    .min_size(Vec2::new(176.0, 32.0)),
            );
            if import_btn
                .on_hover_text("Import a model (Ctrl+I)")
                .clicked()
            {
                self.start_import();
            }
            let lithophane_btn = ui.add(
                egui::Button::new(
                    RichText::new("Make a lithophane…")
                        .size(theme::BUTTON_SIZE)
                        .color(theme::TEXT_PRIMARY),
                )
                .corner_radius(egui::CornerRadius::same(theme::RADIUS as u8))
                .min_size(Vec2::new(176.0, 32.0)),
            );
            if lithophane_btn
                .on_hover_text("Make a lithophane from an image (PNG)")
                .clicked()
            {
                self.dialog = Some(Dialog::Lithophane(LithophaneDlg::default()));
            }
            ui.add(
                egui::Label::new(
                    RichText::new("Add primitive")
                        .size(theme::SMALL_SIZE)
                        .color(theme::TEXT_SECONDARY),
                )
                .selectable(false)
                .sense(Sense::empty()),
            );
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, 28.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for (label, tip, spec) in primitive_catalog() {
                            let b = ui.add(
                                egui::Button::new(
                                    RichText::new(label)
                                        .size(theme::BUTTON_SIZE)
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .min_size(Vec2::new(0.0, 28.0)),
                            );
                            if b.on_hover_text(tip).clicked() {
                                self.act_add(spec);
                            }
                        }
                    });
                },
            );
            ui.add(
                egui::Label::new(
                    RichText::new("STL · OBJ · PLY · 3MF · .fettle")
                        .size(theme::SMALL_SIZE)
                        .color(theme::TEXT_MUTED),
                )
                .selectable(false)
                .sense(Sense::empty()),
            );
        });
    }

    fn gizmo_origin(&self) -> Option<Vec3> {
        self.ui_cache
            .as_ref()
            .and_then(|c| c.selection.as_ref())
            .map(|s| s.center)
    }

    fn draw_gizmo(&mut self, ui: &mut Ui, rect: egui::Rect, cam: &Camera) {
        let Some(origin) = self.gizmo_origin() else {
            return;
        };
        let p = ui.painter_at(rect);
        let o3 = [origin.x as f32, origin.y as f32, origin.z as f32];
        let Some(c) = cam.project(rect, o3) else {
            return;
        };
        let pointer = ui.ctx().input(|i| i.pointer.hover_pos());
        let hover_hit = pointer.and_then(|pos| self.gizmo_handle_hit(rect, pos));
        let active_axis = self.gizmo_drag.as_ref().map(|d| (d.axis, d.uniform));
        if self.gizmo_drag.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if hover_hit.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        self.gizmo_hover = hover_hit.is_some();
        let axes_hidden = self.gizmo_mode == GizmoMode::Scale && self.scale_link;
        let mut dirs: Vec<(Axis3, Vec2)> = Vec::new();
        for ax in [Axis3::X, Axis3::Y, Axis3::Z] {
            let v = ax.vec() * 10.0;
            let tip = [o3[0] + v.x as f32, o3[1] + v.y as f32, o3[2] + v.z as f32];
            let Some(t) = cam.project(rect, tip) else {
                continue;
            };
            let delta = t - c;
            if delta.length() > 1e-4 {
                dirs.push((ax, delta.normalized()));
            }
        }
        let halo = |axis: Axis3| -> bool {
            matches!(hover_hit, Some(GizmoHandle::Axis(a)) if a == axis)
                || matches!(active_axis, Some((a, false)) if a == axis)
        };
        // Rotate mode: three 120-degree ring arcs at 58 px with small gaps,
        // coloured by axis sector and 3 px wide.
        if self.gizmo_mode == GizmoMode::Rotate {
            let radius = 58.0f32;
            let segs = 72;
            let mut prev: Option<Pos2> = None;
            for i in 0..=segs {
                let ang = std::f32::consts::TAU * i as f32 / segs as f32;
                let deg = ang.to_degrees().rem_euclid(360.0);
                let sector = ((deg / 120.0).floor() as usize).min(2);
                let near_gap = (deg % 120.0) < 5.0 || (deg % 120.0) > 115.0;
                let pt = c + Vec2::new(ang.cos(), ang.sin()) * radius;
                if let Some(q) = prev
                    && !near_gap
                {
                    let ax = [Axis3::X, Axis3::Y, Axis3::Z][sector];
                    let active = matches!(active_axis, Some((a, false)) if a == ax);
                    let hov = matches!(hover_hit, Some(GizmoHandle::Axis(a)) if a == ax);
                    if active {
                        p.line_segment([q, pt], Stroke::new(5.0, ax.color()));
                        p.line_segment([q, pt], Stroke::new(2.0, Color32::WHITE));
                    } else if hov {
                        p.line_segment([q, pt], Stroke::new(5.0, Color32::WHITE));
                        p.line_segment([q, pt], Stroke::new(3.0, ax.color()));
                    } else {
                        p.line_segment([q, pt], Stroke::new(3.0, ax.color()));
                    }
                }
                prev = Some(pt);
            }
            // Origin centre handle is still drawn on top of the ring.
        }
        if self.gizmo_mode != GizmoMode::Rotate {
            for (ax, dir) in &dirs {
                if axes_hidden {
                    continue;
                }
                let ax = *ax;
                let dir = *dir;
                let is_hover = halo(ax);
                let is_active = matches!(active_axis, Some((a, false)) if a == ax);
                let len = if is_hover { 44.0 * 1.1 } else { 44.0 };
                let end = c + dir * len;
                let perp = Vec2::new(-dir.y, dir.x);
                let stroke = if is_active {
                    Stroke::new(4.0, ax.color())
                } else if is_hover {
                    Stroke::new(4.5, Color32::WHITE)
                } else {
                    Stroke::new(3.0, ax.color())
                };
                match self.gizmo_mode {
                    GizmoMode::Translate => {
                        let shaft_end = end - dir * 14.0;
                        p.line_segment([c, shaft_end], stroke);
                        if is_active {
                            p.line_segment([c, shaft_end], Stroke::new(1.5, Color32::WHITE));
                        }
                        let base = end - dir * 14.0;
                        let tri = vec![base + perp * 5.0, base - perp * 5.0, end];
                        p.add(egui::Shape::convex_polygon(
                            tri,
                            if is_active {
                                Color32::WHITE
                            } else {
                                ax.color()
                            },
                            if is_hover && !is_active {
                                Stroke::new(2.0, Color32::WHITE)
                            } else {
                                Stroke::NONE
                            },
                        ));
                    }
                    GizmoMode::Scale => {
                        p.line_segment([c, end], stroke);
                        if is_active {
                            p.line_segment([c, end], Stroke::new(1.5, Color32::WHITE));
                        }
                        let size = if is_hover { 11.0 } else { 10.0 };
                        let cube = egui::Rect::from_center_size(end, Vec2::splat(size));
                        p.rect_filled(
                            cube,
                            1.0,
                            if is_active {
                                Color32::WHITE
                            } else {
                                ax.color()
                            },
                        );
                        if is_hover && !is_active {
                            p.rect_stroke(
                                cube.expand(1.0),
                                1.0,
                                Stroke::new(2.0, Color32::WHITE),
                                egui::StrokeKind::Outside,
                            );
                        }
                    }
                    GizmoMode::Rotate => {}
                }
            }
        }
        // Letters at the axis tips, drawn last so they stay readable on top.
        for (ax, dir) in &dirs {
            let ax = *ax;
            let pos = c + *dir * 44.0 + *dir * 8.0;
            let color = if axes_hidden && ax != Axis3::X {
                dimmed(theme::TEXT_PRIMARY, true)
            } else {
                theme::TEXT_PRIMARY
            };
            for off in [
                Vec2::new(-1.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, -1.0),
                Vec2::new(0.0, 1.0),
            ] {
                p.text(
                    pos + off,
                    Align2::LEFT_CENTER,
                    ax.label(),
                    egui::FontId::proportional(11.0),
                    Color32::from_rgba_unmultiplied(10, 12, 16, 220),
                );
            }
            p.text(
                pos,
                Align2::LEFT_CENTER,
                ax.label(),
                egui::FontId::proportional(11.0),
                color,
            );
        }
        // Centre uniform handle: 12 px circle, accent 2 px border, soft fill.
        let centre_hover = matches!(hover_hit, Some(GizmoHandle::Uniform))
            || matches!(active_axis, Some((_, true)));
        p.circle_filled(
            c,
            6.0,
            Color32::from_rgba_unmultiplied(0x2f, 0xb6, 0xa8, 41),
        );
        p.circle_stroke(c, 6.0, Stroke::new(2.0, theme::ACCENT));
        if centre_hover {
            p.circle_stroke(c, 8.0, Stroke::new(2.0, Color32::WHITE));
        }
    }

    fn gizmo_handle_hit(&self, rect: egui::Rect, pos: Pos2) -> Option<GizmoHandle> {
        let origin = self.gizmo_origin()?;
        let o3 = [origin.x as f32, origin.y as f32, origin.z as f32];
        let c = self.camera.project(rect, o3)?;
        if self.gizmo_mode == GizmoMode::Scale && pos.distance(c) <= 9.0 {
            return Some(GizmoHandle::Uniform);
        }
        if self.gizmo_mode == GizmoMode::Rotate {
            let d = pos.distance(c);
            if (d - 58.0).abs() <= 14.0 {
                let ang = (pos - c).angle().to_degrees().rem_euclid(360.0);
                let sector = ((ang / 120.0).floor() as usize).min(2);
                return Some(GizmoHandle::Axis([Axis3::X, Axis3::Y, Axis3::Z][sector]));
            }
        }
        let axes_hidden = self.gizmo_mode == GizmoMode::Scale && self.scale_link;
        let mut best: Option<(f32, Axis3)> = None;
        for ax in [Axis3::X, Axis3::Y, Axis3::Z] {
            if axes_hidden {
                continue;
            }
            let v = ax.vec() * 10.0;
            let tip = [o3[0] + v.x as f32, o3[1] + v.y as f32, o3[2] + v.z as f32];
            let Some(t) = self.camera.project(rect, tip) else {
                continue;
            };
            let delta = t - c;
            if delta.length() < 1e-4 {
                continue;
            }
            let dir = delta.normalized();
            let end = c + dir * 44.0;
            let seg = end - c;
            let l2 = seg.length_sq().max(1e-6);
            let u = ((pos - c).dot(seg) / l2).clamp(0.0, 1.0);
            let d = pos.distance(c + seg * u);
            if d <= 14.0 && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, ax));
            }
        }
        best.map(|(_, a)| GizmoHandle::Axis(a))
    }

    /// True when `pos` is within the hit radius of a scale axis handle that is
    /// currently hidden by an axis lock. Such drags are swallowed (never
    /// treated as box select / selection-clear).
    fn gizmo_locked_handle_at(&self, rect: egui::Rect, pos: Pos2) -> bool {
        if self.gizmo_mode != GizmoMode::Scale || !self.scale_link {
            return false;
        }
        let Some(origin) = self.gizmo_origin() else {
            return false;
        };
        let o3 = [origin.x as f32, origin.y as f32, origin.z as f32];
        let Some(c) = self.camera.project(rect, o3) else {
            return false;
        };
        for ax in [Axis3::X, Axis3::Y, Axis3::Z] {
            let v = ax.vec() * 10.0;
            let tip = [o3[0] + v.x as f32, o3[1] + v.y as f32, o3[2] + v.z as f32];
            let Some(t) = self.camera.project(rect, tip) else {
                continue;
            };
            let delta = t - c;
            if delta.length() < 1e-4 {
                continue;
            }
            let dir = delta.normalized();
            let end = c + dir * 44.0;
            let seg = end - c;
            let l2 = seg.length_sq().max(1e-6);
            let u = ((pos - c).dot(seg) / l2).clamp(0.0, 1.0);
            if pos.distance(c + seg * u) <= 14.0 {
                return true;
            }
        }
        false
    }

    fn viewport_interaction(
        &mut self,
        ui: &mut Ui,
        response: &egui::Response,
        rect: egui::Rect,
        cam: &Camera,
    ) {
        let pointer = ui.ctx().input(|i| i.pointer.interact_pos());
        let hover_pos = ui.ctx().input(|i| i.pointer.hover_pos());
        let mods = ui.ctx().input(|i| i.modifiers);
        let wheel = ui.ctx().input(|i| i.smooth_scroll_delta.y);
        self.hover_object = if response.hovered() && self.gizmo_drag.is_none() {
            pointer.and_then(|p| viewport::pick(&self.engine.scene, cam, rect, p))
        } else {
            None
        };
        let mut repaint = false;

        // Wheel zoom to cursor (all presets).
        if response.hovered()
            && wheel.abs() > 0.0
            && let Some(pos) = hover_pos.or(pointer)
        {
            self.camera.zoom_at(wheel, rect, pos);
            repaint = true;
        }

        // Middle double-click = Fit (all presets).
        if response.double_clicked_by(egui::PointerButton::Middle) {
            self.act_fit_view();
            repaint = true;
        }

        // LMB press near a gizmo handle starts a transform drag (always wins).
        // Hit-test the press origin, not the post-threshold pointer position,
        // so the small centre uniform handle never slips out from under the
        // drag threshold.
        let press_origin = ui
            .ctx()
            .input(|i| i.pointer.press_origin())
            .or(pointer)
            .unwrap_or(rect.center());
        if response.drag_started_by(egui::PointerButton::Primary)
            && let Some(hit) = self.gizmo_handle_hit(rect, press_origin)
            && let Some(origin) = self.gizmo_origin()
        {
            let o3 = [origin.x as f32, origin.y as f32, origin.z as f32];
            let c = cam.project(rect, o3);
            let (ax, uniform) = match hit {
                GizmoHandle::Axis(ax) => (ax, false),
                GizmoHandle::Uniform => (Axis3::X, true),
            };
            let tip = cam.project(
                rect,
                [
                    o3[0] + ax.vec().x as f32 * 10.0,
                    o3[1] + ax.vec().y as f32 * 10.0,
                    o3[2] + ax.vec().z as f32 * 10.0,
                ],
            );
            let dir = if uniform {
                Vec2::new(1.0, 0.0)
            } else {
                match (c, tip) {
                    (Some(c), Some(t)) => (t - c).normalized(),
                    _ => Vec2::new(1.0, 0.0),
                }
            };
            let names = self.selected_solid_names();
            self.engine.begin_gesture();
            self.gizmo_drag = Some(GizmoDrag {
                mode: self.gizmo_mode,
                axis: ax,
                uniform,
                start_mouse: press_origin,
                last_mouse: pointer.unwrap_or(press_origin),
                axis_screen_dir: dir,
                start_names: names,
                applied_world: 0.0,
                applied_deg: 0.0,
                applied_factor: 1.0,
            });
        }

        // LMB drag away from a gizmo handle = rubber-band box select (never camera).
        // Drags starting on a hidden linked-scale axis handle are swallowed
        // with a neutral hint (no transform, no selection change).
        let hidden_handle_drag = response.drag_started_by(egui::PointerButton::Primary)
            && self.gizmo_drag.is_none()
            && self.gizmo_locked_handle_at(rect, press_origin);
        if hidden_handle_drag {
            self.set_status("Lock proportions is on — use the centre handle.", false);
        }
        if response.drag_started_by(egui::PointerButton::Primary)
            && self.gizmo_drag.is_none()
            && !hidden_handle_drag
        {
            let start = ui
                .ctx()
                .input(|i| i.pointer.press_origin())
                .or(pointer)
                .unwrap_or(rect.center());
            let cur = pointer.unwrap_or(start);
            self.box_select = Some(BoxSelect {
                start,
                current: cur,
                additive: mods.ctrl || mods.command || mods.shift,
            });
        }
        if self.box_select.is_some() {
            if let Some(p) = pointer
                && let Some(bs) = &mut self.box_select
            {
                bs.current = p;
            }
            let down = ui.ctx().input(|i| i.pointer.primary_down());
            if !down && let Some(bs) = self.box_select.take() {
                self.apply_box_select(&bs, rect, cam);
            }
        }

        // Camera drags resolved by the active preset (never on Primary).
        let any_nav_down = ui.ctx().input(|i| {
            i.pointer.button_down(egui::PointerButton::Secondary)
                || i.pointer.button_down(egui::PointerButton::Middle)
        });
        if !any_nav_down {
            self.nav_drag_anchor = None;
            self.nav_last_pos = None;
        }
        let cur_pos = pointer.or(hover_pos);
        let mut nav_dragging = false;
        for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
            if response.drag_started_by(button) {
                let press = ui.ctx().input(|i| i.pointer.press_origin()).or(cur_pos);
                if self.nav_drag_anchor.is_none() {
                    self.nav_drag_anchor = press;
                }
                if self.nav_last_pos.is_none() {
                    self.nav_last_pos = press;
                }
            }
            nav_dragging |= response.dragged_by(button);
        }
        if nav_dragging {
            // Total pointer displacement since the last applied frame, including
            // movement made before egui crossed its drag threshold.
            let delta = match (cur_pos, self.nav_last_pos) {
                (Some(c), Some(l)) => c - l,
                _ => Vec2::ZERO,
            };
            if let Some(c) = cur_pos {
                self.nav_last_pos = Some(c);
            }
            for button in [egui::PointerButton::Secondary, egui::PointerButton::Middle] {
                if !response.dragged_by(button) {
                    continue;
                }
                match resolve_nav(self.navigation_preset, button, mods, true) {
                    NavAction::Orbit => {
                        // D8: the single invert preference flips vertical orbit
                        // (plain RMB) as well as pan; zoom is unaffected.
                        let dy = if self.invert_pan { -delta.y } else { delta.y };
                        self.camera.orbit(delta.x, dy);
                        repaint = true;
                    }
                    NavAction::Pan => {
                        // D1/D8: vertical pan is inverted by default (preference).
                        let dy = if self.invert_pan { -delta.y } else { delta.y };
                        self.camera.pan(delta.x, dy, rect.height());
                        repaint = true;
                    }
                    NavAction::ZoomDrag => {
                        // vertical drag up (dy < 0) zooms in; horizontal is ignored
                        let wheel_equiv = -delta.y * 0.25;
                        if wheel_equiv.abs() > 1e-9
                            && let Some(pos) = self.nav_drag_anchor.or(cur_pos)
                        {
                            self.camera.zoom_at(wheel_equiv, rect, pos);
                            repaint = true;
                        }
                    }
                    NavAction::SetPivot | NavAction::Fit | NavAction::None => {}
                }
            }
        }
        // Shift+MMB click (no drag) = set orbit pivot to picked surface/ground point.
        if response.clicked_by(egui::PointerButton::Middle)
            && resolve_nav(
                self.navigation_preset,
                egui::PointerButton::Middle,
                mods,
                false,
            ) == NavAction::SetPivot
            && let Some(pos) = pointer
            && let Some(hit) = viewport::pick_point_or_ground(&self.engine.scene, cam, rect, pos)
        {
            self.camera.target = [hit[0] as f32, hit[1] as f32, hit[2] as f32];
            repaint = true;
        }
        if repaint {
            ui.ctx().request_repaint();
        }

        // D3 live transform preview: every frame while the primary button is
        // held, turn cumulative pointer displacement into an incremental
        // gesture command (no undo history) and repaint. Escape cancels and
        // restores the pre-gesture scene; release commits one undo step.
        if self.gizmo_drag.is_some() {
            if ui.ctx().input(|i| i.key_pressed(Key::Escape)) {
                self.gizmo_drag = None;
                self.engine.cancel_gesture();
                self.sync_after_change();
                ui.ctx().request_repaint();
            } else if ui.ctx().input(|i| i.pointer.primary_down()) {
                let mut drag = self.gizmo_drag.take().unwrap();
                let cur = pointer.or(hover_pos).unwrap_or(drag.last_mouse);
                self.apply_gizmo_live(&mut drag, cur);
                drag.last_mouse = cur;
                self.gizmo_drag = Some(drag);
                ui.ctx().request_repaint();
            } else {
                let mut drag = self.gizmo_drag.take().unwrap();
                let end = pointer.unwrap_or(drag.last_mouse);
                self.apply_gizmo_live(&mut drag, end);
                self.finish_gizmo_drag(drag);
            }
        }
        // Click selection (only when it was a click, not a drag).
        if response.clicked()
            && let Some(pos) = pointer
        {
            let hit = viewport::pick(&self.engine.scene, cam, rect, pos);
            let additive = mods.ctrl || mods.command || mods.shift;
            match hit {
                Some(id) => self.click_select_object(id, additive),
                None => {
                    if !additive {
                        self.act_clear_selection();
                    }
                }
            }
        }
    }

    /// Apply a finished rubber-band box selection: L→R encloses objects,
    /// R→L (crossing) intersects them; additive adds to the current selection.
    fn apply_box_select(&mut self, bs: &BoxSelect, rect: egui::Rect, cam: &Camera) {
        let sr = egui::Rect::from_two_pos(bs.start, bs.current);
        if sr.width() < 1.0 && sr.height() < 1.0 {
            return;
        }
        let enclosed_mode = bs.current.x >= bs.start.x;
        let empty: Vec<CachedObject> = Vec::new();
        let cached = self.ui_cache.as_ref().map(|c| &c.objects).unwrap_or(&empty);
        let mut hits: Vec<ObjId> = Vec::new();
        for co in cached {
            if !co.visible || co.bbox.is_empty() {
                continue;
            }
            let b = co.bbox;
            let mut mn = Pos2::new(f32::INFINITY, f32::INFINITY);
            let mut mx = Pos2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
            let mut any = false;
            for x in [b.min.x, b.max.x] {
                for y in [b.min.y, b.max.y] {
                    for z in [b.min.z, b.max.z] {
                        if let Some(p) = cam.project(rect, [x as f32, y as f32, z as f32]) {
                            any = true;
                            mn.x = mn.x.min(p.x);
                            mn.y = mn.y.min(p.y);
                            mx.x = mx.x.max(p.x);
                            mx.y = mx.y.max(p.y);
                        }
                    }
                }
            }
            if !any {
                continue;
            }
            let obj_rect = egui::Rect::from_min_max(mn, mx);
            let hit = if enclosed_mode {
                sr.min.x <= obj_rect.min.x
                    && sr.min.y <= obj_rect.min.y
                    && sr.max.x >= obj_rect.max.x
                    && sr.max.y >= obj_rect.max.y
            } else {
                sr.intersects(obj_rect)
            };
            if hit {
                hits.push(co.id);
            }
        }
        let mut sel: Vec<ObjId> = if bs.additive {
            self.engine.scene.selection.clone()
        } else {
            Vec::new()
        };
        for id in hits {
            if !sel.contains(&id) {
                sel.push(id);
            }
        }
        if sel.is_empty() {
            if bs.additive {
                return;
            }
            self.act_clear_selection();
            return;
        }
        let names: Vec<String> = sel
            .iter()
            .filter_map(|&i| self.engine.scene.object(i).map(|o| o.name.clone()))
            .collect();
        let ok = self
            .run_command(Command::Select {
                targets: SelectSpec::List(names),
            })
            .is_ok();
        if ok && sel.len() >= 2 {
            self.status_keep_paths = false;
            self.status
                .push_str(&format!(" Subtract: {}.", self.subtract_hint()));
        }
    }

    /// Apply the cumulative displacement of an active gizmo drag as an
    /// incremental gesture delta. Uses the pre-press pointer position so grid
    /// snapping and exact scale factors match a single net command.
    fn apply_gizmo_live(&mut self, drag: &mut GizmoDrag, current: Pos2) {
        if drag.start_names.is_empty() {
            return;
        }
        let dx = (current - drag.start_mouse).dot(drag.axis_screen_dir) as f64;
        match drag.mode {
            GizmoMode::Translate => {
                let px_per_unit = 48.0 / 10.0; // 10 mm world handle -> 48 px
                let mut desired = dx / px_per_unit;
                if self.snap_mode == SnapChoice::Grid {
                    let step = parse_f64(&self.snap_step).unwrap_or(1.0).max(1e-9);
                    desired = (desired / step).round() * step;
                }
                let delta = desired - drag.applied_world;
                if delta.abs() < 1e-9 {
                    return;
                }
                let by = drag.axis.vec() * delta;
                if self
                    .engine
                    .gesture_delta(&Command::Move {
                        by_mm: by,
                        targets: Some(drag.start_names.clone()),
                    })
                    .is_ok()
                {
                    drag.applied_world = desired;
                    self.sync_during_gesture();
                    if let Some(line) = self.gizmo_result_line(drag) {
                        self.set_status(line, false);
                    }
                }
            }
            GizmoMode::Rotate => {
                let mut desired = dx * 0.5;
                if self.snap_mode == SnapChoice::Grid {
                    desired = (desired / 15.0).round() * 15.0;
                }
                let delta = desired - drag.applied_deg;
                if delta.abs() < 1e-9 {
                    return;
                }
                if self
                    .engine
                    .gesture_delta(&Command::Rotate {
                        rotation: RotateSpec::Axis {
                            axis: drag.axis.vec(),
                            label: Some(drag.axis.label().to_ascii_lowercase()),
                        },
                        degrees: delta,
                        targets: Some(drag.start_names.clone()),
                    })
                    .is_ok()
                {
                    drag.applied_deg = desired;
                    self.sync_during_gesture();
                    if let Some(line) = self.gizmo_result_line(drag) {
                        self.set_status(line, false);
                    }
                }
            }
            GizmoMode::Scale => {
                let idx = axis_index(drag.axis);
                if !drag.uniform && self.scale_link {
                    return;
                }
                let desired = (1.0 + dx * 0.01).clamp(0.05, 20.0);
                if (desired - drag.applied_factor).abs() < 1e-9 {
                    return;
                }
                let ratio = (desired / drag.applied_factor).max(1e-6);
                let mut factors = [1.0; 3];
                if drag.uniform {
                    factors = [ratio; 3];
                } else {
                    factors[idx] = ratio;
                }
                if factors.iter().all(|f| (*f - 1.0).abs() < 1e-12) {
                    return;
                }
                if self
                    .engine
                    .gesture_delta(&Command::Scale {
                        factors,
                        targets: Some(drag.start_names.clone()),
                    })
                    .is_ok()
                {
                    drag.applied_factor = desired;
                    self.sync_during_gesture();
                    if let Some(line) = self.gizmo_result_line(drag) {
                        self.set_status(line, false);
                    }
                }
            }
        }
    }

    /// Commit a finished gizmo drag as ONE undo checkpoint and print the
    /// existing net result wording (or the D6 subset-scale wording).
    fn finish_gizmo_drag(&mut self, drag: GizmoDrag) {
        if drag.start_names.is_empty() {
            self.engine.cancel_gesture();
            return;
        }
        let title = match drag.mode {
            GizmoMode::Translate => "Move",
            GizmoMode::Rotate => "Rotate",
            GizmoMode::Scale => "Scale",
        };
        let out = self.engine.end_gesture(Some(title));
        if !out.undoable {
            self.sync_after_change();
            return;
        }
        self.dirty = true;
        let line = self.gizmo_result_line(&drag);
        self.sync_after_change();
        if let Some(line) = line {
            self.set_status(line, false);
        } else {
            self.set_status(out.result, false);
        }
    }

    fn gizmo_result_line(&self, drag: &GizmoDrag) -> Option<String> {
        let n = drag.start_names.len();
        let single = n == 1;
        let name = drag.start_names.first().cloned().unwrap_or_default();
        let axis_lc = drag.axis.label().to_ascii_lowercase();
        match drag.mode {
            GizmoMode::Translate => {
                if drag.applied_world.abs() < 1e-12 {
                    return None;
                }
                let by = drag.axis.vec() * drag.applied_world;
                if single {
                    let origin = self
                        .engine
                        .scene
                        .objects
                        .iter()
                        .find(|o| o.name == name)
                        .map(|o| {
                            Vec3::new(
                                o.transform.m[0][3],
                                o.transform.m[1][3],
                                o.transform.m[2][3],
                            )
                        })
                        .unwrap_or(Vec3::ZERO);
                    Some(format!(
                        "Moved \"{name}\" by {} mm — origin {} mm.",
                        fmt_tuple(by),
                        fmt_tuple(origin)
                    ))
                } else {
                    Some(format!("Moved {} objects by {} mm.", n, fmt_tuple(by)))
                }
            }
            GizmoMode::Rotate => {
                if drag.applied_deg.abs() < 1e-12 {
                    return None;
                }
                if single {
                    Some(format!(
                        "Rotated \"{name}\" {} deg about {axis_lc}.",
                        fmt_len(drag.applied_deg)
                    ))
                } else {
                    Some(format!(
                        "Rotated {n} objects {} deg about {axis_lc}.",
                        fmt_len(drag.applied_deg)
                    ))
                }
            }
            GizmoMode::Scale => {
                if (drag.applied_factor - 1.0).abs() < 1e-12 {
                    return None;
                }
                let mut factors = [1.0; 3];
                if drag.uniform {
                    factors = [drag.applied_factor; 3];
                } else {
                    let idx = axis_index(drag.axis);
                    factors[idx] = drag.applied_factor;
                }
                if single {
                    if drag.uniform && self.scale_link {
                        return Some(format!(
                            "Scaled \"{name}\" (uniform) — factor {:.2}.",
                            drag.applied_factor
                        ));
                    }
                    subset_scale_status(&name, &factors, drag.applied_factor).or_else(|| {
                        let o = self.engine.scene.objects.iter().find(|o| o.name == name)?;
                        let e = o.world_bbox().extents();
                        let ft = format!(
                            "({}, {}, {})",
                            fmt_len(factors[0]),
                            fmt_len(factors[1]),
                            fmt_len(factors[2])
                        );
                        Some(format!(
                            "Scaled \"{name}\" by {ft} — bbox {} × {} × {} mm.",
                            fmt_len(e.x),
                            fmt_len(e.y),
                            fmt_len(e.z)
                        ))
                    })
                } else {
                    let ft = format!(
                        "({}, {}, {})",
                        fmt_len(factors[0]),
                        fmt_len(factors[1]),
                        fmt_len(factors[2])
                    );
                    Some(format!("Scaled {n} objects by {ft}."))
                }
            }
        }
    }

    // ---- dialogs ----------------------------------------------------------

    /// Draw the active dialog inside a modal; returns true to keep it open.
    fn show_dialog(&mut self, ctx: &egui::Context, dlg: &mut Dialog) -> bool {
        let title: String = match dlg {
            Dialog::ImportStl(_) => "Import STL — units".to_string(),
            Dialog::RepairReport(d) => d.title.clone(),
            Dialog::Export(_) => "Export".to_string(),
            Dialog::Cut(_) => "Cut".to_string(),
            Dialog::Hollow(_) => "Hollow".to_string(),
            Dialog::Simplify(_) => "Simplify".to_string(),
            Dialog::Emboss(_) => "Emboss".to_string(),
            Dialog::Lithophane(_) => "Image to Lithophane".to_string(),
            Dialog::About => "About Fettle".to_string(),
            Dialog::Preferences => "Preferences".to_string(),
            Dialog::KeyboardShortcuts => "Keyboard shortcuts".to_string(),
            Dialog::SaveChanges(_) => "Save changes?".to_string(),
        };
        let viewport = ctx.content_rect();
        let width = dialog_width(dlg).min((viewport.width() - 24.0).max(240.0));
        let inner_w = width - 32.0;
        let modal_max_h = dialog_modal_max_height(viewport.height());
        let body_max_h = dialog_body_max_height(viewport.height());
        let focus_first = self.dialog_focus_title.as_deref() != Some(title.as_str());
        if focus_first {
            self.dialog_focus_title = Some(title.clone());
        }
        let modal_id = egui::Id::unique("fettle_modal");
        let mut layout_key = dialog_layout_key(dlg, viewport.width(), viewport.height());
        if matches!(dlg, Dialog::Export(_)) {
            // Export content height depends on the selection/watertightness
            // state shown in the warning/empty-scope lines; scene changes
            // (e.g. Repair first) must re-measure the modal.
            let mut hsh = std::collections::hash_map::DefaultHasher::new();
            use std::hash::{Hash, Hasher};
            layout_key.hash(&mut hsh);
            self.scene_version.hash(&mut hsh);
            self.engine.scene.selection.len().hash(&mut hsh);
            layout_key = hsh.finish();
        }
        if matches!(dlg, Dialog::Preferences) {
            let idx = NavPreset::ALL
                .iter()
                .position(|p| *p == self.navigation_preset)
                .unwrap_or(0) as u64;
            layout_key ^= (idx + 1) << 48;
        }
        let layout_changed = self.dialog_layout_key != Some(layout_key);
        self.dialog_layout_key = Some(layout_key);
        if !layout_changed && let Some(id) = self.dialog_error_focus.take() {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        let mut keep = true;
        let mut close_after = false;
        let mut modal = egui::Modal::new(modal_id).frame(
            egui::Frame::new()
                .fill(theme::PANEL_BG)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(egui::CornerRadius::same(10))
                // 16 px horizontal visual padding and 16 px vertical visual
                // padding including the 1 px frame stroke (15 + 1), so the
                // outer modal height obeys the D-F11-2 chrome budget exactly.
                .inner_margin(egui::Margin::symmetric(16, 15))
                .shadow(egui::Shadow::NONE),
        );
        // During the sizing pass, use the full viewport-capped modal height as
        // the measurement bound: the body ScrollArea has an explicit max_height
        // and the header/footer are fixed, so one invisible sizing frame gives
        // the exact content height; the next visible frame is already correct.
        modal.area = modal
            .area
            .default_size(Vec2::new(width, modal_max_h))
            .sizing_pass(layout_changed);
        modal
            .show(ctx, |ui| {
            ui.set_width(inner_w);
            ui.set_min_width(inner_w);
            ui.set_max_width(inner_w);
            ui.allocate_ui_with_layout(
                Vec2::new(inner_w, 24.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(theme::dialog_title(&title));
                },
            );
            ui.separator();
            ui.add_space(8.0);
            // Shared body/footer state: the action rows render after the
            // ScrollArea (D-F11-1), so IDs and derived state live here.
            let mut submit_on_enter = false;
            let hollow_id = egui::Id::unique("dlg_hollow_thickness");
            let ratio_id = egui::Id::unique("dlg_simplify_ratio");
            let target_id = egui::Id::unique("dlg_simplify_target");
            let emboss_text = egui::Id::unique("dlg_emboss_text");
            let emboss_font = egui::Id::unique("dlg_emboss_font");
            let emboss_size = egui::Id::unique("dlg_emboss_size");
            let emboss_depth = egui::Id::unique("dlg_emboss_depth");
            let mut export_empty_scope = false;
            let mut export_watertight = true;
            let mut export_non_wt: Vec<String> = Vec::new();
            egui::ScrollArea::vertical()
                .id_salt(("fettle_dialog_body", dialog_kind_id(dlg)))
                .max_height(body_max_h)
                .auto_shrink([false, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .show(ui, |ui| {
            ui.set_width(inner_w);
            match dlg {
                Dialog::ImportStl(d) => {
                    ui.label("STL files carry no units; millimetres is the default. Change Units if the model imports at the wrong scale.");
                    ui.horizontal(|ui| {
                        ui.label("Units");
                        for u in ["mm", "cm", "in"] {
                            ui.radio_value(&mut d.units, u.to_string(), u);
                        }
                    });
                    ui.checkbox(&mut d.repair_after, "Repair after import");
                }
                Dialog::RepairReport(d) => {
                    if !d.before.is_empty() || !d.after.is_empty() {
                        if !d.before.is_empty() {
                            ui.label(&d.before);
                        }
                        if !d.after.is_empty() {
                            ui.label(&d.after);
                        }
                        ui.separator();
                    }
                    for line in &d.items {
                        ui.label(line);
                    }
                    ui.separator();
                    ui.label(RichText::new(&d.result).strong());
                }
                Dialog::Export(d) => {
                    let has_selection = !self.engine.scene.selection.is_empty();
                    let mut file_name_id = None;
                    ui.horizontal(|ui| {
                        let l = ui.label("File name");
                        let r = ui.add(egui::TextEdit::singleline(&mut d.file_name).desired_width(220.0));
                        let r = r.labelled_by(l.id);
                        file_name_id = Some(r.id);
                        if focus_first {
                            ui.memory_mut(|m| m.request_focus(r.id));
                        }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit_on_enter = true;
                        }
                        if ui.button("Browse…").clicked()
                            && let Some(p) = self.file_dialog.pick_save("Export", &d.file_name, &["stl", "obj", "3mf", "obj", "ply"])
                        {
                            if let Some(name) = Path::new(&p).file_name().and_then(|s| s.to_str()) {
                                d.file_name = name.to_string();
                            }
                            if let Some(parent) = Path::new(&p).parent() {
                                d.browse_dir = parent.to_string_lossy().into_owned();
                            }
                        }
                    });
                    // D-F10-1: the resolved folder is visible in every Export
                    // state and comes from the same resolver try_export uses.
                    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                    let destination = resolve_export_destination(d, &self.project_dir, &cwd);
                    ui.horizontal(|ui| {
                        ui.label("Save to");
                        let shown = truncate_export_folder(ui, &destination.folder_display);
                        let r = ui.add(
                            egui::Label::new(RichText::new(shown).color(theme::TEXT_PRIMARY))
                                .selectable(false)
                                .sense(Sense::CLICK)
                                .wrap_mode(egui::TextWrapMode::Extend),
                        );
                        // Read-only text adds no focus stop; a click on it is a
                        // no-op and must not pull focus off File name.
                        if r.clicked()
                            && let Some(id) = file_name_id
                        {
                            ui.memory_mut(|m| m.request_focus(id));
                        }
                        // The visible label may be middle-truncated; the full
                        // resolved folder stays the accessible name + tooltip.
                        let full = destination.folder_display.clone();
                        r.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Label, true, full.clone())
                        });
                        r.on_hover_text(&destination.folder_display);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Format");
                        for f in ["STL", "OBJ", "3MF"] {
                            if ui.radio_value(&mut d.format, f.to_string(), f).changed() {
                                let base = d.file_name.rsplit_once('.').map(|(b, _)| b).unwrap_or(&d.file_name).to_string();
                                d.file_name = format!("{}.{}", base, f.to_ascii_lowercase());
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Units");
                        for u in ["mm", "cm", "in"] {
                            ui.radio_value(&mut d.units, u.to_string(), u);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Scope");
                        ui.add_enabled_ui(has_selection, |ui| {
                            ui.radio_value(&mut d.scope_all, false, "Selection");
                        });
                        ui.radio_value(&mut d.scope_all, true, "All visible");
                    });
                    let scope_flag = d.scope_all || !has_selection;
                    let scope_names: Vec<String> = self
                        .export_scope_objects(scope_flag)
                        .iter()
                        .map(|o| o.name.clone())
                        .collect();
                    let scope_non_wt: Vec<String> = self
                        .export_scope_objects(scope_flag)
                        .iter()
                        .filter(|o| !self.world_watertight(o))
                        .map(|o| o.name.clone())
                        .collect();
                    let empty_scope = scope_names.is_empty();
                    let wt = !empty_scope && scope_non_wt.is_empty();
                    export_empty_scope = empty_scope;
                    export_watertight = wt;
                    export_non_wt = scope_non_wt;
                    ui.separator();
                    if empty_scope {
                        ui.label("Nothing to export — the scene is empty.");
                    }
                    if !empty_scope && !wt {
                        ui.label(RichText::new("Warning: the model is not watertight — slicers may fail or produce bad prints.").color(Color32::from_rgb(240, 150, 80)));
                    }
                    if !d.error.is_empty() {
                        dialog_error_label(ui, &d.error);
                    }
                }
                Dialog::Cut(d) => {
                    ui.horizontal(|ui| {
                        ui.label("Plane");
                        for p in ["X", "Y", "Z", "Custom"] {
                            ui.radio_value(&mut d.plane, p.to_string(), p);
                        }
                    });
                    if d.plane == "Custom" {
                        for (lab, field) in [("Normal X", &mut d.nx), ("Normal Y", &mut d.ny), ("Normal Z", &mut d.nz), ("Point X (mm)", &mut d.px), ("Point Y (mm)", &mut d.py), ("Point Z (mm)", &mut d.pz)] {
                            ui.horizontal(|ui| {
                                let l = ui.label(lab);
                                let r = ui.add(egui::TextEdit::singleline(field).desired_width(90.0));
                                let r = r.labelled_by(l.id);
                                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    submit_on_enter = true;
                                }
                            });
                        }
                    } else {
                        ui.horizontal(|ui| {
                            let l = ui.label("Position (mm)");
                            let r = ui.add(egui::TextEdit::singleline(&mut d.position).desired_width(90.0));
                            let r = r.labelled_by(l.id);
                            if focus_first {
                                ui.memory_mut(|m| m.request_focus(r.id));
                            }
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                submit_on_enter = true;
                            }
                        });
                        let pos = parse_f64(&d.position).unwrap_or(0.0);
                        let mut v = pos as f32;
                        let slider = ui.add(egui::Slider::new(&mut v, (pos as f32 - 100.0)..=(pos as f32 + 100.0)).text("Position slider"));
                        if slider.changed() {
                            d.position = fmt_len(v as f64);
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label("Keep");
                        for k in ["Top", "Bottom", "Both"] {
                            ui.radio_value(&mut d.keep, k.to_string(), k);
                        }
                    });
                    ui.label("Top is the side the plane normal points to (+Z for Z cuts).");
                    ui.label(theme::secondary("Preview updates as you drag."));
                    if !d.error.is_empty() {
                        dialog_error_label(ui, &d.error);
                    }
                }
                Dialog::Hollow(d) => {
                    let l = ui.label("Wall thickness (mm)");
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut d.thickness)
                            .id(hollow_id)
                            .desired_width(90.0),
                    );
                    let r = r.labelled_by(l.id);
                    if focus_first {
                        ui.memory_mut(|m| m.request_focus(r.id));
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit_on_enter = true;
                    }
                    if !d.error.is_empty() {
                        ui.painter().rect_stroke(
                            r.rect.expand(1.0),
                            egui::CornerRadius::same(4),
                            Stroke::new(1.5, theme::ERROR),
                            egui::StrokeKind::Outside,
                        );
                        dialog_error_label(ui, &d.error);
                    }
                    ui.label("Hollowing works inward from the surface. A wall that leaves no cavity is rejected.");
                }
                Dialog::Simplify(d) => {
                    let ratio_err = d.error == "Ratio must be a number between 1 and 99.";
                    let target_err =
                        d.error == "Target triangles must be a whole number of at least 2.";
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        let keep = segmented_button(ui, "Keep ratio", !d.target_mode, 96.0);
                        let target = segmented_button(ui, "Set target", d.target_mode, 96.0);
                        let arrows = keep.has_focus() || target.has_focus();
                        let left = ui.input(|i| i.key_pressed(egui::Key::ArrowLeft));
                        let right = ui.input(|i| i.key_pressed(egui::Key::ArrowRight));
                        if keep.clicked() || (arrows && left) {
                            d.target_mode = false;
                            d.error.clear();
                            self.dialog_error_focus = Some(ratio_id);
                        } else if target.clicked() || (arrows && right) {
                            d.target_mode = true;
                            d.error.clear();
                            self.dialog_error_focus = Some(target_id);
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Current: {} triangles",
                            fmt_int(d.current_tris)
                        ))
                        .size(12.5)
                        .color(theme::TEXT_SECONDARY),
                    );
                    if !d.target_mode {
                        let ratio_label = ui.label(
                            RichText::new("Ratio (%)")
                                .size(theme::BODY_SIZE)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.horizontal(|ui| {
                            let mut ratio = d.ratio.clamp(1.0, 99.0);
                            let slider = ui.add(
                                egui::Slider::new(&mut ratio, 1.0..=99.0).show_value(false),
                            );
                            slider.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::Slider,
                                    true,
                                    "Ratio slider",
                                )
                            });
                            if slider.changed() {
                                d.ratio = ratio;
                                let v = ratio.round();
                                d.ratio_text = if (ratio - v).abs() < 0.05 {
                                    format!("{}", v as i32)
                                } else {
                                    format!("{ratio:.1}")
                                };
                            }
                            let mut rt = d.ratio_text.clone();
                            let r = ui.add_sized(
                                Vec2::new(64.0, 32.0),
                                egui::TextEdit::singleline(&mut rt)
                                    .id(ratio_id)
                                    .align(egui::Align2::RIGHT_CENTER),
                            );
                            let r = r.labelled_by(ratio_label.id);
                            ui.label("%");
                            if r.changed()
                                && let Some(v) = parse_f64(&rt)
                                && (1.0..=99.0).contains(&v)
                            {
                                d.ratio = v as f32;
                            }
                            if rt != d.ratio_text {
                                d.ratio_text = rt;
                            }
                            if ratio_err {
                                ui.painter().rect_stroke(
                                    r.rect.expand(1.0),
                                    egui::CornerRadius::same(4),
                                    Stroke::new(1.5, theme::ERROR),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if focus_first {
                                ui.memory_mut(|m| m.request_focus(r.id));
                            }
                            if r.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                submit_on_enter = true;
                            }
                        });
                        if ratio_err {
                            dialog_error_label(ui, &d.error);
                        }
                    } else {
                        let target_label = ui.label(
                            RichText::new("Target triangles")
                                .size(theme::BODY_SIZE)
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.horizontal(|ui| {
                            let r = ui.add_sized(
                                Vec2::new(100.0, 32.0),
                                egui::TextEdit::singleline(&mut d.target_text)
                                    .id(target_id)
                                    .align(egui::Align2::RIGHT_CENTER),
                            );
                            let r = r.labelled_by(target_label.id);
                            if target_err {
                                ui.painter().rect_stroke(
                                    r.rect.expand(1.0),
                                    egui::CornerRadius::same(4),
                                    Stroke::new(1.5, theme::ERROR),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if focus_first {
                                ui.memory_mut(|m| m.request_focus(r.id));
                            }
                            if r.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                submit_on_enter = true;
                            }
                        });
                        // Accessible field label via labelled_by is supplied by
                        // the visible "Target triangles" label above; the blank
                        // spacer keeps the field aligned without duplicate text.
                        let target = d.target_text.trim().parse::<usize>().ok();
                        let pct = target
                            .map(|t| {
                                if d.current_tris == 0 {
                                    0
                                } else {
                                    ((t as f64 / d.current_tris as f64) * 100.0)
                                        .round()
                                        .clamp(0.0, 100.0) as i32
                                }
                            })
                            .unwrap_or(0);
                        ui.label(theme::small_muted(format!("≈ {pct}% of current")));
                        ui.label(theme::small_muted(format!(
                            "{} → {} triangles",
                            fmt_int(d.current_tris),
                            fmt_int(target.unwrap_or(0))
                        )));
                        if target_err {
                            dialog_error_label(ui, &d.error);
                        }
                    }
                    if !d.error.is_empty() && !ratio_err && !target_err {
                        dialog_error_label(ui, &d.error);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(460.0, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(460.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "Simplification must stay watertight with volume change at or below 1%.",
                                    )
                                    .size(theme::SMALL_SIZE)
                                    .color(theme::TEXT_SECONDARY),
                                )
                                .wrap()
                                .selectable(false),
                            );
                        },
                    );
                }
                Dialog::Emboss(d) => {
                    let err_field = if d.error.is_empty() {
                        None
                    } else if d.error.starts_with("Cannot read font") {
                        Some(emboss_font)
                    } else if d.error.starts_with("Size") {
                        Some(emboss_size)
                    } else if d.error.starts_with("Depth") {
                        Some(emboss_depth)
                    } else {
                        Some(emboss_text)
                    };
                    let err_paint = |ui: &egui::Ui, r: &egui::Response, id: egui::Id| {
                        if err_field == Some(id) {
                            ui.painter().rect_stroke(
                                r.rect.expand(1.0),
                                egui::CornerRadius::same(4),
                                Stroke::new(1.5, theme::ERROR),
                                egui::StrokeKind::Outside,
                            );
                        }
                    };
                    ui.horizontal(|ui| {
                        let l = ui.label("Text");
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut d.text)
                                .id(emboss_text)
                                .desired_width(220.0),
                        );
                        let r = r.labelled_by(l.id);
                        err_paint(ui, &r, emboss_text);
                        if focus_first {
                            ui.memory_mut(|m| m.request_focus(r.id));
                        }
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit_on_enter = true;
                        }
                    });
                    if err_field == Some(emboss_text) {
                        dialog_error_label(ui, &d.error);
                    }
                    ui.horizontal(|ui| {
                        let l = ui.label("Font file");
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut d.font)
                                .id(emboss_font)
                                .desired_width(260.0),
                        );
                        let r = r.labelled_by(l.id);
                        err_paint(ui, &r, emboss_font);
                        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit_on_enter = true;
                        }
                        if ui.button("Browse…").clicked()
                            && let Some(p) = self.file_dialog.pick_file("Font", &["ttf", "otf"])
                        {
                            d.font = p;
                        }
                    });
                    if err_field == Some(emboss_font) {
                        dialog_error_label(ui, &d.error);
                    }
                    for (lab, field, fid) in [
                        ("Size (mm)", &mut d.size, emboss_size),
                        ("Depth (mm)", &mut d.depth, emboss_depth),
                    ] {
                        let err_msg = if err_field == Some(fid) {
                            Some(d.error.clone())
                        } else {
                            None
                        };
                        ui.horizontal(|ui| {
                            let l = ui.label(lab);
                            let r = ui.add(
                                egui::TextEdit::singleline(field)
                                    .id(fid)
                                    .desired_width(90.0),
                            );
                            let r = r.labelled_by(l.id);
                            err_paint(ui, &r, fid);
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                submit_on_enter = true;
                            }
                        });
                        if let Some(msg) = err_msg {
                            dialog_error_label(ui, &msg);
                        }
                    }
                    ui.label("Size is the font em size in millimetres; glyphs scale proportionally.");
                    ui.horizontal(|ui| {
                        ui.label("Mode");
                        ui.radio_value(&mut d.raised, true, "Raised");
                        ui.radio_value(&mut d.raised, false, "Engraved");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Face");
                        for f in ["Top", "Bottom", "Left", "Right", "Front", "Back"] {
                            ui.radio_value(&mut d.face, f.to_string(), f);
                        }
                    });
                    ui.label("Top = +Z, Bottom = −Z, Left = −X, Right = +X, Front = +Y, Back = −Y.");
                }
                Dialog::Lithophane(d) => {
                    ui.horizontal(|ui| {
                        let l = ui.label("Image file");
                        let r = ui.add(egui::TextEdit::singleline(&mut d.image).desired_width(250.0));
                        let r = r.labelled_by(l.id);
                        if focus_first {
                            ui.memory_mut(|m| m.request_focus(r.id));
                        }
                        if ui.button("Browse…").clicked()
                            && let Some(p) = self.file_dialog.pick_file("Image", &["png"])
                        {
                            d.image = p;
                        }
                    });
                    for (lab, field) in [
                        ("Width (mm)", &mut d.width),
                        ("Height (mm)", &mut d.height),
                        ("Min thickness (mm)", &mut d.min_t),
                        ("Max thickness (mm)", &mut d.max_t),
                        ("Resolution (mm)", &mut d.resolution),
                    ] {
                        ui.horizontal(|ui| {
                            let l = ui.label(lab);
                            let r = ui.add(egui::TextEdit::singleline(field).desired_width(90.0));
                            r.labelled_by(l.id);
                        });
                    }
                    ui.checkbox(&mut d.invert, "Invert");
                    ui.label("Lighter pixels print thinner; the model sits on the print bed.");
                    if !d.error.is_empty() {
                        dialog_error_label(ui, &d.error);
                    }
                }
                Dialog::Preferences => {
                    let mut chosen = self.navigation_preset;
                    ui.label(
                        RichText::new("Navigation")
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.horizontal(|ui| {
                        let _l = ui.label(theme::secondary("Navigation preset"));
                        let resp = egui::ComboBox::from_id_salt("nav_preset_combo")
                            .width(180.0)
                            .selected_text(chosen.label())
                            .show_ui(ui, |ui| {
                                for p in NavPreset::ALL {
                                    if ui
                                        .selectable_value(&mut chosen, p, p.label())
                                        .clicked()
                                    {
                                        ui.close();
                                    }
                                }
                            })
                            .response;
                        resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::ComboBox,
                                true,
                                chosen.label(),
                            )
                        });
                        if focus_first {
                            ui.memory_mut(|m| m.request_focus(resp.id));
                        }
                    });
                    if chosen != self.navigation_preset {
                        self.set_navigation_preset(chosen);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(440.0, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(440.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(chosen.describe())
                                        .size(12.5)
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .wrap()
                                .selectable(false),
                            );
                        },
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("Camera")
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    let mut invert = self.invert_pan;
                    if ui
                        .checkbox(
                            &mut invert,
                            "Invert vertical camera motion (pan & orbit)",
                        )
                        .on_hover_text(
                            "When on, vertical pan and orbit are inverted in every preset; zoom is unaffected.",
                        )
                        .changed()
                    {
                        self.set_invert_pan(invert);
                    }
                    ui.label(theme::small_muted("Applies immediately."));
                }
                Dialog::KeyboardShortcuts => {
                    ui.set_min_width(480.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.spacing_mut().interact_size.y = 20.0;
                    ui.horizontal(|ui| {
                        ui.set_min_height(20.0);
                        ui.spacing_mut().item_spacing.x = 16.0;
                        ui.add_sized(
                            [200.0, 18.0],
                            egui::Label::new(
                                RichText::new("Shortcut")
                                    .size(12.0)
                                    .strong()
                                    .color(theme::TEXT_SECONDARY),
                            )
                            .selectable(false),
                        );
                        ui.label(
                            RichText::new("Action")
                                .size(12.0)
                                .strong()
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                    ui.separator();
                    for (shortcut, action) in SHORTCUT_ROWS {
                        ui.horizontal(|ui| {
                            ui.set_min_height(20.0);
                            ui.spacing_mut().item_spacing.x = 16.0;
                            ui.add_sized(
                                [200.0, 20.0],
                                egui::Label::new(
                                    RichText::new(shortcut)
                                        .size(12.5)
                                        .monospace()
                                        .color(theme::TEXT_PRIMARY),
                                )
                                .selectable(false),
                            );
                            ui.label(
                                RichText::new(action)
                                    .size(theme::BODY_SIZE)
                                    .color(theme::TEXT_SECONDARY),
                            );
                        });
                    }
                }
                Dialog::About => {
                    if self.about_icon.is_none()
                        && let Ok(img) =
                            image::load_from_memory(include_bytes!("../../../assets/icon-256.png"))
                    {
                        let rgba = img.to_rgba8();
                        let (w, h) = rgba.dimensions();
                        let cimg = egui::ColorImage::from_rgba_unmultiplied(
                            [w as usize, h as usize],
                            rgba.as_raw(),
                        );
                        self.about_icon = Some(ui.ctx().load_texture(
                            "fettle-about-icon",
                            cimg,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                    ui.horizontal(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        if let Some(tex) = &self.about_icon {
                            ui.painter().image(
                                tex.id(),
                                icon_rect,
                                egui::Rect::from_min_max(
                                    egui::pos2(0.0, 0.0),
                                    egui::pos2(1.0, 1.0),
                                ),
                                Color32::WHITE,
                            );
                        } else {
                            let p = ui.painter_at(icon_rect);
                            p.rect_filled(
                                icon_rect,
                                egui::CornerRadius::same(12),
                                theme::ACCENT,
                            );
                            p.text(
                                icon_rect.center(),
                                Align2::CENTER_CENTER,
                                "F",
                                egui::FontId::proportional(36.0),
                                theme::ACCENT_ON,
                            );
                        }
                        ui.add_space(16.0);
                        ui.vertical(|ui| {
                            ui.label(theme::panel_title("Fettle"));
                            ui.label(
                                RichText::new(format!(
                                    "Version {} (commit {})",
                                    APP_VERSION, GIT_SHA
                                ))
                                .size(theme::SMALL_SIZE)
                                .color(theme::TEXT_SECONDARY),
                            );
                            ui.label(
                                RichText::new("Repair. Reshape. Print.")
                                    .size(theme::BODY_SIZE)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.allocate_ui_with_layout(
                                Vec2::new(360.0, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(360.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(
                                                "Open-source software for fixing, combining, and editing 3D-printable models.",
                                            )
                                            .size(12.5)
                                            .color(theme::TEXT_SECONDARY),
                                        )
                                        .wrap()
                                        .selectable(false),
                                    );
                                },
                            );
                        });
                    });
                    ui.add_space(16.0);
                    let link = ui.add(
                        egui::Label::new(
                            RichText::new("MIT License")
                                .size(theme::BODY_SIZE)
                                .color(theme::ACCENT)
                                .underline(),
                        )
                        .sense(Sense::click())
                        .selectable(false),
                    );
                    link.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Link, true, "MIT License")
                    });
                    if link.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if link.clicked() {
                        open_external_url(LICENSE_URL);
                    }
                    ui.label(theme::small_muted("Copyright © 2026 Fettle contributors"));
                }
                Dialog::SaveChanges(_) => {
                    ui.label("You have unsaved changes. Save them before continuing?");
                }
            }
                });
            // Fixed action footer, outside the ScrollArea (D-F11-1): body
            // content can never push the buttons out of the modal.
            match dlg {
                Dialog::ImportStl(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Import", true).clicked() {
                            let paths = d.paths.clone();
                            let units = d.units.clone();
                            let repair = d.repair_after;
                            self.dialog = None;
                            close_after = true;
                            self.perform_import(paths, &units, repair);
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.pending_drop_note = None;
                            self.pending_drop_followup = None;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::RepairReport(d) => {
                    let busy_now = self.busy.is_some();
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Close", true).clicked() {
                            if d.error {
                                if let Some(s) = d.items.first() {
                                    self.set_status(s.clone(), true);
                                }
                            } else if let Some(m) = &d.result.strip_prefix("Result: ") {
                                self.set_status(format!("Result: {}", m), false);
                            }
                            self.dialog = None;
                            close_after = true;
                        }
                        if d.deep_offer
                            && dialog_secondary_button_enabled(
                                ui,
                                "Try deep repair (slower)",
                                !busy_now,
                            )
                            .clicked()
                            && let Some(name) = d.target_name.clone()
                        {
                            // Dialog stays open and re-renders in place when
                            // the background deep repair completes.
                            self.start_async_repair(name, true, 5, 600.0);
                        }
                    });
                }
                Dialog::Export(d) => match (export_empty_scope, export_watertight) {
                    (true, _) => {
                        dialog_row(ui, |ui| {
                            dialog_primary_button(ui, "Export", false);
                            if dialog_secondary_button(ui, "Cancel").clicked() {
                                self.dialog = None;
                                close_after = true;
                                self.set_status("Cancelled. Scene unchanged.", false);
                            }
                        });
                    }
                    (false, false) => {
                        dialog_row(ui, |ui| {
                            if dialog_secondary_button(ui, "Repair first").clicked() {
                                let names: Vec<String> = export_non_wt.clone();
                                for name in &names {
                                    let _ = self.engine.execute(&Command::Repair { targets: Some(vec![name.clone()]), thickness_mm: 0.8 });
                                }
                                self.dirty = true;
                                self.sync_after_change();
                                let scope_flag2 = d.scope_all || !self.engine.scene.selection.is_empty();
                                let remaining: usize = self
                                    .export_scope_objects(scope_flag2)
                                    .iter()
                                    .filter(|o| !self.world_watertight(o))
                                    .count();
                                if remaining == 0 {
                                    self.set_status("Repaired — ready to export.", false);
                                } else {
                                    self.set_status(format!("Repair left {remaining} issue(s) remaining; the export is still not watertight."), false);
                                }
                            }
                            if (dialog_primary_button(ui, "Export anyway", true).clicked() || submit_on_enter)
                                && self.try_export(d, true)
                            {
                                self.dialog = None;
                                close_after = true;
                            }
                            if dialog_secondary_button(ui, "Cancel").clicked() {
                                self.dialog = None;
                                close_after = true;
                                self.set_status("Cancelled. Scene unchanged.", false);
                            }
                        });
                    }
                    (false, true) => {
                        dialog_row(ui, |ui| {
                            if (dialog_primary_button(ui, "Export", true).clicked() || submit_on_enter)
                                && self.try_export(d, false)
                            {
                                self.dialog = None;
                                close_after = true;
                            }
                            if dialog_secondary_button(ui, "Cancel").clicked() {
                                self.dialog = None;
                                close_after = true;
                                self.set_status("Cancelled. Scene unchanged.", false);
                            }
                        });
                    }
                },
                Dialog::Cut(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Cut", true).clicked() || submit_on_enter {
                            let plane = if d.plane == "Custom" {
                                match (parse_f64(&d.nx), parse_f64(&d.ny), parse_f64(&d.nz), parse_f64(&d.px), parse_f64(&d.py), parse_f64(&d.pz)) {
                                    (Some(nx), Some(ny), Some(nz), Some(px), Some(py), Some(pz)) => {
                                        let n = Vec3::new(nx, ny, nz);
                                        if n.length() < 1e-9 {
                                            d.error = "Normal must be a non-zero vector.".into();
                                            None
                                        } else {
                                            Some(PlaneSpec::PointNormal { point: Vec3::new(px, py, pz), normal: n })
                                        }
                                    }
                                    _ => { d.error = "Position must be a number.".into(); None }
                                }
                            } else {
                                match parse_f64(&d.position) {
                                    Some(pos) => Some(PlaneSpec::Axis { axis: d.plane.to_ascii_lowercase(), offset_mm: pos }),
                                    None => { d.error = "Position must be a number.".into(); None }
                                }
                            };
                            if let Some(pl) = plane {
                                let tris = self.selected_primary_tris();
                                match self.dispatch_command(
                                    Command::Cut {
                                        plane: pl,
                                        keep: d.keep.to_ascii_lowercase(),
                                        target: None,
                                    },
                                    BusyKind::Cut,
                                    "Cutting",
                                    tris,
                                ) {
                                    Ok(_) => { self.dialog = None; close_after = true; }
                                    Err(e) => { d.error = e; }
                                }
                            }
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::Hollow(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Hollow", true).clicked() || submit_on_enter {
                            match parse_f64(&d.thickness) {
                                Some(t) if t > 0.0 => {
                                    let tris = self.selected_primary_tris();
                                    match self.dispatch_command(
                                        Command::Hollow { thickness_mm: t, target: None },
                                        BusyKind::Hollow,
                                        "Hollowing",
                                        tris,
                                    ) {
                                        Ok(_) => { self.dialog = None; close_after = true; }
                                        Err(e) => {
                                            d.error = e;
                                            self.dialog_error_focus = Some(hollow_id);
                                        }
                                    }
                                },
                                _ => {
                                    d.error = "Wall thickness must be a positive number.".into();
                                    self.dialog_error_focus = Some(hollow_id);
                                    self.set_status(d.error.clone(), true);
                                }
                            }
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::Simplify(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Simplify", true).clicked() || submit_on_enter {
                            d.error.clear();
                            if d.target_mode {
                                match d.target_text.trim().parse::<usize>() {
                                    Ok(n) if n >= 2 => {
                                        let tris = self.selected_primary_tris();
                                        match self.dispatch_command(
                                            Command::Simplify { spec: SimplifySpec::Target(n), target: None },
                                            BusyKind::Simplify,
                                            "Simplifying",
                                            tris,
                                        ) {
                                            Ok(_) => { self.dialog = None; close_after = true; }
                                            Err(e) => { d.error = e; }
                                        }
                                    }
                                    _ => {
                                        d.error = "Target triangles must be a whole number of at least 2.".into();
                                        self.dialog_error_focus = Some(target_id);
                                        self.set_status(d.error.clone(), true);
                                    }
                                }
                            } else {
                                match parse_f64(&d.ratio_text) {
                                    Some(v) if (1.0..=99.0).contains(&v) => {
                                        let tris = self.selected_primary_tris();
                                        match self.dispatch_command(
                                            Command::Simplify { spec: SimplifySpec::Ratio(v / 100.0), target: None },
                                            BusyKind::Simplify,
                                            "Simplifying",
                                            tris,
                                        ) {
                                            Ok(_) => { self.dialog = None; close_after = true; }
                                            Err(e) => { d.error = e; }
                                        }
                                    }
                                    _ => {
                                        d.error = "Ratio must be a number between 1 and 99.".into();
                                        self.dialog_error_focus = Some(ratio_id);
                                        self.set_status(d.error.clone(), true);
                                    }
                                }
                            }
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::Emboss(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Apply", true).clicked() || submit_on_enter {
                            d.error.clear();
                            if d.text.trim().is_empty() {
                                d.error = "Enter some text to emboss.".into();
                            } else if parse_f64(&d.size).is_none_or(|v| v <= 0.0) {
                                d.error = "Size must be a positive number.".into();
                            } else if parse_f64(&d.depth).is_none_or(|v| v <= 0.0) {
                                d.error = "Depth must be a positive number.".into();
                            } else if !Path::new(&d.font).is_file() {
                                d.error = format!("Cannot read font \"{}\": no such file. Check the path and try again.", d.font);
                            } else {
                                let size = parse_f64(&d.size).unwrap();
                                let depth = parse_f64(&d.depth).unwrap();
                                let cmd = Command::Emboss {
                                    text: d.text.clone(),
                                    font_path: PathBuf::from(&d.font),
                                    font_display: d.font.clone(),
                                    size_mm: size,
                                    depth_mm: depth,
                                    raised: d.raised,
                                    placement: EmbossPlacement::Named(d.face.to_ascii_lowercase()),
                                    target: None,
                                };
                                let tris = self.selected_primary_tris();
                                match self.dispatch_command(
                                    cmd,
                                    BusyKind::Emboss,
                                    "Embossing",
                                    tris,
                                ) {
                                    Ok(_) => { self.dialog = None; close_after = true; }
                                    Err(e) => { d.error = e; }
                                }
                            }
                            if !d.error.is_empty() && !close_after {
                                self.set_status(d.error.clone(), true);
                                self.dialog_error_focus = Some(if d.error.starts_with("Cannot read font") {
                                    emboss_font
                                } else if d.error.starts_with("Size") {
                                    emboss_size
                                } else if d.error.starts_with("Depth") {
                                    emboss_depth
                                } else {
                                    emboss_text
                                });
                            }
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::Lithophane(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Create", true).clicked() {
                            d.error.clear();
                            let w = parse_f64(&d.width).filter(|v| *v > 0.0);
                            let h = parse_f64(&d.height).filter(|v| *v > 0.0);
                            let min_t = parse_f64(&d.min_t);
                            let max_t = parse_f64(&d.max_t);
                            let res = parse_f64(&d.resolution).filter(|v| *v > 0.0);
                            if w.is_none() {
                                d.error = "Width must be a positive number.".into();
                            } else if h.is_none() {
                                d.error = "Height must be a positive number.".into();
                            } else if min_t.is_none() || max_t.is_none() || max_t <= min_t {
                                d.error = "Max thickness must be greater than min thickness.".into();
                            } else if res.is_none() {
                                d.error = "Resolution must be a positive number.".into();
                            } else if d.image.trim().is_empty() || !Path::new(d.image.trim()).is_file() {
                                d.error = format!("Cannot read image \"{}\": no such file. Check the path and try again.", d.image.trim());
                            } else if let (Some(w), Some(h), Some(min_t), Some(max_t), Some(res)) = (w, h, min_t, max_t, res) {
                                let font_name = d.image.trim().to_string();
                                let cmd = Command::Lithophane {
                                    image_path: PathBuf::from(&font_name),
                                    image_display: font_name.clone(),
                                    width_mm: w,
                                    height_mm: h,
                                    min_thickness_mm: min_t,
                                    max_thickness_mm: max_t,
                                    resolution_mm: res,
                                    invert: d.invert,
                                    name: None,
                                };
                                let out_tris = lithophane_estimated_tris(w, h, res);
                                match self.dispatch_command(
                                    cmd,
                                    BusyKind::Lithophane,
                                    "Creating lithophane",
                                    out_tris,
                                ) {
                                    Ok(_) => { self.dialog = None; close_after = true; }
                                    Err(e) => { d.error = e; }
                                }
                            }
                            if !d.error.is_empty() && !close_after {
                                self.set_status(d.error.clone(), true);
                            }
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
                Dialog::Preferences => {
                    dialog_footer_separator(ui);
                    ui.horizontal(|ui| {
                        if dialog_secondary_button(ui, "Reset to defaults").clicked() {
                            self.set_navigation_preset(NavPreset::Fusion360);
                            self.set_invert_pan(true);
                            self.set_status("Preferences reset to defaults.", false);
                        }
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if dialog_primary_button(ui, "Close", true).clicked() {
                                    self.dialog = None;
                                    close_after = true;
                                }
                            },
                        );
                    });
                }
                Dialog::KeyboardShortcuts => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Close", true).clicked() {
                            self.dialog = None;
                            close_after = true;
                        }
                    });
                }
                Dialog::About => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Close", true).clicked() {
                            self.dialog = None;
                            close_after = true;
                        }
                    });
                }
                Dialog::SaveChanges(d) => {
                    dialog_row(ui, |ui| {
                        if dialog_primary_button(ui, "Save", true).clicked() {
                            let action = d.action.clone();
                            self.dialog = None;
                            close_after = true;
                            // Save via the normal path then apply the action.
                            let prev_dirty = self.dirty;
                            self.dirty = true;
                            self.act_file_save();
                            if self.dirty && prev_dirty {
                                // save failed/cancelled; keep dialog? reopen prompt on failure
                                if !self.status_error {
                                    self.finish_pending_action(action);
                                }
                            } else {
                                self.finish_pending_action(action);
                            }
                        }
                        if dialog_danger_button(ui, "Discard").clicked() {
                            let action = d.action.clone();
                            self.dirty = false;
                            self.dialog = None;
                            close_after = true;
                            self.finish_pending_action(action);
                        }
                        if dialog_secondary_button(ui, "Cancel").clicked() {
                            self.dialog = None;
                            close_after = true;
                            self.set_status("Cancelled. Scene unchanged.", false);
                        }
                    });
                }
            }
            if close_after {
                keep = false;
            }
        });
        keep
    }

    fn finish_pending_action(&mut self, action: PendingFileAction) {
        match action {
            PendingFileAction::New => self.do_file_new(),
            PendingFileAction::Open(p) => self.open_project(&p),
            PendingFileAction::Quit => {
                self.should_close = true;
            }
        }
    }

    // ---- drag-and-drop ----------------------------------------------------

    /// Read raw dropped-file handles for this frame and route real paths to
    /// the shared handler. Non-path payloads / empty paths are skipped; drops
    /// are ignored while a modal dialog is open (D4). Guarded so calling it
    /// from both `show()` and `smoke_step()` processes a frame once.
    fn process_dropped_input(&mut self, ctx: &egui::Context) {
        if self.drop_frame_handled == self.frame_counter {
            return;
        }
        self.drop_frame_handled = self.frame_counter;
        if self.dialog.is_some() {
            return;
        }
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| {
                    let p = f.path();
                    if p.as_os_str().is_empty() {
                        None
                    } else {
                        Some(p.to_string_lossy().into_owned())
                    }
                })
                .collect()
        });
        if !dropped.is_empty() {
            self.handle_dropped_paths(dropped);
        }
    }

    /// Shared drop handler (real window + harness + unit tests).
    ///
    /// D3 semantics: any `.fettle` opens the project (dirty-guard flow);
    /// dropped model files add to the existing scene and import directly in
    /// mm (no units modal); a mixed drop opens the project and skips models
    /// with a status note; unsupported extensions are skipped with one error
    /// listing the first offenders + supported types; first 32 files handled.
    pub fn handle_dropped_paths(&mut self, paths: Vec<String>) {
        if self.dialog.is_some() {
            return;
        }
        let plan = classify_dropped_paths(paths);
        if plan.project.is_none()
            && plan.models.is_empty()
            && plan.unsupported.is_empty()
            && plan.extra_ignored == 0
        {
            return;
        }
        let cap = drop_cap_note(plan.extra_ignored);
        let has_unsupported = !plan.unsupported.is_empty();
        let unsupported = if has_unsupported {
            Some(unsupported_drop_message(&plan.unsupported))
        } else {
            None
        };

        if let Some(project) = plan.project {
            let skipped = plan.models.len();
            let mut note: Option<String> = if skipped > 0 {
                Some(mixed_project_note(skipped))
            } else {
                None
            };
            if let Some(u) = &unsupported {
                match &mut note {
                    Some(n) => {
                        n.push(' ');
                        n.push_str(u);
                    }
                    None => note = Some(u.clone()),
                }
            }
            if !cap.is_empty()
                && let Some(n) = &mut note
            {
                n.push(' ');
                n.push_str(&cap);
            }
            self.pending_drop_note = note;
            self.pending_drop_followup = if self.pending_drop_note.is_none() && !cap.is_empty() {
                Some(PendingDropFollowup {
                    suffix: cap,
                    error: false,
                })
            } else {
                None
            };
            if self.scene_has_unsaved() {
                self.dialog = Some(Dialog::SaveChanges(SaveChangesDlg {
                    action: PendingFileAction::Open(project),
                    error: String::new(),
                }));
            } else {
                self.open_project(&project);
            }
            return;
        }

        let mut suffix_parts: Vec<String> = Vec::new();
        if let Some(u) = &unsupported {
            suffix_parts.push(u.clone());
        }
        if !cap.is_empty() {
            suffix_parts.push(cap.clone());
        }
        let suffix = suffix_parts.join(" ");

        if plan.models.is_empty() {
            if !suffix.is_empty() {
                self.set_status(suffix, true);
            }
            return;
        }

        self.pending_drop_followup = if suffix.is_empty() {
            None
        } else {
            Some(PendingDropFollowup {
                suffix,
                error: has_unsupported,
            })
        };
        self.perform_import(plan.models, "mm", false);
        if self.busy.is_none()
            && let Some(f) = self.pending_drop_followup.take()
        {
            self.apply_drop_followup(&f);
        }
    }

    fn apply_drop_followup(&mut self, f: &PendingDropFollowup) {
        self.status_keep_paths = false;
        let base = self.status.trim().to_string();
        if base.is_empty() {
            self.status = f.suffix.clone();
        } else {
            self.status = format!("{base} {}", f.suffix);
        }
        if f.error {
            self.status_error = true;
            self.error_dismissed = false;
        }
    }

    // ---- smoke / screenshot ----------------------------------------------

    fn smoke_step(&mut self, ctx: &egui::Context) {
        // Shared drop handling (real window + harness both route through show;
        // frame guard makes this a no-op when already processed this frame).
        self.process_dropped_input(ctx);
        let smoke_active = self.should_close || self.smoke_frames.is_some();
        if smoke_active {
            self.smoke_frame_no += 1;
            let target = self.smoke_frames.unwrap_or(0);
            let want_shot = self.screenshot_path.is_some();
            if self.smoke_frame_no >= target && !self.screenshot_sent {
                if want_shot && !self.screenshot_requested {
                    self.screenshot_requested = true;
                    let done = self.screenshot_done.clone();
                    if let Some(path) = self.screenshot_path.clone() {
                        ctx.request_screenshot(move |img| {
                            let _ = viewport::save_color_image_png(&path, &img);
                            done.store(true, Ordering::SeqCst);
                        });
                    }
                    ctx.request_repaint();
                } else if !want_shot || self.screenshot_done.load(Ordering::SeqCst) {
                    self.screenshot_sent = true;
                    self.should_close = true;
                    if self.stats_path.is_some() && !self.stats_written {
                        self.write_stats();
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.request_repaint();
                }
            } else if self.smoke_frame_no < target {
                ctx.request_repaint();
            }
        }
    }
}

/// Bundled DejaVu Sans (`assets/fonts/DejaVuSans.ttf`, DejaVu Fonts license),
/// embedded so the UI glyph fallback and the Emboss dialog default work on
/// every OS without depending on system font paths.
const BUNDLED_DEJAVU_SANS: &[u8] = include_bytes!("../../../assets/fonts/DejaVuSans.ttf");

/// Install DejaVu Sans as a low-priority fallback so symbols used by the UX
/// copy (`▸`, `▾`, `×`, `→`, `−`, `mm³`) always render on every OS, including
/// headless kittest harnesses where system font fallback is off. The font is
/// embedded in the binary (no dependency on `/usr/share/fonts`).
fn install_fallback_font(ctx: &egui::Context) {
    let data = egui::FontData::from_static(BUNDLED_DEJAVU_SANS);
    let families = vec![
        egui::epaint::text::InsertFontFamily {
            family: egui::FontFamily::Proportional,
            priority: egui::epaint::text::FontPriority::Lowest,
        },
        egui::epaint::text::InsertFontFamily {
            family: egui::FontFamily::Monospace,
            priority: egui::epaint::text::FontPriority::Lowest,
        },
    ];
    ctx.add_font(egui::epaint::text::FontInsert::new(
        "dejavu-sans",
        data,
        families,
    ));
}

/// Default font path offered by the Emboss dialog: the first existing font
/// from the platform list, else the bundled DejaVu Sans materialised once in
/// the temp directory (so the dialog is usable out of the box on any OS).
fn default_emboss_font() -> String {
    let candidates = [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/Vera.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/System/Library/Fonts/Supplemental/Verdana.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ];
    for p in candidates {
        if Path::new(p).is_file() {
            return p.to_string();
        }
    }
    let dir = std::env::temp_dir().join("fettle-fonts");
    let path = dir.join("DejaVuSans.ttf");
    if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, BUNDLED_DEJAVU_SANS).is_ok() {
        return path.to_string_lossy().into_owned();
    }
    candidates[0].to_string()
}

impl Drop for FettleApp {
    fn drop(&mut self) {
        if self.stats_path.is_some() && !self.stats_written && !self.stats_records.is_empty() {
            self.write_stats();
        }
    }
}

impl eframe::App for FettleApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        FettleApp::show(self, ui);
    }
}

/// Convenience for tests and main: build an app with a queued file dialog.
pub fn app_with_dialog_paths(paths: &[&str]) -> FettleApp {
    FettleApp::with_options(AppOptions {
        dialog_paths: paths.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    })
}

/// Re-export for kittest harnesses and the binary.
pub use viewport::save_color_image_png as save_screenshot_png;

/// App version string.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Short build-time git SHA for the About dialog (fallback: "unknown").
pub const GIT_SHA: &str = match option_env!("FETTLE_GIT_SHA") {
    Some(s) => s,
    None => "unknown",
};

// Keep imports used by public API and future helpers.
pub use viewport::PerfReport as ViewportPerfReport;

/// Run a scripted P3-C-style op sequence through the same engine commands and
/// return the resulting digest (useful for equivalence checks in tests).
pub fn run_command_sequence(app: &mut FettleApp, cmds: &[Command]) -> String {
    for c in cmds {
        let _ = app.engine.execute(c);
    }
    app.engine.scene.digest()
}

#[allow(dead_code)]
fn _keep_imports_used(_: Option<PerfReport>, _: Option<Mat4>) {}

pub use viewport::pick as pick_object;
pub use viewport::run_perf;

#[cfg(test)]
mod phase33_scale_link_tests {
    use super::*;

    #[test]
    fn linked_scale_preserves_ratios_with_same_factor() {
        // Object at (2, 1, 1): linked edit X 2.0 -> 4.0 applies factor 2 to all.
        let (factors, result) =
            scale_field_apply([2.0, 1.0, 1.0], 0, 4.0, true).expect("valid linked edit");
        assert_eq!(factors, [2.0, 2.0, 2.0]);
        assert_eq!(result, [4.0, 2.0, 2.0]);
        // Ratios preserved: 4:2:2 == 2:1:1.
        assert!((result[0] / result[1] - 2.0).abs() < 1e-12);
        assert!((result[1] / result[2] - 1.0).abs() < 1e-12);
        // Editing Y 2.0 -> 5.0 (current Y=1.0) applies factor 5 to all.
        let (factors, result) =
            scale_field_apply([2.0, 1.0, 1.0], 1, 5.0, true).expect("valid linked Y");
        assert_eq!(factors, [5.0, 5.0, 5.0]);
        assert_eq!(result, [10.0, 5.0, 5.0]);
    }

    #[test]
    fn unlinked_scale_scales_only_the_edited_axis() {
        let (factors, result) =
            scale_field_apply([2.0, 1.0, 1.0], 0, 4.0, false).expect("valid unlinked edit");
        assert_eq!(factors, [2.0, 1.0, 1.0]);
        assert_eq!(result, [4.0, 1.0, 1.0]);
        let (factors, result) =
            scale_field_apply([1.0, 3.0, 1.0], 2, 0.5, false).expect("valid unlinked Z");
        assert_eq!(factors, [1.0, 1.0, 0.5]);
        assert_eq!(result, [1.0, 3.0, 0.5]);
    }

    #[test]
    fn scale_field_rejects_invalid_and_zero_current_axis() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let e = scale_field_apply([2.0, 1.0, 1.0], 0, bad, true).unwrap_err();
            assert_eq!(e, "Scale factors must be positive numbers.");
        }
        // Zero current axis must reject cleanly (no division/NaN).
        for cur in [0.0, 1e-13, f64::NAN] {
            let e = scale_field_apply([cur, 1.0, 1.0], 0, 2.0, true).unwrap_err();
            assert_eq!(e, "Scale factors must be positive numbers.");
        }
        // Out-of-range axis index is rejected too.
        assert!(scale_field_apply([1.0; 3], 3, 2.0, false).is_err());
    }
}

#[cfg(test)]
mod phase34_drop_tests {
    use super::*;

    #[test]
    fn classification_is_case_insensitive_and_caps_at_32() {
        let paths = vec![
            "/tmp/a.STL".to_string(),
            "/tmp/B.Obj".to_string(),
            "/tmp/c.PlY".to_string(),
            "/tmp/d.3MF".to_string(),
            "/tmp/E.FETTLE".to_string(),
            "/tmp/notes.txt".to_string(),
            "".to_string(),
        ];
        let p = classify_dropped_paths(paths);
        assert_eq!(p.project.as_deref(), Some("/tmp/E.FETTLE"));
        assert_eq!(p.models.len(), 4);
        assert_eq!(p.unsupported, vec!["notes.txt".to_string()]);
        assert_eq!(p.extra_ignored, 0);

        let mut many: Vec<String> = (0..34).map(|i| format!("/tmp/m{i}.stl")).collect();
        many.insert(0, "".to_string());
        let p = classify_dropped_paths(many);
        assert_eq!(p.models.len(), 32);
        assert_eq!(p.extra_ignored, 2);
        assert!(p.project.is_none());
        assert!(p.unsupported.is_empty());
        assert_eq!(p.models[0], "/tmp/m0.stl");
        assert_eq!(p.models[31], "/tmp/m31.stl");
    }

    #[test]
    fn mixed_classification_keeps_first_project_and_counts_models() {
        let p = classify_dropped_paths(vec![
            "/x/one.fettle".to_string(),
            "/x/m1.stl".to_string(),
            "/x/two.fettle".to_string(),
            "/x/m2.obj".to_string(),
        ]);
        assert_eq!(p.project.as_deref(), Some("/x/one.fettle"));
        assert_eq!(
            p.models,
            vec!["/x/m1.stl".to_string(), "/x/m2.obj".to_string()]
        );
        assert_eq!(
            mixed_project_note(2),
            "Project opened — 2 dropped model files skipped."
        );
        assert_eq!(
            mixed_project_note(1),
            "Project opened — 1 dropped model files skipped."
        );
    }

    #[test]
    fn unsupported_message_names_first_and_cap_note_is_exact() {
        let msg = unsupported_drop_message(&["notes.txt".to_string(), "b.xyz".to_string()]);
        assert_eq!(
            msg,
            "Unsupported file: notes.txt (supported: .stl, .obj, .ply, .3mf, .fettle)."
        );
        assert_eq!(
            drop_cap_note(8),
            "8 more files ignored (32-file drop limit)."
        );
        assert_eq!(drop_cap_note(0), "");
    }

    #[test]
    fn handler_ignores_modal_empty_and_unsupported_without_scene_change() {
        let mut app = FettleApp::with_options(AppOptions::default());
        let before = app.engine.scene.digest();
        app.handle_dropped_paths(vec![]);
        app.handle_dropped_paths(vec!["".to_string()]);
        assert_eq!(app.engine.scene.digest(), before);
        app.handle_dropped_paths(vec!["/tmp/nope.xyz".to_string()]);
        assert_eq!(
            app.status,
            "Unsupported file: nope.xyz (supported: .stl, .obj, .ply, .3mf, .fettle)."
        );
        assert!(app.status_error);
        assert_eq!(app.engine.scene.digest(), before);
        // Modal open: ignored silently (no status change, no open/import).
        app.dialog = Some(Dialog::About);
        let status = app.status.clone();
        app.handle_dropped_paths(vec!["/tmp/nope.xyz".to_string()]);
        assert_eq!(app.status, status);
        assert_eq!(app.engine.scene.digest(), before);
    }
}

#[cfg(test)]
mod phase36_audit_tests {
    use super::*;
    use fettle_geom::shapes::{box_mesh, grid_cube};

    fn object_with(id: ObjId, name: &str, mesh: fettle_geom::Mesh) -> Object {
        Object::new(id, name, "test", None, mesh, Mat4::IDENTITY, None, true)
    }

    #[test]
    fn threshold_is_strictly_above_50k() {
        assert!(!op_needs_async(0));
        assert!(!op_needs_async(49_999));
        assert!(!op_needs_async(50_000));
        assert!(op_needs_async(50_001));
        assert!(op_needs_async(1_680_604));
    }

    #[test]
    fn target_routing_uses_selection_primary_same_as_sync_path() {
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine.scene.objects.clear();
        let big = grid_cube(70, 20.0); // 58,800 tris > threshold
        assert!(big.tris.len() > LONG_OP_TRI_THRESHOLD);
        let small = box_mesh(Vec3::splat(-1.0), Vec3::splat(2.0));
        let id_big = app.engine.scene.alloc_id();
        let id_small = app.engine.scene.alloc_id();
        app.engine
            .scene
            .objects
            .push(object_with(id_big, "big", big.clone()));
        app.engine
            .scene
            .objects
            .push(object_with(id_small, "small", small.clone()));
        app.engine.scene.selection = vec![id_big];
        assert_eq!(app.selected_primary_tris(), big.tris.len());
        assert!(op_needs_async(app.selected_primary_tris()));
        // First selected object is the primary even when a second is selected.
        app.engine.scene.selection = vec![id_small, id_big];
        assert_eq!(app.selected_primary_tris(), small.tris.len());
        assert!(!op_needs_async(app.selected_primary_tris()));
        // No selection -> sync path so existing "nothing is selected" error maps.
        app.engine.scene.selection.clear();
        assert_eq!(app.selected_primary_tris(), 0);
        assert!(!op_needs_async(app.selected_primary_tris()));
    }

    #[test]
    fn lithophane_threshold_uses_estimated_output_triangles() {
        // Default dialog: 50 x 50 mm at 0.5 mm => 100 x 100 grid => 39,996 tris (sync).
        let default_tris = lithophane_estimated_tris(50.0, 50.0, 0.5);
        assert_eq!(default_tris, 39_996);
        assert!(!op_needs_async(default_tris));
        // 0.25 mm resolution => 200 x 200 grid => 159,996 tris (async).
        let hi_res = lithophane_estimated_tris(50.0, 50.0, 0.25);
        assert_eq!(hi_res, 159_996);
        assert!(op_needs_async(hi_res));
        // Invalid params never panic or divide by zero.
        assert_eq!(lithophane_estimated_tris(50.0, 50.0, 0.0), 0);
        assert_eq!(lithophane_estimated_tris(f64::NAN, 50.0, 0.5), 0);
        assert_eq!(lithophane_estimated_tris(50.0, -1.0, 0.5), 0);
    }

    #[test]
    fn audit_decisions_cancel_and_labels_are_explicit() {
        // Simplify's chunked meshopt decimator polls the worker token between
        // chunks + bounded pinch passes, so it has a working Cancel control.
        assert!(BusyKind::Simplify.cancellable());
        assert!(!BusyKind::Simplify.shows_cancel_unavailable());
        // Repair and DeepRepair thread the token through the repair pipeline,
        // deep round loop and inner loops, so both expose Cancel operation.
        for kind in [BusyKind::Repair, BusyKind::DeepRepair] {
            assert!(kind.cancellable(), "{kind:?}");
            assert!(!kind.shows_cancel_unavailable(), "{kind:?}");
        }
        // Other kernel modify ops cannot be interrupted mid-run: no fake cancel.
        for kind in [
            BusyKind::Hollow,
            BusyKind::Cut,
            BusyKind::Emboss,
            BusyKind::Lithophane,
            BusyKind::Settle,
        ] {
            assert!(!kind.cancellable(), "{kind:?}");
            assert!(kind.shows_cancel_unavailable(), "{kind:?}");
        }
        assert!(BusyKind::Boolean.cancellable());
        assert!(!BusyKind::Boolean.shows_cancel_unavailable());
        // Import polls the worker token in the parser progress callback and
        // before any scene mutation, so it also exposes Cancel operation.
        assert!(BusyKind::Import.cancellable());
        assert!(!BusyKind::Import.shows_cancel_unavailable());
        // Measured 602k-tri grid audit costs (release): simplify 27.8 s,
        // emboss 16.9 s, settle >120 s, cut 1.06 s, hollow 0.86 s — all
        // above threshold -> async. 49k grid costs 0.13-3.67 s stayed sync.
        // Phase 3.7 changes Simplify only: >50k uses chunked meshopt + pinch
        // repair with real percent progress and working cancellation; the
        // other modify ops remain elapsed-only / cancel-unavailable.
        // Phase 3.8 adds real cancellation for Repair and DeepRepair.
    }

    #[test]
    fn simplify_output_not_watertight_maps_to_honest_copy() {
        let app = FettleApp::with_options(AppOptions::default());
        let cmd = Command::Simplify {
            spec: SimplifySpec::Ratio(0.5),
            target: None,
        };
        let mapped = app.map_engine_error(
            &cmd,
            "the simplified mesh was not watertight — the original mesh is unchanged",
        );
        assert_eq!(
            mapped,
            "Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged."
        );
        // Existing input-not-watertight copy stays distinct, including the
        // canonical engine/CLI/script form (no double "Could not simplify:").
        for input in [
            "mesh is not watertight — run repair first",
            "Could not simplify: mesh is not watertight — run repair first.",
        ] {
            let mapped = app.map_engine_error(&cmd, input);
            assert_eq!(
                mapped,
                "Could not simplify: mesh is not watertight — run repair first."
            );
        }
    }
}

#[cfg(test)]
mod ui_shell_tests {
    use super::*;

    #[test]
    fn status_display_names_keep_file_names_and_non_paths() {
        assert_eq!(
            status_visible_text(
                "Opened tools/verify/phase3-fix1/boxcyl.fettle — 2 objects, format version 1.",
                false,
            ),
            "Opened boxcyl.fettle — 2 objects, format version 1."
        );
        // D-F10-7: Export result lines keep the resolved destination path in
        // the status bar (outside-cwd absolute and inside-cwd relative).
        assert_eq!(
            status_visible_text("Exported \"body\" → /tmp/out/model.stl (12 tris).", true,),
            "Exported \"body\" → /tmp/out/model.stl (12 tris)."
        );
        assert_eq!(
            status_visible_text("Exported \"body\" → out/model.stl (12 tris).", true,),
            "Exported \"body\" → out/model.stl (12 tris)."
        );
        assert_eq!(
            status_visible_text("Cannot read /nonexistent/dir/part.stl: bad file", false),
            "Cannot read part.stl: bad file"
        );
        assert_eq!(
            status_visible_text(
                "Could not simplify: volume change 2.36% exceeds the 1% limit",
                false,
            ),
            "Could not simplify: volume change 2.36% exceeds the 1% limit"
        );
    }

    #[test]
    fn export_status_flag_keeps_paths_and_next_status_folds_again() {
        let mut app = FettleApp::with_options(AppOptions::default());
        let export = "Exported \"body\" → /tmp/out/model.stl (12 tris).";
        app.set_status_keep_paths(export, false);
        assert!(app.status_keep_paths);
        assert_eq!(
            status_visible_text(&app.status, app.status_keep_paths),
            export
        );
        // A later unrelated status must not inherit the export exemption.
        app.set_status(
            "Opened /tmp/out/model.fettle — 2 objects, format version 1.",
            false,
        );
        assert!(!app.status_keep_paths);
        assert_eq!(
            status_visible_text(&app.status, app.status_keep_paths),
            "Opened model.fettle — 2 objects, format version 1."
        );
        // Warning-suffixed export lines are kept whole too.
        let warning = "Exported \"body\" → /tmp/out/model.stl (12 tris) — warning: not watertight.";
        app.set_status_keep_paths(warning, false);
        assert_eq!(
            status_visible_text(&app.status, app.status_keep_paths),
            warning
        );
        // A failed/other status resets the flag.
        app.set_status("Nothing selected.", true);
        assert!(!app.status_keep_paths);
    }
}

#[cfg(test)]
mod phase38_report_tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    fn meta(
        status: &str,
        remaining: usize,
        after_watertight: bool,
        kernel_rejected: bool,
    ) -> RepairMeta {
        RepairMeta {
            before_tris: 12,
            before_watertight: false,
            before_volume: 1_000.0,
            after_tris: 12,
            after_watertight,
            after_volume: 1_000.0,
            status: status.to_string(),
            found: 1,
            fixed: 1,
            remaining,
            warnings: 0,
            remaining_category: None,
            item_lines: vec!["Found 1 open hole (blocking).".to_string()],
            result_line: "Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight."
                .to_string(),
            kernel_rejected,
            self_intersections_checked: true,
        }
    }

    #[test]
    fn report_dialog_offer_matches_repair_outcome_states() {
        let app = FettleApp::with_options(AppOptions::default());
        let cases = [
            ("clean", 0, true, false, false),
            ("checked", 0, true, false, false),
            ("repaired", 0, true, false, false),
            ("flagged", 0, true, false, false),
            ("partially_repaired", 1, true, false, true),
            // dragon-head class: zero remaining counter but partial/non-watertight.
            ("partially_repaired", 0, false, false, true),
            ("could_not_repair", 0, false, false, true),
            ("repaired", 0, true, true, true),
        ];
        for (status, remaining, wt, kernel, want_offer) in cases {
            let dlg = app.report_dialog("part", &meta(status, remaining, wt, kernel));
            assert_eq!(
                dlg.deep_offer, want_offer,
                "status={status} remaining={remaining} watertight={wt} kernel_rejected={kernel}"
            );
            assert_eq!(dlg.title, "Repair report — \"part\"");
            assert_eq!(dlg.target_name.as_deref(), Some("part"));
            assert!(dlg.before.starts_with("Before: "));
            assert!(dlg.after.starts_with("After: "));
        }
    }

    #[test]
    fn sync_repair_error_opens_error_report_dialog_with_deep_offer() {
        let mut app = FettleApp::with_options(AppOptions::default());
        let digest = app.scene_digest();
        let undo = app.engine.undo_depth();
        app.act_repair(Some(vec!["missing".to_string()]));
        let dlg = match &app.dialog {
            Some(Dialog::RepairReport(d)) => d.clone(),
            other => panic!("expected repair report dialog, got {other:?}"),
        };
        assert_eq!(dlg.title, "Repair report — \"missing\"");
        assert!(
            dlg.before.is_empty(),
            "no invented metrics: {:?}",
            dlg.before
        );
        assert!(dlg.after.is_empty(), "no invented metrics: {:?}", dlg.after);
        assert_eq!(dlg.items, vec!["Unknown object \"missing\".".to_string()]);
        assert_eq!(
            dlg.result,
            "Result: Could not repair — Unknown object \"missing\"."
        );
        assert_eq!(dlg.target_name.as_deref(), Some("missing"));
        assert!(dlg.deep_offer);
        assert!(app.status_error);
        assert_eq!(app.status, "Unknown object \"missing\".");
        assert_eq!(app.scene_digest(), digest);
        assert_eq!(app.engine.undo_depth(), undo);
    }

    #[test]
    fn async_repair_worker_error_opens_error_report_dialog() {
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine.scene.objects.clear();
        let id = app.engine.scene.alloc_id();
        app.engine.scene.objects.push(Object::new(
            id,
            "part".to_string(),
            "test",
            None,
            box_mesh(Vec3::ZERO, Vec3::splat(10.0)),
            Mat4::IDENTITY,
            None,
            true,
        ));
        app.engine.scene.selection = vec![id];
        let digest = app.scene_digest();
        app.start_async_repair("missing".to_string(), false, 5, 600.0);
        assert!(app.is_busy());
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.is_busy() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
            app.poll_async();
        }
        assert!(!app.is_busy(), "worker did not finish");
        let dlg = match &app.dialog {
            Some(Dialog::RepairReport(d)) => d.clone(),
            other => panic!("expected repair report dialog, got {other:?}"),
        };
        assert_eq!(dlg.title, "Repair report — \"missing\"");
        assert!(dlg.before.is_empty());
        assert!(dlg.after.is_empty());
        assert_eq!(dlg.items, vec!["Unknown object \"missing\".".to_string()]);
        assert_eq!(
            dlg.result,
            "Result: Could not repair — Unknown object \"missing\"."
        );
        assert_eq!(dlg.target_name.as_deref(), Some("missing"));
        assert!(dlg.deep_offer);
        assert!(app.status_error);
        assert_eq!(app.status, "Unknown object \"missing\".");
        assert_eq!(app.scene_digest(), digest);
    }

    #[test]
    fn deep_repair_can_be_started_from_error_report_dialog_state() {
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine.scene.objects.clear();
        let id = app.engine.scene.alloc_id();
        app.engine.scene.objects.push(Object::new(
            id,
            "part".to_string(),
            "test",
            None,
            box_mesh(Vec3::ZERO, Vec3::splat(10.0)),
            Mat4::IDENTITY,
            None,
            true,
        ));
        app.engine.scene.selection = vec![id];
        // An error-state dialog still names its target so deep repair is usable.
        let dlg = app.repair_error_dialog("part", "Unknown object \"part\".");
        assert_eq!(dlg.target_name.as_deref(), Some("part"));
        assert!(dlg.deep_offer);
        app.start_async_repair(dlg.target_name.clone().expect("target"), true, 5, 600.0);
        assert!(app.is_busy());
        assert_eq!(
            app.busy.as_ref().map(|w| w.kind),
            Some(BusyKind::DeepRepair)
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while app.is_busy() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
            app.poll_async();
        }
        assert!(!app.is_busy());
        match &app.dialog {
            Some(Dialog::RepairReport(d)) => {
                assert_eq!(d.title, "Repair report — \"part\"");
                assert!(
                    !d.result
                        .starts_with("Result: Could not repair — Unknown object")
                );
            }
            other => panic!("expected replacement report dialog, got {other:?}"),
        }
    }
}

#[cfg(test)]
mod phase39_boolean_error_tests {
    use super::*;
    use fettle_geom::Vec3;
    use fettle_scene::command::{BoolOpSpec, Command, PrimSpec};

    fn boolean_subtract() -> Command {
        Command::Boolean {
            op: BoolOpSpec::Subtract,
            targets: None,
            name: None,
        }
    }

    #[test]
    fn boolean_error_reason_mapping_is_specific_and_never_generic() {
        let app = FettleApp::with_options(AppOptions::default());
        let cmd = boolean_subtract();
        let generic = "Boolean: the boolean could not produce a valid solid. No output written.";
        for (reason, expected) in [
            (
                OpReason::SelfIntersectingResult,
                "Subtract could not finish: the result would self-intersect. Nothing was changed.",
            ),
            (
                OpReason::KernelRejectedGeometry,
                "Subtract could not finish: the kernel could not handle this geometry. Nothing was changed.",
            ),
            (
                OpReason::Other,
                "Subtract could not finish. Nothing was changed.",
            ),
        ] {
            let mapped = app.map_engine_error_reason(&cmd, "raw engine detail", Some(reason));
            assert_eq!(mapped, expected);
            assert!(
                !mapped.contains("could not produce a valid solid"),
                "{mapped}"
            );
            assert_ne!(mapped, generic);
        }
        let operand = "\"Box 1\" is not a closed solid — repair it before subtracting.";
        assert_eq!(
            app.map_engine_error_reason(&cmd, operand, Some(OpReason::OperandNotClosed)),
            operand
        );
        assert_eq!(
            app.map_engine_error_reason(
                &cmd,
                "boolean needs at least 2 solids",
                Some(OpReason::Other)
            ),
            "Subtract could not finish. Nothing was changed."
        );
        assert_eq!(
            app.map_engine_error_reason(&cmd, "an object named \"part\" already exists", None),
            "An object named \"part\" already exists."
        );
    }

    #[test]
    fn inherited_note_sets_banner_state_and_clears_on_next_status() {
        let dir = std::env::temp_dir().join(format!("fettle-app-bool-note-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let stl = dir.join("dirty.stl");
        let mut a = fettle_ops::primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
        let mut b = fettle_ops::primitives::box_mesh([10.0, 10.0, 10.0]).unwrap();
        for p in &mut b.positions {
            *p += Vec3::new(3.0, 4.0, 2.5);
        }
        let base = a.positions.len() as u32;
        a.positions.extend(b.positions.iter().copied());
        a.tris.extend(
            b.tris
                .iter()
                .map(|t| [t[0] + base, t[1] + base, t[2] + base]),
        );
        std::fs::write(&stl, fettle_io::stl::write_binary(&a)).unwrap();
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine
            .execute(&Command::Import {
                path_display: "dirty.stl".into(),
                path: stl.clone(),
                name: Some("dirty".into()),
            })
            .unwrap();
        app.engine
            .execute(&Command::Add {
                spec: PrimSpec::Box {
                    size: [10.0, 10.0, 10.0],
                },
                name: Some("Far Box".into()),
                at_mm: Some(Vec3::new(100.0, 0.0, 0.0)),
            })
            .unwrap();
        let out = app
            .run_command(Command::Boolean {
                op: BoolOpSpec::Merge,
                targets: Some(vec!["dirty".into(), "Far Box".into()]),
                name: None,
            })
            .expect("boolean succeeds with inherited note");
        let note = "Note: the result inherits self-intersections from \"dirty\".";
        assert_eq!(out.notes, vec![note.to_string()]);
        assert!(out.extra_lines.contains(&note.to_string()));
        assert_eq!(app.note_banner.as_deref(), Some(note));
        assert!(!app.status_error);
        // A subsequent status change clears the non-modal note.
        app.set_status("Selected 1 object.", false);
        assert!(app.note_banner.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn async_boolean_error_uses_actual_op_and_reason() {
        use std::sync::atomic::AtomicBool;
        use std::sync::{Arc, Mutex, mpsc::channel};
        let mut app = FettleApp::with_options(AppOptions::default());
        let (tx, rx) = channel();
        let handle = std::thread::spawn(|| {});
        app.busy = Some(Worker {
            rx,
            started: Instant::now(),
            label: "Subtracting".into(),
            cancel: Arc::new(AtomicBool::new(false)),
            kind: BusyKind::Boolean,
            progress: Arc::new(Mutex::new(BusyProgress::default())),
            err_cmd: Command::Boolean {
                op: BoolOpSpec::Subtract,
                targets: None,
                name: None,
            },
            repair_target: None,
            _thread: handle,
        });
        tx.send(WorkerMsg {
            generation: 0,
            result: Err((
                "boolean subtract produced a self-intersecting result".into(),
                Some(OpReason::SelfIntersectingResult),
            )),
            elapsed_ms: 1.0,
        })
        .unwrap();
        app.poll_async();
        assert_eq!(
            app.status,
            "Subtract could not finish: the result would self-intersect. Nothing was changed."
        );
        assert!(app.status_error);
        assert!(app.note_banner.is_none());
    }

    #[test]
    fn skipped_self_intersection_check_flag_opens_repair_report_condition() {
        let meta = RepairMeta {
            status: "clean".into(),
            after_watertight: true,
            self_intersections_checked: false,
            ..Default::default()
        };
        assert!(!meta.deep_offer());
        assert!(should_open_repair_report(&meta, false));
        let checked = RepairMeta {
            self_intersections_checked: true,
            ..meta
        };
        assert!(!should_open_repair_report(&checked, false));
        assert!(should_open_repair_report(&checked, true));
    }
}

#[cfg(test)]
mod phase38_cancel_tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    fn app_with_open_box() -> (FettleApp, ObjId) {
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine.scene.objects.clear();
        let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        mesh.tris.remove(1);
        let id = app.engine.scene.alloc_id();
        app.engine.scene.objects.push(Object::new(
            id,
            "part".to_string(),
            "test",
            None,
            mesh,
            Mat4::IDENTITY,
            None,
            true,
        ));
        app.engine.scene.selection = vec![id];
        app.engine.last_ref = Some(id);
        (app, id)
    }

    #[test]
    fn cancel_deep_repair_card_available_and_scene_unchanged() {
        let (mut app, _id) = app_with_open_box();
        let digest = app.scene_digest();
        let undo = app.engine.undo_depth();
        let selection = app.engine.scene.selection.clone();
        app.start_async_repair("part".to_string(), true, 5, 600.0);
        assert!(app.is_busy());
        let worker = app.busy.as_ref().expect("busy worker");
        assert_eq!(worker.kind, BusyKind::DeepRepair);
        assert!(
            worker.kind.cancellable(),
            "deep repair busy card must show Cancel operation"
        );
        assert!(!worker.kind.shows_cancel_unavailable());
        // Same path as the busy-card Cancel operation button.
        app.cancel_async();
        assert!(!app.is_busy());
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        assert!(!app.status_error);
        // Let the worker finish and deliver its now-stale result; poll must
        // ignore it and keep status/scene/undo/dialog unchanged.
        std::thread::sleep(Duration::from_millis(300));
        app.poll_async();
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        assert_eq!(app.scene_digest(), digest);
        assert_eq!(app.engine.undo_depth(), undo);
        assert_eq!(app.engine.scene.selection, selection);
        assert!(app.dialog.is_none());
    }

    #[test]
    fn cancel_normal_repair_card_available_and_scene_unchanged() {
        let (mut app, _id) = app_with_open_box();
        let digest = app.scene_digest();
        let undo = app.engine.undo_depth();
        let selection = app.engine.scene.selection.clone();
        app.start_async_repair("part".to_string(), false, 5, 600.0);
        assert!(app.is_busy());
        let worker = app.busy.as_ref().expect("busy worker");
        assert_eq!(worker.kind, BusyKind::Repair);
        assert!(worker.kind.cancellable());
        assert!(!worker.kind.shows_cancel_unavailable());
        app.cancel_async();
        assert!(!app.is_busy());
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        std::thread::sleep(Duration::from_millis(300));
        app.poll_async();
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        assert_eq!(app.scene_digest(), digest);
        assert_eq!(app.engine.undo_depth(), undo);
        assert_eq!(app.engine.scene.selection, selection);
        assert!(app.dialog.is_none());
    }

    fn fake_busy_worker() -> (Worker, std::sync::mpsc::Sender<WorkerMsg>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(|| std::thread::sleep(Duration::from_millis(50)));
        (
            Worker {
                rx,
                started: Instant::now(),
                label: "Deep repairing".to_string(),
                cancel: Arc::new(AtomicBool::new(false)),
                kind: BusyKind::DeepRepair,
                progress: Arc::new(Mutex::new(BusyProgress {
                    pct: None,
                    round: 1,
                    max_rounds: 5,
                })),
                err_cmd: Command::Repair {
                    targets: None,
                    thickness_mm: 0.8,
                },
                repair_target: None,
                _thread: handle,
            },
            tx,
        )
    }

    /// Same-Order foreground layers are ordered by first-show index in egui;
    /// the busy card must outrank the report modal regardless of which layer
    /// existed first (R2-F1/F-0).
    #[test]
    fn busy_card_layer_is_above_modal_in_every_creation_order() {
        let card_layer = egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("fettle_busy_progress_card"),
        );
        let modal_layer =
            egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("fettle_modal"));
        for card_first in [true, false] {
            let (mut app, _id) = app_with_open_box();
            let ctx = egui::Context::default();
            let tx: Option<std::sync::mpsc::Sender<WorkerMsg>>;
            if card_first {
                let (w, t) = fake_busy_worker();
                app.busy = Some(w);
                tx = Some(t);
                ctx.run_pass(Default::default(), |ctx| app.ui(ctx))
                    .drop_without_applying_deltas();
                app.dialog = Some(Dialog::About);
                ctx.run_pass(Default::default(), |ctx| app.ui(ctx))
                    .drop_without_applying_deltas();
            } else {
                app.dialog = Some(Dialog::About);
                ctx.run_pass(Default::default(), |ctx| app.ui(ctx))
                    .drop_without_applying_deltas();
                let (w, t) = fake_busy_worker();
                app.busy = Some(w);
                tx = Some(t);
                ctx.run_pass(Default::default(), |ctx| app.ui(ctx))
                    .drop_without_applying_deltas();
            }
            for _ in 0..2 {
                ctx.run_pass(Default::default(), |ctx| app.ui(ctx))
                    .drop_without_applying_deltas();
            }
            let layers: Vec<_> = ctx.memory(|m| m.layer_ids().collect());
            let ci = layers
                .iter()
                .position(|l| *l == card_layer)
                .unwrap_or_else(|| panic!("card layer missing (card_first={card_first})"));
            let mi = layers
                .iter()
                .position(|l| *l == modal_layer)
                .unwrap_or_else(|| panic!("modal layer missing (card_first={card_first})"));
            assert!(
                ci > mi,
                "busy card layer must be above modal (card_first={card_first}, layers={layers:?})"
            );
            drop(tx);
        }
    }

    #[test]
    fn cancel_import_card_available_and_scene_unchanged() {
        let path = std::env::temp_dir().join(format!(
            "fettle_app_import_cancel_{}.stl",
            std::process::id()
        ));
        let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        std::fs::write(&path, fettle_io::stl::write_binary(&mesh)).expect("write fixture");
        let mut app = FettleApp::with_options(AppOptions::default());
        let digest = app.scene_digest();
        let undo = app.engine.undo_depth();
        app.start_async_import(vec![path.to_string_lossy().into_owned()], 1.0, false);
        assert!(app.is_busy());
        let worker = app.busy.as_ref().expect("busy worker");
        assert_eq!(worker.kind, BusyKind::Import);
        assert!(worker.kind.cancellable());
        assert!(!worker.kind.shows_cancel_unavailable());
        app.cancel_async();
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        std::thread::sleep(Duration::from_millis(300));
        app.poll_async();
        assert_eq!(app.status, "Cancelled. Scene unchanged.");
        assert_eq!(app.scene_digest(), digest);
        assert_eq!(app.engine.undo_depth(), undo);
        assert!(app.engine.scene.objects.is_empty());
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(test)]
mod export_destination_tests {
    use super::*;

    fn export_dlg(file_name: &str, browse_dir: &str) -> ExportDlg {
        ExportDlg {
            file_name: file_name.to_string(),
            format: "STL".to_string(),
            units: "mm".to_string(),
            scope_all: true,
            error: String::new(),
            browse_dir: browse_dir.to_string(),
        }
    }

    fn resolve(
        file_name: &str,
        browse_dir: &str,
        project_dir: &str,
        cwd: &str,
    ) -> ExportDestination {
        resolve_export_destination(
            &export_dlg(file_name, browse_dir),
            Path::new(project_dir),
            Path::new(cwd),
        )
    }

    /// Platform-native root for pure resolver tests: `/work` on Unix,
    /// `C:\work` on Windows (`""` gives `/` or `C:\`).
    fn native_root(name: &str) -> PathBuf {
        #[cfg(windows)]
        {
            PathBuf::from(format!(r"C:\{name}"))
        }
        #[cfg(not(windows))]
        {
            PathBuf::from(format!("/{name}"))
        }
    }

    fn path_s(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    /// Build a relative display string with the host path separator.
    fn rel_text(parts: &[&str]) -> String {
        let mut p = PathBuf::new();
        for part in parts {
            p.push(part);
        }
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn under_cwd_destination_uses_cwd_relative_status() {
        let work = native_root("work");
        let proj = work.join("proj");
        let d = resolve("model.stl", "", &path_s(&proj), &path_s(&work));
        assert_eq!(d.path, proj.join("model.stl"));
        assert_eq!(d.folder_display, path_s(&proj));
        assert_eq!(d.status_display, rel_text(&["proj", "model.stl"]));
    }

    #[test]
    fn outside_cwd_destination_uses_full_absolute_status() {
        let work = native_root("work");
        let export = native_root("tmp").join("export");
        let dest = export.join("part.stl");
        let d = resolve(
            "part.stl",
            &path_s(&export),
            &path_s(&work.join("proj")),
            &path_s(&work),
        );
        assert_eq!(d.path, dest);
        assert_eq!(d.folder_display, path_s(&export));
        assert_eq!(d.status_display, path_s(&dest));
        assert!(!d.status_display.ends_with("→ part.stl"));
        assert_ne!(d.status_display, "part.stl");
    }

    #[test]
    fn absolute_file_name_wins_over_browse_dir() {
        let work = native_root("work");
        let chosen = native_root("tmp").join("chosen");
        let chosen_file = chosen.join("part.stl");
        let ignored = work.join("ignored");
        let proj = work.join("proj");
        let d = resolve(
            &path_s(&chosen_file),
            &path_s(&ignored),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(d.path, chosen_file);
        assert_eq!(d.folder_display, path_s(&chosen));
        assert_eq!(d.status_display, path_s(&chosen_file));

        // An absolute name that lands under cwd still reports cwd-relative.
        let inside_file = work.join("sub").join("part.stl");
        let inside = resolve(&path_s(&inside_file), "", &path_s(&proj), &path_s(&work));
        assert_eq!(inside.path, inside_file);
        assert_eq!(inside.folder_display, path_s(&work.join("sub")));
        assert_eq!(inside.status_display, rel_text(&["sub", "part.stl"]));

        let root = native_root("");
        let root_file = root.join("part.stl");
        let root_dest = resolve(&path_s(&root_file), "", &path_s(&proj), &path_s(&work));
        assert_eq!(root_dest.folder_display, path_s(&root));
        assert_eq!(root_dest.status_display, path_s(&root_file));
    }

    #[test]
    fn relative_subpath_updates_effective_folder_and_dest() {
        let work = native_root("work");
        let base = work.join("base");
        let proj = work.join("proj");
        let d = resolve(
            &rel_text(&["sub", "deep", "part.stl"]),
            &path_s(&base),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(d.path, base.join("sub").join("deep").join("part.stl"));
        assert_eq!(d.folder_display, path_s(&base.join("sub").join("deep")));
        assert_eq!(
            d.status_display,
            rel_text(&["base", "sub", "deep", "part.stl"])
        );

        let dotdot = resolve(
            &rel_text(&["..", "out", "part.stl"]),
            &path_s(&base),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(dotdot.path, work.join("out").join("part.stl"));
        assert_eq!(dotdot.folder_display, path_s(&work.join("out")));
        assert_eq!(dotdot.status_display, rel_text(&["out", "part.stl"]));

        let dot = resolve(
            &rel_text(&[".", "part.stl"]),
            &path_s(&base),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(dot.path, base.join("part.stl"));
        assert_eq!(dot.folder_display, path_s(&base));
    }

    #[test]
    fn empty_and_whitespace_browse_dir_fall_back_to_project_dir() {
        let work = native_root("work");
        let proj = work.join("proj");
        let empty = resolve("model.stl", "", &path_s(&proj), &path_s(&work));
        let ws = resolve("model.stl", "   \t ", &path_s(&proj), &path_s(&work));
        assert_eq!(empty, ws);
        assert_eq!(empty.path, proj.join("model.stl"));
        assert_eq!(empty.folder_display, path_s(&proj));

        // Non-empty browse_dir is trimmed exactly as the old write path did.
        let out = work.join("out");
        let padded = resolve(
            "model.stl",
            &format!("  {}  ", path_s(&out)),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(padded.path, out.join("model.stl"));
        assert_eq!(padded.folder_display, path_s(&out));
        assert_eq!(padded.status_display, rel_text(&["out", "model.stl"]));
    }

    #[test]
    fn dot_or_relative_project_dir_shows_resolved_absolute_folder() {
        let work = native_root("work");
        let dot = resolve("model.stl", "", ".", &path_s(&work));
        assert_eq!(dot.path, work.join("model.stl"));
        assert_eq!(dot.folder_display, path_s(&work));
        assert_eq!(dot.status_display, rel_text(&["model.stl"]));
        assert_ne!(dot.folder_display, ".");
        assert_ne!(dot.folder_display, "");

        let blank = resolve("model.stl", "", "", &path_s(&work));
        assert_eq!(blank.path, work.join("model.stl"));
        assert_eq!(blank.folder_display, path_s(&work));

        let rel_proj = rel_text(&["rel", "dir"]);
        let rel = resolve("model.stl", "", &rel_proj, &path_s(&work));
        assert_eq!(rel.path, work.join("rel").join("dir").join("model.stl"));
        assert_eq!(rel.folder_display, path_s(&work.join("rel").join("dir")));
        assert_eq!(rel.status_display, rel_text(&["rel", "dir", "model.stl"]));

        let expected_outside = work.parent().unwrap().join("out");
        let outside = resolve("model.stl", "", &rel_text(&["..", "out"]), &path_s(&work));
        assert_eq!(outside.path, expected_outside.join("model.stl"));
        assert_eq!(outside.folder_display, path_s(&expected_outside));
        assert_eq!(
            outside.status_display,
            path_s(&expected_outside.join("model.stl"))
        );

        let rel_browse = resolve(
            "model.stl",
            "out",
            &path_s(&work.join("proj")),
            &path_s(&work),
        );
        assert_eq!(rel_browse.path, work.join("out").join("model.stl"));
        assert_eq!(rel_browse.folder_display, path_s(&work.join("out")));
        assert_eq!(rel_browse.status_display, rel_text(&["out", "model.stl"]));

        // Empty/whitespace File name keeps the base folder visible (no write).
        let unnamed = resolve("   ", "", &path_s(&work.join("other")), &path_s(&work));
        assert_eq!(unnamed.folder_display, path_s(&work.join("other")));
        assert_eq!(unnamed.path, work.join("other"));
    }

    #[test]
    fn tilde_is_not_expanded_and_parent_components_are_lexical() {
        let work = native_root("work");
        let proj = work.join("proj");
        let tilde = resolve("part.stl", "~", &path_s(&proj), &path_s(&work));
        assert_eq!(tilde.path, work.join("~").join("part.stl"));
        assert_eq!(tilde.folder_display, path_s(&work.join("~")));
        assert_eq!(tilde.status_display, rel_text(&["~", "part.stl"]));

        let base = work.join("base");
        let mut messy_browse = base.clone();
        messy_browse.push("..");
        messy_browse.push("out");
        let messy = resolve(
            "part.stl",
            &path_s(&messy_browse),
            &path_s(&proj),
            &path_s(&work),
        );
        assert_eq!(messy.path, work.join("out").join("part.stl"));
        assert_eq!(messy.folder_display, path_s(&work.join("out")));
        assert_eq!(messy.status_display, rel_text(&["out", "part.stl"]));

        let sep = std::path::MAIN_SEPARATOR;
        let abs_clean_in = format!("{}{sep}..{sep}out{sep}{sep}part.stl", path_s(&base));
        let abs_clean = resolve(&abs_clean_in, "", &path_s(&proj), &path_s(&work));
        assert_eq!(abs_clean.path, work.join("out").join("part.stl"));
        assert_eq!(abs_clean.folder_display, path_s(&work.join("out")));
        assert_eq!(abs_clean.status_display, rel_text(&["out", "part.stl"]));
    }

    #[cfg(windows)]
    #[test]
    fn windows_drive_letter_forward_slash_and_root_file_shapes() {
        // Drive-letter absolute path wins over browse/project, normalises
        // separators, and is cwd-relative when under cwd.
        let d = resolve(
            r"C:\work\proj\model.stl",
            r"C:\ignored",
            r"C:\work\proj",
            r"C:\work",
        );
        assert_eq!(d.path, PathBuf::from(r"C:\work\proj\model.stl"));
        assert_eq!(d.folder_display, r"C:\work\proj");
        assert_eq!(d.status_display, r"proj\model.stl");

        // Forward-slash Windows input is accepted for an absolute file name
        // and for an absolute browse folder; the resolved display is native.
        let slash_file = resolve("C:/work/sub/part.stl", "", r"C:\work\proj", r"C:\work");
        assert_eq!(slash_file.path, PathBuf::from(r"C:\work\sub\part.stl"));
        assert_eq!(slash_file.folder_display, r"C:\work\sub");
        assert_eq!(slash_file.status_display, r"sub\part.stl");

        let slash_browse = resolve("part.stl", "C:/work/base", r"C:\work\proj", r"C:\work");
        assert_eq!(slash_browse.path, PathBuf::from(r"C:\work\base\part.stl"));
        assert_eq!(slash_browse.folder_display, r"C:\work\base");
        assert_eq!(slash_browse.status_display, r"base\part.stl");

        // Root-level file: parent is the drive root, status is the full path.
        let root_file = resolve(r"C:\file.stl", "", r"C:\work\proj", r"C:\work");
        assert_eq!(root_file.path, PathBuf::from(r"C:\file.stl"));
        assert_eq!(root_file.folder_display, r"C:\");
        assert_eq!(root_file.status_display, r"C:\file.stl");
    }

    #[cfg(windows)]
    #[test]
    fn windows_unc_mixed_separators_root_clamp_and_blank_name() {
        let unc = resolve(
            r"\\server\share\models\part.stl",
            r"C:\work\ignored",
            r"C:\work\proj",
            r"C:\work",
        );
        assert_eq!(unc.path, PathBuf::from(r"\\server\share\models\part.stl"));
        assert_eq!(unc.folder_display, r"\\server\share\models");
        assert_eq!(unc.status_display, r"\\server\share\models\part.stl");

        // Mixed separator components clean lexically to the native path.
        let mixed = resolve(
            r"C:\work\base/../out\part.stl",
            "",
            r"C:\work\proj",
            r"C:\work",
        );
        assert_eq!(mixed.path, PathBuf::from(r"C:\work\out\part.stl"));
        assert_eq!(mixed.folder_display, r"C:\work\out");
        assert_eq!(mixed.status_display, r"out\part.stl");

        // `..` above a drive root is clamped at the root, never escapes it.
        let clamped = resolve(
            r"C:\work\..\..\out\part.stl",
            "",
            r"C:\work\proj",
            r"C:\work",
        );
        assert_eq!(clamped.path, PathBuf::from(r"C:\out\part.stl"));
        assert_eq!(clamped.folder_display, r"C:\out");
        assert_eq!(clamped.status_display, r"C:\out\part.stl");

        // Blank/unnamed File name keeps the resolved folder visible.
        let unnamed = resolve("   ", "", r"C:\work\proj", r"C:\work");
        assert_eq!(unnamed.path, PathBuf::from(r"C:\work\proj"));
        assert_eq!(unnamed.folder_display, r"C:\work\proj");
        assert_eq!(unnamed.status_display, r"proj");
    }

    #[test]
    fn dialog_height_policy_fits_supported_viewports_with_margins() {
        // 600 px is the minimum window height: 12 px top/bottom margin leaves
        // a 576 px outer modal cap; 148 px chrome leaves 428 px for the body.
        assert_eq!(dialog_modal_max_height(600.0), 576.0);
        assert_eq!(dialog_body_max_height(600.0), 428.0);
        assert_eq!(dialog_modal_max_height(800.0), 776.0);
        assert_eq!(dialog_body_max_height(800.0), 628.0);
        assert_eq!(dialog_modal_max_height(900.0), 876.0);
        assert_eq!(dialog_body_max_height(900.0), 728.0);
        // Tiny/zero-height surfaces never yield a negative body height.
        assert_eq!(dialog_modal_max_height(100.0), 76.0);
        assert_eq!(dialog_body_max_height(100.0), 0.0);
        assert_eq!(dialog_modal_max_height(0.0), 0.0);
        assert_eq!(dialog_body_max_height(0.0), 0.0);
    }

    #[test]
    fn dialog_layout_key_tracks_viewport_and_content_height_drivers() {
        let cut = Dialog::Cut(CutDlg {
            plane: "Z".into(),
            position: "10".into(),
            nx: "0".into(),
            ny: "0".into(),
            nz: "1".into(),
            px: "0".into(),
            py: "0".into(),
            pz: "10".into(),
            keep: "Top".into(),
            error: String::new(),
        });
        let base = dialog_layout_key(&cut, 960.0, 600.0);
        // Resize width (re-wrap) and height (body cap) must both re-measure.
        assert_ne!(base, dialog_layout_key(&cut, 1280.0, 600.0));
        assert_ne!(base, dialog_layout_key(&cut, 960.0, 800.0));
        let mut cut_custom = cut.clone();
        if let Dialog::Cut(d) = &mut cut_custom {
            d.plane = "Custom".into();
        }
        assert_ne!(base, dialog_layout_key(&cut_custom, 960.0, 600.0));
        let mut cut_err = cut.clone();
        if let Dialog::Cut(d) = &mut cut_err {
            d.error = "Position must be a number.".into();
        }
        assert_ne!(base, dialog_layout_key(&cut_err, 960.0, 600.0));

        // RepairReport keys include the full text, not just item counts.
        let report_a = Dialog::RepairReport(RepairReportDlg {
            title: "Repair report".into(),
            before: "Before A".into(),
            after: "After".into(),
            items: vec!["Item".into()],
            result: "Result: Repaired.".into(),
            target_name: None,
            deep_offer: false,
            error: false,
        });
        let mut report_b = report_a.clone();
        if let Dialog::RepairReport(d) = &mut report_b {
            d.before = "Before B".into();
        }
        assert_ne!(
            dialog_layout_key(&report_a, 960.0, 600.0),
            dialog_layout_key(&report_b, 960.0, 600.0)
        );
        let mut report_deep = report_a.clone();
        if let Dialog::RepairReport(d) = &mut report_deep {
            d.deep_offer = true;
        }
        assert_ne!(
            dialog_layout_key(&report_a, 960.0, 600.0),
            dialog_layout_key(&report_deep, 960.0, 600.0)
        );
    }
}

#[cfg(test)]
mod phase38_summary_tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    const BOX_TRIS: usize = 12;
    const BOX_VOL: f64 = 8.0;

    fn box_app(names: &[&str]) -> (FettleApp, Vec<ObjId>) {
        let mut app = FettleApp::with_options(AppOptions::default());
        app.engine.scene.objects.clear();
        let mut ids = Vec::new();
        for name in names {
            let id = app.engine.scene.alloc_id();
            app.engine.scene.objects.push(Object::new(
                id,
                *name,
                "test",
                None,
                box_mesh(Vec3::splat(-1.0), Vec3::splat(2.0)),
                Mat4::IDENTITY,
                None,
                true,
            ));
            ids.push(id);
        }
        app.engine.scene.selection = ids.clone();
        app.update_scene_cache();
        (app, ids)
    }

    fn report_meta(
        after_tris: usize,
        after_volume: f64,
        remaining: usize,
        remaining_category: Option<&str>,
    ) -> RepairMeta {
        RepairMeta {
            before_tris: after_tris,
            before_watertight: true,
            before_volume: after_volume,
            after_tris,
            after_watertight: true,
            after_volume,
            status: if remaining > 0 {
                "could_not_repair".to_string()
            } else {
                "repaired".to_string()
            },
            found: if remaining > 0 { 1 } else { 0 },
            fixed: 0,
            remaining,
            warnings: 0,
            remaining_category: remaining_category.map(str::to_string),
            item_lines: Vec::new(),
            result_line: String::new(),
            kernel_rejected: false,
            self_intersections_checked: true,
        }
    }

    fn outcome_with(id: ObjId, meta: RepairMeta) -> Outcome {
        Outcome {
            result: String::new(),
            object_ids: vec![id],
            extra_lines: Vec::new(),
            notes: Vec::new(),
            inputs: None,
            empty: None,
            title: None,
            undoable: false,
            repair: Some(meta),
        }
    }

    #[test]
    fn report_with_remaining_overrides_fast_watertight_summary() {
        let (mut app, ids) = box_app(&["owlbear_deep"]);
        assert!(strict_watertight(&diagnose(
            &app.engine.scene.object(ids[0]).unwrap().mesh
        )));
        let out = outcome_with(
            ids[0],
            report_meta(BOX_TRIS, BOX_VOL, 1, Some("self_intersections")),
        );
        app.record_repair_outcome(&out);
        app.sync_after_change();
        let cache = app.build_ui_cache();
        assert_eq!(
            cache.repair_summary,
            "Repair: \"owlbear_deep\" — 1 issue remaining (self-intersection)"
        );
    }

    #[test]
    fn no_report_and_clean_report_keep_watertight() {
        let (app, ids) = box_app(&["plain"]);
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"plain\" — watertight"
        );
        let (mut app, ids2) = box_app(&["repaired"]);
        let out = outcome_with(ids2[0], report_meta(BOX_TRIS, BOX_VOL, 0, None));
        app.record_repair_outcome(&out);
        app.sync_after_change();
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"repaired\" — watertight"
        );
        assert_eq!(ids.len(), ids2.len());
    }

    #[test]
    fn stale_or_mismatched_report_is_ignored_after_mesh_edit() {
        let (mut app, ids) = box_app(&["edited"]);
        let out = outcome_with(
            ids[0],
            report_meta(BOX_TRIS, BOX_VOL, 1, Some("self_intersections")),
        );
        app.record_repair_outcome(&out);
        app.sync_after_change();
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"edited\" — 1 issue remaining (self-intersection)"
        );
        // Edit the mesh: digest changes, so the old report is stale and must
        // not drive the summary (the replacement box is clean/watertight).
        if let Some(o) = app.engine.scene.object_mut(ids[0]) {
            o.set_mesh(box_mesh(Vec3::splat(-2.0), Vec3::splat(4.0)));
        }
        app.update_scene_cache();
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"edited\" — watertight"
        );
        // A mismatched candidate (different triangle count than current mesh)
        // is not recorded even before any edit.
        let (mut app2, ids2) = box_app(&["mismatch"]);
        let bad = outcome_with(
            ids2[0],
            report_meta(BOX_TRIS + 1, BOX_VOL, 1, Some("self_intersections")),
        );
        app2.record_repair_outcome(&bad);
        app2.sync_after_change();
        assert_eq!(
            app2.build_ui_cache().repair_summary,
            "Repair: \"mismatch\" — watertight"
        );
    }

    #[test]
    fn multi_selection_excludes_objects_with_blocking_report_issues() {
        let (mut app, ids) = box_app(&["clean", "blocked"]);
        let out = outcome_with(
            ids[1],
            report_meta(BOX_TRIS, BOX_VOL, 1, Some("self_intersections")),
        );
        app.record_repair_outcome(&out);
        app.sync_after_change();
        app.engine.scene.selection = ids.clone();
        let cache = app.build_ui_cache();
        assert_eq!(
            cache.repair_summary,
            "Repair: 1 of 2 selected objects watertight"
        );
        // Single-selection of the unblocked object stays watertight.
        app.engine.scene.selection = vec![ids[0]];
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"clean\" — watertight"
        );
        // With no blocking report, both count as watertight.
        let (mut app2, ids2) = box_app(&["a", "b"]);
        app2.engine.scene.selection = ids2;
        assert_eq!(
            app2.build_ui_cache().repair_summary,
            "Repair: 2 of 2 selected objects watertight"
        );
    }

    #[test]
    fn multiple_remaining_issues_use_count_and_existing_category_vocabulary() {
        let (mut app, ids) = box_app(&["multi"]);
        let out = outcome_with(
            ids[0],
            report_meta(BOX_TRIS, BOX_VOL, 3, Some("open_holes")),
        );
        app.record_repair_outcome(&out);
        app.sync_after_change();
        assert_eq!(
            app.build_ui_cache().repair_summary,
            "Repair: \"multi\" — 3 issues remaining (open hole)"
        );
    }
}
