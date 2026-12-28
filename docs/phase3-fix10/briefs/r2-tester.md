# R2 brief — @application-tester — re-verify at `269d5fd` (F10-1 fix)

Repo `/home/sheppe/projects/fettle`, branch `main`, code pin **`269d5fd`** (`fix(app): keep export destination path visible in the status bar (F10-1)`; docs above may exist). Engineer reports: explicit flag exempting Export result lines from `status_display_names` folding, visible status = resolved `status_display`, tooltip + accessible name = full `self.status`; other lines keep UI-T4 folding; tests updated (`status_display_names_keep_file_names_and_non_paths`, new `export_status_flag_keeps_paths_and_next_status_folds_again`, `ui_fix16_export_destination` 5 passed); workspace 300 passed; SPDX 99/99; docs 27/27; release built.

## Do
1. Confirm the tree at the pin and rebuild release + `ui_harness` (+ `mesh_inspect`) as needed; re-run the six painted-status checks / `ui_fix16_*` cases and the full `phase3_fix10_gate.py`.
2. **Real-pointer after capture on `:20`** (`. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh`; app `./target/release/fettle-app`; kill `pkill -x fettle-app`): dialog `Save to` row on open, Browse to a folder outside cwd, export → the **visible** status bar reads `Exported "…" → /full/path/model.stl (12 tris).` (OCR + a11y); inside-cwd export → `out/model.stl` relative form. Save under `tools/verify/results/phase3-fix10/after/ui/` (new names, don't overwrite the pre-fix evidence).
3. **Regression:** confirm a non-Export status with a path still folds in the visible bar as UI-T4 intended (e.g. after opening a `.fettle` project: visible shows the display name, tooltip/accessible name the full message) — add or cite a check for it. Run `phase3_fix9_gate.py`, `phase3_fix8_gate.py`, `phase3_fix7_gate.py` at this pin (expected PASS, 80-case harness expectation) and `cargo test --workspace` (quote counts).
4. Update `docs/phase3-fix10/VERIFICATION.md`: after-fix results at `269d5fd`, F10-1 → CLOSED (or new findings), gate/harness/fix gates/real-pointer evidence, verdict **PASS** (or FAIL with findings). Commit explicit paths (`test(verify): …`, `docs(phase3-fix10): VERIFICATION …`), no push.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <verdict at 269d5fd; F10-1 closure; gate/harness/fix-gates/real-pointer>
FILES: <commits, evidence paths>
EVIDENCE: <quoted gate lines, painted status strings, shots>
FINDINGS: <ID, severity, status, repro>
QUESTIONS: <numbered + default>
NEXT: <what UX R2 / writer / coordinator do>
```
