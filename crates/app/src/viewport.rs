//! Viewport: camera math, CPU picking, and the wgpu offscreen renderer
//! (shared with eframe's RenderState in the real app, or a stand-alone
//! no-surface device for the `--perf` benchmark).

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use egui_wgpu::RenderState;
use fettle_geom::Vec3;
use fettle_scene::model::{ObjId, Scene};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Small row-major 4x4 f32 matrix helpers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Mat4f(pub [[f32; 4]; 4]);

impl Mat4f {
    pub fn identity() -> Self {
        Mat4f([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }
    pub fn mul(&self, o: &Mat4f) -> Mat4f {
        let mut r = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += self.0[i][k] * o.0[k][j];
                }
                r[i][j] = s;
            }
        }
        Mat4f(r)
    }
    pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4f {
        let f = 1.0 / (fov_y * 0.5).tan();
        let nf = 1.0 / (near - far);
        Mat4f([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, far * nf, far * near * nf],
            [0.0, 0.0, -1.0, 0.0],
        ])
    }
    pub fn look_at(eye: [f32; 3], target: [f32; 3], up: [f32; 3]) -> Mat4f {
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: [f32; 3], b: [f32; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let norm = |a: [f32; 3]| {
            let l = dot(a, a).sqrt().max(1e-12);
            [a[0] / l, a[1] / l, a[2] / l]
        };
        let f = norm(sub(target, eye));
        let s = norm(cross(f, up));
        let u = cross(s, f);
        Mat4f([
            [s[0], s[1], s[2], -dot(s, eye)],
            [u[0], u[1], u[2], -dot(u, eye)],
            [-f[0], -f[1], -f[2], dot(f, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }
    pub fn transform_point(&self, p: [f32; 3]) -> [f32; 4] {
        let mut o = [0.0f32; 4];
        for (i, row) in self.0.iter().enumerate() {
            o[i] = row[0] * p[0] + row[1] * p[1] + row[2] * p[2] + row[3];
        }
        o
    }
    pub fn to_cols(&self) -> [[f32; 4]; 4] {
        let mut c = [[0.0f32; 4]; 4];
        for (r, row) in self.0.iter().enumerate() {
            for (col, v) in row.iter().enumerate() {
                c[col][r] = *v;
            }
        }
        c
    }
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Camera {
    pub target: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov_y: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            target: [0.0, 0.0, 10.0],
            yaw: 0.65,
            pitch: 0.42,
            distance: 160.0,
            fov_y: 45.0f32.to_radians(),
        }
    }
}

impl Camera {
    pub fn eye(&self) -> [f32; 3] {
        let cp = self.pitch.cos();
        [
            self.target[0] + self.distance * self.yaw.sin() * cp,
            self.target[1] + self.distance * self.pitch.sin(),
            self.target[2] + self.distance * self.yaw.cos() * cp,
        ]
    }
    pub fn basis(&self) -> ([f32; 3], [f32; 3], [f32; 3]) {
        let eye = self.eye();
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: [f32; 3], b: [f32; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let norm = |a: [f32; 3]| {
            let l = dot(a, a).sqrt().max(1e-12);
            [a[0] / l, a[1] / l, a[2] / l]
        };
        let f = norm(sub(self.target, eye));
        let r = norm(cross(f, [0.0, 0.0, 1.0]));
        let u = cross(r, f);
        (f, r, u)
    }
    pub fn view_proj(&self, aspect: f32) -> Mat4f {
        let v = Mat4f::look_at(self.eye(), self.target, [0.0, 0.0, 1.0]);
        let p = Mat4f::perspective(
            self.fov_y,
            aspect.max(0.01),
            0.1,
            self.distance * 20.0 + 2000.0,
        );
        p.mul(&v)
    }
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.008;
        self.pitch = (self.pitch + dy * 0.008).clamp(-1.5, 1.5);
    }
    pub fn pan(&mut self, dx: f32, dy: f32, viewport_h: f32) {
        let (_, r, u) = self.basis();
        let scale = self.distance * (self.fov_y * 0.5).tan() * 2.0 / viewport_h.max(1.0);
        for i in 0..3 {
            self.target[i] += (-dx * scale) * r[i] + (dy * scale) * u[i];
        }
    }
    pub fn zoom(&mut self, wheel: f32) {
        self.distance = (self.distance * (1.0 - wheel * 0.0015)).clamp(1.0, 50000.0);
    }
    pub fn fit(&mut self, min: Vec3, max: Vec3) {
        let center = (min + max) * 0.5;
        let diag = (max - min).length().max(1.0);
        self.target = [center.x as f32, center.y as f32, center.z as f32];
        self.distance = (diag as f32) * 1.35 / (self.fov_y * 0.5).tan();
    }
    /// Ray through pixel coordinates inside `rect` (egui points).
    pub fn ray_pixel(&self, rect: egui::Rect, pos: egui::Pos2) -> ([f32; 3], [f32; 3]) {
        let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let nx = (pos.x - rect.left()) / rect.width().max(1.0) * 2.0 - 1.0;
        let ny = 1.0 - (pos.y - rect.top()) / rect.height().max(1.0) * 2.0;
        let (f, r, u) = self.basis();
        let t = (self.fov_y * 0.5).tan();
        let dir = {
            let mut d = [0.0f32; 3];
            for i in 0..3 {
                d[i] = f[i] + r[i] * nx * t * aspect + u[i] * ny * t;
            }
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-12);
            [d[0] / l, d[1] / l, d[2] / l]
        };
        (self.eye(), dir)
    }
    /// Project a world point to pixel coordinates inside `rect` (None if behind).
    pub fn project(&self, rect: egui::Rect, p: [f32; 3]) -> Option<egui::Pos2> {
        let aspect = (rect.width() / rect.height().max(1.0)).max(0.01);
        let c = self.view_proj(aspect).transform_point(p);
        if c[3] <= 1e-6 {
            return None;
        }
        let nx = c[0] / c[3];
        let ny = c[1] / c[3];
        Some(egui::pos2(
            rect.left() + (nx * 0.5 + 0.5) * rect.width(),
            rect.top() + (0.5 - ny * 0.5) * rect.height(),
        ))
    }
}

// ---------------------------------------------------------------------------
// CPU ray picking (triangle-exact, nearest hit wins; correct occlusion)
// ---------------------------------------------------------------------------

fn ray_triangle(orig: [f64; 3], dir: [f64; 3], a: Vec3, b: Vec3, c: Vec3) -> Option<f64> {
    let e1 = b - a;
    let e2 = c - a;
    let pv = [
        dir[1] * e2.z - dir[2] * e2.y,
        dir[2] * e2.x - dir[0] * e2.z,
        dir[0] * e2.y - dir[1] * e2.x,
    ];
    let det = e1.x * pv[0] + e1.y * pv[1] + e1.z * pv[2];
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = [orig[0] - a.x, orig[1] - a.y, orig[2] - a.z];
    let u = (tv[0] * pv[0] + tv[1] * pv[1] + tv[2] * pv[2]) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = [
        tv[1] * e1.z - tv[2] * e1.y,
        tv[2] * e1.x - tv[0] * e1.z,
        tv[0] * e1.y - tv[1] * e1.x,
    ];
    let v = (dir[0] * qv[0] + dir[1] * qv[1] + dir[2] * qv[2]) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = (e2.x * qv[0] + e2.y * qv[1] + e2.z * qv[2]) * inv;
    (t > 1e-7).then_some(t)
}

/// Pick the object under an NDC ray. Hidden objects are skipped; the nearest
/// triangle hit across all objects wins (correct occlusion).
pub fn pick(scene: &Scene, cam: &Camera, rect: egui::Rect, pos: egui::Pos2) -> Option<ObjId> {
    let (o, d) = cam.ray_pixel(rect, pos);
    let orig = [o[0] as f64, o[1] as f64, o[2] as f64];
    let dir = [d[0] as f64, d[1] as f64, d[2] as f64];
    let mut best: Option<(f64, ObjId)> = None;
    for obj in &scene.objects {
        if !obj.visible {
            continue;
        }
        let wm = obj.world_mesh();
        let bb = wm.bbox();
        // AABB slab test
        let mut tmin = 0.0f64;
        let mut tmax = f64::INFINITY;
        let mut hit = true;
        for (k, (mn, mx)) in [
            (bb.min.x, bb.max.x),
            (bb.min.y, bb.max.y),
            (bb.min.z, bb.max.z),
        ]
        .iter()
        .enumerate()
        {
            let (lo, hi) = (*mn, *mx);
            if dir[k].abs() < 1e-12 {
                if orig[k] < lo || orig[k] > hi {
                    hit = false;
                    break;
                }
            } else {
                let mut t0 = (lo - orig[k]) / dir[k];
                let mut t1 = (hi - orig[k]) / dir[k];
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                tmin = tmin.max(t0);
                tmax = tmax.min(t1);
                if tmin > tmax {
                    hit = false;
                    break;
                }
            }
        }
        if !hit {
            continue;
        }
        for t in &wm.tris {
            let a = wm.positions[t[0] as usize];
            let b = wm.positions[t[1] as usize];
            let c = wm.positions[t[2] as usize];
            if let Some(dist) = ray_triangle(orig, dir, a, b, c)
                && best.is_none_or(|(bt, _)| dist < bt)
            {
                best = Some((dist, obj.id));
            }
        }
    }
    best.map(|(_, id)| id)
}

// ---------------------------------------------------------------------------
// GPU vertex + WGSL
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct GpuVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    /// 0 = mesh, 1 = selected mesh, 2 = grid/bed/axis line geometry.
    pub flags: f32,
}

const SHADER: &str = r#"
struct U {
    vp: mat4x4<f32>,
    params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) flags: f32,
};
struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) flags: f32,
};

@vertex
fn vs(v: VIn) -> VOut {
    var o: VOut;
    o.clip = u.vp * vec4<f32>(v.pos, 1.0);
    o.world = v.pos;
    o.normal = v.normal;
    o.color = v.color;
    o.flags = v.flags;
    return o;
}

@fragment
fn fs(in: VOut) -> @location(0) vec4<f32> {
    if (in.flags > 1.5) {
        return vec4<f32>(in.color, 1.0);
    }
    var n = normalize(in.normal);
    if (u.params.x > 0.5) {
        // flat shading: geometric face normal from screen-space derivatives
        let fnrm = cross(dpdx(in.world), dpdy(in.world));
        let l = length(fnrm);
        if (l > 1e-12) {
            n = fnrm / l;
        }
    }
    let key = normalize(vec3<f32>(0.35, -0.55, 0.75));
    let fill = normalize(vec3<f32>(-0.4, 0.5, 0.4));
    let ndl = abs(dot(n, key));
    let ndf = abs(dot(n, fill));
    let light = 0.28 + 0.55 * ndl + 0.17 * ndf;
    var c = in.color * light;
    if (in.flags > 0.5 && in.flags < 1.5) {
        let rim = pow(1.0 - abs(dot(n, normalize(vec3<f32>(0.0, 0.0, 1.0)))), 2.0);
        c = mix(c, vec3<f32>(1.0, 0.56, 0.12), 0.38 + 0.35 * rim);
    }
    return vec4<f32>(c, 1.0);
}
"#;

const GRID_COLOR: [f32; 3] = [0.24, 0.26, 0.30];
const BED_COLOR: [f32; 3] = [0.36, 0.38, 0.44];
const DEFAULT_OBJ_COLOR: [f32; 3] = [0.72, 0.76, 0.83];

fn push_grid(verts: &mut Vec<GpuVertex>, indices: &mut Vec<u32>) {
    let add_quad = |a: [f32; 3],
                    b: [f32; 3],
                    c: [f32; 3],
                    d: [f32; 3],
                    col: [f32; 3],
                    verts: &mut Vec<GpuVertex>,
                    indices: &mut Vec<u32>| {
        let base = verts.len() as u32;
        for p in [a, b, c, d] {
            verts.push(GpuVertex {
                pos: p,
                normal: [0.0, 0.0, 1.0],
                color: col,
                flags: 2.0,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    let z = -0.02f32;
    let half = 100.0f32;
    let w = 0.25f32;
    let step = 10.0f32;
    let mut v = -half;
    while v <= half + 0.01 {
        add_quad(
            [v - w, -half, z],
            [v + w, -half, z],
            [v + w, half, z],
            [v - w, half, z],
            GRID_COLOR,
            verts,
            indices,
        );
        add_quad(
            [-half, v - w, z],
            [half, v - w, z],
            [half, v + w, z],
            [-half, v + w, z],
            GRID_COLOR,
            verts,
            indices,
        );
        v += step;
    }
    // print bed border
    let b = 2.0f32;
    add_quad(
        [-half - b, -half - b, z],
        [half + b, -half - b, z],
        [half + b, -half + b, z],
        [-half - b, -half + b, z],
        BED_COLOR,
        verts,
        indices,
    );
    // origin axis lines (red X, green Y, blue Z)
    add_quad(
        [0.0, -w, 0.01],
        [30.0, -w, 0.01],
        [30.0, w, 0.01],
        [0.0, w, 0.01],
        [0.75, 0.25, 0.25],
        verts,
        indices,
    );
    add_quad(
        [-w, 0.0, 0.01],
        [w, 0.0, 0.01],
        [w, 30.0, 0.01],
        [-w, 30.0, 0.01],
        [0.25, 0.7, 0.3],
        verts,
        indices,
    );
    // z axis as a thin vertical quad facing camera-ish
    add_quad(
        [-w, 0.0, 0.0],
        [w, 0.0, 0.0],
        [w, 0.0, 30.0],
        [-w, 0.0, 30.0],
        [0.3, 0.45, 0.85],
        verts,
        indices,
    );
}

fn round3(v: f64) -> f64 {
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

/// Build vertex/index data for the scene (world-space batched meshes + grid).
pub fn build_scene_geometry(scene: &Scene) -> (Vec<GpuVertex>, Vec<u32>, usize) {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    let mut scene_tris = 0usize;
    for obj in &scene.objects {
        if !obj.visible || obj.mesh.tris.is_empty() {
            continue;
        }
        let wm = obj.world_mesh();
        let base = verts.len() as u32;
        let npos = wm.positions.len();
        // Smooth per-vertex normals (area weighted); degenerate normals fall back to +Z.
        let mut normals = vec![[0.0f64; 3]; npos];
        for t in &wm.tris {
            let a = wm.positions[t[0] as usize];
            let b = wm.positions[t[1] as usize];
            let c = wm.positions[t[2] as usize];
            let n = (b - a).cross(c - a);
            for &i in t {
                let arr = &mut normals[i as usize];
                arr[0] += n.x;
                arr[1] += n.y;
                arr[2] += n.z;
            }
        }
        let col = obj
            .color
            .map(|c| {
                [
                    c.0[0] as f32 / 255.0,
                    c.0[1] as f32 / 255.0,
                    c.0[2] as f32 / 255.0,
                ]
            })
            .unwrap_or(DEFAULT_OBJ_COLOR);
        let selected = scene.selection.contains(&obj.id);
        for (i, p) in wm.positions.iter().enumerate() {
            let n = normals[i];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let n = if len > 1e-12 {
                [n[0] / len, n[1] / len, n[2] / len]
            } else {
                [0.0, 0.0, 1.0]
            };
            verts.push(GpuVertex {
                pos: [round3(p.x) as f32, round3(p.y) as f32, round3(p.z) as f32],
                normal: [n[0] as f32, n[1] as f32, n[2] as f32],
                color: col,
                flags: if selected { 1.0 } else { 0.0 },
            });
        }
        for t in &wm.tris {
            indices.extend_from_slice(&[base + t[0], base + t[1], base + t[2]]);
        }
        scene_tris += wm.tris.len();
    }
    push_grid(&mut verts, &mut indices);
    (verts, indices, scene_tris)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    vp: [[f32; 4]; 4],
    params: [f32; 4],
}

struct GpuPipeline {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

fn create_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> GpuPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("fettle viewport shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fettle viewport bgl"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fettle viewport uniform"),
        size: std::mem::size_of::<Uniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("fettle viewport bg"),
        layout: &bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("fettle viewport pl"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("fettle viewport pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 0,
                        shader_location: 0,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 12,
                        shader_location: 1,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 24,
                        shader_location: 2,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32,
                        offset: 36,
                        shader_location: 3,
                    },
                ],
            })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    GpuPipeline {
        pipeline,
        uniform,
        bind_group,
    }
}

struct Target {
    width: u32,
    height: u32,
    view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
}

fn create_target(device: &wgpu::Device, width: u32, height: u32) -> Target {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fettle viewport color"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fettle viewport depth"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    Target {
        width,
        height,
        view: tex.create_view(&wgpu::TextureViewDescriptor::default()),
        depth_view: depth.create_view(&wgpu::TextureViewDescriptor::default()),
    }
}

fn clip_aspect(w: u32, h: u32) -> f32 {
    (w.max(1) as f32) / (h.max(1) as f32)
}

#[allow(clippy::too_many_arguments)]
fn encode_scene_pass(
    encoder: &mut wgpu::CommandEncoder,
    target: &Target,
    gpu: &GpuPipeline,
    vbuf: &wgpu::Buffer,
    ibuf: &wgpu::Buffer,
    index_count: u32,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("fettle viewport pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target.view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.075,
                    g: 0.085,
                    b: 0.105,
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &target.depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(&gpu.pipeline);
    pass.set_bind_group(0, &gpu.bind_group, &[]);
    pass.set_vertex_buffer(0, vbuf.slice(..));
    pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint32);
    if index_count > 0 {
        pass.draw_indexed(0..index_count, 0, 0..1);
    }
}

/// Attached viewport renderer used by the live app (shares eframe's device;
/// renders offscreen into an RGBA texture presented as an egui image).
pub struct ViewportRenderer {
    pub render_state: RenderState,
    pub adapter_name: String,
    gpu: GpuPipeline,
    target: Option<Target>,
    texture_id: Option<egui::TextureId>,
    vbuf: Option<wgpu::Buffer>,
    ibuf: Option<wgpu::Buffer>,
    index_count: u32,
    built_key: u64,
    pub scene_tris: usize,
    pub smooth: bool,
}

impl ViewportRenderer {
    pub fn new(render_state: RenderState, smooth: bool) -> Self {
        let adapter_name = render_state.adapter.get_info().name;
        let gpu = create_pipeline(&render_state.device, wgpu::TextureFormat::Rgba8Unorm);
        ViewportRenderer {
            render_state,
            adapter_name,
            gpu,
            target: None,
            texture_id: None,
            vbuf: None,
            ibuf: None,
            index_count: 0,
            built_key: 0,
            scene_tris: 0,
            smooth,
        }
    }

    fn scene_key(scene: &Scene, smooth: bool) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut feed = |b: u8| {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        };
        for b in scene.digest().bytes() {
            feed(b);
        }
        let sel: Vec<u64> = scene.selection.clone();
        for id in sel {
            for b in id.to_le_bytes() {
                feed(b);
            }
        }
        feed(smooth as u8);
        h
    }

    fn rebuild(&mut self, scene: &Scene) {
        let (verts, indices, scene_tris) = build_scene_geometry(scene);
        let device = &self.render_state.device;
        let vbuf = if verts.is_empty() {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("fettle empty vbuf"),
                size: 4,
                usage: wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            })
        } else {
            use wgpu::util::DeviceExt;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("fettle scene vbuf"),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        let ibuf = if indices.is_empty() {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("fettle empty ibuf"),
                size: 4,
                usage: wgpu::BufferUsages::INDEX,
                mapped_at_creation: false,
            })
        } else {
            use wgpu::util::DeviceExt;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("fettle scene ibuf"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            })
        };
        self.vbuf = Some(vbuf);
        self.ibuf = Some(ibuf);
        self.index_count = indices.len() as u32;
        self.scene_tris = scene_tris;
    }

    /// Render the scene into the offscreen texture and return its egui texture
    /// id (None if the panel is zero-sized). `size_px` is clamped to >= 1.
    pub fn render(
        &mut self,
        scene: &Scene,
        cam: &Camera,
        size_px: [u32; 2],
        smooth: bool,
        scene_version: u64,
    ) -> Option<egui::TextureId> {
        let width = size_px[0].clamp(1, 8192);
        let height = size_px[1].clamp(1, 8192);
        // Cheap key: the app bumps `scene_version` on every scene/selection
        // change, so no per-frame full-mesh digest is needed.
        let key = scene_version.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (smooth as u64);
        let _ = scene;
        if key != self.built_key || self.vbuf.is_none() {
            self.rebuild(scene);
            self.built_key = key;
        }
        let rs = &self.render_state;
        let resized = match &self.target {
            Some(t) => t.width != width || t.height != height,
            None => true,
        };
        if resized {
            self.target = Some(create_target(&rs.device, width, height));
        }
        let target = self.target.as_ref().unwrap();
        let aspect = clip_aspect(width, height);
        let vp = cam.view_proj(aspect);
        let uni = Uniforms {
            vp: vp.to_cols(),
            params: [
                if smooth { 0.0 } else { 1.0 },
                width as f32,
                height as f32,
                0.0,
            ],
        };
        rs.queue
            .write_buffer(&self.gpu.uniform, 0, bytemuck::bytes_of(&uni));
        let mut encoder = rs
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("fettle viewport encoder"),
            });
        encode_scene_pass(
            &mut encoder,
            target,
            &self.gpu,
            self.vbuf.as_ref()?,
            self.ibuf.as_ref()?,
            self.index_count,
        );
        rs.queue.submit(Some(encoder.finish()));
        // Register/update the egui texture that points at our offscreen view.
        let mut renderer = rs.renderer.write();
        let id = if let Some(id) = self.texture_id {
            if resized {
                renderer.update_egui_texture_from_wgpu_texture(
                    &rs.device,
                    &target.view,
                    wgpu::FilterMode::Linear,
                    id,
                );
            }
            id
        } else {
            let id = renderer.register_native_texture(
                &rs.device,
                &target.view,
                wgpu::FilterMode::Linear,
            );
            self.texture_id = Some(id);
            id
        };
        Some(id)
    }

    pub fn texture_id(&self) -> Option<egui::TextureId> {
        self.texture_id
    }
}

// ---------------------------------------------------------------------------
// Stand-alone offscreen perf runner (`fettle-app --perf`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PerfReport {
    pub protocol: String,
    pub adapter_name: String,
    pub driver: String,
    pub backend: String,
    pub device_type: String,
    pub triangles: usize,
    pub frames: usize,
    pub warmup_frames: usize,
    pub viewport: [u32; 2],
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub min_ms: f64,
    pub max_ms: f64,
    pub samples_ms: Vec<f64>,
    pub rustc: String,
    pub timestamp_unix: u64,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p).ceil() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

const WARMUP_FRAMES: usize = 1;

/// Stand-alone offscreen wgpu benchmark (no surface, no vsync): generates a
/// sphere with at least `target_tris` triangles, uploads it once, and times
/// `frames` full scene render passes with a GPU wait per frame.
pub fn run_perf(
    target_tris: usize,
    frames: usize,
    adapter_query: Option<&str>,
) -> Result<PerfReport, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    if adapters.is_empty() {
        return Err("no wgpu adapters found".to_string());
    }
    let q = adapter_query.map(|s| s.to_ascii_lowercase());
    let mut chosen = None;
    if let Some(q) = &q {
        chosen = adapters
            .iter()
            .position(|a| a.get_info().name.to_ascii_lowercase().contains(q));
        if chosen.is_none() {
            return Err(format!("no wgpu adapter matching \"{q}\""));
        }
    }
    let idx = chosen.unwrap_or_else(|| {
        adapters
            .iter()
            .position(|a| a.get_info().device_type == wgpu::DeviceType::DiscreteGpu)
            .or_else(|| {
                adapters
                    .iter()
                    .position(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
            })
            .unwrap_or(0)
    });
    let adapter = &adapters[idx];
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("fettle perf device"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        memory_hints: Default::default(),
        trace: wgpu::Trace::Off,
        experimental_features: Default::default(),
    }))
    .map_err(|e| format!("request_device failed: {e}"))?;

    // Target >= requested triangles with a UV sphere: tris = 2*seg*(rings-1).
    let seg = ((target_tris as f64 / 2.0).sqrt().ceil() as usize).max(16);
    let rings = seg + 1;
    let mesh = fettle_ops::primitives::sphere_mesh(50.0, seg, rings)
        .map_err(|e| format!("mesh generation failed: {e}"))?;
    let tris = mesh.tris.len();
    let (width, height) = (1280u32, 800u32);
    let target = create_target(&device, width, height);
    let gpu = create_pipeline(&device, wgpu::TextureFormat::Rgba8Unorm);
    use wgpu::util::DeviceExt;
    // Single-object geometry (plus grid/bed) matching the live renderer layout.
    let (verts, indices, _) = {
        let mut tmp = Scene::default();
        let tid = tmp.alloc_id();
        tmp.objects.push(fettle_scene::model::Object {
            id: tid,
            name: "Perf Sphere".into(),
            kind: "sphere".into(),
            parent: None,
            mesh: mesh.clone(),
            transform: fettle_geom::Mat4::IDENTITY,
            color: None,
            visible: true,
        });
        build_scene_geometry(&tmp)
    };
    let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("perf vbuf"),
        contents: bytemuck::cast_slice(&verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("perf ibuf"),
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    let mut cam = Camera::default();
    let bb = mesh.bbox();
    cam.fit(bb.min, bb.max);
    let vp = cam.view_proj(clip_aspect(width, height));
    let uni = Uniforms {
        vp: vp.to_cols(),
        params: [0.0, width as f32, height as f32, 0.0],
    };
    queue.write_buffer(&gpu.uniform, 0, bytemuck::bytes_of(&uni));
    let index_count = indices.len() as u32;

    let draw_one = |dev: &wgpu::Device, q: &wgpu::Queue| {
        let mut encoder = dev.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("perf encoder"),
        });
        encode_scene_pass(&mut encoder, &target, &gpu, &vbuf, &ibuf, index_count);
        q.submit(Some(encoder.finish()));
        let _ = dev.poll(wgpu::PollType::wait_indefinitely());
    };
    for _ in 0..WARMUP_FRAMES {
        draw_one(&device, &queue);
    }
    let mut samples = Vec::with_capacity(frames);
    for _ in 0..frames {
        let t0 = std::time::Instant::now();
        draw_one(&device, &queue);
        samples.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    let mut sorted = samples.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let mean = samples.iter().sum::<f64>() / samples.len().max(1) as f64;
    let backend = format!("{:?}", info.backend);
    let device_type = format!("{:?}", info.device_type);
    let driver = info.driver.clone();
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(PerfReport {
        protocol: "offscreen wgpu, no surface/vsync; sphere >= requested tris; one render pass + submit + device.poll(wait) per frame; warmup frames recorded".into(),
        adapter_name: info.name,
        driver,
        backend,
        device_type,
        triangles: tris,
        frames: samples.len(),
        warmup_frames: WARMUP_FRAMES,
        viewport: [width, height],
        mean_ms: mean,
        p50_ms: percentile(&sorted, 0.50),
        p95_ms: percentile(&sorted, 0.95),
        min_ms: sorted.first().copied().unwrap_or(0.0),
        max_ms: sorted.last().copied().unwrap_or(0.0),
        samples_ms: samples,
        rustc: env!("CARGO_PKG_VERSION").to_string(),
        timestamp_unix: ts,
    })
}

/// Headless smoke helper: build a scene with a grid sphere for perf.
pub fn perf_scene(tris_target: usize) -> Scene {
    let seg = ((tris_target as f64 / 2.0).sqrt().ceil() as usize).max(16);
    let rings = seg + 1;
    let mesh = fettle_ops::primitives::sphere_mesh(50.0, seg, rings).unwrap();
    let mut scene = Scene::default();
    let id = scene.alloc_id();
    scene.objects.push(fettle_scene::model::Object {
        id,
        name: "Grid Sphere".into(),
        kind: "sphere".into(),
        parent: None,
        mesh,
        transform: fettle_geom::Mat4::IDENTITY,
        color: None,
        visible: true,
    });
    scene.selection = vec![id];
    scene
}

/// Save an egui screenshot (RGBA) to a PNG file.
pub fn save_color_image_png(path: &std::path::Path, img: &egui::ColorImage) -> Result<(), String> {
    let [w, h] = img.size;
    let mut buf = Vec::with_capacity(w * h * 4);
    for px in &img.pixels {
        buf.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
    }
    let file =
        std::fs::File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let enc = image::codecs::png::PngEncoder::new(file);
    image::ImageEncoder::write_image(
        enc,
        &buf,
        w as u32,
        h as u32,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| format!("cannot encode PNG: {e}"))
}

/// Helper for the app to report GPU adapter stats in the status/diagnostics.
pub fn adapter_label(rs: Option<&RenderState>) -> String {
    rs.map(|r| r.adapter.get_info().name)
        .unwrap_or_else(|| "no gpu".to_string())
}

/// Keep Arc imported for downstream modules that store RenderState clones.
pub type SharedRenderState = Arc<RenderState>;

/// Placeholder mesh helper used by tests.
pub fn scene_triangle_count(scene: &Scene) -> usize {
    scene
        .objects
        .iter()
        .filter(|o| o.visible)
        .map(|o| o.mesh.tris.len())
        .sum()
}

pub fn world_bbox_of(scene: &Scene, id: ObjId) -> Option<fettle_geom::Aabb> {
    scene.object(id).map(|o| o.world_bbox())
}

pub fn mesh_rebuild_digest(scene: &Scene, smooth: bool) -> u64 {
    ViewportRenderer::scene_key(scene, smooth)
}
