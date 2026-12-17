# Phase 3.3 — UI Feedback Round 3: CHARTER

**Date:** 2026-12-17 · **Baseline:** `76da7f8` (Phase 3.2 PASS, pushed) · **Plan:** `docs/phase3-fix3/PLAN.md` · **Report (to be written):** `docs/phase3-fix3/PHASE3_3_REPORT.md`

**Goal:** two field-reported issues from the owner's first drag-test of a large model (the 1.68M-tri Owlbear):

1. **Drag lag on complex models.** Click-and-drag on a large mesh has a visible delay between press and movement. Owner chose the real fix over a ghost overlay.
2. **Scale "lock" was misinterpreted.** Owner wanted X/Y/Z **bound together** (uniform scaling), not three independent per-axis freezes.

## Owner rulings (locked 2026-12-17)

- **R1 Drag lag → GPU-side transforms + cached buffers.** Move each object's model transform onto the GPU so a live drag re-uploads ~a matrix, not the mesh. No ghost overlay (owner declined; ghost only if the GPU refactor genuinely stalls).
- **R2 Uniform scale = proportional factor.** When linked, editing one axis multiplies **all three by the same factor** (new/old for the edited axis), preserving the object's current ratios — NOT setting all three to the same value.
- **R3 Linked gizmo = centre uniform handle only.** While linked, hide the per-axis X/Y/Z scale handles; only the centre uniform handle is shown/active.

## Implementation scope (engineer)

### W-A — GPU-side object transforms + cached buffers (perf)
Current pipeline (`crates/app/src/viewport.rs`): `build_scene_geometry` CPU-bakes `Object::world_mesh()` (O(vertices)) + recomputes smooth per-vertex normals (O(tris)) + re-uploads one batched vertex/index buffer, on **every** `scene_version` bump — and a live drag mutates the scene every frame. Fix in three parts:

1. **Per-mesh GPU cache.** Cache vertex/index buffers keyed by a stable mesh-content digest; rebuild a mesh's buffer only when its geometry changes (boolean/repair/edit), never when only `Object::transform`/color/selection change.
2. **Per-object model matrix in the shader.** Store identity-space positions+normals in the vertex buffer; pass each object's model matrix (and color/selection flags) as per-object data (push constants or a small per-object uniform), and transform in the vertex shader (`world = model * local`, normal via inverse-transpose of the model's upper 3×3). One draw per object (grid stays a separate world-space draw). Keep the single VP uniform.
3. **O(1) per-frame CPU paths during a drag.** `object_aabb` (`crates/app/src/lib.rs:618`) currently transforms every vertex — switch to transforming the 8 corners of a cached local bbox. Defer heavy `UiCache`/Properties/diagnostics rebuild (O(mesh) `diagnose`/volume/digest) to drag release; keep the status text cheap and live.

**W-A acceptance:** dragging/rotating/scaling the 1.68M-tri owlbear is smooth (no press→move delay); transform-only scene changes do NOT rebuild vertex buffers (assert via a viewport-level test and a harness perf smoke); rendered output is unchanged for identity/translate/rotate/scale vs. the pre-refactor renderer (pixel/digest regression); normals correct under non-uniform scale; selection highlight and color still correct.

### W-B — Uniform (proportional) scale link
Replace the `Lock X / Y / Z` per-axis checkboxes (D6 from Phase 3.2) with a **single link toggle** (UX names it; default off; session-scoped).

- **Linked ON:** editing any one scale field computes `factor = new_value / current_value` for that axis and applies the same factor to all three; the three fields stay consistent (display the resulting values). Scale gizmo shows only the centre uniform handle (per-axis handles hidden). Status wording per UX.
- **Linked OFF:** today's independent per-axis scaling (centre handle still offers uniform).
- Keep input validation (reject non-finite/≤0, `Scale factors must be positive numbers.`); locked-link arithmetic guarded against divide-by-zero (a 0/1.0 current axis).
- **W-B acceptance:** linked edit of X=2.0→4.0 on an object at (2.0, 1.0, 1.0) yields (4.0, 2.0, 2.0) exactly (factor 2, ratios preserved); per-axis handles hidden while linked; unlock restores; validation still rejects invalid values; session-scoped.

## Gates (independent evidence)

- **G1 (perf):** a synthetic large mesh (~500k–1M tris) live-drag completes N pointer steps within a time budget with **zero** per-frame full-mesh rebuilds (instrument rebuild/digest recompute), and the owlbear drag is subjectively smooth via the harness. Correctness: transformed geometry renders identically to the pre-refactor path (regression digest/pixels).
- **G2 (uniform scale):** proportional-factor behaviour (exact numbers above), gizmo centre-handle-only while linked, unlock restores, validation intact.

## Ownership & rails

- **@software-engineer:** `crates/**` (viewport renderer, scene digest, gizmo, scale fields), `Makefile`, `scripts/**`. No `unsafe`; clippy `-D warnings`; fmt; all tests green; SPDX headers on new files. Never edit `tools/verify/**`, `docs/**`, `README.md`. No push.
- **@ux-designer:** name + exact copy for the link toggle and its status wording, plus the updated gizmo/lock copy; `docs/phase3/ux.md` §10 + checks 48+, `docs/user-guide.md` scale-locks section rewrite, `CHANGELOG.md`. Run `check_docs.py`.
- **@application-tester:** `tools/verify/**` — new harness cases (perf drag smoothness + rebuild-count assertion, uniform-scale link, gizmo centre-only-while-linked), correctness regression (render digest before/after refactor), CLI/unit test re-run, robustness; independent gate verdicts + findings.
- **@researcher:** not required this round (no external research); skip unless engineer needs a wgpu-specific pointer.
- **Coordinator:** charter/status/team log/report, commits, final verdict.

## Rails (carried from Phase 3.2)

Work only inside the repo; no destructive commands; never write to `/run/media` (copy the owlbear to `~/.hermes/cache/scratch/fettle-ui2/`); no fabricated numbers — every quoted figure must come from a command actually run (quote it in EVIDENCE); if blocked, say so with the exact error; commit often; owner said "well-written, robust and secure": clippy clean, no new `unsafe`, bounded work per frame, inputs validated, no panics on hostile input.
