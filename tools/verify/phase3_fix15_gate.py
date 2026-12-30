#!/usr/bin/env python3
"""Phase 3.8-fix 8 (phase3-fix15) R15-T3 gate — DR-F14-1 local seam remesh acceptance gate.

Stages:
  baseline  pin 400fca3 (= fix14 code 8ee9867): the clean-state acceptance checks are
            EXPECTED to fail (owner ship partial: 25 pairs / 6 NM vertices) and every
            control/regression check to pass -> negative self-test; exit 0 when the
            self-test matches exactly.
  after     candidate fix pin (R2/R3): EVERY check must pass (exit 0): owner ship clean
            state (exit 0, status repaired, 0 pairs, strict, volume within D-F15-4,
            3 shells with the small shells intact, 362 thin-wall advisory, exact Result
            sentence, <= 10 s wall, deterministic, idempotent, STL-roundtrip clean);
            --deep on the repaired output clean no-op; --deep on the original also clean;
            controls unchanged; regression fixtures unchanged-or-ruled (--allowed-deltas);
            corpus 321 histogram identical-or-ruled; hygiene checks.

Steps: probes (phase3_fix15_probes.py), fixtures (phase3_fix13_probes.py at the pin vs the
fix14-final reference), corpus_sweep (phase3_fix8_corpus_sweep.py), checks (fmt, clippy
-D warnings, layers, license, SPDX, docs 27/27, cargo test --workspace, release build,
static audit; run in --checks-root, a clean git-archive tree of the pin).

Right-sized per D-F15-7: this phase's probes + touched tests + owner fixtures + generated
corpus + hygiene; no earlier fix gates.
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

# Reuse the fix14 gate's tester helpers / hygiene + corpus steps (same conventions).
_spec = importlib.util.spec_from_file_location("g14", str(HERE / "phase3_fix14_gate.py"))
g14 = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(g14)

run_cmd = g14.run_cmd
sha256_file = g14.sha256_file
load_json = g14.load_json
get = g14.get
issue_by = g14.issue_by

PROBES = HERE / "phase3_fix15_probes.py"
FIX13_PROBES = HERE / "phase3_fix13_probes.py"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix15"
OWNER = SCRATCH / "owner" / "DnD_-_Ship_2.stl"
FIXTURES_DIR = SCRATCH / "tester" / "fixtures"
PAIR_PROBE = HERE / "pair_probe" / "target" / "release" / "pair_probe"
F = ROOT / "target" / "release" / "fettle"
BASELINE_SWEEP_FIX14 = ROOT / "tools" / "verify" / "results" / "phase3-fix14" / "baseline" / "corpus_sweep.json"
BASELINE_SWEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix15" / "baseline" / "corpus_sweep.json"

OWNER_VOL = 690938.503316
VOL_TOL_ABS = OWNER_VOL * 1e-4  # D-F15-4: 0.01% of input volume (69.093850 mm3)
SMALL_SHELL_TOL = 0.01          # mm3 (D-F15-4: non-zone shells unchanged to <= 0.01)
SMALL_SHELL_TRIS = (2432, 2436)  # sorted by signed volume desc (681.166910 > 681.164963)
RUNTIME_BUDGET_S = 10.0         # D-F15-5 (initial)
THIN_THR = 0.8
# Thin-wall advisory expectation: baseline 362 areas / detail min 0.01; after the seam
# repair (D-F15-11) 360 areas with detail min 0.012 mm (display 0.01 mm, fmt_mm_short).
THIN_BASELINE = (362, 0.01)
THIN_AFTER = (360, 0.012)

# The state the phase must not regress: fix14 final pin 8ee9867 (tools/verify/results/
# phase3-fix14/after_r2/fix13_probes/summary.json) - (pairs before, pairs after).
FIX14_REF = {
    "dragon_raw": (1401, 1401), "dragon_repaired": (1401, 1401), "dragon_raw_deep": (1401, 1401),
    "owlbear_raw": (785, 960), "owlbear_raw_deep": (785, 975), "owlbear_repaired": (1055, 1055),
    "cube_spike_120k": (6, 6),
}
# cavity/geometry references from the same fix14-final summary (volume, verdict, shells)
FIX14_GEOM_REF = {
    "cavity_sphere": {"volume": 31363.279354496583, "verdict": "checked", "shells": 2},
    "cavity_owl_sub5": {"volume": 4110.054449226217, "verdict": "could_not_repair", "shells": 5},
    "inverted_sphere": {"volume": 33507.634605681844, "verdict": "repaired", "shells": 1},
    "clean_cube": {"volume": 999.9999999998299, "verdict": "clean", "shells": 1},
}

# Clean-state acceptance checks that MUST fail at the baseline pin 400fca3 (negative
# self-test): owner repair is only partial there (25 pairs / 6 NM vertices remain).
EXPECTED_FAIL_AT_BASELINE = [
    "owner_normal_exit0",
    "owner_normal_status_repaired",
    "owner_normal_counts",
    "owner_normal_pairs_zero",
    "owner_normal_strict_topology",
    "owner_normal_result_sentence",
    "owner_normal_idempotent",
    "owner_normal_roundtrip",
    "owner_deep_original_clean",
    "owner_deep_repaired_noop",
]


# ----------------------------------------------------------------------------------
# evaluation helpers
# ----------------------------------------------------------------------------------

def fmt_mm_short(v):
    """fettle_repair::fmt_mm_short: {:.2} then strip trailing zeros / dot."""
    s_ = f"{float(v):.2f}"
    if "." in s_:
        s_ = s_.rstrip("0").rstrip(".")
    return "0" if s_ == "-0" else s_


def thin_suffix15(min_mm, thr):
    return (f"Warning: thin walls — thinnest {fmt_mm_short(min_mm)} mm < "
            f"{fmt_mm_short(thr)} mm.")


def build_result_sentence(rep, thin=None):
    """Expected Result sentence for a clean repair (rebuilt from the report, not the
    report's own stdout): `Result: Repaired — {f} found, {x} fixed, 0 remaining. Mesh is
    watertight.` + optional ` Warning: thin walls — thinnest {m} mm < {t} mm.`"""
    res = (rep or {}).get("result") or {}
    f, x, r = res.get("issues_found"), res.get("issues_fixed"), res.get("issues_remaining")
    if r != 0:
        return None
    base = f"Result: Repaired — {f} found, {x} fixed, 0 remaining. Mesh is watertight."
    if thin:
        det = thin.get("detail") or {}
        base += " " + thin_suffix15(det.get("min_thickness_mm"), det.get("threshold_mm"))
    return base


def thin_advisory(rec):
    """thin_walls advisory present, warning/unchanged, exact found sentence; returns
    (ok, detail)."""
    issue = issue_by(rec, "thin_walls")
    if issue is None:
        return False, "no thin_walls issue"
    det = issue.get("detail") or {}
    areas, mn, thr = det.get("areas"), det.get("min_thickness_mm"), det.get("threshold_mm")
    ok = (issue.get("severity") == "warning" and issue.get("outcome") == "unchanged"
          and areas is not None and issue.get("count") == areas and thr == THIN_THR
          and mn is not None
          and issue.get("found") == g14.thin_found_text(areas, float(mn), float(thr))
          and not (issue.get("fixed") or ""))
    return bool(ok), {"severity": issue.get("severity"), "outcome": issue.get("outcome"),
                      "count": issue.get("count"), "detail": det, "found": issue.get("found")}


def clean_state(rec):
    """Acceptance booleans for a repair record expected to end fully clean."""
    rep = rec.get("report") or {}
    res = rep.get("result") or {}
    po = rec.get("pair_output") or {}
    diag = po.get("diag") or {}
    issues = rep.get("issues") or []
    blocking_unresolved = [i.get("category") for i in issues
                           if i.get("severity") == "blocking" and i.get("outcome") != "fixed"]
    thin = issue_by(rec, "thin_walls")
    thin_ok, thin_detail = thin_advisory(rec)
    out = {
        "exit0": rec.get("exit") == 0,
        "status_repaired": (res.get("status") == "repaired" and rep.get("verdict") == "repaired"
                            and not blocking_unresolved),
        "counts": (res.get("issues_found") == 2 and res.get("issues_fixed") == 2
                   and res.get("issues_remaining") == 0 and res.get("warnings") == 2),
        "pairs_zero": (get(po, "pairs", "count") == 0 and diag.get("self_intersections") == 0
                       and po.get("strict_watertight") is True),
        "strict": (po.get("strict_watertight") is True
                   and diag.get("boundary_edges") == 0 and diag.get("non_manifold_edges") == 0
                   and diag.get("non_manifold_vertices") == 0
                   and diag.get("inconsistent_edges") == 0
                   and diag.get("degenerate_triangles") == 0
                   and (diag.get("duplicate_faces") or 0) == 0),
    }
    exp_line = build_result_sentence(rep, thin if thin is not None else None)
    out["result_sentence"] = bool(rec.get("result_line") is not None and exp_line is not None
                                  and rec.get("result_line") == exp_line and thin_ok)
    out["_thin_ok"] = thin_ok
    out["_thin_detail"] = thin_detail
    out["_expected_line"] = exp_line
    return out


def evaluate_probes(summary, stage="baseline", baseline_summary=None):
    p = summary.get("probes") or {}
    checks = {}
    notes = {}

    def add(name, ok, why=None):
        checks[name] = bool(ok)
        if why is not None:
            notes[name] = why

    raw = p.get("owner_raw") or {}
    raw_pair = raw.get("pair") or {}
    raw_diag = raw_pair.get("diag") or {}
    add("owner_raw_facts",
        raw.get("sha_matches_pin") is True and raw_pair.get("triangles") == 24918
        and raw_diag.get("shells") == 3 and raw_diag.get("non_manifold_vertices") == 12
        and get(raw_pair, "pairs", "count") == 29 and raw_diag.get("boundary_edges") == 0
        and raw_diag.get("non_manifold_edges") == 0 and raw_diag.get("self_intersections") == 29
        and abs((raw_pair.get("signed_volume") or 0) - OWNER_VOL) < 0.01,
        f"raw={ {k: raw_diag.get(k) for k in ('shells','non_manifold_vertices','boundary_edges','non_manifold_edges')} } pairs={get(raw_pair,'pairs','count')} vol={raw_pair.get('signed_volume')}")

    n = p.get("owner_normal") or {}
    rep = n.get("report") or {}
    res = rep.get("result") or {}
    po = n.get("pair_output") or {}
    diag = po.get("diag") or {}
    vol = n.get("volume") or {}
    cs = clean_state(n)

    add("owner_normal_exit0", cs["exit0"], f"exit={n.get('exit')}")
    add("owner_normal_status_repaired", cs["status_repaired"],
        f"verdict={rep.get('verdict')} status={res.get('status')} issues="
        f"{[(i.get('category'), i.get('outcome')) for i in (rep.get('issues') or [])]}")
    add("owner_normal_counts", cs["counts"],
        f"found={res.get('issues_found')} fixed={res.get('issues_fixed')} "
        f"remaining={res.get('issues_remaining')} warnings={res.get('warnings')}")
    add("owner_normal_pairs_zero", cs["pairs_zero"],
        f"pairs={get(po, 'pairs', 'count')} diag_si={diag.get('self_intersections')} "
        f"strict={po.get('strict_watertight')}")
    add("owner_normal_strict_topology", cs["strict"],
        str({k: diag.get(k) for k in ('strict_watertight', 'boundary_edges', 'non_manifold_edges',
                                      'non_manifold_vertices', 'inconsistent_edges',
                                      'degenerate_triangles', 'duplicate_faces')}))
    add("owner_normal_result_sentence", cs["result_sentence"],
        f"got={n.get('result_line')!r} want={cs['_expected_line']!r} thin={cs['_thin_detail']}")
    add("owner_normal_volume_tolerance",
        vol.get("dV") is not None and abs(vol.get("dV")) <= VOL_TOL_ABS,
        f"dV={vol.get('dV')} abs_tol={VOL_TOL_ABS} ppm={vol.get('dV_ppm_of_in')}")
    sh = vol.get("shells") or {}
    per = sh.get("per_shell") or []
    small = per[1:] if len(per) >= 3 else []
    small_ok = (sh.get("count_in") == 3 and sh.get("count_out") == 3 and len(per) == 3
                and all(abs(x.get("dV") or 0) <= SMALL_SHELL_TOL for x in small)
                and [x["out"].get("triangles") for x in small] == list(SMALL_SHELL_TRIS))
    add("owner_normal_shells_intact", small_ok,
        f"counts={sh.get('count_in')}->{sh.get('count_out')} per_shell="
        f"{[(x['in'].get('signed_volume'), x['out'].get('signed_volume'), x['out'].get('triangles')) for x in per]}")
    add("owner_normal_thin_advisory", cs["_thin_ok"], str(cs["_thin_detail"]))
    th_detail = cs["_thin_detail"] if isinstance(cs["_thin_detail"], dict) else {}
    th_min = ((th_detail.get("detail") or {}).get("min_thickness_mm") or 0.0)
    exp_areas, exp_min = THIN_AFTER if stage == "after" else THIN_BASELINE
    add("owner_normal_thin_count",
        th_detail.get("count") == exp_areas and abs(th_min - exp_min) < 1e-9,
        f"got=({th_detail.get('count')}, {th_min}) want=({exp_areas}, {exp_min}) detail={th_detail}")
    add("owner_normal_no_residue_notes",
        not (rep.get("notes") or [])
        and "self_intersections_unchecked" not in json.dumps(rep.get("notes") or [])
        and "deep_repair_no_progress" not in json.dumps(rep.get("notes") or []),
        f"notes={rep.get('notes')}")
    add("owner_normal_runtime_budget", (n.get("wall_s") or 1e9) <= RUNTIME_BUDGET_S,
        f"wall_s={n.get('wall_s')} budget={RUNTIME_BUDGET_S}")
    rr = n.get("rerun") or {}
    add("owner_normal_deterministic",
        rr.get("output_equal") is True and rr.get("report_equal") is True,
        f"out_equal={rr.get('output_equal')} report_equal={rr.get('report_equal')} "
        f"sha={n.get('output_sha256')} rerun={rr.get('output_sha256')}")
    idem = n.get("idempotent") or {}
    idem_po = idem.get("pair_output") or {}
    add("owner_normal_idempotent",
        idem.get("exit") == 0 and get(idem, "result", "status") in ("clean", "checked")
        and get(idem, "result", "issues_found") in (0, None)
        and get(idem, "result", "issues_remaining") in (0, None)
        and not (idem.get("actions_taken") or [])
        and get(idem_po, "pairs", "count") == 0 and idem_po.get("strict_watertight") is True,
        f"exit={idem.get('exit')} status={get(idem, 'result', 'status')} "
        f"actions={idem.get('actions_taken')} pairs={get(idem_po, 'pairs', 'count')} "
        f"result={idem.get('result_line')!r}")
    add("owner_normal_roundtrip",
        n.get("output_exists") is True and get(po, "pairs", "count") == 0
        and diag.get("self_intersections") == 0 and diag.get("boundary_edges") == 0
        and diag.get("non_manifold_edges") == 0 and diag.get("non_manifold_vertices") == 0
        and diag.get("inconsistent_edges") == 0 and diag.get("degenerate_triangles") == 0
        and po.get("strict_watertight") is True,
        f"saved STL re-read by pair_probe: pairs={get(po, 'pairs', 'count')} strict={po.get('strict_watertight')}")

    # --deep on the original ship -> clean outcome too
    d = p.get("owner_deep_original") or {}
    drep = d.get("report") or {}
    dres = drep.get("result") or {}
    dpo = d.get("pair_output") or {}
    ddiag = dpo.get("diag") or {}
    ddeep = drep.get("deep") or {}
    dcs = clean_state(d)
    add("owner_deep_original_clean",
        dcs["exit0"] and dcs["status_repaired"] and dcs["counts"] and dcs["pairs_zero"]
        and dcs["strict"] and dcs["result_sentence"] and ddcs_thin_ok(d, dcs)
        and ddeep.get("stopped") == "clean" and (ddeep.get("rounds") or 0) >= 1
        and ddeep.get("watertight") is True and not (drep.get("notes") or []),
        f"exit={d.get('exit')} verdict={drep.get('verdict')} pairs={get(dpo, 'pairs', 'count')} "
        f"deep={ddeep} result={d.get('result_line')!r}")
    dvol = d.get("volume") or {}
    add("owner_deep_original_volume_tolerance",
        dvol.get("dV") is not None and abs(dvol.get("dV")) <= VOL_TOL_ABS,
        f"dV={dvol.get('dV')}")

    # --deep on the repaired output -> clean no-op
    dr = p.get("owner_deep_repaired") or {}
    drrep = dr.get("report") or {}
    drres = drrep.get("result") or {}
    drpo = dr.get("pair_output") or {}
    drdeep = drrep.get("deep") or {}
    add("owner_deep_repaired_noop",
        dr.get("exit") == 0 and drres.get("status") in ("clean", "checked")
        and drrep.get("verdict") in ("clean", "checked")
        and drres.get("issues_remaining") == 0
        and drdeep.get("stopped") == "clean" and drdeep.get("rounds") == 1
        and drdeep.get("watertight") is True and get(drpo, "pairs", "count") == 0
        and drpo.get("strict_watertight") is True
        and not (drrep.get("notes") or []),
        f"exit={dr.get('exit')} status={drres.get('status')} deep={drdeep} "
        f"pairs={get(drpo, 'pairs', 'count')} result={dr.get('result_line')!r}")

    # ---- controls (P5): unchanged behaviour ----
    cb = p.get("clean_box_repair") or {}
    cbr = cb.get("report") or {}
    cbd = p.get("clean_box_deep") or {}
    cbdr = cbd.get("report") or {}
    cbdr_deep = cbdr.get("deep") or {}
    add("clean_box_clean",
        cb.get("exit") == 0 and cbr.get("verdict") == "clean"
        and (cb.get("result_line") or "").startswith("Result: Already clean")
        and get(cb, "pair_output", "pairs", "count") == 0
        and issue_by(cb, "thin_walls") is None
        and cbd.get("exit") == 0 and cbdr.get("verdict") == "clean"
        and cbdr_deep.get("stopped") == "clean" and cbdr_deep.get("rounds") == 1,
        f"repair={cb.get('result_line')!r} deep={cbdr_deep} deep_result={cbd.get('result_line')!r}")
    bt = p.get("bowtie_thin") or {}
    bt_thin_ok, bt_det = thin_issue_ok15(bt, expect_areas=2, expect_min=0.4)
    add("bowtie_thin_advisory_unchanged",
        bt.get("exit") == 1 and (bt.get("report") or {}).get("verdict") == "could_not_repair"
        and get(bt, "pair_output", "pairs", "count") == 0
        and get(bt, "pair_output", "diag", "non_manifold_vertices") == 1
        and bt_thin_ok and g14.thin_suffix(0.4, 0.8) in (bt.get("result_line") or ""),
        f"exit={bt.get('exit')} verdict={(bt.get('report') or {}).get('verdict')} thin={bt_det} "
        f"result={bt.get('result_line')!r}")
    cpt = p.get("closed_pin_thin") or {}
    cpt_thin_ok, cpt_det = thin_issue_ok15(cpt, expect_areas=1, expect_min=0.03)
    add("closed_pin_thin_advisory_unchanged",
        cpt.get("exit") == 1 and (cpt.get("report") or {}).get("verdict") == "could_not_repair"
        and get(cpt, "pair_output", "pairs", "count") == 0
        and get(cpt, "pair_output", "diag", "non_manifold_vertices") == 1
        and cpt_thin_ok and g14.thin_suffix(0.03, 0.8) in (cpt.get("result_line") or ""),
        f"exit={cpt.get('exit')} verdict={(cpt.get('report') or {}).get('verdict')} thin={cpt_det} "
        f"result={cpt.get('result_line')!r}")

    # ---- repeatability P7 ----
    xb = p.get("cross_bowtie") or {}
    xbr = xb.get("report") or {}
    xbrr = xb.get("rerun") or {}
    xb_idem = xb.get("idempotent") or {}
    add("cross_bowtie_repaired",
        xb.get("exit") == 0 and xbr.get("verdict") == "repaired"
        and get(xb, "pair_output", "pairs", "count") == 0
        and xb.get("pair_output", {}).get("strict_watertight") is True
        and (xb.get("result_line") or "").startswith("Result: Repaired"),
        f"exit={xb.get('exit')} verdict={xbr.get('verdict')} result={xb.get('result_line')!r}")
    xb_idem_rep = xb_idem.get("report") or {}
    add("cross_bowtie_deterministic_idempotent",
        xbrr.get("output_equal") is True and xbrr.get("report_equal") is True
        and xb_idem.get("exit") == 0
        and get(xb_idem_rep, "result", "status") in ("clean", "checked")
        and not (xb_idem_rep.get("actions_taken") or [])
        and get(xb_idem, "pair_output", "pairs", "count") == 0,
        f"rerun_out_eq={xbrr.get('output_equal')} rerun_rep_eq={xbrr.get('report_equal')} "
        f"idem_exit={xb_idem.get('exit')} idem_status={get(xb_idem_rep, 'result', 'status')} "
        f"idem_actions={xb_idem_rep.get('actions_taken')}")
    cs_ = p.get("cube_spike_120k") or {}
    cs_rr = cs_.get("rerun") or {}
    cs_pairs_in = get(cs_, "pair_input", "pairs", "count")
    cs_pairs_out = get(cs_, "pair_output", "pairs", "count")
    add("cube_spike_deterministic_honest",
        cs_rr.get("output_equal") is True and cs_rr.get("report_equal") is True
        and cs_pairs_in is not None and cs_pairs_out is not None
        and cs_pairs_out <= cs_pairs_in
        and not ((cs_.get("result_line") or "").startswith(("Result: Repaired", "Result: Checked"))
                 and cs_pairs_out > 0),
        f"in={cs_pairs_in} out={cs_pairs_out} out_eq={cs_rr.get('output_equal')} "
        f"rep_eq={cs_rr.get('report_equal')} result={(cs_.get('result_line') or '')[:90]!r}")

    if stage == "after":
        issues = rep.get("issues") or []
        order = [i.get("category") for i in issues]
        by = {i.get("category"): i for i in issues}
        si, nmv = by.get("self_intersections") or {}, by.get("nonmanifold_vertices") or {}
        disc, thin_i = by.get("disconnected_pieces") or {}, by.get("thin_walls") or {}
        add("owner_normal_issues_order",
            order == ["self_intersections", "nonmanifold_vertices", "disconnected_pieces",
                      "thin_walls"], str(order))
        add("owner_normal_copy_found_lines",
            si.get("found") == "Found 29 self-intersections (blocking) — faces pass through each other."
            and nmv.get("found") == "Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie)."
            and disc.get("found") == "Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional."
            and disc.get("fixed") == "Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts."
            and thin_i.get("found") == g14.thin_found_text(360, 0.012, 0.8),
            str({k: (by.get(k) or {}).get("found") for k in by})[:600])
        add("owner_normal_copy_fixed_lines",
            si.get("outcome") == "fixed" and nmv.get("outcome") == "fixed"
            and si.get("fixed") == "Fixed: resolved 29 self-intersections (rebuilt 4 seam zones)."
            and nmv.get("fixed") == "Fixed: resolved 12 non-manifold vertices."
            and si.get("count") == 29 and nmv.get("count") == 12
            and disc.get("outcome") == "unchanged" and thin_i.get("outcome") == "unchanged",
            f"si_fixed={si.get('fixed')!r} nm_fixed={nmv.get('fixed')!r}")
        add("owner_normal_issue_details",
            get(si, "detail", "found_pairs") == 29 and get(si, "detail", "intersecting_pairs") == 0
            and get(nmv, "detail", "remaining") == 0,
            f"si={si.get('detail')} nm={nmv.get('detail')}")
        acts = rep.get("actions_taken") or []
        add("owner_normal_action_exact",
            len(acts) == 1 and acts[0].get("code") == "remesh_seam_zones"
            and acts[0].get("count") == 4
            and acts[0].get("message") == "Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces.",
            json.dumps(acts, ensure_ascii=False)[:400])
        kn = n.get("kernel") or {}
        add("owner_normal_kernel_valid",
            kn.get("kernel_checked") is True and kn.get("kernel_valid") is True
            and rep.get("kernel_valid") is True
            and str(rep.get("kernel_status") or "").startswith("NoError"),
            f"kernel={kn} report_valid={rep.get('kernel_valid')} status={rep.get('kernel_status')}")
        fs = n.get("face_stats") or {}
        rc = fs.get("removed_components") or {}
        add("owner_normal_outside_zone",
            fs.get("identical") == 24763 and fs.get("removed") == 155 and fs.get("added") == 95
            and rc.get("unanchored_components") == 0 and (rc.get("count") or 0) >= 1,
            f"identical={fs.get('identical')} removed={fs.get('removed')} added={fs.get('added')} "
            f"components={rc.get('count')} sizes={rc.get('sizes')} "
            f"anchored={rc.get('anchored_components')} unanchored={rc.get('unanchored_components')} "
            f"pair_faces={rc.get('anchored_pair_faces')} nm_faces={rc.get('anchored_nm_faces')}")
        add("owner_deep_original_rounds1",
            ddeep.get("rounds") == 1 and ddeep.get("stopped") == "clean"
            and ddeep.get("watertight") is True, str(ddeep))
        d_acts = drep.get("actions_taken") or []
        add("owner_deep_original_same_result",
            d.get("result_line") == n.get("result_line")
            and len(d_acts) == 1 and d_acts[0].get("code") == "remesh_seam_zones"
            and d_acts[0].get("count") == 4,
            f"line={d.get('result_line')!r} acts={[(a.get('code'), a.get('count')) for a in d_acts]}")
        want_checked = ("Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight."
                        + " " + thin_suffix15(0.012, 0.8))
        add("owner_normal_rerun_copy",
            (idem.get("result_line") or "") == want_checked
            and get(idem, "result", "status") == "checked"
            and get(idem, "result", "issues_found") == 0
            and get(idem, "result", "issues_remaining") == 0,
            f"got={idem.get('result_line')!r} want={want_checked!r}")
        add("owner_deep_repaired_copy",
            (dr.get("result_line") or "") == want_checked and drres.get("status") == "checked"
            and not (drrep.get("actions_taken") or []),
            f"got={dr.get('result_line')!r} status={drres.get('status')} "
            f"acts={drrep.get('actions_taken')}")
        # controls byte-identical to the baseline probes at 400fca3
        base_probes = (baseline_summary or {}).get("probes") or {}
        ctrl_names = ("clean_box_repair", "clean_box_deep", "bowtie_thin", "closed_pin_thin",
                      "cross_bowtie", "cube_spike_120k")
        diffs = []
        for cname in ctrl_names:
            a_, b_ = p.get(cname) or {}, base_probes.get(cname) or {}
            for key in ("exit", "output_sha256"):
                if a_.get(key) != b_.get(key):
                    diffs.append([cname, key, a_.get(key), b_.get(key)])
            if (a_.get("report") or {}).get("verdict") != (b_.get("report") or {}).get("verdict"):
                diffs.append([cname, "verdict"])
        add("controls_byte_identical", bool(base_probes) and not diffs, str(diffs)[:500])
        # P5 rollback E2E (wavy dent: trigger+reference pass, loop mismatch -> rollback)
        wd = p.get("wavy_dent_rollback") or {}
        wdrep = wd.get("report") or {}
        wdacts = wdrep.get("actions_taken") or []
        wdsi = issue_by(wd, "self_intersections") or {}
        add("wavy_dent_rollback",
            wd.get("exit") == 1 and not any(a.get("code") == "remesh_seam_zones" for a in wdacts)
            and wdsi.get("outcome") in ("unfixed", "partial")
            and not (wd.get("result_line") or "").startswith(("Result: Repaired", "Result: Checked")),
            f"exit={wd.get('exit')} verdict={wdrep.get('verdict')} "
            f"acts={[a.get('code') for a in wdacts]} si={wdsi.get('outcome')} "
            f"pairs={get(wd, 'pair_input', 'pairs', 'count')}->{get(wd, 'pair_output', 'pairs', 'count')} "
            f"tris={get(wd, 'pair_input', 'triangles')}->{get(wd, 'pair_output', 'triangles')} "
            f"result={str(wd.get('result_line'))[:140]}")
        add("wavy_dent_geometry_kept",
            wd.get("output_exists") is True
            and get(wd, "pair_output", "triangles") == get(wd, "pair_input", "triangles") == 1200
            and get(wd, "pair_output", "pairs", "count") == get(wd, "pair_input", "pairs", "count"),
            f"tris_in={get(wd, 'pair_input', 'triangles')} "
            f"tris_out={get(wd, 'pair_output', 'triangles')} "
            f"pairs={get(wd, 'pair_input', 'pairs', 'count')}->{get(wd, 'pair_output', 'pairs', 'count')}")

    for k in list(checks):
        if k.startswith("_"):
            checks.pop(k)
    return {"ok": all(checks.values()), "checks": checks, "notes": notes}


def ddcs_thin_ok(rec, cs):
    """Deep-original result sentence already includes the thin suffix when the thin
    advisory is present (clean_state builds it from the issue)."""
    return cs.get("result_sentence") is True


def thin_issue_ok15(rec, expect_areas=None, expect_min=None, expect_thr=THIN_THR):
    ok, det = thin_advisory(rec)
    if not ok:
        return False, det
    d = det.get("detail") or {}
    if expect_areas is not None and d.get("areas") != expect_areas:
        return False, det
    if expect_min is not None and abs((d.get("min_thickness_mm") or 0) - expect_min) > 1e-9:
        return False, det
    if d.get("threshold_mm") != expect_thr:
        return False, det
    return True, det


# ----------------------------------------------------------------------------------
# steps
# ----------------------------------------------------------------------------------

def step_probes(ctx):
    out = ctx["out"] / "probes"
    out.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "probes_work"
    work.mkdir(parents=True, exist_ok=True)
    cmd = ["python3", str(PROBES), "--fettle-bin", ctx["fettle_bin"], "--pair-probe",
           ctx["pair_probe"], "--owner", ctx["owner"], "--out", str(out), "--work", str(work),
           "--timeout", str(ctx["timeout"])]
    for n in ctx.get("only_probes") or []:
        cmd += ["--only", n]
    r = run_cmd(cmd, ctx["timeout"] * 8 + 300)
    summ = load_json(out / "summary.json") or {}
    base_summ = load_json(ctx.get("baseline_probes") or "") if ctx.get("baseline_probes") else None
    ev = evaluate_probes(summ, stage=ctx["stage"], baseline_summary=base_summ)
    checks = dict(ev["checks"])
    checks["runner_exit_zero"] = r["exit"] == 0
    checks["summary_written"] = bool(summ) and bool(summ.get("probes"))
    return {"ok": all(checks.values()), "checks": checks, "notes": ev["notes"],
            "wall_s": r["wall_s"], "exit": r["exit"], "stage": ctx["stage"],
            "fettle_sha256": summ.get("fettle_sha256"), "owner_sha256": summ.get("owner_sha256"),
            "rollback_stub": summ.get("rollback_stub"),
            "stdout_tail": r["stdout"][-1500:], "stderr_tail": r["stderr"][-800:]}


def step_fixtures(ctx):
    """P4 regression fixtures at the pin vs the fix14-final reference (dragon, owlbear,
    cube_spike, cavities) — unchanged-or-ruled (--allowed-deltas)."""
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
        r = run_cmd(["python3", str(FIX13_PROBES), "--fettle-bin", ctx["fettle_bin"],
                     "--pair-probe", ctx["pair_probe"], "--fixtures", str(ctx["fixtures_dir"]),
                     "--out", str(out), "--work", str(work), "--timeout", str(ctx["timeout"])],
                    ctx["timeout"] * 12 + 600)
        summ = load_json(out / "summary.json") or {}
    probes = summ.get("probes") or {}
    allowed = ctx.get("allowed_deltas") or {}
    checks, deltas, problems = {}, {}, []

    # pairs / verdict deltas vs fix14-final reference
    for name, (pre_ref, post_ref) in FIX14_REF.items():
        rec = probes.get(name) or {}
        pin = get(rec, "pair_input", "data", "pairs", "count")
        pout = get(rec, "pair_output", "data", "pairs", "count")
        verdict = get(rec, "report", "verdict")
        res_line = rec.get("result_line") or ""
        deltas[name] = {"ref": [pre_ref, post_ref], "now": [pin, pout], "verdict": verdict,
                        "wall_s": rec.get("wall_s"),
                        "thin": [i.get("count") for i in (get(rec, "report", "issues") or [])
                                 if i.get("category") == "thin_walls"],
                        "changed": [pin, pout] != [pre_ref, post_ref]}
        if pin is None or pout is None:
            problems.append({"probe": name, "issue": "missing pairs"})
            continue
        if pout > post_ref:
            problems.append({"probe": name, "issue": f"pairs worse than fix14-final: {pout} > {post_ref}"})
        if res_line.startswith(("Result: Repaired", "Result: Checked")) and pout > 0:
            problems.append({"probe": name, "issue": "claims Repaired/Checked with pairs remaining"})
        if [pin, pout] != [pre_ref, post_ref]:
            key = f"{name}:pairs"
            if key not in allowed:
                problems.append({"probe": name, "issue": f"unruled pairs delta {pre_ref}/{post_ref} -> {pin}/{pout}"})
    # geometry refs: cavities / inverted / clean cube
    for name, ref in FIX14_GEOM_REF.items():
        rec = probes.get(name) or {}
        rep = rec.get("report") or {}
        post = rep.get("post") or {}
        v_post = post.get("volume")
        verdict = rep.get("verdict")
        deltas[name] = {"ref": ref, "now": {"volume": v_post, "verdict": verdict,
                                            "shells": post.get("shells")},
                        "changed": (verdict != ref["verdict"]
                                    or v_post is None or abs(v_post - ref["volume"]) > SMALL_SHELL_TOL
                                    or post.get("shells") != ref["shells"])}
        if v_post is None:
            problems.append({"probe": name, "issue": "missing post volume"})
            continue
        if abs(v_post - ref["volume"]) > SMALL_SHELL_TOL:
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
    ap.add_argument("--only-probe", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER))
    ap.add_argument("--fixtures-dir", default=str(FIXTURES_DIR))
    ap.add_argument("--work-dir", default=None)
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--checks-root", default=None,
                    help="clean git-archive tree of the code pin for the hygiene checks")
    ap.add_argument("--baseline-sweep", default=None,
                    help="corpus sweep reference (default: fix14 baseline for --stage baseline, "
                         "phase3-fix15 baseline sweep for --stage after)")
    ap.add_argument("--allowed-deltas", default=None,
                    help="JSON {key: reason} of ruled regression-fixture deltas (after stage); "
                         "keys: '<probe>:pairs' or '<probe>:verdict'")
    ap.add_argument("--baseline-probes", default=str(
        ROOT / "tools" / "verify" / "results" / "phase3-fix15" / "baseline" / "probes" / "summary.json"),
        help="baseline probe summary (controls byte-identical comparison at --stage after)")
    ap.add_argument("--reuse-fixtures", action="store_true",
                    help="evaluate an existing <out>/fixtures/summary.json instead of running "
                         "the fix13 fixture probes (sha must match --fettle-bin)")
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
    base_sweep = args.baseline_sweep or str(
        BASELINE_SWEEP_FIX14 if args.stage == "baseline" else BASELINE_SWEEP)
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
           "checks_root": str(Path(args.checks_root).resolve()) if args.checks_root else str(ROOT),
           "allowed_deltas": allowed, "reuse_fixtures": args.reuse_fixtures,
           "baseline_probes": args.baseline_probes,
           "only_probes": args.only_probe}
    gate = {
        "schema": "fettle.verify.phase3_fix15_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "stage": args.stage,
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": ctx["fettle_bin"],
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if Path(ctx["fettle_bin"]).is_file() else None,
        "pair_probe_sha256": sha256_file(ctx["pair_probe"]) if Path(ctx["pair_probe"]).is_file() else None,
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
            gate["passed"] = None  # interim: not all steps recorded yet (--resume staging)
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
