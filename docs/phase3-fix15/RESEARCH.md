# R15-T1 — Research memo: DR-F14-1 feasibility + prototype (local seam remesh/boolean)

Researcher: @researcher. **Code pin `400fca3`** (= fix14 code `8ee9867`; release binary sha256
`15a81dc1…`). Scratch: `/home/sheppe/.hermes/cache/scratch/fettle-fix15/researcher/` (probe
crate `probe/`; prototype `splice.py`; outputs `F_scaled.stl`, `ship_spliced5.stl`,
`raw_pair_probe.json`, `repaired_pair_probe.json`, `zonestats.txt`, `rbclean*.txt`,
`ksweep*.txt`, `sdel*`, etc.). Owner STL never committed; sha256 verified
`8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670` (owner = repro copy).

---

## 0. Bottom line + go/no-go

**GO — a safe, general hybrid seam pass exists and reaches the clean state on the owner ship.**
It is a **local splice around a globally computed clean reference**:

1. Gate: after pre-repair diagnostics, if the mesh is closed/edge-manifold/consistent/dup-free/
   deg-free with `0 < pairs <= 100`, `tris <= 150k`, and the intersecting-pair clusters are
   spatially local (4 clusters for ship; max cluster bbox diagonal 8.9% of mesh diagonal), run.
2. Compute a **clean reference solid** with the kernel: `Manifold::from_mesh_gl64` →
   `rebuild_solid(WindingRule::Positive)` (0.48 s ship) → `simplify(tol = 0.0014973 =
   diag·4.3e-6)` (0.03 s) → f32-quantise → drop zero-area debris triangles → validate strict /
   0 pairs / positive volume (reference: 23,720 tris, 3 shells, volume 690,937.922284, 0 pairs).
3. **Splice only the seam zones**: compare raw vs reference by face-coordinate multiset; raw
   removed-face components (238) each have a boundary loop that exists in the reference (238/238
   matched 1:1 by boundary edge set). Zone = removed components containing an intersecting-pair
   face or a bowtie-vertex face → **8 components / 155 raw faces (0.62% of mesh), grouped into the
   4 seam clusters C1–C4**. Replace only those 155 raw faces with the 95 clean reference faces
   bounded by the same loops; restore all other raw faces exactly (outside-zone changed faces = 0).
4. Validate + rollback on any failure (strict watertight, 0 pairs, volume drift, shells, kernel).

**Measured owner result (`ship_spliced5.stl`, exact numbers from runs below):**

| metric | raw | final | requirement |
|---|---:|---:|---|
| triangles / verts | 24,918 / 11,799 | 24,858 / 11,781 | — |
| shells | 3 (20,050 + 2,436 + 2,432) | **3 (19,990 + 2,436 + 2,432)** | 3 shells intact |
| small-shell volumes mm³ | 681.166910 / 681.164963 | **681.166910 / 681.164963** | unchanged (≤0.01 mm³) |
| boundary / NM edges / NM verts / inconsistent / deg / dup | 0 / 0 / **12** / 0 / 0 / 0 | **0 / 0 / 0 / 0 / 0 / 0** | all 0 |
| intersecting pairs (independent `pair_probe`) | **29** | **0** | 0 |
| volume mm³ | 690,938.503316 | **690,938.453374** (Δ **−0.049942 mm³**, −0.0000072%) | ≤69.09 mm³ |
| changed faces outside zone | — | **0** (24,763 raw faces identical; 155 rem → 95 new) | 0 |
| kernel validate / inspect | — | `validate Ok 690,938.453370`, `self_intersecting=false` | valid |
| `fettle repair` on result | — | **exit 0, `checked`, 0 actions, watertight, 0 remaining** | clean |
| `--deep` on result | — | **exit 0, rounds 1, `stopped:"clean"`** | clean no-op |
| determinism | — | reference hash identical 2 runs; splice hash identical 2 runs; repair output identical 2 runs | byte-identical |
| runtime | — | reference 1.11 s + Python splice 0.70 s + clean-pass repair ~0.8 s ≈ **2.6 s** (Rust splice expected ≤0.15 s) | ≤10 s |
| advisory | 362 thin walls | **360 thin walls** (thinnest 0.01 mm) | advisory; count delta −2 must be ruled/re-baselined |

**Recommended R2 recipe:** implement the hybrid splice in `crates/repair` + one kernel wrapper
(`rebuild_solid_positive_simplified`), gated and validated as in §5. It is general (no file
special-casing; parameters scale-derived; zones discovered from geometry), deterministic, STL
f32-durable, and modifies only 155/24,918 raw faces. The only policy caveat: the **reference solid
is computed globally** with manifold-rust's robust rebuild, but only the local zone patches are
spliced into the output; outside-zone faces are byte-identical raw. If the coordinator reads
D-F15-3 as forbidding any global kernel call even as a reference oracle, that is the one ruling
needed; the output/safety/zone invariants all pass. Alternatives tested below do not reach the
clean state.

---

## 1. Seam-zone anatomy

### 1.1 Repaired state (25 pairs / 6 NM) vs raw (29 pairs / 12 NM)

At pin `400fca3` (release CLI, reproduced):
- raw: 24,918 tris, 3 shells (20,050 + 2,436 + 2,432), 11,799 welded verts, 0 boundary/NM edges,
  12 NM vertices, 0 inconsistent/deg/dup, **29 pairs** (37 distinct faces), vol 690,938.503316,
  thin 362.
- normal repair: exit 1 partial, `split_bowtie_vertices ×6` (accepted NM2,3,4,7,9,11), **pairs
  25** (32 faces; 4 resolved, 0 new), **NM 12→6** (NM0,1,5,6,8,10 remain unsplit), vol
  690,938.509336, thin 362. deep: rounds 2, `stopped:"no_progress"`, same post state.
- raw pair-face ids (37): `2355, 2379, 2391, 2392, 2393, 2396, 2397, 2404, 2420, 2422, 2424,
  2428, 2429, 2432, 2581, 2584, 2633, 2636, 3992, 3993, 3998, 4010, 4024, 4025, 4026, 4027,
  4036, 4042, 10768, 10769, 12207, 12220, 12221, 12228, 12232, 12233, 12234`.
  Repaired pair-face ids (32): same minus `2633, 2636, 12220, 12233, 12234` (five faces
  resolved by the accepted bowtie splits; `2584` remains paired).
- Pair clusters (pair-face bbox union with spatial gap = 0.5%·diag = 1.741 mm; `zonestats`):
  raw 4 clusters `[14, 12, 7, 4]` faces:
  - C1 bbox (117.73,70.97,26.49)–(127.18,73.33,37.00)
  - C3 bbox (99.67,67.89,21.47)–(129.80,75.61,21.76) (huge slivers 3998/3992/3993)
  - C4 bbox (122.60,−39.19,26.58)–(127.18,−37.74,34.44)
  - C2 bbox (103.35,74.09,26.50)–(112.86,76.45,37.00)
  Repaired state: 4 clusters `[14,12,4,2]` faces (C2 shrunk; same C1/C3/C4 bboxes).

### 1.2 Zone isolation, boundary loops, and what lies across them

Reference diff (raw vs clean reference `F_scaled`, see §2/§3): raw faces not present in F form
**238 connected components** under shared-edge adjacency; every component's boundary edges exist
in F (509/509 boundary edges; 238/238 components match exactly one F face component bounded by
the same loop). Zone = removed components containing a raw pair face or a raw NM-vertex face
(8 components, 155 raw faces = 0.62% of mesh); grouped by cluster:

| cluster | comps | raw faces | bbox (mm) | boundary edges / loops | pair faces | NM faces | sliver faces (>5 mm edge) |
|---|---|---:|---|---:|---:|---:|---:|
| C1 | 1 | 28 | (117.7,71.0,26.5)-(127.2,73.3,37.0) | 18 / 1 | 13 | 20 | 15 |
| C2 | 2 | 38 | (103.3,73.2,26.5)-(112.9,76.9,37.0) | 14+10 / 1+1 | 4 | 9 | 9 |
| C3 | 1 | 63 | (97.0,65.5,7.4)-(130.0,75.6,21.8) | 15 / 1 | 12 | 46 | 41 |
| C4 | 4 | 26 | (121.9,-40.2,26.5)-(127.2,-37.5,37.0) | 6+4+5+3 / 1 each | 7 | 20 | 9 |
| total | 8 | **155** | — | 75 edges, 8 loops | 36* | 95* | 74 |

(*pair-face/NM-face counts are per component membership; faces can be both. Raw pair face
2429 is unchanged in the reference and lies outside removed components; its crossing partner
changes, so all 29 pairs resolve. The other 36 pair faces lie inside the 155-face zone.) Each zone component
has exactly **one clean boundary loop** (closed, all edges present in F with two F faces). Across
each loop lies ordinary single-layer shell-0 panel surface (unchanged raw faces); inside the loop
are the overlapping panel layers/slivers and bowtie fans (e.g. C3 contains faces 3998/3992/3993
and NM4/6/7/8 fans; C1 contains faces 2420/2422/2424/2428/2429/2432 etc. and NM0/1/2; C4 contains
12207/12220/12221/12228/12232/12233/12234 and NM9/10/11; C2 contains 2581/2584/2633/2636 and NM3).
**What the clean surface should be:** the outer envelope of the overlapping panels/voids under
positive winding — i.e. the reference solid's boundary restricted to the loop, which removes
interior walls, coincident duplicate sheets, and crossing slivers while keeping the outer solid
envelope (volume change −0.05 mm³). The reference F patch faces for the 8 zone loops total 95
faces, bounded by the identical 75 loop edges.

### 1.3 Other fixtures — detector output (`zonestats`, gap=0.5%·diag)

| fixture | tris | pairs | pair faces | clusters | top cluster sizes | largest cluster bbox | detector time |
|---|---:|---:|---:|---:|---|---|---:|
| ship raw | 24,918 | 29 | 37 | 4 | 14,12,7,4 | C3 31.1 mm (8.9% diag) | 0.18 s |
| ship normal | 24,918 | 25 | 32 | 4 | 14,12,4,2 | same | 0.19 s |
| dragon raw | 500,037 | 1,401 | 1,315 | 13 | 451,211,194,133,107… | ~10 mm clusters (diffuse 13 zones) | 2.66 s |
| dragon repaired | 500,040 | 1,401 | 1,315 | 13 | same | same | 2.58 s |
| owlbear raw | 1,599,871 | 785 | 726 | 57 | 129,93,90,47,42… | tiny micro clusters | 8.50 s |
| owlbear repaired | 1,600,010 | 1,055 | 839 | 58 | 154,104,103,50,45… | tiny micro clusters | 8.19 s |
| owl_sub5_out | 1,600,970 | 1,055 | 839 | 58 | same | same | 7.14 s |
| cube_spike_120k | 120,000 | 6 | 7 | 1 | 7 | 12.0 mm (**65% diag**) | 0.33 s |
| ux_cavity | 6,176 | 0 | 0 | — | — | — | — |
| box10 | 12 | 0 | 0 | — | — | — | — |

**Conclusion:** ship has 4 isolated small zones (155 faces total); dragon/owlbear are dense
diffuse clouds (13/57–58 clusters, 1315/726–839 pair faces, 500k–1.6M tris); cube_spike has one
spatially *tall* cluster (spike spans 65% of mesh diagonal) and its reference rebuild collapses
the whole 120k cube to 42 tris — so cube must be skipped/rolled back, not spliced; cavities and
clean box have 0 pairs and skip trivially.

---

## 2. Mechanism prototypes (all measured on scratch copies; no product code changed)

### 2.1 Local surgical deletion + fill (rejected)

Prototype `ship_probe delpair <stl> <mode> <iters>` deletes one/both pair faces by area/max-edge
and runs `repair_with_options`, iterating. Results (in-memory; pairs/boundary/NM-v/strict/vol Δ):

| mode | iter0 after repair | converged (≤6 iters) | notes |
|---|---|---|---|
| delete smaller-area face | 18 pairs, boundary0, 6 NM, vol +0.0026 | **13 pairs**, boundary0, 6 NM, vol +0.0026 | plateau; fill re-creates crossing patches |
| delete larger-area face | 22 pairs, 6 NM, +0.0075 | 22 pairs | plateau |
| delete both pair faces | 12 pairs, boundary11, 5 NM, +19.86 (!) | 11 pairs, 5 NM, +0.0014 | first round fill mis-closes big slivers; still 11 |
| delete longer-edge face | 18 pairs, 6 NM, +0.0018 | 18 pairs | plateau |
| delete shorter-edge face | 22 pairs, 6 NM, +0.0057 | 18 pairs | boundary/vol excursion +20.1 at iter1 |
| fix14 tolerance/snap/near-dup/drop-fan | — | ≥14 pairs / 25 pairs / 26–49 pairs | all previously negative (RESEARCH fix14 §2) |

Deleting pair faces leaves holes whose planar fill patches re-cross the remaining overlapping
sheet; iteration stalls at 11–22 pairs (and can spike volume +20 mm³ when a big sliver hole is
mis-filled). Not viable.

### 2.2 Local SDF / winding-number remesh (infeasible at required resolution)

Measured manifold-rust `level_set_simple` throughput on the C1 box (11×4×12 mm, simple sphere SDF
just to measure voxel cost; `ship_probe sdftest`):
`edge=0.2 mm: 0.019 s, 1,912 tris` · `edge=0.1 mm: 0.127 s, 6,960 tris` · `edge=0.05 mm:
0.852 s, 26,952 tris` (≈cubic scaling). The seam contains 2–8.5 µm vertex clearances and 0.01 mm
thin walls; resolving them needs voxel edge ≤ ~2 µm (or at best 5 µm), i.e. 10–25× smaller than
0.05 mm → **1,000–15,600×** the 0.05 mm cost ≈ **850–13,300 s per cluster** and ~10⁸–10¹¹ voxels.
Even 0.05 mm would erase the µm layers and change local volume/geometry unpredictably, and
stitching an iso-surface to the raw boundary loop adds further error. Local SDF remesh is not
feasible within the 10 s budget (or even minutes) at this feature scale.

### 2.3 Kernel / boolean routes

- **Kernel simplify alone** on raw (`ship_probe ksweep`): pairs vs tol — 0.0015: 7 pairs; 0.002:
  4; 0.003: 2; 0.004–0.006: **1 pair** (vol +0.7–1.6 mm³, tris 22.1–22.3k); 0.008: 2; 0.01: 10;
  0.05: 56. It removes 2,600+ triangles **globally** (1,305 verts removed, 834 >50 mm from
  clusters) → violates zone-only and still leaves 1 pair.
- **Manifold self-boolean** (`kbool` ship ∪/∩/− ship): Union 81 pairs/104 boundary/14 shells;
  Intersect 23 pairs/50 boundary/16 shells; Subtract 36 pairs/49 boundary/13 shells — not usable.
- **Kernel `rebuild_solid(WindingRule::Positive)`** (raw `Manifold::from_mesh_gl64` status
  NoError; `inspect` self=true): **0.481 s**, output 24,526 tris/11,615 verts, **pairs 0**,
  volume 690,938.503475 (Δ +0.00016), kernel self_intersecting=false, but exact-weld diagnose
  shows boundary12/NM-v11/deg6 (kernel uses near-coincident vertices/degenerate triangles that
  fettle's exact-weld diagnostic masks); STL roundtrip boundary7/NM-v11/deg7. `WindingRule::
  Nonzero` gives 3 pairs/36 boundary/37 NM vertices. Rebuild alone is the right reference engine
  but not directly a strict Fettle mesh; a tiny `simplify` (next) cleans it.
- **Rebuild + simplify direct** (`rbclean`): rebuild_solid(Positive) 0.481 s → `simplify(0.0015)`
  0.027 s → export/f32 → 23,722 tris, pairs0, boundary0, NM-e0, NM-v0, deg4 (four isolated
  zero-area single-triangle debris faces), shells3, vol 690,937.882 (Δ −0.62), kernel
  self_intersecting=false. Dropping the 4 zero-area faces gives a **strict clean 3-shell
  reference F** (23,720 tris, pairs0, vol 690,937.922 at scaled tol 0.0014973). Tolerance window:
  direct rbclean tol 0.0015–0.0018 gives pairs0/NM-v0; 0.0012 leaves 1 pair/3 NM-v; 0.002 leaves
  1 NM-v; 0.0025+ opens boundary. Scale-relative choice `tol = diag·4.3e-6` = 0.0014973 for ship
  is in the clean window (cube scaled tol 7.98e-5 gives 42-tri clean cube).
- **Exact box cut + local rebuild** (`localpipe`): 4 cluster boxes; rest = raw − boxes (Exact),
  local = raw ∩ box (Exact) → `rebuild_solid(Positive)`; union exact/robust. Exact union result:
  pairs0, volume exact, but boundary5/NM-e2/NM-v8/deg7; robust union+local simplify0.003: pairs0,
  boundary0/NM-e0/deg0 but 1 NM vertex + tiny 4-tri negative shell; also exact boolean on raw
  changed 156–285 faces **outside** the boxes and robust union changed 914/606 outside → fails
  zone-only (manifold boolean on self-intersecting raw retriangulates globally). Not usable as a
  local pass.
- **Reference splice** (`splice.py`, our winning hybrid): use the clean reference F above, restore
  raw outside seam components, keep F only in the zone components. Results §3.

### 2.4 Results summary table (ship)

| candidate | pairs | boundary/NM-e/NM-v/deg/dup | strict | volume Δ mm³ | changed outside zone | time |
|---|---:|---|---|---:|---:|---:|
| baseline raw | 29 | 0/0/12/0/0 | false | — | — | — |
| baseline normal repair | 25 | 0/0/6/0/0 | false | +0.006 | — | 0.85 s |
| delpair small (best, 6 iters) | 13 | 0/0/6/0/0 | false | +0.0026 | local faces only? | 10.2 s |
| kernel simplify 0.004 (global) | 1 | 0/0/0/0/0 | true | +0.735 | 1000+ faces global | 0.33 s |
| rebuild_solid alone | 0 | 7/3/11/7/1 (STL) | false | +0.0002 | global re-triangulation | 0.48 s |
| rebuild+simplify ref F (0.0015) | 0 | 0/0/0/4/0 → 0 after zero filter | true after filter | −0.62 | global (reference only) | 1.11 s |
| localpipe exact (box cut+rebuild) | 0 | 5/2/8/7/0 | false | −0.00006 | 156–285 faces | 1.5 s |
| **reference splice (scaled tol)** | **0** | **0/0/0/0/0** | **true** | **−0.04994** | **0** | **1.8 s** (F 1.11 + Py splice 0.70) |

---

## 3. Best mechanism deep-dive — clean-reference zone splice

### 3.1 Algorithm (general, no file constants; all parameters scale-derived)

Let `R` = pre-pass welded mesh (closed edge-manifold, consistent, no deg/dup; may have NM vertices
and self-intersections). Let `diag` = bbox diagonal.

**Trigger (cheap, before any kernel work):**
- `pre.self_intersections_checked && pre.self_intersections > 0 && pre.self_intersections <= 100`
- `pre.triangles <= 150_000`
- `pre.boundary_edges == 0 && pre.non_manifold_edges == 0 && pre.inconsistent_edges == 0 &&
  pre.degenerate_triangles == 0 && pre.duplicate_faces == 0`
- `pairs = find_intersecting_pairs(R)` (only after scalar gate; ship 0.18 s, cube 0.33 s; dragon/
  owl skipped by pair/tri counts). Cluster pair faces by AABB gap `0.005*diag`; require
  `1 <= clusters <= 8`, every cluster bbox diagonal `<= 0.25*diag`, pair faces `<= max(64,
  tris/100)`. (Ship: 4 clusters, max 8.9% diag, 37 pair faces → pass. Cube: 1 cluster but 65%
  diag → **skip**; dragon/owl: pair count/tris → skip.)

**Reference F:**
1. `M = Manifold::from_mesh_gl64(to_mesh_gl(R))`; `M.rebuild_solid(WindingRule::Positive)`.
   (ship: 0.48 s, 24,526 tris, pairs0, vol 690,938.503475; status NoError.)
2. `S = M.simplify(diag * 4.3e-6)` (ship 0.027 s, tol 0.0014973 → 23,724 tris; note direct
   simplify on the rebuilt Manifold, no STL roundtrip needed).
3. Export to Fettle `Mesh`; quantise vertex positions to f32 (`p as f32 as f64`) so coordinates
   match STL/f32 raw keys; weld exact; remove zero-area triangles (`area <= diag²·1e-12`; ship 4
   zero-area debris faces) and duplicate faces; validate `diagnose_welded` strict && pairs0 &&
   volume>0 && finite. Result F: ship 23,720 tris, 3 shells, vol 690,937.922284, pairs0, strict
   clean. If validation fails → skip/rollback (no output change).

**Splice:**
1. Face key = sorted list of 3 f32 vertex-coordinate tuples (exact bits) → counts. `removed` =
   raw faces whose key is absent from F multiset (ship 238 components, 877 raw faces); `newF` =
   F faces absent from raw (ship 475 before zero filter).
2. Build raw edge map and connected components of `removed` faces (shared edges). For each
   component compute boundary edge set; build F edge map; block those boundary edges in F and
   find F face components; match each removed raw component to the unique F component with the
   same boundary edge set (ship 238/238 matched; 509/509 boundary edges present in F; unmatched F
   components are either raw-identical faces or tiny zero-volume debris → drop debris).
3. Zone = removed raw components containing any pair face (from the trigger pair list) OR any
   face incident to a raw non-manifold (bowtie) vertex (compute with vertex-fan analysis; ship
   8 components, 155 raw faces). Guard: `zone_raw_faces <= max(2000, 0.05*tris)` and zone comps
   ≤16 (ship 155 = 0.62% pass; cube would be 100% → rollback/skip).
4. Emit final mesh deterministically: for each matched component, keep F patch faces if zone else
   raw component faces; keep unmatched raw-identical F components; drop unmatched new tiny debris;
   emit faces in a fixed order (sorted by min raw/F face id or canonical face key). Build vertex
   table from face coordinate keys in deterministic order.
5. Validate final: `strict_watertight(&diagnose_welded)`; `find_intersecting_pairs == 0`; volume
   drift `|ΔV| <= 0.0001 * V` (D-F15-4 =69.09 mm³; ship measured 0.04994); shell count unchanged
   and small-shell volumes unchanged; `changed faces outside zone == 0` (assert by construction);
   `fettle_kernel::validate_with_volume` Ok; if any check fails **return None → rollback to R**,
   report existing residual honestly.

### 3.2 Owner-ship numbers (scaled recipe; all real runs)

- Reference F (`F_scaled.stl`, sha256 `d721f37a…644885`, deterministic 2 runs): rebuild 0.481 s
  → simplify 0.027 s → total rbclean 1.112 s (including export/diag); tris 23,724 before
  zero-filter (4 zero-area → 23,720); pairs0; strict after filter; 3 shells (main 18,852 tris vol 689,575.590411; small 2,436 tris
  681.164963 and 2,432 tris 681.166910); volume
  690,937.922284 (Δ −0.581032); kernel self_intersecting=false.
- Splice (`splice.py` twice, same hash `5d3f732f…fcc7cb`; 0.683–0.710 s Python):
  raw removed comps 238, F comps 250, matched 238, zone comps 8, zone raw faces 155, zone F faces
  95, dropped 0, final 24,858 tris.
- Final `ship_spliced5.stl`: boundary0/NM-e0/NM-v0/inconsistent0/deg0/dup0; pairs0; strict true;
  shells3 (19,990 + 2,436 + 2,432); volumes main 689,576.121501 / small 681.164963 / 681.166910;
  total 690,938.453374; Δ −0.049942 mm³ (−0.0000072% vs 0.01% allowed); changed outside zone 0
  (24,763 raw faces identical; 155 removed, 95 new).
- CLI checks: `fettle repair ship_spliced5.stl` exit 0, `status:"checked"`, `issues_remaining:0`,
  actions `[]`, watertight true, volume 690,938.453374, thin_walls 360 (min 0.01), disconnected
  3; `--deep` exit 0, `deep {rounds:1, watertight:true, elapsed_s:0.753, stopped:"clean"}`;
  repair twice → identical output hash `8d1a7d1b…b12db4`; kernel inspect/validate Ok volume
  690,938.453370, self_intersecting=false; kernel simplify0 gives strict clean pairs0.
- Expected integrated report when pass runs inside `repair` before topology stages (pre raw→post
  clean): pre 29 pairs/12 NM → post 0/0; action new `remesh_seam_zones` (count = 4 clusters or 8
  components, UX to rule; proposed count=4 zones); `self_intersections` fixed ("Fixed:
  self-intersections resolved." or new UX sentence); `nonmanifold_vertices` fixed with split=0
  ("Fixed: resolved 12 non-manifold vertices."); disconnected_pieces warning 3; thin_walls
  advisory 360 (from raw 362; advisory delta −2); status `repaired` exit 0; `--deep` on original
  reaches clean round 1 stopped clean. (Standalone repaired mesh gives `checked` exit0 because no
  pre issues remain; both are clean-with-warnings per DoD.)

---

## 4. Generalization, trigger, fixture results

Trigger pseudocode (cheap; all thresholds scale/geometry-derived):
```
if !(pre.self_intersections_checked && pre.self_intersections in 1..=100) -> skip
if pre.triangles > 150_000 -> skip
if any(pre.boundary_edges, pre.non_manifold_edges, pre.inconsistent_edges,
       pre.degenerate_triangles, pre.duplicate_faces) > 0 -> skip
pairs = find_intersecting_pairs(mesh)
clusters = spatial_clusters(pair_faces, gap = 0.005*diag)
if clusters.len() > 8 -> skip
if any(cluster.bbox_diag > 0.25*diag) -> skip
if pair_faces.len() > max(64, tris/100) -> skip
F = kernel_rebuild_solid_positive_simplify(mesh, tol = diag*4.3e-6) // validate strict/pairs0
if F invalid -> skip
splice -> zone; if zone_faces > max(2000, 0.05*tris) || zone_comps > 16 -> skip
validate final (strict, pairs0, vol drift <= 0.01%, shells, outside changed==0, kernel) else rollback
```

Measured fixture behavior:

| fixture | trigger decision | why | outcome |
|---|---|---|---|
| ship raw | **run** | 29 pairs, 25k tris, 4 clusters, max 8.9% diag | **clean 0 pairs/strict/ΔV−0.05/3 shells** |
| ship normal (6 NM/25 pairs) | run (if post-normal placement used) | 25 pairs, 4 clusters | clean (tested F-from-normal: 24,864 tris, 0 pairs, strict, vol 690,938.459151, 3 shells) |
| dragon raw/repaired | **skip** | 1,401 pairs >100; 500k tris >150k | unchanged 1,401 pairs / 5 NM / strict values; no kernel cost |
| owlbear raw/repaired | **skip** | 785/1,055 pairs >100; 1.6M tris >150k | unchanged (785/1,055; fix14 re-baseline preserved); no kernel cost |
| owl_sub5_out | **skip** | 1,055 pairs, 1.6M tris | unchanged 4,110.054449 mm³, 1,055 inherited pairs unchanged |
| cube_spike_120k | **skip** | 1 cluster but bbox diag 12.0 mm = 65% mesh diag >25% (also F rebuild collapses 120k→42 tris; zone guard 100% would reject) | unchanged 6 pairs / 120k tris / vol 999.88 (tested: F reference 42 tris clean; splice would replace whole mesh → guard rejects; no change) |
| ux_cavity | skip | 0 pairs | unchanged 3,664.93 mm³ |
| box10 / clean | skip | 0 pairs | unchanged |

Trigger detector cost on skipped large fixtures is already part of repair diagnostics (pair count
from Branch A `Diagnostics`); clustering only runs when pairs≤100 (ship 0.18 s, cube 0.33 s).
No extra 2.9/8.5 s pair-list scan on dragon/owlbear because scalar pair/tri gates reject first.

---

## 5. Costed R2 implementation plan

**New kernel wrapper** (`crates/kernel/src/lib.rs`):
```
pub fn rebuild_solid_positive_simplified(mesh: &Mesh, simplify_tol: f64) -> Result<Mesh, KernelError>
```
- Validate finite input; `Manifold::from_mesh_gl64(&to_mesh_gl(mesh)?)`; if status != NoError →
  error (ship status NoError despite NM vertices); `r = m.rebuild_solid(WindingRule::Positive)`;
  check `r.status()`; `s = r.simplify(simplify_tol)`; check status/empty; `export(&s)`.
- Keep `fettle_kernel` as only manifold-rust namer; repair calls this API. (Existing `simplify`
  at kernel:170; `inspect`:181; `validate_with_volume`:117; `sdf_level_set`:193.)
- Unit tests: ship-like small box+overlap fixture cleans; invalid open mesh returns error.

**New repair module** (`crates/repair/src/seam.rs`, `mod seam;`):
- `seam::try_rebuild_seam_zones(mesh:&Mesh, pre:&Diagnostics, ctl:&RepairControl) -> Option<SeamOutcome>`
  with `SeamOutcome { mesh: Mesh, zones: usize, components: usize, changed_faces: usize }`.
- Implement trigger, pair clustering (AABB union-find, gap `0.005*diag`), reference generation
  (quantise f32, weld exact, zero-area/dup filter, validate), removed-component/splice matching
  (deterministic ordering via sorted component keys/min face id; use `FxHashMap` but sort all
  iteration), zone guards, final validation, rollback `None`.
- Face keys: sorted `[[u64;3];3]` of f32-bit vertex coords; compare multisets; raw edge map from
  `build_edges`/own map; boundary loops via `boundary_loops` or edge map; vertex fan analysis via
  `fettle_geom::analyze_vertex_fans` / existing helper for NM faces.
- Poll `ctl.poll()` around kernel call/splice loops; enforce `pre`/`post` bounds; kernel call
  happens only after scalar+cluster trigger.

**Integration in `crates/repair/src/lib.rs`**:
- `repair_with_control_impl` (`:740`): after weld + `pre` diagnostic (`:756`) and before step 2
  dedupe (`progress("dedupe")`), if `try_rebuild_seam_zones` returns Some: replace `mesh` with
  clean mesh, record action `remesh_seam_zones` count=`zones` (4) message e.g. `"Rebuilt 4 seam
  zone(s) to resolve overlapping surface panels."`, then continue existing stages (they are
  no-ops on the clean mesh; verified `fettle repair` on spliced output: 0 actions, checked/clean)
  or skip topology passes; recompute post diag as usual. If None: mesh untouched, pipeline
  unchanged (rollback semantics; ship falls back to current 25 pairs/6 NM if anything fails).
- Report copy: new action code `remesh_seam_zones`; update self-intersections fixed sentence
  (currently `"Fixed: self-intersections resolved."` at `lib.rs:1517–1521`) optionally to mention
  seam zones (UX to rule, e.g. `"Fixed: resolved 29 self-intersections by rebuilding 4 seam
  zone(s)."`); nonmanifold fixed copy already works when post=0 & split=0 (`"Fixed: resolved 12
  non-manifold vertices."` at `:1587–1600`); thin_walls advisory uses `thickness_ready` and will
  report 360 areas (delta −2 from 362; advisory only — tester/UX must accept or re-baseline).
- `Deep`: since normal repair returns clean, deep round1 `stopped:"clean"` (verified on clean
  output); no changes to D-F14-3 loop needed.

**Tests to add:**
- Owner ship regression: normal exit0, status `repaired` (or checked-with-warnings), 0 blocking,
  all diag zeros, pair_probe 0, |ΔV|≤0.01%, 3 shells + small volumes exact, changed outside zone
  =0, deterministic run-twice bytes, idempotent re-repair 0 actions, `--deep` clean; `--deep` on
  raw ship clean rounds1 stopped clean.
- Synthetic seam fixture (two overlapping panels/cube with localized crossing pair) cleans;
  cube_spike_120k stays unchanged (trigger/zone guard); dragon/owlbear/cavities/box unchanged.
- Rollback fixture: force reference/splice failure (e.g., test hook / invalid F) → mesh equals
  pre-pass, existing partial residual report unchanged.
- Determinism test: sorted component emission; repeated runs identical bytes.
- Thin-wall advisory delta test/expected value 360 on ship (or accepted delta).

**Budgets:** reference generation measured 1.11 s ship (0.48 rebuild + 0.03 simplify + export/
validation); Python splice 0.70 s; production Rust splice expected ≤0.15 s (hash-map/sort on 25k
faces; conservatively ≤0.7 s); remaining repair on clean mesh ~0.8 s → **~2.0–2.6 s wall** on
ship, well under 10 s. Dragon/owlbear skip before kernel work (no added runtime beyond existing
Branch A diagnostic already in repair); cube skips in trigger before kernel work (cluster extent
65% > 25%) — no 2 s rebuild cost.

---

## 6. Risks and open questions

1. **Global reference vs “local” D-F15-3**: output changes only 155/24,918 raw faces (outside-
   zone changed=0), but the reference F is computed by a global robust rebuild (~0.5 s ship).
   If the ruling forbids any global kernel call even as an oracle, this route is disallowed and
   DR-F14-1 closes negative (no tested truly local method reached 0 pairs; §7). Recommended
   reading: D-F15-3/D-F15-4 regulate the pass’s modifications/safety, which are local; the
   reference solver is an internal deterministic helper with rollback.
2. **Thin-wall advisory delta**: final geometry yields 360 thin-wall areas (min 0.01 mm) vs raw
   362 (advisory count −2). Advisory only, no verdict change; tester/UX should accept or
   re-baseline. If exact 362 is required, tune reference simplify tolerance/zone selection or
   accept as documented delta.
3. **Reference tolerance**: direct rebuild+simplify clean window is narrow (`tol = diag·4.3e-6`
   = 0.0014973 for ship; 0.0012 leaves 1 pair/3 NM-v; 0.0025 opens boundary). The recipe must
   validate F (strict/pairs0) and skip/rollback if out of window; parameters derived from mesh
   scale. Cube scaled tolerance produced clean 42-tri F, but zone guard rejects cube.
4. **Kernel import preconditions**: `Manifold::from_mesh_gl64` strict accepted ship raw despite
   12 NM vertices (edge pairing intact) but rejects boundary/NM edges; trigger gate checks these
   so skip is safe. `rebuild_solid` on open/non-orientable soup returns NotClosed/empty — must
   validate status and rollback.
5. **Determinism**: F generation deterministic (hash identical 2 runs); Python splice identical 2
   runs; Rust must avoid HashMap iteration order (sort components/faces; deterministic vertex
   map insertion). CLI repair on clean output deterministic (hash identical 2 runs).
6. **Report/status**: pre raw 29 pairs/12 NM, post clean; with early placement actions only
   `remesh_seam_zones`, self-intersections fixed, NM fixed (`split=0` message), status `repaired`
   exit0, thin_walls 360, disconnected 3. If run after normal repair instead, split6 + seam
   action and NM fixed copy would need UX wording; early placement avoids ambiguity. Confirm
   action count semantics (4 clusters vs 8 components) and new copy with UX R3.
7. **Generalization scope**: trigger intentionally skips dense/diffuse pair clouds (dragon 1,401
   pairs; owlbear 785–1,055), tall spike clusters (cube 65% diag), open/boundary meshes, and
   >150k tris. Only bounded localized seam-overlap classes (like ship) are attempted; all other
   fixtures stay byte-identical/unchanged. Generated corpus 321 could contain a small localized
   pair fixture that now gets cleaned (histogram delta) — tester should sweep and rule any
   deliberate change; if none meet trigger, histogram identical.
8. **Splice matching strictness**: requires every removed raw component boundary loop to exist in
   F (238/238 here; 509/509 edges). If any unmatched/mismatched component or unmatched non-debris
   F component appears, rollback. Unmatched F zero-volume debris (4-tri/1-tri) is dropped by
   volume/area filter; guard keeps this general.

---

## 7. Negative results (what does not work, with evidence)

- Local deletion + fill (any pair-face deletion heuristic, iterative): stalls at 11–22 pairs;
  fill re-crosses; volume can spike +20 mm³ on big sliver fills (§2.1).
- Local SDF/level-set remesh: 2–8.5 µm features require ≤2 µm voxels → ~850–13,300 s per cluster
  (extrapolated from measured 0.852 s at 0.05 mm) and ~10⁸–10¹¹ voxels; infeasible (§2.2).
- Kernel simplify globally: 1 residual pair at best, 1,305 verts / 2,600+ faces removed globally
  including 834 verts >50 mm from zones → fails zone-only and still not clean (§2.3).
- Self-boolean ship ∪/∩/− ship: 23–81 pairs, 49–104 boundary edges, 13–16 shells (§2.3).
- Rebuild_solid alone: pairs0/vol exact but exact-weld boundary/NM-v/deg defects; needs simplify
  + zero-area filter (§2.3).
- Exact/robust box-cut localpipe: topology defects remain (1 NM vertex + tiny 4-tri shell at
  best) and exact/robust booleans change 156–914 faces outside boxes (§2.3).
- F reference splice with F from repaired global output (`ship_rb_ks1e6_rep`) and raw: also
  works (spliced2: 24,948 tris, 0 pairs, strict, Δ+0.00016, 3 shells) but F generation requires
  repair/STL roundtrip and F had a tiny 4-tri shell; scaled direct rebuild+simplify is simpler
  and has no extra shell.
- Cube_spike full reference+splice: F rebuild collapses 120k tris to 42; splice zone=whole mesh
  (100%) → guard rejects; leave cube unchanged (§4).

---

## Appendix A — commands and key outputs

```
S=/home/sheppe/.hermes/cache/scratch/fettle-fix15/researcher
git archive 400fca3 | tar -x -C $S/repo-pin
(cd $S/probe && cargo build --release)   # ship_probe: diag, anatomy, pairs2, delpair,
#   kernel/ksweep/ksave/kbool/mround/rebuild/rbsplit/rbclean/localpipe/localref/splice_ref/
#   locbox/sdftest/zonestats/indexcost...
$PB=tools/verify/pair_probe/target/release/pair_probe
```
Key commands/results:
```
$PB ship.stl --pairs-out raw_pair_probe.json        -> 29 pairs, 12 nm_v, vol 690938.503316
$PB ship_normal.stl --pairs-out repaired_pair_probe.json -> 25 pairs, 6 nm_v, vol 690938.509336
ship_probe zonestats ship.stl -> 4 clusters [14,12,7,4] gap1.741; C1..C4 bboxes
ship_probe zonestats ship_normal.stl -> 4 clusters [14,12,4,2]
ship_probe zonestats dragon_head_1.stl -> 13 clusters, 1315 faces, pairs1401, 2.66s
ship_probe zonestats Owlbear_Cub_01_32mm.stl -> 57 clusters, 726 faces, pairs785, 8.50s
ship_probe zonestats cube_spike_120k.stl -> 1 cluster 7 faces, bbox diag 12.0/18.5=65%, 0.33s
ship_probe delpair ship.stl small 6 -> final pairs13 boundary0 nmv6 vol+0.0026 (10.2s)
ship_probe sdftest 0.2/0.1/0.05 -> 0.019s/1912 tris, 0.127s/6960, 0.852s/26952
ship_probe ksweep ship.stl -> tol0.004 pairs1 (vol+0.735); global 1305 verts removed (834 >50mm)
ship_probe kbool ship.stl -> union 81pairs/104bnd/14shells; intersect 23/50/16; subtract 36/49/13
ship_probe rbclean ship.stl 0.0014973 F_scaled.stl
  rebuild status NoError tris24526 verts11615 wall0.481s
  simplify tol0.0014973 tris23724 verts11214 wall0.027s
  out tris23724 deg4 shells3 pairs0 vol690937.922284 dvol-0.581032 total_wall1.112s
  (4 zero-area single-tri debris filtered -> F 23720 tris strict clean pairs0)
$PB F_scaled.stl -> pairs0, deg4, strict False, vol690937.922284, shells7 comps (3 real +4 deg)
python3 splice.py ship.stl F_scaled.stl ship_spliced5.stl raw_pair_probe.json
  raw24918 F23720 removed238 Fcomps250 matched238 zone_comps8 zone_raw_faces155 zone_F_faces95
  dropped[] final24858; wall 0.70s; twice identical hash 5d3f732f…fcc7cb
$PB ship_spliced5.stl -> boundary0 deg0 dup0 inc0 nm_e0 nm_v0 pairs0 strict True
  vol690938.453374 shells3: main19990/689576.121501, 681.164963/2436, 681.166910/2432
$PB ship_spliced5.stl --pairs-out ... changed: new95 rem155 total250; same24763
fettle repair ship_spliced5.stl -> exit0 status checked issues_remaining0 actions[]
  thin_walls360, disconnected3, vol690938.453374
fettle repair ship_spliced5.stl --deep -> exit0 rounds1 watertight true stopped clean
ship_probe kernel ship_spliced5.stl -> inspect Ok vol690938.453370 self_intersecting false;
  validate Ok; simplify0 tris24420 strict true pairs0
determinism: F_scaled 2 runs hash d721f37a…644885; repair output 2 runs hash 8d1a7d1b…b12db4
```

## Appendix B — code citations (pin `400fca3`)

- `crates/kernel/src/lib.rs:87–98` import (`from_mesh_gl64`); `:102–106` export; `:117–125`
  validate/validate_with_volume; `:170–178` simplify; `:181–189` inspect (`self_intersecting`);
  `:193–224` sdf_level_set; `:226–250` erode_by_ball. **Add** `rebuild_solid_positive_simplified`
  here (manifold-rust `Manifold::rebuild_solid(WindingRule::Positive)` +
  `Manifold::simplify`; `Manifold` from `from_mesh_gl64`).
- `crates/geom/src/diagnose.rs:88–96` strict_watertight; `:114–119` diagnose_welded/with;
  `:205–209` self-intersection bounded check; `crates/geom/src/intersect.rs:192–286`
  find_intersecting_pairs; `:293–354` TriangleIndex.
- `crates/geom/src/bowtie.rs:1–216` analyze_vertex_fans/split; `crates/geom/src/loops.rs`
  boundary_loops; `crates/geom/src/orient.rs:176–201` face/vertex components.
- `crates/repair/src/lib.rs:740–760` repair_with_control_impl weld/pre diagnostic (insert seam
  pass after `:756`); `:696–...` repair_with_options; `:1234–1240` post diagnostic/strict;
  `:1471–1542` self_intersections issue copy; `:1587–1650` nonmanifold_vertices issue copy;
  `:1850` thickness_ready advisory gate; `:1932` strict_pre; `:196` re-exports; `crates/repair/
  src/deep.rs:591` clean stop predicate (`strict_watertight && self_checked_clean`), `:627–642`
  strict/thickness final.
- `crates/repair/src/deep.rs:27–118` collapse_sliver_triangles; `crates/repair/src/fill.rs`
  fill loop helpers; `crates/repair/src/topology.rs:264–444` bowtie split validation (fix14).
- `docs/phase3-fix15/PLAN.md:21–39` goal/DoD D-F15-1…6; `docs/phase3-fix14/RESEARCH.md` §1
  (owner anatomy) and §2 (negative experiments).
- Owner hash: `owner/DnD_-_Ship_2.stl` sha256
  `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`.
