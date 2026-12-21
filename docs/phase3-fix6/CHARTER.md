# Phase 3.6 — Long-Operations Responsiveness: CHARTER

**Date:** 2026-12-21 · **Baseline:** `3e87dc5` (Phase 3.5 RESOLVED, pushed) · **Report:** `docs/phase3-fix6/PHASE3_6_REPORT.md` (pending)

**Owner report:** "When I try to simplify the complex 'owlbear' model 1.6M+ tris, the app seems to just lock up. It stops responding. I let it sit for a long time and it just wasn't responding. I'm not sure if it was processing in the background in a single thread or if it genuinely locked up. I had to kill it. Either way there was no feedback and that obviously is unacceptable."

## Root cause (coordinator recon, confirmed)

- The Simplify dialog dispatches `self.run_command(Command::Simplify { … })` **synchronously on the UI thread** (`crates/app/src/lib.rs:5349/5362` → `engine.exec_simplify`). On a 1.68M-tri mesh the decimation blocks the UI thread for the entire run: no repaints, no busy indicator, no input — the app appears dead. It **was** processing (single-threaded, on the UI thread), but with zero feedback.
- The async worker pattern already exists for exactly this (`start_async_boolean` / `start_async_import` / `start_async_repair`: clone engine → run off-thread → apply result via generation guard; `BusyKind::{Boolean, Import, Repair, DeepRepair}` + D5 busy text). **Simplify was never routed through it.**
- Same latent bug class in other dialog ops, all synchronous via `run_command`: **Hollow** (inward offset + kernel difference — O(mesh), slow on big meshes), **Cut** (kernel boolean — slow), **Emboss** (boolean on the target mesh), **Lithophane**, **Settle** (BVH raycast — fast, likely fine).

## Owner ruling (D9)

**No long operation may run on the UI thread or without feedback.** Specifically:

1. **Simplify** runs on the async worker with live busy feedback (`Simplifying… {elapsed:.1} s`; percent only if the kernel provides progress — do not fake it). The dialog closes on dispatch; results/errors apply via the existing generation guard with the existing error copy.
2. **Every other dialog operation is audited**: anything that can be O(mesh)-slow on large meshes (expect Hollow, Cut, Emboss) gets the same async treatment; genuinely fast ops (Settle, validation steps) may stay synchronous **with a documented rationale in the audit table**.
3. **Threshold:** reuse the repair rule (>50,000 tris → async); smaller meshes stay synchronous for existing widget/test flows. Quote measurements.
4. **Cancel:** investigate what the kernel supports (`CancelToken` exists for robust-engine paths). If the op can honour a token mid-run, wire a Cancel control on the busy state; if it genuinely cannot be interrupted, the busy state must say so honestly (UX copy) — never a fake cancel. No infinite "stuck" appearance: the UI stays responsive either way.
5. The user must always be able to tell the app is alive: viewport repaints and input during any long op.

## Gates (independent evidence)

- **G1 async simplify:** harness case on a large runtime-generated mesh (and the real owlbear copy in scratch, never `/run/media`): dispatch → dialog closes, busy text visible with elapsed time, **UI steps continue during the op** (no stall beyond budget), final status/result correct, triangle count reduced per the ratio, undo works. Real-owlbear run quoted (time, result).
- **G2 cancel:** behaviour per the kernel investigation — wired and tested, or honestly disabled with UX copy.
- **G3 audit table:** every dialog op classified (sync/async, threshold, rationale) in the report; slow ones fixed.
- **G4 no regressions:** full workspace tests, fmt/clippy, existing harness group green (incl. `async_boolean`, `busy_indicator`, `large_mesh_drag_perf`, drag-drop suite).

## Ownership & rails (unchanged)

- @software-engineer: `crates/**`; never edit `tools/verify/**`, `docs/**`, `README.md`; no push; no `unsafe`; clippy `-D warnings`; fmt; all tests green; SPDX on new files.
- @ux-designer: busy copy for new kinds + cancel copy (if wired), `docs/phase3/ux.md` (§13 + next check numbers), `docs/user-guide.md` (simplify/long-ops section), `CHANGELOG.md`; check_docs PASS.
- @application-tester: `tools/verify/**` only; commit there; no multi-MB binaries; generate fixtures at runtime.
- @coordinator: charter/status/team log/report; owner decisions; pushes from user-present turns.
- Every quoted number from a command actually run (quote it in EVIDENCE); no fabricated numbers; no destructive commands; never write to `/run/media`; owner bar: well-written, robust, secure.
