# UI-1 Round 6 Spot-Check — R5-1 rim fix, R5-2 Ctrl shortcuts, P2 polish

**Reviewer:** @ux-designer · **Round:** 6 (spot-check) · **Reviewed code:** HEAD `32df1e7` / code `a17043a` (`fix(app): R5-1 selection rim overlay keeps base material; R5-2 Ctrl shortcuts after click; P2 polish`) · **Binary:** rebuilt `cargo build --release -p fettle-app` at 07:28 before capture (`target/release/fettle-app` mtime 07:28:18, after build) · **Desktop:** XFCE virtual desktop display `:20` (1440×900), window-only captures. Capture artefact (black patch bottom-centre at 1280×800) ignored where present.

**Screenshots (`docs/ui-fix/shots/`):** [`r6-t9-unselected.png`](shots/r6-t9-unselected.png), [`r6-t9-selected.png`](shots/r6-t9-selected.png), [`r6-t9-multi.png`](shots/r6-t9-multi.png), [`r6-t9-960.png`](shots/r6-t9-960.png), [`r6-ctrle.png`](shots/r6-ctrle.png), [`r6-t10-keep.png`](shots/r6-t10-keep.png), [`r6-compass.png`](shots/r6-compass.png), [`r6-t7-empty.png`](shots/r6-t7-empty.png), [`r6-onboarding-960.png`](shots/r6-onboarding-960.png).

---

## 1. Verdicts

| Item | Verdict | Evidence |
|---|---|---|
| **R5-1 — selection keeps base material colour** | **PASS** | `r6-t9-unselected.png` vs `r6-t9-selected.png`: the box keeps its grey-blue `#B8C2D4` shaded material (same as the unselected scene and the cylinder) with a clean **teal silhouette rim** around the silhouette and a small amber primary dot at the top-right; no saturated teal fill, no orange fill. `r6-t9-multi.png`: both box and cylinder keep their base grey-blue shading, both get teal rims; chip **`2 selected · primary: box · 30 × 30 × 30 mm`**; both list rows tinted with 3 px accent bars; Properties `Selected: 2 objects` / `Primary: box`; status `Selected 2 objects ("box", "cylinder"). Subtract: "box" − "cylinder".` Selected-state Properties still shows `Hex colour #B8C2D4`. |
| **Selection chip + list row (re-check)** | **PASS** | `r6-t9-selected.png` / `r6-ctrle.png`: chip **`box — selected · primary · 30 × 30 × 30 mm`** top-left, unobstructed; Objects row `box` has teal tint, 3 px accent bar, bold name, amber outlined `primary` pill, checked visibility; `cylinder` row normal; Move gizmo X/Y/Z arrows + labels and centre handle visible over the preserved shading. |
| **960×600 selected** | **PASS** | `r6-t9-960.png`: toolbar one row; Objects 240 + Properties 280 + 440 px viewport; selected box grey-blue with teal rim; chip fits; compass top-right; legend + `50 mm` scale bottom-left with nav hint stacked above (clear gaps); status right-aligned; Properties scrolls. |
| **R5-2 — Ctrl+E opens Export** | **PASS (with capture note)** | `r6-ctrle.png`: clicking the box in the viewport (status `Selected "box".`, window active) and sending Ctrl+E opens the **Export** dialog: `File name` `model.stl` focused with 2 px accent ring, `Format` STL/OBJ/3MF, `Units` mm/cm/in, `Scope` Selection/All visible, footer `Cancel` secondary left + `Export` primary accent right, card shrink-wrapped, title separator and grid clean. **Note for test harness:** in this session `xdotool key ctrl+e` (instant chord) did not register twice, while explicit `keydown ctrl; sleep 0.15; key e; keyup ctrl` worked first try and also drives `Ctrl+A` multi-select; the app shortcut itself is functional, the chord timing/focus in xdotool is the variable. |
| **P2 — Simplify white scrollbar line** | **PASS** | `r6-t10-keep.png`: Keep ratio dialog (Current: 12 triangles, Ratio 50%, slider, hint, Cancel/Simplify) has a clean right edge with **no bright white scrollbar line**; card shrink-wrapped and centered. |
| **P2 — compass triad size/readability** | **PASS** | `r6-compass.png` (2× crop of `r6-t7-empty.png`): triad now spans ~60–64 px inside the 96×96 rounded scrim; thick coloured axes and 11 px labels `Z` blue top, `Y` green upper-right, `X` red lower-right, origin dot; reads comfortably at 1280 and 960; old `+X/+Y/+Z` pills remain gone. |
| **P2 — onboarding card at 960×600 margins** | **PASS** | `r6-onboarding-960.png` / `r6-t7-empty.png`: at 960×600 the onboarding card is inset with clear side margins inside the 440 px viewport (no longer edge-to-edge); centered title/subhead/Import button/chips/footer all fit, masked grid, compass, legend + 50 mm scale, stacked hint and status bar all clear. |
| **P2 — Esc closing a menu leaves selection intact** | **NOT EXERCISED** | Not tested in this pass; no claim. (Prior R5 observation of Escape fall-through remains for tester if needed.) |

---

## 2. New defects

**None found in the states captured this pass.** No P0 or P1 regressions in R5-1 selection rendering, R5-2 Export shortcut, Simplify Keep ratio, compass, onboarding 960, or 960 selected layout.

P2 residuals / notes (non-blocking): synthetic instant `xdotool` Ctrl chord timing (use held keydown or harness-level key events; not an app defect based on held-key result); T8 dialogs Import STL, Repair report, Export empty-name error and `Save changes?` remain unverified from R5 (not recaptured); Escape-on-menu selection preservation left for tester/harness; Properties row-header units vs per-field suffix remain as earlier polish.

---

## 3. Closing verdict

**Open P0/P1: 0** — R5-1 is fixed (base `#B8C2D4` preserved with teal silhouette rim on selected/multi-select/960); R5-2 Ctrl+E opens Export with a held chord; Simplify scrollbar, compass triad and 960 onboarding P2s are fixed. UI-1 visual P0/P1 findings are closed in the areas reviewed; remaining unverified items are the three T8 dialogs/sheet noted above, not open visual defects.
