# UI-1 Round 5 Final Review — T9 selection/gizmo, T10 Simplify, dialogs, R4 fixes

**Reviewer:** @ux-designer · **Round:** 5 (final visual pass) · **Reviewed code:** `95627ed` (R3-1-PROPS / T8-D1 / T7-D1 fixes) + `6cfb473` (UI-T9 + UI-T10) at repo HEAD `5e1d1e6` · **Spec:** [`UX_SPEC.md`](UX_SPEC.md) §6, §8, §9, §10, §11 + rulings D-UI-1…11 in [`TEAM_LOG.md`](TEAM_LOG.md) · **Desktop:** XFCE virtual desktop display `:20` (1440×900), window-only captures via `import -window`, helper `desk.sh`.

**Binary note:** rebuilt `target/release/fettle-app` from the checked-out HEAD before capture (`cargo build --release -p fettle-app`); `strings target/release/fettle-app | grep -c "Set target"` → `1`. All R5 captures are from the rebuilt `6cfb473` tree. No code, tests or tooling were edited by UX.

**Capture artefact:** the black rectangle at bottom-centre of window-only 1280×800 captures is the known `import -window` artefact (coordinator-reproduced; absent on root captures). Ignored throughout.

---

## 1. Screenshots reviewed (`docs/ui-fix/shots/`)

| Area | Files |
|---|---|
| T7 fixes | [`r5-t7-1280.png`](shots/r5-t7-1280.png), [`r5-t7-960.png`](shots/r5-t7-960.png) |
| T8 shrink-wrap (R4 dialogs) | [`r5-pref.png`](shots/r5-pref.png), [`r5-shortcuts.png`](shots/r5-shortcuts.png), [`r5-about.png`](shots/r5-about.png) |
| T9 selection/gizmo | [`r5-t9-unselected.png`](shots/r5-t9-unselected.png), [`r5-t9-selected.png`](shots/r5-t9-selected.png), [`r5-t9-rotate.png`](shots/r5-t9-rotate.png), [`r5-t9-scale.png`](shots/r5-t9-scale.png), [`r5-t9-multi.png`](shots/r5-t9-multi.png), [`r5-t9-960.png`](shots/r5-t9-960.png) |
| R3-1 inline validation | [`r5-r3-inline.png`](shots/r5-r3-inline.png) |
| T10 Simplify | [`r5-t10-keep.png`](shots/r5-t10-keep.png) (Keep ratio tab) |
| T8 dialogs (R4 list) | [`r5-export.png`](shots/r5-export.png), [`r5-cut.png`](shots/r5-cut.png), [`r5-hollow.png`](shots/r5-hollow.png), [`r5-emboss.png`](shots/r5-emboss.png), [`r5-lithophane.png`](shots/r5-lithophane.png) |

Not captured in this pass: T10 `Set target` tab, T10 validation error, T10 at 960×600, Import STL dialog, Repair report dialog, `Save changes?` dialog, dialog inline-error state (any dialog), Preferences at 960×600 re-check at R5, `Ctrl+E` clean re-test (being retried after this commit if budget allows).

---

## 2. Verdict table

| Item | Verdict | Evidence |
|---|---|---|
| **T7-D1 (R4) — nav hint vs legend/scale** | **PASS** | `r5-t7-1280.png`: bottom-left legend (`x≈252–483`) and bottom-centre hint (`x≈517–911`) now have a clear ≈34 px horizontal gap; `50 mm` scale bar/label readable; onboarding card, compass, grid/bed outline unaffected. `r5-t7-960.png`: at 960×600 the hint is **stacked above** the legend/scale block; legend `Bed 200 × 200 mm · Grid 10 mm`, `50 mm` label and bar fully visible; ≥8 px vertical gap; no overlap with panels, toolbar one row, status right-aligned. |
| **T8-D1 (R4) — dialog shrink-wrap** | **PASS** | `r5-pref.png`, `r5-shortcuts.png`, `r5-about.png`: Preferences, Keyboard shortcuts and About cards now end shortly below the footer; no dead space below `Close`. Content/focus ring/button order unchanged (Preferences preset dropdown 2 px accent focus ring, `Reset to defaults` left secondary + `Close` right accent primary; About icon + `Version 0.2.0 (commit 202a547)` + `MIT License` + copyright; Keyboard shortcuts 17-row table with `Close` primary). |
| **R3-1 — inline field validation** | **PASS** | `r5-r3-inline.png`: selecting `box`, setting Scale X = `0` + Enter keeps the value reverted to `1`, draws a **1.5 px red border on Scale X** and the inline red message **`Scale factors must be positive numbers.` directly under the Scale row**, pushing `▸ Snapping` / `▾ Colour` down without clipping; global banner + red status pill also appear and remain until dismissed; inline error is latched across subsequent focus/keys (persistent, not transient). 1280×800 verified; 960 not separately captured but Properties scrolls. |
| **UI-T7 — compass / grid / bed / hints (general)** | **PASS (P2 notes)** | `r5-t7-1280.png`, `r5-t7-960.png`: 96×96 compass top-right (old `+X/+Y/+Z` pills gone), labelled X/Y/Z triad, rounded scrim; muted grid + teal bed outline; onboarding masks grid; bottom-left legend + 50 mm scale; dismissible hint exact copy `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.` with X button; empty state clean. **P2:** compass triad still occupies only ~25–30 px inside the 96 px frame (spec asks ~64 px) leaving a large empty ring; onboarding card is ≈428 px wide in the 440 px viewport at 960 (≈6 px side margins). |
| **UI-T7 — framing 70 % / pitch 0.32** | **NOT NUMERICALLY VERIFIED** | `r5-t9-unselected.png` shows loaded `boxcyl.fettle` with both objects comfortably framed (group spans ≈445 px of the 760 px viewport width, ≈310 px of the 702 px height); visual framing is sane, but the exact 70 %-of-`min(w,h)` rule and pitch 0.32 were not measured in captures — tester check 57 owns numeric confirmation. |
| **UI-T9 — selection base colour / rim** | **FAIL — R5-1 (P1)** | `r5-t9-unselected.png` vs `r5-t9-selected.png`: unselected box is grey-blue `#B8C2D4` (same as cylinder); selected box is **filled saturated teal** (top face lighter teal, sides mid teal) — base material colour/shading is NOT preserved. Properties `#B8C2D4` is unchanged, proving selection rendering replaced the fill. No orange fill remains, but the required 2.5 px teal rim on the original material is not what is visible (whole silhouette filled teal). Multi-select (`r5-t9-multi.png`) turns both box and cylinder teal. **Fix:** draw selection as an outline/rim (2.5 px `accent`) plus optional ≤8 % accent tint over the original shaded material; do not overwrite base colour; verify pixel values before/after on flat and smooth shading and multi-select. |
| **UI-T9 — Objects list row** | **PASS** | `r5-t9-selected.png`: selected `box` row has full-row teal tint (`accent.soft`), 3 px left accent bar, bold `box` name, amber outlined `primary` pill; visibility checkbox checked; unselected `cylinder` row normal; no text/layout jump. |
| **UI-T9 — viewport selection chip** | **PASS** | `r5-t9-selected.png`: top-left chip reads **`box — selected · primary · 30 × 30 × 30 mm`** at 12 px inset, scrim pill/border, readable, no overlap with compass/hint/legend; no chip on unselected scene (`r5-t9-unselected.png`). Multi-select (`r5-t9-multi.png`): **`2 selected · primary: box · 30 × 30 × 30 mm`**; both list rows tinted, primary badge on `box`. |
| **UI-T9 — gizmo Move / Rotate / Scale** | **PASS (structure); affected by R5-1 fill** | `r5-t9-selected.png` (Move): coloured X/Y/Z axis arrows with X/Y/Z letter labels at tips and centre handle, active `Move` segment teal in toolbar. `r5-t9-rotate.png`: three coloured rings with X/Y/Z labels around the object, active `Rotate` segment. `r5-t9-scale.png`: axis stems with end cubes and X/Y/Z labels, active `Scale` segment; `Lock proportions` checkbox visible in Properties. Halo/hover growth not exercised. |
| **UI-T9 — 960×600 selected** | **PASS (layout); affected by R5-1** | `r5-t9-960.png`: Objects 240 px + Properties 280 px + 440 px viewport; toolbar one row; selection chip fits top-left; compass top-right; legend + 50 mm scale bottom-left with hint stacked above (no collision); status bar right-aligned; Properties scrolls; scene uses teal fill (R5-1). |
| **UI-T10 — Keep ratio tab** | **PASS** | `r5-t10-keep.png`: dialog opens shrink-wrapped, width matches 520 nominal; title `Simplify`, summary line `Current: 12 triangles`; two-tab segmented control `Keep ratio` (active) / `Set target`; `Ratio (%)` numeric field + horizontal slider at 50; hint `Simplification must stay watertight with volume change at or below 1%.`; footer `Cancel` secondary left + `Simplify` accent primary right; focus ring visible on first control. No duplicate target controls. |
| **UI-T10 — Set target / validation / 960** | **NOT CAPTURED** | `Set target` tab (target field, `≈ {pct}% of current`, preview), invalid ratio/target inline error, and 960×600 were not captured before the pass budget expired — mark unverified, not PASS/FAIL. |
| **T8 dialogs — Export** | **PASS** | `r5-export.png`: title `Export`, shrink-wrapped card, `File name` with `box.stl`, `Format` STL/OBJ/3MF, `Scope` (Selection/All visible), footer `Cancel` left + primary accent `Export` right; focus ring on first field; no clipping. Export-empty-filename inline error not captured. |
| **T8 dialogs — Cut** | **PASS** | `r5-cut.png`: title `Cut`, positioned form rows (plane/position), footer `Cancel` + primary accent `Cut` right; shrink-wrapped, consistent title separator/padding/input styling. |
| **T8 dialogs — Hollow** | **PASS** | `r5-hollow.png`: title `Hollow`, wall-thickness field row, footer `Cancel` + primary accent `Hollow` right; consistent shell, compact card. |
| **T8 dialogs — Emboss** | **PASS** | `r5-emboss.png`: title `Emboss`, multi-row form grid (text/font/size/depth/style/face), footer `Cancel` + primary `Emboss` right; no clipping; shell consistent. |
| **T8 dialogs — Image to Lithophane** | **PASS** | `r5-lithophane.png`: title `Image to Lithophane`, form rows for image/width/height/min/max/resolution/invert, footer `Cancel` + primary right; compact card, consistent typography. |
| **T8 dialogs — Preferences / About / Keyboard shortcuts** | **PASS** | `r5-pref.png`, `r5-about.png`, `r5-shortcuts.png` (re-verify after shrink-wrap): content, focus ring, footer order, primary accent and copy unchanged from R4 and now correctly sized. |
| **T8 dialogs — Import STL / Repair report / Save changes?** | **NOT CAPTURED** | Not photographed in this pass; not claimed PASS/FAIL (shell components shared with verified dialogs, but each still needs its own screenshot check for widths 480/560 and footer order, especially `Cancel` / `Discard` / `Save`). |
| **960×600 checks** | **PASS for T7/empty and T9 selected; partial** | `r5-t7-960.png` (hint visible, stacked) and `r5-t9-960.png`: no overlay collisions, panels fit, toolbar single row, status right-aligned, hint/scale/legend readable. Preferences 960 and Simplify 960 not re-captured at R5 (R4 shot exists; T8 shrink-wrap at 960 unverified). |

---

## 3. Defects

### R5-1 — UI-T9 selection fill replaces the base material colour with saturated teal (P1, OPEN)

- **What's wrong:** In `r5-t9-unselected.png` the box is grey-blue `#B8C2D4` (same as the cylinder). After selecting the box (`r5-t9-selected.png`) the entire box is painted saturated teal (top face a lighter teal, side faces mid teal) instead of keeping `#B8C2D4` with a 2.5 px accent rim. Properties `Hex colour` remains `#B8C2D4`; multi-select (`r5-t9-multi.png`) also turns the cylinder teal. No orange fill remains, and the selection list row/chip/gizmo are present, but the fill replacement is exactly the behaviour §10.1 forbids ("Keep the object's base material colour and shading while selected. Do not replace the fill...").
- **Where:** viewport selection rendering in `crates/app/src/lib.rs` / `crates/app/src/viewport.rs` (UI-T9, `6cfb473`); evidence `docs/ui-fix/shots/r5-t9-unselected.png`, `r5-t9-selected.png`, `r5-t9-multi.png`.
- **Why it matters:** selected objects lose their assigned colour and look like a different material; colour identification/editing is corrupted whenever anything is selected. This is the only remaining open P0/P1 from the UI-1 review.
- **Fix:** keep base material shading as-is; render selection as a screen-space silhouette/edge outline in `accent` `#2FB6A8` 2.5 px (plus optional `accent.soft` ≤8 % inner tint) without replacing face colours. Confirm with before/after pixel samples on flat-shaded and smooth-shaded objects and multi-select; keep rim visible against dark viewport and on teal-coloured objects (contrast/outline or double stroke if needed).

*(No other P0/P1 defects found in the states captured this pass. `Ctrl+E` shortcut behaviour and T10 Set target/validation are being rechecked in the follow-up captures; if they fail they will be added as R5-2/R5-3 in an appended section.)*

---

## 4. P2 notes (non-blocking)

- **Compass triad scale:** still ~25–30 px inside the 96×96 frame (spec ~64×64); enlarge triad/labels and draw the hover highlight ring behind labels.
- **Onboarding card at 960×600:** ~428 px in a 440 px viewport (≈6 px side margins); shrink to `viewport_width − 32` at narrow widths; eyebrow `◆ Fettle` remains left-aligned while the rest is centred.
- **Properties unit suffixes:** `mm` / `°` remain in row headers (`Position  mm`, `Rotation  °`) rather than inside each field; carried from R3.
- **Multi-select status message:** with 2 objects selected the status left message still reads `Selected "box".` (primary object name) — acceptable but consider `Selected 2 objects.`; chip carries the full summary.
- **Scale gizmo labels/cubes:** end cubes and centre handle are small at 1280×800; verify 10 px cubes and 14 px hit radius remain comfortable at 960 and when `Lock proportions` collapses to centre-only.
- **T10 focus/Enter/Esc:** Keep ratio opens with focus on active control; verify Enter submits with valid value and Esc leaves `Cancelled. Scene unchanged.` (not exercised).
- **Escape fall-through (observed once):** pressing Esc to dismiss a menu/background after closing a dialog left status `Selection cleared.`; verify menus/dialogs consume Esc and do not additionally clear the selection.
- **Black bottom-centre rectangle:** capture artefact only; ignored.

---

## 5. Rulings check (D-UI-1 … D-UI-11)

| Ruling | Status | Evidence |
|---|---|---|
| **D-UI-1** — progress card `Cancel operation` | **Unchanged from R2** | Busy card not recaptured in R5; no T9/T10 change touched it (T10 async strings unchanged). |
| **D-UI-2** — pitch 0.32 / 70 % fit | **Landed; not numerically measured here** | `r5-t9-unselected.png` shows sane framing; numeric check owned by tester (check 57 arithmetic). |
| **D-UI-3** — Help/About URLs on `main` | **Carried (code-verified R3; About link visible R5)** | `r5-about.png` shows accent underlined `MIT License`; URL constants verified in R3 (`lib.rs:1301–1304`). |
| **D-UI-4** — tester re-baseline | **N/A** | Tester-owned. |
| **D-UI-5** — no Compass toolbar control | **Honoured** | `r5-t9-selected.png` toolbar: `Fit view` + `Flat | Smooth`; orientation is the viewport compass. |
| **D-UI-6** — theme tokens/helper | **Honoured (visual)** | Consistent palette/surfaces across T7/T8/T9/T10; `install_ui_theme` unchanged. |
| **D-UI-7** — labels/icon-only/accessibility | **Honoured (visual)** | Undo/Redo icon-only, `+ Add ▾` palette, status values, chip/list labels exact in R5 captures. |
| **D-UI-8 / D-UI-9 / D-UI-10** | **Process honoured; AccessKit state not visually verifiable** | R2c split landed in `95627ed` / `6cfb473`; segmented toggled semantics remain tester-side. |
| **D-UI-11** — R3 fixes + cheap P2s | **PASS (R3 fixes)** | R3-1 `r5-r3-inline.png` PASS; R3-3 PASS (R4); UI-T6-D1 PASS (R4); per-field unit suffix/onboarding eyebrow still open P2. |

---

## 6. Closing verdict

**Open P0/P1: 1 — R5-1 (UI-T9 selection fill replaces base colour with saturated teal; base `#B8C2D4` not preserved, needs rim-only/tinted selection).**

All R4 P0/P1 items are closed: T7-D1 PASS, T8-D1 PASS, R3-1 PASS; T8 dialogs inspected (Preferences, About, Keyboard shortcuts, Export, Simplify-Keep ratio, Cut, Hollow, Emboss, Image to Lithophane) PASS; T9 list row, selection chips, multi-select and Move/Rotate/Scale gizmos PASS except the R5-1 fill. T10 Keep ratio PASS. Remaining unverified states (Import STL, Repair report, Save changes?, Export empty-name error) are listed in §7.

---

## 7. Follow-up captures (appended after the first commit)

Additional screenshots: [`r5-t10-target.png`](shots/r5-t10-target.png), [`r5-t10-error.png`](shots/r5-t10-error.png), [`r5-t10-960.png`](shots/r5-t10-960.png), [`r5-savechanges.png`](shots/r5-savechanges.png), [`r5-ctrle-test.png`](shots/r5-ctrle-test.png).

| Item | Verdict | Evidence |
|---|---|---|
| **UI-T10 — Set target tab** | **PASS** | `r5-t10-target.png`: `Set target` active (teal segment), `Current: 12 triangles`, `Target triangles` field `6` (teal focus ring, autofocus), helper `≈ 50% of current`, preview `12 → 6 triangles`, hint line exact, footer `Cancel` + `Simplify` primary; ratio controls absent as required; card shrink-wrapped. |
| **UI-T10 — validation error** | **PASS** | `r5-t10-error.png`: `Keep ratio` active, Ratio value `150`, field gets 1.5 px red border, inline red message **`Ratio must be a number between 1 and 99.`** directly beneath the field; hint moves down cleanly, dialog stays open, status bar red pill repeats the copy; `Cancel`/`Simplify` intact. |
| **UI-T10 — 960×600** | **PASS** | `r5-t10-960.png`: Simplify dialog fits fully inside 960×600, readable tabs/controls/hint/footer; no clipping; `Cancel` / `Simplify` primary right. |
| **Ctrl+E shortcut (Export)** | **FAIL — R5-2 (P2)** | `r5-ctrle-test.png`: **no Export dialog appears.** Exact repro: launch `./target/release/fettle-app --open tools/verify/phase3-fix1/boxcyl.fettle`; click the box in the viewport (status shows `Selected "box".`, Objects row selected, window active); press `Ctrl+E` → nothing. Same result after selecting via the Objects row; File ▸ Export… opens the dialog normally. The shortcut is advertised in the File menu (`Ctrl+E`) and Keyboard shortcuts table (`Ctrl+E` → `Export`). Recorded as **R5-2 (P2)** — check the Ctrl-key handler wiring for `Key::E` (compare with working `Ctrl+A`/`Ctrl+D` paths) and add a regression test; mouse path unaffected. |
| **`Save changes?` dialog** | **NOT VERIFIED** | `r5-savechanges.png`: after selecting the box, pressing `Ctrl+D` then `Ctrl+N`, no `Save changes?` dialog was on screen in the capture (viewport still shows the scene). Not claimed PASS/FAIL — verify the Duplicate shortcut/dirty flag and New prompt together with R5-2 (possible shared Ctrl-shortcut issue or timing/focus); footer order `Cancel` / `Discard` / `Save` remains unchecked. |
| **Simplify scrollbar line (P2)** | **P2 note** | `r5-t10-target.png` and `r5-t10-error.png`: a bright white 2 px vertical scrollbar line runs the full body height on the right edge of the Simplify dialog even though content fits; theme the scrollbar thumb (`surface.raised`) and hide it when content does not overflow (Keep ratio state shows it faintly too). |
| **Import STL / Repair report / Export empty-name error** | **NOT CAPTURED** | Still not photographed (needs `--open <file>.stl` launch and a broken-STL repair flow); shell components are covered by the nine dialogs inspected above, but widths 480/560 and the Repair report footer (`Try deep repair (slower)` secondary left of `Close`) remain visually unverified. |

**Final closing verdict (unchanged): Open P0/P1: 1 — R5-1 (UI-T9 selection fill replaces base colour with saturated teal).** New follow-up finding R5-2 (Ctrl+E shortcut does not open Export) is **P2**; T10 Set target, T10 validation and T10 960×600 are PASS; `Save changes?`, Import STL, Repair report and a dialog other than Simplify for inline-error presentation remain unverified.
