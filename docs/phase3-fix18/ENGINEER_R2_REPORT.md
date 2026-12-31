# phase3-fix18 — Engineer R2 report: Route A/C1 repair reuse + bench diagnostics (CI-BENCH-1)

STATUS: DONE — Route A/C1 implemented, full clean-worktree bench PASS, all gates green.

This is a separate report (`ENGINEER_R2_REPORT.md`); R1 remains in
`ENGINEER_REPORT.md`.

## SUMMARY
- **Repair (Route A/C1, `69c9661`):** `repair_with_control_impl` now tracks an
  explicit `mesh_dirty` flag set only when a repair pass actually mutates the
  welded mesh. When `mesh_dirty == false`, post diagnostics are cloned from
  `pre` (`repair_post_diagnostics`) instead of re-running
  `diagnose_welded_polled`; the existing post-owned overrides are always
  applied (`input_vertices = mesh.positions.len()`, `loose_vertices = 0`).
  Changed meshes still recompute post exactly as before. Honesty is unchanged:
  `check_self_intersections`, the 2,000,000-triangle bound, pre check/count,
  `self_intersections_checked`, notes, blocking wording, issues and watertight
  logic are untouched. `geometry_changed = !actions.is_empty()` report
  semantics are untouched.
- **Bench (`0f44e4c`):** fixed the `--skip-perf` / `all` verdict hole via a
  unit-tested `aggregate_all_gates` (`g2 None` = not required, `g2 Some(false)`
  still fails; absent `--e2e` remains optional); output now says
  `G2 Perf NOT RUN / not required (--skip-perf)`. Added
  `scripts/bench-ci-summary.py` with `--selftest` and wired it into the CI
  bench step with step-summary markdown + `::notice::` / `::error::`
  annotations, preserving the bench exit code.
- **Verification at commit `0f44e4c` in a clean scratch worktree:** full
  `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` -> **exit 0,
  VERDICT: PASS**, G1/G2/G3/G4/P1-B all PASS, wall 91.1 s; `check-bench-regression.py`
  -> **PASS**. G2 p50: 100k 296.0 ms, **1M 3,546.5 ms (29.1% under 5,000)**,
  **2M 7,268.9 ms (27.3% under 10,000)**, 5M 7,946.2 ms. No threshold,
  regression-script, corpus/perf-input or benchmark-doc changes.

## FILES / COMMITS
- `69c9661 fix(repair): reuse pre diagnostic on unchanged mesh (CI-BENCH-1)`
  - `crates/repair/src/lib.rs` — `mesh_dirty` at all 13 mutating sites,
    `repair_post_diagnostics` helper, post reuse, 5 unit tests.
- `0f44e4c ci(bench): gate summary annotations + skip-perf verdict semantics (CI-BENCH-1)`
  - `crates/bench/src/main.rs` — `aggregate_all_gates`, skip-perf wording, gate
    aggregation unit test.
  - `scripts/bench-ci-summary.py` — stdlib GitHub summary/annotation helper with
    `--selftest` (executable, SPDX header).
  - `.github/workflows/ci.yml` — helper selftest step + bench run wiring
    (`2>&1 | tee bench-ci.log`, `PIPESTATUS[0]`, summary helper, exit preserved).
- `docs/phase3-fix18/ENGINEER_R2_REPORT.md` — this report (separate docs commit).

## RULING COMPLIANCE
- **Q1 Route A/C1 approved — followed:** no Route B; no changes to
  `crates/bench` thresholds, `scripts/check-bench-regression.py`
  tolerance/baseline, `docs/benchmarks/*`, corpus/perf inputs, CLI/app/geom
  production code or dependencies. Only `crates/repair/src/lib.rs` +
  bench diagnostics/CI surface per D-F18-5.
- **Q2 explicit `mesh_dirty` flag — implemented:** initialized `false` after
  pre-diagnose; set `true` only at real mutation points:
  - seam splice applied (`mesh = seam_out.mesh`)
  - tolerance weld (`merged > 0`)
  - degenerate removal (`removed_degen > 0`)
  - duplicate removal (`removed_dup > 0`)
  - non-manifold face removal (`removed_nm > 0`)
  - consistent-orientation flips (`orient.faces_flipped > 0`)
  - dangling-face removal (`removed_dangling > 0`)
  - hole filling (`filled > 0`)
  - bowtie split (`split > 0`)
  - pinch split (`pinch_splits > 0`)
  - post-fill orientation flips (`orient_after.faces_flipped > 0`)
  - shell normalization flips (`norm.shells_flipped > 0`)
  - overlapping-shell merge (`merge_groups > 0`)
  The pre-existing degenerate/duplicate/dangling/nonmanifold passes copy values
  into a new `Vec` even when count 0, but content is identical; `mesh_dirty`
  stays false in that case and the post clone is field-identical.
  `geometry_changed = !actions.is_empty()` remains exactly as before.
- **Post-owned overrides:** `repair_post_diagnostics` applies
  `post.input_vertices = mesh.positions.len()` and `post.loose_vertices = 0`
  on both reuse and recompute paths (R1 verified `input_vertices` is the only
  differing field on clean inputs; new tests pin equality).
- **Honesty invariants D-F18-2:** pre `diagnose_welded_polled` always runs with
  `repair_diagnose_options(opts)` (`check_self_intersections: true`,
  `self_intersection_max_tris = 2_000_000` default). Reuse only skips a
  duplicate diagnosis of the identical unchanged welded mesh; changed meshes
  recompute post; no grid/name special cases; no silent skips; counts/notes/
  blocking wording/issues/watertight unchanged. >2M/unchecked path covered by
  a test with a small option bound.

## TESTS (commands + counts)
- `cargo test -p fettle-repair` -> **96 passed; 0 failed; 0 ignored** (includes
  5 new tests):
  - `reused_clean_post_matches_recomputed_including_checked_path` —
    `serde_json`-serialized post == independently recomputed post; checked=true;
    input_vertices=8, loose=0.
  - `reused_clean_post_matches_recomputed_on_unchecked_bound` — options
    `self_intersection_max_tris=1`: post == recomputed, checked=false, unchecked
    note present.
  - `reused_post_with_loose_input_vertices_matches_recomputed` — loose input
    position action present, pre.loose=1, post.loose=0, post == recomputed.
  - `repair_post_diagnostics_recomputes_when_mesh_dirty` — helper returns exact
    pre clone when clean, and recomputes a mutated mesh (boundary becomes >0)
    when dirty=true.
  - `changed_repairs_recompute_post_instead_of_reusing_pre` — fill (pre boundary
    >0 -> post 0) and orientation (pre inconsistent >0 -> post 0) mutations;
    existing tests cover bowtie, duplicate/fin, merge, seam, thin/deep paths.
- `cargo test -p fettle-geom` -> **17 passed; 0 failed; 0 ignored**.
- `cargo test -p fettle-bench` -> **1 passed; 0 failed; 0 ignored**
  (`gate_aggregation_tests::skip_perf_is_not_required_but_ran_perf_failure_still_fails`).
- `cargo test --workspace` -> **389 passed; 0 failed; 0 ignored**.
- `cargo fmt --all --check` -> clean; `cargo clippy --workspace --all-targets --
  -D warnings` -> exit 0; `python3 scripts/check-license-headers.py` -> PASS
  111/111; `python3 tools/verify/phase4/check_docs.py` -> PASS 27/27.
- CI YAML parsed with PyYAML (`CI_YAML_OK bench_steps=11`; helper selftest/run
  steps present). `scripts/bench-ci-summary.py --selftest` -> PASS (also wired
  as a CI bench step).

## BENCH (clean scratch worktree at `0f44e4c`, Linux)
Commands:
```
git worktree add --detach ~/.hermes/cache/scratch/fettle-fix18/verify 0f44e4c
CARGO_TARGET_DIR=.../verify-target cargo build --release --workspace   # exit 0, 3m28s
CARGO_TARGET_DIR=.../verify-target scripts/gen-defects.sh               # exit 0: 340 cases, 30 pairs
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json
```
Result: **exit 0, wall 91.1 s (91,096 ms)**; coordinator reference wall 2m02s.

```
VERDICT: PASS
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  0/0 (n/a)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     PASS  3546.5 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
  G2 Perf p50 @ 2M tris     PASS  7268.9 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 10000 ms
  G2 Perf p50 @ 5M tris     PASS  7946.2 ms (4992300 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 30000 ms
  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each
  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%
```

| Bucket | tris | baseline R1 own p50 | new p50 | change | margin under gate |
|---|---:|---:|---:|---:|---:|
| 100k | 99,372 | 480.3 ms | **296.0 ms** | -38.4% | 94.1% under 5,000 |
| 1M | 1,002,252 | 5,765.9 ms (coord 5,937.7) | **3,546.5 ms** | -38.5% | **29.1% under 5,000** |
| 2M | 1,997,568 | 11,494.0 ms (coord 11,737.3) | **7,268.9 ms** | -36.8% | **27.3% under 10,000** |
| 5M | 4,992,300 | 8,922.6 ms | **7,946.2 ms** | -10.9% | 73.5% under 30,000 |

- G2 margins meet the ≥20% target for 1M and 2M; 5M improved (no regression);
  100k improved. Perf table warmup/p50/p95: 100k 294.3/296.0/299.6;
  1M 3574.5/3546.5/3769.0; 2M 7436.1/7268.9/7477.3; 5M 8355.3/7946.2/8211.7.
- `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json`
  -> **RESULT: PASS** (generated 310, volume 310, controls 30, detected 310,
  mismatches 0, merge 30, subtract 30, perf 1M 3546.5 ms, 2M 7268.9 ms,
  5M 7946.2 ms, e2e 310/310).
- `--skip-perf` probe: `fettle-bench all --corpus corpus --jobs 1 --reps 3
  --skip-perf --json ci-bench-skip.json` -> **exit 0, VERDICT: PASS**,
  `G2 Perf NOT RUN / not required (--skip-perf)`; JSON `gates.overall_pass=true`,
  `g2_perf_1m/2m/5m=null`. Absent `--e2e` remains optional as before; ran perf
  failure still fails and G3 missing/fail still blocks (unit test).

## DIAGNOSTICS (`scripts/bench-ci-summary.py`)
- Real passing combined log (`bench-ci-real.log` = full `all` stdout+stderr):
  helper exit 0, **1 notice annotation**, step summary markdown written.
  Sample (notice is one line with `%0A`-escaped newlines and `%25` for `%`):
```
::notice title=fettle-bench::VERDICT: PASS (exit 0)%0AGATE CRITERIA%0AG1 Repair watertight PASS 310/310 (100.0%25) threshold >=90%25 ...
... G2 Perf p50 @ 1M tris PASS 3546.5 ms ... threshold <= 5000 ms%0A ... G2 buckets:%0A100k: median 296.0 ms / threshold <= 5000 ms (PASS)%0A1M: median 3546.5 ms / threshold <= 5000 ms (PASS) ...
```
  Step summary starts `### fettle-bench / **VERDICT: PASS** (exit 0) / **GATE
  CRITERIA**` with bullet lines for G1..P1-B and `**G2 buckets**` 100k/1M/2M/5M
  median/threshold/gate.
- Synthetic failing log (`bench-ci-fail.log`: verdict FAIL, G2 1M/2M changed to
  FAIL, helper arg exit=1): helper exit 0, **3 error annotations**:
  - one `::error title=fettle-bench verdict::VERDICT: FAIL (exit 1)%0AGATE
    CRITERIA%0A...` (full gate lines + G2 bucket medians/thresholds, escaped)
  - per failed gate line:
```
::error title=fettle-bench gate::G2 Perf p50 @ 1M tris FAIL 3546.5 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write) threshold <= 5000 ms
::error title=fettle-bench gate::G2 Perf p50 @ 2M tris FAIL 7268.9 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write) threshold <= 10000 ms
```
  Summary file has `**VERDICT: FAIL** (exit 1)` with the same gate/bucket lines.
- Security/robustness: stdlib only, log read capped at 8 MiB, strict regex
  extraction of VERDICT/GATE CRITERIA/perf rows, control/whitespace collapsed,
  line length capped 240, markdown backticks neutralized, annotation `%`/CR/LF
  escaped, no eval/shell/HTML construction, no log dumping. `--selftest` covers
  pass/fail/hostile `%0A::error` injection/missing-log cases. CI wiring runs
  bench with `set +e`, captures `PIPESTATUS[0]`, always summarizes, keeps the
  bench exit code (helper failure only escalates when bench was 0).
  Raw artifacts: `~/.hermes/cache/scratch/fettle-fix18/{verify_bench_all.out,
  verify_bench_all.err, pass.annotations, fail.annotations, step-summary-real.md,
  step-summary-fail.md}`.

## REGRESSIONS / DEVIATIONS
- No quality-gate regression: G1 310/310, G3 merge/subtract 30/30, G4 30/30 +
  310/310 + 5/5, P1-B e2e 310/310, artifact consistency 0 mismatches; regression
  script PASS.
- Deviation from R1 prototype numbers (3,354.3 / 6,794.5 ms) to full corpus
  clean-worktree run (3,546.5 / 7,268.9 ms): slightly slower full-run host/load
  variance (~5–7%) but still **29.1% / 27.3% under thresholds**, above the 20%
  target; 1M/2M improved ~38% vs baseline.
- Added `scripts/bench-ci-summary.py` (new file, executable, stdlib only) and an
  extra CI helper selftest step per D-F18-5/D-F18-6; no new dependencies.
- No changes to thresholds, regression script, `docs/benchmarks/*`,
  `scripts/check-bench-regression.py`, corpus/perf inputs, CLI/app/geom code.

## QUESTIONS
- None blocking. Route A/C1 and D-F18-5 semantics are implemented as ruled;
  tester can verify at pin `0f44e4c` (+ report commit).

## NEXT
- Tester CI-BENCH-T3: independent verification at pin — full clean-worktree
  bench, regression script, skip-perf, helper pass/fail annotation checks,
  repair/geom/workspace/honesty fixtures, diff/skip audit.
- Coordinator CI-BENCH-T5: push, watch bench CI job, confirm public annotation
  + step summary and green windows/ubuntu/macos jobs; writer/docs close-out.

## R2b — F18-1 fix (selftest annotation leak)
- `scripts/bench-ci-summary.py`: `run_file(..., emit_annotations=False)` is used by `selftest()`; the selftest path captures its own stdout and asserts no line starts with a workflow command (`::` / `%3A%3A` variants), so `--selftest` never emits a public `::notice::`/`::error::` annotation. Selftest now reports **14 checks** (was 13 + new no-command-stdout guard); output is one line `bench-ci-summary selftest: PASS (14 checks)` (0 `::` lines; before: one leaked `::notice` + PASS = 2 lines).
- Real log-driven path unchanged: on `~/.hermes/cache/scratch/fettle-fix18/logs/coord_bench.stdout` (rc 0) it emits exactly one `::notice title=fettle-bench::…` line with VERDICT + gate lines + G2 medians; on a synthetic FAIL log (rc 1) it emits three `::error` lines (verdict context + per failed G2 gate line). CI selftest step now adds no annotation; only the real bench step annotates.
