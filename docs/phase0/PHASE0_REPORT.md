# Phase 0 — Feasibility Report

**Date:** 2026-12-16
**Code + benchmark commit:** `414ea73` (Round 3 fixes, run 2 docs, verification tools)
**Verdict source:** independent verification (`tools/verify/`, `docs/phase0/findings.md` Round 3 re-verification); the engineer's harness run is corroborating evidence only, labelled as such.

## Verdict

**PASS — all four Phase 0 gate criteria pass on independent verification.**

| Criterion | Independent measurement | Threshold | Result |
|---|---|---|---|
| G1 Repair — generated defect cases (n=310, D1 combined, D5 strict exported artifact) | **310/310 (100.0%)** | ≥90% | **PASS** |
| G1 — volume error ≤1% vs ground truth | 310/310 (100.0%); max relative error 0.0104% | ≤1% | **PASS** |
| G2 Perf — end-to-end median @ ~1M tris | **1532.0 ms** (1,002,252 tris) | ≤5000 ms | **PASS** |
| G2 Perf — end-to-end median @ ~5M tris | **8946.3 ms** (4,992,300 tris) | ≤30000 ms | **PASS** |
| G3 Booleans — Merge / Subtract | **30/30 / 30/30 (100.0% each)** | ≥80% each | **PASS** |
| G4 Honesty — controls unchanged | 30/30 (100.0%) | 100% | **PASS** |
| G4 — injected defects detected pre-repair | 310/310 (100.0%) | ≥95% | **PASS** |
| G4 — wrong-unit-scale flagged (not rescaled) | 5/5 (100.0%) | 100% | **PASS** |

Real Thingi10K models (INFO only, not part of G1 per D2/D3): **199/200 (99.5%)** strict watertight after repair; only `corpus/real/37825.stl` fails.

Bench harness verdict block, verbatim (re-run at `414ea73`, saved in `docs/benchmarks/phase0-run2-rerun-verdict.txt`; the recorded run in `docs/benchmarks/phase0-run2.json` differs only in perf jitter, 131.9 / 1644.0 / 8989.5 ms — also PASS):

```
fettle-bench all — corpus corpus — 2026-12-16T18:59:43Z — commit 414ea73
VERDICT: PASS
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  199/200 (99.5%)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     PASS  1699.5 ms (1002252 tris; 5 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
  G2 Perf p50 @ 5M tris     PASS  9170.5 ms (4992300 tris; 5 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 30000 ms
  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each
  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
```

## What was measured

- **Corpus** (reproducible, gitignored; provenance in `corpus/MANIFEST.md`, `corpus/real/manifest.json`):
  - 310 generated defect cases — 14 classes + 10 mixed multi-defect, deterministic seed `0x0F3E77D12026C0DE`, analytic ground-truth volumes.
  - 30 generated clean controls (binary/ASCII STL + OBJ).
  - 30 multi-model pairs (60 inputs; 20 pre-broken, 10 clean) with analytic merge/subtract volumes.
  - 200 real Thingi10K models (145.9 MB, 1,296,866 faces; provenance + license for all 200; 200/200 SHA-256 verified).
  - Independent corpus audit: 600 meshes, 14/14 classes, 370/370 injected defects present pre-repair, controls 30/30 watertight, determinism digest `c0a2c81a…` identical across two fresh generations.
- **Commands** (engineer run, recorded):
  `scripts/fetch-corpus.sh` · `scripts/gen-defects.sh` · `cargo build --release --workspace` · `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --json docs/benchmarks/phase0-run2.json`
- **Independent verification** (`@application-tester`): `tools/verify/run_repair_gate.py --include-real`, `check_pairs.py`, `run_perf_check.py`, `run_adversarial.py`, `audit_corpus.py`, `selftest.sh`; evidence in `tools/verify/results/round2/` and `round3/`; report in `docs/phase0/findings.md` (Round 2 + Round 3 re-verification).
- **UX review** (`@ux-designer`): `docs/phase0/ux.md`, `docs/phase0/ux-review.md` — real CLI output re-scored 9/10 acceptance checks PASS, 1 N/A (this report); CLI accepted as the Phase 0 human surface.
- **Research memo** (`@researcher`): `docs/phase0/research.md` — verified API facts for `manifold-rust 0.19.8`, `spade 2.15.1`, Thingi10K access + licensing.
- **Team log / rulings:** `docs/phase0/TEAM_LOG.md`, `docs/phase0/STATUS.md` (rulings D1–D8).

## Gate criterion 1 — Repair

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Generated defect cases passing (watertight on exported STL AND volume ≤1% where ground truth exists), n=310 | 310/310 (100.0%) | ≥90% | PASS |
| Volume error ≤1% vs ground truth | 310/310 (100.0%), max rel err 0.0104% | ≤1% | PASS |
| Real Thingi10K models (INFO only, not in G1) | 199/200 (99.5%) | informational | INFO |

Per-defect-class success (generated, primary class; exported artifact; p50 from run 2):

| Class | Files | Pass (watertight + vol ≤1%) | p50 ms |
|---|---:|---:|---:|
| ascii_precision | 15 | 15/15 (100.0%) | 2.3 |
| bowtie_vertex | 20 | 20/20 (100.0%) | 0.10 |
| deleted_faces | 44 | 44/44 (100.0%) | 0.40 |
| disconnected_components | 20 | 20/20 (100.0%) | 0.87 |
| duplicate_shell | 27 | 27/27 (100.0%) | 0.06 |
| extreme_scale | 20 | 20/20 (100.0%) | 0.04 |
| flipped_face | 27 | 27/27 (100.0%) | 0.05 |
| flipped_shell | 25 | 25/25 (100.0%) | 0.25 |
| loose_vertices | 15 | 15/15 (100.0%) | 0.68 |
| non_manifold_edge | 25 | 25/25 (100.0%) | 0.30 |
| self_intersecting | 25 | 25/25 (100.0%) | 0.28 |
| wrong_unit_scale | 5 | 5/5 (100.0%) | 0.02 |
| wrong_winding | 22 | 22/22 (100.0%) | 0.03 |
| zero_area | 20 | 20/20 (100.0%) | 0.25 |
| **Total** | **310** | **310/310 (100.0%)** | |

Failing-file summary: 1 of 540 repair-bench files fails — `corpus/real/37825.stl` (1 non-manifold edge after repair; honest `Could not repair`). 0 generated cases fail.

## Gate criterion 2 — Performance

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Independent external timing, median @ ~1M tris | 1532.0 ms (1,002,252 tris) | ≤5000 ms | PASS |
| Independent external timing, median @ ~5M tris | 8946.3 ms (4,992,300 tris) | ≤30000 ms | PASS |
| ~100k bucket | 130.1 ms (99,372 tris) | (100k bucket, PLAN) | PASS |
| Engineer harness run 2 medians (corroborating) | 131.9 ms / 1644.0 ms / 8989.5 ms | ≤5000 / ≤30000 ms | PASS |

Protocol (D7): end-to-end STL read + repair + STL write, external wall-clock, `--jobs 1`, 1 warm-up + 5 timed reps, median; deterministic subdivided grid cubes at 99,372 / 1,002,252 / 4,992,300 triangles. Hardware: Intel Core i7-8700K (6C/12T) @ 3.70 GHz, 15.33 GiB RAM, CachyOS Linux 7.3.8, rustc 1.100.1. Margins: 3.3× (1M) and 3.4× (5M). Evidence: `tools/verify/results/round3/perf_timing.json`, `docs/benchmarks/phase0-run2.json`.

## Gate criterion 3 — Booleans

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Merge (union) valid | 30/30 (100.0%) | ≥80% | PASS |
| Subtract valid | 30/30 (100.0%) | ≥80% | PASS |
| Both operations valid on same pair | 30/30 (100.0%) | — | — |
| Pair inputs strict watertight after repair | 60/60 (100.0%) | — | — |
| Volume vs analytic expectation | max rel err 3.1e-16 | ±1% | PASS |

Semantics: 30 axis-aligned box pairs (20 pre-broken with deleted faces / flipped faces / duplicate shells / non-manifold fins / wrong winding; 10 clean). Both meshes repaired, then Merge/Subtract through `fettle-kernel`; each output exported to STL, re-read, strict-checked, re-imported and volume-checked. Evidence: `tools/verify/results/round3/booleans.json`.

## Gate criterion 4 — Honesty controls

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Controls unchanged (strict watertight, same tri count, max vol delta 3.4e-8, max area delta 2.2e-8) | 30/30 (100.0%) | 100% | PASS |
| Injected defects detected pre-repair (grounded against manifest signatures) | 310/310 (100.0%) | ≥95% | PASS |
| Wrong-unit-scale flagged, not rescaled (volumes match GT ≤5.7e-8) | 5/5 (100.0%) | 100% | PASS |

Adversarial suite: 14/14 hostile inputs handled without crash or panic (empty, truncated, NaN/Inf, malformed ASCII, garbage → clean errors; huge 1e9, tiny 1e-6, degenerate, OBJ variants → repaired watertight; wrong-unit → flagged).

## Failure analysis

| Class | Failures | Status |
|---|---:|---|
| bowtie_vertex | 20 (Round 2 only) | **Fixed in Round 3** — split now survives STL round-trip (geometric separation, 1e-4 × bbox diagonal); 20/20 strict pass, max vol err 0.0104%; independently confirmed on generated cases and real 39925/40892 |
| real model `37825.stl` | 1 (of 200 real) | **Open, honest failure** — 1 non-manifold edge remains after fin removal + hole fill; kernel-importable but not strict watertight; report says `Could not repair — 1 found, 0 fixed, 1 remaining. Mesh is NOT watertight.` Next: resolve 3+-face edges before hole fill, then re-verify exported STL |
| real model `39160.stl` (report wording) | 0 gate failures | **Residual (non-blocking)** — `fettle-bench report` says Repaired / 0 remaining while the artifact carries 1 remaining self-intersection (G1 pass unaffected because watertight + volume hold). Reconcile post-diagnostics with the re-read artifact in Phase 1 |

Round-2 → Round-3 defect closure: the independent audit's 22 watertight/pass mismatches (20 generated bowties + real 39925, 40892) and the report-shape/CLI findings from the UX review are closed (0 gate-affecting discrepancies vs run 2; 2 definitional pre-diagnostic residuals: `inverted_shells` on `wrong_winding_011/017`; pluralization and zero-count `Fixed:` line polish queued for Phase 1).

## Honesty controls

- Controls unchanged: **30/30 (100.0%)**.
- Detection pre-repair: **310/310 (100.0%)**.
- Wrong-scale flag: **5/5 (100.0%)**, nothing rescaled.
- Process note: Round 1's engineer-reported numbers (310/310 generated, 199/200 real) were **overstated** — the bench scored in-memory meshes and ignored non-manifold vertices. The independent tester found 290/310 and 197/200, the engineer fixed the root causes (durable bowtie split, strict exported-artifact scoring), and the re-verification confirms 310/310 and 199/200. Final numbers in this report are the independent ones.

## Deviations and threats to validity

- **Synthetic-heavy corpus:** 310 of 510 repair-bench models are injected defects; real models were selected with Thingi10K's `is solid` query, so organic self-intersection/scan noise is underrepresented. Real-model generalisation is 199/200 on this sample only.
- **Corpus reproducibility:** Thingi10K mirror returned 54 × HTTP 404 among 280 candidates; the retained 200 are SHA-256-verified and licensed, but the exact set depends on mirror availability. Corpus is gitignored (reproducible via scripts); 3MF/PLY and parser fuzzing are Phase 1.
- **Bowtie trade-off:** repair separates the touching fan by ~1e-4 × bbox diagonal (volume change ≤0.011%) — durable through STL, geometrically a tiny nudge.
- **Repair limits (Phase 0):** hole filling is planar constrained Delaunay (spade) without Liepa interior refinement; self-intersection diagnostics are skipped above 50k triangles; overlapping-shell union merge is capped at 500k triangles.
- **Perf portability:** one machine (i7-8700K, 15.33 GiB), single-threaded, end-to-end STL I/O included; margins ~3.3× are healthy but hardware-specific.
- **Gate interpretations ruled by the coordinator** (see `STATUS.md`): D1 combined pass (watertight AND volume ≤1%), D2/D3 generated-only G1 denominator with real models INFO, D5 strict watertight on exported/reloaded STL, D7 perf protocol. Ambiguities were ruled before scoring to prevent drift between roles.

## Decision

**PASS — proceed to Phase 1 (Core foundation) per `PLAN.md`.**

Phase 0 exits with: workspace, deterministic corpus tooling, strict-scoring benchmark harness, repair pipeline v1, an honest human report surface, and independent evidence meeting every gate with margin. Carry into Phase 1: fix `real/37825.stl` (non-manifold edge), reconcile `real_39160` report diagnostics, zero-count `Fixed:` lines, `inverted_shells` definition, and the planned Phase 1 scope (io hardening incl. 3MF, fuzz targets, wall-thickness, etc.).
