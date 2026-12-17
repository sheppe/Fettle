// SPDX-License-Identifier: MIT
//! Deterministic watertight shape generators used by the corpus generator,
//! benchmark fixtures, and tests.

use crate::hash::FxHashMap;
use crate::mesh::Mesh;
use crate::vec::Vec3;

/// Axis-aligned box from `origin` with side lengths `size`, outward CCW.
pub fn box_mesh(origin: Vec3, size: Vec3) -> Mesh {
    let p = |x: f64, y: f64, z: f64| origin + Vec3::new(x * size.x, y * size.y, z * size.z);
    let positions = vec![
        p(0., 0., 0.),
        p(1., 0., 0.),
        p(1., 1., 0.),
        p(0., 1., 0.),
        p(0., 0., 1.),
        p(1., 0., 1.),
        p(1., 1., 1.),
        p(0., 1., 1.),
    ];
    let tris = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    Mesh { positions, tris }
}

/// Closed cylinder centred on the z axis from z=0 to z=`height`.
pub fn cylinder(radius: f64, height: f64, segments: usize) -> Mesh {
    let n = segments.max(3);
    let mut positions = Vec::with_capacity(2 + 2 * n);
    positions.push(Vec3::new(0.0, 0.0, 0.0)); // 0 bottom centre
    positions.push(Vec3::new(0.0, 0.0, height)); // 1 top centre
    for i in 0..n {
        let a = std::f64::consts::TAU * (i as f64) / (n as f64);
        positions.push(Vec3::new(radius * a.cos(), radius * a.sin(), 0.0));
    }
    for i in 0..n {
        let a = std::f64::consts::TAU * (i as f64) / (n as f64);
        positions.push(Vec3::new(radius * a.cos(), radius * a.sin(), height));
    }
    let b = |i: usize| (2 + i % n) as u32;
    let t = |i: usize| (2 + n + i % n) as u32;
    let mut tris = Vec::with_capacity(4 * n);
    for i in 0..n {
        // bottom cap (-z), top cap (+z)
        tris.push([0, b(i + 1), b(i)]);
        tris.push([1, t(i), t(i + 1)]);
        // side
        tris.push([b(i), b(i + 1), t(i + 1)]);
        tris.push([b(i), t(i + 1), t(i)]);
    }
    Mesh { positions, tris }
}

/// Subdivided icosphere: `subdivisions = 0` is the 20-face icosahedron;
/// triangle count is `20 * 4^subdivisions`.
pub fn icosphere(radius: f64, subdivisions: u32) -> Mesh {
    let t = (1.0 + 5.0f64.sqrt()) / 2.0;
    let raw = [
        (-1.0, t, 0.0),
        (1.0, t, 0.0),
        (-1.0, -t, 0.0),
        (1.0, -t, 0.0),
        (0.0, -1.0, t),
        (0.0, 1.0, t),
        (0.0, -1.0, -t),
        (0.0, 1.0, -t),
        (t, 0.0, -1.0),
        (t, 0.0, 1.0),
        (-t, 0.0, -1.0),
        (-t, 0.0, 1.0),
    ];
    let mut positions: Vec<Vec3> = raw
        .iter()
        .map(|&(x, y, z)| Vec3::new(x, y, z).normalized() * radius)
        .collect();
    let mut tris: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..subdivisions {
        let mut cache: FxHashMap<(u32, u32), u32> = FxHashMap::default();
        let mut next_tris = Vec::with_capacity(tris.len() * 4);
        let mut midpoint = |a: u32, b: u32, positions: &mut Vec<Vec3>| -> u32 {
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(&m) = cache.get(&key) {
                return m;
            }
            let mid = ((positions[a as usize] + positions[b as usize]) * 0.5).normalized() * radius;
            let id = positions.len() as u32;
            positions.push(mid);
            cache.insert(key, id);
            id
        };
        for &[a, b, c] in &tris {
            let ab = midpoint(a, b, &mut positions);
            let bc = midpoint(b, c, &mut positions);
            let ca = midpoint(c, a, &mut positions);
            next_tris.push([a, ab, ca]);
            next_tris.push([b, bc, ab]);
            next_tris.push([c, ca, bc]);
            next_tris.push([ab, bc, ca]);
        }
        tris = next_tris;
    }
    // Ensure outward winding regardless of source table convention.
    let mut m = Mesh { positions, tris };
    if m.signed_volume() < 0.0 {
        for tri in &mut m.tris {
            tri.swap(1, 2);
        }
    }
    m
}

/// Closed axis-aligned cube surface subdivided into an `n x n` grid per face
/// with separate vertices per face (so the raw indexed mesh has open seams
/// until welded; after welding it is a closed watertight solid of
/// `12 * n * n` triangles). Used for reproducible large perf meshes:
/// n = 91 -> 99,372 tris (~100k); n = 289 -> 1,002,252 tris (~1M);
/// n = 645 -> 4,992,300 tris (~5M).
pub fn grid_cube(n: usize, size: f64) -> Mesh {
    let n = n.max(1);
    let s = size;
    let faces: [(Vec3, Vec3, Vec3); 6] = [
        (
            Vec3::new(s, 0.0, 0.0),
            Vec3::new(0.0, s, 0.0),
            Vec3::new(0.0, 0.0, s),
        ), // +x
        (
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, s),
            Vec3::new(0.0, s, 0.0),
        ), // -x
        (
            Vec3::new(0.0, s, 0.0),
            Vec3::new(0.0, 0.0, s),
            Vec3::new(s, 0.0, 0.0),
        ), // +y
        (
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(s, 0.0, 0.0),
            Vec3::new(0.0, 0.0, s),
        ), // -y
        (
            Vec3::new(0.0, 0.0, s),
            Vec3::new(s, 0.0, 0.0),
            Vec3::new(0.0, s, 0.0),
        ), // +z
        (
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, s, 0.0),
            Vec3::new(s, 0.0, 0.0),
        ), // -z
    ];
    let per_face = (n + 1) * (n + 1);
    let mut positions = Vec::with_capacity(6 * per_face);
    let mut tris = Vec::with_capacity(12 * n * n);
    let inv = 1.0 / n as f64;
    for &(o, u, v) in &faces {
        let base = positions.len() as u32;
        for j in 0..=n {
            for i in 0..=n {
                let fu = i as f64 * inv;
                let fv = j as f64 * inv;
                positions.push(o + u * fu + v * fv);
            }
        }
        let idx = |i: usize, j: usize| base + (j * (n + 1) + i) as u32;
        for j in 0..n {
            for i in 0..n {
                let p00 = idx(i, j);
                let p10 = idx(i + 1, j);
                let p11 = idx(i + 1, j + 1);
                let p01 = idx(i, j + 1);
                tris.push([p00, p10, p11]);
                tris.push([p00, p11, p01]);
            }
        }
    }
    Mesh { positions, tris }
}

/// Convert an indexed mesh to an STL-style triangle soup (unshared vertices).
pub fn to_soup(mesh: &Mesh) -> Mesh {
    let mut positions = Vec::with_capacity(mesh.tris.len() * 3);
    let mut tris = Vec::with_capacity(mesh.tris.len());
    for t in &mesh.tris {
        let b = positions.len() as u32;
        positions.push(mesh.positions[t[0] as usize]);
        positions.push(mesh.positions[t[1] as usize]);
        positions.push(mesh.positions[t[2] as usize]);
        tris.push([b, b + 1, b + 2]);
    }
    Mesh { positions, tris }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_is_closed_and_positive() {
        let m = box_mesh(Vec3::ZERO, Vec3::new(2.0, 3.0, 4.0));
        assert!(crate::is_watertight(&m));
        assert!((m.signed_volume() - 24.0).abs() < 1e-9);
    }

    #[test]
    fn cylinder_is_closed_and_positive() {
        let m = cylinder(5.0, 10.0, 24);
        assert!(crate::is_watertight(&m));
        assert!(m.signed_volume() > 0.0);
        assert_eq!(crate::count_nonmanifold_vertices(&m), 0);
    }

    #[test]
    fn grid_cube_is_watertight_after_weld() {
        let m = grid_cube(4, 10.0);
        assert_eq!(m.tris.len(), 12 * 16);
        let (w, _) = crate::weld_exact(&m);
        assert!(crate::is_watertight(&w));
        assert_eq!(crate::count_nonmanifold_vertices(&w), 0);
        assert!((w.signed_volume() - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn icosphere_is_closed_and_positive() {
        for sub in 0..=3 {
            let m = icosphere(10.0, sub);
            assert!(crate::is_watertight(&m), "sub {sub}");
            assert_eq!(m.tris.len(), 20 * 4usize.pow(sub));
            let v = m.signed_volume();
            // converges to 4/3 pi r^3 from below
            let sph = 4.0 / 3.0 * std::f64::consts::PI * 1000.0;
            assert!(v > 0.5 * sph && v <= sph + 1e-6, "sub {sub}: {v} vs {sph}");
            assert_eq!(crate::count_nonmanifold_vertices(&m), 0);
        }
    }
}
