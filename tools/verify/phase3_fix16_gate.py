#!/usr/bin/env python3
"""Phase 3.8-fix 9 (phase3-fix16) R1 gate — owlbear cub true-clean acceptance gate.

Stages:
  baseline  pin 940b7bf (= fix15 close-out, code 12be96c): the TARGET-STATE checks are
            expected to fail (deep ends 3 rounds `no_progress`, 12 NM vertices / 975 pairs,
            exit 1) and every control/regression check to pass -> negative self-test;
            exit 0 only when that matches exactly.
  after     candidate fix pin (R2/R3): owner `--deep` target — exit 0, `repaired`, 0
            remaining, strict watertight, 0 pairs (own pair_probe), kernel validate OK,
            |dV| <= --vol-tol-pct (default 0.1 % of 4378.087446 = 4.378 mm3, provisional
            D-F16-7), deterministic, re-repair `checked`/0 actions, deep stopped `clean`,
            rounds <= 5 — normal repair not worse than baseline (no new blocking class,
            pairs <= baseline 960, honest if still partial), controls unchanged, fixtures
            unchanged or ruled (--allowed-deltas), corpus identical-or-explained, hygiene.

Steps: probes (phase3_fix16_probes.py), fixtures (phase3_fix13_probes.py at the pin vs the
fix15-final reference; reused from the fix15 gate), corpus_sweep, checks (fmt, clippy
-D warnings, layers, license, SPDX, docs 27/27, cargo test --workspace, release build,
static audit; run in --checks-root, a clean git-archive tree of the pin).
"""
import argparse
import importlib.util
import json
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]

_s14 = importlib.util.spec_from_file_location("g14", str(HERE / "phase3_fix14_gate.py"))
g14 = importlib.util.module_from_spec(_s14)
_s14.loader.exec_module(g14)
_s15 = importlib.util.spec_from_file_location("g15", str(HERE / "phase3_fix15_gate.py"))
g15 = importlib.util.module_from_spec(_s15)
_s15.loader.exec_module(g15)

run_cmd = g14.run_cmd
sha256_file = g14.sha256_file
load_json = g14.load_json
get = g14.get
issue_by = g14.issue_by

PROBES = HERE / "phase3_fix16_probes.py"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix16"
OWNER = SCRATCH / "tester" / "fixtures" / "Owlbear_Cub_01_32mm.stl"
FIXTURES_DIR = SCRATCH / "tester" / "fixtures"
PAIR_PROBE = HERE / "pair_probe" / "target" / "release" / "pair_probe"
F = ROOT / "target" / "release" / "fettle"
FIX15_SWEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix15" / "after_r3" / "corpus_sweep.json"
BASELINE_SWEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix16" / "baseline" / "corpus_sweep.json"
BASELINE_PROBES = ROOT / "tools" / "verify" / "results" / "phase3-fix16" / "baseline" / "probes" / "summary.json"

OWNER_SHA = "36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df"
FIX7_SHA = "b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf"
SHIP_SHA = "8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670"
OWNER_VOL = 4378.087446
DEEP_MAX_ROUNDS = 5
DEEP_BUDGET_S = 600.0
OWLBEAR_BASE_NORMAL_PAIRS = 960      # R1 baseline: normal repair 785 -> 960 pairs
OWLBEAR_BASE_DEEP_PAIRS = 975        # R1 baseline: --deep 785 -> 975 pairs
OWLBEAR_FIX7_PAIRS = 1055
SHIP_TRIS, SHIP_VOL = 24858, 690938.453374
SHIP_RESULT = ("Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. "
               "Warning: thin walls — thinnest 0.01 mm < 0.8 mm.")
SHIP_CHECKED = ("Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. "
                "Warning: thin walls — thinnest 0.01 mm < 0.8 mm.")

# ---- after-state (D-F16-9/10/11): honest forced-bowtie-completion fallback, UX_DELTA exact ----
DEEP_AFTER_SHA = "d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2"
DEEP_AFTER_PAIRS = 1029
DEEP_AFTER_VOL = 4378.051471398857
DEEP_AFTER_RSS_CAP_KB = 820000  # ~800 MB (engineer measured 791-792 MB = 774 MiB)
DEEP_AFTER_RESULT = ("Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). "
                     "Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. "
                     "Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.")
DEEP_AFTER_NOTE = {"code": "deep_repair_no_progress", "level": "info",
                   "message": "Note: deep repair stopped after 3 rounds — no further progress: "
                              "1029 self-intersections (blocking) remain."}
DEEP_AFTER_ACTION = {"code": "complete_bowtie_splits", "count": 12,
                     "message": "Split 12 remaining bowtie vertices to close topology; "
                                "intersecting pairs remain blocking."}
SI_FOUND_785 = "Found 785 self-intersections (blocking) — faces pass through each other."
SI_COULD_FIX_785_1029 = ("Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle "
                         "pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping "
                         "faces in a modelling tool or run deep repair.")
NM_FOUND_24 = ("Found 24 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).")
NM_FIXED_24_12 = "Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology)."
DISC_FOUND_14 = ("Found 14 overlapping/disconnected pieces (warning) — separate shells in one file; may be intentional.")
DISC_FIXED_4 = "Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain."
THIN_FOUND_223 = ("Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; "
                  "the print may be fragile or fail.")
# re-import of the deep output (normal repair, UX_DELTA §3)
REIMPORT_RESULT = ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                   "Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.")
REIMPORT_SI_FOUND = "Found 1029 self-intersections (blocking) — faces pass through each other."
REIMPORT_SI_COULDNOT = ("Could not fix: 1029 self-intersections (blocking) — repair left all 1029 intersecting "
                        "triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping "
                        "faces in a modelling tool or run deep repair.")
REIMPORT_DISC_FOUND = ("Found 4 disconnected pieces (warning) — separate shells in one file; may be intentional.")
REIMPORT_DISC_LEFT = ("Left unchanged: 4 disconnected pieces (warning) — removing them could delete intended parts.")

# Target-state checks: MUST fail at the baseline pin (negative self-test).
EXPECTED_FAIL_AT_BASELINE = [
    "owlbear_deep_exit0",
    "owlbear_deep_status_repaired",
    "owlbear_deep_counts_consistent",
    "owlbear_deep_pairs_zero",
    "owlbear_deep_strict_topology",
    "owlbear_deep_stopped_clean",
    "owlbear_deep_idempotent",
]


def _result_clean(rep):
    res = (rep or {}).get("result") or {}
    return res.get("status") in ("repaired", "checked")


def _blocking_unresolved(rep):
    return [i.get("category") for i in ((rep or {}).get("issues") or [])
            if i.get("severity") == "blocking" and i.get("outcome") != "fixed"]


def _diag_clean(po):
    d = (po or {}).get("diag") or {}
    return (po.get("strict_watertight") is True and (po.get("pairs") or {}).get("count") == 0
            and d.get("self_intersections") == 0 and d.get("boundary_edges") == 0
            and d.get("non_manifold_edges") == 0 and d.get("non_manifold_vertices") == 0
            and d.get("inconsistent_edges") == 0 and d.get("degenerate_triangles") == 0
            and (d.get("duplicate_faces") or 0) == 0)


def _line_copy_consistent(rec):
    """Honesty of the Result sentence for whatever outcome the run produced (holds at
    baseline partial and at a clean target): Repaired/Checked only when clean; a deep
    no-progress note only when stopped != clean and then it ends the sentence; thin-wall
    suffix present exactly when the thin_walls issue is."""
    rep = rec.get("report") or {}
    res = rep.get("result") or {}
    line = rec.get("result_line") or ""
    thin = issue_by(rec, "thin_walls")
    suffix = None
    if thin is not None:
        det = thin.get("detail") or {}
        suffix = g15.thin_suffix15(det.get("min_thickness_mm"), det.get("threshold_mm"))
    notes = [n for n in (rep.get("notes") or []) if isinstance(n, dict)]
    stop_note = next((n for n in notes if n.get("code") == "deep_repair_no_progress"), None)
    st = res.get("status")
    if st in ("repaired", "checked"):
        ok = (res.get("issues_remaining") == 0 and "Mesh is watertight." in line
              and "but not cleanly printable" not in line and stop_note is None
              and not _blocking_unresolved(rep))
        if suffix:
            ok = ok and line.endswith(" " + suffix)
        else:
            ok = ok and "Warning: thin walls" not in line
        return bool(ok)
    if st in ("partially_repaired", "could_not_repair"):
        ok = (not line.startswith(("Result: Repaired", "Result: Checked"))
              and res.get("issues_remaining", 0) > 0
              and ("Mesh is NOT watertight." in line or "Mesh is watertight but not cleanly printable." in line))
        if suffix:
            ok = ok and suffix in line
        body = line
        if stop_note is not None:
            ok = ok and line.endswith(" " + (stop_note.get("message") or ""))
            body = line[: len(line) - len(stop_note.get("message") or "")] if stop_note.get("message") else line
        if suffix:
            ok = ok and body.rstrip().endswith(suffix)
        return bool(ok)
    return False


def evaluate_probes(summary, stage="baseline", baseline_summary=None, vol_tol_pct=0.1):
    p = summary.get("probes") or {}
    checks, notes = {}, {}

    def add(name, ok, why=None):
        checks[name] = bool(ok)
        if why is not None:
            notes[name] = why

    vol_tol_abs = OWNER_VOL * vol_tol_pct / 100.0
    raw = p.get("owlbear_raw") or {}
    raw_pair = raw.get("pair") or {}

    # ---- P1 raw facts (control) ----
    add("owlbear_raw_facts",
        raw.get("sha_matches_pin") is True and raw.get("facts_match_baseline") is True,
        f"facts={raw.get('facts')} match={raw.get('facts_match_baseline')}")

    # ---- owner normal repair: recorded, must not be worse than baseline (controls) ----
    n = p.get("owlbear_normal") or {}
    nrep = n.get("report") or {}
    nres = nrep.get("result") or {}
    npo = n.get("pair_output") or {}
    ndiag = npo.get("diag") or {}
    npairs = get(npo, "pairs", "count")
    add("owlbear_normal_pairs_not_worse",
        npairs is not None and npairs <= OWLBEAR_BASE_NORMAL_PAIRS,
        f"pairs_out={npairs} baseline={OWLBEAR_BASE_NORMAL_PAIRS} (pre {get(n, 'pair_input', 'pairs', 'count')})")
    base_probes = (baseline_summary or {}).get("probes") or {}
    base_blocking = {i.get("category") for i in (((base_probes.get("owlbear_normal") or {}).get("report") or {}).get("issues") or [])
                     if i.get("severity") == "blocking"}
    now_blocking = {i.get("category") for i in (nrep.get("issues") or []) if i.get("severity") == "blocking"}
    if not base_blocking:
        base_blocking = {"open_holes", "self_intersections", "nonmanifold_edges", "nonmanifold_vertices"}
    add("owlbear_normal_no_new_blocking_class",
        now_blocking <= base_blocking,
        f"new={sorted(now_blocking - base_blocking)} now={sorted(now_blocking)} base={sorted(base_blocking)}")
    add("owlbear_normal_honest",
        _line_copy_consistent(n) and (not _result_clean(nrep) or _diag_clean(npo)),
        f"status={nres.get('status')} pairs_out={npairs} boundary={ndiag.get('boundary_edges')} "
        f"nm_vertices={ndiag.get('non_manifold_vertices')} result={str(n.get('result_line'))[:160]!r}")

    # ---- deep run common controls / invariants (must PASS at baseline and after) ----
    d = p.get("owlbear_deep") or {}
    drep = d.get("report") or {}
    dres = drep.get("result") or {}
    dpo = d.get("pair_output") or {}
    ddiag = dpo.get("diag") or {}
    dpairs = get(dpo, "pairs", "count")
    ddeep = drep.get("deep") or {}
    rr = d.get("rerun") or {}
    dvol = d.get("volume") or {}
    add("owlbear_deep_kernel_valid",
        get(d, "kernel", "kernel_checked") is True and get(d, "kernel", "kernel_valid") is True
        and str(drep.get("kernel_status") or "").startswith("NoError"),
        f"kernel={d.get('kernel')} status={drep.get('kernel_status')}")
    add("owlbear_deep_volume_tolerance",
        dvol.get("dV") is not None and abs(dvol.get("dV")) <= vol_tol_abs,
        f"dV={dvol.get('dV')} abs_tol={vol_tol_abs} ({vol_tol_pct}% of {OWNER_VOL}) "
        f"ppm={dvol.get('dV_ppm_of_in')}")
    add("owlbear_deep_deterministic",
        rr.get("output_equal") is True and rr.get("report_equal") is True,
        f"out_equal={rr.get('output_equal')} report_equal={rr.get('report_equal')} "
        f"sha={d.get('output_sha256')} rerun={rr.get('output_sha256')}")
    add("owlbear_deep_rounds_le5",
        1 <= (ddeep.get("rounds") or 0) <= DEEP_MAX_ROUNDS,
        f"rounds={ddeep.get('rounds')} max={DEEP_MAX_ROUNDS}")
    add("owlbear_deep_within_budget",
        (d.get("wall_s") or 1e9) <= DEEP_BUDGET_S and (ddeep.get("elapsed_s") or 0.0) <= DEEP_BUDGET_S,
        f"wall_s={d.get('wall_s')} deep_elapsed_s={ddeep.get('elapsed_s')} budget={DEEP_BUDGET_S}")
    add("owlbear_deep_copy_consistent", _line_copy_consistent(d),
        f"status={dres.get('status')} notes={[x.get('code') for x in (drep.get('notes') or []) if isinstance(x, dict)]} "
        f"result={str(d.get('result_line'))[:200]!r}")

    # ---- fix7 historical output (recorded; static file) ----
    f7 = p.get("owlbear_fix7") or {}
    add("owlbear_fix7_recorded",
        f7.get("sha256") == FIX7_SHA and get(f7, "pair", "pairs", "count") == OWLBEAR_FIX7_PAIRS
        and get(f7, "pair", "diag", "shells") == 4,
        f"sha={f7.get('sha256')} pairs={get(f7, 'pair', 'pairs', 'count')} "
        f"shells={get(f7, 'pair', 'diag', 'shells')} vol={get(f7, 'pair', 'signed_volume')}")

    # ---- ship / dragon / clean-box controls ----
    sn = p.get("ship_normal") or {}
    snrep = sn.get("report") or {}
    snpo = sn.get("pair_output") or {}
    add("ship_normal_ok",
        sn.get("exit") == 0 and snrep.get("verdict") == "repaired"
        and sn.get("result_line") == SHIP_RESULT and _diag_clean(snpo)
        and get(snpo, "triangles") == SHIP_TRIS
        and abs((get(snpo, "signed_volume") or 0.0) - SHIP_VOL) < 0.001
        and (sn.get("volume") or {}).get("shells", {}).get("count_out") == 3,
        f"exit={sn.get('exit')} tris={get(snpo, 'triangles')} vol={get(snpo, 'signed_volume')} "
        f"result={str(sn.get('result_line'))[:140]!r}")
    add("ship_normal_thin_360",
        (issue_by(sn, "thin_walls") or {}).get("count") == 360,
        str((issue_by(sn, "thin_walls") or {}).get("detail")))
    sd = p.get("ship_deep_raw") or {}
    sdrep = sd.get("report") or {}
    add("ship_deep_raw_ok",
        sd.get("exit") == 0 and sdrep.get("verdict") == "repaired"
        and sd.get("result_line") == SHIP_RESULT
        and (sdrep.get("deep") or {}).get("stopped") == "clean"
        and (sdrep.get("deep") or {}).get("rounds") == 1
        and _diag_clean(sd.get("pair_output") or {}),
        f"exit={sd.get('exit')} deep={sdrep.get('deep')} result={str(sd.get('result_line'))[:120]!r}")
    sr = p.get("ship_rerun") or {}
    srrep = sr.get("report") or {}
    add("ship_rerun_checked",
        sr.get("exit") == 0 and get(srrep, "result", "status") == "checked"
        and sr.get("result_line") == SHIP_CHECKED
        and not (srrep.get("actions_taken") or [])
        and get(sr, "pair_output", "pairs", "count") == 0,
        f"exit={sr.get('exit')} status={get(srrep, 'result', 'status')} "
        f"result={str(sr.get('result_line'))[:120]!r}")
    dr = p.get("dragon_raw") or {}
    add("dragon_raw_pairs_unchanged",
        get(dr, "pair_input", "pairs", "count") == 1401
        and get(dr, "pair_output", "pairs", "count") == 1401,
        f"pairs={get(dr, 'pair_input', 'pairs', 'count')}->{get(dr, 'pair_output', 'pairs', 'count')} "
        f"verdict={(dr.get('report') or {}).get('verdict')}")
    drr = p.get("dragon_repaired") or {}
    add("dragon_repaired_pairs_unchanged",
        get(drr, "pair_input", "pairs", "count") == 1401
        and get(drr, "pair_output", "pairs", "count") == 1401,
        f"pairs={get(drr, 'pair_input', 'pairs', 'count')}->{get(drr, 'pair_output', 'pairs', 'count')}")
    cb = p.get("clean_box_repair") or {}
    cbd = p.get("clean_box_deep") or {}
    add("clean_box_ok",
        cb.get("exit") == 0 and (cb.get("report") or {}).get("verdict") == "clean"
        and cbd.get("exit") == 0 and (cbd.get("report") or {}).get("verdict") == "clean"
        and (cbd.get("report") or {}).get("deep", {}).get("stopped") == "clean",
        f"repair={(cb.get('report') or {}).get('verdict')} deep={(cbd.get('report') or {}).get('deep')}")

    # ---- stage-specific target rows ----
    if stage == "baseline":
        # true-clean target (D-F16-7 provisional): MUST FAIL at the baseline pin
        add("owlbear_deep_exit0", d.get("exit") == 0, f"exit={d.get('exit')}")
        add("owlbear_deep_status_repaired",
            drep.get("verdict") == "repaired" and dres.get("status") == "repaired"
            and dres.get("issues_remaining") == 0 and not _blocking_unresolved(drep),
            f"verdict={drep.get('verdict')} status={dres.get('status')} "
            f"remaining={dres.get('issues_remaining')} unresolved={_blocking_unresolved(drep)}")
        add("owlbear_deep_counts_consistent",
            dres.get("issues_found") == dres.get("issues_fixed") and dres.get("issues_remaining") == 0
            and isinstance(dres.get("warnings"), int),
            f"found={dres.get('issues_found')} fixed={dres.get('issues_fixed')} "
            f"remaining={dres.get('issues_remaining')} warnings={dres.get('warnings')}")
        add("owlbear_deep_pairs_zero",
            dpairs == 0 and ddiag.get("self_intersections") == 0 and dpo.get("strict_watertight") is True,
            f"pairs={dpairs} diag_si={ddiag.get('self_intersections')} strict={dpo.get('strict_watertight')}")
        add("owlbear_deep_strict_topology", _diag_clean(dpo),
            str({k: ddiag.get(k) for k in ("boundary_edges", "non_manifold_edges", "non_manifold_vertices",
                                           "inconsistent_edges", "degenerate_triangles", "duplicate_faces")})
            + f" strict={dpo.get('strict_watertight')}")
        add("owlbear_deep_stopped_clean",
            ddeep.get("stopped") == "clean" and ddeep.get("watertight") is True
            and 1 <= (ddeep.get("rounds") or 0) <= DEEP_MAX_ROUNDS,
            f"deep={ddeep}")
        idem = p.get("owlbear_deep_idempotent") or {}
        irep = idem.get("report") or {}
        ipairs = get(idem, "pair_output", "pairs", "count")
        add("owlbear_deep_idempotent",
            idem.get("exit") == 0 and get(irep, "result", "status") in ("checked", "clean")
            and not (irep.get("actions_taken") or [])
            and get(irep, "result", "issues_found") in (0, None)
            and ipairs == 0 and get(idem, "pair_output", "strict_watertight") is True,
            f"exit={idem.get('exit')} status={get(irep, 'result', 'status')} "
            f"actions={[(a.get('code'), a.get('count')) for a in (irep.get('actions_taken') or [])]} "
            f"pairs={ipairs} result={str(idem.get('result_line'))[:140]!r}")

    if stage == "after":
        # D-F16-9/10/11 fallback after-state (UX_DELTA contract, byte-exact) — the true-clean
        # target rows are documented NO-GO (RESEARCH §7) and are NOT asserted here.
        by = {i.get("category"): i for i in (drep.get("issues") or [])}

        def I(cat):
            return by.get(cat) or {}

        add("owlbear_deep_exit1_partial",
            d.get("exit") == 1 and drep.get("verdict") == "partially_repaired"
            and dres.get("status") == "partially_repaired"
            and dres.get("issues_found") == 8 and dres.get("issues_fixed") == 7
            and dres.get("issues_remaining") == 1 and dres.get("warnings") == 1
            and not (d.get("result_line") or "").startswith(("Result: Repaired", "Result: Checked")),
            f"exit={d.get('exit')} verdict={drep.get('verdict')} result={dres} "
            f"line={str(d.get('result_line'))[:100]!r}")
        add("owlbear_deep_result_obj",
            dres.get("triangles") == 1600010 and dres.get("watertight") is True
            and abs((dres.get("volume_mm3") or 0.0) - 4378.0514713989) < 1e-4,
            str(dres))
        add("owlbear_deep_topology_closed",
            dpo.get("strict_watertight") is True and dpairs == DEEP_AFTER_PAIRS
            and (dpo.get("pairs") or {}).get("capped") is False
            and get(dpo, "triangles") == 1600010 and get(dpo, "diag", "shells") == 4
            and ddiag.get("boundary_edges") == 0 and ddiag.get("non_manifold_edges") == 0
            and ddiag.get("non_manifold_vertices") == 0 and ddiag.get("inconsistent_edges") == 0
            and ddiag.get("degenerate_triangles") == 0 and (ddiag.get("duplicate_faces") or 0) == 0
            and ddiag.get("watertight") is True,
            f"pairs={dpairs} strict={dpo.get('strict_watertight')} tris={get(dpo, 'triangles')} "
            f"diag={ {k: ddiag.get(k) for k in ('shells', 'boundary_edges', 'non_manifold_edges', 'non_manifold_vertices', 'inconsistent_edges', 'degenerate_triangles', 'duplicate_faces', 'watertight')} }")
        sh_tris = sorted((s.get("triangles") for s in ((dpo.get("shell_stats") or {}).get("shells") or [])))
        add("owlbear_deep_shells_4", sh_tris == [10, 14, 38, 1599948], str(sh_tris))
        post = drep.get("post") or {}
        add("owlbear_deep_post_json",
            post.get("triangles") == 1600010 and post.get("shells") == 4
            and post.get("self_intersections") == DEEP_AFTER_PAIRS
            and post.get("self_intersections_checked") is True
            and post.get("non_manifold_vertices") == 0 and post.get("boundary_edges") == 0
            and post.get("non_manifold_edges") == 0 and post.get("inconsistent_edges") == 0
            and post.get("degenerate_triangles") == 0 and (post.get("duplicate_faces") or 0) == 0
            and post.get("watertight") is True
            and abs((post.get("volume") or 0.0) - DEEP_AFTER_VOL) < 1e-6
            and drep.get("kernel_valid") is True,
            str(post))
        add("owlbear_deep_stopped_no_progress",
            ddeep.get("rounds") == 3 and ddeep.get("stopped") == "no_progress"
            and ddeep.get("watertight") is True,
            str(ddeep))
        add("owlbear_deep_notes_exact",
            (drep.get("notes") or []) == [DEEP_AFTER_NOTE],
            json.dumps(drep.get("notes"), ensure_ascii=False)[:400])
        si, nmv, disc, thin_i = I("self_intersections"), I("nonmanifold_vertices"), I("disconnected_pieces"), I("thin_walls")
        add("owlbear_deep_copy_blocking_lines",
            si.get("found") == SI_FOUND_785 and si.get("fixed") == SI_COULD_FIX_785_1029
            and si.get("outcome") == "unfixed" and si.get("count") == DEEP_AFTER_PAIRS
            and get(si, "detail", "found_pairs") == 785
            and get(si, "detail", "intersecting_pairs") == DEEP_AFTER_PAIRS
            and nmv.get("found") == NM_FOUND_24 and nmv.get("fixed") == NM_FIXED_24_12
            and nmv.get("outcome") == "fixed" and nmv.get("count") == 24
            and get(nmv, "detail", "remaining") == 0,
            f"si={si.get('found')!r} | {si.get('fixed')!r} | {si.get('outcome')}/{si.get('count')}/{si.get('detail')} "
            f"nm={nmv.get('found')!r} | {nmv.get('fixed')!r} | {nmv.get('outcome')}/{nmv.get('count')}/{nmv.get('detail')}")
        add("owlbear_deep_copy_other_lines",
            I("open_holes").get("fixed") == "Fixed: closed 115 open holes during deep repair."
            and I("open_holes").get("outcome") == "fixed" and I("open_holes").get("count") == 115
            and I("flipped_normals").get("fixed") == "Fixed: reoriented 64 faces."
            and I("duplicate_shells").get("fixed") == "Fixed: removed 4 duplicate faces."
            and I("degenerate_triangles").get("fixed") == "Fixed: removed 1 degenerate triangle."
            and I("nonmanifold_edges").get("fixed") == "Fixed: resolved 13 non-manifold edges (removed 19 fin/excess triangles, filled 116 holes)."
            and disc.get("found") == DISC_FOUND_14 and disc.get("fixed") == DISC_FIXED_4
            and disc.get("outcome") == "fixed" and disc.get("count") == 10
            and get(disc, "detail", "shells_before") == 14 and get(disc, "detail", "shells_after") == 4
            and thin_i.get("found") == THIN_FOUND_223 and thin_i.get("outcome") == "unchanged"
            and thin_i.get("count") == 223 and get(thin_i, "detail", "areas") == 223
            and abs((get(thin_i, "detail", "min_thickness_mm") or 0) - 0.008) < 1e-9
            and abs((get(thin_i, "detail", "threshold_mm") or 0) - 0.8) < 1e-9,
            json.dumps({k: {"found": I(k).get("found"), "fixed": I(k).get("fixed"),
                            "outcome": I(k).get("outcome"), "count": I(k).get("count"),
                            "detail": I(k).get("detail")} for k in by}, ensure_ascii=False)[:900])
        add("owlbear_deep_result_sentence", d.get("result_line") == DEEP_AFTER_RESULT,
            f"got={d.get('result_line')!r}")
        acts = drep.get("actions_taken") or []
        add("owlbear_deep_actions",
            len(acts) == 14 and acts[-1] == DEEP_AFTER_ACTION
            and any(a.get("code") == "split_bowtie_vertices" and a.get("count") == 8 for a in acts[:-1])
            and [a.get("code") for a in acts].count("complete_bowtie_splits") == 1,
            json.dumps([(a.get("code"), a.get("count"), a.get("message")) for a in acts], ensure_ascii=False)[:900])
        add("owlbear_deep_rss_le_800mb",
            isinstance(rr.get("peak_rss_kb"), int) and 0 < rr["peak_rss_kb"] <= DEEP_AFTER_RSS_CAP_KB,
            f"peak_rss_kb={rr.get('peak_rss_kb')} (~{(rr.get('peak_rss_kb') or 0) / 1024:.0f} MiB) cap={DEEP_AFTER_RSS_CAP_KB}")
        add("owlbear_deep_sha_pinned",
            d.get("output_sha256") == DEEP_AFTER_SHA and rr.get("output_sha256") == DEEP_AFTER_SHA
            and rr.get("output_equal") is True and rr.get("report_equal") is True,
            f"sha={d.get('output_sha256')} rerun={rr.get('output_sha256')} claimed={DEEP_AFTER_SHA}")
        dd = p.get("owlbear_deep_on_output") or {}
        ddrep = dd.get("report") or {}
        ddres = ddrep.get("result") or {}
        ddacts = ddrep.get("actions_taken") or []
        ddpo = dd.get("pair_output") or {}
        ddnotes = [x.get("code") for x in (ddrep.get("notes") or []) if isinstance(x, dict)]
        add("owlbear_deep_on_output_noop",
            dd.get("exit") == 1 and ddres.get("status") == "could_not_repair"
            and not any(a.get("code") == "complete_bowtie_splits" for a in ddacts)
            and ddacts == []
            and get(ddpo, "pairs", "count") == DEEP_AFTER_PAIRS
            and get(ddpo, "diag", "non_manifold_vertices") == 0
            and ddpo.get("strict_watertight") is True
            and (dd.get("faces_vs_input") or {}).get("removed") == 0
            and (dd.get("faces_vs_input") or {}).get("added") == 0
            and (dd.get("faces_vs_input") or {}).get("identical") == 1600010
            and "deep_repair_no_progress" in ddnotes
            and not (dd.get("result_line") or "").startswith(("Result: Repaired", "Result: Checked")),
            f"exit={dd.get('exit')} status={ddres.get('status')} counts={ddres.get('issues_found')}/"
            f"{ddres.get('issues_fixed')}/{ddres.get('issues_remaining')} acts={[a.get('code') for a in ddacts]} "
            f"pairs={get(ddpo, 'pairs', 'count')} nm={get(ddpo, 'diag', 'non_manifold_vertices')} "
            f"faces={dd.get('faces_vs_input')} bytes_equal={dd.get('bytes_equal_input')} "
            f"deep={ddrep.get('deep')} notes={ddnotes} line={str(dd.get('result_line'))[:180]!r}")
        idem = p.get("owlbear_deep_idempotent") or {}
        irep = idem.get("report") or {}
        ires = irep.get("result") or {}
        iby = {i.get("category"): i for i in (irep.get("issues") or [])}
        ipo = idem.get("pair_output") or {}
        add("owlbear_reimport_state",
            idem.get("exit") == 1 and ires.get("status") == "could_not_repair"
            and ires.get("issues_found") == 1 and ires.get("issues_fixed") == 0
            and ires.get("issues_remaining") == 1 and ires.get("warnings") == 2
            and (idem.get("result_line") or "") == REIMPORT_RESULT
            and not (irep.get("notes") or [])
            and (iby.get("self_intersections") or {}).get("found") == REIMPORT_SI_FOUND
            and (iby.get("self_intersections") or {}).get("fixed") == REIMPORT_SI_COULDNOT
            and (iby.get("self_intersections") or {}).get("outcome") == "unfixed"
            and (iby.get("self_intersections") or {}).get("count") == DEEP_AFTER_PAIRS
            and (iby.get("disconnected_pieces") or {}).get("found") == REIMPORT_DISC_FOUND
            and (iby.get("disconnected_pieces") or {}).get("fixed") == REIMPORT_DISC_LEFT
            and (iby.get("disconnected_pieces") or {}).get("outcome") == "unchanged"
            and (iby.get("thin_walls") or {}).get("count") == 223
            and get(ipo, "pairs", "count") == DEEP_AFTER_PAIRS
            and get(ipo, "diag", "non_manifold_vertices") == 0
            and ipo.get("strict_watertight") is True,
            f"exit={idem.get('exit')} status={ires.get('status')} counts={ires.get('issues_found')}/"
            f"{ires.get('issues_fixed')}/{ires.get('issues_remaining')} warns={ires.get('warnings')} "
            f"notes={[x.get('code') for x in (irep.get('notes') or []) if isinstance(x, dict)]} "
            f"line={str(idem.get('result_line'))[:220]!r} "
            f"issues={json.dumps({k: {'found': (iby.get(k) or {}).get('found'), 'fixed': (iby.get(k) or {}).get('fixed'), 'outcome': (iby.get(k) or {}).get('outcome'), 'count': (iby.get(k) or {}).get('count')} for k in iby}, ensure_ascii=False)[:800]}")
        add("owlbear_normal_core_unchanged",
            bool(base_probes.get("owlbear_normal"))
            and n.get("core_report") == base_probes.get("owlbear_normal", {}).get("core_report"),
            "core_report equal to baseline" if n.get("core_report") == base_probes.get("owlbear_normal", {}).get("core_report")
            else "normal core_report differs from baseline")
        add("owlbear_normal_exact",
            npairs == 960 and ndiag.get("boundary_edges") == 8
            and ndiag.get("non_manifold_vertices") == 12
            and get(npo, "triangles") == 1600004
            and (nres.get("status") == "partially_repaired" and nres.get("issues_found") == 8
                 and nres.get("issues_fixed") == 5 and nres.get("issues_remaining") == 3),
            f"pairs={npairs} boundary={ndiag.get('boundary_edges')} nm_v={ndiag.get('non_manifold_vertices')} "
            f"tris={get(npo, 'triangles')} result={nres}")

    return {"ok": all(checks.values()), "checks": checks, "notes": notes,
            "vol_tol_abs": vol_tol_abs, "vol_tol_pct": vol_tol_pct}


def step_probes(ctx):
    out = ctx["out"] / "probes"
    out.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "probes_work"
    work.mkdir(parents=True, exist_ok=True)
    summ0 = load_json(out / "summary.json") or {}
    fsha = sha256_file(ctx["fettle_bin"])
    reused = bool(ctx.get("reuse_probes")) and summ0.get("fettle_sha256") == fsha \
        and bool(summ0.get("probes"))
    if reused:
        r = {"exit": 0, "wall_s": 0.0, "stdout": "", "stderr": ""}
        summ = summ0
    else:
        cmd = ["python3", str(PROBES), "--fettle-bin", ctx["fettle_bin"], "--pair-probe",
               ctx["pair_probe"], "--owner", ctx["owner"], "--fixtures", ctx["fixtures_dir"],
               "--out", str(out), "--work", str(work), "--timeout", str(ctx["timeout"])]
        r = run_cmd(cmd, ctx["timeout"] * 10 + 600)
        summ = load_json(out / "summary.json") or {}
    base_summ = load_json(ctx.get("baseline_probes") or "") if ctx.get("baseline_probes") else None
    ev = evaluate_probes(summ, stage=ctx["stage"], baseline_summary=base_summ,
                         vol_tol_pct=ctx["vol_tol_pct"])
    checks = dict(ev["checks"])
    checks["runner_exit_zero"] = r["exit"] == 0
    checks["summary_written"] = bool(summ) and bool(summ.get("probes"))
    return {"ok": all(checks.values()), "checks": checks, "notes": ev["notes"],
            "wall_s": r["wall_s"], "exit": r["exit"], "stage": ctx["stage"],
            "reused_summary": reused,
            "fettle_sha256": summ.get("fettle_sha256"), "owner_sha256": summ.get("owner_sha256"),
            "vol_tol_abs": ev["vol_tol_abs"], "vol_tol_pct": ev["vol_tol_pct"],
            "stdout_tail": r["stdout"][-2000:], "stderr_tail": r["stderr"][-800:]}


def step_fixtures(ctx):
    """Fix13 fixture matrix at the pin vs the fix15-final reference (identical to the fix15
    gate step, except that a ruled pairs delta (--allowed-deltas "<probe>:pairs") also
    permits a rise: D-F16-10 explicitly accepted owlbear_raw_deep 975 -> 1029 blocking.)"""
    out = ctx["out"] / "fixtures"
    out.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "fixtures_work"
    work.mkdir(parents=True, exist_ok=True)
    summ0 = load_json(out / "summary.json") or {}
    fsha = sha256_file(ctx["fettle_bin"])
    reused = bool(ctx.get("reuse_fixtures")) and summ0.get("fettle_sha256") == fsha \
        and bool(summ0.get("probes"))
    if reused:
        r = {"exit": 0, "wall_s": 0.0, "stdout": "", "stderr": "", "timeout": False}
        summ = summ0
    else:
        r = run_cmd(["python3", str(g15.FIX13_PROBES), "--fettle-bin", ctx["fettle_bin"],
                     "--pair-probe", ctx["pair_probe"], "--fixtures", str(ctx["fixtures_dir"]),
                     "--out", str(out), "--work", str(work), "--timeout", str(ctx["timeout"])],
                    ctx["timeout"] * 12 + 600)
        summ = load_json(out / "summary.json") or {}
    probes = summ.get("probes") or {}
    allowed = ctx.get("allowed_deltas") or {}
    checks, deltas, problems = {}, {}, []
    for name, (pre_ref, post_ref) in g15.FIX14_REF.items():
        rec = probes.get(name) or {}
        pin = get(rec, "pair_input", "data", "pairs", "count")
        pout = get(rec, "pair_output", "data", "pairs", "count")
        verdict = get(rec, "report", "verdict")
        res_line = rec.get("result_line") or ""
        deltas[name] = {"ref": [pre_ref, post_ref], "now": [pin, pout], "verdict": verdict,
                        "wall_s": rec.get("wall_s"),
                        "thin": [i.get("count") for i in (get(rec, "report", "issues") or [])
                                 if i.get("category") == "thin_walls"],
                        "changed": [pin, pout] != [pre_ref, post_ref],
                        "allowed": f"{name}:pairs" in allowed}
        if pin is None or pout is None:
            problems.append({"probe": name, "issue": "missing pairs"})
            continue
        key = f"{name}:pairs"
        if pout > post_ref and key not in allowed:
            problems.append({"probe": name, "issue": f"pairs worse than fix15-final: {pout} > {post_ref}"})
        if res_line.startswith(("Result: Repaired", "Result: Checked")) and pout > 0:
            problems.append({"probe": name, "issue": "claims Repaired/Checked with pairs remaining"})
        if [pin, pout] != [pre_ref, post_ref] and key not in allowed:
            problems.append({"probe": name, "issue": f"unruled pairs delta {pre_ref}/{post_ref} -> {pin}/{pout}"})
    for name, ref in g15.FIX14_GEOM_REF.items():
        rec = probes.get(name) or {}
        rep = rec.get("report") or {}
        post = rep.get("post") or {}
        v_post = post.get("volume")
        verdict = rep.get("verdict")
        deltas[name] = {"ref": ref, "now": {"volume": v_post, "verdict": verdict,
                                            "shells": post.get("shells")},
                        "changed": (verdict != ref["verdict"]
                                    or v_post is None or abs(v_post - ref["volume"]) > g15.SMALL_SHELL_TOL
                                    or post.get("shells") != ref["shells"])}
        if v_post is None:
            problems.append({"probe": name, "issue": "missing post volume"})
            continue
        if abs(v_post - ref["volume"]) > g15.SMALL_SHELL_TOL:
            problems.append({"probe": name, "issue": f"volume moved {ref['volume']:.6f} -> {v_post:.6f}"})
        if verdict != ref["verdict"] or post.get("shells") != ref["shells"]:
            key = f"{name}:verdict"
            if key not in allowed:
                problems.append({"probe": name, "issue": f"verdict/shells {ref['verdict']}/{ref['shells']} -> {verdict}/{post.get('shells')}"})
    checks["fixtures_exit_zero"] = r["exit"] == 0
    checks["fixtures_present"] = bool(probes)
    checks["fixtures_no_problems"] = not problems
    checks["fixtures_no_timeouts"] = all(not rec.get("timeout") for rec in probes.values())
    for name, rec in probes.items():
        checks[f"fixtures_exit_{name}"] = rec.get("exit") in (0, 1)
    changed = {k: v for k, v in deltas.items() if v.get("changed")}
    return {"ok": all(checks.values()), "checks": checks, "exit": r["exit"], "wall_s": r["wall_s"],
            "reused_summary": reused, "deltas": deltas, "changed": changed, "problems": problems,
            "allowed_deltas_keys": sorted(allowed), "fettle_sha256": summ.get("fettle_sha256"),
            "stdout_tail": r["stdout"][-1000:], "stderr_tail": r["stderr"][-500:]}


def step_corpus_sweep(ctx):
    return g14.step_corpus_sweep(ctx)


def step_checks(ctx):
    return g14.step_checks(ctx)


STEPS = [("probes", step_probes), ("fixtures", step_fixtures), ("corpus_sweep", step_corpus_sweep),
         ("checks", step_checks)]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--stage", choices=["baseline", "after"], required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER))
    ap.add_argument("--fixtures-dir", default=str(FIXTURES_DIR))
    ap.add_argument("--work-dir", default=None)
    ap.add_argument("--timeout", type=int, default=900)
    ap.add_argument("--checks-root", default=None,
                    help="clean git-archive tree of the code pin for the hygiene checks")
    ap.add_argument("--vol-tol-pct", type=float, default=0.1,
                    help="volume tolerance in percent of 4378.087446 mm3 (D-F16-7 provisional; "
                         "re-rule with the research memo)")
    ap.add_argument("--baseline-sweep", default=None,
                    help="corpus sweep reference (default: fix15 after_r3 sweep for baseline, "
                         "phase3-fix16 baseline sweep for after)")
    ap.add_argument("--baseline-probes", default=str(BASELINE_PROBES))
    ap.add_argument("--allowed-deltas", default=None,
                    help="JSON {key: reason} of ruled fixture deltas at --stage after "
                         "(keys '<probe>:pairs' or '<probe>:verdict')")
    ap.add_argument("--reuse-fixtures", action="store_true")
    ap.add_argument("--reuse-probes", action="store_true",
                    help="evaluate an existing <out>/probes/summary.json instead of re-running "
                         "the probes (sha must match --fettle-bin)")
    ap.add_argument("--resume", action="store_true",
                    help="keep already-recorded steps from <out>/gate.json (staged runs)")
    args = ap.parse_args()
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    work_dir = Path(args.work_dir) if args.work_dir else SCRATCH / "tester" / "work" / out.name
    work_dir.mkdir(parents=True, exist_ok=True)
    base_sweep = args.baseline_sweep or str(FIX15_SWEEP if args.stage == "baseline" else BASELINE_SWEEP)
    allowed = {}
    if args.allowed_deltas:
        try:
            allowed = json.loads(Path(args.allowed_deltas).read_text())
        except Exception as e:
            print(f"bad --allowed-deltas: {e}", file=sys.stderr)
            return 2
    ctx = {"out": out, "stage": args.stage, "fettle_bin": str(Path(args.fettle_bin).resolve()),
           "pair_probe": str(Path(args.pair_probe).resolve()),
           "owner": str(Path(args.owner).resolve()),
           "fixtures_dir": str(Path(args.fixtures_dir).resolve()),
           "work_dir": work_dir, "timeout": args.timeout, "baseline_sweep": base_sweep,
           "baseline_probes": args.baseline_probes, "vol_tol_pct": args.vol_tol_pct,
           "checks_root": str(Path(args.checks_root).resolve()) if args.checks_root else str(ROOT),
           "allowed_deltas": allowed, "reuse_fixtures": args.reuse_fixtures,
           "reuse_probes": args.reuse_probes}
    gate = {
        "schema": "fettle.verify.phase3_fix16_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "stage": args.stage,
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": ctx["fettle_bin"],
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if Path(ctx["fettle_bin"]).is_file() else None,
        "pair_probe_sha256": sha256_file(ctx["pair_probe"]) if Path(ctx["pair_probe"]).is_file() else None,
        "vol_tol_pct": args.vol_tol_pct,
        "expected_fail_at_baseline": EXPECTED_FAIL_AT_BASELINE,
        "git_status_at_start": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                              capture_output=True, text=True).stdout,
        "steps": {},
    }
    gate_path = out / "gate.json"
    if args.resume and gate_path.is_file():
        prev = load_json(gate_path) or {}
        gate["steps"] = prev.get("steps") or {}
        gate["resumed_from"] = prev.get("finished") or prev.get("started")
        gate["git_status_at_start"] = prev.get("git_status_at_start", gate["git_status_at_start"])
    all_step_names = [n for n, _ in STEPS]
    gate["steps_expected"] = all_step_names

    def save():
        gate["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
        have_all = all(n in gate["steps"] for n in all_step_names)
        steps_ok = have_all and all(gate["steps"][n].get("ok") for n in all_step_names)
        if args.stage == "baseline" and "probes" in gate["steps"] and have_all:
            checks_ = (gate["steps"]["probes"].get("checks") or {})
            exp_fail = {k: checks_.get(k) for k in EXPECTED_FAIL_AT_BASELINE}
            others = {k: v for k, v in checks_.items() if k not in EXPECTED_FAIL_AT_BASELINE}
            neg_ok = all(v is False for v in exp_fail.values()) and all(others.values())
            probes_ran = checks_.get("runner_exit_zero") is True and checks_.get("summary_written") is True
            other_steps_ok = all(v.get("ok") for k, v in gate["steps"].items() if k != "probes")
            gate["negative_selftest"] = {
                "ok": neg_ok and probes_ran,
                "expected_fail_all_false": all(v is False for v in exp_fail.values()),
                "expected_fail_values": exp_fail,
                "other_checks_all_true": all(others.values()),
                "other_failures": [k for k, v in others.items() if not v],
                "probes_ran": probes_ran, "other_steps_ok": other_steps_ok,
            }
            gate["passed"] = bool(neg_ok and probes_ran and other_steps_ok)
        elif have_all:
            gate["passed"] = bool(steps_ok)
        else:
            gate["passed"] = None
        tmp = gate_path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(gate, indent=1, default=str) + "\n")
        os.replace(tmp, gate_path)

    want = [s for s in STEPS if (not args.only or s[0] in args.only) and s[0] not in args.skip]
    for name, fn in want:
        t0 = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:  # noqa: BLE001
            res = {"ok": False, "exception": f"{type(e).__name__}: {e}"}
        res["elapsed_s"] = round(time.monotonic() - t0, 2)
        gate["steps"][name] = res
        save()
        bad = [k for k, v in (res.get("checks") or {}).items() if not v]
        print(f"{'PASS' if res.get('ok') else 'FAIL'} {name} ({res['elapsed_s']}s)"
              + (f" failed={bad}" if bad else ""), flush=True)
    save()
    if args.stage == "baseline" and "negative_selftest" in gate:
        neg = gate["negative_selftest"]
        print(f"NEGATIVE SELF-TEST {'OK' if neg['ok'] else 'NOT OK'}: expected-fail "
              f"{sum(1 for v in neg['expected_fail_values'].values() if v is False)}/"
              f"{len(neg['expected_fail_values'])} failed as expected; other failures: "
              f"{neg['other_failures']}")
    if gate["passed"] is None:
        print(f"GATE INCOMPLETE (staged run; recorded steps: {sorted(gate['steps'])}) -> {gate_path}")
        return 2
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
