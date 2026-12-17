# Phase 3.2 — UI Feedback Round 2: Final Verification Verdict (Round 3)

**Verifier:** @application-tester · **Verified HEAD:** `aaeb7d0` (`d360c37` shared boolean cleanup + `aaeb7d0` Escape gesture guard; clean working tree before build). **Round-2 verdict:** `tools/verify/results/phase3-fix2/round2/VERDICT.md` (D1 P1, D2 P2 open at `d526411`). Evidence: `tools/verify/results/phase3-fix2/round3/`.

## Final gate table

| Gate | Verdict | Quoted evidence |
|---|---|---|
| **G0.1** Deep-repair convergence + exact merge | **PASS** | `cli_gate.json` 26/26: owlbear deep repair exit 0, `status=repaired`, watertight true, issues 4/4/0, `deep={rounds:2, watertight:true, elapsed_s:24.88}`, wall **32.768 s** (≤600), out 84,030,284 B, volume 40,210.7767 mm³; combine merge exit 0, `status=combined`, watertight true, triangles **1,686,012**, volume **44,634.7607 mm³** vs parts sum 44,634.7607 (rel diff **7.8e-13**), merged 84,300,684 B, notes + stdout exact `Deep repair was used for Owlbear_01_32mm.stl.`, no voxel sentence. |
| **G0.2** Voxel fallback | **NOT NEEDED** | Exact boolean passes after deep repair (above); no fallback sentence emitted. |
| **F1** Pan toggle | **PASS** | `pan_invert_toggle` **9/9**: default checked, Shift+MMB/RMB `up_dot=-11.665` (negative up), uncheck → `"invert_pan": false`, `up_dot=+11.665`, reload/persist, corrupt/missing fall back true silently. |
| **F2** M/R/S shortcuts | **PASS** | `gizmo_shortcuts` **9/9**: exact tooltips/statuses, focusing `Position X (mm)` + typing `s` leaves `Move mode.`, dialog guard, Ctrl+S saves. |
| **F3** Live preview + single undo | **PASS** | `gizmo_live_preview` **8/8**: pre-release centers `[3,0,10]`/`[7,0,10]`, release +1 undo, Ctrl+Z restores/redo restores, Rotate/Scale live+undo pass; **Escape cancel Move/Rotate/Scale**: `changed_before_escape=true`, `restored=true`, `center_restored=true`, selection `[1]→[1]`, `undo_before=1 → undo_after=1`, status exactly **`Drag cancelled.`**; `f43_escape_cancel_no_spurious_undo_step` PASS. `fix2_robustness` **4/4** incl. Escape without drag still clears selection (`[1]→[]`, `Selection cleared.`). |
| **F4** Deep repair | **PASS** | `cli_gate` clean base `--deep` 0.143 s (`clean`, issues 0, `deep={rounds:1, watertight:true, elapsed_s:0.073}`); non-converging long-sliver exit **1**, `could_not_repair`, watertight false, remaining 3, deep `{rounds:2, watertight:false}`, no "Already clean"/panic; UI `deep_repair_offer` **3/3** (offer/busy/in-place/clean control). |
| **F5** Busy/progress | **PASS** | `busy_indicator` **4/4** (307,200-tri 15,360,084 B import `Importing… 0%..` → `Imported "busy_grid160" — 307,200 tris (stl).`; repair `Repairing… 0.0–0.6 s` → `Result: Already clean…`, `still_busy=false`); `async_boolean` **14/14**; `stress` **11/11** (round 2); `workflow` **69/69**. |
| **F6** Scale locks | **PASS** | `scale_axis_locks` **8/8**: lock Y disables field/typing inert; X drag `Scaled "Box 1" (x) — factor 1.48.`, Y handle inert; unlock → `Scaled "Box 1" (y) — factor 1.24.`; session-scoped; NaN/0/−1/−2.5/inf exact `Scale factors must be positive numbers.` no scene change. |
| **F7** Owlbear+base merge (CLI + `fettle run`/engine) | **PASS** (residual report nit R1) | CLI `combine` PASS (G0.1). **`fettle run` repro now PASS**: exit **0**, `status="ok"`, `commands_run=5`, `errors=0`; cmd3 `Boolean: Merge (2 operands) — "owl" + "base" → "owl" (1 object, 1,686,012 tris).`; stdout has `Deep repair was used for owl.`; exported `merged_run.stl` 84,300,684 B sha256 `7cb0f5ba838c3578f…` **byte-identical** to CLI `combine` output (so volume 44,634.7607 mm³ / watertight); no error. **R1 (nit):** `fettle.run-report/1` command entries omit `extra_lines`/`notes` (`note_in_report=False`, cmd3 keys `cmd, empty, index, inputs, object_ids, result, status`), while stdout and `fettle combine --json` report `notes` have the exact copy. |

## Round-2 defects re-verified

| Defect | Status | Evidence |
|---|---|---|
| **D1 (P1) — `fettle run`/engine boolean failed on owlbear+base, no deep note** | **CLOSED (core)**; residual nit R1 | Fresh release at `aaeb7d0`: `run_auto_deep.json` script import owlbear copy + base copy + boolean merge → exit 0, boolean ok, 1,686,012 tris, `Deep repair was used for owl.` in stdout, exported 84,300,684 B sha256 `7cb0f5ba838c3578fb9676f5abf936d4abb7b27858093e7feeeda8a0c33ee0e1` == CLI combine merged STL; `cli_gate.json` 26/26 PASS. Regression test `crates/scene/tests/boolean_cleanup.rs` passes (1/1). Code spot-check: `crates/repair/src/lib.rs:257 cleanup_boolean_output` uses deep repair defaults **5 rounds / 600 s**, no progress output, no RNG; `crates/ops/src/booleans.rs:45 finish` applies cleanup when non-watertight and still returns `OpError` `"{what} produced a mesh that is not strict watertight"` if cleanup fails; `crates/cli/src/main.rs:1340` and `ops::booleans::finish` share the helper; no unsafe; bounded/no-progress guards inside deep repair prevent infinite loop; non-converging CLI fixture still exits 1 honestly. |
| **D2 (P2) — Escape during live drag added undo step + `Selection cleared.`** | **CLOSED** | `crates/app/src/lib.rs:2697` guard `if keys.contains(&Key::Escape) && (self.gizmo_drag.is_some() || self.engine.gesture_active()) { cancel_gesture; sync; set_status("Drag cancelled."); return; }` before dialog/selection handling; `gizmo_live_preview` **8/8**: Move/Rotate/Scale each `undo_before=1, undo_after=1, undo_depth_unchanged=true`, `sel_before=[1], sel_after=[1]`, `restored=true`, status exact `Drag cancelled.`; non-drag Escape still clears selection (`fix2_robustness` 4/4). Engineer test `escape_cancels_live_gizmo_drag_without_undo_or_selection_change` passes (`phase32` 5/5). |
| **D3 (P3, harness note only)** | Open (non-product) | Two simultaneous kittest `Harness` instances can swallow synthetic pointer drags; escape sub-tests drop the main harness before fresh ones. Not a product defect; documented for future harness work. |

## Build / suite / checker evidence (HEAD `aaeb7d0`, clean tree)

- `git status --short` clean before builds; `HEAD=aaeb7d0`.
- `cargo build --workspace` exit 0; `cargo build --release --workspace` exit 0.
- `cargo test --workspace` exit 0: **126 passed / 0 failed / 0 ignored** (124 + boolean_cleanup + escape regression); `fettle-scene boolean_cleanup` 1/1; `fettle-app phase32` 5/5.
- `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `scripts/check-license-headers.py` **73/73**; Phase 4 checkers: docs **27/27**, CI **16 checks / 28 pins**, packaging **32 checks**, SPDX **73 rs files / 0 missing**.
- Key UI harness (round3/cases/summary.txt): `gizmo_live_preview 8/8`, `combine_enable 10/10`, `async_boolean 14/14`, `undo_redo 8/8`, `gizmo_drag 2/2`, `workflow 69/69`, `scale_axis_locks 8/8`, `pan_invert_toggle 9/9`, `gizmo_shortcuts 9/9`, `busy_indicator 4/4`, `deep_repair_offer 3/3`, `fix2_robustness 4/4`.
- CLI gate `cli_gate.json`: **PASS 26/26**. Robustness `robustness.json`: **PASS 13/13** (hostile flags exit 2 exact errors 0.001 s; absurd/truncated STL exit 2 clean; unsafe blocks 0; deep.rs raw unwrap/expect/panic 0/0/0).

## Remaining nits / residuals

- **R1 (P2/P3, report schema):** `fettle run --json` (`fettle.run-report/1`) does not include boolean extra lines/notes per command; stdout has exact `Deep repair was used for owl.`, and `fettle combine --json` report `notes` has exact `Deep repair was used for Owlbear_01_32mm.stl.`. Optional: add `extra_lines` or `notes` to run-report command entries for machine-readable parity with ux.md D7.
- D3 harness note above (non-product).
- UI non-converging deep-repair honesty still covered by CLI long-sliver + UI partial-report/clean-control tests, not a dedicated UI non-converging run.
- Synthetic sliver-box STL quantises on binary/ASCII f32 and repairs in one pass; convergence from single-pass failure is anchored by real owlbear + engineer unit test.

## Artifacts

- `tools/verify/results/phase3-fix2/round3/VERDICT.md` (this file), `cli_gate.{json,log}`, `robustness.{json,log}`, `workspace_tests.log`, `build_debug.log`, `build_release.log`, `fmt.log`, `clippy.log`, `license.log`, `boolean_cleanup_test.log`, `phase32_app_test.log`, `check_{docs,ci,packaging,spdx}.{json,log}`, `run_auto_deep.{json,stdout,stderr}`, `run_auto_deep_report.json`, `run_outputs.sha256`, `cases/*.{json,stdout}`, `cases/summary.txt`.
- Big outputs kept in scratch only: `~/.hermes/cache/scratch/fettle-ui2-p32-gate/{run_out3/merged_run.stl,run_out3/merged_run.fettle,owlbear_deep_fixed.stl,owlbear_base_merged.stl}`.
- Tester commit: `tools/verify/**` only (Round-2 files remain history).
