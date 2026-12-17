# Phase 3.2 — UI Feedback Round 2: CHARTER

**Date:** 2026-12-17 · **Baseline:** `9f2c37f` · **Plan of record:** `docs/phase3-fix2/PLAN.md` (copy of `.hermes/plans/2026-12-17_132801-ui-feedback-round2.md`) · **Report (to be written):** `docs/phase3-fix2/PHASE3_2_REPORT.md`

**Goal:** fix seven field-reported issues from the product owner's first session with Fettle 0.1.0 — pan inversion preference, M/R/S transform shortcuts, live transform preview with single undo, deep iterative repair for large complex meshes, progress feedback for long operations, per-axis scale locks, and the blocked owlbear+base merge.

## Product-owner rulings (locked)

- **D1 Pan:** up-down pan is **inverted by default** in every preset; `Preferences` gains a persisted checkbox `Invert pan (up-down)` to restore the old direction.
- **D2 Shortcuts:** **M = Move, R = Rotate, S = Scale** switch the gizmo mode; plain keys only, inert while a text field has focus or a dialog is open; toolbar tooltips show the key.
- **D3 Preview:** dragging a gizmo handle updates the **actual model live every frame**; release commits **one undo step** and prints the existing net result wording.
- **D4 Deep repair:** when the standard pass leaves blocking issues, offer **Deep repair** — iterate diagnose → fix → re-diagnose until watertight or no progress, time-boxed (defaults: 5 rounds / 600 s; CLI `--deep [--max-rounds N] [--max-time S]`, report gains `deep:{rounds,watertight,elapsed_s}`). Never claim success not achieved.
- **D5 Progress:** status-bar busy indicator (spinner + phase + elapsed; `%` when measurable) for import, repair and existing async booleans; import/repair get progress callbacks. `combine` uses deep repair automatically when the normal pass leaves blocking issues.
- **D6 Scale locks:** X / Y / Z lock checkboxes beside the Scale fields (Properties); locked axis excluded from scaling (field disabled, factor 1.0); gizmo hides locked handles and the centre handle skips locked axes. Session-scoped.
- **D7 Combine:** exact boolean expected to pass on the user's files after deep repair; if an exact boolean still errors, voxel/SDF CSG fallback at ~0.1 mm grid with an honest report note, subject to G0.2.

## Phase 0 gates (blocking)

- **G0.1 Deep-repair convergence** — on copies of the user's files (never write to the USB drive): `/run/media/sheppe/Sheppe Storage/3D Objects/D&D/Minis/Monsters/Owlbear_01_32mm.stl` (84,030,284 B, 1,680,604 tris; single-pass leaves 19 boundary edges, 8 degenerate, 4 non-manifold edges, 19 bowtie vertices) and `.../Bases/mz4250 bases/large_creature.stl` (271,284 B, 5,424 tris, repairs clean). **PASS** = deep repair makes the owlbear watertight within 10 min / ≤ 5 rounds AND `fettle combine <owlbear> <base> --op merge` exits 0 with a watertight result. **FAIL** → narrow scope: iterate-until-no-progress with honest residual report + voxel merge fallback (D7) and say so to the owner.
- **G0.2 Voxel fallback feasibility** — only if an exact boolean still errors after G0.1. **PASS** = owlbear+base merge at 0.1 mm grid ≤ 5 min, volume error ≤ 2 % vs. exact; **FAIL** = exact-only + honest error + simplify-first hint.

## Gates for the round (independent evidence required)

- **F1** Pan toggle: inverted default; checkbox flips direction + persists.
- **F2** M/R/S shortcuts switch gizmo mode; inert while typing; Ctrl+S unaffected.
- **F3** Live preview: model moves between drag steps (before release); one undo restores start; existing `gizmo_drag` case still passes.
- **F4** Deep repair: synthetic stress fixtures converge where single pass fails; non-converging case stays honest; **real owlbear** watertight + report JSON fields.
- **F5** Busy/progress visible for import/repair; returns to idle afterwards.
- **F6** Scale locks: locked axis immutable from fields and gizmo; unlock restores.
- **F7** Owlbear+base merge succeeds (exact) or shows the honest voxel-fallback note.

## Ownership & rails

- **@software-engineer:** `crates/**`, `Makefile`, `scripts/**`, `packaging/**`; implements W1–W7 + G0 prototypes; commits frequently; **never** edits `tools/verify/**`, `docs/**`, `README.md`.
- **@ux-designer:** `docs/phase3/ux.md` (exact copy + checks 41+ covering D1–D7), `docs/user-guide.md`, `CHANGELOG.md`, `README.md`, `docs/releases/**`.
- **@researcher:** `docs/phase3-fix2/research.md` — iterative mesh-repair practice and voxel/SDF CSG options; backs W4/W7 design and defaults (does not edit code).
- **@application-tester:** `tools/verify/**` — harness cases (`pan_invert_toggle`, `gizmo_shortcuts`, `gizmo_live_preview`, `deep_repair_offer`, `busy_indicator`, `scale_axis_locks`, `combine_fallback_copy`), CLI checkers, evidence under `tools/verify/results/phase3-fix2/`, independent gate verdicts; owns `findings.md`-style verification report.
- **Coordinator:** charter/status/team log/report, commits, final verdict.
- Rails: work only inside the repo; **no destructive commands**; never write to `/run/media` — copy the user's files into scratch (`~/.hermes/cache/scratch/fettle-ui2/`) before running; do not push (the coordinator pushes); every number quoted in a report must come from a command actually run (quote it in `EVIDENCE`); never fabricate results; if blocked, say so with the exact error.
- "Well-written, robust and secure" per owner: clippy `-D warnings` clean, no new `unsafe`, inputs validated (paths, NaN/zero/negative scale factors, huge inputs bounded), no panics on hostile input, settings corruption tolerated silently, tests for failure modes (non-convergence, locked-axis arithmetic, focus-guard for shortcuts).
