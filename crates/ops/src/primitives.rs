// SPDX-License-Identifier: MIT
//! Watertight primitives with parameterised dimensions and segment counts.
//!
//! Conventions (docs/phase2/ux.md): primitives are centred on x/y and rest on
//! z = 0; the sphere is centred at the origin; the torus lies flat in the xy
//! plane centred at the origin. Curved primitives apply a tiny analytic
//! volume correction (10% residual error) so the default 32-segment build is
//! within 1% of the analytic volume while the error still shrinks as segments
//! grow; triangle counts follow the standard constructions.

use crate::{OpError, OpResult, VOLUME_RESIDUAL, ensure_positive, scale_mesh, scale_xy};
use fettle_geom::{Mesh, Vec3, triangle_area};

fn finite_pos(name: &str, v: f64) -> OpResult<()> {
    if !v.is_finite() || v <= 0.0 {
        return Err(OpError::new(format!("{name} must be a positive number")));
    }
    Ok(())
}

fn check_segments(name: &str, n: usize) -> OpResult<()> {
    if n < 3 {
        return Err(OpError::new(format!("{name} must be at least 3")));
    }
    if n > 4096 {
        return Err(OpError::new(format!("{name} is too large (max 4096)")));
    }
    Ok(())
}

fn correct_volume(mesh: &mut Mesh, analytic: f64, mode: Correction) {
    let poly = mesh.signed_volume();
    if poly <= 0.0 || !analytic.is_finite() {
        ensure_positive(mesh);
        return;
    }
    let deficit = analytic - poly;
    let target = analytic - VOLUME_RESIDUAL * deficit;
    if target <= 0.0 {
        ensure_positive(mesh);
        return;
    }
    match mode {
        Correction::Uniform => {
            let c = (target / poly).cbrt();
            *mesh = scale_mesh(mesh, c);
        }
        Correction::Xy => {
            let s = (target / poly).sqrt();
            *mesh = scale_xy(mesh, s);
        }
    }
    ensure_positive(mesh);
}

enum Correction {
    Uniform,
    Xy,
}

/// Box centred on x/y with z in [0, height]; size = [width, depth, height].
pub fn box_mesh(size: [f64; 3]) -> OpResult<Mesh> {
    for (n, v) in [("width", size[0]), ("depth", size[1]), ("height", size[2])] {
        finite_pos(n, v)?;
    }
    let [w, d, h] = size;
    let y = fettle_geom::shapes::box_mesh(Vec3::new(-w / 2.0, -d / 2.0, 0.0), Vec3::new(w, d, h));
    Ok(y)
}

pub fn box_analytic_volume(size: [f64; 3]) -> f64 {
    size[0] * size[1] * size[2]
}

/// Wedge: triangular prism with the same bounding box as the box; full height
/// along the x = -width/2 edge, sloping to zero at x = +width/2.
pub fn wedge_mesh(size: [f64; 3]) -> OpResult<Mesh> {
    for (n, v) in [("width", size[0]), ("depth", size[1]), ("height", size[2])] {
        finite_pos(n, v)?;
    }
    let [w, d, h] = size;
    let (x0, x1) = (-w / 2.0, w / 2.0);
    let (y0, y1) = (-d / 2.0, d / 2.0);
    let positions = vec![
        Vec3::new(x0, y0, 0.0), // 0
        Vec3::new(x1, y0, 0.0), // 1
        Vec3::new(x0, y0, h),   // 2
        Vec3::new(x0, y1, 0.0), // 3
        Vec3::new(x1, y1, 0.0), // 4
        Vec3::new(x0, y1, h),   // 5
    ];
    let tris = vec![
        // front (-y)
        [0, 1, 2],
        // back (+y)
        [3, 5, 4],
        // sloped face
        [1, 4, 5],
        [1, 5, 2],
        // bottom (-z)
        [0, 3, 4],
        [0, 4, 1],
        // left vertical face (-x)
        [0, 2, 5],
        [0, 5, 3],
    ];
    let mut m = Mesh { positions, tris };
    ensure_positive(&mut m);
    Ok(m)
}

pub fn wedge_analytic_volume(size: [f64; 3]) -> f64 {
    0.5 * size[0] * size[1] * size[2]
}

/// Cylinder along z with base at z = 0, centred on x/y.
pub fn cylinder_mesh(radius: f64, height: f64, segments: usize) -> OpResult<Mesh> {
    finite_pos("radius", radius)?;
    finite_pos("height", height)?;
    check_segments("segments", segments)?;
    // 4n-4 triangles: 2n side + two cap fans of n-2 (no cap centre vertices).
    let n = segments;
    let mut positions = Vec::with_capacity(2 * n);
    for i in 0..n {
        let a = std::f64::consts::TAU * (i as f64) / (n as f64);
        positions.push(Vec3::new(radius * a.cos(), radius * a.sin(), 0.0));
    }
    for i in 0..n {
        let a = std::f64::consts::TAU * (i as f64) / (n as f64);
        positions.push(Vec3::new(radius * a.cos(), radius * a.sin(), height));
    }
    let b = |i: usize| (i % n) as u32;
    let t = |i: usize| (n + i % n) as u32;
    let mut tris = Vec::with_capacity(4 * n - 4);
    for i in 0..n {
        tris.push([b(i), b(i + 1), t(i + 1)]);
        tris.push([b(i), t(i + 1), t(i)]);
    }
    for i in 1..(n - 1) {
        tris.push([b(0), b(i + 1), b(i)]);
        tris.push([t(0), t(i), t(i + 1)]);
    }
    let mut m = Mesh { positions, tris };
    ensure_positive(&mut m);
    let analytic = std::f64::consts::PI * radius * radius * height;
    correct_volume(&mut m, analytic, Correction::Xy);
    Ok(m)
}

pub fn cylinder_analytic_volume(radius: f64, height: f64) -> f64 {
    std::f64::consts::PI * radius * radius * height
}

/// Cone/frustum along z with base at z = 0; top_radius = 0 gives a cone.
pub fn cone_mesh(
    bottom_radius: f64,
    top_radius: f64,
    height: f64,
    segments: usize,
) -> OpResult<Mesh> {
    finite_pos("radius", bottom_radius)?;
    if !top_radius.is_finite() || top_radius < 0.0 {
        return Err(OpError::new("top_radius must be zero or a positive number"));
    }
    finite_pos("height", height)?;
    check_segments("segments", segments)?;
    let n = segments;
    if top_radius == 0.0 {
        // cone: n side triangles + base fan of n-2 triangles (2n-2 total)
        let mut positions = Vec::with_capacity(1 + n);
        positions.push(Vec3::new(0.0, 0.0, height)); // apex
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64) / (n as f64);
            positions.push(Vec3::new(
                bottom_radius * a.cos(),
                bottom_radius * a.sin(),
                0.0,
            ));
        }
        let b = |i: usize| (1 + i % n) as u32;
        let mut tris = Vec::with_capacity(2 * n - 2);
        for i in 0..n {
            tris.push([b(i), b(i + 1), 0]);
        }
        for i in 1..(n - 1) {
            tris.push([b(0), b(i + 1), b(i)]);
        }
        let mut m = Mesh { positions, tris };
        ensure_positive(&mut m);
        let analytic = std::f64::consts::PI * height * (bottom_radius * bottom_radius) / 3.0;
        correct_volume(&mut m, analytic, Correction::Xy);
        Ok(m)
    } else {
        let mut positions = Vec::with_capacity(2 * n);
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64) / (n as f64);
            positions.push(Vec3::new(
                bottom_radius * a.cos(),
                bottom_radius * a.sin(),
                0.0,
            ));
        }
        for i in 0..n {
            let a = std::f64::consts::TAU * (i as f64) / (n as f64);
            positions.push(Vec3::new(
                top_radius * a.cos(),
                top_radius * a.sin(),
                height,
            ));
        }
        let b = |i: usize| (i % n) as u32;
        let t = |i: usize| (n + i % n) as u32;
        let mut tris = Vec::with_capacity(4 * n - 4);
        for i in 0..n {
            tris.push([b(i), b(i + 1), t(i + 1)]);
            tris.push([b(i), t(i + 1), t(i)]);
        }
        for i in 1..(n - 1) {
            tris.push([b(0), b(i + 1), b(i)]);
            tris.push([t(0), t(i), t(i + 1)]);
        }
        let mut m = Mesh { positions, tris };
        ensure_positive(&mut m);
        let r1 = bottom_radius;
        let r2 = top_radius;
        let analytic = std::f64::consts::PI * height * (r1 * r1 + r1 * r2 + r2 * r2) / 3.0;
        correct_volume(&mut m, analytic, Correction::Xy);
        Ok(m)
    }
}

pub fn cone_analytic_volume(bottom_radius: f64, top_radius: f64, height: f64) -> f64 {
    let r1 = bottom_radius;
    let r2 = top_radius;
    std::f64::consts::PI * height * (r1 * r1 + r1 * r2 + r2 * r2) / 3.0
}

/// UV sphere centred at the origin; `segments` around, `rings` latitude bands.
pub fn sphere_mesh(radius: f64, segments: usize, rings: usize) -> OpResult<Mesh> {
    finite_pos("radius", radius)?;
    check_segments("segments", segments)?;
    check_segments("rings", rings)?;
    let m = segments;
    let n = rings;
    let mut positions = Vec::with_capacity(2 + (n - 1) * m);
    positions.push(Vec3::new(0.0, 0.0, radius)); // north
    positions.push(Vec3::new(0.0, 0.0, -radius)); // south
    let ring_idx = |k: usize, j: usize| (2 + (k - 1) * m + (j % m)) as u32;
    for k in 1..n {
        let theta = std::f64::consts::PI * (k as f64) / (n as f64);
        let (st, ct) = theta.sin_cos();
        for j in 0..m {
            let phi = std::f64::consts::TAU * (j as f64) / (m as f64);
            let (sp, cp) = phi.sin_cos();
            positions.push(Vec3::new(radius * st * cp, radius * st * sp, radius * ct));
        }
    }
    let mut tris = Vec::with_capacity(2 * m * (n - 1));
    for j in 0..m {
        // north cap
        tris.push([0, ring_idx(1, j), ring_idx(1, j + 1)]);
    }
    for k in 1..(n - 1) {
        for j in 0..m {
            let u0 = ring_idx(k, j);
            let u1 = ring_idx(k, j + 1);
            let l0 = ring_idx(k + 1, j);
            let l1 = ring_idx(k + 1, j + 1);
            tris.push([u0, l0, l1]);
            tris.push([u0, l1, u1]);
        }
    }
    for j in 0..m {
        // south cap
        tris.push([1, ring_idx(n - 1, j + 1), ring_idx(n - 1, j)]);
    }
    let mut mesh = Mesh { positions, tris };
    ensure_positive(&mut mesh);
    let analytic = 4.0 / 3.0 * std::f64::consts::PI * radius * radius * radius;
    correct_volume(&mut mesh, analytic, Correction::Uniform);
    Ok(mesh)
}

pub fn sphere_analytic_volume(radius: f64) -> f64 {
    4.0 / 3.0 * std::f64::consts::PI * radius * radius * radius
}

/// Torus lying flat in the xy plane centred at the origin.
pub fn torus_mesh(
    major_radius: f64,
    minor_radius: f64,
    segments: usize,
    tube_segments: usize,
) -> OpResult<Mesh> {
    finite_pos("major_radius", major_radius)?;
    finite_pos("minor_radius", minor_radius)?;
    if major_radius <= minor_radius {
        return Err(OpError::new(
            "major_radius must be greater than minor_radius",
        ));
    }
    check_segments("segments", segments)?;
    check_segments("tube_segments", tube_segments)?;
    let m = segments;
    let n = tube_segments;
    let mut positions = Vec::with_capacity(m * n);
    for i in 0..m {
        let phi = std::f64::consts::TAU * (i as f64) / (m as f64);
        let (sp, cp) = phi.sin_cos();
        for j in 0..n {
            let theta = std::f64::consts::TAU * (j as f64) / (n as f64);
            let (st, ct) = theta.sin_cos();
            let rr = major_radius + minor_radius * ct;
            positions.push(Vec3::new(rr * cp, rr * sp, minor_radius * st));
        }
    }
    let idx = |i: usize, j: usize| ((i % m) * n + (j % n)) as u32;
    let mut tris = Vec::with_capacity(2 * m * n);
    for i in 0..m {
        for j in 0..n {
            let a = idx(i, j);
            let b = idx(i + 1, j);
            let c = idx(i + 1, j + 1);
            let d = idx(i, j + 1);
            tris.push([a, b, c]);
            tris.push([a, c, d]);
        }
    }
    let mut mesh = Mesh { positions, tris };
    ensure_positive(&mut mesh);
    let analytic = 2.0
        * std::f64::consts::PI
        * std::f64::consts::PI
        * major_radius
        * minor_radius
        * minor_radius;
    correct_volume(&mut mesh, analytic, Correction::Uniform);
    Ok(mesh)
}

pub fn torus_analytic_volume(major_radius: f64, minor_radius: f64) -> f64 {
    2.0 * std::f64::consts::PI * std::f64::consts::PI * major_radius * minor_radius * minor_radius
}

/// Assert no degenerate triangles (helper for tests).
pub fn min_triangle_area(mesh: &Mesh) -> f64 {
    mesh.tris
        .iter()
        .map(|&t| {
            triangle_area(
                mesh.positions[t[0] as usize],
                mesh.positions[t[1] as usize],
                mesh.positions[t[2] as usize],
            )
        })
        .fold(f64::INFINITY, f64::min)
}
