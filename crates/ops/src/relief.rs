// SPDX-License-Identifier: MIT
//! Image -> lithophane / relief: a watertight heightfield solid.
//! Back at z = 0; top surface z = min_thickness (light pixels) to
//! max_thickness (dark pixels).

use crate::{OpError, OpResult};
use fettle_geom::{Mesh, Vec3};

pub struct LithophaneParams {
    pub image_path: std::path::PathBuf,
    pub width_mm: f64,
    pub height_mm: f64,
    pub min_thickness_mm: f64,
    pub max_thickness_mm: f64,
    /// Millimetres per sample (default 0.5).
    pub resolution_mm: f64,
    pub invert: bool,
}

pub struct LithophaneOutcome {
    pub mesh: Mesh,
    pub grid_x: usize,
    pub grid_y: usize,
    pub min_thickness_mm: f64,
    pub max_thickness_mm: f64,
}

/// Build the heightfield from luminance samples `(nx, ny)` in row-major order
/// (row 0 = minimum y). Luminance 0 (black) -> max thickness, 255 -> min.
#[allow(clippy::too_many_arguments)]
pub fn heightfield_mesh(
    lum: &[u8],
    nx: usize,
    ny: usize,
    width_mm: f64,
    height_mm: f64,
    t_min: f64,
    t_max: f64,
    invert: bool,
) -> OpResult<Mesh> {
    if nx < 2 || ny < 2 || lum.len() != nx * ny {
        return Err(OpError::new("invalid heightfield dimensions"));
    }
    let top_count = nx * ny;
    let mut positions = Vec::with_capacity(top_count * 2);
    // top vertices z = thickness
    for j in 0..ny {
        let y = if ny == 1 {
            0.0
        } else {
            height_mm * (j as f64) / ((ny - 1) as f64)
        };
        for i in 0..nx {
            let x = if nx == 1 {
                0.0
            } else {
                width_mm * (i as f64) / ((nx - 1) as f64)
            };
            let l = lum[j * nx + i] as f64 / 255.0;
            let mut h = t_max - l * (t_max - t_min);
            if invert {
                h = t_min + l * (t_max - t_min);
            }
            positions.push(Vec3::new(x, y, h));
        }
    }
    // bottom vertices z = 0
    let bottom_offset = top_count as u32;
    for j in 0..ny {
        let y = if ny == 1 {
            0.0
        } else {
            height_mm * (j as f64) / ((ny - 1) as f64)
        };
        for i in 0..nx {
            let x = if nx == 1 {
                0.0
            } else {
                width_mm * (i as f64) / ((nx - 1) as f64)
            };
            positions.push(Vec3::new(x, y, 0.0));
        }
    }
    let ti = |i: usize, j: usize| (j * nx + i) as u32;
    let bi = |i: usize, j: usize| bottom_offset + (j * nx + i) as u32;
    let mut tris = Vec::with_capacity((nx - 1) * (ny - 1) * 4 + (nx + ny) * 4);
    // top surface (+z)
    for j in 0..(ny - 1) {
        for i in 0..(nx - 1) {
            let a = ti(i, j);
            let b = ti(i + 1, j);
            let c = ti(i + 1, j + 1);
            let d = ti(i, j + 1);
            tris.push([a, b, c]);
            tris.push([a, c, d]);
        }
    }
    // bottom surface (-z)
    for j in 0..(ny - 1) {
        for i in 0..(nx - 1) {
            let a = bi(i, j);
            let b = bi(i + 1, j);
            let c = bi(i + 1, j + 1);
            let d = bi(i, j + 1);
            tris.push([a, c, b]);
            tris.push([a, d, c]);
        }
    }
    // side walls (y = 0 side, y = max side, x = 0 side, x = max side)
    for i in 0..(nx - 1) {
        // y = 0 (front): outward -y
        let a = ti(i, 0);
        let b = ti(i + 1, 0);
        let a0 = bi(i, 0);
        let b0 = bi(i + 1, 0);
        tris.push([a0, b0, b]);
        tris.push([a0, b, a]);
        // y = max (back): outward +y
        let a = ti(i, ny - 1);
        let b = ti(i + 1, ny - 1);
        let a0 = bi(i, ny - 1);
        let b0 = bi(i + 1, ny - 1);
        tris.push([a0, a, b]);
        tris.push([a0, b, b0]);
    }
    for j in 0..(ny - 1) {
        // x = 0 (left): outward -x
        let a = ti(0, j);
        let b = ti(0, j + 1);
        let a0 = bi(0, j);
        let b0 = bi(0, j + 1);
        tris.push([a0, a, b]);
        tris.push([a0, b, b0]);
        // x = max (right): outward +x
        let a = ti(nx - 1, j);
        let b = ti(nx - 1, j + 1);
        let a0 = bi(nx - 1, j);
        let b0 = bi(nx - 1, j + 1);
        tris.push([a0, b0, b]);
        tris.push([a0, b, a]);
    }
    let mut mesh = Mesh { positions, tris };
    crate::ensure_positive(&mut mesh);
    Ok(mesh)
}

pub fn lithophane(p: &LithophaneParams) -> OpResult<LithophaneOutcome> {
    if p.width_mm.is_nan() || p.width_mm <= 0.0 || p.height_mm.is_nan() || p.height_mm <= 0.0 {
        return Err(OpError::new("lithophane width and height must be positive"));
    }
    if p.min_thickness_mm.is_nan()
        || p.min_thickness_mm <= 0.0
        || p.max_thickness_mm.is_nan()
        || p.max_thickness_mm <= p.min_thickness_mm
    {
        return Err(OpError::new(
            "lithophane needs 0 < min_thickness < max_thickness",
        ));
    }
    if p.resolution_mm.is_nan() || p.resolution_mm <= 0.0 {
        return Err(OpError::new("lithophane resolution must be positive"));
    }
    let img = image::open(&p.image_path)
        .map_err(|e| OpError::new(format!("cannot decode image: {e}")))?
        .to_luma8();
    let (iw, ih) = img.dimensions();
    if iw == 0 || ih == 0 {
        return Err(OpError::new("image has no pixels"));
    }
    let nx = ((p.width_mm / p.resolution_mm).round() as usize).clamp(2, 2048);
    let ny = ((p.height_mm / p.resolution_mm).round() as usize).clamp(2, 2048);
    if nx * ny > 4_000_000 {
        return Err(OpError::new("lithophane grid is too large"));
    }
    let mut lum = Vec::with_capacity(nx * ny);
    for j in 0..ny {
        let v = if ny == 1 {
            0.0
        } else {
            j as f64 / (ny - 1) as f64
        };
        // image row 0 is top; map y=0 (row 0) to top of image for natural orientation
        let py = ((1.0 - v) * (ih - 1) as f64).round() as u32;
        for i in 0..nx {
            let u = if nx == 1 {
                0.0
            } else {
                i as f64 / (nx - 1) as f64
            };
            let px = (u * (iw - 1) as f64).round() as u32;
            lum.push(img.get_pixel(px, py).0[0]);
        }
    }
    let mesh = heightfield_mesh(
        &lum,
        nx,
        ny,
        p.width_mm,
        p.height_mm,
        p.min_thickness_mm,
        p.max_thickness_mm,
        p.invert,
    )?;
    Ok(LithophaneOutcome {
        mesh,
        grid_x: nx,
        grid_y: ny,
        min_thickness_mm: p.min_thickness_mm,
        max_thickness_mm: p.max_thickness_mm,
    })
}
