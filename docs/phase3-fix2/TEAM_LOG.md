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

## Round 1 — results

### @researcher → DONE — commit `fe46b5b` (`docs/phase3-fix2/research.md`, 125 lines)
- Root cause lead: tolerance-weld pass skipped for meshes > 300,000 tris (`crates/repair/src/lib.rs:289`) → 1.68M-tri owlbear never welded. Fill↔degenerate oscillation from bowtie offset slivers. Owlbear bbox 43.06×64.57×48.00 mm (diag 91.26 mm): 0.1 mm dense grid 133.9M cells (536 MB f32); narrow band only ~1.1M surface voxels; `manifold_rust::sdf::level_set` not viable (dense f64 → 2.15 GB); recommends parry3d-f64 BVH + winding/ray SDF + fast-surface-nets if ever needed. Defaults: rounds 5 (≤8), 600 s, weld 1e-6·diag → ≤1e-5, degenerate 1e-12. M/R/S + pan-invert conventions check.

### @ux-designer → DONE — commit `81b08d4`
- `docs/phase3/ux.md` 236 lines: §9 "Phase 3.2 (D1–D7)" exact strings + **checks 41–47**. Deep repair re-renders dialog in place (does not close); busy `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`; subset scale status `Scaled "{name}" ({axes}) — factor {factor:.2}.`; combine notes CLI stdout + JSON notes; fallback note conditional on G0.2. `docs/user-guide.md` 278 (+44), `docs/development.md` 280, `CHANGELOG.md` 53, `docs/releases/v1.0.0.md`, README 160. `check_docs.py` PASS 27/27; 101 links, 0 broken.

### @application-tester → PARTIAL — commit `0bdb220`
- Baseline: `cargo test --workspace` 111 passed; harness camera_nav 26/26, nav_presets 19/19, gizmo_drag 2/2, picking 6/6, undo_redo 8/8, workflow 69/69, perf_ui 4/4, memory 1/1.
- New cases in `tools/verify/ui_harness/src/fix2.rs`: pan_invert_toggle (baseline 1/9; default pan up_dot +11.665 for downward drag = old direction), gizmo_shortcuts (5/9), gizmo_live_preview (3/6), scale_axis_locks (0/2), busy_indicator, deep_repair_offer (1/3), combine_fallback_copy. Baseline robustness findings: scale factor 0 silently ignored with non-error status; negative factor accepted.
- Files copied to scratch for gate runs (USB untouched): owlbear sha256 c5bc0dd6…, base 9a56573d….

### @software-engineer → PARTIAL (iteration cap) — commit `83f545f` (**G0.1 PASS**)
- `crates/repair/src/deep.rs`: iterative `deep_repair` / `deep_repair_with_options` (defaults 5 rounds / 600 s, bounded, deterministic, no unsafe, progress callback). New `collapse_sliver_triangles` pass collapses near-degenerate sliver edges (≤ 3e-4 × bbox_diag) that caused the owlbear residuals. `RepairReport.deep: {rounds, watertight, elapsed_s}` (omitted in normal mode); honest residual reporting; no-progress/time/round stops. CLI `--deep [--max-rounds N] [--max-time S]`, progress on stderr, exit 1 on non-convergence. `combine` auto-deep + stdout/report note `Deep repair was used for {name}.` + bounded sliver cleanup on boolean output (1 round, 4.7 s, same volume). Tests `crates/repair/tests/deep_repair.rs` 5 tests pass (incl. long-edge non-converging fixture stays honest, hostile tiny budgets).
- **G0.1 evidence** (`docs/phase3-fix2/evidence/`): owlbear deep repair **2 rounds, 27.5 s**, status `repaired`, 1,680,604 tris, watertight true, issues 4/4/0, thin-wall advisory warning; merge exit 0 → 1,686,012 tris, watertight true, volume 44,634.7607 mm³, note `Deep repair was used for Owlbear_01_32mm.stl.`, merged.stl 84,300,684 B. **G0.2 not needed.**
- Uncommitted WIP (cap): scene gesture API (`begin_gesture`/`gesture_delta`/`end_gesture`/`cancel_gesture`/`gesture_active`; `repair_for_ui`; `execute_import_with_progress`), `crates/scene/tests/gesture.rs` 4 tests passing, io STL chunked progress (`read_ex_with_progress`); one dead-code warning to clean. App wiring for W1/W2/W3/W5/W6 not started.

## Round 1 — dispatched (original)

- @software-engineer: Phase 0 gate G0.1 — implement `deep_repair` (iterative) + missing fixes; run on a copy of the owlbear; if watertight and combine merge succeeds → continue W4 (tests, CLI/UI wiring); report gate result + numbers.
- @researcher: memo `docs/phase3-fix2/research.md` — iterative mesh-repair practice + voxel/SDF CSG options + recommended defaults (weld tolerance, round/time budgets, grid size).
- @ux-designer: spec D1–D7 in `docs/phase3/ux.md` (exact copy, checks 41+), `docs/user-guide.md`, `CHANGELOG.md`.
- @application-tester: Round-1 verification scaffolding — harness cases (`pan_invert_toggle`, `gizmo_shortcuts`, `gizmo_live_preview`, `deep_repair_offer`, `busy_indicator`, `scale_axis_locks`, `combine_fallback_copy`), CLI checkers for deep repair/merge using scratch copies, baseline evidence under `tools/verify/results/phase3-fix2/`.
