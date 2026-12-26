#!/usr/bin/env python3
"""Phase 3.8-fix 2 (phase3-fix9) — corpus boolean sample sweep.

Deterministic sample: `corpus/real/manifest.json` models with num_faces <= 4000,
sorted by path, evenly spaced to 20 files (indices round(i*(n-1)/19), i=0..19).
Each file: import -> add Box (20% of the bbox's smallest extent, min 0.5 mm,
centred on the bbox centre) -> boolean subtract [stem, "Box 1"] -> export, run
with --fettle-bin as a `fettle run` script. Records exit/wall/boolean status/
error text and an independent check_mesh.py verdict for written outputs.

Usage:
  python3 tools/verify/phase3_fix9_corpus_boolean.py --fettle-bin FILE \
      --label baseline --out tools/verify/results/phase3-fix9/baseline/corpus_boolean.json \
      --outputs-dir <scratch>/corpus_boolean/baseline
"""
import argparse
import hashlib
import json
import struct
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECK_MESH = ROOT / "tools" / "verify" / "check_mesh.py"
STRICT_ZERO = [
    "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
    "degenerate_triangles", "non_finite_triangles", "orientation_inconsistent_edges",
    "duplicate_faces", "inverted_shells", "loose_vertices",
]


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(chunk), b""):
            h.update(b)
    return h.hexdigest()


def sample_rule(models, limit=20, max_faces=4000):
    pool = sorted([m for m in models if m["num_faces"] <= max_faces], key=lambda m: m["path"])
    if not pool:
        return pool
    n = len(pool)
    if n <= limit:
        return pool
    idx = sorted({round(i * (n - 1) / (limit - 1)) for i in range(limit)})
    return [pool[i] for i in idx]


def stl_bbox(path):
    data = path.read_bytes()
    if len(data) >= 84:
        n = struct.unpack_from("<I", data, 80)[0]
        if 84 + n * 50 == len(data):
            lo = [float("inf")] * 3
            hi = [float("-inf")] * 3
            off = 84
            for _ in range(n):
                vals = struct.unpack_from("<12f", data, off)
                for k in range(3):
                    for j in range(3):
                        v = vals[3 + 3 * k + j]
                        if v < lo[j]:
                            lo[j] = v
                        if v > hi[j]:
                            hi[j] = v
                off += 50
            if all(lo[j] <= hi[j] for j in range(3)):
                return lo, hi
    # ASCII STL fallback: scan `vertex x y z` lines.
    try:
        txt = data.decode("ascii", errors="ignore")
    except Exception:
        return None
    lo = [float("inf")] * 3
    hi = [float("-inf")] * 3
    found = False
    for line in txt.splitlines():
        s = line.strip()
        if s.startswith("vertex "):
            parts = s.split()
            if len(parts) >= 4:
                try:
                    vals = [float(parts[1]), float(parts[2]), float(parts[3])]
                except ValueError:
                    continue
                found = True
                for j in range(3):
                    if vals[j] < lo[j]:
                        lo[j] = vals[j]
                    if vals[j] > hi[j]:
                        hi[j] = vals[j]
    if found and all(lo[j] <= hi[j] for j in range(3)):
        return lo, hi
    return None


def check_mesh_summary(stl):
    r = subprocess.run(["python3", str(CHECK_MESH), str(stl), "--json"],
                       capture_output=True, text=True, timeout=120)
    try:
        cm = json.loads(r.stdout)
    except Exception:
        return None
    strict = bool(
        cm.get("watertight") is True and (cm.get("triangles") or 0) > 0
        and isinstance(cm.get("signed_volume"), (int, float)) and cm["signed_volume"] > 0
        and all(cm.get(k) == 0 for k in STRICT_ZERO))
    return {"strict": strict, "triangles": cm.get("triangles"),
            "watertight": cm.get("watertight"), "signed_volume": cm.get("signed_volume"),
            "inverted_shells": cm.get("inverted_shells"),
            "cavity_shells": cm.get("cavity_shells"),
            "connected_components": cm.get("connected_components")}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--label", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--outputs-dir", required=True)
    ap.add_argument("--limit", type=int, default=20)
    ap.add_argument("--timeout", type=int, default=60)
    args = ap.parse_args()
    fettle = Path(args.fettle_bin).resolve()
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.parent.mkdir(parents=True, exist_ok=True)
    work = Path(args.outputs_dir)
    work.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((ROOT / "corpus" / "real" / "manifest.json").read_text())
    chosen = sample_rule(manifest["models"], args.limit)
    summary = {
        "schema": "fettle.verify.phase3_fix9_corpus_boolean/1",
        "label": args.label,
        "fettle_bin": str(fettle),
        "fettle_sha256": sha256_file(fettle) if fettle.is_file() else None,
        "rule": "corpus/real manifest num_faces<=4000, sorted by path, evenly spaced round(i*(n-1)/(limit-1)), limit=20",
        "pool_size": sum(1 for m in manifest["models"] if m["num_faces"] <= 4000),
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "results": [],
    }
    for m in chosen:
        src = ROOT / "corpus" / m["path"]
        stem = src.stem
        name = m["path"]
        rec = {"name": name, "num_faces": m["num_faces"]}
        bb = stl_bbox(src)
        if bb is None:
            rec.update({"error": "could not parse bbox"})
            summary["results"].append(rec)
            continue
        lo, hi = bb
        ext = [hi[k] - lo[k] for k in range(3)]
        s = max(0.5, round(0.2 * min(ext), 3))
        c = [round((lo[k] + hi[k]) / 2.0, 3) for k in range(3)]
        out_stl = work / f"{stem}_{args.label}_out.stl"
        if out_stl.exists():
            out_stl.unlink()
        rep = work / f"{stem}_{args.label}.report.json"
        if rep.exists():
            rep.unlink()
        script = {
            "version": 1, "unit": "mm",
            "commands": [
                {"cmd": "import", "path": str(src)},
                {"cmd": "add", "kind": "box", "size": [s, s, s], "at": c},
                {"cmd": "boolean", "op": "subtract", "targets": [stem, "Box 1"]},
                {"cmd": "export", "path": out_stl.name},
            ],
        }
        spath = work / f"{stem}_{args.label}.script.json"
        spath.write_text(json.dumps(script, indent=1) + "\n")
        t0 = time.monotonic()
        timeout = False
        try:
            p = subprocess.run([str(fettle), "run", str(spath), "-o", str(work),
                                "--json", str(rep)], capture_output=True, text=True,
                               timeout=args.timeout, cwd=str(work))
            rc, so, se = p.returncode, p.stdout, p.stderr
        except subprocess.TimeoutExpired:
            timeout, rc, so, se = True, None, "", ""
        wall = round(time.monotonic() - t0, 3)
        report = None
        if rep.is_file():
            try:
                report = json.loads(rep.read_text())
            except Exception:
                report = None
        cmds = (report or {}).get("commands") or []
        bcmd = next((x for x in cmds if x.get("cmd") == "boolean"), None)
        err_line = next((ln.strip() for ln in se.splitlines() if ln.strip().startswith("error:")), "")
        rec.update({
            "box_size": s, "box_at": c, "exit": rc, "wall_s": wall, "timeout": timeout,
            "report_status": (report or {}).get("status"),
            "boolean_status": (bcmd or {}).get("status"),
            "boolean_result": (bcmd or {}).get("result"),
            "empty": (bcmd or {}).get("empty"),
            "error": err_line,
            "output_written": out_stl.is_file() and out_stl.stat().st_size > 0,
            "check_mesh": check_mesh_summary(out_stl) if out_stl.is_file() else None,
        })
        summary["results"].append(rec)
        print(f"{name:22s} faces={m['num_faces']:6d} exit={rc} wall={wall:6.2f}s "
              f"bool={(bcmd or {}).get('status')} empty={(bcmd or {}).get('empty')} "
              f"strict={((rec['check_mesh'] or {}).get('strict'))} {err_line[:80]}", flush=True)
    results = summary["results"]
    summary["histogram"] = {
        "exit": {}, "boolean_status": {}, "success": 0, "failed": 0, "timeouts": 0,
        "errors": 0, "strict_ok": 0,
    }
    for r in results:
        h = summary["histogram"]
        h["exit"][str(r.get("exit"))] = h["exit"].get(str(r.get("exit")), 0) + 1
        st = str(r.get("boolean_status"))
        h["boolean_status"][st] = h["boolean_status"].get(st, 0) + 1
        ok = (not r.get("timeout")) and r.get("exit") == 0 and r.get("boolean_status") == "ok"
        h["success" if ok else "failed"] += 1
        if r.get("timeout"):
            h["timeouts"] += 1
        if r.get("error"):
            h["errors"] += 1
        if (r.get("check_mesh") or {}).get("strict"):
            h["strict_ok"] += 1
    summary["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    out.write_text(json.dumps(summary, indent=1) + "\n")
    print(f"wrote {out} success={summary['histogram']['success']}/{len(results)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
