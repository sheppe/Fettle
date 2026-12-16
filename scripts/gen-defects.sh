#!/usr/bin/env bash
# Generate the deterministic Phase 0 synthetic corpus into corpus/generated/.
# Fixed seed: every run produces byte-identical cases, manifest.json and
# pairs.json. Usage: scripts/gen-defects.sh [--out DIR]
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [ "$#" -eq 0 ]; then
  set -- --out corpus/generated
fi
exec cargo run --release --quiet -p fettle-corpusgen -- "$@"
