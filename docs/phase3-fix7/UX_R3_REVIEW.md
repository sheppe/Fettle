# Phase 3.8 (phase3-fix7) — UX R3 re-review: canonical owner flow after the card-layer fix

**Reviewer:** @ux-designer · **Ticket:** DR-T4 · **Code:** `c0cdb1f` (`fix(app): keep busy card layer above the report modal every frame (R2-F1/F-0)`, `crates/app/src/lib.rs` only; docs HEAD at review `cf2014d` — `7eaa947`/`cf2014d` are the tester's R3 docs/artefacts only) · **Binary:** `target/release/fettle-app` rebuilt 2026-12-24 15:45:56 MST, sha256 `efaf3bb7930a678f5994dcdb2d642c21a67106571538fd2f191012aa12e575a4` (matches tester's `efaf3bb7…`) · **Owner fixture:** scratch `.fettle` wrapping `owlbear_cub.stl` (1,599,871 tris, never committed) · **Desktop:** virtual display `:20` (XFCE 1440×900; Fettle window 1280×800; `desk.sh`; `env -u WAYLAND_DISPLAY`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + `docs/phase3/ux.md` §16 (checks 67–72), as corrected in R2.

**Method.** Fresh `fettle-app --open owlbear_cub.fettle` from scratch (no Import dialog first, no prior busy card — the canonical card-first ordering that failed in R2). Real pointer clicks via `xdotool` on `:20` (0.1 s hover before each click), captures with ImageMagick `import`, 30 fps `ffmpeg` x11grab recordings for the deep runs, and pixel measurements with PIL. Three sequential deep-repair interactions on the same report dialog: cancel in round 1, cancel in round 2, and a full run to completion. Additional fresh launches of the same owner project re-ran the flow (toolbar `Repair` and `Modify ▸ Repair`) for the `Close` + re-entrancy + repeat checks. Dialog-first ordering was spot-checked with the 49,154-tri `gridsliver` fixture (synchronous Repair → report dialog before any busy card).

---

## Verdict summary

| Check | Verdict | One-line reason |
|---|---|---|
| **67** Repair/DeepRepair busy-card control + copy | **PASS** | Toolbar and `Modify ▸ Repair` entries show `Repairing… {elapsed} s` + 112×32 `Cancel operation`. On the canonical owner flow the `Deep repairing… {round}/5 rounds · {elapsed:.1} s` card is opaque and visible **above** the report dialog, `Cancel operation` is clickable with a real pointer, retry is disabled, status bar has no busy text/Cancel. |
| **68** Cancel deep repair mid-run | **PASS** | Real pointer Cancel in round 1 (2.22 s) and round 2 (12.56 s): card gone in ≤ 0.12 s (≤ 1 frame at 30 fps), status exactly `Cancelled. Scene unchanged.`, dialog preserved pixel-identical with retry re-enabled, scene/selection/undo unchanged, no stale result after ~2 min / ~100 s, `Try deep repair (slower)` still available. |
| **71** Deep-repair progress honesty | **PASS** | Bar = `(round−1)/5`: round 1 = 0/352 px, round 2 = 70/352 px = 19.9 % (video 68 px = 19.3 %), round 3 = 139/352 px = 39.5 % (video 138 px = 39.2 %); never full while busy (max 39.2 % over the whole run); no `%` text; card closes into the report; success and failing reports honest. |
| **72** Modal busy re-entrancy guard | **PASS** | Retry disabled while busy and a click on it does nothing (single worker completes); `Close` closes only the dialog — card stays visible with live elapsed and Cancel still cancels to `Cancelled. Scene unchanged.`; after cancel, Repair repeats cleanly and the dialog returns with retry enabled. |
| **R2-F1 (P1)** | **CLOSED** | The busy card layer is now above the report modal in the canonical card-first ordering; verified visually and by real pointer clicks on the owner flow. |

**Bottom line:** the one blocker from R2 is fixed. Checks 67, 68, 71 and 72 now PASS on the owner's own flow with a real mouse, not only via the harness. No new P0/P1/P2 findings; one non-blocking automation observation below.

---

## R2-F1 closure — evidence

- **Ordering is real (no Import dialog first):** app launched with `--open owlbear_cub.fettle`; the first busy card of the session was shown by the toolbar `Repair` (later re-verified via `Modify ▸ Repair`), and the report dialog was created afterwards (`r3-67-repair-busy-toolbar.png`, `r3-67-menu-repair-busy.png`, `r3-67-repair-report-failing.png`). This is the exact ordering that hid the card in R2.
- **Card is painted above and opaque:** after clicking `Try deep repair (slower)`, the card sits over the dialog title/Before lines. Pixel check of the card interior (450–670 × 82–131): every one of the 3,960 px differs from the underlying dialog background (`(28,31,37)` under, `(20,24,33)` card fill) — no title/Before text bleeds through; card text `(231,234,240)` and border are at full brightness, not dimmed (`r3-67-deep-card-over-dialog-round1.png`, `r3-68-…`, `r3-71-…`).
- **Cancel is clickable above the dialog:** real pointer clicks at the card's `Cancel operation` rectangle (window `685..796 × 92..123` = **112×32 px**, accent 1 px border) work while the dialog is open: in round 1 (click at 2.22 s) and in round 2 (click at 12.56 s) the card disappeared within ≤ 0.12 s; 30 fps video shows the card present on the frame before and gone on the next frame (≤ 1 frame = 33 ms).
- **Dialog retry is disabled while busy:** dialog diff vs pre-deep is confined to the retry button bbox `(652,686)–(807,717)` (959 changed px): fill/text go from enabled `(191,195,201)` to disabled `(77,83,94)`; `Close` stays enabled (teal fill unchanged). A real click on the disabled retry at 2.12 s starts no second worker — the card keeps its single `1/5 rounds` counter and the run/cancel continues normally (`r3-72-retry-disabled-busy.png`).
- **Status bar clean:** during deep busy the left status text is content-identical to the previous report line (same glyph mask, pixel correlation 0.9999; slightly dimmer under the modal backdrop), with no busy text and no Cancel control. Right side keeps `idle | 1,599,871 tris | 1 objects` (during-busy frame stats vary).

---

## Check-by-check detail

### Check 67 — Repair/DeepRepair busy card control + copy — **PASS**

- **Toolbar `Repair` (owner):** `Repairing… 0.8 s`, indeterminate highlight band (no percent), `Cancel operation` 112×32 px accent-bordered button; no `Cancel unavailable`; status bar left keeps `Selected "owlbear_cub".` (`r3-67-repair-busy-toolbar.png`).
- **`Modify ▸ Repair` menu entry:** same card (`Repairing…`, 1.46 s capture) and same report dialog (`r3-67-menu-repair-busy.png`, `r3-67-menu-repair-report.png`; the toolbar entry's busy card is also captured in `r3-67-repair-busy-toolbar.png`).
- **Report dialog after normal Repair:** `Repair report — "owlbear_cub"`, `Result: Could not repair — 7 found, 6 fixed, 1 remaining. Mesh is NOT watertight.`, buttons `Try deep repair (slower)` (enabled) + `Close` (`r3-67-repair-report-failing.png`).
- **Deep repair from the report dialog (canonical card-first flow):** card visible above the dialog — `Deep repairing… 1/5 rounds · 0.8 s` at 1.5 s, `… 2/5 rounds · 11.7 s`, `… 3/5 rounds · 18.8 s`; bar + 112×32 `Cancel operation`; retry disabled; status bar clean (`r3-67-deep-card-over-dialog-round1.png`, `r3-71-deep-card-over-dialog-round2.png`, `r3-71-deep-card-over-dialog-round3.png`).
- **`Deep repairing…` copy:** pinned format `Deep repairing… {round}/5 rounds · {elapsed:.1} s`, no `%` anywhere in the deep card (the only percent copy seen in R2 was Import's `Importing… 100%`, unchanged this round).
- **Card closes into the report on completion:** after the full deep run the card is gone and the same dialog re-renders with the success report (`r3-71-deep-success-report-top.png`, `r3-71-deep-success-report-result.png`).

### Check 68 — Cancel deep repair mid-run — **PASS**

- **Round 1 cancel (real pointer at 2.22 s):** card gone by +0.10 s (video: last card frame → next frame without card, ≤ 33 ms); status bar left exactly `Cancelled. Scene unchanged.`; report dialog pixel-identical to its pre-deep state (0 changed px in the dialog region and 0 changed px above the status bar vs pre-deep; retry re-enabled, same report text); viewport/properties/objects/toolbar/selection/undo-redo pixel-identical; no stale result when re-checked ~2 min later (pixel-identical to the +1.4 s state) (`r3-68-cancel-round1-dialog-preserved.png`, `r3-68-stale-check.png`).
- **Round 2 cancel (real pointer at 12.56 s, after round 2 began at ~11.3 s):** card gone by +0.12 s; dialog preserved pixel-identical (0 changed above-status px vs pre-run); status `Cancelled. Scene unchanged.`; no stale result ~100 s later (pixel-identical to pre-run); `Try deep repair (slower)` still available and enabled (`r3-68-cancel-round2-dialog-preserved.png`).
- **Retry after cancel:** clicking `Try deep repair (slower)` again starts a fresh run; a third run was allowed to complete and produced the honest success report (see check 71), so the retry path still offers `Try deep repair (slower)` where it should.

### Check 71 — Deep-repair progress honesty — **PASS**

- **Bar = completed rounds / 5** (352 px inner track):
  - round 1: 0 px fill (0.0 %) — `r3-67-deep-card-over-dialog-round1.png`;
  - round 2: 70 px fill = **19.9 %** (`(2−1)/5`; 30 fps video 68 px = 19.3 %) — `r3-71-deep-card-over-dialog-round2.png`;
  - round 3: 139 px fill = **39.5 %** (`(3−1)/5`; video 138 px = 39.2 %) — `r3-71-deep-card-over-dialog-round3.png`;
  - maximum fill on any busy frame of the full run = 138/352 px = **39.2 %**; zero frames above 200 px; the bar never nears full while busy. (Completion empties the card by removing it, not by filling the bar.)
- **No `%` text, pinned round text:** `Deep repairing… 2/5 rounds · 11.7 s`, `… 3/5 rounds · 18.8 s`; elapsed ticks ~0.1 s; spinner animates.
- **Success report (owner deep, 3 rounds, ~35 s in this capture; 1,600,010 tris):**
  - `Before: 1,599,871 tris, not watertight, volume 4,378.1 mm³` / `After: 1,600,010 tris, watertight, volume 4,378.1 mm³`;
  - `Found 115 open holes…` / `Fixed: closed 115 open holes during deep repair.`, `Fixed: reoriented 64 faces.`, `Fixed: removed 4 duplicate faces.`, `Fixed: removed 1 degenerate triangle.`, `Fixed: resolved 13 non-manifold edges (removed 19 fin/excess triangles, filled 116 holes).`, `Fixed: separated 20 bowtie vertices into independent surface fans…`, `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`;
  - `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.`;
  - `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`; footer only `Close`;
  - status bar left `Repaired "owlbear_cub" — 7 found, 7 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinn…` (truncated against the centre pill, as in R2), right `idle | 1,600,010 tris | 1 objects` (`r3-71-deep-success-report-top.png`, `r3-71-deep-success-report-result.png`, scrolled to the end).
- **Failing reports stay honest:**
  - normal Repair on the owner file: `Result: Could not repair — 7 found, 6 fixed, 1 remaining. Mesh is NOT watertight.` with `Try deep repair (slower)` still enabled (`r3-67-repair-report-failing.png`);
  - failing deep repair (49k `gridsliver`, dialog-first spot check): `Result: Could not repair — 3 found, 0 fixed, 3 remaining. Mesh is NOT watertight.` with `… after deep repair` lines for all three findings (`3 boundary edges remain after deep repair`, `1 zero-area triangles remain after deep repair`, `3 vertex/vertices still have touching fans after deep repair`), no `Already clean`/success text, and `Try deep repair (slower)` still offered and enabled (fill `(38,43,52)` = enabled style) alongside `Close` (`r3-spot-dialog-first-failing-report.png`).

### Check 72 — Modal busy re-entrancy guard — **PASS**

- **Retry disabled while busy; click is inert:** `Try deep repair (slower)` fill/text dimmed to `(77,83,94)` while deep runs; a real pointer click on it at 2.12 s did nothing — card continued `1/5` → single completion/cancel, no second worker, no duplicate report (`r3-72-retry-disabled-busy.png`; repeated in a clean run with retry click at 2.41 s, same result).
- **`Close` closes only the dialog:** click `Close` at 1.90 s while deep busy → dialog gone, card remains visible over the viewport with live text `Deep repairing… 1/5 rounds · 2.9 s` + enabled 112×32 `Cancel operation` + empty round-1 bar (`r3-72-after-close-card-stays.png`).
- **Cancel still works from the revealed card:** click `Cancel operation` at 3.26 s → card gone within 0.15 s; status exactly `Cancelled. Scene unchanged.`; scene/selection/undo unchanged (0 changed px above the status bar vs pre-repair; whole window pixel-identical to the pre-repair state because that state already carried the same `Cancelled. Scene unchanged.` status); no stale result when re-checked ~64 s later (`r3-72-close-cancel-status.png`). A second clean repetition (retry click 2.41 s → Close 4.04 s → Cancel 5.86 s) cancelled in ≤ 0.2 s and was unchanged after a 33 s stale window.
- **Repeat works:** after the cancel (dialog closed), `Repair` again shows the `Repairing…` card (`r3-72-repeat-repair-busy.png`) and reopens `Repair report — "owlbear_cub"` with `Result: Could not repair — 7 found, 6 fixed, 1 remaining…` and `Try deep repair (slower)` enabled (fill `(191,195,201)`) + `Close` (`r3-72-repeat-repair-dialog.png`).

### Regression spot check — dialog-first ordering — **PASS**

- **`gridsliver` (49,154 tris):** fresh launch with `--open`; toolbar `Repair` is synchronous, so the report dialog is created with no busy card ever shown first. `Try deep repair (slower)` → card above the dialog with `Deep repairing… 2/5 rounds · 1.1 s`, `Cancel operation`, bar 69/352 px = 19.6 %; run ends after 2 rounds at ~2.2 s into the honest failing report above (`r3-spot-dialog-first-card-round2.png`, `r3-spot-dialog-first-failing-report.png`).
- Import cancel was not re-run this round (R2 PASS stands; the only code change since `cc56fdd` is the `move_to_top` call in the shared card layer, and normal/import cancellation mechanics were not touched). No regression observed in the card geometry or status semantics shared by Import.

---

## Looks right / copy checks

- **Card geometry unchanged:** 380×84 px card at viewport top+12 px, 112×32 px `Cancel operation` (`x 685..796, y 92..123` window coords) in every ordering.
- **No flicker:** 30 fps recordings show the card continuously present from its first frame to cancel/completion; the dialog underneath does not repaint over it.
- **Status bar:** left never shows busy text or Cancel during Repair/DeepRepair; the prior report line stays (content-identical, under the modal dim) until cancel/completion replaces it.
- **Cancel semantics:** `Cancelled. Scene unchanged.` exact string in all cancel paths; scene digest/selection/undo untouched; stale worker results discarded.

---

## Notes / observations (non-findings)

- **O1 — automation artefact, not reproducible:** in one 30 fps-interleaved run a zero-dwell `xdotool` teleport-click onto the card's Cancel immediately after `Close` was delivered as a viewport click (status/raster showed the busy-guard banner `Busy — wait for the operation to finish or cancel it.`; the run kept going). Two clean repetitions of the same Close → Cancel sequence with a 0.1 s hover before the click cancelled correctly, and every Cancel click while the dialog was open worked first try. This looks like an xdotool teleport-click/frame-timing artefact under the ~15–20 fps software renderer, not a UI regression; a human pointer is over the button when clicking. Recorded for transparency only.
- **O2 — status-bar dimming:** with the report dialog open, the status bar left text is dimmed by the modal backdrop (max luminance 77/255, and 63 during busy). Content is identical either way; no busy copy appears. Same backdrop behaviour as R2's dialog screenshots.
- **O3 — timing:** full owner deep repair completed in ~35 s on this loaded llvmpipe desktop (3 rounds; R2 saw ~26.6 s) and the normal Repair in ~17.5–19.1 s; the progress card/bar remained honest throughout regardless of load.

---

## Captures (`docs/phase3-fix7/shots/`)

| File | State | What it shows |
|---|---|---|
| `r3-67-repair-busy-toolbar.png` | Owner, toolbar Repair, 0.8 s | `Repairing… 0.8 s` + 112×32 `Cancel operation` + indeterminate band |
| `r3-67-menu-repair-busy.png` | Owner, `Modify ▸ Repair`, 1.46 s | Same busy card from the menu entry |
| `r3-67-menu-repair-report.png` | Owner, after menu Repair | Same failing report dialog with retry enabled + `Close` |
| `r3-67-repair-report-failing.png` | Owner after normal Repair | `Result: Could not repair — 7 found, 6 fixed, 1 remaining…`, retry enabled + `Close` |
| `r3-67-deep-card-over-dialog-round1.png` | Owner, deep round 1, 1.5 s | **Fixed R2-F1:** card `Deep repairing… 1/5 rounds · 0.8 s` + bar + Cancel **above** the dialog; retry disabled; status clean |
| `r3-68-cancel-round1-dialog-preserved.png` | +0.55 s after real-pointer Cancel | Card gone; dialog pixel-identical, retry re-enabled; status `Cancelled. Scene unchanged.` |
| `r3-68-stale-check.png` | ~2 min after Cancel | Same state — stale result never arrives |
| `r3-71-deep-card-over-dialog-round2.png` | Owner, deep round 2, 11.7 s | `Deep repairing… 2/5 rounds · 11.7 s`; bar 70/352 px = 19.9 %; Cancel above dialog |
| `r3-68-cancel-round2-dialog-preserved.png` | +0.70 s after real-pointer Cancel in round 2 | Card gone; dialog preserved; status `Cancelled. Scene unchanged.` |
| `r3-71-deep-card-over-dialog-round3.png` | Owner, deep round 3, 18.8 s | `Deep repairing… 3/5 rounds · 18.8 s`; bar 139/352 px = 39.5 % |
| `r3-71-deep-success-report-top.png` | Owner, deep completion | Card gone; `Before/After` watertight, `Fixed: closed 115 open holes during deep repair.` etc. |
| `r3-71-deep-success-report-result.png` | Same dialog scrolled to end | `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.` + 223 thin-wall warning + `Close` |
| `r3-72-retry-disabled-busy.png` | After clicking disabled retry while busy | Card still running single `1/5`; retry remains disabled; no second worker |
| `r3-72-after-close-card-stays.png` | Owner, `Close` clicked while deep busy | Dialog gone; card stays visible `Deep repairing… 1/5 rounds · 2.9 s` + Cancel |
| `r3-72-close-cancel-status.png` | +1.2 s after Cancel from revealed card | Card gone; status `Cancelled. Scene unchanged.`; scene unchanged; no dialog |
| `r3-72-repeat-repair-busy.png` | After cancel, Repair again, 1.4 s | `Repairing…` card back with `Cancel operation` |
| `r3-72-repeat-repair-dialog.png` | After cancel, Repair again, report | Report dialog returns with `Try deep repair (slower)` enabled + `Close` |
| `r3-spot-dialog-first-card-round2.png` | 49k `gridsliver`, dialog-first ordering | Card visible above dialog: `Deep repairing… 2/5 rounds · 1.1 s`, bar 69/352 px = 19.6 % |
| `r3-spot-dialog-first-failing-report.png` | 49k `gridsliver` after deep | `Result: Could not repair — 3 found, 0 fixed, 3 remaining. Mesh is NOT watertight.` + `… after deep repair` lines; retry still enabled |

---

**R3 verdict: PASS — R2-F1 CLOSED; checks 67, 68, 71 and 72 PASS on the canonical owner flow with a real pointer; 0 open P0/P1/P2 findings.**
