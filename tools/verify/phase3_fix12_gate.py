#!/usr/bin/env python3
"""Phase 3.8-fix 5 (phase3-fix12) DR12-T3 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix12/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  harness         full fettle-ui-harness suite (87 cases incl. ui_fix18_*):
                  empty-scene "Start a model" card lithophane entry at
                  1280x800 and 960x600 (a11y/style/placement/tooltip/keyboard,
                  click opens Dialog::Lithophane with stock defaults) + flow
                  (Cancel returns to card, invalid image/thickness inline
                  errors with footer inside modal, valid PNG Create adds one
                  object and the card disappears, undo restores the card)
  checks          fmt, clippy, layers, license, SPDX, docs 27/27, workspace
                  tests, static audit

Negative self-test (baseline 04166f8):
  python3 tools/verify/phase3_fix12_gate.py --out DIR \
      --fettle-bin <pin fettle> --app-bin <pin app> \
      --harness-bin <baseline-src harness> --only harness   # must FAIL on F18 only

Usage:
  python3 tools/verify/phase3_fix12_gate.py --out tools/verify/results/phase3-fix12/after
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
SCRATCH = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix12")
# 85 cases at phase3-fix11 close; phase3-fix12 added ui_fix18_* (2) -> 87.
EXPECTED_HARNESS_CASES = 87

FIX18_CASES = [
    "ui_fix18_start_card_lithophane_entry",
    "ui_fix18_start_card_lithophane_flow",
]

FIX18_KEY_CHECKS = {}
for _tag in ("1280x800", "960x600"):
    FIX18_KEY_CHECKS["ui_fix18_start_card_lithophane_entry"] = (
        FIX18_KEY_CHECKS.get("ui_fix18_start_card_lithophane_entry", [])
        + [
            f"f18_{_tag}_card_visible_empty_scene",
            f"f18_{_tag}_card_rect_440x264_or_408x264_46pct",
            f"f18_{_tag}_existing_rows_labels_unchanged",
            f"f18_{_tag}_entry_button_a11y_painted_single_line",
            f"f18_{_tag}_entry_secondary_176x32_single_primary",
            f"f18_{_tag}_entry_under_import_6px_above_add_primitive",
            f"f18_{_tag}_rows_inside_card_no_overlap_formats_last",
            f"f18_{_tag}_tooltip_hover_only_exact_copy",
            f"f18_{_tag}_tab_order_after_import",
            f"f18_{_tag}_keyboard_enter_and_space_activate",
            f"f18_{_tag}_click_entry_opens_lithophane_defaults",
            f"f18_{_tag}_menu_path_unchanged_same_defaults",
        ]
    )
    FIX18_KEY_CHECKS["ui_fix18_start_card_lithophane_flow"] = (
        FIX18_KEY_CHECKS.get("ui_fix18_start_card_lithophane_flow", [])
        + [
            f"f18_flow_{_tag}_start_empty_card_with_entry",
            f"f18_flow_{_tag}_entry_opens_dialog_card_hidden",
            f"f18_flow_{_tag}_cancel_returns_card_scene_unchanged",
            f"f18_flow_{_tag}_invalid_image_inline_error_footer_inside_modal",
            f"f18_flow_{_tag}_invalid_thickness_inline_error",
            f"f18_flow_{_tag}_valid_png_create_adds_object_card_gone",
            f"f18_flow_{_tag}_undo_restores_empty_card",
        ]
    )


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
    for case in FIX18_CASES:
        cchk, rep = _case_checks(hdir, case)
        key = FIX18_KEY_CHECKS[case]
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
        "fix18_cases": case_out,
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
        "schema": "fettle.verify.phase3_fix12_gate/1",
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
