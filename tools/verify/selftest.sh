#!/usr/bin/env bash
# Self-test for the independent mesh checker. Generates fixtures with Python
# (no hand-typed binary files), runs check_mesh.py on each, and asserts the
# expected JSON fields from fixtures/out/expected.json.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FIX="$HERE/fixtures/out"

python3 "$HERE/fixtures/make_fixtures.py" "$FIX"

python3 - "$HERE" "$FIX" <<'PY'
import json
import math
import subprocess
import sys
from pathlib import Path

here, fix = Path(sys.argv[1]), Path(sys.argv[2])
spec = json.loads((fix / "expected.json").read_text())
failures = []
total = len(spec["fixtures"])

for case in spec["fixtures"]:
    label = case["file"]
    proc = subprocess.run(
        [sys.executable, str(here / "check_mesh.py"), "--json", str(fix / label)],
        capture_output=True, text=True,
    )
    case_failures = []
    if proc.returncode != case["exit"]:
        case_failures.append(f"exit {proc.returncode} != expected {case['exit']}")
    try:
        got = json.loads(proc.stdout)
    except Exception as exc:
        case_failures.append(f"invalid JSON output: {exc}")
        got = {}
    for key, exp in case["fields"].items():
        if key == "parse_errors_nonempty":
            ok = bool(got.get("parse_errors")) == exp
            val = got.get("parse_errors")
        elif isinstance(exp, dict) and "approx" in exp:
            val = got.get(key)
            ok = (isinstance(val, (int, float)) and math.isfinite(val)
                  and abs(val - exp["approx"])
                  <= exp.get("rel", 1e-3) * max(abs(exp["approx"]), 1e-300))
        else:
            val = got.get(key)
            ok = val == exp
        if not ok:
            case_failures.append(f"{key}={val!r} expected {exp!r}")
    if case_failures:
        failures.append((label, case_failures))
        print(f"FAIL {label}: " + "; ".join(case_failures))
    else:
        print(f"PASS {label}")

if failures:
    print(f"SELFTEST FAILED: {len(failures)}/{total} fixtures failed")
    sys.exit(1)
print(f"SELFTEST OK: {total}/{total} fixtures passed")
PY
