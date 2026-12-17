#!/usr/bin/env python3
"""Phase 3.2 CLI gate: real owlbear deep repair + merge, clean deep no-op, honest non-convergence.

Independently runs the release `fettle` binary on fresh copies of the owner's files
(copied from the read-only USB mount into scratch; the USB files are never written)
and writes `cli_gate.json`. Exit 0 if every check passes, 1 otherwise.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
USB_FILES = {
    "owlbear": Path("/run/media/sheppe/Sheppe Storage/3D Objects/D&D/Minis/Monsters/Owlbear_01_32mm.stl"),
    "base": Path("/run/media/sheppe/Sheppe Storage/3D Objects/D&D/Minis/Bases/mz4250 bases/large_creature.stl"),
}
DEFAULT_SCRATCH = Path.home() / ".hermes/cache/scratch/fettle-ui2-p32-gate"
BASE_FALLBACK = Path.home() / ".hermes/cache/scratch/fettle-ui2"


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def run(cmd: list[str], timeout: float, log_path: Path) -> dict:
    t0 = time.monotonic()
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        elapsed = time.monotonic() - t0
        log_path.write_text(
            f"$ {' '.join(cmd)}\nexit={p.returncode} elapsed_s={elapsed:.3f}\n"
            f"--- stdout ---\n{p.stdout}\n--- stderr ---\n{p.stderr}\n"
        )
        return {"cmd": cmd, "exit": p.returncode, "elapsed_s": round(elapsed, 3),
                "stdout": p.stdout, "stderr": p.stderr, "timeout": False, "log": str(log_path)}
    except subprocess.TimeoutExpired as e:
        elapsed = time.monotonic() - t0
        out = (e.stdout or "") if isinstance(e.stdout, str) else (e.stdout or b"").decode("utf-8", "replace")
        err = (e.stderr or "") if isinstance(e.stderr, str) else (e.stderr or b"").decode("utf-8", "replace")
        log_path.write_text(f"$ {' '.join(cmd)}\nTIMEOUT after {elapsed:.1f}s\n--- stdout ---\n{out}\n--- stderr ---\n{err}\n")
        return {"cmd": cmd, "exit": None, "elapsed_s": round(elapsed, 3),
                "stdout": out, "stderr": err, "timeout": True, "log": str(log_path)}


def load_json(p: Path):
    try:
        return json.loads(p.read_text())
    except Exception:
        return None


def write_long_sliver_stl(path: Path) -> int:
    """Replicate crates/repair/tests/deep_repair.rs::long_sliver_box() as an STL."""
    c = [(0, 0, 0), (20, 0, 0), (20, 20, 0), (0, 20, 0),
         (0, 0, 20), (20, 0, 20), (20, 20, 20), (0, 20, 20)]
    faces = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4),
             (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]
    tris = [[c[i] for i in f] for f in faces]
    a, b, cc = tris[0]
    mid = [(a[i] + b[i]) / 2.0 for i in range(3)]
    p = [mid[i] + (cc[i] - mid[i]) * 1e-12 for i in range(3)]
    long_tris = [[a, b, p], [b, cc, p], [cc, a, p]] + tris[1:]
    with path.open("w") as f:
        f.write("solid long_sliver\n")
        for t in long_tris:
            f.write("facet normal 0 0 1\nouter loop\n")
            for q in t:
                f.write("vertex %.17g %.17g %.17g\n" % tuple(q))
            f.write("endloop\nendfacet\n")
        f.write("endsolid long_sliver\n")
    return len(long_tris)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--scratch", default=str(DEFAULT_SCRATCH))
    ap.add_argument("--out", default=str(REPO / "tools/verify/results/phase3-fix2/round2/cli_gate.json"))
    ap.add_argument("--skip-usb-copy", action="store_true", help="use existing scratch copies (dev only)")
    args = ap.parse_args()

    scratch = Path(args.scratch)
    scratch.mkdir(parents=True, exist_ok=True)
    fettle = REPO / "target/release/fettle"
    checks: list[dict] = []
    metrics: dict = {}

    def chk(name: str, ok: bool, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(detail, ensure_ascii=False)}")

    # 1. Fresh copies from read-only USB mount (never write there); fall back only if skipped.
    inputs: dict[str, dict] = {}
    for key, src in USB_FILES.items():
        dst = scratch / src.name
        ok_copy = True
        if not args.skip_usb_copy:
            try:
                shutil.copy2(src, dst)
            except Exception as e:
                ok_copy = False
                chk(f"usb_copy_{key}", False, {"src": str(src), "error": str(e)})
        if not dst.is_file() and BASE_FALLBACK.joinpath(src.name).is_file():
            shutil.copy2(BASE_FALLBACK / src.name, dst)
            ok_copy = True
        if dst.is_file():
            inputs[key] = {"src": str(src), "copy": str(dst), "bytes": dst.stat().st_size,
                           "sha256": sha256_file(dst), "copied": ok_copy}
        else:
            chk(f"input_{key}_present", False, {"src": str(src), "copy": str(dst)})
    if "owlbear" not in inputs or "base" not in inputs:
        summary = {"passed": sum(1 for c in checks if c["ok"]), "total": len(checks), "all_ok": False}
        Path(args.out).write_text(json.dumps({"schema": "fettle.phase3_2.cli_gate/1", "checks": checks,
                                              "summary": summary}, indent=2) + "\n")
        return 1
    owlbear = Path(inputs["owlbear"]["copy"])
    base = Path(inputs["base"]["copy"])
    for key, meta in inputs.items():
        chk(f"fresh_copy_{key}", Path(meta["copy"]).stat().st_size > 0,
            {"bytes": meta["bytes"], "sha256": meta["sha256"], "src": meta["src"]})

    # 2. Toolchain binary present / build if requested.
    if not fettle.is_file():
        b = subprocess.run(["cargo", "build", "--release", "--workspace"], cwd=REPO)
        chk("release_binary_available", b.returncode == 0, {"build_exit": b.returncode})
    chk("release_binary_available", fettle.is_file(), {"binary": str(fettle)})

    # 3. Owlbear deep repair.
    deep_json = scratch / "owlbear_deep.json"
    deep_out = scratch / "owlbear_deep_fixed.stl"
    r = run([str(fettle), "repair", str(owlbear), "--deep", "-o", str(deep_out), "--json", str(deep_json)],
            660.0, scratch / "owlbear_deep.log")
    rep = load_json(deep_json) or {}
    res = rep.get("result") or {}
    deep = rep.get("deep")
    metrics["deep_repair"] = {
        "exit": r["exit"], "wall_s": r["elapsed_s"], "status": res.get("status"),
        "watertight": res.get("watertight"), "triangles": res.get("triangles"),
        "volume_mm3": res.get("volume_mm3"), "issues_found": res.get("issues_found"),
        "issues_fixed": res.get("issues_fixed"), "issues_remaining": res.get("issues_remaining"),
        "deep": deep, "out_bytes": deep_out.stat().st_size if deep_out.is_file() else 0,
        "stdout_last": r["stdout"].strip().splitlines()[-1] if r["stdout"].strip() else "",
    }
    chk("owlbear_deep_exit_0", r["exit"] == 0 and not r["timeout"], {"exit": r["exit"], "wall_s": r["elapsed_s"]})
    chk("owlbear_deep_status_repaired", res.get("status") == "repaired", {"status": res.get("status")})
    chk("owlbear_deep_watertight_true", res.get("watertight") is True, {"watertight": res.get("watertight")})
    chk("owlbear_deep_issues_remaining_0", res.get("issues_remaining") == 0, {"issues_remaining": res.get("issues_remaining")})
    deep_fields_ok = (isinstance(deep, dict)
                      and isinstance(deep.get("rounds"), int) and not isinstance(deep.get("rounds"), bool)
                      and 1 <= deep.get("rounds", 0) <= 5
                      and isinstance(deep.get("watertight"), bool)
                      and isinstance(deep.get("elapsed_s"), (int, float))
                      and deep.get("elapsed_s", -1) >= 0
                      and deep.get("watertight") is True)
    chk("owlbear_deep_fields_present_and_typed", deep_fields_ok, deep)
    chk("owlbear_deep_wall_within_600s", r["elapsed_s"] <= 600.0, {"wall_s": r["elapsed_s"], "limit_s": 600})
    chk("owlbear_deep_output_written", deep_out.is_file() and deep_out.stat().st_size > 0,
        {"out": str(deep_out), "bytes": metrics["deep_repair"]["out_bytes"]})

    # 4. Clean base --deep: fast no-op with deep present and no issues.
    base_json = scratch / "base_deep.json"
    base_out = scratch / "base_deep_out.stl"
    rb = run([str(fettle), "repair", str(base), "--deep", "-o", str(base_out), "--json", str(base_json)],
             120.0, scratch / "base_deep.log")
    brep = load_json(base_json) or {}
    bres = brep.get("result") or {}
    bdeep = brep.get("deep")
    metrics["base_clean_deep"] = {
        "exit": rb["exit"], "wall_s": rb["elapsed_s"], "status": bres.get("status"),
        "watertight": bres.get("watertight"), "issues_found": bres.get("issues_found"),
        "issues_remaining": bres.get("issues_remaining"), "volume_mm3": bres.get("volume_mm3"),
        "deep": bdeep, "stdout_last": rb["stdout"].strip().splitlines()[-1] if rb["stdout"].strip() else "",
    }
    chk("clean_deep_exit_0", rb["exit"] == 0 and not rb["timeout"], {"exit": rb["exit"], "wall_s": rb["elapsed_s"]})
    chk("clean_deep_fast_noop", rb["elapsed_s"] <= 30.0 and bres.get("issues_remaining") == 0
        and bres.get("issues_found") == 0 and bres.get("watertight") is True,
        {"wall_s": rb["elapsed_s"], "status": bres.get("status"), "issues_found": bres.get("issues_found"),
         "issues_remaining": bres.get("issues_remaining"), "watertight": bres.get("watertight")})
    chk("clean_deep_key_present", isinstance(bdeep, dict) and bdeep.get("watertight") is True
        and isinstance(bdeep.get("rounds"), int) and isinstance(bdeep.get("elapsed_s"), (int, float)),
        bdeep)

    # 5. Combine merge owlbear + base (auto deep repair on owlbear; exact boolean).
    merge_json = scratch / "owlbear_base_merge.json"
    merged = scratch / "owlbear_base_merged.stl"
    if merged.exists():
        merged.unlink()
    rc = run([str(fettle), "combine", str(owlbear), str(base), "--op", "merge", "-o", str(merged),
              "--json", str(merge_json)], 660.0, scratch / "owlbear_base_merge.log")
    mrep = load_json(merge_json) or {}
    mres = mrep.get("result") or {}
    notes = mrep.get("notes") or []
    note_msgs = [n.get("message") if isinstance(n, dict) else str(n) for n in notes]
    expected_note = "Deep repair was used for Owlbear_01_32mm.stl."
    part_volumes = []
    for v in (metrics["deep_repair"].get("volume_mm3"), metrics["base_clean_deep"].get("volume_mm3")):
        if isinstance(v, (int, float)):
            part_volumes.append(float(v))
    expected_vol = sum(part_volumes) if len(part_volumes) == 2 else None
    mvol = mres.get("volume_mm3") if isinstance(mres.get("volume_mm3"), (int, float)) else None
    rel_diff = abs(mvol - expected_vol) / expected_vol if (mvol is not None and expected_vol) else None
    metrics["merge"] = {
        "exit": rc["exit"], "wall_s": rc["elapsed_s"], "status": mres.get("status"),
        "watertight": mres.get("watertight"), "triangles": mres.get("triangles"),
        "volume_mm3": mres.get("volume_mm3"), "expected_parts_sum_mm3": expected_vol,
        "volume_rel_diff": rel_diff, "issues_remaining": mres.get("issues_remaining"),
        "notes": note_msgs, "merged_bytes": merged.stat().st_size if merged.is_file() else 0,
        "stdout_has_note": expected_note in rc["stdout"],
        "voxel_fallback_sentence_present": "Exact boolean failed — used voxel fallback" in (rc["stdout"] + json.dumps(note_msgs)),
        "stdout_tail": rc["stdout"].strip()[-600:],
    }
    chk("merge_exit_0", rc["exit"] == 0 and not rc["timeout"], {"exit": rc["exit"], "wall_s": rc["elapsed_s"]})
    chk("merge_status_combined", mres.get("status") == "combined", {"status": mres.get("status")})
    chk("merge_watertight_true", mres.get("watertight") is True, {"watertight": mres.get("watertight")})
    chk("merge_issues_remaining_0", mres.get("issues_remaining") == 0, {"issues_remaining": mres.get("issues_remaining")})
    chk("merge_volume_within_2pct_of_parts_sum",
        rel_diff is not None and rel_diff <= 0.02,
        {"volume_mm3": mvol, "parts_sum_mm3": expected_vol, "relative_diff": rel_diff, "limit": 0.02})
    chk("merge_note_in_report_notes", expected_note in note_msgs, {"expected": expected_note, "notes": note_msgs})
    chk("merge_note_on_stdout", expected_note in rc["stdout"], {"expected": expected_note})
    chk("merge_no_voxel_fallback_sentence", not metrics["merge"]["voxel_fallback_sentence_present"],
        {"sentence_present": metrics["merge"]["voxel_fallback_sentence_present"]})
    chk("merge_output_written", merged.is_file() and merged.stat().st_size > 0,
        {"out": str(merged), "bytes": metrics["merge"]["merged_bytes"]})

    # 6. Negative: non-converging long-edge sliver fixture must stay honest (exit 1).
    sliver = scratch / "long_sliver.stl"
    ntris = write_long_sliver_stl(sliver)
    neg_json = scratch / "long_sliver_report.json"
    neg_out = scratch / "long_sliver_out.stl"
    if neg_out.exists():
        neg_out.unlink()
    rn = run([str(fettle), "repair", str(sliver), "--deep", "--max-rounds", "2", "--max-time", "10",
              "-o", str(neg_out), "--json", str(neg_json)], 60.0, scratch / "long_sliver.log")
    nrep = load_json(neg_json) or {}
    nres = nrep.get("result") or {}
    ndeep = nrep.get("deep")
    metrics["nonconverging"] = {
        "exit": rn["exit"], "wall_s": rn["elapsed_s"], "fixture": str(sliver), "tris_in": ntris,
        "status": nres.get("status"), "watertight": nres.get("watertight"),
        "issues_remaining": nres.get("issues_remaining"), "deep": ndeep,
        "stdout_has_already_clean": "Already clean" in rn["stdout"],
        "panic": "panicked" in (rn["stdout"] + rn["stderr"]).lower(),
        "stdout_tail": rn["stdout"].strip()[-400:],
    }
    chk("nonconverging_exit_1_honest",
        rn["exit"] == 1 and not rn["timeout"] and nres.get("status") in ("could_not_repair", "partially_repaired")
        and nres.get("status") != "repaired",
        {"exit": rn["exit"], "status": nres.get("status"), "wall_s": rn["elapsed_s"]})
    chk("nonconverging_not_watertight_and_remaining_positive",
        nres.get("watertight") is False and isinstance(nres.get("issues_remaining"), int)
        and nres.get("issues_remaining", 0) > 0,
        {"watertight": nres.get("watertight"), "issues_remaining": nres.get("issues_remaining")})
    chk("nonconverging_deep_fields_honest",
        isinstance(ndeep, dict) and ndeep.get("watertight") is False
        and isinstance(ndeep.get("rounds"), int) and 1 <= ndeep.get("rounds") <= 2,
        ndeep)
    chk("nonconverging_never_claims_already_clean_or_panics",
        not metrics["nonconverging"]["stdout_has_already_clean"] and not metrics["nonconverging"]["panic"],
        {"already_clean": metrics["nonconverging"]["stdout_has_already_clean"],
         "panic": metrics["nonconverging"]["panic"]})

    summary = {"passed": sum(1 for c in checks if c["ok"]), "total": len(checks),
               "all_ok": all(c["ok"] for c in checks)}
    verdict = {
        "schema": "fettle.phase3_2.cli_gate/1",
        "generated_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "head": subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=REPO, capture_output=True, text=True).stdout.strip(),
        "scratch_dir": str(scratch),
        "inputs": inputs,
        "checks": checks,
        "metrics": metrics,
        "summary": summary,
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(verdict, indent=2) + "\n")
    print(f"CLI GATE: {'PASS' if summary['all_ok'] else 'FAIL'} — {summary['passed']}/{summary['total']} checks; wrote {args.out}")
    return 0 if summary["all_ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
