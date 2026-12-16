#!/usr/bin/env python3
"""Round 2 adversarial-input suite for the engineer's repair pipeline.

Runs the public repair entry point (via tools/verify/repairedump) on hostile
inputs and records: exit code, panic text, report verdict/warnings, and an
independent check_mesh result when an output file is produced. Expectations:
no panic/hang; honest clean error OR graceful repair; never a silent success
on invalid/non-finite input.
"""
from __future__ import annotations

import json
import math
import struct
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402

FIX = HERE / "fixtures/out"
SCRATCH = Path("~/.hermes/profiles/application-tester/cache/scratch/r2_adversarial")


def write_bin(path, tris, normal_override=None):
    out = bytearray(b"Fettle adversarial fixture".ljust(80, b"\0"))
    out += struct.pack("<I", len(tris))
    for t in tris:
        if normal_override is not None:
            n = normal_override
        else:
            a, b, c = t
            u = (b[0]-a[0], b[1]-a[1], b[2]-a[2])
            v = (c[0]-a[0], c[1]-a[1], c[2]-a[2])
            n = (u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0])
            l = math.sqrt(sum(x*x for x in n)) or 1.0
            n = tuple(x/l for x in n)
        out += struct.pack("<12fH", *n, *t[0], *t[1], *t[2], 0)
    path.write_bytes(bytes(out))


CUBE = [
    ((0,2,1)), ((0,3,2)), ((4,5,6)), ((4,6,7)),
    ((0,1,5)), ((0,5,4)), ((3,7,6)), ((3,6,2)),
    ((0,4,7)), ((0,7,3)), ((1,2,6)), ((1,6,5)),
]
CV = [(0.,0.,0.),(1.,0.,0.),(1.,1.,0.),(0.,1.,0.),
      (0.,0.,1.),(1.,0.,1.),(1.,1.,1.),(0.,1.,1.)]
CT = [tuple(CV[i] for i in tri) for tri in CUBE]


def main():
    SCRATCH.mkdir(parents=True, exist_ok=True)
    cases = {
        "empty": FIX / "empty.stl",
        "truncated_binary": FIX / "truncated_bin.stl",
        "ascii_nan_inf": FIX / "ascii_nan_inf.stl",
        "degenerate_zero_area": FIX / "cube_degenerate.stl",
        "huge_1e9": FIX / "cube_huge_1e9.stl",
        "tiny_1e-6": FIX / "cube_tiny_1e-6.stl",
    }
    # malformed ASCII: bad vertex / unterminated facet
    p = SCRATCH / "malformed_ascii.stl"
    p.write_text("solid bad\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 zero 0\nvertex 0 1 0\nendfacet\n")
    cases["malformed_ascii"] = p
    # binary with trailing bytes
    src = (FIX / "cube_clean_bin.stl").read_bytes()
    p = SCRATCH / "trailing_bytes_bin.stl"
    p.write_bytes(src + b"JUNK!")
    cases["trailing_bytes_binary"] = p
    # non-finite stored facet normals, finite vertices
    p = SCRATCH / "nan_normals_finite_verts.stl"
    write_bin(p, CT, normal_override=(float("nan"), float("nan"), float("nan")))
    cases["nonfinite_normals_finite_verts"] = p
    # zero-triangle binary STL (valid header, count=0)
    p = SCRATCH / "zero_triangles.stl"
    p.write_bytes(b"empty".ljust(80, b"\0") + struct.pack("<I", 0))
    cases["zero_triangles_binary"] = p
    # random garbage
    p = SCRATCH / "garbage.stl"
    p.write_bytes(bytes(range(256)) * 3)
    cases["garbage_bytes"] = p
    # OBJ quads + negative indices + v/vt/vn
    p = SCRATCH / "obj_quads_negative_vtvn.obj"
    lines = ["o cube"]
    for i, v in enumerate(CV, 1):
        lines.append(f"v {v[0]:g} {v[1]:g} {v[2]:g}")
    lines.append("vt 0 0")
    lines.append("vn 0 0 1")
    for quad in [(1,4,3,2),(5,6,7,8),(1,2,6,5),(4,8,7,3),(1,5,8,4),(2,3,7,6)]:
        lines.append("f " + " ".join(f"{i}/1/1" for i in quad))
    # negative-index triangle on a fresh face orientation (append another face? keep cube)
    p.write_text("\n".join(lines) + "\n")
    cases["obj_quads_vtvn"] = p
    p2 = SCRATCH / "obj_negative_indices.obj"
    p2.write_text("v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\n"
                  "f -4 -2 -3\nf -4 -3 -1\nf -4 -1 -2\nf -3 -2 -1\n")
    cases["obj_negative_indices"] = p2
    # wrong unit scale (from corpus)
    cases["wrong_unit_scale"] = (HERE.parents[1] / "corpus/generated/cases/wrong_unit_scale_001.stl")

    args_dumper = None
    if len(sys.argv) > 1:
        args_dumper = sys.argv[1]
    else:
        args_dumper = "~/.hermes/profiles/application-tester/cache/scratch/verify-target/release/fettle-verify-dump"
    dumper = str(args_dumper)
    outdir = SCRATCH / "outputs"
    outdir.mkdir(exist_ok=True)

    results = []
    failures = []
    for name, path in cases.items():
        out_path = outdir / f"{name}.stl"
        if out_path.exists():
            out_path.unlink()
        try:
            proc = subprocess.run([dumper, "repair", str(path), str(out_path)],
                                  capture_output=True, text=True, timeout=20)
            rc, stdout, stderr = proc.returncode, proc.stdout, proc.stderr
            timed_out = False
        except subprocess.TimeoutExpired:
            rc, stdout, stderr, timed_out = None, "", "TIMEOUT", True
        payload = None
        try:
            payload = json.loads(stdout.strip().splitlines()[-1]) if stdout.strip() else None
        except Exception:
            payload = None
        rec = {
            "case": name, "input": str(path), "exit_code": rc,
            "timed_out": timed_out,
            "panicked": ("panicked" in stderr.lower() or (rc is not None and rc < 0)),
            "stderr_tail": stderr[-400:],
            "error": payload.get("error") if isinstance(payload, dict) else None,
            "verdict": (payload or {}).get("report", {}).get("verdict") if isinstance(payload, dict) else None,
            "warnings": (payload or {}).get("report", {}).get("warnings") if isinstance(payload, dict) else None,
            "issues": [i.get("code") for i in (payload or {}).get("report", {}).get("issues_found", [])] if isinstance(payload, dict) else None,
            "actions": [a.get("code") for a in (payload or {}).get("report", {}).get("actions_taken", [])] if isinstance(payload, dict) else None,
            "output_written": out_path.is_file(),
        }
        if out_path.is_file():
            st = check_mesh.check_file(out_path)
            rec["output_check"] = {
                "watertight": st["watertight"], "triangles": st["triangles"],
                "non_finite_triangles": st["non_finite_triangles"],
                "boundary_edges": st["boundary_edges"],
                "non_manifold_edges": st["non_manifold_edges"],
                "diag": st["bbox_diag"], "volume": st["signed_volume"],
            }
            if name == "wrong_unit_scale":
                # must remain at original tiny scale (not silently rescaled)
                rec["volume_not_rescaled"] = (
                    st["triangles"] > 0 and st["bbox_diag"] < 1.0)
        # expectations
        bad = []
        if rec["timed_out"]:
            bad.append("timeout")
        if rec["panicked"]:
            bad.append("panic/signal")
        if name in ("empty", "truncated_binary", "malformed_ascii", "garbage_bytes"):
            # must be a clean error (exit 2, JSON error), no output claimed valid
            if rec["error"] is None:
                bad.append("expected clean parse error, got none/panic")
        if name == "zero_triangles_binary":
            # acceptable: clean error OR report verdict failed/warning, no output
            if rec["error"] is None and not (
                    rec.get("verdict") in ("failed", "partial") or rec.get("warnings")):
                bad.append("zero-triangle input silently accepted")
        if name == "trailing_bytes_binary":
            rec["notes"] = ["accepted with trailing bytes silently; testplan prefers explicit warning"]
        if name == "wrong_unit_scale":
            if not rec.get("warnings"):
                bad.append("no unit warning")
            if not rec.get("volume_not_rescaled", False):
                bad.append("silently rescaled or empty output")
        if name in ("huge_1e9", "tiny_1e-6", "degenerate_zero_area", "obj_quads_vtvn",
                    "obj_negative_indices", "nonfinite_normals_finite_verts"):
            if not rec["output_written"] or rec.get("output_check", {}).get("watertight") is not True:
                bad.append(f"repair output not watertight: {rec.get('output_check')}")
        if name == "ascii_nan_inf":
            # should be clean error OR flagged output; never silent watertight success
            if rec["error"] is None and not rec.get("warnings"):
                bad.append("NaN/Inf input neither rejected nor warned")
        rec["failures"] = bad
        if bad:
            failures.append({"case": name, "failures": bad})
        results.append(rec)

    report = {
        "schema": "fettle.verify.adversarial/1",
        "cases_total": len(results),
        "failures": failures,
        "cases": results,
    }
    out = HERE / "results/round2/adversarial.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    for r in results:
        print(f"{'FAIL' if r['failures'] else 'PASS'} {r['case']:32s} exit={r['exit_code']} "
              f"error={r['error']} verdict={r['verdict']} warnings={len(r['warnings'] or [])} "
              f"out_wt={r.get('output_check', {}).get('watertight')} {r['failures']}")
    print(f"ADVERSARIAL: {len(failures)} failing cases / {len(results)}")


if __name__ == "__main__":
    main()
