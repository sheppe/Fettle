# Phase 3.3 — Implementation Plan (UI Feedback Round 3)

> Plan of record; see CHARTER for rulings R1–R3 and gates G1/G2.

## W-A — GPU-side transforms + cached buffers (perf, R1)

1. **Per-mesh GPU cache.** Add a stable mesh-content digest (reuse/extend the scene content digest if present) and a `GpuMesh` cache keyed by digest in the viewport renderer: vertex buffer (identity-space position + normal) + index buffer + count. Rebuild a cached mesh only when its digest changes; transform/color/selection changes must NOT rebuild geometry.
2. **Per-object model matrix in the shader.** Change the vertex buffer to store **identity-space** positions/normals. Pass per-object data — model matrix (4×4), color, and selected flag — as per-object uniform/push-constant; vertex shader computes `world = model * local`, then `clip = vp * world`; normals via the inverse-transpose of the model upper 3×3 (correct under non-uniform scale). One draw per object; the grid remains a separate world-space draw. Keep the single VP uniform.
3. **O(1) CPU paths during a drag.** `object_aabb` → transform the 8 corners of a cached local bbox (O(8)); defer heavy `UiCache`/Properties/diagnostics rebuild (O(mesh) `diagnose`/volume/digest) until drag release; status text stays live and cheap.

Acceptance: smooth drag/rotate/scale on the 1.68M-tri owlbear; transform-only scene changes don't rebuild vertex buffers; rendered output unchanged vs pre-refactor (regression); normals correct under non-uniform scale; selection/color correct.

## W-B — Uniform (proportional) scale link (R2/R3)

1. Replace the three `Lock X/Y/Z` checkboxes with a **single link toggle** (UX name; default off; session-scoped).
2. **Linked ON:** editing one scale field → `factor = new/old` for that axis, applied to all three (ratios preserved); fields stay consistent; scale gizmo shows **only the centre uniform handle** (hide per-axis). Status wording per UX.
3. **Linked OFF:** independent per-axis scaling (centre handle still uniform).
4. Keep validation (reject non-finite/≤0; exact `Scale factors must be positive numbers.`); guard the factor math against a zero current axis.

Acceptance: object at (2.0,1.0,1.0) linked, X 2.0→4.0 ⇒ (4.0,2.0,2.0) exactly; per-axis handles hidden while linked; unlock restores; validation intact.

## Verification (tester)

- Harness case `large_mesh_drag_perf`: synthetic ~500k–1M-tri mesh, N pointer-drag steps within a time budget with **zero** per-frame full-mesh rebuilds (instrument rebuild/digest); owlbear drag subjectively smooth.
- Harness case `uniform_scale_link` + `scale_gizmo_linked_centre_only`: R2/R3 exact numbers and handle visibility.
- Render-correctness regression: identity/translate/rotate/scale render digest/pixels match pre-refactor.
- Re-run `cargo test --workspace`, fmt/clippy, SPDX, check_docs, existing harness group (gizmo_drag, undo_redo, scale_axis_locks→updated for the link, workflow, picking, camera_nav, nav_presets).
- Gates G1/G2 with quoted evidence.

## Execution order

Engineer W-A then W-B (perf is higher risk) → UX copy (concurrent) → tester independent verification → coordinator report. Same round-based protocol as Phases 3.1/3.2.
