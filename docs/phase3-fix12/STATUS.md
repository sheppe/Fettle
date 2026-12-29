# Phase 3.8-fix 5 (phase3-fix12) — STATUS

**Verdict: PASS** — code pin **`414f567`** (`crates/` unchanged above it), head `381b8a1`, **0 open P0/P1/P2**, working tree clean.

## Owner request → outcome

Owner: "We support making lithophanes from images, and I'd like to see that option added to the dialogue that's displayed when the app opens." (`new-sea-iron.png` — the Start a model card).

**What changed:** the empty-scene **Start a model** card now has a secondary button **`Make a lithophane…`** directly under the teal `Import a model…` (176×32, secondary style, 6 px gap; tooltip "Make a lithophane from an image (PNG)"; `Import a model…` stays the only primary). It opens the existing **Image to Lithophane** dialog from the start screen with the same defaults as `Modify ▸ Image to Lithophane…` (one shared `LithophaneDlg::default()`: 50 × 50 mm, 0.8–3.0 mm, 0.5 mm resolution, Invert off, empty image). The card is not painted while a dialog is open. `Cancel`/`Esc` → card back, scene unchanged (`Cancelled. Scene unchanged.`); `Create` with a valid PNG → lithophane object added (`Lithophane 1`), dialog closes, card gone; Undo → card returns; invalid path/thickness → inline body error above the fixed footer (fix11 chrome). Keyboard: Tab goes `Import a model…` → entry → primitive chips; Enter/Space activates; accessible name = label. The card grew **440×220 → 440×264** (408×264 at the 960×600 minimum window) to fit the row, same centring and 46 % anchor; all other card rows/labels and the formats line unchanged. No changes to the lithophane dialog, the Modify menu, other dialogs, CLI or engine.

## Verification at `414f567` (independent)

| Stage | Result |
|---|---|
| Baseline `04166f8` | real pointer: card 440×220 / 409×220 with 1 teal `Import` + 6 chips, **no lithophane entry** — finding UX-12-1 / F12-1; harness `ui_fix18_*` **6/38 checks**; gate negative self-test FAIL — 87 cases → 85 pass / **only the two fix18 cases fail** (664/696) |
| Tester after (`f07cff9`) | **GATE PASS** — harness **87/87 cases, 696/696 checks**, 0 failures/timeouts (`ui_fix18_start_card_lithophane_entry` 24/24, `…_flow` 14/14); checks PASS — fmt, clippy `-D warnings`, layers, license, SPDX **101/0**, docs 27/27, workspace **315 passed / 0 failed / 0 ignored**; harness: card 440×264 / 409×264, entry Button 176×32 6.0 px under Import, min row margin 20.0, tooltip hover-only, Tab order, Enter/Space, Cancel → card back 0 objects, invalid PNG/thickness inline errors with footer inside + 32 px fills, 8×8 PNG → `Lithophane 1` (39,996 tris) card gone, undo → card back; real pointer `:20` **14 shots**: contract rects, tooltip OCR, dialog 562×416 defaults, Cancel, typed PNG Create → Objects (1) `Lithophane 1`, bad path inline error |
| UX R2 (`a52b3ba`) | **PASS** — checks **91, 92, 93 PASS** on `:20` real pointer (17 `r2-*.png`): Button role + name = label, raised fill 32/32, **zero accent px** (only Import teal), tooltip exact, focus ring, Tab/Enter/Space; dialog defaults OCR, card unpainted; Cancel/Esc → card back; PNG Create → `Lithophane 1`, 100 × 100 grid, card gone; Undo → card back; invalid path error 34 px above button row with footer inside; card 440×264 / 409×264 at viewport centre, 46 % anchor; resize back OK. **UX-12-1 CLOSED** |
| Findings | **F12-1 / UX-12-1 closed; 0 open P0/P1/P2**. One deliberate test-pin update: the old 220 px onboarding-height assertion moved into `ui_fix18_*` as 264 ± 2; width 408 + centring still pinned |
| Scope discipline | **D-F12-3 right-sized verification** — no fix7/8/9/10/11 regression gates, no unrelated feature sweeps (sibling gate scripts: expected harness count 85 → 87 only); dialog-driving + onboarding widget tests included |

## Rulings (`PLAN.md`)

D-F12-1 start-card entry opens the existing lithophane dialog with current defaults; Cancel/Create semantics · D-F12-2 label/layout by UX (option A `Make a lithophane…`, card 264 px, 46 % anchor) · D-F12-3 right-sized verification · D-F12-4 app UI only (no CLI/engine changes) · D-F12-5 baseline before fix.

## Key files

- Code: `crates/app/src/lib.rs` (`LithophaneDlg` shared `Default`, start-card button, `ONBOARDING_CARD_W/H` = 440/264), `crates/app/tests/ui_shell.rs`, `crates/app/tests/ui_fix18_onboarding_lithophane.rs` (3 tests).
- Verification: `tools/verify/ui_harness/src/fix18.rs` (2 cases, 38 checks), `tools/verify/phase3_fix12_gate.py` (87 cases), `tools/verify/phase3_fix12_real_pointer.py`, `tools/verify/results/phase3-fix12/{baseline,after}/`, `docs/phase3-fix12/VERIFICATION.md`.
- UX: `docs/phase3-fix12/{UX_DELTA,UX_R1_REVIEW,UX_R2_REVIEW}.md`, `shots/r1-card-*.png` + 17 `r2-*.png`, `docs/phase3/ux.md` §3 start-card spec + §16 checks 91–93.
- Docs: `docs/phase3-fix12/{PLAN,TEAM_LOG,CLOSEOUT,STATUS}.md`, `CHANGELOG.md`, `docs/user-guide.md`.
- Binaries at pin: fettle `4dcdd7e0…` (unchanged), fettle-app `450dbaa7…`, harness `37f24c45…` (87 cases).

## Coordinator final gate (settled tree, docs above `414f567`; `git diff 414f567 HEAD -- crates` empty)

`cargo fmt --all --check` OK · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **315 passed / 0 failed / 0 ignored** (62 suites) · SPDX **101/101** · `cargo xtask layers` OK (10 core crates, no UI) · `check_docs.py` **27/27**.
