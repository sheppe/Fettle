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
