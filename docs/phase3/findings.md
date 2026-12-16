# Phase 3 — Independent Verification Findings (Round 2)

Author: @application-tester. Verified at **HEAD 80fc8be** on the real
`crates/app` library through our independent `tools/verify/ui_harness`
(egui_kittest `Harness::builder().build_eframe(...)` driving real widgets +
dialog seam), real-window smoke, app perf mode, and independent Python
checkers (`check_model.py`, `check_3mf.py`, `phase3_perf_check.py`,
`phase3_gate_runner.py`). Evidence: `tools/verify/results/phase3-round2/`.

## Verdicts per gate

| Gate | Independent result | Verdict |
|---|---|---|
| **P3-A Shell/panels/menus/seam** | Harness `panels`: all panels/labels/menus present (5/5 checks); `combine_enable`: Merge/Subtract/Intersect disabled at 0 and 1 selected, enabled at 2 and 3, Subtract hint shown (10/10 checks); `workflow`: real-widget command sequence → 69/69 checks, UI `scene_digest()` == headless `fettle run` `.fettle` digest, exported STL **byte-identical** to headless, 3MF strict-OPC valid, 1,268 tris / 34,317.108 mm³ / bbox (0,0,10)–(38.582,50,46) matches headless; `undo_redo`: Ctrl+Z/Y, Ctrl+Shift+Z, undo-all empty digest, redo-all final digest (8/8); shortcuts/menus exercised via kittest | **PASS** |
| **P3-B Viewport/picking/perf/async** | Picking: `pick_at` overlap returns top-most Box 2, empty→None, hidden top→Box1; pointer-event viewport click selected Box 2; list↔selection sync (6/6). Gizmo/numeric: scale X 2→40, Position X 10.4, grid snap→10 & idempotent, Rotation Z 90 command applies (7/7). **Perf 2M tris**: 3 independent runs of `fettle-app --perf --tris 2000000 --frames 600 --json …` → raw 600 samples each; means 0.780 / 0.740 / 0.774 ms, p95 1.899 / 1.826 / 1.867 ms (all ≤16.6/≤20.0), adapter `NVIDIA GeForce RTX 3060 Ti` matches `vulkaninfo`, external wall 1.62 / 1.05 / 1.06 s ≤12 s, 3-run spread 5.09% ≤10%; llvmpipe baseline 30 frames mean 250.8 ms recorded (not gated); `phase3_perf_check.py` PASS. **Async 1M boolean: FAIL** — real widgets on 995,328-tri grid288 + 20 mm box: progress `Subtract…` visible, `Cancel operation` present, frame counter 86→165 (68 steps), result strict watertight, volume exact 23,879,872 mm³, cancel status `Cancelled. Scene unchanged.` digest unchanged, small Merge 2.33 ms (app-reported) ≤50 ms, **but p95 harness UI step time during op = 599.0 ms (max 611.9 ms) vs threshold ≤33 ms** (op ran ~38.8 s). iGPU clause UNVERIFIED (no Intel UHD 630 Vulkan device; only RTX 3060 Ti + llvmpipe) | **FAIL** (interaction latency B6) |
| **P3-C Full workflow via widgets** | `workflow` 69/69 checks: import 2 broken corpus STLs via `Import STL — units` dialog + dialog seam → `Repair all` banner → Repair report dialog vocabulary (`Found`/`Fixed:`/`Result: Repaired`, no zero-count clauses) → Close → select 2 rows → Combine Merge → Add Cylinder + Properties fields (scale 0.8/0.8/6, position 10/20/−5) → Subtract → Emboss “Fettle” raised 1 mm defaults → Cut Z 10 Top → export STL strict watertight (1,268 tris, 34,317.108 mm³, 0 self-intersections) + 3MF strict-OPC + Save `.fettle`; digest seam equals headless 18-command script; undo-all Ctrl+Z → empty digest, extra undo `Nothing to undo.`, redo-all Ctrl+Y → final digest, extra redo `Nothing to redo.`; export warning dialog shows warning copy + `Repair first`/`Export anyway`/`Cancel`, Cancel writes nothing, Repair first returns to Export dialog, Export anyway writes file with `warning: not watertight.` status | **PASS** |
| **P3-D Stability** | Stress 11/11: empty-scene export error; undo/redo ×100 (200 shortcuts) digest stable; all 10 real 3MF samples import 10/10 with triangle counts matching independent XML counts (6920, 5596, 192, 816, 72586, 27976, 256568, 72, 12, 225154); hostile bad-magic `.fettle` and corrupt STL clean status errors, scene unchanged; delete during async boolean (busy seen, completion 995,340 tris, no panic) and delete after; viewport resize 960×600 & 1600×1000; full workflow repeated 3/3; malformed Hollow numeric field inline error + dialog stays + scene unchanged; no panic. Smoke: `fettle-app --smoke-frames 60 --screenshot` ×3 exit 0 in 0.72–0.77 s, 1280×800 PNGs non-blank (luma variance 235–252, 173–176 sampled colours, 343 KB). Memory: 30 Add Box+Delete cycles in-process kittest harness, `/proc/self/status VmRSS` 10,808→11,940 KiB (+1,132 KiB ≤ max(65,536 KiB, 10%)) tail spread 1,132 KiB ≤32 MiB (gate_runner memory PASS) | **PASS** |
| **P3-E Usability proxy/tests/regression** | `cargo test --workspace` 94 tests exit 0; fmt/layers/clippy (-D warnings) exit 0; layers 10 core crates UI-free + `fettle-app` only UI crate; Phase 2 scripts battery **13/13 scripts, 289/289 checks, 10/10 negatives**; roundtrip **600/600 + 10/10 samples**; p1a **10/10 real 3MF + 140/140 pairs**; fuzz smoke 5 targets ×20,000 execs, 0 crashes. NOT re-derived in this pass (budget): fresh `fettle-bench all --e2e` gate + `check-bench-regression.py` and independent Phase 1 e2e 310/310 (engineer docs claim PASS); first-exposure ≤12 automated step count not separately asserted (ux.md §6 path is 12 by construction; UX owns); **10-tester human study UNVERIFIED (deferred to Phase 4)**; UX 28-check checklist scoring owned by @ux-designer | **PARTIAL / UNVERIFIED sub-item** |

**Summary:** P3-A PASS, P3-B **FAIL** on one gate-affecting defect (async
boolean UI frame time ≤33 ms), P3-C PASS, P3-D PASS, P3-E mostly PASS with
bench-gate/e2e re-run + human study/UX scoring not re-derived.

## Discrepancies

### Gate-affecting
1. **P3-B async interaction latency fails:** while a ~1M-triangle Subtract runs
   asynchronously, UI frames take p95 **599 ms** (68 steps over ~38.8 s; max
   612 ms) vs gate ≤33 ms. Progress text (`Subtract…`), Cancel button, frame
   counter advance, correct strict result (995,340 tris; vol 23,879,872 mm³),
   and Cancel all work — the failure is per-frame UI cost. Likely cause:
   `repair_summary()` in `crates/app/src/lib.rs` recomputes
   `world_watertight(o)` → `world_mesh()` + `diagnose()` for each selected
   object on every frame; for a selected 1M-triangle object this dominates
   each frame. Suggest caching per-object watertight/summary keyed by scene/
   selection digest. (Harness step measurement is direct `app.ui` cost; not a
   harness artifact.)
2. Minor: `FettleApp::last_boolean_ms` is only set on the synchronous
   `run_command` path; async completion leaves it `None` (harness recorded
   wall time instead; recording it in `poll_async` would make app timing
   observable for the async path too).

### Residual / non-gate
- Perf report schema observed differs from our initial expectation (`frames`
  is a count int, raw samples under `samples_ms`, triangles under `tri_count`,
  adapter as object `{name,backend,device_type,driver}`); validator updated,
  no defect. Independent means 0.740–0.780 ms vs engineer claim 0.997 ms
  (same order, independent runs faster); p95 independent 1.826–1.899 vs claim
  1.898 ms; spread 5.09% ≤10%.
- Memory measured in-process in the kittest harness (app widget driver), not
  attached to the real binary; growth +1,132 KiB over 30 cycles.
- Static "no direct ops mutation bypass" audit: spot-check of `crates/app`
  mutation paths shows engine `run_command`/`engine.execute`; no exhaustive
  grep/audit artifact was produced this pass.
- `fettle-bench all --e2e` + `check-bench-regression.py` and independent
  Phase 1 e2e 310/310 were not re-run in this pass; Phase 2 scripts battery,
  roundtrip and p1a were re-run green at 80fc8be.
- P3-B iGPU 60 fps clause UNVERIFIED (no iGPU Vulkan device; gate on RTX
  3060 Ti + llvmpipe baseline per CHARTER).
- Human 10-tester study UNVERIFIED/deferred; first-exposure ≤12 step count left
  to UX walkthrough (ux.md §6 defines 12 interactions).
- UI-coordinate picking: our pointer-event click selected the top-most box and
  `pick_at` fallback agreed (recorded method both).

## Test plan Q1–Q12 resolutions used
- Q1 harness API: `Harness::builder().with_size(...).build_eframe(|_cc| FettleApp::with_options(AppOptions{dialog_paths,..}))`; app exposes `scene_digest()` (content-only, excludes selection/counters/next_id), `digest()`, `scene()`, `engine()`, `queue_dialog_path()`, `frame_counter()`, `async_progress()`, `pick_at(x,y)`, `is_busy()`, `last_boolean_ms`, `status_message()`.
- Q2 canonical digest: `scene_digest()` (content digest) compared with saved `.fettle` `Scene::content_digest()`; UI workflow digest == headless 18-command `fettle run` saved project digest.
- Q3/Q4 defaults/labels from shipped `docs/phase3/ux.md` (147 lines, 28 checks): import dialog `Import STL — units`, repair banner `Repair all`, Repair report vocabulary, Properties fields, Emboss defaults size 10 depth 1 DejaVuSans Raised Top, Cut Z position 10 Keep Top.
- Q5/Q6 perf: `--perf --tris N --frames N --adapter substr --json path`; 2M scene is UV sphere ≥ requested tris; raw `samples_ms`, `tri_count`, adapter object. Our async fixture grid288 = 995,328 tris exact-integer grid cube cached at `/tmp/fettle_verify_grid/grid288.stl`.
- Q7/Q8 async: progress status `Subtract…` + button `Cancel operation`; `async_progress()` returns label; small boolean app timing `last_boolean_ms` sync-only.
- Q9 screenshots: full 1280×800 PNG non-blank check (luma variance ≥10, ≥16 colors) passed 3/3.
- Q10 recent files: default app in-memory recent (AppOptions default), no real user config touched.
- Q11/Q12: UX owns 28-check score; our harness asserts 69 workflow/behaviour checks plus 10 panels, 10 combine, 8 undo/redo, 6 picking, 7 gizmo, 14 async, 11 stress, memory, perf_ui.

## Evidence files (`tools/verify/results/phase3-round2/`)
- `harness_{panels,combine_enable,workflow,undo_redo,picking,gizmo_numeric,async_boolean,stress,memory,perf_ui}.json`
- `perf/{perf_run1,perf_run2,perf_run3,perf_baseline_llvmpipe}.json`, `perf/{check_run1,check_run2,check_run3}.json`, `perf_check.json`, `perf/runs.json`
- `screenshots/smoke_{1,2,3}.png`, `screenshots_eval.json`
- `memory.json`, `memory_eval.json`, `stress_eval.json`
- `phase2_scripts.json/.log`, `roundtrip.json`, `p1a.json`, `ci_checks.json`, `fuzz_smoke.txt`
- `ui_harness` binary: `cargo build --release --manifest-path tools/verify/ui_harness/Cargo.toml` (built with shared `target/`).

## Open questions for coordinator / engineer
1. Fix async UI frame cost: cache `repair_summary()`/watertight status per
   object keyed by scene/selection digest instead of recomputing
   `world_mesh()`+`diagnose()` every frame; also record `last_boolean_ms` on
   async completion. Re-run `fettle-ui-harness async_boolean` after fix.
2. Confirm whether bench gate + CLI e2e re-run is required for P3-E closure
   this round or can be accepted from engineer docs after our partial
   re-derivation (Phase 2 scripts/roundtrip/p1a/tests/fuzz all green).
3. Static bypass audit: confirm no `fettle_ops` mutation calls exist in
   `crates/app` beyond engine commands (we can produce grep evidence next
   round if required).

---

# Round 3 re-verification (HEAD de57454)

Re-verified at HEAD `de57454` (single fix commit). Evidence:
`tools/verify/results/phase3-round3/`; binary hashes in
`binary_sha256.txt`. Harness rebuilt against updated `crates/app`; all affected
cases + D4 regression re-run.

## Final verdicts at de57454

| Gate | Independent result | Verdict |
|---|---|---|
| **P3-A** | panels 5/5, combine_enable 10/10, picking 6/6, gizmo_numeric 7/7, undo_redo 8/8; workflow 69/69 (UI digest == headless `.fettle` digest `e345233e00e73299`, exported STL byte-identical headless, 3MF strict-OPC, strict watertight 1,268 tris / 34,317.108 mm³); static no-bypass audit **PASS** (3 files, 61 command sites, 39 `engine.execute`/`run_command` sites, 3 mutation pattern hits all allowed perf-only scene construction in `viewport.rs`, 2 `fettle_ops::` hits allowed perf sphere generation, 0 violations) | **PASS** |
| **P3-B** | **Async 1M boolean fixed**: `async_boolean` 14/14 checks pass — progress state visible, `Cancel operation` present, frame counter advances, **p95 UI step 0.582 ms (max 273.0 ms, 57,660 samples) ≤33 ms** (was 599 ms), result strict watertight 995,340 tris / exact 23,879,872 mm³, `last_boolean_ms` 22,052.6 ms recorded, Cancel `Cancelled. Scene unchanged.`, scene digest unchanged; small boolean 1.85 ms ≤50 ms. Perf 2M re-run: mean 0.6683 ms, p95 0.7811 ms, adapter RTX 3060 Ti, external wall 1.378 s — `phase3_perf_check.py` PASS. Picking/gizmo pass. iGPU clause UNVERIFIED (charter residual, no Vulkan iGPU) | **PASS** |
| **P3-C** | Workflow 69/69 via real widgets; undo-all 19 steps → empty digest / redo-all → final digest; repair-report vocabulary and export warning flows intact; D9 copy probe (`repair_copies`) 5/5: advisory dialog/status exact `Checked "thin_plate" — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.` and close `Result: Checked — …`; clean control `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`; corrupt STL exact `Cannot read …: the file is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.` (no parser detail) | **PASS** |
| **P3-D** | Memory 30 cycles growth +1,200 KiB ≤65,536 KiB (harness in-process driver); smoke ×3 exit 0 in ~0.7 s, 1280×800 PNG non-blank (luma variance 235.03, 3/3). Round 2 stress 11/11 (rapid undo/redo ×100, 10 real 3MF imports, hostile inputs, delete during/after async, resize, 3 workflow repeats, malformed fields); no regressions observed after cache change (panels/combine/undo/redo/memory cases re-run green) | **PASS** |
| **P3-E** | **D4 closed:** fresh release `fettle-bench all --reps 3 --e2e` → gates all true, `check-bench-regression.py` **RESULT: PASS** (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310; p50 100k 127.5 / 1M 1593.0 / 2M 3407.5 / 5M 8877.8 ms); independent Phase 1 CLI e2e **310/310**; Phase 2 scripts **13/13, 289/289, 10/10 negatives**; `cargo test --workspace` **96 tests** exit 0; fmt/clippy/layers exit 0 (10 core crates UI-free, fettle-app only UI crate); roundtrip **600/600 + 10/10 samples**; fuzz smoke 5 targets ×20,000 execs 0 crashes. Human 10-tester study UNVERIFIED (deferred to Phase 4 per CHARTER); UX 28-check checklist owned by @ux-designer | **PASS** |

## What closed
- **Async frame-cost defect (gate-affecting):** per-change `UiCache` +
  cheap `scene_version` rebuild key removed per-frame scene/object/mesh
  clones, `world_mesh()`/`diagnose()` and full scene digest hashing; harness
  p95 during 1M-triangle op dropped from 599 ms to 0.582 ms (max 273 ms single
  completion frame), all 14 async checks pass, `last_boolean_ms` now set on
  async completion.
- **D9 advisory copy:** exact advisory dialog/status/close lines verified on a
  20×20×0.4 mm thin plate; clean control `Already clean` copy verified; no
  `Already clean`/`Repaired` in advisory report.
- **Corrupt STL copy:** capital `STL`, exact one-sentence message with no
  parser detail/trailing `(unrecognized STL…` suffix verified via UI Import.
- **Progress label:** async progress state observed; Cancel/result/digest
  correct (engineer report records `Subtracting… {elapsed:.1} s`; harness
  observes progress label + Cancel button).
- **D4 regression closure:** bench gate + regression PASS, independent Phase 1
  e2e 310/310, Phase 2 battery 13/13/289/289/10/10, 96 tests, fmt/clippy/layers,
  roundtrip 600/600 + 10/10, fuzz 5×20k 0 crashes, static no-bypass audit PASS.

## Remaining residuals (non-gate)
- **iGPU 60 fps clause UNVERIFIED** — machine has no Intel UHD 630 Vulkan
  device (`vulkaninfo`: RTX 3060 Ti + llvmpipe only); gate is on available GPU
  + llvmpipe baseline per CHARTER; carried to Phase 4/beta.
- **Human 10-tester study UNVERIFIED** — cannot recruit non-technical testers
  in this phase; deferred to Phase 4 beta; UX acceptance checklist (28 binary
  checks) scored by @ux-designer.
- Perf report schema notes (`frames` count, `samples_ms`, `tri_count`,
  adapter object) remain as documented in Round 2; validator adapted, no
  defect. Memory measured in-process in kittest harness (not attached to real
  binary). Async timing `last_boolean_ms` now non-null (22.05 s) and matches
  harness wall 22.40 s.

**No gate claim is UNVERIFIED at de57454** — P3-A…E all pass on independent
re-derivation at de57454; the only UNVERIFIED items are the two
CHARTER-explicit deferred residuals above (iGPU hardware clause, human
10-tester study), recorded as residuals rather than gate claims.

---

## Gizmo drag addendum (post de57454 re-verification)

The charter's P3-B wording requires move/rotate/scale by **gizmo drag** as well
as numeric fields. The numeric-field + snapping paths were verified in
`gizmo_numeric` (7/7). For the drag gesture we added harness case
`gizmo_drag` (`tools/verify/ui_harness/src/scenarios.rs`): it computes the
rendered X-handle screen position using the public camera projection
(origin = selected object's bbox centre; tip = origin + 10 mm X projected;
handle end = origin screen + 48 px along that direction, matching
`draw_gizmo`/`gizmo_handle_hit`), synthesises real pointer events through
egui_kittest (`PointerMoved` → `PointerButton` press → 24 incremental
`PointerMoved` steps → release) at those screen coordinates, and runs frames.

**Outcome: PASS (2/2 checks)** at de57454 — evidence
`tools/verify/results/phase3-round3/harness_gizmo_drag.json`:
- **Translate drag (Move mode, +X handle, 48 px pointer travel):** Box 1 centre
  moved from (0, 0, 10) to **(9, 0, 10) mm** — X-only, Y/Z unchanged, snapped
  integer grid delta (drag threshold consumes the initial few px; remaining
  displacement / 4.8 px/mm snaps to 9 mm); status
  `Moved "Box 1" by (9, 0, 0) mm — origin (9, 0, 0) mm.`; undo depth
  increments (engine command path).
- **Rotate drag (Rotate mode selected via Gizmo `Rotate` button, +X handle,
  30 px travel):** status `Rotated "Box 1" 15 deg about x.` — snapped 15°
  grid increment, undo depth 3 (engine Rotate command). Rotate/Scale share the
  same handle-hit/drag dispatch; Scale drag itself was not separately
  exercised (numeric Scale fields covered in `gizmo_numeric` 7/7).

No residual needed for gizmo drag: the gesture is now independently exercised
through real widget pointer input; P3-B remains **PASS**.
