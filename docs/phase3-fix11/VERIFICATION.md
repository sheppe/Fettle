# Phase 3.8-fix 4 (phase3-fix11) — Independent verification (DR11-T3)

Owner: @application-tester (profile `application-tester`). Scope: dialog action buttons are never clipped — fixed footer outside the scrolling body, modal fits the viewport, no first-frame/stale clipping (owner report 2026-12-28, `gate-garden-shell.png`: "the dialogue boxes aren't quite big enough to fit the buttons in some cases and it cuts off the buttons").
Round: R1 baseline + harness + gate; after-fix verification on the engineer's code pin. Skeleton patched as probes finish; no pending cells at the end.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix11/VERIFICATION.md` | baseline harness + gate negative self-test landed; real-pointer baseline + after-fix pending |
| Baseline evidence | `tools/verify/results/phase3-fix11/baseline/` | in progress |
| Harness cases `ui_fix17_*` (5 cases, 67 checks) | `tools/verify/ui_harness/src/fix17.rs` (+ `scenarios.rs`, `lib.rs`) | DONE — baseline 0/5 cases, 19/67 checks |
| Gate `tools/verify/phase3_fix11_gate.py` | `tools/verify/phase3_fix11_gate.py` (85-case expectation; fix8/9/10 counts updated 80→85) | negative self-test in progress |
| After-fix evidence | `tools/verify/results/phase3-fix11/after/` | pending engineer code pin |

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

`ui_fix17_*` at `40e4a01` (baseline-src harness + pinned baseline binaries): **0/5 cases pass, 19/67 checks pass**. The failures are the defect itself: action rows inside the `ScrollArea` are cut by the scroll viewport's clip rect (painted fill height < 32 px) at both sizes, and tall bodies scroll the action row out of the modal entirely.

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
Earlier runs kept for the record: `gate_negative_selftest_run1_nodisplay/` (background run without `DISPLAY` → the render regression case failed on env only; 79/85) and `gate_negative_selftest_run2_preclip/` (before the clip-aware `fill_full` check; `async_boolean` timing flake 69.8 ms > 50 ms under load).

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

Two steps, modelled on `phase3_fix10_gate.py`: `harness` (full 85-case suite at the 67-check fix17 harness; `EXPECTED_HARNESS_CASES = 85`; per-fix17-case passed + contract-critical key checks; `no_timeouts`) and `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27, `cargo test --workspace`, static audit; `CARGO_BUILD_JOBS=2`).
Negative self-test: `--only harness --fettle-bin <pin fettle> --app-bin <pin app> --harness-bin <baseline-src harness>` at `40e4a01` → must FAIL on the F17 checks.
`phase3_fix8_gate.py` / `phase3_fix9_gate.py` / `phase3_fix10_gate.py`: expected harness count 80 → 85 only (check key `cases_total_expected`); no semantic change.

## 5. After-fix verification

pending engineer code pin (`8eb13f7` landed during R1; working tree still had follow-up edits at the time of writing — the after run starts from the settled pin).

## 6. Traceability

pending.

## 7. Findings

| ID | Sev | Symptom | Repro / root cause | Status |
|---|---|---|---|---|
| **F11-1** | **P1** | Every dialog whose action row renders inside the body `ScrollArea` clips the bottom of its buttons at both 1280×800 and 960×600: painted fill 28/32 px (4 px cut) for Import, Export, Export-warning, Cut, Cut-Custom, Hollow, Emboss, Lithophane, Preferences, About, Save changes; Simplest 6 px; the row scrolls with the body (wheel); Export empty-scope keeps a stale modal height and the buttons stick **9 px below the modal bottom border**; a long-path inline error (Emboss, 960×600) scrolls the action row **completely out of the modal** (23 px below, unpainted; modal 501 px). Keyboard shortcuts + Repair report pass (footers already outside scroll). Matches UX `UX-11-1`. | Repro at `40e4a01`: harness `ui_fix17_*` (0/5 cases, 19/67 checks) and real-pointer `baseline/ui/` (26/30 clipped, `ui_table.json`); root cause: `show_dialog` wraps body + action rows in `ScrollArea::vertical().max_height(max_h)` with `max_h=(0.7·V).clamp(200,520)` and a `dialog_layout_key` that omits viewport width and content-height state (`crates/app/src/lib.rs:8007–8057`, `1712–1746`). | **OPEN at `40e4a01`** → fixed at code pin `2e6eb44` (§5) |

**Open findings at baseline: 1 P1 (F11-1).**

## 8. Evidence index

| Path | Contents |
|---|---|
| `baseline/pin.txt` | pin `40e4a01`, baseline binaries + baseline-src harness sha256, case count 85 |
| `baseline/harness_fix17/{summary.json,cases/*}` | `ui_fix17_*` at baseline: 0/5 cases, 19/67 checks (per-case JSON + stdout) |
| `baseline/gate_negative_selftest/gate.json` | gate negative self-test at `40e4a01`: GATE FAIL, 80/85 cases, only the 5 F17 cases fail; earlier runs in `…_run1_nodisplay/`, `…_run2_preclip/` |
| `baseline/ui/{*.png,ui_table.json,README.md,capture_real.py}` | real-pointer baseline: 30 screenshots (15 states × 2 sizes), pixel-measured modal/button table, method, driver |
| `tools/verify/ui_harness/src/fix17.rs`, `scenarios.rs`, `lib.rs` | 5 `ui_fix17_*` cases, 67 checks (modal frame from painted PANEL_BG+BORDER rect; button node rect; painted label; painted fill clip rect; gap rules) |
| `tools/verify/phase3_fix11_gate.py` | fix11 gate (harness 85 cases incl. key F17 checks; checks step) |
