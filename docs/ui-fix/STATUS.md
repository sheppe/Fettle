# UI Fix Phase (UI-1) — STATUS

**Phase:** UI-1 — scoped fix of the `docs/ux-review/UI_REVIEW.md` P0 + P1 findings.
**Status:** **CLOSED — PASS.** `Open P0/P1: 0` (UX R6, `b10faa7`); all UI-T0 … UI-T10 implemented and independently verified.
**Code close-out commit:** `a17043a` (last code change) · **docs close-out:** `3c8c0b8` · **verified:** 2026-12-22 · **version:** 0.2.0 (not bumped in this phase).

---

## Outcome

| Gate | Result | Where |
|---|---|---|
| `cargo fmt --all --check` | clean | final gate |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean | final gate |
| `cargo test --workspace` | **239 passed / 0 failed** | final gate |
| `python3 scripts/check-license-headers.py` | 91/91 files SPDX | final gate |
| `cargo xtask layers` | OK (10 core crates, no UI deps) | final gate |
| `python3 tools/verify/phase4/check_docs.py` | 27/27 | final gate |
| `ui_harness` | **66 cases / 435 checks all pass** at `a17043a` | tester R6 `f06092b` (re-run by coordinator: see footer) |
| Visual review | **Open P0/P1: 0**; 23 r5 + 9 r6 screenshots | UX R5 `925dafe`, R6 `b10faa7` |
| Scope guard | **no changes outside `crates/app`** + tests/docs/harness | `git diff --name-only 019679c..HEAD -- crates` |

Engine/kernel/ops/repair/scene/cli crates were **not touched** — the phase is presentation-only in `crates/app`.

---

## Tickets

| Ticket | Findings | Code commit(s) | Verdict |
|---|---|---|---|
| **UI-T0** Design-system foundation | P1-1 | `8ac097f` | PASS (tester R2) |
| **UI-T1** Objects panel 240 px fixed | P0-1 | `e831879` | PASS (R2) |
| **UI-T2** Centred onboarding card | P0-2 | `58392c8` | PASS (R2) |
| **UI-T3** Grouped toolbar, M/R/S segmented, `+ Add ▾` | P0-3 | `68d17db`, `7ad1f38` | PASS (R2/R3) |
| **UI-T4** 30 px status bar, viewport progress card, error banner | P0-4, P1-10 | `38bfed0`, `7ad1f38`; shell fixes `2fb8005` | PASS (R2/R3) |
| **UI-T5** Properties panel redesign | P1-2, P2-3 | `c6ae8e0`; inline-validation fixes `a6a4b8e`, `95627ed` | PASS (R3/R4) |
| **UI-T6** Menus, shortcut hints, Help, Keyboard shortcuts | P1-3, P1-7 | `481cd16`; fixes `a6a4b8e` (R3-3, UI-T6-D1) | PASS (R4) |
| **UI-T7** Viewport kit: compass, legend/scale, grid/bed, 70 % fit, pitch 0.32, nav hint | P1-4 | `d2464c3`; hint layout `95627ed` | PASS (R4) |
| **UI-T8** Dialog shell, Preferences, About Fettle | P1-5, P1-8, P2-5 | `ce62db0`; shrink-wrap `95627ed` | PASS (R4) |
| **UI-T9** Selection rim / list row / chip / gizmo | P1-6, P1-10 | `6cfb473`; rim fix `a17043a` (R5-1) | PASS (R6) |
| **UI-T10** Simplify two-tab dialog | P1-9 | `6cfb473` | PASS (R5) |

**Defect fixes found during verification:** SHELL-1/2/3 `2fb8005` · R3-1, R3-3, UI-T6-D1 `a6a4b8e` · R3-1-PROPS, T8-D1, T7-D1 `95627ed` · R5-1, R5-2 + P2 polish `a17043a`.

**Key evidence for the last open P1 (R5-1):** tester pixel probe on real 1280×800 window captures (`tools/verify/results/ui-fix/r6_pixels/`): interior pixels changed **0 / 25,043** (selected) and **0 / 23,309** (multi) vs the R5 defect's 3,584 / 4,229 (84.8 % saturated teal); accent rim `(47,182,168)` = 1,497 px selected, 2,829 px multi; vertical run median ≈ 2 px.

---

## Round history (details in `TEAM_LOG.md`)

1. **R1** — UX_SPEC + test plan + UI-T0…T4 (engineer).
2. **R2a/R2b/R2c/R2d** — UI-T5…T10 and fix rounds; each followed by independent tester verification and a virtual-desktop UX screenshot review (R2 shell, R3 T5/T6, R4 T7/T8, R5 T9/T10, R6 spot-check).
3. **R7** — close-out docs: `UI_REVIEW.md` resolution notes, `CHANGELOG.md`, `user-guide.md`.

**Coordinator rulings:** D-UI-1…13 in `TEAM_LOG.md` (progress-card label, pitch 0.32, Help URLs, re-baseline policy, no Compass toolbar button, tokens, labels, work split, AccessKit note, R2b scope, R2c scope, R2d scope).

---

## Retained / deferred

- **Deferred P2 (out of scope by PLAN):** P2-1 appearance settings, P2-2 object-list columns/context menu, P2-4 collapsible panels.
- **Optional polish not done:** per-field `mm`/`°` suffixes inside DragValues (headers carry units today); multi-select status wording (`Selected 2 objects.`); the optional AccessKit selected/toggled state on toolbar segments (D-UI-10).
- **Not photographed by UX (shell verified elsewhere):** Import STL, Repair report, `Save changes?` dialogs and the Export empty-filename error — the shared T8 shell is verified via the other 9 dialogs + `ui_fix_t8_dialogs` (6/6) and `ui_fix_t8_shrinkwrap`.
- **Not pushed:** all UI-1 commits are local on `main` (last pushed commit is still `019679c`); push pending owner decision.
- **Carried-over unverified items from earlier phases:** real-iGPU 60 fps, manual XWayland DnD, public CI status, human beta field trial, v1.0.0 tag.

---

## Evidence map

- Reviews: `docs/ui-fix/UX_SHELL_REVIEW.md`, `UX_R3_REVIEW.md`, `UX_R4_REVIEW.md`, `UX_R5_REVIEW.md`, `UX_R6_REVIEW.md`; screenshots `docs/ui-fix/shots/{shell,r3,r4,r5,r6}-*.png`.
- Harness results: `tools/verify/results/ui-fix/r6-final.json` (+ `r6_reports/`, `r6_pixels/`, `r6_pixels/pixel_probe.json`); case list `r6_cases_list.txt` (66).
- Spec: `docs/ui-fix/UX_SPEC.md`; plan `docs/ui-fix/PLAN.md`; verification plan `docs/ui-fix/VERIFICATION.md`; log `docs/ui-fix/TEAM_LOG.md`.
- Resolution notes per finding: `docs/ux-review/UI_REVIEW.md` (close-out section, `3c8c0b8`).

*Coordinator final harness re-run on the close-out tree (code `a17043a`, docs `2a1cf71`): 66/66 pass. 65 headless cases pass with no display; `render_correctness_regression` needs `DISPLAY=:20` (windowed smoke) and the pointer parked away from the viewport — with the pointer resting over the compass hover ring the crop differs by 132 px in the 24×24 target, which is a capture-environment artefact, not a render regression (re-run: 6/6 with pointer parked / 6/6 as recorded by tester R6).*
