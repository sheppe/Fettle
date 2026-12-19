# Phase 3.4 — STATUS (final)

**Baseline:** `a852239` · **Charter:** `docs/phase3-fix4/CHARTER.md` · **Report:** `PHASE3_4_REPORT.md` · **Verdict: AGENT-VERIFIED PASS** (G1–G4 PASS; no defects; native-Wayland drops are a platform limitation)

## Rulings

D1 drops work in the real window (shared handler) · D2 hover overlay via `hovered_files` · D3 models add to existing scene (direct mm, no units modal for drops), `.fettle` opens project (dirty guard), mixed → project + skip note, unsupported skipped with exact error, 32-file cap · D4 drops ignored while modal open (overlay suppressed) · D5 Wayland guidance (researcher-verified: winit 0.30.13 has no Wayland DnD; XWayland via `env -u WAYLAND_DISPLAY`).

## Gates (final, independent — verdict `tools/verify/results/phase3-fix4/round2/VERDICT.md`, `3e0e731`)

| Gate | Verdict | Evidence |
|---|---|---|
| G1 real-path drop | ✅ PASS | `drop_repro_baseline` 4/4; `drag_drop_import` 3/3 (direct mm, no units dialog, scene preserved); phase34 tests 4/4 |
| G2 hover overlay | ✅ PASS | `drag_drop_overlay` 5/5 (exact copy, plural, no post-drop flash, dialog suppression) |
| G3 semantics | ✅ PASS | `drag_drop_project_open` 6/6 (dirty guard, mixed note); `drag_drop_unsupported` 4/4 (exact error, 32-cap); `drag_drop_probes` 3/3 (case-insensitive, empty payload, public handle) |
| G4 Wayland guidance | ✅ PASS | research memo + user-guide note (`env -u WAYLAND_DISPLAY fettle-app`); check_docs 27/27 |

**Suite at `a3aed5e`:** 147 tests passed · fmt clean · clippy `-D warnings` exit 0 · SPDX 75/75 · docs 27/27 · CI 16/16 · packaging 32/32 · robustness 13/13 · cli_gate 26/26 · full harness group green. Defects: none.

## Round history

| Round | Who | Outcome |
|---|---|---|
| R1 | UX | `e8a8dfe` §11 + checks 51–56, exact copy table |
| R1 | researcher | `b311f03` memo: **winit 0.30.13 has no Wayland DnD** (source-verified); XWayland fallback `env -u WAYLAND_DISPLAY` (WINIT_UNIX_BACKEND removed in 0.29) |
| R1 | tester | `c804b5c` baseline repro + fix4 cases; **corrected the coordinator's root cause** — `show()` does process drops; real defects: units-dialog-on-drop, no hover overlay, `.fettle` rejected, wrong unsupported copy, no cap |
| R1 | engineer | `b606509` shared `handle_dropped_paths`, frame-guarded `show()` processing, semantics per §11, hover overlay on `hovered_files`, public `dropped_file_handle` injection; 147 tests |
| R2 | UX | `d6eacb3` Wayland guidance corrected (`env -u WAYLAND_DISPLAY`); string audit clean |
| R2 | tester | `3e0e731` G1–G4 PASS, no defects; overlay harness quirk fixed (hover repaint); regression suite green |

**Next:** owner test (X11/XWayland for drops; native Wayland → File ▸ Import), optional follow-up: "Open With Fettle" (`%f`) association; revisit native Wayland drops on egui/winit upgrade; rebuild release artifacts.

## Baseline facts (recon + tester correction, 2026-12-19)

- ~~`show()` never processes drops~~ — **corrected by the tester's baseline repro**: `show()` calls `probe_step`/`smoke_step` (`lib.rs:2612-2613`), so drops were processed. Real baseline defects: STL drops opened the units dialog (looked like nothing happened); no hover overlay (wrong event key); `.fettle` drops errored "unsupported format"; unsupported copy was IO wording; no 32-file cap.
- On native Wayland no drop events are delivered at all (winit 0.30.13 has no Wayland DnD — researcher-verified from source).
- IO supported extensions: `.stl`, `.obj`, `.ply`, `.3mf` (`crates/io/src/lib.rs:62`) + `.fettle` projects.
- Stack: egui/eframe 0.37, winit 0.30.13 (Wayland + X11 features); app host: KDE KWin Wayland.
- Existing flows to reuse: `ImportStlDlg` (units dialog, `--dialog-paths` automation), `perform_import`, `PendingFileAction::Open` dirty guard, `execute_import_with_progress` / busy status (Phase 3.2 W5), 4096-tri progress callbacks.
