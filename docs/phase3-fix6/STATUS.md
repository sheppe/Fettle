# Phase 3.6 — STATUS (final)

**Baseline:** `3e87dc5` · **Final verified HEAD:** `b900da5` · **Verdict: RESOLVED (AGENT-VERIFIED)** — freeze fixed (all slow modify ops async with live busy text), honest cancel labelling, simplify watertight guard enforced; **owner decision open:** kernel simplify quality for large organic meshes (owlbear 50% now fails honestly after ~250 s instead of silently breaking watertightness) — see `PHASE3_6_REPORT.md`.

## Bug (owner, 2026-12-21)

Simplify on the 1.68M-tri owlbear locks up the app — no feedback, had to kill it.

## Root cause (confirmed)

Simplify dispatches `run_command(Command::Simplify)` **synchronously on the UI thread** (`lib.rs:5349/5362`) → blocks repaints/input for the whole decimation. The async worker pattern (clone engine → off-thread → generation-guarded apply; BusyKind + D5 busy text) exists but never covered Simplify. Same latent class: Hollow, Cut, Emboss, Lithophane (all sync via `run_command`).

## Ruling

**D9:** no long operation on the UI thread or without feedback — Simplify (and audited slow ops) go async with live busy text (`Simplifying… {elapsed:.1} s`); threshold >50k tris (repair rule); cancel wired if the kernel supports a token, else honestly disabled in the busy UI; audit table for every dialog op.

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 async simplify (busy text, responsive UI, correct result, undo) | 🟡 synthetic PASS (`async_simplify` 8/8: 120k tris, dispatch 1.61 ms, 2,321 steps during op, `Simplified … −50.0%`, undo OK); real owlbear UI-responsive but >300 s budget — completion run in Round 2 | tester `55334ab`, `round1/FINDINGS.md` |
| G2 cancel (wired or honestly disabled) | ✅ PASS — kernel has no interrupt hooks (monolithic simplify/cut/hollow/emboss calls) → busy shows `Cancel unavailable` + tooltip `This operation cannot be cancelled.`; boolean keeps working `Cancel operation` (`async_boolean` 14/14) | engineer `c395eea` |
| G3 audit table for all dialog ops | ✅ landed — Simplify/Hollow/Cut/Emboss/Lithophane(estimated-output>50k)/Settle → async >50k tris; Boolean (>20k) + Import (>8 MB) unchanged; Settle 602k measured >120 s (was a hidden freeze, now async too); Emboss/Lithophane/Settle driven-path verification in Round 2 | engineer audit in `round1` |
| G4 no regressions | 🟡 156 tests / 0 fail at WIP; re-verify at final HEAD in Round 2 | tester + engineer |

**Landed:** engineer `c395eea` (BusyKind×6, `LONG_OP_TRI_THRESHOLD = 50_000`, generic `start_async_command`, boolean delegates to same worker; measured dispatch 1.6–2.6 ms; 4 unit tests + `phase36.rs`).

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @software-engineer | audit all dialog ops; route slow ones through the async worker; cancel investigation | dispatched |
| 1 | @ux-designer | busy copy for new kinds, cancel copy, §13 + checks, user guide, CHANGELOG | dispatched |
| 1 | @application-tester | async simplify/other-op harness cases incl. real owlbear run; verdict | dispatched |
