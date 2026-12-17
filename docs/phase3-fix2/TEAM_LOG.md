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

## Round 2 — verification & fixes

### @ux-designer → DONE — commit `2778b46`
- All user-facing strings match ux.md §9 verbatim; docs aligned to delivered behaviour: repair busy is time-based `Repairing… {elapsed:.1} s`; import progress/async only for >8 MB. `Scale factors must be positive numbers.` added to ux.md (check 46), user guide, CHANGELOG. check_docs 27/27; 101 links 0 broken.

### @application-tester → PARTIAL at cap — verdict commit `0589306` (+ coordinator `100cce5`)
- **F1 PASS · F2 PASS · F3 PASS (core) + D2 · F4 PASS · F5 PASS · F6 PASS · F7 PARTIAL (D1)**, G0.1 PASS re-verified (fresh copies; deep repair rounds 2, elapsed_s 32.181, wall 42.412 s; combine exit 0, 1,686,012 tris, 44,634.7607 mm³ vs parts sum rel diff 7.8e-13, note exact).
- Workspace 124/124, fmt/clippy clean, SPDX 72/72, docs 27/27, CI 16/16, packaging 32/32. Robustness 13/13 (bad flags exit 2 in 0.001 s; absurd STL counts clean exit 2; **0 unsafe**; deep.rs 0/0/0 unwrap/expect/panic). Stale legacy cases updated: camera_nav 26/26 (invert_pan=false for anchor math), async_boolean 14/14, stress 11/11 (found a third stale case). All fix2 cases pass except gizmo_live_preview 7/8 (Escape spurious undo).
- **D1 (P1, F7):** `fettle run` script (engine `exec_boolean`) on owlbear+base exits 1 `boolean merge produced a mesh that is not strict watertight.`, no deep note — engine lacked the post-boolean sliver cleanup that CLI combine has. **D2 (P2, F3):** Escape during live drag restores pose/selection but leaves undo depth 1→2 and status `Selection cleared.` **D3 (P3, harness note only):** two live Harness instances in one process can swallow synthetic drags.

### @software-engineer → DONE (Round 3) — commits `d360c37`, `aaeb7d0`
- `d360c37`: new `fettle_repair::cleanup_boolean_output(&Mesh) -> BooleanCleanupOutcome { mesh, watertight, rounds, elapsed_s }` (bounded, deterministic, no progress output); CLI combine uses it; `crates/ops/src/booleans.rs::finish` applies it when raw kernel result isn't strictly watertight, re-diagnoses, keeps honest error if still non-watertight; fettle-ops now runtime-depends on fettle-repair; engine `exec_boolean` emits `Deep repair was used for {name}.` once boolean succeeds. Regression `crates/scene/tests/boolean_cleanup.rs` (non-watertight near-coincident box operands → strict-watertight 12-tri merge).
- `aaeb7d0`: Escape during live gizmo drag is consumed (checked before global Escape→clear-selection): clears `GizmoDrag`, `cancel_gesture` restores pre-gesture scene (never pushes history), no selection change, status exactly **`Drag cancelled.`**; test `escape_cancels_live_gizmo_drag_without_undo_or_selection_change` (Move/Rotate/Scale: digest restored, selection preserved, undo_depth unchanged, status exact).
- Self-check: fmt/clippy clean; **126 tests pass** (+1 scene, +1 app); gizmo_live_preview 8/8 when engineer ran it; real `fettle run` repro (import owl; import base; boolean merge; export; save): **exit 0, wall 78.63 s**, `Boolean: Merge (2 operands) — "owl" + "base" → "owl" (1 object, 1,686,012 tris).` → `Deep repair was used for owl.`, report ok 0 errors, exported `round3_merged_run`.
- New string `Drag cancelled.` → UX syncing.

### Coordinator → Round 3 dispatch
- @ux-designer: document `Drag cancelled.` (ux.md D3/check 43, user guide, CHANGELOG).
- @application-tester: independent re-verification of D1/D2 at current HEAD + final `round3/VERDICT.md` + regression re-runs.

## Round 3 — final verification at `aaeb7d0`

### @application-tester → DONE — commit `3f771a0` (final verdict `round3/VERDICT.md`)
- **F1–F7 all PASS**, G0.1 PASS, G0.2 not needed; **D1 CLOSED** (fettle run exit 0, 1,686,012 tris, note in stdout, exported STL byte-identical sha256 `7cb0f5ba…` to CLI combine; cli_gate 26/26; boolean_cleanup 1/1), **D2 CLOSED** (gizmo_live_preview 8/8: undo 1→1, selection kept, status `Drag cancelled.`; non-drag Escape still clears selection, fix2_robustness 4/4). D3 harness-only note stays (non-product).
- Suite: 126/126; fmt/clippy clean; SPDX 73/73; docs 27/27; CI 16/16; packaging 32/32; robustness 13/13 (0 unsafe; deep.rs 0/0/0). Harness group all green (gizmo_live_preview 8/8, combine_enable 10/10, async_boolean 14/14, undo_redo 8/8, workflow 69/69, scale_axis_locks 8/8, pan_invert_toggle 9/9, gizmo_shortcuts 9/9, busy_indicator 4/4, deep_repair_offer 3/3, fix2_robustness 4/4).
- Residual nit **R1**: `fettle.run-report/1` command entries omit `extra_lines` deep note (stdout + combine report have it).

### Coordinator — hygiene
- `fb37159`: stopped tracking the 14.6 MB generated `busy_grid160.stl` fixture output; `.gitignore` rule for generated result STLs.

## Round 4 — residual R1

### @software-engineer → DONE — commit `2ff30eb`
- `crates/scene/src/script.rs`: `fettle.run-report/1` command entries gain `extra_lines: [string, …]` when `Outcome.extra_lines` is non-empty (covers boolean deep notes + import notes; entry shape unchanged when empty). New CLI test `crates/cli/tests/run_report_notes.rs` (127 tests total). Real repro: cmd3 keys include `extra_lines = ["Deep repair was used for owl."]`; `fettle combine --json` notes unchanged.

### @ux-designer → DONE — commit `4b4a0bc`
- `Drag cancelled.` documented in ux.md §9 D3 + check 43, user-guide (two places), CHANGELOG. check_docs 27/27; 101 links 0 broken.

### Coordinator → Round 4 dispatch
- @application-tester: verify R1 fix at `2ff30eb`, rebuild, 127 tests, repro, write `round4/VERDICT.md` sign-off.

### @application-tester → DONE — commit `4a162c8` (final sign-off `round4/VERDICT.md`)
- **R1 CLOSED**: `fettle run --json` cmd3 (boolean) has `extra_lines: ["Deep repair was used for owl."]` exact to stdout; imports/export/save have no `extra_lines` key; schema `fettle.run-report/1` unchanged; serializer diff = guarded 5-line insert. Real repro exit 0, commands_run 5, errors 0, exported STL 84,300,684 B sha256 `7cb0f5ba…` byte-identical to combine; combine report notes unchanged; cli_gate 26/26 (deep rounds 2, elapsed_s 30.961, wall 40.99 s; non-converging honest); robustness 13/13; workspace 127/127; license 74/74; SPDX 74/0; docs 27/27; CI 16/28 pins; packaging 32/32. **Final: F1–F7 PASS, G0.1 PASS, G0.2 not needed; D1/D2/R1 closed; D3 harness-only note remains; phase 3.2 ready for coordinator report.**

### Coordinator — closure
- `docs/phase3-fix2/PHASE3_2_REPORT.md` written; STATUS/TEAM_LOG finalized; skill `fettle` updated (Phase 3.2 closed PASS + lessons).
