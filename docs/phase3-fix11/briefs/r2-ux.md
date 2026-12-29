# R2 brief — @ux-designer — real-pointer verification of checks 87–90 at `2e6eb44`

Repo `/home/sheppe/projects/fettle`, branch `main`. **Code pin: `2e6eb44`** (`8eb13f7` + `2e6eb44`, DR11-T2); HEAD when dispatched `5f816a4` (tester commits `a0a2185` baseline / `5f816a4` after — code at `2e6eb44` is unchanged since the pin: `git diff 2e6eb44 HEAD -- crates` empty). Read first: `docs/phase3-fix11/UX_DELTA.md` (your contract, checks 87–90), `docs/phase3-fix11/UX_R1_REVIEW.md` (your baseline table — re-measure the same cells), `VERIFICATION.md` §5 (tester PASS at pin; their bin `fettle-app` sha `6f87b3fe…`), `git log --oneline 40e4a01..HEAD`. Deliverables: **`docs/phase3-fix11/UX_R2_REVIEW.md`**, 2nd-round `shots/r2-*.png`, `docs/phase3-fix11/UX_DELTA.md` §"R2 status", and **`docs/phase3/ux.md` §16 checks 87–90 status** (PASS/FAIL at `2e6eb44` + one-line evidence each; plus any wording fix if implementation revealed a gap). Do NOT edit code/tests/PLAN/TEAM_LOG/RULINGS/VERIFICATION.

## What changed at the pin (verify, don't trust)
- Every dialog: header → `ScrollArea` body → **fixed footer outside the scroll** (`dialog_footer_start` + `dialog_row`); footer at the modal bottom, right-aligned. Inline error lines / warning banners are body content above the footer (Cut, Cut Custom, Lithophane, Export moved). Export `Save to` min-height workaround removed.
- Height: modal outer cap `V − 24` (576 @960×600, 776 @1280×800), chrome 148, body max 428/628; content-sized under the cap; body scrolls beyond; frame margin 16/15 so outer padding 16.
- `dialog_layout_key` now includes viewport w+h + content drivers; per-kind scroll id_salt.

## R2 verification on `:20` with real pointer (same method as R1: pinned/after binary `6f87b3fe…` or release built at the pin — record sha256; window 1280×800 and 960×600; `desk.sh` helper)
1. **Check 87** — repeat the R1 table cells at both sizes: every dialog (Import STL — units, Export fresh, Export warning 3-button row, Cut axis, Cut Custom, Hollow, Simplify, Emboss, Lithophane, About, Preferences, Save changes, plus Keyboard shortcuts + Repair report as references; Export empty-scope and long repair list are harness-only — cite harness): primary button painted fill **32/32** (pixel), every action button rect fully inside modal + window, bottom gap ≥ 12 px (measured vs painted modal edge), rightmost right edge = modal.right − 16 (±1 stroke). Include fresh-open + error-state variants (Cut Custom error, Lithophane long error, Emboss long-font error, Export warning + error).
2. **Check 88** — tall body at 960×600 (e.g. Emboss long-font error and/or Export warning+error): modal height = 576 (V−24); scrollbar visible; wheel scrolls body while **modal rect and footer button rects stay identical** (measure before/after); error/banner text fully readable in the body above the footer (not clipped, not below the footer); Cancel clickable after scrolling.
3. **Check 89** — error line / warning banner never pushes the footer out at 960×600 and 1280×800: buttons still inside with ≥12 px gap; error text above the footer separator, fully visible (or scrollable) — no error line drawn below the button row anymore.
4. **Check 90** — first painted frame of a menu-opened dialog already final (Export fresh — with the `Save to` workaround removed — Emboss, Save changes); after an error appears (Emboss Apply with empty text or long path; Export bad path) the next painted frame satisfies 87; resize 1280×800 → 960×600 → 1280×800 with a dialog open — footer inside on the next painted frame, no stale height/clip; 5 consecutive settled frames show 0 px height variance (stop-motion window captures or a11y polling as you did in R1).
5. **Regression eyes-on**: Export dialog still shows `Save to` (fix10) and its layout is sane with the footer; keyboard Enter/Esc still act (Export fresh Enter exports? at least Enter on Emboss/applies or as before); no dialog looks visually different beyond footer/scroll/height (copy, field order, widths 480/520/560 unchanged).
6. **Screenshots**: `r2-*.png` covering each dialog at 1280×800 and 960×600 (at least: Import, Export fresh, Export warning, Export warning+error, Cut Custom+error, Emboss long error, Lithophane long error, Preferences, Repair report, Keyboard shortcuts, resize before/after, scroll before/after, Export warning 3-button row crop proving full 32 px). Update the check status in `docs/phase3/ux.md` §16. If any check fails or you find a visual defect: finding ID `UX-11-N`, severity, rects, shot — do not paper over.

## Rules
- Own paths only; commit explicit paths (`docs(phase3-fix11): UX R2 review — checks 87–90 …, UX_R2_REVIEW.md, r2 shots`), no push; `check_docs.py` 27/27; sibling commits may interleave — stack yours.
- Report:
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <verdict; checks 87/88/89/90 each PASS/FAIL; UX-11-1 status; new findings>
FILES: <commit, shots, docs touched>
EVIDENCE: <measured values: fills, gaps, modal heights, scroll/resize/first-frame observations>
FINDINGS: <UX-11-N severity; or none>
QUESTIONS: <numbered + default>
NEXT: <writer/coordinator needs>
```
