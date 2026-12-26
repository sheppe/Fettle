# Phase 3.8-fix (phase3-fix8) — TEAM_LOG

## 2026-12-26 — Scope

- **Owner report:** deep repair controls missing from the UI; normal repair on `dragon head 1.stl` fails in ~2 s. "we have to fix it".
- **Coordinator repro at `362807b`** (release CLI; release binaries rebuilt): `repair` exit 1 in **2.09 s** → `partially_repaired`, 4 found / 4 fixed / **0 remaining**, `watertight=false`, `kernel_valid=false` ("mesh is closed and manifold; mesh is edge-watertight but kernel-invalid"), **`post.inconsistent_edges=6`**; `--deep` exit 0 in **5.51 s**, 2 rounds, `repaired`, `kernel_status=NoError`, `inconsistent_edges=0`.
- **Ground cause in code:** orientation not repaired after the topology passes introduce winding inconsistency (`flipped_normals` issue only built when **pre** had it, `crates/repair/src/lib.rs:941`); `deep_offer = meta.remaining > 0` (`crates/app/src/lib.rs:2601`) hides the button when `remaining==0`; repair `Err` only sets a red status (`lib.rs:2558`, `lib.rs:3342–3355`) → no dialog, no deep offer.
- **Rulings:** D-F8-1 deep-offer predicate; D-F8-2 error path opens the report dialog with deep offer; D-F8-3 honest accounting (blocking remaining issue, never 0 remaining with non-watertight); D-F8-4 general fix / no file special-casing; D-F8-5 harness fully runnable (fix the 3 F-8 skips); D-F8-6 fresh-input verification.
- **Scratch (pruned after 24 h idle — do not rely on it staying):** dragon head copy `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (sha256 `16f71859…b253`, 500,037 tris); `desk.sh` beside it (sources `~/.hermes/bot-desktop/env`, DISPLAY=:20). Coordinator baseline outputs in the same dir (`repair_baseline.*`, `deep_baseline.*`).
- **R1 dispatched (fresh sessions, `deepseek-v4.1-flash`/`opencode-go`):** researcher (DR8-T1), software-engineer (DR8-T2+T3), application-tester (DR8-T4), ux-designer (DR8-T5).
