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

## Model-route fix (2026-12-24 ~11:40 MST)

- R1 agents first exited code 1: **DeepSeek 402 out of credits**. Cause: the resumed sessions carried a frozen route (`sessions.model` = `deepseek-flash`, `billing_provider` = `deepseek`, `model_config.gateway_runtime`) from older phases; the gateway refuses `-m/--provider` on resume ("Resume retains gateway session policy"), and the profile config edit (model `deepseek-v4.1-flash`, provider `opencode-go`) only applies to new sessions.
- Fix: all four profiles verified `model.default: deepseek-v4.1-flash`, `provider: opencode-go`, `base_url: https://opencode.ai/zen/go/v1`, `api_mode: chat_completions` (same as main). R1 re-dispatched in **fresh sessions**; each new session's stored row confirms `deepseek-v4.1-flash` / `opencode-go`.
- Work from the 402-interrupted first attempt was preserved: UX committed `4647d90` (`docs(phase3-fix7): UX contract — cancellable repair/deep repair busy card (R1 early)`); untracked `docs/phase3-fix7/RESEARCH.md` and `tools/verify/results/phase3-fix7/` present for the new sessions to finish/commit.
- New session ids: researcher `local-5b9a20bfde4ef8a495c5656b4d7acffde7534769b1aae37aa907d5e0a45be0fc`, software-engineer `local-afbbd098bbac596efe1861fc31581fa301e33646966072b9c60ce1211fa0791b`, application-tester `local-d0f71ec4ca283634e117d1d4080f241c4bb8b2c1f9c00960e6f15c8dfc2fa29d`, ux-designer `local-cd1a9ea5668ee1d7e7033324f66ef1a24c5c9142b558ad1da4bc27b55c8b9691`.
