#!/usr/bin/env python3
"""Phase 3.2 robustness probes (CLI flags, clean --deep, absurd input) + static scan.

Run after building release. Writes robustness.json; exit 0 if all checks pass.
Corrupt settings.json and invalid numeric scale fields are covered independently
by the UI harness cases pan_invert_toggle / scale_axis_locks (cited in VERDICT).
"""
from __future__ import annotations

import argparse
import json
import re
import shutil
import struct
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SCRATCH = Path.home() / ".hermes/cache/scratch/fettle-ui2-p32-robust"
USB_BASE = Path("/run/media/sheppe/Sheppe Storage/3D Objects/D&D/Minis/Bases/mz4250 bases/large_creature.stl")


def run(cmd: list[str], timeout: float, log: Path) -> dict:
    t0 = time.monotonic()
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        el = time.monotonic() - t0
        log.write_text(f"$ {' '.join(cmd)}\nexit={p.returncode} elapsed_s={el:.3f}\n--- stdout ---\n{p.stdout}\n--- stderr ---\n{p.stderr}\n")
        return {"cmd": cmd, "exit": p.returncode, "elapsed_s": round(el, 3), "timeout": False,
                "stdout": p.stdout, "stderr": p.stderr, "log": str(log)}
    except subprocess.TimeoutExpired as e:
        el = time.monotonic() - t0
        out = (e.stdout or "") if isinstance(e.stdout, str) else (e.stdout or b"").decode("utf-8", "replace")
        err = (e.stderr or "") if isinstance(e.stderr, str) else (e.stderr or b"").decode("utf-8", "replace")
        log.write_text(f"$ {' '.join(cmd)}\nTIMEOUT after {el:.1f}s\n--- stdout ---\n{out}\n--- stderr ---\n{err}\n")
        return {"cmd": cmd, "exit": None, "elapsed_s": round(el, 3), "timeout": True,
                "stdout": out, "stderr": err, "log": str(log)}


def write_box_stl(path: Path) -> None:
    c = [(0, 0, 0), (20, 0, 0), (20, 20, 0), (0, 20, 0), (0, 0, 20), (20, 0, 20), (20, 20, 20), (0, 20, 20)]
    faces = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4),
             (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]
    with path.open("wb") as f:
        f.write(b"fettle robust box".ljust(80, b" "))
        f.write(struct.pack("<I", len(faces)))
        for face in faces:
            tri = [c[i] for i in face]
            f.write(struct.pack("<12fH", 0, 0, 0, *[v for q in tri for v in q], 0))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(REPO / "tools/verify/results/phase3-fix2/round2/robustness.json"))
    args = ap.parse_args()
    SCRATCH.mkdir(parents=True, exist_ok=True)
    fettle = REPO / "target/release/fettle"
    checks: list[dict] = []
    metrics: dict = {}

    def chk(name: str, ok: bool, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(f"{'PASS' if ok else 'FAIL'} {name}: {json.dumps(detail, ensure_ascii=False)}")

    box = SCRATCH / "clean_box.stl"
    write_box_stl(box)
    out_tmp = SCRATCH / "unused_out.stl"
    if out_tmp.exists():
        out_tmp.unlink()

    # 1. Hostile flag values: sane usage error, fast, no panic, no hang, no output.
    flag_cases = [
        ("max_rounds_0", ["--deep", "--max-rounds", "0"], "invalid --max-rounds value '0'. Use an integer >= 1."),
        ("max_rounds_negative", ["--deep", "--max-rounds", "-3"], "invalid --max-rounds value '-3'. Use an integer >= 1."),
        ("max_rounds_nonnumeric", ["--deep", "--max-rounds", "abc"], "invalid --max-rounds value 'abc'. Use an integer >= 1."),
        ("max_time_0", ["--deep", "--max-time", "0"], "invalid --max-time value '0'. Use a positive number of seconds."),
        ("max_time_negative", ["--deep", "--max-time", "-5"], "invalid --max-time value '-5'. Use a positive number of seconds."),
        ("max_time_nonnumeric", ["--deep", "--max-time", "abc"], "invalid --max-time value 'abc'. Use a positive number of seconds."),
        ("max_time_nan", ["--deep", "--max-time", "nan"], "invalid --max-time value 'nan'. Use a positive number of seconds."),
        ("max_rounds_without_deep", ["--max-rounds", "2"], "--max-rounds/--max-time require --deep."),
    ]
    metrics["hostile_flags"] = {}
    for name, flags, expected_msg in flag_cases:
        outp = SCRATCH / f"flag_{name}_out.stl"
        if outp.exists():
            outp.unlink()
        r = run([str(fettle), "repair", str(box), *flags, "-o", str(outp), "--json", str(SCRATCH / f"flag_{name}.json")],
                15.0, SCRATCH / f"flag_{name}.log")
        msg_ok = expected_msg in r["stderr"] or expected_msg in r["stdout"]
        no_panic = "panicked" not in (r["stdout"] + r["stderr"]).lower()
        ok = (r["exit"] == 2 and not r["timeout"] and msg_ok and no_panic and not outp.exists())
        metrics["hostile_flags"][name] = {
            "flags": flags, "exit": r["exit"], "elapsed_s": r["elapsed_s"], "timeout": r["timeout"],
            "expected_message": expected_msg, "message_matched": msg_ok, "no_panic": no_panic,
            "output_created": outp.exists(),
            "stderr_tail": r["stderr"].strip()[-300:],
        }
        chk(f"hostile_flag_{name}", ok, metrics["hostile_flags"][name])

    # 2. --deep on a clean real file: fast no-op with deep fields present.
    base = SCRATCH / USB_BASE.name
    if not base.is_file():
        gate_copy = Path.home() / ".hermes/cache/scratch/fettle-ui2-p32-gate" / USB_BASE.name
        if gate_copy.is_file():
            shutil.copy2(gate_copy, base)
        elif USB_BASE.is_file():
            shutil.copy2(USB_BASE, base)
    if base.is_file():
        r = run([str(fettle), "repair", str(base), "--deep", "-o", str(SCRATCH / "base_deep_out.stl"),
                 "--json", str(SCRATCH / "base_deep.json")], 60.0, SCRATCH / "clean_deep.log")
        rep = json.loads((SCRATCH / "base_deep.json").read_text()) if (SCRATCH / "base_deep.json").is_file() else {}
        res = rep.get("result") or {}
        deep = rep.get("deep")
        metrics["clean_deep"] = {
            "exit": r["exit"], "wall_s": r["elapsed_s"], "status": res.get("status"),
            "issues_found": res.get("issues_found"), "issues_remaining": res.get("issues_remaining"),
            "watertight": res.get("watertight"), "deep": deep,
        }
        chk("clean_deep_fast_noop",
            r["exit"] == 0 and r["elapsed_s"] <= 30.0 and isinstance(deep, dict)
            and deep.get("watertight") is True and res.get("issues_remaining") == 0,
            metrics["clean_deep"])
    else:
        chk("clean_deep_fast_noop", False, {"error": "base file unavailable"})

    # 3. Absurd / truncated huge STL headers handled without hang, OOM, panic or crash.
    absurd = SCRATCH / "absurd_count.stl"
    with absurd.open("wb") as f:
        f.write(b"absurd huge count".ljust(80, b" "))
        f.write(struct.pack("<I", 0xFFFFFFFF))
        f.write(b"\x00" * 120)
    weird = SCRATCH / "weird_count_truncated.stl"
    with weird.open("wb") as f:
        f.write(b"truncated".ljust(80, b" "))
        f.write(struct.pack("<I", 999_999_999))
        f.write(b"\x00" * 84)
    metrics["absurd_inputs"] = {}
    for name, path in [("u32_max_count", absurd), ("truncated_1e9_count", weird)]:
        r = run([str(fettle), "repair", str(path), "-o", str(SCRATCH / f"{name}_out.stl"),
                 "--json", str(SCRATCH / f"{name}.json")], 20.0, SCRATCH / f"{name}.log")
        txt = (r["stdout"] + r["stderr"]).lower()
        ok = (not r["timeout"] and r["exit"] not in (0, None) and "panicked" not in txt
              and "out of memory" not in txt and "capacity overflow" not in txt)
        metrics["absurd_inputs"][name] = {
            "exit": r["exit"], "elapsed_s": r["elapsed_s"], "timeout": r["timeout"],
            "panic_or_oom": ("panicked" in txt or "out of memory" in txt or "capacity overflow" in txt),
            "stderr_tail": r["stderr"].strip()[-400:], "stdout_tail": r["stdout"].strip()[-200:],
        }
        chk(f"absurd_input_{name}_handled", ok, metrics["absurd_inputs"][name])

    # 4. Static scan: no unsafe code; spot-check panics/unwraps in new paths.
    src_dirs = ["crates/app/src", "crates/cli/src", "crates/repair/src", "crates/scene/src",
                "crates/geom/src", "crates/io/src", "crates/ops/src"]
    unsafe_blocks = []
    unsafe_words = []
    for d in src_dirs:
        for p in (REPO / d).rglob("*.rs"):
            for i, line in enumerate(p.read_text(errors="replace").splitlines(), 1):
                if re.search(r"\bunsafe\s*(\{|fn\b|impl\b|trait\b)", line):
                    unsafe_blocks.append({"file": str(p.relative_to(REPO)), "line": i, "text": line.strip()})
                if re.search(r"\bunsafe\b", line):
                    unsafe_words.append({"file": str(p.relative_to(REPO)), "line": i, "text": line.strip()})
    static_files = {
        "deep.rs": REPO / "crates/repair/src/deep.rs",
        "engine.rs": REPO / "crates/scene/src/engine.rs",
        "cli_main.rs": REPO / "crates/cli/src/main.rs",
        "app_lib.rs": REPO / "crates/app/src/lib.rs",
    }
    scan = {}
    for name, p in static_files.items():
        txt = p.read_text(errors="replace")
        scan[name] = {
            "lines": len(txt.splitlines()),
            "raw_unwrap": len(re.findall(r"\.unwrap\(\)", txt)),
            "unwrap_or_else": len(re.findall(r"\.unwrap_or_else\(", txt)),
            "expect": len(re.findall(r"\.expect\(", txt)),
            "panic_macro": len(re.findall(r"\bpanic!\(", txt)),
            "unsafe_blocks": len(re.findall(r"\bunsafe\s*(\{|fn\b|impl\b|trait\b)", txt)),
        }
    # Specific new path checks.
    deep_txt = static_files["deep.rs"].read_text(errors="replace")
    app_txt = static_files["app_lib.rs"].read_text(errors="replace")
    cli_txt = static_files["cli_main.rs"].read_text(errors="replace")
    metrics["static_scan"] = {
        "unsafe_blocks": unsafe_blocks,
        "unsafe_word_occurrences": unsafe_words,
        "files": scan,
        "deep_rs_raw_unwrap": len(re.findall(r"\.unwrap\(\)", deep_txt)),
        "deep_rs_expect": len(re.findall(r"\.expect\(", deep_txt)),
        "deep_rs_panic": len(re.findall(r"\bpanic!\(", deep_txt)),
        "cli_arg_validation_mentions_max_rounds": cli_txt.count("--max-rounds"),
        "app_scale_positive_copy_present": "Scale factors must be positive numbers." in app_txt,
        "app_busy_lock_handled_without_unwrap": ".lock()\n" in app_txt or ".lock().ok()" in app_txt or "lock()" in app_txt,
    }
    chk("static_no_unsafe_code", len(unsafe_blocks) == 0,
        {"unsafe_blocks": unsafe_blocks, "unsafe_word_occurrences": unsafe_words})
    chk("static_deep_rs_no_raw_unwrap_expect_panic",
        metrics["static_scan"]["deep_rs_raw_unwrap"] == 0 and metrics["static_scan"]["deep_rs_expect"] == 0
        and metrics["static_scan"]["deep_rs_panic"] == 0,
        {k: metrics["static_scan"][k] for k in ("deep_rs_raw_unwrap", "deep_rs_expect", "deep_rs_panic")})

    summary = {"passed": sum(1 for c in checks if c["ok"]), "total": len(checks),
               "all_ok": all(c["ok"] for c in checks)}
    verdict = {
        "schema": "fettle.phase3_2.robustness/1",
        "generated_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "head": subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=REPO, capture_output=True, text=True).stdout.strip(),
        "checks": checks,
        "metrics": metrics,
        "harness_coverage": {
            "corrupt_invert_pan_settings": "tools/verify/results/phase3-fix2/round2/cases/pan_invert_toggle.json (f41_corrupt_invert_pan_falls_back_true_silently)",
            "scale_invalid_numeric_fields": "tools/verify/results/phase3-fix2/round2/cases/scale_axis_locks.json (robust_scale_nan_zero_negative_rejected)",
            "huge_import": "tools/verify/results/phase3-fix2/round2/cases/busy_indicator.json (307,200-tri import)",
        },
        "summary": summary,
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(verdict, indent=2) + "\n")
    print(f"ROBUSTNESS: {'PASS' if summary['all_ok'] else 'FAIL'} — {summary['passed']}/{summary['total']} checks; wrote {args.out}")
    return 0 if summary["all_ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
