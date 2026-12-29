# phase3-fix12 after-fix real-pointer capture on `:20` (code pin `414f567`)

App: release `fettle-app` built at code pin `414f567` (crates tree clean; docs HEAD `40d4b3a` at
build time — `crates/app/build.rs` embeds the git SHA in the binary, so a rebuild after a docs
commit yields a new binary hash from identical code). Pinned binary used for every capture and
for the after gate: `$S/after_pin/fettle-app`, sha256
`450dbaa763ea759e522b314db92bb9b92eb1265653126db0d9c5a3275d8a1d91` (`after/pin.txt`).
Same script/method as baseline: `tools/verify/phase3_fix12_real_pointer.py --phase after`
(xdotool real pointer on `:20`, painted-colour frame/button detection, tesseract OCR at 2×).

## 1. Start card with the new entry (empty scene, no dialog)

| | 1280×800 | 960×600 |
|---|---|---|
| card rect (window, inclusive 1 px border) | (401, 259)–(840, 522) = **440 × 264** | (256, 167)–(664, 430) = **409 × 264** (408 px card + 1 px stroke) |
| centre (x, y) | **(620.5, 390.5)** — UX contract 440×264 at 46 %: (401,259)–(840,522) ✓ | **(460.0, 298.5)** — UX contract: (256,167)–(664,430) ✓ |
| `ACCENT` primary fills in card | **1** — `Import a model…` (533,359)–(708,390), 176×32 | **1** — (373,267)–(548,298), 176×32 |
| `RAISED` secondary fills in card | **7** — `Make a lithophane…` 176×32 **+ 6 chips** h 30 | **7** — same |
| `Make a lithophane…` button fill | **(533, 397)–(708, 428) = 176 × 32**, secondary | **(373, 305)–(548, 336) = 176 × 32**, secondary |
| gap Import → entry (painted fills) | **6 px** (rows 391–396 free) | **6 px** (rows 299–304 free) |
| entry centre x vs viewport centre | 620.5 / 620 ✓ | 460.0 / 460 ✓ |
| OCR text containing `lithoph` in card | **`Make a lithophane....`** (407–419) ✓ | **`Make a lithophane....`** (315–327) ✓ |
| row overlaps / rows & buttons inside card | none / all inside | none / all inside |
| ink gaps card top / bottom (OCR) | 27 px / 16 px | 27 px / 16 px |

OCR rows inside the card (window coords):

| Row | 1280×800 | 960×600 |
|---|---|---|
| `◆ Fettle` | (594, 286)–(639, 298) | (434, 194)–(479, 206) |
| `Start a model` | (570.5, 312)–(671, 332) | (410.5, 220)–(511, 240) |
| `Import a model or drop a file here` | (521, 339)–(722, 353) | (361, 247)–(562, 261) |
| `Import a model…` (text / fill) | (573, 367)–(669, 383) / fill (533,359)–(708,390) | (413, 275)–(509, 291) / fill (373,267)–(548,298) |
| **`Make a lithophane…`** (text / fill) | **(563.5, 407)–(677, 419)** / fill **(533,397)–(708,428)** | **(403.5, 315)–(517, 327)** / fill **(373,305)–(548,336)** |
| `Add primitive` | (587, 437)–(655.5, 448) | (427, 345)–(495.5, 356) |
| chips (one row, h 30 fills) | (433.5, 463)–(747.5, 475.5), fills y 454–483 | (288.5, 371)–(603.5, 383.5), fills y 362–391 |
| `STL · OBJ · PLY · 3MF · .fettle` (last) | (549.5, 490)–(693, 506) | (389.5, 398)–(533, 414) |

**Tooltip (hover, pointer at rest):** painted tooltip OCR = **`Make a lithophane from an image
(PNG)`** at both sizes (`1280x800_entry_tooltip.png`, `960x600_entry_tooltip.png`). The tooltip
is a separate painted surface; the button itself still reads only `Make a lithophane…`.

## 2. Pointer flow from the start card (both sizes)

| Step | 1280×800 | 960×600 |
|---|---|---|
| click `Make a lithophane…` (entry fill centre) | `Image to Lithophane` dialog opens: modal (359,192)–(920,607) = **562×416**, 1 accent + 2 raised fills, **all inside modal**; OCR `Image to Lithophane`, `Width (mm) 50`, `Height (mm) 50`, `Min thickness (mm) 0.8`, `Max thickness (mm) 3.0`, `Resolution (mm) 0.5`, `Invert`, hint, `Cancel`; card no longer painted/found | modal (199,92)–(760,507) = **562×416**, same OCR / counts |
| click `Cancel` (footer secondary fill) | modal gone; **start card back** (card found, `Start a model` + `Make a lithophane…` present) | same |
| click entry again → type 8×8 PNG path (`litho_gray8.png`) into `Image file` → click `Create` (accent fill) | dialog closes; **card gone** (no card, no `Start a model`); Objects panel `Objects (1)` + **`Lithophane 1`**; status **`Lithophane "Lithophane 1" from litho_gray8.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.`**, `Repair: "Lithophane 1" — watertight`, **39,996 tris · 1 objects** (vision cross-check on the shot: no card, plate on bed, Properties `39,996` tris) | same: dialog closed, card gone, `Objects (1)` + `Lithophane 1`, status `Lithophane "Lithophane 1" from litho_gray8.png — 50 × 50 mm, t…` + `39,996 tris · 1 objects` |
| invalid path: `/nonexistent/missing-lithophane.png` in `Image file` → `Create` | dialog **stays open** (modal 562×416, accent 1, raised 2 — Browse + Cancel, **all inside modal**); inline error painted in the body: **`Cannot read image "/nonexistent/missing-lithophane.png": no such file. Check the path and try again.`**; card not painted | same error text, footer inside modal |

Note: OCR of the dialog's `Image file` field at 2× misreads one letter in the typed bad path
(`lichophane`) while the inline error line reads `missing-lithophane.png` exactly; the harness
checks the typed value/error strings via AccessKit/state.

## 3. Shots

`1280x800_start_card.png`, `1280x800_entry_tooltip.png`, `1280x800_from_card_dialog.png`,
`1280x800_after_cancel.png`, `1280x800_create_dialog.png`, `1280x800_after_create.png`,
`1280x800_error_dialog.png` and the same seven at `960x600_*.png`; measurements in
`real_pointer.json`, step log in `capture.log`.
