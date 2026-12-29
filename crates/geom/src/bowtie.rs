// SPDX-License-Identifier: MIT
//! Vertex-fan (bowtie) analysis and repair: a vertex shared by two otherwise
//! separate surface fans (e.g. two cubes touching at one corner) is not
//! vertex-manifold and is rejected by solid kernels. Splitting separates each
//! extra fan with a bounded, minimal, f32-durable inward offset (see
//! [`crate::split_offset`] — 0.25x the historical `diag * 1e-4`, validated to
//! round-trip distinctly through binary-STL f32 coordinates), instead of an
//! unbounded per-vertex growth factor.

use crate::edge::{EdgeIndex, build_edges_masked};
use crate::mesh::Mesh;
use crate::split_offset::SplitOffsetIndex;
use crate::vec::Vec3;

pub struct FanAnalysis {
    pub nonmanifold_vertices: usize,
    pub new_vertices: usize,
    /// (face, slot in face, old vertex, new vertex)
    pub assignments: Vec<(u32, u8, u32, u32)>,
    /// Position of each new vertex (starting at mesh.positions.len()); extra
    /// fans are moved slightly inward so STL re-welding cannot re-merge them.
    pub new_positions: Vec<Vec3>,
}

/// Analyze vertex fans. If `collect_fixes` is true, assignments are generated
/// for splitting non-manifold vertices.
pub fn analyze_vertex_fans(mesh: &Mesh, collect_fixes: bool) -> FanAnalysis {
    analyze_vertex_fans_with_edge_index(mesh, None, collect_fixes).0
}

pub fn analyze_vertex_fans_with_edge_index(
    mesh: &Mesh,
    edge_index: Option<EdgeIndex>,
    collect_fixes: bool,
) -> (FanAnalysis, EdgeIndex) {
    let n_verts = mesh.positions.len();
    let n_faces = mesh.tris.len();
    let active: Vec<bool> = mesh
        .tris
        .iter()
        .map(|t| {
            t[0] != t[1]
                && t[1] != t[2]
                && t[0] != t[2]
                && (t[0] as usize) < n_verts
                && (t[1] as usize) < n_verts
                && (t[2] as usize) < n_verts
        })
        .collect();
    let ei = match edge_index {
        Some(e) => e,
        None => EdgeIndex::from_sorted_edges(build_edges_masked(mesh, Some(&active)), n_faces),
    };

    // vertex -> incident faces CSR
    let mut counts = vec![0u32; n_verts];
    for (f, t) in mesh.tris.iter().enumerate() {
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
    let mut analysis = FanAnalysis {
        nonmanifold_vertices: 0,
        new_vertices: 0,
        assignments: Vec::new(),
        new_positions: Vec::new(),
    };
    let mut split_offsets: Option<SplitOffsetIndex> = None;

    for v in 0..n_verts {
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
                    analysis.nonmanifold_vertices += 1;
                }
                if collect_fixes {
                    let offsets = split_offsets
                        .get_or_insert_with(|| SplitOffsetIndex::from_positions(&mesh.positions));
                    // Move the extra fan's copy of the vertex slightly toward
                    // the interior of that fan so the two fans are geometrically
                    // separate and cannot re-weld on STL re-import. The offset
                    // is the bounded minimal f32-durable ladder (D-F13-7), not
                    // an unbounded per-vertex growth factor.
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
                    let Some(new_pos) = offsets.place(p_v, dir, diag) else {
                        continue;
                    };
                    let new_v = (n_verts + analysis.new_vertices) as u32;
                    analysis.new_vertices += 1;
                    analysis.new_positions.push(new_pos);
                    for &f in &fan_faces {
                        let t = mesh.tris[f as usize];
                        if let Some((slot, _)) = t.iter().enumerate().find(|(_, tv)| **tv == v_u32)
                        {
                            analysis.assignments.push((f, slot as u8, v_u32, new_v));
                        }
                    }
                }
            }
        }
    }
    (analysis, ei)
}

/// Count vertices whose incident faces form more than one edge-connected fan.
pub fn count_nonmanifold_vertices(mesh: &Mesh) -> usize {
    analyze_vertex_fans(mesh, false).nonmanifold_vertices
}

/// Split bowtie vertices. Returns the number of vertices split (extra fan
/// count is reflected in added vertices).
pub fn split_nonmanifold_vertices(mesh: &mut Mesh) -> usize {
    let analysis = analyze_vertex_fans(mesh, true);
    if analysis.new_vertices == 0 {
        return 0;
    }
    let base = mesh.positions.len();
    for p in &analysis.new_positions {
        mesh.positions.push(*p);
    }
    debug_assert_eq!(mesh.positions.len(), base + analysis.new_vertices);
    for &(f, slot, _old, new_v) in &analysis.assignments {
        mesh.tris[f as usize][slot as usize] = new_v;
    }
    analysis.nonmanifold_vertices
}
