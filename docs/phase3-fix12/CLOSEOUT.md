# Phase 3.8-fix 5 (phase3-fix12) — close-out: lithophane on the Start a model card

**Owner request (screenshot `new-sea-iron.png`, the "Start a model" card):** "We support making lithophanes from images, and I'd like to see that option added to the dialogue that's displayed when the app opens." **Code pin:** `414f567` (`fix(app): add lithophane entry to start card (DR12-T2)`). **Baseline:** `04166f8`. **Review HEAD:** `dde53ca` (docs/tools only above the pin; `git diff 414f567 HEAD -- crates` empty). **Status:** PASS — 0 open P0/P1/P2.

## What was wrong (baseline `04166f8`)

- The empty-scene **Start a model** card was `440×220` (409×220 inclusive at 960×600) and offered only the teal `Import a model…` primary, the six `Add primitive` chips and the formats line — **no lithophane entry** at either size (a11y/OCR search for `lithophan`: 0). The feature existed only under `Modify ▸ Image to Lithophane…`.
- Findings: **F12-1 (P2, owner request, tester)** and **UX-12-1 (P2, owner request, UX)**. Baseline proof: harness `ui_fix18_*` **6/38 checks**; gate negative self-test **GATE FAIL 87 cases → 85 pass / 2 fail** (exactly the two fix18 cases), **664/696 checks**; real pointer card 440×220 / 409×220.

## What changed for users

- **`Make a lithophane…` on the start card.** A secondary button labelled **`Make a lithophane…`** now sits directly under `Import a model…` (176×32, RAISED style, 6 px gap, centred; tooltip `Make a lithophane from an image (PNG)`, hover only; accessible name = the label; Tab order `Import a model…` → `Make a lithophane…` → `Box`; Enter/Space activates). The teal `Import a model…` stays the only primary action.
- **Opens the existing Image to Lithophane dialog from the empty scene.** Clicking it opens `Image to Lithophane` with the same defaults as `Modify ▸ Image to Lithophane…` (empty `Image file`, Width 50 mm, Height 50 mm, Min thickness 0.8 mm, Max thickness 3.0 mm, Resolution 0.5 mm, Invert off, footer `Create`/`Cancel`). No new dialog, command or validation; the card is not painted behind the modal (it hides while a dialog is open).
- **Flow outcomes.** `Cancel` or Esc closes the dialog and returns to the card with the scene unchanged and status `Cancelled. Scene unchanged.`; `Create` with a valid PNG adds the lithophane object (e.g. `Lithophane 1`, 39,996 tris for an 8×8 PNG), closes the dialog and the card disappears because the scene is no longer empty (Undo removes the object and brings the card back); invalid input (missing image, thickness out of order) shows the dialog's inline error in the body above the pinned footer, dialog stays open and the card stays hidden.
- **Card layout.** The card grew from `440×220` to **`440×264`** (`408×264` geometric / 409 inclusive at the 960×600 minimum) to fit the new row; horizontal centring, the 46 % vertical anchor, the 8 px radius scrim card and every existing row/label/chip/tooltip/formats line are unchanged (chips stay one row, formats last, rows ≥ 19 px from the border).
- **Unchanged:** `Modify ▸ Image to Lithophane…` (same dialog/defaults), all other dialogs (fix11 fixed footers), start-card visibility rule (empty scene + no dialog), card copy elsewhere, CLI and engine.

## Scope / what did NOT change

- **App UI only** (D-F12-4): `crates/app/src/lib.rs` start-card entry/layout, `LithophaneDlg::default()` shared with the Modify path, widget tests. No CLI/engine/kernel changes (`fettle` binary sha256 `4dcdd7e0…` unchanged); no new dialog, command, shortcut or copy changes elsewhere; no file special-casing.
- **Right-sized verification (D-F12-3, owner steer):** no fix7/fix8/fix9/fix10/fix11 feature regression gates were run (their gate scripts only got the expected harness count `85 → 87`); executed fix12 gate (full harness incl. all dialog-driving UI cases + hygiene checks), negative self-test at `04166f8`, real-pointer `:20` baseline/after captures.

## Verification summary (baseline `04166f8` → after `414f567`)

| Item | Baseline `04166f8` | After `414f567` |
|---|---|---|
| Harness `ui_fix18_*` | 6/38 checks (entry 6/24, flow 0/14) | **38/38** (entry **24/24**, flow **14/14**) |
| Gate | negative self-test GATE FAIL — 87 cases: 85 pass / 2 fail (exactly the two fix18 cases), 664/696 checks | **GATE PASS** — harness **87/87 cases, 696/696 checks**, 0 failed, 0 timeouts (376.42 s); checks PASS (137.1 s): fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **101 files / 0 missing**, docs **27/27**, `cargo test --workspace` **315 passed / 0 failed / 0 ignored**, static audit ✓ |
| Real pointer `:20` | baseline card 440×220 / 409×220, no entry (4 shots) | **14 tester shots** + **17 UX `r2-*.png`**: card 440×264 at (401,259)–(840,522) / 409×264 inclusive at (256,167)–(664,430), entry 176×32 6 px under Import at both sizes, tooltip OCR exact, dialog 562×416 defaults, Cancel → card back, PNG Create → `Lithophane 1` card gone, undo → card back, bad path → inline error above footer with card hidden |
| UX R2 (real pointer, `:20`) | UX-12-1 P2 open | **checks 91, 92, 93 PASS** at `414f567` (`fettle-app` sha256 `450dbaa7…` = tester pin); **UX-12-1 CLOSED**; no new findings; **0 open P0/P1/P2** |

- Harness detail: card 440×264 ±2, centre x = viewport centre, centre y = 46 % anchor, entry 176×32 RAISED with 0 accent px (only `Import a model…` teal), 6 px gap, min row margin **20.0 px**, rows inside inner 392×232 / 360×232, chips one row, Tab/Enter/Space, click → dialog defaults `""/50/50/0.8/3.0/0.5` invert off, Cancel status `Cancelled. Scene unchanged.`, valid PNG → `Lithophane 1` (39,996 tris), undo restores card; `Modify` path identical defaults.
- One existing harness pin was updated deliberately (D-F12-2): `ui_fix_p2_polish` / `f12_p2_onboarding_card_408px_centred_at_960x600` previously pinned the onboarding card **height 220 ±2** (painted-rect filter ≤ 240 px); it now pins **width 408 ±2 + centring** (what its name says) and accepts the height band 200–280, with the height pin **264 ±2** moved into `ui_fix18_start_card_lithophane_entry` (fails at baseline with 220, passes at the fix). First after-gate run caught it (only that case failed, 3/4); both baseline negative self-test and after gate were re-run with the same final harness.

## Findings closed

- **F12-1 (P2, tester):** empty start card had no lithophane entry — feature reachable only via `Modify ▸ Image to Lithophane…` → **CLOSED at `414f567`** (harness 38/38, gate PASS, real-pointer 14 shots).
- **UX-12-1 (P2, UX):** same baseline request finding on `:20` at both sizes → **CLOSED at `414f567`** (checks 91–93 PASS, 17 `r2-*.png`, no new findings).
- **Pin-update note (deliberate, reported):** see above — old onboarding 220 px height pin updated per D-F12-2, no other case pinned the old height.
- Tooling notes (tester/UX-owned, no product impact): `crates/app/build.rs` embeds the git SHA, so `fettle-app` hashes differ across docs-only HEAD moves (verified artifacts pinned in `after/pin.txt`); the baseline-src harness needs the gitignored `corpus/` tree symlinked for the full suite; one-shot `xdotool ctrl+z` chord did not register on `:20` (held keydown works; shortcut wired and harness-verifies Ctrl+Z).

## Rulings D-F12-1…5 (in `PLAN.md`; this phase has no separate RULINGS.md)

- **D-F12-1:** the empty-scene `Start a model` card shows a clearly labelled option that opens the existing **Image to Lithophane** dialog with its current defaults; Cancel → card visible, scene unchanged; Create with a valid image → object added, dialog closes, card disappears; no new dialog/command/validation; `Modify ▸ Image to Lithophane…` unchanged.
- **D-F12-2:** label/layout by UX — `Make a lithophane…` (from-an-image wording), tooltip `Make a lithophane from an image (PNG)`, secondary style under the teal `Import a model…`; existing labels/copy unchanged; card may grow in height (re-measured, rows inside card/viewport, no clipping/overlap, centring and 46 % anchor unchanged, formats last); chips stay one row.
- **D-F12-3:** right-sized verification (owner steer) — entry exists/labelled/a11y/tooltip, geometry at 1280×800 and 960×600, click opens the dialog from the card, Cancel returns unchanged, Create adds an object and removes the card, updated onboarding + affected dialog tests; **no** unrelated feature regression sweep or fix7/8/9/10/11 gates; hygiene checks stay.
- **D-F12-4:** scope is app UI only (`crates/app/**` start-card entry/layout + tests); no CLI/engine/kernel changes, no copy changes elsewhere, start-card visibility rule and other dialogs unchanged.
- **D-F12-5:** baseline before fix — UX captures the current card at both sizes + contract numbers; tester adds `ui_fix18_*` cases failing at baseline (negative proof) and passing at the fix pin.

## Files touched

- **Code (`414f567`, 3 files, +515/−14):** `crates/app/src/lib.rs` (`LithophaneDlg` shared `Default`; start-card `Make a lithophane…` secondary button under `Import a model…`; `ONBOARDING_CARD_W/H` with height 264); `crates/app/tests/ui_shell.rs` (label list includes the new button); new `crates/app/tests/ui_fix18_onboarding_lithophane.rs` (3 widget tests: layout, a11y/tooltip/keyboard, full flow).
- **Verification tooling:** `tools/verify/ui_harness/src/{fix18.rs,fix12.rs,scenarios.rs,lib.rs}` (2 `ui_fix18_*` cases, 38 checks; onboarding pin update), `tools/verify/phase3_fix12_gate.py` (87-case expectation; `phase3_fix8/9/10/11_gate.py` counts 85 → 87 only), `tools/verify/phase3_fix12_real_pointer.py`; evidence `tools/verify/results/phase3-fix12/{baseline,after}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (Getting started first-launch card description + Image to Lithophane bullet cross-reference), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Added entry, this `CLOSEOUT.md`; `docs/phase3/ux.md` §3 start-card spec + §16 checks **91–93**; [`UX_DELTA.md`](UX_DELTA.md), [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md), [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix12/shots/` (5 r1 + 17 r2 PNGs).

## Where things live / evidence

- Contract: [`UX_DELTA.md`](UX_DELTA.md) §1–§6; normative checks `docs/phase3/ux.md` §3 + §16 **91–93**; baseline [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) (UX-12-1, card 220 px, no entry); after [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md) (PASS at `414f567`, checks 91–93).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) §2 baseline (harness 6/38, gate 85/87, 664/696, real pointer), §3 harness cases + pin update, §4 gate, §5 after (gate PASS 87/87, 696/696, 315 tests, docs 27/27, SPDX 101/0), §6 findings, §7 verdict.
- Plan/log: [`PLAN.md`](PLAN.md) (scope, D-F12-1…5, DoD), [`TEAM_LOG.md`](TEAM_LOG.md).
- Evidence: `tools/verify/results/phase3-fix12/{baseline,after}/`, screenshots `docs/phase3-fix12/shots/{r1,r2}-*.png`, gate `tools/verify/phase3_fix12_gate.py`, real-pointer script `tools/verify/phase3_fix12_real_pointer.py`.

## Follow-ups

- **None new.** Previously queued repair-quality items remain queued and untouched by this phase: Branch A indexed self-intersection check on >50,000-triangle meshes, repair cavity flip (DR9-F1), repair-added intersecting pairs (DR9-F2).
- Observations (non-blocking): the 960×600 card measures 409 px inclusive (408 geometric + stroke rounding, contract ±2); the start card still hides while any dialog is open and returns after Cancel; `Make a lithophane…` adds no keyboard shortcut beyond Tab/Enter/Space (same as other card actions).

## Status

**PASS** — phase3-fix12 verified and UX-reviewed at code pin `414f567`, **0 open P0/P1/P2**; the owner request is satisfied (`Make a lithophane…` on the empty-scene Start a model card opens the existing Image to Lithophane dialog, Cancel returns to the card, Create adds a lithophane and dismisses the card). Coordinator final gate and `docs/phase3-fix12/STATUS.md` remain.
