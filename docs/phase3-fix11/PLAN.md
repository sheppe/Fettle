# Phase 3.8-fix 4 (phase3-fix11) — Dialogs: never clip the action buttons

> **Owner report (screenshot attached `gate-garden-shell.png`, the `Import STL — units` dialog):** "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons. I've attached a screenshot that shows the issue."
> **Protocol:** `goal-coding-team` — coordinator scopes/briefs/verifies; ux-designer owns the contract + baseline; software-engineer implements; application-tester verifies independently; technical-writer documents.
> **Baseline pin:** `40e4a01` (current `main`; code at phase3-fix10 pin `269d5fd`; release binaries current).

---

## What the coordinator found at `40e4a01`

The attached capture itself shows the Import dialog complete (border + 16 px margin below the buttons — coordinator pixel check: dialog 482×250, `Import` button bottom 238, dialog bottom border 255). So the defect is **state- and size-dependent**, and the code shows two structural causes:

1. **Dialog action rows live inside the scrolling body.** `show_dialog` (`crates/app/src/lib.rs:7978–9235`) wraps the whole dialog body in `egui::ScrollArea::vertical().max_height(max_h.max(120.0))` (`8047–8057`). Only **Keyboard shortcuts** and **Repair report** render their footer rows *outside* the scroll (`9186–9232`). **Every other dialog renders its action row inside the ScrollArea** — Import (`8066–8079`), Export (normal, watertight-warning `Repair first`/`Export anyway`/`Cancel`, empty-scope), Cut, Hollow, Simplify, Emboss, Lithophane, About, Preferences, Save changes. Once the content is taller than `max_h`, the buttons sit below the fold / scroll away / are clipped — "in some cases".
   - `max_h = (ctx.content_rect().height() * 0.7).clamp(200.0, 520.0)` (`8007`). Window default 1280×800, **min 960×600** (`crates/app/src/main.rs:212–213`): at 600 px height `max_h = 420`, at 800 px `520`; dialog content that grows (inline `dialog_error_label` lines, the watertight banner, the new `Save to` row, hints) crosses that cap → buttons push past the visible area.
2. **Sizing pass / stale height.** The modal uses `default_size((width, max_h + 96.0)).sizing_pass(layout_changed)` (`8030–8034`); the Export `Save to` row carries a comment about a first-pass measurement that "clips the footer buttons below" (`8131–8136`). `dialog_layout_key` (`1712–1746`) keys on dialog state + `viewport_h` rounded — **not viewport width** — so a resize that re-wraps text (content height change) or content growth not represented in the key can leave the modal at a stale height with the footer outside the allocated area.
- `dialog_width` per dialog (`1748–1762`, 480–560 px), fixed; `dialog_row` right-aligns the action buttons inside whatever `ui` it gets (inside the scroll for most dialogs).

## Hypotheses (for @ux-designer / @application-tester to reproduce and pin down)

- **H1** Dialogs whose content exceeds `max_h` (Emboss, Lithophane, Preferences, Export in warning state, Cut with custom plane fields, any dialog with an inline error line) clip or scroll away their action row at 1280×800 and/or 960×600 — the main "in some cases" mechanism.
- **H2** A dialog state change or window resize that changes wrapped content height (e.g. narrow window → longer wrap, error lines appearing) leaves the modal at the old height → buttons clipped below the frame.
- **H3** First-frame sizing pass can render the buttons clipped for the first frame(s) (measure button rects inside the modal rect per frame from the frame the dialog opens).
- **H4** At small window heights the modal (`max_h + 96`) can exceed the viewport → bottom clip even when the body fits (e.g. 600-high window: 520+96 = 616 > 600; `max_h` min 200 → 296, ok).

## Tickets

| Ticket | Owner | What |
|---|---|---|
| **DR11-T1** | @ux-designer | Baseline on `:20` + `docs/phase3-fix11/UX_DELTA.md`: find and document the concrete clipped-button states (dialog × window size 1280×800 and 960×600 × state: fresh open, error line visible, warning state, long lists) with extents; then the contract: **every dialog action row is a fixed footer outside the scroll**, body scrolls (with scrollbar) when needed, modal never taller than the viewport, dialog heights/widths policy, error lines/banners stay in the body, focus/keyboard unchanged; update `docs/phase3/ux.md` per-dialog spec wording + §16 checks starting at **87**; `UX_R1_REVIEW.md`, `shots/r1-*.png`; finding `UX-11-1`. |
| **DR11-T2** | @software-engineer | Implement per contract: restructure `show_dialog` so **all** dialogs render their action row(s) in a footer outside the ScrollArea (reuse the Keyboard shortcuts / Repair report pattern; multiple button rows in Export's warning state must stay together/applicable), modal height fits content up to the available viewport height (header + body + footer + margins), body ScrollArea takes the remaining height and scrolls; fix sizing/first-frame and stale-height behaviour (viewport width/height deps, layout key completeness, no clipped frame); app-only; tests for every dialog: button rects inside the modal rect at 1280×800 and 960×600, first frame, after error line appears, after window resize, tall-body scroll keeps the footer visible. |
| **DR11-T3** | @application-tester | Baseline at `40e4a01` (find and record the concrete clipping cases with the real app on `:20` + widget harness; negative self-test), harness cases `ui_fix17_*` (footer visibility across dialogs/window sizes/states, tall body scroll, resize, first-frame), gate `tools/verify/phase3_fix11_gate.py`, after-fix verification at the code pin (gate, harness 0 skipped, workspace tests, fix10/9/8/7 regression gates, real-pointer `:20` captures), `docs/phase3-fix11/VERIFICATION.md`. |
| **DR11-T4** | @technical-writer | Close-out: `docs/user-guide.md` (if dialog behaviour wording needs it), `CHANGELOG.md`, `docs/phase3-fix11/CLOSEOUT.md`, `check_docs.py` 27/27. |

## Rulings

- **D-F11-1 — Action buttons are never hidden or clipped.** Every dialog's action row(s) (Cancel/primary, Export's `Repair first`/`Export anyway`/`Cancel`, Repair report's `Close`/`Try deep repair (slower)`, Keyboard shortcuts' `Close`, …) are pinned in a non-scrolling footer and fully visible inside the dialog on every frame, at every supported window size (min 960×600, default 1280×800, 1440×900), without scrolling — regardless of body content (error lines, banners, hints, long lists).
- **D-F11-2 — Only the body scrolls; the modal fits the viewport.** When content exceeds the available height, the body gets a vertical scrollbar (scroll wheel/keys/drag work) while header and footer stay fixed. The modal (header + body + footer + margins) never extends past the viewport; height is content-sized up to the available space. Footer stays at the dialog's bottom; buttons stay right-aligned via `dialog_row` as today.
- **D-F11-3 — No stale or first-frame clipping.** The modal's height/geometry matches its content from the first rendered frame (no visible jump-clip) and re-measures when the viewport size or any in-dialog content changes (including width-driven re-wrap, inline error lines, warning banner, tabs). `dialog_layout_key` / sizing pass must cover what actually changes content height.
- **D-F11-4 — Scope: dialog chrome/layout only.** No copy changes, no field/behaviour/validation changes, no dialog width changes unless UX documents a concrete clipping case that width fixes, no CLI/engine changes, no changes to non-dialog UI. Dialog bodies' content order stays as is (error lines in the body above the footer).
- **D-F11-5 — Baseline before fix.** Tester/UX reproduce at least one concrete clipped-button case at `40e4a01` (state + window size + rects); new harness checks fail at baseline (negative self-test); after-fix verified on `:20` + harness.
- **D-F11-6 — Right-sized verification (owner, 2026-12-28).** This is a dialog-layout change: the tester verifies the **dialog geometry checks** (fix11 harness cases, real-pointer `:20` captures at 1280×800 and 960×600, resize, error/warning states) and **whatever else the diff actually touches** (e.g. `show_dialog` chrome shared by every dialog → the workspace UI tests that drive dialogs, the engineer's new dialog tests). Do **not** re-run the unrelated feature regression gates (fix7/fix8/fix9/fix10 gates, boolean/repair/export sweeps) or the whole product surface unless the diff goes outside dialog chrome. Cheap hygiene checks (fmt/clippy/tests, docs 27/27, SPDX, layers) stay because the change lands on `main`.

## Definition of done

1. Every dialog (Import STL — units, Export — normal/warning/empty states, Cut — axis/custom, Hollow, Simplify, Emboss, Image to Lithophane, About Fettle, Preferences, Keyboard shortcuts, Repair report — normal/deep-offer/error/long list, Save changes?) shows all its action buttons fully inside the modal on the first frame and in every state at 1280×800 and 960×600 (and at 1440×900); tall content scrolls inside the body with the footer fixed and visible.
2. Window resize while a dialog is open re-lays out correctly (no clipped/clipped-after-resize buttons at 960×600 ↔ 1280×800 both ways).
3. Inline error lines and warning banners never push the footer out of the dialog.
4. Tests: new unit/widget tests for the above and the existing workspace UI tests that drive dialogs green; fmt/clippy/SPDX/layers/docs; `phase3_fix11_gate.py` PASS (fix11 cases + affected tests, per D-F11-6 — no unrelated feature regression gates) + negative self-test at `40e4a01`; fix11 harness cases run, 0 skipped.
5. UX real-pointer review PASS (checks 87+); tester 0 open P0/P1/P2; docs updated; `STATUS.md`; push.

## Rounds

- **R1** — ux baseline + contract (T1), engineer implementation (T2), tester baseline/harness/gate (T3), in parallel.
- **R2** — tester after-fix verification + UX real-pointer review; fix round for findings.
- **R3** — writer close-out (T4), coordinator final gate, STATUS, push.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/app/src/**`, `crates/app/tests/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix11/VERIFICATION.md` |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix11/UX_*.md`, `docs/phase3-fix11/shots/**` |
| @technical-writer | `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix11/CLOSEOUT.md` |
| @coordinator | `docs/phase3-fix11/{PLAN,TEAM_LOG,RULINGS,STATUS}.md`, `docs/phase3-fix11/briefs/**`, commits |

## Scratch & screen

`/home/sheppe/.hermes/cache/scratch/fettle-fix11/` (fresh; `desk.sh` there → `DISPLAY=:20`, Xvnc `:20 1440×900` alive). App `./target/release/fettle-app`; kill only `pkill -x fettle-app`. The window default is 1280×800, min 960×600 — resize with the WM/window tools for the small-size checks. Fixtures: synthetic (Box, tiny STLs) under scratch; never commit owner files.
