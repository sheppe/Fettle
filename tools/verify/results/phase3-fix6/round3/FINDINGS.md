# Phase 3.6 — Round 3 Findings: simplify strict-watertight guard

**Verified HEAD:** `2b76547` (`fix(phase3.6): enforce strict watertight output on simplify (cleanup + guard)`); clean code tree (coordinator working-tree `docs/phase3-fix6/{STATUS,TEAM_LOG}.md` untouched). Deep-repaired owlbear copy present at `~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl` (sha256 `ce6ab958…`, 1,680,604 tris). Evidence: `tools/verify/results/phase3-fix6/round3/`.

## Guard verdict — outcome (b) honest failure (closes Round-2 P1/P2)

Re-run of `owlbear_simplify_async` (1,680,604-tri repaired owlbear, 50%, long budget) now **fails honestly** instead of reporting a non-watertight success:

- Dispatch click step **15.99 ms**, dialog closes immediately; busy **`Simplifying… 0.0 s` … `Simplifying… 250.5 s`** (2,506 samples, no `%`); op wall **250.51 s** (total harness run 257.66 s incl. 4.26 s import); **95,754 harness steps** during op, max step **17.90 ms** (UI responsive, no freeze); `Cancel unavailable` seen, `Cancel operation` absent.
- Final status **exactly**: **`Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.`**
- Scene unchanged: **tris 1,680,604 → 1,680,604**, digest restored, **undo 1 → 1 (no undo entry)**; volume 40,210.7767 mm³ both before and after (0.0% change).
- Pre-simplify diagnostics: `strict_watertight=true`, triangles 1,680,604, boundary_edges **0**, non_manifold_edges **0**, non_manifold_vertices **0**, inconsistent_edges **0**, degenerate_triangles **0**, duplicate_faces **0**, shells **1**, inverted_shells **0**, volume 40,210.7767. Post-state diagnostics identical (unchanged scene). The kernel decimation + bounded cleanup could not produce a strict-watertight result, so the new guard rejects it and leaves the original untouched — no false success; no cleanup note (failure path; cleanup note not applicable).
- Synthetic large-mesh success still clean: `async_simplify` **8/8** on runtime bumpy 120k grid (n=100) → **60,000 tris** (`Simplified "bumpy100" — 120,000 → 60,000 tris (−50.0%), volume change 0.0%.`), busy 0.0→6.0 s, 2,482 steps, wall 6.917 s, max step 25.33 ms, dispatch 2.86 ms; result diagnostics **strict_watertight=true**, boundary/non-manifold/inconsistent/degenerate/duplicates **all 0**, shells 1, volume 997,979.02 mm³; undo restores 120,000/digest.

## Non-regression of honest paths

### Raw non-watertight owlbear still rejected up front (`simplify_guard_checks` 3/3)
Raw USB copy (sha256 `c5bc0dd6…`, 1,680,604 tris, pre-check `strict_watertight=false`): dispatch click **17.93 ms**, dialog closes, busy `Simplifying…` observed (`Cancel unavailable`), 642 steps, wall **1.798 s**; status exactly **`Could not simplify: mesh is not watertight — run repair first.`**; tris 1,680,604 unchanged, digest unchanged, undo 1→1 (no entry).

### Small sync Simplify (≤50k) still works and stays strict-watertight
Runtime icosphere fixture `small_ico.stl` (**5,120 tris**): `busy_after_sync=false`, dialog closes synchronously, click step 223.09 ms; status **`Simplified "small_ico" — 5,120 → 2,528 tris (−50.6%), volume change 0.4%.`**; tris 5,120 → **2,528**; diagnostics after: `strict_watertight=true`, boundary_edges **0**, non_manifold_edges **0**, non_manifold_vertices **0**, inconsistent_edges **0**, degenerate_triangles **0**, duplicate_faces **0**, shells 1, inverted_shells 0; volume 4,179.739 → 4,163.440 mm³ (independent 0.390% ≤1%); undo 1→2, Ctrl+Z restores 5,120 tris/digest.

### CLI consistency (fresh release binary at HEAD `2b76547`)
- **Pass:** `fettle repair small_ico.stl --simplify 0.5 -o cli_small_out.stl --json cli_small.json` → exit **0**, wall **0.286 s**; report `simplify: {applied: true, before_triangles: 5120, after_triangles: 2528, reduction_pct: 50.6, volume_change_pct: 0.39}` — identical numbers/status to app sync path. `tools/verify/check_mesh.py cli_small_out.stl`: **triangles 2528, watertight True, closed_manifold True, orientation_consistent True, boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, orientation_inconsistent_edges 0, degenerate_triangles 0, connected_components 1, signed_volume 4163.4397**.
- **Fail:** `fettle repair Owlbear_01_32mm.stl --simplify 0.5 …` → exit **1**, wall 16.911 s; normal repair reports `Result: Could not repair — 4 found, 0 fixed, 4 remaining … Mesh is NOT watertight.` and `Simplification skipped: the mesh still has remaining issues.`; JSON `simplify: {requested: true, applied: false, reason: "the mesh still has remaining issues"}`. CLI repairs first (normal repair cannot fix raw owlbear) and refuses to simplify; app rejects up front with `Could not simplify: mesh is not watertight — run repair first.` — both refuse honestly.

## G4 — regression at HEAD `2b76547`

- `cargo test --workspace`: **162 passed / 0 failed / 0 ignored** (incl. `simplify::tests::non_watertight_decimation_is_cleaned_or_rejected_honestly`, `subdivided_grid_cube_simplifies_after_weld`, `tests/simplify_guard.rs` 2 passed); fmt exit 0; clippy `-D warnings` exit 0; license **79/79**; SPDX **79/79**; check_docs **27/27**.
- Harness group: async_simplify **8/8**, async_modify_ops **2/2**, async_emboss **2/2**, async_lithophane **2/2**, async_settle **2/2**, simplify_guard_checks **3/3**, busy_indicator **4/4**, async_boolean **14/14**, large_mesh_drag_perf **5/5**, workflow **69/69**, camera_nav **26/26**, nav_presets **19/19**, picking **6/6**, undo_redo **8/8**, gizmo_drag **2/2**, gizmo_numeric **7/7**, fix2_robustness **4/4**, drag_drop_import **3/3**, drag_drop_overlay **5/5**, drag_drop_project_open **6/6**, drag_drop_unsupported **4/4**, drag_drop_probes **3/3**.

## Defects

**None** at HEAD `2b76547`. Round-2 P1/P2 (`Simplify` reporting success on a non-strict-watertight owlbear output) is **CLOSED**: independent `strict_watertight` guard is now enforced (cleanup + fallback honest failure) and verified on the real owlbear, synthetic large mesh, small sync path, raw owlbear and CLI.

## Residuals / notes

- Functional/perf note for owner/coordinator: the 1.68M-tri repaired owlbear can no longer be simplified to 50% through this path — it spends **250.51 s** (total run 257.66 s) then fails honestly with the original mesh unchanged. That satisfies the guard/D9 honest-failure contract (no freeze; UI responsive: 95,754 steps, max step 17.90 ms; live elapsed text), but if the owner needs owlbear simplification to succeed, kernel simplify/cleanup quality or a different tolerance strategy needs work; not a guard defect.
- Harness note: first Round-3 owlbear run (`cases/owlbear_simplify_async_harness_bug_first_run.json`) had our harness press Ctrl+Z after the honest failure, which undid the earlier import and made the post-check show 0 tris; fixed `fix6.rs` to only send Ctrl+Z on success and re-ran (final `cases/owlbear_simplify_async.json` now passes 3/3); first run also confirmed scene/digest/undo unchanged at failure (undo 1→1).
- No cleanup note is emitted on honest failure (correct—cleanup/success did not occur); success wording matches ux.md (`Simplified "{name}" — {b} → {a} tris (−{pct}%), volume change {v}%.`).

## Artifacts

`tools/verify/results/phase3-fix6/round3/{FINDINGS.md,cases/async_simplify.json,cases/async_modify_ops.json,cases/async_emboss.json,cases/async_lithophane.json,cases/async_settle.json,cases/simplify_guard_checks.json,cases/owlbear_simplify_async.json,cases/owlbear_simplify_async_harness_bug_first_run.json,cli_small.{json,stdout,stderr},cli_small_out.stl,cli_raw.{json,stdout,stderr},group/summary.txt,group/*.json,workspace_tests.log,simplify_unit_tests.log,build_release_workspace.log,harness_build.log,fmt.log,clippy.log,license.log,check_{docs,spdx}.{json,log}}`; source `tools/verify/ui_harness/src/{fix6.rs,scenarios.rs,lib.rs}`. Generated fixtures/out dirs in `~/.hermes/cache/scratch/fettle-p36-round3-out`; small icosphere fixture copy at `~/.hermes/cache/scratch/fettle-p36/small_ico.stl`.
