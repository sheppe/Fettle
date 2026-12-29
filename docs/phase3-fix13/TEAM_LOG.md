# Phase 3.8-fix 6 (phase3-fix13) — TEAM_LOG

## 2026-12-28 — Scope (owner: repair quality bundle)

- **Owner:** "Let's tackle the repair quality bundle next." → the three queued items from phase3-fix9: **Branch A** (large-mesh self-intersection check + honest repair verdicts; D-F9-14 / UX_DELTA §4 / ux.md check 81), **DR9-F1** (repair flips nested cavities, volume 4,110.054 → 4,646.048; D-F9-16), **DR9-F2** (repair's fill/bowtie/pinch add 270 pairs on the owlbear, 785 → 1,055; D-F9-13).
- **Coordinator read at `33eb9a8`:** `geom/src/diagnose.rs:14–15` `SELF_INTERSECTION_MAX_TRIS=50_000`, gate at `:177`, `inverted_shells` = count of negative-volume shells `:127–146`; `repair/src/topology.rs:133–139` duplicate gate; `repair/src/lib.rs:462–479` `SELF_INTERSECTIONS_UNCHECKED_NOTE` + `sync_self_intersection_disclosure`; `repair/src/lib.rs:1004/1050` + `deep.rs:479` call `normalize_shell_orientation`; `geom/src/orient.rs:265–310` flips every negative-volume shell; `booleans.rs:265` cleanup; fill/bowtie/pinch passes `lib.rs:~860–975`; `partially_repaired` status exists (`lib.rs:522`, CLI `main.rs:496`).
- **Fixtures (scratch, read-only):** `fettle-bool/{dragon_head_1.stl, dragon_repaired.stl, Owlbear_Cub_01_32mm.stl, owlbear_repaired.stl}`.
- **Plan committed:** `PLAN.md` — tickets **DR13-T0** researcher (DR9-F2 root cause + parity/Branch A design), **DR13-T1** ux (baseline + Branch A contract/check 81), **DR13-T2** engineer (R1: Branch A + DR9-F1; R2: DR9-F2), **DR13-T3** tester (baseline, probes/gate, after verification), **DR13-T4** writer; rulings **D-F13-1…6** (Branch A on up to 2M tris via options / honest residual verdicts / cavity parity / repair adds 0 pairs / right-sized verification / baseline before fix).
- **Scratch:** `/home/sheppe/.hermes/cache/scratch/fettle-fix13/`.
- **Status:** R1 dispatched to @researcher, @ux-designer, @software-engineer, @application-tester.
