# Phase 3.8-fix 3 (phase3-fix10) — close-out: Export destination visibility

**Owner feedback (2026-12-26, screenshot `rose-pine-beach.png`):** "on the export dialog, when we browse and choose the file name to export to, we only show the actual file name and not the path in that dialog… it would be useful for users to be able to see the path that the file's being saved to, even when it first opens as it's a little bit confusing as to where it's going to export it to." **Code pin:** `269d5fd` (`fix(app): keep export destination path visible in the status bar (F10-1)`), on top of `70e4929` (`fix(app): show resolved export destination and full outside-cwd status path (DR10-T2)`). **Baseline:** `98df73d`. **Review HEAD:** `72d7e6e` (docs/tests only above the pin). **Status:** PASS — 0 open P0/P1/P2.

## What changed for users

- **`Save to` row in the Export dialog.** A read-only row directly under `File name` and above `Format` shows the resolved absolute destination folder from the first frame — the project/last folder on open (a fresh launch shows the app's working folder), updated immediately after `Browse…` and live as `File name` changes. A plain base name keeps the folder; a relative subpath (`sub/part.stl`) shows the effective folder (`…/sub`); a typed absolute path wins (the row shows its folder and the `File name` text is not rewritten); resolution is lexical (no `~` expansion or symlink canonicalisation); blank/relative `browse_dir` falls back to the project folder, then the working directory. One resolver `resolve_export_destination` feeds both the row and `try_export`, so the folder shown is always the parent of the file written.
- **Every dialog state, no keyboard change.** The row is present in the normal, watertight-warning (`Repair first` / `Export anyway` / `Cancel`) and empty-scope (`Nothing to export — the scene is empty.`) states and survives `Repair first`; it is a Label (no focus stop, not selectable), `File name` stays autofocused and Enter still submits. `Browse…` remains the native OS save picker; to change the folder use `Browse…` or type a path in `File name` (the row is display-only; a folder that does not exist still gives the existing write-error message).
- **Long folders stay readable.** Folders longer than 56 characters or 420 px are middle-truncated (`…`, keeping the leading `/` and the folder-name tail; measured 364×16 px ≤ 420×16 on a 163-char folder), single line, never clipped silently; the full path is in the hover tooltip and the accessible name.
- **Post-export status names the real destination.** `Exported "{name}" → {path} ({n} tris).` (engine format unchanged) now resolves `{path}`: **cwd-relative** inside the working directory (`out/model.stl`, no leading `./`, including a typed absolute path under cwd), otherwise the **full absolute path** — never the bare file name. The visible status bar shows that path (export result lines are the one explicit exception to the UI-T4 display-name fold, D-F10-7; hover tooltip and accessible name carry the full message; very long lines are visually end-truncated with the full message in the tooltip). All other status lines keep the display-name fold (`Opened scene.fettle — …` paints the file name, tooltip/accessible name the full path).

## Scope

- Export flow only (D-F10-4): app-only change (`crates/app/src/lib.rs`, new `crates/app/tests/ui_fix16_export_destination.rs`); general code, no file special-casing.
- **What did NOT change:** the file written for any given input (same location, same bytes), JSON schemas/fields, CLI commands and their output (`fettle` binary sha256 unchanged `4dcdd7e0…`), error copy, `fettle combine`, `File name` default/autofocus/Enter and typed-absolute semantics, `Format`/`Units`/`Scope`, dialog width 520 (488 inner), `Save As…`/`Open…` native pickers.
- No new dependencies, no new OS dialogs; `Repair first` flow unchanged. Existing write-error message unchanged for nonexistent folders.

## Verification summary (baseline `98df73d` → R2 `269d5fd`)

| Phase | Result |
|---|---|
| Baseline `98df73d` | **FAIL / UX-10-1 P1**: dialog shows only `File name` + `Browse…` (no folder on open or after Browse); outside-cwd export status `Exported "Box 1" → model.stl (12 tris).`; harness `ui_fix16_*` **0/6 cases, 28/58 checks**; gate negative self-test **FAIL** on all six F16 contract checks |
| R1 `70e4929` | **FAIL / F10-1 P1**: destination row live and resolver correct (dialog half PASS, checks 83–85), but the visible painted status bar folded every Export path to the bare file name (6 painted-status checks failed); gate **FAIL** — harness 76/80 cases, 579/585 checks, workspace 299 tests |
| **R2 `269d5fd`** | **PASS**: gate **PASS 8/8 overall** — harness **80/80 cases, 591/591 checks, 0 skipped** (`ui_fix16_*` **64/64**, incl. the 6 painted-status checks + 6 R2-added a11y/fold checks); checks step: `cargo test --workspace` **300 passed / 0 failed / 0 ignored**, docs **27/27**, SPDX **99/99**, fmt/clippy/layers/license/static audit clean; regression gates **fix9 PASS 8/8, fix8 PASS 6/6, fix7 PASS 7/7**; UX R2 real-pointer **checks 83–86 PASS** at `269d5fd` (31 `r2-*.png` screenshots; 0 open P0/P1/P2) |

- Real-pointer R2 evidence on `:20`: fresh app `Save to /home/sheppe/projects/fettle`; `--open projA/scene.fettle` → row = projA; native `Browse…` → row updates, `model.stl` base; `sub/part.stl` → `…/sub`; typed absolute → row parent, field text not rewritten; 163-char folder → middle-truncated 364×16, a11y + tooltip full; warning state + `Repair first` keep the row; outside-cwd painted status = full absolute (OCR == a11y), inside-cwd relative (incl. typed absolute under cwd); non-Export `Opened scene.fettle …` still painted folded with a11y/tooltip full.

## Findings closed

- **UX-10-1 (P1):** destination invisible on open and after `Browse…`; outside-cwd export status showed the bare name (`model.stl.stl`) → **CLOSED** (UX R2 at `269d5fd`, both halves verified on screen).
- **F10-1 (P1):** after export the visible status bar still showed the bare file name (`Exported "Box 1" → model.stl (12 tris).`) because `status_display_names` folded every path token; state string was correct but painted/a11y lost the folder → **CLOSED** (fixed `269d5fd` with the explicit `status_keep_paths` flag; verified painted + a11y + real pointer).
- **T-9 (P3, closed):** harness originally asserted only `status_message()`; painted-text checks added (`f16_*_status_visible_*`), R2 suite 64 checks.
- **T-10 (P3, closed):** owner scratch fixtures pruned; restored from source media with pinned shas (`dragon_head_1.stl` `16f71859…`, `dragon_repaired.stl` `b972c440…`, `owlbear_repaired.stl` `b4a92c1e…`) — scratch only, never committed.
- **T-11 (P3, closed):** first after-gate run contaminated (fixtures restored mid-run + concurrent `:20` capture); kept as `after/gate_run1_contaminated.json`, re-run clean.
- **T-12 (P3, closed):** R2 fix9-gate run 1 missed `fettle-bool/dragon_head_1.stl` in scratch; kept as evidence (`after_r2/fix9_gate_run1_missing_fixture/`), fixture restored, gate re-run PASS.

## Rulings index D-F10-1…8

- **D-F10-1:** the Export dialog shows the destination on open and after Browse; one resolver computes both the displayed text and `try_export` (displayed == written).
- **D-F10-2:** the post-export status names the real destination — cwd-relative inside the working directory, full absolute path outside (never the bare file name).
- **D-F10-3:** long paths at 488 px inner width truncate by a documented middle ellipsis with the full path reachable (tooltip + accessible name); no silent clipping; keyboard flow unchanged.
- **D-F10-4:** scope is the Export flow only — `File name` keeps its meaning (typed absolute wins), `Browse…` stays native, no Save As/Open/CLI changes, no file special-casing.
- **D-F10-5:** verify on the real screen + harness — reproduce the owner complaint at baseline, confirm fixed at the pin, harness fails at baseline, no regressions.
- **D-F10-6:** UX R1 contract approved as written, including folder-only tooltip/a11y; unified status rule (typed absolute under cwd → relative); truncation budget ≤ 56 chars / ≤ 420 px.
- **D-F10-7:** Export result lines are exempt from the status-bar display-name fold (visible = resolved `status_display`; tooltip + a11y = full message); all other status lines keep UI-T4 folding; explicit flag, no prefix sniffing.
- **D-F10-8:** fix7/fix8/fix9 regression gates run at the fix-round code pin.

## Files touched

- **Code (`70e4929` + `269d5fd`, 2 files each):** `crates/app/src/lib.rs` (+399/−30, then +97/−18), new `crates/app/tests/ui_fix16_export_destination.rs` (+492, then +18) — resolver `resolve_export_destination`, `Save to` row, `status_keep_paths` flag/`status_visible_text`; 7 resolver unit tests + 5 UI tests.
- **Verification tooling:** `tools/verify/phase3_fix10_gate.py`, `tools/verify/ui_harness/src/fix16.rs` (+ `scenarios.rs`, `lib.rs`; six `ui_fix16_*` cases, 64 checks), expected harness counts 80 in fix7/fix8/fix9 gates; evidence `tools/verify/results/phase3-fix10/{baseline,after,after_r2}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (Export bullet, Files; status-bar row), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Added/Changed/Fixed, this `CLOSEOUT.md`; `docs/phase3/ux.md` §16 checks 83–86; [`UX_DELTA.md`](UX_DELTA.md), [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md), [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md), [`RULINGS.md`](RULINGS.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix10/shots/` (4 r1 + 31 r2 PNGs).

## Where things live

- Contract: [`UX_DELTA.md`](UX_DELTA.md) §1–§5; normative checks `docs/phase3/ux.md` §16 **83–86**; UX reviews [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) (baseline FAIL) / [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md) (PASS, UX-10-1 closed).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) §2 baseline, §5 R1 FAIL history, §6 R2 PASS, §8 findings, §9 evidence index.
- Plan/log/rulings: [`PLAN.md`](PLAN.md) (D-F10-1…5), [`RULINGS.md`](RULINGS.md) (D-F10-6…8), [`TEAM_LOG.md`](TEAM_LOG.md).
- Evidence: `tools/verify/results/phase3-fix10/{baseline,after,after_r2}/`, screenshots `docs/phase3-fix10/shots/{r1,r2}-*.png`, gate `tools/verify/phase3_fix10_gate.py`.

## Follow-up notes (non-blocking)

- No known limitations for this phase beyond previous ones; the `Save to` row is display-only (use `Browse…` or type a path in `File name` to change the folder) and a nonexistent folder still gives the existing write-error message.
- Empty-scope export state is not pointer-reachable in this build (`File ▸ Export…` is disabled once the only object is hidden); its row presence is covered by harness `ui_fix16_export_destination_states` (6/6) and the code path. No defect.
- Observable native-picker nuance on Linux: typing a full path via the GTK picker's location bar (`Ctrl+L`) can make the picker append its filter's `.stl` (e.g. `model.stl.stl`) — picker behaviour, out of scope (D-F10-4); the dialog then shows exactly the returned name in `File name`.
- Per D-F10-7 only Export **result** lines are exempt from the fold; export failure/error statuses keep the existing folded display (intended).

## Status

**PASS** — phase3-fix10 verified and UX-reviewed at code pin `269d5fd`, **0 open P0/P1/P2**; the owner feedback is addressed (destination folder visible from the first frame and after Browse; post-export status names the real destination). Coordinator final gate and `docs/phase3-fix10/STATUS.md` remain.
