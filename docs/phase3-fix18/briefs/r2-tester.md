# R2 — application-tester: verify phase3-fix18 (CI bench-gate flake fix)

Repo: `/home/sheppe/projects/fettle`. Verify the engineer's fix independently at the pinned commit (record the exact SHAs; do not edit code). Read `docs/phase3-fix18/PLAN.md`, `docs/phase3-fix18/ENGINEER_REPORT.md`, and the coordinator's ruling in `docs/phase3-fix18/TEAM_LOG.md` first. **The coordinator fills the pin and the ruled option in a DISPATCH ADDENDUM appended below when the fix lands — read it before starting.**

## Context

CI job `offline synthetic bench regression gate` failed intermittently on hosted runners (step 7 `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json`, exit 1; logs admin-only). Diagnosis + ruling determine the fix shape: likely a CI verdict profile that keeps strict quality gates (G1/G3/G4/e2e + report consistency) blocking while reporting G2 perf as informational, plus public diagnostics (step summary + `::notice::`/`::error::` annotations) and coherent `--skip-perf` verdict semantics. Verify against what the ruling actually says.

## Verify (right-sized)

1. **Clean-worktree local runs at the pin** (detached worktree + `corpus` regenerated with `scripts/gen-defects.sh`; never the live tree):
   - full profile: `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json …` — record exit, VERDICT, every gate line, G2 medians/margins; confirm quality gates still strict (G2 still measured).
   - CI-profile command (exactly as wired in `.github/workflows/ci.yml`) — record exit/VERDICT/output; confirm it exits 0 on the good corpus.
   - `python3 scripts/check-bench-regression.py` in the CI mode (if changed) — record result.
2. **Negative self-tests (the gate must still bite):**
   - Feed a deliberately broken candidate JSON to the regression gate / verdict path — e.g. quality count below baseline (repair pass, controls, detection, wrong-unit), a `status: repaired` with `issues_remaining > 0`, watertight-without-strict-artifact mismatch — each must fail non-zero under the CI profile (quality is never relaxed).
   - Slow-perf case: a candidate whose G2 medians exceed thresholds must be handled exactly as ruled (informational in CI profile; still failing in the strict/full profile). If a verdict helper has unit tests, run them plus a mutation check (break the helper → test fails).
   - `--skip-perf` / skipped-section semantics: assert the ruled behaviour from the CLI.
3. **Diagnostics check:** run the annotation/summary wrapper (or helper script) against (a) a passing bench output and (b) a synthetic failing output; assert the emitted `::notice::` / `::error::` lines and step-summary text carry VERDICT + gate lines + G2 medians, are single-line/safe (no broken workflow commands), and that the failing case emits `::error::` per failed gate. Quote the output.
4. **Pushed CI confirmation (coordinator forwards run id):** bench job **success** on the pushed head; public check-run annotations on that run include the gate summary (read via `https://api.github.com/repos/sheppe/Fettle/commits/<sha>/check-runs` or the run's jobs/annotation endpoints); read and quote the annotation text. If the job fails, record the public annotation lines (now visible) and file findings.
5. **Scope/hygiene check:** diff touches only the ruled files (crates/bench, workflow, optional scripts, docs as ruled); fmt/clippy clean; license headers 111/111; check_docs 27/27; no product code outside crates/bench; no new deps.
6. **Deliverable:** `docs/phase3-fix18/VERIFICATION.md` — write the skeleton early, patch per probe. Include pin SHAs, commands + quoted results, negative-test table (mutation → expected → observed), diagnostics samples, CI run + annotation evidence, findings numbered P0/P1/P2 or "none", residual notes (perf not blocking in CI — the ruled mitigation), verdict. Commit explicit paths: `git add docs/phase3-fix18/VERIFICATION.md && git commit -m "test(verify): phase3-fix18 — CI bench-gate verification"`.

**Limits:** ≤ 35 tool calls; no code edits; no push; don't re-run the workspace test suite unless the diff touches product code. Report format: `STATUS` / `SUMMARY` / `EVIDENCE` / `DEFECTS` / `NEXT`.

---

## DISPATCH ADDENDUM (coordinator fills before dispatch)

- **Fix pin:** `<sha>` — `<subject>` (report `docs/phase3-fix18/ENGINEER_REPORT.md`; ruling in `TEAM_LOG.md`).
- **Ruled fix option + semantics:** `<to fill>`
- **CI run to read after push:** `<run id>` (coordinator pushes the fix commit and forwards).
