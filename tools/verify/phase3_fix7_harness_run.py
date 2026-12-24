#!/usr/bin/env python3
"""Phase 3.8 (phase3-fix7) — run the full fettle-ui-harness case suite.

Runs every case reported by `fettle-ui-harness list` (the 66 existing cases +
ui_fix13_cancel_repair), each with its own --out-dir under scratch and its
report JSON under <out>/cases/. Aggregates pass/fail + check counts into
<out>/summary.json and exits non-zero if any case fails.

Render cases (render_baseline, render_correctness_regression) need a display:
run with DISPLAY=:20 and the agent Xauthority (source
~/.hermes/cache/scratch/fettle-deep-repair/desk.sh) when available.

Usage:
  python3 tools/verify/phase3_fix7_harness_run.py --out tools/verify/results/phase3-fix7/round2/harness
  ... --only ui_fix13_cancel_repair
"""
import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HARNESS = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
OUT_SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-p38-harness"
LONG_CASES = {"ui_fix13_cancel_repair": 1500, "owlbear_simplify_async": 600,
              "async_simplify": 300, "stress": 600, "memory": 600, "perf_ui": 600,
              "render_baseline": 600, "render_correctness_regression": 600,
              "owlbear_drag_smoke": 600, "large_mesh_drag_perf": 600}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--harness-bin", default=str(HARNESS))
    ap.add_argument("--fettle-bin", default=str(ROOT / "target" / "release" / "fettle"))
    ap.add_argument("--app-bin", default=str(ROOT / "target" / "release" / "fettle-app"))
    ap.add_argument("--timeout", type=int, default=300)
    args = ap.parse_args()
    hb = Path(args.harness_bin)
    if not hb.is_file():
        print("FAIL harness binary missing:", hb)
        return 2
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    (out / "cases").mkdir(parents=True, exist_ok=True)
    OUT_SCRATCH.mkdir(parents=True, exist_ok=True)
    cases = subprocess.run([str(hb), "list"], capture_output=True, text=True, check=True).stdout.split()
    want = [c for c in cases if (not args.only or c in args.only) and c not in args.skip]
    summary = {"schema": "fettle.verify.phase3_fix7_harness/1", "harness": str(hb),
               "cases_total_in_binary": len(cases), "cases": [], "started": time.strftime("%Y-%m-%dT%H:%M:%S%z")}
    all_ok = True
    total_checks = passed_checks = 0
    for c in want:
        rep = out / "cases" / f"{c}.json"
        so = out / "cases" / f"{c}.stdout"
        if rep.exists():
            rep.unlink()
        to = LONG_CASES.get(c, args.timeout)
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(hb), c, "--out-dir", str(OUT_SCRATCH / c),
                                "--fettle-bin", args.fettle_bin, "--app-bin", args.app_bin,
                                "--report", str(rep)], cwd=str(ROOT), capture_output=True,
                               text=True, timeout=to)
            rc, tail = p.returncode, (p.stdout + p.stderr)[-4000:]
            timed_out = False
        except subprocess.TimeoutExpired as e:
            rc, tail, timed_out = None, f"TIMEOUT after {to}s", True
        so.write_text(tail)
        wall = round(time.monotonic() - t0, 2)
        rj = None
        if rep.is_file():
            try:
                rj = json.loads(rep.read_text())
            except Exception:
                rj = None
        checks = (rj or {}).get("checks", [])
        ok_n = sum(1 for x in checks if x.get("ok"))
        failed = [x.get("name") for x in checks if not x.get("ok")]
        passed = bool(rj and rj.get("passed") and rc == 0 and not timed_out)
        total_checks += len(checks)
        passed_checks += ok_n
        all_ok &= passed
        rec = {"case": c, "passed": passed, "exit": rc, "timed_out": timed_out,
               "checks_ok": ok_n, "checks_total": len(checks), "failed_checks": failed,
               "elapsed_ms": (rj or {}).get("elapsed_ms"), "wall_s": wall,
               "report": str(rep)}
        summary["cases"].append(rec)
        print(f"{'PASS' if passed else 'FAIL'} {c} {ok_n}/{len(checks)} ({wall}s)"
              + (f" failed={failed}" if failed else ""), flush=True)
        summary["cases_passed"] = sum(1 for x in summary["cases"] if x["passed"])
        summary["cases_failed"] = sum(1 for x in summary["cases"] if not x["passed"])
        summary["checks_passed"] = passed_checks
        summary["checks_total"] = total_checks
        summary["passed"] = all_ok
        (out / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
    print(f"HARNESS {'PASS' if all_ok else 'FAIL'} cases {summary.get('cases_passed', 0)}/{len(want)} "
          f"checks {passed_checks}/{total_checks} -> {out / 'summary.json'}")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
