// SPDX-License-Identifier: MIT
//! Fettle geometry core: vectors/matrices, indexed meshes, welding, edge and
//! vertex topology, orientation, hole-loop extraction, self-intersection
//! queries, and mesh diagnostics. No UI or file-format dependencies.

pub mod bowtie;
pub mod diagnose;
pub mod edge;
pub mod hash;
pub mod intersect;
pub mod loops;
pub mod mesh;
pub mod orient;
pub mod shapes;
pub mod split_offset;
pub mod vec;
pub mod weld;

pub use bowtie::{analyze_vertex_fans, count_nonmanifold_vertices, split_nonmanifold_vertices};
pub use diagnose::{
    DiagnoseOptions, Diagnostics, diagnose, diagnose_welded, diagnose_welded_with, diagnose_with,
    strict_watertight, thickness_ready,
};
pub use edge::{
    EdgeRec, EdgeSummary, build_edges, build_edges_masked, edge_groups, edge_summary, is_watertight,
};
pub use hash::{FxHashMap, FxHashSet};
pub use intersect::{
    TriangleIndex, count_self_intersections, find_intersecting_pairs, tri_tri_intersect,
};
pub use loops::boundary_loops;
pub use mesh::{Aabb, Mesh, triangle_area};
pub use orient::{
    NormalizeStats, OrientStats, ShellNesting, face_components, face_components_masked,
    face_components_masked_with_edges, normalize_shell_orientation, orient_consistent,
    shell_nesting, shell_nesting_for_components, vertex_components, vertex_components_masked,
};
pub use split_offset::{SPLIT_OFFSET_BASE_SCALE, SplitOffsetIndex};
pub use vec::{Mat3, Mat4, Vec3};
pub use weld::{WeldStats, weld_exact, weld_tolerance};
