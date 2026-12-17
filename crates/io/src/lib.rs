// SPDX-License-Identifier: MIT
//! File I/O for Fettle: STL (binary + ASCII), OBJ, PLY (ascii + binary),
//! and 3MF (OPC zip + XML, geometry + colours, build transforms, units).
//! Parsers are memoized by extension and guarded against hostile inputs.

use fettle_geom::{Mesh, Vec3};
use std::fmt;
use std::io;
use std::path::Path;

pub mod obj;
pub mod ply;
pub mod stl;
pub mod threemf;

#[derive(Debug)]
pub enum IoError {
    Io(io::Error),
    Parse(String),
    Unsupported(String),
}

impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IoError::Io(e) => write!(f, "io error: {e}"),
            IoError::Parse(s) => write!(f, "parse error: {s}"),
            IoError::Unsupported(s) => write!(f, "unsupported: {s}"),
        }
    }
}

impl std::error::Error for IoError {}

impl From<io::Error> for IoError {
    fn from(e: io::Error) -> Self {
        IoError::Io(e)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Stl,
    Obj,
    Ply,
    ThreeMf,
}

impl Format {
    pub fn from_path(path: &Path) -> Result<Self, IoError> {
        match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("stl") => Ok(Format::Stl),
            Some("obj") => Ok(Format::Obj),
            Some("ply") => Ok(Format::Ply),
            Some("3mf") => Ok(Format::ThreeMf),
            Some(other) => Err(IoError::Unsupported(format!(
                "file extension .{other} (supported: .stl, .obj, .ply, .3mf)"
            ))),
            None => Err(IoError::Unsupported("file has no extension".into())),
        }
    }
}

/// Informational import note (e.g. 3MF build items merged, colours imported,
/// production metadata ignored). Not an issue; CLI prints these as `Note:` /
/// `Colours imported:` lines.
#[derive(Clone, Debug, Default)]
pub struct IoNote {
    pub code: String,
    pub level: String,
    pub message: String,
}

/// Result of reading a mesh file, including non-fatal parser warnings and
/// optional per-vertex RGBA colours (PLY RGB / 3MF colours; indexed by
/// `mesh.positions`).
#[derive(Clone, Debug, Default)]
pub struct ReadMesh {
    pub mesh: Mesh,
    pub warnings: Vec<String>,
    pub colors: Option<Vec<[u8; 4]>>,
    pub notes: Vec<IoNote>,
}

pub fn read_mesh_ex(path: &Path) -> Result<ReadMesh, IoError> {
    read_mesh_ex_progress(path, &mut |_, _| {})
}

/// Like `read_mesh_ex` with a coarse `(done, total)` progress callback for
/// long parses. STL reports triangle progress; other formats report `(0, 0)`
/// once before parsing (indeterminate) and are otherwise unchanged.
pub fn read_mesh_ex_progress(
    path: &Path,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<ReadMesh, IoError> {
    let bytes = std::fs::read(path)?;
    match Format::from_path(path)? {
        Format::Stl => {
            let (mesh, warnings) = stl::read_ex_with_progress(&bytes, progress)?;
            Ok(ReadMesh {
                mesh,
                warnings,
                colors: None,
                notes: Vec::new(),
            })
        }
        Format::Obj => {
            progress(0, 0);
            Ok(ReadMesh {
                mesh: obj::read(&bytes)?,
                warnings: Vec::new(),
                colors: None,
                notes: Vec::new(),
            })
        }
        Format::Ply => {
            let (mesh, colors, warnings) = ply::read_ex(&bytes)?;
            Ok(ReadMesh {
                mesh,
                warnings,
                colors,
                notes: Vec::new(),
            })
        }
        Format::ThreeMf => {
            let r = threemf::read_ex(&bytes, &threemf::ThreeMfLimits::default())?;
            let mut notes = Vec::new();
            if r.build_items > 1 {
                notes.push(IoNote {
                    code: "3mf_build_items_merged".into(),
                    level: "info".into(),
                    message: format!(
                        "Note: 3MF contained {} build items; merged into 1 mesh with transforms applied.",
                        r.build_items
                    ),
                });
            }
            if r.package_incomplete {
                notes.push(IoNote {
                    code: "3mf_package_incomplete".into(),
                    level: "warning".into(),
                    message:
                        "Note: 3MF package is missing [Content_Types].xml or _rels/.rels — imported tolerantly."
                            .into(),
                });
            }
            if let Some(cols) = &r.colors {
                let unique: std::collections::BTreeSet<[u8; 4]> = cols.iter().copied().collect();
                let unit = if unique.len() == 1 {
                    "colour"
                } else {
                    "colours"
                };
                notes.push(IoNote {
                    code: "3mf_colours_imported".into(),
                    level: "info".into(),
                    message: format!("Colours imported: {} {unit}.", unique.len()),
                });
            }
            if r.production_metadata {
                notes.push(IoNote {
                    code: "3mf_production_metadata_ignored".into(),
                    level: "info".into(),
                    message:
                        "Note: production metadata ignored (slicer settings, thumbnails, support data)."
                            .into(),
                });
            }
            Ok(ReadMesh {
                mesh: r.mesh,
                warnings: r.warnings,
                colors: r.colors,
                notes,
            })
        }
    }
}

pub fn read_mesh(path: &Path) -> Result<Mesh, IoError> {
    read_mesh_ex(path).map(|r| r.mesh)
}

/// Write a mesh in the format selected by the output extension. Colours are
/// preserved for PLY and 3MF; STL and OBJ carry geometry only.
pub fn write_mesh_colored(
    path: &Path,
    mesh: &Mesh,
    colors: Option<&[[u8; 4]]>,
) -> Result<(), IoError> {
    let bytes = match Format::from_path(path)? {
        Format::Stl => stl::write_binary(mesh),
        Format::Obj => obj::write(mesh).into_bytes(),
        Format::Ply => ply::write_ascii(mesh, colors).into_bytes(),
        Format::ThreeMf => threemf::write(mesh, colors)?,
    };
    std::fs::write(path, bytes)?;
    Ok(())
}

pub fn write_mesh(path: &Path, mesh: &Mesh) -> Result<(), IoError> {
    write_mesh_colored(path, mesh, None)
}

/// Apply a 4x4 affine transform to every vertex.
pub fn transform_mesh(mesh: &Mesh, m: &fettle_geom::Mat4) -> Mesh {
    Mesh {
        positions: mesh
            .positions
            .iter()
            .map(|&p| m.transform_point(p))
            .collect(),
        tris: mesh.tris.clone(),
    }
}

pub fn translate(mesh: &Mesh, t: Vec3) -> Mesh {
    transform_mesh(mesh, &fettle_geom::Mat4::translation(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::Vec3;

    fn tetra() -> Mesh {
        let positions = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(0.0, 0.0, 10.0),
        ];
        let tris = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        Mesh { positions, tris }
    }

    #[test]
    fn stl_binary_roundtrip() {
        let m = tetra();
        let bytes = stl::write_binary(&m);
        assert_eq!(bytes.len(), 84 + 50 * 4);
        let r = stl::read(&bytes).unwrap();
        assert_eq!(r.tris.len(), 4);
        let vol = r.signed_volume();
        assert!((vol - 1000.0 / 6.0).abs() < 1e-3, "vol={vol}");
    }

    #[test]
    fn stl_ascii_roundtrip() {
        let m = tetra();
        let txt = stl::write_ascii(&m);
        let r = stl::read(txt.as_bytes()).unwrap();
        assert_eq!(r.tris.len(), 4);
        assert!((r.signed_volume() - 1000.0 / 6.0).abs() < 1e-3);
    }

    #[test]
    fn obj_roundtrip_preserves_loose_vertices() {
        let mut m = tetra();
        m.positions.push(Vec3::new(50.0, 50.0, 50.0));
        let txt = obj::write(&m);
        let r = obj::read(txt.as_bytes()).unwrap();
        assert_eq!(r.positions.len(), 5);
        assert_eq!(r.tris.len(), 4);
    }

    #[test]
    fn objs_with_slashes_and_quads() {
        let src = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1/1/1 2/2/2 3/3/3 4/4/4\n";
        let r = obj::read(src.as_bytes()).unwrap();
        assert_eq!(r.tris.len(), 2);
    }
}
