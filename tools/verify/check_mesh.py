#!/usr/bin/env python3
"""Independent mesh verifier for Fettle Phase 0 (Python 3 stdlib only).

Reads binary/ASCII STL and OBJ, welds the triangle soup, and reports topology
and geometry statistics. Shares NO code with the Rust implementation under
test: this tool exists so the team cannot grade its own homework.

Definitions (kept in sync with docs/phase0/testplan.md):
  * Weld tolerance: 1e-6 * bbox diagonal (min 1e-12), override with --weld-eps.
    Relative so tiny (1e-6) and huge (1e9) models keep their topology.
  * Boundary edge: undirected welded edge with exactly 1 incident triangle.
  * Non-manifold edge: undirected welded edge with >2 incident triangles.
  * Orientation-inconsistent edge: exactly 2 incident triangles that traverse
    the edge in the SAME direction (should be opposite for a consistent shell).
  * Non-manifold (bowtie) vertex: incident triangles split into >1 fan.
  * Degenerate triangle: repeated welded vertex, or area <= 1e-12 * diag^2.
  * closed_manifold: >=1 triangle, no non-finite/degenerate triangles,
    boundary_edges == 0, non_manifold_edges == 0, non_manifold_vertices == 0.
  * watertight: closed_manifold AND orientation_inconsistent_edges == 0
    AND signed_volume > 0 AND no parse errors.
  * signed_volume: (1/6) * sum over triangles of v0 . (v1 x v2),
    reported only when closed_manifold (null otherwise).

Exit codes: 0 = parsed + watertight, 1 = parsed + not watertight,
2 = parse/IO error.
"""
from __future__ import annotations

import argparse
import json
import math
import struct
import sys
from pathlib import Path


# ---------------------------------------------------------------- parsing

def parse_binary_stl(data: bytes):
    errors, warnings, tris = [], [], []
    if len(data) < 84:
        return tris, [f"binary STL too short: {len(data)} bytes (< 84-byte header)"], warnings
    count = struct.unpack_from("<I", data, 80)[0]
    expected = 84 + 50 * count
    if len(data) != expected:
        if len(data) < expected:
            errors.append(
                f"truncated binary STL: header declares {count} triangles ({expected} bytes), "
                f"file has {len(data)} bytes"
            )
        else:
            errors.append(
                f"trailing bytes in binary STL: header declares {count} triangles ({expected} bytes), "
                f"file has {len(data)} bytes"
            )
    available = max(0, (len(data) - 84) // 50)
    n = min(count, available)
    for i in range(n):
        vals = struct.unpack_from("<12f", data, 84 + 50 * i)
        # vals[0:3] is the stored facet normal; deliberately ignored: winding
        # is recomputed from vertex order (stored normals can be garbage).
        tris.append((
            (vals[3], vals[4], vals[5]),
            (vals[6], vals[7], vals[8]),
            (vals[9], vals[10], vals[11]),
        ))
    return tris, errors, warnings


def parse_ascii_stl(text: str):
    errors, tris = [], []
    loop = []
    in_facet = False
    saw_solid = False
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line:
            continue
        parts = line.split()
        key = parts[0].lower()
        if key == "solid":
            saw_solid = True
        elif key == "facet":
            in_facet = True
            loop = []
        elif key == "vertex":
            if len(parts) < 4:
                errors.append(f"line {lineno}: vertex needs 3 coordinates: {line!r}")
                continue
            try:
                pt = (float(parts[1]), float(parts[2]), float(parts[3]))
            except ValueError:
                errors.append(f"line {lineno}: cannot parse vertex coordinates: {line!r}")
                continue
            loop.append(pt)
        elif key == "endfacet":
            if len(loop) >= 3:
                for k in range(1, len(loop) - 1):
                    tris.append((loop[0], loop[k], loop[k + 1]))
            elif loop:
                errors.append(f"line {lineno}: facet has {len(loop)} vertices (< 3)")
            loop = []
            in_facet = False
    if in_facet or loop:
        errors.append("unterminated facet at end of ASCII STL")
    if not saw_solid and not tris and not errors:
        errors.append("no solid/facet data found in ASCII STL")
    return tris, errors, []


def parse_obj(text: str):
    errors, tris, verts = [], [], []
    used = set()
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        key = parts[0].lower()
        if key == "v":
            if len(parts) < 4:
                errors.append(f"line {lineno}: malformed v line")
                continue
            try:
                verts.append((float(parts[1]), float(parts[2]), float(parts[3])))
            except ValueError:
                errors.append(f"line {lineno}: cannot parse vertex coordinates")
        elif key == "f":
            if len(parts) < 4:
                errors.append(f"line {lineno}: face needs >=3 vertices")
                continue
            idxs = []
            for tok in parts[1:]:
                head = tok.split("/")[0]
                try:
                    i = int(head)
                except ValueError:
                    errors.append(f"line {lineno}: bad face index {tok!r}")
                    idxs = None
                    break
                i = len(verts) + i if i < 0 else i - 1
                if not (0 <= i < len(verts)):
                    errors.append(f"line {lineno}: face index out of range {tok!r}")
                    idxs = None
                    break
                idxs.append(i)
            if idxs:
                used.update(idxs)
                for k in range(1, len(idxs) - 1):
                    tris.append((verts[idxs[0]], verts[idxs[k]], verts[idxs[k + 1]]))
    return tris, errors, [], {"loose_vertices": len(verts) - len(used)}


def load_mesh(path: Path):
    data = path.read_bytes()
    size = len(data)
    if size == 0:
        return "unknown", [], ["empty file"], size, {}
    if path.suffix.lower() == ".obj":
        tris, errors, warnings, meta = parse_obj(data.decode("utf-8", errors="replace"))
        return "obj", tris, errors, size, meta
    if size >= 84:
        count = struct.unpack_from("<I", data, 80)[0]
        if 84 + 50 * count == size:
            tris, errors, warnings = parse_binary_stl(data)
            return "binary_stl", tris, errors, size, {}
    probe = data[:2048]
    head = probe[:512].decode("utf-8", errors="ignore").lstrip().lower()
    if head.startswith("solid") or b"facet" in probe.lower():
        tris, errors, warnings = parse_ascii_stl(data.decode("utf-8", errors="replace"))
        return "ascii_stl", tris, errors, size, {}
    if size >= 84:
        tris, errors, warnings = parse_binary_stl(data)
        return "binary_stl", tris, errors, size, {}
    return "unknown", [], ["unrecognised mesh format (not binary STL / ASCII STL / OBJ)"], size, {}


# ---------------------------------------------------------------- analysis

def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _seg_tri_intersect(p, q, a, b, c, eps=1e-9):
    """Strict segment-through-triangle-interior test (Moller-Trumbore)."""
    d = _sub(q, p)
    e1 = _sub(b, a)
    e2 = _sub(c, a)
    h = (d[1] * e2[2] - d[2] * e2[1],
         d[2] * e2[0] - d[0] * e2[2],
         d[0] * e2[1] - d[1] * e2[0])
    det = e1[0] * h[0] + e1[1] * h[1] + e1[2] * h[2]
    if abs(det) < 1e-12:
        return False
    inv = 1.0 / det
    s = _sub(p, a)
    u = inv * (s[0] * h[0] + s[1] * h[1] + s[2] * h[2])
    if u < eps or u > 1.0 - eps:
        return False
    qv = (s[1] * e1[2] - s[2] * e1[1],
          s[2] * e1[0] - s[0] * e1[2],
          s[0] * e1[1] - s[1] * e1[0])
    v = inv * (d[0] * qv[0] + d[1] * qv[1] + d[2] * qv[2])
    if v < eps or u + v > 1.0 - eps:
        return False
    t = inv * (e2[0] * qv[0] + e2[1] * qv[1] + e2[2] * qv[2])
    return eps < t < 1.0 - eps


def count_self_intersections(kept, max_tris=4000):
    """Count pairs of non-adjacent triangles whose surfaces cross.

    Conservative: counts only strict edge-through-face crossings; coplanar
    overlaps are covered by duplicate_faces, not here. Returns None if mesh
    is too large for the O(n^2) pair scan.
    """
    n = len(kept)
    if n == 0:
        return 0
    if n > max_tris:
        return None
    boxes = []
    pts = []
    for t, ids, _ in kept:
        a, b, c = t
        mins = (min(a[0], b[0], c[0]), min(a[1], b[1], c[1]), min(a[2], b[2], c[2]))
        maxs = (max(a[0], b[0], c[0]), max(a[1], b[1], c[1]), max(a[2], b[2], c[2]))
        boxes.append((mins, maxs))
        pts.append(t)
    pairs = 0
    for i in range(n):
        ids_i = kept[i][1]
        ti = pts[i]
        bi_min, bi_max = boxes[i]
        for j in range(i + 1, n):
            ids_j = kept[j][1]
            if ids_i[0] in ids_j or ids_i[1] in ids_j or ids_i[2] in ids_j:
                continue  # adjacent triangles legitimately share vertices
            bj_min, bj_max = boxes[j]
            if (bi_max[0] < bj_min[0] or bj_max[0] < bi_min[0] or
                    bi_max[1] < bj_min[1] or bj_max[1] < bi_min[1] or
                    bi_max[2] < bj_min[2] or bj_max[2] < bi_min[2]):
                continue
            tj = pts[j]
            hit = False
            for tri_a, tri_b in ((ti, tj), (tj, ti)):
                a0, a1, a2 = tri_a
                for p, q in ((a0, a1), (a1, a2), (a2, a0)):
                    if _seg_tri_intersect(p, q, tri_b[0], tri_b[1], tri_b[2]):
                        hit = True
                        break
                if hit:
                    break
            if hit:
                pairs += 1
    return pairs


def analyze_triangles(tris, weld_eps=None, loose_vertices=0, self_intersect=True,
                      component_detail=False):
    n_tris = len(tris)
    parse_errors = []
    non_finite = 0
    finite_tris = []
    all_pts = []
    for t in tris:
        if all(math.isfinite(c) for p in t for c in p):
            finite_tris.append(t)
            all_pts.extend(t)
        else:
            non_finite += 1

    if all_pts:
        mins = [min(p[k] for p in all_pts) for k in range(3)]
        maxs = [max(p[k] for p in all_pts) for k in range(3)]
        diag = math.dist(mins, maxs)
    else:
        mins = [0.0, 0.0, 0.0]
        maxs = [0.0, 0.0, 0.0]
        diag = 0.0
    eps = weld_eps if weld_eps is not None else max(diag * 1e-6, 1e-12)
    # Anisotropic / extreme-scale guard: never let the relative weld tolerance
    # exceed 1% of the mesh's shortest non-zero edge, otherwise thin axes of a
    # 1e6-aspect box would collapse (false non-manifold/degenerate flags).
    if weld_eps is None and finite_tris:
        min_edge = None
        for t in finite_tris:
            for p, q in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
                d = math.dist(p, q)
                if d > 0.0 and (min_edge is None or d < min_edge):
                    min_edge = d
        if min_edge is not None:
            eps = min(eps, max(0.01 * min_edge, 1e-12))

    # --- weld vertices with a spatial hash (27-neighbour search)
    reps = []
    cells = {}
    vert_index = []

    def cell_key(p):
        return (math.floor(p[0] / eps), math.floor(p[1] / eps), math.floor(p[2] / eps))

    for t in finite_tris:
        ids = []
        for p in t:
            cx, cy, cz = cell_key(p)
            found = None
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    for dz in (-1, 0, 1):
                        for ri in cells.get((cx + dx, cy + dy, cz + dz), ()):
                            rp = reps[ri]
                            if ((p[0] - rp[0]) ** 2 + (p[1] - rp[1]) ** 2 +
                                    (p[2] - rp[2]) ** 2) <= eps * eps:
                                found = ri
                                break
                        if found is not None:
                            break
                    if found is not None:
                        break
                if found is not None:
                    break
            if found is None:
                found = len(reps)
                reps.append(p)
                cells.setdefault((cx, cy, cz), []).append(found)
            ids.append(found)
        vert_index.append(tuple(ids))

    # --- degenerate filter + per-face area
    area_eps = 1e-12 * diag * diag if diag > 0 else 0.0
    degenerate = 0
    kept = []  # (tri_pts, welded_ids, area)
    for t, ids in zip(finite_tris, vert_index):
        if len(set(ids)) < 3:
            degenerate += 1
            continue
        a, b, c = t
        ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
        vx, vy, vz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
        nx = uy * vz - uz * vy
        ny = uz * vx - ux * vz
        nz = ux * vy - uy * vx
        area = 0.5 * math.sqrt(nx * nx + ny * ny + nz * nz)
        if not math.isfinite(area):
            non_finite += 1
            continue
        if area <= area_eps:
            degenerate += 1
            continue
        kept.append((t, ids, area))

    # --- edge classification
    edges = {}  # (min,max) -> list of directed edges (p,q)
    for _, ids, _ in kept:
        a, b, c = ids
        for p, q in ((a, b), (b, c), (c, a)):
            key = (p, q) if p < q else (q, p)
            edges.setdefault(key, []).append((p, q))

    boundary = nonmanifold_edges = orientation_bad = 0
    for dirs in edges.values():
        n = len(dirs)
        if n == 1:
            boundary += 1
        elif n == 2:
            (p, q), (r, s) = dirs
            if not (p == s and q == r):
                orientation_bad += 1
        else:
            nonmanifold_edges += 1

    # --- non-manifold (bowtie) vertices: >1 fan of incident faces
    vertex_faces = {}
    for fi, (_, ids, _) in enumerate(kept):
        for v in set(ids):
            vertex_faces.setdefault(v, []).append(fi)
    nonmanifold_vertices = 0
    for v, faces in vertex_faces.items():
        if len(faces) < 2:
            continue
        parent = {f: f for f in faces}

        def find(x):
            while parent[x] != x:
                parent[x] = parent[parent[x]]
                x = parent[x]
            return x

        first_by_neighbor = {}
        for fi in faces:
            for w in kept[fi][1]:
                if w == v:
                    continue
                key = (v, w) if v < w else (w, v)
                if key in first_by_neighbor:
                    ra, rb = find(fi), find(first_by_neighbor[key])
                    if ra != rb:
                        parent[ra] = rb
                else:
                    first_by_neighbor[key] = fi
        if len({find(f) for f in faces}) > 1:
            nonmanifold_vertices += 1

    # --- duplicate faces (same 3 welded vertices, any winding)
    seen_faces = set()
    duplicate_faces = 0
    for _, ids, _ in kept:
        key = tuple(sorted(ids))
        if key in seen_faces:
            duplicate_faces += 1
        else:
            seen_faces.add(key)

    # --- connected components (vertex-connected) + per-shell volume
    vparent = {}

    def vfind(x):
        vparent.setdefault(x, x)
        while vparent[x] != x:
            vparent[x] = vparent[vparent[x]]
            x = vparent[x]
        return x

    for a, b in edges:
        ra, rb = vfind(a), vfind(b)
        if ra != rb:
            vparent[ra] = rb

    def tri_vol(t):
        a, b, c = t
        cx = b[1] * c[2] - b[2] * c[1]
        cy = b[2] * c[0] - b[0] * c[2]
        cz = b[0] * c[1] - b[1] * c[0]
        return (a[0] * cx + a[1] * cy + a[2] * cz) / 6.0

    comp_tris = {}
    comp_vol = {}
    comp_faces = {}
    for t, ids, _ in kept:
        r = vfind(ids[0])
        comp_tris[r] = comp_tris.get(r, 0) + 1
        comp_vol[r] = comp_vol.get(r, 0.0) + tri_vol(t)
        comp_faces.setdefault(r, []).append(t)
    component_triangles = sorted(comp_tris.values(), reverse=True)

    # --- shell orientation by nesting parity (D-F9-15): a negative-volume
    # shell nested inside an odd number of other shells is a legitimate
    # cavity (inward normals expected), not an inverted shell. Only a
    # negative-volume shell at even nesting depth counts as inverted.
    def _bbox_of(tris):
        mn = [float("inf")] * 3
        mx = [float("-inf")] * 3
        for tri in tris:
            for p in tri:
                for k in range(3):
                    v = p[k]
                    if v < mn[k]:
                        mn[k] = v
                    if v > mx[k]:
                        mx[k] = v
        return (mn[0], mn[1], mn[2], mx[0], mx[1], mx[2])

    def _point_inside(tris, px, py, pz):
        # Ray along +X from (px,py,pz) with a tiny y/z jitter (deterministic)
        # through triangle y/z bboxes; odd crossing count = inside.
        crossings = 0
        for a, b, c in tris:
            ay, by, cy = a[1], b[1], c[1]
            if py < ay and py < by and py < cy:
                continue
            if py > ay and py > by and py > cy:
                continue
            az, bz, cz = a[2], b[2], c[2]
            if pz < az and pz < bz and pz < cz:
                continue
            if pz > az and pz > bz and pz > cz:
                continue
            d = (by - ay) * (cz - az) - (cy - ay) * (bz - az)
            if -1e-18 < d < 1e-18:
                continue
            u = ((py - ay) * (cz - az) - (cy - ay) * (pz - az)) / d
            if u < 0.0 or u > 1.0:
                continue
            v = ((by - ay) * (pz - az) - (py - ay) * (bz - az)) / d
            if v < 0.0 or u + v > 1.0:
                continue
            x = a[0] + u * (b[0] - a[0]) + v * (c[0] - a[0])
            if x > px:
                crossings += 1
        return crossings % 2 == 1

    inverted_shells = 0
    cavity_shells = 0
    neg_roots = [r for r, v in comp_vol.items() if v < 0.0]
    if neg_roots:
        roots = list(comp_tris)
        bboxes = {r: _bbox_of(comp_faces[r]) for r in roots}
        gmn = [min(b[0] for b in bboxes.values()), min(b[1] for b in bboxes.values()),
               min(b[2] for b in bboxes.values())]
        gmx = [max(b[3] for b in bboxes.values()), max(b[4] for b in bboxes.values()),
               max(b[5] for b in bboxes.values())]
        gdiag = sum((gmx[k] - gmn[k]) ** 2 for k in range(3)) ** 0.5 or 1.0
        jy, jz = gdiag * 1.3e-7, gdiag * 2.9e-7
        for r in neg_roots:
            p = comp_faces[r][0][0]
            px, py, pz = p[0], p[1] + jy, p[2] + jz
            depth = 0
            for other in roots:
                if other == r:
                    continue
                ob = bboxes[other]
                if not (ob[0] <= px <= ob[3] and ob[1] <= py <= ob[4] and ob[2] <= pz <= ob[5]):
                    continue
                if _point_inside(comp_faces[other], px, py, pz):
                    depth += 1
            if depth % 2 == 1:
                cavity_shells += 1
            else:
                inverted_shells += 1

    # --- area and signed volume
    surface_area = sum(area for _, _, area in kept)
    volume = sum(comp_vol.values())
    self_intersections = count_self_intersections(kept) if self_intersect else None

    components_detail = []
    if component_detail:
        comp_faces_map = {}
        for fi, (t, ids, area) in enumerate(kept):
            r = vfind(ids[0])
            comp_faces_map.setdefault(r, []).append(fi)
        for r, face_idxs in comp_faces_map.items():
            vset, eset = set(), {}
            for fi in face_idxs:
                ids = kept[fi][1]
                vset.update(ids)
                a, b, c = ids
                for p, q in ((a, b), (b, c), (c, a)):
                    key = (p, q) if p < q else (q, p)
                    eset[key] = eset.get(key, 0) + 1
            v = len(vset)
            e = len(eset)
            f = len(face_idxs)
            chi = v - e + f
            comp_closed = (all(cnt == 2 for cnt in eset.values())
                           and all(kept[fi][1][0] in vset for fi in face_idxs))
            # vertex-manifold check per component via bowtie test is global;
            # genus only meaningful for closed orientable manifold components
            genus = ((2 - chi) / 2.0) if (comp_closed and chi % 2 == 0) else None
            components_detail.append({
                "triangles": f, "vertices": v, "edges": e,
                "euler_characteristic": chi, "genus": genus,
                "closed_manifold": comp_closed,
                "signed_volume": comp_vol.get(r),
            })

    closed = (
        len(kept) > 0
        and non_finite == 0
        and degenerate == 0
        and boundary == 0
        and nonmanifold_edges == 0
        and nonmanifold_vertices == 0
    )
    orientation_consistent = orientation_bad == 0
    volume_ok = math.isfinite(volume)
    if closed and not volume_ok:
        closed = False
    watertight = bool(closed and orientation_consistent and volume_ok and volume > 0)
    inverted = bool(closed and orientation_consistent and volume_ok and volume <= 0)

    return {
        "triangles": n_tris,
        "non_finite_triangles": non_finite,
        "degenerate_triangles": degenerate,
        "vertices_welded": len(reps),
        "loose_vertices": loose_vertices,
        "duplicate_faces": duplicate_faces,
        "edges": len(edges),
        "boundary_edges": boundary,
        "non_manifold_edges": nonmanifold_edges,
        "non_manifold_vertices": nonmanifold_vertices,
        "orientation_inconsistent_edges": orientation_bad,
        "orientation_consistent": orientation_consistent,
        "connected_components": len(component_triangles),
        "component_triangles": component_triangles,
        "components": components_detail,
        "euler_characteristic_sum": sum(c["euler_characteristic"] for c in components_detail),
        "inverted_shells": inverted_shells,
        "cavity_shells": cavity_shells,
        "self_intersection_pairs": self_intersections,
        "closed_manifold": closed,
        "watertight": watertight,
        "inverted": inverted,
        "signed_volume": volume if closed else None,
        "surface_area": surface_area,
        "bbox_min": mins,
        "bbox_max": maxs,
        "bbox_diag": diag,
        "weld_eps": eps,
    }


def check_file(path, weld_eps=None, self_intersect=True):
    path = Path(path)
    try:
        fmt, tris, errors, size, meta = load_mesh(path)
    except OSError as exc:
        return {
            "path": str(path), "format": "unreadable", "bytes": 0, "triangles": 0,
            "non_finite_triangles": 0, "degenerate_triangles": 0, "vertices_welded": 0,
            "loose_vertices": 0, "duplicate_faces": 0,
            "edges": 0, "boundary_edges": 0, "non_manifold_edges": 0,
            "non_manifold_vertices": 0, "orientation_inconsistent_edges": 0,
            "orientation_consistent": False, "connected_components": 0,
            "component_triangles": [], "inverted_shells": 0, "cavity_shells": 0,
            "self_intersection_pairs": 0, "closed_manifold": False,
            "watertight": False, "inverted": False, "signed_volume": None,
            "surface_area": 0.0, "bbox_min": [0.0, 0.0, 0.0],
            "bbox_max": [0.0, 0.0, 0.0], "bbox_diag": 0.0,
            "weld_eps": None, "parse_errors": [f"cannot read file: {exc}"], "warnings": [],
        }
    stats = analyze_triangles(tris, weld_eps=weld_eps,
                              loose_vertices=meta.get("loose_vertices", 0),
                              self_intersect=self_intersect)
    if errors:
        stats["watertight"] = False
    return {
        "path": str(path),
        "format": fmt,
        "bytes": size,
        **stats,
        "parse_errors": errors,
        "warnings": [],
    }


def main(argv=None):
    ap = argparse.ArgumentParser(description="Independent STL/OBJ mesh verifier (Fettle Phase 0)")
    ap.add_argument("mesh", help="path to .stl (binary or ASCII) or .obj")
    ap.add_argument("--json", action="store_true", help="emit JSON")
    ap.add_argument("--weld-eps", type=float, default=None, help="override weld tolerance")
    args = ap.parse_args(argv)
    result = check_file(args.mesh, weld_eps=args.weld_eps)
    if args.json:
        print(json.dumps(result, indent=2, sort_keys=True))
    else:
        print(f"file: {result['path']}")
        print(f"format: {result['format']}  triangles: {result['triangles']}")
        print(f"watertight: {result['watertight']}  closed_manifold: {result['closed_manifold']}  "
              f"orientation_consistent: {result['orientation_consistent']}")
        print(f"boundary_edges: {result['boundary_edges']}  "
              f"non_manifold_edges: {result['non_manifold_edges']}  "
              f"non_manifold_vertices: {result['non_manifold_vertices']}")
        print(f"orientation_inconsistent_edges: {result['orientation_inconsistent_edges']}  "
              f"degenerate_triangles: {result['degenerate_triangles']}  "
              f"non_finite_triangles: {result['non_finite_triangles']}")
        print(f"connected_components: {result['connected_components']}  "
              f"signed_volume: {result['signed_volume']}  surface_area: {result['surface_area']:.6g}")
        if result["parse_errors"]:
            print("parse_errors:")
            for e in result["parse_errors"]:
                print(f"  - {e}")
    if result["parse_errors"]:
        return 2
    return 0 if result["watertight"] else 1


if __name__ == "__main__":
    sys.exit(main())
