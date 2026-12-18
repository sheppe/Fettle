# Phase 3.3 — STATUS (final)

**Baseline:** `76da7f8` · **Charter:** `docs/phase3-fix3/CHARTER.md` · **Plan:** `PLAN.md` · **Report:** `PHASE3_3_REPORT.md` · **Verdict: AGENT-VERIFIED PASS** (G1 PASS, G2 PASS; no defects; residuals harness/human-owned)

## Rulings

R1 drag-lag → GPU-side transforms + cached buffers (no ghost) · R2 uniform scale = proportional factor (ratios preserved) · R3 linked gizmo = centre uniform handle only.

## Gates

| Gate | Verdict | Evidence |
|---|---|---|
| G1 perf + render correctness | ✅ PASS | `large_mesh_drag_perf` 5/5 (602,112 tris, 40 steps **0.0232 s**, `mesh_rebuild_count` 0/0/0, digest invariant); `owlbear_drag_smoke` 2/2 (1,680,604 tris, 30 steps **0.0364 s**, dx 8.0 mm, undo +1, rebuild 0/0/0); offscreen 2M tris mean **0.9542 ms**, p95 1.8432 ms; render crop sha `b6161499…` identical, **diff_pixels 0** |
| G2 uniform scale link | ✅ PASS | `uniform_scale_link` 9/9 ([2,1,1]→[4,2,2], →[8,4,4], status `Scaled "Box 1" (uniform) — factor 2.00.`, session-scoped, invalid rejected exact); `scale_gizmo_linked_centre_only` 4/4 (per-axis inert + hint exact, centre factor 1.30 uniform); `scale_axis_locks` delegated 9/9 |

**Suite at `5129b9a`:** 139 tests passed · fmt clean · clippy `-D warnings` exit 0 · SPDX 74/74 · docs 27/27 · CI 16/16 · packaging 32/32 · robustness 13/13 · cli_gate 26/26 · full harness group green. Independent verdict: `tools/verify/results/phase3-fix3/round2/VERDICT.md` (`63fd06d`).

## Round history

| Round | Who | Outcome |
|---|---|---|
| R1 | UX | `da6843a`: `Lock proportions`, `Scaled "{name}" (uniform) — factor {factor:.2}.`, §10 + checks 48–50 |
| R1 | tester | `dcce0cf`: clean-worktree baseline render (`b6161499…`), fix3 harness cases, `render_correctness_regression`, `large_mesh_drag_perf`, `uniform_scale_link`, `scale_gizmo_linked_centre_only` |
| R1 | engineer | `d1654b3` W-A (GPU transforms, per-mesh cache, O(1) bbox, deferred diagnostics), `45ff867` W-B (Lock proportions + centre-only linked gizmo); 139 tests |
| R2 | UX | `5129b9a`: hint copy `Lock proportions is on — use the centre handle.` into §10/check 50; string audit all match |
| R2 | tester | `63fd06d`: independent G1 PASS + G2 PASS, no defects; 139 tests; all checkers/harness green |

## Baseline facts (recon 2026-12-17, for reference)

- `Object::transform` was already a per-object `Mat4`; the lag was the render path: `world_mesh()` CPU-transformed every vertex, `build_scene_geometry()` recomputed smooth normals and rebuilt/re-uploaded one batched buffer on every `scene_version` bump (every drag frame); `object_aabb()` was O(vertices).
- Renderer pre-refactor: single wgpu pipeline, one VP uniform, world-space positions with per-vertex colour+flags, one batched draw.
- Phase 3.2 D6 per-axis `Lock X/Y/Z` checkboxes superseded by `Lock proportions` (R2/R3).

**Next:** owner re-test in the app (drag the owlbear; try `Lock proportions`), rebuild release artifacts, beta gate per `docs/phase4/BETA_PLAN.md`.
