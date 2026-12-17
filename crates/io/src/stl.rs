// SPDX-License-Identifier: MIT
//! STL binary and ASCII readers/writers. Topology is triangle soup: every
//! triangle carries its own three vertex positions; repair welds them.

use crate::IoError;
use fettle_geom::{Mesh, Vec3};
use std::borrow::Cow;
use std::fmt::Write as _;

#[inline]
fn f32_to_f64(v: f32) -> f64 {
    v as f64
}

fn read_binary_with_progress(
    bytes: &[u8],
    progress: &mut dyn FnMut(usize, usize),
) -> Result<(Mesh, Vec<String>), IoError> {
    if bytes.len() < 84 {
        return Err(IoError::Parse(format!(
            "STL binary too short: {} bytes (need at least 84)",
            bytes.len()
        )));
    }
    let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
    let expected = count
        .checked_mul(50)
        .and_then(|n| n.checked_add(84))
        .ok_or_else(|| IoError::Parse("STL triangle count overflow".into()))?;
    if bytes.len() < expected {
        return Err(IoError::Parse(format!(
            "STL binary truncated: header says {count} triangles ({expected} bytes), file is {} bytes",
            bytes.len()
        )));
    }
    let mut positions = Vec::with_capacity(count * 3);
    let mut tris = Vec::with_capacity(count);
    let mut off = 84;
    for fi in 0..count {
        if fi % 4096 == 0 {
            progress(fi, count);
        }
        // 12 bytes normal, then 3 vertices * 12 bytes, then 2 bytes attribute
        off += 12;
        for _ in 0..3 {
            let v = |o: usize| -> f32 {
                f32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]])
            };
            let p = Vec3::new(
                f32_to_f64(v(off)),
                f32_to_f64(v(off + 4)),
                f32_to_f64(v(off + 8)),
            );
            if !p.is_finite() {
                return Err(IoError::Parse(format!(
                    "STL binary triangle {fi} has a non-finite vertex"
                )));
            }
            positions.push(p);
            off += 12;
        }
        off += 2;
        let base = (fi * 3) as u32;
        tris.push([base, base + 1, base + 2]);
    }
    progress(count, count);
    let mut warnings = Vec::new();
    if bytes.len() > expected {
        warnings.push(format!(
            "binary STL has {} trailing byte(s) after {count} triangles; trailing data ignored",
            bytes.len() - expected
        ));
    }
    Ok((Mesh { positions, tris }, warnings))
}

fn read_ascii(bytes: &[u8]) -> Result<Mesh, IoError> {
    let text: Cow<'_, str> = match std::str::from_utf8(bytes) {
        Ok(s) => Cow::Borrowed(s),
        Err(_) => Cow::Owned(String::from_utf8_lossy(bytes).into_owned()),
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut positions: Vec<Vec3> = Vec::new();
    for (ln, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut it = line.split_whitespace();
        let Some(first) = it.next() else { continue };
        if first.eq_ignore_ascii_case("vertex") {
            let mut vals = [0.0f64; 3];
            for slot in vals.iter_mut() {
                let tok = it.next().ok_or_else(|| {
                    IoError::Parse(format!(
                        "ASCII STL line {}: vertex needs 3 coordinates",
                        ln + 1
                    ))
                })?;
                *slot = tok.parse::<f64>().map_err(|_| {
                    IoError::Parse(format!(
                        "ASCII STL line {}: invalid coordinate '{tok}'",
                        ln + 1
                    ))
                })?;
                if !slot.is_finite() {
                    return Err(IoError::Parse(format!(
                        "ASCII STL line {}: non-finite vertex",
                        ln + 1
                    )));
                }
            }
            positions.push(Vec3::new(vals[0], vals[1], vals[2]));
        }
    }
    if !positions.len().is_multiple_of(3) {
        return Err(IoError::Parse(format!(
            "ASCII STL has {} vertices, not a multiple of 3",
            positions.len()
        )));
    }
    let n = positions.len() / 3;
    let tris = (0..n)
        .map(|i| [(i * 3) as u32, (i * 3 + 1) as u32, (i * 3 + 2) as u32])
        .collect();
    Ok(Mesh { positions, tris })
}

/// Auto-detect binary vs ASCII STL and parse; returns non-fatal warnings too
/// (e.g. trailing bytes after the declared binary triangle count).
pub fn read_ex(bytes: &[u8]) -> Result<(Mesh, Vec<String>), IoError> {
    read_ex_with_progress(bytes, &mut |_, _| {})
}

/// Like `read_ex` but reports coarse progress as `(done, total)` triangles.
/// Binary STL knows its exact total from the header (callbacks every 4096
/// triangles plus completion); ASCII STL reports `(0, 0)` before parsing and
/// `(1, 1)` when finished because its total is not known up front.
pub fn read_ex_with_progress(
    bytes: &[u8],
    progress: &mut dyn FnMut(usize, usize),
) -> Result<(Mesh, Vec<String>), IoError> {
    if bytes.len() >= 84 {
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if let Some(expected) = count.checked_mul(50).and_then(|n| n.checked_add(84))
            && expected == bytes.len()
        {
            return read_binary_with_progress(bytes, progress);
        }
    }
    let head_len = bytes.len().min(1024);
    let head = String::from_utf8_lossy(&bytes[..head_len]).to_ascii_lowercase();
    if head.trim_start().starts_with("solid") && head.contains("facet") {
        progress(0, 0);
        return read_ascii(bytes).map(|m| {
            progress(1, 1);
            (m, Vec::new())
        });
    }
    if bytes.len() >= 84 {
        return read_binary_with_progress(bytes, progress);
    }
    Err(IoError::Parse(
        "unrecognized STL: not valid ASCII ('solid' + 'facet') and shorter than a binary header"
            .into(),
    ))
}

/// Auto-detect binary vs ASCII STL and parse (drops non-fatal warnings).
pub fn read(bytes: &[u8]) -> Result<Mesh, IoError> {
    read_ex(bytes).map(|(m, _)| m)
}

#[inline]
fn triangle_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    (b - a).cross(c - a).normalized()
}

/// Write binary STL (f32 positions, computed facet normals).
pub fn write_binary(mesh: &Mesh) -> Vec<u8> {
    let n = mesh.tris.len() as u32;
    let mut out = Vec::with_capacity(84 + 50 * mesh.tris.len());
    let mut header = [0u8; 80];
    let text = b"Fettle binary STL - millimetres";
    header[..text.len()].copy_from_slice(text);
    out.extend_from_slice(&header);
    out.extend_from_slice(&n.to_le_bytes());
    for t in &mesh.tris {
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        let nrm = triangle_normal(a, b, c);
        for v in [nrm.x, nrm.y, nrm.z] {
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
        for p in [a, b, c] {
            for v in [p.x, p.y, p.z] {
                out.extend_from_slice(&(v as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out
}

fn write_ascii_inner(mesh: &Mesh, precision: Option<usize>) -> String {
    let mut s = String::new();
    s.push_str("solid fettle\n");
    let fmt_num = |v: f64| -> String {
        match precision {
            Some(d) => format!("{v:.d$}"),
            None => format!("{v:.9}"),
        }
    };
    for t in &mesh.tris {
        let (Some(&a), Some(&b), Some(&c)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        let n = triangle_normal(a, b, c);
        let _ = writeln!(
            s,
            "  facet normal {} {} {}",
            fmt_num(n.x),
            fmt_num(n.y),
            fmt_num(n.z)
        );
        s.push_str("    outer loop\n");
        for p in [a, b, c] {
            let _ = writeln!(
                s,
                "      vertex {} {} {}",
                fmt_num(p.x),
                fmt_num(p.y),
                fmt_num(p.z)
            );
        }
        s.push_str("    endloop\n  endfacet\n");
    }
    s.push_str("endsolid fettle\n");
    s
}

/// Write ASCII STL with 9 decimal places.
pub fn write_ascii(mesh: &Mesh) -> String {
    write_ascii_inner(mesh, None)
}

/// Write ASCII STL with a caller-chosen number of decimal places (used to
/// generate precision-loss corpus cases and for legacy exporters that round).
pub fn write_ascii_precision(mesh: &Mesh, decimals: usize) -> String {
    write_ascii_inner(mesh, Some(decimals))
}
