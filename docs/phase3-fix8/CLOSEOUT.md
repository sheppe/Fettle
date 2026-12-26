# Phase 3.8-fix (phase3-fix8) — close-out: repair dead end (winding residue, hidden deep offer, error path)

**Owner report (2026-12-26):** "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl` (500,037 triangles, 25,001,934 B). **Code pin:** `552ec76`. **Status:** PASS — 0 open P0/P1/P2.

## What was wrong

- **Hole-fill winding residue was not counted.** On non-planar holes the fill pass could emit a patch triangle with reversed winding; the mesh stayed edge-watertight but the kernel rejected it (`post.inconsistent_edges=6`), normal repair exited 1 in ~2 s, and the report said `4 found, 4 fixed, 0 remaining` beside `Mesh is NOT watertight` (`partially_repaired`).
- **The deep offer was hidden when `remaining == 0`.** The report dialog showed `Try deep repair (slower)` only when `remaining > 0`, so the dragon report offered only `Close` — the owner's "deep repair buttons are gone".
- **Repair errors were a dead end.** A repair `Err` (sync or async) only set the red status line — no report dialog, no deep offer.

## What changed

- **Repair integrity:** hole-fill patch triangles now follow the loop cyclic order and patches are validated before append; consistent orientation is restored after every topology-changing pass; any residual post-repair flipped normals are counted as a remaining `flipped faces` issue, so a report never shows `0 remaining` beside a non-watertight or kernel-rejected mesh and never claims `repaired` for one. Dragon head normal repair: exit 0, 500,037 → 500,040 tris, volume 352,046.595 mm³, `kernel_valid=true`, `issues_remaining=0`, clean-host 3.220 s / 3.222 s, output byte-identical across runs (`b972c440…`), `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- **Deep offer rule (D-F8-1):** `Try deep repair (slower)` is shown in the Repair report dialog whenever the result is not clean, watertight and kernel-valid — counted issues remaining, `partially_repaired` / `could_not_repair`, not watertight, or kernel rejected; clean, advisory-only and already-repaired reports show only `Close`.
- **Repair error dialog (D-F8-2):** an `Err` on either path opens `Repair report — "{name}"` with no `Before:`/`After:` lines, the plain error sentence as its single item line, `Result: Could not repair — {sentence}`, and an enabled `Try deep repair (slower)` beside `Close`; `Close` leaves the red error status, a cancelled run stays `Cancelled. Scene unchanged.` with no dialog, and a deep retry re-renders honestly.
- **One result sentence and thin-wall digits (D-F8-11/12/13):** the dialog `Result:` line, the status bar and the CLI `Result:` line come from one sentence builder with identical thin-wall digits (`0.01 mm`, never `0 mm`); the status-bar rounding note (N1) is closed at `552ec76`.
- **Harness (D-F8-5):** the 7 formerly fixture-absent harness cases (3 known F-8 + 4 `complex_*`) now generate their fixtures in-process.

## Verification summary (code pin `552ec76`)

- `phase3_fix8_gate.py` PASS 6/6; `phase3_fix7_gate.py` PASS 7/7.
- `cargo test --workspace`: 273 passed / 0 failed / 0 ignored (57 binaries); fmt, clippy `-D warnings`, layers, SPDX and docs 27/27 clean.
- UI harness: 70/70 cases, 492/492 checks, 0 skipped (`ui_fix14_repair_dialog_states` 21/21, `ui_fix14_dragon_repair` 5/5, `ui_fix14_recovery_deep` 4/4, `ui_fix13_cancel_repair` 23/23).
- Corpus sweep `corpus/real`: 200/200 STLs attempted; identical histograms before and after — checked 111 / clean 77 / repaired 11 / partially_repaired 1 — 0 regressions, 0 zero-remaining-non-watertight, `kernel_valid` 200/200.
- UX R2 real-pointer review PASS at `64be05d` (0 open P0/P1; 30 screenshots `docs/phase3-fix8/shots/r2-*.png`; acceptance checks 73–76 in `docs/phase3/ux.md` §16); the one P2 note (N1) was closed by the tester R2 re-check at `552ec76`.
- Owlbear Cub regression: normal repair unchanged honest partial (7 found / 6 fixed / 1 remaining, 1,600,004 tris); `--deep` repaired strict in 2 rounds (was 3), 1,600,010 tris, volume 4378.05147.

## Where documented

- [`docs/user-guide.md`](../user-guide.md): "Reading the Repair report" (honest residue template, zero-remaining rule, matching thin-wall digits), "Repair errors", "Deep repair" (offer rule), "Repair scope" (winding fix and dragon example), "Large models", CLI `fettle repair`, FAQ.
- [`CHANGELOG.md`](../../CHANGELOG.md): `[Unreleased]` Added (repair recovery and honest reports) and Fixed (winding integrity, honest remaining counts, one result sentence).
- [`UX_DELTA.md`](UX_DELTA.md), [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md), [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md) §4 and §4.8, [`RESEARCH.md`](RESEARCH.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), and `docs/phase3/ux.md` §16 checks 73–76.

## Residual notes (P3, non-blocking, not fixed)

- **N2:** the dragon `Result:` line wraps cleanly at a word boundary but splits "thin / walls"; readable, optional non-breaking-space polish.
- **N3 (pre-existing):** tall reports (e.g. owlbear) put the `Result:` line below the 520 px scroll fold until scrolled; footer buttons stay pinned.
- **N4 (existing semantics):** on non-clean repairs the centre `Repair:` summary reflects the unchanged scene, not the report's remaining category.

## Status

**PASS** — phase3-fix8 verified and UX-reviewed, 0 open P0/P1/P2; the owner report is addressed (deep offer restored, dragon head normal repair exit 0 in about 3 s); close-out docs complete. Coordinator final gate and `docs/phase3-fix8/STATUS.md` remain.
