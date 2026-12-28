#!/bin/bash
# Run the ui_fix16_* cases against the pinned 98df73d baseline build (negative proof).
set -u
B=/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/baseline-src
H=$B/tools/verify/ui_harness/target/release/fettle-ui-harness
OUT=/home/sheppe/projects/fettle/tools/verify/results/phase3-fix10/baseline/harness_new/cases
SCR=/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/baseline_new_out
mkdir -p "$OUT" "$SCR"
cd /home/sheppe/projects/fettle
for c in ui_fix16_export_destination_on_open ui_fix16_export_destination_after_browse ui_fix16_export_absolute_filename ui_fix16_export_status_full_path ui_fix16_export_long_path_row ui_fix16_export_destination_states; do
  timeout 300 "$H" "$c" --out-dir "$SCR/$c" --report "$OUT/$c.json" --fettle-bin "$B/target/release/fettle" --app-bin "$B/target/release/fettle-app" > "$OUT/$c.stdout" 2>&1
  rc=$?
  echo "== $c exit=$rc"
  python3 - "$OUT/$c.json" <<'EOF'
import json,sys
d=json.load(open(sys.argv[1]))
print("  passed", d["passed"], "checks", sum(1 for x in d["checks"] if x["ok"]), "/", len(d["checks"]))
print("  FAILED:", [x["name"] for x in d["checks"] if not x["ok"]])
print("  PASSED:", [x["name"] for x in d["checks"] if x["ok"]])
EOF
done
