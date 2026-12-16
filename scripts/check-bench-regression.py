#!/usr/bin/env python3
"""Bench regression gate: compare a fresh fettle-bench JSON against a baseline.

Usage: scripts/check-bench-regression.py <candidate.json> <baseline.json>

Rules (documented tolerances):
- All phase-0 gates MUST pass (G1 repair+volume, G3 booleans, G4 honesty) and
  phase-1 perf gates (2M <=10s if present, 1M <=5s, 5M <=30s).
- Quality scores may not regress: generated pass count, volume-pass count,
  control count, detection count, wrong-unit flag count, and merge/subtract
  pass counts must be >= the baseline counts (baseline: 310/310, 30/30,
  310/310, 5/5, 30/30).
- Performance tolerates CI hardware variance: candidate median must be within
  2.0x the baseline median (or the absolute gate threshold, whichever is more
  permissive) AND within the absolute gate threshold. On the baseline machine
  the median must simply pass the threshold.
- 540-file report/artifact consistency: no repair record may have status
  repaired/clean/flagged/checked with issues_remaining > 0, and none may claim
  watertight while its strict artifact check failed.
Exit 0 = pass, 1 = regression/gate failure, 2 = usage/parse error.
"""
import json
import sys


def main(argv):
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    cand = json.load(open(argv[1]))
    base = json.load(open(argv[2]))
    errors = []
    notes = []
    cr, br = cand.get("repair"), base.get("repair")
    cp, bp = cand.get("pairs"), base.get("pairs")
    cf, bf = cand.get("perf"), base.get("perf")
    if not cr:
        errors.append("candidate JSON has no repair section")
    else:
        def chk_ge(name, field, minimum=None):
            cv = cr.get(field, 0)
            bv = br.get(field, 0) if br else 0
            target = max(bv, minimum or 0)
            if cv < target:
                errors.append(f"G1/G4 regression: {name} {cv} < required {target} (baseline {bv})")
            notes.append(f"  {name}: {cv} (baseline {bv}, required >= {target})")

        if not cr.get("gate1_repair"):
            errors.append("G1 repair gate FAIL")
        if not cr.get("gate1_volume"):
            errors.append("G1 volume gate FAIL")
        if not cr.get("gate4_honesty"):
            errors.append("G4 honesty gate FAIL")
        chk_ge("generated pass", "g1_generated_pass", 0)
        chk_ge("volume pass", "g1_volume_within_1pct", 0)
        chk_ge("controls unchanged", "controls_unchanged", 0)
        if cr.get("controls_unchanged") != cr.get("controls_total"):
            errors.append("controls not 100% unchanged")
        if cr.get("controls_unchanged", 0) < 30:
            errors.append("control corpus smaller than 30")
        chk_ge("defects detected", "detection_detected", 0)
        if cr.get("detection_total", 0) > 0 and cr.get("detection_detected", 0) < cr.get("detection_total", 0) * 0.95:
            errors.append("detection rate < 95%")
        if cr.get("wrong_unit_flagged") != cr.get("wrong_unit_total") or cr.get("wrong_unit_total", 0) < 5:
            errors.append("wrong-unit scale negative controls not all flagged (need >=5)")
        # report/artifact consistency
        bad = 0
        for f in cr.get("files", []):
            rep = f.get("repair")
            if not rep:
                continue
            res = rep.get("result", {})
            if res.get("status") in ("repaired", "clean", "flagged", "checked") and res.get("issues_remaining", 0) > 0:
                bad += 1
            art = f.get("artifact", {})
            if res.get("watertight") and not art.get("strict_watertight", False):
                bad += 1
        if bad:
            errors.append(f"report/artifact consistency mismatches: {bad}")
        notes.append(f"  report/artifact consistency mismatches: {bad}")
    if not cp:
        errors.append("candidate JSON has no pairs section")
    else:
        for name, field in [("merge pass", "merge_pass"), ("subtract pass", "subtract_pass")]:
            cv = cp.get(field, 0)
            bv = bp.get(field, 0) if bp else 0
            if cv < bv:
                errors.append(f"G3 regression: {name} {cv} < baseline {bv}")
            notes.append(f"  {name}: {cv} (baseline {bv})")
        if not cp.get("gate3_booleans"):
            errors.append("G3 booleans gate FAIL")
    if cf and bf:
        bmap = {r["label"]: r for r in bf.get("results", [])}
        thresholds = {"1M": 5000.0, "2M": 10000.0, "5M": 30000.0}
        for r in cf.get("results", []):
            label = r["label"]
            med = r.get("median_ms", 0.0)
            bmed = bmap.get(label, {}).get("median_ms", 0.0)
            lim = thresholds.get(label)
            if lim is not None and med > lim:
                errors.append(f"G2 perf FAIL: {label} median {med:.1f} ms > {lim:.0f} ms")
            if lim is not None and bmed > 0:
                tol = max(bmed * 2.0, lim)
                if med > tol:
                    errors.append(
                        f"G2 perf regression: {label} median {med:.1f} ms > tolerance {tol:.1f} ms (baseline {bmed:.1f} ms, 2x tolerance / gate)"
                    )
                notes.append(f"  perf {label}: {med:.1f} ms (baseline {bmed:.1f} ms, tolerance {tol:.1f} ms)")
            elif lim is not None:
                notes.append(f"  perf {label}: {med:.1f} ms (threshold {lim:.0f} ms)")
        for label in ("1M", "2M", "5M"):
            if label == "2M":
                continue  # 2M is phase 1; require when present
            vals = [r for r in cf.get("results", []) if r["label"] == label]
            if not vals:
                errors.append(f"G2 perf missing {label} bucket")
    if cand.get("e2e"):
        e = cand["e2e"]
        if not e.get("gate_e2e"):
            errors.append(f"P1-B e2e gate FAIL: {e.get('cases_pass')}/{e.get('cases_total')}")
        notes.append(f"  e2e: {e.get('cases_pass')}/{e.get('cases_total')} ({e.get('pass_rate', 0):.1f}%)")
    print("bench regression check:")
    for n in notes:
        print(n)
    if errors:
        print("RESULT: FAIL")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("RESULT: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
