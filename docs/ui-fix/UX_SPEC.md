# Fettle UI-1 — UX specification (tokens, widget contracts, copy)

**Owner:** @ux-designer · **Status:** normative for UI-T0 … UI-T10 · **Source:** [`docs/ux-review/UI_REVIEW.md`](../ux-review/UI_REVIEW.md) Round 1 + Round 2 and [`docs/ui-fix/PLAN.md`](PLAN.md)
**Scope:** presentation and copy in `crates/app` only. No engine/kernel/ops/scene/CLI semantics change. Existing pinned honesty strings, busy formats, result wording and keyboard/mouse semantics stay unless explicitly listed here or in `docs/phase3/ux.md` §UI-1.

How to read: every value/string below is exact. Hex colours are sRGB. Pixel values are egui logical points. Strings in backticks are the complete visible/accessibility copy unless shown as a `{placeholder}` template. Where an existing accessibility label is kept while the visual presentation changes, it is called out explicitly.

---

## 1. UI-T0 — Design tokens

Install once at app startup (helper shared by the binary and kittest harnesses, e.g. `fettle_app::install_ui_theme(&ctx)`), before the first frame. No widget may override these values ad hoc except the specific exceptions listed in T2–T10.

### 1.1 Palette

| Token | Hex | Use |
|---|---|---|
| `surface.window` | `#15171B` | Window/root background behind panels |
| `surface.panel` | `#1C1F25` | Objects panel, Properties panel, toolbar, menu bar, status bar, modal cards |
| `surface.viewport` | `#0E1116` | 3D viewport clear colour |
| `surface.input` | `#12151A` | Text fields, numeric fields, combo boxes, slider tracks base |
| `surface.raised` | `#262B34` | Default buttons, inactive segments, chips, menu dropdown background |
| `surface.hover` | `#303744` | Hovered button/row/menu item |
| `surface.pressed` | `#363E4D` | Pressed/active neutral control |
| `border.subtle` | `#2C323C` | Panel dividers, separators, control borders, menu/dropdown borders, card borders |
| `border.strong` | `#3A4352` | Focused neutral input border when not accent-focused |
| `text.primary` | `#E7EAF0` | Body text, values, headings, active labels |
| `text.secondary` | `#B1BAC7` | Labels, hints, instructional copy, inactive tabs, menu items |
| `text.muted` | `#8E99A8` | Metadata, timestamps, disabled-adjacent captions, scale-bar text (never instructions) |
| `accent` | `#2FB6A8` | Primary buttons, active segmented controls, selection rim, progress fill, focus ring |
| `accent.hover` | `#3AC7B8` | Hover on accent controls |
| `accent.on` | `#0B1F1C` | Text/icon on accent fill |
| `accent.soft` | `rgba(47, 182, 168, 0.16)` | Selected row background, subtle current-selection tint |
| `warning` | `#F0B24A` | Warning banner/dot, primary-object badge (same amber family) |
| `error` | `#FF6B5A` | Error text, error dot, invalid field border, error banner border |
| `error.bg` | `rgba(255, 107, 90, 0.14)` | Error pill/banner background |
| `error.danger` | `#B33A30` | Destructive button fill (e.g. `Discard`, `Delete` confirmation); text `#FFFFFF` |
| `success` | `#58C48A` | Success/ok status dot, watertight indicator |
| `axis.x` | `#E5534B` | X axis chip, gizmo X handle, orientation X label |
| `axis.y` | `#57B85C` | Y axis chip, gizmo Y handle, orientation Y label |
| `axis.z` | `#4A8FE7` | Z axis chip, gizmo Z handle, orientation Z label |
| `modal.scrim` | `rgba(9, 11, 15, 0.72)` | Modal backdrop |
| `card.scrim` | `rgba(20, 24, 33, 0.92)` | Onboarding card / progress card / floating chips |
| `viewport.grid` | `#9FB3C8` at alpha 0.12 | Regular grid lines |
| `viewport.grid.major` | `#9FB3C8` at alpha 0.22 | Every 5th major grid line |
| `viewport.bed` | `#2FB6A8` at alpha 0.40, 1.5 px | Print-bed perimeter outline |
| `viewport.bed.fill` | `rgba(47, 182, 168, 0.04)` | Print-bed fill |

Contrast requirements (verified for these values): `text.primary` 13.7:1, `text.secondary` 8.4:1, `text.muted` 5.7:1 on `surface.panel`; `accent` 6.6:1 on `surface.panel`; `accent.on` on `accent` 6.8:1; white on `error.danger` 5.9:1. Never place `text.muted` on `surface.viewport` for instructional copy (use `text.secondary` or a card scrim).

### 1.2 Typography

Use the default proportional family (with the existing fallback font installer kept). Where the font has a single weight, "semibold" = `RichText::strong()` plus the stated size; never fake weight with strokes. Tabular numerals for Diagnostics, scale/position fields and numeric values.

| Style | Size px | Weight | Line height px | Where |
|---|---|---|---|---|
| `dialog_title` | 17.0 | semibold | 24 | Modal titles (`Preferences`, `Simplify`, `About Fettle`, new `Keyboard shortcuts`) |
| `panel_title` | 15.0 | semibold | 20 | `Objects`, `Properties`, About product name `Fettle` |
| `section_label` | 12.0 | semibold | 16 | Properties/Preferences section headers (`Object`, `Transform`, `Snapping`, `Colour`, `Navigation`, `Camera`) — Title Case, not uppercase |
| `body` | 13.5 | regular | 19 | Default labels, values, hints, banner/card messages |
| `body_strong` | 13.5 | semibold | 19 | Selected object name, progress-card main line, empty-state titles |
| `small` | 11.5 | regular | 16 | Footnotes (`Applies immediately.`), formats footer, metadata, scale-bar label |
| `button` | 12.5 | medium/semibold | 18 | Toolbar/menu cells, dialog buttons, segmented labels |
| `mono` | 12.5 | regular monospace | 18 | Diagnostics numbers, hex field, numeric fields |

egui text-style mapping: `Heading` = 15.0, `Body` = 13.5, `Button` = 12.5, `Small` = 11.5, `Monospace` = 12.5; dialog titles use explicit `FontId::proportional(17.0)` + strong. `line_height` set via `TextStyleExt`/`line_height` factor so body line height = 19 px (`13.5 × 1.407`). Do **not** use `RichText::weak()` for instructions or empty-state copy; use `text.secondary` / `text.muted` explicitly. `.weak()` is allowed only for non-essential metadata (timestamps, version/commit aside from About's body).

### 1.3 Spacing, shape, elevation

| Token | Value |
|---|---|
| `space.xs / sm / md / lg / xl` | 4 / 8 / 12 / 16 / 24 px |
| `panel.padding` | 12 px all sides (Objects/Properties body); 8 px horizontal for toolbar/status/menu bars |
| `item_spacing` | `vec2(8, 6)` default; 8 px vertical gap inside forms; 16 px between dialog sections |
| `control.height` | 30 px toolbar buttons/segmented controls; 32 px dialog footer buttons; 28 px text/numeric inputs, combo boxes, check/radio rows; 30×30 px icon buttons |
| `radius.small` | 4 px (chips, badges, progress bar track, pills) |
| `radius.control` | 6 px (buttons, inputs, segmented group, cards, banners) |
| `radius.modal` | 10 px (modal card, onboarding card, progress card) |
| `border.width` | 1.0 px default; 1.5 px invalid field; 2.0 px accent focus ring; 2.5 px selection rim |
| `focus.ring` | 2 px `accent` (`#2FB6A8`) outer stroke, 2 px offset, visible on keyboard focus for every interactive widget |
| `shadow` | Do not add drop shadows except modal/progress card optional 1 px `border.subtle` plus `rk_rect`; no blur effects required |
| Panel widths | Objects **240 px** fixed (empty and populated); Properties **280 px** fixed; viewport takes remaining width |
| Bars | Menu bar 28 px; toolbar 40 px; status bar 30 px |
| Window | Inner 1280×800 default; minimum 960×600 |

---

## 2. UI-T1 — Empty Objects panel

- `Objects` header row: `Objects` at `panel_title` (`#E7EAF0`) + count in `small` `text.muted` as `(0)` / `(2)` with 6 px gap; 12 px padding top/left; header row height 24 px.
- **Width is 240 px in both empty and populated states.** Apply `ui.set_min_width(240.0)` (and keep the panel's min/max width at 240) before any early branch; keep the empty placeholder inside the body rather than returning before the width is applied. Pixel check on screenshots: left panel separator at x = 240 (±1) for both empty and populated.
- Empty body (vertically starts 12 px below separator): primary line **`No objects yet.`** (`body`, `text.secondary`); second line **`Imported models and primitives appear here.`** (`small`, `text.muted`, wrapped at panel width − 24 px). No button in the panel (the onboarding card owns the primary CTA).
- Populated rows: 28 px min row height, 8 px left indent, 24 px between rows; keep existing accessible checkbox label `Show {name}`. Row hover `surface.hover`, selected styling per T9. Do not collapse the panel when the last object is deleted.

---

## 3. UI-T2 — First-run onboarding card

- Paint **after** the grid, axes and selection overlays so no grid/axis line crosses the card.
- Geometry: 440 × 220 px card, centred horizontally in the viewport and vertically at 46% of viewport height (slightly above centre); `surface.panel`/`card.scrim` fill, 1 px `border.subtle`, 8 px radius, 24 px padding, 8 px gap between blocks.
- Exact copy and order, top to bottom:
  1. Eyebrow/wordmark row: 20×20 px Fettle mark (`assets/icon.svg` motif/embedded icon) + **`Fettle`** at `small` semibold `accent` (letterspacing not required).
  2. Title: **`Start a model`** — 17 px (`dialog_title`), semibold, `text.primary`.
  3. Subhead: **`Import a model or drop a file here`** — `body`, `text.secondary`.
  4. Primary button: **`Import a model…`** — accent fill `#2FB6A8`, text `accent.on`, 32 px height, 176 px min width, 6 px radius, icon (folder/import) optional; tooltip `Import a model (Ctrl+I)`; opens the existing import picker flow.
  5. Secondary group label: **`Add primitive`** — `small`, `text.secondary`, then one row of six chips (28 px height each, 6 px gap, 8 px horizontal padding, `surface.raised`, hover `surface.hover`, 1 px `border.subtle`, 6 px radius, `button` style `text.primary`). Visible and accessible chip labels, left to right: **`Box`**, **`Cylinder`**, **`Sphere`**, **`Cone`**, **`Torus`**, **`Wedge`**. Tooltips: `Add Box — default 20 × 20 × 20 mm`, `Add Cylinder — default radius 5 mm, height 10 mm`, `Add Sphere — default radius 5 mm`, `Add Cone — default radius 5 mm, height 10 mm`, `Add Torus — default major radius 10 mm, minor radius 3 mm`, `Add Wedge — default 20 × 20 × 10 mm`. Clicking a chip calls the same add action as the existing primitive items.
  6. Footer: **`STL · OBJ · PLY · 3MF · .fettle`** — `small`, `text.muted`, centred.
- Delete the old floating copy `Drag a model here, or use File ▸ Import…` and `…or add a primitive: Box, Cylinder, Sphere, Cone, Torus, Wedge.` from the empty viewport. Keep the drop overlay copy (`Drop to import` / `Drop {n} files to import`) unchanged.
- Card is shown only when `scene.objects.is_empty()` (and no modal dialog is open); hidden while a modal is open; comes back if the scene is emptied via New.

---

## 4. UI-T3 — Toolbar rebuild

Bar: 40 px high, `surface.panel`, bottom 1 px `border.subtle`, 8 px horizontal padding, single horizontal row, vertically centred, **no wrapping at 1280 or 960 px** (total intrinsic width ≤ 820 px; do not use `horizontal_wrapped`). Groups separated by 1 px vertical separators 20 px tall in `border.subtle` with 8 px margin each side; 8 px gap inside groups. Controls 30 px high, 6 px radius, `button` text style. Disabled = text/icon at 38% opacity, tooltip explains why.

Exact groups, left to right:

| Group | Control | Visible label / form | Accessible/test label | Tooltip | Behaviour/notes |
|---|---|---|---|---|---|
| File | Import | icon (folder-arrow) + `Import` | `Import` | `Import a model (Ctrl+I)` | Existing import flow. Secondary button (`surface.raised`). |
| File | Export | icon (box-arrow) + `Export` | `Export` | `Export the scene (Ctrl+E)` | Opens existing Export dialog. Enabled iff ≥1 visible object; disabled tooltip `Nothing to export — the scene is empty.` |
| Edit | Undo | icon-only 30×30 (curved left arrow) | `Undo` (AccessKit/widget label; no visible text) | `Undo (Ctrl+Z)`; disabled `Nothing to undo` | Existing undo; disabled when depth 0. |
| Edit | Redo | icon-only 30×30 (curved right arrow) | `Redo` (no visible text) | `Redo (Ctrl+Y)`; disabled `Nothing to redo` | Existing redo; disabled when depth 0. |
| View | Fit view | icon (fit frame/cube) + `Fit view` | `Fit view` | `Fit view (F6 or F)` | Existing fit action and label must stay `Fit view`. |
| View | Shading segmented | two-segment control, labels `Flat` \| `Smooth` | `Flat`, `Smooth` | `Flat shading` / `Smooth shading` | Active segment: `accent` fill, `accent.on` semibold; inactive: `surface.raised` `text.secondary` hover `surface.hover`. Replaces `Shading: Flat` / `Shading: Smooth`. |
| Transform | Mode segmented | three-segment control, labels `Move` \| `Rotate` \| `Scale` | `Move`, `Rotate`, `Scale` | `Move — M`, `Rotate — R`, `Scale — S` | Always present, even with nothing selected; active segment accent fill. Keep existing M/R/S shortcuts and `Move mode.`/`Rotate mode.`/`Scale mode.` status lines. Remove the duplicate `Gizmo Move Rotate Scale` control from `draw_gizmo`. |
| Add | Palette trigger | `+ Add ▾` | `+ Add ▾` | `Add a primitive (Box, Cylinder, Sphere, Cone, Torus, Wedge)` | Opens anchored popover below the button. Secondary button; chevron rotates/indicates open state. |

**`+ Add ▾` palette contents** (popover, not a menubar list): 296 px wide, 2 columns × 3 rows, 8 px padding/gap, `surface.panel` fill, 1 px `border.subtle`, 8 px radius, shadow optional. Each item is 132×60 px, `surface.raised`, hover `surface.hover`, radius 6, with a small shape glyph on the left, label in `button` style `text.primary`, and a 11.5 px `text.muted` default-size sublabel. Item labels (accessible and visible; keep exact, including `Add`):

| Item label | Sublabel | Tooltip |
|---|---|---|
| `Add Box` | `20 × 20 × 20 mm` | `Add Box — default 20 × 20 × 20 mm` |
| `Add Cylinder` | `r 5 · h 10 mm` | `Add Cylinder — default radius 5 mm, height 10 mm` |
| `Add Sphere` | `r 5 mm` | `Add Sphere — default radius 5 mm` |
| `Add Cone` | `r 5 × h 10 mm` | `Add Cone — default radius 5 mm, height 10 mm` |
| `Add Torus` | `R 10 · r 3 mm` | `Add Torus — default major radius 10 mm, minor radius 3 mm` |
| `Add Wedge` | `20 × 20 × 10 mm` | `Add Wedge — default 20 × 20 × 10 mm` |

Clicking an item adds the primitive and closes the palette; Esc and click-outside close it. The menubar `Add` menu keeps its existing six labels (`Box`…`Wedge`). **Do not** keep the six `Add …` buttons in the toolbar row. The toolbar's View group has no separate compass button: the orientation compass is the T7 viewport widget.

**Intentional toolbar renames/relocations (harness contract):**
- `Shading: Flat` → **`Flat`**; `Shading: Smooth` → **`Smooth`**.
- `Add Box` … `Add Wedge` remain exact labels but move from the toolbar row into the `+ Add ▾` palette (tester opens the palette first) and remain in the `Add` menu as `Box`…`Wedge`.
- `Import`, `Repair` keep exact labels; `Fit view` keeps its exact label; `Undo`, `Redo` keep exact accessible labels while becoming icon-only visually.
- `Move`, `Rotate`, `Scale` keep exact labels and tooltips and become persistent toolbar segments; the viewport overlay copies are removed.
- New toolbar labels: `Export`, `+ Add ▾`, `Flat`, `Smooth`.

Repair button: keep label `Repair`, icon optional (wrench/spark), tooltip `Repair the selected object`; enabled with `surface.raised` + `accent` 1 px border and `text.primary` semibold; disabled at 38% opacity with tooltip `Select an object to repair.`.

---

## 5. UI-T4 — Status bar, busy progress card, error banner

### 5.1 Status bar (30 px high)

Surface `surface.panel`, top 1 px `border.subtle`, 8 px horizontal padding, single row, 3 zones:

1. **Left / notifications (flexible width, min 220 px at 960):** 8 px status dot + status message. Dot colours: neutral/info `text.muted`; error `error`; warning `warning`; success `success`. Message `body` 13.5 px `text.primary`; on error, message text `#FFD7D2` wrapped in an error pill: `error.bg` background, 1 px `rgba(255,107,90,0.45)` border, 4 px radius, 6×2 px padding, error dot. Warning pill uses `rgba(240,178,74,0.12)` background, 1 px `rgba(240,178,74,0.45)` border, amber dot. Single line, ellipsis when narrower than full text; **hover tooltip always shows the full untruncated message**. No visible `Status` micro-label.
2. **Repair summary (fixed 220 px, separated by 1 px `border.subtle` 16 px tall, 8 px side margins):** 14 px shield/check icon (`success` when watertight, `warning` when issues) + value text `body` 12.5 px `text.secondary`, ellipsis + hover tooltip full value. Accessible label on the icon/group: `Repair summary`. Value copy stays exactly the existing `Repair: none selected` / `Repair: "box" — watertight` / `Repair: "box" — 1 issue remaining (…)` family. No visible `Repair summary` word.
3. **Diagnostics (fixed 270 px, right aligned, 8 px right padding):** 14 px gauge/info icon (`text.muted`, tooltip `Renderer: {adapter} ({backend})`, accessible label `Diagnostics`) + value `mono` 12 px `text.secondary`, tabular numerals, no ellipsis at 960. Value strings stay exactly:
   - idle: `idle | {tris:,} tris | {n} objects`
   - active: `{fps} fps · {ms:.1} ms | {tris:,} tris | {n} objects`

**Display-name rule:** where a status message contains a file path (e.g. `Opened …`, `Saved …`, `Imported …`), the visible status shows the file's display name (`boxcyl.fettle`) rather than the path; the hover tooltip shows the complete original message with full path. Other result/error wording is unchanged.

### 5.2 Busy progress card (replaces status-bar busy UI)

When a long operation is running (`busy_text()` is Some), show a viewport **top-centre progress card** instead of writing busy text/Cancel into the status bar. The status-bar left zone keeps the previous status line (dimmed to `text.secondary` while busy) and shows no busy text/Cancel button.

- Card geometry: top = viewport top + 12 px, horizontally centred in viewport; width 380 px (min 320 / max 420); min height 84 px; padding 12 px 14 px; `card.scrim`/`surface.panel` fill, 1 px `border.subtle`, 10 px radius; sits above viewport content/gizmo, below modal dialogs; hidden while a modal dialog is open (modal covers it).
- Row 1: 16 px animated spinner glyph (existing Braille spinner or painted arc, `accent`) + pinned busy text in `body_strong` 14 px `text.primary`, with the percent token coloured `accent` when present; **copy is unchanged** — exact formats:
  - `Simplifying… {pct}% · {elapsed:.1} s` (e.g. `Simplifying… 42% · 3.1 s`)
  - `Importing… {pct}%` / `Importing… {elapsed:.1} s`
  - `Subtracting… {elapsed:.1} s` / `Merging… {elapsed:.1} s` / `Intersecting… {elapsed:.1} s`
  - `Repairing… {elapsed:.1} s`
  - `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`
  - `Simplifying… {elapsed:.1} s` only as the pre-first-progress-tick fallback
  - `Hollowing… {elapsed:.1} s` / `Cutting… {elapsed:.1} s` / `Embossing… {elapsed:.1} s` / `Creating lithophane… {elapsed:.1} s` / `Settling… {elapsed:.1} s`
  - Right side of row 1: **`Cancel operation`** (exact pinned label; do **not** rename it to `Cancel`), a real button 32 px high, min width 112 px, secondary style (`surface.raised` fill, 1 px `accent` border, `text.primary`; hover `accent.soft`), shown only for cancellable ops (Simplify / async booleans). For non-cancellable ops show the existing weak text `Cancel unavailable` (12 px `text.muted`, not a button) with tooltip `This operation cannot be cancelled.`
- Row 2: 4 px high progress bar spanning card inner width (below row 1 with 10 px gap): track `surface.input`/`#2C323C`, fill `accent`; determinate width `{pct}%` for Simplify/Import/Deep repair round fraction (round/max_rounds); for time-only ops show an indeterminate highlight band sweeping 20–35% width over the track. No fake percentages.
- Row 3 (optional if space; 16 px): `small` `text.muted` single line, `Press Esc?` no — do not add new keyboard behaviour. Keep card height 84 px; no extra row required.
- Completion/cancel: card disappears; final result/status appears in the status bar as before (`Cancelled. Scene unchanged.` on cancel, existing result copy on success); errors raise the error banner below.
- The `async_progress()`/`busy_text()` API returns the same pinned strings as before (tester checks remain valid); only the on-screen placement changes.

### 5.3 Error/warning banner (dismissible)

- Whenever `set_status(message, true)` is called (operation/import/export/validation error) or a warning status is shown, display a banner at the top-centre of the viewport: width `min(720 px, viewport_width − 64 px)`, top = viewport top + 12 px (moves to +76 px below the progress card when a busy card is visible), 10×8 px padding, 8 px radius, error: `error.bg` fill + 1 px `error` border; warning: `rgba(240,178,74,0.12)` + 1 px `warning` border. Leading 16 px warning/error icon in `error`/`warning`; message `body` 13.5 px `text.primary` (wrap up to 2 lines; if longer, truncate with tooltip full text); trailing icon-button 28×28 with accessible label **`Dismiss`**, tooltip **`Dismiss notification`**. Clicking `Dismiss` or `Esc` while no modal is open dismisses the banner; a new error replaces the message; a successful action clears it. Banner is non-blocking (does not disable viewport). Exact message copy is the existing error/warning string — no new prefixes. The status bar still records the short message with error pill styling.
- Modal dialogs use their own inline field errors (T8/T10); they do not also raise a viewport banner for field validation.

---

## 6. UI-T5 — Properties panel

- Width 280 px fixed; 12 px padding; body always inside `ScrollArea::vertical()` (scrollbar 8 px wide, `surface.raised` thumb, visible on hover/overflow). Panel header `Properties` `panel_title`; section headers are collapsible buttons spanning content width: chevron (`▾` expanded / `▸` collapsed) + label at `section_label` (`text.primary`), 40 px header hit row (row height 32 px + 8 gap), hover `surface.hover`; state persists for the session. Defaults: `Object` expanded, `Transform` expanded, `Snapping` collapsed, `Colour` expanded. Do not show section headers when nothing is selected.
- **No-selection empty state** (centred horizontally at top 24 px inside panel, 180 px wrap width): 24 px cursor/box icon (`text.muted`), title **`Nothing selected`** (`body_strong`, `text.primary`), body **`Select an object in the viewport or list to edit its properties.`** (`body` 12.5 px, `text.secondary`), hint **`M Move · R Rotate · S Scale · Ctrl+D Duplicate`** (`small`, `text.muted`, with key glyphs in raised 18 px chips optional). Replaces the old single-sentence copy.
- **`Object` section:** keep the existing rows/copy `Selected: 1 object` / `Selected: {n} objects`, `Primary: {name}`, and label/value rows `Name`, `Bounding box`, `Volume`, `Triangles`; labels `small` 12 px `text.secondary`, values `body` 12.5 px `text.primary` in a two-column grid (label col 96 px, value flexible, tabular numerals); row height 22 px. Multi-select: show `n objects` count line as today; keep all existing copy exact.
- **`Transform` section:** three grouped rows, 32 px row pitch:
  - Row 1 heading **`Position`** (12 px `text.secondary`); Row 2 **`Rotation`**; Row 3 **`Scale`** (with `Lock proportions` at the right of the Scale row/label).
  - Each row has three fields: 16 px coloured axis chip (`X` `axis.x`, `Y` `axis.y`, `Z` `axis.z`, 11 px bold, 14 px wide) + numeric field 72 px wide × 28 px high, `surface.input` fill, 1 px `border.subtle` (focus 2 px `accent` ring / `border.strong` if inactive focus), 4 px radius, right-aligned tabular `mono` 12.5 px, suffix: Position ` mm`, Rotation `°`, Scale no suffix (`×` in row label? no; keep plain).
  - Use `egui::DragValue` (speed 0.1 for Position mm and Scale, 0.5 for Rotation deg) or a numeric field with drag scrubbing; Enter/blur commits; Esc reverts to last committed value. Range: Position any finite; Rotation any finite; Scale finite > 0 (existing positive check remains).
  - **Accessible/test names stay exact (stable for harness):** `Position X (mm)`, `Position Y (mm)`, `Position Z (mm)`, `Rotation X (deg)`, `Rotation Y (deg)`, `Rotation Z (deg)`, `Scale X`, `Scale Y`, `Scale Z` — attach via `WidgetInfo::labeled(Role::TextInput, true, …)`/`labeled_by` even though visible row labels are grouped. Clicking/focusing the group label focuses the X field? no requirement.
  - **`Lock proportions`** checkbox: exact label, existing tooltip `When on, editing any scale axis scales all three proportionally (ratios preserved) and the scale gizmo shows only the centre handle.`; placed to the right of the `Scale` label (same row) or directly under the fields if 280 px lacks space — never after Snapping. Behaviour unchanged (R2/R3).
  - Validation: invalid/NaN/zero/negative/infinite scale → status `Scale factors must be positive numbers.`, no change, field gets 1.5 px `error` border + inline message directly under the field **`Scale factors must be positive numbers.`** (11.5 px `text.error`); text non-numeric → field red border + existing status/inline copy `{Field} must be a number.` (e.g. `Position X must be a number.`); focus stays/returns to the invalid field. No transform change on invalid commit.
- **`Snapping` section (collapsed by default):** keep labels and copy exact: `Snap mode` combo (`Grid` / `Vertex` / `Centre`), `Snap step (mm)` field (70 px), `Snap to object` field (fill width), button **`Snap now`** (secondary, 30 px). Error copy unchanged (`self.snap_error`).
- **`Colour` section:** row with 28×28 px rounded colour swatch (4 px radius, 1 px `border.subtle`, clickable, accessible label `Colour swatch`, tooltip `Choose a colour`), label `Hex colour` + field 96 px `mono`, Enter commits (existing `Colour must be a hex value like #C0392B.` error retained; invalid field gets `error` border + inline message). When the popup/grid is open show six 28×28 px preset swatches in a 6-column row with 6 px gap, accessible names `Colour #C0392B`, `Colour #2E86DE`, `Colour #27AE60`, `Colour #F39C12`, `Colour #8E44AD`, `Colour #7F8C8D`; selected preset ring 2 px `accent`; hover 1 px `text.primary`. Large target sizes: each swatch ≥28×28 px.
- **600 px height fit:** with 1280×800 everything fits without scrolling; at 960×600 the `Object` + `Transform` sections fit and `Colour`/`Snapping` are reachable by scrolling; nothing is clipped without a scrollbar. Header/sections never overlap the status bar.

---

## 7. UI-T6 — Menus, shortcut hints, Help

### 7.1 Menu structure and shortcut hints

All menus: dropdown background `surface.raised` (`#262B34`) or `surface.panel` with 1 px `border.subtle`, 6 px radius, 6 px vertical padding, 8 px horizontal item padding, **24 px row pitch**, min width 220 px, shortcut hint right-aligned in `small`/`mono` 11.5 px `text.muted` with 24 px minimum gap from label; icons optional (16 px column) but consistent if used; separator = 1 px `border.subtle` with 6 px vertical margin. Shortcut text is visual only (kittest accessible name remains the item label, e.g. `New`, not `New Ctrl+N` — implement hint as trailing text/secondary label or `.shortcut_text`, keeping query-by-label working where possible; tester may query `New`).

| Menu | Items in exact order (separator shown as `—`) | Shortcut hint |
|---|---|---|
| File | `New`, `Open…`, `Open Recent ▸` | `Ctrl+N`, `Ctrl+O`, none |
| File | — | |
| File | `Save`, `Save As…` | `Ctrl+S`, `Ctrl+Shift+S` |
| File | — | |
| File | `Import…`, `Export…` | `Ctrl+I`, `Ctrl+E` |
| File | — | |
| File | `Quit` | `Ctrl+Q` |
| Edit | `Undo`, `Redo` | `Ctrl+Z`, `Ctrl+Y` |
| Edit | — | |
| Edit | `Duplicate`, `Delete` | `Ctrl+D`, `Del` |
| Edit | — | |
| Edit | `Preferences…` | none |
| Add | `Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge` | none |
| Combine | `Merge`, `Subtract`, `Intersect` | none |
| Modify | `Repair`, `Cut…`, `Hollow…`, `Simplify…`, `Emboss…` | none |
| Modify | — | |
| Modify | `Settle ▸` (`Auto`, `Top`, `Bottom`, `Left`, `Right`, `Front`, `Back`) | none |
| Modify | `Image to Lithophane…` | none |
| Help | `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue` | none |
| Help | — | |
| Help | `About Fettle` | none |

- `Open Recent ▸` keeps its submenu items (recent paths + `Clear Recent`; empty disabled `No recent files`). Long paths truncated in the middle with `…` to 360 px, full path tooltip.
- Disabled rules and tooltips: `Export…` enabled iff ≥1 visible object, disabled tooltip `Nothing to export — the scene is empty.`; `Undo`/`Redo` as today (`Nothing to undo` / `Nothing to redo`); `Duplicate`/`Delete` require selection with tooltip `Select an object first.`; `Combine` items require ≥2 solids with existing tooltip `Select at least 2 objects to {Merge|Subtract|Intersect}.`; `Repair` requires ≥1 selected with tooltip `Select an object first.`; `Cut…`/`Hollow…`/`Simplify…`/`Emboss…` require exactly one selected with tooltip `Select one object first.`; **`Settle ▸` parent is gated by the same `one` (exactly one selected) rule as its children** — disabled at opacity 38% with tooltip `Select one object first.`; `Image to Lithophane…` always enabled. Disabled items still show their shortcut hints in muted text.
- **Rename:** Help `About` → **`About Fettle`** (dialog title already `About Fettle`). All other existing menu labels above stay unchanged.

### 7.2 Help targets

- `User guide` → open `https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md` in the OS browser (no in-app browser).
- `Troubleshooting` → open `https://github.com/sheppe/Fettle/blob/main/docs/user-guide.md#troubleshooting--faq`.
- `Report an issue` → open `https://github.com/sheppe/Fettle/issues/new/choose`.
- `Keyboard shortcuts` → open a new in-app modal titled **`Keyboard shortcuts`** (width 520 px, dialog shell T8), table columns `Shortcut` (mono, 130 px) and `Action` (body), exact rows/order:

| Shortcut | Action |
|---|---|
| `Ctrl+Z` | `Undo` |
| `Ctrl+Y` / `Ctrl+Shift+Z` | `Redo` |
| `Ctrl+N` | `New scene` |
| `Ctrl+O` | `Open .fettle project` |
| `Ctrl+S` | `Save` |
| `Ctrl+Shift+S` | `Save As…` |
| `Ctrl+I` | `Import` |
| `Ctrl+E` | `Export` |
| `Ctrl+D` | `Duplicate selection` |
| `Delete` / `Backspace` | `Delete selection` |
| `Ctrl+A` | `Select all (primary = first)` |
| `M` | `Move mode` |
| `R` | `Rotate mode` |
| `S` | `Scale mode` |
| `F` / `F6` / double-click MMB | `Fit all visible objects` |
| `Esc` | `Close dialog, or clear selection` |
| `Enter` | `Trigger the primary dialog button` |

Footer: single primary **`Close`** at right. Esc and `Close` close the modal.

- `About Fettle` → About dialog (T8).

---

## 8. UI-T7 — Viewport orientation kit, grid, framing, nav hint

- **Orientation compass (replaces `+X`, `+Y`, `+Z` pill buttons):** top-right of viewport, 12 px inset. 96×96 px frame: circular/scrim backdrop `rgba(28,31,37,0.88)`, 1 px `border.subtle`, radius 48 px (or 10 px rounded square if a circular painter is not feasible; use radius 10 px square 96×96). Inside: 64×64 labelled axis triad projected from the current camera yaw/pitch: X line+label `X` (`axis.x`), Y `Y` (`axis.y`), Z `Z` (`axis.z`); 1.5 px lines, 11 px semibold labels at the tips (always readable/on top), origin dot 3 px `text.secondary`. Six clickable 24×24 px invisible/visible hover targets around the compass for the canonical views, each with tooltip and accessible label:
  - `View from right (+X)` → existing +X view (yaw `π/2`, pitch `0.0`)
  - `View from left (−X)` → opposite side (yaw `-π/2`, pitch `0.0`)
  - `View from front (+Y)` → existing +Y view (yaw `0.0`, pitch `PITCH_LIMIT * 0.999`)
  - `View from back (−Y)` → opposite side (yaw `π`, pitch `PITCH_LIMIT * 0.999`)
  - `View from top (+Z)` → existing +Z view (yaw `0.0`, pitch `1.2`)
  - `View from bottom (−Z)` → underside (yaw `0.0`, pitch `-1.2`)
  Hovering a target draws a 1 px `accent` circle/highlight and changes cursor to pointing hand; tooltip `View orientation — click a face to snap the camera` on the widget. Keyboard focusable via Tab with the 2 px accent focus ring; Enter/Space activates.
- **Bed/grid legend + scale bar:** bottom-left of viewport, 12 px inset, stacked vertically bottom-up: scale bar row at bottom, then legend pill above it (8 px gap). Legend pill: `card.scrim` fill, 1 px `border.subtle`, 6 px radius, 6×4 px padding; text **`Bed 200 × 200 mm · Grid 10 mm`** (`small` 11.5 px, `text.secondary`, tabular numerals). Scale bar: horizontal 4 px high bar with 1 px end ticks, colour `text.secondary`, length = projected length of **50 mm** at the camera target depth clamped to 32–160 px; label **`50 mm`** (`small` 11 px, `text.muted`) centred above the bar with 3 px gap. Both sit above grid, below overlays/floating cards; hidden while a modal is open? Legend/scale stay visible (dimmed by modal scrim naturally).
- **Grid & bed rendering:** regular grid lines `#9FB3C8` at alpha 0.12, every 5th line alpha 0.22, distance fade to 40% by the far edge; print-bed 200×200 mm perimeter outline `accent` at alpha 0.40, 1.5 px, fill `rgba(47,182,168,0.04)`; axis origin lines remain red/green/blue but at alpha 0.55 so the model dominates.
- **Default framing:** fit-to-view target = bbox centre; distance chosen so the largest visible bbox extent projects to **70%** of `min(viewport.width, viewport.height)` for a single object (multiple objects: fit overall bbox to 70%). Default camera orientation becomes yaw `0.65` rad (unchanged), pitch **`0.32` rad** (was `0.42`), distance computed by fit; `Fit view`/`F6`/`F`/double-click MMB use the same 70% rule while preserving current yaw/pitch. **Contract delta:** baseline pitch for a fresh camera is `0.32` rad (update any pinned `0.42` expectations, e.g. check 57 math) and fit fills ~70% instead of the old result; all camera invariants (target stable on orbit, clamp ±89°, cursor-anchored zoom ≤0.5 px, no NaN) are unchanged.
- **Dismissible navigation hint line:** viewport bottom-centre, 12 px above the status bar, hidden while any modal dialog is open. Pill: `card.scrim` fill, 1 px `border.subtle`, 6 px radius, 8×5 px padding, 8 px gap; leading 14 px mouse icon `text.muted`; text exactly **`Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`** (`small`, `text.secondary`); trailing 24×24 icon button accessible label **`Dismiss navigation hint`**, tooltip **`Hide navigation hint`** (X glyph). Dismiss hides it for the session (not persisted in `settings.json`) and it reappears on next launch. Session-scoped; visible on first run and after dismissal does not block anything.
- **Drop overlay copy unchanged:** `Drop to import` / `Drop {n} files to import` (existing D2 copy); style the scrim as `rgba(20, 40, 70, 180)` kept, text `24 px` semibold white.

---

## 9. UI-T8 — Dialog shell, Preferences, About

### 9.1 Dialog shell (all `show_dialog` states)

- Modal scrim `modal.scrim`; card `surface.panel` fill, 1 px `border.subtle`, 10 px radius, 16 px padding all around; width per dialog (below), min 420 / max 560; content max height = `min(520 px, 70% of window height)` inside `ScrollArea::vertical()` with 8 px scrollbar; title `dialog_title` 17 px semibold `text.primary`, 24 px header height, 12 px gap to 1 px `border.subtle` header separator, 16 px gap to body.
- Form layout: two-column grid, label column 140 px `body` 12.5 px `text.secondary`, control column fills remaining (min 220 px); row gap 8 px; multi-line/radio groups 10 px; section gap 16 px. Checkbox/radio rows use 28 px row height, 12 px box; labels `body` 13 px `text.primary`; helper text `small` 11.5 px `text.secondary` beneath control (never `.weak()`).
- Inputs: 32 px high (dialog inputs), `surface.input`, 1 px `border.subtle`, 4 px radius, padding 8×6, text `body` 13.5 px `text.primary`; focused 2 px `accent` ring or 1 px `accent` border; invalid 1.5 px `error` border; placeholder `text.muted`.
- Footer: 1 px `border.subtle` separator above, 12 px top padding, buttons right-aligned, 8 px gap, 32 px high, min width 88 px, 6 px radius; **secondary buttons (`Cancel`, `Close`) on the left; primary action on the right** with `accent` fill, `accent.on` semibold; hover `accent.hover`. Destructive (e.g. `Discard` in `Save changes?`) uses `error.danger` fill white text; `Save changes?` footer order right-aligned left→right: `Cancel` (secondary), `Discard` (danger), `Save` (primary). Dialog `Cancel` button label stays **`Cancel`**; `Close`-only dialogs (`Preferences`, `About Fettle`, `Keyboard shortcuts`) have `Close` **primary accent** on the right. Focus: first editable control focused on open (for `Preferences`: preset dropdown; `Simplify`: `Keep ratio` tab or ratio field; `Export`: `File name` or `Format` first control? use first control `File name`); Enter activates primary when focus is in a single-line field/control (not while a popup/combo is open), Esc activates Cancel/Close (existing behaviour). Tab cycles controls with visible 2 px accent focus ring.
- Field errors: rendered directly under the offending field: `small` 11.5 px `error` text, optional 14 px error icon, field border 1.5 px `error`; dialog remains open, focus moves to/selects the invalid field; existing specific messages unchanged unless listed below.
- Dialog widths: Import STL 480; Export 520; Cut 520; Hollow 480; Simplify 520; Emboss 560; Image to Lithophane 560; Repair report 560; Preferences 520; About Fettle 480; Save changes? 480; Keyboard shortcuts 520. Existing titles stay exact (`Import STL — units`, `Repair report — "{name}"`, `Export`, `Cut`, `Hollow`, `Simplify`, `Emboss`, `Image to Lithophane`, `Preferences`, `Save changes?`, `About Fettle`) + new `Keyboard shortcuts`.
- Existing dialog labels/copy stay exact (e.g. `Units` with `mm`/`cm`/`in` radio/segmented options — keep accessible labels `mm`, `cm`, `in`; `Repair after import`; `Import`; `Export`; `File name`; `Format`; `Scope`; `Selection`; `All visible`; `3MF`, `STL`, `OBJ`; `Repair now`, `Skip`, `Try deep repair (slower)`; `Close`). Only presentation (grid, button order, focus, error placement) changes unless listed below.

### 9.2 Preferences dialog (520 px, title `Preferences`)

- Section **`Navigation`** (`section_label` + separator row):
  - label `Navigation preset` + dropdown showing current value (`Fusion 360` default / `Blender` / `SolidWorks`) with 1 px border, 32 px high, 180 px wide, chevron; accessible label `Navigation preset`.
  - Hint paragraph beneath in `body` 12.5 px `text.secondary`, line-height 17 px, max width 440 px; **exact existing preset hints** (do not change words):
    - Fusion 360: `Orbit: right-drag · Pan: Shift + right-drag or Shift + middle-drag · Zoom: wheel or middle-drag · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
    - Blender: `Orbit: middle-drag · Pan: Shift + middle-drag · Zoom: Ctrl + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
    - SolidWorks: `Orbit: middle-drag · Pan: Ctrl + middle-drag · Zoom: Shift + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
- Section **`Camera`**:
  - checkbox `Invert vertical camera motion (pan & orbit)` (existing label, checked default, 28 px row), tooltip `When on, vertical pan and orbit are inverted in every preset; zoom is unaffected.`
  - muted footnote **`Applies immediately.`** (`small` 11.5 px, `text.muted`, italic not required); keep exact text/placement below the controls.
- Footer: left-secondary **`Reset to defaults`** button (resets `Navigation preset` to `Fusion 360` and `invert_pan` to `true`, saves settings immediately, updates controls live, sets status **`Preferences reset to defaults.`** and keeps dialog open); right primary **`Close`**. No OK/Cancel; everything applies immediately; dialog stays open on changes.
- Section layout: `Navigation` and `Camera` headers with 16 px gap; panel width fixed; body scrolls if needed at 600 px height.

### 9.3 About Fettle dialog (480 px, title `About Fettle`)

- Top row: 64×64 px Fettle icon (`assets/icon-256.png`, embedded/loaded resource; fallback to drawn mark if unavailable) on the left, 16 px gap, text column on the right:
  1. **`Fettle`** (`panel_title` 15 px semibold `text.primary`).
  2. **`Version 0.2.0 (commit {short})`** — exact format: `Version {APP_VERSION} (commit {short_commit})`; `{short_commit}` is the 7-character git SHA available at build time (via env/build script); if unavailable show `Version 0.2.0 (commit unknown)`; `small` 11.5 px `text.secondary`; accessible label starts with `Version 0.2.0 (commit `.
  3. **`Repair. Reshape. Print.`** (`body`, `text.primary`, semibold).
  4. **`Open-source software for fixing, combining, and editing 3D-printable models.`** (`body` 12.5 px, `text.secondary`).
- Links/legal block 16 px below: clickable hyperlink **`MIT License`** → `https://github.com/sheppe/Fettle/blob/main/LICENSE` (accent text, underline on hover; accessible label `MIT License`); line **`Copyright © 2026 Fettle contributors`** (`small`, `text.muted`). Optional second link `Report an issue` → `https://github.com/sheppe/Fettle/issues/new/choose` is allowed only with that exact label (links row can be `MIT License` · `Report an issue`).
- Footer: separator + right-aligned primary **`Close`**. Esc closes. No other buttons.

---

## 10. UI-T9 — Selection feedback and gizmo

### 10.1 Selection rendering

- **Keep the object's base material colour and shading while selected.** Do not replace the fill with orange.
- Selected objects (any count) draw an **accent teal rim/outline**: 2.5 px screen-space silhouette/edge highlight in `accent` `#2FB6A8` (full opacity) plus an optional inner tint of `accent.soft` at ≤8% alpha; the rim must remain visible on flat-shaded and smooth-shaded objects and against the dark viewport; primary vs non-primary objects share the rim, with the primary additionally showing a small 6 px `warning` amber dot at the top-right of its selection outline or in its chip. Hover outline (unselected object under cursor) = 1.5 px `#E7EAF0` at 60% opacity. No orange fill; base colour must remain visibly unchanged in a screenshot before/after selection.
- **Objects list row:** 28 px min height, 12 px horizontal padding, selected row background `accent.soft` (`rgba(47,182,168,0.16)`) spanning the row, 3 px left accent bar `accent` full height (same width for every row so text does not jump), name `body_strong` `text.primary`; unselected name `body` `text.primary`, hover row `surface.hover`; hidden object name stays `text.muted` (existing weak semantics replaced by explicit muted). Primary badge `primary` stays exact text, styled as a 10.5 px semibold `warning` pill: bg `rgba(240,165,60,0.12)`, 1 px `rgba(240,165,60,0.50)` border, 4 px radius, 3×1 px padding. Visibility checkbox keeps accessible label `Show {name}`; no layout jumps.
- **Viewport selection chip:** top-left of viewport at 12 px inset (below top edge, left 12 px; if the progress card or error banner overlaps? cards are top-centre, chip top-left; vertical offset +0; when the nav hint or compass irrelevant). Pill: `card.scrim`, 1 px `border.subtle`, 6 px radius, 8×4 px padding, `body` 12 px; exact copy:
  - single selected primary: **`{name} — selected · primary · {bbox}`** e.g. `box — selected · primary · 30 × 30 × 30 mm`
  - multiple selected: **`{n} selected · primary: {name} · {bbox}`** e.g. `2 selected · primary: box · 30 × 30 × 30 mm`
  where `{bbox}` is the existing `Bounding box` string (`30.0 × 20.0 × 10.0 mm`; keep existing formatting from `fmt_bbox` / cached bbox text — the example above follows existing cache `bbox_txt`).
  Remove the old unlabeled bottom-left bbox text painter (replaced by this chip). When nothing is selected, no chip is shown.
- 600 px / 960 px still fine: chip max width 360 px, ellipsis + tooltip full text if name long.

### 10.2 Gizmo sizes and labels

- Axis colours: X `axis.x` `#E5534B`, Y `axis.y` `#57B85C`, Z `axis.z` `#4A8FE7`.
- Handles: translate arrows: shaft 3 px wide, total length **44 px** screen-space, cone head length 14 px radius 5 px; scale: axis stem 3 px + cube 10×10 px at 44 px; rotate: ring radius 58 px, 3 px stroke, with an arc gap on the visible side. Hit radius **14 px** around each axis end/cube/arrow and ring band (existing hit function updated; keep priority for centre handle).
- Axis letters **`X`**, **`Y`**, **`Z`** at each arrow tip: 11 px bold, colour `text.primary` (`#E7EAF0`) with a 1 px dark halo or on-axis coloured glyph with 1.5 px dark outline for legibility over models; letters drawn after geometry so never occluded.
- Centre uniform handle: 12 px diameter circle/diamond at gizmo origin, `accent` border 2 px, `accent.soft` fill; when `Lock proportions` on and Scale mode, only the centre handle is drawn/active (existing R3 behaviour); hidden axis handles must remain hidden.
- Hover: hovered handle grows 10% and gets a 2 px `#FFFFFF` halo/outline; active drag handle uses `#FFFFFF` core with axis colour halo; cursor pointing hand on hover, grabbing during drag. Disabled/hidden axes 35% alpha (not interactive). No floating mode strip: mode is chosen only in the toolbar T3 segmented control (and M/R/S keys); `Move mode.`/`Rotate mode.`/`Scale mode.` status lines and `Drag cancelled.` remain exact.
- Scale lock and linked behaviour, drag result wording, status strings unchanged from `docs/phase3/ux.md` §10.

---

## 11. UI-T10 — Simplify dialog

Dialog width 520 px, title `Simplify`, shell per T8. Contents in order:

1. Summary line: **`Current: {current} triangles`** (`body` 12.5 px, `text.secondary`, thousands separators e.g. `Current: 130,572 triangles`).
2. Mode segmented control: two-tab control (same segmented style as toolbar) labelled **`Keep ratio`** and **`Set target`** (exact labels; default `Keep ratio`; accessible labels same; Tab/arrow keys switch tabs; switching does not discard the other mode's last value).
3. **Active mode controls only** (inactive controls are neither shown nor focusable — no duplicate ratio controls):
   - `Keep ratio` active: one label **`Ratio (%)`** (`body`, `text.secondary`) + horizontal slider 1–99 (track `#2C323C` 4 px, fill `accent`, thumb 14 px `accent`) + one numeric field 64×32 px with `%` suffix, value default `50`, bound two-way to the slider (moving slider updates field; typing valid field moves thumb). No second ratio field, no `Target triangles` field.
   - `Set target` active: one label **`Target triangles`** + numeric field 100×32 px default `max(2, round(current × 0.5))`; helper line below field **`≈ {pct}% of current`** (`small`, `text.secondary`, `pct = round(target/current*100)` clamped 0–100, e.g. `≈ 50% of current`); preview line **`{current} → {target} triangles`** (`small`, `text.muted`, thousands separators; e.g. `130,572 → 65,286 triangles`). No ratio controls.
4. Field validation (unchanged target copy + new ratio copy):
   - Target empty / not an integer / < 2 → exact **`Target triangles must be a whole number of at least 2.`** (existing copy, keep exact); field gets 1.5 px `error` border, message directly beneath field (`small` 11.5 px `error`), focus returns to field with its text selected; dialog stays open; no command dispatched; no status success.
   - Ratio empty / not a number / < 1 / > 99 → exact **`Ratio must be a number between 1 and 99.`**; same inline presentation; dialog stays open; nothing dispatched. (If ratio field text is non-numeric, this supersedes the generic fallback; valid parse in 1–99 proceeds.)
   - Existing `Scale factors must be positive numbers.` from Properties is unrelated and unchanged.
5. Hint line (unchanged copy, `small` 11.5 px `text.secondary`, directly above footer, wrapping max 460 px): **`Simplification must stay watertight with volume change at or below 1%.`**
6. Footer: right-aligned secondary **`Cancel`**, primary **`Simplify`** (existing labels; accent primary now rightmost).
- Enter in either numeric field submits the dialog using the active mode (same as clicking `Simplify`); Esc closes with existing `Cancelled. Scene unchanged.` behaviour; first focus on open is the active mode's numeric field (or `Keep ratio` tab if keyboard focus starts on control); clicking `Simplify` with valid input closes at sync dispatch / async dispatch as today. Result/failure/async/busy/cancel strings and thresholds are unchanged from `docs/phase3/ux.md` §13–§14.

---

## Appendix A — Harness label contract (stable names and intentional changes)

**Must stay exact (kittest queries and existing checks):**

- Toolbar: `Import`, `Repair`, `Undo` (accessible name on icon button), `Redo` (accessible name on icon button), `Fit view`, `Move`, `Rotate`, `Scale`; tooltips `Move — M`, `Rotate — R`, `Scale — S`; new `Export`, `+ Add ▾`.
- Primitive actions: `Add Box`, `Add Cylinder`, `Add Sphere`, `Add Cone`, `Add Torus`, `Add Wedge` (now inside the `+ Add ▾` palette; palette must be opened first); Add-menu items `Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge`.
- Menus: `File`, `Edit`, `Add`, `Combine`, `Modify`, `Help` and all existing item labels (`New`, `Open…`, `Open Recent`, `Save`, `Save As…`, `Import…`, `Export…`, `Quit`, `Undo`, `Redo`, `Duplicate`, `Delete`, `Preferences…`, `Merge`, `Subtract`, `Intersect`, `Repair`, `Cut…`, `Hollow…`, `Simplify…`, `Emboss…`, `Settle`, `Image to Lithophane…`); new `About Fettle` (renamed from `About`), `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`.
- Dialog controls/copy: `Import`, `Cancel`, `Close`, `Export`, `Simplify`, `Apply`, `Create`, `Repair now`, `Skip`, `Try deep repair (slower)`, `Units`, `Repair after import`, `File name`, `Format`, `Scope`, `Selection`, `All visible`, `STL`, `OBJ`, `3MF`, `mm`, `cm`, `in`, `Wall thickness (mm)`, `Font file`, `Text`, `Size (mm)`, `Resolution (mm)`, `Image file`, `Position (mm)`? (see below), `Snap mode`, `Snap step (mm)`, `Snap now`, `Hex colour`, `Lock proportions`, `Invert vertical camera motion (pan & orbit)`, `Applies immediately.`, `Navigation preset`, `Fusion 360`, `Blender`, `SolidWorks`, `Close`, `Discard`, `Save`, `Cancel operation`, `Cancel unavailable`.
- Properties accessible labels: `Position X (mm)`, `Position Y (mm)`, `Position Z (mm)`, `Rotation X (deg)`, `Rotation Y (deg)`, `Rotation Z (deg)`, `Scale X`, `Scale Y`, `Scale Z` (visual grouping does not change these test/accessibility names), `Snap mode`, `Snap step (mm)`, `Snap to object`, `Snap now`, `Hex colour`, `Lock proportions`.
- Pinned strings: `Simplifying… {pct}% · {elapsed:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.`, `Cancel unavailable`, `This operation cannot be cancelled.`, all result/honest-failure/validation copy not explicitly changed below (`Scale factors must be positive numbers.`, `Target triangles must be a whole number of at least 2.`, `Colour must be a hex value like #C0392B.`, `{Field} must be a number.`), diagnostics values `idle | …` / `{fps} fps · {ms:.1} ms | …`, tooltip `Renderer: {adapter} ({backend})`, drop overlay `Drop to import` / `Drop {n} files to import`, nav hint `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`, preset hints, `Applies immediately.`.

**Intentional renames, additions and relocations (update harness/tests in same commit):**

| Old / previous | New / now | Change |
|---|---|---|
| `Shading: Flat` / `Shading: Smooth` button | `Flat` / `Smooth` segmented segments | Rename; tooltips `Flat shading` / `Smooth shading` |
| Toolbar six `Add …` buttons | `+ Add ▾` trigger + palette items `Add Box`…`Add Wedge` | Relocate; labels retained inside palette; menubar Add still `Box`…`Wedge` |
| Viewport `Gizmo Move Rotate Scale` strip | Removed; persistent toolbar `Move` \| `Rotate` \| `Scale` | Relocate; labels/tooltips retained |
| `About` (Help) | `About Fettle` | Rename |
| `+X`, `+Y`, `+Z` viewport pills | Orientation compass with `View from right (+X)`, `View from left (−X)`, `View from front (+Y)`, `View from back (−Y)`, `View from top (+Z)`, `View from bottom (−Z)` | Rename/replace |
| Empty viewport `Drag a model here, or use File ▸ Import…` + `…or add a primitive: …` | Onboarding card `Start a model`, `Import a model or drop a file here`, `Import a model…`, `Add primitive`, chips `Box`…`Wedge`, `STL · OBJ · PLY · 3MF · .fettle` | Replace copy |
| Properties empty `Nothing selected. Click an object in the viewport or list.` | `Nothing selected` + `Select an object in the viewport or list to edit its properties.` + shortcut line | Replace copy |
| Visual transform labels `Position X (mm)` etc | Visual grouped `Position` / `Rotation` / `Scale` with X/Y/Z chips + `DragValue` suffix; **accessible/test labels stay** `Position X (mm)` etc | Visual regroup, names stable |
| Bottom-left unlabelled bbox text | Viewport selection chip `{name} — selected · primary · {bbox}` / `{n} selected · primary: {name} · {bbox}` | Replace |
| Status bar visible `Status`, `Repair summary`, `Diagnostics` micro-labels + inline busy text/Cancel | Dot+message, icon+summary, gauge icon+value; progress card owns busy/Cancel; accessible names `Repair summary`, `Diagnostics` retained; busy copy pinned | Layout change |
| Dialog buttons left-aligned primary-first (`Simplify`/`Cancel`, `Export`/`Cancel`, `Import`/`Cancel`) | Right-aligned secondary `Cancel`/`Close` left, primary right (accent); `Save changes?`: `Cancel`, `Discard`, `Save` | Button order/style change; labels same |
| `About` lines (`Version 0.2.0`, `MIT License` plain) | `Version 0.2.0 (commit {short})`, clickable `MIT License`, `Copyright © 2026 Fettle contributors` | New/updated copy |
| Simplify duplicate `Ratio (%)` + `Target triangles` visible simultaneously | `Keep ratio` \| `Set target` tabs; only active mode controls (`Ratio (%)`; `Target triangles`, `≈ {pct}% of current`, `{current} → {target} triangles`); new ratio error `Ratio must be a number between 1 and 99.` | Replace/repair controls; new copy |
| Preferences flat rows | Sections `Navigation`, `Camera`; `Reset to defaults` button; status `Preferences reset to defaults.`; tooltip on invert checkbox | New controls/copy |
| No Help entries beyond About | `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`, `About Fettle`; new modal `Keyboard shortcuts` + shortcut hints in menus | New entries/copy |
| Default camera pitch `0.42` rad, old fit framing | Default pitch `0.32` rad; fit fills 70% of `min(viewport.w, viewport.h)`; viewport grid/bed styling | Behavioural presentation contract delta (update pinned numbers in check 57 fit/camera math) |
| Old warning/error only red status text | Dismissible banner with error/warning icon and `Dismiss` button (tooltip `Dismiss notification`); status also pill-styled | New UI copy/control |

---

## Appendix B — Post-fix acceptance screenshots (virtual desktop, display :20)

Capture on the XFCE virtual desktop (`source /home/sheppe/.hermes/cache/scratch/fettle-ux-review/desk/desk.sh`; `DISPLAY=:20`, `XAUTHORITY=/home/sheppe/.hermes/bot-desktop/Xauthority`; window 1280×800 at +6+71; use `import -window $(desk_wid)`; keep every PNG < 1 MB). Save as `docs/ux-review/images/ui1-*.png` and verify by eye before signing off. Gate: **zero open P0/P1** from Round 1/2; remaining observations P2 only.

| # | Screenshot name | State to produce | Pass criteria |
|---|---|---|---|
| 1 | `ui1-empty.png` | Fresh launch, empty scene (1280×800) | Objects panel separator at x=240 (±1); centred onboarding card fully masks grid/axes (no line through text); copy `Start a model`, `Import a model or drop a file here`, `Import a model…`, `Add primitive`, six chips `Box`…`Wedge`, footer `STL · OBJ · PLY · 3MF · .fettle`; no old duplicate `Drag a model here…`/`…or add a primitive…`; toolbar grouped single row with all T3 controls; status 3 zones unobstructed, no micro-labels; nav hint pill visible with `Dismiss` icon; legend/scale bar bottom-left |
| 2 | `ui1-toolbar-960.png` | Resize to 960×600 (minimum) with empty scene or one object | Toolbar stays on one row, no wrap/clipped controls; panels 240 + 280; viewport still usable; no clipped/overlapping status zones; onboarding card/properties scroll fits |
| 3 | `ui1-scene.png` | Open `tools/verify/phase3-fix1/boxcyl.fettle` (box + cylinder) at 1280×800 | Panels 240/280; calmer grid with teal bed outline; orientation compass top-right (labelled X/Y/Z, no `+X/+Y/+Z` pills); legend `Bed 200 × 200 mm · Grid 10 mm`, `50 mm` scale bar, nav hint pill; selection none → Properties empty state with `Nothing selected`, body, shortcut line; status 3 zones readable |
| 4 | `ui1-selected.png` | Click `box` row (single selection) | Object keeps base colour/shading + teal rim (not orange); selection chip `box — selected · primary · 30 × 30 × 30 mm` top-left; larger labelled gizmo with visible X/Y/Z; Objects row has accent bar/tint + amber `primary` pill; Properties `Object`/`Transform` sections, grouped X/Y/Z rows with `DragValue` + `mm`/`°` suffix, `Lock proportions` beside Scale, `Snapping` collapsed, `Colour` swatches 28×28; status `Repair: "box" — watertight` |
| 5 | `ui1-busy.png` | On `high_genus_100k.fettle` (130,572 tris) select object → `Modify ▸ Simplify…` → `Simplify` | Dialog closed at dispatch; viewport top-centre progress card shows `Simplifying… {pct}% · {elapsed:.1} s` (pinned format), spinner, determinate bar, real 32 px `Cancel operation` button; status bar left does not contain busy text/Cancel; object retains base colour + teal rim, not orange |
| 6 | `ui1-cancelled.png` | Click progress-card `Cancel operation` mid-run | Card gone; status `Cancelled. Scene unchanged.`; Properties triangles unchanged (130,572); diagnostics returning to `idle | …`; no stale result |
| 7 | `ui1-menu-file.png` … `ui1-menu-help.png` (six) | Open each menu in turn (File, Edit, Add, Combine, Modify, Help) with a selection/empty state as appropriate | 24 px rows, min width 220, separator groups per T6, right-aligned shortcut hints on File/Edit items, `Settle` parent disabled when not exactly one selection, Help shows `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`, `About Fettle` |
| 8 | `ui1-preferences.png` | `Edit ▸ Preferences…` | 520 px shell, sections `Navigation`/`Camera`, readable hint paragraph, invert checkbox label/tooltip, `Applies immediately.` muted footnote, `Reset to defaults` left, primary `Close` right; test reset → status `Preferences reset to defaults.` |
| 9 | `ui1-shortcuts.png` | `Help ▸ Keyboard shortcuts` | Modal title `Keyboard shortcuts`, 17 rows in two columns matching T6 table, single primary `Close` right |
| 10 | `ui1-simplify-ratio.png` | Select object → `Modify ▸ Simplify…` (default `Keep ratio`) | `Keep ratio` active, exactly one `Ratio (%)` field + bound slider, no `Target triangles` field visible; `Cancel` left + accent `Simplify` right; focus visible |
| 11 | `ui1-simplify-target.png` | Switch to `Set target` | Target field only + `≈ {pct}% of current` + `{current} → {target} triangles` preview; no ratio control |
| 12 | `ui1-simplify-error.png` | Enter `1` in `Target triangles` → Enter/click `Simplify` | Dialog stays open; field red border + inline `Target triangles must be a whole number of at least 2.` directly under field; focus on field; no status success; screenshot shows error |
| 13 | `ui1-export.png` | `File ▸ Export…` | 520 px dialog shell, grid-aligned `File name`/`Format`/`Units`/`Scope`, readable controls, right-aligned `Cancel` + accent `Export`, focus ring on first control |
| 14 | `ui1-about.png` | `Help ▸ About Fettle` | 64×64 mark, `Fettle`, `Version 0.2.0 (commit {7-hex})`, tagline, description, clickable `MIT License`, `Copyright © 2026 Fettle contributors`, primary `Close` right |
| 15 | `ui1-error-banner.png` | Trigger an error (e.g. invalid Simplify target or unsupported file) from the viewport | Dismissible viewport error banner with icon, message and `Dismiss` icon-button; status bar error pill + dot; clears on `Dismiss`/Esc, next error replaces |
| 16 | `ui1-menu-recent/other states` (as feasible) | Optional: `Cut` (`ui1-cut.png`), `Hollow` (`ui1-hollow.png`), `Emboss` (`ui1-emboss.png`), `Image to Lithophane` (`ui1-lithophane.png`), hover tooltip (`ui1-tooltip.png`) | Shell consistent with T8 (480–560 px, grid, right-aligned secondary/primary); tooltip readable and not clipped; capture if reachable, otherwise record as not reached rather than fabricate |

Record each screenshot's filename, state, and pass/fail note in the post-fix review; fix list closes only when every T0–T10 criterion above is verified and `check_docs.py` passes 27/27.
