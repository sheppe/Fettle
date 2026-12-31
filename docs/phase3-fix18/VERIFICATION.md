# Phase 3.8-fix 11 (phase3-fix18) — independent verification: bench G2 1M/2M regression fix (CI-BENCH-1)

**Status: PASS at code pin `0f44e4c` (pushed head `0dc0f79`, CI run 53024671780 bench job
SUCCESS); F18-1 P2 found in R2 is CLOSED by the R2c delta (`eeb249f`, head `5e26af9`, CI run
53026784926 — see §R2c). 0 open P0/P1/P2.**
Independent, read-only verification of the Route A/C1 fix per `docs/phase3-fix18/PLAN.md`
(D-F18-1…10), `REPRO.md`, `ENGINEER_R2_REPORT.md` and the `TEAM_LOG.md` ruling (Route A/C1;
no threshold changes).

## 0. Pins and environment

| item | value |
|---|---|
| Fix commits | `69c9661` `fix(repair): reuse pre diagnostic on unchanged mesh (CI-BENCH-1)` · `0f44e4c` `ci(bench): gate summary annotations + skip-perf verdict semantics (CI-BENCH-1)` |
| **Code pin** | **`0f44e4c`** (`0f44e4c0a47b8812bf8146ed22d50858f7e85aba`); report `0dc0f79` is docs-only above it; dispatch addendum `6fba6e1`; HEAD at verification `6fba6e1`, tree clean |
| Pre-fix code reference | `32269ef` (parent of `69c9661`); baseline reproduction `11a5b55` (REPRO.md) |
| Clean worktree | `~/.hermes/cache/scratch/fettle-fix18/tester/wt-0f44e4c` (detached `git worktree add --detach … 0f44e4c`) |
| CI run | **53024671780** on `0dc0f79` (head `0dc0f795…`); bench job id **164186103056** |
| Ruled route | Route A / C1 (explicit `mesh_dirty` flag; reuse pre diagnostic when the welded mesh is unchanged; no threshold/baseline/corpus/regression-script changes) |

## 1. Change surface / diff audit

`git diff --stat 32269ef 0f44e4c -- crates scripts docs .github` → exactly four files:

| file | change | verdict |
|---|---|---|
| `crates/repair/src/lib.rs` | +185/−4 (`69c9661`) | `mesh_dirty = false` init after pre; **13** `mesh_dirty = true` sites (seam splice applied, tolerance weld `merged > 0`, degenerate removal, duplicate removal, non-manifold face removal, orientation flips, dangling removal, hole fill, bowtie split, pinch split, post-fill orientation, shell-normalisation flips, overlapping-shell merge — each inside the corresponding `if … { }`); old post block (`diagnose_welded_polled` + `input_vertices` + `loose_vertices` overrides) replaced by `repair_post_diagnostics(mesh, &pre, mesh_dirty, ctl, &diag_opts)`; 5 new unit tests (+144 lines in `mod tests`) |
| `crates/bench/src/main.rs` | +75/−4 (`0f44e4c`) | `aggregate_all_gates(g1, g2: Option<bool>, g3, g4, e2e)`; `--skip-perf` wording `G2 Perf NOT RUN / not required (--skip-perf)`; `skip_perf_is_not_required_but_ran_perf_failure_still_fails` unit test |
| `scripts/bench-ci-summary.py` | new, 309 lines | stdlib helper: `--selftest`; parses bench log; emits one `::notice title=fettle-bench::` on PASS or `::error title=fettle-bench verdict::` + one `::error title=fettle-bench gate::` per FAIL line; markdown step summary; SPDX header |
| `.github/workflows/ci.yml` | +13/−4 | `Self-test bench summary helper` step; bench step `shell: bash`, `set +e`, `… | tee bench-ci.log`, `PIPESTATUS[0]`, helper called on log+rc, summary rc only overrides if bench rc 0, `exit "$bench_rc"` |

No threshold, baseline, corpus or regression-script edits: `git diff 32269ef 0f44e4c --
scripts/check-bench-regression.py docs/benchmarks crates/bench/src/main.rs | grep -E
'^[-+].*(5000|10000|30000|threshold|tolerance|const .*MS)'` → empty; no `Cargo.toml`/`Cargo.lock`
change, no new dependency; `geometry_changed` untouched (0 diff lines); `repair_diagnose_options`
(`check_self_intersections: true`, `self_intersection_max_tris = REPAIR_SELF_INTERSECTION_MAX_TRIS`)
and the Note string untouched. No app/CLI changes.

## 2. Clean-worktree bench at the pin (Route A)

Own run in the clean detached worktree at `0f44e4c` (`CARGO_BUILD_JOBS=4`, scratch logs
`~/.hermes/cache/scratch/fettle-fix18/tester/{probe.log,bench.out,ci-bench.json}`):

- `cargo build --release --workspace` → **exit 0**, 217 s wall (fresh worktree).
- `scripts/gen-defects.sh` → exit 0, `wrote 340 cases (310 defect, 30 controls) and 30 pairs to corpus/generated`.
- `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json`
  → **exit 0, `VERDICT: PASS`, 91 s wall** (JSON `commit: "0f44e4c"`, `schema: fettle.bench-report/1`).

Gate lines (own output):

```
VERDICT: PASS
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  0/0 (n/a)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     PASS  3753.1 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
  G2 Perf p50 @ 2M tris     PASS  7132.4 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 10000 ms
  G2 Perf p50 @ 5M tris     PASS  7918.3 ms (4992300 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 30000 ms
  G3 Booleans (30 pairs)     PASS  merge 30/30 (100.0%), subtract 30/30 (100.0%)  threshold >=80% each
  G4 Honesty                 PASS  controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
  P1-B End-to-end pipeline   PASS  310/310 (100.0%)  threshold >=90%
```

Perf margins (own medians, `perf.results` in ci-bench.json):

| bucket | tris | p50 ms | threshold ms | margin under threshold | Route A target | before fix (`11a5b55`, REPRO) |
|---|---|---|---|---|---|---|
| 100k | 99,372 | 280.2 | 5,000 | 94.4% | — | 474.1 ms |
| **1M** | 1,002,252 | **3,753.1** | 5,000 | **24.9%** | ≤ ~4.0 s ✔ | **5,937.7 FAIL** |
| **2M** | 1,997,568 | **7,132.4** | 10,000 | **28.7%** | ≤ ~8.0 s ✔ | **11,737.3 FAIL** |
| 5M | 4,992,300 | 7,918.3 | 30,000 | 73.6% | not regressed ✔ (8,841.5 before) | 8,841.5 |

- `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json`
  → **exit 0**: `RESULT: PASS` (`perf 1M: 3753.1 ms (baseline 1644.0 ms, tolerance 5000.0 ms)`,
  `perf 2M: 7132.4 ms (threshold 10000 ms)`, `perf 5M: 7918.3 ms (baseline 8989.5 ms,
  tolerance 30000.0 ms)`, `report/artifact consistency mismatches: 0`, `e2e: 310/310 (100.0%)`).
- Engineer's numbers (3,546.5 / 7,268.9) and the coordinator's quick re-check (3,748.9 /
  7,161.0) reproduce within runner variance: 1M 3,546–3,753 ms, 2M 7,132–7,269 ms.

## 3. Regression & hygiene checks at the pin

| check (in the clean worktree at `0f44e4c`) | result |
|---|---|
| `cargo test -p fettle-repair` | **96 passed, 0 failed, 0 ignored** (58 + 8 + 15 + 4 + 1 + 3 + 3 + 4 across its test binaries) |
| `cargo test -p fettle-geom` | **17 passed, 0 failed** (5 + 10 + 2) |
| `cargo test -p fettle-bench` | **1 passed, 0 failed** (`skip_perf_is_not_required_but_ran_perf_failure_still_fails`) |
| `cargo test --workspace` | **389 passed, 0 failed, 0 ignored** (70 `test result:` lines) |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (43.3 s) |
| `python3 scripts/check-license-headers.py` | `RESULT: PASS — 111/111 files with SPDX, 0 missing` (new helper carries SPDX MIT header) |
| `python3 tools/verify/phase4/check_docs.py` | **27/27 PASS** after copying the untracked `corpus/3mf-samples/MANIFEST.md` into the fresh worktree (bare worktree: 26/27 with only `referenced_files_exist` failing on that known untracked-by-design sample manifest — same clean-tree recipe as the release-notes phase; not a repo defect) |

## 4. Honesty invariants (D-F18-2)

- **Static:** `REPAIR_SELF_INTERSECTION_MAX_TRIS: usize = 2_000_000` (`crates/repair/src/lib.rs:45`),
  `repair_diagnose_options` still sets `check_self_intersections: true` (:289), the exact Note
  `Note: self-intersections were not checked for meshes above 2,000,000 triangles.` (:498) — all
  untouched by the diff; the pre diagnose always runs before any reuse decision (the `pre` value
  passed to `repair_post_diagnostics` comes from `diagnose_welded_polled` with those options).
- **New unit tests pinning reuse == recompute** (fettle-repair 96 = 91 + 5): `reused_clean_post_matches_recomputed_including_checked_path`,
  `reused_clean_post_matches_recomputed_on_unchecked_bound` (`self_intersection_max_tris: 1` — the
  >bound unchecked path), `reused_post_with_loose_input_vertices_matches_recomputed`,
  `repair_post_diagnostics_recomputes_when_mesh_dirty`, `changed_repairs_recompute_post_instead_of_reusing_pre`
  (fill path: open pre → closed post). All pass.
- **Owner fixtures at the pin (release `fettle` from the worktree, own runs; scratch `honesty.log`):**
  - **Seam model `DnD_-_Ship_2.stl`** normal repair → exit 0, 2.4 s; `Fixed: resolved 29 self-intersections
    (rebuilt 4 seam zones).` / `Fixed: resolved 12 non-manifold vertices.`; `Result: Repaired — 2
    found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`;
    `result` `{status repaired, triangles 24858, watertight true, volume_mm3 690938.4533740776,
    issues_found 2, issues_fixed 2, issues_remaining 0, warnings 2}`; independent `pair_probe`:
    `pairs.count 0`, `triangles 24858`, `vertices 11781`, shells 3, `strict_watertight true`,
    volume 690,938.453374 — **identical to phase3-fix15's verified clean state**.
  - **Dense `Owlbear_Cub_01_32mm.stl` `--deep`** → **exit 1**, 134.3 s wall (run under concurrent
    test-compile load; deep elapsed 104.3 s); `Result: Partially repaired — 8 found, 7 fixed, 1
    remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin
    walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further
    progress: 1029 self-intersections (blocking) remain.` (includes the `complete_bowtie_splits`
    line `Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).`);
    `result` `{status partially_repaired, triangles 1600010, watertight true, volume_mm3
    4378.051471398857, issues_found 8, issues_fixed 7, issues_remaining 1, warnings 1}`; `deep`
    `{rounds 3, watertight true, elapsed_s 104.345, stopped "no_progress"}`; own `pair_probe`:
    **1,029** pairs (823 distinct faces, uncapped), 1,600,010 tris, **strict_watertight true**,
    **4 shells** — **identical to phase3-fix16's verified final state**.
- **Report field identity pre-fix vs pin** (pre-fix binary = clean-build `r4_pin/fettle` at
  `0253c38`, same code path before `69c9661`; pin binary = worktree `0f44e4c`): on a clean input
  (`corpus/generated/cases/control_001.stl`) and a defective input (`deleted_faces_001.stl`) the
  `--json` reports differ **only** in the `/command` line (binary path + binary name); all fields
  (status, counts, notes, `issues_*`, schema, gate flags) are equal and the output STL bytes are
  **byte-identical** (684 B each). Both exit 0.
- **Not exercised / honest boundary:** the >2,000,000-triangle *unchecked* path was verified by
  unit test `reused_clean_post_matches_recomputed_on_unchecked_bound` + constant/Note audit, not
  by a >2M-triangle CLI artifact in this round (no >2M mesh kept; the 5M bucket is a bench perf
  grid, not a saved STL). `self_intersections_checked` semantics/counts/blocking wording unchanged
  (diff does not touch the disclosure/sentence code; corpus counts unchanged 310/310).

## 5. Bench diagnostics, `--skip-perf` semantics, negative self-tests

- **`--skip-perf`**: `./target/release/fettle-bench all --corpus corpus --jobs 1 --skip-perf --json skip-perf.json`
  → **exit 0**, `VERDICT: PASS`, line `G2 Perf                    NOT RUN / not required (--skip-perf)`
  (own run; wall <1 s since perf is skipped). Unit test `skip_perf_is_not_required_but_ran_perf_failure_still_fails`
  asserts: `(true, None, Some(true), true, None)` pass; `g2 Some(false)` fails; missing `--e2e` optional;
  `g1/g3/g4` false fail.
- **`scripts/bench-ci-summary.py` helper** (own runs, scratch `bench.out` / `bench_fail.log`):
  - real passing bench log, exit 0 → helper exit 0, **one** line:
    `::notice title=fettle-bench::VERDICT: PASS (exit 0)%0AGATE CRITERIA%0AG1 Repair watertight PASS 310/310 (100.0%25) threshold >=90%25 …`
    (single-line, GitHub-escaped `%0A`/`%25`, carries VERDICT + gate lines + G2 medians).
  - synthetic failing log (VERDICT FAIL; 1M `6109.2 ms`, 2M `12177.9 ms` marked FAIL), exit arg 1 →
    helper exit 0 (CI keeps `bench_rc` via `PIPESTATUS`; helper rc only overrides a 0 bench rc), **3**
    lines: `::error title=fettle-bench verdict::VERDICT: FAIL (exit 1)…` plus
    `::error title=fettle-bench gate::G2 Perf p50 @ 1M tris FAIL 6109.2 ms (…) threshold <= 5000 ms`
    and `::error title=fettle-bench gate::G2 Perf p50 @ 2M tris FAIL 12177.9 ms (…) threshold <= 10000 ms`.
  - `python3 scripts/bench-ci-summary.py --selftest` → exit 0, `bench-ci-summary selftest: PASS`
    (13 assertions covering pass/fail/missing-gate malformed log); note: the selftest writes its
    single `::notice title=fettle-bench::` fixture line to stdout — **F18-1**.
- **Negative self-tests (check-bench-regression on mutated `ci-bench.json` copies):**

  | mutation | expected | observed |
  |---|---|---|
  | `repair.g1_generated_pass` 310 → 309 | FAIL non-zero | **rc 1** — `G1/G4 regression: generated pass 309 < required 310 (baseline 310)` |
  | `repair.gate4_honesty` false | FAIL | **rc 1** — `G4 honesty gate FAIL` |
  | one `repaired` record `repair.result.issues_remaining` 0 → 1 | FAIL | **rc 1** — `report/artifact consistency mismatches: 1` |
  | a `watertight: true` record with `artifact.strict_watertight` false | FAIL | **rc 1** — `report/artifact consistency mismatches: 1` |
  | slower perf `1M median_ms` 3753.1 → 6109.2, `2M` → 12177.9 | FAIL (Route A thresholds unchanged) | **rc 1** — `G2 perf FAIL: 1M median 6109.2 ms > 5000 ms`, `G2 perf FAIL: 2M median 12177.9 ms > 10000 ms` (+ regression-tolerance line) |

## 6. CI confirmation — run 53024671780, head `0dc0f79` (contains `0f44e4c`)

Jobs (GitHub API `/actions/runs/53024671780/jobs`, read at verification time):

| job | id | conclusion |
|---|---|---|
| **offline synthetic bench regression gate** | **164186103056** | **SUCCESS** (completed 19:25:38Z) |
| fmt, clippy, test, layers, license (ubuntu-latest) | 164186103415 | success |
| fmt, clippy, test, layers, license (windows-latest) | 164186103383 | success |
| fuzz smoke (6 targets, bounded) | 164186103387 | success |
| fmt, clippy, test, layers, license (macos-latest) | 164186103448 | **queued** at report time — run overall still in progress (not the bench job) |

Bench job steps 1–12 + 23–25 all success (incl. `Self-test bench summary helper`, `Run repair +
pairs + perf + P1-B e2e (3 reps)`, `Regression gate vs Phase 0 baseline`, `Upload bench JSON`).

**Public annotations** (`/check-runs/164186103056/annotations`, read without admin logs):

1. `notice | fettle-bench` — the real gate summary (quoted):
   ```
   VERDICT: PASS (exit 0)
   GATE CRITERIA
   G1 Repair watertight PASS 310/310 (100.0%) threshold >=90% (generated defect cases only)
   volume error <=1% PASS 310/310 (100.0%) ground-truth cases
   real Thingi10K models INFO 0/0 (n/a) (report separately; NOT part of G1)
   G2 Perf p50 @ 1M tris PASS 3612.5 ms (1002252 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write) threshold <= 5000 ms
   G2 Perf p50 @ 2M tris PASS 7239.3 ms (1997568 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write) threshold <= 10000 ms
   G2 Perf p50 @ 5M tris PASS 7804.2 ms (4992300 tris; 3 reps + 1 warm-up, end-to-end STL read+repair+write) threshold <= 30000 ms
   G3 Booleans (30 pairs) PASS merge 30/30 (100.0%), subtract 30/30 (100.0%) threshold >=80% each
   G4 Honesty PASS controls unchanged 30/30 (100.0%) (PASS), detected 310/310 (100.0%) (PASS), wrong scale flagged 5/5 (100.0%) (PASS)
   P1-B End-to-end pipeline PASS 310/310 (100.0%) threshold >=90%
   ```
   CI medians: 1M 3,612.5 ms (27.8% under 5,000), 2M 7,239.3 ms (27.6% under 10,000), 5M 7,804.2 ms.
2. `notice | fettle-bench` — **the selftest fixture line** (`1M 3354.3 ms`, `2M 6794.5 ms`,
   `5M 7589.4 ms`, `100k median 284.4 ms`, all PASS): `scripts/bench-ci-summary.py --selftest`
   prints its sample `::notice::` to stdout in the `Self-test bench summary helper` CI step, and
   GitHub publishes it as a public check annotation. This is **F18-1** (sample/prototype numbers
   publicly visible next to the real gate summary, same title).
3. `warning` — unrelated GitHub Node.js 20 deprecation notice for `actions/cache@v4`.

## 7. Findings

- **F18-1 — P2 (diagnostics hygiene, non-blocking):** `scripts/bench-ci-summary.py --selftest`
  writes its sample `::notice title=fettle-bench::…` line to stdout; in the CI workflow's
  `Self-test bench summary helper` step GitHub turns that into a **public check annotation**
  carrying fixture numbers (1M 3354.3 / 2M 6794.5 / 5M 7589.4 ms from the R1 prototype) that is
  not the measured run (the real annotation #1 carries 3612.5 / 7239.3 / 7804.2 ms). Effect:
  confusing duplicate annotation on every CI run; gates and exit codes unaffected. Suggested fix
  (writer/engineer, small): have `selftest()` capture its synthesized annotation strings and
  print them escaped/prefixed (e.g. `selftest notice: …`) instead of raw `::notice::` lines, or
  pass `--no-annotations`/`--selftest` suppression so only the real bench run emits annotations;
  add a selftest assertion that `--selftest` stdout contains no raw `::notice::`/`::error::`.
- **No other defects.** 0 open P0/P1.

## 8. Verdict & residuals

**PASS at code pin `0f44e4c` (pushed head `0dc0f79`).** Route A/C1 restores G2 headroom without
touching thresholds/honesty: own clean-worktree full bench **exit 0, VERDICT PASS, 91 s** (1M
3,753.1 ms = 24.9% under; 2M 7,132.4 ms = 28.7% under; 5M 7,918.3 ms; both Route A targets met),
`check-bench-regression` PASS, tests 96 / 17 / 1 / 389 all green, fmt/clippy/SPDX 111/docs 27;
honesty invariants intact (2,000,000-triangle bound/Note/self-intersection semantics untouched;
seam model → 24,858 tris / 0 pairs / `Repaired`; dense 1.6M deep → exit 1 `partially_repaired` /
1,029 blocking pairs / 1,600,010 tris / 4 shells; reports identical pre/post on clean +
defective inputs); diagnostics + `--skip-perf` semantics verified (unit + local synthetic pass/
fail runs + all negative mutations exit non-zero); CI run 53024671780 bench job **SUCCESS** with
the public `::notice::` gate summary (1M 3612.5 / 2M 7239.3 / 5M 7804.2 ms).

Residuals: (1) **F18-1 P2** open for coordinator ruling (non-blocking; could ride a later docs/
CI touch); (2) macOS job of run 53024671780 was still queued at report time — run-level
conclusion not final, bench result unaffected; (3) the >2M-triangle unchecked branch was verified
by unit test + static audit only (no >2M CLI artifact); (4) hosted-runner perf variance remains
inherent, now with ~25–35% margin (CI 27.8% / 27.6%; own 24.9% / 28.7%); (5) local clean-worktree
`check_docs` needs the untracked `corpus/3mf-samples/MANIFEST.md` copied in (26/27 → 27/27).

## R2c — F18-1 re-verification (delta at `eeb249f`; pushed head `5e26af9`)

**Status: PASS — F18-1 CLOSED.** Scoped re-check of `eeb249f` (`fix(bench): keep selftest
fixture annotations out of CI log (F18-1)`; 2 files: `scripts/bench-ci-summary.py` +110/−50,
`docs/phase3-fix18/ENGINEER_R2_REPORT.md` +4; nothing else) and the CI run on the pushed head.

- **Diff audit:** three hunks only — `run_file(log_path, exit_code, *, emit_annotations=True)`
  (new keyword-only flag, default True), `if emit_annotations:` guarding the annotation print,
  and the selftest rewrite (`check(...)` counter, stdout capture + self-assertion). Parsing,
  formatting and gate logic (`summarize_from_text`, notice/error text) are untouched;
  `emit_annotations` appears only at the signature (line 193), the print guard (211) and the
  selftest's `run_file(log, 0, emit_annotations=False)` call (313).
- **Selftest hygiene (own run):** `python3 scripts/bench-ci-summary.py --selftest` → exit 0,
  stdout single line `bench-ci-summary selftest: PASS (14 checks)`, stderr 0 bytes; lines
  starting with `::` = **0**; workflow-command tokens anywhere = 0; `%3A%3A` = 0. The selftest
  asserts this itself (captures its stdout, fails on any line matching `^\s*(::|%3A%3A)` —
  the 14th check).
- **Real-path equivalence (own runs):**
  - real passing log (`fettle-fix18/tester/bench.out` recorded at `0f44e4c`, exit 0) → helper
    exit 0, **1 line**: `::notice title=fettle-bench::VERDICT: PASS (exit 0)%0A…` (same
    single-line escaped format with VERDICT + gate lines + G2 medians).
  - synthetic failing log (rc 1) → helper exit 0, **3 lines**: `::error title=fettle-bench
    verdict::VERDICT: FAIL (exit 1)…` + `::error title=fettle-bench gate::G2 Perf p50 @ 1M
    tris FAIL 6109.2 ms …` + `… @ 2M tris FAIL 12177.9 ms …` — unchanged from R2.
- **CI evidence — run 53026784926** (head `5e26af9`, read 19:41–19:43Z):
  - **offline synthetic bench regression gate (job 164193145947): SUCCESS** (completed
    19:41:37Z), all steps success, incl. `Self-test bench summary helper` (prints
    `selftest: PASS (14 checks)`, no `::` lines) and the bench run.
  - **Annotations on the bench job: exactly 1** — `notice | fettle-bench` = the real gate
    summary: `VERDICT: PASS (exit 0)`, G1 310/310, **G2 1M 3890.7 ms** (22.2% under 5,000) /
    **2M 7836.4 ms** (21.6% under 10,000) / 5M 9486.7 ms, G3 30/30, G4, P1-B 310/310, G2 buckets
    100k 292.1 / 1M 3890.7 / 2M 7836.4 / 5M 9486.7 ms. **No fixture annotation:** 3354.3,
    6794.5, 7589.4, 284.4 all absent from the message.
  - Other jobs at 19:43:34Z: ubuntu-latest success (19:41:50Z), fuzz smoke success
    (19:41:28Z), windows-latest in_progress, **macos-latest queued** — run-level conclusion
    not final at report time (previous run's macOS job 164186103448 was cancelled after
    ~15 min queued; runner availability infra, not a test failure). The bench job and its
    annotation result are complete.
- **Verdict:** F18-1 **CLOSED** — the selftest no longer emits workflow-command lines, the only
  public bench annotation on the pushed head is the single real `::notice::` gate summary, and
  the real-pass / fail paths produce the same output as before the diff. **0 open P0/P1/P2**;
  phase3-fix18 remains **PASS** (code pin `0f44e4c` + F18-1 delta `eeb249f`).
