# Phase 3.7 — Round 4 Findings: T3.1–T3.4 ticket fixes re-verified + matrix update

**Verified HEAD:** `02f9786` (engineer `980a00a` cut, `a0c2692` emboss, `3a02677` hollow, `f0a9e7c` simplify retry). Release workspace + harness rebuilt at HEAD (`fettle` 12:38:51, `fettle-app` 12:38:54) before measuring. All six ticket cells re-run through the same matrix scripts as baseline (`tools/verify/phase3_7_baseline_matrix.py`), outputs independently checked with `tools/verify/check_mesh.py --json`.

## T3.1 — Cut (owlbear_repaired|cut, z=24.000004 keep top) — PASS

- Matrix script exactly `{"cmd":"cut","plane":{"axis":"z","offset":24.000004},"keep":"top"}`.
- **exit 0, wall 13.233 s** (engineer claim 14.561 s; faster); **867,834 tris** (engineer claim exact); output z range **24.0 → 48.0**; result line **`Cut: keep top at z = 24 mm — "owlbear_repaired" → "owlbear_repaired top" (867,834 tris, 22,785.7 mm³).`**
- Independent `check_mesh.py --json`: **watertight True**, closed_manifold True, orientation_consistent True, **boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, orientation_inconsistent_edges 0, degenerate_triangles 0**, **components 1**, signed_volume **22,785.667 mm³** (vs original 40,210.777; top-part volume −43.33%, sane for keeping top half).

## T3.2 — Emboss (owlbear_repaired|emboss, "F", size 6, depth 1, raised, top) — PASS

- Script `emboss text F, DejaVuSans, size 6.0, depth 1.0, mode raised, placement face top`.
- **exit 0, wall 18.572 s** (engineer claim 22.131 s; faster); **1,680,604 → 1,680,728 tris** (engineer claim 1,680,728 exact); status **`Embossed "F" on "owlbear_repaired" — raised 1 mm, 1 glyph.`**
- Independent `check_mesh.py --json`: **watertight True**, all checked defect counts **0** (boundary/nm/nmv/orientation/degenerate), **components 1**, signed_volume **40,215.809 mm³** vs original 40,210.777 → **+5.032 mm³** (engineer +5.03 mm³, raised material).
- **Placement verified on the actual planar patch (old ±off-centre issue fixed):** extracted new glyph geometry (vertices z > 48.01): z spans **48.0 → 49.0**, xy bbox **[-1.967, 0.547] × [-14.327, -9.953]**, centroid **(-0.747, -11.926)**. The input's extreme +z planar patch centroid (area-weighted) is **(-0.687, -12.133)** — glyph centroid sits within **0.22 mm** of the real patch; the bbox centre (0,0) is ~**12.1 mm** away (engineer describes patch as ~5.8 mm off-centre; either way the glyph is on the off-centre patch, not bbox centre). Old behaviour failed with `emboss result is self-intersecting` (floating glyph/two shells); new output is one watertight component. `ops_basic::emboss_top_centres_on_actual_planar_face_not_bbox_center` also passes.

## T3.3 — Hollow (owlbear_repaired & large_creature, thickness 1.0) — PASS

- **`owlbear_repaired|hollow`: exit 0, wall 35.564 s** (engineer 31.967 s); **3,361,208 tris** (claim exact); status **`Hollowed "owlbear_repaired" — 1 mm wall (method: offset).`**; independent check_mesh: **watertight True**, all checked defect counts **0**, **components 2** (outer + cavity), signed_volume **10,941.703 mm³** (claim 10,941.70; volume −72.79% vs original, cavity confirmed).
- **`large_creature|hollow`: exit 0, wall 11.411 s** (engineer 11.431 s); **5,424 → 9,210 tris** (claim exact); status **`Hollowed "large_creature" — 1 mm wall (method: offset).`**; check_mesh: **watertight True**, all checked defect counts **0**, **components 2**, signed_volume **4,035.469 mm³** vs 4,423.984 (−8.782%; claim 4,035.47, 8.8% cavity).
- **`high_genus_100k|hollow`: honest_fail 0.112 s, exit 1**, exact copy **`hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset.`**; script stopped at command 2; no output written. Impossibility stands: 0.5 mm solid walls between 1.5 mm holes give max inradius 0.25 mm (< 1 mm wall), so a 1 mm inward offset/cavity cannot exist; honest rejection retained.

## T3.4 — Simplify high-genus (high_genus_100k|simplify, ratio 0.5) — PASS

- **exit 0, wall 1.198 s** (claim 1.198 s exact); **130,572 → 128,112 tris (−1.9%)** (claim exact); independent check_mesh: **watertight True**, boundary/nm/nmv/orientation/degenerate **0**, components 1, signed_volume **46,728.9999996 mm³** vs 46,729.0 → **0.0% volume change**.
- **Result copy correct:** stdout exactly **`Simplified "high_genus_100k" — 130,572 → 128,112 tris (−1.9%), volume change 0.0%.`** — reports achieved reduction **−1.9%**, does **not** claim the requested 50%; matches check-66 carve-out (success watertight ≤1% volume) and copy honesty requirement.

## Carve-out + non-regression cells (all same behaviour as baseline)

- `bumpy_noisy_3_888|emboss`: **honest_fail 0.046 s** — `the target has no planar face at the requested placement.`
- `bumpy_noisy_3_888|settle`: **honest_fail 0.034 s** — `no planar face was found to settle on.`
- `thin_wall_40k|hollow`: **honest_fail 0.115 s** — `wall thickness 1 mm leaves no cavity in "thin_wall_40k". Use a thinner wall.`
- `owlbear_repaired|simplify` (no regression from retry change): **success 10.576 s**, **1,680,604 → 837,836 tris (−50.1%)**, watertight True, all checked defects **0**, **components 1**, volume **40,188.7136 mm³** vs 40,210.7767 → **−0.0549%**; status `Simplified "owlbear_repaired" — 1,680,604 → 837,836 tris (−50.1%), volume change 0.1%.`

## Guard-honesty spot checks

- **Emboss clean-target self-intersection guard intact:** `crates/ops/src/emboss.rs:781-786` rejects `inspect.self_intersecting && !target_self_int && !cleaned_applied` with `emboss result is self-intersecting`; inherited-flag exception only applies when the target already reports self-intersection. `ops_basic` 8/8 passed (incl. `emboss_raised_and_engraved`, `emboss_top_centres_on_actual_planar_face_not_bbox_center`) and goldens 22/22 passed.
- **Cut invalid case still honest-fails:** `cut` on large_creature at z=100 (plane outside mesh) → **exit 1**, stderr **`error: command 2 (cut): the plane does not cross the mesh interior.`**, script stopped at command 2, no output.
- **Box hollow golden unchanged:** `cargo test -p fettle-ops --test golden -- --nocapture` → **`golden: checked 22/22 cases`**, `golden_meshes_match` passed (includes `hollow_box_and_settle_and_relief`); `ops_basic` 8/8 (incl. `hollow_box_and_settle_and_relief`, `hollow_rejects_no_cavity_and_accepts_thin_cavity`, `hollow_sdf_fallback_path_is_strict_and_named`).

## MATRIX — updated counts from actual outcomes (`baseline.json`)

**50/50 classified at HEAD `02f9786`: success 40, honest_fail 4, n_a 6, not_run 0** (previous Round 3: success 35, honest_fail 9, n_a 6). Reclassified cells: `owlbear_repaired|cut` success 13.233 s; `owlbear_repaired|emboss` success 18.572 s; `owlbear_repaired|hollow` success 35.564 s; `large_creature|hollow` success 11.411 s; `high_genus_100k|simplify` success 1.198 s; `owlbear_repaired|simplify` refreshed success 10.576 s. Remaining honest_fail 4: owlbear? none — `bumpy_noisy_3_888|emboss`, `bumpy_noisy_3_888|settle`, `thin_wall_40k|hollow`, `high_genus_100k|hollow`. N/A 6 = lithophane on all six fixtures.

## G4 — regression

At HEAD `02f9786`:
- `cargo test --workspace`: **201 passed / 0 failed / 0 ignored** (engineer 201 confirmed).
- `cargo fmt --all --check` exit **0**; `cargo clippy --workspace --all-targets -- -D warnings` exit **0**.
- SPDX **82/82**; license headers **82/82**; `check_docs` **27/27**.
- Goldens **22/22** (`golden: checked 22/22 cases`); `ops_basic` **8/8**.
- Full harness group: **44 cases, 338/339 checks**, **43 cases pass, 1 fail** (`round4/group/summary.txt`): all fix6/fix7/async/simplify/render/drag/drop/gizmo/camera/nav/stress/memory/perf/etc pass including async_simplify 8/8, simplify_cancel 5/5, simplify_guard_checks 3/3, owlbear_simplify_async 3/3, async_boolean 14/14, workflow 68/69. **Only failure:** `workflow::export_stl_geometry` expected 1,268 tris / 34,317.108 mm³, got **1,300 tris / 34,313.644 mm³** (watertight check passed). This workflow path includes the emboss-then-cut fixture; geometry shift is consistent with the intended T3.2 planar-patch placement change (and T3.1 cut cleanup) on a non-symmetric fixture — stale hardcoded expectation in `tools/verify/ui_harness/src/scenarios.rs:345`, not a failure of the new guard/watertight checks. Needs owner/engineer confirmation before updating the golden.

## Defects

**None** in the four ticket fixes. Non-product residual: harness `workflow::export_stl_geometry` hardcoded geometry (1,268→1,300 tris, volume −3.464 mm³, still watertight) is stale after the intended emboss-placement/cut changes (see G4).

## Artifacts

- `tools/verify/results/phase3-kernel/baseline.json` (50/50 updated)

- `tools/verify/results/phase3-kernel/round4/FINDINGS.md`, `round4/{build_release_workspace.log,harness_build.log,matrix_run.log,emboss_goldens.log,ops_basic.log,ops_basic_list.txt,cut_invalid_script.json,cut_invalid_report.json,cut_invalid.stdout,cut_invalid.stderr,workspace_tests.log,fmt.log,clippy.log,license.log,check_{spdx,docs}.{json,log},group/{summary.txt,*.json,*.stdout}}`
- Generated STLs stay in `~/.hermes/cache/scratch/fettle-p37-matrix/` (incl. `owlbear_repaired__{cut,emboss,hollow,simplify}/out.stl`, `large_creature__hollow/out.stl`, `high_genus_100k__{simplify,hollow}/out.stl`).
- Commit under `tools/verify` (`test(phase3.7): Round 4 — T3.1–T3.4 re-verified ...`).
