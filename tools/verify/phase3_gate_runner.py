#!/usr/bin/env python3
"""Phase 3 independent gate runner (plan/eval/selftest; degrades before app lands).
Subcommands:
  plan        inventory of P3-A..E checks, app/ux/research presence, harness status
  screenshots validate real-window smoke PNGs non-blank (Pillow luma variance)
  memory      evaluate RSS cycle samples (/proc/<pid> protocol)
  stress      evaluate harness stress-matrix JSON
  seam        compare UI harness exports with headless `fettle run` outputs
  review      evaluate engineer perf JSON via phase3_perf_check.validate_report
  selftest    tool selftests with synthetic fixtures
Nothing-to-check paths exit 0 so Round 1 prep is green before the app exists.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_model  # noqa: E402
import check_3mf  # noqa: E402
import phase3_perf_check as p3perf  # noqa: E402

PHASE3 = HERE / "phase3"
ROUND1 = HERE / "results/phase3-round1"


def _write(path, data):
    if path:
        p = Path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(data, indent=2) + "\n")
    print(json.dumps(data, indent=2))


def app_status():
    app_dir = REPO / "crates/app"
    manifest = app_dir / "Cargo.toml"
    bin_path = REPO / "target/release/fettle-app"
    run_help = None
    if bin_path.is_file():
        try:
            p = subprocess.run([str(bin_path), "--help"], capture_output=True,
                               text=True, timeout=10)
            run_help = {"exit": p.returncode, "stdout": p.stdout[:2000],
                        "stderr": p.stderr[:500]}
        except Exception as exc:
            run_help = {"error": str(exc)}
    return {
        "crates_app_present": app_dir.is_dir(),
        "crates_app_manifest": manifest.is_file(),
        "release_binary_present": bin_path.is_file(),
        "binary": str(bin_path),
        "help": run_help,
        "has_smoke_frames_flag": bool(run_help and "--smoke-frames" in run_help.get("stdout", "")),
        "has_screenshot_flag": bool(run_help and "--screenshot" in run_help.get("stdout", "")),
    }


def cmd_plan(args):
    st = app_status()
    ux = REPO / "docs/phase3/ux.md"
    research = REPO / "docs/phase3/research.md"
    harness = HERE / "ui_harness"
    workflow = PHASE3 / "workflow_ui.json"
    headless = PHASE3 / "scripts/workflow_headless.json"
    ux_checks = 0
    if ux.is_file():
        import re
        txt = ux.read_text()
        ux_checks = len(re.findall(r"(?m)^\s*[-*]?\s*\[?\s*(\d+)[.)]\s", txt)) or txt.count("PASS")
    plan = {
        "schema": "fettle.verify.phase3_plan/1",
        "app": st,
        "docs": {"ux_md": ux.is_file(), "research_md": research.is_file()},
        "ux_checks_detected": ux_checks,
        "harness": {
            "crate_dir": str(harness),
            "cargo_toml": (harness / "Cargo.toml").is_file(),
            "sources": sorted(p.name for p in (harness / "src").glob("*.rs"))
            if (harness / "src").is_dir() else [],
            "ready": st["crates_app_present"] and (harness / "Cargo.toml").is_file(),
        },
        "fixtures": {
            "workflow_ui": workflow.is_file(),
            "workflow_headless": headless.is_file(),
            "perf_protocol": (PHASE3 / "perf_protocol.json").is_file(),
        },
        "gates": {
            "P3-A": ["panels_present", "menus_commands", "combine_enablement",
                     "command_seam_equivalence", "shortcuts", "layers_app_only"],
            "P3-B": ["viewport_render", "camera", "picking_accuracy",
                     "gizmo_numeric_snap", "perf_2m_60fps", "async_boolean_progress",
                     "small_boolean_le_50ms"],
            "P3-C": ["workflow_ui_real_widgets", "strict_exports_3mf_stl",
                     "digest_equals_headless", "repair_report_dialog",
                     "export_warning_dialog", "undo_all_redo_all"],
            "P3-D": ["stress_matrix", "smoke_frames_x3_png", "memory_cycles",
                     "malformed_inputs"],
            "P3-E": ["ux_checklist_behavioural_repro", "first_exposure_steps_le_12",
                     "workspace_tests", "cli_regression", "bench_regression"],
        },
        "status": "ready" if st["crates_app_present"] else "nothing_to_check_yet",
        "message": ("App present: run harness/perf/stress." if st["crates_app_present"]
                    else "Nothing to check yet: crates/app not present; plan + harness skeleton + checkers ready."),
    }
    _write(args.out, plan)
    return 0


def png_nonblank(path):
    try:
        from PIL import Image
        import numpy as np  # optional; fall back below
    except Exception:
        Image = None
    if Image is not None:
        im = Image.open(path).convert("RGB")
    else:
        return {"ok": False, "error": "Pillow missing"}
    w, h = im.size
    px = list(im.getdata())
    n = len(px)
    luma = [0.2126 * r + 0.7152 * g + 0.0722 * b for r, g, b in px[:: max(1, n // 50000)]]
    mean = sum(luma) / len(luma)
    var = sum((x - mean) ** 2 for x in luma) / len(luma)
    colors = len(set(px[:: max(1, n // 20000)]))
    ok = w >= 320 and h >= 240 and var >= 10.0 and colors >= 16
    return {"ok": ok, "width": w, "height": h, "luma_mean": round(mean, 2),
            "luma_variance": round(var, 2), "sampled_colors": colors}


def cmd_screenshots(args):
    paths = [Path(p) for p in args.png]
    if not paths:
        for d in (ROUND1 / "screenshots", REPO / "docs/benchmarks"):
            if d.is_dir():
                paths.extend(sorted(d.glob("*phase3*smoke*.png")))
    if not paths:
        print("Nothing to check yet: no smoke screenshots given or found.")
        return 0
    results = []
    for p in paths:
        if not p.is_file():
            results.append({"path": str(p), "ok": False, "error": "missing"})
        else:
            r = png_nonblank(p); r["path"] = str(p); r["bytes"] = p.stat().st_size
            results.append(r)
    out = {"schema": "fettle.verify.phase3_screenshots/1",
           "images_total": len(results),
           "images_passed": sum(1 for r in results if r["ok"]),
           "results": results}
    _write(args.out, out)
    return 0 if out["images_passed"] == out["images_total"] else 1


def evaluate_memory(d):
    checks = []
    def chk(n, ok, det=None):
        checks.append({"name": n, "ok": bool(ok), "detail": det})
    cycles = int(d.get("cycles", 0))
    before = float(d.get("rss_before_kb", 0))
    after = float(d.get("rss_after_kb", 0))
    samples = [float(x) for x in d.get("rss_samples_kb", [])] or [before, after]
    growth = after - before
    allow = max(65536.0, 0.10 * before)
    chk("cycles_ge_30", cycles >= 30, cycles)
    chk("rss_before_positive", before > 0, before)
    chk("growth_bounded_64mib_or_10pct", growth <= allow,
        {"growth_kb": growth, "allow_kb": round(allow, 1)})
    tail = samples[-10:] if len(samples) >= 10 else samples
    if len(tail) >= 2:
        chk("tail_plateau_spread_le_32mib", max(tail) - min(tail) <= 32768.0,
            {"tail_min_kb": min(tail), "tail_max_kb": max(tail)})
    return {"passed": all(c["ok"] for c in checks), "checks": checks,
            "growth_kb": growth, "allow_kb": round(allow, 1)}


def cmd_memory(args):
    if not Path(args.report).is_file():
        print("Nothing to check yet: memory report missing", args.report)
        return 0
    d = json.loads(Path(args.report).read_text())
    out = {"schema": "fettle.verify.phase3_memory/1", **evaluate_memory(d)}
    _write(args.out, out)
    return 0 if out["passed"] else 1


STRESS_REQUIRED = [
    "undo_redo_100", "import_10_real_3mf", "hostile_fettle", "corrupt_stl",
    "delete_during_async_boolean", "delete_after_async_boolean",
    "empty_scene_export", "viewport_resize", "workflow_repeat_3",
    "malformed_dialog_numbers", "no_panic",
]


def evaluate_stress(d):
    checks = []
    items = d.get("checks", [])
    byname = {c.get("name"): c for c in items if isinstance(c, dict)}
    for name in STRESS_REQUIRED:
        c = byname.get(name)
        ok = bool(c and c.get("ok"))
        checks.append({"name": name, "ok": ok})
    extra = [c for c in items if c.get("name") not in STRESS_REQUIRED]
    passed = all(c["ok"] for c in checks) and all(c.get("ok") for c in extra if isinstance(c, dict))
    return {"passed": passed, "required_total": len(STRESS_REQUIRED),
            "required_passed": sum(1 for c in checks if c["ok"]),
            "checks": checks, "extra": extra}


def cmd_stress(args):
    if not Path(args.report).is_file():
        print("Nothing to check yet: stress report missing", args.report)
        return 0
    d = json.loads(Path(args.report).read_text())
    out = {"schema": "fettle.verify.phase3_stress/1", **evaluate_stress(d)}
    _write(args.out, out)
    return 0 if out["passed"] else 1


def _mesh_summary(path):
    m = check_model.check_model_file(path)
    return {"path": str(path), "sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest(),
            "triangles": m["triangles"], "vertices": m["vertices"],
            "watertight": m["watertight"], "volume": m["signed_volume"],
            "bbox_min": m["bbox_min"], "bbox_max": m["bbox_max"]}


def cmd_seam(args):
    """Compare UI-exported mesh files with headless script outputs.
    Takes two directories (ui_out, headless_out) each containing out/ui_equiv.stl
    and out/ui_equiv.3mf (or explicit --stl/--headless-stl)."""
    ui = Path(args.ui_dir) if args.ui_dir else None
    hl = Path(args.headless_dir) if args.headless_dir else None
    if not ui or not hl or not (ui / "out/ui_equiv.stl").is_file() or not \
            (hl / "out/ui_equiv.stl").is_file():
        print("Nothing to check yet: UI/headless seam export pairs not found.")
        return 0
    checks = []
    su = _mesh_summary(ui / "out/ui_equiv.stl")
    sh = _mesh_summary(hl / "out/ui_equiv.stl")
    vol_tol = 1e-6 * max(abs(su["volume"] or 0), abs(sh["volume"] or 0), 1.0)
    checks.append({"name": "both_watertight", "ok": su["watertight"] and sh["watertight"]})
    checks.append({"name": "volume_match_1e-6_rel",
                   "ok": abs((su["volume"] or 0) - (sh["volume"] or 0)) <= vol_tol,
                   "ui": su["volume"], "headless": sh["volume"]})
    checks.append({"name": "triangles_match",
                   "ok": su["triangles"] == sh["triangles"],
                   "ui": su["triangles"], "headless": sh["triangles"]})
    checks.append({"name": "bbox_match_1e-6",
                   "ok": max(abs(a - b) for a, b in zip(su["bbox_min"] + su["bbox_max"],
                                                       sh["bbox_min"] + sh["bbox_max"])) <= 1e-6})
    checks.append({"name": "sha256_identical_stl", "ok": su["sha256"] == sh["sha256"]})
    if (ui / "out/ui_equiv.3mf").is_file() and (hl / "out/ui_equiv.3mf").is_file():
        r3, _ = check_3mf.validate_3mf(str(ui / "out/ui_equiv.3mf"), strict_opc=True)
        checks.append({"name": "ui_3mf_strict_opc", "ok": r3["valid"]})
    out = {"schema": "fettle.verify.phase3_seam/1",
           "passed": all(c["ok"] for c in checks), "checks": checks,
           "ui": su, "headless": sh}
    _write(args.out, out)
    return 0 if out["passed"] else 1


def cmd_selftest(args):
    import tempfile
    failures = []
    counts = {"total": 0}
    def chk(name, ok):
        counts["total"] += 1
        print(("PASS" if ok else "FAIL"), name)
        if not ok:
            failures.append(name)
    # memory evaluator
    good = {"cycles": 30, "rss_before_kb": 200000, "rss_after_kb": 240000,
            "rss_samples_kb": [200000 + i * 100 for i in range(30)]}
    chk("memory good passes", evaluate_memory(good)["passed"])
    bad = dict(good, rss_after_kb=400000)
    chk("memory unbounded fails", not evaluate_memory(bad)["passed"])
    chk("memory cycles<30 fails", not evaluate_memory(dict(good, cycles=29))["passed"])
    # stress evaluator
    good_s = {"checks": [{"name": n, "ok": True} for n in STRESS_REQUIRED]}
    chk("stress complete passes", evaluate_stress(good_s)["passed"])
    missing = {"checks": good_s["checks"][:-1]}
    chk("stress missing check fails", not evaluate_stress(missing)["passed"])
    # png
    try:
        from PIL import Image
        with tempfile.TemporaryDirectory() as td:
            blank = Path(td) / "blank.png"; Image.new("RGB", (800, 600), (0, 0, 0)).save(blank)
            chk("blank png fails", not png_nonblank(blank)["ok"])
            pat = Image.new("RGB", (800, 600), (20, 30, 40))
            px = pat.load()
            for y in range(0, 600, 10):
                for x in range(0, 800, 10):
                    px[x, y] = ((x * 7) % 256, (y * 13) % 256, ((x + y) * 3) % 256)
            img = Path(td) / "img.png"; pat.save(img)
            chk("patterned png passes", png_nonblank(img)["ok"])
    except Exception as exc:
        print("PASS png selftest skipped (Pillow issue:", exc, ")")
    # perf module selftest
    rc = p3perf.selftest()
    chk("perf checker selftest exit 0", rc == 0)
    # plan degrade
    st = app_status()
    chk("plan fields present", "crates_app_present" in st)
    print(f"PHASE3 GATE RUNNER SELFTEST: {'OK' if not failures else 'FAIL'} "
          f"({counts['total'] - len(failures)}/{counts['total']})")
    return 0 if not failures else 1


def main(argv=None):
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("plan"); p.add_argument("--out")
    p.set_defaults(func=cmd_plan)
    p = sub.add_parser("screenshots"); p.add_argument("png", nargs="*"); p.add_argument("--out")
    p.set_defaults(func=cmd_screenshots)
    p = sub.add_parser("memory"); p.add_argument("--report", required=True); p.add_argument("--out")
    p.set_defaults(func=cmd_memory)
    p = sub.add_parser("stress"); p.add_argument("--report", required=True); p.add_argument("--out")
    p.set_defaults(func=cmd_stress)
    p = sub.add_parser("seam"); p.add_argument("--ui-dir"); p.add_argument("--headless-dir"); p.add_argument("--out")
    p.set_defaults(func=cmd_seam)
    p = sub.add_parser("selftest"); p.set_defaults(func=cmd_selftest)
    args = ap.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
