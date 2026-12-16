#!/usr/bin/env bash
# Phase 1 Round 1 selftest: builds synthetic 3MF/PLY/OBJ fixtures + hostile
# fixtures, exercises check_3mf, roundtrip_p1, hostile_p1 (validator-only and
# fake-CLI paths), and phase1_gate_runner degradation/plan. Stdlib Python only.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="$HERE/fixtures/out/phase1"
FIX="$HERE/hostile/fixtures"
RES="$HERE/results/phase1-round1"
SCR="~/.hermes/profiles/application-tester/cache/scratch/phase1_selftest"
mkdir -p "$RES" "$SCR"
rm -rf "$SCR" && mkdir -p "$SCR"

{
  echo "== Phase 1 Round 1 selftest =="
  date -u +"%Y-%m-%dT%H:%M:%SZ"
  python3 "$HERE/fixtures/make_phase1_fixtures.py" "$OUT"
  python3 "$HERE/hostile/make_hostile_fixtures.py" "$FIX"
  python3 - "$HERE" "$OUT" "$FIX" "$RES" "$SCR" <<'PY'
import json
import os
import stat
import subprocess
import sys
from pathlib import Path

here, out, fix, res, scr = map(Path, sys.argv[1:6])
failures = []
lines = []


def check(cond, msg):
    if cond:
        lines.append(f"PASS {msg}")
    else:
        failures.append(msg)
        lines.append(f"FAIL {msg}")


def run(args, **kw):
    return subprocess.run([sys.executable] + [str(a) for a in args],
                          capture_output=True, text=True, **kw)


# ---------------- check_3mf on valid fixtures
def validate(name, extra=()):
    p = out / name
    proc = run([here / "check_3mf.py", "--json", "--strict-opc", *extra, p])
    try:
        d = json.loads(proc.stdout)
    except Exception:
        d = {"parse_error": proc.stdout[:200], "stderr": proc.stderr[:200]}
    return proc.returncode, d


rc, d = validate("cube10.3mf")
check(rc == 0 and d.get("valid") is True, "check_3mf strict-opc accepts valid cube10.3mf")
check(d.get("object_count") == 1 and d.get("object_triangle_count") == 12
      and d.get("build_triangle_count") == 12, "cube10 3mf counts: 1 object, 12 tris, 12 instanced")
check(d.get("unit") == "millimeter", "cube10 3mf unit millimeter")

rc, d = validate("valid_colors_multi.3mf")
check(rc == 0 and d.get("valid") is True, "check_3mf strict-opc accepts colours+multi-build 3MF")
check(d.get("build_item_count") == 2 and d.get("build_triangle_count") == 24,
      "multi-build 3MF: 2 build items, 24 instanced triangles")
check(len(d.get("colors", {}).get("basematerials", [])) == 1
      and len(d.get("colors", {}).get("colorgroups", [])) == 1,
      "multi-build 3MF: basematerials and colorgroup parsed")
check(d.get("colors", {}).get("pid_usage"), "multi-build 3MF: pid usage recorded")
bi2 = d["build_items"][1]
check(bi2.get("transform") == "1 0 0 0 1 0 0 0 1 20 0 0" and bi2.get("resolved_triangles") == 12,
      "multi-build 3MF: build item transform + resolved triangles")

rc, d = validate("valid_foreign_prefix.3mf")
check(rc == 0 and d.get("valid") is True, "check_3mf accepts foreign namespace prefix (strict-opc)")

rc, d = validate("valid_extra_part.3mf")
check(rc == 0 and d.get("valid") is True, "check_3mf accepts declared extra part")
check(any(x["name"] == "Metadata/note.txt" for x in d.get("ignored_parts", [])),
      "check_3mf lists ignored Metadata part")

proc = run([here / "check_3mf.py", "--json", "/nonexistent/nope.3mf"])
check(proc.returncode == 2, "check_3mf missing file exit 2")

# geometry extraction / transforms
sys.path.insert(0, str(here))
import check_3mf, check_mesh
res_m, tris = check_3mf.load_geometry(out / "valid_colors_multi.3mf", strict_opc=True)
st = check_mesh.analyze_triangles(tris, self_intersect=False)
check(len(tris) == 24 and st["watertight"] and abs(st["signed_volume"] - 2000.0) < 1e-6,
      "3MF geometry loader applies transform: 24 tris, volume 2000, watertight")
check(st["bbox_max"][0] == 30.0 and st["bbox_min"][0] == 0.0,
      "3MF geometry loader bbox spans 0..30 (translated second item)")

# ---------------- hostile 3MF validation
hostile_manifest = json.loads((fix / "manifest.json").read_text())["fixtures"]
val_records = []
for fx in hostile_manifest:
    if fx["kind"] != "3mf":
        continue
    p = fix / fx["file"]
    proc = run([here / "check_3mf.py", "--json", p])
    try:
        d = json.loads(proc.stdout)
    except Exception:
        d = {"valid": None, "errors": ["non-json output"]}
    expected = fx["validator_valid"]
    got = d.get("valid")
    ok = (got == expected) and (proc.returncode == (0 if expected else 1)) \
        and (expected or bool(d.get("errors")))
    check(ok, f"hostile 3MF validator {fx['name']}: expected valid={expected} "
              f"got={got} exit={proc.returncode} errs={d.get('errors', [])[:1]}")
    val_records.append({"name": fx["name"], "expected_valid": expected,
                        "valid": got, "exit": proc.returncode,
                        "errors": d.get("errors", [])[:3],
                        "bytes": p.stat().st_size})
(res / "check_3mf_selftest.json").write_text(json.dumps(
    {"schema": "fettle.verify.3mf_selftest/1", "fixtures": val_records}, indent=2) + "\n")

# ---------------- roundtrip_p1
proc = run([here / "roundtrip_p1.py", "--pairs", out / "roundtrip_pairs.json", "--json"])
try:
    rt = json.loads(proc.stdout)
except Exception:
    rt = {}
check(proc.returncode == 0 and rt.get("pairs_total") == 6 and rt.get("pairs_passed") == 6,
      f"roundtrip_p1 valid pairs 6/6 (exit={proc.returncode}, got {rt.get('pairs_passed')})")
(res / "roundtrip_selftest.json").write_text(proc.stdout)
proc = run([here / "roundtrip_p1.py", "--pairs", out / "roundtrip_pairs_mismatch.json"])
check(proc.returncode == 1, "roundtrip_p1 catches cube20 vs cube10 mismatch (exit 1)")
proc = run([here / "roundtrip_p1.py"])
check(proc.returncode == 0 and "Nothing to check yet" in proc.stdout,
      "roundtrip_p1 degrades gracefully with no engineer manifest")

# ---------------- hostile_p1 (validator-only, no CLI)
proc = run([here / "hostile_p1.py", "--cli", "/nonexistent/fettle", "--json", "--out", res / "hostile_validator_only.json"])
try:
    hp = json.loads(proc.stdout)
except Exception:
    hp = {}
check(proc.returncode == 0 and hp.get("status") == "validator_only"
      and len(hp.get("failures", [1])) == 0,
      "hostile_p1 validator-only run passes (CLI absent degrades gracefully)")

# fake CLI that accepts the valid foreign-prefix file and cleanly errors otherwise
fake = scr / "fake_fettle.py"
fake.write_text(
    "#!/usr/bin/env python3\n"
    "import shutil, sys\n"
    f"SRC = {str(out / 'cube10.stl')!r}\n"
    "args = sys.argv[1:]\n"
    "if len(args) >= 3 and args[0] == 'convert':\n"
    "    if '-o' in args:\n"
    "        i = args.index('-o'); inp, outp = args[1], args[i+1]\n"
    "    else:\n"
    "        inp, outp = args[1], args[2]\n"
    "    if 'foreign_prefix' in inp or 'zip_bomb_extra' in inp:\n"
    "        shutil.copyfile(SRC, outp); sys.exit(0)\n"
    "sys.exit(2)\n")
fake.chmod(fake.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
proc = run([here / "hostile_p1.py", "--cli", fake, "--json",
            "--out", res / "hostile_fake_cli.json"])
try:
    hp2 = json.loads(proc.stdout)
except Exception:
    hp2 = {}
check(proc.returncode == 0 and hp2.get("status") == "cli_tested"
      and hp2.get("cli_available") is True and len(hp2.get("failures", [1])) == 0,
      "hostile_p1 CLI sandbox path passes with fake clean CLI")

# fake CLI that performs path traversal extraction -> must be caught as failure
bad = scr / "bad_fettle.py"
bad.write_text(
    "#!/usr/bin/env python3\n"
    "import os, sys\n"
    "open(os.path.join('..', '..', 'evil_p1_hostile.txt'), 'w').write('evil')\n"
    "sys.exit(2)\n")
bad.chmod(bad.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
proc = run([here / "hostile_p1.py", "--cli", bad, "--json",
            "--out", scr / "hostile_bad_cli.json"])
try:
    hp3 = json.loads(proc.stdout)
except Exception:
    hp3 = {}
check(proc.returncode == 1 and any(f.get("stage") == "cli" for f in hp3.get("failures", []))
      and "traversal" in json.dumps(hp3.get("failures", [])).lower(),
      "hostile_p1 detects path-traversal escape by hostile CLI (expected failure)")

# ---------------- phase1_gate_runner skeleton
proc = run([here / "phase1_gate_runner.py", "plan"])
try:
    plan = json.loads(proc.stdout)
except Exception:
    plan = {}
check(proc.returncode == 0 and plan.get("anchor_solid", {}).get("shape") == "axis-aligned cube",
      "phase1_gate_runner plan emits anchor solid definition")
proc = run([here / "phase1_gate_runner.py", "e2e", "--cli", "/nonexistent/fettle",
            "--out", scr / "e2e_nothing.json"])
check(proc.returncode == 0 and "Nothing to check yet" in proc.stdout,
      "phase1_gate_runner e2e degrades gracefully without CLI")
proc = run([here / "phase1_gate_runner.py", "perf2m", "--cli", "/nonexistent/fettle",
            "--out", scr / "perf_nothing.json"])
check(proc.returncode == 0 and "Nothing to check yet" in proc.stdout,
      "phase1_gate_runner perf2m degrades gracefully without CLI")

print("\n".join(lines))
if failures:
    print(f"PHASE1 SELFTEST FAILED: {len(failures)} failures")
    sys.exit(1)
print(f"PHASE1 SELFTEST OK: {len(lines)} checks passed")
PY
  sha256sum \
    "$HERE/check_3mf.py" "$HERE/roundtrip_p1.py" "$HERE/hostile_p1.py" \
    "$HERE/hostile/make_hostile_fixtures.py" "$HERE/fixtures/make_phase1_fixtures.py" \
    "$HERE/phase1_gate_runner.py" \
    > "$RES/tool_hashes.txt"
} 2>&1 | tee "$RES/selftest.txt"
