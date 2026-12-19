# Phase 3.4 — UI Feedback Round 4: Report

**Date:** 2026-12-19 · **Baseline:** `a852239` (Phase 3.3 PASS, pushed) · **Charter:** `docs/phase3-fix4/CHARTER.md` · **Plan:** `PLAN.md` · **Independent verdict:** `tools/verify/results/phase3-fix4/round2/VERDICT.md` (commit `3e0e731`)

## Verdict

**AGENT-VERIFIED PASS** — G1 (real-path drop import), G2 (hover overlay), G3 (semantics), G4 (Wayland guidance) all PASS; **no defects found** in scope at HEAD `a3aed5e`. Residuals are platform-owned (native Wayland) or human-owned (XWayland end-to-end drag).

## Owner feedback → what shipped

| # | Owner issue | Ruling | Implementation |
|---|---|---|---|
| 1 | "Drag and drop doesn't work. I want to drag models from the file explorer into Fettle and have it load them or add them to the existing scene." | D1–D4 | Shared `FettleApp::handle_dropped_paths` + `classify_dropped_paths` called from `show()` (real window, frame-guarded) and the harness path; dropped `.stl/.obj/.ply/.3mf` **add to the existing scene** with **direct mm import** (no units modal — the old dialog-on-drop behaviour was the "nothing happened" feeling), large files async with the Phase 3.2 busy indicator; `.fettle` projects open via the existing dirty-guard flow (first project wins); mixed drop → project + `Project opened — {n} dropped model files skipped.`; unsupported → `Unsupported file: {name} (supported: .stl, .obj, .ply, .3mf, .fettle).`; 32-file cap with `{n} more files ignored (32-file drop limit).`; drops ignored while a modal is open. **Hover overlay** now keys on `hovered_files`: `Drop to import` / `Drop {n} files to import`, dialog-suppressed, post-drop flash removed. |
| 2 | (platform) drops on the owner's KDE Wayland session | D5 | Researcher-verified from winit source: **winit 0.30.13 has no Wayland drag-and-drop at all** (events exist only on Windows/macOS/X11; 0.30 backport PR #4729 open; Wayland drops exist only in winit 0.31-beta, which egui 0.37 cannot consume). Guidance finalised in the user guide: drops work on X11/Windows/macOS; on native Wayland run `env -u WAYLAND_DISPLAY fettle-app` (XWayland — KWin bridges Dolphin→XWayland drags) or use File ▸ Import/Open. `WINIT_UNIX_BACKEND` was removed in winit 0.29 and is **not** a valid fallback. |

## Correction of record

The charter's initial root cause ("`show()` never processes drops") was **wrong** — the tester's independent baseline repro (`Harness::build_eframe` injecting dropped files through the real path) proved `show()` does call the drop step. The coordinator misread the call-site context; the charter records the correction. The real baseline defects were the ones listed above (units-dialog-on-drop, missing hover overlay, `.fettle` rejected as unsupported, wrong unsupported copy, no cap) plus the platform gap. This is recorded in `CHARTER.md` and the tester's `drop_repro_baseline` case.

## Gate evidence (independent, at `a3aed5e`)

| Gate | Verdict | Numbers |
|---|---|---|
| **G1** real-path drop | PASS | `drop_repro_baseline` 4/4 (real `show()` STL drop: objects 1→2, digest `ed22ba59…`→`bf5b4bb1…`, `units_dialog_open=false`, status `Imported "repro_drop" — 12 tris (stl).`); `drag_drop_import` 3/3 (Box 1 + drop_a.stl + drop_b.obj → 3 objects, direct mm, no units dialog); phase34 integration tests 4/4. |
| **G2** hover overlay | PASS | `drag_drop_overlay` 5/5 — 1 file paints exact `Drop to import`, 3 files `Drop 3 files to import`; no post-drop flash; Preferences dialog suppresses overlay; drop while dialog open leaves scene unchanged. |
| **G3** semantics | PASS | `drag_drop_project_open` 6/6 (clean open; dirty guard Save changes? Save/Discard/Cancel; mixed exact note; note survives the guard; two projects → first only); `drag_drop_unsupported` 4/4 (exact error, multi names first, 40 files → 32 + `8 more files ignored (32-file drop limit).`, 32 files → no note); `drag_drop_probes` 3/3 (uppercase `.FETTLE`/`.STL`, public handle, empty-path payload ignored, no panic). |
| **G4** Wayland guidance | PASS | `docs/phase3-fix4/research.md` (source-verified verdict table); user-guide note with `env -u WAYLAND_DISPLAY fettle-app` + File ▸ Import/Open; check_docs 27/27. |

**Regression suite:** workspace **147 passed / 0 failed** (139 + 8); fmt clean; clippy `-D warnings` exit 0; SPDX 75/75; checkers docs 27/27 · CI 16/16 (28 pins) · packaging 32/32; `phase3_fix2_robustness.py` 13/13; `phase3_fix2_gate.py` 26/26; full harness group green (incl. `large_mesh_drag_perf` 5/5 and `render_correctness_regression` 6/6 re-run with pixel diff 0). String audit vs `ux.md` §11: all match verbatim.

## Defects found in-round

None at HEAD `a3aed5e` (the charter-root-cause correction above was a documentation fix, not a code defect; the tester's overlay-case loop was a harness quirk — egui 0.37 requests immediate repaint while hover input persists — fixed in the harness, documented).

## Residuals (documented, non-blocking)

- **Native Wayland drops are impossible on winit 0.30.13** — platform limitation, upstream PR #4729 open / winit 0.31-beta has the new API. Revisit when egui/eframe update winit. XWayland (`env -u WAYLAND_DISPLAY fettle-app`) works per KWin's bridge; the end-to-end Dolphin→Fettle drag on XWayland is **human-verified by the owner** (not automatable here).
- "Open With Fettle" from a file manager: `Exec=fettle-app` has no `%f` and the app rejects positional args (researcher note) — potential small follow-up feature.
- Display-env dependency for app-smoke screenshot cases in CI shells (round-2 note: set `WAYLAND_DISPLAY` or run headless).
- Release artifacts (tarball/AppImage/Flatpak) still not rebuilt since Phase 3.2; version remains 0.1.0 with `CHANGELOG.md` [Unreleased] entries.

## Artifacts

- Evidence: `tools/verify/results/phase3-fix4/round1/` (baseline repro + suite), `round2/` (VERDICT.md, cases, checkers); `tools/verify/ui_harness/src/fix4.rs`.
- Docs: `docs/phase3/ux.md` §11 + checks 51–56; `docs/user-guide.md` (drag-and-drop + Wayland note); `CHANGELOG.md`; `docs/phase3-fix4/research.md`.
- Key commits: `f4a18ac` charter · `e8a8dfe` UX spec · `b311f03` research memo · `d6eacb3` Wayland guidance correction · `c804b5c` tester baseline/injection · `b606509` drop fix · `a3aed5e` charter correction · `3e0e731` final verdict.
