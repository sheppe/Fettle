// SPDX-License-Identifier: MIT
//! Script JSON parsing, strict preflight validation, and the `fettle run`
//! orchestration/report. All lengths are converted to mm at parse time.

use crate::command::*;
use crate::engine::{Engine, ExecError, Outcome, fmt_int, fmt_len};
use crate::model::Rgb;
use fettle_geom::Vec3;
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

pub struct RunOptions {
    pub script_path: PathBuf,
    pub script_display: String,
    pub out_dir: Option<PathBuf>,
    pub out_dir_display: Option<String>,
    pub font_dirs: Vec<PathBuf>,
}

pub struct RunResult {
    pub exit_code: i32,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    pub report: Value,
}

pub enum RunFailure {
    /// CLI-level error (no `{script}: ` prefix), e.g. script unreadable.
    Cli(String),
    /// Preflight script validation error printed as `error: {script}: {msg}`.
    Script(String),
}

struct ParsedScript {
    version: u32,
    unit: String,
    unit_scale: f64,
    commands: Vec<Command>,
    cmd_names: Vec<String>,
    output_checks: Vec<(usize, PathBuf, String)>,
}

fn cmd_err(k: usize, msg: impl AsRef<str>) -> String {
    let m = msg.as_ref().trim_end_matches('.');
    format!("command {k}: {m}.")
}

fn check_keys(k: usize, map: &Map<String, Value>, allowed: &[&str]) -> Result<(), String> {
    for key in map.keys() {
        if key != "cmd" && !allowed.contains(&key.as_str()) {
            return Err(cmd_err(k, format!("unknown key \"{key}\"")));
        }
    }
    Ok(())
}

fn req_str(k: usize, map: &Map<String, Value>, key: &str) -> Result<String, String> {
    match map.get(key) {
        None => Err(cmd_err(k, format!("missing required parameter \"{key}\""))),
        Some(Value::String(s)) => {
            if s.is_empty() {
                Err(cmd_err(k, format!("\"{key}\" must not be empty")))
            } else {
                Ok(s.clone())
            }
        }
        Some(_) => Err(cmd_err(k, format!("\"{key}\" must be a string"))),
    }
}

fn opt_str(k: usize, map: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match map.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(cmd_err(k, format!("\"{key}\" must be a string"))),
    }
}

fn req_f64(k: usize, map: &Map<String, Value>, key: &str) -> Result<f64, String> {
    match map.get(key) {
        None => Err(cmd_err(k, format!("missing required parameter \"{key}\""))),
        Some(v) => v
            .as_f64()
            .filter(|x| x.is_finite())
            .ok_or_else(|| cmd_err(k, format!("\"{key}\" must be a number"))),
    }
}

fn opt_f64(k: usize, map: &Map<String, Value>, key: &str) -> Result<Option<f64>, String> {
    match map.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_f64()
            .filter(|x| x.is_finite())
            .map(Some)
            .ok_or_else(|| cmd_err(k, format!("\"{key}\" must be a number"))),
    }
}

fn req_pos(k: usize, map: &Map<String, Value>, key: &str) -> Result<f64, String> {
    let v = req_f64(k, map, key)?;
    if v.is_nan() || v <= 0.0 {
        return Err(cmd_err(k, format!("\"{key}\" must be a positive number")));
    }
    Ok(v)
}

fn req_vec3_raw(k: usize, map: &Map<String, Value>, key: &str) -> Result<Option<[f64; 3]>, String> {
    match map.get(key) {
        None => Ok(None),
        Some(Value::Array(arr)) if arr.len() == 3 => {
            let mut out = [0.0; 3];
            for (i, v) in arr.iter().enumerate() {
                out[i] = v.as_f64().filter(|x| x.is_finite()).ok_or_else(|| {
                    cmd_err(k, format!("\"{key}\" must be an array of 3 numbers"))
                })?;
            }
            Ok(Some(out))
        }
        Some(_) => Err(cmd_err(
            k,
            format!("\"{key}\" must be an array of 3 numbers"),
        )),
    }
}

fn req_vec3_len(
    k: usize,
    map: &Map<String, Value>,
    key: &str,
    scale: f64,
) -> Result<Option<Vec3>, String> {
    Ok(req_vec3_raw(k, map, key)?.map(|a| Vec3::new(a[0] * scale, a[1] * scale, a[2] * scale)))
}

fn req_vec3_required_len(
    k: usize,
    map: &Map<String, Value>,
    key: &str,
    scale: f64,
) -> Result<Vec3, String> {
    req_vec3_len(k, map, key, scale)?
        .ok_or_else(|| cmd_err(k, format!("missing required parameter \"{key}\"")))
}

fn opt_int(k: usize, map: &Map<String, Value>, key: &str) -> Result<Option<i64>, String> {
    match map.get(key) {
        None => Ok(None),
        Some(v) => {
            if let Some(i) = v.as_i64() {
                Ok(Some(i))
            } else if let Some(f) = v.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f.abs() < 1e15 {
                    Ok(Some(f as i64))
                } else {
                    Err(cmd_err(k, format!("\"{key}\" must be an integer")))
                }
            } else {
                Err(cmd_err(k, format!("\"{key}\" must be an integer")))
            }
        }
    }
}

fn segment_param(
    k: usize,
    map: &Map<String, Value>,
    key: &str,
    default: usize,
) -> Result<usize, String> {
    match opt_int(k, map, key)? {
        None => Ok(default),
        Some(i) if i < 3 => Err(cmd_err(k, format!("\"{key}\" must be an integer >= 3"))),
        Some(i) if i > 4096 => Err(cmd_err(k, format!("\"{key}\" must be <= 4096"))),
        Some(i) => Ok(i as usize),
    }
}

/// Parse `target` / `targets` into an optional list of reference strings.
/// `targets` may be a single string or an array of strings.
fn parse_targets(k: usize, map: &Map<String, Value>) -> Result<Option<Vec<String>>, String> {
    let has_t = map.contains_key("target");
    let has_ts = map.contains_key("targets");
    if has_t && has_ts {
        return Err(cmd_err(k, "use either \"target\" or \"targets\", not both"));
    }
    if has_t {
        return Ok(Some(vec![req_str(k, map, "target")?]));
    }
    if has_ts {
        return match map.get("targets") {
            Some(Value::String(s)) => {
                if s.is_empty() {
                    Err(cmd_err(k, "\"targets\" must not be empty"))
                } else {
                    Ok(Some(vec![s.clone()]))
                }
            }
            Some(Value::Array(arr)) => {
                let mut v = Vec::new();
                for a in arr {
                    match a {
                        Value::String(s) if !s.is_empty() => v.push(s.clone()),
                        _ => {
                            return Err(cmd_err(
                                k,
                                "\"targets\" must be an array of object references",
                            ));
                        }
                    }
                }
                Ok(Some(v))
            }
            Some(_) => Err(cmd_err(
                k,
                "\"targets\" must be a string or an array of object references",
            )),
            None => Ok(None),
        };
    }
    Ok(None)
}

fn resolve_input(script_dir: &Path, out_dir: Option<&PathBuf>, given: &str) -> PathBuf {
    let p = Path::new(given);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    // D10: script folder first, then the -o folder when given.
    let a = script_dir.join(p);
    if a.is_file() {
        return a;
    }
    if let Some(base) = out_dir {
        let b = base.join(given.trim_start_matches("./"));
        if b.is_file() {
            return b;
        }
    }
    a
}

fn display_out_dir(dd: &str) -> String {
    let p = Path::new(dd);
    if p.is_absolute() {
        if let Ok(cwd) = std::env::current_dir()
            && let Ok(rel) = p.strip_prefix(&cwd)
        {
            let s = rel.to_string_lossy().trim_end_matches('/').to_string();
            if !s.is_empty() {
                return s;
            }
        }
        if let Some(name) = p.file_name() {
            return name.to_string_lossy().into_owned();
        }
        return String::new();
    }
    dd.trim_end_matches('/')
        .trim_start_matches("./")
        .to_string()
}

fn resolve_output(
    script_dir: &Path,
    out_dir: Option<&PathBuf>,
    out_dir_display: Option<&str>,
    given: &str,
) -> (PathBuf, String) {
    let p = Path::new(given);
    if p.is_absolute() {
        return (p.to_path_buf(), given.to_string());
    }
    match out_dir {
        Some(base) => {
            let dd = display_out_dir(out_dir_display.unwrap_or(""));
            let cleaned = given.trim_start_matches("./");
            let display = if dd.is_empty() {
                cleaned.to_string()
            } else {
                format!("{dd}/{cleaned}")
            };
            (base.join(cleaned), display)
        }
        None => (script_dir.join(p), given.to_string()),
    }
}

fn parse_plane(k: usize, map: &Map<String, Value>, scale: f64) -> Result<PlaneSpec, String> {
    let val = map
        .get("plane")
        .ok_or_else(|| cmd_err(k, "missing required parameter \"plane\""))?;
    let obj = val
        .as_object()
        .ok_or_else(|| cmd_err(k, "\"plane\" must be an object"))?;
    let has_axis = obj.contains_key("axis") || obj.contains_key("offset");
    let has_pn = obj.contains_key("point") || obj.contains_key("normal");
    if has_axis && has_pn {
        return Err(cmd_err(
            k,
            "\"plane\" must have either axis+offset or point+normal, not both",
        ));
    }
    if has_axis {
        for key in obj.keys() {
            if key != "axis" && key != "offset" {
                return Err(cmd_err(k, format!("unknown key \"{key}\" in plane")));
            }
        }
        let axis = obj
            .get("axis")
            .and_then(|v| v.as_str())
            .ok_or_else(|| cmd_err(k, "\"plane.axis\" must be \"x\", \"y\", or \"z\""))?;
        if !matches!(axis, "x" | "y" | "z") {
            return Err(cmd_err(k, "\"plane.axis\" must be \"x\", \"y\", or \"z\""));
        }
        let offset = obj
            .get("offset")
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite())
            .ok_or_else(|| cmd_err(k, "missing required parameter \"plane.offset\""))?;
        Ok(PlaneSpec::Axis {
            axis: axis.to_string(),
            offset_mm: offset * scale,
        })
    } else if has_pn {
        for key in obj.keys() {
            if key != "point" && key != "normal" {
                return Err(cmd_err(k, format!("unknown key \"{key}\" in plane")));
            }
        }
        let point = req_vec3_raw(k, obj, "point")?
            .ok_or_else(|| cmd_err(k, "missing required parameter \"plane.point\""))?;
        let normal = req_vec3_raw(k, obj, "normal")?
            .ok_or_else(|| cmd_err(k, "missing required parameter \"plane.normal\""))?;
        let normal = Vec3::new(normal[0], normal[1], normal[2]);
        if normal.length() <= 1e-12 {
            return Err(cmd_err(k, "\"plane.normal\" must be non-zero"));
        }
        Ok(PlaneSpec::PointNormal {
            point: Vec3::new(point[0] * scale, point[1] * scale, point[2] * scale),
            normal,
        })
    } else {
        Err(cmd_err(
            k,
            "\"plane\" must have either axis+offset or point+normal",
        ))
    }
}

fn parse_placement(
    k: usize,
    map: &Map<String, Value>,
    scale: f64,
) -> Result<EmbossPlacement, String> {
    let Some(val) = map.get("placement") else {
        return Ok(EmbossPlacement::Named("top".to_string()));
    };
    let obj = val
        .as_object()
        .ok_or_else(|| cmd_err(k, "\"placement\" must be an object"))?;
    let has_face = obj.contains_key("face");
    let has_plane = obj.contains_key("plane");
    if has_face && has_plane {
        return Err(cmd_err(
            k,
            "\"placement\" must have either \"face\" or \"plane\", not both",
        ));
    }
    if has_face {
        for key in obj.keys() {
            if key != "face" {
                return Err(cmd_err(k, format!("unknown key \"{key}\" in placement")));
            }
        }
        let face = obj
            .get("face")
            .and_then(|v| v.as_str())
            .ok_or_else(|| cmd_err(k, "\"placement.face\" must be a string"))?;
        if !matches!(face, "top" | "bottom" | "left" | "right" | "front" | "back") {
            return Err(cmd_err(
                k,
                "\"placement.face\" must be top, bottom, left, right, front, or back",
            ));
        }
        Ok(EmbossPlacement::Named(face.to_string()))
    } else if has_plane {
        for key in obj.keys() {
            if key != "plane" {
                return Err(cmd_err(k, format!("unknown key \"{key}\" in placement")));
            }
        }
        let plane = obj
            .get("plane")
            .and_then(|v| v.as_object())
            .ok_or_else(|| cmd_err(k, "\"placement.plane\" must be an object"))?;
        for key in plane.keys() {
            if key != "point" && key != "normal" {
                return Err(cmd_err(
                    k,
                    format!("unknown key \"{key}\" in placement.plane"),
                ));
            }
        }
        let point = req_vec3_raw(k, plane, "point")?
            .ok_or_else(|| cmd_err(k, "missing required parameter \"placement.plane.point\""))?;
        let normal = req_vec3_raw(k, plane, "normal")?
            .ok_or_else(|| cmd_err(k, "missing required parameter \"placement.plane.normal\""))?;
        let normal = Vec3::new(normal[0], normal[1], normal[2]);
        if normal.length() <= 1e-12 {
            return Err(cmd_err(k, "\"placement.plane.normal\" must be non-zero"));
        }
        Ok(EmbossPlacement::Plane {
            point: Vec3::new(point[0] * scale, point[1] * scale, point[2] * scale),
            normal,
        })
    } else {
        Err(cmd_err(
            k,
            "\"placement\" must have either \"face\" or \"plane\"",
        ))
    }
}

#[allow(clippy::too_many_arguments)]
fn parse_command(
    k: usize,
    val: &Value,
    script_dir: &Path,
    font_dirs: &[PathBuf],
    scale: f64,
    out_dir: Option<&PathBuf>,
    out_dir_display: Option<&str>,
    output_checks: &mut Vec<(usize, PathBuf, String)>,
    pending_saves: &mut Vec<PathBuf>,
) -> Result<(Command, String), String> {
    let map = val
        .as_object()
        .ok_or_else(|| cmd_err(k, "command must be an object"))?;
    let raw_cmd = map
        .get("cmd")
        .and_then(|v| v.as_str())
        .ok_or_else(|| cmd_err(k, "missing required key \"cmd\""))?;
    let norm = raw_cmd.to_ascii_lowercase().replace('_', "-");
    match norm.as_str() {
        "import" => {
            check_keys(k, map, &["path", "name"])?;
            let path_s = req_str(k, map, "path")?;
            let resolved = resolve_input(script_dir, out_dir, &path_s);
            if !resolved.is_file() {
                return Err(cmd_err(
                    k,
                    format!("cannot read {path_s}: no such file. Check the path and try again"),
                ));
            }
            let ext = resolved
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "stl" | "obj" | "ply" | "3mf") {
                return Err(cmd_err(
                    k,
                    format!(
                        "cannot read {path_s}: unsupported format '.{ext}'. Fettle reads STL, OBJ, PLY, and 3MF"
                    ),
                ));
            }
            let name = opt_str(k, map, "name")?;
            Ok((
                Command::Import {
                    path_display: path_s,
                    path: resolved,
                    name,
                },
                "import".to_string(),
            ))
        }
        "add" => {
            let kind = req_str(k, map, "kind")?.to_ascii_lowercase();
            let name = opt_str(k, map, "name")?;
            let at_mm = req_vec3_len(k, map, "at", scale)?;
            match kind.as_str() {
                "box" | "wedge" => {
                    check_keys(k, map, &["kind", "size", "name", "at"])?;
                    let size = req_vec3_required_len(k, map, "size", scale)?;
                    for (n, v) in [("x", size.x), ("y", size.y), ("z", size.z)] {
                        if v.is_nan() || v <= 0.0 {
                            return Err(cmd_err(k, format!("\"size\" {n} must be positive")));
                        }
                    }
                    let spec = if kind == "box" {
                        PrimSpec::Box {
                            size: [size.x, size.y, size.z],
                        }
                    } else {
                        PrimSpec::Wedge {
                            size: [size.x, size.y, size.z],
                        }
                    };
                    Ok((Command::Add { spec, name, at_mm }, "add".to_string()))
                }
                "cylinder" => {
                    check_keys(
                        k,
                        map,
                        &["kind", "radius", "height", "segments", "name", "at"],
                    )?;
                    let radius = req_pos(k, map, "radius")? * scale;
                    let height = req_pos(k, map, "height")? * scale;
                    let segments = segment_param(k, map, "segments", 32)?;
                    Ok((
                        Command::Add {
                            spec: PrimSpec::Cylinder {
                                radius,
                                height,
                                segments,
                            },
                            name,
                            at_mm,
                        },
                        "add".to_string(),
                    ))
                }
                "sphere" => {
                    check_keys(
                        k,
                        map,
                        &["kind", "radius", "segments", "rings", "name", "at"],
                    )?;
                    let radius = req_pos(k, map, "radius")? * scale;
                    let segments = segment_param(k, map, "segments", 32)?;
                    let rings = segment_param(k, map, "rings", 16)?;
                    Ok((
                        Command::Add {
                            spec: PrimSpec::Sphere {
                                radius,
                                segments,
                                rings,
                            },
                            name,
                            at_mm,
                        },
                        "add".to_string(),
                    ))
                }
                "cone" => {
                    check_keys(
                        k,
                        map,
                        &[
                            "kind",
                            "radius",
                            "top_radius",
                            "height",
                            "segments",
                            "name",
                            "at",
                        ],
                    )?;
                    let radius = req_pos(k, map, "radius")? * scale;
                    let top_radius = opt_f64(k, map, "top_radius")?.unwrap_or(0.0) * scale;
                    if top_radius < 0.0 {
                        return Err(cmd_err(k, "\"top_radius\" must be zero or positive"));
                    }
                    let height = req_pos(k, map, "height")? * scale;
                    let segments = segment_param(k, map, "segments", 32)?;
                    Ok((
                        Command::Add {
                            spec: PrimSpec::Cone {
                                radius,
                                top_radius,
                                height,
                                segments,
                            },
                            name,
                            at_mm,
                        },
                        "add".to_string(),
                    ))
                }
                "torus" => {
                    check_keys(
                        k,
                        map,
                        &[
                            "kind",
                            "major_radius",
                            "minor_radius",
                            "segments",
                            "tube_segments",
                            "name",
                            "at",
                        ],
                    )?;
                    let major_radius = req_pos(k, map, "major_radius")? * scale;
                    let minor_radius = req_pos(k, map, "minor_radius")? * scale;
                    if major_radius <= minor_radius {
                        return Err(cmd_err(
                            k,
                            "\"major_radius\" must be greater than \"minor_radius\"",
                        ));
                    }
                    let segments = segment_param(k, map, "segments", 32)?;
                    let tube_segments = segment_param(k, map, "tube_segments", 16)?;
                    Ok((
                        Command::Add {
                            spec: PrimSpec::Torus {
                                major_radius,
                                minor_radius,
                                segments,
                                tube_segments,
                            },
                            name,
                            at_mm,
                        },
                        "add".to_string(),
                    ))
                }
                other => Err(cmd_err(
                    k,
                    format!(
                        "unknown primitive kind \"{other}\" (use box, cylinder, sphere, cone, torus, or wedge)"
                    ),
                )),
            }
        }
        "repair" => {
            check_keys(k, map, &["target", "targets", "thickness"])?;
            let targets = parse_targets(k, map)?;
            let thickness_mm = opt_f64(k, map, "thickness")?.unwrap_or(0.8) * scale;
            if thickness_mm.is_nan() || thickness_mm <= 0.0 {
                return Err(cmd_err(k, "\"thickness\" must be a positive number"));
            }
            Ok((
                Command::Repair {
                    targets,
                    thickness_mm,
                },
                "repair".to_string(),
            ))
        }
        "duplicate" => {
            check_keys(k, map, &["target", "targets"])?;
            Ok((
                Command::Duplicate {
                    targets: parse_targets(k, map)?,
                },
                "duplicate".to_string(),
            ))
        }
        "delete" => {
            check_keys(k, map, &["target", "targets"])?;
            Ok((
                Command::Delete {
                    targets: parse_targets(k, map)?,
                },
                "delete".to_string(),
            ))
        }
        "select" => {
            check_keys(k, map, &["targets"])?;
            let v = map
                .get("targets")
                .ok_or_else(|| cmd_err(k, "missing required parameter \"targets\""))?;
            let spec = match v {
                Value::String(s) if s == "all" => SelectSpec::All,
                Value::String(s) if s == "last" => SelectSpec::Last,
                Value::String(s) if !s.is_empty() => SelectSpec::List(vec![s.clone()]),
                Value::Array(arr) => {
                    if arr.is_empty() {
                        SelectSpec::Clear
                    } else {
                        let mut list = Vec::new();
                        for a in arr {
                            match a {
                                Value::String(s) if !s.is_empty() => list.push(s.clone()),
                                _ => {
                                    return Err(cmd_err(
                                        k,
                                        "\"targets\" must be an array of references",
                                    ));
                                }
                            }
                        }
                        SelectSpec::List(list)
                    }
                }
                _ => {
                    return Err(cmd_err(
                        k,
                        "\"targets\" must be an array, \"last\", \"all\", or []",
                    ));
                }
            };
            Ok((Command::Select { targets: spec }, "select".to_string()))
        }
        "move" => {
            check_keys(k, map, &["by", "target", "targets"])?;
            let by_mm = req_vec3_required_len(k, map, "by", scale)?;
            Ok((
                Command::Move {
                    by_mm,
                    targets: parse_targets(k, map)?,
                },
                "move".to_string(),
            ))
        }
        "rotate" => {
            check_keys(k, map, &["axis", "degrees", "euler", "target", "targets"])?;
            let euler = req_vec3_raw(k, map, "euler")?;
            let axis_str = map.get("axis");
            let degrees = opt_f64(k, map, "degrees")?;
            let targets = parse_targets(k, map)?;
            if let Some(e) = euler {
                if axis_str.is_some() || degrees.is_some() {
                    return Err(cmd_err(k, "specify either euler or axis+degrees, not both"));
                }
                return Ok((
                    Command::Rotate {
                        rotation: RotateSpec::Euler(e),
                        degrees: 0.0,
                        targets,
                    },
                    "rotate".to_string(),
                ));
            }
            let Some(axis_v) = axis_str else {
                return Err(cmd_err(
                    k,
                    "missing required parameter \"axis\" or \"euler\"",
                ));
            };
            let (axis, label) = match axis_v {
                Value::String(s) if matches!(s.as_str(), "x" | "y" | "z") => {
                    let v = match s.as_str() {
                        "x" => Vec3::new(1.0, 0.0, 0.0),
                        "y" => Vec3::new(0.0, 1.0, 0.0),
                        _ => Vec3::new(0.0, 0.0, 1.0),
                    };
                    (v, Some(s.clone()))
                }
                Value::Array(arr) if arr.len() == 3 => {
                    let mut a = [0.0; 3];
                    for (i, x) in arr.iter().enumerate() {
                        a[i] = x
                            .as_f64()
                            .filter(|v| v.is_finite())
                            .ok_or_else(|| cmd_err(k, "\"axis\" must be x, y, z, or [x,y,z]"))?;
                    }
                    let v = Vec3::new(a[0], a[1], a[2]);
                    if v.length() <= 1e-12 {
                        return Err(cmd_err(k, "\"axis\" vector must be non-zero"));
                    }
                    (v, None)
                }
                _ => return Err(cmd_err(k, "\"axis\" must be x, y, z, or [x,y,z]")),
            };
            let Some(deg) = degrees else {
                return Err(cmd_err(k, "missing required parameter \"degrees\""));
            };
            Ok((
                Command::Rotate {
                    rotation: RotateSpec::Axis { axis, label },
                    degrees: deg,
                    targets,
                },
                "rotate".to_string(),
            ))
        }
        "scale" => {
            check_keys(k, map, &["scale", "factor", "target", "targets"])?;
            let scale_v = req_vec3_raw(k, map, "scale")?;
            let factor = opt_f64(k, map, "factor")?;
            let targets = parse_targets(k, map)?;
            let factors = match (scale_v, factor) {
                (Some(s), None) => s,
                (None, Some(f)) => [f, f, f],
                (Some(_), Some(_)) => {
                    return Err(cmd_err(
                        k,
                        "specify either \"scale\" or \"factor\", not both",
                    ));
                }
                (None, None) => {
                    return Err(cmd_err(
                        k,
                        "missing required parameter \"scale\" or \"factor\"",
                    ));
                }
            };
            if factors.iter().any(|f| !f.is_finite() || *f <= 0.0) {
                return Err(cmd_err(k, "scale factors must be positive numbers"));
            }
            Ok((Command::Scale { factors, targets }, "scale".to_string()))
        }
        "snap" => {
            check_keys(k, map, &["mode", "step", "to", "target", "targets"])?;
            let mode_s = req_str(k, map, "mode")?;
            let mode = match mode_s.as_str() {
                "grid" => SnapMode::Grid,
                "vertex" => SnapMode::Vertex,
                "centre" | "center" => SnapMode::Centre,
                _ => return Err(cmd_err(k, "\"mode\" must be grid, vertex, or centre")),
            };
            let step_mm = opt_f64(k, map, "step")?.unwrap_or(1.0) * scale;
            if step_mm.is_nan() || step_mm <= 0.0 {
                return Err(cmd_err(k, "\"step\" must be a positive number"));
            }
            let to = opt_str(k, map, "to")?;
            if !matches!(mode, SnapMode::Grid) && to.is_none() {
                return Err(cmd_err(
                    k,
                    format!("\"to\" is required for snap mode \"{mode_s}\""),
                ));
            }
            Ok((
                Command::Snap {
                    mode,
                    step_mm,
                    to,
                    targets: parse_targets(k, map)?,
                },
                "snap".to_string(),
            ))
        }
        "group" => {
            check_keys(k, map, &["target", "targets", "name"])?;
            Ok((
                Command::Group {
                    targets: parse_targets(k, map)?,
                    name: opt_str(k, map, "name")?,
                },
                "group".to_string(),
            ))
        }
        "ungroup" => {
            check_keys(k, map, &["target", "targets"])?;
            let targets = parse_targets(k, map)?;
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "ungroup takes a single target"));
            }
            let target = targets.and_then(|t| t.into_iter().next());
            Ok((Command::Ungroup { target }, "ungroup".to_string()))
        }
        "boolean" => {
            check_keys(k, map, &["op", "target", "targets", "name"])?;
            let op_s = req_str(k, map, "op")?.to_ascii_lowercase();
            let op = match op_s.as_str() {
                "merge" => BoolOpSpec::Merge,
                "subtract" => BoolOpSpec::Subtract,
                "intersect" => BoolOpSpec::Intersect,
                _ => return Err(cmd_err(k, "\"op\" must be merge, subtract, or intersect")),
            };
            Ok((
                Command::Boolean {
                    op,
                    targets: parse_targets(k, map)?,
                    name: opt_str(k, map, "name")?,
                },
                "boolean".to_string(),
            ))
        }
        "cut" => {
            check_keys(k, map, &["plane", "keep", "target", "targets"])?;
            let plane = parse_plane(k, map, scale)?;
            let keep = req_str(k, map, "keep")?;
            if !matches!(keep.as_str(), "top" | "bottom" | "both") {
                return Err(cmd_err(k, "\"keep\" must be top, bottom, or both"));
            }
            let targets = parse_targets(k, map)?;
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "cut takes a single target"));
            }
            Ok((
                Command::Cut {
                    plane,
                    keep,
                    target: targets.and_then(|t| t.into_iter().next()),
                },
                "cut".to_string(),
            ))
        }
        "hollow" => {
            check_keys(k, map, &["thickness", "target", "targets"])?;
            let thickness_mm = req_pos(k, map, "thickness")? * scale;
            let targets = parse_targets(k, map)?;
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "hollow takes a single target"));
            }
            Ok((
                Command::Hollow {
                    thickness_mm,
                    target: targets.and_then(|t| t.into_iter().next()),
                },
                "hollow".to_string(),
            ))
        }
        "simplify" => {
            check_keys(k, map, &["ratio", "target_tris", "target", "targets"])?;
            let ratio = opt_f64(k, map, "ratio")?;
            let target_tris = opt_int(k, map, "target_tris")?;
            let targets = parse_targets(k, map)?;
            let spec = match (ratio, target_tris) {
                (Some(r), None) => {
                    if !(r > 0.0 && r < 1.0) {
                        return Err(cmd_err(k, "\"ratio\" must be a decimal in (0, 1)"));
                    }
                    SimplifySpec::Ratio(r)
                }
                (None, Some(t)) => {
                    if t < 2 {
                        return Err(cmd_err(k, "\"target_tris\" must be an integer >= 2"));
                    }
                    SimplifySpec::Target(t as usize)
                }
                (Some(_), Some(_)) => {
                    return Err(cmd_err(
                        k,
                        "specify either \"ratio\" or \"target_tris\", not both",
                    ));
                }
                (None, None) => {
                    return Err(cmd_err(
                        k,
                        "missing required parameter \"ratio\" or \"target_tris\"",
                    ));
                }
            };
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "simplify takes a single target"));
            }
            Ok((
                Command::Simplify {
                    spec,
                    target: targets.and_then(|t| t.into_iter().next()),
                },
                "simplify".to_string(),
            ))
        }
        "emboss" => {
            check_keys(
                k,
                map,
                &[
                    "text",
                    "font",
                    "size",
                    "depth",
                    "mode",
                    "placement",
                    "target",
                    "targets",
                ],
            )?;
            let text = req_str(k, map, "text")?;
            let font_name = req_str(k, map, "font")?;
            let size_mm = req_pos(k, map, "size")? * scale;
            let depth_mm = req_pos(k, map, "depth")? * scale;
            let mode_s = req_str(k, map, "mode")?;
            let raised = match mode_s.as_str() {
                "raised" => true,
                "engraved" => false,
                _ => return Err(cmd_err(k, "\"mode\" must be raised or engraved")),
            };
            let placement = parse_placement(k, map, scale)?;
            let font_path = resolve_font(&font_name, script_dir, out_dir, font_dirs).ok_or_else(|| {
                cmd_err(
                    k,
                    format!(
                        "cannot read font {font_name}: no such file. Check the path and try again."
                    ),
                )
            })?;
            let targets = parse_targets(k, map)?;
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "emboss takes a single target"));
            }
            Ok((
                Command::Emboss {
                    text,
                    font_path,
                    font_display: font_name.clone(),
                    size_mm,
                    depth_mm,
                    raised,
                    placement,
                    target: targets.and_then(|t| t.into_iter().next()),
                },
                "emboss".to_string(),
            ))
        }
        "settle" => {
            check_keys(k, map, &["face", "target", "targets"])?;
            let face = match map.get("face") {
                None => None,
                Some(Value::String(s))
                    if matches!(
                        s.as_str(),
                        "top" | "bottom" | "left" | "right" | "front" | "back"
                    ) =>
                {
                    Some(SettleFace::Named(s.clone()))
                }
                Some(v) if v.is_i64() || v.is_u64() => {
                    let i = v.as_i64().unwrap_or(-1);
                    if i < 0 {
                        return Err(cmd_err(k, "\"face\" index must be >= 0"));
                    }
                    Some(SettleFace::Index(i as usize))
                }
                _ => {
                    return Err(cmd_err(
                        k,
                        "\"face\" must be top, bottom, left, right, front, back, or a face index",
                    ));
                }
            };
            let targets = parse_targets(k, map)?;
            if targets.as_ref().is_some_and(|t| t.len() > 1) {
                return Err(cmd_err(k, "settle takes a single target"));
            }
            Ok((
                Command::Settle {
                    face,
                    target: targets.and_then(|t| t.into_iter().next()),
                },
                "settle".to_string(),
            ))
        }
        "lithophane" | "relief" => {
            check_keys(
                k,
                map,
                &[
                    "image",
                    "width",
                    "height",
                    "min_thickness",
                    "max_thickness",
                    "resolution",
                    "invert",
                    "name",
                ],
            )?;
            let image_s = req_str(k, map, "image")?;
            let image_path = resolve_input(script_dir, out_dir, &image_s);
            if !image_path.is_file() {
                return Err(cmd_err(
                    k,
                    format!("cannot read {image_s}: no such file. Check the path and try again"),
                ));
            }
            let ext = image_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "png" {
                return Err(cmd_err(k, "\"image\" must be a PNG file"));
            }
            let width_mm = req_pos(k, map, "width")? * scale;
            let height_mm = req_pos(k, map, "height")? * scale;
            let min_thickness_mm = req_pos(k, map, "min_thickness")? * scale;
            let max_thickness_mm = req_pos(k, map, "max_thickness")? * scale;
            if max_thickness_mm.is_nan()
                || min_thickness_mm.is_nan()
                || max_thickness_mm <= min_thickness_mm
            {
                return Err(cmd_err(
                    k,
                    "\"max_thickness\" must be greater than \"min_thickness\"",
                ));
            }
            let resolution_mm = opt_f64(k, map, "resolution")?.unwrap_or(0.5) * scale;
            if resolution_mm.is_nan() || resolution_mm <= 0.0 {
                return Err(cmd_err(k, "\"resolution\" must be a positive number"));
            }
            let nx = ((width_mm / resolution_mm).round() as i64).clamp(2, 2048) as usize;
            let ny = ((height_mm / resolution_mm).round() as i64).clamp(2, 2048) as usize;
            if nx * ny > 4_000_000 {
                return Err(cmd_err(
                    k,
                    "lithophane resolution is too fine for the requested size",
                ));
            }
            let invert = match map.get("invert") {
                None => false,
                Some(Value::Bool(b)) => *b,
                Some(_) => return Err(cmd_err(k, "\"invert\" must be true or false")),
            };
            let name = opt_str(k, map, "name")?;
            Ok((
                Command::Lithophane {
                    image_path,
                    image_display: image_s,
                    width_mm,
                    height_mm,
                    min_thickness_mm,
                    max_thickness_mm,
                    resolution_mm,
                    invert,
                    name,
                },
                if norm == "relief" {
                    "relief".to_string()
                } else {
                    "lithophane".to_string()
                },
            ))
        }
        "set-color" => {
            check_keys(k, map, &["color", "target", "targets"])?;
            let color_s = req_str(k, map, "color")?;
            let color = Rgb::parse_hex(&color_s)
                .ok_or_else(|| cmd_err(k, "\"color\" must be a hex colour like \"#RRGGBB\""))?;
            Ok((
                Command::SetColor {
                    color,
                    targets: parse_targets(k, map)?,
                },
                "set-color".to_string(),
            ))
        }
        "undo" => {
            check_keys(k, map, &[])?;
            Ok((Command::Undo, "undo".to_string()))
        }
        "redo" => {
            check_keys(k, map, &[])?;
            Ok((Command::Redo, "redo".to_string()))
        }
        "save" => {
            check_keys(k, map, &["path"])?;
            let path_s = req_str(k, map, "path")?;
            let ext = Path::new(&path_s)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "fettle" {
                return Err(cmd_err(k, "save path must end with .fettle"));
            }
            let (path, display) = resolve_output(script_dir, out_dir, out_dir_display, &path_s);
            output_checks.push((k, path.clone(), display.clone()));
            pending_saves.push(path.clone());
            Ok((
                Command::Save {
                    path,
                    display_path: display,
                },
                "save".to_string(),
            ))
        }
        "open" => {
            check_keys(k, map, &["path"])?;
            let path_s = req_str(k, map, "path")?;
            let ext = Path::new(&path_s)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "fettle" {
                return Err(cmd_err(k, "open path must end with .fettle"));
            }
            let script_cand = resolve_input(script_dir, None, &path_s);
            let out_cand = out_dir.map(|b| b.join(path_s.trim_start_matches("./")));
            let resolved = if script_cand.is_file() || pending_saves.contains(&script_cand) {
                script_cand
            } else if let Some(c) = out_cand {
                if c.is_file() || pending_saves.contains(&c) {
                    c
                } else {
                    script_cand
                }
            } else {
                script_cand
            };
            if !resolved.is_file() && !pending_saves.contains(&resolved) {
                return Err(cmd_err(
                    k,
                    format!("cannot open {path_s}: no such file. Check the path and try again."),
                ));
            }
            Ok((
                Command::Open {
                    path: resolved,
                    display_path: path_s,
                },
                "open".to_string(),
            ))
        }
        "export" => {
            check_keys(k, map, &["path", "target", "targets"])?;
            let path_s = req_str(k, map, "path")?;
            let ext = Path::new(&path_s)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !matches!(ext.as_str(), "stl" | "obj" | "ply" | "3mf") {
                return Err(cmd_err(
                    k,
                    format!(
                        "unsupported output format '.{ext}'. Fettle writes STL, OBJ, PLY, and 3MF"
                    ),
                ));
            }
            let (path, display) = resolve_output(script_dir, out_dir, out_dir_display, &path_s);
            output_checks.push((k, path.clone(), display.clone()));
            Ok((
                Command::Export {
                    path,
                    display_path: display,
                    targets: parse_targets(k, map)?,
                },
                "export".to_string(),
            ))
        }
        _ => Err(cmd_err(k, format!("unknown command \"{raw_cmd}\""))),
    }
}

fn resolve_font(
    font: &str,
    script_dir: &Path,
    out_dir: Option<&PathBuf>,
    font_dirs: &[PathBuf],
) -> Option<PathBuf> {
    let p = Path::new(font);
    if p.is_absolute() {
        return p.is_file().then(|| p.to_path_buf());
    }
    let cand = script_dir.join(p);
    if cand.is_file() {
        return Some(cand);
    }
    if let Some(base) = out_dir {
        let c = base.join(p);
        if c.is_file() {
            return Some(c);
        }
    }
    if font.contains('/') || font.contains('\\') {
        return None;
    }
    for d in font_dirs {
        let c = d.join(p);
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

fn parse_script(opts: &RunOptions) -> Result<ParsedScript, String> {
    let bytes =
        std::fs::read(&opts.script_path).map_err(|e| {
            format!(
                "cannot read {}: {}",
                opts.script_display,
                match e.kind() {
                    std::io::ErrorKind::NotFound =>
                        "no such file. Check the path and try again.".to_string(),
                    std::io::ErrorKind::PermissionDenied =>
                        "permission denied. Check that you can read the file and try again."
                            .to_string(),
                    _ => "the file could not be read. Check the path and try again.".to_string(),
                }
            )
        })?;
    let value: Value = serde_json::from_slice(&bytes)
        .map_err(|_| "invalid script JSON (the file is not valid JSON).".to_string())?;
    let map = value
        .as_object()
        .ok_or_else(|| "the script must be a JSON object.".to_string())?;
    for key in map.keys() {
        if !["version", "unit", "commands"].contains(&key.as_str()) {
            return Err(format!("unknown key \"{key}\"."));
        }
    }
    let version = match map.get("version") {
        None => return Err("missing required key \"version\".".to_string()),
        Some(v) => {
            let Some(v) = v.as_u64() else {
                return Err(format!(
                    "unsupported script version {v}; this build supports 1."
                ));
            };
            if v != 1 {
                return Err(format!(
                    "unsupported script version {v}; this build supports 1."
                ));
            }
            v as u32
        }
    };
    let unit = match map.get("unit") {
        None => "mm".to_string(),
        Some(Value::String(s)) if matches!(s.as_str(), "mm" | "cm" | "in") => s.clone(),
        Some(_) => return Err("unit must be \"mm\", \"cm\", or \"in\".".to_string()),
    };
    let scale = match unit.as_str() {
        "mm" => 1.0,
        "cm" => 10.0,
        "in" => 25.4,
        _ => 1.0,
    };
    let cmds_v = map
        .get("commands")
        .ok_or_else(|| "missing required key \"commands\".".to_string())?;
    let arr = cmds_v
        .as_array()
        .ok_or_else(|| "\"commands\" must be an array.".to_string())?;
    let script_dir = opts
        .script_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let mut commands = Vec::with_capacity(arr.len());
    let mut names = Vec::with_capacity(arr.len());
    let mut output_checks = Vec::new();
    let mut pending_saves: Vec<PathBuf> = Vec::new();
    for (idx, val) in arr.iter().enumerate() {
        let k = idx + 1;
        let (cmd, name) = parse_command(
            k,
            val,
            &script_dir,
            &opts.font_dirs,
            scale,
            opts.out_dir.as_ref(),
            opts.out_dir_display.as_deref(),
            &mut output_checks,
            &mut pending_saves,
        )?;
        commands.push(cmd);
        names.push(name);
    }
    Ok(ParsedScript {
        version,
        unit,
        unit_scale: scale,
        commands,
        cmd_names: names,
        output_checks,
    })
}

fn check_outputs(opts: &RunOptions, outputs: &[(usize, PathBuf, String)]) -> Result<(), String> {
    if let Some(dir) = &opts.out_dir
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        {
            let dd = opts.out_dir_display.as_deref().unwrap_or("output folder");
            return Err(match e.kind() {
                std::io::ErrorKind::PermissionDenied => format!(
                    "cannot write {dd}: permission denied. Choose a writable path with -o <dir>."
                ),
                _ => format!(
                    "cannot write {dd}: the folder could not be created. Choose another path with -o <dir>."
                ),
            });
        }
    }
    for (idx, path, display) in outputs {
        let k = idx + 1;
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
        if let Some(par) = parent {
            if let Err(e) = std::fs::create_dir_all(par) {
                let msg = match e.kind() {
                    std::io::ErrorKind::PermissionDenied => format!(
                        "cannot write {display}: permission denied. Choose a writable path with -o <dir> or fix the script path"
                    ),
                    _ => format!(
                        "cannot write {display}: the folder does not exist. Create it or choose another path with -o <dir>"
                    ),
                };
                return Err(cmd_err(k, msg));
            }
            if path.is_dir() {
                return Err(cmd_err(
                    k,
                    format!("cannot write {display}: that path is a folder"),
                ));
            }
            if path.exists()
                && let Ok(meta) = std::fs::metadata(path)
                && meta.permissions().readonly()
            {
                return Err(cmd_err(
                    k,
                    format!(
                        "cannot write {display}: permission denied. Choose a writable path with -o <dir> or fix the script path"
                    ),
                ));
            }
            let probe = par.join(format!(".fettle_probe_{}_{}", std::process::id(), idx));
            match std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&probe)
            {
                Ok(_) => {
                    let _ = std::fs::remove_file(&probe);
                }
                Err(e) => {
                    let msg = match e.kind() {
                        std::io::ErrorKind::PermissionDenied => format!(
                            "cannot write {display}: permission denied. Choose a writable path with -o <dir> or fix the script path"
                        ),
                        std::io::ErrorKind::NotFound => format!(
                            "cannot write {display}: the folder does not exist. Create it or choose another path with -o <dir>"
                        ),
                        _ => format!(
                            "cannot write {display}: the output path is not writable. Choose another path"
                        ),
                    };
                    return Err(cmd_err(k, msg));
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::needless_range_loop)]
fn column_major(m: &fettle_geom::Mat4) -> Vec<f64> {
    let mut out = Vec::with_capacity(16);
    for c in 0..4 {
        for r in 0..4 {
            out.push(m.m[r][c]);
        }
    }
    out
}

fn cmd_word(n: usize) -> String {
    if n == 1 {
        "command".to_string()
    } else {
        "commands".to_string()
    }
}

fn round3(v: f64) -> f64 {
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

fn scene_json(engine: &Engine) -> Value {
    let mut objects = Vec::new();
    for o in &engine.scene.objects {
        let bbox = if o.mesh.tris.is_empty() {
            None
        } else {
            let b = o.world_bbox();
            Some(json!([
                round3(b.min.x),
                round3(b.min.y),
                round3(b.min.z),
                round3(b.max.x),
                round3(b.max.y),
                round3(b.max.z)
            ]))
        };
        objects.push(json!({
            "id": o.id,
            "name": o.name,
            "kind": o.kind,
            "parent": o.parent,
            "colour": o.color.map(|c| c.to_hex()),
            "visible": o.visible,
            "triangles": o.mesh.tris.len(),
            "bbox_mm": bbox,
            "transform": column_major(&o.transform),
        }));
    }
    let groups: Vec<Value> = engine
        .scene
        .groups
        .iter()
        .map(|g| {
            json!({
                "id": g.id,
                "name": g.name,
                "parent": g.parent,
                "children": g.children,
                "visible": g.visible,
            })
        })
        .collect();
    json!({
        "objects": objects,
        "groups": groups,
    })
}

/// Run a script end to end. Preflight errors return `RunFailure` with no
/// stdout; runtime failures stop at the failing command with the exact UX
/// framing and report.
pub fn run_script(opts: RunOptions) -> Result<RunResult, RunFailure> {
    let parsed = parse_script(&opts).map_err(|msg| {
        if msg.starts_with("cannot read ") {
            RunFailure::Cli(msg)
        } else {
            RunFailure::Script(msg)
        }
    })?;
    check_outputs(&opts, &parsed.output_checks).map_err(RunFailure::Script)?;
    let script_display = opts.script_display.clone();
    let unit_desc = if parsed.unit == "mm" {
        format!("unit {}", parsed.unit)
    } else {
        format!("unit {}, converted to mm", parsed.unit)
    };
    let total = parsed.commands.len();
    let mut stdout = Vec::new();
    stdout.push(format!(
        "fettle run — {script_display} ({unit_desc}, {total} {}).",
        cmd_word(total)
    ));
    let mut stderr = Vec::new();
    let mut engine = Engine::new();
    let mut cmd_records: Vec<Value> = Vec::new();
    let mut exit_code = 0;
    let mut status = "ok";
    let mut failed_command: Option<usize> = None;
    let mut executed = 0usize;
    for (idx, cmd) in parsed.commands.iter().enumerate() {
        let k = idx + 1;
        let cmd_name = &parsed.cmd_names[idx];
        match engine.execute(cmd) {
            Ok(out) => {
                stdout.push(out.result.clone());
                for extra in &out.extra_lines {
                    stdout.push(extra.clone());
                }
                executed += 1;
                let mut rec = Map::new();
                rec.insert("index".into(), json!(k));
                rec.insert("cmd".into(), json!(cmd_name));
                rec.insert("status".into(), json!("ok"));
                rec.insert("result".into(), json!(out.result));
                rec.insert("object_ids".into(), json!(out.object_ids));
                if let Some(inputs) = &out.inputs {
                    rec.insert("inputs".into(), json!(inputs));
                }
                if let Some(empty) = out.empty {
                    rec.insert("empty".into(), json!(empty));
                }
                // Preserve any extra stdout lines (e.g. boolean deep-repair
                // notes, import notes) in the machine-readable report too.
                if !out.extra_lines.is_empty() {
                    rec.insert("extra_lines".into(), json!(out.extra_lines));
                }
                cmd_records.push(Value::Object(rec));
            }
            Err(e) => {
                let emsg = if e.message.ends_with('.') {
                    e.message.clone()
                } else {
                    format!("{}.", e.message)
                };
                stderr.push(format!("error: command {k} ({cmd_name}): {emsg}"));
                stdout.push(format!(
                    "Script stopped at command {k} of {total} — {} {} run, 1 error.",
                    k - 1,
                    cmd_word(k - 1)
                ));
                let mut rec = Map::new();
                rec.insert("index".into(), json!(k));
                rec.insert("cmd".into(), json!(cmd_name));
                rec.insert("status".into(), json!("error"));
                rec.insert("result".into(), json!(emsg));
                if let Some(reason) = e.reason {
                    rec.insert("reason".into(), json!(reason.code()));
                }
                rec.insert("object_ids".into(), json!([]));
                cmd_records.push(Value::Object(rec));
                for j in (k + 1)..=total {
                    let mut srec = Map::new();
                    srec.insert("index".into(), json!(j));
                    srec.insert("cmd".into(), json!(parsed.cmd_names[j - 1]));
                    srec.insert("status".into(), json!("skipped"));
                    srec.insert("result".into(), json!(""));
                    srec.insert("object_ids".into(), json!([]));
                    cmd_records.push(Value::Object(srec));
                }
                exit_code = e.exit_code;
                status = if e.exit_code == 2 {
                    "error"
                } else {
                    "operation_failed"
                };
                failed_command = Some(k);
                break;
            }
        }
    }
    if exit_code == 0 {
        stdout.push(format!(
            "Script finished — {total} {}, 0 errors.",
            cmd_word(total)
        ));
    }
    let commands_run = if failed_command.is_some() {
        executed
    } else {
        total
    };
    let report = json!({
        "schema": "fettle.run-report/1",
        "script": script_display,
        "unit": parsed.unit,
        "unit_scale_to_mm": parsed.unit_scale,
        "version": parsed.version,
        "status": status,
        "commands_total": total,
        "commands_run": commands_run,
        "errors": if failed_command.is_some() { 1 } else { 0 },
        "failed_command": failed_command,
        "commands": cmd_records,
        "scene": scene_json(&engine),
        "undo_depth": engine.undo_depth(),
        "redo_depth": engine.redo_depth(),
        "outputs": engine.outputs,
    });
    Ok(RunResult {
        exit_code,
        stdout,
        stderr,
        report,
    })
}

/// Introspect a command outcome for tests (unused outside tests).
#[allow(dead_code)]
pub fn exec_one_for_test(engine: &mut Engine, cmd: &Command) -> Result<Outcome, ExecError> {
    engine.execute(cmd)
}

pub fn fmt_num_for_test(v: f64) -> String {
    fmt_len(v)
}

pub fn fmt_int_for_test(n: usize) -> String {
    fmt_int(n)
}
