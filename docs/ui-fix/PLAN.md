# UI Fix Phase (UI-1) — scoped fix of the UX review findings

> **Owner directive (2026-12-22):** "queue a scoped UI-fix using /goal-coding-team".
> **Source of truth:** [`docs/ux-review/UI_REVIEW.md`](../ux-review/UI_REVIEW.md) — Round 1 + Round 2 (verified 2026-12-22 at `ae8cf8a`, app 0.2.0).
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; @software-engineer implements; @application-tester verifies independently; @ux-designer owns the visual spec and the post-fix review.

**Goal:** Fix the `UI_REVIEW.md` **P0 and P1** findings in the Fettle desktop app (`crates/app`) so the shipped surface reads as a credible beta product — without touching engine/kernel/ops semantics.

---

## In scope — P0 + P1 findings (tickets UI-T0 … UI-T10)

| Ticket | Findings | What |
|---|---|---|
| **UI-T0** | P1-1 | **Design-system foundation**: explicit `Visuals` / `Spacing` / `text_styles` installed once at startup and shared by app + tests — surfaces `#15171b`/`#1c1f25`/`#0e1116`, borders `#2c323c`, raised `#262b34`, hover `#303744`; text `#e7eaf0`/`#b1bac7`/`#8e99a8` (≥4.5:1); accent teal `#2fb6a8`; error `#ff6b5a`, warning `#f0b24a`, success `#58c48a`; type scale body 13.5 / small 11.5–12 / panel title 15 semibold / dialog title 17 semibold; 8 px grid, 12 px panel padding, 6 px radius, 1–2 px accent focus ring. No `.weak()` for instructions. |
| **UI-T1** | P0-1 | **Empty Objects panel**: fixed 240 px width in empty **and** populated states (wrap body in `set_min_width(240.0)`, keep the ScrollArea/empty placeholder mounted, never `return` before the width is applied); screenshot-check boundary = 240 both states. |
| **UI-T2** | P0-2 | **First-run onboarding card**: one centred ~440×220 card painted **after** the grid/axes — wordmark + `Start a model`, subhead `Import a model or drop a file here`, accent primary `Import a model…`, `Add primitive` chips (Box, Cylinder, Sphere, Cone, Torus, Wedge), footer `STL · OBJ · PLY · 3MF · .fettle`; delete the duplicate `File ▸ Import…` line. |
| **UI-T3** | P0-3 | **Toolbar rebuild**: grouped controls — File (`Import`, `Export`), Edit (icon Undo/Redo + tooltips/shortcuts), View (`Fit`, `Flat \| Smooth` segmented, compass), Transform (persistent `Move \| Rotate \| Scale` segmented, always present), Add (`+ Add ▾` palette; remove the six bare primitive buttons); 28–30 px controls, 8 px gaps, 1 px group separators, no wrap at 960 px. |
| **UI-T4** | P0-4, P1-10 (busy) | **Status bar + busy feedback**: 30 px three-zone strip with truncation + hover full text; display names in status, path in tooltip; errors get badge/pill; long-op progress moves out of the status line into a viewport top-centre **progress card** (operation title, large percent, thin bar, elapsed, real 32 px `Cancel`); dismissible error banner. **Pinned strings stay:** `Simplifying… {pct}% · {elapsed:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.` |
| **UI-T5** | P1-2, P2-3 | **Properties panel**: vertical `ScrollArea`; collapsible sections (`Object`, `Transform`, `Snapping`, `Colour`); X/Y/Z grouped rows with coloured axis labels + `DragValue` + unit suffix (`mm` / `°`); `Lock proportions` beside Scale; 28×28 colour swatches + hex field; friendly no-selection empty state; fits 600 px window height without clipping. |
| **UI-T6** | P1-3, P1-7 | **Menus**: right-aligned shortcut hints on every item (Ctrl+N/O/S/Shift+S/I/E/Q, Ctrl+Z/Y, Ctrl+D, Del, F6); separators per review; Help = `User guide` / `Keyboard shortcuts` / `Troubleshooting` / `Report an issue` / `About Fettle`; gate the `Settle` parent with the same one-selection rule as its children; tooltips on disabled items; consistent min width (~220 px) / 24 px row pitch; drop Add-menu/toolbar duplication. |
| **UI-T7** | P1-4 | **Viewport orientation kit**: clickable compass / labelled axis triad (replacing the `+X +Y +Z` pills); `Bed 200 × 200 mm · Grid 10 mm` legend + 50 mm scale bar; calmer grid (10–15% lines, accent bed outline); default fit ~70% + slightly lower pitch; dismissible navigation hint line. |
| **UI-T8** | P1-5, P1-8, P2-5 | **Dialog shell**: 480–560 px width, 16 px padding, label/control grid, footer divider, right-aligned buttons (secondary `Cancel`/`Close` left of accent primary), Enter/Esc, autofocus first field, body `ScrollArea`, inline field errors (red border + message); **Preferences** — sections (`Navigation`/`Camera`), `Reset to defaults`, muted footnote; **About** — Fettle mark, clickable MIT link, `Version 0.2.0 (commit …)` line, copyright line. |
| **UI-T9** | P1-6, P1-10 (selection) | **Selection feedback**: keep the object's base colour/shading; accent rim/outline + subtle tint instead of the flat orange fill; stronger list row (accent bar, tint, bold name); viewport selection chip (`box — selected · primary · 30 × 30 × 30 mm`); larger gizmo handles with readable X/Y/Z letters. |
| **UI-T10** | P1-9 | **Simplify dialog**: two-tab segmented `Keep ratio \| Set target`; only the active mode's controls (one ratio field + bound slider; target field + `≈ X% of current` + `current → target` preview); inline validation (keep dialog open, red border + message under the field, focus the invalid field); Enter submits from any field. |

**Absorbed P2:** P2-3 (numeric inputs) through UI-T5; P2-5 (About/Preferences polish) through UI-T8.
**Deferred — OUT of this goal:** P2-1 appearance settings (theme/UI scale), P2-2 object-list columns/context menu, P2-4 collapsible panels; other polish.

---

## Invariants — must hold

- **No engine/kernel/ops/scene semantic changes.** `crates/kernel`, `crates/ops`, `crates/repair`, `crates/scene` and `crates/cli` are untouched (viewport work is presentation-only in `crates/app`).
- **Pinned copy** stays, or is updated by @ux-designer in the same round: `Simplifying… {pct}% · {elapsed:.1} s`, `Cancel operation`, `Cancelled. Scene unchanged.`, `Could not simplify: mesh is not watertight — run repair first.`, the honest-failure strings and validation strings in `docs/phase3/ux.md`.
- **Both sizes work:** 960×600 minimum and 1280×800 — no toolbar wrap at 960; nothing clipped at 600 height.
- Every existing `cargo test --workspace` test and every `ui_harness` case stays green; any deliberate label/copy change updates its harness check in the same commit.
- Docs (user guide, CHANGELOG, `docs/phase3/ux.md`) updated by @ux-designer.

## Definition of done

1. UI-T0 … UI-T10 implemented in `crates/app`, committed ticket-by-ticket with explicit paths.
2. Gates pass: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `python3 scripts/check-license-headers.py`; `cargo xtask layers`; `python3 tools/verify/phase4/check_docs.py` (27/27).
3. `ui_harness`: all 48 existing cases + new `fix8` cases green — incl. regression checks: Objects panel width 240 empty + populated; toolbar no-wrap at 960; Simplify dialog exposes exactly one ratio control; busy progress card shows percent + Cancel; dialog button order; About version line.
4. @ux-designer post-fix review on the virtual desktop (`DISPLAY=:20`) with a fresh round of screenshots (empty, scene, selected, toolbar, six menus, Preferences, Simplify, Export, About, busy) — **verdict: zero P0/P1 open**; what remains is P2 only.
5. `UI_REVIEW.md` carries a resolution note per finding (fixed at `<sha>`), CHANGELOG `[Unreleased]` bullet, user-guide updated.

## Verification commands

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/check-license-headers.py
cargo xtask layers
python3 tools/verify/phase4/check_docs.py
cargo build --release -p fettle-app -p fettle-cli
(cd tools/verify/ui_harness && cargo build --release)
tools/verify/ui_harness/target/release/fettle-ui-harness list
tools/verify/ui_harness/target/release/fettle-ui-harness <case> --fettle-bin target/release/fettle --app-bin target/release/fettle-app
```

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/app/src/**`, `crates/app/tests/**` |
| @application-tester | `tools/verify/ui_harness/**`, `tools/verify/results/ui-fix/**`, `docs/ui-fix/VERIFICATION.md` |
| @ux-designer | `docs/ui-fix/UX_SPEC.md`, `docs/phase3/ux.md`, `docs/user-guide.md`, `CHANGELOG.md`, `docs/ux-review/UI_REVIEW.md` |
| @coordinator | `docs/ui-fix/PLAN.md`, `docs/ui-fix/TEAM_LOG.md`, `docs/ui-fix/STATUS.md`; commits; git hygiene |

## Work split — rounds

- **R1** — @ux-designer: `docs/ui-fix/UX_SPEC.md` (tokens + copy + widget contract) and `ux.md` copy decisions. @software-engineer: **UI-T0 … UI-T4** (shell pass). @application-tester: verification plan + `fix8` harness cases for T0–T4 + baseline of the current 48 cases.
- **R2** — @software-engineer: **UI-T5 … UI-T10** (panels, menus, viewport kit, dialogs, selection, simplify). @application-tester: independent verification of T0–T4. @ux-designer: screenshot review of the shell pass.
- **R3** — @application-tester: verify T5–T10 + full suite. @ux-designer: final virtual-desktop screenshot pass. Fix round for any residual P0/P1.
- **R4** — close-out: docs, `STATUS.md`, final gate on current tree, coordinator close.

## Coordinator rulings

Recorded in `TEAM_LOG.md` as they are made (`D-UI-…`).
