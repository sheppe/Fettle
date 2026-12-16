#!/usr/bin/env bash
# Phase 3 Round 1 independent tooling selftest. Degrades gracefully while the
# app crate is not built yet; never invokes cargo for ui_harness before the app exists.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT=$(pwd)
OUT="$ROOT/tools/verify/results/phase3-round1"
mkdir -p "$OUT"
LOG="$OUT/selftest.txt"
: > "$LOG"
say() { echo "$@" | tee -a "$LOG"; }

say "== phase3_perf_check selftest =="
python3 tools/verify/phase3_perf_check.py --selftest 2>&1 | tee -a "$LOG"

say "== phase3_gate_runner selftest =="
python3 tools/verify/phase3_gate_runner.py selftest 2>&1 | tee -a "$LOG"

say "== fixtures + harness structural checks =="
python3 - <<'PY' 2>&1 | tee -a "$LOG"
import json, sys
from pathlib import Path
root=Path('.')
fail=[]
def chk(name, ok, detail=None):
    print(('PASS' if ok else 'FAIL'), name, ('' if detail is None else detail))
    if not ok: fail.append(name)
# fixtures parse
for rel in ['tools/verify/phase3/workflow_ui.json',
            'tools/verify/phase3/perf_protocol.json',
            'tools/verify/phase3/scripts/workflow_headless.json',
            'tools/verify/phase3/workflow_headless_expected.json']:
    p=root/rel
    try:
        d=json.loads(p.read_text()); ok=True
    except Exception as e:
        ok=False; d={}
    chk('json parses: '+rel, ok)
ui=json.loads((root/'tools/verify/phase3/workflow_ui.json').read_text())
steps=ui.get('steps',[])
chk('workflow_ui has >=16 step groups', len(steps)>=16, len(steps))
ids={s.get('id') for s in steps}
for need in ('import_a','import_b','merge','add_cylinder','edit_cylinder_fields','subtract','emboss','cut','export_stl','export_3mf','save_fettle','digest_seam','undo_all','redo_all','export_warning','first_exposure'):
    chk('workflow step '+need, need in ids)
head=json.loads((root/'tools/verify/phase3/scripts/workflow_headless.json').read_text())
exp=json.loads((root/'tools/verify/phase3/workflow_headless_expected.json').read_text())
chk('headless workflow 14 commands', len(head.get('commands',[]))==14, len(head.get('commands',[])))
chk('headless expected values present', all(k in exp for k in ('triangles','volume_mm3','watertight','stl_sha256')), exp.get('triangles'))
chk('headless expected watertight', exp.get('watertight') is True)
proto=json.loads((root/'tools/verify/phase3/perf_protocol.json').read_text())
g=proto['gate']
chk('perf thresholds copied exactly',
    g['mean_ms_max']==16.6 and g['p95_ms_max']==20.0 and g['min_frames']==600
    and g['scene_triangles_band']==[1800000,2200000])
chk('async thresholds 33ms / 50ms',
    proto['async_boolean']['viewport_p95_ms_max_while_running']==33.0
    and proto['async_boolean']['small_boolean_latency_ms_max']==50.0)
# harness structure
h=root/'tools/verify/ui_harness'
toml=(h/'Cargo.toml').read_text() if (h/'Cargo.toml').is_file() else ''
chk('harness Cargo.toml path dep crates/app', 'path = "../../../crates/app"' in toml)
chk('harness Cargo.toml egui_kittest', 'egui_kittest' in toml)
src=' '.join(p.read_text() for p in sorted((h/'src').glob('*.rs'))) if (h/'src').is_dir() else ''
for kw,label in [('FettleApp','FettleApp lib access'),('scene_digest','scene digest accessor'),
                 ('queue_dialog_path','dialog path seam'),('check_model.py','check_model handoff'),
                 ('workflow','workflow case'),('stress','stress case'),('undo_redo','undo/redo case'),
                 ('picking','picking case'),('async_boolean','async boolean case'),
                 ('import_10_real_3mf','stress import 10 3MF')]:
    chk('harness capability: '+label, kw in src or kw in toml)
app_present=(root/'crates/app/Cargo.toml').is_file()
if app_present:
    print('PASS app crate present: cargo build of harness deferred to Round 2 run')
else:
    print('Nothing to check yet: crates/app not built; harness skeleton structural checks only (deferred build in Round 2)')
print(f"HARNESS STRUCTURE: {'OK' if not fail else 'FAIL'} ({24-len(fail)}/24)")
sys.exit(1 if fail else 0)
PY

say "== degrade checks =="
python3 tools/verify/phase3_gate_runner.py plan --out "$OUT/plan.json" > /dev/null
python3 tools/verify/phase3_gate_runner.py seam --out "$OUT/seam_degrade.json" | tee -a "$LOG"
python3 tools/verify/phase3_gate_runner.py stress --report "$OUT/no_such_stress.json" --out "$OUT/stress_degrade.json" | tee -a "$LOG" || true
if [ ! -f "$ROOT/crates/app/Cargo.toml" ]; then
  say "Nothing to check yet: crates/app not built — harness build/test deferred to Round 2"
fi
sha256sum tools/verify/phase3_perf_check.py tools/verify/phase3_gate_runner.py \
  tools/verify/phase3/perf_protocol.json tools/verify/phase3/workflow_ui.json \
  tools/verify/phase3/scripts/workflow_headless.json \
  tools/verify/phase3/workflow_headless_expected.json \
  tools/verify/ui_harness/Cargo.toml tools/verify/ui_harness/src/*.rs \
  > "$OUT/tool_hashes.txt"
say "PHASE3 SELFTEST OK"
