// SPDX-License-Identifier: MIT
//! Viewport: camera math, CPU picking, and the wgpu offscreen renderer
//! (shared with eframe's RenderState in the real app, or a stand-alone
//! no-surface device for the `--perf` benchmark).

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use egui_wgpu::RenderState;
use fettle_geom::{Mesh, Vec3};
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
            pitch: 0.32,
            distance: 160.0,
            fov_y: 45.0f32.to_radians(),
        }
    }
}

/// Maximum orbit elevation magnitude (89°); the camera never reaches the pole.
pub const PITCH_LIMIT: f32 = 89.0 * std::f32::consts::PI / 180.0;
/// Orbit sensitivity (radians per dragged pixel).
pub const ORBIT_RAD_PER_PX: f32 = 0.008;
/// Exponential zoom rate: distance scales by `exp(-wheel * ZOOM_RATE)`.
pub const ZOOM_RATE: f32 = 0.0015;

impl Camera {
    /// Z-up turntable eye: horizontal radius `d*cos(pitch)`, vertical offset
    /// `d*sin(pitch)`; elevation always equals `pitch` independent of yaw.
    pub fn eye(&self) -> [f32; 3] {
        let cp = self.pitch.cos();
        [
            self.target[0] + self.distance * cp * self.yaw.sin(),
            self.target[1] - self.distance * cp * self.yaw.cos(),
            self.target[2] + self.distance * self.pitch.sin(),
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
    /// Constrained Z-up turntable orbit: horizontal drag changes yaw,
    /// vertical drag changes pitch (clamped to ±89°), target is untouched.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * ORBIT_RAD_PER_PX;
        self.pitch = (self.pitch - dy * ORBIT_RAD_PER_PX).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }
    /// Cursor-anchored pan (grab): the world point under the cursor follows
    /// the drag delta in the screen plane.
    pub fn pan(&mut self, dx: f32, dy: f32, viewport_h: f32) {
        let (_, r, u) = self.basis();
        let scale = self.distance * (self.fov_y * 0.5).tan() * 2.0 / viewport_h.max(1.0);
        for i in 0..3 {
            self.target[i] += (-dx * scale) * r[i] + (dy * scale) * u[i];
        }
    }
    /// Distance-only zoom (no cursor anchor); kept for callers that only have
    /// a wheel delta and no pointer position.
    pub fn zoom(&mut self, wheel: f32) {
        self.distance = (self.distance * (-wheel * ZOOM_RATE).exp()).clamp(1.0, 50000.0);
    }
    /// Cursor-anchored zoom (wheel or drag-zoom): the world point under `pos`
    /// on the plane through `target` perpendicular to the view direction stays
    /// under `pos` while the distance scales by `exp(-wheel * ZOOM_RATE)`.
    pub fn zoom_at(&mut self, wheel: f32, rect: egui::Rect, pos: egui::Pos2) {
        let (eye, dir) = self.ray_pixel(rect, pos);
        let (f, _, _) = self.basis();
        let old = self.distance;
        let new = (old * (-wheel * ZOOM_RATE).exp()).clamp(1.0, 50000.0);
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let denom = dot(dir, f);
        if denom.abs() > 1e-4 {
            let to_target = [
                self.target[0] - eye[0],
                self.target[1] - eye[1],
                self.target[2] - eye[2],
            ];
            let t = dot(to_target, f) / denom;
            if t > 0.0 {
                let k = new / old;
                for i in 0..3 {
                    let p = eye[i] + dir[i] * t;
                    self.target[i] = p + (self.target[i] - p) * k;
                }
            }
        }
        self.distance = new;
    }
    /// Legacy fit-to-bbox helper kept for callers/tests without a viewport;
    /// uses a nominal 800x600 viewport and the UI-T7 70% framing rule.
    pub fn fit(&mut self, min: Vec3, max: Vec3) {
        self.fit_in_view(min, max, 800.0, 600.0);
    }

    /// UI-T7 fit: target = bbox centre; distance so the largest visible bbox
    /// extent projects to 70% of min(viewport width, height), preserving the
    /// current yaw/pitch. For the common landscape viewport the pixels-per-
    /// world-unit at the target plane is h / (2 * distance * tan(fov/2)).
    pub fn fit_in_view(&mut self, min: Vec3, max: Vec3, width: f32, height: f32) {
        let center = (min + max) * 0.5;
        let ext = max - min;
        let extent = ext.x.abs().max(ext.y.abs()).max(ext.z.abs()).max(1e-3) as f32;
        self.target = [center.x as f32, center.y as f32, center.z as f32];
        let min_dim = width.min(height).max(1.0);
        let target_span = 0.70 * min_dim;
        let px_per_unit_factor = height.max(1.0) / min_dim;
        self.distance = (extent * px_per_unit_factor / (2.0 * (self.fov_y * 0.5).tan() * 0.70))
            .clamp(1.0, 50000.0);
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height));
        let corners = [
            [min.x as f32, min.y as f32, min.z as f32],
            [max.x as f32, min.y as f32, min.z as f32],
            [max.x as f32, max.y as f32, min.z as f32],
            [min.x as f32, max.y as f32, min.z as f32],
            [min.x as f32, min.y as f32, max.z as f32],
            [max.x as f32, min.y as f32, max.z as f32],
            [max.x as f32, max.y as f32, max.z as f32],
            [min.x as f32, max.y as f32, max.z as f32],
        ];
        for _ in 0..8 {
            let mut min_x = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            let mut min_y = f32::INFINITY;
            let mut max_y = f32::NEG_INFINITY;
            let mut ok = true;
            for c in corners {
                match self.project(rect, c) {
                    Some(p) => {
                        min_x = min_x.min(p.x);
                        max_x = max_x.max(p.x);
                        min_y = min_y.min(p.y);
                        max_y = max_y.max(p.y);
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                self.distance = (self.distance * 1.5).min(50000.0);
                continue;
            }
            let span = (max_x - min_x).max(max_y - min_y);
            if !span.is_finite() || span <= 1e-4 {
                break;
            }
            let factor = span / target_span;
            if (factor - 1.0).abs() < 0.002 {
                break;
            }
            self.distance = (self.distance * factor).clamp(1.0, 50000.0);
        }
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

/// Shared ray/triangle search: nearest hit `(distance, object id, point)`.
fn pick_hit(
    scene: &Scene,
    cam: &Camera,
    rect: egui::Rect,
    pos: egui::Pos2,
) -> Option<(f64, ObjId, [f64; 3])> {
    let (o, d) = cam.ray_pixel(rect, pos);
    let orig = [o[0] as f64, o[1] as f64, o[2] as f64];
    let dir = [d[0] as f64, d[1] as f64, d[2] as f64];
    let mut best: Option<(f64, ObjId, [f64; 3])> = None;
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
                && best.is_none_or(|(bt, _, _)| dist < bt)
            {
                let p = [
                    orig[0] + dir[0] * dist,
                    orig[1] + dir[1] * dist,
                    orig[2] + dir[2] * dist,
                ];
                best = Some((dist, obj.id, p));
            }
        }
    }
    best
}

/// Pick the object under an NDC ray. Hidden objects are skipped; the nearest
/// triangle hit across all objects wins (correct occlusion).
pub fn pick(scene: &Scene, cam: &Camera, rect: egui::Rect, pos: egui::Pos2) -> Option<ObjId> {
    pick_hit(scene, cam, rect, pos).map(|(_, id, _)| id)
}

/// Nearest ray/triangle hit point in world mm (`None` if the ray misses).
pub fn pick_point(
    scene: &Scene,
    cam: &Camera,
    rect: egui::Rect,
    pos: egui::Pos2,
) -> Option<[f64; 3]> {
    pick_hit(scene, cam, rect, pos).map(|(_, _, p)| p)
}

/// Ray intersection with the ground plane z = 0 (in front of the eye only).
pub fn ground_plane_hit(cam: &Camera, rect: egui::Rect, pos: egui::Pos2) -> Option<[f64; 3]> {
    let (o, d) = cam.ray_pixel(rect, pos);
    let orig = [o[0] as f64, o[1] as f64, o[2] as f64];
    let dir = [d[0] as f64, d[1] as f64, d[2] as f64];
    if dir[2].abs() < 1e-9 {
        return None;
    }
    let t = -orig[2] / dir[2];
    if t <= 1e-6 {
        return None;
    }
    Some([orig[0] + dir[0] * t, orig[1] + dir[1] * t, 0.0])
}

/// Pivot target: nearest surface hit, else the ground-plane hit.
pub fn pick_point_or_ground(
    scene: &Scene,
    cam: &Camera,
    rect: egui::Rect,
    pos: egui::Pos2,
) -> Option<[f64; 3]> {
    pick_point(scene, cam, rect, pos).or_else(|| ground_plane_hit(cam, rect, pos))
}

// ---------------------------------------------------------------------------
// GPU vertex + WGSL (per-mesh cached identity-space buffers, per-object model)
// ---------------------------------------------------------------------------

/// Identity-space vertex: positions/normals only. Colour and selection live in
/// the per-object uniform so transform/colour/selection changes never rebuild
/// geometry buffers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct GpuVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
}

/// World-space grid/bed/axis vertex (separate unlit grid pipeline).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct GpuGridVertex {
    pub pos: [f32; 3],
    pub color: [f32; 4],
}

/// Per-object uniform: model matrix, inverse-transpose normal matrix and
/// colour + selected flag (`color_flags.a`: 0 = mesh, 1 = selected).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ObjectUniform {
    pub model: [[f32; 4]; 4],
    pub normal: [[f32; 4]; 4],
    pub color_flags: [f32; 4],
}

const SHADER: &str = r#"
struct U {
    vp: mat4x4<f32>,
    params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

struct Obj {
    model: mat4x4<f32>,
    nrm: mat4x4<f32>,
    color_flags: vec4<f32>,
};
@group(1) @binding(0) var<uniform> obj: Obj;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
};
struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) flags: f32,
};

fn round3(v: vec3<f32>) -> vec3<f32> {
    return sign(v) * floor(abs(v) * 1000.0 + vec3<f32>(0.5)) / 1000.0;
}

@vertex
fn vs(v: VIn) -> VOut {
    var o: VOut;
    let world4 = obj.model * vec4<f32>(v.pos, 1.0);
    // Keep the legacy 0.001 mm world-space quantization for the rasterized
    // world position (flat-shading derivatives match the pre-refactor
    // renderer pixel-for-pixel); clip positions use the full-precision world.
    o.world = round3(world4.xyz);
    o.clip = u.vp * vec4<f32>(o.world, 1.0);
    o.normal = (obj.nrm * vec4<f32>(v.normal, 0.0)).xyz;
    o.color = obj.color_flags.rgb;
    o.flags = obj.color_flags.a;
    return o;
}

@fragment
fn fs(in: VOut) -> @location(0) vec4<f32> {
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
    // UI-T9 / R5-1: selection never alters the face material or shading.
    // The 2.5 px accent silhouette rim and hover outline are painted as a
    // screen-space overlay after the viewport texture instead.
    return vec4<f32>(c, 1.0);
}
"#;

const GRID_SHADER: &str = r#"
struct U {
    vp: mat4x4<f32>,
    params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec4<f32>,
};
struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) world: vec3<f32>,
};

@vertex
fn vs_grid(v: VIn) -> VOut {
    var o: VOut;
    o.clip = u.vp * vec4<f32>(v.pos, 1.0);
    o.color = v.color;
    o.world = v.pos;
    return o;
}

@fragment
fn fs_grid(in: VOut) -> @location(0) vec4<f32> {
    let r = clamp(length(in.world.xz) / 141.42136, 0.0, 1.0);
    let fade = mix(1.0, 0.4, r);
    return vec4<f32>(in.color.rgb, in.color.a * fade);
}
"#;

const GRID_COLOR: [f32; 4] = [0.6235, 0.7020, 0.7843, 0.12];
const GRID_MAJOR_COLOR: [f32; 4] = [0.6235, 0.7020, 0.7843, 0.22];
const BED_FILL_COLOR: [f32; 4] = [0.1843, 0.7137, 0.6588, 0.04];
const BED_COLOR: [f32; 4] = [0.1843, 0.7137, 0.6588, 0.40];
const DEFAULT_OBJ_COLOR: [f32; 3] = [0.72, 0.76, 0.83];

fn push_grid(verts: &mut Vec<GpuGridVertex>, indices: &mut Vec<u32>) {
    let add_quad = |a: [f32; 3],
                    b: [f32; 3],
                    c: [f32; 3],
                    d: [f32; 3],
                    col: [f32; 4],
                    verts: &mut Vec<GpuGridVertex>,
                    indices: &mut Vec<u32>| {
        let base = verts.len() as u32;
        for p in [a, b, c, d] {
            verts.push(GpuGridVertex { pos: p, color: col });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    let z = -0.02f32;
    let half = 100.0f32;
    let w = 0.25f32;
    let step = 10.0f32;
    // Print-bed fill under the grid.
    add_quad(
        [-half, -half, z - 0.01],
        [half, -half, z - 0.01],
        [half, half, z - 0.01],
        [-half, half, z - 0.01],
        BED_FILL_COLOR,
        verts,
        indices,
    );
    let mut v = -half;
    let mut n = -10i32;
    while v <= half + 0.01 {
        let col = if n % 5 == 0 {
            GRID_MAJOR_COLOR
        } else {
            GRID_COLOR
        };
        add_quad(
            [v - w, -half, z],
            [v + w, -half, z],
            [v + w, half, z],
            [v - w, half, z],
            col,
            verts,
            indices,
        );
        add_quad(
            [-half, v - w, z],
            [half, v - w, z],
            [half, v + w, z],
            [-half, v + w, z],
            col,
            verts,
            indices,
        );
        v += step;
        n += 1;
    }
    // print bed perimeter outline (1.5 px at target, 1.0 world units thick)
    let b = 0.75f32;
    let pad = 100.0f32;
    add_quad(
        [-pad - b, -pad - b, z + 0.02],
        [pad + b, -pad - b, z + 0.02],
        [pad + b, -pad + b, z + 0.02],
        [-pad - b, -pad + b, z + 0.02],
        BED_COLOR,
        verts,
        indices,
    );
    add_quad(
        [-pad - b, pad - b, z + 0.02],
        [pad + b, pad - b, z + 0.02],
        [pad + b, pad + b, z + 0.02],
        [-pad - b, pad + b, z + 0.02],
        BED_COLOR,
        verts,
        indices,
    );
    add_quad(
        [-pad - b, -pad, z + 0.02],
        [-pad + b, -pad, z + 0.02],
        [-pad + b, pad, z + 0.02],
        [-pad - b, pad, z + 0.02],
        BED_COLOR,
        verts,
        indices,
    );
    add_quad(
        [pad - b, -pad, z + 0.02],
        [pad + b, -pad, z + 0.02],
        [pad + b, pad, z + 0.02],
        [pad - b, pad, z + 0.02],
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
        [0.898, 0.325, 0.294, 0.55],
        verts,
        indices,
    );
    add_quad(
        [-w, 0.0, 0.01],
        [w, 0.0, 0.01],
        [w, 30.0, 0.01],
        [-w, 30.0, 0.01],
        [0.341, 0.722, 0.361, 0.55],
        verts,
        indices,
    );
    // z axis as a thin vertical quad facing camera-ish
    add_quad(
        [-w, 0.0, 0.0],
        [w, 0.0, 0.0],
        [w, 0.0, 30.0],
        [-w, 0.0, 30.0],
        [0.290, 0.561, 0.906, 0.55],
        verts,
        indices,
    );
}

fn build_grid_geometry() -> (Vec<GpuGridVertex>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    push_grid(&mut verts, &mut indices);
    (verts, indices)
}

/// Convert a row-major fettle `Mat4` (column vectors) to WGSL column-major
/// storage for a `mat4x4<f32>` uniform.
pub fn mat4_to_cols_f32(m: &fettle_geom::Mat4) -> [[f32; 4]; 4] {
    let mut cols = [[0.0f32; 4]; 4];
    for (r, row) in m.m.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            cols[c][r] = *v as f32;
        }
    }
    cols
}

/// Inverse-transpose of the upper 3x3 of an affine model matrix, stored
/// column-major for WGSL. Falls back to identity for singular/non-finite
/// transforms (never divides by zero).
pub fn normal_matrix_cols_f32(m: &fettle_geom::Mat4) -> [[f32; 4]; 4] {
    let a = [
        [m.m[0][0], m.m[0][1], m.m[0][2]],
        [m.m[1][0], m.m[1][1], m.m[1][2]],
        [m.m[2][0], m.m[2][1], m.m[2][2]],
    ];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if !det.is_finite() || det.abs() < 1e-18 {
        return Mat4f::identity().0;
    }
    let cof = [
        [
            a[1][1] * a[2][2] - a[1][2] * a[2][1],
            -(a[1][0] * a[2][2] - a[1][2] * a[2][0]),
            a[1][0] * a[2][1] - a[1][1] * a[2][0],
        ],
        [
            -(a[0][1] * a[2][2] - a[0][2] * a[2][1]),
            a[0][0] * a[2][2] - a[0][2] * a[2][0],
            -(a[0][0] * a[2][1] - a[0][1] * a[2][0]),
        ],
        [
            a[0][1] * a[1][2] - a[0][2] * a[1][1],
            -(a[0][0] * a[1][2] - a[0][2] * a[1][0]),
            a[0][0] * a[1][1] - a[0][1] * a[1][0],
        ],
    ];
    let mut cols = [[0.0f32; 4]; 4];
    for r in 0..3 {
        for c in 0..3 {
            cols[c][r] = (cof[r][c] / det) as f32;
        }
    }
    cols[3][3] = 1.0;
    cols
}

/// Identity-space GPU geometry for one mesh: smooth area-weighted per-vertex
/// normals are computed once here from the local mesh and stored unrounded.
#[derive(Clone, Debug, Default)]
pub struct GpuMeshData {
    pub verts: Vec<GpuVertex>,
    pub indices: Vec<u32>,
}

/// Build identity-space vertex/index data + smooth normals for one mesh.
pub fn build_gpu_mesh(mesh: &Mesh) -> GpuMeshData {
    let npos = mesh.positions.len();
    let mut normals = vec![[0.0f64; 3]; npos];
    for t in &mesh.tris {
        let (i0, i1, i2) = (t[0] as usize, t[1] as usize, t[2] as usize);
        if i0 >= npos || i1 >= npos || i2 >= npos {
            continue;
        }
        let a = mesh.positions[i0];
        let b = mesh.positions[i1];
        let c = mesh.positions[i2];
        let n = (b - a).cross(c - a);
        for &i in t {
            let arr = &mut normals[i as usize];
            arr[0] += n.x;
            arr[1] += n.y;
            arr[2] += n.z;
        }
    }
    let mut verts = Vec::with_capacity(npos);
    for (i, p) in mesh.positions.iter().enumerate() {
        let n = normals[i];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let n = if len > 1e-12 {
            [n[0] / len, n[1] / len, n[2] / len]
        } else {
            [0.0, 0.0, 1.0]
        };
        verts.push(GpuVertex {
            pos: [p.x as f32, p.y as f32, p.z as f32],
            normal: [n[0] as f32, n[1] as f32, n[2] as f32],
        });
    }
    let mut indices = Vec::with_capacity(mesh.tris.len() * 3);
    for t in &mesh.tris {
        if (t[0] as usize) < npos && (t[1] as usize) < npos && (t[2] as usize) < npos {
            indices.extend_from_slice(t);
        }
    }
    GpuMeshData { verts, indices }
}

/// Pure geometry cache keyed by stable FNV mesh digest (for unit tests and
/// the GPU buffer cache's normal/vertex build accounting).
#[derive(Default)]
pub struct MeshGeometryCache {
    entries: std::collections::HashMap<String, std::sync::Arc<GpuMeshData>>,
    pub rebuild_count: u64,
}

impl MeshGeometryCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, digest: &str) -> Option<std::sync::Arc<GpuMeshData>> {
        self.entries.get(digest).cloned()
    }

    /// Look up by digest, building normals/vertices only on a cache miss.
    /// Returns `(data, rebuilt)`; rebuild count increments only on miss.
    pub fn get_or_build(
        &mut self,
        digest: &str,
        mesh: &Mesh,
    ) -> (std::sync::Arc<GpuMeshData>, bool) {
        if let Some(d) = self.entries.get(digest) {
            return (d.clone(), false);
        }
        let data = std::sync::Arc::new(build_gpu_mesh(mesh));
        self.rebuild_count += 1;
        self.entries.insert(digest.to_string(), data.clone());
        (data, true)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn retain_keys(&mut self, keys: &std::collections::HashSet<String>) {
        self.entries.retain(|k, _| keys.contains(k));
    }
}

/// Build the per-object uniform for an object: model + inverse-transpose
/// upper-3x3 normal matrix + colour/selection.
pub fn object_uniform(obj: &fettle_scene::model::Object, selected: bool) -> ObjectUniform {
    let color = obj
        .color
        .map(|c| {
            [
                c.0[0] as f32 / 255.0,
                c.0[1] as f32 / 255.0,
                c.0[2] as f32 / 255.0,
            ]
        })
        .unwrap_or(DEFAULT_OBJ_COLOR);
    ObjectUniform {
        model: mat4_to_cols_f32(&obj.transform),
        normal: normal_matrix_cols_f32(&obj.transform),
        color_flags: [
            color[0],
            color[1],
            color[2],
            if selected { 1.0 } else { 0.0 },
        ],
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    vp: [[f32; 4]; 4],
    params: [f32; 4],
}

struct GpuPipeline {
    pipeline: wgpu::RenderPipeline,
    grid_pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    obj_bgl: wgpu::BindGroupLayout,
}

fn create_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> GpuPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("fettle viewport shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let grid_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("fettle grid shader"),
        source: wgpu::ShaderSource::Wgsl(GRID_SHADER.into()),
    });
    let vp_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fettle viewport vp bgl"),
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
    let obj_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fettle viewport obj bgl"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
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
        label: Some("fettle viewport vp bg"),
        layout: &vp_bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }],
    });
    let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("fettle viewport pl"),
        bind_group_layouts: &[Some(&vp_bgl), Some(&obj_bgl)],
        immediate_size: 0,
    });
    let grid_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("fettle grid pl"),
        bind_group_layouts: &[Some(&vp_bgl)],
        immediate_size: 0,
    });
    let depth_stencil = Some(wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth32Float,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    });
    let color_target = Some(wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState::REPLACE),
        write_mask: wgpu::ColorWrites::ALL,
    });
    let scene_attrs = [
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
    ];
    let grid_attrs = [
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 12,
            shader_location: 1,
        },
    ];
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("fettle viewport pipeline"),
        layout: Some(&scene_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &scene_attrs,
            })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: std::slice::from_ref(&color_target),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: depth_stencil.clone(),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    let grid_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("fettle grid pipeline"),
        layout: Some(&grid_layout),
        vertex: wgpu::VertexState {
            module: &grid_shader,
            entry_point: Some("vs_grid"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuGridVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &grid_attrs,
            })],
        },
        fragment: Some(wgpu::FragmentState {
            module: &grid_shader,
            entry_point: Some("fs_grid"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    GpuPipeline {
        pipeline,
        grid_pipeline,
        uniform,
        bind_group,
        obj_bgl,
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

struct SceneDraw<'a> {
    vbuf: &'a wgpu::Buffer,
    ibuf: &'a wgpu::Buffer,
    index_count: u32,
    bind_group: &'a wgpu::BindGroup,
}

fn encode_scene_pass(
    encoder: &mut wgpu::CommandEncoder,
    target: &Target,
    gpu: &GpuPipeline,
    draws: &[SceneDraw<'_>],
    grid_vbuf: &wgpu::Buffer,
    grid_ibuf: &wgpu::Buffer,
    grid_index_count: u32,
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
    for d in draws {
        pass.set_bind_group(1, d.bind_group, &[]);
        pass.set_vertex_buffer(0, d.vbuf.slice(..));
        pass.set_index_buffer(d.ibuf.slice(..), wgpu::IndexFormat::Uint32);
        if d.index_count > 0 {
            pass.draw_indexed(0..d.index_count, 0, 0..1);
        }
    }
    // Grid/bed/axes: separate world-space unlit draw.
    pass.set_pipeline(&gpu.grid_pipeline);
    pass.set_bind_group(0, &gpu.bind_group, &[]);
    pass.set_vertex_buffer(0, grid_vbuf.slice(..));
    pass.set_index_buffer(grid_ibuf.slice(..), wgpu::IndexFormat::Uint32);
    pass.draw_indexed(0..grid_index_count, 0, 0..1);
}

struct GridBuffers {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    index_count: u32,
}

fn create_grid_buffers(device: &wgpu::Device) -> GridBuffers {
    use wgpu::util::DeviceExt;
    let (verts, indices) = build_grid_geometry();
    let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("fettle grid vbuf"),
        contents: bytemuck::cast_slice(&verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("fettle grid ibuf"),
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    GridBuffers {
        vbuf,
        ibuf,
        index_count: indices.len() as u32,
    }
}

struct CachedMeshBuffers {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    index_count: u32,
}

struct ObjectSlot {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// Attached viewport renderer used by the live app (shares eframe's device;
/// renders offscreen into an RGBA texture presented as an egui image).
/// Geometry buffers are cached per mesh digest; transforms only update
/// per-object uniforms, so live drags never touch vertex data.
pub struct ViewportRenderer {
    pub render_state: RenderState,
    pub adapter_name: String,
    gpu: GpuPipeline,
    target: Option<Target>,
    texture_id: Option<egui::TextureId>,
    grid: GridBuffers,
    mesh_cache: MeshGeometryCache,
    mesh_buffers: std::collections::HashMap<String, CachedMeshBuffers>,
    obj_slots: Vec<ObjectSlot>,
    /// Observable counter: increments once per actual per-mesh vertex/index
    /// buffer upload (normal recompute). Transform/colour/selection changes
    /// leave it unchanged.
    pub mesh_rebuild_count: u64,
    pub scene_tris: usize,
    pub smooth: bool,
}

impl ViewportRenderer {
    pub fn new(render_state: RenderState, smooth: bool) -> Self {
        let adapter_name = render_state.adapter.get_info().name;
        let gpu = create_pipeline(&render_state.device, wgpu::TextureFormat::Rgba8Unorm);
        let grid = create_grid_buffers(&render_state.device);
        ViewportRenderer {
            render_state,
            adapter_name,
            gpu,
            target: None,
            texture_id: None,
            grid,
            mesh_cache: MeshGeometryCache::new(),
            mesh_buffers: std::collections::HashMap::new(),
            obj_slots: Vec::new(),
            mesh_rebuild_count: 0,
            scene_tris: 0,
            smooth,
        }
    }

    fn ensure_object_slot(&mut self, idx: usize) {
        while self.obj_slots.len() <= idx {
            let size = std::mem::size_of::<ObjectUniform>() as u64;
            let buffer = self
                .render_state
                .device
                .create_buffer(&wgpu::BufferDescriptor {
                    label: Some("fettle object uniform"),
                    size: size.max(16),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            let bind_group =
                self.render_state
                    .device
                    .create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("fettle object bg"),
                        layout: &self.gpu.obj_bgl,
                        entries: &[wgpu::BindGroupEntry {
                            binding: 0,
                            resource: buffer.as_entire_binding(),
                        }],
                    });
            self.obj_slots.push(ObjectSlot { buffer, bind_group });
        }
    }

    /// Render the scene into the offscreen texture and return its egui texture
    /// id (None if the panel is zero-sized). `size_px` is clamped to >= 1.
    pub fn render(
        &mut self,
        scene: &Scene,
        cam: &Camera,
        size_px: [u32; 2],
        smooth: bool,
        _scene_version: u64,
    ) -> Option<egui::TextureId> {
        let width = size_px[0].clamp(1, 8192);
        let height = size_px[1].clamp(1, 8192);
        let resized = match &self.target {
            Some(t) => t.width != width || t.height != height,
            None => true,
        };
        if resized {
            self.target = Some(create_target(&self.render_state.device, width, height));
        }

        // Update per-object data + fetch/build cached mesh buffers. This loop
        // is O(objects): no vertices are touched unless a mesh digest is new.
        let mut draws: Vec<(usize, String)> = Vec::with_capacity(scene.objects.len());
        let mut used_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut scene_tris = 0usize;
        for obj in &scene.objects {
            if !obj.visible || obj.mesh.tris.is_empty() {
                continue;
            }
            let digest = obj.mesh_digest.clone();
            if !self.mesh_buffers.contains_key(&digest) {
                let (data, _) = self.mesh_cache.get_or_build(&digest, &obj.mesh);
                let device = &self.render_state.device;
                let vbuf = if data.verts.is_empty() {
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("fettle empty vbuf"),
                        size: 4,
                        usage: wgpu::BufferUsages::VERTEX,
                        mapped_at_creation: false,
                    })
                } else {
                    use wgpu::util::DeviceExt;
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("fettle mesh vbuf"),
                        contents: bytemuck::cast_slice(&data.verts),
                        usage: wgpu::BufferUsages::VERTEX,
                    })
                };
                let ibuf = if data.indices.is_empty() {
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("fettle empty ibuf"),
                        size: 4,
                        usage: wgpu::BufferUsages::INDEX,
                        mapped_at_creation: false,
                    })
                } else {
                    use wgpu::util::DeviceExt;
                    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("fettle mesh ibuf"),
                        contents: bytemuck::cast_slice(&data.indices),
                        usage: wgpu::BufferUsages::INDEX,
                    })
                };
                self.mesh_buffers.insert(
                    digest.clone(),
                    CachedMeshBuffers {
                        vbuf,
                        ibuf,
                        index_count: data.indices.len() as u32,
                    },
                );
                self.mesh_rebuild_count += 1;
            }
            used_keys.insert(digest.clone());
            let slot = draws.len();
            self.ensure_object_slot(slot);
            let uni = object_uniform(obj, scene.selection.contains(&obj.id));
            self.render_state.queue.write_buffer(
                &self.obj_slots[slot].buffer,
                0,
                bytemuck::bytes_of(&uni),
            );
            draws.push((slot, digest));
            scene_tris += obj.mesh.tris.len();
        }
        self.scene_tris = scene_tris;
        // Bound long-session cache growth: prune meshes not used this frame
        // only when the cache is clearly oversized.
        if self.mesh_buffers.len() > used_keys.len().saturating_mul(2) + 32 {
            self.mesh_buffers.retain(|k, _| used_keys.contains(k));
            self.mesh_cache.retain_keys(&used_keys);
        } else {
            let cache_cap = used_keys.len().saturating_mul(2) + 64;
            if self.mesh_cache.len() > cache_cap {
                self.mesh_cache.retain_keys(&used_keys);
            }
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
        self.render_state
            .queue
            .write_buffer(&self.gpu.uniform, 0, bytemuck::bytes_of(&uni));
        let mut encoder =
            self.render_state
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("fettle viewport encoder"),
                });
        let mut draw_refs = Vec::with_capacity(draws.len());
        for (slot, key) in &draws {
            let buffers = self.mesh_buffers.get(key)?;
            let slot = &self.obj_slots[*slot];
            draw_refs.push(SceneDraw {
                vbuf: &buffers.vbuf,
                ibuf: &buffers.ibuf,
                index_count: buffers.index_count,
                bind_group: &slot.bind_group,
            });
        }
        encode_scene_pass(
            &mut encoder,
            target,
            &self.gpu,
            &draw_refs,
            &self.grid.vbuf,
            &self.grid.ibuf,
            self.grid.index_count,
        );
        self.render_state.queue.submit(Some(encoder.finish()));
        // Register/update the egui texture that points at our offscreen view.
        let rs = &self.render_state;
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
    let grid = create_grid_buffers(&device);
    use wgpu::util::DeviceExt;
    let data = build_gpu_mesh(&mesh);
    let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("perf vbuf"),
        contents: bytemuck::cast_slice(&data.verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("perf ibuf"),
        contents: bytemuck::cast_slice(&data.indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    let obj = fettle_scene::model::Object::new(
        1,
        "Perf Sphere",
        "sphere",
        None,
        mesh.clone(),
        fettle_geom::Mat4::IDENTITY,
        None,
        true,
    );
    let obj_uni = object_uniform(&obj, false);
    let obj_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("perf obj uniform"),
        contents: bytemuck::bytes_of(&obj_uni),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let obj_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("perf obj bg"),
        layout: &gpu.obj_bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: obj_buf.as_entire_binding(),
        }],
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
    let draw = SceneDraw {
        vbuf: &vbuf,
        ibuf: &ibuf,
        index_count: data.indices.len() as u32,
        bind_group: &obj_bg,
    };

    let draw_one = |dev: &wgpu::Device, q: &wgpu::Queue| {
        let mut encoder = dev.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("perf encoder"),
        });
        encode_scene_pass(
            &mut encoder,
            &target,
            &gpu,
            std::slice::from_ref(&draw),
            &grid.vbuf,
            &grid.ibuf,
            grid.index_count,
        );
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
    scene.objects.push(fettle_scene::model::Object::new(
        id,
        "Grid Sphere",
        "sphere",
        None,
        mesh,
        fettle_geom::Mat4::IDENTITY,
        None,
        true,
    ));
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

/// Geometry-cache key for the scene: visible object ids + stable per-object
/// mesh content digests + shading mode. Deliberately excludes transforms,
/// colours, visibility-only changes and selection, so a transform-only change
/// keeps this digest identical (no mesh buffers need rebuilding).
pub fn mesh_rebuild_digest(scene: &Scene, smooth: bool) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    for obj in &scene.objects {
        if !obj.visible || obj.mesh.tris.is_empty() {
            continue;
        }
        feed(&obj.id.to_le_bytes());
        feed(&(obj.mesh_digest.len() as u64).to_le_bytes());
        feed(obj.mesh_digest.as_bytes());
    }
    feed(&[u8::from(smooth)]);
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::{Mat4, shapes::box_mesh};
    use fettle_scene::model::{Object, Scene};

    fn rect() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0))
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn cursor_plane_point(cam: &Camera, rect: egui::Rect, pos: egui::Pos2) -> [f32; 3] {
        let (eye, dir) = cam.ray_pixel(rect, pos);
        let (f, _, _) = cam.basis();
        let to_t = [
            cam.target[0] - eye[0],
            cam.target[1] - eye[1],
            cam.target[2] - eye[2],
        ];
        let t = dot(to_t, f) / dot(dir, f);
        [
            eye[0] + dir[0] * t,
            eye[1] + dir[1] * t,
            eye[2] + dir[2] * t,
        ]
    }

    fn box_scene() -> Scene {
        let mut scene = Scene::default();
        let id = scene.alloc_id();
        scene.objects.push(Object::new(
            id,
            "Box 1",
            "box",
            None,
            box_mesh(Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0)),
            Mat4::IDENTITY,
            None,
            true,
        ));
        scene
    }

    #[test]
    fn eye_elevation_matches_pitch_for_all_yaw() {
        let mut cam = Camera::default();
        for yi in 0..12 {
            let yaw = -std::f32::consts::PI + yi as f32 * (2.0 * std::f32::consts::PI / 12.0);
            for &pitch in &[-1.5f32, -0.9, -0.2, 0.0, 0.42, 1.2, 1.5] {
                cam.yaw = yaw;
                cam.pitch = pitch;
                cam.distance = 160.0;
                cam.target = [1.0, -2.0, 10.0];
                let e = cam.eye();
                let dz = e[2] - cam.target[2];
                let dx = e[0] - cam.target[0];
                let dy = e[1] - cam.target[1];
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                let elev = (dz / d).asin();
                assert!(
                    (elev - pitch).abs() < 1e-4,
                    "yaw={yaw} pitch={pitch} elev={elev}"
                );
                let horiz = (dx * dx + dy * dy).sqrt();
                assert!((horiz - cam.distance * pitch.cos()).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn orbit_axes_are_isolated_and_clamped() {
        let base = Camera::default();
        // horizontal-only drag changes yaw only
        let mut c = base.clone();
        c.orbit(25.0, 0.0);
        assert!((c.yaw - (base.yaw - 25.0 * ORBIT_RAD_PER_PX)).abs() < 1e-6);
        assert_eq!(c.pitch, base.pitch);
        assert_eq!(c.target, base.target);
        assert_eq!(c.distance, base.distance);
        // vertical-only drag changes pitch only (drag up = dy negative raises view)
        let mut c = base.clone();
        c.orbit(0.0, -30.0);
        assert_eq!(c.yaw, base.yaw);
        assert!((c.pitch - (base.pitch + 30.0 * ORBIT_RAD_PER_PX)).abs() < 1e-6);
        assert_eq!(c.target, base.target);
        // pitch clamps at ±89°, no flip, basis finite, eye != target
        let mut c = base.clone();
        c.orbit(0.0, -100000.0);
        assert!((c.pitch - PITCH_LIMIT).abs() < 1e-6);
        let mut c2 = base.clone();
        c2.orbit(0.0, 100000.0);
        assert!((c2.pitch + PITCH_LIMIT).abs() < 1e-6);
        for cc in [&c, &c2] {
            let (f, r, u) = cc.basis();
            for v in [f, r, u] {
                assert!(v.iter().all(|x| x.is_finite()), "non-finite basis {v:?}");
            }
            assert!((dot(f, f) - 1.0).abs() < 1e-4);
            let e = cc.eye();
            let sep = ((e[0] - cc.target[0]).powi(2)
                + (e[1] - cc.target[1]).powi(2)
                + (e[2] - cc.target[2]).powi(2))
            .sqrt();
            assert!(sep > 1.0);
            assert!(cc.view_proj(1.4).0.iter().flatten().all(|x| x.is_finite()));
        }
    }

    #[test]
    fn zoom_at_keeps_cursor_point() {
        let r = rect();
        let mut cam = Camera::default();
        let pos = egui::pos2(720.0, 240.0);
        let p = cursor_plane_point(&cam, r, pos);
        let before = cam.project(r, p).unwrap();
        assert!((before - pos).length() < 0.5);
        let old_d = cam.distance;
        cam.zoom_at(120.0, r, pos);
        assert!((cam.distance - old_d * (-120.0 * ZOOM_RATE).exp()).abs() < 1e-3);
        let after = cam.project(r, p).unwrap();
        assert!(
            (after - pos).length() < 0.5,
            "before={before:?} after={after:?} pos={pos:?}"
        );
        // opposite wheel sign moves back
        let zoomed = cam.distance;
        cam.zoom_at(-120.0, r, pos);
        assert!(cam.distance > zoomed);
        // clamp holds
        for _ in 0..100 {
            cam.zoom_at(5000.0, r, pos);
        }
        assert!(cam.distance >= 1.0 && cam.distance.is_finite());
        for _ in 0..100 {
            cam.zoom_at(-5000.0, r, pos);
        }
        assert!(cam.distance <= 50000.0 && cam.distance.is_finite());
    }

    #[test]
    fn pan_keeps_cursor_point() {
        let r = rect();
        let mut cam = Camera::default();
        let pos = egui::pos2(300.0, 420.0);
        let p = cursor_plane_point(&cam, r, pos);
        let d = egui::vec2(40.0, -25.0);
        let before = cam.project(r, p).unwrap();
        assert!((before - pos).length() < 0.5);
        let old = cam.clone();
        cam.pan(d.x, d.y, r.height());
        assert_eq!(cam.yaw, old.yaw);
        assert_eq!(cam.pitch, old.pitch);
        assert_eq!(cam.distance, old.distance);
        let after = cam.project(r, p).unwrap();
        let expect = pos + d;
        assert!(
            (after - expect).length() < 0.5,
            "after={after:?} expect={expect:?}"
        );
    }

    #[test]
    fn fit_frames_bbox() {
        let r = rect();
        let mut cam = Camera::default();
        cam.fit(Vec3::new(-10.0, -10.0, 0.0), Vec3::new(10.0, 10.0, 20.0));
        assert!((cam.target[0]).abs() < 1e-4);
        assert!((cam.target[1]).abs() < 1e-4);
        assert!((cam.target[2] - 10.0).abs() < 1e-4);
        assert!(cam.distance > 1.0 && cam.distance.is_finite());
        for x in [-10.0f32, 10.0] {
            for y in [-10.0f32, 10.0] {
                for z in [0.0f32, 20.0] {
                    let p = cam.project(r, [x, y, z]).expect("corner in front");
                    assert!(p.x >= r.left() && p.x <= r.right(), "x={} p={p:?}", p.x);
                    assert!(p.y >= r.top() && p.y <= r.bottom(), "y={} p={p:?}", p.y);
                }
            }
        }
    }

    #[test]
    fn pick_point_hits_box_top_and_ground_fallback() {
        let r = rect();
        let scene = box_scene();
        let cam = Camera::default();
        let center = cam.project(r, [0.0, 0.0, 10.0]).unwrap();
        assert_eq!(pick(&scene, &cam, r, center), Some(1));
        let p = pick_point(&scene, &cam, r, center).expect("box hit point");
        // Nearest hit must lie on the box surface (the camera sees the -Y face first).
        assert!(
            (p[1] + 10.0).abs() < 1e-3,
            "expected -Y face hit, got {p:?}"
        );
        assert!(p[0].abs() <= 10.0 + 1e-3);
        assert!(p[2] >= -1e-3 && p[2] <= 20.0 + 1e-3);
        assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
        // Ground fallback: a ray aimed below the box hits z=0 in front.
        let low = egui::pos2(r.center().x + 330.0, r.bottom() - 8.0);
        let g = ground_plane_hit(&cam, r, low).expect("ground hit");
        assert!(g[2].abs() < 1e-9);
        assert!(g[0].is_finite() && g[1].is_finite());
        assert!(pick_point_or_ground(&scene, &cam, r, low).is_some());
    }
}

#[cfg(test)]
mod phase33_tests {
    use super::*;
    use fettle_geom::{Mat4, Vec3, diagnose, shapes::box_mesh, strict_watertight};
    use fettle_scene::model::{Object, Rgb, Scene};

    fn apply_cols(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
        let mut out = [0.0f32; 3];
        for (r, slot) in out.iter_mut().enumerate() {
            *slot = m[0][r] * p[0] + m[1][r] * p[1] + m[2][r] * p[2] + m[3][r];
        }
        out
    }

    fn box_obj(transform: Mat4) -> Object {
        Object::new(
            1,
            "Box",
            "box",
            None,
            box_mesh(Vec3::new(-5.0, -4.0, -3.0), Vec3::new(10.0, 8.0, 6.0)),
            transform,
            None,
            true,
        )
    }

    #[test]
    fn shader_world_math_matches_cpu_world_mesh_within_1e_6() {
        let mesh = box_mesh(Vec3::new(-5.0, -4.0, -3.0), Vec3::new(10.0, 8.0, 6.0));
        let data = build_gpu_mesh(&mesh);
        let transforms = [
            Mat4::IDENTITY,
            Mat4::translation(Vec3::new(5.0, -3.0, 2.0)),
            Mat4::rotation_euler_deg(25.0, -40.0, 15.0),
            Mat4::scale(Vec3::new(2.0, 0.5, 1.5)),
            Mat4::compose_trs(
                Vec3::new(3.0, -2.0, 1.5),
                [20.0, -30.0, 40.0],
                Vec3::new(1.5, 0.75, 2.0),
            ),
        ];
        for tf in transforms {
            let obj = Object::new(1, "Box", "box", None, mesh.clone(), tf, None, true);
            let old_world = obj.world_mesh().positions;
            let model = mat4_to_cols_f32(&tf);
            for (i, v) in data.verts.iter().enumerate() {
                let p = apply_cols(&model, v.pos);
                let e = old_world[i];
                let d = ((p[0] as f64 - e.x).powi(2)
                    + (p[1] as f64 - e.y).powi(2)
                    + (p[2] as f64 - e.z).powi(2))
                .sqrt();
                assert!(
                    d <= 1e-6,
                    "vertex {i} transform {tf:?} world mismatch {d} (shader {p:?}, cpu {:?})",
                    [e.x, e.y, e.z]
                );
            }
        }
    }

    fn old_world_normals(obj: &Object) -> Vec<[f64; 3]> {
        let wm = obj.world_mesh();
        let n = wm.positions.len();
        let mut normals = vec![[0.0f64; 3]; n];
        for t in &wm.tris {
            let a = wm.positions[t[0] as usize];
            let b = wm.positions[t[1] as usize];
            let c = wm.positions[t[2] as usize];
            let f = (b - a).cross(c - a);
            for &i in t {
                let arr = &mut normals[i as usize];
                arr[0] += f.x;
                arr[1] += f.y;
                arr[2] += f.z;
            }
        }
        for arr in &mut normals {
            let l = (arr[0] * arr[0] + arr[1] * arr[1] + arr[2] * arr[2]).sqrt();
            if l > 1e-12 {
                arr[0] /= l;
                arr[1] /= l;
                arr[2] /= l;
            } else {
                *arr = [0.0, 0.0, 1.0];
            }
        }
        normals
    }

    #[test]
    fn normals_under_nonuniform_scale_and_rotation_match_world_mesh() {
        let tf = Mat4::compose_trs(
            Vec3::new(2.0, -1.0, 3.0),
            [15.0, -25.0, 35.0],
            Vec3::new(2.0, 0.5, 1.5),
        );
        let obj = box_obj(tf);
        let data = build_gpu_mesh(&obj.mesh);
        let expected = old_world_normals(&obj);
        let nmat = normal_matrix_cols_f32(&obj.transform);
        for (i, v) in data.verts.iter().enumerate() {
            let n = apply_cols(&nmat, v.normal);
            let l = ((n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) as f64).sqrt();
            assert!(l > 1e-6, "degenerate transformed normal");
            let got = [n[0] as f64 / l, n[1] as f64 / l, n[2] as f64 / l];
            let e = expected[i];
            let dot = (got[0] * e[0] + got[1] * e[1] + got[2] * e[2]).clamp(-1.0, 1.0);
            assert!(
                dot > 0.99999,
                "vertex {i} normal direction mismatch dot={dot} got={got:?} expected={e:?}"
            );
        }
        // Singular transform must not produce NaN/divide-by-zero.
        let singular = Mat4::scale(Vec3::new(0.0, 1.0, 1.0));
        let m = normal_matrix_cols_f32(&singular);
        assert!(m.iter().flatten().all(|v| v.is_finite()));
        assert!(m.iter().flatten().any(|v| (*v - 1.0).abs() < 1e-6));
    }

    #[test]
    fn cached_world_bbox_matches_world_mesh_bbox_for_transforms() {
        for tf in [
            Mat4::IDENTITY,
            Mat4::translation(Vec3::new(4.0, -6.0, 2.0)),
            Mat4::rotation_euler_deg(20.0, 30.0, -10.0),
            Mat4::scale(Vec3::new(2.0, 0.5, 1.5)),
            Mat4::compose_trs(
                Vec3::new(-3.0, 2.0, 1.0),
                [10.0, 20.0, 30.0],
                Vec3::new(1.2, 0.8, 2.0),
            ),
        ] {
            let obj = box_obj(tf);
            let a = obj.world_bbox();
            let b = obj.world_mesh().bbox();
            for (x, y) in [
                (a.min.x, b.min.x),
                (a.min.y, b.min.y),
                (a.min.z, b.min.z),
                (a.max.x, b.max.x),
                (a.max.y, b.max.y),
                (a.max.z, b.max.z),
            ] {
                assert!((x - y).abs() <= 1e-9, "bbox mismatch {x} vs {y}");
            }
        }
    }

    #[test]
    fn mesh_rebuild_digest_ignores_transform_color_and_selection() {
        let mut scene = Scene::default();
        let id = scene.alloc_id();
        scene.objects.push(box_obj(Mat4::IDENTITY));
        scene.objects[0].id = id;
        let d0 = mesh_rebuild_digest(&scene, false);
        // Transform, colour, selection and visibility-only changes keep it.
        scene.objects[0].transform = Mat4::compose_trs(
            Vec3::new(3.0, 4.0, 5.0),
            [10.0, 20.0, 30.0],
            Vec3::splat(2.0),
        );
        scene.objects[0].color = Some(Rgb([200, 100, 50]));
        scene.selection = vec![id];
        assert_eq!(d0, mesh_rebuild_digest(&scene, false));
        assert_ne!(d0, mesh_rebuild_digest(&scene, true));
        // A real mesh change changes the digest.
        scene.objects[0].set_mesh(box_mesh(Vec3::ZERO, Vec3::splat(10.0)));
        assert_ne!(d0, mesh_rebuild_digest(&scene, false));
    }

    #[test]
    fn geometry_cache_rebuilds_only_when_mesh_digest_changes() {
        let mut cache = MeshGeometryCache::new();
        let mut obj = box_obj(Mat4::IDENTITY);
        let (_, rebuilt) = cache.get_or_build(&obj.mesh_digest, &obj.mesh);
        assert!(rebuilt);
        assert_eq!(cache.rebuild_count, 1);
        // Transform/colour changes do not alter the digest or rebuild.
        obj.transform = Mat4::translation(Vec3::new(10.0, 0.0, 0.0));
        obj.color = Some(Rgb([10, 20, 30]));
        let (_, rebuilt) = cache.get_or_build(&obj.mesh_digest, &obj.mesh);
        assert!(!rebuilt);
        assert_eq!(cache.rebuild_count, 1);
        // Shared identical mesh digest hits the same cache entry.
        let other = box_obj(Mat4::rotation_z(45.0));
        assert_eq!(other.mesh_digest, obj.mesh_digest);
        let (_, rebuilt) = cache.get_or_build(&other.mesh_digest, &other.mesh);
        assert!(!rebuilt);
        assert_eq!(cache.rebuild_count, 1);
        // Actual geometry change rebuilds once.
        obj.set_mesh(box_mesh(Vec3::new(-1.0, -1.0, -1.0), Vec3::splat(2.0)));
        let (_, rebuilt) = cache.get_or_build(&obj.mesh_digest, &obj.mesh);
        assert!(rebuilt);
        assert_eq!(cache.rebuild_count, 2);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn object_uniform_preserves_color_and_selection_flag() {
        let mut obj = box_obj(Mat4::IDENTITY);
        let unselected = object_uniform(&obj, false);
        assert_eq!(unselected.color_flags[3], 0.0);
        assert!((unselected.color_flags[0] - DEFAULT_OBJ_COLOR[0]).abs() < 1e-6);
        obj.color = Some(Rgb([255, 0, 128]));
        let selected = object_uniform(&obj, true);
        assert_eq!(selected.color_flags[0], 1.0);
        assert_eq!(selected.color_flags[1], 0.0);
        assert!((selected.color_flags[2] - 128.0 / 255.0).abs() < 1e-6);
        assert_eq!(selected.color_flags[3], 1.0);
    }

    #[test]
    fn gpu_mesh_normals_identity_and_watertight_sanity() {
        let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let data = build_gpu_mesh(&mesh);
        assert_eq!(data.verts.len(), mesh.positions.len());
        assert_eq!(data.indices.len(), mesh.tris.len() * 3);
        for v in &data.verts {
            let l =
                (v.normal[0] * v.normal[0] + v.normal[1] * v.normal[1] + v.normal[2] * v.normal[2])
                    .sqrt();
            assert!((l - 1.0).abs() < 1e-5);
        }
        let mut scene = Scene::default();
        let id = scene.alloc_id();
        scene.objects.push(Object::new(
            id,
            "Box",
            "box",
            None,
            mesh,
            Mat4::IDENTITY,
            None,
            true,
        ));
        let wm = scene.objects[0].world_mesh();
        assert!(strict_watertight(&diagnose(&wm)));
    }

    #[test]
    fn selection_shader_does_not_tint_or_replace_base_material() {
        // Regression guard for R5-1: selection colour/rim must come from the
        // screen-space overlay, never from modifying the fragment base colour.
        assert!(!SHADER.contains("in.flags > 0.5"));
        assert!(!SHADER.contains("mix(c,"));
        assert!(!SHADER.contains("0.1843, 0.7137, 0.6588"));
    }
}
