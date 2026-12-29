#!/usr/bin/env python3
"""Phase 3.8-fix 4 (phase3-fix11) DR11-T3 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix11/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  harness         full fettle-ui-harness suite (85 cases incl. ui_fix17_*):
                  dialog footer inside modal at 1280x800 and 960x600 for every
                  dialog state, tall-body wheel scroll with fixed footer, inline
                  error lines, resize relayout, first painted frame geometry
  checks          fmt, clippy, layers, license, SPDX, docs 27/27, workspace
                  tests, static audit

Negative self-test (baseline 40e4a01):
  python3 tools/verify/phase3_fix11_gate.py --out DIR \
      --fettle-bin <pin fettle> --app-bin <pin app> \
      --harness-bin <baseline-src harness> --only harness   # must FAIL on F17

Usage:
  python3 tools/verify/phase3_fix11_gate.py --out tools/verify/results/phase3-fix11/after
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
APP = ROOT / "target" / "release" / "fettle-app"
HARNESS = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
HARNESS_RUN = ROOT / "tools" / "verify" / "phase3_fix7_harness_run.py"
SCRATCH = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix11")
# 80 cases at phase3-fix10 close; phase3-fix11 added ui_fix17_* (5) -> 85.
EXPECTED_HARNESS_CASES = 87

FIX17_CASES = [
    "ui_fix17_dialog_footer_inside_modal",
    "ui_fix17_dialog_tall_body_scrolls",
    "ui_fix17_dialog_error_line_keeps_footer",
    "ui_fix17_dialog_resize_relayout",
    "ui_fix17_dialog_first_frame_geometry",
]

# Contract-critical checks per case (must be present and true).
FIX17_KEY_CHECKS = {
    "ui_fix17_dialog_footer_inside_modal": [
        "f17_inside_importstl_1280x800", "f17_inside_importstl_960x600",
        "f17_inside_export_1280x800", "f17_inside_export_960x600",
        "f17_inside_exportwarn_1280x800", "f17_inside_exportwarn_960x600",
        "f17_inside_exportempty_1280x800", "f17_inside_exportempty_960x600",
        "f17_inside_cut_960x600", "f17_inside_cutcustom_960x600",
        "f17_inside_hollow_960x600", "f17_inside_simplify_960x600",
        "f17_inside_emboss_1280x800", "f17_inside_emboss_960x600",
        "f17_inside_lithophane_960x600", "f17_inside_about_960x600",
        "f17_inside_preferences_960x600", "f17_inside_kbdshortcuts_960x600",
        "f17_inside_repairreport_960x600", "f17_inside_savechanges_960x600",
        "f17_inside_emboss_long_err_960x600", "f17_inside_lithophane_long_err_960x600",
        "f17_inside_repairreport_long_960x600",
        "f17_inside_all_1280x800", "f17_inside_all_960x600",
        "f17_modal_fits_viewport_all",
        "f17_footer_gaps_1280x800", "f17_footer_gaps_960x600",
    ],
    "ui_fix17_dialog_tall_body_scrolls": [
        "f17_tall_emboss_footer_inside",
        "f17_tall_emboss_body_scrolls",
        "f17_tall_emboss_footer_fixed_after_scroll",
        "f17_tall_emboss_cancel_click_closes",
        "f17_tall_report_footer_inside",
        "f17_tall_report_body_scrolls",
        "f17_tall_report_footer_fixed_after_scroll",
        "f17_tall_report_close_click_closes",
    ],
    "ui_fix17_dialog_error_line_keeps_footer": [
        "f17_err_emboss_empty_footer_inside",
        "f17_err_emboss_long_footer_inside",
        "f17_err_hollow_footer_inside",
        "f17_err_simplify_footer_inside",
        "f17_err_lithophane_long_footer_inside",
        "f17_err_export_footer_inside",
    ],
    "ui_fix17_dialog_resize_relayout": [
        "f17_resize_emboss_1280_ok",
        "f17_resize_emboss_to_960_ok",
        "f17_resize_emboss_960_all_frames_ok",
        "f17_resize_emboss_back_1280_ok",
        "f17_resize_prefs_960_ok",
        "f17_resize_prefs_1280_ok",
        "f17_resize_prefs_back_960_ok",
    ],
    "ui_fix17_dialog_first_frame_geometry": [
        "f17_first_emboss_first_painted_frame",
        "f17_first_emboss_footer_inside_on_first_frame",
        "f17_first_emboss_following_frames_ok",
        "f17_first_tall_emboss_footer_inside",
        "f17_first_long_report_footer_inside",
    ],
}


def run_cmd(args, timeout, cwd=ROOT):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd), capture_output=True,
                           text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr,
                "wall_s": round(time.monotonic() - t0, 3), "timeout": False}
    except subprocess.TimeoutExpired as e:
        def dec(x):
            return x.decode() if isinstance(x, bytes) else (x or "")
        return {"exit": None, "stdout": dec(e.stdout), "stderr": dec(e.stderr),
                "wall_s": round(time.monotonic() - t0, 3), "timeout": True}


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(chunk), b""):
            h.update(b)
    return h.hexdigest()


def load_json(path):
    try:
        with open(path) as f:
            return json.load(f)
    except Exception:
        return None


def _case_checks(hdir, case):
    rep = load_json(hdir / "cases" / f"{case}.json") or {}
    checks = {c.get("name"): c.get("ok") for c in rep.get("checks", [])}
    return checks, rep


def step_harness(ctx):
    out = ctx["out"]
    hdir = out / "harness"
    r = run_cmd(["python3", HARNESS_RUN, "--out", hdir,
                 "--harness-bin", ctx["harness_bin"],
                 "--fettle-bin", ctx["fettle_bin"], "--app-bin", ctx["app_bin"]], 5400)
    summary = load_json(hdir / "summary.json") or {}
    cases = summary.get("cases", [])
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "summary_written": bool(summary),
        "cases_total_expected": summary.get("cases_total_in_binary") == EXPECTED_HARNESS_CASES,
        "all_cases_run": len(cases) == EXPECTED_HARNESS_CASES,
        "all_cases_passed": summary.get("cases_passed") == EXPECTED_HARNESS_CASES
                            and summary.get("cases_failed") == 0 and summary.get("passed") is True,
        "all_checks_passed": summary.get("checks_passed") == summary.get("checks_total")
                             and (summary.get("checks_total") or 0) > 0,
        "no_timeouts": not any(c.get("timed_out") for c in cases),
    }
    case_out = {}
    for case in FIX17_CASES:
        cchk, rep = _case_checks(hdir, case)
        key = FIX17_KEY_CHECKS[case]
        missing = [k for k in key if k not in cchk]
        key_ok = all(cchk.get(k) is True for k in key) and not missing
        checks[f"{case}_passed"] = rep.get("passed") is True and key_ok
        case_out[case] = {
            "passed": rep.get("passed"),
            "failed_key_checks": [k for k in key if cchk.get(k) is not True],
            "missing_key_checks": missing,
            "checks_total": len(cchk),
            "checks_ok": sum(1 for v in cchk.values() if v is True),
            "failed_checks": [k for k, v in cchk.items() if v is not True],
            "data": rep.get("data"),
        }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "cases_total_in_binary": summary.get("cases_total_in_binary"),
        "cases_passed": summary.get("cases_passed"), "cases_failed": summary.get("cases_failed"),
        "checks_passed": summary.get("checks_passed"), "checks_total": summary.get("checks_total"),
        "failed_cases": [c.get("case") for c in cases if not c.get("passed")],
        "fix17_cases": case_out,
        "stdout_tail": r["stdout"][-1500:], "stderr_tail": r["stderr"][-800:],
    }


def step_checks(ctx):
    out = ctx["out"]
    logs = out / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    items = [
        ("fmt", ["cargo", "fmt", "--all", "--check"], 300),
        ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], 2400),
        ("layers", ["cargo", "xtask", "layers"], 300),
        ("license", ["python3", "scripts/check-license-headers.py"], 120),
        ("spdx", ["python3", "tools/verify/phase4/check_spdx.py", "--json", str(logs / "check_spdx.json")], 120),
        ("docs", ["python3", "tools/verify/phase4/check_docs.py", "--json", str(logs / "check_docs.json")], 120),
        ("test", ["cargo", "test", "--workspace"], 2400),
        ("static_audit", ["python3", "tools/verify/phase3_static_audit.py", "--out", str(logs / "static_audit.json")], 300),
    ]
    rec = {}
    env_jobs = dict(os.environ)
    env_jobs.setdefault("CARGO_BUILD_JOBS", "2")
    for name, cmd, to in items:
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(c) for c in cmd], cwd=str(ROOT), capture_output=True,
                               text=True, timeout=to, env=env_jobs)
            rc, so, se = p.returncode, p.stdout, p.stderr
        except subprocess.TimeoutExpired as e:
            rc, so, se = None, (e.stdout or ""), (e.stderr or "")
        wall = round(time.monotonic() - t0, 3)
        (logs / f"{name}.log").write_text(
            f"$ {' '.join(map(str, cmd))}\nexit={rc} wall_s={wall}\n--- stdout ---\n{so}\n--- stderr ---\n{se}\n")
        rec[name] = {"exit": rc, "wall_s": wall, "tail": (so + se)[-800:]}
    docs = load_json(logs / "check_docs.json") or {}
    spdx = load_json(logs / "check_spdx.json") or {}
    test_txt = (logs / "test.log").read_text() if (logs / "test.log").is_file() else ""
    passed = failed = ignored = 0
    for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", test_txt):
        passed += int(m.group(1)); failed += int(m.group(2)); ignored += int(m.group(3))
    checks = {
        "fmt": rec["fmt"]["exit"] == 0,
        "clippy": rec["clippy"]["exit"] == 0,
        "layers": rec["layers"]["exit"] == 0,
        "license": rec["license"]["exit"] == 0,
        "spdx_pass": spdx.get("passed") is True,
        "docs_pass": docs.get("passed") is True,
        "docs_27": len(docs.get("checks", [])) == 27 and all(c.get("ok") for c in docs.get("checks", [])),
        "workspace_tests": rec["test"]["exit"] == 0 and failed == 0 and ignored == 0,
        "static_audit": rec["static_audit"]["exit"] == 0,
    }
    return {"ok": all(checks.values()), "checks": checks,
            "docs_summary": f"{sum(1 for c in docs.get('checks', []) if c.get('ok'))}/{len(docs.get('checks', []))}",
            "spdx_files_checked": spdx.get("files_checked"), "spdx_missing": spdx.get("missing_headers"),
            "workspace_tests": {"passed": passed, "failed": failed, "ignored": ignored},
            "items": rec}


STEPS = [
    ("harness", step_harness),
    ("checks", step_checks),
]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--app-bin", default=str(APP))
    ap.add_argument("--harness-bin", default=str(HARNESS))
    args = ap.parse_args()
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    ctx = {
        "out": out, "outname": out.name,
        "fettle_bin": Path(args.fettle_bin).resolve(), "app_bin": Path(args.app_bin).resolve(),
        "harness_bin": Path(args.harness_bin).resolve(),
    }
    gate = {
        "schema": "fettle.verify.phase3_fix11_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": str(ctx["fettle_bin"]),
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if ctx["fettle_bin"].is_file() else None,
        "app_sha256": sha256_file(ctx["app_bin"]) if ctx["app_bin"].is_file() else None,
        "harness_sha256": sha256_file(ctx["harness_bin"]) if ctx["harness_bin"].is_file() else None,
        "git_status_at_start": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                              capture_output=True, text=True).stdout,
        "steps": {},
    }
    gate_path = out / "gate.json"

    def save():
        gate["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
        gate["passed"] = bool(gate["steps"]) and all(v.get("ok") for v in gate["steps"].values())
        tmp = gate_path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(gate, indent=1, default=str) + "\n")
        os.replace(tmp, gate_path)

    want = [s for s in STEPS if (not args.only or s[0] in args.only) and s[0] not in args.skip]
    for name, fn in want:
        t0 = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:
            res = {"ok": False, "exception": f"{type(e).__name__}: {e}"}
        res["elapsed_s"] = round(time.monotonic() - t0, 2)
        gate["steps"][name] = res
        save()
        bad = [k for k, v in (res.get("checks") or {}).items() if not v]
        print(f"{'PASS' if res.get('ok') else 'FAIL'} {name} ({res['elapsed_s']}s)"
              + (f" failed={bad}" if bad else ""), flush=True)
    save()
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
