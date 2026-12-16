//! File I/O for Fettle: STL (binary + ASCII) and OBJ read/write.
//! 3MF and PLY are Phase 1 scope and are intentionally not implemented here.

use fettle_geom::{Mesh, Vec3};
use std::fmt;
use std::io;
use std::path::Path;

pub mod obj;
pub mod stl;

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
            Some(other) => Err(IoError::Unsupported(format!(
                "file extension .{other} (supported in Phase 0: .stl, .obj)"
            ))),
            None => Err(IoError::Unsupported("file has no extension".into())),
        }
    }
}

/// Result of reading a mesh file, including non-fatal parser warnings.
#[derive(Clone, Debug, Default)]
pub struct ReadMesh {
    pub mesh: Mesh,
    pub warnings: Vec<String>,
}

pub fn read_mesh_ex(path: &Path) -> Result<ReadMesh, IoError> {
    let bytes = std::fs::read(path)?;
    match Format::from_path(path)? {
        Format::Stl => {
            let (mesh, warnings) = stl::read_ex(&bytes)?;
            Ok(ReadMesh { mesh, warnings })
        }
        Format::Obj => Ok(ReadMesh {
            mesh: obj::read(&bytes)?,
            warnings: Vec::new(),
        }),
    }
}

pub fn read_mesh(path: &Path) -> Result<Mesh, IoError> {
    read_mesh_ex(path).map(|r| r.mesh)
}

pub fn write_mesh(path: &Path, mesh: &Mesh) -> Result<(), IoError> {
    let bytes = match Format::from_path(path)? {
        Format::Stl => stl::write_binary(mesh),
        Format::Obj => obj::write(mesh).into_bytes(),
    };
    std::fs::write(path, bytes)?;
    Ok(())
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
