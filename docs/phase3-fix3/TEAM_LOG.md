# Phase 3.3 — TEAM LOG

## Kickoff — 2026-12-17

- Owner feedback after first large-model drag test:
  1. "When I try to click and drag a complex model like the Owlbear it does not drag smoothly. There's a delay between me clicking and dragging and it moving at all." — asked whether a ghost overlay or a more efficient move is better.
  2. "When I said I wanted to lock X/Y/Z I wasn't clear. I want them to be bound together so that if I choose to lock them, if I adjust one value the others scale the same amount."
- Coordinator recon (code): transform is already O(1) matrix math; the lag is the render path — `world_mesh()` CPU-transforms all vertices, `build_scene_geometry()` recomputes smooth normals and re-uploads buffers on every scene-version bump (every drag frame). `object_aabb()` is also O(vertices).
- Owner decisions (clarify):
  - R1 → **GPU-side transforms + cached buffers** (declined the ghost overlay; "GPU fix first, ghost as fallback" not chosen — pure GPU fix).
  - R2 → uniform scale = **multiply all three by the same factor, preserving current ratios** (not "all become the same value").
  - R3 → while linked, **only the centre uniform handle** (hide per-axis X/Y/Z).
- Charter/plan/status written; team dispatched (engineer W-A+W-B, UX copy, tester harness).

## Round 1 — dispatched

- @software-engineer: W-A renderer refactor (per-mesh GPU cache + per-object model matrix in shader + O(1) bbox + defer UiCache/diagnostics during drag) and W-B uniform-scale link (single toggle, proportional factor, centre-handle-only while linked, validation kept).
- @ux-designer: link-toggle name/copy + status wording, `docs/phase3/ux.md` §10 + checks 48+, `docs/user-guide.md` scale-locks rewrite, CHANGELOG.
- @application-tester: perf drag harness case (rebuild-count + smoothness budget), uniform-scale link cases, render-correctness regression, gate verdicts.

## Round 1 — results

### @ux-designer → DONE — commit `da6843a`
- Toggle label **`Lock proportions`** (single checkbox, default off, session-scoped, replaces `Lock X/Y/Z`); status `Scaled "{name}" (uniform) — factor {factor:.2}.`; §10 + checks **48–50**; §9 D6 superseded note; check 46 rewritten to validation-only; user-guide scale section rewritten (proportional examples); CHANGELOG/README/release notes updated.

### @application-tester → DONE (prep) — commit `dcce0cf`
- Baseline render captured from a **clean detached worktree at 76da7f8** (`tools/verify/results/phase3-fix3/round1/baseline_render.{png,json}`): fixture `render_scene.fettle` 3 objects 2,408 tris all non-identity transforms, 1280×800, viewport crop sha `b6161499…`, re-render 0 diff pixels, scene digest `601843a8…`.
- New `tools/verify/ui_harness/src/fix3.rs`: `render_baseline`, `render_correctness_regression` (+ `tools/verify/phase3_fix3_render_compare.py`), `large_mesh_drag_perf` (602,112-tri runtime grid, 40 steps <5 s, rebuild-count placeholder), `uniform_scale_link` (2,1,1→4,2,2→8,4,4 exact), `scale_gizmo_linked_centre_only`; `scale_axis_locks` delegates to W-B when `Lock proportions` present.

### @software-engineer → DONE — commits `d1654b3`, `45ff867`
- **W-A `d1654b3`:** per-mesh GPU cache keyed by stable FNV-1a mesh digest (`Object::mesh_digest`, cached local bbox); identity-space `GpuVertex` (pos+normal), smooth normals computed once per mesh; per-object uniform `{model, normal (inverse-transpose upper 3×3, singular-safe), color_flags}`; VP uniform kept; world-space grid/bed/axes pipeline separate; legacy 0.001 mm world quantisation retained in-shader for pixel-identical output; `world_bbox()` transforms 8 bbox corners O(1); `sync_during_gesture()` defers heavy UiCache/diagnose/volume to release; render path no longer calls `world_mesh()`. Knobs: `ViewportRenderer::mesh_rebuild_count`, `FettleApp::mesh_rebuild_count()`, `FettleApp::mesh_rebuild_digest()` / `viewport::mesh_rebuild_digest(scene, smooth)`.
- **W-B `45ff867`:** `Lock proportions` checkbox (exact §10 tooltip); fields show cumulative per-axis scales; linked edit `factor = new/current` applied to all three (ratios preserved, zero/non-finite/≤0 guarded); status `Scaled "{name}" (uniform) — factor {factor:.2}.`; per-axis handles hidden/inert while linked, centre-only; hint `Lock proportions is on — use the centre handle.` (not in ux.md → UX syncing); uncheck restores.
- Self-check: **139 tests** (127 + 12), fmt/clippy clean, SPDX 74/74; render parity ≤1e-6 across identity/translate/rotate/non-uniform/combined; non-uniform+rotation normals correct; cached bbox parity; digest stable under transform/colour/selection, changes on mesh; `uniform_scale_link` 9/9, `scale_gizmo_linked_centre_only` 4/4, `render_correctness_regression` 6/6 (viewport pixel-identical, **diff_pixels 0**); `large_mesh_drag_perf`: 602,112 tris, 40 steps **0.0485 s**, live centers 115/117/119/122, final delta 10 mm, 1 undo (sole failing check = tester placeholder `f3_large_mesh_zero_full_mesh_rebuilds_transform_only` hardcoded false → wire in Round 2); owlbear real-mesh drag smoke: **30 steps 0.0233 s**, dx 8.00 mm, status exact `Moved "Owlbear_01_32mm" by (8, 0, 0) mm — origin (8, 0, 0) mm.`, offscreen GPU mean **1.070 ms**, p50 0.726, p95 1.762, max 1.804 (30 frames, RTX 3060 Ti Vulkan); legacy harness regression all green (workflow 69/69 … gizmo_live_preview 8/8).

### Coordinator → Round 2 dispatch
- `a8d571e` ignore generated `.stl` outputs under `tools/verify/results/**`. UX: sync hint copy `Lock proportions is on — use the centre handle.` + string audit. Tester: independent G1/G2 verification, wire rebuild-count check to engineer knobs, owlbear smoke, regression suite, `round2/VERDICT.md`.

## Round 2 — independent verification at `5129b9a`

### @ux-designer → DONE — commit `5129b9a`
- String audit: all match (label, tooltip, uniform status, validation error, hint); no old `Lock X/Y/Z` in code. Hint copy added to ux.md §10/check 50, user guide, CHANGELOG. check_docs 27/27; 101 links 0 broken.

### @application-tester → DONE — commit `63fd06d` (final verdict `round2/VERDICT.md`)
- **G1 PASS:** `large_mesh_drag_perf` 5/5 (602,112 tris, 40 steps **0.023225 s**, delta [10,0,0] mm, `mesh_rebuild_count` 0/0/0, digest invariant 6341325161376194890, changes on Add Cylinder); `owlbear_drag_smoke` 2/2 (fresh USB copy sha `c5bc0dd6…`, 1,680,604 tris, 30 steps **0.036355 s**, live dx 8.0 mm, exact status, undo +1, rebuild 0/0/0); independent offscreen 2M-tri perf **mean 0.9542 ms / p50 0.5930 / p95 1.8432 ms** (600 frames, RTX 3060 Ti Vulkan); render crop sha `b6161499…` == baseline, **diff_pixels 0**, `render_baseline` 5/5, `render_correctness_regression` 6/6.
- **G2 PASS:** `uniform_scale_link` 9/9 (2,1,1→4,2,2; →8,4,4; exact status; unlink `[2,4,4]` / `Scaled "Box 1" (x) — factor 0.25.`; settings empty; 0/NaN/−1/inf exact error, digest unchanged); `scale_gizmo_linked_centre_only` 4/4 (linked X/Y/Z inert + exact hint; centre 1.30 uniform; unlink X 1.24); `scale_axis_locks` 9/9.
- Regression: **139 tests**, fmt/clippy clean, SPDX 74/0, docs 27/27, CI 16/16 (28 pins), packaging 32/32, robustness 13/13, cli_gate 26/26; harness group all green (workflow 69/69, gizmo_drag 2/2, gizmo_numeric 7/7, undo_redo 8/8, picking 6/6, camera_nav 26/26, nav_presets 19/19, busy_indicator 4/4, deep_repair_offer 3/3, pan_invert_toggle 9/9, gizmo_shortcuts 9/9, gizmo_live_preview 8/8, fix2_robustness 4/4, combine_fallback_copy 1/1, async_boolean 14/14, stress 11/11).
- Code spot-check: 0 `unsafe`; render path uses digest cache + 144 B per-object uniform; no `world_mesh()` in render; `world_bbox()` O(1); `sync_during_gesture` defers heavy cache; cache pruned (bounded); normal matrix identity fallback for singular/non-finite; scale_field_apply guards. **Defects: none.**
- Residuals: kittest has no wgpu state (rebuild counter anchored by pure cache/digest tests + offscreen perf); real-window smoothness human-owned; selected-object CLI pixel render not feasible (flags unit-tested); full-window PNG differs only in fps text; prior residuals unchanged.

### Coordinator — closure
- `PHASE3_3_REPORT.md` written; STATUS finalized; skill `fettle` updated. Push of `76da7f8..HEAD` pending the next user-present turn (unattended push is blocked).
