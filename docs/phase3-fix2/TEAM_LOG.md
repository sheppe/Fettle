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

## Round 2 — engineer implementation complete (3 commits)

### @software-engineer → DONE — commits `26fc669`, `1fc31eb`, `50e32c9`
- `26fc669`: engine gesture transactions (`begin_gesture`/`gesture_delta`/`end_gesture`/`cancel_gesture`, single-undo checkpoint), `repair_for_ui` (single/deep, honest partial, commits scene + one undo on success), `execute_import_with_progress`; chunked STL progress (`read_ex_with_progress`, every 4096 tris, ASCII indeterminate); `crates/scene/tests/gesture.rs` 4 tests.
- `1fc31eb`: **W3** live preview — drag begins a gesture, incremental Move/Rotate/Scale deltas every frame while down (cumulative from press, snapping preserved, `request_repaint`), release commits one undo + net wording, Escape cancels restoring scene; **W1** `Settings.invert_pan` default true (serde default + corrupt fallback true), Preferences `Invert pan (up-down)` (immediate, persisted), vertical pan negated at single call site; **W2** plain M/R/S with guard (no dialog, `egui_wants_keyboard_input()`, not busy, no modifiers) → status `Move mode.`/`Rotate mode.`/`Scale mode.`, tooltips `Move — M` etc.; **W6** `scale_lock:[bool;3]`, `Lock X/Y/Z` checkboxes, locked axis field disabled, gizmo hides handles + swallows hits, centre handle skips locked axes, subset wording `Scaled "{name}" ({axes}) — factor {factor:.2}.`, invalid factors rejected `Scale factors must be positive numbers.` (NaN/inf/0/negative, no scene change); **W5** busy status spinner + `Importing… {pct}%`/`Importing… {elapsed:.1} s`, `Repairing… {elapsed:.1} s`, `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`, >8 MB imports and repairs >50k tris + all deep repairs on worker, `request_repaint_after(50 ms)`; **W4 UI** `Try deep repair (slower)` button when `issues_remaining > 0`, async deep, dialog re-renders in place, honest residual wording; post-export self-intersection recheck in `repair_for_ui`.
- `50e32c9`: centre uniform scale handle, engine `exec_boolean` auto-runs normal→deep repair on non-watertight operands (UI + `fettle run`) recording `Deep repair was used for {name}.` in Outcome extra lines, artifact self-intersection recheck, busy status text.
- Self-check: fmt clean; clippy `-D warnings` exit 0; **124 tests passed** (111 + 5 deep + 4 gesture + 4 phase32); SPDX 72/72; all fix2 harness cases pass when engineer self-ran them (pan_invert_toggle 9/9, gizmo_shortcuts 9/9, gizmo_live_preview 6/6, scale_axis_locks 8/8, busy_indicator 3/3, deep_repair_offer 3/3, combine_fallback_copy 1/1, fix2_robustness 3/3); legacy harness: camera_nav 24/26 (old vertical-anchor assertions stale under D1), async_boolean 1/5 (import_grid288 assumes sync import, now async >8 MB) — tester to update.
- New error string `Scale factors must be positive numbers.` → UX to add to ux.md.

### Coordinator → Round 2 dispatch
- @application-tester: independent verification F1–F7 + G0.1 re-run + CLI gate checker on real files + robustness probes + update the 2 stale legacy harness cases + VERDICT.md.
- @ux-designer: sync ux.md/user-guide with the new error string + string audit vs code.
