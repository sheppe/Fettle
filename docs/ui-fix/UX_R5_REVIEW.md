# UI-1 Round 5 Final Review — T9 selection/gizmo, T10 Simplify, dialogs, R4 fixes

**Reviewer:** @ux-designer · **Round:** 5 (final visual pass) · **Reviewed code:** `95627ed` (R3-1-PROPS / T8-D1 / T7-D1 fixes) + `6cfb473` (UI-T9 + UI-T10) at repo HEAD `5e1d1e6` (TEAM_LOG docs commit) · **Desktop:** XFCE virtual desktop display `:20` (1440×900), window-only captures, helper `desk.sh`.

**Binary note:** rebuilt `target/release/fettle-app` from HEAD before capture (`cargo build --release -p fettle-app`); `strings … | grep -c "Set target"` → `1`. All R5 captures are from the rebuilt `6cfb473` tree. No code/tools were edited by UX.

**Capture artefact:** the black rectangle at bottom-centre of window-only 1280×800 captures is the known `import -window` artefact; ignored.

**Progress note:** this file is committed incrementally; captures are appended as they are reviewed, with the final verdict and `Open P0/P1` count at the end.

---

## Captures saved so far (all under `docs/ui-fix/shots/`)

- T7 fixes: [`r5-t7-1280.png`](shots/r5-t7-1280.png) (empty, hint visible), [`r5-t7-960.png`](shots/r5-t7-960.png) (960×600, hint visible)
- Shrink-wrap dialogs: [`r5-pref.png`](shots/r5-pref.png), [`r5-shortcuts.png`](shots/r5-shortcuts.png), [`r5-about.png`](shots/r5-about.png)

---

## Sections pending review (captured in this round, to append)

- T9 selection before/after, rim, Objects row, chip, multi-select, gizmo Move/Rotate/Scale, 960 selected.
- T10 Simplify Keep ratio / Set target / validation error / 960.
- R3-1 inline validation persistence.
- Remaining T8 dialogs: Export, Cut, Hollow, Emboss, Image to Lithophane, Import STL, Repair report, Save changes?; dialog inline error.
- Final verdict table, new P0/P1 defects, P2 notes, `Open P0/P1: <n>`.
