#!/usr/bin/env python3
"""Independent Round 2 boolean-pair verifier (stdlib only).

Calls tools/verify/repairedump `pairs` to write repaired inputs + Merge and
Subtract output meshes, then validates every output with check_mesh.py and
cross-checks against docs/benchmarks/phase0-run1.json and pairs.json.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_mesh  # noqa: E402


def main():
    repo = HERE.parents[1]
    ap = argparse.ArgumentParser()
    ap.add_argument("--dumper", required=True)
    ap.add_argument("--pairs", default=str(repo / "corpus/generated/pairs.json"))
    ap.add_argument("--bench-json", default=str(repo / "docs/benchmarks/phase0-run1.json"))
    ap.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/r2_pairs")
    ap.add_argument("--out", default=str(HERE / "results/round2/booleans.json"))
    args = ap.parse_args()

    pairs_path = Path(args.pairs)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    pairs_doc = json.loads(pairs_path.read_text())
    pairs = {p["id"]: p for p in pairs_doc["pairs"]}

    proc = subprocess.run(
        [str(Path(args.dumper)), "pairs", str(pairs_path), str(outdir)],
        capture_output=True, text=True, timeout=300,
    )
    if proc.returncode != 0:
        print("dumper pairs failed:", proc.returncode, proc.stderr[-1000:])
        sys.exit(2)
    summary = json.loads(proc.stdout.strip().splitlines()[-1])

    bench_claims = {}
    if Path(args.bench_json).is_file():
        bench = json.loads(Path(args.bench_json).read_text())
        for rec in bench.get("pairs", {}).get("pairs", []):
            bench_claims[rec["id"]] = rec

    records = []
    failures = []
    discrepancies = []
    both_valid = 0
    merge_valid_n = 0
    sub_valid_n = 0

    for rec in summary["pairs"]:
        pid = rec["id"]
        p = pairs.get(pid, {})
        r = {"id": pid}
        input_checks = {}
        for side in ("a", "b"):
            out_key = f"{side}_out"
            if out_key in rec:
                st = check_mesh.check_file(rec[out_key])
                input_checks[side] = {
                    "out": rec[out_key], "watertight": st["watertight"],
                    "closed_manifold": st["closed_manifold"],
                    "boundary_edges": st["boundary_edges"],
                    "non_manifold_edges": st["non_manifold_edges"],
                    "non_manifold_vertices": st["non_manifold_vertices"],
                    "orientation_inconsistent_edges": st["orientation_inconsistent_edges"],
                    "signed_volume": st["signed_volume"],
                    "triangles": st["triangles"],
                }
            else:
                input_checks[side] = {"error": "no repaired output"}
        r["inputs"] = input_checks

        ops = {}
        for op in ("merge", "subtract"):
            op_rec = rec.get(op) or {}
            exp = p.get(f"expected_{op}_volume")
            if "out" not in op_rec:
                ops[op] = {"valid": False, "error": op_rec.get("error", "no output")}
                continue
            st = check_mesh.check_file(op_rec["out"])
            vol = st["signed_volume"]
            vol_err = None
            vol_ok = None
            if vol is not None and exp:
                vol_err = abs(vol - exp) / abs(exp)
                vol_ok = vol_err <= 0.01
            valid = bool(st["watertight"] and st["closed_manifold"]
                         and st["orientation_consistent"] and vol is not None and vol > 0)
            ops[op] = {
                "out": op_rec["out"],
                "valid": valid,
                "watertight": st["watertight"],
                "closed_manifold": st["closed_manifold"],
                "boundary_edges": st["boundary_edges"],
                "non_manifold_edges": st["non_manifold_edges"],
                "non_manifold_vertices": st["non_manifold_vertices"],
                "orientation_inconsistent_edges": st["orientation_inconsistent_edges"],
                "triangles": st["triangles"],
                "signed_volume": vol,
                "expected_volume": exp,
                "volume_rel_error": vol_err,
                "volume_ok_1pct": vol_ok,
            }
            if not valid:
                failures.append({"id": pid, "op": op,
                                 "detail": {k: ops[op][k] for k in (
                                     "watertight", "boundary_edges", "non_manifold_edges",
                                     "non_manifold_vertices", "orientation_inconsistent_edges",
                                     "signed_volume")}})
            else:
                if op == "merge":
                    merge_valid_n += 1
                else:
                    sub_valid_n += 1
        a_ok = input_checks["a"].get("watertight", False)
        b_ok = input_checks["b"].get("watertight", False)
        pair_valid = bool(a_ok and b_ok and ops["merge"]["valid"] and ops["subtract"]["valid"])
        if pair_valid:
            both_valid += 1
        r["a_repaired_watertight"] = a_ok
        r["b_repaired_watertight"] = b_ok
        r["ops"] = ops
        r["pair_valid"] = pair_valid

        claim = bench_claims.get(pid)
        if claim:
            if claim.get("merge", {}).get("ok") != ops["merge"]["valid"]:
                discrepancies.append({
                    "id": pid, "type": "merge_valid_mismatch",
                    "claim": claim.get("merge", {}).get("ok"),
                    "independent": ops["merge"]["valid"],
                })
            if claim.get("subtract", {}).get("ok") != ops["subtract"]["valid"]:
                discrepancies.append({
                    "id": pid, "type": "subtract_valid_mismatch",
                    "claim": claim.get("subtract", {}).get("ok"),
                    "independent": ops["subtract"]["valid"],
                })
            if claim.get("pass") != pair_valid:
                discrepancies.append({
                    "id": pid, "type": "pair_pass_mismatch",
                    "claim": claim.get("pass"), "independent": pair_valid,
                })
            for op in ("merge", "subtract"):
                cvol = claim.get(op, {}).get("volume")
                ivol = ops[op].get("signed_volume")
                if cvol is not None and ivol is not None:
                    rd = abs(cvol - ivol) / max(abs(cvol), abs(ivol), 1e-30)
                    if rd > 1e-3:
                        discrepancies.append({"id": pid, "type": f"{op}_volume_mismatch",
                                              "claim": cvol, "independent": ivol, "rel_diff": rd})
        records.append(r)

    total = len(records)
    report = {
        "schema": "fettle.verify.booleans/1",
        "pairs_total": total,
        "merge_valid": merge_valid_n,
        "subtract_valid": sub_valid_n,
        "pairs_both_valid": both_valid,
        "pair_pass_rate": (both_valid / total) if total else None,
        "threshold": 0.80,
        "failures": failures,
        "discrepancy_count": len(discrepancies),
        "discrepancies": discrepancies,
        "pairs": records,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in (
        "pairs_total", "merge_valid", "subtract_valid", "pairs_both_valid",
        "pair_pass_rate", "discrepancy_count")}, indent=1))
    print("failures:", len(failures), "discrepancies:", len(discrepancies))
    for d in discrepancies[:10]:
        print(" DISC", d)


if __name__ == "__main__":
    main()
