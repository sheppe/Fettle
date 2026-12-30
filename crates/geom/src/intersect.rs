// SPDX-License-Identifier: MIT
//! Triangle-triangle intersection queries with a simple median-split BVH.
//!
//! Used to detect self-intersecting shells (pre-repair diagnostics) and
//! overlapping shell pairs (which repair resolves with a boolean union).
//! Adjacent triangles that share a vertex are never reported.

use crate::mesh::{Aabb, Mesh};
use crate::vec::Vec3;

struct Node {
    aabb: Aabb,
    left: u32,
    right: u32,
    /// For leaves: range into `Bvh::order` (absolute). For internal nodes:
    /// number of faces in the subtree (used to pick which node to split).
    start: u32,
    end: u32,
}

impl Node {
    fn is_leaf(&self) -> bool {
        self.left == u32::MAX
    }
}

struct Bvh {
    nodes: Vec<Node>,
    order: Vec<u32>,
}

const LEAF_SIZE: usize = 8;

fn tri_aabb(a: Vec3, b: Vec3, c: Vec3) -> Aabb {
    let mut bb = Aabb::empty();
    bb.expand_point(a);
    bb.expand_point(b);
    bb.expand_point(c);
    bb
}

fn build_node(
    order: &mut [u32],
    base: u32,
    aabbs: &[Aabb],
    centroids: &[Vec3],
    nodes: &mut Vec<Node>,
) -> u32 {
    let idx = nodes.len() as u32;
    nodes.push(Node {
        aabb: Aabb::empty(),
        left: u32::MAX,
        right: u32::MAX,
        start: 0,
        end: 0,
    });
    let mut bb = Aabb::empty();
    for &f in order.iter() {
        bb.expand_aabb(&aabbs[f as usize]);
    }
    let len = order.len();
    if len <= LEAF_SIZE {
        nodes[idx as usize] = Node {
            aabb: bb,
            left: u32::MAX,
            right: u32::MAX,
            start: base,
            end: base + len as u32,
        };
        return idx;
    }
    let mut cbb = Aabb::empty();
    for &f in order.iter() {
        cbb.expand_point(centroids[f as usize]);
    }
    let ext = cbb.extents();
    let axis = if ext.x >= ext.y && ext.x >= ext.z {
        0
    } else if ext.y >= ext.z {
        1
    } else {
        2
    };
    let mid = len / 2;
    order.select_nth_unstable_by(mid, |&fa, &fb| {
        let ca = centroids[fa as usize];
        let cb = centroids[fb as usize];
        let (va, vb) = match axis {
            0 => (ca.x, cb.x),
            1 => (ca.y, cb.y),
            _ => (ca.z, cb.z),
        };
        va.total_cmp(&vb).then(fa.cmp(&fb))
    });
    let (left_slice, right_slice) = order.split_at_mut(mid);
    let left = build_node(left_slice, base, aabbs, centroids, nodes);
    let right = build_node(right_slice, base + mid as u32, aabbs, centroids, nodes);
    nodes[idx as usize] = Node {
        aabb: bb,
        left,
        right,
        start: 0,
        end: len as u32,
    };
    idx
}

fn build_bvh(mesh: &Mesh, active: Option<&[bool]>) -> Option<Bvh> {
    let mut aabbs = vec![Aabb::empty(); mesh.tris.len()];
    let mut centroids = vec![Vec3::ZERO; mesh.tris.len()];
    let mut order = Vec::new();
    for (fi, t) in mesh.tris.iter().enumerate() {
        if let Some(a) = active
            && !a.get(fi).copied().unwrap_or(false)
        {
            continue;
        }
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            mesh.positions.get(t[0] as usize),
            mesh.positions.get(t[1] as usize),
            mesh.positions.get(t[2] as usize),
        ) else {
            continue;
        };
        aabbs[fi] = tri_aabb(p0, p1, p2);
        centroids[fi] = (p0 + p1 + p2) / 3.0;
        order.push(fi as u32);
    }
    if order.is_empty() {
        return None;
    }
    let mut nodes = Vec::new();
    build_node(&mut order, 0, &aabbs, &centroids, &mut nodes);
    Some(Bvh { nodes, order })
}

#[inline]
fn shares_vertex(t1: [u32; 3], t2: [u32; 3]) -> bool {
    for &a in &t1 {
        if a == t2[0] || a == t2[1] || a == t2[2] {
            return true;
        }
    }
    false
}

/// Strict segment vs triangle interior intersection (Moller-Trumbore).
/// Parallel/coplanar cases return false; they are handled elsewhere.
fn seg_tri_interior(p0: Vec3, p1: Vec3, tri: [Vec3; 3]) -> bool {
    let dir = p1 - p0;
    let e1 = tri[1] - tri[0];
    let e2 = tri[2] - tri[0];
    let pvec = dir.cross(e2);
    let det = e1.dot(pvec);
    let scale = dir.length() * e1.length() * e2.length();
    if scale == 0.0 || det.abs() <= 1e-12 * scale {
        return false;
    }
    let inv = 1.0 / det;
    let tvec = p0 - tri[0];
    let u = tvec.dot(pvec) * inv;
    if !(1e-9..=1.0 - 1e-9).contains(&u) {
        return false;
    }
    let qvec = tvec.cross(e1);
    let v = dir.dot(qvec) * inv;
    if v < 1e-9 || u + v > 1.0 - 1e-9 {
        return false;
    }
    let t = e2.dot(qvec) * inv;
    t > 1e-9 && t < 1.0 - 1e-9
}

/// True when two triangles genuinely cross (no shared vertices assumed).
pub fn tri_tri_intersect(a: [Vec3; 3], b: [Vec3; 3]) -> bool {
    for k in 0..3 {
        if seg_tri_interior(a[k], a[(k + 1) % 3], b) {
            return true;
        }
        if seg_tri_interior(b[k], b[(k + 1) % 3], a) {
            return true;
        }
    }
    false
}

/// Find pairs of non-adjacent triangles whose interiors cross. Stops after
/// `max_pairs` pairs.
pub fn find_intersecting_pairs(
    mesh: &Mesh,
    active: Option<&[bool]>,
    max_pairs: usize,
) -> Vec<(u32, u32)> {
    let Some(bvh) = build_bvh(mesh, active) else {
        return Vec::new();
    };
    let nodes = &bvh.nodes;
    let order = &bvh.order;
    let tris = &mesh.tris;
    let pos = &mesh.positions;
    let mut pairs: Vec<(u32, u32)> = Vec::new();

    let check_pair = |fi: u32, fj: u32, pairs: &mut Vec<(u32, u32)>| -> bool {
        let t1 = tris[fi as usize];
        let t2 = tris[fj as usize];
        if shares_vertex(t1, t2) {
            return false;
        }
        let a = [
            pos[t1[0] as usize],
            pos[t1[1] as usize],
            pos[t1[2] as usize],
        ];
        let b = [
            pos[t2[0] as usize],
            pos[t2[1] as usize],
            pos[t2[2] as usize],
        ];
        if tri_tri_intersect(a, b) {
            let p = if fi < fj { (fi, fj) } else { (fj, fi) };
            pairs.push(p);
            return pairs.len() >= max_pairs;
        }
        false
    };

    let mut node_stack = vec![(0u32, 0u32)];
    while let Some((ia, ib)) = node_stack.pop() {
        if pairs.len() >= max_pairs {
            break;
        }
        let na = &nodes[ia as usize];
        let nb = &nodes[ib as usize];
        if ia != ib && !na.aabb.overlaps(&nb.aabb) {
            continue;
        }
        if na.is_leaf() && nb.is_leaf() {
            let (sa, ea) = (na.start, na.end);
            let (sb, eb) = (nb.start, nb.end);
            if ia == ib {
                'outer_same: for i in sa..ea {
                    for j in (i + 1)..ea {
                        let fi = order[i as usize];
                        let fj = order[j as usize];
                        if check_pair(fi, fj, &mut pairs) {
                            break 'outer_same;
                        }
                    }
                }
            } else {
                'outer_cross: for i in sa..ea {
                    for j in sb..eb {
                        let fi = order[i as usize];
                        let fj = order[j as usize];
                        if check_pair(fi, fj, &mut pairs) {
                            break 'outer_cross;
                        }
                    }
                }
            }
        } else if ia == ib {
            node_stack.push((na.left, na.left));
            node_stack.push((na.right, na.right));
            node_stack.push((na.left, na.right));
        } else {
            let a_leaf = na.is_leaf();
            let b_leaf = nb.is_leaf();
            if !a_leaf && (b_leaf || na.end >= nb.end) {
                node_stack.push((na.left, ib));
                node_stack.push((na.right, ib));
            } else {
                node_stack.push((ia, nb.left));
                node_stack.push((ia, nb.right));
            }
        }
    }
    pairs
}

/// Count intersecting triangle pairs (capped at `max_pairs`).
pub fn count_self_intersections(mesh: &Mesh, active: Option<&[bool]>, max_pairs: usize) -> usize {
    find_intersecting_pairs(mesh, active, max_pairs).len()
}

/// Reusable median-split BVH over a mesh's triangles for repeated
/// candidate-triangle intersection queries (D-F13-7 fill validation). The
/// index stores only topology/order; queries read positions/tris from the
/// passed mesh, so triangles appended to the mesh after build do not
/// invalidate stored indices for the original prefix.
pub struct TriangleIndex {
    bvh: Bvh,
}

impl TriangleIndex {
    pub fn build(mesh: &Mesh, active: Option<&[bool]>) -> Option<Self> {
        build_bvh(mesh, active).map(|bvh| Self { bvh })
    }

    /// Count old triangles crossing `tri` (sharing a vertex is skipped,
    /// matching `find_intersecting_pairs` / `tri_tri_intersect` semantics).
    /// `tri` uses `mesh.positions` vertex ids.
    pub fn count_intersections(&self, mesh: &Mesh, tri: [u32; 3]) -> usize {
        if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
            return 0;
        }
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            mesh.positions.get(tri[0] as usize),
            mesh.positions.get(tri[1] as usize),
            mesh.positions.get(tri[2] as usize),
        ) else {
            return 0;
        };
        let a = [p0, p1, p2];
        let bb = tri_aabb(p0, p1, p2);
        let mut hits = 0usize;
        let mut stack = vec![0u32];
        while let Some(ni) = stack.pop() {
            let node = &self.bvh.nodes[ni as usize];
            if !node.aabb.overlaps(&bb) {
                continue;
            }
            if node.is_leaf() {
                for oi in node.start..node.end {
                    let fi = self.bvh.order[oi as usize];
                    let old = mesh.tris[fi as usize];
                    if shares_vertex(old, tri) {
                        continue;
                    }
                    let (Some(&q0), Some(&q1), Some(&q2)) = (
                        mesh.positions.get(old[0] as usize),
                        mesh.positions.get(old[1] as usize),
                        mesh.positions.get(old[2] as usize),
                    ) else {
                        continue;
                    };
                    if tri_tri_intersect(a, [q0, q1, q2]) {
                        hits += 1;
                    }
                }
            } else {
                stack.push(node.left);
                stack.push(node.right);
            }
        }
        hits
    }

    pub fn intersects(&self, mesh: &Mesh, tri: [u32; 3]) -> bool {
        self.count_intersections(mesh, tri) > 0
    }

    /// Visit triangles whose geometry crosses the arbitrary candidate triangle
    /// `a` (which may use moved/nonexistent vertex coordinates). `with_face`
    /// returns true to stop and report a hit. Shared-vertex/semantic filtering
    /// is left to the caller (D-F14-4 bowtie validation).
    pub fn any_intersection_where(
        &self,
        mesh: &Mesh,
        a: [Vec3; 3],
        mut with_face: impl FnMut(u32) -> bool,
    ) -> bool {
        let bb = tri_aabb(a[0], a[1], a[2]);
        let mut stack = vec![0u32];
        while let Some(ni) = stack.pop() {
            let node = &self.bvh.nodes[ni as usize];
            if !node.aabb.overlaps(&bb) {
                continue;
            }
            if node.is_leaf() {
                for oi in node.start..node.end {
                    let fi = self.bvh.order[oi as usize];
                    let old = mesh.tris[fi as usize];
                    let (Some(&q0), Some(&q1), Some(&q2)) = (
                        mesh.positions.get(old[0] as usize),
                        mesh.positions.get(old[1] as usize),
                        mesh.positions.get(old[2] as usize),
                    ) else {
                        continue;
                    };
                    if tri_tri_intersect(a, [q0, q1, q2]) && with_face(fi) {
                        return true;
                    }
                }
            } else {
                stack.push(node.left);
                stack.push(node.right);
            }
        }
        false
    }
}
