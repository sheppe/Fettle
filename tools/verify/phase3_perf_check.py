#!/usr/bin/env python3
"""Independent Phase 3 viewport performance report validator (P3-B).

Validates raw frame-time samples and claims without trusting the app:
  * >= 600 post-warm-up raw frame samples, finite, positive, plausible
  * mean <= 16.6 ms AND p95 <= 20.0 ms (p95 = nearest-rank on raw samples)
  * reported mean/p95 recomputed from raw samples (tolerance 0.25 ms)
  * wall-clock consistency: external wall time for the 600-frame run <= 12 s
    and not less than the claimed frame span (catches impossible/faked reports)
  * adapter name matches `vulkaninfo --summary` GPU deviceName (gated run must
    not be llvmpipe); optional llvmpipe baseline validated without fps gate
  * 3-run determinism: pairwise mean difference <= 10 % of the larger mean
Stdlib only. Exit 0 pass / 1 fail / 2 usage.
"""
from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

MEAN_LIMIT_MS = 16.6
P95_LIMIT_MS = 20.0
MIN_FRAMES = 600
MAX_WALL_S = 12.0
CLAIM_TOL_MS = 0.25
DET_TOL = 0.10


def load_report(path):
    d = json.loads(Path(path).read_text())
    if not isinstance(d, dict):
        raise ValueError("report must be a JSON object")
    return d


def raw_frames(d):
    for key in ("frames", "frame_times_ms", "samples_ms", "frame_ms"):
        if isinstance(d.get(key), list):
            return [float(x) for x in d[key]], key
    return None, None


def p95_nearest(samples):
    s = sorted(samples)
    k = max(1, math.ceil(0.95 * len(s)))
    return s[k - 1]


def adapter_name(d):
    for key in ("adapter", "adapter_name", "gpu", "device_name"):
        v = d.get(key)
        if isinstance(v, str) and v.strip():
            return v.strip()
        if isinstance(v, dict):
            for k2 in ("name", "device_name"):
                if isinstance(v.get(k2), str):
                    return v[k2].strip()
    return None


def triangle_count(d):
    for key in ("triangles", "scene_triangles", "triangle_count", "tri_count", "tris"):
        if isinstance(d.get(key), (int, float)) and d[key] > 0:
            return int(d[key])
    return None


def vulkan_adapters(text):
    names = []
    for line in text.splitlines():
        m = re.match(r"\s*deviceName\s*=\s*(.+?)\s*$", line)
        if m:
            names.append(m.group(1))
    return names


def get_vulkaninfo():
    try:
        p = subprocess.run(["vulkaninfo", "--summary"], capture_output=True,
                           text=True, timeout=20)
        return vulkan_adapters(p.stdout)
    except Exception:
        return []


def validate_report(d, vulkan_names=None, external_wall_s=None,
                    require_gate=True, label="report"):
    checks = []

    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        return bool(ok)

    frames, key = raw_frames(d)
    if frames is None:
        chk("raw_frames_present", False, "expected frames/frame_times_ms array")
        return {"label": label, "passed": False, "checks": checks, "stats": None}
    chk("raw_frames_present", True, {"key": key, "count": len(frames)})
    finite = [x for x in frames if math.isfinite(x)]
    chk("all_finite", len(finite) == len(frames))
    positive = all(x > 0.0 for x in finite)
    chk("positive_samples", positive)
    plausible = all(0.05 <= x <= 2000.0 for x in finite if x > 0)
    chk("plausible_range_0.05_2000ms", plausible,
        {"min": min(finite) if finite else None, "max": max(finite) if finite else None})
    if not finite:
        return {"label": label, "passed": False, "checks": checks, "stats": None}
    n = len(frames)
    if require_gate:
        chk("min_frames_600", n >= MIN_FRAMES, n)
    else:
        chk("baseline_min_frames_10", n >= 10, n)
    mean = sum(finite) / len(finite)
    p95 = p95_nearest(finite)
    s = sorted(finite)
    stats = {"count": n, "mean_ms": round(mean, 4), "p50_ms": round(s[len(s)//2], 4),
             "p95_ms": round(p95, 4), "p99_ms": round(s[max(0, math.ceil(0.99*n)-1)], 4),
             "min_ms": round(s[0], 4), "max_ms": round(s[-1], 4),
             "total_frame_s": round(sum(finite)/1000.0, 4)}
    # reported stats consistency
    rep_mean = d.get("mean_ms")
    if rep_mean is None and isinstance(d.get("stats"), dict):
        rep_mean = d["stats"].get("mean_ms")
    rep_p95 = d.get("p95_ms")
    if rep_p95 is None and isinstance(d.get("stats"), dict):
        rep_p95 = d["stats"].get("p95_ms")
    chk("claimed_mean_present", rep_mean is not None)
    chk("claimed_p95_present", rep_p95 is not None)
    if rep_mean is not None:
        chk("claimed_mean_matches_raw", abs(float(rep_mean) - mean) <= CLAIM_TOL_MS,
            {"claimed": rep_mean, "computed": round(mean, 4)})
    if rep_p95 is not None:
        chk("claimed_p95_matches_raw", abs(float(rep_p95) - p95) <= CLAIM_TOL_MS,
            {"claimed": rep_p95, "computed": round(p95, 4)})
    # warm-up exclusion recorded
    wf = d.get("warmup_frames", d.get("warmup"))
    chk("warm_up_recorded", isinstance(wf, int) and wf >= 1, wf)
    # adapter
    adapter = adapter_name(d)
    chk("adapter_recorded", bool(adapter), adapter)
    if vulkan_names is not None and adapter:
        match = any(a.lower() in adapter.lower() or adapter.lower() in a.lower()
                    for a in vulkan_names)
        chk("adapter_matches_vulkaninfo", match,
            {"adapter": adapter, "vulkan_devices": vulkan_names})
    if require_gate and adapter:
        chk("gated_adapter_not_llvmpipe", "llvmpipe" not in adapter.lower(), adapter)
    tris = triangle_count(d)
    if require_gate:
        chk("scene_about_2m_triangles",
            tris is not None and 1_800_000 <= tris <= 2_200_000, tris)
        chk("mean_le_16.6ms", mean <= MEAN_LIMIT_MS, round(mean, 4))
        chk("p95_le_20ms", p95 <= P95_LIMIT_MS, round(p95, 4))
    # wall-clock consistency
    total_s = sum(finite) / 1000.0
    rep_wall = d.get("wall_clock_s", d.get("wall_s"))
    if rep_wall is not None:
        rep_wall = float(rep_wall)
        chk("report_wall_ge_frame_span", rep_wall >= total_s * 0.90,
            {"wall": rep_wall, "frame_span": round(total_s, 3)})
        chk("report_wall_within_frame_span_plus_5s", rep_wall <= total_s + 5.0,
            {"wall": rep_wall, "frame_span": round(total_s, 3)})
    if external_wall_s is not None:
        ew = float(external_wall_s)
        chk("external_wall_le_12s", ew <= MAX_WALL_S, ew)
        chk("external_wall_ge_frame_span", ew >= total_s * 0.90,
            {"external_wall_s": ew, "frame_span": round(total_s, 3)})
        if rep_wall is not None:
            chk("external_vs_reported_wall_within_2s", abs(ew - rep_wall) <= 2.0,
                {"external": ew, "reported": rep_wall})
    passed = all(c["ok"] for c in checks)
    return {"label": label, "passed": passed, "checks": checks, "stats": stats,
            "adapter": adapter, "triangles": tris}


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--report", action="append", default=[],
                    help="perf report JSON (repeatable; first is gated run)")
    ap.add_argument("--baseline", action="append", default=[],
                    help="llvmpipe baseline report JSON")
    ap.add_argument("--external-wall-s", type=float, default=None)
    ap.add_argument("--out", default=None, help="write result JSON here")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--selftest", action="store_true")
    args = ap.parse_args(argv)
    if args.selftest:
        return selftest()
    if not args.report:
        print("usage: --report <perf.json> (or --selftest)", file=sys.stderr)
        return 2
    vk = get_vulkaninfo()
    results = []
    for i, rp in enumerate(args.report):
        d = load_report(rp)
        ext = args.external_wall_s if i == 0 else None
        results.append(validate_report(d, vk, ext, require_gate=True, label=rp))
    baselines = []
    for bp in args.baseline:
        d = load_report(bp)
        b = validate_report(d, vk, None, require_gate=False, label=bp)
        b["is_llvmpipe"] = bool(b.get("adapter") and "llvmpipe" in b["adapter"].lower())
        baselines.append(b)
    det = None
    if len(args.report) >= 2 and all(r["stats"] for r in results):
        means = [r["stats"]["mean_ms"] for r in results]
        spread = (max(means) - min(means)) / max(means) if max(means) > 0 else 1.0
        det = {"means_ms": means, "relative_spread": round(spread, 4),
               "ok": spread <= DET_TOL}
    passed = all(r["passed"] for r in results) and (det is None or det["ok"]) \
        and (not baselines or all(b["passed"] or not b["checks"] for b in baselines))
    out = {"schema": "fettle.verify.phase3_perf_check/1", "passed": passed,
           "vulkan_devices": vk, "reports": results,
           "baselines": baselines, "determinism": det,
           "gated_runs": len(results), "baseline_runs": len(baselines)}
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    if args.json:
        print(json.dumps(out, indent=2))
    else:
        for r in results:
            print(f"{'PASS' if r['passed'] else 'FAIL'} {r['label']} "
                  f"mean={r['stats']['mean_ms'] if r['stats'] else None} "
                  f"p95={r['stats']['p95_ms'] if r['stats'] else None} "
                  f"adapter={r.get('adapter')}")
            for c in r["checks"]:
                if not c["ok"]:
                    print("  FAIL", c["name"], c["detail"])
        if det:
            print("determinism:", det)
        for b in baselines:
            print(("PASS" if b["passed"] else "WARN"), "baseline", b["label"],
                  "llvmpipe" if b.get("is_llvmpipe") else "adapter?",
                  b["stats"]["mean_ms"] if b["stats"] else None)
        print("PERF CHECK:", "PASS" if passed else "FAIL")
    return 0 if passed else 1


def selftest():
    import tempfile
    good_frames = [14.0 + (i % 7) * 0.25 for i in range(600)]
    mean = sum(good_frames) / len(good_frames)
    p95 = p95_nearest(good_frames)
    base = {"schema": "fettle.viewport-perf/1", "adapter": "NVIDIA GeForce RTX 3060 Ti",
            "triangles": 2_000_000, "warmup_frames": 60, "vsync": True,
            "frames": good_frames, "mean_ms": round(mean, 4), "p95_ms": round(p95, 4),
            "wall_clock_s": round(sum(good_frames)/1000 + 1.0, 3)}
    vk = ["NVIDIA GeForce RTX 3060 Ti", "llvmpipe (LLVM 23.1.7, 256 bits)"]
    failures = []
    def expect(name, cond):
        print(("PASS" if cond else "FAIL"), name)
        if not cond:
            failures.append(name)
    r = validate_report(base, vk, external_wall_s=10.5)
    expect("valid report passes", r["passed"])
    # fake mean claim
    bad = dict(base, mean_ms=10.0)
    expect("claimed mean mismatch fails", not validate_report(bad, vk, 10.5)["passed"])
    # too few frames
    bad = dict(base, frames=good_frames[:400])
    expect("400 frames fails", not validate_report(bad, vk, 10.5)["passed"])
    # slow frames
    slow = dict(base, frames=[30.0] * 600, mean_ms=30.0, p95_ms=30.0)
    expect("slow frames fail", not validate_report(slow, vk, 10.5)["passed"])
    # p95 fails even if mean passes
    skew = [12.0] * 560 + [60.0] * 40
    sk_mean = sum(skew) / len(skew)
    sk = dict(base, frames=skew, mean_ms=round(sk_mean, 4), p95_ms=round(p95_nearest(skew), 4),
              wall_clock_s=round(sum(skew)/1000 + 1.0, 3))
    expect("p95 gate catches tail", not validate_report(sk, vk, 10.5)["passed"])
    # adapter mismatch
    bad = dict(base, adapter="Intel UHD 630")
    expect("adapter mismatch fails", not validate_report(bad, vk, 10.5)["passed"])
    # llvmpipe gated fails but baseline passes
    ll = dict(base, adapter="llvmpipe (LLVM 23.1.7, 256 bits)", frames=[60.0]*600,
              mean_ms=60.0, p95_ms=60.0, wall_clock_s=37.0)
    expect("llvmpipe gated fails", not validate_report(ll, vk, 10.5)["passed"])
    expect("llvmpipe baseline accepted", validate_report(ll, vk, None, require_gate=False)["passed"])
    # wall clock impossible / contradicted
    expect("external wall >12s fails", not validate_report(base, vk, 12.5)["passed"])
    expect("external wall faster than frames fails", not validate_report(base, vk, 1.0)["passed"])
    # determinism
    r2 = validate_report(dict(base, frames=[x * 1.05 for x in good_frames],
                              mean_ms=round(mean * 1.05, 4), p95_ms=round(p95 * 1.05, 4)), vk, 11.0)
    means = [r["stats"]["mean_ms"], r2["stats"]["mean_ms"]]
    spread = (max(means) - min(means)) / max(means)
    expect("5% drift within 10% determinism", spread <= DET_TOL)
    # CLI smoke with temp files
    with tempfile.TemporaryDirectory() as td:
        p = Path(td) / "good.json"; p.write_text(json.dumps(base))
        rc = subprocess.run([sys.executable, __file__, "--report", str(p),
                             "--external-wall-s", "10.5", "--out", str(Path(td)/"o.json")],
                            capture_output=True, text=True)
        expect("cli valid exit 0", rc.returncode == 0 and (Path(td)/"o.json").is_file())
        p2 = Path(td) / "bad.json"; p2.write_text(json.dumps(dict(base, mean_ms=5.0)))
        rc2 = subprocess.run([sys.executable, __file__, "--report", str(p2)],
                             capture_output=True, text=True)
        expect("cli invalid exit 1", rc2.returncode == 1)
    print(f"PHASE3 PERF CHECK SELFTEST: {'OK' if not failures else 'FAIL'} ({13 - len(failures)}/13)")
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
