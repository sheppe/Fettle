#!/usr/bin/env python3
"""Phase 3.8-fix 9 (phase3-fix16) R4 delta check at the final code pin 0253c38.

Pin 0253c38 = `fix(app): honest repair summary when blocking intersections remain
(UX-16-1) (DR16-T2b)` above d86e85e — `git diff d86e85e 0253c38 -- crates` is
crates/app/src/lib.rs only (app repair-summary state), so the R3 evidence for the CLI /
repair pipeline carries over. This script re-runs ONE owner `--deep` at the final pin and
compares it field-for-field with the R3 deep record (after_r3/probes/owlbear_deep.json):
output sha256 (d52afb4d…), core report (timing aside), copy, pairs/topology/volume/shells.

Usage:
  python3 tools/verify/phase3_fix16_r4_delta.py --fettle-bin F --pair-probe P \
      --owner OWLBEAR.stl --out after_r4/owner_deep_r4.json \
      --r3-deep after_r3/probes/owlbear_deep.json --work WORKDIR
"""
import argparse
import json
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import phase3_fix14_probes as p14  # noqa: E402
import phase3_fix15_probes as p15  # noqa: E402

DEEP_SHA_R3 = "d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2"
R3_DEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix16" / "after_r3" / "probes" / "owlbear_deep.json"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--pair-probe", required=True)
    ap.add_argument("--owner", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--r3-deep", default=str(R3_DEEP))
    ap.add_argument("--work", required=True)
    ap.add_argument("--timeout", type=int, default=900)
    args = ap.parse_args()

    t0 = time.monotonic()
    rec = p15.repair_record(args.fettle_bin, args.pair_probe, "owlbear_deep_r4",
                            args.owner, args.work, args.timeout, deep=True)
    p15.attach_volume(rec, rec.get("pair_input"), rec.get("pair_output"))
    r3 = json.loads(Path(args.r3_deep).read_text())
    rep, r3rep = rec.get("report") or {}, r3.get("report") or {}
    po = rec.get("pair_output") or {}
    r3po = r3.get("pair_output") or {}
    deltas = rec.get("volume") or {}
    r3del = r3.get("volume") or {}

    def strip_deep(d):
        rep_ = dict(d)
        deep = dict(rep_.get("deep") or {})
        deep.pop("elapsed_s", None)
        rep_["deep"] = deep
        return rep_

    cmp_ = {
        "output_sha256": rec.get("output_sha256"),
        "output_sha_equal_r3": rec.get("output_sha256") == r3.get("output_sha256"),
        "output_sha_matches_claim_d52afb4d": rec.get("output_sha256") == DEEP_SHA_R3,
        "core_report_equal_r3": rec.get("core_report") == r3.get("core_report"),
        "report_equal_r3_timing_aside": strip_deep(rep) == strip_deep(r3rep),
        "result_line_equal_r3": rec.get("result_line") == r3.get("result_line"),
        "result_equal_r3": rep.get("result") == r3rep.get("result"),
        "issues_equal_r3": rep.get("issues") == r3rep.get("issues"),
        "notes_equal_r3": rep.get("notes") == r3rep.get("notes"),
        "actions_equal_r3": rep.get("actions_taken") == r3rep.get("actions_taken"),
        "post_equal_r3": rep.get("post") == r3rep.get("post"),
        "pre_equal_r3": rep.get("pre") == r3rep.get("pre"),
        "pairs_equal_r3": po.get("pairs") == r3po.get("pairs"),
        "strict_equal_r3": po.get("strict_watertight") == r3po.get("strict_watertight"),
        "shells_equal_r3": po.get("shell_stats") == r3po.get("shell_stats"),
        "volume_dV_equal_r3": deltas.get("dV") == r3del.get("dV"),
        "exit_equal_r3": rec.get("exit") == r3.get("exit"),
    }
    rec["r4"] = {"fettle_bin": args.fettle_bin,
                 "fettle_sha256": p14.sha256_file(args.fettle_bin),
                 "r3_deep": args.r3_deep, "comparison": cmp_,
                 "delta_wall_s": rec.get("wall_s"), "r3_wall_s": r3.get("wall_s")}
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(rec, indent=1))
    deep = rep.get("deep") or {}
    print(f"[owlbear_deep_r4] exit={rec.get('exit')} wall={rec.get('wall_s')}s "
          f"deep={deep} pairs={p15.get(po, 'pairs', 'count')} strict={po.get('strict_watertight')} "
          f"sha={(rec.get('output_sha256') or '')[:16]}…")
    bad = [k for k, v in cmp_.items() if isinstance(v, bool) and not v]
    print(f"R4_DELTA {'OK' if not bad else 'MISMATCH ' + str(bad)} wall={round(time.monotonic() - t0, 1)}s")
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main())
