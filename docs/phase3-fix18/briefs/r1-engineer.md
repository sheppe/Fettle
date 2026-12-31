# R1 — software-engineer: phase3-fix18 diagnosis & profiling (bench G2 1M/2M regression, CI-BENCH-1)

Repo: `/home/sheppe/projects/fettle`. Read `docs/phase3-fix18/PLAN.md` and `docs/phase3-fix18/REPRO.md` first — authoritative for rulings D-F18-1…10. **R1 is diagnosis/profiling ONLY: do not change repo code; commit only `docs/phase3-fix18/ENGINEER_REPORT.md` with explicit paths; do not push.** Scratch prototypes/builds are fine (scratch dir `~/.hermes/cache/scratch/fettle-fix18/`).

## Standing orders — code (applies to code you propose or will land in R2)

**Produce well-written, robust, and SECURE code.**
- *Well-written*: idiomatic, consistent with the repo's style; names say what things are; small cohesive units; no dead code; comments explain why.
- *Robust*: validate every input; handle errors, edge cases and partial failure; no silent failures; clean up resources; include a test that would fail if the change regressed.
- *SECURE*: treat all input as hostile; never string-build SQL/shell/HTML; no secrets in code, logs or commits; least privilege; safe defaults; minimal, vetted dependencies.

**Iterate on the code to produce the best possible result.** The first working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run the tests, repeat. Report what each pass changed.

## What the coordinator already established (reproduce/verify, don't just trust)

- Clean detached worktree at `11a5b55`, exact CI steps (`cargo build --release --workspace` 2m08s; `scripts/gen-defects.sh`; `./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json ci-bench.json`) → **exit 1, `VERDICT: FAIL`** in 2m02s:
  - G1 PASS 310/310, G3 PASS merge/subtract 30/30, G4 PASS (30/30, 310/310, 5/5), P1-B e2e PASS 310/310.
  - **G2 perf 1M FAIL 5,937.7 ms (threshold 5,000; 1,002,252 tris); 2M FAIL 11,737.3 ms (threshold 10,000; 1,997,568 tris); 100k PASS 474.1 ms; 5M PASS 8,841.5 ms (threshold 30,000).**
- Pre-fix13 reference `docs/benchmarks/phase3-perf-run1.md`: 1M p50 2,117.6 ms, 2M 4,169.3 ms, 5M 10,752.2 ms; phase0-run2: 100k 131.9, 1M 1,644.0, 5M 8,989.5.
- Pattern: the three buckets **≤ 2,000,000 triangles (100k, 1M, 2M) are ~2.8–3.6× slower**; the 5M bucket (>2M) is unaffected. fix13 (`5008f69`, Dec 29 13:02) set `REPAIR_SELF_INTERSECTION_MAX_TRIS = 2_000_000` (`crates/repair/src/lib.rs:45`) and `repair_diagnose_options` (`:286–291`) enables `check_self_intersections`; `crates/geom/src/diagnose.rs:220` runs `count_self_intersections` (BVH built + self-traversed in `crates/geom/src/intersect.rs`, `find_intersecting_pairs`/`build_bvh`) when `n_tris <= self_intersection_max_tris`; `repair_with_control_impl` runs pre diagnose (`:768`) and post diagnose(s).
- CI history (public API): bench job 10 fails / 20 passes in the last 30 runs; after fix13 it flips between pass (`9cfd001`, `940b7bf`, `8debf7c`) and fail (`400fca3`, `e74d2ea` … `3c74ac1`) — consistent with local medians 17–19% over thresholds and runner variance. Treat as a **deterministic-ish G2 threshold breach**, not a runner-only flake.

## R1 tasks

1. **Confirm the attribution with measurements** (in a scratch clean worktree at HEAD; you may add temporary timing instrumentation there — never committed):
   - On the benchmark's clean grid-cube inputs at 1M/2M (see `run_perf` in `crates/bench/src/main.rs:1543+` — `grid_cube(n, 10.0)` subdivided), break the end-to-end time into read / repair / write and inside repair: how many `diagnose` calls run with self-intersection checking, and how long each `count_self_intersections` call takes (BVH build vs traversal if separable; `perf` may be available, or temporary `Instant` timers).
   - State exactly how much of the 1M/2M p50 is the self-intersection diagnostic (single check cost; how many checks; e.g. pre + post = ×2; any other diagnose calls in the repair passes).
   - Sanity: confirm a 5M input skips the check (`self_intersections_checked == false`), explaining its stable time.
2. **Evaluate general optimisation candidates** (compute expected p50 after each; preserve honesty per D-F18-2):
   - If repair leaves the mesh unchanged (clean input / zero actions), is the post diagnose recomputed identically? Could the pre result be reused (or a single BVH shared) without changing report fields/counts/notes (`self_intersections_checked`, `issues_*`, `result.watertight`, notes, JSON schema)? Check code paths (early return? post diagnose where?).
   - Can one BVH build serve pre and post, or skip a duplicate self-intersection pass when the mesh is unchanged? Any other duplicated heavy work in the ≤2M path (e.g. weld/edge index/BVH rebuilt per diagnose)?
   - Any general (non-special-case) speedup in `find_intersecting_pairs`/`build_bvh` reasonable within scope (e.g. build/traverse improvements), with risk assessment.
   - **Not allowed:** skipping the check on clean/manifold meshes, special-casing the grid-cube inputs, lower honesty bound below 2,000,000, or changing thresholds silently.
   - Estimate: projected 1M and 2M medians vs thresholds (targets 1M ≤ ~4.0 s, 2M ≤ ~8.0 s on this host, ≥20% margin); note 100k/5M impact.
3. **Recommend a route** (D-F18-3): **Route A** (optimisation — name files/functions, planned diff surface, tests, risks) or, if A cannot reach comfortable margin honestly, **Route B** re-baseline of 1M/2M G2 thresholds — include the measured numbers, proposed thresholds (median across repeated runs + margin), and every file that would need to change (`crates/bench` constants, `scripts/check-bench-regression.py` baseline assumptions, `docs/benchmarks/*`, docs). Give a clear recommendation and why.
4. **Report `docs/phase3-fix18/ENGINEER_REPORT.md`:** `STATUS: DONE|PARTIAL|BLOCKED`, `SUMMARY`, `PROFILING` (commands, medians, per-phase breakdown, #diagnose calls, single-check cost), `ATTRIBUTION`, `CANDIDATE OPTIMISATIONS` (table: idea → expected saving → semantics risk → tests needed), `RECOMMENDATION` (route + exact change surface + projected medians/margins), `RISKS`, `QUESTIONS`, `NEXT`. Commit only that file (`git add docs/phase3-fix18/ENGINEER_REPORT.md && git commit -m "docs(phase3-fix18): R1 profiling — G2 1M/2M cost breakdown and fix options"`), no push.

Do not implement the fix in R1; the coordinator rules on route A/B (and Route B numbers need owner sign-off). Keep the main working tree clean (scratch worktree for experiments).
