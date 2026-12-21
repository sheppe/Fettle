# Phase 3.5 — Invert Camera Motion Bug: Report

**Date:** 2026-12-21 · **Baseline:** `6abf4c6` (Phase 3.4 PASS) · **Charter:** `docs/phase3-fix5/CHARTER.md` · **Independent verdict:** `tools/verify/results/phase3-fix5/round2/FINDINGS.md` (commit `bb51a47`)

## Verdict

**RESOLVED (AGENT-VERIFIED).** Round 1 established the reported "toggle does nothing" was a gesture mismatch — the toggle worked, but only for **pan**, and the owner was dragging **plain RMB = orbit**. Round 2 implemented the owner's ruling **D8**: the single invert preference now flips the vertical direction of **both pan and orbit**. Independently verified: orbit pitch flips live through the real Preferences checkbox, pan behaviour unchanged, zoom unaffected, all presets covered, 151 workspace tests, no defects.

## Investigation (Round 1, commits `a7ed8d2` + `c96bfeb`)

- Hypotheses: H1 live-toggle bug · H2 gesture mismatch · H3 stale binary.
- **H1 refuted:** a harness case driving the real Edit ▸ Preferences… dialog and clicking the `Invert pan (up-down)` checkbox by label showed Shift+RMB and Shift+MMB pan directions flipping immediately (up_dot −7.478 ↔ +7.478 ↔ −7.478), no reload, settings persisting.
- **H2 confirmed:** plain RMB drag in Fusion is **Orbit** (`resolve_nav(Fusion360, Secondary, plain) == Orbit`); its vertical response (pitch) never read `invert_pan`, so the toggle correctly did nothing for it — matching the owner's experience (owner confirmed plain RMB).
- No app code changed in Round 1; the gap closed was that the previous harness case was reload-based, never live-toggle.

## Owner decision (D8)

> The single invert preference flips **"whichever is the up/down plane as I move the mouse up and down"** — i.e. vertical direction of **both pan and orbit**. Zoom unaffected. Default stays on. Settings key `invert_pan` unchanged.

## Implementation (Round 2)

| Item | Change | Evidence |
|---|---|---|
| Orbit inversion (`e478dc7`) | `NavAction::Orbit` now applies the same vertical negation as Pan (`dy = if self.invert_pan { -delta.y } else { delta.y }; camera.orbit(dx, dy)`); ZoomDrag/wheel untouched | tester: plain RMB vertical drag pitch **0.42 → 0.74 (Δ +0.320 rad)** with toggle ON, flips to **−0.320** live OFF, back ON **+0.3199**; Δyaw 0, target [0,0,10] fixed, distance 160 fixed |
| Label (`e478dc7` + `904b785`) | Checkbox now `Invert vertical camera motion (pan & orbit)` (UX §12, check 57; old label superseded; settings key `invert_pan` unchanged) | label audit: exact match in code `lib.rs:5560` vs ux.md §12; old label absent from the dialog |
| Zoom unaffected | New test `mmb_drag_zoom_ratio_unaffected_by_invert_toggle` | wheel Δdistance −0.7184 identical ON/OFF; MMB-drag zoom Δdistance +2.4072 identical ON/OFF; yaw/pitch unchanged |
| Pan unchanged | Shift+RMB/Shift+MMB still flip (−7.478 ↔ +7.478); Blender Shift+MMB and SolidWorks Ctrl+MMB flip (−5.6085 ↔ +5.6085) | tester `live_pan_toggle` 13/13; `pan_invert_toggle` 9/9 (updated to new label) |

**Regression at HEAD `904b785`:** workspace **151 passed / 0 failed**; fmt clean; clippy `-D warnings` exit 0; SPDX 76/76; docs 27/27; harness group all green (`workflow` 69/69, `camera_nav` 26/26, `nav_presets` 19/19, `live_invert_orbit` 9/9, `live_pan_toggle` 13/13, `pan_invert_toggle` 9/9, plus fix2/fix3/fix4 groups).

## Defects found in-round

None in code. One non-blocking doc nit: UX check 57's illustrative example numbers (0.42 + 0.56 = 0.98 rad) differ from the measured 40 px-drag values (0.42 → 0.74, +0.32 rad); the rule and sign are correct — example to be aligned in a future docs pass.

## Residuals

- Native Wayland drops unchanged (platform limitation, see Phase 3.4 report).
- Release artifacts (tarball/AppImage/Flatpak) still not rebuilt since Phase 3.2; version 0.1.0 with `CHANGELOG.md` [Unreleased] entries.
- "Open With" `%f` association and simplify/decimate remain open follow-ups from earlier rounds.

## Artifacts

- Tests: `crates/app/tests/phase35.rs` (engineer, 4 tests), `tools/verify/ui_harness/src/fix5.rs` (tester: `live_pan_toggle` 13/13, `live_invert_orbit` 9/9), `fix2.rs pan_invert_toggle` updated.
- Findings: `tools/verify/results/phase3-fix5/round1/FINDINGS.md`, `round2/FINDINGS.md`.
- Docs: `docs/phase3/ux.md` §12 + check 57 (D1 marked extended), user-guide navigation section, CHANGELOG, README, release notes.
- Commits: `edd31fb` charter · `a7ed8d2` R1 investigation (engineer) · `c96bfeb` R1 findings (tester) · `e478dc7` D8 implementation · `904b785` D8 copy · `bb51a47` R2 verdict.
