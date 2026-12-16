# Phase 1 — Independent Verification Findings (Round 2)

Author: @application-tester. Verified at **HEAD c1a85a9** (clean tree except
coordinator TEAM_LOG). All numbers below were re-derived with our own tools
(`check_3mf.py`, `check_mesh.py`, `roundtrip_p1.py`, `hostile_p1.py`,
`phase1_gate_runner.py`, `phase1_reconcile.py`, rebuilt `repairedump`); the
engineer's bench JSON was treated as claims only. Evidence:
`tools/verify/results/phase1-round2/`.

## Verdicts per gate

| Gate | Independent result | Threshold | Verdict |
|---|---|---|---|
| **P1-A IO** | 10/10 real 3MF: independent XML instanced counts match expected 10/10 (6,920 / 5,596 / 192 / 816 / 27,976 / 72,586 / 256,568 / 72 / 12 / 225,154) and Fettle `convert` input counts match 10/10; exported 3MF strict-OPC valid 10/10, bbox (transform-applied) 10/10, unique colours preserved 10/10; independent round-trip 140/140 export pairs across STL/OBJ/PLY/3MF (30 originals ×4 + 10 samples ×2) and 120/120 pair-input conversions (60 pair inputs × STL+3MF); eng `fettle-bench roundtrip` rerun 540/540 + samples 10/10 | — | **PASS** |
| **P1-B E2E** | Independent full pipeline over 310 generated defect cases via `fettle` CLI (our overlapping anchor cube: AABB centre, side `min(10, 0.5×max extent)`, subtract model−anchor): **310/310 (100%)**; repair STL/3MF, merge STL/3MF, subtract STL/3MF strict + volume sanity all 310/310; report/artifact consistency 310/310; 3MF all strict-OPC valid | ≥90% (≥279/310) | **PASS** |
| **P1-C Perf** | External wall-clock D7 (warm-up + 5 reps, jobs=1, CLI repair STL→STL): 2M (1,997,568 tris) median **5346.7 ms**; 1M (1,002,252) **2507.1 ms**; 5M (4,992,300) **14317.6 ms** — all pass; hardware i7-8700K 6C/12T, 15.3 GiB, Linux 7.3.8, rustc 1.100.1, HEAD c1a85a9 | 2M ≤10,000 ms; 1M ≤5,000; 5M ≤30,000 | **PASS** |
| **P1-D Carry-overs** | G1 310/310 + volume 310/310; real **200/200** strict watertight (`37825` fixed, volume 30337.782); controls 30/30 unchanged (max vol Δ 3.44e-8, area Δ 2.17e-8); detection 310/310; wrong-unit 5/5; report/artifact mismatches **0/540**; Result-line vs JSON 0 mismatches; pluralization 0 violations; pre `inverted_shells` aligned 0 mismatches; `real_39160` honest partially_repaired 1 remaining self-intersection; thin-wall thin flagged / thick clean / 0/30 controls / `--thickness` works; simplify 99,372→12 tris (−99.99%), vol rel err 7.3e-14, strict watertight. **But D3 zero-count Fixed sub-item: 27/540 files** still print `(removed 0 fin/excess triangles)` inside a Fixed line | D3 requires 0 zero-count Fixed lines | **FAIL (narrow: wording D3 only)** |
| **P1-E Hardening/CI** | Fuzz targets 4 exist (stl/obj/ply/3mf), build and ran via `scripts/fuzz-smoke.sh` ourselves: 4×20,000 execs, 0 crashes, exit 0; CI local: fmt 0, clippy -D warnings 0, `cargo test --workspace` 0, mutation_smoke 0, xtask layers 0; `check-bench-regression.py` PASS on phase1-run1 and fresh CI dry-run (`fettle-bench all --reps 3 --e2e` + regression PASS); hostile suite: all charter-listed attacks clean errors (zip bombs, traversal, malformed XML, truncated zip, absurd index, PLY/OBJ), no panic/timeout/signal/OOM/escape; 2 extra OPC-incomplete fixtures tolerated cleanly (see defects) | all listed features; 0 crashes | **PASS** (with 2 tolerance notes) |

**Overall: Phase 1 gate PASS on P1-A/B/C/E; P1-D fails only the D3 zero-count
Fixed wording sub-check (functional carry-overs all pass).** Coordinator to
rule whether the 27 wording lines require a fix commit (recommended quick fix).

## Claim vs independent discrepancies (5)

1. **P1-D / D3 (blocker for P1-D only): zero-count Fixed sub-clauses remain in
   27/540 files.** `duplicate_shell_001..025` and `mixed_002`, `mixed_007`
   print: `Fixed: resolved 18 non-manifold edges (removed 0 fin/excess
   triangles).` Engineer claim "zero-count Fixed lines suppressed" is false as
   written (whole-line zero statements are gone; parenthetical zero counts
   remain). Evidence: `repair_gate_cli.json` → `zero_count_fixed_lines`.
2. **P1-D honesty JSON field inconsistency on `real_39160`:** human Result is
   `Partially repaired — 4 found, 3 fixed, 1 remaining. Mesh is NOT
   watertight.` and issue `self_intersections` is `blocking/unfixed`, but JSON
   `result.watertight` is `true` and `post.self_intersections` is `0` (post is
   in-memory, not re-read artifact). Status/remaining are honest and match our
   consistency rules; JSON watertight/`post` fields contradict the verdict.
   Evidence: `repair_gate_cli.json` spotlights.
3. **P1-E hostile tolerance:** 2/17 fixtures (`missing_content_types.3mf`,
   `missing_rels.3mf`) are accepted with exit 0 and valid output (tolerant
   fallback to `3D/3dmodel.model`) instead of clean rejection; our testplan
   expected exit 2 for OPC-incomplete packages. No panic/hang/OOM/escape; all
   charter-named hostile inputs rejected cleanly. Evidence: `hostile_check.json`.
4. **P1-C perf magnitude:** our external CLI medians are +50.6% / +53.0% /
   +57.7% vs run1 claims (2M 5346.7 vs 3549.7 ms; 1M 2507.1 vs 1638.5; 5M
   14317.6 vs 9057.1). Re-running engineer's bench CI dry-run reproduced
   3280.6 / 1565.6 / 8819.4 ms, so the delta is method (real CLI repair path
   incl. default thin-wall/report work or machine state) not a regression;
   absolute gate thresholds pass with ≥1.9× margin. Evidence:
   `perf_timing.json`, `ci_bench.json`.
5. **P1-A denominator/reporting:** engineer `roundtrip` reports 540/540
   (310 defects + 30 controls + 200 real), excluding the 60 pair inputs;
   testplan §P1-A denominator is 600. We independently converted/compared all
   60 pair inputs (120 pairs across STL+3MF) with 120/120 pass, so coverage is
   effectively complete; fix the harness denominator/report wording.

## Ranked defects

1. **Wording (P1-D, minor but gate-listed):** 27 human reports contain
   zero-count parenthetical action fragments (`removed 0 fin/excess
   triangles`) in a `Fixed:` line. Fix message construction to omit the
   zero-count clause. Files: `corpus/generated/cases/duplicate_shell_001..025.stl`,
   `mixed_002/007`.
2. **Honesty JSON consistency (P1-D, minor):** `real_39160` JSON
   `result.watertight=true` / `post.self_intersections=0` while human Result
   says `Mesh is NOT watertight` and a blocking self-intersection is unfixed.
   Align JSON watertight with the human honesty rule and make `post` reflect
   the re-read artifact.
3. **Hostile tolerance (P1-E, minor/by design?):** 3MF missing
   `[Content_Types].xml` or `_rels/.rels` accepted via fallback; consider
   warning (`warning: package missing ...`) or decide tolerant import is
   intentional and update UX/testplan. Security cases (bomb/traversal/absurd)
   all clean.
4. **UX vocabulary gap (minor):** new status `checked` (advisory-only warnings:
   disconnected pieces, thin walls) is used in JSON/Result lines but is not
   documented in `docs/phase1/ux.md` status vocabulary.
5. **Perf method transparency (minor):** document that CLI repair (default
   thickness check + full report) is ~50% slower than bench's library-path
   perf timing; both pass gate thresholds.

## Verified details

* **P1-A**: `p1a.json` — 10/10 counts, 10/10 Fettle-input match, 10/10
  strict-OPC output, 10/10 bbox, 10/10 colours (unique normalized palette,
  e.g. Bambu flowrate #F6F6F3 16→1 dedup; preserved 1/1); roundtrip 140/140
  (40 STL, 30 OBJ, 30 PLY, 40 3MF pairs), 0 failures; pair inputs 120/120.
  `bench_roundtrip_rerun.json` 540/540 + 10/10 samples.
* **P1-B**: `e2e_gate.json` — 310/310; per-case checks: repair STL, 3MF,
  merge STL/3MF, subtract STL/3MF, volume sanity, report consistency all true;
  3MF artifacts strict-OPC valid; anchor definition in `plan`.
* **P1-C**: `perf_timing.json` — external wall-clock, 1 warm-up + 5 reps,
  deterministic grid cubes N=408/289/645; artifact header/size match input
  triangle counts; hardware recorded. Engineer CI dry-run (`ci_bench.json`,
  reps=3): 1M 1565.6, 2M 3280.6, 5M 8819.4 ms; `check-bench-regression.py`
  RESULT: PASS.
* **P1-D**: `repair_gate_cli.json` — 540 cases via CLI; G1 310/310
  (strict+volume), real 200/200, controls 30/30, detection 310/310,
  wrong-unit 5/5, report mismatches 0, Result-line mismatches 0, pluralization
  0, inverted_shells 0; statuses clean 107 / repaired 276 / flagged 25 /
  checked 131 / partially_repaired 1; spotlights 37825 fixed, 39160 partial
  1 remaining. `p1d_extra.json` — thin/thick/threshold rows all correct,
  0/30 control thin-wall warnings, simplify gate_pass true.
* **P1-E**: `ci_checks.json` — fmt/layers/test/mutation/clippy all exit 0;
  `fuzz_smoke.txt` — 4 targets × 20,000 runs, 0 crashes; `hostile_check.json`
  — 15/17 expected, 2 tolerant accepts, 0 panic/timeout/signal/escape;
  `cli_data_check.json` — 13/13 CLI contract checks (help/version/noargs/
  unknown/zero-triangle/unsupported/missing -o/repair clean JSON/merge/
  intersect/subtract/convert schema/3MF notes+colours) pass;
  `pairs.json` — independent 30/30 pairs both valid, merge 30/30, subtract
  30/30.

## Open questions for @software-engineer / coordinator

1. Fix the two wording/JSON issues (`removed 0` parenthetical; 39160 JSON
   `watertight`/`post.self_intersections`) in a small commit? If not, confirm
   coordinator accepts P1-D as PASS with documented exception.
2. Is tolerant import of 3MF missing `[Content_Types].xml`/`_rels/.rels`
   intentional? Either emit a warning or document in UX/testplan; our strict
   validator still rejects such packages for P1-A A3 Fettle-written outputs.
3. Confirm `checked` status JSON vocabulary (advisory-only warnings) is added
   to `docs/phase1/ux.md`.
4. Round-trip harness denominator: include the 60 pair inputs (600 total) or
   state 540 corpus + pairs separately in final report.
5. Perf reporting: clarify that `fettle-bench perf` times the library repair
   path (3,281 ms @2M rerun) while the user-facing `fettle repair` CLI
   (thin-wall check + report) took 5,347 ms median externally — both pass.

---

# Round 3 re-verification (HEAD c559adf, fix round D9–D13)

Re-verified after `c559adf fix(phase1): D9-D13 report honesty + IO copy fixes,
round-trip 600, bench run 2`. Round 2 findings are preserved above. Evidence:
`tools/verify/results/phase1-round3/`. Selftest 33/33; audit digest unchanged
`c0a2c81a…`; tools rebuilt against c559adf.

## Final verdicts — all gates PASS

| Gate | Independent result (Round 3) | Verdict |
|---|---|---|
| **P1-A IO** | 10/10 real 3MF independent counts/Fettle counts/strict OPC/bbox/colours; 140/140 independent round-trip export pairs across STL/OBJ/PLY/3MF; engineer roundtrip rerun **600/600** (540 + 60 pair inputs) + samples 10/10, max vol delta 5.40e-7, 0 failures | **PASS** |
| **P1-B E2E** | Independent full 310-case CLI pipeline (our overlapping anchor): **310/310 (100%)**, all sub-checks true, report consistency 310/310 | **PASS** |
| **P1-C Perf** | Thresholds verified independently in Round 2: 2M 5346.7 ms ≤10 s, 1M 2507.1 ≤5 s, 5M 14317.6 ≤30 s (external CLI; run2 library-path claims 1654.8/3373.4/9081.4 ms acknowledged, source confirms `read_mesh_ex`+`repair_with_options` in-process path; both pass) | **PASS** |
| **P1-D Carry-overs** | G1 **310/310** + volume 310/310; real **200/200** strict (`37825` fixed); controls **30/30** unchanged; detection **310/310**; wrong-unit **5/5**; report/artifact mismatches **0/540**; Result-line mismatches **0**; D9 arithmetic **0 mismatches** across 540; zero-count Fixed lines **0** (was 27); pluralization 0; pre `inverted_shells` 0 mismatches; `39160`: `Partially repaired — 4 found, 3 fixed, 1 remaining (self-intersection). Mesh is watertight but not cleanly printable.`, JSON status partially_repaired/watertight true/found 4/fixed 3/remaining 1/warnings 0/post self_intersections 1 (checked true); `flipped_face_001`: `Found 1 flipped face (warning)` / `Fixed: reoriented 1 face.` / `Result: Repaired — 1 found, 1 fixed, 0 remaining.` (detail inconsistent_edges=3); thin plate `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.` JSON warnings 1/found 0/fixed 0/remaining 0/status checked/exit 0, advisory entries excluded, thick/threshold/0-of-30 controls pass; simplify pass (99,372→12 tris, vol err 7e-14, strict watertight); IO error copy verified (missing file, missing output folder, corrupt STL all exit 2 with plain copy); incomplete-3MF repair JSON note `3mf_package_incomplete` + human Note + singular `1 colour`; pairs 30/30 both valid | **PASS** |
| **P1-E Hardening/CI** | Fuzz smoke 4 targets × 20,000 execs, 0 crashes, exit 0; `cargo fmt --all --check`, clippy `-D warnings`, `cargo test --workspace` (all green), `cargo xtask layers` all exit 0; `check-bench-regression.py phase1-run2.json phase0-run2.json` RESULT: PASS; CI dry-run Round 2 PASS; hostile security attacks unchanged clean (no panic/hang/OOM/escape) | **PASS** |

**No gate claim is UNVERIFIED.** All five Phase 1 gates pass on independent
verification; Round 2 defects D9–D13 are confirmed fixed.

## Round 2 → Round 3 discrepancy resolution

- **Zero-count Fixed sub-clauses (was 27/540): FIXED** — reconcile
  `zero_count_fixed_lines: []`; `duplicate_shell_001` now prints `Fixed:
  resolved 18 non-manifold edges.` (0 zero-count clauses across 395 Fixed
  lines).
- **D9 thin-wall arithmetic: FIXED** — `checked` results exclude advisory
  `unchanged` entries: JSON warnings 1 / issues_found 0 / issues_fixed 0 /
  issues_remaining 0; human `Checked — 1 warning, 0 issues to fix.`;
  arithmetic verified on all 540 corpus records (0 mismatches).
- **D10 `39160`: FIXED** — human/JSON consistent (watertight true but not
  cleanly printable; 1 remaining self-intersection; `post.self_intersections`
  1 with `_checked: true`).
- **D11 flipped face: FIXED** — warning wording + detail `inconsistent_edges=3`.
- **D12 IO error copy: FIXED** — `no such file...`, `the folder does not
  exist...`, `(truncated or corrupt)` all verified exit 2.
- **D13 incomplete 3MF: FIXED (with one note)** — human Note + repair JSON
  `notes[0].code == "3mf_package_incomplete"` verified on missing-CT and
  missing-rels fixtures; singular `1 colour` verified. Residual: the
  `convert` JSON (`fettle.convert-report/1`) does not carry a `notes` array
  (only stdout Note); repair JSON does. Also repairing the 1-triangle
  incomplete-3MF hostile fixture yields `partially_repaired` with
  found=1/fixed=1/remaining=0 and a kernel-rejected warning not counted in
  `warnings` (adversarial edge; no gate effect).

## Remaining residuals / notes (non-blocking)

1. `docs/benchmarks/phase1-run2.json` records `commit: "c1a85a9"` rather than
   the fix commit `c559adf` (bench binary/working tree included fixes; update
   metadata or note in run2 md). Perf path in bench source is library
   `read_mesh_ex`+`repair_with_options` (confirmed), explaining the ~50%
   magnitude delta vs our external `fettle repair` CLI timings (both pass).
2. `fettle convert --json` lacks the `notes` array for 3MF import notes
   (`3mf_package_incomplete`, colours); present in `fettle repair` JSON and on
   stdout. Document or add to convert schema.
3. `checked` status (advisory-only warnings) is now exercised across 131
   corpus outputs + thin-wall fixtures; ensure it is documented in
   `docs/phase1/ux.md` (Round 2 open item likely already addressed in
   ux-review).
4. Incomplete-3MF hostile package is still accepted tolerantly by design
   (now with explicit Note/note code), consistent with D13.

## Round 3 evidence files

- `tools/verify/results/phase1-round3/selftest.txt` — 33/33 checks
- `tools/verify/results/phase1-round3/tool_hashes.txt` — tool SHA-256s
- `tools/verify/results/phase1-round3/repair_gate_cli.json/.log` — 540-file
  reconcile: G1 310/310, real 200/200, controls 30/30, detection 310/310,
  wrong-unit 5/5, report/result/arithmetic mismatches 0, zero-count Fixed 0
- `tools/verify/results/phase1-round3/e2e_gate.json/.log` — P1-B 310/310
- `tools/verify/results/phase1-round3/pairs.json` — 30/30 pairs valid
- `tools/verify/results/phase1-round3/p1a.json` — 10/10 real 3MF + 140/140
  independent round-trip pairs
- `tools/verify/results/phase1-round3/bench_roundtrip_rerun.json` — 600/600
  + samples 10/10
- `tools/verify/results/phase1-round3/affected_checks.json` — 39160,
  flipped_face_001, thin_plate, duplicate_shell_001, IO errors, incomplete-3MF
  note/JSON fields
- `tools/verify/results/phase1-round3/ci_checks.json` — fmt/clippy/test/
  layers/regression all exit 0
- `tools/verify/results/phase1-round3/fuzz_smoke.txt` — 4×20,000 execs, 0
  crashes
