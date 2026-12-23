# Fettle User Guide

Fettle helps you fix, combine, and lightly edit 3D-printable models on your desktop. This guide covers the whole app: every panel, dialog, gesture, shortcut, file format, and the headless CLI. The interface is built around one rule: **never claim success when problems remain** — repairs and exports tell you exactly what was found and what was fixed.

> **Preview status:** version 0.2.0 is the beta preview. v1.0 follows the human beta field trial; see [the v1.0.0 release notes draft](releases/v1.0.0.md) for what changes at release.

![Fettle workspace with a box and a cylinder on the print bed](images/hero.png)

## Getting started

1. **Install or build.** Download a package from the repository's Releases page when available (Linux tarball + AppImage + Flatpak; Windows MSI/zip; macOS unsigned DMG), or build from source with `make build` (binaries land in `target/release/`). Run `fettle-app` or `make run`.
2. **First launch.** The window opens at 1280×800 (minimum 960×600) with an empty scene:
   - Viewport centre shows a centred onboarding card: `Fettle` / `Start a model`, `Import a model or drop a file here`, primary `Import a model…`, an `Add primitive` chip row (`Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge`) and formats footer `STL · OBJ · PLY · 3MF · .fettle`. The card masks the grid and axes.
   - Objects panel (fixed 240 px): `No objects yet.` / `Imported models and primitives appear here.` · Properties (fixed 280 px): `Nothing selected` / `Select an object in the viewport or list to edit its properties.` / `M Move · R Rotate · S Scale · Ctrl+D Duplicate`.
   - Viewport: clickable orientation compass top-right, `Bed 200 × 200 mm · Grid 10 mm` legend + `50 mm` scale bar bottom-left, and a dismissible bottom-centre navigation hint line (`Dismiss navigation hint` X; returns on the next launch).
   - Status bar (30 px, three zones): `Ready.` · `Repair: none selected` · `idle | 0 tris | 0 objects`.
3. **Try the five-minute path:** Import a model → `Repair now` (read the report, `Close`) → `+ Add ▾` → `Add Cylinder` → select the imported object then Ctrl+click the cylinder → `Combine ▸ Subtract` → `File ▸ Export…`. See the [README quick start](../README.md#quick-start).

## Worked example: fix and edit a broken model

This is the fastest tour of the honest repair loop using only the GUI.

1. **Import** — click `Import`, choose `bracket.stl`. The STL has no units, so the `Import STL — units` dialog appears; leave `Units` on `mm` and click `Import`.
2. **Read the banner** — because the mesh has an open hole, the inline banner says `Not watertight — repair it now?` Click `Repair now`.
3. **Read the report** — the `Repair report — "bracket"` dialog lists each `Found …` and `Fixed: …` line, the `Before:`/`After:` triangle and volume summary, and a single `Result:` line. If a problem remains you will see `Could not fix: …` and a `Try: …` suggestion; never assume success from the word "repaired" alone. Click `Close`.
4. **Check the summary** — the centre of the status bar now shows `Repair: "bracket" — watertight`. If it says `— 1 issue remaining (self-intersection)` the mesh is watertight but still not cleanly printable.
5. **Add a feature** — open `+ Add ▾` in the toolbar (or the `Add` menu) and choose `Add Cylinder`. In Properties use the grouped `Position` row (fields `Position X (mm)` / `Position Y (mm)`, each with a coloured X/Y/Z axis chip) to move the cylinder where you want the hole, and adjust the `Scale` or `Rotation` rows if needed. Properties sections are collapsible (`Object`, `Transform`, `Snapping`, `Colour`) and scroll at 960×600.
6. **Subtract** — click the row `bracket`, Ctrl+click `Cylinder 1` (the status hint reads `Subtract: "bracket" − "Cylinder 1"`), then choose `Combine ▸ Subtract`.
7. **Export** — `File ▸ Export…`, pick `STL`, `mm`, and `Export`. If the result is not watertight, Fettle stops with `Warning: the model is not watertight — slicers may fail or produce bad prints.` and offers `Repair first`, `Export anyway`, or `Cancel`.

## The workspace

| Area | What lives there |
|---|---|
| **Menu bar** | `File` `Edit` `Add` `Combine` `Modify` `Help`; every menu row shows its right-aligned shortcut hint, separators group related actions, and disabled rows dim with a reason tooltip. `Help` contains `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`, separator, `About Fettle`. |
| **Toolbar** | Grouped single-row controls (no wrap at 960 px): `Import` · `Repair` · `Export` · icon-only `Undo`/`Redo` (tooltips + shortcuts) · `Fit view` · segmented `Flat \| Smooth` · persistent segmented `Move \| Rotate \| Scale` (tooltips `Move — M`, `Rotate — R`, `Scale — S`) · `+ Add ▾` palette (`Add Box` … `Add Wedge` with shape icons and default sizes). |
| **Objects panel** (left) | Fixed 240 px. Every object and group: visibility checkbox `Show {name}`, selectable row (click; Ctrl/Shift+click adds/removes; double-click renames), group expander `Expand Group 1` / `Collapse Group 1`, and an amber `primary` pill on the first-selected object. The selected row gets a full-row teal tint, a 3 px accent bar and a bold name. Row tooltip: `Click to select. Ctrl+click to add/remove. The first selected object is the primary (Subtract cuts from it).` |
| **Properties panel** (right) | Fixed 280 px, scrollable, with collapsible sections (`Object`, `Transform`, `Snapping`, `Colour`) and the empty state `Nothing selected` / `Select an object in the viewport or list to edit its properties.` / `M Move · R Rotate · S Scale · Ctrl+D Duplicate`. `Object`: `Name`, `Bounding box`, `Volume`, `Triangles`. `Transform`: `Position` (`mm`), `Rotation` (`°`), `Scale` rows with coloured X/Y/Z axis chips, 72 px `DragValue` fields (drag to scrub or type; Enter/blur commits, Esc reverts), `Lock proportions` beside Scale. `Snapping` (collapsed by default): `Snap mode`, `Snap step (mm)`, `Snap to object`, `Snap now`. `Colour`: 28×28 swatch + `Hex colour`. |
| **Viewport** (centre) | Flat/smooth shaded meshes; calmer grid with teal 200 × 200 mm bed outline; top-right 96×96 orientation compass (labelled X/Y/Z triad, six clickable view faces); bottom-left `Bed 200 × 200 mm · Grid 10 mm` legend + `50 mm` scale bar; bottom-centre dismissible navigation hint; selection chip top-left (`box — selected · primary · 30 × 30 × 30 mm` or `2 selected · primary: box · 30 × 30 × 30 mm`); drop overlay `Drop to import` while dragging files. Selection keeps the object's base colour/shading with a teal silhouette rim. |
| **Status bar** (bottom) | 30 px, three anchored zones. Left: last command result with display names (ellipsis + full-text tooltip; errors get a red pill). Centre: shield icon + `Repair summary` (`Repair: none selected`, `Repair: "{name}" — watertight`, etc.). Right (right-aligned): `Diagnostics` — idle `idle | {tris:,} tris | {n} objects`; while rendering `{fps} fps · {ms:.1} ms | {tris:,} tris | {n} objects`; hover shows `Renderer: {adapter} ({backend})`. |

**Diagnostics explained.** `idle` means no frame was rendered in the last 500 ms. The active readout is `fps = 1 / mean(last ≤30 frame intervals with dt ≤ 250 ms)` and `ms` is that mean interval. Fettle only repaints when something changes (or while you drag), so idle is normal and the active number reflects real rendering pace, capped by your display's refresh rate (vsync). Use `--fps-probe` or `make fps-probe` for a controlled measurement (see [Headless CLI](#headless-cli)).

**Status feedback.** Every scene change is an engine command whose result line mirrors the CLI, e.g. `Boolean: Subtract (2 operands) — "Box 1" − "Cylinder 1" → "Box 1" (1 object, 144 tris).` The centre shows `Repair: none selected`, `Repair: "{name}" — watertight`, `Repair: "{name}" — {r} issue(s) remaining ({category})`, or `Repair: {k} of {n} selected objects watertight`. Long operations (booleans above 20,000 selected triangles; mesh operations above 50,000 triangles) run in the background and show a viewport progress card at the top-centre: spinner, live status text (`Subtracting… {elapsed:.1} s`, `Merging…`, `Intersecting…`, `Simplifying… {pct}% · {elapsed:.1} s`, etc.), a thin progress bar when a percentage is known, and a 32 px `Cancel operation` button when the operation supports cancellation — otherwise the card honestly shows `Cancel unavailable` (tooltip `This operation cannot be cancelled.`). Cancelling reports `Cancelled. Scene unchanged.` and leaves the scene untouched. Errors and warnings appear in a dismissible banner at the top of the viewport (below the orientation compass, with a `×` Dismiss button) and as a red error pill in the left status zone.

**Long operations & progress.** Large imports (>8 MB, background worker), repairs, deep repairs and slow mesh edits show a viewport progress card at top-centre (spinner, live text, progress bar when determinate, and Cancel where supported) instead of hiding progress in the status line. Large STL imports show `Importing… {pct}%` (for example `Importing… 42%`) or `Importing… {elapsed:.1} s`; repairs show `Repairing… {elapsed:.1} s`; deep repair shows `Deep repairing… {round}/{max} rounds · {elapsed:.1} s` (for example `Deep repairing… 1/5 rounds · 12.4 s`); Simplify shows `Simplifying… {pct}% · {elapsed:.1} s`; other operations show `Hollowing…`, `Cutting…`, `Embossing…`, `Creating lithophane…` or `Settling…` with elapsed time. Small imports (≤8 MB) and mesh operations at or below 50,000 triangles may finish synchronously before any card appears. When the operation finishes, its result line replaces the previous left-hand status message.

## Dialogs

All modal dialogs (`Import STL — units`, `Repair report — "{name}"`, `Export`, `Cut`, `Hollow`, `Simplify`, `Emboss`, `Image to Lithophane`, `Preferences`, `About Fettle`, `Save changes?`, `Keyboard shortcuts`) share one shell: a panel card with a 17 px title, header separator, two-column label/control form grid where applicable, a scrollable body capped at `min(520 px, 70% of window height)`, and a footer separated by a divider with right-aligned 32 px buttons — **secondary actions on the left (`Cancel`/`Close`) and the primary accent action on the right** (`Import`/`Export`/`Simplify`/`Save`). `Save changes?` uses `Cancel` (secondary), `Discard` (danger) and `Save` (primary) in that left-to-right order. Short dialogs shrink-wrap their content (no dead space under the footer).

The first control is focused on open and Tab moves a visible 2 px accent focus ring; Enter activates the primary action from a single-line field when the input is valid, and Esc closes or cancels the dialog (the same as its secondary button; cancelled operations leave the scene unchanged with `Cancelled. Scene unchanged.` where applicable). Field errors render directly under the offending field with a 1.5 px red border and message (`Scale factors must be positive numbers.`, `Position X (mm) must be a number.`, `Ratio must be a number between 1 and 99.`, `Target triangles must be a whole number of at least 2.`), keep the dialog open, return focus to the field, and are mirrored in the status-bar error pill; operation-level errors also appear in a dismissible banner at the top of the viewport.

## Import & repair

- **Drag and drop:** drop files from your file manager onto the Fettle window to load them. While files hover over the window an overlay says `Drop to import` (one file) or `Drop {n} files to import` (several); it disappears when you leave or drop. Supported files are `.stl`, `.obj`, `.ply`, `.3mf` and `.fettle` (case-insensitive). Dropped **model files are added to the existing scene** — existing objects stay — and import directly at **millimetres with no units dialog** (STL drops do not show `Import STL — units`; use `File ▸ Import…` when you need cm/in or `Repair after import`). Each dropped model reports the usual `Imported "{name}" — {n} tris ({ext}).` line (large files >8 MB run in the background with the busy/progress text and non-watertight files get the normal repair offer). Dropped **`.fettle` projects open the project** instead of adding to the scene; if the current scene has unsaved changes the usual `Save changes?` dialog (`Save` / `Discard` / `Cancel`) runs first. A drop with both a project and models opens the project and skips the models with the note `Project opened — {n} dropped model files skipped.` Unsupported files are skipped with the error `Unsupported file: {name} (supported: .stl, .obj, .ply, .3mf, .fettle).` Drops are limited to **32 files at a time** — extra files are ignored and the status notes `{n} more files ignored (32-file drop limit).` Drops are ignored while any dialog is open.
  *Wayland note:* Drag-and-drop works on X11, Windows, and macOS. On a **native Wayland** session Fettle's windowing toolkit cannot receive file drops yet, so dragging from your file manager will not register. Run Fettle under XWayland instead:

  ```sh
  env -u WAYLAND_DISPLAY fettle-app
  ```

  or use `File ▸ Import…` / `File ▸ Open…`. Native Wayland drops are expected in a future toolkit upgrade.
- **Import:** `File ▸ Import…`, toolbar `Import`, Ctrl+I, or drag files onto the window. The picker accepts `3D models (STL, OBJ, PLY, 3MF)` and can select several files. STL carries no units, so Fettle shows **`Import STL — units`**: hint `STL files carry no units; millimetres is the default. Change Units if the model imports at the wrong scale.`, `Units` choice `mm` (default) / `cm` / `in`, checkbox `Repair after import` (default off), footer buttons `Cancel` (left, secondary) / `Import` (right, primary accent). OBJ/PLY/3MF use their embedded units. With `Repair after import` on, non-watertight files open the repair report for the first file with issues; others summarise in the status bar. Cancel aborts the whole import.
- **After import:** watertight files simply appear with `Imported "{name}" — {n} tris ({fmt}).` Non-watertight files show the inline banner `Not watertight — repair it now?` with `Repair now` / `Skip` (several broken files: `2 imported models are not watertight — repair them now?` with `Repair all` / `Skip`). `Skip` dismisses only the banner and leaves status `Imported "{name}" — {n} tris ({fmt}). Not watertight (run repair).` You can repair later from `Modify ▸ Repair` or the toolbar `Repair`.
- **Reading the Repair report:** the dialog `Repair report — "{name}"` (multi-object: `Repair report — {n} objects`) lists `Before: {n} tris, not watertight, volume {v} mm³` and `After: {n} tris, watertight, volume {v} mm³`, then each issue as `Found …` followed by `Fixed: …`, `Could not fix: …` (with a `Try: …` suggestion), `Left unchanged: …`, or `Flagged: …`. Thin-wall findings are warnings: `Found … (warning)`. Exactly one `Result:` line ends the report:
  - Clean: `Result: Already clean — 0 issues found. Checked {n} triangles; the model was not changed.`
  - Advisory only: `Result: Checked — {n} warning(s), 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest {x} mm < {t} mm.`
  - Partial: `Result: Partially repaired — {f} found, {x} fixed, {r} remaining ({category}). Mesh is watertight but not cleanly printable.`
  - Failure: `Result: Could not repair — {f} found, {x} fixed, {r} remaining. Mesh is NOT watertight.`
  `Close` returns to the viewport; the status bar repeats the result line and the repair summary updates. **No issue is silently declared fixed**: any remaining issue keeps the honest `Partially repaired` / `Could not repair` wording, and a model can be watertight yet still not cleanly printable (for example residual self-intersections).
- **Deep repair:** when blocking issues remain after the normal pass, the report dialog also shows **`Try deep repair (slower)`** next to `Close`. Clicking it iterates diagnose → fix → re-diagnose (defaults: up to 5 rounds / 600 seconds) while the viewport progress card at top-centre shows `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`. When it finishes the dialog **re-renders in place with the new report** (it stays open) and the status bar repeats the new `Result:` line. If the mesh is now clean you get `Result: Repaired — … Mesh is watertight.`; if blocking issues remain the honest `Could not fix:` / `Partially repaired` / `Could not repair` wording stays (never `Already clean`) and the button remains available for another pass. Clean, advisory-only and already-repaired reports do not show the button.
- **Repair scope:** repair fixes open holes, flipped normals, bowtie/non-manifold vertices, non-manifold edges, duplicate/overlapping shells, degenerate triangles, and rescales wrong-unit geometry; the built-in wall-thickness check defaults to 0.8 mm and is advisory (change the CLI threshold with `--thickness`).
- **Bad input copy:** unsupported formats read `Cannot read {path}: unsupported format '{ext}'. Fettle reads STL, OBJ, PLY, and 3MF.` Corrupt or truncated STL: `Cannot read {path}: the file is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.` Missing file: `Cannot read {path}: no such file. Check the path and try again.`

## Building

- **Primitives:** open the toolbar `+ Add ▾` palette (cards `Add Box` … `Add Wedge` with shape icons and default-size sublabels) or `Add ▸ Box/Cylinder/Sphere/Cone/Torus/Wedge`. Defaults: Box 20 × 20 × 20 mm, Cylinder radius 5 mm height 10 mm, Sphere radius 5 mm, Cone radius 5 mm height 10 mm, Torus major radius 10 mm minor radius 3 mm, Wedge 20 × 20 × 10 mm. Each is added at the origin, selected, and announced as e.g. `Added Box "Box 1" — 20 × 20 × 20 mm.`
- **Selecting:** click an object or its row. `Shift`/`Ctrl`+click adds or removes. Selection is ordered: **the first selected object is the primary**, marked with an amber `primary` pill in Objects; the primary also gets a small amber dot at the top-right of its selection rim. Selected objects keep their assigned base colour and shading and draw an accent teal silhouette rim; the Objects row shows a teal tint, 3 px accent bar and bold name, and the viewport shows a top-left selection chip — single: `{name} — selected · primary · {bbox}` (for example `box — selected · primary · 30 × 30 × 30 mm`), multiple: `{n} selected · primary: {name} · {bbox}` (for example `2 selected · primary: box · 30 × 30 × 30 mm`). Clicking empty space, or pressing Esc with no dialog, clears the selection (`Selection cleared.`); Ctrl+A selects everything visible in scene order.
- **Combining (two or more solids selected):**
  - `Combine ▸ Merge` — union; result keeps the primary's name.
  - `Combine ▸ Subtract` — cuts all other selected objects out of the **primary** (`"{primary}" − others`); enabled only with 2+ solids selected. Status hint before you click: `Subtract: "Box 1" − "Cylinder 1"` (three or more: `Subtract: "Box 1" − ("Cylinder 1" + "Box 2")`).
  - `Combine ▸ Intersect` — keeps only the overlapping volume. If nothing overlaps, both operands are removed and status says `Boolean: Intersect (2 operands) — "Box 1" & "Box 2" → empty — nothing remains.`
  - Combining dirty meshes: repair first — an invalid boolean reports `Boolean: the boolean could not produce a valid solid. No output written.` and changes nothing. If the normal repair pass leaves blocking issues, `combine` automatically runs a deep repair pass (the CLI notes `Deep repair was used for {input name}.`). If an exact boolean still fails after deep repair and the voxel fallback ships, the report notes `Exact boolean failed — used voxel fallback (grid 0.1 mm; some detail loss).`; otherwise the operation fails honestly with no output. Booleans over 20,000 selected triangles run asynchronously with progress and `Cancel operation`.
- **Groups:** groups loaded from `.fettle` projects or created by `fettle run` scripts appear nested in Objects with expand/collapse. Phase 3 has no dedicated group/ungroup menu in the GUI; use a `fettle run` script (`group` / `ungroup`) when you need to build or flatten groups and reopen/save the scene.
- **Duplicate / Delete / Rename / Visibility:** Ctrl+D duplicates the selection (`Duplicated "Box 1" → "Box 1 copy".`); Delete/Backspace deletes (`Deleted "Box 1 copy".`); double-click a row name to rename inline (Enter commits, Esc cancels; duplicates show `Name "{new}" is already used.`); uncheck `Show {name}` to hide (`Hidden "Box 1".`) or show (`Shown "Box 1".`). Hidden objects are skipped by picking and by `Fit view`.
- **Transforms & snapping:** choose a gizmo mode with the toolbar `Move`/`Rotate`/`Scale` buttons or plain keys **M** (Move), **R** (Rotate), **S** (Scale) — the status line confirms `Move mode.` / `Rotate mode.` / `Scale mode.` and the tooltips read `Move — M`, `Rotate — R`, `Scale — S`. These single keys are inert while a text field is focused or a dialog is open; Ctrl+S save and other modified shortcuts are unaffected. Drag the gizmo handles on the selected object, or use the grouped Properties fields — `Position` row (`Position X (mm)` / `Position Y (mm)` / `Position Z (mm)`), `Rotation` row (`Rotation X (deg)` / `Rotation Y (deg)` / `Rotation Z (deg)`) and `Scale` row (`Scale X` / `Scale Y` / `Scale Z`), each with a coloured X/Y/Z axis chip, 72 px right-aligned tabular value, `DragValue` scrubbing or typing, Enter/blur to commit and Esc to revert. **Live preview:** while you drag a gizmo handle the actual model transforms on screen every frame; releasing commits the whole gesture as one undo step and prints the existing net result line (for example `Moved "Box 1" by (9, 0, 0) mm — origin (9, 0, 0) mm.`). One Ctrl+Z restores the pose from before the drag. Pressing **Esc** mid-drag cancels the gesture immediately: the model snaps back to its pre-drag pose, selection and undo history are unchanged, and the status line reads `Drag cancelled.`
- **Proportional scale (`Lock proportions`):** Properties has a single checkbox **`Lock proportions`** beside the scale fields (default unchecked, session-only — it resets to off on restart; it replaces the earlier per-axis `Lock X`/`Lock Y`/`Lock Z` locks). Its hover tooltip reads `When on, editing any scale axis scales all three proportionally (ratios preserved) and the scale gizmo shows only the centre handle.`
  - **On (linked):** typing into any one `Scale X`/`Scale Y`/`Scale Z` field multiplies **all three** scales by the same factor (`new value / current value` of the edited axis), preserving the object's current ratios — it does not set all three axes equal. Example: an object at `(2.0, 1.0, 1.0)` scaled from X `2.0` to `4.0` becomes `(4.0, 2.0, 2.0)` (factor 2.00); all three fields update to the new values and the status reads `Scaled "Box 1" (uniform) — factor 2.00.` While linked, the scale gizmo shows **only the centre uniform handle** (per-axis X/Y/Z handles are hidden) and dragging it scales all three proportionally with the same status wording; clicking where a hidden per-axis handle used to be shows the hint `Lock proportions is on — use the centre handle.`
  - **Off (default):** scale axes are independent as before — each field/handle edits its own axis, the centre uniform handle still scales all three uniformly, and subset status names the axes that changed, e.g. `Scaled "Box 1" (y,z) — factor 1.20.` Unchecking `Lock proportions` immediately restores the per-axis gizmo handles. Move and Rotate modes are unaffected.
  - **Validation:** a scale value that is zero, negative, NaN or infinite is rejected with nothing changed: the offending field gets a 1.5 px red border, the inline message `Scale factors must be positive numbers.` appears directly under the Scale row, and the error banner + red status pill repeat it. Non-numeric transforms likewise show `{Field} must be a number.` under the row and keep focus on the invalid field. Inline errors persist until the value is valid, the field loses focus or the selection changes.
- **Snapping:** open the collapsed `Snapping` section in Properties (chevron/header) to reveal `Snap mode` (`Grid`, `Vertex`, `Centre`), `Snap step (mm)` (default 1.0), `Snap to object`, and `Snap now`. Multi-selection edits apply to the primary object. Invalid values keep the field safe with a red border and inline `… must be a number.` message.

## Editing

- **Move/rotate/scale gizmo:** select one object; choose `Move`, `Rotate`, or `Scale` (toolbar, or plain `M` / `R` / `S`) and drag an axis handle. The model updates live every frame while dragging and commits one undo step on release; Esc cancels a live drag and restores the pose with status `Drag cancelled.` (see Building → Transforms). With `Lock proportions` on, Scale mode shows only the centre uniform handle and scales all three axes proportionally. *(Gizmo rotation uses 15° screen-space steps; numeric fields remain available for exact values.)*
- **Cut…** (`Modify ▸ Cut…`) — slice one selected object with a plane. `Plane` `X`/`Y`/`Z`/`Custom`; for custom planes set `Normal X/Y/Z` and `Point X/Y/Z (mm)`; for axis planes set `Position (mm)` (default = selection centre) or drag `Position slider`. `Keep` `Top` (default) / `Bottom` / `Both`; hint: `Top is the side the plane normal points to (+Z for Z cuts).` Success: `Cut: keep top at z = 10 mm — "Box 1" → "Box 1 top" (12 tris, 4,000.0 mm³).` A plane that misses the interior reports `Cut: the plane does not cross the mesh interior.` **Complex models:** Cut reuses the booleans' cleanup and validation, so cuts on organic meshes stay watertight (the 1.68M-tri owlbear cuts cleanly to 867,834 tris in about 13 s). **Large models (>50,000 tris):** Cut runs in the background with the busy readout `Cutting… {elapsed:.1} s` and `Cancel unavailable`; the app stays responsive and the result appears when done.
- **Hollow…** — hollows one selected solid inward. `Wall thickness (mm)` default `2.0`; hint: `Hollowing works inward from the surface. A wall that leaves no cavity is rejected.` Result: `Hollowed "{name}" — {t} mm wall (method: offset).` (or `sdf_fallback` for tricky shapes). Too thick for the part: `Wall thickness {t} mm leaves no cavity in "{name}". Use a thinner wall.` **Complex models:** Hollow builds a direct two-shell solid (outer surface + reversed inner cavity) for large or inherited-flag meshes, and falls back to convex-ball erosion for thin-relief models — the owlbear now hollows to a watertight 3.36M-tri, two-shell part (~73% cavity) and `large_creature` to 9,210 tris. It still fails honestly where the geometry genuinely cannot hold the requested wall (for example 0.5 mm walls at 1 mm thickness on thin-wall/high-genus parts), reporting `the wall thickness may be too thick for this part, or the mesh could not be offset.` or the no-cavity message rather than returning a broken mesh. **Large models (>50,000 tris):** Hollow runs in the background with `Hollowing… {elapsed:.1} s` and `Cancel unavailable`; the app stays responsive and the result appears when done.
- **Simplify…** — reduce triangle count with a two-tab segmented control: **`Keep ratio`** (default) and **`Set target`**; only the active tab's controls are shown. The toolbar row shows `Current: {n} triangles`. `Keep ratio` has one `Ratio (%)` horizontal slider (1–99) bound to a numeric field with `%` suffix (default `50`). `Set target` has one `Target triangles` numeric field (default half the current count), a helper line `≈ {pct}% of current` and a preview line `{current} → {target} triangles`. Hint: `Simplification must stay watertight with volume change at or below 1%.` Invalid input keeps the dialog open with a 1.5 px red border and the inline message directly under the field — `Ratio must be a number between 1 and 99.` for `Keep ratio`, `Target triangles must be a whole number of at least 2.` for `Set target` — and focus returns to the field. Success: `Simplified "{name}" — {b} → {a} tris (−{pct}%), volume change {v}%.` If simplification would break watertightness or exceed the 1% volume-change limit it is rejected: `Could not simplify: volume change {v}% exceeds the 1% limit.` / `Could not simplify: mesh is not watertight — run repair first.` / `Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.` **Large models (>50,000 tris):** Simplify uses the new decimation pipeline (chunked meshopt decimation followed by pinch repair and the existing watertight/volume guards), works on owlbear-class meshes, and runs in the background — the dialog closes at dispatch and a **viewport progress card at top-centre** shows **percentage progress first with elapsed time secondary**, `Simplifying… 42% · 3.1 s` (monotonic, 100% only at success), a thin progress bar, and a 32 px **`Cancel operation`** button (`Cancelled. Scene unchanged.`). Small models (≤50,000 tris) still simplify synchronously with the legacy path. **Thin features:** walls thinner than the decimation's error scale (around 0.5 mm walls at 1 mm spacing) may be refused honestly with the existing volume-changed message rather than returning a broken mesh — the original mesh stays unchanged; run repair first or simplify less aggressively. When the volume guard trips, Simplify retries with a tighter meshopt error scale (0.01 → 0.005 → 0.0025 → 0.00125), and it always reports the **actual achieved reduction** — e.g. a thin high-genus plate simplifies to 130,572 → 128,112 tris (−1.9%), volume 0.0%, rather than claiming the requested 50%. In the CLI, `--simplify-algorithm auto|tolerance|meshopt` chooses the decimator (see `fettle repair` below).
- **Emboss…** — add text as raised or engraved geometry on one selected solid. Fields: `Text`; `Font file` (default `/usr/share/fonts/TTF/DejaVuSans.ttf`, with `Browse…`; use `--font-dir` in CLI or pick any TrueType/OpenType font); `Size (mm)` (font em size in mm — glyphs scale proportionally; default 10); `Depth (mm)` (default 1); `Mode` `Raised` (default) / `Engraved`; `Face` `Top` (default) / `Bottom` / `Left` / `Right` / `Front` / `Back` (world-axis: `Top = +Z, Bottom = −Z, Left = −X, Right = +X, Front = +Y, Back = −Y`). Result: `Embossed "Fettle" on "Box 1" — raised 1 mm, 6 glyphs.` Errors are plain: `Enter some text to emboss.`, `Cannot read font "{path}": not a valid TrueType/OpenType font.`, `No planar {Face} face was found on "{name}" — rotate the part or choose another face.` **Complex models / face placement:** a named face such as `Top` now centres the text on the actual planar face patch (not the bounding-box centre), so on organic shapes the glyph sits on the surface instead of floating off it; an inherited self-intersection flag already present on a repaired target no longer blocks the union, while clean targets still reject new self-intersections (the owlbear emboss completes watertight at 1,680,728 tris). **Large models (>50,000 tris):** Emboss runs in the background with `Embossing… {elapsed:.1} s` and `Cancel unavailable`; the app stays responsive and the result appears when done.
- **Settle** (`Modify ▸ Settle ▸ Auto | Top | Bottom | Left | Right | Front | Back`) — drops the object onto a planar face at z = 0. `Auto` picks the largest planar face. Status: `Settled "{name}" on face {i} — height {h} mm, grounded at z = 0.` If an object has no face facing that direction: `No planar left face was found to settle on "{name}".` **Large models (>50,000 tris):** Settle runs in the background with `Settling… {elapsed:.1} s` and `Cancel unavailable`; the app stays responsive.
- **Image to Lithophane…** — turn a PNG into a backlit lithophane. Fields: `Image file` + `Browse…`, `Width (mm)` 50, `Height (mm)` 50, `Min thickness (mm)` 0.8, `Max thickness (mm)` 3.0, `Resolution (mm)` 0.5, `Invert`; hint: `Lighter pixels print thinner; the model sits on the print bed.` Result: `Lithophane "Lithophane 1" from quad.png — 50 × 50 mm, thickness 0.8–3.0 mm, 100 × 100 grid.` **Large output grids (>50,000 estimated tris):** generation runs in the background with `Creating lithophane… {elapsed:.1} s` and `Cancel unavailable`; the app stays responsive.
- **Colour:** the `Colour` section in Properties has a 28×28 swatch (`Colour swatch`, tooltip `Choose a colour`; opening it shows six preset swatches) and a `Hex colour` field; click a preset or type a hex value and press Enter (`#C0392B`). Status: `Set colour "Box 1" → #C0392B.` Invalid hex reverts with a red border and inline `Colour must be a hex value like #C0392B.` message under the field (plus the status error pill).
- **Undo/redo:** every scene mutation is undoable — Ctrl+Z / Ctrl+Y or Ctrl+Shift+Z (toolbars and Edit menu too). On an empty stack: `Nothing to undo.` / `Nothing to redo.`

## Navigation

**LMB never moves the camera.** Click selects; dragging a gizmo handle moves/rotates/scales; dragging anywhere else draws a rubber-band box select: left→right selects fully **enclosed** objects, right→left selects **crossing** objects; Shift/Ctrl adds to the selection.

All presets share: `Shift+MMB click` (no drag) sets the orbit pivot to the point under the cursor (surface hit, else the ground plane); `F6`, double-click MMB, `F`, and toolbar `Fit view` fit all visible objects (even with a selection); wheel zooms to cursor in every preset; orbit is a constrained turntable about world Z (horizon stays level, pitch clamped ±89°).

| Preset | Orbit | Pan | Drag zoom | Wheel | Fit |
|---|---|---|---|---|---|
| **Fusion 360** *(default)* | RMB drag | Shift + RMB drag (or Shift + MMB drag) | MMB drag | zoom to cursor | F6 / double-click MMB / F / toolbar |
| **Blender** | MMB drag | Shift + MMB drag | Ctrl + MMB drag | zoom to cursor | F6 / double-click MMB / F / toolbar |
| **SolidWorks** | MMB drag | Ctrl + MMB drag | Shift + MMB drag | zoom to cursor | F6 / double-click MMB / F / toolbar |

The viewport shows a dismissible navigation hint line at the **bottom-centre** (hidden while a modal dialog is open), reflecting the active preset; its trailing X button (`Dismiss navigation hint`, tooltip `Hide navigation hint`) hides it for the current session only — it returns on the next launch:

- Fusion 360: `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`
- Blender: `Navigate: MMB orbit · Shift+MMB pan · Ctrl+MMB zoom · wheel zoom · F6 fit.`
- SolidWorks: `Navigate: MMB orbit · Ctrl+MMB pan · Shift+MMB zoom · wheel zoom · F6 fit.`

Orientation and scale cues: the **top-right 96×96 orientation compass** draws a labelled X/Y/Z triad; click a face target (hover tooltip `View orientation — click a face to snap the camera`; accessible names `View from right (+X)` / `View from left (−X)` / `View from front (+Y)` / `View from back (−Y)` / `View from top (+Z)` / `View from bottom (−Z)`) to snap the camera. The **bottom-left** legend reads `Bed 200 × 200 mm · Grid 10 mm` above a **50 mm scale bar** (length clamped 32–160 px). Default framing fits the visible objects' combined bounding box to ~70 % of the smaller viewport dimension with a 0.32 rad default pitch; `Fit view` / `F6` / `F` / double-click MMB use the same 70 % rule while preserving yaw/pitch. The print bed is drawn with a teal outline and fill over a calmer `#9FB3C8` grid.

Details: RMB drag orbits around the pivot (`camera.target`)—horizontal drag = yaw, vertical drag = pitch; RMB click alone does nothing. MMB drag zooms in/out vertically and stays anchored under the cursor; horizontal-only MMB drag does nothing. Wheel zoom is exponential and cursor-anchored. Shift+RMB/Shift+MMB pan keeps the world point under your cursor. Orbit direction follows the common "drag the model" convention; all three presets are also described in the `Preferences` dialog. Vendor extras (Blender `Home`/`NumpadPeriod`/`Alt+MMB`, SolidWorks Spacebar/Zoom to Area, Autodesk stock mapping) are future work, not shipped.

## Large models

Big meshes (hundreds of thousands to millions of triangles) work, but expect the heavy steps to take time and show progress instead of freezing the UI:

- **Large imports (>8 MB), repairs and deep repairs** run in the background and show spinner + phase text in the top-centre viewport progress card (`Importing… 42%` for large STL imports, `Repairing… 4.2 s` for repairs, `Deep repairing… 1/5 rounds · 12.4 s` for deep repair). The viewport keeps repainting; the result line appears in the left status zone when the step finishes.
- **Booleans over 20,000 selected triangles** run asynchronously with `Subtracting… {elapsed:.1} s` / `Merging…` / `Intersecting…` progress and a `Cancel operation` button; cancelling leaves the scene unchanged.
- **Deep repair** is time-boxed by default to 5 rounds / 600 seconds (`--max-rounds` / `--max-time` on the CLI) and always reports honestly if it cannot finish the job. If a huge model still fails, try `Modify ▸ Simplify…` on a copy or run the repair from the CLI with `--deep --json` to see the full report.
- **Performance expectations:** the window is normally vsync-capped to your display's refresh rate, so Diagnostics showing ~60 fps on a 60 Hz monitor is healthy. Use `fettle-app --fps-probe 600 --stats out.json` (or `make fps-probe`) for p50/p95 frame intervals; integrated-graphics figures are not yet validated (see [release notes](releases/v1.0.0.md)).

**Long operations never freeze the window.** Mesh-editing dialogs — Simplify, Hollow, Cut, Emboss, Image to Lithophane and Settle — stay synchronous (instant) for small meshes of up to 50,000 triangles, and switch to a background worker above 50,000 triangles (for Image to Lithophane, based on the estimated output grid size). On the background path the dialog closes when you confirm, a top-centre viewport progress card shows the spinner and live progress, and the viewport keeps repainting so you can keep interacting with the app. **Simplify** reports real percentage progress first with elapsed time secondary (`Simplifying… 42% · 3.1 s`, reaching 100% only at success) and has a working `Cancel operation` button (`Cancelled. Scene unchanged.`). No fake percentages are shown anywhere: the other kernel operations (Hollow, Cut, Emboss, Image to Lithophane, Settle) do not report progress yet and cannot be interrupted mid-run — their busy bar honestly shows `Cancel unavailable` (hover: `This operation cannot be cancelled.`) instead of a broken Cancel button (`Hollowing… 4.2 s`, `Cutting… 4.2 s`, `Embossing… 4.2 s`, `Creating lithophane… 4.2 s`, `Settling… 4.2 s`). Existing boolean operations (`Subtracting…`, `Merging…`, `Intersecting…`) keep their working `Cancel operation` button (`Cancelled. Scene unchanged.`).

## Files

- **`.fettle` projects:** `File ▸ Save` (Ctrl+S) / `Save As…` (Ctrl+Shift+S) write the whole scene (objects, groups, transforms, colours, meshes) in a deterministic container. `File ▸ Open…` (Ctrl+O) reopens it; `--open file.fettle` opens at launch. Opening appends to the current scene (use `File ▸ New` first for a clean scene). Unsaved changes prompt `Save changes?` with `Save` / `Discard` / `Cancel` on New/Open/Quit.
- **Export:** `File ▸ Export…` (Ctrl+E). Choose `File name` (default `model.stl`), `Format` `STL` / `OBJ` / `3MF` (from extension), `Units` `mm`/`cm`/`in`, and `Scope` `Selection` or `All visible`. Fettle checks the export mesh live: if it is not watertight you get the banner `Warning: the model is not watertight — slicers may fail or produce bad prints.` with `Repair first`, `Export anyway`, or `Cancel`. Successful export reports `Exported "{name}" → {path} ({n} tris).` (multi-object exports list colour count when relevant). An empty scene shows `Nothing to export — the scene is empty.`
- **Recent files:** `File ▸ Open Recent` lists up to eight recent projects (saved in `~/.config/fettle/recent.json`); `Clear Recent` empties the list.
- **Drag and drop:** drop STL/OBJ/PLY/3MF files onto the window to import them (overlay `Drop to import`).
- **Colours & formats:** `.fettle` preserves everything. Export/convert preserves colours for 3MF/PLY targets; STL/OBJ have no colour (a warning notes dropped colours). STL is unitless — choosing the right `Units` at import/export is up to you.

## Preferences

`Edit ▸ Preferences…` opens the `Preferences` dialog (520 px), organised into `Navigation` and `Camera` sections:

- **Navigation** — `Navigation preset` dropdown with `Fusion 360` (default), `Blender`, `SolidWorks` (focused on open), followed by the active preset's hint paragraph, e.g. Fusion 360: `Orbit: right-drag · Pan: Shift + right-drag or Shift + middle-drag · Zoom: wheel or middle-drag · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.` (Blender and SolidWorks show their own bindings).
- **Camera** — checkbox **`Invert vertical camera motion (pan & orbit)`** — checked by default (it replaces the earlier pan-only `Invert pan (up-down)` label; the saved setting is still `invert_pan`). This one toggle flips the vertical direction of **both pan and orbit** in every preset: **pan** (Shift+RMB drag or Shift+MMB drag) negates the vertical pan relative to Fettle 0.1.0 so the scene moves up-screen when you drag down, and **orbit** (plain RMB drag in Fusion 360, or your preset's orbit gesture) pitches the view the opposite way vertically from the previous grab direction. Unchecked restores the original grab direction for both pan and orbit. Horizontal pan, horizontal orbit (yaw) and **zoom are unaffected**. Footnote: `Applies immediately.`
- **Footer** — left secondary **`Reset to defaults`** resets `Navigation preset` to `Fusion 360` and `Invert vertical camera motion (pan & orbit)` to on, saves settings immediately, updates the controls live, sets status `Preferences reset to defaults.`, and keeps the dialog open; right primary accent **`Close`** (Esc also closes). There is no OK/Cancel — selecting a preset or toggling the checkbox takes effect at once and the dialog stays open.
- Choices are remembered between sessions in `~/.config/fettle/settings.json` (or `$XDG_CONFIG_HOME/fettle/settings.json`): `navigation_preset` (`fusion` / `blender` / `solidworks`) and `invert_pan` (`true` default / `false`). A missing or corrupt settings file silently falls back to `Fusion 360` and `invert_pan: true`.

The layout itself is described in the workspace section above. `Help ▸ About Fettle` shows the Fettle icon, `Fettle`, `Version 0.2.0 (commit {short})` (the short build commit), `Repair. Reshape. Print.`, the description `Open-source software for fixing, combining, and editing 3D-printable models.`, a clickable underlined `MIT License` link, `Copyright © 2026 Fettle contributors`, and a primary accent `Close` button. `Help ▸ Keyboard shortcuts` opens a 17-row in-app reference (`Shortcut` and `Action` columns, `Close` primary; Esc closes); `User guide`, `Troubleshooting` and `Report an issue` open the GitHub user guide/troubleshooting pages or issue chooser in your browser.

## Keyboard shortcuts

Every menu row shows its shortcut hint on the right, and the same table is available in-app via **`Help ▸ Keyboard shortcuts`** (a modal 520 px sheet with a `Close` primary button; Esc closes).

| Shortcut | Action |
|---|---|
| Ctrl+Z | Undo |
| Ctrl+Y / Ctrl+Shift+Z | Redo |
| Ctrl+N | New scene |
| Ctrl+O | Open `.fettle` project |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save As… |
| Ctrl+I | Import |
| Ctrl+E | Export |
| Ctrl+D | Duplicate selection |
| Delete / Backspace | Delete selection |
| Ctrl+A | Select all (scene order; primary = first) |
| M | Move gizmo mode (`Move mode.`; inactive while a text field is focused or a dialog is open) |
| R | Rotate gizmo mode (`Rotate mode.`) |
| S | Scale gizmo mode (`Scale mode.`) |
| F or F6, double-click MMB | Fit all visible objects |
| Esc | Close top dialog (same as Cancel); with no dialog, clear selection |
| Enter | Trigger the primary button in a dialog |

A shortcut for a disabled action shows the reason in the status bar instead of failing silently (for example `Subtract needs at least 2 selected objects.`).

## Headless CLI

Fettle ships two binaries: `fettle` (headless repair/modeling) and `fettle-app` (desktop app). Run `fettle --help` or `fettle <command> --help` for exact flags.

### `fettle repair`

```sh
fettle repair broken.stl -o fixed.stl --json report.json
fettle repair part.3mf -o out.3mf --thickness 1.2 --simplify 0.4
fettle repair hard.stl --deep --max-rounds 5 --max-time 600 -o fixed.stl --json report.json
fettle repair owlbear.stl --simplify 0.5 --simplify-algorithm meshopt -o owl_simplified.stl
```

Repairs one mesh (STL/OBJ/PLY/3MF) and prints a plain-language report (`Found` / `Fixed` / `Could not fix` / `Left unchanged` / `Flagged` / `Result`). Without `-o` it writes nothing. `--thickness <mm>` sets the thin-wall warning threshold (default 0.8). `--simplify <v>` accepts a fraction in (0,1) of triangles to keep or an integer target count; a result that breaks strict watertightness or exceeds the 1% volume-change limit is discarded (exit 1). **`--simplify-algorithm auto|tolerance|meshopt`** selects the decimator (requires `--simplify`): `auto` (default) uses the legacy tolerance path at ≤50,000 triangles and the new chunked meshopt + pinch-repair pipeline above 50,000; `tolerance` forces the legacy fallback; `meshopt` forces the new pipeline at any size. An invalid or missing value, or using the flag without `--simplify`, is a usage error (exit 2). **`--deep`** enables iterative deep repair (diagnose → fix → re-diagnose until watertight, no progress, or the budget runs out); `--max-rounds N` (default 5) and `--max-time S` (default 600 seconds) bound the pass. A deep repair that cannot converge still exits 1 with the honest remaining issues. `--json <path>` writes `fettle.repair-report/1` (with top-level `deep: {rounds, watertight, elapsed_s}` when `--deep` is used). Exit codes: 0 clean/repaired/checked, 1 remaining issues or simplify rejected, 2 usage/IO/parse error.

### `fettle combine`

```sh
fettle combine body.stl hole.stl --op subtract -o cut.stl
fettle combine a.stl b.stl --op merge -o merged.stl --json combine.json
fettle combine a.stl b.stl --op intersect -o common.stl
```

Repairs both inputs, then applies `merge`, `subtract` (`a − b`: the second input is cut out of the first), or `intersect`. `-o` is required. When the normal repair pass leaves blocking issues, `combine` automatically runs deep repair on that input and reports the note `Deep repair was used for {input name}.` (stdout note line and JSON `notes`). If the exact boolean still fails and the voxel fallback is available, the note reads `Exact boolean failed — used voxel fallback (grid 0.1 mm; some detail loss).`; otherwise the operation fails honestly with `Combine blocked` / `Combine failed`, no output file, exit 1.

### `fettle convert`

```sh
fettle convert model.stl -o model.3mf
```

Converts among STL, OBJ, PLY, 3MF without repairing. Colours are preserved for 3MF/PLY targets when present; STL/OBJ drop colours with a warning. `--json` writes `fettle.convert-report/1`.

### `fettle run` — scripts

```sh
fettle run script.json [-o <dir>] [--json <path>] [--font-dir <dir>]
```

A script is JSON: `{ "version": 1, "unit": "mm" | "cm" | "in", "commands": [ … ] }`. Every length is converted to mm. Relative inputs resolve against the script's folder first, then `-o`; relative outputs resolve under `-o` (default: script folder). `--font-dir` adds a folder for bare emboss font names. Exit codes: 0 all commands ran; 1 a command failed at runtime (transactional scene unchanged, stdout ends `Script stopped at command k of n — k-1 commands run, 1 error.`); 2 preflight/usage/IO error (nothing executes, one `error:` line on stderr). `--json` writes `fettle.run-report/1`.

Minimal example:

```json
{
  "version": 1,
  "unit": "mm",
  "commands": [
    { "cmd": "import", "path": "broken.stl" },
    { "cmd": "repair", "target": "broken" },
    { "cmd": "add", "kind": "cylinder", "radius": 5, "height": 20 },
    { "cmd": "select", "targets": ["broken", "Cylinder 1"] },
    { "cmd": "boolean", "op": "subtract" },
    { "cmd": "export", "targets": ["broken"], "path": "out.stl" }
  ]
}
```

Supported commands: `import`, `add` (box/cylinder/sphere/cone/torus/wedge), `repair`, `duplicate`, `delete`, `select`, `move`, `rotate`, `scale`, `snap` (grid/vertex/centre), `group`/`ungroup`, `boolean` (merge/subtract/intersect; primary = first), `cut`, `hollow`, `simplify`, `emboss`, `settle`, `lithophane` (alias `relief`), `set-color`, `undo`, `redo`, `save`, `open`, `export`. Object references are names, `#id`, or `last`. Full parameter schema and examples: [development reference](development.md#fettle-run-command-reference) and the phase 2 UX spec (see [Phase 2 report](phase2/PHASE2_REPORT.md)).

### `fettle-app` instrumentation & probes

```sh
fettle-app --open model.fettle                        # open a project at launch
fettle-app --smoke-frames 60 --screenshot shot.png    # render 60 frames, save 1280×800 PNG, exit 0
fettle-app --fps-probe 600 --stats target/fps.json    # real-window continuous-repaint probe
fettle-app --perf --tris 2000000 --frames 600 --json perf.json   # offscreen viewport benchmark
```

`--stats <path>` writes `fettle.framestats/1` JSON (adapter/backend/device/driver, present mode, latency, window size, scene counts, frame timing summary: mean fps, interval p50/p95/p99/max, UI/submit timings, over-budget %) and prints a `framestats:` line on stderr. Render knobs: `--present-mode auto|fifo|mailbox|immediate`, `--frame-latency 1|2`, `--gpu <substr>`, `--no-software`. `--fps-probe` drives continuous repaint and reports real windowed pacing (normally capped by your display refresh; e.g. ~60 fps on a 60 Hz output, ~200 fps on 200 Hz).

## JSON reports and automation

All three headless commands accept `--json <path>`:

- `fettle repair ... --json report.json` → `fettle.repair-report/1`. Top-level fields: `schema`, `file`, `command`, `combine`, `notes`, `input`, `result`, a top-level `issues` array (one entry per issue line), plus summary fields `issues_found`, `verdict`, `actions_taken`, `warnings`, `triangles_before`, `triangles_after`, `volume_before`, `volume_after`, `geometry_changed`, `kernel_valid`, `kernel_checked`, `kernel_status`, `pre`, `post`; with `--deep` it also has `deep: {rounds, watertight, elapsed_s}`. The `result` object holds `status`, `triangles`, `watertight`, `volume_mm3`, `issues_found`, `issues_fixed`, `issues_remaining`, `warnings`, and `simplify`. It is written even on failure paths (remaining issues, rejected simplify, blocked combine) so scripts can inspect why.
- `fettle combine ... --json combine.json` → `fettle.repair-report/1` including `combine` inputs/outcome; `notes` includes `Deep repair was used for {input name}.` when auto deep repair ran, and the voxel-fallback note if that fallback was used. A blocked or failed boolean writes the report and exits 1 without creating the output file.
- `fettle convert ... --json convert.json` → `fettle.convert-report/1` with input/output formats, triangle counts, colours preserved/dropped and notes.
- `fettle run script.json --json run.json` → `fettle.run-report/1`: per-command `{index, cmd, status, result, object_ids}`, errors/failed command, final scene objects with world `bbox_mm`, `undo_depth`, `redo_depth`, and `outputs` (relative display paths).

`fettle-app --stats <path.json>` writes `fettle.framestats/1`: a header describing the actual renderer (`adapter_name`, `backend`, `device_type`, `driver`, present mode, desired latency, window size/scale, scene triangle count, objects, version, timestamp) and a summary (`frames`, `elapsed_s`, `fps_mean`, interval `p50/p95/p99/max_ms`, `ui_ms` and `submit_ms` percentiles, `over_budget_pct`). Use it with `--fps-probe 600` for a controlled reading, or pass `--stats` during normal use to collect the same data on exit.

## Getting help & reporting issues

- Use the GitHub issue templates for bug reports and feature requests. The bug form asks whether Fettle crashed (yes/no), what the repair outcome was, and lets you attach a `.fettle` project or report JSON if you are comfortable sharing the model.
- Beta measurement is voluntary and privacy-respecting: there is no telemetry, and nothing is sent anywhere unless you submit an issue or attach a file. The trial gates, metric definitions, and timeline are in the [beta plan](phase4/BETA_PLAN.md).
- When reporting a problem, include the app version (`Help ▸ About Fettle` or `fettle --version`), your OS/GPU/driver, and the exact status-bar message or `framestats` output.
- For build, test, benchmark and architecture questions, see the [development reference](development.md).

## Troubleshooting & FAQ

- **“STL has no units — my model imported tiny or huge.”** STL is unitless. Re-import and pick the right `Units` in `Import STL — units` (mm/cm/in), or scale the object in Properties. OBJ/PLY/3MF carry unit information where specified.
- **“What does ‘not watertight’ mean?”** The mesh has gaps, non-manifold edges/vertices, or other defects that can break slicing. Run `Modify ▸ Repair` (or `Repair now` after import). Watertight is necessary for solid booleans and clean slicing.
- **“Repair says Partially repaired / Mesh is watertight but not cleanly printable.”** The mesh was closed but a problem remains (for example a self-intersection). Read the `Could not fix:` line and `Try:` suggestion; export is still allowed after the warning, but check the result in your slicer.
- **“The boolean says it could not produce a valid solid.”** Repair the inputs first (dirty meshes make invalid booleans) and make sure the objects actually overlap for Intersect. Rectilinear/simple solids and overlapping volumes work best.
- **“Emboss can't find a font.”** The default font is DejaVuSans at `/usr/share/fonts/TTF/DejaVuSans.ttf` (on Debian/Ubuntu install `fonts-dejavu-core`; the path differs on some distros). Use `Browse…` / `Font file` to pick any TrueType or OpenType font, or `--font-dir` for CLI scripts. `Size (mm)` is the font em size; glyph proportions are preserved.
- **“Why does Diagnostics show idle or a low fps while dragging?”** Diagnostics shows `idle` when nothing has rendered for 500 ms and only measures rendered frames. Expect roughly display-refresh fps under vsync; the readout is not a benchmark. Run `fettle-app --fps-probe 600 --stats out.json` (or `make fps-probe`) and inspect p50/p95 intervals. On a 60 Hz output ~60 fps is the healthy ceiling; on a 200 Hz output ~200 fps was measured on the RTX 3060 Ti reference machine. Integrated-graphics numbers are not yet validated (see [release notes](releases/v1.0.0.md)).
- **“Preferences won't remember / app starts in the wrong preset.”** Preferences live in `~/.config/fettle/settings.json` (or `$XDG_CONFIG_HOME/fettle/settings.json`). If the file is missing, unreadable, or corrupt, Fettle silently falls back to `Fusion 360`. Use **`Reset to defaults`** in `Edit ▸ Preferences…` (resets `Fusion 360` + vertical inversion on, saves immediately, status `Preferences reset to defaults.`) or delete the file to reset.
- **“How do I open a file from the command line?”** `fettle-app --open model.fettle` opens `.fettle` projects; use the Import button/picker for STL/OBJ/PLY/3MF, or drag-and-drop them onto the window.
- **“Repair still says Could not repair — what else can I do?”** Use `Try deep repair (slower)` in the repair report dialog (up to 5 rounds / 600 s). It re-diagnoses and retries the missing fixes in a loop. If it still cannot fix everything, the report stays honest (`Could not fix:` / `Partially repaired` / `Could not repair`); you can export anyway after accepting the warning, simplify the part first, or try a different source mesh.
- **“Why do pan or orbit move the opposite way from what I expect?”** Check `Edit ▸ Preferences…` → `Invert vertical camera motion (pan & orbit)`. It is on by default (vertical pan and vertical orbit inverted relative to the earlier grab direction); uncheck it to restore grab-style vertical panning and orbiting. Zoom is unaffected. The setting applies to every navigation preset and persists in `settings.json` as `invert_pan`.
- **“Why did scaling one axis change all three?”** `Lock proportions` is checked beside the Scale fields — with it on, editing any one axis scales all three proportionally (ratios preserved) and Scale mode shows only the centre uniform handle. Uncheck it for independent per-axis scaling (the toggle is session-only and resets off on restart).
- **Flatpak/AppImage notes:** use the packaged builds from Releases when published. For an AppImage, make it executable (`chmod +x Fettle*.AppImage`) and run it. For Flatpak, the app id is `org.fettle.Fettle` (`flatpak run org.fettle.Fettle`); the package is built against `org.freedesktop.Platform` 26.08 and verified with `--version` plus a GUI smoke run. Building it locally with `make package-flatpak` requires `org.freedesktop.Sdk//26.08` installed. Configuration in `packaging/flatpak/org.fettle.Fettle.yml` is the source of truth.
- **Where is my data?** Fettle keeps no telemetry and no cloud state. Projects are `.fettle` files you save; recent files and preferences are the only config written (`~/.config/fettle/`).

## Glossary

| Term | Meaning |
|---|---|
| **STL** | Triangle-soup mesh format; binary or ASCII; no colours, no units. Fettle welds coincident vertices on import. |
| **OBJ** | Text mesh format; optional materials/colours; units are implicit. |
| **PLY** | Polygon/vertex mesh format; ASCII or binary; optional RGB colours. |
| **3MF** | ZIP-based XML production format; multiple objects, transforms, units, colours; Fettle tolerates incomplete packages and ignores thumbnails/metadata. |
| **`.fettle`** | Fettle's own project container (`FETTLEP1` magic): JSON scene graph + lossless little-endian mesh payload; version 1. |
| **Watertight** | Strictly closed, orientable, manifold solid with no boundary/non-manifold edges or vertices, no degenerate triangles, positive volume. |
| **Primary selection** | The first-selected object; `Subtract` cuts the other selected objects out of it, and Merge/Intersect keep its name. |
| **Repair report** | The human-readable account of found/fixed/remaining issues and the single `Result:` sentence. |
| **Diagnostics** | Status-bar render readout (`idle` or `fps · ms`) plus `Renderer: {adapter} ({backend})` on hover. |
| **fps-probe** | Real-window measurement mode (`fettle-app --fps-probe N --stats file.json`) that continuously repaints for N frames and writes `fettle.framestats/1`. |
