# Fettle UI-1 — Independent Verification Plan

**Author:** @application-tester · **Phase:** UI Fix Phase (UI-1) · **Baseline:** HEAD `ae8cf8a` (docs `d901acc`; app 0.2.0)
**Normative inputs:** `docs/ui-fix/PLAN.md`, `docs/ui-fix/UX_SPEC.md` (tokens, widget contracts, exact copy), `docs/ux-review/UI_REVIEW.md` (P0-1…P0-4, P1-1…P1-10).
**Owned surfaces:** `tools/verify/ui_harness/**` (including `fix8.rs` cases), `tools/verify/results/ui-fix/**`, this document.

All verification is independent: the real `FettleApp` is driven through `egui_kittest` AccessKit widgets and painted shapes, screenshots are measured with Python/PIL, and mesh results are checked with `tools/verify/check_mesh.py`. A ticket passes only when every listed acceptance criterion is evidenced by real output; unmeasurable criteria are UNVERIFIED, not PASS. All gates are run on the final tree at the same HEAD; labels/copy are checked verbatim (curly `…`, `·`, `×`, `−` etc. as given).

## Verification toolkit and evidence rules

- **Harness cases** (`tools/verify/ui_harness/src/fix8.rs`, registered in `scenarios.rs::CASES`; run with `fettle-ui-harness <case> --fettle-bin target/release/fettle --app-bin target/release/fettle-app --report <json>`):
  - `ui_fix_panel_width` — T1: `f8_objects_panel_width_240_empty`, `f8_objects_panel_width_240_populated`. Method: AccessKit `Viewport` node `rect.left()` equals the Objects panel width (viewport starts at the panel boundary); 1280×800; tolerance ±2 px. Populated state adds a Box through Add menu.
  - `ui_fix_toolbar_960` — T3: `f8_toolbar_960_controls_present`, `f8_toolbar_960_no_wrap_single_row`. 960×600; exact AccessKit labels `Import`, `Export`, `Move`, `Rotate`, `Scale`; all present, same 40 px toolbar band (`max(bottom)−min(top) ≤ 40 px`, centre spread ≤ 8 px, top < 100 px).
  - `ui_fix_onboarding_card` — T2: `f8_onboarding_card_copy_complete`, `f8_onboarding_card_centred_in_viewport`. Empty 1280×800; painted/accessible copy includes `Fettle`, `Start a model`, `Import a model or drop a file here`, `Import a model…`, `Add primitive`, `STL · OBJ · PLY · 3MF · .fettle`; six primitive chips; no old `File ▸ Import…` / `Drag a model here` / `or add a primitive:` lines; title centred horizontally in viewport ±12%.
  - `ui_fix_busy_card` — T4: `f8_busy_card_percent_number_in_viewport_top_centre`, `f8_busy_card_real_enabled_cancel_control_32px`, `f8_busy_card_cancel_pinned_copy_scene_unchanged`. 750k-tri bumpy fixture → async Simplify; painted `Simplifying… {pct}% · {t:.1} s` inside viewport upper half centred ±35% width; enabled `Cancel operation` button (AccessKit Button, not disabled, height ≥ 30 px; spec target 32 px) in the same viewport region; clicking yields exact `Cancelled. Scene unchanged.`, tris/digest/undo depth unchanged.
  - `ui_fix_dialog_shell` — T8 (written R1, expected fail until T8): `f8_dialog_shell_width_480_560`, `f8_dialog_shell_primary_rightmost_footer`, `f8_dialog_shell_escape_closes`. Export dialog on `boxcyl.fettle`; painted modal frame width 480–560 px (spec Export 520); primary `Export` button right of `Cancel` on the same row; Esc closes.
- **Screenshot measurements:** capture real app with
  `XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1 target/release/fettle-app [--open <file>] --smoke-frames 60 --screenshot <png>` (or virtual desktop `DISPLAY=:20`, `docs/ux-review` helper), then measure with PIL: sRGB pixel probes (tolerance ±2 per channel unless stated), boundary positions ±1 px, WCAG contrast computed from sampled foreground/background (`(L1+0.05)/(L2+0.05)`), and painted element bounding boxes.
- **Regression/invariant gates:** `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `python3 scripts/check-license-headers.py`; `cargo xtask layers`; `python3 tools/verify/phase4/check_docs.py` (27/27); `git diff --name-only <base>..HEAD` confirms no changes under `crates/{kernel,ops,repair,scene,cli}` except approved none (UI work only `crates/app`, tests, docs); existing 48 harness cases + all `fix8` cases green. Pinned copy stays exact (`Simplifying… {pct}% · {elapsed:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.`, `Could not simplify: mesh is not watertight — run repair first.`, honest-failure and validation strings in `docs/phase3/ux.md`).

## Ticket verification contract

### UI-T0 — Design-system foundation (P1-1)

**Acceptance**
1. `fettle_app::install_ui_theme(&ctx)`-equivalent shared theme installed before first frame and used by app + tests.
2. Exact sRGB tokens per UX_SPEC §1.1: panel `#1C1F25`, window `#15171B`, viewport `#0E1116`, border `#2C323C`, raised `#262B34`, hover `#303744`, input `#12151A`; text `#E7EAF0`/`#B1BAC7`/`#8E99A8`; accent `#2FB6A8`; error `#FF6B5A`, warning `#F0B24A`, success `#58C48A`; axis X/Y/Z `#E5534B`/`#57B85C`/`#4A8FE7`.
3. Contrast: primary/secondary/muted text on panel ≥ 4.5:1 (UX_SPEC reference 13.7 / 8.4 / 5.7); accent on panel ≥ 4.5; accent-on-accent ≥ 4.5. No instructional/empty-state copy uses `.weak()`.
4. Type scale/spacing: body 13.5, button 12.5, small 11.5, panel title 15 semibold, dialog title 17 semibold; 8 px grid; 12 px panel padding; 6 px control radius; 2 px accent focus ring; control heights 30 toolbar / 32 dialog footer / 28 inputs.

**Evidence (R2/R3)**: smoke screenshots (empty, scene, selected, dialog) at 1280×800; PIL probes at documented panel/viewport/button/text coordinates compared to token hex ±2; contrast computed from sampled text/background pixels; AccessKit/painted-text check that empty-state/instruction strings exist without weak grey; visual confirmation of focus ring/control sizes. Plus source-independent check that stock egui `#1B1B1B` panel grey is absent.
**Pass threshold:** all probes within ±2 RGB; every listed contrast ≥4.5:1 (≥3:1 for large ≥17 px text only where applicable); no `.weak()` instruction copy; all type/spacing values confirmed in screenshots. Any missing token/contrast failure = FAIL.

### UI-T1 — Empty Objects panel width (P0-1)

**Acceptance**
- Objects panel exactly **240 px** wide in both empty and populated states at 1280×800 and 960×600; empty body shows `No objects yet.` + `Imported models and primitives appear here.` inside the width-constrained panel; no early return before width applied; ScrollArea/empty placeholder stays mounted; header `Objects` + `(n)`.
**Evidence:** `ui_fix_panel_width` (`f8_objects_panel_width_240_empty/populated`, `Viewport.left()`), plus smoke screenshot measurement of left panel separator x = 240 ±1 in empty and populated states (`--open boxcyl.fettle`).
**Threshold:** both harness checks PASS at 240 ±2 px; screenshot boundary 240 ±1; empty copy present; no layout jump. Baseline R1: 0/2 (T0-only build measured panel 248 px empty and populated; expected to be fixed by T1).

### UI-T2 — First-run onboarding card (P0-2)

**Acceptance**
- One card painted after grid/axes (no axis/grid line crossing it), ~440×220 px, centred horizontally in viewport at ~46% height, with card scrim/border/radius.
- Exact copy/order per UX_SPEC §3: `Fettle` wordmark (20×20 mark + accent label), `Start a model`, `Import a model or drop a file here`, accent primary `Import a model…`, `Add primitive` + chips `Box`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Wedge`, footer `STL · OBJ · PLY · 3MF · .fettle`.
- Old floating copy removed: `Drag a model here, or use File ▸ Import…` and `…or add a primitive: …`; drop overlay copy unchanged; card hidden while modal open and returns when scene emptied.
**Evidence:** `ui_fix_onboarding_card` (copy complete, chips, no duplicate lines, horizontal centring), smoke empty screenshot: card bbox width 440 ±4, height 220 ±4, horizontal centre = viewport centre ±2 px, vertical centre at 46% ±10%, pixel check no grid/axis lines inside card; modal-open screenshot hides card.
**Threshold:** all harness checks PASS; copy exact (no missing/extra variant); geometry within stated tolerances. Baseline R1: 0/2 (old copy/duplicate present; no card).

### UI-T3 — Toolbar rebuild (P0-3)

**Acceptance**
- 40 px toolbar, single row, no wrapping at 1280 and 960 px; groups File (`Import`, `Export`), Edit (icon `Undo`/`Redo` accessible labels), View (`Fit view`, segmented `Flat` | `Smooth`), Transform persistent `Move` | `Rotate` | `Scale` (always visible, empty scene too), Add `+ Add ▾` palette; no six bare `Add Box…` toolbar buttons; controls 30 px high, 8 px gaps, 1 px separators.
- `Export` present in toolbar (enabled iff ≥1 visible object); `Move`/`Rotate`/`Scale` labels exact accessible names; M/R/S modes work; viewport overlay mode strip removed; `+ Add ▾` popover has exact `Add Box`…`Add Wedge` labels/sublabels and tooltips.
**Evidence:** `ui_fix_toolbar_960` (all five labels present, single row band ≤40 px, centre spread ≤8 px, top <100 px); smoke screenshots at 1280×800 and 960×600 showing grouped toolbar/no second row; click `+ Add ▾` screenshot and AccessKit check six items; verify `Add Box` label is absent from toolbar row before opening palette; keyboard M/R/S status lines `Move mode.`/`Rotate mode.`/`Scale mode.` unchanged.
**Threshold:** both harness checks PASS; screenshot no second row and ≥30 px controls; all names/copy exact. Baseline R1: 0/2 (Export/Move/Rotate/Scale missing from toolbar; old flat row).

### UI-T4 — Status bar + busy progress card + error banner (P0-4, P1-10 busy)

**Acceptance**
- Status bar 30 px three zones (notification flexible ≥220 px at 960, `Repair summary` 220 px, `Diagnostics` 270 px), display-name rule for paths with full-path tooltip, error pill styling, no visible `Status` label.
- Long-op busy UI moved out of status bar into viewport top-centre progress card: width 380 px (320–420), min height 84, title/busy copy pinned `Simplifying… {pct}% · {elapsed:.1} s` (plus all other pinned formats unchanged), percent token accent, 4 px progress bar (determinate for percent; no fake percent for time-only), real `Cancel operation` button exactly that label, 32 px high, min width 112 px, enabled/secondary accent border; `Cancel unavailable` remains weak text for non-cancellable ops.
- Clicking `Cancel operation` cancels with no side effects and exact status `Cancelled. Scene unchanged.`; card disappears and result/status appears.
- Errors/warnings show a dismissible top-centre banner with `Dismiss` button/tooltip, non-blocking; successful action clears.
**Evidence:** `ui_fix_busy_card` (progress text + card in viewport upper-centre, enabled Cancel button ≥30 px measured height, pinned cancel outcome & scene unchanged); existing `simplify_cancel` remains untouched and green; busy screenshot: card top = viewport top+12, centred, width 380±8; status bar contains no busy text/Cancel; error screenshot with Dismiss + click clears; verify path display-name/tooltip via Open/Import status + hover screenshot.
**Threshold:** all `ui_fix_busy_card` checks PASS; card geometry/placement within tolerances; exact pinned strings; no busy text in status bar. Baseline R1: 1/3 (pinned cancel copy PASS; percent text at y≈784 bottom status and Cancel at y≈770–798 height 28 px/not top-centre FAIL).

### UI-T5 — Properties panel (P1-2, P2-3)

**Acceptance**
- Width 280 px fixed; body inside `ScrollArea::vertical()`; collapsible sections `Object`, `Transform` expanded, `Snapping` collapsed, `Colour` expanded (no section headers when no selection).
- Empty state exact: icon + `Nothing selected` + `Select an object in the viewport or list to edit its properties.` + hint `M Move · R Rotate · S Scale · Ctrl+D Duplicate`.
- Transform grouped rows `Position`/`Rotation`/`Scale`, 3 fields each with colored axis chips, 72×28 px inputs, suffixes mm/°; accessible names exactly `Position X (mm)`…`Scale Z`; `Lock proportions` near Scale; invalid values keep existing copy/status and red 1.5 px border + inline message + focus; `Colour` swatch 28×28 + hex field; six preset swatches 28×28; at 960×600 Object+Transform fit, lower sections reachable by scroll, no clipping/overlap with status bar.
**Evidence (R2/R3):** harness case `ui_fix_properties_600` (to add/run in R2: selected object at 960×600 — sections/labels/field names present, all fields within panel and reachable via scroll, Lock proportions present; invalid Scale input shows exact inline message and no scene change; swatches ≥28×28); screenshots selected 1280×800 and 960×600 before/after scrolling; PIL measurement of swatch/field/panel sizes.
**Threshold:** panel width 280 ±2; all named controls/labels exact; invalid-input checks pass with scene unchanged; nothing clipped without scrollbar; swatches/fields meet min sizes.

### UI-T6 — Menus, shortcuts, Help (P1-3, P1-7)

**Acceptance**
- Exact menu item order/separators/shortcuts per UX_SPEC §7.1: File `New` Ctrl+N, `Open…` Ctrl+O, `Open Recent ▸`, —, `Save` Ctrl+S, `Save As…` Ctrl+Shift+S, —, `Import…` Ctrl+I, `Export…` Ctrl+E, —, `Quit` Ctrl+Q; Edit `Undo` Ctrl+Z, `Redo` Ctrl+Y, —, `Duplicate` Ctrl+D, `Delete` Del, —, `Preferences…`; Add six; Combine three; Modify Repair/Cut/Hollow/Simplify/Emboss, —, Settle ▸ (Auto/Top/Bottom/Left/Right/Front/Back), Image to Lithophane…; Help `User guide`, `Keyboard shortcuts`, `Troubleshooting`, `Report an issue`, —, `About Fettle`.
- Dropdowns min width 220 px, 24 px row pitch, muted right-aligned shortcut hints, tooltips on disabled items; gating rules exact (Export iff ≥1 visible object; Duplicate/Delete/Repair one selection; Combine ≥2; Cut/Hollow/Simplify/Emboss/Settle parent exactly one selection with tooltip `Select one object first.`).
- `Keyboard shortcuts` opens modal titled `Keyboard shortcuts` with the exact table/footer `Close`; Help links target the documented URLs.
**Evidence (R2/R3):** screenshots of all six open menus (desktop or smoke harness with menu opened) measured for min width ≥220 ±2 and 24 px±1 row pitch; harness case `ui_fix_menus` (to add/run R2: each menu's visible labels + painted shortcut hints; disabled state/tooltip checks with 0/1/2 selections; Help modal rows; Settle parent disabled at 0 selection and enabled at 1).
**Threshold:** every item/shortcut/hint exact; no missing/extra Help item; gating and tooltips pass; width/pitch within ±2/±1 px.

### UI-T7 — Viewport orientation kit, grid, framing, nav hint (P1-4)

**Acceptance**
- Compass 96×96 px top-right (12 px inset) with labelled X/Y/Z triad (`axis.x/y/z`) and six clickable 24×24 view targets with accessible labels `View from right (+X)`, `View from left (−X)`, `View from front (+Y)`, `View from back (−Y)`, `View from top (+Z)`, `View from bottom (−Z)`; clicking changes camera to documented yaw/pitch/side and tooltip; old `+X/+Y/+Z` pills removed.
- Bottom-left legend exact `Bed 200 × 200 mm · Grid 10 mm`; 50 mm scale bar length 32–160 px with label `50 mm`; grid alphas/colors per UX_SPEC (regular 0.12, major 0.22, bed accent 0.40 1.5 px + fill 0.04, axis 0.55); default pitch **0.32 rad** (was 0.42), fit fills **70%** of min viewport dimension; F6/F/double-click MMB same 70% rule; camera invariants unchanged.
- Dismissible bottom-centre hint exact `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.` with accessible `Dismiss navigation hint` (tooltip `Hide navigation hint`); dismissal session-only, hidden while modal open.
**Evidence (R2/R3):** screenshots scene empty+loaded measured: compass bbox 96±2 top-right 12±2 inset; legend/scale bar text and bar length; pixel probes grid/bed alpha; harness case `ui_fix_viewport_kit` (to add/run R2: click each of six targets and assert camera state; dismiss hint hides and does not persist; default camera pitch asserts 0.32±0.01 and fit projection ≈70%±5%).
**Threshold:** all six view targets work with exact camera invariants; geometry/text within ±2 px; fit 70%±5%; no regressions in `camera_nav` 26/26 / `nav_presets` 19/19 (update pinned 0.42 expectations deliberately in harness if UX_SPEC delta applies).

### UI-T8 — Dialog shell, Preferences, About (P1-5, P1-8, P2-5)

**Acceptance**
- All dialogs use shell: width class per dialog table (Import STL 480; Export 520; Cut 520; Hollow 480; Simplify 520; Emboss 560; Image to Lithophane 560; Repair report 560; Preferences 520; About Fettle 480; Save changes? 480; Keyboard shortcuts 520; tolerance ±2), max 560/min 420; 16 px padding; 17 px semibold title; 1 px separator; scrollable body (max 520 px/70% height); footer divider; right-aligned buttons with secondary `Cancel`/`Close` left of accent primary; 32 px footer buttons; Enter=primary (single-line field), Esc=close/cancel; first field focused; inline 1.5 px error border + message while dialog stays open.
- Preferences: sections `Navigation` and `Camera`; exact hints; checkbox label `Invert vertical camera motion (pan & orbit)`; `Applies immediately.` muted footnote; `Reset to defaults` resets preset Fusion 360 + invert true, status `Preferences reset to defaults.`, dialog stays open; primary `Close` right.
- About Fettle: 64×64 mark, `Fettle`, `Version 0.2.0 (commit <7hex|unknown>)` accessible label prefix, `Repair. Reshape. Print.`, description, clickable `MIT License` link to LICENSE URL, `Copyright © 2026 Fettle contributors`, primary `Close`; Esc closes.
**Evidence:** `ui_fix_dialog_shell` (`f8_dialog_shell_width_480_560`, `f8_dialog_shell_primary_rightmost_footer`, `f8_dialog_shell_escape_closes`) — baseline R1 currently 2/3 (width 538 passes, primary-rightmost FAILS because Export x=380 < Cancel x=448; Escape passes); screenshots of Import/Preferences/Simplify/Export/About dialogs measured for widths, padding, button order, focus ring, scroll bar; harness checks for Enter/Esc/autofocus/reset/About version line to add/run in R3.
**Threshold:** all dialog shell checks PASS on Export plus each dialog width ±2 and order/Esc checks; exact copy/labels; no clipped content at 960×600.

### UI-T9 — Selection feedback and gizmo (P1-6, P1-10 selection)

**Acceptance**
- Selected object keeps base colour/shading; accent teal rim `#2FB6A8` 2.5 px (plus ≤8% inner tint); no orange fill; primary amber 6 px dot; hover outline white 60%; object list selected row accent-soft background + 3 px accent left bar + `body_strong` name + `primary` warning pill; `Show {name}` checkbox accessible label unchanged.
- Viewport selection chip top-left 12 px inset exact copy `{name} — selected · primary · {bbox}` / `{n} selected · primary: {name} · {bbox}`; old bottom-left bbox painter removed; no chip when empty.
- Gizmo: translate shaft 3 px, total 44 px, cone head 14×5 px; scale cube 10×10 at 44 px; rotate ring radius 58 px 3 px stroke; hit radius 14 px; labels `X`/`Y`/`Z` at tips always legible; centre uniform handle 12 px; lock-scale centre-only preserved; hover/active/drag states; no floating mode strip; existing drag/status copy unchanged.
**Evidence (R2/R3):** screenshots scene before/after selection: PIL color diff confirms object interior pixels remain within ΔRGB ≤2 of unselected base colour while accent rim pixels match `#2FB6A8` ±2; list row/chip screenshot measurements; harness case `ui_fix_selection` (to add/run R3: selection chip text exact; list row selected; gizmo handle hit/drag still works with larger hit radius; lock-proportions centre-only still passes; no overlay mode strip labels painted).
**Threshold:** no orange fill (selected interior colour unchanged ±2, no `#EF9A3C`-like fill); rim/chip/list styling exact; existing drag/scale/undo checks remain green.

### UI-T10 — Simplify dialog (P1-9)

**Acceptance**
- Two-tab segmented control `Keep ratio` | `Set target`; only active mode controls visible: ratio mode one ratio field + bound slider; target mode target field + `≈ X% of current` + `current → target` preview; no duplicate ratio controls for Same value; default Keep ratio 50%.
- Inline validation: invalid ratio/target keeps dialog open, red 1.5 px border + message directly under field, focuses/selects invalid field; Enter submits from any field; cancel/Esc closes.
- Pinned busy/cancel/result copy and async behavior unchanged after submit; existing Simplify tests remain green.
**Evidence (R2/R3):** harness case `ui_fix_simplify_dialog` (to add/run R3: exactly one ratio spin/edit control present in Keep ratio mode; switch to Set target shows target field preview and hides ratio; invalid value triggers inline error/dialog-open/focus and no dispatch; Enter dispatches; cancel works); screenshots both tabs + validation state measured for shell width 520 ±2, tab/toggle geometry, error red border; existing `async_simplify` 8/8, `simplify_cancel` 5/5, `simplify_guard_checks` 3/3 remain green.
**Threshold:** exactly one active mode control; validation/copy semantics exact; all existing simplify harness cases green; no unintended change to 50% default result copy.

## Cross-ticket regression gate

- Existing 48 harness cases + all `fix8` cases green on final tree (expected total 53 cases; R1 baseline: 46/48 existing pass at T0 snapshot with two layout/pixel failures needing re-baseline after shell pass; fix8 shell cases fail until their tickets land — expected, not defects).
- `cargo test --workspace` all pass; fmt/clippy/license/`xtask layers`/check_docs 27/27 pass.
- Visible end-to-end human-equivalent screenshot review by @ux-designer on the virtual desktop with **zero P0/P1 open** (P2 only residual).
- No unintended semantic changes in `crates/{kernel,ops,repair,scene,cli}`; only `crates/app` presentation/tests/docs.
- Any deliberate label/copy/camera delta from UX_SPEC updates its harness expectation in the same change; pinned honesty copy never altered.

## R1 baseline note (recorded in `tools/verify/results/ui-fix/r1-baseline.json`)

Baseline run at UI-T0 snapshot (`5a280d3` docs / `8ac097f` app code in baseline binaries; UI-T1/T2 landed during the run and clean `ae8cf8a` worktree binaries were built for a later re-baseline, but the 53-case baseline was not replayed before R1 cutoff). Recorded counts: existing 48 = 46 pass / 2 fail / 0 not_run (`gizmo_numeric::grid_snap_moves_to_grid` unchanged 10.4 after Snap now; `render_correctness_regression` viewport rect 780×709@248,58→772×685@248,74, pixel diff 63,355, camera state equal — T0 spacing/layout changed chrome geometry; triage/re-baseline after shell pass); fix8 = 0 pass / 4 fail / 1 not_run (`ui_fix_onboarding_card` report was overwritten by concurrent engineer WIP harness rebuild and is listed `not_run` honestly; clean rerun pending). `fix8` failures are the expected R1 state, not defects.
