# Phase 3.8-fix 5 (phase3-fix12) — Independent verification (DR12-T3)

> **Status: DONE — baseline `04166f8` FAIL (F12-1) → after-fix `414f567` PASS. Verdict: PASS,
> 0 open findings, 0 skipped.**
>
> Scope (PLAN D-F12-1…5, D-F12-3 right-sized): the empty-scene **Start a model** card gains
> a lithophane entry that opens the existing `Dialog::Lithophane` with its current defaults;
> the card re-lays out to fit it; `Cancel` returns to the card with the scene unchanged;
> `Create` with a valid PNG adds the object and the card disappears. **No** unrelated
> feature regression sweep, no fix7/8/9/10/11 gates (hygiene checks only).
>
> Evidence owner: `tools/verify/**`, this file. Independent of the engineer's diff:
> checks derive from the owner request + PLAN D-F12-1…5 + `UX_DELTA.md` §1–§3 (checks 91–93).

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix12/VERIFICATION.md` | **DONE — baseline FAIL (F12-1) → after-fix PASS at `414f567`; verdict PASS** |
| Baseline evidence | `tools/verify/results/phase3-fix12/baseline/` | DONE (§2): harness negative proof + gate negative self-test + real-pointer on `:20` |
| Harness cases `ui_fix18_*` (2 cases, 38 checks) | `tools/verify/ui_harness/src/fix18.rs` (+ `scenarios.rs`, `lib.rs`) | DONE — baseline 6/38 checks; after-fix **38/38** |
| Gate `tools/verify/phase3_fix12_gate.py` | `tools/verify/phase3_fix12_gate.py` (87-case expectation; fix8/9/10/11 counts 85→87) | DONE — negative self-test FAIL at `04166f8` (exactly the two fix18 cases); **GATE PASS at `414f567`** (§5.1) |
| Real-pointer script | `tools/verify/phase3_fix12_real_pointer.py` | DONE (baseline + after phases) |
| After-fix evidence | `tools/verify/results/phase3-fix12/after/` | DONE at code pin `414f567` (§5) |

## 1. Contract

**Owner request** (screenshot `new-sea-iron.png`, "Start a model" card): *"We support making
lithophanes from images, and I'd like to see that option added to the dialogue that's displayed
when the app opens."*

**PLAN rulings D-F12-1…5** (baseline pin `04166f8`):

- **D-F12-1** — The empty-scene `Start a model` card shows a clearly labelled option (button) that
  opens the existing **Image to Lithophane** dialog (`Dialog::Lithophane`, current defaults). From
  there: `Cancel` → dialog closes, scene unchanged, card visible again; `Create` with a valid
  image → object added to the scene, dialog closes, start card disappears (scene no longer
  empty). No new dialog, no new command, no validation/behaviour change inside the lithophane
  dialog; `Modify ▸ Image to Lithophane…` unchanged.
- **D-F12-2 + `UX_DELTA.md` §1–§2 (normative)** — label **`Make a lithophane…`** (U+2026),
  tooltip **`Make a lithophane from an image (PNG)`** (hover only; accessible name = label);
  secondary button (RAISED 0x262b34 fill, 1 px BORDER stroke, `BUTTON_SIZE` text, radius 6,
  **176×32**), directly under `Import a model…` with a **6 px** gap, centred, **not** accent
  (teal `Import a model…` stays the single primary); row order logo → `Start a model` → hint →
  `Import a model…` → **`Make a lithophane…`** → `Add primitive` → 6 chips (one row) → formats
  last; card **440×264** at 1280×800 and **408×264** at 960×600 (was 220), anchor **46 %**
  unchanged; every row inside the inner content rect (card shrink 24/16) and the viewport, no
  overlap, single-line text; chips one row at 960×600; Tab order immediately after
  `Import a model…` and before `Box`; Enter/Space activates.
- **D-F12-3** — Right-sized verification: entry exists/labelled/a11y + tooltip, geometry of the
  entry and card at 1280×800 and 960×600, click opens the dialog from the card, Cancel returns to
  the card with the scene unchanged, Create makes an object and the card disappears, updated
  onboarding tests + dialog-driving tests; **no** unrelated feature regression sweep and **no**
  fix7/8/9/10/11 gates; hygiene checks stay.
- **D-F12-4** — App UI only (`crates/app/**`), no CLI/engine/kernel change, card visibility rule
  unchanged (`scene empty && dialog.is_none()`), no copy changes elsewhere.
- **D-F12-5** — Baseline before fix: UX captures the current card + contract numbers; tester adds
  `ui_fix18_*` cases that fail at baseline (negative proof) and pass at the fix pin.

**UX acceptance checks (`docs/phase3/ux.md` §16, 91–93):** 91 start card shows the entry and it
opens the dialog with defaults at both sizes (real pointer + a11y name/role/extents + OCR);
92 flow — Cancel returns to the card (scene unchanged, status `Cancelled. Scene unchanged.`,
Tab sane), Create with a valid PNG adds an object and the card disappears, invalid input shows an
inline error above the fixed footer with the card not visible behind the modal; 93 start-card
layout (440×264 / 408×264, 46 % anchor, row order, 176×32 secondary entry 6 px under Import,
inner containment, ≥ 8 px border margin, chips one row, Tab order, Enter/Space).

## 2. Baseline at `04166f8`

Pin: `git rev-parse 04166f8` = `04166f83687605ffaaa6973a42303f52d151b5d6` — release binaries
built from a clean `git archive 04166f8` tree (`baseline/pin.txt`):

| Binary | sha256 |
|---|---|
| `pin/fettle` | `bfe6e09ba7a9f5c93219f2af1f2f00a5d100d8c9b4f393be30675b2e8932d5ed` |
| `pin/fettle-app` | `018dd4edfe8d09ae9c9dd76d6de975d1fbb2e46c1d41cf1fb070132924de0c78` |
| baseline-src `fettle-ui-harness` (final 87-case source incl. the `ui_fix_p2_polish` pin update, `04166f8` app crates) | `bbb64b040d8f53fedab92b01a0aaddbd77ec5f929d3de2258b23ec93c07cf992` |

`baseline-src` = `git archive 04166f8` + the final `tools/verify/ui_harness` source + a symlink to
the generated `corpus/` tree (gitignored; the baseline harness run needs it — without it
`workflow`, `stress` and the repair-report fix17 states fail with "corpus missing").

### 2.1 Harness baseline at `04166f8` (`baseline/gate_negative_selftest/`)

**87 cases → 85 passed, 2 failed (the two new cases); 664/696 checks passed.** Failing cases:
**exactly `ui_fix18_start_card_lithophane_entry` and `ui_fix18_start_card_lithophane_flow`.**

| Case | Baseline | Detail |
|---|---|---|
| `ui_fix18_start_card_lithophane_entry` | **FAIL 6/24** | PASS (only): `card_visible_empty_scene` ×2, `existing_rows_labels_unchanged` ×2, `menu_path_unchanged_same_defaults` ×2. FAIL (18): `card_rect_…` ×2 (painted card **440×220 / 409×220**, contract 440×264 / 408×264), `entry_button_a11y_painted_single_line` ×2 (no `Make a lithophane…` Button node), `entry_secondary_176x32_single_primary` ×2, `entry_under_import_6px_above_add_primitive` ×2, `rows_inside_card_no_overlap_formats_last` ×2 (no entry row; formats line 2 px past the nominal inner rect — the 220 px card is full), `tooltip_hover_only_exact_copy` ×2, `tab_order_after_import` ×2 (Tab from Import goes to the `Box` chip), `keyboard_enter_and_space_activate` ×2, `click_entry_opens_lithophane_defaults` ×2 (nothing to click → no dialog) |
| `ui_fix18_start_card_lithophane_flow` | **FAIL 0/14** | No entry on the card: the click is a no-op, the dialog never opens from the card, so every flow check fails (card + entry absent, dialog absent, cancel/create/error/undo steps impossible) |

### 2.2 Gate negative self-test — `baseline/gate_negative_selftest/gate.json`

`phase3_fix12_gate.py --only harness` with the pinned `04166f8` binaries + baseline-src harness:

```
FAIL harness (355.79s) failed=['runner_exit_zero', 'all_cases_passed', 'all_checks_passed',
     'ui_fix18_start_card_lithophane_entry_passed', 'ui_fix18_start_card_lithophane_flow_passed']
GATE FAIL -> .../baseline/gate_negative_selftest/gate.json      (exit 1)
```

`cases_total_in_binary 87, cases_passed 85, cases_failed 2, checks_passed 664, checks_total 696,
failed_cases = [ui_fix18_start_card_lithophane_entry, ui_fix18_start_card_lithophane_flow]`.
The gate's own checks false only for the expected reasons (the run fails because of the two
fix18 cases). A first attempt without the corpus symlink additionally failed `workflow`, `stress`,
`deep_repair_offer` and the fix17 repair-report states (infrastructure, not the change) and was
discarded to scratch; the recorded run is the clean re-run.

### 2.3 Real-pointer baseline on `:20` — `baseline/ui/` (`real_pointer.json`, 4 shots + README)

**Card without a lithophane option** (finding **F12-1**), measured on the pinned `fettle-app`:

| | 1280×800 | 960×600 |
|---|---|---|
| card rect (window coords, inclusive 1 px border) | (401, 281)–(840, 500) = **440 × 220** | (256, 189)–(664, 408) = **409 × 220** (408 px card + 1 px stroke) |
| centre | (620.5, 390.5) — UX reference 620 / 390.5 | (460.0, 298.5) — UX reference 460 / 298.5 |
| `ACCENT` primary buttons in card | **1** — `Import a model…` 176×32 at (533,381) | **1** — 176×32 at (373,289) |
| `RAISED` secondary components in card | **6** — chip row, h 30, y 438 | **6** — chip row, h 30, y 346 |
| wide secondary button (entry candidate) | **none** | **none** |
| OCR text `lithoph` in card / `has_lithophane_button` | **no / false** | **no / false** |
| ink gaps card top / bottom (OCR) | 27 px / **10 px** | 27 px / **10 px** |

Card rows (OCR, window coords): `◆ Fettle` · `Start a model` · `Import a model or drop a file
here` · (`Import a model…` button fill) · `Add primitive` · chips `Box Cylinder Sphere Cone Torus
Wedge` (one row) · `STL · OBJ · PLY · 3MF · .fettle` (last). No row overlap; all rows and buttons
inside the card and viewport. The formats line sits 10 px above the border — no room for a 32 px
button + 6 px gap in the 220 px card without growing it (UX sets 264).

**Finding F12-1 (P2, owner request, baseline `04166f8`):** the empty-scene `Start a model` card
has **no lithophane entry** at either size; the only card actions are the teal `Import a model…`
primary and the six `Add primitive` chips, and the feature is reachable only via
`Modify ▸ Image to Lithophane…`.

**Existing dialog reference (baseline):** `Modify ▸ Image to Lithophane…` opens the 562×416 modal
at (359,192) / 960 (199,92); OCR reads `Image to Lithophane`, `Width (mm) 50`, `Height (mm) 50`,
`Min thickness (mm) 0.8`, `Max thickness (mm) 3.0`, `Resolution (mm) 0.5`, `Invert`, the hint
line and `Cancel`; fills: 1 `ACCENT` 88×32 footer primary, 1 `RAISED` 88×32 footer secondary
plus `Browse…` 75×30 — all inside the modal. Defaults match D-F12-1.

## 3. Harness cases `ui_fix18_*` (2 cases, 38 checks; harness 85 → 87)

`tools/verify/ui_harness/src/fix18.rs`, registered in `scenarios.rs` (`CASES` + dispatch) and
`lib.rs`. Measurements on the real widgets: painted `RectShape`s give the card frame
(`CARD_SCRIM` fill + 1 px `BORDER` stroke) and button fills (`ACCENT` primary, `RAISED`
secondary/chips); AccessKit `Button`/`Label` nodes give names and extents; painted text inside a
button rect proves the copy is actually visible on one line.

| Case | Checks | What it asserts (contract-derived) |
|---|---|---|
| `ui_fix18_start_card_lithophane_entry` | 24 (12 × 1280×800 / 960×600) | Empty scene + no dialog: card painted, `Start a model` present/painted; card **440×264** / **408×264** ±2, centre x = viewport centre ±2, centre y = viewport top + 0.46·h ±3, inside viewport; **existing rows/labels unchanged** (`Start a model`, hint, `Import a model…`, `Add primitive`, all 6 chips, formats line, `Fettle` — a11y + painted inside card); **Button-role node named exactly `Make a lithophane…`**, enabled, rect inside card + viewport, painted label inside its rect on **one line**; entry **176×32**, painted `RAISED` fill unclipped, **no accent** on the entry, exactly **one** `ACCENT` button fill in the card (`Import`), entry centred; entry **6 px below** Import (±1.5) and above `Add primitive`; **every row inside the inner content rect** (card shrunk 24×16, ±1), inside the viewport, **no two rows overlap**, order logo→…→formats, **formats last**, chips one row, **min margin to the card border ≥ 8 px**; **tooltip** `Make a lithophane from an image (PNG)` absent before hover, appears painted on hover, gone after moving away, and is **not** the button's a11y name; **Tab** from focused `Import a model…` moves focus to `Make a lithophane…`; focused entry + **Enter** opens the dialog, Cancel, focus + **Space** opens it again; **click** entry → `Dialog::Lithophane` with exact defaults (`""`, `50`, `50`, `0.8`, `3.0`, `0.5`, invert off, no error), dialog title present, modal frame painted, `Create` (ACCENT) and `Cancel` (RAISED) footer buttons inside the modal + painted + unclipped 32 px fills, **card not painted and its labels absent** under the dialog; Cancel → card back, then **`Modify ▸ Image to Lithophane…`** opens the same dialog with the same defaults. |
| `ui_fix18_start_card_lithophane_flow` | 14 (7 × 1280×800 / 960×600) | From the empty card: start state has card + entry, 0 objects, no dialog; click entry → dialog open with defaults + card not painted; **Cancel** → dialog closed, 0 objects, digest + undo depth unchanged, status exactly `Cancelled. Scene unchanged.`, card + entry painted again; click entry → **invalid image path** (`/nonexistent/fettle-fix12-missing.png`) + `Create` → dialog stays open with `error` = `Cannot read image "…": no such file…`, error painted inside the modal body, footer `Create`/`Cancel` inside the modal + painted + full unclipped 32 px fills, 0 objects, card hidden; **invalid thickness** (`Max thickness (mm)` `0.5`) + `Create` → error `Max thickness must be greater than min thickness.` painted in the modal, dialog open, 0 objects; restore `3.0`, valid 8×8 grey PNG + `Create` → dialog closes, exactly **1 object named `Lithophane 1`** (>1000 tris), status names it, **card gone** (frame + painted text + a11y label absent), `Lithophane 1` visible in the Objects panel; **Ctrl+Z** → empty scene, digest restored, **card + entry back**. |

Fixture: `fix6::f6_write_gray_png` (8×8 grayscale PNG written into the harness work dir; no new
dependency). Deterministic, no owner files, scratch under the harness work dir.

**Deliberate harness pin update (`fix12.rs` → `ui_fix_p2_polish`,
check `f12_p2_onboarding_card_408px_centred_at_960x600`).** That pre-existing case pinned the
onboarding card height at **220 px** at 960×600 (`(height − 220).abs() <= 2`, painted-rect filter
≤ 240 px). D-F12-2 changes the card height to **264**, so the pin was stale: the first after-gate
run failed only this case (3/4, the single check above). The case now pins **width 408 ±2 +
centring** (what its name says) and accepts the card-height band 200–280; the **height pin
(264 ±2)** lives in `ui_fix18_start_card_lithophane_entry` (`f18_…_card_rect_440x264_or_408x264_46pct`,
which fails at baseline with 220 and passes at the fix). Baseline negative self-test and after gate
were both re-run with the same final harness source; no other case pinned the old card height.

## 4. Gate `tools/verify/phase3_fix12_gate.py`

Right-sized per D-F12-3 (model on `phase3_fix11_gate.py`): `harness` = full `fettle-ui-harness`
suite with **`EXPECTED_HARNESS_CASES = 87`**, asserting both `ui_fix18_*` cases pass and all 38
key checks are present and true, no timeouts; `checks` = `fmt`, `clippy --workspace
--all-targets -D warnings`, `layers`, `license`, SPDX, docs 27/27, `cargo test --workspace`,
static audit. `EXPECTED_HARNESS_CASES` updated 85 → 87 in `phase3_fix8/9/10/11_gate.py` only; no
fix7/8/9/10/11 gate was run for this change. Negative self-test: `--only harness` against the
pinned `04166f8` baseline-src **fails with exactly the two `ui_fix18_*` cases failing** (§2.2).

## 5. After-fix verification at code pin `414f567` — verdict **PASS** (F12-1 closed)

Code pin `414f567a97f1b2e0150832e8691a5b530b503654` (`fix(app): add lithophane entry to start
card (DR12-T2)`; `crates/` clean at the pin — docs HEAD `40d4b3a` at build time). Binaries
(`after/pin.txt`; `crates/app/build.rs` embeds the git SHA, so the app hash changes with any
docs commit — the pinned copies in scratch `after_pin/` are the verified artifacts):

| Binary | sha256 |
|---|---|
| `after_pin/fettle` | `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` |
| `after_pin/fettle-app` | `450dbaa763ea759e522b314db92bb9b92eb1265653126db0d9c5a3275d8a1d91` |
| `tools/verify/ui_harness/.../fettle-ui-harness` (87 cases) | `37f24c45a91b6215b4c4657cfbf9c9338db005214c79a83898cebc9d54f41b13` |

### 5.1 Gate at `414f567` → **GATE PASS** (`after/gate.json`, 11:45:29→11:54:04)

| Step | Result | Measured |
|---|---|---|
| `harness` | **PASS** (376.42 s) | **87/87 cases, 696/696 checks, 0 failed, 0 timeouts**; `ui_fix18_start_card_lithophane_entry` **24/24**, `ui_fix18_start_card_lithophane_flow` **14/14** (= **38/38** fix18 checks, 6/38 at baseline); all 85 prior cases pass (incl. `ui_fix_p2_polish` 4/4 with the updated pin, `ui_fix17_*` 5 cases, `ui_fix_onboarding_card`, `ui_t8_dialogs`, `ui_fix13_cancel_repair`, `ui_fix14_*`, `ui_fix15_*`, `ui_fix16_*`) |
| `checks` | **PASS** (137.1 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **101 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **315 passed / 0 failed / 0 ignored** ✓ (62 test-result lines over 55 test binaries + 7 doc-test suites, incl. `tests/ui_fix18_onboarding_lithophane.rs`, updated `tests/ui_shell.rs`, `tests/ui_fix17_dialog_footers.rs`), static audit ✓ |

### 5.2 Harness detail at `414f567` (measured, a11y/painted; window coords)

| Measured | 1280×800 | 960×600 |
|---|---|---|
| painted card (`CARD_SCRIM` + 1 px `BORDER`) | (400.5, 259.4)–(840.5, 523.4) = **440 × 264** | (256.0, 167.4)–(665.0, 431.4) = **409 × 264** (408 + stroke) |
| card centre / viewport centre x | 620.5 / 620.5 | 460.5 / 460.5 |
| card centre y vs `vp.top + 0.46·h` | 391.38 / 391.38 | 299.38 / 299.38 |
| card inside viewport, rows inside inner rect, overlaps | yes; all inside 392×232 inner; none | yes; all inside 360×232 inner; none |
| min row margin to card border | **20.0 px** | **20.0 px** |
| `Import a model…` Button | (532.5, 359.4)–(708.5, 391.4) **176×32**, ACCENT fill | (372.5, 267.4)–(548.5, 299.4) **176×32**, ACCENT |
| **`Make a lithophane…` Button** | (532.5, 397.4)–(708.5, 429.4) **176×32**, RAISED fill, unclipped | (372.5, 305.4)–(548.5, 337.4) **176×32**, RAISED |
| gap Import → entry | **6.0 px**, entry centred (620.5 = viewport centre) | **6.0 px**, centred (460.5) |
| accent fills in card / secondary fills | **1** (Import) / 7 (entry + 6 chips) | 1 / 7 |
| rows (a11y tops) | logo 283.9 · title 311.4 · hint 337.4 · Import 359.4 · **entry 397.4** · `Add primitive` 435.4 · chips 454.4–484.4 (one row) · formats last | logo 191.9 · title 219.4 · hint 245.4 · Import 267.4 · **entry 305.4** · Add 343.4 · chips 362.4–392.4 · formats last |
| tooltip (hover, pointer at rest) | painted **`Make a lithophane from an image (PNG)`**, absent before hover, gone after moving away; not the a11y name | same |
| Tab | focus `Import a model…` → Tab → **`Make a lithophane…`** | same |
| Enter / Space on focused entry | each opens `Dialog::Lithophane` with `image ""`, `50 / 50 / 0.8 / 3.0 / 0.5`, invert off, no error | same |
| click entry | dialog title `Image to Lithophane`; modal 562×416; footer `Create` ACCENT / `Cancel` RAISED inside + painted + unclipped 32 px; card unpainted + labels absent; `Modify ▸ Image to Lithophane…` opens the same defaults afterwards | same (modal 562×416 at 199,92) |

Flow (`ui_fix18_start_card_lithophane_flow`, both sizes): Cancel → 0 objects, digest unchanged,
undo depth 0, status exactly `Cancelled. Scene unchanged.`, card + entry painted again · invalid
image `/nonexistent/fettle-fix12-missing.png` → dialog stays open, `error` = `Cannot read image
"/nonexistent/fettle-fix12-missing.png": no such file. Check the path and try again.`, painted in
the modal, footer `Create` 88×32 / `Cancel` 88×32 inside + painted + `fill_full`, 0 objects, card
hidden · `Max thickness (mm)` `0.5` → `Max thickness must be greater than min thickness.`
painted, dialog open, 0 objects · valid 8×8 PNG + `Create` → dialog closes, exactly **1 object
`Lithophane 1`** (39,996 tris), status `Lithophane "Lithophane 1" from … — 50 × 50 mm, thickness
0.8–3.0 mm, 100 × 100 grid.`, **card gone** (frame, painted text and a11y label), Objects panel
shows `Lithophane 1` · Ctrl+Z → empty scene, digest restored, **card + entry back**.

### 5.3 Real-pointer after on `:20` — `after/ui/` (14 shots + `real_pointer.json` + README)

| Step | 1280×800 | 960×600 |
|---|---|---|
| start card | **440×264** at (401,259)–(840,522), centre (620.5, 390.5) = UX contract rect; 1 accent + **7** secondary fills (entry + 6 chips) | **409×264** at (256,167)–(664,430), centre (460.0, 298.5); 1 accent + 7 secondary |
| `Make a lithophane…` fill | **(533,397)–(708,428) = 176×32**, 6 px under Import (533,359)–(708,390); OCR row `Make a lithophane....` at (563.5,407)–(677,419) | **(373,305)–(548,336) = 176×32**, 6 px under Import (373,267)–(548,298); OCR row at (403.5,315)–(517,327) |
| card rows / gaps | logo 286–298 · title 312–332 · hint 339–353 · Import 367–383 · **entry 407–419** · Add primitive 437–448 · chips 463–475.5 · formats 490–506 (last); top/bottom ink gaps 27 / 16 px; no overlap; all inside card | same shifted −92 px; top/bottom gaps 27 / 16 px |
| tooltip (hover) | OCR **`Make a lithophane from an image (PNG)`** (`1280x800_entry_tooltip.png`) | same (`960x600_entry_tooltip.png`) |
| click entry → dialog | modal (359,192)–(920,607) **562×416**, 1 accent + 2 raised fills inside; OCR `Image to Lithophane`, `Width (mm) 50`, `Height (mm) 50`, `Min thickness (mm) 0.8`, `Max thickness (mm) 3.0`, `Resolution (mm) 0.5`, `Invert`, hint, `Cancel`; card not painted | modal (199,92)–(760,507) **562×416**, same OCR |
| Cancel | modal gone, start card back (`Start a model` + `Make a lithophane…` present) | same |
| entry → typed `litho_gray8.png` → Create | dialog closed, **card gone**; `Objects (1)` + **`Lithophane 1`**; status `Lithophane "Lithophane 1" from litho_gray8.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.`, `Repair: "Lithophane 1" — watertight`, **39,996 tris · 1 objects** (vision cross-check on the shot: no card, plate on bed, Properties 39,996 tris) | same: dialog closed, card gone, `Objects (1)` + `Lithophane 1`, `39,996 tris · 1 objects` |
| bad path `/nonexistent/missing-lithophane.png` → Create | dialog stays open (562×416, accent 1, raised 2 — `Browse…` + `Cancel`, all inside modal); inline error painted: `Cannot read image "/nonexistent/missing-lithophane.png": no such file. Check the path and try again.`; card not painted | same error, footer inside modal |

Note: OCR of the dialog's `Image file` field at 2× misreads one letter of the typed bad path
(`lichophane`) while the inline error line reads `missing-lithophane.png` exactly; the harness
verifies the exact typed values/errors via AccessKit + state.

### 5.4 Acceptance matrix (UX checks 91–93)

| Check | Evidence at `414f567` | Result |
|---|---|---|
| **91** — start card shows the entry, opens the dialog with defaults at both sizes | harness entry case 24/24 (Button `Make a lithophane…`, 176×32 RAISED, 6 px under Import, tooltip exact hover-only, a11y name = label, Tab order, dialog defaults `""/50/50/0.8/3.0/0.5`, invert off; `Modify ▸ Image to Lithophane…` unchanged); real pointer: card 440×264 / 408×264, entry fill 176×32 at both sizes, tooltip OCR exact, dialog OCR defaults, footer inside modal | **PASS** |
| **92** — Cancel returns to the card; Create adds an object and the card disappears; invalid input inline error above fixed footer, card hidden | harness flow case 14/14 (Cancel → 0 objects, status `Cancelled. Scene unchanged.`, card + entry back; invalid image and invalid thickness → inline error painted, dialog open, footer Create/Cancel inside + painted + unclipped; valid PNG → `Lithophane 1` 39,996 tris, card gone from frame/text/a11y, Objects panel row; undo → card back); real pointer full flow at both sizes incl. error dialog | **PASS** |
| **93** — start-card layout | harness: 440×264 / 408×264 ±2, centre x = viewport centre, 46 % anchor, row order logo→…→formats last, entry 6 px under Import, every row inside inner rect, min margin 20.0 px, no overlap, chips one row, Tab order, Enter/Space; real pointer: card rects match UX contract, 6 px gap, rows inside card, no overlap | **PASS** |

## 6. Findings

| ID | Severity | Summary | Status |
|---|---|---|---|
| **F12-1** | P2 (owner request) | Empty-scene **Start a model** card has no lithophane entry: no `Make a lithophane…` button, no lithophane label in the card; only `Import a model…`, six chips, formats line; feature reachable only via `Modify ▸ Image to Lithophane…` | **CLOSED at `414f567`** — fixed and verified (card 440×264 / 408×264, `Make a lithophane…` 176×32 secondary 6 px under Import, tooltip, Tab/Enter/Space; click → dialog defaults; Cancel → card back; invalid image/thickness inline error with footer inside modal; PNG Create → `Lithophane 1`, card gone; undo → card back; harness 38/38 + real pointer both sizes) |

Tooling notes (tester-owned, no product impact): (1) `ui_fix_p2_polish` /
`f12_p2_onboarding_card_408px_centred_at_960x600` carried the old 220 px card-height pin; updated
for D-F12-2 (width + centring pin kept, height pin moved to `ui_fix18_*`) — see §3; caught by the
first after-gate run, both baseline and after runs repeated with the final harness.
(2) `crates/app/build.rs` embeds the git SHA, so `fettle-app` hashes differ across docs-only HEAD
moves; the verified binaries are the pinned copies in `after/pin.txt`.
(3) `baseline-src` needs the gitignored `corpus/` tree symlinked for the full harness at baseline.

## 7. Verdict

**PASS at code pin `414f567`.** The owner request is satisfied: the empty-scene "Start a model"
card shows `Make a lithophane…` (secondary, 176×32, 6 px under `Import a model…`, tooltip
`Make a lithophane from an image (PNG)`) at 1280×800 and 960×600; clicking it opens the existing
`Image to Lithophane` dialog with unchanged defaults; `Cancel` returns to the card with the
scene unchanged; a valid PNG + `Create` adds `Lithophane 1` and the card disappears; invalid
input shows the inline error above the fixed footer; `Modify ▸ Image to Lithophane…` is unchanged.
F12-1 closed. Gate **PASS** (87/87 harness cases, 696/696 checks, 315/315 workspace tests, docs
27/27, SPDX 101/0 missing). **0 open findings (P0–P3), 0 skipped, nothing NOT RUN.** Right-sized
per D-F12-3: no fix7/8/9/10/11 gates were run; no unrelated feature sweeps beyond the full
harness's existing cases.
