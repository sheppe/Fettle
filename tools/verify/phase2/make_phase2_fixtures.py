#!/usr/bin/env python3
"""Generate Phase 2 fixtures reconciled with shipped docs/phase2/ux.md schema:
  scripts/*.json          {version:1, unit, commands:[{cmd,...}]} exact param names,
                          refs by name; result-line/undo metadata in expectations.json
  scripts/negative/*.json preflight/runtime error cases
  expectations.json      artifacts + line_checks + undo_redo/negative protocols
  fixtures/cube20.stl, fixtures/torus.stl
  relief_quadrants.png   64x64 grayscale quadrants 0/85/170/255
  hostile_fettle/*       placeholder hostile containers (byte layout TBD)
Path rules: inputs relative script dir (scripts/ -> repo root = ../../../../);
save/export outputs prefixed by runner -o <dir>; font bare name via --font-dir.
"""
from __future__ import annotations

import json
import math
import struct
import sys
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_REL = "../../../.."
FONT = "DejaVuSans.ttf"
IMG_REL = "../relief_quadrants.png"


def write_bin_stl(path, tris):
    out = bytearray(b"Fettle Phase2 fixture".ljust(80, b"\0"))
    out += struct.pack("<I", len(tris))
    for a, b, c in tris:
        u = (b[0]-a[0], b[1]-a[1], b[2]-a[2])
        v = (c[0]-a[0], c[1]-a[1], c[2]-a[2])
        n = (u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0])
        l = math.sqrt(sum(x*x for x in n)) or 1.0
        n = tuple(x/l for x in n)
        out += struct.pack("<12fH", *n, *a, *b, *c, 0)
    path.write_bytes(bytes(out))


def cube_tris(sx, sy, sz):
    v = [(0,0,0),(sx,0,0),(sx,sy,0),(0,sy,0),(0,0,sz),(sx,0,sz),(sx,sy,sz),(0,sy,sz)]
    idx = [(0,2,1),(0,3,2),(4,5,6),(4,6,7),(0,1,5),(0,5,4),
           (3,7,6),(3,6,2),(0,4,7),(0,7,3),(1,2,6),(1,6,5)]
    return [tuple((float(v[i][0]),float(v[i][1]),float(v[i][2])) for i in tri) for tri in idx]


def torus_tris(R=15.0, r=5.0, nu=16, nv=8):
    def pt(i, j):
        u = 2*math.pi*i/nu
        v = 2*math.pi*j/nv
        return ((R + r*math.cos(v))*math.cos(u),
                (R + r*math.cos(v))*math.sin(u),
                r*math.sin(v))
    tris = []
    for i in range(nu):
        for j in range(nv):
            a, b, c, d = pt(i, j), pt(i+1, j), pt(i+1, j+1), pt(i, j+1)
            tris.append((a, b, c)); tris.append((a, c, d))
    return tris


def grid_cube_tris(n, size=10.0):
    def flat(tris):
        out = []
        for i, j, k in [(0,2,1),(0,3,2),(4,5,6),(4,6,7),(0,1,5),(0,5,4),
                        (3,7,6),(3,6,2),(0,4,7),(0,7,3),(1,2,6),(1,6,5)]:
            out.append((tris[i], tris[j], tris[k]))
        return out
    # use subdivided cube faces: build explicit soup
    step = size / n
    out = []
    for axis in range(3):
        ua, va = (axis + 1) % 3, (axis + 2) % 3
        for sign in (0.0, size):
            for i in range(n):
                for j in range(n):
                    pts = []
                    for du, dv in ((0,0),(1,0),(1,1),(0,1)):
                        p = [0.0, 0.0, 0.0]
                        p[axis] = sign
                        p[ua] = (i + du) * step
                        p[va] = (j + dv) * step
                        pts.append(tuple(p))
                    a, b, c, d = pts
                    if sign > size / 2:
                        out.append((a, b, c)); out.append((a, c, d))
                    else:
                        out.append((a, c, b)); out.append((a, d, c))
    return out


def write_gray_png(path, w, h, rows):
    def chunk(tag, data):
        return (struct.pack(">I", len(data)) + tag + data +
                struct.pack(">I", zlib.crc32(tag + data) & 0xffffffff))
    raw = b"".join(b"\x00" + bytes(row) for row in rows)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" +
                     chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)) +
                     chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def main(argv):
    out = Path(argv[1] if len(argv) > 1 else HERE)
    scr, fix, neg, hostile = out / "scripts", out / "fixtures", out / "scripts/negative", out / "hostile_fettle"
    for d in (scr, fix, neg, hostile):
        d.mkdir(parents=True, exist_ok=True)

    write_bin_stl(fix / "cube20.stl", cube_tris(20.0, 20.0, 20.0))
    write_bin_stl(fix / "torus.stl", torus_tris())
    write_bin_stl(fix / "grid32.stl", grid_cube_tris(32))
    rows = [[[0, 85, 170, 255][(0 if y < 32 else 2) + (0 if x < 32 else 1)]
             for x in range(64)] for y in range(64)]
    write_gray_png(out / "relief_quadrants.png", 64, 64, rows)

    def script(unit, commands):
        return {"version": 1, "unit": unit, "commands": commands}

    # ---------------- full workflow (P2-F) ----------------
    full = script("mm", [
        {"cmd": "import", "path": f"{REPO_REL}/corpus/generated/cases/duplicate_shell_001.stl", "name": "part_a"},
        {"cmd": "repair", "target": "part_a"},
        {"cmd": "import", "path": f"{REPO_REL}/corpus/generated/cases/deleted_faces_001.stl", "name": "part_b"},
        {"cmd": "repair", "target": "part_b"},
        {"cmd": "boolean", "op": "merge", "targets": ["part_a", "part_b"]},
        {"cmd": "add", "kind": "cylinder", "radius": 4.0, "height": 60.0, "segments": 32,
         "at": [10.0, 20.0, -5.0], "name": "hole"},
        {"cmd": "boolean", "op": "subtract", "targets": ["part_a", "hole"]},
        {"cmd": "emboss", "target": "part_a", "text": "Fettle", "font": FONT,
         "size": 10.0, "depth": 1.0, "mode": "raised",
         "placement": {"plane": {"point": [0.0, 25.0, 22.5], "normal": [-1.0, 0.0, 0.0]}}},
        {"cmd": "cut", "target": "part_a", "plane": {"axis": "z", "offset": 30.0}, "keep": "bottom"},
        {"cmd": "export", "targets": ["part_a bottom"], "path": "out/full_workflow.stl"},
        {"cmd": "export", "targets": ["part_a bottom"], "path": "out/full_workflow.3mf"},
        {"cmd": "save", "path": "out/full_workflow.fettle"},
    ])

    # ---------------- undo/redo traversal (P2-B) ----------------
    undoredo = script("mm", [
        {"cmd": "undo"},                                                       # 1
        {"cmd": "redo"},                                                       # 2
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "A"},      # 3
        {"cmd": "export", "targets": ["A"], "path": "out/f01_add.stl"},        # 4
        {"cmd": "move", "target": "A", "by": [10, 0, 0]},                      # 5
        {"cmd": "export", "targets": ["A"], "path": "out/f02_move.stl"},       # 6
        {"cmd": "rotate", "target": "A", "axis": "z", "degrees": 30},          # 7
        {"cmd": "export", "targets": ["A"], "path": "out/f03_rot.stl"},        # 8
        {"cmd": "add", "kind": "cylinder", "radius": 5, "height": 30,
         "segments": 32, "name": "B"},                                         # 9
        {"cmd": "export", "targets": ["A", "B"], "path": "out/f04_addcyl.stl"},  # 10
        {"cmd": "boolean", "op": "subtract", "targets": ["A", "B"]},           # 11
        {"cmd": "export", "targets": ["A"], "path": "out/f05_sub.stl"},        # 12
        {"cmd": "set-color", "target": "A", "color": "#FF5500"},               # 13
        {"cmd": "export", "targets": ["A"], "path": "out/f06_color.3mf"},      # 14
        {"cmd": "undo"},                                                       # 15
        {"cmd": "export", "targets": ["A"], "path": "out/u01_after_undo_color.stl"},  # 16
        {"cmd": "undo"},                                                       # 17
        {"cmd": "export", "targets": ["A", "B"], "path": "out/u02_after_undo_bool.stl"},  # 18
        {"cmd": "undo"},                                                       # 19
        {"cmd": "export", "targets": ["A"], "path": "out/u03_after_undo_add.stl"},  # 20
        {"cmd": "undo"},                                                       # 21
        {"cmd": "export", "targets": ["A"], "path": "out/u04_after_undo_rot.stl"},  # 22
        {"cmd": "undo"},                                                       # 23
        {"cmd": "export", "targets": ["A"], "path": "out/u05_after_undo_move.stl"},  # 24
        {"cmd": "undo"},                                                       # 25
        {"cmd": "redo"},                                                       # 26
        {"cmd": "export", "targets": ["A"], "path": "out/r01_redo_add.stl"},   # 27
        {"cmd": "redo"},                                                       # 28
        {"cmd": "export", "targets": ["A"], "path": "out/r02_redo_move.stl"},  # 29
        {"cmd": "redo"},                                                       # 30
        {"cmd": "export", "targets": ["A"], "path": "out/r03_redo_rot.stl"},   # 31
        {"cmd": "redo"},                                                       # 32
        {"cmd": "export", "targets": ["A", "B"], "path": "out/r04_redo_addcyl.stl"},  # 33
        {"cmd": "redo"},                                                       # 34
        {"cmd": "export", "targets": ["A"], "path": "out/r05_redo_sub.stl"},   # 35
        {"cmd": "redo"},                                                       # 36
        {"cmd": "export", "targets": ["A"], "path": "out/r06_redo_color.3mf"}, # 37
        {"cmd": "redo"},                                                       # 38 empty redo
        {"cmd": "undo"},                                                       # 39 undo color
        {"cmd": "add", "kind": "wedge", "size": [5, 5, 5], "at": [0, 0, 0], "name": "C"},  # 40
        {"cmd": "redo"},                                                       # 41 nothing to redo
        {"cmd": "export", "targets": ["A", "C"], "path": "out/after_clear.stl"},  # 42
    ])

    # ---------------- primitives matrix (P2-A) ----------------
    prim = []
    def addp(kind, name, **kw):
        prim.append({"cmd": "add", "kind": kind, "name": name, **kw})
    def expp(name, path):
        prim.append({"cmd": "export", "targets": [name], "path": path})
    addp("box", "Box 1", size=[20, 30, 40]); expp("Box 1", "out/prim_box.stl")
    addp("cylinder", "Cylinder 1", radius=10, height=20, segments=64); expp("Cylinder 1", "out/prim_cyl64.stl")
    addp("cylinder", "Cylinder 2", radius=10, height=20); expp("Cylinder 2", "out/prim_cyl_default.stl")
    addp("cylinder", "Cylinder 3", radius=10, height=20, segments=16); expp("Cylinder 3", "out/prim_cyl16.stl")
    addp("sphere", "Sphere 1", radius=10, segments=64, rings=32); expp("Sphere 1", "out/prim_sph64.stl")
    addp("sphere", "Sphere 2", radius=10); expp("Sphere 2", "out/prim_sph_default.stl")
    addp("sphere", "Sphere 3", radius=10, segments=16, rings=8); expp("Sphere 3", "out/prim_sph16.stl")
    addp("cone", "Cone 1", radius=10, height=20, segments=64); expp("Cone 1", "out/prim_cone64.stl")
    addp("cone", "Cone 2", radius=10, height=20); expp("Cone 2", "out/prim_cone_default.stl")
    addp("cone", "Cone 3", radius=10, height=20, segments=16); expp("Cone 3", "out/prim_cone16.stl")
    addp("torus", "Torus 1", major_radius=15, minor_radius=5, segments=64, tube_segments=32); expp("Torus 1", "out/prim_torus64.stl")
    addp("torus", "Torus 2", major_radius=15, minor_radius=5); expp("Torus 2", "out/prim_torus_default.stl")
    addp("torus", "Torus 3", major_radius=15, minor_radius=5, segments=16, tube_segments=8); expp("Torus 3", "out/prim_torus16.stl")
    addp("wedge", "Wedge 1", size=[20, 30, 10]); expp("Wedge 1", "out/prim_wedge.stl")
    primitives = script("mm", prim)

    # ---------------- n-ary booleans (P2-C) ----------------
    b = []
    def box_cmd(name, at=(0, 0, 0), size=(20, 20, 20)):
        return {"cmd": "add", "kind": "box", "size": list(size), "at": list(at), "name": name}
    b += [box_cmd("A_m"), box_cmd("B_m", (10, 0, 0)),
          {"cmd": "boolean", "op": "merge", "targets": ["A_m", "B_m"]},
          {"cmd": "export", "targets": ["A_m"], "path": "out/bool_merge_AB.stl"}]
    b += [box_cmd("A_s"), box_cmd("B_s", (10, 0, 0)),
          {"cmd": "boolean", "op": "subtract", "targets": ["A_s", "B_s"]},
          {"cmd": "export", "targets": ["A_s"], "path": "out/bool_sub_AB.stl"}]
    b += [box_cmd("A_i"), box_cmd("B_i", (10, 0, 0)),
          {"cmd": "boolean", "op": "intersect", "targets": ["A_i", "B_i"]},
          {"cmd": "export", "targets": ["A_i"], "path": "out/bool_int_AB.stl"}]
    b += [box_cmd("B1"), box_cmd("B2", (10, 0, 0)), box_cmd("B3", (0, 10, 0)),
          {"cmd": "boolean", "op": "merge", "targets": ["B1", "B2", "B3"]},
          {"cmd": "export", "targets": ["B1"], "path": "out/bool_nary_merge.stl"}]
    b += [box_cmd("S1"), box_cmd("S2", (10, 0, 0)), box_cmd("S3", (0, 10, 0)),
          {"cmd": "boolean", "op": "subtract", "targets": ["S1", "S2", "S3"]},
          {"cmd": "export", "targets": ["S1"], "path": "out/bool_nary_sub.stl"}]
    b += [box_cmd("I1"), box_cmd("I2", (10, 0, 0)), box_cmd("I3", (0, 10, 0)),
          {"cmd": "boolean", "op": "intersect", "targets": ["I1", "I2", "I3"]},
          {"cmd": "export", "targets": ["I1"], "path": "out/bool_nary_int.stl"}]
    b += [box_cmd("D1", (0, 0, 0), (10, 10, 10)), box_cmd("D2", (100, 0, 0), (10, 10, 10)),
          {"cmd": "boolean", "op": "merge", "targets": ["D1", "D2"]},
          {"cmd": "export", "targets": ["D1"], "path": "out/bool_disjoint_merge.stl"},
          box_cmd("E1", (0, 0, 0), (10, 10, 10)), box_cmd("E2", (100, 0, 0), (10, 10, 10)),
          {"cmd": "boolean", "op": "intersect", "targets": ["E1", "E2"]}]
    boolean_nary = script("mm", b)

    # ---------------- cut + hollow (P2-D) ----------------
    cut = script("mm", [
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "cube_top"},
        {"cmd": "cut", "target": "cube_top", "plane": {"axis": "z", "offset": 10}, "keep": "top"},
        {"cmd": "export", "targets": ["cube_top top"], "path": "out/cut_top.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "cube_bottom"},
        {"cmd": "cut", "target": "cube_bottom", "plane": {"axis": "z", "offset": 10}, "keep": "bottom"},
        {"cmd": "export", "targets": ["cube_bottom bottom"], "path": "out/cut_bottom.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "cube_both"},
        {"cmd": "cut", "target": "cube_both", "plane": {"axis": "z", "offset": 10}, "keep": "both"},
        {"cmd": "export", "targets": ["cube_both bottom"], "path": "out/cut_both_bottom.stl"},
        {"cmd": "export", "targets": ["cube_both top"], "path": "out/cut_both_top.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "cube_arb"},
        {"cmd": "cut", "target": "cube_arb", "plane": {"point": [0, 0, 10], "normal": [1, 1, 1]}, "keep": "top"},
        {"cmd": "export", "targets": ["cube_arb top"], "path": "out/cut_arbitrary.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "cube_hollow"},
        {"cmd": "hollow", "target": "cube_hollow", "thickness": 2},
        {"cmd": "export", "targets": ["cube_hollow"], "path": "out/hollow_box20_w2.stl"},
    ])

    # ---------------- emboss + settle + lithophane (P2-D) ----------------
    esr = script("mm", [
        {"cmd": "add", "kind": "box", "size": [40, 20, 5], "name": "plate_raised"},
        {"cmd": "emboss", "target": "plate_raised", "text": "A8O", "font": FONT,
         "size": 10, "depth": 1, "mode": "raised", "placement": {"face": "top"}},
        {"cmd": "export", "targets": ["plate_raised"], "path": "out/emboss_A8O_raised.stl"},
        {"cmd": "add", "kind": "box", "size": [40, 20, 5], "name": "plate_engraved"},
        {"cmd": "emboss", "target": "plate_engraved", "text": "Fettle", "font": FONT,
         "size": 10, "depth": 1, "mode": "engraved", "placement": {"face": "top"}},
        {"cmd": "export", "targets": ["plate_engraved"], "path": "out/emboss_Fettle_engraved.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 30, 10], "name": "tilted"},
        {"cmd": "rotate", "target": "tilted", "axis": [1, 1, 0], "degrees": 37},
        {"cmd": "settle", "target": "tilted"},
        {"cmd": "export", "targets": ["tilted"], "path": "out/settled_box.stl"},
        {"cmd": "lithophane", "image": IMG_REL, "width": 40, "height": 40,
         "min_thickness": 0.4, "max_thickness": 2.4, "resolution": 0.625, "name": "relief1"},
        {"cmd": "export", "targets": ["relief1"], "path": "out/relief_quadrants.stl"},
    ])

    # ---------------- save/load (P2-E) ----------------
    sl = script("mm", [
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "o1"},
        {"cmd": "add", "kind": "cylinder", "radius": 5, "height": 25, "segments": 32,
         "at": [3, 2, 0], "name": "o2"},
        {"cmd": "boolean", "op": "subtract", "targets": ["o1", "o2"]},
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "o3"},
        {"cmd": "hollow", "target": "o3", "thickness": 2},
        {"cmd": "add", "kind": "wedge", "size": [10, 10, 5], "at": [40, 0, 0], "name": "o4"},
        {"cmd": "set-color", "target": "o3", "color": "#FF0000"},
        {"cmd": "set-color", "target": "o4", "color": "#00AAFF"},
        {"cmd": "group", "targets": ["o3", "o4"], "name": "g1"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [60, 0, 0], "name": "o5"},
        {"cmd": "group", "targets": ["g1", "o5"], "name": "g_top"},
        {"cmd": "move", "target": "g_top", "by": [0, 0, 5]},
        {"cmd": "export", "targets": ["o1"], "path": "out/pre_o1.stl"},
        {"cmd": "export", "targets": ["o4"], "path": "out/pre_o4.3mf"},
        {"cmd": "save", "path": "out/scene_a.fettle"},
        {"cmd": "save", "path": "out/scene_b.fettle"},
        {"cmd": "open", "path": "out/scene_a.fettle"},
        {"cmd": "export", "targets": ["o1"], "path": "out/post_o1.stl"},
        {"cmd": "export", "targets": ["o4"], "path": "out/post_o4.3mf"},
        {"cmd": "save", "path": "out/scene_roundtrip.fettle"},
    ])

    # ---------------- transforms + snap + units ----------------
    ts = script("mm", [
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "T1"},
        {"cmd": "scale", "target": "T1", "factor": 2},
        {"cmd": "export", "targets": ["T1"], "path": "out/tr_scale_uniform.stl"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "T2"},
        {"cmd": "scale", "target": "T2", "scale": [2, 3, 0.5]},
        {"cmd": "export", "targets": ["T2"], "path": "out/tr_scale_xyz.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 10, 10], "name": "T3"},
        {"cmd": "rotate", "target": "T3", "axis": "z", "degrees": 90},
        {"cmd": "export", "targets": ["T3"], "path": "out/tr_rotate.stl"},
        {"cmd": "add", "kind": "box", "size": [10, 20, 5], "at": [0.3, 0, 0], "name": "S1"},
        {"cmd": "snap", "targets": ["S1"], "mode": "grid", "step": 1},
        {"cmd": "snap", "targets": ["S1"], "mode": "grid", "step": 1},
        {"cmd": "export", "targets": ["S1"], "path": "out/snap_grid.stl"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [0, 0, 0], "name": "VA"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [20, 20, 0], "name": "VB"},
        {"cmd": "snap", "targets": ["VA"], "mode": "vertex", "to": "VB"},
        {"cmd": "export", "targets": ["VA"], "path": "out/snap_vertex.stl"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [0, 0, 0], "name": "CA"},
        {"cmd": "add", "kind": "box", "size": [20, 20, 10], "at": [30, 0, 0], "name": "CB"},
        {"cmd": "snap", "targets": ["CA"], "mode": "centre", "to": "CB"},
        {"cmd": "export", "targets": ["CA"], "path": "out/snap_centre.stl"},
    ])
    units = script("in", [
        {"cmd": "add", "kind": "box", "size": [1, 2, 1], "name": "U"},
        {"cmd": "move", "target": "U", "by": [1, 0, 0]},
        {"cmd": "export", "targets": ["U"], "path": "out/units_inches.stl"},
    ])

    golden_claims = script("mm", [
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "box_20"},
        {"cmd": "export", "targets": ["box_20"], "path": "out/claim_box20.stl"},
        {"cmd": "add", "kind": "wedge", "size": [20, 20, 10], "name": "wedge_20"},
        {"cmd": "export", "targets": ["wedge_20"], "path": "out/claim_wedge20.stl"},
        {"cmd": "add", "kind": "cylinder", "radius": 5, "height": 10, "segments": 32, "name": "cylinder_32"},
        {"cmd": "export", "targets": ["cylinder_32"], "path": "out/claim_cyl32.stl"},
        {"cmd": "add", "kind": "cone", "radius": 5, "height": 10, "segments": 32, "name": "cone_32"},
        {"cmd": "export", "targets": ["cone_32"], "path": "out/claim_cone32.stl"},
        {"cmd": "add", "kind": "sphere", "radius": 5, "segments": 32, "rings": 16, "name": "sphere_32x16"},
        {"cmd": "export", "targets": ["sphere_32x16"], "path": "out/claim_sph32x16.stl"},
        {"cmd": "add", "kind": "torus", "major_radius": 10, "minor_radius": 3, "segments": 32, "tube_segments": 16, "name": "torus_32x16"},
        {"cmd": "export", "targets": ["torus_32x16"], "path": "out/claim_torus32x16.stl"},
        {"cmd": "add", "kind": "box", "size": [20, 30, 10], "name": "settle_box"},
        {"cmd": "rotate", "target": "settle_box", "axis": [1, 1, 0], "degrees": 37},
        {"cmd": "settle", "target": "settle_box"},
        {"cmd": "export", "targets": ["settle_box"], "path": "out/claim_settle.stl"},
    ])
    simplify_colour = script("mm", [
        {"cmd": "add", "kind": "sphere", "radius": 10, "segments": 64, "rings": 32, "name": "sp"},
        {"cmd": "simplify", "target": "sp", "ratio": 0.5},
        {"cmd": "export", "targets": ["sp"], "path": "out/simplify_sphere.stl"},
        {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "redbox"},
        {"cmd": "set-color", "target": "redbox", "color": "#C0392B"},
        {"cmd": "export", "targets": ["redbox"], "path": "out/colour_red.3mf"},
    ])
    hollow_fallback = script("mm", [
        {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "sdfbox"},
        {"cmd": "hollow", "target": "sdfbox", "thickness": 9.9},
        {"cmd": "export", "targets": ["sdfbox"], "path": "out/hollow_sdf.stl"},
    ])

    simplify_grid = script("mm", [
        {"cmd": "import", "path": "../fixtures/grid32.stl"},
        {"cmd": "simplify", "target": "grid32", "ratio": 0.01},
        {"cmd": "export", "targets": ["grid32"], "path": "out/simplify_grid32.stl"},
    ])

    scripts = {
        "full_workflow.json": full,
        "undo_redo.json": undoredo,
        "primitives_matrix.json": primitives,
        "boolean_nary.json": boolean_nary,
        "cut_hollow.json": cut,
        "emboss_settle_relief.json": esr,
        "save_load.json": sl,
        "transforms_snap.json": ts,
        "units_inches.json": units,
        "golden_claims.json": golden_claims,
        "simplify_colour.json": simplify_colour,
        "hollow_fallback.json": hollow_fallback,
        "simplify_grid.json": simplify_grid,
    }
    for name, data in scripts.items():
        (scr / name).write_text(json.dumps(data, indent=2) + "\n")

    negatives = {
        "bad_version.json": ({"version": 2, "unit": "mm", "commands": [{"cmd": "undo"}]}, 2, "unsupported script version"),
        "unknown_command.json": (script("mm", [{"cmd": "frobnicate"}]), 2, "unknown command"),
        "bad_enum.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "A"},
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "at": [5, 0, 0], "name": "B"},
            {"cmd": "boolean", "op": "xor", "targets": ["A", "B"]}]), 2, "\"op\""),
        "bad_hex.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "A"},
            {"cmd": "set-color", "target": "A", "color": "#ZZZ"}]), 2, "colour"),
        "missing_input.json": (script("mm", [
            {"cmd": "import", "path": "does_not_exist.stl"}]), 2, "does_not_exist"),
        "degenerate_primitive.json": (script("mm", [
            {"cmd": "add", "kind": "cylinder", "radius": 0, "height": 10}]), 2, "radius"),
        "bad_output_ext.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "A"},
            {"cmd": "export", "targets": ["A"], "path": "out/x.bmp"}]), 2, "unsupported"),
        "missing_font.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [40, 20, 5], "name": "A"},
            {"cmd": "emboss", "target": "A", "text": "A", "font": "NoSuchFont.ttf",
             "size": 5, "depth": 1, "mode": "raised", "placement": {"face": "top"}}]), 2, "font"),
        "boolean_one_target.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [10, 10, 10], "name": "A"},
            {"cmd": "boolean", "op": "merge", "targets": ["A"]}]), 1, "needs at least 2"),
        "cut_miss.json": (script("mm", [
            {"cmd": "add", "kind": "box", "size": [20, 20, 20], "name": "A"},
            {"cmd": "cut", "target": "A", "plane": {"axis": "z", "offset": 100}, "keep": "top"}]), 1, "Cut"),
    }
    neg_exp = {}
    for name, (data, code, sub) in negatives.items():
        (neg / name).write_text(json.dumps(data, indent=2) + "\n")
        neg_exp[name] = {"expected_exit": code, "stderr_contains": sub}

    PI = math.pi
    prim_art = {
        "out/prim_box.stl": {"watertight": True, "volume_expected": 24000.0, "volume_abs_tol": 1e-6, "genus": 0, "triangles": 12},
        "out/prim_wedge.stl": {"watertight": True, "volume_expected": 3000.0, "volume_abs_tol": 1e-6, "genus": 0},
    }
    for tag, sfx in (("64", "64"), ("default", "_default"), ("16", "16")):
        prim_art[f"out/prim_cyl{sfx}.stl"] = {"watertight": True, "volume_expected": 2000*PI, "volume_rel_tol": 0.01, "genus": 0}
        prim_art[f"out/prim_sph{sfx}.stl"] = {"watertight": True, "volume_expected": 4000*PI/3, "volume_rel_tol": 0.01, "genus": 0}
        prim_art[f"out/prim_cone{sfx}.stl"] = {"watertight": True, "volume_expected": 2000*PI/3, "volume_rel_tol": 0.01, "genus": 0}
        prim_art[f"out/prim_torus{sfx}.stl"] = {"watertight": True, "volume_expected": 2*PI*PI*15*25, "volume_rel_tol": 0.01, "genus": 1, "euler_characteristic": 0}

    expectations = {
        "schema": "fettle.verify.phase2_expectations/2",
        "note": "Reconciled with docs/phase2/ux.md schema; result-line matcher normalizes D2 typography (×/x, em dash/-, mm³/mm^3).",
        "scripts": {
            "primitives_matrix.json": {
                "exit": 0, "commands_total": len(prim),
                "line_checks": [
                    {"index": 1, "regex": r'^Added Box "Box 1" - 20 x 30 x 40 mm\.$'},
                    {"index": 3, "regex": r'^Added Cylinder "Cylinder 1" - radius 10 mm, height 20 mm, 64 segments\.$'},
                    {"index": 9, "regex": r'^Added Sphere "Sphere 1" - radius 10 mm, 64 x 32 segments\.$'},
                    {"index": 27, "regex": r'^Added Wedge "Wedge 1" - 20 x 30 x 10 mm\.$'},
                ],
                "artifacts": prim_art,
            },
            "boolean_nary.json": {
                "exit": 0, "commands_total": len(b),
                "line_checks": [
                    {"index": 3, "regex": r'^Boolean: Merge \(2 operands\) - "A_m" \+ "B_m" -> "A_m" \(1 object, [\d,]+ tris\)\.$'},
                    {"index": 21, "regex": r'^Boolean: Subtract \(3 operands\) - "S1" - \("S2" \+ "S3"\) -> "S1" \(1 object, [\d,]+ tris\)\.$'},
                    {"index": 30, "regex": r'^Boolean: Merge \(2 operands\) - "D1" \+ "D2" -> "D1" \(1 object, [\d,]+ tris\)\.$'},
                    {"index": 34, "regex": r'^Boolean: Intersect \(2 operands\) - "E1" & "E2" -> empty - nothing remains\.$'},
                ],
                "artifacts": {
                    "out/bool_merge_AB.stl": {"watertight": True, "volume_expected": 12000.0, "volume_rel_tol": 1e-6},
                    "out/bool_sub_AB.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/bool_int_AB.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/bool_nary_merge.stl": {"watertight": True, "volume_expected": 16000.0, "volume_rel_tol": 1e-6},
                    "out/bool_nary_sub.stl": {"watertight": True, "volume_expected": 2000.0, "volume_rel_tol": 1e-6},
                    "out/bool_nary_int.stl": {"watertight": True, "volume_expected": 2000.0, "volume_rel_tol": 1e-6},
                    "out/bool_disjoint_merge.stl": {"watertight": True, "volume_expected": 2000.0, "volume_rel_tol": 1e-6, "components": 2},
                },
            },
            "cut_hollow.json": {
                "exit": 0, "commands_total": len(cut["commands"]),
                "line_checks": [
                    {"index": 2, "regex": r'^Cut: keep top at z = 10 mm - "cube_top" -> "cube_top top" \([\d,]+ tris, 4,000\.0 mm\^?3\)\.$'},
                    {"index": 5, "regex": r'^Cut: keep bottom at z = 10 mm - "cube_bottom" -> "cube_bottom bottom"'},
                    {"index": 15, "regex": r'^Hollowed "cube_hollow" - 2 mm wall \(method: (offset|sdf_fallback)\)\.$'},
                ],
                "artifacts": {
                    "out/cut_top.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/cut_bottom.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/cut_both_bottom.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/cut_both_top.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-6},
                    "out/cut_arbitrary.stl": {"watertight": True, "volume_expected": 4000.0, "volume_rel_tol": 1e-4},
                    "out/hollow_box20_w2.stl": {"watertight": True, "volume_expected": 3904.0, "volume_rel_tol": 0.01},
                },
            },
            "emboss_settle_relief.json": {
                "exit": 0, "commands_total": len(esr["commands"]),
                "line_checks": [
                    {"index": 2, "regex": r'^Embossed "A8O" on "plate_raised" - raised 1 mm, 3 glyphs\.$'},
                    {"index": 5, "regex": r'^Embossed "Fettle" on "plate_engraved" - engraved 1 mm, 6 glyphs\.$'},
                    {"index": 9, "regex": r'^Settled "tilted" on face \d+ - height [\d.]+ mm, grounded at z = 0\.$'},
                    {"index": 11, "regex": r'^Lithophane "relief1" from .*relief_quadrants\.png - 40 x 40 mm, thickness 0\.4-2\.4 mm, (?:64|65) x (?:64|65) grid\.$', "optional": True},
                ],
                "artifacts": {
                    "out/emboss_A8O_raised.stl": {"watertight": True, "emboss": {"text": "A8O", "size_mm": 10.0, "depth_mm": 1.0, "mode": "raised", "base_volume": 4000.0}},
                    "out/emboss_Fettle_engraved.stl": {"watertight": True, "emboss": {"text": "Fettle", "size_mm": 10.0, "depth_mm": 1.0, "mode": "engraved", "base_volume": 4000.0}},
                    "out/settled_box.stl": {"watertight": True, "bbox_min_z": 0.0, "bbox_min_z_tol": 1e-6},
                    "out/relief_quadrants.stl": {"watertight": True, "relief": {"width_mm": 40.0, "height_mm": 40.0, "t_min_mm": 0.4, "t_max_mm": 2.4, "tol_mm": 0.05}},
                },
            },
            "full_workflow.json": {
                "exit": 0, "commands_total": len(full["commands"]),
                "line_checks": [
                    {"index": 1, "regex": r'^Imported "part_a" - [\d,]+ tris \(stl\)\. Not watertight \(run repair\)\.$'},
                    {"index": 2, "regex": r'^Repaired "part_a" - 2 found, 2 fixed, 0 remaining\. Mesh is watertight\.$'},
                    {"index": 4, "regex": r'^Repaired "part_b" - 1 found, 1 fixed, 0 remaining\. Mesh is watertight\.$'},
                    {"index": 5, "regex": r'^Boolean: Merge \(2 operands\) - "part_a" \+ "part_b" -> "part_a" \(1 object, [\d,]+ tris\)\.$'},
                    {"index": 7, "regex": r'^Boolean: Subtract \(2 operands\) - "part_a" - "hole" -> "part_a" \(1 object, [\d,]+ tris\)\.$'},
                    {"index": 8, "regex": r'^Embossed "Fettle" on "part_a" - raised 1 mm, 6 glyphs\.$'},
                    {"index": 9, "regex": r'^Cut: keep bottom at z = 30 mm - "part_a" -> "part_a bottom"'},
                    {"index": 12, "regex": r'^Saved scene: \d+ objects? -> .*out/full_workflow\.fettle\.$'},
                ],
                "artifacts": {
                    "out/full_workflow.stl": {"watertight": True, "volume_range": [1000.0, 60000.0]},
                    "out/full_workflow.3mf": {"watertight": True, "strict_opc": True},
                    "out/full_workflow.fettle": {"exists": True},
                },
            },
            "transforms_snap.json": {
                "exit": 0, "commands_total": len(ts["commands"]),
                "line_checks": [
                    {"index": 11, "regex": r'^Snapped "S1" to grid 1 mm - origin \(0, 0, 0\) mm\.$'},
                    {"index": 12, "regex": r'^Snapped "S1" to grid 1 mm - origin \(0, 0, 0\) mm\. \(unchanged\)$'},
                    {"index": 16, "regex": r'^Snapped "VA" vertex to "VB" - origin \(20, 20, 0\) mm\.$'},
                    {"index": 20, "regex": r'^Snapped "CA" centre to "CB" - bbox centre \(30, 0, 5\) mm\.$'},
                ],
                "artifacts": {
                    "out/tr_scale_uniform.stl": {"watertight": True, "volume_expected": 8000.0, "volume_rel_tol": 1e-6, "bbox_size": [20.0, 20.0, 20.0]},
                    "out/tr_scale_xyz.stl": {"watertight": True, "volume_expected": 3000.0, "volume_rel_tol": 1e-6, "bbox_size": [20.0, 30.0, 5.0]},
                    "out/tr_rotate.stl": {"watertight": True, "volume_expected": 2000.0, "volume_rel_tol": 1e-6, "bbox_size": [10.0, 20.0, 10.0]},
                    "out/snap_grid.stl": {"watertight": True, "bbox_size": [10.0, 20.0, 5.0], "bbox_min": [-5.0, -10.0, 0.0]},
                    "out/snap_vertex.stl": {"watertight": True, "bbox_min": [15.0, 15.0, 0.0], "bbox_size": [10.0, 10.0, 10.0]},
                    "out/snap_centre.stl": {"watertight": True, "bbox_min": [25.0, -5.0, 0.0], "bbox_size": [10.0, 10.0, 10.0]},
                },
            },
            "units_inches.json": {
                "exit": 0, "commands_total": len(units["commands"]),
                "line_checks": [
                    {"index": 1, "regex": r'^Added Box "U" - 25\.4 x 50\.8 x 25\.4 mm\.$'},
                    {"index": 2, "regex": r'^Moved "U" by \(25\.4, 0, 0\) mm - origin \(25\.4, 0, 0\) mm\.$'},
                ],
                "artifacts": {
                    "out/units_inches.stl": {"watertight": True, "volume_expected": 25.4*50.8*25.4,
                                             "volume_rel_tol": 1e-6, "bbox_size": [25.4, 50.8, 25.4],
                                             "bbox_min": [12.7, -25.4, 0.0]},
                },
            },
            "save_load.json": {
                "exit": 0, "commands_total": len(sl["commands"]),
                "line_checks": [
                    {"index": 9, "regex": r'^Grouped 2 objects into "g1"\.$'},
                    {"index": 11, "regex": r'^Grouped 2 objects into "g_top"\.$'},
                    {"index": 15, "regex": r'^Saved scene: \d+ objects? -> .*out/scene_a\.fettle\.$'},
                    {"index": 17, "regex": r'^Opened .*out/scene_a\.fettle [:—-]+ \d+ objects?, format version 1\.$'},
                ],
                "artifacts": {
                    "out/pre_o1.stl": {"watertight": True},
                    "out/post_o1.stl": {"watertight": True},
                    "out/pre_o4.3mf": {"watertight": True, "strict_opc": True},
                    "out/post_o4.3mf": {"watertight": True, "strict_opc": True},
                    "out/scene_a.fettle": {"exists": True},
                    "out/scene_b.fettle": {"exists": True},
                    "out/scene_roundtrip.fettle": {"exists": True},
                },
            },
            "undo_redo.json": {
                "exit": 0, "commands_total": len(undoredo["commands"]),
                "line_checks": [
                    {"index": 1, "regex": r'^Nothing to undo\.$'},
                    {"index": 2, "regex": r'^Nothing to redo\.$'},
                    {"index": 15, "regex": r'^Undo: Set colour\.$'},
                    {"index": 17, "regex": r'^Undo: Boolean - Subtract\.$'},
                    {"index": 26, "regex": r'^Redo: Add Box\.$'},
                    {"index": 38, "regex": r'^Nothing to redo\.$'},
                    {"index": 41, "regex": r'^Nothing to redo\.$'},
                ],
                "artifacts": {f"out/{n}": {"exists": True} for n in (
                    "f01_add.stl", "f02_move.stl", "f03_rot.stl", "f04_addcyl.stl",
                    "f05_sub.stl", "f06_color.3mf", "u01_after_undo_color.stl",
                    "u02_after_undo_bool.stl", "u03_after_undo_add.stl",
                    "u04_after_undo_rot.stl", "u05_after_undo_move.stl",
                    "r01_redo_add.stl", "r02_redo_move.stl", "r03_redo_rot.stl",
                    "r04_redo_addcyl.stl", "r05_redo_sub.stl", "r06_redo_color.3mf",
                    "after_clear.stl")},
            },
            "simplify_grid.json": {
                "exit": 0, "commands_total": len(simplify_grid["commands"]),
                "line_checks": [
                    {"index": 1, "regex": r'^Imported "grid32" - 12,288 tris \(stl\)\.$'},
                    {"index": 2, "regex": r'^Simplified "grid32" - 12,288 -> 12 tris \(-99\.9%\), volume change 0\.0%\.$'},
                ],
                "artifacts": {
                    "out/simplify_grid32.stl": {"watertight": True, "volume_expected": 1000.0, "volume_rel_tol": 0.01, "triangles": 12},
                },
            },
            "golden_claims.json": {
                "exit": 0, "commands_total": len(golden_claims["commands"]),
                "artifacts": {
                    "out/claim_box20.stl": {"watertight": True, "volume_expected": 8000.0, "volume_abs_tol": 1e-6, "triangles": 12, "vertices": 8, "genus": 0},
                    "out/claim_wedge20.stl": {"watertight": True, "volume_expected": 2000.0, "volume_abs_tol": 1e-6, "triangles": 8, "vertices": 6, "genus": 0},
                    "out/claim_cyl32.stl": {"watertight": True, "volume_expected": 785.3981633974483, "volume_rel_tol": 0.01, "triangles": 124, "vertices": 64, "genus": 0},
                    "out/claim_cone32.stl": {"watertight": True, "volume_expected": 261.7993877991494, "volume_rel_tol": 0.01, "triangles": 62, "vertices": 33, "genus": 0},
                    "out/claim_sph32x16.stl": {"watertight": True, "volume_expected": 523.5987755982989, "volume_rel_tol": 0.01, "triangles": 960, "vertices": 482, "genus": 0},
                    "out/claim_torus32x16.stl": {"watertight": True, "volume_expected": 1776.528792232393, "volume_rel_tol": 0.01, "triangles": 1024, "vertices": 512, "genus": 1},
                    "out/claim_settle.stl": {"watertight": True, "volume_expected": 6000.0, "volume_rel_tol": 1e-6, "triangles": 12, "bbox_min_z": 0.0, "bbox_min_z_tol": 1e-6},
                },
            },
            "simplify_colour.json": {
                "exit": 0, "commands_total": len(simplify_colour["commands"]),
                "line_checks": [
                    {"index": 2, "regex": r'^Simplified "sp" - 3,968 -> [\d,]+ tris \(-5[\d.]+%\), volume change [\d.]+%\.$'},
                    {"index": 5, "regex": r'^Set colour "redbox" -> #C0392B\.$'},
                ],
                "artifacts": {
                    "out/simplify_sphere.stl": {"watertight": True, "volume_expected": 4188.790204786391, "volume_rel_tol": 0.01, "triangles_max": 1984, "triangles_min": 2},
                    "out/colour_red.3mf": {"watertight": True, "strict_opc": True, "colors_include": ["#C0392B"]},
                },
            },
            "hollow_fallback.json": {
                "exit": 0, "commands_total": len(hollow_fallback["commands"]),
                "line_checks": [
                    {"index": 2, "regex": r'^Hollowed "sdfbox" - 9\.9 mm wall \(method: sdf_fallback\)\.$'},
                ],
                "artifacts": {
                    "out/hollow_sdf.stl": {"watertight": True, "volume_range": [7000.0, 8001.0], "triangles_min": 1000},
                },
            },
        },
        "undo_redo_hashes": {
            "equal_pairs": [
                ["u01_after_undo_color.stl", "f05_sub.stl"],
                ["u02_after_undo_bool.stl", "f04_addcyl.stl"],
                ["u03_after_undo_add.stl", "f03_rot.stl"],
                ["u04_after_undo_rot.stl", "f02_move.stl"],
                ["u05_after_undo_move.stl", "f01_add.stl"],
                ["r01_redo_add.stl", "f01_add.stl"],
                ["r02_redo_move.stl", "f02_move.stl"],
                ["r03_redo_rot.stl", "f03_rot.stl"],
                ["r04_redo_addcyl.stl", "f04_addcyl.stl"],
                ["r05_redo_sub.stl", "f05_sub.stl"],
                ["r06_redo_color.3mf", "f06_color.3mf"],
            ],
        },
        "save_load_hashes": {
            "byte_identical_pairs": [["scene_a.fettle", "scene_b.fettle"]],
            "hash_equal_pairs": [["pre_o1.stl", "post_o1.stl"], ["pre_o4.3mf", "post_o4.3mf"]],
        },
        "negative_scripts": neg_exp,
    }
    (out / "expectations.json").write_text(json.dumps(expectations, indent=2) + "\n")

    # ---------------- hostile .fettle placeholders ----------------
    (hostile / "bad_json.fettle").write_text('{"format": "fettle-project", "version": 1, "scene": {')
    (hostile / "truncated.fettle").write_bytes(b'{"format":"fettle-project","version":1,"objects":[')
    (hostile / "newer_version.fettle").write_text(json.dumps({"format": "fettle-project", "version": 999, "objects": []}))
    (hostile / "unknown_format.fettle").write_text(json.dumps({"format": "other-project", "version": 1}))
    (hostile / "missing_payload.fettle").write_text(json.dumps(
        {"format": "fettle-project", "version": 1, "objects": [{"id": 1, "mesh": {"encoding": "raw", "length": 6}}]}))
    (hostile / "absurd_length.fettle").write_text(json.dumps(
        {"format": "fettle-project", "version": 1, "objects": [{"id": 1, "mesh": {"encoding": "raw", "length": 10**18}}]}))
    (hostile / "non_utf8.fettle").write_bytes(b'{"format":"fettle-project","version":1,"name":"\xff\xfe\x00bad"}')
    (hostile / "README.txt").write_text(
        "PLACEHOLDER hostile .fettle inputs (Phase 2 Round 1). Adapt byte layout to\n"
        "the shipped .fettle container spec once documented in Round 2.\n")
    print(f"wrote Phase 2 fixtures to {out}: {len(scripts)} scripts, {len(negatives)} negative scripts, "
          f"{len(list(fix.glob('*.stl')))} mesh fixtures, {len(list(hostile.glob('*.fettle')))} hostile placeholders")


if __name__ == "__main__":
    main(sys.argv)
