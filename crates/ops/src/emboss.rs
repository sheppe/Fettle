//! Text emboss: TTF glyph outlines (ttf-parser) -> lyon fill tessellation ->
//! extruded solid -> kernel boolean union (raised) or subtract (engraved) on a
//! planar face of the target.

use crate::{OpError, OpResult};
use fettle_geom::{Mat4, Mesh, Vec3, diagnose, strict_watertight};
use fettle_kernel::BoolOp;
use lyon_tessellation::geometry_builder::Positions;
use lyon_tessellation::path::Path;
use lyon_tessellation::path::math::point;
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, FillVertex, FillVertexConstructor, VertexBuffers,
};
use std::path::Path as FilePath;
use ttf_parser::{Face, OutlineBuilder};

#[derive(Clone, Debug)]
pub enum FacePlacement {
    Named(String),
    Plane { point: Vec3, normal: Vec3 },
}

struct OutlineCollector {
    builder: lyon_tessellation::path::path::Builder,
    offset_x: f32,
    scale: f32,
}

impl OutlineBuilder for OutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = point(self.offset_x + x * self.scale, y * self.scale);
        self.builder.begin(p);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.builder
            .line_to(point(self.offset_x + x * self.scale, y * self.scale));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.builder.quadratic_bezier_to(
            point(self.offset_x + x1 * self.scale, y1 * self.scale),
            point(self.offset_x + x * self.scale, y * self.scale),
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.builder.cubic_bezier_to(
            point(self.offset_x + x1 * self.scale, y1 * self.scale),
            point(self.offset_x + x2 * self.scale, y2 * self.scale),
            point(self.offset_x + x * self.scale, y * self.scale),
        );
    }
    fn close(&mut self) {
        self.builder.end(false);
    }
}

struct P2D(f32, f32);
impl FillVertexConstructor<P2D> for Positions {
    fn new_vertex(&mut self, vertex: FillVertex) -> P2D {
        let p = vertex.position();
        P2D(p.x, p.y)
    }
}

/// Split 2D pinch vertices (multiple triangle fans touching at one vertex, as
/// produced by overlapping glyph contours) into separate vertices offset by a
/// tiny amount toward their own fan so the extrusion is a manifold solid.
fn resolve_pinches(tris2: &mut Vec<[u32; 3]>, positions2: &mut Vec<(f32, f32)>) {
    for _pass in 0..64 {
        // interior/boundary edge incidence
        let mut edge_tris: std::collections::BTreeMap<(u32, u32), Vec<usize>> =
            std::collections::BTreeMap::new();
        for (ti, t) in tris2.iter().enumerate() {
            for k in 0..3 {
                let a = t[k];
                let b = t[(k + 1) % 3];
                edge_tris
                    .entry((a.min(b), a.max(b)))
                    .or_default()
                    .push(ti);
            }
        }
        // incident triangles per vertex
        let mut incident: std::collections::BTreeMap<u32, Vec<usize>> =
            std::collections::BTreeMap::new();
        for (ti, t) in tris2.iter().enumerate() {
            for &v in t {
                incident.entry(v).or_default().push(ti);
            }
        }
        let mut split_done = false;
        for (&v, tris) in &incident {
            if tris.len() < 2 {
                continue;
            }
            // union-find over incident triangles connected through interior
            // edges that contain v
            let mut parent: Vec<usize> = (0..tris.len()).collect();
            fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
                while p[x] != x {
                    p[x] = p[p[x]];
                    x = p[x];
                }
                x
            }
            for (i, &ti) in tris.iter().enumerate() {
                let t = tris2[ti];
                for k in 0..3 {
                    let a = t[k];
                    let b = t[(k + 1) % 3];
                    if a == v || b == v {
                        let other = if a == v { b } else { a };
                        let key = (v.min(other), v.max(other));
                        if let Some(shared) = edge_tris.get(&key)
                            && shared.len() == 2
                        {
                            for &tj in shared {
                                if tj != ti
                                    && let Some(j) = tris.iter().position(|&x| x == tj)
                                {
                                    let ra = find(&mut parent, i);
                                    let rb = find(&mut parent, j);
                                    if ra != rb {
                                        parent[rb] = ra;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let mut comps: std::collections::BTreeMap<usize, Vec<usize>> =
                std::collections::BTreeMap::new();
            for i in 0..tris.len() {
                let r = find(&mut parent, i);
                comps.entry(r).or_default().push(tris[i]);
            }
            if comps.len() <= 1 {
                continue;
            }
            // Keep the first component on the original vertex; split the rest.
            let mut comp_list: Vec<Vec<usize>> = comps.into_values().collect();
            comp_list.sort_by_key(|c| c[0]);
            let (vx, vy) = positions2[v as usize];
            for comp in comp_list.iter().skip(1) {
                let mut cx = 0.0f64;
                let mut cy = 0.0f64;
                let mut n = 0.0f64;
                for &ti in comp {
                    for &idx in &tris2[ti] {
                        if idx != v {
                            let (px, py) = positions2[idx as usize];
                            cx += px as f64;
                            cy += py as f64;
                            n += 1.0;
                        }
                    }
                }
                let (mut dx, mut dy) = if n > 0.0 {
                    (cx / n - vx as f64, cy / n - vy as f64)
                } else {
                    (0.0, 0.0)
                };
                let len = (dx * dx + dy * dy).sqrt();
                if len > 0.0 {
                    dx /= len;
                    dy /= len;
                } else {
                    dx = 1.0;
                    dy = 0.0;
                }
                let eps = 1e-4f64;
                let new_idx = positions2.len() as u32;
                positions2.push(((vx as f64 + dx * eps) as f32, (vy as f64 + dy * eps) as f32));
                for &ti in comp {
                    for idx in &mut tris2[ti] {
                        if *idx == v {
                            *idx = new_idx;
                        }
                    }
                }
            }
            split_done = true;
            break;
        }
        if !split_done {
            break;
        }
    }
}

/// Build the extruded (z from 0 to `height`) text solid, centred on x/y.
/// Returns (mesh, glyph_count, ink_area_mm2).
pub fn text_solid(
    font_path: &FilePath,
    text: &str,
    size_mm: f64,
    height_mm: f64,
) -> OpResult<(Mesh, usize, f64)> {
    if !text.is_empty() && text.chars().all(|c| c.is_whitespace()) {
        return Err(OpError::new("emboss text is empty"));
    }
    if !(size_mm > 0.0) || !(height_mm > 0.0) {
        return Err(OpError::new("emboss size and depth must be positive"));
    }
    let data = std::fs::read(font_path)
        .map_err(|e| OpError::new(format!("cannot read font file: {e}")))?;
    let face =
        Face::parse(&data, 0).map_err(|e| OpError::new(format!("invalid font file: {e:?}")))?;
    let upem = face.units_per_em() as f32;
    if upem <= 0.0 {
        return Err(OpError::new("invalid font file: zero units per em"));
    }
    let scale = (size_mm as f32) / upem;
    let mut path_builder = Path::builder();
    let mut pen_x = 0.0f32;
    let mut glyphs = 0usize;
    for ch in text.chars() {
        let gid = face.glyph_index(ch).unwrap_or(ttf_parser::GlyphId(0));
        if let Some(adv) = face.glyph_hor_advance(gid) {
            if ch.is_whitespace() {
                pen_x += adv as f32 * scale;
                glyphs += 1;
                continue;
            }
        }
        if ch.is_whitespace() {
            glyphs += 1;
            continue;
        }
        let mut collector = OutlineCollector {
            builder: Path::builder(),
            offset_x: pen_x,
            scale,
        };
        face.outline_glyph(gid, &mut collector);
        let glyph_path = collector.builder.build();
        for ev in glyph_path.iter() {
            match ev {
                lyon_tessellation::path::Event::Begin { at } => {
                    path_builder.begin(at);
                }
                lyon_tessellation::path::Event::Line { to, .. } => {
                    path_builder.line_to(to);
                }
                lyon_tessellation::path::Event::Quadratic { ctrl, to, .. } => {
                    path_builder.quadratic_bezier_to(ctrl, to);
                }
                lyon_tessellation::path::Event::Cubic {
                    ctrl1, ctrl2, to, ..
                } => {
                    path_builder.cubic_bezier_to(ctrl1, ctrl2, to);
                }
                lyon_tessellation::path::Event::End { .. } => {
                    path_builder.end(false);
                }
            }
        }
        glyphs += 1;
        if let Some(adv) = face.glyph_hor_advance(gid) {
            pen_x += adv as f32 * scale;
        }
    }
    let path = path_builder.build();
    let mut buffers: VertexBuffers<P2D, u32> = VertexBuffers::new();
    {
        let mut builder = BuffersBuilder::new(&mut buffers, Positions);
        let mut tess = FillTessellator::new();
        let mut opts = FillOptions::default();
        opts.tolerance = 0.005;
        opts.fill_rule = lyon_tessellation::FillRule::NonZero;
        tess.tessellate_path(&path, &opts, &mut builder)
            .map_err(|e| OpError::new(format!("glyph tessellation failed: {e:?}")))?;
    }
    if buffers.indices.is_empty() || buffers.vertices.is_empty() {
        return Err(OpError::new("text produced no glyph outlines"));
    }
    // Weld tessellation vertices by quantized 2D coordinate so boundary edges
    // are shared, and compute the centre of the glyph bounding box.
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for v in &buffers.vertices {
        min_x = min_x.min(v.0);
        max_x = max_x.max(v.0);
        min_y = min_y.min(v.1);
        max_y = max_y.max(v.1);
    }
    let cx = 0.5 * (min_x + max_x);
    let cy = 0.5 * (min_y + max_y);
    let mut map: std::collections::BTreeMap<(i64, i64), u32> = std::collections::BTreeMap::new();
    let mut positions2: Vec<(f32, f32)> = Vec::new();
    let mut remap: Vec<u32> = Vec::with_capacity(buffers.vertices.len());
    for v in &buffers.vertices {
        let key = (
            ((v.0 - cx) as f64 * 1e6).round() as i64,
            ((v.1 - cy) as f64 * 1e6).round() as i64,
        );
        let idx = *map.entry(key).or_insert_with(|| {
            positions2.push((v.0 - cx, v.1 - cy));
            (positions2.len() - 1) as u32
        });
        remap.push(idx);
    }
    let mut tris2: Vec<[u32; 3]> = Vec::new();
    let mut signed_area2 = 0.0f64;
    for c in buffers.indices.as_chunks::<3>().0 {
        let a = remap[c[0] as usize];
        let b = remap[c[1] as usize];
        let d = remap[c[2] as usize];
        if a == b || b == d || a == d {
            continue;
        }
        let pa = positions2[a as usize];
        let pb = positions2[b as usize];
        let pd = positions2[d as usize];
        let area = 0.5
            * ((pb.0 - pa.0) as f64 * (pd.1 - pa.1) as f64
                - (pb.1 - pa.1) as f64 * (pd.0 - pa.0) as f64);
        if area.abs() < 1e-10 {
            continue;
        }
        signed_area2 += area;
        tris2.push([a, b, d]);
    }
    if tris2.is_empty() {
        return Err(OpError::new("text produced no filled glyph area"));
    }
    if signed_area2 < 0.0 {
        for t in &mut tris2 {
            t.swap(1, 2);
        }
    }
    resolve_pinches(&mut tris2, &mut positions2);
    // Boundary edges of the welded 2D triangulation (appear exactly once).
    let mut edge_count: std::collections::BTreeMap<(u32, u32), (u32, u32)> =
        std::collections::BTreeMap::new();
    for t in &tris2 {
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            let key = (a.min(b), a.max(b));
            let ent = edge_count.entry(key).or_insert((0, a));
            ent.0 += 1;
            ent.1 = a;
        }
    }
    let ink_area: f64 = tris2
        .iter()
        .map(|t| {
            let a = positions2[t[0] as usize];
            let b = positions2[t[1] as usize];
            let c = positions2[t[2] as usize];
            (0.5 * ((b.0 - a.0) as f64 * (c.1 - a.1) as f64
                - (b.1 - a.1) as f64 * (c.0 - a.0) as f64))
                .abs()
        })
        .sum();
    let boundary: Vec<(u32, u32)> = edge_count
        .iter()
        .filter(|(_, (count, _))| *count == 1)
        .map(|(&(a, b), &(_, from))| {
            let to = if from == a { b } else { a };
            (from, to)
        })
        .collect();
    let n2 = positions2.len() as u32;
    let z0 = 0.0f64;
    let z1 = height_mm;
    let mut positions = Vec::with_capacity(n2 as usize * 2);
    for &(x, y) in &positions2 {
        positions.push(Vec3::new(x as f64, y as f64, z1));
    }
    for &(x, y) in &positions2 {
        positions.push(Vec3::new(x as f64, y as f64, z0));
    }
    let top = |i: u32| i;
    let bot = |i: u32| i + n2;
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(tris2.len() * 2 + boundary.len() * 2);
    for t in &tris2 {
        tris.push([top(t[0]), top(t[1]), top(t[2])]);
        tris.push([bot(t[0]), bot(t[2]), bot(t[1])]);
    }
    for &(a, b) in &boundary {
        // top cap edge a -> b is CCW; outward wall quad
        tris.push([bot(a), bot(b), top(b)]);
        tris.push([bot(a), top(b), top(a)]);
    }
    let mut mesh = Mesh { positions, tris };
    crate::ensure_positive(&mut mesh);
    let d = diagnose(&mesh);
    if !strict_watertight(&d) {
        return Err(OpError::new(
            "text extrusion is not watertight (glyph outlines may self-intersect)",
        ));
    }
    Ok((mesh, glyphs, ink_area))
}

struct FaceFrame {
    center: Vec3,
    u: Vec3,
    v: Vec3,
    n: Vec3,
}

fn frame_for(target: &Mesh, placement: &FacePlacement) -> OpResult<FaceFrame> {
    let bbox = target.bbox();
    if bbox.is_empty() {
        return Err(OpError::new("target mesh is empty"));
    }
    let c = bbox.center();
    let diag = bbox.diagonal().max(1.0);
    let tol = diag * 1e-4;
    let check_planar = |n: Vec3, plane_point: Vec3| -> OpResult<()> {
        let mut ok = false;
        for tri in &target.tris {
            let a = target.positions[tri[0] as usize];
            let b = target.positions[tri[1] as usize];
            let cc = target.positions[tri[2] as usize];
            let tn = (b - a).cross(cc - a);
            let area = tn.length();
            if area <= 0.0 {
                continue;
            }
            let un = tn / area;
            if un.dot(n) > 0.999 && (a - plane_point).dot(n).abs() <= tol {
                ok = true;
                break;
            }
        }
        if ok {
            Ok(())
        } else {
            Err(OpError::new(
                "the target has no planar face at the requested placement",
            ))
        }
    };
    let (center, u, v, n) = match placement {
        FacePlacement::Named(name) => match name.as_str() {
            "top" => (
                Vec3::new(c.x, c.y, bbox.max.z),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
            "bottom" => (
                Vec3::new(c.x, c.y, bbox.min.z),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
            ),
            "right" => (
                Vec3::new(bbox.max.x, c.y, c.z),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            "left" => (
                Vec3::new(bbox.min.x, c.y, c.z),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(-1.0, 0.0, 0.0),
            ),
            "back" => (
                Vec3::new(c.x, bbox.max.y, c.z),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            "front" => (
                Vec3::new(c.x, bbox.min.y, c.z),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            other => {
                return Err(OpError::new(format!(
                    "unknown emboss face '{other}' (use top, bottom, left, right, front, back or a plane)"
                )));
            }
        },
        FacePlacement::Plane { point, normal } => {
            let n = normal.normalized();
            if n.length_sq() == 0.0 {
                return Err(OpError::new("emboss plane normal must be non-zero"));
            }
            let reference = if n.z.abs() < 0.9 {
                Vec3::new(0.0, 0.0, 1.0)
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            let u = reference.cross(n).normalized();
            let v = n.cross(u);
            (*point, u, v, n)
        }
    };
    check_planar(n, center)?;
    Ok(FaceFrame { center, u, v, n })
}

fn frame_matrix(f: &FaceFrame, n_offset: f64) -> Mat4 {
    let center = f.center + f.n * n_offset;
    let mut m = Mat4::IDENTITY;
    // row-vector convention: row r = (u_r, v_r, n_r, center_r)
    let cols = [f.u, f.v, f.n];
    for r in 0..3 {
        for c in 0..3 {
            m.m[r][c] = [cols[c].x, cols[c].y, cols[c].z][r];
        }
        m.m[r][3] = [center.x, center.y, center.z][r];
    }
    m
}

/// Emboss `text` on a planar face of `target`. Returns the new mesh, glyph
/// count, and ink area (mm^2).
pub fn emboss_mesh(
    target: &Mesh,
    font_path: &FilePath,
    text: &str,
    size_mm: f64,
    depth_mm: f64,
    raised: bool,
    placement: &FacePlacement,
) -> OpResult<(Mesh, usize, f64)> {
    if !(depth_mm > 0.0) {
        return Err(OpError::new("emboss depth must be positive"));
    }
    let td = diagnose(target);
    if !strict_watertight(&td) {
        return Err(OpError::new("emboss target must be a closed solid"));
    }
    let frame = frame_for(target, placement)?;
    let overlap = (depth_mm * 0.15).clamp(0.05, 0.3).min(depth_mm * 0.5);
    let total_height = depth_mm + overlap;
    let (local, glyphs, ink_area) = text_solid(font_path, text, size_mm, total_height)?;
    // Raised: local z 0..depth+overlap maps to -overlap..depth.
    // Engraved: local z 0..depth+overlap maps to -depth..overlap.
    let n_shift = if raised { -overlap } else { -depth_mm };
    let m = frame_matrix(&frame, n_shift);
    let positions = local
        .positions
        .iter()
        .map(|&p| m.transform_point(p))
        .collect();
    let solid = Mesh {
        positions,
        tris: local.tris,
    };
    let mut result = fettle_kernel::boolean(
        target,
        &solid,
        if raised {
            BoolOp::Union
        } else {
            BoolOp::Subtract
        },
    )
    .map_err(|e| OpError::new(format!("emboss boolean failed: {e}")))?;
    if result.tris.is_empty() {
        return Err(OpError::new("emboss boolean produced no geometry"));
    }
    crate::ensure_positive(&mut result);
    let d = diagnose(&result);
    if !strict_watertight(&d) {
        return Err(OpError::new("emboss result is not watertight"));
    }
    let inspect = fettle_kernel::inspect(&result)
        .map_err(|e| OpError::new(format!("emboss result failed kernel validation: {e}")))?;
    if inspect.self_intersecting {
        return Err(OpError::new("emboss result is self-intersecting"));
    }
    let v0 = target.signed_volume();
    let v1 = result.signed_volume();
    if raised && v1 <= v0 - 1e-9 {
        return Err(OpError::new("raised emboss did not add material"));
    }
    if !raised && v1 >= v0 + 1e-9 {
        return Err(OpError::new("engraved emboss did not remove material"));
    }
    Ok((result, glyphs, ink_area))
}
