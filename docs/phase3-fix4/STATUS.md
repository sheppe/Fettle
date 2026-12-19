# Phase 3.4 — STATUS

**Baseline:** `a852239` · **Charter:** `docs/phase3-fix4/CHARTER.md` · **Report:** `docs/phase3-fix4/PHASE3_4_REPORT.md` (pending)

## Rulings

D1 drops work in the real window (shared handler from `show()` + harness entry) · D2 hover overlay via `hovered_files` · D3 models add to existing scene (direct mm import, no units modal for drops), `.fettle` opens project (dirty guard), mixed → project + skip note, unsupported skipped with exact error, 32-file cap · D4 drops ignored while modal open (overlay suppressed) · D5 Wayland guidance (researcher-backed, docs-only).

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 real-path drop adds to existing scene | ⏳ pending | — |
| G2 hover overlay (exact copy, dialog suppression) | ⏳ pending | — |
| G3 semantics (project/mixed/unsupported/cap/direct mm) | ⏳ pending | — |
| G4 Wayland guidance in docs | ⏳ pending | — |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @software-engineer | wire drops into `show()` path, shared handler, semantics, overlay fix, harness injection support | dispatched |
| 1 | @ux-designer | §11 + checks 51+, overlay/status copy, user guide, CHANGELOG | dispatched |
| 1 | @researcher | winit 0.30.13 Wayland DnD verdict + user guidance memo | dispatched |
| 1 | @application-tester | drop-injection harness cases + baseline | dispatched |

## Baseline facts (recon 2026-12-19)

- Drop handling lives in `smoke_step()` (`lib.rs:5487-5512`), called only from the harness/context entry `ui(ctx)` (`lib.rs:2612`) — **`show()` (the real eframe path, `lib.rs:2528`) never processes drops** → drops do nothing in the real app on any platform.
- Overlay (`lib.rs:4077-4089`) keys on `dropped_files` (after-drop) instead of `hovered_files` (drag-over) → no drop-target feedback; empty-state text "Drag a model here, or use File ▸ Import…" exists (`lib.rs:4098`).
- IO supported extensions: `.stl`, `.obj`, `.ply`, `.3mf` (`crates/io/src/lib.rs:62`) + `.fettle` projects.
- Stack: egui/eframe 0.37, winit 0.30.13 (Wayland + X11 features); app host: KDE KWin Wayland.
- Existing flows to reuse: `ImportStlDlg` (units dialog, `--dialog-paths` automation), `perform_import`, `PendingFileAction::Open` dirty guard, `execute_import_with_progress` / busy status (Phase 3.2 W5), 4096-tri progress callbacks.
