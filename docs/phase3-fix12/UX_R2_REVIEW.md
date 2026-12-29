# Phase 3.8-fix 5 (phase3-fix12) — UX R2 review: real-pointer verification of checks 91–93 at `414f567`

**Reviewer:** @ux-designer · **Ticket:** DR12-T1 · **Code pin:** `414f567` (`414f567a97f1b2e0150832e8691a5b530b503654`, `fix(app): add lithophane entry to start card (DR12-T2)`) · **Review HEAD:** `62f0db9f8e450f8ae5fbc77164dc52b8ec5eda23` (`git diff 414f567 HEAD -- crates` empty — docs/tools only) · **Binaries:** `fettle-app` sha256 `450dbaa763ea759e522b314db92bb9b92eb1265653126db0d9c5a3275d8a1d91`, `fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` (both identical to tester's pinned `after/pin.txt`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + D-F12-1…5 · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Desktop:** `:20` 1440×900; app window 1280×800 and resized to 960×600; window-only captures, AccessKit→AT-SPI tree, OCR (deu) + PIL pixel probes; no vision call.

## Verdict

**PASS at `414f567`.** Checks **91, 92 and 93 all PASS** with the real pointer on `:20`; **UX-12-1 is CLOSED**; **no new findings** (`UX-12-2…`: none). **Open P0/P1/P2: 0.** The empty-scene `Start a model` card now shows `Make a lithophane…` (secondary, 176×32, 6 px under `Import a model…`, RAISED fill, tooltip `Make a lithophane from an image (PNG)`), opens the existing `Image to Lithophane` dialog with unchanged defaults, returns to the card on Cancel/Esc with the scene unchanged, adds `Lithophane 1` and removes the card on Create with a valid PNG, and shows inline errors above the fixed footer on invalid input. Tester evidence corroborates: gate PASS (87/87 harness cases, 696/696 checks, 315/315 workspace tests, docs 27/27, SPDX 101/0), `ui_fix18_*` 24/24 + 14/14, real-pointer 14 shots (`VERIFICATION.md` §5).

| Check | R2 verdict | One-line evidence (real pointer + a11y + pixels) |
|---|---|---|
| **91** start card shows the entry and opens the dialog with defaults at both sizes | **PASS** | Button role name `Make a lithophane…` (532,397,176,32) / (372,305,176,32), RAISED fill (38,43,52) 32/32 rows + 1 px BORDER + radius 6, **0 accent px** (only ACCENT button fill in card = `Import a model…`), 6 px under Import, centred (620 / 460); tooltip exact `Make a lithophane from an image (PNG)` on hover only (not the a11y name, gone after move-away); Tab from `Import a model…` → `Make a lithophane…`; Enter **and** Space open `Image to Lithophane` with `Image file` empty, `50 / 50 / 0.8 / 3.0 / 0.5`, `Invert` off, hint; card unpainted + labels absent behind modal; `Modify ▸ Image to Lithophane…` opens the same defaults. |
| **92** Cancel → card back / Create → object + card gone / invalid inline error above footer | **PASS** | Cancel → dialog closes, card visible, no object, status `Cancelled. Scene unchanged.` (22,778,173,16); Esc same; entry → PNG `litho_gray8.png` → Create → dialog closes, `Objects` (1) + `Lithophane 1`, status `Lithophane "Lithophane 1" from …/litho_gray8.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.` (22,778,612,16), card gone; Undo (toolbar Undo) → `Lithophane 1` removed, card returns; invalid `/tmp/nope.png` → dialog stays open, inline error `Cannot read image "/tmp/nope.png": no such file. Check the path and try again.` at (376,523,404,13) above footer, `Create` accent fill 32/32 + `Cancel` RAISED 32/32 fully inside modal (359,183)–(920,617), bottom gap 15, card not shown. |
| **93** start-card layout | **PASS** | Card 1280×800 **(401,259)–(840,522) = 440×264**, centre (620.5, 390.5); 960×600 **(256,167)–(664,430) = 409×264 inclusive** (408 geometric + stroke rounding, within ±2), centre (460, 298.5); horizontal + 46 % anchor; rows logo 281/189 → title 311/219 → hint 337/245 → Import 359/267 → **entry 397/305** → Add primitive 435/343 → chips 454/362 one row (6 chips, formats last 490/398); all rows inside inner rect (392×232 / 360×232), ink margins top 22 / bottom 19 / left 23–24 px (min 19 ≥ 8; harness layout 20.0); no overlap/clipping; card inside viewport; resize 1280→960→1280 keeps 409×264 / 440×264 with rows intact. |
| **UX-12-1** (P2, owner request) | **CLOSED** | Baseline had no lithophane entry; fixed at `414f567`, verified above + tester F12-1 closed. |
| New **UX-12-2…** | **none** | No layout, copy, tooltip, focus, dialog or flow defect observed; existing card rows/labels/chips/Import and `Modify` path unchanged. |

## Method & fixtures

- `target/release/fettle-app` (`450dbaa7…`, clean tree at pin) launched from the repo root on `:20`; real `xdotool` hover-then-click / typing / Tab / Enter / Space; window resized 960×600 ↔ 1280×800; a11y dumps + window captures + PIL/OCR probes. Pointer parked away from the card before each clean capture (hover changes fill/stroke).
- Fixture (scratch, never committed): `litho_gray8.png` — 8×8 greyscale gradient PNG → default 50×50 mm @ 0.5 mm resolution → 100×100 grid, 39,996 tris, object `Lithophane 1`.

## Check 91 — entry + a11y + defaults (PASS)

- **Button:** a11y role `button`, name **`Make a lithophane…`** (not the tooltip), `enabled/focusable/sensitive/showing`, ext **(532,397,176,32)** at 1280×800 and **(372,305,176,32)** at 960×600; single line (OCR `Make a lithophane…` inside the button).
- **Style (pixels):** fill `RAISED` (38,43,52) full **32/32** rows (fill fraction 0.90 = text holes), 1 px `BORDER` (44,50,60) stroke, rounded corners (radius 6; corner px = card scrim, interior = RAISED), **0 ACCENT px** inside the entry; card ACCENT boxes = only the `Import a model…` fill (533,359,176,32) + the small accent logo glyph (595,291,44,1) → exactly **one** teal primary action. Import remains ACCENT 176×32 at (532,359)/(372,267).
- **Placement:** entry top = Import bottom + **6 px** (391→397 / 299→305), same x as Import, centred at 620 / 460 = card/viewport centre (620.5 / 460); directly above `Add primitive` (435/343) with the same 6 px rhythm.
- **Tooltip:** hover over entry → a11y tooltip label `Make a lithophane from an image (PNG)` + OCR `Make a lithophane from an image (PNG)` (1280; painted at 960 too); absent before hover, gone after moving the pointer away; the button's accessible name stays `Make a lithophane…`. Focus ring: focused entry shows accent-coloured ring (780 accent-ish px around the border); screenshot `r2-focus-entry-1280.png`.
- **Keyboard:** Tab from `Import a model…` moves focus to `Make a lithophane…` (empirical: 16 Tabs from launch, then Tab); **Enter** opens the dialog; after Esc, refocusing and **Space** opens it too.
- **Click → dialog:** title `Image to Lithophane`; modal (359,192)–(920,607) 562×416 at 1280 (960: 562×416 at (199,92)–(760,507)); entries `Image file`, `Width (mm)`, `Height (mm)`, `Min thickness (mm)`, `Max thickness (mm)`, `Resolution (mm)`, checkbox `Invert`; OCR values `50`, `50`, `0.8`, `3.0`, `0.5`, hint `Lighter pixels print thinner; the model sits on the print bed.`, footer `Create` (816,560,88,32) / `Cancel` (720,560,88,32). Card labels `Start a model` / `Make a lithophane…` absent from the tree and card not painted under the modal.
- **Menu parity:** `Modify ▸ Image to Lithophane…` (empty scene) opens the same dialog with the same defaults (OCR identical; `r2-modify-dialog-1280.png`).

## Check 92 — flow (PASS)

- **Cancel (pointer on `Cancel`):** dialog closes; card visible again (`Start a model` + `Make a lithophane…`); no object (`Objects` only, no `Lithophane 1`); status exactly **`Cancelled. Scene unchanged.`** at (22,778,173,16); `r2-cancel-card-1280.png`.
- **Esc:** from the card-opened dialog → closes, card visible again (same as Cancel).
- **Create with valid PNG:** entry → click `Image file` → type `…/litho_gray8.png` → click `Create` → dialog closes; card gone; `Objects` panel shows **`Lithophane 1`**; status **`Lithophane "Lithophane 1" from /home/sheppe/.hermes/cache/scratch/fettle-fix12/ux/litho_gray8.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.`** (22,778,612,16); `r2-after-create-1280.png`.
- **Undo:** toolbar `Undo` (226,33,30,30) → `Lithophane 1` removed, empty scene, start card + entry back (`r2-undo-card-1280.png`). Tooling note: `xdotool key ctrl+z` as a one-shot chord did not register on `:20`; a held chord (`keydown ctrl` → `z` → `keyup ctrl`) works (verified on a Box add → Ctrl+Z → card returns) — not a product defect, the shortcut is wired and the harness verifies Ctrl+Z.
- **Invalid path:** `/tmp/nope.png` + `Create` → dialog stays open; inline error in the body **`Cannot read image "/tmp/nope.png": no such file. Check the path and try again.`** at (376,523,404,13); modal (359,183)–(920,617) 562×435; footer `Create` ACCENT fill 32/32 at (816,570,88,32), `Cancel` RAISED 32/32 at (720,570,88,32), bottom gap 15; error bottom 536 is 34 px above the button row and above the footer separator; card unpainted/labels absent (`r2-invalid-error-1280.png`). Status bar also carries the error sentence (existing dialog-error behaviour).
- **Dialog at 960×600:** same entry flow opens `Image to Lithophane` 562×416 at (199,92)–(760,507); `Cancel` returns to the card; `r2-dialog-defaults-960.png`.

## Check 93 — layout (PASS)

- **Card:** 1280×800 `(401,259)–(840,522)` = **440×264**; 960×600 `(256,167)–(664,430)` = **409×264 inclusive** (geometric width 408 + 1 px stroke/rounding, within contract ±2; tester records 409×264 too); horizontal centre 620.5 / 460.5 = viewport centre; vertical centre 390.5 / 298.5 = 46 % viewport height; card fully inside viewport at both sizes; 8 px radius scrim card unchanged.
- **Rows (a11y tops, window coords):**

| Row | 1280×800 | 960×600 |
|---|---|---|
| `◆` / `Fettle` | 281 (h 17) / 283 (h 13) | 189 / 191 |
| `Start a model` | 311 (h 20) | 219 |
| `Import a model or drop a file here` | 337 (h 16) | 245 |
| `Import a model…` | 359–391 (176×32) | 267–299 |
| **`Make a lithophane…`** | **397–429 (176×32)** | **305–337** |
| `Add primitive` | 435 (h 13) | 343 |
| chips (Box 424, Cylinder 467, Sphere 535, Cone 596, Torus 647, Wedge 700 — all y 454, h 30) | 454–484, one row | 362–392 (Box 280 … Wedge 610), one row |
| `STL · OBJ · PLY · 3MF · .fettle` (last) | 490–503 | 398–411 |

- **Containment:** inner content rect = card shrink 24/16 → 392×232 at 1280, 360×232 at 960; every row rect lies inside it; ink margins to the card border: **1280** top 22 / bottom 19 / left 23 / right 85; **960** top 22 / bottom 19 / left 24 / right 54 → min margin **19 px** (contract ≥ 8; harness layout 20.0); rows are +1 px vs the contract's approximate table (within ±2–4 tolerance); no overlap between rows (only the side-by-side `◆`/`Fettle` glyph boxes share rows, horizontally disjoint); single-line labels; no clipping.
- **Chips/format unchanged:** labels `Box` `Cylinder` `Sphere` `Cone` `Torus` `Wedge`, one row, chips span 424–755 (331 px in 392 inner) at 1280 and 280–610 (330 px in 360 inner, 30 px spare) at 960; formats line last and unchanged; existing rows/copy/tooltips unchanged.
- **Resize with card visible:** 1280 → 960 → 1280 gives 409×264 → 440×264 again, same row geometry, card inside viewport each time (`r2-card-960.png`, `r2-resize-back-1280.png`).

## Eyes-on

Spacing is even: 6 px gaps throughout (title→hint, hint→Import, Import→entry, entry→`Add primitive`, `Add primitive`→chips, chips→formats); the new secondary button sits as a clear second action under the teal Import without crowding it or the chips; tooltip floats below the button (`Make a lithophane from an image (PNG)`, 238×16 at (542,442)) and disappears on move-away; focus ring is visible on Tab; with an object added the card is gone, `Objects` shows `Lithophane 1`, and the rest of the UI (toolbar/panels/status) is unchanged. No visual defects.

## Regression

Existing card copy/labels (`◆`, `Fettle`, `Start a model`, `Import a model or drop a file here`, `Import a model…` + tooltip `Import a model (Ctrl+I)`, `Add primitive`, chips + tooltips, `STL · OBJ · PLY · 3MF · .fettle`), chip actions, Import button style/primary status, start-card visibility rule (empty scene + no dialog), `Modify ▸ Image to Lithophane…`, dialog chrome/footer, and all other screens are unchanged; no other dialog or copy touched. Tester gate 87/87 harness cases, 696/696 checks, `ui_fix18_*` 24/24 + 14/14, 315 workspace tests, docs 27/27, SPDX 101/0 (`VERIFICATION.md` §5).

## Findings

- **UX-12-1 (P2, owner request): CLOSED** at `414f567` — start card now exposes `Make a lithophane…`; verified checks 91–93 pointer + tester gate.
- **New findings:** none (`UX-12-2…` none). No P0/P1/P2 open.

## Captures (`docs/phase3-fix12/shots/`)

| Files | State |
|---|---|
| `r2-card-1280.png`, `r2-card-1280-crop.png`, `r2-card-1280-buttons-crop.png` | Start card 440×264 with `Make a lithophane…` (clean, no hover) + crops around Import/entry |
| `r2-card-960.png`, `r2-card-960-crop.png`, `r2-card-960-buttons-crop.png` | Start card 409×264 at the 960×600 minimum, chips one row |
| `r2-tooltip-1280.png`, `r2-tooltip-960.png` | Hover tooltip `Make a lithophane from an image (PNG)` |
| `r2-focus-entry-1280.png` | Keyboard focus ring on the entry after Tab from `Import a model…` |
| `r2-dialog-defaults-1280.png`, `r2-dialog-defaults-960.png` | `Image to Lithophane` opened from the card: defaults 50/50/0.8/3.0/0.5, Invert off, footer inside |
| `r2-modify-dialog-1280.png` | `Modify ▸ Image to Lithophane…` reference: same defaults |
| `r2-cancel-card-1280.png` | After Cancel: card back, status `Cancelled. Scene unchanged.` |
| `r2-after-create-1280.png` | After Create with PNG: `Lithophane 1` in Objects, status summary, card gone |
| `r2-undo-card-1280.png` | After Undo: `Lithophane 1` removed, card back |
| `r2-invalid-error-1280.png` | Invalid image path: inline error above fixed footer (`Create`/`Cancel` full 32 px) |
| `r2-resize-back-1280.png` | Card back at 1280×800 after 960×600 resize (card fits again) |

**Recommendation:** accept DR12-T3 R2 PASS at `414f567`; close UX-12-1/DR12-T1; no further UX round needed for phase3-fix12.
