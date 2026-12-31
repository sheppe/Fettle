# R1 — software-engineer: phase3-fix18 diagnosis (CI bench-gate flake, CI-BENCH-1)

Repo: `/home/sheppe/projects/fettle`. Read `docs/phase3-fix18/PLAN.md` first — authoritative for rulings D-F18-1…10. **This round is diagnosis/report-only: do not change product or workflow code yet** (you may write only `docs/phase3-fix18/ENGINEER_REPORT.md`, commit it with explicit paths, do not push).

## Standing orders — code (applies to any code you propose or land this phase)

**Produce well-written, robust, and SECURE code.**
- *Well-written*: idiomatic, consistent with the repo's style; names say what things are; small cohesive units; no dead code; comments explain why.
- *Robust*: validate every input; handle errors, edge cases and partial failure; no silent failures; clean up resources; include a test that would fail if the change regressed.
- *SECURE*: treat all input as hostile; never string-build SQL/shell/HTML; no secrets in code, logs or commits; least privilege; safe defaults; minimal, vetted dependencies.

**Iterate on the code to produce the best possible result.** First working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run the tests, repeat. Report what each pass changed.

## What happened (coordinator evidence)

- CI job `offline synthetic bench regression gate` is the only red job on recent pushes (ubuntu/windows/macOS/fuzz-smoke green). Last 30 CI runs: 10 bench failures / 20 successes; failures cluster after `e74d2ea` but `752725c` (failure) vs `8debf7c` (success) ran ~40 s apart on identical `crates/` code; `940b7bf..e74d2ea -- crates` touched only `crates/app/src/lib.rs` (app summary) and `crates/repair/src/deep.rs` (deep only) — not on the bench `all` path. Latest failure: run 53011905373 on `3c74ac1`, job 164143558785, **step 7** `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json` (exit 1); job logs/artifact are admin-only, so the failing gate is unknown to the team.
- Workflow bench job (`.github/workflows/ci.yml` lines ~61–91): build release workspace → `scripts/gen-defects.sh` → `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json` → `cargo test -p fettle-cli --test corpus_scan` → `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json` → upload artifact → parser mutation smoke.
- `crates/bench/src/main.rs`: `all` gates = G1 repair+volume, G2 perf (100k ≤5 s, 1M ≤5 s, 2M ≤10 s, 5M ≤30 s; single-threaded read+repair+write, 1 warm-up + reps, median), G3 booleans, G4 controls/detection/wrong-unit, e2e (pass-rate ≥90%); `all_pass` requires all incl. G2 (line ~3274) and exit 1 if false (~3369). `--skip-perf` sets `perf=None` → `g2 = None` → `unwrap_or(false)` → `all` FAILS when perf is skipped (semantics hole); `--e2e` absent is `unwrap_or(true)`.
- Dev-host perf headroom: 100k 131.9 ms vs 5000; 1M 1644–2118 ms vs 5000; 2M 4169 ms vs 10000; 5M 8989–10753 ms vs 30000 (phase0-run2 + phase3 perf docs). Hypothesis H1: G2 wall-clock gates are marginal on shared hosted runners.

## R1 tasks

1. **Clean-worktree reproduction at the pinned commit** (current `main` HEAD; use a fresh detached worktree + exact CI commands, in scratch e.g. `~/.hermes/cache/scratch/fettle-fix18/repro`, not the live repo):
   `cargo build --release --workspace` → `scripts/gen-defects.sh` → `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json`.
   Record: exit code, `VERDICT`, every `GATE CRITERIA` line, per-size G2 medians + thresholds (margins), total wall time; also run `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json` on the result and record its verdict/errors.
2. **Probe timing sensitivity (H1):** re-run the perf-relevant steps pinned to few cores (e.g. `taskset -c 0,1` or `-c 0-3` to approximate a 2–4 vCPU hosted runner — pick and state it) and record G2 medians vs thresholds; no need for full `--e2e` on the constrained run if the full run already passed (say what you ran). State whether G1/G3/G4/e2e are deterministic across runs by inspection of the code and the corpus (any timing/timeout inside `run_e2e`/`run_repair`?).
3. **Code read for the fix design (report only — no code changes):**
   - Confirm whether the `all` path can fail for any non-G2 reason deterministically (e.g. e2e cases, report consistency) — list candidate failure modes and how each would be excluded/confirmed from evidence.
   - Design (in prose, concrete) the cleanest way to get a CI-stable required job while keeping strict local gates: e.g. verdict-profile flag or fixed `--skip-perf` semantics; how `scripts/check-bench-regression.py` must change (its rules also enforce absolute perf thresholds and 2x tolerance); what `fettle-bench` prints in each mode; unit-testable verdict helper if sensible.
   - Design the public diagnostics: how the workflow should surface VERDICT + gate lines + G2 medians via step summary + `::notice::` / `::error::` annotations (e.g. shell wrapper around the bench invocation or a helper script). Keep it simple and robust to multiline output.
4. **Report `docs/phase3-fix18/ENGINEER_REPORT.md`:** `STATUS: DONE|PARTIAL|BLOCKED`, `SUMMARY`, `LOCAL RUNS` (commands + quoted gate lines/medians/margins/exit/wall time, both normal and constrained), `DIAGNOSIS` (ranked hypotheses with evidence — including whether the owner-supplied log was available), `PROPOSED FIX DESIGN` (files, semantics, tests, CI wiring, diagnostics), `RISKS`, `QUESTIONS`, `NEXT`. Commit only that file (`git add docs/phase3-fix18/ENGINEER_REPORT.md && git commit -m "docs(phase3-fix18): R1 diagnosis — bench-gate flake evidence and fix design"`), no push.
5. If the coordinator forwards an owner-pasted log line or artifact contents, fold the failing gate into DIAGNOSIS as primary evidence.

Don't start the fix implementation in R1; the coordinator rules on the diagnosis first (D-F18-1/3/10). If a deterministic quality/e2e gate fails locally, say so prominently — that changes the phase.
