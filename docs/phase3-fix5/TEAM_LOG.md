# Phase 3.5 — TEAM LOG

## Kickoff — 2026-12-21

- Owner: invert-pan toggle appears to have no effect on RMB up/down camera motion ("whether I have that toggled on or off the behavior remains the same").
- Coordinator recon: single `camera.pan` call site applies `self.invert_pan` correctly; checkbox calls `set_invert_pan` correctly; Fusion preset binds Shift+RMB/Shift+MMB → Pan, **plain RMB → Orbit** (invert is pan-only per D1). Existing `pan_invert_toggle` harness case is reload-based — the live checkbox path was never verified.
- Hypotheses: H1 live-toggle bug · H2 gesture mismatch (owner dragging plain RMB = orbit) · H3 stale binary.
- Owner asked the clarifying question (which gesture) in parallel; team dispatched to resolve empirically.
