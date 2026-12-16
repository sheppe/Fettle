#!/usr/bin/env python3
"""Independent Round 2 repair-gate verifier (stdlib only).

Invokes tools/verify/repairedump (public library repair API) to write each
repaired mesh, then validates the actual file with tools/verify/check_mesh.py.
Cross-checks engineer claims in docs/benchmarks/phase0-run1.json.

Usage:
  run_repair_gate.py --dumper PATH [--corpus corpus]
      [--bench-json docs/benchmarks/phase0-run1.json]
      [--outdir SCRATCH] [--out tools/verify/results/round2/repair_gate.json]
      [--include-real] [--limit N]
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402


def rel_diff(a, b):
    if a is None or b is None:
        return None
    denom = max(abs(a), abs(b), 1e-30)
    return abs(a - b) / denom


def dump_repair(dumper, in_path, out_path):
    t0 = time.monotonic()
    proc = subprocess.run([str(dumper), "repair", str(in_path), str(out_path)],
                          capture_output=True, text=True, timeout=120)
    elapsed_ms = (time.monotonic() - t0) * 1000.0
    payload = None
    try:
        payload = json.loads(proc.stdout.strip().splitlines()[-1])
    except Exception:
        payload = None
    return proc.returncode, payload, proc.stderr[-500:], elapsed_ms


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dumper", required=True)
    ap.add_argument("--corpus", default=str(HERE.parents[1] / "corpus"))
    ap.add_argument("--bench-json", default=str(HERE.parents[1] / "docs/benchmarks/phase0-run1.json"))
    ap.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/r2_repaired")
    ap.add_argument("--out", default=str(HERE / "results/round2/repair_gate.json"))
    ap.add_argument("--include-real", action="store_true")
    ap.add_argument("--limit", type=int, default=0)
    args = ap.parse_args()

    corpus = Path(args.corpus)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    dumper = Path(args.dumper)

    manifest = json.loads((corpus / "generated/manifest.json").read_text())
    cases = manifest["cases"]
    if not args.include_real:
        cases = [c for c in cases]
    bench = json.loads(Path(args.bench_json).read_text()) if Path(args.bench_json).is_file() else None
    claim_by_id = {}
    if bench:
        for rec in bench.get("repair", {}).get("files", []):
            claim_by_id[rec["id"]] = rec

    real_manifest = None
    if args.include_real:
        real_manifest = json.loads((corpus / "real/manifest.json").read_text())

    results = []
    discrepancies = []
    per_class = {}
    tot = {"defect": 0, "defect_wt": 0, "defect_vol_ok": 0, "defect_gt": 0,
           "defect_pass": 0, "controls": 0, "controls_unchanged": 0,
           "detected_verified": 0, "unit_total": 0, "unit_flagged": 0,
           "reals": 0, "reals_wt": 0}

    def process_case(rec_id, in_path, kind, entry, claim, gt_volume, is_unit):
        if args.limit and tot[kind if kind in tot else "defect"] >= args.limit:
            return
        if kind == "control":
            tot["controls"] += 1
        elif kind == "real":
            tot["reals"] += 1
        else:
            tot["defect"] += 1
            if gt_volume is not None and gt_volume > 1e-9:
                tot["defect_gt"] += 1
        out_path = outdir / f"{rec_id}.stl"
        rc, payload, stderr, elapsed_ms = dump_repair(dumper, in_path, out_path)
        rec = {
            "id": rec_id, "kind": kind, "input": str(in_path),
            "output": str(out_path), "dump_exit": rc, "dump_ms": elapsed_ms,
            "stderr_tail": stderr if rc != 0 else "",
        }
        if rc != 0 or not payload or "error" in payload or not out_path.is_file():
            rec["error"] = (payload or {}).get("error") if isinstance(payload, dict) else f"dump failed rc={rc}"
            results.append(rec)
            if claim and kind != "real":
                discrepancies.append({"id": rec_id, "type": "dump_failed_but_claim",
                                      "detail": f"dump failed rc={rc}; bench claim pass_gate1={claim.get('pass_gate1')}"})
            return

        pre = check_mesh.check_file(in_path)
        post = check_mesh.check_file(out_path)
        report = payload.get("report", {})
        pre_claimed = report.get("pre", {})
        post_claimed = report.get("post", {})

        # ---- independent verification of pre-repair diagnostics / detection
        PRE_KEYS = {
            "boundary_edges_min": ("boundary_edges", "boundary_edges"),
            "degenerate_triangles_min": ("degenerate_triangles", "degenerate_triangles"),
            "inconsistent_edges_min": ("inconsistent_edges", "orientation_inconsistent_edges"),
            "non_manifold_edges_min": ("non_manifold_edges", "non_manifold_edges"),
            "non_manifold_vertices_min": ("non_manifold_vertices", "non_manifold_vertices"),
            "duplicate_faces_min": ("duplicate_faces", "duplicate_faces"),
            "shells_min": ("shells", "connected_components"),
            "loose_vertices_min": ("loose_vertices", "loose_vertices"),
            "inverted_shells_min": ("inverted_shells", "inverted_shells"),
            "self_intersections_min": ("self_intersections", "self_intersection_pairs"),
        }
        expected_sig = entry.get("expected_signature") or {}
        pre_grounded = None
        indep_grounded = None
        if expected_sig:
            pre_grounded = True
            indep_grounded = True
            for key, minimum in expected_sig.items():
                if key == "scale_warning_min":
                    claim_val = 1 if pre_claimed.get("scale_warning") else 0
                    dims = [pre["bbox_max"][i] - pre["bbox_min"][i] for i in range(3)]
                    indep_val = 1 if (pre["bbox_diag"] < 0.5 or pre["bbox_diag"] > 5000.0
                                      or max(dims) > 5000.0) else 0
                elif key in PRE_KEYS:
                    ck, ik = PRE_KEYS[key]
                    claim_val = pre_claimed.get(ck)
                    indep_val = pre.get(ik)
                else:
                    claim_val = indep_val = None
                if claim_val is None or claim_val < minimum:
                    pre_grounded = False
                if indep_val is None or indep_val < minimum:
                    indep_grounded = False
        pre_mismatch = {}
        for ck, ik in (("boundary_edges", "boundary_edges"),
                       ("non_manifold_edges", "non_manifold_edges"),
                       ("non_manifold_vertices", "non_manifold_vertices"),
                       ("inconsistent_edges", "orientation_inconsistent_edges"),
                       ("degenerate_triangles", "degenerate_triangles"),
                       ("duplicate_faces", "duplicate_faces"),
                       ("shells", "connected_components"),
                       ("loose_vertices", "loose_vertices"),
                       ("inverted_shells", "inverted_shells")):
            cv, iv = pre_claimed.get(ck), pre.get(ik)
            if cv is not None and iv is not None and cv != iv:
                pre_mismatch[ck] = {"claim": cv, "independent": iv}

        # ---- independent checks
        wt = bool(post["watertight"])
        volume = post["signed_volume"]
        vol_ok = None
        vol_err = None
        combined_pass = None
        if gt_volume is not None and gt_volume > 1e-9:
            if volume is not None:
                vol_err = abs(volume - gt_volume) / abs(gt_volume)
                vol_ok = vol_err <= 0.01
            else:
                vol_ok = False
            combined_pass = bool(wt and vol_ok)
        else:
            combined_pass = wt

        # metrics comparison against bench claim
        claim_wt = claim.get("watertight_after") if claim else None
        claim_pass = claim.get("pass_gate1") if claim else None
        claim_vol = claim.get("volume_after") if claim else None
        claim_vol_ok = claim.get("volume_ok") if claim else None
        if claim:
            if claim_wt != wt:
                discrepancies.append({
                    "id": rec_id, "type": "watertight_mismatch",
                    "claim": claim_wt, "independent": wt,
                    "detail": f"boundary={post['boundary_edges']} nm_edges={post['non_manifold_edges']} "
                              f"nm_verts={post['non_manifold_vertices']} orient_bad={post['orientation_inconsistent_edges']} "
                              f"degenerate={post['degenerate_triangles']} volume={volume} inverted={post['inverted']}",
                })
            if claim_pass != combined_pass:
                discrepancies.append({
                    "id": rec_id, "type": "gate1_pass_mismatch",
                    "claim": claim_pass, "independent": combined_pass,
                    "detail": f"watertight={wt} vol_ok={vol_ok} vol_err={vol_err}",
                })
            if claim_vol is not None and volume is not None:
                rd = rel_diff(claim_vol, volume)
                if rd is not None and rd > 1e-3:
                    discrepancies.append({
                        "id": rec_id, "type": "volume_mismatch",
                        "claim": claim_vol, "independent": volume, "rel_diff": rd,
                    })
        # independent defect presence comparison with bench detection claim
        detected_claim = claim.get("detected") if claim else None

        rec.update({
            "class": entry.get("class"),
            "input_format": pre["format"],
            "input_triangles": pre["triangles"],
            "input_watertight": pre["watertight"],
            "repaired_watertight": wt,
            "closed_manifold": post["closed_manifold"],
            "boundary_edges": post["boundary_edges"],
            "non_manifold_edges": post["non_manifold_edges"],
            "non_manifold_vertices": post["non_manifold_vertices"],
            "orientation_inconsistent_edges": post["orientation_inconsistent_edges"],
            "degenerate_triangles": post["degenerate_triangles"],
            "non_finite_triangles": post["non_finite_triangles"],
            "connected_components": post["connected_components"],
            "inverted": post["inverted"],
            "self_intersection_pairs": post["self_intersection_pairs"],
            "repaired_triangles": post["triangles"],
            "signed_volume": volume,
            "surface_area": post["surface_area"],
            "ground_truth_volume": gt_volume,
            "volume_rel_error": vol_err,
            "volume_ok": vol_ok,
            "combined_pass": combined_pass,
            "claim": {
                "watertight_after": claim_wt,
                "pass_gate1": claim_pass,
                "volume_after": claim_vol,
                "volume_ok": claim_vol_ok,
                "volume_error_pct": claim.get("volume_error_pct") if claim else None,
                "control_pass": claim.get("control_pass") if claim else None,
                "detected": detected_claim,
            },
            "report_verdict": report.get("verdict"),
            "report_warnings": report.get("warnings", []),
            "report_issue_codes": [i.get("code") for i in report.get("issues_found", [])],
            "report_action_codes": [a.get("code") for a in report.get("actions_taken", [])],
            "report_geometry_changed": report.get("geometry_changed"),
            "report_pre_claimed": {k: pre_claimed.get(k) for k in (
                "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
                "inconsistent_edges", "degenerate_triangles", "duplicate_faces",
                "shells", "inverted_shells", "loose_vertices", "self_intersections",
                "watertight", "volume", "scale_warning")},
            "report_post_claimed": {k: post_claimed.get(k) for k in (
                "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
                "inconsistent_edges", "degenerate_triangles", "duplicate_faces",
                "shells", "inverted_shells", "watertight", "volume")},
            "pre_independent": {k: pre.get(k) for k in (
                "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
                "orientation_inconsistent_edges", "degenerate_triangles",
                "duplicate_faces", "connected_components", "inverted_shells",
                "loose_vertices", "self_intersection_pairs", "watertight",
                "bbox_diag")},
            "pre_diagnostic_mismatch": pre_mismatch,
            "detection_grounded_claim": pre_grounded,
            "detection_grounded_independent": indep_grounded,
        })

        if kind == "control":
            if not pre["watertight"]:
                discrepancies.append({"id": rec_id, "type": "control_not_watertight_pre"})
            pre_v, post_v = pre["signed_volume"], post["signed_volume"]
            pre_a, post_a = pre["surface_area"], post["surface_area"]
            v_delta = abs(post_v - pre_v) / max(abs(pre_v), 1e-30) if (pre_v and post_v is not None) else None
            a_delta = abs(post_a - pre_a) / max(abs(pre_a), 1e-30)
            tri_ratio = post["triangles"] / max(pre["triangles"], 1)
            unchanged = bool(
                wt and post["boundary_edges"] == 0 and post["non_manifold_edges"] == 0
                and post["orientation_inconsistent_edges"] == 0
                and v_delta is not None and v_delta <= 1e-3
                and a_delta <= 1e-3
                and post["connected_components"] == pre["connected_components"]
                and 0.5 <= tri_ratio <= 2.0
            )
            rec.update({
                "pre_watertight": pre["watertight"],
                "pre_volume": pre_v,
                "pre_area": pre_a,
                "volume_delta": v_delta,
                "area_delta": a_delta,
                "triangle_ratio": tri_ratio,
                "control_unchanged": unchanged,
            })
            if unchanged:
                tot["controls_unchanged"] += 1
            if claim and claim.get("control_pass") != unchanged:
                discrepancies.append({"id": rec_id, "type": "control_pass_mismatch",
                                      "claim": claim.get("control_pass"), "independent": unchanged})
            results.append(rec)
            return
        elif kind == "real":
            if wt:
                tot["reals_wt"] += 1
            results.append(rec)
            return
        else:
            if wt:
                tot["defect_wt"] += 1
            if vol_ok:
                tot["defect_vol_ok"] += 1
            if combined_pass:
                tot["defect_pass"] += 1
            # detection: independent pre-repair defect presence was verified by
            # audit_corpus; here confirm the report itself names issues/warnings.
            has_report_evidence = bool(report.get("issues_found") or report.get("warnings"))
            if (detected_claim and has_report_evidence
                    and pre_grounded is True and indep_grounded is True):
                tot["detected_verified"] += 1
            elif detected_claim and not has_report_evidence:
                discrepancies.append({"id": rec_id, "type": "detection_claimed_without_report_items"})
            if pre_mismatch:
                discrepancies.append({"id": rec_id, "type": "pre_diagnostic_mismatch",
                                      "detail": pre_mismatch})
            if detected_claim and (pre_grounded is False or indep_grounded is False):
                discrepancies.append({"id": rec_id, "type": "detection_claim_not_grounded",
                                      "claim_pre_grounded": pre_grounded,
                                      "independent_grounded": indep_grounded})
            if is_unit:
                tot["unit_total"] += 1
                warn_text = " ".join(report.get("warnings", [])).lower()
                flagged = ("unit" in warn_text or "scale" in warn_text) and not wt is None
                rec["unit_flag_detected"] = flagged
                if flagged:
                    tot["unit_flagged"] += 1
                if claim and claim.get("detected") and not flagged:
                    discrepancies.append({"id": rec_id, "type": "unit_claim_without_unit_warning"})
            key = entry.get("class") or "?"
            pc = per_class.setdefault(key, {"n": 0, "wt": 0, "pass": 0})
            pc["n"] += 1
            pc["wt"] += int(wt)
            pc["pass"] += int(bool(combined_pass))

        results.append(rec)

    limit_hit = False
    for c in cases:
        if args.limit and len(results) >= args.limit:
            break
        cid = c["id"]
        cls = "control" if c.get("is_control") else (
            "wrong_unit_scale" if c.get("unit_negative_control") else
            None)
        entry = {"class": cls or (c["classes"][0] if c.get("classes") else "control"),
                 "expected_signature": c.get("expected_signature") or {}}
        claim = claim_by_id.get(cid)
        in_path = corpus / "generated" / c["path"]
        process_case(cid, in_path, "control" if c.get("is_control") else "defect",
                     entry, claim, c.get("ground_truth_volume"),
                     bool(c.get("unit_negative_control")))

    if args.include_real and real_manifest:
        for m in real_manifest["models"]:
            if args.limit and len(results) >= args.limit:
                break
            rid = m["id"]
            in_path = corpus / m["path"]
            process_case(rid, in_path, "real", {"class": "real"}, claim_by_id.get(rid),
                         None, False)

    defect_cases = [r for r in results if r.get("kind") == "defect"]
    vol_errs = [r["volume_rel_error"] for r in defect_cases
                if r.get("volume_ok") and r.get("volume_rel_error") is not None]
    ctrl_cases = [r for r in results if r.get("kind") == "control"]
    summary = {
        "schema": "fettle.verify.repair_gate/1",
        "cases_run": len(results),
        "defect": {
            "total": tot["defect"], "watertight_after": tot["defect_wt"],
            "volume_gt_cases": tot["defect_gt"], "volume_ok": tot["defect_vol_ok"],
            "combined_pass": tot["defect_pass"],
            "combined_rate": (tot["defect_pass"] / tot["defect"]) if tot["defect"] else None,
            "watertight_rate": (tot["defect_wt"] / tot["defect"]) if tot["defect"] else None,
            "max_volume_rel_error_passing": max(vol_errs) if vol_errs else None,
        },
        "controls": {
            "total": tot["controls"], "unchanged": tot["controls_unchanged"],
            "rate": (tot["controls_unchanged"] / tot["controls"]) if tot["controls"] else None,
            "max_volume_delta": max((r.get("volume_delta") or 0.0) for r in ctrl_cases) if ctrl_cases else None,
            "max_area_delta": max((r.get("area_delta") or 0.0) for r in ctrl_cases) if ctrl_cases else None,
        },
        "detection": {
            "claimed_detected": sum(1 for r in results if r.get("claim", {}).get("detected")),
            "verified_with_report_evidence": tot["detected_verified"],
        },
        "wrong_unit": {
            "total": tot["unit_total"], "flagged_with_warning": tot["unit_flagged"],
        },
        "real": {
            "total": tot["reals"], "watertight_after": tot["reals_wt"],
        },
        "per_class": per_class,
        "discrepancy_count": len(discrepancies),
        "discrepancies": discrepancies[:200],
        "cases": results,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: summary[k] for k in (
        "cases_run", "defect", "controls", "detection", "wrong_unit", "real",
        "per_class", "discrepancy_count")}, indent=1))
    if discrepancies:
        print("DISCREPANCIES (first 20):")
        for d in discrepancies[:20]:
            print(" ", json.dumps(d))


if __name__ == "__main__":
    main()
