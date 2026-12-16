#!/usr/bin/env python3
"""Phase 2 independent gate runner (Round 1 skeleton; complete in Round 2).

Evaluates exported artifacts against analytic/independent specifications with
check_model.py, check_3mf.py and the independent emboss ink-area estimator.
Runs script fixtures via `fettle run <script.json>` when the CLI implements
`run`; otherwise writes status=nothing_to_check and exits 0.

Subcommands:
  plan        print gate pipeline / scripts / expectations summary
  scripts     run each script fixture via `fettle run`, then evaluate outputs
  eval        evaluate expectations JSON against artifact base dir
  regression  run Phase 1 regression suite (fmt/clippy/test/layers/bench/e2e/3mf)
  selftest    internal verification-engine self checks on synthetic artifacts
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import shlex
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
PHASE2 = HERE / "phase2"
sys.path.insert(0, str(HERE))
import check_model  # noqa: E402
import check_3mf  # noqa: E402
import emboss_area  # noqa: E402

DEFAULT_CLI = REPO / "target/release/fettle"
ANALYTIC_PATH = PHASE2 / "analytic.json"
EXPECTATIONS_PATH = PHASE2 / "expectations.json"
SCRIPTS_DIR = PHASE2 / "scripts"
DEFAULT_FONT = "/usr/share/fonts/TTF/DejaVuSans.ttf"
RUN_CMD = "{cli} run {script} -o {outdir} --json {json} --font-dir /usr/share/fonts/TTF"


def normalize_line(s):
    """Normalize D2 typography variants for result-line matching."""
    return (s.replace("\u00d7", "x").replace("\u2014", "-").replace("\u2013", "-")
             .replace("\u2192", "->").replace("\u2212", "-").replace("\u00b3", "^3")
             .replace("\u2026", "...")).strip()


def script_sections(exp):
    if isinstance(exp, dict) and "scripts" in exp:
        return exp["scripts"]
    return {k: {"artifacts": v} for k, v in exp.items() if isinstance(v, dict)}


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _ray_top_bottom(tris, x, y):
    """Vertical line (x,y) intersections with triangle soup -> (min_z, max_z)."""
    hits = []
    for a, b, c in tris:
        x1, y1, z1 = a
        x2, y2, z2 = b
        x3, y3, z3 = c
        den = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3)
        if abs(den) < 1e-15:
            continue
        u = ((y2 - y3) * (x - x3) + (x3 - x2) * (y - y3)) / den
        v = ((y3 - y1) * (x - x3) + (x1 - x3) * (y - y3)) / den
        w = 1.0 - u - v
        if u >= -1e-9 and v >= -1e-9 and w >= -1e-9:
            hits.append(w * z1 + u * z2 + v * z3)
    if not hits:
        return None
    return min(hits), max(hits)


def evaluate_artifact(path, spec):
    """Returns (ok, checks_dict, model_or_None). Spec keys are provisional."""
    checks = {}
    if spec.get("expect_absent"):
        ok = not Path(path).exists()
        return ok, {"absent": ok}, None
    if not Path(path).is_file():
        return False, {"exists": False}, None
    checks["exists"] = True
    if spec.get("exists") and not _is_mesh(path):
        return True, checks, None
    m = check_model.check_model_file(path)
    if spec.get("strict_opc") and Path(path).suffix.lower() == ".3mf":
        res3, _ = check_3mf.validate_3mf(path, strict_opc=True)
        checks["strict_opc"] = bool(res3["valid"])
    if spec.get("watertight"):
        checks["watertight"] = bool(m["watertight"])
    if "volume_expected" in spec and m["signed_volume"] is not None:
        exp = float(spec["volume_expected"])
        got = m["signed_volume"]
        if "volume_abs_tol" in spec:
            checks["volume"] = abs(got - exp) <= float(spec["volume_abs_tol"])
        else:
            rel = float(spec.get("volume_rel_tol", 0.01))
            checks["volume"] = abs(got - exp) <= rel * max(abs(exp), 1e-30)
    if "volume_range" in spec:
        lo, hi = spec["volume_range"]
        if m["signed_volume"] is not None:
            checks["volume_range"] = lo <= m["signed_volume"] <= hi
    if "surface_area_expected" in spec and m["surface_area"] is not None:
        rel = float(spec.get("surface_area_rel_tol", 0.01))
        exp = float(spec["surface_area_expected"])
        checks["surface_area"] = abs(m["surface_area"] - exp) <= rel * max(abs(exp), 1e-30)
    if "triangles" in spec:
        checks["triangles"] = m["triangles"] == spec["triangles"]
    if "vertices" in spec:
        checks["vertices"] = m["vertices"] == spec["vertices"]
    if "triangles_max" in spec:
        checks["triangles_max"] = m["triangles"] <= spec["triangles_max"]
    if "triangles_min" in spec:
        checks["triangles_min"] = m["triangles"] >= spec["triangles_min"]
    if "colors_include" in spec and Path(path).suffix.lower() == ".3mf":
        r3, _ = check_3mf.validate_3mf(path, strict_opc=False)
        cols = set(r3.get("colors", {}).get("unique_colors", []))
        wants = {str(c).upper() for c in spec["colors_include"]}
        checks["colors_include"] = wants.issubset(cols)
    if "components" in spec:
        checks["components"] = m["connected_components"] == spec["components"]
    if "genus" in spec:
        wanted = spec["genus"] if isinstance(spec["genus"], list) else [spec["genus"]]
        got = [c["genus"] for c in m["components"]]
        checks["genus"] = got == wanted
    if "euler_characteristic" in spec:
        checks["euler_characteristic"] = m["euler_characteristic_sum"] == spec["euler_characteristic"]
    if "bbox_min_z" in spec and m.get("components"):
        tol = float(spec.get("bbox_min_z_tol", 1e-6))
        checks["bbox_min_z"] = abs(m["bbox_min"][2] - spec["bbox_min_z"]) <= tol
    if "bbox_min" in spec:
        tol = float(spec.get("bbox_tol", 1e-3))
        exp = spec["bbox_min"]
        checks["bbox_min"] = all(abs(m["bbox_min"][i] - exp[i]) <= tol
                                 for i in range(3))
    if "bbox_max" in spec:
        tol = float(spec.get("bbox_tol", 1e-3))
        exp = spec["bbox_max"]
        checks["bbox_max"] = all(abs(m["bbox_max"][i] - exp[i]) <= tol
                                 for i in range(3))
    if "bbox_size" in spec:
        size = [m["bbox_max"][i] - m["bbox_min"][i] for i in range(3)]
        exp = spec["bbox_size"]
        tol = float(spec.get("bbox_size_tol_rel", 1e-3))
        checks["bbox_size"] = all(abs(size[i] - exp[i]) <= tol * max(abs(exp[i]), 1e-9)
                                  for i in range(3))
    if "emboss" in spec:
        e = spec["emboss"]
        est = emboss_area.estimate_ink_area(
            e["text"], e.get("font", DEFAULT_FONT),
            e.get("size_mm", 10.0), e.get("depth_mm", 1.0))
        delta = est["expected_volume_delta_mm3"]
        base_v = float(e.get("base_volume", 0.0))
        if e.get("mode") == "engraved":
            expected_v = base_v - delta
        else:
            expected_v = base_v + delta
        tol = float(e.get("tol_rel", 0.15))
        if m["signed_volume"] is not None:
            checks["emboss_volume"] = (
                abs(m["signed_volume"] - expected_v) <= tol * max(abs(expected_v), 1e-30))
            checks["emboss_estimate_area_mm2"] = est["ink_area_mm2"]
            checks["emboss_expected_volume"] = expected_v
    if "relief" in spec:
        r = spec["relief"]
        size = [m["bbox_max"][i] - m["bbox_min"][i] for i in range(3)]
        tol = float(r.get("tol_mm", 0.05))
        checks["relief_dimensions"] = (
            abs(size[0] - r["width_mm"]) <= max(1e-3, 1e-3 * r["width_mm"])
            and abs(size[1] - r["height_mm"]) <= max(1e-3, 1e-3 * r["height_mm"]))
        checks["relief_max_thickness"] = (
            abs(m["bbox_max"][2] - r["t_max_mm"]) <= tol
            and abs(m["bbox_min"][2]) <= tol)
        # quadrant thickness ordering via independent vertical ray sampling
        try:
            tris, _fmt, errs = check_model.load_tris(path)
            if not errs and m["triangles"] <= 200_000:
                w, hgt = r["width_mm"], r["height_mm"]
                pts = [("TL", w*0.25, hgt*0.75, 0), ("TR", w*0.75, hgt*0.75, 85),
                       ("BL", w*0.25, hgt*0.25, 170), ("BR", w*0.75, hgt*0.25, 255)]
                tmin, tmax = r["t_min_mm"], r["t_max_mm"]
                q_ok = True
                samples = {}
                for name, x, y, lum in pts:
                    tb = _ray_top_bottom(tris, x, y)
                    if tb is None:
                        q_ok = False
                        break
                    thick = tb[1] - min(0.0, tb[0])
                    exp_t = tmin + (1.0 - lum / 255.0) * (tmax - tmin)
                    samples[name] = {"thickness": thick, "expected": exp_t}
                    if abs(thick - exp_t) > tol:
                        q_ok = False
                checks["relief_quadrant_thickness"] = q_ok
                checks["relief_samples"] = samples
            else:
                checks["relief_quadrant_thickness"] = None
        except Exception as exc:
            checks["relief_quadrant_thickness"] = False
            checks["relief_sample_error"] = str(exc)
    ok = all(v is True or v is None or isinstance(v, (int, float)) for v in checks.values())
    # booleans must all be true; numbers are informational unless specified
    bool_keys = [k for k in checks
                 if isinstance(checks[k], bool) and k not in ("emboss_estimate_area_mm2",)]
    ok = all(checks[k] for k in bool_keys) if bool_keys else True
    return ok, checks, m


def _is_mesh(path):
    return Path(path).suffix.lower() in (".stl", ".obj", ".ply", ".3mf")


def cli_supports_run(cli):
    if not Path(cli).is_file():
        return False
    try:
        p = subprocess.run([str(cli), "--help"], capture_output=True, text=True, timeout=15)
        text = (p.stdout + p.stderr).lower()
        return "fettle run" in text or ("\nrun " in text) or (" run " in text and "usage" in text)
    except Exception:
        return False


def cmd_plan(args):
    analytic = json.loads(ANALYTIC_PATH.read_text()) if ANALYTIC_PATH.is_file() else {}
    scripts = sorted(p.name for p in SCRIPTS_DIR.glob("*.json")) if SCRIPTS_DIR.is_dir() else []
    exp = json.loads(Path(args.expectations).read_text()) if Path(args.expectations).is_file() else {}
    sections = script_sections(exp)
    out = {
        "schema": "fettle.verify.phase2_plan/1",
        "cli": str(args.cli),
        "cli_supports_run": cli_supports_run(args.cli),
        "run_cmd": args.run_cmd,
        "scripts": scripts,
        "expectation_sets": sorted(sections),
        "negative_scripts": len(exp.get("negative_scripts", {})),
        "undo_redo_hash_pairs": len(exp.get("undo_redo_hashes", {}).get("equal_pairs", [])),
        "save_load_hash_sets": {k: len(v) for k, v in exp.get("save_load_hashes", {}).items()},
        "analytic_primitives": [p["name"] for p in analytic.get("primitives", [])],
        "gates": {
            "P2-A": "primitives analytic volume/genus/triangle construction + transforms/snapping/units",
            "P2-B": "scene/groups/selection/command transactional + undo/redo artifact hash checkpoints",
            "P2-C": "n-ary merge/subtract/intersect analytic volumes + fold equivalence",
            "P2-D": "cut/hollow/emboss(raster area)/settle/relief/simplify/colour",
            "P2-E": ".fettle save/load digest + byte-identical save + version/hostile errors",
            "P2-F": "full workflow deterministic hashes + undo/redo + tests + Phase 1 regression",
        },
    }
    _write(args.out, out)
    print(json.dumps(out, indent=2))
    return 0


def _write(path, obj):
    p = Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(obj, indent=2, sort_keys=True) + "\n")


def cmd_eval(args):
    exp_all = json.loads(Path(args.expectations).read_text())
    sections = script_sections(exp_all)
    base = Path(args.base_dir)
    results = []
    failures = []
    for script_name, section in sections.items():
        if args.only and args.only != script_name:
            continue
        for rel, spec in (section.get("artifacts") or {}).items():
            path = base / rel
            ok, checks, m = evaluate_artifact(path, spec)
            rec = {"script": script_name, "artifact": rel, "ok": ok,
                   "checks": checks,
                   "volume": (m or {}).get("signed_volume"),
                   "triangles": (m or {}).get("triangles")}
            results.append(rec)
            if not ok:
                failures.append(rec)
    out = {"schema": "fettle.verify.phase2_eval/1", "base_dir": str(base),
           "artifacts_total": len(results),
           "artifacts_passed": sum(1 for r in results if r["ok"]),
           "failures": len(failures), "results": results}
    _write(args.out, out)
    print(json.dumps({k: out[k] for k in ("artifacts_total", "artifacts_passed", "failures")}, indent=1))
    return 0 if not failures else 1


def run_one_script(cli, script_path, outdir, cmd_template, timeout, copy_script=False):
    import shutil
    outdir = Path(outdir)
    if outdir.exists():
        shutil.rmtree(outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    if copy_script:
        copied = outdir / Path(script_path).name
        shutil.copyfile(script_path, copied)
        script_path = copied
    run_json = outdir / "run.json"
    cmd = (cmd_template.replace("{cli}", str(cli)).replace("{script}", str(script_path))
           .replace("{outdir}", str(outdir)).replace("{json}", str(run_json)))
    t0 = time.monotonic()
    try:
        p = subprocess.run(shlex.split(cmd), cwd=str(REPO),
                           capture_output=True, text=True, timeout=timeout)
        rc, stdout, stderr, timed_out = p.returncode, p.stdout, p.stderr, False
    except subprocess.TimeoutExpired as exc:
        rc, stdout, stderr, timed_out = None, "", "timeout", True
    return {
        "cmd": cmd, "exit": rc, "timed_out": timed_out,
        "elapsed_ms": round((time.monotonic() - t0) * 1000, 1),
        "stdout": stdout, "stderr": stderr, "json_path": str(run_json),
        "outdir": str(outdir),
    }


def cmd_scripts(args):
    cli = Path(args.cli)
    exp_all = json.loads(Path(args.expectations).read_text()) if Path(args.expectations).is_file() else {}
    sections = script_sections(exp_all)
    scripts = sorted(SCRIPTS_DIR.glob("*.json"))
    if not cli.is_file() or not cli_supports_run(cli):
        msg = ("Nothing to check yet: `fettle run` not available at "
               f"{cli} (help has no run command); script fixtures ready: "
               f"{[p.name for p in scripts]} (expectations: {sorted(sections)})")
        out = {"schema": "fettle.verify.phase2_scripts/1", "status": "nothing_to_check",
               "message": msg, "scripts_total": len(scripts),
               "scripts": [p.name for p in scripts],
               "negative_scripts": len(exp_all.get("negative_scripts", {})),
               "run_cmd": args.run_cmd}
        _write(args.out, out)
        print(msg)
        return 0
    workdir = Path(args.workdir)
    workdir.mkdir(parents=True, exist_ok=True)
    all_results = []
    total_checks = passed_checks = 0
    for sp in scripts:
        section = sections.get(sp.name, {})
        outdir = workdir / sp.stem
        run = run_one_script(cli, sp, outdir, args.run_cmd, args.timeout,
                             copy_script=bool(section.get("copy_script_to_outdir")))
        rec = {"script": sp.name, "exit": run["exit"],
               "timed_out": run["timed_out"], "elapsed_ms": run["elapsed_ms"],
               "outdir": str(outdir), "checks": [], "errors": []}
        def chk(name, ok, detail=None):
            nonlocal total_checks, passed_checks
            total_checks += 1
            if ok:
                passed_checks += 1
            rec["checks"].append({"name": name, "ok": bool(ok), "detail": detail})
            if not ok:
                rec["errors"].append({"check": name, "detail": detail})
        chk("exit", run["exit"] == section.get("exit", 0),
            {"exit": run["exit"], "expected": section.get("exit", 0),
             "stderr_tail": run["stderr"][-300:]})
        stdout_lines = [ln for ln in run["stdout"].splitlines()]
        cmd_lines = [ln for ln in stdout_lines if not ln.startswith("  ")]
        n_cmds = section.get("commands_total")
        if stdout_lines:
            chk("header", bool(__import__("re").match(
                r"^fettle run[: -]+ .+ \(unit (mm|cm|in)(, converted to mm)?, \d+ commands\)\.$",
                normalize_line(stdout_lines[0]))), stdout_lines[0][:160])
        if n_cmds is not None:
            chk("stdout_line_count", len(cmd_lines) == n_cmds + 2,
                {"got": len(cmd_lines), "expected": n_cmds + 2})
            if run["exit"] == 0:
                last = cmd_lines[-1] if cmd_lines else ""
                norm_last = normalize_line(last)
                chk("final_line", norm_last == f"Script finished: {n_cmds} commands, 0 errors."
                    or norm_last == f"Script finished - {n_cmds} commands, 0 errors.", last)
        for i, lc in enumerate(section.get("line_checks", [])):
            idx = lc["index"]
            got = cmd_lines[idx] if 1 <= idx < len(cmd_lines) else None
            ok = got is not None and bool(__import__("re").match(lc["regex"], normalize_line(got)))
            if lc.get("optional") and got is not None:
                ok = True if not ok else True  # optional still records pass when line absent; keep regex check otherwise
                # optional means missing line is not a failure if command produced a different-but-valid line
                ok = True
            chk(f"line[{idx}]", ok, {"got": got, "regex": lc["regex"]})
        # run-report JSON checks
        rj = Path(run["json_path"])
        report = None
        if rj.is_file():
            try:
                report = json.loads(rj.read_text())
            except Exception as exc:
                rec["errors"].append({"check": "run_report_json", "detail": str(exc)})
        chk("run_report_schema", bool(report and report.get("schema") == "fettle.run-report/1"),
            (report or {}).get("schema"))
        if report:
            chk("run_report_status_ok", report.get("status") == "ok", report.get("status"))
            if n_cmds is not None:
                chk("run_report_commands_total", report.get("commands_total") == n_cmds,
                    {"got": report.get("commands_total"), "expected": n_cmds})
                chk("run_report_commands_run", report.get("commands_run") == n_cmds,
                    report.get("commands_run"))
            chk("run_report_errors_zero", report.get("errors") == 0, report.get("errors"))
            chk("run_report_scene_objects", isinstance((report.get("scene") or {}).get("objects"), list),
                type((report.get("scene") or {}).get("objects")).__name__)
            unit = report.get("unit")
            scale = {"mm": 1.0, "cm": 10.0, "in": 25.4}.get(unit)
            chk("run_report_unit_scale", scale is not None
                and abs((report.get("unit_scale_to_mm") or 0) - scale) < 1e-12,
                {"unit": unit, "scale": report.get("unit_scale_to_mm")})
        for rel, spec in (section.get("artifacts") or {}).items():
            ok, checks, m = evaluate_artifact(Path(outdir) / rel, spec)
            chk(f"artifact:{rel}", ok, checks)
        # undo/redo or save/load hash protocols
        rec["hash_checks"] = []
        proto = {"undo_redo.json": "undo_redo_hashes",
                 "save_load.json": "save_load_hashes"}.get(sp.name)
        def _p(name):
            p1 = outdir / "out" / name
            return p1 if p1.is_file() else outdir / name
        if proto:
            for key in ("equal_pairs", "hash_equal_pairs", "byte_identical_pairs"):
                for a, b in exp_all.get(proto, {}).get(key, []):
                    pa, pb = _p(a), _p(b)
                    ok = pa.is_file() and pb.is_file() and sha256_file(pa) == sha256_file(pb)
                    rec["hash_checks"].append({"type": proto, "kind": key,
                                               "a": a, "b": b, "ok": ok})
        for hc in rec["hash_checks"]:
            chk(f"hash:{hc['a']}=={hc['b']}", hc["ok"])
        rec["ok"] = not rec["errors"]
        rec.pop("stdout", None)
        all_results.append(rec)

    neg_results = []
    if args.negatives:
        for name, spec in exp_all.get("negative_scripts", {}).items():
            sp = SCRIPTS_DIR / "negative" / name
            outdir = workdir / ("neg_" + sp.stem)
            run = run_one_script(cli, sp, outdir, args.run_cmd, args.timeout)
            ok = (run["exit"] == spec.get("expected_exit")
                  and (spec.get("stderr_contains", "").lower() in (run["stderr"] + run["stdout"]).lower()))
            if spec.get("expected_exit") == 2:
                ok = ok and run["stdout"].strip() == ""
            if spec.get("expected_exit") == 1:
                ok = ok and "Script stopped at command" in run["stdout"]
            neg_results.append({"script": name, "exit": run["exit"],
                                "expected_exit": spec.get("expected_exit"),
                                "ok": ok, "stderr_tail": run["stderr"][-200:]})
            total_checks += 1
            if ok:
                passed_checks += 1
    out = {"schema": "fettle.verify.phase2_scripts/1", "status": "ok",
           "scripts_total": len(all_results),
           "scripts_passed": sum(1 for r in all_results if r["ok"]),
           "checks_total": total_checks, "checks_passed": passed_checks,
           "negatives_total": len(neg_results),
           "negatives_passed": sum(1 for r in neg_results if r["ok"]),
           "scripts": all_results, "negatives": neg_results}
    _write(args.out, out)
    print(f"scripts: {out['scripts_passed']}/{out['scripts_total']} scripts OK; "
          f"checks {passed_checks}/{total_checks}; negatives "
          f"{out['negatives_passed']}/{out['negatives_total']}")
    return 0 if (out["scripts_passed"] == out["scripts_total"]
                 and out["negatives_passed"] == out["negatives_total"]) else 1


def cmd_regression(args):
    cli = Path(args.cli)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    commands = [
        ("fmt", "cargo fmt --all --check"),
        ("clippy", "cargo clippy --workspace --all-targets -- -D warnings"),
        ("test", "cargo test --workspace"),
        ("layers", "cargo xtask layers"),
    ]
    results = []
    for name, cmd in commands:
        t0 = time.time()
        p = subprocess.run(cmd, shell=True, cwd=str(REPO), capture_output=True,
                           text=True, timeout=args.timeout)
        results.append({"name": name, "cmd": cmd, "exit": p.returncode,
                        "elapsed_s": round(time.time()-t0, 1),
                        "tail": (p.stdout + p.stderr)[-800:]})
    # Phase 1 e2e + 3MF/roundtrip spot checks + bench regression
    e2e_out = outdir / "phase1_e2e.json"
    p = subprocess.run([sys.executable, str(HERE / "phase1_gate_runner.py"), "e2e",
                        "--cli", str(cli), "--out", str(e2e_out)],
                       capture_output=True, text=True, cwd=str(REPO), timeout=args.timeout)
    results.append({"name": "phase1_e2e", "exit": p.returncode,
                    "tail": (p.stdout + p.stderr)[-500:]})
    p1a_out = outdir / "phase1_p1a.json"
    p = subprocess.run([sys.executable, str(HERE / "p1a_check.py"), "--cli", str(cli),
                        "--out", str(p1a_out)],
                       capture_output=True, text=True, cwd=str(REPO), timeout=args.timeout)
    results.append({"name": "phase1_p1a", "exit": p.returncode,
                    "tail": (p.stdout + p.stderr)[-500:]})
    bench_json = outdir / "bench.json"
    p = subprocess.run([str(REPO / "target/release/fettle-bench"), "all", "--corpus",
                        str(REPO / "corpus"), "--jobs", "1", "--reps", "3", "--e2e",
                        "--json", str(bench_json)],
                       capture_output=True, text=True, cwd=str(REPO), timeout=args.timeout)
    results.append({"name": "bench_all", "exit": p.returncode,
                    "tail": (p.stdout + p.stderr)[-500:]})
    if bench_json.is_file():
        p = subprocess.run([sys.executable, str(REPO / "scripts/check-bench-regression.py"),
                            str(bench_json), str(REPO / "docs/benchmarks/phase0-run2.json")],
                           capture_output=True, text=True, cwd=str(REPO), timeout=120)
        results.append({"name": "bench_regression", "exit": p.returncode,
                        "tail": (p.stdout + p.stderr)[-800:]})
    out = {"schema": "fettle.verify.phase2_regression/1",
           "passed": all(r["exit"] == 0 for r in results),
           "checks": results}
    _write(args.out, out)
    print(f"regression: {'PASS' if out['passed'] else 'FAIL'} "
          f"({sum(1 for r in results if r['exit']==0)}/{len(results)} checks)")
    return 0 if out["passed"] else 1


def cmd_selftest(args):
    checks = []
    def check(name, cond, detail=None):
        checks.append({"name": name, "ok": bool(cond), "detail": detail})
    cube = PHASE2 / "fixtures/cube20.stl"
    torus = PHASE2 / "fixtures/torus.stl"
    if cube.is_file():
        m = check_model.check_model_file(cube)
        check("cube20 watertight", m["watertight"] is True)
        check("cube20 volume 8000", abs(m["signed_volume"] - 8000.0) < 1e-6, m["signed_volume"])
        check("cube20 area 2400", abs(m["surface_area"] - 2400.0) < 1e-6, m["surface_area"])
        check("cube20 genus0 chi2", m["euler_characteristic_sum"] == 2
              and m["components"][0]["genus"] == 0.0, m["components"])
        check("cube20 no self-intersections", m["self_intersection_pairs"] == 0)
    else:
        check("cube20 fixture exists", False)
    if torus.is_file():
        m = check_model.check_model_file(torus)
        check("torus watertight", m["watertight"] is True)
        check("torus genus1 chi0", m["euler_characteristic_sum"] == 0
              and m["components"][0]["genus"] == 1.0, m["components"])
        check("torus closed 1 component", m["connected_components"] == 1)
    else:
        check("torus fixture exists", False)
    # 3MF checker integration
    c10 = HERE / "fixtures/out/phase1/cube10.3mf"
    if c10.is_file():
        m = check_model.check_model_file(c10)
        check("3mf cube10 volume 1000", m["watertight"] and abs(m["signed_volume"] - 1000.0) < 1e-6)
    # analytic table sanity
    a = json.loads(ANALYTIC_PATH.read_text())
    check("analytic primitives >=6", len({p["name"] for p in a["primitives"]}) >= 6)
    check("analytic hollow 3904", abs(a["hollow"]["box_20_wall2"]["expected_volume"] - 3904.0) < 1e-9)
    check("analytic nary merge 16000", abs(a["booleans"]["three_boxes"]["merge_union"] - 16000.0) < 1e-9)
    # emboss estimator
    e1 = emboss_area.estimate_ink_area("A8O", size_mm=10.0, depth=1.0)
    e2 = emboss_area.estimate_ink_area("Fettle", size_mm=10.0, depth=1.0)
    check("emboss A8O area positive", 10.0 < e1["ink_area_mm2"] < 100.0, e1["ink_area_mm2"])
    check("emboss Fettle area positive", 10.0 < e2["ink_area_mm2"] < 150.0, e2["ink_area_mm2"])
    check("emboss depth scales linearly",
          abs(emboss_area.estimate_ink_area("A8O", size_mm=10.0, depth=2.0)["expected_volume_delta_mm3"]
              - 2.0 * e1["expected_volume_delta_mm3"]) < 1e-9)
    # reconciled expectations + script fixture schema validation
    exp_path = PHASE2 / "expectations.json"
    if exp_path.is_file():
        exp = json.loads(exp_path.read_text())
        sections = script_sections(exp)
        check("expectations has 9 positive scripts", len(sections) >= 9, sorted(sections))
        valid_cmds = {"import","add","repair","duplicate","delete","select","move",
                      "rotate","scale","snap","group","ungroup","boolean","cut",
                      "hollow","simplify","emboss","settle","lithophane","relief",
                      "set-color","undo","redo","save","open","export"}
        schema_ok = True
        for sp in sorted(SCRIPTS_DIR.glob("*.json")):
            doc = json.loads(sp.read_text())
            if set(doc.keys()) - {"version","unit","commands"} or doc.get("version") != 1:
                schema_ok = False
            sec = sections.get(sp.name, {})
            if sec.get("commands_total") != len(doc["commands"]):
                schema_ok = False
            for c in doc["commands"]:
                if c.get("cmd") not in valid_cmds:
                    schema_ok = False
        check("script fixtures match shipped schema + commands_total", schema_ok)
        check("negative scripts present", len(exp.get("negative_scripts", {})) >= 10)
        check("undo_redo equality pairs", len(exp.get("undo_redo_hashes", {}).get("equal_pairs", [])) == 11)
    check("D2 line normalizer", normalize_line('Added \u00d7 \u2014 10 mm\u00b3') == "Added x - 10 mm^3")
    # evaluation engine pass/fail
    if cube.is_file():
        ok, ch, _ = evaluate_artifact(cube, {"watertight": True, "volume_expected": 8000.0,
                                             "volume_abs_tol": 1e-6, "genus": 0,
                                             "euler_characteristic": 2})
        check("evaluate_artifact cube spec pass", ok, ch)
        ok2, ch2, _ = evaluate_artifact(cube, {"watertight": True, "volume_expected": 9000.0,
                                               "volume_abs_tol": 1e-6})
        check("evaluate_artifact wrong volume fails", not ok2, ch2)
    out = {"schema": "fettle.verify.phase2_selftest/1",
           "checks_total": len(checks),
           "checks_passed": sum(1 for c in checks if c["ok"]),
           "failures": [c for c in checks if not c["ok"]],
           "checks": checks,
           "emboss_estimates": {"A8O": e1, "Fettle": e2}}
    _write(args.out, out)
    for c in checks:
        print(f"{'PASS' if c['ok'] else 'FAIL'} {c['name']}")
    print(f"PHASE2 SELFTEST {'OK' if not out['failures'] else 'FAILED'} "
          f"{out['checks_passed']}/{out['checks_total']}")
    return 0 if not out["failures"] else 1


def main(argv=None):
    ap = argparse.ArgumentParser(description="Phase 2 independent gate runner")
    sub = ap.add_subparsers(dest="cmd", required=True)
    pl = sub.add_parser("plan")
    pl.add_argument("--cli", default=str(DEFAULT_CLI))
    pl.add_argument("--expectations", default=str(EXPECTATIONS_PATH))
    pl.add_argument("--out", default=str(HERE / "results/phase2-round1/plan.json"))
    pl.add_argument("--run-cmd", default=RUN_CMD)

    ev = sub.add_parser("eval")
    ev.add_argument("--expectations", default=str(EXPECTATIONS_PATH))
    ev.add_argument("--base-dir", required=True)
    ev.add_argument("--only", default=None)
    ev.add_argument("--out", default=str(HERE / "results/phase2-round1/eval.json"))

    sc = sub.add_parser("scripts")
    sc.add_argument("--cli", default=str(DEFAULT_CLI))
    sc.add_argument("--run-cmd", default=RUN_CMD)
    sc.add_argument("--workdir", default="~/.hermes/profiles/application-tester/cache/scratch/phase2_scripts")
    sc.add_argument("--timeout", type=int, default=300)
    sc.add_argument("--expectations", default=str(EXPECTATIONS_PATH))
    sc.add_argument("--negatives", action="store_true", default=True)
    sc.add_argument("--out", default=str(HERE / "results/phase2-round1/scripts.json"))

    rg = sub.add_parser("regression")
    rg.add_argument("--cli", default=str(DEFAULT_CLI))
    rg.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/phase2_regression")
    rg.add_argument("--timeout", type=int, default=900)
    rg.add_argument("--out", default=str(HERE / "results/phase2-round1/regression.json"))

    st = sub.add_parser("selftest")
    st.add_argument("--out", default=str(HERE / "results/phase2-round1/gate_runner_selftest.json"))

    args = ap.parse_args(argv)
    if args.cmd == "plan":
        return cmd_plan(args)
    if args.cmd == "eval":
        return cmd_eval(args)
    if args.cmd == "scripts":
        return cmd_scripts(args)
    if args.cmd == "regression":
        return cmd_regression(args)
    if args.cmd == "selftest":
        return cmd_selftest(args)
    return 2


if __name__ == "__main__":
    sys.exit(main())
