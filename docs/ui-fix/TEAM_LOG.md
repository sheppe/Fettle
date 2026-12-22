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

## Round 1 — @application-tester → DONE (`29545a8`)

- `docs/ui-fix/VERIFICATION.md` — acceptance criteria + required evidence per ticket UI-T0 … UI-T10.
- `tools/verify/ui_harness/src/fix8.rs` + registration: 48 → **53 cases** (`ui_fix_panel_width`, `ui_fix_toolbar_960`, `ui_fix_busy_card`, `ui_fix_dialog_shell`, `ui_fix_onboarding_card`).
- Baseline on the concurrent WIP tree (`tools/verify/results/ui-fix/r1-baseline.json`, HEAD observed `5a280d3` + T0 binary): existing 48 = **46 pass / 2 fail / 0 not_run** — `gizmo_numeric` 6/7 (grid-snap centre stayed 10.4 — T0 layout/scroll-click regression to triage), `render_correctness_regression` 4/6 (viewport rect changed `780×709@248,58 → 772×685@248,74`, pixel diff 63,355 — theme/layout shift, re-baseline after shell pass). fix8 R1: 0 pass / 4 fail / 1 not_run (expected pre-implementation; `ui_fix_onboarding_card` marked not_run honestly — its report was clobbered by a concurrent engineer harness rebuild).
- Baseline deltas measured: panel 248 px empty+populated (vs 240±2), toolbar missing Export/Move/Rotate/Scale at 960×600, busy text at y=776..792 bottom status with Cancel 28 px high (not viewport card), dialog Export primary left of Cancel (x=380 < 448), modal width 538 PASS, Esc closes PASS.

## Coordinator rulings — D-UI (cont.)

- **D-UI-4 (R2 baseline):** R2 re-runs the full suite (48 + fix8) against the clean shell-pass HEAD, not `ae8cf8a`; the `ae8cf8a` numbers stay historical only. `gizmo_numeric` is triaged by @software-engineer (real regression → fix; else tester re-baselines with the reason recorded); `render_correctness_regression` is re-baselined deliberately after the shell pass.

## Round 1 — @software-engineer → DONE (T0–T4 landed; alignment pass queued)

- Commits: `8ac097f` UI-T0 theme foundation (`crates/app/src/theme.rs`), `e831879` UI-T1 panel fixed 240 px, `58392c8` UI-T2 centred onboarding card, `68d17db` UI-T3 grouped non-wrapping toolbar + persistent Move|Rotate|Scale + `+ Add ▾`, `38bfed0` UI-T4 30 px status bar + viewport progress card + dismissible error banner. New `crates/app/tests/ui_shell.rs` + `tests/common/mod.rs`; `crates/app/tests/*` updated for the new layout.
- Self-reported gates: fmt clean; clippy `-D warnings` 0; `cargo test --workspace` **208 passed**; license 85/85; layers OK. T1 evidence: empty boundary 114.625 px → 240 px empty/populated. T3 evidence: at 960 px `Flat` y=55 vs `Import` y=53 pre-fix → one row post-fix (26–34 px control heights).
- Intentional label changes for tester: `Shading: Flat/Smooth` → `Flat` / `Smooth`; bare `Add Box … Add Wedge` moved from toolbar to `+ Add ▾` palette (`Add Box` … labels); `Move/Rotate/Scale` toolbar-only (viewport strip removed); onboarding old copy removed; busy text/Cancel out of status bar (progress card); new `Error`/`Dismiss` banner labels; stable: `Import`, `Repair`, `Undo`, `Redo`, `Fit view`, `Status`, `Repair summary`, `Diagnostics`, `Objects`, `Properties`, `Cancel operation`, `Cancelled. Scene unchanged.`
- Engineer raised 6 UX_SPEC alignment questions (iteration cap reached before applying) → rulings D-UI-5..8; R1b alignment pass dispatched.

## Coordinator rulings — D-UI (cont.)

- **D-UI-5 (compass):** remove the `Compass` toolbar control — UX_SPEC §4: the View group has no separate compass; the orientation compass is the UI-T7 viewport widget.
- **D-UI-6 (theme helper + tokens):** add root re-export `fettle_app::install_ui_theme(ctx)` (keep `theme::install`); apply the UX_SPEC token refinements — button text 12.5, `item_spacing` (8, 6), monospace 12.5, toolbar controls 30 px high, onboarding geometry/copy per UX_SPEC §3.
- **D-UI-7 (labels):** Undo/Redo icon-only visually with accessible labels `Undo`/`Redo`; `+ Add ▾` items visible+accessible `Add Box` … `Add Wedge` with UX_SPEC sublabels; status bar drops the visible micro-labels but keeps accessible names `Repair summary`/`Diagnostics` and the exact value strings (UX_SPEC §5.1).
- **D-UI-8 (self-check + triage):** after alignment the engineer runs the tester's fix8 cases and `gizmo_numeric` read-only (no edits under `tools/verify/**`) — triage `gizmo_numeric` (grid-snap centre 10.4): fix if a real regression, else report for tester re-baseline.
