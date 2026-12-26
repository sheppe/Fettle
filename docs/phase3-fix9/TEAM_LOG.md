# Phase 3.8-fix 2 (phase3-fix9) — TEAM_LOG

## 2026-12-26 — Scope (owner report)

- **Owner report:** adding primitive shapes to repaired models and doing **Combine ▸ Subtract** (main model primary, primitive not) always shows `Boolean could not produce a valid solid. No output written.` Models: **dragon head** and **owlbear** (owner wrote "own bear"), after repairing them. Owner asked for a plan first ("then we'll have the coding group look at it").
- **Coordinator reproduction at `37e219b`** (release CLI; scratch `/home/sheppe/.hermes/cache/scratch/fettle-bool/`): repaired copies `dragon_repaired.stl` (500,040 tris, 3.49 s) and `owlbear_repaired.stl` (1,600,010 tris, `--deep` 23.39 s); `fettle run` probes:
  - **Dragon:** every boolean fails exit 1 in ~4–5 s with `boolean {subtract|merge} produced a self-intersecting result.` — including a **disjoint merge** (Box 10³ at (400,400,0)) → the flag belongs to the repaired dragon itself.
  - **Owlbear:** subtract/merge succeed for box 10/20, cylinder r4, box flush at z=0 (12.8–24.7 s, results 675k–1.57M tris); **sphere r4 @ (−52.7,−13.8,12) fails** with `boolean subtract produced a self-intersecting result.` (18.5 s) — a clean input with a kernel-output intersection case.
  - **UI collapse:** `crates/app/src/lib.rs:2137–2145` maps every Boolean error containing empty/solid/boolean/closed/manifold to the single generic sentence the owner sees.
- **Code located:** `crates/ops/src/booleans.rs::finish` rejects `inspect.self_intersecting && !cleaned_applied` (cleanup only when `!strict_watertight`; `cut.rs:61` shares `finish`); `hollow.rs`/`emboss.rs` tolerate inherited self-intersections (`input_self_intersecting`) — no such rule in booleans; `geom/diagnose.rs` skips self-intersection checks above 50k tris (`SELF_INTERSECTION_MAX_TRIS`), so repair reports `self_intersections_checked=false` on both owner models; manifold-rust `Auto` dispatch routes self-intersecting operands to its Robust engine; `act_combine` uses `selected_solid_names()` with the primary first.
- **Hypotheses recorded in PLAN.md** (H1 dragon input truly self-intersecting / inherited; H2 owlbear kernel-output intersections never cleaned; H3 repair silently skips the check on big meshes; H4 generic error copy) — for DR9-T1.
- **Rulings (provisional):** D-F9-1 never block a boolean on an inherited defect / never hide a new one; D-F9-2 errors name the cause (stable reason, UX copy); D-F9-3 general fix, no file special-casing; D-F9-4 honest repair claim about unchecked self-intersections (>50k); D-F9-5 fresh-input verification on both models via CLI + real UI.
- **Status:** PLAN.md + TEAM_LOG.md committed; plan presented to owner (policy D-F9-1 flagged).

## 2026-12-26 — R1 dispatched (owner go; `goal-coding-team`)

- Owner: "go ahead and dispatch the coding group using /goal-coding-team to guide them" + reminder to use the **virtual screen** (`:20`) for testing — `desk.sh` lives in the scratch dir, tester/UX briefs carry it.
- **Briefs committed** (`a5896e4`, `docs/phase3-fix9/briefs/`): `r1-researcher.md` (DR9-T1), `r1-engineer.md` (DR9-T2), `r1-tester.md` (DR9-T4), `r1-ux.md` (DR9-T3). Sessions resumed (same profiles/models/launch flags): researcher `local-6f248e3e…`, software-engineer `local-f8c50a50…`, application-tester `local-3ea125d3…`, ux-designer `local-1d5cc614…`.
- Scratch `fettle-bool/`: fixtures + 12 probe scripts + `logs/r1-*.log`; all four started clean (logs growing, no credential errors).

