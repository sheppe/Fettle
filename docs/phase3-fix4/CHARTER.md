# Phase 3.4 — UI Feedback Round 4: CHARTER

**Date:** 2026-12-19 · **Baseline:** `a852239` (Phase 3.3 PASS, pushed) · **Plan:** `docs/phase3-fix4/PLAN.md` · **Report (to be written):** `docs/phase3-fix4/PHASE3_4_REPORT.md`

**Goal:** owner reports drag-and-drop from the file explorer does nothing. Want: drop model files onto Fettle → they load, or add to the existing scene.

## Root cause (recon + tester correction, 2026-12-19)

- ~~Drop handling lives only in `smoke_step()` and never runs from `show()`.~~ **CORRECTED by independent baseline repro (`dcce..`/round1): `show()` DOES call `probe_step`/`smoke_step` (`lib.rs:2612-2613`), so drops ARE processed in the real window at baseline.** The coordinator misread the call-site context; the tester proved it with `Harness::build_eframe` injecting dropped files through the real path.
- Actual baseline defects (verified by repro at `a852239`):
  1. dropped **STL opens the legacy units dialog** instead of direct-mm add-to-scene (D3) — the drop appears to "do nothing" until you find the dialog;
  2. **no hover overlay** (keys on `dropped_files`, not `hovered_files`) — no drop-target feedback (D2);
  3. dropped **`.fettle` project errors as unsupported format** (should open via the dirty-guard flow);
  4. unsupported-file copy is the IO wording, not the D3 error; **no 32-file cap**;
  5. on **native Wayland** no drop events are delivered at all (winit 0.30.13 has no Wayland DnD — researcher-verified; separate from the app).
- IO-supported extensions: `.stl`, `.obj`, `.ply`, `.3mf` (plus `.fettle` projects).

## Owner rulings / product decisions (2026-12-19)

- **D1** Drops must work in the real window: extract the handler from `smoke_step` into a shared path called from both `show()` (real app) and the harness entry.
- **D2** Show the drop overlay while files are **hovered** over the window (exact copy per UX); post-drop, the normal busy/status feedback applies.
- **D3 Semantics:** dropping model files (`.stl/.obj/.ply/.3mf`) **adds them to the existing scene** (never clears); a dropped `.fettle` project **opens the project** (existing dirty-guard flow); mixed drop → project opens, model files skipped with a status note. Dropped models import **directly with default units (mm)** — no units modal for drops (File ▸ Import keeps its dialog). Unsupported extensions are skipped with a plain status error listing supported types. Cap 32 files per drop (extra ignored + noted).
- **D4** Drops while a modal dialog is open are ignored silently (unchanged); overlay suppressed while a dialog is open.
- **D5 Wayland reality:** the app runs on KDE Wayland (winit 0.30.13). @researcher verifies whether winit 0.30.13 delivers external file DnD on Wayland (X11/XWayland certainly works) and documents user guidance (e.g. `WINIT_UNIX_BACKEND=x11` fallback, File ▸ Import). Docs-only; the handler stays platform-agnostic.

## Gates (independent evidence)

- **G1** Real-path drop: harness-injected dropped files **add a model to an existing scene** (object count + digest + status), via the `show()` path (not just the smoke path).
- **G2** Hover overlay: overlay appears while files hover (hovered_files), exact copy, suppressed with a dialog open.
- **G3** Semantics: `.fettle` open with dirty guard; mixed drop note; unsupported ext exact error; 32-file cap; direct mm import for dropped STLs.
- **G4** Wayland guidance lands in user guide + report (researcher-backed).

## Ownership & rails (unchanged)

- **@software-engineer:** `crates/**`, `Makefile`, `scripts/**`; no `unsafe`; clippy `-D warnings`; fmt; all tests green; SPDX on new files; never edit `tools/verify/**`, `docs/**`, `README.md`; no push.
- **@ux-designer:** `docs/phase3/ux.md` §11 + checks 51+, `docs/user-guide.md` (import/drop section + Wayland note), `CHANGELOG.md`; check_docs PASS.
- **@researcher:** `docs/phase3-fix4/research.md` (winit Wayland DnD verdict + guidance; cited; no code edits).
- **@application-tester:** `tools/verify/**` (harness drop-injection cases, baseline, verdicts); no multi-MB binaries committed.
- **@coordinator:** charter/status/team log/report; commits; verdict. Never write to `/run/media`; no fabricated numbers; owner bar: well-written, robust, secure.
