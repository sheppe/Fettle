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

## R1 — researcher DR-T1 memo landed (`6e9bdb0`, `docs/phase3-fix7/RESEARCH.md`, 325 lines)

- **Root cause (fixed point, not timeout):** deep repair stops at round 4 because the pass set cycles:
  1. **15 duplicate faces** are 15 opposite-winding 2-face zero-volume shells. Dedupe keeps one face of the pair (`lib.rs:418-444`); the lone triangle's 3-edge boundary loop is refilled by `fill_loop` with the opposite-winding copy (`lib.rs:486-530`, `fill.rs`) — exact 2-cycle every round. Those 15 shells are also the "5 inside-out shells" (signed volume ±1e-17…e-16; normalisation skips below eps = 6.70e-8 mm³ `orient.rs:289-302`; 6 flipped signs after f32 STL export).
  2. **3 non-manifold edges** are degree-4 winding-balanced pinch edges in the main shell; `remove_non_manifold_faces` deletes the smaller pair (`lib.rs:1269-1355`) and hole fill restores the 6 faces. The correct surgery (fan split) exists in `pinch.rs` (`repair_pinches_with_control`) but is only wired into simplify, not repair/deep.
  3. Last 21 triangles appended in round 4 (`1600019..1600039`) are exactly all residual defects.
- **Proposed fix (bounded, deterministic, general; simulated → strict watertight, 0 remaining, volume 4378.051480 vs input 4378.087446):** adopt `pinch::dedupe_duplicate_faces` semantics (drop both faces of opposite-winding pairs, keep one of same-winding, drop all of 3+); add degree-4 balanced pinch split pass (fan split, 1e-4·diag offset, minimal-area fill); align orientation eps with diagnostics; hoist the edge table in `fill_loop` (currently `build_edges` rebuilt per hole: 115 × ~0.33 s = 36 s).
- **Cancel/budget design:** `repair_with_control` / `deep_repair_with_control` (AtomicBool + deadline + progress); poll per hole loop in `fill_holes`, per face-removal round in `remove_non_manifold_faces`, per chunk in `check_wall_thickness` (1.74 s), skip intermediate-round kernel validation (0.72 s/round); ≤~0.8 s cancel at 1.6 M tris (kernel validate ~0.72 s monolithic is the overshoot case; ~2.5–3 s at 6 M cap). CLI: cancel → exit 130, no writes; budget exhaust → exit 1 + `stopped: "time_budget"`. App: `repair_for_ui_with_control`, worker token, add Repair/DeepRepair to `cancellable()`.
- Next: @software-engineer implements parity-aware dedupe + pinch split + eps alignment + fill_loop hoist + control/budget API + app/CLI wiring; @application-tester independent verification.

## R1 — UX contract landed (`4d8b999` docs+shots; `docs/phase3-fix7/UX_DELTA.md`, `docs/phase3/ux.md` §16, `UX_R1_REVIEW.md`, `shots/r1-*.png`) — and coordinator rulings

**Baseline defect found by UX:** the busy card is drawn only when no dialog is open (`lib.rs:6099–6107`: `if self.busy.is_some() && self.dialog.is_none()`). Deep repair is reachable only from the Repair report dialog (`Try deep repair (slower)`), which stays open for the whole run → during deep repair the user sees **no busy text, no bar, no Cancel of any kind** (dialog pixel-identical ~2 min 40 s into a run; `r1-deep-dialog-running.png`). Same for `Repair now`.

**Rulings (D-DR-1..3):**
- **D-DR-1 — adopt the modal rule (UX_DELTA §1.1).** While Repair/DeepRepair runs with the Repair report dialog open (`Repair now`, `Try deep repair (slower)`), the progress card MUST be visible and clickable above the modal (viewport top-centre; dialog scrim must not dim/intercept it) with `Cancel operation`; `Try deep repair (slower)` and `Repair now` are **disabled during the run** (no second worker); `Close` closes only the dialog — the card stays visible and Cancel still cancels. Tester checks 67–69, 72 apply.
- **D-DR-2 — bar = completed rounds.** Deep-repair bar fill = `(round − 1) / max_rounds` (never `round/max`, never 100 % while running; round text remains `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`). Tester check 71 asserts `(round − 1)/5`.
- **D-DR-3 — Import minimum in R1.** If Import cancellation is not wired in R1, the busy card must at least show `Cancel unavailable` + tooltip `This operation cannot be cancelled.` (never blank), and the mismatch is recorded as residual; real Import cancel is optional for R1 (preferred if cheap). Tester check 70 accepts the honest-fallback path only with that minimum; note it in VERIFICATION.md.
- **Invariant (UX_DELTA §2 table end):** every busy state shows exactly one of the three states — working `Cancel operation`, `Cancel unavailable` + tooltip, or no card at all (no busy state may show zero controls).
- Next: engineer must fold D-DR-1..3 into DR-T3 (and DR-T2 as implemented); then R2: UX re-review (checks 67–72) + tester verification.

## R1 — tester plan + baseline landed (`db22833`, `ca7ba26`, `86fa83a`; `docs/phase3-fix7/VERIFICATION.md`, `tools/verify/phase3_fix7_{gate,harness_run}.py`, results under `tools/verify/results/phase3-fix7/baseline/`)

- **Baseline (code `50f53db`, pinned bin `c0919367…`)**: normal repair exit 1 **44.53 s**; `--deep` exit 1 **163.58 s** wall (`elapsed_s 147.402`, 4 rounds, watertight false; 3 NM edges, 15 dup faces, 5 inverted shells; check_mesh triangles 1,600,040, watertight false); `--deep --max-time 1` **60.90 s** (55.2 s round 1 — budget only checked between rounds, 55× overshoot); SIGINT at 2 s → shell exit 130, no JSON/output (shape B acceptable).
- **UI baseline harness `ui_fix13_cancel_repair`: 21 checks, 7 PASS / 14 FAIL** (all failures expected DR-T2/3 gaps): Repair busy label rendered but `cancel_seen=false`, `cancel_unavailable_seen=false`; **Deep repair busy card not rendered at all** while report dialog open (`card_label_seen=false`, no `Deep repairing…` in tree); in-app deep repair 112.1 s → `Could not repair — 6 found, 3 fixed, 3 remaining. Mesh is NOT watertight.`; worker thread observability verified (threads 1 idle → 2 busy).
- **Design constraint R-3 (important for DR-T3):** the report dialog is an `egui::Modal` (`lib.rs:7576`); egui 0.37's modal layer blocks interaction with anything below (`is_above_modal_layer`, egui memory) → un-hiding the viewport card under the dialog leaves it unclickable. The Cancel control must be **inside the modal layer** (e.g. rendered in the report dialog while busy, pinned top-centre, same copy/geometry) or the dialog must yield; keyboard focus is held by the modal.
- Also recorded: `Repair now` re-entrancy needs the dialog's retry buttons disabled while busy; `--max-time` mid-round is a P2/DR-T3 clause; R2 command: `python3 tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round2` + `tools/verify/phase3_fix7_harness_run.py --out …`.
- Next: engineer folds D-DR-1..3 + R-3 into DR-T3; then tester R2 gate + 67-case harness; UX R2 re-review.

