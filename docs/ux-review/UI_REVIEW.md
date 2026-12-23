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

**Visual coverage (updated after Round 2):** confirmed from real screenshots are the empty state, loaded scene, selected-object Properties panel, all six menus, the Preferences/Simplify/Export/About dialogs, and the Simplify busy/cancelled states (see `## Round 2 — virtual-desktop states (verified)` below). **Still not visually inspected:** the native Import file chooser, in-dialog validation errors, hover tooltips, the Repair report, and the Cut/Hollow/Emboss/Image to Lithophane/Settle dialogs. Findings about those remaining states are labelled **“code-observed (not visually confirmed)”** and are grounded in the source lines cited, not invented screenshots. No kittest harness run was performed in either pass.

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

#### P1-3 — Menus hide shortcuts and the Help menu has nothing but About; key actions are hard to discover (verified Round 2)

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

#### P1-5 — Dialog system is unstyled and inconsistent (verified Round 2)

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


---

## Round 2 — virtual-desktop states (verified)

**Environment:** XFCE virtual desktop on display `:20` (1440×900), `XAUTHORITY=/home/sheppe/.hermes/bot-desktop/Xauthority`; helper `/home/sheppe/.hermes/cache/scratch/fettle-ux-review/desk/desk.sh`; Fettle window 1280×800 at +6+71, driven with `xdotool` and captured window-only with ImageMagick `import -window 14680066`; interrupted-launch app reused, then a second instance opened `high_genus_100k.fettle` (130,572 triangles, saved with `fettle run` from the Phase 3.7 corpus STL). App version 0.2.0; code same as `019679c` (HEAD `2722f05` docs-only). All screenshots below are in `docs/ux-review/images/`.

### What was photographed

| State | Screenshot | Result |
|---|---|---|
| File menu (open) | [images/r2-menu-file.png](images/r2-menu-file.png) | Full menu captured |
| Edit menu (open) | [images/r2-menu-edit.png](images/r2-menu-edit.png) | Full menu captured |
| Add menu (open) | [images/r2-menu-add.png](images/r2-menu-add.png) | Full menu captured |
| Combine menu (open) | [images/r2-menu-combine.png](images/r2-menu-combine.png) | Full menu captured |
| Modify menu (open) | [images/r2-menu-modify.png](images/r2-menu-modify.png) | Full menu captured |
| Help menu (open) | [images/r2-menu-help.png](images/r2-menu-help.png) | Full menu captured (only `About`) |
| Preferences dialog | [images/r2-dialog-preferences.png](images/r2-dialog-preferences.png) | Opened via `Edit ▸ Preferences…`; preset dropdown, hint, invert checkbox, `Close` |
| Simplify dialog (default) | [images/r2-dialog-simplify.png](images/r2-dialog-simplify.png) | Opened via `Modify ▸ Simplify…` with the box selected |
| Simplify dialog (`Set target` selected) | [images/r2-dialog-simplify-target.png](images/r2-dialog-simplify-target.png) | Radio clicked; target field visible/focused-capable |
| Export dialog | [images/r2-dialog-export.png](images/r2-dialog-export.png) | File name, Format, Units, Scope, `Export`/`Cancel` |
| About dialog | [images/r2-dialog-about.png](images/r2-dialog-about.png) | Plain text lines + `Close` |
| Attempted Import (native chooser) | [images/r2-dialog-import.png](images/r2-dialog-import.png) | **NOT the chooser** — shows only the File menu open; native GTK picker was never captured (see “Not verified”) |
| Loaded high-genus scene | [images/r2-scene-highgenus.png](images/r2-scene-highgenus.png) | `high_genus_100k` loaded (130,572 tris) |
| Busy Simplify | [images/r2-busy-simplify.png](images/r2-busy-simplify.png) | `Simplifying… 74% · 0.3 s` + `Cancel operation` in status bar |
| After Cancel | [images/r2-busy-cancelled.png](images/r2-busy-cancelled.png) | `Cancelled. Scene unchanged.`; Triangles still 130,572 |

**Stale capture — not evidence:** `images/r2-dialog-simplify-validation.png` was overwritten after the dialog had already closed and selection cleared (shows the empty app). It is **not** used or linked as validation evidence anywhere in this review.

### New findings (ranked, continuing Round 1 numbering)

#### P1-7 — Menus are bare text lists: no shortcut hints, no icons, tight rows, and misleading enabled states (verified Round 2)

- **What's wrong:** All six menus were photographed. **File:** `New`, `Open…`, `Open Recent ▸` (right arrow), `Save`, `Save As…`, `Import…`, `Export…`, separator, `Quit` — no shortcut hints anywhere (`Ctrl+N`, `Ctrl+O`, `Ctrl+S`, `Ctrl+Shift+S`, `Ctrl+I`, `Ctrl+E`, `Ctrl+Q` all missing). **Edit:** `Undo`, `Redo`, `Duplicate`, `Delete`, separator, `Preferences…` — all plain labels; disabled `Duplicate`/`Delete` differ only by slightly greyer text. **Add:** six bare names (`Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge`) with no icons or defaults shown. **Combine:** `Merge`, `Subtract`, `Intersect` all grey when no selection, with no inline hint why. **Modify:** `Repair`, `Cut…`, `Hollow…`, `Simplify…`, `Emboss…`, `Settle ▸`, `Image to Lithophane…`; `Settle`'s parent row looks enabled even with nothing selected while its children are disabled. **Help:** one item, `About`. Dropdowns are fit-to-text width, ~20 px row pitch, flat `#232527`-ish fill with a 1 px border, no checkmarks, no icons, no submenu chevrons beyond `▸` text. This confirms and sharpens Round 1 **P1-3** (now verified, not code-observed).
- **Where:** [r2-menu-file.png](images/r2-menu-file.png), [r2-menu-edit.png](images/r2-menu-edit.png), [r2-menu-add.png](images/r2-menu-add.png), [r2-menu-combine.png](images/r2-menu-combine.png), [r2-menu-modify.png](images/r2-menu-modify.png), [r2-menu-help.png](images/r2-menu-help.png); `menu_bar` `crates/app/src/lib.rs:3185–3390`; `Settle` submenu parent enabled unconditionally (~:3320–3340).
- **Why it matters:** the menus are the only complete discoverability surface for file/edit operations; with no shortcut hints the keyboard features may as well not exist, and a `Help` menu with one item looks unfinished. An enabled-looking `Settle` parent that contains only disabled items makes the user click for nothing.
- **Recommended fix:** right-align shortcut labels on every item (File/Edit/Import/Export/Preferences/Quit; Undo `Ctrl+Z`, Redo `Ctrl+Y`); add `Help ▸ User guide / Keyboard shortcuts / Troubleshooting / Report an issue / About`; wrap `Settle` submenu button in the same `one`-selection enable gate as its children (and set a tooltip `Select one object first.`); put hints on disabled items (`Select at least 2 objects to Subtract.` as tooltip/row hint); add subtle icons or at least consistent icon column; widen row pitch to 24 px and use a consistent min width (~220 px) so labels and hints align; remove the Add-menu/toolbar duplication per P0-3.

#### P1-8 — Dialogs are raw egui modals with ragged alignment, weak primary actions and dense micro-copy (verified Round 2)

- **What's wrong:** Preferences, Simplify, Export and About are all ~535 px wide `egui::Modal` boxes with roughly 8 px inner padding, left-aligned title ~17 px semibold, a thin separator, and content stacked without a label/control grid. All action buttons are identical default-grey egui buttons, left-aligned, with primary action *before* secondary: `Simplify` then `Cancel` (`r2-dialog-simplify*.png`), `Export` then `Cancel` (`r2-dialog-export.png`), lone `Close` (`r2-dialog-about.png`, `r2-dialog-preferences.png`). Nothing is accented as primary; `Close` looks as weak as a disabled control. **Preferences:** `Navigation preset` label + small plain grey `Fusion 360` dropdown; the preset hint is a dense two-line paragraph at body size that wraps mid-phrase (`… Zoom: wheel or` / `middle-drag · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`); `Invert vertical camera motion (pan & orbit)` checkbox is the clearest element; `Applies immediately.` is the faintest text in the dialog. **Export:** `File name [model.stl] [Browse…]`, then `Format ● STL  ○ OBJ  ○ 3MF` and `Units ● mm ○ cm ○ in` packed tightly as inline radio dots; `Scope ○ Selection (disabled grey) ● All visible` barely distinguishes the disabled option; no format/units hint or output-location indication. **About:** five plain same-weight lines (`Fettle`, `Version 0.2.0`, `Repair. Reshape. Print.`, `MIT License`, one-line description) and `Close`; no mark/icon, no link styling, no copyright/build info. This confirms and details Round 1 **P1-5** (now verified, not code-observed).
- **Where:** [r2-dialog-preferences.png](images/r2-dialog-preferences.png), [r2-dialog-simplify.png](images/r2-dialog-simplify.png), [r2-dialog-export.png](images/r2-dialog-export.png), [r2-dialog-about.png](images/r2-dialog-about.png); `show_dialog` `crates/app/src/lib.rs:5156–5816` (`Modal` + `set_max_width(520.0)` ~:5173–5177; Import/Export button rows left-aligned; Preferences preset block around :5700; About block near :5720).
- **Why it matters:** dialogs are the decision points for every risky operation (export, simplify, preferences); equal-weight left-aligned buttons and unaligned labels make scanning slower and increase misclick risk, while the dense low-contrast hint text is hard to read at 1280×800 and worse at 100% scaling on HiDPI.
- **Recommended fix:** standardise a dialog shell (480–560 px width, 16 px padding, 12-column label/control grid, footer divider, right-aligned buttons with secondary `Cancel`/`Close` left of an accent primary action, Enter/Esc, autofocus first field). Preferences: group under `Navigation` / `Camera` headings, give the preset hint 12 px line-height 1.4 and italic/muted style or a `(?)` tooltip, style `Applies immediately.` as a muted footnote, and add a `Reset to defaults` button. Export: convert Format/Units/Scope to labelled segmented controls or stacked radio rows with 24 px spacing (disabled Scope row with explanatory tooltip `Select objects first`), add filename/extension validation and last-used directory hint. About: add the Fettle mark (assets/icon), MIT link, copyright line and version/commit build line; use a proper primary `Close`/`OK` or “Copy version info” button. All dialogs: body `ScrollArea`, inline error styling per P1-5/P1-9.

#### P1-9 — Simplify dialog shows two ratio controls for the same value and an enabled-looking target field while `Keep ratio` is active (new, verified)

- **What's wrong:** In the default Simplify dialog (`r2-dialog-simplify.png`) the first row is a slider with its own inline box `50` and the label `Ratio (%)`, immediately followed by a **second** row labelled `Ratio (%)` with another `[50]` text field, and then `Target triangles [6]` — all controls are visible and look active at once. It is unclear which ratio box is authoritative, and a user in ratio mode can type into `Target triangles` with no visual indication that it is ignored. The two radio buttons `Keep ratio` / `Set target` sit on one row with cramped spacing. Selecting `Set target` works (the target field gets the focus outline, `r2-dialog-simplify-target.png`), but the duplicate ratio controls remain on screen. Pressing Enter after typing `1` into `Target triangles` did not surface an error; the click sequence that followed closed the dialog before a validation message could be captured, so **validation presentation remains unverified** (code-observed only: `Target triangles must be a whole number of at least 2.`).
- **Where:** [r2-dialog-simplify.png](images/r2-dialog-simplify.png), [r2-dialog-simplify-target.png](images/r2-dialog-simplify-target.png); Simplify dialog block in `show_dialog` `crates/app/src/lib.rs:5470–5540` (dual ratio controls: slider + ratio text field + target field; validation branch `… >= 2` with error string).
- **Why it matters:** the dialog asks for one number but shows two ratio inputs plus a live-looking target input; users will edit the wrong control and wonder whether target mode applied. This is the main editor for the headline Simplify feature — ambiguity here reads as unfinished.
- **Recommended fix:** make mode an explicit two-tab segmented control `Keep ratio | Set target` at the top; show **only** the active mode's controls beneath it (ratio: one `DragValue`/field with `%` suffix plus slider bound to it — remove the duplicate label+field; target: single field with `triangles` suffix and a `≈ X% of current` helper line). Disable/hide the inactive group (if both must remain, dim it strongly and make the labels unambiguous: `Keep ratio (%)` and `Target triangle count`). On invalid input, keep the dialog open, mark the field with a red border and show the error directly beneath it, move focus to the invalid field; allow Enter to submit the dialog from any field. Show `Current: 130,572 triangles → 65,286` preview.

#### P1-10 — Busy Simplify feedback is readable but tiny, lives only in the bottom-left status bar, and the selected model is drowned in orange (verified Round 2)

- **What's wrong:** On `high_genus_100k.fettle` (130,572 tris) the Simplify dialog closed at dispatch and the 800 px window showed progress only in the bottom status bar: a tiny spinner glyph, `Simplifying… 74% · 0.3 s` in bold white, and a ~76×16 px grey `Cancel operation` button, followed on the same line by `Repair summary  Repair: "high_genus_100k" — watertight` and `Diagnostics 23 fps · 42.9 ms | 130,572 tris | 1 object`. The viewport shows no progress indicator at all; the entire model is flat orange (selection fill), obscuring its shape so it reads like an error state. Clicking `Cancel operation` worked correctly: busy cleared, status read `Cancelled. Scene unchanged.`, `Triangles` stayed `130,572`, and Diagnostics returned to `idle | 130,572 tris | 1 object` with no stale result. This visually verifies Round 1 **P0-4** and **P1-6** (busy part) and the Round 1 claim that the Cancel control is a tiny status-bar button.
- **Where:** [r2-busy-simplify.png](images/r2-busy-simplify.png), [r2-busy-cancelled.png](images/r2-busy-cancelled.png), [r2-scene-highgenus.png](images/r2-scene-highgenus.png); `status_bar` `crates/app/src/lib.rs:4137–4173`; `busy_text()` `:1045–1080`; selection orange rendering in `crates/app/src/viewport.rs`.
- **Why it matters:** this is the owner’s original “no feedback → unacceptable” complaint; percentage progress now exists and is honest, but it is still an 11–12 px line at the far bottom-left with a 16 px-tall Cancel target, far from where the user is looking. On a 1440×900 desktop with a 1280×800 window it is easy to miss, and on long runs (owlbear ~10 s) the user must stare at the footer to know the app is alive.
- **Recommended fix:** keep the status line for the final outcome, but add a viewport-centred/top-centre progress card while busy: operation title `Simplifying high_genus_100k`, large percent `74%`, thin progress bar, `0.3 s elapsed`, and a real 32 px `Cancel` button (with `Esc` = cancel? if safe); animate the spinner subtly; on cancel show a dismissible toast `Cancelled. Scene unchanged.` near the top-centre instead of only bottom-left text. Replace the full orange selection fill with an accent outline/rim so the mesh stays readable while the operation runs, and keep the mesh visible with subtle dimming during busy ops.

#### P2-5 — About and Preferences need product polish: no mark, no links, no reset path (new, verified)

- **What's wrong:** The About dialog is a plain text dump with no Fettle icon/wordmark, no clickable MIT license link, no copyright/credits, and no version/build metadata beyond `Version 0.2.0` and the tagline. Preferences has no `Reset to defaults` action, no Appearance section, and no section headings; the preset hint is plain body text identical in weight to labels. Both dialogs use the same flat ~8 px padding as all other modals; the About `Close` button is the only control and is unstyled grey.
- **Where:** [r2-dialog-about.png](images/r2-dialog-about.png), [r2-dialog-preferences.png](images/r2-dialog-preferences.png); About/Preferences blocks in `show_dialog` `crates/app/src/lib.rs` (~:5690–5730).
- **Why it matters:** About is the canonical place users check version/license when filing a beta issue; a text-only box with no links or logo makes the app feel pre-alpha. Preferences users need a one-click way back after experimenting with presets/camera settings.
- **Recommended fix:** About: icon/wordmark, clickable `MIT License` and `Report an issue`/`User guide` links, `Version 0.2.0 (commit …)` line, `Copyright © 2026 Fettle contributors`, primary-styled `Close`. Preferences: `Navigation`, `Camera`, `Appearance` section headers; `Reset to defaults` button at bottom-left; add the Appearance theme/UI-scale controls from P2-1; use a short preset hint with tooltip.

### Confirmations, corrections and what remains unverified

- **Round 1 findings confirmed visually:** **P1-3 (menus)** and **P1-5 (dialogs)** are now verified with screenshots — their “code-observed” labels have been removed above. Round 1 **P0-4** (status bar crowding), **P1-6** (harsh orange selection fill, contextual-only Move/Rotate/Scale overlay, bottom-edge busy feedback), and **P2-1/P2-3** (no brand presence, plain text inputs) are consistent with what was photographed; the Round 1 claim that the busy Cancel button exists/works is confirmed, and the cancel result `Cancelled. Scene unchanged.` with unchanged 130,572 triangles confirms the generation-guard behaviour.
- **No Round 1 finding was overturned.** One refinement: the selection fill is even stronger than “subtle highlight” wording suggested — the entire object turns flat orange, hiding its material colour and shading; the Objects list highlight remains weak, so the two ends of selection feedback are mismatched.
- **New Round 2 findings:** P1-7 menus (verified expansion of P1-3), P1-8 dialogs (verified expansion of P1-5), P1-9 Simplify dialog control duplication/ambiguity, P1-10 busy Simplify feedback placement/size and orange-fill readability, P2-5 About/Preferences polish.
- **NOT verified (do not treat as seen):**
  - **Import chooser:** `r2-dialog-import.png` only shows the File menu open; the native GTK file picker was never captured (the attempt returned `Cancelled. Scene unchanged.`). No finding is made about the chooser's look or behaviour.
  - **Simplify validation error presentation:** `r2-dialog-simplify-validation.png` is a stale capture (dialog closed, selection cleared) and is **not** evidence; the code-observed error copy `Target triangles must be a whole number of at least 2.` and its presentation remain unverified visually.
  - **Hover tooltip** was not photographed (no tooltip screenshot captured in this round).
  - **Operation dialogs not photographed:** Repair report, Cut, Hollow, Emboss, Image to Lithophane, Settle (and any confirmation/busy variants for them).
  - **Native file pickers and OS titlebar/dark-theme integration** were only seen in the full-desktop capture, not evaluated as part of the app surface.

---

## UI-1 resolution (UI Fix Phase close-out)

**Status:** all P0 and P1 findings from Round 1/2 are resolved and verified; **Open P0/P1: 0** at the R6 spot-check (`b10faa7`, `docs/ui-fix/UX_R6_REVIEW.md`). The original critique above is kept intact. Fixes landed in the UI Fix Phase (UI-T0…UI-T10); tester verification closed at **64/64 harness checks** against `6cfb473` (`4fcdc47`), and the final visual pass closed the last P1 (R5-1 selection fill) in `a17043a` (`docs/ui-fix/UX_R6_REVIEW.md`). Review evidence files: `docs/ui-fix/UX_SHELL_REVIEW.md` (R2), `UX_R3_REVIEW.md` (R3), `UX_R4_REVIEW.md` (R4), `UX_R5_REVIEW.md` (R5), `UX_R6_REVIEW.md` (R6).

| Finding | Status | Ticket / commit | What changed | Verification evidence |
|---|---|---|---|---|
| **P0-1** Objects panel collapses empty / jumps populated | **Resolved** | UI-T1 `e831879` | Objects panel fixed at 240 px in empty and populated states; empty copy `No objects yet.` / `Imported models and primitives appear here.` | Tester R2 (`759daf4`) panel 240.0 empty + populated; UX R2 `UX_SHELL_REVIEW.md` (`shell-empty.png`, `shell-scene.png`, `shell-960-empty.png`) |
| **P0-2** Dim, overlapped, duplicated onboarding | **Resolved** | UI-T2 `58392c8`; T7 framing/polish `d2464c3`, `a17043a` | Centred 440×220 onboarding card painted above grid/axes: `Fettle` / `Start a model`, `Import a model or drop a file here`, `Import a model…`, `Add primitive` chips, `STL · OBJ · PLY · 3MF · .fettle`; 960 side margins fixed in R2d | Tester R2 (`ui_fix_onboarding_card` PASS); UX R2 `UX_SHELL_REVIEW.md`; R6 `UX_R6_REVIEW.md` (`r6-onboarding-960.png`) |
| **P0-3** Flat 14-button toolbar, no Export/Move-Rotate-Scale | **Resolved** | UI-T3 `68d17db` + alignment `7ad1f38`; T9 `6cfb473` | Grouped single-row toolbar: `Import`, `Repair`, `Export`, icon-only `Undo`/`Redo`, `Fit view`, `Flat \| Smooth`, persistent `Move \| Rotate \| Scale`, `+ Add ▾` palette with `Add Box`…`Add Wedge`; no wrap at 960; old Compass control removed (D-UI-5) | Tester R2 (`ui_fix_toolbar_960` PASS; 48/48 existing); UX R2 `UX_SHELL_REVIEW.md`, R3 `UX_R3_REVIEW.md`, R5 `UX_R5_REVIEW.md` |
| **P0-4** Overloaded status bar; busy progress hidden there | **Resolved** | UI-T4 `38bfed0` + shell fixes `2fb8005`; T7 banner inset `d2464c3` | 30 px three-zone status bar (left message with display names, centre repair summary fixed 220 px, right Diagnostics right-aligned 270 px); busy moved to top-centre viewport progress card with 32 px `Cancel operation`; dismissible error banner (`Scale factors must be positive numbers.`, etc.) | Tester R2 `ui_fix_busy_card` PASS, R3/R4 SHELL-1/2/3 PASS; UX R2 `UX_SHELL_REVIEW.md`, R3 `UX_R3_REVIEW.md` (`r3-props-selected.png`, `r3-props-960.png`), R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` |
| **P1-1** No design system; default egui styling and low contrast | **Resolved** | UI-T0 `8ac097f` + alignment `7ad1f38` | Explicit theme generator in `crates/app/src/theme.rs` (`fettle_app::install_ui_theme`, D-UI-6): dark window/panel/viewport/border surfaces, `#E7EAF0` / `#B1BAC7` / `#8E99A8` text, teal accent `#2FB6A8`, error `#FF6B5A`, type/spacing/control tokens | Tester R2 pixel probes `#1C1F25` / `#2FB6A8` exact; UX R2 `UX_SHELL_REVIEW.md` (P1-1 PASS visual), R3 `UX_R3_REVIEW.md` |
| **P1-2** Unstyled unscrollable single-column Properties, blank empty state | **Resolved** | UI-T5 `c6ae8e0`; R3-fixes `a6a4b8e`, `95627ed` | Fixed 280 px Properties; collapsible `Object` / `Transform` / `Snapping` (collapsed default) / `Colour`; grouped X/Y/Z rows with axis chips and 72 px fields; `DragValue` scrubbing; `Lock proportions` beside Scale; 28×28 swatch + hex; scrolls at 600 px; friendly empty state; red-border inline validation persistent (R3-1) | Tester R3/R4 `ui_fix_t5_properties` 6/6; UX R3 `UX_R3_REVIEW.md`, R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` (`r5-r3-inline.png`), R6 remains passing |
| **P1-3** Menus hide shortcuts; Help has only About | **Resolved** | UI-T6 `481cd16` + R3 fixes `a6a4b8e` | Custom 24 px menu rows with right-aligned mono shortcut hints and separators; exact disabled gating + `on_disabled_hover_text` tooltips incl. `Settle ▸` (`a6a4b8e`); Help = `User guide`, `Keyboard shortcuts` (in-app 17-row dialog), `Troubleshooting`, `Report an issue`, `About Fettle`; URLs on `main` (D-UI-3) | Tester R3 54/56, R4 58/59, R5 64/64; UX R3 `UX_R3_REVIEW.md` (menus/shortcut dialog, R3-3 later fixed `a6a4b8e`), R4 `UX_R4_REVIEW.md` (`r4-dialog-shortcuts.png`, `r4-settle-tooltip.png`), R6 `UX_R6_REVIEW.md` (R5-2 Ctrl shortcuts) |
| **P1-4** Weak viewport orientation/navigation/scale cues; grid dominates | **Resolved** | UI-T7 `d2464c3` + T7-D1 fix `95627ed` + polish `a17043a` | 96×96 clickable orientation compass with labelled X/Y/Z triad and six face views (`View from right (+X)`…); `Bed 200 × 200 mm · Grid 10 mm` legend + 50 mm scale bar; calmer grid + teal bed outline; default pitch 0.32 rad, Fit at 70 % framing (D-UI-2); dismissible bottom-centre navigation hint with `Dismiss navigation hint`; hint/legend collision fixed (`95627ed`), triad enlarged and onboarding 960 margins fixed (`a17043a`) | Tester R4/R5; UX R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` (`r5-t7-1280.png`, `r5-t7-960.png`), R6 `UX_R6_REVIEW.md` (`r6-compass.png`, `r6-onboarding-960.png`, `r6-t7-empty.png`) |
| **P1-5** Dialog system unstyled and inconsistent | **Resolved** | UI-T8 `ce62db0` + T8-D1 `95627ed` | Shared modal shell: card `#1C1F25`, 16 px padding, 10 px radius, 17 px title + separator, two-column label/control grid, scrollable body capped to `min(520 px, 70 %)`, footer divider, right-aligned secondary-left / accent primary-right buttons; autofocus, Enter/Esc, inline red-border field errors + message; shrink-wrapped heights fixed (`95627ed`); widths per per-dialog spec (480/520/560 + 2 px border) | Tester R4/R5; UX R4 `UX_R4_REVIEW.md` (T8-D1), R5 `UX_R5_REVIEW.md` (Preferences/About/Shortcuts/Export/Simplify/Cut/Hollow/Emboss/Lithophane) |
| **P1-6** Orange selection fill hides colour; modes contextual; feedback weak | **Resolved** | UI-T9 `6cfb473` + R5-1 rim fix `a17043a`; T4 `38bfed0` | Selection keeps base material colour/shading with a teal silhouette rim + amber primary dot (no fill replacement, verified R6); Objects row teal tint + 3 px accent bar + bold name + amber `primary` pill; viewport chip `{name} — selected · primary · 30 × 30 × 30 mm` and multi `2 selected · primary: box · 30 × 30 × 30 mm`; persistent `Move \| Rotate \| Scale` toolbar; larger labelled gizmo handles/rings/cubes/centre; busy progress card top-centre with `Cancel operation` | Tester R5 (64/64 after fix R2d); UX R5 `UX_R5_REVIEW.md` (R5-1 found), R6 `UX_R6_REVIEW.md` (R5-1 fixed, `r6-t9-unselected.png` vs `r6-t9-selected.png`, `r6-t9-multi.png`) |
| **P1-7** Round 2 menus bare lists, misleading enabled states | **Resolved** | UI-T6 `481cd16` + `a6a4b8e` | Shortcut hints, separators, 24 px rows, disabled gating for Combine/Modify/`Settle ▸` with tooltips (`Select an object first.` / `Select one object first.`); Help expanded; no duplicated toolbar Add buttons | Tester R3/R4/R5; UX R3 `UX_R3_REVIEW.md` (`r3-menu-*.png`), R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` (R3-2 withdrawn on full-res check) |
| **P1-8** Round 2 dialogs raw, left-aligned equal buttons, no grid | **Resolved** | UI-T8 `ce62db0` + T8-D1 `95627ed` | Shared T8 shell above; Preferences sections + `Reset to defaults`; About icon/version-commit/MIT link/copyright/primary `Close`; export/ops dialogs on label grid with `Cancel` left / primary right; Keyboard shortcuts on same shell; shrink-wrap (`95627ed`) | Tester R5 64/64; UX R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` (9 dialogs photographed; Import STL/Repair report/`Save changes?` remain visually unphotographed — shared shell, see residual notes) |
| **P1-9** Round 2 Simplify dialog duplicated ratio controls/target ambiguity | **Resolved** | UI-T10 `6cfb473` + R3-1 `95627ed` | Two-tab segmented `Keep ratio \| Set target`; only active tab controls are shown; Keep ratio slider + one `%` field bound; Set target field + `≈ {pct}% of current` + `{current} → {target} triangles`; validation `Ratio must be a number between 1 and 99.` / `Target triangles must be a whole number of at least 2.` with red border + inline message; `Cancel` left / `Simplify` primary right | Tester R5 64/64; UX R5 `UX_R5_REVIEW.md` (`r5-t10-keep.png`, `r5-t10-target.png`, `r5-t10-error.png`, `r5-t10-960.png`) |
| **P1-10** Round 2 busy Simplify tiny in status bar; model drowned orange | **Resolved** | UI-T4 `38bfed0`; UI-T9 `6cfb473`; R5-1 `a17043a`; T7-D1 `95627ed` | Viewport top-centre progress card: spinner, `Simplifying… 74% · 0.3 s`, 4 px teal bar, 32 px `Cancel operation`; cancel leaves scene unchanged (`Cancelled. Scene unchanged.`); selected mesh readable in base colour with teal rim (no orange/teal fill) | Tester R2 `ui_fix_busy_card` PASS, R5 64/64; UX R2 `UX_SHELL_REVIEW.md` (`shell-busy.png`, `shell-cancelled.png`), R5 `UX_R5_REVIEW.md`, R6 `UX_R6_REVIEW.md` |
| **P2-3** Inconsistent numeric input/formatting (absorbed into T5) | **Resolved in part; P2 suffix left** | UI-T5 `c6ae8e0` + R3-1 `a6a4b8e` / `95627ed` | Grouped X/Y/Z `DragValue` rows with axis chips, right-aligned mono values, Enter/blur commit, Esc revert, red border + inline parse/range message, `Position X (mm)` etc accessible labels; per-field ` mm`/`°` suffix remains in row headers (`Position  mm`, `Rotation  °`) — listed as left P2 note below | Tester R4/R5 `ui_fix_t5_properties`; UX R3 `UX_R3_REVIEW.md`, R5 `UX_R5_REVIEW.md`, R6 `UX_R6_REVIEW.md` |
| **P2-5** About/Preferences need product polish (absorbed into T8) | **Resolved** | UI-T8 `ce62db0` + T8-D1 `95627ed` | Preferences: `Navigation` / `Camera` headings, preset dropdown + exact hint, `Applies immediately.`, `Reset to defaults` left (status `Preferences reset to defaults.`) + primary `Close` right. About: icon, `Fettle`, `Version 0.2.0 (commit {short})`, tagline, description, underlined `MIT License` link, `Copyright © 2026 Fettle contributors`, primary `Close`; both shrink-wrapped | Tester R4/R5; UX R4 `UX_R4_REVIEW.md`, R5 `UX_R5_REVIEW.md` (`r5-pref.png`, `r5-about.png`), R6 `UX_R6_REVIEW.md` |
| **P2-1** No brand presence / appearance settings (theme, density, HiDPI) | **Deferred** | — | Brand mark now appears in About and onboarding card (`58392c8`, `ce62db0`), but Appearance settings (theme Light/Dark/System, UI scale/density), wordmark in the workspace/sidebar, and HiDPI font-size controls were not built in UI-1 | Reviewed in `TEAM_LOG` scope; deferred beyond v1.0 UI fix phase |
| **P2-2** Objects rows lack fixed columns/icons; rename hidden | **Deferred** | — | Selection styling now has a fixed accent bar and pill (`6cfb473`), but eye toggle/colour chip/type glyph/triangle-count column, title-case display names, rename context menu (`Rename`/`Duplicate`/`Delete`/`Fit to object`) were not built | Deferred; no open P0/P1 |
| **P2-4** Panel proportions/collapsibility (icon rail, resize handles, View toggles) | **Deferred** | — | Panels are now fixed 240/280 px with scrolling Properties (`e831879`, `c6ae8e0`) and onboarding/overlays no longer collide, but collapsing panels to icon rails, resize grips and `View` show/hide toggles were not built | Deferred; viewport remains the flexible hero |

### R3–R6 P2 follow-ups: done vs left

**Done and verified**

- Keyboard shortcuts shortcut-column width (`a6a4b8e`; R4 `r4-dialog-shortcuts.png`), disabled `Settle ▸` tooltip `Select one object first.` (`a6a4b8e`; R4 `r4-settle-tooltip.png`), unchecked checkbox border contrast (`a6a4b8e`; R5).
- Onboarding card side margins at 960×600, compass triad enlarged to ~60–64 px, Simplify body white scrollbar removed (`a17043a`; R6 `UX_R6_REVIEW.md`).
- `Ctrl+E`/Ctrl shortcuts work after clicking the viewport (`a17043a`; R6 `r6-ctrle.png` shows Export dialog; synthetic instant `xdotool key ctrl+e` was timing-sensitive, held keydown/up reproducible).
- Selection base-colour preservation with teal rim — R5-1 closed (`a17043a`; R6 `r6-t9-unselected.png` vs `r6-t9-selected.png`).
- Simplify Set target / validation / 960×600, T10 Keep ratio, dialog shrink-wrap, inline error persistence — all verified in R5 `UX_R5_REVIEW.md` / R6 `UX_R6_REVIEW.md`.

**Left as open P2 polish (not blocking; no open P0/P1)**

- Per-field ` mm` / `°` suffixes still live in Properties row headers instead of inside each DragValue field (R3–R6).
- Multi-select status left message still reads `Selected "box".` (primary name) rather than `Selected 2 objects.`; the viewport chip carries the full multi summary (R5).
- Onboarding eyebrow wordmark alignment and multi-select status wording remain stylistic polish; Compass hover ring drawn over the Z label was noted in R4 (triad enlarged in R6 but ring z-order not rechecked).
- Esc-on-menu clearing selection was observed once in R5 (`Selection cleared.` status); not re-exercised in R6 — verify in harness before changing behaviour.
- Add menu min width (220 px) was included in `a6a4b8e` per `TEAM_LOG`, not re-photographed in R5/R6.
- T8 dialogs **Import STL, Repair report, `Save changes?`** and an Export empty-filename inline-error state were not separately photographed by UX in R4/R5; they share the verified T8 shell (`ce62db0` / `95627ed`) and are covered by tester R5 harness 64/64, but visual capture remains open as a residual check, not a known defect.

**Residual scope note:** `Open P0/P1: 0` is the closing verdict for the UI-1 visual review (`b10faa7`); remaining items are deferred P2 product polish (P2-1/P2-2/P2-4 and the P2 notes above) and the three unphotographed T8 dialog states.
