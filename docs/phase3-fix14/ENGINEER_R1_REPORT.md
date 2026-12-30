# DR14-T2 — Engineer R1 report (D-F14-3 deep-loop honesty + D-F14-4 pair-validated bowtie split)

STATUS: DONE (R1 scope; R2 research-gated pairs untouched)

## Summary

### D-F14-3 — deep-loop honesty
- Done predicate in `crates/repair/src/deep.rs`: a round is done only when
  `strict_watertight(&diag) && (!diag.self_intersections_checked || diag.self_intersections == 0)`.
  Unchecked diagnostics (`self_intersections_checked == false`, e.g. >2M bound) fall back to
  strict topology exactly as before.
- No-progress signature now includes `(self_intersections_checked, self_intersections)` so a
  change in pair count is progress; equal signature + no sliver collapse ends the loop.
  `deep.rounds` counts all executed rounds including the final no-progress round.
- Additive JSON `deep.stopped` with exact contract names:
  `clean` | `no_progress` | `round_budget` | `time_budget`.
  `round_budget` = default/exhausted rounds without clean/no-progress; `clean` = done predicate;
  `time_budget` = wall-clock stop (including the 0-round timeout report). `deep.watertight`
  keeps meaning the strict topology flag (documented; not a clean verdict).
- UX_DELTA §1 honest stop sentence implemented through shared `deep_stopped_note()` and
  `report_result_sentence()`: `notes[]` gets `{code: "deep_repair_no_progress", level: "info",
  message: "Note: deep repair stopped after {rounds} round{s} — no further progress: {residual}"}`;
  the same note is appended to the canonical `Result:` sentence (CLI == dialog == status); not
  duplicated in `warnings[]`. Residual forms:
  self only `{n} self-intersection{s} (blocking) remain{s}.`; self + others
  `{n} self-intersections (blocking) and {labels} remain.`; others only
  `blocking issues remain ({labels}).` Clean/budget stops emit no such note.
- Verdict derivation unchanged: never `repaired`/`Checked` while blocking issues remain.

### D-F14-4 — pair-validated bowtie split
- `crates/geom/src/split_offset.rs`: added non-mutating `candidate_offsets()` (ladder order,
  f32-STL-durable, collision-filtered) and `reserve()` so rejected candidates never consume
  offset slots; `place()` uses them.
- `crates/geom/src/intersect.rs`: added `TriangleIndex::any_intersection_where()` for local BVH
  candidate queries over an arbitrary moved-triangle position; active-mask index built once per
  split pass when a >1-fan vertex exists (lazy; no cost on clean meshes).
- `crates/repair/src/topology.rs::split_nonmanifold_vertices_polled`: for each vertex with >1
  fan, every extra fan is placed only after its candidate ladder offset passes the pair checker
  on the current mesh + already-placed fans. A candidate is rejected if it introduces any
  intersecting **face-id pair** that did not already exist pre-split (exact predicate below);
  existing pairs may persist even when the moved fan now references the new vertex copy. If
  any moved fan has no qualifying candidate, the whole vertex is left unsplit (no partial fan
  move, no topology/position mutation); return/action count = vertices actually split.
- Precise checked predicate: for every moved fan triangle `fi` and every active old triangle
  `fj`, geometric crossing uses `tri_tri_intersect` with the detector's shared-vertex skip.
  After split, faces that shared only the split vertex `v` are no longer vertex-adjacent
  (anchor keeps `v`, moved fan gets a new id), so a crossing against the anchor fan or another
  moved fan is always a new face pair -> reject. Against unrelated faces, an intersection is
  allowed iff the same `(fi, fj)` pair is in the pre-split pair set (old triangles crossed and
  shared no vertex); otherwise reject. Future moved fans are checked when their own placement
  is validated, so all moved-fan pairs are covered. `placed` copies are checked for exact/f32
  collisions and reserved only on commit.
- Copy: existing all-split (`Fixed: separated N bowtie vertices ...`) and none-split
  (`Could not fix: N ... fans were not separated (M remain)...`) unchanged. Mixed outcome now
  uses the new UX_DELTA §2 builder exactly:
  `Could not fix: {pre} non-manifold vertices (blocking) — separated {split} of {pre}; {post} still
  {has|have} touching fans after export. Still the exported mesh is not watertight. Try: inspect
  the remaining bowtie vertices and re-run repair.`
  `issues[]` detail `{separated: split, remaining: post}`; action count = vertices actually
  split. Result category label for `nonmanifold_vertices` stays plural (`non-manifold vertices`)
  per UX §2 even when one vertex remains (this fixes the single-vertex category clause).
- Pinch-side: unchanged; bowtie validation leaves non-manifold vertices unsplit before the
  pinch pass; existing pinch split/channel untouched.

## Files (commits)
- Code commit: `fix(repair): deep no-progress honesty + pair-validated bowtie split (DR14-T2)`
  (final hash in team log/response).
- `crates/geom/src/split_offset.rs`, `crates/geom/src/intersect.rs`
- `crates/repair/src/deep.rs`, `crates/repair/src/lib.rs`, `crates/repair/src/topology.rs`
- `crates/repair/tests/deep_repair.rs`
- `crates/cli/src/main.rs` (help string lists `deep.stopped`)
- `docs/phase3-fix14/ENGINEER_R1_REPORT.md`

## Numbers — owner ship (`DnD_-_Ship_2.stl`, sha256 `8caa4f02…e670`, scratch copy)
Baseline at `9cfd001`: raw 29 pairs, 12 NM vertices, volume 690,938.503316; normal split12,
pairs 29->57, strict, NM0; deep rounds1, 57 pairs.

At R1:
- Normal repair: exit 1, verdict `partially_repaired` (D-F14-8 partial progress), wall **1.01 s**
  (base binary same file ~0.85–1.0 s; candidate checks at most 72 ladder placements for 12
  two-fan vertices, local BVH built once). `self_intersections` issue outcome `partial`
  (29->25, `_cnf_some` wording), `nonmanifold_vertices` outcome `partial` (mixed UX §2
  sentence).
  - pairs **29 -> 25** (independent pair_probe **25**; report post 25, detail found_pairs29 /
    intersecting_pairs25; 4 pre-existing pairs resolved, **0 new face pairs**; all 25 surviving
    pairs are pre-existing face pairs whose faces include moved split copies).
  - NM vertices **12 -> 6**; action `split_bowtie_vertices ×6`; detail separated6/remaining6;
    mixed UX §2 sentence exact (normal and deep); 6 vertices skipped because every ladder
    candidate along the current inward centroid direction creates a new crossing with the
    stationary fan (checked both fan/anchor choices: 5 vertices have no safe candidate for
    either anchor). `issues_remaining=2`, `issues_fixed=0` with both partial outcomes;
    `issues_found = fixed + partial + unfixed + flagged` holds.
  - volume 690,938.509336 (+0.006), 24,918 tris; output is **not strict** (6 NM vertices remain).
  - Result: `Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections,
    non-manifold vertices). Mesh is NOT watertight.` (thin-wall advisory is not computed
    because existing thickness pass only runs on strict topology; see Questions).
- Deep repair: exit 1, verdict `partially_repaired`, wall **2.31–2.97 s** (deep elapsed
  **1.30–1.95 s**), **2 rounds**, `deep = {rounds: 2, watertight: false, elapsed_s: 1.953,
  stopped: "no_progress"}`; output identical 25 pairs / 6 NM; mixed UX §2 copy in deep too;
  `notes[]` = `deep_repair_no_progress / info` with exact
  `Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections
  (blocking) and non-manifold vertices remain.`; Result sentence ends with the same note; no
  duplicate warning. `--max-rounds 1` -> `rounds1, stopped "round_budget"`, exit1;
  `--max-time 1` -> `rounds1, stopped "time_budget"`, exit1.

## Numbers — dragon / owlbear pair-validation cost (same-machine back-to-back)
| fixture | baseline binary `9cfd001` normal | R1 normal | pair check |
|---|---|---|---|
| `dragon_head_1.stl` 500,040 tris | 11.45 s, pairs 1401->1401, NM 5->0, split7 | **10.39 s**, pairs 1401->1401, NM 5->0, split7 | no regression |
| `Owlbear_Cub_01_32mm.stl` 1,600,010 tris | 30.04 s, pairs 785->1020, NM 24->0, split20, pinch7 | **29.91 s**, pairs 785->960, NM 24->12, split8, pinch7 | no time regression; honest skips |
(The 1.6M index is built once per split pass only when NM vertices exist; candidate checks use
local BVH AABB/leaf queries; deterministic order and `RepairControl` polls retained.
`dragon_repaired`/`owlbear_repaired` have no NM vertices and incur no index build.)
- Generated corpus sweep `corpus/generated/cases` (321 cases): histogram identical to baseline
  `clean26 · checked20 · repaired250 · flagged25`, 0 errors/timeouts, 1.77 s.

## Tests added / updated
- `crates/repair/src/topology.rs` (+5): `pair_validated_bowtie_split_clearance_succeeds_with_zero_pairs`
  (2-fan, 0 pairs, NM0, STL round-trip); `bowtie_split_rejects_candidate_crossing_a_nearby_wall`
  (first ladder step rejected, later candidate/skip, no new pairs); `bowtie_split_leaves_vertex_unsplit_when_all_candidates_cross_wall`
  (all blocked -> identical mesh/positions, NM1 residual, 0 pairs); `bowtie_split_preserves_existing_pairs_and_adds_none`
  (pre-existing crossing pair far away, post pair set subset, no pair touches new vertex);
  `bowtie_split_three_fan_vertex_creates_two_clean_copies` (3-fan -> 2 new copies, 3 distinct
  corner ids, 0 pairs, strict).
- `crates/repair/tests/deep_repair.rs`: updated deep tests for `stopped` and add:
  `deep_runs_again_and_reports_no_progress_on_checked_residual_pairs` (topology-clean + residual
  pairs: rounds>=2, stopped no_progress, partial verdict, shared note + Result clause, strict
  topology flag true, never repaired); `deep_clean_mesh_stops_clean_in_one_round` (rounds1,
  stopped clean, no note); `deep_unchecked_self_intersections_fall_back_to_strict_topology`
  (low bound simulates >2M: rounds1 stopped clean, unchecked disclosure);
  `deep_stopped_note_sentence_contract` (mixed categories, singular, non-no_progress states,
  non-blocking ignored). Existing tests updated: clean convergence asserts stopped clean;
  round/time budget assertions; JSON shape asserts `stopped`.
- Total workspace tests **359 passed / 0 failed / 0 ignored** (was 350).

## Copy or behaviour the tester must re-baseline
1. Owner ship normal/deep at R1 is **mixed honest** (`partially_repaired` per D-F14-8,
   pairs 29->25, NM 12->6, non-strict) because 6 vertices have no pair-safe ladder candidate;
   `split_bowtie_vertices` count is 6, not 12; mixed UX §2 sentence and Result non-watertight
   line apply. Deep is rounds2/no_progress, `deep.watertight=false` (strict flag), Result ends
   with the exact note including both residual categories. Committed gate checks that hard-code
   owner strict/NM0/split12/watertight-strict (e.g. `owner_normal_output_strict`,
   `owner_normal_split_reported`, `owner_normal_thin_walls_kept`,
   `owner_deep_watertight_flag_strict`, `owner_normal/deep_result_honest` tail expecting
   watertight, `owner_deep_watertight_flag_strict`) conflict with D-F14-4's unsplit rule and
   need the mixed allowance (UX_DELTA §2 already defines mixed copy; D-F14-8 status/partial
   changes make `owner_normal_exit_partial`, `owner_deep_exit_partial`,
   `budget_max_rounds_partial` pass). This is a genuine gate expectation conflict, not a silent
   failure.
2. `nonmanifold_vertices` Result category label is now always plural (`non-manifold vertices`)
   per UX §2; e.g. `bowtie_thin` (skipped, 0 pairs, NM1) Result is `Could not repair — 1 found,
   0 fixed, 1 remaining (non-manifold vertices). Mesh is NOT watertight.` — gate
   `bowtie_thin_honest` now passes with this wording.
3. Deep `notes[]` gains `deep_repair_no_progress` (info) and the Result sentence appends its
   message; no `warnings[]` entry. `deep.stopped` is additive to JSON.
4. Owners with checked residual self-intersections now run >=2 deep rounds and stop
   `no_progress` (previously 1 round): applies to dragon/owlbear/corpus and internal combine
   deep-repair path. F13-4 combine repro still passes: exit0, output written, inherited note present;
   top-level combine notes now also include `deep_repair_no_progress` and `deep_repair`;
   inherited check still passes.
5. Owlbear raw normal: pairs 785->960 (was 1020), NM 24->12, status partial 8/5/3 (was 8/6/2),
   non-strict; generated corpus unchanged; fix13 targeted probes may need pair/NM re-baseline
   where bowtie counts moved (D-F14-5 says targeted only).
6. New checks in `phase3_fix14_probes`: owner normal/deep P2/P3 structural honesty, budget
   stopped, clean control, bowtie_clear/pinch_3fan/cross_bowtie all pass; `bowtie_thin` no new
   pairs/skip-honest passes after plural category label; remaining gate failures are the
   all-12/strict assumptions listed in item 1.

## Questions
1. Gate/UX conflict: committed gate asserts owner normal `split==12`, strict/NM0, partial,
   thin walls, and deep strict watertight; D-F14-4 requires leaving vertices unsplit when no
   pair-safe candidate exists (5–6 owner vertices), and UX §2 explicitly supplies mixed copy.
   Should tester relax those checks to mixed `pairs<=pre`, `post_nm=pre-split`,
   non-strict/could_not_repair, and deep `watertight=false` + mixed note? Or is R2 research
   expected to find a safe placement direction for the remaining 5–6 vertices (R1 forbids
   direction changes)?
2. Thin-wall advisory: existing repair thickness pass runs only on strict topology; owner mixed
   output therefore omits the 362 thin-wall warnings that UX check 96 expects. Should thickness
   run when only residual NM/self-intersection topology remains (D-F13-9 said independent of
   self-intersections, not NM), or is owner thin-warning expectation conditioned on all-12
   split?
3. D-F14-8 implemented: `partially_repaired` when blocking remains but any issue outcome is
   `partial` (or fixed > 0); self-intersections outcome is `partial` when pairs decreased
   (29->25), `unfixed` when equal/increased; mixed NM issue outcome `partial`. Existing
   D-F14-2 arithmetic keeps `issues_fixed = count(outcome fixed) = 0`, `issues_remaining = 2`
   for owner (`2 found, 0 fixed, 2 remaining`) although UX §2 example text says `1 fixed,
   1 remaining`; confirm whether the example is illustrative or `issues_fixed` should include
   partial progress (we kept D-F14-2 arithmetic unchanged).
4. Deep task text mentioned "one warnings/report line"; UX_DELTA §1/RULINGS D-F14-7 and gate
   require `notes[]` `deep_repair_no_progress` + Result clause, no warnings entry. We followed
   the UX/coordinator contract; confirm.

## Next
- Tester: re-baseline owner mixed expectations / gate assertions, run probe+gate at the final
  commit; re-run targeted fix13 harness only where bowtie/deep counts moved.
- Researcher/coordinator: R2 memo for the 29 pre-existing pairs and any safe placement direction
  for the 5–6 unpairable owner bowties; R2 copy alignment if needed.
- Writer close-out after R2; no push made.
