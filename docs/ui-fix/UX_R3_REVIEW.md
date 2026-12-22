# UI-1 Round 3 Review — shell fixes, UI-T5 Properties, UI-T6 menus

**Reviewer:** @ux-designer · **Round:** 3 · **Reviewed code:** `2fb8005` (shell fixes) + `c6ae8e0` (UI-T5) + `481cd16` (UI-T6) at repo HEAD `79aea65` (docs log) · **Spec:** [`UX_SPEC.md`](UX_SPEC.md) §6–§7 + rulings D-UI-1…8 in [`TEAM_LOG.md`](TEAM_LOG.md) · **Desktop:** XFCE virtual desktop display `:20` (1440×900), Fettle window 1280×800 and 960×600, window-only captures, helper `desk.sh`.

**Binary note:** the shipped `target/release/fettle-app` at start of this pass was stale (mtime 14:28, predating `2fb8005` 14:38 / `c6ae8e0` 14:50 / `481cd16` 15:06; `strings` had 0 hits for `Keyboard shortcuts` / `Reset to defaults`). Rebuilt with `cargo build --release -p fettle-app` at 15:16 from the `79aea65` tree; **all R3 screenshots below are from the rebuilt binary**. No source, test or tooling files were edited by UX.

**Out of scope:** T7 (orientation compass/legend/bottom nav hint), T8 (dialog shell restyle, Preferences/About redesign), T9 (selection fill/gizmo), T10 (Simplify dialog). The About dialog (`r3-dialog-about.png`) still shows the old `Version 0.2.0` / plain `MIT License` / default `Close` layout — expected, owned by T8, not re-flagged.

**Capture-artifact rule:** the black rectangle at bottom-centre of window-only 1280×800 captures is the known `import -window` artefact (coordinator-reproduced; absent on root captures). Ignored throughout.

---

## 1. Screenshots reviewed (all under `docs/ui-fix/shots/`)

| Area | Files |
|---|---|
| Shell fixes | [`r3-shell-empty-hover.png`](shots/r3-shell-empty-hover.png), [`r3-shell-scene.png`](shots/r3-shell-scene.png), [`r3-props-validation.png`](shots/r3-props-validation.png) |
| T5 Properties | [`r3-props-selected.png`](shots/r3-props-selected.png), [`r3-props-sections.png`](shots/r3-props-sections.png), [`r3-props-960.png`](shots/r3-props-960.png), [`r3-props-validation.png`](shots/r3-props-validation.png) |
| T6 menus | [`r3-menu-file.png`](shots/r3-menu-file.png), [`r3-menu-edit.png`](shots/r3-menu-edit.png), [`r3-menu-add.png`](shots/r3-menu-add.png), [`r3-menu-combine.png`](shots/r3-menu-combine.png), [`r3-menu-modify.png`](shots/r3-menu-modify.png), [`r3-menu-help.png`](shots/r3-menu-help.png) |
| T6 dialogs / palette | [`r3-dialog-shortcuts.png`](shots/r3-dialog-shortcuts.png), [`r3-dialog-about.png`](shots/r3-dialog-about.png), [`r3-add-palette.png`](shots/r3-add-palette.png) |

---

## 2. Verdicts

| Item | Verdict | Evidence |
|---|---|---|
| **SHELL-1 — viewport hover tooltip removed** | **PASS** | `r3-shell-empty-hover.png`, `r3-shell-scene.png`: pointer over the viewport produces no `Navigate: …` tooltip; the full toolbar is visible (`Import`, disabled `Repair`/`Export`, icon Undo/Redo, `Fit view`, `Flat`\|`Smooth`, `Move`\|`Rotate`\|`Scale`, `+ Add ▾`) at 1280. The old toolbar-occlusion defect is gone. |
| **SHELL-2 — error banner inset away from orientation** | **PASS** | `r3-props-validation.png`: banner sits below the top-right `+X/+Y/+Z` pills (banner y≈114–164; pills y≈82–104), no overlap or border collision; same clear separation at 960×600 in `r3-props-960.png`. |
| **SHELL-3 / P0-4 — status bar three-zone anchoring** | **PASS (1280 and 960)** | `r3-props-selected.png`, `r3-props-960.png`, `r3-menu-modify.png`: left dot + message (`Selected "box".`, `Selection cleared.`), centre shield + `Repair: "box" — watertight` / `Repair: none selected`, right gauge + Diagnostics **right-aligned to the right edge** (`idle \| 264 tris \| 2 objects` ending x≈1274 at 1280; `idle \| 264 tris \| 2 objects` ending at the 960 edge). Long object name (`high_genus_100k`) at **960** was not separately re-captured in R3 — it was verified at 1280 in the shell pass and the 1280 right-alignment holds here; mark long-name-at-960 **not separately captured**. |
| **UI-T5 — Properties empty state** | **PASS** | `r3-shell-empty-hover.png`: centred icon, `Nothing selected`, `Select an object in the viewport or list to edit its properties.`, hint line `M Move · R Rotate · S Scale · Ctrl+D Duplicate`; no stray old copy; panel fixed at 280 px. |
| **UI-T5 — Properties selected state** | **PASS (with P2 deviations)** | `r3-props-selected.png`, `r3-props-sections.png` (2× zoom inspected): fixed 280 px panel; collapsible `Object` / `Transform` / `Snapping` / `Colour`; Object rows (`Selected: 1 object`, Name `box`, Bounding box `30 × 30 × 30 mm`, Volume `27,000.0 mm³`, Triangles `12`); grouped X/Y/Z rows with red/green/blue axis chips, right-aligned DragValue boxes; `Lock proportions` beside Scale; Snapping controls (`Snap mode` = `Grid`, `Snap step (mm)`, `Snap to object`, `Snap now`); Colour swatch + `Hex colour` `#B8C2D4`; thin scrollbar present. **P2 deviations:** unit suffixes (`mm`, `°`) appear once in the row headers (`Position  mm`, `Rotation  °`) rather than inside each field as specced; Z fields sit close to the panel's right edge. |
| **UI-T5 — inline validation** | **FAIL (R3-1)** | `r3-props-validation.png`: entering `0` in Scale X reverts the value to `1` and raises the global error banner + red status pill `Scale factors must be positive numbers.`, but the Scale X field keeps the **teal focus border**, shows **no red invalid border**, and there is **no inline message under the field**. Only global feedback exists; UX_SPEC §6's inline field error is not implemented. See R3-1. |
| **UI-T6 — menus (File/Edit/Add/Combine/Modify/Help)** | **PASS** | `r3-menu-file.png`: `New Ctrl+N`, `Open… Ctrl+O`, `Open Recent ▸`, sep, `Save Ctrl+S`, `Save As… Ctrl+Shift+S`, sep, `Import… Ctrl+I`, `Export… Ctrl+E` (dimmed on empty scene), sep, `Quit Ctrl+Q`. `r3-menu-edit.png`: `Undo Ctrl+Z`, `Redo Ctrl+Y`, sep, `Duplicate Ctrl+D`, `Delete Del`, sep, `Preferences…`; disabled items dimmed. `r3-menu-add.png`: `Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge`. `r3-menu-combine.png`: `Merge…`, `Subtract…`, `Intersect…` all dimmed with empty selection. `r3-menu-modify.png`: `Repair`, `Cut…`, `Hollow…`, `Simplify…`, `Emboss…` dimmed, sep, `Settle ▸` dimmed, `Image to Lithophane…` enabled; status bar `Repair: none selected`. `r3-menu-help.png`: `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`, sep, `About Fettle` (rename honoured). Shortcut hints right-aligned in monospace muted, separators visible, disabled rows genuinely dimmed (see retracted R3-2). P2: Add menu measures ~160 px wide < 220 px spec minimum. |
| **UI-T6 — `Help ▸ Keyboard shortcuts` dialog** | **PASS (with R3-3)** | `r3-dialog-shortcuts.png`: new dialog shell, title `Keyboard shortcuts`, header `Shortcut` / `Action`, 17 rows in spec order, separator, accent primary `Close` right; fits 800 px height; all rows readable. R3-3 (P2): shortcut column is too narrow for the longest labels — see below. |
| **UI-T6 — `+ Add ▾` palette** | **PASS** | `r3-add-palette.png`: anchored below the toolbar button, 2×3 cards with shape icons; labels `Add Box`, `Add Cylinder`, `Add Sphere`, `Add Cone`, `Add Torus`, `Add Wedge`; exact sublabels `20 × 20 × 20 mm`, `r 5 · h 10 mm`, `r 5 mm`, `r 5 × h 10 mm`, `R 10 · r 3 mm`, `20 × 20 × 10 mm`; clean spacing, no clipping, Esc closes. |
| **About Fettle (Help item only)** | **Menu item PASS / dialog deferred T8** | `r3-dialog-about.png` opens from `Help ▸ About Fettle`; old content/chrome remains (`Version 0.2.0`, plain `MIT License`, no copyright/icon, default secondary `Close`) — T8 scope, not counted. |

---

## 3. Defects

### R3-1 — Inline field validation is not shown (P1)

- **What's wrong:** Setting Scale X to `0` is rejected (value reverts to `1`, scene unchanged) and the app reports `Scale factors must be positive numbers.` only in the global error banner and the red status pill. The offending field keeps the **teal focus border**, has no red invalid border, and no error message is rendered directly under the field; the field is not visually marked as the source of the error.
- **Where:** Properties field rendering/validation in `crates/app/src/lib.rs` (T5 Transform fields); `docs/ui-fix/shots/r3-props-validation.png`; contract in UX_SPEC §6 (inline field error, red border, message under field).
- **Why it matters:** with four fields per row and the error banner across the viewport, users must hunt for which field failed; the teal focus border reads as "valid/active". Inline validation was an explicit T5 acceptance criterion.
- **Fix:** on parse/range failure for the edited field, draw the field border `#FF6B5A` (1.5 px) and render the field error text in `theme::ERROR` 12 px directly below the row (e.g. `Scale factors must be positive numbers.` under the Scale row; `Position X (mm) must be a number.` under Position). Keep the DOM value until the user leaves/reverts (or revert value but keep the error state tied to the field until next edit/selection change); clear the inline error on the next valid value, blur/Enter success, or selection change. Keep the status-bar error pill; the global banner can stay or be suppressed for field-only errors so the message is not duplicated. Verify at 280 px panel width (no horizontal clipping) and at 960×600 with scroll.

### R3-2 — Modify-menu disabled gating on empty scene: **WITHDRAWN, not a defect**

- **What actually happened:** while reviewing the six-menu montage, the downscaled 6-up preview made the `Modify` menu rows appear at enabled brightness, so I initially logged a suspected gating bug. On re-checking the **full-resolution** `r3-menu-modify.png` (Objects (0), status `Selection cleared.` / `Repair: none selected`), the rows `Repair`, `Cut…`, `Hollow…`, `Simplify…`, `Emboss…`, `Settle ▸` are clearly **dimmed grey**; only `Image to Lithophane…` is enabled (bright). Code confirms the gating: `sel_any` / `one` are computed from the scene selection at `crates/app/src/lib.rs:3921–3923`, passed to `menu_item(..., sel_any, Some("Select an object first."), ...)` / `menu_item(..., one, Some("Select one object first."), ...)` at `:3924–3952`, and `Settle ▸` is wrapped in `add_enabled_ui(one, …)` at `:3954–3992`. Disabled item text is `dimmed(TEXT_PRIMARY, false)` via `menu_item` (`:1377–1426`). **No fix required.** (Disabled-item hover tooltips were not hover-exercised in this pass; code attaches them at `:1414–1416` and `:4001–4003`.)

### R3-3 — Keyboard shortcuts dialog: shortcut column too narrow for longest entries (P2)

- **What's wrong:** in `r3-dialog-shortcuts.png` the shortcut column is ~130 px wide; long entries almost touch the Action column. At 2× zoom, `Delete / Backspace` leaves only ~4–5 px before `Delete selection`; `Ctrl+Y / Ctrl+Shift+Z` before `Redo` and `F / F6 / double-click MMB` before `Fit all visible objects` are similarly cramped, with no consistent gutter.
- **Where:** Keyboard shortcuts dialog table layout (T6, `Dialog::KeyboardShortcuts` rendering in `crates/app/src/lib.rs`); `docs/ui-fix/shots/r3-dialog-shortcuts.png`.
- **Why it matters:** the table reads as collided even though no glyphs overlap; a keyboard reference should scan cleanly in two columns.
- **Fix:** widen the shortcut column to ~200 px (or right-align shortcuts in a 190 px fixed column with 16 px column gap), keep Action left-aligned; if dialog width must stay 520 px, reduce shortcut label strings to one canonical combo per row (e.g. `Ctrl+Y` and a separate `Ctrl+Shift+Z` row, or `Del / Backspace`). Re-check the three longest rows at 1280×800 and 960×600.

---

## 4. P2 notes (non-blocking)

- **Unit suffixes in Properties:** `mm` / `°` appear once in row headers (`Position  mm`, `Rotation  °`) rather than inside each DragValue field; spec lists per-field suffix. Readable today; align with spec during the next Properties pass.
- **Modify menu vertical density / disabled tips:** dimming now matches spec; consider verifying the disabled hover tips (`Select an object first.` / `Select one object first.`) with a pointer-hover screenshot in Round 4.
- **Add menu width:** `r3-menu-add.png` is ~160 px wide, narrower than the 220 px minimum in UX_SPEC; harmless but inconsistent with the other menus. Set `min_width(220.0)` for consistency.
- **Onboarding tooltip overlap:** when the pointer rests on the onboarding card's `Import a model…` button, its tooltip `Import a model (Ctrl+I)` paints over the chips row (`Box/Cylinder/…`); egui default placement below the button. Acceptable transient, but consider suppressing the tooltip on the onboarding button or placing it above.
- **Unchecked `Lock proportions` checkbox:** the unchecked box is a very dark square with faint border next to the label; slightly increase border contrast for discoverability.
- **`+ Add ▾` palette:** sublabels use `·` separators and the `×` multiplication glyph consistently; good as-is. Hover affordance on cards was not exercised in this pass (pointer remained on the toolbar button).
- **Old dialog chrome:** `r3-dialog-about.png` remains default-egui look while `Keyboard shortcuts` uses the new shell; expected until T8 restyles dialogs, note for Round 4 consistency review.
- **Black bottom-centre rectangle:** capture artefact only; ignored.

---

## 5. Rulings check

| Ruling | Status | Evidence |
|---|---|---|
| **D-UI-3** — Help links to `https://github.com/sheppe/Fettle` on `main` | **Honoured (code-verified)** | `crates/app/src/lib.rs:1301–1304`: `USER_GUIDE_URL = "https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md"`, `TROUBLESHOOTING_URL = "https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md#troubleshooting--faq"`, `REPORT_ISSUE_URL = "https://github.com/sheppe/Fettle/issues/new/choose"`. Help menu wires `User guide` → `USER_GUIDE_URL`, `Troubleshooting` → `TROUBLESHOOTING_URL`, `Report an issue` → `REPORT_ISSUE_URL` at `:4022–4037`; `About Fettle` → `Dialog::About` at `:4039–4041`. URLs not opened externally in this pass. |
| **D-UI-7** — labels/Icon-only/accessible/status micro-labels | **Honoured visually** | `r3-shell-empty-hover.png`, `r3-props-selected.png`: Undo/Redo icon-only (no visible text) in toolbar; `+ Add ▾` palette labels `Add Box`…`Add Wedge` with exact sublabels; status bar has no visible `Status`/`Repair summary`/`Diagnostics` micro-labels while values remain exact (`Repair: none selected`, `idle \| 264 tris \| 2 objects`). Accessible names not re-queried in this visual pass (harness owns). |
| **D-UI-1** — `Cancel operation` label / 32 px | **Previously honoured; no change in R3** | Busy card not recaptured in R3; `shell-busy.png` (Round 2) stands. |
| **D-UI-5** — no Compass toolbar control | **Honoured** | `r3-shell-empty-hover.png`, `r3-props-selected.png`: no Compass in toolbar; View group is `Fit view` + `Flat \| Smooth`. |
| **D-UI-6** — tokens / theme helper | **Honoured (visual)** | Tokens visible across menus, Properties, toolbar, palette; `fettle_app::install_ui_theme` remains re-exported (`crates/app/src/lib.rs:14`). |

---

## 6. Summary for the team

- **Shell pass now closes:** SHELL-1, SHELL-2 and SHELL-3/P0-4 all PASS visually at 1280 and 960 (700-px blank-right status defect gone; Diagnostics right-anchored; error banner clear of orientation pills; toolbar no longer occluded on viewport hover).
- **T5 Properties** substantially lands: fixed 280 px, collapsible sections, grouped axis fields, exact labels, palette, scroll, empty state. **Only blocker: R3-1 inline field validation/red border is missing.**
- **T6 menus** land: all six menus, shortcut hints, separators, correct disabled states (R3-2 withdrawn on full-res check), Help items + code-verified URLs, new Keyboard shortcuts dialog, correct `+ Add ▾` palette. **Only polish defect: R3-3 shortcut column width.**
- **Next round (R4/UX):** after engineer fixes R3-1 and R3-3, review T7–T10 (orientation compass/scale bar/nav-hint line, dialog shell + Preferences/About, selection/gizmo, Simplify dialog) and re-capture long-name-at-960.
