// SPDX-License-Identifier: MIT
//! Pre/post repair mesh diagnostics: the defect signals the benchmark compares
//! against the corpus manifest, and the facts the repair report is built from.

use crate::bowtie::analyze_vertex_fans_with_edge_index;
use crate::edge::{EdgeIndex, build_edges_masked, edge_summary};
use crate::hash::FxHashMap;
use crate::intersect::count_self_intersections;
use crate::mesh::Mesh;
use crate::orient::vertex_components_masked;
use crate::weld::weld_exact;
use serde::{Deserialize, Serialize};

pub const SELF_INTERSECTION_MAX_TRIS: usize = 50_000;
pub const SELF_INTERSECTION_MAX_PAIRS: usize = 100_000;
pub const SCALE_MIN_MM: f64 = 0.5;
pub const SCALE_MAX_MM: f64 = 5000.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Diagnostics {
    pub input_vertices: usize,
    pub vertices: usize,
    pub triangles: usize,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    pub bbox_diag: f64,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub non_manifold_vertices: usize,
    pub inconsistent_edges: usize,
    pub degenerate_triangles: usize,
    pub duplicate_faces: usize,
    pub shells: usize,
    pub inverted_shells: usize,
    pub loose_vertices: usize,
    pub self_intersections: usize,
    pub self_intersections_checked: bool,
    pub watertight: bool,
    pub volume: f64,
    pub scale_warning: bool,
    pub unit_warning: Option<String>,
    /// Non-fatal parser/reader warnings (e.g. trailing bytes after binary STL).
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Diagnostics on the raw input mesh: welds exact duplicates first (STL is a
/// triangle soup with no shared indices), keeps unreferenced input vertices
/// counted as `loose_vertices`, then runs all checks.
pub fn diagnose(mesh: &Mesh) -> Diagnostics {
    let input_vertices = mesh.positions.len();
    let (welded, stats) = weld_exact(mesh);
    let mut d = diagnose_welded(&welded);
    d.input_vertices = input_vertices;
    d.loose_vertices = stats.loose_input_vertices;
    d
}

/// Strict watertight definition (coordinator ruling D5 / independent checker):
/// non-empty, 0 boundary edges, 0 non-manifold edges, 0 non-manifold vertices,
/// 0 orientation-inconsistent edges, 0 degenerate triangles, positive signed
/// volume.
pub fn strict_watertight(d: &Diagnostics) -> bool {
    d.triangles > 0
        && d.degenerate_triangles == 0
        && d.boundary_edges == 0
        && d.non_manifold_edges == 0
        && d.non_manifold_vertices == 0
        && d.inconsistent_edges == 0
        && d.volume > 0.0
}

/// Diagnostics on an already-welded indexed mesh (no loose input vertices).
pub fn diagnose_welded(mesh: &Mesh) -> Diagnostics {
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
        return d;
    }

    let diag = bbox.diagonal();
    let area_eps = diag * diag * 1e-12;
    let mut active = vec![true; n_tris];
    let mut degenerate = 0usize;
    for (fi, t) in mesh.tris.iter().enumerate() {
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
    let summary = edge_summary(&edges);
    d.boundary_edges = summary.boundary_edges;
    d.non_manifold_edges = summary.non_manifold_edges;
    d.inconsistent_edges = summary.inconsistent_edges;

    // Connected components on active faces. Diagnostics report
    // vertex-connected components (independent checker definition); repair
    // uses edge-connected components internally for orientation/merging.
    let (ncomp, comp_of) = vertex_components_masked(mesh, Some(&active));
    d.shells = ncomp;
    let mut vols = vec![0.0f64; ncomp];
    for (fi, t) in mesh.tris.iter().enumerate() {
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

    // Duplicate faces: a duplicate on a closed mesh always shows up as a
    // non-manifold or inconsistent edge, so the scan is skipped for clean
    // meshes (keeps the 5M-triangle path fast).
    if summary.non_manifold_edges > 0
        || summary.inconsistent_edges > 0
        || summary.boundary_edges > 0
    {
        let mut seen: FxHashMap<[u32; 3], u32> = FxHashMap::default();
        let mut dups = 0usize;
        for (fi, t) in mesh.tris.iter().enumerate() {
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

    // Vertex fans (bowtie vertices). Reuse the sorted edge table.
    let ei = EdgeIndex::from_sorted_edges(edges, n_tris);
    let (fan, _) = analyze_vertex_fans_with_edge_index(mesh, Some(ei), false);
    d.non_manifold_vertices = fan.nonmanifold_vertices;

    // Self-intersections (bounded by triangle count for diagnostics).
    if n_tris <= SELF_INTERSECTION_MAX_TRIS {
        d.self_intersections =
            count_self_intersections(mesh, Some(&active), SELF_INTERSECTION_MAX_PAIRS);
        d.self_intersections_checked = true;
    }

    d.watertight = summary.boundary_edges == 0 && summary.non_manifold_edges == 0;

    // Unit-scale sanity: 3D print models are millimetres; sub-0.5 mm or
    // over-5 m bounding boxes usually mean metres/inches mix-ups.
    let max_extent = bbox.max_extent();
    if max_extent > 0.0 && (max_extent < SCALE_MIN_MM || max_extent > SCALE_MAX_MM) {
        d.scale_warning = true;
        d.unit_warning = Some(format!(
            "suspicious unit scale: largest bounding-box dimension is {:.4} mm, outside the plausible 0.5-5000 mm range for a 3D print; check whether the file uses metres or inches",
            max_extent
        ));
    }
    d
}
