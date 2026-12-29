# Phase 3.8-fix 5 (phase3-fix12) — UX contract: lithophane entry on the "Start a model" start card

**Ticket:** DR12-T1 · **Author:** @ux-designer · **Status:** R1 contract (baseline `04166f8`; DR12-T2 engineer + DR12-T3 tester in parallel; R2 real-pointer review after fix) · **Rulings:** D-F12-1…5 (`PLAN.md`) · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Shots:** `docs/phase3-fix12/shots/r1-*.png` · **Normative destination:** `docs/phase3/ux.md` §3 start-card spec + §16 checks 91–93.

## 0. Scope (D-F12-1/4)

App UI only: add one lithophane entry to the empty-scene "Start a model" card that opens the **existing** `Image to Lithophane` dialog (`Dialog::Lithophane`, current defaults). No new dialog, command, validation or engine/CLI change; `Modify ▸ Image to Lithophane…` unchanged; all existing card copy/rows/chips and start-card visibility rule unchanged.

## 1. Entry — placement, label, style (recommended option A)

Chosen among the options in the brief: **a secondary button directly under the primary `Import a model…` button** (not beside it, not a chip).

- **Label:** `Make a lithophane…` (exact, sentence case, U+2026 ellipsis; matches the existing `Import a model…` / dialog-action ellipsis convention).
- **Tooltip:** `Make a lithophane from an image (PNG)` (hover only; no trailing period, same style as `Import a model (Ctrl+I)`; accessible name remains the label, not the tooltip). No keyboard shortcut.
- **Control/style:** secondary button — exactly the existing secondary-button look: `egui::Button::new(RichText::new(label).size(theme::BUTTON_SIZE).color(theme::TEXT_PRIMARY))`, theme defaults for inactive/hover (`RAISED` 0x262b34 fill, 1 px `BORDER` stroke, `HOVER` fill + 1 px `ACCENT` stroke on hover), corner radius `RADIUS` 6, **`min_size(176.0, 32.0)`** (same width/height as `Import a model…`, centred under it), not strong, **no accent fill**. The teal `Import a model…` stays the single primary action.
- **Why A:** it keeps a clear primary/secondary hierarchy (one teal primary), gives the new label its own full-width readable row, keeps the card's single-column vertical scan, and leaves comfortable horizontal slack at the 960×600 minimum window. (B — two 176 px buttons side by side — is exactly 360 px = the 360 px inner width at 960×600 with zero margin, risks wrapping/overflow and visually competes with Import; C — a chip under `Add primitive` — mislabels an image-to-mesh workflow as a primitive and hides it among six chips.)
- **Placement/order:** row immediately **after** `Import a model…` and **before** `Add primitive`; centred like every other row; single line.
- **a11y/keyboard:** role **Button**; accessible name = `Make a lithophane…` (label, not tooltip); focusable; **Tab order: immediately after `Import a model…` and before the `Box` chip** (baseline card order is `Import a model…` → `Box` → `Cylinder` → `Sphere` → `Cone` → `Torus` → `Wedge`); Enter/Space activates; visible focus ring same as other card buttons; tooltip on hover only.
- Clicking it opens the existing `Dialog::Lithophane` with the current defaults (same constructor as the menu path): `Image file` `""`, `Width (mm)` `50`, `Height (mm)` `50`, `Min thickness (mm)` `0.8`, `Max thickness (mm)` `3.0`, `Resolution (mm)` `0.5`, `Invert` off. No selection or existing object required (it must work on the empty scene). Dialog keeps the fix11 chrome (fixed footer `Create` / `Cancel`, errors in body above footer); no changes inside that dialog.

## 2. Card layout / height — exact numbers (D-F12-2)

- **Width:** unchanged — **440 px** at 1280×800, **408 px** at 960×600 (`min(440, viewport_w − 32)`); horizontally centred on the viewport (center x = 620 at 1280×800, 460 at 960×600; baseline card x 401–840 and 256–664 incl. 1 px stroke).
- **Height:** **`card_h = 264` px** (was 220; +44 px) at both sizes (`264.min(viewport_h − 16)` — never hit at supported sizes). Vertical anchor **unchanged**: card center y = `viewport.top + 0.46 × viewport.height` (measured baseline centers 390.5 at 1280×800 and 298.5 at 960×600). Resulting card rect (inclusive border): **1280×800: (401, 259)–(840, 522) = 440×264**; **960×600: (256, 167)–(664, 430) = 408×264**. Card remains fully inside the viewport with generous margins (≥ 146 px above/below at 960×600, ≥ 235 px at 1280×800).
- **Inner content rect:** card shrunk by 24 px horizontally and 16 px vertically → 392×232 at 1280×800, 360×232 at 960×600. Existing vertical centring inside the inner rect is kept; with +44 px height and one 32 px button + one 6 px row gap (+38 px content), content has ~5 px breathing top/bottom, **≥ 20 px from every content row to the card border** (constraint: ≥ 8 px).
- **Row order and approximate window-y positions** (a11y/label rect tops; ±2–4 px acceptable if natural egui spacing centres the block, but order/containment/single-line are exact):

| Row | 1280×800 (card y 259–522) | 960×600 (card y 167–430) |
|---|---|---|
| `◆ Fettle` logo row | y ≈ 280 (h 17) | y ≈ 188 |
| `Start a model` (title) | y ≈ 310 (h 20) | y ≈ 218 |
| `Import a model or drop a file here` | y ≈ 336 (h 16) | y ≈ 244 |
| `Import a model…` primary (176×32, ACCENT) | y ≈ 358–390 | y ≈ 266–298 |
| **`Make a lithophane…` secondary (176×32)** | **y ≈ 396–428** | **y ≈ 304–336** |
| `Add primitive` label | y ≈ 434 (h 13) | y ≈ 342 |
| Chips `Box` `Cylinder` `Sphere` `Cone` `Torus` `Wedge` (one row) | y ≈ 453–483 (a11y h 30) | y ≈ 361–391 |
| `STL · OBJ · PLY · 3MF · .fettle` (LAST row) | y ≈ 489–502 (h 13) | y ≈ 397–410 |

- **Gap:** new button top = Import bottom + **6 px** (same row gap as the existing rows); single line label (button height 32); new button centered = viewport center x ±1 (x ≈ 532–708 at 1280, 372–548 at 960).
- **Chips stay one row:** baseline chips span 330–331 px wide; at 960×600 inner width 360 → still 29–30 px spare (measured baseline: chips x 280–610 inside inner 280–640; at 1280 x 424–755 inside 424–816); no chip label/tooltip/count changes.
- **No clipping/overlap** at either size: every row's a11y rect inside the inner content rect and inside the card; text single line; formats line last; card inside viewport.

## 3. Flow (D-F12-1)

1. Empty scene + no dialog → start card visible with `Make a lithophane…` secondary row under `Import a model…`.
2. Click → `Image to Lithophane` dialog opens with the defaults above, nothing selected required; card is not painted behind the modal (existing `dialog.is_none()` rule).
3. `Cancel` (or Esc) → dialog closes, scene unchanged (`0 tris | 0 objects`), status unchanged per existing dialog Cancel (`Cancelled. Scene unchanged.`), start card visible again, focus/keyboard sane (no stuck focus; Tab continues through the card).
4. `Create` with a valid image → object added to the scene (engine names it, e.g. `Lithophane 1`), dialog closes, start card disappears because the scene is no longer empty.
5. Invalid fields/image → inline error in the dialog body above the fixed footer (fix11), dialog stays open, card not visible, scene unchanged.
6. `Modify ▸ Image to Lithophane…` keeps working identically (no change).

## 4. What does NOT change (D-F12-4)

Existing card copy/labels exactly: `◆`, `Fettle`, `Start a model`, `Import a model or drop a file here`, `Import a model…` (+ tooltip `Import a model (Ctrl+I)`, teal `ACCENT` 176×32 primary), `Add primitive`, chips `Box`/`Cylinder`/`Sphere`/`Cone`/`Torus`/`Wedge` (+ existing tooltips, 28 px chips, one row), formats line `STL · OBJ · PLY · 3MF · .fettle` (last). Card horizontal centring and 46 % vertical anchor; start-card visibility (empty scene + no dialog); card scrim/8 px radius/1 px border; chip actions; Import dialog flow; other dialogs; `Modify ▸ Image to Lithophane…`; all dialogs' fix11 chrome; CLI/engine. No new dialog, command, validation, shortcut or copy elsewhere.

## 5. Acceptance checks (added to `docs/phase3/ux.md` §16; next free numbers 91+)

- **91. Start card shows the lithophane entry and opens the dialog with defaults (D-F12-1/2):** on the empty scene at 1280×800 and 960×600, a focusable Button with accessible name `Make a lithophane…` exists on the start card under `Import a model…` (176×32, single line, tooltip `Make a lithophane from an image (PNG)` on hover only, accessible name = label, not tooltip). Click → `Image to Lithophane` dialog opens with `Image file` empty, `Width (mm)` `50`, `Height (mm)` `50`, `Min thickness (mm)` `0.8`, `Max thickness (mm)` `3.0`, `Resolution (mm)` `0.5`, `Invert` unchecked, footer `Create`/`Cancel`; `Modify ▸ Image to Lithophane…` unchanged. Verify: real pointer + a11y name/role/extents + OCR/default-extent checks.
- **92. Flow — Cancel returns to the card, Create adds an object and the card disappears (D-F12-1):** click `Make a lithophane…` → `Cancel` (and Esc) → dialog closes, scene unchanged (`0 tris | 0 objects`), status `Cancelled. Scene unchanged.`, start card visible again, Tab/keyboard sane; click it again → set a valid PNG and `Create` → object added (e.g. `Lithophane 1`), dialog closes, start card gone (scene non-empty); invalid input (`Max thickness` 0.5 < min) → inline error above the fixed footer, dialog stays open, card not visible behind the modal. Verify: pointer + a11y tree + status/objects + PNG fixture.
- **93. Start-card layout (D-F12-2):** card 440×264 at 1280×800 and 408×264 at 960×600 (inclusive border), centred horizontally with vertical anchor 46 % of viewport height (measured centers 620,390.5 / 460,298.5 ±2); row order logo → `Start a model` → `Import a model or drop a file here` → `Import a model…` (teal primary 176×32) → **`Make a lithophane…` (secondary `RAISED` 176×32, 6 px below Import)** → `Add primitive` → 6 chips one row → `STL · OBJ · PLY · 3MF · .fettle` last; every row inside the inner content rect with ≥ 8 px to the card border (target ≥ 20 px top/bottom) and inside the viewport; all text single line, no overlap/clipping; existing labels/copy/chip tooltips unchanged; chips one row at 960×600 with room (span ≈ 330 px inside 360 px inner width); new button Tab order immediately after `Import a model…` and before `Box`; Enter/Space activates. Verify: pointer + a11y extents + pixel card rect + OCR/screenshot.
- **R1 status (`04166f8`, 2026-12-29):** FAIL — **UX-12-1** OPEN on `:20` with real pointer: the start card has no lithophane entry (no `Make a lithophane…`/lithophane label anywhere in the card or a11y tree at 1280×800 and 960×600); the feature is reachable only through `Modify ▸ Image to Lithophane…` (reference dialog captured). Checks 91 FAIL / 92–93 baseline records added; R2 verifies.


## 6. R2 status (`414f567`, 2026-12-29) — PASS

**Verdict: PASS at `414f567`** (`fettle-app` sha256 `450dbaa763ea759e522b314db92bb9b92eb1265653126db0d9c5a3275d8a1d91`, `fettle` `4dcdd7e0…` — same pins as tester); **UX-12-1 CLOSED**; open P0/P1/P2: 0. Real-pointer `:20` verification of checks 91–93 ([`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), `shots/r2-*.png`): **91 PASS** — Button `Make a lithophane…` at (532,397,176,32) / (372,305,176,32), RAISED (38,43,52) 32/32 rows + 1 px BORDER + radius 6, 0 accent px (only ACCENT button fill in card = `Import a model…`), 6 px under Import, centred 620/460, tooltip `Make a lithophane from an image (PNG)` hover-only (not the a11y name), Tab after Import, Enter/Space open `Image to Lithophane` with empty image, 50/50/0.8/3.0/0.5, Invert off, card unpainted/labels absent, `Modify` path same defaults; **92 PASS** — Cancel/Esc → card back, no object, status `Cancelled. Scene unchanged.`; valid 8×8 PNG + Create → `Lithophane 1` (Objects 1), status summary (612×16), card gone; Undo → card back; invalid `/tmp/nope.png` → inline error (376,523,404,13) above footer, modal 562×435, `Create` accent 32/32 + `Cancel` RAISED 32/32, bottom gap 15, card hidden; **93 PASS** — card 440×264 at (401,259)–(840,522), 409×264 inclusive at (256,167)–(664,430) (408 geometric + stroke rounding, ±2), centres 620.5,390.5 / 460,298.5 (46 % anchor), rows logo 281/189 → title 311/219 → hint 337/245 → Import 359/267 → entry 397/305 → Add primitive 435/343 → chips 454/362 one row → formats last 490/398; all rows inside inner 392×232/360×232, ink margins top 22 / bottom 19 / left 23–24 px (min 19 ≥ 8; harness layout 20.0), no overlap/clip; resize 1280↔960 keeps geometry; existing copy/chips/Import unchanged. Tester gate 87/87 cases, 696/696 checks, `ui_fix18_*` 24/24 + 14/14, 315 tests, docs 27/27 (`VERIFICATION.md` §5).
