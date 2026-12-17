# Phase 3.2 — STATUS

**Baseline:** `9f2c37f` · **Charter:** `docs/phase3-fix2/CHARTER.md` · **Plan:** `docs/phase3-fix2/PLAN.md` · **Report:** `docs/phase3-fix2/PHASE3_2_REPORT.md` (pending)

## Rulings

D1 pan inverted default + Preferences toggle · D2 M/R/S shortcuts · D3 live transform preview, one undo · D4 Deep repair (iterative, ≤ 5 rounds / 600 s default) · D5 busy/progress indicator · D6 X/Y/Z scale lock checkboxes + gizmo honours them · D7 exact boolean after deep repair, voxel fallback only if needed (G0.2).

## Phase 0 gates

| Gate | Status | Evidence |
|---|---|---|
| G0.1 deep-repair convergence on owlbear + exact merge | ✅ **PASS** (engineer `83f545f`, reports in `docs/phase3-fix2/evidence/`) | deep repair: **2 rounds, elapsed_s 27.532, CLI wall 36 s**, status `repaired`, 1,680,604 tris, watertight true, issues 4/4/0, deep `{rounds:2, watertight:true, elapsed_s:27.532}`; combine `--op merge` exit 0 → 1,686,012 tris, watertight true, volume 44,634.7607 mm³, note `Deep repair was used for Owlbear_01_32mm.stl.`; merged.stl 84,300,684 B |
| G0.2 voxel fallback feasibility | ✅ **NOT NEEDED** — exact boolean succeeded after deep repair | — |

## Rounds

| Round | Role | Task | Deliverable | Status |
|---|---|---|---|---|
| 1 | @software-engineer | G0.1 prototype: `deep_repair` loop + missing fixes; run on owlbear copy; then W4 completion if PASS | crates/repair + CLI `--deep` | dispatched |
| 1 | @researcher | iterative mesh-repair + voxel/SDF CSG memo | `docs/phase3-fix2/research.md` | dispatched |
| 1 | @ux-designer | spec D1–D7: ux.md checks 41+, exact copy, user guide, CHANGELOG | docs | dispatched |
| 1 | @application-tester | harness cases + checkers + baseline evidence | `tools/verify/**` | dispatched |

## Baseline facts (recon 2026-12-17)

- `fettle repair` on Owlbear_01_32mm.stl (84,030,284 B, 1,680,604 tris): wall 15 s, exit 1, `could_not_repair`; single pass fills 25 holes (52 tris), removes 8 degenerate + 23 fin tris, splits 44 bowties → **19 boundary edges, 8 degenerate tris (removed 8 but 8 remain), 4 non-manifold edges, 19 bowtie vertices remain**.
- `fettle combine owlbear base --op merge`: exit 1 at repair gate (`input a still has 4 issues after repair (open holes). No output written.`) — boolean never ran.
- `large_creature.stl` 271,284 B, 5,424 tris, repairs clean.
- Gizmo drag bug: `apply_gizmo_drag` called only when pointer released (`lib.rs:3807-3810`); `GizmoDrag` stores `start_mouse`/`axis_screen_dir`.
- `GizmoMode` toolbar at `lib.rs:3611-3613` (`selectable_value` Move/Rotate/Scale); keyboard handler at `lib.rs:2242-2340`; `Settings`/`load_settings` at `lib.rs:36`; Preferences dialog draws in `show_dialog`.
- `Camera::pan(dx, dy, viewport_h)` at `viewport.rs:176`, cursor-anchored; pan gestures resolve in `nav.rs::resolve_nav` (Shift+RMB / Shift+MMB for Fusion).
- Scale fields: `lib.rs:3004-3006` and `lib.rs:3155-3157` (`Scale X/Y/Z`); scale gizmo command at `apply_gizmo_drag` Scale arm (`lib.rs:3956`).
- Engine: `execute` pushes undo snapshots (`crates/scene/src/engine.rs`; `undo_depth`/`redo_depth`); no gesture/transaction API yet.
- Workspace tests at baseline: 111 across 36 result blocks (post-Phase-4). CI on GitHub: ubuntu/windows/bench/fuzz green on `9f2c37f`; macOS job cancelled by GitHub infra (runner not acquired) — retrigger via new push.
