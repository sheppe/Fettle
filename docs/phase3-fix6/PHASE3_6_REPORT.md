# Phase 3.6 — Long-Operations Responsiveness (Simplify Lock-Up): Report

**Date:** 2026-12-21 · **Baseline:** `3e87dc5` (Phase 3.5 RESOLVED) · **Final verified HEAD:** `b900da5` · **Charter:** `CHARTER.md` · **Independent verdicts:** `tools/verify/results/phase3-fix6/round{1,2,3}/FINDINGS.md`

## Verdict

**RESOLVED (AGENT-VERIFIED).** The reported freeze — simplify on the 1.68M-tri owlbear locking up the app with zero feedback — is fixed: all slow modify operations now run on the background worker with live busy feedback, the UI stays responsive throughout, and results apply correctly with undo. Round 2/3 additionally caught and closed a latent correctness defect the new visibility exposed: simplify could report success on a non-watertight output; it now enforces strict watertightness (bounded cleanup → honest failure) across app, CLI, and script paths.

## Root cause

The Simplify dialog dispatched `run_command(Command::Simplify)` **synchronously on the UI thread** (`lib.rs:5349/5362` → `engine.exec_simplify`): the decimation blocked repaints/input for the entire run — the app was alive but frozen, with no indicator. Hollow, Cut, Emboss, Lithophane, Settle shared the synchronous path (Settle measured >120 s at 602k tris — a hidden freeze of its own).

## Implementation (D9 — no long op on the UI thread or without feedback)

| Item | Change | Evidence |
|---|---|---|
| Async routing (`c395eea`) | `BusyKind::{Simplify, Hollow, Cut, Emboss, Lithophane, Settle}`; `LONG_OP_TRI_THRESHOLD = 50_000`; generic `start_async_command` (engine clone → worker → generation-guarded apply); boolean delegates to the same worker | dispatch latency measured 1.6–2.6 ms (app), 21.1 ms (debug test) |
| Busy copy (`f0bd69b` §13, checks 58–62) | `Simplifying…/Hollowing…/Cutting…/Embossing…/Creating lithophane…/Settling… {elapsed:.1} s` — elapsed only (kernel exposes no progress callback; no fake percent) | tester: 2,506 busy samples during the owlbear run |
| Cancel | Kernel has no interrupt hooks (monolithic simplify/cut/hollow/emboss calls; no token infrastructure) → busy shows **`Cancel unavailable`** + tooltip `This operation cannot be cancelled.` — honest, not fake; boolean keeps its working `Cancel operation` (`async_boolean` 14/14) | engineer kernel investigation; tester G2 |
| Watertight guard (`2b76547`) | `simplify_to_target` now: decimate → volume ≤1% → `diagnose` → if not strict watertight, one bounded `cleanup_boolean_output` pass (reused unchanged) → accept only if `cleaned.watertight && strict_watertight(&diagnose(&cleaned.mesh))` → else **honest failure** `Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.`; scene/undo untouched; engine + `fettle repair --simplify` + `fettle run` scripts all covered; deterministic fixture (noisy grid ratio 0.4 breaks, 0.5 succeeds) | tester round 3: guard 3/3 |

## Verification (independent, tester)

- **The owner's exact scenario:** repaired 1,680,604-tri owlbear, Simplify 50% → dispatch 15.99 ms, busy text live 0→250.5 s, **95,754 UI steps during the op, max step 17.90 ms (no freeze)**, op wall **250.51 s**, result… **honest failure** (see Product reality below); scene/digest/undo unchanged (undo 1→1).
- Synthetic success path clean: 120k-tri bumpy grid → 60,000 tris in 6.9 s, `strict_watertight=true` (all diagnostics 0), undo restores.
- Small sync path (5,120-tri icosphere): 2,528 tris, watertight true, volume 0.39%; CLI numbers identical to app.
- Raw non-watertight input still rejected up front (`run repair first`, 1.8 s).
- Emboss/Lithophane/Settle driven: dispatch ≤6.2 ms, correct busy copy, correct results, undo intact.
- Regression at HEAD: **162 tests / 0 fail**, fmt/clippy clean, SPDX 79/79, docs 27/27, full harness group green (all counts in `round3/FINDINGS.md`).

## Product reality for the owner (decision required)

The 1.68M-tri repaired owlbear **cannot currently be simplified to 50%**: the kernel decimation + bounded cleanup cannot produce a strict-watertight result on that mesh, so after ~250 s (responsive, with live feedback) the app now fails honestly and leaves the mesh untouched. This satisfies D9 and the watertightness contract (a silently broken mesh is worse than an honest error), but if simplifying such meshes must *succeed*, the kernel's decimation needs quality work (manifold-preserving strategy / different tolerance approach) — a new work item (suggest Phase 3.7), ideally adding cancellation so long decimations can be stopped.

## Residuals

- Kernel simplify quality/cancellation for large organic meshes — owner decision (above).
- Cancel remains unavailable for the six kernel-bound ops (kernel limitation, honestly labelled); boolean/import keep their existing controls.
- Release artifacts (tarball/AppImage/Flatpak 0.1.0) still not rebuilt since Phase 3.2.

## Artifacts

- Commits: `e3d6bbb` charter · `f0bd69b` UX §13/checks 58–62 · `55334ab` R1 harness + findings · `c395eea` async routing · `4bd4a31` R2 owlbear completion + guard defect · `2b76547` watertight guard · `b900da5` R3 verdict.
- Findings: `tools/verify/results/phase3-fix6/round{1,2,3}/FINDINGS.md`; harness source `tools/verify/ui_harness/src/fix6.rs`.
