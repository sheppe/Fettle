# Phase 3.5 — Round 1 Findings: invert-pan toggle investigation

**Verified HEAD:** `a7ed8d2` (baseline `6abf4c6`; docs `edd31fb`; engineer added `crates/app/tests/phase35.rs` only — no product code change). Independent live-toggle harness: `tools/verify/ui_harness/src/fix5.rs` case `live_pan_toggle` (**12/12 checks PASS**). Evidence: `tools/verify/results/phase3-fix5/round1/`.

## Verdict: evidence supports **H2 — gesture mismatch**, not H1

The `Invert pan (up-down)` toggle works live through the real Preferences dialog. Plain RMB vertical drag is **Orbit**, not pan, and its vertical (pitch) response is unaffected by the toggle — exactly what the owner describes if dragging plain RMB in the Fusion default.

### H1 refuted — live checkbox → pan flips immediately (no reload)

Preferences opened through real menu widgets (`Edit` → `Preferences…`), checkbox `Invert pan (up-down)` clicked by AccessKit label, closed through `Close`; same process, no reload.

| Gesture (Fusion 360, drag dy=+40 px) | Toggle ON (default, `invert_pan=true`) | Toggle OFF (live click) | Re-toggle ON (live click) |
|---|---|---|---|
| **Shift+RMB** pan, target Δ · camera-up | **−7.478041** (right 0.0) | **+7.478044** (right −5.7e-7) | **−7.478046** |
| **Shift+MMB** pan, target Δ · camera-up | **−7.478045** (right −1.2e-7) | **+7.478045** (right +5.7e-7) | **−7.478045** |

- Checkbox default checked `true`; after one click `checked_after=false`, dialog stays open with `Applies immediately.`, then `Close` closes (`dialog_state=None`); persisted file: `{\n  "navigation_preset": "fusion",\n  "invert_pan": false\n}`.
- Missing settings → pan up_dot **−7.478041** (inverted default). Corrupt settings `{ not json`, `{"invert_pan":"garbage"}`, `{"invert_pan":123}` → all up_dot **−7.478041** (silent inverted fallback).
- Mechanism check: `NavAction::Pan` at `crates/app/src/lib.rs:4617-4621` reads the same `self.invert_pan` that `set_invert_pan` (`lib.rs:960`) writes from the checkbox (`lib.rs:5556-5557`); no split state/copy found. `self.camera.pan` remains the only pan call site.

### H2 evidence — plain RMB is Orbit and toggle-independent

Plain **RMB** drag (no modifiers, Fusion default) with vertical dy=+40 px:
- Toggle ON: **d_pitch = −0.3200000226 rad** (−18.34°), d_yaw = 0.0, **target_delta_norm = 0.0** (target `[0.11884, −7.57029, −3.65624]` unchanged).
- Toggle OFF (live click): **d_pitch = −0.3200000525 rad**, d_yaw = 0.0, **target_delta_norm = 0.0** (target `[−4.35666, −9.09701, 11.22513]` unchanged).
- Same sign and magnitude within 3e-8 rad; pitch limits/starting pitch differ only because the pan drags moved the target/pitch state between samples; vertical orbit direction is identical.
- `NavAction::Orbit` at `lib.rs:4613-4615` calls `self.camera.orbit(delta.x, delta.y)` without consulting `invert_pan`; per D1 invert is pan-only.

### Preset coverage (live toggle)

| Preset (settings file) | Gesture | Toggle ON up_dot | Toggle OFF up_dot | Result |
|---|---|---|---|---|
| Blender | **Shift+MMB** | **−5.608531** | **+5.608533** | PASS (live click off, closed) |
| SolidWorks | **Ctrl+MMB** | **−5.608531** | **+5.608533** | PASS (live click off, closed) |

### H3 — cannot be confirmed without owner's build

Owner sees the checkbox, which only exists since Phase 3.2; pre-3.2 AppImage/Flatpak lack it entirely. If the owner is on an older source build or pre-3.2 package, H3 (stale binary) remains possible, but the reported symptom is fully explained by H2 on current HEAD. Ask owner for exact binary/version/commit (`fettle-app --version`, source vs AppImage/Flatpak); if current build and they see unchanged behavior on **plain RMB**, H2 is the cause.

## Engineer-equivalent tests

`cargo test -p fettle-app --test phase35` → **3 passed / 0 failed** (`live_checkbox_click_flips_both_shift_pan_gestures_without_reload`, `plain_rmb_is_orbit_in_fusion_and_unaffected_by_invert_preference`, `corrupt_or_missing_settings_fallback_to_inverted_default`). Independent `live_pan_toggle` agrees with engineer's result; no discrepancy between tester and engineer cases.

## Regression suite (HEAD `a7ed8d2`)

- `cargo test --workspace`: **150 passed / 0 failed / 0 ignored** (147 baseline + 3 phase35); fmt exit 0; clippy `-D warnings` exit 0; license **76/76**; SPDX **76 rs files / 0 missing**; check_docs **27/27**.
- Harness group all green (`round1/group/summary.txt`): workflow 69/69, camera_nav 26/26, nav_presets 19/19, pan_invert_toggle 9/9, gizmo_drag 2/2, gizmo_numeric 7/7, gizmo_shortcuts 9/9, gizmo_live_preview 8/8, undo_redo 8/8, picking 6/6, busy_indicator 4/4, deep_repair_offer 3/3, fix2_robustness 4/4, scale_axis_locks 9/9, uniform_scale_link 9/9, scale_gizmo_linked_centre_only 4/4, large_mesh_drag_perf 5/5, drag_drop_import 3/3, drag_drop_overlay 5/5, drag_drop_project_open 6/6, drag_drop_unsupported 4/4, drag_drop_probes 3/3.

## Defects

**None** in product code at `a7ed8d2` for the invert-pan toggle path. No code change is justified under D1; the expectation gap is a product decision.

## Recommendation for owner decision (H2)

1. Ask owner to confirm the exact gesture: in Fusion 360 preset, **plain RMB = Orbit**; pan is **Shift+RMB** or **Shift+MMB**. The toggle only affects Pan.
2. Product choices (coordinator/owner, not unilateral):
   - clarify the toggle scope/label (e.g. “Invert pan (Shift+drag / Shift+MMB)”) and/or tooltip/help copy; or
   - add a separate preference for orbit pitch inversion (e.g. “Invert orbit (up-down)”) if owner wants RMB vertical motion reversible too; or
   - re-map Fusion default vertical RMB behavior if owner intended RMB=Pan (would violate current D1 and existing preset contract/tests).
3. Confirm owner build (H3) to rule out stale binary.

## Residuals

- H3 (owner binary/version) cannot be resolved from repo alone; owner/coordinator must report `fettle-app --version` and install source.
- Harness drives synthetic pointer events through AccessKit/egui, not a physical mouse; it reproduces the exact `lib.rs` nav-drag path and widget clicks.
- `live_pan_toggle` uses `settings.json` seeded preset for Blender/SolidWorks; preset switching through the Preferences preset combo is covered by `nav_presets` 19/19 and engineer's `phase35` tests.
