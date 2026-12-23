# UI Fix Phase — TEAM LOG

## Kickoff — 2026-12-22

- Owner directive: "queue a scoped UI-fix using /goal-coding-team".
- Scope fixed in `docs/ui-fix/PLAN.md`: all **P0 + P1** findings of `docs/ux-review/UI_REVIEW.md` → tickets **UI-T0 … UI-T10** (P2-3 absorbed into T5, P2-5 into T8; P2-1/P2-2/P2-4 deferred; engine/kernel/ops/scene untouched).
- Round 1 dispatched (CLI resume, parallel):
  - @software-engineer — **UI-T0 … UI-T4** (design-system foundation, Objects panel width, onboarding card, toolbar rebuild, status bar + busy progress card).
  - @application-tester — verification plan (`docs/ui-fix/VERIFICATION.md`) + `fix8` harness cases for T0–T4 + baseline of all 48 existing cases on `ae8cf8a`.
  - @ux-designer — `docs/ui-fix/UX_SPEC.md` (design tokens, widget/metric contract, final copy) + `docs/phase3/ux.md` copy updates.
- Invariants: engine/kernel/ops/scene untouched; pinned copy strings preserved or updated by UX in the same round; 960×600 and 1280×800 both work; all existing tests + harness green.

## Round 1 — @ux-designer → DONE (`5a280d3`)

- `docs/ui-fix/UX_SPEC.md` (new, 437 lines): design tokens (contrast computed: primary 13.7:1, secondary 8.4:1, muted 5.7:1 on `#1C1F25`; accent-on 6.8:1; white-on-error 5.9:1), toolbar groups/labels, onboarding copy, status bar/busy card, properties/menus/orientation/dialog shell/selection/Simplify contracts, appendix with post-fix screenshot checklist + harness label-change list.
- `docs/phase3/ux.md` +74 lines (new §UI-1 change list). check_docs 27/27; 0 TBD; links 0 broken.
- UX questions → coordinator rulings (below) — UX to note them in Round 2.

## Coordinator rulings — D-UI

- **D-UI-1 (progress-card cancel label):** the progress-card button keeps the pinned label `Cancel operation` (no rename to `Cancel`); "32 px" means the button target height, not the text. Kittest and §14 strings stay valid.
- **D-UI-2 (default pitch):** the default-view pitch move 0.42 → 0.32 rad is intended (P1-4 "slightly lower pitch so the bed reads as a stage"); `Fit view` (F6) uses the same framing. The tester updates check 57's baseline arithmetic when UI-T7 lands (recorded as an intentional contract delta).
- **D-UI-3 (Help links):** Help links target `https://github.com/sheppe/Fettle` on `main` — `blob/main/docs/user-guide.md`, `#troubleshooting--faq`, `issues/new/choose`, `blob/main/LICENSE`.

## Round 1 — @application-tester → DONE (`29545a8`)

- `docs/ui-fix/VERIFICATION.md` — acceptance criteria + required evidence per ticket UI-T0 … UI-T10.
- `tools/verify/ui_harness/src/fix8.rs` + registration: 48 → **53 cases** (`ui_fix_panel_width`, `ui_fix_toolbar_960`, `ui_fix_busy_card`, `ui_fix_dialog_shell`, `ui_fix_onboarding_card`).
- Baseline on the concurrent WIP tree (`tools/verify/results/ui-fix/r1-baseline.json`, HEAD observed `5a280d3` + T0 binary): existing 48 = **46 pass / 2 fail / 0 not_run** — `gizmo_numeric` 6/7 (grid-snap centre stayed 10.4 — T0 layout/scroll-click regression to triage), `render_correctness_regression` 4/6 (viewport rect changed `780×709@248,58 → 772×685@248,74`, pixel diff 63,355 — theme/layout shift, re-baseline after shell pass). fix8 R1: 0 pass / 4 fail / 1 not_run (expected pre-implementation; `ui_fix_onboarding_card` marked not_run honestly — its report was clobbered by a concurrent engineer harness rebuild).
- Baseline deltas measured: panel 248 px empty+populated (vs 240±2), toolbar missing Export/Move/Rotate/Scale at 960×600, busy text at y=776..792 bottom status with Cancel 28 px high (not viewport card), dialog Export primary left of Cancel (x=380 < 448), modal width 538 PASS, Esc closes PASS.

## Coordinator rulings — D-UI (cont.)

- **D-UI-4 (R2 baseline):** R2 re-runs the full suite (48 + fix8) against the clean shell-pass HEAD, not `ae8cf8a`; the `ae8cf8a` numbers stay historical only. `gizmo_numeric` is triaged by @software-engineer (real regression → fix; else tester re-baselines with the reason recorded); `render_correctness_regression` is re-baselined deliberately after the shell pass.

## Round 1 — @software-engineer → DONE (T0–T4 landed; alignment pass queued)

- Commits: `8ac097f` UI-T0 theme foundation (`crates/app/src/theme.rs`), `e831879` UI-T1 panel fixed 240 px, `58392c8` UI-T2 centred onboarding card, `68d17db` UI-T3 grouped non-wrapping toolbar + persistent Move|Rotate|Scale + `+ Add ▾`, `38bfed0` UI-T4 30 px status bar + viewport progress card + dismissible error banner. New `crates/app/tests/ui_shell.rs` + `tests/common/mod.rs`; `crates/app/tests/*` updated for the new layout.
- Self-reported gates: fmt clean; clippy `-D warnings` 0; `cargo test --workspace` **208 passed**; license 85/85; layers OK. T1 evidence: empty boundary 114.625 px → 240 px empty/populated. T3 evidence: at 960 px `Flat` y=55 vs `Import` y=53 pre-fix → one row post-fix (26–34 px control heights).
- Intentional label changes for tester: `Shading: Flat/Smooth` → `Flat` / `Smooth`; bare `Add Box … Add Wedge` moved from toolbar to `+ Add ▾` palette (`Add Box` … labels); `Move/Rotate/Scale` toolbar-only (viewport strip removed); onboarding old copy removed; busy text/Cancel out of status bar (progress card); new `Error`/`Dismiss` banner labels; stable: `Import`, `Repair`, `Undo`, `Redo`, `Fit view`, `Status`, `Repair summary`, `Diagnostics`, `Objects`, `Properties`, `Cancel operation`, `Cancelled. Scene unchanged.`
- Engineer raised 6 UX_SPEC alignment questions (iteration cap reached before applying) → rulings D-UI-5..8; R1b alignment pass dispatched.

## Coordinator rulings — D-UI (cont.)

- **D-UI-5 (compass):** remove the `Compass` toolbar control — UX_SPEC §4: the View group has no separate compass; the orientation compass is the UI-T7 viewport widget.
- **D-UI-6 (theme helper + tokens):** add root re-export `fettle_app::install_ui_theme(ctx)` (keep `theme::install`); apply the UX_SPEC token refinements — button text 12.5, `item_spacing` (8, 6), monospace 12.5, toolbar controls 30 px high, onboarding geometry/copy per UX_SPEC §3.
- **D-UI-7 (labels):** Undo/Redo icon-only visually with accessible labels `Undo`/`Redo`; `+ Add ▾` items visible+accessible `Add Box` … `Add Wedge` with UX_SPEC sublabels; status bar drops the visible micro-labels but keeps accessible names `Repair summary`/`Diagnostics` and the exact value strings (UX_SPEC §5.1).
- **D-UI-8 (self-check + triage):** after alignment the engineer runs the tester's fix8 cases and `gizmo_numeric` read-only (no edits under `tools/verify/**`) — triage `gizmo_numeric` (grid-snap centre 10.4): fix if a real regression, else report for tester re-baseline.

## Round 1b — @software-engineer → DONE (`7ad1f38`)

- Alignment applied: `Compass` toolbar control removed; `fettle_app::install_ui_theme(ctx)` root re-export; tokens (button 12.5, spacing (8,6), mono 12.5, toolbar controls 30 px); onboarding §3 geometry/copy; Undo/Redo icon-only with accessible labels; `+ Add ▾` items `Add Box` … `Add Wedge` + sublabels; status bar: no visible micro-labels (AccessKit names `Repair summary` / `Diagnostics` kept).
- Gates: fmt clean, clippy `-D warnings` clean, `cargo test --workspace` **208 passed**, license 85/85.
- Self-check harness at `7ad1f38`: `ui_fix_panel_width` **PASS** (240.0 empty + populated); `ui_fix_toolbar_960` **PASS** (one row, band 30 px, max centre delta 0.0); `ui_fix_onboarding_card` **PASS** (all copy + 6 chips + centred); `ui_fix_busy_card` **PASS** (progress rect at viewport top [477.7,107.0,…], Cancel 32 px enabled button, `Cancelled. Scene unchanged.`); `ui_fix_dialog_shell` still FAIL — expected pre-T8, plus test-side: `Export` lookup picks the toolbar button [143.16,40.0,209.84,70.0] → tester must scope to the modal.
- `gizmo_numeric` verdict: **test-side stale label** — `scenarios.rs:607` clicks the old toolbar `Add Box`; open `+ Add ▾` then click `Add Box`. The earlier 6/7 Snap-now failure was a **real T0 layout regression** (8 px spacing pushed the Properties panel below 800 px, clipping Snap now/Hex colour) — **fixed in `68d17db`** with compact local spacing until T5.
- Tester R2 (verify shell at `7ad1f38`) + UX R2 (shell screenshot review) dispatched.

## Round 2 — @application-tester → DONE (`759daf4`) — shell verification at `7ad1f38`

- Harness label updates landed for the intentional changes; **48/48 existing cases pass**; `fix8` 4/5 (`ui_fix_dialog_shell` 2/3 — footer order expected FAIL until T8; modal-scoped Export lookup fixed); `gizmo_numeric` **7/7** (snap 10.4 → 10.0; T0 layout regression fixed in `68d17db` **confirmed**); `render_correctness_regression` **re-baselined** per D-UI-4 (viewport rect `780.03×709@248,58 → 788×696@240,75`, camera/scene identical, baseline sha `913d3005…`).
- Verdicts: **UI-T0 PASS** (pixel probes `#1C1F25` / `#2FB6A8` exact), **UI-T1 PASS** (panel 240.0 empty + populated), **UI-T2 PASS** (copy/chips; old copy absent), **UI-T3 PASS** (960×600 controls present, 30 px band, centre delta 0.0), **UI-T4 PASS** (busy card 3/3, `Cancel operation` 32 px, cancel 1.41 ms, `Cancelled. Scene unchanged.`); T8 preview 2/3 expected fail.
- Non-blocking observation: segmented `Move/Rotate/Scale` don't expose AccessKit selected/toggled state (harness validates via `gizmo_mode()`/status) — address in T9/T3 polish if cheap.

## Round 2 — @ux-designer → DONE (`b958322`) — shell visual review

- `docs/ui-fix/UX_SHELL_REVIEW.md` + 8 screenshots `docs/ui-fix/shots/shell-*.png` (empty, 960 empty, scene, selected, 960, busy, cancelled, error).
- Verdicts: **P0-1 PASS**, **P0-2 PASS**, **P0-3 PASS conditional** on the hover tooltip, **P0-4 PARTIAL** (zones pack left; Diagnostics not right-aligned), **P1-10 PASS** (progress card + cancel flow end-to-end), **P1-1 PASS (visual)**.
- Defects → Round 2: **SHELL-1** nav hover tooltip covers the toolbar (pre-existing `lib.rs:4925` `on_hover_text(navigation_preset.hint())` → remove; T7 adds the bottom-centre dismissible hint line), **SHELL-2** error banner overlaps top-right orientation pills (reserve right column), **SHELL-3** repair summary crowds Diagnostics / three-zone anchoring.
- P2 notes: onboarding eyebrow alignment, 440 px card at 960, faint spinner, small dismiss glyph, subtle separators, `+ Add ▾` palette not yet opened.
- Rulings: D-UI-1, 5, 6 honoured; D-UI-7 partially visually confirmed; D-UI-2/3 deferred to T7/T6.

## Coordinator rulings — D-UI (cont.)

- **D-UI-9 (engineer Round 2 split):** R2a = shell fixes (SHELL-1/2/3 + P0-4) + UI-T5 + UI-T6; R2b = UI-T7 + UI-T8; R2c = UI-T9 + UI-T10.
- **D-UI-10 (AccessKit segmented state):** tester's observation is non-blocking polish — add selected/toggled semantics to the Move/Rotate/Scale (and Flat/Smooth) segments in T9/T3 polish if cheap; not a blocking defect.
- R2a dispatched: @software-engineer — shell fixes + UI-T5 Properties + UI-T6 menus/Help/Keyboard shortcuts.

## Round 2a — @software-engineer → DONE (`2fb8005`, `c6ae8e0`, `481cd16`)

- **`2fb8005` shell fixes:** status bar three-zone anchoring (centre fixed 220 px, right fixed 270 px right-aligned, left flexible); viewport hover tooltip removed; error banner inset (right edge `viewport.right − 112`, below the orientation row).
- **`c6ae8e0` UI-T5 Properties:** 280 px fixed width; collapsible sections (Object, Transform, Snapping collapsed default, Colour); Position/Rotation/Scale rows with coloured axis chips + `DragValue` fields and ` mm`/`°` suffixes; exact accessible names `Position X (mm)`…`Scale Z`; `Lock proportions` in the Scale row; colour swatch + 6 preset swatches (`Colour #C0392B` …); empty-state copy `Nothing selected` / `Select an object in the viewport or list to edit its properties.` / `M Move · R Rotate · S Scale · Ctrl+D Duplicate`; inline validation messages; scrolls at 600 px height.
- **`481cd16` UI-T6 menus:** custom 220×24 px rows, right-aligned 11.5 px mono shortcut hints, exact order/separators, `Open Recent ▸` / `Settle ▸` submenus (Settle parent gated by the one-selection rule, disabled tooltips), Help = User guide / Keyboard shortcuts / Troubleshooting / Report an issue / About Fettle (links via OS browser, no shell interpolation), `About` → `About Fettle`; new `Dialog::KeyboardShortcuts` (17-row Shortcut/Action table, primary `Close`, Esc closes).
- Gates: fmt clean, clippy `-D warnings` clean, **218 tests passed**, license 87/87, layers OK. New tests: `ui_properties.rs` (5), `ui_menus.rs` (4), `ui_shell.rs` (6).
- Changes for tester/UX: Properties width 280 (viewport right edge moved); `Snapping` collapsed by default (expand before Snap mode/Snap step/Snap now — incl. `gizmo_numeric`); menu bar 28 px (toolbar/viewport top shift); Help `About` → `About Fettle`; new inline validation labels duplicate the status copy; new `Keyboard shortcuts` dialog; colour preset labels.
- Tester R3 + UX R3 dispatched (verify shell fixes + T5/T6 at `481cd16`).

## Round 3 — verification of shell fixes + T5 + T6

**@application-tester → DONE (`d6173c8`) — 54/56 pass.**
- **SHELL-1 PASS** (`ui_fix_shell_fixes` 6/6: no painted/AccessKit `Navigate:` tooltip on viewport hover at 1280 and 960). **SHELL-2 PASS** (banner right edge 891 vs `viewport.right − 112` = 889, Δ2 px = stroke; top below orientation row). **SHELL-3 PASS** (Diagnostics right edge 1272.219 vs 1272 expected at 1280; 952.219 at 960).
- **UI-T5 PASS** (`ui_fix_t5_properties` 6/6): empty copy, width 279 px, sections, collapsed `Snapping` default, 960×600 scroll wheel brings Colour/Hex into view.
- **UI-T6 FAIL 6/7** — new defect **UI-T6-D1 (P2)**: disabled `Settle ▸` parent never shows its `Select one object first.` tooltip (`on_hover_text` on a disabled response never fires → use `on_disabled_hover_text`). Help menu items exact, 17-row Keyboard shortcuts dialog opens/closes, `+ Add ▾` palette exact.
- T8 preview: `ui_fix_dialog_shell` 2/3 expected footer FAIL. Render re-baseline (D-UI-4): viewport `761×703@240,68`; scene/camera identical; 6/6. 48/48 existing pass.

**@ux-designer → DONE (`75f5a59`) — `UX_R3_REVIEW.md` + 15 `r3-*.png`.**
- PASS: SHELL-1, SHELL-2, SHELL-3/P0-4 (1280+960; long-name-at-960 not separately captured), T5 empty, T5 selected (P2: `mm`/`°` in row headers instead of per-field suffix), T6 menus, `+ Add ▾` palette; About dialog old (T8 scope). D-UI-3 URLs code-verified (`lib.rs:1301–1304`), D-UI-7 honoured visually.
- **R3-1 (P1) FAIL** inline validation: invalid field keeps teal focus border, no red border, no inline message under the field (only banner + pill).
- **R3-3 (P2)** Keyboard shortcuts shortcut column ~130 px too narrow (`Delete / Backspace` ~4 px from Action).
- R3-2 (Modify gating) **withdrawn on full-res re-check** — dimming correct, code gated at `lib.rs:3921–3952`.
- P2 notes: Add menu 160 px < 220 min; onboarding button tooltip overlaps chips; unchecked checkbox border low contrast.

## Coordinator rulings — D-UI (cont.)

- **D-UI-11:** R3-1, R3-3, UI-T6-D1 go into engineer R2b together with UI-T7 + UI-T8; cheap P2s optional (Add menu min width, checkbox contrast, per-field suffixes, onboarding tooltip).
- **R2b dispatched:** @software-engineer — fixes + UI-T7 (orientation kit) + UI-T8 (dialog shell, Preferences, About).

## Round 2b — @software-engineer → DONE (`a6a4b8e`, `d2464c3`, `ce62db0`)

- **`a6a4b8e` R3 fixes:** R3-1 inline validation (red 1.5 px field border + error text under the offending row, cleared on valid value/blur/selection change); R3-3 Keyboard shortcuts shortcut column widened; UI-T6-D1 disabled `Settle ▸` tooltip via `on_disabled_hover_text`; cheap P2s (Add menu min width etc.).
- **`d2464c3` UI-T7:** compass (96×96 top-right, six 24×24 targets with exact labels `View from right (+X)` … `View from bottom (−Z)`, tooltip `View orientation — click a face to snap the camera`), legend `Bed 200 × 200 mm · Grid 10 mm` + 50 mm scale bar, grid `#9FB3C8` α0.12/0.22 + bed accent α0.40/0.04 + axes α0.55, default pitch **0.32** rad, fit = bbox centre at **70%** of `min(w,h)` (Fit view/F6/F/MMB dbl-click), bottom-centre hint `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.` with `Dismiss navigation hint` button (session-only, hidden when modal open).
- **`ce62db0` UI-T8:** dialog shell for every `show_dialog` state (scrim, 16 px padding, 10 px radius, title 17 px, header separator, ScrollArea capped `min(520, 70%)`, two-col form grid, 32 px inputs, footer separator + right-aligned buttons secondary→primary, autofocus, Enter/Esc, inline field errors with red border + message + focus return); dialog widths per §9.1 (painted outer border = nominal + 2 px: ImportStl 482, Export/Cut/Simplify/Preferences/KeyboardShortcuts 522, Hollow/About/SaveChanges 482, Emboss/Lithophane/RepairReport 562); Preferences sections + `Reset to defaults` (status `Preferences reset to defaults.`); About = icon, `Fettle`, `Version 0.2.0 (commit <7hex>)` (build.rs `FETTLE_GIT_SHORT`, fallback `unknown`), tagline, description, `MIT License` link, `Copyright © 2026 Fettle contributors`, primary `Close`; Keyboard shortcuts dialog on the shared shell (footer outside the scroll body — Close click fixed).
- Gates: fmt/clippy clean, **230 tests passed**, license 90/90, layers OK. New `crates/app/tests/ui_t8.rs` (8), `crates/app/build.rs`.
- Tester deltas: pitch 0.32, 70% fit, new viewport geometry (compass/legend/scale/hint), dialog widths + footer labels (`Try deep repair (slower)` secondary left of `Close` on Repair report; Save changes order Cancel, Discard, Save), Preferences labels, About labels (old `Version 0.2.0` label replaced by `Version 0.2.0 (commit …)`), dialog inline error labels (duplicate copy also in status bar).
- **R4 dispatched:** @application-tester verify R3 fixes + T7 + T8 at `ce62db0`; @ux-designer visual review R4 (T7/T8 + fixes).

## Round 4 — verification of R3 fixes + T7 + T8 (code `ce62db0`)

**@application-tester → DONE (`ec18885`) — 58/59 pass.**
- **R3-1 FAIL (Properties side) — defect R3-1-PROPS (P1):** invalid Position X `"s"` + Enter: frame 0 paints red 1.5 px stroke + inline message rect under the field + status/banner, but on the next frame the inline error disappears (transient). Dialog side **PASS**: Hollow invalid `abc` → inline `Wall thickness must be a positive number.` under the field, dialog stays open; valid 2 closes and clears.
- **R3-3 PASS** (shortcut→action min gap 21.91 px, threshold 12). **UI-T6-D1 PASS** (`ui_fix_menus` 7/7; disabled Settle tooltip `Select one object first.` painted + AccessKit). **UI-T7 PASS** (`ui_fix_t7_viewport` 11/11: yaw 0.65 / pitch 0.32; compass bbox 96×96 at 12 px inset; six labels; pills absent; canonical clicks right/left/front/back/top/bottom hit the exact yaw/pitch; legend rect `[258,714..421,727]`, `50 mm` label, 160 px bar; hint rect bottom-centre, dismiss button, hidden while Preferences open, session-only; fit ratio 0.70049 at bbox centre; F6 preserves yaw/pitch). **UI-T8 PASS** (`ui_fix_t8_dialogs` 6/6: painted widths exact; footer orders; Preferences reset flow; About labels + `Version 0.2.0 (commit 80ae5ff)`; Enter/Esc; Keyboard shortcuts Close click). `ui_fix_dialog_shell` **3/3 PASS** (Export 522, Cancel left of Export).
- Render re-baseline for T7 camera/framing only (pitch 0.42→0.32, distance 326.4807→160.1386; crop sha `4f0d6e41…`); 6/6.

**@ux-designer → DONE (`80ae5ff`) — `UX_R4_REVIEW.md` + 17 `r4-*.png`.** (R4b: review written + committed.)
- PASS: T7 compass/grid/bed/legend/scale/hint behaviour, R3-3, UI-T6-D1, T8 Preferences content + focus ring, About content, 960 layout (except collision).
- **T8-D1 (P1):** dialogs don't shrink-wrap — fixed-height cards leave large dead space below the footer (Preferences ≈528 tall / ≈200 blank; Keyboard shortcuts ≈664 / ≈120; About ≈600).
- **T7-D1 (P1):** nav hint collides with bottom-left legend/scale — at 960 the pill covers the scale bar and `50 mm` label; at 1280 legend and hint abut (x≈428–483, y≈731).
- **R3-1 (P1) still FAIL in capture** (teal focus border, no inline message) — matches tester's transient finding.
- Remaining dialogs (Export/Simplify/Cut/Hollow/Emboss/Lithophane/Import STL/Repair report/Save changes) not yet photographed — deferred to the final UX pass (they change with the T8-D1 fix).

## Coordinator rulings — D-UI (cont.)

- **D-UI-12:** engineer Round 2c = fixes R3-1-PROPS + T8-D1 + T7-D1, then **UI-T9** (selection feedback + gizmo, UX_SPEC §10) and **UI-T10** (Simplify two-tab dialog, §11). D-UI-10 (AccessKit selected state on segments) optional if cheap.
- **R2c dispatched:** @software-engineer — fixes + UI-T9 + UI-T10.

## Round 2c — @software-engineer → DONE (`95627ed`, `6cfb473`)

- **`95627ed` fixes:** R3-1-PROPS — invalid Transform fields latch the red 1.5 px stroke + inline error across frames, clear only on valid commit / selection change; T8-D1 — all dialog cards shrink-wrap content (body ScrollArea auto-shrinks up to cap `min(520, 70% window height)`, scrolls beyond; footers stay fixed); T7-D1 — nav hint sits in the free span right of the legend/scale stack at 1280 (centred there) and stacks 12 px above it at 960.
- **`6cfb473` UI-T9 + UI-T10:** selection keeps base colour/shading; 2.5 px accent rim (+ ≤8 % tint), hover 1.5 px `#E7EAF0` 60 %; objects rows 28 px with `accent.soft` bg + 3 px accent bar + `body_strong` name, primary badge = amber pill; viewport selection chip `{name} — selected · primary · {bbox}` / `{n} selected · primary: {name} · {bbox}` (old bottom-left bbox text gone); gizmo axis colours `#E5534B`/`#57B85C`/`#4A8FE7`, 44 px arrows/cones, 10×10 scale cubes, 58 px ring, 14 px hit radius, 12 px centre handle, 11 px halo `X/Y/Z` letters; Simplify dialog = two-tab `Keep ratio` / `Set target`, `Current: {n} triangles`, only active controls (`Ratio (%)` + slider + `%` field | `Target triangles` + `≈ {pct}% of current` + `{current} → {target} triangles`), inline error `Ratio must be a number between 1 and 99.` / unchanged target copy, hint line unchanged, `Cancel` / `Simplify`.
- Gates: fmt/clippy clean, **235 tests passed**, license 91/91, layers OK. New `crates/app/tests/ui_t9_t10.rs` (3); `ui_properties` 5, `ui_t8` 9, `ui_viewport` 5.
- **R5 dispatched:** @application-tester verify R3-1-PROPS + T8-D1 + T7-D1 + T9 + T10 at `6cfb473` (full suite); @ux-designer final visual review R5 (all remaining dialogs, selection/gizmo, Simplify, fixes).

## Round 5 — final verification (code `6cfb473`)

**@application-tester → DONE (`4fcdc47`) — 64/64 harness cases; R5-1 measured.**
- **R3-1-PROPS PASS** (frames 0–3 all show inline msg rect + red 1.5 px stroke; clears on valid 12). **T8-D1 PASS** (Preferences 600→335 px, About 600→295, Keyboard shortcuts 670→552, footer gap 13–17 px; tall dialog at 960×480 scrolls to bottom row above fixed footer). **T7-D1 PASS** (1280 gap 95.1 px, 960 stacked with 8.0 px vertical gap).
- **UI-T9 FAIL — R5-1 (P1):** pixel probe of `r5-t9-unselected.png` vs `r5-t9-selected.png`: 3,584 / 4,229 (84.8 %) changed interior pixels become saturated teal (58,175,165)/(55,172,161) from base (128,135,147)/(103,109,119). Passing parts 7/7 (chip, list row, rim stroke, checkbox…).
- **UI-T10 PASS 8/8** (tabs, active controls only, two-way 75 %→80 / 25→thumb 0.2449, `≈ 50% of current`, `12 → 6 triangles`, both error copies inline + focus, Esc `Cancelled. Scene unchanged.`, Enter submits → honest volume-limit result).
- Earlier tickets 48/48 + fix8/fix9 11/11. Render re-baseline for T7-D1 hint move only (scene identical; viewport unchanged; crop sha `bb6aa57d…`).

**@ux-designer → DONE (`925dafe`, `5b405f6`) — `UX_R5_REVIEW.md` + 23 `r5-*.png`.** **Open P0/P1: 1 — R5-1.** New P2s: **R5-2** Ctrl+E shortcut doesn't open Export (menu item works; Ctrl+D→Ctrl+N `Save changes?` path also didn't show — possible shared Ctrl handler issue); Simplify body shows a white scrollbar line when content fits; compass triad small (~25–30 px in 96 px frame); onboarding card 428 px in a 440 px viewport at 960; `mm`/`°` still in row headers; Esc fall-through can clear selection after closing UI.

## Coordinator rulings — D-UI (cont.)

- **D-UI-13:** engineer Round 2d = **R5-1** (selection rim/tint over preserved base shading — hard P1), **R5-2** (Ctrl shortcut handler; hypothesis: `handle_shortcuts` early-returns on `ctx.egui_wants_keyboard_input()` at `lib.rs:3809` while a clicked widget holds keyboard focus, blocking Ctrl+E/D/N — the guard must yield only for real text-edit focus), Simplify scrollbar P2, and cheap P2s (compass triad ≈64 px, onboarding card clamp at narrow widths). Then tester R6 pixel probe + UX spot-check R6.
- **R2d dispatched:** @software-engineer — R5-1, R5-2, P2 polish.

## Round 2d — @software-engineer → DONE (`a17043a`) (run interrupted once by a host session cut; WIP recovered and finished)

- **R5-1:** selection tint removed from the viewport fragment shader; selection now painted as a screen-space **2.5 px `accent` silhouette hull rim** (+ 4.5 px dark outer contrast) after the viewport image, before chip/gizmo/primary dot; hover 1.5 px `#E7EAF0` 60 % hull outline; multi-select rims every selected object; interior pixels unchanged (headless samples match unselected base exactly).
- **R5-2:** `handle_shortcuts` guard changed from `ctx.egui_wants_keyboard_input()` to `ctx.text_edit_focused()` — Ctrl+E/D/N work after clicking a row/toolbar/viewport; text-field typing still blocks shortcuts. New kittest `ctrl_shortcuts_fire_after_clicking_row_and_toolbar`.
- **P2s:** dialog scrollbars only on overflow with surface-coloured thumb (white line gone; `floating` kept true after a fixed-width-panel regression was caught and reverted); compass triad ~64 px span in the 96 px frame, labels 13 px with halo; onboarding card 408 px at 960 (was 424), centred; Esc dismissing a menu no longer clears selection (`esc_closes_menu_without_clearing_selection`). Not done (optional): per-field `mm`/`°` suffixes; multi-select status wording.
- Gates: fmt/clippy clean, **239 tests passed** (111 app; ui_t9_t10 6/6), license 91/91, layers OK. No label text changes.
- **R6 dispatched:** @application-tester (independent pixel probe + R5-2 shortcut checks + full suite at `a17043a`); @ux-designer spot-check R6.

## Round 6 — final verification of R2d (code `a17043a`)

**@ux-designer → DONE (`b10faa7`) — `UX_R6_REVIEW.md` + 9 `r6-*.png`. Open P0/P1: 0.**
- R5-1 fixed: selected box keeps `#B8C2D4` grey-blue with a teal silhouette rim + amber primary dot; multi-select rims both objects; R5-2 Ctrl+E opens Export; P2s verified (no scrollbar line on Simplify, larger compass triad, onboarding card at 960).

**@application-tester → DONE (`f06092b`) — 66/66 cases, 435/435 checks.**
- **R5-1 PASS** — independent PIL probe of real 1280×800 captures (`r6_pixels/`): selected interior changed **0 / 25,043** samples (0.0 %), multi **0 / 23,309**; interior colours byte-identical before/after; accent `(47,182,168)` 1,497 px selected / 2,829 px multi; vertical run median 2 px. (R5 defect at `6cfb473`: 3,584 / 4,229 = 84.8 % teal.)
- **R5-2 PASS** (`ui_fix_r5_2_shortcuts` 4/4): click row → Ctrl+E → Export dialog; click toolbar Fit view → Ctrl+D duplicates; Ctrl+N dirty → `Save changes?` (Cancel/Discard/Save); focus in `Position X (mm)` blocks Ctrl+D/E/N.
- **P2s PASS** (`ui_fix_p2_polish` 4/4): Simplify scrollbar absent when content fits; compass triad span 65.07 px; onboarding card 409 px at 960 centred (centre err 0.0); Esc on open menu preserves selection.
- Regression: all earlier cases green in the 66-case run. Render re-baseline (compass triad enlargement only): scene identical; crop sha `deaa0ee6…`.

## Close-out — @ux-designer → DONE (`3c8c0b8`)

- `docs/ux-review/UI_REVIEW.md` +49 lines: resolution note per P0/P1 finding (ticket, commit, verification), deferred P2s marked; `CHANGELOG.md` [Unreleased] bullets; `docs/user-guide.md` +76/−33 to match the shipped UI; check_docs 27/27, links clean.
- Transparency residuals: Import STL, Repair report, `Save changes?` and Export empty-filename error not UX-photographed (shared T8 shell verified via other dialogs + harness); optional P2s (per-field suffixes, multi-select status wording) deferred.

## Phase status

**UI-1 CLOSED — PASS. Open P0/P1: 0.** Final coordinator gate on the close-out tree (code `a17043a`): fmt clean, clippy clean, 239 tests, license 91/91, layers OK, docs 27/27, harness 66/66 (see `docs/ui-fix/STATUS.md`).
