# Phase 3.2 — TEAM LOG

## Kickoff — 2026-12-17

- Product owner reported seven field issues after the first real session with Fettle 0.1.0 (Owlbear mini + large_creature base on the USB drive):
  1. up-down camera pan should be opposite; maybe a toggle.
  2. shortcut keys for Move / Rotate / Scale.
  3. no visual feedback while dragging Move/Rotate/Scale — wants the model (or a ghost) to show the result live.
  4. repairing `Owlbear_01_32mm.stl` (complex) does not complete — errors remain; willing to wait longer if it fixes everything.
  5. visual feedback when loading large models or long operations.
  6. obvious way to lock/unlock X, Y, Z when scaling.
  7. merging the repaired owlbear onto `large_creature.stl` gave a boolean error and didn't merge.
- Coordinator recon (before planning):
  - `fettle repair` owlbear (84,030,284 B, 1,680,604 tris): 15 s, exit 1, `could_not_repair`. Report: 25 holes filled (52 tris), 8 degenerate removed (8 remain), 23 fins removed (4 non-manifold edges remain), 44 bowties split (19 vertices remain), 19 boundary edges remain. One pass only; no iteration.
  - `fettle combine owlbear large_creature --op merge`: exit 1 — blocked at the repair gate ("input a still has 4 issues after repair (open holes)"); boolean never ran.
  - `apply_gizmo_drag` invoked only when the primary button is released (`lib.rs:3807`); no per-frame preview during drag.
  - Pan: cursor-anchored `Camera::pan(dx, dy, h)` (`viewport.rs:176`); no invert option in `Settings`.
  - Gizmo mode buttons `lib.rs:3611-3613`; no letter shortcuts bound (only Ctrl-combos and F/F6 etc.).
  - Scale fields `lib.rs:3004-3006`, `3155-3157`; gizmo scale per axis in `apply_gizmo_drag`; no locks.
- Owner rulings (clarify, 4 questions): D2 **M/R/S**; D1 **inverted default + `Invert pan (up-down)` checkbox**; D3 **live-update actual model, one undo step**; D6 **X/Y/Z lock checkboxes + gizmo honours locks**.
- Plan written: `.hermes/plans/2026-12-17_132801-ui-feedback-round2.md`; copied to `docs/phase3-fix2/PLAN.md`.
- Charter + STATUS written; owner said "Go ahead. Ensure the code is well-written, robust and secure."

## Round 1 — dispatched

- @software-engineer: Phase 0 gate G0.1 — implement `deep_repair` (iterative) + missing fixes; run on a copy of the owlbear; if watertight and combine merge succeeds → continue W4 (tests, CLI/UI wiring); report gate result + numbers.
- @researcher: memo `docs/phase3-fix2/research.md` — iterative mesh-repair practice + voxel/SDF CSG options + recommended defaults (weld tolerance, round/time budgets, grid size).
- @ux-designer: spec D1–D7 in `docs/phase3/ux.md` (exact copy, checks 41+), `docs/user-guide.md`, `CHANGELOG.md`.
- @application-tester: Round-1 verification scaffolding — harness cases (`pan_invert_toggle`, `gizmo_shortcuts`, `gizmo_live_preview`, `deep_repair_offer`, `busy_indicator`, `scale_axis_locks`, `combine_fallback_copy`), CLI checkers for deep repair/merge using scratch copies, baseline evidence under `tools/verify/results/phase3-fix2/`.
