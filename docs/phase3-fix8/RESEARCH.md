# DR8-T1 — Root-cause memo: dragon_head_1.stl winding residue

Researcher: @researcher. Baseline: `180f4c5` (all crate code identical to `362807b` / `c0cdb1f`).
Scope: read-only diagnosis; no crate/tool edits. Line numbers below are `HEAD` (`180f4c5`);
the working tree later carried the engineer's uncommitted trace build (`crates/repair/src/lib.rs`
+26 lines), so re-check line numbers against `git show HEAD:<path>` when patching.

Evidence provenance: two failure reproductions and a stepwise scratch probe whose output is quoted in
Appendix A. Scratch files (never committed): `/home/sheppe/.hermes/cache/scratch/fettle-dragon/researcher/`
(`cli_repair.json`, `cli_deep.json`, `probe_out*.txt`, `probe_deep_out.txt`, `probe_fix_out.txt`).
Input verified: 25,001,934 B, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`.

---

## 0. Bottom line

1. **The 6 inconsistent edges are created by the hole-fill pass (#5), not by duplicate removal,
   fin removal, the bowtie split offset, pinch splitting, normalization or merge.** Exactly two of
   the seven hole-fill patches get one triangle each with reversed winding, producing 3 conflicting
   edges per flipped triangle = 6. The mechanism is a real bug inside `fill.rs::min_area_fill`:
   the fallback triangulation orients each triangle by its *projected 2D signed area*
   (`if area2 > 0 {…} else {swap}`, `crates/repair/src/fill.rs:139–145`). On a non-planar 4-vertex
   hole whose best-fit-plane projection folds (one vertex projects inside the other three's hull
   triangle), that triangle's projected area is negative even though the loop order is correct;
   the code reverses it. The same projection-sign hazard exists in the CDT branch
   (`crates/repair/src/fill.rs:297–303`), though on this file the two bad loops came from the
   `min_area_fill` fallback. The correct reference pattern already exists in
   `crates/repair/src/pinch.rs:455–470`: emit triangles in loop cyclic order (`[i, k, j]` with
   `i < k < j`), never by projection sign.
2. **Deep round 2 fixes them because round 2 is literally the normal repair run again on round 1's
   mesh, with `pre.inconsistent_edges = 6 > 0`, which arms the orientation pass at
   `crates/repair/src/lib.rs:602`.** `orient_consistent` (`crates/geom/src/orient.rs:23–101`)
   BFS-propagates winding over two-face edges and flips exactly the two bad fill faces
   (`reorient_faces` count 2, confirmed by probe: inconsistent 6 → 0 immediately after orient in
   round 2). Round 2 has no open holes, so fill is a no-op and nothing re-introduces the conflict;
   `strict_watertight` is then true and the deep loop breaks (`crates/repair/src/deep.rs:453–455`).
3. **General fix (DR8-T2):** (a) orient fill triangles by loop combinatorial order in both
   `min_area_fill` and the CDT branch; (b) validate fill patches by *direction*, not just undirected
   edge counts — every loop edge must be traversed once in loop direction (opposite the adjacent
   mesh face) and every internal diagonal once in each direction; (c) re-run `orient_consistent`
   after fill and after every topology-changing/splitting pass (bowtie split, pinch split, shell
   merge, deep sliver collapse) before shell normalization, kernel validation and reporting; (d) if
   `post.inconsistent_edges > 0 || post.inverted_shells > 0` survives, emit a blocking remaining
   `flipped_normals` issue and report honestly (D-F8-3).
4. **Honest accounting (D-F8-3):** create/extend the `flipped_normals` issue whenever
   **post** has `inconsistent_edges > 0 || inverted_shells > 0`, even if pre was clean, with
   severity `blocking` and outcome `unfixed`/`partial`; count in **faces** per D11 (on dragon: 2
   flipped faces, `detail.inconsistent_edges = 6`). Then baseline normal repair would report
   `issues_found = 5, issues_fixed = 4, issues_remaining = 1, status = partially_repaired,
   watertight = false` instead of today's impossible `issues_found = 4, fixed = 4, remaining = 0,
   watertight = false`, and D9 arithmetic holds. Must also fix the CLI artifact check
   (`crates/cli/src/main.rs:385–402`, `511–581`) and the duplicate status recompute in
   `crates/scene/src/engine.rs:310–345` (the `else { "repaired" }` at `334–342` ignores
   watertightness).
5. **`deep_offer` predicate (D-F8-1):** `remaining > 0 || !after_watertight || status ∉ {clean,
   checked, repaired, flagged} || kernel_rejected`. `RepairMeta` (`crates/scene/src/engine.rs:87–102`)
   already has every input except a kernel signal: `after_watertight` is strict
   (`engine.rs:1365–1366`), `status` is carried, `remaining` is carried, but `RepairMeta.warnings`
   is only the count of `unchanged` issues (`engine.rs:1270`, `lib.rs:1463`) and **not** the kernel
   warning; the UI repair path disables kernel validation (`engine.rs:1331–1335`). Add
   `kernel_rejected: bool` (or `kernel_valid: Option<bool>`/`kernel_checked`) to `RepairMeta`, and
   update `report_dialog` (`crates/app/src/lib.rs:2601`), the sync dialog-open condition
   (`app/src/lib.rs:2549–2551`), and the async open condition (`app/src/lib.rs:3254–3256`).
6. **Error path (D-F8-2):** both `Err` branches (`app/src/lib.rs:2560–2563` sync,
   `app/src/lib.rs:3342–3355` async) must construct a `RepairReportDlg` with
   `before`/`after` empty (renderer must skip empty lines — `app/src/lib.rs:7790–7799` currently
   labels them unconditionally), `items = vec![msg]` (capitalized error sentence),
   `result = "Result: Could not repair — {msg}"`, `target_name = Some(name)`, `deep_offer = true`,
   plus keep the red status line.
7. **Other latent issues** in this data (see §7): non-strict `Diagnostics.watertight` flag;
   found-vs-fixed count mismatches (`Found 5 open holes … filled 7`, `Found 5 non-manifold
   vertices … separated 7`); kernel rejection not reflected in `result.warnings`; deep report omits
   the `reorient_faces 2` action from its issue list; CLI `post` is the re-read STL artifact and
   its `artifact_issue` orientation branch is warning/edge-counted; `self_intersections_checked =
   false` above 50k tris; `strict_watertight` does not check `inverted_shells`.

**Confidence:** items 1–2 are directly proven by probe bisection (not inferred).
Item 3's CDT-path hazard is code-inspection (INFERRED; not triggered on dragon). Item 4's exact
severity wording requires @ux-designer sign-off because the vocabulary table currently says
`flipped_normals` = `warning` (`docs/phase0/ux.md:58`, `docs/phase1/ux.md:72`). Item 5's kernel arm
needs a product decision on whether the UI runs kernel validation at all. Item 6's UI screen
behaviour was not re-executed here (code path cited; UX/tester own the screen evidence).

---

## 1. Which pass introduces the 6 inconsistent edges, and by what mechanism (DR8-T1)

### 1.1 Bisection proof (scratch probe of the exact pipeline)

Method: copied `crates/repair/src/*.rs` into a throwaway crate under
`researcher/probe/` (path deps on the repo's geom/kernel/io; never committed), inserted
env-gated `edge_summary` prints and inconsistent-edge dumps after each pass, and ran the same
release pipeline on the scratch STL. Results (probe output, Appendix A.3):

| checkpoint | tris | boundary | nm edges | inconsistent | notes |
|---|---:|---:|---:|---:|---|
| input (welded) | 500037 | 19 (pre) | 7 | **0** | pre JSON: holes 5, n-m verts 5, dup 3 |
| after dedupe (#2) | 500034 | 23 | 7 | **0** | 3 duplicate faces removed; vertex 543 becomes unused |
| after non-manifold fins (#3) | 500027 | 27 | 0 | **0** | 7 fins removed; loops grew 5 → 7 (27 boundary edges) |
| after orient (#4) | 500027 | 27 | 0 | **0** | orient ran because `removed_nm > 0` (`lib.rs:602`), flipped 0 faces |
| after dangling (#4b) | 500027 | 27 | 0 | **0** | 0 removed |
| **after fill (#5)** | **500040** | 0 | 0 | **6** | 13 fill tris appended; **defect appears here** |
| after bowtie split (#6) | 500040 | 0 | 0 | **6** | 7 verts split, +7 positions; count unchanged; vertex 193→250000, 195→250001 |
| after pinch split | 500040 | 0 | 0 | **6** | 0 pinch splits |
| after normalize (#7) | 500040 | 0 | 0 | **6** | 0 shell flips |
| after merge (#8) | 500040 | 0 | 0 | **6** | `face_components` returns 1 component → early return |
| final (normal repair) | 500040 | 0 | 0 | **6** | `partially_repaired`, kernel rejected |

The pass states 0 → 0 → 0 → 0 → **6** localize the introduction uniquely to pass 5 (hole filling,
`crates/repair/src/lib.rs:655–724`). Later passes only rename vertices / move copy coordinates;
they never change the count.

### 1.2 Where the 6 edges are

The fill pass appended 7 loops / 13 triangles (`fill_holes`: `lib.rs:711–716`). Six edges belong
to exactly two loops (probe dump, Appendix A.3):

**Patch A — loop `[193, 194, 195, 196]`, fill faces 500027–500028 (expected `[193,194,196]`,
`[194,195,196]`):**
- actual fill faces: `500027 = [193,196,194]` (WRONG, reversed relative to loop order),
  `500028 = [194,195,196]` (correct).
- conflicting edges (post-fill vertex ids; after bowtie split 193→250000, 195→250001):
  1. `(193,194)` — face 68 `[186,194,193]` (existing) vs fill `500027 [193,196,194]`;
     both traverse `194→193`. Final id: `(194,250000)` between face 68 and 500027.
  2. `(193,196)` — face 71 `[186,193,196]` (existing) vs fill 500027; both traverse `193→196`.
     Final id: `(196,250000)` between face 71 and 500027.
  3. `(194,196)` — fill 500027 vs fill 500028 `[194,195,196]`; both traverse `196→194`.
     Final id: `(194,196)` between 500027 and 500028.
- coordinates (post-fill, mm): 193 ≈ `(60.3820, 94.1954, 100.3169)`, 194 ≈
  `(60.4202, 94.2382, 100.2134)`, 196 ≈ `(60.3686, 94.0761, 100.3159)`.

**Patch B — loop `[521, 522, 524, 525]`, fill faces 500038–500039 (expected `[521,522,525]`,
`[522,524,525]`):**
- actual fill faces: `500038 = [521,522,525]` (correct), `500039 = [522,525,524]` (WRONG,
  reversed).
- conflicting edges:
  4. `(522,524)` — face 219 `[524,522,526]` vs fill 500039; both traverse `524→522`.
  5. `(522,525)` — fill 500038 vs fill 500039; both traverse `522→525`.
  6. `(524,525)` — face 221 `[524,527,525]` vs fill 500039; both traverse `525→524`.
- coordinates (mm): 522 ≈ `(55.1270, 91.5114, 66.1382)`, 524 ≈
  `(55.1088, 91.5924, 66.0667)`, 525 ≈ `(55.1320, 91.6901, 65.9508)`.

Both patches are on non-planar quad holes: their best-fit-plane projections fold (loop A and B
each caused Spade to return 3 triangles for `n = 4` — `n - 2 = 2` expected — so
`patch_is_loop_triangulation` rejected the CDT result at `fill.rs:161–182, 319–321` and the
pipeline fell back to `min_area_fill`, `fill.rs:71–153`).

### 1.3 Mechanism (exact code)

1. `boundary_loops` correctly returns each loop in the direction fill triangles must traverse it
   (opposite the adjacent face's edge orientation): `crates/geom/src/loops.rs:8–24`.
2. `min_area_fill` projects the loop to its Newell best-fit plane (`fill.rs:225–250`), runs an
   area-DP triangulation over loop indices (`fill.rs:71–123`), and reconstructs triangles in
   `(i, k, j)` order (`fill.rs:121–149`).
3. In `reconstruct`, after computing `area2 = (b-a)×(c-a)` in the 2D projection, it does:
   - `if area2 > 0 { push([loop[i], loop[k], loop[j]]) } else { push([loop[i], loop[j], loop[k]]) }`
     (`fill.rs:139–145`).
   On a folded projection, one triangle of the correct loop-order triangulation has negative
   projected signed area. Probe values (`Appendix A.3`):
   - Loop A: triangle `(0,1,3) = (193,194,196)` has `area2 = -1.948758e-3` (negative → swapped to
     `[193,196,194]`); triangle `(1,2,3) = (194,195,196)` has `area2 = +2.840633e-2` (kept).
   - Loop B: triangle `(0,1,3) = (521,522,525)` has `area2 = +1.688086e-2` (kept); triangle
     `(1,2,3) = (522,524,525)` has `area2 = -1.653087e-3` (negative → swapped to `[522,525,524]`).
   The other two `min_area_fill` loops on this file (loops `[241,234,242,243]` and
   `[265,247,267,256]`) had both triangle areas positive and came out consistent; all CDT-accepted
   loops were also consistent. Hence exactly **2 flipped faces → 3 edges each → 6 inconsistent
   edges**.
4. The same `if area2 > 0 … else swap` orientation-by-projection-sign exists in the CDT branch
   (`fill.rs:297–303`). `patch_is_loop_triangulation` only checks undirected edge counts and
   `tris.len() == n-2` (`fill.rs:161–182`), not direction, so a folded CDT result that slipped the
   undirected checks could produce the same defect. On dragon the accepted CDT loops did not
   (INFERRED hazard; observed defect came from the min-area fallback).
5. `fill_patch_is_valid` (`crates/repair/src/lib.rs:1545–1582`) also validates only face keys and
   undirected edge counts (`total == 2` / balanced pinch), never winding direction. So the bad
   patch passes the guard and is appended at `lib.rs:706`.

**Ruled out:** dedupe leaves inconsistent=0; fin removal leaves 0; orient runs at step 4 (because
`removed_nm = 7 > 0`, `lib.rs:602`) and flips 0 faces; dangling removal is a no-op; bowtie split
only rewrites vertex slots (`crates/repair/src/topology.rs:450–452`) and its inward offset
(`diag * 1e-4 ≈ 0.0261 mm`, `topology.rs:429`, bbox diag 261.1473 mm) preserves face vertex order;
pinch split only rewrites slots (`crates/repair/src/pinch.rs:362–379`); normalization flips whole
face-connected components only (`crates/geom/src/orient.rs:265–310`); merge is a no-op here.
Confirmed by probe: inconsistent count is already 6 immediately after fill and never changes
through bowtie/pinch/normalize/merge.

**Surgical cross-check:** changing only the fill orientation in the scratch probe to emit loop
order (`i < k < j` always; CDT branch sorted by loop index) makes `after_fill` inconsistent 0,
final `status = repaired`, `post.inconsistent_edges = 0`, `kernel_valid = true`,
`kernel_status = "NoError (volume 352046.595020)"`, volume `352046.5950201754` — matching the deep
run's `352046.59502020566` to float summation noise (Appendix A.4).

---

## 2. Why deep round 2 fixes them

Deep repair is an outer loop calling the same single-pass repair on its own previous output:
`deep.rs:369–464`. Round 1 runs `repair_with_deadline(input, round_opts)` (`deep.rs:384–386`).
Round 1 returns the dragon mesh with `post.inconsistent_edges = 6`; then `collapse_sliver_triangles`
(`deep.rs:405–424`, 0 collapses here), re-diagnose (`deep.rs:429–437`), not strict, signature
differs → round 2 (`deep.rs:441–463`).

Round 2 calls `repair_with_deadline(current_mesh, round_opts)` on the round-1 mesh
(`deep.rs:380–387`) with `validate_with_kernel: false` and `wall_thickness_mm: None`
(`deep.rs:363–367`) — i.e. literally the normal pipeline with kernel/thickness deferred to the
finalization step (`deep.rs:559–588`). Key differences from round 1:

1. `pre` is diagnosed on the round-1 mesh (`lib.rs:451`), so `pre.inconsistent_edges = 6 > 0`.
2. That arms the orientation pass at `lib.rs:602`: `pre.inconsistent_edges > 0 || removed_nm > 0
   || topology_removed`. `orient_consistent(&mut mesh)` (`lib.rs:603`;
   `crates/geom/src/orient.rs:23–101`) builds constraints for every edge with exactly two distinct
   faces (`orient.rs:32–39`), BFS-assigns face parity (`orient.rs:60–88`), and flips parity-1 faces
   (`orient.rs:90–96`). Probe trace: round 2 `after_dedupe: inconsistent=6` → `after_orient:
   inconsistent=0`; final deep actions include `reorient_faces 2` (the two flipped fill faces)
   (Appendix A.3 and CLI deep JSON A.2).
3. Everything else in round 2 is a no-op: dedupe found 0 (dup scan runs because
   `pre.inconsistent_edges > 0`, `lib.rs:546–550`); fin removal 0; dangling 0; fill is skipped
   because `fill_relevant` is false (`pre.boundary_edges = 0`, no faces removed, `lib.rs:657–662`)
   so the bad fill never runs again; bowtie split runs because `faces_changed` includes
   `orient.faces_flipped > 0` (`lib.rs:728–735`) but finds 0 multi-fan vertices; pinch split 0;
   normalize runs but flips 0 shells (volume positive); merge skipped (`overlap_relevant` false,
   `lib.rs:813–818`). Round 2's weld also removes one unreferenced vertex left by round 1
   (`remove_loose_vertices 1`; probe shows vertex 543 unused after round 1; verts 250007→250006),
   which is why the CLI artifact `post.vertices` is 250006.
4. `post` is now strict (`boundary=0, nm_edges=0, nm_vertices=0, inconsistent=0, degenerate=0,
   volume>0` → `strict_watertight`, `crates/geom/src/diagnose.rs:63–71`), so the deep loop breaks
   at `deep.rs:453–455` after `rounds = 2`.
5. Finalization re-validates with the kernel once (`deep.rs:562–583`) → `NoError (volume
   352046.595020)`, patches the first-round report (`deep.rs:492–494`, `patch_issues`
   `deep.rs:236–273`), recomputes counts/status (`deep.rs:595–645`) → `repaired`.

So deep round 2 is the recovery path the normal repair lacks: the orientation repair already
exists and works; it only runs when pre sees the inconsistency (`lib.rs:602`) or after pinch
splitting (`lib.rs:777`). It never runs after hole fill or bowtie splitting, which is the gap.
Note: with the current issue builder, round 2's `reorient_faces 2` does **not** appear as a
`flipped_normals` fixed issue in the deep JSON (deep carries round-1 issues, `deep.rs:400–402`,
`492–494`); §4 fixes that accounting.

---

## 3. General fix for DR8-T2

### 3.1 Fix the fill source bug (root cause)

- In `fill.rs::min_area_fill::reconstruct` (`fill.rs:121–149`), orient every triangle by loop
  combinatorial order: for interval `[i, j]` split at `k` (`i < k < j`), always push
  `[loop_verts[i], loop_verts[k], loop_verts[j]]`. Keep the projection only for choosing the
  triangulation/area, never for winding. (This is exactly what `pinch.rs::triangulate_loop` does
  at `pinch.rs:455–470`; `fan_fill` at `fill.rs:185–195` is also loop-order correct.)
- In the CDT branch (`fill.rs:290–303`), orient triangles by loop-index cyclic order too (sort the
  three `idx` values, map through `loop_verts`) instead of `if area2 > 0`. Spade's `inner_faces`
  iteration order is not a winding contract.
- Label the fact we exercised: on dragon, both bad loops were accepted by the `min_area_bad_cdt`
  fallback because the projected quad was folded (CDT returned 3 tris for n=4, rejected by
  `patch_is_loop_triangulation` at `fill.rs:319–321`); both then hit the orientation bug. Also
  tests in `fill.rs` (`concave_hole_triangulates_inside_polygon`, `fill_avoids_existing_interior_chords`)
  don't cover non-planar/folded projections; add a synthetic non-planar hole regression.

### 3.2 Validate patches by winding, not just counts

- Extend `patch_is_loop_triangulation` (`fill.rs:161–182`) and/or `fill_patch_is_valid`
  (`lib.rs:1545–1582`) to check direction:
  1. Each boundary loop edge `(loop[i], loop[i+1])` must appear in the patch exactly once, in the
     **loop direction** (which `boundary_loops` defines as opposite the existing adjacent face's
     traversal, `geom/src/loops.rs:16–23`). Equivalently, patch traversal is opposite the mesh
     edge's directed `EdgeRec` (`crates/geom/src/edge.rs` records `dir` per face).
  2. Each internal patch diagonal must appear once in each direction (globally consistent patch).
  3. Keep existing checks: no duplicate face keys, every touched edge total == 2, allowed balanced
     pinch (existing==2 && add==2) (`lib.rs:1556–1580`).
  `fill_patch_is_valid` currently only has `edge_counts`/`face_keys`; pass the mesh (or a directed
  boundary-edge map) so it can compare with the existing face's direction. Rejection should fall
  back to the fan/min-area path or fail the loop honestly with the existing warning
  (`lib.rs:718–723`) rather than append a conflicting patch.
- Split patches (bowtie/pinch) don't create faces or change winding; they only rewrite vertex ids
  in existing faces (`topology.rs:450–452`, `pinch.rs:362–379`). Their invariant is "face vertex
  order unchanged"; still covered by the post-pass orientation restore below.

### 3.3 Restore winding consistency after every topology-changing pass

Preferred implementation: reuse `fettle_geom::orient_consistent` (`crates/geom/src/orient.rs:23–101`)
— it is already the right algorithm:

1. Build the edge table (`build_edges_masked(mesh, None)`, `orient.rs:28`). For each edge with
   exactly two distinct incident faces, add adjacency pair `(f, g)` with constraint
   `flip[f] XOR flip[g] = (f.dir == g.dir)` (`orient.rs:32–39`) — same traversal direction means
   exactly one face must flip; opposite direction means both or neither.
2. BFS/DFS over each edge-connected face component; seed parity 0 (`orient.rs:66–88`) and set
   `parity[nb] = parity[f] XOR need_flip`. This chooses one orientation for the whole component.
   Edges with 1 face (boundary) or >2 faces (non-manifold) carry no constraint; self-fold edges are
   skipped.
3. Record parity contradictions (`orient.rs:83–85`; `OrientStats.contradictions`) — these are
   non-orientable links (Möbius-like) or unresolved non-manifold pinches. Do not loop; a
   deterministic BFS tree leaves the minimum-conflict residual for the tree chosen; those
   conflicting edges must remain visible rather than being silently "fixed".
4. Flip every face with parity 1 by swapping its two trailing vertices (`orient.rs:90–96`). Whole
   connected components can also be flipped wholesale (parity XOR 1) without changing consistency;
   only the global inside/outside sign changes. `normalize_shell_orientation`
   (`orient.rs:265–310`) then chooses outward for closed face-components by signed volume, so run
   **orient first, normalize after**.
5. For non-orientable components: record `contradictions` and let the post-diagnose residual drive
   the D-F8-3 blocking issue. If desired, a bounded greedy pass could try flipping a face that
   reduces conflicting-edge count, but never spin: the honest outcome is "some conflicts remain",
   reported.

Where it must run (all in `repair_with_control_impl` unless noted):

- **After fill (#5)** — either unconditionally after the fill block (`lib.rs:655–724`) or
  unconditionally right before post-diagnose. Fixing fill orientation + validation means the
  common case needs 0 flips; the orient pass is the defense that makes the invariant hold even if a
  patch is later added by another route.
- **After bowtie split and pinch split (#6)** (`lib.rs:726–789`). Today `orient2` runs only inside
  `if pinch_splits > 0` (`lib.rs:766–789`); make it run whenever `filled_loops > 0 || split > 0 ||
  pinch_splits > 0 || orient.faces_flipped > 0` (or simply once after both split passes).
- **After shell merge (#8)** (`lib.rs:811–822`): `merge_overlapping_shells` replaces the whole mesh
  with kernel union results (`lib.rs:1845–1855`); re-run orientation/validation when
  `merge_groups > 0`.
- **Deep sliver collapse**: `collapse_sliver_triangles` (`deep.rs:23–114`) welds/removes vertices
  and triangles between rounds (`deep.rs:405–424`); if `collapsed > 0`, re-run orient (or at least
  rely on the next repair round's pre-diagnose; final round has no next repair, so validate/orient
  before the final diagnose at `deep.rs:429–437`/finalization).
- **`pinch.rs::repair_pinches_with_control`** has its own boundary fill (`pinch.rs:788–828`) and
  never calls `orient_consistent` after it; its `triangulate_loop` is combinatorial so it is safe
  today, but validating/orienting there keeps the invariant for future fill changes.
- Run before `normalize_shell_orientation` (`lib.rs:791–809`) and before
  `diagnose_welded_polled`/kernel validation (`lib.rs:824–854`). In the deep loop, round 2 already
  naturally benefits because each round calls the same pipeline.
- `orient_consistent` is a monolithic pass with no cancellation polling; on dragon it is fast
  (existing step-4 call), but for the added call consider a `ctl`-polled wrapper like the existing
  `topology.rs` wrappers if cancel-ack latency matters (implementation note, INFERRED).

### 3.4 Fill/split patch invariants (summary)

A fill patch must satisfy: (i) boundary loop edges traversed once in loop direction = opposite the
existing adjacent face's directed edge; (ii) every internal edge traversed once each direction;
(iii) topology counts as `fill_patch_is_valid` already enforces; (iv) after appending, whole-mesh
orientation is consistent (verified by an orient pass or assertion). A split patch must satisfy:
face vertex order unchanged, only vertex-id substitution; no new edges/faces; count invariant
preserved. After either, `post.inconsistent_edges == 0` unless the mesh is genuinely non-orientable,
in which case report it as blocking remaining (§4).

---

## 4. Honest accounting (D-F8-3 / D9)

### 4.1 Current defect

- The `flipped_normals` issue is built only if **pre** had orientation problems:
  `if pre.inconsistent_edges > 0 || pre.inverted_shells > 0` (`crates/repair/src/lib.rs:941–994`).
  When pre = 0 and post = 6, no issue exists.
- Then D9 counts are computed over `issues` (`lib.rs:1457–1466`): `issues_fixed_count = 4`,
  `issues_remaining_count = 0`, `issues_flagged_count = 0`, `issues_found = 4 + 0 + 0 = 4`;
  warnings exclude `unchanged` only. `strict_post = strict_watertight(&post)` is false
  (`lib.rs:1467`). Status: remaining == 0, strict_post false, fixed > 0 → falls to
  `partially_repaired` (`lib.rs:1485–1486`). Result: `issues_remaining: 0, watertight: false` —
  exactly what D-F8-3 forbids.
- The copy is also pre-bound: `count = count_winding_changes(&winding_ref, &mesh.tris)` compares
  only faces present in the pre-orient reference (`lib.rs:369–386`, `942`) so **new fill faces are
  ignored** (`flipped_faces = 0`); fallback `pre.inconsistent_edges + pre.inverted_shells`
  (`944–950`) would count **edges**, violating D11's face unit (`docs/phase1/ux.md:69–72`).
- `severity` is hardcoded `"warning"` (`lib.rs:978`), matching the vocabulary table
  (`docs/phase0/ux.md:58`, `docs/phase1/ux.md:72`) but not D-F8-3's "remaining **blocking**
  issue".

### 4.2 Recommended fix (a)

1. **Trigger on post as well as pre** in `repair_with_control_impl`:
   `let pre_orient = pre.inconsistent_edges > 0 || pre.inverted_shells > 0;`
   `let post_orient = post.inconsistent_edges > 0 || post.inverted_shells > 0;`
   `if pre_orient || post_orient { … }` at `lib.rs:941`. Also add `post.inconsistent_edges > 0`
   to the condition that runs orientation after topology passes (§3.3) so the blocked issue is
   only for genuinely residual conflicts or non-orientable links.
2. **Outcome:** if `post_orient` and no orientation repair progressed (`orient.faces_flipped == 0
   && norm.faces_flipped == 0` and no post-fill orient attempt flipped faces) → `unfixed`; if an
   attempt flipped some faces but residual remains → `partial`. If `!post_orient` and pre had it →
   `fixed` (existing behavior). This maps onto D9: `partial`/`unfixed` count as `issues_remaining`.
3. **Severity:** `blocking` for the residual entry (`post_orient`), per D-F8-3. Keep the existing
   `warning` wording for the legacy pre-fixed-only case if tests pin it, or (cleaner) change the
   vocabulary row to `blocking` and update copy to `(blocking)`; that is a UX/vocab change:
   `docs/phase0/ux.md:58` currently `flipped_normals … warning`; `docs/phase1/ux.md:72` D11
   currently says `Found {n} flipped faces (warning) …`. Recommend @ux-designer/tech-writer update
   the row/copy for residual blocking; use one unit **faces** in `count`, `found`, `fixed`, and
   Result.
4. **Count in faces, including post-introduced faces:** for post_orient with remaining, compute
   distinct active faces incident to `post.inconsistent_edges` (on dragon = **2** faces: 500027,
   500039) plus faces in inverted shells if `post.inverted_shells > 0` (or count shell faces);
   put `inconsistent_edges: 6`, `inverted_shells: 0` in `detail`. Do not use edge count as
   face count (`lib.rs:947` fallback should also be fixed to a face count; keep raw edge count in
   detail). Suggested copy (house pattern):
   - FOUND: `Found {n} flipped faces (blocking) — faces point inward or have conflicting winding,
     so inside and outside are wrong.`
   - Could not fix: `Could not fix: {n} flipped faces (blocking) — {post_inconsistent} conflicting
     edge(s) and {post_inverted} inside-out shell(s) remain after repair. Still inside/outside is
     wrong. Try: run deep repair or inspect non-orientable connections.`
   - Fixed: keep `Fixed: reoriented {n} faces.`
5. **D9 arithmetic with this issue:** normal dragon repair (without the §3 fix) becomes:
   - issues: `open_holes` fixed, `duplicate_shells` fixed, `nonmanifold_edges` fixed,
     `nonmanifold_vertices` fixed, `flipped_normals` **unfixed** (blocking, count 2) = 4 fixed,
     1 remaining, 0 flagged → `issues_found = 5`, `issues_fixed = 4`, `issues_remaining = 1`,
     `warnings = 0`. `5 = 4 + 1 + 0` holds; advisory `unchanged` entries stay excluded
     (`docs/phase1/ux.md:44–49`). `status`: remaining > 0 & fixed > 0 → `partially_repaired`
     (`lib.rs:1469–1474`); `result.watertight` false matches. Exit 1.
   - Deep run with the same accounting: round 1 produces the 5 issues incl. flipped_normals
     unfixed; `patch_issues` (`deep.rs:236–273`, `residual_for` line 131 maps flipped_normals to
     `post.inconsistent_edges + post.inverted_shells`) patches it to `fixed` with
     `fixed_message` (`deep.rs:154–157`) when final post is 0; deep recomputes
     `found = fixed + remaining + flagged` and status (`deep.rs:595–645`) → 5 found, 5 fixed, 0
     remaining, `repaired`. Also extend `patch_issues` detail-key updates (`deep.rs:245–249`,
     `259–263`) to update `inconsistent_edges`/`inverted_shells`/`faces` if present instead of
     only `remaining`/`boundary_edges`/`intersecting_pairs`.
6. **Also fix the three duplicate recompute/report sites:**
   - **CLI `recompute_status`** (`crates/cli/src/main.rs:458–509`) already counts
     partial/unfixed as remaining and uses `fixed + remaining + flagged`; with the new issue it
     stays honest. But **`artifact_issue`** (`crates/cli/src/main.rs:322–456`) has an
     `inconsistent_edges` branch at `385–402` that emits `flipped_normals` severity `"warning"`,
     **count = edges**, copy `"Found {n} inconsistent edge(s) (warning) …"` — violates D11 face
     unit and D-F8-3 blocking. Change to blocking, face count (requires carrying the re-read mesh
     or a face count in `Artifact`; `Artifact` only stores `diag` today, `main.rs:278–282`), and
     add an `inverted_shells` branch. **`reconcile_report`** only calls `artifact_issue` when
     `report.result.watertight && !artifact.strict` (`main.rs:538`); broaden to whenever
     `!artifact.strict` (dedupe by category) so an exported-artifact-only winding failure is
     always a remaining issue; otherwise `recompute_status` can again produce
     `issues_remaining: 0` with `watertight: false`.
   - **Engine duplicate status recompute** in `add_export_self_intersection_issue`
     (`crates/scene/src/engine.rs:275–345`, called on every UI repair at `engine.rs:1359`): it
     recomputes counts (`310–332`) and sets `let status = if remaining > 0 { … } else { "repaired" }`
     (`334–342`) — i.e. `remaining == 0` always becomes `repaired`, ignoring
     `report.result.watertight`. Mirror the repair/lib status logic (or extract a shared helper in
     `fettle_repair` used by lib/deep/cli/engine): `remaining > 0 → partial/could_not`;
     else if strict → repaired/flagged/clean/checked; else fixed > 0 → partially_repaired;
     else could_not_repair. As written it can label a non-watertight mesh `repaired`.
   - **`exec_repair`** (`crates/scene/src/engine.rs:1152–1157`) rejects with
     `"repair still has {remaining} remaining issue(s)"` when remaining > 0 or not watertight;
     with the new issue it now honestly fails transactionally for the CLI/command path instead of
     reporting a clean repair. (UI path uses `repair_for_ui`, which returns `Ok` partial +
     `RepairMeta`; see §5.)

**Vocab/copy checklist:** `docs/phase0/ux.md:58` row, `docs/phase1/ux.md:69–72` D11 copy,
`docs/phase3/ux.md:53–58` dialog status lines, `docs/user-guide.md:68–72`; `legacy_code` mapping
`flipped_normals → orientation` (`lib.rs:1441–1453`, `deep.rs:275–289`, `cli main.rs` artifact
issue uses category directly) unchanged.

---

## 5. `deep_offer` predicate (D-F8-1)

### 5.1 Fields available

`report_dialog(name: &str, meta: &RepairMeta)` (`crates/app/src/lib.rs:2573–2603`) sees only
`RepairMeta` (`crates/scene/src/engine.rs:87–102`): `before_tris`, `before_watertight`,
`before_volume`, `after_tris`, `after_watertight`, `after_volume`, `status`, `found`, `fixed`,
`remaining`, `warnings`, `remaining_category`, `item_lines`, `result_line`.

Facts relevant to the predicate:

- `after_watertight` is strict watertightness: computed as `strict_watertight(&after_diag)` where
  `after_diag = diagnose(&after_mesh)` (`engine.rs:1365–1366`; also `exec_repair` around
  `engine.rs:1264`). `strict_watertight` includes `inconsistent_edges == 0`
  (`crates/geom/src/diagnose.rs:63–71`), so on dragon `after_watertight` is already **false** even
  with `remaining == 0`. That alone would show the deep button once the predicate uses it.
- `status` carries `report.result.status` (`engine.rs:1266,1462,1491`): `clean` / `checked` /
  `repaired` / `flagged` / `partially_repaired` / `could_not_repair` (plus `failed` from
  `empty_report`, `lib.rs:197`) computed at `lib.rs:1469–1489` (and `deep.rs:616–637`).
- `remaining` is `report.result.issues_remaining` (`engine.rs:1269,1465,1494`).
- `RepairMeta.warnings` is `report.result.warnings` (`engine.rs:1270,1466,1495`), which counts
  only issues with outcome `unchanged` (`lib.rs:1463`; deep `deep.rs:610–614`; CLI
  `cli main.rs:476–484`). It is **not** the top-level `report.warnings: Vec<String>` where the
  kernel rejection string is pushed (`lib.rs:845`); on the baseline dragon run
  `result.warnings = 0` while top-level `warnings = ["Kernel rejected repaired mesh: mesh is not
  closed and manifold"]`. Do not use `meta.warnings` to detect kernel rejection.
- Kernel validity is **not on `RepairMeta`**, and the UI repair path explicitly sets
  `validate_with_kernel: false` (`engine.rs:1331–1335`, comment: UI reports strict watertightness/
  issue counts, not kernel status, to keep the tail cancellable). So today's UI cannot observe
  "kernel rejected but diagnostics clean"; CLI does validate the kernel (`RepairOptions` default
  `validate_with_kernel: true`, `lib.rs:268`; limit 6,000,000 tris, `lib.rs:269`).
- No `strict_watertight` field is needed separately: `after_watertight` already is strict. A
  `kernel_valid`/`kernel_rejected` field *is* needed to honor the kernel arm of D-F8-1; add
  `kernel_rejected: bool` (or `kernel_valid: Option<bool>` + `kernel_checked: bool`) computed as
  `report.kernel_checked && !report.kernel_valid` in all three `RepairMeta` constructors
  (`engine.rs:1259–1274`, `1455–1479`, `1484–1508`). Decide with product whether to enable kernel
  validation in `repair_for_ui_with_cancel` (cost/latency: warning only — measure before enabling;
  CLI does it within its run) or accept that kernel-only rejections remain unobservable in UI;
  the other arms catch dragon and all strict-watertight failures.

### 5.2 Proposed exact predicate

Add a shared method on `RepairMeta` (so sync, async and tests use one rule):

```rust
impl RepairMeta {
    pub fn deep_offer(&self) -> bool {
        self.remaining > 0
            || !self.after_watertight
            || !matches!(self.status.as_str(), "clean" | "checked" | "repaired" | "flagged")
            || self.kernel_rejected
    }
}
```

This is equivalent to D-F8-1: `remaining > 0` OR not watertight (strict) OR status not a clean
outcome (`partially_repaired`, `could_not_repair`, `failed`, any unknown) OR kernel rejected;
`flagged` is wrong-unit-scale with strict watertight true, which does not need deep repair
(`lib.rs:1478–1479`). For beauty, also `!matches!(status, …)` subsumes explicit
`partially_repaired`/`could_not_repair` and catches `failed`.

### 5.3 Every place that must change

1. `crates/scene/src/engine.rs:87–102` — add `kernel_rejected: bool` (or `kernel_valid:
   Option<bool>`/`kernel_checked`) + the `deep_offer()` method; set the new field at the three
   constructors: `engine.rs:1259–1274` (`exec_repair`), `1455–1479` (UI success/undoable) and
   `1484–1508` (UI partial/no-apply).
2. `crates/app/src/lib.rs:2601` — `report_dialog`: replace `deep_offer: meta.remaining > 0` with
   `deep_offer: meta.deep_offer()`.
3. `crates/app/src/lib.rs:2549–2551` — sync `act_repair` only opens the dialog when
   `meta.found > 0 || meta.warnings > 0`; add `|| meta.deep_offer()` so a non-clean outcome with
   zero counted issues still shows the report + offer (D-F8-1: never hide recovery behind a counter).
4. `crates/app/src/lib.rs:3254–3256` — async `poll_async` open condition
   `kind == BusyKind::DeepRepair || meta.found > 0 || meta.warnings > 0`; add
   `|| meta.deep_offer()`.
5. Error-path dialog construction (sync `app/src/lib.rs:2560–2563`, async
   `app/src/lib.rs:3342–3355`, see §6) sets `deep_offer: true` directly (no `RepairMeta` exists).
6. `crates/app/src/lib.rs:1489–1496` `dialog_layout_key` already hashes `deep_offer` and
   `before.len()/after.len()` (lengths 0 for error dialog still distinguish state); no logic
   change, but update if `RepairReportDlg` fields become `Option<String>`.
7. `crates/app/src/lib.rs:8864–8887` renderer: already gates the button on `d.deep_offer` and
   disables it while `self.busy.is_some()` (`dialog_secondary_button_enabled(..., !busy_now)`,
   lines 8875–8886), satisfying D-DR-1; no change needed beyond any struct/field adjustment.
8. Tests: `crates/app/tests/ui_t8.rs:88–95` and `556–565` construct `RepairReportDlg` literals
   (update if fields change); add widget tests for each state (clean/no offer, partial with
   offer, could-not with offer, error with dialog+offer — DR8-T4/DR8-T3).

---

## 6. Error-path dialog (D-F8-2)

### 6.1 Current dead-end

- Sync `act_repair`: `Err(e) => { let msg = capitalize(&sentence(e.message)); self.set_status(msg,
  true); }` (`crates/app/src/lib.rs:2560–2563`) — red status only; no dialog, no deep offer.
- Async worker `start_async_repair` encodes `Err(e) => Err(e.message)` (`app/src/lib.rs:3187–3190`)
  and `poll_async` `Err(raw)` maps to status only (`app/src/lib.rs:3342–3355`). Target name is no
  longer in scope inside the branch, but `Worker.err_cmd` was built as
  `Command::Repair { targets: Some(vec![name]), thickness_mm: 0.8 }` (`app/src/lib.rs:3198–3201`);
  extract the name from `cmd` (or add `target_name: Option<String>` to `Worker`).
- `repair_for_ui_with_cancel` only returns `Err` from target resolution before repair starts
  (`single_object` at `engine.rs:1326`; e.g. nothing selected / no object id / group error);
  repair-result failures return `Ok(RepairUiOutcome::Done)` with a partial `RepairMeta`
  (`engine.rs:1306–1313`). So before/after metrics are genuinely unavailable in the `Err` case.
- `RepairReportDlg` fields: `title, before, after, items, result, target_name, deep_offer`
  (`app/src/lib.rs:426–436`). Renderer draws `before`, `after`, separator, items, separator,
  strong `result` unconditionally (`app/src/lib.rs:7790–7799`); `Close` copies the result line
  minus `"Result: "` to status (`app/src/lib.rs:8868–8873`).

### 6.2 Exact construction for the error state

Define a helper, e.g.:

```rust
fn repair_error_dialog(name: &str, sentence_msg: &str) -> RepairReportDlg {
    RepairReportDlg {
        title: format!("Repair report — \"{name}\""),
        before: String::new(),          // omitted by renderer (metrics unknown)
        after: String::new(),           // omitted by renderer
        items: vec![sentence_msg.to_string()],
        result: format!("Result: Could not repair — {sentence_msg}"),
        target_name: Some(name.to_string()),
        deep_offer: true,
    }
}
```

- `sentence_msg` is the existing capitalized, period-terminated sentence: sync
  `capitalize(&sentence(e.message))` (`app/src/lib.rs:2560–2561`); async
  `map_engine_error(&cmd, &raw)` (for `Command::Repair` it falls through to the default branch
  `sentence(raw)` + first-char uppercase, `app/src/lib.rs:2155–2160` — same text).
- `before`/`after`: use empty strings (or change fields to `Option<String>`; either way the
  renderer must **omit** those lines and ideally the first separator when both are empty — D-F8-2:
  "if before/after metrics are unavailable, omit those lines rather than show zeros"). Renderer
  change at `app/src/lib.rs:7790–7799`:
  `if !d.before.is_empty() { ui.label(&d.before); }` and same for `after`; skip separator if both
  empty.
- `items`: exactly one line = the plain error sentence (capitalized, ends with `.`) — no
  `Found:`/`Fixed:` prefixes, no invented counts, no `0`/empty volume.
- `result`: exact `Result: Could not repair — {sentence_msg}` (single trailing period). `Close`
  then shows `Could not repair — {sentence_msg}` in status.
- `title`: `Repair report — "{name}"` (house copy, `docs/phase3/ux.md:53`; works for Deep repair
  errors too — dialog type is the same).
- `target_name: Some(name)` so `Try deep repair (slower)` launches
  `start_async_repair(name, true, 5, 600.0)` (`app/src/lib.rs:8883–8886`); `deep_offer: true`
  enabled while not busy.
- Sync wiring: in the `Err(e)` arm (`app/src/lib.rs:2560–2563`), keep
  `self.set_status(msg.clone(), true)` (red line may stay per D-F8-2) and set
  `last_report = Some(repair_error_dialog(name, &msg))` (name is the loop's `&String`).
- Async wiring: in `Err(raw)` (`app/src/lib.rs:3342–3355`), after mapping `cmd` and `msg`, if
  `matches!(kind, BusyKind::Repair | BusyKind::DeepRepair)` and a target name can be extracted
  from `err_cmd`, set `self.dialog = Some(Dialog::RepairReport(repair_error_dialog(&name, &msg)))`.
  Do not open for `BusyKind::Boolean`; cancellation is already filtered by the generation/cancel
  guard (`app/src/lib.rs:3227–3241`) and no dialog should appear for a user cancel (also guard
  `raw == "repair was cancelled"` defensively).
- No zero metrics; remaining status line stays error-styled; `deep_offer` true so a retry/deep run
  can still be attempted (may fail honestly). Tests should assert title, single item line, exact
  `Result: Could not repair — …`, absence of `Before:`/`After:`, presence/enabled state of
  `Try deep repair (slower)` on both sync and async paths.

---

## 7. Other latent issues visible in this data

1. **`post.watertight = true` vs `result.watertight = false`.** `Diagnostics.watertight` is set
   only by `boundary_edges == 0 && non_manifold_edges == 0` (`crates/geom/src/diagnose.rs:183`;
   polled copy `crates/repair/src/topology.rs:141`), so `post.watertight` is true with 6
   inconsistent edges and non-manifold vertices/degenerate/negative-volume also excluded.
   `result.watertight` uses `strict_watertight` (`lib.rs:1467,1505`), which additionally requires
   `non_manifold_vertices == 0`, `inconsistent_edges == 0`, `degenerate_triangles == 0`,
   `volume > 0` (`crates/geom/src/diagnose.rs:63–71`). The JSON therefore shows both
   `post.watertight: true` and `result.watertight: false` on the same mesh; any consumer using
   `post.watertight` as printable is wrong. Rename/document `post.watertight` as edge-watertight,
   or make `Diagnostics.watertight` strict (check existing consumers/tests). Also
   `kernel_status` appends `"; mesh is edge-watertight but kernel-invalid"` whenever edge counts
   are zero (`lib.rs:852–854`), producing the contradictory string
   `"mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"` reported.
2. **Found-vs-fixed count mismatches (count semantics):**
   - `open_holes`: pre `boundary_loops` on the welded input = 5 (`lib.rs:455–462`), used as
     `found` count (`lib.rs:888–938`); `filled_loops` = 7 after dedupe/fin removal increased
     boundary edges 19 → 23 → 27 (`probe`), so `Fixed: filled 7 open holes` contradicts
     `Found 5 open holes` (`cli_repair.out`; baseline JSON). `detail` only carries pre
     `boundary_edges: 19` and `triangles_added: 13`; add `pre_holes: 5` / `filled_loops: 7`, and
     word fixed as closing the found plus loops exposed by cleaning (e.g. "fixed 5 open holes
     (7 boundary loops closed, 13 triangles added)").
   - `nonmanifold_edges`: fixed copy says `"removed 7 fin/excess triangles, filled 7 holes"`
     (`lib.rs:1143–1155`), attributing all 7 fill loops to this issue; 5 holes pre-existed (and
     dedupe changed boundaries too). Reword to separate fins removed from loops filled.
   - `nonmanifold_vertices`: `Found 5 non-manifold vertices` (pre) vs `Fixed: separated 7 bowtie
     vertices` (`lib.rs:1226–1230`; action count 7). Probe shows 7 multi-fan vertices after
     fill/fin removal (193,195,198,243,256,297,363) — 2 arose during repair. `detail.separated=7`
     is honest but the fixed sentence should not present 7 as if found 5.
   - `issues_found = 4` is the count of issue categories (D9), not holes/vertices; the fixed
     sentences' counts should use the issue's unit consistently.
3. **Kernel rejection is invisible to counters and UI.** `kernel_valid=false` produces a
   top-level `warnings` string only (`lib.rs:845`); `result.warnings` counts unchanged issue
   entries (`lib.rs:1463`), and `RepairMeta.warnings` copies `result.warnings`
   (`engine.rs:1270,1466,1495`), so baseline has `kernel_valid=false` with `result.warnings=0`.
   The CLI `recompute_status` also overwrites `result.warnings` from issue counts
   (`cli main.rs:476–484`). Additionally the UI path sets `validate_with_kernel: false`
   (`engine.rs:1331–1335`), and when skipped for that reason `kernel_status` says
   `"skipped (mesh above validation limit)"` (`lib.rs:849–850`) even though the mesh (500,040) is
   below the 6,000,000 limit (`lib.rs:269`) — the message conflates disabled-by-option with
   above-limit. Consume top-level `warnings`/`kernel_valid` explicitly; add a `kernel_*` field to
   `RepairMeta` for §5; fix the skipped message if option disabled.
4. **Deep report under-reports what round 2 fixed.** Deep JSON has `issues_found=4,
   issues_fixed=4` and `actions_taken` incl. `reorient_faces 2` and `remove_loose_vertices 1`,
   but no `flipped_normals` issue (baseline deep JSON; `deep.rs:400–402` keeps round 1's issue
   list, `deep.rs:492–494` only patches existing categories via `patch_issues`
   `deep.rs:236–273`). With §4's post accounting, round 1 would list `flipped_normals` unfixed
   and `patch_issues` would flip it to fixed; without the fill source fix, deep JSON would then
   honestly show 5 found / 5 fixed.
5. **CLI `post` describes the exported artifact, not the in-memory mesh.** `reconcile_report`
   replaces `report.post` with the re-read binary-STL diagnostics (`crates/cli/src/main.rs:575–579`),
   so `post.input_vertices = 1,500,120` (soup 3×500,040), `post.vertices = 250,006` (round-2 weld
   dropped unreferenced vertex 543; probe in-memory round 1 has 250,007 with 1 unused id 543), and
   the volume differs in the last digits from the in-memory probe. That is intentional (P1-D
   honesty), but consumers comparing `pre`/`post` must know `post` is artifact-level. Also
   `reconcile_report` runs `artifact_issue` only when `report.result.watertight && !artifact.strict`
   (`cli main.rs:538`), and its inconsistent-edges branch uses warning severity / edge count /
   "inconsistent edge" wording (`cli main.rs:385–402`), inconsistent with D11/D-F8-3; fix in §4.
6. **`strict_watertight` omits an `inverted_shells` check.** `strict_watertight`
   (`crates/geom/src/diagnose.rs:63–71`) checks `volume > 0.0` (total) but not
   `inverted_shells == 0`; a file with one positive shell and one inverted shell could pass
   strict. D-F8-3 explicitly requires counting post `inverted_shells > 0` as a blocking remaining
   issue, so the accounting fix catches it regardless; consider whether strict's definition
   should also include `inverted_shells == 0` (coordinate ruling D5 test expectations).
   Related: `kernel_valid` and `self_intersections_checked` are not parts of `strict_watertight`;
   for >50k meshes self-intersections are not checked (`SELF_INTERSECTION_MAX_TRIS = 50_000`,
   `crates/geom/src/diagnose.rs:14`; `topology.rs:133`), so baseline `self_intersections_checked =
   false` on dragon (500,037 tris). Kernel validation on CLI is the remaining geometry check; the
   UI disables it (`engine.rs:1331–1335`).
7. **Deep `remove_loose_vertices 1` is cosmetic but watch it:** round 1 leaves unused vertex 543
   (after duplicate/fin removal); round 2's weld reports and drops it (`remove_loose_vertices 1`,
   verts 250007→250006). Not a defect, but explains the vertex-count delta between in-memory probe
   and CLI artifact `post.vertices=250006`.

---

## Appendix A — Evidence commands and key output

### A.1 Input verification
```
$ sha256sum /home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl
16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253  .../dragon_head_1.stl
$ stat -c '%s' .../dragon_head_1.stl
25001934
```

### A.2 Release CLI reproduction (binaries built 2026-12-24/25 at baseline `362807b`)
```
$ ./target/release/fettle repair .../dragon_head_1.stl --json researcher/cli_repair.json
exit=1  (own wall 4.131 s; coordinator baseline 2.09 s, PLAN.md:14)
result: {"status":"partially_repaired","triangles":500040,"watertight":false,
"volume_mm3":352046.9277377454,"issues_found":4,"issues_fixed":4,"issues_remaining":0,"warnings":0}
post: boundary_edges=0 non_manifold_edges=0 non_manifold_vertices=0 duplicate_faces=0
      inconsistent_edges=6 inverted_shells=0 post.watertight=true  pre.inconsistent_edges=0
kernel_valid=false kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"
warnings=["Kernel rejected repaired mesh: mesh is not closed and manifold"]
actions: remove_duplicate_faces 3, remove_nonmanifold_faces 7, fill_holes 7, split_bowtie_vertices 7
issues: open_holes blocking 5 fixed; duplicate_shells warning 3 fixed;
        nonmanifold_edges blocking 7 fixed; nonmanifold_vertices blocking 5 fixed
stdout excerpt:
Found 5 open holes (blocking) — ...
Fixed: filled 7 open holes (13 triangles).
...
Found 5 non-manifold vertices (blocking) — ...
Fixed: separated 7 bowtie vertices ... (small inward offset ...)
Warning: Kernel rejected repaired mesh: mesh is not closed and manifold
Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.

$ ./target/release/fettle repair .../dragon_head_1.stl --deep --json researcher/cli_deep.json
exit=0
result: status=repaired triangles=500040 watertight=true volume_mm3=352046.59502020566
        issues_found=4 issues_fixed=4 issues_remaining=0 warnings=1
deep: {rounds: 2, watertight: true, elapsed_s: 5.9}
post.inconsistent_edges=0 kernel_valid=true kernel_status="NoError (volume 352046.595020)"
actions: ..., remove_loose_vertices 1, reorient_faces 2
issues: (same 4 fixed) + thin_walls warning 19 unchanged
```
(Own CLI counts match the coordinator baseline JSON `repair_baseline.json` / `deep_baseline.json`;
wall times vary with load.)

### A.3 Stepwise scratch probe (exact pipeline copy + per-pass diagnostics/edge dumps)
Probe crate: `/home/sheppe/.hermes/cache/scratch/fettle-dragon/researcher/probe/` (copy of
`crates/repair/src/*.rs` at baseline + env-gated prints; never committed). Command:
`PROBE_DEBUG=1 ./target/release/probe .../dragon_head_1.stl` (and `--deep`):
```
[probe] after_dedupe: tris=500034 verts=250000 boundary=23 nm_edges=7 inconsistent=0 manifold=750028 max_inc=4
[probe] after_nonmanifold: tris=500027 verts=250000 boundary=27 nm_edges=0 inconsistent=0 manifold=750027 max_inc=2
[probe] after_orient: tris=500027 verts=250000 boundary=27 nm_edges=0 inconsistent=0 manifold=750027 max_inc=2
[probe] after_dangling: tris=500027 verts=250000 boundary=27 nm_edges=0 inconsistent=0 manifold=750027 max_inc=2
[probe] fill path=min_area_bad_cdt n=4 raw=[[195, 196, 193], [194, 195, 193], [193, 196, 194]]
[probe] FILL loop [193, 194, 195, 196] -> tris [[193, 196, 194], [194, 195, 196]]
[probe] fill path=cdt n=3
[probe] FILL loop [203, 198, 205] -> tris [[205, 203, 198]]
[probe] fill path=min_area_forbidden n=4 raw=[[241, 234, 242], [243, 241, 242]]
[probe] FILL loop [241, 234, 242, 243] -> tris [[241, 234, 243], [234, 242, 243]]
[probe] fill path=min_area_forbidden n=4 raw=[[247, 267, 265], [256, 265, 267]]
[probe] FILL loop [265, 247, 267, 256] -> tris [[265, 247, 256], [247, 267, 256]]
[probe] fill path=cdt n=4
[probe] FILL loop [297, 303, 301, 304] -> tris [[303, 301, 297], [304, 297, 301]]
[probe] fill path=cdt n=4
[probe] FILL loop [359, 355, 363, 358] -> tris [[358, 359, 363], [355, 363, 359]]
[probe] fill path=min_area_bad_cdt n=4 raw=[[522, 524, 521], [525, 521, 524], [524, 522, 525]]
[probe] FILL loop [521, 522, 524, 525] -> tris [[521, 522, 525], [522, 525, 524]]
[probe] after_fill: tris=500040 verts=250000 boundary=0 nm_edges=0 inconsistent=6 manifold=750060 max_inc=2
[probe] after_fill inconsistent edge (193,194): ... face 68 [186, 194, 193] fill=false | face 500027 [193, 196, 194] fill=true
[probe] after_fill inconsistent edge (193,196): ... face 71 [186, 193, 196] fill=false | face 500027 [193, 196, 194] fill=true
[probe] after_fill inconsistent edge (194,196): ... face 500027 [193, 196, 194] fill=true | face 500028 [194, 195, 196] fill=true
[probe] after_fill inconsistent edge (522,524): ... face 219 [524, 522, 526] fill=false | face 500039 [522, 525, 524] fill=true
[probe] after_fill inconsistent edge (522,525): ... face 500038 [521, 522, 525] fill=true | face 500039 [522, 525, 524] fill=true
[probe] after_fill inconsistent edge (524,525): ... face 221 [524, 527, 525] fill=false | face 500039 [522, 525, 524] fill=true
[probe] after_bowtie: tris=500040 verts=250007 boundary=0 nm_edges=0 inconsistent=6 manifold=750060 max_inc=2
[probe] bowtie vertex v=193 fans=2 incident=6  (likewise 195,198,243,256,297,363; 7 total)
[probe] split_nonmanifold: new_vertices=7 nonmanifold_vertices=7
[probe] after_pinch: ... inconsistent=6
[probe] after_normalize: ... inconsistent=6
[probe] after_merge: ... inconsistent=6
FINAL status=partially_repaired tris=500040 pre_ie=0 post_ie=6 bnd=0 nm=0 nmv=0 deg=0 dup=0 inv=0
      vb=352046.9277361428 kernel_valid=false kernel_checked=true
      kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"
FINAL mesh verts=250007 unused=1 ids=[543]
```
Min-area `area2` trace (same probe; `pts2` basis from Newell normal):
```
[probe] min_area tri i=0 k=1 j=3 area2=-1.948758e-3 verts=(193,194,196)
[probe] min_area tri i=1 k=2 j=3 area2=2.840633e-2 verts=(194,195,196)
[probe] min_area tri i=0 k=1 j=3 area2=1.688086e-2 verts=(521,522,525)
[probe] min_area tri i=1 k=2 j=3 area2=-1.653087e-3 verts=(522,524,525)
```
Deep trace (`--deep`):
```
[probe] after_fill: ... inconsistent=6          (round 1)
[probe] after_bowtie: ... inconsistent=6
[probe] after_dedupe: tris=500040 verts=250006 ... inconsistent=6   (round 2)
[probe] after_nonmanifold: ... inconsistent=6
[probe] after_orient: tris=500040 verts=250006 ... inconsistent=0
[probe] after_fill / bowtie / pinch / normalize / merge: ... inconsistent=0
DEEP summary: DeepRepairSummary { rounds: 2, watertight: true, elapsed_s: 6.914 (probe build) }
FINAL status=repaired ... pre_ie=0 post_ie=0 ... vb=352046.5950201754 kernel_valid=true
kernel_status="NoError (volume 352046.595020)"
action remove_loose_vertices 1
action reorient_faces 2 : Reoriented 2 faces so shared edges run in opposite directions.
```

### A.4 Surgical probe (fill orientation only changed to loop index order)
```
[probe] fill path=min_area_bad_cdt n=4 ... (raw now loop-order oriented, still rejected 3 != 2)
[probe] FILL loop [193, 194, 195, 196] -> tris [[193, 194, 196], [194, 195, 196]]
[probe] FILL loop [521, 522, 524, 525] -> tris [[521, 522, 525], [522, 524, 525]]
[probe] after_fill: tris=500040 verts=250000 boundary=0 nm_edges=0 inconsistent=0 ...
[probe] after_bowtie: tris=500040 verts=250007 boundary=0 nm_edges=0 inconsistent=0 ...
FINAL status=repaired tris=500040 pre_ie=0 post_ie=0 bnd=0 nm=0 nmv=0 deg=0 dup=0 inv=0
      vb=352046.5950201754 kernel_valid=true kernel_checked=true
      kernel_status="NoError (volume 352046.595020)"
```
This isolates the entire normal-repair failure to the two orientation flips in `min_area_fill`.

---

## Appendix B — Key code citations (HEAD `180f4c5`)

- Pipeline order: `crates/repair/src/lib.rs:5–16`; main body `lib.rs:436–860`.
- Pre-diagnose / pre holes: `lib.rs:451`, `455–462`.
- Dedupe: `lib.rs:543–575`; fin removal `lib.rs:577–593`, `1647–1739`; dangling `lib.rs:620–653`.
- Orient condition/pass: `lib.rs:595–618`; post-pinch orient only if `pinch_splits>0`:
  `lib.rs:766–789`; bowtie split `lib.rs:726–749`; normalize `lib.rs:791–809`; merge
  `lib.rs:811–822`.
- Fill loop and append: `lib.rs:655–724` (`fill_loop_with_counts` call 685, validity guard 693,
  append 706); `fill_patch_is_valid` `lib.rs:1545–1582`.
- Fill orientation bug: `crates/repair/src/fill.rs:121–149` (`area2` sign branch 139–145);
  CDT branch `fill.rs:290–303`; undirected patch check `fill.rs:161–182`.
- Loop direction contract: `crates/geom/src/loops.rs:8–24`.
- Orientation algorithm: `crates/geom/src/orient.rs:23–101` (pairs 32–39, BFS 60–88,
  contradictions 83–85, flips 90–96); shell volume normalize `orient.rs:265–310`.
- Splits preserve face order: `crates/repair/src/topology.rs:450–452`; bowtie offset
  `topology.rs:429`; pinch split `crates/repair/src/pinch.rs:362–379`; pinch fill loop-order
  reference `pinch.rs:455–470`.
- Watertight definitions: `crates/geom/src/diagnose.rs:63–71` (strict), `:183` (diagnostic flag);
  `crates/repair/src/topology.rs:141` (polled diagnostic flag).
- Issues/D9/status: `crates/repair/src/lib.rs:941–994` (flipped_normals, pre-only trigger),
  `lib.rs:1441–1456` legacy map, `1457–1489` counts/status/sources; kernel warning `lib.rs:831–854`.
- Deep loop: `crates/repair/src/deep.rs:363–464` (round opts 363–367, call 380–387, collapse
  405–424, strict break 453–455); `patch_issues` `deep.rs:236–273`; residual_for
  `deep.rs:128–146` (`flipped_normals` line 131); final status `deep.rs:595–645`; kernel/final
  `deep.rs:547–588`, `report.post` 654.
- `RepairMeta`: `crates/scene/src/engine.rs:87–102`; constructors `1259–1274`, `1455–1479`,
  `1484–1508`; `repair_for_ui_with_cancel` opts `1331–1335`; `single_object` error `1326`;
  `exec_repair` transactional failure `1152–1157`; `add_export_self_intersection_issue`
  `275–345` (duplicate status recompute `310–344`, `else repaired` 334–342; called `1359`).
- App UI: `RepairReportDlg` `crates/app/src/lib.rs:426–436`; layout key `1489–1496`; dialog size
  `1523`; `act_repair` `2508–2571` (async threshold 2533–2537, sync call 2543–2546, open condition
  2549–2551, Err 2560–2563); `report_dialog` `2573–2603` (deep_offer 2601); worker
  `start_async_repair` `3140–3212` (Err encode 3187–3190, err_cmd 3198–3201); `poll_async`
  `3214–3360` (cancel filter 3227–3241, open condition 3254–3256, Err 3342–3355); renderer
  `7790–7799`; close/button `8864–8887`; `map_engine_error` default `2155–2160`; `capitalize`/
  `sentence` `219–235`.
- CLI: `Artifact` `crates/cli/src/main.rs:278–312`; `artifact_issue` `322–456` (inconsistent branch
  385–402); `recompute_status` `458–509`; `reconcile_report` `511–581` (`artifact_issue`
  condition 538, post replacement 575–579).
- UX/vocab docs: `docs/phase0/ux.md:57–64` (`flipped_normals … warning` line 58);
  `docs/phase1/ux.md:44–49` D9 arithmetic, `69–72` D11 flipped_normals copy;
  `docs/phase3/ux.md:53–58` report dialog copy, `206–210` deep offer button/behavior;
  `docs/user-guide.md:68–72` repair/deep copy.
