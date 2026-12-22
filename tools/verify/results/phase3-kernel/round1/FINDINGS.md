# Phase 3.7 — Round 1 (P0-A corpus + P0-B baseline matrix) — FINDINGS

**Status: PARTIAL** — P0-A complete; P0-B **40/50 cells captured** (all five non-owlbear input fixtures fully classified; 10 cells `not_run` at the tester run-time-budget cutoff: `owlbear_repaired` ×8 ops + both merge cells). Owlbear simplify was still executing at **3:47 elapsed** when stopped (compare Round-3 evidence at the same simplify code: honest failure after 250.5 s, 95,754 UI steps). No numbers are invented for unrun cells; they are recorded as `not_run` in `baseline.json`.

**Baseline:** requested HEAD `e052bd7`; docs charter commit `df24469` was HEAD when the matrix binary was built (release binary `target/release/fettle`, mtime 08:22:38); engineer commit `60e223a refactor(phase3.7): decimator seam (zero behaviour change)` landed at 08:29:36 during the run (not in the matrix binary). Regression suite ran at `60e223a`.

## P0-A — corpus (`tools/verify/results/phase3-kernel/corpus.json`)

All six fixtures independently verified with `tools/verify/check_mesh.py --json`; every fixture is strict watertight with boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, orientation_inconsistent_edges 0, degenerate_triangles 0, non_finite_triangles 0.

| fixture | tris | bytes | components | signed volume mm³ | sha256 | storage |
|---|---:|---:|---:|---:|---|---|
| owlbear_repaired.stl | 1,680,604 | 84,030,284 | 1 | 40,210.777 | `ce6ab958cd82…` | scratch (`~/.hermes/cache/scratch/fettle-p37-corpus/`, >2 MB; copied from `fettle-p36/Owlbear_fixed.stl`, sha verified) |
| large_creature.stl | 5,424 | 271,284 | 1 | 4,423.984 | `9a56573d032d…` | committed `tools/verify/corpus/complex/`; copied read-only from owner USB (`Bases/mz4250 bases/large_creature.stl`) |
| bumpy_noisy_3_888.stl | 3,888 | 194,484 | 1 | 5,825.312 | `27029c2b4240…` | committed `tools/verify/corpus/complex/`; recipe: welded `grid_cube(18, 18.0)` + radial perturbation amp 0.05, seed 3 (LCG state=(1103515245*s+12345)%2^31, u=(s>>8)/2^23, factor=1+0.05*(2u−1) about centre (9,9,9)); generator `phase3_7_make_corpus.py::gen_bumpy` |
| high_genus_100k.stl | 130,572 | 6,528,684 | 1 | 46,729.000 | `9f080eb7890b…` | scratch; generator: plate 161.5×161.5×4 mm with 80×80=6,400 square through-holes (genus 6400, hole 1.5 mm, wall 0.5 mm, margin 1.0 mm), explicit welded topology |
| multi_shell_80k.stl | 81,920 | 4,096,084 | 4 | 16,746.100 | `48013d5b0bb6…` | scratch; 4 disjoint icospheres r=10, subdiv 5 (4×20,480), centres (0,0,0),(50,0,0),(0,50,0),(50,50,0) |
| thin_wall_40k.stl | 39,996 | 1,999,884 | 1 | 1,440.000 | `8f83c323baff…` | scratch (≤2 MB but kept scratch for uniform regeneration); closed slab 60×60×0.4 mm (0.4 mm wall < 0.8 mm warning), top/bottom n=99 |

Recipes + per-fixture full fact sheets in `corpus.json`; generator `tools/verify/phase3_7_make_corpus.py`. No owner USB files were written.

## P0-B — baseline matrix (40/50 cells; `tools/verify/results/phase3-kernel/baseline.json`)

Method: release CLI `fettle run <script.json> -o <scratch dir> --json report.json` for Simplify/Hollow/Cut/Emboss/Settle/Merge; `fettle repair [--deep] --json` for Repair/Deep Repair; outputs independently checked with `check_mesh.py --json`. Full per-cell scripts, stdout/stderr tails, report summaries, output triangle/watertight/volume facts are in `baseline.json`; large output STLs stay in `~/.hermes/cache/scratch/fettle-p37-matrix/`. Inputs: all strict watertight as above.

Classification counts over 50 planned cells: **success 29, honest_fail 6, n_a 5, not_run 10** (no `error` cells among run cells). Every successful output with an output mesh was independently **watertight=True**, boundary 0, non-manifold 0/0.

### Matrix (run cells; classification / wall s / out tris / watertight / volume change % / exact reason where non-green)

| fixture | Simplify 50% | Hollow 1 mm | Cut Z-mid keep top | Emboss "F" 1 mm | Lithophane | Settle Auto | Repair | Deep Repair |
|---|---|---|---|---|---|---|---|---|
| large_creature | success 0.28 s, 5,424→508, wt True, 0.0% | **honest_fail 2.84 s** `hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset.` | success 0.05 s, 2,846, wt True, −50.0% | success 0.11 s, 5,462, wt True, +0.0997% | N/A | success 0.07 s, 5,424, wt True, 0.0% | success 0.08 s, 5,424, wt True, 0.0% (clean) | success 0.13 s, 5,424, wt True, 0.0% (clean) |
| bumpy_noisy_3_888 | success 0.24 s, 3,888→1,940, wt True, −0.8655% | success 9.33 s, 34,318, wt True, −67.4829% (2 shells) | success 0.03 s, 2,158, wt True, −50.0298% | **honest_fail 0.03 s** `the target has no planar face at the requested placement.` | N/A | **honest_fail 0.03 s** `no planar face was found to settle on.` | success 0.06 s, 3,888, wt True, 0.0% | success 0.11 s, 3,888, wt True, 0.0% |
| thin_wall_40k | success 4.21 s, 39,996→12, wt True, 0.0% | **honest_fail 0.15 s** `wall thickness 1 mm leaves no cavity in "thin_wall_40k". Use a thinner wall.` | success 0.25 s, 20,004, wt True, −50.0% | success 1.01 s, 40,008, wt True, +0.3062% | N/A | success 1.83 s, 39,996, wt True, 0.0% | success 0.42 s, 39,996, wt True, 0.0% | success 0.70 s, 39,996, wt True, 0.0% |
| high_genus_100k | **honest_fail 11.22 s** `volume change 94.50% exceeds the 1% limit.` | **honest_fail 0.15 s** `hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset.` | success 2.07 s, 129,292, wt True, −50.0% | success 1.79 s, 130,668, wt True, +0.0101% | N/A | success 6.30 s, 130,572, wt True, 0.0% | success 0.33 s, 130,572, wt True, 0.0% | success 0.57 s, 130,572, wt True, 0.0% |
| multi_shell_80k | success 4.88 s, 81,920→40,408, wt True, −0.0971% (4 comps) | success 1.01 s, 163,840, wt True, −72.8941% (8 comps) | success 0.32 s, 41,976, wt True, −50.0% (4 comps) | success 0.40 s, 81,956, wt True, +0.0303% (5 comps) | N/A | success 4.22 s, 81,920, wt True, 0.0% (4 comps) | success 0.40 s, 81,920, wt True, 0.0% (4 comps) | success 0.52 s, 81,920, wt True, 0.0% (4 comps) |
| owlbear_repaired | **not_run** (was executing at 3:47 cutoff; prior Round-3 harness evidence at same simplify code: honest failure 250.5 s, original unchanged) | not_run | not_run | not_run | not_run | not_run | not_run | not_run |

Merge cells: **not_run** — `merge_owlbear_base` (owlbear_repaired + large_creature base; prior Phase 3.2 evidence: combined 1,686,012 tris, watertight, volume 44,634.76 mm³) and `merge_creature_base` (large_creature + synthetic cylinder Ø16×20 mm “creature” standing on the base; interpretation documented in runner). Both cells are defined in `baseline.json` as `not_run`.

### Quality observations on green cells (not classified as failures)

- **Simplify target overshoot on flat/planar meshes:** large_creature 5,424→508 tris (**−90.6%**, requested 50%, volume 0.0%, watertight); thin_wall_40k 39,996→12 tris (**−99.97%**, requested 50%, watertight, volume ~0.0%). Bumpy mesh hit 1,940/3,888 (50.1%); multi_shell 40,408/81,920 (49.3%); high_genus failed volume guard. The tolerance-bisection path can over-collapse planar meshes; derived ticket below.
- **Hollow on multi_shell / bumpy:** succeeds with 2 shells / 8 shells (outer+inner per original shell), watertight, volume reduction 67%/73% — plausible per-shell hollowing; geometry is preserved.
- **Geometry-bound honest failures:** large_creature hollow 1 mm on a 2.21 mm-thick base and thin_wall hollow 1 mm on a 0.4 mm slab, and high_genus hollow 1 mm where the solid between holes is only 0.5 mm wide — these are physically too thick for the part; the rejection copy is honest and the scene is unchanged. Still listed as tickets-to-triage per brief (“every non-green valid-input cell”).
- **Bumpy emboss/settle:** bumpy cube has all six faces radially perturbed (no exact planar face), so top-face Emboss and default Settle honestly reject with no planar face. Emboss placement on non-planar targets and settle on organic targets are expected Phase 3 robustness areas (owlbear not yet run).

## Derived Phase 3 ticket list (from cells measured so far)

1. **T3.1 — Simplify: high-genus / high-valence complexity fails volume guard** (`high_genus_100k|simplify`, 11.22 s, honest fail `volume change 94.50% exceeds the 1% limit.`). New decimator must preserve volume ≤1% and watertight on 6,400-hole topology (target 50% = 65,286 tris).
2. **T3.2 — Simplify ratio precision on planar / low-feature meshes** (`large_creature` 5,424→508 = −90.6%; `thin_wall_40k` 39,996→12 = −99.97% at requested 50%; output is watertight and volume-preserving but target count is missed by a wide margin). Direct target-count decimator should hit requested ratio ± tolerance, with guard consistency.
3. **T3.3 — Owlbear 50% simplify** (existing blocker; cell not captured this round at baseline — Round 3 evidence: honest failure after 250.5 s; Phase 1 new decimator must make it succeed watertight ≤1% volume within budget). Matrix cell to be completed next round with the fresh build.
4. **T3.4 — Hollow on complex/high-tri targets cannot offset** (`large_creature|hollow` 2.84 s, `high_genus_100k|hollow` 0.15 s: `hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset.`). Triage geometry-bound thickness (thin base, 0.5 mm wall spacing) vs tolerance/SDF strategy; owlbear hollow not yet run. Preserve “too thick for this part” boundary for genuinely impossible thickness; make feasible 1 mm offsets succeed.
5. **T3.5 — Emboss and Settle on non-planar organic meshes** (`bumpy_noisy_3_888|emboss`: `the target has no planar face at the requested placement.`; `settle`: `no planar face was found to settle on.`). Triage named-face fallback/plane placement for emboss and largest-planar-face selection for settle on perturbed/organic surfaces (owlbear equivalents not yet run).
6. **T3.6 — Complete P0-B matrix for owlbear_repaired ×8 ops and both merge cells** (not run at cutoff); rerun all 50 cells on the fixed build after Phase 1–3 land (G3 re-run requirement), including harness async Simplify path (Round-3 harness evidence covers UI responsiveness at the current simplify code).

## Regression

At HEAD `60e223a` (engineer decimator-seam commit landed mid-run; zero behaviour change): `cargo test --workspace` **170 passed / 0 failed / 0 ignored**; `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; license headers **80/80**; `tools/verify/phase4/check_docs.py` **27/27**. (Matrix CLI binary built 08:22:38 at `df24469` before the seam commit; `baseline.json` records `head_observed: df24469`; head moved to `60e223a` at 08:29:36. Round-3 harness evidence at same simplify code: owlbear honest failure 250.51 s, 95,754 steps, max step 17.90 ms, strict-watertight guard, undo unchanged.) No further regression/harness group run was possible before the time-budget cutoff.

## Artifacts

- `tools/verify/results/phase3-kernel/{corpus.json,baseline.json,round1/FINDINGS.md,round1/{workspace_tests.log,fmt.log,clippy.log,license.log,check_docs.log}}`
- `tools/verify/phase3_7_make_corpus.py` (deterministic fixture generator), `tools/verify/phase3_7_baseline_matrix.py` (matrix runner, incremental JSON save, `--only` resume)
- Committed small corpus: `tools/verify/corpus/complex/{large_creature.stl,bumpy_noisy_3_888.stl}`; scratch-only corpus and matrix outputs: `~/.hermes/cache/scratch/fettle-p37-corpus/`, `~/.hermes/cache/scratch/fettle-p37-matrix/`.
- Commit: `test(phase3.7): P0-A complex corpus + P0-B baseline matrix (40/50 cells; owlbear/merge not_run at budget cutoff)`.
