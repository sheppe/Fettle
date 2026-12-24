# Phase 3.8 (phase3-fix7) — UX R2 review: fixed busy card + cancel flows (checks 67–72)

> **R3 update (2026-12-24, `c0cdb1f`):** re-reviewed on the virtual desktop — **R2-F1 is CLOSED**; checks 67/68/71/72 now **PASS** on the canonical owner flow with a real pointer (card above the dialog, Cancel in rounds 1 and 2, honest success/failing reports, Close/repeat). See [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md) + `shots/r3-*.png`. The R2 findings and verdict below are kept as the historical record.

**Reviewer:** @ux-designer · **Ticket:** DR-T4 · **Code:** `cc56fdd` (code tree at docs HEAD `79c9e6c`; `cargo build --release -p fettle-app` rebuilt at 13:47:27 — binary mtime after `cc56fdd`) · **Owner fixture:** `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` (1,599,871 tris, 77 MB, never committed) · **Desktop:** virtual display `:20` (XFCE 1440×900; Fettle window 1280×800; pointer parked off overlays for captures; `desk.sh` helpers) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + `docs/phase3/ux.md` §16 (checks 67–72), with two R2 reality corrections noted below.

**Method.** The owner STL was wrapped in a scratch `.fettle` project (`fettle run` import + save; never committed) and opened with `--open`; the mesh was selected (Objects row; `Ctrl+A` also selects). Menus/buttons were driven with xdotool on `:20`; frame sequences were recorded with `ffmpeg -f x11grab`. Two small synthetic fixtures were built in scratch to reach dialogs without a prior busy card and to get an honest failing deep repair: `long_sliver_box_ascii.stl` (14 tris, deep → `could_not_repair`) and `grid_sliver_49k_ascii.stl` (49,154 tris, ≤50k so normal Repair is synchronous, deep fails honestly in 2 rounds). Native Import was tested with the virtual desktop's own session env (`~/.hermes/bot-desktop/env`, including `DBUS_SESSION_BUS_ADDRESS` — without it rfd's native picker goes to the host's portal on `:0` and blocks the app on `:20`).

---

## Verdict summary

| Check | Verdict | One-line reason |
|---|---|---|
| **67** Repair/DeepRepair busy-card control + copy | **FAIL (P1)** | Toolbar/menu Repair PASS (card + 32 px `Cancel operation`, correct copy, no status-bar busy text). **Deep repair from the report dialog FAILS on the owner flow:** the busy card is rendered *behind* the open report dialog (occluded, not clickable); the user sees only the report dialog with a disabled retry button — no progress text, no bar, no Cancel for the whole run. Works when the report dialog is opened before any busy card has ever been shown (see R2-F1). |
| **68** Cancel deep repair mid-run | **FAIL (P1)** | Cancel cannot be reached while the dialog is open on the owner flow (click at the card's coordinates hits the dialog; run continues to completion). Once the dialog is closed, Cancel works: card gone ≤ 0.12 s, status exactly `Cancelled. Scene unchanged.`, scene/selection/undo unchanged, stale result never arrives. In the ordering where the card is above the modal, the full flow passes: dialog kept pixel-identical with its previous report, retry re-enabled, status exact, no stale result. |
| **69** Cancel normal Repair mid-run (both entries) | **PASS** | Toolbar Repair: card visible, Cancel clears it in ≤ 0.12 s, status `Cancelled. Scene unchanged.`, viewport/properties/objects/toolbar pixel-identical to pre-repair, undo/redo buttons unchanged (disabled), tris unchanged. `Repair now` (real entry = post-import repair offer banner): same PASS. |
| **70** Import cancel | **PASS** | Async import of the 79 MB STL shows `Importing… 100%` + `Cancel operation` (112×32 px); clicking cancels in ≤ 0.12 s to `Cancelled. Scene unchanged.`; Objects stays (0), 0 tris after 6 s; no partial object. Observation: Import's percent bar reaches 100 % while the import is still busy (parse-progress semantics) — see R2-F3. |
| **71** Progress honesty | **FAIL (P1) / PASS where visible** | Deep-repair success report is honest and complete (`Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.` + 223 thin-wall warning + `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`). Failing deep report stays honest (`Could not repair — 3 found, 0 fixed, 3 remaining. Mesh is NOT watertight.` with `… after deep repair` lines) and keeps `Try deep repair (slower)` enabled. Bar formula verified where visible: round 1 = 0 px fill, round 2 = 70 px of 352 px track = 19.9 % = `(2−1)/5`; no `%` text; pinned round text. **But on the owner flow the card is not visible at all during deep repair (R2-F1), so there is no progress display to verify there.** |
| **72** Modal busy re-entrancy guard | **FAIL (P1)** | Dialog retry button is disabled while busy (fill `33,37,44` vs `38,43,52`) and clicking it starts no second worker; `Close` closes only the dialog and the worker keeps running (card reappears with live `Deep repairing… 1/5 rounds · 9.0 s`; elapsed continuity proves it kept running). However "the card remains visible" while the dialog is open fails in the owner flow (R2-F1), and Cancel is not reachable until the dialog is closed. |
| Uncancellable terminal states (spot-check) | **PASS** | Hollow: `Hollowing… 0.9 s` + muted `Cancel unavailable` (then errors `wall thickness may be too thick…`, as before). Cut: `Cutting… 1.0 s` + muted `Cancel unavailable`, hover tooltip `This operation cannot be cancelled.` |

**Bottom line for the owner's request:** the parameter plumbing, cancel semantics, progress formula, reports and the toolbar/import/`Repair now` busy cards are in place and verified. **The one thing the owner asked for — a clear, usable Cancel during Deep repair from the report dialog — is still not visible on the owner's own flow** because the card is occluded by the report dialog in the canonical ordering. This is a P1 visual regression of D-DR-1 and must be fixed before close-out.

---

## Findings

### R2-F1 (P1) — Busy card is rendered behind the report dialog in the canonical owner flow (egui foreground-layer order)

**Observed (owner file, canonical flow):** select `owlbear_cub` → toolbar `Repair` (busy card visible) → wait for the Repair report dialog (20.7 s) → click `Try deep repair (slower)`.
- For the whole deep run (~26 s), the dialog stays unchanged on screen: no `Deep repairing…` text, no bar, no `Cancel operation` anywhere. The only hint is the disabled `Try deep repair (slower)` button (`r2-67-deep-dialog-running-no-card.png`, captured 7.8 s in).
- Clicking where the card's Cancel button sits (741,108 window px) does nothing — the run continues (tested at 8.5 s in; retry state still disabled at 11–24 s).
- Clicking `Close` at 8.2 s closes the dialog and **the still-running card is immediately revealed**: `Deep repairing… 1/5 rounds · 9.0 s` + `Cancel operation` + empty bar (`r2-72-close-dialog-card-stays.png`). Elapsed 9.0 s shows the card was alive behind the dialog all along.
- From there Cancel works normally: card gone within 0.12 s, status `Cancelled. Scene unchanged.`, scene/selection unchanged, no stale result after 29 s (`r2-68-deep-cancelled.png`, `r2-68-stale-check-29s.png`).

**Contrast — same build, same deep flow, different ordering:** with `gridsliver.fettle` (49,154 tris — below the 50k async threshold, so normal Repair is synchronous and opens the report dialog *without ever showing a busy card first*), clicking `Try deep repair (slower)` shows the card **above the modal** and it is clickable:
- round 1: `Deep repairing… 1/5 rounds · 0.5 s`, empty bar (0/5), Cancel click at 1.04 s → card gone at +0.12 s, status `Cancelled. Scene unchanged.`, report dialog pixel-identical to its pre-deep state (0 changed px in the dialog region), `Try deep repair (slower)` re-enabled, no stale change after 4.6 s (`r2-67-deep-card-over-dialog-round1.png`, `r2-68-deep-cancel-dialog-preserved.png`).
- 30 fps recording of a completed run: `Deep repairing… 2/5 rounds · 0.7 s`, bar fill 70 px of 352 px = 19.9 % (`r2-71-deep-card-over-dialog-round2.png`).

**Root cause (code):** both the busy card (`show_busy_card_layer`, `lib.rs:6465–6484`) and the report dialog (`egui::Modal::new`, `lib.rs:7717`) are `egui::Area`s in `Order::Foreground`. egui orders same-`Order` layers by the `Areas.order_map` index assigned **when a layer is first shown** (`egui-0.37.0/src/memory/mod.rs:1253–1261, 1276–1281`). In the owner flow the busy card area is first shown by the earlier toolbar Repair (index N) and the modal area is created afterwards (index N+1) → modal paints above the card and the modal layer blocks its pointer input (`is_above_modal_layer`, `memory/mod.rs:962–981`). In the gridsliver flow the modal is shown first, so the card's layer is newer and sits above. Closing the dialog removes the modal layer, revealing the already-live card.

**Why the harness missed it:** `ui_fix13_cancel_repair` finds and clicks `Cancel operation` through the AccessKit node tree, and checks rect geometry — it does not assert paint order or perform a pointer hit-test at the card's screen coordinates over a tall dialog. (Also the fallback fixture `corpus/real/39160.stl` is small/synchronous, which is the *working* ordering.)

**Required fix (one of):** after showing the card area, ensure it is ordered above the modal layer every frame while busy (e.g. `ctx.move_to_top(card_layer_id)` when the card is shown, or otherwise guarantee `compare_order(card, top_modal_layer) == Greater`); verify interactivity with a real pointer click on `:20` in the **canonical owner flow** (toolbar Repair → report dialog → Try deep repair), not only via AccessKit node click. Then re-run checks 67/68/71/72 on the owner file.

### R2-F2 (P2) — Contract wording: there is no `Repair now` button in the Repair report dialog

The R1 contract (`UX_DELTA.md` §1.1/§4, `ux.md` §16 table/checks 67/72) names two dialog retry buttons: `Try deep repair (slower)` and `Repair now`. In the shipped UI the Repair report dialog has **only `Try deep repair (slower)`** (when blocking issues remain) and `Close`. `Repair now` exists only on the post-import repair offer banner (`Not watertight — repair it now?` → `Repair now` / `Skip`, `r2-67-repair-offer-banner.png`), and clicking it dismisses the banner at dispatch, so there is no re-entrancy case there either. Checked: no other busy state offers a second retry control. Docs corrected in `ux.md` §16 and `UX_DELTA.md`; check numbers and pinned strings unchanged.

### R2-F3 (P3, observation) — Import percent reaches 100 % while the card is still busy

On the 79 MB STL import the card showed `Importing… 100%` and a full bar at 0.55 s and 1.0 s while `Cancel operation` was still live; cancel at 1.62 s still worked correctly (`Cancelled. Scene unchanged.`, no partial object). This is pre-existing Import percent semantics (parse progress completes before commit) and not changed by this phase; noting it because a full bar during a busy state is the kind of thing the honesty rule cares about. Deep repair does not have this problem (verified `(round−1)/5`, never full while busy).

---

## Check-by-check detail

### Check 67 — Repair/DeepRepair busy card control + copy — **FAIL (P1)**

- **Toolbar `Repair` (owner, no dialog) — PASS.** Busy card at viewport top-centre: `Repairing… 0.3 s` / `0.7 s`, animated spinner (two frames 0.7 s apart differ only in spinner/elapsed), indeterminate highlight band, no percent; custom `Cancel operation` button measured **112 × 32 px** at window (685,92)–(796,123), `accent` 1 px border, `TEXT_PRIMARY` label; no tooltip; no `Cancel unavailable`. Status bar left stays `Selected "owlbear_cub".` (no busy text, no Cancel); status bar right keeps `idle | 1,599,871 tris | 1 objects`. (`r2-67-repair-busy-toolbar.png`)
- **Deep repair from report dialog (owner) — FAIL.** Card not visible and not clickable above the open dialog for the entire run; no progress text/bar/Cancel; retry disabled. See R2-F1. (`r2-67-deep-dialog-running-no-card.png`)
- **Deep repair, dialog-first ordering — PASS.** Card `Deep repairing… 2/5 rounds · 0.7 s` + `Cancel operation` visible over the dialog and clickable; dialog retry disabled; Close enabled. (`r2-71-deep-card-over-dialog-round2.png`, `r2-68-deep-cancel-dialog-preserved.png`)
- **`Repair now`** (post-import banner entry) shows the busy card over the viewport with Cancel (`r2-69-repair-now-busy.png`); the banner is dismissed at dispatch (see R2-F2).
- **Status bar:** busy states never put busy text or a cancel control in the status bar (all captures).

### Check 68 — Cancel deep repair mid-run — **FAIL (P1)** (mechanics PASS where reachable)

- **Owner canonical flow:** Cancel is unreachable while the dialog is open (card occluded); clicking its coordinates does nothing; the run completes and updates the dialog/success report (`r2-71-deep-success-report-top.png`, `r2-71-deep-success-report-result.png`). After `Close`, the card is visible and Cancel cancels to `Cancelled. Scene unchanged.` with scene/selection unchanged and no stale arrival (29 s window). (`r2-72-close-dialog-card-stays.png`, `r2-68-deep-cancelled.png`, `r2-68-stale-check-29s.png`)
- **Working ordering (gridsliver, dialog open):** click Cancel at 1.04 s → card gone at +0.12 s; status exactly `Cancelled. Scene unchanged.`; dialog region pixel-identical to before deep (0 changed px) so it keeps its previous report; `Try deep repair (slower)` re-enabled; no stale result after 4.6 s; retry still available next report. (`r2-67-deep-card-over-dialog-round1.png`, `r2-68-deep-cancel-dialog-preserved.png`)
- Scene invariants (owner): pre-deep vs post-cancel at pixel level — only the status-bar-left text changed; viewport/properties/objects/toolbar identical; tris 1,599,871; selection retained; undo/redo buttons identical.

### Check 69 — Cancel normal Repair mid-run — **PASS**

- **Toolbar entry (owner):** card visible at 0.7 s; Cancel at 1.65 s; card gone by +0.12 s; status `Cancelled. Scene unchanged.`; pre-repair-Selected vs post-cancel diff = 1,026 px, all inside the status-bar-left text (bbox 22,780–194,793); viewport, properties, objects, toolbar 0 changed px; no dialog opened; later Repair runs behave normally. (`r2-67-repair-busy-toolbar.png`, `r2-69-repair-cancelled.png`)
- **`Repair now` entry (the real one — post-import offer banner):** import owner STL → banner `Not watertight — repair it now?` with `Repair now` / `Skip` → click `Repair now` → `Repairing… 0.4 s` + `Cancel operation`; Cancel at 2.50 s → card gone by +0.12 s; status `Cancelled. Scene unchanged.`; imported object stays (Objects 1, `owlbear_cub`, 1,599,871 tris), no partial change, banner was dismissed at dispatch. (`r2-67-repair-offer-banner.png`, `r2-69-repair-now-busy.png`, `r2-69-repair-now-cancelled.png`)

### Check 70 — Import cancel — **PASS**

Native picker (portal dialog titled `Import`, file filter `3D models`; Ctrl+L path + Enter) → in-app `Import STL — units` → `Import` → async card `Importing… 100%` + `Cancel operation` (112×32 px) → click Cancel at 1.62 s → card gone at +0.12 s → status `Cancelled. Scene unchanged.` → after 6 s Objects (0), `0 tris`, onboarding `Start a model` card, no partial object. (`r2-70-import-busy.png`, `r2-70-import-cancelled.png`). See R2-F3 for the 100 %-while-busy observation.

### Check 71 — Deep-repair progress honesty — **FAIL (P1) on owner / PASS where visible**

- **Pinned text:** `Deep repairing… {round}/5 rounds · {elapsed:.1} s` — confirmed `Deep repairing… 2/5 rounds · 0.7 s`, `… 1/5 rounds · 0.5 s`, `… 1/5 rounds · 9.0 s`; no `%` text.
- **Bar = completed rounds `(round−1)/5`:** measured on recorded frames of the gridsliver deep run — round 1 frames: 0 accent px in the bar; round 2 frames: 70 px fill of the 352 px inner track = 19.9 % (= 1/5). The run finished after round 2; no frame ever showed a full/100 % bar while busy. The formula is correct in `busy_progress_card` (`lib.rs:6506–6514`).
- **Owner success report (honest):** dialog re-renders in place after completion with `Before: 1,599,871 tris, not watertight…` / `After: 1,600,010 tris, watertight…`, `Fixed: closed 115 open holes during deep repair.`, `Fixed: resolved 13 non-manifold edges …`, `Fixed: separated 20 bowtie vertices …`, `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`, `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.`, and `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`; footer only `Close` (no retry on success). Status bar left shows the matching `Repaired "owlbear_cub" — 7 found, 7 fixed, 0 remaining. Mesh is watertight. Warning: thin walls …`. (`r2-71-deep-success-report-top.png`, `r2-71-deep-success-report-result.png`)
- **Failing case (owner normal repair and gridsliver deep):** normal repair leaves one blocking issue and reports honestly (`Result: Could not repair — 7 found, 6 fixed, 1 remaining. Mesh is NOT watertight.`, `Try deep repair (slower)` + `Close`) (`r2-67-repair-report-failing.png`). Deep repair on the non-converging sliver fixture stays honest: `Could not fix: 1 open hole … 3 boundary edges remain after deep repair`, `… 1 zero-area triangle remains after deep repair`, `… 3 non-manifold vertices … after deep repair`, `Result: Could not repair — 3 found, 0 fixed, 3 remaining. Mesh is NOT watertight.`, no `Already clean`, no success claim, and `Try deep repair (slower)` is still offered **and enabled** next to `Close`. (`r2-71-deep-failing-report.png`)
- **Gap:** on the owner canonical flow the card (and thus the bar/round text) is not visible at all (R2-F1), so this check cannot pass on the owner's own path until the layer-order fix lands.

### Check 72 — Modal busy re-entrancy guard — **FAIL (P1)** (guard PASS, visibility FAIL)

- While deep busy with the dialog open: `Try deep repair (slower)` visibly disabled (fill `33,37,44` vs enabled `38,43,52`); clicking it starts no second worker — the single run continues to its one completion (no duplicate finish/undo). The repair report dialog has no `Repair now` (R2-F2); the banner's `Repair now` is dismissed at dispatch and cannot double-launch.
- `Close` closes only the dialog: worker continues, card is revealed with live elapsed/round text (`Deep repairing… 1/5 rounds · 9.0 s`), and Cancel from that card cancels to `Cancelled. Scene unchanged.` with scene/selection unchanged and no stale result. (`r2-72-close-dialog-card-stays.png`, `r2-68-deep-cancelled.png`)
- **Failure:** "the card remains visible" while the dialog is open does not hold in the owner flow (R2-F1), and Cancel is not reachable until the dialog is closed.

### Uncancellable terminal states — **PASS** (spot-check)

- **Cut** on the 1.6M-tri mesh: `Cutting… 1.0 s` + muted `Cancel unavailable` (plain label, no button border); hovering the label shows tooltip `This operation cannot be cancelled.` (`r2-uncancellable-cut-tooltip.png`).
- **Hollow** on the same mesh: `Hollowing… 0.9 s` + muted `Cancel unavailable`; run then fails with the pre-existing `wall thickness may be too thick for this part, or the mesh could not be…` banner (`r2-uncancellable-hollow.png`).

---

## Captures (`docs/phase3-fix7/shots/`)

| File | State | What it shows |
|---|---|---|
| `r2-67-repair-busy-toolbar.png` | Owner, toolbar Repair, 0.7 s | `Repairing… 0.3 s` + 112×32 `Cancel operation` + indeterminate bar; status `Selected "owlbear_cub".` |
| `r2-69-repair-cancelled.png` | Owner, +1.1 s after Cancel | Card gone; status `Cancelled. Scene unchanged.`; UI otherwise pixel-identical |
| `r2-67-repair-report-failing.png` | Owner, normal Repair report | Honest `Could not repair — 7 found, 6 fixed, 1 remaining…`; `Try deep repair (slower)` + `Close` |
| `r2-67-deep-dialog-running-no-card.png` | Owner deep repair, 7.8 s in | **R2-F1:** dialog on top, retry disabled, **no card / progress / Cancel anywhere** |
| `r2-72-close-dialog-card-stays.png` | Same run after clicking `Close` | Dialog gone; live card `Deep repairing… 1/5 rounds · 9.0 s` + `Cancel operation` (Empty bar, 0/5) |
| `r2-68-deep-cancelled.png` | Owner, +0.75 s after Cancel (dialog closed) | Card gone; status `Cancelled. Scene unchanged.`; scene unchanged |
| `r2-68-stale-check-29s.png` | Owner, +29 s after Cancel | No late result; status/dialog state unchanged |
| `r2-71-deep-success-report-top.png` | Owner, deep completion | In-place report: Before/After watertight, all fixed lines, 223 thin-wall warning |
| `r2-71-deep-success-report-result.png` | Same dialog scrolled to end | `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.` + `Close` |
| `r2-71-deep-card-over-dialog-round2.png` | 49k fixture, dialog-first ordering, 30 fps frame | Card visible above modal: `Deep repairing… 2/5 rounds · 0.7 s`, `Cancel operation`, bar 70/352 px = 20 % |
| `r2-71-deep-failing-report.png` | 49k fixture after deep | Honest `Could not repair — 3 found, 0 fixed, 3 remaining…` with `after deep repair` lines; retry still enabled |
| `r2-67-deep-card-over-dialog-round1.png` | 49k fixture deep start | Card over modal: `Deep repairing… 1/5 rounds · 0.5 s`, empty bar (0/5) |
| `r2-68-deep-cancel-dialog-preserved.png` | 49k fixture, +0.62 s after Cancel over dialog | Card gone, dialog unchanged, status `Cancelled. Scene unchanged.`, retry re-enabled |
| `r2-70-import-busy.png` | Owner STL async import | `Importing… 100%` + `Cancel operation` (112×32 px) |
| `r2-70-import-cancelled.png` | Import cancelled, +6 s | `Cancelled. Scene unchanged.`, Objects (0), `0 tris`, no partial object |
| `r2-67-repair-offer-banner.png` | After importing owner STL | `Not watertight — repair it now?` + `Repair now` / `Skip` |
| `r2-69-repair-now-busy.png` | Banner `Repair now` running | `Repairing… 0.4 s` + `Cancel operation` |
| `r2-69-repair-now-cancelled.png` | After Cancel | `Cancelled. Scene unchanged.`, imported object intact (Objects 1, 1,599,871 tris) |
| `r2-uncancellable-cut-tooltip.png` | Cut busy, hovering label | `Cutting… 1.0 s`, `Cancel unavailable`, tooltip `This operation cannot be cancelled.` |
| `r2-uncancellable-hollow.png` | Hollow busy | `Hollowing… 0.9 s`, `Cancel unavailable` |

---

## What must happen next (R3 gate)

1. **Fix R2-F1 (P1):** guarantee the busy/progress card paints and hit-tests above an open modal in every ordering, including the canonical owner flow (busy card first shown by an earlier Repair/Import, report dialog opened later). Suggested: `ctx.move_to_top(card_layer_id)` while the card is shown, or an equivalent layer guarantee; keep the card `interactable(true)` and above the modal layer so `allows_interaction` returns true.
2. **Re-verify on `:20` with the owner file**, not only via AccessKit node clicks: toolbar `Repair` → report dialog → `Try deep repair (slower)` → card visible over the dialog → Cancel click by mouse → checks 67/68/71/72 all pass in the canonical flow. Also confirm the round-2/5 bar fraction by pixel measure (expected 20 %).
3. Re-check that `Close` still leaves the card visible/cancellable and that the dialog retry button stays disabled while busy.
4. No pinned string changes are needed; the only doc corrections are `Repair now` surface wording (R2-F2).

**R2 verdict: PARTIAL / FAIL on the deep-repair-over-dialog requirement (R2-F1, P1); all other 67–72 mechanics PASS.** No other P0/P1 findings.

**Superseded by R3 (`c0cdb1f`):** R2-F1 is closed — checks 67/68/71/72 PASS on the canonical owner flow with a real pointer; see [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md).
