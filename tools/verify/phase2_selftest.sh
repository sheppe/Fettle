#!/usr/bin/env bash
# Phase 2 Round 1 selftest: builds fixtures, validates check_model on known
# cube/torus/3MF, analytic table, independent emboss estimator, gate-runner
# selftest + plan/degradation, hostile .fettle placeholder generation.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RES="$HERE/results/phase2-round1"
mkdir -p "$RES"
{
  echo "== Phase 2 Round 1 selftest =="
  date -u +"%Y-%m-%dT%H:%M:%SZ"
  python3 "$HERE/phase2/make_phase2_fixtures.py" "$HERE/phase2"
  python3 "$HERE/phase2_gate_runner.py" selftest --out "$RES/gate_runner_selftest.json"
  python3 - "$HERE" "$RES" <<'PY'
import json, subprocess, sys
from pathlib import Path
here, res = Path(sys.argv[1]), Path(sys.argv[2])
def run(args):
    return subprocess.run([sys.executable] + [str(a) for a in args], capture_output=True, text=True)
records = {"schema": "fettle.verify.check_model_selftest/1", "checks": []}
def assert_case(name, cond, detail=None):
    records["checks"].append({"name": name, "ok": bool(cond), "detail": detail})
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f" {detail}"))
# check_model on fixtures + CLI formats
for label, path, expect_wt, expect_genus, expect_vol in [
    ("cube20.stl", here/"phase2/fixtures/cube20.stl", True, 0, 8000.0),
    ("torus.stl", here/"phase2/fixtures/torus.stl", True, 1, None),
    ("cube10.3mf", here/"fixtures/out/phase1/cube10.3mf", True, 0, 1000.0),
]:
    proc = run([here/"check_model.py", "--json", path])
    d = json.loads(proc.stdout) if proc.stdout.strip() else {}
    ok = (proc.returncode == 0 and d.get("watertight") is expect_wt
          and d.get("components", [{}])[0].get("genus") == expect_genus
          and (expect_vol is None or abs(d.get("signed_volume", 0) - expect_vol) < 1e-6))
    assert_case(f"check_model {label}", ok, {k: d.get(k) for k in ("watertight", "connected_components", "euler_characteristic_sum", "signed_volume")})
    records.setdefault("models", {})[label] = d
# emboss estimator save
for text in ("A8O", "Fettle"):
    proc = run([here/"emboss_area.py", "--text", text, "--size-mm", "10", "--depth", "1", "--json"])
    d = json.loads(proc.stdout)
    ok = proc.returncode == 0 and d.get("ink_area_mm2", 0) > 0 and d.get("expected_volume_delta_mm3", 0) > 0
    assert_case(f"emboss estimator {text}", ok, {k: d.get(k) for k in ("ink_area_mm2", "expected_volume_delta_mm3", "font_path")})
    records.setdefault("emboss", {})[text] = d
# analytic table numbers
a = json.loads((here/"phase2/analytic.json").read_text())
assert_case("analytic tolerances present", "primitive_volume_rel" in a["tolerances"])
assert_case("analytic cut hollow emboss settle relief present",
            all(k in a for k in ("cut", "hollow", "emboss", "settle", "relief")))
# gate runner plan/degrade
proc = run([here/"phase2_gate_runner.py", "plan", "--cli", "/nonexistent/fettle", "--out", res/"plan.json"])
assert_case("gate runner plan", proc.returncode == 0 and "P2-F" in proc.stdout, proc.stderr[-200:])
proc = run([here/"phase2_gate_runner.py", "scripts", "--cli", "/nonexistent/fettle", "--out", res/"scripts.json"])
assert_case("gate runner scripts degrade gracefully",
            proc.returncode == 0 and "Nothing to check yet" in proc.stdout, proc.stdout[-200:])
# hostile placeholder files present
hostile = sorted(p.name for p in (here/"phase2/hostile_fettle").glob("*.fettle"))
assert_case("hostile .fettle placeholders >=6", len(hostile) >= 6, hostile)
(res/"check_model_selftest.json").write_text(json.dumps(records, indent=2) + "\n")
fails = [c for c in records["checks"] if not c["ok"]]
if fails:
    print(f"PHASE2 SELFTEST FAILED: {len(fails)} failures")
    sys.exit(1)
print(f"PHASE2 SELFTEST OK: {len(records['checks'])} checks passed")
PY
  sha256sum \
    "$HERE/check_model.py" "$HERE/emboss_area.py" "$HERE/check_mesh.py" \
    "$HERE/phase2_gate_runner.py" "$HERE/phase2/make_phase2_fixtures.py" \
    "$HERE/phase2/analytic.json" \
    > "$RES/tool_hashes.txt"
} 2>&1 | tee "$RES/selftest.txt"
