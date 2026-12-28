# R2 brief — @software-engineer — fix F10-1: the visible status bar strips the export path

Repo `/home/sheppe/projects/fettle`, branch `main`, head `31f8b31` (your code pin `70e4929`). Tester R1 verdict at `70e4929`: **FAIL, 1 P1 open — F10-1** (dialog half confirmed PASS: UX checks 83–85; only the painted status line fails). Read `docs/phase3-fix10/VERIFICATION.md` §F10-1 + `docs/phase3-fix10/RULINGS.md` (new rulings below) + `UX_DELTA.md` §4.

## F10-1 (P1, OPEN at `70e4929`)
The dialog works, `status_message()` holds the right string, but the **painted status bar** (and its accessible name) still collapses paths. Root cause: `status_bar` renders `let display = status_display_names(&self.status);` (`crates/app/src/lib.rs:5841` at `70e4929`; helper `185–218`), which folds every whitespace token containing `/` or `\` to its `file_name()`. So after export the user still sees `Exported "Box 1" → model.stl (12 tris).` (or `→ out.stl`, `→ typed.stl`) for outside-cwd, inside-cwd, Browse and typed-absolute exports. The existing unit test `status_display_names_keep_file_names_and_non_paths` (`~9780`) even pins the old folded Exported expectation. Tester's painted checks: `f16_onopen_status_visible_full_path`, `f16_browse_status_visible_full_path`, `f16_abs_status_visible_full_path`, `f16_status_out_status_visible_full_path`, `f16_status_in_status_visible_relative`, `f16_status_abs_inside_status_visible_relative` (harness `ui_fix16_*`).

## Rulings (coordinator, answering tester Q1/Q2)
- **D-F10-7 — Export result lines are exempt from the status-bar display-name fold; other lines keep it.**
  - Visible left-zone status text for an **Export result line** = the resolved `status_display` from `resolve_export_destination` (cwd-relative inside cwd, full absolute outside, per UX_DELTA §4) — **not** folded to the bare file name. Hover tooltip and accessible name stay the full message string (`self.status`). Overflow is handled by the existing `Label::truncate()` + tooltip.
  - **All other** status lines keep the UI-T4 display-name folding (`Opened …`, `Cannot read …`, etc.) — do not change `status_display_names` semantics for them; keep those unit-test expectations.
  - Prefer a small explicit state flag over prefix sniffing: e.g. a `status_keep_paths: bool` field set by a helper used only where `try_export` sets the export success line (the `Exported …` result, including the `— warning: not watertight.` variant if it goes through the same line), reset to `false` by every other `set_status` call (and on busy/dismiss paths as appropriate). Make sure the flag cannot leak onto a later unrelated status.
  - Update the unit test: keep the `Opened …` / `Cannot read …` / non-path expectations; change the `Exported …` expectation to the **unfolded** full-path render of an export status, and add a direct test for the flag/rendering path (export status keeps paths; a following normal status folds again). If the status label's accessible name comes from the folded render, ensure it reports the full unfolded line.
- **D-F10-8 — fix7/fix8/fix9 gates run at the fix-round code pin** (tester Q2) — you don't need to run them; the tester re-verifies at your new pin.

## Do
1. Implement D-F10-7 in `crates/app/src/**` (app-only; don't touch `tools/verify/**` or `docs/**`).
2. Make the 6 painted-status checks in `tools/verify/ui_harness/src/fix16.rs` pass (read what they expect: `ui_fix16_export_destination.rs` tests in your crate mirror state-level behaviour; the harness asserts the *painted* label text). The expected painted strings: outside-cwd `Exported "f16_cube" → /abs/…/model.stl (12 tris).`; inside-cwd `Exported "…" → out/model.stl (12 tris).` (cwd-relative, no `./`); typed-absolute under cwd → cwd-relative.
3. Gates to quote on your new commit: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `python3 scripts/check-license-headers.py`; `cargo xtask layers`; `python3 tools/verify/phase4/check_docs.py`; `cargo build --release -p fettle-cli -p fettle-app`; plus your `--test ui_fix16_export_destination` suite.

## Rules
- Standing orders: well-written, robust, SECURE code; iterate — self-review the diff as a hostile reviewer and re-run until a full pass finds nothing material. Keep the change small and explicit; no string-sniffing hacks if a flag is clearer; no behavior change to other status messages, other dialogs, CLI or engine.
- Commit explicit paths (`fix(app): keep export destination path visible in the status bar (F10-1)`), no push; scratch `/home/sheppe/.hermes/cache/scratch/fettle-fix10/engineer/`; kill the app only with `pkill -x fettle-app`; no recursive deletes.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <root fix + what changed; strings/behaviour unaffected; tests>
FILES: <commit hash + subject, files>
EVIDENCE: <gates quoted; ui_fix16 test run; any manual check>
CHANGES THE TESTER MUST RE-BASELINE: <if any — expected none beyond F10-1>
QUESTIONS: <numbered + default>
NEXT: <what tester re-verifies>
```
