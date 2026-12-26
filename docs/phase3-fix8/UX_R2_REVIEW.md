# Phase 3.8-fix (phase3-fix8) — UX R2 review: real-pointer re-verification of UX-8-1/2/3 and checks 73–76

**Reviewer:** @ux-designer · **Ticket:** DR8-T5 · **Code pin:** `64be05d` (review HEAD `c32e6e2`; docs/tests only after the code commit) · **Release:** `target/release/fettle-app` sha256 `791d2ae8115840be5bed6168c6654feca4b46c99b0c9f2ba35026d4b8fcc1122`, `fettle` sha256 `d577cdd4c88f46c314c52b6bb6cac03346a74568222d626603c066724b9047ea` · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) §1–§7 (normative; D-F8-7/8/10/11/12) · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Desktop:** `:20` XFCE 1440×900, Fettle window 1280×800 at screen (6,71), window-only captures, `env -u WAYLAND_DISPLAY`.

## Verdict

**PASS** — UX-8-1, UX-8-2 and UX-8-3 are **CLOSED**; checks **73, 74, 75 and 76 PASS** on the real screen. **Open P0/P1: 0. Open P2 note: 1 (non-blocking, N1). P3 observations: 3 (N2–N4).** Per the R2 verdict rules (0 open P0/P1, P2 notes allowed with a recommendation), the fix verifies.

| Item | R1 status | R2 verdict | Evidence |
|---|---|---|---|
| **UX-8-1** deep offer hidden on partial / non-watertight / zero-remaining report | OPEN (P1) | **CLOSED** | Clean dragon report now `Repaired … watertight` and correctly shows **only `Close`** (0 deep nodes, footer scan 0 px left of Close); partial reports (recovery, open squares, owlbear) show enabled `Try deep repair (slower)` 155×32 left of `Close`; deep still failing (open squares) keeps the offer; deep success removes it. |
| **UX-8-2** contradictory zero-remaining / non-watertight copy; app≠CLI | OPEN (P1) | **CLOSED** | No live report shows `0 remaining (issues)` or `0 remaining` beside NOT watertight; categories are named (`open holes`, `flipped faces`); closing clause follows the strict flag; all six dialog Results equal the CLI Result strings for the same reports (D-F8-11). Zero-count residue state no longer reachable in these fixtures after D-F8-7 (residue becomes remaining `flipped faces`); §4 template remains in `report_result_sentence` for the defensive case. |
| **UX-8-3** repair `Err` dead end (no dialog / no offer) | OPEN (P1) | **CLOSED** | Real-pointer sync `Err` (stale `Repair now` after delete) and async `Err` (`Repair all` with 76,798-tri existing target) both open `Repair report — "f14_err_small"`: no `Before:`/`After:`, one item sentence, `Result: Could not repair — Unknown object "f14_err_small".`, `Try deep repair (slower)` + `Close` enabled; deep retry re-renders the error honestly; `Close` leaves the red error pill + error banner. |
| **Check 73** deep offer predicate | — | **PASS** | Dragon + recovery + open squares + owlbear (details below). |
| **Check 74** honest zero-remaining copy | — | **PASS** | Result lines observed: six states, none contradictory; CLI == dialog; one P2 note on the status-bar thin-wall rounding (N1, does not affect dialog/CLI Result). |
| **Check 75** repair error dialog | — | **PASS** | Real pointer sync + async `Err`, deep retry, Close-red status (details below). |
| **Check 76** busy rules across states | — | **PASS** | Dragon busy card; deep-from-partial busy over modal on owlbear: offer disabled/inert, `Close` closes only the dialog, `Cancel operation` restores report + re-enables offer (0.228–0.238 s). |

**Open P0/P1/P2:** P0 **0**, P1 **0**, P2 **1 note** (N1 — status-bar thin-wall `0 mm` vs dialog/CLI `0.01 mm`; non-blocking, recommendation below).

## Fixtures & method

- **Fixtures (scratch, never committed):** dragon head `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (500,037 tris) wrapped as `ux/dragon_head_1.fettle`; recovery + open squares from `/home/sheppe/.hermes/cache/scratch/fettle-p38-harness/ui_fix14_*` (`f14_recovery.stl`, 4,721 tris; `f14_open_squares.stl`, 4 tris) wrapped via `fettle run` import+save into `ux/r2/{recovery,opening}.fettle`; **owlbear cub** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/engineer-owlbear-cub.stl` (1,599,871 tris) wrapped as `ux/r2/owlbear.fettle` — used only for checks 76 because the supplied recovery fixture's deep repair finishes in **0.064–0.088 s** (CLI 0.088 s), too fast to observe the busy card or click Cancel; error fixtures `f14_err_small.stl` (46 tris) and `f14_err_large.stl` (76,798 tris) imported into a blank app through the **real native picker** (toolbar `Import` → GTK `Import` dialog: Ctrl+L, path, Open → `Import STL — units` dialog → `Import`).
- **Method:** real pointer only (`xdotool` hover + click, `hover 0.05–0.2 s`); fresh `env -u WAYLAND_DISPLAY ./target/release/fettle-app --open <fettle>` (blank for error cases); captures `import -window <wid>`; live AccessKit → **AT-SPI tree** (`gi.repository.Atspi`; `org.a11y.Status.IsEnabled=true` + `at-spi2-registryd` on the bot session bus for `:20`, restored after); tesseract OCR (`-l deu`, no English traineddata) and PIL pixel probes for confirmation. No `vision_analyze` call was needed/used this round; every number below comes from the a11y tree, pixels or OCR.
- All timings from click to capture on `:20`; a11y extents are window-relative pixels (window origin screen 6,71).

## Check 73 — deep offer predicate (D-F8-1) — PASS

**Dragon (clean, async >50k).** Fresh open → click Objects row `dragon_head_1` (label ext 24,146,93,16) → toolbar `Repair` (right of `Import`, enabled ext 83,33,51,30). Busy at 0.55 s: a11y `Repairing… 0.9 s` + enabled `Cancel operation` (684,92,112,32); screenshot OCR `Repairing… 0.6 s`. Report dialog **2.28 s** after click (`r2-dragon-report.png`, dialog outer 560×496 at 359..920 × 152..647):

- Title `Repair report — "dragon_head_1"` (376,171,257,20); `Before: 500,037 tris, not watertight, volume 352,045.8 mm³` (376,219,358,16); `After: 500,040 tris, watertight, volume 352,046.6 mm³` (376,241,324,16).
- 4 Found/Fixed pairs + `Found 19 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; …` (376,483,484,32).
- `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` at (376,533,497,32) — **2 lines** (wrap measured below), identical to `fettle repair` CLI output.
- **Buttons in the dialog subtree: only `Close` (816,599,88,32)**, enabled. Whole-tree nodes naming `Try deep repair` / `deep repair`: **0**. Footer pixel scan y 591..643: single teal fill bbox 816..903 × 599..630 (88×32); **0 bright pixels left of Close** → no hidden/disabled secondary button.

**Recovery partial → deep (sync 4,721 tris).** `Repair` → dialog 0.08 s (`r2-recovery-partial.png`, 560×430 at 359..920 × 185..614):

- `Result: Partially repaired — 3 found, 2 fixed, 1 remaining (open holes). Mesh is NOT watertight.` (376,500,499,32), identical to CLI.
- Buttons: **`Try deep repair (slower)` (652,566,155,32) enabled + `Close` (816,566,88,32) enabled**; 9 px gap (8 px layout + rounding); footer pixel scan shows 424 bright text px left of Close (secondary button present).
- Real click `Try deep repair (slower)` → deep completes in **0.064 s** (no busy frame observable; see owlbear below) → dialog re-renders in place: `Result: Repaired — 3 found, 3 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.5 mm < 0.8 mm.` (376,503,497,32); dialog buttons **only `Close` (816,569,88,32)**; 0 deep nodes; 0 bright footer px left of Close (`r2-recovery-after-deep.png`).

**Open squares (state 3, sync 4 tris → deep still failing).** `Repair` → dialog immediately (`r2-open-squares-report.png`, 560×430):

- `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.` (376,500,510,32); offer present enabled (652,566,155,32) left of Close (816,566,88,32).
- Click deep → after 0.6 s dialog updated: `Result: Partially repaired — 3 found, 2 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.` (376,530,510,32) (`Fixed: reoriented 1 face during deep repair.` then a new `Found 1 flipped face … Could not fix: …`); **offer still present + enabled** (652,596,155,32) left of Close (816,596,88,32) — honest deep-exhausted retry stays available (`r2-open-squares-after-deep.png`). CLI `--deep` matches dialog.

**Owlbear extra (async >50k, for check 76).** Normal `Repair` 10.76 s → `Result: Partially repaired — 7 found, 6 fixed, 1 remaining (open holes). Mesh is NOT watertight.` (376,668,499,32, below the scroll fold at default scroll — see N3) + `Try deep repair (slower)` (652,686,155,32) + `Close` (816,686,88,32) (`r2-owlbear-partial-report.png`). Deep flow details under check 76.

## Check 74 — honest zero-remaining copy (D-F8-3 / D10) — PASS

Observed Result lines (dialog; all equal the CLI `Result:` line for the same report — D-F8-11):

| Flow | Result line | Closing clause check |
|---|---|---|
| Dragon repair | `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` | clean state 1; 0 remaining allowed (strict watertight true); matches CLI exactly |
| Recovery normal | `Result: Partially repaired — 3 found, 2 fixed, 1 remaining (open holes). Mesh is NOT watertight.` | state 3; category named; After not watertight → `NOT watertight` per D10 |
| Recovery deep | `Result: Repaired — 3 found, 3 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.5 mm < 0.8 mm.` | state 1; CLI deep identical |
| Open squares normal | `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.` | state 3; category named (`flipped faces` — residue counted as remaining per D-F8-7) |
| Open squares deep | `Result: Partially repaired — 3 found, 2 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.` | state 3; deep still failing keeps offer |
| Owlbear normal | `Result: Partially repaired — 7 found, 6 fixed, 1 remaining (open holes). Mesh is NOT watertight.` | state 3; After not watertight |
| Sync & async error | `Result: Could not repair — Unknown object "f14_err_small".` | no counts, no metrics; §5 error template |

- **No report in any flow shows `0 remaining (issues)`** or prints `0 remaining` beside `NOT watertight`/kernel-rejected text; residue categories read sensibly (`open holes`, `flipped faces`).
- The defensive zero-count residue template (UX_DELTA §4) is present in the single sentence source (`crates/repair/src/lib.rs:479–496`: `…; {residue}. {closing}`, residue precedence kernel → `flipped normals remain` → `the mesh is still not watertight`); no live fixture reaches it now because D-F8-7 accounts residual winding as a remaining `flipped_normals` issue (evidence: code inspection + tester harness `f14_partial_zero_remaining_no_zero_remaining_nonwatertight` 70/70 PASS; not exercised by real-pointer fixture).
- **N1 (P2 note, non-blocking):** the status-bar line after dragon repair reads `Repaired "dragon_head_1" — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0 mm < 0.8 mm.` (a11y label ext 22,778,724,16) while the dialog Result, the dialog item line (`thinnest wall 0.01 mm`) and the CLI all say **0.01 mm**. Cause: the UI status line still formats the thin-wall suffix with `fmt_len` (1 decimal; `crates/scene/src/engine.rs:1137,1346`) instead of the canonical `report_result_sentence`'s `fmt_mm_short` (2 decimals trimmed; `crates/repair/src/lib.rs:449–453`). Recommendation for the writer/next round: route the UI outcome status suffix through the canonical sentence formatter (D-F8-12 one source) so status bar, dialog and CLI agree; does not affect checks 73–76 or the dialog/CLI convergence verified here.

## Check 75 — repair error dialog (D-F8-2) — PASS (real pointer, sync + async)

**Sync `Err` (46-tri `f14_err_small`).** Blank app → real toolbar `Import` → native GTK picker (`Import`, 1096×843 at 172,71: click body, Ctrl+L, type path, click `Open`) → STL units dialog (`Import STL — units`, `Import` 776,480,88,32) → status `Imported "f14_err_small" — 46 tris (stl). Not watertight (run repair).`, banner `Not watertight — repair it now?` + `Repair now` (447,77,83,30). Click Objects row `f14_err_small` → `Delete` → `Deleted "f14_err_small".`, `Objects (0)` / `No objects yet.`, banner stays. Click `Repair now` → **error dialog opens 0.06 s later** (`r2-error-sync-report.png`, outer 560×200 at 359..920 × 300..499):

- Title `Repair report — "f14_err_small"` (376,319,242,20).
- **No `Before:`/`After:` labels anywhere in the dialog** (a11y dialog subtree labels: exactly 3 — title, item, Result; no blank metric band, compact 200 px height).
- Item line `Unknown object "f14_err_small".` (376,367,197,16) — capitalised plain sentence, terminal period, no `Error:`/codes.
- `Result: Could not repair — Unknown object "f14_err_small".` (376,401,358,16) — same sentence, single em dash, no appended `Mesh is …` claim.
- Buttons: `Try deep repair (slower)` (652,451,155,32) **enabled** + `Close` (816,451,88,32) en/primary; footer pixel scan teal 816..903 × 451..482, 423 bright px left of Close (offer present).
- Status bar left while modal open: a11y label `Unknown object "f14_err_small".` (29,778,197,16), dimmed under the modal scrim (pixel 0 red while scrim is up).

**Deep from the error dialog.** Real click `Try deep repair (slower)` → retry completes ~0.045 s (still missing target → Err again; no busy frame observable at 40 ms) → dialog re-rendered identically: title/item/Result as above, both buttons enabled, offer still available (`r2-error-sync-after-deep.png`) — deep fails honestly, no dead end.

**Close leaves the red status.** Click `Close` → dialog gone (`r2-error-sync-closed.png`): status-left is the **error pill** showing `Unknown object "f14_err_small".` (light-red text `(255,215,210)` = `0xffd7d2` on `ERROR_BG`, red dot pixels x 8..15) **plus** the viewport error banner `! Unknown object "f14_err_small".` (red `(255,107,90)` text, 655 px, fill `(52,34,36)` at top-left). Not converted to a normal `Result:` success/neutral style.

**Async `Err` (76,798-tri `f14_err_large` + 46-tri small).** Blank app → Import `f14_err_small.stl` → Import `f14_err_large.stl` (status `Imported "f14_err_large" — 76,798 tris (stl). Not watertight (run repair).`; banner becomes `2 imported models are not watertight — repair them now?` + `Repair all` (608,77,71,30)). Click small row → `Delete` (`Objects (1)`, 76,798 tris remain; banner stays). Click `Repair all` → total existing tris 76,798 > 50k → async branch, first stale target `f14_err_small` errors in the worker: **dialog opens 0.042 s later** with the identical compact layout and copy — `Repair report — "f14_err_small"`, `Unknown object "f14_err_small".`, `Result: Could not repair — Unknown object "f14_err_small".`, `Try deep repair (slower)` (652,451,155,32) + `Close` (816,451,88,32) enabled, no `Before:`/`After:` (`r2-error-async-report.png`). Busy card not observable (worker errors in <1 frame). Code: `repair_error_dialog` (`crates/app/src/lib.rs:2624`), renderer skips empty metrics (`lib.rs:7857`), both `Err` paths call it (`lib.rs:2566`, `lib.rs:3395–3409`), error Close re-sets the sentence in error style (`lib.rs:8918–8923`).

## Check 76 — busy rules across dialog states (D-DR-1 / D-DR-2) — PASS

**Dragon busy card (normal Repair, async).** At 0.55 s after toolbar `Repair`: a11y `Repairing… 0.9 s` + enabled `Cancel operation` (684,92,112,32); screenshot OCR `Repairing… 0.6 s … Cancel operation` (`r2-dragon-busy.png`). (The dialog is not open yet on this clean path.)

**Owlbear partial report (async normal Repair 10.76 s; report 7 found / 6 fixed / 1 remaining (open holes); `Try deep repair (slower)` 652,686,155,32 + `Close` 816,686,88,32).** Used because recovery's deep completes in <0.1 s:

- **Busy card over the modal:** real click `Try deep repair (slower)` → busy seen at **0.248 s**: `Deep repairing… 1/5 rounds · 0.8 s` label (464,100,215,16), enabled `Cancel operation` (684,92,112,32), enabled `Close` (816,686,88,32), and the dialog's `Try deep repair (slower)` has **no `enabled` state** (disabled/muted). Screenshot `r2-owlbear-deep-busy.png`: card visible at top-centre over the dialog area with bright `Deep repairing… 1/5 rounds · 0.6 s` text and Cancel; a real click at Cancel's a11y rect succeeds while the modal is open → card is above the modal and clickable. Offer is inert: 3 real clicks on the disabled deep button during busy leave exactly **1** `Deep repairing` node and a single worker (`r2-owlbear-deep-disabled-click.png`).
- **Cancel mid-deep restores the report:** real click `Cancel operation` → acknowledged **0.238 s** (second run 0.228 s): card gone, status exactly `Cancelled. Scene unchanged.`, dialog preserved with the same `Result: Partially repaired — 7 found, 6 fixed, 1 remaining (open holes). Mesh is NOT watertight.` (376,668,499,32), `Try deep repair (slower)` **re-enabled** + `Close` enabled (`r2-owlbear-deep-cancelled.png`). Late worker result never arrives (generation guard; harness 68/72 also PASS).
- **`Close` closes only the dialog:** deep busy → real click `Close` (while enabled, 816,686,88,32) → dialog gone; worker continues: `Deep repairing… 1/5 rounds · 1.4 s` visible with enabled `Cancel operation` (`r2-owlbear-deep-closed-busy.png`); clicking Cancel then acknowledges **0.224 s** to `Cancelled. Scene unchanged.`, card gone, no dialog (`r2-owlbear-deep-closed-cancelled.png`).
- **Tall report scroll:** at default scroll the owlbear Result label's a11y extent is (376,668,499,32) i.e. below the visible scroll viewport (content visible to ~637; footer pinned at 686); 12 wheel notches over the body bring it to (376,620,499,32) fully visible with footer buttons still at 686 (`r2-owlbear-partial-scrolled.png`); no clipping/ellipsis; see N3 (pre-existing scrollable-body design).

## Notes (non-blocking)

- **N1 (P2, open, recommendation):** status-bar thin-wall rounding `thinnest 0 mm` vs dialog/CLI `thinnest 0.01 mm` (dragon); route the UI status suffix through the canonical `report_result_sentence` formatter (D-F8-12). Details under check 74. Not a blocker for checks 73–76 (dialog and CLI match exactly; the status bar is a secondary line with the same sentence otherwise).
- **N2 (P3):** dragon's long Result line wraps cleanly at a word boundary with no clipping/ellipsis, but breaks the phrase: line 1 `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin` / line 2 `walls — thinnest 0.01 mm < 0.8 mm.` (label 497×32, dialog body 528 px). Reads acceptably; optional polish for the writer/engineer: keep `thin` and `walls` together (e.g. a non-breaking space) so the break falls before `Warning:`.
- **N3 (P3, pre-existing):** tall reports (owlbear 7 found → 13 issue lines, dialog 560×670, outer y 65..734) exceed the 520 px scroll body (`lib.rs:7758`); the `Result:` line sits below the fold until scrolled, while `Try deep repair (slower)` + `Close` stay pinned/visible. Scrolling works and the text is intact. Not introduced by this fix; writer may note the scroll behaviour in §16 if desired.
- **N4 (P3, existing semantics, informational):** on non-clean repairs the scene is left unchanged, so the centre `Repair:` summary reflects the original mesh's diagnostic (e.g. open squares `Repair: "f14_open_squares" — 1 issue remaining (open hole)` while the report's remaining category is `flipped faces`; owlbear `(non-manifold vertex)` vs report `(open holes)`). Consistent with "scene unchanged on non-clean repair"; no action required.

## Measurements

- Dialog shell: width **560 px** (outer x 359..920), inner body 528 px, 16 px padding; title 17 px, body 13.5 px DejaVuSans, buttons 88×32 min (`Close` 88×32 primary; `Try deep repair (slower)` **155×32** secondary; 8 px gap → 9 px measured 807→816).
- Dialog outer boxes (border scan): dragon `359..920 × 152..647` (560×496); recovery partial / open squares normal `359..920 × 185..614` (560×430); error sync/async `359..920 × 300..499` (560×200, only title/item/Result/buttons — no metric band); owlbear partial `359..920 × 65..734` (560×670, scroll body capped at 0.7×800 = 560).
- Result label extents: dragon (376,533,**497×32**, 2 lines); recovery partial (376,500,**499×32**); recovery deep (376,503,**497×32**); open squares normal (376,500,**510×32**); open squares after deep (376,530,**510×32**); error (376,401,**358×16**, 1 line); owlbear partial (376,668,499×32 → 620 after scroll).
- Buttons: `Try deep repair (slower)` 155×32 at x 652 (right edge 807); `Close` 88×32 at x 816..903; footer pixel teal bbox matches a11y (e.g. dragon 816..903 × 599..630; recovery 566..597; error 451..482); `Cancel operation` on busy card 112×32 at (684,92); deep busy label (464,100,215,16).
- Cancel acknowledgement: 0.238 s / 0.228 s / 0.224 s (all ≤ 0.25 s, well inside the ≤ 1 s target). Deep busy first seen 0.248 s after click. Dragon report 2.28 s after click; owlbear normal report 10.76 s after click (busy at 0.55 s).
- Error dialog fit: item `Unknown object "f14_err_small".` 197 px; Result `Result: Could not repair — Unknown object "f14_err_small".` 358 px — one line each in the 528 px body.

## Captures (`docs/phase3-fix8/shots/`)

| Check | Files |
|---|---|
| 73 dragon | `r2-dragon-busy.png`, `r2-dragon-report.png`, `r2-dragon-report-dialog.png` |
| 73 recovery | `r2-recovery-partial.png` (+ `-crop.png`), `r2-recovery-after-deep.png` (+ `-crop.png`) |
| 73/74 open squares | `r2-open-squares-report.png` (+ `-crop.png`), `r2-open-squares-after-deep.png` (+ `-crop.png`) |
| 75 sync error | `r2-error-small-imported.png`, `r2-error-small-deleted.png`, `r2-error-sync-report.png` (+ `-crop.png`), `r2-error-sync-after-deep.png`, `r2-error-sync-closed.png` (+ `-crop.png`) |
| 75 async error | `r2-error-async-report.png` |
| 76 busy / dialog states | `r2-owlbear-repair-busy.png`, `r2-owlbear-partial-report.png`, `r2-owlbear-partial-dialog.png`, `r2-owlbear-partial-scrolled.png`, `r2-owlbear-deep-busy.png` (+ `-crop.png`), `r2-owlbear-deep-busy-2.png`, `r2-owlbear-deep-disabled-click.png`, `r2-owlbear-deep-cancelled.png`, `r2-owlbear-deep-closed-busy.png`, `r2-owlbear-deep-closed-cancelled.png` |

**Recommendation:** close DR8-T5 R2 as PASS on `64be05d`; hand N1 (status-bar thin-wall `0 mm` → canonical formatter) to the writer/next round as a P2 follow-up; N2–N4 are optional polish/informational.
