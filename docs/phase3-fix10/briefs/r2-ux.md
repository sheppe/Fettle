# R2 brief — @ux-designer — real-pointer verification of checks 83–86 at `269d5fd`

Repo `/home/sheppe/projects/fettle`, branch `main`, **code pin `269d5fd`** (F10-1 fix; docs/tests above are verification-only; tree clean). Read `docs/phase3-fix10/RULINGS.md` (D-F10-6/7/8), `VERIFICATION.md` (R2 PASS at `269d5fd`), and your own `UX_DELTA.md`. Tester evidence: `tools/verify/results/phase3-fix10/after_r2/` and `after/ui/` (`r2_*` captures; harness 80/80, 591/591, gate 8/8 checks).

## What shipped after your R1
- Destination row implemented per your contract (`70e4929`), plus the R2 fix (`269d5fd`) for F10-1: the **painted status bar** was still folding the path via the UI-T4 `status_display_names` rule; now **Export result lines are exempt** from that fold (explicit flag; visible text = resolved `status_display`: cwd-relative inside, full absolute outside; hover tooltip + accessible name = full message). **All other status lines keep the UI-T4 fold** (e.g. `Opened scene.fettle …` painted = display name, tooltip/a11y = full message; D-F10-7).
- Tests confirm: painted outside-cwd `Exported "…" → /abs/…/model.stl (12 tris).`; inside-cwd `… → target/…/model.stl (12 tris).`; typed-absolute under cwd relative; fold regression for Opened; long-path row ellipsis + tooltip; `Repair first` retention; `Save to` row in all states.

## R2 tasks (real pointer on `:20`)
1. Verify checks **83–86** end-to-end with the real pointer on `269d5fd` (`. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh`; app `./target/release/fettle-app`; kill only `pkill -x fettle-app`; save `shots/r2-*.png`):
   - **83** — fresh app → `File ▸ Export…`: `Save to` row visible on the first frame, directly under `File name`, above `Format`, value = absolute project/last folder; open/import a file first → row follows that file's folder. Check a11y nodes (row label + value), help text absent, no extra focus stop, `File name` still autofocused / Enter submits.
   - **84** — `Browse…` to another folder (native dialog) → row updates to the chosen parent, `File name` = base name; type a relative subpath (`sub/part.stl`) → row shows `…/sub`; type an absolute path → row shows its parent, field text untouched; plain base name edit keeps the row; export writes to the displayed folder each time.
   - **85** — long destination folder: row middle-truncates (≤56 chars / ≤420 px), `/`-prefix + folder-name tail kept, hover tooltip = full path, accessible name = full path, no wrap/clip/overflow inside the 488 px dialog at 1440×900; repeat in the watertight-warning state (`Repair first`/`Export anyway`) and the empty-scope state if reachable.
   - **86** — export outside cwd → visible status reads `Exported "…" → /full/path/model.stl (N tris).`; export inside cwd → cwd-relative `… → out/model.stl (N tris).`; tooltip + accessible name = full; the auto-hide/truncation behaviour of the status bar at 1440×900; confirm a non-Export status (`Opened …`) still folds its painted text (UI-T4 intact, D-F10-7).
2. **Docs:** reflect the D-F10-7 exception in `docs/phase3/ux.md` — amend the Export dialog spec / check 86 wording (and add one clause noting the exception to the UI-T4 display-name rule) so the spec is unambiguous; amend `UX_DELTA.md` §4 with a short "D-F10-7 amendment" line. (Do not rewrite the historical `docs/ui-fix/UX_SPEC.md`.)
3. Update `docs/phase3/ux.md` §16 status lines for 83–86 → `R2 PASS (269d5fd)` with evidence pointers; write `docs/phase3-fix10/UX_R2_REVIEW.md` (verdict, per-check table, **UX-10-1 CLOSED** status, any new `UX-10-2…` with expected/actual + repro, evidence levels, shots list); commit explicit paths (`docs(phase3-fix10): UX R2 review …`), no push.
4. `python3 tools/verify/phase4/check_docs.py` stays 27/27.

## Rules
- Real-pointer evidence where feasible; label anything that is harness/CLI/code-read instead. No claims without observation. Owned paths: `docs/phase3/ux.md`, `docs/phase3-fix10/UX_*.md`, `docs/phase3-fix10/shots/**` — do not edit code/tests/VERIFICATION/PLAN/RULINGS/TEAM_LOG.
- Report:
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <verdict at 269d5fd; checks 83–86 status; UX-10-1 closure>
FILES: <commit, shots, docs>
EVIDENCE: <pointer observations, a11y/pixels/OCR, extents>
FINDINGS: <UX-10-2… severity, expected vs actual, repro>
QUESTIONS: <numbered + default>
NEXT: <writer / coordinator close-out items>
```
