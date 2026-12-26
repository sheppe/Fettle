# R2 brief — @ux-designer — DR8-T5 real-pointer review of the fix (UX-8-1/2/3 + checks 73–76)

Repo `/home/sheppe/projects/fettle`, **code pin `64be05d`** (HEAD `9f89c57`, docs/tests only after the code commit). Release binaries `target/release/fettle*` were built at `64be05d` (`target/release/fettle-app` sha256 starts `791d2ae8…`). R1 artefacts: your `UX_DELTA.md` (normative), `UX_R1_REVIEW.md`, `docs/phase3-fix8/briefs/r1-ux.md`.

## What the team delivered since your R1 (all in TEAM_LOG)
- Engineer `bbe66b8` (repair): fill patches oriented by loop order + directed winding validation; `orient_consistent` after topology passes; residual winding → remaining `flipped_normals` (D-F8-7); CLI artifact + engine status recompute fixed. Dragon normal repair now: **exit 0, 3.2 s, `repaired`, watertight, kernel `NoError`**, 4 found/4 fixed/0 remaining + thin-wall warning.
- Engineer `b45440c`: `RepairMeta.kernel_rejected` + one `deep_offer()` predicate (`remaining>0 || !after_watertight || status ∉ {clean,checked,repaired,flagged} || kernel_rejected`) wired into both sync and async dialog-open conditions; `repair_error_dialog()` on both `Err` paths; renderer omits empty `Before:`/`After:`; error state keeps red status.
- Engineer `64be05d` (D-F8-11): one result-sentence source; dialog `Result:` now equals the CLI `Result:` for the same report (incl. the thin-wall suffix).
- Tester: gate PASS 6/6, fix7 gate 7/7, **harness 70/70 cases, 491/491 checks, 0 skipped**, corpus 200/200 identical histograms, **0 open P0/P1/P2**. New harness cases: `ui_fix14_repair_dialog_states` 21/21, `ui_fix14_dragon_repair` 5/5, `ui_fix14_recovery_deep` 4/4; `ui_fix13_cancel_repair` 23/23 (evidence `tools/verify/results/phase3-fix8/after/harness/cases/*.json`, `after/gate.json`, `VERIFICATION.md`).
- **Your R1 questions/answers (recorded):** Q1 kernel → **D-F8-8** (`kernel_rejected` field; UI keeps `validate_with_kernel:false`; other predicate arms cover it; unit tests in `crates/scene/tests/repair_meta.rs`); Q2 residue template → **approved as written** (D-F8-10); Q3 error-dialog identity/status → **confirmed as written** (D-F8-10). D-F8-11: dialog Result carries the CLI thin-wall suffix — check the wrap.

## Your R2 task: independent real-pointer review on `:20` (checks 73–76 in your `UX_DELTA.md` §7)
Screen: `. /home/sheppe/.hermes/cache/scratch/fettle-dragon/desk.sh` → `DISPLAY=:20` (1440×900). Launch from repo root: `./target/release/fettle-app --open <file>`. Real pointer (`xdotool`), kill only with `pkill -x fettle-app`. Fixtures (scratch, pruned after 24 h):
- dragon head: `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (500,037 tris → async path)
- partial→deep recovery: `/home/sheppe/.hermes/cache/scratch/fettle-p38-harness/ui_fix14_recovery_deep/ui_fix14_recovery_deep/f14_recovery.stl` (4,721 tris)
- zero-remaining residue: `/home/sheppe/.hermes/cache/scratch/fettle-p38-harness/ui_fix14_repair_dialog_states/ui_fix14_repair_dialog_states/f14_open_squares.stl` (4 tris)
- error-case fixtures exist beside it (`f14_err_small.stl`, `f14_err_large.stl`) — the harness triggers `Err` by deleting the target object before repair; reproduce that with the real app if you can (import, select, then make the command fail — e.g. the harness's own path), otherwise review the error dialog from harness evidence + code and say so explicitly.

Check and screenshot (`docs/phase3-fix8/shots/r2-*.png`):
1. **Check 73 — deep offer predicate.**
   - Dragon: open → select `dragon_head_1` → `Repair` → busy card (`Repairing…`) → report dialog ≈ 4.5 s. Expect `Repair report — "dragon_head_1"`, `Before: 500,037 tris, not watertight, …`, `After: 500,040 tris, watertight, volume 352,046.6 mm³`, 4 Found/Fixed pairs + thin-wall line, `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; buttons in dialog subtree: **only `Close`; zero deep nodes**; pixel footer scan. Measure the long Result line: wraps cleanly at word boundaries, no clipping/ellipsis (report label extents/height; if it wraps to 2 lines note it and whether it reads well — recommend/flag).
   - Recovery fixture: `Repair` → dialog `Partially repaired — 3 found, 2 fixed, 1 remaining (open holes). Mesh is NOT watertight.` (or whatever the live dialog shows — exact text) with `Try deep repair (slower)` **present + enabled**, left of `Close`. Pixel + a11y geometry. Click deep → busy card above the modal (`Deep repairing… {r}/5 rounds · {t} s`, `Cancel operation`), offer disabled/inert during busy, `Close` closes only the dialog (card stays); deep completes → dialog replaced with `Repaired — … watertight`, offer gone. Also check cancel-mid-deep restores the previous report with the offer re-enabled (D-DR-1/2 intact).
   - Open squares: `Repair` → state 3 copy (residue named, never `0 remaining` beside NOT watertight; expected items include `Found 1 flipped face (blocking) …` and `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.`), offer present+enabled. Screenshot + a11y.
2. **Check 74 — honest zero-remaining copy.** No report in these flows shows `0 remaining (issues)`; residue names read sensibly; closing clause (`Mesh is NOT watertight.` / `… not cleanly printable.`) per your §3.
3. **Check 75 — repair error dialog (D-F8-2).** Verify title `Repair report — "{name}"`, no `Before:`/`After:` lines rendered, one item = capitalised plain sentence, `Result: Could not repair — {sentence}`, `Try deep repair (slower)` + `Close` enabled; from the error dialog deep runs and re-renders honestly; `Close` leaves the red status. If real-pointer is impossible, inspect the harness case JSON (`f14_error_sync_*`, `f14_error_async_*`) and the renderer code; mark the evidence level.
4. **Check 76 — busy rules across states** (offer disabled while busy, `Close` ≠ cancel, card above modal, cancel restores report + re-enables offer). Include at least the dragon busy card and the deep-from-partial flow.
5. **Update `docs/phase3/ux.md` §16** with checks 73–76 (numbers next free per your UX_DELTA §7; keep existing text, no renumbering, ≤ ~40 added lines) and **`docs/phase3-fix8/UX_R2_REVIEW.md`** with a verdict table: each UX-8-1/2/3 → CLOSED/OPEN + evidence; checks 73–76 PASS/FAIL; measurements (dialog extents, line widths/heights, button rects); screenshots list; open P0/P1/P2 count. Commit `docs(phase3-fix8): UX R2 review — fix verified` (+ `docs/phase3/ux.md`). Do not edit code/tests.

## Verdict rules
- PASS = UX-8-1/2/3 all CLOSED and checks 73–76 PASS, 0 open P0/P1; P2 notes allowed (list them with a recommendation for the writer/next round).
- Any P0/P1 → verdict FAIL with the ID, repro and exact screen evidence (coordinator opens a fix round). Do not fix code yourself.
- Write the review file early (skeleton with the verdict table), patch rows as each check completes; if the run is interrupted the file reflects what was verified.

## Tool discipline
The vision endpoint may still be flaky: rely on a11y tree (AccessKit/AT-SPI as in R1), pixel scans and `import` screenshots; never claim something you did not observe — mark evidence level (pointer / harness / code). No `pkill -f`; no `rm -rf` in shell commands; use `pkill -x fettle-app`.
`git log` will show other commits (docs) — just add yours with explicit paths; no push.

## Report format
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <verdict PASS/FAIL, checks 73-76, UX-8-1/2/3 status, open P0/P1/P2>
FILES: <commits, screenshots>
EVIDENCE: <per check: what you clicked, what the a11y tree/dialog said, geometry numbers>
FINDINGS: <ID, severity, symptom, repro>
QUESTIONS: <numbered + default>
NEXT: <anything left for writer/close-out>
```
