// SPDX-License-Identifier: MIT
//! Hollowing: inward vertex-plane offset subtracted from the original, with an
//! SDF level-set fallback (`method: sdf_fallback`) when the offset cannot be
//! validated. The method used is returned honestly.

use crate::{OpError, OpResult};
use fettle_geom::{Aabb, Mesh, Vec3, diagnose, strict_watertight};
use fettle_kernel::BoolOp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HollowMethod {
    Offset,
    SdfFallback,
}

impl HollowMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            HollowMethod::Offset => "offset",
            HollowMethod::SdfFallback => "sdf_fallback",
        }
    }
}

#[derive(Clone, Debug)]
pub struct HollowOutcome {
    pub mesh: Mesh,
    pub method: HollowMethod,
}

fn solve3(m: &[[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < 1e-12 || !det.is_finite() {
        return None;
    }
    let inv = 1.0 / det;
    let c00 = (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv;
    let c01 = (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv;
    let c02 = (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv;
    let c10 = (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv;
    let c11 = (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv;
    let c12 = (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv;
    let c20 = (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv;
    let c21 = (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv;
    let c22 = (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv;
    Some([
        c00 * b[0] + c01 * b[1] + c02 * b[2],
        c10 * b[0] + c11 * b[1] + c12 * b[2],
        c20 * b[0] + c21 * b[1] + c22 * b[2],
    ])
}

/// Vertex-plane based inward offset: each vertex moves by the displacement d
/// that best satisfies d . n_f = t for all incident face normals n_f (exact
/// for box corners and flat faces; smooth surfaces approximate a normal
/// offset). Returns None if the result cannot be validated as an inside shell.
fn offset_inner(mesh: &Mesh, t: f64) -> Option<Mesh> {
    let n_verts = mesh.positions.len();
    let mut normals: Vec<Vec<(Vec3, f64)>> = vec![Vec::new(); n_verts];
    for tri in &mesh.tris {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        let area = fettle_geom::triangle_area(a, b, c).max(1e-12);
        let n = (b - a).cross(c - a).normalized();
        for &idx in tri {
            normals[idx as usize].push((n, area));
        }
    }
    let mut positions = Vec::with_capacity(n_verts);
    for (vi, p) in mesh.positions.iter().enumerate() {
        let inc = &normals[vi];
        let mut m = [[0.0f64; 3]; 3];
        let mut b = [0.0f64; 3];
        let mut avg = Vec3::ZERO;
        let mut total_w = 0.0;
        for &(n, w) in inc {
            for i in 0..3 {
                let ni = [n.x, n.y, n.z][i];
                b[i] += w * ni * t;
                for j in 0..3 {
                    m[i][j] += w * ni * [n.x, n.y, n.z][j];
                }
            }
            avg += n * w;
            total_w += w;
        }
        let d = if let Some(sol) = solve3(&m, b) {
            let d = Vec3::new(sol[0], sol[1], sol[2]);
            let len = d.length();
            if len.is_finite() && len >= 0.25 * t && len <= 3.0 * t {
                d
            } else if total_w > 0.0 {
                (avg / total_w).normalized() * t
            } else {
                return None;
            }
        } else if total_w > 0.0 {
            (avg / total_w).normalized() * t
        } else {
            return None;
        };
        positions.push(*p - d);
    }
    let inner = Mesh {
        positions,
        tris: mesh.tris.clone(),
    };
    let d = diagnose(&inner);
    if !strict_watertight(&d) || d.volume <= 0.0 {
        return None;
    }
    // diagnose checks triangle self-intersections for meshes up to 50k tris;
    // a folded offset (e.g. thin silhouette features narrower than 2*thickness)
    // must not be accepted even if it is combinatorially watertight.
    if d.self_intersections > 0 {
        return None;
    }
    let inspect = fettle_kernel::inspect(&inner).ok()?;
    // An input that already reports kernel self-intersections (e.g. a repaired
    // organic mesh) cannot shed that flag; only reject a new self-intersection
    // on a clean input.
    let inherited = input_self_intersecting(mesh);
    if (inspect.self_intersecting && !inherited) || inspect.volume <= 0.0 {
        return None;
    }
    Some(inner)
}

fn dist_point_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return ap.length();
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return bp.length();
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return (p - (a + ab * v)).length();
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return cp.length();
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return (p - (a + ac * w)).length();
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (p - (b + (c - b) * w)).length();
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    (p - (a + ab * v + ac * w)).length()
}

/// Signed distance to a mesh, positive inside (closed outward-oriented mesh).
fn signed_distance_inside(mesh: &Mesh, p: Vec3) -> f64 {
    let mut best = f64::INFINITY;
    let mut angle_sum = 0.0;
    for tri in &mesh.tris {
        let a = mesh.positions[tri[0] as usize];
        let b = mesh.positions[tri[1] as usize];
        let c = mesh.positions[tri[2] as usize];
        let d = dist_point_triangle(p, a, b, c);
        if d < best {
            best = d;
        }
        let va = a - p;
        let vb = b - p;
        let vc = c - p;
        let la = va.length();
        let lb = vb.length();
        let lc = vc.length();
        let num = va.dot(vb.cross(vc));
        let den = la * lb * lc + va.dot(vb) * lc + vb.dot(vc) * la + vc.dot(va) * lb;
        angle_sum += num.atan2(den);
    }
    // atan2(det, den) is half the signed solid angle: inside sum = 2*pi.
    let inside = angle_sum.abs() > std::f64::consts::PI;
    if inside { best } else { -best }
}

fn sdf_hollow(mesh: &Mesh, t: f64) -> Option<Mesh> {
    let bbox = mesh.bbox();
    if bbox.is_empty() || mesh.tris.len() > 6000 {
        return None;
    }
    let ext = bbox.extents();
    let max_ext = ext.x.max(ext.y).max(ext.z);
    let edge = max_ext / 26.0;
    let margin = edge * 2.0;
    let min = bbox.min - Vec3::splat(margin);
    let max = bbox.max + Vec3::splat(margin);
    if edge <= 0.0 {
        return None;
    }
    let out = move |p: Vec3| -> f64 {
        let s = signed_distance_inside(mesh, p);
        if s <= 0.0 {
            s
        } else if s >= t {
            t - s
        } else {
            s.min(t - s)
        }
    };
    let mut shell = fettle_kernel::sdf_level_set(out, min, max, edge).ok()?;
    if shell.tris.is_empty() || shell.signed_volume() <= 0.0 {
        return None;
    }
    crate::ensure_positive(&mut shell);
    let mut d = diagnose(&shell);
    if !strict_watertight(&d) || d.self_intersections > 0 {
        // The marching level set can emit a few degenerate / non-manifold
        // slivers at coarse resolution; reuse the bounded boolean cleanup once.
        let cleaned = fettle_repair::cleanup_boolean_output(&shell);
        if cleaned.watertight {
            shell = cleaned.mesh;
            d = diagnose(&shell);
        }
    }
    if !strict_watertight(&d) || d.self_intersections > 0 {
        return None;
    }
    let inspect = fettle_kernel::inspect(&shell).ok()?;
    if inspect.self_intersecting && !input_self_intersecting(mesh) {
        return None;
    }
    Some(shell)
}

fn input_self_intersecting(mesh: &Mesh) -> bool {
    fettle_kernel::inspect(mesh)
        .map(|i| i.self_intersecting)
        .unwrap_or(false)
}

/// Build the hollow solid directly from an outer shell and an already-valid
/// inward inner shell: outer triangles keep their winding, inner triangles are
/// reversed (cavity boundary). Valid when the two closed shells are disjoint
/// and strict-watertight together; avoids a multi-million-triangle kernel
/// boolean on large organic targets.
fn direct_hollow_shell(outer: &Mesh, inner: &Mesh) -> Option<Mesh> {
    if inner.tris.is_empty() || inner.positions.is_empty() {
        return None;
    }
    let mut positions = outer.positions.clone();
    let base = positions.len() as u32;
    positions.extend(inner.positions.iter().copied());
    let mut tris = outer.tris.clone();
    tris.reserve(inner.tris.len());
    for t in &inner.tris {
        tris.push([base + t[0], base + t[2], base + t[1]]);
    }
    let mesh = Mesh { positions, tris };
    let d = diagnose(&mesh);
    if !strict_watertight(&d) || d.volume <= 0.0 || d.self_intersections > 0 {
        return None;
    }
    Some(mesh)
}

fn validate_hollow_result(outer: &Mesh, result: &Mesh) -> bool {
    let d = diagnose(result);
    if !strict_watertight(&d)
        || d.volume <= 0.0
        || d.volume >= outer.signed_volume() * 0.9999
        || d.self_intersections > 0
    {
        return false;
    }
    let inherited = input_self_intersecting(outer);
    match fettle_kernel::inspect(result) {
        Ok(i) => (!i.self_intersecting || inherited) && i.volume > 0.0,
        Err(_) => false,
    }
}

/// Convex-erosion fallback for modest meshes (e.g. thin extruded reliefs where
/// the vertex-plane offset folds and the coarse SDF cannot resolve the thin
/// cavity). Erodes by a polyhedral ball of radius `thickness` (bounded cost on
/// <= 20k triangles), builds the direct two-shell hollow solid, and validates.
fn erosion_hollow(mesh: &Mesh, thickness: f64) -> Option<Mesh> {
    if mesh.tris.len() > 20_000 || mesh.tris.len() < 4 {
        return None;
    }
    let inner = fettle_kernel::erode_by_ball(mesh, thickness, 8)
        .ok()
        .flatten()?;
    if inner.tris.is_empty() {
        return None;
    }
    let d = diagnose(&inner);
    if !strict_watertight(&d) || d.volume <= 0.0 || d.self_intersections > 0 {
        return None;
    }
    let outer_vol = mesh.signed_volume();
    let reduction = (outer_vol - d.volume) / outer_vol;
    if reduction < 1e-4 || d.volume >= outer_vol * 0.9999 {
        return None;
    }
    let shell = direct_hollow_shell(mesh, &inner)?;
    if !validate_hollow_result(mesh, &shell) {
        return None;
    }
    Some(shell)
}

/// True when a wall of `thickness` can geometrically leave an inner cavity:
/// an inscribed ball of radius `thickness` has diameter `2*thickness`, which
/// cannot fit inside a solid whose smallest bounding-box extent is smaller.
/// A wall exactly half the smallest extent leaves a degenerate (zero-volume)
/// cavity and is rejected too (D8).
pub fn has_cavity_room(mesh: &Mesh, thickness: f64) -> bool {
    if !thickness.is_finite() || thickness <= 0.0 {
        return false;
    }
    let e = mesh.bbox().extents();
    let min_extent = e.x.min(e.y).min(e.z);
    min_extent.is_finite() && min_extent > 0.0 && 2.0 * thickness < min_extent
}

/// Hollow `mesh` with wall thickness `thickness` (mm). Tries the inward offset
/// first; if the offset or its boolean subtraction cannot be validated, falls
/// back to a signed-distance level-set shell and names that method. Rejects a
/// wall that leaves no cavity (empty inner shell or an inner shell within
/// 1e-4 relative volume of the outer solid) with a distinct "no cavity" error.
pub fn hollow_mesh(mesh: &Mesh, thickness: f64) -> OpResult<HollowOutcome> {
    if !thickness.is_finite() || thickness <= 0.0 {
        return Err(OpError::new("wall thickness must be a positive number"));
    }
    let outer_vol = mesh.signed_volume();
    if outer_vol <= 0.0 {
        return Err(OpError::new("mesh is not a closed solid"));
    }
    if !has_cavity_room(mesh, thickness) {
        return Err(OpError::new(
            "wall thickness leaves no cavity in the part; use a thinner wall",
        ));
    }
    // Offset path
    if let Some(inner) = offset_inner(mesh, thickness) {
        let inner_vol = inner.signed_volume();
        let reduction = (outer_vol - inner_vol) / outer_vol;
        if inner_vol > 0.0 && reduction >= 1e-4 && inner_vol < outer_vol * 0.999 {
            // For large targets (or inputs whose inherited kernel
            // self-intersection flag would reject every boolean result) build
            // the two-shell hollow solid directly; for small clean targets try
            // the kernel subtract first (preserves the established boolean
            // topology on simple primitives), then fall back to direct shells.
            let direct_first = mesh.tris.len() > 50_000 || input_self_intersecting(mesh);
            if direct_first {
                if let Some(shell) = direct_hollow_shell(mesh, &inner)
                    && validate_hollow_result(mesh, &shell)
                {
                    return Ok(HollowOutcome {
                        mesh: shell,
                        method: HollowMethod::Offset,
                    });
                }
            } else if let Ok(result) = fettle_kernel::boolean(mesh, &inner, BoolOp::Subtract)
                && validate_hollow_result(mesh, &result)
            {
                let mut out = result;
                crate::ensure_positive(&mut out);
                return Ok(HollowOutcome {
                    mesh: out,
                    method: HollowMethod::Offset,
                });
            }
            if !direct_first
                && let Some(shell) = direct_hollow_shell(mesh, &inner)
                && validate_hollow_result(mesh, &shell)
            {
                return Ok(HollowOutcome {
                    mesh: shell,
                    method: HollowMethod::Offset,
                });
            }
        }
    }
    // SDF fallback
    if let Some(shell) = sdf_hollow(mesh, thickness) {
        let reduction = (outer_vol - shell.signed_volume()) / outer_vol;
        if reduction >= 1e-4 && validate_hollow_result(mesh, &shell) {
            return Ok(HollowOutcome {
                mesh: shell,
                method: HollowMethod::SdfFallback,
            });
        }
    }
    // Convex-erosion fallback for modest meshes where vertex-plane offset folds
    // and coarse SDF cannot resolve a thin cavity (e.g. relief plates).
    if let Some(shell) = erosion_hollow(mesh, thickness) {
        return Ok(HollowOutcome {
            mesh: shell,
            method: HollowMethod::Offset,
        });
    }
    Err(OpError::new(
        "hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset",
    ))
}

/// Run the SDF level-set hollow path directly (used by tests exercising the
/// fallback method).
pub fn hollow_sdf_only(mesh: &Mesh, thickness: f64) -> OpResult<HollowOutcome> {
    if !thickness.is_finite() || thickness <= 0.0 {
        return Err(OpError::new("wall thickness must be a positive number"));
    }
    let outer_vol = mesh.signed_volume();
    if !has_cavity_room(mesh, thickness) {
        return Err(OpError::new(
            "wall thickness leaves no cavity in the part; use a thinner wall",
        ));
    }
    let shell = sdf_hollow(mesh, thickness).ok_or_else(|| {
        OpError::new("SDF hollow failed (mesh may be too large or the wall too thick)")
    })?;
    if !validate_hollow_result(mesh, &shell) || shell.signed_volume() >= outer_vol {
        return Err(OpError::new("SDF hollow produced an invalid shell"));
    }
    Ok(HollowOutcome {
        mesh: shell,
        method: HollowMethod::SdfFallback,
    })
}

/// Signed distance helper exposed for tests.
pub fn mesh_signed_distance(mesh: &Mesh, p: Vec3) -> f64 {
    signed_distance_inside(mesh, p)
}

pub fn bbox_expanded(bbox: &Aabb, margin: f64) -> (Vec3, Vec3) {
    (
        bbox.min - Vec3::splat(margin),
        bbox.max + Vec3::splat(margin),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;

    #[test]
    fn erosion_fallback_hollows_thin_plate_and_too_thick_stays_honest() {
        let outer = box_mesh(Vec3::new(-10.0, -10.0, 0.0), Vec3::new(20.0, 20.0, 2.21));
        let shell = erosion_hollow(&outer, 1.0).expect("erosion hollow");
        let d = diagnose(&shell);
        assert!(strict_watertight(&d), "{d:?}");
        assert!(d.volume > 0.0 && d.volume < outer.signed_volume() * 0.999);
        assert_eq!(d.shells, 2);
        let err = hollow_mesh(&outer, 1.5).expect_err("too-thick wall must fail honestly");
        assert!(err.to_string().contains("no cavity"), "err={err}");
    }
}
