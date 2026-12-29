# Phase 3.8-fix 4 (phase3-fix11) — TEAM_LOG

## 2026-12-28 — Scope (owner report: dialogs cut off buttons in some cases)

- **Owner (screenshot `gate-garden-shell.png`, Import STL — units):** "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons."
- **Coordinator read at `40e4a01`:** the attached capture itself shows the Import dialog intact (pixel check: dialog 482×250, `Import` bottom 238, border 255 → state/size-dependent defect). Causes located in `crates/app/src/lib.rs`: `show_dialog` (`7978–9235`) puts the whole body + action rows inside `egui::ScrollArea::vertical().max_height(max_h.max(120.0))` (`8047–8057`) for every dialog except Keyboard shortcuts and Repair report (their footers sit outside at `9186–9232`); `max_h = (ctx.content_rect().height()*0.7).clamp(200,520)` (`8007`) — at the min window 960×600 that is 420 px; `modal.area.default_size((width, max_h+96)).sizing_pass(layout_changed)` (`8030–8034`) with a comment that a short first-pass measure "clips the footer buttons below" (`8131–8136`); `dialog_layout_key` (`1712–1746`) hashes dialog state + rounded viewport_h but not viewport width; `dialog_width` 480–560 (`1748–1762`). Window default 1280×800, min 960×600 (`crates/app/src/main.rs:212–213`).
- **Plan committed:** `PLAN.md` — tickets **DR11-T1** (ux baseline + contract), **DR11-T2** (engineer), **DR11-T3** (tester), **DR11-T4** (writer); rulings **D-F11-1…5** (fixed footer for every dialog; only body scrolls; modal fits viewport; no stale/first-frame clipping; scope = dialog chrome; baseline before fix).
- **Scratch:** `/home/sheppe/.hermes/cache/scratch/fettle-fix11/` with `desk.sh` → `:20`.
- **Status:** R1 being dispatched to @ux-designer, @software-engineer, @application-tester.

## 2026-12-28 — Owner steer: right-sized verification (D-F11-6)
- Owner: for a dialog-size change, the tester need not check every feature — test the dialog box sizes (and anything else the diff actually touches).
- Ruling **D-F11-6** added to `PLAN.md`: after-fix verification = fix11 dialog-geometry harness cases + real-pointer `:20` captures at 1280×800 / 960×600 / resize / error+warning states + affected tests (all workspace UI tests that drive dialogs, engineer's new tests) + cheap hygiene checks; **no** fix7/fix8/fix9/fix10 regression gates or unrelated feature sweeps unless the diff leaves dialog chrome. Negative self-test at `40e4a01` stays. R2 tester brief will carry this (R1 baseline run continues as briefed).
