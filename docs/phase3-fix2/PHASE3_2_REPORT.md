# Phase 3.2 — UI Feedback Round 2: Report

**Date:** 2026-12-17 · **Baseline:** `9f2c37f` (post-Phase 4) · **Charter:** `docs/phase3-fix2/CHARTER.md` · **Plan:** `PLAN.md` · **Independent verdict:** `tools/verify/results/phase3-fix2/round3/VERDICT.md` + `round4/VERDICT.md`

## Verdict

**AGENT-VERIFIED PASS** — gates F1–F7 and G0.1 all PASS on independently verified builds; G0.2 (voxel fallback) not needed; the two defects found in the first verification pass (D1, D2) and the residual report nit (R1) are fixed and re-verified. The only open item is D3, a harness-only note (two simultaneous kittest harnesses can swallow synthetic drags) — not a product defect. The human beta gate from Phase 4 remains owner-owned; release artifacts (tarball/AppImage/Flatpak) were not rebuilt in this round.

## What the owner reported → what shipped

| # | Owner issue | Ruling | Implementation |
|---|---|---|---|
| 1 | Up-down pan should be opposite, with toggle | **D1** | `Settings.invert_pan` default **true** (missing/corrupt → true silently); Preferences checkbox `Invert pan (up-down)` (applies immediately, persists); vertical pan negated at the single pan call site for every preset |
| 2 | Shortcuts for Move/Rotate/Scale | **D2** | Plain **M / R / S** → `Move mode.` / `Rotate mode.` / `Scale mode.`; inert while a text field is focused, while a dialog is open, while busy, or with modifiers; toolbar tooltips `Move — M`, `Rotate — R`, `Scale — S` |
| 3 | Visual feedback while transforming | **D3** | Live preview: gizmo drag begins an engine gesture, applies incremental Move/Rotate/Scale deltas every frame; release commits **exactly one undo step** and prints the original net wording; **Escape** cancels, restores the pose, keeps selection, leaves undo depth unchanged, status `Drag cancelled.` |
| 4 | Complex model won't finish repairing | **D4** | `deep_repair` (iterative diagnose → fix → re-diagnose, defaults 5 rounds / 600 s, deterministic, bounded, no unsafe) + `collapse_sliver_triangles` pass; CLI `--deep [--max-rounds N] [--max-time S]`; report `deep:{rounds,watertight,elapsed_s}` (omitted in normal mode); honest residuals; UI Repair report dialog offers `Try deep repair (slower)` and re-renders in place |
| 5 | Feedback on long operations | **D5** | Status-bar busy state (spinner + phase): `Importing… {pct}%` (determinate via chunked STL progress callback, every 4096 tris) or `Importing… {elapsed:.1} s`; `Repairing… {elapsed:.1} s`; `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`; >8 MB imports and repairs >50k tris (and all deep repairs) run on worker threads; existing boolean labels unchanged |
| 6 | Obvious X/Y/Z scale locks | **D6** | `Lock X` / `Lock Y` / `Lock Z` checkboxes beside the Scale fields (session-scoped); locked field disabled, factor 1.0; gizmo hides locked handles; new centre uniform handle scales only unlocked axes; subset status `Scaled "{name}" ({axes}) — factor {factor:.2}.`; invalid factors (NaN / 0 / negative / inf) rejected: `Scale factors must be positive numbers.` |
| 7 | Boolean merge failed | **D7** | `combine` auto-runs deep repair on non-watertight operands, note `Deep repair was used for {name}.`; shared bounded `fettle_repair::cleanup_boolean_output` cleans boolean results in CLI `combine`, `ops::booleans::finish` (engine booleans, `fettle run`, UI Combine), honest error kept if still non-watertight; `fettle run --json` report entries carry `extra_lines` |

## Gate evidence (independent, at verified HEADs)

| Gate | Verdict | Numbers |
|---|---|---|
| **G0.1** real-file convergence + merge | PASS | owlbear `repair --deep`: exit 0, `repaired`, watertight true, 4/4/0, `deep={rounds:2, watertight:true, elapsed_s:24.88}`, wall 32.8 s (≤ 600 s), output 84,030,284 B, volume 40,210.7767 mm³; `combine --op merge`: exit 0, 1,686,012 tris, watertight, volume 44,634.7607 mm³ (rel diff vs parts sum 7.8e-13), merged 84,300,684 B, note exact. Clean base `--deep`: 0.143 s no-op; non-converging synthetic long-sliver: exit 1, `could_not_repair`, remaining 3 — honest. |
| **F1** pan | PASS | `pan_invert_toggle` 9/9 (default `up_dot=-11.665`, unchecked `+11.665`, persist/reload, corrupt→true); `camera_nav` 26/26 |
| **F2** shortcuts | PASS | `gizmo_shortcuts` 9/9 |
| **F3** live preview | PASS | `gizmo_live_preview` 8/8 (pre-release centers `[3,0,10]`→`[7,0,10]`; release +1 undo; Ctrl+Z/redo; Rotate/Scale; Escape all 3 modes undo 1→1, selection kept, status `Drag cancelled.`); `gizmo_drag` 2/2 |
| **F4** deep repair | PASS | CLI 26/26 gate; UI `deep_repair_offer` 3/3; workspace unit tests incl. honest failure paths |
| **F5** progress | PASS | `busy_indicator` 4/4 (307,200-tri import `Importing… 0%..` → `Imported "busy_grid160" — 307,200 tris (stl).`; repair busy; `still_busy=false`); `async_boolean` 14/14; `stress` 11/11 |
| **F6** scale locks | PASS | `scale_axis_locks` 8/8 (exact subset wording, locked field/handle inert, unlock restores, invalid factors rejected with exact error, no scene change) |
| **F7** merge | PASS | CLI combine pass (above); `fettle run` repro exit 0, commands_run 5, errors 0, 1,686,012 tris, stdout `Deep repair was used for owl.`, exported STL byte-identical (sha256 `7cb0f5ba…`) to CLI combine; R1 closed: run-report cmd3 `extra_lines: ["Deep repair was used for owl."]` |

**Build/quality evidence (verified HEAD `aaeb7d0` → `2ff30eb`):** workspace tests 126 → **127 passed, 0 failed**; `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; SPDX 73/73; checkers docs 27/27, CI 16/16 (28 pins), packaging 32/32, SPDX 73/0; robustness script 13/13 (hostile flags → exit 2 usage errors in 0.001 s; absurd/truncated STL → clean exit 2; **0 unsafe blocks**; `deep.rs` raw unwrap/expect/panic 0/0/0).

## Defects found by independent verification and closed

| # | Severity | Defect | Fix | Re-verified |
|---|---|---|---|---|
| D1 | P1 (F7) | `fettle run`/engine boolean on owlbear+base exited 1 `boolean merge produced a mesh that is not strict watertight.`, no deep note — engine lacked CLI `combine`'s post-boolean sliver cleanup | `d360c37` shared `cleanup_boolean_output` in `booleans::finish` + CLI; honest error kept; regression `crates/scene/tests/boolean_cleanup.rs` | exit 0, byte-identical output, note present |
| D2 | P2 (F3) | Escape during live drag restored pose but left undo depth 1→2 and status `Selection cleared.` | `aaeb7d0` Escape consumed while gesture active → `cancel_gesture` (never pushes history), status `Drag cancelled.`; app regression test | undo 1→1, selection kept, status exact, non-drag Escape still clears selection |
| R1 | P2/P3 | `fettle run --json` command entries lacked the deep-repair note (stdout + combine report had it) | `2ff30eb` per-command `extra_lines` in `fettle.run-report/1` when non-empty; CLI test `run_report_notes.rs` | cmd3 `extra_lines` exact; combine report unchanged; 127 tests |

## Residuals (documented, non-blocking)

- **D3 (harness note, P3):** two simultaneous kittest `Harness` instances in one process can swallow synthetic pointer drags — test-infrastructure only.
- UI non-converging deep attempt is covered by CLI long-sliver + UI partial-report/clean-control tests, not a dedicated UI non-converging run.
- Synthetic sliver-box STL quantises on f32 and repairs in one pass; convergence-from-single-pass-failure is anchored by the real owlbear and engineer unit tests.
- Voxel/SDF fallback (G0.2) not built — exact boolean succeeds after deep repair (design ready in `research.md` if ever needed).
- Release artifacts (tarball/AppImage/Flatpak 0.1.0) were built before this round and do not include Phase 3.2 behaviour; rebuild at the next packaging pass. Version remains 0.1.0 with `CHANGELOG.md` [Unreleased] entries.

## Artifacts

- Evidence: `docs/phase3-fix2/evidence/` (G0.1 deep + merge reports), `tools/verify/results/phase3-fix2/{round1,round2,round3,round4}/` (gate checker JSON, robustness, harness cases, VERDICT.md).
- Spec/docs: `docs/phase3/ux.md` §9 + checks 41–47, `docs/user-guide.md`, `CHANGELOG.md`, `docs/releases/v1.0.0.md`, `docs/phase3-fix2/research.md`.
- Verification tooling: `tools/verify/ui_harness/src/fix2.rs` (7 cases + robustness), `tools/verify/phase3_fix2_gate.py`, `tools/verify/phase3_fix2_robustness.py`.
- Key commits: `eb79a74` charter · `83f545f` deep repair + CLI · `26fc669` gesture/repair/import hooks · `1fc31eb` app W1–W6 + deep offer · `50e32c9` centre handle + engine auto-deep · `d360c37` shared boolean cleanup · `aaeb7d0` Escape guard · `2ff30eb` run-report notes · `0bdb220`/`0589306`/`3f771a0`/`round4` tester · `81b08d4`/`2778b46`/`4b4a0bc` UX · `fe46b5b` research · coordinator docs `edfba2c`…`fb37159`.
