#!/usr/bin/env python3
"""Independent Phase 2 model checker (Python 3 stdlib only for parsing/math).

Re-reads exported artifacts (STL/OBJ/PLY/3MF) and reports strict watertight
(Phase 0/1 D5 definition), volume via divergence theorem, surface area, AABB,
triangle/vertex counts, connected components (shell count), Euler
characteristic V-E+F per component and genus=(2-chi)/2 for closed orientable
components, duplicate/degenerate triangles, and self-intersection pairs for
small meshes (<= 4000 triangles; larger meshes report None with a note).

Uses our own parsers: check_mesh.py (STL binary/ASCII + OBJ), roundtrip_p1.py
(PLY ASCII/binary), check_3mf.py (3MF geometry with transforms).

CLI: check_model.py <mesh> [--json] [--no-self-intersections]
Exit codes: 0 parsed + strict watertight, 1 parsed + not watertight,
2 parse/IO error.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402
import check_3mf  # noqa: E402
import roundtrip_p1  # noqa: E402


def load_tris(path):
    """Returns (tris, format, parse_errors)."""
    path = Path(path)
    if not path.is_file():
        return [], "?", [f"file not found: {path}"]
    suffix = path.suffix.lower()
    try:
        if suffix in (".stl", ".obj"):
            fmt, tris, errs, _size, _meta = check_mesh.load_mesh(path)
            return tris, fmt, errs
        if suffix == ".ply":
            return roundtrip_p1.parse_ply(path), "ply", []
        if suffix == ".3mf":
            res, tris = check_3mf.load_geometry(path, strict_opc=False)
            return tris, "3mf", list(res.get("errors", []))
        return [], suffix.lstrip(".") or "?", [f"unsupported format: {suffix}"]
    except Exception as exc:
        return [], suffix.lstrip(".") or "?", [f"{type(exc).__name__}: {exc}"]


def check_model_file(path, self_intersect=True, weld_eps=None):
    tris, fmt, errs = load_tris(path)
    result = {
        "schema": "fettle.verify.model/1",
        "path": str(path),
        "format": fmt,
        "parse_errors": errs,
        "triangles": 0, "vertices": 0, "edges": 0,
        "watertight": False, "closed_manifold": False,
        "boundary_edges": 0, "non_manifold_edges": 0, "non_manifold_vertices": 0,
        "orientation_consistent": False, "orientation_inconsistent_edges": 0,
        "degenerate_triangles": 0, "non_finite_triangles": 0, "duplicate_faces": 0,
        "connected_components": 0, "components": [],
        "euler_characteristic_sum": 0,
        "signed_volume": None, "surface_area": 0.0,
        "bbox_min": [0.0, 0.0, 0.0], "bbox_max": [0.0, 0.0, 0.0], "bbox_diag": 0.0,
        "self_intersection_pairs": None,
        "self_intersection_checked": False,
        "self_intersection_note": "",
    }
    if errs:
        result["self_intersection_note"] = "not parsed"
        return result
    st = check_mesh.analyze_triangles(tris, weld_eps=weld_eps,
                                      self_intersect=self_intersect,
                                      component_detail=True)
    result.update({
        "triangles": st["triangles"],
        "vertices": st["vertices_welded"],
        "edges": st["edges"],
        "watertight": st["watertight"],
        "closed_manifold": st["closed_manifold"],
        "boundary_edges": st["boundary_edges"],
        "non_manifold_edges": st["non_manifold_edges"],
        "non_manifold_vertices": st["non_manifold_vertices"],
        "orientation_consistent": st["orientation_consistent"],
        "orientation_inconsistent_edges": st["orientation_inconsistent_edges"],
        "degenerate_triangles": st["degenerate_triangles"],
        "non_finite_triangles": st["non_finite_triangles"],
        "duplicate_faces": st["duplicate_faces"],
        "connected_components": st["connected_components"],
        "components": st["components"],
        "euler_characteristic_sum": st["euler_characteristic_sum"],
        "signed_volume": st["signed_volume"],
        "surface_area": st["surface_area"],
        "bbox_min": st["bbox_min"],
        "bbox_max": st["bbox_max"],
        "bbox_diag": st["bbox_diag"],
        "self_intersection_pairs": st["self_intersection_pairs"],
        "self_intersection_checked": st["self_intersection_pairs"] is not None,
        "self_intersection_note": (
            "" if st["self_intersection_pairs"] is not None
            else "skipped: mesh has >4000 kept triangles (O(n^2) pairwise scan)"),
        "weld_eps": st["weld_eps"],
    })
    return result


def main(argv=None):
    ap = argparse.ArgumentParser(description="Independent Phase 2 model checker")
    ap.add_argument("mesh")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--no-self-intersections", action="store_true")
    args = ap.parse_args(argv)
    p = Path(args.mesh)
    if not p.exists():
        res = {"schema": "fettle.verify.model/1", "path": str(p),
               "parse_errors": [f"file not found: {p}"], "watertight": False}
        if args.json:
            print(json.dumps(res, indent=2, sort_keys=True))
        else:
            print(f"error: file not found: {p}", file=sys.stderr)
        return 2
    res = check_model_file(p, self_intersect=not args.no_self_intersections)
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        print(f"file: {res['path']}  format: {res['format']}  triangles: {res['triangles']}")
        print(f"watertight: {res['watertight']}  components: {res['connected_components']}  "
              f"volume: {res['signed_volume']}  area: {res['surface_area']:.6g}")
        for i, c in enumerate(res.get("components", [])):
            print(f"  component[{i}]: tris={c['triangles']} V={c['vertices']} E={c['edges']} "
                  f"F={c['triangles']} chi={c['euler_characteristic']} genus={c['genus']} "
                  f"closed={c['closed_manifold']} vol={c['signed_volume']}")
        print(f"boundary={res['boundary_edges']} nm_edges={res['non_manifold_edges']} "
              f"nm_verts={res['non_manifold_vertices']} degenerate={res['degenerate_triangles']} "
              f"duplicate={res['duplicate_faces']} self_int={res['self_intersection_pairs']}")
        for e in res["parse_errors"]:
            print(f"ERROR: {e}")
    if res["parse_errors"]:
        return 2
    return 0 if res["watertight"] else 1


if __name__ == "__main__":
    sys.exit(main())
