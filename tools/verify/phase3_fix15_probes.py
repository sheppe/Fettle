#!/usr/bin/env python3
"""Phase 3.8-fix 8 (phase3-fix15) R15-T3 — independent acceptance probes for DR-F14-1.

Phase goal (docs/phase3-fix15/PLAN.md): after the local seam remesh lands, `fettle repair`
on the owner ship `DnD_-_Ship_2.stl` must reach the CLEAN state — exit 0, status `repaired`
(+ the 362 thin-wall advisory), 0 blocking issues, 0 intersecting pairs (own pair_probe),
0 non-manifold vertices, 0 boundary/non-manifold/inconsistent edges, 0 degenerate/duplicate
faces, strict watertight, volume within D-F15-4 tolerance (|dV| <= 0.01% = 69.09385 mm3),
3 shells with the two small shells (681.16 / 681.17 mm3) intact within 0.01 mm3, deterministic,
STL-roundtrip durable, runtime <= D-F15-5 budget (10 s wall), idempotent; `--deep` on the
repaired output is a clean no-op; `--deep` on the original also reaches clean.

At the baseline pin (400fca3 = fix14 code 8ee9867) every clean-state check FAILS (the mesh
is only partially repaired: 25 pairs / 6 NM vertices remain) — that is the negative
self-test; the gate (`phase3_fix15_gate.py --stage baseline`) evaluates it.

This script measures independently of the repair report:
  P1  owner raw facts (pair_probe: tris, shells, NM vertices, pairs, volume, per-shell)
  P2  owner normal repair — clean-state acceptance record + determinism (run twice,
      byte compare) + idempotence (repair the repaired output) + STL roundtrip (pair_probe
      re-reads the saved STL: pairs / strict / counters), volume + shell deltas, runtime
  P3  owner deep: --deep on the original ship and --deep on the repaired output
  P5  controls: clean box (repair + deep), thin-wall advisory behaviour on the fix14
      synthetic fixtures (bowtie_thin 2 areas 0.40; closed_pin_thin 1 area 0.03) — must be
      unchanged; rollback fixture STUB (design pending — no local remesh pass exists yet)
  P7  determinism/idempotence on a second fixture: cross_bowtie (byte-equal repeat, clean
      re-repair) and cube_spike_120k (byte-equal repeat, pairs recorded)
(P4 regression fixtures + P6 corpus sweep are run by the gate: phase3_fix13_probes.py at
the pin vs the fix14-final reference, and phase3_fix8_corpus_sweep.py.)

Every number quoted in docs/phase3-fix15/VERIFICATION.md comes from summary.json written
here. Never touches the repo or the owner file (scratch copy, SHA-256 pinned).

Usage:
  python3 tools/verify/phase3_fix15_probes.py --fettle-bin F --pair-probe P \
      --owner OWNER.stl --out OUTDIR --work WORKDIR [--only name ...]
"""
import argparse
import json
import sys
import time
from copy import deepcopy
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import phase3_fix13_probes as p13  # noqa: E402  (tester glue; make_cube_grid_tris)
import phase3_fix14_probes as p14  # noqa: E402  (helpers + synthetic fixtures)

PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
OWNER_DEFAULT = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix15" / "tester" / \
    "fixtures" / "DnD_-_Ship_2.stl"
OWNER_SHA = "8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670"
OWNER_RAW_VOLUME = 690938.503316  # baseline measurement at 9cfd001/400fca3 (asserted vs probe)


def get(d, *keys, default=None):
    cur = d
    for k in keys:
        if not isinstance(cur, dict):
            return default
        cur = cur.get(k)
        if cur is None:
            return default
    return cur


def core_report(rep):
    """Report content excluding timing (for run-twice equality)."""
    if not isinstance(rep, dict):
        return None
    out = deepcopy(rep)
    deep = out.get("deep")
    if isinstance(deep, dict):
        deep.pop("elapsed_s", None)
    for k in ("elapsed_s", "elapsed", "wall_s", "duration_s"):
        out.pop(k, None)
    return out


def shells_sorted(rec_pair):
    ss = ((rec_pair or {}).get("shell_stats") or {}).get("shells") or []
    return sorted(({"triangles": s.get("triangles"), "signed_volume": s.get("signed_volume")}
                   for s in ss), key=lambda s: -(s["signed_volume"] or 0.0))


def shell_delta(pin, pout):
    if not pin or not pout:
        return None
    a, b = shells_sorted(pin), shells_sorted(pout)
    n = min(len(a), len(b))
    per = [{"in": a[i], "out": b[i],
            "dV": (b[i]["signed_volume"] - a[i]["signed_volume"]) if n else None} for i in range(n)]
    return {"count_in": len(a), "count_out": len(b), "per_shell": per,
            "small_shells_dV": [abs(x["dV"]) for x in per[1:]] if len(per) > 1 else None}


def repair_record(fettle, pair_bin, name, in_path, work, timeout, deep=False):
    rec = p14.record_repair_probe(fettle, pair_bin, name, in_path, work, timeout, deep=deep)
    rec["core_report"] = core_report(rec.get("report"))
    rec["report"] = rec.get("report")
    return rec


def probe_owner_raw(ctx):
    owner = Path(ctx["owner"])
    po = p14.pair_probe(ctx["pair_probe"], str(owner), ctx["timeout"])
    return {"name": "owner_raw", "input": str(owner), "sha256": p14.sha256_file(owner),
            "bytes": owner.stat().st_size, "exit": po["exit"], "wall_s": po["wall_s"],
            "pair": p14.compact_pair(po["data"]),
            "shells": shells_sorted(p14.compact_pair(po["data"])),
            "sha_matches_pin": p14.sha256_file(owner) == OWNER_SHA}


def attach_volume(rec, pin_pair, pout_pair):
    vin = (pin_pair or {}).get("signed_volume")
    vout = (pout_pair or {}).get("signed_volume")
    rec["volume"] = {
        "in": vin, "out": vout,
        "dV": None if (vin is None or vout is None) else vout - vin,
        "dV_ppm_of_in": None if (not vin or vout is None) else (vout - vin) / vin * 1e6,
        "shells": shell_delta(pin_pair, pout_pair),
    }
    return rec


def probe_owner_normal(ctx):
    w = ctx["work_dir"]
    owner = str(ctx["owner"])
    po_in = p14.pair_probe(ctx["pair_probe"], owner, ctx["timeout"])
    rec = repair_record(ctx["fettle"], ctx["pair_probe"], "owner_normal", owner, w, ctx["timeout"])
    rec["pair_input_full"] = p14.compact_pair(po_in["data"])
    attach_volume(rec, rec["pair_input_full"], rec.get("pair_output"))
    # determinism: second identical run
    rec2 = repair_record(ctx["fettle"], ctx["pair_probe"], "owner_normal_rerun", owner, w,
                         ctx["timeout"])
    rec["rerun"] = {"output_sha256": rec2.get("output_sha256"), "exit": rec2.get("exit"),
                    "wall_s": rec2.get("wall_s"),
                    "output_equal": rec2.get("output_sha256") == rec.get("output_sha256"),
                    "report_equal": rec2.get("core_report") == rec.get("core_report")}
    # idempotence: repair the repaired output
    if rec.get("output_exists"):
        idem = repair_record(ctx["fettle"], ctx["pair_probe"], "owner_normal_idempotent",
                             rec["output"], w, ctx["timeout"])
        attach_volume(idem, rec.get("pair_output"), idem.get("pair_output"))
        idem["output_equals_input"] = idem.get("output_sha256") == rec.get("output_sha256")
        rec["idempotent"] = {"exit": idem.get("exit"), "result_line": idem.get("result_line"),
                             "wall_s": idem.get("wall_s"),
                             "verdict": (idem.get("report") or {}).get("verdict"),
                             "result": (idem.get("report") or {}).get("result"),
                             "issues": (idem.get("report") or {}).get("issues"),
                             "actions_taken": (idem.get("report") or {}).get("actions_taken"),
                             "pair_output": idem.get("pair_output"),
                             "output_equals_input": idem["output_equals_input"]}
    return rec


def probe_owner_deep_original(ctx):
    w = ctx["work_dir"]
    owner = str(ctx["owner"])
    po_in = p14.pair_probe(ctx["pair_probe"], owner, ctx["timeout"])
    rec = repair_record(ctx["fettle"], ctx["pair_probe"], "owner_deep_original", owner, w,
                        ctx["timeout"], deep=True)
    attach_volume(rec, p14.compact_pair(po_in["data"]), rec.get("pair_output"))
    return rec


def probe_owner_deep_repaired(ctx):
    w = ctx["work_dir"]
    normal_out = Path(w) / "repaired" / "owner_normal.repaired.stl"
    if not normal_out.is_file():
        return {"name": "owner_deep_repaired", "skipped": "owner_normal output missing"}
    po_in = p14.pair_probe(ctx["pair_probe"], str(normal_out), ctx["timeout"])
    rec = repair_record(ctx["fettle"], ctx["pair_probe"], "owner_deep_repaired", str(normal_out),
                        w, ctx["timeout"], deep=True)
    attach_volume(rec, p14.compact_pair(po_in["data"]), rec.get("pair_output"))
    return rec


def gen_fixtures(gen_dir):
    gen_dir.mkdir(parents=True, exist_ok=True)
    out = {}
    for name, fn in (("clean_box", p14.fx_clean_box), ("bowtie_thin", p14.fx_bowtie_thin),
                     ("closed_pin_thin", p14.fx_closed_pin_thin),
                     ("cross_bowtie", p14.fx_cross_bowtie)):
        p = gen_dir / f"{name}.stl"
        tris = fn()
        p14.write_stl(p, tris)
        out[name] = {"path": str(p), "triangles": len(tris), "sha256": p14.sha256_file(p)}
    spike = gen_dir / "cube_spike_120k.stl"
    p14.write_stl(spike, p13.make_cube_grid_tris(100, 10.0, apex_uv=(50, 50),
                                                 apex_pos=(5.03, 5.07, -2.0)))
    out["cube_spike_120k"] = {"path": str(spike), "sha256": p14.sha256_file(spike)}
    return out


def probe_controls(ctx):
    """P5: clean box control, thin-wall advisory behaviour on synthetic fixtures."""
    w = ctx["work_dir"]
    fx = ctx["fixtures"]
    recs = {}
    recs["clean_box_repair"] = repair_record(ctx["fettle"], ctx["pair_probe"], "clean_box_repair",
                                             fx["clean_box"]["path"], w, ctx["timeout"])
    recs["clean_box_deep"] = repair_record(ctx["fettle"], ctx["pair_probe"], "clean_box_deep",
                                           fx["clean_box"]["path"], w, ctx["timeout"], deep=True)
    recs["bowtie_thin"] = repair_record(ctx["fettle"], ctx["pair_probe"], "bowtie_thin",
                                        fx["bowtie_thin"]["path"], w, ctx["timeout"])
    recs["closed_pin_thin"] = repair_record(ctx["fettle"], ctx["pair_probe"], "closed_pin_thin",
                                            fx["closed_pin_thin"]["path"], w, ctx["timeout"])
    return recs


def probe_repeatability(ctx):
    """P7: determinism/idempotence on a second fixture (cross_bowtie) + cube_spike_120k."""
    w = ctx["work_dir"]
    fx = ctx["fixtures"]
    recs = {}
    cb1 = repair_record(ctx["fettle"], ctx["pair_probe"], "cross_bowtie", fx["cross_bowtie"]["path"],
                        w, ctx["timeout"])
    cb2 = repair_record(ctx["fettle"], ctx["pair_probe"], "cross_bowtie_rerun",
                        fx["cross_bowtie"]["path"], w, ctx["timeout"])
    cb1["rerun"] = {"output_sha256": cb2.get("output_sha256"), "exit": cb2.get("exit"),
                    "output_equal": cb2.get("output_sha256") == cb1.get("output_sha256"),
                    "report_equal": cb2.get("core_report") == cb1.get("core_report")}
    if cb1.get("output_exists"):
        idem = repair_record(ctx["fettle"], ctx["pair_probe"], "cross_bowtie_idempotent",
                             cb1["output"], w, ctx["timeout"])
        cb1["idempotent"] = {"exit": idem.get("exit"), "result_line": idem.get("result_line"),
                             "report": idem.get("report"), "pair_output": idem.get("pair_output"),
                             "output_equals_input": idem.get("output_sha256") == cb1.get("output_sha256")}
    recs["cross_bowtie"] = cb1
    recs["cross_bowtie_rerun"] = cb2
    cs1 = repair_record(ctx["fettle"], ctx["pair_probe"], "cube_spike_120k",
                        fx["cube_spike_120k"]["path"], w, ctx["timeout"])
    cs2 = repair_record(ctx["fettle"], ctx["pair_probe"], "cube_spike_120k_rerun",
                        fx["cube_spike_120k"]["path"], w, ctx["timeout"])
    cs1["rerun"] = {"output_sha256": cs2.get("output_sha256"), "exit": cs2.get("exit"),
                    "output_equal": cs2.get("output_sha256") == cs1.get("output_sha256"),
                    "report_equal": cs2.get("core_report") == cs1.get("core_report")}
    recs["cube_spike_120k"] = cs1
    recs["cube_spike_120k_rerun"] = cs2
    return recs


PROBES = [
    ("owner_raw", probe_owner_raw),
    ("owner_normal", probe_owner_normal),
    ("owner_deep_original", probe_owner_deep_original),
    ("owner_deep_repaired", probe_owner_deep_repaired),
    ("controls", probe_controls),
    ("repeatability", probe_repeatability),
]

ROLLBACK_STUB = {
    "status": "not_run",
    "reason": "design pending — no local remesh/rollback pass exists at the baseline pin "
              "(400fca3 = fix14 code); the crafted rollback fixture (zone remesh fails "
              "validation -> pre-pass mesh kept + honest residual) is specified once the "
              "engineer recipe lands in R2 and verified in R3",
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER_DEFAULT))
    ap.add_argument("--out", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--only", action="append", default=[])
    args = ap.parse_args()

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    work = Path(args.work)
    work.mkdir(parents=True, exist_ok=True)
    t0 = time.monotonic()
    ctx = {"fettle": args.fettle_bin, "pair_probe": args.pair_probe, "owner": args.owner,
           "out": out, "work_dir": work, "timeout": args.timeout,
           "fixtures": gen_fixtures(work / "fix15_fixtures")}
    summary = {"schema": "fettle.verify.phase3_fix15_probes/1",
               "generated": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
               "fettle_bin": args.fettle_bin, "fettle_sha256": p14.sha256_file(args.fettle_bin),
               "pair_probe": args.pair_probe,
               "pair_probe_sha256": p14.sha256_file(args.pair_probe),
               "owner": args.owner, "owner_sha256": p14.sha256_file(args.owner),
               "fixtures": ctx["fixtures"],
               "probes": {}, "rollback_stub": ROLLBACK_STUB}
    for name, fn in PROBES:
        if args.only and name not in args.only:
            continue
        ts = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:  # noqa: BLE001 — recorded, the gate marks the run failed
            res = {"name": name, "error": f"{type(e).__name__}: {e}"}
        res["_elapsed_s"] = round(time.monotonic() - ts, 2)
        if name in ("controls", "repeatability"):
            for k, v in res.items():
                if k.startswith("_") or not isinstance(v, dict):
                    continue
                summary["probes"][k] = v
                (out / f"{k}.json").write_text(json.dumps(v, indent=1))
        else:
            summary["probes"][name] = res
            (out / f"{name}.json").write_text(json.dumps(res, indent=1))
        if "error" in res:
            print(f"[{name}] ERROR {res['error']}", flush=True)
        elif name in ("owner_normal", "owner_deep_original", "owner_deep_repaired"):
            rep = res.get("report") or {}
            po = res.get("pair_output") or {}
            print(f"[{name}] exit={res.get('exit')} wall={res.get('wall_s')}s "
                  f"verdict={rep.get('verdict')} pairs={get(po,'pairs','count')} "
                  f"strict={po.get('strict_watertight')} result={str(res.get('result_line'))[:120]}",
                  flush=True)
        elif name == "owner_raw":
            pa = res.get("pair") or {}
            print(f"[owner_raw] tris={pa.get('triangles')} shells={get((pa.get('diag') or {}),'shells')} "
                  f"nm_v={get((pa.get('diag') or {}),'non_manifold_vertices')} "
                  f"pairs={get((pa.get('pairs') or {}),'count')} vol={pa.get('signed_volume')}",
                  flush=True)
        elif name in ("controls", "repeatability"):
            for k, v in res.items():
                if not isinstance(v, dict):
                    continue
                po = v.get("pair_output") or {}
                print(f"[{k}] exit={v.get('exit')} verdict={(v.get('report') or {}).get('verdict')} "
                      f"pairs={get(po,'pairs','count')} out={str(v.get('output_sha256'))[:12]}",
                      flush=True)
    summary["elapsed_s"] = round(time.monotonic() - t0, 2)
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    print(f"PROBES_OK wall={summary['elapsed_s']}s", flush=True)


if __name__ == "__main__":
    main()
