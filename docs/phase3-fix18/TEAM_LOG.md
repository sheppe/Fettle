# TEAM_LOG — phase3-fix18 (CI bench-gate flake, CI-BENCH-1)

## 2026-12-31 — Scoped (awaiting owner go)

- Owner: *"Scope the bench-gate CI flake fix."* after the fix17 + release-notes closure left only the bench job red.
- Evidence gathered from the public GitHub API: bench job in the last 30 CI runs → 10 failures / 20 successes; failures cluster from `e74d2ea` (Dec 30 22:48 UTC) onward, but `752725c` failed vs `8debf7c` passed ~40 s apart with identical `crates/` code; `git diff 940b7bf..e74d2ea -- crates` = app summary state (`crates/app/src/lib.rs`) + deep-only (`crates/repair/src/deep.rs`), neither on the `fettle-bench all` normal-repair path → **not a code regression; environment/timing-shaped**.
- Latest failure: run 53011905373 on `3c74ac1`, job 164143558785, **step 7** `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` exit 1; other bench steps OK; steps 8–9 & 11 skipped; artifact `ci-bench-json` 80,990 B. Logs/artifact admin-only → failing gate not publicly visible (annotations: only exit code 1).
- Bench code facts: `all` requires G1+G2(perf)+G3+G4+e2e; `--skip-perf` currently makes `all` FAIL (`g2.unwrap_or(false)`); dev-host perf margins vs thresholds 2.4–3.3× (phase0-run2/phase3 numbers) → H1: G2 time gates marginal on hosted runners.
- Scope written: `PLAN.md` (D-F18-1…10), brief `briefs/r1-engineer.md` (diagnosis), `briefs/r2-tester.md` (verification plan).
- **Next:** owner go → dispatch R1 engineer diagnosis; owner can shorten it by pasting the failed step's `GATE CRITERIA` lines (or artifact). Coordinator local reproduction: clean worktree at `11a5b55` building release + exact bench commands — result appended when done.
