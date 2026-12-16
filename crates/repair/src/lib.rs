//! Fettle repair pipeline v1.
//!
//! Order of operations:
//! 1. exact weld of STL-style triangle soup (plus optional tolerance weld for
//!    near-coincident vertices when a boundary is present);
//! 2. remove degenerate (zero-area / collapsed) triangles and duplicate faces;
//! 3. remove non-manifold fins / excess faces on 3+-face edges;
//! 4. make winding consistent across shared edges;
//! 5. fill boundary loops with a spade constrained Delaunay triangulation
//!    (planar projection, Liepa-style);
//! 6. split bowtie (non-manifold) vertices;
//! 7. normalize shell orientation by signed volume (flip inside-out shells);
//! 8. merge overlapping shells with a kernel boolean union;
//! 9. validate the result with manifold-rust and report every finding/action
//!    in plain language.

pub mod fill;

use fettle_geom::{
    Diagnostics, FxHashMap, Mesh, boundary_loops, build_edges, diagnose_welded, edge_groups,
    face_components, find_intersecting_pairs, normalize_shell_orientation, orient_consistent,
    split_nonmanifold_vertices, weld_exact, weld_tolerance,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepairItem {
    pub code: String,
    pub count: usize,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepairReport {
    pub verdict: String,
    pub issues_found: Vec<RepairItem>,
    pub actions_taken: Vec<RepairItem>,
    pub warnings: Vec<String>,
    pub triangles_before: usize,
    pub triangles_after: usize,
    pub volume_before: f64,
    pub volume_after: f64,
    pub geometry_changed: bool,
    pub kernel_valid: bool,
    pub kernel_checked: bool,
    pub kernel_status: String,
    pub pre: Diagnostics,
    pub post: Diagnostics,
}

#[derive(Clone, Debug)]
pub struct RepairOptions {
    /// Relative weld tolerance for the near-coincident vertex pass (fraction
    /// of the bounding-box diagonal).
    pub weld_rel_tol: f64,
    /// Relative zero-area threshold (fraction of bbox_diag^2).
    pub degenerate_rel_area: f64,
    /// Validate the repaired mesh with manifold-rust.
    pub validate_with_kernel: bool,
    /// Upper triangle bound for kernel validation (keeps the 5M-mesh perf run
    /// bounded; set to usize::MAX to always validate).
    pub kernel_validate_max_tris: usize,
    /// Upper triangle bound for the overlapping-shell merge (BVH intersection
    /// scan), keeping huge clean meshes on the fast path.
    pub overlap_merge_max_tris: usize,
}

impl Default for RepairOptions {
    fn default() -> Self {
        Self {
            weld_rel_tol: 1e-6,
            degenerate_rel_area: 1e-12,
            validate_with_kernel: true,
            kernel_validate_max_tris: 6_000_000,
            overlap_merge_max_tris: 500_000,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RepairOutcome {
    pub mesh: Mesh,
    pub report: RepairReport,
}

fn item(code: &str, count: usize, message: impl Into<String>) -> RepairItem {
    RepairItem {
        code: code.to_string(),
        count,
        message: message.into(),
    }
}

pub fn repair(input: &Mesh) -> RepairOutcome {
    repair_with_options(input, &RepairOptions::default())
}

pub fn repair_with_options(input: &Mesh, opts: &RepairOptions) -> RepairOutcome {
    // Weld once; pre-repair diagnostics run on the welded indexed mesh.
    let (mut mesh, wstats) = weld_exact(input);
    let mut pre = diagnose_welded(&mesh);
    pre.input_vertices = input.positions.len();
    pre.loose_vertices = wstats.loose_input_vertices;
    let mut issues: Vec<RepairItem> = Vec::new();
    let mut actions: Vec<RepairItem> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    if let Some(w) = &pre.unit_warning {
        warnings.push(w.clone());
    }

    // ---- plain-language findings (from pre-repair diagnostics) ----
    if pre.boundary_edges > 0 {
        issues.push(item(
            "open_boundary",
            pre.boundary_edges,
            format!(
                "Open boundary: {} boundary edges (holes in the surface).",
                pre.boundary_edges
            ),
        ));
    }
    if pre.non_manifold_edges > 0 {
        issues.push(item(
            "non_manifold_edge",
            pre.non_manifold_edges,
            format!(
                "Non-manifold edges: {} edges shared by more than two triangles.",
                pre.non_manifold_edges
            ),
        ));
    }
    if pre.non_manifold_vertices > 0 {
        issues.push(item(
            "non_manifold_vertex",
            pre.non_manifold_vertices,
            format!(
                "Bowtie vertices: {} vertices where separate surface fans touch at a point.",
                pre.non_manifold_vertices
            ),
        ));
    }
    if pre.inconsistent_edges > 0 || pre.inverted_shells > 0 {
        issues.push(item(
            "orientation",
            pre.inconsistent_edges + pre.inverted_shells,
            format!(
                "Winding problems: {} edges with conflicting face direction, {} inside-out shells.",
                pre.inconsistent_edges, pre.inverted_shells
            ),
        ));
    }
    if pre.degenerate_triangles > 0 {
        issues.push(item(
            "degenerate_triangles",
            pre.degenerate_triangles,
            format!(
                "Degenerate triangles: {} zero-area or collapsed triangles.",
                pre.degenerate_triangles
            ),
        ));
    }
    if pre.duplicate_faces > 0 {
        issues.push(item(
            "duplicate_faces",
            pre.duplicate_faces,
            format!(
                "Duplicate faces: {} faces repeated on top of existing geometry.",
                pre.duplicate_faces
            ),
        ));
    }
    if pre.self_intersections > 0 {
        issues.push(item(
            "self_intersection",
            pre.self_intersections,
            format!(
                "Overlapping geometry: {} pairs of intersecting triangles.",
                pre.self_intersections
            ),
        ));
    }
    if pre.loose_vertices > 0 {
        issues.push(item(
            "loose_vertices",
            pre.loose_vertices,
            format!(
                "Stray vertices: {} unused vertices not part of any triangle.",
                pre.loose_vertices
            ),
        ));
    }
    if pre.shells > 1 {
        issues.push(item(
            "multiple_shells",
            pre.shells,
            format!(
                "Disconnected components: {} separate closed shells.",
                pre.shells
            ),
        ));
    }

    // ---- 1. weld ----
    if wstats.loose_input_vertices > 0 {
        actions.push(item(
            "remove_loose_vertices",
            wstats.loose_input_vertices,
            format!(
                "Removed {} stray vertices that were not part of any triangle.",
                wstats.loose_input_vertices
            ),
        ));
    }

    // Optional tolerance weld when the raw mesh is open (near-coincident
    // vertices from noisy exporters), limited to small/medium meshes.
    let mut tolerance_merged = 0usize;
    if pre.boundary_edges > 0 && mesh.tris.len() <= 300_000 {
        let diag = mesh.bbox().diagonal();
        let eps = diag * opts.weld_rel_tol;
        if eps > 0.0 {
            let (m2, merged) = weld_tolerance(&mesh, eps);
            if merged > 0 {
                mesh = m2;
                tolerance_merged = merged;
                actions.push(item(
                    "weld_near_vertices",
                    merged,
                    format!("Welded {} near-coincident vertices.", merged),
                ));
            }
        }
    }

    // ---- 2. degenerate + duplicate faces ----
    let diag = mesh.bbox().diagonal();
    let area_eps = diag * diag * opts.degenerate_rel_area;
    let before_degen = mesh.tris.len();
    let positions_len = mesh.positions.len();
    let mut kept_tris: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
    for t in &mesh.tris {
        let valid = t[0] != t[1]
            && t[1] != t[2]
            && t[0] != t[2]
            && (t[0] as usize) < positions_len
            && (t[1] as usize) < positions_len
            && (t[2] as usize) < positions_len;
        if !valid {
            continue;
        }
        let a = mesh.positions[t[0] as usize];
        let b = mesh.positions[t[1] as usize];
        let c = mesh.positions[t[2] as usize];
        if fettle_geom::triangle_area(a, b, c) > area_eps {
            kept_tris.push(*t);
        }
    }
    mesh.tris = kept_tris;
    let removed_degen = before_degen - mesh.tris.len();
    if removed_degen > 0 {
        actions.push(item(
            "remove_degenerate_triangles",
            removed_degen,
            format!(
                "Removed {} zero-area or collapsed triangles.",
                removed_degen
            ),
        ));
    }

    // A duplicate face always produces a non-manifold or inconsistent edge, so
    // the hash scan can be skipped when pre-repair analysis saw none and no
    // faces were removed.
    let need_dup_scan = pre.duplicate_faces > 0
        || pre.non_manifold_edges > 0
        || pre.inconsistent_edges > 0
        || pre.boundary_edges > 0
        || removed_degen > 0;
    let mut removed_dup = 0usize;
    if need_dup_scan {
        let before_dup = mesh.tris.len();
        let mut seen: FxHashMap<[u32; 3], ()> = FxHashMap::default();
        let mut kept: Vec<[u32; 3]> = Vec::with_capacity(mesh.tris.len());
        for t in &mesh.tris {
            let mut k = *t;
            k.sort_unstable();
            if seen.insert(k, ()).is_none() {
                kept.push(*t);
            }
        }
        mesh.tris = kept;
        removed_dup = before_dup - mesh.tris.len();
        if removed_dup > 0 {
            actions.push(item(
                "remove_duplicate_faces",
                removed_dup,
                format!("Removed {} duplicate faces.", removed_dup),
            ));
        }
    }

    // ---- 3. non-manifold fins / excess faces ----
    let removed_nm = if pre.non_manifold_edges > 0 || tolerance_merged > 0 {
        remove_non_manifold_faces(&mut mesh)
    } else {
        0
    };
    if removed_nm > 0 {
        actions.push(item(
            "remove_nonmanifold_faces",
            removed_nm,
            format!(
                "Removed {} triangles that made edges non-manifold (fins/excess faces).",
                removed_nm
            ),
        ));
    }

    // ---- 4. consistent orientation ----
    let topology_removed = removed_degen > 0 || removed_dup > 0 || tolerance_merged > 0;
    let orient = if pre.inconsistent_edges > 0 || removed_nm > 0 || topology_removed {
        orient_consistent(&mut mesh)
    } else {
        fettle_geom::OrientStats::default()
    };
    if orient.faces_flipped > 0 {
        actions.push(item(
            "reorient_faces",
            orient.faces_flipped,
            format!(
                "Reoriented {} faces so shared edges run in opposite directions.",
                orient.faces_flipped
            ),
        ));
    }

    // ---- 5. hole filling ----
    let fill_relevant = pre.boundary_edges > 0
        || removed_degen > 0
        || removed_dup > 0
        || removed_nm > 0
        || tolerance_merged > 0;
    let loops = if fill_relevant {
        boundary_loops(&mesh)
    } else {
        Vec::new()
    };
    let mut filled_loops = 0usize;
    if !loops.is_empty() {
        let mut filled = 0usize;
        let mut added = 0usize;
        let mut failed = 0usize;
        for lp in &loops {
            let tris = match fill::fill_loop(&mesh, lp) {
                Some(t) => t,
                None => fill::fan_fill(lp),
            };
            if tris.is_empty() {
                failed += 1;
            } else {
                filled += 1;
                added += tris.len();
                mesh.tris.extend(tris);
            }
        }
        filled_loops = filled;
        if filled > 0 {
            actions.push(item(
                "fill_holes",
                filled,
                format!("Filled {} hole(s) with {} new triangles.", filled, added),
            ));
        }
        if failed > 0 {
            warnings.push(format!(
                "Could not close {} boundary loop(s); remaining open boundary may persist.",
                failed
            ));
        }
    }

    // ---- 6. bowtie vertices ----
    let faces_changed = removed_degen > 0
        || removed_dup > 0
        || removed_nm > 0
        || tolerance_merged > 0
        || filled_loops > 0
        || orient.faces_flipped > 0;
    let split = if pre.non_manifold_vertices > 0 || faces_changed {
        split_nonmanifold_vertices(&mut mesh)
    } else {
        0
    };
    if split > 0 {
        actions.push(item(
            "split_bowtie_vertices",
            split,
            format!(
                "Separated {} bowtie vertices into independent surface fans.",
                split
            ),
        ));
    }

    // ---- 7. shell orientation by signed volume ----
    let norm = if pre.inverted_shells > 0 || faces_changed || split > 0 {
        normalize_shell_orientation(&mut mesh)
    } else {
        fettle_geom::NormalizeStats::default()
    };
    if norm.shells_flipped > 0 {
        actions.push(item(
            "flip_shells",
            norm.shells_flipped,
            format!(
                "Flipped {} inside-out shell(s) so their faces point outward.",
                norm.shells_flipped
            ),
        ));
    }

    // ---- 8. merge overlapping shells via kernel union ----
    let overlap_relevant = pre.shells > 1
        || split > 0
        || (pre.self_intersections_checked && pre.self_intersections > 0)
        || pre.non_manifold_edges > 0;
    if overlap_relevant {
        merge_overlapping_shells(&mut mesh, opts, &mut actions, &mut warnings);
    }

    // ---- 9. validate + report ----
    let mut post = diagnose_welded(&mesh);
    post.input_vertices = mesh.positions.len();
    post.loose_vertices = 0;

    let mut kernel_valid = false;
    let mut kernel_checked = false;
    let mut kernel_status;
    if opts.validate_with_kernel && mesh.tris.len() <= opts.kernel_validate_max_tris {
        kernel_checked = true;
        match fettle_kernel::validate_with_volume(&mesh) {
            Ok(v) => {
                kernel_valid = true;
                kernel_status = format!("NoError (volume {v:.6})");
            }
            Err(e) => {
                kernel_valid = false;
                kernel_status = e.to_string();
                warnings.push(format!("Kernel rejected repaired mesh: {e}"));
            }
        }
    } else {
        kernel_status = "skipped (mesh above validation limit)".to_string();
    }
    if post.boundary_edges == 0 && post.non_manifold_edges == 0 && !kernel_valid && kernel_checked {
        kernel_status.push_str("; mesh is edge-watertight but kernel-invalid");
    }

    let geometry_changed = !actions.is_empty();
    let verdict = if post.boundary_edges == 0
        && post.non_manifold_edges == 0
        && post.non_manifold_vertices == 0
        && post.self_intersections == 0
        && (kernel_valid || !kernel_checked)
    {
        if issues.is_empty() {
            "clean".to_string()
        } else {
            "repaired".to_string()
        }
    } else if geometry_changed {
        "partial".to_string()
    } else {
        "failed".to_string()
    };

    let report = RepairReport {
        verdict,
        issues_found: issues,
        actions_taken: actions,
        warnings,
        triangles_before: input.tris.len(),
        triangles_after: mesh.tris.len(),
        volume_before: pre.volume,
        volume_after: post.volume,
        geometry_changed,
        kernel_valid,
        kernel_checked,
        kernel_status,
        pre,
        post,
    };
    RepairOutcome { mesh, report }
}

/// Remove faces on non-manifold edges (edges with >2 incident faces).
/// First pass removes fin triangles (faces with >=2 boundary edges hanging off
/// a non-manifold edge); if that cannot resolve an edge, keep the best
/// opposite-winding pair and drop the rest.
fn remove_non_manifold_faces(mesh: &mut Mesh) -> usize {
    let mut total_removed = 0usize;
    for _round in 0..16 {
        let edges = build_edges(mesh);
        let mut any_nm = false;
        for g in edge_groups(&edges) {
            if g.len() > 2 {
                any_nm = true;
                break;
            }
        }
        if !any_nm {
            break;
        }
        let n = mesh.tris.len();
        let mut boundary_count = vec![0u32; n];
        let mut on_nm = vec![false; n];
        for g in edge_groups(&edges) {
            if g.len() == 1 {
                boundary_count[g[0].face as usize] += 1;
            } else if g.len() > 2 {
                for r in g {
                    on_nm[r.face as usize] = true;
                }
            }
        }
        let mut remove = vec![false; n];
        let mut candidates = 0usize;
        for f in 0..n {
            if on_nm[f] && boundary_count[f] >= 2 {
                remove[f] = true;
                candidates += 1;
            }
        }
        if candidates == 0 {
            // Keep the best pair on each non-manifold edge.
            for g in edge_groups(&edges) {
                if g.len() <= 2 {
                    continue;
                }
                let mut recs: Vec<_> = g
                    .iter()
                    .copied()
                    .filter(|r| !remove[r.face as usize])
                    .collect();
                if recs.len() <= 2 {
                    continue;
                }
                // Prefer an opposite-direction pair, then largest area.
                recs.sort_by(|a, b| {
                    let area = |f: u32| mesh.triangle_area(mesh.tris[f as usize]);
                    area(b.face).total_cmp(&area(a.face))
                });
                let mut keep = [u32::MAX; 2];
                'pick: for i in 0..recs.len() {
                    for j in (i + 1)..recs.len() {
                        if recs[i].dir != recs[j].dir && recs[i].face != recs[j].face {
                            keep = [recs[i].face, recs[j].face];
                            break 'pick;
                        }
                    }
                }
                if keep[0] == u32::MAX {
                    keep = [recs[0].face, recs[1].face];
                }
                for r in recs {
                    if r.face != keep[0] && r.face != keep[1] {
                        remove[r.face as usize] = true;
                    }
                }
            }
        }
        let before = mesh.tris.len();
        let mut i = 0usize;
        mesh.tris.retain(|_| {
            let keep = !remove[i];
            i += 1;
            keep
        });
        let removed = before - mesh.tris.len();
        if removed == 0 {
            break;
        }
        total_removed += removed;
    }
    total_removed
}

fn submesh_for_faces(mesh: &Mesh, faces: &[u32]) -> Mesh {
    let mut remap: FxHashMap<u32, u32> = FxHashMap::default();
    let mut positions = Vec::new();
    let mut tris = Vec::with_capacity(faces.len());
    for &fi in faces {
        let t = mesh.tris[fi as usize];
        let mut nt = [0u32; 3];
        for k in 0..3 {
            let old = t[k];
            let new = *remap.entry(old).or_insert_with(|| {
                let id = positions.len() as u32;
                positions.push(mesh.positions[old as usize]);
                id
            });
            nt[k] = new;
        }
        tris.push(nt);
    }
    Mesh { positions, tris }
}

fn merge_overlapping_shells(
    mesh: &mut Mesh,
    opts: &RepairOptions,
    actions: &mut Vec<RepairItem>,
    warnings: &mut Vec<String>,
) {
    if mesh.tris.len() > opts.overlap_merge_max_tris {
        return;
    }
    let (ncomp, comp_of) = face_components(mesh);
    if ncomp <= 1 {
        return;
    }
    let pairs = find_intersecting_pairs(mesh, None, 20_000);
    if pairs.is_empty() {
        return;
    }
    let mut parent: Vec<u32> = (0..ncomp as u32).collect();
    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        while parent[x as usize] != x {
            let p = parent[x as usize];
            parent[x as usize] = parent[p as usize];
            x = p;
        }
        x
    }
    let mut any_cross = false;
    for &(fa, fb) in &pairs {
        let ca = comp_of[fa as usize];
        let cb = comp_of[fb as usize];
        if ca != u32::MAX && cb != u32::MAX && ca != cb {
            let ra = find(&mut parent, ca);
            let rb = find(&mut parent, cb);
            if ra != rb {
                parent[rb as usize] = ra;
            }
            any_cross = true;
        }
    }
    if !any_cross {
        return;
    }
    let mut comps: Vec<Vec<u32>> = vec![Vec::new(); ncomp];
    for (fi, &c) in comp_of.iter().enumerate() {
        if c != u32::MAX {
            comps[c as usize].push(fi as u32);
        }
    }
    let mut groups: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for c in 0..ncomp as u32 {
        let r = find(&mut parent, c);
        groups.entry(r).or_default().push(c);
    }
    let mut replacements: Vec<Mesh> = Vec::new();
    let mut merged_groups = 0usize;
    for (_root, comp_ids) in groups {
        if comp_ids.len() == 1 {
            let c = comp_ids[0] as usize;
            replacements.push(submesh_for_faces(mesh, &comps[c]));
            continue;
        }
        let subs: Vec<Mesh> = comp_ids
            .iter()
            .map(|&c| submesh_for_faces(mesh, &comps[c as usize]))
            .collect();
        match fettle_kernel::union_all(&subs) {
            Ok((merged, _vol)) => {
                replacements.push(merged);
                merged_groups += 1;
            }
            Err(e) => {
                warnings.push(format!(
                    "Could not merge {} overlapping shells with the kernel ({}); kept them separate.",
                    subs.len(),
                    e
                ));
                replacements.extend(subs);
            }
        }
    }
    if merged_groups == 0 {
        return;
    }
    // Reassemble the mesh from replacement shells.
    let mut positions = Vec::new();
    let mut tris = Vec::new();
    for sub in &replacements {
        let base = positions.len() as u32;
        positions.extend_from_slice(&sub.positions);
        for t in &sub.tris {
            tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
    }
    *mesh = Mesh { positions, tris };
    actions.push(item(
        "merge_overlapping_shells",
        merged_groups,
        format!(
            "Merged {} group(s) of overlapping shells into single solids with boolean union.",
            merged_groups
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::Vec3;

    fn box_mesh(origin: Vec3, size: Vec3) -> Mesh {
        let p = |x: f64, y: f64, z: f64| origin + Vec3::new(x * size.x, y * size.y, z * size.z);
        let positions = vec![
            p(0., 0., 0.),
            p(1., 0., 0.),
            p(1., 1., 0.),
            p(0., 1., 0.),
            p(0., 0., 1.),
            p(1., 0., 1.),
            p(1., 1., 1.),
            p(0., 1., 1.),
        ];
        let tris = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        Mesh { positions, tris }
    }

    fn soup(m: &Mesh) -> Mesh {
        let mut positions = Vec::with_capacity(m.tris.len() * 3);
        let mut tris = Vec::with_capacity(m.tris.len());
        for t in &m.tris {
            let b = positions.len() as u32;
            positions.push(m.positions[t[0] as usize]);
            positions.push(m.positions[t[1] as usize]);
            positions.push(m.positions[t[2] as usize]);
            tris.push([b, b + 1, b + 2]);
        }
        Mesh { positions, tris }
    }

    #[test]
    fn clean_box_is_untouched() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let out = repair(&soup(&b));
        assert!(
            out.report.actions_taken.is_empty(),
            "{:?}",
            out.report.actions_taken
        );
        assert_eq!(out.report.verdict, "clean");
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn fills_deleted_face() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        b.tris.remove(1); // remove one top triangle
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "fill_holes")
        );
        // One boundary loop expected.
        let loops = boundary_loops(&weld_exact(&soup(&b)).0);
        assert_eq!(loops.len(), 1);
    }

    #[test]
    fn fills_square_hole() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        b.tris.remove(1);
        b.tris.remove(0); // whole top face gone
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn fixes_flipped_faces_and_shells() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mut f = b.clone();
        f.tris[0].swap(1, 2);
        let out = repair(&soup(&f));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);

        let mut inv = b.clone();
        for t in &mut inv.tris {
            t.swap(1, 2);
        }
        let out = repair(&soup(&inv));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn removes_duplicate_shell() {
        let b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let mut d = b.clone();
        d.tris.extend_from_slice(&b.tris);
        let out = repair(&soup(&d));
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn removes_nonmanifold_fin() {
        let mut b = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let fin_v = b.positions.len() as u32;
        b.positions.push(Vec3::new(15.0, 5.0, 5.0));
        // Edge (0,1) is shared by faces 0 ([0,2,1]) and 4 ([0,1,5]); add fin.
        b.tris.push([1, 0, fin_v]);
        let out = repair(&soup(&b));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn splits_bowtie_vertex() {
        let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::splat(10.0), Vec3::splat(10.0)); // touches a at (10,10,10)
        let mut m = a.clone();
        let base = a.positions.len() as u32;
        m.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let out = repair(&soup(&m));
        assert_eq!(out.report.post.non_manifold_vertices, 0);
        assert!(out.report.post.watertight);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 2000.0).abs() < 1e-6);
    }

    #[test]
    fn merges_overlapping_boxes() {
        let a = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let b = box_mesh(Vec3::new(5.0, 2.0, 3.0), Vec3::splat(10.0));
        let mut m = a.clone();
        let base = a.positions.len() as u32;
        m.positions.extend_from_slice(&b.positions);
        for t in &b.tris {
            m.tris.push([t[0] + base, t[1] + base, t[2] + base]);
        }
        let out = repair(&soup(&m));
        assert!(out.report.post.watertight, "{:?}", out.report.post);
        assert!(out.report.kernel_valid, "{}", out.report.kernel_status);
        assert!((out.report.volume_after - 1720.0).abs() < 1e-4);
        assert!(
            out.report
                .actions_taken
                .iter()
                .any(|a| a.code == "merge_overlapping_shells")
        );
    }
}
