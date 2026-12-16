# Phase 1 benchmark — run 1 (SUPERSEDED)

> **Superseded by `phase1-run2.md` / `phase1-run2.json`** after the Round 3
> fix round (D9 advisory counting, D10 Result copy, D11 flipped-face units,
> D12 IO error copy, D13 3MF tolerance note, round-trip denominator 600,
> zero-count Fixed clauses removed).

**Date:** 2026-12-16 (UTC)
**Machine:** CachyOS Linux 7.3.8-1-cachyos, x86_64, Intel Core i7-8700K @ 3.70 GHz
(6C/12T), 15.33 GiB RAM, rustc 1.100.1
**JSON:** `docs/benchmarks/phase1-run1.json` (schema `fettle.bench-report/1`)
**Verdict:** PASS — Phase 0 gates remain green and the Phase 1 gates measured
here pass.
**Baseline:** `docs/benchmarks/phase0-run2.json` / `.md`.

> The JSON was captured at the start of this round against HEAD `8456420`
> (before the Phase 1 commits), so its `commit` field is `8456420`.

## Exact commands run

```sh
scripts/fetch-3mf-samples.sh
scripts/gen-defects.sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask layers
cargo build --release --workspace

# Full Phase 1 bench (repair + pairs + 100k/1M/2M/5M perf + P1-B e2e)
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e \
    --json docs/benchmarks/phase1-run1.json

# IO round-trip: 540 corpus files + 10 real 3MF samples
./target/release/fettle-bench roundtrip --corpus corpus --samples corpus/3mf-samples \
    --json docs/benchmarks/phase1-roundtrip-run1.json

# Fuzz smoke: 20,000 libFuzzer execs per target
scripts/fuzz-smoke.sh   # output recorded in docs/benchmarks/phase1-fuzz-run1.txt
```

Local CI dry-run (same steps as `.github/workflows/ci.yml`):

```sh
scripts/gen-defects.sh
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json /tmp/ci-bench.json
python3 scripts/check-bench-regression.py /tmp/ci-bench.json docs/benchmarks/phase0-run2.json
# -> RESULT: PASS
```

## Phase 0 gates (must not regress)

| Gate | Phase 1 measured | Baseline (run 2) | Threshold | Result |
|---|---|---|---|---|
| G1 generated repair (strict exported STL) | **310/310 (100.0%)** | 310/310 | ≥90% | PASS |
| G1 volume error ≤1% | **310/310 (100.0%)** | 310/310 | ≥90% | PASS |
| G1 real Thingi10K models (INFO only) | **200/200 (100.0%)** | 199/200 | informational | INFO |
| G2 p50 @ ~1M tris end-to-end | **1638.5 ms** (1,002,252 tris) | 1644.0 ms | ≤5000 ms | PASS |
| G2 p50 @ ~2M tris end-to-end | **3549.7 ms** (1,997,568 tris) | — (new) | ≤10000 ms | PASS |
| G2 p50 @ ~5M tris end-to-end | **9057.1 ms** (4,992,300 tris) | 8989.5 ms | ≤30000 ms | PASS |
| G3 Merge / Subtract valid (30 pairs) | **30/30 / 30/30 (100.0%)** | 30/30 / 30/30 | ≥80% each | PASS |
| G4 controls unchanged | **30/30 (100.0%)** | 30/30 | 100% | PASS |
| G4 defects detected pre-repair | **310/310 (100.0%)** | 310/310 | ≥95% | PASS |
| G4 wrong-unit scale flagged (not rescaled) | **5/5 (100.0%)** | 5/5 | 100% | PASS |

Deltas vs phase0-run2: 1M median −0.3% (1638.5 vs 1644.0 ms); 5M median +0.8%
(9057.1 vs 8989.5 ms, within run-to-run variance); 100k bucket 127.1 ms; repair
corpus p50 1.22 ms, p95 144.92 ms. Per-defect-class repair success remains
100.0% for all 14 classes. No failing files in the repair benchmark.

### 2M perf details (P1-C)

Protocol D7: end-to-end STL read + repair + STL write, external wall-clock,
single-threaded (`jobs=1`), 1 warm-up + 5 timed reps, median reported;
deterministic subdivided grid cube N=408 (1,997,568 triangles, 99.9 MB binary
STL). Warm-up 3507.1 ms; timed reps 3355.2–3666.2 ms; median **3549.7 ms**
(2.8× margin under the 10 s budget); p95 3666.2 ms; every output strictly
watertight after STL round-trip, kernel-valid, volume error 1.14e-9%. Full
bucket table: `phase1-run1.json` → `perf.results`.

## P1-A — IO completeness and round-trip

| Check | Measured | Result |
|---|---|---|
| Corpus rewrite/re-read (540 files: 310 generated + 30 controls + 200 real, own format) | **540/540 (100.0%)** triangle-equal; volume delta ≤1e-4 540/540; max relative volume delta **5.40e-7** | PASS |
| 3MF samples import (10 real Bambu/Orca/Prusa files from `docs/phase1/3mf-samples.json`, including 4 split-production `p:path` packages, spaced part names, 35 model parts) | **10/10** imported; triangle counts match the researcher's instanced XML counts **10/10** | PASS |
| 3MF sample write/re-read round-trip | **10/10** triangle-equal, volume delta ≤1.23e-11, colours preserved (1→1 for the 3 colour files; 0→0 others) | PASS |
| Independent spot-check via `tools/verify/check_mesh.py` (engineer-side, not tester's official run) | **35/35** files across STL (20) + OBJ (15): triangles equal and watertight volumes within 1e-4; **10/10** 3MF→STL exports match expected triangle counts | PASS |

3MF sample triangle counts imported (instanced build items):

| Sample | Triangles | Colours |
|---|---:|---:|
| bambu-flowrate-pass1.3mf | 6,920 | 1 |
| bambu-flowrate-pass2.3mf | 5,596 | 1 |
| bambu-pa-line-dual.3mf (8 external parts, 8 items) | 192 | 0 |
| bambu-pa-line-single-all.3mf (35 model parts, 34 items) | 816 | 0 |
| orca-linearflow-fine.3mf | 27,976 | 1 |
| orca-badge.3mf (4 parts, spaced names) | 72,586 | 0 |
| orca-sliced.3mf (20 MB XML) | 256,568 | 0 |
| prusa-fdm-roundtrip1.3mf | 72 | 0 |
| prusa-production-ext.3mf (root item `p:path`) | 12 | 0 |
| prusa-seam-test-object.3mf | 225,154 | 0 |

PLY is covered by unit tests (ASCII, binary little-endian, binary big-endian,
RGB round-trip, quad triangulation, truncated/absurd-count rejection); the
540-file corpus contains STL/OBJ only. Fettle-written 3MF packages contain
`[Content_Types].xml` (rels + model defaults), `_rels/.rels` (3D model start
part relationship) and `3D/3dmodel.model` (millimetre unit, resources with
`m:colorgroup` when colours exist, 0-based CCW triangles, one build item).
Independent lib3mf/OPC validation is left to the tester's Phase 1 validator.

## P1-B — Headless end-to-end pipeline

Command: `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e --json docs/benchmarks/phase1-run1.json`
(e2e invokes the real `target/release/fettle` binary per case).

For each of the 310 generated defect cases: `fettle repair` → STL + JSON
report; `fettle convert` repaired → 3MF; `fettle combine --op merge` with a
disjoint 10 mm anchor cube → STL + 3MF; `fettle combine --op subtract` (a − b)
→ STL + 3MF. Every exported artifact is re-read and strict-scored; report JSON
is checked against the artifact (schema, status, issues_remaining=0,
triangles, watertight, volume).

| Check | Measured | Threshold | Result |
|---|---|---|---|
| P1-B end-to-end pass rate | **310/310 (100.0%)** | ≥90% | PASS |
| repair STL / repair 3MF strict + volume ≤1% | 310/310 / 310/310 | — | PASS |
| merge STL / merge 3MF strict + volume ≤1% | 310/310 / 310/310 | — | PASS |
| subtract STL / subtract 3MF strict + volume ≤1% | 310/310 / 310/310 | — | PASS |
| repair report consistent with exported artifact | 310/310 | — | PASS |

## P1-D — Repair completeness and Phase 0 carry-overs

| Check | Measured | Result |
|---|---|---|
| `corpus/real/37825.stl` non-manifold edge | **fixed** — exported STL strict watertight; independent `check_mesh.py`: watertight true, 0 boundary/nm edges/nm vertices, 0 inconsistent/degenerate, signed volume 30337.782 | PASS |
| Real Thingi10K corpus strict watertight | **200/200 (100.0%)** (was 199/200) | PASS |
| Report/artifact consistency across 540 files | **0 mismatches** (status/`issues_remaining` vs strict re-read + self-intersection re-check) | PASS |
| `real/39160` residual self-intersection | surfaced as remaining: `Partially repaired — 4 found, 3 fixed, 1 remaining. Mesh is NOT watertight.`, no "Repaired" claim | PASS |
| Zero-count `Fixed:` lines / pluralization | suppressed; singular/plural templates fixed (`1 non-manifold edge`, `1 open hole`, `1 degenerate triangle`, `6 non-manifold vertices`, etc.) | PASS |
| `inverted_shells` aligned with independent checker | `wrong_winding_011/017` now report `inverted_shells=1` matching `check_mesh.py` (per-face volume accumulation); vertex-connected shells already aligned | PASS |
| Wall thickness (parry3d-f64 BVH raycasts, default 0.8 mm, `--thickness`) | 20×20×0.4 mm plate flagged: `Found 2 thin-wall areas (warning) — thinnest wall 0.40 mm, below the 0.80 mm threshold…`, JSON `category=thin_walls, severity=warning, outcome=unchanged`, `issues_remaining=0`, exit 0; thick solids not flagged; **0/30 false warnings on controls**; `--thickness 0.2` removes the flag | PASS |
| Simplify (`--simplify ratio|target`, manifold collapse, ≤1% volume guard) | icosphere(10,4) 5,120 tris: ≥50% reduction, volume change ≤1%, output strict watertight (unit + CLI tests pass); a 128-tri control with `--simplify 0.5` correctly rejected (`Could not simplify: volume change 3.22% exceeds the 1% limit; kept the repaired mesh`), exit 1 | PASS |

## P1-E — Hardening and CI

| Check | Measured | Result |
|---|---|---|
| Fuzz targets | `fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf` exist (`fuzz/Cargo.toml`, libFuzzer) | PASS |
| Fuzz smoke campaign | **20,000 execs per target**, zero crashes; exit 0; log `docs/benchmarks/phase1-fuzz-run1.txt` (each target 1–2 s) | PASS |
| Deterministic mutation smoke (CI stand-in) | 2,000+ mutated/garbage inputs across STL ASCII+binary, OBJ, PLY ASCII+binary, 3MF; no panics | PASS |
| Hostile-input unit tests | zip entry limit, per-entry/total size limits (declared + lying-header bounded reads), path-traversal entries rejected, absurd element counts, malformed XML, truncated zip, component cycle/depth, vertex/triangle limits, malformed PLY/STL/OBJ | PASS |
| Workspace checks | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (41 tests), `cargo xtask layers` (8 core crates) | PASS |
| CI bench regression gate | `.github/workflows/ci.yml` updated (offline synthetic corpus, `fettle-bench all --jobs 1 --reps 3 --e2e`, `scripts/check-bench-regression.py` vs phase0-run2, mutation smoke). Local dry-run: G1 310/310, G3 30/30, G4 100%, e2e 310/310, perf 1M 1654.8 ms / 2M 3328.6 ms / 5M 8904.4 ms, `RESULT: PASS` | PASS |
| `check-bench-regression.py` on `phase1-run1.json` | PASS (quality counts equal baseline, perf within tolerance, e2e 310/310, 0 consistency mismatches) | PASS |

## Failure analysis

- Repair benchmark failures: none (real corpus now 200/200; all 310 generated
  and 30 controls pass; `real_39160` passes the strict watertight gate but
  honestly reports 1 remaining self-intersection in its report/status).
- P1-B e2e failures: none (310/310).
- IO round-trip failures: none (540/540 corpus, 10/10 3MF samples).
- Fuzz crashes: none in the 20k-exec smoke.

## Honesty controls and deviations

- Report/artifact reconciliation was re-verified across all 540 corpus files:
  0 mismatches; `repaired`/`clean`/`flagged`/`checked` never appear with
  `issues_remaining > 0`, and a failed strict artifact check always marks the
  result unrepaired.
- Thin-wall false warnings on controls: 0/30. Thin-wall check is skipped on
  wrong-scale files and on meshes with residual self-intersections (avoids
  bogus overlapped-surface measurements).
- Bowtie repair keeps its small geometric separation (≤0.011% volume change).
- `fettle repair -o` does not carry source colours through repair (repaired
  geometry is re-indexed); `fettle convert` preserves 3MF/PLY colours
  (`colours preserved (n colours)`), drops them for STL with a stderr warning.
- Fuzz smoke is a short 20k-exec campaign per parser, not a multi-hour run.
- 3MF samples are AGPL-3.0 from BambuStudio/OrcaSlicer/PrusaSlicer and remain
  gitignored in `corpus/`; only hashes/provenance and counts are recorded.
- Simplify was validated on the 5,120-triangle icosphere test mesh and CLI
  tests; a very coarse 128-triangle mesh cannot lose 50% within 1% volume and
  is honestly rejected.
- Perf and all numbers are from the single baseline machine; JSON commit field
  predates the Phase 1 commits.
