# UI Fix Phase — TEAM LOG

## Kickoff — 2026-12-22

- Owner directive: "queue a scoped UI-fix using /goal-coding-team".
- Scope fixed in `docs/ui-fix/PLAN.md`: all **P0 + P1** findings of `docs/ux-review/UI_REVIEW.md` → tickets **UI-T0 … UI-T10** (P2-3 absorbed into T5, P2-5 into T8; P2-1/P2-2/P2-4 deferred; engine/kernel/ops/scene untouched).
- Round 1 dispatched (CLI resume, parallel):
  - @software-engineer — **UI-T0 … UI-T4** (design-system foundation, Objects panel width, onboarding card, toolbar rebuild, status bar + busy progress card).
  - @application-tester — verification plan (`docs/ui-fix/VERIFICATION.md`) + `fix8` harness cases for T0–T4 + baseline of all 48 existing cases on `ae8cf8a`.
  - @ux-designer — `docs/ui-fix/UX_SPEC.md` (design tokens, widget/metric contract, final copy) + `docs/phase3/ux.md` copy updates.
- Invariants: engine/kernel/ops/scene untouched; pinned copy strings preserved or updated by UX in the same round; 960×600 and 1280×800 both work; all existing tests + harness green.

## Round 1 — @ux-designer → DONE (`5a280d3`)

- `docs/ui-fix/UX_SPEC.md` (new, 437 lines): design tokens (contrast computed: primary 13.7:1, secondary 8.4:1, muted 5.7:1 on `#1C1F25`; accent-on 6.8:1; white-on-error 5.9:1), toolbar groups/labels, onboarding copy, status bar/busy card, properties/menus/orientation/dialog shell/selection/Simplify contracts, appendix with post-fix screenshot checklist + harness label-change list.
- `docs/phase3/ux.md` +74 lines (new §UI-1 change list). check_docs 27/27; 0 TBD; links 0 broken.
- UX questions → coordinator rulings (below) — UX to note them in Round 2.

## Coordinator rulings — D-UI

- **D-UI-1 (progress-card cancel label):** the progress-card button keeps the pinned label `Cancel operation` (no rename to `Cancel`); "32 px" means the button target height, not the text. Kittest and §14 strings stay valid.
- **D-UI-2 (default pitch):** the default-view pitch move 0.42 → 0.32 rad is intended (P1-4 "slightly lower pitch so the bed reads as a stage"); `Fit view` (F6) uses the same framing. The tester updates check 57's baseline arithmetic when UI-T7 lands (recorded as an intentional contract delta).
- **D-UI-3 (Help links):** Help links target `https://github.com/sheppe/Fettle` on `main` — `blob/main/docs/user-guide.md`, `#troubleshooting--faq`, `issues/new/choose`, `blob/main/LICENSE`.
