# Phase 3.2 — Round 4 (Final Sign-off): R1 closure

**Verified HEAD:** `2ff30eb` ("fix(phase3.2): include deep-repair notes in fettle run reports"), clean tree at start. Prior: `fb37159` untracked generated busy_grid160 STL; `3f771a0` Round-3 verdict. Evidence: `tools/verify/results/phase3-fix2/round4/`.

## R1 — **CLOSED**

`fettle run --json` (`fettle.run-report/1`) now carries per-command `extra_lines` when `Outcome.extra_lines` is non-empty (`crates/scene/src/script.rs:1555-1559`), covering the boolean deep-repair note; existing shape unchanged when empty.

- Fresh release repro (`tools/verify/results/phase3-fix2/round4/run_auto_deep.json`, import owlbear copy + base copy + boolean merge): **exit 0**, `schema="fettle.run-report/1"`, `status="ok"`, `commands_run=5`, `commands_total=5`, `errors=0`.
- cmd3 (boolean) keys: `['cmd','empty','extra_lines','index','inputs','object_ids','result','status']`; value **`extra_lines: ["Deep repair was used for owl."]`** — exact match to stdout line `Deep repair was used for owl.`.
- cmd1/cmd2 imports, cmd4 export, cmd5 save: **no `extra_lines` key** (`keys ['cmd','index','object_ids','result','status']`); existing fields unchanged; report parses as valid JSON.
- Export `merged_run.stl`: 84,300,684 B sha256 `7cb0f5ba838c3578fb9676f5abf936d4abb7b27858093e7feeeda8a0c33ee0e1` — byte-identical to Round-3/Round-2 CLI merge output (so 1,686,012 tris, watertight, volume 44,634.7607 mm³).
- `fettle combine --json` report `notes` unchanged: `["Deep repair was used for Owlbear_01_32mm.stl."]`, `stdout_has_note=true`, combined/watertight/1,686,012 tris/84,300,684 B; `cli_gate.json` **26/26 PASS** (deep `{rounds:2, watertight:true, elapsed_s:30.961}`, wall 40.99 s; non-converging long-sliver exit 1 `could_not_repair` honest).
- Serializer diff read: 5-line guarded insert (`if !out.extra_lines.is_empty()`), imported/other commands untouched; new regression `crates/cli/tests/run_report_notes.rs` passes (1/1).

## Final gates

| Item | Verdict |
|---|---|
| F1 Pan toggle | **PASS** (Round 3: `pan_invert_toggle` 9/9) |
| F2 M/R/S shortcuts | **PASS** (Round 3: `gizmo_shortcuts` 9/9) |
| F3 Live preview + single undo (+Escape cancel) | **PASS** (Round 3: `gizmo_live_preview` 8/8; D2 closed) |
| F4 Deep repair | **PASS** (Round 3 CLI `cli_gate` 26/26 + UI `deep_repair_offer` 3/3; Round 4 cli_gate 26/26 unchanged) |
| F5 Busy/progress | **PASS** (Round 3 `busy_indicator` 4/4, `async_boolean` 14/14, `stress` 11/11) |
| F6 Scale locks | **PASS** (Round 3 `scale_axis_locks` 8/8) |
| F7 Owlbear+base merge (CLI + `fettle run`/engine) | **PASS** (CLI combine + `fettle run` both succeed, 1,686,012 tris, exact note stdout + reports; R1 closed) |
| G0.1 | **PASS** (deep 2 rounds / 30.961 s, wall 40.99 s; merge exit 0 watertight) |
| G0.2 | **NOT NEEDED** (exact boolean passes) |

**Defects:** D1 **CLOSED** (`d360c37`, Round 3), D2 **CLOSED** (`aaeb7d0`, Round 3), R1 **CLOSED** (`2ff30eb`, this round). **D3** (harness-only note: two live kittest harnesses can swallow synthetic pointer drags; non-product) remains open, no product impact.

## Build / tests / checkers at `2ff30eb`

- `cargo build --workspace` exit 0; `cargo build --release --workspace` exit 0; `cargo test --workspace` exit 0 → **127 passed / 0 failed / 0 ignored** (126 + `run_report_notes` 1/1); `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0.
- License `73→74/74` (new test adds 1 SPDX file); checkers: docs **27/27**, CI **16 checks / 28 pins**, packaging **32 checks**, SPDX **74 rs files / 0 missing**.
- `phase3_fix2_gate.py` **PASS 26/26**; `phase3_fix2_robustness.py` **PASS 13/13**.

## Residuals (unchanged, by design)

- UI non-converging deep attempt covered by CLI long-sliver honest failure + UI partial-report/clean-control; synthetic sliver-box STL single-passes after f32 quantisation — convergence anchored by real owlbear + unit test `run_report_notes`/`boolean_cleanup`.
- D3 harness note (non-product).
- Generated big output (`merged_run.stl`, 84,300,684 B) kept only in scratch (`~/.hermes/cache/scratch/fettle-ui2-p32-gate/run_out4/`); repo saves JSON/stdout/hashes only.

**Final sign-off: Phase 3.2 gates F1–F7 PASS, G0.1 PASS, G0.2 not needed; D1/D2/R1 closed; D3 non-product note. Ready for coordinator report.**
