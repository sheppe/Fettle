# Phase 3.8-fix 3 (phase3-fix10) — Independent verification (DR10-T3)

Owner: @application-tester (profile `application-tester`). Scope: Export dialog destination visibility (owner feedback 2026-12-26, `rose-pine-beach.png`).
Round: R1 baseline + first after-fix run at `70e4929` (verdict FAIL, F10-1) → **R2 re-verification at the fix pin `269d5fd` → verdict PASS** (F10-1 closed). This file is patched as probes finish — **no PENDING cells at the end**.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix10/VERIFICATION.md` | DONE — baseline `98df73d`; R1 after `70e4929` FAIL (§5, kept as history); **R2 after `269d5fd` PASS (§6)** |
| Baseline evidence (pin, real-pointer UI, negative self-test) | `tools/verify/results/phase3-fix10/baseline/` | DONE (§2) |
| Harness cases `ui_fix16_*` (6 cases, **64 checks**) | `tools/verify/ui_harness/src/fix16.rs` (+ `scenarios.rs`, `lib.rs`) | DONE — baseline 0/6, 28/58 (original 58 checks, §2.2); R1 after `70e4929` 52/58 (F10-1 painted checks fail); **R2 at `269d5fd` 64/64** (painted, a11y, non-Export fold regression) |
| Gate `tools/verify/phase3_fix10_gate.py` | `tools/verify/phase3_fix10_gate.py` | DONE — negative self-test FAIL at `98df73d`; GATE FAIL at `70e4929` (harness, F10-1); **GATE PASS at `269d5fd`** (§6.1) |
| After-fix evidence | `tools/verify/results/phase3-fix10/after/` (R1 `70e4929`), `after_r2/` (R2 `269d5fd`) | DONE (§5, §6) |

## 1. Contract (PLAN D-F10-1…5 + **UX_DELTA.md** normative + R1 rulings)

- **D-F10-1** — Export dialog shows the resolved destination on open and after Browse; one resolver drives displayed text and `try_export` (displayed == written).
- **D-F10-2** — Post-export status names the real destination: cwd-relative inside cwd; full absolute path outside cwd (never bare file name); absolute-typed path under cwd → cwd-relative.
- **D-F10-3** — Long paths at 488 px inner width: middle ellipsis (`truncate_middle(folder, 56)`, ≤ 420 px, single 16 px line, prefix + folder-name tail kept); full path reachable via accessible name and hover tooltip; no overflow.
- **D-F10-4** — Export flow only: `File name` semantics (base name or absolute path; absolute wins; field text not rewritten), `Browse…` native picker, no CLI/engine string changes, no special-casing.
- **D-F10-5** — Baseline reproduces the owner complaint; harness cases fail at baseline; fixed at the code pin; no regressions.
- **D-F10-7** (R1 ruling) — **Export result lines are exempt from the status-bar display-name fold; other lines keep it.** For an Export result line the visible status text must be the resolved `status_display` (cwd-relative inside cwd, full absolute outside, never the bare name); hover tooltip and accessible name keep the full message. All other status lines keep UI-T4 folding unchanged (`Opened …`, `Cannot read …`). Implemented with an explicit flag set only by the export success helper, reset by every other status setter — no prefix sniffing.
- **D-F10-8** (R1 ruling) — fix7/fix8/fix9 gates run at the fix-round code pin.
- UX_DELTA normative strings (read after it landed 2026-12-28 ~14:15): row label **`Save to`**, read-only Label (no focus stop), placed directly below the `File name` row and above `Format`; present in normal, watertight-warning and empty-scope states; `Repair first` keeps `file_name`, `browse_dir` and the row; `File name` autofocus + Enter unchanged.

## 2. Baseline at `98df73d`

**Pin:** code = `98df73d` (HEAD at dispatch `e0d4a1e`, docs-only commits above the code pin). Binaries rebuilt at `98df73d` and pinned in scratch:
`fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31`, `fettle-app` sha256 `a5bb04d26c70a356525714ea75a34cd39bf91a04cd786ad0c457253f8a92ddd4` (`baseline/pin_binaries.sha256`; note the pre-rebuild `target/release/fettle-app` at 14:02 was a stale binary and was rebuilt before pinning).

### 2.1 Real-pointer baseline on `:20` (`baseline/ui/`, script `ui_baseline_capture.sh`, README with method)

Pinned app build launched on `:20` (1440×900; window 1280×800 at (6,71)) with a real pointer (`xdotool`), cwd = repo root, opened synthetic project `tester/baseline/scene.fettle` (one 20×20×20 `Box 1`, 12 tris; project folder = `<scratch>/fettle-fix10/tester/baseline`, outside cwd):

- `00_scene_open.png` — app window, status `Opened scene.fettle — 1 object, format version 1.`
- `01_export_dialog_open.png` + `crop_dialog_baseline.png` (vision-verified) — **`File ▸ Export…` dialog shows only `File name [model.stl] [Browse…]`, `Format`, `Units`, `Scope`, `Cancel`/`Export`: no folder or path row on first open.**
- Enter in the autofocused `File name` field submitted the export; `02_after_export.png` OCR: **`Exported "Box 1" → model.stl (12 tris).`** — folder dropped (file written to `/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/baseline/model.stl`, outside cwd).
- Evidence level: real pointer + screenshots + OCR (`tesseract -l deu`; the only traineddata installed) + vision-verified crops. AT-SPI a11y tree of the real app could not be read on the bot desktop (`org.a11y.atspi.Registry: unit failed`, recorded in `a11y_attempt.txt`); widget-level a11y text/rects are covered by the harness AccessKit tree (below). `Browse…` native picker is covered via the `QueueFileDialog` seam in the harness (`ui_fix16_export_destination_after_browse`) and — at R2 — with the real native GTK dialog on `:20` (§6.3).
- Baseline verdict: **FAIL** — owner complaint reproduced (no destination on open; bare-name status outside cwd).

### 2.2 Harness baseline (negative proof) — `baseline/harness_new/`

Harness built from the pinned `98df73d` baseline-src tree (`tester/baseline-src`: `git archive 98df73d` + the new `tools/verify/ui_harness` sources overlaid, so `crates/app` is pristine baseline code and the harness has the six `ui_fix16_*` cases) and run with the pinned baseline `fettle`/`fettle-app` binaries. `summary.json`: **0/6 cases pass, 28/58 checks pass** (the 58 checks of the R1 harness; the six R2-added checks — §3 — postdate the baseline run) — every case fails for the reported-bug reasons (row absent / status bare name / painted status bare name), while the preconditions and regression guards pass:

| Case | Baseline | Failing checks (all contract-critical) |
|---|---|---|
| `ui_fix16_export_destination_on_open` | FAIL 4/10 | `f16_onopen_row_label_present`, `f16_onopen_row_value_full_path`, `f16_onopen_row_placement`, `f16_onopen_row_no_focus_stop` (row-dependent), `f16_onopen_status_full_path`, `f16_onopen_status_visible_full_path` (pass: import, dialog open, autofocus, Enter exports file) |
| `ui_fix16_export_destination_after_browse` | FAIL 5/9 | `f16_browse_row_project_dir_on_open`, `f16_browse_row_updates_to_browse_dir`, `f16_browse_status_full_path`, `f16_browse_status_visible_full_path` (pass: import, dialog, Browse click, base name kept, file written to browse dir) |
| `ui_fix16_export_absolute_filename` | FAIL 7/11 | `f16_abs_subpath_row_shows_subfolder`, `f16_abs_subpath_export_writes` (status bare `sub/part.stl`), `f16_abs_row_shows_typed_folder`, `f16_abs_status_visible_full_path` (pass: field typing, typed-absolute export, typed-absolute status state) |
| `ui_fix16_export_status_full_path` | FAIL 7/13 | `f16_status_out_status_full_path`, `f16_status_out_status_not_bare`, `f16_status_out_status_visible_full_path`, `f16_status_in_status_visible_relative`, `f16_status_abs_inside_status_relative`, `f16_status_abs_inside_status_visible_relative` (pass: exported file, inside-cwd relative state status, inside-cwd not-absolute, abs-inside export file) |
| `ui_fix16_export_long_path_row` | FAIL 2/9 | all row checks: label, a11y name, visible truncation, fits, keeps tail, tooltip, full-path export status (pass: import, dialog open) |
| `ui_fix16_export_destination_states` | FAIL 3/6 | `f16_states_warning_row_shows_project_dir`, `f16_states_repair_first_keeps_row`, `f16_states_empty_scope_row_present` (pass: import, warning dialog/buttons, after-`Repair first` state `Repaired — ready to export.`) |

This is the required negative self-test at the case level: the new checks fail on the reported bug (missing destination row; bare-name status), and the positive preconditions prove the harness drives the real widgets.

### 2.3 Gate negative self-test (`baseline/gate_negative_selftest/`)

`phase3_fix10_gate.py --out …/baseline/gate_negative_selftest --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness> --only harness` → **GATE FAIL** (320.57 s, exit 1, `gate.json`). Failing gate checks: the six `ui_fix16_*_passed` contract checks plus `runner_exit_zero`, `all_cases_passed`, `all_checks_passed` (80-case suite: 68/80 cases, 461/511 checks at baseline). The six F16 cases fail exactly on the reported-bug checks (§2.2). The other baseline-suite failures are environment artefacts of the pruned scratch / export-ignored `corpus/` in `baseline-src` — not F16 changes: `ui_fix15_boolean_dragon_subtract`/`owlbear_sphere` (owner fixtures pruned from scratch `fettle-bool`, fixture-present checks fail), `ui_fix14_dragon_repair` 5/6 (same pruned fixture), `workflow`/`stress` (`corpus_present` — `git archive` excludes `corpus/`), `deep_repair_offer` 1 check. The gate itself is proven to fail on the baseline build for the F16 contract checks (this negative self-test ran with the harness build just before the T-9 painted-status checks were added; the six F16 case failures are identical; §2.2 uses the final R1 58-check harness).

## 3. Acceptance plan + harness cases (`ui_fix16_*`, 6 cases / **64 checks**; harness 74 → 80)

| Case | What it asserts (contract-derived, exact UX_DELTA strings) |
|---|---|
| `ui_fix16_export_destination_on_open` (10) | import synthetic cube from `t16a` → project dir; `File ▸ Export…` → `Save to` label present; a11y value **and** painted value == `t16a` path (52 chars, untruncated); row below `File name` / above `Format`, label left-aligned, value same line; read-only: only one TextInput (`model.stl`), clicking the value keeps focus on `File name`; `File name` autofocused; Enter submits; file written to `t16a/model.stl`; status == `Exported "f16_cube" → /…/t16a/model.stl (12 tris).` — asserted both on `status_message()` and on the **painted status-bar text** (`f16_painted_status_texts`) |
| `ui_fix16_export_destination_after_browse` (9) | row shows project dir on open; queue `t16c/out.stl` in `file_dialog`, click `Browse…` → row == `t16c` (old dir gone), `File name` keeps `out.stl`; Export writes `t16c/out.stl` not the old dir; status full path |
| `ui_fix16_export_absolute_filename` (11) | relative `sub/part.stl` → row == `<t16d>/sub` (56 chars, untruncated), export writes `<t16d>/sub/part.stl`, status full path; second dialog: typed absolute `<t16e>/typed.stl` → field text kept, row == `t16e`, export writes there, status full path (state string **and** the painted status-bar text) |
| `ui_fix16_export_status_full_path` (**19**) | outside cwd → status `Exported "f16_cube" → /…/t16f/model.stl (12 tris).` (not bare `→ model.stl`), painted **and** accessible name; inside cwd (`<cwd>/target/fix16_status_inside`) → cwd-relative status, painted **and** accessible name; typed absolute under cwd → cwd-relative status, painted; **non-Export regression (R2, 4 checks)**: fresh harness opens `<outside>/opened_after_export.fettle` (copy of `tools/verify/phase3-fix1/boxcyl.fettle`) through `AppOptions.open_path` (the `--open` startup path): raw status names the full path, **visible painted status is the folded display name** (`Opened opened_after_export.fettle — 2 objects, format version 1.`, no full path painted), accessible name == full message, hover tooltip == full message |
| `ui_fix16_export_long_path_row` (9) | long nested folder (> 200 chars): `Save to` present; a11y name == full path; visible painted text is middle-truncated (`…`, prefix `/`, tail kept, ≤ 56 chars, different from full); ≤ 420 px wide, ≤ 24 px high, inside dialog; tooltip on hover contains full path; export writes the full nested path + full-path status |
| `ui_fix16_export_destination_states` (6) | 10-tri cube with one open face (non-watertight) → warning state (`Repair first`/`Export anyway`/`Cancel`) shows row == project dir; click `Repair first` → hole filled, dialog stays open in place, `File name`/row intact, status `Repaired — ready to export.`, normal `Export` state; then clear scene (public `Engine.scene`) → empty-scope state (`Nothing to export — the scene is empty.`, disabled `Export`) still shows the row |

R2 additions (`5609e91`, +6 checks: 58 → 64): `f16_status_out_status_a11y_full`, `f16_status_in_status_a11y_full` (status-label accessible name == complete message) and the four fold-regression checks `f16_regress_open_status_full_path`, `f16_regress_open_visible_folded`, `f16_regress_open_a11y_full`, `f16_regress_open_tooltip_full` (D-F10-7 / UI-T4, §6.4).

Fixtures are synthetic (12-tri 20 mm cube; 10-tri holey cube) in short scratch dirs under `/home/sheppe/.hermes/cache/scratch/fettle-fix10/` (`t16a`…`t16g`, `t16long/…`) so un-truncated cases stay ≤ 56 chars; the inside-cwd case uses `<cwd>/target/fix16_status_inside` and `…/fix16_abs_inside` (removed at case end). No owner files, no tracked repo writes.

## 4. Gate `tools/verify/phase3_fix10_gate.py`

Two steps, lean for a UI-only change: `harness` (full 80-case suite, **591 checks at the 64-check fix16 harness**; `EXPECTED_HARNESS_CASES = 80`; per-fix16-case passed + contract-critical key checks incl. the R2 a11y + fold checks) and `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27, workspace tests, static audit; `CARGO_BUILD_JOBS=2`).
Negative self-test: run `--only harness` against the pinned `98df73d` binaries/baseline-src harness build → must FAIL on the F16 checks (baseline UI capture is kept separately in `baseline/ui/`).
`phase3_fix8_gate.py` / `phase3_fix9_gate.py` / `phase3_fix7_gate.py`: expected harness count 80 only (no semantic change).

## 5. R1 after-fix verification at code pin `70e4929` — verdict **FAIL (1 P1 open: F10-1)** (history, superseded by §6)

**Pin:** `70e4929` `fix(app): show resolved export destination and full outside-cwd status path (DR10-T2)` (2 files, +861/−30: `crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`); HEAD at the gate run `ddb89ef` (docs-only TEAM_LOG commit above the pin). Hostile scan of added `crates/app` lines for fixture/scratch names → only unit-test `/tmp/...` fixtures (no special-casing).
**Binaries at `70e4929`** (`after/logs/binaries.sha256`): `fettle` `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` (CLI unchanged), `fettle-app` `2a02a3bd77fd3f3eca082d8fa241908618e76980920a9cb8555569fa76c457b7`, `fettle-ui-harness` `ec1995beddc04d40…` (rebuilt with the painted-status checks + long-path marker).

### 5.1 Gate at `70e4929` → **GATE FAIL** (`after/gate.json`, `after/logs/gate_run.log`, 15:06:56→15:18:37, head `ddb89ef`)

| Step | Result | Measured |
|---|---|---|
| `harness` | **FAIL** (546.17 s) | **76/80 cases, 579/585 checks, 0 timeouts**; failed cases = **only** `ui_fix16_export_destination_on_open` 9/10, `ui_fix16_export_destination_after_browse` 8/9, `ui_fix16_export_absolute_filename` 10/11, `ui_fix16_export_status_full_path` 10/13 — every failing check is a **painted status-bar text** check (F10-1: `f16_onopen_status_visible_full_path`, `f16_browse_status_visible_full_path`, `f16_abs_status_visible_full_path`, `f16_status_out_status_visible_full_path`, `f16_status_in_status_visible_relative`, `f16_status_abs_inside_status_visible_relative`). `ui_fix16_export_long_path_row` 9/9 ✓, `ui_fix16_export_destination_states` 6/6 ✓, all 74 prior cases pass (fix14/fix15/render after fixture restore, T-10) |
| `checks` | PASS (152.95 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **99 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **299 passed / 0 failed / 0 ignored** ✓, static audit ✓ |

(First attempt `after/gate_run1_contaminated.json` discarded: fixtures restored mid-run and a real-pointer capture on `:20` overlapped the render case — T-11.)

### 5.2 Harness detail at `70e4929` — 52/58 `ui_fix16_*` checks pass; the 6 painted-status checks fail

| Case | At pin | Failing checks | Measured evidence |
|---|---|---|---|
| `ui_fix16_export_destination_on_open` | FAIL 9/10 | `f16_onopen_status_visible_full_path` | Row: `Save to` label 43.875×16 at left 396 (same left edge as `File name`/`Format`), a11y value == painted value == `/home/…/fettle-fix10/t16a` at x 447.875..781.19 (333.31×16 px, single line), label top 344 ≥ File name field bottom 331, label bottom 360 ≤ Format top 380, value on same line; only one TextInput (`model.stl`); clicking the value leaves it unfocused, dialog stays; `File name` focused on open; Enter submits → `t16a/model.stl` written; `status_message()` == `Exported "f16_cube" → /home/…/t16a/model.stl (12 tris).`; **painted status = `Exported "f16_cube" → model.stl (12 tris).`** |
| `ui_fix16_export_destination_after_browse` | FAIL 8/9 | `f16_browse_status_visible_full_path` | Row == `t16b` on open; queued `t16c/out.stl` → `Browse…` → row == `t16c` (old dir gone), `File name` == `out.stl`; Export writes `t16c/out.stl` not `t16b/out.stl`; state status full path; **painted status `… → out.stl (12 tris).`** |
| `ui_fix16_export_absolute_filename` | FAIL 10/11 | `f16_abs_status_visible_full_path` | `sub/part.stl` → row == `<t16d>/sub` (56 chars, untruncated), export `t16d/sub/part.stl`, status full path; second dialog typed `<t16e>/typed.stl` → field text kept, row == `t16e`, export `t16e/typed.stl`, state status full path; **painted status `… → typed.stl (12 tris).`** |
| `ui_fix16_export_status_full_path` | FAIL 10/13 | `f16_status_out_status_visible_full_path`, `f16_status_in_status_visible_relative`, `f16_status_abs_inside_status_visible_relative` | State strings: outside `Exported "f16_cube" → /home/…/t16f/model.stl (12 tris).` ✓, inside cwd `… → target/fix16_status_inside/model.stl` ✓, typed-abs-inside `… → target/fix16_abs_inside/typed.stl` ✓ (files written correctly, not-bare/not-absolute ✓); **all three painted statuses collapse to `→ model.stl` / `→ typed.stl`** |
| `ui_fix16_export_long_path_row` | PASS 9/9 | — | a11y name == full 228-char path; visible painted `== f16_truncate_middle(full, 56)` = `/home/sheppe/.hermes/cache/…f16-long-path-tail-MARKER-04`; painted rect 379.19×16 px ≤ 420/16, right 827.06 inside frame (379..901, 234..566); no dialog text overflows; hover tooltip == full path; export writes full nested path; state status full path |
| `ui_fix16_export_destination_states` | PASS 6/6 | — | warning state (10-tri holey cube): banner + `Repair first`/`Export anyway`/`Cancel`, row == `t16g`; `Repair first` → hole filled (`Repaired — ready to export.`), dialog stays open in place, `File name` `model.stl`, row intact; empty-scope (scene cleared, public `Engine.scene`): `Nothing to export — the scene is empty.`, dialog `Export` disabled, row still shows `t16g` |

### 5.3 Real-pointer after capture on `:20` (`after/ui/`, README + OCR + scripts)

- Export dialog on first open: **`Save to /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16ui`** directly under `File name`, above `Format` (before any Browse) — **PASS** (`short_01_export_dialog_open.png` + OCR).
- Long nested project (183-char folder): row truncated `…/F16-Long-path-tail-MARKER-04` (OCR; middle ellipsis), hovering the row shows a tooltip with the **full path** (wrapped lines in OCR) — **PASS** (`long_01`, `long_02`, `long_ocr_*`).
- Export outside cwd (`t16ui`): Enter submits; `model.stl` (684 B, 12 tris) written to `…/t16ui/model.stl`; **visible status bar reads `Exported "Box 1" → model.stl (12 tris).` — FAIL (F10-1)** (`short_02_after_export.png`, `short_status_crop2.png`, OCR).
- Evidence level: real pointer + screenshots + OCR (`tesseract -l deu`) + vision-checked crops; `Browse…` native picker covered via the `QueueFileDialog` seam in the harness; real-app AT-SPI tree unavailable on the bot desktop (`a11y_attempt.txt`).

### 5.4 Regression gates at `70e4929`

Not re-run at `70e4929`: since the pin FAILs the phase gate on F10-1, the fix9/fix8/fix7 gates were deferred to the fix-round code pin (D-F10-8); they ran at `269d5fd` → §6.5.

## 6. R2 after-fix verification at code pin `269d5fd` — verdict **PASS** (F10-1 closed)

**Pin:** `269d5fd` `fix(app): keep export destination path visible in the status bar (F10-1)` — 2 files, **+115/−18**: `crates/app/src/lib.rs` (+97/−18) and `crates/app/tests/ui_fix16_export_destination.rs` (+18); commits above are docs-only (`d13b5b0`) and the tester commit `5609e91` (harness 64-check suite, gate key checks, R2 real-pointer evidence — no app code). Gate/tree: HEAD at the gate run `5609e91`, `git_status_at_start` empty (clean tree), source code == `269d5fd`.
**Change read (hostile scan):** explicit `status_keep_paths` flag (`crates/app/src/lib.rs:1368`, init `2052`); `set_status_keep_paths` (`2194`) is called **only** in the export-success branch of `try_export` (`3758`); `apply_status` (`2199–2204`) sets the flag for every `set_status`; the inline `Subtract:` hint pushes (`2710`, `5169`, `7743`) and `apply_drop_followup` (`9382`) clear it; `status_bar` paints `status_visible_text(&self.status, self.status_keep_paths)` (`5883`) while `status_message_label` attaches the tooltip + `WidgetInfo::labeled(Role::Label, full)` (`~205–224`). No fixture/scratch names, no prefix sniffing, no CLI/engine changes.
**Binaries at `269d5fd`** (rebuilt at the pin; recorded in `after_r2/gate.json`): `fettle` `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` (unchanged), `fettle-app` `3d207156fc315e502650964375412273cbfb7526d70b30dfb876c920ae2cce89`, `fettle-ui-harness` `08d83a2e89973155ea5e318ab80781741a00275986c3a094782673763e6bb72a` (64-check fix16 suite), `mesh_inspect` `59108bbe1f233cad188bdfae26ee756e67b2003c7f410b5ebd86b24d8cc62ae6` (unchanged).

### 6.1 Gate at `5609e91` (code `269d5fd`) → **GATE PASS** (`after_r2/gate.json`, `after_r2/logs/gate_run.log`, 15:42:23→15:50:56)

| Step | Result | Measured |
|---|---|---|
| `harness` | **PASS** (360.16 s) | **80/80 cases, 591/591 checks, 0 timeouts, 0 failed cases**; all six `ui_fix16_*` cases pass: `on_open` 10/10, `after_browse` 9/9, `absolute` 11/11, `status_full_path` **19/19**, `long_path` 9/9, `states` 6/6 (= **64/64** fix16 checks, incl. the 6 painted-status checks that failed at `70e4929` and the 6 R2-added a11y/fold checks) |
| `checks` | **PASS** (151.76 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **99 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **300 passed / 0 failed / 0 ignored** ✓, static audit ✓ |

Gate `GATE PASS`, exit 0. No failed cases.

### 6.2 Harness detail at `269d5fd` — 64/64 `ui_fix16_*` checks pass (all painted-status checks now green)

| Case | At pin | Painted status / evidence (measured in the gate run) |
|---|---|---|
| `ui_fix16_export_destination_on_open` | **PASS 10/10** | painted = `Exported "f16_cube" → /home/…/fettle-fix10/t16a/model.stl (12 tris).`; row/placement/read-only/autofocus/Enter checks unchanged from R1 (pass) |
| `ui_fix16_export_destination_after_browse` | **PASS 9/9** | painted = `Exported "f16_cube" → /home/…/fettle-fix10/t16c/out.stl (12 tris).`; row == `t16c`, file written there |
| `ui_fix16_export_absolute_filename` | **PASS 11/11** | painted = `Exported "f16_cube" → /home/…/fettle-fix10/t16e/typed.stl (12 tris).`; `sub/part.stl` row/export checks pass |
| `ui_fix16_export_status_full_path` | **PASS 19/19** | outside: painted **and** a11y name = `Exported "f16_cube" → /home/…/t16f/model.stl (12 tris).`; inside cwd: painted **and** a11y name = `Exported "f16_cube" → target/fix16_status_inside/model.stl (12 tris).`; typed absolute under cwd: painted = `Exported "f16_cube" → target/fix16_abs_inside/typed.stl (12 tris).`; fold regression (§6.4): raw `Opened /home/…/t16f/opened_after_export.fettle — 2 objects, format version 1.`, painted `Opened opened_after_export.fettle — 2 objects, format version 1.` (no full path painted), a11y name + hover tooltip = full raw message |
| `ui_fix16_export_long_path_row` | **PASS 9/9** | unchanged from R1: a11y name == full 228-char path; painted `= f16_truncate_middle(full, 56)` = `/home/sheppe/.hermes/cache/…f16-long-path-tail-MARKER-04`; ≤ 420 px, inside dialog; tooltip full; full nested path written |
| `ui_fix16_export_destination_states` | **PASS 6/6** | unchanged from R1 (warning / `Repair first` / empty-scope states all show the row) |

### 6.3 Real-pointer after capture on `:20` (`after/ui/r2_*`, `README_R2.md`, `ui_r2_capture.sh`)

Same method as baseline/R1: `target/release/fettle-app` (`3d207156…`), cwd = repo root, `--open <scene>`; window 1280×800 at (6,71); toolbar `↑ Export` at window-relative (203,66); OCR `tesseract -l deu`, crops vision-verified. New `r2_*` files only — the R1 `70e4929` evidence (`short_*`, `long_*`) is untouched.

- **A. Outside cwd (project dir `…/fettle-fix10/t16ui-r2`)** — scene open visible status: **`Opened scene.fettle — 1 object, format version 1.`** (non-Export line still folded to the display name, D-F10-7); Export dialog on open: **`Save to /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16ui-r2`** under `File name`, above `Format` (`r2_short_01_dialog_crop.png`, vision-verified); Enter exports `model.stl` (684 B, 12 tris) and the **visible status bar reads `Exported "Box 1" → /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16ui-r2/model.stl (12 tris).`** (`r2_short_02_status_crop.png`, OCR + vision-verified) — **F10-1 fixed on screen**. Hovering the status bar pops a tooltip with the complete message (`r2_short_03_tooltip_crop.png`, OCR).
- **B. Outside cwd via the real `Browse…` (native rfd/GTK Save dialog)** — clicking `Browse…` opens the native GTK `Export` dialog (`r2_browse_02_native_dialog.png`); driven by keyboard (Ctrl+A in `Name`, typed `…/t16ui-r2-browse/model.stl`, Enter): dialog returns with `File name` `model.stl` and **`Save to /home/sheppe/.hermes/cache/…fettle-fix10/t16ui-r2-browse`** (61-char folder rendered middle-truncated ≤ 56 chars per UX §3; `r2_browse_04_dialog_crop.png`, vision-verified); Export writes `t16ui-r2-browse/model.stl` (684 B) and the **visible status bar reads `Exported "Box 1" → /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16ui-r2-browse/model.stl (12 tris).`** (`r2_browse_05_after_export.png`, OCR in `r2_ocr_crops.txt`).
- **C. Inside cwd (project dir `<repo>/out`)** — dialog `Save to /home/sheppe/projects/fettle/out`; Enter exports `out/model.stl` (684 B); **visible status bar reads `Exported "Box 1" → out/model.stl (12 tris).`** (`r2_inside_02_status_crop.png`, OCR + vision-verified) — cwd-relative form.
- Evidence level: real pointer + screenshots + OCR + vision-verified crops. The real app's AT-SPI tree is unavailable on the bot desktop (same `org.a11y.atspi.Registry: unit failed` limitation as baseline, `baseline/ui/a11y_attempt.txt`); accessible names are asserted on the harness AccessKit tree (`f16_status_out_status_a11y_full`, `f16_status_in_status_a11y_full`, `f16_regress_open_a11y_full`, `f16_regress_open_tooltip_full`). The `<repo>/out` scene dir and its exported file were removed from the worktree after the capture (kept in scratch `tester/r2/inside_out_dir/`).

### 6.4 Regression: non-Export status with a path still folds in the visible bar (D-F10-7 / UI-T4)

- **Harness (independent, 4 checks, pass at `269d5fd`)**: fresh harness with `AppOptions.open_path` = `<scratch>/t16f/opened_after_export.fettle` (copy of `boxcyl.fettle`, 2 objects) → `f16_regress_open_status_full_path`: state string `Opened /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16f/opened_after_export.fettle — 2 objects, format version 1.`; `f16_regress_open_visible_folded`: the **only** painted `Opened …` text is `Opened opened_after_export.fettle — 2 objects, format version 1.` and no painted text contains the full path; `f16_regress_open_a11y_full`: the label's accessible name is the full raw message; `f16_regress_open_tooltip_full`: hovering the visible status text shows a tooltip containing the full raw message (`Opened /home/…/opened_after_export.fettle — 2 objects, format version 1.`).
- **Engineer unit tests (cited, pass in gate `test.log`)**: `ui_shell_tests::export_status_flag_keeps_paths_and_next_status_folds_again` (export flag set → visible keeps path; next `Opened /tmp/out/model.fettle …` status resets it and folds to `Opened model.fettle — 2 objects, format version 1.`; warning-suffixed export lines kept whole; error status resets the flag) and `ui_shell_tests::status_display_names_keep_file_names_and_non_paths` (updated expectation: Export lines keep paths; `Opened`/`Cannot read` still fold).
- **Real pointer**: flow A scene-open visible status `Opened scene.fettle — 1 object, format version 1.` (folded) while the raw status holds the project path; flow A export shows the full path, proving the exemption is per-line.
- **Call-site audit**: `set_status_keep_paths` occurs only at `lib.rs:3758` (export success); every other status path calls `set_status`/clears the flag (§6 change read).

### 6.5 Regression gates at `269d5fd` (D-F10-8) — **all PASS** (nested under `after_r2/`)

- **`phase3_fix9_gate.py --out after_r2/fix9_gate` → GATE PASS 8/8** (`fix9_gate/gate.json`, 16:03:09→16:21:05, head `5609e91`): `probes` PASS (527.71 s; 15 boolean probes — coordinator 12 all success, 2 intersect controls, empty control honest; no generic CLI error; timing within limits), `kernel_validate` PASS (37.09 s; all outputs kernel-valid, self-intersection notes honest), `combine_cli` PASS (9.97 s), `error_copy_cli` PASS, `repair_honesty` PASS (12.44 s; dragon `repaired` 500,040 tris 2.976 s, owlbear `partially_repaired` 1,600,004 tris 9.461 s — both `self_intersections_checked=false` with the exact Branch B disclosure), `corpus_boolean` PASS (9.06 s; 20/20 `ok` both baseline and after, no regressions/errors/timeouts), `harness` PASS (353.49 s; 80/80 cases, 591/591 checks; dragon/owl/error-copy/sync cases pass), `checks` PASS (124.8 s; fmt/clippy/layers/license/SPDX 99/0/docs 27/27/tests 300/0/0/static audit).
  - Run 1 was aborted after `repair_honesty` FAILed on a missing scratch fixture (T-12): kept as `fix9_gate_run1_missing_fixture/gate.json` (probes/kernel/combine/error_copy/corpus_boolean passed; `repair_honesty`: `dragon` `missing scratch file /home/sheppe/.hermes/cache/scratch/fettle-bool/dragon_head_1.stl`). Fixture copied into `fettle-bool/` (sha256 `16f71859…`, 25,001,934 B) and the gate re-run → PASS above.
- **`phase3_fix8_gate.py --out after_r2/fix8_gate` → GATE PASS 6/6** (`fix8_gate/gate.json`, 16:21:05→16:31:52): `dragon_repair` PASS (15.89 s; wall 2.904 s, exit 0, `repaired`, 500,040 tris, watertight, kernel valid, 4/4 fixed, 0 remaining, input sha `16f71859…`, output sha `b972c440…`), `dragon_deep` PASS (16.13 s; wall 3.359 s, rounds 1, same sha), `owlbear` PASS (119.47 s; normal exit 1 honest `partially_repaired` 7/6/1 1,600,004 tris 8.795 s; deep exit 0 `repaired` 7/7/0 1,600,010 tris 21.254 s, rounds 2, sha `b4a92c1e…`), `corpus_sweep` PASS (20.27 s; 200/200 files, histogram `checked 111 · clean 77 · repaired 11 · partially_repaired 1`, 0 timeouts/errors, no regressions), `harness` PASS (350.85 s; 80/80, 591/591; df8_11 result line exact, N1 thin-wall digits case pass), `checks` PASS (123.89 s; fmt/clippy/layers/license/SPDX 99/0/docs 27/27/tests/static audit).
- **`phase3_fix7_gate.py --out after_r2/fix7_gate` → GATE PASS 7/7** (`fix7_gate/gate.json`, 16:31:52→16:45:55): `deep_owner` PASS (73.69 s; wall 20.861 s, exit 0, deep `{rounds 2, watertight true, elapsed 13.111 s}`, 1,600,010 tris, 7/7/0, volume 4378.051473…), `deep_owner_repeat` PASS (64.45 s; wall 20.586 s, byte-identical output sha `b4a92c1e…`, same report digest), `deep_max_time_1` PASS (50.33 s; wall 4.57 s ≤ 30 s hang guard — target 2.0 missed as known F-5; exit 1, `could_not_repair`, deep `{rounds 0, elapsed 1.002 s}`, budget stop named), `sigint_cancel` PASS (2.0 s; shape B, cancel named, no output artifact), `matrix` PASS (88.61 s; 41 cells: 32 success / 4 honest_fail / 5 n_a, no classification drift, known `owlbear_repaired*` cells skipped; corpus fixtures regenerated/verified), `owner_ops` PASS (439.48 s; input strict watertight, all run ops success/core strict, repair no-ops clean, emboss strict), `checks` PASS (123.74 s; fmt/clippy/layers/license/SPDX 99/0/docs 27/27/tests/static audit).

### 6.6 Workspace tests at `269d5fd`

`cargo test --workspace` → **300 passed / 0 failed / 0 ignored** (`after_r2/logs/test.log`; 60 `test result: ok` lines; also in all three fix-gate `checks` steps). The R2 code/tests add: `ui_shell_tests::export_status_flag_keeps_paths_and_next_status_folds_again` ok, `ui_shell_tests::status_display_names_keep_file_names_and_non_paths` ok, `tests/ui_fix16_export_destination.rs` **5 passed** (standalone re-run: `5 passed; 0 failed; 0 ignored`), incl. the painted-status and accessible-name assertions added at `269d5fd`.

## 7. Traceability (UX_DELTA checks 83–86 + PLAN rulings)

| Item | Where verified | Result at `70e4929` (R1) | Result at `269d5fd` (R2) |
|---|---|---|---|
| 83 / D-F10-1: `Save to` row visible on open, placement/read-only/no focus stop/autofocus/Enter, all three dialog states | `on_open`, `states`, real pointer short | PASS | **PASS** |
| 84 / D-F10-1: row tracks Browse (seam + real native dialog), relative subpath, typed absolute; displayed == written | `after_browse`, `absolute`, real pointer flows B/C | PASS | **PASS** |
| 85 / D-F10-3: long path middle-truncated ≤ 56 chars / ≤ 420 px / 16 px line, tail kept, a11y name + tooltip full | `long_path`, real pointer long (R1) + flow B row truncation (R2) | PASS | **PASS** |
| 86 / D-F10-2 (+ D-F10-7): status path rule visible + a11y/tooltip (full outside cwd, relative inside, typed-abs inside) | state strings + painted + a11y in 4 cases; real pointer A/B/C | FAIL (painted bare names, F10-1) | **PASS** |
| D-F10-7 non-Export fold kept (`Opened <path>` → display name visible; tooltip/a11y full) | `f16_regress_*` (4), unit tests, real pointer flow A | (n/a — ruling made after R1) | **PASS** |
| D-F10-4 scope: Export flow only, no CLI changes, File name/OS picker semantics preserved | `fettle` sha unchanged `4dcdd7e0…`; 74 prior cases pass; typed absolute + field text kept | PASS | **PASS** |
| Keyboard: File name autofocus, Enter submits, row Label only, no focus stop | `on_open` checks | PASS | **PASS** |
| Negative self-test at `98df73d` (harness 0/6 cases, 28/58 checks; gate FAIL) | §2.2, §2.3 | PASS (proof) | PASS (proof) |
| D-F10-8 fix7/fix8/fix9 gates at the fix-round pin | §6.5 | deferred (pin failed gate) | **PASS** (fix9 8/8, fix8 6/6, fix7 7/7) |
| DoD 1/2/3/4 | 1 PASS; 2; 3 PASS; 4 gate + fix gates | 2 **FAIL** (F10-1); 4 **FAIL** | **all PASS** |

## 8. Findings

| ID | Sev | Symptom | Repro / root cause | Status |
|---|---|---|---|---|
| **F10-1** | **P1** | After Export the **visible status bar** still showed the bare file name: `Exported "Box 1" → model.stl (12 tris).` (or `→ out.stl` / `→ typed.stl`), for outside-cwd, inside-cwd, Browse and typed-absolute destinations alike. The in-memory `status_message()` held the corrected full/relative path, so state-level checks passed; the painted status label and its accessible name lost the folder — D-F10-2 / UX check 86 failed on screen. | Repro (R1): real pointer `:20` at `70e4929` (`after/ui/short_02_after_export.png`) or harness `ui_fix16_export_status_full_path` painted checks. Root cause: `status_bar` rendered `status_display_names(&self.status)` (`crates/app/src/lib.rs` ~185–218), which rewrites every whitespace token containing `/` to its `file_name()`. **Fixed at `269d5fd`** (`fix(app): keep export destination path visible in the status bar (F10-1)`): explicit `status_keep_paths` flag exempts Export result lines (visible = resolved `status_display`; tooltip + accessible name = full `self.status`), other lines keep UI-T4 folding. **Verified at `269d5fd`:** gate PASS (80/80, 591/591), all 64 `ui_fix16_*` checks pass incl. the 6 painted-status checks that failed at R1, real-pointer flows A/B/C show the full path / `out/model.stl` on screen, a11y names asserted in harness. | **CLOSED** — fixed `269d5fd`, verified R2 |
| T-9 | P3 | Harness originally asserted only `status_message()`; painted-text checks added (`f16_*_status_visible_*`) after the real-pointer capture exposed the rendering transform; R1 harness `ui_fix16_*` 58 checks. | `fix16.rs` (`f16_painted_status_texts`), gate key checks updated | closed (test hardening); R2 extended to 64 checks (a11y + fold, §3) |
| T-10 | P3 | Owner fixtures pruned from scratch (`fettle-bool/`, `fettle-dragon/`) after phase3-fix9, so `ui_fix14_dragon_repair` / `ui_fix15_*` failed fixture-present in the first after-gate attempt. Restored from the source media with pinned shas: `dragon_head_1.stl` `16f71859…` (25,001,934 B, copy of `/run/media/…/dragon head 1.stl`), `dragon_repaired.stl` `b972c440…` (25,002,084 B, `fettle repair`), `owlbear_repaired.stl` `b4a92c1e…` (80,000,584 B, `fettle repair --deep` of the read-only attachment copy) → all pass. | commands in this report; scratch only (no commits of owner files) | closed (env) |
| T-11 | P3 | First after-gate run contaminated (fixtures restored mid-run; concurrent `:20` capture broke `render_correctness_regression` pixel check) → kept as `after/gate_run1_contaminated.json`, re-run clean (76/80 with only the 4 F10-1 cases failing). | gate logs | closed (tooling) |
| T-12 | P3 | R2 fix9-gate run 1 failed `repair_honesty` (`honest_self_intersection_status`): `dragon` `missing scratch file /…/scratch/fettle-bool/dragon_head_1.stl` — the T-10 restore had placed `dragon_head_1.stl` only under `fettle-dragon/` (used by fix8/harness), so the fix9 gate's `fettle-bool` scratch lacked it. Not a code failure (`fettle` sha unchanged `4dcdd7e0…`; owlbear branch of the same step passed; probes/kernel/combine/error_copy/corpus_boolean passed in run 1). | Run 1 kept: `after_r2/fix9_gate_run1_missing_fixture/gate.json`. Fixed by copying `/…/scratch/fettle-dragon/dragon_head_1.stl` (sha256 `16f71859…`) to `/…/scratch/fettle-bool/dragon_head_1.stl`; fix9 gate re-run → PASS 8/8 (§6.5). | closed (env) |

**Open findings: none.** No P0/P1/P2. Observations (not defects): (1) the real Browse flow returns a 61-char folder (`…/t16ui-r2-browse`) whose `Save to` value renders middle-truncated at ≤ 56 chars — the UX §3 long-path rule working as designed (full path in accessible name/tooltip); (2) per D-F10-7 only Export **result** lines are exempt from the fold; export-failure/error statuses still fold (unchanged and intended).
**Verdict: PASS at `269d5fd`** — contract D-F10-1…5, D-F10-7, D-F10-8 and UX checks 83–86 all pass on harness, gate, real-pointer capture and regression gates; F10-1 closed.

## 9. Evidence index

| Path | Contents |
|---|---|
| `baseline/binaries.sha256`, `baseline/pin.txt`, `baseline/pin_binaries.sha256` | baseline pin `98df73d` (HEAD `e0d4a1e`), binary sha256s |
| `baseline/ui/` | real-pointer baseline: dialog without folder, bare status, OCR, crops, README, capture script, `a11y_attempt.txt` |
| `baseline/harness_new/` | `ui_fix16_*` at baseline: 0/6 cases, 28/58 checks (per-case JSON + summary + run script) |
| `baseline/gate_negative_selftest/` | `phase3_fix10_gate.py --only harness` at baseline: GATE FAIL, all six `ui_fix16_*_passed` fail (68/80, 461/511 checks; other fails are pruned scratch/corpus artefacts) |
| `after/gate.json` + `after/logs/gate_run.log` | R1 clean gate run at `70e4929` (head `ddb89ef`): GATE FAIL — harness 76/80 (4 F10-1 cases), checks PASS |
| `after/gate_run1_contaminated.json` + `after/logs/gate_run1.log` | R1 first after-gate attempt (contaminated, kept for the record) |
| `after/harness/{summary.json,cases/*}` | R1 after full 80-case harness: 76/80 cases, 579/585 checks, 0 timeouts; per-case JSONs incl. all fix16 checks + data |
| `after/ui/` | R1 real-pointer at `70e4929`: dialog `Save to` row (short), long-path truncated row + hover tooltip, post-export bare-name status (F10-1), OCR, README, scripts. **Plus R2 files** (below) |
| `after/ui/README_R2.md`, `ui_r2_capture.sh`, `r2_capture_{short_inside,browse}.log` | R2 real-pointer capture at `269d5fd`: method, three flows, results |
| `after/ui/r2_short_*` (+ `*_crop.png`, OCR) | R2 flow A (outside cwd via project dir): scene-open folded status, dialog `Save to` row, export visible full-path status, status-bar hover tooltip |
| `after/ui/r2_browse_*` (+ crops, OCR) | R2 flow B (real native `Browse…` GTK Save dialog, keyboard-driven): dialog before/after browse (`Save to …t16ui-r2-browse`), export visible full-path status |
| `after/ui/r2_inside_*` (+ crops, OCR) | R2 flow C (inside cwd `<repo>/out`): dialog `Save to /home/sheppe/projects/fettle/out`, export visible `out/model.stl` relative status |
| `after/ui/r2_ocr_crops.txt` | upscaled crop OCR for the R2 status-bar / tooltip lines |
| `after_r2/gate.json` + `after_r2/logs/gate_run.log` | **R2 clean gate at `269d5fd`** (head `5609e91`, clean start tree): **GATE PASS** — harness 80/80, 591/591; checks PASS (300 tests, docs 27/27, SPDX 99/0) |
| `after_r2/harness/{summary.json,cases/*}` | R2 full 80-case harness: 80/80 cases, 591/591 checks, 0 timeouts; per-case JSONs incl. 64 fix16 checks (painted, a11y, fold regression) |
| `after_r2/logs/{gate_run.log,fix_gates_run.log,fix_gates_run1_aborted.log,fmt.log,clippy.log,layers.log,license.log,spdx.log,check_spdx.json,docs.log,check_docs.json,test.log,static_audit.log,static_audit.json}` | R2 logs: gate driver, regression-gate driver, checks-step logs (docs 27/27, SPDX 99/0, `cargo test --workspace` 300/0/0 — 60 `ok` binaries; new unit tests + `ui_fix16_export_destination` 5) |
| `after_r2/fix9_gate/` | R2 `phase3_fix9_gate.py` at `269d5fd` → **PASS 8/8** (probes, kernel_validate, combine_cli, error_copy_cli, repair_honesty, corpus_boolean, harness 80/80 591/591, checks) |
| `after_r2/fix9_gate_run1_missing_fixture/` | fix9 gate run 1 (aborted): FAIL only `repair_honesty` on missing `fettle-bool/dragon_head_1.stl` (T-12); probes/kernel/combine/error_copy/corpus_boolean passed |
| `after_r2/fix8_gate/` | R2 `phase3_fix8_gate.py` at `269d5fd` → **PASS 6/6** (dragon_repair, dragon_deep, owlbear, corpus_sweep 200/200, harness 80/80 591/591, checks) |
| `after_r2/fix7_gate/` | R2 `phase3_fix7_gate.py` at `269d5fd` → **PASS 7/7** (deep_owner, deep_owner_repeat, deep_max_time_1, sigint_cancel, matrix 41 cells, owner_ops, checks) |
| `tools/verify/ui_harness/src/{fix16.rs,scenarios.rs,lib.rs}` | six `ui_fix16_*` cases (**64 checks**: painted-status, a11y, non-Export fold regression), AccessKit + painted-text helpers |
| `tools/verify/phase3_fix10_gate.py`, `phase3_fix8_gate.py`, `phase3_fix9_gate.py`, `phase3_fix7_gate.py` | fix10 gate (2 steps, 80-case / 591-check expectation, R2 key checks); fix8/fix9 expected harness count 80 only; fix7 gate |
| scratch `fettle-fix10/tester/` | `baseline-src` (`git archive 98df73d` + harness overlay), pinned baseline binaries, capture scripts, R2 smoke run (`r2/smoke_fix16`), `r2/inside_out_dir/` (removed `<repo>/out`), build/gate logs |
