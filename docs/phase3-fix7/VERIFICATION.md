# Phase 3.8 (phase3-fix7) — Independent verification plan (DR-T5)

**Owner:** @application-tester · **Ticket:** DR-T5 · **Round:** R1 plan + baseline (this file), R2 execution pending engineer DR-T2/DR-T3 delivery
**Code baseline:** `50f53db` (docs HEAD at capture `fa3ce67`; code identical) · **Baseline release binary:** `target/release/fettle` sha256 `c09193678b22c334e0bebcf71f8e5f962ca48c34315d2ff4a5ac9850a6f372c2` (built 2026-12-24 11:35 from `50f53db`; copy pinned at `~/.hermes/cache/scratch/fettle-deep-repair/fettle-baseline-50f53db`)
**Owner file:** `~/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` — 79,993,634 B, sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df`, 1,599,871 tris (never committed; never write `~/.hermes/attachments`)
**Owner goal:** deep repair succeeds on the owner file ("repair anything"); Cancel is available and clear.
**Related:** [`PLAN.md`](PLAN.md) · [`UX_DELTA.md`](UX_DELTA.md) · [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · `docs/phase3-kernel/PHASE3_7_REPORT.md`

---

## 0. What R2 must produce (summary)

| Artefact | Path | Producer |
|---|---|---|
| DR-T2/T3 CLI gate (owner deep repair, determinism, `--max-time 1`, SIGINT, matrix, owner ops, repo checks) | `tools/verify/results/phase3-fix7/round2/gate.json` (+ `deep.json`, `matrix.json`, `logs/`) | `tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round2` |
| Harness case `ui_fix13_cancel_repair` + all 66 existing cases | `tools/verify/results/phase3-fix7/round2/harness/{summary.json,cases/*.json}` | `tools/verify/phase3_fix7_harness_run.py --out tools/verify/results/phase3-fix7/round2/harness` |
| R2 findings + verdict | `tools/verify/results/phase3-fix7/round2/FINDINGS.md` | @application-tester |
| Real-window spot check on the agent screen (optional corroboration) | `tools/verify/results/phase3-fix7/round2/shots/*.png` | `desk.sh` + release `fettle-app` on `DISPLAY=:20` |

Verdict rule: **PASS only if every case in §3–§5 is green** on the final tree (code commit recorded in `gate.json.head`, `git status` clean, release binaries rebuilt at that commit). Any red is reported as a finding with severity; P0/P1 blocks close-out.

---

## 1. Evidence rules (what "independent" means here)

1. **My own tools decide, not the app's report.** The release CLI's JSON is checked for *honesty* (its claims must match reality); watertightness/cleanliness is decided by `python3 tools/verify/check_mesh.py <file> --json` (independent Python verifier, weld tolerance as reported) plus a re-diagnose through the app's own engine (`fettle repair <out> --json`). The UI path is decided by saved-scene STL → `check_mesh.py` + `fettle_geom::strict_watertight` in the harness.
2. **Strict watertight (all must hold simultaneously):** `watertight == true`, `boundary_edges == 0`, `non_manifold_edges == 0`, `non_manifold_vertices == 0`, `degenerate_triangles == 0`, `non_finite_triangles == 0`, `orientation_inconsistent_edges == 0`, `duplicate_faces == 0`, `inverted_shells == 0`, `loose_vertices == 0`, `signed_volume > 0`, `triangles > 0`. (`check_mesh.py`'s `watertight` does not test `duplicate_faces`; that is checked separately — the owner's baseline failure includes 15 duplicate faces.)
3. **Honesty invariant (both directions):** the report's `result.watertight` must equal `check_mesh.py`'s `watertight` for the written output; if the mesh is not strict watertight the CLI must exit non-zero and must not print `Mesh is watertight` / `Already clean` / a `repaired` verdict.
4. **Determinism:** no RNG, stable ordering — two identical invocations must produce the same bytes (preferred) or the same report digest and identical `check_mesh` fields (fallback).
5. **Owner file:** always read the scratch copy; never commit an STL; large outputs stay in scratch (`~/.hermes/cache/scratch/fettle-p38-gate/`, `~/.hermes/cache/scratch/fettle-p38-harness/`); only small JSON/logs land under `tools/verify/results/phase3-fix7/`.
6. **Host-load caveat:** wall times on this machine move with concurrent agent load (baseline deep repair: 79.99 s coordinator run vs 163.58 s measured here while three R1 agents were compiling). Pass thresholds for budgets are the declared limits (`elapsed_s ≤ 600`), never wall-clock parity; latency thresholds (cancel ≤ 1 s) are measured inside one process and are load-robust.

---

## 2. Baseline at `50f53db` — what fails today (measured)

Evidence: `tools/verify/results/phase3-fix7/baseline/` (`deep.json`, `deep_stdout.txt`, `deep_stderr.txt`, `deep.time`, `deep_max_time_1.*`, `repair.json`, `repair_stdout.txt`, `repair_stderr.txt`, `repair.time`, `sigint.json`, `ui_fix13_cancel_repair.json`, `manifest.json`).

### 2.1 CLI (release binary `c0919367…`)

| Case | Measured | Verdict |
|---|---|---|
| `fettle repair <owner>` (normal) | exit 1, 44.53 s → `partially_repaired`; 5 boundary edges, 25 non-manifold edges, 17 duplicate faces; kernel rejected | honest partial (expected) |
| `fettle repair <owner> --deep --json deep.json -o …` | exit 1, **163.58 s** wall, `deep = {rounds: 4, watertight: false, elapsed_s: 147.402}`, `verdict = partially_repaired`, `result.issues_remaining = 3` (flipped normals, duplicate shells, non-manifold edges); stdout: `Could not fix: 13 non-manifold edges (blocking) — 3 remain after deep repair`, `Could not fix: 4 duplicate faces — 15 remain`, `… 5 inside-out shell(s)`, `Result: Partially repaired … Mesh is NOT watertight`; output STL check_mesh: triangles 1,600,040, boundary 0, **non_manifold_edges 3**, non_manifold_vertices 0, orientation ok, degenerate 0, **duplicate_faces 15**, **inverted_shells 5**, connected_components 19, `watertight = false`, `signed_volume = null` | **FAIL** V-T2.1–V-T2.5 (same failure signature as the coordinator's 79.99 s reproduction; slower only because of host load) |
| `--deep --max-time 1` | exit 1, **60.90 s** wall, `deep = {rounds: 1, elapsed_s: 55.236}` — budget checked only between rounds (`crates/repair/src/deep.rs:303`); 55× overshoot; honest partial report | **FAIL** V-T3.1 (promptness) |
| SIGINT at t = 2.0 s during `--deep` | killed by default signal disposition (wait status `-SIGINT`, shell exit 130), 0.31 s, **no JSON, no output file, no message** → **shape B** of V-T3.2 (acceptable; no handler, no engine-cancel path exercised from the CLI) | PASS as shape B (V-T3.2) |

### 2.2 UI / app code paths (code review + harness baseline)

| # | Finding (verified in code at `50f53db`; harness evidence in §2.3) | Severity |
|---|---|---|
| **R-1** | `BusyKind::Repair` and `BusyKind::DeepRepair` are in neither `cancellable()` nor `shows_cancel_unavailable()` (`crates/app/src/lib.rs:604–619`) → the busy card renders **no control at all** during Repair/DeepRepair (not even an honest unavailable label). Same for Import. | P1 (owner-reported) |
| **R-2** | The busy card is **not rendered while any dialog is open**: `crates/app/src/lib.rs:6102–6106` `let busy_offset = if self.busy.is_some() && self.dialog.is_none() { self.busy_progress_card(ui, rect); 92.0 } else { 0.0 };`. Deep repair is only reachable from the repair-report dialog (`Try deep repair (slower)` keeps `self.dialog = Some(RepairReport)` while the worker runs; `poll_async` replaces the dialog when the result arrives) → in the owner's only deep-repair path **no busy text, no progress bar and no cancel button are shown at all**. The existing `deep_repair_offer` case passes because it reads `async_progress()` (the state accessor) rather than a rendered label. | P1 for DR-T3/DR-T4 |
| **R-3** | The report dialog is an `egui::Modal` (`crates/app/src/lib.rs:7576` + `egui::Modal::show`, egui 0.37): its full-screen backdrop is in `Order::Foreground` with `Sense::CLICK | DRAG` and `Memory::set_modal_layer` blocks interaction with every layer below the modal (`egui-0.37.0/src/memory/mod.rs:962–980 is_above_modal_layer`). So merely un-hiding the viewport card under an open report dialog would still leave it **unclickable** (and keyboard focus is held by the modal). The Cancel control must be rendered **inside the modal layer** (e.g. in the report dialog while busy) or the dialog must yield (close / become non-modal) while the deep run is in progress. | P1 design constraint for DR-T3/DR-T4 |
| **R-4** | No cancellation token reaches the repair passes or the deep loop: `Engine::repair_for_ui(…)` (`crates/scene/src/engine.rs:1201`) and `repair_with_options` / `deep_repair_with_options` take only a progress callback; `start_async_repair`'s worker closure checks `cancel_thread` once before starting (`crates/app/src/lib.rs:3122`) and the token is otherwise never read; `cancel_async` (3169) only flips the flag and clears `self.busy`. With ~37 s per deep round on 1.6M tris (147.4 s / 4 rounds), hitting the ≤ 1 s cancel target needs token polls inside the passes, not only between passes. | P1 for DR-T3 |
| **R-5** | No SIGINT handling in `crates/cli/src/main.rs`; `--max-time` is only consulted at the top of each round. | P2 (DR-T3 CLI clause) |

### 2.3 Harness baseline (`ui_fix13_cancel_repair` at `50f53db`)

Baseline run: `tools/verify/results/phase3-fix7/baseline/ui_fix13_cancel_repair.json` (harness built from a `fa3ce67` archive of the tree at `~/.hermes/cache/scratch/fettle-baseline-src`; 291 s wall; **21 checks, 7 PASS / 14 FAIL** — every failure is an expected DR-T2/DR-T3 gap, no harness defects):

- **Import** (owner copy through the real dialog): `f13_import_async_busy_state_shown` PASS (`Importing…` busy, dispatch < 500 ms); `f13_import_cancel_click_cancels_scene_unchanged` FAIL — no `Cancel operation` control during the async import; import ran to completion; `f13_owner_imported_1599871_tris` PASS.
- **Repair**: `Repairing… 0.0 s … 30.0 s` with the pinned label rendered (`card_label_seen = true`, 8,856 steps in 30 s, max step small) but **`cancel_seen = false` and `cancel_unavailable_seen = false`** → the busy card shows no control at all (R-1 confirmed); `f13_repair_busy_card_cancel_operation_32px_button` FAIL, the three repair-cancel checks and `f13_repair_cancel_repeat_start_healthy` FAIL (nothing to click). After ~45 s the report dialog opens: `After: 1,600,040 tris, not watertight, volume 4,378.1 mm³`, `Result: Could not repair — 6 found, 3 fixed, 3 remaining. Mesh is NOT watertight.`, `deep_offer = true`, `Try deep repair (slower)` present → `f13_repair_completes_to_report_dialog_with_deep_offer` PASS.
- **Deep repair** (from the report dialog): `async_progress()` gives `Deep repairing… 1/5 rounds · 0.0 s … 30.0 s` but **there is no `Deep repairing…` label in the widget tree (`card_label_seen = false`) — the busy card is not rendered at all while the dialog is open** (R-2 confirmed empirically); `cancel_seen = false` → `f13_deep_busy_card_visible_with_cancel_operation` FAIL, `f13_deep_cancel_*` / `f13_deep_cancel_repeat_start_healthy` FAIL.
- **Final in-app deep repair** (112.1 s): dialog `After: 1,600,040 tris, not watertight, volume 4,378.1 mm³`, `Result: Could not repair — 6 found, 3 fixed, 3 remaining. Mesh is NOT watertight.`, `deep_offer = true`; scene unchanged (1,599,871 tris, digest unchanged, no undo entry — the honest-failure path; the saved scene STL check_mesh: 430 boundary edges, 13 non-manifold edges, 4 duplicate faces, 5 inverted shells, 14 components) → `f13_owner_deep_repair_app_report_honest_complete` and `f13_owner_deep_repair_app_result_strict_watertight` FAIL.
- **Modal re-entrancy (D-DR-1/UX 72)**: `f13_modal_close_keeps_card_and_cancel_cancels` FAIL (no `Cancel operation` to cancel with); `f13_repair_again_offers_deep_after_cancels` PASS only vacuously (the dialog was never closed — the note in the evidence says so), the reopen path runs in R2 after the Close-then-cancel cycle.
- **Worker-thread probe**: `threads_idle = 1` (main thread only), `threads_busy_max = 2` during every op → the spawned worker thread is observable via `/proc/self/task`, so the R2 worker-stop latency measurement is meaningful.

---

## 3. DR-T2 acceptance cases — deep repair makes the owner file strictly watertight

| ID | Case | Command / driver | PASS threshold (exact) |
|---|---|---|---|
| **V-T2.1** | Owner deep repair completes | `target/release/fettle repair <owner> --deep --json <out>/deep.json -o <scratch>/deep_out.stl` (`gate.py: deep_owner`) | exit **0**; `verdict == "repaired"`; `result.status == "repaired"`; `result.watertight == true`; `result.issues_remaining == 0`; `result.triangles > 0`; `deep.watertight == true`; `1 ≤ deep.rounds ≤ 5`; `deep.elapsed_s ≤ 600.0`; stdout has **no** `NOT watertight`, **no** `Could not fix:` line containing `(blocking)`; advisory thin-wall warnings allowed; `deep_out.stl` written non-empty |
| **V-T2.2** | Independent strict watertight | `python3 tools/verify/check_mesh.py <scratch>/deep_out.stl --json` | §1.2 all true: `watertight`, `boundary_edges 0`, `non_manifold_edges 0`, `non_manifold_vertices 0`, `degenerate_triangles 0`, `non_finite_triangles 0`, `orientation_inconsistent_edges 0`, `duplicate_faces 0`, `inverted_shells 0`, `loose_vertices 0`, `signed_volume > 0`, `triangles == result.triangles` |
| **V-T2.3** | Re-diagnose in the app's own engine | `fettle repair <scratch>/deep_out.stl --json <out>/rediagnose.json` (inside `gate.py: deep_owner`) | exit 0; `verdict ∈ {clean, checked}`; `result.watertight == true`; `result.issues_remaining == 0`; `kernel_valid == true`; no issue with outcome `partial`/`unfixed`/`flagged` and no blocking severity; advisory `thin_walls` entries allowed |
| **V-T2.4** | Deterministic | second identical `--deep` run (`gate.py: deep_owner_repeat`) | `sha256(deep_out.stl) == sha256(deep_out2.stl)` **preferred**; fallback accepted only if the canonical report digests are equal (all fields except `file`, `command`, `notes`, `deep.elapsed_s`) **and** the `check_mesh` field set (triangles, watertight, counts, components, signed_volume, surface_area) is identical |
| **V-T2.5** | Honest report | from V-T2.1/V-T2.2 | `result.watertight == check_mesh.watertight`; `Mesh is watertight` only when V-T2.2 passes; exit 0 iff `repaired`/`clean`. (A `repaired` verdict with any V-T2.2 failure is a P0 honesty defect.) |
| **V-T2.6** | Phase 3.7 matrix non-regression (41 reproducible cells) | `python3 tools/verify/phase3_7_baseline_matrix.py --out <out>/matrix.json --skip owlbear_repaired [--skip merge_owlbear_base]` (`gate.py: matrix`) then compare with `tools/verify/results/phase3-kernel/baseline.json` | fixtures regenerated to the exact sha256 of `phase3-kernel/corpus.json` (`phase3_7_make_corpus.py` + committed `large_creature.stl`); 41 cells (32 success / 4 honest_fail / 5 n_a); **per-cell classification identical** to the reference for all 41; the 4 carve-outs stay `honest_fail` exactly: `bumpy_noisy_3_888\|emboss`, `bumpy_noisy_3_888\|settle`, `high_genus_100k\|hollow`, `thin_wall_40k\|hollow`; no `timeout`, no `error` class; `merge_large_creature_base` still success |
| **V-T2.7** | Owner-class operations on the deep-repaired result | `gate.py: owner_ops` — `fettle run` scripts (`import deep_out.stl` → simplify 0.5 / hollow 1 mm / cut at z-mid / emboss "F" / settle → export) + `fettle repair` + `fettle repair --deep` on `deep_out.stl` | each op exit 0; every exported mesh strict watertight (§1.2) and triangles > 0; `repair`/`deep_repair` on the already-repaired file are clean no-ops (exit 0, `issues_remaining == 0`) |
| **V-T2.8** | UI: owner deep repair in the app | harness `ui_fix13_cancel_repair` stage 5 | after `Try deep repair (slower)` runs to completion: `Dialog::RepairReport` present; `after` reads `watertight` (not `not watertight`); `result` starts `Result: Repaired` or `Result: Checked`, never `Partially repaired`/`NOT watertight`/`Could not repair`; `deep_offer == false`; undo depth **+1 exactly**; scene digest changed; scene mesh `strict_watertight`; saved scene STL passes `check_mesh.py` strict with `triangles == scene tris` |

**Honest-failure preservation (negative case):** if any V-T2.x cannot be met, the only acceptable state is the current honest partial (`partially_repaired`, exit 1, exact diagnostics) — never a false `repaired`/`watertight`. V-T2.5 enforces this. The invalid-input carve-out (corrupt/truncated STL → exit 2 parse error) is covered by existing CLI tests and `V-R` suite.

**Known limit (recorded honestly):** the Phase 3.7 fixture `owlbear_repaired.stl` (deep repair of the retired `Owlbear_01_32mm.stl`, sha256 `ce6ab958…`) cannot be regenerated — the source file is no longer on the machine and scratch was pruned. Its 8 matrix cells (`owlbear_repaired|*`) and `merge_owlbear_base` are therefore excluded from V-T2.6 and replaced by V-T2.7 (the same ops on the repaired owner cub, the closest owner-class 1.6M-tri mesh). `gate.json` records the skipped cell ids.

---

## 4. DR-T3 acceptance cases — cancellation (CLI + engine + UI)

### 4.1 CLI / engine

| ID | Case | Command / driver | PASS threshold |
|---|---|---|---|
| **V-T3.1** | Time budget honoured inside a round | `fettle repair <owner> --deep --max-time 1 --json <out>/deep_max_time_1.json -o <scratch>/deep_max_time_1_out.stl` (`gate.py: deep_max_time_1`) | wall **≤ 5.0 s** (target ≤ 2.0 s; baseline 60.90 s); `deep.elapsed_s ≤ 5.0`; not a timeout/kill; exit 1 unless genuinely repaired (strict watertight + 0 remaining); `result.watertight == check_mesh.watertight`; the stop is named as the budget: `deep.stopped == "time_budget"` (RESEARCH §4.2 contract) **or** the output says so (`time budget`/`budget`/`time limit`/`time cap`/`stopped after` on stdout/stderr/JSON notes); never `Already clean` (a budget stop must be distinguishable from a no-progress stop); JSON written |
| **V-T3.2** | Cancelled CLI run is distinguishable | spawn `fettle repair <owner> --deep --json <out>/sigint.json -o <scratch>/sigint_out.stl`; at t = 2.0 s send **SIGINT**; wait ≤ 20 s (`gate.py: sigint_cancel`) | exits **≤ 5.0 s** after the signal (target ≤ 2.0 s), no hang. Two acceptable shapes (RESEARCH §4.5): **(A) SIGINT handler** — exit **130**, `cancel`/`interrupt` on stdout/stderr, **no** `-o` artifact (a `--json` report is allowed only if it names the cancellation: truthy `*cancel*`/`*interrupt*`/`*abort*` key anywhere, or `verdict`/`deep.stopped` saying cancelled); **(B) default disposition** — killed by SIGINT (shell exit 130), no JSON, no output file. Both must satisfy: exit status 130 (or a cancel-named report), never exit 0 unless genuinely repaired, no `out.stl` without an honest JSON report, `result.watertight == check_mesh.watertight` when both exist, never `Already clean`. The shape shipped is recorded in `gate.json` (`shape`) and FINDINGS. |

### 4.2 UI — busy card + cancel via the real widgets (harness `ui_fix13_cancel_repair`)

Coordinator rulings **D-DR-1..3** (`docs/phase3-fix7/TEAM_LOG.md`) and UX §16 **checks 67–72** are folded in: the progress card must be visible **and clickable above the Repair report modal** while `Repair now` / `Try deep repair (slower)` runs (the dialog scrim must not dim or intercept it), the dialog retry controls are **disabled during the run**, the deep bar fill is **`(round − 1) / max_rounds`** (never `round/max`, never 100 % while busy), `Close` closes only the dialog (the card stays visible and `Cancel operation` still cancels), and Import may ship the honest `Cancel unavailable` fallback in R1 (never a blank card).

`Cancel operation` control acceptance (applies to every busy state in the table): present as an enabled AccessKit **Button**, min height 32 px (measured 30–34 px), width ≥ 110 px, inside the viewport upper-centre region; `Cancel unavailable` **absent**. `Cancel unavailable` remains only for Hollow/Cut/Emboss/Image to Lithophane/Settle (existing cases `async_modify_ops`, `async_emboss`, `async_lithophane`, `async_settle` assert `cancel_unavailable_seen && !cancel_operation_seen`). Every busy state shows exactly one of the three controls (never zero).

Cancel outcome acceptance (applies to every cancel click): click `Cancel operation` → busy cleared and status **exactly** `Cancelled. Scene unchanged.` within **≤ 1000 ms** (target ≤ 250 ms, report the number); scene digest, triangle count, selection, undo depth unchanged; progress card gone (`Cancel operation` no longer in the tree); worker thread stopped within **≤ 1000 ms** (target ≤ 250 ms; measured as `/proc/self/task` count returning to the idle baseline); stale-result window of 6 s of stepped frames leaves status/digest/tris/undo/busy/dialog unchanged. When the repair report dialog was open it stays open with its previous report and its retry control is **re-enabled** afterwards.

| ID | Case | PASS threshold |
|---|---|---|
| **V-T3.3** | Repair busy card | owner Repair (async) → busy text matches `^Repairing… \d+\.\d s$`; pinned busy label rendered in the tree (card visible); `Cancel operation` control per above; `Cancel unavailable` absent |
| **V-T3.4** | Repair cancel outcome | cancel outcome acceptance; `latency_ms` and `worker_stop_ms` recorded both ≤ 1000 ms; dialog stays `None` |
| **V-T3.5** | Repair stale result never applies | 6 s window: status stays exactly `Cancelled. Scene unchanged.`, `!is_busy()`, dialog `None`, digest/tris/undo unchanged |
| **V-T3.6** | Repair repeated cancel/start healthy | after V-T3.4: `Modify ▸ Repair` again → busy + `Cancel operation` again → cancel again → same pinned status, digest/tris/undo unchanged; no lockout, no leftover busy |
| **V-T3.7** | Deep repair busy card — **visible and clickable above the report modal** (D-DR-1/2, UX 67/71) | from the `RepairReport` dialog click `Try deep repair (slower)` → `Deep repairing…` label rendered in the widget tree while the dialog is open, busy text matches `^Deep repairing… \d+/5 rounds · \d+\.\d s$`, **no `%`** in any sample, rounds within 1..5 and non-decreasing; `Cancel operation` control per above; `Cancel unavailable` absent; painted bar fill fraction equals **`(round − 1) / max_rounds`** for every sample (max abs error ≤ 0.03; never ≥ 0.999 while running); `Try deep repair (slower)` present but **disabled** during the run; status bar left has no busy text |
| **V-T3.8** | Deep cancel outcome + retry re-enabled (UX 68) | cancel outcome acceptance with latency/worker-stop ≤ 1000 ms; **report dialog unaffected**: still `Dialog::RepairReport` with `deep_offer == true`, the `Try deep repair (slower)` button present **and enabled** again after the cancel; stale window 6 s inert (dialog identical) |
| **V-T3.9** | Deep Close-then-cancel re-entrancy (D-DR-1, UX 72) | second `Try deep repair (slower)` → busy + control again, retry disabled → click `Close` in the dialog: dialog closes (`dialog == None`) **only**, worker still busy, `Deep repairing…` card still rendered and `Cancel operation` still present → click `Cancel operation` → pinned status `Cancelled. Scene unchanged.`, latency/worker-stop ≤ 1000 ms, digest/tris/undo unchanged; afterwards `Modify ▸ Repair` again re-opens the report dialog with the deep offer (the retry path is healthy) |
| **V-T3.10** | Import cancel or honest fallback (DR-T3 scope; UX check 70; D-DR-3) | async owner import (> 8 MB): busy shown (`Importing… {pct}%` or `Importing… {t}.{d} s`). PASS if either **(a)** `Cancel operation` is present and clicking it gives the pinned status, no object added, digest unchanged, latency/worker-stop ≤ 1000 ms, and re-import to completion works; **or (b)** the honest R1 minimum: `Cancel unavailable` shown (not `Cancel operation`, never blank) and the mismatch is recorded as a residual. FAIL only if the busy card shows neither control (baseline), or a `Cancel operation` button that does not cancel. |
| **V-T3.11** | Pinned copy unchanged | exact strings observed: `Repairing… {t:.1} s`, `Deep repairing… {round}/{max} rounds · {t:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.`; no new success/failure copy for still-failing deep repair (`Partially repaired`, remaining counts, `Try deep repair (slower)` still offered — existing `deep_repair_offer` case) |

**Harness check inventory — `ui_fix13_cancel_repair` (21 checks; every one must be green in R2):**

V-T3 coverage → check name: V-T3.10 → `f13_owner_fixture_present`, `f13_import_async_busy_state_shown`, `f13_import_cancel_click_cancels_scene_unchanged` (§4.2 (a) or D-DR-3 (b)), `f13_owner_imported_1599871_tris`; V-T3.3 → `f13_repair_busy_card_cancel_operation_32px_button`, `f13_repair_busy_no_cancel_unavailable`; V-T3.4/5 → `f13_repair_cancel_outcome_pinned_status_scene_unchanged`, `f13_repair_cancel_latency_and_worker_stop_within_1s`, `f13_repair_cancel_stale_result_never_applies`; V-T3.6 → `f13_repair_cancel_repeat_start_healthy`; bridge → `f13_repair_completes_to_report_dialog_with_deep_offer`; V-T3.7 → `f13_deep_busy_card_visible_with_cancel_operation`, `f13_deep_busy_no_cancel_unavailable`; V-T3.8 → `f13_deep_cancel_outcome_pinned_status_scene_unchanged`, `f13_deep_cancel_latency_and_worker_stop_within_1s`, `f13_deep_cancel_report_dialog_unaffected_retry_offered`, `f13_deep_cancel_stale_result_never_applies`; V-T3.9 → `f13_modal_close_keeps_card_and_cancel_cancels`, `f13_repair_again_offers_deep_after_cancels`; V-T2.8 → `f13_owner_deep_repair_app_report_honest_complete`, `f13_owner_deep_repair_app_result_strict_watertight`.

Recorded measurement keys in the report `data` (R2 must quote these numbers): `repair_probe`/`deep_probe` (`busy_samples`, `deep_rounds`, `deep_bar_samples`, `cancel_rect`, `cancel_h`, `cancel_w`, `threads_idle`, `threads_busy_max`), `repair_cancel`/`deep_cancel` (`latency_ms`, `worker_stop_ms`, `stale_window_s`, `stale_steps`), `import_cancel`, `close_cycle`, `deep_final_wall_s`, `deep_final_report`, `deep_final_check_mesh`.

---

## 5. Regression gates (all must be green on the final tree)

| ID | Gate | Command | PASS |
|---|---|---|---|
| **V-R1** | Formatting | `cargo fmt --all --check` | exit 0 |
| **V-R2** | Lint | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| **V-R3** | Layering | `cargo xtask layers` | exit 0 |
| **V-R4** | Licence headers | `python3 scripts/check-license-headers.py` | exit 0 |
| **V-R5** | SPDX | `python3 tools/verify/phase4/check_spdx.py --json …` | `passed`, 0 missing headers (count recorded; 92 at baseline) |
| **V-R6** | Docs | `python3 tools/verify/phase4/check_docs.py --json …` | **27/27** checks pass (required docs present, links resolve, no open markers) |
| **V-R7** | Workspace tests | `cargo test --workspace` | all pass, 0 failed, 0 ignored; the engineer's new unit/integration tests included; count recorded |
| **V-R8** | Static audit | `python3 tools/verify/phase3_static_audit.py --out …` | exit 0 (UI mutations only through commands) |
| **V-R9** | UI harness full suite | `python3 tools/verify/phase3_fix7_harness_run.py --out <out>/harness` (with `DISPLAY=:20` + agent Xauthority from `desk.sh` for the two render cases) | **67/67 cases pass** (66 existing + `ui_fix13_cancel_repair`), 0 failed checks; pinned-string cases included: `async_simplify` / `simplify_cancel` (`Simplifying… {pct}% · {t:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.`), `ui_fix_busy_card`, `async_boolean`, `deep_repair_offer`, `ui_fix_t10_simplify`, `ui_fix_r5_2_shortcuts`, `ui_fix_p2_polish`; `async_modify_ops` / `async_emboss` / `async_lithophane` / `async_settle` keep `Cancel unavailable`; `render_correctness_regression` 6/6 |

`gate.py: checks` covers V-R1–V-R8 in one step; `phase3_fix7_harness_run.py` covers V-R9. Optional corroboration (not a gate): real-window walk-through on `DISPLAY=:20` (release `fettle-app --open <owner copy>`, Modify ▸ Repair → report → `Try deep repair (slower)` → observe the card/cancel → click → `Cancelled. Scene unchanged.`; screenshots in `round2/shots/`).

---

## 6. R2 runbook (mechanical)

```bash
cd /home/sheppe/projects/fettle
git log -1 --format=%H            # record the verified commit; tree must be clean (no uncommitted crates/)
make build                        # release fettle + fettle-app at that commit
cargo build --release --manifest-path tools/verify/ui_harness/Cargo.toml

# 1) DR-T2/T3 CLI gate + repo checks (≈12–20 min)
python3 tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round2

# 2) full harness suite (67 cases; ≈25–40 min; render cases need the virtual display)
source /home/sheppe/.hermes/cache/scratch/fettle-deep-repair/desk.sh
python3 tools/verify/phase3_fix7_harness_run.py --out tools/verify/results/phase3-fix7/round2/harness
```

Notes:
- `gate.py` runs steps in order `deep_owner → deep_owner_repeat → deep_max_time_1 → sigint_cancel → matrix → owner_ops → checks`; `--only`/`--skip` filter steps for a fast loop (e.g. `--skip matrix --skip checks` ≈ 6–8 min for DR-T2/T3 only). `owner_ops` needs `deep_owner`'s output in the same invocation (run them together).
- The matrix regenerates the 4 deterministic fixtures into `~/.hermes/cache/scratch/fettle-p37-corpus` (sha256-verified against `phase3-kernel/corpus.json`) and skips `owlbear_repaired|*` (+ `merge_owlbear_base`), see §3 V-T2.6 limit.
- `gate.json` records `head`, `fettle_sha256`, `owner_sha256`, `git_status_at_start`, every step's checks/evidence, and `passed` (all steps). A non-empty `git status` at start (other than `tools/verify/results/`/`docs/phase3-fix7/`) means the code under test is not the recorded commit → rebuild/re-run.
- `phase3_fix7_harness_run.py` writes `summary.json` with per-case `checks_ok/checks_total/failed_checks/wall_s`; `ui_fix13_cancel_repair` has a 1500 s timeout (owner import + repair + deep repair at baseline-class speeds).
- Findings go to `tools/verify/results/phase3-fix7/round2/FINDINGS.md` with severity and evidence paths; report P0/P1 to the coordinator immediately (do not wait for the full suite).

---

## 7. Finding severity

- **P0** — false success/honesty breach (claims watertight/repaired when `check_mesh.py` disagrees), data loss, crash/hang on the owner file.
- **P1** — acceptance case in §3/§4 fails (owner deep repair not strict watertight; no working Cancel on Repair/DeepRepair in the app's real flow; cancel latency > 1 s; `Cancelled. Scene unchanged.` not exact; scene/digest/undo changes after cancel or a stale result applies; `--max-time 1` not honoured promptly; a SIGINT run hangs, exits 0 without a real repair, writes an artifact without an honest report, or is indistinguishable from a success).
- **P2** — regression in §5 gates, missing Import cancel (DR-T3 scope mismatch), documentation/copy inconsistencies, advisory wording.
- **P3** — cosmetic/notes.

---

## 8. Baseline evidence manifest (`tools/verify/results/phase3-fix7/baseline/`)

| File | Contents |
|---|---|
| `manifest.json` | machine-readable summary of this section (binary/owner sha256, all numbers below) |
| `repair.json` / `repair_stdout.txt` / `repair_stderr.txt` / `repair.time` | normal repair baseline (exit 1, 44.53 s) |
| `deep.json` / `deep_stdout.txt` / `deep_stderr.txt` / `deep.time` / `deep_check_mesh.json` | = V-T2.1/V-T2.2/V-T2.3 measured at `50f53db`: exit 1, 163.58 s wall, 4 rounds / 147.402 s deep, `verdict partially_repaired`, 3 remaining; check_mesh: 3 nm edges, 15 dup faces, 5 inverted shells, 19 components, watertight false |
| `deep_max_time_1.json` / `_stdout` / `_stderr` / `.time` | = V-T3.1 measured: exit 1, 60.90 s wall, 1 round / 55.236 s deep for a 1 s budget |
| `sigint.json` | = V-T3.2 measured: SIGINT at t = 2.0 s → killed by signal (returncode −2), 0.308 s, no JSON, no output, no message |
| `ui_fix13_cancel_repair.json` | full harness baseline (§2.3): 21 checks, 7 PASS / 14 FAIL, 291 s wall (built from the committed harness source; check outcomes identical across reruns) |

The pilot run of `gate.py` was validated against the baseline binary on a deep-repairable synthetic (`corpus/generated/cases/deleted_faces_001.stl`): `deep_owner` + `deep_owner_repeat` all checks green (verdict `repaired`, check_mesh strict, re-diagnose clean, byte-identical repeat) — so the gate's positive path is proven before R2. Negative self-test on the owner with the baseline binary: `deep_max_time_1` FAIL (wall ≈ 61–75 s > 5 s, no budget wording; `deep.stopped` absent) and `sigint_cancel` = shape B (killed by SIGINT, shell exit 130, no JSON/artifact → acceptable per V-T3.2, recorded as the baseline shape), matching §2.1.

---

## 9. Traceability (PLAN DoD → verification)

| PLAN DoD | Cases |
|---|---|
| 1. `fettle repair <owlbear_cub> --deep` → exit 0, `deep.watertight: true`, `issues_remaining: 0`, `repaired`, within 600 s | V-T2.1, V-T2.2, V-T2.3, V-T2.4, V-T2.5, V-T2.8 |
| 2. App cancel for Repair/DeepRepair: button visible/clear, ≤ 1 s, `Cancelled. Scene unchanged.`, scene/digest/undo unchanged | V-T3.3–V-T3.9, V-T2.8 (UI), V-T3.1/V-T3.2 (CLI/engine), V-T3.11 |
| 3. No regression: fmt, clippy, tests, licence, layers, docs 27/27, harness 66→67 green, phase 3.7 matrix unchanged | V-R1–V-R9, V-T2.6, V-T2.7 |
| 4. Tester: zero open P0/P1 on the final tree | §7 + `round2/FINDINGS.md` |
| PLAN invariants: honest failure stays honest; deterministic; bounded; no RNG; no special-casing the file | V-T2.4, V-T2.5, V-T2.6, V-T3.1, V-T3.2, plus a code-review pass over the engineer's diff for any path/filename/provenance special-casing in `crates/{repair,scene,app,cli}` |
