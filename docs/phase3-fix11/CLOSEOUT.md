# Phase 3.8-fix 4 (phase3-fix11) — close-out: dialogs never clip their action buttons

**Owner report (2026-12-28, screenshot `gate-garden-shell.png`, `Import STL — units`):** "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons." **Code pin:** `2e6eb44` on top of `8eb13f7` (`fix(app): pin dialog action footers outside scrolling body (DR11-T2)` / `fix(app): align dialog height budget with UX contract and drop Save-to workaround (DR11-T2)`). **Baseline:** `40e4a01`. **Review HEAD:** `f0fdaa5` (docs/tests only above the pin). **Status:** PASS — 0 open P0/P1/P2.

## What was wrong (baseline `40e4a01`)

- Every dialog except **Keyboard shortcuts** and **Repair report** drew its action button row **inside the dialog's vertical scroll area**, whose viewport was 4–9 px shorter than the content — so the painted buttons were cut at the bottom in **10 of 12 dialogs** at both 1280×800 and 960×600 (primary fill 28/32 = 4 px; Simplify 26/32 = 6 px; Export warning 3-button row clipped 4 px; Export empty-scope footer **9 px below the modal border** when the scene was cleared while open; Emboss long-font error at 960×600 scrolled the action row **23 px below the modal, unpainted**).
- **Error lines in Cut, Cut Custom, Image to Lithophane and Export** were drawn *below* the button row and clipped 4 px. Keyboard shortcuts and Repair report (footers already outside the scroll) passed at 32/32.
- Sizing: body cap was `min(520 px, 70% of window height)`; the layout key missed viewport width and content-height drivers, leaving stale dialog heights; a `Save to` min-height workaround existed for a first-frame Export clip.
- Baseline proof: harness `ui_fix17_*` **0/5 cases, 19/67 checks**; gate negative self-test **GATE FAIL 80/85 cases, 610/658 checks** (only the five fix17 cases fail); real-pointer `:20` **26/30 dialog-size captures clipped**.

## What changed for users

- **Buttons are always fully visible inside the dialog.** Every dialog now renders its action row(s) in a **fixed footer outside the scroll area** (Import STL — units, Export normal/warning/empty-scope, Cut axis/Custom, Hollow, Simplify, Emboss, Image to Lithophane, About Fettle, Preferences, Keyboard shortcuts, Repair report, Save changes?), right-aligned as before, with the primary button painted at the full 32 px row on every frame.
- **Dialogs grow to fit their content; only the body scrolls.** Modal height = content height capped at the window height − 24 px (576 px at the 960×600 minimum window, 776 px at 1280×800, 876 px at 1440×900), margins 12 px; body max 428 / 628 / 728 px, only the body scrolls beyond that while header and footer stay fixed. When the body fits there is no scrollbar and the dialog shrink-wraps to its exact content height.
- **Errors and warnings sit above the buttons.** Inline error lines and warning banners are body content above the footer separator — never below the button row, never clipped by the modal bottom. The Export watertight warning 3-button row (`Repair first` / `Export anyway` / `Cancel`) is one fixed footer row; Export empty-scope keeps the disabled `Export` + `Cancel` in the same footer.
- **No first-frame or stale geometry.** Geometry is final on the first painted frame; it re-measures on content changes (error appears/clears, warning banner, presets/tabs, Export state) and when the window is resized with a dialog open, settling on the next painted frame with no frame-to-frame height oscillation (0 px variance over 5 frames). The old Export `Save to` min-height workaround is removed.
- **Nothing else changed:** copy, field order/types, validation wording, button labels/order/styling, dialog widths (480/520/560), scrim/centring, keyboard (Enter submits primary, Esc = Cancel, autofocus), Export `Save to` row, Repair report deep offer, CLI and engine.

## Scope / what did NOT change

- **Dialog chrome/layout only** (D-F11-4): `crates/app/src/lib.rs` + new widget tests; `fettle` CLI binary sha256 unchanged (`4dcdd7e0…`); no copy, validation, width, keyboard, CLI/engine or non-dialog UI changes; no file special-casing.
- **Right-sized verification (D-F11-6, owner):** for this layout-only diff the fix7/fix8/fix9/fix10 feature regression gates were **not** re-run (their scripts only got the expected harness count 80 → 85); executed: fix11 gate (harness incl. all dialog-driving UI cases + hygiene checks), negative self-test at `40e4a01`, real-pointer `:20` baseline/after captures.

## Verification summary (baseline `40e4a01` → after `2e6eb44`)

| Item | Baseline `40e4a01` | After `2e6eb44` |
|---|---|---|
| Harness `ui_fix17_*` | 0/5 cases, 19/67 checks | **67/67** (5/5 cases) |
| Gate | negative self-test GATE FAIL 80/85 cases, 610/658 checks (only five fix17 cases fail) | **GATE PASS** — harness **85/85 cases, 658/658 checks, 0 skipped/timeouts** |
| Hygiene (`checks` step) | — | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **100/100**, docs **27/27**, `cargo test --workspace` **312 passed / 0 failed / 0 ignored** (61 binaries) |
| Real pointer `:20` | **26/30** dialog-size captures clipped (10/12 dialogs) | **30/30 PASS** full 32 px fill (baseline 26/30 clipped), scroll + resize proofs |
| UX R2 real-pointer | UX-11-1 P1 open | **checks 87–90 PASS** (48 pointer scans; 36 `r2-*.png`), UX-11-1 **CLOSED**, 0 open P0/P1/P2 |

- Measured acceptance at `2e6eb44`: footer bottom gap 16 px and rightmost right edge 17 px from the painted modal border (16 px frame margin + 1 px stroke; UX pixel scans 15 px / 16 px, both within the ≥ 12 px / = 16 px contract); modal widths unchanged 482/522/562; tall Emboss error at 960×600 = 562×576 = V−24 with body scrollbar 428 px, footer `Apply`/`Cancel` rects identical across wheel scroll while body content moves and `Cancel` still clicks; first painted frame final; resize 1280↔960 re-centres and keeps buttons 32 px; Export fresh 334 px, Save changes 164 px (exact content heights).
- Regression eyes-on: Export `Save to` row intact, Enter exports with resolved destination, Esc cancels (`Cancelled. Scene unchanged.`); Import STL — units 482×252 both sizes; dialog-driving UI cases (`ui_fix8_t8_dialogs`, `ui_fix13_cancel_repair`, `ui_fix14_*`, `ui_fix15_*`, `ui_fix16_*`) pass in the 85-case harness.

## Findings closed

- **F11-1 (P1, tester):** action buttons clipped at the bottom in most dialogs at 1280×800 and 960×600; Export empty-scope 9 px below the modal (stale height); Emboss long-font error at 960×600 scrolled the action row 23 px out of the modal; error lines below buttons clipped 4 px → **CLOSED** at `2e6eb44` (harness 67/67, gate PASS, real-pointer 30/30, scroll/resize proofs).
- **UX-11-1 (P1, UX):** the same family reproduced with the real pointer at baseline (10/12 dialogs, 4–6 px cuts, error lines below the row) → **CLOSED** at `2e6eb44` (checks 87–90 PASS, 48 scans 32/32 fill, 15 px gap, errors above footer, no new findings).
- **T-13 (P3, tester tooling):** first after-gate run failed `ui_fix13_cancel_repair` (`deep_button_clicked=false`, harness 84/85) because the tester-side `f10_frame()` helper capped modal height at 720 px while a tall Repair report now legitimately reaches 776 px (V−24); helper bound widened 720 → 900 (`tools/verify/ui_harness/src/fix10.rs`), case passed 23/23, run 1 kept as evidence (`after/gate_run1_ui_fix13_helper.json`). No app change.
- **Measurement correction (recorded, verdict unchanged):** UX R2 re-measured R1's painted-fill count — Export warning row was **4 px clipped, not 9 px**, and the warning+error state's buttons were full 32/32 (only the error line was clipped 4 px). The UX-11-1 verdict and F11-1 evidence are unchanged; R1 docs carry the annotation.

## Rulings D-F11-1…6 (in `PLAN.md`; this phase has no separate RULINGS.md)

- **D-F11-1:** action buttons are never hidden or clipped — every dialog's action row(s) pinned in a non-scrolling footer, fully visible inside the modal on every frame, at every supported window size (960×600 min, 1280×800 default, 1440×900), regardless of body content.
- **D-F11-2:** only the body scrolls; the modal fits the viewport — header and footer fixed, modal = content height capped at `V − 24`, body gets a vertical scrollbar when content exceeds the budget; footer stays at the bottom, buttons right-aligned via `dialog_row`.
- **D-F11-3:** no stale or first-frame clipping — first rendered frame is already final and geometry re-measures on viewport size or in-dialog content changes; layout key / sizing pass covers what changes content height.
- **D-F11-4:** scope is dialog chrome/layout only — no copy, field/behaviour/validation, dialog width, CLI/engine or non-dialog UI changes; body order stays, error lines in the body above the footer.
- **D-F11-5:** baseline before fix — concrete clipped-button case at `40e4a01` with rects, new harness checks fail at baseline (negative self-test), after-fix verified on `:20` + harness.
- **D-F11-6 (owner, 2026-12-28):** right-sized verification for a dialog-layout change — verify dialog geometry (fix11 harness cases, real-pointer captures at 1280×800 / 960×600, resize, error/warning states), affected dialog-driving UI tests and cheap hygiene checks; do **not** re-run unrelated feature regression gates unless the diff leaves dialog chrome.

## Files touched

- **Code (`8eb13f7` + `2e6eb44`, 2 files each):** `crates/app/src/lib.rs` (three-zone `show_dialog`: header → `ScrollArea` body → fixed footer via `dialog_footer_start`/`dialog_row`; error/warning lines moved into the body; `dialog_modal_max_height(V) = V − 24`, `dialog_body_max_height` 428/628/728, `dialog_layout_key` covers viewport w+h and content drivers; Export `Save to` min-height workaround removed; `Margin::symmetric(16,15)`); new `crates/app/tests/ui_fix17_dialog_footers.rs` (10 widget tests).
- **Verification tooling:** `tools/verify/phase3_fix11_gate.py` (85-case expectation, 658 checks; D-F11-6 scope), `tools/verify/ui_harness/src/{fix17.rs,fix10.rs,scenarios.rs,lib.rs}` (5 `ui_fix17_*` cases, 67 checks; `f10_frame` 720 → 900), `phase3_fix8/9/10_gate.py` expected count 80 → 85 only; evidence `tools/verify/results/phase3-fix11/{baseline,after}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (Dialogs section — replaced the stale `min(520 px, 70% of window height)` body cap with the fixed-footer/body-scroll/V−24 behaviour and error-above-footer rule), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Fixed entry, this `CLOSEOUT.md`; `docs/phase3/ux.md` §3 + §16 checks **87–90**; [`UX_DELTA.md`](UX_DELTA.md), [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md), [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix11/shots/{r1,r2}-*.png`.

## Where things live / evidence

- Contract: [`UX_DELTA.md`](UX_DELTA.md) §0–§6; normative checks `docs/phase3/ux.md` §3 + §16 **87–90**; baseline [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) (UX-11-1 + clipped-case table); after [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md) (PASS at `2e6eb44`).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) §2 baseline (harness 0/5, 19/67; negative self-test 80/85; real-pointer 26/30 clipped), §5 after (gate PASS 85/85, 658/658; checks 312 tests; real-pointer 30/30), §7 findings, §8 evidence index.
- Plan/log: [`PLAN.md`](PLAN.md) (scope, D-F11-1…6, DoD), [`TEAM_LOG.md`](TEAM_LOG.md).
- Evidence: `tools/verify/results/phase3-fix11/{baseline,after}/`, screenshots `docs/phase3-fix11/shots/{r1,r2}-*.png`, gate `tools/verify/phase3_fix11_gate.py`, harness cases `tools/verify/ui_harness/src/fix17.rs`.

## Follow-ups

- **None new.** Previously queued items remain queued and untouched by this phase: Branch A indexed self-intersection check on >50,000-triangle meshes, repair cavity flip (DR9-F1), repair-added intersecting pairs (DR9-F2).
- Observations (non-blocking): Export empty-scope is not pointer-reachable on a clean scene (`File ▸ Export…` disabled) — covered by harness state test; resize capture frame 0 (before the app repaints) can show the old frame clipped to the new window — the next painted frame is final, as documented; measured footer gaps include the 1 px stroke (16/17 px from the painted border).

## Status

**PASS** — phase3-fix11 verified and UX-reviewed at code pin `2e6eb44`, **0 open P0/P1/P2**; the owner report is resolved (every dialog keeps its action buttons fully visible in a fixed footer, only the body scrolls, dialogs grow to fit their content up to the window height − 24 px). Coordinator final gate and `docs/phase3-fix11/STATUS.md` remain.
