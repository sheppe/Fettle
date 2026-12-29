#!/usr/bin/env python3
"""Phase 3.8-fix 6 (phase3-fix13) DR13-T3 independent verification gate (R1 + R2).

Tester-owned mechanical runner for docs/phase3-fix13/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  probes        phase3_fix13_probes.py — Branch A (self-intersection check on
                dragon 500k / owlbear 1.6M / synthetic 120k single-shell fold:
                checked=true, counts match the ungated pair_probe, residual
                blocking issue, verdict not Repaired, no unchecked note,
                thin walls kept, no "overlapping shells" copy), DR9-F1 cavity
                parity, controls, and (stage r2) deep repair probes
                (owlbear_raw_deep / dragon_raw_deep) + STL round-trip rerun
  fix9_targeted the fix9 boolean probes / kernel_validate / combine_cli /
                corpus_boolean / repair_honesty steps still pass after the
                repair/geom changes (targeted, not the whole fix9 gate)
  combine_gate  F13-4 (D-F13-10): the exact combine repro on the repaired
                dragon (exit 0, output written, strict, kernel-valid, inherited
                note, inputs a checked 1401/1401, no blocked copy), a negative
                control (open-sheet operand still blocks), and the ops/repair/
                geom/cli unit tests for the gate + DR9-F2 offsets
  checks        fmt, clippy -D warnings, layers, license, SPDX, docs 27/27,
                cargo test --workspace, release build, static audit

Stages: --stage r1 (Branch A + DR9-F1 only; owlbear raw one-pass 785 -> 1,037);
--stage r2 (919e0e3+: owlbear raw normal 785 -> 1,020, deep 785 -> 1,035 per
D-F13-7; pre!=post copy per D-F13-9; F13-4 combine gate).

Negative self-test (baseline 33eb9a8):
  python3 tools/verify/phase3_fix13_gate.py --out DIR --stage r1 \
      --fettle-bin <pin fettle> --pair-probe <pin pair_probe> --only probes
  # must FAIL on the Branch A / cavity checks

Usage:
  python3 tools/verify/phase3_fix13_gate.py --out tools/verify/results/phase3-fix13/after_r2 \
      --stage r2 --fettle-bin F --pair-probe P --app-bin A --harness-bin H \
      --mesh-inspect M --fixtures DIR --work-dir W [--reuse-probes]
"""
import argparse
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
APP = ROOT / "target" / "release" / "fettle-app"
PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
PROBES = ROOT / "tools" / "verify" / "phase3_fix13_probes.py"
FIX9_GATE = ROOT / "tools" / "verify" / "phase3_fix9_gate.py"
HARNESS = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
MESH_INSPECT = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "mesh_inspect"
FIXTURES = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix13/tester/fixtures")
SCRATCH = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix13/tester")
SCRATCH_BOOL = Path("/home/sheppe/.hermes/cache/scratch/fettle-bool")
BASELINE_SUMMARY = (ROOT / "tools" / "verify" / "results" / "phase3-fix13" / "baseline" / "probes"
                    / "summary.json")

BRANCH_A_NORMAL = ["dragon_raw", "dragon_repaired", "owlbear_raw", "owlbear_repaired", "cube_spike_120k"]
BRANCH_A_DEEP = ["owlbear_raw_deep", "dragon_raw_deep"]
CAVITY = ["cavity_sphere", "cavity_owl_sub5"]
CONTROLS = ["inverted_sphere", "clean_cube"]


def branch_a_for(stage):
    return BRANCH_A_NORMAL if stage == "r1" else BRANCH_A_NORMAL + BRANCH_A_DEEP


def all_for(stage):
    return branch_a_for(stage) + CAVITY + CONTROLS


DRAGON_PAIRS = 1401
OWLBEAR_RAW_PRE = 785
OWLBEAR_REPAIRED_PRE = 1055
# owlbear raw one-pass: baseline 1,037; after R1 1,037 (Branch A only); after R2 1,020 (D-F13-7).
OWLBEAR_RAW_POST = {"r1": 1037, "r2": 1020}
# deep owlbear raw: R1 1,055 (= owlbear_repaired.stl); R2 1,035 (D-F13-7 target range 1,025-1,044).
OWLBEAR_RAW_DEEP_POST = 1035
OWLBEAR_RAW_RANGE_R2 = (1015, 1026)
OWLBEAR_DEEP_RANGE_R2 = (1025, 1044)
STRICT_EXPECTED = ["dragon_raw", "dragon_repaired", "owlbear_repaired", "cube_spike_120k",
                   "cavity_sphere", "cavity_owl_sub5", "inverted_sphere", "clean_cube",
                   "owlbear_raw_deep", "dragon_raw_deep"]
CAVITY_OWL_VOLUME = 4110.054467
CAVITY_SPHERE_VOLUME = 31363.279354
CAVITY_OWL_TOL = 0.01
UNCHECKED_NOTE = "not checked for meshes above"
UNCHECKED_CODE = "self_intersections_unchecked"
COMBINE_OUT_BYTES = 25_002_684
COMBINE_OUT_TRIS = 500_052
COMBINE_OUT_VOL = 353046.595020
COMBINE_STDOUT_RESULT = ("Result: Combined — merge; 500,052 triangles; volume 353,046.6 mm³; "
                         "watertight.")
COMBINE_INHERITED_NOTE = 'Note: the result inherits self-intersections from "dragon_repaired".'
COMBINE_DEEP_LINE = "Deep repair was used for dragon_repaired.stl."
FILL_ACTION_NORMAL = ("Validated fill patches against the mesh and accepted patches: chose 0 clean "
                      "alternative triangulation(s); 66 patch(es) retain 234 intersecting pair(s) "
                      "to keep the mesh watertight.")


def run_cmd(args, timeout, cwd=ROOT, env=None):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd), capture_output=True,
                           text=True, timeout=timeout, env=env)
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


def load_json_text(text):
    try:
        return json.loads(text.strip().splitlines()[-1]) if text and text.strip() else None
    except Exception:
        return None


def _close(a, b, tol):
    try:
        return abs(float(a) - float(b)) <= tol
    except Exception:
        return False


def probe_view(p):
    """Compact facts for one probe record."""
    p = p or {}
    rep = p.get("report") or {}
    pre = rep.get("pre") or {}
    post = rep.get("post") or {}
    issues = rep.get("issues") or []
    notes = rep.get("notes") or []
    pin = ((p.get("pair_input") or {}).get("data") or {})
    pout = ((p.get("pair_output") or {}).get("data") or {})
    cmi = p.get("check_mesh_input") or {}
    cmo = p.get("check_mesh_output") or {}

    def issue(cat):
        return next((i for i in issues if i.get("category") == cat), None)

    return {
        "deep_probe": p.get("deep"),
        "exit": p.get("exit"), "wall_s": p.get("wall_s"), "timeout": p.get("timeout"),
        "result_line": p.get("result_line"),
        "verdict": rep.get("verdict"),
        "status": (rep.get("result") or {}).get("status"),
        "issues_found": (rep.get("result") or {}).get("issues_found"),
        "issues_fixed": (rep.get("result") or {}).get("issues_fixed"),
        "issues_remaining": (rep.get("result") or {}).get("issues_remaining"),
        "warnings_result": (rep.get("result") or {}).get("warnings"),
        "kernel_valid": rep.get("kernel_valid"),
        "geometry_changed": rep.get("geometry_changed"),
        "triangles_before": rep.get("triangles_before"), "triangles_after": rep.get("triangles_after"),
        "volume_before": rep.get("volume_before"), "volume_after": rep.get("volume_after"),
        "pre_checked": pre.get("self_intersections_checked"),
        "post_checked": post.get("self_intersections_checked"),
        "pre_si": pre.get("self_intersections"), "post_si": post.get("self_intersections"),
        "pre_inverted": pre.get("inverted_shells"), "post_inverted": post.get("inverted_shells"),
        "pre_shells": pre.get("shells"), "post_shells": post.get("shells"),
        "pre_watertight": pre.get("watertight"), "post_watertight": post.get("watertight"),
        "issues": [{"category": i.get("category"), "severity": i.get("severity"),
                    "count": i.get("count"), "outcome": i.get("outcome"),
                    "found": i.get("found"), "fixed": i.get("fixed")} for i in issues],
        "issue_categories": [(i.get("category"), i.get("outcome")) for i in issues],
        "notes": [(n.get("code"), n.get("level"), n.get("message")) for n in notes],
        "si_issue": issue("self_intersections"),
        "thin_issue": issue("thin_walls"),
        "flip_issue": issue("flipped_normals"),
        "actions": rep.get("actions_taken"),
        "deep": rep.get("deep"),
        "pair_in": {"count": (pin.get("pairs") or {}).get("count"),
                    "distinct_faces": (pin.get("pairs") or {}).get("distinct_faces"),
                    "capped": (pin.get("pairs") or {}).get("capped"),
                    "strict": pin.get("strict_watertight"),
                    "volume": pin.get("signed_volume"),
                    "triangles": pin.get("triangles"),
                    "shells": (pin.get("shell_stats") or {}).get("components"),
                    "neg_shells": (pin.get("shell_stats") or {}).get("negative_volume_shells")},
        "pair_out": {"count": (pout.get("pairs") or {}).get("count"),
                     "distinct_faces": (pout.get("pairs") or {}).get("distinct_faces"),
                     "capped": (pout.get("pairs") or {}).get("capped"),
                     "strict": pout.get("strict_watertight"),
                     "volume": pout.get("signed_volume"),
                     "triangles": pout.get("triangles"),
                     "shells": (pout.get("shell_stats") or {}).get("components"),
                     "neg_shells": (pout.get("shell_stats") or {}).get("negative_volume_shells"),
                     "shell_list": (pout.get("shell_stats") or {}).get("shells")},
        "cm_in": {"strict": cmi.get("strict"), "volume": cmi.get("signed_volume"),
                  "watertight": cmi.get("watertight"), "components": cmi.get("connected_components"),
                  "boundary_edges": cmi.get("boundary_edges"),
                  "inverted_shells": cmi.get("inverted_shells"), "cavity_shells": cmi.get("cavity_shells")},
        "cm_out": {"strict": cmo.get("strict"), "volume": cmo.get("signed_volume"),
                   "watertight": cmo.get("watertight"), "components": cmo.get("connected_components"),
                   "boundary_edges": cmo.get("boundary_edges"),
                   "inverted_shells": cmo.get("inverted_shells"), "cavity_shells": cmo.get("cavity_shells")},
    }


def _found_text(n):
    return f"Found {n} self-intersections (blocking) — faces pass through each other."


def _cnf_all(n):
    return (f"Could not fix: {n} self-intersections (blocking) — repair left all {n} intersecting "
            f"triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping "
            f"faces in a modelling tool or run deep repair.")


def _cnf_some(pre, post):
    return (f"Could not fix: {post} self-intersections (blocking) — {pre - post} of {pre} intersecting "
            f"triangle pairs resolved; {post} remain. Still the mesh is not a clean solid. Try: fix the "
            f"overlapping faces in a modelling tool or run deep repair.")


def _cnf_changed(found, remaining):
    return (f"Could not fix: {found} found, {remaining} remain after repair (blocking) — intersecting "
            f"triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the "
            f"overlapping faces in a modelling tool or run deep repair.")


THIN_SUFFIX = "Warning: thin walls — thinnest 0.01 mm < 0.8 mm."
R_DRAGON_REPAIRED = ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                     "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX)
R_DRAGON_RAW = ("Result: Partially repaired — 5 found, 4 fixed, 1 remaining (self-intersections). "
                "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX)
R_OWL_REPAIRED = ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                  "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX)
R_CUBE = ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
          "Mesh is watertight but not cleanly printable.")
R_OWL_RAW = ("Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, "
             "self-intersections). Mesh is NOT watertight.")
R_CAVITY_CHECKED = "Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight."
# Filled from the measured after-R2 run (see VERIFICATION §5).
R_OWL_RAW_DEEP = ("Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). "
                  "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX)
R_DRAGON_RAW_DEEP = R_DRAGON_RAW
R_DEEP_RERUN = R_DRAGON_REPAIRED

RESULT_EXPECT = {
    "r1": {
        "dragon_repaired": R_DRAGON_REPAIRED, "dragon_raw": R_DRAGON_RAW,
        "owlbear_repaired": R_OWL_REPAIRED, "cube_spike_120k": R_CUBE,
    },
    "r2": {
        "dragon_repaired": R_DRAGON_REPAIRED, "dragon_raw": R_DRAGON_RAW,
        "dragon_raw_deep": R_DRAGON_RAW_DEEP,
        "owlbear_repaired": R_OWL_REPAIRED, "cube_spike_120k": R_CUBE,
        "owlbear_raw": R_OWL_RAW, "owlbear_raw_deep": R_OWL_RAW_DEEP,
    },
}
ISSUE_COUNTS = {
    "dragon_repaired": (1, 0, 1), "dragon_raw": (5, 4, 1), "owlbear_repaired": (1, 0, 1),
    "owlbear_raw": (8, 6, 2), "cube_spike_120k": (1, 0, 1),
    "owlbear_raw_deep": (8, 7, 1), "dragon_raw_deep": (5, 4, 1),
}
WARNINGS_EXPECT = {"dragon_repaired": 1, "dragon_raw": 1, "owlbear_repaired": 2,
                   "owlbear_raw": 0, "cube_spike_120k": 0,
                   "owlbear_raw_deep": 1, "dragon_raw_deep": 1}


def evaluate_probes(summary, stage="r1"):
    probes = summary.get("probes") or {}
    branch = branch_a_for(stage)
    allp = all_for(stage)
    v = {n: probe_view(probes.get(n)) for n in allp}
    raw = {n: ((probes.get(n) or {}).get("report") or {}) for n in allp}
    checks = {}
    notes = {}

    def add(name, ok, why=""):
        checks[name] = bool(ok)
        if why:
            notes[name] = why

    add("runner_ok", summary.get("ok") is True and summary.get("errors") == [],
        f"errors={summary.get('errors')}")
    add("all_probes_present", all(n in probes and probes[n].get("report") is not None for n in allp),
        f"missing={[n for n in allp if n not in probes or probes[n].get('report') is None]}")
    add("fixture_pins_match",
        all(f.get("sha_match") for f in (summary.get("owner_fixtures") or {}).values())
        and all(f.get("sha_match") for f in (summary.get("generated_fixtures") or {}).values()),
        f"owner={ {k: f.get('sha_match') for k, f in (summary.get('owner_fixtures') or {}).items()} } "
        f"gen={ {k: f.get('sha_match') for k, f in (summary.get('generated_fixtures') or {}).items()} }")
    add("no_probe_timeout", not any(v[n]["timeout"] for n in allp if n in probes))

    # ---------------- Branch A: check ran, honest counts ----------------
    add("branch_a_checked_true",
        all(v[n]["pre_checked"] is True and v[n]["post_checked"] is True for n in branch),
        str({n: (v[n]["pre_checked"], v[n]["post_checked"]) for n in branch}))
    add("branch_a_counts_equal_ungated_probe",
        all(v[n]["pre_si"] == v[n]["pair_in"]["count"] and v[n]["post_si"] == v[n]["pair_out"]["count"]
            for n in branch),
        str({n: (v[n]["pre_si"], v[n]["pair_in"]["count"], v[n]["post_si"], v[n]["pair_out"]["count"])
             for n in branch}))
    if stage == "r1":
        exp_counts = {
            "dragon_raw": (DRAGON_PAIRS, DRAGON_PAIRS),
            "dragon_repaired": (DRAGON_PAIRS, DRAGON_PAIRS),
            "owlbear_raw": (OWLBEAR_RAW_PRE, OWLBEAR_RAW_POST["r1"]),
            "owlbear_repaired": (OWLBEAR_REPAIRED_PRE, OWLBEAR_REPAIRED_PRE),
        }
    else:
        exp_counts = {
            "dragon_raw": (DRAGON_PAIRS, DRAGON_PAIRS),
            "dragon_repaired": (DRAGON_PAIRS, DRAGON_PAIRS),
            "dragon_raw_deep": (DRAGON_PAIRS, DRAGON_PAIRS),
            "owlbear_raw": (OWLBEAR_RAW_PRE, OWLBEAR_RAW_POST["r2"]),
            "owlbear_raw_deep": (OWLBEAR_RAW_PRE, OWLBEAR_RAW_DEEP_POST),
            "owlbear_repaired": (OWLBEAR_REPAIRED_PRE, OWLBEAR_REPAIRED_PRE),
        }
    ok_counts = True
    for n, (pre_e, post_e) in exp_counts.items():
        ok_counts &= v[n]["pair_in"]["count"] == pre_e and v[n]["pair_out"]["count"] == post_e
    ok_counts &= v["cube_spike_120k"]["pair_in"]["count"] == v["cube_spike_120k"]["pair_out"]["count"] \
        and (v["cube_spike_120k"]["pair_in"]["count"] or 0) > 0
    add("branch_a_expected_pair_counts", ok_counts,
        str({n: (v[n]["pair_in"]["count"], v[n]["pair_out"]["count"]) for n in branch}) + f" stage={stage}")
    add("branch_a_verdicts_not_repaired",
        all(v[n]["verdict"] in ("partially_repaired", "could_not_repair")
            and v[n]["status"] == v[n]["verdict"] and v[n]["exit"] == 1 for n in branch),
        str({n: (v[n]["verdict"], v[n]["status"], v[n]["exit"]) for n in branch}))

    def residual_ok(n):
        x = v[n]
        si = x["si_issue"] or {}
        return (si.get("severity") == "blocking" and si.get("outcome") in ("unfixed", "partial")
                and si.get("count") == x["post_si"] and (x["issues_remaining"] or 0) >= 1)

    add("branch_a_residual_blocking_issue", all(residual_ok(n) for n in branch),
        str({n: ((v[n]["si_issue"] or {}).get("severity"), (v[n]["si_issue"] or {}).get("outcome"))
             for n in branch}))
    add("branch_a_issue_arithmetic",
        all((v[n]["issues_found"], v[n]["issues_fixed"], v[n]["issues_remaining"]) == ISSUE_COUNTS[n]
            for n in branch),
        str({n: (v[n]["issues_found"], v[n]["issues_fixed"], v[n]["issues_remaining"]) for n in branch}))

    no_note_ok = True
    for n in branch:
        x = v[n]
        ln = (x["result_line"] or "").lower()
        texts = " ".join(str(i.get("found") or "") + " " + str(i.get("fixed") or "")
                         for i in x["issues"]).lower()
        no_note_ok &= all(code != UNCHECKED_CODE for code, _lvl, _m in x["notes"])
        no_note_ok &= UNCHECKED_NOTE not in ln and "not checked" not in texts
    add("branch_a_no_unchecked_note", no_note_ok)

    # ---------------- Branch A: exact copy ----------------
    found_ok = fixed_ok = detail_ok = legacy_ok = True
    for n in branch:
        x = v[n]
        pre = x["pre_si"]
        post = x["post_si"]
        si = x["si_issue"] or {}
        found_ok &= si.get("found") == _found_text(pre)
        if post == pre:
            exp_fixed = _cnf_all(pre)
        elif 0 < post < pre:
            exp_fixed = _cnf_some(pre, post)
        elif post > pre:
            exp_fixed = _cnf_changed(pre, post)   # D-F13-9 pre != post wording
        else:
            exp_fixed = "Fixed: self-intersections resolved."
        fixed_ok &= si.get("fixed") == exp_fixed
        det = si.get("detail") or {}
        detail_ok &= det.get("intersecting_pairs") == post and si.get("count") == post
        if pre != post:
            detail_ok &= det.get("found_pairs") == pre
        leg = [i for i in (raw[n].get("issues_found_legacy") or []) if i.get("code") == "self_intersection"]
        legacy_ok &= len(leg) == 1 and leg[0].get("message") == _found_text(pre)
    add("branch_a_found_line_exact", found_ok,
        str({n: (v[n]["si_issue"] or {}).get("found") for n in branch}))
    add("branch_a_could_not_fix_line_exact", fixed_ok,
        str({n: (v[n]["si_issue"] or {}).get("fixed") for n in branch}))
    add("branch_a_issue_detail_and_count", detail_ok,
        str({n: ((v[n]["si_issue"] or {}).get("detail"), (v[n]["si_issue"] or {}).get("count"))
             for n in branch}))
    add("branch_a_legacy_issue_found_message", legacy_ok)

    res_exact = RESULT_EXPECT[stage]
    add("branch_a_result_line_exact",
        all(v[n]["result_line"] == exp for n, exp in res_exact.items()),
        str({n: {"got": v[n]["result_line"], "want": exp} for n, exp in res_exact.items()
             if v[n]["result_line"] != exp}))
    add("branch_a_result_never_repaired",
        all("Result: Repaired" not in (v[n]["result_line"] or "")
            and "Result: Already clean" not in (v[n]["result_line"] or "")
            and "Result: Checked" not in (v[n]["result_line"] or "") for n in branch),
        str({n: v[n]["result_line"] for n in branch}))
    add("branch_a_warnings_count",
        all(v[n]["warnings_result"] == WARNINGS_EXPECT[n] for n in branch),
        str({n: v[n]["warnings_result"] for n in branch}))
    add("branch_a_no_overlapping_shells_copy",
        all("overlapping shell" not in json.dumps(v[n]["issues"]).lower() for n in branch),
        str({n: [i.get("fixed") for i in v[n]["issues"] if "overlapping shell" in str(i.get("fixed")).lower()]
             for n in branch}))
    thin_names = ["dragon_raw", "dragon_repaired", "owlbear_repaired"]
    if stage == "r2":
        thin_names += ["owlbear_raw_deep", "dragon_raw_deep"]
    add("branch_a_thin_walls_kept",
        all((v[n]["thin_issue"] or {}).get("outcome") == "unchanged"
            and ((v[n]["thin_issue"] or {}).get("count") or 0) > 0 for n in thin_names),
        str({n: ((v[n]["thin_issue"] or {}).get("count"), (v[n]["thin_issue"] or {}).get("found"))
             for n in thin_names}))
    strict_branch = [n for n in branch if n != "owlbear_raw"]
    add("branch_a_kernel_valid",
        all(v[n]["kernel_valid"] is True for n in strict_branch),
        str({n: v[n]["kernel_valid"] for n in branch}))
    add("branch_a_outputs_strict",
        all(v[n]["cm_out"].get("strict") is True for n in strict_branch),
        str({n: v[n]["cm_out"].get("strict") for n in branch}))

    if stage == "r2":
        # D-F13-7: target ranges + improvement over the R1/baseline numbers.
        raw_post = v["owlbear_raw"]["pair_out"]["count"] or -1
        deep_post = v["owlbear_raw_deep"]["pair_out"]["count"] or -1
        lo, hi = OWLBEAR_RAW_RANGE_R2
        dlo, dhi = OWLBEAR_DEEP_RANGE_R2
        add("r2_owlbear_target_ranges",
            lo <= raw_post <= hi and dlo <= deep_post <= dhi
            and raw_post < 1037 and deep_post < 1055
            and v["owlbear_repaired"]["pair_out"]["count"] <= OWLBEAR_REPAIRED_PRE
            and raw_post == OWLBEAR_RAW_POST["r2"] and deep_post == OWLBEAR_RAW_DEEP_POST,
            f"normal {raw_post} in [{lo},{hi}] (R1 1037), deep {deep_post} in [{dlo},{dhi}] (R1 1055)")
        o = v["owlbear_raw"]
        add("r2_owlbear_normal_outcome_preserved",
            o["cm_out"].get("strict") is False and o["cm_out"].get("boundary_edges") == 8
            and o["post_watertight"] is False and o["triangles_after"] == 1600004
            and o["kernel_valid"] is False and o["warnings_result"] == 0
            and o["verdict"] == "partially_repaired" and o["exit"] == 1,
            str({"cm": o["cm_out"], "post_wt": o["post_watertight"], "tris": o["triangles_after"],
                 "kernel": o["kernel_valid"], "warn": o["warnings_result"], "verdict": o["verdict"]}))
        dd = v["owlbear_raw_deep"]
        add("r2_owlbear_deep_outcome_preserved",
            dd["cm_out"].get("strict") is True and dd["cm_out"].get("boundary_edges") == 0
            and dd["post_watertight"] is True and dd["triangles_after"] == 1600010
            and dd["kernel_valid"] is True and dd["verdict"] == "partially_repaired"
            and dd["exit"] == 1 and isinstance(dd["deep"], dict) and dd["deep"].get("watertight") is True,
            str({"cm": dd["cm_out"], "post_wt": dd["post_watertight"], "tris": dd["triangles_after"],
                 "kernel": dd["kernel_valid"], "verdict": dd["verdict"], "deep": dd["deep"]}))
        acts = [a for a in (raw["owlbear_raw"].get("actions_taken") or [])
                if a.get("code") == "fill_geometry_validation"]
        add("r2_fill_validation_attributed",
            len(acts) == 1 and acts[0].get("message") == FILL_ACTION_NORMAL
            and acts[0].get("count") == 66,
            str([(a.get("code"), a.get("count"), a.get("message")) for a in acts]))
        acts_d = [a for a in (raw["owlbear_raw_deep"].get("actions_taken") or [])
                  if a.get("code") == "fill_geometry_validation"]
        want_deep_fill = [(66, FILL_ACTION_NORMAL),
                          (1, "Validated fill patches against the mesh and accepted patches: chose 0 "
                              "clean alternative triangulation(s); 1 patch(es) retain 15 intersecting "
                              "pair(s) to keep the mesh watertight.")]
        add("r2_fill_validation_attributed_deep",
            [(a.get("count"), a.get("message")) for a in acts_d] == want_deep_fill,
            str([(a.get("code"), a.get("count"), (a.get("message") or "")[-60:]) for a in acts_d]))
        rr = (summary.get("reruns") or {}).get("owlbear_raw_deep") or {}
        rrep = rr.get("report") or {}
        rpi = ((rr.get("pair_input") or {}).get("data") or {})
        rpo = ((rr.get("pair_output") or {}).get("data") or {})
        add("r2_deep_rerun_no_regrowth",
            rr.get("exit") == 1 and rr.get("result_line") == R_DEEP_RERUN
            and rrep.get("verdict") == "could_not_repair"
            and (rpi.get("pairs") or {}).get("count") == OWLBEAR_RAW_DEEP_POST
            and (rpo.get("pairs") or {}).get("count") == OWLBEAR_RAW_DEEP_POST
            and rpi.get("triangles") == rpo.get("triangles") == 1600010
            and rpo.get("strict_watertight") is True
            and rrep.get("geometry_changed") is False,
            str({"exit": rr.get("exit"), "result": rr.get("result_line"), "verdict": rrep.get("verdict"),
                 "pairs_in": (rpi.get("pairs") or {}).get("count"),
                 "pairs_out": (rpo.get("pairs") or {}).get("count"),
                 "tris": (rpi.get("triangles"), rpo.get("triangles"))}))

    # ---------------- DR9-F1 cavity ----------------
    def cavity_volume(n, tol):
        return (_close(v[n]["pair_out"]["volume"], v[n]["pair_in"]["volume"], tol)
                and _close(v[n]["pair_out"]["volume"], v[n]["volume_after"], tol)
                and _close(v[n]["pair_in"]["volume"], v[n]["volume_before"], tol))

    add("cavity_sphere_volume_preserved",
        cavity_volume("cavity_sphere", 1e-3)
        and _close(v["cavity_sphere"]["pair_out"]["volume"], CAVITY_SPHERE_VOLUME, CAVITY_OWL_TOL),
        str((v["cavity_sphere"]["pair_in"]["volume"], v["cavity_sphere"]["pair_out"]["volume"],
             v["cavity_sphere"]["volume_before"], v["cavity_sphere"]["volume_after"])))
    add("cavity_owl_volume_preserved",
        _close(v["cavity_owl_sub5"]["pair_out"]["volume"], CAVITY_OWL_VOLUME, CAVITY_OWL_TOL)
        and _close(v["cavity_owl_sub5"]["pair_out"]["volume"], v["cavity_owl_sub5"]["pair_in"]["volume"], CAVITY_OWL_TOL)
        and _close(v["cavity_owl_sub5"]["pair_out"]["volume"], v["cavity_owl_sub5"]["volume_after"], CAVITY_OWL_TOL),
        str((v["cavity_owl_sub5"]["pair_in"]["volume"], v["cavity_owl_sub5"]["pair_out"]["volume"],
             v["cavity_owl_sub5"]["volume_before"], v["cavity_owl_sub5"]["volume_after"])))
    add("cavity_shells_preserved",
        all(v[n]["pair_out"]["shells"] == v[n]["pair_in"]["shells"] and v[n]["pair_out"]["shells"] >= 2
            for n in CAVITY),
        str({n: (v[n]["pair_in"]["shells"], v[n]["pair_out"]["shells"]) for n in CAVITY}))
    add("cavity_classified_by_check_mesh",
        all(v[n]["cm_in"].get("cavity_shells") == 1 and v[n]["cm_in"].get("inverted_shells") == 0
            and v[n]["cm_out"].get("cavity_shells") == 1 and v[n]["cm_out"].get("inverted_shells") == 0
            and v[n]["cm_out"].get("strict") is True for n in CAVITY),
        str({n: (v[n]["cm_in"], v[n]["cm_out"]) for n in CAVITY}))
    add("cavity_inverted_shells_zero",
        all(v[n]["pre_inverted"] == 0 and v[n]["post_inverted"] == 0 for n in CAVITY),
        str({n: (v[n]["pre_inverted"], v[n]["post_inverted"]) for n in CAVITY}))
    add("cavity_no_flip_copy",
        all((v[n]["flip_issue"] is None and not (v[n]["actions"] or [])
             and "flipped faces" not in json.dumps(v[n]["issues"]).lower()
             and "reoriented" not in json.dumps(v[n]["issues"]).lower()
             and "flip_shells" not in json.dumps(list(raw[n].get("actions_taken") or []))) for n in CAVITY),
        str({n: {"flip_issue": v[n]["flip_issue"], "actions": v[n]["actions"],
                 "issues": [(i.get("category"), i.get("outcome")) for i in v[n]["issues"]]} for n in CAVITY}))
    add("cavity_no_geometry_change",
        all(v[n]["geometry_changed"] is False
            and v[n]["triangles_before"] == v[n]["triangles_after"] for n in CAVITY),
        str({n: (v[n]["geometry_changed"], v[n]["exit"], v[n]["triangles_before"], v[n]["triangles_after"])
             for n in CAVITY}))
    add("cavity_sphere_status_exact",
        v["cavity_sphere"]["verdict"] in ("clean", "checked") and v["cavity_sphere"]["exit"] == 0
        and v["cavity_sphere"]["result_line"] == R_CAVITY_CHECKED,
        str((v["cavity_sphere"]["verdict"], v["cavity_sphere"]["exit"], v["cavity_sphere"]["result_line"])))
    cw = v["cavity_owl_sub5"]
    owl_status_ok = (cw["verdict"] in ("clean", "checked")
                     or (cw["verdict"] in ("could_not_repair", "partially_repaired")
                         and cw["si_issue"] is not None and cw["post_si"] == cw["pair_out"]["count"]))
    add("cavity_owl_status_honest",
        owl_status_ok and "flipped" not in (cw["result_line"] or "").lower()
        and "reorient" not in (cw["result_line"] or "").lower(),
        str((cw["verdict"], cw["result_line"], cw["post_si"])))
    add("cavity_no_unchecked_note",
        all(all(code != UNCHECKED_CODE for code, _l, _m in v[n]["notes"])
            and UNCHECKED_NOTE not in (v[n]["result_line"] or "").lower() for n in CAVITY))
    add("cavity_negative_shell_is_cavity",
        all(v[n]["pair_out"]["neg_shells"] == 1 and v[n]["pair_in"]["neg_shells"] == 1 for n in CAVITY),
        str({n: (v[n]["pair_in"]["neg_shells"], v[n]["pair_out"]["neg_shells"]) for n in CAVITY}))

    # ---------------- controls ----------------
    inv = v["inverted_sphere"]
    add("inverted_shell_still_fixed",
        inv["cm_in"].get("inverted_shells") == 1 and (inv["cm_in"].get("volume") or 0) < 0
        and inv["cm_out"].get("strict") is True and inv["verdict"] == "repaired"
        and (inv["flip_issue"] or {}).get("outcome") == "fixed"
        and inv["post_inverted"] == 0
        and _close(inv["cm_out"].get("volume"), abs(inv["cm_in"].get("volume") or 0), 0.01),
        str((inv["verdict"], inv["flip_issue"], inv["cm_in"].get("volume"), inv["cm_out"].get("volume"))))
    cc = v["clean_cube"]
    add("clean_cube_clean_and_checked",
        cc["verdict"] == "clean" and cc["exit"] == 0 and cc["pre_checked"] is True and cc["post_checked"] is True
        and cc["pair_in"]["count"] == 0 and cc["pair_out"]["count"] == 0
        and (cc["result_line"] or "").startswith("Result: Already clean")
        and "120,000 triangles" in (cc["result_line"] or "")
        and all(code != UNCHECKED_CODE for code, _l, _m in cc["notes"]) and cc["cm_out"].get("strict") is True,
        str((cc["verdict"], cc["pre_checked"], cc["result_line"], cc["notes"])))
    add("all_outputs_strict", all(v[n]["cm_out"].get("strict") is True for n in STRICT_EXPECTED if n in probes),
        str({n: v[n]["cm_out"].get("strict") for n in allp}))

    baseline = load_json(BASELINE_SUMMARY) if BASELINE_SUMMARY.is_file() else None
    if baseline:
        bv = {n: probe_view((baseline.get("probes") or {}).get(n)) for n in all_for("r1")}
        notes["baseline_compare"] = {
            "dragon_raw": {"baseline_verdict": bv["dragon_raw"]["verdict"],
                           "baseline_result": bv["dragon_raw"]["result_line"]},
            "owlbear_raw": {"baseline_verdict": bv["owlbear_raw"]["verdict"],
                            "baseline_result": bv["owlbear_raw"]["result_line"],
                            "baseline_pairs": (bv["owlbear_raw"]["pair_in"]["count"],
                                               bv["owlbear_raw"]["pair_out"]["count"])},
            "cavity_sphere": {"baseline_volume": [bv["cavity_sphere"]["volume_before"],
                                                  bv["cavity_sphere"]["volume_after"]]},
            "cavity_owl_sub5": {"baseline_volume": [bv["cavity_owl_sub5"]["volume_before"],
                                                    bv["cavity_owl_sub5"]["volume_after"]]},
        }
    return {"ok": all(checks.values()), "checks": checks, "notes": notes, "views": v}


def step_probes(ctx):
    out = ctx["out"]
    pdir = out / "probes"
    pdir.mkdir(parents=True, exist_ok=True)
    reused = False
    r = {"exit": 0, "wall_s": 0.0, "stdout": "", "stderr": "", "timeout": False}
    if ctx.get("reuse_probes") and (pdir / "summary.json").is_file():
        summary = load_json(pdir / "summary.json") or {}
        reused = True
        fsha = sha256_file(ctx["fettle_bin"])
        psha = sha256_file(ctx["pair_probe"])
        checks_reuse = {
            "summary_fettle_sha_matches": summary.get("fettle_sha256") == fsha,
            "summary_pair_probe_sha_matches": summary.get("pair_probe_sha256") == psha,
        }
    else:
        work = ctx["work_dir"] / "probes_work"
        work.mkdir(parents=True, exist_ok=True)
        r = run_cmd(["python3", PROBES, "--fettle-bin", ctx["fettle_bin"], "--pair-probe", ctx["pair_probe"],
                     "--fixtures", ctx["fixtures"], "--out", pdir, "--work", work,
                     "--timeout", str(ctx["timeout"])], ctx["timeout"] * 10 + 900)
        summary = load_json(pdir / "summary.json") or {}
        checks_reuse = {}
    ev = evaluate_probes(summary, stage=ctx["stage"])
    checks = ev["checks"]
    if reused:
        checks.update(checks_reuse)
    checks["runner_exit_zero"] = r["exit"] == 0
    checks["summary_written"] = bool(summary)
    return {
        "ok": all(checks.values()), "checks": checks, "notes": ev["notes"],
        "wall_s": r["wall_s"], "exit": r["exit"], "stage": ctx["stage"], "reused_summary": reused,
        "probes": {n: {k: ev["views"][n][k] for k in (
            "deep_probe", "exit", "wall_s", "verdict", "result_line", "pre_checked", "post_checked",
            "pre_si", "post_si", "pair_in", "pair_out", "si_issue", "thin_issue", "volume_before",
            "volume_after", "notes", "cm_in", "cm_out", "pre_inverted", "post_inverted",
            "triangles_before", "triangles_after", "actions", "deep")}
            for n in all_for(ctx["stage"]) if n in ev["views"]},
        "rerun_summary": {k: {"exit": v.get("exit"), "wall_s": v.get("wall_s"),
                              "result_line": v.get("result_line"),
                              "pair_out": ((v.get("pair_output") or {}).get("data") or {}).get("pairs")}
                          for k, v in (summary.get("reruns") or {}).items()},
        "summary_path": str(pdir / "summary.json"),
        "stdout_tail": r["stdout"][-1200:], "stderr_tail": r["stderr"][-800:],
    }


FIX9_TARGETED = ["probes", "kernel_validate", "combine_cli", "corpus_boolean", "repair_honesty"]


def step_fix9_targeted(ctx):
    """Targeted re-run of the fix9 boolean/honesty steps the repair/geom
    changes touch (D-F13-5: not the whole fix9 gate)."""
    out = ctx["out"] / "fix9_targeted"
    out.mkdir(parents=True, exist_ok=True)
    args = ["python3", FIX9_GATE, "--out", out,
            "--fettle-bin", ctx["fettle_bin"], "--app-bin", ctx["app_bin"],
            "--harness-bin", ctx["harness_bin"], "--scratch", ctx["scratch_bool"]]
    for s in FIX9_TARGETED:
        args += ["--only", s]
    r = run_cmd(args, 5400)
    g = load_json(out / "gate.json") or {}
    steps = g.get("steps") or {}
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "all_targeted_steps_present": all(s in steps for s in FIX9_TARGETED),
        "all_targeted_steps_pass": all((steps.get(s) or {}).get("ok") is True for s in FIX9_TARGETED),
    }
    rh = steps.get("repair_honesty") or {}
    branches = {tag: (rec or {}).get("branch") for tag, rec in (rh.get("results") or {}).items()}
    cc = steps.get("combine_cli") or {}
    return {
        "ok": all(checks.values()), "checks": checks, "exit": r["exit"], "wall_s": r["wall_s"],
        "steps": {s: {"ok": (steps.get(s) or {}).get("ok"), "elapsed_s": (steps.get(s) or {}).get("elapsed_s"),
                      "checks": (steps.get(s) or {}).get("checks")} for s in FIX9_TARGETED},
        "repair_honesty_branches": branches,
        "combine_cli": {k: cc.get(k) for k in ("ok", "checks", "exit", "note_codes", "stdout_tail",
                                               "elapsed_s")},
        "stdout_tail": r["stdout"][-1200:], "stderr_tail": r["stderr"][-800:],
    }


def _write_box_stl(path, size=10.0, at=(400.0, 400.0, 0.0)):
    x0, y0, z0 = at
    x1, y1, z1 = x0 + size, y0 + size, z0 + size
    v = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
         (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
    f = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4),
         (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]
    with open(path, "wb") as fh:
        fh.write(b"phase3-fix13 box10".ljust(80, b"\0"))
        fh.write(struct.pack("<I", len(f)))
        for a, b, c in f:
            fh.write(struct.pack("<3f", 0.0, 0.0, 0.0))
            for i in (a, b, c):
                fh.write(struct.pack("<3f", *v[i]))
            fh.write(struct.pack("<H", 0))


def _write_sheet_stl(path):
    v = [(0.0, 0.0, 0.0), (10.0, 0.0, 0.0), (10.0, 10.0, 0.0), (0.0, 10.0, 0.0)]
    f = [(0, 1, 2), (0, 2, 3)]
    with open(path, "wb") as fh:
        fh.write(b"phase3-fix13 open sheet".ljust(80, b"\0"))
        fh.write(struct.pack("<I", len(f)))
        for a, b, c in f:
            fh.write(struct.pack("<3f", 0.0, 0.0, 0.0))
            for i in (a, b, c):
                fh.write(struct.pack("<3f", *v[i]))
            fh.write(struct.pack("<H", 0))


def step_combine_gate(ctx):
    """F13-4 (D-F13-10): independent re-run of the combine repro + a negative
    control + the ops/repair/geom/cli unit tests for the gate and DR9-F2."""
    out = ctx["out"] / "f13_4_combine"
    out.mkdir(parents=True, exist_ok=True)
    box = out / "box10.stl"
    sheet = out / "quad_sheet.stl"
    _write_box_stl(box)
    _write_sheet_stl(sheet)
    dragon = Path(ctx["fixtures"]) / "dragon_repaired.stl"
    checks = {}
    detail = {}

    # The 25 MB merged STL lives in scratch (work_dir), never in the committed results tree.
    odir = ctx["work_dir"] / "combine_out"
    odir.mkdir(parents=True, exist_ok=True)
    o_stl = odir / "combine_merge_out.stl"
    o_rep = out / "combine_merge.json"
    for p in (o_stl, o_rep):
        if p.exists():
            p.unlink()
    r = run_cmd([ctx["fettle_bin"], "combine", dragon, box, "--op", "merge", "-o", o_stl,
                 "--json", o_rep], 420)
    rj = load_json(o_rep) or {}
    notes = rj.get("notes") or []
    codes = [n.get("code") for n in notes if isinstance(n, dict)]
    msgs = [n.get("message", "") for n in notes if isinstance(n, dict)]
    stdout = r["stdout"] or ""
    ci = (rj.get("combine") or {}).get("inputs") or []
    a = ci[0] if ci else {}
    b = ci[1] if len(ci) > 1 else {}
    pp = load_json_text(run_cmd([ctx["pair_probe"], o_stl, "--cap", "200000"], 300)["stdout"]) \
        if o_stl.is_file() else None
    mi = load_json_text(run_cmd([ctx["mesh_inspect"], o_stl], 300)["stdout"]) if o_stl.is_file() else None
    size = o_stl.stat().st_size if o_stl.is_file() else 0
    checks["combine_exit_zero"] = r["exit"] == 0 and not r["timeout"]
    checks["combine_output_written_bytes"] = size == COMBINE_OUT_BYTES
    checks["combine_stdout_result"] = COMBINE_STDOUT_RESULT in stdout
    checks["combine_stdout_inherited_note"] = COMBINE_INHERITED_NOTE in stdout
    checks["combine_stdout_deep_line"] = COMBINE_DEEP_LINE in stdout
    checks["combine_stdout_no_blocked"] = "block" not in stdout.lower()
    checks["combine_json_notes"] = ("inherited_self_intersections" in codes
                                   and "deep_repair" in codes
                                   and COMBINE_INHERITED_NOTE in msgs
                                   and "self_intersections_unchecked" not in codes)
    res = rj.get("result") or {}
    checks["combine_json_result"] = (res.get("status") == "combined"
                                     and res.get("triangles") == COMBINE_OUT_TRIS
                                     and res.get("watertight") is True
                                     and _close(res.get("volume_mm3"), COMBINE_OUT_VOL, 0.01))
    apre = (a.get("pre") or {})
    apost = (a.get("post") or {})
    checks["combine_input_a_inherited_checked"] = (
        apre.get("self_intersections") == DRAGON_PAIRS and apre.get("self_intersections_checked") is True
        and apost.get("self_intersections") == DRAGON_PAIRS and apost.get("self_intersections_checked") is True
        and a.get("verdict") == "could_not_repair")
    checks["combine_input_b_clean"] = b.get("verdict") == "clean"
    checks["combine_output_independent_pairs"] = bool(
        pp and pp.get("triangles") == COMBINE_OUT_TRIS and pp.get("strict_watertight") is True
        and (pp.get("pairs") or {}).get("count") == DRAGON_PAIRS
        and _close(pp.get("signed_volume"), COMBINE_OUT_VOL, 0.01))
    checks["combine_output_independent_kernel"] = bool(
        mi and mi.get("kernel_validate_ok") is True and mi.get("kernel_inspect_ok") is True
        and mi.get("kernel_self_intersecting") is True and mi.get("strict_watertight") is True)
    detail["positive"] = {"exit": r["exit"], "wall_s": r["wall_s"], "output_bytes": size,
                          "output_path_scratch": str(o_stl),
                          "output_sha256": sha256_file(o_stl) if o_stl.is_file() else None,
                          "stdout": stdout, "stderr_tail": r["stderr"][-600:],
                          "note_codes": codes, "result": res,
                          "input_a": {"verdict": a.get("verdict"), "pre": apre, "post": apost},
                          "pair_probe": (None if not pp else {"triangles": pp.get("triangles"),
                                                               "pairs": (pp.get("pairs") or {}).get("count"),
                                                               "strict": pp.get("strict_watertight"),
                                                               "volume": pp.get("signed_volume")}),
                          "mesh_inspect": (None if not mi else {k: mi.get(k) for k in (
                              "triangles", "strict_watertight", "kernel_validate_ok",
                              "kernel_self_intersecting")})}

    n_stl = odir / "combine_neg_out.stl"
    n_rep = out / "combine_neg.json"
    for p in (n_stl, n_rep):
        if p.exists():
            p.unlink()
    rn = run_cmd([ctx["fettle_bin"], "combine", sheet, box, "--op", "merge", "-o", n_stl,
                  "--json", n_rep], 300)
    nstdout = rn["stdout"] or ""
    checks["negative_sheet_blocked"] = (rn["exit"] == 1 and not n_stl.exists()
                                        and "Combine blocked: input a" in nstdout
                                        and "No output written." in nstdout
                                        and "Result: Combined" not in nstdout)
    detail["negative_sheet"] = {"exit": rn["exit"], "stdout": nstdout,
                                "output_written": n_stl.exists()}

    env_jobs = dict(os.environ)
    env_jobs.setdefault("CARGO_BUILD_JOBS", "4")
    unit = {
        "ops_operand_gate": ["cargo", "test", "-p", "fettle-ops", "--test", "operand_gate"],
        "repair_dr9f2": ["cargo", "test", "-p", "fettle-repair", "--test", "dr9f2"],
        "geom_split_offsets": ["cargo", "test", "-p", "fettle-geom", "--test", "split_offsets"],
        "cli_combine_inherited": ["cargo", "test", "-p", "fettle-cli", "--test", "combine_inherited"],
    }
    unit_res = {}
    for name, cmd in unit.items():
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(c) for c in cmd], cwd=str(ROOT), capture_output=True, text=True,
                               timeout=1200, env=env_jobs)
            rc, so, se = p.returncode, p.stdout, p.stderr
        except subprocess.TimeoutExpired:
            rc, so, se = None, "", "timeout"
        passed = failed = 0
        for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", so):
            passed += int(m.group(1)); failed += int(m.group(2))
        tests = re.findall(r"^test (\S+) \.\.\. (ok|FAILED)", so, re.M)
        (out / f"{name}.log").write_text(
            f"$ {' '.join(map(str, cmd))}\nexit={rc}\n--- stdout ---\n{so}\n--- stderr ---\n{se}\n")
        unit_res[name] = {"exit": rc, "wall_s": round(time.monotonic() - t0, 2), "passed": passed,
                          "failed": failed, "tests": [t for t, s in tests if s == "ok"]}
        checks[f"unit_{name}"] = rc == 0 and passed > 0 and failed == 0
    og = unit_res["ops_operand_gate"]["tests"]
    want_ops = ["clean_operand_proceeds", "inherited_residual_self_intersections_proceed_with_count",
                "other_blocking_issue_still_blocks_even_with_inherited_self_intersections",
                "non_watertight_operand_blocks_even_with_inherited_self_intersections",
                "genuinely_new_self_intersections_block",
                "unchecked_post_diagnostics_block_instead_of_assuming_inherited"]
    checks["unit_ops_gate_arms_present"] = all(any(w in t for t in og) for w in want_ops)
    detail["unit_tests"] = unit_res

    return {"ok": all(checks.values()), "checks": checks, "detail": detail}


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
        ("release_build", ["cargo", "build", "--release", "-p", "fettle-cli", "-p", "fettle-app"], 2400),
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
        "release_build": rec["release_build"]["exit"] == 0,
        "static_audit": rec["static_audit"]["exit"] == 0,
    }
    return {"ok": all(checks.values()), "checks": checks,
            "docs_summary": f"{sum(1 for c in docs.get('checks', []) if c.get('ok'))}/{len(docs.get('checks', []))}",
            "spdx_files_checked": spdx.get("files_checked"), "spdx_missing": spdx.get("missing_headers"),
            "workspace_tests": {"passed": passed, "failed": failed, "ignored": ignored},
            "items": rec}


STEPS = [
    ("probes", step_probes),
    ("fix9_targeted", step_fix9_targeted),
    ("combine_gate", step_combine_gate),
    ("checks", step_checks),
]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--stage", choices=["r1", "r2"], default="r1")
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--app-bin", default=str(APP))
    ap.add_argument("--harness-bin", default=str(HARNESS))
    ap.add_argument("--mesh-inspect", default=str(MESH_INSPECT))
    ap.add_argument("--fixtures", default=str(FIXTURES))
    ap.add_argument("--work-dir", default=None)
    ap.add_argument("--scratch-bool", default=str(SCRATCH_BOOL))
    ap.add_argument("--timeout", type=int, default=900)
    ap.add_argument("--reuse-probes", action="store_true",
                    help="evaluate an existing <out>/probes/summary.json instead of re-running the "
                         "probe script (sha must match the pinned binaries)")
    args = ap.parse_args()
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    work_dir = Path(args.work_dir) if args.work_dir else SCRATCH / "gate_work" / out.name
    work_dir.mkdir(parents=True, exist_ok=True)
    ctx = {
        "out": out, "outname": out.name, "stage": args.stage,
        "fettle_bin": str(Path(args.fettle_bin).resolve()),
        "pair_probe": str(Path(args.pair_probe).resolve()),
        "app_bin": str(Path(args.app_bin).resolve()),
        "harness_bin": str(Path(args.harness_bin).resolve()),
        "mesh_inspect": str(Path(args.mesh_inspect).resolve()),
        "fixtures": str(Path(args.fixtures).resolve()),
        "work_dir": work_dir, "scratch_bool": args.scratch_bool, "timeout": args.timeout,
        "reuse_probes": args.reuse_probes,
    }
    gate = {
        "schema": "fettle.verify.phase3_fix13_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "stage": args.stage,
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": ctx["fettle_bin"],
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if Path(ctx["fettle_bin"]).is_file() else None,
        "pair_probe_sha256": sha256_file(ctx["pair_probe"]) if Path(ctx["pair_probe"]).is_file() else None,
        "mesh_inspect_sha256": sha256_file(ctx["mesh_inspect"]) if Path(ctx["mesh_inspect"]).is_file() else None,
        "app_sha256": sha256_file(ctx["app_bin"]) if Path(ctx["app_bin"]).is_file() else None,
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
