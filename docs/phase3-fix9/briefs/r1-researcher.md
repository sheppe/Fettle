# R1 brief — @researcher — DR9-T1 root-cause memo (booleans on repaired models)

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `f8c042b`** (code identical to phase3-fix8's `552ec76`; release binaries current). Read `docs/phase3-fix9/PLAN.md` + `TEAM_LOG.md` first; they hold the coordinator reproduction table and **D-F9-1…5**. Deliverable: **`docs/phase3-fix9/RESEARCH.md`** (write it early as a skeleton with headings, then patch findings in as each probe finishes).

## Owner report (2026-12-26)
After repairing models, adding primitive shapes and doing **Combine ▸ Subtract** with the main model as primary (primitive not) always shows the generic `Boolean could not produce a valid solid. No output written.` Models: **dragon head** and **owlbear**.

## Scratch (copies only; never commit, never write to source paths/attachments; pruned after ~24 h idle)
`/home/sheppe/.hermes/cache/scratch/fettle-bool/` — `dragon_head_1.stl` (raw, 500,037 tris, sha256 `16f71859…b253`), `dragon_repaired.stl` (500,040 tris, sha256 `b972c440…e3d0`, via `fettle repair -o`), `Owlbear_Cub_01_32mm.stl` (raw, 1,599,871 tris, `36a599da…13df`), `owlbear_repaired.stl` (1,600,010 tris, `b4a92c1e…5baf`, via `fettle repair --deep -o`), the 12 `fettle run` probe scripts + `.report.json` outputs listed in PLAN's table (`dragon_sub/sub2/cyl/merge/merge_far/sub_far`, `owl_sub/sub2/sub3/sub4/sub5/merge`), and `desk.sh` (`. …/desk.sh` → `DISPLAY=:20`, 1440×900 bot screen; app: `./target/release/fettle-app --open <file>`; kill only with `pkill -x fettle-app`). Source re-copy paths: `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`, `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`.

## Baseline facts (coordinator, release CLI at `f8c042b`)
- Dragon: every boolean tried fails exit 1 in 4.2–4.7 s with `boolean {subtract|merge} produced a self-intersecting result` — including a **disjoint** merge (`dragon_merge_far`: dragon + Box 10³ at (400,400,0)) and disjoint subtract.
- Owlbear: successes for box 10/20, cylinder r4 h20, box flush at z=0, merge (12.8–24.7 s; outputs 675k–1.57M tris); **`owl_sub5` (sphere r4 at (−52.7,−13.8,12)) fails exit 1 in 18.5 s** with `boolean subtract produced a self-intersecting result`.
- UI: `crates/app/src/lib.rs:2137–2145` maps every Boolean error containing `empty|solid|boolean|closed|manifold` to the single generic sentence.

## Questions (answer each with evidence; cite `path:line`; bottom line first; uncertainty labelled)
1. **Dragon input:** does `dragon_repaired.stl` genuinely contain intersecting triangle pairs? Count + localize (which region/component; list a few pairs). Were they in the **raw** `dragon_head_1.stl`, or introduced by **repair** (compare raw / plain-repaired / deep-repaired; bisect passes if repair introduced them — suspects: `split_pinch_vertices` inward offset, fill patches, 0.01 mm thin walls, dedupe)? Is manifold's `has_self_intersections` true or a false positive (compare with `fettle_geom::count_self_intersections`, whose public API lives in `crates/geom/src/intersect.rs`)? Note `SELF_INTERSECTION_MAX_TRIS = 50_000` / `SELF_INTERSECTION_MAX_PAIRS = 100_000` (`crates/geom/src/diagnose.rs:14–15`) — you will need to lift them in a scratch probe.
2. **Owlbear case:** confirm the input is clean; localize the intersections in the `owl_sub5` result (how many pairs, where). Which kernel engine ran (`BooleanConfig::default_engine` / `Auto` dispatch in manifold-rust 0.19.10 `src/boolean3.rs::boolean_dispatch_full`: `Auto` → `Exact` unless an operand is soup or self-intersecting) — and does `fettle_geom::diagnose` agree with the manifold flag on the result?
3. **Remedies (measure each on the failing cases; wall-time each):**
   a. `fettle_repair::cleanup_boolean_output` on the result (`crates/repair/src/lib.rs:327`; deep repair, default options) — rounds, wall, final `diagnose` + `inspect`;
   b. `fettle_kernel::simplify(tol)` (small tolerance) on the result;
   c. explicit `BooleanEngine::Robust` / `WindingRule` / `from_mesh_gl_robust` soup import — add the needed API in your **scratch probe crate**, not in the repo (paths: `crates/kernel`, `crates/geom`, `crates/repair`, `crates/io`; `crates/kernel/src/lib.rs` uses `manifold_rust::manifold::Manifold`; the engine enum is `manifold_rust::types::BooleanEngine`);
   d. the inherited-vs-new rule used by `crates/ops/src/hollow.rs` (`input_self_intersecting`) and `emboss.rs:785`: if `booleans::finish` tolerated inherited self-intersections (how would it tell inherited from new reliably? count-based? per-input inspect?), what happens to the dragon and owlbear cases;
   e. can the dragon's own intersections be fixed (repair pass? boolean self-union? cleanup) and at what cost on 500k tris?
4. **Costs:** `has_self_intersections` scan time on dragon and owlbear (it is cached per impl); `count_self_intersections` at 500k/1.6M with current limits and with a lifted-limit/spatial-index prototype; `cleanup_boolean_output` cost; current boolean wall times. Note anything > ~300 s and stop that probe rather than hang.
5. **Surface map:** all boolean entry points (`nary_boolean` ← UI Combine async >20k, `fettle combine`, `fettle run boolean`; `cut.rs:61` shares `finish`), `hollow`/`emboss` precedent; repair's >50k skip (`geom/diagnose.rs:177`, `repair/topology.rs:133`); `map_engine_error` collapse (`app/src/lib.rs:2137–2145`); JSON/report fields that would carry an inherited-intersection note; CLI error text path.
6. **Recommendation (the memo is authoritative for the engineer):** exact policy + code shape for **D-F9-1** (inherited vs new self-intersections, note wording slot), **D-F9-2** (reason codes vs message mapping for the UI), **D-F9-4** (indexed self-intersection check in repair at 500k–1.6M: feasible? cost? or disclose "not checked"). State what must still fail and how it should read. Give a ranked list of options with effort/risk.

## Method notes
- You own only `docs/phase3-fix9/RESEARCH.md`. **Do not edit repo crates/tools** — probes live in a scratch cargo crate under `/home/sheppe/.hermes/cache/scratch/fettle-bool/researcher/` (path-deps to the repo crates work) or standalone scripts.
- Read the code you're reasoning about (`crates/ops/src/booleans.rs`, `crates/kernel/src/lib.rs`, `crates/geom/src/diagnose.rs`, `crates/geom/src/intersect.rs`, `crates/repair/src/lib.rs` self-intersection handling ~1250–1345, manifold-rust sources under `~/.cargo/registry/src/index.crates.io-*/manifold-rust-0.19.10/src/` for `boolean_dispatch_full`, `has_self_intersections`, `BooleanEngine`, `from_mesh_gl_robust`, `WindingRule`).
- Commit `docs(phase3-fix9): researcher root-cause memo (DR9-T1)` with explicit paths; no push. Other agents' commits may interleave (engineer `fix(...)` etc.); just stack yours. Scratch is pruned — put the commands used in the memo.
- End with:

```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <bottom line per failure class, remedies measured, recommended policy>
FILES: docs/phase3-fix9/RESEARCH.md
EVIDENCE: <key probe numbers: pair counts, timings, engine choice, cleanup outcomes>
QUESTIONS: <numbered + recommended default>
NEXT: <3-line implementation recommendation for the engineer>
```
