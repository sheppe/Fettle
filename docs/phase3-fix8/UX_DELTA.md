# Phase 3.8-fix (phase3-fix8) — UX contract delta: repair report states (deep offer, zero-remaining residue, error state)

**Ticket:** DR8-T5 · **Author:** @ux-designer · **Status:** R1 contract (baseline `362807b`; engineer implementing DR8-T2/T3 in parallel; R2 review next round) · **Normative destination:** `docs/phase3/ux.md` §16 (follow-up; existing §16 busy-card rules unchanged) · **Baseline evidence:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) + `shots/r1-baseline-*.png`.

Owner report: "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." Baseline reproduced on `dragon head 1.stl`: normal Repair (async, >50k tris) opens the report with `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` and **only** `Close` — `Try deep repair (slower)` is hidden because `deep_offer = remaining > 0` (`crates/app/src/lib.rs:2601`). This delta adds three rules: the offer predicate (D-F8-1), the honest zero-remaining wording (§4, D-F8-3/D10), and the repair-error dialog (D-F8-2). **No existing pinned string is renamed**; §4/§5 add new templates.

## 1. Deep-offer rule (D-F8-1) — both sync (≤50k) and async (>50k) repair paths

Show `Try deep repair (slower)` in the Repair report dialog iff the repair did **not** reach a clean, watertight, kernel-valid outcome:

`deep_offer = remaining > 0 || status ∈ {partially_repaired, could_not_repair} || !after_watertight || kernel_rejected`

`kernel_rejected` = kernel validation failed (the kernel warning / `kernel_valid == false`); when kernel validation was not run the other three terms still expose the offer whenever the report is not clean. Clean / `checked` / `repaired` / `flagged` with `remaining == 0`, `after_watertight == true`, kernel accepted → **no offer**. Never gate the offer on `remaining` alone; a partial result must never dead-end behind a zero counter.

## 2. Dialog shell, footer placement and busy rules (unchanged except the offer predicate)

- **Title:** `Repair report — "{name}"` (17 px bold; dialog 560 px wide, 16 px inner margins → 528 px body; body font DejaVuSans 13.5 px). Scrollable body order: optional `Before:`/`After:` lines → item lines → separator → one strong `Result:` line.
- **Footer** (right-aligned, 8 px gap): `Close` rightmost (primary, teal); when `deep_offer`, secondary **`Try deep repair (slower)`** immediately left of `Close` (min 88×32 px; measured baseline `Close` 88×32 at x 816..903, y 572..603).
- **Busy (D-DR-1 / D-DR-2):** while Repair or Deep repair runs with the dialog open, the same viewport busy card stays visible and clickable **above the modal** (`Repairing… {elapsed:.1} s` / `Deep repairing… {round}/5 rounds · {elapsed:.1} s` + honest bar `(round−1)/max` + `Cancel operation`). The dialog's `Try deep repair (slower)` is **disabled** (muted, click inert); `Close` stays enabled and closes only the dialog (worker keeps running, card remains cancellable). Completion re-renders the dialog in place; cancel → card gone, status `Cancelled. Scene unchanged.`, dialog keeps its previous report and re-enables the offer.
- **Copy style:** plain sentences, spaced em dash ` — `, sentence case, straight quotes around names, no `Error:`, no raw error codes, no `%` in repair copy.

## 3. State table (R2 checks)

`{closing}`: `Mesh is NOT watertight.` when `!after_watertight` **or** `kernel_rejected`; `Mesh is watertight but not cleanly printable.` only when `after_watertight` and kernel accepted (remaining issues on a watertight mesh). Never claim watertight when the kernel rejected the mesh.

| # | State | Condition | `Result:` line | Deep offer | Buttons (idle) | `Before:`/`After:` |
|---|---|---|---|---|---|---|
| 1 | Clean / repaired | `remaining == 0` ∧ `after_watertight` ∧ kernel accepted ∧ status ∈ {clean, checked, repaired, flagged} | today's copy: `Result: Repaired — {f} found, {x} fixed, 0 remaining. Mesh is watertight.` · `Checked — {n} warning(s), 0 issues to fix. Mesh is watertight.` · `Already clean — …` (thin-wall warning stays) | **No** | `Close` only | Yes |
| 2 | Partial, still watertight | `remaining > 0` ∧ `after_watertight` ∧ kernel accepted | `Result: Partially repaired — {f} found, {x} fixed, {r} remaining ({category}). Mesh is watertight but not cleanly printable.` | **Yes** | `Try deep repair (slower)` + `Close` | Yes |
| 3 | Partial / could-not, non-watertight or kernel-invalid residue | `remaining > 0` ∧ (`!after_watertight` ∨ `kernel_rejected`) | today's D10 form: `Result: Partially repaired — {f} found, {x} fixed, {r} remaining ({category}). Mesh is NOT watertight.` / `Result: Could not repair — {f} found, {x} fixed, {r} remaining. Mesh is NOT watertight.` | **Yes** | `Try deep repair (slower)` + `Close` | Yes |
| 3b | Zero counted issues but not clean (defensive) | `remaining == 0` ∧ (`!after_watertight` ∨ `kernel_rejected` ∨ status ∈ {partially_repaired, could_not_repair}) | new residue template §4 — never `0 remaining (issues)` | **Yes** | `Try deep repair (slower)` + `Close` | Yes (metrics known) |
| 4 | Repair error (`Err`) | repair returns `Err` on either path for the target (a cancelled run is not an error) | `Result: Could not repair — {sentence}` (§5) | **Yes** | `Try deep repair (slower)` + `Close` | **No — both lines omitted** |

## 4. Zero counted issues but not clean (the honesty fix; D-F8-3 + D10)

Baseline contradiction reproduced in the app: `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` next to no deep button. Per D-F8-3, post-repair `inconsistent_edges > 0` / `inverted_shells > 0` must be counted as a remaining blocking issue (`flipped_normals`) so the dragon head lands in states 1–3; §4 covers any residual state where the count is still 0 while the outcome is not clean (e.g. kernel-only rejection with clean diagnostics).

- Never print `0 remaining (issues)` — or `0 remaining` without naming the residue — beside a failure / kernel-rejected claim.
- **New template** (keeps found/fixed counts; replaces the zero count with the named residue, D10 category style):
  `Result: {Partially repaired|Could not repair} — {f} found, {x} fixed; {residue}. {closing}`
  - `Partially repaired` when `x > 0`; `Could not repair` when `x == 0`. `{closing}` per §3.
  - `{residue}` closed vocabulary, precedence top-down when several apply:
    1. `kernel rejected the repaired mesh` — kernel validation failed (`kernel_valid == false` / kernel warning);
    2. `flipped normals remain` — post-repair inconsistent winding / inverted-shell residue not counted as an issue;
    3. `the mesh is still not watertight` — strict watertight failed with no named category (last resort).
- **Examples:** `Result: Partially repaired — 4 found, 4 fixed; flipped normals remain. Mesh is NOT watertight.` · `Result: Partially repaired — 4 found, 4 fixed; kernel rejected the repaired mesh. Mesh is NOT watertight.` · `Result: Could not repair — 4 found, 0 fixed; kernel rejected the repaired mesh. Mesh is NOT watertight.` · `Result: Partially repaired — 4 found, 4 fixed; kernel rejected the repaired mesh. Mesh is watertight but not cleanly printable.`

## 5. Error state (D-F8-2) — exact copy and layout

Trigger: either repair path returns `Err` for the target (sync `act_repair` at `lib.rs:2558`, async worker `Err(raw)` at `lib.rs:3342–3355`). A cancelled run never opens this dialog (stays `Cancelled. Scene unchanged.`, no report).

- **Title:** `Repair report — "{name}"` — same dialog/title (`{name}` = the target object the user repaired; one failing target per dialog in a multi-object sync run).
- **Body:** omit `Before:` and `After:` entirely (and the separator that followed them) — metrics are unknown, never show zeros. One item line: the plain error sentence, capitalised first letter and ending `.` (same sentence as the status bar), no `Error:` prefix, no raw error code or Rust text. Then separator, then the `Result:` line.
- **Result line:** `Result: Could not repair — {sentence}` — the identical capitalised sentence including its final period; no `Mesh is …` clause appended. Example: `Result: Could not repair — Unknown object "Box 1".`
- **Footer:** `Try deep repair (slower)` (secondary, left of `Close`) + `Close` (primary, right). The offer is present and enabled when idle even if the error looks non-retryable — deep repair may still fail honestly. Clicking it runs deep repair on the same object: busy card above the modal as §2; a clean deep result replaces the report with state 1; a deep `Err` renders this error report again with the new sentence and the offer enabled; a deep cancel keeps the error dialog with `Cancelled. Scene unchanged.` and re-enables the offer.
- **Status bar:** while the dialog is open and after `Close`, status-left shows the error sentence in error styling (red); `Close` closes only the dialog and never turns the failure into a normal/success `Result:` styling.
- **Exact strings / fit** (all fit one line inside the 528 px body; measured widths from DejaVuSans 13.5 px calibrated against baseline a11y label extents, factor 0.913 × PIL 13 px):
  - item `Nothing is selected.` (118 px) → `Result: Could not repair — Nothing is selected.` (277 px)
  - item `Unknown object "Box 1".` (147 px) → `Result: Could not repair — Unknown object "Box 1".` (307 px)
  - item `No object with id #3.` (137 px) → `Result: Could not repair — No object with id #3.` (285 px)
  - item `"Group 1" is a group; ungroup it or target its objects.` (314 px) → `Result: Could not repair — "Group 1" is a group; ungroup it or target its objects.` (473 px, 90 % of body — longest known, single line)
- Longer engine sentences wrap at word boundaries inside the 528 px body (same as existing issue lines); never clip/ellipsize. Keep item and Result lines the same sentence.

## 6. Measurements (for the engineer's fit check)

- Dialog 560 px wide, body 528 px (`560 − 2×16`). Baseline measured `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.` = 484 px (fits one line; 482 px estimated).
- §4 residue lines: `...; flipped normals remain. Mesh is NOT watertight.` ≈ 553 px; `...; kernel rejected the repaired mesh. Mesh is NOT watertight.` ≈ 618 px; watertight-closing kernel variant ≈ 738 px. These wrap to two lines at word boundaries (clean, no clipping) — acceptable for the exceptional residue state; state the observed label height if the tester asserts single-line geometry.

## 7. Acceptance checks to add in `docs/phase3/ux.md` §16 follow-up (numbers next free, no renumbering)

- **73. Deep offer predicate (D-F8-1):** on sync (≤50k) and async (>50k) fixtures: clean/repaired/checked reports show **no** `Try deep repair (slower)` and only `Close`; partial/could-not reports show it left of `Close`, enabled when idle; a report with `remaining == 0` but not watertight / kernel-rejected also shows it (dragon-head class). Verify: a11y tree button set + geometry + report copy.
- **74. Honest zero-remaining copy (D-F8-3/D10):** no report shows `0 remaining` + non-watertight/kernel-rejected without the named residue; the §4 templates/categories apply; never `0 remaining (issues)`; closing clause follows §3. Verify: dialog text regexes + JSON precondition.
- **75. Repair error dialog (D-F8-2):** an `Err` on sync and async repair opens `Repair report — "{name}"` with no `Before:`/`After:` lines, one item line = plain capitalised sentence, `Result: Could not repair — {sentence}`, `Try deep repair (slower)` + `Close`; `Close` leaves the red error status; deep from the error dialog runs and replaces/re-renders honestly. Verify: a11y tree labels/buttons + status bar + deep click.
- **76. Busy rules across all dialog states:** while Repair/Deep repair is busy with any of states 1–4 open, the offer is disabled (inert), `Close` closes only the dialog, the busy card is above the modal with `Cancel operation`, and cancel restores the previous report with the offer re-enabled (existing checks 67/68/71/72 apply unchanged).

## 8. R1 baseline status (`362807b`)

FAIL — see [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md): UX-8-1 (deep offer missing after normal Repair on `dragon_head_1`, only `Close`), UX-8-2 (contradictory `0 remaining` + `NOT watertight` copy), UX-8-3 (repair `Err` gives red status only — code-inspected, no error fixture exercised on the dragon flow). R2 re-review verifies checks 73–76 after DR8-T2/T3 land.
