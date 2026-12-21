# Phase 3.6 — TEAM LOG

## Kickoff — 2026-12-21

- Owner: simplify on the 1.6M+ tri owlbear locks up the app — no feedback, had to kill it; "whether it was processing in the background in a single thread or genuinely locked up" — unacceptable either way.
- Coordinator recon: Simplify dialog → `run_command(Command::Simplify)` synchronously on the UI thread (`lib.rs:5349/5362` → `exec_simplify`); whole app blocks (no repaints/input/busy text). Async worker pattern exists (BusyKind Boolean/Import/Repair/DeepRepair + generation guard + D5 busy text) — Simplify never routed through it. Hollow/Cut/Emboss/Lithophane share the synchronous path.
- Ruling D9 (owner): no long op on the UI thread or without feedback; async + busy text for Simplify and audited slow ops (>50k tris threshold); cancel wired if kernel-supported else honestly disabled; audit table for all dialog ops.
- Charter/STATUS written; team dispatched (engineer audit+fix, UX copy, tester verification).

## Round 1 (partial results — engineer still finishing)

### @ux-designer → DONE — commit `f0bd69b`
- ux.md §13 + checks 58–62 (busy copy per op, dialog-dispatch behaviour, threshold, cancel semantics).

### @application-tester → PARTIAL (improving) — commit `55334ab`
- **G1 PASS on synthetic:** `async_simplify` 7/7 — 120k-tri bumpy grid: dispatch 1.61 ms, dialog closes, busy `Simplifying… 0.0 s → 6.0 s`, **2,321 harness steps during the op** (UI responsive; max step 15.49 ms), result `Simplified "bumpy100" — 120,000 → 60,000 tris (−50.0%), volume change 0.0%.`, undo restores.
- **Real owlbear:** raw copy honestly rejected (`not watertight — run repair first`, 1.48 s); after `--deep` (36.17 s) Simplify 50% ran the full 300 s harness budget **without completing** — UI stayed responsive the whole time (101,274 steps, mean 2.97 ms, max 175.3 ms) but the 1.68M-tri decimation itself takes >300 s. Completion time unverified.
- **G2 PASS (honestly disabled):** busy state shows `Cancel unavailable` for Simplify/Cut/Hollow (kernel can't be interrupted); boolean keeps its working Cancel (`async_boolean` 14/14).
- **G3 audit as landed:** Simplify/Hollow/Cut/Emboss/Lithophane/Settle all >50k async with per-op busy text; Boolean/Import/Repair unchanged; `async_modify_ops` 2/2; Hollow 52k dispatch verified (result was an honest wall-thickness error — success copy not driven); Emboss/Lithophane/Settle code-routed, not independently driven.
- **G4:** 156 tests / 0 fail; fmt/clippy/SPDX 77/77/docs 27/27; full harness group green.
- **Round-2 items:** (a) engineer must land commits; (b) verify a real owlbear simplify to completion with a long budget and quote the true wall time; (c) decide whether >5-min decimation needs kernel perf work or the busy feedback suffices (owner call).

## Round 2 — @application-tester → DONE — commit `4bd4a31`

- **G1 closed:** owlbear simplify 50% completes in **251.83 s** — UI responsive throughout (93,532 steps, mean 2.97 ms), result 1,680,604 → 840,292 tris (−50.0%), volume 0.055%, undo OK. **Defect found (P1/P2):** result NOT strict watertight — `simplify_to_target` only guarded volume, not watertightness.
- G3 closed: Emboss/Lithophane/Settle driven (dispatch ≤6.2 ms, correct busy copy, correct results). G4: 156 tests at HEAD `c395eea`, all groups green.

## Round 3 — guard fix + verification

### @software-engineer → DONE — commit `2b76547`
- `simplify_to_target`: decimate → volume ≤1% → diagnose → if not strict watertight, one bounded `cleanup_boolean_output` pass (reused unchanged) → accept only if cleaned + strict watertight → else honest failure (`Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.`). Engine + `fettle repair --simplify` + `fettle run` covered; deterministic fixture (noisy grid ratio 0.4 breaks watertightness, 0.5 succeeds).

### @application-tester → DONE — commit `b900da5` (verdict `round3/FINDINGS.md`)
- **Round-2 P1/P2 CLOSED:** owlbear simplify now fails honestly (exact copy, scene unchanged, undo 1→1, UI responsive 95,754 steps / max 17.90 ms); synthetic success path strict-watertight true; small sync + CLI consistent; raw input still rejected up front. 162 tests / 0 fail at `2b76547`, all harness groups green, **no defects**.
- Product note: kernel decimation + cleanup cannot keep the 1.68M owlbear watertight at 50% — simplifying such meshes successfully needs kernel quality work (owner decision; suggest Phase 3.7, incl. cancellation).

### Coordinator — closure
- `PHASE3_6_REPORT.md` written; STATUS final; skill `fettle` updated. Owner decision pending: accept honest-failure behaviour or fund kernel simplify quality work.
