#!/usr/bin/env bash
# Deterministic parser/project fuzz smoke: runs the fuzz targets for
# FUZZ_RUNS executions (default 20000) each, or the mutation smoke test if
# cargo-fuzz/nightly are unavailable. Seeds come from a valid Fettle-generated
# box in STL/OBJ/PLY/3MF (created in fuzz/corpus, gitignored).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source "${CARGO_HOME:-$HOME/.cargo}/env" 2>/dev/null || true
RUNS="${FUZZ_RUNS:-20000}"
MAX_TIME="${FUZZ_MAX_TIME:-60}"
if ! command -v cargo-fuzz >/dev/null 2>&1 || ! rustup toolchain list 2>/dev/null | grep -q nightly; then
  echo "fuzz-smoke: cargo-fuzz/nightly unavailable; running deterministic mutation smoke test instead"
  cargo test -p fettle-io --test mutation_smoke
  exit $?
fi
mkdir -p fuzz/corpus/fuzz_stl fuzz/corpus/fuzz_obj fuzz/corpus/fuzz_ply fuzz/corpus/fuzz_3mf fuzz/corpus/fuzz_fettle fuzz/corpus/fuzz_repair
SEED=target/release/fettle
if [ ! -x "$SEED" ]; then cargo build --release -p fettle-cli >/dev/null; fi
TMP=$(mktemp -d)
# Create a small valid box fixture through the CLI convert path.
python3 - "$TMP" <<'PY'
import struct, sys, os
out=sys.argv[1]
# simple binary STL cube
verts=[(0,0,0),(10,0,0),(10,10,0),(0,10,0),(0,0,10),(10,0,10),(10,10,10),(0,10,10)]
tris=[(0,2,1),(0,3,2),(4,5,6),(4,6,7),(0,1,5),(0,5,4),(1,2,6),(1,6,5),(2,3,7),(2,7,6),(3,0,4),(3,4,7)]
b=bytearray(b'Fettle seed'.ljust(80,b' ')); b+=struct.pack('<I',len(tris))
for t in tris:
    b+=struct.pack('<3f',0,0,0)
    for i in t: b+=struct.pack('<3f',*verts[i])
    b+=struct.pack('<H',0)
open(os.path.join(out,'seed.stl'),'wb').write(b)
PY
$SEED convert "$TMP/seed.stl" -o "$TMP/seed.obj" >/dev/null 2>&1
$SEED convert "$TMP/seed.stl" -o "$TMP/seed.ply" >/dev/null 2>&1
$SEED convert "$TMP/seed.stl" -o "$TMP/seed.3mf" >/dev/null 2>&1
cp "$TMP/seed.stl" fuzz/corpus/fuzz_stl/seed.stl
cp "$TMP/seed.stl" fuzz/corpus/fuzz_repair/seed.stl
cp "$TMP/seed.obj" fuzz/corpus/fuzz_obj/seed.obj
cp "$TMP/seed.ply" fuzz/corpus/fuzz_ply/seed.ply
cp "$TMP/seed.3mf" fuzz/corpus/fuzz_3mf/seed.3mf
# a minimal valid .fettle project seed
python3 - "$TMP" <<'PY2'
import json, struct, sys, os
out=sys.argv[1]
doc={"format":"fettle-project","version":1,"scene":{"objects":[],"groups":[],"selection":[],"next_id":1,"counters":{}}}
j=json.dumps(doc,separators=(',',':')).encode()
open(os.path.join(out,'seed.fettle'),'wb').write(b'FETTLEP1'+struct.pack('<QQ',len(j),0)+j)
PY2
cp "$TMP/seed.fettle" fuzz/corpus/fuzz_fettle/seed.fettle
rm -rf "$TMP"
rc=0
for t in fuzz_stl fuzz_obj fuzz_ply fuzz_3mf fuzz_fettle fuzz_repair; do
  echo "=== $t: runs=$RUNS max_time=${MAX_TIME}s ==="
  if ! cargo +nightly fuzz run "$t" -- -runs="$RUNS" -max_total_time="$MAX_TIME" -print_final_stats=1 >"fuzz/corpus/$t.log" 2>&1; then
    echo "FAIL: $t crashed; see fuzz/corpus/$t.log"
    tail -40 "fuzz/corpus/$t.log"
    rc=1
    break
  fi
  tail -12 "fuzz/corpus/$t.log"
done
exit $rc
