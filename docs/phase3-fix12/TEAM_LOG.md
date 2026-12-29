# Phase 3.8-fix 5 (phase3-fix12) — TEAM_LOG

## 2026-12-28 — Scope (owner request: lithophane option on the start screen)

- **Owner (screenshot `new-sea-iron.png`, Start a model card):** "We support making lithophanes from images, and I'd like to see that option added to the dialogue that's displayed when the app opens."
- **Coordinator read at `04166f8`:** `onboarding_card()` `crates/app/src/lib.rs:7083–7188` — fixed 440×220 card, shown when scene empty + no dialog (`6369–6374`); rows: logo → `Start a model` → `Import a model or drop a file here` → `Import a model…` (primary 176×32) → `Add primitive` → 6 chips (`primitive_catalog`) → formats line; inner height 188 px nearly full. Existing feature: `Modify ▸ Image to Lithophane…` (`4577–4588`) opens `Dialog::Lithophane` with defaults (image "", width 50, height 50, min_t 0.8, max_t 3.0, resolution 0.5, invert false); `Command::Lithophane` requires no selection/existing object (`9194–9213`) — works on an empty scene. Tests pinning the card: `crates/app/tests/ui_shell.rs:49–93` (label list, centring, Box chip), `107` (Import opens `ImportStl`), `166/277`; harness `fix12.rs:195–205` (408 px card at 960×600). Harness already exercises lithophane (`async_lithophane` in `fix6.rs`, `ui_t8.rs`).
- **Plan committed:** `PLAN.md` — tickets **DR12-T1** ux baseline+contract, **DR12-T2** engineer, **DR12-T3** tester, **DR12-T4** writer; rulings **D-F12-1…5** (start-card entry opens existing lithophane dialog; label/layout by UX; right-sized verification per owner steer; app UI only; baseline before fix).
- **Scratch:** `/home/sheppe/.hermes/cache/scratch/fettle-fix12/` (desk.sh copied from fix11).
- **Status:** R1 dispatched to @ux-designer, @software-engineer, @application-tester.
