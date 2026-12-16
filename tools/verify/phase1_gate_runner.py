#!/usr/bin/env python3
"""Phase 1 gate runner (P1-B end-to-end + P1-C perf2m helper).

Runs the headless pipeline over corpus/generated/manifest.json via the
`fettle` CLI (Round 1: skeleton; completes in Round 2 once the CLI contract
is known). All verification uses independent tools: check_mesh.py,
check_3mf.py, roundtrip_p1.py. Shares no code with the Rust implementation.

Pipeline per generated defect case (310):
  fettle repair <in> -o <repaired.stl> --json <report.json>
  -> strict-check repaired STL with check_mesh.py + volume vs ground truth
  -> fettle convert <repaired.stl> -o <repaired.3mf> (or repair 3MF export);
     check_3mf --strict-opc + geometry strict/volume check
  -> deterministic anchor solid: axis-aligned cube centred at repaired AABB
     centre, side = min(10.0 mm, 0.5 * max AABB extent) (scale-safe for
     extreme_scale / wrong_unit_scale corpus cases)
  -> fettle combine merge <repaired.stl> <anchor.stl> -o <merge.stl>
     fettle combine subtract <repaired.stl> <anchor.stl> -o <subtract.stl>
     -> convert both to 3MF; strict-check all four boolean artifacts +
        volume sanity bounds
  -> report JSON consistency: (issues_remaining == 0 and status in
     clean/repaired) iff artifact strict watertight; never Repaired while
     remaining issues exist.
Pass = all checks; gate P1-B = passed/310 >= 0.90.

Subcommands:
  e2e        run the corpus end-to-end gate
  perf2m     run D7 perf protocol (1 warm-up + 5 reps, external wall-clock)
  plan       print the pipeline plan / commands (no execution)

Graceful degradation: missing CLI or manifest -> "Nothing to check yet",
writes status=nothing_to_check JSON, exit 0.
"""
from __future__ import annotations

import argparse
import json
import math
import shlex
import struct
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402
import check_3mf  # noqa: E402

REPAIR_CMD = "{cli} repair {in} -o {out} --json {json}"
CONVERT_CMD = "{cli} convert {in} -o {out}"
COMBINE_CMD = "{cli} combine {op} {a} {b} -o {out}"
PERF_REPAIR_CMD = "{cli} repair {in} -o {out}"
DEFAULT_CLI = REPO / "target/release/fettle"
DEFAULT_MANIFEST = REPO / "corpus/generated/manifest.json"
DEFAULT_DUMPER = Path("~/.hermes/profiles/application-tester/cache/scratch/verify-target/release/fettle-verify-dump")
P1B_THRESHOLD = 0.90
P1C_2M_MS = 10_000.0
P1C_1M_MS = 5_000.0
P1C_5M_MS = 30_000.0
ANCHOR_MAX_SIDE = 10.0
PERF_SIZES = [(408, "2M", P1C_2M_MS), (289, "1M", P1C_1M_MS), (645, "5M", P1C_5M_MS)]


def run_cmd(template, **kw):
    cmd = template
    for k, v in kw.items():
        cmd = cmd.replace("{" + k + "}", str(v))
    try:
        proc = subprocess.run(shlex.split(cmd), capture_output=True, text=True, timeout=180)
    except subprocess.TimeoutExpired:
        return {"cmd": cmd, "exit": None, "timeout": True, "stdout": "", "stderr": "timeout"}
    except Exception as exc:
        return {"cmd": cmd, "exit": None, "timeout": False, "stdout": "", "stderr": str(exc)}
    return {"cmd": cmd, "exit": proc.returncode, "timeout": False,
            "stdout": proc.stdout[-2000:], "stderr": proc.stderr[-1000:]}


def strict_stats_stl(path):
    st = check_mesh.check_file(path)
    return {
        "watertight": st["watertight"],
        "closed_manifold": st["closed_manifold"],
        "triangles": st["triangles"],
        "signed_volume": st["signed_volume"],
        "surface_area": st["surface_area"],
        "boundary_edges": st["boundary_edges"],
        "non_manifold_edges": st["non_manifold_edges"],
        "non_manifold_vertices": st["non_manifold_vertices"],
        "orientation_inconsistent_edges": st["orientation_inconsistent_edges"],
        "degenerate_triangles": st["degenerate_triangles"],
        "self_intersection_pairs": st["self_intersection_pairs"],
        "bbox_min": st["bbox_min"], "bbox_max": st["bbox_max"],
        "parse_errors": st["parse_errors"],
    }


def strict_stats_3mf(path):
    res, tris = check_3mf.load_geometry(path, strict_opc=True)
    if not tris:
        return {"valid_opc": res["valid"], "errors": res["errors"],
                "watertight": False, "triangles": 0, "signed_volume": None,
                "strict_watertight": False}
    st = check_mesh.analyze_triangles(tris, self_intersect=True)
    return {
        "valid_opc": res["valid"],
        "errors": res["errors"],
        "watertight": st["watertight"],
        "closed_manifold": st["closed_manifold"],
        "triangles": st["triangles"],
        "signed_volume": st["signed_volume"],
        "bbox_min": st["bbox_min"], "bbox_max": st["bbox_max"],
        "strict_watertight": bool(res["valid"] and st["watertight"]),
    }


def write_anchor_cube(path, center, side):
    """Binary STL axis-aligned cube centred at center with given side."""
    cx, cy, cz = center
    h = side / 2.0
    v = [(cx - h, cy - h, cz - h), (cx + h, cy - h, cz - h),
         (cx + h, cy + h, cz - h), (cx - h, cy + h, cz - h),
         (cx - h, cy - h, cz + h), (cx + h, cy - h, cz + h),
         (cx + h, cy + h, cz + h), (cx - h, cy + h, cz + h)]
    tris = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7),
            (0, 1, 5), (0, 5, 4), (3, 7, 6), (3, 6, 2),
            (0, 4, 7), (0, 7, 3), (1, 2, 6), (1, 6, 5)]
    out = bytearray(b"Fettle Phase1 verification anchor cube".ljust(80, b"\0"))
    out += struct.pack("<I", len(tris))
    for a, b, c in tris:
        out += struct.pack("<12fH", 0.0, 0.0, 1.0, *v[a], *v[b], *v[c], 0)
    Path(path).write_bytes(bytes(out))


def pipeline_plan(manifest_path, cli):
    return {
        "schema": "fettle.verify.phase1_plan/1",
        "manifest": str(manifest_path),
        "cli": str(cli),
        "commands": {
            "repair": REPAIR_CMD,
            "convert": CONVERT_CMD,
            "combine": COMBINE_CMD,
        },
        "anchor_solid": {
            "shape": "axis-aligned cube",
            "center": "repaired model AABB centre",
            "side_mm": "min(10.0, 0.5 * max(bbox_extent))",
            "subtract_order": "model - anchor",
        },
        "checks_per_case": [
            "repair STL strict watertight (D5) + volume error <=1% vs ground truth",
            "repair 3MF strict-OPC + geometry strict watertight + volume error <=1%",
            "merge STL & 3MF strict watertight, positive volume, sanity bounds",
            "subtract STL & 3MF strict watertight, positive volume, sanity bounds",
            "report JSON (issues_remaining/status) consistent with artifact",
        ],
        "threshold": P1B_THRESHOLD,
        "denominator": 310,
    }


def cmd_e2e(args):
    cli = Path(args.cli)
    manifest_path = Path(args.manifest)
    if not cli.is_file() or not manifest_path.is_file():
        missing = []
        if not cli.is_file():
            missing.append(f"CLI not found at {cli}")
        if not manifest_path.is_file():
            missing.append(f"manifest not found at {manifest_path}")
        out = {
            "schema": "fettle.verify.phase1_e2e/1",
            "status": "nothing_to_check",
            "message": "Nothing to check yet: " + "; ".join(missing),
            "plan": pipeline_plan(manifest_path, cli),
        }
        _write_out(args.out, out)
        print(out["message"])
        return 0

    manifest = json.loads(manifest_path.read_text())
    cases = [c for c in manifest.get("cases", []) if not c.get("is_control")]
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    if args.limit:
        cases = cases[:args.limit]

    results = []
    passed = 0
    for c in cases:
        cid = c["id"]
        cdir = outdir / cid
        cdir.mkdir(parents=True, exist_ok=True)
        inp = manifest_path.parent / c["path"]
        rep_stl = cdir / "repaired.stl"
        rep_3mf = cdir / "repaired.3mf"
        rep_json = cdir / "report.json"
        anchor = cdir / "anchor.stl"
        merge_stl, sub_stl = cdir / "merge.stl", cdir / "subtract.stl"
        merge_3mf, sub_3mf = cdir / "merge.3mf", cdir / "subtract.3mf"
        rec = {"id": cid, "class": (c.get("classes") or ["control"])[0],
               "checks": {}, "errors": []}
        errs = rec["errors"]
        checks = rec["checks"]

        r = run_cmd(args.repair_cmd, cli=cli, inp=inp, **{"in": inp},
                    out=rep_stl, json=rep_json)
        rec["repair_exit"] = r["exit"]
        if r["timeout"] or r["exit"] not in (0, 1):
            errs.append(f"repair failed/timeout: exit={r['exit']} stderr={r['stderr'][-200:]}")
        report = None
        if rep_json.is_file():
            try:
                report = json.loads(rep_json.read_text())
            except Exception as exc:
                errs.append(f"report JSON unreadable: {exc}")
        else:
            errs.append("report JSON missing")

        # strict repair artifacts
        st_stl = strict_stats_stl(rep_stl) if rep_stl.is_file() else None
        checks["repair_stl_strict"] = bool(st_stl and st_stl["watertight"])
        gt = c.get("ground_truth_volume")
        vol_ok = None
        if st_stl and st_stl["signed_volume"] is not None and gt and gt > 1e-9:
            vol_ok = abs(st_stl["signed_volume"] - gt) / gt <= 0.01
        checks["repair_stl_volume_ok"] = vol_ok
        rec["repair_stl"] = st_stl

        if rep_stl.is_file() and not rep_3mf.is_file():
            run_cmd(args.convert_cmd, cli=cli, **{"in": rep_stl}, out=rep_3mf)
        st_3mf = strict_stats_3mf(rep_3mf) if rep_3mf.is_file() else None
        checks["repair_3mf_strict"] = bool(st_3mf and st_3mf.get("strict_watertight"))
        checks["repair_3mf_tris_match"] = bool(
            st_3mf and st_stl and st_3mf.get("triangles") == st_stl.get("triangles"))
        vol3_ok = None
        if st_3mf and st_3mf.get("signed_volume") is not None and gt and gt > 1e-9:
            vol3_ok = abs(st_3mf["signed_volume"] - gt) / gt <= 0.01
        checks["repair_3mf_volume_ok"] = vol3_ok
        rec["repair_3mf"] = st_3mf

        # anchor + booleans
        anchor_vol = None
        if st_stl and st_stl["bbox_min"] and st_stl["bbox_max"]:
            ext = [st_stl["bbox_max"][i] - st_stl["bbox_min"][i] for i in range(3)]
            max_ext = max(ext)
            if max_ext > 0:
                side = min(ANCHOR_MAX_SIDE, 0.5 * max_ext)
                center = [(st_stl["bbox_min"][i] + st_stl["bbox_max"][i]) / 2.0
                          for i in range(3)]
                write_anchor_cube(anchor, center, side)
                anchor_vol = side ** 3
                rec["anchor"] = {"center": center, "side_mm": side,
                                 "volume_mm3": anchor_vol}
        if anchor_vol:
            op_results = {}
            for op, st_out, mf_out in (("merge", merge_stl, merge_3mf),
                                       ("subtract", sub_stl, sub_3mf)):
                ro = run_cmd(args.combine_cmd, cli=cli, op=op,
                             a=rep_stl, b=anchor, out=st_out)
                oks = {}
                if ro["timeout"] or ro["exit"] != 0 or not st_out.is_file():
                    errs.append(f"combine {op} failed: exit={ro['exit']}")
                    checks[f"{op}_stl_strict"] = False
                    op_results[op] = {"exit": ro["exit"]}
                    continue
                s = strict_stats_stl(st_out)
                vol = s["signed_volume"]
                tol = 1e-4 * max(vol or 0.0, anchor_vol or 0.0, st_stl["signed_volume"] or 0.0, 1.0)
                oks["stl_strict"] = s["watertight"]
                if op == "merge":
                    oks["volume_sanity"] = bool(
                        vol is not None and 0 < vol
                        and max(st_stl["signed_volume"] or 0.0, anchor_vol) - tol <= vol
                        and vol <= (st_stl["signed_volume"] + anchor_vol) + tol)
                else:
                    vrep = st_stl["signed_volume"] or 0.0
                    oks["volume_sanity"] = bool(
                        vol is not None and 0 < vol
                        and max(0.0, vrep - anchor_vol) - tol <= vol
                        and vol <= vrep + tol)
                if not mf_out.is_file():
                    run_cmd(args.convert_cmd, cli=cli, **{"in": st_out}, out=mf_out)
                s3 = strict_stats_3mf(mf_out) if mf_out.is_file() else None
                oks["3mf_strict"] = bool(s3 and s3.get("strict_watertight"))
                oks["3mf_tris_match"] = bool(s3 and s3.get("triangles") == s["triangles"])
                checks[f"{op}_stl_strict"] = oks["stl_strict"]
                checks[f"{op}_volume_sanity"] = oks["volume_sanity"]
                checks[f"{op}_3mf_strict"] = oks["3mf_strict"]
                checks[f"{op}_3mf_tris_match"] = oks["3mf_tris_match"]
                op_results[op] = {"stl": s, "3mf": s3, "checks": oks}
            rec["booleans"] = op_results

        # report consistency vs artifact
        consist = None
        if report is not None and st_stl is not None:
            status = (report.get("result") or {}).get("status")
            remaining = (report.get("result") or {}).get("issues_remaining")
            strict_ok = st_stl["watertight"]
            if status in ("clean", "repaired", "flagged"):
                consist = (remaining == 0 and strict_ok)
            elif status in ("could_not_repair", "partially_repaired"):
                consist = (remaining is not None and remaining > 0 and not strict_ok)
            else:
                consist = False
            rec["report_status"] = status
            rec["report_issues_remaining"] = remaining
        checks["report_consistent"] = consist

        core_checks = ["repair_stl_strict", "repair_stl_volume_ok",
                       "repair_3mf_strict", "repair_3mf_tris_match",
                       "repair_3mf_volume_ok", "merge_stl_strict",
                       "merge_volume_sanity", "merge_3mf_strict",
                       "merge_3mf_tris_match", "subtract_stl_strict",
                       "subtract_volume_sanity", "subtract_3mf_strict",
                       "subtract_3mf_tris_match", "report_consistent"]
        missing_checks = [k for k in core_checks if checks.get(k) is not True]
        if missing_checks:
            errs.append("failed checks: " + ", ".join(missing_checks))
        rec["pass"] = bool(not missing_checks and not errs)
        if rec["pass"]:
            passed += 1
        results.append(rec)

    total = len(results)
    rate = (passed / total) if total else None
    summary = {
        "schema": "fettle.verify.phase1_e2e/1",
        "status": "ok",
        "case_count": total,
        "passed": passed,
        "failed": total - passed,
        "pass_rate": rate,
        "threshold": P1B_THRESHOLD,
        "gate_pass": bool(rate is not None and rate >= P1B_THRESHOLD and total >= 310),
        "denominator_ok": total >= 310,
        "pipeline": pipeline_plan(manifest_path, cli),
        "cases": results,
    }
    _write_out(args.out, summary)
    print(f"P1-B E2E: {passed}/{total} ({100*rate:.1f}%) gate_pass={summary['gate_pass']}")
    return 0 if summary["gate_pass"] else 1


def generate_grid_stl(n, path):
    """Write a 10 mm grid-cube binary STL with 12*n*n triangles (fallback)."""
    path = Path(path)
    out = bytearray(b"Fettle Phase1 grid cube".ljust(80, b"\0"))
    out += struct.pack("<I", 12 * n * n)

    def emit(tri):
        out.extend(struct.pack("<12fH", 0, 0, 1, *tri[0], *tri[1], *tri[2], 0))

    step = 10.0 / n
    # six faces, grid quads split into triangles, outward winding
    for axis in range(3):
        u_axis, v_axis = (axis + 1) % 3, (axis + 2) % 3
        for sign in (0.0, 10.0):
            for i in range(n):
                for j in range(n):
                    corners = []
                    for du, dv in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        p = [0.0, 0.0, 0.0]
                        p[axis] = sign
                        p[u_axis] = (i + du) * step
                        p[v_axis] = (j + dv) * step
                        corners.append(tuple(p))
                    a, b, c, d = corners
                    if sign > 5.0:  # high face: u x v points along +axis (outward)
                        emit((a, b, c)); emit((a, c, d))
                    else:           # low face: reverse winding for -axis outward
                        emit((a, c, b)); emit((a, d, c))
    path.write_bytes(bytes(out))
    return 12 * n * n


def cmd_perf2m(args):
    cli = Path(args.cli)
    out = {"schema": "fettle.verify.phase1_perf/1", "protocol": {
        "external_wall_clock": True, "jobs": 1, "warm_up_runs": 1,
        "reps": args.reps, "command": args.repair_cmd,
        "thresholds_ms": {"2M": P1C_2M_MS, "1M": P1C_1M_MS, "5M": P1C_5M_MS},
    }, "cli": str(cli)}
    if not cli.is_file():
        out.update({"status": "nothing_to_check",
                    "message": f"Nothing to check yet: fettle CLI not found at {cli}"})
        _write_out(args.out, out)
        print(out["message"])
        return 0
    dumper = Path(args.dumper) if args.dumper else DEFAULT_DUMPER
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    sizes = PERF_SIZES if not args.only_2m else [PERF_SIZES[0]]
    results = []
    for n, label, threshold in sizes:
        inp = outdir / f"grid_N{n}.stl"
        o = outdir / f"grid_N{n}_repaired.stl"
        if not inp.is_file():
            if dumper.is_file():
                r = subprocess.run([str(dumper), "gen-grid", str(n), str(inp)],
                                   capture_output=True, text=True, timeout=180)
                if r.returncode != 0:
                    results.append({"label": label, "error": f"gen-grid failed: {r.stderr[-200:]}"})
                    continue
            else:
                tris = generate_grid_stl(n, inp)
        hdr = inp.read_bytes()[:84] if inp.is_file() else b""
        tris = struct.unpack_from("<I", hdr, 80)[0] if len(hdr) >= 84 else None
        times = []
        warm = None
        ok_all = True
        for rep in range(args.reps + 1):
            if o.exists():
                o.unlink()
            t0 = time.monotonic()
            r = run_cmd(args.repair_cmd, cli=cli, **{"in": inp}, out=o)
            dt = (time.monotonic() - t0) * 1000.0
            if rep == 0:
                warm = dt
            else:
                times.append(round(dt, 2))
            if r["timeout"] or r["exit"] not in (0, 1):
                ok_all = False
        times_sorted = sorted(times)
        med = times_sorted[len(times_sorted) // 2] if times_sorted else None
        results.append({
            "label": label, "n": n, "triangles": tris,
            "warmup_ms": round(warm, 2) if warm else None,
            "times_ms": times, "median_ms": med,
            "min_ms": min(times) if times else None,
            "max_ms": max(times) if times else None,
            "threshold_ms": threshold,
            "gate_pass": bool(med is not None and med <= threshold and ok_all),
            "output_written": o.is_file(),
        })
        print(f"[perf2m] {label}: tris={tris} median={med} ms threshold={threshold} "
              f"pass={results[-1]['gate_pass']}")
    out["status"] = "ok"
    out["results"] = results
    out["gate_pass"] = bool(results and all(r.get("gate_pass") for r in results))
    _write_out(args.out, out)
    return 0 if out["gate_pass"] else 1


def _write_out(path, obj):
    p = Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")


def main(argv=None):
    ap = argparse.ArgumentParser(description="Phase 1 gate runner (P1-B + perf2m)")
    sub = ap.add_subparsers(dest="cmd", required=True)

    e = sub.add_parser("e2e")
    e.add_argument("--cli", default=str(DEFAULT_CLI))
    e.add_argument("--manifest", default=str(DEFAULT_MANIFEST))
    e.add_argument("--outdir", default=str(
        Path("~/.hermes/profiles/application-tester/cache/scratch/phase1_e2e")))
    e.add_argument("--out", default=str(HERE / "results/phase1-round2/e2e_gate.json"))
    e.add_argument("--repair-cmd", default=REPAIR_CMD)
    e.add_argument("--convert-cmd", default=CONVERT_CMD)
    e.add_argument("--combine-cmd", default=COMBINE_CMD)
    e.add_argument("--limit", type=int, default=0)

    p = sub.add_parser("perf2m")
    p.add_argument("--cli", default=str(DEFAULT_CLI))
    p.add_argument("--dumper", default=str(DEFAULT_DUMPER))
    p.add_argument("--outdir", default=str(
        Path("~/.hermes/profiles/application-tester/cache/scratch/phase1_perf")))
    p.add_argument("--out", default=str(HERE / "results/phase1-round2/perf_timing.json"))
    p.add_argument("--repair-cmd", default=PERF_REPAIR_CMD)
    p.add_argument("--reps", type=int, default=5)
    p.add_argument("--only-2m", action="store_true")

    pl = sub.add_parser("plan")
    pl.add_argument("--cli", default=str(DEFAULT_CLI))
    pl.add_argument("--manifest", default=str(DEFAULT_MANIFEST))

    args = ap.parse_args(argv)
    if args.cmd == "e2e":
        return cmd_e2e(args)
    if args.cmd == "perf2m":
        return cmd_perf2m(args)
    if args.cmd == "plan":
        print(json.dumps(pipeline_plan(Path(args.manifest), Path(args.cli)), indent=2))
        return 0
    return 2


if __name__ == "__main__":
    sys.exit(main())
