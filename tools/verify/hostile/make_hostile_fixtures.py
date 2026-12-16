#!/usr/bin/env python3
"""Generate hostile / edge-case fixtures for Phase 1 parsers (stdlib only).

3MF: empty zip, missing [Content_Types].xml, missing _rels/.rels, path
traversal entry, malformed XML, truncated zip, absurd triangle index, zip bomb
(~100 MB zeros -> ~100 KB compressed), valid foreign-namespace-prefix 3MF.
PLY: bad header, absurd vertex count, truncated binary, bad face index.
OBJ: garbage tokens, huge face index, truncated vertex lines.
Writes manifest.json with expected validator / CLI outcomes.
"""
from __future__ import annotations

import json
import sys
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "fixtures"))
from make_phase1_fixtures import make_3mf  # noqa: E402

CORE = "http://schemas.microsoft.com/3dmanufacturing/core/2015/02"
CT = (
    '<?xml version="1.0" encoding="UTF-8"?>\n'
    '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">\n'
    ' <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>\n'
    ' <Default Extension="xml" ContentType="application/xml"/>\n'
    ' <Override PartName="/3D/3dmodel.model" '
    'ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>\n'
    '</Types>\n')
RELS = (
    '<?xml version="1.0" encoding="UTF-8"?>\n'
    '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">\n'
    ' <Relationship Target="/3D/3dmodel.model" Id="rel0" '
    'Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>\n'
    '</Relationships>\n')
MIN_MODEL = (
    f'<?xml version="1.0" encoding="UTF-8"?>\n'
    f'<model unit="millimeter" xmlns="{CORE}">'
    f'<resources><object id="1" type="model"><mesh><vertices>'
    f'<vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/>'
    f'</vertices><triangles><triangle v1="0" v2="1" v3="2"/>'
    f'</triangles></mesh></object></resources>'
    f'<build><item objectid="1"/></build></model>\n')


def write_zip(path, entries, compression=zipfile.ZIP_DEFLATED):
    with zipfile.ZipFile(path, "w", compression=compression) as zf:
        for name, data in entries.items():
            zf.writestr(name, data)


def append_zip_entry(src, dst, name, data):
    with zipfile.ZipFile(src) as zin:
        entries = {n: zin.read(n) for n in zin.namelist()}
    entries[name] = data
    write_zip(dst, entries)


def main(argv):
    out = Path(argv[1] if len(argv) > 1 else HERE / "fixtures")
    out.mkdir(parents=True, exist_ok=True)
    manifest = []

    def add(name, kind, rel_path, **extra):
        manifest.append({"name": name, "kind": kind, "file": rel_path, **extra})

    # ---- valid foreign-namespace-prefix 3MF (should be accepted)
    make_3mf(out / "foreign_prefix.3mf", prefix="hx", colors=True,
             build_transforms=None)
    add("foreign_prefix", "3mf", "foreign_prefix.3mf",
        validator_valid=True, cli_expect="accept")

    # ---- empty zip
    with zipfile.ZipFile(out / "empty_zip.3mf", "w"):
        pass
    add("empty_zip", "3mf", "empty_zip.3mf", validator_valid=False, cli_expect="error")

    # ---- missing [Content_Types].xml
    write_zip(out / "missing_content_types.3mf",
              {"_rels/.rels": RELS, "3D/3dmodel.model": MIN_MODEL})
    add("missing_content_types", "3mf", "missing_content_types.3mf",
        validator_valid=False, cli_expect="error")

    # ---- missing _rels/.rels
    write_zip(out / "missing_rels.3mf",
              {"[Content_Types].xml": CT, "3D/3dmodel.model": MIN_MODEL})
    add("missing_rels", "3mf", "missing_rels.3mf",
        validator_valid=False, cli_expect="error")

    # ---- malformed XML model
    write_zip(out / "malformed_xml.3mf",
              {"[Content_Types].xml": CT, "_rels/.rels": RELS,
               "3D/3dmodel.model": "<model><resources><object id=\"1\"><mesh><vertices>"})
    add("malformed_xml", "3mf", "malformed_xml.3mf",
        validator_valid=False, cli_expect="error")

    # ---- path traversal entry
    write_zip(out / "_base_tmp.3mf",
              {"[Content_Types].xml": CT, "_rels/.rels": RELS,
               "3D/3dmodel.model": MIN_MODEL})
    append_zip_entry(out / "_base_tmp.3mf", out / "path_traversal.3mf",
                     "../../evil_p1_hostile.txt", "evil\n")
    (out / "_base_tmp.3mf").unlink()
    add("path_traversal", "3mf", "path_traversal.3mf",
        validator_valid=False, cli_expect="error")

    # ---- truncated zip (cut valid package in half)
    valid_bytes = (out / "foreign_prefix.3mf").read_bytes()
    (out / "truncated_zip.3mf").write_bytes(valid_bytes[: max(10, len(valid_bytes) // 2)])
    add("truncated_zip", "3mf", "truncated_zip.3mf",
        validator_valid=False, cli_expect="error")

    # ---- absurd triangle index (vertex count 3, index 4294967295)
    absurd_model = (
        f'<?xml version="1.0" encoding="UTF-8"?>\n'
        f'<model unit="millimeter" xmlns="{CORE}">'
        f'<resources><object id="1" type="model"><mesh><vertices>'
        f'<vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/>'
        f'</vertices><triangles><triangle v1="4294967295" v2="1" v3="2"/>'
        f'</triangles></mesh></object></resources>'
        f'<build><item objectid="1"/></build></model>\n')
    write_zip(out / "absurd_counts.3mf",
              {"[Content_Types].xml": CT, "_rels/.rels": RELS,
               "3D/3dmodel.model": absurd_model})
    add("absurd_counts", "3mf", "absurd_counts.3mf",
        validator_valid=False, cli_expect="error")

    # ---- zip bomb: 100 MB of zeros in the model part, ~100 KB compressed
    bomb = out / "zip_bomb.3mf"
    with zipfile.ZipFile(bomb, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zf.writestr("[Content_Types].xml", CT)
        zf.writestr("_rels/.rels", RELS)
        with zf.open("3D/3dmodel.model", "w") as w:
            chunk = b"\0" * (1024 * 1024)
            for _ in range(100):
                w.write(chunk)
    add("zip_bomb", "3mf", "zip_bomb.3mf", validator_valid=False,
        cli_expect="error", note="100 MB zeros compressed to ~100 KB")
    # ---- zip bomb as extra undeclared/large metadata part (valid model)
    base_valid = out / "foreign_prefix.3mf"
    bomb_extra = out / "zip_bomb_extra.3mf"
    with zipfile.ZipFile(bomb_extra, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        with zipfile.ZipFile(base_valid) as zin:
            for n in zin.namelist():
                zf.writestr(n, zin.read(n))
        with zf.open("Metadata/padding.bin", "w") as w:
            chunk = b"\0" * (1024 * 1024)
            for _ in range(100):
                w.write(chunk)
    add("zip_bomb_extra", "3mf", "zip_bomb_extra.3mf", validator_valid=False,
        cli_expect="error_or_safe_ignore", note="100 MB zeros extra part")

    # ---- malformed PLY
    (out / "bad_header.ply").write_text(
        "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\n")
    add("bad_header_ply", "ply", "bad_header.ply", cli_expect="error")

    (out / "huge_vertex_count.ply").write_text(
        "ply\nformat ascii 1.0\nelement vertex 4000000000\n"
        "property float x\nproperty float y\nproperty float z\n"
        "element face 0\nproperty list uchar int vertex_indices\nend_header\n0 0 0\n")
    add("huge_vertex_count_ply", "ply", "huge_vertex_count.ply",
        cli_expect="error", note="absurd vertex count 4e9")

    hdr = ("ply\nformat binary_little_endian 1.0\n"
           "element vertex 100\nproperty float x\nproperty float y\nproperty float z\n"
           "element face 190\nproperty list uchar int vertex_indices\nend_header\n")
    (out / "truncated_binary.ply").write_bytes(hdr.encode() + b"\x00" * 30)
    add("truncated_binary_ply", "ply", "truncated_binary.ply", cli_expect="error")

    (out / "bad_face_index.ply").write_text(
        "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\n"
        "property float z\nelement face 1\nproperty list uchar int vertex_indices\n"
        "end_header\n0 0 0\n1 0 0\n0 1 0\n3 99 100 101\n")
    add("bad_face_index_ply", "ply", "bad_face_index.ply", cli_expect="error")

    # ---- malformed OBJ
    (out / "garbage.obj").write_text(
        "this is not an obj\nv x y z\nf a b c\nf 999 999 999\n"
        "f 1 2\nvn nan\n")
    add("garbage_obj", "obj", "garbage.obj", cli_expect="error_or_empty")

    (out / "huge_index.obj").write_text(
        "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 4294967295 1 2\n")
    add("huge_index_obj", "obj", "huge_index.obj", cli_expect="error")

    (out / "truncated.obj").write_text("v 1 2\nv 3\nf 1 2 3\n")
    add("truncated_obj", "obj", "truncated.obj", cli_expect="error")

    (out / "manifest.json").write_text(json.dumps({"fixtures": manifest}, indent=2) + "\n")
    sz_bomb = bomb.stat().st_size
    sz_extra = bomb_extra.stat().st_size
    print(f"wrote {len(manifest)} hostile fixtures to {out} "
          f"(zip_bomb={sz_bomb} bytes, zip_bomb_extra={sz_extra} bytes)")


if __name__ == "__main__":
    main(sys.argv)
