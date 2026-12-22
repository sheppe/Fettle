# Phase 3.7 — Kernel & Operations Robustness for Complex Models: Report

**Date:** 2026-12-22 · **Baseline:** `e052bd7` · **Final verified HEAD:** `f6068d3` (`f4194bd` tester round-5 verification; code unchanged since `02f9786`) · **Charter:** `CHARTER.md` · **Plan:** `PLAN.md` · **Independent verdicts:** `tools/verify/results/phase3-kernel/round{1–5}/FINDINGS.md`

## Verdict

**RESOLVED (AGENT-VERIFIED).** Every operation now works on the 1.68M-tri owlbear-class model: Simplify 50% completes in ~12–22 s to a strict-watertight 837,836-tri result with percent progress and a working Cancel; Hollow, Cut and Emboss succeed on the same mesh; the baseline matrix is 50/50 classified with 40 successes, 4 documented carve-outs (genuinely impossible inputs) and 6 N/A (lithophane). All gates G1–G4 pass on independent tester evidence; 201 workspace tests and a 48-case / 355-check UI harness are green.

## Owner ask

> "I want all of these operations to work on all models, including complex models." — plus D10: ≤60 s budget (longer OK with live feedback), percent indicators preferred over timers, `meshopt` approved if the probe passes, invalid-input carve-out confirmed, Fettle-repo-only scope, SECURE quality bar (iterate to the best implementation).

## What was broken

- `simplify` wrapped `Manifold::simplify(tolerance)` — tolerance-clustering decimation with no topology guarantee on organic meshes. On the repaired owlbear 50% it failed after ~250 s with an honest watertight error (`PHASE3_6_REPORT.md`).
- Kernel modify ops were monolithic: no progress callback, no cancel hooks → elapsed-only timers and `Cancel unavailable`.
- The baseline matrix (P0-B) exposed real success gaps beyond Simplify: **Cut** on the owlbear failed (`plane cut produced a non-watertight part`), **Emboss** failed (`emboss result is self-intersecting`), **Hollow** failed on owlbear, large_creature and high_genus (`wall thickness may be too thick…`), and **Simplify** on high_genus tripped the volume guard (94.5%).

## Implementation

### Phase 1 — decimation engine (`0c129a5`, `6e9d2ae`, `19e9970`, `aab57bd`, `f0a9e7c`)

`meshopt = "=0.7.0"` (MIT, pinned; FFI over C++, our code `unsafe`-free). The single-shot probe failed strict watertightness (387 nm edges / 321 dups — upstream meshoptimizer #699), so the adopted pipeline is:

1. **Chunked locked decimation** — K=12 locked slabs (`MeshoptDecimator`), progress callback after each chunk, cancellation token polled between chunks (per-chunk 57–162 ms; cancel ≤0.16 s; total overhead 1.04×).
2. **Surgical dedupe** — exact-duplicate face removal.
3. **Bounded pinch repair** — `crates/repair/src/pinch.rs` (756 lines): sliver nudge, degree-4 fan/sheet splitting with consistent endpoint pairing, deterministic DP boundary fill; bounded budgets, no RNG, no unsafe. Turns 46 pinch edges + 6 boundary + 16 nm verts into 0.
4. **Existing guards unchanged** — strict watertightness (with one bounded `cleanup_boolean_output` retry), volume ≤1%, honest failure copy.
5. **Orphan-fragment prune** — `drop_orphan_components`: when output components exceed the input shell count, keep the N largest (deterministic); no-op for intentional multi-shell inputs (multi_shell stays 4 shells).
6. **Input precondition restored** — strict-watertight input required for all algorithms (`Could not simplify: mesh is not watertight — run repair first.`), identical across UI, CLI and scripts.
7. **Error-scale retry** — when the volume guard trips: `[0.01 → 0.005 → 0.0025 → 0.00125]` (bounded 4, progress bands, cancel between attempts). Thin high-genus plate now simplifies honestly to its achievable −1.9% (vol 0.0%) instead of tripping.

### Phase 2 — progress + cancellation (`5111367`)

- Simplify busy text: **`Simplifying… {pct}% · {elapsed:.1} s`** — percent-first (D10), monotonic, 100% only at success; `Cancel operation` wired → `Cancelled. Scene unchanged.`; stale worker results discarded by the generation guard. Other five ops keep elapsed-only text and honest `Cancel unavailable` (their kernels have no hooks).
- CLI: `--simplify-algorithm auto|tolerance|meshopt`; invalid value → exit 2 usage error.
- UX: `docs/phase3/ux.md` §14 + checks 63–66 (58/61 amended); user guide + CHANGELOG.

### Phase 3 — per-op tickets (`980a00a`, `a0c2692`, `3a02677`, `f0a9e7c`)

| Ticket | Root cause | Fix | Verified result |
|---|---|---|---|
| **T3.1 Cut** | raw kernel intersect on owlbear left boundary 7 / degenerate 5 / nm verts 8; cut never reused the boolean cleanup path | `booleans::finish` shared: bounded `cleanup_boolean_output` retry, strict re-check, validation | exit 0, 13.2–14.6 s, **867,834 tris**, watertight, 1 comp, vol 22,785.67 mm³ |
| **T3.2 Emboss** | (a) inherited self-intersection flag of the repaired target rejected unconditionally; (b) named-face placement used bbox centre while the only +z planar patch is ~12 mm off-centre → glyph floated, 2 shells | area-weighted centroid of aligned planar triangles on the extreme plane; inherited flags allowed only when the target already has them; bounded cleanup fallback | exit 0, 18.6–22.1 s, **1,680,728 tris**, watertight, 1 comp, vol +5.03 mm³; glyph centroid 0.22 mm from patch centroid |
| **T3.3 Hollow** | owlbear: inner shell valid but inherited flag + 4.16M-tri subtract non-watertight; large_creature: offset folded on thin relief; high_genus: 1 mm wall geometrically impossible (0.5 mm solid walls) | direct two-shell solid (outer + reversed inner) for large/inherited-flag targets; convex-ball erosion fallback (`erode_by_ball`, bounded) for thin relief; kernel subtract unchanged for small clean targets (goldens 22/22) | owlbear exit 0, 31.97–35.6 s, **3,361,208 tris**, watertight, 2 shells, vol 10,941.70 mm³ (72.8% cavity); large_creature 9,210 tris 11.4 s; **high_genus honest-fail retained** (impossibility proven: max inradius 0.25 mm < 1 mm) |
| **T3.4 Simplify @ high_genus** | default 1% error collapses the 0.5 mm-wall plate (94.5% volume); cliff ~0.0014 | error-scale retry schedule (above) | exit 0, 1.198 s, 130,572 → **128,112 tris (−1.9%, reported honestly)**, vol 0.0%, watertight, 1 comp |

## Gates (independent tester evidence)

| Gate | Result |
|---|---|
| **G1** owlbear simplify 50% within budget | **PASS** — final: 1,680,604 → **837,836 tris** (−50.1%), **1 connected component**, watertight (boundary/nm/nmv/degenerate/dup all 0), vol **0.0549%**, CLI **22.48 s** / UI op **12.20 s** (4,039 steps, max 487 ms), percent `Simplifying… X% · t s` → `100% · 11.7 s`, undo restores |
| **G2** cancellation | **PASS** — `simplify_cancel` 5/5 on 750k-tri mesh: cancel at `6% · 0.1 s`, latency **2.00 ms**, `Cancelled. Scene unchanged.`, digest/tris/undo unchanged; 8.0 s / 346 stale steps inert |
| **G3** matrix re-run | **PASS** — 50/50 classified: **40 success**, 4 honest carve-outs, 6 N/A (lithophane). Round-4 re-verified ticket cells and round-3 owlbear repair 14.05 s, deep_repair 22.85 s, merge 31.15 s |
| **G4** full regression | **PASS** — 201 tests / 0 fail; fmt, clippy `-D warnings`, license 82/82, SPDX 82/82, check_docs 27/27; harness **48 cases / 355/355 checks** (incl. 4 new complex-op UI cases: cut 0.42 s, emboss 0.48 s, hollow 0.89 s, settle 3.59 s on 81,920-tri multi_shell) |

## Documented boundaries (honest failures kept)

- `thin_wall_40k` hollow → `wall thickness 1 mm leaves no cavity in "thin_wall_40k". Use a thinner wall.` (correct—1 mm is the wall itself).
- `bumpy_noisy_3_888` emboss / settle → no planar face at the requested placement (correct).
- `high_genus_100k` hollow at 1 mm → proven impossible: 0.5 mm solid walls between 1.5 mm holes means every interior point is ≤0.5 mm from a surface (offset inverts, SDF shell is the whole solid, radius-1 erosion empty).
- `high_genus_100k` simplify → only −1.9% achievable at watertight ≤1% volume; reported honestly (result copy shows actual reduction).
- Walls below the decimation error scale (~0.5 mm) may be refused with the volume-change message rather than a broken mesh.

## Residuals

- `Cancel unavailable` remains for Hollow / Cut / Emboss / Lithophane / Settle (kernel hooks not in scope; honestly labelled).
- Carry-over from earlier phases: real-iGPU 60 fps clause, manual XWayland drag-and-drop, public CI status.
- Release artifacts (0.1.0 tarball/AppImage/Flatpak) not rebuilt this phase; v1.0.0 tag held per beta-trial gate.
- Push of Phase 3.7 commits pending owner sign-off.

## Artifacts

- Commits (chronological): `df24469` charter · `60e223a` Decimator seam · `4ac6fc3` research memo · `b2e5d60` round 1 · `0c129a5` meshopt decimator · `6e9d2ae` pinch repair + simplify pipeline · `5111367` progress/cancel wiring · `ee2a3b1` UX §14 + checks 63–66 · `b46872a` tester R2 · `19e9970` P1 input guard · `aab57bd` P2 orphan prune · `d312de5` tester R3 · `980a00a` T3.1 cut · `a0c2692` T3.2 emboss · `3a02677` T3.3 hollow · `f0a9e7c` T3.4 simplify retry · `0dd130a` tester R4 · `85a7d3f` UX R3 docs · `f4194bd` tester R5 (golden + T4.1 UI cases) · docs/status/team-log commits through `f52f82b`.
- Findings: `tools/verify/results/phase3-kernel/round{1–5}/FINDINGS.md`; matrix `baseline.json` (50/50); harness `tools/verify/ui_harness/src/fix7.rs`.
- Spec: `docs/phase3/ux.md` §14; docs: user-guide, CHANGELOG, `docs/releases/v1.0.0.md`.
