# Phase 3.8-fix 4 (phase3-fix11) — UX R1 baseline review: dialogs clip their action buttons

**Reviewer:** @ux-designer · **Ticket:** DR11-T1 · **Baseline code:** `40e4a01` (docs HEAD `4484ca8`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Desktop:** `:20` 1440×900; Fettle window 1280×800 default, resized to 960×600; window-only captures (`import -window`), OCR + PIL pixel probes, AccessKit→AT-SPI tree; no vision call.

## Verdict

**FAIL at `40e4a01`.** The dialog action rows are rendered inside the vertical `ScrollArea`, so the modal's scroll viewport cuts the bottom of the button row and the row moves with the scroll. Reproduced with the real pointer at **both** 1280×800 and 960×600: in 10 of 12 dialogs the primary action button is painted only 28 px (or 26 px) of its 32 px height, i.e. **4–6 px clipped**; the Export watertight-warning 3-button row clips 4 px and scrolls with the body; error lines in Cut / Cut Custom / Image to Lithophane / Export are drawn **below** the buttons and clip at the modal inner bottom. Only `Keyboard shortcuts` and `Repair report` (already outside the scroll) render their button row fully. Finding **UX-11-1 (P1)**.

**Baseline pin note:** captured with the tester's pinned baseline build `/home/sheppe/.hermes/cache/scratch/fettle-fix11/tester/pin/fettle-app-baseline-40e4a01` (`sha256 902c9ad6b79a141cef008ed162c74282a9977fec10fa9b35f0e74a77fdaf0992`, same as `pin_binaries.sha256`). The worktree `target/release/fettle-app` was being rebuilt by DR11-T2 during R1 (working tree dirty, `crates/app/src/lib.rs` modified 07:38), so it was **not** used for baseline.

**R2 measurement correction (from `UX_R2_REVIEW.md`):** the R1 "painted fill" count used a 50 % row-coverage threshold, which undercounted the rows crossed by the wide `Export anyway` label. Re-measured as vertical accent extent on the same baseline screenshots: Export warning was **28/32 (4 px clipped)**, not 23/32 (9 px); Export warning + inline error buttons were **32/32 (0 px clipped; the error line below them was clipped 4 px)**. All other rows and the UX-11-1 verdict are unchanged; R2 uses the vertical-extent metric (32/32 = full button).

| ID | Sev | Expected | Actual | Status |
|---|---|---|---|---|
| **UX-11-1** | P1 (owner report) | Every dialog's action row is a fixed footer outside the body scroll; every button fully visible inside the modal at 1280×800 and 960×600 in every state (D-F11-1/2) | Action rows live inside the `ScrollArea`: bottom 4–6 px of the button row clipped at both sizes (Import, Export, Export warning, Cut, Cut Custom, Hollow, Simplify, Emboss, Lithophane, Preferences, About, Save changes); Export warning row scrolls with the body; Cut/Cut Custom/Lithophane/Export error lines drawn below the button row and clipped at the inner bottom | **OPEN at `40e4a01`** |

## Method

- **Real pointer** on `:20`: `. /home/sheppe/.hermes/cache/scratch/fettle-fix11/desk.sh`; baseline binary launched from the repo root with a synthetic scene (blank app → Add ▸ Box 20³ for most dialogs; `--open` `open_scene.fettle` = 12-tri non-watertight `cube10` fixture for the Export warning and Repair report; native `File ▸ Import…` picker → `Import STL — units`). `xdotool` hover+click; window resized with `xdotool windowsize` (960×600 and back); AccessKit→AT-SPI tree; `import -window`; OCR (`tesseract -l deu`) and pixel probes. Dialog rect = border colour bbox; primary button rect = a11y extents; **painted fill height** = number of rows in the primary button rect where ≥50 % of the button width is the accent fill `(47,182,168)` — a fully visible 32 px button paints **32** rows (reference: `Keyboard shortcuts` Close, `Repair report` Close).
- **Evidence levels:** all rects/fill heights below are real-pointer pointer + a11y + pixels. **Empty-scope Export** and **long Repair report lists** were not reachable by pointer on the clean fixture (hiding the only object disables `File ▸ Export…`; the 12-tri fixture produces a short report): covered by code read (Repair report footer is already outside the ScrollArea at `40e4a01`) and tester harness (`ui_fix17_*`, `VERIFICATION.md`) — marked harness/code.

## UX-11-1 — concrete clipped-button cases (dialog × size × state × rects)

Fill height = painted primary-button height out of the button's 32 px a11y rect. All coordinates are window-relative at 1280×800 or 960×600.

| Dialog / state | Size | Modal rect (x0,y0,x1,y1) | Primary button rect | Painted fill | Clip |
|---|---|---|---|---|---|
| Import STL — units (fresh) | 1280×800 | (399,275,880,524) | `Import` (776,480,88,32) | **28 px** | 4 px |
| Import STL — units (fresh) | 960×600 | (239,175,720,424) | `Import` (616,380,88,32) | **28 px** | 4 px |
| Export (fresh) | 1280×800 | (379,234,900,565) | `Export` (796,521,88,32) | **28 px** | 4 px |
| Export (fresh) | 960×600 | (219,134,740,465) | `Export` (636,421,88,32) | **28 px** | 4 px |
| Export warning (3-button row) | 1280×800 | (379,223,900,576) | `Export anyway` (682,532,105,32) | **28 px** | 4 px |
| Export warning (3-button row) | 960×600 | (219,123,740,476) | `Export anyway` (522,432,105,32) | **28 px** | 4 px |
| Export warning + inline error | 1280×800 | (379,214,900,586) | `Export anyway` (682,523,105,32) | 32 px | 0 px (error line below, 4 px clipped) |
| Export warning + inline error | 960×600 | (219,114,740,486) | `Export anyway` (522,423,105,32) | 32 px | 0 px (error line below, 4 px clipped) |
| Cut (axis, fresh) | 1280×800 | (379,236,900,563) | `Cut` (796,519,88,32) | **28 px** | 4 px |
| Cut (axis, fresh) | 960×600 | (219,136,740,463) | `Cut` (636,419,88,32) | **28 px** | 4 px |
| Cut Custom (fresh) | 1280×800 | (379,164,900,635) | `Cut` (796,591,88,32) | **28 px** | 4 px |
| Cut Custom (fresh) | 960×600 | (219,64,740,535) | `Cut` (636,491,88,32) | **28 px** | 4 px |
| Hollow (fresh) | 1280×800 | (399,282,880,517) | `Hollow` (776,473,88,32) | **28 px** | 4 px |
| Hollow (fresh) | 960×600 | (239,182,720,417) | `Hollow` (616,373,88,32) | **28 px** | 4 px |
| Hollow + error line | 960×600 | (239,173,720,427) | `Hollow` (616,383,88,32) | **28 px** | 4 px |
| **Simplify** (fresh) | 1280×800 | (379,264,900,536) | `Simplify` (796,494,88,32) | **26 px** | **6 px** |
| **Simplify** (fresh) | 960×600 | (219,164,740,436) | `Simplify` (636,394,88,32) | **26 px** | **6 px** |
| Simplify + error line | 960×600 | (219,135,740,464) | `Simplify` (636,422,88,32) | **26 px** | **6 px** |
| Emboss (fresh) | 1280×800 | (359,200,920,599) | `Apply` (816,555,88,32) | **28 px** | 4 px |
| Emboss (fresh) | 960×600 | (199,100,760,499) | `Apply` (656,455,88,32) | **28 px** | 4 px |
| Emboss + wrapped long-font error | 960×600 | (199,71,760,528) | `Apply` (656,484,88,32) | **28 px** | 4 px |
| Image to Lithophane (fresh) | 1280×800 | (359,193,920,606) | `Create` (816,562,88,32) | **28 px** | 4 px |
| Image to Lithophane (fresh) | 960×600 | (199,93,760,506) | `Create` (656,462,88,32) | **28 px** | 4 px |
| Preferences | 1280×800 | (379,233,900,567) | `Close` (796,523,88,32) | **28 px** | 4 px |
| Preferences | 960×600 | (219,133,740,467) | `Close` (636,423,88,32) | **28 px** | 4 px |
| About Fettle | 1280×800 | (399,253,880,547) | `Close` (776,503,88,32) | **28 px** | 4 px |
| About Fettle | 960×600 | (239,153,720,447) | `Close` (616,403,88,32) | **28 px** | 4 px |
| Save changes? | 1280×800 | (399,319,880,480) | `Save` (776,436,88,32) | **28 px** | 4 px |
| Save changes? | 960×600 | (239,219,720,380) | `Save` (616,336,88,32) | **28 px** | 4 px |
| Keyboard shortcuts (footer already outside) | 960×600 | (219,24,740,575) | `Close` (636,527,88,32) | **32 px** | 0 — PASS |
| Repair report (footer already outside) | 1280×800 | (359,253,920,546) | `Close` (816,498,88,32) | **32 px** | 0 — PASS |
| Repair report (footer already outside) | 960×600 | (199,153,760,446) | `Close` (656,398,88,32) | **32 px** | 0 — PASS |

Why the clip: the action row sits inside the `ScrollArea`; its content is 4–6 px taller than the scroll viewport (the same overflow also raises a scrollbar in most dialogs, e.g. Import 1280 scrollbar (856,342,8,166); Simplify 960 (716,202,8,246); Export warning 1280 (876,290,8,270)). Example arithmetic: Hollow 1280 modal bottom 517 → inner content bottom 501, button rect bottom 505 → last 4 px cut; Simplify 960 modal bottom 436 → inner bottom 420, button bottom 426 → 6 px cut.

### Error lines below the button row and clipped (same root cause)

When a dialog shows an inline error, some arms draw the error label **after** the action row inside the scroll body, so it appears below the buttons and is cut by the modal's inner bottom:

- **Cut Custom error** (`Normal must be a non-zero vector.`): 960×600 modal (219,55,740,545); buttons y 482–514; error label (236,**520**,176,13) → bottom 533 vs inner bottom 529 → 4 px clipped. 1280×800: modal (379,155,900,645); buttons y 582–614; error (396,**620**,176,13) → bottom 633 vs inner bottom 629 → 4 px clipped.
- **Image to Lithophane long-image error** (3 wrapped lines): 960×600 modal (199,71,760,529); `Create` y 440–472; error label (216,**478**,513,39) → bottom 517 vs inner bottom 513 → 4 px clipped (error drawn below buttons).
- **Cut axis error**: 960×600 modal (219,127,740,473); buttons y 410–442; error (236,**448**,241,13) → bottom 461 vs inner bottom 457 → 4 px clipped.
- **Export warning + inline error**: 960×600 modal (219,114,740,486); `Export anyway` y 423–455; error (236,**461**,257,13) → bottom 474 vs inner bottom 470 → 4 px clipped.
- Hollow, Simplify and Emboss draw the error above the buttons; their buttons are still clipped 4–6 px as in the table (modal height/scroll overflow grows with the error line: e.g. Hollow 960 modal 272 → 291 px with error, buttons still 28/32).

### Scroll and resize behaviour observed (baseline)

- **The button row scrolls with the body** (D-F11-2): Export warning + error at 960×600, one wheel tick over the body moved the whole action row from y 432 → 419 (`Export anyway` rect (522,432)→(522,419)) — buttons are not pinned.
- **Resize with a dialog open** (Cut Custom, 1280→960→1280): modal re-centred and resized — (379,164,900,635) → (219,64,740,535) → (379,164,900,635); the painted button fill stayed **28 px** in all three (the steady clip follows the dialog, no extra stale-height clip observed in this flow).
- **First frame** (Export, rapid window captures ≈60 ms apart after clicking the menu item): frame 0 no modal yet; frames 1–5 all modal (379,234,900,565), `Export` (796,521,88,32), fill 28 px. The steady 4 px clip is already present on the first visible frame; no separate transient jump-clip was observed at this cadence (a first-frame assertion is still required in the contract/tests, D-F11-3).

### Screen/OCR confirmation

- `r1-simplify-960.png` (+ `r1-simplify-960-button-crop.png`): `Simplify`/`Cancel` button bottoms cut; OCR reads the labels; pixel fill 26/32.
- `r1-hollow-960.png` (+ crop), `r1-import-1280.png` (+ crop): fill 28/32 with visible bottom cut; modal outer border is 12 px below the button rect but the scroll viewport clips 4 px first.
- `r1-export-warning-1280.png` / `-960.png` (+ crops): 3-button row `Repair first` / `Export anyway` / `Cancel`; `Export anyway` fill 28/32 (4 px cut); `r1-export-warning-error-960.png`, `r1-export-warning-wheel-960.png` show the error line below the buttons and the row moving with the wheel.
- `r1-cut-custom-error-960.png` (+ `-bottom-crop.png`), `r1-litho-longerr-960.png` (+ crop), `r1-cut-error-960.png`: error line sits below the buttons and is clipped at the inner bottom; scrollbar visible at the right edge.
- `r1-shortcuts-960.png`, `r1-repair-report-1280.png` / `-960.png`: reference dialogs whose footer already lives outside the scroll — button fill 32/32, no clip.
- `r1-resize-cutcustom-1280.png` / `-960.png`, `r1-firstframe-export.png`: resize and first-frame captures.

## Why it matters (UX)

The owner's "in some cases it cuts off the buttons" is state- and size-dependent: the buttons are only fully painted when the dialog body happens to end >12 px above the inner edge; as soon as content grows by an error line, a warning banner or a status row, or the window is at the 960×600 minimum, the scroll viewport slices the bottom of the action row (4–6 px), and the row can scroll out of place. Error lines that should explain the failure can themselves be cut off below the buttons (Cut / Cut Custom / Lithophane / Export). Contract + checks 87–90: `UX_DELTA.md`; fix direction: fixed footer outside the `ScrollArea`, viewport-fit height policy, first-frame/next-frame geometry.

## Captures (`docs/phase3-fix11/shots/`)

| File | State |
|---|---|
| `r1-import-1280.png`, `r1-import-960.png`, `r1-import-1280-button-crop.png` | Import STL — units: buttons 28/32 painted at both sizes |
| `r1-export-fresh-1280.png`, `r1-export-fresh-960.png` | Export fresh: Export button 28/32 at both sizes |
| `r1-export-warning-1280.png`, `r1-export-warning-960.png`, `r1-export-warning-1280-button-crop.png`, `r1-export-warning-960-button-crop.png` | Export warning 3-button row: `Export anyway` 28/32 (4 px clipped) at both sizes [R2 corrected metric] |
| `r1-export-warning-error-1280.png`, `r1-export-warning-error-960.png`, `r1-export-warning-wheel-960.png` | Warning + inline error (error below buttons, clipped 4 px); one wheel tick moves the row up 4 px |
| `r1-cut-custom-1280.png`, `r1-cut-custom-960.png`, `r1-cut-custom-960-button-crop.png` | Cut Custom fresh: Cut button 28/32 at both sizes |
| `r1-cut-custom-error-1280.png`, `r1-cut-custom-error-960.png`, `r1-cut-custom-error-960-bottom-crop.png` | Cut Custom + `Normal must be a non-zero vector.` below buttons, 4 px clipped |
| `r1-cut-error-960.png` | Cut axis error below buttons, 4 px clipped; buttons full 32 |
| `r1-hollow-1280.png`, `r1-hollow-960.png`, `r1-hollow-960-button-crop.png`, `r1-hollow-error-960.png` | Hollow fresh / error: button 28/32 |
| `r1-simplify-1280.png`, `r1-simplify-960.png`, `r1-simplify-960-button-crop.png`, `r1-simplify-error-960.png` | Simplify fresh / error: button 26/32 (6 px clipped) |
| `r1-emboss-960.png`, `r1-emboss-longerr-960.png` | Emboss fresh / wrapped long-font error: button 28/32 |
| `r1-litho-960.png`, `r1-litho-longerr-960.png`, `r1-litho-longerr-960-bottom-crop.png` | Lithophane fresh (28/32) / 3-line error below buttons clipped 4 px |
| `r1-prefs-1280.png`, `r1-prefs-960.png`, `r1-about-1280.png`, `r1-about-960.png`, `r1-savechanges-1280.png`, `r1-savechanges-960.png` | Preferences / About / Save changes: 28/32 at both sizes |
| `r1-shortcuts-960.png`, `r1-repair-report-1280.png`, `r1-repair-report-960.png` | Reference PASS: footers already outside the scroll, 32/32 |
| `r1-resize-cutcustom-1280.png`, `r1-resize-cutcustom-960.png`, `r1-firstframe-export.png` | Resize 1280↔960 (steady 28/32 clip follows) and first-frame capture |

**Next:** R2 real-pointer review after DR11-T2 — checks 87–90, UX-11-1 closure, first-frame/resize/scroll verification at 1280×800 and 960×600.
