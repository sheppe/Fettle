// SPDX-License-Identifier: MIT
//! Wavefront OBJ reader/writer (vertices + faces; texture/normal/material
//! records are ignored). Polygons are triangulated as fans.

use crate::IoError;
use fettle_geom::{Mesh, Vec3};
use std::fmt::Write as _;

pub fn read(bytes: &[u8]) -> Result<Mesh, IoError> {
    let text = String::from_utf8_lossy(bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut positions: Vec<Vec3> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();

    for (ln, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut it = line.split_whitespace();
        let Some(kw) = it.next() else { continue };
        match kw {
            "v" => {
                let mut vals = [0.0f64; 3];
                for slot in vals.iter_mut() {
                    let tok = it.next().ok_or_else(|| {
                        IoError::Parse(format!("OBJ line {}: vertex needs 3 coordinates", ln + 1))
                    })?;
                    *slot = tok.parse::<f64>().map_err(|_| {
                        IoError::Parse(format!("OBJ line {}: bad coordinate '{tok}'", ln + 1))
                    })?;
                    if !slot.is_finite() {
                        return Err(IoError::Parse(format!(
                            "OBJ line {}: non-finite vertex",
                            ln + 1
                        )));
                    }
                }
                positions.push(Vec3::new(vals[0], vals[1], vals[2]));
            }
            "f" => {
                let mut face: Vec<u32> = Vec::new();
                for tok in it {
                    let first = tok.split('/').next().unwrap_or("");
                    let idx: i64 = first.parse().map_err(|_| {
                        IoError::Parse(format!("OBJ line {}: bad face index '{tok}'", ln + 1))
                    })?;
                    let resolved = if idx > 0 {
                        idx - 1
                    } else if idx < 0 {
                        positions.len() as i64 + idx
                    } else {
                        return Err(IoError::Parse(format!(
                            "OBJ line {}: face index 0 is invalid",
                            ln + 1
                        )));
                    };
                    if resolved < 0 || resolved >= positions.len() as i64 {
                        return Err(IoError::Parse(format!(
                            "OBJ line {}: face index {idx} out of range ({} vertices)",
                            ln + 1,
                            positions.len()
                        )));
                    }
                    face.push(resolved as u32);
                }
                if face.len() < 3 {
                    return Err(IoError::Parse(format!(
                        "OBJ line {}: face needs at least 3 vertices",
                        ln + 1
                    )));
                }
                for k in 1..face.len() - 1 {
                    tris.push([face[0], face[k], face[k + 1]]);
                }
            }
            _ => {}
        }
    }
    // Duplicate vertex positions are common in OBJ; exact welding is repair's
    // job, so keep indices as read.
    Ok(Mesh { positions, tris })
}

pub fn write(mesh: &Mesh) -> String {
    let mut s = String::with_capacity(mesh.positions.len() * 32 + mesh.tris.len() * 16);
    s.push_str("# Fettle OBJ export (millimetres)\n");
    for p in &mesh.positions {
        let _ = writeln!(s, "v {:.9} {:.9} {:.9}", p.x, p.y, p.z);
    }
    for t in &mesh.tris {
        let _ = writeln!(s, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1);
    }
    s
}
