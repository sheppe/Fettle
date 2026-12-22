# UI-1 Shell-Pass Review — T0–T4 on the virtual desktop

**Reviewer:** @ux-designer · **Round:** 2 (shell pass) · **Reviewed tree:** `7ad1f38` (alignment over `8ac097f` T0, `e831879` T1, `58392c8` T2, `68d17db` T3, `38bfed0` T4), release binary `target/release/fettle-app` · **Spec:** [`docs/ui-fix/UX_SPEC.md`](UX_SPEC.md) + rulings D-UI-1…8 in [`TEAM_LOG.md`](TEAM_LOG.md) · **Desktop:** XFCE virtual desktop, display `:20` (1440×900), Fettle window 1280×800 and 960×600, window-only captures via `import -window`, desktop helper `desk.sh`.

**Scope:** UI-T0 (tokens), UI-T1 (Objects panel), UI-T2 (onboarding card), UI-T3 (toolbar), UI-T4 (status bar, busy progress card, error banner). T5–T10 (Properties redesign, menus/shortcuts/Help, orientation compass/grid, dialog shell/Preferences/About, selection/gizmo, Simplify dialog) are **out of this round** and are not re-flagged; interim old implementations are noted only where they touch the shell.

**Capture-artifact rule applied:** the black rectangle at bottom-centre in the window-only 1280×800 captures is a known `import -window` artefact (confirmed by coordinator against `import -window root`); it is ignored everywhere in this review and is **not** an app defect.

---

## 1. Screenshots reviewed

| State | File | Notes |
|---|---|---|
| Empty state 1280×800 | [shots/shell-empty.png](shots/shell-empty.png) | Pointer over viewport → nav-hint hover tooltip overlaps toolbar (pre-existing defect, see below) |
| Empty state 960×600 | [shots/shell-960-empty.png](shots/shell-960-empty.png) | Extra capture: 240 px Objects panel + card at minimum size |
| Loaded `boxcyl.fettle` 1280×800 | [shots/shell-scene.png](shots/shell-scene.png) | Pointer over viewport → same nav-hint tooltip overlap |
| Selected `box` 1280×800 | [shots/shell-selected.png](shots/shell-selected.png) | Pointer off viewport → full toolbar visible; Properties interim (T5) |
| Selected 960×600 | [shots/shell-960.png](shots/shell-960.png) | Toolbar one row, no wrap; Properties interim clips below Snapping (T5) |
| Busy Simplify (`high_genus_100k`, 130,572 tris) | [shots/shell-busy.png](shots/shell-busy.png) | `Simplifying… 74% · 0.3 s` + `Cancel operation` on viewport progress card |
| After Cancel | [shots/shell-cancelled.png](shots/shell-cancelled.png) | `Cancelled. Scene unchanged.`; Triangles 130,572; Diagnostics idle |
| Error banner (invalid Position X) | [shots/shell-error.png](shots/shell-error.png) | `Position X (mm) must be a number.` banner + status error pill |

Commands: `hermes computer-use screen start` (desktop had idled out; profile auth is `/home/sheppe/.hermes/profiles/ux-designer/bot-desktop/Xauthority`); `./target/release/fettle-app` and `--open tools/verify/phase3-fix1/boxcyl.fettle` / `--open …/r2busy/high_genus_100k.fettle`; `xdotool windowsize` for 960×600; `desk_shot` for captures. No code was changed.

---

## 2. Verdict per finding

| Finding | Verdict | Evidence |
|---|---|---|
| **P0-1 — Objects panel width / empty state** | **PASS** | `shell-empty.png`, `shell-scene.png`, `shell-960-empty.png`: left panel is 240 px empty and populated (no collapse, no jump); header `Objects (0)` / `Objects (2)`; empty copy `No objects yet.` + `Imported models and primitives appear here.` exact; populated rows readable. |
| **P0-2 — Onboarding card** | **PASS** | `shell-empty.png`: 440×220 card centred over the viewport, painted after grid/axes (no line crosses the card), exact copy `Fettle`, `Start a model`, `Import a model or drop a file here`, `Import a model…`, `Add primitive`, chips `Box`/`Cylinder`/`Sphere`/`Cone`/`Torus`/`Wedge`, footer `STL · OBJ · PLY · 3MF · .fettle`; hierarchy is clear (accent primary button, muted footer); old floating copy is gone. Card fits at 960×600 (`shell-960-empty.png`). P2 polish note below. |
| **P0-3 — Toolbar rebuild** | **PASS (conditional on pre-existing nav-hint tooltip)** | `shell-selected.png`, `shell-960.png`, `shell-busy.png`, `shell-error.png` with pointer off viewport: grouped single-row toolbar — `Import`, `Repair` (enabled outline/teal when selected; disabled grey when not), `Export`, icon-only `Undo`/`Redo` (accessible text absent visually), `Fit view`, `Flat`\|`Smooth` segmented (active `Flat` teal), `Move`\|`Rotate`\|`Scale` segmented (active `Move` teal), `+ Add ▾`. At **960×600** (`shell-960.png`) all controls remain on one row, 30 px high, no wrap/clipping. When the pointer is over the viewport (`shell-empty.png`, `shell-scene.png`), the pre-existing navigation hover tooltip covers the middle of the toolbar; see defect **SHELL-1** below (attribution: pre-existing, fixed in T7/Round 2, not caused by T0–T4). `+ Add ▾` palette contents not opened/screenshotted this pass (harness self-check reported PASS); verify in Round 3. |
| **P0-4 — Status bar** | **PARTIAL** | `shell-selected.png`, `shell-busy.png`, `shell-cancelled.png`, `shell-error.png`, `shell-scene.png`: the bar is now 30 px, dot + message on the left, shield + `Repair: …` summary, gauge + Diagnostics value; visible micro-labels are gone; display-name rule works (`Opened boxcyl.fettle — 2 objects, format version 1.`, `Selected "high_genus_100k".`); busy text/Cancel no longer in the status bar. **Defect:** the three zones pack left instead of reserving widths — Diagnostics is **not right-aligned** (starts around x≈300–530 in a 1280 px window, leaving ~700 px blank at the right), and long repair summaries are squeezed/truncated right against Diagnostics (`Repair: "high_genus_100k" — wat…` touching the next zone in `shell-busy.png`/`shell-cancelled.png`). Coordinator confirmed this; engineer fixes in Round 2. Error state works: red pill on the left with error dot (`shell-error.png`). |
| **P1-10 — Busy progress + Cancel** | **PASS** | `shell-busy.png`: viewport top-centre card at x≈442–822, y≈80–172; spinner, pinned `Simplifying… 74% · 0.3 s` (percent-first, timer secondary, exact format), 4 px teal determinate progress bar at ~74%, `Cancel operation` outlined button ~112×32 px (32 px target; D-UI-1 honoured — label is not `Cancel`); Simplify dialog closed at dispatch; status bar shows no busy text/Cancel, only dimmed background status. `shell-cancelled.png`: card gone, status `Cancelled. Scene unchanged.`, Properties `Triangles 130,572` unchanged, Diagnostics `idle | 130,572 tris | 1 objects`, no stale result. P2 polish note on spinner contrast below. |
| **P1-1 — Tokens / theme** | **PASS (visual)** | `shell-selected.png` / `shell-busy.png`: dark surface hierarchy, teal accent on active segments/primary controls, readable secondary/muted text, 30 px controls, 12.5–13.5 px text, improved spacing; no remaining default-egui grey style. `theme::install` is re-exported as `fettle_app::install_ui_theme` (`crates/app/src/lib.rs:14`). Full per-token pixel audit not re-run; visible implementation matches UX_SPEC palette/type direction and contrast (screenshots legible at 1280 and 960). |

**Shell-pass verdict:** T0/T1/T2 stand as PASS; T3 is PASS once the pre-existing hover tooltip is removed (T7/Round 2); T4 busy card and error banner are a large improvement and the busy flow PASSES end-to-end, but **P0-4 stays PARTIAL** because the status-bar zones are not anchored (Diagnostics left-packed, repair summary crowding) and **SHELL-2** (error banner overlapping orientation pills) needs the Round 2 layout fix. No new regression in T0–T4 beyond those two; the shell now reads as a designed app rather than default egui.

---

## 3. New / remaining shell-pass defects

### SHELL-1 — Navigation hover tooltip overlaps the toolbar and hides core controls (P0 visual impact; **pre-existing defect, not a shell-pass regression — UI-T7 / engineer Round 2**)

- **What's wrong:** With the pointer over the viewport, the navigation hover tooltip (`Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`) is painted as a wide pill at the viewport's top-left, which sits **on top of the toolbar**, hiding `Undo`, `Redo`, `Fit view`, `Flat | Smooth` and most of `Move | Rotate` (`shell-empty.png`, `shell-scene.png`, both 1280 and 960). Moving the pointer off the viewport (e.g. into the Objects panel) makes it disappear and the full toolbar is visible (`shell-selected.png`).
- **Where:** `crates/app/src/lib.rs:4925` — `response.on_hover_text(self.navigation_preset.hint())` on the viewport widget. Pre-existing since Phase 3.5; egui anchors the tooltip above the viewport. Attribution per coordinator ruling: not caused by T0–T4.
- **Why it matters:** the toolbar is unusable while the pointer rests on the model (which is most of the time in a 3D tool), and the first-run empty screen hides its own controls under onboarding text.
- **Fix (Round 2 / T7):** remove the unconditional `on_hover_text` on the viewport; implement the UX_SPEC §8 dismissible navigation-hint line at viewport **bottom-centre**, with `Dismiss navigation hint` / tooltip `Hide navigation hint`. No tooltip should cover toolbar or panels.

### SHELL-2 — Error banner overlaps the top-right orientation pills (P1, T4 layout defect)

- **What's wrong:** `shell-error.png` shows the 720 px-wide error banner spanning x≈274–994 at the top of the viewport while the interim `+X +Y +Z` viewport pills (x≈862–957, y≈86–115) are drawn **inside/over the banner** — `+X`, `+Y`, `+Z` sit on the banner surface and `+Z` straddles its border. The banner's width formula `min(720, viewport_width − 64)` centred in the 784 px viewport does not reserve the right-side orientation widget area.
- **Where:** T4 error banner rendering (`status bar / error banner` in `crates/app/src/lib.rs` / `theme.rs`; interim orientation pills in `viewport_overlays`); visible in `shell-error.png`.
- **Why it matters:** error text and orientation controls look collided/unprofessional; once T7 replaces the pills with the compass (96×96 at top-right, 12 px inset) the same overlap will persist and is worse because the banner can become wider than the compass area.
- **Fix:** reserve the right-side overlay column: anchor the banner to `left = viewport.left + 12`, `right = viewport.right − 112` (max width `min(680, viewport_width − 124)`), or place the banner below the orientation row (`top = viewport.top + 12 + 104` when the compass is present) — and add a screenshot test with an error + orientation widget visible simultaneously at 1280×800 and 960×600 (at 960 the banner must stay readable and not cover the compass/legend).

### SHELL-3 — Repair summary truncates/crowds Diagnostics in busy and long-name states (part of P0-4; P1 fix)

- **What's wrong:** In `shell-busy.png` / `shell-cancelled.png` (object `high_genus_100k`), the middle zone reads `Repair: "high_genus_100k" — wat…` and runs immediately into the Diagnostics gauge icon/value with no reserved gap; the right side of the bar is empty (~700 px blank). At 1280 the status message, repair summary and diagnostics all pack from the left instead of being three aligned zones.
- **Where:** status bar layout in `crates/app/src/lib.rs` (T4 status bar; coordinator-confirmed three-zone width issue).
- **Why it matters:** long file/object names are common on complex models; truncation without a fixed middle width makes the summary unreadable and visually merges two zones.
- **Fix:** implement the three-zone layout with explicit widths: left zone flexible (min 220 px, ellipsis + full tooltip), middle fixed 220 px (ellipsis + full tooltip), right fixed 270 px **right-aligned with 8–12 px right padding** (use `ui.with_layout(Layout::right_to_left(Align::Center), …)` or allocate widths via `ui.allocate_ui_with_layout`); ensure diagnostics never moves with the status message length; test 1280 and 960 with a long object name and idle/active diagnostics.

---

## 4. P2 notes (not blockers)

- **Onboarding eyebrow alignment:** in `shell-empty.png` the `Fettle` eyebrow is left-aligned to the card padding while title/subhead/button/chips/footer are centred; centre the eyebrow/wordmark row too for a cleaner axis (spec allows a left-aligned wordmark row, but visually it reads as stray).
- **Onboarding card at 960×600:** the 440 px card fills the 440 px viewport almost edge-to-edge (`shell-960-empty.png`, x≈255–696); still fits with no clipping, but at minimum width consider 12 px side insets or allowing the card to shrink to `viewport_width − 48 px`.
- **Busy-card spinner:** the spinner glyphs at the left of the card are very small/faint at 1280×800; use a slightly larger (16 px) arc/spinner or brighter accent so the "alive" cue reads at a glance. Percent text (`74%`) reads white rather than the accent-tinted token; optional accent tint would improve percent-first emphasis.
- **Error banner dismiss control:** the banner's trailing `×` icon is visually small (~10 px glyph in a ~28 px hit target) and sits close to the border; keep the 28×28 target and consider a subtle hover background; confirm accessible label `Dismiss` + tooltip `Dismiss notification` in the harness (not visually verifiable).
- **Error field state:** in `shell-error.png` the Position X field keeps the teal focus border and the value is reverted (`80.8`); banner + status pill carry the error. Inline red field border/message directly under the field is T5 scope — note it here only so it is not lost; current shell error feedback is clear enough for the shell pass.
- **960×600 interim Properties clipping (T5 pre-existing):** `shell-960.png` shows the old Properties column ending at `Snap to object` with the field/`Colour` below the fold (no ScrollArea yet). Not a shell-pass defect — T5 adds the grouped/scrolling Properties panel; noted so the tester does not read it as a T0–T4 regression.
- **Toolbar group separators:** the 1 px vertical separators between File/Edit/View/Transform/Add groups are very subtle at 1280 in `shell-selected.png`; verify they render at 1 px `#2C323C` with 8 px margins (acceptable if deliberately quiet; do not remove the grouping).
- **`+ Add ▾` palette:** not opened in this pass (pointer-limited screenshots); verify palette labels/sublabels (`Add Box` … `Add Wedge`, `20 × 20 × 20 mm`, etc.) and Esc/click-outside close in Round 3 per UX_SPEC §4 and D-UI-7.
- **Black bottom-centre rectangle:** capture artefact only (per coordinator ruling) — ignore in screenshots and do not treat as an app defect.

---

## 5. D-UI rulings honoured?

| Ruling | Status | Evidence |
|---|---|---|
| **D-UI-1** — progress-card cancel label stays `Cancel operation`; 32 px = target height | **Honoured** | `shell-busy.png`: button reads `Cancel operation`, ~112×32 px; click cancels (`shell-cancelled.png`); no `Cancel` rename. |
| **D-UI-2** — default pitch 0.42 → 0.32 rad; Fit uses same framing | **Deferred (UI-T7, not in this round)** | Not verifiable from shell pass; tester updates check 57 arithmetic when T7 lands. |
| **D-UI-3** — Help links target `https://github.com/sheppe/Fettle` on `main` | **Deferred (UI-T6, not in this round)** | Menus/Help not redesigned in shell pass; verify in T6. |
| **D-UI-4** — R2 re-baselines full suite on clean shell pass | **N/A to UX visual pass** | Tester-owned; `gizmo_numeric` and `render_correctness_regression` re-baselined per TEAM_LOG. |
| **D-UI-5** — remove `Compass` toolbar control | **Honoured** | `shell-selected.png`, `shell-960.png`: no Compass control; View group is `Fit view` + `Flat | Smooth`; orientation remains interim `+X/+Y/+Z` viewport pills (T7 replaces them). |
| **D-UI-6** — theme helper re-export + token refinements (button 12.5, spacing (8,6), mono 12.5, 30 px toolbar controls, onboarding geometry/copy) | **Honoured visually** | `crates/app/src/lib.rs:14` `pub use theme::install as install_ui_theme`; screenshots show 30 px controls, compact spacing, token palette/accent; onboarding card 440×220 and copy match UX_SPEC §3. |
| **D-UI-7** — Undo/Redo icon-only with accessible labels; `+ Add ▾` items `Add Box`…`Add Wedge` with sublabels; status bar drops visible micro-labels, keeps accessible `Repair summary`/`Diagnostics` and value strings | **Partially visually confirmed** | Icon-only Undo/Redo visible (`shell-selected.png`); visible micro-labels removed from status bar, values `Repair: none selected`, `idle | 264 tris | 2 objects`, `Repair: "box" — watertight` exact; `+ Add ▾` items/sub-labels not opened in this pass (self-check reported PASS; verify in Round 3). |
| **D-UI-8** — engineer self-check + `gizmo_numeric` triage | **Reported done in TEAM_LOG; not independently re-run by UX** | `ui_fix_panel_width`/`ui_fix_toolbar_960`/`ui_fix_onboarding_card`/`ui_fix_busy_card` PASS reported; `gizmo_numeric` test-side label fix noted; UX visual pass confirms panel/toolbar/onboarding/busy externally. |

---

## 6. Summary for the engineer (Round 2 hand-off)

1. **Fix P0-4 status bar** to true three-zone anchoring (left flex min/max, middle fixed 220 px with ellipsis/tooltip, right fixed 270 px right-aligned) — see SHELL-3.
2. **Fix error banner overlap** with the top-right orientation area (SHELL-2); re-test with an error banner + orientation widget at 1280×800 and 960×600.
3. **Remove the viewport hover `on_hover_text`** and land the UX_SPEC §8 bottom-centre dismissible navigation-hint line as T7 (SHELL-1); until then, expect toolbar occlusion whenever the pointer is over the viewport.
4. When Round 2 lands, UX Round 3 will capture the same shell states plus `+ Add ▾` palette, tooltip/hint states, and then move to T5–T10 review.
