// SPDX-License-Identifier: MIT
//! Settle on plane: find a supporting planar face, rotate its normal to -Z and
//! ground the plane at z = 0.

use crate::transforms::rotation_between;
use crate::{OpError, OpResult};
use fettle_geom::{Mat4, Mesh, Vec3, diagnose, strict_watertight};

#[derive(Clone, Debug)]
pub struct PlanarFace {
    pub index: usize,
    pub normal: Vec3,
    pub point: Vec3,
    pub area: f64,
    pub triangles: Vec<usize>,
}

fn normal_key(n: Vec3) -> (i64, i64, i64) {
    let q = 1e6;
    (
        (n.x * q).round() as i64,
        (n.y * q).round() as i64,
        (n.z * q).round() as i64,
    )
}

/// Enumerate planar faces (coplanar triangle groups), in first-triangle order.
/// Only supporting planes (all vertices on or behind the plane) are included.
pub fn planar_faces(mesh: &Mesh) -> Vec<PlanarFace> {
    let mut faces: Vec<PlanarFace> = Vec::new();
    let diag = mesh.bbox().diagonal().max(1.0);
    let tol = diag * 1e-6;
    for (ti, tri) in mesh.tris.iter().enumerate() {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        let area = fettle_geom::triangle_area(a, b, c);
        if area <= 0.0 {
            continue;
        }
        let n = (b - a).cross(c - a).normalized();
        let p = a;
        // supporting plane: every vertex <= tol in front of plane
        let supporting = mesh.positions.iter().all(|&v| (v - p).dot(n) <= tol);
        if !supporting {
            continue;
        }
        let key = normal_key(n);
        let mut merged = false;
        for f in &mut faces {
            if normal_key(f.normal) == key && (p - f.point).dot(f.normal).abs() <= tol {
                f.area += area;
                f.triangles.push(ti);
                merged = true;
                break;
            }
        }
        if !merged {
            faces.push(PlanarFace {
                index: faces.len(),
                normal: n,
                point: p,
                area,
                triangles: vec![ti],
            });
        }
    }
    faces
}

/// Pick the dominant face: largest area, ties -> lowest face index.
pub fn largest_planar_face(faces: &[PlanarFace]) -> Option<&PlanarFace> {
    faces
        .iter()
        .fold(None, |acc: Option<&PlanarFace>, f| match acc {
            None => Some(f),
            Some(best) => {
                if f.area > best.area + 1e-9 {
                    Some(f)
                } else {
                    Some(best)
                }
            }
        })
}

#[derive(Clone, Debug)]
pub struct SettleOutcome {
    pub mesh: Mesh,
    pub face_index: usize,
    pub height_mm: f64,
}

/// Settle `mesh` on the chosen face (index into `planar_faces`, or dominant
/// when None). The chosen face faces -Z and its plane sits at z = 0.
pub fn settle_mesh(mesh: &Mesh, face_selector: Option<usize>) -> OpResult<SettleOutcome> {
    let d = diagnose(mesh);
    if !strict_watertight(&d) {
        return Err(OpError::new("settle needs a closed solid mesh"));
    }
    let faces = planar_faces(mesh);
    if faces.is_empty() {
        return Err(OpError::new("no planar face was found to settle on"));
    }
    let chosen = match face_selector {
        Some(i) => faces.get(i).ok_or_else(|| {
            OpError::new(format!(
                "face index {i} is out of range (0..{})",
                faces.len()
            ))
        })?,
        None => largest_planar_face(&faces).unwrap(),
    };
    let rot = rotation_between(chosen.normal, Vec3::new(0.0, 0.0, -1.0));
    // Rotate about the face point so its plane stays put, then translate the
    // plane to z = 0.
    let rotated_point = rot.transform_point(chosen.point);
    let lift = Mat4::translation(Vec3::new(0.0, 0.0, -rotated_point.z));
    // Rotate about the plane point: T(p) * R * T(-p)
    let m = lift
        .mul(&Mat4::translation(chosen.point))
        .mul(&rot)
        .mul(&Mat4::translation(-chosen.point));
    let positions = mesh
        .positions
        .iter()
        .map(|&p| m.transform_point(p))
        .collect();
    let out = Mesh {
        positions,
        tris: mesh.tris.clone(),
    };
    let bbox = out.bbox();
    let volume_before = mesh.signed_volume();
    let volume_after = out.signed_volume();
    if (volume_after - volume_before).abs() > volume_before.abs() * 1e-9 + 1e-9 {
        return Err(OpError::new("settle changed the mesh volume"));
    }
    if bbox.min.z.abs() > 1e-4 {
        // Ground exactly if numerical noise left the plane slightly off.
        let fix = Mat4::translation(Vec3::new(0.0, 0.0, -bbox.min.z));
        let positions2 = out
            .positions
            .iter()
            .map(|&p| fix.transform_point(p))
            .collect();
        let out2 = Mesh {
            positions: positions2,
            tris: out.tris,
        };
        let h = out2.bbox().extents().z;
        return Ok(SettleOutcome {
            mesh: out2,
            face_index: chosen.index,
            height_mm: h,
        });
    }
    Ok(SettleOutcome {
        mesh: out,
        face_index: chosen.index,
        height_mm: bbox.extents().z,
    })
}
