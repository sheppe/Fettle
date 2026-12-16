#!/usr/bin/env python3
"""Phase 1 Round 2 independent P1-D verification via the `fettle` CLI.

Runs `fettle repair <file> -o <out.stl> --json <json>` over all 540 corpus
files (310 generated defects + 30 controls + 200 real), independently checks
the exported STL with check_mesh.py (D5 strict, volume error vs ground truth),
controls unchanged (volume/area deltas), honesty/report-artifact consistency,
human Result-line vs JSON consistency, wording regressions (zero-count Fixed
lines, pluralization), pre-diagnostic inverted_shells alignment (310 generated)
and wrong-unit-scale flags.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402

ZERO_FIXED_RE = re.compile(r"\bFixed:.*\b(filled|separated|removed|added|closed)\s+0\b", re.I)
PLURAL_RE = re.compile(r"\b1\s+(non-manifold vertices|non-manifold edges|triangles|holes|vertices|edges|open holes|degenerate triangles)\b", re.I)
RESULT_RE = re.compile(r"Result:\s*(.*?)—\s*(\d+)\s+found,\s*(\d+)\s+fixed,\s*(\d+)\s+remaining")
RESULT_CHECKED_RE = re.compile(r"Result:\s*Checked\s*—\s*(\d+)\s+warnings?,\s*(\d+)\s+issues? to fix")
RESULT_CLEAN_RE = re.compile(r"Result:\s*Already clean\s*—\s*(\d+)\s+issues? found")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cli", default=str(REPO / "target/release/fettle"))
    ap.add_argument("--corpus", default=str(REPO / "corpus"))
    ap.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/phase1_reconcile")
    ap.add_argument("--out", default=str(HERE / "results/phase1-round2/repair_gate_cli.json"))
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()
    cli = Path(args.cli)
    corpus = Path(args.corpus)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)

    gen_manifest = json.loads((corpus / "generated/manifest.json").read_text())
    real_manifest = json.loads((corpus / "real/manifest.json").read_text())
    records = []
    for c in gen_manifest["cases"]:
        e = c
        kind = "control" if e.get("is_control") else "generated_defect"
        rel = "generated/" + e["path"]
        records.append({
            "id": e["id"], "kind": kind, "path": corpus / rel, "rel": rel,
            "ground_truth_volume": e.get("ground_truth_volume"),
            "classes": e.get("classes") or [],
            "unit_negative_control": bool(e.get("unit_negative_control")),
            "expected_signature": e.get("expected_signature") or {},
        })
    for m in real_manifest["models"]:
        records.append({
            "id": m["id"], "kind": "real", "path": corpus / m["path"],
            "rel": m["path"], "ground_truth_volume": None, "classes": [],
            "unit_negative_control": False, "expected_signature": {},
        })
    if args.limit:
        records = records[:args.limit]

    results = []
    failures = []
    status_counts = {}
    zero_fixed_violations = []
    plural_violations = []
    result_line_mismatches = []
    report_mismatches = []
    pre_mismatches = []
    arithmetic_mismatches = []
    unit_flags = {"total": 0, "flagged": 0}
    detection = {"total": 0, "detected": 0}
    g1 = {"total": 0, "pass": 0, "wt": 0, "vol_ok": 0}
    real_stats = {"total": 0, "pass": 0}
    controls = {"total": 0, "unchanged": 0}

    for rec in records:
        cid = rec["id"]
        cdir = outdir / cid
        cdir.mkdir(parents=True, exist_ok=True)
        out_stl = cdir / "out.stl"
        out_json = cdir / "report.json"
        t0 = time.monotonic()
        proc = subprocess.run([str(cli), "repair", str(rec["path"]), "-o", str(out_stl),
                               "--json", str(out_json)],
                              capture_output=True, text=True, timeout=120)
        elapsed = (time.monotonic() - t0) * 1000.0
        row = {
            "id": cid, "kind": rec["kind"], "exit": proc.returncode,
            "elapsed_ms": round(elapsed, 2),
            "stdout": proc.stdout, "stderr_tail": proc.stderr[-300:],
        }
        if out_json.is_file():
            try:
                rep = json.loads(out_json.read_text())
            except Exception as exc:
                rep = None
                row["json_error"] = str(exc)
        else:
            rep = None
        row["report"] = rep
        post = check_mesh.check_file(out_stl) if out_stl.is_file() else None
        pre = None
        if rec["kind"] == "control":
            pre = check_mesh.check_file(rec["path"])
        row["post"] = {k: post[k] for k in (
            "watertight", "closed_manifold", "boundary_edges", "non_manifold_edges",
            "non_manifold_vertices", "orientation_inconsistent_edges",
            "degenerate_triangles", "self_intersection_pairs", "signed_volume",
            "surface_area", "triangles", "connected_components")} if post else None

        issues = (rep or {}).get("issues", []) if rep else []
        result = (rep or {}).get("result", {}) if rep else {}
        status = result.get("status")
        status_counts[status] = status_counts.get(status, 0) + 1
        strict_ok = bool(post and post["watertight"])
        # ---- wording checks
        if ZERO_FIXED_RE.search(proc.stdout):
            zero_fixed_violations.append(cid)
        m = PLURAL_RE.search(proc.stdout)
        if m:
            plural_violations.append({"id": cid, "match": m.group(0)})
        # ---- human Result line vs JSON (supports clean/checked/standard lines)
        rm = RESULT_RE.search(proc.stdout)
        rchk = RESULT_CHECKED_RE.search(proc.stdout)
        rcln = RESULT_CLEAN_RE.search(proc.stdout)
        if rm:
            found, fixed, remaining = map(int, rm.groups()[1:])
            if rep and (found, fixed, remaining) != (
                    result.get("issues_found"), result.get("issues_fixed"),
                    result.get("issues_remaining")):
                result_line_mismatches.append({
                    "id": cid, "human": [found, fixed, remaining],
                    "json": [result.get("issues_found"), result.get("issues_fixed"),
                             result.get("issues_remaining")]})
            elif not rep and (found, fixed, remaining) != (0, 0, 0):
                result_line_mismatches.append({"id": cid, "human": [found, fixed, remaining],
                                               "json": None})
        elif rchk:
            warn_h, fix_h = map(int, rchk.groups())
            if not rep or warn_h != result.get("warnings") or fix_h != result.get("issues_found") \
                    or result.get("issues_remaining") != 0:
                result_line_mismatches.append({
                    "id": cid, "human": ["checked", warn_h, fix_h],
                    "json": [result.get("warnings"), result.get("issues_found"),
                             result.get("issues_remaining")]})
        elif rcln:
            found_h = int(rcln.group(1))
            if not rep or found_h != result.get("issues_found") or result.get("warnings", 0) != 0:
                result_line_mismatches.append({
                    "id": cid, "human": ["clean", found_h],
                    "json": [result.get("issues_found"), result.get("warnings")]})
        elif result.get("status") == "flagged":
            if "Result: Flagged" not in proc.stdout:
                result_line_mismatches.append({"id": cid, "human": "missing Flagged Result line"})
        else:
            if not proc.stdout.strip():
                result_line_mismatches.append({"id": cid, "human": "missing Result line"})
        # ---- D9 arithmetic across issues vs result counts
        if rep is not None:
            issues_l = rep.get("issues") or []
            exp_unchanged = sum(1 for i in issues_l if i.get("outcome") == "unchanged")
            exp_found = sum(1 for i in issues_l if i.get("outcome") != "unchanged")
            exp_fixed = sum(1 for i in issues_l if i.get("outcome") == "fixed")
            exp_remaining = sum(1 for i in issues_l
                                if i.get("outcome") in ("unfixed", "partial"))
            got = (result.get("warnings"), result.get("issues_found"),
                   result.get("issues_fixed"), result.get("issues_remaining"))
            exp = (exp_unchanged, exp_found, exp_fixed, exp_remaining)
            if got != exp:
                arithmetic_mismatches.append({"id": cid, "got": got, "expected": exp,
                                              "status": result.get("status")})
        # ---- report/artifact consistency
        if rep is not None and post is not None:
            remaining = result.get("issues_remaining")
            if status in ("clean", "repaired", "flagged", "checked"):
                ok = (remaining == 0 and strict_ok and result.get("watertight", False) == strict_ok)
                if status == "clean" and result.get("issues_found", 0) != 0:
                    ok = False
            elif status in ("could_not_repair", "partially_repaired"):
                codes_unfixed = [i.get("category") for i in issues
                                 if i.get("outcome") in ("unfixed", "partial")]
                ok = (remaining is not None and remaining > 0
                      and (not strict_ok or "self_intersections" in codes_unfixed))
            else:
                ok = False
            if not ok:
                report_mismatches.append({
                    "id": cid, "status": status, "remaining": remaining,
                    "strict_watertight": strict_ok,
                    "result_watertight": result.get("watertight"),
                    "exit": proc.returncode})
        elif rep is None or post is None:
            report_mismatches.append({"id": cid, "detail": "missing report or output"})
        # ---- kind-specific gates
        if rec["kind"] == "generated_defect":
            g1["total"] += 1
            gt = rec["ground_truth_volume"]
            vol_ok = True
            if gt and gt > 1e-9:
                vol_ok = bool(post and post["signed_volume"] is not None
                              and abs(post["signed_volume"] - gt) / gt <= 0.01)
            if strict_ok:
                g1["wt"] += 1
            if vol_ok:
                g1["vol_ok"] += 1
            combined = bool(strict_ok and vol_ok)
            if combined:
                g1["pass"] += 1
            # detection: report names at least one issue/warning and defect present
            if issues:
                detection["detected"] += 1
            detection["total"] += 1
            # pre diagnostics inverted_shells alignment (if present)
            pre_rep = (rep or {}).get("pre", {}) if rep else {}
            if pre_rep and "inverted_shells" in pre_rep:
                pre_ind = check_mesh.check_file(rec["path"], self_intersect=False)["inverted_shells"]
                if pre_rep.get("inverted_shells") != pre_ind:
                    pre_mismatches.append({"id": cid, "claim": pre_rep.get("inverted_shells"),
                                           "independent": pre_ind})
            if rec["unit_negative_control"]:
                unit_flags["total"] += 1
                warns = " ".join((rep or {}).get("warnings", [])).lower()
                codes = [i.get("category") for i in issues]
                flagged = "wrong_scale" in codes or "unit" in warns or "scale" in warns
                if flagged:
                    unit_flags["flagged"] += 1
        elif rec["kind"] == "control":
            controls["total"] += 1
            if pre and post:
                v_delta = (abs(post["signed_volume"] - pre["signed_volume"])
                           / max(abs(pre["signed_volume"]), 1e-30)
                           if post["signed_volume"] is not None else 1.0)
                a_delta = abs(post["surface_area"] - pre["surface_area"]) / max(pre["surface_area"], 1e-30)
                unchanged = bool(strict_ok and v_delta <= 1e-3 and a_delta <= 1e-3
                                 and post["connected_components"] == pre["connected_components"]
                                 and pre["watertight"])
                row["control_deltas"] = {"vol": v_delta, "area": a_delta,
                                         "pre_watertight": pre["watertight"]}
                if unchanged:
                    controls["unchanged"] += 1
        elif rec["kind"] == "real":
            real_stats["total"] += 1
            if strict_ok:
                real_stats["pass"] += 1
            if cid in ("real_37825", "real_39160"):
                row["spotlight"] = True
        row["strict_ok"] = strict_ok
        results.append(row)
        if rec["kind"] != "real" and not (strict_ok if rec["kind"] == "generated_defect" else True):
            failures.append({"id": cid, "stage": "strict"})

    summary = {
        "schema": "fettle.verify.phase1_reconcile/1",
        "cases_total": len(results),
        "g1_generated": g1,
        "g1_generated_rate": g1["pass"] / g1["total"] if g1["total"] else None,
        "real": real_stats,
        "controls": controls,
        "detection": detection,
        "wrong_unit": unit_flags,
        "report_artifact_mismatches": len(report_mismatches),
        "report_artifact_mismatch_detail": report_mismatches[:30],
        "result_line_mismatches": len(result_line_mismatches),
        "result_line_mismatch_detail": result_line_mismatches[:20],
        "zero_count_fixed_lines": zero_fixed_violations,
        "pluralization_violations": plural_violations,
        "pre_inverted_shells_mismatches": pre_mismatches[:20],
        "pre_inverted_shells_mismatch_count": len(pre_mismatches),
        "arithmetic_mismatches": len(arithmetic_mismatches),
        "arithmetic_mismatch_detail": arithmetic_mismatches[:20],
        "status_counts": status_counts,
        "spotlights": {r["id"]: {
            "exit": r["exit"], "strict": r["strict_ok"],
            "status": ((r.get("report") or {}).get("result") or {}).get("status"),
            "issues_found": ((r.get("report") or {}).get("result") or {}).get("issues_found"),
            "issues_fixed": ((r.get("report") or {}).get("result") or {}).get("issues_fixed"),
            "issues_remaining": ((r.get("report") or {}).get("result") or {}).get("issues_remaining"),
            "result_watertight": ((r.get("report") or {}).get("result") or {}).get("watertight"),
            "issues": [(i.get("category"), i.get("severity"), i.get("count"), i.get("outcome"))
                       for i in (r.get("report") or {}).get("issues", [])],
            "stdout": r["stdout"],
        } for r in results if r.get("spotlight")},
        "cases": results,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: summary[k] for k in (
        "cases_total", "g1_generated", "g1_generated_rate", "real", "controls",
        "detection", "wrong_unit", "report_artifact_mismatches",
        "result_line_mismatches", "zero_count_fixed_lines", "pluralization_violations",
        "pre_inverted_shells_mismatch_count", "arithmetic_mismatches",
        "status_counts")}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
