#!/usr/bin/env python3
"""Phase 1 hostile-input harness (stdlib only).

Generates minimal malicious/edge fixtures (make_hostile_fixtures.py), checks
them with our independent validators/parsers, and — when a `fettle` CLI binary
exists — feeds each fixture to the CLI in an isolated sandbox with a timeout
and memory limit, asserting clean errors (no panic, hang, signal, unbounded
allocation, or path-traversal escape).

Graceful degradation: if the CLI is not built yet, records validator results
and prints "Nothing to check yet" for the CLI part (exit 0 if validators pass).

Usage: hostile_p1.py [--cli PATH] [--cli-cmd TEMPLATE] [--json] [--out PATH]
Template placeholders: {cli} {in} {out}. Default command template:
"{cli} convert {in} {out}".
Exit codes: 0 no failures, 1 failures, 2 usage error.
"""
from __future__ import annotations

import argparse
import json
import resource
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_3mf  # noqa: E402
import check_mesh  # noqa: E402
import roundtrip_p1  # noqa: E402

FIXTURE_GEN = HERE / "hostile/make_hostile_fixtures.py"
FIXTURE_DIR = HERE / "hostile/fixtures"
SCRATCH_ROOT = Path("~/.hermes/profiles/application-tester/cache/scratch")
DEFAULT_OUT = HERE / "results/phase1-round1/hostile_check.json"


def ensure_fixtures(fixture_dir: Path):
    manifest = fixture_dir / "manifest.json"
    if not manifest.is_file():
        subprocess.run([sys.executable, str(FIXTURE_GEN), str(fixture_dir)],
                       check=True, capture_output=True, text=True)
    return json.loads(manifest.read_text())["fixtures"]


def find_cli(explicit):
    if explicit:
        return Path(explicit)
    env = __import__("os").environ.get("FETTLE_CLI")
    if env:
        return Path(env)
    for cand in (REPO / "target/release/fettle", REPO / "target/debug/fettle"):
        if cand.is_file():
            return cand
    return None


def mem_limits(mb):
    limit = mb * 1024 * 1024

    def set_limits():
        try:
            resource.setrlimit(resource.RLIMIT_AS, (limit, limit))
        except Exception:
            pass
    return set_limits


def main(argv=None):
    ap = argparse.ArgumentParser(description="Phase 1 hostile-input harness")
    ap.add_argument("--cli", default=None)
    ap.add_argument("--cli-cmd", default="{cli} convert {in} -o {out}")
    ap.add_argument("--fixtures", default=str(FIXTURE_DIR))
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--timeout", type=float, default=10.0)
    ap.add_argument("--mem-mb", type=int, default=1024)
    args = ap.parse_args(argv)

    fixture_dir = Path(args.fixtures)
    try:
        fixtures = ensure_fixtures(fixture_dir)
    except Exception as exc:
        print(f"error: cannot build hostile fixtures: {exc}", file=sys.stderr)
        return 2

    report = {
        "schema": "fettle.verify.hostile/1",
        "status": "validator_only",
        "fixtures_dir": str(fixture_dir),
        "fixtures_total": len(fixtures),
        "cli_available": False,
        "cli": None,
        "cli_command_template": args.cli_cmd,
        "timeout_s": args.timeout,
        "memory_limit_mb": args.mem_mb,
        "validator_results": [],
        "own_parser_results": [],
        "cli_results": [],
        "failures": [],
    }
    failures = report["failures"]

    # ---- validator / own-parser checks (always run)
    for fx in fixtures:
        path = fixture_dir / fx["file"]
        if fx["kind"] == "3mf":
            try:
                res, _ = check_3mf.validate_3mf(path)
                got_valid = res["valid"]
                errs = res["errors"]
            except Exception as exc:
                got_valid = None
                errs = [f"validator exception: {type(exc).__name__}: {exc}"]
            expected = fx.get("validator_valid")
            rec = {
                "name": fx["name"], "file": fx["file"],
                "bytes": path.stat().st_size,
                "expected_valid": expected, "got_valid": got_valid,
                "errors": errs[:3],
                "ok": (got_valid == expected) if expected is not None else True,
            }
            if not rec["ok"]:
                failures.append({"stage": "validator", "name": fx["name"],
                                 "detail": rec})
            report["validator_results"].append(rec)
        elif fx["kind"] in ("ply", "obj"):
            tris, fmt, errs = roundtrip_p1.load_any(path)
            rec = {
                "name": fx["name"], "file": fx["file"],
                "bytes": path.stat().st_size,
                "format": fmt, "triangles": len(tris),
                "errors": errs[:3],
                "clean_reject_or_empty": bool(errs) or len(tris) == 0,
            }
            if not rec["clean_reject_or_empty"]:
                failures.append({"stage": "own_parser", "name": fx["name"],
                                 "detail": "malformed file parsed without error"})
            report["own_parser_results"].append(rec)

    # ---- CLI checks (only if built)
    cli = find_cli(args.cli)
    if cli is None or not cli.is_file():
        report["status"] = "validator_only"
        report["message"] = (
            "Nothing to check yet: fettle CLI not built at target/release/fettle; "
            "validator results recorded (pass --cli PATH when available)")
        report["ok"] = not failures
        payload = json.dumps(report, indent=2, sort_keys=True)
        out = Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(payload + "\n")
        if args.json:
            print(payload)
        else:
            print(report["message"])
            print(f"validator failures: {len(failures)}/{len(fixtures)} fixtures checked")
        return 0 if not failures else 1

    report["cli_available"] = True
    report["cli"] = str(cli)
    report["status"] = "cli_tested"
    runs_root = SCRATCH_ROOT / "phase1_hostile_runs"
    if runs_root.exists():
        shutil.rmtree(runs_root)
    runs_root.mkdir(parents=True, exist_ok=True)
    preexec = mem_limits(args.mem_mb)

    for fx in fixtures:
        src = fixture_dir / fx["file"]
        sandbox = runs_root / fx["name"]
        work = sandbox / "work"
        work.mkdir(parents=True, exist_ok=True)
        inp = work / ("input" + src.suffix)
        shutil.copyfile(src, inp)
        out_stl = work / "out.stl"
        cmd = args.cli_cmd.replace("{cli}", str(cli)).replace("{in}", str(inp)) \
            .replace("{out}", str(out_stl))
        t0 = time.monotonic()
        timed_out = False
        try:
            proc = subprocess.run(shlex.split(cmd), cwd=str(work),
                                  capture_output=True, text=True,
                                  timeout=args.timeout, preexec_fn=preexec)
            rc, stdout, stderr = proc.returncode, proc.stdout, proc.stderr
        except subprocess.TimeoutExpired as exc:
            timed_out = True
            rc = None
            stdout = (exc.stdout or "") if isinstance(exc.stdout, str) else ""
            stderr = (exc.stderr or "") if isinstance(exc.stderr, str) else ""
        elapsed_ms = (time.monotonic() - t0) * 1000.0
        stderr_l = (stderr or "").lower()
        panicked = ("panicked" in stderr_l or "rust_backtrace" in stderr_l
                    or "memory allocation of" in stderr_l)
        escaped = []
        for cand in (runs_root / "evil_p1_hostile.txt",
                     runs_root / fx["name"] / "evil_p1_hostile.txt",
                     work / "evil_p1_hostile.txt"):
            if cand.exists():
                escaped.append(str(cand))
        rec = {
            "name": fx["name"], "kind": fx["kind"],
            "exit_code": rc, "timed_out": timed_out,
            "elapsed_ms": round(elapsed_ms, 1),
            "panicked": panicked,
            "stderr_tail": (stderr or "")[-400:],
            "stdout_tail": (stdout or "")[-200:],
            "output_written": out_stl.is_file(),
            "traversal_escape": escaped,
            "expect": fx.get("cli_expect"),
            "failures": [],
        }
        bad = rec["failures"]
        if timed_out:
            bad.append(f"timeout > {args.timeout}s")
        if panicked:
            bad.append("panic/allocation-abort text in stderr")
        if rc is not None and rc < 0:
            bad.append(f"killed by signal {-rc}")
        if escaped:
            bad.append(f"path traversal extracted file(s): {escaped}")
        expect = fx.get("cli_expect")
        if expect == "accept":
            if rc != 0:
                bad.append(f"valid fixture rejected (exit {rc})")
            elif not out_stl.is_file():
                bad.append("valid fixture produced no output file")
        elif expect == "error":
            if rc == 0:
                bad.append("hostile input accepted with exit 0")
        elif expect == "error_or_safe_ignore":
            if rc == 0 and not out_stl.is_file():
                bad.append("exit 0 but no output and not a clean error")
        if out_stl.is_file() and fx["kind"] == "3mf" and fx["name"] == "foreign_prefix":
            st = check_mesh.check_file(out_stl)
            rec["output_check"] = {"watertight": st["watertight"],
                                   "triangles": st["triangles"],
                                   "volume": st["signed_volume"]}
        if bad:
            failures.append({"stage": "cli", "name": fx["name"], "detail": bad})
        report["cli_results"].append(rec)

    report["ok"] = not failures
    payload = json.dumps(report, indent=2, sort_keys=True)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(payload + "\n")
    if args.json:
        print(payload)
    else:
        for r in report["cli_results"]:
            print(f"{'FAIL' if r['failures'] else 'PASS'} {r['name']:24s} exit={r['exit_code']} "
                  f"{r['elapsed_ms']:.0f}ms {r['failures']}")
        print(f"HOSTILE: {len(failures)} failures / {len(fixtures)} fixtures")
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
