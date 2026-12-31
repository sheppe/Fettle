# R2 — application-tester: verify phase3-fix18 (bench G2 1M/2M regression fix, CI-BENCH-1)

Repo: `/home/sheppe/projects/fettle`. Verify the engineer's fix independently at the pinned commit (record exact SHAs; do not edit code). Read `docs/phase3-fix18/PLAN.md`, `REPRO.md`, `ENGINEER_REPORT.md`, and the coordinator's ruling in `TEAM_LOG.md` first. **The coordinator fills the DISPATCH ADDENDUM appended below (fix pin, ruled route/semantics, CI run id) before dispatch — read it first.**

## Context

The bench gate failed on a clean worktree at `11a5b55` (not a CI flake): G2 perf **1M 5,937.7 ms > 5,000** and **2M 11,737.3 ms > 10,000** while G1/G3/G4/e2e all PASS and 100k/5M pass — ~2.8–3.6× slower on exactly the ≤2,000,000-triangle buckets after fix13's honest large-mesh self-intersection check (`REPAIR_SELF_INTERSECTION_MAX_TRIS = 2_000_000`). Ruled fix is Route A (general cost optimisation, e.g. avoiding a duplicate/unneeded self-intersection diagnose pass) or Route B (measured re-baseline of the 1M/2M G2 thresholds — owner-signed) plus bench CI diagnostics (`::notice::`/`::error::` annotations + step summary) and `--skip-perf` verdict semantics.

## Verify (right-sized, D-F18-7)

1. **Clean-worktree at the fix pin** (detached worktree + `corpus` generated via `scripts/gen-defects.sh`):
   - `cargo build --release --workspace` → `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json` → **exit 0, VERDICT PASS**; record every gate line and the G2 medians/margins for 100k/1M/2M/5M. If Route A: confirm 1M and 2M now sit under their thresholds with the ruled margin (target ~≤4.0 s / ≤8.0 s); if Route B: confirm the new thresholds with measured justification (repeat the run ≥2× and record medians).
   - `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json` (or the updated baseline per ruling) → PASS.
2. **Honesty / regression invariants (D-F18-2):**
   - `cargo test -p fettle-repair` and `cargo test -p fettle-geom` (and `cargo test --workspace` once) pass at the pin; fmt/clippy/SPDX 111/check_docs 27.
   - Confirm the self-intersection check still runs for meshes ≤ 2,000,000 triangles and is still skipped (with the honest `Note:`) above — quote the relevant tests/outputs or a targeted probe (e.g. a bench/perf artifact JSON field `self_intersections_checked`, or a small probe via the CLI on a clean 1M-ish mesh vs 5M perf artifact); `self_intersections_checked` semantics, counts, and blocking report wording unchanged.
   - Targeted fix13–fix16 outcomes unchanged (run the runnable set — existing tests and/or phase probes; e.g. clean 24,918-tri model → `Repaired`, 24,858 tris, 0 pairs; dense 1.6M deep → `partially_repaired`, 1,029 blocking pairs if the owner file/scratch copy is available; otherwise state what was NOT run and why). No changes to reported counts/statuses.
   - If Route A removed a duplicate diagnose: prove report fields still identical on a clean input and on a defective input (counts, notes, `issues_*`, JSON schema; compare against the pre-fix output or the unit tests).
3. **Bench verdict/diagnostics (if in the ruled diff):**
   - `--skip-perf` / skipped-section semantics: run the CLI and assert the ruled behaviour (unit tests + one manual command).
   - Annotation/summary output: run the wrapper/helper against a passing bench log and a synthetic failing log; assert the emitted `::notice::` / `::error::` lines and step summary carry VERDICT + gate lines + G2 medians; failing case emits `::error::` per failed gate; single-line/safe.
4. **Negative self-tests:** a seeded quality failure (broken candidate JSON with a quality count below baseline, or `issues_remaining > 0` under `status: repaired`) still exits non-zero under the CI path; a slower-than-threshold perf case behaves per the ruled route (route A: still FAIL beyond thresholds; route B: fails above the new threshold, e.g. rescaled candidate).
5. **Pushed CI confirmation:** coordinator forwards the CI run id on the pushed head; check the bench job conclusion **success** and read the public **annotations** (via `https://api.github.com/repos/sheppe/Fettle/commits/<sha>/check-runs` or jobs/annotations endpoints) — quote the gate-summary annotation text. If the job fails, record the public annotation lines and file findings.
6. **Deliverable:** `docs/phase3-fix18/VERIFICATION.md` — skeleton first, patch per probe; pins, commands + quoted results, perf margin table, invariants/outcomes, negative tests (mutation → expected → observed), diagnostics samples, CI run + annotation evidence, findings numbered P0/P1/P2 or "none", residuals, verdict. Commit explicit paths: `git add docs/phase3-fix18/VERIFICATION.md && git commit -m "test(verify): phase3-fix18 — bench G2 1M/2M fix verification"`.

**Limits:** ≤ 40 tool calls; no code edits; no push. Report format: `STATUS` / `SUMMARY` / `EVIDENCE` / `DEFECTS` / `NEXT`.

---

## DISPATCH ADDENDUM (coordinator fills before dispatch)

- **Fix pin:** `<sha>` — `<subject>` (report `docs/phase3-fix18/ENGINEER_REPORT.md`; ruling in `TEAM_LOG.md`).
- **Ruled route & semantics:** `<to fill — Route A optimisation details / Route B new thresholds; skip-perf semantics; diagnostics expected>`
- **CI run id after push:** `<run id>`

---

## DISPATCH ADDENDUM (R2 — filled)

- **Fix pins:** `69c9661` `fix(repair): reuse pre diagnostic on unchanged mesh (CI-BENCH-1)` · `0f44e4c` `ci(bench): gate summary annotations + skip-perf verdict semantics (CI-BENCH-1)` · `0dc0f79` R2 report (`docs/phase3-fix18/ENGINEER_R2_REPORT.md`). **Code pin = `0f44e4c`** (report commit is docs-only above it); pushed; HEAD `0dc0f79`; tree clean.
- **Ruled route:** Route A / C1 — `repair_with_control_impl` tracks an explicit `mesh_dirty` flag (set at 13 mutation sites); when false, post diagnostics are cloned from `pre` with the post-owned overrides (`input_vertices = mesh.positions.len()`, `loose_vertices = 0`); when true, post is recomputed as before. No threshold changes; no changes to `scripts/check-bench-regression.py`, `docs/benchmarks/*`, corpus, or perf inputs. D-F18-5: `aggregate_all_gates` (`g2 None` = not required; `g2 Some(false)` still fails), `scripts/bench-ci-summary.py` (new stdlib helper, `--selftest`) wired into `.github/workflows/ci.yml` bench step with `PIPESTATUS`, step summary + `::notice::`/`::error::` annotations.
- **Engineer's reported results (reproduce independently, don't trust):** clean-worktree full `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` at `0f44e4c` → **exit 0, VERDICT PASS**, G2 p50 100k 296.0 / **1M 3546.5 (29.1% under)** / **2M 7268.9 (27.3% under)** / 5M 7946.2 ms; `check-bench-regression.py` PASS. Coordinator quick re-check at the same code: exit 0, 1M 3748.9, 2M 7161.0, 5M 8184.5 ms. Tests: `fettle-repair` 96, `fettle-geom` 17, `fettle-bench` 1, workspace 389 passed.
- **CI run to read:** **53024671780** on `0dc0f79` (pushed 19:22 UTC; find jobs via `https://api.github.com/repos/sheppe/Fettle/actions/runs/53024671780/jobs`; annotations via each job's `check_run_url` + `/annotations` or `/commits/0dc0f79/check-runs`). Expect bench job success + a public `::notice::` annotation with VERDICT/GATE lines/G2 medians; ubuntu/windows/macos/fuzz also green. Mark **PENDING** if not completed when you wrap.
- Extra checks to include: `scripts/bench-ci-summary.py --selftest` (10/10?), helper on real passing log + synthetic failing log (quote notice/error lines); `--skip-perf` run exits 0 with `G2 Perf NOT RUN / not required (--skip-perf)`; diff/skip audit: `mesh_dirty` sites list vs mutations; no threshold/benchmark/regression-script/corpus changes (`git show --stat 69c9661 0f44e4c`); honesty fixtures per PLAN D-F18-7 (self-intersection ≤2M still checked; >2M unchecked note; fix13–16 key numbers unchanged — run the runnable tests/probes and record what ran).
