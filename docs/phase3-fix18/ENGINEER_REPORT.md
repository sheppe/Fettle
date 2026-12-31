# phase3-fix18 — Engineer R1 report: bench G2 1M/2M attribution & profiling (CI-BENCH-1)

STATUS: DONE — diagnosis/profiling only; no repo code changed; R2 route decision requested.

## SUMMARY
- Confirmed the coordinator's attribution by measurement in a clean scratch detached
  worktree at HEAD (`4d60ad5`, same crates as `11a5b55`), with temporary timing
  instrumentation only in the scratch worktree (never committed):
  - On the clean subdivided-grid-cube inputs, repair makes **zero actions** and calls
    `diagnose_welded_polled` **2 times** (pre at `crates/repair/src/lib.rs:757` and
    post at `:1278`) with `check_self_intersections: true` and the 2,000,000-triangle
    bound. Each diagnose runs `count_self_intersections` once (BVH build + self
    traversal) -> **exactly 2 self-intersection checks per repair** for 100k/1M/2M.
  - 1M p50 5,765.9 ms: the two SI checks cost **4,295.7 ms (74.5% of total)**;
    full pre+post diagnose cost 4,864.4 ms (84.4%); kernel validation 774.9 ms
    (13.4%); weld 65.7 ms; read 35.4 ms; write 45.7 ms; other ~14 ms.
  - 2M p50 11,494.0 ms: the two SI checks cost **8,091.3 ms (70.4% of total)**;
    full pre+post diagnose 9,268.0 ms (80.6%); kernel 1,874.5 ms (16.3%); weld
    145.9 ms; read 90.5 ms; write 88.8 ms; other ~29 ms.
  - 5M sanity: `self_intersections_checked == false` on both pre and post; **0**
    `count_self_intersections`/BVH calls; pre/post diagnose (1.54 s + 1.58 s non-SI)
    and kernel (4.82 s) dominate -> stable 8,922.6 ms, matching the >2M skip.
- The 1M/2M inputs are unchanged by repair (`actions.len() == 0`). A scratch
  prototype that **reuses the pre diagnostic as post when no repair action touched
  the welded mesh** (cloning `pre`, applying the post-owned `input_vertices` /
  `loose_vertices` adjustments) measured p50 **3,354.3 ms @1M** and
  **6,794.5 ms @2M** — 32.9% / 32.1% under the 5,000 / 10,000 ms G2 gates, with
  self-intersection honesty unchanged (pre check still runs on the same mesh;
  `self_intersections_checked` still true; no special-casing).
- Recommendation: **Route A** (C1: reuse pre diagnostic on unchanged mesh). No
  threshold re-baseline is needed. Full candidate table and change surface below.

## PROFILING
### Setup / commands
- Clean scratch worktree: `git worktree add --detach
  ~/.hermes/cache/scratch/fettle-fix18/work HEAD` (HEAD `4d60ad5`; `git diff
  11a5b55..HEAD -- crates` empty).
- Temporary instrumentation (scratch only): `std::time::Instant` around
  `build_bvh` prep/nodes, `find_intersecting_pairs` build vs traversal, repair
  `weld_exact`, pre/post `diagnose_welded_polled`, and `validate_with_volume`,
  gated by `F18_PROFILE`; bench bucket filter `F18_BUCKET` also scratch-only.
- Build: `CARGO_TARGET_DIR=.../target cargo build --release -p fettle-bench` (51 s
  cold, incremental ~7 s).
- Run baseline: `F18_PROFILE=1 ./target/release/fettle-bench perf --reps 3 --json
  baseline_perf_r1.json` -> exit 1 (G2 FAIL as coordinator); raw logs in
  `~/.hermes/cache/scratch/fettle-fix18/{baseline_perf_r1.out,baseline_perf_r1.err}`.
- Run prototype C1 (scratch patch): `./target/release/fettle-bench perf --reps 3
  --json prototype_c1_perf_r1.json` -> exit 0, all buckets PASS; raw logs
  `prototype_c1_perf_r1.{out,err}`.

### Baseline perf p50 (Linux host, own run) vs coordinator
| Bucket | tris | own p50 baseline | coordinator p50 (REPRO) | gate |
|---|---:|---:|---:|---|
| 100k | 99,372 | 480.3 ms | 474.1 ms | <=5,000 PASS |
| 1M | 1,002,252 | **5,765.9 ms** | 5,937.7 ms | <=5,000 **FAIL** |
| 2M | 1,997,568 | **11,494.0 ms** | 11,737.3 ms | <=10,000 **FAIL** |
| 5M | 4,992,300 | 8,922.6 ms | 8,841.5 ms | <=30,000 PASS |

Own p50s agree with coordinator within ~3% (1M -2.9%, 2M -2.1%, 5M +0.9%),
confirming a deterministic post-fix13 cost regression, not a flake.

### Per-phase breakdown (median of 3 timed reps, 1 warm-up; ms)
| Metric | 100k | 1M | 2M | 5M |
|---|---:|---:|---:|---:|
| total p50 | 480.3 | 5,765.9 | 11,494.0 | 8,922.6 |
| read | 4.3 | 35.4 | 90.5 | 256.8 |
| repair total | 469.5 | 5,685.4 | 11,305.6 | 8,445.8 |
| write | 5.8 | 45.7 | 88.8 | 223.0 |
| weld_exact | 5.8 | 65.7 | 145.9 | 398.9 |
| pre diagnose total | 194.9 | 2,462.6 | 4,636.5 | 1,542.9 |
| post diagnose total | 191.3 | 2,401.8 | 4,631.5 | 1,577.3 |
| **both SI checks total** | **338.2** | **4,295.7** | **8,091.3** | **0** |
| — BVH build (both checks) | 45.2 | 534.4 | 1,201.7 | 0 |
| — traversal (both checks) | 293.0 | 3,761.3 | 6,889.6 | 0 |
| kernel validate | 69.7 | 774.9 | 1,874.5 | 4,817.1 |
| other repair (residual) | 1.3 | 14.0 | 29.1 | — |
| `self_intersections_checked` (pre/post) | true/true | true/true | true/true | false/false |
| `count_self_intersections` calls | 2 | 2 | 2 | 0 |
| repair actions | 0 | 0 | 0 | 0 |
| pairs found | 0 | 0 | 0 | 0 (unchecked) |

Note: residual is `repair_total - pre_diag - post_diag - kernel - weld` per rep
(1.3/14.0/29.1 ms); medians of components are shown independently and may differ
from median(pair sum) by a few ms. Read/write vary with page cache; repair
component is stable.

### Single self-intersection check cost (per call; build / traversal)
| Bucket | build/call | traversal/call | total/call | x2 both checks | % of total p50 |
|---|---:|---:|---:|---:|---:|
| 100k | 22.6 ms | 146.5 ms | ~169 ms | 338 ms | 70.4% |
| 1M | 267.2 ms | 1,880.7 ms | **~2,148 ms** | **4,296 ms** | **74.5%** |
| 2M | 600.9 ms | 3,444.8 ms | **~4,046 ms** | **8,091 ms** | **70.4%** |
| 5M | 0 (skipped) | 0 (skipped) | 0 | 0 | 0% |

### Diagnose call count (clean grid-cube path)
- `repair_with_control_impl`: 2 `diagnose_welded_polled` calls with
  `check_self_intersections=true` (pre line 757, post line 1278); each executes
  one `count_self_intersections` -> one `build_bvh` + one self traversal. No
  other diagnose/SI/BVH calls on this path: seam trigger skips (pre
  self_intersections==0), fill/merge/dangling skip (clean mesh), `TriangleIndex`
  is not built. The bench artifact `diagnose(&rm.mesh)` runs outside the timed
  loop with the default 50,000-triangle bound.
- 5M: same two diagnose calls but `n_tris > self_intersection_max_tris`, so no
  `count_self_intersections`/BVH; explains stable 5M time.

### Pre vs post diagnostic equality (clean/no-action inputs)
- Field-wise JSON diff of pre vs post diagnostics on the 100k clean cube: the
  **only** difference is `input_vertices` (298,116 raw STL soup positions vs
  49,688 welded mesh vertices); `loose_vertices` is 0 in both on clean input.
  The post path explicitly sets `post.input_vertices = mesh.positions.len()` and
  `post.loose_vertices = 0`, so cloning `pre` and applying those two overrides
  produces the identical serialized `Diagnostics`. All other fields
  (`triangles`, bbox, volume, shells, edges, fans, self_intersections,
  checked flag, warnings) are identical because the mesh passed to both diagnose
  calls is identical when no action touched it.

## ATTRIBUTION
- **Cause confirmed:** fix13 enabled repair's self-intersection diagnostic up to
  2,000,000 triangles (`REPAIR_SELF_INTERSECTION_MAX_TRIS`,
  `repair_diagnose_options`), and the repair pipeline runs that diagnostic twice
  (pre and post) on a clean mesh that has no repair actions. The duplicate post
  check is pure recomputation of the same welded mesh: it costs one full
  `count_self_intersections` (BVH build + traversal) plus the non-SI diagnostic
  work (edges/components/fans).
- **Cost shares (own medians):** 1M duplicate post diagnose = **2,401.8 ms**
  (41.7% of p50; of which post SI check ~2.15 s); 2M duplicate post = **4,631.5 ms**
  (40.3% of p50; post SI ~4.05 s). Including the required pre check, SI diagnostics
  are 74.5% / 70.4% of total. 5M skips the check entirely (`checked=false`,
  0 BVH/traversal) and is stable at 8.9 s; the 5M time is dominated by kernel
  validation (4.8 s) and non-SI diagnostics (3.1 s), not the regression.
- 100k has the same signature (two SI checks 338 ms of 480 ms = 70.4%), which is
  why it stayed under its 5 s gate but grew from ~132 ms pre-fix13 to ~474–480 ms.
- BVH build is only ~12–15% of SI time; self-traversal (coplanar/neighbouring
  AABB overlap checks in the median-split BVH) is ~87–85% of SI time.

## CANDIDATE OPTIMISATIONS
| # | Idea (general, no special-casing) | Expected saving (1M / 2M p50) | Semantics risk | Tests needed |
|---|---|---:|---|---|
| **C1** | **Reuse pre diagnostic as post when no repair action changed the welded mesh** (`geometry_changed == false`, i.e. `actions.is_empty()`; clone `pre`, set `input_vertices=mesh.positions.len()`, `loose_vertices=0`). Remove the duplicate full post `diagnose_welded_polled` on that path. | **2,401.8 ms / 4,631.5 ms** (saves whole post diagnose; prototype measured p50 **3,354.3 / 6,794.5 ms**) | Low-medium: only valid if no action implies mesh unchanged; honesty unchanged because the required pre SI check already ran on the exact same mesh and `self_intersections_checked` remains true. Post JSON must keep exact `input_vertices`/`loose_vertices` overrides (verified only diff on 100k). | Clean no-action report test comparing serialized post to fresh recompute/pre-adjusted; loose-input case; action/changed-mesh paths still recompute; fix13–16 fixtures; full repair/workspace tests and JSON copy checks. |
| C2 | Share one BVH build between pre and post (if post still recomputed) | ~267 ms / 601 ms (saves only second build; traversal still duplicated) | Low but **insufficient alone**: projected ~5.50 s / 10.89 s (2M still fails); subsumed by C1 | BVH reuse API tests; not worthwhile vs C1 |
| C3 | Skip only duplicate post SI traversal on unchanged mesh, still recompute non-SI post diagnostics | ~2.15 s / 4.05 s (leaves ~0.25–0.6 s post non-SI) | Medium: more branching/caching than C1; projected ~3.6 s / 7.45 s (less margin than C1) | Explicit unchanged gate + pair-count equality; extra post non-SI code path |
| C4 | General BVH traversal/build improvements (SAH/spatial split, leaf tuning, traversal pruning/order) | Build is only 9–10% p50; traversal is 60–65% p50 but risky to rewrite. With C1, remaining pre SI traversal (~1.9 s / 3.4 s) still dominates; not needed for target. | Medium-high: exact pair counts/caps and determinism must be preserved on dense fixtures; harder to review; no special-casing shapes | Pair-count golden tests, dense fixture parity (owlbear 1,029 etc), benchmark | 
| — | Skip/lower self-intersection bound, skip check on clean/manifold shapes, special-case grid cubes, lower thresholds, disable kernel validation | Would hide cost but **rejected / not allowed** by D-F18-2/D-F18-10 | Violates honesty/gate/benchmark protocol | — |

### C1 prototype measurement (scratch worktree only, not committed)
- Patch: in `repair_with_control_impl`, when `actions.is_empty()`, set `post =
  pre.clone()` with `input_vertices = mesh.positions.len()` and `loose_vertices
  = 0`; otherwise keep the existing post `diagnose_welded_polled`. Header/log
  diffs are scratch-only.
- `fettle-bench perf --reps 3` result: **exit 0**, G2 all PASS:

| Bucket | baseline p50 | C1 prototype p50 | gate | margin under gate |
|---|---:|---:|---|---:|
| 100k | 480.3 ms | **284.4 ms** | <=5,000 | 94.3% |
| 1M | 5,765.9 ms | **3,354.3 ms** | <=5,000 | **32.9%** |
| 2M | 11,494.0 ms | **6,794.5 ms** | <=10,000 | **32.1%** |
| 5M | 8,922.6 ms | **7,589.4 ms** | <=30,000 | 74.7% |

C1 also improves 5M because clean 5M has no actions and its duplicate non-SI
post diagnose (~1.58 s) is removed; 5M `checked=false` behavior is unchanged.
Prototype ran with the instrumented scratch build; reported medians are from
`prototype_c1_perf_r1.json` (3 timed reps + 1 warm-up each).

## RECOMMENDATION
**Route A — implement C1 (reuse pre diagnostic for post on unchanged mesh).**
- Projected medians on this host: **1M ~3.35 s** (vs 5.0 s gate -> 32.9% margin;
  below the 4.0 s target by 16.1%), **2M ~6.79 s** (vs 10.0 s gate -> 32.1%
  margin; below the 8.0 s target by 15.1%), **100k ~0.28 s**, **5M ~7.6 s** (no
  regression; actually faster). Even with coordinator-host ~2–3% slower p50s,
  margins remain >30% under the G2 thresholds. No need for Route B threshold
  re-baseline, no owner sign-off on numbers, no benchmark input changes.
- **Honesty preserved (D-F18-2):** self-intersection check still runs up to
  2,000,000 triangles (pre diagnose always runs; `check_self_intersections` and
  bound unchanged). C1 only avoids recomputing a diagnostic on the identical
  unchanged welded mesh; the report's `post.self_intersections_checked` is still
  true and all counts/notes/blocking semantics are identical. Dense/intermediated
  models with repair actions recompute post as before. No special-casing grid
  cubes.
- **Planned R2 change surface (Route A):**
  - `crates/repair/src/lib.rs` — in `repair_with_control_impl`, compute
    `geometry_changed` (or an explicit `mesh_dirty` flag set on real mutations)
    before post; if unchanged reuse `pre` clone with the two post-owned field
    overrides; otherwise keep post diagnose. Prefer explicit mutation flag or
    existing `actions.is_empty()` with a comment + regression proof; no new deps.
  - `crates/repair/**` tests — clean no-action report equality (post fields/JSON
    equal recomputed/pre-adjusted; `checked=true`), loose-input/action paths
    recompute, dense/fix13–16 fixtures unchanged; `cargo test -p fettle-repair`,
    `fettle-geom`, workspace.
  - D-F18-5 secondary (same R2, not needed for perf attribution):
    `crates/bench/src/main.rs` gate summary/annotations + `--skip-perf` verdict
    semantics with unit tests; `.github/workflows/ci.yml` bench step summary/
    annotations; optional small `scripts/bench-ci.sh`. No `crates/geom` changes
    needed; no threshold/docs changes under Route A.
- **RISKS / mitigations:**
  - `actions.is_empty()` becomes false only on repair actions; audit found all
    mutation sites push an action (seam, tolerance weld, degenerate/duplicate,
    nonmanifold, fill, bowtie/pinch, orientation, merge), and clean/no-action
    grids have 0 actions. To harden, R2 should track an explicit `mesh_dirty`
    boolean or compare a cheap digest; add tests for every mutating path.
  - Pre/post diagnostic serialization only differed in `input_vertices` on the
    tested clean mesh; R2 test must assert exact post JSON equality for the
    cloned/adjusted path (including 5M unchecked path and loose-vertex inputs).
  - Remaining cost is dominated by the single required pre SI traversal (~2.1 s
    1M / 4.0 s 2M) plus kernel validation; C4 (general BVH traversal improvement)
    is optional future headroom if hosts get slower, not required for target.
  - Full `all` gate/corpus/e2e not re-run in R1 (diagnosis only); coordinator
    reproduction already recorded exit 1 with exact gates; R2 must run the full
    clean-worktree `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e`
    to confirm exit 0/G2 PASS.
- **Route B (not recommended):** would require raising 1M/2M thresholds or
  re-baselining `crates/bench` constants + `scripts/check-bench-regression.py` +
  `docs/benchmarks/*` + docs; unnecessary because C1 restores >30% headroom
  honestly.

## RISKS
- Measurement noise: own single-host p50s differ from coordinator by ~2–3%;
  C1 margins are >30%, so this does not change the conclusion.
- Prototype was scratch-only and not tested against the full repair suite or
  dense fixtures in R1; R2 must run all tests/fixtures and verify byte/semantic
  report equality on clean paths and unchanged behavior on changed meshes.
- Uncommitted scratch changes live under `~/.hermes/cache/scratch/fettle-fix18/`
  and must never be landed; main tree has no code diff.
- Secondary D-F18-5 diagnostics work adds bench/CI surface; keep it separate
  from the repair-reuse change in review and tests.

## QUESTIONS
1. Confirm Route A (C1) and authorize R2 implementation; no Route B owner
   sign-off is needed (no threshold changes).
2. For R2, confirm the unchanged-mesh gate should use an explicit `mesh_dirty`
   flag (safer than relying only on `actions.is_empty()`), while preserving
   existing `geometry_changed = !actions.is_empty()` report semantics. No other
   open questions.

## NEXT
- Coordinator rules on Route A/C1; R2 implements the repair reuse + tests +
  D-F18-5 bench diagnostics/skip-perf semantics, runs clean-worktree full
  `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e` and all gates;
  tester verifies; push/CI bench confirmation.
