#!/usr/bin/env python3
"""Independent validator for `fettle.framestats/1` JSON (Phase 3.1 charter D4).

Validates header + summary fields, types, finite numbers, frames > 0,
interval p50 <= p95 <= p99 <= max, ui/submit p50 <= p95 <= max, and optional
P3.1-B gate thresholds (--gate):
  fps_mean >= 57, interval p95 <= 20 ms, over_budget_pct <= 5,
  ui_ms p50 <= 1 ms, ui_ms p95 <= 3 ms.
Accepted shapes are flexible (header nested under `header`/`meta` or top-level;
summary under `summary`/`stats` or top-level; interval/ui/submit as nested
objects or flat `*_ms` keys) so the schema is checked semantically.

Exit: 0 valid (and gate pass if --gate), 1 invalid/gate fail, 2 usage/missing file.
"""
from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

HEADER_REQUIRED = [
    "adapter_name", "backend", "device_type", "driver", "present_mode",
    "desired_maximum_frame_latency", "window_inner_size", "native_pixels_per_point",
    "scene_tris", "objects", "version", "timestamp",
]
SUMMARY_REQUIRED = ["frames", "elapsed_s", "fps_mean", "over_budget_pct"]


def _get(d, *names):
    for n in names:
        if isinstance(d, dict) and n in d:
            return d[n]
    return None


def _section(doc, *names):
    for n in names:
        if isinstance(doc.get(n), dict):
            return doc[n]
    return doc


def _stat(section, prefix, stat):
    # nested: section["interval_ms"]["p50_ms"] or ["p50"]
    for cont in (f"{prefix}_ms", prefix):
        sub = section.get(cont)
        if isinstance(sub, dict):
            for key in (f"{stat}_ms", stat, f"{stat}"):
                if key in sub:
                    return sub[key]
    # flat: interval_p50_ms / interval_p50 / interval_ms_p50
    for key in (f"{prefix}_{stat}_ms", f"{prefix}_{stat}", f"{prefix}_ms_{stat}"):
        if key in section:
            return section[key]
    return None


def finite_num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(float(v))


def validate(doc):
    checks = []
    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        return bool(ok)

    if not isinstance(doc, dict):
        chk("root_object", False, type(doc).__name__)
        return {"passed": False, "checks": checks, "values": {}}
    schema = doc.get("schema")
    chk("schema_fettle_framestats_1", schema == "fettle.framestats/1", schema)
    header = _section(doc, "header", "meta")
    summary = _section(doc, "summary", "stats")
    missing_h = [k for k in HEADER_REQUIRED if _get(header, k) is None and doc.get(k) is None]
    chk("header_fields_present", not missing_h, {"missing": missing_h})
    missing_s = [k for k in SUMMARY_REQUIRED if _get(summary, k) is None and doc.get(k) is None]
    chk("summary_fields_present", not missing_s, {"missing": missing_s})

    vals = {}
    for stat in ("p50", "p95", "p99", "max"):
        v = _stat(summary, "interval", stat)
        if v is None:
            v = _stat(doc, "interval", stat)
        vals[f"interval_{stat}_ms"] = v
    for stat in ("p50", "p95", "max"):
        vals[f"ui_{stat}_ms"] = _stat(summary, "ui", stat) if _stat(summary, "ui", stat) is not None else _stat(doc, "ui", stat)
        vals[f"submit_{stat}_ms"] = _stat(summary, "submit", stat) if _stat(summary, "submit", stat) is not None else _stat(doc, "submit", stat)
    frames = _get(summary, "frames") if _get(summary, "frames") is not None else doc.get("frames")
    elapsed = _get(summary, "elapsed_s") if _get(summary, "elapsed_s") is not None else doc.get("elapsed_s")
    fps = _get(summary, "fps_mean") if _get(summary, "fps_mean") is not None else doc.get("fps_mean")
    over = _get(summary, "over_budget_pct") if _get(summary, "over_budget_pct") is not None else doc.get("over_budget_pct")
    vals.update({"frames": frames, "elapsed_s": elapsed, "fps_mean": fps, "over_budget_pct": over})

    chk("frames_positive_int", isinstance(frames, int) and not isinstance(frames, bool) and frames > 0, frames)
    chk("elapsed_s_positive_finite", finite_num(elapsed) and float(elapsed) > 0, elapsed)
    chk("fps_mean_positive_finite", finite_num(fps) and float(fps) > 0, fps)
    chk("over_budget_pct_range", finite_num(over) and 0.0 <= float(over) <= 100.0, over)

    # all stat fields present, finite, non-negative
    all_stats_present = True
    bad = []
    for k, v in vals.items():
        if k in ("frames", "elapsed_s", "fps_mean", "over_budget_pct"):
            continue
        if v is None:
            all_stats_present = False
            bad.append({"key": k, "value": v, "why": "missing"})
        elif not finite_num(v):
            bad.append({"key": k, "value": v, "why": "non-finite/not-number"})
        elif float(v) < 0.0:
            bad.append({"key": k, "value": v, "why": "negative"})
    chk("stat_fields_present_finite_nonneg", all_stats_present and not bad, bad)
    if all_stats_present and not bad:
        i = [float(vals[f"interval_{s}_ms"]) for s in ("p50", "p95", "p99", "max")]
        chk("interval_order_p50_le_p95_le_p99_le_max", i[0] <= i[1] <= i[2] <= i[3],
            {"interval_ms": i})
        ui = [float(vals[f"ui_{s}_ms"]) for s in ("p50", "p95", "max")]
        chk("ui_order_p50_le_p95_le_max", ui[0] <= ui[1] <= ui[2], {"ui_ms": ui})
        sub = [float(vals[f"submit_{s}_ms"]) for s in ("p50", "p95", "max")]
        chk("submit_order_p50_le_p95_le_max", sub[0] <= sub[1] <= sub[2], {"submit_ms": sub})
        # internal consistency: fps_mean roughly 1000 / interval_mean? only sanity
        chk("fps_mean_plausible_vs_elapsed",
            abs(float(fps) - float(frames) / float(elapsed)) <= max(5.0, 0.15 * float(fps)),
            {"fps_mean": fps, "frames/elapsed": round(float(frames) / float(elapsed), 3)})
    for hkey in ("desired_maximum_frame_latency", "window_inner_size", "native_pixels_per_point", "scene_tris", "objects"):
        v = _get(header, hkey) if _get(header, hkey) is not None else doc.get(hkey)
        chk(f"header_type_{hkey}", v is not None and (finite_num(v) or isinstance(v, (list, str))), v)
    return {"passed": all(c["ok"] for c in checks), "checks": checks, "values": vals}


def gate_check(vals):
    g = []
    def chk(name, ok, detail):
        g.append({"name": name, "ok": bool(ok), "detail": detail})
    def f(key):
        v = vals.get(key)
        return float(v) if finite_num(v) else None
    fps, p95, over = f("fps_mean"), f("interval_p95_ms"), f("over_budget_pct")
    ui50, ui95 = f("ui_p50_ms"), f("ui_p95_ms")
    chk("fps_mean_ge_57", fps is not None and fps >= 57.0, fps)
    chk("interval_p95_le_20ms", p95 is not None and p95 <= 20.0, p95)
    chk("over_budget_le_5pct", over is not None and over <= 5.0, over)
    chk("ui_p50_le_1ms", ui50 is not None and ui50 <= 1.0, ui50)
    chk("ui_p95_le_3ms", ui95 is not None and ui95 <= 3.0, ui95)
    return {"passed": all(c["ok"] for c in g), "checks": g}


def self_test():
    import tempfile
    good = {
        "schema": "fettle.framestats/1",
        "header": {
            "adapter_name": "NVIDIA GeForce RTX 3060 Ti", "backend": "Vulkan",
            "device_type": "DiscreteGpu", "driver": "NVIDIA", "present_mode": "AutoVsync",
            "desired_maximum_frame_latency": 2, "window_inner_size": [1280, 800],
            "native_pixels_per_point": 1.0, "scene_tris": 264, "objects": 2,
            "version": "0.1.0", "timestamp": "2026-12-17T00:00:00Z",
        },
        "summary": {
            "frames": 600, "elapsed_s": 10.0, "fps_mean": 60.0, "over_budget_pct": 0.5,
            "interval_ms": {"p50_ms": 16.7, "p95_ms": 16.8, "p99_ms": 17.0, "max_ms": 22.1},
            "ui_ms": {"p50_ms": 0.4, "p95_ms": 0.8, "max_ms": 2.0},
            "submit_ms": {"p50_ms": 0.2, "p95_ms": 0.4, "max_ms": 1.0},
        },
    }
    fails = []
    def expect(name, cond):
        print(("PASS" if cond else "FAIL"), name)
        if not cond:
            fails.append(name)
    r = validate(good)
    expect("valid doc passes", r["passed"])
    expect("gate passes", gate_check(r["values"])["passed"])
    bad = json.loads(json.dumps(good)); bad["summary"]["interval_ms"]["p95_ms"] = 30.0
    r2 = validate(bad)
    expect("bad ordering/gate fails", (not r2["passed"]) or (not gate_check(r2["values"])["passed"]))
    bad2 = json.loads(json.dumps(good)); bad2["summary"]["frames"] = 0
    expect("frames=0 fails", not validate(bad2)["passed"])
    bad3 = json.loads(json.dumps(good)); del bad3["header"]["adapter_name"]
    expect("missing header fails", not validate(bad3)["passed"])
    bad4 = json.loads(json.dumps(good)); bad4["summary"]["ui_ms"]["p50_ms"] = float("nan")
    # NaN is non-standard JSON; emulate via python doc directly
    expect("nan stat fails", not validate(bad4)["passed"])
    with tempfile.TemporaryDirectory() as td:
        p = Path(td) / "good.json"; p.write_text(json.dumps(good))
        out = Path(td) / "out.json"
        import subprocess
        rc = subprocess.run([sys.executable, __file__, "--input", str(p), "--gate", "--json", "--out", str(out)], capture_output=True, text=True)
        expect("cli valid+gate exit 0", rc.returncode == 0 and out.is_file())
        p2 = Path(td) / "bad.json"; p2.write_text(json.dumps(bad))
        rc2 = subprocess.run([sys.executable, __file__, "--input", str(p2), "--json"], capture_output=True, text=True)
        expect("cli invalid exit 1", rc2.returncode == 1)
    print(f"FRAMESTATS CHECK SELFTEST: {'OK' if not fails else 'FAIL'} ({6 - len(fails)}/6)")
    return 0 if not fails else 1


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--input", "-i", help="fettle.framestats/1 JSON path")
    ap.add_argument("--gate", action="store_true", help="also apply P3.1-B thresholds")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--out")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.input:
        ap.print_help(sys.stderr)
        return 2
    p = Path(args.input)
    if not p.is_file():
        print(f"PENDING/missing: framestats file not found: {p}", file=sys.stderr)
        return 2
    try:
        doc = json.loads(p.read_text())
    except Exception as exc:
        print(f"invalid JSON: {exc}", file=sys.stderr)
        return 1
    r = validate(doc)
    if args.gate:
        r["gate"] = gate_check(r["values"])
        r["passed"] = r["passed"] and r["gate"]["passed"]
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(r, indent=2) + "\n")
    if args.json:
        print(json.dumps(r, indent=2))
    else:
        for c in r["checks"]:
            print(("PASS" if c["ok"] else "FAIL"), c["name"], "" if c["ok"] else c["detail"])
        if "gate" in r:
            for c in r["gate"]["checks"]:
                print(("PASS" if c["ok"] else "FAIL"), "gate:" + c["name"], c["detail"])
        print("FRAMESTATS:", "PASS" if r["passed"] else "FAIL")
    return 0 if r["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
