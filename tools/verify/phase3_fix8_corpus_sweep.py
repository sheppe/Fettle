#!/usr/bin/env python3
"""Phase 3.8-fix (phase3-fix8) — corpus/real repair sweep (before/after).

Runs `fettle repair <file> --json <tmp> ` (no -o; nothing written) over every
STL in corpus/real with a per-file timeout. Records a compact per-file record
+ status histogram. Never skips silently: timeouts and unparsable reports are
listed explicitly. Exit 0 whenever the corpus was enumerated (the sweep is a
measurement; the gate decides regression).
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--fettle-bin", default=str(ROOT / "target/release/fettle"))
    ap.add_argument("--corpus", default=str(ROOT / "corpus/real"))
    ap.add_argument("--timeout", type=float, default=60.0)
    ap.add_argument("--label", default="")
    ap.add_argument("--scratch", default=str(Path.home() / ".hermes/cache/scratch/fettle-p38-corpus"))
    args = ap.parse_args()
    fettle = Path(args.fettle_bin)
    corpus = Path(args.corpus)
    scratch = Path(args.scratch)
    scratch.mkdir(parents=True, exist_ok=True)
    files = sorted(corpus.glob("*.stl"))
    rep_path = scratch / "repair.json"
    records = []
    t_all = time.monotonic()
    for i, f in enumerate(files):
        if rep_path.exists():
            rep_path.unlink()
        t0 = time.monotonic()
        rec = {"name": f.name}
        try:
            p = subprocess.run([str(fettle), "repair", str(f), "--json", str(rep_path)],
                               cwd=str(ROOT), capture_output=True, text=True, timeout=args.timeout)
            rec["exit"] = p.returncode
            rec["timeout"] = False
            rec["stdout_tail"] = p.stdout[-400:] if p.returncode not in (0, 1) else ""
            rec["stderr_tail"] = p.stderr[-400:] if p.returncode not in (0, 1) else ""
        except subprocess.TimeoutExpired:
            rec["exit"] = None
            rec["timeout"] = True
        rec["wall_s"] = round(time.monotonic() - t0, 3)
        rep = None
        if rep_path.is_file():
            try:
                rep = json.loads(rep_path.read_text())
            except Exception as e:
                rec["json_error"] = str(e)
        rec["report_present"] = rep is not None
        if isinstance(rep, dict):
            r = rep.get("result") or {}
            post = rep.get("post") or {}
            pre = rep.get("pre") or {}
            rec.update({
                "verdict": rep.get("verdict"),
                "status": r.get("status"),
                "watertight": r.get("watertight"),
                "kernel_valid": rep.get("kernel_valid"),
                "kernel_status": str(rep.get("kernel_status") or "")[:160],
                "found": r.get("issues_found"),
                "fixed": r.get("issues_fixed"),
                "remaining": r.get("issues_remaining"),
                "warnings": r.get("warnings"),
                "triangles": r.get("triangles"),
                "post": {k: post.get(k) for k in (
                    "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
                    "inconsistent_edges", "duplicate_faces", "inverted_shells",
                    "degenerate_triangles", "watertight", "triangles")},
                "issues": [(it.get("category"), it.get("severity"), it.get("outcome"), it.get("count"))
                           for it in (rep.get("issues") or [])],
            })
        records.append(rec)
        if (i + 1) % 25 == 0 or i + 1 == len(files):
            print(f"[{i+1}/{len(files)}] {time.monotonic()-t_all:.1f}s", flush=True)

    def hist(key):
        h = {}
        for r in records:
            k = str(r.get(key))
            h[k] = h.get(k, 0) + 1
        return dict(sorted(h.items()))

    timeouts = [r["name"] for r in records if r.get("timeout")]
    errors = [r["name"] for r in records
              if (not r.get("timeout")) and (not r.get("report_present") or r.get("exit") not in (0, 1))]
    zero_nonwt = [r["name"] for r in records
                  if r.get("remaining") == 0 and r.get("report_present")
                  and (r.get("watertight") is False or r.get("kernel_valid") is False)]
    inconsistent_post = [r["name"] for r in records
                         if (r.get("post") or {}).get("inconsistent_edges")]
    partial_zero_rem = [r["name"] for r in records
                        if r.get("status") in ("partially_repaired", "could_not_repair")
                        and r.get("remaining") == 0]
    out = {
        "schema": "fettle.verify.phase3_fix8_corpus_sweep/1",
        "label": args.label,
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "fettle_bin": str(fettle),
        "fettle_sha256": sha256(fettle) if fettle.is_file() else None,
        "corpus": str(corpus),
        "corpus_files": len(files),
        "attempted": len(records),
        "timeout_per_file_s": args.timeout,
        "total_wall_s": round(time.monotonic() - t_all, 2),
        "status_histogram": hist("status"),
        "verdict_histogram": hist("verdict"),
        "exit_histogram": hist("exit"),
        "kernel_valid_histogram": hist("kernel_valid"),
        "watertight_histogram": hist("watertight"),
        "timeouts": timeouts,
        "errors": errors,
        "zero_remaining_nonwatertight_or_kernel_invalid": zero_nonwt,
        "partial_or_could_not_with_zero_remaining": partial_zero_rem,
        "inconsistent_edges_post_nonzero": inconsistent_post,
        "records": records,
    }
    outp = Path(args.out)
    outp.parent.mkdir(parents=True, exist_ok=True)
    outp.write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps({k: out[k] for k in (
        "label", "corpus_files", "attempted", "status_histogram", "verdict_histogram",
        "exit_histogram", "timeouts", "errors", "zero_remaining_nonwatertight_or_kernel_invalid",
        "partial_or_could_not_with_zero_remaining")}, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
