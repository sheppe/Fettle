# Phase 3.8-fix 5 (phase3-fix12) — UX R1 baseline review: no lithophane option on the "Start a model" card

**Reviewer:** @ux-designer · **Ticket:** DR12-T1 · **Baseline code:** `04166f8` (docs HEAD `70b1478`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Desktop:** `:20` 1440×900; app window 1280×800 default and resized to 960×600; window-only captures (`import -window`), AccessKit→AT-SPI tree, OCR + PIL pixel probes; no vision call. App binary captured: `fettle-app` sha256 `7d676891421bd73a3dae99374de5d2c5cceb81b9021705e5a11381fd06891483` (clean tree at `04166f8`; `target/release/fettle` CLI not present in this worktree — not needed for the card baseline).

## Verdict

**FAIL at `04166f8` against the owner request.** The empty-scene `Start a model` card has no lithophane entry: no `Make a lithophane…` button, no lithophane label anywhere in the card or a11y tree, and OCR of the card shows only the existing rows. The feature is reachable today only through `Modify ▸ Image to Lithophane…`. Finding **UX-12-1 (P2, owner request)**.

| ID | Sev | Expected | Actual | Status |
|---|---|---|---|---|
| **UX-12-1** | P2 (owner request) | The start card shows a clearly labelled option that opens the existing `Image to Lithophane` dialog (from the empty scene) | No lithophane option on the start card at 1280×800 or 960×600 (a11y `lithophan` search: 0; label list: `Start a model` / `Import a model or drop a file here` / `Import a model…` / `Add primitive` / chips / formats only); feature only under `Modify ▸ Image to Lithophane…` | **OPEN at `04166f8`** |

## Baseline measurements (real pointer + a11y + pixels)

- **Card rect (inclusive 1 px border):**
  - **1280×800:** (401, 281)–(840, 500) = **440 × 220**, centre (620.5, 390.5); viewport x 240…1000 (centre 620), vertical anchor = 46 % of viewport height.
  - **960×600:** (256, 189)–(664, 408) = **408 × 220**, centre (460, 298.5); viewport x 240…680 (centre 460); same 46 % anchor. Card width clamps `min(440, viewport_w−32)` ✓ (408 measured, matches harness `fix12.rs` pin).
- **Rows (a11y extents, window-relative):**

| Row | 1280×800 (top / h) | 960×600 (top / h) |
|---|---|---|
| `◆` + `Fettle` | 303 (h 17) / 305 (h 13) | 211 (h 17) / 213 (h 13) |
| `Start a model` (title) | (569, 333, 101, 20) | (409, 241, 101, 20) |
| `Import a model or drop a file here` | (519, 359, 202, 16) | (359, 267, 202, 16) |
| `Import a model…` (button, 176×32) | (532, 381, 176, 32) | (372, 289, 176, 32) |
| `Add primitive` | (586, 419, 68, 13) | (426, 327, 68, 13) |
| chips (buttons, h 30, one row) | y 438: Box (424,37), Cylinder (467,61), Sphere (535,55), Cone (596,44), Torus (647,46), Wedge (700,55) | y 346: Box (280,37), Cylinder (323,61), Sphere (390,55), Cone (452,44), Torus (503,46), Wedge (555,55) |
| `STL · OBJ · PLY · 3MF · .fettle` (last) | (548, 474, 143, 13) | (388, 382, 143, 13) |

- **Free space in the card today:** inner content rect = card shrink 24/16 (1280: 392×188 at x 424–816, y 297–484; 960: 360×188 at x 280–640, y 205–392). Content ink spans y 303–487 at 1280 (top gap to border 22 px, bottom gap 13 px; the formats line already reaches 3 px past the nominal inner bottom) and y 211–395 at 960 (same). There is **no vertical room** for an additional 32 px button + 6 px row gap (+38 px) — the card must grow; contract sets `card_h = 264` (inner 232, +44 px) and keeps the 46 % anchor.
- **Chips row at 960×600:** 6 chips span x 280–610 = **330 px** inside inner width 360 px → **30 px spare**, one row (same at 1280: 331 px inside 392 px → 61 px spare); chips start at the inner left (x 280 / 424), formats line is centred. All 6 chips fit with room; no chip change needed.
- **a11y presence / detection:** the card is not a single container node; it is recognisable by the labels `Start a model`, `Import a model or drop a file here`, `Import a model…` (button), `Add primitive`, chip buttons `Box`/`Cylinder`/`Sphere`/`Cone`/`Torus`/`Wedge`, and `STL · OBJ · PLY · 3MF · .fettle`. Whole-tree search for `lithophan` (any case) → **0 nodes**; OCR of the card at both sizes → `◆ Fettle | Start a model | Import a model or drop a file here | Add primitive | Box Cylinder Sphere Cone Torus Wedge | STL · OBJ · PLY · 3MF · .fettle` (no lithophane).
- **Focus/Tab order baseline (empirical):** initial focus `frame`; Tab: `File` → `Edit` → `Add` → `Combine` → `Modify` → `Help` → `Import` → `Fit view` → `Flat` → `Smooth` → `Move` → `Rotate` → `Scale` → `+ Add ▾` → `Viewport` → **`Import a model…` → `Box` → `Cylinder` → `Sphere` → `Cone` → `Torus` → `Wedge`** → orientation buttons. The new entry must slot between `Import a model…` and `Box`.
- **Feature exists elsewhere (reference capture):** `Modify ▸ Image to Lithophane…` is enabled on the empty scene (menu item (188,198,220,24), states enabled) and opens the existing `Image to Lithophane` dialog (`r1-lithophane-dialog-ref.png`; modal 562×416 at (359,192)–(920,607)): `Image file` entry, `Browse…`, `Width (mm)` `50`, `Height (mm)` `50`, `Min thickness (mm)` `0.8`, `Max thickness (mm)` `3.0`, `Resolution (mm)` `0.5`, `Invert` checkbox (off), hint `Lighter pixels print thinner; the model sits on the print bed.`, footer `Create` / `Cancel`. Esc closes it and the start card is visible again. This confirms the card entry can reuse the same `Dialog::Lithophane` constructor with no scene/selection requirement.

## Contract summary (details in `UX_DELTA.md`)

- **Entry (option A):** secondary button **`Make a lithophane…`**, tooltip `Make a lithophane from an image (PNG)`, 176×32 centred directly under `Import a model…` (6 px gap), secondary style (`RAISED` fill / `BUTTON_SIZE` 12.5 `TEXT_PRIMARY` / 1 px `BORDER`; hover `HOVER` + `ACCENT` stroke; radius 6), not strong/teal; the teal `Import a model…` stays the single primary. Button role, accessible name = label, Tab after `Import a model…` and before `Box`, Enter/Space activates.
- **Card:** width unchanged (440 / 408 at 960); **height 264 px** (+44) both sizes; vertical anchor 46 % unchanged → card rect (401,259)–(840,522) at 1280×800 and (256,167)–(664,430) at 960×600; inner content 392×232 / 360×232; approximate row tops at 1280: logo 280, title 310, secondary 336, Import 358–390, **new entry 396–428**, Add primitive 434, chips 453–483, formats 489–502 (960: −92 px: 188, 218, 244, 266–298, **304–336**, 342, 361–391, 397–410); ≥ 20 px top/bottom margin to border.
- **Flow:** click → existing `Dialog::Lithophane` defaults (image empty, 50/50/0.8/3.0/0.5, Invert off); Cancel/Esc → card visible again, scene unchanged, status `Cancelled. Scene unchanged.`; Create with valid PNG → object added, dialog closes, card gone; invalid → inline error above fixed footer, card not visible behind modal. `Modify ▸ Image to Lithophane…` unchanged.
- **Checks 91–93** added to `docs/phase3/ux.md` §16 (91 FAIL at `04166f8`; 92–93 R1 baseline).

## Captures (`docs/phase3-fix12/shots/`)

| File | State |
|---|---|
| `r1-card-1280.png` | Full window 1280×800, empty scene start card — no lithophane entry |
| `r1-card-1280-crop.png` | Card crop (x 381–861, y 261–521): rows and chips; OCR confirms copy, no lithophane |
| `r1-card-960.png` | Full window 960×600, start card 408×220 (clamped width) — no lithophane entry |
| `r1-card-960-crop.png` | Card crop (x 236–685, y 169–429): 6 chips one row with ~30 px spare, no lithophane |
| `r1-lithophane-dialog-ref.png` | Reference: existing `Image to Lithophane` dialog opened from `Modify` on the empty scene (defaults 50/50/0.8/3.0/0.5, Invert off, `Create`/`Cancel`) |

**Next:** R2 real-pointer review after DR12-T2 — checks 91–93 at the fix pin: entry present/labelled/tooltip/a11y/Tab order, exact card 440×264 / 408×264 and row containment at both sizes, click → dialog defaults, Cancel → card back/scene unchanged, Create with PNG → object added/card gone, invalid-input inline error above footer, existing copy/chips/Import/dialog unchanged, `r2-*.png`.
