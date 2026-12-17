// SPDX-License-Identifier: MIT
//! Deterministic Phase 0 corpus generator.
//!
//! Produces corpus/generated/:
//!   cases/<id>.stl|obj     defect cases + clean controls
//!   pairs/<pair>_a|b.stl   multi-model boolean pairs (some pre-broken)
//!   manifest.json          case metadata, expected diagnostic signatures,
//!                          ground-truth volumes
//!   pairs.json             pair metadata + expected merge/subtract volumes
//!
//! Everything derives from a fixed splitmix64 seed, so regeneration is
//! byte-for-byte reproducible.

use fettle_geom::shapes::{box_mesh, cylinder, icosphere};
use fettle_geom::{Mat4, Mesh, Vec3};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const SEED: u64 = 0x0F3E_77D1_2026_C0DE;
const VERSION: u32 = 1;

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }
    fn chance(&mut self, pct: u32) -> bool {
        (self.next_u64() % 100) < pct as u64
    }
}

#[derive(Serialize)]
struct Case {
    id: String,
    path: String,
    format: String,
    source: String,
    classes: Vec<String>,
    expected_signature: BTreeMap<String, u32>,
    ground_truth_volume: f64,
    is_control: bool,
    unit_negative_control: bool,
    notes: String,
}

#[derive(Serialize)]
struct PairSide {
    path: String,
    source: String,
    defects: Vec<String>,
    ground_truth_volume: f64,
}

#[derive(Serialize)]
struct PairEntry {
    id: String,
    a: PairSide,
    b: PairSide,
    expected_merge_volume: f64,
    expected_subtract_volume: f64,
    expected_intersect_volume: f64,
    notes: String,
}

#[derive(Serialize)]
struct Manifest {
    generator: String,
    version: u32,
    seed: String,
    description: String,
    counts: BTreeMap<String, usize>,
    cases: Vec<Case>,
}

struct Gen {
    out: PathBuf,
    rng: Rng,
    cases: Vec<Case>,
    pairs: Vec<PairEntry>,
    sig_counts: BTreeMap<String, usize>,
}

fn sig(pairs: &[(&str, u32)]) -> BTreeMap<String, u32> {
    let mut m = BTreeMap::new();
    for &(k, v) in pairs {
        let e = m.entry(k.to_string()).or_insert(0);
        *e = (*e).max(v);
    }
    m
}

fn merge_sig(a: &BTreeMap<String, u32>, b: &BTreeMap<String, u32>) -> BTreeMap<String, u32> {
    let mut m = a.clone();
    for (k, v) in b {
        let e = m.entry(k.clone()).or_insert(0);
        *e = (*e).max(*v);
    }
    m
}

/// Pick a clean closed source shape deterministically.
fn random_source(rng: &mut Rng, kind: Option<usize>) -> (Mesh, String) {
    let kind = kind.unwrap_or_else(|| rng.range(4));
    match kind {
        0 => {
            let sx = (10 + 5 * rng.range(9)) as f64;
            let sy = (10 + 5 * rng.range(9)) as f64;
            let sz = (10 + 5 * rng.range(9)) as f64;
            (
                box_mesh(Vec3::ZERO, Vec3::new(sx, sy, sz)),
                format!("box_{sx}x{sy}x{sz}"),
            )
        }
        1 => {
            let r = [6.0, 8.0, 10.0, 12.0, 15.0][rng.range(5)];
            let sub = if rng.chance(30) { 3 } else { 2 };
            (icosphere(r, sub), format!("icosphere_r{r}_s{sub}"))
        }
        2 => {
            let r = [4.0, 5.0, 6.0, 8.0, 10.0][rng.range(5)];
            let h = [8.0, 10.0, 12.0, 15.0, 20.0][rng.range(5)];
            let n = [12usize, 16, 20, 24, 32][rng.range(5)];
            (cylinder(r, h, n), format!("cylinder_r{r}_h{h}_n{n}"))
        }
        _ => {
            let s = (10 + 10 * rng.range(5)) as f64;
            let thin = (s * 0.25).max(2.0);
            (
                box_mesh(Vec3::ZERO, Vec3::new(s, s, thin)),
                format!("plate_{s}x{thin}"),
            )
        }
    }
}

fn flip_faces(mesh: &mut Mesh, faces: &[usize]) {
    for &f in faces {
        if f < mesh.tris.len() {
            mesh.tris[f].swap(1, 2);
        }
    }
}

fn apply_deleted_faces(mesh: &mut Mesh, rng: &mut Rng) -> String {
    // Delete 1 or 2 faces from a single flat face pair where possible (so a
    // planar hole fill restores the exact original volume).
    let n = mesh.tris.len();
    let two = rng.chance(60);
    let mut pick = Vec::new();
    if n == 12 {
        // box/plate: faces are stored in pairs per side
        let side = rng.range(6);
        pick.push(side * 2);
        if two {
            pick.push(side * 2 + 1);
        }
    } else {
        let f = rng.range(n);
        pick.push(f);
        if two {
            // an adjacent face: find one sharing a vertex
            let t = mesh.tris[f];
            let cand = (0..n).find(|&j| {
                j != f && {
                    let u = mesh.tris[j];
                    t.iter().any(|v| u.contains(v))
                }
            });
            if let Some(j) = cand {
                pick.push(j);
            }
        }
    }
    pick.sort_unstable();
    pick.dedup();
    for &f in pick.iter().rev() {
        if f < mesh.tris.len() {
            mesh.tris.remove(f);
        }
    }
    format!("deleted {} face(s)", pick.len())
}

fn apply_duplicate_shell(mesh: &mut Mesh) -> String {
    let extra = mesh.tris.clone();
    mesh.tris.extend(extra);
    "duplicated the whole shell in place".to_string()
}

fn apply_zero_area(mesh: &mut Mesh, rng: &mut Rng) -> String {
    let bbox = mesh.bbox();
    let center = bbox.center();
    let k = 1 + rng.range(3);
    for j in 0..k {
        let off = Vec3::new(
            (rng.range(11) as f64 - 5.0) * 0.5,
            (rng.range(11) as f64 - 5.0) * 0.5,
            (rng.range(11) as f64 - 5.0) * 0.5,
        );
        let p = center + off;
        if j % 2 == 0 {
            // zero-area triangle with two coincident vertices (survives f32 STL)
            let q = p + Vec3::new(0.3, 0.1, 0.2);
            let base = mesh.positions.len() as u32;
            mesh.positions.push(p);
            mesh.positions.push(p);
            mesh.positions.push(q);
            mesh.tris.push([base, base + 1, base + 2]);
        } else {
            // collapsed triangle (three copies of the same point)
            let base = mesh.positions.len() as u32;
            mesh.positions.push(p);
            mesh.positions.push(p);
            mesh.positions.push(p);
            mesh.tris.push([base, base + 1, base + 2]);
        }
    }
    format!("added {k} zero-area triangle(s)")
}

fn apply_nonmanifold_edge(mesh: &mut Mesh, rng: &mut Rng) -> String {
    let n = mesh.tris.len();
    let f = rng.range(n);
    let t = mesh.tris[f];
    let slot = rng.range(3);
    let u = t[slot];
    let v = t[(slot + 1) % 3];
    let pu = mesh.positions[u as usize];
    let pv = mesh.positions[v as usize];
    let bbox = mesh.bbox();
    let diag = bbox.diagonal().max(1.0);
    let dir = Vec3::new(
        0.13 + 0.02 * rng.range(5) as f64,
        0.07 + 0.03 * rng.range(5) as f64,
        0.05 + 0.01 * rng.range(5) as f64,
    )
    .normalized();
    let p = (pu + pv) * 0.5 + dir * (diag * 0.2);
    let id = mesh.positions.len() as u32;
    mesh.positions.push(p);
    mesh.tris.push([u, v, id]);
    "added a fin triangle on an existing edge".to_string()
}

fn apply_wrong_winding(mesh: &mut Mesh, rng: &mut Rng) -> String {
    let n = mesh.tris.len();
    let pct = 25 + rng.range(45);
    let mut flipped = 0usize;
    for t in &mut mesh.tris {
        if rng.chance(pct as u32) {
            t.swap(1, 2);
            flipped += 1;
        }
    }
    if flipped == 0 || flipped == n {
        mesh.tris[0].swap(1, 2);
        flipped = 1;
    }
    format!("flipped {flipped} of {n} faces at random")
}

fn apply_transform(mesh: &mut Mesh, sx: f64, sy: f64, sz: f64) -> String {
    let m = Mat4::scale(Vec3::new(sx, sy, sz));
    for p in &mut mesh.positions {
        *p = m.transform_point(*p);
    }
    format!("scaled by ({sx}, {sy}, {sz})")
}

fn random_scaled_boxes(rng: &mut Rng) -> (Mesh, f64) {
    // Two axis-aligned boxes that overlap in a box: A = [0,sa]^3,
    // B = [dx, dx+sb] x [dy, dy+sb] x [dz, dz+sb] with 0 < dx < sa and
    // dx + sb > sa (surfaces intersect, neither contains the other).
    let sa = [10.0, 15.0, 20.0, 30.0][rng.range(4)];
    let sb = [8.0, 12.0, 16.0, 20.0][rng.range(4)];
    let pick_offset = |rng: &mut Rng, sa: f64, sb: f64| -> f64 {
        let lo = ((sa - sb).max(0.0) + 1.0).max(1.0);
        let hi = sa - 1.0;
        let lo_i = lo.ceil() as usize;
        let hi_i = hi.floor() as usize;
        (lo_i + rng.range(hi_i.saturating_sub(lo_i) + 1)) as f64
    };
    let (dx, dy, dz) = (
        pick_offset(rng, sa, sb),
        pick_offset(rng, sa, sb),
        pick_offset(rng, sa, sb),
    );
    let a = box_mesh(Vec3::ZERO, Vec3::splat(sa));
    let b = box_mesh(Vec3::new(dx, dy, dz), Vec3::splat(sb));
    let box_side_axis =
        |a0: f64, a1: f64, b0: f64, b1: f64| -> f64 { (a1.min(b1) - a0.max(b0)).max(0.0) };
    let ix = box_side_axis(0.0, sa, dx, dx + sb);
    let iy = box_side_axis(0.0, sa, dy, dy + sb);
    let iz = box_side_axis(0.0, sa, dz, dz + sb);
    let va = sa * sa * sa;
    let vb = sb * sb * sb;
    let inter = ix * iy * iz;
    let union = va + vb - inter;
    let mut m = Mesh {
        positions: a.positions.clone(),
        tris: a.tris.clone(),
    };
    let base = a.positions.len() as u32;
    m.positions.extend_from_slice(&b.positions);
    for t in &b.tris {
        m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
    }
    let _ = (ix, iy, iz);
    (m, union)
}

/// 1mm cube with the whole top face subdivided into an n x n grid (so the
/// side faces share the subdivided top boundary), used for ASCII precision
/// loss cases: exporting at 1 decimal collapses interior grid points.
fn precision_cube(n: usize) -> Mesh {
    let s = 1.0f64;
    let mut positions: Vec<Vec3> = Vec::new();
    // Top grid vertices: idx(i, j) = j*(n+1) + i, i along x, j along y, z=1.
    for j in 0..=n {
        for i in 0..=n {
            positions.push(Vec3::new(
                s * i as f64 / n as f64,
                s * j as f64 / n as f64,
                s,
            ));
        }
    }
    let v = |i: usize, j: usize| (j * (n + 1) + i) as u32;
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            tris.push([v(i, j), v(i + 1, j), v(i + 1, j + 1)]);
            tris.push([v(i, j), v(i + 1, j + 1), v(i, j + 1)]);
        }
    }
    // Bottom corners.
    let b00 = positions.len() as u32;
    positions.push(Vec3::new(0.0, 0.0, 0.0));
    let b10 = positions.len() as u32;
    positions.push(Vec3::new(s, 0.0, 0.0));
    let b11 = positions.len() as u32;
    positions.push(Vec3::new(s, s, 0.0));
    let b01 = positions.len() as u32;
    positions.push(Vec3::new(0.0, s, 0.0));
    // Bottom face (-z).
    tris.push([b00, b11, b10]);
    tris.push([b00, b01, b11]);
    // Four sides: fan from a bottom corner over the subdivided top edge.
    let side = |tris: &mut Vec<[u32; 3]>, b0: u32, b1: u32, top: &dyn Fn(usize) -> u32| {
        for i in 0..n {
            tris.push([b0, top(i + 1), top(i)]);
        }
        tris.push([b0, b1, top(n)]);
    };
    side(&mut tris, b00, b10, &|i| v(i, 0)); // front y=0
    side(&mut tris, b10, b11, &|j| v(n, j)); // right x=1
    side(&mut tris, b11, b01, &|k| v(n - k, n)); // back y=1
    side(&mut tris, b01, b00, &|k| v(0, n - k)); // left x=0
    Mesh { positions, tris }
}

fn write_stl_binary(mesh: &Mesh, path: &PathBuf) {
    fs::write(path, fettle_io::stl::write_binary(mesh)).expect("write stl");
}
fn write_stl_ascii_precision(mesh: &Mesh, decimals: usize, path: &PathBuf) {
    fs::write(
        path,
        fettle_io::stl::write_ascii_precision(mesh, decimals).as_bytes(),
    )
    .expect("write ascii stl");
}
fn write_obj(mesh: &Mesh, path: &PathBuf) {
    fs::write(path, fettle_io::obj::write(mesh)).expect("write obj");
}

impl Gen {
    fn new(out: PathBuf) -> Self {
        Self {
            out,
            rng: Rng::new(SEED),
            cases: Vec::new(),
            pairs: Vec::new(),
            sig_counts: BTreeMap::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn add_case(
        &mut self,
        id: &str,
        mesh: &Mesh,
        format: &str,
        source: &str,
        classes: &[&str],
        signature: BTreeMap<String, u32>,
        gt_volume: f64,
        is_control: bool,
        unit_negative: bool,
        notes: &str,
    ) {
        let path_rel = match format {
            "obj" => format!("cases/{id}.obj"),
            _ => format!("cases/{id}.stl"),
        };
        let path = self.out.join(&path_rel);
        match format {
            "obj" => write_obj(mesh, &path),
            "stl_ascii" => {
                fs::write(&path, fettle_io::stl::write_ascii(mesh).as_bytes())
                    .expect("write ascii stl");
            }
            "stl_ascii_trunc" => {
                write_stl_ascii_precision(mesh, 1, &path);
            }
            _ => write_stl_binary(mesh, &path),
        }
        if !is_control {
            for c in classes {
                *self.sig_counts.entry(c.to_string()).or_insert(0) += 1;
            }
        }
        self.cases.push(Case {
            id: id.to_string(),
            path: path_rel,
            format: format.to_string(),
            source: source.to_string(),
            classes: classes.iter().map(|s| s.to_string()).collect(),
            expected_signature: signature,
            ground_truth_volume: gt_volume,
            is_control,
            unit_negative_control: unit_negative,
            notes: notes.to_string(),
        });
    }

    fn next_id(&self, prefix: &str) -> String {
        let n = self
            .cases
            .iter()
            .filter(|c| c.id.starts_with(prefix))
            .count()
            + 1;
        format!("{prefix}_{n:03}")
    }

    fn generate_single_defects(&mut self) {
        // 1. deleted faces (40)
        for i in 0..40 {
            let (mut mesh, source) = if i % 3 == 0 {
                random_source(&mut self.rng, Some(0))
            } else if i % 3 == 1 {
                random_source(&mut self.rng, Some(1))
            } else {
                random_source(&mut self.rng, Some(2))
            };
            let gt = mesh.signed_volume();
            let notes = apply_deleted_faces(&mut mesh, &mut self.rng);
            let id = self.next_id("deleted_faces");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["deleted_faces"],
                sig(&[("boundary_edges_min", 1)]),
                gt,
                false,
                false,
                &notes,
            );
        }
        // 2. duplicate overlapping shell (25)
        for _ in 0..25 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let notes = apply_duplicate_shell(&mut mesh);
            let id = self.next_id("duplicate_shell");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["duplicate_shell"],
                sig(&[("duplicate_faces_min", 1)]),
                gt,
                false,
                false,
                &notes,
            );
        }
        // 3. flipped single face (25)
        for _ in 0..25 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let f = self.rng.range(mesh.tris.len());
            flip_faces(&mut mesh, &[f]);
            let id = self.next_id("flipped_face");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["flipped_face"],
                sig(&[("inconsistent_edges_min", 1)]),
                gt,
                false,
                false,
                &format!("flipped face {f}"),
            );
        }
        // 4. flipped whole shell (25)
        for _ in 0..25 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let n = mesh.tris.len();
            let all: Vec<usize> = (0..n).collect();
            flip_faces(&mut mesh, &all);
            let id = self.next_id("flipped_shell");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["flipped_shell"],
                sig(&[("inverted_shells_min", 1)]),
                gt,
                false,
                false,
                "all faces reversed",
            );
        }
        // 5. self-intersecting shell: two overlapping boxes (25)
        for _ in 0..25 {
            let (mesh, union) = random_scaled_boxes(&mut self.rng);
            let id = self.next_id("self_intersecting");
            let source = "overlapping_boxes";
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                source,
                &["self_intersecting"],
                sig(&[("self_intersections_min", 1)]),
                union,
                false,
                false,
                "two closed boxes overlapping in space",
            );
        }
        // 6. zero-area triangles (20)
        for _ in 0..20 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let notes = apply_zero_area(&mut mesh, &mut self.rng);
            let id = self.next_id("zero_area");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["zero_area"],
                sig(&[("degenerate_triangles_min", 1)]),
                gt,
                false,
                false,
                &notes,
            );
        }
        // 7. non-manifold edge (25)
        for _ in 0..25 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let notes = apply_nonmanifold_edge(&mut mesh, &mut self.rng);
            let id = self.next_id("non_manifold_edge");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["non_manifold_edge"],
                sig(&[("non_manifold_edges_min", 1)]),
                gt,
                false,
                false,
                &notes,
            );
        }
        // 8. bowtie vertex: two boxes touching at one corner (20)
        for _ in 0..20 {
            let sa = [10.0, 12.0, 15.0, 20.0][self.rng.range(4)];
            let sb = [8.0, 10.0, 12.0, 16.0][self.rng.range(4)];
            let sx = [10.0, 12.0, 15.0, 20.0][self.rng.range(4)];
            let sy = [10.0, 12.0, 15.0, 20.0][self.rng.range(4)];
            let sz = [10.0, 12.0, 15.0, 20.0][self.rng.range(4)];
            let a = box_mesh(Vec3::ZERO, Vec3::new(sx, sy, sz));
            let b = box_mesh(Vec3::new(sx, sy, sz), Vec3::new(sa, sb, sa + sb));
            let mut m = Mesh {
                positions: a.positions.clone(),
                tris: a.tris.clone(),
            };
            let base = a.positions.len() as u32;
            m.positions.extend_from_slice(&b.positions);
            for t in &b.tris {
                m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
            }
            let gt = a.signed_volume() + b.signed_volume();
            let id = self.next_id("bowtie_vertex");
            self.add_case(
                &id,
                &m,
                "stl_binary",
                "two_boxes_sharing_corner",
                &["bowtie_vertex"],
                sig(&[("non_manifold_vertices_min", 1)]),
                gt,
                false,
                false,
                "two closed boxes share exactly one vertex",
            );
        }
        // 9. extreme scale (20)
        for i in 0..20 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let base_vol = mesh.signed_volume();
            let (sx, sy, sz, notes) = match i % 3 {
                0 => (1000.0, 1000.0, 1000.0, "scaled 1000x"),
                1 => (0.001, 0.001, 0.001, "scaled 1e-3x"),
                _ => {
                    let ax = [1000.0f64, 0.001][self.rng.range(2)];
                    let az = if ax > 1.0 { 0.001 } else { 1000.0 };
                    (ax, 1.0, az, "anisotropic extreme scale")
                }
            };
            let scale_note = apply_transform(&mut mesh, sx, sy, sz);
            let _ = notes;
            let gt = base_vol * sx * sy * sz;
            let id = self.next_id("extreme_scale");
            let src2 = format!("{source}@{scale_note}");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &src2,
                &["extreme_scale"],
                sig(&[("scale_warning_min", 1)]),
                gt,
                false,
                false,
                &scale_note,
            );
        }
        // 10. wrong winding (20)
        for _ in 0..20 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let notes = apply_wrong_winding(&mut mesh, &mut self.rng);
            let id = self.next_id("wrong_winding");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &["wrong_winding"],
                sig(&[("inconsistent_edges_min", 1)]),
                gt,
                false,
                false,
                &notes,
            );
        }
        // 11. disconnected components (20)
        for _ in 0..20 {
            let k = 2 + self.rng.range(2);
            let mut m = Mesh::new();
            let mut gt = 0.0f64;
            let mut x = 0.0f64;
            let mut labels = Vec::new();
            for _ in 0..k {
                let (part, label) = match self.rng.range(2) {
                    0 => {
                        let s = [8.0, 10.0, 12.0, 15.0][self.rng.range(4)];
                        (box_mesh(Vec3::ZERO, Vec3::splat(s)), format!("box_{s}"))
                    }
                    _ => {
                        let r = [4.0, 5.0, 6.0][self.rng.range(3)];
                        (icosphere(r, 1), format!("icosphere_r{r}"))
                    }
                };
                labels.push(label);
                let base = m.positions.len() as u32;
                let shift = Vec3::new(x, 0.0, 0.0);
                for &p in &part.positions {
                    m.positions.push(p + shift);
                }
                for t in &part.tris {
                    m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
                }
                gt += part.signed_volume();
                x += self.rng.range(20) as f64 + 30.0;
            }
            let id = self.next_id("disconnected_components");
            let source = format!("{}_components", labels.join("+"));
            self.add_case(
                &id,
                &m,
                "stl_binary",
                &source,
                &["disconnected_components"],
                sig(&[("shells_min", 2)]),
                gt,
                false,
                false,
                "separate closed shells with a gap between them",
            );
        }
        // 12. loose vertices (15, OBJ only format that can carry unreferenced vertices)
        for _ in 0..15 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let bbox = mesh.bbox();
            let k = 1 + self.rng.range(5);
            for _ in 0..k {
                let p = bbox.center()
                    + Vec3::new(
                        (self.rng.range(11) as f64 - 5.0) * 0.2,
                        (self.rng.range(11) as f64 - 5.0) * 0.2,
                        (self.rng.range(11) as f64 - 5.0) * 0.2,
                    );
                mesh.positions.push(p);
            }
            let id = self.next_id("loose_vertices");
            self.add_case(
                &id,
                &mesh,
                "obj",
                &source,
                &["loose_vertices"],
                sig(&[("loose_vertices_min", 1)]),
                gt,
                false,
                false,
                &format!("{k} unreferenced vertices in an OBJ file"),
            );
        }
        // 13. ASCII STL precision truncation (15)
        for i in 0..15 {
            let n = [21usize, 25, 29, 33][i % 4];
            let mesh = precision_cube(n);
            let gt = mesh.signed_volume();
            let id = self.next_id("ascii_precision");
            self.add_case(
                &id,
                &mesh,
                "stl_ascii_trunc",
                &format!("precision_cube_n{n}"),
                &["ascii_precision"],
                sig(&[("degenerate_triangles_min", 1)]),
                gt,
                false,
                false,
                "ASCII STL written with 1 decimal place; fine top grid collapses",
            );
        }
        // 14. wrong unit scale negative controls (5)
        for _ in 0..5 {
            let (mut mesh, source) = random_source(&mut self.rng, Some(0));
            let base_vol = mesh.signed_volume();
            apply_transform(&mut mesh, 0.001, 0.001, 0.001);
            let gt = base_vol * 1e-9;
            let id = self.next_id("wrong_unit_scale");
            let src = format!("{source}@metres_like");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &src,
                &["wrong_unit_scale"],
                sig(&[("scale_warning_min", 1)]),
                gt,
                false,
                true,
                "mm-scale model exported in metres: sub-0.05 mm bounding box must be flagged",
            );
        }
        // 15. mixed multi-defect cases (10)
        for i in 0..10 {
            let (mut mesh, source) = random_source(&mut self.rng, None);
            let gt = mesh.signed_volume();
            let (classes, notes): (Vec<&str>, String) = match i % 5 {
                0 => {
                    let n = apply_deleted_faces(&mut mesh, &mut self.rng);
                    let len = mesh.tris.len();
                    let all: Vec<usize> = (0..len).collect();
                    flip_faces(&mut mesh, &all);
                    (
                        vec!["deleted_faces", "flipped_shell"],
                        format!("{n} + whole shell flipped"),
                    )
                }
                1 => {
                    let n = apply_duplicate_shell(&mut mesh);
                    let z = apply_zero_area(&mut mesh, &mut self.rng);
                    (vec!["duplicate_shell", "zero_area"], format!("{n}; {z}"))
                }
                2 => {
                    let f = self.rng.range(mesh.tris.len());
                    flip_faces(&mut mesh, &[f]);
                    let n = apply_nonmanifold_edge(&mut mesh, &mut self.rng);
                    (
                        vec!["flipped_face", "non_manifold_edge"],
                        format!("face {f} flipped; {n}"),
                    )
                }
                3 => {
                    let n = apply_wrong_winding(&mut mesh, &mut self.rng);
                    let z = apply_zero_area(&mut mesh, &mut self.rng);
                    (vec!["wrong_winding", "zero_area"], format!("{n}; {z}"))
                }
                _ => {
                    let n = apply_deleted_faces(&mut mesh, &mut self.rng);
                    let z = apply_zero_area(&mut mesh, &mut self.rng);
                    (vec!["deleted_faces", "zero_area"], format!("{n}; {z}"))
                }
            };
            let mut signature = BTreeMap::new();
            for c in &classes {
                let s = match *c {
                    "deleted_faces" => sig(&[("boundary_edges_min", 1)]),
                    "flipped_shell" => sig(&[("inverted_shells_min", 1)]),
                    "duplicate_shell" => sig(&[("duplicate_faces_min", 1)]),
                    "zero_area" => sig(&[("degenerate_triangles_min", 1)]),
                    "flipped_face" | "wrong_winding" => sig(&[("inconsistent_edges_min", 1)]),
                    "non_manifold_edge" => sig(&[("non_manifold_edges_min", 1)]),
                    _ => BTreeMap::new(),
                };
                signature = merge_sig(&signature, &s);
            }
            let id = self.next_id("mixed");
            self.add_case(
                &id,
                &mesh,
                "stl_binary",
                &source,
                &classes,
                signature,
                gt,
                false,
                false,
                &notes,
            );
        }
    }

    fn generate_controls(&mut self) {
        let add = |g: &mut Gen, mesh: &Mesh, format: &str, source: &str, notes: &str| {
            let gt = mesh.signed_volume();
            let id = g.next_id("control");
            g.add_case(
                &id,
                mesh,
                format,
                source,
                &[],
                BTreeMap::new(),
                gt,
                true,
                false,
                notes,
            );
        };
        for i in 0..10 {
            let s: f64 = [10.0, 12.0, 15.0, 18.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0][i];
            let t: f64 = (s * 0.5).max(2.0);
            let m = box_mesh(Vec3::ZERO, Vec3::new(s, s, t));
            add(
                self,
                &m,
                "stl_binary",
                &format!("box_{s}x{s}x{t}"),
                "clean binary STL box",
            );
        }
        for i in 0..5 {
            let r = [4.0, 5.0, 6.0, 8.0, 10.0][i];
            let h = [8.0, 10.0, 12.0, 15.0, 20.0][i];
            let m = cylinder(r, h, 24);
            add(
                self,
                &m,
                "stl_binary",
                &format!("cylinder_r{r}_h{h}"),
                "clean binary STL cylinder",
            );
        }
        for i in 0..5 {
            let r = [5.0, 8.0, 10.0, 12.0, 15.0][i];
            let sub = if i < 2 { 2 } else { 3 };
            let m = icosphere(r, sub);
            add(
                self,
                &m,
                "stl_binary",
                &format!("icosphere_r{r}_s{sub}"),
                "clean binary STL icosphere",
            );
        }
        for i in 0..4 {
            let m = if i % 2 == 0 {
                box_mesh(Vec3::ZERO, Vec3::new(20.0, 15.0, 10.0))
            } else {
                cylinder(6.0, 12.0, 32)
            };
            add(
                self,
                &m,
                "stl_ascii",
                "ascii_clean",
                "clean full-precision ASCII STL",
            );
        }
        for i in 0..4 {
            let m = if i % 2 == 0 {
                box_mesh(Vec3::ZERO, Vec3::new(18.0, 18.0, 9.0))
            } else {
                cylinder(5.0, 14.0, 20)
            };
            add(self, &m, "obj", "obj_clean", "clean OBJ");
        }
        // Two more controls: mixed shapes, binary STL.
        for i in 0..2 {
            let s = 22.0 + i as f64 * 6.0;
            let m = box_mesh(Vec3::ZERO, Vec3::new(s, s * 0.8, s * 0.4));
            add(
                self,
                &m,
                "stl_binary",
                &format!("box_{s}"),
                "clean binary STL box",
            );
        }
    }

    fn generate_pairs(&mut self) {
        for i in 0..30 {
            // Deterministic box pair with analytic intersection.
            let sa = [10.0, 15.0, 20.0, 25.0][i % 4];
            let sb = [10.0, 12.0, 15.0, 20.0][(i / 4) % 4];
            // Pick offsets with 0 < d < sa and d + sb > sa so the box surfaces
            // genuinely cross and never share a coplanar face.
            let pick = |k: usize, sa: f64, sb: f64| -> f64 {
                let lo = (((sa - sb).max(0.0) + 1.0).ceil()) as usize;
                let hi = (sa - 1.0).floor() as usize;
                let span = hi.saturating_sub(lo) + 1;
                (lo + (k % span.max(1))) as f64
            };
            let dx = pick(i * 3 + 1, sa, sb);
            let dy = pick(i * 5 + 2, sa, sb);
            let dz = pick(i * 7 + 3, sa, sb);
            let mut a = box_mesh(Vec3::ZERO, Vec3::splat(sa));
            let mut b = box_mesh(Vec3::new(dx, dy, dz), Vec3::splat(sb));
            let axis_overlap =
                |a0: f64, a1: f64, b0: f64, b1: f64| (a1.min(b1) - a0.max(b0)).max(0.0);
            let inter = axis_overlap(0.0, sa, dx, dx + sb)
                * axis_overlap(0.0, sa, dy, dy + sb)
                * axis_overlap(0.0, sa, dz, dz + sb);
            let va = sa * sa * sa;
            let vb = sb * sb * sb;
            let merge = va + vb - inter;
            let subtract = va - inter;
            if subtract <= 0.0 {
                // keep the pair valid: skip to a safe config
                continue;
            }
            let mut defects_a: Vec<String> = Vec::new();
            let mut defects_b: Vec<String> = Vec::new();
            // Pre-broken pairs: about two thirds of pairs have defects.
            if i % 3 != 0 {
                let which = i % 7;
                let broken = |mesh: &mut Mesh,
                              defects: &mut Vec<String>,
                              rng: &mut Rng,
                              k: usize| match k % 6 {
                    0 => {
                        let n = apply_deleted_faces(mesh, rng);
                        defects.push(format!("deleted_faces ({n})"));
                    }
                    1 => {
                        let len = mesh.tris.len();
                        let all: Vec<usize> = (0..len).collect();
                        flip_faces(mesh, &all);
                        defects.push("flipped_shell".to_string());
                    }
                    2 => {
                        let f = rng.range(mesh.tris.len());
                        flip_faces(mesh, &[f]);
                        defects.push("flipped_face".to_string());
                    }
                    3 => {
                        let n = apply_duplicate_shell(mesh);
                        defects.push(format!("duplicate_shell ({n})"));
                    }
                    4 => {
                        let n = apply_nonmanifold_edge(mesh, rng);
                        defects.push(format!("non_manifold_edge ({n})"));
                    }
                    _ => {
                        let n = apply_wrong_winding(mesh, rng);
                        defects.push(format!("wrong_winding ({n})"));
                    }
                };
                broken(&mut a, &mut defects_a, &mut self.rng, which);
                if i % 2 == 0 {
                    broken(&mut b, &mut defects_b, &mut self.rng, which + 1);
                }
            }
            let id = format!("pair_{:03}", self.pairs.len() + 1);
            let pa = format!("pairs/{id}_a.stl");
            let pb = format!("pairs/{id}_b.stl");
            write_stl_binary(&a, &self.out.join(&pa));
            write_stl_binary(&b, &self.out.join(&pb));
            self.pairs.push(PairEntry {
                id,
                a: PairSide {
                    path: pa,
                    source: format!("box_{sa}"),
                    defects: defects_a,
                    ground_truth_volume: va,
                },
                b: PairSide {
                    path: pb,
                    source: format!("box_{sb}"),
                    defects: defects_b,
                    ground_truth_volume: vb,
                },
                expected_merge_volume: merge,
                expected_subtract_volume: subtract,
                expected_intersect_volume: inter,
                notes: format!("box A [{sa}]^3, box B [{sb}]^3 at ({dx},{dy},{dz})"),
            });
        }
    }
}

fn main() {
    let mut out = PathBuf::from("corpus/generated");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                if i < args.len() {
                    out = PathBuf::from(&args[i]);
                }
            }
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }
    let cases_dir = out.join("cases");
    let pairs_dir = out.join("pairs");
    let _ = fs::remove_dir_all(&cases_dir);
    let _ = fs::remove_dir_all(&pairs_dir);
    fs::create_dir_all(&cases_dir).expect("create cases dir");
    fs::create_dir_all(&pairs_dir).expect("create pairs dir");

    let mut g = Gen::new(out.clone());
    g.generate_controls();
    g.generate_single_defects();
    g.generate_pairs();

    let manifest = Manifest {
        generator: "fettle-corpusgen".to_string(),
        version: VERSION,
        seed: format!("0x{SEED:016X}"),
        description: "Deterministic Phase 0 synthetic repair corpus + clean controls.".to_string(),
        counts: g.sig_counts.clone(),
        cases: std::mem::take(&mut g.cases),
    };
    let manifest_path = out.join("manifest.json");
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .expect("write manifest");
    let pairs_path = out.join("pairs.json");
    fs::write(
        &pairs_path,
        serde_json::to_string_pretty(&serde_json::json!({
            "generator": "fettle-corpusgen",
            "version": VERSION,
            "seed": format!("0x{SEED:016X}"),
            "pairs": g.pairs,
        }))
        .unwrap(),
    )
    .expect("write pairs");

    let controls = manifest.cases.iter().filter(|c| c.is_control).count();
    let defects = manifest.cases.len() - controls;
    println!(
        "wrote {} cases ({} defect, {} controls) and {} pairs to {}",
        manifest.cases.len(),
        defects,
        controls,
        g.pairs.len(),
        out.display()
    );
    println!("class counts: {:?}", manifest.counts);
}
