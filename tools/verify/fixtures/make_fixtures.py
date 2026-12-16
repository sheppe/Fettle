#!/usr/bin/env python3
"""Generate tiny STL/OBJ fixtures for the independent mesh checker selftest.

No binary files are hand-typed: binary STLs are packed with struct here.
Usage: python3 make_fixtures.py <out_dir>
Writes <out_dir>/*.stl|*.obj plus <out_dir>/expected.json.
"""
from __future__ import annotations

import json
import math
import struct
import sys
from pathlib import Path

# Unit cube 0..1, 12 triangles, outward winding (CCW seen from outside).
CUBE_V = [
    (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0),
    (0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (1.0, 1.0, 1.0), (0.0, 1.0, 1.0),
]
CUBE_TRIS = [
    # bottom (z=0, -z)
    ((0, 2, 1)), ((0, 3, 2)),
    # top (z=1, +z)
    ((4, 5, 6)), ((4, 6, 7)),
    # front (y=0, -y)
    ((0, 1, 5)), ((0, 5, 4)),
    # back (y=1, +y)
    ((3, 7, 6)), ((3, 6, 2)),
    # left (x=0, -x)
    ((0, 4, 7)), ((0, 7, 3)),
    # right (x=1, +x)
    ((1, 2, 6)), ((1, 6, 5)),
]
CUBE_TRIS_PTS = [tuple(CUBE_V[i] for i in tri) for tri in CUBE_TRIS]

# Tetrahedron (0,0,0),(1,0,0),(0,1,0),(0,0,1), outward winding; volume 1/6.
TETRA_V = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)]
TETRA_TRIS = [(0, 2, 1), (0, 1, 3), (0, 3, 2), (1, 2, 3)]
TETRA_TRIS_PTS = [tuple(TETRA_V[i] for i in tri) for tri in TETRA_TRIS]


def normal(t):
    a, b, c = t
    u = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
    v = (c[0] - a[0], c[1] - a[1], c[2] - a[2])
    n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    length = math.sqrt(sum(x * x for x in n)) or 1.0
    return tuple(x / length for x in n)


def write_binary_stl(path: Path, tris, header: bytes = b"Fettle verify fixture"):
    out = bytearray(header[:80].ljust(80, b"\0"))
    out += struct.pack("<I", len(tris))
    for t in tris:
        out += struct.pack("<12fH", *normal(t), *t[0], *t[1], *t[2], 0)
    path.write_bytes(bytes(out))


def write_ascii_stl(path: Path, tris, name="fixture"):
    lines = [f"solid {name}"]
    for t in tris:
        n = normal(t)
        lines.append(f"  facet normal {n[0]:.9g} {n[1]:.9g} {n[2]:.9g}")
        lines.append("    outer loop")
        for p in t:
            lines.append(f"      vertex {p[0]:.9g} {p[1]:.9g} {p[2]:.9g}")
        lines.append("    endloop")
        lines.append("  endfacet")
    lines.append(f"endsolid {name}")
    path.write_text("\n".join(lines) + "\n")


def scale_tris(tris, s, offset=(0.0, 0.0, 0.0)):
    return [tuple((p[0] * s + offset[0], p[1] * s + offset[1], p[2] * s + offset[2])
                  for p in t) for t in tris]


def flip_tri(t):
    return (t[0], t[2], t[1])


def main(argv):
    out = Path(argv[1] if len(argv) > 1 else Path(__file__).parent / "out")
    out.mkdir(parents=True, exist_ok=True)
    cases = []

    def add(name, expected_exit, **fields):
        cases.append({"file": name, "exit": expected_exit, "fields": fields})

    # 1. clean binary cube (volume 1)
    write_binary_stl(out / "cube_clean_bin.stl", CUBE_TRIS_PTS)
    add("cube_clean_bin.stl", 0, watertight=True, triangles=12, boundary_edges=0,
        non_manifold_edges=0, non_manifold_vertices=0, orientation_inconsistent_edges=0,
        connected_components=1, degenerate_triangles=0, format="binary_stl",
        signed_volume={"approx": 1.0, "rel": 1e-5})

    # 2. clean ascii cube (same geometry, ASCII path)
    write_ascii_stl(out / "cube_clean_ascii.stl", CUBE_TRIS_PTS, "cube")
    add("cube_clean_ascii.stl", 0, watertight=True, triangles=12, boundary_edges=0,
        connected_components=1, format="ascii_stl",
        signed_volume={"approx": 1.0, "rel": 1e-5})

    # 3. clean OBJ cube written as 6 quads (tests fan triangulation)
    obj_lines = ["# Fettle verify fixture", "o cube"]
    for v in CUBE_V:
        obj_lines.append(f"v {v[0]:g} {v[1]:g} {v[2]:g}")
    for quad in [(1, 4, 3, 2), (5, 6, 7, 8), (1, 2, 6, 5),
                 (4, 8, 7, 3), (1, 5, 8, 4), (2, 3, 7, 6)]:
        obj_lines.append("f " + " ".join(str(i) for i in quad))
    (out / "cube_clean.obj").write_text("\n".join(obj_lines) + "\n")
    add("cube_clean.obj", 0, watertight=True, triangles=12, boundary_edges=0,
        connected_components=1, format="obj",
        signed_volume={"approx": 1.0, "rel": 1e-5})

    # 4. clean ascii tetrahedron (volume 1/6)
    write_ascii_stl(out / "tetra_clean_ascii.stl", TETRA_TRIS_PTS, "tetra")
    add("tetra_clean_ascii.stl", 0, watertight=True, triangles=4, boundary_edges=0,
        non_manifold_edges=0, connected_components=1, format="ascii_stl",
        signed_volume={"approx": 1.0 / 6.0, "rel": 1e-5})

    # 5. cube with one face (2 triangles) deleted -> 4 boundary edges
    missing = CUBE_TRIS_PTS[:-2]
    write_binary_stl(out / "cube_missing_face.stl", missing)
    add("cube_missing_face.stl", 1, watertight=False, triangles=10,
        boundary_edges=4, non_manifold_edges=0, connected_components=1,
        closed_manifold=False)

    # 6. cube with one triangle flipped -> 3 orientation-inconsistent edges
    flipped = list(CUBE_TRIS_PTS)
    flipped[0] = flip_tri(flipped[0])
    write_binary_stl(out / "cube_flipped_face.stl", flipped)
    add("cube_flipped_face.stl", 1, watertight=False, triangles=12,
        boundary_edges=0, non_manifold_edges=0, orientation_inconsistent_edges=3,
        orientation_consistent=False, closed_manifold=True)

    # 7. cube + extra triangle sharing edge (0,1) -> non-manifold edge
    apex = (0.5, -0.5, 0.5)
    nm = CUBE_TRIS_PTS + [((0.0, 0.0, 0.0), (1.0, 0.0, 0.0), apex)]
    write_binary_stl(out / "cube_nonmanifold_edge.stl", nm)
    add("cube_nonmanifold_edge.stl", 1, watertight=False, triangles=13,
        non_manifold_edges=1, boundary_edges=2, closed_manifold=False)

    # 8. two disjoint cube shells -> 2 components, still watertight, volume 2
    dup = CUBE_TRIS_PTS + scale_tris(CUBE_TRIS_PTS, 1.0, (2.0, 0.0, 0.0))
    write_binary_stl(out / "cube_duplicate_shell.stl", dup)
    add("cube_duplicate_shell.stl", 0, watertight=True, triangles=24,
        boundary_edges=0, connected_components=2,
        signed_volume={"approx": 2.0, "rel": 1e-5})

    # 9. cube + one zero-area collinear triangle -> degenerate count 1
    degen = CUBE_TRIS_PTS + [((2.0, 0.0, 0.0), (3.0, 0.0, 0.0), (4.0, 0.0, 0.0))]
    write_binary_stl(out / "cube_degenerate.stl", degen)
    add("cube_degenerate.stl", 1, watertight=False, triangles=13,
        degenerate_triangles=1, boundary_edges=0)

    # 10. empty file -> parse error
    (out / "empty.stl").write_bytes(b"")
    add("empty.stl", 2, triangles=0, parse_errors_nonempty=True, watertight=False)

    # 11. truncated binary STL -> parse error, 11 complete triangles salvaged
    full = bytearray((out / "cube_clean_bin.stl").read_bytes())
    (out / "truncated_bin.stl").write_bytes(bytes(full[:-25]))
    add("truncated_bin.stl", 2, triangles=11, parse_errors_nonempty=True,
        watertight=False)

    # 12. ASCII STL with NaN and Inf vertices -> non-finite flagged, no crash
    (out / "ascii_nan_inf.stl").write_text(
        "solid bad\n"
        "facet normal 0 0 1\n outer loop\n"
        "  vertex 0 0 0\n  vertex 1 0 0\n  vertex 0 nan 0\n"
        " endloop\nendfacet\n"
        "facet normal 0 0 1\n outer loop\n"
        "  vertex 0 0 0\n  vertex 1 0 0\n  vertex 0 inf 0\n"
        " endloop\nendfacet\n"
        "endsolid bad\n"
    )
    add("ascii_nan_inf.stl", 1, triangles=2, non_finite_triangles=2,
        watertight=False, parse_errors_nonempty=False)

    # 13. huge coordinates 1e9 -> welds relatively, watertight, volume 1e27
    write_binary_stl(out / "cube_huge_1e9.stl", scale_tris(CUBE_TRIS_PTS, 1e9))
    add("cube_huge_1e9.stl", 0, watertight=True, triangles=12, boundary_edges=0,
        connected_components=1,
        signed_volume={"approx": 1e27, "rel": 1e-4},
        bbox_diag={"approx": math.sqrt(3) * 1e9, "rel": 1e-4})

    # 14. tiny coordinates 1e-6 -> relative weld keeps volume 1e-18
    write_binary_stl(out / "cube_tiny_1e-6.stl", scale_tris(CUBE_TRIS_PTS, 1e-6))
    add("cube_tiny_1e-6.stl", 0, watertight=True, triangles=12, boundary_edges=0,
        connected_components=1,
        signed_volume={"approx": 1e-18, "rel": 1e-4})

    (out / "expected.json").write_text(json.dumps({"fixtures": cases}, indent=2) + "\n")
    print(f"wrote {len(cases)} fixtures + expected.json to {out}")


if __name__ == "__main__":
    main(sys.argv)
