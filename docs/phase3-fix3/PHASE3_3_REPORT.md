# Phase 3.3 — UI Feedback Round 3: Report

**Date:** 2026-12-17 · **Baseline:** `76da7f8` (Phase 3.2 PASS, pushed) · **Charter:** `docs/phase3-fix3/CHARTER.md` · **Plan:** `PLAN.md` · **Independent verdict:** `tools/verify/results/phase3-fix3/round2/VERDICT.md` (commit `63fd06d`)

## Verdict

**AGENT-VERIFIED PASS** — G1 (renderer perf + render correctness) and G2 (uniform-scale link) PASS on independently verified builds at `5129b9a`; no defects found. Residuals are harness/human owned only (real-window subjective smoothness; kittest has no wgpu state so the rebuild counter is anchored by pure-digest tests + offscreen perf).

## Owner feedback → what shipped

| # | Owner issue | Ruling | Implementation |
|---|---|---|---|
| 1 | Click-drag on a complex model (Owlbear, 1.68M tris) lags — delay between press and movement; asked ghost vs efficient | **R1 → GPU-side transforms + cached buffers** (ghost declined) | Per-mesh GPU vertex/index cache keyed by stable FNV-1a mesh digest (`Object::mesh_digest`); identity-space `GpuVertex` (pos+normal), smooth normals computed once per mesh; per-object uniform `{model, normal (inverse-transpose upper 3×3, singular-safe), color_flags}` (144 B) applied in the vertex shader; VP uniform kept; grid/bed/axes separate world-space draw; legacy 0.001 mm quantisation kept in-shader for pixel parity. O(1) drag paths: `world_bbox()` from 8 cached-local-bbox corners; `sync_during_gesture()` defers heavy UiCache/diagnostics/volume to release; render path never calls `world_mesh()`. |
| 2 | Scale "lock" meant X/Y/Z **bound together** (uniform), not per-axis freeze | **R2 → proportional factor**, **R3 → centre handle only** while linked | `Lock X/Y/Z` checkboxes replaced by single **`Lock proportions`** toggle (default off, session-scoped). Linked: editing any axis computes `factor = new / current` and applies it to all three (ratios preserved, zero/non-finite guarded); fields show cumulative per-axis scales; status `Scaled "{name}" (uniform) — factor {factor:.2}.`; per-axis scale handles hidden/inert, centre uniform handle only; hidden-handle drag hint `Lock proportions is on — use the centre handle.`; unchecking restores per-axis. Validation unchanged: `Scale factors must be positive numbers.` |

## Gate evidence (independent, at `5129b9a`)

| Gate | Verdict | Numbers |
|---|---|---|
| **G1** perf | PASS | `large_mesh_drag_perf` 5/5 — 602,112 tris (30,105,684 B) runtime grid, 40 pointer steps **0.0232 s** (< 5 s budget), delta [10,0,0] mm, **`mesh_rebuild_count` 0/0/0**, `mesh_rebuild_digest` invariant under transform/selection-clear and changes on Add Cylinder; `owlbear_drag_smoke` 2/2 — fresh copy (sha `c5bc0dd6…`, 1,680,604 tris), 30 steps **0.0364 s**, live dx 8.0 mm, exact status `Moved "Owlbear_01_32mm_round2" by (8, 0, 0) mm — origin (8, 0, 0) mm.`, undo +1, rebuild 0/0/0, digest invariant; independent offscreen perf at 2M tris: mean **0.9542 ms**, p50 0.5930, p95 1.8432 ms (600 frames, RTX 3060 Ti Vulkan). |
| **G1** render correctness | PASS | `render_baseline` 5/5, `render_correctness_regression` 6/6 — viewport crop sha `b6161499…` identical to the pre-refactor baseline, **diff_pixels 0**, state/camera/viewport/world-mesh match; world-math parity ≤ 1e-6 (identity/translate/rotate/non-uniform/combined); normals correct under non-uniform scale; singular normal-matrix fallback; colour/selection flags unit-tested. |
| **G2** uniform scale link | PASS | `uniform_scale_link` 9/9 — `Lock proportions` present/default off, `Lock X/Y/Z` absent, tooltip verbatim; [2,1,1]→[4,2,2] and 4→8 ⇒ [8,4,4], status exactly `Scaled "Box 1" (uniform) — factor 2.00.`; unlink independent `[2,4,4]` / `Scaled "Box 1" (x) — factor 0.25.`; toggle absent from settings.json on reload; 0/NaN/−1/inf rejected with exact error and unchanged digest. `scale_gizmo_linked_centre_only` 4/4 — linked: X/Y/Z handles inert + exact hint; centre drag factor 1.30 uniform + status; unlink restores X factor 1.24. `scale_axis_locks` (delegated) 9/9. |

**Regression suite at `5129b9a`:** workspace **139 passed / 0 failed** (127 + 12 new); fmt clean; clippy `-D warnings` exit 0; SPDX 74/74; checkers docs 27/27 · CI 16/16 (28 pins) · packaging 32/32; `phase3_fix2_robustness.py` 13/13; `phase3_fix2_gate.py` 26/26 (deep repair/merge untouched); harness group all green (workflow 69/69, gizmo_drag 2/2, gizmo_numeric 7/7, undo_redo 8/8, picking 6/6, camera_nav 26/26, nav_presets 19/19, busy_indicator 4/4, deep_repair_offer 3/3, pan_invert_toggle 9/9, gizmo_shortcuts 9/9, gizmo_live_preview 8/8, fix2_robustness 4/4, combine_fallback_copy 1/1, async_boolean 14/14, stress 11/11). Code spot-check: 0 `unsafe`, no `world_mesh()` in the render path, cache pruned (bounded), factor math guards, uniform 144 B.

## Defects found in-round

None at HEAD `5129b9a` (independent verifier found no defects; the engineer's only open item — the tester's placeholder rebuild-count check — was wired in Round 2 and passes 5/5).

## Residuals (documented, non-blocking)

- Kittest harness has no wgpu render state so `mesh_rebuild_count` reads 0 inside kittest; the no-rebuild claim is anchored by the pure `MeshGeometryCache` rebuild counter + digest invariants + offscreen GPU perf (mean 0.95 ms at 2M tris).
- Real-window subjective smoothness on the owner's hardware is human-owned (owner to confirm in the app).
- Selected-object CLI pixel render not feasible (`--open` clears selection by design); colour/selection flags covered by viewport unit tests and harness state checks.
- Full-window screenshot differs only in the dynamic status-bar FPS text; the viewport crop is pixel-exact.
- Prior residuals unchanged (D3 harness-only note, synthetic sliver-STL quantisation, UI non-converging deep attempt covered by CLI + UI partial/clean-control tests).
- **iGPU / no-GPU question (measured 2026-12-17, no iGPU on dev host):** adapter selection prefers DiscreteGpu → IntegratedGpu → VirtualGpu → other → Cpu (software); default backends Vulkan/Metal/DX12/GL (`WGPU_BACKEND` override), `--no-software` excludes CPU adapters. Software floor on llvmpipe (LLVM 23.1.7, 256-bit; no GPU at all) at 1,681,778 tris: **mean 210.9 ms/frame, p50 209.5, p95 225.4** (30 frames, offscreen) — it runs everywhere, just slow at huge meshes with no hardware GPU. Real iGPU 60 fps remains **UNVERIFIED** (Phase 4 carry-over; no iGPU Vulkan device here). R1 never increased GPU feature use (uniform buffers only; per-object uniform 144 B chosen over push constants for portability) and removed the per-frame CPU rebuild/upload that hurt shared-memory iGPUs most; GPU geometry per frame is unchanged. Owlbear cached buffers ≈ 40 MB (≈ 840k verts × 24 B + 1.68M tris × 12 B indices), cache pruned when unused.
- Release artifacts (tarball / AppImage / Flatpak) not rebuilt this round; version remains 0.1.0 with `CHANGELOG.md` [Unreleased] entries.

## Artifacts

- Evidence: `tools/verify/results/phase3-fix3/round1/` (baseline render + suite), `round2/` (VERDICT.md, perf JSON, harness cases, checkers); `tools/verify/ui_harness/src/fix3.rs`; `tools/verify/phase3_fix3_render_compare.py`; `tools/verify/phase3-fix3/render_scene.fettle`.
- Docs: `docs/phase3/ux.md` §10 + checks 48–50 (and §9 D6 superseded note), `docs/user-guide.md`, `CHANGELOG.md`, README/release notes.
- Key commits: `edde3e6` charter/plan; `da6843a` ux spec; `dcce0cf` tester baseline/cases; `d1654b3` W-A GPU transforms + cache; `45ff867` W-B Lock proportions; `a8d571e` gitignore STLs; `5129b9a` hint copy sync; `63fd06d` final verdict.
