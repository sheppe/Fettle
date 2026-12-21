# Phase 3.5 — TEAM LOG

## Kickoff — 2026-12-21

- Owner: invert-pan toggle appears to have no effect on RMB up/down camera motion ("whether I have that toggled on or off the behavior remains the same").
- Coordinator recon: single `camera.pan` call site applies `self.invert_pan` correctly; checkbox calls `set_invert_pan` correctly; Fusion preset binds Shift+RMB/Shift+MMB → Pan, **plain RMB → Orbit** (invert is pan-only per D1). Existing `pan_invert_toggle` harness case is reload-based — the live checkbox path was never verified.
- Hypotheses: H1 live-toggle bug · H2 gesture mismatch (owner dragging plain RMB = orbit) · H3 stale binary.
- Owner asked the clarifying question (which gesture) in parallel; team dispatched to resolve empirically.

## Round 1 — results (2026-12-21)

### Verdict: **H2** — the invert-pan toggle works; plain RMB is Orbit, not pan

### @software-engineer → DONE — commit `a7ed8d2` (`crates/app/tests/phase35.rs`, 3 tests; **no app code changed**)
- **Live checkbox → pan verified without reload:** drives the real Edit ▸ Preferences… dialog, clicks the `Invert pan (up-down)` checkbox by label, closes via Close, pans: default ON → Shift+RMB/Shift+MMB up_dot **−7.478041/−7.478043**; live click OFF → **+7.478044/+7.478041**; re-check → back to −7.478. Settings round-trip + corrupt/missing fallbacks verified.
- **Plain RMB = Orbit:** `resolve_nav(Fusion360, Secondary, plain) == Orbit`; vertical RMB drag → `pitch_delta −0.240000`, target/distance/yaw unchanged, **identical with toggle ON and OFF** (orbit never reads `invert_pan`).
- No H1 bug exists; H3 moot (owner sees the checkbox → post-3.2 build).

### @application-tester → DONE — commit `c96bfeb` (independent, agrees; no discrepancy)
- `fix5.rs live_pan_toggle` **12/12**: same live-flip numbers (−7.478 ↔ +7.478), dialog behaviour (`Applies immediately.`, Close closes, settings writes `invert_pan: false`), corrupt/missing fallbacks, **Blender Shift+MMB** and **SolidWorks Ctrl+MMB** also flip live (−5.6085 ↔ +5.6085).
- Orbit evidence at toggle ON/OFF: `d_pitch −0.3200000226` vs `−0.3200000525` rad, `d_yaw 0`, `target_delta_norm 0` — unaffected, as designed (D1 pan-only).
- Regression at HEAD `a7ed8d2`: **150 tests** passed, fmt/clippy clean, SPDX 76/76, docs 27/27, harness group all green.

### Coordinator → owner decision required
- The toggle works for **pan** gestures (Shift+RMB / Shift+MMB in Fusion; Shift+MMB Blender; Ctrl+MMB SolidWorks). Plain RMB drag is **orbit** and is intentionally not affected by the pan-invert preference. Owner decides: keep pan-only (current) or extend the invert preference to orbit pitch (behaviour change needs owner approval).
