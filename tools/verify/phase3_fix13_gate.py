#!/usr/bin/env python3
"""Phase 3.8-fix 6 (phase3-fix13) DR13-T3 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix13/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  probes         phase3_fix13_probes.py — Branch A (self-intersection check on
                 dragon 500k / owlbear 1.6M / synthetic 120k single-shell fold:
                 checked=true, counts match the ungated pair_probe, residual
                 blocking issue, verdict not Repaired, no unchecked note,
                 thin walls kept, no "overlapping shells" copy), DR9-F1 cavity
                 parity (sphere-with-cavity + owl_sub5_out: volume, shells,
                 inverted_shells 0, no geometry change), controls (inverted
                 sphere still fixed, clean 120k cube clean+checked)
  fix9_targeted  the fix9 boolean probes / kernel_validate / combine_cli /
                 corpus_boolean / repair_honesty steps still pass after the
                 repair/geom changes (targeted, not the whole fix9 gate)
  checks         fmt, clippy -D warnings, layers, license, SPDX, docs 27/27,
                 cargo test --workspace, release build, static audit

Stage: --stage r1 (default) expects owlbear post-repair pairs 1,055 (R1 code:
Branch A + DR9-F1, DR9-F2 not yet); --stage r2 expects 785 (DR9-F2 landed).

Negative self-test (baseline 33eb9a8):
  python3 tools/verify/phase3_fix13_gate.py --out DIR --stage r1 \
      --fettle-bin <pin fettle> --pair-probe <pin pair_probe> --only probes
  # must FAIL on the Branch A / cavity checks

Usage:
  python3 tools/verify/phase3_fix13_gate.py --out tools/verify/results/phase3-fix13/after_r1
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
PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
PROBES = ROOT / "tools" / "verify" / "phase3_fix13_probes.py"
FIX9_GATE = ROOT / "tools" / "verify" / "phase3_fix9_gate.py"
HARNESS = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
FIXTURES = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix13/tester/fixtures")
SCRATCH = Path("/home/sheppe/.hermes/cache/scratch/fettle-fix13/tester")
SCRATCH_BOOL = Path("/home/sheppe/.hermes/cache/scratch/fettle-bool")
BASELINE_SUMMARY = ROOT / "tools" / "verify" / "results" / "phase3-fix13" / "baseline" / "probes" / "summary.json"

BRANCH_A = ["dragon_raw", "dragon_repaired", "owlbear_raw", "owlbear_repaired", "cube_spike_120k"]
CAVITY = ["cavity_sphere", "cavity_owl_sub5"]
CONTROLS = ["inverted_sphere", "clean_cube"]
ALL_PROBES = BRANCH_A + CAVITY + CONTROLS

DRAGON_PAIRS = 1401
OWLBEAR_RAW_PRE = 785
OWLBEAR_REPAIRED_PRE = 1055
# D-F13-7: R2 target band for one-pass owlbear raw is ~1,015-1,026 (post <= raw was dropped:
# fill patches in pre-existing intersection zones stay, watertight is the hard constraint).
OWLBEAR_RAW_POST = {"r1": 1037}
STRICT_EXPECTED = ["dragon_raw", "dragon_repaired", "owlbear_repaired", "cube_spike_120k",
                   "cavity_sphere", "cavity_owl_sub5", "inverted_sphere", "clean_cube"]
CAVITY_OWL_VOLUME = 4110.054467
CAVITY_OWL_TOL = 0.01
UNCHECKED_NOTE = "not checked for meshes above"
UNCHECKED_CODE = "self_intersections_unchecked"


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
                  "inverted_shells": cmi.get("inverted_shells"), "cavity_shells": cmi.get("cavity_shells")},
        "cm_out": {"strict": cmo.get("strict"), "volume": cmo.get("signed_volume"),
                   "watertight": cmo.get("watertight"), "components": cmo.get("connected_components"),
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
# UX_DELTA §1.2 exact Result sentences (fixture -> expected)
RESULT_EXPECT = {
    "dragon_repaired": ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                        "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX),
    "dragon_raw": ("Result: Partially repaired — 5 found, 4 fixed, 1 remaining (self-intersections). "
                   "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX),
    "owlbear_repaired": ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                         "Mesh is watertight but not cleanly printable. " + THIN_SUFFIX),
    "cube_spike_120k": ("Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). "
                        "Mesh is watertight but not cleanly printable."),
    "owlbear_raw": ("Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, "
                    "self-intersections). Mesh is NOT watertight."),
}
ISSUE_COUNTS = {
    "dragon_repaired": (1, 0, 1), "dragon_raw": (5, 4, 1), "owlbear_repaired": (1, 0, 1),
    "owlbear_raw": (8, 6, 2), "cube_spike_120k": (1, 0, 1),
}
WARNINGS_EXPECT = {"dragon_repaired": 1, "dragon_raw": 1, "owlbear_repaired": 2,
                   "owlbear_raw": 0, "cube_spike_120k": 0}


def evaluate_probes(summary, stage="r1"):
    probes = summary.get("probes") or {}
    v = {n: probe_view(probes.get(n)) for n in ALL_PROBES}
    raw = {n: ((probes.get(n) or {}).get("report") or {}) for n in ALL_PROBES}
    checks = {}
    notes = {}

    def add(name, ok, why=""):
        checks[name] = bool(ok)
        if why:
            notes[name] = why

    add("runner_ok", summary.get("ok") is True and summary.get("errors") == [],
        f"errors={summary.get('errors')}")
    add("all_probes_present", all(n in probes and probes[n].get("report") is not None for n in ALL_PROBES),
        f"missing={[n for n in ALL_PROBES if n not in probes or probes[n].get('report') is None]}")
    add("fixture_pins_match",
        all(f.get("sha_match") for f in (summary.get("owner_fixtures") or {}).values())
        and all(f.get("sha_match") for f in (summary.get("generated_fixtures") or {}).values()),
        f"owner={ {k: f.get('sha_match') for k, f in (summary.get('owner_fixtures') or {}).items()} } "
        f"gen={ {k: f.get('sha_match') for k, f in (summary.get('generated_fixtures') or {}).items()} }")
    add("no_probe_timeout", not any(v[n]["timeout"] for n in ALL_PROBES if n in probes))

    # ---------------- Branch A: check ran, honest counts ----------------
    add("branch_a_checked_true",
        all(v[n]["pre_checked"] is True and v[n]["post_checked"] is True for n in BRANCH_A),
        str({n: (v[n]["pre_checked"], v[n]["post_checked"]) for n in BRANCH_A}))
    add("branch_a_counts_equal_ungated_probe",
        all(v[n]["pre_si"] == v[n]["pair_in"]["count"] and v[n]["post_si"] == v[n]["pair_out"]["count"]
            for n in BRANCH_A),
        str({n: (v[n]["pre_si"], v[n]["pair_in"]["count"], v[n]["post_si"], v[n]["pair_out"]["count"])
             for n in BRANCH_A}))
    for n in ("dragon_raw", "dragon_repaired"):
        okd = v[n]["pair_in"]["count"] == DRAGON_PAIRS and v[n]["pair_out"]["count"] == DRAGON_PAIRS
        ok_counts = okd if n == "dragon_raw" else (ok_counts and okd)
    ok_counts &= v["cube_spike_120k"]["pair_in"]["count"] == v["cube_spike_120k"]["pair_out"]["count"] \
        and (v["cube_spike_120k"]["pair_in"]["count"] or 0) > 0
    owl_raw = v["owlbear_raw"]
    owl_rep = v["owlbear_repaired"]
    if stage == "r1":
        ok_counts &= owl_raw["pair_in"]["count"] == OWLBEAR_RAW_PRE and owl_raw["pair_out"]["count"] == OWLBEAR_RAW_POST["r1"]
        ok_counts &= owl_rep["pair_in"]["count"] == OWLBEAR_REPAIRED_PRE and owl_rep["pair_out"]["count"] == OWLBEAR_REPAIRED_PRE
    else:
        post_raw = owl_raw["pair_out"]["count"] or 0
        post_rep = owl_rep["pair_out"]["count"] or 0
        ok_counts &= owl_raw["pair_in"]["count"] == OWLBEAR_RAW_PRE and 785 <= post_raw <= 1035 and post_raw < 1037
        ok_counts &= owl_rep["pair_in"]["count"] == OWLBEAR_REPAIRED_PRE and 1020 <= post_rep <= OWLBEAR_REPAIRED_PRE
    add("branch_a_expected_pair_counts", ok_counts,
        str({n: (v[n]["pair_in"]["count"], v[n]["pair_out"]["count"]) for n in BRANCH_A}) + f" stage={stage}")
    add("branch_a_verdicts_not_repaired",
        all(v[n]["verdict"] in ("partially_repaired", "could_not_repair")
            and v[n]["status"] == v[n]["verdict"] and v[n]["exit"] == 1 for n in BRANCH_A),
        str({n: (v[n]["verdict"], v[n]["status"], v[n]["exit"]) for n in BRANCH_A}))

    def residual_ok(n):
        x = v[n]
        si = x["si_issue"] or {}
        return (si.get("severity") == "blocking" and si.get("outcome") in ("unfixed", "partial")
                and si.get("count") == x["post_si"] and (x["issues_remaining"] or 0) >= 1)

    add("branch_a_residual_blocking_issue", all(residual_ok(n) for n in BRANCH_A),
        str({n: ((v[n]["si_issue"] or {}).get("severity"), (v[n]["si_issue"] or {}).get("outcome"))
             for n in BRANCH_A}))
    add("branch_a_issue_arithmetic",
        all((v[n]["issues_found"], v[n]["issues_fixed"], v[n]["issues_remaining"]) == ISSUE_COUNTS[n]
            for n in BRANCH_A),
        str({n: (v[n]["issues_found"], v[n]["issues_fixed"], v[n]["issues_remaining"]) for n in BRANCH_A}))

    no_note_ok = True
    for n in BRANCH_A:
        x = v[n]
        ln = (x["result_line"] or "").lower()
        texts = " ".join(str(i.get("found") or "") + " " + str(i.get("fixed") or "") for i in x["issues"]).lower()
        no_note_ok &= all(code != UNCHECKED_CODE for code, _lvl, _m in x["notes"])
        no_note_ok &= UNCHECKED_NOTE not in ln and "not checked" not in texts
    add("branch_a_no_unchecked_note", no_note_ok)

    # ---------------- Branch A: exact copy (UX_DELTA §1.1/§1.2) ----------------
    exact_targets = list(BRANCH_A)
    found_ok = True
    fixed_ok = True
    detail_ok = True
    legacy_ok = True
    for n in exact_targets:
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
        str({n: (v[n]["si_issue"] or {}).get("found") for n in exact_targets}))
    add("branch_a_could_not_fix_line_exact", fixed_ok,
        str({n: (v[n]["si_issue"] or {}).get("fixed") for n in exact_targets}))
    add("branch_a_issue_detail_intersecting_pairs", detail_ok)
    add("branch_a_legacy_issue_found_message", legacy_ok)

    res_exact = dict(RESULT_EXPECT)
    add("branch_a_result_line_exact",
        all(v[n]["result_line"] == exp for n, exp in res_exact.items()),
        str({n: {"got": v[n]["result_line"], "want": exp} for n, exp in res_exact.items()
             if v[n]["result_line"] != exp}))
    add("branch_a_result_never_repaired",
        all("Result: Repaired" not in (v[n]["result_line"] or "")
            and "Result: Already clean" not in (v[n]["result_line"] or "")
            and "Result: Checked" not in (v[n]["result_line"] or "") for n in BRANCH_A),
        str({n: v[n]["result_line"] for n in BRANCH_A}))
    add("branch_a_warnings_count",
        all(v[n]["warnings_result"] == WARNINGS_EXPECT[n] for n in BRANCH_A),
        str({n: v[n]["warnings_result"] for n in BRANCH_A}))
    add("branch_a_no_overlapping_shells_copy",
        all("overlapping shell" not in json.dumps(v[n]["issues"]).lower() for n in BRANCH_A),
        str({n: [i.get("fixed") for i in v[n]["issues"] if "overlapping shell" in str(i.get("fixed")).lower()]
             for n in BRANCH_A}))
    add("branch_a_thin_walls_kept",
        all((v[n]["thin_issue"] or {}).get("outcome") == "unchanged"
            and ((v[n]["thin_issue"] or {}).get("count") or 0) > 0
            for n in ("dragon_raw", "dragon_repaired", "owlbear_repaired")),
        str({n: ((v[n]["thin_issue"] or {}).get("count"), (v[n]["thin_issue"] or {}).get("found"))
             for n in ("dragon_raw", "dragon_repaired", "owlbear_repaired")}))
    add("branch_a_kernel_valid",
        all(v[n]["kernel_valid"] is True for n in ("dragon_raw", "dragon_repaired", "owlbear_repaired",
                                                   "cube_spike_120k")),
        str({n: v[n]["kernel_valid"] for n in BRANCH_A}))
    add("branch_a_outputs_strict",
        all(v[n]["cm_out"].get("strict") is True for n in BRANCH_A if n != "owlbear_raw"),
        str({n: v[n]["cm_out"].get("strict") for n in BRANCH_A}))
    if stage == "r2":
        # D-F13-7: watertight is the hard constraint; the DR9-F2 fixes must beat the baseline
        # one-pass count (1,037) and keep every addition attributable (fill residual floors).
        add("r2_owlbear_pairs_reduced_with_watertight",
            (v["owlbear_raw"]["pair_out"]["count"] or 9999) < 1037
            and v["owlbear_raw"]["pair_out"]["count"] >= 785
            and v["owlbear_repaired"]["pair_out"]["count"] <= OWLBEAR_REPAIRED_PRE,
            str((v["owlbear_raw"]["pair_in"]["count"], v["owlbear_raw"]["pair_out"]["count"],
                 v["owlbear_repaired"]["pair_in"]["count"], v["owlbear_repaired"]["pair_out"]["count"])))

    # ---------------- DR9-F1 cavity ----------------
    def cavity_volume(n, tol):
        return (_close(v[n]["pair_out"]["volume"], v[n]["pair_in"]["volume"], tol)
                and _close(v[n]["pair_out"]["volume"], v[n]["volume_after"], tol)
                and _close(v[n]["pair_in"]["volume"], v[n]["volume_before"], tol))

    add("cavity_sphere_volume_preserved", cavity_volume("cavity_sphere", 1e-3),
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
    # No geometry change: the repaired mesh must keep its triangles and volume. Exit code may be 1
    # for cavity_owl_sub5 (it carries the owlbear's 1,055 residual pairs -> could_not_repair).
    add("cavity_no_geometry_change",
        all(v[n]["geometry_changed"] is False
            and v[n]["triangles_before"] == v[n]["triangles_after"] for n in CAVITY),
        str({n: (v[n]["geometry_changed"], v[n]["exit"], v[n]["triangles_before"], v[n]["triangles_after"])
             for n in CAVITY}))
    add("cavity_sphere_status_exact",
        v["cavity_sphere"]["verdict"] in ("clean", "checked") and v["cavity_sphere"]["exit"] == 0
        and v["cavity_sphere"]["result_line"] == "Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.",
        str((v["cavity_sphere"]["verdict"], v["cavity_sphere"]["exit"], v["cavity_sphere"]["result_line"])))
    # owl_sub5_out carries the owlbear's inherited 1,055 pairs: under Branch A it may honestly
    # stay could_not_repair (self-intersections residual) but must not flip the cavity.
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
        str({n: v[n]["cm_out"].get("strict") for n in ALL_PROBES}))

    baseline = load_json(BASELINE_SUMMARY) if BASELINE_SUMMARY.is_file() else None
    if baseline:
        bv = {n: probe_view((baseline.get("probes") or {}).get(n)) for n in ALL_PROBES}
        notes["baseline_compare"] = {
            "dragon_raw": {"baseline_verdict": bv["dragon_raw"]["verdict"], "baseline_result": bv["dragon_raw"]["result_line"]},
            "owlbear_raw": {"baseline_verdict": bv["owlbear_raw"]["verdict"], "baseline_result": bv["owlbear_raw"]["result_line"]},
            "cavity_sphere": {"baseline_volume": [bv["cavity_sphere"]["volume_before"], bv["cavity_sphere"]["volume_after"]]},
            "cavity_owl_sub5": {"baseline_volume": [bv["cavity_owl_sub5"]["volume_before"], bv["cavity_owl_sub5"]["volume_after"]]},
        }
    return {"ok": all(checks.values()), "checks": checks, "notes": notes, "views": v}


def step_probes(ctx):
    out = ctx["out"]
    pdir = out / "probes"
    pdir.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "probes_work"
    work.mkdir(parents=True, exist_ok=True)
    r = run_cmd(["python3", PROBES, "--fettle-bin", ctx["fettle_bin"], "--pair-probe", ctx["pair_probe"],
                 "--fixtures", ctx["fixtures"], "--out", pdir, "--work", work,
                 "--timeout", str(ctx["timeout"])], ctx["timeout"] * 6 + 900)
    summary = load_json(pdir / "summary.json") or {}
    ev = evaluate_probes(summary, stage=ctx["stage"])
    checks = ev["checks"]
    checks["runner_exit_zero"] = r["exit"] == 0
    checks["summary_written"] = bool(summary)
    return {
        "ok": all(checks.values()), "checks": checks, "notes": ev["notes"],
        "wall_s": r["wall_s"], "exit": r["exit"], "stage": ctx["stage"],
        "probes": {n: {k: ev["views"][n][k] for k in (
            "exit", "wall_s", "verdict", "result_line", "pre_checked", "post_checked", "pre_si", "post_si",
            "pair_in", "pair_out", "si_issue", "thin_issue", "volume_before", "volume_after", "notes",
            "cm_in", "cm_out", "pre_inverted", "post_inverted", "triangles_before", "triangles_after")}
            for n in ALL_PROBES if n in ev["views"]},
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
    return {
        "ok": all(checks.values()), "checks": checks, "exit": r["exit"], "wall_s": r["wall_s"],
        "steps": {s: {"ok": (steps.get(s) or {}).get("ok"), "elapsed_s": (steps.get(s) or {}).get("elapsed_s"),
                      "checks": (steps.get(s) or {}).get("checks")} for s in FIX9_TARGETED},
        "repair_honesty_branches": branches,
        "stdout_tail": r["stdout"][-1200:], "stderr_tail": r["stderr"][-800:],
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
    ap.add_argument("--fixtures", default=str(FIXTURES))
    ap.add_argument("--work-dir", default=None)
    ap.add_argument("--scratch-bool", default=str(SCRATCH_BOOL))
    ap.add_argument("--timeout", type=int, default=900)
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
        "fixtures": str(Path(args.fixtures).resolve()),
        "work_dir": work_dir, "scratch_bool": args.scratch_bool, "timeout": args.timeout,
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
