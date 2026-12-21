# Phase 3.5 — Round 2 Findings: D8 invert covers orbit pitch

**Verified HEAD:** `904b785` (code `e478dc7` invert preference covers orbit pitch; UX `904b785` extends copy/check 57; engineer `crates/app/tests/phase35.rs` extended to 4 tests). Independent harness: `tools/verify/ui_harness/src/fix5.rs` `live_invert_orbit` **9/9 PASS**, updated `live_pan_toggle` **13/13 PASS**, updated `pan_invert_toggle` **9/9 PASS**. Evidence: `tools/verify/results/phase3-fix5/round2/`.

## D8 verdict: PASS

`NavAction::Orbit` now applies the single preference:
```rust
let dy = if self.invert_pan { -delta.y } else { delta.y };
self.camera.orbit(delta.x, dy);
```
(`crates/app/src/lib.rs:4613-4618`; `Pan` unchanged at `4621-4625`; checkbox label at `lib.rs:5560`).

### Orbit flip evidence — plain RMB vertical drag `(0, +40 px)`, Fusion 360, live toggle (no reload)

| State | pitch before → after | Δ pitch | Δ yaw | Δ target norm | Δ distance |
|---|---|---|---|---|---|
| Default **ON** (inverted) | `0.41999999 → 0.74000007` | **+0.3200000823 rad** | 0.0 | 0.0 | 0.0 |
| Live checkbox **OFF** (natural grab) | `0.74000007 → 0.41999999` | **−0.3200000823 rad** | 0.0 | 0.0 | 0.0 |
| Re-toggle **ON** | — | **+0.3199999928 rad** | 0.0 | 0.0 | 0.0 |

- Pitch signs are exact opposites; target stays `[0.0, 0.0, 10.0]`, distance stays `160.0`, yaw unchanged (orbit invariants preserved).
- Horizontal-only plain RMB orbit `(+40, 0 px)`: Δ yaw **−0.3199997544 rad** both with toggle ON and OFF (identical sign/magnitude), Δ pitch **0.0**, target fixed — horizontal yaw unaffected.
- Persistence/relaunch: live OFF writes `"invert_pan": false`; fresh harness on same settings shows checkbox unchecked and Δ pitch **−0.3199999928**; live re-toggle ON gives **+0.3199999928**.
- Blender (plain MMB orbit): Δ pitch **+0.3200000823** ON → **−0.3200000823** OFF (live click). SolidWorks (plain MMB orbit): same **+0.3200000823 → −0.3200000823**.
- Pan still flips (updated `live_pan_toggle` 13/13, new label): Fusion Shift+RMB up_dot **−7.478041 → +7.478043 → −7.478044**; Shift+MMB **−7.478045 → +7.478044 → −7.478044**; Blender Shift+MMB **−5.608531 → +5.608533**; SolidWorks Ctrl+MMB **−5.608531 → +5.608533**; missing/corrupt settings fall back to **−7.478041** (inverted default).
- Zoom unaffected (fresh harnesses `invert_pan=true` vs `false`): wheel zoom at fixed off-centre point Δ distance **−0.7183837891** both, target shift **0.1520164162** both; MMB-drag zoom Δ distance **+2.4071655273** both, target shift **0.2212251425** both (identical to float precision).

### Label / copy audit (UX §11/§12 + check 41/57)

- Preferences checkbox exact label **`Invert vertical camera motion (pan & orbit)`** present; old label **`Invert pan (up-down)`** absent from UI (AccessKit check `old_label_absent=true`); default checked `true`; `Applies immediately.` present; checkbox rect `[380.0, 410.0, 642.375, 430.0]` above note rect `[380.0, 433.0, 500.15625, 448.0]` → same row position (below preset hint, above note).
- Code string `lib.rs:5560` matches UX §12 normative label exactly; `docs/phase3/ux.md` check 41/57 updated; check_docs **27/27**.
- Non-blocking doc nit: UX check 57's illustrative pitch example says `≈ 0.42 + 0.56 = 0.98 rad` for `(0, +40) px`; measured pitch delta for our 40 px vertical drag is **+0.32 rad** (`0.42 → 0.74`) — sign/qualitative rule is correct; suggest correcting the illustrative 0.56/0.98 numbers for precision.

## Regression suite (HEAD `904b785`)

- `cargo test --workspace`: **151 passed / 0 failed / 0 ignored** (150 + new phase35 orbit/zoom test; engineer phase35 4 passed); fmt exit 0; clippy `-D warnings` exit 0; license **76/76**; SPDX **76 rs files / 0 missing**; check_docs **27/27**.
- Harness group all green (`round2/group/summary.txt`): pan_invert_toggle 9/9 (updated to new label), live_pan_toggle 13/13, live_invert_orbit 9/9, workflow 69/69, camera_nav 26/26, nav_presets 19/19, gizmo_drag 2/2, gizmo_numeric 7/7, gizmo_shortcuts 9/9, gizmo_live_preview 8/8, undo_redo 8/8, picking 6/6, busy_indicator 4/4, deep_repair_offer 3/3, fix2_robustness 4/4, scale_axis_locks 9/9, uniform_scale_link 9/9, scale_gizmo_linked_centre_only 4/4, large_mesh_drag_perf 5/5, drag_drop_import 3/3, drag_drop_overlay 5/5, drag_drop_project_open 6/6, drag_drop_unsupported 4/4, drag_drop_probes 3/3.

## Defects

**None** in D8 scope at `904b785`. (Only doc nit above: UX check 57 illustrative pitch 0.98 vs measured 0.74 for 40 px.)

## Residuals

- Physical mouse/XWayland owner confirmation of the new orbit behavior remains human-owned (harness reproduces nav-drag path and real Preferences widgets).
- Settings key stays `invert_pan` by design (backward compatible); no migration needed.
- Harness drag helper includes 12 px horizontal pre-move to cross drag threshold; vertical-only delta after threshold is 40 px, giving 0.32 rad pitch at current orbit sensitivity.

## Artifacts

`tools/verify/results/phase3-fix5/round2/{FINDINGS.md,cases/live_invert_orbit.json,cases/live_pan_toggle.json,cases/*.stdout,group/summary.txt,group/*.json,workspace_tests.log,phase35_tests.log,harness_build.log,fmt.log,clippy.log,license.log,check_{docs,spdx}.{json,log}}`; source `tools/verify/ui_harness/src/{fix5.rs,fix2.rs,scenarios.rs,lib.rs}`.
