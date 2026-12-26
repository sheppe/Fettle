#!/usr/bin/env python3
"""Phase 3.8-fix 2 (phase3-fix9) — owner boolean probe runner.

Materializes the owner-report boolean probes (the 12 probes from PLAN.md plus
intersect / empty-result controls) against the scratch copies of the repaired
owner models, runs each as a `fettle run` script with --fettle-bin, and records
exit code, wall time, run-report commands, exported-STL sha256 and an
independent check_mesh.py verdict. Probe sources are generated in --out so the
run is reproducible without the coordinator scratch scripts; exported STLs go
to --outputs-dir (scratch, never committed).

Usage:
  python3 tools/verify/phase3_fix9_probes.py --fettle-bin FILE --out DIR \
      --scratch DIR --outputs-dir DIR [--only NAME ...] [--timeout 180]
"""
import argparse
import hashlib
import json
import os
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


def box(size, at):
    return {"cmd": "add", "kind": "box", "size": list(size), "at": list(at)}


def cyl(r, h, at):
    return {"cmd": "add", "kind": "cylinder", "radius": r, "height": h, "at": list(at)}


def sphere(r, at):
    return {"cmd": "add", "kind": "sphere", "radius": r, "at": list(at)}


# name -> spec.  primary: owner scratch file; add: primitive command;
# op: boolean op; expect: "success" (object + strict export) or "empty".
PROBES = {
    # --- coordinator baseline probes (12) ---
    "dragon_sub": {"primary": "dragon_repaired.stl", "add": box((30, 30, 30), (50, 100, 50)), "op": "subtract", "expect": "success"},
    "dragon_sub2": {"primary": "dragon_repaired.stl", "add": box((15, 15, 15), (40, 90, 40)), "op": "subtract", "expect": "success"},
    "dragon_cyl": {"primary": "dragon_repaired.stl", "add": cyl(5, 30, (50, 100, 20)), "op": "subtract", "expect": "success"},
    "dragon_merge": {"primary": "dragon_repaired.stl", "add": box((15, 15, 15), (40, 90, 40)), "op": "merge", "expect": "success"},
    "dragon_merge_far": {"primary": "dragon_repaired.stl", "add": box((10, 10, 10), (400, 400, 0)), "op": "merge", "expect": "success"},
    "dragon_sub_far": {"primary": "dragon_repaired.stl", "add": box((10, 10, 10), (400, 400, 0)), "op": "subtract", "expect": "success"},
    "owl_sub": {"primary": "owlbear_repaired.stl", "add": box((10, 10, 10), (-52.7, -13.8, 5)), "op": "subtract", "expect": "success"},
    "owl_sub2": {"primary": "owlbear_repaired.stl", "add": box((20, 20, 20), (-52.7, -13.8, 5)), "op": "subtract", "expect": "success"},
    "owl_sub3": {"primary": "owlbear_repaired.stl", "add": cyl(4, 20, (-52.7, -13.8, 2)), "op": "subtract", "expect": "success"},
    "owl_sub4": {"primary": "owlbear_repaired.stl", "add": box((10, 10, 10), (-52.7, -13.8, 0)), "op": "subtract", "expect": "success"},
    "owl_sub5": {"primary": "owlbear_repaired.stl", "add": sphere(4, (-52.7, -13.8, 12)), "op": "subtract", "expect": "success"},
    "owl_merge": {"primary": "owlbear_repaired.stl", "add": box((10, 10, 10), (-52.7, -13.8, 5)), "op": "merge", "expect": "success"},
    # --- controls ---
    # Subtract a box that removes everything: empty result is the honest
    # non-error line (export then reports nothing to export).
    "dragon_sub_noop": {"primary": "dragon_repaired.stl", "add": box((150, 250, 150), (50, 100, -10)), "op": "subtract", "expect": "empty"},
    # DoD #1 names intersect too (box on both owner models).
    "dragon_intersect": {"primary": "dragon_repaired.stl", "add": box((30, 30, 30), (50, 100, 50)), "op": "intersect", "expect": "success"},
    "owl_intersect": {"primary": "owlbear_repaired.stl", "add": box((10, 10, 10), (-52.7, -13.8, 5)), "op": "intersect", "expect": "success"},
}
# The names in PLAN.md's 12-probe matrix (the coordinator baseline set).
COORDINATOR_12 = [
    "dragon_sub", "dragon_sub2", "dragon_cyl", "dragon_merge", "dragon_merge_far",
    "dragon_sub_far", "owl_sub", "owl_sub2", "owl_sub3", "owl_sub4", "owl_sub5", "owl_merge",
]
PRIMITIVE_NAMES = {"box": "Box 1", "cylinder": "Cylinder 1", "sphere": "Sphere 1"}


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(chunk), b""):
            h.update(b)
    return h.hexdigest()


def build_script(name, spec, scratch, out_stl_name):
    prim_name = PRIMITIVE_NAMES[spec["add"]["kind"]]
    return {
        "version": 1,
        "unit": "mm",
        "commands": [
            {"cmd": "import", "path": str(scratch / spec["primary"])},
            spec["add"],
            {"cmd": "boolean", "op": spec["op"], "targets": [Path(spec["primary"]).stem, prim_name]},
            {"cmd": "export", "path": out_stl_name},
        ],
    }


def run_check_mesh(stl):
    r = subprocess.run(["python3", str(CHECK_MESH), str(stl), "--json"],
                       capture_output=True, text=True, timeout=420)
    try:
        return json.loads(r.stdout)
    except Exception:
        return {"error": "check_mesh output not JSON", "exit": r.returncode,
                "stderr": r.stderr[-500:]}


def check_mesh_summary(cm):
    keys = ["triangles", "watertight", "boundary_edges", "non_manifold_edges",
            "non_manifold_vertices", "orientation_inconsistent_edges", "duplicate_faces",
            "inverted_shells", "loose_vertices", "degenerate_triangles",
            "non_finite_triangles", "signed_volume", "connected_components"]
    out = {k: cm.get(k) for k in keys}
    out["strict"] = bool(
        cm.get("watertight") is True
        and cm.get("triangles", 0) > 0
        and isinstance(cm.get("signed_volume"), (int, float)) and cm["signed_volume"] > 0
        and all(cm.get(k) == 0 for k in STRICT_ZERO))
    return out


def run_probe(name, spec, fettle, scratch, out, outputs_dir, timeout):
    scripts = out / "scripts"
    reports = out / "reports"
    logs = out / "logs"
    cmdir = out / "check_mesh"
    for d in (scripts, reports, logs, cmdir, outputs_dir):
        d.mkdir(parents=True, exist_ok=True)
    out_stl = outputs_dir / f"{name}_out.stl"
    if out_stl.exists():
        out_stl.unlink()
    rep_path = reports / f"{name}.json"
    if rep_path.exists():
        rep_path.unlink()
    script = build_script(name, spec, scratch, out_stl.name)
    spath = scripts / f"{name}.json"
    spath.write_text(json.dumps(script, indent=1) + "\n")
    t0 = time.monotonic()
    timeout_hit = False
    try:
        p = subprocess.run([str(fettle), "run", str(spath), "-o", str(outputs_dir),
                            "--json", str(rep_path)],
                           capture_output=True, text=True, timeout=timeout, cwd=str(out))
        rc, so, se = p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired as e:
        timeout_hit, rc = True, None
        so = (e.stdout or b"").decode() if isinstance(e.stdout, bytes) else (e.stdout or "")
        se = (e.stderr or b"").decode() if isinstance(e.stderr, bytes) else (e.stderr or "")
    wall = round(time.monotonic() - t0, 3)
    (logs / f"{name}.out").write_text(so)
    (logs / f"{name}.err").write_text(se)
    report = None
    if rep_path.is_file():
        try:
            report = json.loads(rep_path.read_text())
        except Exception:
            report = None
    cmds = (report or {}).get("commands") or []
    boolean_cmd = next((c for c in cmds if c.get("cmd") == "boolean"), None)
    outputs = (report or {}).get("outputs") or []
    out_exists = out_stl.is_file() and out_stl.stat().st_size > 0
    cm = run_check_mesh(out_stl) if out_exists else None
    if cm is not None:
        (cmdir / f"{name}.json").write_text(json.dumps(cm, indent=1) + "\n")
    scene_objects = [
        {"name": o.get("name"), "kind": o.get("kind"), "triangles": o.get("triangles"),
         "bbox_mm": o.get("bbox_mm")}
        for o in ((report or {}).get("scene") or {}).get("objects", [])
    ]
    summary = {
        "name": name, "primary": spec["primary"], "op": spec["op"], "expect": spec["expect"],
        "script": str(spath), "report_path": str(rep_path) if rep_path.is_file() else None,
        "exit": rc, "wall_s": wall, "timeout": timeout_hit,
        "report_status": (report or {}).get("status"),
        "errors": (report or {}).get("errors"),
        "failed_command": (report or {}).get("failed_command"),
        "commands_run": (report or {}).get("commands_run"),
        "boolean": None if boolean_cmd is None else {
            "status": boolean_cmd.get("status"), "result": boolean_cmd.get("result"),
            "empty": boolean_cmd.get("empty"), "object_ids": boolean_cmd.get("object_ids"),
            "inputs": boolean_cmd.get("inputs"),
            "extra_lines": boolean_cmd.get("extra_lines"),
            "reason": boolean_cmd.get("reason"),
            "extra_keys": sorted(k for k in boolean_cmd if k not in (
                "cmd", "index", "status", "result", "empty", "object_ids", "inputs",
                "extra_lines", "reason")),
        },
        "command_results": [
            {"cmd": c.get("cmd"), "status": c.get("status"), "result": c.get("result"),
             "reason": c.get("reason"), "extra_lines": c.get("extra_lines")}
            for c in cmds
        ],
        "stdout_tail": so[-1200:], "stderr_tail": se[-800:],
        "outputs": outputs, "output_exists": out_exists,
        "output_path": str(out_stl) if out_exists else None,
        "output_bytes": out_stl.stat().st_size if out_exists else None,
        "output_sha256": sha256_file(out_stl) if out_exists else None,
        "check_mesh": check_mesh_summary(cm) if cm is not None else None,
        "scene_objects": scene_objects,
    }
    return summary


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--scratch", default="/home/sheppe/.hermes/cache/scratch/fettle-bool")
    ap.add_argument("--outputs-dir", default=None)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--timeout", type=int, default=180)
    args = ap.parse_args()
    fettle = Path(args.fettle_bin).resolve()
    out = Path(args.out)
    if not out.is_absolute():
        out = (ROOT / out).resolve()
    scratch = Path(args.scratch)
    outputs_dir = Path(args.outputs_dir) if args.outputs_dir else out.parent / "outputs" / out.name
    outputs_dir = outputs_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    names = [n for n in PROBES if not args.only or n in args.only]
    summary = {
        "schema": "fettle.verify.phase3_fix9_probes/1",
        "fettle_bin": str(fettle),
        "fettle_sha256": sha256_file(fettle) if fettle.is_file() else None,
        "scratch": str(scratch), "outputs_dir": str(outputs_dir),
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "coordinator_12": COORDINATOR_12, "probes": {},
    }
    for name in names:
        spec = PROBES[name]
        if not (scratch / spec["primary"]).is_file():
            summary["probes"][name] = {"name": name, "error": f"missing scratch input {spec['primary']}",
                                       "spec": spec}
            print(f"MISSING {name}: {spec['primary']}", flush=True)
            continue
        s = run_probe(name, spec, fettle, scratch, out, outputs_dir, args.timeout)
        summary["probes"][name] = s
        b = s.get("boolean") or {}
        print(f"{name}: exit={s['exit']} wall={s['wall_s']}s boolean={b.get('status')} "
              f"out={'yes' if s['output_exists'] else 'no'} "
              f"strict={(s.get('check_mesh') or {}).get('strict')} :: {str(b.get('result'))[:110]}",
              flush=True)
    summary["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    (out / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
    print(f"wrote {out / 'summary.json'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
