# DR13-T0 — Research memo: DR9-F2 root cause, DR9-F1 cavity parity, Branch A integration

Researcher: @researcher. **Baseline confirmation:** the brief's code pin is `33eb9a8`
(phase3-fix12 PASS); current `main` HEAD is `ef24cab` = `33eb9a8` + fix13 docs/briefs only
(`git diff --stat 33eb9a8..ef24cab` shows only `docs/phase3-fix13/*`). All code citations and
measurements below are against a clean `git archive 33eb9a8` tree exported under scratch
(`/home/sheppe/.hermes/cache/scratch/fettle-fix13/researcher/repo-pin/`); no repo crates were
edited by this ticket. Deliverable: `docs/phase3-fix13/RESEARCH.md`.

Scratch probes (never committed): `…/fettle-fix13/researcher/pipeline/` (copy of
`crates/repair/src/*.rs` at `33eb9a8` with env-gated per-pass instrumentation and prototype
fixes), `…/probe/` (shell/parity/BVH probe), plus `…/owl_deep_pairs.csv`, `…/owl_patches.csv`,
and captured logs listed in Appendix A.

Pinned fixture hashes (matches PLAN/previous phases):
```
dragon_head_1.stl          16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253
dragon_repaired.stl        b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0
Owlbear_Cub_01_32mm.stl    36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df
owlbear_repaired.stl       b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf
owl_sub5_out.stl (fix9)    7fb8e09a6e9910dcb8c3b895d741c760255c4a647143b8f0bceead9af14ecf98
                           (tester gate output: fettle-bool/tester/gate_outputs/fix9_gate/probes/owl_sub5_out.stl)
```

---

## 0. Bottom line

1. **DR9-F2 — every one of the 270 net new owlbear pairs comes from repair passes, and the two
   dominant classes have different natures:**
   - **Fill (+234 in round 1, +18 in deep round 2 = 252 of 354 gross new pairs)** creates new
     patch triangles that cross **pre-existing** surface. 116 accepted holes add 174 triangles;
     **66–67 of 116 patches** create pairs: 207 patch-vs-old, 25 patch-vs-other-patch, 2 within
     one patch. 198 of the 207 patch-vs-old pairs hit an old triangle that was **already part of
     a pre-existing intersecting pair** (before fill: 734 pairs). Patches cluster in the
     pre-existing self-intersection zones (e.g. 3 patches at (-49.4,-6.7,7.4) create 45+23+20
     pairs; 47/84 3-vertex holes create 106 pairs). 84/116 holes are 3-vertex (one possible
     triangle); distances are tiny (median old-centroid-to-loop 0.011 mm, median min vertex
     distance 0.004 mm, median normal dot −0.70). `fill_patch_is_valid` is purely combinatorial
     (duplicate/edge counts) — no geometric check.
   - **Bowtie split (+87 new, −33 removed → net +54; 20 split vertices, 86 changed faces):**
     50 new pairs are between sibling fans of the same old bowtie vertex (one fixed fan, one
     moved fan; previously skipped by the shared-vertex rule) and 37 are moved fan vs a static
     non-incident triangle. The current offset is `diag*1e-4 * (1 + 0.25*new_vertices)` and the
     growth factor is **unbounded across the mesh** — measured moves 0.00256–0.02132 mm (median
     0.00996; median pair max-move 0.0173). Zero offset still leaves **32** pairs (all
     sibling-fan geometric crossings hidden by the shared-vertex rule); the offset itself
     accounts for the other 55. Constant 0.25× eps reduces moved-vs-static from 37 to 2 and
     normal-repair final 1037→1026; zero offset →1015.
   - **Pinch split (+15 new, 0 removed; 7 new vertices for 5 parents, 16 changed faces):**
     8 sibling shared-vertex, 3 sibling shared-edge, 3 moved-vs-static, 1 moved-moved; moves
     0.0024–0.00406 mm (`diag*1e-4` =0.00406). Zero offset removes 14/15 (normal final
     1037→1023; only ~1 pre-existing shared-edge crossing remains exposed); constant 0.25× eps
     saves 6 (1031). Many pinch pairs involve fill-patch-76 triangles (fill/pinch interaction).
   - **Recommended fixes:** bowtie — remove the `1+0.25*new_vertices` growth and validate a
     small constant offset (cap at ≤`diag*1e-4`, preferably choose direction/eps that minimizes
     new pairs while surviving f32 STL round-trip); pinch — shrink offset / validate; fill — add
     BVH candidate validation **plus** alternative-triangulation retry for diagnostic choice,
     **but do not reject bad patches by default**: prototype rejection of the 66/67 conflicting
     patches lowers normal pairs to 752–773 (≤785) yet leaves 238–243 boundary edges,
     `strict=false`, status partial (watertightness regression). Alternative triangulation
     (all polygon triangulations for loops ≤10; 1,658 candidate checks) fixes only **8 of 234**
     fill pairs; Steiner interior-point fans (±0.0005–0.1 mm) fix none further; rejection+
     alternative leaves 238 boundary edges. Full corpus target `post ≤785` with repair still
     watertight **cannot be met by planar fill validation alone** on owlbear; the 3-vertex holes
     in pre-existing intersections have only one flat triangle. Report fill residual honestly
     or budget a local remesh (out of R2 scope). Expected after bowtie+pinch fixes alone (fill
     unchanged): normal ~1,015–1,026 in-memory, deep ~+18 more (still >785); with fill
     validation choosing clean alternatives only: ~−8 pairs further.
2. **DR9-F1 — parity design works on clean nested geometry but the literal symmetric rule
   (`sign ≠ sign(depth)`) flags two tiny legitimate positive components in the owner fixture.**
   Measured: `owl_sub5_out.stl` has **5 closed shells** (main 1,599,948 tris +4,378.051 mm³;
   cavity 960 tris −267.997; three tiny positive shells 38/14/10 tris, ~2e-4/7e-6 mm³). Current
   `diagnose` says `inverted_shells=1` (cavity) and `normalize` flips 960 faces, 4,110.054→
   4,646.048. Strict symmetric parity (depth1 expected negative) classifies cavity **correct**
   but marks the two tiny positive depth-1 shells (38 and 14 tris) as inverted (2 mismatches).
   The independent tester checker (`tools/verify/check_mesh.py:493–521`) only classifies
   **negative-volume roots**: negative at odd depth = cavity; negative at even depth = inverted;
   positive shells are never flagged. Recommendation: adopt that **negative-root** parity rule
   (equivalent to "flip a negative shell only when its closed-shell containment depth is even";
   never flip positive shells). It yields `inverted_shells=0`, `cavity_shells=1`, 0 flipped
   faces, volume exactly 4,110.054449 for `owl_sub5_out`; synthetic 2-level, 3-level
   (solid-in-cavity-in-solid depth2 positive), disjoint, open-positive, open-negative (counts
   inverted, not cavity) and tangent-cavity fixtures pass. Cost of containment on 1.6M tris:
   ~0.8–2.0 s (BVH build for the enclosing closed shell; query ~ms; 1 shell → skip entirely;
   reuse one BVH for all negative shells). Consumers requiring parity: `geom/diagnose.rs:127–146`,
   `geom/orient.rs:265–310`, `repair/topology.rs:77–104`, `repair/lib.rs:998/1004/1050/1179–1255/1819–1880`,
   `repair/deep.rs:479/495/515`, `cli/main.rs:394–408`; no test asserts cavity-flip; update
   `repair_integrity.rs:41` expectations only if it gains a cavity fixture.
3. **Branch A — integration points and measured cost:** repair diagnoses run at
   `repair/lib.rs:643` (pre) and `:1066` (post) → **2 checks per normal repair**; deep adds
   `deep.rs:495` (one per round) and `deep.rs:542` (final; `:549` only when no round) → with
   owlbear's 2 rounds **7 checks**. Simulated raised bound (`SIM_A` in scratch pipeline):
   owlbear normal 16.48→30.05 s (+13.6 s, 2×6.8 s), deep 30.49→88.60 s (+58.1 s, 7×~8 s under
   load; isolated pair scan 6.23–6.33 s); dragon normal 4.70→8.85 s, deep 4.39→26.3 s (4 checks;
   isolated scan 2.91–2.98 s). Both owner repairs become `partially_repaired` with checked=true
   and blocking `self_intersections` (dragon 1,401 found/1,401 remain; owlbear 785 found/
   1,055 remain after fill). Two integration bugs exposed: (a) **thin-wall warnings vanish**
   because both thickness gates require `self_intersections == 0` (`repair/lib.rs:1664`,
   `deep.rs:566`) — SIM_A report has no `thin_walls` issue vs baseline 19 dragon / 223 owlbear;
   (b) owlbear pre/post counts differ (785→1,055) while the existing issue reports found 785
   and remaining 1,055 in one sentence (`lib.rs:1303–1363`): keep explicit both counts, and note
   `sync_self_intersection_disclosure` still compares triangles to the 50k constant
   (`lib.rs:469–470`) with the unchanged "above 50,000" sentence; above the new 2M bound that
   sentence becomes numerically wrong — confirm UX copy/bound key.
   Recommend an explicit `DiagnoseOptions` (legacy 50k/100k default; repair opts 2,000,000/
   100,000) threaded through `diagnose_welded_with` and `diagnose_welded_polled`;
   non-repair callers (`ops/booleans.rs:33/257/268`, `hollow`, `emboss`, `simplify`, `pinch`
   tests) keep legacy.

---

## A. DR9-F2 — repair-added intersecting pairs on the owlbear

### A.1 Reproduction and per-pass counts (pinned `33eb9a8`)

Probe pipeline copies `crates/repair/src/*.rs`, adds env-gated `find_intersecting_pairs`
checkpoints and captures per-pair CSV. Run on raw `Owlbear_Cub_01_32mm.stl` (weld → 1,599,871
tris, 799,901 verts, sha pinned above), both normal and `--deep` (`d.red` output
`owlbear_pipeline_deep.stl` = 1,600,010 tris, volume 4378.051474, watertight, deep rounds=2):

| stage | tris | pairs | delta | breakdown |
|---|---:|---:|---:|---|
| raw weld (`call_start`) | 1,599,871 | **785** | — | raw/pre |
| after dedupe/fins/orient (prior fix9 trace + count) | ~1,599,830 | 784 | −1 | dedupe removes 1 pair |
| after dangling (`before_fill`) | 1,599,830 | **734** | −50 | dangling removes 50 pairs |
| after **fill** (round 1) | 1,600,004 | **968** | **+234** | 116 patches, 174 tris added; 66–67 patches conflict |
| after **bowtie split** | 1,600,004 (+20 verts) | **1,022** | **+87 new / −33 dropped (net +54)** | 20 split parents, 20 new verts, 86 changed faces |
| after **pinch split** | 1,600,004 (+7 verts) | **1,037** | **+15** | 5 parents, 7 new verts, 16 changed faces |
| `repair_final` / after collapse | 1,600,004 | 1,037 | 0 | normal output has 8 boundary edges (1 loop len 8); status partially_repaired |
| deep round 2 `before_fill` | 1,600,004 (verts compacted to 799,883) | 1,037 | 0 | round 1 fill/bowtie/pinch not repeated |
| deep round 2 **fill** | 1,600,010 | **1,055** | **+18** | 1 patch (loop len 8, 6 tris); 17 patch-old +1 same-patch |
| deep round 2 bowtie/pinch/final | 1,600,010 | 1,055 | 0 | deep repaired, watertight, volume 4378.051474 |

Checkpoint scans took 5.7–7.8 s each in the deep run (two rounds, 14 checkpoints, 107.6 s total
including repair); isolated lifted pair scan 6.2–6.3 s at 1.6M (see fix9 memo §4). All pair
numbers are on the in-memory repaired mesh (STL export round-trip can differ by ~1e-2 pairs
only when offsets approach f32 resolution; see A.3).

### A.2 Classification of the 270 net new pairs (354 gross new − 50 dangling − 33 bowtie dropped −1 dedupe)

**Fill round 1 (+234, 66–67 patches):**

- Categories: **207 patch-vs-old**, **25 patch-vs-different-patch**, **2 within same patch**;
  **0 old-old** (no existing triangle moved in this pass). All pairs are strict `tri_tri_intersect`
  crossings (non-coplanar; duplicate faces/coplanar overlaps are excluded by the detector and
  `fill_patch_is_valid`).
- **198 / 207** patch-old pairs hit an old triangle that was **already in the before-fill pair
  set** (734 pairs); only 9 hit previously non-intersecting old triangles. The holes are in
  pre-existing self-intersection / thin-wall tangles, not clean surface.
- Patch geometry (`owl_patches.csv` + `owl_deep_pairs.csv`): 116 patches, 174 triangles; loop
  lengths: 84×(3 verts), 22×(4), 2×(5), 4×(6), 1×(8), 2×(9), 1×(10). Bad patches by loop length:
  47/84 loop3 (106 pairs touching), 11/22 loop4 (37), 2/2 loop5 (30), 4/4 loop6 (9),
  0/1 loop8, 2/2 loop9 (23), 1/1 loop10 (45). Top offenders: **patch 79** (loop10, 8 tris,
  45 pairs), **patch 113** (loop5, 3 tris, 23 pairs), **patch 80** (loop9, 5 tris, 20 pairs),
  all at (-49.44..-49.29, -6.76..-6.71, 7.35..7.44) mm — one of the biggest pre-existing
  intersection clusters from fix9; patch 0 (loop4) 7 pairs at (-61.67,-14.42,10.04); patch 93
  7 pairs at (-64.18,-18.48,17.14); patch 29 6 pairs at (-56.76,-11.06,3.68).
- Pair geometry (patch-old): centroid distance 0.0017–0.0809 mm (median 0.0169); min vertex
  distance 0.00010–0.032 mm (median 0.0040); old-centroid-to-loop 0.0011–0.0789 mm (median
  0.0110); patch triangle area median 4e-5 mm² (min 1e-6), old area median 3.5e-4 mm²; edge
  min median 0.0063 mm; normal dot median −0.699 (min −1.0, max +0.999): often nearly
  antiparallel opposite sheets across a microscopic thin-wall gap, sometimes perpendicular
  crossings. 84/116 loops are 3-vertex holes where only one flat triangle exists; for loop10/9/5
  patches in the cluster, the flat patch spans an open gap between already-crossing sheets and
  crosses many nearby triangles.
- Patch-vs-patch (27 pairs): 25 between different loops (their small bboxes overlap, e.g.
  patches 79/113/80 around the (-49.4,-6.7,7.4) cluster) and 2 within the 9-vertex patch 54
  (folded/non-planar loop). Old-old = 0.
- Deep round 2 fill **(+18)**: created after pinch leaves one 8-edge boundary loop; 1 patch
  (6 tris, 17 patch-old +1 same-patch), same mechanism at tiny scale (patch-old distance median
  0.0045 mm, old-centroid-to-loop median 0.0014 mm, all ≤0.0125 mm; loop len 8).

**Bowtie split (+87 new, −33 removed; net +54):**

- `topology.rs:279–454` `split_nonmanifold_vertices_polled`: 20 vertices with >1 fan; first
  fan stays on the original vertex, one new copy per additional fan (20 new verts, 86 changed
  faces). Offset = `dir * diag*1e-4 * (1 + 0.25*new_vertices)` where `dir = normalize(avg(neighbor
  verts of fan) − p_v)` (tangent-ish fan-inward direction, not surface normal), `diag`=40.611 →
  base eps 0.00406 mm; growth factor 1.0…5.75 → measured moves 0.00256–0.02132 mm (median
  0.00996; per-pair max move median 0.0173).
- Categories: **50 split_old_shared_vertex** (sibling fans of same old vertex, previously
  skipped by `shares_vertex`; one face unchanged, one moved: changed=(false,true) 32,
  (true,false) 18), **37 split_moved_static** (moved fan vs non-incident unchanged triangle),
  no both-changed/unclassified. Geometry: tiny triangles (areas ~1e-5–1e-3 mm², min edges
  0.0003–0.04 mm), centroid distance 0.002–0.047 mm, normal dot wide.
- **Zero-offset experiment** (`PROBE_BOWTIE_ZERO=1`): bowtie adds **32** pairs, all
  `split_old_shared_vertex` (no moved-static). These are **pre-existing geometric crossings**
  between bowtie fan triangles that were hidden only because the detector skips pairs sharing a
  vertex index; splitting vertex IDs makes them countable even without moving geometry. Offset
  therefore adds 55 (18 sibling +37 static) beyond the 32-pair geometry floor. Constant eps
  0.25× (`FLAT=1 EPS=0.25`, 0.001015 mm): bowtie +60 / −17 = net +43; +58 sibling +2 static;
  normal final 1,026 vs baseline 1,037. Current growth factor is the source of the >0.004 mm
  moves (up to 5.7×) and all 37 moved-static collisions.
- Interaction: 9 of 37 moved-static pairs hit fill-patch triangles (patch 72/92/67/…), so the
  bowtie fix should be evaluated with the same fill state; fill triangles are not moved but
  bowtie fan vertices adjacent to them are.

**Pinch split (+15 new, 0 removed):**

- `pinch.rs:208–375` `split_pinch_vertices`: 5 non-manifold-edge endpoint parents, 7 new
  vertices (one fan kept at original, 1–2 extra fans moved), 16 changed faces; offset =
  `fan_inward_dir * diag*1e-4` (0.00240–0.00406 mm measured). Categories: 8
  split_old_shared_vertex (7 sharing parent 1040), 3 split_old_shared_edge, 3
  split_moved_static, 1 split_moved_moved. Many involve fill patch 76 (a 6-vertex fill patch
  whose boundary edges became the pinch edge): fill/pinch interaction.
- **Zero-offset experiment:** normal final pairs 1,037→**1,023** (14 fewer), i.e. pinch's
  offset creates 14 of 15 pairs; ~1 pre-existing shared-edge crossing remains exposed by
  splitting. Constant 0.25× eps saves 6 (1,031). Pinch zero + bowtie zero → normal **1,001**
  (vs baseline 1,037); in-memory deep would add round-2 fill +18 → ~1,019.

### A.3 Candidate fixes per pass — cost, risk, safety, expected effect

#### Fill (candidate validation / retry / skip)

Gap confirmed: `fill_patch_is_valid` (`repair/lib.rs:2028–2065`) checks only degenerate indices,
duplicate face keys, and edge incidence counts (`existing + add == 2` or balanced pinch 4); it
never checks geometric intersection. `fill_loop_with_counts` (`fill.rs:249–386`) only avoids
existing interior chords (`forbidden_loop_diagonals`, `fill.rs:45–69`) and Spade conflicts; it
has no BVH query. Holes are projected to a best-fit plane and filled flat.

Prototype (scratch branch in `pipeline`): build one BVH over the before-fill mesh (1.6M tris,
**1.6–2.2 s**, 524,287 nodes) and test each candidate patch triangle against old mesh triangles
(skip shared vertex) plus previously accepted patch triangles, using the same
`tri_tri_intersect` as the detector; retry alternatives and reject/keep.

Measured options on owlbear normal repair (in-memory, no deep round 2):

| fill policy | result pairs | strict / boundary | notes |
|---|---:|---|---|
| baseline | 1,037 | false / 8 | baseline |
| `report` (validate, keep all) | 1,037 | false / 8 | flags **66–67 bad patches** (207 old +27 patch-patch pairs); BVH build + validation ≈ +2 s |
| `alt` (choose clean combinatorial triangulation if one exists; else keep) | 1,026 | false / **30** | only **8** pairs avoided (234→226); +2 tris from a pinched/no-clean loop; enumeration of all polygon triangulations n≤10 (1,658 candidate checks) + Steiner fan attempts (±0.0005–0.1 mm) found clean alternatives only for a couple of small patches; no clean alternative for loop79/113/80 or any 3-vertex hole |
| `alt_reject` (reject patch if no clean candidate) | **773** | false / **238** | 1,599,920 tris (84 fewer than baseline 1,600,004; reject-only 1,599,897); 238–243 boundary edges; repair outcome regresses from watertight deep to partial |
| `alt_steiner` (adds interior vertex fan offset ±d normal) | 1,026 | false / 30 | Steiner candidates never win for remaining bad loops (boundary-edge-adjacent crossings cannot be avoided by moving an interior point); same as alt |

Why validation cannot clear fill: 84/116 holes are 3-vertex (47 bad, 106 pairs touching), only
one triangle possible; 198/207 patch-old crossings hit triangles already intersecting each other
in the 734-pair pre-fill mesh; flat patch lies within ~0.08 mm (median 0.011) of old surface and
crossings often occur near the patch's boundary edges (bounded by fixed loop vertices). Closing
the holes is required for watertightness; rejecting them fails both the delta and the outcome
gate. Recommendation:
- Implement the BVH candidate validation in repair (build once per fill pass, update accepted
  patch triangles with a small list/query; cost ~1.5–2.2 s at 1.6M, negligible for small meshes)
  and use it to **prefer a clean alternative triangulation** when one exists and to log/count
  residual conflicting patches (honest note; per-patch diagnostics). Do **not** reject patches
  that would leave boundary edges in default repair; if the ruling demands `post ≤ 785`, that
  requires a local remesh/boolean of the pre-existing intersection clusters (or dropping tiny
  open fragments — bad patches are on the main component, comp 159,9948 tris), which is a larger
  R3+ change (risk to watertightness/volume).
- Also validate against previously accepted patches (the 27 cross/same patch pairs need it) and
  keep `fill_patch_is_valid` for topology/combinatorics.

#### Bowtie split

- Root cause: unbounded `1 + 0.25*new_vertices` growth (moves up to 0.021 mm, 5.7× base) and
  tangent-ish fan-inward direction pushes fan triangles across sibling/static tiny triangles;
  zero-offset exposes 32 pre-existing sibling crossings hidden by the shared-vertex skip.
- Candidate fix (recommended, low risk): in `topology.rs:428–429` replace the growth factor
  with a constant bounded offset ≤ `diag*1e-4` (or better choose per-fan the best of a few
  deterministic directions/eps scales: fan-inward, ±fan-normal, away from sibling fan centroid;
  verify candidate triangles against a local/full BVH just as fill validation; choose the
  smallest offset that clears siblings and survives STL f32, e.g. ≥ ~0.25× current eps =
  0.001 mm ≈ 260 f32 ULPs at coordinates ~50 mm). Keep first fan at original vertex (cheap,
  preserves topology).
- Expected effect: current new 87 (net +54) → constant-eps prototype new 60 / net +43 (normal
  final 1037→1026, saving 11); zero-offset floor is 32 new (normal final 1015, saving 22)
  because those 32 are genuine pre-existing crossings of sibling fans that become countable
  once vertex IDs split — an offset cannot eliminate geometry that already crosses; only
  separating fans far enough (larger offset/direction) or accepting the hidden-pre-existing
  class can. Tiny eps (0.01×) is not safe: in-memory final 1,046 and STL round-trip 1,059
  pairs due f32 rounding/non-monotonicity. If shipping only bound+flat: expected ~+43 net
  instead of +54 (saves ~11 pairs). If adding zero-offset/shared-position trick is not possible
  for STL persistence, document the 32-pair hidden-pre-existing class in the residual note.
- Risk/safety: moving split vertices modifies 86 triangles by ≤0.004 mm (well below thin-wall
  0.01 mm but visible to f32); validate with a local intersection check; keep deterministic;
  `weld_exact` must still see distinct positions after STL export (test round-trip counts).
- Cost: BVH validation once at bowtie pass (reuse same shell index? ~1.5–2 s 1.6M; or local
  AABB query over incident neighborhood cheaper) — prototype with full pair scan adds ~6 s if
  reusing existing scan; recommended local spatial hash within bbox expanded by eps.

#### Pinch split

- Root cause: same `fan_inward_dir * diag*1e-4` offset (0.00406 mm) moves second fan into
  sibling/adjacent triangles; zero-offset drops 14 of 15 new pairs (final 1023). Offset is
  necessary for STL weld persistence (copies at same coordinates merge on re-import).
- Candidate fix: same bounded/validated offset strategy (choose smallest offset that survives
  STL f32, or try direction/eps candidates that produce zero new crossings); keep first fan
  fixed. Expected new pairs ~1 (pre-existing shared-edge exposure) vs 15; normal final
  1,037→1,023 (saves 14); with 0.25× eps saves 6. Interaction with fill patch76: fixing fill
  first may remove some pinch pairs; re-measure after fill change.
- Risk: small offsets near f32 resolution; validate round-trip; no topology change, so low
  risk to watertightness.

#### Combined expected numbers (owlbear, in-memory; add ~f32 STL verification)

| scenario | normal final | deep final (adds round2 fill +18) | watertight? | meets D-F13-4 ≤785? |
|---|---:|---:|---|---|
| baseline | 1,037 | 1,055 | deep yes | no |
| bowtie flat 0.25× + pinch zero | 1,026 | ~1,044 | deep yes (unchanged) | no |
| bowtie zero + pinch zero | 1,015 | ~1,033 | deep yes | no |
| + fill alt (saves 8 in-memory) | ~1,018/1,007 | ~1,025–1,036 | deep yes | no |
| fill reject (no alt) + baseline other passes | 752–773 | not watertight (boundary 238) | no | yes pairs, fails outcome |
| fill reject + bowtie/pinch fixes | ~700–730 | not watertight | no | pairs yes, outcome no |

Dragon: 0 repair-added pairs (raw 1,401 → before fill/final 1,401; pair set unchanged); fill
does not apply (no boundary after fix? dragon repair raw boundaries 5 fixed by fill? Wait
dragon raw boundary 19, after repair 500,040; our fix9 bisect showed pairs unchanged 1401 at
all passes including fill; dragon's 14 fill triangles create no new pairs; expected 1,401
stays). Exact dragon final = 1,401.

### A.4 Recommended implementation pointers

- `repair/src/fill.rs` / `repair/src/lib.rs:855–915`: add a reusable `PatchIntersectionIndex`
  (BVH or spatial hash; build once per fill pass over existing mesh + accepted patch tris;
  expose `patch_conflicts(&self, mesh, tris)`); in `lib.rs:877–897`, call it before commit:
  try clean alternative triangulation (`alternate_loop_triangulations` for loops ≤10 already
  prototyped; fallback min-area/Spade candidates already exist), then choose clean or keep
  default with counted residual note; never leave holes open by default (unless explicitly
  product-approved). Update `fill_patch_is_valid` docs.
- `repair/src/topology.rs:428–429`: remove `1 + 0.25*new_vertices`; use bounded `diag*1e-4` or
  smaller + candidate direction/offset validation; expose a tiny `offset_validate` helper shared
  with pinch.
- `repair/src/pinch.rs:221, 325–340`: replace fixed `eps` with validated/minimal offset; keep
  first fan; record chosen offset in actions/detail for debugging.
- Add regression tests: per-pass pair count instrumentation on a small synthetic bowtie/pinch/
  fill fixture; owlbear/dragon probe tests (scratch corpus not committed). Honest residual
  wording if fill residual remains (report conflict count; don't hide).

---

## B. DR9-F1 — cavity parity design and verification

### B.1 Proposed semantics (with one important correction)

Shells: use the **edge-connected closed components** used by `normalize_shell_orientation`
(`face_components`, `geom/orient.rs:265–267`) so diagnose and normalize agree. A component is
closed iff it has no boundary edges within its faces; open components are **not** containers and
**not** cavities.

For each **closed** component `S` define `depth(S) = number of other closed components whose
enclosed region strictly contains a representative point of S`. Containment via
point-in-mesh ray parity on a BVH of the other component (Möller–Trumbore, 3 non-axis
directions; majority vote; multiple largest-triangle centroid samples; bbox prefilter; skip
shells whose bbox is not inside the candidate container). Expected sign:
`even depth → positive (outward)`, `odd depth → negative (cavity)`.

**Correction / recommendation:** the literal symmetric rule `inverted_shells = count(sign !=
expected)` flags positive shells nested at odd depth. That breaks the owner fixture and conflicts
with the independent checker:
- `owl_sub5_out.stl` has 3 tiny positive components (38, 14, 10 tris; volumes +0.000197,
  +0.000170, +0.000007 mm³); the 38- and 14-tri ones lie inside the main shell (depth 1).
  Strict symmetric parity counts them mismatched → `parity_inverted=2` (not 0), and normalize
  would flip 52 tiny faces, changing geometry.
- `tools/verify/check_mesh.py:493–521` only classifies **negative-volume roots**: negative at
  odd depth = `cavity_shells`, negative at even depth = `inverted_shells`; positive shells are
  never counted inverted (D-F9-15 wording: "only non-nested negative-volume shells count as
  inverted").
- Recommended rule: **a negative closed shell is a valid cavity iff depth is odd; a negative
  closed shell at even depth is inverted (flip); positive shells are never flipped/counted**.
  This preserves all positive embedded solids (owl_sub5_out 38/14/10-tri shells) and matches
  check_mesh. If a positive shell truly were an inside-out cavity, it is indistinguishable from
  a redundant solid-in-solid shell; safest to leave it (no volume corruption).

### B.2 Fixture measurements (`probe shells`, baseline `33eb9a8`)

Synthetic fixtures (nested spheres, `probe parity_tests`):
- 2-level outer r10 + inner r4 reversed → shells 2; depths 0/1; volumes +4187.45 / −257.44;
  current inverted=1; parity (negative-root) =0; strict true.
- 3-level outer + r7 cavity + r3 solid → depths 0/1/2; signs +/−/+; current=1; parity=0.
- 2 disjoint r5 solids → both depth0 positive; current=0; parity=0.
- open positive shell (one face removed): closed=false, depth0, not container, not cavity;
  current=0; parity=0.
- outer + open negative shell: open excluded as cavity; still counted inverted (negative at
  even/undefined depth) → current=1, parity=1 (matches "open shells are not cavities").
- tangent cavity (inner r4 centered z=−6 touches outer south pole): depth1 negative → cavity;
  current=1, parity=0 (samples away from tangency).
- coincident opposite spheres: negative shell geometrically coincident with positive shell;
  ray parity returned depth1 (cavity) in our prototype despite zero clearance — **ambiguous**;
  document: require strict clearance/agreement or treat coincident bboxes as ambiguous (do not
  flip either).
- embedded positive solid (outer r10 + inner r1 positive): depth1 positive; symmetric parity
  would flag 1; recommended negative-root parity =0 (matches check_mesh).

Real fixtures:
- `owl_sub5_out.stl` (sha `7fb8e09a…`): 1,600,970 tris; 5 closed edge-components:
  main 1,599,948 tris +4,378.051100; tiny 38 tris +0.000197; tiny 14 tris +0.000170; tiny
  10 tris +0.000007; **cavity 960 tris −267.997025** at bbox (-56.72,-17.82,7.98)-
  (-48.68,-9.78,16.02). Depths: main 0, cavity 1, tiny 38 & 14 depth1 (inside main), tiny 10
  depth0. Current `diagnose`: shells=5 inverted=1 vol=4110.054449 strict=true.
  Current normalize (`probe normalize`): flips 1 shell/960 faces, wall 0.54 s, vol **4,646.048498**
  (corruption). Negative-root parity: inverted=0, cavity=1, flips 0 faces, volume stays
  **4,110.054449**.
- `owlbear_repaired.stl`: 4 closed shells [1,599,948, 38, 14, 10] all positive; 0 current
  inverted; negative-root parity 0; strict. (Raw owlbear: 22 face components / 14 vertex
  shells, boundary 430, 5 negative components; open main not a container; negative closed
  tiny shells remain flagged; repair fixes to positive.)
- `dragon_repaired.stl`: 1 shell +352,046.595, depth0, current0, parity0; skip containment
  entirely when ≤1 closed shell.

Containment cost (`probe shells`; `face_components` + BVH build per closed shell + queries):
- 1.6M owlbear repaired: face components 1.17 s, BVH build 2.03 s, queries <0.01 s (variance
  0.79–2.03 s across runs; single main-shell BVH dominates).
- `owl_sub5_out`: components 0.76 s, BVH build 0.79 s, queries ~0.
- dragon: 0.29 s components + 0.46 s BVH (avoidable: 1 closed shell → return depth0 with no
  BVH); expected parity overhead ~0 for single-shell meshes, ~0.8–3.2 s on 1.6M multi-shell.
- Reuse one BVH per candidate container shell across all negative-shell queries; skip
  containment if no negative closed shells; strategy gives 5-shell and 17-shell cases same
  order (dominated by largest shell triangles, queries trivial).

### B.3 Consumers and tests

- `geom/src/diagnose.rs:127–146`: replace negative-volume `inverted` count with shared
  parity helper `shell_inversion(mesh, active)` returning `(inverted, cavities, volumes)`.
- `repair/src/topology.rs:77–104` (`diagnose_welded_polled`) duplicates the same volume loop
  and has a unit test comparing it to `diagnose_welded` (`topology.rs:469–482`); update both
  with the same helper/options so polled matches (and keep cancellation polling in the shell
  scan/BVH build).
- `geom/src/orient.rs:265–310` `normalize_shell_orientation`: compute face components + parity
  (reuse helper); flip only negative shells at even depth; `NormalizeStats` should report
  `shells_flipped = mismatches`, `inverted_shells = mismatches`, optionally `cavities` count;
  return early when no negative closed shell (no BVH cost); preserve open-shell behavior.
- `repair/lib.rs`: normalize call sites `:998–1004` (gated `pre.inverted_shells > 0` — a valid
  cavity now has inverted=0 so no trigger; if faces_changed triggers, parity keeps cavity) and
  `:1050` after shell merge; issue logic `:1179–1255` (uses inverted_shells/messages) now only
  reports real mismatches; `count_unoriented_faces` `:1819–1880` flags faces in negative-volume
  shells (`if post.inverted_shells >0`) — must flag only parity-mismatched shells, not valid
  cavities, when both coexist; `residual_post_issue` `:1978–2001` wording uses inverted_shells;
  `cleanup_boolean_output` `:327–340` inherits parity through deep repair (verify fix9 booleans
  cleanup cavity case: parity prevents the 4,110→4,646 volume corruption; note cleanup can still
  reintroduce intersections, separate issue from fix9).
- `repair/deep.rs`: normalize after sliver collapse `:479–490`; round signature includes
  `diag.inverted_shells` `:515`; `patch_issues` / residual_for / partial_message inverted fields
  `:135, 198–205, 250–310` — all read parity-aware Diagnostics automatically; no logic change
  beyond helper.
- `cli/src/main.rs:394–408` wording "flipped normals"/inverted_shells benefits directly.
- Tests: `crates/repair/tests/repair_integrity.rs:41` asserts positive fixture
  `inverted_shells==0` (still passes); no existing test encodes cavity-flip. Add unit tests for
  diagnose parity (2/3-level, disjoint, open, tangent/coincident), normalize volume preservation
  on synthetic + owl_sub5 fixture, polled equality with full options, cleanup cavity preservation.
  Note current tester `check_mesh.py` definition is negative-root only — align implementation
  with it so independent verification passes.

### B.4 Edge cases to document

- Depth counts **other closed shells strictly containing a sample point of this shell**
  (including nested solid-in-cavity-in-solid → depth2 positive).
- Two disjoint solids: both depth0 positive.
- Open shells: not closed, never containers, never cavities; negative open shell remains
  counted inverted (expected positive at depth0) per D-F13-3 "open shells are not cavities".
- Touching/coplanar shells: sample points away from contact; our tangent test (1 point contact)
  classifies correctly; require multiple samples + 3 ray directions majority; if ambiguity
  (samples disagree / zero clearance / coincident bbox+samples on boundary), do **not** flip or
  classify as cavity (safe default), record ambiguous; coincident opposite shells are undefined
  in pure B-rep and should not be silently flipped.
- Self-intersecting containing shell: ray parity is still a deterministic point-classification
  but "inside" can be surprising; valid owner cavity shell is clearly inside main sphere cut
  (fine). If containment parity disagrees across samples, leave sign unchanged.
- Shell components: use edge-connected `face_components` consistently in diagnose/normalize;
  bridge/fix `vertex_components_masked` vs face components where count differs (bowties).

---

## C. Branch A — integration points, bounds, and cost

### C.1 Call graph and check counts

From `crates/repair` at `33eb9a8`:
- `repair_with_control_impl` (called by `repair_with_options`, `repair_with_control`,
  `repair_with_deadline`):
  - **pre** `diagnose_welded_polled(&mesh, ctl)` at `repair/lib.rs:643`
  - **post** `diagnose_welded_polled(&mesh, ctl)` at `repair/lib.rs:1066`
  → **2 checks per normal pass** (plus `diagnose_welded(&Mesh::default())` empty input at
  `:194`, irrelevant).
- `deep_repair_with_control` (`repair/deep.rs`):
  - per round: calls `repair_with_options/with_deadline` → 2 checks/round
  - after `collapse_sliver_triangles`: `diagnose_welded_polled(&mesh, &ctl)` at `deep.rs:495`
    → +1/round
  - final: `diagnose_welded_polled(&final_mesh, &final_ctl)` at `deep.rs:542` (or welded input
    at `:549` if no round) → +1
  → **N rounds = 3N+1 checks**; owlbear baseline deep rounds=2 → **7 checks**; dragon rounds=1
  → **4 checks**.
- Non-repair callers that must keep 50k/100k legacy cost:
  `ops/src/booleans.rs:33` (`check_solid`), `:257/268` (`finish`), `ops/src/hollow.rs` and
  `emboss.rs` (diagnose on operands/results), `ops/src/lib.rs:77` (`is_strict_solid`),
  `ops/src/settle.rs:97`, `repair/src/simplify.rs:108/223/230/252` (simplify can keep legacy;
  not in D-F13-1 scope), `repair/src/pinch.rs` standalone public `repair_pinches` tests
  (`:835/951`), `geom` public `diagnose` default must stay 50k for existing tests/benchmarks.
- `repair/src/topology.rs:133–139` is the only other `count_self_intersections` gate; it must
  receive the raised options. `pinch::repair_pinches` has its own diagnose calls but is not
  used by the main repair pipeline (uses `split_pinch_vertices`), keep legacy unless desired.

### C.2 Proposed `DiagnoseOptions` API

```rust
// fettle_geom::diagnose
pub const SELF_INTERSECTION_MAX_TRIS: usize = 50_000;  // legacy default
pub const SELF_INTERSECTION_MAX_PAIRS: usize = 100_000;
#[derive(Clone, Copy, Debug)]
pub struct DiagnoseOptions {
    pub self_intersection_max_tris: usize,
    pub self_intersection_max_pairs: usize,
}
impl Default for DiagnoseOptions {
    fn default() -> Self { Self { self_intersection_max_tris: SELF_INTERSECTION_MAX_TRIS,
                                 self_intersection_max_pairs: SELF_INTERSECTION_MAX_PAIRS } }
}
impl DiagnoseOptions {
    pub fn repair() -> Self { Self { self_intersection_max_tris: 2_000_000,
                                     self_intersection_max_pairs: 100_000 } }
}
pub fn diagnose_with(mesh: &Mesh) -> Diagnostics; // unchanged legacy
pub fn diagnose_welded_with(mesh: &Mesh, opts: &DiagnoseOptions) -> Diagnostics;
pub fn diagnose_with(mesh: &Mesh, opts: &DiagnoseOptions) -> Diagnostics; // if needed
```
Repair-specific polled equivalent:
`topology::diagnose_welded_polled(mesh, ctl, opts: &DiagnoseOptions)`; keep the existing
`diagnose_welded_polled(mesh, ctl)` wrapper with default options for tests/equality, or update
unit test to compare `diagnose_welded_with(opts)` vs polled with same opts. `repair` call sites
(`lib.rs:643,1066`, `deep.rs:495,542,549`) pass `RepairOptions`-derived or
`DiagnoseOptions::repair()`; `DiagnoseOptions` can be a field on `RepairOptions` if simplification
is wanted. Keep pair cap 100,000; if hit, `self_intersections` reports 100,000 and checked=true
(future note if needed: "≥100,000" not currently distinguished). Above 2,000,000 tris leaves
`self_intersections_checked=false` and Branch B disclosure applies.

### C.3 Places assuming `self_intersections == 0` / checked / dirty flags

- **Thin-wall gates (must change):** `repair/lib.rs:1664` (`normal` repair thickness) and
  `repair/deep.rs:566` (`deep` final thickness) both require `self_intersections == 0`.
  With Branch A, both owner meshes have residual intersections, so `thin_walls` vanishes:
  confirmed by SIM_A reports — baseline dragon has thin_walls 19, owlbear 223; SIM_A report has
  no `thin_walls` issue despite `RepairOptions.wall_thickness_mm = Some(0.8)`. Remove the
  self_intersections condition (keep `strict_watertight` + `!scale_warning`); thin-wall check
  is independent of self-intersection.
- **Disclosure note:** `repair/lib.rs:464–479` (`SELF_INTERSECTIONS_UNCHECKED_NOTE`,
  `sync_self_intersection_disclosure`) checks `!checked && triangles > 50_000` and the sentence
  says "above 50,000 triangles". With repair check bound 2M, a >2M mesh is unchecked and emits
  a false "50,000" sentence; and for 50k–2M checked meshes note is suppressed correctly. Decide
  whether to update sentence to 2,000,000 or keep threshold wording generic (D-F13-1 says
  disclosure stays unchanged above bound; flag to UX/coordinator — current sentence is
  numerically wrong above 2M).
- **Overlap merge trigger:** `repair/lib.rs:1026` adds `(pre.self_intersections_checked &&
  pre.self_intersections > 0)` to `overlap_relevant`; with Branch A this is true for both owner
  files, calling `merge_overlapping_shells` (`lib.rs:2245–2251`), which early-returns when
  `tris > overlap_merge_max_tris` (500,000, `:270`), so dragon 500,040/owl 1.6M skip with no
  cost. For 50k–500k self-intersecting inputs Branch A now triggers the shell BVH scan/merge
  path (extra cost; verify intended; it only merges cross-shell groups).
- **Deep loop:** `deep.rs:506–520` breaks on `strict_watertight` (ignores self_intersections)
  so Branch A does not loop forever; residual intersections are reported via `patch_issues`
  using `residual_for("self_intersections") = post.self_intersections` (`deep.rs:136–140`).
- **Issue copy/count mismatch:** `repair/lib.rs:1303–1363` uses `pre.self_intersections` as
  count/found and `post.self_intersections` only inside the "Could not fix" sentence. For
  owlbear pre=785, post=1055: issue count=785, text says "Could not fix: 785 self-intersections
  — overlapping shells were not merged (1055 intersecting pair(s) remain)"; `patch_issues`
  (`deep.rs:271–302`) rewrites copy for `self_intersections` on deep; need expose both real
  counts (`found` pre / `remaining` post) and avoid misleading "overlapping shells were not
  merged" for intra-shell residue (D-F13-2: counts must match real pair counts; copy wording
  for intra-shell).
- **Other checked/zero consumers:** `scene/src/engine.rs:270–290`
  `add_export_self_intersection_issue` returns early if report already has residual issue or
  `!d.checked` (export recheck uses default diagnose 50k, so >50k checked false; report now has
  issue so first guard returns; fine). `app/src/lib.rs:1370–1382` `should_open_repair_report`
  opens on `!checked`; Branch A checked true but `found>0`/`warnings>0` opens report for owner
  files; >2M unchecked still opens (Branch B). `cli/main.rs:555–585` artifact recheck uses
  diagnostics; report already has issue; fine. `scene/src/engine.rs:1281/1447/1469` copy
  `self_intersections_checked` into RepairMeta; report dialog shows checked state.
- **`strict_watertight`** (`geom/diagnose.rs:63–71`) ignores self-intersections; no change
  needed; keep battery of watertight checks/strict status separate from clean self-intersection.

### C.4 Measured Branch A simulation (scratch `SIM_A=1` raises polled gate in copy)

| fixture | baseline wall (pipeline) | SIM_A wall | checks | delta | Branch A report |
|---|---:|---:|---:|---|---|
| dragon raw repair normal | 4.70 s | 8.85 s | 2 | +4.2 s | checked=true, self_int=1401, boundary0, status **partially_repaired**, issue `self_intersections blocking count=1401 unfixed`, **thin_walls missing** (baseline 19) |
| dragon raw repair deep | 4.39 s | 26.3 s | 4 | +21.9 s wall (user 19.4 vs 4.2; loaded host) | checked=true, 1401, rounds=1 watertight, status partially_repaired, thin_walls missing |
| owlbear raw repair normal | 16.48 s | 30.05 s | 2 | +13.6 s | checked=true, self_int=1037, boundary8, status partially_repaired, issue count785 unfixed, thin_walls missing (baseline 223) |
| owlbear raw repair deep | 30.49 s | 88.60 s | 7 | +58.1 s | checked=true, self_int=1055, boundary0 watertight, status **partially_repaired**, rem=1 (self_intersections unfixed), thin_walls missing |

(Caveat: wall times noisy under concurrent team builds; isolated pair scans 2.91–2.98 s @500k,
6.23–6.33 s @1.6M. Projected overhead from check counts: dragon normal +~6 s/deep +~12 s;
owlbear normal +~12.6 s/deep +~44–58 s; against existing 3.5/23.4 s CLI budgets still well
under 300 s. `deep.rs` final diagnosis duplicates the last round's diag — one could skip it when
no change, saving one check (~6 s at 1.6M), but keep behavior exact if not implemented.)

---

## D. Answers (compact)

**A — DR9-F2 mechanism + recommended fix + expected numbers**
- 270 net new pairs (354 gross): fill r1 +234, bowtie +87 new/−33 old (net54), pinch +15, fill r2
  +18; −50 dangling, −1 dedupe. Fill pairs: 207 patch-old (198/207 on old triangles already in
  pre-fill pairs), 25 patch→different patch, 2 same patch; 67 bad patches/116, 105 pairs touching
  3-vertex holes, top patches 79/113/80 at (-49.4,-6.7,7.4) (45+23+20). Bowtie: 50 sibling-shared
  vertex +37 moved-static, unbounded offset growth 0.0026–0.0213 mm; zero offset leaves 32
  hidden pre-existing sibling crossings. Pinch: 8 vertex/3 edge sibling +3 static +1 moved-moved;
  zero offset removes 14/15. Fix: bowtie remove `1+0.25*new_vertices`, bound/validate small
  offset (flat 0.25× saves 11; zero saves 22; floor 32 hidden pre-existing); pinch shrink/validate
  offset (zero saves 14, floor ~1); fill add BVH candidate validation + clean-alternative retry
  (saves only 8/234 with all polygon triangulations + Steiner; rejection → pairs 752–773 but
  boundary 238–243, not watertight) and do not reject patches in default repair; report fill
  residual honestly or budget local remesh. Expected owlbear deep: baseline 1,055; with
  bowtie+pinch fixes + fill unchanged ~1,033–1,044 in-memory (still >785); with fill alt ~1,025;
  `post≤785` cannot coexist with watertight planar-fill on this fixture (3-vertex holes in
  pre-existing intersection zones).

**B — parity design + counts/cost**
- Depth = number of other closed shells containing representative point (5 largest-triangle
  centroids, 3 ray dirs majority, BVH + bbox prefilter); use edge-connected closed components;
  open excluded as containers/cavities. Recommended **negative-root rule** (flip negative shell
  iff even depth; positive never flipped; matches tester `check_mesh.py` and D-F9-15) rather than
  strict symmetric sign(depth) which flags 2 tiny positive depth1 components in owlbear.
  Fixtures: synthetic 2/3-level, disjoint, open pos/neg, tangent, embedded-pos pass; coincident
  opposite ambiguous → leave unchanged. `owl_sub5_out`: 5 shells, cavity 1 (960 tris,
  −267.997), tiny positives 38/14/10; current inverted1/normalize flips 960 faces volume
  4,110.054449→4,646.048498; parity inverted0, cavities1, 0 flips, volume preserved. Cost
  0.8–2.0 s BVH at 1.6M + face_components (reuse); skip if ≤1 closed shell/no negative.
  Consumers: diagnose.rs 127–146, topology.rs 77–104, orient.rs 265–310, repair lib/deep
  normalize/gates/issues/count_unoriented_faces; no old-sign test except positive invariant.

**C — Branch A call sites + cost**
- Normal 2 checks (lib:643, 1066); deep 3N+1 (adds deep:495/round and 542 final; 549 fallback):
  owlbear deep N=2 →7 checks, dragon N=1 →4. SIM_A measured owlbear normal 16.5→30.1 s (+13.6),
  deep 30.5→88.6 s (+58.1); dragon normal 4.7→8.9 s, deep 4.4→26.3 s (loaded host; isolated pair
  check 2.9 s @500k / 6.3 s @1.6M). Both become `partially_repaired`, checked=true, blocking
  self_intersections (dragon 1401/1401, owl 785/1055). Must fix: thin-wall gates lib:1664 &
  deep:566 (SIM_A loses thin_walls 19/223); found vs remaining count/copy mismatch 785→1055 and
  "overlapping shells" wording; disclosure sentence still 50k threshold vs 2M bound; overlap
  merge trigger lib:1026 benign >500k skip. Implement `DiagnoseOptions {max_tris:2_000_000,
  max_pairs:100_000}` explicitly for repair; non-repair callers keep 50k/100k. Optional skip
  final duplicate diag saves one check.

---

## Questions (numbered, with recommended default)

1. **D-F13-4 target vs watertight fill** — Our measurements show fill r1+r2 +252 pairs are
   geometrically unavoidable with planar patch validation (3-vertex holes inside pre-existing
   self-intersection/thin-wall zones; rejecting opens 238–243 boundary edges). Recommended
   default: implement bowtie/pinch offset fixes (repair adds 0 from those passes modulo 32
   pre-existing hidden sibling crossings), add BVH validation + clean-alternative retry to fill
   as diagnostics/choice, report the remaining fill residual honestly, and widen the D-F13-4
   acceptance from "post ≤785" to "post ≤ baseline − bowtie/pinch savings (~1,010–1,050) +
   documented residual", or explicitly charter a local remesh/boolean for the fill clusters as a
   follow-up. Confirm whether watertight outcome or ≤785 is the hard constraint.
2. **Parity strict-symmetric vs negative-root** — D-F13-3's literal "sign-vs-depth mismatch"
   flags two tiny positive depth-1 shells in `owl_sub5_out`/`owlbear_repaired` (inverted_shells
   becomes 2, normalize would flip 52 faces). Recommended default: negative-root semantics
   (only negative closed shells checked; odd depth = cavity valid, even = inverted; positive
   unchanged), matching tester `check_mesh.py` and D-F9-15 wording. Confirm this is the intended
   reading of D-F13-3.
3. **Branch A disclosure + copy** — Bound 2,000,000 makes `SELF_INTERSECTIONS_UNCHECKED_NOTE`
   ("above 50,000 triangles") technically wrong for >2M meshes; and owlbear pre/post counts
   differ (785 found / 1,055 remain after fill). Recommended default: keep explicit both counts
   in the blocking issue ("Found 785 …; 1,055 remain after repair"), wire thin_walls independent
   of self_intersections, and update/confirm the >2M disclosure sentence/threshold with UX
   (code stays `self_intersections_unchecked`). Also confirm whether to retain
   `merge_overlapping_shells` trigger via pre.self_intersections on 50k–500k meshes.

## NEXT (for the engineer)

1. **DR9-F1 (R1, self-contained):** implement shared negative-root parity helper
   (`shell depth` via edge components + closed check + BVH ray parity on negative shells,
   sample points 5 largest centroids, 3 dirs majority, ambiguous→leave), use in `diagnose_with/
   diagnose_welded_with`, polled topology, and `normalize_shell_orientation`; update
   `count_unoriented_faces`; verify synthetic + `owl_sub5_out` (volume 4,110.054 preserved,
   inverted 0, cavity 1), polled==full tests, fix9 boolean cleanup cavity case.
2. **Branch A (R1):** add `DiagnoseOptions` (legacy 50k/100k default; repair 2M/100k) and thread
   through `repair/lib.rs:643,1066`, `deep.rs:495,542,549`, `topology.rs:23–139`; remove
   `self_intersections == 0` from thickness gates (`lib.rs:1664`, `deep.rs:566`); fix issue
   count/copy for pre≠post (785→1,055) and intra-shell wording; keep non-repair callers legacy;
   confirm disclosure wording above 2M with coordinator/UX.
3. **DR9-F2 (R2 after ruling):** bowtie remove unbounded growth (`topology.rs:428–429`) and
   bound/validate a durable small offset (flat 0.25× prototype saves 11 pairs, zero floor 32
   hidden pre-existing crossings); pinch reduce/validate offset (`pinch.rs:221,325–340`; zero
   saves 14); fill add reusable BVH candidate validation + clean-alternative retry
   (`lib.rs:855–915`, `fill.rs`) but keep rejecting patches OFF by default pending Q1; add
   round-trip/f32 and per-pass regression tests; update expected owlbear numbers per ruling.

---

## Appendix A — Commands / evidence (scratch only)

Probe builds (all path-deps to `repo-pin` = `git archive 33eb9a8`):
```
$S=/home/sheppe/.hermes/cache/scratch/fettle-fix13/researcher
git archive 33eb9a8 | tar -x -C $S/repo-pin
(cd $S/pipeline && cargo build --release)   # copy of crates/repair/src + probe.rs hooks
(cd $S/probe && cargo build --release)      # shell/parity/compcsv probe
```
Deep owlbear per-pass instrumentation (14 checkpoints, 107.6 s):
```
PROBE_PASSES=1 PROBE_CSV=$S/owl_deep_pairs.csv \
  ./pipeline/target/release/pipeline Owlbear_Cub_01_32mm.stl --deep --save $S/owlbear_pipeline_deep.stl
```
Key log lines:
```
[pipe] input tris=1599871 verts=799901
call=1 call_start: tris=1599871 pairs=785
call=1 before_fill: tris=1599830 pairs=734 (+730 -781)
call=1 after_fill: tris=1600004 pairs=968 (+234 -0)
  categories: {"fill_patch_old":207,"fill_patch_patch_diff":25,"fill_patch_patch_same":2}
  fill_old_face_in_before_pairs=198
call=1 after_bowtie: tris=1600004 pairs=1022 (+87 -33), +20 verts changed_faces=86
  split: parents=20 new_verts=20 move min=0.00256 med=0.00996 max=0.02132 mm
  categories: {"split_old_shared_vertex":50,"split_moved_static":37}
call=1 after_pinch: tris=1600004 pairs=1037 (+15 -0), +7 verts changed_faces=16
  split: parents=5 new_verts=7 move min=0.00240 med=0.00314 max=0.00406 mm
  categories: {"split_old_shared_vertex":8,"split_old_shared_edge":3,
               "split_moved_static":3,"split_moved_moved":1}
call=1 after_collapse/repair_final: pairs=1037
call=2 before_fill: pairs=1037; after_fill: pairs=1055 (+18 -0) one loop8 patch 6 tris
[pipe] deep rounds=2 watertight=true status=repaired tris=1600010 vol=4378.051474
```
Fill patch metadata `owl_patches.csv`: 116 patches, 174 tris; loop_n 3:84, 4:22, 5:2, 6:4, 8:1,
9:2, 10:1; bad patches 67: 47×3, 11×4, 2×5, 4×6, 2×9, 1×10; top 79 (45 pairs),113 (23),80
(20),0 (7),93 (7),29 (6).
`PROBE_STOP_AFTER_FILL=1` normal run: `fill_old_face_in_before_pairs=198`.

Prototype fill validation (`PROTECT_FILL=report` on normal): index build 1.59–2.19 s,
`fill-protect: patches_bad=66 checked_calls=116 rejected=66 old_conflict_pairs=207`.
Results:
```
PROTECT_FILL=reject: status=partially_repaired pairs=752 strict=false boundary=243
PROTECT_FILL=alt:    status=partially_repaired pairs=1026 strict=false boundary=30 (tris +2)
PROTECT_FILL=alt_reject: pairs=773 strict=false boundary=238 tris=1599920
PROTECT_FILL=alt_steiner: same as alt (1026); alt_steiner_reject same as alt_reject (773)
```
Bowtie/pinch offset variants (normal repair, in-memory final_count):
```
baseline pairs=1037 boundary=8
BOWTIE_ZERO 1015 (after_bowtie 1000: +32 all split_old_shared_vertex)
BOWTIE_FLAT EPS1 1035; FLAT EPS0.25 1026 (after_bowtie 1011 +60/-17; 58 sibling+2 static)
FLAT EPS0.05 1044; BOWTIE_NORMAL FLAT EPS1 1050
PINCH_ZERO 1023; PINCH_EPS0.25 1031
BOTH_ZERO 1001; FLAT0.25+PINCH_ZERO 1026; BOWTIE_NORMAL+PINCH_ZERO 1050
BOWTIE_FLAT EPS0.01 + PINCH_EPS0.01: in-memory 1046, saved STL round-trip 1059 (f32 instability)
```
Parity probe excerpts:
```
synthetic_cavity2: shells=2; depths 0/1; current_inv=1 parity_inv=0 strict=true
synthetic_cavity3: depths 0/1/2 (+/−/+); current_inv=1 parity_inv=0
synthetic_disjoint: both depth0 POS; 0/0
synthetic_open (POS): closed=false; 0/0
synthetic_touch (tangent inner NEG): depth1; current_inv=1 parity_inv=0
synthetic_open_neg: open NEG expected POS → 1/1
synthetic_embedded_pos: depth1 POS; strict symmetric would flag1, negative-root 0
synthetic_coincident: negative coincident with positive; depth1 → cavity (ambiguous; flag)
owlbear_repaired: 4 shells [1599948,38,14,10] all POS; tiny 38/14 depth1; current_inv=0;
  symmetric parity would flag2; negative-root 0; face components 1.17 s, BVH 2.03 s, queries 0
owl_sub5_out: 5 shells; main +4378.051100, 38 +0.000197, 14 +0.000170, 10 +0.000007,
  cavity −267.997025 depth1; current_inv=1; normalize flips 960 faces 0.54 s vol 4110.054449→
  4646.048498; negative-root parity inv0 cavity1 0 flips vol 4110.054449;
  face components 0.76 s, BVH 0.79 s, queries ~0
dragon_repaired: 1 shell POS depth0; current0 parity0; components 0.29 s, BVH 0.46 s
```
Branch A simulation:
```
baseline: owl normal 16.48 s / deep 30.49 s; dragon normal 4.70 s / deep 4.39 s
SIM_A=1:  owl normal 30.05 s / deep 88.60 s; dragon normal 8.85 s / deep 26.30 s
owl SIM_A deep report: checked=true self_int=1055 boundary=0 inverted=0 shells=4
  status=partially_repaired issues=8 rem=1 (self_intersections count=785 unfixed);
  no thin_walls issue (baseline deep had thin_walls 223)
owl SIM_A normal report: checked=true self_int=1037 boundary=8 status partially_repaired;
  self_intersections count=785 unfixed; no thin_walls (baseline 223)
dragon SIM_A normal/deep: checked=true self_int=1401 boundary=0 status partially_repaired;
  self_intersections count=1401 unfixed; no thin_walls (baseline 19)
```

## Appendix B — Code citations (pin `33eb9a8`)

- Fill: `crates/repair/src/fill.rs:45–69` forbidden chords, `:161–240` patch loop check,
  `:242–386` `fill_loop`/`fill_loop_with_counts` (CDT/min-area, projection; no BVH);
  `crates/repair/src/lib.rs:847–915` fill loop (`fill_patch_is_valid` at `:883`, extend at
  `:897`); `:2028–2065` `fill_patch_is_valid` (combinatorial only); depth/loops `boundary_loops`.
- Bowtie: `crates/repair/src/topology.rs:279–454` `split_nonmanifold_vertices_polled`
  (first fan stays; `fans > 1` copies; `factor = 1 + 0.25*new_vertices` at `:428`, new_pos at
  `:429`, fan_inward direction `:406–426`); `crates/repair/src/lib.rs:917–966` bowtie + pinch
  calls and actions.
- Pinch: `crates/repair/src/pinch.rs:146–169` `fan_inward_dir`; `:208–375`
  `split_pinch_vertices` (`eps = diag*1e-4` at `:221`, plans/offset `:325–340`, re-weld
  `:385`); `:614–786` separate `repair_pinches_with_control` (not main pipeline path).
- Self-intersection detector/limits: `crates/geom/src/diagnose.rs:14–15` 50k/100k constants,
  `:177–181` gate; `crates/repair/src/topology.rs:13–17, 133–139` duplicate gate/import;
  `crates/geom/src/intersect.rs:178–190` `tri_tri_intersect`, `:192–286`
  `find_intersecting_pairs`/BVH/count (`shares_vertex` skip at `:155–163`).
- Shells/orientation: `crates/geom/src/diagnose.rs:74–146` diagnose (vertex components volumes,
  `inverted` count `:136–146`); `crates/geom/src/orient.rs:240–310` `NormalizeStats` +
  `normalize_shell_orientation` (face_components `:266`, volumes `:270–289`, flip all negative
  `:291–303`); `crates/geom/src/orient.rs:102–150` `face_components_masked` vs vertex
  components `:152–216`; `crates/repair/src/topology.rs:77–104` polled volumes/inverted;
  `crates/repair/src/lib.rs:1819–1880` `count_unoriented_faces` (negative shells flagged at
  `:1860–1878`), `:1888–2001` residual issue; `crates/repair/src/deep.rs:479–490` normalize
  after collapse, `:515` sig includes inverted_shells, `:135/198–205/250–310` issue details.
- Repair diagnose call sites: `crates/repair/src/lib.rs:643` pre, `:1066` post, `:194` empty;
  `crates/repair/src/deep.rs:495` per-round diag, `:542` final, `:549` no-round final;
  `crates/repair/src/topology.rs:23–152` polled copy.
- Branch A gates/copy: `crates/repair/src/lib.rs:464–479` `SELF_INTERSECTIONS_UNCHECKED_NOTE`
  + `sync_self_intersection_disclosure`; `:485–530` `report_result_sentence`; `:1303–1363`
  self_intersections issue block; `:1664` thickness gate (normal); `:2245–2251` overlap merge
  cap; `crates/repair/src/deep.rs:562–566` thickness gate (deep); `crates/repair/src/lib.rs:252–272`
  `RepairOptions` (`overlap_merge_max_tris=500_000`); `crates/ops/src/booleans.rs:33,257,268`
  non-repair diagnose users.
- Independent checker (tester baseline): `fettle-fix10/tester/baseline-src/tools/verify/check_mesh.py:493–521`
  negative-root cavity/inverted classification.
- Pin confirmation: `git diff --stat 33eb9a8..ef24cab` only `docs/phase3-fix13/*`.
