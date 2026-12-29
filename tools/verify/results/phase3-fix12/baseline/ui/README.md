# phase3-fix12 baseline — real-pointer capture on `:20` (code `04166f8`)

App: pinned `fettle-app` built from a clean `git archive 04166f8` (`noreply` pin `$S/pin/fettle-app`,
sha256 `018dd4edfe8d09ae9c9dd76d6de975d1fbb2e46c1d41cf1fb070132924de0c78`; harness binary built
from the same tree with the final 87-case harness source). Script:
`tools/verify/phase3_fix12_real_pointer.py --phase baseline` (xdotool real pointer, painted-colour
frame/button detection, tesseract OCR at 2× on the card/modal crops). This capture measures pixels +
OCR; AccessKit a11y roles/extents are verified in the harness (and by UX's AT-SPI baseline).

## Start card (empty scene, no dialog)

| | 1280×800 | 960×600 |
|---|---|---|
| card rect (window, inclusive 1 px border) | (401, 281)–(840, 500) = **440 × 220** | (256, 189)–(664, 408) = **409 × 220** |
| centre (x, y) | (620.5, 390.5) — UX ref 620 / 390.5 | (460.0, 298.5) — UX ref 460 / 298.5 |
| primary fill (`ACCENT`) buttons in card | **1** — `Import a model…` 176×32 at (533,381)–(708,412) | **1** — (373,289)–(548,320) 176×32 |
| secondary fill (`RAISED`) components in card | **6** — chips, h 30, y 438 | **6** — chips, h 30, y 346 |
| secondary button wider than a chip (lithophane entry candidate) | **none** | **none** |
| OCR text containing `lithoph` inside the card | **none** | **none** |
| `has_lithophane_button` | **false** | **false** |

OCR rows inside the card (window coords; `◆` reads as `+` in tesseract):

| Row | 1280×800 | 960×600 |
|---|---|---|
| `◆ Fettle` | (594, 308)–(639, 320) | (434, 216)–(479, 228) |
| `Start a model` | (570.5, 334)–(671, 354) | (410.5, 242)–(511, 262) |
| `Import a model or drop a file here` | (521, 361)–(722, 375) | (361, 269)–(562, 283) |
| `Import a model…` (button, text not OCR'd at 960 — dark on accent) | button fill (533, 381)–(708, 412) | button fill (373, 289)–(548, 320) |
| `Add primitive` | (587, 421)–(655.5, 432) | (427, 329)–(495.5, 340) |
| chips row | (433.5, 447)–(747.5, 459.5) | (288.5, 355)–(603.5, 367.5) |
| `STL · OBJ · PLY · 3MF · .fettle` | (549.5, 474)–(693, 490) | (389.5, 382)–(533, 398) |

- Card ink top/bottom gaps to the card border: 27 px / **10 px** at both sizes — the formats line
  sits close to the bottom edge (no room for a 32 px button + 6 px gap without growing the card:
  `UX_DELTA.md` sets `card_h = 264`).
- No row overlap, all rows/buttons inside the card and the viewport at both sizes.
- **Finding F12-1 (P2, owner request):** the `Start a model` card has **no lithophane entry** at
  either size — the only actions are the teal `Import a model…` primary, the six `Add primitive`
  chips and `Modify ▸ Image to Lithophane…` in the menu bar.

## Existing `Modify ▸ Image to Lithophane…` dialog (baseline reference)

| | 1280×800 | 960×600 |
|---|---|---|
| modal (PANEL_BG + 1 px BORDER) | (359, 192)–(920, 607) = 562 × 416 | (199, 92)–(760, 507) = 562 × 416 |
| footer fills inside modal | 1 primary `Create` 88×32 (816,560), 1 secondary `Cancel` 88×32 (720,560), plus `Browse…` 75×30 | same, shifted with the modal |
| OCR text | `Image to Lithophane` · `Width (mm) 50` · `Height (mm) 50` · `Min thickness (mm) 0.8` · `Max thickness (mm) 3.0` · `Resolution (mm) 0.5` · `Invert` · `Lighter pixels print thinner; the model sits on the print bed.` · `Cancel` | same |

Defaults confirmed on the pointer capture: Image file empty, 50 / 50 / 0.8 / 3.0 / 0.5, Invert off
(`Create`/`Cancel` labels dark-on-fill; `Image file` label not OCR'd at 2× — both verified in the
harness via AccessKit). This is the dialog the start-card entry must open unchanged.

Files: `1280x800_start_card.png`, `960x600_start_card.png`,
`1280x800_existing_lithophane_dialog.png`, `960x600_existing_lithophane_dialog.png`,
`real_pointer.json` (full measurements), `capture.log`.
