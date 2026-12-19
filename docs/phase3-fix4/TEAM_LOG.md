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
