# Phase 3.4 — TEAM LOG

## Kickoff — 2026-12-19

- Owner: "drag and drop doesn't work. I want to be able to drag models from the file explorer into Fettle and have it load them or add them to the existing scene."
- Coordinator recon: drop handler exists only in `smoke_step()` and is invoked solely from the kittest entry `ui(ctx)` (`lib.rs:2612`); the real eframe path `show()` never processes drops → drops dead in the real app on every OS. Overlay keys on `dropped_files` instead of `hovered_files`. IO supports `.stl/.obj/.ply/.3mf` + `.fettle`.
- Product decisions (D1–D5 in CHARTER): real-window drops; hover overlay; models ADD to existing scene with direct mm import (no units modal for drops); `.fettle` opens project with dirty guard; mixed → project + skip note; unsupported skipped with exact error; 32-file cap; drops ignored while modal open; Wayland guidance via researcher memo.
- Charter/STATUS/PLAN/TEAM_LOG written; team dispatched.

## Round 1 — dispatched

- @software-engineer: extract shared drop handler; call from `show()` + harness entry; semantics per D3; hover overlay per D2; enable drop injection for the harness (kittest RawInput or refactor + tests).
- @ux-designer: §11 + checks 51+ (overlay copy, status wording, semantics), user guide, CHANGELOG.
- @researcher: winit 0.30.13 Wayland external DnD status + KDE Dolphin guidance + fallbacks → `docs/phase3-fix4/research.md`.
- @application-tester: drop-injection harness cases + baseline capture.

## Round 1 — results

### @ux-designer → DONE — commits `e8a8dfe`, `d6eacb3`
- §11 + **checks 51–56** with the exact copy table (overlay singular/plural, per-file result, project/mixed, unsupported, 32-cap); user-guide drag-and-drop section; CHANGELOG. Round 2: Wayland guidance corrected after the memo — `env -u WAYLAND_DISPLAY fettle-app` (WINIT_UNIX_BACKEND removed in winit 0.29); `WINIT_UNIX_BACKEND` zero occurrences left; check_docs 27/27.

### @researcher → DONE — commit `b311f03` (`docs/phase3-fix4/research.md`, 79 lines)
- **Verdict (source-verified): winit 0.30.13 has NO external Wayland drag-and-drop** — `platform_impl/linux/wayland/` contains zero DnD/data-device code; events exist only on Windows/macOS/X11. Upstream: PR #4729 (0.30 backport) open/unmerged; Wayland drops only in 0.31.0-beta.5 (new API; egui 0.37 pins 0.30). KWin's Wayland↔XWayland bridge carries Dolphin→XWayland drags. `WINIT_UNIX_BACKEND` removed in winit 0.29 → fallback is `env -u WAYLAND_DISPLAY fettle-app`. egui-winit 0.37 maps the three events 1:1 (no egui-side gap). Adjacent finding: `.desktop` `Exec=fettle-app` has no `%f` and the app rejects positional args → "Open With" can't pass files.

### @application-tester → DONE — commits `c804b5c` (R1), `3e0e731` (R2 final verdict)
- **Corrected the coordinator's root cause**: baseline repro with `Harness::build_eframe` injecting dropped files through the real path proved `show()` DOES process drops (`probe_step`/`smoke_step` are called from `show()`, `lib.rs:2612-2613`). Real baseline defects: STL drop opened the units dialog (looked like nothing happened); no hover overlay (wrong event key); `.fettle` drop errored unsupported; wrong unsupported copy; no 32-cap. Charter/STATUS corrected (`a3aed5e`).
- Injection mechanism: `Harness::input_mut() -> &mut egui::RawInput`; egui 0.37 `dropped_files` is `Vec<Arc<dyn DroppedFile>>` (trait handle) — harness defines `F4Drop(PathBuf)`; hover via `egui::HoveredFile { path, mime }`; `RawInput::take()` consumes dropped_files once, hover is cloned per step (must clear).
- R2 final: **G1 PASS** (`drop_repro_baseline` 4/4 real-path STL/OBJ import; `drag_drop_import` 3/3 direct mm, no units dialog; phase34 4/4), **G2 PASS** (`drag_drop_overlay` 5/5 after fixing the hover-repaint harness quirk: step + clear, never `run()` while hovering), **G3 PASS** (`drag_drop_project_open` 6/6 dirty guard + mixed note; `drag_drop_unsupported` 4/4 exact error + 32-cap; `drag_drop_probes` 3/3 uppercase/empty-payload/public handle), **G4 PASS** (user-guide note final). Regression: **147 tests**, fmt/clippy clean, SPDX 75/75, docs 27/27, CI 16/16, packaging 32/32, robustness 13/13, cli_gate 26/26, harness group all green (incl. fix3 perf/render re-runs, pixel diff 0). **Defects: none.**

### @software-engineer → DONE — commit `b606509`
- `FettleApp::handle_dropped_paths` + pure `classify_dropped_paths`; `show()` processes `RawInput.dropped_files` via a frame guard (smoke_step dedup, other duties intact); semantics per §11 verbatim (direct mm, add-to-scene, `.fettle` dirty guard first-project-wins, mixed note incl. pending-note survival, unsupported first-offender error, 32-cap sync+async, modal-open ignore); hover overlay on `hovered_files` (dialog-suppressed, no post-drop flash); public `dropped_file_handle(PathBuf)` for harness injection; 147 tests (139 + 8), fmt/clippy clean, SPDX 75/75; all strings match §11.

### Coordinator — closure
- `PHASE3_4_REPORT.md` written; STATUS final; skill `fettle` updated. Charter root-cause corrected in-place (`a3aed5e`).
