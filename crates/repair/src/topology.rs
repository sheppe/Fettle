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
use fettle_geom::diagnose::{DiagnoseOptions, SCALE_MAX_MM, SCALE_MIN_MM};
use fettle_geom::edge::EdgeIndex;
use fettle_geom::intersect::{TriangleIndex, count_self_intersections, tri_tri_intersect};
use fettle_geom::split_offset::{exact_key, f32_key};
use fettle_geom::{
    Diagnostics, Mesh, SplitOffsetIndex, Vec3, build_edges_masked, edge_summary,
    face_components_masked_with_edges, shell_nesting_for_components, vertex_components_masked,
};

/// Cancellable equivalent of `fettle_geom::diagnose_welded_with`.
pub(crate) fn diagnose_welded_polled(
    mesh: &Mesh,
    ctl: &RepairControl<'_>,
    opts: &DiagnoseOptions,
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

    let (ncomp, _comp_of) = vertex_components_masked(mesh, Some(&active));
    ctl.poll()?;
    d.shells = ncomp;
    let (n_edge, edge_comp_of) = face_components_masked_with_edges(mesh, Some(&active), &edges);
    let nesting = shell_nesting_for_components(mesh, Some(&active), &edge_comp_of, n_edge, &edges);
    ctl.poll()?;
    let mut inverted = 0usize;
    let mut total = 0.0;
    for shell in &nesting {
        // Same per-face /6 accumulation order as the geometry crate.
        total += shell.volume;
        if shell.inverted {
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

    if opts.check_self_intersections && n_tris <= opts.self_intersection_max_tris {
        ctl.poll()?;
        d.self_intersections =
            count_self_intersections(mesh, Some(&active), opts.self_intersection_max_pairs);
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
/// two edge-connected fans (the diagnostics definition). Optionally collects
/// the face indices incident to every vertex with more than one fan (used by
/// the seam-zone zone selector, D-F15-9).
struct FanScan {
    nonmanifold_vertices: usize,
    bowtie_faces: Vec<u32>,
}

fn scan_vertex_fans_polled(
    mesh: &Mesh,
    ei: EdgeIndex,
    ctl: &RepairControl<'_>,
    collect_bowtie_faces: bool,
) -> Result<FanScan, RepairStop> {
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
    let mut bowtie_faces: Vec<u32> = Vec::new();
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
        }
        if fans > 1 {
            if fans == 2 {
                nonmanifold_vertices += 1;
            }
            if collect_bowtie_faces {
                bowtie_faces.extend_from_slice(&vfaces[start..end]);
            }
        }
    }
    ctl.poll()?;
    if collect_bowtie_faces {
        bowtie_faces.sort_unstable();
        bowtie_faces.dedup();
    }
    Ok(FanScan {
        nonmanifold_vertices,
        bowtie_faces,
    })
}

fn count_vertex_fans_polled(
    mesh: &Mesh,
    ei: EdgeIndex,
    ctl: &RepairControl<'_>,
) -> Result<usize, RepairStop> {
    Ok(scan_vertex_fans_polled(mesh, ei, ctl, false)?.nonmanifold_vertices)
}

/// Face indices incident to any vertex with more than one edge-connected fan,
/// using the same fan traversal as the diagnostics/bowtie splitter.
pub(crate) fn bowtie_incident_faces_polled(
    mesh: &Mesh,
    ctl: &RepairControl<'_>,
) -> Result<Vec<u32>, RepairStop> {
    let n_verts = mesh.positions.len();
    let n_faces = mesh.tris.len();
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
    let edges = build_edges_masked(mesh, Some(&active));
    ctl.poll()?;
    let ei = EdgeIndex::from_sorted_edges(edges, n_faces);
    ctl.poll()?;
    Ok(scan_vertex_fans_polled(mesh, ei, ctl, true)?.bowtie_faces)
}

fn fan_inward_dir(mesh: &Mesh, fan: &[u32], v: u32, p_v: Vec3) -> Vec3 {
    let mut sum = Vec3::ZERO;
    let mut count = 0u32;
    for &f in fan {
        for &vid in &mesh.tris[f as usize] {
            if vid != v {
                sum += mesh.positions[vid as usize];
                count += 1;
            }
        }
    }
    if count > 0 {
        let d = (sum / count as f64) - p_v;
        if d.length_sq() > 0.0 {
            d.normalized()
        } else {
            Vec3::new(1.0, 1.0, 1.0).normalized()
        }
    } else {
        Vec3::new(1.0, 1.0, 1.0).normalized()
    }
}

fn tri_old_positions(mesh: &Mesh, t: [u32; 3]) -> Option<[Vec3; 3]> {
    Some([
        *mesh.positions.get(t[0] as usize)?,
        *mesh.positions.get(t[1] as usize)?,
        *mesh.positions.get(t[2] as usize)?,
    ])
}

fn tri_with_moved_vertex(mesh: &Mesh, t: [u32; 3], v: u32, new_pos: Vec3) -> Option<[Vec3; 3]> {
    let mut out = [Vec3::ZERO; 3];
    for (i, &vid) in t.iter().enumerate() {
        out[i] = if vid == v {
            new_pos
        } else {
            *mesh.positions.get(vid as usize)?
        };
    }
    Some(out)
}

/// True when the two faces share a vertex id other than the split vertex `v`
/// (those pairs remain vertex-adjacent after the split and the detector skips
/// them). Sharing only `v` becomes non-adjacent when one fan moves to a new id.
fn shares_non_v_vertex(a: [u32; 3], b: [u32; 3], v: u32) -> bool {
    a.iter()
        .any(|&x| x != v && (b[0] == x || b[1] == x || b[2] == x))
}

/// D-F14-4 candidate pair check: returns true when placing `placing` at
/// `candidate` introduces any intersecting face pair that did not already
/// exist in the pre-split mesh (by face-id pair). Pair validity is geometric
/// (`tri_tri_intersect`, shared-vertex skip) and covers:
/// - moved fan triangles against unrelated/stationary faces via the reusable
///   BVH (`pair_index`, active mask);
/// - against already-placed moved fans with their candidate positions;
/// - future moved fans are checked when their own placement is validated.
fn candidate_adds_pairs(
    mesh: &Mesh,
    pair_index: Option<&TriangleIndex>,
    v: u32,
    fans: &[Vec<u32>],
    placing: usize,
    placed: &[Vec3],
    candidate: Vec3,
) -> bool {
    for &fi in &fans[placing] {
        let old_t = mesh.tris[fi as usize];
        let Some(old_tri) = tri_old_positions(mesh, old_t) else {
            return true;
        };
        let Some(cand_tri) = tri_with_moved_vertex(mesh, old_t, v, candidate) else {
            return true;
        };
        if let Some(idx) = pair_index {
            let adds = idx.any_intersection_where(mesh, cand_tri, |fj| {
                if fj == fi {
                    return false;
                }
                let fj_fan = fans.iter().position(|fan| fan.contains(&fj));
                if let Some(gi) = fj_fan {
                    if gi == 0 {
                        let old_fj = mesh.tris[fj as usize];
                        if shares_non_v_vertex(old_t, old_fj, v) {
                            return false;
                        }
                        // Old fan-0 faces shared `v` with this moved face, so
                        // the pre-split detector skipped the pair. Any crossing
                        // now is a new pair (D-F14-4).
                        return true;
                    }
                    // Same fan (shares the moved new vertex) or already/future
                    // moved fans are handled separately below / when placed.
                    return false;
                }
                let old_fj = mesh.tris[fj as usize];
                if shares_non_v_vertex(old_t, old_fj, v) {
                    return false;
                }
                if old_fj.contains(&v) {
                    // Defensive: a v-incident face should belong to a fan.
                    return true;
                }
                let Some(old_fj_tri) = tri_old_positions(mesh, old_fj) else {
                    return true;
                };
                // Allowed iff the same face-id pair already crossed pre-split.
                !tri_tri_intersect(old_tri, old_fj_tri)
            });
            if adds {
                return true;
            }
        }
        for (j, pos) in placed.iter().enumerate() {
            for &fj in &fans[j + 1] {
                let old_fj = mesh.tris[fj as usize];
                if shares_non_v_vertex(old_t, old_fj, v) {
                    continue;
                }
                let Some(fj_tri) = tri_with_moved_vertex(mesh, old_fj, v, *pos) else {
                    return true;
                };
                if tri_tri_intersect(cand_tri, fj_tri) {
                    // Distinct moved fans no longer share a vertex; this pair
                    // was skipped pre-split due to shared `v`, so it is new.
                    return true;
                }
            }
        }
    }
    false
}

/// Cancellable equivalent of `fettle_geom::split_nonmanifold_vertices`.
/// Returns the number of non-manifold vertices actually split (all extra fans
/// placed with pair-safe offsets; a vertex with no safe candidate is left
/// unsplit so it remains counted by post diagnostics, D-F14-4).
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
    let mut first_fan: Vec<u32> = Vec::new();
    let diag = mesh.bbox().diagonal().max(1e-12);
    let mut split_vertices = 0usize;
    let mut new_vertices = 0usize;
    let mut assignments: Vec<(u32, u8, u32, u32)> = Vec::new();
    let mut new_positions: Vec<Vec3> = Vec::new();
    let mut split_offsets: Option<SplitOffsetIndex> = None;
    let mut pair_index: Option<TriangleIndex> = None;
    let mut pair_index_built = false;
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
        let v_u32 = v as u32;
        first_fan.clear();
        fan_faces.clear();
        let mut fans = 0u32;
        let mut vertex_fans: Vec<Vec<u32>> = Vec::new();
        for &f0 in &vfaces[start..end] {
            if visited[f0 as usize] == stamp {
                continue;
            }
            fans += 1;
            visited[f0 as usize] = stamp;
            queue.clear();
            queue.push(f0);
            fan_faces.clear();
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
            if fans == 1 {
                std::mem::swap(&mut first_fan, &mut fan_faces);
            } else {
                if fans == 2 {
                    vertex_fans.push(first_fan.clone());
                }
                vertex_fans.push(fan_faces.clone());
            }
        }
        if fans <= 1 {
            continue;
        }
        let fans_list = &vertex_fans;
        if !pair_index_built {
            ctl.poll()?;
            pair_index = TriangleIndex::build(mesh, Some(&active));
            pair_index_built = true;
            ctl.poll()?;
        }
        let pair_index_ref = pair_index.as_ref();
        let offsets =
            split_offsets.get_or_insert_with(|| SplitOffsetIndex::from_positions(&mesh.positions));
        let p_v = mesh.positions[v];
        let mut placed: Vec<Vec3> = Vec::new();
        let mut ok = true;
        for fan_idx in 1..fans_list.len() {
            ctl.poll()?;
            let fan = &fans_list[fan_idx];
            let dir = fan_inward_dir(mesh, fan, v_u32, p_v);
            let mut chosen: Option<Vec3> = None;
            for cand in offsets.candidate_offsets(p_v, dir, diag) {
                if placed
                    .iter()
                    .any(|q| f32_key(*q) == f32_key(cand) || exact_key(*q) == exact_key(cand))
                {
                    continue;
                }
                if candidate_adds_pairs(
                    mesh,
                    pair_index_ref,
                    v_u32,
                    fans_list,
                    fan_idx,
                    &placed,
                    cand,
                ) {
                    continue;
                }
                chosen = Some(cand);
                break;
            }
            match chosen {
                Some(cand) => placed.push(cand),
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok || placed.is_empty() {
            // D-F14-4: leave this vertex entirely unsplit when any moved fan
            // has no pair-safe durable placement; diagnostics count it as
            // residual (never commit a partial fan split).
            continue;
        }
        for (k, pos) in placed.iter().enumerate() {
            offsets.reserve(*pos);
            let new_v = (n_verts + new_vertices) as u32;
            new_vertices += 1;
            new_positions.push(*pos);
            for &f in &fans_list[k + 1] {
                let t = mesh.tris[f as usize];
                if let Some((slot, _)) = t.iter().enumerate().find(|(_, tv)| **tv == v_u32) {
                    assignments.push((f, slot as u8, v_u32, new_v));
                }
            }
        }
        split_vertices += 1;
    }
    ctl.poll()?;
    if new_vertices == 0 {
        return Ok(split_vertices);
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
    Ok(split_vertices)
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
        let got =
            diagnose_welded_polled(&a, &ctl, &DiagnoseOptions::default()).expect("not cancelled");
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
        let got =
            diagnose_welded_polled(&deg, &ctl, &DiagnoseOptions::default()).expect("not cancelled");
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

    #[test]
    fn bowtie_offsets_are_bounded_constant_and_stl_durable() {
        let mut mesh = Mesh::default();
        for (ox, oy, oz) in [
            (0.0, 0.0, 0.0),
            (10.0, 10.0, 10.0),
            (100.0, 0.0, 0.0),
            (110.0, 10.0, 10.0),
        ] {
            let b = box_mesh(Vec3::new(ox, oy, oz), Vec3::splat(10.0));
            let base = mesh.positions.len() as u32;
            mesh.positions.extend_from_slice(&b.positions);
            for t in b.tris {
                mesh.tris.push([t[0] + base, t[1] + base, t[2] + base]);
            }
        }
        let mut mesh = fettle_geom::weld_exact(&mesh).0;
        let diag = mesh.bbox().diagonal();
        let original_count = mesh.positions.len();
        let mut geom_split = mesh.clone();
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let n_geom = split_nonmanifold_vertices(&mut geom_split);
        let n_polled = split_nonmanifold_vertices_polled(&mut mesh, &ctl).unwrap();
        assert_eq!((n_geom, n_polled), (2, 2));
        assert_eq!(geom_split.positions, mesh.positions);
        assert_eq!(geom_split.tris, mesh.tris);
        assert_eq!(mesh.positions.len(), original_count + 2);
        let base_points = [Vec3::new(10.0, 10.0, 10.0), Vec3::new(110.0, 10.0, 10.0)];
        let mut lengths = Vec::new();
        for (i, base) in base_points.iter().enumerate() {
            let p = mesh.positions[original_count + i];
            let len = (p - *base).length();
            assert!(len > 0.0, "split copy must move");
            assert!(
                len <= diag * 1e-4 * 0.26,
                "offset {len} must be bounded near 0.25x base eps ({})",
                diag * 1e-4 * 0.25
            );
            assert_ne!(
                fettle_geom::split_offset::f32_key(p),
                fettle_geom::split_offset::f32_key(*base),
                "offset must survive binary-STL f32 rounding"
            );
            lengths.push(len);
        }
        assert!(
            (lengths[0] - lengths[1]).abs() < 1e-12,
            "offset must not grow with the number of split vertices: {lengths:?}"
        );
        // STL round-trip keeps the fans split and the mesh strict watertight.
        let bytes = fettle_io::stl::write_binary(&mesh);
        let (reread, _) = fettle_io::stl::read_ex(&bytes).unwrap();
        let (welded, _) = fettle_geom::weld_exact(&reread);
        let d = diagnose_welded(&welded);
        assert_eq!(d.non_manifold_vertices, 0, "split re-welded: {d:?}");
        assert!(fettle_geom::strict_watertight(&d), "{d:?}");
    }

    use fettle_geom::find_intersecting_pairs;
    use std::collections::BTreeSet;

    fn run_split(mesh: &Mesh) -> (Mesh, usize) {
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let mut out = mesh.clone();
        let n = split_nonmanifold_vertices_polled(&mut out, &ctl).unwrap();
        (out, n)
    }

    fn pair_set(mesh: &Mesh) -> BTreeSet<(u32, u32)> {
        find_intersecting_pairs(mesh, None, 100_000)
            .into_iter()
            .collect()
    }

    fn two_touching_boxes() -> Mesh {
        let mut mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::splat(10.0), Vec3::splat(10.0));
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            mesh.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        fettle_geom::weld_exact(&mesh).0
    }

    #[test]
    fn pair_validated_bowtie_split_clearance_succeeds_with_zero_pairs() {
        let mesh = two_touching_boxes();
        let pre_pairs = pair_set(&mesh);
        assert!(pre_pairs.is_empty(), "{pre_pairs:?}");
        let (out, split) = run_split(&mesh);
        assert_eq!(split, 1);
        assert_eq!(out.positions.len(), mesh.positions.len() + 1);
        assert!(pair_set(&out).is_empty());
        let d = diagnose_welded(&out);
        assert_eq!(d.non_manifold_vertices, 0, "{d:?}");
        assert!(fettle_geom::strict_watertight(&d), "{d:?}");
        // f32 STL durability of the accepted placement.
        let bytes = fettle_io::stl::write_binary(&out);
        let (reread, _) = fettle_io::stl::read_ex(&bytes).unwrap();
        let (welded, _) = fettle_geom::weld_exact(&reread);
        let dr = diagnose_welded(&welded);
        assert_eq!(dr.non_manifold_vertices, 0, "{dr:?}");
        assert!(fettle_geom::strict_watertight(&dr), "{dr:?}");
    }

    #[test]
    fn bowtie_split_rejects_candidate_crossing_a_nearby_wall() {
        // A closed wall cube inside the second box right where the first
        // ladder step lands: the candidate must be rejected (either a later
        // ladder step succeeds or the vertex stays unsplit), never adding a
        // pair.
        let mut mesh = two_touching_boxes();
        let wall = box_mesh(Vec3::new(10.0002, 10.0002, 10.0002), Vec3::splat(0.001));
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&wall.positions);
        for t in &wall.tris {
            mesh.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let pre_pairs = pair_set(&mesh);
        assert!(
            pre_pairs.is_empty(),
            "wall must not intersect pre-split: {pre_pairs:?}"
        );
        let (out, split) = run_split(&mesh);
        let post_pairs = pair_set(&out);
        assert!(
            post_pairs.is_subset(&pre_pairs),
            "new pairs: {post_pairs:?}"
        );
        assert!(post_pairs.is_empty());
        if split == 0 {
            assert_eq!(out.tris, mesh.tris);
            assert_eq!(out.positions, mesh.positions);
        } else {
            assert_eq!(split, 1);
            assert_eq!(out.positions.len(), mesh.positions.len() + 1);
            let base_p = *mesh
                .positions
                .iter()
                .find(|p| **p == Vec3::new(10.0, 10.0, 10.0))
                .unwrap();
            let moved = out.positions[mesh.positions.len()];
            let diag = 34.64101615137754_f64;
            let minimal = diag * 1e-4 * 0.25;
            let len = (moved - base_p).length();
            assert!(
                len > minimal * 1.5,
                "wall must have rejected the minimal step; got offset {len}"
            );
        }
    }

    #[test]
    fn bowtie_split_leaves_vertex_unsplit_when_all_candidates_cross_wall() {
        // Wall cube large enough that every ladder endpoint lies inside it;
        // all moved fan triangles cross the wall, so the vertex must stay
        // unsplit with identical topology/positions and no new pairs.
        let mut mesh = two_touching_boxes();
        let wall = box_mesh(Vec3::new(10.0001, 10.0001, 10.0001), Vec3::splat(0.03));
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&wall.positions);
        for t in &wall.tris {
            mesh.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let pre_pairs = pair_set(&mesh);
        assert!(pre_pairs.is_empty(), "{pre_pairs:?}");
        let (out, split) = run_split(&mesh);
        assert_eq!(split, 0, "all candidates must be rejected");
        assert_eq!(out.positions, mesh.positions);
        assert_eq!(out.tris, mesh.tris);
        assert_eq!(pair_set(&out), pre_pairs);
        let d = diagnose_welded(&out);
        assert_eq!(
            d.non_manifold_vertices, 1,
            "vertex must remain residual: {d:?}"
        );
    }

    #[test]
    fn bowtie_split_preserves_existing_pairs_and_adds_none() {
        let mut mesh = two_touching_boxes();
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&[
            Vec3::new(50.0, 50.0, 50.0),
            Vec3::new(52.0, 50.0, 50.0),
            Vec3::new(50.0, 52.0, 50.0),
            Vec3::new(51.2, 50.3, 49.0),
            Vec3::new(51.2, 50.3, 51.0),
            Vec3::new(52.0, 50.3, 50.0),
        ]);
        mesh.tris.push([base, base + 1, base + 2]);
        mesh.tris.push([base + 3, base + 4, base + 5]);
        let pre_pairs = pair_set(&mesh);
        assert_eq!(pre_pairs.len(), 1, "fixture must have one pre pair");
        let (out, split) = run_split(&mesh);
        assert_eq!(split, 1);
        let post_pairs = pair_set(&out);
        assert!(
            post_pairs.is_subset(&pre_pairs),
            "new pairs introduced: {:?}",
            post_pairs.difference(&pre_pairs).collect::<Vec<_>>()
        );
        assert!(post_pairs.len() <= pre_pairs.len());
        // No intersecting pair references the newly created split vertex id
        // (the fixture's pre pair is far from the bowtie); more generally the
        // checked predicate is post face-pair set ⊆ pre face-pair set.
        let new_ids: BTreeSet<u32> =
            (mesh.positions.len() as u32..out.positions.len() as u32).collect();
        for &(fi, fj) in &post_pairs {
            for v in [fi, fj] {
                let t = out.tris[v as usize];
                assert!(
                    !t.iter().any(|id| new_ids.contains(id)),
                    "pair ({fi},{fj}) references a new split vertex: {t:?}"
                );
            }
        }
    }

    #[test]
    fn bowtie_split_three_fan_vertex_creates_two_clean_copies() {
        // Three closed tetrahedra meeting only at the origin (three disjoint
        // octants): a 3-fan vertex must become three independent manifold
        // copies with no intersecting pairs.
        let origin = Vec3::ZERO;
        let groups: [[Vec3; 3]; 3] = [
            [
                Vec3::new(1.0, 0.2, 0.2),
                Vec3::new(0.2, 1.0, 0.2),
                Vec3::new(0.2, 0.2, 1.0),
            ],
            [
                Vec3::new(-1.0, -0.2, 0.2),
                Vec3::new(-0.2, -1.0, 0.2),
                Vec3::new(-0.2, -0.2, 1.0),
            ],
            [
                Vec3::new(1.0, -0.2, -0.2),
                Vec3::new(0.2, -1.0, -0.2),
                Vec3::new(0.2, -0.2, -1.0),
            ],
        ];
        let mut mesh = Mesh {
            positions: vec![origin],
            tris: Vec::new(),
        };
        let mut tetra_face_ranges = Vec::new();
        for g in groups {
            let a = mesh.positions.len() as u32;
            mesh.positions.extend_from_slice(&g);
            let local = [0u32, a, a + 1, a + 2];
            let mut local_tris = [[0u32, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
            let vol = |tris: &[[u32; 3]]| -> f64 {
                tris.iter()
                    .map(|t| {
                        mesh.positions[local[t[0] as usize] as usize].dot(
                            mesh.positions[local[t[1] as usize] as usize]
                                .cross(mesh.positions[local[t[2] as usize] as usize]),
                        ) / 6.0
                    })
                    .sum()
            };
            if vol(&local_tris) < 0.0 {
                for t in &mut local_tris {
                    t.swap(1, 2);
                }
            }
            let start = mesh.tris.len();
            for t in local_tris {
                mesh.tris.push([
                    local[t[0] as usize],
                    local[t[1] as usize],
                    local[t[2] as usize],
                ]);
            }
            tetra_face_ranges.push((start, start + 4));
        }
        let pre_pairs = pair_set(&mesh);
        assert!(pre_pairs.is_empty(), "{pre_pairs:?}");
        let (out, split) = run_split(&mesh);
        assert_eq!(split, 1, "one 3-fan vertex actually split");
        assert_eq!(out.positions.len(), mesh.positions.len() + 2);
        assert!(pair_set(&out).is_empty());
        let mut corners = BTreeSet::new();
        for (start, _end) in tetra_face_ranges {
            // First three faces of each oriented tetra are the p-incident
            // faces; their vertex-set intersection is the corner copy.
            let s0: BTreeSet<u32> = out.tris[start].into_iter().collect();
            let s1: BTreeSet<u32> = out.tris[start + 1].into_iter().collect();
            let s2: BTreeSet<u32> = out.tris[start + 2].into_iter().collect();
            let common: Vec<u32> = s0
                .intersection(&s1)
                .copied()
                .filter(|v| s2.contains(v))
                .collect();
            assert_eq!(common.len(), 1);
            corners.insert(common[0]);
        }
        assert_eq!(
            corners.len(),
            3,
            "three fans need three distinct corner copies"
        );
        let d = diagnose_welded(&out);
        assert_eq!(d.non_manifold_vertices, 0);
        assert!(fettle_geom::strict_watertight(&d), "{d:?}");
    }
}
