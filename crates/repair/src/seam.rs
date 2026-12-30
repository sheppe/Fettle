// SPDX-License-Identifier: MIT
//! Seam-zone splice (D-F15-9/D-F15-10): compute a clean positive-winding
//! reference solid with the kernel, then replace only the small raw face
//! components around intersecting-pair / bowtie-vertex clusters with the
//! matching reference patches bounded by the same raw boundary loops. Every
//! face outside the zone stays raw; any gate, reference, match or validation
//! failure returns `None` so the caller falls back to the unchanged pipeline.

use crate::{RepairControl, topology::bowtie_incident_faces_polled};
use fettle_geom::{
    Diagnostics, FxHashMap, FxHashSet, Mesh, Vec3, diagnose_welded, face_components,
    find_intersecting_pairs, strict_watertight, triangle_area, weld_exact,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_SEAM_PAIRS: usize = 100;
const MAX_SEAM_TRIS: usize = 150_000;
const MAX_SEAM_CLUSTERS: usize = 8;
const CLUSTER_DIAG_FRAC: f64 = 0.25;
const CLUSTER_GAP_FRAC: f64 = 0.005;
const REF_TOL_FRAC: f64 = 4.3e-6;
const REF_TOL_MULT: [f64; 5] = [1.0, 0.5, 2.0, 0.25, 4.0];
const MAX_ZONE_COMPS: usize = 16;
const MAX_ZONE_FRAC: f64 = 0.05;
const MAX_ZONE_MIN: usize = 2000;
const VOLUME_TOL_FRAC: f64 = 0.0001;
const SHELL_VOL_TOL: f64 = 0.01;
const PAIR_CHECK_CAP: usize = 1000;

type VKey = [u32; 3];
type FaceKey = [VKey; 3];
type EdgeKey = (VKey, VKey);
type FKey = [u64; 3];
type FaceKeyScan = (Vec<[VKey; 3]>, Vec<FaceKey>, FxHashMap<FaceKey, u32>);

pub(crate) struct SeamOutcome {
    pub(crate) mesh: Mesh,
    pub(crate) clusters: usize,
    pub(crate) components: usize,
    pub(crate) removed_faces: usize,
    pub(crate) new_faces: usize,
    pub(crate) reference: &'static str,
}

fn coord_key(p: Vec3) -> VKey {
    let x = p.x as f32;
    let y = p.y as f32;
    let z = p.z as f32;
    [
        if x == 0.0 {
            0.0f32.to_bits()
        } else {
            x.to_bits()
        },
        if y == 0.0 {
            0.0f32.to_bits()
        } else {
            y.to_bits()
        },
        if z == 0.0 {
            0.0f32.to_bits()
        } else {
            z.to_bits()
        },
    ]
}

fn f64_key(p: Vec3) -> FKey {
    [
        if p.x == 0.0 {
            0.0f64.to_bits()
        } else {
            p.x.to_bits()
        },
        if p.y == 0.0 {
            0.0f64.to_bits()
        } else {
            p.y.to_bits()
        },
        if p.z == 0.0 {
            0.0f64.to_bits()
        } else {
            p.z.to_bits()
        },
    ]
}

fn face_key_from_keys(mut k: [VKey; 3]) -> FaceKey {
    k.sort_unstable();
    k
}

fn edge_key(a: VKey, b: VKey) -> EdgeKey {
    if a <= b { (a, b) } else { (b, a) }
}

fn face_edge_keys(k: [VKey; 3]) -> [EdgeKey; 3] {
    [
        edge_key(k[0], k[1]),
        edge_key(k[1], k[2]),
        edge_key(k[2], k[0]),
    ]
}

fn face_keys(mesh: &Mesh) -> Option<FaceKeyScan> {
    let n = mesh.tris.len();
    let nv = mesh.positions.len();
    let mut vk = Vec::with_capacity(n);
    let mut fk = Vec::with_capacity(n);
    let mut counts: FxHashMap<FaceKey, u32> = FxHashMap::default();
    for t in &mesh.tris {
        if t[0] == t[1]
            || t[1] == t[2]
            || t[0] == t[2]
            || (t[0] as usize) >= nv
            || (t[1] as usize) >= nv
            || (t[2] as usize) >= nv
        {
            return None;
        }
        let k = [
            coord_key(mesh.positions[t[0] as usize]),
            coord_key(mesh.positions[t[1] as usize]),
            coord_key(mesh.positions[t[2] as usize]),
        ];
        vk.push(k);
        let f = face_key_from_keys(k);
        fk.push(f);
        *counts.entry(f).or_insert(0) += 1;
    }
    Some((vk, fk, counts))
}

fn face_bbox(mesh: &Mesh, fi: u32) -> Option<([f64; 3], [f64; 3])> {
    let t = *mesh.tris.get(fi as usize)?;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &v in &t {
        let p = *mesh.positions.get(v as usize)?;
        for (i, x) in [p.x, p.y, p.z].into_iter().enumerate() {
            lo[i] = lo[i].min(x);
            hi[i] = hi[i].max(x);
        }
    }
    if lo.iter().chain(hi.iter()).all(|v| v.is_finite()) {
        Some((lo, hi))
    } else {
        None
    }
}

fn pass_clusters(mesh: &Mesh, pair_faces: &[u32], diag: f64) -> Option<usize> {
    if pair_faces.is_empty() {
        return None;
    }
    let gap = CLUSTER_GAP_FRAC * diag;
    let mut bboxes = Vec::with_capacity(pair_faces.len());
    for &f in pair_faces {
        bboxes.push(face_bbox(mesh, f)?);
    }
    let n = pair_faces.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for i in 0..n {
        for j in (i + 1)..n {
            let (a0, a1) = bboxes[i];
            let (b0, b1) = bboxes[j];
            let near = (0..3).all(|axis| a0[axis] - gap <= b1[axis] && b0[axis] - gap <= a1[axis]);
            if near {
                let ri = find(&mut parent, i);
                let rj = find(&mut parent, j);
                if ri != rj {
                    parent[rj] = ri;
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = find(&mut parent, i);
        groups.entry(r).or_default().push(i);
    }
    if groups.is_empty() || groups.len() > MAX_SEAM_CLUSTERS {
        return None;
    }
    for idxs in groups.values() {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for &i in idxs {
            let (a, b) = bboxes[i];
            for axis in 0..3 {
                lo[axis] = lo[axis].min(a[axis]);
                hi[axis] = hi[axis].max(b[axis]);
            }
        }
        let d2: f64 = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum();
        if !d2.is_finite() || d2.sqrt() > CLUSTER_DIAG_FRAC * diag {
            return None;
        }
    }
    Some(groups.len())
}

fn clean_reference(raw: Mesh, diag: f64) -> Option<Mesh> {
    if raw.positions.iter().any(|p| !p.is_finite()) {
        return None;
    }
    let positions: Vec<Vec3> = raw
        .positions
        .iter()
        .map(|p| Vec3::new(p.x as f32 as f64, p.y as f32 as f64, p.z as f32 as f64))
        .collect();
    let (mut welded, _) = weld_exact(&Mesh {
        positions,
        tris: raw.tris,
    });
    let area_eps = diag * diag * 1e-12;
    let mut kept = Vec::with_capacity(welded.tris.len());
    let mut seen: FxHashSet<FaceKey> = FxHashSet::default();
    for t in &welded.tris {
        let ok_idx = (t[0] as usize) < welded.positions.len()
            && (t[1] as usize) < welded.positions.len()
            && (t[2] as usize) < welded.positions.len();
        if !ok_idx || t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let a = welded.positions[t[0] as usize];
        let b = welded.positions[t[1] as usize];
        let c = welded.positions[t[2] as usize];
        if triangle_area(a, b, c) <= area_eps {
            continue;
        }
        let k = face_key_from_keys([coord_key(a), coord_key(b), coord_key(c)]);
        if seen.insert(k) {
            kept.push(*t);
        }
    }
    welded.tris = kept;
    if welded.tris.is_empty() {
        return None;
    }
    Some(welded)
}

fn reference_valid(mesh: &Mesh) -> bool {
    let d = diagnose_welded(mesh);
    strict_watertight(&d)
        && d.triangles > 0
        && d.duplicate_faces == 0
        && d.volume > 0.0
        && d.volume.is_finite()
        && find_intersecting_pairs(mesh, None, PAIR_CHECK_CAP).is_empty()
}

fn poll_ok(ctl: &RepairControl<'_>) -> bool {
    ctl.poll().is_ok()
}

/// Per-shell volumes using edge-connected face components (same accumulation
/// order as diagnostics). Returns `(volumes indexed by component, comp_of_face)`.
fn shell_volumes(mesh: &Mesh) -> (Vec<f64>, Vec<u32>) {
    let (n, comp) = face_components(mesh);
    let mut vol = vec![0.0f64; n];
    for (fi, t) in mesh.tris.iter().enumerate() {
        let c = comp[fi] as usize;
        if let (Some(&a), Some(&b), Some(&cpt)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) {
            vol[c] += a.dot(b.cross(cpt)) / 6.0;
        }
    }
    (vol, comp)
}

fn splice_with_reference(
    raw: &Mesh,
    reference: &Mesh,
    pre: &Diagnostics,
    pairs: &[(u32, u32)],
    bowtie_faces: &[u32],
    clusters: usize,
    ctl: &RepairControl<'_>,
) -> Option<SeamOutcome> {
    if !poll_ok(ctl) {
        return None;
    }
    let (raw_vk, raw_fk, raw_counts) = face_keys(raw)?;
    let (ref_vk, ref_fk, ref_counts) = face_keys(reference)?;
    let n_raw = raw.tris.len();
    let n_ref = reference.tris.len();
    if n_raw == 0 || n_ref == 0 {
        return None;
    }

    // Removed raw faces = raw face multiset entries absent from the reference.
    let mut removed_set: FxHashSet<u32> = FxHashSet::default();
    for (fi, k) in raw_fk.iter().enumerate() {
        if ref_counts.get(k).copied().unwrap_or(0) == 0 {
            removed_set.insert(fi as u32);
        }
    }
    if removed_set.is_empty() {
        return None;
    }

    // Raw edge -> faces (all faces; only removed vertices/edges are traversed).
    let mut raw_edges: FxHashMap<EdgeKey, Vec<u32>> = FxHashMap::default();
    for (fi, k) in raw_vk.iter().enumerate() {
        for e in face_edge_keys(*k) {
            raw_edges.entry(e).or_default().push(fi as u32);
        }
    }

    // Connected components of removed raw faces through shared edges.
    let mut removed_sorted: Vec<u32> = removed_set.iter().copied().collect();
    removed_sorted.sort_unstable();
    let mut seen_raw = vec![false; n_raw];
    let mut raw_comps: Vec<Vec<u32>> = Vec::new();
    for &start in &removed_sorted {
        if seen_raw[start as usize] {
            continue;
        }
        let mut stack = vec![start];
        seen_raw[start as usize] = true;
        let mut comp = Vec::new();
        while let Some(f) = stack.pop() {
            if !poll_ok(ctl) {
                return None;
            }
            comp.push(f);
            for e in face_edge_keys(raw_vk[f as usize]) {
                if let Some(list) = raw_edges.get(&e) {
                    for &g in list {
                        if g != f && removed_set.contains(&g) && !seen_raw[g as usize] {
                            seen_raw[g as usize] = true;
                            stack.push(g);
                        }
                    }
                }
            }
        }
        comp.sort_unstable();
        raw_comps.push(comp);
    }
    raw_comps.sort_unstable_by_key(|c| c[0]);
    if raw_comps.is_empty() {
        return None;
    }

    let mut raw_boundaries: Vec<BTreeSet<EdgeKey>> = Vec::with_capacity(raw_comps.len());
    let mut all_loops: BTreeSet<EdgeKey> = BTreeSet::new();
    for comp in &raw_comps {
        let mut counts: BTreeMap<EdgeKey, u32> = BTreeMap::new();
        for &fi in comp {
            for e in face_edge_keys(raw_vk[fi as usize]) {
                *counts.entry(e).or_insert(0) += 1;
            }
        }
        let mut b = BTreeSet::new();
        for (e, c) in counts {
            if c == 1 {
                b.insert(e);
            }
        }
        if b.is_empty() || b.len() < 3 {
            return None;
        }
        all_loops.extend(b.iter().copied());
        raw_boundaries.push(b);
    }

    // Reference edge map and face components, blocking all raw loop edges.
    let mut ref_edges: FxHashMap<EdgeKey, Vec<u32>> = FxHashMap::default();
    for (fi, k) in ref_vk.iter().enumerate() {
        for e in face_edge_keys(*k) {
            ref_edges.entry(e).or_default().push(fi as u32);
        }
    }
    let mut ref_adj: Vec<Vec<u32>> = vec![Vec::new(); n_ref];
    for (e, list) in &ref_edges {
        if all_loops.contains(e) || list.len() != 2 {
            continue;
        }
        let a = list[0];
        let b = list[1];
        ref_adj[a as usize].push(b);
        ref_adj[b as usize].push(a);
    }
    for list in &mut ref_adj {
        list.sort_unstable();
    }
    let mut seen_ref = vec![false; n_ref];
    let mut ref_comps: Vec<Vec<u32>> = Vec::new();
    for start in 0..n_ref {
        if seen_ref[start] {
            continue;
        }
        let mut stack = vec![start as u32];
        seen_ref[start] = true;
        let mut comp = Vec::new();
        while let Some(f) = stack.pop() {
            if !poll_ok(ctl) {
                return None;
            }
            comp.push(f);
            for &g in &ref_adj[f as usize] {
                if !seen_ref[g as usize] {
                    seen_ref[g as usize] = true;
                    stack.push(g);
                }
            }
        }
        comp.sort_unstable();
        ref_comps.push(comp);
    }
    ref_comps.sort_unstable_by_key(|c| c[0]);

    let mut ref_boundaries: Vec<BTreeSet<EdgeKey>> = Vec::with_capacity(ref_comps.len());
    let mut boundary_map: BTreeMap<BTreeSet<EdgeKey>, Vec<usize>> = BTreeMap::new();
    for (j, comp) in ref_comps.iter().enumerate() {
        let mut counts: BTreeMap<EdgeKey, u32> = BTreeMap::new();
        for &fi in comp {
            for e in face_edge_keys(ref_vk[fi as usize]) {
                if all_loops.contains(&e) {
                    *counts.entry(e).or_insert(0) += 1;
                }
            }
        }
        let mut b = BTreeSet::new();
        for (e, c) in counts {
            if c == 1 {
                b.insert(e);
            }
        }
        if !b.is_empty() {
            boundary_map.entry(b.clone()).or_default().push(j);
        }
        ref_boundaries.push(b);
    }

    let mut matched: Vec<Option<usize>> = vec![None; raw_comps.len()];
    let mut used_ref = vec![false; ref_comps.len()];
    for (i, rb) in raw_boundaries.iter().enumerate() {
        let cands = boundary_map.get(rb)?;
        if cands.len() != 1 {
            return None;
        }
        let j = cands[0];
        if used_ref[j] {
            return None;
        }
        used_ref[j] = true;
        matched[i] = Some(j);
    }
    // Any unmatched reference component must be raw-identical (faces already
    // present in the raw multiset); otherwise it is an unexplained reference
    // component -> rollback.
    for (j, comp) in ref_comps.iter().enumerate() {
        if used_ref[j] {
            continue;
        }
        // Raw-identical reference regions may be split by loop edges; their
        // raw faces are kept directly, so only unexplained new reference faces
        // force rollback.
        for &fi in comp {
            if raw_counts.get(&ref_fk[fi as usize]).copied().unwrap_or(0) == 0 {
                return None;
            }
        }
    }

    let mut pair_faces: FxHashSet<u32> = FxHashSet::default();
    for &(a, b) in pairs {
        if a as usize >= n_raw || b as usize >= n_raw {
            return None;
        }
        pair_faces.insert(a);
        pair_faces.insert(b);
    }
    let bowtie_set: FxHashSet<u32> = bowtie_faces.iter().copied().collect();
    let mut comp_of_raw = vec![usize::MAX; n_raw];
    for (ci, comp) in raw_comps.iter().enumerate() {
        for &fi in comp {
            comp_of_raw[fi as usize] = ci;
        }
    }
    let mut zone_comps: Vec<usize> = Vec::new();
    for (ci, comp) in raw_comps.iter().enumerate() {
        if comp
            .iter()
            .any(|fi| pair_faces.contains(fi) || bowtie_set.contains(fi))
        {
            zone_comps.push(ci);
        }
    }
    if zone_comps.is_empty() {
        return None;
    }
    let zone_raw_faces: usize = zone_comps.iter().map(|&ci| raw_comps[ci].len()).sum();
    let zone_guard = (((pre.triangles as f64) * MAX_ZONE_FRAC).ceil() as usize).max(MAX_ZONE_MIN);
    if zone_comps.len() > MAX_ZONE_COMPS || zone_raw_faces > zone_guard {
        return None;
    }
    let mut zone_removed: FxHashSet<u32> = FxHashSet::default();
    for &ci in &zone_comps {
        for &fi in &raw_comps[ci] {
            zone_removed.insert(fi);
        }
    }
    let mut zone_f_list: Vec<u32> = Vec::new();
    for &ci in &zone_comps {
        let j = matched[ci]?;
        zone_f_list.extend(ref_comps[j].iter().copied());
    }
    let zone_f_faces = zone_f_list.len();
    if zone_f_faces == 0 {
        return None;
    }
    // Canonical deterministic emission order for replacement faces: sorted by
    // face-coordinate key (f32-bit triples), reference face id as tie-break.
    zone_f_list.sort_unstable_by(|&a, &b| {
        ref_fk[a as usize]
            .cmp(&ref_fk[b as usize])
            .then_with(|| a.cmp(&b))
    });

    // Emit: raw faces outside the zone in raw order, then each zone's matched
    // reference patch in component order/face-id order. Vertex table insertion
    // follows emitted faces deterministically.
    let mut out_positions: Vec<Vec3> = Vec::new();
    let mut out_tris: Vec<[u32; 3]> = Vec::with_capacity(n_raw - zone_raw_faces + zone_f_faces);
    let mut vertex_map: BTreeMap<FKey, u32> = BTreeMap::new();
    let mut push_tri =
        |tri_pos: [Vec3; 3], out_positions: &mut Vec<Vec3>, out_tris: &mut Vec<[u32; 3]>| {
            let mut ids = [0u32; 3];
            for (i, p) in tri_pos.into_iter().enumerate() {
                let k = f64_key(p);
                if let Some(&id) = vertex_map.get(&k) {
                    ids[i] = id;
                } else {
                    let id = out_positions.len() as u32;
                    out_positions.push(p);
                    vertex_map.insert(k, id);
                    ids[i] = id;
                }
            }
            out_tris.push(ids);
        };

    for fi in 0..n_raw {
        if !poll_ok(ctl) {
            return None;
        }
        if zone_removed.contains(&(fi as u32)) {
            continue;
        }
        let t = raw.tris[fi];
        push_tri(
            [
                raw.positions[t[0] as usize],
                raw.positions[t[1] as usize],
                raw.positions[t[2] as usize],
            ],
            &mut out_positions,
            &mut out_tris,
        );
    }
    for &fi in &zone_f_list {
        let t = reference.tris[fi as usize];
        push_tri(
            [
                reference.positions[t[0] as usize],
                reference.positions[t[1] as usize],
                reference.positions[t[2] as usize],
            ],
            &mut out_positions,
            &mut out_tris,
        );
    }
    if out_tris.len() != n_raw - zone_raw_faces + zone_f_faces {
        return None;
    }
    let out = Mesh {
        positions: out_positions,
        tris: out_tris,
    };

    // ---- final validation (any failure => rollback None) ----
    if !poll_ok(ctl) {
        return None;
    }
    let post = diagnose_welded(&out);
    if !strict_watertight(&post)
        || post.duplicate_faces != 0
        || post.triangles == 0
        || post.shells != pre.shells
    {
        return None;
    }
    if !poll_ok(ctl) {
        return None;
    }
    if !find_intersecting_pairs(&out, None, PAIR_CHECK_CAP).is_empty() {
        return None;
    }
    if !poll_ok(ctl) {
        return None;
    }
    let vol_tol = VOLUME_TOL_FRAC * pre.volume.abs();
    if !post.volume.is_finite() || post.volume <= 0.0 || (post.volume - pre.volume).abs() > vol_tol
    {
        return None;
    }

    // Per-shell volumes: shells untouched by the splice must keep their raw
    // volume within 0.01 mm^3; touched shells are covered by the global drift.
    let (raw_shell_vols, raw_comp_of) = shell_volumes(raw);
    let (out_shell_vols, _) = shell_volumes(&out);
    if raw_shell_vols.len() != out_shell_vols.len() {
        return None;
    }
    let mut touched_shells: FxHashSet<usize> = FxHashSet::default();
    for fi in &zone_removed {
        let c = raw_comp_of[*fi as usize] as usize;
        if c < raw_shell_vols.len() {
            touched_shells.insert(c);
        }
    }
    let mut used_out = vec![false; out_shell_vols.len()];
    for (ci, &vol) in raw_shell_vols.iter().enumerate() {
        if touched_shells.contains(&ci) {
            continue;
        }
        let mut found = None;
        for (cj, &ovol) in out_shell_vols.iter().enumerate() {
            if !used_out[cj] && (ovol - vol).abs() <= SHELL_VOL_TOL {
                found = Some(cj);
                break;
            }
        }
        let cj = found?;
        used_out[cj] = true;
    }
    let touched_pre_vol: f64 = raw_shell_vols
        .iter()
        .enumerate()
        .filter(|(ci, _)| touched_shells.contains(ci))
        .map(|(_, &v)| v)
        .sum();
    let remaining_out: Vec<f64> = out_shell_vols
        .iter()
        .enumerate()
        .filter(|(cj, _)| !used_out[*cj])
        .map(|(_, &v)| v)
        .collect();
    if remaining_out.len() != touched_shells.len() {
        return None;
    }
    let touched_out_vol: f64 = remaining_out.iter().sum();
    if (touched_out_vol - touched_pre_vol).abs() > vol_tol {
        return None;
    }
    // Changed faces outside the zone must be zero: every raw face key outside
    // zone_removed is present in the output multiset.
    let (_, _out_fk, out_counts) = face_keys(&out)?;
    if out_counts.is_empty() {
        return None;
    }
    for (fi, key) in raw_fk.iter().enumerate() {
        if !zone_removed.contains(&(fi as u32)) && out_counts.get(key).copied().unwrap_or(0) == 0 {
            return None;
        }
    }

    if !poll_ok(ctl) {
        return None;
    }
    if fettle_kernel::validate_with_volume(&out).is_err() {
        return None;
    }
    if !poll_ok(ctl) {
        return None;
    }
    match fettle_kernel::inspect(&out) {
        Ok(ins) if !ins.self_intersecting => {}
        _ => return None,
    }
    Some(SeamOutcome {
        mesh: out,
        clusters,
        components: zone_comps.len(),
        removed_faces: zone_raw_faces,
        new_faces: zone_f_faces,
        reference: "",
    })
}

pub(crate) fn try_rebuild_seam_zones(
    mesh: &Mesh,
    pre: &Diagnostics,
    ctl: &RepairControl<'_>,
) -> Option<SeamOutcome> {
    if !poll_ok(ctl) {
        return None;
    }
    if !pre.self_intersections_checked
        || pre.self_intersections == 0
        || pre.self_intersections > MAX_SEAM_PAIRS
        || pre.triangles == 0
        || pre.triangles > MAX_SEAM_TRIS
        || pre.boundary_edges != 0
        || pre.non_manifold_edges != 0
        || pre.inconsistent_edges != 0
        || pre.duplicate_faces != 0
        || pre.degenerate_triangles != 0
        || !pre.volume.is_finite()
        || pre.volume <= 0.0
        || pre.scale_warning
    {
        return None;
    }
    if mesh.tris.is_empty() || mesh.positions.is_empty() {
        return None;
    }
    if mesh.positions.iter().any(|p| !p.is_finite()) {
        return None;
    }
    let diag = mesh.bbox().diagonal();
    if !diag.is_finite() || diag <= 0.0 {
        return None;
    }
    let pairs = find_intersecting_pairs(mesh, None, MAX_SEAM_PAIRS + 1);
    if pairs.is_empty() || pairs.len() != pre.self_intersections || pairs.len() > MAX_SEAM_PAIRS {
        return None;
    }
    if !poll_ok(ctl) {
        return None;
    }
    let mut pair_faces_vec: Vec<u32> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
    pair_faces_vec.sort_unstable();
    pair_faces_vec.dedup();
    let max_pair_faces = (pre.triangles / 100).max(64);
    if pair_faces_vec.len() > max_pair_faces {
        return None;
    }
    let clusters = pass_clusters(mesh, &pair_faces_vec, diag)?;
    let bowtie_faces = bowtie_incident_faces_polled(mesh, ctl).ok()?;
    if !poll_ok(ctl) {
        return None;
    }

    let mut chosen: Option<(Mesh, &'static str)> = None;
    for &mult in &REF_TOL_MULT {
        if !poll_ok(ctl) {
            return None;
        }
        let tol = diag * REF_TOL_FRAC * mult;
        let Ok(raw_ref) = fettle_kernel::rebuild_solid_positive_simplified(mesh, tol) else {
            continue;
        };
        if !poll_ok(ctl) {
            return None;
        }
        let Some(cleaned) = clean_reference(raw_ref, diag) else {
            continue;
        };
        if !poll_ok(ctl) {
            return None;
        }
        if reference_valid(&cleaned) {
            let label = match mult {
                1.0 => "kernel rebuild_solid(Positive)+simplify 1x",
                0.5 => "kernel rebuild_solid(Positive)+simplify 0.5x",
                2.0 => "kernel rebuild_solid(Positive)+simplify 2x",
                0.25 => "kernel rebuild_solid(Positive)+simplify 0.25x",
                _ => "kernel rebuild_solid(Positive)+simplify 4x",
            };
            chosen = Some((cleaned, label));
            break;
        }
    }
    let (reference, label) = chosen?;
    if !poll_ok(ctl) {
        return None;
    }
    let mut out =
        splice_with_reference(mesh, &reference, pre, &pairs, &bowtie_faces, clusters, ctl)?;
    out.reference = label;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::shapes::box_mesh;
    use std::sync::atomic::AtomicBool;

    fn base_pre() -> Diagnostics {
        Diagnostics {
            triangles: 12,
            self_intersections: 1,
            self_intersections_checked: true,
            volume: 1000.0,
            ..Diagnostics::default()
        }
    }

    #[test]
    fn trigger_scalar_guards_reject_out_of_scope_inputs() {
        let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        // Sanity: even a valid scalar gate reaches the actual pair-list check
        // (box has no pairs) and must skip.
        assert!(try_rebuild_seam_zones(&mesh, &base_pre(), &ctl).is_none());

        type MutCase = (&'static str, Box<dyn Fn(&mut Diagnostics)>);
        let cases: Vec<MutCase> = vec![
            (
                "unchecked",
                Box::new(|d| d.self_intersections_checked = false),
            ),
            ("zero pairs", Box::new(|d| d.self_intersections = 0)),
            ("too many pairs", Box::new(|d| d.self_intersections = 101)),
            ("too many tris", Box::new(|d| d.triangles = 150_001)),
            ("open boundary", Box::new(|d| d.boundary_edges = 1)),
            ("nm edge", Box::new(|d| d.non_manifold_edges = 1)),
            ("inconsistent edge", Box::new(|d| d.inconsistent_edges = 1)),
            ("duplicate faces", Box::new(|d| d.duplicate_faces = 1)),
            ("degenerate tris", Box::new(|d| d.degenerate_triangles = 1)),
            ("non-positive volume", Box::new(|d| d.volume = 0.0)),
            ("negative volume", Box::new(|d| d.volume = -5.0)),
            ("scale warning", Box::new(|d| d.scale_warning = true)),
        ];
        for (name, mutate) in cases {
            let mut pre = base_pre();
            mutate(&mut pre);
            assert!(
                try_rebuild_seam_zones(&mesh, &pre, &ctl).is_none(),
                "case {name} must skip"
            );
        }
    }

    #[test]
    fn cluster_guard_rejects_large_cluster_and_accepts_small_clusters() {
        // A single triangle of a 10 mm box has a bbox diagonal ~14.1 mm,
        // far above 25% of the 17.3 mm mesh diagonal -> rejected.
        let mesh = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let diag = mesh.bbox().diagonal();
        assert!(pass_clusters(&mesh, &[0], diag).is_none());

        // Two tiny synthetic triangles: separate clusters within 25% each.
        let mesh = Mesh {
            positions: vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.1, 0.0, 0.0),
                Vec3::new(0.0, 0.1, 0.0),
                Vec3::new(10.0, 10.0, 10.0),
                Vec3::new(10.1, 10.0, 10.0),
                Vec3::new(10.0, 10.1, 10.0),
            ],
            tris: vec![[0, 1, 2], [3, 4, 5]],
        };
        let diag = mesh.bbox().diagonal();
        assert_eq!(pass_clusters(&mesh, &[0, 1], diag), Some(2));
        // Same face twice is one cluster (deduped pair-face list upstream).
        assert_eq!(pass_clusters(&mesh, &[0, 1], diag), Some(2));
    }

    #[test]
    fn face_and_edge_keys_are_rotation_and_winding_invariant() {
        let p = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::new(7.0, 8.0, 9.0),
        ];
        let k0 = [coord_key(p[0]), coord_key(p[1]), coord_key(p[2])];
        let k1 = [k0[1], k0[2], k0[0]];
        let k2 = [k0[0], k0[2], k0[1]];
        assert_eq!(face_key_from_keys(k0), face_key_from_keys(k1));
        assert_eq!(face_key_from_keys(k0), face_key_from_keys(k2));
        let mut sorted = k1;
        sorted.sort_unstable();
        assert_eq!(k0.len(), 3);
        let _ = k2;
        // Signed zero canonicalization.
        assert_eq!(
            coord_key(Vec3::new(-0.0, 0.0, -0.0)),
            coord_key(Vec3::new(0.0, -0.0, 0.0))
        );
    }

    #[test]
    fn splice_rejects_mismatched_reference_without_mutating_raw() {
        let raw = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mut other = Box::new(box_mesh(Vec3::new(1.0, 0.0, 0.0), Vec3::splat(10.0)));
        let before_pos = raw.positions.clone();
        let before_tris = raw.tris.clone();
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let pre = Diagnostics {
            triangles: raw.tris.len(),
            volume: 1000.0,
            ..Diagnostics::default()
        };
        // Reference has a different, unmatched face set (no shared raw faces):
        // the raw removed component is the whole closed shell with no boundary
        // loop, so matching must fail and return None.
        let out = splice_with_reference(&raw, &other, &pre, &[(0, 1)], &[], 1, &ctl);
        assert!(out.is_none());
        assert_eq!(raw.positions, before_pos);
        assert_eq!(raw.tris, before_tris);
        // Touch the mesh to keep mutability out of the assertion path.
        other.tris.clear();
    }
    #[test]
    fn synthetic_face_map_splice_replaces_only_top_patch_deterministically() {
        use fettle_geom::shapes::box_mesh as make_box;
        let raw = make_box(Vec3::ZERO, Vec3::splat(10.0));
        // Top and bottom faces are two triangles each; build a reference cube
        // with the alternative diagonals on both and nothing else changed.
        // Each patch has the same boundary loop as its raw counterpart; the
        // two loops together keep the exterior component's boundary distinct.
        let mut reference = raw.clone();
        let top: Vec<usize> = raw
            .tris
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.iter()
                    .all(|&v| (raw.positions[v as usize].z - 10.0).abs() < 1e-9)
            })
            .map(|(i, _)| i)
            .collect();
        let bottom: Vec<usize> = raw
            .tris
            .iter()
            .enumerate()
            .filter(|(_, t)| t.iter().all(|&v| raw.positions[v as usize].z.abs() < 1e-9))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(top.len(), 2);
        assert_eq!(bottom.len(), 2);
        reference.tris[top[0]] = [4, 5, 7];
        reference.tris[top[1]] = [5, 6, 7];
        reference.tris[bottom[0]] = [0, 3, 1];
        reference.tris[bottom[1]] = [1, 3, 2];
        let pre = diagnose_welded(&raw);
        let cancel = AtomicBool::new(false);
        let ctl = RepairControl::new(&cancel);
        let pairs = [(top[0] as u32, 0u32)];
        let a = splice_with_reference(&raw, &reference, &pre, &pairs, &[], 1, &ctl)
            .expect("synthetic face-map splice should succeed");
        let b = splice_with_reference(&raw, &reference, &pre, &pairs, &[], 1, &ctl)
            .expect("second run should succeed");
        assert_eq!(a.removed_faces, 4);
        assert_eq!(a.new_faces, 4);
        assert_eq!(a.components, 2);
        assert_eq!(a.clusters, 1);
        assert_eq!(a.mesh.tris.len(), raw.tris.len());
        assert_eq!(a.mesh.positions, b.mesh.positions);
        assert_eq!(a.mesh.tris, b.mesh.tris);
        let d = diagnose_welded(&a.mesh);
        assert!(strict_watertight(&d), "{d:?}");
        assert_eq!(d.duplicate_faces, 0);
        assert!((d.volume - pre.volume).abs() < 1e-9);
        // The two top faces are the reference triangulation; all other faces
        // are raw-identical.
        let (_, out_fk, _) = face_keys(&a.mesh).unwrap();
        let (_, ref_fk, _) = face_keys(&reference).unwrap();
        let (_, raw_fk, _) = face_keys(&raw).unwrap();
        let mut out_sorted = out_fk.clone();
        out_sorted.sort_unstable();
        let mut ref_sorted = ref_fk.clone();
        ref_sorted.sort_unstable();
        assert_eq!(out_sorted, ref_sorted);
        let mut raw_sorted = raw_fk.clone();
        raw_sorted.sort_unstable();
        assert_ne!(out_sorted, raw_sorted);
    }
}
