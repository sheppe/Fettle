# UI Fix Phase — TEAM LOG

## Kickoff — 2026-12-22

- Owner directive: "queue a scoped UI-fix using /goal-coding-team".
- Scope fixed in `docs/ui-fix/PLAN.md`: all **P0 + P1** findings of `docs/ux-review/UI_REVIEW.md` → tickets **UI-T0 … UI-T10** (P2-3 absorbed into T5, P2-5 into T8; P2-1/P2-2/P2-4 deferred; engine/kernel/ops/scene untouched).
- Round 1 dispatched (CLI resume, parallel):
  - @software-engineer — **UI-T0 … UI-T4** (design-system foundation, Objects panel width, onboarding card, toolbar rebuild, status bar + busy progress card).
  - @application-tester — verification plan (`docs/ui-fix/VERIFICATION.md`) + `fix8` harness cases for T0–T4 + baseline of all 48 existing cases on `ae8cf8a`.
  - @ux-designer — `docs/ui-fix/UX_SPEC.md` (design tokens, widget/metric contract, final copy) + `docs/phase3/ux.md` copy updates.
- Invariants: engine/kernel/ops/scene untouched; pinned copy strings preserved or updated by UX in the same round; 960×600 and 1280×800 both work; all existing tests + harness green.
