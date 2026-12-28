# R1 brief — @software-engineer — DR10-T2 Export dialog destination visibility

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `98df73d`** (confirm with `git log --oneline -1`). Read `docs/phase3-fix10/PLAN.md` + `TEAM_LOG.md` first (rulings **D-F10-1…5**). The @ux-designer is writing `docs/phase3-fix10/UX_DELTA.md` in parallel — **when it exists, its strings/layout are normative** (read it before finalising; otherwise use the defaults here and list every string/behaviour for UX to confirm). @application-tester is building the baseline harness in parallel — don't edit `tools/verify/**` or `docs/**`.

## Owner feedback (2026-12-26) — screenshot `rose-pine-beach.png`
Export dialog: after `Browse…` only the file name is shown, no folder/path. Owner wants the destination folder visible "even when it first opens" — it's confusing where the export goes.

## Coordinator baseline read at `98df73d` (verify, don't assume)
- `ExportDlg` (`crates/app/src/lib.rs:450–457`) carries hidden `browse_dir`; body `7917–7941` renders only `File name` + `Browse…`; `Browse…` stores `file_name() = basename`, `browse_dir() = parent` (`7928–7939`).
- `open_export_dialog` (`2948–2973`): `browse_dir = self.project_dir`, `file_name = model.<ext>`. `project_dir` starts as cwd (`1858`), updated to parent of last open/import/save (`2761, 2870, 2938, 3353, 3566`).
- `try_export` (`3450–3520`): `path = abs(file_name) ? file_name : (browse_dir || project_dir).join(file_name)`; `display` = abs name as typed, else cwd-relative when under cwd, **else bare `file_name`** (status prints no folder for outside-cwd exports). Engine: `Exported "X" → {display} (N tris).` (`crates/scene/src/engine.rs:2822–2828`).
- Dialog inner width **488 px** (`dialog_width` `1543–1556`, `7808–7810`); `truncate_middle` helper at `1410`; `File name` autofocused, Enter submits; `Repair first` runs repair and returns to the dialog (check the destination row survives that refresh — `try_export` mutates `dlg`, check whether the dialog is rebuilt and whether `browse_dir`/the row are preserved).
- Test seams: `FileDialog`/`QueueFileDialog` (`252–300`); existing export UI tests `crates/app/tests/ui_t8.rs:101,214,456`, `ui_flow.rs:188–210`, `ui_dialogs.rs:188+`, `ui_t9_t10.rs:449`.

## Deliver (DR10-T2)
1. **Destination row in the Export dialog** per UX_DELTA.md: visible on first open (the resolved folder — project/last folder; never blank or `"."`), updated after `Browse…`, and following the rule for `File name` edits (relative name keeps folder; relative subpath shows effective folder; **typed absolute path wins** and the row shows its folder; empty/whitespace `browse_dir` → project_dir fallback). Shown in **all** export dialog states (normal, watertight warning with `Repair first`/`Export anyway`/`Cancel`, empty-scope). Truncation for long paths + full path via tooltip/accessible text per UX (488 px inner width — no silent clip/overflow). Keyboard flow unchanged (`File name` autofocus, Enter submits).
2. **One resolver = displayed == written (D-F10-1).** Introduce a small pure helper (e.g. `resolve_export_destination(dlg, project_dir) -> ExportDestination { path, folder_display, status_display }` or similar) and use it for the dialog row **and** `try_export`'s `path`/`display`, so the visible destination can never drift from the written path. Keep write-path semantics unchanged for all existing inputs (absolute name wins; `browse_dir` else `project_dir`; same join; no normalization that changes where bytes land).
3. **Post-export status (D-F10-2):** keep the cwd-relative `display` when the destination is under the working directory; for any other destination show the **full absolute path** instead of the bare file name. Exact wording/elision per UX_DELTA (default: `Exported "X" → /abs/dir/name.stl (N tris).`).
4. **Tests:** resolver unit tests (under-cwd relative, outside-cwd absolute, absolute `File name`, relative subpath, empty `browse_dir`, whitespace `browse_dir`, project_dir `"."`/relative); UI tests in `crates/app/tests/` (row text on open with a set `project_dir`; after injecting a Browse path via `QueueFileDialog::push_paths` the row shows the new folder and export writes there; typed absolute path updates the row; outside-cwd export status contains the full path; long path truncation shows the ellipsis and the tooltip carries the full path if UI-testable). Update any existing assertions that pinned the old bare-name display; report each changed expectation.
5. **Gates you run (quote output):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-license-headers.py`, `cargo xtask layers`, `python3 tools/verify/phase4/check_docs.py` (27/27), `cargo build --release -p fettle-cli -p fettle-app`.

## Standing orders
**Produce well-written, robust, and SECURE code.** Well-written: idiomatic, consistent with the repo, names say what things are, small cohesive units, no dead code, comments explain why. Robust: validate inputs (empty/non-UTF8/whitespace paths, Windows separators, `~` not expanded), handle edge cases/partial failure, no silent failures, include a test that would fail if the change regressed. SECURE: treat input as hostile (no shell interpolation of paths, no path traversal surprises beyond what the user typed, no secrets in logs/commits), least privilege, safe defaults, minimal deps.
**Iterate on the code to produce the best possible result.** First working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run tests, review again until a full pass finds nothing material. Report what each pass changed.

## Rules
- Owned paths: `crates/app/src/**`, `crates/app/tests/**` (app-only change; no CLI/engine/core edits unless the UX contract truly requires one — then flag it). Do NOT touch `tools/verify/**` or `docs/**`. Commit incrementally (explicit paths), no push; sibling commits interleave — stack yours. Keep the tree shippable after each commit.
- Scratch `/home/sheppe/.hermes/cache/scratch/fettle-fix10/engineer/`; screen helper `. …/fettle-fix10/desk.sh` (DISPLAY `:20`); kill the app only by exact name `pkill -x fettle-app`; no recursive deletes. Never commit owner files / test artifacts.
- Report **all changed labels/copy/strings the tester must re-baseline**.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <what the dialog shows and when; resolver shape; status path rule; truncation/tooltip; repair-first state>
FILES: <commits (hash + subject), files>
EVIDENCE: <tests + gates quoted; release build; manual check if any>
CHANGES THE TESTER MUST RE-BASELINE: <strings/labels/behaviours/old expectations changed>
QUESTIONS: <numbered + default>
NEXT: <what tester/UX verify>
```
