# R2 — software-engineer: phase3-fix18 implementation — Route A/C1 + bench diagnostics (CI-BENCH-1)

Repo: `/home/sheppe/projects/fettle`. R1 report `docs/phase3-fix18/ENGINEER_REPORT.md` is accepted. **Coordinator ruling: Route A / C1 approved** — reuse the pre diagnostic as post when the welded mesh was not changed by repair; no threshold re-baseline; honesty invariants unchanged. Read `docs/phase3-fix18/PLAN.md` (D-F18-1…10) and your R1 report first.

## Standing orders — code

**Produce well-written, robust, and SECURE code.**
- *Well-written*: idiomatic, consistent with the repo's style; names say what things are; small cohesive units; no dead code; comments explain why.
- *Robust*: validate every input; handle errors, edge cases and partial failure; no silent failures; clean up resources; include a test that would fail if the change regressed.
- *SECURE*: treat all input as hostile; never string-build SQL/shell/HTML; no secrets in code, logs or commits; least privilege; safe defaults; minimal, vetted dependencies.

**Iterate on the code to produce the best possible result.** The first working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run the tests, repeat. Report what each pass changed.

## Ruling details (Q1/Q2 from your report)

- **Q1 — Route A/C1 YES.** No Route B; no changes to `crates/bench` thresholds, `scripts/check-bench-regression.py` tolerance/baseline, `docs/benchmarks/*`, or any corpus/perf input.
- **Q2 — unchanged-mesh gate:** prefer an **explicit `mesh_dirty` flag** (true only when repair actually changed the welded geometry) over relying solely on `actions.is_empty()`. If you keep `actions.is_empty()`, you must prove with a code audit + tests that every mutating site pushes an action and that no action can mutate without being counted. Keep the existing report `geometry_changed` semantics exactly as they are. Reuse path must apply the same post-owned overrides as the current post diagnose (`input_vertices = mesh.positions.len()`, `loose_vertices = 0`) — verify they are the only differing fields.

## Implement

1. **Repair diagnostic reuse** (`crates/repair/src/lib.rs`, tests under `crates/repair/**`):
   - When the welded mesh is unchanged by the repair passes, set `post` from a clone of `pre` with the post-owned field overrides instead of calling `diagnose_welded_polled` again; otherwise recompute post as today.
   - Honesty invariants (D-F18-2) unchanged: self-intersection check still runs for ≤ 2,000,000 triangles on the pre diagnose (`check_self_intersections`, bound, `self_intersections_checked`, counts, notes, blocking wording, `issues_*`, `watertight`). Nothing skipped for changed meshes; no special-casing grids.
   - **Tests**: (a) exact equality (serialized/serializable diagnostic fields, incl. `input_vertices`, `loose_vertices`, `self_intersections_checked`, notes) between the reused post and a recomputed post on clean inputs — cover the unchecked path (> self-intersection bound via `RepairOptions`, e.g. small `self_intersection_max_tris` in a test option) and a loose-input-vertices case; (b) every mutating path still recomputes post (audit list in report; test at least a representative mutation per class or add a `mesh_dirty` unit test); (c) existing `cargo test -p fettle-repair` + `-p fettle-geom` + workspace pass; no changed expected numbers in fix13–16 fixture tests.
2. **D-F18-5 bench verdict + diagnostics** (`crates/bench/src/main.rs`, `.github/workflows/ci.yml` bench job, optional small script e.g. `scripts/bench-ci.py`):
   - `--skip-perf` semantics: a skipped perf section must be explicitly "NOT RUN / not required" and must not turn `all` into FAIL the way `g2.unwrap_or(false)` does today (mirror how absent `--e2e` is treated); default `all` still requires perf when it runs. Add unit testable gate-aggregation logic + tests (e.g. `cargo test -p fettle-bench`).
   - CI diagnostics: the bench step should emit a concise summary in `$GITHUB_STEP_SUMMARY` and **annotations** — a `::notice::` on pass and `::error::` per failed gate line on failure — carrying `VERDICT:` + the `GATE CRITERIA` lines + the G2 bucket medians/thresholds. Must be robust to multi-line output, no secret/large-log dumping, no shell injection from log text. Keep it simple: a small stdlib Python helper (e.g. `scripts/bench-ci-summary.py <log> <exit-code>`) with its own tests/`--selftest`, or inline awk/shell if you can make it robust. Verify locally against your real bench output (pass) and a synthetic failing log (error annotations emitted per FAIL line).
   - Wire the helper into the CI bench `run` step: run bench, always print/summarize, preserve bench exit code as the step's exit code.
3. **Verification at the pin (own runs):**
   - `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test -p fettle-repair`, `-p fettle-geom`, `-p fettle-bench`, `cargo test --workspace`.
   - Clean scratch worktree at your commit: `cargo build --release --workspace` → `scripts/gen-defects.sh` → `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json` → **expect exit 0, VERDICT PASS, G2 1M/2M PASS**; record all gate lines + all four perf medians + margins (% under threshold) + wall time; `python3 scripts/check-bench-regression.py ci-bench.json docs/benchmarks/phase0-run2.json` → PASS.
   - `--skip-perf` behavior recorded (expected: exit 0/all PASS with G2 NOT RUN per the new semantics); summary helper tested on real passing output and a synthetic failing log (quote `::notice::`/`::error::` lines).
   - `python3 scripts/check-license-headers.py` 111/111; `python3 tools/verify/phase4/check_docs.py` 27/27.
4. **Commits** (explicit paths, no `git add -A`, no push; keep the repair change and the bench/CI change as separate commits if practical):
   - `fix(repair): reuse pre diagnostic on unchanged mesh (CI-BENCH-1)`
   - `ci(bench): gate summary annotations + skip-perf verdict semantics (CI-BENCH-1)`
5. **Report**: append an `R2` section to `docs/phase3-fix18/ENGINEER_REPORT.md` (or add `ENGINEER_R2_REPORT.md`; state which) with `STATUS`, `SUMMARY`, `FILES`/commits, `RULING COMPLIANCE` (Q1/Q2), `TESTS` (commands + counts), `BENCH` (clean-worktree full `all` gate lines, medians/margins vs baseline, exit, wall time), `DIAGNOSTICS` (helper behavior: notice/error samples), `REGRESSIONS/DEVIATIONS`, `QUESTIONS`, `NEXT`.

If the clean-worktree full bench still fails any gate, do not hide it — report the gate lines; the coordinator rules next.
