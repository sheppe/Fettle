# Phase 3.8-fix 3 (phase3-fix10) — Independent verification (DR10-T3)

Owner: @application-tester (profile `application-tester`). Scope: Export dialog destination visibility (owner feedback 2026-12-26, `rose-pine-beach.png`).
Round: R1 baseline + harness + gate; after-fix run on the engineer's code pin. This file is patched as probes finish — **no PENDING cells at the end**.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix10/VERIFICATION.md` | DONE — baseline + after at `70e4929`; **verdict FAIL (F10-1, P1)** pending fix round |
| Baseline evidence (pin, real-pointer UI, negative self-test) | `tools/verify/results/phase3-fix10/baseline/` | DONE (§2) |
| Harness cases `ui_fix16_*` (6 cases, 58 checks) | `tools/verify/ui_harness/src/fix16.rs` (+ `scenarios.rs`, `lib.rs`) | DONE — fail at baseline (0/6, 28/58), pass 52/58 at `70e4929` (6 painted-status checks fail = F10-1) |
| Gate `tools/verify/phase3_fix10_gate.py` | `tools/verify/phase3_fix10_gate.py` | DONE — negative self-test FAIL at `98df73d`; **GATE FAIL at `70e4929`** (harness step, F10-1) |
| After-fix evidence | `tools/verify/results/phase3-fix10/after/` | DONE at code pin `70e4929` (§5) |

## 1. Contract (PLAN D-F10-1…5 + **UX_DELTA.md** normative)

- **D-F10-1** — Export dialog shows the resolved destination on open and after Browse; one resolver drives displayed text and `try_export` (displayed == written).
- **D-F10-2** — Post-export status names the real destination: cwd-relative inside cwd; full absolute path outside cwd (never bare file name); absolute-typed path under cwd → cwd-relative.
- **D-F10-3** — Long paths at 488 px inner width: middle ellipsis (`truncate_middle(folder, 56)`, ≤ 420 px, single 16 px line, prefix + folder-name tail kept); full path reachable via accessible name and hover tooltip; no overflow.
- **D-F10-4** — Export flow only: `File name` semantics (base name or absolute path; absolute wins; field text not rewritten), `Browse…` native picker, no CLI/engine string changes, no special-casing.
- **D-F10-5** — Baseline reproduces the owner complaint; harness cases fail at baseline; fixed at the code pin; no regressions.
- UX_DELTA normative strings (read after it landed 2026-12-28 ~14:15): row label **`Save to`**, read-only Label (no focus stop), placed directly below the `File name` row and above `Format`; present in normal, watertight-warning and empty-scope states; `Repair first` keeps `file_name`, `browse_dir` and the row; `File name` autofocus + Enter unchanged.

## 2. Baseline at `98df73d`

**Pin:** code = `98df73d` (HEAD at dispatch `e0d4a1e`, docs-only commits above the code pin). Binaries rebuilt at `98df73d` and pinned in scratch:
`fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31`, `fettle-app` sha256 `a5bb04d26c70a356525714ea75a34cd39bf91a04cd786ad0c457253f8a92ddd4` (`baseline/pin_binaries.sha256`; note the pre-rebuild `target/release/fettle-app` at 14:02 was a stale binary and was rebuilt before pinning).

### 2.1 Real-pointer baseline on `:20` (`baseline/ui/`, script `ui_baseline_capture.sh`, README with method)

Pinned app build launched on `:20` (1440×900; window 1280×800 at (6,71)) with a real pointer (`xdotool`), cwd = repo root, opened synthetic project `tester/baseline/scene.fettle` (one 20×20×20 `Box 1`, 12 tris; project folder = `<scratch>/fettle-fix10/tester/baseline`, outside cwd):

- `00_scene_open.png` — app window, status `Opened scene.fettle — 1 object, format version 1.`
- `01_export_dialog_open.png` + `crop_dialog_baseline.png` (vision-verified) — **`File ▸ Export…` dialog shows only `File name [model.stl] [Browse…]`, `Format`, `Units`, `Scope`, `Cancel`/`Export`: no folder or path row on first open.**
- Enter in the autofocused `File name` field submitted the export; `02_after_export.png` OCR: **`Exported "Box 1" → model.stl (12 tris).`** — folder dropped (file written to `/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/baseline/model.stl`, outside cwd).
- Evidence level: real pointer + screenshots + OCR (`tesseract -l deu`; the only traineddata installed) + vision-verified crops. AT-SPI a11y tree of the real app could not be read on the bot desktop (`org.a11y.atspi.Registry: unit failed`, recorded in `a11y_attempt.txt`); widget-level a11y text/rects are covered by the harness AccessKit tree (below). `Browse…` native picker is covered via the `QueueFileDialog` seam in the harness (`ui_fix16_export_destination_after_browse`).
- Baseline verdict: **FAIL** — owner complaint reproduced (no destination on open; bare-name status outside cwd).

### 2.2 Harness baseline (negative proof) — `baseline/harness_new/`

Harness built from the pinned `98df73d` baseline-src tree (`tester/baseline-src`: `git archive 98df73d` + the new `tools/verify/ui_harness` sources overlaid, so `crates/app` is pristine baseline code and the harness has the six `ui_fix16_*` cases) and run with the pinned baseline `fettle`/`fettle-app` binaries. `summary.json`: **0/6 cases pass, 28/58 checks pass** — every case fails for the reported-bug reasons (row absent / status bare name / painted status bare name), while the preconditions and regression guards pass:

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

`phase3_fix10_gate.py --out …/baseline/gate_negative_selftest --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness> --only harness` → **GATE FAIL** (320.57 s, exit 1, `gate.json`). Failing gate checks: the six `ui_fix16_*_passed` contract checks plus `runner_exit_zero`, `all_cases_passed`, `all_checks_passed` (80-case suite: 68/80 cases, 461/511 checks at baseline). The six F16 cases fail exactly on the reported-bug checks (§2.2). The other baseline-suite failures are environment artefacts of the pruned scratch / export-ignored `corpus/` in `baseline-src` — not F16 changes: `ui_fix15_boolean_dragon_subtract`/`owlbear_sphere` (owner fixtures pruned from scratch `fettle-bool`, fixture-present checks fail), `ui_fix14_dragon_repair` 5/6 (same pruned fixture), `workflow`/`stress` (`corpus_present` — `git archive` excludes `corpus/`), `deep_repair_offer` 1 check. The gate itself is proven to fail on the baseline build for the F16 contract checks (this negative self-test ran with the harness build just before the T-9 painted-status checks were added; the six F16 case failures are identical; §2.2 uses the final 58-check harness).

## 3. Acceptance plan + harness cases (`ui_fix16_*`, 6 cases / 58 checks; harness 74 → 80)

| Case | What it asserts (contract-derived, exact UX_DELTA strings) |
|---|---|
| `ui_fix16_export_destination_on_open` (10) | import synthetic cube from `t16a` → project dir; `File ▸ Export…` → `Save to` label present; a11y value **and** painted value == `t16a` path (52 chars, untruncated); row below `File name` / above `Format`, label left-aligned, value same line; read-only: only one TextInput (`model.stl`), clicking the value keeps focus on `File name`; `File name` autofocused; Enter submits; file written to `t16a/model.stl`; status == `Exported "f16_cube" → /…/t16a/model.stl (12 tris).` — asserted both on `status_message()` and on the **painted status-bar text** (`f16_painted_status_texts`) |
| `ui_fix16_export_destination_after_browse` (9) | row shows project dir on open; queue `t16c/out.stl` in `file_dialog`, click `Browse…` → row == `t16c` (old dir gone), `File name` keeps `out.stl`; Export writes `t16c/out.stl` not the old dir; status full path |
| `ui_fix16_export_absolute_filename` (11) | relative `sub/part.stl` → row == `<t16d>/sub` (56 chars, untruncated), export writes `<t16d>/sub/part.stl`, status full path; second dialog: typed absolute `<t16e>/typed.stl` → field text kept, row == `t16e`, export writes there, status full path (state string **and** the painted status-bar text) |
| `ui_fix16_export_status_full_path` (13) | outside cwd → status `Exported "f16_cube" → /…/t16f/model.stl (12 tris).` (not bare `→ model.stl`); inside cwd (`<cwd>/target/fix16_status_inside`) → cwd-relative status; typed absolute under cwd → cwd-relative status (UX §4 supersedes old absolute-as-typed); each asserted on the state string and on the painted status-bar text |
| `ui_fix16_export_long_path_row` (9) | long nested folder (> 200 chars): `Save to` present; a11y name == full path; visible painted text is middle-truncated (`…`, prefix `/`, tail kept, ≤ 56 chars, different from full); ≤ 420 px wide, ≤ 24 px high, inside dialog; tooltip on hover contains full path; export writes the full nested path + full-path status |
| `ui_fix16_export_destination_states` (6) | 10-tri cube with one open face (non-watertight) → warning state (`Repair first`/`Export anyway`/`Cancel`) shows row == project dir; click `Repair first` → hole filled, dialog stays open in place, `File name`/row intact, status `Repaired — ready to export.`, normal `Export` state; then clear scene (public `Engine.scene`) → empty-scope state (`Nothing to export — the scene is empty.`, disabled `Export`) still shows the row |

Fixtures are synthetic (12-tri 20 mm cube; 10-tri holey cube) in short scratch dirs under `/home/sheppe/.hermes/cache/scratch/fettle-fix10/` (`t16a`…`t16g`, `t16long/…`) so un-truncated cases stay ≤ 56 chars; the inside-cwd case uses `<cwd>/target/fix16_status_inside` and `…/fix16_abs_inside` (removed at case end). No owner files, no tracked repo writes.

## 4. Gate `tools/verify/phase3_fix10_gate.py`

Two steps, lean for a UI-only change: `harness` (full 80-case suite; `EXPECTED_HARNESS_CASES = 80`; per-fix16-case passed + contract-critical key checks) and `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27, workspace tests, static audit; `CARGO_BUILD_JOBS=2`).
Negative self-test: run `--only harness` against the pinned `98df73d` binaries/baseline-src harness build → must FAIL on the F16 checks (baseline UI capture is kept separately in `baseline/ui/`).
`phase3_fix8_gate.py` / `phase3_fix9_gate.py`: expected harness count 74 → 80 only (no semantic change).

## 5. After-fix verification at code pin `70e4929` — verdict **FAIL (1 P1 open: F10-1)**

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

### 5.4 Regression gates

Not re-run at `70e4929`: since the pin FAILs the phase gate on F10-1, the fix9/fix8/fix7 gates are deferred to the fix-round code pin (they now expect the 80-case harness; at an unfixed pin their harness steps would fail on the same 4 `ui_fix16_*` cases). They will be recorded at the next pin.

## 6. Traceability (UX_DELTA checks 83–86 + PLAN rulings)

| Item | Where verified | Result at `70e4929` |
|---|---|---|
| 83 / D-F10-1: `Save to` row visible on open, placement/read-only/no focus stop/autofocus/Enter, all three dialog states | `on_open`, `states`, real pointer short | **PASS** |
| 84 / D-F10-1: row tracks Browse (`QueueFileDialog`), relative subpath, typed absolute; displayed == written | `after_browse`, `absolute`, files on disk + status | **PASS** |
| 85 / D-F10-3: long path middle-truncated ≤ 56 chars / ≤ 420 px / 16 px line, tail kept, a11y name + tooltip full | `long_path`, real pointer long | **PASS** |
| 86 / D-F10-2: status path rule (full outside cwd, relative inside, typed-abs inside) | state string ✓ in 4 cases; **painted status ✗ in 4 cases; real pointer ✗** | **FAIL — F10-1** |
| D-F10-4 scope: Export flow only, no CLI changes, File name/OS picker semantics preserved | `fettle` sha unchanged `4dcdd7e0…`; 74 prior cases pass; absolute wins + field text kept | **PASS** |
| Keyboard: File name autofocus, Enter submits, row Label only, no focus stop | `on_open` checks; all pass | **PASS** |
| Negative self-test at `98df73d` (harness 0/6 cases, 28/58 checks; gate FAIL) | §2.2, §2.3 | **PASS (proof)** |
| DoD 1/2/3/4 | 1 PASS; 2 **FAIL (F10-1)**; 3 PASS; 4 **FAIL** (gate FAIL at pin; fix8/fix9/fix7 deferred to fix round) | **FAIL** |

## 7. Findings

| ID | Sev | Symptom | Repro / root cause | Status |
|---|---|---|---|---|
| **F10-1** | **P1** | After Export the **visible status bar** still shows the bare file name: `Exported "Box 1" → model.stl (12 tris).` (or `→ out.stl` / `→ typed.stl`), for outside-cwd, inside-cwd, Browse and typed-absolute destinations alike. The in-memory `status_message()` holds the corrected full/relative path, so state-level checks pass; the painted status label and its accessible name lose the folder — D-F10-2 / UX check 86 fail on screen. | Repro: real pointer `:20` at `70e4929` (`after/ui/short_02_after_export.png` — `--open <scratch>/t16ui/scene.fettle` from repo cwd → toolbar Export → Enter), or harness `ui_fix16_export_status_full_path` painted checks. Root cause: `status_bar` renders `status_display_names(&self.status)` (fn at `crates/app/src/lib.rs:185–218`; call in `status_bar` ~5875 at `70e4929`), which rewrites every whitespace token containing `/` to its `file_name()`; unit test `status_display_names_keep_file_names_and_non_paths` (~9780) pins `Exported "body" → /tmp/out/model.stl …` → `… → model.stl …`. UX_DELTA §4 requires the status string to carry the complete path (only visual width truncation + tooltip/a11y full). | **OPEN** — fix round needed (engineer). Tester did not modify app code. |
| T-9 | P3 | Harness originally asserted only `status_message()`; painted-text checks added (`f16_*_status_visible_*`, 6 checks) after the real-pointer capture exposed the rendering transform; harness `ui_fix16_*` now 58 checks. | `fix16.rs` (`f16_painted_status_texts`), gate key checks updated | closed (test hardening) |
| T-10 | P3 | Owner fixtures pruned from scratch (`fettle-bool/`, `fettle-dragon/`) after phase3-fix9, so `ui_fix14_dragon_repair` / `ui_fix15_*` failed fixture-present in the first after-gate attempt. Restored from the source media with pinned shas: `dragon_head_1.stl` `16f71859…` (25,001,934 B, copy of `/run/media/…/dragon head 1.stl`), `dragon_repaired.stl` `b972c440…` (25,002,084 B, `fettle repair`), `owlbear_repaired.stl` `b4a92c1e…` (80,000,584 B, `fettle repair --deep` of the read-only attachment copy) → all pass. | commands in this report; scratch only (no commits of owner files) | closed (env) |
| T-11 | P3 | First after-gate run contaminated (fixtures restored mid-run; concurrent `:20` capture broke `render_correctness_regression` pixel check) → kept as `after/gate_run1_contaminated.json`, re-run clean (76/80 with only the 4 F10-1 cases failing). | gate logs | closed (tooling) |

**Open findings: 1 P1 (F10-1).** No P0, no P2. Observations: dialog half of the owner complaint is fixed and independently confirmed on screen; status half is fixed only in the state string, not on screen.

## 8. Evidence index

| Path | Contents |
|---|---|
| `baseline/binaries.sha256`, `baseline/pin.txt`, `baseline/pin_binaries.sha256` | baseline pin `98df73d` (HEAD `e0d4a1e`), binary sha256s |
| `baseline/ui/` | real-pointer baseline: dialog without folder, bare status, OCR, crops, README, capture script |
| `baseline/harness_new/` | `ui_fix16_*` at baseline: 0/6 cases, 28/58 checks (per-case JSON + summary + run script) |
| `baseline/gate_negative_selftest/` | `phase3_fix10_gate.py --only harness` at baseline: GATE FAIL, all six `ui_fix16_*_passed` fail (68/80, 461/511 checks; other fails are pruned scratch/corpus artefacts) |
| `after/gate.json` + `after/logs/gate_run.log` | clean gate run at `70e4929` (head `ddb89ef`): **GATE FAIL** — harness 76/80 (4 F10-1 cases), checks PASS |
| `after/gate_run1_contaminated.json` + `after/logs/gate_run1.log` | first after-gate attempt (contaminated, kept for the record) |
| `after/harness/{summary.json,cases/*}` | after full 80-case harness: 76/80 cases, 579/585 checks, 0 timeouts; per-case JSONs incl. all fix16 checks + data |
| `after/ui/` | after real-pointer: dialog `Save to` row (short), long-path truncated row + hover tooltip, post-export status (bare name = F10-1), OCR, README, scripts |
| `after/logs/{binaries.sha256,fmt.log,clippy.log,layers.log,license.log,spdx.log,check_spdx.json,docs.log,check_docs.json,test.log,static_audit.log}` | checks step logs: docs 27/27, SPDX 99/0, tests 299/0/0 |
| `tools/verify/ui_harness/src/{fix16.rs,scenarios.rs,lib.rs}` | six `ui_fix16_*` cases (58 checks) incl. painted-status checks, AccessKit + painted-text helpers |
| `tools/verify/phase3_fix10_gate.py`, `tools/verify/phase3_fix8_gate.py`, `tools/verify/phase3_fix9_gate.py` | fix10 gate (2 steps, 80-case expectation); fix8/fix9 expected harness count 74 → 80 only |
| scratch `fettle-fix10/tester/` | `baseline-src` (`git archive 98df73d` + harness overlay), pinned baseline binaries, capture scripts, after smoke reports, `dbgui_after/` diagnostic screenshots |
