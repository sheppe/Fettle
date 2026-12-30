# R16-T1 — Research memo: owlbear cub deep repair feasibility (DR-F16-1)

Researcher: @researcher. **Code pin `940b7bf`** (release `fettle` sha256 `71947c87…`, built from
code `12be96c`; docs head `2d50fe1`). Owner copy
`~/.hermes/cache/scratch/fettle-fix16/owner/Owlbear_Cub_01_32mm.stl` sha256
`36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df` (never committed).
Scratch: `~/.hermes/cache/scratch/fettle-fix16/researcher/`. Deliverable:
`docs/phase3-fix16/RESEARCH.md`. Status: **COMPLETE — NO-GO for true clean; GO for honest
topology-completed partial (splitall 0 NM /1,029 pairs).**

---

## 0. Bottom line + recommendation

**NO-GO for shipping a true-clean `Owlbear_Cub_01_32mm.stl` in this phase; GO for a small honest
topology-completion fallback.** All measured reproduction numbers at `940b7bf` match the
coordinator exactly (raw 785 pairs; normal exit1, 960 pairs/8 boundary/12 NM; deep exit1 3
rounds `no_progress`, 975 pairs/12 NM, 0 boundary/NM edges/dup/deg/inconsistent, 3 shells,
vol 4,378.051471; fix7 output1,055 pairs). The defect is **dense intra-main-shell micro-fold
self-intersections** — 57–59 clusters across the whole model, pair clearances median20.5 µm,
pair faces tiny (median area2.3e-4 mm²), 633/785 shallow folds/crossing walls; only ≤51/975
pairs are inter-shell. No general structural edit removes them (weld best263 pairs with6,434
degenerate triangles; pair-safe bowtie split leaves12 NM; forced split closes topology at
1,029 pairs).

Kernel `rebuild_solid(WindingRule::Positive)` on the closed deep mesh is feasible and
high-fidelity — 14–20 s, 1.67 GB peak RSS, pairs0 **in-memory**, vol4,378.051146 (−0.000325 vs
deep), **99.934 %** of deep faces unchanged — but its output is not a clean Fettle mesh:157
sub-threshold sliver triangles + duplicate positions give boundary285/NM-v280/deg157 in memory
and pairs40/boundary238/deg160/44 shells after binary-STL f32. A prototype cleanup chain
reaches an **in-memory** strict, pairs0, 0-NM mesh (second rebuild after naive collapse + deep
repair), yet every binary-STL f32 output still leaves ≥4 pairs +2 NM vertices (or11 pairs/5 deg
at strict topology); quantization nudges/grid searches/rebuild cycles all fail to reach zero.
Clean means clean on the independent pair_probe of the actual STL (D-F16-3); a near-clean
in-memory mesh cannot be reported clean. The chain also costs ~220 s added (>120 s D-F16-5)
and ~1.7 GB peak RSS.

**Recommended alternative (D-F16-1 minimum):** small general **forced bowtie-completion** in
deep when closed-edge topology remains blocked by residual pairs + NM vertices. Measured on the
owner deep result (`splitall`): **NM vertices12→0, strict watertight true (all topology zeros),
STL durable, kernel validate Ok, volume unchanged (Δ+0.00000016 mm³), 4 shells unchanged
(main+38/14/10), thin walls223 unchanged, 1,029 intersecting pairs reported blocking, exit1
partially_repaired** — 26 pairs better than fix7's1,055, honest (no pair hiding), deterministic
byte-identical2 runs, ≤~2–5 s added / no kernel / ~650 MB. If the coordinator prefers lower
pair count over topology closure, keep current deep 975 pairs+12 NM; both are honest partials.
Full evidence, failed routes, and costed recipe in §3–§7.

---

## 1. Structure of the defect (measured; pin `940b7bf`)

### 1.1 Raw / normal / deep state (re-measured in scratch)

Raw owner copy sha `36a599da…13df`: **1,599,871 tris**, 799,901 welded verts, **14 shells**
(diagnose; 22 edge-connected face components incl.21 tiny 1–38-tri shells + main1,599,791;
8 negative shells), boundary **430**, NM edges **13**,
NM vertices **24**, inconsistent **8**, degenerate **1**, duplicate **4**, volume **4,378.087446**
mm³, **785 intersecting pairs / 726 faces**. Normal repair: exit 1, 29.2 s, 548 MB peak RSS,
1,600,004 tris; boundary 8, NM edges 0, NM vertices 12, 0 inc/deg/dup, shells 3 (face
components; `pair_probe` shell_stats 4 incl. tiny closed shells), volume 4,378.051472, **960
pairs / 793 faces**. Deep: exit 1, 101.5 s wall (80.9 s deep), 633 MB peak RSS, rounds 3
`stopped:"no_progress"`; 1,600,010 tris; boundary 0, NM edges 0, **NM vertices 12**, 0 inc/deg/
dup, shells 3, volume 4,378.051471, **975 pairs / 799 faces**; 12 NM vertices all 2-fan, every
one has a fill-patch face id ≥ 1,599,8xx in a fan. Fix7 output (`fettle-bool/owlbear_repaired.
stl`, sha `b4a92c1e…5baf`): 1,600,010 tris, 4 shells, 0 boundary/NM, vol 4,378.051474,
**1,055 pairs / 839 faces** — topology closed but never pair-clean.

### 1.2 Pair geometry and spatial clusters

All pair faces are tiny triangles everywhere on the mesh (pair-face bbox spans
(−64.21,−24.58,0.0)–(−41.25,−6.34,22.63) vs model 40.61 mm diagonal). Pair face areas median
2.3e-4 / 2.2e-4 mm², min edge median 0.016 mm, centroid distance median 0.0205 mm, vertex
clearance median 0.0046 mm, triangle distance median 0.00015 mm (max 0.0067), |normal dot|
median 0.68. Raw classes: **shallow_fold_over 364, crossing_wall 269, near_coincident_opposite
122, near_coincident_same 29, coplanar_same 1**; normal: 419/314/190/36/1; deep: 422/318/196/
38/1. This is not a ship-style duplicated panel at 2–8 µm; it is hundreds of tiny overlapping/
folded micro-sheets (clearances mostly 0.001–0.05 mm) spread over the whole model, concentrated
in 57–59 small micro-clusters.

Spatial clusters of pair faces (AABB union-find, gap = 0.005·diag = 0.203 mm; `zonestats`):

| state | pairs | pair faces | clusters | top cluster sizes (faces) | cluster bbox diag min/med/max | top1 / top5 face share |
|---|---:|---:|---:|---|---|---|
| raw | 785 | 726 | **57** | 129, 93, 90, 47, 42, 21, 21, 20 | 0.035 / 0.088 / **1.050 mm** | 17.8% / 55.2% |
| normal | 960 | 793 | 59 | 146, 103, 100, 50, 45, 23, 23, 20 | 0.032 / 0.088 / 1.040 mm | 18.4% / 56.0% |
| deep | 975 | 799 | 59 | 146, 103, 100, 50, 45, 29, 23, 20 | 0.032 / 0.088 / 1.040 mm | 18.3% / 55.6% |

Top clusters persist across raw → normal → deep (same centers, e.g. C1 (−49.9,−7.1,7.1)–
(−49.1,−6.7,7.5), C2 (−56.0,−14.2,5.2)–(−55.9,−13.7,5.3), C3 (−49.2,−20.2,10.5)–
(−48.9,−20.1,11.1), C4 (−56.8,−11.2,3.6)–(−56.5,−11.0,3.8), C5 (−64.2,−18.5,17.1)–
(−64.1,−18.4,17.2)) and grow slightly under repair; only ~15 new pairs appear deep round 2.
535/785 raw pairs are within 0.6 mm of a raw bowtie vertex; 250 are far. NONE of the raw pairs
is a pair-within-same-face; all are proper triangle-triangle crossings/fold-overs.

### 1.3 Shell membership

Raw: **717/785** pairs are intra main-shell (shell 0, 1,599,791 tris); 68 are between shell 0
and the tiny 1–38-triangle debris shells (most of the tiny raw face components disappear during normal
repair). Normal/deep: **909/960** and **924/975** pairs are intra shell 0; the remaining
**51** are between shell 0 and one tiny shell (shell 3; 10/14/38-tri debris). Thus inter-shell
union can address at most ~5–9% of pairs; the dominant defect is intra-shell micro-fold
self-intersection. Fix7's 4-shell output has the same character (1,055 pairs over the main
surface).

### 1.4 Where repair adds pairs

At raw→normal: +175 net pairs; pair faces with face id ≥1,599,800 (fill additions) =91, and
**234/960** normal pairs involve a fill-patch face; 960−234=726 old/other pairs. Deep round 2
adds a 6-triangle fill patch (+15 pairs → 975; 249/975 pairs involve fill faces). This matches
fix13's trace (fill +234 round 1, +18 deep round 2) adjusted for fix14's pair-validated split:
the old 726 pairs remain; fill patches add at the same existing clusters (not a new region),
and the fill-patch faces themselves also account for the 12 residual bowtie vertices.

### 1.5 What the defect is / is not

- Not a duplicated closed shell pair (only 717 raw pairs intra main + 68 with debris; no
  intersecting whole shells).
- Not mostly µm-scale layer coincidence: clearances median 0.0205 mm (p10 0.0066), 20× larger
  than ship's 0.002–0.0085 mm layers; 364+269 =633/785 are shallow fold-overs/crossing walls of
  sub-0.1 mm triangles.
- It is a dense distribution of tiny folded/overlapping surface features (57 micro-clusters;
  max cluster bbox 1.05 mm; median 0.088 mm), i.e. an intrinsic source/surface-quality condition
  of this ultra-dense 1.6M-triangle cub model (223 thin-wall areas down to 0.008 mm), not one
  localized seam.
- The 12 deep residual NM vertices are all **bowties at fill-patch faces** (each face id ≥
  1,599,8xx), which the pair-validated split (D-F14-4) refuses because every candidate offset
  adds pairs; the 24 raw bowties were mostly resolved/removed earlier.


## 2. Why deep stops where it does (measured round trace)

`--deep --max-rounds 1` (deep `round_budget`): **round 1 = normal repair** — boundary8, NM edges
0, NM vertices12, pairs **960**, volume 4,378.051472, actions: remove_degenerate×1, duplicate×4,
nonmanifold_faces19, reorient12, dangling17, fill_holes116, fill_geometry_validation66,
split_bowtie_vertices×8, split_pinch_vertices×7, flip_shells×2. Raw pairs785 → 960 (+175 net:
+234 fill-patch pairs, −~59 removed/changed by dedupe/dangling/splits).
`--deep --max-rounds 2` (round_budget): round 2 adds remove_loose_vertices45, **fill_holes1 +
fill_geometry_validation1** (+6 triangles; boundary8→0, pairs960→**975**, +15), NM remains12,
pairs975. Full default run: round 3 is a complete no-op (normal repair sees the 8-edge hole
already filled since round2; all actions0; signature identical to round2) → `stopped:
"no_progress"` with **rounds:3** (includes the final no-progress round), deep elapsed 80.9 s.
The 12 remaining NM vertices are exactly the fill-patch bowties created in round 1/2; D-F14-4's
pair-validated split refuses all 12 because every candidate offset creates new intersecting pairs
(this is why fix14 changed the old "split all" flow). In fix7's pre-D-F14-4 flow all bowties were
split (20 parents/20 new verts in fix13 trace) → NM 0, strict topology true, but pairs rose to
**1,055**; current pair-safe refusal leaves 12 NM vertices and 975 pairs. The 12 residual
vertices are located at micro-clusters: C1 (−49.9,−7,7.1)/(−55.96,−13.97,5.22),
C2 (−49.05,−20.2,10.8), C3 (−56.9,−7,3.7), C4 (−59.5,−21.4,0.6)/(−62.3,−16,0.9), etc.; every
one has a fill face id ≥1,599,8xx in a fan (full fan table in `deep_anatomy.txt`).

---

## 3. Candidate general methods — measurements

All scratch outputs under `fettle-fix16/researcher/out/`. Owner file remains scratch-only.
Route order: (a) kernel clean reference, (b) inter-shell union, (c) structural fixes, (d) bowtie
completeness, (e) hybrid/cleanup. **No route produced a clean binary STL** (independent pair_probe
0 pairs + strict watertight + kernel validate); measurements and failure points below.

### 3.1 (a) Kernel clean reference (`rebuild_solid(WindingRule::Positive)`)

- **Raw / normal cannot be imported strictly**: raw kernel `inspect/validate/simplify` all
  `Err(NotClosed)` (430 boundary edges; 0.99 s); normal-repair output import `NotManifold`
  (8 boundary edges + 12 NM vertices). Rebuild must start from the **deep** state (or another
  closed-edge state with only NM vertices/pairs).
- **Deep input** (1,600,010 tris, 12 NM vertices, 0 boundary/NM edges): `from_mesh_gl64` NoError
  (4.3 s import in probe); `rebuild_solid(Positive)` **NoError**, **12.9–20.5 s** (host load
  varies), 1,602,114 tris / 800,851 verts, **pairs 0 in-memory**, volume **4,378.051146**
  (deep 4,378.051471 → Δ −0.000325; raw 4,378.087446 → Δ −0.036300 mm³ = −0.00083 %, well
  inside 0.1 %), kernel `inspect` self_intersecting=false, `validate Ok`.
  **In-memory Fettle exact-weld diagnostics of the export are NOT clean**: boundary285, NM
  edges0, NM vertices280, degenerate triangles157, duplicate0, shells6, pairs0 — because the
  157 sliver triangles have area ≤ diag²·1e-12 = 1.65e-9 mm² and are masked by `diagnose`
  (shortest edges median 3.2e-6 mm, max 9.3e-4, long edges up to 8.5 mm; full edge-count audit
  is `{2: 2,403,171}` — topologically manifold including the slivers). **Binary STL (f32)
  roundtrip**: pairs **40**, boundary238, NM vertices270, degenerate160, shells44 (kernel
  validate true but Fettle strict false). `fettle repair` normal on that STL: exit1, leaves
  pairs33, boundary238, NM vertices180, degenerate160, open holes issue — not repairable by the
  existing pipeline.
- **Fidelity of the rebuilt surface (if a clean STL could be produced)**: comparing f32 face
  coordinate keys, **1,598,961 / 1,600,010 deep faces (99.934 %)** are exactly unchanged in the
  rebuild; 1,049 faces replaced/added; tris +2,104 (+0.132 %), verts common 799,711/799,871
  (99.98 %), rebuild adds1,082 verts (some nearest moved ≤0.032 mm, median new-vertex distance
  to raw surface <0.001 mm). Volume Δ −0.000325 vs deep. So it is a very-high-fidelity
  whole-mesh reference, not a destructive retopology — the sole blocker is f32 durability of
  its ~1–2k sub-micron sliver/duplicate vertices.
- **Kernel simplify ladder on the rebuilt Manifold** (`rbloop`, tol 0 →1e-3; 110.9 s total for
  9 tolerances): tol0: deg157/bnd285/nmv280/pairs0; 1e-7: deg130/bnd260/nmv248/pairs0;
  1e-6: deg84/bnd186/nmv177/pairs0; 1e-5: deg53/bnd127/nmv119/pairs7; 5e-5: deg59/bnd127/
  nmv120/pairs16; 1e-4: deg59/bnd125/nmv119/pairs13; 2e-4: deg53/bnd109/nmv107/pairs10;
  5e-4: deg50/bnd110/nmv107/pairs17; 1e-3: deg54/bnd108/nmv105/pairs38; kernel self flag
  true for every tol>0. No tolerance gives strict/pairs0; larger tolerances add self
  intersections.
- **Pre-simplify deep before rebuild** (`rbinpre`): tol1e-4: pre tris1,599,834 (7.4 s) →
  rebuild1,601,554 tris, deg98/bnd176/nmv175/pairs1 (37.7 s); tol2e-3: pre1,559,426 tris →
  rebuild1,560,476, deg50/bnd80/nmv85/pairs8, vol4,377.993503 (Δ −0.058 vs raw). Not clean.
- **f32 import / tolerance**: `Manifold::from_mesh_gl` f32 (tolerance floored7.75e-6) rebuild:
  1,601,974 tris, deg111/bnd231/nmv226/deg125/pairs0 in-memory, STL/export still dirty;
  importing with explicit tol1e-4: deg106/pairs4; worse.
- **Simplify after rebuild** (`rbseq` tol1.746e-4 + second rebuild): 1,601,028 tris, deg28,
  boundary68, NM vertices66, pairs2 in-memory; STL not clean. `simloopcache` on the in-memory
  strict clean lab2 mesh tol0/1e-6/1e-5/1e-4/1e-3: STL pairs11/8/16/10/55, deg5/6/5/6/5,
  boundary3/6/3/6/3 — nothing clean.
- **Determinism / cost**: kernel rebuild deterministic geometry; exact output repeat hash
  check pending; runtime ~13–20 s, peak RSS measured below. It fits the ≤120 s added budget by
  itself but cannot emit a clean STL.

### 3.2 Cleanup chain around the kernel reference (best near-clean, still not clean)

Because the raw rebuild output has157 masked slivers and duplicate-position vertices, a chain
was prototyped in probe (scratch):
1. `rbcache deep` → rebuild export (in-memory exact: boundary285/nm_v280/deg157/pairs0; STL
   pairs40/boundary238/deg160).
2. Collapse tiny slivers (`collapse_tiny_mesh`: shortest-edge collapse on `area ≤ eps`, 116
   collapses, ~12 s): **boundary0, NM edges6, NM vertices40, deg0, pairs0**, vol4,378.051146,
   kernel self=false, STL pairs? (see below).
3. Run existing `deep_repair` on it (3 rounds, ~64 s): in-memory **boundary0, NM edges0, NM
   vertices2, deg0, pairs0**, vol4,378.051145, kernelself true, shells6. Binary STL export:
   boundary3, NM vertices5, deg5, pairs11.
4. Second `rebuild_solid(Positive)` on that mesh (13.3 s): **in-memory strict true,0 pairs,
   boundary0, NM edges0, NM vertices0, deg0, shells6, vol4,378.051145**, kernel self=false.
   But its binary STL export is still **boundary3, NM vertices5, deg5, pairs11** because f32
   quantization: 3 duplicate-position groups (4 excess vertex copies) +5 deg faces; 11 pairs
   at four micro-spots (C2 −49.02,−20.23,10.80; C1 −55.965,−14.12,5.236; C5
   −56.87,−22.81,20.23; −56.67,−11.18,3.78).
5. F32-side cleanup attempts on that strict in-memory mesh:
   - nudge duplicates + fix deg via f32 ulp moves → **strict true, unique positions, STL
     clean topology, but pairs22** (moving the touching duplicate copies / sliver vertices
     creates folds with nearby surfaces); uniform grid-offset scans gave pairs8–32;
   - `f32fixloop` (quantize→rebuild_solid repeatedly): it1 pairs0 but deg10/bnd22/nmv20, it2
     deg19/bnd35/nmv33, it3 deg27/bnd41/nmv42 — diverges on degenerates;
   - deep repair on the f32 STL: 8 pairs +2 NM vertices; `rebuild_solid` then deep again:
     **4 pairs +2 NM vertices, boundary0/deg0, strict false, vol4,378.051145**
     (`cycle2_deep.stl`; full cycle cost >170 s and no clean result); a third rebuild worsened
     to7 pairs; `simplify` on the strict mesh also could not remove the f32 defects.
   - `splitall` on `cycle2_deep.stl`? (not run; splitall on deep base gives1,029 pairs; see
     §3.4.)
6. **Conclusion of (e)**: a clean in-memory solid exists but **cannot be emitted as clean binary
   STL** by any tested generic cleanup; the final f32 grid forces ≥4 pairs or ≥5 deg/NM defects.
   The owner's output is binary STL; D-F16-3 forbids calling a non-clean STL clean.

### 3.3 (b) Inter-shell union

Raw pair shell pairs: **717/785 intra shell0** (main 1,599,791 tris); remaining68 main-vs-tiny
shells. Normal: **909/960 intra shell0**, 51 main-vs-shell3 (tiny). Deep: **924/975 intra
shell0**, 51 main-vs-shell3. Only ~5–9 % of pairs are inter-shell; the main shell is open in
raw (430 boundary) and its self-intersections are intra-shell. Kernel `union_all`/self-union
requires closed imported shells; raw main shell fails `NotClosed`, normal fails `NotManifold`;
on deep the dominant 924 pairs are intra-main and would still need `rebuild_solid`/resolution.
So inter-shell union is **not a route to clean** (would leave ≥924 pairs) — not pursued beyond
the shell accounting + import failure measurement.

### 3.4 (d) Bowtie completeness trade-off

- Current deep: pair-safe refusal leaves **12 NM vertices + 975 pairs**.
- Forced completion on the deep output (`fettle_geom::split_nonmanifold_vertices` on all12
  remaining bowties; probe `splitall`): **NM vertices0, strict true, boundary0/NM edges0/deg0/
  dup0, shells4, STL durable, kernel validate Ok, volume4,378.051471, pairs1,029** (pair count
  rises +54 from975; 26 fewer than fix7's1,055; mirrors fix7 topology-closed 4-shell state).
  Runtime of split itself small (probe whole command 17.3 s incl. two 5.7 s pair scans + STL
  load/write). This is the cleanest honest **topology-closed** state achievable with existing
  passes and no hidden residuals.
- All-split on raw (fix7 flow) gave1,055 pairs; fix13 trace +1,055; current deep + splitall 1,029
  is the best topology-closed count measured.

### 3.5 (c) Structural pair fixes

- Pair geometry is not a µm duplicate-panel layer: median clearance20.5 µm, triangle distance
  0.15 µm; 633/785 shallow fold-over/crossing walls of sub-0.1 mm triangles; 57 clusters over
  the whole model. A global tolerance weld must move vertices by ≥ clearances to merge sheets
  and will also merge the many thin features (223 thin walls0.008 mm); fix14's owlbear tolerance
  experiments and ship weld results already showed weld cannot reach0 pairs without boundary/
  volume damage. Measured owlbear deep `tol` sweep: eps≤5e-5 no merges (975 pairs);1e-4 merges1
  →970 pairs +2 NM edges +1 duplicate;1e-3 merges81 →784 pairs/47 NM edges/19 NM verts/104
  degenerate;1e-2 merges3,405 →263 pairs/416 NM edges/6,434 degenerate;5e-2 merges469,839
  →1,245 pairs/915,394 degenerate;1e-1 volume drops1.306 mm³, still417 pairs/1.35M degenerate.
  No clean point; weld destroys geometry long before pairs→0.
- Near-duplicate face deletion/drop small fans/regular simplify cannot clear intra-main dense
  folds without deleting real geometry; fix13 had already shown fill rejection gives238–243
  boundary edges and still752–773 pairs; pair-safe split leaves975. Therefore structural
  global edits are not a route to zero pairs; recorded as negative.


## 4. Policy / quality trade-offs and controls

### 4.1 Trade-off table (measured on owner file)

| candidate | STL clean on pair_probe? | tris / verts | shells (pair_probe) | volume mm³ (Δ) | thin walls | runtime added | peak RSS | determinism |
|---|---|---|---:|---|---:|---:|---:|---|
| current raw deep (baseline) | no (975 pairs, 12 NM) | 1,600,010 / 799,871 | 4 (main+38/14/10) | 4,378.051471 | 223 (0.0081) | — (101 s wall) | 633 MB | **byte-identical 2 runs** sha `d2c77568…3196` |
| **splitall fallback** (recommended honest) | no (1,029 pairs, 0 NM, **strict true**) | 1,600,010 / 799,871 | 4 (unchanged) | 4,378.051471398 (+0.00000016 vs deep) | 223 (0.0081) | ≤~2–5 s pass (probe17.3 s incl. 2 pair scans) | ~650 MB (no kernel) | **byte-identical 2 runs** sha `455fb5e5…fec8` |
| kernel `rebuild_solid(Positive)` (in-memory) | no (STL pairs40/deg160/boundary238/NM-v270) | 1,602,114 / 800,851 | 6 in-memory →44 after STL f32 debris | 4,378.051146 (−0.000325 vs deep; −0.036300 vs raw) | 200 (0.0096) | ~13–20 s rebuild | **1.67 GB** (1,671 MB) | cache hash identical 2 runs `d0673b5f…` |
| rebuild+collapse+deep+2nd rebuild (in-memory strict/pairs0) | no (f32 STL pairs11/deg5/bnd3/NM-v5) | 1,601,856 / 800,726 | 6 | 4,378.051146 | 201 (0.0081) | ~107 s | ~1.7 GB | rebuild deterministic; chain not fully repeated |
| cycle2 near-clean (`cycle2_deep.stl`) | no (4 pairs, 2 NM) | 1,601,860 / 800,729 | 6 | 4,378.051146 | 197 (0.0082) | **~220 s** (violates ≤120 s) | ~1.7 GB | cycles non-monotone (cycle3 worse:7 pairs) |
| inter-shell union | n/a —924/975 pairs intra main shell | — | — | — | — | — | — | — |
| tolerance weld (`tol` deep sweep) | no — eps1e-4:970 pairs+2 NM-e+1 dup; 1e-3:784 pairs/47 NM-e/104 deg; 1e-2:263 pairs/6,434 deg; 5e-2:1,245 pairs/915,394 deg | 1,600,010 | 3 | 4,378.056480 @1e-2 | — | ~7–8 s/eps scan | — | — |

**Whole-mesh replacement fidelity (if a clean STL could be built):** kernel rebuild keeps
**99.934 %** of deep faces bit-identical at f32 coordinates (1,598,961/1,600,010), adds only
2,104 tris (+0.132 %) and1,082 verts (+0.135 %), preserves volume to −0.000325 mm³, moves only
micro-sliver vertices (new-vertex nearest raw distance median <0.001 mm, max0.032 mm; 799,711/
799,871 deep vertices present unchanged). Geometry/feature sharpness is preserved; the obstacles
are (i) kernel creates extra tiny debris shells (6 in-memory; 44 tiny components after f32 STL
without cleanup), (ii)157 Fettle-degenerate sliver triangles +3 duplicate-position groups,
(iii) binary-STL f32 rounding of the strict in-memory mesh creates5 deg faces +11 pairs; all
quantization/grid/nudge/re-simplify/rebuild cycles tested left ≥4 pairs or ≥2 NM vertices. A
repair tool could accept a0.13 % retriangulation only if the output were validated clean; it is
not; D-F16-3 forbids shipping/declaring it clean. Thin-wall advisory falls223→197–201 (min
~0.008 mm unchanged).

### 4.2 Controls

| control | baseline at 940b7bf | effect of recommended forced-split fallback |
|---|---|---|
| owner ship `DnD_-_Ship_2.stl` normal/deep | exit0 repaired2.1 s,24,858 tris,0 pairs,vol690,938.453374,thin360; deep raw round1 clean | **unchanged** — seam pass resolves early; gate requires residual NM>0+pairs>0 |
| dragon raw/repaired | 1,401 pairs; raw5 NM/boundary19, repaired strict0 NM | **unchanged** — gate requires closed edges (raw has boundary) and NM>0 (repaired0); no extra kernel call |
| `owlbear_repaired.stl` (fix7) | 1,055 pairs,4 shells,strict true,0 NM | **unchanged** — gate NM>0 fails |
| owner normal repair | exit1 partial960 pairs,8 boundary,12 NM | **unchanged** (gate is deep-only; normal untouched) |
| corpus 321 / fixtures | tester baseline | gate only deep finalization when closed-edge residual pairs+NM remain; expected0 deltas, tester sweeps and coordinator rules any old→new |
| owner deep | exit1,975 pairs,12 NM, not strict | **changes deliberately** → exit1 partial,**1,029 pairs,0 NM,strict true**,vol same,thin223; old→new pairs+54,NM−12; pairs remain blocking/honest |

### 4.3 Policy recommendation

**NO-GO for a shipped true-clean owlbear in this phase.** Recommend the small generic
**honest forced-bowtie-completion fallback** above: it restores fix7's topology-closed state
(0 boundary/NM edges/NM vertices, strict watertight,4 shells) while **not hiding the 1,029
pairs**; `--deep` stays exit1 `partially_repaired`, self-intersections issue blocking/counted,
no `repaired`/exit0. It is26 pairs better than fix7's1,055, ~2–5 s added, no kernel/peak-memory
risk. If coordinator prefers lower pair count over topology closure, keep current975/12 NM.
Any true-clean attempt needs a follow-on specifically for f32-stable grid cleanup; the clean
in-memory reference exists with99.93 % face fidelity but no tested generic method emits a clean
binary STL today.

## 5. Feasibility verdict + costed R2 recipe

### 5.1 Verdict: NO-GO for true clean; GO for honest topology-completion alternative

**Why NO-GO (measured):**
1. The defect is785→975 dense intra-main-shell micro-fold intersections across57–59 clusters;
   no general/structural edit reaches zero (tolerance weld best263 pairs with6,434 deg faces;
   inter-shell union covers≤51/975; pair-safe split leaves12 NM; forced split closes topology
   at1,029 pairs; fix15 seam gate correctly skips >100 pairs/57 clusters/>150k tris).
2. Kernel `rebuild_solid(Positive)` on the closed deep mesh yields an **in-memory** clean solid
   (pairs0,vol4,378.051146,99.93 % of deep faces bit-identical) but its exported mesh has157
   Fettle-degenerate sliver triangles +duplicate positions → boundary285/NM-v280/deg157 in
   memory and pairs40/boundary238/deg160/44 shells after binary-STL f32. A cleanup chain
   (naive collapse→deep repair→second rebuild) reaches **in-memory strict true,0 pairs,0 NM,
   0 deg** (tris1,601,856) yet every f32 STL still leaves≥4 pairs+2 NM (or11 pairs/5 deg at
   strict topology); nudge/grid/f32-fix/rebuild cycles fail to reach clean; runtime ~220 s
   added >120 s budget, peak RSS~1.7 GB. D-F16-3 forbids reporting this clean; no true-clean
   R2 recipe is safe to hand off.
3. **Best honest state:** forced bowtie completion on deep (`splitall` result): **0 NM,
   strict true all topology zeros,1,029 pairs blocking/counted,4 shells (main+38/14/10),
   vol4,378.051471399, thin223, kernel validate Ok, STL durable, deterministic**; improves
   fix7's1,055 by26 pairs, honest partial exit1.

### 5.2 Costed recipe — R2 (recommended honest fallback, small change)

- **Where:** `crates/repair/src/deep.rs` finalization after the round loop/final diag (or when
  `stopped=="no_progress"` before report patch): function
  `complete_residual_bowties_if_topology_closed(&mut final_mesh, &mut final_diag, ...)`.
- **Gate (general, scale-free):** `final_diag.boundary_edges==0 && non_manifold_edges==0 &&
  inconsistent_edges==0 && degenerate_triangles==0 && duplicate_faces==0 &&
  self_intersections_checked && self_intersections>0 && non_manifold_vertices>0`. No file/name/
  coordinate checks. (Ship/dragon_repaired/owlbear_repaired have NM vertices0; dragon raw/normal
  has boundary>0; normal path untouched.)
- **Algorithm:** call existing `fettle_geom::split_nonmanifold_vertices(&mut mesh)` (all fans,
  durable offsets; deterministic; moves only bowtie fan vertices). Re-diagnose with the existing
  polled diagnose; accept only if `non_manifold_vertices` decreased to0 and all topology
  counters remain0 and `strict_watertight` becomes true; else rollback mesh/report. Do **not**
  alter self-intersection honesty: recompute post diagnostic (probe:975→1,029); issue remains
  blocking, status `partially_repaired`, exit1. Record action `split_bowtie_vertices` (or
  UX-ruled `complete_bowtie_splits`) count=fan splits (probe moved12 vertices) with detail
  `"Split 12 remaining bowtie vertices to close topology despite residual self-intersections
  (pairs remain blocking, not hidden)."`; update nonmanifold_vertices issue to fixed count12;
  self_intersections stays unfixed count1,029 (2M cap). Result sentence: existing partial
  form with self-intersections remaining; UX to rule exact wording; never exit0/repaired.
- **Budget:** whole `splitall` probe17.3 s incl. two6 s pair scans+STL I/O; split itself ~1–3 s;
  deep wall expected ~103–106 s (baseline101 s; added ≤~5 s), peak RSS unchanged~633 MB,
  no kernel; under600 s. Deterministic byte-identical2 runs sha`455fb5e5…fec8`; kernel
  validate Ok; thickness223.
- **Tests:** owner deep regression exit1 partial, strict true all zeros,0 NM, pairs on
  independent pair_probe=1,029, volume4,378.051471±0.001, shells4(38/14/10 intact), thin223,
  deterministic2 runs, kernel validate Ok; normal unchanged960/8 boundary/12 NM; ship
  normal/deep unchanged clean; dragon raw/repaired unchanged1,401; owlbear_repaired unchanged
  1,055; cube/cavities unchanged; corpus321 histogram swept (expect0); synthetic dense-pair
  bowtie fixture hits gate; rollback fixture leaves original partial.
- **Failure handling:** any diagnose/validation mismatch → no mesh/report mutation (today's
 975/12 NM output stays); poll around split; no kernel call.
- **Thin walls/verdict:** advisory unchanged223/min0.0081; status partial exit1; no repaired.

### 5.3 If true clean must be pursued (future R&D, not R2)

The clean in-memory reference exists (`lab2_rebuild.cache`: strict true,pairs0,0NM/deg/bnd,
vol4,378.051146,tris1,601,856,6 shells) and preserves99.93 % of faces; the remaining work is an
**f32-stable STL emitter/quantization stabilizer** (currently3 duplicate-position groups,5 deg
faces,11 pairs from f32 rounding; all tested nudges/grid offsets/rebuild cycles leave≥4 pairs
or≥2 NM). Chain budget: kernel rebuild1.67 GB/13–20 s + cleanup deep64 s + second rebuild13 s +
cycle deep60+39 s... >220 s added >D-F16-5 120 s; would need a dedicated low-level solver or an
output-format/relaxed-rule decision. Not recommended in this phase.

## 6. Risks, open questions, negative results

- **Shipping whole-model rebuild as-is:** cannot emit a clean STL — strict fails (deg157/
  boundary285/NM-v280 in memory; pairs40/debris shells after f32); regresses shell structure
  and leaves blocking issues; not acceptable under D-F16-3.
- **Forced-split fallback risk:** knowingly raises reported pairs975→1,029 (+54) to close12 NM
  vertices (strict true); must be explicitly ruled/copy-visible; pairs never hidden. If
  coordinator prefers lower pair count over topology closure, keep current975/12 NM; both honest
  partials. D-F16-1 asks at minimum fix7 topology-closed, so splitall recommended.
- **Open question:** can an f32-aware reconstruction (snap/merge on the f32 grid inside the
  kernel, or a dedicated grid-stabilization solver) emit a clean STL? Tested f32 import,
  tolerance1e-4, pre-simplify1e-4/2e-3, f32fixloop, grid-offset scans, cleanup cycles — all
  failed; a dedicated f32-stable arrangement implementation remains open R&D outside R2 budget.
- **Open question:** full-chain determinism not repeated end-to-end; kernel rebuild cache and
  splitall STL were repeated identical. Any shipped fallback must be deterministic by
  construction and tested.

## 7. Negative results (measured; reproducible from Appendix A)

1. **Kernel rebuild alone:** in-memory0 pairs/vol4,378.051146 but157 deg triangles/285
   boundary/280 NM vertices masked; binary STL pairs40,boundary238,NM-v270,deg160,shells44;
   normal repair on that STL leaves33 pairs/238 boundary; deep repair4 rounds leaves11 pairs/
   3 NM,vol4,378.051145 — not clean.
2. **Kernel simplify ladder** on rebuilt Manifold (0→1e-3): every tol leaves≥50 deg or≥53
   boundary or≥7 pairs; kernel self flag true for tol>0; none clean.
3. **Pre-simplify deep before rebuild** tol1e-4/2e-3: rebuild outputs deg98/pairs1 and deg50/
   pairs8 with boundary/volume drift; not clean. **f32 import / tol1e-4:** deg125/pairs4; worse.
4. **Rebuild→collapse→deep→second rebuild:** in-memory strict/pairs0/0NM/0deg (tris1,601,856)
   but f32 STL pairs11/deg5/bnd3/NM-v5 (dup positions3 groups); not clean.
5. **F32 cleanup attempts:** duplicate/deg nudging→strict but pairs22; 5 grid offsets→pairs
   8–32,deg1–5; f32fixloop→pairs0 but deg8→10→19→27; deep on f32 STL→8 pairs/2 NM; next
   rebuild+deep→4 pairs/2 NM (`cycle2_deep.stl`); third rebuild→7 pairs; simplify on strict
   mesh tol0–1e-3→pairs8–55/bnd≥3, and larger tol2e-3/5e-3/1e-2/2e-2→pairs55/137/338/586
   with volume drift −0.058/−1.13/−3.09/−7.20 mm³. Runtime of chain >220 s.
6. **Tolerance weld deep:** eps≤5e-5 no merges;1e-4 merges1→pairs970+2 NM edges+1 dup;1e-3
   merges81→pairs784/47 NM edges/104 deg;1e-2→pairs263/6,434 deg;5e-2→pairs1,245/915,394 deg;
   cannot clean without destroying geometry.
7. **Inter-shell union:**924/975 pairs intra main shell; raw/normal main shell not kernel-
   importable (NotClosed/NotManifold); only≤51 pairs inter-shell; cannot reach clean.
8. **Pair-safe split current:** normal/deep split8/leaves12 NM; forced split all closes NM at
   1,029 pairs (honest partial; +54 vs975,−26 vs fix7).

---

## Appendix A — commands / evidence (scratch; no owner files committed)

```
S=/home/sheppe/.hermes/cache/scratch/fettle-fix16/researcher
PB=/home/sheppe/projects/fettle/tools/verify/pair_probe/target/release/pair_probe
# baseline (owner sha 36a599da…13df)
$PB owner.stl / normal.stl / deep.stl -> 785/960/975 pairs; strict false/true etc
ship_probe anatomy <stl> csv ; ship_probe zonestats <stl>
ship_probe tol deep.stl ; ship_probe thick <stl> 0.8 ; ship_probe splitall deep.stl out.stl
# kernel rebuild
ship_probe rbcache deep.stl rebuild_deep.cache       # 15-18s,1.67GB peak,1,602,114 tris
ship_probe cachecheck <cache> out.stl                # in-mem diag / STL diag / pairs
ship_probe rbloop deep.stl 0 1e-7 1e-6 1e-5 5e-5 1e-4 2e-4 5e-4 1e-3
ship_probe rbinpre deep.stl 0.0001 out.cache ; ... 0.002
ship_probe rb32 deep.stl out.cache 0.0001 ; ship_probe rbseq deep.stl 0.0001746 out.cache
ship_probe rbcollapse deep.stl out.stl ; ship_probe rbfix deep.stl out.stl
ship_probe cachelab rebuild_deep.cache out.stl       # naive collapse + deep
ship_probe cacherebuild lab2.cache lab2_rebuild.cache out.stl
ship_probe f32fixloop lab2.cache prefix 4
ship_probe simloopcache lab2_rebuild.cache 0 1e-6 1e-5 1e-4 1e-3
fettle repair lab2_rebuild.stl --deep -> lab2rb_deep.stl (8 pairs/2NM)
ship_probe rbcache lab2rb_deep.stl cycle2.cache ; cachecheck -> cycle2.stl (4 pairs)
fettle repair cycle2.stl --deep -> cycle2_deep.stl (4 pairs/2NM)
# controls
$PB ~/.hermes/cache/scratch/fettle-bool/dragon_repaired.stl ->1,401 pairs
$PB ~/.hermes/cache/scratch/fettle-bool/owlbear_repaired.stl ->1,055 pairs
```
Key hashes: rebuilt cache`d0673b5f…` identical2 runs; splitall STL`455fb5e5…fec8` identical2
runs; deep baseline `out/deep.stl`; owner`36a599da…13df`; fix7 output`b4a92c1e…5baf`.
`out/deep_splitall.stl`: strict true, pairs1,029, vol4,378.051471398, shells4 (main1,599,948+
tiny38/14/10), thin223, kernel validate Ok.
Badge/measure: deep baseline 29.2s normal /101.5s deep wall, peak RSS548/633 MB; rbcache probe
18s peak RSS1,671,328 kB; tol sweep per eps ~7–8s wall; splitall probe17.3s incl. two pair
scans; deep_r1/r2/r3 runs: round1 960 pairs/bnd8/NM12, round2 975/pairs/bnd0/NM12, round3
no-op no_progress.
No owner STL or scratch output committed; only `docs/phase3-fix16/RESEARCH.md` will be
committed.
