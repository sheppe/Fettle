# Phase 3.8-fix 4 (phase3-fix11) — UX R2 review: real-pointer verification of checks 87–90 at `2e6eb44`

**Reviewer:** @ux-designer · **Ticket:** DR11-T1 · **Code pin:** `2e6eb44` (`fix(app): align dialog height budget with UX contract and drop Save-to workaround (DR11-T2)`; first fix `8eb13f7`) · **Review HEAD:** `9ba321f` (`git diff 2e6eb44 HEAD -- crates` empty) · **Release:** `fettle-app` sha256 `6f87b3fed04387b71d0c5a470138106e27fdd852f156010e7ba76d12bb2eef7d`, `fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` (same pin as tester) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + [`RULINGS.md`](RULINGS.md) D-F11-1…6 · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Desktop:** `:20` 1440×900; Fettle 1280×800 and 960×600; window-only captures, AccessKit→AT-SPI, OCR/PIL; no vision call.

## Verdict

**PASS at `2e6eb44`.** Checks **87, 88, 89 and 90 all PASS** with the real pointer on `:20`; **UX-11-1 is CLOSED**; **no new findings** (`UX-11-2…`: none). **Open P0/P1/P2: 0.** The footer is now outside the scroll in every dialog, the modal fits the viewport (V−24), tall bodies scroll with fixed footer, error/banner lines sit above the footer, and the first frame / next frame after error or resize already has final geometry. Tester evidence corroborates independently: gate PASS (85/85 cases, 658/658 checks, 312 tests, `ui_fix17_*` 67/67, docs 27/27), real-pointer after capture 30/30 (`VERIFICATION.md` §5).

| Item | R2 verdict | Evidence (level) |
|---|---|---|
| **87** Every dialog's action buttons fully inside the modal at 1280×800 & 960×600 | **PASS** | Real pointer: 48 scans (11 fresh dialogs + 9 error states × 2 sizes + Import × 2 + Export warning/error × 2 + Repair report × 2) — **every primary button paints 32/32 px**, bottom gap **15 px** (≥12), rightmost right edge **modal.right − 16**, left ≥ 16, widths unchanged (482/522/562), modal inside window. Export warning 3-button row fully inside (fill 32/32) at both sizes. Keyboard shortcuts + Repair report references stay passing. Export empty-scope: harness-only (not pointer-reachable), tester 67/67. |
| **88** Tall body scrolls; footer fixed; modal = V−24 | **PASS** | Real pointer 960×600 Emboss with 1200-char bad-font path: modal **562×576 at (199,12)** = V−24, scrollbar node `(736,78,8,428)` = body max 428 px; 10 wheel notches moved body (`Text` entry y 78→25; error label y 150→97) while modal rect and footer `Apply` (656,540,88,32) / `Cancel` identical; error text (527×221) fully visible above footer; `Cancel` clicked after scroll closed dialog. |
| **89** Error line / warning banner never pushes the footer out | **PASS** | Real pointer error states at both sizes: Cut (h 349), Cut Custom (h 493), Hollow (257), Simplify (334), Emboss empty-text (421), Emboss long-font (460; 576 cap with 1200-char path), Lithophane max (435) / long-image (461), Export missing-extension (353), Export warning (356), Export warning + error (375): footer fill 32/32, bottom gap 15 ≥ 12 at every one; every error/banner label is in the body **above** the footer separator (e.g. 960 Cut Custom error y 452–465 vs buttons y 499–531; Export warning error: warning y 371, error y 393, buttons y 430; Lithophane long error y 410–449, buttons y 483–515; Emboss long error y 208–260, buttons y 482–514); no error line below the button row, none clipped. |
| **90** First frame, content changes, resize — no jump/clip | **PASS** | Real pointer: first painted frame for menu-opened Export fresh, Emboss, Save changes = frame 1 with final modal and footer (fill 32, gap 15; frame 0 is pre-paint, no modal); after error appears (Emboss Apply empty text → h 421; Export bad filename → h 353) the very first captured frame is already final (fill 32, gap 15); resize 1280→960→1280 with Emboss open: the capture taken before the app repainted still showed the old frame clipped to the new window, the **next painted frame** (frame 1, ~50 ms later) is final (960 modal 562×402 at 199,99; back 1280 at 359,199) with fill 32 / gap 15, all later frames pass; 5 settled frames = heights 334/334/334/334/334 (0 px variance); `Save to` workaround removed and Export first frame still correct. |
| **UX-11-1** action buttons clipped (P1) | **CLOSED** | Baseline 10/12 dialogs clipped 4–6 px + error below row; fixed build 48/48 scans 32/32 fill, 15 px gap, errors above footer; F11-1 closed per tester §5/§7. |
| New **UX-11-2…** | **none** | No copy, order, width, focus/keyboard or visual regression observed beyond the intended footer/scroll/height change. |

**R2 measurement correction (baseline numbers):** R1's "painted fill" count used a 50 % row-coverage threshold and undercounted rows crossed by the wide `Export anyway` label. Re-measured as vertical accent extent on the same R1 screenshots: Export warning was **28/32 (4 px clipped)**, not 23/32 (9 px), and the warning + error state's buttons were full 32/32 (the error line below them was clipped 4 px). R1 docs/review carry this correction; the UX-11-1 verdict is unchanged. R2 uses the vertical-extent metric (32/32 = full button height painted).

## Method & fixtures

- **Pointer run:** `target/release/fettle-app` (sha `6f87b3fe…`) launched from the repo root on `:20`; real `xdotool` hover+click/type/wheel; window resized 960×600 / 1280×800; AT-SPI tree + window-only `import -window` screenshots + PIL pixel probes. Modal rect = border bbox; action button rects = a11y; painted fill = vertical accent extent inside the primary button rect; gaps = modal border minus button edges.
- **Fixtures (scratch, never committed):** synthetic Box 20³ scene; `open_scene.fettle` (12-tri non-watertight `cube10`) for Export warning + Repair report; `r2proj/scene.fettle` for the Enter/Esc export regression; `cube10.stl` via native `File ▸ Import…` picker for Import STL — units.
- **Evidence levels:** checks 87–90 are real-pointer + a11y + pixels except **Export empty-scope** and the **60-item Repair report** (not pointer-reachable on clean fixtures; covered by tester harness `ui_fix17_*` 67/67 and gate 658/658, cited from `VERIFICATION.md` §5.2/§5.3). Resize frame 0 caveat above is stated from the captures themselves.

## Check 87 — footer inside the modal, every dialog, both sizes (PASS)

All 48 scans opened via real pointer; `fill` = painted primary-button rows (32 = full), `gap` = modal.bottom − button.bottom, `right` = modal.right − rightmost button.right. **Every** scan: fill 32/32, bottom gap **15**, right gap **16**, left ≥ 16, modal fully inside the window.

| Dialog state | Width | Modal h @1280×800 / @960×600 | Primary fill | Bottom gap | Right gap |
|---|---|---|---|---|---|
| Import STL — units | 482 | 252 / 252 | 32/32 | 15 | 16 |
| Export fresh | 522 | 334 / 334 | 32/32 | 15 | 16 |
| Export warning (3-button row) | 522 | 356 / 356 | 32/32 (`Export anyway`) | 15 | 16 |
| Export warning + inline error | 522 | 375 / 375 | 32/32 | 15 | 16 |
| Cut (axis) | 522 | 330 / 330 | 32/32 | 15 | 16 |
| Cut Custom | 522 | 474 / 474 | 32/32 | 15 | 16 |
| Cut error (`plane does not cross`) | 522 | 349 / 349 | 32/32 | 15 | 16 |
| Cut Custom error (`Normal must be a non-zero vector.`) | 522 | 493 / 493 | 32/32 | 15 | 16 |
| Hollow | 482 | 238 / 238 | 32/32 | 15 | 16 |
| Hollow error (no cavity) | 482 | 257 / 257 | 32/32 | 15 | 16 |
| Simplify | 522 | 277 / 277 | 32/32 | 15 | 16 |
| Simplify error (target < 2) | 522 | 334 / 334 | 32/32 | 15 | 16 |
| Emboss | 562 | 402 / 402 | 32/32 | 15 | 16 |
| Emboss error (empty text) | 562 | 421 / 421 | 32/32 | 15 | 16 |
| Emboss long-font error | 562 | 460 / 460 (cap 576 with 1200-char path) | 32/32 | 15 | 16 |
| Image to Lithophane | 562 | 416 / 416 | 32/32 | 15 | 16 |
| Lithophane error (max ≤ min) | 562 | 435 / 435 | 32/32 | 15 | 16 |
| Lithophane long-image error | 562 | 461 / 461 | 32/32 | 15 | 16 |
| Export error (missing extension) | 522 | 353 / 353 | 32/32 | 15 | 16 |
| Preferences | 522 | 337 / 337 | 32/32 | 15 | 16 |
| About Fettle | 482 | 297 / 297 | 32/32 | 15 | 16 |
| Save changes? | 482 | 164 / 164 | 32/32 | 15 | 16 |
| Keyboard shortcuts (reference) | 522 | 550 / 550 | 32/32 | 15 | 16 |
| Repair report (reference, cube10) | 562 | 292 / 292 | 32/32 | 15 | 16 |

- **Export warning row** (both sizes): `Repair first` `Export anyway` `Cancel` — 1280 at y 530, modal (379,222,900,577); 960 at y 430, modal (219,122,740,477); `Export anyway` (105×32) painted 32/32; all three inside; crops `r2-1280-export-warning-footer-crop.png` / `r2-960-export-warning-footer-crop.png`.
- Widths unchanged from baseline (482 / 522 / 562 outer incl. stroke; dialog content widths 480/520/560); `Save to` row present in Export with footer inside; Keyboard shortcuts and Repair report references pass as in R1.

## Check 88 — tall body scrolls, footer fixed (PASS)

Emboss at 960×600 with Text `Fettle` + a 1200-char bad font path → inline error (`Cannot read font "…": no such file…`):

- Modal **(199,12)–(760,587) = 562×576** = `V − 24` (600−24); top/bottom margins 12 px; width 562 unchanged.
- Scrollbar in body: a11y node `scroll bar (736,78,8,428)` — body viewport height **428 px** = body max at 960×600; footer `Apply` (656,540,88,32) and `Cancel` (560,540,88,32) fully inside with bottom gap 15.
- Before/after 10 wheel notches over the dialog body (`r2-960-emboss-tall-before.png` → `-after.png`): modal rect identical; footer button rects **identical** (Apply (656,540,88,32), Cancel unchanged); body content moved — `Text` entry y 78→25, error label (527×221) y 150→97; error text remained inside the body viewport and fully readable above the footer.
- `Cancel` clicked after scrolling closed the dialog (`r2-960-emboss-tall-cancelled.png`); no state corruption.
- When the body fits (all table rows above except the tall case) no scrollbar node is present and modal height = exact content height (e.g. Export 334, Hollow 238, Save changes 164).
- Tester harness additionally covers the 60-item Repair report scroll (modal 562×576 at 960, 562×776 at 1280, `Close` fixed) and wheel movement (`VERIFICATION.md` §5.2).

## Check 89 — errors/banners never push the footer out (PASS)

All inline-error and warning states in the table remain inside the modal with footer fill 32/32 and bottom gap 15 at both sizes. Error/banner labels are body content above the footer (never below the button row, never clipped):

- Cut Custom 960: `Normal must be a non-zero vector.` at (236,452,176,13); footer buttons y 499–531 — error above footer.
- Export warning + error 960: warning label y 371, error `Choose a file name ending in .stl, .obj, .ply, or .3mf.` y 393; buttons y 430–462.
- Lithophane long-image error 960: label (216,410,513,39) — 3 lines; buttons y 483–515.
- Emboss long-font error 960 (matrix fixture): label (216,208,523,52); buttons y 482–514.
- Export warning 960: warning label `Warning: the model is not watertight — slicers may fail or produce bad prints.` y 380; 3-button row y 430.
- Cut axis error 960, Hollow no-cavity error 960, Simplify target error 960, Emboss empty-text error 960, Lithophane max≤min error 960, Export missing-extension error 960: same pattern (all body-above-footer, fill 32/32, gap 15).

## Check 90 — first frame, content changes, resize, stability (PASS)

- **First painted frame** (rapid window captures, ~50 ms cadence after menu click): Export fresh → frame 0 no modal, **frame 1** modal (379,233,900,566) 334 high, Export fill 32/32, bottom gap 15 and all later frames same; Emboss → frame 1 modal (359,199,920,600) 402, fill 32, gap 15; Save changes → frame 1 modal (399,318,880,481) 164, fill 32, gap 15. `Save to` workaround is removed in `2e6eb44` and Export first frame is still correct; `Save to` row present (label (396,342,43,16), value `/home/sheppe/.hermes/cache/scratch/fettle-fix11/ux/r2proj` (447,342,363,16)).
- **After an error appears:** Emboss Apply (empty text): the first captured frame after the click already shows the final modal (359,190,920,610) 421 high, Apply fill 32/32, gap 15; Export bad filename: first frame modal (379,224,900,576) 353 high, fill 32/32, gap 15. No intermediate clipped/half-sized frame.
- **Resize 1280×800 → 960×600 → 1280×800** with Emboss open: the capture taken before the app repainted still shows the pre-resize frame clipped to the new window; the **next painted frame** (~50 ms later) is final — at 960 modal `(199,99,760,500)` 562×402 with Apply (656,453,88,32) fill 32, gap 15; back at 1280 modal `(359,199,920,600)` with Apply (816,553,88,32) fill 32, gap 15; all following frames pass in both directions. No stale height persisted (`r2-resize-emboss-{1280-before,960-after,1280-after}.png`).
- **Stability:** 5 consecutive settled frames of Export fresh → modal heights `334,334,334,334,334` (0 px variance).
- **Tester harness:** `ui_fix17_dialog_first_frame_geometry` 5/5 and `…resize_relayout` 7/7 (6 settled frames all ok) pass in the 85-case gate (`VERIFICATION.md` §5.2).

## Regression eyes-on (D-F11-4)

- **Export `Save to` (fix10) intact:** row present with full absolute folder path; footer inside; `File ▸ Export…` → **Enter** exported `r2proj/model.stl` and status showed `Exported "Box 1" → /home/sheppe/.hermes/cache/scratch/fettle-fix11/ux/r2proj/model.stl (12 tris).` (a11y (22,778,595,16)); reopening and **Esc** closed the dialog → status `Cancelled. Scene unchanged.` (`r2-export-after-enter.png`, `r2-export-after-esc.png`).
- **Import STL — units:** native picker → dialog 482×252 at both sizes, `Import`/`Cancel` fill 32/32, gap 15, right gap 16 (`r2-1280-import.png`, `r2-960-import.png`).
- **Copy/field order/widths:** dialog outer widths unchanged from R1 (482/522/562); fixed dialogs' labels/buttons match the R1 baseline sets (spot check of all fresh dialogs; the only text difference is About Fettle's version line `Version 0.2.0 (commit a0a2185)` vs baseline's `commit unknown` — expected build metadata). No copy/validation/field-order change; tester 85-case harness incl. dialog-driving UI tests and workspace 312 tests pass.
- **Keyboard:** Enter submits Export, Esc cancels (`Cancelled. Scene unchanged.`); tester dialog keyboard checks pass in the 85-case suite.

## Findings

- **UX-11-1 (P1, `40e4a01`): CLOSED** — fixed at `2e6eb44`; verified checks 87–90 pointer + tester gate.
- **New findings:** none (`UX-11-2…` none). No P0/P1/P2 open.

## Captures (`docs/phase3-fix11/shots/`)

| Files | State |
|---|---|
| `r2-1280-import.png`, `r2-960-import.png`, `r2-960-import-footer-crop.png` | Import STL — units at both sizes, footer 32/32, gap 15 |
| `r2-1280-export-fresh.png`, `r2-960-export-fresh.png`, `r2-1280-export-save-to.png` | Export fresh (with `Save to` row) at both sizes |
| `r2-1280-export-warning.png`, `r2-960-export-warning.png`, `r2-1280-export-warning-footer-crop.png`, `r2-960-export-warning-footer-crop.png` | Export warning 3-button row, all three inside, `Export anyway` painted 32 px |
| `r2-1280-export-warning-error.png`, `r2-960-export-warning-error.png` | Export warning + inline error; warning/error in body above footer |
| `r2-1280-cut-custom-error.png`, `r2-960-cut-custom-error.png` | Cut Custom error; error above footer (was below/clipped) |
| `r2-1280-emboss-longerr.png`, `r2-960-emboss-longerr.png` | Emboss long-font error; footer inside |
| `r2-1280-litho-longerr.png`, `r2-960-litho-longerr.png` | Lithophane 3-line long-image error above footer |
| `r2-1280-prefs.png`, `r2-960-prefs.png` | Preferences both sizes |
| `r2-1280-repair-report.png`, `r2-960-repair-report.png` | Repair report reference (footer fixed) |
| `r2-1280-shortcuts.png`, `r2-960-shortcuts.png` | Keyboard shortcuts reference (tall body scrolls, footer fixed) |
| `r2-960-emboss-tall-before.png`, `r2-960-emboss-tall-after.png`, `r2-960-emboss-tall-cancelled.png`, `r2-960-emboss-tall-footer-crop.png` | Tall 1200-char-path error at 960×600: modal 562×576, body scrolled, footer identical, Cancel closes |
| `r2-resize-emboss-1280-before.png`, `r2-resize-emboss-960-after.png`, `r2-resize-emboss-1280-after.png` | Resize 1280→960→1280 with dialog open; footer inside on next frame |
| `r2-firstframe-export.png`, `r2-firstframe-emboss.png`, `r2-firstframe-emboss-error.png` | First painted frame (final geometry; error frame final) |
| `r2-export-after-enter.png`, `r2-export-after-esc.png` | Regression: Enter exports full path; Esc cancels `Cancelled. Scene unchanged.` |

**Recommendation:** accept DR11-T3 R2 PASS at `2e6eb44`; close UX-11-1/DR11-T1; no further UX round needed for phase3-fix11.
