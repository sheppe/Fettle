# Phase 3.8 (phase3-fix7) — R2 independent verification findings

**Owner:** @application-tester (DR-T5) · **Round:** R2 execution · **Date:** 2026-12-24
**Tree verified:** HEAD `79c9e6c5fc9a8f1ada835c9d7bc50e3036c7904f` (docs-only commits after the code commits `d3426c6` + `cc56fdd`; `git diff cc56fdd..HEAD` = `docs/phase3-fix7/TEAM_LOG.md` only)
**Binaries (release, rebuilt at this tree):** `target/release/fettle` sha256 `60abee58e63f473d54e3bb1b43c31bcdd854febeeff28695aaa38a128208a91a` · `target/release/fettle-app` sha256 `6a25fa58122756715ce465e87ecc57c102ae41253d3c39f347385902cda9108b` · `tools/verify/ui_harness/target/release/fettle-ui-harness` sha256 `a92a916c5a49bd610d409bc8f741f5c798d2746b533635f0a8007e9205a9645d` (rebuilt with the canonical-ordering stage; the pre-R2-F1 harness was `1ea7189d…`; the harness binary hash is not rebuild-stable — a rebuild of the same source gave `330deff0…`, and that rebuild reproduced the same 22/23 result, `round2/logs/repro_r2f1_rebuild_confirm.json`)
**Owner file (scratch copy, never committed):** `~/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df` (79,993,634 B, 1,599,871 tris)
**Evidence root:** `tools/verify/results/phase3-fix7/round2/` (`gate.json`, `deep.json`, `deep2.json`, `rediagnose.json`, `deep_max_time_1.json`, `matrix.json`, `owner_ops` outputs in scratch `~/.hermes/cache/scratch/fettle-p38-gate/owner_ops/`, `logs/`, `harness/summary.json` + `harness/cases/*.json`, `manifest.json`) · scratch probes `~/.hermes/cache/scratch/fettle-deep-repair/r2ops/`, `~/.hermes/cache/scratch/fettle-p38-gate-selftest/neg_r2/`

**VERDICT: FAIL — 1 open P1 (F-0 / R2-F1).** DR-T2: 8/8 green (V-T2.1–V-T2.8). DR-T3: CLI/engine green (V-T3.1–V-T3.2); cancel mechanics, copy and reports green in the dialog-first ordering exercised by the harness (21/21 checks) — **but the canonical owner flow fails: the busy card is painted under the open report dialog during deep repair and `Cancel operation` is unreachable (F-0, P1; V-T3.7/V-T3.8 FAIL).** Fix round (R3) required. Regression gates V-R1–V-R8 green; V-R9 harness 67 cases: **63 pass / 4 fail** (3 fixture-absent F-8 + `ui_fix13_cancel_repair` on its 1 failing canonical-ordering check of 23). Eight further P3 observations/findings in §5 (none blocks close-out); two tester-owned tool fixes (F-1, F-2) were required and re-validated (hostile + baseline self-tests), and the harness gained the canonical-ordering stage that reproduces F-0.

> **R3 addendum (2026-12-24): F-0 / R2-F1 is CLOSED.** Fixed at `c0cdb1f`; re-verification in [`../round3/FINDINGS.md`](../round3/FINDINGS.md): gate PASS 7/7, harness 64/67 cases (450/453 checks), `ui_fix13_cancel_repair` **23/23** including `f13_canonical_busy_card_above_dialog_cancel_clickable` (latency 1.71 ms, worker stop 0.02 ms, `Cancelled. Scene unchanged.`, dialog unchanged). Final verdict PASS, 0 open P0/P1. The R2 verdict and all other R2 findings stand as recorded below.

---

## 1. Tree and binaries

| Item | Value |
|---|---|
| `git rev-parse HEAD` | `79c9e6c5fc9a8f1ada835c9d7bc50e3036c7904f` |
| Code under test | `d3426c6` + `cc56fdd` — only `crates/repair/**`, `crates/scene/**`, `crates/app/**`; `crates/cli` untouched (`git diff --name-only 50f53db..cc56fdd`) |
| `git status --short` at start (13:47) | `?? tools/verify/results/phase3-fix7/round2/` (this run's output dir only; `logs/git_status_at_start.txt`) |
| Build | `cargo build --release -p fettle-cli -p fettle-app` → up to date at HEAD (0.30 s); `ui_harness` release built in 13.10 s (`logs/release_build.log`, `logs/harness_build.log`) |
| Binary sha256 | `logs/binaries.sha256` (values above) |
| Owner sha256 | `36a599da…` (matches baseline; unchanged) |
| Gate | `python3 tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round2` → `GATE PASS` (run 2; run 1 kept in `logs/run1_precheckfix/` — see F-1/F-2) |
| Harness | `python3 tools/verify/phase3_fix7_harness_run.py --out tools/verify/results/phase3-fix7/round2/harness` (DISPLAY=:20) → §4 |

---

## 2. DR-T2 acceptance — deep repair makes the owner file strictly watertight

| ID | Verdict | Measured (gate run 2) |
|---|---|---|
| **V-T2.1** | **PASS** | `fettle repair <owner> --deep --json deep.json -o deep_out.stl`: exit **0**, wall **35.97 s**, `deep = {rounds: 3, watertight: true, elapsed_s: 26.298}`, `verdict repaired`, `result.status repaired`, `result.watertight true`, `result.issues_remaining 0`, triangles **1,600,010**, stdout `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; no `NOT watertight`, no blocking `Could not fix:` line; STL written 80,000,584 B (`gate.json: steps.deep_owner`, `deep.json`) |
| **V-T2.2** | **PASS** | `check_mesh.py deep_out.stl`: watertight **true**, boundary **0**, non-manifold edges **0**, non-manifold vertices **0**, degenerate **0**, non-finite **0**, orientation-inconsistent **0**, duplicate faces **0**, inverted shells **0**, loose vertices **0**, signed volume **4378.0515 mm³**, triangles **1,600,010** = report; 4 shells (1,599,948 + 38 + 14 + 10) (`gate.json: steps.deep_owner.check_mesh`) |
| **V-T2.3** | **PASS** | Re-diagnose `fettle repair deep_out.stl --json rediagnose.json`: exit 0, `verdict checked`, `watertight true`, `issues_remaining 0`, `kernel_valid true` (`NoError (volume 4378.051474)`); only advisory issues: `disconnected_pieces` warning/unchanged 4, `thin_walls` warning/unchanged 223; no blocking/partial/unfixed/flagged (`rediagnose.json`) |
| **V-T2.4** | **PASS** | Second identical run: **byte-identical** STL, sha256 `80fcf813e61d8d48dd7029ea1a20b784df254ec9adcc225402a7b5e1e4fa5598` both runs; same canonical report digest; same `check_mesh` fields (`deep2.json`, `gate.json: steps.deep_owner_repeat`) — matches the engineer's reported sha256 exactly |
| **V-T2.5** | **PASS** | `result.watertight` (true) == `check_mesh.watertight` (true); `Mesh is watertight` printed only with the strict check passing; exit 0 iff `repaired` (`gate.json: honesty_reported_eq_independent`, `stdout_no_success_lie` true) |
| **V-T2.6** | **PASS** | Matrix 41 cells: **32 success / 4 honest_fail / 5 n_a**; 0 classification drift vs `phase3-kernel/baseline.json`; honest_fail set identical to reference (`bumpy_noisy_3_888\|emboss`, `bumpy_noisy_3_888\|settle`, `high_genus_100k\|hollow`, `thin_wall_40k\|hollow`); no timeout/error; 9 skipped exactly as expected (`owlbear_repaired\|*`, `merge_owlbear_base`) (`matrix.json`, `gate.json: steps.matrix`) |
| **V-T2.7** | **PASS** (F-3, F-4 recorded) | Ops on `deep_out.stl` (`gate.json: steps.owner_ops`): **simplify 0.5** exit 0, 799,244 tris, core-watertight, `inverted_shells 3` (F-3); **hollow 1 mm** exit 0, 3,200,020 tris, core-watertight, `inverted_shells 1` = cavity (F-4); **cut** z-mid exit 0, 613,558 tris, strict; **settle** exit 0, 1,600,010 tris, strict; **emboss "F"** exit 0 on `placement.face = bottom`, 1,600,204 tris, strict (gate probes named faces: `top` has no planar face on this mesh); **repair** on deep_out exit 0 `checked`, issues_remaining 0, strict output; **deep_repair** exit 0 `checked`, issues_remaining 0, `deep = {rounds: 1, watertight: true, elapsed_s: 4.68}` |
| **V-T2.8** | **PASS** | Harness `ui_fix13_cancel_repair` stage 5: dialog `After: 1,600,010 tris, watertight, volume 4,378.1 mm³`, `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`, `deep_offer false`, undo +1, digest changed `6946d2ac8f91de80 → 35648997fb5c5f4c`, saved scene STL `check_mesh`: 1,600,010 tris, watertight true, all strict counts 0, signed_volume 4378.0515, 4 shells → §3.2 |

---

## 3. DR-T3 acceptance — cancellation

### 3.1 CLI / engine (gate run 2)

| ID | Verdict | Measured |
|---|---|---|
| **V-T3.1** | **PASS** (target missed — F-5) | `--deep --max-time 1`: exit 1, wall **4.948 s** (limit ≤ 5.0 ✓; target ≤ 2.0 ✗), `deep = {rounds: 0, watertight: false, elapsed_s: 1.004}` — budget honoured to **+0.4 %** (baseline 55.236 s); 0-round honest report per RESEARCH §4.4: `verdict could_not_repair`, `geometry_changed false`, `actions_taken []`, triangles 1,599,871 = input, `watertight false` == check_mesh; stdout `Warning: Deep repair stopped at the time budget (1.0 s) before the first round completed; the mesh was left unchanged.` + `Result: Could not repair — 0 found, 0 fixed, 0 remaining (issues). Mesh is NOT watertight.`; no `Already clean`; JSON written. No `deep.stopped` field (F-6) |
| **V-T3.2** | **PASS (shape B)** | SIGINT at t = 2.0 s during `--deep`: alive at signal; killed by SIGINT (`returncode -2`, shell exit **130**) **0.008 s** after the signal; no JSON report, no output STL; stderr ends at `[repair] deep round 1/5`; no success claim. Shape `B_default_sigint` (no CLI handler — `crates/cli` untouched; F-7); acceptable per V-T3.2 (B) |

### 3.2 UI — busy card, cancel, re-entrancy (harness `ui_fix13_cancel_repair`, 23 checks: 21 dialog-first PASS + canonical-ordering stage FAIL)

**Read this section together with F-0 (§5).** The measurements below were taken in the harness's dialog-first ordering (Import dialog shown before any busy card → modal layer older than the card layer → card above the modal) and the 21 checks pass there. In the **canonical owner flow** (busy card first shown by Repair, report dialog created afterwards, fast click on `Try deep repair (slower)`) the card is painted **under** the dialog and the pointer click on `Cancel operation` is intercepted by the modal layer → `f13_canonical_busy_card_above_dialog_cancel_clickable` **FAIL** (see F-0, §5). V-T3.7 and V-T3.8 therefore **FAIL in the canonical flow**.

Measured from `harness/cases/ui_fix13_cancel_repair.json` (real widget tree / AccessKit + pointer clicks; latency = click → busy cleared + status; worker stop = `/proc/self/task` back to the idle baseline, 1 thread; cancelled-first import path = `(a)` wired cancel):

| Check | Result | Measured |
|---|---|---|
| `f13_owner_fixture_present` | PASS | 79,993,634 B |
| `f13_import_async_busy_state_shown` | PASS | Import dialog open, dispatch < 500 ms, busy `Importing…` |
| `f13_import_cancel_click_cancels_scene_unchanged` | PASS | `Cancel operation` clicked → `Cancelled. Scene unchanged.`; **latency 1.46 ms**, **worker stop 337.8 ms**; 1.50 s stale window (272 steps) inert; 0 objects, digest/tris/undo unchanged; re-import to completion works (6.12 s wall → 1,599,871 tris) |
| `f13_owner_imported_1599871_tris` | PASS | 1,599,871 tris, 1 object |
| `f13_repair_busy_card_cancel_operation_32px_button` | PASS | busy `Repairing… 0.0 s … 0.3 s` pinned label rendered (101 steps, max step 1.28 ms); `Cancel operation` **Button 112 × 32 px**, enabled, rect `[684.5, 146.0, 796.5, 178.0]` (viewport upper centre); worker thread busy max 2 |
| `f13_repair_busy_no_cancel_unavailable` | PASS | `cancel_unavailable_seen = false` |
| `f13_repair_cancel_outcome_pinned_status_scene_unchanged` | PASS | status exact `Cancelled. Scene unchanged.`; dialog None; digest/tris/undo unchanged; cancel button gone |
| `f13_repair_cancel_latency_and_worker_stop_within_1s` | PASS | **latency 1.67 ms** (target ≤ 250 ms), **worker stop 268.3 ms** |
| `f13_repair_cancel_stale_result_never_applies` | PASS | 6.12 s stale window, 42 steps inert |
| `f13_repair_cancel_repeat_start_healthy` | PASS | 2nd `Modify ▸ Repair` → busy + `Cancel operation` (`Repairing… 0.0–0.2 s`) → cancel again OK |
| `f13_repair_completes_to_report_dialog_with_deep_offer` | PASS | repair run 18.09 s → `RepairReport` dialog `After: 1,600,004 tris, not watertight, volume 4,378.1 mm³`, `Result: Could not repair — 7 found, 6 fixed, 1 remaining. Mesh is NOT watertight.`, `Try deep repair (slower)` offered (14 items) |
| `f13_deep_busy_card_visible_with_cancel_operation` | PASS | `Deep repairing… 1/5 rounds · 0.0 s … 0.4 s`, **no `%`**, card label in tree while dialog open (117 steps, max step 1.80 ms); `Cancel operation` 112 × 32 px Button enabled at same rect; painted bar fill **0.0 = (round−1)/5**, max abs error **0.0**; retry `Try deep repair (slower)` **disabled** during run; status bar has no busy text |
| `f13_deep_busy_no_cancel_unavailable` | PASS | `cancel_unavailable_seen = false` |
| `f13_deep_cancel_outcome_pinned_status_scene_unchanged` | PASS | `Cancelled. Scene unchanged.`; dialog still `RepairReport`; digest/tris/undo unchanged |
| `f13_deep_cancel_latency_and_worker_stop_within_1s` | PASS | **latency 2.58 ms**, **worker stop 99.2 ms** |
| `f13_deep_cancel_report_dialog_unaffected_retry_offered` | PASS | dialog `RepairReport` unaffected, `deep_offer true`, retry present **and enabled** |
| `f13_deep_cancel_stale_result_never_applies` | PASS | 6.04 s stale window, 138 steps inert |
| `f13_modal_close_keeps_card_and_cancel_cancels` | PASS | 2nd deep run: retry disabled → `Close` closes only the dialog (`dialog None`), worker still busy, `Deep repairing…` card visible, `Cancel operation` present → cancel: **latency 1.71 ms**, **worker stop 234.1 ms**, 1.55 s stale window inert, status exact, digest/tris/undo unchanged |
| `f13_repair_again_offers_deep_after_cancels` | PASS | `Modify ▸ Repair` again (17.87 s) → `RepairReport` with `Result: Could not repair — 7 found, 6 fixed, 1 remaining.` + deep offer |
| `f13_owner_deep_repair_app_report_honest_complete` | PASS | final deep run 39.46 s → `After: 1,600,010 tris, watertight, volume 4,378.1 mm³`; `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`; `deep_offer false`; retry label gone |
| `f13_owner_deep_repair_app_result_strict_watertight` | PASS | scene mesh strict; saved scene STL `check_mesh` strict (1,600,010 tris, watertight true, boundary/nm/nmv/degenerate/orientation/duplicate/inverted/loose all 0, volume 4378.0515, 4 components); triangles match; undo depth +1; digest changed |
| `f13_canonical_repair_card_first_opens_report_dialog` | PASS | fresh harness opened from a generated `.fettle` project (no dialog at startup): 1,599,871 tris; `Modify ▸ Repair` shows the busy card first (`Repairing… 0.0–0.2 s`, 112×32 Cancel Button, rect `[684.5, 92.0, 796.5, 124.0]`) → completes 18.18 s → report dialog with `deep_offer true` |
| `f13_canonical_busy_card_above_dialog_cancel_clickable` | **FAIL (F-0)** | `Try deep repair (slower)` clicked with press+release in one frame → card label in AccessKit (`card_label_seen true`, 112×32 Button, `Deep repairing… 1/5 rounds · 0.0–0.4 s`), retry disabled — but the pointer click at the button centre does **not** cancel: `busy_after true`, `cancel_button_gone false`, status unchanged, deep run continues and completes 23.9 s later (`Repaired "owlbear_cub" — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`) |

Requirement mapping: V-T3.10 → import rows; V-T3.3 → repair busy rows; V-T3.4/5 → repair cancel rows; V-T3.6 → repeat; bridge → completes-to-report; V-T3.7 → deep busy rows + canonical row (**FAIL in canonical flow**); V-T3.8 → deep cancel rows + canonical row (**FAIL in canonical flow**); V-T3.9 → close-then-cancel + repair-again (passes: closing the dialog un-hides the card; cancel after Close works); V-T2.8 → final deep rows.

### 3.3 V-T3.11 — pinned copy unchanged (observed)

`Repairing… 0.0 s` … ✓ · `Deep repairing… 1/5 rounds · 0.0 s` ✓ · `Cancel operation` ✓ · `Cancelled. Scene unchanged.` ✓ (exact in every cancel outcome); deep-repair failure copy unchanged (`Partially repaired` / remaining counts / `Try deep repair (slower)` still offered — `deep_repair_offer` 3/3 PASS). Existing cases keep `Cancel unavailable` where still uncancellable: `async_modify_ops` 2/2, `async_emboss` 2/2, `async_lithophane` 2/2, `async_settle` 2/2; `async_simplify` 8/8, `simplify_cancel` 5/5, `ui_fix_busy_card` 3/3, `async_boolean` 14/14, `ui_fix_t10_simplify` 8/8, `ui_fix_r5_2_shortcuts` 4/4, `ui_fix_p2_polish` 4/4 — all PASS (`harness/summary.json`).

---

## 4. Regression gates (gate run 2 `checks` step + harness)

| ID | Gate | Result | Evidence |
|---|---|---|---|
| **V-R1** | `cargo fmt --all --check` | PASS (exit 0) | `logs/fmt.log` |
| **V-R2** | `cargo clippy --workspace --all-targets -- -D warnings` | PASS (exit 0) | `logs/clippy.log` |
| **V-R3** | `cargo xtask layers` | PASS (exit 0) | `logs/layers.log` |
| **V-R4** | `python3 scripts/check-license-headers.py` | PASS (exit 0) | `logs/license.log` |
| **V-R5** | SPDX `check_spdx.py` | PASS — 93 files checked, 0 missing | `logs/check_spdx.json` |
| **V-R6** | Docs `check_docs.py` | PASS — **27/27** | `logs/check_docs.json` |
| **V-R7** | `cargo test --workspace` | PASS — **257 passed, 0 failed, 0 ignored** (170.5 s) incl. new `deep_repair.rs` (7 tests), `repair_cancel.rs` (6), `phase38_cancel_tests` | `logs/test.log` |
| **V-R8** | `phase3_static_audit.py` | PASS after tester tool fix (F-2) — 12 mutation hits (6 `#[cfg(test)]` fixtures, 6 viewport perf) and 3 ops hits all allowed, 0 violations | `logs/static_audit.json`, `logs/run1_precheckfix/static_audit.log` |
| **V-R9** | Harness suite (67 cases) | **63 pass / 4 fail** — 449/453 checks: 3 fixture-absent (F-8) + `ui_fix13_cancel_repair` 22/23 (only `f13_canonical_busy_card_above_dialog_cancel_clickable` fails — F-0); all 63 other runnable cases green incl. `render_correctness_regression` 6/6, `render_baseline` 5/5, `stress` 11/11, `async_boolean` 14/14 | `harness/summary.json`, `harness/cases/*.json` |

Harness wall: 377.9 s total (started 15:14:39; `ui_fix13_cancel_repair` 233.78 s including the canonical stage).

---

## 5. Findings & observations

**F-0 / R2-F1 is P1 and OPEN (blocks close-out → R3 fix round).** F-1, F-2 are tester-owned tool defects found and fixed during R2; F-3–F-8 are P3 product/observations outside the DR-T2/T3 change or notes on shipped behaviour.

### F-0 / R2-F1 — P1: busy card is painted UNDER the report dialog in the canonical owner flow (egui layer order, click-timing dependent)
- **Symptom (canonical owner flow: `Repair` → report dialog → `Try deep repair (slower)`):** during deep repair the card is not shown above the dialog — it is painted beneath the modal layer and the modal backdrop intercepts pointer clicks on `Cancel operation`; the card cannot be used and Cancel is unreachable for the whole run (only the disabled retry button hints that work is running). Clicking `Close` reveals the live card (`Deep repairing… 1/5 rounds · 9.0 s`) and Cancel from there works. Matches the UX R2 review's R2-F1 (`docs/phase3-fix7/UX_R2_REVIEW.md`, `shots/r2-67-deep-dialog-running-no-card.png`, `r2-72-close-dialog-card-stays.png`).
- **Root cause (egui 0.37.0):** `show_busy_card_layer` (`crates/app/src/lib.rs:6465–6484`) shows the card as `egui::Area::new(Id::unique("fettle_busy_progress_card")).order(Order::Foreground)`; the dialog is `egui::Modal::new(Id::unique("fettle_modal"))` (`lib.rs:7717`) — also `Order::Foreground` (`egui-0.37.0/src/containers/modal.rs:45`). Same-`Order` layers are ordered by the `Areas.order_map` index (`memory/mod.rs:1253–1261`, built from `Areas.order` at `memory/mod.rs:1434–1440`; new layers are appended by `Areas::set_state` `1276–1281`). `is_above_modal_layer` = `compare_order(layer, top_modal_layer) >= Equal` (`962–971`); a layer below the modal is not interactable (`allows_interaction` `977–981`). An area calls `move_to_top` when clicked/pressed **or when it was not visible the previous frame** (`containers/area.rs:606–612`, sets `wants_to_be_on_top`); `end_pass` sorts by `(order, wants_to_be_on_top.contains)` **stably** (`memory/mod.rs:1411`). When the press+release of `Try deep repair (slower)` lands in **one frame** (a normal fast click at low idle FPS / xdotool), that frame has **both** the clicked modal (`pointer_pressed_on_area` → modal) and the just-re-shown card (`!visible_last_frame` → card) in `wants_to_be_on_top` → the stable sort keeps their existing `order`-vec order: the card was first shown by the earlier Repair, so it stays before the modal → **modal above the card**. When press and release land in separate frames only the card moves to top on the release frame → card above (the timing kittest's `Node::click()` produces).
- **Why the harness missed it until now (both fixed):** (1) `ui_fix13_cancel_repair` opened the Import units dialog at Stage 0, so the modal layer was first shown *before* the first busy card and stayed older for the whole case (dialog-first ordering); (2) kittest `Node::click()` queues PointerMoved/press/release as three events and `Harness::step()` runs one frame per event (press/release in separate frames).
- **Independent reproduction (deterministic, committed):** new harness stage `f13_canonical_ordering` (in `ui_fix13_cancel_repair`, `tools/verify/ui_harness/src/fix13.rs`): builds a `.fettle` project from the owner STL (no Import dialog), opens it in a fresh harness (no modal at startup), `Modify ▸ Repair` to completion (card shown first, dialog after), `Try deep repair (slower)` clicked with press+release **in one frame** (`f13_click_in_dialog_one_frame`), then pointer-clicks `Cancel operation` at its rect. At `cc56fdd`: `f13_canonical_repair_card_first_opens_report_dialog` PASS; **`f13_canonical_busy_card_above_dialog_cancel_clickable` FAIL** — `card_label_seen true`, cancel Button 112×32, retry disabled, but `cancelled_within_1s false`, `busy_after true`, `cancel_button_gone false`; deep completes 23.9 s later (`status_after "Repaired \"owlbear_cub\" — 7 found, 7 fixed, 0 remaining. Mesh is watertight…"`). Same stage with a 3-frame click (separate frames) cancels in 3.3 ms (`f13_click_cancel_and_measure`) — the timing dependency is reproduced both ways (evidence: `round2/harness/cases/ui_fix13_cancel_repair.json`, `round2/logs/repro_r2f1_multiframe_click.json`; scratch `~/.hermes/cache/scratch/fettle-deep-repair/r2f1_repro*.json`).
- **Affected acceptance (§7 severity: P1 "no working Cancel on Repair/DeepRepair in the app's real flow"):** V-T3.7 and V-T3.8 **FAIL** in the canonical owner flow; V-T3.9 passes (Close reveals the card; cancel after Close works); V-T2.8 unaffected (deep repair itself completes honestly). The dialog-first 21 checks and their numbers in §3.2 remain valid for that ordering.
- **Required fix (engineer, R3):** make the card above the modal layer **every frame while busy**, in every ordering — e.g. in `show_busy_card_layer`, after showing the card, call `ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("fettle_busy_progress_card")))` each frame while busy (or equivalent so `compare_order(card, top_modal_layer) == Greater`), keep `interactable(true)`. Re-verify: harness `ui_fix13_cancel_repair` must reach **23/23** (the canonical stage fails now), plus UX re-review of checks 67/68/71/72 on `:20`.

### F-1 — R1 gate checks were stricter than the written acceptance (P3, tester tooling; fixed in R2)
- Run 1 of the gate failed `deep_max_time_1` on `['wall_le_target_2s', 'report_rounds_ge_1']` with wall **4.188 s**, `deep = {rounds: 0, elapsed_s: 1.005}` — i.e. every *written* V-T3.1 criterion was met: the 2.0 s wall value is a **target** (PASS threshold is ≤ 5.0 s), and `rounds ≥ 1` appears nowhere in VERIFICATION §4.1; RESEARCH §4.4 explicitly defines the honest 0-round report when the budget fires before round 1 completes.
- Fix: `wall_le_target_2s` moved to `steps.deep_max_time_1.targets` (recorded, non-gating); `report_rounds_ge_1` replaced by `zero_round_report_honest` (0-round report must be unchanged-input honest: verdict `could_not_repair`/`clean`, `geometry_changed false`, `actions_taken []`, same triangles and `watertight` flag as input).
- Validation: run 2 PASS (`targets.wall_s=4.948 > 2.0`, `rounds=0`); negative self-test with the modified gate on the baseline binary `fettle-baseline-50f53db` → `FAIL deep_max_time_1` on `['wall_le_5s', 'deep_elapsed_le_5s', 'budget_stop_named']` (wall 55.70 s, deep 50.16 s, 1 round) — still catches the defect (`round2/logs/selftest_gate_neg_baseline.json`; scratch `~/.hermes/cache/scratch/fettle-p38-gate-selftest/neg_r2/gate.json`).
- Run-1 evidence kept: `logs/run1_precheckfix/gate.json`, `logs/run1_precheckfix/gate_run.log`.

### F-2 — Static audit false positives on `#[cfg(test)]` fixtures and a doc comment (P3, tester tooling; pre-existing; fixed in R2)
- `tools/verify/phase3_static_audit.py` failed on `crates/app/src/lib.rs`: at baseline `50f53db` already **3 mutation violations + 1 ops violation** (`phase36_audit_tests` test fixtures at lib.rs:9246/9260/9264; `///` doc comment mentioning `fettle_ops::relief::lithophane` at lib.rs:876); at `cc56fdd` **6 + 1** (3 more fixture lines in the new `#[cfg(test)] mod phase38_cancel_tests`, lib.rs:9498/9502/9512). The audit had no `#[cfg(test)]` exemption; its rule targets GUI code bypassing the command engine.
- Fix: the audit now tracks `#[cfg(test)] mod … { … }` spans by brace depth and exempts them and `//` comment lines for the `fettle_ops::` rule (all hits still listed as ALLOWED with reason).
- Validation: patched audit PASS on the current tree and on the `50f53db` sources (`round2/logs/audit_selftest_current.json`, `audit_selftest_baseline_50f53db.json`); hostile self-test (temp copy with a non-test `app.engine.scene.objects.clear()` and a non-test `fettle_ops::` call injected, plus a mutation after the test modules) → **FAIL with both injected violations** (`round2/logs/audit_selftest_hostile.json`). No non-test GUI mutation bypass exists (manual review + audit).
- Not a phase 3.8 regression: violations predate `d3426c6`/`cc56fdd` except the 3 new test-fixture lines (same class).

### F-3 — `simplify 0.5` on the deep-repaired owner leaves 3 micro-shells inside-out (P3, pre-existing, out of DR-T2/T3 scope)
- `deep_out.stl` shells: main 1,599,948 tris (+4378.0511 mm³) + 38 (+0.000197) + 14 (+0.00017) + 10 (+7e-6) — all outward, `inverted_shells 0`.
- After `simplify 0.5`: main 798,230 tris (+4375.983) + **842 (−0.013873)**, **122 (−0.001508)**, **50 (−0.001266)** tris → `inverted_shells 3` → not strict per VERIFICATION §1.2 (`watertight true`, all zero-counts 0, volume 4375.97, 799,244 tris).
- **Not a regression**: feeding the same `deep_out.stl` to the pinned baseline binary `fettle-baseline-50f53db` (code `50f53db`) gives a **byte-identical** simplify output (sha256 `aabcc11a6271ce300e4ce7b1cab9aaf7b68ef54a1392b421dfd52b4fbe91d190`) and the same `check_mesh` fields (`round2/logs/probe_baseline_simplify_check_mesh.json`, `probe_simplify_check_mesh.json`; scratch `~/.hermes/cache/scratch/fettle-deep-repair/r2ops/baseline_simplify/`).
- Workaround verified: `fettle repair <simplify_out>` → exit 0, `verdict repaired`, `Found 1014 flipped faces (warning) … Fixed: reoriented 1014 faces`, post `inverted_shells 0`, watertight, 0 remaining (`round2/logs/probe_simplify_rediagnose.json`).
- Suggested follow-up ticket (not this phase): simplify/pinch on tiny closed shells turns them inside-out (the 38-tri shell grew to 842 tris); the engine's own repair fixes them.

### F-4 — `hollow` output's one inverted shell is its cavity (expected geometry; §1.2 clarified)
- `hollow 1 mm` on `deep_out.stl`: 3,200,020 tris; components outer main 1,599,948 (+4378.0511) + cavity main 1,599,948 (−1946.012) + 38/14/10 pairs; total signed volume 2442.662 mm³; `watertight true`; `core_strict true`; `inverted_shells 1` = the inner cavity shell, negative by construction. Byte-identical to the baseline binary's hollow of the same input (sha256 `9eae5c33232cf18a52f400a9b0d388e383f07c4aaf09c175f64351d9a6baf83d`; `round2/logs/probe_hollow_check_mesh.json`, `probe_baseline_hollow_check_mesh.json`).
- Amendment recorded in VERIFICATION §3 (V-T2.7): a hollow solid's cavity shells (≤ input shell count) are allowed; other inverted shells are recorded (`gate.json: steps.owner_ops.strict_exceptions`).
- Minor observation: hollowing the 3 micro-shells produces inner "bubbles" of 1.54 / 4.26 / 4.81 mm³ from 0.0002 mm³ specks (offset inflation on micro-shells) — pre-existing `hollow` behaviour on degenerate specks, not a phase 3.8 issue.

### F-5 — `--max-time 1` wall time is I/O-dominated; 2.0 s target unreachable, 5.0 s limit marginal under host load (P3)
- `deep.elapsed_s` (the budget-controlled quantity): **1.004 s** (gate run 2, budget 1.0 s → **+0.4 %**), 1.005 s (run 1), 1.009 s (probes) — budget polled inside the round (RESEARCH §4.3), baseline was 55.236 s (+5400 %).
- CLI wall: **4.188 s** (run 1, load ~2.3), **4.948 s** (run 2, load ~4), 5.087 / 5.381 s (standalone probes while WoW/Steam/waterfox + a fettle-app window ran). Fixed overhead measured with `--max-time 1e-9` (immediate 0-round stop): **4.03–4.29 s** = read 80 MB STL + weld + two polled `diagnose_welded` passes + write of the unchanged 80 MB output + startup. Budget + fixed I/O = 5.0–5.4 s on a loaded host → the ≤ 5.0 s limit is marginal; the ≤ 2.0 s target cannot be met without changing CLI I/O (e.g. skipping the output write or one diagnosis on a 0-round stop).
- Recommendation: treat `deep.elapsed_s` + 0-round honesty as the promptness measure; optional product follow-up to avoid rewriting the unchanged output on a budget stop.

### F-6 — `deep.stopped` not added to the JSON summary (P3, note)
- RESEARCH §4.2 proposed `DeepRepairSummary.stopped: Option<String>` (`time_budget`/`round_budget`/`no_progress`/`watertight`); the shipped JSON `deep` is still `{rounds, watertight, elapsed_s}` (`deep_stopped` null in `gate.json`). The budget stop is named only in `report.warnings` and stdout: `Warning: Deep repair stopped at the time budget (1.0 s) before the first round completed; the mesh was left unchanged.`
- V-T3.1 accepts "deep.stopped == time_budget **or** the output says so" → PASS; JSON consumers cannot distinguish a budget stop from a no-progress stop structurally. Additive follow-up if the UI ever needs it.

### F-7 — CLI SIGINT stays at default disposition (shape B) (P3, note)
- No signal handler was added (`crates/cli` untouched): SIGINT kills the process (`returncode -2`, shell exit 130) in 0.008 s with no JSON, no output STL, no success claim — acceptable shape B of V-T3.2. The cooperative cancel token is exercised only through the engine/app paths (harness), not at the CLI. RESEARCH §4.5 allowed either; a `ctrlc` handler printing `cancelled — no output written` remains optional.

### F-8 — 3 harness cases cannot run: their scratch fixtures were pruned before this phase (P3, test infrastructure, pre-existing)
- `owlbear_drag_smoke` (needs `~/.hermes/cache/scratch/fettle-ui2/Owlbear_01_32mm_round2.stl`), `owlbear_simplify_async` (`~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl`, 1,680,604 tris), `simplify_guard_checks` (`~/.hermes/cache/scratch/fettle-p36/Owlbear_01_32mm.stl`) fail at their fixture-present check (`0/1` checks, `f3_owlbear_fixture_present` / `f6_owl_fixture_present` / `f6_guard_raw_owl_present`). Scratch was pruned (no `fettle-p36`/`fettle-ui2` dirs); the paths are hardcoded in `tools/verify/ui_harness/src/fix3.rs:644` and `fix6.rs:389,802`. They passed in `phase3-fix6/round3` while the fixtures existed (`tools/verify/results/phase3-fix6/round3/cases/owlbear_simplify_async.json` passed True).
- Not a code failure (the failing check is a file-existence check executed before any app code; independent of the binary under test). With the canonical stage added the harness count is 63/67 cases and 449/453 checks (this file's three + F-0). These three fixtures cannot be regenerated (the source owlbear file is retired, see VERIFICATION §3 "Known limit").
- Suggested follow-up: point these cases at the owner scratch copy (`owlbear_cub.stl`) or gate them on fixture availability (report "skipped: fixture absent" instead of "failed").

### Code-review pass — no special-casing in the engineer's diff; one UI layer-order defect (F-0)
- `git diff 50f53db..cc56fdd -- crates/` has **no** `owlbear`, `1599871`, `sha256`, filename/`file_name`, `env::var`, `include_bytes`/`include_str` matches in added lines; no RNG (`rand`), no `unsafe`, no path-based branches. `crates/cli` untouched.
- API additions only: `deep_repair_with_control`, `repair_with_control`, `RepairStop`/`RepairControl` (crate-internal), `split_pinch_vertices`, `RepairUiOutcome`, `Engine::repair_for_ui_with_cancel`, `Engine::execute_import_with_progress_cancel`; `deep_repair_with_options`/`repair_with_options` wrappers unchanged in behaviour (all 257 workspace tests pass, including the pre-existing repair/deep tests).
- Determinism: HashMaps/HashSets in the new code are used for membership/counts only; two independent runs produce byte-identical STL (`80fcf813…`), repeated in the app (in-app deep repair volume 4378.0515 = CLI).
- UI layer order (`show_busy_card_layer` `lib.rs:6465–6484`): the card is a `Order::Foreground` `Area` relying on egui's automatic "moved to top when first re-shown" behaviour; that is not sufficient when the modal is clicked in the same frame the card reappears → **F-0 (P1), fix in R3** (explicit `ctx.move_to_top(card_layer)` every frame while busy).

### Documented amendments to VERIFICATION.md (made in R2, after execution)
1. V-T3.1: 0-round stop is the honest RESEARCH §4.4 report (`rounds >= 1` not a criterion); 2.0 s is a recorded target, 5.0 s the PASS limit; wall is I/O-dominated (see F-5).
2. V-T2.7: "strict watertight" for exported op outputs = §1.2 zero-count core + `inverted_shells` accounting (hollow cavity allowed; other inverted shells recorded); emboss placement probes the named faces in fixed order (owner has no planar `top`).
3. V-R8 note: static audit `#[cfg(test)]`/comment exemption (F-2).

---

## 6. Evidence index

| Path | Contents |
|---|---|
| `tools/verify/results/phase3-fix7/round2/gate.json` | full gate run 2: head, fettle sha256, owner sha256, git status at start, 7 steps with all checks/measured values (`passed: true`) |
| `…/round2/manifest.json` | machine-readable summary: HEAD, binaries sha256, owner sha, gate/harness summary, key numbers |
| `…/round2/deep.json`, `deep2.json`, `rediagnose.json`, `deep_max_time_1.json`, `matrix.json` | per-step reports |
| `…/round2/logs/` | `gate_run.log` (run 2), `release_build.log`, `harness_build.log`, `binaries.sha256`, `head.txt`, `git_status_at_start.txt`, `fmt/clippy/layers/license/spdx/docs/test/static_audit` logs, `check_docs.json`, `check_spdx.json`, `static_audit.json`, `matrix_corpus.log`, `harness_run.log`; `run1_precheckfix/` = first gate run (F-1/F-2 evidence) |
| `…/round2/harness/summary.json`, `harness/cases/*.json`, `*.stdout` | all 67 harness cases (63 pass; 3 fixture-absent F-8; `ui_fix13_cancel_repair` 22/23 with the canonical-ordering check failing — F-0); `ui_fix13_cancel_repair.json` = 23 checks + `data` (latencies, worker stop, bar samples, final check_mesh, `canonical_ordering`) |
| `…/round2/logs/repro_r2f1_single_frame_click.json`, `repro_r2f1_multiframe_click.json` | F-0 timing pair: canonical stage with press+release in one frame (fails, 22/23) vs three-frame click (passes, 23/23) |
| `~/.hermes/cache/scratch/fettle-p38-gate/` | `deep_out.stl`, `deep_out2.stl` (byte-identical, 80,000,584 B), `deep_max_time_1_out.stl`, `owner_ops/{simplify,hollow,settle,cut,emboss,repair,deep_repair}/` (outputs, reports, scripts) |
| `~/.hermes/cache/scratch/fettle-deep-repair/r2ops/` | F-3/F-4/F-5 probes (scratch): baseline-binary simplify/hollow on `deep_out.stl` (byte-identical), `emboss_probe/*`, `mt_probe*`, timing runs — committed copies of the check_mesh/rediagnose JSONs are in `round2/logs/probe_*.json` |
| `~/.hermes/cache/scratch/fettle-p38-gate-selftest/neg_r2/gate.json` | negative self-test of the modified gate on the baseline binary (F-1; committed copy `round2/logs/selftest_gate_neg_baseline.json`) |
| `~/.hermes/cache/scratch/fettle-deep-repair/r2_audit_selftest_{current,baseline,hostile}.json` | static-audit self-tests (F-2; committed copies `round2/logs/audit_selftest_*.json`) |
| `~/.hermes/cache/scratch/fettle-p38-harness/ui_fix13_cancel_repair/` | in-app final scene STL `owner_deep_in_app.stl` + settings |
| `tools/verify/results/phase3-fix7/baseline/` | R1 baseline evidence (unchanged) |

Not performed: real-window walk-through on `DISPLAY=:20` (optional corroboration; the widget-level harness covers the same interactions; no screenshots were added to `round2/shots/`).
