# Phase 3.2 — STATUS

**Baseline:** `9f2c37f` · **Charter:** `docs/phase3-fix2/CHARTER.md` · **Plan:** `docs/phase3-fix2/PLAN.md` · **Report:** `docs/phase3-fix2/PHASE3_2_REPORT.md` · **Verdict: AGENT-VERIFIED PASS** (F1–F7 PASS, G0.1 PASS, G0.2 not needed; D1/D2/R1 closed; D3 harness-only note open)

## Rulings

D1 pan inverted default + Preferences toggle · D2 M/R/S shortcuts · D3 live transform preview, one undo, Escape cancels (`Drag cancelled.`) · D4 Deep repair (iterative, ≤ 5 rounds / 600 s default; `--deep`; UI `Try deep repair (slower)`) · D5 busy/progress indicator · D6 Lock X/Y/Z checkboxes + gizmo honours + invalid-factor validation · D7 exact boolean after deep repair, shared cleanup, note `Deep repair was used for {name}.`, no voxel fallback.

## Phase 0 gates

| Gate | Status | Evidence |
|---|---|---|
| G0.1 deep-repair convergence on owlbear + exact merge | ✅ **PASS** (`83f545f`; re-verified R3 at `aaeb7d0`) | deep repair **2 rounds**, elapsed_s 24.88–27.53, wall 32.8–36 s, `repaired`, watertight true, 4/4/0; merge exit 0, 1,686,012 tris, watertight, 44,634.7607 mm³ (rel diff 7.8e-13), merged 84,300,684 B, note exact. `docs/phase3-fix2/evidence/`, `tools/verify/results/phase3-fix2/round3/cli_gate.json` |
| G0.2 voxel fallback | ✅ NOT NEEDED — exact boolean passed | — |

## Gates (final, independent)

| Gate | Verdict | Evidence |
|---|---|---|
| F1 pan toggle | ✅ PASS | `pan_invert_toggle` 9/9; `camera_nav` 26/26 |
| F2 M/R/S shortcuts | ✅ PASS | `gizmo_shortcuts` 9/9 |
| F3 live preview + single undo | ✅ PASS | `gizmo_live_preview` 8/8 (Escape: undo 1→1, selection kept, `Drag cancelled.`); `gizmo_drag` 2/2 |
| F4 deep repair | ✅ PASS | CLI gate 26/26; `deep_repair_offer` 3/3; honest non-converging fixture exit 1 |
| F5 busy/progress | ✅ PASS | `busy_indicator` 4/4; `async_boolean` 14/14; `stress` 11/11 |
| F6 scale locks | ✅ PASS | `scale_axis_locks` 8/8; invalid factors → `Scale factors must be positive numbers.` |
| F7 merge (CLI + `fettle run`/engine) | ✅ PASS | `fettle run` exit 0, 5 commands, 0 errors, byte-identical STL sha256 `7cb0f5ba…`, note stdout + report `extra_lines` (R1) |

**Suite:** 127 tests passed · fmt clean · clippy `-D warnings` exit 0 · SPDX 73/73 · docs 27/27 · CI 16/16 · packaging 32/32 · robustness 13/13 (0 unsafe; deep.rs 0/0/0) — verified at `aaeb7d0` (round 3) and `2ff30eb` (round 4).

## Defects closed in-round

| # | Sev | Found R2 (`d526411`) | Fix | Re-verified |
|---|---|---|---|---|
| D1 | P1 | `fettle run`/engine boolean non-watertight error, no deep note | `d360c37` shared `cleanup_boolean_output` | round 3: exit 0 + byte-identical merge |
| D2 | P2 | Escape cancel left undo 1→2, status `Selection cleared.` | `aaeb7d0` Escape consumed in gesture | round 3: 8/8 |
| R1 | P2/P3 | run-report entries missing deep note | `2ff30eb` per-command `extra_lines` | round 4: `["Deep repair was used for owl."]` |
| D3 | P3 | harness-only: two kittest Harnesses swallow drags | — (non-product note) | open, documented |

## Round history

| Round | Who | Outcome |
|---|---|---|
| R1 | engineer / researcher / UX / tester | G0.1 PASS + deep repair core (`83f545f`); research memo (`fe46b5b`); UX spec checks 41–47 (`81b08d4`); harness fix2 cases + baseline (`0bdb220`) |
| R2 | engineer | W1–W6 app wiring + deep-repair UI (`26fc669`, `1fc31eb`, `50e32c9`), 124 tests; UX sync (`2778b46`) |
| R2 | tester | verdict `0589306`: F1–F6 PASS, F7 PARTIAL (D1), D2; robustness 13/13; stale cases fixed |
| R3 | engineer | `d360c37` shared boolean cleanup; `aaeb7d0` Escape guard; 126 tests; UX `4b4a0bc` |
| R3 | tester | verdict `3f771a0`: F1–F7 PASS, D1/D2 CLOSED; residual R1 |
| R4 | engineer | `2ff30eb` run-report `extra_lines`; 127 tests |
| R4 | tester | sign-off `4a162c8` (`round4/VERDICT.md`): R1 CLOSED, F1–F7 PASS final; 127 tests, checkers all PASS |

## Baseline facts (recon 2026-12-17, for reference)

- `fettle repair` on Owlbear_01_32mm.stl (84,030,284 B, 1,680,604 tris): wall 15 s, exit 1, `could_not_repair`; single pass fills 25 holes (52 tris), removes 8 degenerate + 23 fin tris, splits 44 bowties → 19 boundary edges, 8 degenerate tris, 4 non-manifold edges, 19 bowtie vertices remained.
- `fettle combine owlbear base --op merge`: exit 1 at repair gate — boolean never ran. `large_creature.stl` 271,284 B, 5,424 tris, repairs clean.
- Gizmo drag bug: `apply_gizmo_drag` called only when pointer released; `Camera::pan` cursor-anchored; baseline 111 workspace tests; CI green on ubuntu/windows/bench/fuzz, macOS job cancelled by infra (retrigger via new push).

**Next:** owner re-test in the app, rebuild release artifacts, beta gate per `docs/phase4/BETA_PLAN.md`.
