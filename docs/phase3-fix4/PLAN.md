# Phase 3.4 — Implementation Plan (UI Feedback Round 4)

## W1 — wire drops into the real window (D1)
- Extract the drop logic from `smoke_step()` into a shared `FettleApp::handle_dropped_paths(&mut self, paths: Vec<String>)` (classification + semantics below); call it from **both** `show()` (real eframe path) and the harness entry `ui(ctx)` / `smoke_step` (keep smoke behaviour intact).
- Only paths with a real `Path` are handled (`DroppedFile::path()` may be None for non-file payloads) — skip others silently.
- Cap: first 32 files handled; extra counted and noted in status.

## W2 — hover overlay (D2)
- While `ctx.input(|i| !i.raw.hovered_files.is_empty())` and no modal dialog: paint the existing full-rect overlay with UX copy (singular/plural; counts). Remove the post-drop flash (old `dropped_files` keying).
- Drops while a modal dialog is open: ignored (unchanged); overlay suppressed.

## W3 — semantics (D3)
- Classify by extension (case-insensitive): `.fettle` → project open via the existing dirty-guard flow (`PendingFileAction::Open`); `.stl/.obj/.ply/.3mf` → import **add to existing scene**, direct mm (no units modal for drops; `perform_import`/`execute_import_with_progress`, async + busy for big files per Phase 3.2 W5); anything else → skipped, one status error listing the first offenders + supported list.
- Project + models mixed: project opens (scene replaced by the project), model files skipped with a status note.
- Status wording per `docs/phase3/ux.md` §11 (UX writing concurrently; fallback strings in the prompt below).

## W4 — harness injection for tests
- Investigate egui_kittest 0.37: if `Harness` can inject `RawInput` (dropped_files/hovered_files), use it; otherwise expose the handler for direct unit tests and route a harness case through the context entry. Document the chosen mechanism.

## Gates
- G1 real-path drop adds to existing scene (show() path, harness-injected) · G2 hover overlay exact + dialog suppression · G3 semantics (project dirty-guard, mixed note, unsupported error, cap, direct mm) · G4 Wayland guidance in docs.

## Verification
- Engineer tests: classification/mixed/unsupported/cap units; harness case `drag_drop_import` (add to existing scene), `drag_drop_overlay`, `drag_drop_project_open`, `drag_drop_unsupported`.
- Tester: independent re-run + verdict; researcher memo backs G4; UX copy audit.
