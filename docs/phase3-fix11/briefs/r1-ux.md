# R1 brief — @ux-designer — DR11-T1 dialog footer / clipping contract + baseline

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `40e4a01`** (confirm). Read `docs/phase3-fix11/PLAN.md` + `TEAM_LOG.md` first (rulings **D-F11-1…5**). Deliverables: **`docs/phase3-fix11/UX_DELTA.md`** (contract — skeleton first, fill in as you measure), **`docs/phase3-fix11/UX_R1_REVIEW.md`**, `docs/phase3-fix11/shots/r1-*.png`, `docs/phase3/ux.md` updates (dialog footer rules + §16 checks starting at **87**).

## Owner report (screenshot `gate-garden-shell.png` — Import STL — units)
"Dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons." The attached capture itself shows the Import dialog intact — the defect is **state/size dependent**.

## Coordinator code read at `40e4a01` (`crates/app/src/lib.rs`)
- `show_dialog` (`7978–9235`): modal frame 16 px inner margin; header; `ScrollArea::vertical().max_height(max_h.max(120.0))` (`8047–8057`). **All dialogs except Keyboard shortcuts and Repair report draw their action row inside the ScrollArea** (Import `8066–8079`; Export incl. warning `Repair first`/`Export anyway`/`Cancel` and empty-scope; Cut; Hollow; Simplify; Emboss; Lithophane; About; Preferences; Save changes). Only Keyboard shortcuts (`9186–9196`) and Repair report (`9198–9232`) have footers outside the scroll.
- `max_h = (ctx.content_rect().height()*0.7).clamp(200,520)` (`8007`); wait — at the **min window 960×600** that is 420, at default 1280×800 it is 520; `modal.area.default_size((width, max_h+96)).sizing_pass(layout_changed)` (`8030–8034`); comment at `8131–8136` says a short first-pass row measure "clips the footer buttons below". `dialog_layout_key` (`1712–1746`) keys on dialog state + rounded viewport height — **not viewport width**. `dialog_width` per dialog (`1748–1762`): 480–560 px.
- Window: default **1280×800**, min **960×600** (`crates/app/src/main.rs:212–213`).
- Dialog state that changes content height: inline `dialog_error_label` lines (Cut/Hollow/Simplify/Emboss/Lithophane/Export error/…), Export watertight banner + 3-button row, Export `Save to` row (new in fix10), Simplify `Current: n triangles`, Emboss/ Lithophane hints/errors, Preferences tabs, Repair report items, long wrapped text at narrow width.

## R1 tasks
1. **Baseline on `:20`, real pointer** (`. /home/sheppe/.hermes/cache/scratch/fettle-fix11/desk.sh` → `DISPLAY=:20`, 1440×900; app `./target/release/fettle-app`; default window 1280×800; resize to 960×600 with your WM tools; kill only `pkill -x fettle-app`). Reproduce and record **concrete clipped-button cases** (`UX-11-1`): for each dialog you can open on a synthetic scene (Add ▸ Box / tiny STL) and each state you can reach — fresh open, inline error visible (submit invalid values), warning state (Export non-watertight), long content (Emboss/Lithophane/Preferences/Cut-Custom), long lists (Repair report) — at 1280×800 **and** 960×600: record a11y extents of buttons vs the modal's visible rect, screenshot crops. Note anything clipped, scrolled-away, or jump-clipped on the first frames (capture a few rapid frames if you can). If pointer reach is hard for some dialog, use the widget harness + code read and mark evidence level.
2. **Contract (`UX_DELTA.md`) — normative for the engineer:**
   - **Standard dialog structure:** header (title + separator) · scrollable body (fields, text, banners, inline errors) · **fixed header/footer**: the action row(s) live **outside** the scroll area at the bottom of the modal, always visible, right-aligned like today (`dialog_row`). Applies to every dialog, including Export's watertight-warning 3-button row (`Repair first` / `Export anyway` / `Cancel`) and Repair report's `Close` / `Try deep repair (slower)` and Keyboard shortcuts' `Close` (already outside — keep).
   - **Body scroll:** when the body exceeds the space left by header + footer + modal margins inside the viewport, the body scrolls (visible scrollbar per existing egui settings), header/footer stay fixed; error lines and warning banners are body content (must not push the footer out of the modal).
   - **Height policy:** modal height = content height (header + body + footer + margins) capped so the whole modal fits inside the viewport with a modest top/bottom margin at the smallest supported window (960×600). State the required numbers (e.g. modal never taller than viewport − 2×12 px; body gets the remainder; no dialog taller than that even with an error line). Check whether `max_h = 0.7*height` (today) should remain the body cap or whether the modal should use the full available height — decide and give exact rule/measurements at 1280×800 and 960×600.
   - **No jump/clip:** modal geometry matches content from the first rendered frame and after any content change (error line appears, warning banner, tab switch, width-driven re-wrap, window resize both directions). State the acceptance in measurable terms (e.g. every button rect fully inside the modal rect, bottom margin ≥ 12 px, on frame 1 and after N frames, at 1280×800 and 960×600).
   - **What does NOT change:** dialog copy, field order/types, validation wording, dialog widths (480/520/560) unless a concrete case needs otherwise, button labels/order/primary-secondary styling, keyboard (Enter submits, Esc/focus), modal scrim, no new dialogs, no CLI/engine changes. Error lines stay in the body above the footer.
   - Note the **existing trap**: Export's `Save to` row min-height comment (`8131–8136`) — the sizing-pass/first-frame rule must make that workaround unnecessary or keep it consistent; say what the engineer must verify.
3. **`docs/phase3/ux.md`:** update the dialog/modal spec wording (fixed footer, body scroll, height policy) and add §16 checks **87+** in the existing format (e.g. 87 all dialog buttons inside the modal at 1280×800 and 960×600; 88 tall body scrolls with footer fixed; 89 error line/banner doesn't move the footer; 90 first-frame + resize geometry), status `R1 baseline`.
4. **`UX_R1_REVIEW.md`:** baseline verdict FAIL at `40e4a01`, `UX-11-1` (P1) with the concrete repro cases (dialog × size × state × extents), evidence levels, shots list.

## Rules & owned paths
- Own `docs/phase3/ux.md`, `docs/phase3-fix11/UX_*.md`, `docs/phase3-fix11/shots/**`. Do NOT edit code/tests/PLAN/TEAM_LOG/RULINGS/VERIFICATION.
- Skeleton early; patch as you measure; OCR/a11y/pixel evidence (no reliance on vision); never claim what you didn't observe. `desk.sh` → `:20`; kill the app only with `pkill -x fettle-app`; no recursive deletes; scratch fixtures under `/home/sheppe/.hermes/cache/scratch/fettle-fix11/`.
- Commit explicit paths, no push, `docs(phase3-fix11): UX delta + baseline review (R1)`; sibling commits may interleave.
- Report:
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline verdict; concrete clipped cases found; contract: structure, height policy, numbers>
FILES: <commit, shots, docs>
EVIDENCE: <pointer observations, extents, measurements at 1280×800 and 960×600>
FINDINGS: <UX-11-1… severity, expected vs actual, repro>
QUESTIONS: <numbered + default>
NEXT: <what R2 must verify>
```
