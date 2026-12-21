# Phase 3.6 — STATUS

**Baseline:** `3e87dc5` · **Charter:** `docs/phase3-fix6/CHARTER.md` · **Report:** `docs/phase3-fix6/PHASE3_6_REPORT.md` (pending)

## Bug (owner, 2026-12-21)

Simplify on the 1.68M-tri owlbear locks up the app — no feedback, had to kill it.

## Root cause (confirmed)

Simplify dispatches `run_command(Command::Simplify)` **synchronously on the UI thread** (`lib.rs:5349/5362`) → blocks repaints/input for the whole decimation. The async worker pattern (clone engine → off-thread → generation-guarded apply; BusyKind + D5 busy text) exists but never covered Simplify. Same latent class: Hollow, Cut, Emboss, Lithophane (all sync via `run_command`).

## Ruling

**D9:** no long operation on the UI thread or without feedback — Simplify (and audited slow ops) go async with live busy text (`Simplifying… {elapsed:.1} s`); threshold >50k tris (repair rule); cancel wired if the kernel supports a token, else honestly disabled in the busy UI; audit table for every dialog op.

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 async simplify (busy text, responsive UI, correct result, undo) | ⏳ pending | — |
| G2 cancel (wired or honestly disabled) | ⏳ pending | — |
| G3 audit table for all dialog ops | ⏳ pending | — |
| G4 no regressions | ⏳ pending | — |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @software-engineer | audit all dialog ops; route slow ones through the async worker; cancel investigation | dispatched |
| 1 | @ux-designer | busy copy for new kinds, cancel copy, §13 + checks, user guide, CHANGELOG | dispatched |
| 1 | @application-tester | async simplify/other-op harness cases incl. real owlbear run; verdict | dispatched |
