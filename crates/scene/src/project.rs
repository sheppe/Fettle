// SPDX-License-Identifier: MIT
//! `.fettle` project format: `format: "fettle-project"` + `version: 1` JSON
//! scene graph followed by a lossless little-endian binary mesh payload.
//!
//! Container layout (all integers little-endian):
//!   magic      8 bytes  b"FETTLEP1"
//!   json_len   u64      byte length of the UTF-8 JSON scene graph
//!   payload_len u64     byte length of the binary mesh payload
//!   json       json_len bytes
//!   payload    payload_len bytes
//!
//! The JSON scene graph holds object metadata in scene order (id, name, kind,
//! parent, visible, colour, row-major 4x4 transform, vertex_count,
//! triangle_count) plus groups, selection, next_id and name counters.
//! The payload holds, for each object in scene order:
//!   vertex_count  × 3 × f64 (x, y, z)
//!   triangle_count × 3 × u32 (indices)

use crate::model::{Fnv, Group, ObjId, Object, Rgb, Scene};
use fettle_geom::{Mat4, Mesh, Vec3};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const PROJECT_FORMAT: &str = "fettle-project";
pub const PROJECT_VERSION: u32 = 1;
pub const MAGIC: &[u8; 8] = b"FETTLEP1";

const MAX_JSON_BYTES: u64 = 64 * 1024 * 1024;
const MAX_PAYLOAD_BYTES: u64 = 512 * 1024 * 1024;
const MAX_OBJECTS: usize = 100_000;
const MAX_VERTICES: u64 = 50_000_000;
const MAX_TRIANGLES: u64 = 100_000_000;

#[derive(Debug)]
pub enum ProjectError {
    Newer(u64),
    Unsupported(u64),
    Corrupt,
    Incomplete,
    Impossible,
    Io(std::io::Error),
}

impl ProjectError {
    pub fn message(&self, path: &str) -> String {
        match self {
            ProjectError::Newer(v) => format!(
                "cannot open {path}: this project was saved by a newer Fettle (format version {v}); this build supports up to {PROJECT_VERSION}. Update Fettle to open it."
            ),
            ProjectError::Unsupported(v) => format!(
                "cannot open {path}: project format version {v} is not supported by this build (supports {PROJECT_VERSION})."
            ),
            ProjectError::Corrupt => format!(
                "cannot open {path}: the project file is corrupt or truncated (invalid scene data). Re-save the project or restore a backup."
            ),
            ProjectError::Incomplete => format!(
                "cannot open {path}: the project file is incomplete (mesh data is missing or truncated)."
            ),
            ProjectError::Impossible => format!(
                "cannot open {path}: the project file declares an impossible mesh size and was rejected."
            ),
            ProjectError::Io(e) => match e.kind() {
                std::io::ErrorKind::NotFound => {
                    format!("cannot open {path}: no such file. Check the path and try again.")
                }
                std::io::ErrorKind::PermissionDenied => {
                    format!(
                        "cannot open {path}: permission denied. Check that you can read the file and try again."
                    )
                }
                _ => format!(
                    "cannot open {path}: the project file could not be read. Check the path and try again."
                ),
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MeshRef {
    vertex_count: u64,
    triangle_count: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ObjectDoc {
    id: u64,
    name: String,
    kind: String,
    parent: Option<u64>,
    visible: bool,
    colour: Option<String>,
    /// Row-major 4x4 affine matrix (same layout as the in-memory Mat4).
    transform: [[f64; 4]; 4],
    mesh: MeshRef,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct GroupDoc {
    id: u64,
    name: String,
    parent: Option<u64>,
    visible: bool,
    children: Vec<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SceneDoc {
    objects: Vec<ObjectDoc>,
    groups: Vec<GroupDoc>,
    selection: Vec<u64>,
    next_id: u64,
    counters: std::collections::BTreeMap<String, u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ProjectDoc {
    format: String,
    version: u32,
    scene: SceneDoc,
}

fn push_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn read_u64(bytes: &[u8], off: usize) -> Option<u64> {
    let end = off.checked_add(8)?;
    let slice = bytes.get(off..end)?;
    Some(u64::from_le_bytes(slice.try_into().ok()?))
}

/// Deterministic byte encoding of a scene as a `.fettle` container.
pub fn encode_scene(scene: &Scene) -> Vec<u8> {
    let mut payload: Vec<u8> = Vec::new();
    let mut objects = Vec::with_capacity(scene.objects.len());
    for o in &scene.objects {
        objects.push(ObjectDoc {
            id: o.id,
            name: o.name.clone(),
            kind: o.kind.clone(),
            parent: o.parent,
            visible: o.visible,
            colour: o.color.map(|c| c.to_hex()),
            transform: o.transform.m,
            mesh: MeshRef {
                vertex_count: o.mesh.positions.len() as u64,
                triangle_count: o.mesh.tris.len() as u64,
            },
        });
        for p in &o.mesh.positions {
            push_u64(&mut payload, p.x.to_bits());
            push_u64(&mut payload, p.y.to_bits());
            push_u64(&mut payload, p.z.to_bits());
        }
        for t in &o.mesh.tris {
            payload.extend_from_slice(&t[0].to_le_bytes());
            payload.extend_from_slice(&t[1].to_le_bytes());
            payload.extend_from_slice(&t[2].to_le_bytes());
        }
    }
    let doc = ProjectDoc {
        format: PROJECT_FORMAT.to_string(),
        version: PROJECT_VERSION,
        scene: SceneDoc {
            objects,
            groups: scene
                .groups
                .iter()
                .map(|g| GroupDoc {
                    id: g.id,
                    name: g.name.clone(),
                    parent: g.parent,
                    visible: g.visible,
                    children: g.children.clone(),
                })
                .collect(),
            selection: scene.selection.clone(),
            next_id: scene.next_id,
            counters: scene.counters.clone(),
        },
    };
    let json = serde_json::to_vec(&doc).expect("project doc serialises");
    let mut out = Vec::with_capacity(8 + 16 + json.len() + payload.len());
    out.extend_from_slice(MAGIC);
    push_u64(&mut out, json.len() as u64);
    push_u64(&mut out, payload.len() as u64);
    out.extend_from_slice(&json);
    out.extend_from_slice(&payload);
    out
}

fn parse_and_check_version(json_bytes: &[u8]) -> Result<serde_json::Value, ProjectError> {
    let v: serde_json::Value =
        serde_json::from_slice(json_bytes).map_err(|_| ProjectError::Corrupt)?;
    let format = v
        .get("format")
        .and_then(|f| f.as_str())
        .ok_or(ProjectError::Corrupt)?;
    if format != PROJECT_FORMAT {
        return Err(ProjectError::Corrupt);
    }
    let version = v
        .get("version")
        .and_then(|x| x.as_u64())
        .ok_or(ProjectError::Corrupt)?;
    if version > PROJECT_VERSION as u64 {
        return Err(ProjectError::Newer(version));
    }
    if version < 1 {
        return Err(ProjectError::Unsupported(version));
    }
    Ok(v)
}

/// Legacy migration hook. Version 0 was never released; it is rejected with
/// the explicit unsupported-older error by `parse_and_check_version`.
#[allow(dead_code)]
fn migrate_v0(_doc: serde_json::Value) -> Result<ProjectDoc, ProjectError> {
    Err(ProjectError::Unsupported(0))
}

/// Decode a `.fettle` container with hostile-input guards.
pub fn decode_scene(bytes: &[u8]) -> Result<Scene, ProjectError> {
    if bytes.len() < 8 + 16 {
        return Err(ProjectError::Corrupt);
    }
    if &bytes[0..8] != MAGIC {
        return Err(ProjectError::Corrupt);
    }
    let json_len = read_u64(bytes, 8).ok_or(ProjectError::Corrupt)?;
    let payload_len = read_u64(bytes, 16).ok_or(ProjectError::Corrupt)?;
    if json_len > MAX_JSON_BYTES || payload_len > MAX_PAYLOAD_BYTES {
        return Err(ProjectError::Impossible);
    }
    let json_start = 24usize;
    let json_end = json_start
        .checked_add(json_len as usize)
        .ok_or(ProjectError::Impossible)?;
    if json_end > bytes.len() {
        return Err(ProjectError::Corrupt);
    }
    let json_bytes = &bytes[json_start..json_end];
    let _checked = parse_and_check_version(json_bytes)?;
    let doc: ProjectDoc = serde_json::from_slice(json_bytes).map_err(|_| ProjectError::Corrupt)?;
    let payload_start = json_end;
    let payload_end = payload_start
        .checked_add(payload_len as usize)
        .ok_or(ProjectError::Impossible)?;
    if payload_end > bytes.len() {
        return Err(ProjectError::Incomplete);
    }
    if payload_end < bytes.len() {
        return Err(ProjectError::Corrupt);
    }
    let payload = &bytes[payload_start..payload_end];
    if doc.scene.objects.len() > MAX_OBJECTS || doc.scene.groups.len() > MAX_OBJECTS * 4 {
        return Err(ProjectError::Impossible);
    }
    // Validate declared mesh sizes against limits and actual payload length.
    let mut need: u64 = 0;
    for o in &doc.scene.objects {
        if o.mesh.vertex_count > MAX_VERTICES || o.mesh.triangle_count > MAX_TRIANGLES {
            return Err(ProjectError::Impossible);
        }
        let v_bytes = o
            .mesh
            .vertex_count
            .checked_mul(24)
            .ok_or(ProjectError::Impossible)?;
        let t_bytes = o
            .mesh
            .triangle_count
            .checked_mul(12)
            .ok_or(ProjectError::Impossible)?;
        need = need
            .checked_add(v_bytes)
            .and_then(|x| x.checked_add(t_bytes))
            .ok_or(ProjectError::Impossible)?;
        if need > MAX_PAYLOAD_BYTES {
            return Err(ProjectError::Impossible);
        }
    }
    if need > payload_len {
        return Err(ProjectError::Incomplete);
    }
    if need < payload_len {
        // Extra trailing bytes are not part of the format.
        return Err(ProjectError::Corrupt);
    }
    let mut pos = 0usize;
    let mut objects = Vec::with_capacity(doc.scene.objects.len());
    for od in &doc.scene.objects {
        let vc = od.mesh.vertex_count as usize;
        let tc = od.mesh.triangle_count as usize;
        let mut positions = Vec::with_capacity(vc);
        for _ in 0..vc {
            let x = f64::from_bits(read_u64(payload, pos).ok_or(ProjectError::Incomplete)?);
            let y = f64::from_bits(read_u64(payload, pos + 8).ok_or(ProjectError::Incomplete)?);
            let z = f64::from_bits(read_u64(payload, pos + 16).ok_or(ProjectError::Incomplete)?);
            pos += 24;
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return Err(ProjectError::Corrupt);
            }
            positions.push(Vec3::new(x, y, z));
        }
        let mut tris = Vec::with_capacity(tc);
        for _ in 0..tc {
            let a = payload.get(pos..pos + 4).ok_or(ProjectError::Incomplete)?;
            let b = payload
                .get(pos + 4..pos + 8)
                .ok_or(ProjectError::Incomplete)?;
            let c = payload
                .get(pos + 8..pos + 12)
                .ok_or(ProjectError::Incomplete)?;
            pos += 12;
            let ia = u32::from_le_bytes(a.try_into().unwrap()) as usize;
            let ib = u32::from_le_bytes(b.try_into().unwrap()) as usize;
            let ic = u32::from_le_bytes(c.try_into().unwrap()) as usize;
            if ia >= vc || ib >= vc || ic >= vc {
                return Err(ProjectError::Corrupt);
            }
            tris.push([ia as u32, ib as u32, ic as u32]);
        }
        let color = match &od.colour {
            Some(hex) => Some(Rgb::parse_hex(hex).ok_or(ProjectError::Corrupt)?),
            None => None,
        };
        let transform = Mat4 { m: od.transform };
        if !transform.is_finite() {
            return Err(ProjectError::Corrupt);
        }
        objects.push(Object {
            id: od.id,
            name: od.name.clone(),
            kind: od.kind.clone(),
            parent: od.parent,
            mesh: Mesh { positions, tris },
            transform,
            color,
            visible: od.visible,
        });
    }
    let groups = doc
        .scene
        .groups
        .iter()
        .map(|g| Group {
            id: g.id,
            name: g.name.clone(),
            parent: g.parent,
            children: g.children.clone(),
            visible: g.visible,
        })
        .collect();
    Ok(Scene {
        objects,
        groups,
        selection: doc.scene.selection,
        next_id: doc.scene.next_id,
        counters: doc.scene.counters,
    })
}

fn write_error_message(path: &str, e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => format!(
            "cannot write {path}: permission denied. Choose a writable path with -o <dir> or fix the script path."
        ),
        std::io::ErrorKind::NotFound => format!(
            "cannot write {path}: the folder does not exist. Create it or choose another path with -o <dir>."
        ),
        _ => format!(
            "cannot write {path}: the project file could not be written. Choose another path."
        ),
    }
}

/// Save a scene to `path` atomically enough for deterministic round-trips.
pub fn save_scene(path: &Path, display: &str, scene: &Scene) -> Result<(), String> {
    let bytes = encode_scene(scene);
    std::fs::write(path, bytes).map_err(|e| write_error_message(display, &e))
}

/// Load a scene from `path` (with clean plain-language errors).
pub fn load_scene(path: &Path, display: &str) -> Result<Scene, String> {
    let bytes = std::fs::read(path).map_err(|e| {
        match e.kind() {
            std::io::ErrorKind::NotFound => format!(
                "cannot open {display}: no such file. Check the path and try again."
            ),
            std::io::ErrorKind::PermissionDenied => format!(
                "cannot open {display}: permission denied. Check that you can read the file and try again."
            ),
            _ => format!("cannot open {display}: the project file could not be read."),
        }
    })?;
    decode_scene(&bytes).map_err(|e| e.message(display))
}

/// Digest helper for tests (not part of the container).
pub fn bytes_digest(bytes: &[u8]) -> String {
    let mut h = Fnv::new();
    h.bytes(bytes);
    format!("{:016x}", h.finish())
}

pub fn scene_summary(scene: &Scene) -> (usize, usize) {
    (scene.objects.len(), scene.groups.len())
}

pub fn all_ids(scene: &Scene) -> Vec<ObjId> {
    scene.all_object_ids()
}
