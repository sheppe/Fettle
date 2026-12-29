# Phase 3.8-fix 4 (phase3-fix11) — STATUS

**Verdict: PASS** — code pin **`2e6eb44`** (`8eb13f7` + `2e6eb44`; `crates/` unchanged above it), head `ae1d62a`, **0 open P0/P1/P2**, working tree clean.

## Owner report → outcome

Owner: "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons" (`gate-garden-shell.png`, Import STL — units; the capture itself intact → state/size dependent). Owner steer: right-sized verification for a layout-only change (D-F11-6).

**Root cause at baseline `40e4a01`:** every dialog except Keyboard shortcuts and Repair report drew its action row **inside the dialog's vertical ScrollArea**, whose viewport was 4–9 px shorter than its content. Painted primary-button fill was **28/32 px in 10 of 12 dialogs at both 1280×800 and 960×600** (Simplify 26/32), the Export watertight-warning 3-button row scrolled with the body, Export empty-scope buttons sat **9 px below the modal border** (stale height when the scene emptied with the dialog open), Emboss's long-font error at 960×600 scrolled the action row **23 px below the modal / unpainted**, and inline errors in Cut, Cut Custom, Lithophane and Export were drawn **below** the buttons and clipped 4 px. Keyboard shortcuts + Repair report (footers already outside) passed 32/32.

**Fix (`crates/app/src/lib.rs`, `crates/app/tests/ui_fix17_dialog_footers.rs`):**
- **Fixed footer for every dialog** — header · scrollable body · action row outside the scroll (Import, Export normal/warning/empty, Cut axis/Custom, Hollow, Simplify, Emboss, Lithophane, About, Preferences, Keyboard shortcuts, Repair report incl. deep offer, Save changes); errors and warning banners are body content **above** the footer.
- **Height policy** — modal outer cap = window height − 24 px (576 @ 960×600, 776 @ 1280×800, 876 @ 1440×900), chrome 148, body max 428 / 628 / 728; content-sized below the cap, only the body scrolls beyond; buttons 16 px above the modal bottom and 16 px from the right edge (stroke inclusive).
- **No stale/first-frame geometry** — `dialog_layout_key` covers viewport width+height and content drivers (error strings, Repair items/deep offer, Cut plane, Simplify mode/tris, Export scope/error/browse + scene state, Preferences preset); Export `Save to` min-height workaround removed.
- **Unchanged** — copy, field order/types, validation wording, button labels/order/styling, dialog widths 480/520/560, keyboard, CLI/engine.

## Verification at `2e6eb44` (independent)

| Check | Result |
|---|---|
| Baseline `40e4a01` | harness `ui_fix17_*` **0/5 cases, 19/67 checks**; gate negative self-test **GATE FAIL 80/85 cases, only the 5 fix17 cases fail** (610/658); real pointer **26/30 dialog-size captures clipped**; UX baseline **FAIL, UX-11-1 (P1)** with 28-row per-dialog×size table + error-line/scroll/resize/first-frame notes |
| Tester after | **GATE PASS** — harness **85/85 cases, 658/658 checks, 0 skipped, 0 timeouts** (fix17 **67/67**); fmt, clippy `-D warnings`, layers, license, SPDX **100/100**, docs **27/27**, workspace **312 passed / 0 failed / 0 ignored**; real pointer **30/30 PASS** full 32 px fill (baseline 26/30 clipped), bottom gap 16, tall Emboss error @960 modal 562×577 = V−24 with footer rects identical across scroll, resize 1280→960→1280 re-centres, Export empty-scope gap fixed |
| UX R2 (`a7f76e3`) | **PASS** — checks **87, 88, 89, 90 PASS** on `:20` real pointer (48 scans 32/32 fill, gap 15; modal 562×576, scrollbar 8×428, 10 wheel notches leave modal+footer identical; errors/banners above footer; first painted frame final 334/402/164, after-error 421/353; resize settles next frame; 0 px variance over 5 frames); `Save to` row + Enter/Esc regression eyes-on pass |
| Findings | **F11-1 (P1) closed; UX-11-1 closed; T-13 (P3, tester helper height bound 720→900) closed; 0 open** |
| Scope discipline | **D-F11-6 honoured** — fix7/8/9/10 feature regression gates NOT re-run (only harness expected count 80→85 in their scripts); dialog-driving UI tests stayed in (`ui_fix8_t8_dialogs`, `ui_fix13_cancel_repair`, `ui_fix14_*`, `ui_fix15_*`, `ui_fix16_*`, new `ui_fix17_dialog_footers`) |
| Measurement note | UX R2 corrected a row-count metric artifact: Export warning row clip is **4 px** (not 9), warning+error buttons 32/32 (error line clipped 4 px); verdict unchanged; R1 lines annotated |

## Rulings (`PLAN.md`)

D-F11-1 fixed footer for every dialog, buttons never hidden/clipped · D-F11-2 only body scrolls, modal fits viewport · D-F11-3 no stale/first-frame clipping · D-F11-4 scope dialog chrome only · D-F11-5 baseline before fix + negative self-test · D-F11-6 right-sized verification (owner).

## Key files

- Code: `crates/app/src/lib.rs` (dialog shell/footer helpers, height policy, layout key, ScrollArea ids, Keyboard row min-height), `crates/app/tests/ui_fix17_dialog_footers.rs` (10 widget tests).
- Verification: `tools/verify/phase3_fix11_gate.py`, `tools/verify/ui_harness/src/fix17.rs` (5 cases, 67 checks), `tools/verify/results/phase3-fix11/{baseline,after}/`, `docs/phase3-fix11/VERIFICATION.md`.
- UX: `docs/phase3-fix11/{UX_DELTA,UX_R1_REVIEW,UX_R2_REVIEW}.md`, `shots/r1-*.png` + `r2-*.png`, `docs/phase3/ux.md` §16 checks 87–90.
- Docs: `docs/phase3-fix11/{PLAN,TEAM_LOG,CLOSEOUT,STATUS}.md`, `CHANGELOG.md`, `docs/user-guide.md` (Dialogs section updated).
- Evidence of code pin: binaries at `2e6eb44` — fettle `4dcdd7e0…` (unchanged), fettle-app `6f87b3fe…`, harness `45d06ad7…` (85 cases).

## Coordinator final gate (settled tree, docs above `2e6eb44`; `git diff 2e6eb44 HEAD -- crates` empty)

`cargo fmt --all --check` OK · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **312 passed / 0 failed / 0 ignored** (61 suites) · SPDX **100/100** · `cargo xtask layers` OK (10 core crates, no UI deps) · `check_docs.py` **27/27**.
