# Phase 3.8 (phase3-fix7) — TEAM_LOG

## Kickoff (2026-12-24)

- **Owner report:** deep repair fails on `Owlbear_Cub_01_32mm.stl`; asks if it is an arbitrary timeout; wants the app to repair anything; cancel must be available and clear.
- **Coordinator reproduction** (release CLI at `50f53db`; scratch copy `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl`, 1,599,871 tris):
  - normal repair 35.5 s → partially_repaired, 5 boundary edges / 25 non-manifold edges / 17 duplicate faces left, kernel rejected;
  - deep repair **4 rounds, 79.991 s, watertight false**, exit 1 → 3 non-manifold edges (blocking), 15 duplicate faces, 5 inside-out shells; boundary_edges 0; kernel NoError volume 4378.05.
  - **Not a timeout** (80 s of 600 s budget; stopped on the no-progress condition). Real gaps: time budget only checked between rounds; no cancel token in repair/deep loop; `BusyKind::Repair`/`DeepRepair` appear in neither `cancellable()` nor `shows_cancel_unavailable()` → busy card shows no Cancel at all; worker cancel only checked before start.
- **Plan written:** `docs/phase3-fix7/PLAN.md` (DR-T1…DR-T5, invariants, definition of done, owned paths).
- **R1 dispatched (parallel):** researcher (root cause memo), software-engineer (DR-T2 repair completeness + DR-T3 cancellation), application-tester (baseline + verification plan), ux-designer (DR-T4 busy-card/deep-repair UX contract).

- **Owner update (2026-12-24):** the owner added an agent virtual screen for testing changes (instead of loading them in the owner's UI). Verified: XFCE on `DISPLAY=:20`, 1440×900, Xauthority `~/.hermes/bot-desktop/Xauthority` (fresh 11:32). Helper `~/.hermes/cache/scratch/fettle-deep-repair/desk.sh` (auto-detects Xauthority, wraps xdotool + ImageMagick import). All R1 briefs include the virtual-desktop recipe.
- Agent session ids (resume): researcher `local-448afa34…3508`, software-engineer `local-9364f79b…e7b2`, application-tester `local-cdb5c17f…3b92`, ux-designer `local-d1e73720…c48fd0`.
