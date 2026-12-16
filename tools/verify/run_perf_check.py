#!/usr/bin/env python3
"""Round 3 external performance protocol (testplan §4).

For deterministic grid-cube STL meshes (~100k / ~1M / ~5M triangles):
  * 1 warm-up run, then 5 timed runs;
  * external wall-clock via time.monotonic() around the repair subprocess
    (process start + STL read + repair + STL write);
  * single-threaded (jobs=1 equivalent; the helper calls the same repair API
    as fettle-bench perf with no parallelism);
  * records hardware/software environment and compares median to gate
    thresholds (<=5000 ms at ~1M, <=30000 ms at ~5M) and to run2 JSON medians.
"""
from __future__ import annotations

import argparse
import json
import platform
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]


def cmd_out(cmd):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=10).stdout.strip()
    except Exception as exc:
        return f"error: {exc}"


def hardware():
    model = ""
    for line in cmd_out(["lscpu"]).splitlines():
        if line.lower().startswith("model name"):
            model = line.split(":", 1)[1].strip()
    mem_kb = 0
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemTotal:"):
            mem_kb = int(line.split()[1])
    return {
        "host": platform.node(),
        "os": cmd_out(["bash", "-lc", "uname -srm"]),
        "distro": "CachyOS Linux 7.3.8-1-cachyos" if "cachyos" in cmd_out(["bash", "-lc", "uname -r"]).lower() else cmd_out(["bash", "-lc", "cat /etc/os-release | head -2"]),
        "cpu_model": model,
        "cpu_threads": cmd_out(["nproc"]),
        "memory_gib": round(mem_kb / 1024 / 1024, 2),
        "rustc": cmd_out(["rustc", "--version"]),
        "git_head": cmd_out(["git", "-C", str(REPO), "rev-parse", "--short", "HEAD"]),
        "timestamp_utc": cmd_out(["date", "-u", "+%Y-%m-%dT%H:%M:%SZ"]),
    }


def median(xs):
    s = sorted(xs)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2.0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dumper", required=True)
    ap.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/r3_perf")
    ap.add_argument("--out", default=str(HERE / "results/round3/perf_timing.json"))
    ap.add_argument("--reps", type=int, default=5)
    args = ap.parse_args()

    dumper = str(args.dumper)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    run2 = json.loads((REPO / "docs/benchmarks/phase0-run2.json").read_text())
    run2_by_label = {r["label"]: r for r in run2["perf"]["results"]}

    specs = [
        (91, "100k", 5_000.0),
        (289, "1M", 5_000.0),
        (645, "5M", 30_000.0),
    ]
    results = []
    for n, label, threshold in specs:
        input_path = outdir / f"grid_N{n}.stl"
        output_path = outdir / f"grid_N{n}_repaired.stl"
        gen = subprocess.run([dumper, "gen-grid", str(n), str(input_path)],
                             capture_output=True, text=True, timeout=120)
        if gen.returncode != 0:
            results.append({"label": label, "error": f"gen-grid failed: {gen.stderr[-300:]}"})
            continue
        gen_info = json.loads(gen.stdout.strip().splitlines()[-1])
        tris = gen_info["triangles"]
        input_bytes = input_path.stat().st_size

        def run_once(tag):
            if output_path.exists():
                output_path.unlink()
            t0 = time.monotonic()
            proc = subprocess.run([dumper, "repair", str(input_path), str(output_path)],
                                  capture_output=True, text=True, timeout=300)
            dt_ms = (time.monotonic() - t0) * 1000.0
            ok = proc.returncode == 0 and output_path.is_file()
            return {"tag": tag, "ms": dt_ms, "exit": proc.returncode, "ok": ok,
                    "stderr_tail": proc.stderr[-200:] if not ok else ""}

        warm = run_once("warm-up")
        times = []
        runs = []
        for rep in range(1, args.reps + 1):
            r = run_once(f"rep{rep}")
            runs.append(r)
            if r["ok"]:
                times.append(r["ms"])
        # light artifact sanity (no full topology re-check for multi-million meshes)
        art = {"exists": output_path.is_file(),
               "bytes": output_path.stat().st_size if output_path.is_file() else 0}
        if output_path.is_file() and art["bytes"] >= 84:
            import struct
            with open(output_path, "rb") as fh:
                head = fh.read(84)
            art["stl_triangles"] = struct.unpack_from("<I", head, 80)[0]
            art["matches_input_triangles"] = art["stl_triangles"] == tris
            art["header_count_consistent_by_size"] = art["bytes"] == 84 + 50 * art["stl_triangles"]
        med = median(times) if times else None
        r2 = run2_by_label.get(label, {})
        results.append({
            "label": label, "n": n, "triangles": tris,
            "input_file_bytes": input_bytes,
            "input_mb": round(input_bytes / 1e6, 2),
            "reps": args.reps, "warmup": warm,
            "runs": runs,
            "times_ms": times,
            "median_ms": med,
            "min_ms": min(times) if times else None,
            "max_ms": max(times) if times else None,
            "threshold_ms": threshold,
            "gate_pass": (med is not None and med <= threshold),
            "artifact_sanity": art,
            "run2_median_ms": r2.get("median_ms"),
            "run2_triangles": r2.get("triangles"),
            "delta_vs_run2_pct": (round((med - r2["median_ms"]) / r2["median_ms"] * 100.0, 2)
                                  if med is not None and r2.get("median_ms") else None),
        })
        print(f"[perf-check] {label}: tris={tris} median={med:.1f} ms "
              f"(run2={r2.get('median_ms')}) times={[round(t,1) for t in times]}")

    report = {
        "schema": "fettle.verify.perf_timing/1",
        "protocol": "external wall-clock (time.monotonic) around single-file repair subprocess "
                    "(read STL + repair + write STL), 1 warm-up + 5 timed reps, single-threaded, "
                    "deterministic grid cube STL inputs (N=91/289/645)",
        "external_timer": True,
        "jobs": 1,
        "reps": args.reps,
        "warm_up_runs": 1,
        "hardware": hardware(),
        "results": results,
        "g2_pass": all(r.get("gate_pass") for r in results if r.get("label") in ("1M", "5M")),
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"hardware": report["hardware"], "g2_pass": report["g2_pass"],
                      "summary": [{"label": r["label"], "triangles": r.get("triangles"),
                                   "median_ms": r.get("median_ms"),
                                   "run2_median_ms": r.get("run2_median_ms"),
                                   "delta_pct": r.get("delta_vs_run2_pct"),
                                   "gate_pass": r.get("gate_pass")} for r in results]}, indent=1))


if __name__ == "__main__":
    main()
