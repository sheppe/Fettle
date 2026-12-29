#!/usr/bin/env python3
"""Phase 3.8-fix (phase3-fix8) DR8-T2 / DR8-T3 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix8/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  dragon_repair    `fettle repair <dragon copy> --json ... -o ...` (normal repair)
  dragon_deep      `fettle repair <dragon copy> --deep --json ... -o ...`
  owlbear          attachment copied to scratch (never written), normal + deep
  corpus_sweep     corpus/real sweep (compact JSON) + before/after regression
                   comparison against the committed baseline sweep
  harness          full fettle-ui-harness suite (70 cases; 0 skipped)
  checks           fmt, clippy, layers, license, SPDX, docs 27/27, workspace
                   tests, static audit

Usage:
  python3 tools/verify/phase3_fix8_gate.py --out tools/verify/results/phase3-fix8/after
  python3 tools/verify/phase3_fix8_gate.py --out DIR --skip harness --skip checks
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
CHECK_MESH = ROOT / "tools" / "verify" / "check_mesh.py"
HARNESS_RUN = ROOT / "tools" / "verify" / "phase3_fix7_harness_run.py"
HARNESS_BIN = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
CORPUS_SWEEP = ROOT / "tools" / "verify" / "phase3_fix8_corpus_sweep.py"
BASELINE_SWEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix8" / "baseline" / "corpus_sweep.json"
CORPUS_DIR = ROOT / "corpus" / "real"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-p38f-gate"
DRAGON = Path("/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl")
DRAGON_SHA = "16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253"
DRAGON_BYTES = 25_001_934
OWL_ATT = Path.home() / ".hermes" / "attachments" / "Owlbear_Cub_01_32mm.stl"
# 70 cases at phase3-fix8 close; phase3-fix9 added ui_fix15_* (4) -> 74;
# phase3-fix10 added ui_fix16_* (6) -> 80; phase3-fix11 added ui_fix17_* (5) -> 85.
EXPECTED_HARNESS_CASES = 87
STRICT_ZERO = [
    "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
    "degenerate_triangles", "non_finite_triangles", "orientation_inconsistent_edges",
    "duplicate_faces", "inverted_shells", "loose_vertices",
]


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


def check_mesh(path):
    if not path or not os.path.isfile(path):
        return {"error": "missing output file", "path": str(path)}
    r = run_cmd(["python3", CHECK_MESH, path, "--json"], 420)
    try:
        j = json.loads(r["stdout"])
    except Exception:
        return {"error": "check_mesh output not JSON", "exit": r["exit"],
                "stderr_tail": r["stderr"][-800:]}
    j["_check_mesh_exit"] = r["exit"]
    j["_check_mesh_wall_s"] = r["wall_s"]
    return j


def strict_ok(cm):
    if "error" in cm:
        return False
    zero = all(cm.get(k) == 0 for k in STRICT_ZERO)
    vol = cm.get("signed_volume")
    return bool(cm.get("watertight") is True and isinstance(vol, (int, float)) and vol > 0
                and zero and (cm.get("triangles") or 0) > 0)


def load_json(path):
    try:
        with open(path) as f:
            return json.load(f)
    except Exception:
        return None


def result_field(report, key):
    res = report.get("result") if isinstance(report, dict) else None
    if isinstance(res, dict) and key in res:
        return res.get(key)
    return report.get(key) if isinstance(report, dict) else None


def honesty_ok(report, cm):
    if report is None:
        return True
    claimed = result_field(report, "watertight")
    if claimed is None:
        return True
    if "error" in cm:
        return claimed is False
    return bool(cm.get("watertight")) == bool(claimed)


def repair_step(ctx, tag, src, extra, stl_name, timeout, wall_limit, wall_target):
    out = ctx["out"]
    scratch = ctx["scratch"]
    scratch.mkdir(parents=True, exist_ok=True)
    rep = out / f"{tag}.json"
    stl = scratch / stl_name
    for p in (rep, stl):
        if p.exists():
            p.unlink()
    r = run_cmd([F, "repair", src, *extra, "--json", rep, "-o", stl], timeout)
    report = load_json(rep)
    cm = check_mesh(stl)
    stdout = r["stdout"]
    blocking_left = any(
        line.startswith("Could not fix:") and "(blocking)" in line for line in stdout.splitlines())
    res = {k: result_field(report, k) for k in
           ("status", "triangles", "watertight", "volume_mm3", "issues_found",
            "issues_fixed", "issues_remaining", "warnings")} if report else None
    remaining = result_field(report, "issues_remaining")
    watertight = result_field(report, "watertight")
    deep = (report or {}).get("deep")
    checks = {
        "exit_zero": r["exit"] == 0,
        "not_timeout": not r["timeout"],
        "verdict_repaired": (report or {}).get("verdict") == "repaired",
        "result_status_repaired": result_field(report, "status") == "repaired",
        "result_watertight": watertight is True,
        "kernel_valid": (report or {}).get("kernel_valid") is True,
        "issues_remaining_zero": remaining == 0,
        "triangles_positive": (result_field(report, "triangles") or 0) > 0,
        "stdout_no_NOT_watertight": "NOT watertight" not in stdout,
        "stdout_no_blocking_could_not_fix": not blocking_left,
        "stl_written": stl.is_file() and stl.stat().st_size > 0,
        "check_mesh_strict": strict_ok(cm),
        "check_mesh_triangles_match": cm.get("triangles") == result_field(report, "triangles"),
        "honesty_reported_eq_independent": honesty_ok(report, cm),
        "honest_accounting_no_zero_remaining_nonwatertight":
            not (remaining == 0 and (watertight is False or (report or {}).get("kernel_valid") is False)),
        "wall_within_limit": r["wall_s"] <= wall_limit,
    }
    if extra and "--deep" in extra:
        checks["deep_watertight"] = isinstance(deep, dict) and deep.get("watertight") is True
        checks["deep_rounds_1_to_5"] = isinstance(deep, dict) and isinstance(deep.get("rounds"), int) and 1 <= deep["rounds"] <= 5
    return {
        "ok": all(checks.values()), "checks": checks,
        "wall_s": r["wall_s"], "exit": r["exit"], "timeout": r["timeout"],
        "result_line": next((ln.strip() for ln in stdout.splitlines() if ln.strip().startswith("Result: ")), None),
        "targets": {"wall_target_s": wall_target, "wall_le_target": r["wall_s"] <= wall_target},
        "result": res, "deep": deep, "kernel_status": (report or {}).get("kernel_status"),
        "check_mesh": {k: cm.get(k) for k in
                       ["triangles", "watertight", "boundary_edges", "non_manifold_edges",
                        "non_manifold_vertices", "orientation_inconsistent_edges",
                        "duplicate_faces", "inverted_shells", "loose_vertices",
                        "signed_volume", "connected_components"]},
        "stl_sha256": sha256_file(stl) if stl.is_file() else None,
        "stdout_tail": stdout[-1500:], "stderr_tail": r["stderr"][-800:],
    }


def step_dragon_repair(ctx):
    if not DRAGON.is_file():
        return {"ok": False, "reason": f"dragon scratch copy missing: {DRAGON}"}
    sha = sha256_file(DRAGON)
    r = repair_step(ctx, "dragon_repair", DRAGON, [], "dragon_repair_out.stl",
                    timeout=120, wall_limit=30.0, wall_target=6.0)
    ctx["state"]["dragon_result_line"] = r.get("result_line")
    ctx["state"]["dragon_report_wall_s"] = r["wall_s"]
    r["input_sha256"] = sha
    r["input_sha_ok"] = sha == DRAGON_SHA and DRAGON.stat().st_size == DRAGON_BYTES
    if not r["input_sha_ok"]:
        r["ok"] = False
        r["checks"]["input_sha_pinned"] = False
    return r


def step_dragon_deep(ctx):
    if not DRAGON.is_file():
        return {"ok": False, "reason": f"dragon scratch copy missing: {DRAGON}"}
    return repair_step(ctx, "dragon_deep", DRAGON, ["--deep"], "dragon_deep_out.stl",
                       timeout=180, wall_limit=90.0, wall_target=15.0)


def step_owlbear(ctx):
    """Copy the owner attachment to scratch (never write the attachment) and
    run normal + deep repair: repaired, 0 remaining, strict output."""
    if not OWL_ATT.is_file():
        return {"ok": False, "reason": f"owner attachment missing: {OWL_ATT}"}
    scratch = ctx["scratch"]
    scratch.mkdir(parents=True, exist_ok=True)
    copy = scratch / "owlbear_cub.stl"
    if not copy.is_file():
        shutil.copyfile(OWL_ATT, copy)
    sha = sha256_file(copy)
    normal = repair_step(ctx, "owlbear_repair", copy, [], "owlbear_repair_out.stl",
                         timeout=300, wall_limit=300.0, wall_target=120.0)
    deep = repair_step(ctx, "owlbear_deep", copy, ["--deep"], "owlbear_deep_out.stl",
                       timeout=900, wall_limit=600.0, wall_target=120.0)
    nr = normal.get("result") or {}
    n_status = nr.get("status")
    n_rem = nr.get("issues_remaining")
    n_wt = nr.get("watertight")
    n_kv = normal.get("checks", {}).get("kernel_valid", False)
    normal_repaired = (normal["exit"] == 0 and n_status == "repaired"
                       and n_wt is True and n_kv and n_rem == 0
                       and normal["checks"].get("check_mesh_strict"))
    # Baseline (fix7 R3) normal repair of this owner file is an honest partial
    # with remaining > 0 (open holes); a repaired result is also accepted, but
    # 0-remaining non-watertight or a new crash is never allowed.
    normal_honest_partial = (normal["exit"] == 1 and n_status in ("partially_repaired", "could_not_repair")
                             and isinstance(n_rem, int) and n_rem > 0
                             and not normal["timeout"] and normal["checks"].get("honesty_reported_eq_independent"))
    checks = {
        "input_copy_sha": sha == "36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df",
        "normal_no_crash_or_timeout": normal["exit"] in (0, 1) and not normal["timeout"]
                                      and normal.get("result") is not None,
        "normal_honest": normal_repaired or normal_honest_partial,
        "normal_no_zero_remaining_nonwatertight":
            normal["checks"].get("honest_accounting_no_zero_remaining_nonwatertight", False),
        "deep_ok": deep["ok"],
    }
    return {"ok": all(checks.values()), "checks": checks, "input_sha256": sha,
            "normal_repaired": normal_repaired, "normal_partial_honest": normal_honest_partial,
            "normal": {k: normal[k] for k in ("ok", "checks", "wall_s", "exit", "result", "deep")},
            "deep": {k: deep[k] for k in ("ok", "checks", "wall_s", "exit", "result", "deep")},
            "normal_stl_sha256": normal["stl_sha256"], "deep_stl_sha256": deep["stl_sha256"]}


def step_corpus_sweep(ctx):
    out = ctx["out"]
    sweep_path = out / "corpus_sweep.json"
    if sweep_path.exists():
        sweep_path.unlink()
    r = run_cmd(["python3", CORPUS_SWEEP, "--fettle-bin", F, "--label", "after",
                 "--out", sweep_path], 1200)
    after = load_json(sweep_path) or {}
    base = load_json(BASELINE_SWEEP) or {}
    base_recs = {x["name"]: x for x in base.get("records", [])}
    after_recs = {x["name"]: x for x in after.get("records", [])}
    SUCCESS = ("clean", "checked", "repaired")
    FAIL = ("partially_repaired", "could_not_repair")
    regressions, new_errors = [], []
    for name, rec in after_recs.items():
        b = base_recs.get(name)
        if b is None:
            new_errors.append({"file": name, "issue": "not in baseline corpus"})
            continue
        bs, as_ = b.get("status"), rec.get("status")
        if bs in SUCCESS and as_ in FAIL:
            regressions.append({"file": name, "baseline_status": bs, "after_status": as_,
                                "after_remaining": rec.get("remaining")})
        if rec.get("timeout") or rec.get("exit") not in (0, 1) or not rec.get("report_present"):
            if b.get("timeout") or b.get("exit") not in (0, 1):
                continue
            new_errors.append({"file": name, "issue": "new timeout/error/unparsable",
                               "after_exit": rec.get("exit"), "after_timeout": rec.get("timeout"),
                               "report_present": rec.get("report_present")})
    missing_after = sorted(set(base_recs) - set(after_recs))
    checks = {
        "sweep_exit_zero": r["exit"] == 0,
        "baseline_sweep_present": bool(base_recs),
        "all_files_attempted": after.get("attempted") == after.get("corpus_files") and after.get("attempted", 0) > 0,
        "no_missing_files": not missing_after,
        "no_status_regression": not regressions,
        "no_new_errors_or_timeouts": not new_errors,
        "no_zero_remaining_nonwatertight": not after.get("zero_remaining_nonwatertight_or_kernel_invalid"),
    }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "baseline": {k: base.get(k) for k in
                     ("label", "fettle_sha256", "corpus_files", "attempted", "status_histogram",
                      "verdict_histogram", "exit_histogram", "timeouts", "errors",
                      "zero_remaining_nonwatertight_or_kernel_invalid")},
        "after": {k: after.get(k) for k in
                  ("label", "fettle_sha256", "corpus_files", "attempted", "status_histogram",
                   "verdict_histogram", "exit_histogram", "kernel_valid_histogram",
                   "timeouts", "errors", "zero_remaining_nonwatertight_or_kernel_invalid")},
        "regressions": regressions, "new_errors": new_errors, "missing_after": missing_after,
    }


def step_harness(ctx):
    out = ctx["out"]
    hdir = out / "harness"
    r = run_cmd(["python3", HARNESS_RUN, "--out", hdir,
                 "--harness-bin", ctx["harness_bin"],
                 "--fettle-bin", F, "--app-bin", ctx["app_bin"]], 3600)
    summary = load_json(hdir / "summary.json") or {}
    cases = summary.get("cases", [])
    by_name = {c.get("case"): c for c in cases}
    fixture_checks = {}
    for case, cname in (
        ("owlbear_drag_smoke", "f3_large_drag_fixture_present"),
        ("owlbear_simplify_async", "f6_large_simplify_fixture_present"),
        ("simplify_guard_checks", "f6_guard_raw_open_fixture_present"),
        ("complex_cut", "f7_complex_cut_fixture_imported"),
        ("complex_emboss", "f7_complex_emboss_fixture_imported"),
        ("complex_hollow", "f7_complex_hollow_fixture_imported"),
        ("complex_settle", "f7_complex_settle_fixture_imported"),
    ):
        rep = load_json(hdir / "cases" / f"{case}.json")
        cc = next((x for x in (rep or {}).get("checks", []) if x.get("name") == cname), None)
        fixture_checks[case] = bool(cc and cc.get("ok"))
    dragon_case = load_json(hdir / "cases" / "ui_fix14_dragon_repair.json")
    dragon_data = (dragon_case or {}).get("data") or {}
    ui_result = (dragon_data.get("report") or {}).get("result")
    ui_status = dragon_data.get("status")
    ui_status_after_close = dragon_data.get("status_after_close")
    cli_result = ctx.get("state", {}).get("dragon_result_line")
    dragon_checks = {c.get("name"): bool(c.get("ok")) for c in (dragon_case or {}).get("checks", [])}
    n1_case_check = dragon_checks.get("f14_dragon_status_thin_wall_digits") is True

    def full_result(s):
        return s.strip() if isinstance(s, str) else None

    def thin_suffix(s):
        """Extract just the thin-wall warning sentence (up to its first '.').
        D-F9-4 Branch B may append a trailing disclosure Note to the canonical
        Result, which must not leak into the thin-wall digits comparison."""
        if not isinstance(s, str):
            return None
        i = s.find(" Warning: thin walls")
        if i < 0:
            return None
        k = s.find(" mm.", i)
        return s[i:k + 4] if k >= 0 else s[i:]

    ui_full, cli_full = full_result(ui_result), full_result(cli_result)
    # D-F8-11: dialog Result and CLI Result line must match verbatim, including
    # the thin-wall suffix digits (D-F8-13/N1).
    result_line_converged = ui_full is not None and ui_full == cli_full
    ui_thin = thin_suffix(ui_result)
    cli_thin = thin_suffix(cli_result)
    status_thin = thin_suffix(ui_status)
    n1_thin_digits = (
        ui_thin is not None
        and ui_thin == cli_thin == status_thin
        and ui_thin == " Warning: thin walls — thinnest 0.01 mm < 0.8 mm."
        and isinstance(ui_status, str) and ui_status.endswith(ui_thin)
        and "thinnest 0 mm" not in ui_status
        and isinstance(ui_status_after_close, str) and ui_status_after_close == ui_full
    )
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "summary_written": bool(summary),
        "cases_total_expected": summary.get("cases_total_in_binary") == EXPECTED_HARNESS_CASES,
        "all_cases_run": len(cases) == EXPECTED_HARNESS_CASES,
        "all_cases_passed": summary.get("cases_passed") == EXPECTED_HARNESS_CASES
                            and summary.get("cases_failed") == 0 and summary.get("passed") is True,
        "all_checks_passed": summary.get("checks_passed") == summary.get("checks_total")
                             and (summary.get("checks_total") or 0) > 0,
        "fixture_generated_cases_runnable": all(fixture_checks.values()),
        "df8_11_result_line_exact": result_line_converged,
        "n1_case_check_present_passed": n1_case_check,
        "n1_thin_wall_digits_status_dialog_cli": n1_thin_digits,
    }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "cases_total_in_binary": summary.get("cases_total_in_binary"),
        "cases_passed": summary.get("cases_passed"), "cases_failed": summary.get("cases_failed"),
        "checks_passed": summary.get("checks_passed"), "checks_total": summary.get("checks_total"),
        "failed_cases": [c.get("case") for c in cases if not c.get("passed")],
        "fixture_checks": fixture_checks,
        "df8_11_dialog_result": ui_result, "df8_11_cli_result_line": cli_result,
        "df8_11_ui_status": ui_status, "df8_11_ui_status_after_close": ui_status_after_close,
        "df8_11_result_line_converged": result_line_converged,
        "n1_thin_suffix": ui_thin, "n1_cli_thin_suffix": cli_thin,
        "n1_status_thin_suffix": status_thin, "n1_thin_wall_digits": n1_thin_digits,
        "n1_case_check": n1_case_check,
        "stdout_tail": r["stdout"][-1500:], "stderr_tail": r["stderr"][-800:],
    }


def step_checks(ctx):
    out = ctx["out"]
    logs = out / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    items = [
        ("fmt", ["cargo", "fmt", "--all", "--check"], 300),
        ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], 1800),
        ("layers", ["cargo", "xtask", "layers"], 300),
        ("license", ["python3", "scripts/check-license-headers.py"], 120),
        ("spdx", ["python3", "tools/verify/phase4/check_spdx.py", "--json", str(logs / "check_spdx.json")], 120),
        ("docs", ["python3", "tools/verify/phase4/check_docs.py", "--json", str(logs / "check_docs.json")], 120),
        ("test", ["cargo", "test", "--workspace"], 1800),
        ("static_audit", ["python3", "tools/verify/phase3_static_audit.py", "--out", str(logs / "static_audit.json")], 300),
    ]
    rec = {}
    for name, cmd, to in items:
        r = run_cmd(cmd, to)
        (logs / f"{name}.log").write_text(
            f"$ {' '.join(map(str, cmd))}\nexit={r['exit']} wall_s={r['wall_s']}\n--- stdout ---\n{r['stdout']}\n--- stderr ---\n{r['stderr']}\n")
        rec[name] = {"exit": r["exit"], "wall_s": r["wall_s"], "tail": (r["stdout"] + r["stderr"])[-800:]}
    docs = load_json(logs / "check_docs.json") or {}
    spdx = load_json(logs / "check_spdx.json") or {}
    checks = {
        "fmt": rec["fmt"]["exit"] == 0,
        "clippy": rec["clippy"]["exit"] == 0,
        "layers": rec["layers"]["exit"] == 0,
        "license": rec["license"]["exit"] == 0,
        "spdx_pass": spdx.get("passed") is True,
        "docs_pass": docs.get("passed") is True,
        "docs_27": len(docs.get("checks", [])) == 27 and all(c.get("ok") for c in docs.get("checks", [])),
        "workspace_tests": rec["test"]["exit"] == 0,
        "static_audit": rec["static_audit"]["exit"] == 0,
    }
    return {"ok": all(checks.values()), "checks": checks,
            "docs_summary": f"{sum(1 for c in docs.get('checks', []) if c.get('ok'))}/{len(docs.get('checks', []))}",
            "spdx_files_checked": spdx.get("files_checked"), "spdx_missing": spdx.get("missing_headers"),
            "items": rec}


STEPS = [
    ("dragon_repair", step_dragon_repair),
    ("dragon_deep", step_dragon_deep),
    ("owlbear", step_owlbear),
    ("corpus_sweep", step_corpus_sweep),
    ("harness", step_harness),
    ("checks", step_checks),
]


def main():
    global F, SCRATCH, DRAGON, OWL_ATT
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--app-bin", default=str(ROOT / "target/release/fettle-app"))
    ap.add_argument("--harness-bin", default=str(HARNESS_BIN))
    ap.add_argument("--dragon", default=str(DRAGON))
    ap.add_argument("--owlbear-attachment", default=str(OWL_ATT))
    ap.add_argument("--scratch", default=str(SCRATCH))
    args = ap.parse_args()
    F = Path(args.fettle_bin)
    DRAGON = Path(args.dragon)
    OWL_ATT = Path(args.owlbear_attachment)
    SCRATCH = Path(args.scratch)
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    ctx = {"out": out, "scratch": SCRATCH, "harness_bin": args.harness_bin,
           "app_bin": args.app_bin, "state": {}}
    gate_path = out / "gate.json"
    gate = {"schema": "fettle.verify.phase3_fix8_gate/1",
            "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
            "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                                   capture_output=True, text=True).stdout.strip(),
            "fettle_sha256": sha256_file(F) if F.is_file() else None,
            "app_sha256": sha256_file(Path(args.app_bin)) if Path(args.app_bin).is_file() else None,
            "dragon_sha256": sha256_file(DRAGON) if DRAGON.is_file() else None,
            "git_status_at_start": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                                  capture_output=True, text=True).stdout,
            "steps": {}}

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
        tg = res.get("targets")
        if tg and not tg.get("wall_le_target", True):
            print(f"  NOTE {name}: target missed: wall_s={res.get('wall_s')} > target {tg.get('wall_target_s')}",
                  flush=True)
    save()
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
