# R2 brief — @ux-designer — real-pointer verification of checks 77–82 at `3284083`

Repo `/home/sheppe/projects/fettle`, branch `main`, **code pin `3284083`** (`fix(repair): honest inherited-intersection boolean policy and repair disclosure (DR9-T2)`); docs/tests above it are verification-only. Read first: `docs/phase3-fix9/RULINGS.md` (D-F9-6…17), `docs/phase3-fix9/VERIFICATION.md` (R1 PASS, tester's independent evidence), `docs/phase3-fix9/UX_DELTA.md` (your contract). Deleting nothing, no push.

## What shipped (tester-verified, your job is the UX layer)
- Boolean success on both owner flows works: dragon − Box → `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, … tris).` + separate string `Note: the result inherits self-intersections from "dragon_repaired".`; owlbear − Sphere → same pattern with 1,600,970 tris. App: success line in status bar + **amber non-modal note banner** (`⚠`, `Dismiss` button, `Dismiss notification` tooltip, Esc dismisses when no dialog, cleared on next status change), never appended to the result line (D-F9-6).
- Failure copy (D-F9-8/9): typed reasons `operand_not_closed`, `self_intersecting_result`, `kernel_rejected_geometry`, `boolean_failed`; sentences per `UX_DELTA.md` §2 (`"quad_sheet" is not a closed solid — repair it before subtracting.`, `{Op} could not finish: the result would self-intersect. Nothing was changed.`, `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`, `{Op} could not finish. Nothing was changed.`), shown in the status error pill + error banner; empty stays the honest success (`… → empty — nothing remains.`); cancel stays `Cancelled. Scene unchanged.`; `fettle combine` CLI shares the reasons/notes (D-F9-10).
- Repair Branch B (D-F9-14): >50k repairs append `Note: self-intersections were not checked for meshes above 50,000 triangles.` to the canonical Result sentence; report dialog opens whenever the check was skipped (even 0 found / 0 warnings); JSON `notes[] code:"self_intersections_unchecked"`; ≤50k unchanged.
- Tests/evidence: `tools/verify/results/phase3-fix9/after/` (gate.json, cli_probes, harness, corpus_boolean, ui/), `docs/phase3-fix9/shots/` (your R1 r1-*.png), scratch fixtures/probes still at `/home/sheppe/.hermes/cache/scratch/fettle-bool/` (pruned after ~24 h idle; `desk.sh` there → `:20`; sources for re-copy in PLAN.md).
- Known deferred (not blockers, do not file): **DR9-F1** repair flips a nested cavity shell (volume 4,110.054 → 4,646.048) — parity-aware orientation goes to the next phase; **DR9-F2** repair adds 270 pairs on the owlbear; Branch A (large-mesh self-intersection check) queued.

## R2 tasks (real pointer on `:20`)
1. Re-run the two owner flows end-to-end with the real pointer and capture the **after** state: dragon + Box subtract and owlbear + Sphere r4 at (−52.7,−13.8,12) subtract (use the same scene steps as your R1 captures). Verify vs contract: success line exact, amber note banner text exact (`Note: the result inherits self-intersections from "{name}".`), ⚠ icon, `Dismiss` + tooltip, Esc when no dialog, banner clears on next status change, no truncation/clipping at 1440×900, colour/contrast (amber) readable, status bar keeps the success line. Save `shots/r2-dragon-*.png`, `shots/r2-owl-*.png`.
2. Verify the failure states you can reach with the pointer or the widget harness (`ui_fix15_*` + `tools/verify/results/phase3-fix9/after/ui/`): operand-not-closed sentence in pill + banner (named operand), result-would-self-intersect / kernel / fallback rows as far as reachable (mark evidence level: pointer / harness / tester evidence / code), empty result is the success line (not error-styled), Boolean cancel state unchanged. Confirm the old generic sentence appears nowhere in the app for Boolean causes.
3. Reset-flow honesty: after a failed boolean, confirm the scene is unchanged (objects + tris) and the error banner dismisses cleanly.
4. Repair Branch B: dragon_head_1.stl (or `dragon_repaired`) Repair → report dialog opens with the Result sentence ending in the exact Note; the dialog copy/readability at 1440×900; a small ≤50k mesh stays without the note and without an unnecessary dialog. Capture `shots/r2-repair-*.png`.
5. Update `docs/phase3/ux.md` §16 checks **77–82** with R2 PASS/FAIL status lines (pin `3284083`, evidence pointers) and fix any copy discrepancy you find (if a string in the app differs from UX_DELTA, file **UX-9-4…** with exact expected/actual and severity; P1/P2 findings go back to the coordinator for a fix round instead of PASS).
6. Deliverables: `docs/phase3-fix9/UX_R2_REVIEW.md` (verdict PASS/FAIL, per-check table 77–82, findings UX-9-1/2/3 closure status, evidence levels, shots list), new `shots/r2-*.png`, §16 status update. Commit explicit paths, `docs(phase3-fix9): UX R2 review …`, no push.

## Rules
- Real-pointer evidence where feasible; say honestly what is harness/CLI/code-read instead. No claims without observation; no vision calls needed (a11y + pixels + OCR worked in R1).
- Owned paths: `docs/phase3/ux.md`, `docs/phase3-fix9/UX_R2_REVIEW.md`, `docs/phase3-fix9/shots/**`. Do not modify code/tests/VERIFICATION/PLAN/RULINGS/TEAM_LOG.
- `desk.sh` → `DISPLAY=:20`; app `./target/release/fettle-app --open <file>`; kill only `pkill -x fettle-app`.
- Report:
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <verdict at 3284083; checks 77–82 status; UX-9-1/2/3 closure>
FILES: <commit, shots, docs>
EVIDENCE: <pointer observations, a11y/pixels, extents>
FINDINGS: <UX-9-4…, severity, expected vs actual, repro>
QUESTIONS: <numbered + default>
NEXT: <what R3/writer/coordinator should do>
```
