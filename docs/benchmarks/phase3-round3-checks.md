# Phase 3 Round 3 — fix-round verification

Date: 2026-12-16. Verified on the working tree after the Round 2 fix list
(fingerprint: `docs/phase3/findings.md`, `docs/phase3/ux-review.md`).

## P3-B async boolean UI frame cost (gate-affecting fix)

Root cause: per-frame full-scene/mesh work in the widget path, not the async
worker: `central_viewport` cloned the whole `Scene` each frame; `objects_panel`
cloned each `Object`; `properties_panel` cloned the selected `Object` vec and
recomputed `world_bbox()` + `world_mesh().signed_volume()`; `status_bar` called
`repair_summary()` → `world_watertight()` → `world_mesh()` + `diagnose()`;
`paint_headless_viewport` called `world_mesh()` per object; overlays/gizmo
computed `world_bbox()` per frame; and the viewport renderer hashed the full
scene digest every frame.

Fix: per-change `UiCache` (objects' cached bbox/colour/small display mesh,
selected bbox/volume/triangles text, repair summary, cached primary centre)
invalidated only by `sync_after_change` (every command/undo/redo/async
completion); viewport headless/overlays/gizmo/properties/status read the cache;
no per-frame scene/object/mesh clones; renderer rebuild key uses a cheap
incremented `scene_version`; transform fields refresh from the cache.
`last_boolean_ms` is now set on async completion (worker execution time), and
progress text is `Subtracting… {elapsed:.1} s` (also in `async_progress()`).

Independent harness (`tools/verify/ui_harness`, rebuilt release, same
`grid288` 995,328-tri fixture, real widgets):

```
--case async_boolean  passed=True
async_progress_state_visible  True  progress='Subtracting… 0.0 s'  busy_steps=60566
async_cancel_button_present   True
async_p95_step_ms_le_33       True  p95=0.451633 ms  samples=60566  max=294.756557 ms
async_result_strict_watertight True tris=995340 vol=23879872.0
async_result_volume_correct   True  expected=23879872.0
async_timing_recorded         True  app_last_boolean_ms=21263.282214  harness_total_ms=21610.230179
async_busy_finished           True
```

Before fix (tester Round 2): p95 599.0 ms, max 611.9 ms, 68 steps, ~38.8 s.
After fix: p95 0.452 ms (gate ≤33 ms), max 294.8 ms (single completion frame
rebuilding the cache), 60,566 samples, worker 21.26 s.

`--case workflow`: passed=True, **69/69 checks**; UI `scene_digest()` =
saved `.fettle` digest = headless `fettle run` digest `e345233e00e73299`;
undo-all 19 steps → empty digest `88201fb960ff6465`, redo-all 19 steps → final.
Exported STL/3MF strict; 3MF strict-OPC valid.

## Round 3 copy fixes (D9 + corrupt STL + progress)

- **D9 advisory-only repair:** thin plate (20×20×0.4 mm) `Modify ▸ Repair`:
  status `Checked "thin_plate" — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.`
  and report dialog `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.`
  (Close repeats the Result line). Clean control: no dialog, status
  `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`
  No `Already clean` / `Warning` in the advisory dialog.
- **Corrupt STL copy:** `Cannot read {path}: the file is not a valid STL (truncated or corrupt). Try re-downloading it or re-exporting it from your modeling tool.`
  — capital `STL`, no trailing `(unrecognized STL: …)` parser detail.
- **Async progress:** `Subtracting… {elapsed:.1} s` in status bar and
  `async_progress()`; `Cancel operation` present while busy; async completion
  sets `last_boolean_ms`.

## Engineer checks after fixes

- `cargo fmt --all --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass (0 warnings).
- `cargo test --workspace`: **96 passed, 0 failed** (73 prior + 23 app:
  `ui_basic` 4, `ui_dialogs` 9, `ui_flow` 5, `ui_picking` 4, `ui_workflow` 1;
  includes golden tests).
- `cargo xtask layers`: `OK — 10 core crate(s) checked, no UI dependencies`.
- `tools/verify/phase2_gate_runner.py scripts --cli target/release/fettle`:
  `scripts: 13/13 scripts OK; checks 289/289; negatives 10/10`.
- Fresh release bench (offline corpus, `--jobs 1 --reps 3 --e2e`):
  `VERDICT: PASS` — G1 310/310, G2 p50 1M 1635.2 ms / 2M 3425.0 ms / 5M
  8939.4 ms, G3 merge 30/30 subtract 30/30, G4 30/30 + 310/310 + 5/5, P1-B
  310/310; `check-bench-regression.py` → `RESULT: PASS`;
  `fettle-bench roundtrip` → 600/600 corpus + 10/10 3MF samples,
  max rel delta 5.40e-7.
