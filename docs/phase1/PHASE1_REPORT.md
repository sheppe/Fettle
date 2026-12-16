# Phase 1 — Core Foundation Report

**Date:** 2026-12-16
**Code commit:** `c559adf` (fix round); run 2 benchmark + verification docs
**Verdict source:** independent verification (`tools/verify/`, `docs/phase1/findings.md` Round 3 re-verification); the engineer's harness run (`docs/benchmarks/phase1-run2.*`) is corroborating evidence.

## Verdict

**PASS — all five Phase 1 gate criteria pass on independent verification. No gate claim remains UNVERIFIED; 0 gate-affecting discrepancies.**

| Gate | Independent measurement | Threshold | Result |
|---|---|---|---|
| **P1-A** IO completeness and round-trip | round-trip **600/600** corpus + pair inputs, 10/10 3MF samples; 140/140 independent export pairs; 10/10 real 3MF import; 3MF written strict-OPC **10/10** | 100% / 10/10 | **PASS** |
| **P1-B** Headless end-to-end pipeline | **310/310 (100.0%)** — repair STL + 3MF, merge STL + 3MF, subtract STL + 3MF, report consistent | ≥90% | **PASS** |
| **P1-C** Performance | 2M end-to-end **5346.7 ms** (1,997,568 tris), independent CLI timing; engineer library-path 3373.4 ms | ≤10,000 ms; no regression 1M ≤5000, 5M ≤30000 | **PASS** |
| **P1-D** Repair completeness + carry-overs | real **200/200** (37825 fixed); G1 **310/310**; report/artifact mismatches **0/540**; zero-count Fixed **0** (was 27); 39160 honest; wall thickness + simplify pass | all listed checks | **PASS** |
| **P1-E** Hardening + CI | fuzz 4 targets × 20,000 execs, **0 crashes**; hostile attacks clean; fmt/clippy/tests (49)/layers/regression gate **exit 0** | zero crashes; CI green | **PASS** |

Bench verdict block, verbatim (re-run at `c559adf`, `--reps 1`; saved in `docs/benchmarks/phase1-run2-rerun-verdict.txt`; the full 5-rep record is `docs/benchmarks/phase1-run2.json`):

```
fettle-bench all — corpus corpus — 2026-12-16T20:34:32Z — commit c559adf
VERDICT: PASS
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  200/200 (100.0%)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     PASS  1664.6 ms (1002252 tris; 1 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
  G2 Perf p50 @ 2M tris     PASS  3458.4 ms (1997568 tris; 1 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 10000 ms
  G2 Perf p50 @ 5M tris     PASS  8855.1 ms (4992300 tris; 1 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 30000 ms
  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each
  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%
```

## What was measured

- **Formats:** STL (binary + ASCII), OBJ, PLY (ascii + binary LE/BE), 3MF (read + write; geometry + colours; multiple build items with transforms; units).
- **Corpus:** 310 generated defect cases (14 classes), 30 controls, 60 pair inputs (30 pairs), 200 real Thingi10K models; plus **10 real slicer 3MF samples** (BambuStudio / PrusaSlicer / OrcaSlicer repos; 12–256,568 tris; production extension, multi-part, instancing; local/gitignored).
- **Machine:** Intel Core i7-8700K (6C/12T) @ 3.70 GHz, 15.33 GiB RAM, CachyOS Linux 7.3.8, rustc 1.100.1.
- **Commands:** `cargo fmt --all --check` · `cargo clippy --workspace --all-targets -- -D warnings` · `cargo test --workspace` (49 tests) · `cargo xtask layers` · `cargo build --release --workspace` · `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e --json docs/benchmarks/phase1-run2.json` · `fettle-bench roundtrip --corpus corpus --samples corpus/3mf-samples --json docs/benchmarks/phase1-roundtrip-run2.json` · `python3 scripts/check-bench-regression.py docs/benchmarks/phase1-run2.json docs/benchmarks/phase0-run2.json` · `scripts/fuzz-smoke.sh` · `scripts/fetch-3mf-samples.sh`.
- **Independent verification** (`@application-tester`): `tools/verify/` — `check_3mf.py`, `roundtrip_p1.py`, `p1a_check.py`, `hostile_p1.py`, `phase1_gate_runner.py`, `phase1_reconcile.py`, `check_pairs.py`, `check_mesh.py`, `audit_corpus.py`; evidence in `tools/verify/results/phase1-round2/` and `phase1-round3/`; reports `docs/phase1/findings.md` (Round 2 + Round 3 re-verification).
- **UX review** (`@ux-designer`): `docs/phase1/ux.md` (126 lines) + `docs/phase1/ux-review.md` — **12/12 acceptance checks PASS** on the shipped CLI.
- **Docs:** `docs/phase1/{CHARTER,STATUS,TEAM_LOG,research}.md`, `docs/benchmarks/phase1-{run1,run2,roundtrip-run1,roundtrip-run2,fuzz-run1}.md/.json/.txt`.

## Gate criterion P1-A — IO completeness and round-trip

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Corpus round-trip (540 corpus + 60 pair inputs; triangle equal, volume ≤1e-4, max rel Δ 5.40e-7) | 600/600 (100.0%) | 100% | PASS |
| Independent round-trip pairs (STL/OBJ/PLY/3MF exports) + pair-input conversions | 140/140 + 120/120 | 100% | PASS |
| Real 3MF samples imported: independent XML instanced triangle count matches Fettle | 10/10 | 10/10 | PASS |
| 3MF written by Fettle: strict-OPC valid / bbox / colours | 10/10 / 10/10 / 10/10 | 10/10 | PASS |
| 3MF samples write→read round-trip | 10/10 (vol Δ ≤1.23e-11) | 10/10 | PASS |

Real 3MF sample triangle counts (independent XML): 6,920 · 5,596 · 192 · 816 · 27,976 · 72,586 · 256,568 · 72 · 12 · 225,154. Multi-item 3MFs merge build items with transforms applied (`Note: 3MF contained K build items; merged into 1 mesh with transforms applied.`); colours counted; production metadata ignored by design (BRIEF: geometry + colours only).

## Gate criterion P1-B — Headless end-to-end pipeline

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Generated defect cases through `fettle repair` → merge + subtract with anchor → STL + 3MF strict | **310/310 (100.0%)** | ≥90% (≥279) | PASS |
| Sub-checks: repair STL / repair 3MF / merge STL / merge 3MF / subtract STL / subtract 3MF / report consistent | 310/310 each | — | PASS |

Pipeline definition: for each of the 310 generated cases, `fettle repair` writes STL and 3MF; strict (D5) re-read + volume sanity; `fettle combine --op merge` and `--op subtract` with a deterministic anchor cube (AABB centre, side = min(10, 0.5×max extent)); both outputs strict-checked; report JSON consistent with the artifact. CLI: `fettle repair|combine|convert`, `--json` → `fettle.repair-report/1` / `fettle.convert-report/1`, `--help/-h/--version`, exit codes 0/1/2.

## Gate criterion P1-C — Performance

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Independent external CLI timing — median @ ~2M tris | **5346.7 ms** (1,997,568 tris) | ≤10,000 ms | PASS |
| Independent external timing — median @ ~1M tris | 2507.1 ms (1,002,252 tris) | ≤5,000 ms | PASS |
| Independent external timing — median @ ~5M tris | 14317.6 ms (4,992,300 tris) | ≤30,000 ms | PASS |
| Engineer library-path run 2 medians (corroborating) | 100k 130.5 · 1M 1654.8 · 2M 3373.4 · 5M 9081.4 ms | same gates | PASS |

Protocol (D7): STL read + repair + write, single-threaded, 1 warm-up + 5 timed reps, median; meshes = deterministic subdivided grid cubes at 99,372 / 1,002,252 / 1,997,568 / 4,992,300 triangles; environment recorded in JSON. **Method note:** independent timing drives the `fettle` CLI path (includes thin-wall scan + report overhead); the bench's `perf` bucket measures the library path (`read_mesh_ex` + `repair_with_options`). Both pass with ≥1.9× margin; the ~50% gap is method, documented in run 2.

## Gate criterion P1-D — Repair completeness and Phase 0 carry-overs

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| G1 repair (strict exported artifact, generated) / volume error | 310/310 (100.0%) / 310/310 | ≥90% / ≤1% | PASS |
| Real Thingi10K strict watertight (37825 fixed; volume 30337.782) | **200/200 (100.0%)** | INFO | INFO |
| Controls unchanged / detection / wrong-scale | 30/30 · 310/310 · 5/5 | 100% / ≥95% / 100% | PASS |
| Report/artifact mismatches; Result-line vs JSON; D9 arithmetic | 0/540 · 0 · 0 | 0 | PASS |
| Zero-count `Fixed:` clauses / pluralization / pre `inverted_shells` | **0** (was 27) / 0 / 0 | 0 | PASS |
| `real_39160` (residual self-intersection) | `Partially repaired — 4 found, 3 fixed, 1 remaining (self-intersection). Mesh is watertight but not cleanly printable.` JSON `post.self_intersections=1`, `watertight=true` | honest report | PASS |
| Wall thickness (0.4 mm plate vs 0.8 mm threshold; 0/30 control warnings; `--thickness`) | flagged / silent / works | as specified | PASS |
| Simplify (99,372 → 12 tris, −99.99%, vol err 7.3e-14, strict watertight; impossible target rejected exit 1) | pass | ≥50% / ≤1% / watertight | PASS |

Statuses across the 540 repair-bench files: clean 107 · repaired 276 · flagged 25 · checked 131 · partially_repaired 1. D9: advisory entries (thin walls, disconnected pieces) live in `issues[]`, count in `result.warnings`, and are excluded from `issues_found`/`fixed`/`remaining`.

## Gate criterion P1-E — Hardening and CI

| Metric | Measured | Threshold | Result |
|---|---|---|---|
| Fuzz targets STL / OBJ / PLY / 3MF — smoke 20,000 execs each | 4 × 20,000, **0 crashes** (engineer and tester runs) | ≥60 s or 20k execs, 0 crashes | PASS |
| Hostile inputs (zip bomb, traversal, malformed XML, truncated zip, absurd counts, PLY/OBJ garbage) | all charter-listed attacks: clean errors, no panic/hang/timeout/OOM/escape | clean errors | PASS |
| Missing `[Content_Types].xml` / `_rels/.rels` 3MF | tolerated with `3mf_package_incomplete` note (D13) | documented | PASS |
| CI: fmt / clippy -D warnings / tests (49) / mutation smoke / xtask layers | all exit 0 | green | PASS |
| `check-bench-regression.py` vs `phase0-run2.json` (offline synthetic + CI dry-run) | PASS | no regression | PASS |
| 3MF hostile extra fixtures (2 OPC-incomplete) | tolerated, documented | — | PASS |

## Failure analysis

| Round | Finding | Resolution |
|---|---|---|
| 1 → 2 (tester) | **P1-D FAIL narrow:** 27/540 files printed zero-count sub-clauses (`removed 0 fin/excess triangles`) | Fixed in `c559adf`; scan 0/540; `corpus_scan` test added |
| 1 → 2 (tester) | `real_39160`: human said "NOT watertight" while JSON `watertight=true`, `post.self_intersections=0` | D10 copy + `post` recomputed from re-read artifact (`post.self_intersections=1`) |
| 1 → 2 (tester) | Incomplete 3MF (no Content_Types/rels) accepted silently | D13: accepted with Note + `3mf_package_incomplete` |
| 1 → 2 (UX) | **9/12:** 39160 false "NOT watertight"; flipped-normal count/label mismatch (3 problems vs 1 face); IO errors leak `io error:`/`(os error N)` | D10/D11/D12 fixed; UX re-review **12/12** |
| 1 → 2 (UX) | Advisory `unchanged` entries counted in `issues_found` (`Checked — 1 found, 0 fixed, 0 remaining`) | D9: `warnings` separate; arithmetic holds |
| 2 → 3 (tester) | Perf magnitude delta (CLI 5346.7 ms vs library 3373.4 ms) | Both pass; method documented in run 2 |
| Residuals (non-blocking) | run2 JSON `commit` field `c1a85a9` (pre-fix capture, noted in md); `fettle convert --json` lacks `notes[]` for 3MF import notes; 1-triangle incomplete-3MF hostile fixture reports found=1/fixed=1/remaining=0 with kernel warning uncounted; "Could not repair" full path has no live corpus fixture (template verified in source); human volume-change rounding 1 decimal vs JSON 2 | Phase 2 cleanup list |

Round-2 → Round-3 closure: 0 gate-affecting discrepancies remain; tester: "Final independent verdicts at HEAD c559adf: P1-A PASS, P1-B PASS, P1-C PASS, P1-D PASS, P1-E PASS. No gate claim is UNVERIFIED."

## Honesty controls

- Phase 0 controls unchanged 30/30; detection 310/310; wrong-unit 5/5 flagged, not rescaled.
- Report/artifact consistency: 0 mismatches across 540 files; no "Repaired" with issues remaining; `Could not repair` prints when watertight is false; `Mesh is watertight but not cleanly printable.` when watertight true with remaining issues.
- Process: the engineer's Round 1 claims (round-trip 540, report fixes, "0 zero-count") were partly overstated — the independent tester found 27 zero-count sub-clauses and the 39160 JSON inconsistency and UX found 3 copy defects; all fixed and independently re-verified.

## Deviations and threats to validity

- **3MF samples:** 10 files from BambuStudio/PrusaSlicer/OrcaSlicer repos (repo licences vary, some copyleft) — used locally, gitignored, provenance in `corpus/3mf-samples/manifest.json`; they are slicer calibration/test files, not a random sample of the 3MF ecosystem.
- **3MF fidelity scope:** geometry + colour palette + build transforms; per-triangle colour-assignment fidelity is not independently asserted beyond palette preservation (10/10); production metadata ignored by design.
- **Corpus:** synthetic-heavy (310 injected defects) + 200 Thingi10K `is solid` models; same notes as Phase 0.
- **Perf:** two measurement paths (library vs CLI) differ by ~50%; both pass; single machine (i7-8700K), single-threaded.
- **Simplify:** tested on the icosphere/real-model fixtures used by the engineer + tester (≥50% reduction, ≤1% volume, strict watertight); a general quality guarantee for arbitrary decimation targets is not claimed (impossible targets rejected honestly).
- **Wall thickness:** raycast-based approximation; threshold default 0.8 mm; flags, never blocks.
- **Phase 0 carry-over trade-off:** bowtie separation offset (~1e-4 × bbox diagonal; volume change ≤0.011%) unchanged.

## Decision

**PASS — proceed to Phase 2 (Modeling core) per `PLAN.md`.**

Phase 1 exits with: PLY + 3MF (read/write, colours, build items) with hostile-input guards; a headless `fettle` CLI (`repair`, `combine`, `convert`) with the accepted report vocabulary; real model repair at 200/200 and generated at 310/310; 2M-triangle end-to-end perf at 5.3 s (CLI) / 3.4 s (library); wall-thickness and simplify; fuzz targets + smoke; CI bench regression gate; and a full independent verification trail.

Carry into Phase 2 (from residuals + PLAN): `convert --json` notes array; clean `Could not repair` fixture; kernel-warning counting on tiny degenerate hostile inputs; run2 JSON commit metadata; then Phase 2 scope — scene model, command system (everything-is-a-command), primitives, boolean/cut/hollow/text/settle operations, `.fettle` project format, scripted headless workflow test.
