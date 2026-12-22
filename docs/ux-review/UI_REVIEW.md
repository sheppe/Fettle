# Fettle UI Review — hostile fresh-eyes critique (v0.2.0, HEAD `019679c`)

**Reviewer:** @ux-designer · **Date:** 2026-12-22 · **Scope:** the rendered desktop app and its UI source (not the CLI)

---

## 1. Verdict

Fettle currently looks and reads like a **developer diagnostic harness wrapped around a good 3D viewport**, not a finished desktop print-prep tool. The core three-pane model and rendering are sound, and the plain-language honesty in the copy is a real asset — but the first-run screen is broken (the Objects panel collapses to half width and the onboarding text is dim and crossed by the Z axis), the toolbar is an undifferentiated 14-button wall, and the status bar tries to hold three applications' worth of information in 12-pixel text at the bottom edge. A focused visual-system pass (toolbar hierarchy, empty-state card, readable status/progress, properties form, viewport orientation cues) would lift this from “programmer UI” to a credible beta product without touching the engine.

---

## 2. Method / what I looked at

**State reviewed:** real `fettle-app` 0.2.0 (`target/release/fettle-app --version` → `fettle-app 0.2.0`) at HEAD `019679c`, window 1280×800 (min 960×600).

**Screenshots captured and inspected (saved under `images/`):**

| Image | State | Command |
|---|---|---|
| [images/ui-empty.png](images/ui-empty.png) | First run, empty scene (Wayland smoke capture) | `XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 ./target/release/fettle-app --smoke-frames 60 --screenshot …/ui-empty.png` |
| [images/ui-scene.png](images/ui-scene.png) | Loaded `tools/verify/phase3-fix1/boxcyl.fettle` (box + cylinder), no selection (Wayland smoke capture) | same with `--open tools/verify/phase3-fix1/boxcyl.fettle` |
| [images/ui-x11.png](images/ui-x11.png) | Same scene in the real XWayland window (native 1280×800 capture, `idle \| 264 tris \| 2 objects`) | launched with `DISPLAY=:0 XAUTHORITY=/run/user/1000/xauth_mTNZfS`, captured with ImageMagick `import -window 159383554` |
| [images/ui-selected.png](images/ui-selected.png) | Box selected in the real XWayland window: Properties panel populated, gizmo + contextual mode switch visible, orange selection fill, repair summary `Repair: "box" — watertight` | same XWayland launch, `xdotool` click on the `box` row, captured with `import -window 159383554` |

`ui-x11.png` duplicates `ui-scene.png`'s scene but is a cleaner window capture (no smoke-frame repaint artifacts, real idle diagnostics) and was used to confirm the populated layout at native resolution.

**Pixel measurements from the captured PNGs (PIL):** in the empty state the Objects panel separator sits at **x ≈ 102–103 px**; with two objects loaded the same separator sits at **x ≈ 239–240 px** (checked at y = 200, 400, 700). Properties/right separator at **x ≈ 1036 px** in all three (≈ 244 px panel width).

**Source read:** `docs/user-guide.md` (what the UI claims to be), `docs/phase3/ux.md` copy contracts, and the real UI code in `crates/app/src/lib.rs` (root `show` at :2803, menu bar :3185, toolbar :3462, Objects panel/rows :3579/:3616, Properties panel :3805, status bar :4137, viewport overlays :4361, gizmo/mode controls :4479–4536, `show_dialog` :5156, `install_fallback_font` :6021), `crates/app/src/viewport.rs`, `crates/app/src/main.rs` (NativeOptions, 1280×800, min 960×600). Searched for custom `Visuals` / `Spacing` / `text_styles` setup: **none exists**; the only styling hook is the fallback font installer.

**Not visually inspected in this pass (budget):** open menus and every dialog state (the `Edit` menu click did not open a menu in the XWayland capture; no dialog was photographed). Findings about those states are explicitly labelled **“code-observed (not visually confirmed)”** and are grounded in the source lines cited, not invented screenshots. The selected-object Properties panel *was* captured after the initial draft (`ui-selected.png`) and its findings are updated with what was actually seen. The live XWayland app was stopped after capture; no harness run was performed in this pass.

---

## 3. Findings

Severity key: **P0** = glaring / hurts usability now; **P1** = clearly wrong or unfinished; **P2** = polish.

### P0 — glaring / hurts usability now

#### P0-1 — Empty-scene Objects panel collapses to ~103 px, then jumps to 240 px when the first object appears

- **What's wrong:** On first run the left Objects panel is less than half its populated width. In `ui-empty.png` the panel separator is at x ≈ 102–103; as soon as the box/cylinder project is opened (`ui-scene.png`, `ui-x11.png`) the separator is at x ≈ 239–240. The panel header `Objects (0)` and `No objects yet.` are squeezed into the narrow strip; the viewport starts ~137 px further left and then lurches right on first import/add. This is the first thing a new user sees and it looks like a layout bug.
- **Where:** empty vs populated screenshots above; `crates/app/src/lib.rs:3579–3589` (`Panel::left("objects_panel").default_size(240.0)` shows only a heading + weak `No objects yet.` and `return`s before the `ScrollArea`, so the auto-sizing panel collapses to content width; populated state has the ScrollArea/rows that hold it at 240).
- **Why it matters:** first-impression visual breakage, layout instability, and a cramped empty Objects panel exactly when onboarding copy is most needed. It also makes the empty-state geometry differ from every subsequent screen, so nothing can be pixel-reviewed reliably.
- **Recommended fix:** give the left panel a fixed minimum width regardless of content — e.g. wrap the body in `ui.set_min_width(240.0)` and keep the `ScrollArea`/empty placeholder mounted, or configure the panel with explicit min/max/resizable width. Never `return` before the width constraint is applied. Add a screenshot check that measures the panel boundary in empty and populated states (must both be 240 px).

#### P0-2 — First-run viewport onboarding is dim, overlapped by the Z axis, and says the same thing three times

- **What's wrong:** The empty viewport shows `Drag a model here, or use File ▸ Import…`, an `Import a model…` button, and a weak line `…or add a primitive: Box, Cylinder, Sphere, Cone, Torus, Wedge.` all floating directly over the perspective grid. The blue `+Z` axis line runs straight through the third line of text. The text is small default-weight grey on a dark grid with no backing panel; contrast and visual hierarchy are poor. The copy duplicates the import instruction in two forms and mentions `File ▸ Import…` even though an Import button is right there; it never lists supported formats, never shows brand/product identity, and points at six tiny toolbar buttons for primitives. `ui-empty.png` is the visual proof.
- **Where:** `ui-empty.png`; `viewport_overlays` empty-state block `crates/app/src/lib.rs:4382–4395` (plain `ui.label`, `RichText::new(...).weak()`), which runs before/over the grid and axes painter.
- **Why it matters:** this is the first-run screen; it currently reads as “unfinished debug app” rather than “open-source 3D print tool”. Users do not learn the three intended entry points (import, drag-drop, primitives) or supported formats, and the overlapping axis line makes the interface look sloppy.
- **Recommended fix:** replace the three floating labels with one centred onboarding card (~440×220 px) painted on a translucent dark backdrop (`#141821` at ~92% opacity, 8 px radius, subtle 1 px border) **after** the grid/axes so nothing crosses it:
  - small wordmark/logo + title `Start a model`;
  - one-line subhead `Import a model or drop a file here` (13.5 px, #c9d1dd);
  - primary accent button `Import a model…` with a small folder/import icon; secondary text button or chip row `Add primitive` with six compact shape chips (Box, Cylinder, Sphere, Cone, Torus, Wedge);
  - muted footer `STL · OBJ · PLY · 3MF · .fettle` (12 px, ≥4.5:1 contrast).
  - Delete the duplicate `File ▸ Import…` line and keep the drop overlay as the only drag feedback.

#### P0-3 — The toolbar is a flat wall of 14 same-weight text buttons; core actions are buried and mode controls are missing

- **What's wrong:** The entire toolbar is `Import`, `Repair`, `Undo`, `Redo`, `Fit view`, `Shading: Flat`, `Add Box`, `Add Cylinder`, `Add Sphere`, `Add Cone`, `Add Torus`, `Add Wedge` — every item is the same default egui text button, same size, same colour, no icons, no grouping beyond one separator. Six primitive buttons occupy roughly 40% of the row, while the core repair workflow (`Import`, `Repair`) has no visual priority, `Export` is not present at all, and disabled `Repair`/`Undo`/`Redo` differ only by faint text colour. `Shading: Flat` reads like a label containing a colon rather than a toggle (the current state is embedded in the button text). The row uses `horizontal_wrapped`, so at the documented 960 px minimum width it wraps to a second row (code-observed). Most glaringly, the `Move` / `Rotate` / `Scale` mode buttons that the user guide describes as “toolbar” controls are not in the toolbar at all — they are rendered only inside the viewport as a tiny `Gizmo  Move  Rotate  Scale` strip when an object is selected (`ui-selected.png`, `draw_gizmo` `crates/app/src/lib.rs:4528–4536`). With nothing selected (including the default screen) there is no visible way to choose or see the gizmo mode, and when it appears it is an unlabelled-in-context overlay rather than a stable tool control.
- **Where:** `ui-scene.png`/`ui-x11.png` top bar; `toolbar()` `crates/app/src/lib.rs:3462–3577` (`horizontal_wrapped` :3464; Import/Repair/Undo/Redo/Fit/Shading :3465–3510; six `Add …` buttons :3560–3575); no Move/Rotate/Scale in `toolbar()`; mode toggles only in `draw_gizmo` :4528–4536 (confirmed offset inside viewport top-left in `ui-selected.png`); min window size `crates/app/src/main.rs:202–215`.
- **Why it matters:** the toolbar is read on every interaction. Right now a new user cannot tell what the primary workflow is, primitives look like the main feature, the active shading state is ambiguous, and the key modeling mode and export action are hidden. Wrapping at minimum width pushes the viewport down and wastes vertical space.
- **Recommended fix:** rebuild the toolbar as grouped, icon+label controls with clear hierarchy:
  1. **File:** accent/primary `Import` (icon + text), `Export` (icon + text).
  2. **Edit:** small icon-only `Undo` / `Redo` with tooltips + shortcuts; disabled = 35% opacity.
  3. **View:** `Fit` icon button, `Shading` as a two-state segmented control `Flat | Smooth` (or icon toggle with label) and a compact `View` compass control; no `Shading: Flat` colon button.
  4. **Transform:** persistent 3-button segmented `Move | Rotate | Scale` (active state visibly highlighted with accent fill), always available when selection exists.
  5. **Add:** a single `+ Add ▾` menu button opening a 2×3 palette of primitives with mini shape icons, replacing the six toolbar buttons (keep the `Add` menu too).
  6. Use 28–30 px control height, 8 px gaps, 1 px separators between groups, and an overflow `⋮` at <1100 px so nothing wraps.

#### P0-4 — Status bar is overloaded, tiny, and crowded — and it is also where long-operation progress hides

- **What's wrong:** The bottom bar packs four things onto one line at 1280 px: `Status` + last message, `Repair summary` + `Repair: none selected`, and `Diagnostics` + `idle | 264 tris | 2 objects`. The micro-labels (`Status`, `Repair summary`, `Diagnostics`) are very small and weak; the left message uses tiny text. With a real path message (`Opened tools/verify/phase3-fix1/boxcyl.fettle — 2 objects, format version 1.` in `ui-x11.png`) the text runs across the middle zone and visually collides with `Repair summary`; the right diagnostics strings terminate almost at the window edge with no padding. There is no truncation/ellipsis or hover-full-text handling in `status_bar`; at the 960 px minimum width the three zones cannot all fit (code-observed, not visually confirmed). Long operations (Simplify percent progress, Cancel button, spinner) render in this same thin strip (`Simplifying… 42% · 3.1 s` + text `Cancel operation`) far from the user’s eye on the viewport; errors are only a red recolouring of the same 12 px text.
- **Where:** `ui-scene.png`/`ui-x11.png` bottom edge; `status_bar` `crates/app/src/lib.rs:4137–4173` (Status label/message, separator, Repair summary, separator, Diagnostics; busy spinner/label/Cancel in the label branch; no truncation/tooltip).
- **Why it matters:** status and trust signals are the only feedback for a workflow built on honest repair results; if they are unreadable or collide, users miss failures and progress, and the footer feels cluttered even in the simplest scene.
- **Recommended fix:** make the status bar a 30 px high, three-zone grid:
  - left (flexible, ~55%): status message in 12.5 px #e6e9ef, single line, `truncate` + full text on hover; show file **display names**, not raw paths, with the full path in the tooltip; errors get a coloured dot/badge and tinted pill background;
  - centre (fixed ~220 px): `Repair` summary with a small shield/check icon and muted label;
  - right (fixed ~230 px, 12 px right padding): `Diagnostics` value `idle | 264 tris | 2 objects` in tabular numerals, full tooltip for fps details.
  - Move busy progress out of the status line into a compact floating progress card at the top-centre of the viewport: spinner + `Simplifying… 42% · 3.1 s`, a thin progress bar (`42%`), and a real `Cancel` button (32 px target). Errors/warnings from actions should also surface as a dismissible banner at the top of the viewport, with the status bar keeping the short summary.

---

### P1 — clearly wrong or unfinished

#### P1-1 — No design system: default egui dark styling, weak hierarchy and low-contrast secondary text

- **What's wrong:** Apart from loading a fallback font, the app applies **no custom `Visuals`, `Spacing`, or `text_styles`**. Everything uses stock egui dark defaults: uniform #1b1b1b charcoal panels, default ~12 px body text, default widget radii, default weak text greys, default selection blue-grey. In the screenshots, section headings (`Objects`, `Properties`) are only slightly larger than body text and not visually anchored; empty-state/instruction lines (`No objects yet.`, `Nothing selected…`) are faint; disabled toolbar buttons blend into enabled ones; there is no accent colour except the small amber `primary` badge. It reads as a framework demo rather than a designed product.
- **Where:** `crates/app/src/lib.rs:2803–2900` (`show`, no style setup), `install_fallback_font` :6021–6041 (only font hook), `crates/app/src/main.rs` (no visuals setup at app creation); visible in all three screenshots.
- **Why it matters:** typography and palette are the fastest signals of product quality; low contrast and flat hierarchy slow scanning, make states hard to distinguish, and undercut the credibility of the careful honesty work in the copy.
- **Recommended fix:** install a small explicit theme once at startup (shared helper used by app and tests):
  - surfaces: window `#15171b`, panels `#1c1f25`, viewport `#0e1116`, borders/dividers `#2c323c`, raised controls `#262b34`, hover `#303744`;
  - text: primary `#e7eaf0`, secondary `#b1bac7` (≥4.5:1 on panels), muted `#8e99a8`;
  - accents: primary teal `#2fb6a8` (or the existing amber `#f0a53c` used for primary object) for primary buttons/active mode/focus ring; error `#ff6b5a`, warning `#f0b24a`, success `#58c48a`;
  - type scale: body 13.5 px, small/labels 11.5–12 px, panel titles 15 px semibold, dialog titles 17 px semibold; use strong colour for headings, never `.weak()` for instructions;
  - spacing: 8 px grid, 12 px panel inner padding, 8 px row gap, 24–28 px control height, 6 px radius; visible 1–2 px accent focus ring.
  - Apply and screenshot-check the empty, scene, selected, and dialog states.

#### P1-2 — Properties panel is a tall unscrollable single-column form with small targets; empty state is a blank void (code-observed, not visually confirmed for the selected state)

- **What's wrong:** With no selection the panel is ~244 px wide and 700 px tall containing one faint wrapped sentence. With the box selected (`ui-selected.png`) the body is a single dense column: `Selected: 1 object`, then four unlabelled-column rows (`Name box`, `Bounding box 30 × 30 × 30 mm`, `Volume 27,000.0 mm³`, `Triangles 12`) in muted grey, separator, bold `Transform`, then **nine** label + dark 80 px text-field rows (Position X/Y/Z, Rotation X/Y/Z, Scale X/Y/Z) stacked flat from y≈240–430, a loose `Lock proportions` checkbox, Snapping (`Snap mode Grid ▾`, `Snap step (mm) 1.0`, an empty dark `Snap to object` box, `Snap now`) from y≈445–560, and Colour (26×18 px swatch, `Hex colour`, 90 px field) at y≈575–620. Every label is weak grey; field boxes are all identical dark rectangles with no focus/unit/stepper affordance; the whole panel has **no `ScrollArea`** (unlike Objects), so at the 600 px minimum window height the Colour section is clipped (code-observed at min height), and the 18 px tall swatch is below a comfortable pointer target. There is no grouping affordance, no axis-aligned input grid, and the empty state remains a blank void.
- **Where:** `ui-selected.png`; `properties_panel` `crates/app/src/lib.rs:3805–3997` (nine-row loop with `TextEdit::desired_width(80.0)` around :3860–3885; `Lock proportions` :3888–3891; snap/colour sections thereafter; colour swatch allocations `Vec2::new(26.0, 18.0)` and `Vec2::new(22.0, 18.0)` near :3950–3985; no `ScrollArea`).
- **Why it matters:** Properties is where every numeric edit happens; a 9-row wall with weak labels, unaligned fields and the risk of clipped lower sections makes the main modeling workflow slower and error-prone, and the blank empty panel wastes the most valuable screen real estate.
- **Recommended fix:**
  - wrap the panel body in `egui::ScrollArea::vertical()`;
  - use collapsible section headers (`Object`, `Transform`, `Snapping`, `Colour`) with chevrons, default-expanded except Snapping;
  - group transforms as three rows: `Position (mm)` [X][Y][Z], `Rotation (°)` [X][Y][Z], `Scale` [X][Y][Z] with coloured X/Y/Z labels (red/green/blue) and 72–76 px fields using `DragValue` or numeric text + unit suffix; add step buttons or mouse-drag scrubbing; right-align values in a consistent tabular font;
  - place `Lock proportions` next to the Scale group with a small link icon/tooltip, not as a floating row;
  - colour picker: 28×28 swatches in a wrap grid with selected ring, plus a hex field with live swatch; snapping moved into a popover/toolbar toggle unless frequently used;
  - for no selection, show a friendly empty state: icon + `Select an object to edit its properties` + shortcut hints (`M`/`R`/`S` modes, `Ctrl+D` duplicate).

#### P1-3 — Menus hide shortcuts and the Help menu has nothing but About; key actions are hard to discover

- **What's wrong:** Keyboard shortcuts exist (Ctrl+N/O/S/I/E/Q, Ctrl+Z/Y, Ctrl+D, Delete, F6, M/R/S, etc.) but **no menu item displays its shortcut** — `New`, `Open…`, `Save`, `Undo`, `Redo`, `Import…`, `Preferences…` are plain labels with no right-aligned key hints; the only place shortcuts appear is in some button tooltips. `Help` contains only `About`. There is no in-app pointer to the user guide, keyboard cheat sheet, troubleshooting, or issue tracker. `Export…` lives only in the File menu even though exporting is the final step of every workflow; six primitives are repeated in both the Add menu and toolbar. Tooltips on `Import`/`Repair` exist but are invisible until hover. `Settle` is tucked into a nested `Modify ▸ Settle` submenu, and menu grouping does not consistently separate file/history/edit actions.
- **Where:** `menu_bar` `crates/app/src/lib.rs:3185–3390` (File items without shortcut text :3189–3250; Help menu only `About` around :3382–3388; `Settle` submenu around :3320–3340); shortcut handling in `handle_shortcuts` :3052+.
- **Why it matters:** discoverability is already weak from the visual noise elsewhere; hiding shortcuts and all help behind hover/About makes users click through menus and guess gestures, and a menu literally named Help with one item looks unfinished.
- **Recommended fix:**
  - render shortcut labels right-aligned in menu rows (custom menu item using `egui::Button::new(...).shortcut_text(...)` or equivalent layout; use `Ctrl+Z`, `Ctrl+Shift+Z`/`Ctrl+Y`, `F6`, `Ctrl+I`, `Ctrl+E`, `Ctrl+D`, `Del`);
  - add separators: File `New/Open/Open Recent | Save/Save As | Import/Export | Quit`; Edit `Undo/Redo | Duplicate/Delete | Preferences`;
  - expand Help to `User guide` (opens docs/user-guide.md in the OS viewer or an in-app quick-help modal), `Keyboard shortcuts` (single sheet listing navigation, modes, edit, file), `Troubleshooting`, `Report an issue` (link to issue tracker), separator, `About Fettle`;
  - add `Export` to the toolbar; remove duplicated primitive buttons from the toolbar in favour of the `+ Add` menu; add a tiny search/command hint in Help or a `Ctrl+K` command palette as a stretch.

#### P1-4 — Viewport orientation, navigation and scale cues are weak; the grid dominates and nothing teaches navigation

- **What's wrong:** Orientation is reduced to three tiny dark pill buttons `+X +Y +Z` (`ui-scene.png` top-right of viewport, ~28×18 px, low contrast). There is no negative axis, no view cube/compass, no labelled axis triad, no grid-spacing label, no bed dimensions, and no mm scale reference anywhere in the viewport (the only unit cue is the selected-object bbox text drawn bottom-left by code). The grid is a high-contrast mesh covering almost the entire viewport; the print-bed boundary is a thin faint edge hard to distinguish from ordinary grid lines. Default framing leaves the box and cylinder fairly small in a large empty viewport. There is no visible navigation hint on first run (it is only in Preferences hints/tooltips/hover), so a new user must guess RMB orbit / MMB zoom / shift-pan. There is also no visible unit-of-measure cue near the bed.
- **Where:** `ui-empty.png`, `ui-scene.png`, `ui-x11.png`; axis pill block in `viewport_overlays` `crates/app/src/lib.rs:4388–4425`; grid/bed/axes rendering in `crates/app/src/viewport.rs` (WGSL/grid paths); bbox overlay :4436–4460 in `viewport_overlays`.
- **Why it matters:** in a 3D tool the viewport is the product. Without scale and orientation cues users cannot judge model size or camera direction at a glance, and without a visible navigation hint first-time users are stuck; the busy grid also competes with the model.
- **Recommended fix:**
  - build an orientation widget top-right: a compact view cube/compass (~80–96 px) or labelled RGB axis triad with X/Y/Z letters and tick marks; make the six face directions clickable (front/back/left/right/top/bottom) with hover highlight, replacing the `+X/+Y/+Z` pills;
  - bottom-left viewport legend: `Bed 200 × 200 mm · Grid 10 mm` plus a 50 mm scale bar; optionally an object-dimension chip near the object when selected;
  - lower grid contrast (e.g. lines at 10–15% opacity, major lines 20–25%, bed outline in accent teal at ~35–40% and a subtle fill), fade far grid lines with distance;
  - default fit to ~70% of viewport height/width and slightly lower pitch so the bed reads as a stage; keep `F6` fit;
  - show a dismissible first-run navigation hint line near the bottom of the viewport (`RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit — see Preferences`); repeat in tooltip/hover.
  - Note: the mode buttons currently only exist in the gizmo overlay (`draw_gizmo` :4528–4536); pin them in the toolbar as per P0-3.

#### P1-5 — Dialog system is unstyled and inconsistent (code-observed — not visually confirmed)

- **What's wrong:** Dialogs use a bare `egui::Modal` with `ui.set_max_width(520.0)` and no minimum/fixed width or common grid; body content is free-form rows; there is no `ScrollArea` (the release notes even list “dialog bodies are not scrollable” as a known limit). Action rows put the primary action first on the left (`Import` then `Cancel` in the Import dialog at `lib.rs:5187–5200`), all buttons identical default egui weight with no primary/accent styling; there is no autofocus on the first field, no consistent Enter = confirm / Esc = cancel handling, and validation errors are only red text appended below fields/buttons (`Color32::from_rgb(240,120,90)`), with no red field border or message tied to the offending input. Dense help sentences sit inside dialog bodies. Modal dialogs are used for everything, including informational About, without a consistent width or spacing rhythm.
- **Where:** `show_dialog` `crates/app/src/lib.rs:5156–5816` (`egui::Modal` + `ui.set_max_width(520.0)` around :5173–5177; Import dialog buttons :5187–5200; per-dialog error labels throughout; no `ScrollArea`).
- **Why it matters:** dialogs are where risky operations (export, simplify, bool, cut, emboss) ask for input and report validation; inconsistent alignment, weak primary buttons and misplaced errors make users hesitate and misclick, especially at minimum window heights.
- **Recommended fix:** standardise a dialog shell:
  - width 480 px default, min 420 / max 560; title 17 px semibold, 1 px separator, 16 px body padding, body inside `ScrollArea::vertical()` with max height ~70vh; footer separated by divider;
  - two-column grid: labels 140 px muted right-or-left aligned, controls fill remaining; 8 px row gap; section subheads for multi-part dialogs;
  - footer buttons right-aligned: `Cancel` (secondary, left of primary) then primary action with accent fill (`Import`, `Export`, `Simplify`, etc.); Enter triggers primary when valid, Esc triggers Cancel; autofocus first field;
  - field errors: red 1.5 px field border + icon/message directly under the field; summary error banner only for operation-level failures; wire `aria-invalid`/described-by via widgets where available;
  - move long explanatory copy to one-line hint text or a `(?)` tooltip; shorten labels (`Units` segmented `mm | cm | in` as segmented control, not radio dots);
  - add screenshot tests for Import, Preferences, Simplify and Repair report dialogs.

#### P1-6 — Selection uses a harsh orange fill that hides the object's colour, mode controls are contextual, and long-operation feedback is easy to miss

- **What's wrong:** Three feedback problems show up in `ui-selected.png`. **Selection:** selecting `box` replaces the object's rendered colour with a flat saturated orange fill (`30 × 30 × 30 mm` box turns #EF9A3C-ish), hiding its material colour (#B8C2D4 in the Colour picker) and flattening the shading; meanwhile the Objects list only adds a faint default selectable highlight and a tiny ~10 px amber `primary` word beside the name. There is no selection summary chip in the viewport other than an unlabeled bottom-left bbox text (`30 × 30 × 30 mm`), and the gizmo handles are thin ~25 px RGB arrows with tiny/no axis letters, hard to hit and read against the orange fill. **Mode:** the only `Move | Rotate | Scale` control is a tiny `Gizmo  Move  Rotate  Scale` text strip overlaid at viewport top-left and only appears once something is selected (confirmed in `ui-selected.png`; absent in `ui-scene.png`/`ui-x11.png`), so mode state has no stable home and is absent when nothing is selected. **Long-operation feedback:** busy text (`Simplifying… 42% · 3.1 s`, `Cancel operation`) lives only in the 12 px bottom status line (see P0-4); there is no progress bar, no operation header near the viewport, and no recent-messages log, so the “app is alive” signal sits in the lowest-attention corner. Errors only recolour status text.
- **Where:** `ui-selected.png` vs `ui-scene.png`; selection rendering in viewport/shaders (`crates/app/src/viewport.rs`) and `object_row` `crates/app/src/lib.rs:3616–3745`; mode toggles `draw_gizmo` :4528–4536; bbox overlay in `viewport_overlays` :4436–4460; status busy UI `status_bar` :4137–4173.
- **Why it matters:** the user must always know what is selected, which transform tool is active, and whether a long operation is running or failed. A full orange repaint of the selection distorts colour and shading judgement (and hides whether a colour edit took effect), while contextual mode controls and bottom-edge progress leave the workspace ambiguous.
- **Recommended fix:**
  - keep the object's base colour and shading; show selection with an emissive rim/outline (2–3 px accent) plus a subtle inner tint, and render the gizmo origin/handles larger (~32–36 px length, 12–14 px hit radius, soft hover halo, readable X/Y/Z letters). Show the object's real colour while selected so colour edits are visible;
  - persistent `Move | Rotate | Scale` segmented control in the toolbar and/or Properties header with clear active fill; keep the viewport mode strip as a secondary status badge;
  - strengthen the list row: 3 px accent left bar + tinted row background + bold name, keep `primary` as an outlined pill; add a viewport chip `box — selected · primary · 30 × 30 × 30 mm` near the bbox text;
  - make long-operation progress a viewport overlay card top-centre (`Simplify — 42%` + thin bar + elapsed + real Cancel button), keep the status line for the final result; add a dismissible toast/banner for errors/warnings with the full message and a “details” affordance; keep last ~20 messages in a clickable status/activity popover.
---

### P2 — polish

#### P2-1 — No brand presence, no appearance settings (theme/density), small default text on HiDPI

- **What's wrong:** The app has icons assets and a good tagline (`Repair. Reshape. Print.`) but none of that appears inside the workspace; no wordmark/logo in empty state/About/sidebar, no menu icons. Preferences only offers navigation preset + camera inversion — no theme (dark/light/system), UI scale/density, or font-size option. Default egui text at 12 px is small on high-DPI displays where the app is likely used.
- **Where:** screenshots; Preferences dialog code around `Dialog::Preferences` in `show_dialog` (~:5690–5720); `main.rs` app setup.
- **Why it matters:** identity and readability settings are table stakes for a v1 desktop tool; the icon/branding work already exists but is invisible in-use.
- **Recommended fix:** small Fettle mark/wordmark top of Objects panel or empty card; use assets/icon-256 in About; add Preferences `Appearance` group: `Theme` (Dark / Light / System), `UI scale` (90–150% or Compact/Comfortable), persisted in settings.json; verify contrast in both themes.

#### P2-2 — Object list rows lack fixed columns and icons; naming is raw and rename is hidden

- **What's wrong:** Rows show raw object names (`box`, `cylinder` in lowercase from the fixture) followed by a bare checkbox whose x-position depends on name length (no eye icon, no fixed visibility column); no colour chip, type icon or triangle count in the row; header `(2)` is a plain label after `Objects`; rename is double-click-only with no context menu or visible affordance.
- **Where:** `ui-scene.png`/`ui-x11.png`; `objects_panel`/`object_row` `crates/app/src/lib.rs:3579–3745`.
- **Why it matters:** the Objects panel is the model tree for multi-object scenes; variable columns and hidden rename/delete actions make scanning and managing objects harder than necessary.
- **Recommended fix:** row layout = 20 px eye toggle (fixed left) · 12 px colour dot/type glyph · flex name with ellipsis + hover tooltip · optional tri count muted right; selection background + accent bar; right-click context menu (`Rename`, `Duplicate`, `Delete`, `Fit to object`); title-case display names while keeping filename property; render count as a small rounded pill.

#### P2-3 — Numeric input and formatting are inconsistent (plain text fields, Enter-only commit, no unit suffix)

- **What's wrong:** Transform fields are raw text edits sized 80 px with no unit suffix inside the field, no drag/step affordance, Enter-only commit and no inline error border; labels carry units inconsistently (`Position X (mm)` vs `Rotation X (deg)` vs `Scale X`); values are formatted sometimes with decimals/sometimes rounded (`4,000.0 mm³`, `Bounding box` text), and colour hex commits only on Enter. Tab order is a flat sequence through 9 fields rather than grouped axes; `Lock proportions` sits after all rows.
- **Where:** `properties_panel` `crates/app/src/lib.rs:3805–3997` and `apply_tf_field` :3998+; formatting helpers `fmt_len`/`fmt_vol`/`fmt_bbox` :96–145.
- **Why it matters:** numeric editing is the main precision workflow for 3D printing; text-only 80 px inputs make simple nudges slow and error-prone, and inconsistent units undermine trust in dimensions.
- **Recommended fix:** use `egui::DragValue` (with speed 0.1/1.0, min/max, suffix ` mm`/`°`) or numeric input with unit suffix; commit on blur and Enter; red border + inline message on parse/range error; group by X/Y/Z rows; consistent one-decimal mm and degree display, compact thousands separators; tooltips showing full precision.

#### P2-4 — Panel proportions and collapsibility: viewport should be the hero, panels should get out of its way

- **What's wrong:** Objects is 240 px and Properties ~244–280 px, fixed and always visible; there are no panel collapse buttons, icon-rail mode, resize grips, or `View` menu toggles; the populated Objects panel has 95% empty space below two rows while the user cannot reclaim that width for the viewport. The empty Properties panel likewise takes ~244 px for one faint sentence. The viewport is already the main event but gets ~57% of width at 1280 and under 50% at 960.
- **Where:** screenshots; `objects_panel` :3579–3615, `properties_panel` :3805–3810; `main.rs` min width.
- **Why it matters:** 3D work is viewport-centric; rigid panels shrink the model and create dead space, and first-run users see two mostly empty sidebars around the one useful area.
- **Recommended fix:** allow collapsing either panel to a 36–40 px icon rail (`Objects`, `Properties` buttons) with animated width, add visible resize handles and a `View ▸ Show Objects / Show Properties` toggle (persist state in settings); default both panels to 260 px but let the viewport reclaim all extra space; in empty state auto-collapse Properties or replace with compact onboarding hints; consider moving snapping/colour into collapsible sections.

---

## 4. Top 10 recommended improvements (act on these first)

1. **Fix the collapsed empty Objects panel** (lock to 240 px in empty and populated states) and build a proper first-run onboarding card that masks the grid/axes, with one primary `Import a model…` action, a primitive chip row, and a supported-formats line.
2. **Redesign the toolbar into grouped icon+label actions:** Import/Export, Repair primary, icon Undo/Redo, Fit, a real Flat|Smooth control, persistent Move|Rotate|Scale segmented control, one `+ Add ▾` primitive menu, and no wrap at 960 px.
3. **Introduce a minimal design system** — explicit visuals, palette, 13.5 px body / 15 px headings, 8 px grid, 12 px panel padding, accent/focus colours — and replace `.weak()` onboarding/instruction text with readable ≥4.5:1 text.
4. **Rebuild the status bar** as a 30 px three-zone strip with truncation/tooltips; move long-operation percent progress + Cancel into a viewport overlay progress card, and show errors as dismissible viewport banners with full detail.
5. **Refactor the Properties panel:** vertical scroll, collapsible sections, X/Y/Z grouped DragValue fields with unit suffixes, stronger empty state, 28×28 colour swatches; verify it fits 600 px height without clipping.
6. **Add a viewport orientation kit:** clickable view cube/compass or labelled XYZ triad, `Bed 200 × 200 mm · Grid 10 mm` legend + 50 mm scale bar, calmer grid with accent bed outline, tighter default framing, and a dismissible navigation hint.
7. **Polish menus:** right-aligned shortcut hints on every item, Help menu with User guide / Keyboard shortcuts / Troubleshooting / Report an issue / About, Export in the toolbar, remove Add-menu/toolbar duplication.
8. **Make selection and mode obvious without repainting the model orange:** keep the object's colour/shading, use an accent rim/outline + stronger list-row accent, add a persistent mode control and viewport selection chip, and enlarge/clarify gizmo handles.
9. **Standardise dialogs:** consistent 480–560 px width, scrollable body, label/control grid, right-aligned accent primary + secondary Cancel, Enter/Esc/autofocus, inline field-level errors; add dialog screenshot tests.
10. **Object list and numeric polish:** fixed row columns with eye icon/colour chip/truncated name/context menu; consistently formatted numeric fields and units; add Appearance settings (theme/UI scale) and use the Fettle mark inside the app.

---

## 5. What's working

- **The basic information architecture is right:** menu bar → toolbar → Objects panel (left) / viewport (centre) / Properties panel (right) → status bar is the conventional, learnable 3D-tool arrangement; the viewport clearly dominates once populated (the issue is polish/hierarchy, not the layout concept).
- **The renderer looks clean:** flat/smooth shading reads well, the box and cylinder have clean silhouettes against the dark blue-grey viewport, and the print-bed grid gives useful spatial grounding.
- **Copy is honest and plain-language:** repair results, error messages, unsupported-file text and operation names avoid jargon and say what happened; “No issue is silently declared fixed” is reflected consistently in the product surface.
- **Good primitives exist:** the workspace already has an inline empty-state CTA, drop overlay, tooltips on many buttons, `Objects`/`Properties` headings, a diagnostics readout with idle state, and feature-complete dialogs for Import/Export/Cut/Hollow/Simplify/Emboss/Lithophane/Preferences/About/Repair report.
- **Performance hygiene shows:** `ui-x11.png` correctly reports `idle | 264 tris | 2 objects` when nothing changes, and the real window opens quickly at 1280×800 with no startup popups.

---

### Notes for the next iteration

- This review deliberately did not re-litigate copy contracts or earlier phase decisions; it judges the shipped surface at `019679c`.
- Selected Properties, contextual gizmo/mode strip and selection rendering are now visually confirmed (`ui-selected.png`); open menus, dialogs, busy overlay and hover hints remain uninspected and should be photographed with the existing smoke capture / kittest harness before implementation starts. The findings marked “code-observed” are strong enough to schedule but should be confirmed visually in the next pass.
- All findings are layout/copy/interaction-design fixes; none require renderer or engine changes.
