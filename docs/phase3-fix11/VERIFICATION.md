# Phase 3.8-fix 4 (phase3-fix11) — Independent verification (DR11-T3)

Owner: @application-tester (profile `application-tester`). Scope: dialog action buttons are never clipped — fixed footer outside the scrolling body, modal fits the viewport, no first-frame/stale clipping (owner report 2026-12-28, `gate-garden-shell.png`: "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons").
Round: R1 baseline + harness + gate; after-fix verification on the engineer's code pin. Skeleton patched as probes finish; no pending cells at the end.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix11/VERIFICATION.md` | **DONE — baseline `40e4a01` FAIL (F11-1) → after-fix `2e6eb44` PASS; verdict PASS** |
| Baseline evidence | `tools/verify/results/phase3-fix11/baseline/` | DONE (§2) |
| Harness cases `ui_fix17_*` (5 cases, 67 checks) | `tools/verify/ui_harness/src/fix17.rs` (+ `scenarios.rs`, `lib.rs`) | DONE — baseline 0/5 cases, 19/67 checks; after-fix 67/67 |
| Gate `tools/verify/phase3_fix11_gate.py` | `tools/verify/phase3_fix11_gate.py` (85-case expectation; fix8/9/10 counts updated 80→85) | DONE — negative self-test FAIL at `40e4a01` (only F17 fails); **GATE PASS at `2e6eb44`** (§5) |
| After-fix evidence | `tools/verify/results/phase3-fix11/after/` | DONE at code pin `2e6eb44` (§5) |

## 1. Contract (PLAN D-F11-1…5 + UX_DELTA.md normative numbers + UX checks 87–90)

- **D-F11-1** — Action buttons are never hidden or clipped. Every dialog's action row(s) (Cancel/primary, Export's `Repair first`/`Export anyway`/`Cancel`, Repair report's `Close`/`Try deep repair (slower)`, Keyboard shortcuts' `Close`, …) are pinned in a non-scrolling footer and fully visible inside the dialog on every frame, at every supported window size (min 960×600, default 1280×800, 1440×900), without scrolling — regardless of body content (error lines, banners, hints, long lists).
- **D-F11-2** — Only the body scrolls; the modal fits the viewport. Body gets a vertical scrollbar when content overflows; header and footer stay fixed. Modal height = content height capped at `V − 24` (576 at 600, 776 at 800, 876 at 900); chrome outside the scrolling body = 148 px; **body max height = 428 px at 960×600 / 628 px at 1280×800** (replaces the old `0.7 × viewport` cap). Footer geometry (§2): every action button inside the modal with **button bottom ≤ modal.bottom − 12**, rightmost button right edge = **modal.right − 16**; 32 px row painted in full.
- **D-F11-3** — No stale or first-frame clipping: the first painted frame is already final; content changes (error line, banner, Export state, report items, Preferences preset) and viewport resizes (1280↔960 both ways) re-measure so the **next painted frame** satisfies §2, with 0 px height variance across 5 settled frames; `dialog_layout_key` covers viewport width+height and content-changing state (Export scene state, `Save to` row presence); the `Save to` min-height workaround is removed (or justified in a comment + test).
- **D-F11-4** — Scope: dialog chrome/layout only; no copy/field/validation/label/order/width/keyboard/CLI/engine changes; error lines and warning banners are **body content above the footer** (today Cut, Cut-Custom, Lithophane, Export render the error after the action row).
- **D-F11-5** — Baseline before fix: concrete clipped-button case at `40e4a01`, new harness checks fail at baseline (negative self-test), after-fix verified on `:20` + harness, fix10/9/8/7 gates re-run at the fix pin.
- **UX checks 87–90** (docs/phase3/ux.md §16): 87 every dialog's bullets — buttons fully inside the modal at 1280×800/960×600; 88 tall body scrolls/footer fixed at 960×600 (modal height = 576 = V−24; wheel/keys/drag move body; footer rects unchanged; clickable; no scrollbar when body fits); 89 error line/warning banner never pushes the footer out (Cut, Cut-Custom, Hollow, Simplify, Emboss, Lithophane, Export × several errors); 90 first frame/resize/content change (same gaps; no clipped frame; 0 px variance over 5 frames).

## 2. Baseline at `40e4a01`

**Pin:** code = `40e4a01` (HEAD at dispatch `4484ca8` docs-only: `git diff 40e4a01..4484ca8 -- crates tools` empty; then engineer work + fix `8eb13f7` landed during R1 — see §5). Baseline binaries built from a clean `git archive 40e4a01` copy (`tester/baseline-src`, + `tools/verify/ui_harness` overlay, `corpus` symlink) and pinned in scratch:
`fettle-app` sha256 `902c9ad6b79a141cef008ed162c74282a9977fec10fa9b35f0e74a77fdaf0992`, `fettle` sha256 `c83a1f2d9b758eb93e1142492cbcaacc233e4669ef5a83b763c41925e8ef253a`, baseline-src harness (85 cases) sha256 `da6c9b7aab7acb6641d6c1fd1d6b0133360b8bae6c789bf888b0b21a01beb60b` (`baseline/pin.txt`). The worktree `target/release/fettle-app` was being rebuilt by the engineer during R1 and was never used for baseline.

### 2.1 Harness baseline (negative proof) — `baseline/harness_fix17/`

`ui_fix17_*` at `40e4a01` (baseline-src harness + pinned baseline binaries; final harness build): **0/5 cases pass, 19/67 checks pass** (identical totals to the first run before the `fill_full` colour/path refinements — those only widened the failing set). The failures are the defect itself: action rows inside the `ScrollArea` are cut by the scroll viewport's clip rect (painted fill height < 32 px) at both sizes, and tall bodies scroll the action row out of the modal entirely.

| Case | Baseline | Failing checks (sample of 48 failing) |
|---|---|---|
| `ui_fix17_dialog_footer_inside_modal` | **FAIL 9/41** | 30 of 36 dialog×size states fail `in_modal && visible && fill_full`: Import cut 4 px (1280 & 960), Export cut 4, Export warning cut 4 (3-button row), Export empty-scope **buttons 9 px below the modal bottom** (stale height after the scene empties: gap_b −9), Cut/Cut-Custom/Hollow/About/Preferences/Save-changes cut 4, Simplify cut **6**, Emboss/Lithophane cut 4; `emboss_long_err` at 960×600: buttons **23 px below the modal bottom and not painted** (scroll-away, `visible=false`); `lithophane_long_err` / `repairreport_long` / `kbdshortcuts` / `repairreport` pass (the last two already outside the scroll); aggregates `f17_inside_all_1280x800`/`_960x600`, `f17_footer_gaps_*` fail |
| `ui_fix17_dialog_tall_body_scrolls` | **FAIL 6/8** | `f17_tall_emboss_footer_inside` (Apply/Cancel 23 px below modal, unpainted), `f17_tall_emboss_footer_fixed_after_scroll`; body scroll itself works (wheel moves the `Text` marker) and the 60-item Repair report passes (footer already outside scroll; body moves, footer fixed) |
| `ui_fix17_dialog_error_line_keeps_footer` | **FAIL 2/6** | `f17_err_emboss_empty_footer_inside` (4 px clip), `f17_err_emboss_long_footer_inside` (scroll-away), `f17_err_hollow_footer_inside` (4 px), `f17_err_simplify_footer_inside` (6 px); Lithophane long error + Export error pass the button-inside test (their buttons sit above the error line) |
| `ui_fix17_dialog_resize_relayout` | **FAIL 0/7** | every check: Emboss 1280 (4 px clip), → 960 (clip / not inside), all 6 frames at 960 fail, back to 1280 (4 px); Preferences 960/1280/960 (4 px) |
| `ui_fix17_dialog_first_frame_geometry` | **FAIL 2/5** | `f17_first_emboss_footer_inside_on_first_frame` (first painted frame = frame 1: buttons clipped 4 px), `f17_first_emboss_following_frames_ok`, `f17_first_tall_emboss_footer_inside`; first-painted-frame index ≤ 2 and 60-item report first frame pass |

Measurement method: modal rect = painted `RectShape` with `PANEL_BG` fill + 1 px `BORDER` stroke containing the window centre; action buttons = `Button`-role AccessKit nodes labelled with the dialog's action labels nearest the modal; visibility = label text painted inside the node rect; **fill_full** = the button's painted fill rect (`ACCENT` 47,182,168 / `RAISED` 38,43,52 / `DANGER` 179,58,48) clipped by its `ClippedShape.clip_rect` still equals the full 32 px button rect (this is the clip the owner saw: 4–6 px cut at both sizes).

### 2.2 Gate negative self-test (`baseline/gate_negative_selftest/`)

`phase3_fix11_gate.py --out …/baseline/gate_negative_selftest --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness> --only harness` at `40e4a01` (env `DISPLAY=:20 XAUTHORITY=…`) → **GATE FAIL** (367.54 s, exit 1). **80/85 cases pass; the only failing cases are the five `ui_fix17_*` cases** (610/658 checks — the 48 failing checks are F17 checks); failing gate checks: `ui_fix17_dialog_footer_inside_modal_passed`, `ui_fix17_dialog_tall_body_scrolls_passed`, `ui_fix17_dialog_error_line_keeps_footer_passed`, `ui_fix17_dialog_resize_relayout_passed`, `ui_fix17_dialog_first_frame_geometry_passed`, plus `runner_exit_zero`, `all_cases_passed`, `all_checks_passed`.
The final negative self-test was re-run after the harness reached its final shape (`fill_full` clip check, disabled-button fill colour, 1200-char long-path fixture, widened `f10_frame` helper; baseline-src harness sha `13000b0248dcc861…`): **GATE FAIL — 80/85 cases, 610/658 checks, failed cases = exactly the five `ui_fix17_*` cases**, same gate checks. Earlier runs kept for the record: `gate_negative_selftest_run1_nodisplay/` (background run without `DISPLAY` → the render regression case failed on env only; 79/85), `gate_negative_selftest_run2_preclip/` (before the clip-aware `fill_full` check; `async_boolean` timing flake 69.8 ms > 50 ms under load), `gate_negative_selftest_run3_prewide/` (final fix17 checks, harness before the `f10_frame` height-bound widening; 80/85, 610/658).

### 2.3 Real-pointer baseline on `:20` (`baseline/ui/`, 30 captures: 15 states × {1280×800, 960×600})

Pinned baseline app `902c9ad6…` (`tester/pin/bin/fettle-app`), script `capture_real.py`, table `ui_table.json`, `README.md` + 30 PNGs. Method: full-root screenshots, tesseract OCR drives menus, PIL pixel analysis measures the modal frame (border-colour strokes) and the action-button fills (ACCENT / RAISED / DANGER connected components; painted fill height = full 32 px row when unclipped). No AT-SPI on this desktop — AccessKit rects come from the harness above.

**26 of 30 dialog-size captures are CLIPPED at baseline** (primary button painted fill 28/32 = 4 px cut by the body ScrollArea viewport in most dialogs at both sizes; further clipped rows in the states below); **PASS only for `Keyboard shortcuts` and `Repair report` at both sizes** (accent fill 32 px — their footers were already outside the scroll at baseline):

| Dialog / state | 1280×800 | 960×600 |
|---|---|---|
| Import STL — units (toolbar Import → GTK open → `cube.stl`) | CLIPPED fill 28/32 | CLIPPED 28/32 |
| Export (fresh) | CLIPPED 28/32 | CLIPPED 28/32 |
| Export warning (holey scene, 3-button row) | CLIPPED 28/32 (secondary 2×28) | CLIPPED 28/32 |
| Export empty-scope | not pointer-reachable (`File ▸ Export…` disabled on an empty scene) — harness instead: buttons **9 px below modal bottom**, fill clipped 32 | same (harness) |
| Cut (axis, Z) | CLIPPED 28/32 | CLIPPED 28/32 |
| Cut Custom | CLIPPED 28/32 | CLIPPED 28/32 |
| Hollow | CLIPPED 28/32 | CLIPPED 28/32 |
| Simplify | CLIPPED (slider accent 30/21 px, primary 28) | CLIPPED |
| Emboss (fresh) | CLIPPED 28/32 | CLIPPED 28/32 |
| Emboss + wrapped long-font error (Text `HELLO`, bad 500-char font path → Apply) | CLIPPED 28/32 (modal 523 px) | **no accent fill at all** — Apply/Cancel scrolled below the body viewport (modal 501 px on a 600 window; error text spans the body) |
| Image to Lithophane | CLIPPED 28/32 | CLIPPED 28/32 |
| Preferences | CLIPPED 28/32 | CLIPPED 28/32 |
| About Fettle | CLIPPED 28/32 | CLIPPED 28/32 |
| Keyboard shortcuts | **PASS fill 32/32** | **PASS 32/32** |
| Repair report (holey repair) | **PASS 32/32** | **PASS 32/32** |
| Save changes? (Add ▸ Box → File ▸ New) | CLIPPED 28/32 | CLIPPED 28/32 |

Baseline findings (same family as UX `UX-11-1`): (a) every action row inside the body ScrollArea is cut at the bottom by the scroll viewport (primary fill 28/32 at both sizes; the harness measures the same cut via the painted-fill clip rect: 4 px Import/Export/Cut/Hollow/Emboss/Lithophane/About/Preferences/Save-changes/Export-warning, 6 px Simplify); (b) **Export empty-scope**: clearing the scene while the Export dialog is open leaves the modal at its stale height — `Export`/`Cancel` sit **9 px below the modal bottom border** (`f17_inside_exportempty_*`: gap −9); (c) **long-path inline error**: Emboss with a long font-path error at 960×600 overflows the body cap — the action row scrolls out of the modal (**23 px below the modal bottom, not painted at all**); Export warning + error and Lithophane long error grow the modal up to 523 px (`1280x800_emboss_error.png`) with the button still cut; (d) first painted frame of a menu-opened Emboss already carries the 4 px clip; resizing 1280→960 re-clips the same button row.

## 3. Acceptance plan + harness cases `ui_fix17_*` (5 cases, 67 checks; harness 80 → 85)

| Case | What it asserts (contract-derived) |
|---|---|
| `ui_fix17_dialog_footer_inside_modal` (41) | 18 dialog states × {1280×800, 960×600}: Import STL, Export (normal), Export warning (3 buttons), Export empty-scope (scene cleared; `Export` disabled), Cut (axis), Cut Custom, Hollow, Simplify, Emboss, Lithophane, About Fettle, Preferences, Keyboard shortcuts, Repair report (repair of `corpus/real/39160.stl`, deep offer), Save changes, Emboss with long-font-path inline error, Lithophane with long-image-path inline error, 60-item Repair report. For each: dialog open, modal inside window, every action button node fully inside modal & window, its label painted, its fill rect **not clipped** (`fill_full`), plus aggregate `f17_footer_gaps_*` per size (UX §2: bottom gap ≥ 11 px i.e. ≤ modal.bottom−12 ±1 rounding; rightmost right gap 16 ±1.5) |
| `ui_fix17_dialog_tall_body_scrolls` (8) | at 960×600: (1) Emboss with long-font-path error (tall body): footer inside + `fill_full`, wheel over the body moves the `Text` marker, footer button rects unchanged after scroll, `Cancel` click closes the dialog; (2) 60-item Repair report: footer inside, wheel moves an item marker, footer fixed, `Close` click closes |
| `ui_fix17_dialog_error_line_keeps_footer` (6) | at 960×600: inline errors — Emboss empty text (`Enter some text to emboss.`), Emboss long font path (`Cannot read font …`), Hollow invalid thickness (`Wall thickness must be a positive number.`), Simplify invalid target (`Target triangles must be a whole number of at least 2.`), Lithophane long image path (`Cannot read image …`), Export bad path (`Cannot write …`): error label present in the dialog, footer buttons inside modal + painted + `fill_full` |
| `ui_fix17_dialog_resize_relayout` (7) | Emboss with long font error: 1280×800 ok → resize 960×600 (4 frames settle) ok → 6 further frames all ok → back 1280×800 ok; Preferences: 960 → 1280 → 960 each ok (modal inside window, footer inside + painted + `fill_full`) |
| `ui_fix17_dialog_first_frame_geometry` (5) | menu-opened Emboss at 960×600: first painted frame index ≤ 2, footer inside + `fill_full` on the first painted frame, every following frame ok; Emboss with a long error present from the start (state-set): first painted frame footer inside; 60-item Repair report: first painted frame footer inside |

Fixtures: synthetic 12-tri 20 mm cube / 10-tri holey cube written by the case; imports through the real Import dialog; repair source `corpus/real/39160.stl`; long-path errors from a non-existent 600-`x` path (what a wrapped long-path error produces); 60-item report via `Dialog::RepairReport` state (same shape the app builds), and the Export empty-scope state via the public `engine.scene` clear (not reachable by pointer — `File ▸ Export…` is disabled on an empty scene). Scratch dirs under the harness work dir; no owner files, no tracked writes.

## 4. Gate `tools/verify/phase3_fix11_gate.py`

Two steps, modelled on `phase3_fix10_gate.py`: `harness` (full 85-case suite at the 67-check fix17 harness — **658 checks**; `EXPECTED_HARNESS_CASES = 85`; per-fix17-case passed + contract-critical key checks; `no_timeouts`) and `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27, `cargo test --workspace`, static audit; `CARGO_BUILD_JOBS=2`). Per **D-F11-6** (right-sized verification), the fix7/fix8/fix9/fix10 regression gates are NOT re-run for this dialog-layout change (their expected harness count is updated 80→85 only); the gate `checks` step covers the cheap hygiene checks and the workspace tests include the dialog-driving UI tests (`ui_fix8_t8_dialogs`, `ui_fix13_cancel_repair`, `ui_fix14_*`, `ui_fix16_*`, the engineer 10 new `ui_fix17_dialog_footers` widget tests).
Negative self-test: `--only harness --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness>` at `40e4a01` → must FAIL on the F17 checks.
`phase3_fix8_gate.py` / `phase3_fix9_gate.py` / `phase3_fix10_gate.py`: expected harness count 80 → 85 only (check key `cases_total_expected`); no semantic change.

## 5. After-fix verification at code pin `2e6eb44` — verdict **PASS** (F11-1 closed)

**Pin:** code = `2e6eb44` (`fix(app): align dialog height budget with UX contract and drop Save-to workaround (DR11-T2)`; first fix `8eb13f7 fix(app): pin dialog action footers outside scrolling body (DR11-T2)`), HEAD at dispatch `33bdf5f` (docs, engineer R1 collected — code pin `2e6eb44`), then tester commits `a0a2185` (baseline) and this report's test commit. Files: `crates/app/src/lib.rs` and new `crates/app/tests/ui_fix17_dialog_footers.rs` (10 widget tests). `fettle` CLI unchanged.
**Change read (contract-relevant):** `show_dialog` is now three zones for every dialog — header (24 px title + separator), `ScrollArea::vertical` body, **fixed footer outside the scroll** (`dialog_footer_start` + `dialog_row`; Export warning 3-button row and empty-scope row, Repair report `Close`/`Try deep repair (slower)`, Keyboard shortcuts `Close`, …); inline error lines and warning banners are in the body **above** the footer (Cut, Cut-Custom, Lithophane, Export included); height policy `dialog_modal_max_height(V) = V − 24`, chrome 148 px, `dialog_body_max_height(V)` = 428 px @ 600 / 628 px @ 800, modal content-sized under the cap and body scrolls beyond (per-kind `id_salt`); `dialog_layout_key` now hashes viewport width+height and content-height drivers (text/error strings, Repair items/deep offer/result, Cut plane, Simplify mode/tris, Export scope/error/browse_dir + `scene_version`/selection, Preferences preset); the Export `Save to` min-height workaround is removed; frame margin `symmetric(16,15)` so the outer 16 px padding includes the 1 px stroke. No copy/validation/CLI/engine changes.
**Binaries at `2e6eb44`** (built in the clean pin tree; `after/logs/binaries.sha256`, `after/gate.json`): `fettle` `4dcdd7e0e878ee28…` (unchanged), `fettle-app` `6f87b3fed04387b71d0c5a470138106e27fdd852f156010e7ba76d12bb2eef7d`, `fettle-ui-harness` `45d06ad73c132e16faaca0df8c968bdf2f583481a64b0cf3ee4e9241d02bbce8` (85 cases, 67-check fix17 suite), `mesh_inspect` `59108bbe…` (unchanged).

### 5.1 Gate at `a0a2185` (code `2e6eb44`) → **GATE PASS** (`after/gate.json`, `after/logs/gate_run.log`, 09:22:08→09:30:18)

| Step | Result | Measured |
|---|---|---|
| `harness` | **PASS** (360.89 s) | **85/85 cases, 658/658 checks, 0 failed, 0 timeouts**; `ui_fix17_dialog_footer_inside_modal` 41/41, `…tall_body_scrolls` 8/8, `…error_line_keeps_footer` 6/6, `…resize_relayout` 7/7, `…first_frame_geometry` 5/5 (= **67/67** fix17 checks, 19/67 at baseline); all 80 prior cases pass (dialog-driving UI cases included: `ui_fix8_t8_dialogs`, `ui_fix13_cancel_repair`, `ui_fix14_*`, `ui_fix15_*`, `ui_fix16_*`) |
| `checks` | **PASS** (128.0 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **100 files / 0 missing** ✓ (new test file has the header), docs **27/27** ✓, `cargo test --workspace` **312 passed / 0 failed / 0 ignored** ✓ (61 test binaries "ok", incl. `tests/ui_fix17_dialog_footers.rs`), static audit ✓ |

Run 1 (`after/gate_run1_ui_fix13_helper.json`, kept): harness 84/85 — only `ui_fix13_cancel_repair` failed (`deep_button_clicked=false`; 11/21 checks) because the tester-side helper `f10_frame()` capped modal height at 720 px while a tall Repair report now legitimately reaches 776 px (V−24) → the dialog-scoped click helper could not find the frame. `f10_frame` height bound widened to ≤ 900 (T-13, tester tooling only); `ui_fix13_cancel_repair` then passed 23/23; run 2 PASS above. `checks` was identical in run 1 (docs 27/27, SPDX 100/0, tests 312/0/0).

### 5.2 Harness detail at `2e6eb44` — 67/67 fix17 checks pass

Footer geometry per UX_DELTA §2 (measured in the gate run; modal rect = painted frame, buttons = AccessKit rects, `fill_full` = painted fill not cut by any clip rect):

| Dialog state | Modal (960×600) | Buttons / evidence |
|---|---|---|
| Import STL — units | 482×252 at (239,174) | Import + Cancel: bottom gap **16**, rightmost right gap 17, fill 32/32 |
| Export (fresh) | 522×334 | Export + Cancel: gap 16 / 17, fill 32/32 |
| Export warning | 522×356 at (219,122) | Repair first, Export anyway, Cancel — 3-button footer, all inside, fill 32/32 |
| Export empty-scope | 522×356 at (219,122) | `Export` disabled (dimmed fill recognised), Cancel; gap 16, fill 32/32 (was 9 px below the modal at baseline) |
| Cut Custom | 522×474 | Cut + Cancel inside, fill 32/32 |
| Emboss (fresh) | 562×402 | Apply + Cancel, fill 32/32 |
| **Emboss + long-font-path error** | **562×576 at (199,12)** = V−24 | Apply + Cancel inside modal, fill 32/32 (body scrolls; was scrolled out and unpainted at baseline); at 1280×800: 562×629 < 776, fill 32/32 |
| Lithophane + long image-path error | 562×576 | Create + Cancel, fill 32/32 |
| Repair report 60 items | 562×576 (960), 562×776 (1280 = V−24) | Close inside, fill 32/32 (footer fixed while body scrolls) |
| Preferences / Save changes / About / Keyboard shortcuts | 337 / 164 / 297 / 550 px | all buttons inside modal & window, fill 32/32, gap 16 / 17 |

Aggregates: `f17_inside_all_1280x800`, `f17_inside_all_960x600`, `f17_modal_fits_viewport_all`, `f17_footer_gaps_1280x800`, `f17_footer_gaps_960x600` all pass (every dialog: button bottom gap 16 ≥ 12; rightmost button right edge = modal.right − 17 = 16 px margin + 1 px frame stroke).
Tall-body scroll (960×600): Emboss 1200-char error — wheel over the body moves the `Text` marker out of view; button rects identical before/after; footer fixed; `Cancel` click closes. 60-item report — wheel moves the item marker; `Close` click closes. Error lines (6 cases): error label present + painted, footer inside with fill 32/32. Resize: Emboss 1280→960 (6 frames, all ok) → 1280 ok; Preferences 960→1280→960 ok. First frame: menu-opened Emboss first painted frame = frame 1 with footer inside (fill 32/32, gap 16) and all following frames ok; tall Emboss & 60-item report from first painted frame inside.

### 5.3 Real-pointer after capture on `:20` (`after/ui/`, 30 + 4 shots, `ui_table.json`, `extras.json`)

Same driver/analysis as baseline, fixed app `6f87b3fe…`:
- **30/30 dialog-size captures PASS** — every dialog paints a full **32 px** primary fill inside the modal at both 1280×800 and 960×600 (baseline 26/30 clipped: 28/32 or missing). Heights: fresh dialogs 240–550 px; Emboss long-font error 960×600 → **577 px** (V−24) with the error text in the scrolling body and Apply/Cancel 32 px visible; 1280×800 → 630 px (< 776); Export warning 356; Cut Custom 474; Export empty-scope not pointer-reachable (harness covers).
- **Scroll proof** (`960x600_tall_error_before_scroll.png` → `…_after_scroll.png`): modal identical 562×577 at (205,83) in both; footer `Apply` (662,611 88×32) and `Cancel` (566,611 88×32) identical; a body field component at (548,185) present before 6 wheel notches is gone after → body moved, footer did not.
- **Resize proof** (`1280x800_resize_before.png` → `960x600_resize_after.png`): Emboss open, window resized 1280→960: modal re-centred (365,270)→(205,170), footer buttons 32 px inside the modal at both sizes.
- Baseline → after summary: 26/30 clipped → **0/30 clipped**; Keyboard shortcuts + Repair report stay passing; Export empty-scope (harness: buttons 9 px below modal → inside, fill 32/32); Emboss tall error (harness: unpainted scrolled-away buttons → inside, body scrolls, footer fixed).

### 5.4 Right-sized verification (D-F11-6)

Per ruling D-F11-6 no fix7/fix8/fix9/fix10 regression gates or unrelated feature sweeps were re-run for this dialog-chrome-only diff (those gates' only change is the expected harness count 80→85). Executed: fix11 gate (harness 85 cases incl. all dialog-driving UI cases + checks), negative self-test at `40e4a01`, and the real-pointer `:20` baseline/after captures (30 + 4 shots each).

## 6. Traceability (UX_DELTA checks 87–90 + PLAN D-F11-1…6)

| Item | Where verified | Result |
|---|---|---|
| 87 / D-F11-1: every dialog's action buttons fully inside the modal at 1280×800 & 960×600; rightmost right edge = modal.right − 16 (measured 17 = 16 margin + 1 stroke); button bottom ≤ modal.bottom − 12 (measured gap 16); row painted 32 px | harness `ui_fix17_dialog_footer_inside_modal` 41/41 + real-pointer 30/30 (fill 32/32) | **PASS** |
| 88 / D-F11-2: tall body scrolls at 960×600 (modal V−24 = 576), footer fixed, buttons clickable, no scrollbar when body fits, body budgets 428/628 | harness `ui_fix17_dialog_tall_body_scrolls` 8/8; real-pointer scroll before/after (modal 577, footer identical, body moved) | **PASS** |
| 89 / D-F11-1/2: inline error lines & warning banner never push the footer out; error text in body above footer | harness `ui_fix17_dialog_error_line_keeps_footer` 6/6 (Emboss empty/long, Hollow, Simplify, Lithophane long, Export bad path); Export warning row in `footer_inside` (3 buttons, fill 32/32) | **PASS** |
| 90 / D-F11-3: first painted frame final; content change & resize re-measure; no clipped frame; Export fresh/Browse/warning first frames with `Save to` workaround removed | harness `ui_fix17_dialog_first_frame_geometry` 5/5, `…resize_relayout` 7/7 (6 settled frames all ok), `ui_fix16_*` export first-frame cases still pass in the 85-case suite; real-pointer resize before/after | **PASS** |
| D-F11-4 scope: dialog chrome only; no copy/validation/width/CLI/engine change | `fettle` sha unchanged `4dcdd7e0…`; SPDX 100/0; 85-case harness incl. all prior UI cases pass; workspace 312 tests | **PASS** |
| D-F11-5/D-F11-6: baseline before fix; negative self-test; no unrelated gates | §2.1 (0/5, 19/67), §2.2 (80/85, F17 only), §5.4 | **PASS** |
| DoD 1–4 (tester part) | 1 PASS (harness + real pointer), 2 PASS (resize), 3 PASS (errors), 4 PASS (tests/gates) | **PASS** |

## 7. Findings

| ID | Sev | Symptom | Repro / root cause | Status |
|---|---|---|---|---|
| **F11-1** | **P1** | Dialog action buttons clipped at the bottom in most dialogs at 1280×800 and 960×600 (primary fill 28/32 = 4 px cut; Simplify 6 px; Export warning row scrolls with the body), Export empty-scope buttons 9 px below the modal border (stale height), a long-path inline error at 960×600 scrolls the Emboss action row completely out of the modal (23 px below, unpainted); Keyboard shortcuts + Repair report pass (footers already outside scroll). | Baseline `40e4a01`: harness `ui_fix17_*` 0/5 (19/67) + real pointer 26/30 clipped (`baseline/ui/`); `show_dialog` wrapped body+actions in `ScrollArea::max_height((0.7·V).clamp(200,520))`, no fixed footer, layout key missing viewport width/content state (`crates/app/src/lib.rs` at `40e4a01`). **Fixed at `2e6eb44`** (fixed footer outside scroll for every dialog, body-only scroll, V−24 modal cap, layout key covers viewport + content drivers, `Save to` workaround removed). **Verified:** gate PASS (85/85, 658/658, checks 312 tests), real-pointer 30/30 PASS at both sizes, scroll/resize proofs. | **CLOSED** — fixed `2e6eb44`, verified §5 |
| T-13 | P3 | After the fix, `ui_fix13_cancel_repair` failed in the first after-gate run (`deep_button_clicked=false`) because tester helper `f10_frame()` filtered modal height ≤ 720 px while a tall Repair report now legitimately reaches 776 px (V−24) → the dialog-scoped click helper couldn't find the frame; run 1 kept as `after/gate_run1_ui_fix13_helper.json`. | Tester tooling only: `f10_frame` height bound 720 → 900 (`tools/verify/ui_harness/src/fix10.rs`); `ui_fix13_cancel_repair` passed 23/23, gate run 2 PASS. No app change. | closed (tooling) |

**Open findings: none** at code pin `2e6eb44`. Observations: (1) measured footer gaps are bottom 16 px / rightmost right 17 px from the painted modal rect edge — the 16 px frame margin plus the 1 px stroke, consistent with UX §2's "≤ modal.bottom − 12" and "right = modal.right − 16"; (2) Export empty-scope is not reachable by pointer on a clean scene (`File ▸ Export…` disabled) — covered by the harness state test; (3) the tester harness's disabled-Export fill is the dimmed RAISED colour (19,22,26,128) and the tall-body fixture needs a 1200-char bad path to exceed the 428 px body budget at 960×600 (both accounted for in `fix17.rs`; baseline totals unchanged 0/5, 19/67).
**Verdict: PASS at `2e6eb44`** — D-F11-1…6 and UX checks 87–90 pass on harness, gate, and real-pointer capture; F11-1 closed.

## 8. Evidence index

| Path | Contents |
|---|---|
| `baseline/pin.txt` | pin `40e4a01`, baseline binaries + baseline-src harness sha256, case count 85 |
| `baseline/harness_fix17/{summary.json,cases/*}` | `ui_fix17_*` at baseline: 0/5 cases, 19/67 checks (final harness) |
| `baseline/gate_negative_selftest/gate.json` + `gate_run.log` | final baseline negative self-test: GATE FAIL, 80/85 cases, only the 5 F17 cases fail; 610/658 checks |
| `baseline/gate_negative_selftest_run1_nodisplay/`, `…_run2_preclip/`, `…_run3_prewide/` | earlier baseline runs kept (env DISPLAY, pre-clip-check harness, pre-`f10_frame` widening) |
| `baseline/ui/{*.png,ui_table.json,README.md,capture_real.py}` | real-pointer baseline: 30 shots (15 states × 2 sizes), pixel table, method, driver (26/30 clipped) |
| `after/gate.json` + `after/logs/gate_run.log` | **after gate at `2e6eb44`**: **GATE PASS** — harness 85/85, 658/658; checks PASS (tests 312/0/0, docs 27/27, SPDX 100/0) |
| `after/gate_run1_ui_fix13_helper.json` + `after/logs/gate_run1.log` | first after-gate run (84/85, `ui_fix13_cancel_repair` helper cap; T-13) |
| `after/harness/{summary.json,cases/*}` | after full 85-case harness incl. 67/67 fix17 checks + data |
| `after/logs/{binaries.sha256, fmt,clippy,layers,license,spdx,docs,test,static_audit logs, check_spdx.json, check_docs.json}` | checks-step logs at `2e6eb44` (SPDX 100/0, docs 27/27, tests 312/0/0) |
| `after/ui/{*.png,ui_table.json,extras.json,README.md,after_extras.py}` | after real-pointer: 30/30 PASS shots, scroll before/after, resize before/after, 1280 Cut Custom |
| `tools/verify/ui_harness/src/{fix17.rs,fix10.rs,scenarios.rs,lib.rs}` | 5 `ui_fix17_*` cases (67 checks); `f10_frame` height bound 720→900 |
| `tools/verify/phase3_fix11_gate.py`, `phase3_fix8_gate.py`, `phase3_fix9_gate.py`, `phase3_fix10_gate.py` | fix11 gate (85 cases, 658 checks; key F17 checks); sibling gates expected count 80→85 only |
| scratch `fettle-fix11/tester/` | `baseline-src` (git archive 40e4a01 + harness), pinned baseline binaries & `pin/bin/fettle-app`, R1 probes (`probe/`), capture script runs, gate logs |
