# Phase 3.5 — STATUS (final)

**Baseline:** `6abf4c6` · **Charter:** `docs/phase3-fix5/CHARTER.md` · **Report:** `PHASE3_5_REPORT.md` · **Verdict: RESOLVED (AGENT-VERIFIED)** — Round 1: toggle verified live (H2: plain RMB is orbit); Round 2: D8 implemented + verified (invert covers pan **and** orbit vertical; zoom unaffected)

## Bug (owner, 2026-12-21)

Invert-pan toggle appears to have no effect on RMB up/down camera motion.

## Hypotheses

H1 live-toggle bug (checkbox → runtime state) · H2 gesture mismatch (plain RMB = Orbit, invert is pan-only per D1) · H3 stale binary.

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 live-toggle harness case (checkbox click → pan flips, no reload) | ✅ PASS | engineer `crates/app/tests/phase35.rs` 3/3 (real Edit ▸ Preferences… dialog, checkbox clicked by label, Shift+RMB/Shift+MMB flip without reload); tester `fix5.rs live_pan_toggle` 12/12 (independent) |
| G2 root cause identified + quoted | ✅ **H2** — live toggle correct; **plain RMB = Orbit** (pitch), invert-pan is pan-only per D1 | orbit pitch delta −0.32 rad identical with toggle ON and OFF; pan up_dot −7.478 ↔ +7.478 across live toggles; Fusion/Blender/SolidWorks presets verified |
| G3 no regressions | ✅ PASS | 150 workspace tests, fmt/clippy clean, SPDX 76/76, docs 27/27, harness group all green |

## Verdict

**H2 confirmed (both agents independently): the invert-pan toggle works.** Live checkbox click flips Shift+RMB and Shift+MMB pan direction immediately (no reload); corrupt/missing settings fall back to inverted default; Blender/SolidWorks presets respect the toggle. Plain RMB drag is **Orbit** (yaw/pitch only, target fixed) and is intentionally unaffected by the pan-invert preference — matching the owner's report if they dragged plain RMB. Product decision (extend invert to orbit pitch vs. keep pan-only) goes to the owner.

## Rounds

| Round | Role | Outcome |
|---|---|---|
| 1 | @software-engineer | `a7ed8d2`: `crates/app/tests/phase35.rs` 3 tests (live checkbox click via real dialog, plain-RMB-orbit evidence, corrupt-settings fallback); **no app code changed** — no H1 bug found |
| 1 | @application-tester | `c96bfeb`: independent `fix5.rs live_pan_toggle` 12/12 + orbit evidence + preset coverage; agrees with engineer (no discrepancy) |

## Key code facts

- Pan site `lib.rs` ~4617: `let dy = if self.invert_pan { -delta.y } else { delta.y };` — only `camera.pan(` call site.
- Checkbox ~5555 → `set_invert_pan` (~960) → sets `self.invert_pan` + persists.
- Fusion preset: RMB = Orbit (Shift+RMB = Pan); MMB drag = ZoomDrag (Shift+MMB = Pan). Plain RMB never pans in any preset.
- `pan_invert_toggle` harness case is reload-based (edits settings.json + reloads) — the live checkbox path was never harness-verified.
