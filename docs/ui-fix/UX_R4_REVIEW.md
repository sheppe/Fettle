# UI-1 Round 4 Review — UI-T7 viewport kit, UI-T8 dialogs, R3 fixes

**Reviewer:** @ux-designer · **Round:** 4 · **Reviewed code:** `a6a4b8e` (R3 fixes) + `d2464c3` (UI-T7) + `ce62db0` (UI-T8) at repo HEAD `202a547` (TEAM_LOG docs commit) · **Spec:** [`UX_SPEC.md`](UX_SPEC.md) §6, §8, §9 + rulings D-UI-1…11 in [`TEAM_LOG.md`](TEAM_LOG.md) · **Desktop:** XFCE virtual desktop display `:20` (1440×900), Fettle window 1280×800 and 960×600, window-only captures, desktop helper `desk.sh`.

**Binary note:** rebuilt `target/release/fettle-app` from the checked-out HEAD before any capture (`cargo build --release -p fettle-app`, 16:23). String checks after build: `Dismiss navigation hint: 2`, `Preferences reset to defaults.: 1`, `commit : 1`. All R4 captures below come from the rebuilt binary at `ce62db0` / HEAD `202a547`. No code, tests or tooling were edited by UX.

**Out of scope:** UI-T9 (selection still orange, old gizmo) and UI-T10 (Simplify dialog still old single-field content) are not reviewed or flagged here. Focus of this pass: T7 viewport kit, T8 dialogs, R3 fixes, 960×600.

**Capture-artifact rule:** the black rectangle at bottom-centre of window-only 1280×800 captures is the known `import -window` artefact (coordinator-reproduced; absent on root captures). Ignored throughout.

---

## 1. Screenshots reviewed (all under `docs/ui-fix/shots/`)

| Area | Files |
|---|---|
| UI-T7 empty / compass / hint | [`r4-t7-empty.png`](shots/r4-t7-empty.png), [`r4-t7-compass-hover.png`](shots/r4-t7-compass-hover.png), [`r4-t7-compass-top.png`](shots/r4-t7-compass-top.png), [`r4-t7-hint-dismissed.png`](shots/r4-t7-hint-dismissed.png) |
| UI-T7 960×600 | [`r4-t7-960.png`](shots/r4-t7-960.png), [`r4-t7-960-hint.png`](shots/r4-t7-960-hint.png) |
| UI-T7 loaded scene | [`r4-t7-scene.png`](shots/r4-t7-scene.png), [`r4-t7-selected.png`](shots/r4-t7-selected.png) |
| R3 fixes | [`r4-r3-inline-error.png`](shots/r4-r3-inline-error.png), [`r4-dialog-shortcuts.png`](shots/r4-dialog-shortcuts.png), [`r4-settle-tooltip.png`](shots/r4-settle-tooltip.png), [`r4-combine-tooltip.png`](shots/r4-combine-tooltip.png) |
| UI-T8 dialogs inspected | [`r4-dialog-preferences.png`](shots/r4-dialog-preferences.png), [`r4-preferences-reset.png`](shots/r4-preferences-reset.png), [`r4-dialog-preferences-960.png`](shots/r4-dialog-preferences-960.png), [`r4-after-esc.png`](shots/r4-after-esc.png), [`r4-dialog-about.png`](shots/r4-dialog-about.png) |

Saved but not yet visually inspected when this review was written (see §6): `r4-t7-scene.png` (framing measurement), `r4-t7-selected.png`, `r4-preferences-reset.png`, `r4-dialog-preferences-960.png`, `r4-after-esc.png`, `r4-combine-tooltip.png`.

---

## 2. Verdicts

| Item | Verdict | Evidence |
|---|---|---|
| **UI-T7 — compass** | **PASS** | `r4-t7-empty.png`: 96×96 rounded-square scrim compass at viewport top-right (`x≈893–988, y≈80–174`), 1 px border, labelled axis triad (`X` red, `Y` green, `Z` blue) with origin dot; old `+X/+Y/+Z` pills are gone. `r4-t7-compass-top.png`: clicking the top target snapped the camera to top view (bed seen as a square, axes re-projected), target hover highlighted; status bar unaffected. `r4-t7-compass-hover.png` saved. **P2:** triad spans only ~25–30 px inside the 96 px frame (spec asks 64×64) — huge empty ring and invisible targets reduce discoverability. |
| **UI-T7 — legend + scale bar** | **PASS (at 1280); FAIL at 960 with hint visible (T7-D1)** | `r4-t7-empty.png`: legend pill `Bed 200 × 200 mm · Grid 10 mm` bottom-left, 50 mm scale bar with `50 mm` label centred above (32–160 px clamp), readable, 12 px inset, above grid. `r4-t7-960.png` (hint dismissed): scale bar at max 160 px and label readable; no panel collision. `r4-t7-960-hint.png`: **hint pill overlaps the scale bar and label** (only `50` remains visible; `mm` and bar hidden) — see T7-D1. |
| **UI-T7 — grid + bed outline** | **PASS** | `r4-t7-empty.png`, `r4-t7-compass-top.png`: subtle grid lines (`#9FB3C8` alpha family), teal 1.5 px bed perimeter visible around the 200 × 200 mm bed, faint bed fill; axes subdued; onboarding card masks grid/axes cleanly; top view shows the bed square clearly. |
| **UI-T7 — framing 70 % / pitch 0.32** | **NOT MEASURED in this write-up** | `r4-t7-scene.png` saved from `boxcyl.fettle` but not yet visually inspected/measured when this review was written. Implementation landed in `d2464c3`; numeric 70 % framing / pitch 0.32 confirmation deferred to the follow-up note (and tester check 57 arithmetic). |
| **UI-T7 — nav hint + dismiss** | **PASS (behaviour); layout defect at 960/1280 (T7-D1)** | `r4-t7-empty.png`: bottom-centre pill with mouse icon, exact `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`, trailing X button (window x≈797, y≈745); hidden in modals. `r4-t7-hint-dismissed.png`: clicking X removed the hint; `r4-t7-960.png` after resize confirms dismissal is session-scoped and does not return on resize. At 960 with hint visible (`r4-t7-960-hint.png`) it collides with the scale block — T7-D1. At 1280 the legend pill and hint pill abut at `x≈428–483, y≈731` with no gap. |
| **R3-1 — inline validation** | **FAIL (still)** | `r4-r3-inline-error.png` (`box` selected, Scale X set to `0` + Enter): value reverts to `1`; banner + red status pill `Scale factors must be positive numbers.` appear; **Scale X field keeps the teal focus border, there is no red invalid border and no inline message under the Scale row** (blank gap before `Snapping`). Code in `a6a4b8e` adds `tf_error` red stroke + inline text, so this is a real-state/paint gap — need an engineer repro with text entry + Enter. See R3-1 below. |
| **R3-3 — Keyboard shortcuts column** | **PASS** | `r4-dialog-shortcuts.png`: shortcut column widened; clean gutter before Action for `Delete / Backspace` → `Delete selection`, `F / F6 / double-click MMB` → `Fit all visible objects`, `Ctrl+Y / Ctrl+Shift+Z` → `Redo`; 17 rows in order, new shell, footer `Close` primary accent; Esc closes. |
| **UI-T6-D1 — disabled Settle tooltip** | **PASS** | `r4-settle-tooltip.png` (2× crop): hovering dimmed `Settle ▸` on the empty scene shows tooltip `Select one object first.` (`on_disabled_hover_text`). `r4-combine-tooltip.png` captured for the disabled Combine item; not yet visually re-checked in this write-up. |
| **UI-T8 — dialog shell** | **PARTIAL / FAIL on sizing (T8-D1)** | Inspected in Preferences, About, Keyboard shortcuts: scrim, card `#1C1F25`, 1 px border, radius 10, 16 px padding, 17 px title + header separator, 2-column form layout, 32 px inputs, 2 px accent focus ring (Preferences preset dropdown focused on open), 1 px footer separator, right-aligned buttons secondary→primary, primary accent `Close`. Widths match nominal + 2 px (`Preferences` x≈379–901 = 522; `About` x≈399–881 = 482; `Shortcuts` x≈379–901 = 522). **But** cards do not shrink-wrap: fixed/tall height leaves large dead space below the footer — see T8-D1. |
| **UI-T8 — Preferences** | **PASS (content); affected by T8-D1** | `r4-dialog-preferences.png`: width 522; title `Preferences`; sections `Navigation` / `Camera`; `Navigation preset` dropdown `Fusion 360` focused (2 px accent ring) 180 px wide; exact Fusion 360 hint wrapped in 3 lines; checkbox `Invert vertical camera motion (pan & orbit)` checked; `Applies immediately.` muted footnote; footer `Reset to defaults` secondary left, `Close` primary accent right. `r4-preferences-reset.png` saved for `Preferences reset to defaults.` status and `r4-dialog-preferences-960.png` saved for 960 fit — both not yet visually inspected in this write-up. Card is ≈528 px tall with content ending at y≈424 and ≈200 px blank below the footer (T8-D1). |
| **UI-T8 — About Fettle** | **PASS (content); affected by T8-D1** | `r4-dialog-about.png`: width 482; 64×64 embedded Fettle icon; `Fettle`; `Version 0.2.0 (commit 202a547)` (7-char SHA matches HEAD); `Repair. Reshape. Print.`; description `Open-source software for fixing, combining, and editing 3D-printable models.`; accent underlined `MIT License` link; `Copyright © 2026 Fettle contributors`; footer separator + right-aligned primary accent `Close`; Esc closes. Content and typography match §9.3. Card ≈600 px tall with ≈300 px blank below the footer (T8-D1). |
| **UI-T8 — Keyboard shortcuts dialog** | **PASS (content); affected by T8-D1** | `r4-dialog-shortcuts.png`: title `Keyboard shortcuts`, table `Shortcut` / `Action`, all 17 rows, footer primary `Close`, Esc closes. Card ≈664 px tall with ≈120 px blank between table and footer (T8-D1). |
| **UI-T8 — remaining dialogs** | **NOT CAPTURED in this pass** | Export, Simplify, Cut, Hollow, Emboss, Image to Lithophane, Import STL, Repair report, `Save changes?`, dialog inline-error state, Preferences/Simplify at 960×600 were not captured before the iteration cap. Not claimed PASS/FAIL; see §5 follow-up list. |
| **960×600** | **PARTIAL** | `r4-t7-960.png`: after dismissing the hint, compass (top-right), legend + 108 px/160 px scale bar (bottom-left), panels 240 + 280 and one-row toolbar fit with no clipping; 44 px-high hint collision tested separately (`r4-t7-960-hint.png`). Onboarding card is 428 px wide in a 440 px viewport (6 px side margins) — P2. Status bar right edge 952.219 per tester; visible right-aligned. Preferences 960 shot saved but not yet inspected. |

---

## 3. Defects

### T8-D1 — Dialogs do not shrink-wrap content; fixed/tall card leaves a large blank area below the footer (P1)

- **What's wrong:** short dialogs render a tall card with the footer sitting mid-card and a large empty surface underneath it. Measured from captures: **Preferences** card y≈98–626 (≈528 px tall), content/footer ends y≈424 → **≈200 px blank**; **Keyboard shortcuts** card y≈68–732 (≈664 px? capped body), table ends y≈524, footer at y≈650–718 → **≈120 px blank** between table and footer; **About Fettle** card y≈101–701 (≈600 px tall), footer ends y≈390 → **≈310 px blank** below the footer. The dialog reads as a broken/empty panel and the footer is not anchored to the visual card bottom.
- **Where:** shared `show_dialog` shell in `crates/app/src/lib.rs` (T8, `ce62db0`) — the body/`ScrollArea` appears to allocate a fixed/minimum height (approx. header + 520 max-height + footer -> 528–664 px) instead of `max_height` only; visible in `r4-dialog-preferences.png`, `r4-dialog-shortcuts.png`, `r4-dialog-about.png`.
- **Why it matters:** it is the first thing a user sees in Preferences/About, makes the product look unfinished, pushes the close button far above the card bottom, and wastes screen space at 960×600 where dialog height matters.
- **Fix:** size the card to header + measured body + footer, capped at `min(520, 70% window)`; use `ScrollArea::vertical().max_height(content_cap)` without `min_scrolled_height`/fixed height, let the modal height be `auto` (`Modal::default_height` not set, `Frame` content-sized), and only scroll when content exceeds the cap. Verify Preferences (~380 px), About (~360 px), Keyboard shortcuts (~660 px or scroll), Export/Cut/Hollow/Emboss/Simplify at 1280×800 and 960×600; footer separator should sit directly under body with 12 px gap and the card end 16 px below the footer buttons (no extra space).

### T7-D1 — Bottom-centre nav hint collides with the bottom-left legend/scale block at 960×600 (and abuts it at 1280×800) (P1)

- **What's wrong:** at **960×600** (`r4-t7-960-hint.png`), the nav hint pill spans x≈260–668 at the bottom of the viewport and is drawn over the scale bar/label block (bottom-left, x≈252–412): the `50 mm` label is cut to `50` and the bar is hidden behind the hint pill. The legend pill (`Bed 200 × 200 mm · Grid 10 mm`) sits immediately above with no gutter. At **1280×800** (`r4-t7-empty.png`), the legend pill (x≈252–484, bottom y≈731) and the hint pill (left x≈428, top y≈731) abut/overlap by ~1 px across x≈428–483 — no 12 px gap. Both are positioned independently from viewport corners/centre without reserving space for the other.
- **Where:** viewport overlay layout in `crates/app/src/lib.rs` (UI-T7 legend/scale block bottom-left + bottom-centre nav hint, `d2464c3`); evidence `r4-t7-960-hint.png`, `r4-t7-empty.png`, `r4-t7-hint-dismissed.png` / `r4-t7-960.png` (collision disappears only after dismiss).
- **Why it matters:** at minimum window size the scale cue and hint are unreadable; the task explicitly requires compass/legend/scale/hint not to collide at 960×600. The hint must never cover the scale bar/legend.
- **Fix:** compute the bottom row from the viewport rect: reserve the legend/scale block width (measured ~240 px + 12 px inset) and the compass isn't on this row; centre the hint in the remaining horizontal span `[left_block.right+12, viewport.right−12]` (if the hint does not fit, shorten/wrap or place it on a second row above the legend/scale block with 12 px gap), or stack the hint above the bottom overlay row (`y = viewport.bottom − 12 − 28 − 8`). Guarantee ≥12 px horizontal/vertical gap between hint pill and legend/scale at 960 and 1280; add a 960×600 hint-visible screenshot check.

### R3-1 — Inline field validation is still not visible (P1, re-opened)

- **What's wrong:** with `box` selected and Scale X set to `0` + Enter (`r4-r3-inline-error.png`), the value reverts to `1` and the global banner + red status pill show `Scale factors must be positive numbers.`, but the **Scale X field keeps the teal 2 px focus border**, shows **no 1.5 px red invalid border**, and there is **no error message directly under the Scale row** (the row simply ends and `▸ Snapping` follows). This is the same visible failure reported in R3 despite `a6a4b8e` adding `tf_error` red-stroke/inline-text code (`crates/app/src/lib.rs` Property transform fields around the `a6a4b8e` diff) and kittest coverage.
- **Where:** Properties transform validation/render path in `crates/app/src/lib.rs` (`a6a4b8e`); capture `r4-r3-inline-error.png`; spec UX_SPEC §6 line 205.
- **Why it matters:** the teal focus border looks valid/active; the user must read the banner/pill to know which of three axis fields failed. Inline error is an explicit acceptance criterion and blocks closing R3-1.
- **Fix / repro request:** reproduce via actual text entry (focus Scale X, Ctrl+A, type `0`, Enter) — not only code-level simulation — and check whether `tf_error` is set after commit, whether the error row is unconditionally painted after focus returns, and whether the focus ring overdraws the error stroke. Draw the 1.5 px `#FF6B5A` stroke **in addition to/above** the focus ring and place the 11.5 px `theme::ERROR` message directly below the Scale row (`Scale factors must be positive numbers.`), keeping focus on Scale X; clear on valid value/blur/selection change. Verify visually at 1280×800 and 960×600.

---

## 4. P2 notes (non-blocking)

- **Compass triad scale/empty ring:** inside the 96×96 frame the axis triad/labels occupy only ~25–30 px; spec calls for a 64×64 triad. Enlarge the projected triad (~60 px) and labels so the compass reads as an orientation control and the six view zones are discoverable; hover highlight circle currently overlaps the Z label in top view.
- **Onboarding card at 960×600:** card is ~428 px wide in the 440 px viewport (≈6 px side margins), almost touching the Objects/Properties panel borders (`r4-t7-960-hint.png`); consider shrinking to `viewport_width − 32 px` at narrow widths.
- **Onboarding eyebrow alignment:** `◆ Fettle` remains left-aligned at the card padding while title/subhead/buttons/chips are centred (unchanged from shell pass; P2).
- **Preferences Esc status:** after Esc-closing the read-only Keyboard shortcuts dialog, the status bar showed `Cancelled. Scene unchanged.` when Preferences opened (captured in `r4-dialog-preferences.png`); for read-only Close dialogs this copy is misleading — either leave the previous status or use `Closed.`/no status. Re-check after Esc/Close on Preferences/About too.
- **Unchecked checkbox contrast:** `Invert vertical camera motion (pan & orbit)` checked box is clear; the unchecked-state border fix from `a6a4b8e` is visible on `Lock proportions` in `r4-r3-inline-error.png` — improved; keep 12 px box and 28 px row.
- **`Lock proportions` and units in Properties:** per-field ` mm`/`°` suffixes remain in row headers (`Position  mm`, `Rotation  °`) rather than inside each field; carried from R3, still open as spec polish.
- **Compass hover target ring:** blue/accent ring around the top target in `r4-t7-compass-top.png` overlaps the `Z` label; draw the highlight behind labels.
- **Black bottom-centre rectangle:** capture artefact only; ignored.

---

## 5. Rulings check

| Ruling | Status | Evidence |
|---|---|---|
| **D-UI-1** — progress-card button stays `Cancel operation` | **Unchanged from R3** | Not recaptured in R4; no code path touched by T7/T8 alters the busy card; Round 2 `shell-busy.png` evidence stands. |
| **D-UI-2** — default pitch `0.32` rad; Fit = 70 % framing | **Landed in code; not numerically verified here** | `d2464c3` implements pitch 0.32 + 70 % fit per TEAM_LOG; `r4-t7-scene.png` captured but not inspected/measured before this write-up; tester check 57 arithmetic owns numeric confirmation. |
| **D-UI-3** — Help URLs on `main`, About MIT License link | **Code-verified in R3; visually consistent** | R3 verified URL constants `USER_GUIDE_URL`/`TROUBLESHOOTING_URL`/`REPORT_ISSUE_URL` (`lib.rs:1301–1304`); `r4-dialog-about.png` shows accent underlined `MIT License` link; link target not clicked in R4. |
| **D-UI-4** — tester re-baseline after shell pass | **N/A to UX** | Tester-owned. |
| **D-UI-5** — no Compass toolbar control | **Honoured** | `r4-t7-empty.png`: toolbar View group is `Fit view` + `Flat | Smooth`; orientation is the viewport compass. |
| **D-UI-6** — theme helper + token refinements | **Honoured (visual)** | Tokens consistent across T7 compass/legend (panel `#1C1F25` scrim), T8 dialogs, Properties; `fettle_app::install_ui_theme` re-export unchanged. |
| **D-UI-7** — labels/icon-only/accessibility | **Honoured (visual, carried)** | R3 evidence stands; T7/T8 introduce no label regressions; new controls use exact spec strings (`Dismiss navigation hint` tooltip counts, `Preferences reset to defaults.`, `MIT License`, `Copyright © 2026 Fettle contributors`). |
| **D-UI-8 / D-UI-9 / D-UI-10** — process/tester splits; AccessKit segmented state | **Process honoured; AccessKit state not visually verifiable** | D-UI-9 split followed in commits (`a6a4b8e`, `d2464c3`, `ce62db0`); D-UI-10 segmented toggled semantics not verifiable by screenshot; non-blocking. |
| **D-UI-11** — R3 fixes + cheap P2s in R2b | **PARTIAL** | R3-3 **PASS** (`r4-dialog-shortcuts.png`), UI-T6-D1 **PASS** (`r4-settle-tooltip.png`), **R3-1 still FAIL** (`r4-r3-inline-error.png`); `Lock proportions` checkbox border improved; Add-menu width / per-field suffixes / onboarding tooltip / eyebrow not re-verified in this pass. |

---

## 6. Not yet verified in this pass (follow-up queue)

- View saved captures: `r4-t7-scene.png` (70 % framing/pitch 0.32 + loaded scene compass/legend/hint), `r4-t7-selected.png`, `r4-preferences-reset.png` (status `Preferences reset to defaults.`), `r4-dialog-preferences-960.png` (Preferences fit at 960), `r4-after-esc.png` (Esc close behaviour/status), `r4-combine-tooltip.png` (disabled Merge tooltip text), and `r4-t7-compass-hover.png` (target hover highlight).
- Capture remaining T8 dialog shells at 1280×800 (and Preferences/Simplify at 960×600): Export (with empty File name inline error), Simplify, Cut, Hollow, Emboss, Image to Lithophane, Import STL, Repair report, `Save changes?`; verify widths (480/520/560 nominal +2 px painted), two-column form grid, footer order (Cancel/Discard/Save), focus ring, Enter/Esc, inline error border/message.
- Confirm `Preferences` **Reset to defaults** interaction: click left footer button, live controls revert (`Fusion 360`, invert checked), dialog stays open, status `Preferences reset to defaults.`.
- Confirm Escape on Preferences/About/Keyboard shortcuts returns to prior status (no misleading `Cancelled. Scene unchanged.`).
- Framing numeric check (70 % of `min(viewport.w, viewport.h)`, default pitch 0.32) and 960×600 layout of remaining dialogs.

---

## 7. Summary for the team

- **T7 viewport kit lands visually:** compass (with working six-view snap), legend + 50 mm scale bar, muted grid + teal bed outline, dismissible bottom-centre nav hint, and old `+X/+Y/+Z` pills gone. **Two issues:** `T7-D1` (960 hint covers scale bar; 1280 legend/hint abut) and P2 compass triad scale; 70 % framing/pitch measurement still pending view of `r4-t7-scene.png`.
- **T8 dialog shell/Preferences/About/Keyboard shortcuts land in content and styling** — exact copy, focus ring, footer order/primary accent, commit-stamped About — **but `T8-D1` fixed/tall cards leave large blank areas below the footer** on Preferences (~200 px), Keyboard shortcuts (~120 px), About (~310 px); needs shrink-wrap sizing.
- **R3 fixes:** R3-3 PASS, UI-T6-D1 PASS; **R3-1 inline error still FAIL visually** despite the code change — top priority for engineer repro/fix.
- Remaining T8 dialogs (`Export`, `Simplify`, `Cut`, `Hollow`, `Emboss`, `Image to Lithophane`, `Import STL`, `Repair report`, `Save changes?`) not yet captured/verified — see §6.
