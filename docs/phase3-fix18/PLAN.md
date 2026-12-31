# Phase 3.8-fix 11 (phase3-fix18) — CI: `offline synthetic bench regression gate` flake (CI-BENCH-1)

> **Origin:** v1.0 readiness — the only red CI job left after fix17 + the release-notes refresh is the `offline synthetic bench regression gate` job (step 7, `fettle-bench all … --e2e`), failing intermittently on hosted runners across commits that do not touch the bench path.
> **Owner instruction (2026-12-31):** *"Scope the bench-gate CI flake fix."*
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; software-engineer diagnoses and implements; application-tester verifies independently; technical-writer only if the CI/bench contract wording changes.

## Coordinator evidence (2026-12-31, public GitHub API)

| Item | Evidence |
|---|---|
| History | Bench job in the last 30 CI runs: **10 failures / 20 successes**. Before `e74d2ea` (Dec 30 22:48 UTC) almost always green (one earlier failure at `400fca3`, Dec 30 17:30); from `e74d2ea` onward 9 of 10 runs failed (only `8debf7c` passed). |
| Latest failure | CI run **53011905373** on `3c74ac1` (Dec 31 17:52 UTC): job `offline synthetic bench regression gate` id **164143558785**; **step 7 `Run repair + pairs + perf + P1-B e2e (3 reps)`** (`./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json`) failed. Steps 5–6 (release build, corpus generation) succeeded; steps 8–9 (report scan, regression gate) and 11 (parser mutation smoke) were skipped; artifact `ci-bench-json` (80,990 B) uploaded. Same pattern in run 53009735333 on `34a3ec8` (job 164136249244, step 7). |
| Other jobs | ubuntu / windows / macOS / fuzz-smoke all green in every one of those runs — the bench job is the only red job. |
| Logs/artifact access | Job logs and artifact download are **admin-only** (API: 403/401 without a token). Public check-run annotations only say `Process completed with exit code 1` — which gate failed is not visible to the team. |
| **Not a code regression** | `940b7bf` (Dec 30 19:52, bench **success**) → `e74d2ea` (22:48, bench **failure**): `git diff 940b7bf..e74d2ea --stat -- crates` touches only `crates/app/src/lib.rs` (UX-16-1 repair-summary state) and `crates/repair/src/deep.rs` (deep finalization) — neither is on the `fettle-bench all` path (normal `repair_with_options` + CLI). Also `752725c` (site copy) **failed** and `8debf7c` (docs TEAM_LOG) **passed** ~40 s apart with identical `crates/` code → outcome varies with the runner, not the commit. |
| Perf headroom on the dev host | Phase 0 run 2 / phase 3: 100k median 131.9 ms vs ≤5,000; 1M 1,644–2,118 ms vs ≤5,000; 2M 4,169 ms vs ≤10,000; 5M 8,990–10,753 ms vs ≤30,000 → **2.4–3.3× margin** on the dev machine; shared hosted runners are roughly that much slower/noisier → hypothesis **H1: G2 perf gates are marginal on hosted runners**. |
| Bench gate semantics (`crates/bench/src/main.rs`) | `all` requires G1 repair+volume, G2 perf (100k/1M/2M/5M), G3 booleans, G4 honesty and e2e pass-rate ≥90% (`all_pass`, line ~3274); exits 1 when any fails (line ~3369). `--skip-perf` leaves `g2 = None` → `g2.unwrap_or(false)` → `all` **fails** when perf is skipped (semantics hole, line ~3274); `--e2e` absent is OK (`unwrap_or(true)`). e2e and quality gates are deterministic; perf is the only wall-clock gate. |
| Diagnostics gap | Failure details live only in admin-only step logs; the workflow emits no annotations/summary → even the coordinator cannot tell which gate failed from the public API. |

## Objective

Make the CI bench regression gate **reliable**: know which gate failed from evidence, stop hosted-runner timing noise from failing the required job, keep every deterministic quality gate blocking, and surface gate results through public check-run annotations so failures are diagnosable without admin logs.

## Rulings (provisional — the owner may flip any)

- **D-F18-1 Diagnosis before change.** Establish which gate fails from evidence: (a) the owner pastes the `VERDICT` / `GATE CRITERIA` lines from the failed step log (or provides `ci-bench.json`), and/or (b) the engineer reproduces the exact CI commands locally in a clean worktree and records every gate + margin. If neither identifies the failing gate, the coordinator (or the engineer, if ruled) first lands **diagnostics only** (D-F18-4) and reads the next failing run's public annotations before choosing the fix.
- **D-F18-2 Quality gates stay strict.** G1 repair/volume, G3 booleans, G4 honesty, P1-B e2e, the 540-file report/artifact consistency checks and the quality rules of `scripts/check-bench-regression.py` remain **blocking and unchanged** in CI. No threshold relief on quality.
- **D-F18-3 G2 perf on shared runners (conditional on diagnosis = timing).** The required CI bench job must not fail on hosted-runner wall-clock variance: CI runs the strict quality gates + e2e as blocking and reports G2 (medians vs thresholds, PASS/FAIL per size) as **informational**. Local `make bench-check` / `fettle-bench all` keep the strict G2 gates by default; the release checklist's local bench step is unchanged. Implement via an explicit profile/flag (e.g. fix `--skip-perf` semantics or add a CI flag/verdict mode) — no silent weakening; an alternative of CI-calibrated G2 thresholds needs measured justification and a coordinator ruling first.
- **D-F18-4 Public diagnostics.** The bench step emits a concise gate summary through GitHub Actions **step summary** and **check-run annotations**: a `::notice::` on pass, `::error::` per failed gate on failure (VERDICT + G1/G2/G3/G4/e2e lines + G2 medians + JSON artifact path). No secrets; no log scraping.
- **D-F18-5 `--skip-perf` / verdict semantics.** A skipped section must be explicitly represented (not silently turning overall PASS into FAIL). The engineer chooses the coherent semantics (skip-means-not-required for a CI profile, or strict `all` requiring perf with a clear message) and adds unit tests for the verdict logic if idiomatic in `crates/bench`.
- **D-F18-6 Change surface:** `crates/bench/src/main.rs` (+ tests), `.github/workflows/ci.yml` bench job, optionally a small `scripts/bench-ci.sh` helper and/or `scripts/check-bench-regression.py` if the chosen profile needs it, `docs/development.md` bench/CI notes (+ `RELEASE_CHECKLIST.md` wording only if semantics change). **No product code** (repair/CLI/app), no site changes, no new dependencies, no secrets.
- **D-F18-7 Verification:** engineer reproduces the exact CI commands in a clean worktree at the pin (record VERDICT, every gate, G2 medians) and tests the CI-profile command; tester re-runs independently at the pin, does negative self-tests (a seeded quality failure — e.g. bad candidate JSON passed to `check-bench-regression.py`, or a corrupted quality count — must still exit non-zero in the CI profile; slower perf must be treated exactly per the ruled semantics; `--skip-perf` behavior per ruling), and checks the annotation/summary text locally (e.g. fed a failing log) plus the **pushed CI run**: bench job green with a public annotation carrying the gate summary.
- **D-F18-8 Honest boundary:** making G2 informational in the PR CI job means a real perf regression will not block normal CI; mitigations: local `make bench-check` stays strict, G2 numbers stay printed/annotated every run, and a quiet dedicated perf job (scheduled/self-hosted) is recorded as a deferred follow-up — not silently dropped.
- **D-F18-9** No secrets in workflow commands; only standard actions; agents do not push (coordinator pushes on the owner's word).
- **D-F18-10** If diagnosis shows a **deterministic** gate failing (quality/e2e) instead of timing, stop and report — the phase pivots to fixing that gate/case, and D-F18-3 does not apply.

## Tickets

| Ticket | Owner | Deliverable |
|---|---|---|
| CI-BENCH-T1 | software-engineer | R1 diagnosis: reproduce the CI bench steps in a clean scratch worktree at the pinned commit; report VERDICT + all gates + G2 medians/margins; inspect `all` gate logic and the `--skip-perf` hole; try a constrained-CPU run (`taskset -c 0,1`) to probe sensitivity; record the failing-gate evidence (owner log if forwarded). Report only, no product change → `docs/phase3-fix18/ENGINEER_REPORT.md` |
| CI-BENCH-T2 | software-engineer | R2 implementation (after coordinator ruling): CI verdict profile/flags + `--skip-perf` semantics + unit tests; workflow wiring; public diagnostics (annotations + step summary); optional helper script; report update |
| CI-BENCH-T3 | application-tester | Independent verification at the fix pin: clean-worktree local runs (full profile + CI-profile command); negative self-tests (quality failure still non-zero, perf-slow handling per ruling, skip semantics); regression-script mutations; annotation/summary format checks; pushed CI run result + public annotations → `docs/phase3-fix18/VERIFICATION.md` |
| CI-BENCH-T4 | technical-writer | Only if the CI/bench contract wording changes: `docs/development.md` benchmarks/CI notes, `RELEASE_CHECKLIST.md` bench line if needed; docs-only commit |
| CI-BENCH-T5 | coordinator | Rule on diagnosis; push; CI confirmation (bench job green + annotation read from public API); final gate; `STATUS.md` |

## Definition of done

1. Root cause recorded from evidence (which gate failed; why) in `ENGINEER_REPORT.md` / `TEAM_LOG.md`.
2. Fix per ruling: **pushed head's CI bench job green**, with G2 still measured and reported; deterministic quality gates still blocking (negative proof: a seeded quality failure exits non-zero under the CI profile too); `--skip-perf` / verdict semantics coherent with unit tests.
3. Public diagnostics verified: on the pushed run, a public annotation/step summary carries VERDICT + gate lines + G2 medians; failure-path annotation emission verified locally by test/simulation.
4. Tester `VERIFICATION.md` PASS at the pinned commit, 0 open P0/P1/P2; docs updated if the contract changed; `STATUS.md` written.

## Verification commands

```
# clean worktree at pin
cargo build --release --workspace
scripts/gen-defects.sh
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json   # full profile
python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json
# CI-profile command (as wired in ci.yml) — expect exit 0 on a good corpus, non-zero on a seeded quality fault
cargo test -p fettle-bench            # new verdict/skip tests (if added)
# CI: pushed head → bench job success; public check-run annotations show the gate summary
```

## Owner input that shortens diagnosis (optional)

Open the failed step log and paste the `VERDICT:` / `GATE CRITERIA` lines, or download the `ci-bench-json` artifact:
https://github.com/sheppe/Fettle/actions/runs/53011905373/job/164143558785

## Rounds

- **R1:** software-engineer diagnosis (this scope's brief, report-only; a diagnostics-only commit only if D-F18-1(b) is chosen). Coordinator rules on the diagnosis (D-F18-3 applies only if timing is confirmed).
- **R2:** software-engineer implementation; tester verification; coordinator push + CI confirmation; writer close-out only if the contract wording changed; `STATUS.md`.
