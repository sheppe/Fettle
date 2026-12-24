// SPDX-License-Identifier: MIT
//! Cancellable wrappers around the geometry crate's long topology passes.
//!
//! `diagnose_welded` and `split_nonmanifold_vertices` run monolithic loops over
//! the whole mesh (fan analysis alone is ~0.9 s at 1.6 M triangles), which is
//! too long for the ≤ 1 s cancel-acknowledgement target. These copies keep the
//! exact same deterministic algorithms and result values as `fettle_geom` but
//! poll a [`RepairControl`] at chunk boundaries, returning `Err` so the caller
//! can abandon the pass without publishing a partial result.

use crate::{RepairControl, RepairStop};
use fettle_geom::FxHashMap;
use fettle_geom::diagnose::{
    SCALE_MAX_MM, SCALE_MIN_MM, SELF_INTERSECTION_MAX_PAIRS, SELF_INTERSECTION_MAX_TRIS,
};
use fettle_geom::edge::EdgeIndex;
use fettle_geom::intersect::count_self_intersections;
use fettle_geom::{
    Diagnostics, Mesh, Vec3, build_edges_masked, edge_summary, vertex_components_masked,
};

/// Cancellable equivalent of `fettle_geom::diagnose_welded`.
pub(crate) fn diagnose_welded_polled(
    mesh: &Mesh,
    ctl: &RepairControl<'_>,
) -> Result<Diagnostics, RepairStop> {
    ctl.poll()?;
    let n_tris = mesh.tris.len();
    let n_verts = mesh.positions.len();
    let bbox = mesh.bbox();
    let mut d = Diagnostics {
        input_vertices: n_verts,
        vertices: n_verts,
        triangles: n_tris,
        bbox_min: bbox.min.to_array(),
        bbox_max: bbox.max.to_array(),
        bbox_diag: bbox.diagonal(),
        ..Diagnostics::default()
    };
    if n_tris == 0 || bbox.is_empty() {
        d.watertight = false;
        return Ok(d);
    }

    let diag = bbox.diagonal();
    let area_eps = diag * diag * 1e-12;
    let mut active = vec![true; n_tris];
    let mut degenerate = 0usize;
    for (fi, t) in mesh.tris.iter().enumerate() {
        if fi & 0x3fff == 0 {
            ctl.poll()?;
        }
        let ok = t[0] != t[1]
            && t[1] != t[2]
            && t[0] != t[2]
            && (t[0] as usize) < n_verts
            && (t[1] as usize) < n_verts
            && (t[2] as usize) < n_verts
            && mesh.triangle_area(*t) > area_eps;
        if !ok {
            active[fi] = false;
            degenerate += 1;
        }
    }
    d.degenerate_triangles = degenerate;

    let edges = build_edges_masked(mesh, Some(&active));
    ctl.poll()?;
    let summary = edge_summary(&edges);
    d.boundary_edges = summary.boundary_edges;
    d.non_manifold_edges = summary.non_manifold_edges;
    d.inconsistent_edges = summary.inconsistent_edges;

    let (ncomp, comp_of) = vertex_components_masked(mesh, Some(&active));
    ctl.poll()?;
    d.shells = ncomp;
    let mut vols = vec![0.0f64; ncomp];
    for (fi, t) in mesh.tris.iter().enumerate() {
        if fi & 0x3fff == 0 {
            ctl.poll()?;
        }
        if !active[fi] {
            continue;
        }
        let c = comp_of[fi];
        if c == u32::MAX {
            continue;
        }
        let a = mesh.positions[t[0] as usize];
        let b = mesh.positions[t[1] as usize];
        let cp = mesh.positions[t[2] as usize];
        // Match the independent checker: per-face /6 accumulation in the same
        // triangle order (important for tiny mixed-winding cancellation).
        vols[c as usize] += a.dot(b.cross(cp)) / 6.0;
    }
    let mut inverted = 0usize;
    let mut total = 0.0;
    for v in &vols {
        total += *v;
        if *v < 0.0 {
            inverted += 1;
        }
    }
    d.inverted_shells = inverted;
    d.volume = total;

    if summary.non_manifold_edges > 0
        || summary.inconsistent_edges > 0
        || summary.boundary_edges > 0
    {
        let mut seen: FxHashMap<[u32; 3], u32> = FxHashMap::default();
        let mut dups = 0usize;
        for (fi, t) in mesh.tris.iter().enumerate() {
            if fi & 0x3fff == 0 {
                ctl.poll()?;
            }
            if !active[fi] {
                continue;
            }
            let mut k = *t;
            k.sort_unstable();
            if seen.insert(k, fi as u32).is_some() {
                dups += 1;
            }
        }
        d.duplicate_faces = dups;
    }

    let ei = EdgeIndex::from_sorted_edges(edges, n_tris);
    ctl.poll()?;
    d.non_manifold_vertices = count_vertex_fans_polled(mesh, ei, ctl)?;

    if n_tris <= SELF_INTERSECTION_MAX_TRIS {
        ctl.poll()?;
        d.self_intersections =
            count_self_intersections(mesh, Some(&active), SELF_INTERSECTION_MAX_PAIRS);
        ctl.poll()?;
        d.self_intersections_checked = true;
    }

    d.watertight = summary.boundary_edges == 0 && summary.non_manifold_edges == 0;
    let max_extent = bbox.max_extent();
    if max_extent > 0.0 && (max_extent < SCALE_MIN_MM || max_extent > SCALE_MAX_MM) {
        d.scale_warning = true;
        d.unit_warning = Some(format!(
            "suspicious unit scale: largest bounding-box dimension is {:.4} mm, outside the plausible 0.5-5000 mm range for a 3D print; check whether the file uses metres or inches",
            max_extent
        ));
    }
    ctl.poll()?;
    Ok(d)
}

/// Cancellable equivalent of `fettle_geom::analyze_vertex_fans(...,
/// collect_fixes=false).nonmanifold_vertices`: counts vertices with exactly
/// two edge-connected fans (the diagnostics definition).
fn count_vertex_fans_polled(
    mesh: &Mesh,
    ei: EdgeIndex,
    ctl: &RepairControl<'_>,
) -> Result<usize, RepairStop> {
    let n_verts = mesh.positions.len();
    let n_faces = mesh.tris.len();
    // Match `analyze_vertex_fans_with_edge_index`, which filters invalid
    // indices/repeated vertices only (it includes zero-area but valid-index
    // triangles, even though the edge index was built from the active set).
    let mut active = vec![true; n_faces];
    for (f, t) in mesh.tris.iter().enumerate() {
        if f & 0x3fff == 0 {
            ctl.poll()?;
        }
        active[f] = t[0] != t[1]
            && t[1] != t[2]
            && t[0] != t[2]
            && (t[0] as usize) < n_verts
            && (t[1] as usize) < n_verts
            && (t[2] as usize) < n_verts;
    }
    let mut counts = vec![0u32; n_verts];
    for (f, t) in mesh.tris.iter().enumerate() {
        if f & 0x3fff == 0 {
            ctl.poll()?;
        }
        if !active[f] {
            continue;
        }
        for &v in t {
            counts[v as usize] += 1;
        }
    }
    let mut offs = vec![0u32; n_verts + 1];
    for i in 0..n_verts {
        offs[i + 1] = offs[i] + counts[i];
    }
    let mut vfaces = vec![0u32; offs[n_verts] as usize];
    let mut cursor = offs.clone();
    for (f, t) in mesh.tris.iter().enumerate() {
        if f & 0x3fff == 0 {
            ctl.poll()?;
        }
        if !active[f] {
            continue;
        }
        for &v in t {
            let c = cursor[v as usize] as usize;
            vfaces[c] = f as u32;
            cursor[v as usize] += 1;
        }
    }
    let mut visited = vec![0u32; n_faces];
    let mut stamp = 0u32;
    let mut queue: Vec<u32> = Vec::new();
    let mut nonmanifold_vertices = 0usize;
    let mut poll_counter = 0u32;
    for v in 0..n_verts {
        if v & 0x3ff == 0 {
            ctl.poll()?;
        }
        let start = offs[v] as usize;
        let end = offs[v + 1] as usize;
        if start == end {
            continue;
        }
        stamp = stamp.wrapping_add(1);
        if stamp == 0 {
            visited.fill(0);
            stamp = 1;
        }
        let mut fans = 0u32;
        for &f0 in &vfaces[start..end] {
            if visited[f0 as usize] == stamp {
                continue;
            }
            fans += 1;
            visited[f0 as usize] = stamp;
            queue.clear();
            queue.push(f0);
            let v_u32 = v as u32;
            while let Some(f) = queue.pop() {
                poll_counter = poll_counter.wrapping_add(1);
                if poll_counter & 0xfff == 0 {
                    ctl.poll()?;
                }
                let t = mesh.tris[f as usize];
                for slot in 0..3u32 {
                    let p = t[slot as usize];
                    let q = t[((slot + 1) % 3) as usize];
                    if p != v_u32 && q != v_u32 {
                        continue;
                    }
                    let gid = ei.face_edge_group[f as usize * 3 + slot as usize];
                    if gid == u32::MAX {
                        continue;
                    }
                    for r in ei.group(gid) {
                        let other = r.face;
                        if other == f || !active[other as usize] {
                            continue;
                        }
                        if visited[other as usize] != stamp {
                            visited[other as usize] = stamp;
                            queue.push(other);
                        }
                    }
                }
            }
            if fans == 2 {
                nonmanifold_vertices += 1;
            }
        }
    }
    ctl.poll()?;
    Ok(nonmanifold_vertices)
}

/// Cancellable equivalent of `fettle_geom::split_nonmanifold_vertices`.
/// Returns the same count as the geometry-crate function (vertices with
/// exactly two edge-connected fans).
pub(crate) fn split_nonmanifold_vertices_polled(
    mesh: &mut Mesh,
    ctl: &RepairControl<'_>,
) -> Result<usize, RepairStop> {
    ctl.poll()?;
    let n_verts = mesh.positions.len();
    let n_faces = mesh.tris.len();
    let mut active: Vec<bool> = Vec::with_capacity(n_faces);
    for (fi, t) in mesh.tris.iter().enumerate() {
        if fi & 0x3fff == 0 {
            ctl.poll()?;
        }
        active.push(
            t[0] != t[1]
                && t[1] != t[2]
                && t[0] != t[2]
                && (t[0] as usize) < n_verts
                && (t[1] as usize) < n_verts
                && (t[2] as usize) < n_verts,
        );
    }
    let edges = build_edges_masked(mesh, Some(&active));
    ctl.poll()?;
    let ei = EdgeIndex::from_sorted_edges(edges, n_faces);
    ctl.poll()?;

    let mut counts = vec![0u32; n_verts];
    for (f, t) in mesh.tris.iter().enumerate() {
        if f & 0x3fff == 0 {
            ctl.poll()?;
        }
        if !active[f] {
            continue;
        }
        for &v in t {
            counts[v as usize] += 1;
        }
    }
    let mut offs = vec![0u32; n_verts + 1];
    for i in 0..n_verts {
        offs[i + 1] = offs[i] + counts[i];
    }
    let mut vfaces = vec![0u32; offs[n_verts] as usize];
    let mut cursor = offs.clone();
    for (f, t) in mesh.tris.iter().enumerate() {
        if f & 0x3fff == 0 {
            ctl.poll()?;
        }
        if !active[f] {
            continue;
        }
        for &v in t {
            let c = cursor[v as usize] as usize;
            vfaces[c] = f as u32;
            cursor[v as usize] += 1;
        }
    }

    let mut visited = vec![0u32; n_faces];
    let mut stamp = 0u32;
    let mut queue: Vec<u32> = Vec::new();
    let mut fan_faces: Vec<u32> = Vec::new();
    let diag = mesh.bbox().diagonal().max(1e-12);
    let mut nonmanifold_vertices = 0usize;
    let mut new_vertices = 0usize;
    let mut assignments: Vec<(u32, u8, u32, u32)> = Vec::new();
    let mut new_positions: Vec<Vec3> = Vec::new();
    let mut poll_counter = 0u32;

    for v in 0..n_verts {
        if v & 0x3ff == 0 {
            ctl.poll()?;
        }
        let start = offs[v] as usize;
        let end = offs[v + 1] as usize;
        if start == end {
            continue;
        }
        stamp = stamp.wrapping_add(1);
        if stamp == 0 {
            visited.fill(0);
            stamp = 1;
        }
        let mut fans = 0u32;
        for &f0 in &vfaces[start..end] {
            if visited[f0 as usize] == stamp {
                continue;
            }
            fans += 1;
            fan_faces.clear();
            visited[f0 as usize] = stamp;
            queue.clear();
            queue.push(f0);
            let v_u32 = v as u32;
            while let Some(f) = queue.pop() {
                poll_counter = poll_counter.wrapping_add(1);
                if poll_counter & 0xfff == 0 {
                    ctl.poll()?;
                }
                fan_faces.push(f);
                let t = mesh.tris[f as usize];
                for slot in 0..3u32 {
                    let p = t[slot as usize];
                    let q = t[((slot + 1) % 3) as usize];
                    if p != v_u32 && q != v_u32 {
                        continue;
                    }
                    let gid = ei.face_edge_group[f as usize * 3 + slot as usize];
                    if gid == u32::MAX {
                        continue;
                    }
                    for r in ei.group(gid) {
                        let other = r.face;
                        if other == f || !active[other as usize] {
                            continue;
                        }
                        if visited[other as usize] != stamp {
                            visited[other as usize] = stamp;
                            queue.push(other);
                        }
                    }
                }
            }
            if fans > 1 {
                if fans == 2 {
                    nonmanifold_vertices += 1;
                }
                let new_v = (n_verts + new_vertices) as u32;
                let p_v = mesh.positions[v];
                let mut sum = Vec3::ZERO;
                let mut count = 0u32;
                for &f in &fan_faces {
                    for &vid in &mesh.tris[f as usize] {
                        if vid != v_u32 {
                            sum += mesh.positions[vid as usize];
                            count += 1;
                        }
                    }
                }
                let dir = if count > 0 {
                    let d = (sum / count as f64) - p_v;
                    if d.length_sq() > 0.0 {
                        d.normalized()
                    } else {
                        Vec3::new(1.0, 1.0, 1.0).normalized()
                    }
                } else {
                    Vec3::new(1.0, 1.0, 1.0).normalized()
                };
                let factor = 1.0 + 0.25 * new_vertices as f64;
                let new_pos = p_v + dir * (diag * 1e-4 * factor);
                new_vertices += 1;
                new_positions.push(new_pos);
                for &f in &fan_faces {
                    let t = mesh.tris[f as usize];
                    if let Some((slot, _)) = t.iter().enumerate().find(|(_, tv)| **tv == v_u32) {
                        assignments.push((f, slot as u8, v_u32, new_v));
                    }
                }
            }
        }
    }
    ctl.poll()?;
    if new_vertices == 0 {
        return Ok(nonmanifold_vertices);
    }
    let base = mesh.positions.len();
    for p in &new_positions {
        mesh.positions.push(*p);
    }
    debug_assert_eq!(mesh.positions.len(), base + new_vertices);
    for &(f, slot, _old, new_v) in &assignments {
        mesh.tris[f as usize][slot as usize] = new_v;
    }
    ctl.poll()?;
    Ok(nonmanifold_vertices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::{diagnose_welded, shapes::box_mesh, split_nonmanifold_vertices};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn polled_diagnostics_match_geometry_crate() {
        let mut a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        a.tris.remove(1);
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let want = diagnose_welded(&a);
        let got = diagnose_welded_polled(&a, &ctl).expect("not cancelled");
        assert_eq!(
            serde_json::to_value(&want).unwrap(),
            serde_json::to_value(&got).unwrap()
        );
        // A distinct-index zero-area triangle (degenerate) must also match.
        let mut deg = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mid = (deg.positions[0] + deg.positions[1]) * 0.5;
        let mi = deg.positions.len() as u32;
        deg.positions.push(mid);
        deg.tris.push([0, 1, mi]);
        let want = diagnose_welded(&deg);
        let got = diagnose_welded_polled(&deg, &ctl).expect("not cancelled");
        assert_eq!(
            serde_json::to_value(&want).unwrap(),
            serde_json::to_value(&got).unwrap()
        );
        // Bowtie split matches the geometry-crate implementation exactly.
        let b = box_mesh(Vec3::splat(10.0), Vec3::splat(10.0));
        let base = a.positions.len() as u32;
        a.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            a.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let mut geom_split = a.clone();
        let mut polled_split = a.clone();
        assert_eq!(
            split_nonmanifold_vertices(&mut geom_split),
            split_nonmanifold_vertices_polled(&mut polled_split, &ctl).unwrap()
        );
        assert_eq!(geom_split.tris, polled_split.tris);
        assert_eq!(geom_split.positions, polled_split.positions);
    }
}
