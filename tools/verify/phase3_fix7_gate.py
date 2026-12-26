#!/usr/bin/env python3
"""Phase 3.8 (phase3-fix7) DR-T2 / DR-T3 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix7/VERIFICATION.md. It never
modifies crates/ or docs/; it reads the release CLI, the owner copy in scratch
(never committed, never written to ~/.hermes/attachments) and the committed
Phase 3.7 matrix reference, and writes every result under --out.

Steps (run in this order unless filtered by --only):
  deep_owner      `fettle repair <owner> --deep --json ... -o ...` + independent
                  check_mesh.py + re-diagnose (`fettle repair <out> --json ...`)
  deep_owner_repeat  second run for determinism (byte-identical / same digest)
  deep_max_time_1 `--max-time 1` mid-round time budget probe
  sigint_cancel   SIGINT during `--deep` -> distinguishable cancelled run
  matrix          re-run the 40 Phase 3.7 matrix cells whose fixtures are
                  reproducible (all but owlbear_repaired, see VERIFICATION.md)
  owner_ops       ops on the deep-repaired owner output (simplify/hollow/cut/
                  emboss/settle/repair/deep_repair) — owner-class matrix
  checks          cargo fmt --check, clippy -D warnings, xtask layers,
                  license headers, SPDX, check_docs, cargo test --workspace,
                  static audit

Usage:
  python3 tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round2
  python3 tools/verify/phase3_fix7_gate.py --out DIR --only deep_owner --only checks
  python3 tools/verify/phase3_fix7_gate.py --out DIR --skip matrix --skip checks
"""
import argparse
import hashlib
import json
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
CHECK_MESH = ROOT / "tools" / "verify" / "check_mesh.py"
MATRIX = ROOT / "tools" / "verify" / "phase3_7_baseline_matrix.py"
MATRIX_REF = ROOT / "tools" / "verify" / "results" / "phase3-kernel" / "baseline.json"
CORPUS_DIR = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-p37-corpus"
CORPUS_JSON = ROOT / "tools" / "verify" / "results" / "phase3-kernel" / "corpus.json"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-p38-gate"
OWNER = Path("/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl")
OWNER_TRIS = 1_599_871
EXACT = "Cancelled. Scene unchanged."
# Hang guard for `--max-time 1`: the wall includes loading + welding the
# 80 MB / 1.6M-tri owlbear STL (~4-5 s quiet, ~10 s under host load), while
# the deep budget itself is asserted by deep_elapsed_le_5s and the honest
# zero-round checks. 5 s was host-load sensitive (T-7, phase3-fix9); widen the
# guard to 30 s so a real hang still fails but a busy host does not.
MAX_TIME_WALL_LIMIT_S = 30.0
MAX_TIME_TARGET_S = 2.0
SIGINT_WALL_LIMIT_S = 5.0
STRICT_ZERO = [
    "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
    "degenerate_triangles", "non_finite_triangles", "orientation_inconsistent_edges",
    "duplicate_faces", "inverted_shells", "loose_vertices",
]
FONT = "/usr/share/fonts/TTF/DejaVuSans.ttf"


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
        while True:
            b = f.read(chunk)
            if not b:
                break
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


def canon_report(report):
    """Report digest excluding run-specific fields (paths, command, timings)."""
    r = json.loads(json.dumps(report))
    for k in ("file", "command", "notes"):
        r.pop(k, None)
    if isinstance(r.get("deep"), dict):
        r["deep"] = {k: v for k, v in r["deep"].items() if k != "elapsed_s"}
    return hashlib.sha256(json.dumps(r, sort_keys=True).encode()).hexdigest()


def result_field(report, key):
    res = report.get("result") if isinstance(report, dict) else None
    if isinstance(res, dict) and key in res:
        return res.get(key)
    return report.get(key) if isinstance(report, dict) else None


def honesty_ok(report, cm):
    """The reported watertight flag must equal the independent check of the
    written output (when one was written)."""
    if report is None:
        return True
    claimed = result_field(report, "watertight")
    if claimed is None:
        return True
    if "error" in cm:
        return claimed is False
    return bool(cm.get("watertight")) == bool(claimed)


def scan_cancel_signal(report):
    """Return JSON key paths whose name mentions cancel/interrupt/abort and are
    truthy, plus any status/verdict string saying 'cancel'."""
    hits = []

    def scan(d, prefix=""):
        if isinstance(d, dict):
            for k, v in d.items():
                kl = str(k).lower()
                if any(t in kl for t in ("cancel", "interrupt", "abort")) and v:
                    hits.append(prefix + str(k))
                scan(v, prefix + str(k) + ".")
        elif isinstance(d, list):
            for i, v in enumerate(d):
                scan(v, f"{prefix}{i}.")
        elif isinstance(d, str) and "cancel" in d.lower():
            hits.append(prefix.rstrip(".") + "=" + d[:80])

    scan(report)
    return hits


# ---------------------------------------------------------------------------
# Steps
# ---------------------------------------------------------------------------

def step_deep_owner(ctx):
    out = ctx["out"]
    ctx["scratch"].mkdir(parents=True, exist_ok=True)
    rep, stl = out / "deep.json", ctx["scratch"] / "deep_out.stl"
    for p in (rep, stl):
        if p.exists():
            p.unlink()
    r = run_cmd([F, "repair", OWNER, "--deep", "--json", rep, "-o", stl], 900)
    report = load_json(rep)
    cm = check_mesh(stl)
    # V-T2.3: re-diagnose the written output through the app's own engine.
    rd_path = out / "rediagnose.json"
    if rd_path.exists():
        rd_path.unlink()
    rd = run_cmd([F, "repair", stl, "--json", rd_path], 420) if stl.is_file() else None
    rd_rep = load_json(rd_path)
    rd_issues = (rd_rep or {}).get("issues", [])
    rd_bad = [i for i in rd_issues
              if i.get("severity") == "blocking" or i.get("outcome") in ("partial", "unfixed", "flagged")]
    ctx["state"]["deep"] = {
        "report": report, "check_mesh": cm, "stl": str(stl),
        "stl_sha256": sha256_file(stl) if stl.is_file() else None,
        "stl_bytes": stl.stat().st_size if stl.is_file() else 0,
        "wall_s": r["wall_s"], "exit": r["exit"],
        "rediagnose": rd_rep, "rediagnose_exit": rd["exit"] if rd else None,
    }
    stdout = r["stdout"]
    verdict = (report or {}).get("verdict")
    deep = (report or {}).get("deep") or {}
    blocking_left = False
    for line in stdout.splitlines():
        if line.startswith("Could not fix:") and ("(blocking)" in line):
            blocking_left = True
    residual_cats = (report or {}).get("issues_remaining_categories")
    checks = {
        "exit_zero": r["exit"] == 0,
        "not_timeout": not r["timeout"],
        "verdict_repaired": verdict == "repaired",
        "result_status_repaired": result_field(report, "status") == "repaired",
        "result_watertight": result_field(report, "watertight") is True,
        "issues_remaining_zero": result_field(report, "issues_remaining") == 0,
        "deep_watertight": deep.get("watertight") is True,
        "deep_rounds_le_5": isinstance(deep.get("rounds"), int) and 1 <= deep["rounds"] <= 5,
        "deep_elapsed_le_600": isinstance(deep.get("elapsed_s"), (int, float)) and deep["elapsed_s"] <= 600.0,
        "triangles_positive": (result_field(report, "triangles") or 0) > 0,
        "stdout_no_NOT_watertight": "NOT watertight" not in stdout,
        "stdout_no_blocking_could_not_fix": not blocking_left,
        "stl_written": stl.is_file() and stl.stat().st_size > 0,
        "check_mesh_strict": strict_ok(cm),
        "check_mesh_triangles_match": (cm.get("triangles") == result_field(report, "triangles")),
        "honesty_reported_eq_independent": honesty_ok(report, cm),
        "stdout_no_success_lie": not ("Mesh is watertight" in stdout and not strict_ok(cm)),
        # V-T2.3 re-diagnose (app's own engine on the written output)
        "rediagnose_exit_zero": bool(rd and rd["exit"] == 0),
        "rediagnose_verdict_clean": (rd_rep or {}).get("verdict") in ("clean", "checked"),
        "rediagnose_watertight": result_field(rd_rep, "watertight") is True,
        "rediagnose_issues_remaining_zero": result_field(rd_rep, "issues_remaining") == 0,
        "rediagnose_kernel_valid": (rd_rep or {}).get("kernel_valid") is True,
        "rediagnose_no_blocking_or_unfixed": len(rd_issues) == 0 or not rd_bad,
    }
    return {
        "ok": all(checks.values()),
        "checks": checks,
        "wall_s": r["wall_s"], "exit": r["exit"],
        "verdict": verdict, "deep": deep,
        "result": {k: result_field(report, k) for k in
                   ("status", "triangles", "watertight", "volume_mm3", "issues_found",
                    "issues_fixed", "issues_remaining", "warnings")} if report else None,
        "issues": [{"category": i.get("category"), "severity": i.get("severity"),
                    "outcome": i.get("outcome"), "count": i.get("count")}
                   for i in (report or {}).get("issues", [])],
        "check_mesh": cm,
        "rediagnose": {"exit": rd["exit"] if rd else None, "verdict": (rd_rep or {}).get("verdict"),
                       "watertight": result_field(rd_rep, "watertight"),
                       "issues_remaining": result_field(rd_rep, "issues_remaining"),
                       "kernel_valid": (rd_rep or {}).get("kernel_valid"),
                       "issues": [{"category": i.get("category"), "severity": i.get("severity"),
                                   "outcome": i.get("outcome"), "count": i.get("count")}
                                  for i in rd_issues],
                       "wall_s": rd["wall_s"] if rd else None},
        "stl_sha256": ctx["state"]["deep"]["stl_sha256"],
        "stdout_tail": stdout[-1500:], "stderr_tail": r["stderr"][-800:],
    }


def step_deep_owner_repeat(ctx):
    prev = ctx["state"].get("deep")
    if not prev:
        return {"ok": False, "checks": {"previous_deep_run": False}, "reason": "deep_owner not run"}
    out = ctx["out"]
    rep, stl = out / "deep2.json", ctx["scratch"] / "deep_out2.stl"
    for p in (rep, stl):
        if p.exists():
            p.unlink()
    r = run_cmd([F, "repair", OWNER, "--deep", "--json", rep, "-o", stl], 900)
    report = load_json(rep)
    sha2 = sha256_file(stl) if stl.is_file() else None
    cm2 = check_mesh(stl)
    cm1 = prev["check_mesh"]
    cm_keys = ["triangles", "watertight", "boundary_edges", "non_manifold_edges",
               "non_manifold_vertices", "degenerate_triangles", "duplicate_faces",
               "inverted_shells", "connected_components", "signed_volume", "surface_area"]
    cm_same = all(cm1.get(k) == cm2.get(k) for k in cm_keys)
    d1 = canon_report(prev["report"]) if prev["report"] else None
    d2 = canon_report(report) if report else None
    byte_identical = prev["stl_sha256"] is not None and prev["stl_sha256"] == sha2
    checks = {
        "exit_zero": r["exit"] == 0,
        "byte_identical_output": byte_identical,
        "same_report_digest": d1 is not None and d1 == d2,
        "same_check_mesh_fields": cm_same,
        "deterministic": byte_identical or (d1 == d2 and cm_same),
    }
    return {
        "ok": all(checks.values()), "checks": checks,
        "wall_s": r["wall_s"], "exit": r["exit"],
        "sha256_run1": prev["stl_sha256"], "sha256_run2": sha2,
        "report_digest_run1": d1, "report_digest_run2": d2,
        "deep_run1": (prev["report"] or {}).get("deep"),
        "deep_run2": (report or {}).get("deep"),
        "check_mesh_run2": {k: cm2.get(k) for k in cm_keys},
    }


def step_deep_max_time_1(ctx):
    out = ctx["out"]
    ctx["scratch"].mkdir(parents=True, exist_ok=True)
    rep, stl = out / "deep_max_time_1.json", ctx["scratch"] / "deep_max_time_1_out.stl"
    for p in (rep, stl):
        if p.exists():
            p.unlink()
    r = run_cmd([F, "repair", OWNER, "--deep", "--max-time", "1", "--json", rep, "-o", stl], 300)
    report = load_json(rep)
    cm = check_mesh(stl)
    deep = (report or {}).get("deep") or {}
    stopped = deep.get("stopped") if isinstance(deep, dict) else None
    stdout = r["stdout"]
    notes_txt = " ".join(str(x) for x in (report or {}).get("notes", [])).lower()
    low = (stdout + "\n" + r["stderr"] + "\n" + notes_txt).lower()
    genuinely_repaired = bool(report and (report.get("verdict") in ("repaired", "clean")
                                          and result_field(report, "watertight") is True
                                          and strict_ok(cm)))
    rounds = deep.get("rounds")
    inp = (report or {}).get("input") or {}
    # RESEARCH §4.4: a budget stop before round 1 completes is an honest
    # 0-round report on the unchanged input (verdict clean/could_not_repair).
    zero_round_honest = (rounds != 0) or (
        (report or {}).get("verdict") in ("could_not_repair", "clean")
        and (report or {}).get("geometry_changed") is False
        and (report or {}).get("actions_taken") == []
        and result_field(report, "triangles") == inp.get("triangles")
        and result_field(report, "watertight") == bool(inp.get("watertight"))
    )
    checks = {
        "wall_within_hang_guard": r["wall_s"] <= MAX_TIME_WALL_LIMIT_S,
        "deep_elapsed_le_5s": isinstance(deep.get("elapsed_s"), (int, float)) and deep["elapsed_s"] <= 5.0,
        "not_timeout": not r["timeout"],
        "exit_honest": (r["exit"] == 0) == genuinely_repaired,
        "honesty_reported_eq_independent": honesty_ok(report, cm),
        "budget_stop_named": stopped == "time_budget" or any(
            t in low for t in ("time budget", "time limit", "budget", "max-time", "stopped after", "time cap")),
        "stdout_no_already_clean": "already clean" not in low,
        "zero_round_report_honest": zero_round_honest,
        "json_written": report is not None,
        "stdout_no_hang_truncation": r["exit"] is not None,
    }
    # Aspirational target from VERIFICATION §4.1 (not the PASS threshold):
    # recorded, never part of `ok`.
    targets = {"wall_le_target_2s": r["wall_s"] <= MAX_TIME_TARGET_S,
               "wall_s": r["wall_s"], "target_wall_s": MAX_TIME_TARGET_S,
               "rounds": rounds}
    return {
        "ok": all(checks.values()), "checks": checks, "targets": targets,
        "wall_s": r["wall_s"], "exit": r["exit"], "deep": deep, "deep_stopped": stopped,
        "verdict": (report or {}).get("verdict"),
        "issues_remaining": result_field(report, "issues_remaining"),
        "genuinely_repaired": genuinely_repaired,
        "check_mesh": {k: cm.get(k) for k in ("watertight", "boundary_edges", "non_manifold_edges",
                                              "duplicate_faces", "triangles", "signed_volume")},
        "stdout_tail": stdout[-1200:], "stderr_tail": r["stderr"][-600:],
    }


def step_sigint_cancel(ctx):
    """V-T3.2: SIGINT during `--deep`. Two shapes are acceptable (RESEARCH §4.5):
    A) a SIGINT handler: exit 130, `cancel`/`interrupt` on stderr, no partial
       output artifact (a JSON report is allowed only if it says cancelled);
    B) the default disposition: killed by SIGINT (shell exit 130), no JSON, no
       output file, no success claim. Anything else (hang, exit 0 without a
       real repair, artifact without an honest report) fails."""
    out = ctx["out"]
    ctx["scratch"].mkdir(parents=True, exist_ok=True)
    rep, stl = out / "sigint.json", ctx["scratch"] / "sigint_out.stl"
    for p in (rep, stl):
        if p.exists():
            p.unlink()
    t0 = time.monotonic()
    p = subprocess.Popen([str(F), "repair", str(OWNER), "--deep", "--json", str(rep), "-o", str(stl)],
                         cwd=str(ROOT), stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    time.sleep(2.0)
    alive_at_signal = p.poll() is None
    t_sig = time.monotonic()
    p.send_signal(signal.SIGINT)
    try:
        stdout, stderr = p.communicate(timeout=20)
        exited = True
    except subprocess.TimeoutExpired:
        p.kill()
        stdout, stderr = p.communicate()
        exited = False
    post_signal_s = round(time.monotonic() - t_sig, 3)
    report = load_json(rep)
    cm = check_mesh(stl)
    killed_by_sig = p.returncode is not None and p.returncode < 0
    shell_exit = (128 - p.returncode) if killed_by_sig else p.returncode
    deep = (report or {}).get("deep") if isinstance((report or {}).get("deep"), dict) else {}
    stopped = deep.get("stopped") if deep else None
    cancel_hits = scan_cancel_signal(report) if report else []
    low = (stdout + "\n" + stderr).lower()
    cancel_copy = ("cancel" in low) or ("interrupt" in low)
    genuinely_repaired = bool(report and report.get("verdict") in ("repaired", "clean")
                              and result_field(report, "watertight") is True and strict_ok(cm))
    shape_a = (not killed_by_sig) and shell_exit == 130 and cancel_copy and (not stl.exists())
    shape_b = killed_by_sig and p.returncode == -signal.SIGINT and report is None and not stl.exists()
    cancel_named = bool(cancel_hits) or stopped in ("cancelled", "canceled", "time_budget")
    checks = {
        "alive_at_signal": alive_at_signal,
        "exits_within_5s_of_signal": exited and post_signal_s <= SIGINT_WALL_LIMIT_S,
        "exit_status_130_or_cancel_named": shell_exit == 130 or cancel_named,
        "cancelled_distinguishable": shape_a or shape_b or (shell_exit == 130 and (cancel_copy or cancel_named)),
        "exit_nonzero_unless_repaired": (shell_exit == 0) == genuinely_repaired,
        "honesty_reported_eq_independent": honesty_ok(report, cm),
        "no_output_artifact_without_report": (not stl.exists()) or (report is not None),
        "stdout_no_already_clean": "already clean" not in low,
    }
    return {
        "ok": all(checks.values()), "checks": checks,
        "returncode": p.returncode, "shell_exit": shell_exit, "killed_by_signal": killed_by_sig,
        "shape": "A_handler" if shape_a else ("B_default_sigint" if shape_b else "none"),
        "post_signal_s": post_signal_s, "wall_before_signal_s": round(t_sig - t0, 3),
        "cancel_hits": cancel_hits, "deep_stopped": stopped, "cancel_copy": cancel_copy,
        "verdict": (report or {}).get("verdict"),
        "issues_remaining": result_field(report, "issues_remaining"),
        "genuinely_repaired": genuinely_repaired,
        "json_written": report is not None, "output_written": stl.exists(),
        "check_mesh": {k: cm.get(k) for k in ("watertight", "boundary_edges", "non_manifold_edges",
                                              "triangles", "signed_volume")},
        "stdout_tail": stdout[-1200:], "stderr_tail": stderr[-800:],
    }


def ensure_matrix_corpus(log):
    """The Phase 3.7 scratch corpus was pruned (>24h idle); regenerate the 4
    deterministic fixtures and copy the committed large_creature. Verifies
    sha256 against corpus.json. Returns (ok, notes)."""
    CORPUS_DIR.mkdir(parents=True, exist_ok=True)
    ref = load_json(CORPUS_JSON) or {}
    want = {f["name"]: f for f in ref.get("fixtures", [])}
    notes = []
    if not (CORPUS_DIR / "large_creature.stl").is_file():
        src = ROOT / "tools" / "verify" / "corpus" / "complex" / "large_creature.stl"
        (CORPUS_DIR / "large_creature.stl").write_bytes(src.read_bytes())
        notes.append("copied committed large_creature.stl")
    need_regen = False
    for name in ("bumpy_noisy_3_888", "high_genus_100k", "multi_shell_80k", "thin_wall_40k"):
        p = CORPUS_DIR / f"{name}.stl"
        exp = (want.get(name) or {}).get("sha256")
        if not p.is_file() or (exp and sha256_file(p) != exp):
            need_regen = True
    if need_regen:
        r = run_cmd(["python3", ROOT / "tools/verify/phase3_7_make_corpus.py", "-o", CORPUS_DIR], 300)
        notes.append(f"regenerated 4 fixtures exit={r['exit']} wall={r['wall_s']}s")
    bad = []
    for name in ("large_creature", "bumpy_noisy_3_888", "high_genus_100k", "multi_shell_80k", "thin_wall_40k"):
        p = CORPUS_DIR / f"{name}.stl"
        exp = (want.get(name) or {}).get("sha256")
        if not p.is_file():
            bad.append(f"{name}: missing")
        elif exp and sha256_file(p) != exp:
            bad.append(f"{name}: sha256 mismatch vs corpus.json")
    have_owl = (CORPUS_DIR / "owlbear_repaired.stl").is_file()
    notes.append(f"owlbear_repaired present={have_owl} (Phase 3.7 fixture came from the retired "
                 f"Owlbear_01_32mm.stl; not reproducible)")
    log.write_text("\n".join(notes) + "\n")
    return not bad, notes, have_owl, bad


def step_matrix(ctx):
    out = ctx["out"]
    log = out / "logs" / "matrix_corpus.log"
    log.parent.mkdir(parents=True, exist_ok=True)
    ok_corpus, notes, have_owl, bad = ensure_matrix_corpus(log)
    if not ok_corpus:
        return {"ok": False, "checks": {"corpus_ok": False}, "corpus_bad": bad, "notes": notes}
    matrix_out = out / "matrix.json"
    if matrix_out.exists():
        matrix_out.unlink()
    args = ["python3", MATRIX, "--out", matrix_out, "--skip", "owlbear_repaired"]
    if not have_owl:
        args += ["--skip", "merge_owlbear_base"]
    r = run_cmd(args, 2700)
    new = load_json(matrix_out) or {}
    ref = load_json(MATRIX_REF) or {}
    ref_cells = {c["cell_id"]: c for c in ref.get("cells", [])}
    new_cells = {c["cell_id"]: c for c in new.get("cells", [])}
    diffs = []
    for cid, nc in sorted(new_cells.items()):
        rc = ref_cells.get(cid)
        if rc is None:
            diffs.append({"cell": cid, "issue": "not in phase 3.7 reference"})
            continue
        if nc.get("classification") != rc.get("classification"):
            diffs.append({"cell": cid, "issue": "classification changed",
                          "ref": rc.get("classification"), "new": nc.get("classification"),
                          "reason": nc.get("reason")})
    skipped_expected = sorted(set(ref_cells) - set(new_cells))
    honest_ref = sorted(c for c, v in ref_cells.items() if v.get("classification") == "honest_fail")
    honest_new = sorted(c for c, v in new_cells.items() if v.get("classification") == "honest_fail")
    checks = {
        "matrix_written": matrix_out.is_file(),
        "ran_all_expected_cells": len(new_cells) >= 40,
        "no_classification_drift": not diffs,
        "honest_fails_unchanged": honest_ref == honest_new,
        "no_timeouts": not any(c.get("classification") == "timeout" for c in new_cells.values()),
        "no_errors": not any(c.get("classification") == "error" for c in new_cells.values()),
    }
    return {
        "ok": all(checks.values()), "checks": checks,
        "wall_s": r["wall_s"], "exit": r["exit"],
        "summary": new.get("summary"), "reference_summary": ref.get("summary"),
        "cells_new": len(new_cells), "cells_reference": len(ref_cells),
        "skipped_expected": skipped_expected,
        "diffs": diffs, "honest_fail_cells": honest_new,
        "corpus_notes": notes, "matrix_path": str(matrix_out),
    }


def strict_core(cm):
    """Topology/geometry core of the VERIFICATION §1.2 strict bar: every
    zero-count except `inverted_shells` (shell orientation is accounted per op:
    a hollow solid's cavity shell is negatively oriented by construction)."""
    if "error" in cm:
        return {"core": False, "inverted_shells": None, "failures": ["missing/error"]}
    zero = [k for k in STRICT_ZERO if k != "inverted_shells" and cm.get(k) != 0]
    vol = cm.get("signed_volume")
    core = bool(cm.get("watertight") is True and isinstance(vol, (int, float)) and vol > 0
                and not zero and (cm.get("triangles") or 0) > 0)
    return {"core": core, "inverted_shells": cm.get("inverted_shells"), "failures": zero}


def step_owner_ops(ctx):
    """Operations on the deep-repaired owner file (owner-class matrix). Needs a
    successful strict-watertight deep output from `deep_owner`."""
    deep = ctx["state"].get("deep")
    if not deep or not deep.get("stl") or not os.path.isfile(deep["stl"]):
        return {"ok": False, "checks": {"deep_output_present": False}, "reason": "run deep_owner first"}
    src = deep["stl"]
    cell_root = ctx["scratch"] / "owner_ops"
    cell_root.mkdir(parents=True, exist_ok=True)
    cm_src = check_mesh(src)
    src_shells = cm_src.get("connected_components") or 0
    ops = {}

    def run_script_op(op, steps):
        d = cell_root / op
        d.mkdir(parents=True, exist_ok=True)
        script = {"version": 1, "unit": "mm",
                  "commands": [{"cmd": "import", "path": str(src)}] + steps + [{"cmd": "export", "path": "out.stl"}]}
        sp, rp, outp = d / "script.json", d / "report.json", d / "out.stl"
        sp.write_text(json.dumps(script, indent=1))
        for p in (rp, outp):
            if p.exists():
                p.unlink()
        r = run_cmd([F, "run", sp, "-o", d, "--json", rp], 420)
        cm = check_mesh(outp)
        sc = strict_core(cm)
        ops[op] = {
            "exit": r["exit"], "wall_s": r["wall_s"],
            "classification": "success" if r["exit"] == 0 else "fail",
            "strict": strict_ok(cm), "core_strict": sc["core"],
            "inverted_shells": sc["inverted_shells"], "core_failures": sc["failures"],
            "watertight": cm.get("watertight"), "triangles": cm.get("triangles"),
            "signed_volume": cm.get("signed_volume"),
            "reason": (r["stderr"].strip().splitlines() or [""])[-1][:300] if r["exit"] != 0 else None,
        }
        return r

    # run-script ops (import -> op -> export)
    cmds = {
        "simplify": [{"cmd": "simplify", "ratio": 0.5}],
        "hollow": [{"cmd": "hollow", "thickness": 1.0}],
        "settle": [{"cmd": "settle"}],
    }
    # cut: plane at z mid
    bmin, bmax = cm_src.get("bbox_min") or [0, 0, 0], cm_src.get("bbox_max") or [0, 0, 2]
    cmds["cut"] = [{"cmd": "cut", "plane": {"axis": "z", "offset": round((bmin[2] + bmax[2]) / 2.0, 6)},
                    "keep": "top"}]
    for op, steps in cmds.items():
        run_script_op(op, steps)
    # emboss: a named-face placement must land on a planar extreme face; the
    # owner mesh has no planar "top" (organic cub), so try the named faces in a
    # fixed order and use the first that succeeds; record every attempt.
    emboss_attempts = []
    if os.path.isfile(FONT):
        for face in ("bottom", "top", "front", "back", "left", "right"):
            steps = [{"cmd": "emboss", "text": "F", "font": FONT, "size": 6.0, "depth": 1.0,
                      "mode": "raised", "placement": {"face": face}}]
            r = run_script_op("emboss", steps)
            emboss_attempts.append({"face": face, "exit": r["exit"], "reason": ops["emboss"].get("reason")})
            if r["exit"] == 0:
                ops["emboss"]["placement_face"] = face
                break
    # repair / deep_repair on the already-repaired owner output
    for op, extra in (("repair", []), ("deep_repair", ["--deep"])):
        d = cell_root / op
        d.mkdir(parents=True, exist_ok=True)
        rp, outp = d / "repair.json", d / "out.stl"
        for p in (rp, outp):
            if p.exists():
                p.unlink()
        r = run_cmd([F, "repair", src, *extra, "--json", rp, "-o", outp], 420)
        rep = load_json(rp) or {}
        cm = check_mesh(outp)
        ops[op] = {
            "exit": r["exit"], "wall_s": r["wall_s"],
            "classification": "success" if r["exit"] == 0 else ("honest_fail" if r["exit"] == 1 else "error"),
            "verdict": rep.get("verdict"), "watertight": result_field(rep, "watertight"),
            "issues_remaining": result_field(rep, "issues_remaining"),
            "strict_out": strict_ok(cm) if outp.is_file() else None,
            "deep": rep.get("deep"),
        }
    run_ops = [o for o in ("simplify", "hollow", "cut", "settle", "emboss") if o in ops]
    # Non-strict-but-core-valid outputs are never silently waived: each one is
    # listed here with its inverted-shell count and kind. A hollow solid's
    # cavity shell(s) are negative-volume by construction (at most the input
    # shell count). Anything else is recorded as an open observation (FINDINGS).
    strict_exceptions = []
    for o in run_ops:
        rec = ops[o]
        if rec["core_strict"] and not rec["strict"]:
            inv = rec.get("inverted_shells")
            if o == "hollow" and isinstance(inv, int) and inv <= src_shells:
                strict_exceptions.append({
                    "op": o, "inverted_shells": inv, "kind": "cavity_shells_expected",
                    "note": f"hollow solid: inner cavity shell(s) negative by construction (input shells={src_shells})"})
            else:
                strict_exceptions.append({
                    "op": o, "inverted_shells": inv, "kind": "inverted_shells_recorded",
                    "note": f"not strict per VERIFICATION §1.2 (inverted_shells={inv}); see round2/FINDINGS.md"})
    checks = {
        "input_strict_watertight": strict_ok(cm_src),
        "all_run_ops_success": all(ops[o]["exit"] == 0 for o in run_ops),
        "all_run_ops_core_strict": all(ops[o]["core_strict"] for o in run_ops),
        "repair_clean_noop": ops["repair"]["exit"] == 0 and (ops["repair"].get("issues_remaining") in (0, None)),
        "deep_repair_clean_noop": ops["deep_repair"]["exit"] == 0
                                  and (ops["deep_repair"].get("issues_remaining") in (0, None)),
    }
    if "emboss" in ops:
        checks["emboss_success_strict"] = ops["emboss"]["exit"] == 0 and ops["emboss"]["strict"]
    return {"ok": all(checks.values()), "checks": checks, "input": str(src),
            "input_shells": src_shells,
            "input_check_mesh": {k: cm_src.get(k) for k in ("triangles", "watertight", "signed_volume",
                                                            "boundary_edges", "non_manifold_edges",
                                                            "duplicate_faces", "inverted_shells")},
            "strict_exceptions": strict_exceptions, "emboss_attempts": emboss_attempts,
            "ops": ops}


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
        rec[name] = {"exit": r["exit"], "wall_s": r["wall_s"], "tail": (r["stdout"] + r["stderr"])[-600:]}
    docs = load_json(logs / "check_docs.json") or {}
    spdx = load_json(logs / "check_spdx.json") or {}
    test_tail = rec["test"]["tail"]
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
    ("deep_owner", step_deep_owner),
    ("deep_owner_repeat", step_deep_owner_repeat),
    ("deep_max_time_1", step_deep_max_time_1),
    ("sigint_cancel", step_sigint_cancel),
    ("matrix", step_matrix),
    ("owner_ops", step_owner_ops),
    ("checks", step_checks),
]


def main():
    global F, SCRATCH, OWNER
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--owner", default=str(OWNER),
                    help="input mesh (default: the owner scratch copy; override for gate self-tests)")
    args = ap.parse_args()
    F = Path(args.fettle_bin)
    OWNER = Path(args.owner)
    out = Path(args.out)
    if not out.is_absolute():
        out = (ROOT / out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    ctx = {"out": out, "scratch": SCRATCH, "state": {}}
    gate_path = out / "gate.json"
    gate = {"schema": "fettle.verify.phase3_fix7_gate/1", "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
            "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                                   capture_output=True, text=True).stdout.strip(),
            "fettle_sha256": sha256_file(F) if F.is_file() else None,
            "owner_sha256": sha256_file(OWNER) if OWNER.is_file() else None,
            "owner_bytes": OWNER.stat().st_size if OWNER.is_file() else None,
            "steps": {}}
    pre = {
        "git_status": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                     capture_output=True, text=True).stdout,
    }
    gate["git_status_at_start"] = pre["git_status"]

    def save():
        gate["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
        gate["passed"] = bool(gate["steps"]) and all(v.get("ok") for v in gate["steps"].values())
        tmp = gate_path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(gate, indent=1, default=str) + "\n")
        os.replace(tmp, gate_path)

    want = [s for s in STEPS if (not args.only or s[0] in args.only) and s[0] not in args.skip]
    if not OWNER.is_file():
        gate["steps"]["owner_fixture"] = {"ok": False, "reason": f"owner scratch copy missing: {OWNER}"}
        save()
        print("FAIL owner fixture missing:", OWNER)
        return 2
    for name, fn in want:
        t0 = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:  # keep going, record the failure honestly
            res = {"ok": False, "exception": f"{type(e).__name__}: {e}"}
        res["elapsed_s"] = round(time.monotonic() - t0, 2)
        gate["steps"][name] = res
        save()
        bad = [k for k, v in (res.get("checks") or {}).items() if not v]
        print(f"{'PASS' if res.get('ok') else 'FAIL'} {name} ({res['elapsed_s']}s)"
              + (f" failed={bad}" if bad else ""), flush=True)
        ex = res.get("strict_exceptions")
        if ex:
            print(f"  NOTE {name}: recorded non-strict outputs: "
                  + "; ".join(f"{e['op']}:{e['kind']}(inverted_shells={e['inverted_shells']})" for e in ex),
                  flush=True)
        tg = res.get("targets")
        if tg and not tg.get("wall_le_target_2s", True):
            print(f"  NOTE {name}: target missed: wall_s={tg.get('wall_s')} > target {tg.get('target_wall_s')} "
                  f"(rounds={tg.get('rounds')})", flush=True)
    save()
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
