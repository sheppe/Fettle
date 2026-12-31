# Phase 3.8-fix 11 (phase3-fix18) — Bench gate G2 regression: 1M/2M buckets over threshold after the 2M-triangle self-intersection check (CI-BENCH-1)

> **Origin:** the owner asked to scope the `offline synthetic bench regression gate` CI flake. **Coordinator reproduction shows it is not a flake** — the gate fails deterministically on a clean worktree at `11a5b55`.
> **Owner instruction (2026-12-31):** *"Scope the bench-gate CI flake fix."*
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; software-engineer profiles/implements; application-tester verifies independently; technical-writer only if benchmark/CI docs change.

## Coordinator reproduction (2026-12-31, clean detached worktree at `11a5b55`, exact CI commands)

`cargo build --release --workspace` (2m08s) → `scripts/gen-defects.sh` (OK, 310 defects + 30 controls + 30 pairs) → `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json` → **exit 1, `VERDICT: FAIL`, 2m02s**:

| Gate | Result | Evidence |
|---|---|---|
| G1 repair + volume | **PASS** | 310/310 (100%), volume 310/310 |
| **G2 perf p50 @ 1M** | **FAIL** | **5,937.7 ms** (1,002,252 tris) vs threshold ≤ 5,000 ms |
| **G2 perf p50 @ 2M** | **FAIL** | **11,737.3 ms** (1,997,568 tris) vs threshold ≤ 10,000 ms |
| G2 perf p50 @ 100k | PASS | 474.1 ms (99,372 tris) vs ≤ 5,000 ms |
| G2 perf p50 @ 5M | PASS | 8,841.5 ms (4,992,300 tris) vs ≤ 30,000 ms |
| G3 booleans | **PASS** | merge 30/30, subtract 30/30 |
| G4 honesty | **PASS** | controls 30/30, detected 310/310, wrong scale 5/5 |
| P1-B e2e | **PASS** | 310/310 (100%) |

Full gate block / perf table: `docs/phase3-fix18/REPRO.md` (raw run kept at `~/.hermes/cache/scratch/fettle-bench-flake/` — scratch, re-create from the commands above).

**Pattern (vs pre-fix13 numbers, `docs/benchmarks/phase3-perf-run1.md`):** 100k 131.9→474.1 ms, 1M 2,117.6→5,937.7 ms, 2M 4,169.3→11,737.3 ms — i.e. **~2.8–3.6× slower on exactly the three buckets at or below 2,000,000 triangles**; 5M (4,992,300 tris) 10,752→8,842 ms — **unaffected/faster**. That is the signature of **fix13** (`5008f69`, Dec 29 13:02, DR13-T2 `honest large-mesh self-intersections`):
- `crates/repair/src/lib.rs:45` `pub const REPAIR_SELF_INTERSECTION_MAX_TRIS: usize = 2_000_000;` + `RepairOptions::default()` uses it; `repair_diagnose_options` sets `check_self_intersections: true` (`crates/repair/src/lib.rs:286–291`);
- `crates/geom/src/diagnose.rs:220` runs `count_self_intersections` when `n_tris <= self_intersection_max_tris`; `crates/geom/src/intersect.rs:284` → `find_intersecting_pairs` builds a BVH and self-traverses it;
- `repair_with_control_impl` runs a **pre** diagnose (`crates/repair/src/lib.rs:768`) and later **post** diagnoses; the 1M/2M benchmark inputs are clean subdivided grid cubes ≤2M tris → the check runs (plausibly twice) on them; the 5M cube is >2M → skipped.
- CI history fits a threshold sitting on the boundary: local medians are 18% / 17% over; hosted runs flip between pass (`9cfd001`, `940b7bf`, `8debf7c`) and fail (`400fca3`, `e74d2ea`, … `3c74ac1`) with runner variance. Not nondeterministic code, not a runner-only flake.

## Objective

Restore comfortable **G2 perf headroom** for the full bench (1M and 2M buckets pass with margin; full `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` exits 0), **without weakening honesty** (self-intersection check still covers up to 2,000,000 triangles; same counts/report semantics; no silent skips), quality gates unchanged; and make CI bench failures publicly diagnosable (annotations/step summary).

## Rulings (provisional — the owner may flip any)

- **D-F18-1 Root cause & profiling before change.** Coordinator reproduction establishes the failing gates (G2 1M/2M). Engineer R1 confirms attribution by profiling: measure how much of the 1M/2M bucket time is the self-intersection diagnostic (pre vs post, BVH build vs traversal, how many diagnose calls per repair on a clean mesh), and identify the cheapest honest fix (e.g. avoid a duplicate post-diagnose when the mesh is unchanged, reuse the pre result/BVH across passes, one BVH for pre+post, etc.). Report with numbers; prototype allowed in scratch only.
- **D-F18-2 Honesty invariants stay.** The self-intersection check must still run for meshes up to **2,000,000 triangles**, report the same counts, mark `self_intersections_checked` correctly, and keep blocking semantics; dense-model outcomes (fix13–fix16) unchanged; no silent skip, no special-casing the benchmark shapes, no threshold change hidden inside the check.
- **D-F18-3 Fix route (chosen after R1 profiling).**
  - **Route A (preferred):** reduce the cost with a general optimisation. Target on the dev host: **1M ≤ ~4.0 s** and **2M ≤ ~8.0 s** (≥20% margin under thresholds), 5M not regressed; if the engineer can show a different margin is the honest ceiling, report it. No new dependencies.
  - **Route B (fallback, sign-off needed):** if A cannot reach comfortable margin without harming honesty/cost, re-baseline the **1M/2M G2 thresholds** for the post-fix13 honest pipeline with measured justification (median across repeated runs + safety margin; all four buckets' numbers, before/after), updating `crates/bench` threshold constants, `scripts/check-bench-regression.py` baseline assumptions, `docs/benchmarks/` and any doc statement — requires coordinator+owner sign-off on the exact numbers first.
- **D-F18-4 Quality gates stay strict:** G1, G3, G4, P1-B e2e, report/artifact consistency, and `check-bench-regression.py`'s quality rules are untouched and stay blocking.
- **D-F18-5 Public diagnostics (secondary, in scope):** the bench CI step emits a concise gate summary via GitHub Actions **step summary** and `::notice::` (pass) / `::error::` (per failed gate) **annotations** (VERDICT + G1/G2/G3/G4/e2e lines + G2 medians) so failures are diagnosable from the public API without admin logs. While in the bench code, fix the `--skip-perf` / `all` verdict hole (`g2.unwrap_or(false)` makes `all` FAIL when perf is skipped vs `--e2e` absence OK) with unit-testable gate semantics.
- **D-F18-6 Change surface:** route A → `crates/repair/src/**` and/or `crates/geom/src/**` (+ tests), plus `crates/bench/src/main.rs` (diagnostics/skip semantics), `.github/workflows/ci.yml` bench job (diagnostics), optional small `scripts/bench-ci.sh`; route B → `crates/bench` thresholds, `scripts/check-bench-regression.py`, `docs/benchmarks/**`, `docs/development.md`. No app/CLI behaviour changes beyond what the fix requires; no new dependencies; no site changes.
- **D-F18-7 Verification (after the fix):**
  - Clean-worktree at pin: full `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` **exit 0, G2 all PASS** with recorded medians/margins; `scripts/check-bench-regression.py` PASS.
  - Regression: `cargo test -p fettle-repair`, `cargo test -p fettle-geom` (and `cargo test --workspace`), fmt/clippy/SPDX 111/docs 27; targeted honesty checks: self-intersection bound/behaviour tests (≤2M checked, >2M unchecked note), key fix13–fix16 fixtures unchanged (clean 24,918-tri model → 24,858 / 0 pairs; dense 1.6M deep → 1,029 blocking pairs etc. via existing tests/probes — tester picks the runnable set and records what ran).
  - Diagnostics: annotation/summary output tested locally against pass+fail logs; public annotation observed on the pushed CI run; **pushed head bench job green**.
  - Route B only: threshold change documented + measured; negative test that a much slower run still fails the new threshold; quality-fail candidate still non-zero.
- **D-F18-8 Honest boundary:** a route-B re-baseline is a measured, documented decision (owner may flip it); route A must not trade away honesty checks; CI G2 remains blocking in both routes (we are fixing the cause, not demoting the gate).
- **D-F18-9** No secrets; standard actions; agents don't push.
- **D-F18-10** Do not patch the benchmark inputs/corpus or add special cases for grid cubes; the fix must be general.

## Tickets

| Ticket | Owner | Deliverable |
|---|---|---|
| CI-BENCH-T1 | software-engineer | R1 profile/diagnosis: per-bucket timing breakdown for 1M/2M (self-intersection diagnostic pre/post, BVH build vs traverse, #diagnose calls), attribution confirmation, candidate optimisations with expected savings, route recommendation (A or B) with numbers → report only, `docs/phase3-fix18/ENGINEER_REPORT.md` |
| CI-BENCH-T2 | software-engineer | R2 implementation per coordinator ruling: route A optimisation (with tests) or route B re-baseline (measured, docs), bench diagnostics (step summary + annotations), `--skip-perf` verdict semantics + unit tests; update report |
| CI-BENCH-T3 | application-tester | Independent verification at fix pin: clean-worktree full bench (exit 0, medians/margins), regression script PASS, repair/geom/workspace tests + targeted honesty/fixture checks, diagnostics local checks + public annotation on pushed run, CI bench job green → `docs/phase3-fix18/VERIFICATION.md` |
| CI-BENCH-T4 | technical-writer | Docs only where the contract changed: `docs/benchmarks/` note (route B: new thresholds rationale), `docs/development.md` bench/CI notes, `RELEASE_CHECKLIST.md` line if needed; CHANGELOG `[Unreleased]` line if the change is user-visible (route B thresholds are; route A perf-only maybe a bullet) |
| CI-BENCH-T5 | coordinator | Rule on R1 (route A/B + numbers); push; CI confirmation + public annotation read; final gate; `STATUS.md` |

## Definition of done

1. Root cause + timing breakdown recorded (`ENGINEER_REPORT.md`); route chosen and ruled.
2. Fix implemented per ruling; **full `fettle-bench all … --e2e` exits 0 with G1/G2/G3/G4/e2e PASS** on a clean worktree at the pin (G2 medians with margin recorded); quality gates unchanged.
3. Honesty invariants verified (coverage ≤2M, counts/semantics unchanged; fix13–16 outcome fixtures unchanged); repair/geom/workspace tests + fmt/clippy/SPDX/docs pass.
4. Diagnostics: public annotation on the pushed run carries VERDICT + gate lines + G2 medians; failure-path annotations verified locally; `--skip-perf` verdict semantics tested.
5. **Bench CI job green on the pushed head**; tester `VERIFICATION.md` PASS, 0 open P0/P1/P2; docs/writer close-out if needed; `STATUS.md`.

## Verification commands

```
# clean worktree at pin
cargo build --release --workspace
scripts/gen-defects.sh
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json  # expect exit 0, G2 PASS
python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json
cargo test -p fettle-repair && cargo test -p fettle-geom
cargo test --workspace   # at least once at the pin
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/check-license-headers.py && python3 tools/verify/phase4/check_docs.py
# CI: pushed head → bench job success; public annotations show gate summary
```

## Rounds

- **R1:** software-engineer profiling/diagnosis (report only; no product change unless coordinator rules to proceed). Coordinator rules on route A vs B with numbers.
- **R2:** software-engineer implements; application-tester verifies; coordinator pushes and reads the CI run/annotations; writer close-out if docs changed; `STATUS.md`.
