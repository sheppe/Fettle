# Phase 3.5 — STATUS

**Baseline:** `6abf4c6` · **Charter:** `docs/phase3-fix5/CHARTER.md` · **Report:** `docs/phase3-fix5/PHASE3_5_REPORT.md` (pending)

## Bug (owner, 2026-12-21)

Invert-pan toggle appears to have no effect on RMB up/down camera motion.

## Hypotheses

H1 live-toggle bug (checkbox → runtime state) · H2 gesture mismatch (plain RMB = Orbit, invert is pan-only per D1) · H3 stale binary.

## Gates

| Gate | Status | Evidence |
|---|---|---|
| G1 live-toggle harness case (checkbox click → pan flips, no reload) | ⏳ pending | — |
| G2 root cause identified + quoted (H1/H2/H3) | ⏳ pending | — |
| G3 no regressions | ⏳ pending | — |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @software-engineer | live-toggle harness case through the real dialog; root-cause; fix if code bug | dispatched |
| 1 | @application-tester | independent verification + live-toggle case | dispatched |

## Key code facts

- Pan site `lib.rs` ~4617: `let dy = if self.invert_pan { -delta.y } else { delta.y };` — only `camera.pan(` call site.
- Checkbox ~5555 → `set_invert_pan` (~960) → sets `self.invert_pan` + persists.
- Fusion preset: RMB = Orbit (Shift+RMB = Pan); MMB drag = ZoomDrag (Shift+MMB = Pan). Plain RMB never pans in any preset.
- `pan_invert_toggle` harness case is reload-based (edits settings.json + reloads) — the live checkbox path was never harness-verified.
