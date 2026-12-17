# Phase 3.1 — UX delta (`docs/phase3/ux.md`)

Scope: navigation spec (§2 line 15), diagnostics copy (§2 lines 14/16, §4), `Preferences` dialog (§3/§5), acceptance checks 29–40 (§7), plus minimal edits to existing checks that referenced the old navigation/fps text. Everything else in `docs/phase3/ux.md` is unchanged; check numbering 1–28 intact; `ux.md` is now 176 lines (was 147).

## Change table

| Section / old line → new line | Before → after |
|---|---|
| §2 item 5, status bar (L14 → L14) | Diagnostics `{fps} fps \| {tris:,} tris \| {objects} objects`, tooltip `Renderer: {adapter}` → idle `idle \| {tris:,} tris \| {n} objects` + active `{fps} fps · {ms:.1} ms \| {tris:,} tris \| {n} objects` (500 ms idle rule, ≤30 intervals, dt ≤ 250 ms, thousands separators), tooltip `Renderer: {adapter} ({backend})`. |
| §2 item 6, central viewport (L15 → L15–L24) | "drag = orbit, middle/right-drag or Shift+drag = pan, wheel = zoom, click = select…" → Fusion 360 (default) scheme: LMB select / gizmo / rubber-band box select (never camera), RMB drag orbit (Z-up turntable, ±89° pitch clamp), RMB click does nothing, MMB drag zoom, wheel zoom-to-cursor, Shift+RMB / Shift+MMB drag pan, Shift+MMB click set pivot, F6 / double-click MMB / F / `Fit view` fit-all-visible; presets table (`Fusion 360`, `Blender`, `SolidWorks`) + three exact hover hints. |
| §2 empty state (L16 → L26) | Diagnostics `0 fps \| 0 tris \| 0 objects` → `idle \| 0 tris \| 0 objects` (switches to `{fps} fps · {ms:.1} ms \| …` while rendering). |
| §2 menu table, Edit (L26 → L36) | Items `Undo, Redo, Duplicate, Delete` → adds `Preferences…` at the end; always enabled, opens Preferences dialog. |
| §2 shortcuts (L32 → L42) | `F fit view` → `F or F6 fit view (also double-click MMB)`. |
| §3 new bullet after Settle (inserted; new L64–L69) | New **Preferences…** dialog: title `Preferences`, combo `Navigation preset`, items `Fusion 360`/`Blender`/`SolidWorks`, three exact hint lines, note `Applies immediately.`, button `Close` (Esc closes), no OK/Cancel, persisted to `settings.json`, silent Fusion 360 fallback on missing/corrupt file, viewport hover hint updates. |
| §4 Right (Diagnostics) (L64 → L79) | Old rolling-average `{fps} fps \| …` → idle/active formats as above with definitions and example `60 fps · 16.7 ms \| 24,320 tris \| 2 objects`; tooltip `Renderer: {adapter} ({backend})`; progress/cancel copy unchanged. |
| §5 AccessKit table (L71–L88 → L89–L104) | Menu bar/menus row adds `Preferences…`; Viewport row notes active-preset hover hint; new `Preferences dialog` row. |
| §7 existing checks | Check 3 adds `Preferences…`; check 25 diagnostics regex updated to active `^\d+ fps · \d+\.\d ms \| [\d,]+ tris \| \d+ objects$` + idle `^idle \| [\d,]+ tris \| \d+ objects$`; check numbering 1–28 unchanged. |
| §7 new checks 29–40 (new L161–L172) | Adopted plan §2.5 with final exact copy: 29 LMB never moves camera/box select; 30 default Fusion 360 + Preferences labels + hint; 31 RMB orbit axes; 32 ±89° clamp; 33 stable pivot; 34 MMB zoom; 35 wheel cursor-anchored; 36 Shift+RMB / Shift+MMB pan; 37 Shift+MMB click pivot; 38 fit (F6 / double-click MMB / F / toolbar); 39 preset switch + hint + `settings.json` persistence + corrupt fallback; 40 regression + Diagnostics readout + tooltip + hover hint. |

## NEW exact strings (UX-owned)

- Dialog title: `Preferences`
- Combo label: `Navigation preset`
- Combo option names: `Fusion 360` · `Blender` · `SolidWorks` (default `Fusion 360`)
- Note: `Applies immediately.`
- Button: `Close` (primary; Esc also closes)
- Menu item: `Preferences…` (end of `Edit`, after `Delete`)
- Preset hint lines (exact):
  - `Fusion 360`: `Orbit: right-drag · Pan: Shift + right-drag or Shift + middle-drag · Zoom: wheel or middle-drag · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
  - `Blender`: `Orbit: middle-drag · Pan: Shift + middle-drag · Zoom: Ctrl + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
  - `SolidWorks`: `Orbit: middle-drag · Pan: Ctrl + middle-drag · Zoom: Shift + middle-drag or wheel · Select: left-click, drag = box select · Fit: F6, F, or double-click middle.`
- Viewport hover hints (exact):
  - `Fusion 360`: `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.`
  - `Blender`: `Navigate: MMB orbit · Shift+MMB pan · Ctrl+MMB zoom · wheel zoom · F6 fit.`
  - `SolidWorks`: `Navigate: MMB orbit · Ctrl+MMB pan · Shift+MMB zoom · wheel zoom · F6 fit.`
- Diagnostics formats: idle `idle | {tris:,} tris | {n} objects`; active `{fps} fps · {ms:.1} ms | {tris:,} tris | {n} objects` (e.g. `60 fps · 16.7 ms | 24,320 tris | 2 objects`; empty state `idle | 0 tris | 0 objects`).
- Diagnostics hover tooltip: `Renderer: {adapter} ({backend})`
- Settings file: `~/.config/fettle/settings.json` (or `$XDG_CONFIG_HOME/fettle/settings.json`), key `navigation_preset` with values `fusion` / `blender` / `solidworks`; user-visible wording: "remembered between sessions".

## Divergences from plan provisional copy (and why)

1. **Preset hints** — plan §2.1.1 provisional example listed `Orbit: right-drag · Pan: Shift + right-drag · Zoom: wheel or middle-drag · Fit: F6 or double-click middle · Select: left-click, drag = box select.` Final copy names all shipped Fusion gestures (`Shift + right-drag or Shift + middle-drag`, `wheel or middle-drag`, `F6, F, or double-click middle`) and uses the same sentence shape for all three presets so the hint line is complete for each preset. "middle-drag" is used in the long hint for readability; the compact hover hints use `MMB`.
2. **`F6` vs `F` and double-click MMB** — plan table includes `F6 / 2×MMB / F / toolbar`; hints spell out `F6, F, or double-click middle` so the keyboard and mouse alternatives are discoverable.
3. **Diagnostics placeholders** — literal formats follow D3/coordinator copy (`idle | {tris} tris | {n} objects`, `{fps} fps · {ms:.1} ms | {tris} tris | {n} objects`); `{tris:,}` in ux.md records the existing thousands-separator convention, and check 40 allows the comma in regex.
4. **`Fit` hover hint** — Fusion/Blender hover hints are the coordinator's exact strings; SolidWorks hover hint is synthesized from the plan's provisional SolidWorks row (wheel zoom + F6 fit).

## Research dependency

At the time of writing, `docs/phase3-fix1/research.md` is still the `IN PROGRESS` skeleton (Part 1 preset table rows all `TBD`). The `Blender` and `SolidWorks` rows in §2, their hint lines, the SolidWorks hover hint, and check 39 use the **plan §2.1 provisional rows** (per D2). The `Fusion 360` row follows D1 (owner scheme) regardless. If research.md's authoritative preset table differs when it lands, the three Blender/SolidWorks cells (Orbit / Pan / Drag zoom / Wheel / Fit), the corresponding hint lines and hover hint, and check 39 will be updated before Round 2 scoring. `Fusion 360 (stock)` is recorded as a future preset and is not shipped (D1).


## Sync — research.md landed (authoritative preset table)

- Checked `docs/phase3-fix1/research.md` (Verified 2026-12-17): Blender (`MMB` orbit, `Shift+MMB` pan, `Ctrl+MMB` drag-zoom, wheel = zoom) and SolidWorks (`MMB` orbit, `Ctrl+MMB` pan, `Shift+MMB` drag-zoom, wheel = zoom to pointer) rows, hint lines, hover hints and check 39 bindings all match our §2 table — no binding/orientation changes needed.
- Added the §2 footnote documenting the divergences: vendor docs say Blender wheel zoom is view-centre and SolidWorks Shift+MMB drag-zoom is about screen centre, while Fettle applies universal cursor-anchored zoom in every preset; Blender `Home`/`NumpadPeriod` fit + `Alt+MMB` pivot, `Fusion 360 (stock)`, and SolidWorks `Spacebar` View Selector / `View ▸ Zoom to Area` are future extras, not shipped (D1/D2/D7).
- Fusion 360 footer/owner row unchanged per D1; the research dependency note above is now closed by this sync.

## Sync — Round 2 review note (AccessKit wording)

- `Navigation preset` in `Preferences` is a labelled dropdown (label + menu button showing the current value; options `Fusion 360`, `Blender`, `SolidWorks`), not a literal egui ComboBox role. The ux.md "combo" wording is read as a labelled value selector requiring exact label/option strings, immediate apply, hint update and Close/Esc; all verified in Round 2 (`ux-review.md` checks 30, 39) — **accepted, labels/interaction match**, no app change requested.
