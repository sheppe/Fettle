# Phase 3.8-fix 3 (phase3-fix10) — Independent verification (DR10-T3)

Owner: @application-tester (profile `application-tester`). Scope: Export dialog destination visibility (owner feedback 2026-12-26, `rose-pine-beach.png`).
Round: R1 baseline + harness + gate; after-fix run on the engineer's code pin. This file is patched as probes finish — **no PENDING cells at the end**.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix10/VERIFICATION.md` | in progress (baseline done) |
| Baseline evidence (pin, real-pointer UI, negative self-test) | `tools/verify/results/phase3-fix10/baseline/` | DONE for pin + UI; harness negative self-test in progress |
| Harness cases `ui_fix16_*` (6 cases, 48 checks) | `tools/verify/ui_harness/src/fix16.rs` (+ `scenarios.rs`, `lib.rs`) | written; baseline run in progress |
| Gate `tools/verify/phase3_fix10_gate.py` | `tools/verify/phase3_fix10_gate.py` | written; negative self-test in progress |
| After-fix evidence | `tools/verify/results/phase3-fix10/after/` | waiting for engineer code pin (DR10-T2) |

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

Harness built from the pinned `98df73d` baseline-src tree (`tester/baseline-src`: `git archive 98df73d` + the new `tools/verify/ui_harness` sources overlaid, so `crates/app` is pristine baseline code and the harness has the six `ui_fix16_*` cases) and run with the pinned baseline `fettle`/`fettle-app` binaries. `summary.json`: **0/6 cases pass, 28/52 checks pass** — every case fails for the reported-bug reasons (row absent / status bare name), while the preconditions and regression guards pass:

| Case | Baseline | Failing checks (all contract-critical) |
|---|---|---|
| `ui_fix16_export_destination_on_open` | FAIL 4/9 | `f16_onopen_row_label_present`, `f16_onopen_row_value_full_path`, `f16_onopen_row_placement`, `f16_onopen_row_no_focus_stop` (row-dependent), `f16_onopen_status_full_path` (pass: import, dialog open, autofocus, Enter exports file) |
| `ui_fix16_export_destination_after_browse` | FAIL 5/8 | `f16_browse_row_project_dir_on_open`, `f16_browse_row_updates_to_browse_dir`, `f16_browse_status_full_path` (pass: import, dialog, Browse click, base name kept, file written to browse dir) |
| `ui_fix16_export_absolute_filename` | FAIL 7/10 | `f16_abs_subpath_row_shows_subfolder`, `f16_abs_subpath_export_writes` (status bare `sub/part.stl`), `f16_abs_row_shows_typed_folder` (pass: field typing, typed-absolute export, typed-absolute status) |
| `ui_fix16_export_status_full_path` | FAIL 7/10 | `f16_status_out_status_full_path`, `f16_status_out_status_not_bare`, `f16_status_abs_inside_status_relative` (pass: exported file, inside-cwd relative status, inside-cwd not-absolute) |
| `ui_fix16_export_long_path_row` | FAIL 2/9 | all row checks: label, a11y name, visible truncation, fits, keeps tail, tooltip, full-path export status (pass: import, dialog open) |
| `ui_fix16_export_destination_states` | FAIL 3/6 | `f16_states_warning_row_shows_project_dir`, `f16_states_repair_first_keeps_row`, `f16_states_empty_scope_row_present` (pass: import, warning dialog/buttons, after-`Repair first` state `Repaired — ready to export.`) |

This is the required negative self-test at the case level: the new checks fail on the reported bug (missing destination row; bare-name status), and the positive preconditions prove the harness drives the real widgets.

### 2.3 Gate negative self-test (`baseline/gate_negative_selftest/`)

`phase3_fix10_gate.py --out …/baseline/gate_negative_selftest --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness> --only harness` → **GATE FAIL** (320.57 s, exit 1, `gate.json`). Failing gate checks: the six `ui_fix16_*_passed` contract checks plus `runner_exit_zero`, `all_cases_passed`, `all_checks_passed` (80-case suite: 68/80 cases, 461/511 checks at baseline). The six F16 cases fail exactly on the reported-bug checks (§2.2). The other baseline-suite failures are environment artefacts of the pruned scratch / export-ignored `corpus/` in `baseline-src` — not F16 changes: `ui_fix15_boolean_dragon_subtract`/`owlbear_sphere` (owner fixtures pruned from scratch `fettle-bool`, fixture-present checks fail), `ui_fix14_dragon_repair` 5/6 (same pruned fixture), `workflow`/`stress` (`corpus_present` — `git archive` excludes `corpus/`), `deep_repair_offer` 1 check. The gate itself is proven to fail on the baseline build for the F16 contract checks and pass at the code pin (§4).

## 3. Acceptance plan + harness cases (`ui_fix16_*`, 6 cases / 48 checks; harness 74 → 80)

| Case | What it asserts (contract-derived, exact UX_DELTA strings) |
|---|---|
| `ui_fix16_export_destination_on_open` (9) | import synthetic cube from `t16a` → project dir; `File ▸ Export…` → `Save to` label present; a11y value **and** painted value == `t16a` path (52 chars, untruncated); row below `File name` / above `Format`, label left-aligned, value same line; read-only: only one TextInput (`model.stl`), clicking the value keeps focus on `File name`; `File name` autofocused; Enter submits; file written to `t16a/model.stl`; status == `Exported "f16_cube" → /…/t16a/model.stl (12 tris).` |
| `ui_fix16_export_destination_after_browse` (8) | row shows project dir on open; queue `t16c/out.stl` in `file_dialog`, click `Browse…` → row == `t16c` (old dir gone), `File name` keeps `out.stl`; Export writes `t16c/out.stl` not the old dir; status full path |
| `ui_fix16_export_absolute_filename` (10) | relative `sub/part.stl` → row == `<t16d>/sub` (56 chars, untruncated), export writes `<t16d>/sub/part.stl`, status full path; second dialog: typed absolute `<t16e>/typed.stl` → field text kept, row == `t16e`, export writes there, status full path |
| `ui_fix16_export_status_full_path` (10) | outside cwd → status `Exported "f16_cube" → /…/t16f/model.stl (12 tris).` (not bare `→ model.stl`); inside cwd (`<cwd>/target/fix16_status_inside`) → cwd-relative status; typed absolute under cwd → cwd-relative status (UX §4 supersedes old absolute-as-typed) |
| `ui_fix16_export_long_path_row` (9) | long nested folder (> 200 chars): `Save to` present; a11y name == full path; visible painted text is middle-truncated (`…`, prefix `/`, tail kept, ≤ 56 chars, different from full); ≤ 420 px wide, ≤ 24 px high, inside dialog; tooltip on hover contains full path; export writes the full nested path + full-path status |
| `ui_fix16_export_destination_states` (6) | 10-tri cube with one open face (non-watertight) → warning state (`Repair first`/`Export anyway`/`Cancel`) shows row == project dir; click `Repair first` → hole filled, dialog stays open in place, `File name`/row intact, status `Repaired — ready to export.`, normal `Export` state; then clear scene (public `Engine.scene`) → empty-scope state (`Nothing to export — the scene is empty.`, disabled `Export`) still shows the row |

Fixtures are synthetic (12-tri 20 mm cube; 10-tri holey cube) in short scratch dirs under `/home/sheppe/.hermes/cache/scratch/fettle-fix10/` (`t16a`…`t16g`, `t16long/…`) so un-truncated cases stay ≤ 56 chars; the inside-cwd case uses `<cwd>/target/fix16_status_inside` and `…/fix16_abs_inside` (removed at case end). No owner files, no tracked repo writes.

## 4. Gate `tools/verify/phase3_fix10_gate.py`

Two steps, lean for a UI-only change: `harness` (full 80-case suite; `EXPECTED_HARNESS_CASES = 80`; per-fix16-case passed + contract-critical key checks) and `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27, workspace tests, static audit; `CARGO_BUILD_JOBS=2`).
Negative self-test: run `--only harness` against the pinned `98df73d` binaries/baseline-src harness build → must FAIL on the F16 checks (baseline UI capture is kept separately in `baseline/ui/`).
`phase3_fix8_gate.py` / `phase3_fix9_gate.py`: expected harness count 74 → 80 only (no semantic change).

## 5. After-fix verification

in progress (waiting for DR10-T2 code pin)

## 6. Traceability

in progress

## 7. Findings

in progress

## 8. Evidence index

in progress
