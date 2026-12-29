// SPDX-License-Identifier: MIT
//! Hole filling: project a boundary loop to its best-fit plane, run a
//! constrained Delaunay triangulation with the loop edges as constraints
//! (Liepa-style), and stitch the resulting triangles into the mesh.
//!
//! Interior-point refinement (true Liepa) is not needed for the Phase 0
//! corpus (holes are small); planar CDT keeps existing boundary vertices only,
//! so a flat hole is restored exactly and a curved hole gets a flat-ish patch.

use fettle_geom::{FxHashMap, Mesh, Vec3};
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
use std::collections::HashSet;

#[inline]
fn edge_pair(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

#[inline]
fn edge_key(a: u32, b: u32) -> u64 {
    let (lo, hi) = edge_pair(a, b);
    ((lo as u64) << 32) | hi as u64
}

/// Undirected edge -> incident face count for the current mesh. Shared by the
/// repair fill loop so each hole does not rebuild the full mesh edge table.
pub(crate) fn edge_counts(mesh: &Mesh) -> FxHashMap<u64, u32> {
    let mut counts: FxHashMap<u64, u32> = FxHashMap::default();
    for t in &mesh.tris {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        for k in 0..3 {
            *counts.entry(edge_key(t[k], t[(k + 1) % 3])).or_insert(0) += 1;
        }
    }
    counts
}

/// Existing mesh edges between non-consecutive loop vertices must not be used
/// as fill diagonals: adding the two triangles of a fill patch on such an edge
/// recreates a non-manifold edge (3 faces for a boundary edge, 4 for an
/// interior edge in a pinched hole). Uses the shared edge-count map instead of
/// rebuilding the mesh edge table per loop.
fn forbidden_loop_diagonals(
    loop_verts: &[u32],
    consecutive: &HashSet<(u32, u32)>,
    edge_counts: &FxHashMap<u64, u32>,
) -> HashSet<(u32, u32)> {
    let n = loop_verts.len();
    let mut forbidden = HashSet::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let p = edge_pair(loop_verts[i], loop_verts[j]);
            if consecutive.contains(&p) {
                continue;
            }
            if edge_counts
                .get(&edge_key(loop_verts[i], loop_verts[j]))
                .copied()
                .unwrap_or(0)
                >= 1
            {
                forbidden.insert(p);
            }
        }
    }
    forbidden
}

fn min_area_fill(
    pts2: &[Point2<f64>],
    loop_verts: &[u32],
    forbidden: &HashSet<(u32, u32)>,
) -> Option<Vec<[u32; 3]>> {
    let n = loop_verts.len();
    if !(3..=256).contains(&n) {
        return None;
    }
    let diag_forbidden = |i: usize, j: usize| -> bool {
        if j == i + 1 || (i == 0 && j == n - 1) {
            return false;
        }
        forbidden.contains(&edge_pair(loop_verts[i], loop_verts[j]))
    };
    let area2 = |i: usize, k: usize, j: usize| -> f64 {
        let a = pts2[i];
        let b = pts2[k];
        let c = pts2[j];
        ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs()
    };
    let mut dp = vec![vec![f64::INFINITY; n]; n];
    let mut split = vec![vec![usize::MAX; n]; n];
    for i in 0..n.saturating_sub(1) {
        dp[i][i + 1] = 0.0;
    }
    for len in 2..n {
        for i in 0..n - len {
            let j = i + len;
            if diag_forbidden(i, j) {
                continue;
            }
            for k in (i + 1)..j {
                if !dp[i][k].is_finite() || !dp[k][j].is_finite() {
                    continue;
                }
                if diag_forbidden(i, k) || diag_forbidden(k, j) {
                    continue;
                }
                let cost = dp[i][k] + dp[k][j] + area2(i, k, j);
                if cost < dp[i][j] {
                    dp[i][j] = cost;
                    split[i][j] = k;
                }
            }
        }
    }
    if !dp[0][n - 1].is_finite() {
        return None;
    }
    fn reconstruct(
        i: usize,
        j: usize,
        split: &[Vec<usize>],
        pts2: &[Point2<f64>],
        loop_verts: &[u32],
        out: &mut Vec<[u32; 3]>,
    ) {
        if j <= i + 1 {
            return;
        }
        let k = split[i][j];
        if k == usize::MAX {
            return;
        }
        let a = pts2[i];
        let b = pts2[k];
        let c = pts2[j];
        let area2 = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area2.abs() > 1e-24 {
            // Emit triangles in loop combinatorial order (i < k < j), never
            // by projected area sign: a non-planar hole can project folded so
            // one valid triangle's 2D area is negative, and flipping only that
            // triangle breaks winding consistency with its neighbours.
            out.push([loop_verts[i], loop_verts[k], loop_verts[j]]);
        }
        reconstruct(i, k, split, pts2, loop_verts, out);
        reconstruct(k, j, split, pts2, loop_verts, out);
    }
    let mut out = Vec::new();
    reconstruct(0, n - 1, &split, pts2, loop_verts, &mut out);
    if out.is_empty() { None } else { Some(out) }
}

/// Combinatorial sanity check for a triangulation of a simple loop: every
/// loop edge must be used exactly once, no edge more than twice, and the
/// triangle count must be `n - 2`. Spade's `inner_faces()` covers the convex
/// hull of the projected loop, so a non-convex or near-degenerate projection
/// can include triangles outside the polygon or covering a loop vertex
/// internally; reject those and fall back to the index-order DP triangulation.
pub(crate) fn patch_is_loop_triangulation(tris: &[[u32; 3]], loop_verts: &[u32]) -> bool {
    let n = loop_verts.len();
    if n < 3 || tris.is_empty() {
        return false;
    }
    // Collect the actual directed traversals per undirected edge. A valid
    // fill patch must satisfy the boundary loop's winding: loop edges are
    // traversed once in loop direction (opposite the adjacent existing face),
    // every interior edge once in each direction, and any other edge is
    // balanced. This also handles pinched loops that repeat a vertex (two
    // subloops sharing one vertex), where a fan/min-area fill is several
    // triangles around the repeated vertex rather than one n-2 triangulation.
    let mut dirs: std::collections::HashMap<(u32, u32), Vec<(u32, u32)>> =
        std::collections::HashMap::new();
    let mut sorted_faces: HashSet<[u32; 3]> = HashSet::new();
    for t in tris {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            return false;
        }
        let mut key = *t;
        key.sort_unstable();
        if !sorted_faces.insert(key) {
            return false;
        }
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            dirs.entry(edge_pair(u, v)).or_default().push((u, v));
        }
    }
    let mut loop_edges: std::collections::HashMap<(u32, u32), Vec<(u32, u32)>> =
        std::collections::HashMap::new();
    for i in 0..n {
        let (u, v) = (loop_verts[i], loop_verts[(i + 1) % n]);
        if u == v {
            return false;
        }
        loop_edges.entry(edge_pair(u, v)).or_default().push((u, v));
    }
    for (key, expected) in &loop_edges {
        let Some(occ) = dirs.get(key) else {
            return false;
        };
        // Same multiset of directed traversals as the loop (normally exactly
        // one occurrence in loop direction).
        let mut got = occ.clone();
        let mut want = expected.clone();
        got.sort_unstable();
        want.sort_unstable();
        if got != want {
            return false;
        }
    }
    for (key, occ) in &dirs {
        if loop_edges.contains_key(key) {
            continue;
        }
        match occ.as_slice() {
            [(a, b), (c, d)] if (*a, *b) == (*d, *c) => {}
            _ => return false,
        }
    }
    true
}

/// Simple fan triangulation fallback for loops where planar CDT fails.
pub fn fan_fill(loop_verts: &[u32]) -> Vec<[u32; 3]> {
    let n = loop_verts.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    for i in 1..n - 1 {
        out.push([loop_verts[0], loop_verts[i], loop_verts[i + 1]]);
    }
    out
}

/// Fill one boundary loop (vertices in the direction fill triangles must
/// traverse them). Returns `None` if the loop cannot be projected or
/// triangulated. Builds the mesh edge-count map for callers filling a single
/// loop; the repair pipeline uses [`fill_loop_with_counts`] with a shared map.
pub fn fill_loop(mesh: &Mesh, loop_verts: &[u32]) -> Option<Vec<[u32; 3]>> {
    let counts = edge_counts(mesh);
    fill_loop_with_counts(mesh, loop_verts, &counts)
}

/// [`fill_loop`] with a precomputed (and maintained) undirected edge face-count
/// map, so filling many holes does not rebuild the full edge table per loop.
pub(crate) fn fill_loop_with_counts(
    mesh: &Mesh,
    loop_verts: &[u32],
    edge_counts: &FxHashMap<u64, u32>,
) -> Option<Vec<[u32; 3]>> {
    let n = loop_verts.len();
    if n < 3 {
        return None;
    }
    let mut pts3: Vec<Vec3> = Vec::with_capacity(n);
    for &vi in loop_verts {
        let p = *mesh.positions.get(vi as usize)?;
        if !p.is_finite() {
            return None;
        }
        pts3.push(p);
    }
    // Newell's method: robust polygon normal.
    let mut normal = Vec3::ZERO;
    for i in 0..n {
        let a = pts3[i];
        let b = pts3[(i + 1) % n];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    let nlen = normal.length();
    if nlen <= 0.0 || !nlen.is_finite() {
        return None;
    }
    let normal = normal / nlen;
    // Orthonormal basis with u x v = normal.
    let helper = if normal.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u = normal.cross(helper).normalized();
    let v = normal.cross(u);
    let pts2: Vec<Point2<f64>> = pts3
        .iter()
        .map(|p| Point2::new(p.dot(u), p.dot(v)))
        .collect();
    for p in &pts2 {
        if !p.x.is_finite() || !p.y.is_finite() {
            return None;
        }
    }
    let consecutive: HashSet<(u32, u32)> = (0..n)
        .map(|i| edge_pair(loop_verts[i], loop_verts[(i + 1) % n]))
        .collect();
    let forbidden = forbidden_loop_diagonals(loop_verts, &consecutive, edge_counts);
    // Spade's coordinate bounds are huge (2^201); our coordinates are mm.
    let edges: Vec<[usize; 2]> = (0..n).map(|i| [i, (i + 1) % n]).collect();
    // `bulk_load_cdt` panics when projected loop constraints intersect (e.g. a
    // non-planar / pinched hole seen from the best-fit plane; found by
    // fuzz_repair). Use the non-panicking loader, reject any conflict or
    // duplicate-point collapse, and fall back to the minimum-area DP
    // triangulation (which also avoids already-existing mesh chords) before
    // giving up. A blind fan fallback here could reuse an existing interior
    // edge and recreate a non-manifold edge.
    let mut conflicted = false;
    let cdt = ConstrainedDelaunayTriangulation::<Point2<f64>>::try_bulk_load_cdt(
        pts2.clone(),
        edges,
        |_| conflicted = true,
    )
    .ok();
    let fallback = || {
        min_area_fill(&pts2, loop_verts, &forbidden)
            .filter(|tris| patch_is_loop_triangulation(tris, loop_verts))
    };
    let Some(cdt) = cdt.filter(|c| !conflicted && c.num_vertices() == n) else {
        return fallback();
    };
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for face in cdt.inner_faces() {
        let vs = face.vertices();
        let mut idx = [
            vs[0].fix().index(),
            vs[1].fix().index(),
            vs[2].fix().index(),
        ];
        if idx.iter().any(|&i| i >= n) {
            return fallback();
        }
        idx.sort_unstable();
        let a = pts2[idx[0]];
        let b = pts2[idx[1]];
        let c = pts2[idx[2]];
        let area2 = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
        if area2.abs() <= 1e-24 {
            continue;
        }
        // Orient every fill triangle by loop index order (indices 0..n run in
        // the direction fill triangles must traverse the loop), independent of
        // Spade's iteration order and the projected area sign.
        let t = [loop_verts[idx[0]], loop_verts[idx[1]], loop_verts[idx[2]]];
        // Skip fill triangles that project to zero area in 3D.
        let p0 = pts3[idx[0]];
        let p1 = pts3[idx[1]];
        let p2 = pts3[idx[2]];
        if (p1 - p0).cross(p2 - p0).length_sq() <= 0.0 {
            continue;
        }
        tris.push(t);
    }
    if tris.is_empty() {
        return fallback();
    }
    // Spade triangulates the convex hull of the projected points; a non-convex
    // or near-degenerate projection can yield triangles outside the loop or a
    // vertex covered internally. Only accept a real, correctly wound
    // triangulation of the loop.
    if !patch_is_loop_triangulation(&tris, loop_verts) {
        return fallback();
    }
    let uses_forbidden = tris.iter().any(|t| {
        (0..3).any(|k| {
            let p = edge_pair(t[k], t[(k + 1) % 3]);
            !consecutive.contains(&p) && forbidden.contains(&p)
        })
    });
    if uses_forbidden {
        // CDT picked an already-existing mesh edge as a diagonal; switch to a
        // minimum-area triangulation that avoids forbidden diagonals.
        return fallback();
    }
    Some(tris)
}

fn polygon_triangulations(n: usize) -> Vec<Vec<[u16; 3]>> {
    fn rec(
        i: usize,
        j: usize,
        cache: &mut std::collections::HashMap<(usize, usize), Vec<Vec<[u16; 3]>>>,
    ) -> Vec<Vec<[u16; 3]>> {
        if j <= i + 1 {
            return vec![Vec::new()];
        }
        if let Some(v) = cache.get(&(i, j)) {
            return v.clone();
        }
        let mut out: Vec<Vec<[u16; 3]>> = Vec::new();
        for k in (i + 1)..j {
            let lefts = rec(i, k, cache);
            let rights = rec(k, j, cache);
            for l in &lefts {
                for r in &rights {
                    let mut tris = Vec::with_capacity(l.len() + r.len() + 1);
                    tris.push([i as u16, k as u16, j as u16]);
                    tris.extend_from_slice(l);
                    tris.extend_from_slice(r);
                    out.push(tris);
                }
            }
        }
        cache.insert((i, j), out.clone());
        out
    }
    if n < 3 {
        return Vec::new();
    }
    let mut cache = std::collections::HashMap::new();
    rec(0, n - 1, &mut cache)
}

/// Enumerate combinatorially valid planar-triangulation candidates of a
/// boundary loop for small loops (<= 10 vertices; Catalan(8) = 1430 for the
/// worst loop). All triangles are emitted in loop order (`i < k < j`), so a
/// candidate never changes winding. Used by the geometry-aware fill retry
/// (D-F13-7) to pick a pair-clean alternative when one exists.
pub(crate) fn alternate_loop_triangulations(
    mesh: &Mesh,
    loop_verts: &[u32],
    edge_counts: &FxHashMap<u64, u32>,
) -> Vec<Vec<[u32; 3]>> {
    let n = loop_verts.len();
    if !(3..=10).contains(&n) {
        return Vec::new();
    }
    let loop_edges: HashSet<u64> = (0..n)
        .map(|i| {
            let a = loop_verts[i];
            let b = loop_verts[(i + 1) % n];
            edge_key(a, b)
        })
        .collect();
    // Repeated loop vertices are pinched loops: the default fill handles the
    // fan/min-area special case that keeps every edge closed; stick to that
    // proven triangulation rather than enumerating index-order alternatives
    // that would need extra topology repair (and previously leaked boundary
    // edges on the owlbear).
    let mut uniq: HashSet<u32> = HashSet::with_capacity(n);
    if loop_verts.iter().any(|v| !uniq.insert(*v)) {
        return Vec::new();
    }
    let mut seen: HashSet<Vec<[u32; 3]>> = HashSet::new();
    let mut out = Vec::new();
    for raw in polygon_triangulations(n) {
        let mut tris: Vec<[u32; 3]> = Vec::with_capacity(raw.len());
        let mut ok = true;
        for [a, b, c] in raw {
            let t = [
                loop_verts[a as usize],
                loop_verts[b as usize],
                loop_verts[c as usize],
            ];
            if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                ok = false;
                break;
            }
            let (Some(&p0), Some(&p1), Some(&p2)) = (
                mesh.positions.get(t[0] as usize),
                mesh.positions.get(t[1] as usize),
                mesh.positions.get(t[2] as usize),
            ) else {
                ok = false;
                break;
            };
            if (p1 - p0).cross(p2 - p0).length_sq() <= 0.0 {
                ok = false;
                break;
            }
            // Reject a candidate that reuses an existing non-loop mesh edge
            // as a triangulation diagonal: fill_patch_is_valid would only let
            // it through as a balanced degree-4 pinch, creating downstream
            // pinch-split work/boundary risk that the default patch avoids.
            for k in 0..3 {
                let key = edge_key(t[k], t[(k + 1) % 3]);
                if !loop_edges.contains(&key) && edge_counts.get(&key).copied().unwrap_or(0) > 0 {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
            tris.push(t);
        }
        if !ok || !patch_is_loop_triangulation(&tris, loop_verts) {
            continue;
        }
        // The caller's fill_patch_is_valid makes the final combinatorial
        // decision (existing chords / duplicate faces); key candidates by the
        // sorted face list so duplicate triangulations collapse.
        let mut key_tris = tris;
        key_tris.sort_unstable();
        let key = key_tris.clone();
        if seen.insert(key) {
            out.push(key_tris);
        }
    }
    out
}

pub(crate) fn sorted_tri_key(tris: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let mut k = tris.to_vec();
    k.sort_unstable();
    k
}

/// Choose the fill triangulation: prefer the default when it has no geometric
/// conflicts; otherwise take the first combinatorially valid alternative with
/// zero conflicts; if none is clean, keep the default (or the first valid
/// alternative when the default is combinatorially invalid). Never rejects a
/// patch purely for geometric conflicts in default repair (D-F13-7 keeps
/// watertightness as the hard constraint).
type FillChoice = Result<(Option<Vec<[u32; 3]>>, bool, usize), ()>;

pub(crate) fn choose_fill_candidate<V, C, P>(
    default: &[[u32; 3]],
    alternatives: &[Vec<[u32; 3]>],
    mut valid: V,
    mut conflicts: C,
    mut poll: P,
) -> FillChoice
where
    V: FnMut(&[[u32; 3]]) -> bool,
    C: FnMut(&[[u32; 3]]) -> usize,
    P: FnMut() -> bool,
{
    let default_valid = valid(default);
    let mut chosen = default.to_vec();
    let mut chosen_valid = default_valid;
    let mut chosen_conflicts = if default_valid {
        conflicts(default)
    } else {
        usize::MAX
    };
    if !poll() {
        return Err(());
    }
    let mut chosen_is_alt = false;
    let key = sorted_tri_key(default);
    if !chosen_valid || chosen_conflicts > 0 {
        let mut fallback_alt: Option<(Vec<[u32; 3]>, usize)> = None;
        for alt in alternatives {
            if !poll() {
                return Err(());
            }
            if !valid(alt) || sorted_tri_key(alt) == key {
                continue;
            }
            let conflicts = conflicts(alt);
            if conflicts == 0 {
                chosen = alt.clone();
                chosen_valid = true;
                chosen_conflicts = 0;
                chosen_is_alt = true;
                break;
            }
            if !chosen_valid && fallback_alt.is_none() {
                fallback_alt = Some((alt.clone(), conflicts));
            }
        }
        if !chosen_valid && let Some((alt, conflicts)) = fallback_alt {
            chosen = alt;
            chosen_valid = true;
            chosen_conflicts = conflicts;
            chosen_is_alt = true;
        }
    }
    if chosen_valid {
        Ok((Some(chosen), chosen_is_alt, chosen_conflicts))
    } else {
        Ok((None, false, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fettle_geom::{Mesh, Vec3, triangle_area};

    /// Concave L-shaped hole: Spade's inner_faces covers the convex hull, so
    /// the old CDT path could return triangles outside the polygon. The fill
    /// must be a real triangulation of the loop (n-2 triangles, total area
    /// equal to the polygon area).
    #[test]
    fn concave_hole_triangulates_inside_polygon() {
        let pts = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(2.0, 1.0, 0.0),
            Vec3::new(1.2, 1.0, 0.0),
            Vec3::new(1.2, 2.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
        ];
        let mesh = Mesh {
            positions: pts.to_vec(),
            tris: Vec::new(),
        };
        let tris = fill_loop(&mesh, &[0, 1, 2, 3, 4, 5]).expect("concave loop must fill");
        assert_eq!(
            tris.len(),
            4,
            "simple hexagon must triangulate into 4 triangles"
        );
        let mut area = 0.0;
        for t in &tris {
            let a = pts[t[0] as usize];
            let b = pts[t[1] as usize];
            let c = pts[t[2] as usize];
            area += triangle_area(a, b, c);
        }
        assert!(
            (area - 3.2).abs() < 1e-9,
            "triangulation covers {area}, polygon area is 3.2"
        );
        assert!(patch_is_loop_triangulation(&tris, &[0, 1, 2, 3, 4, 5]));
    }

    /// Non-planar four-vertex hole whose best-fit projection folds: one loop
    /// triangle has negative projected area while the loop order is correct.
    /// The fill patch must still follow loop winding (this used to reverse the
    /// negative-area triangle, leaving 3 inconsistent edges for the repair).
    #[test]
    fn folded_nonplanar_loop_fill_keeps_loop_winding() {
        let pts = [
            Vec3::new(0.1, 0.2, 0.0),
            Vec3::new(1.3, 0.1, 0.2),
            Vec3::new(-0.2, 1.1, 0.1),
            Vec3::new(0.3, 0.2, 1.4),
        ];
        let mesh = Mesh {
            positions: pts.to_vec(),
            tris: vec![[0, 1, 2], [0, 2, 3]],
        };
        let loops = fettle_geom::boundary_loops(&mesh);
        assert_eq!(loops.len(), 1);
        let lp = &loops[0];
        let tris = fill_loop(&mesh, lp).expect("folded non-planar loop must fill");
        assert!(
            patch_is_loop_triangulation(&tris, lp),
            "fill patch winding must match the boundary loop: loop={lp:?} tris={tris:?}"
        );
    }

    #[test]
    fn fill_avoids_existing_interior_chords() {
        // Square loop with an existing interior diagonal (0,2) between two
        // opposite loop vertices: the fill must use the other diagonal.
        let pts = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let mesh = Mesh {
            positions: pts.to_vec(),
            tris: vec![[0, 2, 3], [0, 1, 2]],
        };
        let tris = fill_loop(&mesh, &[0, 1, 2, 3]).expect("square loop must fill");
        assert_eq!(tris.len(), 2);
        assert!(
            tris.iter().all(|t| {
                let mut k = *t;
                k.sort_unstable();
                k != [0, 1, 2] && k != [0, 2, 3]
            }),
            "fill must not duplicate existing faces: {tris:?}"
        );
        // Existing interior edge (0,2) must not be used as a diagonal.
        let uses_02 = tris.iter().any(|t| {
            (0..3).any(|k| {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                (a == 0 && b == 2) || (a == 2 && b == 0)
            })
        });
        assert!(!uses_02, "fill reused existing interior edge: {tris:?}");
    }

    #[test]
    fn fill_candidate_validation_picks_clean_alternative_triangulation() {
        // Non-planar quadrilateral hole: diagonal 0-2 fills [0,1,2] in z=0;
        // diagonal 1-3 fills [0,1,3] at z = y/2 (0.125 at y=0.25). A small
        // wall crossing only z=0 hits the first triangulation, not the second.
        let mesh = Mesh {
            positions: vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(2.0, 0.0, 0.0),
                Vec3::new(2.0, 2.0, 0.0),
                Vec3::new(0.0, 2.0, 1.0),
                // Near-wall triangle around (1.5, 0.25) in z in [-0.1, 0.02].
                Vec3::new(1.35, 0.15, -0.1),
                Vec3::new(1.65, 0.15, -0.1),
                Vec3::new(1.5, 0.32, 0.02),
            ],
            tris: vec![[4, 5, 6]],
        };
        let loop_verts = [0u32, 1, 2, 3];
        let counts = edge_counts(&mesh);
        let alts = alternate_loop_triangulations(&mesh, &loop_verts, &counts);
        assert_eq!(alts.len(), 2, "4-loop has two triangulations: {alts:?}");
        let index = fettle_geom::TriangleIndex::build(&mesh, None).expect("wall index");
        let conflict =
            |tris: &[[u32; 3]]| crate::patch_geometry_conflicts(Some(&index), &mesh, &[], tris);
        let mut conflicting = None;
        let mut clean = None;
        for cand in &alts {
            let c = conflict(cand);
            if c > 0 {
                conflicting = Some(cand.clone());
            } else {
                clean = Some(cand.clone());
            }
        }
        let conflicting = conflicting.expect("one triangulation must hit the wall");
        let clean = clean.expect("the alternative must be pair-clean");
        assert!(conflict(&conflicting) > 0);
        assert_eq!(conflict(&clean), 0);
        // Default conflicting -> clean alternative selected.
        let (chosen, is_alt, conf) =
            choose_fill_candidate(&conflicting, &alts, |_| true, |t| conflict(t), || true)
                .expect("not cancelled");
        let chosen = chosen.expect("candidate chosen");
        assert_eq!(conf, 0);
        assert!(is_alt, "must report the alternative was chosen");
        assert_eq!(sorted_tri_key(&chosen), sorted_tri_key(&clean));
        // Default clean -> default kept.
        let (chosen2, is_alt2, conf2) =
            choose_fill_candidate(&clean, &alts, |_| true, |t| conflict(t), || true)
                .expect("not cancelled");
        assert!(!is_alt2 && conf2 == 0);
        assert_eq!(chosen2.unwrap(), clean);
        // No clean alternative -> default kept (never rejected by default).
        let (chosen3, is_alt3, conf3) = choose_fill_candidate(
            &conflicting,
            std::slice::from_ref(&conflicting),
            |_| true,
            |t| conflict(t),
            || true,
        )
        .expect("not cancelled");
        assert!(!is_alt3 && conf3 > 0);
        assert_eq!(chosen3.unwrap(), conflicting);
    }
}
