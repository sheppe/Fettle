#!/usr/bin/env python3
"""Generate Phase 1 self-test fixtures: valid 3MF (colours + build transforms
+ foreign prefixes), valid PLY (ASCII/binary), 10 mm cube STL/OBJ, and
round-trip pairs manifests. All generated programmatically (stdlib only)."""
from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

CUBE10_V = [
    (0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 10.0, 0.0), (0.0, 10.0, 0.0),
    (0.0, 0.0, 10.0), (10.0, 0.0, 10.0), (10.0, 10.0, 10.0), (0.0, 10.0, 10.0),
]
CUBE_TRIS = [
    (0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7),
    (0, 1, 5), (0, 5, 4), (3, 7, 6), (3, 6, 2),
    (0, 4, 7), (0, 7, 3), (1, 2, 6), (1, 6, 5),
]


def cube_tris(scale=1.0, offset=(0.0, 0.0, 0.0)):
    return [tuple((p[0] * scale + offset[0], p[1] * scale + offset[1], p[2] * scale + offset[2])
                  for p in CUBE10_V) for tri in CUBE_TRIS
            for p in [CUBE10_V[tri[0]], CUBE10_V[tri[1]], CUBE10_V[tri[2]]]]


def tris_list(scale=1.0, offset=(0.0, 0.0, 0.0)):
    out = []
    for i, j, k in CUBE_TRIS:
        tri = []
        for idx in (i, j, k):
            p = CUBE10_V[idx]
            tri.append((p[0] * scale + offset[0], p[1] * scale + offset[1], p[2] * scale + offset[2]))
        out.append(tuple(tri))
    return out


def write_binary_stl(path, tris):
    import math
    out = bytearray(b"Fettle Phase 1 fixture".ljust(80, b"\0"))
    out += struct.pack("<I", len(tris))
    for a, b, c in tris:
        u = (b[0]-a[0], b[1]-a[1], b[2]-a[2])
        v = (c[0]-a[0], c[1]-a[1], c[2]-a[2])
        n = (u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0])
        l = math.sqrt(sum(x*x for x in n)) or 1.0
        n = tuple(x/l for x in n)
        out += struct.pack("<12fH", *n, *a, *b, *c, 0)
    path.write_bytes(bytes(out))


def write_ascii_stl(path, tris):
    lines = ["solid cube10"]
    for a, b, c in tris:
        lines += ["  facet normal 0 0 1", "    outer loop"]
        for p in (a, b, c):
            lines.append(f"      vertex {p[0]:g} {p[1]:g} {p[2]:g}")
        lines += ["    endloop", "  endfacet"]
    lines.append("endsolid cube10")
    path.write_text("\n".join(lines) + "\n")


def box_tris(sx, sy, sz):
    v = [(0, 0, 0), (sx, 0, 0), (sx, sy, 0), (0, sy, 0),
         (0, 0, sz), (sx, 0, sz), (sx, sy, sz), (0, sy, sz)]
    out = []
    for i, j, k in CUBE_TRIS:
        out.append(((float(v[i][0]), float(v[i][1]), float(v[i][2])),
                    (float(v[j][0]), float(v[j][1]), float(v[j][2])),
                    (float(v[k][0]), float(v[k][1]), float(v[k][2]))))
    return out


def write_ply_ascii(path, verts, tris):
    lines = ["ply", "format ascii 1.0", f"element vertex {len(verts)}",
             "property float x", "property float y", "property float z",
             f"element face {len(tris)}", "property list uchar int vertex_indices",
             "end_header"]
    for x, y, z in verts:
        lines.append(f"{x:g} {y:g} {z:g}")
    for t in tris:
        lines.append(f"3 {t[0]} {t[1]} {t[2]}")
    path.write_text("\n".join(lines) + "\n")


def write_ply_binary(path, verts, tris):
    header = ("ply\nformat binary_little_endian 1.0\n"
              f"element vertex {len(verts)}\n"
              "property float x\nproperty float y\nproperty float z\n"
              f"element face {len(tris)}\n"
              "property list uchar int vertex_indices\nend_header\n")
    data = bytearray(header.encode("ascii"))
    for x, y, z in verts:
        data += struct.pack("<3f", x, y, z)
    for a, b, c in tris:
        data += struct.pack("<B3i", 3, a, b, c)
    path.write_bytes(bytes(data))


def make_3mf(path, prefix=None, colors=True, build_transforms=None,
             unit="millimeter", extra_entries=None):
    """Write a minimal valid OPC 3MF. build_transforms: list of transform
    strings or None (single identity item)."""
    p = (prefix + ":") if prefix else ""
    ns_attr = f'xmlns:{prefix}="{CORE_NS}"' if prefix else f'xmlns="{CORE_NS}"'

    ct = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">\n'
        ' <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>\n'
        ' <Default Extension="xml" ContentType="application/xml"/>\n'
        ' <Override PartName="/3D/3dmodel.model" '
        'ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>\n'
        '</Types>\n')
    rels = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">\n'
        ' <Relationship Target="/3D/3dmodel.model" Id="rel0" '
        'Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>\n'
        '</Relationships>\n')
    lines = [f'<?xml version="1.0" encoding="UTF-8"?>',
             f'<{p}model unit="{unit}" xml:lang="en-US" {ns_attr}>',
             f' <{p}resources>']
    colors_xml = ""
    if colors:
        colors_xml += (
            f'  <{p}basematerials id="1"><{p}base name="Red" displaycolor="#FF0000"/></{p}basematerials>\n'
            f'  <{p}colorgroup id="2"><{p}color color="#00FF00"/><{p}color color="#0000FF"/></{p}colorgroup>\n')
    lines.append(colors_xml.rstrip("\n"))
    pid_attr = ' pid="1" pindex="0"' if colors else ""
    lines.append(f'  <{p}object id="3" type="model" name="cube10"{pid_attr}>')
    lines.append(f'   <{p}mesh><{p}vertices>')
    for x, y, z in CUBE10_V:
        lines.append(f'     <{p}vertex x="{x:g}" y="{y:g}" z="{z:g}"/>')
    lines.append(f'   </{p}vertices><{p}triangles>')
    for i, (a, b, c) in enumerate(CUBE_TRIS):
        extra = ' pid="2" pindex="1"' if (colors and i == 0) else ""
        lines.append(f'     <{p}triangle v1="{a}" v2="{b}" v3="{c}"{extra}/>')
    lines.append(f'   </{p}triangles></{p}mesh>')
    lines.append(f'  </{p}object>')
    lines.append(f' </{p}resources>')
    lines.append(f' <{p}build>')
    if build_transforms is None:
        lines.append(f'  <{p}item objectid="3"/>')
    else:
        for tr in build_transforms:
            if tr:
                lines.append(f'  <{p}item objectid="3" transform="{tr}"/>')
            else:
                lines.append(f'  <{p}item objectid="3"/>')
    lines.append(f' </{p}build>')
    lines.append(f'</{p}model>')
    model = "\n".join(lines) + "\n"

    import zipfile
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("[Content_Types].xml", ct)
        zf.writestr("_rels/.rels", rels)
        zf.writestr("3D/3dmodel.model", model)
        for name, payload in (extra_entries or {}).items():
            zf.writestr(name, payload)


CORE_NS = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02"


def main(argv):
    out = Path(argv[1] if len(argv) > 1 else Path(__file__).parent / "out/phase1")
    out.mkdir(parents=True, exist_ok=True)
    tris = tris_list()
    verts = CUBE10_V

    write_binary_stl(out / "cube10.stl", tris)
    write_ascii_stl(out / "cube10_ascii.stl", tris)
    write_binary_stl(out / "cube20.stl", tris_list(scale=2.0))
    # wall-thickness fixtures: 20x20x0.4 mm thin plate and 20x20x5 mm thick solid
    write_binary_stl(out / "thin_plate.stl", box_tris(20.0, 20.0, 0.4))
    write_binary_stl(out / "thick_solid.stl", box_tris(20.0, 20.0, 5.0))
    write_ply_ascii(out / "cube10.ply", verts, CUBE_TRIS)
    write_ply_binary(out / "cube10_bin.ply", verts, CUBE_TRIS)
    # simple OBJ
    obj = ["# cube10"] + [f"v {x:g} {y:g} {z:g}" for x, y, z in verts]
    obj += [f"f {a+1} {b+1} {c+1}" for a, b, c in CUBE_TRIS]
    (out / "cube10.obj").write_text("\n".join(obj) + "\n")

    # single-build cube 3MF for round-trip comparison
    make_3mf(out / "cube10.3mf", prefix=None, colors=False, build_transforms=None)
    # colours + two build items with a translation transform
    make_3mf(out / "valid_colors_multi.3mf", prefix=None, colors=True,
             build_transforms=[None, "1 0 0 0 1 0 0 0 1 20 0 0"])
    # foreign namespace prefix variant (same geometry, strictly valid OPC)
    make_3mf(out / "valid_foreign_prefix.3mf", prefix="f", colors=True,
             build_transforms=None)
    # valid 3MF with an extra declared metadata part (ignored_parts exercise)
    ct_extra = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">\n'
        ' <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>\n'
        ' <Default Extension="xml" ContentType="application/xml"/>\n'
        ' <Default Extension="txt" ContentType="text/plain"/>\n'
        ' <Override PartName="/3D/3dmodel.model" '
        'ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>\n'
        '</Types>\n')
    make_3mf(out / "valid_extra_part.3mf", colors=False,
             extra_entries={"Metadata/note.txt": "hello"})
    # patch content types for the extra declared part
    import zipfile
    with zipfile.ZipFile(out / "valid_extra_part.3mf") as zin:
        entries = {n: zin.read(n) for n in zin.namelist()}
    entries["[Content_Types].xml"] = ct_extra.encode()
    with zipfile.ZipFile(out / "valid_extra_part.3mf", "w", compression=zipfile.ZIP_DEFLATED) as zout:
        for n, data in entries.items():
            zout.writestr(n, data)

    pairs = [
        {"label": "stl_to_3mf", "original": str(out / "cube10.stl"),
         "exported": str(out / "cube10.3mf")},
        {"label": "stl_to_ply_ascii", "original": str(out / "cube10.stl"),
         "exported": str(out / "cube10.ply")},
        {"label": "stl_to_ply_binary", "original": str(out / "cube10.stl"),
         "exported": str(out / "cube10_bin.ply")},
        {"label": "stl_to_ascii_stl", "original": str(out / "cube10.stl"),
         "exported": str(out / "cube10_ascii.stl")},
        {"label": "stl_to_obj", "original": str(out / "cube10.stl"),
         "exported": str(out / "cube10.obj")},
        {"label": "3mf_multi_self", "original": str(out / "valid_colors_multi.3mf"),
         "exported": str(out / "valid_colors_multi.3mf")},
    ]
    (out / "roundtrip_pairs.json").write_text(json.dumps({"pairs": pairs}, indent=2) + "\n")
    mismatch = [{"label": "cube20_vs_cube10_mismatch",
                 "original": str(out / "cube20.stl"),
                 "exported": str(out / "cube10.stl")}]
    (out / "roundtrip_pairs_mismatch.json").write_text(json.dumps({"pairs": mismatch}, indent=2) + "\n")
    print(f"wrote Phase 1 fixtures to {out}")


if __name__ == "__main__":
    main(sys.argv)
