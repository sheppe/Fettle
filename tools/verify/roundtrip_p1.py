#!/usr/bin/env python3
"""Independent Phase 1 round-trip harness (Python 3 stdlib only).

Given original + Fettle-exported file pairs (STL binary/ASCII, OBJ, PLY
ASCII/binary, 3MF), independently parses both with our own parsers
(check_mesh for STL/OBJ, check_3mf for 3MF, built-in PLY parser) and compares:
triangle count (must be equal), bbox (tolerance), closedness, and signed
volume when closed (relative delta <= 1e-4).

Usage:
  roundtrip_p1.py ORIGINAL EXPORTED [--json]
  roundtrip_p1.py --pairs pairs.json [--json]
  roundtrip_p1.py                 # auto: "nothing to check yet" if no manifest
Pairs manifest: {"pairs":[{"original":..., "exported":..., "label":...}, ...]}
Exit codes: 0 all pairs pass (or nothing to check yet), 1 mismatch/parse error,
2 usage error.
"""
from __future__ import annotations

import argparse
import json
import math
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402
import check_3mf  # noqa: E402

DEFAULT_MANIFESTS = [
    REPO / "corpus/phase1/roundtrip_pairs.json",
    REPO / "corpus/phase1_roundtrip.json",
    REPO / "docs/phase1/roundtrip_pairs.json",
]
BBOX_REL_TOL = 1e-5
VOLUME_REL_TOL = 1e-4
TRIS_EXACT = True


# ---------------------------------------------------------------- PLY parser

PLY_TYPES = {
    "char": ("b", 1), "int8": ("b", 1), "uchar": ("B", 1), "uint8": ("B", 1),
    "short": ("h", 2), "int16": ("h", 2), "ushort": ("H", 2), "uint16": ("H", 2),
    "int": ("i", 4), "int32": ("i", 4), "uint": ("I", 4), "uint32": ("I", 4),
    "float": ("f", 4), "float32": ("f", 4), "double": ("d", 8), "float64": ("d", 8),
}


def parse_ply(path):
    """Independent minimal PLY parser (ascii + binary LE/BE). Returns triangle
    soup (list of ((x,y,z),(x,y,z),(x,y,z))). Raises ValueError on bad input."""
    data = Path(path).read_bytes()
    if not data:
        raise ValueError("empty PLY file")
    # header is ASCII lines terminated by end_header
    end = data.find(b"end_header")
    if end < 0:
        raise ValueError("PLY missing end_header")
    nl = data.find(b"\n", end)
    if nl < 0:
        raise ValueError("PLY missing newline after end_header")
    header = data[:end].decode("ascii", errors="replace").splitlines()
    rest = data[nl + 1:]
    if not header or header[0].strip().lower() != "ply":
        raise ValueError("PLY missing 'ply' magic")
    fmt = None
    elements = []
    cur = None
    for line in header[1:]:
        line = line.strip()
        if not line or line.startswith("comment") or line.startswith("obj_info"):
            continue
        parts = line.split()
        key = parts[0].lower()
        if key == "format" and len(parts) >= 2:
            fmt = parts[1].lower()
        elif key == "element" and len(parts) >= 3:
            try:
                count = int(parts[2])
            except ValueError:
                raise ValueError(f"bad PLY element count: {parts[2]!r}")
            if count < 0 or count > 20_000_000:
                raise ValueError(f"absurd PLY element count: {count}")
            cur = {"name": parts[1].lower(), "count": count, "props": []}
            elements.append(cur)
        elif key == "property" and cur is not None:
            if len(parts) >= 5 and parts[1].lower() == "list":
                cur["props"].append({"name": parts[4].lower(), "list": True,
                                     "count_type": parts[2].lower(),
                                     "item_type": parts[3].lower()})
            elif len(parts) >= 3:
                cur["props"].append({"name": parts[2].lower(), "list": False,
                                     "type": parts[1].lower()})
            else:
                raise ValueError(f"malformed PLY property line: {line!r}")
    if fmt not in ("ascii", "binary_little_endian", "binary_big_endian"):
        raise ValueError(f"unsupported PLY format: {fmt!r}")

    verts = []
    tris = []
    if fmt == "ascii":
        lines = rest.decode("ascii", errors="replace").splitlines()
        pos = 0
        for el in elements:
            for _ in range(el["count"]):
                if pos >= len(lines):
                    raise ValueError(f"truncated PLY ascii data in element {el['name']}")
                toks = lines[pos].split()
                pos += 1
                vals = []
                ti = 0
                for prop in el["props"]:
                    if prop["list"]:
                        if ti >= len(toks):
                            raise ValueError("truncated PLY list property")
                        try:
                            n = int(toks[ti])
                        except ValueError:
                            raise ValueError("bad PLY list count")
                        ti += 1
                        if n < 0 or n > 1_000_000 or ti + n > len(toks):
                            raise ValueError("absurd/truncated PLY list property")
                        vals.append([int(x) for x in toks[ti:ti + n]])
                        ti += n
                    else:
                        if ti >= len(toks):
                            raise ValueError("truncated PLY scalar property")
                        vals.append(toks[ti])
                        ti += 1
                if el["name"] == "vertex":
                    names = [p["name"] for p in el["props"]]
                    if not all(k in names for k in ("x", "y", "z")):
                        raise ValueError("PLY vertex element missing x/y/z")
                    x = float(vals[names.index("x")])
                    y = float(vals[names.index("y")])
                    z = float(vals[names.index("z")])
                    if not all(math.isfinite(c) for c in (x, y, z)):
                        raise ValueError("non-finite PLY vertex")
                    verts.append((x, y, z))
                elif el["name"] == "face":
                    names = [p["name"] for p in el["props"]]
                    fi = None
                    for nm in ("vertex_indices", "vertex_index"):
                        if nm in names:
                            fi = names.index(nm)
                            break
                    if fi is None or not el["props"][fi]["list"]:
                        raise ValueError("PLY face missing vertex_indices list")
                    idxs = vals[fi]
                    for k in range(1, len(idxs) - 1):
                        tris.append((idxs[0], idxs[k], idxs[k + 1]))
    else:
        endian = "<" if fmt == "binary_little_endian" else ">"
        off = 0

        def need(n):
            if off + n > len(rest):
                raise ValueError("truncated PLY binary data")

        def read_scalar(t):
            nonlocal off
            fmtc, size = PLY_TYPES.get(t, (None, 0))
            if fmtc is None:
                raise ValueError(f"unknown PLY property type: {t}")
            need(size)
            v = struct.unpack_from(endian + fmtc, rest, off)[0]
            off += size
            return v

        for el in elements:
            for _ in range(el["count"]):
                rec = {}
                for prop in el["props"]:
                    if prop["list"]:
                        ct, cs = PLY_TYPES.get(prop["count_type"], (None, 0))
                        it, isz = PLY_TYPES.get(prop["item_type"], (None, 0))
                        if ct is None or it is None:
                            raise ValueError("unknown PLY list type")
                        need(cs)
                        n = struct.unpack_from(endian + ct, rest, off)[0]
                        off += cs
                        if n < 0 or n > 1_000_000 or off + n * isz > len(rest):
                            raise ValueError("absurd/truncated PLY list in binary data")
                        vals = list(struct.unpack_from(endian + str(n) + it, rest, off))
                        off += n * isz
                        rec[prop["name"]] = vals
                    else:
                        rec[prop["name"]] = read_scalar(prop["type"])
                if el["name"] == "vertex":
                    if not all(k in rec for k in ("x", "y", "z")):
                        raise ValueError("PLY vertex element missing x/y/z")
                    pt = (float(rec["x"]), float(rec["y"]), float(rec["z"]))
                    if not all(math.isfinite(c) for c in pt):
                        raise ValueError("non-finite PLY vertex")
                    verts.append(pt)
                elif el["name"] == "face":
                    idxs = rec.get("vertex_indices", rec.get("vertex_index"))
                    if not isinstance(idxs, list) or len(idxs) < 3:
                        raise ValueError("PLY face missing/invalid vertex_indices list")
                    for k in range(1, len(idxs) - 1):
                        tris.append((idxs[0], idxs[k], idxs[k + 1]))
    if not verts:
        raise ValueError("PLY has no vertices")
    out = []
    nv = len(verts)
    for a, b, c in tris:
        if not (0 <= a < nv and 0 <= b < nv and 0 <= c < nv):
            raise ValueError("PLY face index out of range")
        out.append((verts[a], verts[b], verts[c]))
    return out


def load_any(path: Path):
    """Returns (tris, format, errors)."""
    suffix = path.suffix.lower()
    if not path.is_file():
        return [], suffix.lstrip(".") or "?", [f"file not found: {path}"]
    try:
        if suffix in (".stl", ".obj"):
            fmt, tris, errors, _size, _meta = check_mesh.load_mesh(path)
            return tris, fmt, errors
        if suffix == ".ply":
            return parse_ply(path), "ply", []
        if suffix == ".3mf":
            res, tris = check_3mf.load_geometry(path, strict_opc=False)
            return tris, "3mf", list(res.get("errors", []))
        return [], suffix.lstrip(".") or "?", [f"unsupported format: {suffix}"]
    except Exception as exc:
        return [], suffix.lstrip(".") or "?", [f"{type(exc).__name__}: {exc}"]


def metrics(tris):
    st = check_mesh.analyze_triangles(tris, self_intersect=False)
    return {
        "triangles": len(tris),
        "bbox_min": st["bbox_min"],
        "bbox_max": st["bbox_max"],
        "bbox_diag": st["bbox_diag"],
        "closed_manifold": st["closed_manifold"],
        "watertight": st["watertight"],
        "signed_volume": st["signed_volume"],
        "surface_area": st["surface_area"],
        "connected_components": st["connected_components"],
    }


def compare_pair(original, exported, label=None):
    orig_path, exp_path = Path(original), Path(exported)
    otris, ofmt, oerr = load_any(orig_path)
    etris, efmt, eerr = load_any(exp_path)
    rec = {
        "label": label or orig_path.name,
        "original": str(orig_path), "exported": str(exp_path),
        "original_format": ofmt, "exported_format": efmt,
        "errors": [],
        "checks": {},
        "ok": False,
    }
    if oerr:
        rec["errors"] += [f"original: {e}" for e in oerr]
    if eerr:
        rec["errors"] += [f"exported: {e}" for e in eerr]
    if rec["errors"]:
        return rec
    om, em = metrics(otris), metrics(etris)
    rec["original_metrics"] = om
    rec["exported_metrics"] = em
    checks = rec["checks"]
    checks["triangles_equal"] = (om["triangles"] == em["triangles"])
    diag_ref = max(om["bbox_diag"], em["bbox_diag"], 1e-12)
    bbox_tol = max(1e-12, BBOX_REL_TOL * diag_ref)
    bbox_diff = max(
        max(abs(om["bbox_min"][i] - em["bbox_min"][i]) for i in range(3)),
        max(abs(om["bbox_max"][i] - em["bbox_max"][i]) for i in range(3)),
    )
    checks["bbox_within_tol"] = bbox_diff <= bbox_tol
    rec["bbox_max_abs_diff"] = bbox_diff
    rec["bbox_tol"] = bbox_tol
    checks["closedness_equal"] = (om["closed_manifold"] == em["closed_manifold"])
    vol_ok = None
    vol_delta = None
    if om["closed_manifold"] and em["closed_manifold"]:
        v1, v2 = om["signed_volume"], em["signed_volume"]
        if v1 is not None and v2 is not None:
            vol_delta = abs(abs(v1) - abs(v2)) / max(abs(v1), abs(v2), 1e-30)
            vol_ok = vol_delta <= VOLUME_REL_TOL
    checks["volume_within_tol"] = vol_ok
    rec["volume_rel_delta"] = vol_delta
    reasons = []
    if not checks["triangles_equal"]:
        reasons.append(f"triangles {om['triangles']} != {em['triangles']}")
    if not checks["bbox_within_tol"]:
        reasons.append(f"bbox diff {bbox_diff:.3g} > tol {bbox_tol:.3g}")
    if not checks["closedness_equal"]:
        reasons.append(f"closedness {om['closed_manifold']} != {em['closed_manifold']}")
    if vol_ok is False:
        reasons.append(f"volume delta {vol_delta:.3g} > {VOLUME_REL_TOL}")
    rec["reasons"] = reasons
    rec["ok"] = not reasons
    return rec


def run_pairs(pairs, status_if_empty=None):
    results = [compare_pair(p["original"], p["exported"], p.get("label"))
               for p in pairs]
    passed = sum(1 for r in results if r["ok"])
    out = {
        "schema": "fettle.verify.roundtrip/1",
        "status": "ok" if results else (status_if_empty or "nothing_to_check"),
        "pairs_total": len(results),
        "pairs_passed": passed,
        "pairs_failed": len(results) - passed,
        "tolerances": {"triangles": "exact", "bbox_rel": BBOX_REL_TOL,
                       "volume_rel": VOLUME_REL_TOL},
        "pairs": results,
    }
    if not results and status_if_empty:
        out["message"] = status_if_empty
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description="Phase 1 independent round-trip harness")
    ap.add_argument("original", nargs="?")
    ap.add_argument("exported", nargs="?")
    ap.add_argument("--pairs", help="pairs manifest JSON")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)

    pairs = None
    if args.pairs:
        pp = Path(args.pairs)
        if not pp.is_file():
            out = run_pairs([], status_if_empty=f"Nothing to check yet: pairs manifest not found: {pp}")
        else:
            try:
                doc = json.loads(pp.read_text())
                pairs = doc.get("pairs") if isinstance(doc, dict) else doc
                if not isinstance(pairs, list):
                    pairs = []
            except Exception as exc:
                out = run_pairs([], status_if_empty=f"pairs manifest unreadable: {exc}")
                pairs = None
            if pairs is not None:
                out = run_pairs(pairs)
    elif args.original and args.exported:
        out = run_pairs([{"original": args.original, "exported": args.exported}])
    elif args.original or args.exported:
        ap.error("provide both ORIGINAL and EXPORTED, or --pairs MANIFEST")
        return 2
    else:
        manifest = next((p for p in DEFAULT_MANIFESTS if p.is_file()), None)
        if manifest is None:
            out = run_pairs([], status_if_empty=(
                "Nothing to check yet: no round-trip pairs manifest found "
                "(expected corpus/phase1/roundtrip_pairs.json; pass --pairs)"))
        else:
            doc = json.loads(manifest.read_text())
            pair_list = doc.get("pairs") if isinstance(doc, dict) else doc
            out = run_pairs(pair_list)

    if out.get("message"):
        if args.json:
            print(json.dumps(out, indent=2, sort_keys=True))
        else:
            print(out["message"])
        return 0
    if args.json:
        print(json.dumps(out, indent=2, sort_keys=True))
    else:
        for r in out["pairs"]:
            status = "PASS" if r["ok"] else "FAIL"
            print(f"{status} {r['label']} ({r['original_format']} -> {r['exported_format']})"
                  + ("" if r["ok"] else ": " + "; ".join(r.get("reasons", []) or r["errors"])))
        print(f"ROUNDTRIP: {out['pairs_passed']}/{out['pairs_total']} pairs passed")
    return 0 if out["pairs_failed"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
