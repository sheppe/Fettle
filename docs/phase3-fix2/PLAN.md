# UI Feedback Round 2 — Implementation Plan

> **For Hermes:** Execute with the agent-team protocol (coordinator + @software-engineer / @ux-designer / @application-tester / @researcher), not subagent-driven-development; this project uses phase charters, independent verification harnesses, and round-based iteration. Map every gate clause to a named independent check.

**Goal:** Fix seven real-world issues from the product owner's first field session with Fettle 0.1.0: inverted-pan preference, transform shortcuts, live transform preview, incomplete repair of a large mini STL, progress feedback for long operations, per-axis scale locks, and a blocked owlbear+base merge.

**Architecture:** Same app stack (egui/eframe + wgpu UI over the `fettle_scene` command engine, `fettle_ops` geometry, `fettle_repair` pipeline). All new behaviour goes through existing seams: `Settings` persistence, `GizmoMode`/`GizmoDrag` in `crates/app/src/lib.rs`, `Camera::pan` in `crates/app/src/viewport.rs`, the repair pipeline in `crates/repair`, and the `fettle` CLI. UI copy lives in `docs/phase3/ux.md`; independent verification via `tools/verify/ui_harness` + CLI checkers.

**Tech Stack:** Rust, egui 0.37/eframe/wgpu 30, manifold-rust (booleans), spade (CDT hole fill), serde/serde_json (settings + reports).

---

## Decisions (product-owner rulings, 2026-12-17)

- **D1 Pan:** up-down camera pan becomes **inverted by default**; a `Preferences` checkbox `Invert pan (up-down)` (persisted in `settings.json`) turns it off. Applies to every navigation preset.
- **D2 Shortcuts:** **M = Move, R = Rotate, S = Scale** switch the active gizmo mode. Active only when no text field is focused and no dialog is open (plain keys, no modifiers; `Ctrl+S` save and friends unaffected). The toolbar buttons stay.
- **D3 Transform preview:** while a gizmo handle is dragged the **actual model updates live every frame**; on release the whole gesture commits as a **single undo step** and the status line reports the net result (same wording as today). No ghost mode this round.
- **D4 Deep repair:** when the standard repair leaves blocking issues, the user is offered a **Deep repair** (iterative) pass — re-diagnose → fix → repeat until watertight or no progress. Time-boxed default **≤ 10 minutes** (CLI flag `--deep [--max-rounds N] [--max-time S]`; UI checkbox "Deep repair (slower)" in the repair flow). The honest report never claims success it didn't achieve.
- **D5 Progress feedback:** long operations show a status-bar busy indicator (spinner + phase text + elapsed) and a progress readout where measurable. Import (STL parse) and repair report coarse progress (triangles processed / holes filled); booleans keep the existing async progress label. Cancel where supported (async booleans already cancel).
- **D6 Scale locks:** **X / Y / Z lock checkboxes** next to the Scale numeric fields (Properties). A locked axis is excluded from scaling (factor stays 1.0, field disabled); the gizmo hides the locked axis handles and the uniform centre handle skips locked axes. Session-scoped (not persisted) this round.
- **D7 Combine:** after Deep repair, exact manifold booleans should succeed on the user's files. If (and only if) an exact boolean still errors, fall back to a voxel/SDF CSG at a fixed grid (~0.1 mm) with an honest report note (`Exact boolean failed — used voxel fallback (grid 0.1 mm; some detail loss).`). Merge the owlbear onto the base with the base's top under the figure: today's block happens before the boolean (repair gate), which D4 removes.

## Phase 0 — Feasibility gates (blocking, run first on the real files)

Copies of the user's models live on the USB drive; never write there — copy to scratch first:
`/run/media/sheppe/Sheppe Storage/3D Objects/D&D/Minis/Monsters/Owlbear_01_32mm.stl` (84,030,284 B, 1,680,604 tris, 15 s single-pass repair, exits `could_not_repair` with 19 boundary edges / 8 degenerate / 4 non-manifold edges / 19 bowtie vertices) and `.../Bases/mz4250 bases/large_creature.stl` (271,284 B, 5,424 tris, repairs clean).

- **G0.1 Deep-repair convergence:** prototype the iterative repair loop and run it on the owlbear copy. **PASS** = watertight within 10 min and ≤ 5 rounds, and `fettle combine <owlbear> <base> --op merge` then exits 0 with a watertight result. **FAIL** = still `could_not_repair` after the budget → narrow scope to "iterate until no progress, report honestly", still offer SDF boolean fallback (D7), and tell the user the merge may lose fine detail.
- **G0.2 Voxel fallback feasibility:** only if an exact boolean still errors after G0.1. Prototype a grid CSG union in `fettle_ops` (reuse the SDF concepts already used by hollow). **PASS** = owlbear+base merge completes at 0.1 mm grid in ≤ 5 min with volume error ≤ 2 % vs. exact. **FAIL** = ship exact-only with the honest error and a suggested workaround (simplify first).

Run G0.1/G0.2 before scheduling the rest; record results in the phase charter directory.

## Workstreams (after gates pass)

### W1 — Pan inversion toggle (D1)
- **Files:** `crates/app/src/lib.rs` (`Settings` struct + `load_settings` + Preferences dialog `show_dialog`), `crates/app/src/viewport.rs` (`Camera::pan` call sites), `docs/phase3/ux.md` (§ Preferences + checks).
- `Settings` gains `invert_pan: bool` (**default `true`**); missing/corrupt settings fall back to `true` (same silent-fallback pattern as `navigation_preset`).
- Preferences dialog adds a checkbox row: `Invert pan (up-down)` with copy `Applies immediately.` — flips `settings.invert_pan` and saves.
- The viewport pan handler multiplies the **vertical** pan delta by `-1` when enabled (both Shift+RMB and Shift+MMB pan gestures; all presets).
- Update the hover-hint copy where it describes panning (no binding changes).
- **Tests:** `crates/app/tests/ui_camera.rs` — pan in both directions with toggle on/off asserts the camera target moves the opposite way; settings.json persists `"invert_pan": false` → load → behaviour flips; harness case `pan_invert_toggle` in `tools/verify/ui_harness/src/scenarios.rs`.

### W2 — M/R/S gizmo shortcuts (D2)
- **Files:** `crates/app/src/lib.rs` (keyboard handler around line 2242–2340), toolbar tooltips.
- On plain `M`/`R`/`S` (no ctrl/alt/shift, and only when `!ctx.wants_keyboard_input()` and no dialog is open): set `self.gizmo_mode` to Translate/Rotate/Scale and flash the status line (`Move mode.` / `Rotate mode.` / `Scale mode.` — exact copy to `docs/phase3/ux.md`).
- Toolbar `Move`/`Rotate`/`Scale` buttons get tooltips `Move — M` etc. (egui `.on_hover_text`).
- **Tests:** harness case `gizmo_shortcuts` — press M/R/S (kittest `key_press`) and assert `GizmoMode` changed; typing `s` inside a text field does NOT switch mode; `Ctrl+S` still opens save.

### W3 — Live transform preview with single undo (D3)
- **Files:** `crates/scene/src/engine.rs` (gesture transaction API), `crates/app/src/lib.rs` (gizmo drag loop at lines ~3693–3810, `apply_gizmo_drag`), `crates/app/src/viewport.rs` if repaint needed.
- Engine: add `begin_gesture()` / `gesture_delta(command)` / `end_gesture(summary)`. `gesture_delta` mutates the scene **without pushing history**; `end_gesture` pushes exactly one undo checkpoint with the net transform. Undo/redo across gestures stays exactly one step.
- App: in the pointer-move branch while `gizmo_drag.is_some()`, compute the delta from the previous mouse position and call `gesture_delta(Command::Move/Rotate/Scale …)` every frame; `ctx.request_repaint()` while dragging; on release, `end_gesture` then emit the existing status wording (`Moved "Box 1" by (9, 0, 0) mm — origin (9, 0, 0) mm.` etc.).
- Numeric-fields behaviour unchanged (still single command per edit).
- **Tests:** harness case `gizmo_live_preview` — pointer-down, move a few steps: assert the object's world mesh/position changes **between** steps (before release) and that a single undo restores the start pose; existing `gizmo_drag` case keeps passing; `undo_redo` counts stay 1-per-gesture.

### W4 — Deep repair + progress plumbing (D4 + D5 repair part)
- **Files:** `crates/repair/src/{lib.rs,fill.rs,diagnose.rs,weld.rs,…}` (as located), `crates/cli/src/main.rs` (flags + report), `crates/app/src/lib.rs` (repair offer/dialog + status bar), `crates/io` (STL chunked parse if adopted).
- Repair: extract the single-pass fix sequence into `repair_round(mesh) -> FixSummary`; `deep_repair(mesh, opts, progress: &mut dyn FnMut(phase, round, done/total))` loops: diagnose → round → re-diagnose; stops on watertight / no-progress / `max_rounds` / `max_time`. Add the missing individual fixes so residuals can actually clear: weld near-duplicate vertices (degenerate triangles), per-loop CDT hole fill with fan fallback for the remaining boundary loops, iterated fin removal + bowtie split with re-verification.
- CLI: `fettle repair <in> --deep [--max-rounds N] [--max-time S]` (defaults 5 / 600); report gains `deep: {rounds, watertight, elapsed_s}`; progress lines to stderr. `combine` uses deep repair automatically when the normal pass leaves blocking issues (and the report says so).
- App: after a repair dialog shows `Could not repair`, offer `Try deep repair (slower)` button; runs on the existing async path with the status-bar progress from W5.
- **Tests:** `crates/repair/tests/` — synthetic stress fixtures (multi-shell + pinched rings + degenerate clusters) reach watertight under deep mode where single-pass fails; a fixture that cannot converge still exits honestly (never claims watertight); the CLI deep report JSON schema `fettle.repair-report/1` extended; harness case `deep_repair_offer` (dialog shows the offer and the run updates progress text).
- **Gate (real files):** `fettle repair <owlbear-copy> --deep --json …` → `status: repaired`, then `fettle combine <owlbear-copy> <base> --op merge -o merged.stl --json …` exit 0; record both reports as evidence.

### W5 — Busy/progress indicator (D5)
- **Files:** `crates/app/src/lib.rs` (status bar + `BusyState`), `crates/io/src/*` (STL reader progress callback), repair/app wiring.
- Status bar gains a busy variant: spinner glyph + `{phase}… {elapsed}s` (e.g. `Importing… 4.2 s`), and a determinate `{phase} {pct}%` when a percentage is available. Existing `busy` async-boolean path reuses it.
- Import: the binary/ASCII STL reader takes a progress callback (triangles read / total, where total is knowable from the header or file size); the app feeds it to the status bar. Keep headless/CLI callbacks optional (no behavioural change).
- **Tests:** harness case `busy_indicator` — queue a large import via `--dialog-paths` with a generated ~1M-tri STL fixture, assert the status bar shows the phase text and reaches `idle | …`/ready after; no test asserts exact timings.

### W6 — Scale axis locks (D6)
- **Files:** `crates/app/src/lib.rs` (Properties panel scale fields ~3004/3155, `draw_gizmo`/`gizmo_handle_hit` ~3572/3617, `apply_gizmo_drag` Scale arm ~3956), `docs/phase3/ux.md`.
- App state `scale_lock: [bool; 3]` (default all unlocked). Properties: a row of `X`/`Y`/`Z` checkboxes next to the Scale fields; locked axis disables its numeric field and forces factor 1.0 in `Command::Scale` from both fields and gizmo.
- Gizmo: in Scale mode, locked axes are not drawn/hit; the centre (uniform) handle applies `f` only to unlocked axes; status line says `Scaled "Box 1" (y,z) — factor 1.20.` (locked axes listed or omitted per UX copy).
- **Tests:** harness case `scale_axis_locks` — lock Y → Y-handle drag changes nothing, X-handle drag scales X only, numeric Y field disabled; unlock restores; existing scale tests keep passing.

### W7 — Combine fallback + flow (D7)
- **Files:** `crates/ops/src/*` (grid CSG fallback, gated by G0.2), `crates/cli/src/main.rs` (`combine` error path), `crates/app/src/lib.rs` (combine dialog result copy).
- After G0.1, `combine` succeeds via exact boolean for the user's pair. If G0.2 shipped: on exact-boolean error, run the voxel union at 0.1 mm grid, then write the report note; CLI and UI both surface the `used voxel fallback` sentence verbatim.
- **Tests:** `crates/ops/tests/` fallback unit tests (self-intersecting operands); CLI `combine` on the owlbear+base copies → exit 0, watertight, volume within 2 % of sum of parts; harness case `combine_fallback_copy` asserts the dialog shows the fallback note when applicable.

### W8 — Docs, spec and verification
- @ux-designer: extend `docs/phase3/ux.md` (new checks 41+ covering D1–D7 exact strings, Preferences line, hint updates), `docs/user-guide.md` (shortcuts table, invert-pan, deep repair, locks, progress), `CHANGELOG.md` [Unreleased].
- @researcher: memo on iterative mesh-repair practice (winding-number/octree style passes, hole-fill order, degenerate collapse thresholds) and voxel/SDF CSG options in Rust — to back W4/W7 design and defaults.
- @application-tester: independent harness cases (names above) + CLI checkers for D4/D7 with the real user files copied to scratch; performance note: deep repair on 1.68M tris must stay ≤ 10 min.
- Gates: F1 (pan toggle), F2 (shortcuts), F3 (live preview single-undo), F4 (deep repair → watertight + honest failure mode), F5 (progress visible), F6 (locks), F7 (owlbear+base merge succeeds or honest fallback note). All gates need independent evidence, same protocol as Phases 3.1/4.

## Verification checklist

1. `make check` (fmt + clippy `-D warnings` + layers + tests) green; `cargo test --workspace` all suites.
2. UI harness: existing 69-step workflow + `camera_nav`, `nav_presets`, `gizmo_drag`, `picking`, `undo_redo` still pass (D3 changes undo semantics — watch the `gizmo_drag` case).
3. CLI: owlbear deep-repair + merge reports saved under `tools/verify/results/` (evidence).
4. `check_docs.py`/`check_ci.py`/`check_packaging.py`/`check_spdx.py` stay PASS; 3-OS CI green (macOS job retrigger pending infra — see repo Actions).
5. Product owner re-runs the exact two files in the app and confirms the merged print.

## Risks & open questions

- **R1 (biggest):** deep repair may not converge on the owlbear's 19 remaining boundary edges / 4 non-manifold edges within 10 min (G0.1 decides). Fallback position: honest `Could not fully repair — N issues remain` + voxel merge (detail loss) + `--simplify` suggestion.
- **R2:** live per-frame `gesture_delta` on 1.6M-tri meshes could chug; mitigation — delta ops are O(vertices) transforms; if too slow, decimate to 30 Hz or show ghost (D3 allows revisiting only with owner approval).
- **R3:** `M`/`R`/`S` while a text field is focused must be inert — guard with `ctx.wants_keyboard_input()`.
- **R4:** voxel fallback at 0.1 mm grid on an 84 MB input may blow memory/time — cap grid cells (e.g. 512³ with bbox fit) and measure in G0.2; if it fails, exact-only + honest error.
- **Open:** should scale locks persist across restarts (deferring to v1.0 unless the owner asks); exact deep-repair time-box default (proposed 10 min); whether the AppImage/Flatpak builds need the new `--deep` help text (docs update covers it).

## Execution order

Phase 0 gates (G0.1, G0.2) → charter + dispatches → W1+W2+W3+W6 (UI round, smallest) → W4+W7 (repair/combine) → W5 (progress) → W8 (docs/tester) → independent verification rounds → report. Each round: engineer commits, UX syncs spec, tester verifies, coordinator reconciles — same as Phases 3.1/4.
