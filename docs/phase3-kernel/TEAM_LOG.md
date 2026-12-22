# Phase 3.7 — TEAM LOG

## Kickoff — 2026-12-21

- Owner approved implementation of `docs/phase3-kernel/PLAN.md` with explicit quality bar: "robust, well-written, SECURE code… I expect the coding team to iterate on the code in order to produce the best possible implementation."
- Owner answered all four open questions (D10): ≤60 s target (longer OK with live feedback); percent indicators preferred over timers in general; `meshopt` approved pending probe; invalid-input carve-out agreed.
- Owner question answered: "kernel work" = Fettle repo only (`crates/kernel` wraps manifold-rust 0.19.8; `crates/repair` decimation); no upstream manifold-rust changes.
- Phase 0 dispatched: researcher (P0-C/A4 probe + A2 chunk measurements → `RESEARCH.md`), tester (P0-A corpus + P0-B baseline matrix), engineer (Phase 1 groundwork: `Decimator` trait extraction, zero behaviour change — the probe's winner drops in without rework).
- Coordinator note: plan's Phase 0 exit said "owner shown results before build work"; owner pre-approved implementation with iteration, so groundwork proceeds in parallel with the gates; all verdicts still reported here and in STATUS.

## Round 1 — @researcher → DONE (P0-C/A4 + A2) — commit `4ac6fc3`
- **A4 PASS:** `meshopt` 0.7.0 (MIT OR Apache-2.0, MSRV 1.87, maintained; FFI-over-C++ caveat — our code stays unsafe-free; pin `=0.7.0`). API conventions verified empirically (target_count = tris×3 indices; target_error relative to extents).
- **A1 FAIL (single-shot):** owlbear 50% in 1.5–3 s (vs ~250 s), volume 0.056% — but 387 nm edges / 12 nm verts / 321 dup faces; upstream meshoptimizer #699 ("output of simplification is not guaranteed manifold"). cleanup + deep repair leave 11 nm edges. All SimplifyOptions variants + multipass same class. fast_qec not on crates.io.
- **A2 PASS (timing/design):** chunked locked slabs K=12: per-chunk 57–162 ms, cancel latency ≤0.16 s, total 1.04×, quality parity — ready once quality gate passes.
- **Salvage identified:** post-surgical-dedupe defects are 6 boundary + 46 degree-4 balanced pinch edges + 16 nm verts (~0.006%) → targeted pinch repair probe dispatched to engineer (R2).

## Round 1 — @software-engineer → DONE (groundwork) — commit `60e223a`
- `Decimator` trait + `ToleranceDecimator` (bisection moved into kernel, legacy errors preserved), `KernelError::Cancelled`, hostile-input tests (170 workspace tests; coordinator re-ran kernel+repair suites 32/32 green).

## Round 1 — @application-tester → PARTIAL (P0-A/P0-B) — commit `ca5386e`
- P0-A complete (6 fixtures, fact sheets). P0-B 40/50 cells: success 29 / honest_fail 6 / n_a 5 / not_run 10 (owlbear ×8 + merges at budget cutoff; no fabricated results).
- **New Phase 3 tickets:** hollow fails on large_creature + high_genus (valid models); simplify destroys 94.5% volume on high_genus (thin walls); thin_wall hollow / bumpy emboss+settle are correct honest errors.
- Owlbear simplify cell = the salvage work in flight; remaining cells + merges to run at the committed HEAD in the next round.

## Coordinator decisions
- Descope NOT accepted yet — owner goal is success on valid models; salvage probe (bounded, gated) is the iteration path. If salvage fails its gates, descope recommendation goes to the owner.
- Baseline json schema note: cell statuses land in `baseline.json` as captured; matrix re-run (G3) after implementation lands.

## Round 2 — @software-engineer → TASK-A PASS, TASK-B LANDED (`0c129a5`, `6e9d2ae`, `5111367`)

**Task A gates (probe, quoted):** owlbear 1,680,604 tris → meshopt 50% → surgical dedupe (839,602 tris: boundary 6, nm_edges 46, nm_verts 16, dup 0) → pinch repair (split 113, fills 7) → **839,626 tris, strict watertight (all diagnostics 0), volume vs original 0.0561%, repair drift 0.0000%, pipeline 4.65–4.72 s** (single-shot). Controls: no-repair fails (387 nm edges / 321 dups); sloppy-decimator + repair rejected by defect budget (watertight false). Generality: noisy grid 0.4→watertight; bumpy 100k, bumpy 60k hi-freq, torus 65k, multi_shell 80k, large_creature all watertight + ≤1% volume. Disclosed boundary: high_genus_100k (0.5 mm walls) & thin_wall_40k reject honestly (walls below meshopt's 1% error scale — volume guard).

**Task B landed:** `0c129a5` MeshoptDecimator (single-shot + chunked locked K=12 slabs, progress, cancel between chunks, `=0.7.0` pin); `6e9d2ae` `crates/repair/src/pinch.rs` (756 ln: dedupe, sliver nudge, degree-4/fan splitting, DP boundary fill, bounded budgets, deterministic, no RNG/unsafe) + simplify pipeline (>50k: meshopt → dedupe → pinch repair → existing guards; ≤50k unchanged); `5111367` progress/cancel through engine/worker/CLI (`--simplify-algorithm auto|tolerance|meshopt`), BusyKind::Simplify now `Simplifying… X% · t s` + working `Cancel operation` → `Cancelled. Scene unchanged.`; other ops unchanged.

**Self-check:** 189 tests (170 + 19), fmt clean, clippy `-D warnings` exit 0, SPDX 82/82. Release smoke: owlbear chunked 1,680,604 → 839,630 tris, −50.04%, volume 0.0557%, watertight, 25 progress calls ending 1.0, simplify 9.259 s; CLI repair --simplify 20.36 s exit 0.

**Coordinator next:** tester R2 independent verification (G1/G2 + remaining baseline cells + harness updates for new percent/cancel copy) + UX R2 (§14/§13 copy updates).

## Round 2 — @ux-designer → DONE (`ee2a3b1`)

- ux.md §14 "Phase 3.7 — complex-model simplify + percent progress + cancel (D10)" + checks 63–66: pinned busy copy `Simplifying… {pct}% · {elapsed:.1} s` (integer %, monotonic, 100% only at success; transient pre-tick `Simplifying… {elapsed:.1} s` fallback), Cancel operation wired for Simplify (`Cancelled. Scene unchanged.`), other five ops unchanged (`Cancel unavailable`), §13 audit table annotated, check 58/61 rewritten, CLI semantics (`--simplify-algorithm auto|tolerance|meshopt`, invalid/without---simplify exit 2), owlbear-scale check 66 (watertight, ≤1% volume, ≤60 s). check_docs 27/27.

## Round 2 — @application-tester → PARTIAL (G1/G2 PASS, 2 defects) — commit `b46872a`

- **G1 PASS (functional):** real owlbear CLI release run: exit 0, **20.347 s** wall, 1,680,604 → 839,630 tris (−50.04%), independent `check_mesh.py --json`: **watertight True, boundary/nm/nmv/inconsistent/degenerate/dup all 0**, volume 0.0557%; UI harness `owlbear_simplify_async` 3/3: op 10.80 s, dispatch 14 ms, 3,634 steps (max 415 ms), busy `Simplifying… 0.0 s` → `100% · 10.4 s`, `Cancel operation` shown; synthetic `async_simplify` 8/8 percent monotonic `[0,6,12,19,25,31,38,38,44,50,56,62,69,75,75,95,95,100]`; ≤50k sync path unchanged; CLI `auto/tolerance/meshopt` + invalid → exit 2 exact usage error.
- **G2 PASS:** `simplify_cancel` 5/5 on 750k-tri mesh: cancel clicked at `6% · 0.1 s`, **latency 2.00 ms**, status `Cancelled. Scene unchanged.`, digest/tris/undo unchanged; 8.0 s / 346 stale steps produced no effects.
- **Matrix 47/50:** success 32, honest_fail 9, n_a 6, not_run 3 (owlbear repair/deep_repair, merge_owlbear_base). **New owlbear tickets:** hollow honest_fail (`wall thickness may be too thick…`), **cut honest_fail (`plane cut produced a non-watertight part`)**, **emboss honest_fail (`emboss result is self-intersecting`)**; settle + simplify + merge_creature success.
- **DEFECTS:** **P1** raw non-watertight input no longer rejected up front on the meshopt branch (`simplify.rs:109-132` lacks the strict-watertight input check that the tolerance kernel enforced via NotClosed → `Could not simplify: mesh is not watertight — run repair first.`; raw owlbear simplifies straight to success). **P2** owlbear simplify output fragmented: **connected_components 27** (1×837,836 + 1×1,450 + 1×142 + 24 tiny closed shells of 4–26 tris) though watertight+volume pass → drop orphan fragments.
- Harness updates in `fix6.rs` for §14 (percent regex routing, check 58/61 rewrites) + `fix7.rs` registered.

## Round 3 — @software-engineer → DONE (`19e9970`, `aab57bd`) — both defects fixed

- **P1 (`19e9970`):** shared strict-watertight input precondition in `simplify_to_target_with_algorithm` before any algorithm branch — `mesh is not watertight — run repair first` for Auto/Tolerance/Meshopt identically (incl. identity-target requests); canonical copy propagated through engine/CLI/scripts/app mapping; transactional (scene/undo unchanged). Tests: non_watertight_input_is_rejected_for_all_algorithms, …identity_target_too, scene+cli guard tests, app mapping.
- **P2 (`aab57bd`):** fragment source measured: pinch repair's fan/sheet splits + boundary fills created the 26 debris shells (meshopt+dedupe output = 1 component). `crates/repair/src/pinch.rs::drop_orphan_components(mesh, expected_components)` — when output components > input shells, keep the N largest (deterministic), drop the rest, re-weld; no-op when ≤ (multi-shell preserved); wired after strict guard, volume recomputed post-prune. **Owlbear: 27 → 1 component [837,836 tris], vol 0.0549%, strict all-0; multi_shell 4 components preserved.**
- Self-check: 196 tests (189+7), fmt clean, clippy -D warnings exit 0, SPDX. Tester round 3 dispatched to re-verify both + finish matrix (3 not_run cells).

## Round 3 — @application-tester → PARTIAL, defect fixed; P3 ruled NOT a defect (`d312de5`)

- **DEFECT-1 PASS (P1):** raw owlbear via UI harness `simplify_guard_checks` 3/3: exact `Could not simplify: mesh is not watertight — run repair first.` — dialog closed, 2.086 s, tris/digest/undo unchanged; `fettle run` script exit 1 canonical copy both ratio + identity target.
- **DEFECT-2 PASS (P2):** CLI `fettle repair Owlbear_fixed.stl --simplify 0.5` → 22.482 s, 1,680,604 → **837,836 tris**, volume 0.0549%, independent check_mesh: **connected_components 1**, watertight True, all strict diagnostics 0; multi_shell 4 components preserved; large_creature 1; harness owlbear_simplify_async 3/3: op 12.203 s, 4,039 steps (max 487 ms), `100% · 11.7 s`, shells 1.
- **MATRIX 50/50 classified:** success 35, honest_fail 9, n_a 6, not_run 0. Round-3 cells: owlbear repair 14.05 s ✓, deep_repair 22.85 s ✓, merge_owlbear_base 31.15 s ✓ (2 disjoint shells, exact volume sum). Owlbear passes: simplify, settle, repair, deep_repair, both merges. **Phase 3 tickets: cut, emboss, hollow on owlbear; hollow on large_creature + high_genus_100k; simplify volume on high_genus_100k.** Correct honest fails (carve-out): thin_wall_40k hollow (1 mm wall), bumpy_noisy emboss/settle (no planar face).
- **G4:** 196 tests 0 fail; fmt/clippy/SPDX/license 82/82; check_docs 27/27; harness 44 cases **339/339 checks**.
- **P3 (CLI canonical copy on `fettle repair raw --simplify`) — coordinator ruling: NOT a defect.** `docs/phase1/ux.md:56` documents the CLI repair-then-simplify skip copy `Simplification skipped: the mesh still has remaining issues.` (exit 1) when repair leaves issues; accepted in phase3-fix6 round 3 as honest refusal; the CLI repair command runs repair first, so the simplify input guard is never reached (unit/engine coverage exists; `fettle run` script + UI do emit the canonical copy). My round-3 brief's parenthetical over-reached. No code change.

## Round 4 — @software-engineer → Phase 3 tickets all landed (`980a00a`, `a0c2692`, `3a02677`, `f0a9e7c`)

- **T3.1 CUT (`980a00a`):** raw kernel Intersect on owlbear @ z=24 produced boundary 7/degenerate 5/nm verts 8; cut.rs now shares `booleans::finish` validation (bounded `cleanup_boolean_output` retry, strict re-check, kernel validation, self-intersection policy). Release repro: exit 0, **14.561 s**, 867,834 tris, watertight, components 1, all diagnostics 0.
- **T3.2 EMBOSS (`a0c2692`):** two causes — inherited self-intersection flag on the repaired owlbear rejected unconditionally; named-face placement used bbox centre at max.z but the only +z planar patch is 5.8 mm off-centre (glyph floated → 2 shells). Fix: area-weighted centroid of aligned planar triangles on the extreme plane (bbox coord preserved; goldens unchanged); inherited self-intersection allowed only when the target already reports it (clean targets still reject new ones); bounded cleanup fallback. Repro: exit 0, **22.131 s**, 1,680,728 tris, watertight, 1 component, volume +5.03 mm³ (raised material), all diagnostics 0.
- **T3.3 HOLLOW (`3a02677`):** owlbear — inner shell valid but inherited self-intersection flag + 4.16M-tri subtract non-watertight → direct two-shell boundary (outer + reversed inner) for large/inherited-flag targets; kernel subtract first for small clean targets (goldens unchanged). **owlbear exit 0, 31.967 s, 3,361,208 tris, watertight, 2 shells (outer+cavity), vol 10,941.70 mm³, all diagnostics 0.** large_creature — offset folded on thin relief → convex-erosion fallback (`fettle_kernel::erode_by_ball`, bounded) → strict inner shell → two-shell hollow: exit 0, **11.431 s**, 9,210 tris, watertight, 2 shells, vol 4,035.47 vs 4,423.98 (8.8% cavity). high_genus_100k — **1 mm wall proven impossible**: 0.5 mm solid walls/1.5 mm holes → every interior point within ≤0.5 mm of a boundary (offset inverts, SDF shell is whole solid, radius-1 erosion empty); honest too-thick copy retained + test.
- **T3.4 SIMPLIFY high_genus (`f0a9e7c`):** probe: default 1% error collapses (65,286 tris, vol −67.5%); 0.002–0.005 same; cliff ~0.0014 (0.00125 → 127,704, strict, vol 0.165%). Adopted deterministic retry schedule `[0.01, 0.005, 0.0025, 0.00125]` when the volume guard trips (bounded 4 attempts, progress bands, cancel between attempts; `MeshoptDecimator::with_target_error`). Repro: exit 0, **1.198 s**, 130,572 → 128,112 tris (−1.9%), vol 0.0%, watertight, 1 component, diagnostics 0.
- **Self-check:** 201 tests (196+5), fmt/clippy clean, SPDX 82/82, no unsafe, goldens 22/22, existing honest guards intact. Tester round 4 dispatched for independent re-run of the six cells + regression.

## Round 3 (UX) — @ux-designer → DONE (`85a7d3f`)

- CHANGELOG [Unreleased] sibling bullet "Phase 3.7 — per-op robustness on complex models": Cut (boolean cleanup; owlbear 867,834 tris, watertight, 13.2 s), Emboss (planar-patch placement + inherited-flag; 1,680,728 tris), Hollow (two-shell direct solid + convex-ball erosion fallback; owlbear 3.36M tris 2 shells 72.8% cavity; large_creature 9,210 tris; honest too-thick retained for 0.5 mm walls), Simplify (error-scale retry `[0.01 → 0.005 → 0.0025 → 0.00125]`; high_genus −1.9% reported honestly). user-guide Cut/Hollow/Emboss/Simplify sections updated; `docs/releases/v1.0.0.md` "Complex models, all operations." highlight; ux.md §14 addendum (no check renumbering). check_docs 27/27.

## Round 5 (tester, Phase 4 close-out) — @application-tester → DONE (`f4194bd`)

- **Golden:** `workflow::export_stl_geometry` updated 1,268 → 1,300 tris / 34,317.108 → 34,313.644 mm³ — cause confirmed T3.2 emboss planar-patch placement (T3.1 cut cleanup doesn't touch already-watertight results); workflow 69/69.
- **T4.1 complex-op UI cases (fix7.rs, multi_shell_80k 81,920 tris):** complex_cut 0.42 s (41,976 tris, watertight, 4 comps, undo); complex_emboss 0.48 s (81,956 tris, 5 comps, undo); complex_hollow 0.89 s (163,840 tris, 8 comps = 4 outer + 4 cavities, vol 4,539.18, undo); complex_settle 3.59 s (81,920 tris, grounded, undo). All 4/4 checks: dialog closes at dispatch, elapsed-only busy, `Cancel unavailable`, max step < 500 ms, saved output independent check_mesh watertight all-0.
- **Final harness: 48 cases, 355/355 checks, 0 failures.** **G4 at `f6068d3`:** 201 tests 0 fail, fmt/clippy/license/SPDX 82/82, check_docs 27/27. **DEFECTS: none.**
