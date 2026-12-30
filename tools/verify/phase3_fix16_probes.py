#!/usr/bin/env python3
"""Phase 3.8-fix 9 (phase3-fix16) R1 — baseline/acceptance probes: owlbear cub true-clean.

Owner report: "Didn't we have it properly repairing the owlbear cub model? It now fails to
fully repair it even after a lengthy deep repair."

Target (PLAN D-F16-1/7, provisional until the research memo is ruled): `fettle repair
<owlbear> --deep` reaches a truly clean state — exit 0, `repaired`, 0 remaining, strict
watertight (0 boundary/NM edges/NM vertices/inconsistent/degenerate/duplicate), 0
intersecting pairs on the tester's independent `pair_probe`, kernel validate OK, volume
within 0.1% of 4378.087446 mm3, deterministic across runs, re-repair -> `checked` 0 actions,
deep rounds <= 5. Normal repair must be at least as good as baseline (no new blocking class,
pairs <= baseline, honest if still partial). At the baseline pin 940b7bf every target-state
check FAILS (deep ends 3 rounds `no_progress` with 12 NM vertices / 975 pairs) — negative
self-test; the gate evaluates it.

Probes (own pair_probe, own timing; owner file read from --owner, sha pinned):
  P1  owlbear_raw        raw facts (tris, shells, boundary/NM edges, NM vertices, dup/degen/
                         inconsistent, pairs, volume)
  P2  owlbear_normal     normal repair: exit/verdict/pairs in->out/NM/shells/volume/issues/
                         Result; kernel fields
  P3  owlbear_deep       --deep on the raw file: exit, deep {rounds, stopped, watertight,
                         elapsed_s}, pairs in->out, topology, volume, thin walls, issues, copy;
                         run twice -> output sha equality + core report equality (determinism)
  P4  owlbear_deep_idempotent  normal repair of the deep output (re-import state, UX_DELTA §3)
  P4b owlbear_deep_on_output   --deep on the deep output (re-deep: completion gate false, no
                               geometry change, no completion action); face-hash diff input/output
  P5  owlbear_repaired_fix7    pair_probe on the saved phase-3.8-fix7 output (historical ruler)
  P6  controls           ship normal + deep-raw + re-repair, dragon raw/repaired, clean box
(P7 corpus sweep + workspace hygiene + the fix13 fixture matrix are run by the gate.)

Usage:
  python3 tools/verify/phase3_fix16_probes.py --fettle-bin F --pair-probe P \
      --owner OWLBEAR.stl --fixtures DIR --out OUTDIR --work WORKDIR [--only name ...]
"""
import argparse
import hashlib
import json
import os
import struct
import sys
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import phase3_fix14_probes as p14  # noqa: E402  (record_repair_probe, pair_probe, fixtures)
import phase3_fix15_probes as p15  # noqa: E402  (repair_record, attach_volume, core_report)

PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix16"
OWNER_DEFAULT = SCRATCH / "tester" / "fixtures" / "Owlbear_Cub_01_32mm.stl"
FIXTURES_DEFAULT = SCRATCH / "tester" / "fixtures"
OWNER_SHA = "36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df"
FIX7_OWLBEAR_SHA = "b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf"
SHIP_SHA = "8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670"
# baseline facts the raw probe must reproduce (measured; D-F16-7 baseline recording)
OWLBEAR_RAW_FACTS = {"triangles": 1599871, "shells": 14, "boundary_edges": 430,
                     "non_manifold_edges": 13, "non_manifold_vertices": 24,
                     "duplicate_faces": 4, "degenerate_triangles": 1,
                     "inconsistent_edges": 8, "pairs": 785, "distinct_faces": 726,
                     "volume": 4378.087446}


def probe_owlbear_raw(ctx):
    po = p14.pair_probe(ctx["pair_probe"], ctx["owner"], ctx["timeout"])
    pair = p14.compact_pair(po["data"])
    d = pair.get("diag") or {}
    facts = {
        "triangles": pair.get("triangles"), "shells": d.get("shells"),
        "boundary_edges": d.get("boundary_edges"), "non_manifold_edges": d.get("non_manifold_edges"),
        "non_manifold_vertices": d.get("non_manifold_vertices"),
        "duplicate_faces": d.get("duplicate_faces"), "degenerate_triangles": d.get("degenerate_triangles"),
        "inconsistent_edges": d.get("inconsistent_edges"),
        "pairs": p15.get(pair, "pairs", "count"), "distinct_faces": p15.get(pair, "pairs", "distinct_faces"),
        "volume": pair.get("signed_volume"),
    }
    return {"name": "owlbear_raw", "input": ctx["owner"], "sha256": p14.sha256_file(ctx["owner"]),
            "sha_matches_pin": p14.sha256_file(ctx["owner"]) == OWNER_SHA,
            "bytes": Path(ctx["owner"]).stat().st_size, "exit": po["exit"], "wall_s": po["wall_s"],
            "pair": pair, "shells": p15.shells_sorted(pair), "facts": facts,
            "facts_match_baseline": all(
                (abs(facts[k] - v) < 0.01) if k == "volume" else (facts[k] == v)
                for k, v in OWLBEAR_RAW_FACTS.items())}


def _repair_with_volume(ctx, name, in_path, deep=False):
    rec = p15.repair_record(ctx["fettle"], ctx["pair_probe"], name, in_path, ctx["work_dir"],
                            ctx["timeout"], deep=deep)
    p15.attach_volume(rec, rec.get("pair_input"), rec.get("pair_output"))
    return rec


def probe_owlbear_normal(ctx):
    return _repair_with_volume(ctx, "owlbear_normal", ctx["owner"], deep=False)


def _make_rss_wrapper(work):
    """A stand-in 'fettle' wrapper: runs the real binary and records the child's peak RSS
    (ru_maxrss of the wrapper's only child) to $FT_RSS_FILE."""
    work = Path(work)
    py = work / "rss_wrap.py"
    sh = work / "fettle_rss.sh"
    py.write_text(
        "import os, resource, subprocess, sys\n"
        "r = subprocess.run([os.environ['FT_REAL_FETTLE']] + sys.argv[1:])\n"
        "open(os.environ['FT_RSS_FILE'], 'w').write(str(resource.getrusage("
        "resource.RUSAGE_CHILDREN).ru_maxrss))\n"
        "sys.exit(r.returncode)\n")
    sh.write_text(f"#!/bin/sh\nexec python3 {py} \"$@\"\n")
    sh.chmod(0o755)
    return str(sh)


def _face_hash_counts(path):
    data = Path(path).read_bytes()
    (n,) = struct.unpack_from("<I", data, 80)
    c = Counter()
    for v in struct.iter_unpack("<12fxx", data[84:84 + n * 50]):
        bits = struct.unpack("<9I", struct.pack("<9f", v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11]))
        tri = tuple(sorted((bits[0:3], bits[3:6], bits[6:9])))
        c[hashlib.blake2b(struct.pack("<9I", *tri[0], *tri[1], *tri[2]), digest_size=12).digest()] += 1
    return n, c


def face_hash_diff(path_a, path_b):
    """Face-key multiset diff of two binary STLs (f32 bits, sorted-vertex canonical,
    96-bit blake2b digest per face) — independent of triangle order and normals."""
    na, ca = _face_hash_counts(path_a)
    nb, cb = _face_hash_counts(path_b)
    return {"triangles_a": na, "triangles_b": nb,
            "identical": sum((ca & cb).values()), "removed": sum((ca - cb).values()),
            "added": sum((cb - ca).values())}


def probe_owlbear_deep(ctx):
    rec = _repair_with_volume(ctx, "owlbear_deep", ctx["owner"], deep=True)
    # determinism: second identical deep run, via the RSS wrapper (peak RSS of the child)
    rss_file = Path(ctx["work_dir"]) / "rss_deep_rerun.txt"
    if rss_file.exists():
        rss_file.unlink()
    os.environ["FT_REAL_FETTLE"] = ctx["fettle"]
    os.environ["FT_RSS_FILE"] = str(rss_file)
    ctx2 = dict(ctx, fettle=_make_rss_wrapper(ctx["work_dir"]))
    rec2 = _repair_with_volume(ctx2, "owlbear_deep_rerun", ctx["owner"], deep=True)
    peak = None
    try:
        peak = int(rss_file.read_text().strip())
    except Exception:
        pass
    rec["rerun"] = {"output_sha256": rec2.get("output_sha256"), "exit": rec2.get("exit"),
                    "wall_s": rec2.get("wall_s"), "deep": (rec2.get("report") or {}).get("deep"),
                    "output_equal": rec2.get("output_sha256") == rec.get("output_sha256"),
                    "report_equal": rec2.get("core_report") == rec.get("core_report"),
                    "peak_rss_kb": peak}
    return rec


def probe_owlbear_deep_idempotent(ctx):
    deep_out = Path(ctx["work_dir"]) / "repaired" / "owlbear_deep.repaired.stl"
    if not deep_out.is_file():
        return {"name": "owlbear_deep_idempotent", "skipped": "owlbear_deep output missing"}
    rec = _repair_with_volume(ctx, "owlbear_deep_idempotent", str(deep_out), deep=False)
    rec["output_equals_input"] = rec.get("output_sha256") == p14.sha256_file(deep_out)
    return rec


def probe_owlbear_deep_on_output(ctx):
    deep_out = Path(ctx["work_dir"]) / "repaired" / "owlbear_deep.repaired.stl"
    if not deep_out.is_file():
        return {"name": "owlbear_deep_on_output", "skipped": "owlbear_deep output missing"}
    rec = _repair_with_volume(ctx, "owlbear_deep_on_output", str(deep_out), deep=True)
    out = rec.get("output")
    if out and Path(out).is_file():
        rec["faces_vs_input"] = face_hash_diff(str(deep_out), out)
        rec["bytes_equal_input"] = p14.sha256_file(str(deep_out)) == p14.sha256_file(out)
    return rec


def probe_owlbear_fix7(ctx):
    p = Path(ctx["fixtures"]) / "owlbear_repaired.stl"
    po = p14.pair_probe(ctx["pair_probe"], str(p), ctx["timeout"])
    pair = p14.compact_pair(po["data"])
    return {"name": "owlbear_repaired_fix7", "input": str(p), "sha256": p14.sha256_file(p),
            "exit": po["exit"], "wall_s": po["wall_s"], "pair": pair,
            "shells": p15.shells_sorted(pair)}


def probe_controls(ctx):
    fx = ctx["fixtures"]
    recs = {}
    recs["ship_normal"] = _repair_with_volume(ctx, "ship_normal",
                                              str(Path(fx) / "DnD_-_Ship_2.stl"), deep=False)
    recs["ship_deep_raw"] = _repair_with_volume(ctx, "ship_deep_raw",
                                                str(Path(fx) / "DnD_-_Ship_2.stl"), deep=True)
    ship_out = Path(ctx["work_dir"]) / "repaired" / "ship_normal.repaired.stl"
    if ship_out.is_file():
        recs["ship_rerun"] = _repair_with_volume(ctx, "ship_rerun", str(ship_out), deep=False)
    recs["dragon_raw"] = _repair_with_volume(ctx, "dragon_raw",
                                             str(Path(fx) / "dragon_head_1.stl"), deep=False)
    recs["dragon_repaired"] = _repair_with_volume(ctx, "dragon_repaired",
                                                  str(Path(fx) / "dragon_repaired.stl"), deep=False)
    gen = Path(ctx["work_dir"]) / "fix16_fixtures"
    gen.mkdir(parents=True, exist_ok=True)
    cb = gen / "clean_box.stl"
    p14.write_stl(cb, p14.fx_clean_box())
    recs["clean_box_repair"] = _repair_with_volume(ctx, "clean_box_repair", str(cb), deep=False)
    recs["clean_box_deep"] = _repair_with_volume(ctx, "clean_box_deep", str(cb), deep=True)
    return recs


PROBES = [
    ("owlbear_raw", probe_owlbear_raw),
    ("owlbear_normal", probe_owlbear_normal),
    ("owlbear_deep", probe_owlbear_deep),
    ("owlbear_deep_idempotent", probe_owlbear_deep_idempotent),
    ("owlbear_deep_on_output", probe_owlbear_deep_on_output),
    ("owlbear_fix7", probe_owlbear_fix7),
    ("controls", probe_controls),
]


def _print_rec(name, r):
    rep = r.get("report") or {}
    po = r.get("pair_output") or {}
    print(f"[{name}] exit={r.get('exit')} wall={r.get('wall_s')}s verdict={rep.get('verdict')} "
          f"pairs={p15.get(po, 'pairs', 'count')} strict={po.get('strict_watertight')} "
          f"result={str(r.get('result_line'))[:130]}", flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER_DEFAULT))
    ap.add_argument("--fixtures", default=str(FIXTURES_DEFAULT))
    ap.add_argument("--out", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--timeout", type=int, default=900)
    ap.add_argument("--only", action="append", default=[])
    args = ap.parse_args()

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    work = Path(args.work)
    work.mkdir(parents=True, exist_ok=True)
    t0 = time.monotonic()
    ctx = {"fettle": args.fettle_bin, "pair_probe": args.pair_probe, "owner": args.owner,
           "fixtures": args.fixtures, "out": out, "work_dir": work, "timeout": args.timeout}
    summary = {"schema": "fettle.verify.phase3_fix16_probes/1",
               "generated": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
               "fettle_bin": args.fettle_bin, "fettle_sha256": p14.sha256_file(args.fettle_bin),
               "pair_probe": args.pair_probe, "pair_probe_sha256": p14.sha256_file(args.pair_probe),
               "owner": args.owner, "owner_sha256": p14.sha256_file(args.owner),
               "fixtures_dir": args.fixtures, "probes": {}}
    for name, fn in PROBES:
        if args.only and name not in args.only:
            continue
        ts = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:  # noqa: BLE001 — recorded; gate marks the run failed
            res = {"name": name, "error": f"{type(e).__name__}: {e}"}
        res["_elapsed_s"] = round(time.monotonic() - ts, 2)
        if name == "controls":
            for k, v in res.items():
                if k.startswith("_") or not isinstance(v, dict):
                    continue
                summary["probes"][k] = v
                (out / f"{k}.json").write_text(json.dumps(v, indent=1))
                _print_rec(k, v)
        else:
            summary["probes"][name] = res
            (out / f"{name}.json").write_text(json.dumps(res, indent=1))
            if "error" in res:
                print(f"[{name}] ERROR {res['error']}", flush=True)
            elif name == "owlbear_raw":
                print(f"[owlbear_raw] tris={res['facts'].get('triangles')} shells={res['facts'].get('shells')} "
                      f"bnd={res['facts'].get('boundary_edges')} nm_e={res['facts'].get('non_manifold_edges')} "
                      f"nm_v={res['facts'].get('non_manifold_vertices')} pairs={res['facts'].get('pairs')} "
                      f"vol={res['facts'].get('volume')} match={res['facts_match_baseline']}", flush=True)
            elif name == "owlbear_fix7":
                print(f"[owlbear_fix7] tris={res['pair'].get('triangles')} "
                      f"pairs={p15.get(res['pair'], 'pairs', 'count')} "
                      f"vol={res['pair'].get('signed_volume')}", flush=True)
            else:
                _print_rec(name, res)
    summary["elapsed_s"] = round(time.monotonic() - t0, 2)
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    print(f"PROBES_OK wall={summary['elapsed_s']}s", flush=True)


if __name__ == "__main__":
    main()
