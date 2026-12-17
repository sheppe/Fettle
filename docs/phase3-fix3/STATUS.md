# Phase 3.3 — STATUS

**Baseline:** `76da7f8` · **Charter:** `docs/phase3-fix3/CHARTER.md` · **Report:** `docs/phase3-fix3/PHASE3_3_REPORT.md` (pending)

## Rulings

R1 drag-lag → GPU-side transforms + cached buffers (no ghost) · R2 uniform scale = proportional factor (ratios preserved) · R3 linked gizmo = centre uniform handle only.

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 perf (GPU transforms + cached buffers; smooth large-mesh drag; render correctness unchanged) | ⏳ pending | — |
| G2 uniform scale link (proportional factor, centre-handle-only, unlock restores, validation intact) | ⏳ pending | — |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @software-engineer | W-A renderer refactor + W-B uniform scale link | dispatched |
| 1 | @ux-designer | link-toggle copy + status wording, ux.md §10/checks 48+, user guide rewrite, CHANGELOG | dispatched |
| 1 | @application-tester | perf + uniform-scale harness cases, render correctness regression, gate verdicts | dispatched |

## Baseline facts (recon 2026-12-17)

- `Object::transform` is already a per-object `Mat4`; `Command::Move/Rotate/Scale` mutate it cheaply (`crates/scene/src/engine.rs:1580/1628/1686`) — the lag is NOT the transform.
- Lag is the render path: `Object::world_mesh()` (`crates/scene/src/model.rs:47`) CPU-transforms every vertex; `build_scene_geometry()` (`crates/app/src/viewport.rs:572`) recomputes smooth per-vertex normals (O(tris)) and rebuilds/re-uploads one batched buffer; this runs on every `scene_version` bump, and a live drag mutates the scene every frame.
- `object_aabb()` (`crates/app/src/lib.rs:618`) transforms every vertex (O(vertices)) for the bbox.
- Renderer: single wgpu pipeline, one VP uniform (`Uniforms { vp, params }`), world-space positions, per-vertex color+flags, one batched draw (`encode_scene_pass`).
- Phase 3.2 D6 shipped per-axis `Lock X/Y/Z` checkboxes + centre uniform handle; this round replaces the checkboxes with a single proportional link toggle (R2/R3).
