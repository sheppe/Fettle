# Phase 3.8 (phase3-fix7) — UX R1 baseline review: deep-repair busy card + cancel affordance

**Reviewer:** @ux-designer · **Ticket:** DR-T4 · **Baseline code:** `50f53db` (HEAD at capture `4647d90`, docs-only commits; app binary copied from `target/release/fettle-app` built 11:35 from clean `crates/`, used untouched for every capture) · **Owner fixture:** `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` (1,599,871 tris, 77 MB, never committed) · **Desktop:** virtual display `:20` (XFCE 1440×900); app window 1280×800; window-only captures; the known black bottom-centre patch at 1280×800 was not observed in these captures; `WAYLAND_DISPLAY` unset so the window is forced onto `:20` and nothing loads in the owner's UI. **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + `docs/phase3/ux.md` §16 (new checks 67–72; no pinned string changed).

**Method.** The owner STL was wrapped in a scratch `.fettle` project with `fettle run` (`import` + `save`; 38 MB in scratch, never committed) and opened with `--open`, because `--open` loads `.fettle` projects and the real app's Import picker is a native dialog. The object was selected in the viewport; menus/buttons were driven with xdotool on `:20`. Deep repair was reached through `Modify ▸ Repair` (async, ~1 s budget for capture) → Repair report dialog → `Try deep repair (slower)` on the live 1.6M-tri mesh.

---

## 1. Findings (baseline `50f53db`)

### R1-F1 (P1, owner-reported) — Repair/DeepRepair have no usable Cancel; during deep repair the user sees no progress at all

| # | Path | Observed | Evidence |
|---|---|---|---|
| a | **Repair** — `Modify ▸ Repair` on the selected 1.6M-tri mesh (async threshold >50k tris) | Busy card shows `Repairing… 1.3 s` + spinner + sweeping bar, with **no control of any kind**: no `Cancel operation` button and no `Cancel unavailable` label. Status bar unchanged (`Selected "owlbear_cub".`). | `shots/r1-repair-busy.png` |
| b | **Deep repair** — Repair report dialog → `Try deep repair (slower)` | The dialog stays open (D4) and the busy card is **suppressed whenever a modal is open** (`crates/app/src/lib.rs:6099–6107`: `if self.busy.is_some() && self.dialog.is_none()`). Result: for the whole ~5 min run (under load) the user sees the unchanged report dialog — **no `Deep repairing…` text, no bar, no cancel button, no unavailable label anywhere**. `r1-deep-dialog-running.png` was captured **2 min 42 s after the click** and is pixel-identical to the pre-click report except the footer hover and FPS timer (diff bbox only y ≥ 686); at 3 min 42 s it was still unchanged; by 5 min 24 s the dialog had re-rendered in place (`r1-deep-report.png`). CLI baseline on the same file is 4 rounds / 79.991 s unloaded; the desktop run shared a load average of 12–36 with concurrent builds. `Try deep repair (slower)` also remains enabled while running (a second click would start a second worker). | `shots/r1-deep-dialog-running.png`, `shots/r1-deep-report.png` |

**Code root cause:** `BusyKind::Repair` and `BusyKind::DeepRepair` are in neither `cancellable()` nor `shows_cancel_unavailable()` (`lib.rs:604–619`) — the card has zero controls; and the modal-open check above hides the card entirely in the only entry that reaches deep repair. **DR-T3 making `Repair`/`DeepRepair` cancellable is not sufficient unless the card is also rendered above the report dialog (or inside it) with the modal rule in UX_DELTA §1.1 / `ux.md` §16** — otherwise the owner's deep-repair flow still shows no Cancel control.

### R1-F2 (P2) — Import busy state is blank too

`BusyKind::Import` is in neither `cancellable()` nor `shows_cancel_unavailable()` (`lib.rs:604–619`), so an async import (>8 MB) would show the busy card with no control. Code inspection (not captured). PLAN DR-T3 includes Import in cancellation; contract requires `Cancel operation` (minimum honest fallback `Cancel unavailable` + tooltip — never blank).

### What already works (PASS)

- **Honest failing-deep-repair wording stands.** After deep repair the dialog re-renders in place with `Could not fix:` lines and counts — 115 open holes fixed; 76 flipped faces → 0 conflicting edges but 5 inside-out shells; 4 duplicate faces → 15 remain; 13 non-manifold edges → 3 remain; 24 bowtie vertices → 23 fixed; 1 degenerate triangle removed (`r1-deep-report.png`). Scrolled to the end (`r1-deep-report-result.png`) the dialog shows `Result: Could not repair — 6 found, 3 fixed, 3 remaining. Mesh is NOT watertight.` and the footer still offers **`Try deep repair (slower)`** left of **`Close`** (Close primary). No `Already clean`, no success claim, no timeout claim.
- **Repair report after the normal pass** has the same honest structure (`Before/After: … not watertight`, `Could not fix: 115 open holes … 5 boundary edges remain`, `Could not fix: 76 flipped faces … 6 conflicting edges and 6 inside-out shells`) with `Try deep repair (slower)` + `Close` (`r1-repair-report.png`).
- **Contrast — `Cancel operation`:** `Modify ▸ Simplify…` on the 1.6M-tri mesh shows the top-centre card `Simplifying… 0% · 0.1 s` + spinner + percent bar + 32 px accent-bordered **`Cancel operation`** button (`r1-cancel-simplify.png`; baseline Simplify then refuses the non-watertight mesh with `Mesh is not watertight — run repair first.` — expected baseline behaviour, not DR-T4).
- **Contrast — `Cancel unavailable`:** `Modify ▸ Cut…` shows `Cutting… 1.2 s` + muted **`Cancel unavailable`** and, on hover, the tooltip **`This operation cannot be cancelled.`** (`r1-cancel-unavailable.png`). Cut was used because Hollow errors immediately on the owner mesh (`wall thickness … leaves no cavity`) and on the 100k fixture (`wall thickness too thick`), so no Hollow busy state exists to capture.

---

## 2. Captures (`docs/phase3-fix7/shots/`)

| File | State at capture | What it shows | Verdict |
|---|---|---|---|
| `r1-repair-busy.png` | `Modify ▸ Repair`, 1.6M-tri owner mesh (async) | `Repairing… 1.3 s`, spinner, sweeping bar, **no control** | **FAIL** — R1-F1a |
| `r1-repair-report.png` | Repair report dialog after the normal pass | Honest `Could not fix:` lines; `Try deep repair (slower)` + `Close` | PASS (copy) |
| `r1-deep-dialog-running.png` | Deep repair running, captured 2 min 42 s after click (worker busy) | Report dialog unchanged; no busy text, no bar, no Cancel / unavailable label | **FAIL** — R1-F1b |
| `r1-deep-report.png` | Report dialog after deep repair completed (re-rendered in place) | `Could not fix:` lines with post-deep counts (3 non-manifold edges, 15 dup faces, 5 inside-out shells) | PASS (copy) |
| `r1-deep-report-result.png` | Same dialog scrolled to the end | `Result: Could not repair — 6 found, 3 fixed, 3 remaining. Mesh is NOT watertight.`; `Try deep repair (slower)` + `Close` | PASS (copy) |
| `r1-cancel-simplify.png` | Simplify busy card, 1.6M-tri mesh | `Simplifying… 0% · 0.1 s` + `Cancel operation` button | PASS (contrast) |
| `r1-cancel-unavailable.png` | Cut busy card, 1.6M-tri mesh, pointer hovering the label | `Cutting… 1.2 s` + `Cancel unavailable` + tooltip `This operation cannot be cancelled.` | PASS (contrast) |

---

## 3. What the fixed state must look like (R2 acceptance)

- **Repair and Deep repair, whole run:** viewport top-centre card with spinner, pinned text, bar and a working 32 px accent-bordered **`Cancel operation`** button (accessible name exact, no tooltip) — never blank, never `Cancel unavailable`.
- **While the Repair report dialog is open** (`Repair now`, `Try deep repair (slower)`): the card is rendered **above the modal** and remains clickable; the dialog's retry buttons are disabled while busy; `Close` closes only the dialog and the card stays visible/cancellable.
- **Deep progress honesty:** text stays `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`; bar = completed rounds / max = `(round − 1) / max`, never full while busy, no `%` text.
- **Click `Cancel operation`:** optional transient `Cancelling…` → card gone within ≤ 1 s, status exactly `Cancelled. Scene unchanged.`, scene/digest/selection/undo unchanged, dialog keeps its previous report with retry re-enabled, stale worker result discarded.
- **Still-failing deep repair:** existing honest report copy unchanged (`Could not repair` / `Partially repaired`, remaining counts, `Result:` line), `Try deep repair (slower)` still offered next to `Close`; **successful deep repair** switches to the existing `Repaired — … watertight` report.
- **Contrast untouched:** Hollow/Cut/Emboss/Image to Lithophane/Settle keep `Cancel unavailable` + tooltip; Boolean/Simplify keep `Cancel operation`; Import gains `Cancel operation` per DR-T3.

**Verdict (baseline `50f53db`): FAIL** — R1-F1 (P1, owner-reported) and R1-F2 (P2) confirmed with screenshots; honest failure wording and the two contrast cancel states PASS. Re-review in R2 after DR-T2/DR-T3 land, against checks 67–72 in `UX_DELTA.md` / `ux.md` §16.
