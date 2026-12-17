// SPDX-License-Identifier: MIT
//! 3MF (OPC zip + XML) reader/writer.
//!
//! Namespace-tolerant: elements and attributes are matched by local name, so
//! core, materials and slicer vendor namespaces (Bambu/Prusa production
//! extensions) can appear in any combination. Reads geometry + colours,
//! multiple build items with 12-value affine transforms, components, and model
//! units; ignores production metadata/thumbnails/unknown parts. Never extracts
//! zip entries to disk.
//!
//! Hostile-input guards: entry count, declared and actual per-entry/total
//! uncompressed sizes, XML size, vertex/triangle counts, component recursion
//! depth/cycles. Path-traversal entry names are ignored with a warning.

use crate::IoError;
use fettle_geom::{Mat4, Mesh, Vec3};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

pub const MAX_ZIP_ENTRIES: usize = 64;
pub const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_XML_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_VERTICES: usize = 3_000_000;
pub const MAX_TRIANGLES: usize = 6_000_000;
pub const MAX_COMPONENT_DEPTH: usize = 16;

#[derive(Clone, Debug)]
pub struct ThreeMfLimits {
    pub max_zip_entries: usize,
    pub max_entry_bytes: u64,
    pub max_total_bytes: u64,
    pub max_xml_bytes: usize,
    pub max_vertices: usize,
    pub max_triangles: usize,
}

impl Default for ThreeMfLimits {
    fn default() -> Self {
        Self {
            max_zip_entries: MAX_ZIP_ENTRIES,
            max_entry_bytes: MAX_ENTRY_BYTES,
            max_total_bytes: MAX_TOTAL_BYTES,
            max_xml_bytes: MAX_XML_BYTES,
            max_vertices: MAX_VERTICES,
            max_triangles: MAX_TRIANGLES,
        }
    }
}

pub struct ThreeMfRead {
    pub mesh: Mesh,
    pub colors: Option<Vec<[u8; 4]>>,
    pub warnings: Vec<String>,
    pub build_items: usize,
    pub production_metadata: bool,
    /// Missing `[Content_Types].xml` or `_rels/.rels` (tolerantly imported).
    pub package_incomplete: bool,
}

#[derive(Clone, Debug, Default)]
struct RawTri {
    v: [u32; 3],
    pid: Option<u32>,
    p: [Option<u32>; 3],
}

#[derive(Clone, Debug, Default)]
struct MeshData {
    verts: Vec<Vec3>,
    tris: Vec<RawTri>,
}

#[derive(Clone, Debug)]
struct RawRef {
    object_id: u32,
    /// Production extension `p:path` external model part (package-absolute,
    /// e.g. "/3D/Objects/object_1.model"); None means same part.
    path: Option<String>,
    transform: Mat4,
}

#[derive(Clone, Debug, Default)]
struct ObjectData {
    mesh: Option<MeshData>,
    components: Vec<RawRef>,
    default_pid: Option<u32>,
    default_pindex: Option<u32>,
}

#[derive(Clone, Debug, Default)]
struct PartData {
    unit: String,
    groups: BTreeMap<u32, Vec<[u8; 4]>>,
    objects: BTreeMap<u32, ObjectData>,
    build_items: Vec<RawRef>,
}

struct ObjectBuilder {
    id: Option<u32>,
    data: ObjectData,
}

struct FlattenState<'a> {
    parts: &'a BTreeMap<String, PartData>,
    limits: &'a ThreeMfLimits,
    positions: Vec<Vec3>,
    tris: Vec<[u32; 3]>,
    colors: Vec<Option<[u8; 4]>>,
    any_color: bool,
    warnings: Vec<String>,
}

fn local_name(s: &str) -> String {
    let local = s.rsplit(':').next().unwrap_or(s);
    local.to_ascii_lowercase()
}

fn parse_attrs(e: &BytesStart<'_>) -> Result<BTreeMap<String, String>, IoError> {
    let mut map = BTreeMap::new();
    for attr in e.attributes().with_checks(false) {
        let attr = attr.map_err(|er| IoError::Parse(format!("3MF XML attribute error: {er}")))?;
        let key = local_name(attr.key.as_ref());
        let val = attr
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|er| IoError::Parse(format!("3MF XML attribute value error: {er}")))?
            .into_owned();
        map.insert(key, val);
    }
    Ok(map)
}

fn xml_err(e: impl std::fmt::Display) -> IoError {
    IoError::Parse(format!("3MF XML error: {e}"))
}

pub fn parse_color(s: &str) -> Option<[u8; 4]> {
    let t = s.trim().trim_start_matches('#');
    let hex = |b: &[u8]| -> Option<u8> {
        let st = std::str::from_utf8(b).ok()?;
        u8::from_str_radix(st, 16).ok()
    };
    let bytes = t.as_bytes();
    if bytes.len() == 6 {
        Some([
            hex(&bytes[0..2])?,
            hex(&bytes[2..4])?,
            hex(&bytes[4..6])?,
            255,
        ])
    } else if bytes.len() == 8 {
        Some([
            hex(&bytes[0..2])?,
            hex(&bytes[2..4])?,
            hex(&bytes[4..6])?,
            hex(&bytes[6..8])?,
        ])
    } else {
        None
    }
}

fn parse_f64(s: Option<&String>, what: &str) -> Result<f64, IoError> {
    let v = s.ok_or_else(|| IoError::Parse(format!("3MF missing attribute {what}")))?;
    let x: f64 = v
        .trim()
        .parse()
        .map_err(|_| IoError::Parse(format!("3MF invalid number for {what}: '{v}'")))?;
    if !x.is_finite() {
        return Err(IoError::Parse(format!("3MF non-finite number for {what}")));
    }
    Ok(x)
}

fn parse_optional_u32(s: Option<&String>, what: &str) -> Result<Option<u32>, IoError> {
    match s {
        None => Ok(None),
        Some(v) => {
            let idx: u32 = v
                .trim()
                .parse()
                .map_err(|_| IoError::Parse(format!("3MF invalid index for {what}: '{v}'")))?;
            Ok(Some(idx))
        }
    }
}

fn parse_transform(s: Option<&String>) -> Result<Mat4, IoError> {
    let Some(t) = s else {
        return Ok(Mat4::IDENTITY);
    };
    let nums: Vec<f64> = t
        .split_whitespace()
        .map(|x| x.parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| IoError::Parse("3MF invalid transform number".into()))?;
    if nums.len() != 12 || nums.iter().any(|x| !x.is_finite()) {
        return Err(IoError::Parse(format!(
            "3MF transform needs 12 finite numbers, got {}",
            nums.len()
        )));
    }
    Ok(Mat4 {
        m: [
            [nums[0], nums[3], nums[6], nums[9]],
            [nums[1], nums[4], nums[7], nums[10]],
            [nums[2], nums[5], nums[8], nums[11]],
            [0.0, 0.0, 0.0, 1.0],
        ],
    })
}

#[derive(Default)]
struct BuildState {
    unit: String,
    model_seen: bool,
    groups: BTreeMap<u32, Vec<[u8; 4]>>,
    current_group: Option<(u32, Vec<[u8; 4]>)>,
    objects: BTreeMap<u32, ObjectData>,
    current_object: Option<ObjectBuilder>,
    build_items: Vec<RawRef>,
    total_verts: usize,
    total_tris: usize,
    warnings: Vec<String>,
    production_metadata: bool,
}

fn handle_start_tag(
    e: &BytesStart<'_>,
    stack: &[String],
    state: &mut BuildState,
    limits: &ThreeMfLimits,
) -> Result<(), IoError> {
    let raw_qname = e.name().as_ref().to_string();
    let name = local_name(&raw_qname);
    let prefix = raw_qname
        .split_once(':')
        .map(|(p, _)| p.to_ascii_lowercase());
    if let Some(p) = &prefix
        && p != "m"
        && p != "core"
    {
        state.production_metadata = true;
    }
    if matches!(
        name.as_str(),
        "plate" | "production" | "slice" | "slicestack" | "support" | "supportdata"
    ) {
        state.production_metadata = true;
    }
    let attrs = parse_attrs(e)?;
    if name == "metadata" {
        let nm = attrs.get("name").map(|s| s.as_str()).unwrap_or("");
        if nm != "Application" {
            state.production_metadata = true;
        }
    }
    let has_parent = |p: &str| stack.iter().any(|s| s == p);
    match name.as_str() {
        "model" if stack.is_empty() => {
            state.model_seen = true;
            state.unit = attrs
                .get("unit")
                .cloned()
                .unwrap_or_else(|| "millimeter".to_string());
            if let Some(req) = attrs.get("requiredextensions") {
                for tok in req.split_whitespace() {
                    let lower = tok.to_ascii_lowercase();
                    if !matches!(lower.as_str(), "p" | "m" | "core") {
                        return Err(IoError::Parse(format!(
                            "unsupported required extension '{tok}' in 3MF model"
                        )));
                    }
                }
            }
        }
        "basematerials" | "colorgroup" => {
            if has_parent("resources") {
                let id = parse_optional_u32(attrs.get("id"), "group id")?
                    .ok_or_else(|| IoError::Parse("3MF colour group missing id".into()))?;
                state.current_group = Some((id, Vec::new()));
            }
        }
        "base" | "color" => {
            if let Some((_, colors)) = &mut state.current_group {
                let raw = if name == "base" {
                    attrs.get("displaycolor").or_else(|| attrs.get("color"))
                } else {
                    attrs.get("color").or_else(|| attrs.get("displaycolor"))
                };
                if let Some(c) = raw.and_then(|s| parse_color(s)) {
                    colors.push(c);
                } else {
                    state
                        .warnings
                        .push("3MF skipped an invalid colour entry".into());
                }
            }
        }
        "object" if has_parent("resources") && !has_parent("object") => {
            let id = parse_optional_u32(attrs.get("id"), "object id")?;
            let default_pid = parse_optional_u32(attrs.get("pid"), "object pid")?;
            let default_pindex = parse_optional_u32(attrs.get("pindex"), "object pindex")?;
            state.current_object = Some(ObjectBuilder {
                id,
                data: ObjectData {
                    mesh: None,
                    components: Vec::new(),
                    default_pid,
                    default_pindex,
                },
            });
        }
        "mesh" => {
            if let Some(cur) = &mut state.current_object
                && cur.data.mesh.is_none()
            {
                cur.data.mesh = Some(MeshData::default());
            }
        }
        "vertex" => {
            if has_parent("vertices")
                && let Some(cur) = &mut state.current_object
                && let Some(mesh) = &mut cur.data.mesh
            {
                let x = parse_f64(attrs.get("x"), "vertex x")?;
                let y = parse_f64(attrs.get("y"), "vertex y")?;
                let z = parse_f64(attrs.get("z"), "vertex z")?;
                if state.total_verts >= limits.max_vertices {
                    return Err(IoError::Parse(format!(
                        "3MF vertex count exceeds limit {}",
                        limits.max_vertices
                    )));
                }
                mesh.verts.push(Vec3::new(x, y, z));
                state.total_verts += 1;
            }
        }
        "triangle" => {
            if has_parent("triangles")
                && let Some(cur) = &mut state.current_object
                && let Some(mesh) = &mut cur.data.mesh
            {
                let v1 = parse_optional_u32(attrs.get("v1"), "v1")?
                    .ok_or_else(|| IoError::Parse("3MF triangle missing v1".into()))?;
                let v2 = parse_optional_u32(attrs.get("v2"), "v2")?
                    .ok_or_else(|| IoError::Parse("3MF triangle missing v2".into()))?;
                let v3 = parse_optional_u32(attrs.get("v3"), "v3")?
                    .ok_or_else(|| IoError::Parse("3MF triangle missing v3".into()))?;
                if v1 as usize >= mesh.verts.len()
                    || v2 as usize >= mesh.verts.len()
                    || v3 as usize >= mesh.verts.len()
                {
                    return Err(IoError::Parse(format!(
                        "3MF triangle index ({v1},{v2},{v3}) out of range ({} vertices)",
                        mesh.verts.len()
                    )));
                }
                if state.total_tris >= limits.max_triangles {
                    return Err(IoError::Parse(format!(
                        "3MF triangle count exceeds limit {}",
                        limits.max_triangles
                    )));
                }
                state.total_tris += 1;
                let pid = parse_optional_u32(attrs.get("pid"), "triangle pid")?;
                let p1 = parse_optional_u32(attrs.get("p1"), "p1")?;
                let p2 = parse_optional_u32(attrs.get("p2"), "p2")?;
                let p3 = parse_optional_u32(attrs.get("p3"), "p3")?;
                mesh.tris.push(RawTri {
                    v: [v1, v2, v3],
                    pid,
                    p: [p1, p2, p3],
                });
            }
        }
        "component" => {
            if has_parent("components")
                && let Some(cur) = &mut state.current_object
            {
                let oid = parse_optional_u32(attrs.get("objectid"), "component objectid")?
                    .ok_or_else(|| IoError::Parse("3MF component missing objectid".into()))?;
                let t = parse_transform(attrs.get("transform"))?;
                let path = attrs.get("path").cloned();
                cur.data.components.push(RawRef {
                    object_id: oid,
                    path,
                    transform: t,
                });
            }
        }
        "item" if has_parent("build") => {
            let oid = parse_optional_u32(attrs.get("objectid"), "item objectid")?
                .ok_or_else(|| IoError::Parse("3MF build item missing objectid".into()))?;
            let t = parse_transform(attrs.get("transform"))?;
            let path = attrs.get("path").cloned();
            state.build_items.push(RawRef {
                object_id: oid,
                path,
                transform: t,
            });
        }
        _ => {}
    }
    Ok(())
}

fn handle_end_tag(name: &str, state: &mut BuildState) {
    if name == "object" {
        if let Some(cur) = state.current_object.take() {
            match cur.id {
                Some(id) => {
                    state.objects.insert(id, cur.data);
                }
                None => {
                    state
                        .warnings
                        .push("3MF skipped an object without id".into());
                }
            }
        }
    } else if (name == "basematerials" || name == "colorgroup")
        && let Some((id, colors)) = state.current_group.take()
    {
        state.groups.insert(id, colors);
    }
}

fn parse_model_xml(
    xml: &[u8],
    limits: &ThreeMfLimits,
) -> Result<(PartData, Vec<String>, bool), IoError> {
    if xml.len() > limits.max_xml_bytes {
        return Err(IoError::Parse(format!(
            "3MF model XML is {} bytes, exceeds limit {} bytes",
            xml.len(),
            limits.max_xml_bytes
        )));
    }
    let mut reader = Reader::from_reader(xml);
    let mut buf = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut state = BuildState {
        unit: "millimeter".into(),
        ..BuildState::default()
    };
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = local_name(e.name().as_ref());
                handle_start_tag(&e, &stack, &mut state, limits)?;
                stack.push(name);
            }
            Ok(Event::Empty(e)) => {
                let name = local_name(e.name().as_ref());
                handle_start_tag(&e, &stack, &mut state, limits)?;
                if name == "object" {
                    handle_end_tag("object", &mut state);
                } else if name == "basematerials" || name == "colorgroup" {
                    handle_end_tag(&name, &mut state);
                }
            }
            Ok(Event::End(e)) => {
                let name = local_name(e.name().as_ref());
                let _ = stack.pop();
                handle_end_tag(&name, &mut state);
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => return Err(xml_err(e)),
        }
        buf.clear();
    }
    if !state.model_seen {
        return Err(IoError::Parse(
            "3MF model XML has no <model> root element".into(),
        ));
    }
    if let Some(cur) = state.current_object.take()
        && let Some(id) = cur.id
    {
        state.objects.insert(id, cur.data);
    }
    let warnings = state.warnings.clone();
    Ok((
        PartData {
            unit: state.unit,
            groups: state.groups,
            objects: state.objects,
            build_items: state.build_items,
        },
        warnings,
        state.production_metadata,
    ))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (
                (b[i + 1] as char).to_digit(16),
                (b[i + 2] as char).to_digit(16),
            )
        {
            out.push(((h << 4) | l) as u8);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn resolve_part_key(parts: &BTreeMap<String, PartData>, requested: &str) -> Option<String> {
    let trimmed = requested.trim_start_matches('/').replace('\\', "/");
    let decoded = percent_decode(&trimmed);
    for cand in [trimmed.as_str(), decoded.as_str()] {
        if parts.contains_key(cand) {
            return Some(cand.to_string());
        }
        if let Some((k, _)) = parts.iter().find(|(k, _)| k.eq_ignore_ascii_case(cand)) {
            return Some(k.clone());
        }
    }
    // Last resort: unique basename match.
    let base = decoded
        .rsplit('/')
        .next()
        .unwrap_or(&decoded)
        .to_ascii_lowercase();
    let matches: Vec<&String> = parts
        .keys()
        .filter(|k| k.rsplit('/').next().unwrap_or(k).to_ascii_lowercase() == base)
        .collect();
    if matches.len() == 1 {
        return Some(matches[0].clone());
    }
    None
}

fn unit_scale(unit: &str) -> f64 {
    match unit.to_ascii_lowercase().as_str() {
        "micron" => 0.001,
        "millimeter" => 1.0,
        "centimeter" => 10.0,
        "inch" => 25.4,
        "foot" => 304.8,
        "meter" => 1000.0,
        _ => 1.0,
    }
}

fn flatten_object(
    part_key: &str,
    object_id: u32,
    transform: &Mat4,
    root_unit_factor: f64,
    depth: usize,
    path: &mut Vec<(String, u32)>,
    state: &mut FlattenState<'_>,
) -> Result<(), IoError> {
    let path_key = (part_key.to_string(), object_id);
    if depth > MAX_COMPONENT_DEPTH || path.contains(&path_key) {
        return Err(IoError::Parse(format!(
            "3MF component reference cycle or depth > {MAX_COMPONENT_DEPTH} at object {object_id}"
        )));
    }
    let Some(part) = state.parts.get(part_key) else {
        state
            .warnings
            .push(format!("3MF missing model part '{part_key}'"));
        return Ok(());
    };
    let Some(obj) = part.objects.get(&object_id) else {
        state.warnings.push(format!(
            "3MF references missing object {object_id} in '{part_key}'"
        ));
        return Ok(());
    };
    path.push(path_key);
    let part_factor = unit_scale(&part.unit);
    let ratio = if root_unit_factor > 0.0 {
        part_factor / root_unit_factor
    } else {
        1.0
    };
    if let Some(mesh) = &obj.mesh {
        let base_v = state.positions.len();
        if state.positions.len() + mesh.verts.len() > state.limits.max_vertices {
            return Err(IoError::Parse(format!(
                "3MF total vertex count exceeds limit {}",
                state.limits.max_vertices
            )));
        }
        for p in &mesh.verts {
            let world = transform.transform_point(*p * ratio);
            state.positions.push(world);
            state.colors.push(None);
        }
        if state.tris.len() + mesh.tris.len() > state.limits.max_triangles {
            return Err(IoError::Parse(format!(
                "3MF total triangle count exceeds limit {}",
                state.limits.max_triangles
            )));
        }
        for t in &mesh.tris {
            let tri = [
                t.v[0] + base_v as u32,
                t.v[1] + base_v as u32,
                t.v[2] + base_v as u32,
            ];
            state.tris.push(tri);
            let pid = t.pid.or(obj.default_pid);
            if let Some(pid) = pid {
                if let Some(group) = part.groups.get(&pid) {
                    for k in 0..3 {
                        let pidx = t.p[k].or(obj.default_pindex).unwrap_or(0) as usize;
                        if let Some(&c) = group.get(pidx) {
                            let vi = tri[k] as usize;
                            if state.colors[vi].is_none() {
                                state.colors[vi] = Some(c);
                            }
                            state.any_color = true;
                        }
                    }
                } else {
                    let w = format!(
                        "3MF triangle references unknown colour group {pid} in '{part_key}'"
                    );
                    if !state.warnings.contains(&w) {
                        state.warnings.push(w);
                    }
                }
            }
        }
    }
    for comp in &obj.components {
        let target_part = match &comp.path {
            Some(p) => match resolve_part_key(state.parts, p) {
                Some(k) => k,
                None => {
                    state.warnings.push(format!(
                        "3MF component references missing external part '{p}'"
                    ));
                    continue;
                }
            },
            None => part_key.to_string(),
        };
        let composed = transform.mul(&comp.transform);
        flatten_object(
            &target_part,
            comp.object_id,
            &composed,
            root_unit_factor,
            depth + 1,
            path,
            state,
        )?;
    }
    path.pop();
    Ok(())
}

fn read_zip_entry(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    index: usize,
    limit: u64,
) -> Result<Vec<u8>, IoError> {
    let file = archive
        .by_index(index)
        .map_err(|e| IoError::Parse(format!("3MF zip entry error: {e}")))?;
    let mut out = Vec::new();
    let mut limited = file.take(limit.saturating_add(1));
    limited
        .read_to_end(&mut out)
        .map_err(|e| IoError::Parse(format!("3MF zip read error: {e}")))?;
    if out.len() as u64 > limit {
        return Err(IoError::Parse(format!(
            "3MF zip entry exceeds uncompressed size limit {limit} bytes"
        )));
    }
    Ok(out)
}

pub fn read_ex(bytes: &[u8], limits: &ThreeMfLimits) -> Result<ThreeMfRead, IoError> {
    let mut warnings: Vec<String> = Vec::new();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| IoError::Parse(format!("3MF is not a valid zip archive: {e}")))?;
    let n = archive.len();
    if n > limits.max_zip_entries {
        return Err(IoError::Parse(format!(
            "3MF zip has {n} entries, exceeds limit {}",
            limits.max_zip_entries
        )));
    }
    let mut total_declared: u64 = 0;
    let mut production_metadata = false;
    let mut has_content_types = false;
    let mut has_rels = false;
    let mut model_entries: Vec<(usize, String)> = Vec::new();
    for i in 0..n {
        let (name, size, is_dir) = {
            let f = archive
                .by_index(i)
                .map_err(|e| IoError::Parse(format!("3MF zip entry error: {e}")))?;
            let name = f
                .name()
                .map_err(|e| IoError::Parse(format!("3MF zip entry name error: {e}")))?
                .to_string();
            (name, f.size(), f.is_dir())
        };
        if size > limits.max_entry_bytes {
            return Err(IoError::Parse(format!(
                "3MF zip entry '{name}' declares {size} uncompressed bytes, exceeds limit {}",
                limits.max_entry_bytes
            )));
        }
        total_declared = total_declared.saturating_add(size);
        if total_declared > limits.max_total_bytes {
            return Err(IoError::Parse(format!(
                "3MF zip total uncompressed size exceeds limit {} bytes",
                limits.max_total_bytes
            )));
        }
        let unsafe_name =
            name.starts_with('/') || name.contains('\\') || name.split('/').any(|seg| seg == "..");
        if unsafe_name {
            return Err(IoError::Parse(format!(
                "the archive contains an unsafe path ('{name}') and was rejected"
            )));
        }
        let lname = name.to_ascii_lowercase();
        if lname == "[content_types].xml" {
            has_content_types = true;
        }
        if lname == "_rels/.rels" {
            has_rels = true;
        }
        let known_part = lname == "[content_types].xml"
            || lname == "_rels/.rels"
            || lname.ends_with(".rels")
            || lname.ends_with(".model");
        if !known_part && !is_dir {
            production_metadata = true;
        }
        if lname.ends_with(".model") && !is_dir {
            model_entries.push((i, name));
        }
    }
    let root_key = model_entries
        .iter()
        .find(|(_, name)| name.eq_ignore_ascii_case("3D/3dmodel.model"))
        .or_else(|| model_entries.first())
        .map(|(i, _)| *i)
        .ok_or_else(|| IoError::Parse("3MF archive contains no .model part".into()))?;

    // Parse every .model part (split production packages keep geometry in
    // external part files referenced via p:path).
    let mut parts: BTreeMap<String, PartData> = BTreeMap::new();
    let mut parsed_verts = 0usize;
    let mut parsed_tris = 0usize;
    let mut root_name = String::new();
    for (idx, name) in &model_entries {
        let part_limits = ThreeMfLimits {
            max_vertices: limits.max_vertices.saturating_sub(parsed_verts),
            max_triangles: limits.max_triangles.saturating_sub(parsed_tris),
            max_xml_bytes: limits.max_xml_bytes.min(limits.max_entry_bytes as usize),
            ..limits.clone()
        };
        let xml = read_zip_entry(&mut archive, *idx, limits.max_entry_bytes)?;
        let (part, p_warn, prod) = parse_model_xml(&xml, &part_limits)?;
        warnings.extend(p_warn);
        production_metadata |= prod;
        parsed_verts = parsed_verts.saturating_add(
            part.objects
                .values()
                .filter_map(|o| o.mesh.as_ref())
                .map(|m| m.verts.len())
                .sum::<usize>(),
        );
        parsed_tris = parsed_tris.saturating_add(
            part.objects
                .values()
                .filter_map(|o| o.mesh.as_ref())
                .map(|m| m.tris.len())
                .sum::<usize>(),
        );
        if *idx == root_key {
            root_name = name.clone();
        }
        parts.insert(name.clone(), part);
    }
    let root_part = parts
        .get(&root_name)
        .ok_or_else(|| IoError::Parse("3MF root model part missing".into()))?;
    let root_unit = root_part.unit.clone();
    let root_factor = unit_scale(&root_unit);
    let objects_root_have_mesh = root_part.objects.values().any(|o| o.mesh.is_some());
    let build_items = root_part.build_items.clone();
    let warnings_parse = warnings;
    warnings = warnings_parse.clone();
    let mut fl = FlattenState {
        parts: &parts,
        limits,
        positions: Vec::new(),
        tris: Vec::new(),
        colors: Vec::new(),
        any_color: false,
        warnings: Vec::new(),
    };
    let mut path = Vec::new();
    if build_items.is_empty() {
        if objects_root_have_mesh {
            warnings.push("3MF has no build items; imported all mesh objects".into());
        }
        let ids: Vec<u32> = root_part.objects.keys().copied().collect();
        for id in ids {
            flatten_object(
                &root_name,
                id,
                &Mat4::IDENTITY,
                root_factor,
                0,
                &mut path,
                &mut fl,
            )?;
        }
    } else {
        for item in &build_items {
            let target_part = match &item.path {
                Some(p) => match resolve_part_key(&parts, p) {
                    Some(k) => k,
                    None => {
                        warnings.push(format!(
                            "3MF build item references missing external part '{p}'"
                        ));
                        continue;
                    }
                },
                None => root_name.clone(),
            };
            flatten_object(
                &target_part,
                item.object_id,
                &item.transform,
                root_factor,
                0,
                &mut path,
                &mut fl,
            )?;
        }
    }
    warnings.extend(fl.warnings);
    if fl.positions.is_empty() || fl.tris.is_empty() {
        return Err(IoError::Parse(
            "3MF contains no mesh geometry (no triangles found)".into(),
        ));
    }
    if !root_unit.eq_ignore_ascii_case("millimeter")
        && ![
            "micron",
            "millimeter",
            "centimeter",
            "inch",
            "foot",
            "meter",
        ]
        .iter()
        .any(|u| root_unit.eq_ignore_ascii_case(u))
    {
        warnings.push(format!(
            "3MF unknown model unit '{root_unit}'; assuming millimetres"
        ));
    }
    if root_factor != 1.0 {
        for p in &mut fl.positions {
            *p *= root_factor;
        }
    }
    let colors = if fl.any_color {
        Some(
            fl.colors
                .into_iter()
                .map(|c| c.unwrap_or([255, 255, 255, 255]))
                .collect(),
        )
    } else {
        None
    };
    let build_items_count = build_items.len();
    Ok(ThreeMfRead {
        mesh: Mesh {
            positions: fl.positions,
            tris: fl.tris,
        },
        colors,
        warnings,
        build_items: build_items_count,
        production_metadata,
        package_incomplete: !has_content_types || !has_rels,
    })
}

pub fn read(bytes: &[u8]) -> Result<Mesh, IoError> {
    read_ex(bytes, &ThreeMfLimits::default()).map(|r| r.mesh)
}

// ---------------------------------------------------------------------------
// Writer
// ---------------------------------------------------------------------------

fn fmt_num(v: f64) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    let mut s = format!("{v:.10}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

pub fn write(mesh: &Mesh, colors: Option<&[[u8; 4]]>) -> Result<Vec<u8>, IoError> {
    let use_colors = colors.is_some_and(|c| c.len() == mesh.positions.len());
    // Build deterministic palette (insertion order by first vertex use).
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut palette_idx: BTreeMap<[u8; 4], u32> = BTreeMap::new();
    let mut vertex_p: Vec<u32> = Vec::new();
    if use_colors {
        for &c in colors.unwrap() {
            let idx = match palette_idx.get(&c) {
                Some(&i) => i,
                None => {
                    let i = palette.len() as u32;
                    palette.push(c);
                    palette_idx.insert(c, i);
                    i
                }
            };
            vertex_p.push(idx);
        }
    }
    let group_id = 1u32;
    let object_id = 2u32;
    let mut xml = String::with_capacity(mesh.positions.len() * 60 + mesh.tris.len() * 60 + 1024);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(
        "<model unit=\"millimeter\" xml:lang=\"en-US\" xmlns=\"http://schemas.microsoft.com/3dmanufacturing/core/2015/02\" xmlns:m=\"http://schemas.microsoft.com/3dmanufacturing/material/2015/02\">\n",
    );
    xml.push_str("  <metadata name=\"Application\">Fettle</metadata>\n");
    xml.push_str("  <resources>\n");
    if use_colors && !palette.is_empty() {
        xml.push_str(&format!("    <m:colorgroup id=\"{group_id}\">\n"));
        for c in &palette {
            xml.push_str(&format!(
                "      <m:color color=\"#{:02X}{:02X}{:02X}{:02X}\"/>\n",
                c[0], c[1], c[2], c[3]
            ));
        }
        xml.push_str("    </m:colorgroup>\n");
    }
    if use_colors && !palette.is_empty() {
        xml.push_str(&format!(
            "    <object id=\"{object_id}\" name=\"Fettle model\" type=\"model\" pid=\"{group_id}\">\n"
        ));
    } else {
        xml.push_str(&format!(
            "    <object id=\"{object_id}\" name=\"Fettle model\" type=\"model\">\n"
        ));
    }
    xml.push_str("      <mesh>\n        <vertices>\n");
    for p in &mesh.positions {
        if !p.is_finite() {
            return Err(IoError::Parse(
                "cannot write 3MF: non-finite vertex coordinate".into(),
            ));
        }
        xml.push_str(&format!(
            "          <vertex x=\"{}\" y=\"{}\" z=\"{}\"/>\n",
            fmt_num(p.x),
            fmt_num(p.y),
            fmt_num(p.z)
        ));
    }
    xml.push_str("        </vertices>\n        <triangles>\n");
    for t in &mesh.tris {
        if t.iter().any(|&i| i as usize >= mesh.positions.len()) {
            return Err(IoError::Parse(
                "cannot write 3MF: triangle index out of range".into(),
            ));
        }
        if use_colors && !palette.is_empty() {
            let p1 = vertex_p[t[0] as usize];
            let p2 = vertex_p[t[1] as usize];
            let p3 = vertex_p[t[2] as usize];
            xml.push_str(&format!(
                "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\" pid=\"{}\" p1=\"{}\" p2=\"{}\" p3=\"{}\"/>\n",
                t[0], t[1], t[2], group_id, p1, p2, p3
            ));
        } else {
            xml.push_str(&format!(
                "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>\n",
                t[0], t[1], t[2]
            ));
        }
    }
    xml.push_str("        </triangles>\n      </mesh>\n    </object>\n");
    xml.push_str("  </resources>\n");
    xml.push_str(&format!(
        "  <build>\n    <item objectid=\"{object_id}\"/>\n  </build>\n"
    ));
    xml.push_str("</model>\n");

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n  <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n  <Default Extension=\"model\" ContentType=\"application/vnd.ms-package.3dmanufacturing-3dmodel+xml\"/>\n</Types>\n";
    let rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n  <Relationship Target=\"/3D/3dmodel.model\" Id=\"rel0\" Type=\"http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel\"/>\n</Relationships>\n";

    let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in [
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", rels.as_bytes()),
        ("3D/3dmodel.model", xml.as_bytes()),
    ] {
        zw.start_file(name, opts)
            .map_err(|e| IoError::Parse(format!("3MF zip write error: {e}")))?;
        zw.write_all(data)
            .map_err(|e| IoError::Parse(format!("3MF zip write error: {e}")))?;
    }
    let cursor = zw
        .finish()
        .map_err(|e| IoError::Parse(format!("3MF zip finish error: {e}")))?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    fn zip_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in entries {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(data).unwrap();
        }
        zw.finish().unwrap().into_inner()
    }

    const MINI_MODEL: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model"><mesh>
      <vertices>
        <vertex x="0" y="0" z="0"/><vertex x="10" y="0" z="0"/>
        <vertex x="0" y="10" z="0"/><vertex x="0" y="0" z="10"/>
      </vertices>
      <triangles>
        <triangle v1="0" v2="2" v3="1"/><triangle v1="0" v2="1" v3="3"/>
        <triangle v1="0" v2="3" v3="2"/><triangle v1="1" v2="2" v3="3"/>
      </triangles>
    </mesh></object>
  </resources>
  <build><item objectid="1"/></build>
</model>"##;

    #[test]
    fn roundtrip_with_colors_and_volume() {
        let m = box_mesh(Vec3::ZERO, Vec3::new(10.0, 20.0, 30.0));
        let colors: Vec<[u8; 4]> = (0..m.positions.len())
            .map(|i| [i as u8 * 20, 128, 255 - i as u8 * 10, 255])
            .collect();
        let bytes = write(&m, Some(&colors)).unwrap();
        let r = read_ex(&bytes, &ThreeMfLimits::default()).unwrap();
        assert_eq!(r.mesh.tris, m.tris);
        assert_eq!(r.mesh.positions, m.positions);
        assert!((r.mesh.signed_volume() - 6000.0).abs() < 1e-6);
        assert_eq!(r.colors.unwrap(), colors);
    }

    #[test]
    fn namespace_tolerance_and_production_metadata_ignored() {
        let model = r##"<?xml version="1.0"?>
<core:model unit="inch" xmlns:core="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"
 xmlns:bambu="http://schemas.bambulab.com/instamatic">
 <metadata name="Application">BambuStudio</metadata>
 <bambu:plate><bambu:metadata>noise</bambu:metadata></bambu:plate>
 <resources>
  <core:basematerials id="5"><core:base name="a" displaycolor="#FF0000"/></core:basematerials>
  <core:object id="7" type="model" pid="5" pindex="0"><core:mesh>
    <core:vertices><core:vertex x="0" y="0" z="0"/><core:vertex x="1" y="0" z="0"/><core:vertex x="0" y="1" z="0"/></core:vertices>
    <core:triangles><core:triangle v1="0" v2="1" v3="2"/></core:triangles>
  </core:mesh></core:object>
 </resources>
 <core:build><core:item objectid="7" transform="1 0 0 0 1 0 0 0 1 10 20 30"/></core:build>
</core:model>"##;
        let z = zip_with(&[
            ("[Content_Types].xml", b"<Types/>"),
            ("3D/3dmodel.model", model.as_bytes()),
            ("Metadata/thumbnail.png", b"\x89PNG..."),
        ]);
        let r = read_ex(&z, &ThreeMfLimits::default()).unwrap();
        assert_eq!(r.mesh.tris.len(), 1);
        // inch -> mm (25.4) and transform translation (10,20,30) inch.
        let p = r.mesh.positions[0];
        assert!((p.x - (0.0 + 10.0) * 25.4).abs() < 1e-6);
        assert!((p.y - 20.0 * 25.4).abs() < 1e-6);
        assert!((p.z - 30.0 * 25.4).abs() < 1e-6);
        assert_eq!(r.colors.unwrap()[0][0..3], [255, 0, 0]);
    }

    #[test]
    fn multiple_build_items_and_transforms() {
        let model = r##"<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
 <resources><object id="1"><mesh>
  <vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices>
  <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
 </mesh></object></resources>
 <build><item objectid="1"/><item objectid="1" transform="1 0 0 0 1 0 0 0 1 5 0 0"/></build>
</model>"##;
        let z = zip_with(&[("3D/3dmodel.model", model.as_bytes())]);
        let r = read_ex(&z, &ThreeMfLimits::default()).unwrap();
        assert_eq!(r.mesh.tris.len(), 2);
        assert_eq!(r.mesh.positions.len(), 6);
        assert!(r.mesh.positions.iter().any(|p| (p.x - 5.0).abs() < 1e-9));
    }

    #[test]
    fn components_and_colorgroup() {
        let model = r##"<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02" xmlns:m="http://schemas.microsoft.com/3dmanufacturing/material/2015/02">
 <resources>
  <m:colorgroup id="9"><m:color color="#00FF00"/><m:color color="#0000FF"/></m:colorgroup>
  <object id="1"><mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices>
   <triangles><triangle v1="0" v2="1" v3="2" pid="9" p1="1" p2="1" p3="1"/></triangles></mesh></object>
  <object id="2"><components><component objectid="1" transform="1 0 0 0 1 0 0 0 1 2 0 0"/></components></object>
 </resources>
 <build><item objectid="2"/></build></model>"##;
        let z = zip_with(&[("3D/3dmodel.model", model.as_bytes())]);
        let r = read_ex(&z, &ThreeMfLimits::default()).unwrap();
        assert_eq!(r.mesh.tris.len(), 1);
        assert!((r.mesh.positions[0].x - 2.0).abs() < 1e-9);
        assert_eq!(r.colors.unwrap()[0], [0, 0, 255, 255]);
    }

    #[test]
    fn hostile_inputs_fail_cleanly() {
        // garbage / truncated zip
        assert!(read_ex(b"not a zip at all", &ThreeMfLimits::default()).is_err());
        let good = write(&box_mesh(Vec3::ZERO, Vec3::splat(1.0)), None).unwrap();
        assert!(read_ex(&good[..good.len() / 2], &ThreeMfLimits::default()).is_err());
        // malformed XML
        let bad_xml = zip_with(&[("3D/3dmodel.model", b"<model><resources><object")]);
        assert!(read_ex(&bad_xml, &ThreeMfLimits::default()).is_err());
        // path traversal entry is rejected cleanly (never extracted)
        let traversal = zip_with(&[
            ("../evil.txt", b"boom"),
            ("3D/3dmodel.model", MINI_MODEL.as_bytes()),
        ]);
        let err = read_ex(&traversal, &ThreeMfLimits::default())
            .err()
            .unwrap();
        assert!(err.to_string().contains("unsafe path"), "{err}");
        // zip bomb: actual data exceeds entry limit
        let big = zip_with(&[
            ("3D/3dmodel.model", &vec![b' '; 200_000]),
            ("junk.bin", &vec![0u8; 200_000]),
        ]);
        let lim = ThreeMfLimits {
            max_entry_bytes: 100_000,
            ..Default::default()
        };
        assert!(read_ex(&big, &lim).is_err());
        // vertex count limit
        let many = r##"<model xmlns="x"><resources><object id="1"><mesh><vertices>
 <vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/><vertex x="0" y="0" z="1"/>
 </vertices><triangles><triangle v1="0" v2="1" v3="2"/></triangles></mesh></object></resources>
 <build><item objectid="1"/></build></model>"##;
        let z = zip_with(&[("3D/3dmodel.model", many.as_bytes())]);
        let lim2 = ThreeMfLimits {
            max_vertices: 3,
            ..Default::default()
        };
        assert!(read_ex(&z, &lim2).is_err());
        // component cycle
        let cycle = r##"<model xmlns="x"><resources>
 <object id="1"><components><component objectid="2"/></components></object>
 <object id="2"><components><component objectid="1"/></components></object>
 </resources><build><item objectid="1"/></build></model>"##;
        let zc = zip_with(&[("3D/3dmodel.model", cycle.as_bytes())]);
        assert!(
            read_ex(&zc, &ThreeMfLimits::default())
                .err()
                .unwrap()
                .to_string()
                .contains("cycle")
        );
    }
}
