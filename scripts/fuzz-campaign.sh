#!/usr/bin/env bash
# Multi-target libFuzzer campaign runner (Phase 4 / D3).
#
# Usage: scripts/fuzz-campaign.sh [--minutes M] [--execs N]
#                                  [--targets "t1 t2 ..."] [--out DIR]
# Defaults: --minutes 60 per target, targets = all six fuzz targets, out =
# target/fuzz-campaign-<UTC timestamp>. Targets run in parallel; each target
# has its own log under <out>/logs and libFuzzer artifacts are written to
# <out>/artifacts/<target>_*. Writes <out>/summary.{md,json} and exits
# non-zero when any crash/timeout/leak artifact exists (or a target errored).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source "${CARGO_HOME:-$HOME/.cargo}/env" 2>/dev/null || true

MINUTES=60
EXECS=""
TARGETS="fuzz_stl fuzz_obj fuzz_ply fuzz_3mf fuzz_fettle fuzz_repair"
OUT=""

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --minutes) MINUTES="${2:?--minutes needs a value}"; shift 2 ;;
    --execs) EXECS="${2:?--execs needs a value}"; shift 2 ;;
    --targets) TARGETS="${2:?--targets needs a value}"; shift 2 ;;
    --out) OUT="${2:?--out needs a value}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "fuzz-campaign: unknown argument '$1'" >&2; exit 2 ;;
  esac
done

case "$MINUTES" in ''|*[!0-9]*) echo "fuzz-campaign: --minutes must be a positive integer" >&2; exit 2 ;; esac
[ "$MINUTES" -gt 0 ] || { echo "fuzz-campaign: --minutes must be >= 1" >&2; exit 2; }
if [ -n "$EXECS" ]; then
  case "$EXECS" in *[!0-9]*) echo "fuzz-campaign: --execs must be a positive integer" >&2; exit 2 ;; esac
  [ "$EXECS" -gt 0 ] || { echo "fuzz-campaign: --execs must be >= 1" >&2; exit 2; }
fi
if ! command -v cargo-fuzz >/dev/null 2>&1 || ! rustup toolchain list 2>/dev/null | grep -q nightly; then
  echo "fuzz-campaign: cargo-fuzz 0.13.2 + nightly toolchain are required" >&2
  exit 2
fi

TS="$(date -u +%Y%m%dT%H%M%SZ)"
if [ -z "$OUT" ]; then
  OUT="target/fuzz-campaign-${TS}"
fi
mkdir -p "$OUT/logs" "$OUT/artifacts" "$OUT/meta"
OUT="$(cd "$OUT" && pwd)"
MODE="minutes"
ARGS_DESC=""
if [ -n "$EXECS" ]; then
  MODE="execs"
  RUN_ARGS=(-runs="$EXECS" -print_final_stats=1)
  ARGS_DESC="runs=$EXECS"
else
  RUN_ARGS=(-max_total_time=$((MINUTES * 60)) -print_final_stats=1)
  ARGS_DESC="max_total_time=$((MINUTES * 60))"
fi

echo "fuzz-campaign: out=$OUT targets=[$TARGETS] mode=$MODE ($ARGS_DESC)"
# Build each target once up-front so parallel runs don't contend on cargo locks.
for t in $TARGETS; do
  if ! cargo +nightly fuzz build "$t" >"$OUT/logs/$t.build.log" 2>&1; then
    echo "fuzz-campaign: build failed for $t (see $OUT/logs/$t.build.log)" >&2
  fi
done

PIDS=""
for t in $TARGETS; do
  log="$OUT/logs/$t.log"
  prefix="$OUT/artifacts/${t}_"
  (
    start=$(date +%s)
    set +e
    cargo +nightly fuzz run "$t" -- "${RUN_ARGS[@]}" -artifact_prefix="$prefix" >"$log" 2>&1
    rc=$?
    end=$(date +%s)
    echo "$rc" > "$OUT/meta/$t.rc"
    echo "$((end - start))" > "$OUT/meta/$t.seconds"
    exit 0
  ) &
  PIDS="$PIDS $!"
done
for pid in $PIDS; do
  wait "$pid" || true
done

python3 - "$OUT" "$TARGETS" "$MODE" "$ARGS_DESC" "$0 $*" <<'PY'
import hashlib, json, os, re, sys, time
from pathlib import Path

out = Path(sys.argv[1])
targets = sys.argv[2].split()
mode = sys.argv[3]
args_desc = sys.argv[4]
command = sys.argv[5]
art_dir = out / "artifacts"

def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()

all_artifacts = sorted(p.name for p in art_dir.iterdir() if p.is_file())
rows = []
for t in targets:
    log = out / "logs" / f"{t}.log"
    text = log.read_text(errors="replace") if log.exists() else ""
    rc_file = out / "meta" / f"{t}.rc"
    rc = int(rc_file.read_text().strip()) if rc_file.exists() and rc_file.read_text().strip() else -1
    secs_file = out / "meta" / f"{t}.seconds"
    wall_s = int(secs_file.read_text().strip()) if secs_file.exists() and secs_file.read_text().strip() else 0
    m = re.findall(r"stat::number_of_executed_units:\s*(\d+)", text)
    executions = int(m[-1]) if m else None
    m = re.search(r"Done\s+\d+\s+runs\s+in\s+(\d+)\s+second", text)
    libfuzzer_s = int(m.group(1)) if m else None
    secs = libfuzzer_s if libfuzzer_s is not None else wall_s
    arts = sorted(a for a in all_artifacts if a.startswith(t + "_"))
    if arts:
        status = "CRASH"
    elif rc != 0:
        status = "ERROR"
    elif not log.exists():
        status = "ERROR"
    else:
        status = "OK"
    rows.append({
        "target": t,
        "status": status,
        "executions": executions,
        "seconds": secs,
        "exit_code": rc,
        "artifacts": arts,
        "log": str(log),
        "log_sha256": sha256(log) if log.exists() else None,
        "stats_parsed": executions is not None,
        "log_tail": text.splitlines()[-8:],
    })

total_exec = sum(r["executions"] or 0 for r in rows)
total_secs = sum(r["seconds"] or 0 for r in rows)
crashed = any(r["status"] == "CRASH" for r in rows) or bool(all_artifacts)
errored = any(r["status"] == "ERROR" for r in rows)
overall = "CRASH" if crashed else ("ERROR" if errored else "OK")
generated = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())

summary = {
    "schema": "fettle.fuzz-campaign/1",
    "generated_utc": generated,
    "command": command,
    "mode": mode,
    "args": args_desc,
    "targets": rows,
    "totals": {
        "targets": len(rows),
        "executions": total_exec,
        "seconds": total_secs,
        "crashes": sum(1 for r in rows if r["status"] == "CRASH"),
        "errors": sum(1 for r in rows if r["status"] == "ERROR"),
        "artifacts": len(all_artifacts),
        "status": overall,
    },
}
(out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")

lines = [
    "# Fuzz campaign summary",
    "",
    f"- Generated: {generated}",
    f"- Mode: `{mode}` ({args_desc})",
    f"- Targets: {len(rows)} — total executions: **{total_exec:,}** — total seconds: {total_secs}s — status: **{overall}**",
    f"- Artifacts: {len(all_artifacts)}",
    "",
    "| Target | Status | Executions | Seconds | Artifacts | Log sha256 |",
    "|---|---|---:|---:|---|---|",
]
for r in rows:
    ex = f"{r['executions']:,}" if r["executions"] is not None else "n/a"
    arts = ", ".join(r["artifacts"]) if r["artifacts"] else "—"
    sha = (r["log_sha256"] or "")[:16]
    lines.append(f"| `{r['target']}` | {r['status']} | {ex} | {r['seconds']} | {arts} | `{sha}…` |")
(out / "summary.md").write_text("\n".join(lines) + "\n")

print(f"{'target':<14} {'status':<7} {'executions':>12} {'seconds':>8}  artifacts")
for r in rows:
    ex = f"{r['executions']:,}" if r["executions"] is not None else "n/a"
    arts = ",".join(r["artifacts"]) if r["artifacts"] else "-"
    print(f"{r['target']:<14} {r['status']:<7} {ex:>12} {r['seconds']:>8}  {arts}")
print(f"TOTAL executions={total_exec:,} artifacts={len(all_artifacts)} status={overall}")
print(f"summary: {out / 'summary.md'}")
sys.exit(0 if overall == "OK" else 1)
PY
