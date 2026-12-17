// SPDX-License-Identifier: MIT
//! PLY reader/writer: ascii, binary little-endian and binary big-endian.
//! Supports vertex x/y/z, optional RGB colours, and polygonal faces
//! (triangulated as fans). Other properties/elements are parsed and ignored.

use crate::IoError;
use fettle_geom::{Mesh, Vec3};

pub const MAX_VERTICES: usize = 3_000_000;
pub const MAX_FACES: usize = 6_000_000;
const MAX_HEADER_BYTES: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlyFormat {
    Ascii,
    BinaryLe,
    BinaryBe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScalarType {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}

impl ScalarType {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "char" | "int8" => Self::I8,
            "uchar" | "uint8" => Self::U8,
            "short" | "int16" => Self::I16,
            "ushort" | "uint16" => Self::U16,
            "int" | "int32" => Self::I32,
            "uint" | "uint32" => Self::U32,
            "float" | "float32" => Self::F32,
            "double" | "float64" => Self::F64,
            _ => return None,
        })
    }
    fn size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::F64 => 8,
        }
    }
    fn read_bin(self, data: &[u8], pos: &mut usize, le: bool) -> Result<f64, IoError> {
        let n = self.size();
        if *pos + n > data.len() {
            return Err(IoError::Parse("PLY binary data truncated".into()));
        }
        let b = &data[*pos..*pos + n];
        *pos += n;
        Ok(match self {
            Self::I8 => b[0] as i8 as f64,
            Self::U8 => b[0] as f64,
            Self::I16 => {
                let a = [b[0], b[1]];
                (if le {
                    i16::from_le_bytes(a)
                } else {
                    i16::from_be_bytes(a)
                }) as f64
            }
            Self::U16 => {
                let a = [b[0], b[1]];
                (if le {
                    u16::from_le_bytes(a)
                } else {
                    u16::from_be_bytes(a)
                }) as f64
            }
            Self::I32 => {
                let a = [b[0], b[1], b[2], b[3]];
                (if le {
                    i32::from_le_bytes(a)
                } else {
                    i32::from_be_bytes(a)
                }) as f64
            }
            Self::U32 => {
                let a = [b[0], b[1], b[2], b[3]];
                (if le {
                    u32::from_le_bytes(a)
                } else {
                    u32::from_be_bytes(a)
                }) as f64
            }
            Self::F32 => {
                let a = [b[0], b[1], b[2], b[3]];
                (if le {
                    f32::from_le_bytes(a)
                } else {
                    f32::from_be_bytes(a)
                }) as f64
            }
            Self::F64 => {
                let a = [b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]];
                if le {
                    f64::from_le_bytes(a)
                } else {
                    f64::from_be_bytes(a)
                }
            }
        })
    }
    fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }
}

#[derive(Clone)]
enum PropKind {
    Scalar(ScalarType),
    List(ScalarType, ScalarType),
}

#[derive(Clone)]
struct Prop {
    name: String,
    kind: PropKind,
}

#[derive(Clone)]
struct Element {
    name: String,
    count: usize,
    props: Vec<Prop>,
}

struct Header {
    format: PlyFormat,
    elements: Vec<Element>,
    body_start: usize,
}

fn parse_header(data: &[u8]) -> Result<Header, IoError> {
    let limit = data.len().min(MAX_HEADER_BYTES);
    // Scan header lines as bytes; the body after end_header may be binary.
    let mut lines: Vec<String> = Vec::new();
    let mut offset = 0usize;
    let mut found_end = false;
    while offset < limit {
        let end = data[offset..limit]
            .iter()
            .position(|&b| b == b'\n')
            .map(|p| offset + p + 1)
            .unwrap_or(limit);
        let raw = &data[offset..end];
        let line = std::str::from_utf8(raw)
            .map_err(|_| IoError::Parse("PLY header is not valid UTF-8".into()))?
            .trim_end_matches(['\r', '\n'])
            .to_string();
        lines.push(line.clone());
        offset = end;
        if line.trim() == "end_header" {
            found_end = true;
            break;
        }
        if lines.len() > 10_000 {
            return Err(IoError::Parse("PLY header too long".into()));
        }
    }
    if !found_end {
        return Err(IoError::Parse(
            "PLY header missing end_header (truncated or not a PLY file)".into(),
        ));
    }
    let mut fmt: Option<PlyFormat> = None;
    let mut elements: Vec<Element> = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if i == 0 {
            if t != "ply" {
                return Err(IoError::Parse("PLY file does not start with 'ply'".into()));
            }
            continue;
        }
        let parts: Vec<&str> = t.split_whitespace().collect();
        match parts[0] {
            "format" => {
                if parts.len() < 3 {
                    return Err(IoError::Parse("PLY malformed format line".into()));
                }
                fmt = Some(match parts[1] {
                    "ascii" => PlyFormat::Ascii,
                    "binary_little_endian" => PlyFormat::BinaryLe,
                    "binary_big_endian" => PlyFormat::BinaryBe,
                    other => {
                        return Err(IoError::Parse(format!("PLY unsupported format '{other}'")));
                    }
                });
                if parts[2] != "1.0" {
                    return Err(IoError::Parse(format!(
                        "PLY unsupported version '{}'",
                        parts[2]
                    )));
                }
            }
            "comment" | "obj_info" => {}
            "element" => {
                if parts.len() != 3 {
                    return Err(IoError::Parse("PLY malformed element line".into()));
                }
                let count: usize = parts[2]
                    .parse()
                    .map_err(|_| IoError::Parse(format!("PLY bad element count '{}'", parts[2])))?;
                if count > MAX_FACES {
                    return Err(IoError::Parse(format!(
                        "PLY element '{}' count {count} exceeds limit {MAX_FACES}",
                        parts[1]
                    )));
                }
                elements.push(Element {
                    name: parts[1].to_string(),
                    count,
                    props: Vec::new(),
                });
            }
            "property" => {
                let el = elements
                    .last_mut()
                    .ok_or_else(|| IoError::Parse("PLY property before element".into()))?;
                if parts.len() >= 5 && parts[1] == "list" {
                    let ct = ScalarType::parse(parts[2]).ok_or_else(|| {
                        IoError::Parse(format!("PLY unknown list count type '{}'", parts[2]))
                    })?;
                    let it = ScalarType::parse(parts[3]).ok_or_else(|| {
                        IoError::Parse(format!("PLY unknown list item type '{}'", parts[3]))
                    })?;
                    el.props.push(Prop {
                        name: parts[4].to_string(),
                        kind: PropKind::List(ct, it),
                    });
                } else if parts.len() >= 3 {
                    let ty = ScalarType::parse(parts[1]).ok_or_else(|| {
                        IoError::Parse(format!("PLY unknown property type '{}'", parts[1]))
                    })?;
                    el.props.push(Prop {
                        name: parts[2].to_string(),
                        kind: PropKind::Scalar(ty),
                    });
                } else {
                    return Err(IoError::Parse("PLY malformed property line".into()));
                }
            }
            "end_header" => break,
            _ => {}
        }
    }
    let format = fmt.ok_or_else(|| IoError::Parse("PLY header missing format line".into()))?;
    Ok(Header {
        format,
        elements,
        body_start: offset,
    })
}

struct AsciiTokens<'a> {
    it: std::str::SplitAsciiWhitespace<'a>,
}

impl<'a> AsciiTokens<'a> {
    fn next_f64(&mut self) -> Result<f64, IoError> {
        let tok = self
            .it
            .next()
            .ok_or_else(|| IoError::Parse("PLY ascii data truncated".into()))?;
        tok.parse::<f64>()
            .map_err(|_| IoError::Parse(format!("PLY invalid ascii number '{tok}'")))
    }
}

fn color_from(vals: [f64; 3], float: bool) -> [u8; 4] {
    let conv = |v: f64| -> u8 {
        if float && (0.0..=1.0).contains(&v) {
            (v * 255.0).round().clamp(0.0, 255.0) as u8
        } else {
            v.round().clamp(0.0, 255.0) as u8
        }
    };
    [conv(vals[0]), conv(vals[1]), conv(vals[2]), 255]
}

pub type PlyRead = (Mesh, Option<Vec<[u8; 4]>>, Vec<String>);

pub fn read_ex(data: &[u8]) -> Result<PlyRead, IoError> {
    let header = parse_header(data)?;
    let warnings = Vec::new();
    let mut positions: Vec<Vec3> = Vec::new();
    let mut colors: Vec<[u8; 4]> = Vec::new();
    let mut has_color = false;
    let mut tris: Vec<[u32; 3]> = Vec::new();

    let mut bin_pos = header.body_start;
    let ascii_text = if header.format == PlyFormat::Ascii {
        let body = &data[header.body_start..];
        Some(
            std::str::from_utf8(body)
                .map_err(|_| IoError::Parse("PLY ascii body is not valid UTF-8".into()))?,
        )
    } else {
        None
    };
    let mut ascii = ascii_text.map(|t| AsciiTokens {
        it: t.split_ascii_whitespace(),
    });

    for el in &header.elements {
        let is_vertex = el.name == "vertex";
        let is_face = el.name == "face" || el.name == "faces";
        if is_vertex && el.count > MAX_VERTICES {
            return Err(IoError::Parse(format!(
                "PLY vertex count {} exceeds limit {MAX_VERTICES}",
                el.count
            )));
        }
        if is_vertex {
            positions.reserve(el.count.min(1_000_000));
            let mut x_i = None;
            let mut y_i = None;
            let mut z_i = None;
            let mut r_i = None;
            let mut g_i = None;
            let mut b_i = None;
            for (pi, p) in el.props.iter().enumerate() {
                match p.name.as_str() {
                    "x" => x_i = Some(pi),
                    "y" => y_i = Some(pi),
                    "z" => z_i = Some(pi),
                    "red" | "r" => r_i = Some(pi),
                    "green" | "g" => g_i = Some(pi),
                    "blue" | "b" => b_i = Some(pi),
                    _ => {}
                }
            }
            let (xi, yi, zi) = (
                x_i.ok_or_else(|| IoError::Parse("PLY vertex element missing x".into()))?,
                y_i.ok_or_else(|| IoError::Parse("PLY vertex element missing y".into()))?,
                z_i.ok_or_else(|| IoError::Parse("PLY vertex element missing z".into()))?,
            );
            let color_idx = match (r_i, g_i, b_i) {
                (Some(r), Some(g), Some(b)) => Some((r, g, b)),
                _ => None,
            };
            let color_float = color_idx
                .map(|(r, _, _)| match el.props[r].kind {
                    PropKind::Scalar(t) => t.is_float(),
                    _ => false,
                })
                .unwrap_or(false);
            if color_idx.is_some() {
                has_color = true;
            }
            for _ in 0..el.count {
                let mut vals = vec![0.0f64; el.props.len()];
                for (pi, p) in el.props.iter().enumerate() {
                    match p.kind {
                        PropKind::Scalar(ty) => {
                            vals[pi] = match (&mut ascii, header.format) {
                                (Some(tok), PlyFormat::Ascii) => tok.next_f64()?,
                                (_, _) => ty.read_bin(
                                    data,
                                    &mut bin_pos,
                                    header.format == PlyFormat::BinaryLe,
                                )?,
                            };
                        }
                        PropKind::List(ct, it) => {
                            let cnt =
                                read_count(&mut ascii, data, &mut bin_pos, header.format, ct)?;
                            if cnt > 1_000_000 {
                                return Err(IoError::Parse("PLY list property too long".into()));
                            }
                            for _ in 0..cnt {
                                match (&mut ascii, header.format) {
                                    (Some(tok), PlyFormat::Ascii) => {
                                        tok.next_f64()?;
                                    }
                                    _ => {
                                        it.read_bin(
                                            data,
                                            &mut bin_pos,
                                            header.format == PlyFormat::BinaryLe,
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                }
                let a = vals[xi];
                let b = vals[yi];
                let c = vals[zi];
                if !a.is_finite() || !b.is_finite() || !c.is_finite() {
                    return Err(IoError::Parse(
                        "PLY vertex has non-finite coordinate".into(),
                    ));
                }
                positions.push(Vec3::new(a, b, c));
                if let Some((ri, gi, bi)) = color_idx {
                    colors.push(color_from([vals[ri], vals[gi], vals[bi]], color_float));
                }
            }
        } else {
            // Non-vertex element: if it is face-like, extract the first list property.
            let list_idx = el
                .props
                .iter()
                .position(|p| matches!(p.kind, PropKind::List(_, _)));
            for _ in 0..el.count {
                for (pi, p) in el.props.iter().enumerate() {
                    match p.kind {
                        PropKind::Scalar(ty) => match (&mut ascii, header.format) {
                            (Some(tok), PlyFormat::Ascii) => {
                                tok.next_f64()?;
                            }
                            _ => {
                                ty.read_bin(
                                    data,
                                    &mut bin_pos,
                                    header.format == PlyFormat::BinaryLe,
                                )?;
                            }
                        },
                        PropKind::List(ct, it) => {
                            let cnt =
                                read_count(&mut ascii, data, &mut bin_pos, header.format, ct)?;
                            if cnt > 100_000 {
                                return Err(IoError::Parse(
                                    "PLY face with too many vertices".into(),
                                ));
                            }
                            let mut idx = Vec::new();
                            if is_face && Some(pi) == list_idx {
                                idx.reserve(cnt);
                            }
                            for k in 0..cnt {
                                let v = match (&mut ascii, header.format) {
                                    (Some(tok), PlyFormat::Ascii) => tok.next_f64()?,
                                    _ => it.read_bin(
                                        data,
                                        &mut bin_pos,
                                        header.format == PlyFormat::BinaryLe,
                                    )?,
                                };
                                if is_face && Some(pi) == list_idx {
                                    if !v.is_finite() || v < 0.0 {
                                        return Err(IoError::Parse(
                                            "PLY face has invalid vertex index".into(),
                                        ));
                                    }
                                    idx.push(v as u32);
                                }
                                let _ = k;
                            }
                            if is_face && Some(pi) == list_idx {
                                if idx.len() < 3 {
                                    return Err(IoError::Parse(
                                        "PLY face with fewer than 3 vertices".into(),
                                    ));
                                }
                                for &vi in &idx {
                                    if vi as usize >= positions.len() {
                                        return Err(IoError::Parse(format!(
                                            "PLY face index {vi} out of range ({} vertices)",
                                            positions.len()
                                        )));
                                    }
                                }
                                if tris.len() + idx.len() - 2 > MAX_FACES {
                                    return Err(IoError::Parse(
                                        "PLY triangle count exceeds limit".into(),
                                    ));
                                }
                                for k in 1..idx.len() - 1 {
                                    tris.push([idx[0], idx[k], idx[k + 1]]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if positions.is_empty() {
        return Err(IoError::Parse("PLY file contains no vertices".into()));
    }
    let colors_opt = if has_color && colors.len() == positions.len() {
        Some(colors)
    } else {
        None
    };
    Ok((Mesh { positions, tris }, colors_opt, warnings))
}

fn read_count(
    ascii: &mut Option<AsciiTokens<'_>>,
    _data: &[u8],
    bin_pos: &mut usize,
    format: PlyFormat,
    ct: ScalarType,
) -> Result<usize, IoError> {
    match (ascii, format) {
        (Some(tok), PlyFormat::Ascii) => {
            let v = tok.next_f64()?;
            if !v.is_finite() || v < 0.0 || v > 1e9 {
                return Err(IoError::Parse("PLY invalid list count".into()));
            }
            Ok(v as usize)
        }
        _ => {
            let v = ct.read_bin(_data, bin_pos, format == PlyFormat::BinaryLe)?;
            if !v.is_finite() || v < 0.0 || v > 1e9 {
                return Err(IoError::Parse("PLY invalid list count".into()));
            }
            Ok(v as usize)
        }
    }
}

pub fn read(data: &[u8]) -> Result<Mesh, IoError> {
    read_ex(data).map(|(m, _, _)| m)
}

fn header_prefix(format_name: &str) -> String {
    let mut s = String::new();
    s.push_str("ply\n");
    s.push_str(&format!("format {format_name} 1.0\n"));
    s.push_str("comment Fettle PLY export (millimetres)\n");
    s.push_str("element vertex ");
    s
}

pub fn write_ascii(mesh: &Mesh, colors: Option<&[[u8; 4]]>) -> String {
    let use_c = colors.is_some_and(|c| c.len() == mesh.positions.len());
    let mut s = header_prefix("ascii");
    s.push_str(&format!("{}\n", mesh.positions.len()));
    s.push_str("property double x\nproperty double y\nproperty double z\n");
    if use_c {
        s.push_str("property uchar red\nproperty uchar green\nproperty uchar blue\n");
    }
    s.push_str(&format!("element face {}\n", mesh.tris.len()));
    s.push_str("property list uchar int vertex_indices\nend_header\n");
    for (i, p) in mesh.positions.iter().enumerate() {
        if use_c {
            let c = colors.unwrap()[i];
            s.push_str(&format!(
                "{:.9} {:.9} {:.9} {} {} {}\n",
                p.x, p.y, p.z, c[0], c[1], c[2]
            ));
        } else {
            s.push_str(&format!("{:.9} {:.9} {:.9}\n", p.x, p.y, p.z));
        }
    }
    for t in &mesh.tris {
        s.push_str(&format!("3 {} {} {}\n", t[0], t[1], t[2]));
    }
    s
}

pub fn write_binary(mesh: &Mesh, colors: Option<&[[u8; 4]]>, big_endian: bool) -> Vec<u8> {
    let use_c = colors.is_some_and(|c| c.len() == mesh.positions.len());
    let fmt = if big_endian {
        "binary_big_endian"
    } else {
        "binary_little_endian"
    };
    let mut head = header_prefix(fmt);
    head.push_str(&format!("{}\n", mesh.positions.len()));
    head.push_str("property double x\nproperty double y\nproperty double z\n");
    if use_c {
        head.push_str("property uchar red\nproperty uchar green\nproperty uchar blue\n");
    }
    head.push_str(&format!("element face {}\n", mesh.tris.len()));
    head.push_str("property list uchar int vertex_indices\nend_header\n");
    let mut out = head.into_bytes();
    for (i, p) in mesh.positions.iter().enumerate() {
        for v in [p.x, p.y, p.z] {
            if big_endian {
                out.extend_from_slice(&v.to_be_bytes());
            } else {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        if use_c {
            let c = colors.unwrap()[i];
            out.extend_from_slice(&[c[0], c[1], c[2]]);
        }
    }
    for t in &mesh.tris {
        out.push(3u8);
        for v in t {
            if big_endian {
                out.extend_from_slice(&(*v as i32).to_be_bytes());
            } else {
                out.extend_from_slice(&(*v as i32).to_le_bytes());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    fn test_mesh() -> Mesh {
        box_mesh(Vec3::ZERO, Vec3::new(10.0, 20.0, 30.0))
    }
    fn test_colors(n: usize) -> Vec<[u8; 4]> {
        (0..n)
            .map(|i| {
                [
                    (i * 17 % 256) as u8,
                    (i * 31 % 256) as u8,
                    (i * 53 % 256) as u8,
                    255,
                ]
            })
            .collect()
    }

    #[test]
    fn ascii_roundtrip_with_colors() {
        let m = test_mesh();
        let cols = test_colors(m.positions.len());
        let txt = write_ascii(&m, Some(&cols));
        let (r, rc, _) = read_ex(txt.as_bytes()).unwrap();
        assert_eq!(r.tris, m.tris);
        assert!((r.signed_volume() - 6000.0).abs() < 1e-6);
        let rc = rc.expect("colors");
        assert_eq!(rc, cols);
    }

    #[test]
    fn binary_le_and_be_roundtrip() {
        for big in [false, true] {
            let m = test_mesh();
            let cols = test_colors(m.positions.len());
            let bytes = write_binary(&m, Some(&cols), big);
            let (r, rc, _) = read_ex(&bytes).unwrap();
            assert_eq!(r.tris, m.tris);
            assert!((r.signed_volume() - 6000.0).abs() < 1e-6);
            assert_eq!(rc.unwrap(), cols);
        }
    }

    #[test]
    fn quad_faces_are_triangulated_and_extra_props_ignored() {
        let src = "ply\nformat ascii 1.0\nelement vertex 4\nproperty float x\nproperty float y\nproperty float z\nproperty float nx\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n0 0 0 0\n1 0 0 0\n1 1 0 0\n0 1 0 0\n4 0 1 2 3\n";
        let m = read(src.as_bytes()).unwrap();
        assert_eq!(m.tris.len(), 2);
        assert_eq!(m.positions.len(), 4);
    }

    #[test]
    fn rejects_absurd_counts_and_truncation() {
        let bad = "ply\nformat ascii 1.0\nelement vertex 999999999999\nproperty float x\nproperty float y\nproperty float z\nend_header\n";
        assert!(read(bad.as_bytes()).is_err());
        let trunc = "ply\nformat binary_little_endian 1.0\nelement vertex 3\nproperty double x\nproperty double y\nproperty double z\nend_header\n";
        assert!(read(trunc.as_bytes()).is_err());
        assert!(read(b"not a ply").is_err());
    }
}
