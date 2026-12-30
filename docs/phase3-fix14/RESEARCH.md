# R14-T1 — Research memo: ship model unrepaired state (12 bowties, 29 pairs, deep stop)

Researcher: @researcher. **Code pin `9cfd001`** (fix13 code `919e0e3`; working-tree HEAD at dispatch
was `94fddd6` = `9cfd001` + fix14 docs/briefs only). All code citations are against a clean
`git archive 9cfd001` under scratch; owner STL never committed. Scratch:
`/home/sheppe/.hermes/cache/scratch/fettle-fix14/researcher/` (probe crate `probe/`, outputs
`raw_anatomy.txt`, `raw_pairs2.txt`, `nmdetail.txt`, `strategies.txt`, `pervertex.txt`,
`greedy_current.txt`, `greedy_all.txt`, `vsplit_ship_current.txt`, `repair_cases.txt`,
`tol_sweep.txt`, `avgsnap.txt`, `dropsmall.txt`, `nearfaces.txt`, `fixtures/`, `synth_*.txt`,
`q4_*.json`). Fixture hashes verified:
`owner/DnD_-_Ship_2.stl` = `repro/ship.stl` = sha256
`8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`;
`repro/ship_normal.stl` and `ship_deep.stl` are byte-identical
`ca78ba98b6e17a78153c7dccbd5dbb236101dbbf2e60fb5396e78601d5b63c4f` (deep changed nothing).
`references/repair-pipeline.md` does not exist at `9cfd001` (`git ls-tree` confirms); I used
PLAN/D-F14-1…6, `repair/src/{deep,topology,lib}.rs`, `geom/src/{diagnose,split_offset,intersect}.rs`.

---

## 0. Bottom line + exact R2 recommendation

1. **The 29 raw pairs are a local seam/overlap defect at the 12 bowtie vertices, not independent
   noise.** All 29 pairs are inside shell 0; pair triangles never share a vertex index; 27/29 lie
   within 0.6 mm of a bowtie vertex (2 more within 0.87/1.21 mm). **23/29 pairs have both
   triangles incident to two *different* bowtie vertices in the same near-coincident cluster; 4/29
   have one such triangle; only 2/29 neither.** The 12 NM vertices occur in clusters of
   near-coincident vertices: C1 NM0/1/2 within 2.8–8.5 µm; C3 NM5/NM8 6.3 µm and NM4/6/7
   37–80 µm; C4 NM10/NM11 2.0 µm; plus isolated NM3. 18/29 pairs have vertex clearance
   0.002–0.008 mm (14 have ≥2 near-coincident vertex pairs, 8 have all three vertex pairs within
   10 µm); 11/29 are far-clearance (0.22–4.42 mm) crossings of **huge sliver triangles**
   (max edge 5–16.5 mm; face 3998 appears in 7 pairs) with local triangles at the same seams.
   All 27/29 are proper bidirectional triangle crossings; 2 graze one plane. No pair is an
   independent bowtie-fan self-cross; the bowties are the meeting/pinch points of the same
   overlapping-panel/layer condition. **Q1 answer: same defect (bowtie is a symptom), not
   independent.**
2. **Q2 — no general safe repair pass removes the 29 pairs without breaking watertightness,
   deleting geometry, or leaving pairs.** Tolerance weld needs ≥2e-3 mm before any merge
   (minimum vertex separation is 1.984 µm); global eps sweep merged 0→1,393 vertices and left
   pre-repair pairs 29→23→21→11→9→7, but at eps 2e-3 repair leaves 55 pairs + 10 boundary edges;
   eps 5e-3 leaves 56 pairs; eps 1e-2 leaves 33 pairs + 4 boundary + 1,302 degenerates removed;
   eps 2e-2 leaves 25 pairs (strict, volume +0.362 mm³); eps 5e-2 leaves 28 pairs + boundary + 3
   NM. **Local vertex snap** around the 12 vertices + pair vertices is best: eps 5e-2 merges 24
   vertices, pre-pairs 29→6, but repair still leaves **14 pairs** (strict, volume +0.005 mm³,
   68 triangles removed); average-position snap leaves 15 pairs; near-duplicate-face deletion
   (17 pairs at 5e-3, 27 at 1e-2) leaves 46–49 pairs + boundaries; dropping small NM fans
   (threshold ≤1.0 mm², 24–52 faces) leaves 26–42 pairs; existing deep `collapse_sliver_triangles`
   does 0 work; CLI `--simplify` is skipped while blocking issues remain (output identical).
   **Nothing reaches 0/0/0 with preserved volume.** The honest residual for the owner file is
   the pre-existing seam overlaps, reported as blocking `self_intersections`; R2 should not ship
   tolerance merging/snapping as a default repair for this class.
3. **Q3/D-F14-4 — the existing bowtie-split ladder alone can safely split 6 of the 12 vertices on
   the owner file and never worsen the pair count.** Existing centroid direction + factor 0.25 of
   `diag*1e-4` = **0.008705 mm** (all 12 at 0.25; `SplitOffsetIndex` skipped zero because it is
   not f32-durable) produces **pairs 29 → 57** (in-memory 58; 35 new, 6 lost; exported 57 with 34
   new, 5 lost; coordinator's 57 matches export). Candidate validation against `base_pairs`
   (local BVH query, 42 checks for all 12 vertices) accepts **NM2,3,4,7,9,11** at inward f0.25 and
   rejects **NM0,1,5,6,8,10**: **pairs 29→25, 4 old pairs gone, 0 new, NM 12→6 residual,
   STL export pairs 25, durability verified; volume 690,938.509338 (+0.006 inside split),
   wall 1.5 s including prototype overhead.** All-directions enumeration (normal±, ±x/y/z)
   rescues only NM6 (via +x f0.25) → 7 split / 5 residual, pairs still 25; no candidate among
   9 directions × 6 factors for NM0,1,5,8,10. Recommended R1: **existing ladder only, validate
   each vertex's candidate placements (centroid direction, factors 0.25→8) against the pair
   checker, accept first step that adds no pair absent from the pre-split pair set; otherwise
   leave that vertex unsplit.** Expected owner normal repair after R1: `split_bowtie_vertices ×6`,
   pairs 25 (was 29), NM 6 remaining (partial), status `partially_repaired` (see status-arithmetic
   risk in §5/§7), `self_intersections` found 29 → 25 remain; synthetic fixtures: 2-fan clean
   splits at 0.25; 2-fan with thin wall at offset path rejects 0.25 (6 pairs) and accepts 0.5
   (0 pairs, durable); 3-fan clean 0.25 both fans; 3-fan wall rejects 0.25 (12 pairs) accepts 0.5
   (0 pairs, durable).
4. **Q4/D-F14-3 — deep must not stop as clean when checked pairs remain.** Current loop breaks on
   `strict_watertight` alone (`deep.rs:566`) and signature omits pair fields (`:554–564`). Spec:
   done predicate `strict_watertight(&diag) && (!diag.self_intersections_checked ||
   diag.self_intersections == 0)`; signature adds `(self_intersections_checked,
   self_intersections)`; break order clean → time → no-progress; add
   `deep.stopped ∈ {clean, no_progress, round_budget, time_budget}`; `deep.rounds` includes final
   no-progress round. With R1 placement + D-F14-3 on ship (default 5 rounds): round 1 splits 6,
   residual pairs 25 + NM 6; round 2 unchanged/collapsed0 → **rounds=2, stopped="no_progress",
   deep.watertight=false (strict topology false because 6 NM remain), status partially_repaired,
   one honest warning sentence listing 25 intersecting pairs + 6 non-manifold vertices (if all 12
   could be split: rounds=2/stopped no_progress, deep.watertight=true, 25 pairs remain).**
   `--max-rounds 1` → rounds=1, stopped="round_budget"; `--max-time 0.001/0.3` unchanged current
   time-budget path (rounds=0, existing "before first round" warning). Full details §4.

---

## 1. Owner-file anatomy re-measured (pin `9cfd001`)

### 1.1 Raw / normal / deep

Measured with our probe (`ship_probe anatomy`, same weld/diagnose as repair) and release CLI
copied from `9cfd001` (`fettle-9cfd001`, sha256 `dfe213fb…`):

| | raw `ship.stl` | normal (`repro_normal`) | deep (`repro_deep`) |
|---|---|---|---|
| exit / status | — | **1 / partially_repaired** | **1 / partially_repaired** |
| wall / deep elapsed | — | probe 0.632 s; CLI 0.85 s | probe 0.987 s / deep 0.770 s; CLI 1.25 s / elapsed 0.799 s |
| triangles / verts (after weld) | 24,918 / 11,799 | 24,918 / 11,811 | 24,918 / 11,811 |
| shells (face comps) | 3: 20,050 / 2,432 / 2,436 tris; 689,576.171 / 681.167 / 681.165 mm³ | 3 | 3 |
| boundary / NM edges / inc / deg / dup | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 |
| NM vertices | **12** (2-fan each) | **0** | 0 |
| self-intersecting pairs (`find_intersecting_pairs`, cap 200k) | **29** (0.173 s; 37 distinct faces; bbox (99.67,-39.19,21.47)–(129.80,76.45,37.00)) | **57** (0.174 s; 46 faces; bbox (99.67,-39.41,21.47)–(130.04,76.45,37.00)); probe in-memory 58 before f32 export | **57** (same file hash as normal) |
| diagnostic watertight / strict | true / **false** | true / true | true / true |
| volume mm³ | 690,938.503316 | 690,938.509336 (+0.0060) | same |
| kernel | — | NoError (690,938.509257) | NoError |
| actions | — | `split_bowtie_vertices ×12` only | same (round 1 only) |

Normal report copy (captured `repro_normal.out`): `Found 29 self-intersections (blocking) — faces
pass through each other.` / `Could not fix: 29 found, 57 remain after repair (blocking) —
intersecting triangle pairs changed during repair.` / `Found 12 non-manifold vertices (blocking)`
/ `Fixed: separated 12 bowtie vertices into independent surface fans (small inward offset so the
split survives STL export).` / `Result: Partially repaired — 2 found, 1 fixed, 1 remaining
(self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls —
thinnest 0.01 mm < 0.8 mm.` JSON deep: `{"rounds":1,"watertight":true,"elapsed_s":0.799}`.

### 1.2 The 12 non-manifold vertices and fan structure

All 12 live on shell 0; each has exactly 2 edge-connected fans:

| NM | vertex id | position (mm) | fan sizes (tris) | fan areas (mm²) | cluster |
|---|---|---|---|---|---:|
| 0 | 1773 | (122.8860,72.1914,31.7880) | 5, 3 | 2.4217, 0.0084 | C1 |
| 1 | 1790 | (122.8860,72.1914,31.7800) | 7, 3 | 2.1179, 0.0020 | C1 |
| 2 | 1792 | (122.8880,72.1894,31.7800) | 3, 8 | 0.0140, 1.3898 | C1 |
| 3 | 1894 | (108.5740,75.6194,30.8500) | 5, 4 | 0.3947, 1.2825 | C2 |
| 4 | 2877 | (113.9600,72.0374,21.4700) | 5, 3 | 2.4496, 0.0103 | C3 |
| 5 | 2883 | (115.7580,71.5854,21.4700) | 8, 7 | 2.4932, 0.2154 | C3 |
| 6 | 2886 | (113.9960,72.0274,21.4700) | 12, 6 | 0.0281, 0.0194 | C3 |
| 7 | 2889 | (114.0380,72.0174,21.4700) | 3, 5 | 0.0012, 1.9858 | C3 |
| 8 | 2891 | (115.7640,71.5834,21.4700) | 5, 3 | 3.2357, 1.6432 | C3 |
| 9 | 6962 | (122.0160,-39.2566,30.8500) | 6, 3 | 3.4750, 0.3707 | C4 |
| 10 | 6991 | (122.7680,-38.5886,31.8780) | 8, 3 | 2.4561, 0.8146 | C4 |
| 11 | 7000 | (122.7680,-38.5906,31.8780) | 6, 3 | 1.3983, 0.0024 | C4 |

Noise-free spatial separation: NM0–1 0.0080 mm, NM0–2 0.0085, NM1–2 0.0028; NM5–8 0.0063,
NM4–6 0.0374, NM4–7 0.0805, NM6–7 0.0432 (NM4/5 distance 1.854); NM10–11 0.0020, NM9–10/11
1.438. These are **near-coincident vertex clusters**, and mesh coordinates show many other
near-coincident vertices globally (1,632 vertex pairs <0.05 mm, 65 <5 µm, 619 <10 µm, none <1 µm;
`nmdetail.txt`). Many fan triangles are huge slivers (max edges 4–16 mm, min edges 0.003–0.05 mm)
meeting tiny 3–12-triangle slivers.

### 1.3 Classification of all 29 raw pairs (all shell 0)

Methods: `find_intersecting_pairs` + `raw_pairs2.txt` (face ids, NM vertex membership, distances,
plane signed distances, normals) + STL geometry script (edges/near-vertex matches). `vdist` =
minimum vertex-vertex distance between pair triangles; `cdist` = centroid distance. Nature:
**near-vertex** = vdist <0.01 mm (18/29; 2–8.5 µm); **sliver** = clearance ≥0.22 mm and at least
one triangle has max edge >5 mm (11/29; 23/29 pairs overall include a >5 mm-edge sliver; 9 have
both slivers, 14 one, 6 neither). **27/29** are proper crossings (both triangles straddle each
other's plane); **2/29** graze (one triangle barely off the other's plane: p1, p19). Pair triangles
never share a vertex index.

|#|cluster|NM vertices in tri A / tri B (relative to nearest NM)|faces A–B|vdist mm|cdist mm|n·n|nature|
|-|-|-|-|-|-|-|-|
|0|C1 far (0.87)|— near / — near|2379–2391|4.4193|2.89|+1.000|sliver proper-cross (near-parallel sheets 6–9 µm apart)|
|1|C3|NM5:[5,7] fan1 / NM5:[8] near fan1|4025–4042|0.0063|3.09|+0.003|near-vertex grazing|
|2|C3|NM5:[5] fan1 / NM5:[8] near fan1|4024–4042|0.0028|2.50|+0.138|near-vertex proper-cross|
|3|C1|NM1:[2] near fan0 / NM1:[1] fan0|2397–2422|0.0028|2.56|+0.556|near-vertex proper-cross|
|4|C1|NM1:[2] fan0-nbr / NM1:[1] fan0|2396–2422|0.0028|2.31|−0.588|near-vertex proper-cross|
|5|C1|NM1:[1] fan0 / NM1:[2] fan0-nbr|2422–2428|0.0028|1.50|+0.588|near-vertex proper-cross|
|6|C1|NM1:[2] fan0-nbr / NM1:[1] fan0|2396–2424|0.0028|3.52|+0.102|near-vertex proper-cross|
|7|C1|NM1:[1] fan0 / NM1:[2] fan0-nbr|2424–2428|0.0028|2.05|−0.102|near-vertex proper-cross|
|8|C1|NM0:[0] fan0 / — near|2355–2392|0.6206|4.46|+0.054|sliver proper-cross|
|9|C1|NM0:[0,2] fan0 / NM1:[1] fan1-nbr|2420–2424|0.0028|1.73|−0.720|near-vertex proper-cross|
|10|C1|NM1:[1] fan1-nbr / NM0:[0,2] fan0|2424–2432|0.0028|0.86|−0.323|near-vertex proper-cross|
|11|C1|— near / NM1:[1] fan0|2392–2429|4.4193|1.55|+0.581|sliver proper-cross|
|12|C1|NM2:[2] fan0 / — near|2396–2404|0.9401|1.71|+0.010|sliver proper-cross|
|13|C1|NM0:[0] fan1 / NM1:[1] near fan1|2393–2429|0.0080|0.26|+0.106|near-vertex proper-cross|
|14|C3|NM4:[4] fan0 / NM5:[5] near fan0|3993–3998|0.2223|3.59|+0.015|sliver proper-cross|
|15|C2 far (1.21)|— near / — near|2581–2584|0.0020|1.75|−0.763|near-vertex proper-cross (1 near pair)|
|16|C2|NM3:[3] fan1 / — fan1-nbr|2633–2636|0.0020|2.08|+0.035|near-vertex proper-cross|
|17|C3|NM5:[5] fan0 / NM7:[7] fan1-nbr|3998–4026|1.5382|9.19|+0.032|sliver proper-cross (3998)|
|18|C3|NM5:[5] fan0 / NM6:[6,7] near fan1|3998–4027|1.5382|3.81|+0.032|sliver proper-cross|
|19|C3|NM8:[8] fan0-nbr / NM5:[5,7] fan1|4010–4025|0.0063|0.67|+0.024|near-vertex grazing|
|20|C3|NM5:[5] fan0 / NM6:[6] near fan1|3998–4036|1.5806|3.78|+0.010|sliver proper-cross|
|21|C3|NM4:[5] near fan0 / NM4:[4] fan0|3998–10768|1.5856|3.77|+0.013|sliver proper-cross|
|22|C3|NM5:[5] fan0 / NM6:[6] near fan1|3998–10769|1.5806|3.80|−0.047|sliver proper-cross|
|23|C3|NM4:[4] fan0 / NM5:[5] near fan0|3992–3998|0.2223|1.14|+0.012|sliver proper-cross|
|24|C4|NM10:[10] fan0 / NM11:[11] fan0-nbr|12207–12232|0.0020|1.95|−0.304|near-vertex proper-cross|
|25|C4|NM10:[10] fan0 / NM11:[11] near fan0|12220–12233|0.0020|1.55|−0.036|near-vertex proper-cross|
|26|C4|NM10:[10] fan0 / NM11:[11] fan0-nbr|12220–12234|0.0020|1.51|−0.333|near-vertex proper-cross|
|27|C4|NM10:[10] fan0 / NM11:[11] fan0-nbr|12220–12232|0.0020|1.48|+0.329|near-vertex proper-cross|
|28|C4|NM10:[10] fan0-nbr / NM11:[11] fan1|12221–12228|0.0020|1.72|+0.050|near-vertex proper-cross|

Counts: shell0/shell0 29/29; both triangles contain NM vertex 23, one 4, neither 2; within
0.6 mm of a NM vertex 27, far 2 (p0 0.868 mm, p15 1.208 mm); near-vertex clearance (<0.01 mm)
18 (2.0–8.0 µm); ≥2 vertex matches <10 µm 14; all 3 matches <10 µm 8; far 11; proper crossings
27, grazing 2; triangles with an edge >5 mm 23; pair `3998` appears in 7 pairs (p14,17,18,20,21,
22,23), `2424` 4, `2422/2396/12220` 3; areas 6.3e-7–4.58 mm² (median 0.0096), centroid distance
0.26–9.19 mm (median 2.05), |dot| median 0.102 (only 1 pair >0.9: p0). 27/29 pairs have at least
one triangle containing an NM vertex; the other 2 (p0, p15) are neither (near-fan/far).

**Mechanism interpretation (high confidence for cluster membership; medium for “duplicate
sheet” classification):** each cluster is a tiny multi-layer pinch where two or more surface
panels overlap with vertices separated by 2–80 µm; the 2–12-triangle fans are local pieces of
those panels; the 12 bowties are vertices where the layers meet/touch. Pairs are crossings
between triangles of **different near-coincident vertices/layers** (never same-vertex sibling
fans, which the detector skips), either as local near-coincident-vertex crossings (18) or as
huge sliver triangulation diagonals from one panel cutting the other panel near the seam (11;
e.g. 3998 spans 16.5 mm with a 0.397 mm short edge and crosses 7 local faces). They are not a
single near-duplicate face pair (exact duplicate faces 0; near-duplicate face pairs: 2 at 2 µm,
17 at 5 µm, 27 at 10 µm, 33 at 20 µm; 15–17 opposite orientation at 5–10 µm). The bowtie is a
symptom of the same local overlapping-layer condition, not an independent defect.

### 1.4 Cluster map

- **C1** (NM0,1,2; ~x122.886,y72.19,z31.78): 3 NM vertices within 8.5 µm (1–2 within 2.8 µm).
  11 near pairs (p3–13) + p0 far (0.868 mm, parallel 4–5 mm² sheets 0.6–0.9 µm apart). Note faces
  carry two NM vertices (e.g. face2420 has NM0 & NM2); layers share/link through near vertices.
- **C2** (NM3; x108.574,y75.619,z30.85): single NM vertex; p16 near; p15 1.21 mm away
  (max edge 9.7 mm sliver vs small tri).
- **C3** (NM4,5,6,7,8; z=21.470 exactly, x113.96–115.76, y71.58–72.04): 5 NM vertices in two
  sub-clusters — NM5/NM8 6.3 µm apart, NM4/NM6/NM7 37–80 µm apart. 10 pairs: p1,2 near NM5/8;
  p14,17–23 dominated by huge slivers 3998 (16.5 mm) / 3992 (14.7 mm) / 3993 (14.7 mm) crossing
  the local layer; p19 near NM5/7/8.
- **C4** (NM9,10,11; x122.0–122.8,y−38.6…−39.3,z30.85–31.88): NM10/11 only 2.0 µm apart;
  NM9 1.44 mm away. 5 pairs p24–28 all between fans of NM10/11 and one neighbor; min edge
  2.8–4.9 µm.

---

## 2. General repair mechanism experiments (Q2)

All candidates applied to raw `ship.stl` (welded 24,918 tris) then patched/repair-run with the
scratch probe using the pinned `fettle-repair` crate (`repair_with_options`, default options;
kernel validation on). Pair counts below are in-memory unless marked **export** (STL f32 write +
read + `weld_exact` + `diagnose_welded`; export reduces baseline normal 58→57). Baseline raw:
29 pairs / 12 NM / strict false / vol 690,938.503316.

### 2.1 Tolerance weld sweep (`weld_tolerance` global; probe `tol`)

`weld_tolerance` merges greedily to first representative within eps (spatial grid); repair's own
tolerance pass currently runs only when `pre.boundary_edges > 0` (`repair/lib.rs:716–737`), so it
never fires on this closed raw mesh; forcing tolerance is a design change, tested here.

| eps (mm) | merged | pre pairs | pre other | repair normal outcome (pairs / boundary / strict / vol Δ) |
|---:|---:|---:|---|---|
| ≤1e-3 | 0 | 29 | 12 NM | unchanged: 58 in-mem / 57 export; 29 found |
| 2e-3 | 9 | 23 | 6 NM edges, 9 NM v, 16 deg, 4 dup | 55 pairs, boundary 10, strict false, vol −0.480 |
| 3e-3 | 28 | 21 | boundary2, 12 NM e, 6 NM v, 57 deg, 8 dup | 55 pairs, boundary 6, strict false, vol −0.537 |
| 5e-3 | 53 | 11 | 4 NM e, 3 NM v, 116 deg, 1 dup | 56 pairs, boundary0, strict true, vol +0.002 |
| 1e-2 | 648 | 9 | 7 NM e, 4 NM v, 1302 deg, 4 dup | 33 pairs, boundary4, strict false, vol +0.974 (tris 23,608) |
| 2e-2 | 710 | 7 | 5 NM e, 2 NM v, 1432 deg, 2 dup | 25 pairs, boundary0, strict true, vol +0.362 (tris 23,482) |
| 5e-2 | 1,393 | 16 | boundary3, 21 NM e, 3 NM v, 2797 deg, 15 dup | 28 pairs, boundary3, 3 NM, deg1 remain, strict false, vol −4.154 |

No threshold yields 0 pairs; safe volumetric ones (2e-3/3e-3/5e-3/2e-2) leave 25–56 pairs; the
volume-preserving-looking 2e-2 already removes 1,436 triangles and shifts volume +0.36 mm³; higher
eps destroys geometry/watertightness. Repair's own split still adds pairs (e.g. eps2e-2 pre7→post25
because split placement moves fans; pair-validated split could reduce some of that, but pre
residual is never 0).

### 2.2 Local snap / near-duplicate faces / drop layer / simplify

- **Local weld (representative) near NM vertices + pair triangle vertices, radius 2 mm**
  (`avg`/`loc`, probe `repaircases`/`avgsnap`): eps 2e-3 merged 4 (pre 23 pairs, post 55, boundary
  10); 5e-3 merged 13 (pre 11, post 56, strict, vol +0.005); 1e-2 merged 16 (pre 9, post 33,
  boundary 4); 2e-2 merged 18 (pre 7, post 25, strict, vol +0.004); **5e-2 merged 24 → pre 6
  pairs, all NM vertices gone, but repair still leaves 14 pairs (strict, vol +0.005, tris 24,850 —
  62 degenerate + 2 duplicate + 6 non-manifold-edge triangles removed, 1 fill adds 2 tris; 2 NM
  vertices reappear after cleanup and are split).** Average-position snap: eps 5e-2 merged 24 → pre 7, post 15,
  boundary0 strict, vol −0.003; eps 1e-2 pre9 post34 boundary4. No candidate reaches 0.
- **Near-duplicate face removal** (match all 3 vertices within eps via grid; drop both faces):
  eps 5e-3 finds 17 face pairs (15 opposite orientation), deletes 34 faces → pre 12 pairs,
  boundary 36, post 49 pairs boundary 17 (vol −0.347); eps 1e-2 finds 27 pairs (16 opposite),
  deletes 51 → pre 12 pairs, boundary 69, post 46 pairs boundary 12. Not viable.
- **Drop tiny fans** (delete NM fan faces with total area < threshold, then repair):
  threshold 0.02 mm² deletes 24 faces → pre 15 pairs, post 42 (strict, boundary0, 24 boundary fixed
  by fill, vol +0.0026); 0.05/0.2 delete 34 → pre15/post42; 0.5 deletes 49 → pre12/post26 (vol
  +0.0002); 1.0 deletes 52 → pre11/post26 (vol +0.0001, 2 NM split). Still 26 pairs; deleting
  surface caps and refilling re-introduces geometry (and is not safe/general).
- **Existing pipeline passes:** deep `collapse_sliver_triangles` did 0 actions on owner file
  (baseline deep actions only `split_bowtie_vertices`); `fettle repair --simplify 0.999/0.99`
  skips simplify while blocking issues remain (output byte-identical, 57 pairs). `merge_overlapping
  shells` cannot help: all 29 pairs are intra-shell (cross-shell 0).
- **Exact-dup faces / shell merge:** duplicate_faces = 0; shells 3 separate; no cross-shell pairs.

### 2.3 Results table + honest residual

| candidate (best setting) | pre pairs | post repair pairs | strict | volume Δ | faces removed | verdict |
|---|---:|---:|---|---:|---:|---|
| baseline | 29 | 57 export (58 mem) | true | +0.006 | 0 | not clean, split adds 28 net |
| global tolerance 2e-2 mm | 7 | 25 | true | +0.362 | 1,436 deg removed | still 25 pairs, deletes geometry |
| global tolerance 1e-2 mm | 9 | 33 | false (b4) | +0.974 | 1,302 deg | boundary + pairs |
| local rep snap 5e-2 mm | 6 | **14** | true | +0.005 | 68 tris | best pairs, still 14, geometry edited |
| local avg snap 5e-2 mm | 7 | 15 | true | −0.003 | 62 deg/2 NM | still 15 |
| near-dup face drop 5e-3 mm | 12 | 49 | false (b17) | −0.347 | 34 faces | boundary + pairs |
| drop tiny fans ≤1.0 mm² | 11 | 26 | true | +0.0001 | 52 faces | still 26, deletes caps |
| simplify 0.999/0.99 | — | 57 | true | 0 | 0 | skipped on blocking issues |

**Conclusion:** no general safe mechanism takes the file to 0 pairs / 0 NM / 0 defects with
watertightness and volume preserved. The smallest improvement that stays watertight without
destroying surface is local snap eps5e-2 (6 pre pairs, then 14 post), but it deletes/modifies 50+
triangles and still leaves blocking pairs; not recommended as default. **Honest residual:** 29
pre-existing seam-overlap pairs (25 after validated bowtie split; see §3) are a modelling defect
(overlapping panels/near-coincident seam layers); report them as blocking `self_intersections`
with both pre/post counts, keep `partially_repaired`, and treat as R2+ local-remesh candidate only
if product wants a destructive geometric pass (would need a proper local boolean/re-triangulation
of the seam, not tolerance welding). Deep must stop honestly (§4).

---

## 3. Bowtie split placement design (Q3)

Probe `strategies`/`pervertex`/`vsplit` apply splits directly to raw mesh/current mesh; NM
vertices remain in face ids; all strategies move first fan unchanged unless `half_both_*`;
`base_eps = diag*1e-4 = 348.2097*1e-4 = 0.034821 mm`; ladder factors [0,0.25,0.5,1,2,4,8].
Pair counts compared by face-id pair set against raw 29 pairs; **new** = pairs not present before;
**export** = STL f32 write + read + weld + diagnose.

### 3.1 Strategy matrix on ship (all 12 NM vertices, simultaneous same strategy/factor)

| strategy | f=0 (in-mem / export) | f=0.25 | f=0.5 | f=1 | f=2 | f=4 | f=8 |
|---|---:|---:|---:|---:|---:|---:|---:|
| raw baseline | 29 | | | | | | |
| inward (current direction) in-mem | 38 / **29 export, NM12** | 58 | 58 | 58 | 50 | 48 | 47 |
| inward export | (reweld merges) | 57 | 58 | 58 | 50 | 48 | 47 |
| normal_out | 38 / 29 NM12 | 71 | 71 | 74 | 74 | 73 | 74 |
| normal_in | 38 / 29 NM12 | 134 | 135 | 130 | 128 | 128 | 137 |
| half_both_inward | 38 / 29 NM12 | 75→76 | 74→73 | 78→78 | 75→75 | 76→76 | 67→67 |
| half_both_normal_out | 38 / 29 NM12 | 111 | 116 | 120 | 139 | 142 | 145 |
| half_both_normal_in | 38 / 29 NM12 | 157 | 162 | 173 | 181 | 183 | 187 |

(`→` export value; all export rows NM0 unless f=0 where re-weld restores NM12/pairs29.) Current
ladder chooses f0.25 for all 12 (offset 0.008705 mm; SplitOffsetIndex skips 0 because f32 key equals
base and checks collisions): **in-mem 58 (35 new,6 lost), export 57 (34 new,5 lost) = coordinator
57**. Moving all fans with alternate directions/half-both is always worse; the only viable
approach is per-vertex candidate validation.

### 3.2 STL f32 durability

- **Zero offset:** in-memory split leaves NM 0? `strategies` reports export `nm_v=12, pairs=29` —
  binary STL writes identical f32 coords, `weld_exact` merges the copied fan vertex back; zero
  offset is not durable (as documented D-F13-7). In-memory zero also exposes 9 hidden sibling-fan
  pairs (38 pairs) so even in-memory is not pair-neutral.
- **f0.25 offset 0.008705 mm (ship diag 348.2):** survives f32; export NM0, header verts
  11,811 (12 added, none merged). Synthetic fixtures use diag 41.6/42.2 → base eps 0.00416/0.00422,
  f0.25 offsets 0.001039/0.001054 mm; these survive f32 (export NM0, +1 vertex per extra fan).
- Export/rewrite can change pair identity by ±1 (ship in-mem 58→export 57) due rounding; expected
  numbers use export/pair_probe.

### 3.3 Per-vertex working placements and validated greedy (ship)

Per-vertex exhaustive scan (9 directions: inward, ±fan-normal, ±x/y/z; factors 0.25..8; split
only that vertex; accept if 0 new face-pairs vs raw 29). Table columns: NM, v, fan sizes, working
candidates count /54, best working (pairs after), greedy result:

| NM | v | fans | working cands | best working | greedy current-ladder |
|---|---|---|---:|---|---|
| 0 | 1773 | 5,3 | 0 | — | NO_CANDIDATE |
| 1 | 1790 | 7,3 | 0 | — | NO_CANDIDATE |
| 2 | 1792 | 3,8 | 23 | normal_out f0.25 (29) | **ACCEPT inward f0.25**, off 0.008705 |
| 3 | 1894 | 5,4 | 37 | inward f0.25 (28) | **ACCEPT inward f0.25** |
| 4 | 2877 | 5,3 | 41 | normal_out f0.25 (29) | **ACCEPT inward f0.25** |
| 5 | 2883 | 8,7 | 0 | — | NO_CANDIDATE |
| 6 | 2886 | 12,6 | 21 | x+ f0.25 (29) | NO_CANDIDATE (current); all-dirs accepts x+ f0.25 |
| 7 | 2889 | 3,5 | 22 | normal_in f0.25 (29) | **ACCEPT inward f0.25** |
| 8 | 2891 | 5,3 | 0 | — | NO_CANDIDATE |
| 9 | 6962 | 6,3 | 18 | y+ f0.25 (29) | **ACCEPT inward f0.25** |
| 10 | 6991 | 8,3 | 0 | — | NO_CANDIDATE |
| 11 | 7000 | 6,3 | 13 | inward f0.25 (26) | **ACCEPT inward f0.25** |

Greedy (process vertices in id order; try current ladder per fan, validate candidate adds no new
pair vs current face-pair set; leave unsplit if none):
- **Existing ladder only** (`VALIDATE_DIRS=current`, local BVH prototype `vsplit`): accepted 6
  (NM2,3,4,7,9,11) at inward f0.25; failed 6 (0,1,5,6,8,10); **in-memory/export pairs 25 (raw29;
  0 new, 4 lost); export NM6; tris 24,918, verts 11,805; volume 690,938.509338; 42 candidate
  checks; bvh build 0.010 s, queries 0.004 s, total wall 1.51 s (prototype includes per-vertex
  re-analysis and export checks; validation itself is ms).**
- **All 9 directions** (`VALIDATE_DIRS=all`): accepted 7 (+NM6 via x+ f0.25); failed 5
  (0,1,5,8,10); pairs 25, 0 new, 4 lost; export NM5; 295 checks, bvh build 0.009 s, queries
  0.018 s, total wall 1.28 s. Additional directions buy only 1 vertex and are not general
  (axis directions are arbitrary); recommend R1 stays on existing ladder and leaves 6 unsplit
  honestly.
- The 5–6 permanently failing vertices each have two fans whose geometry interpenetrates: moving
  the copy any tested tiny direction creates at least one hidden sibling-fan pair that pre-split
  detection skipped (shared vertex) — same phenomenon as DR9-F2's 32 hidden sibling pairs. Since
  D-F14-4 only permits no-new-pairs placements, leaving them unsplit is the safe honest outcome.

### 3.4 Synthetic pinch fixtures (2-fan / 3-fan, with thin wall at offset path)

Fixtures built in probe (`mkfixtures`, software STL saved under `fixtures/`): tetrahedra sharing
one apex (`o=(0,0,0)`) so exactly one 2-fan or 3-fan NM vertex; 2-fan has 8 tris/7 verts,
`nm_v=1, pairs=0, vol=+576.0`; 3-fan 12 tris/10 verts, `nm_v=1, pairs=0, vol=+838.17`; wall
variant adds a tiny closed closed plate inside the moved-fan offset path near the apex
(diag 41.57 / 42.15; base eps 0.00416 / 0.00422; plate centered at 0.25 step =1.039/1.054 µm,
radius 0.12 µm, thickness 0.03 µm; raw pairs0, +1 shell, same NM1).

| fixture | zero offset | current ladder (centroid) | fan normal + / − | half-both inward / normal+ / normal− |
|---|---|---|---|---|
| 2-fan | in-mem 0; **export NM1** | f0.25: **0 pairs, export NM0** (0.001039) | normal+ f0.25: 6 new pairs (export 6); normal− 0 for all steps f0.25..8, export NM0 (note `normal_out` moved the fan toward the other tetra: sign depends on fan orientation) | f0.25..8 all 0 (inward/normal−), normal+ f0.25..8 6 |
| 2-fan + wall | in-mem 0; export NM1 | f0.25: 6 new pairs (plate crossed); **f0.5,1,2,4,8: 0 pairs export NM0**; greedy picks f0.5 (0.002078 mm) | normal+ f0.25..8 6 pairs; normal− f0.25 6, f0.5..8 0 | half_both_inward f0.25 0, f0.5 6, f1+ 0; half_both_normal− f0.25 0, f0.5 6, f1+ 0; normal+ 6 all |
| 3-fan | in-mem 0; export NM1 | current_ladder f0.25 both extra fans: **0 pairs export NM0** | normal+ f0.25..8 15 pairs; normal− all 0 | half_inward 0 all; normal+ f0.25..8 17; normal− all 0 |
| 3-fan + wall | in-mem 0; export NM1 | current_ladder f0.25: 12 new pairs; **f0.5,1,2,4,8: 0 pairs export NM0**; greedy picks f0.5 (0.002108 mm) | normal+ 15–19 pairs; normal− all 0 | half_inward f0.25 0, f0.5 12, f1+ 0; normal+ 15–26; normal− 0 |

Validated greedy (`vsplit` current) on fixtures: 2-fan accept inward f0.25 (1 check, pairs0/NM0
durable); 2-fan_wall reject f0.25 (6 new), accept inward f0.5 (2 checks, pairs0/NM0); 3-fan accept
inward f0.25 both fans (1 check, NM0); 3-fan_wall reject f0.25 (12 new), accept inward f0.5
(2 checks, NM0, durable). This validates D-F14-4's ladder-first rule on both 2-fan and 3-fan
pinches and shows a wall at the offset path is handled by stepping the ladder, not by new
directions. Fan-normal sign is not reliably safe (sum of face normals points toward the opposite
fan in tetra geometry and caused 6–26 pairs); do not add normal-based directions without per-fan
validation.

### 3.5 Validation cost & implementation shape (costed)

`TriangleIndex` already exists (`geom/intersect.rs:293–354`, used by fill validation). Measured
build/query (`probe indexcost`): ship 0.0070 s build, 100 queries 0.93 ms (9.3 µs/query); dragon
raw 0.427 s build, 9.9 µs/query; owlbear raw 2.166 s build, 8.7 µs/query. A candidate fan has
3–12 triangles → **~30–120 µs per candidate** on top of build. Our `vsplit` prototype for ship
used a local BVH + per-face queries and took 42 candidate checks in <15 ms excluding the one-time
build; total process wall 1.51 s included recomputing all NM analyses per vertex and export
checks (engineer will analyze fans once). Recommended R1 validation algorithm:
1. Build/obtain pre-repair pair set? Avoid full pair scan per candidate; instead compare new
   intersections involving changed faces against **pre-split pair set** for those faces. The
   cleanest exact rule matching D-F14-4: compute `base_pairs = find_intersecting_pairs(mesh)` once
   per repair when `pre.non_manifold_vertices > 0` (ship 0.17 s, dragon 2.9 s, owl 6.3 s — note
   repair's Branch A pre-diagnostic already runs `count_self_intersections` and discards pairs;
   could extend diagnose to retain or do a local-only check; on owner ship cost trivial; for
   dragon/owlbear 3/6 s is material; engineer brief accepts local subset). Alternatively compute
   per-candidate new pairs against a **local active mesh** (faces within fan bbox + max offset +
   one-ring), which is D-F14-4's suggested bounded optimization; ship fan neighborhoods tiny.
2. For each NM vertex in deterministic id order, build candidate placements for all extra fans at
   ladder step k using current centroid direction (and current mesh geometry because prior split
   faces may change fan centroids — e.g. C1 faces include multiple NM vertices); require f32
   duplicates/keys distinct (SplitOffsetIndex) for every new copy.
3. Simulate candidate: changed faces = all faces of extra fans with slot(v)=new_v; check all
   changed faces against (a) unchanged mesh faces via `TriangleIndex`/local query with
   `shares_vertex` semantics using new vertex ids (so old sibling faces containing old v are
   checked, not skipped), (b) other changed faces (candidate + previously accepted) pairwise;
   any crossing whose face-pair key was not in the pre-split pair set → reject candidate.
   Same-fan faces share new v → skipped by detector semantics; cross-fan faces use distinct new
   ids → checked.
4. Accept first valid ladder step for that vertex; mutate mesh, record changed faces, reserve f32/
   exact positions. If none of factors 0.25..8 qualifies, leave vertex unsplit (no fan assignments
   for that vertex), record skipped; continue to next vertex. Return `(split_vertices,
   skipped_vertices)` (or struct) — do **not** return detected `nonmanifold_vertices` as today
   (`topology.rs:264–444` returns total detected; lib action `:1030–1038` treats it as split
   count).
5. Poll `RepairControl` per vertex/candidate; deterministic; cap candidate loops; abort cleanly.

Costs expected: ship validation <50 ms (plus pair scan 0.17 s if global), dragon +0.43 s build if
full index (+ pair scan 2.9 s if recomputed), owlbear +2.17 s build (+6.3 s if full pair scan);
recommend local active mask/paired-index reuse to keep repair runtime within existing budgets;
worst case ship owner trivial; dragon/owlbear measured build only 0.43/2.17 s.

---

## 4. Deep-loop semantics spec (Q4, D-F14-3)

Current code (`deep.rs`, pin `9cfd001`):
- Loop `for round in 1..=max_rounds` (`:458`); top-of-loop check for round>1: deadline/cancel
  (`:459–465`); `repair_with_deadline` (`:469–484`); `collapse_sliver_triangles` (`:495–503`);
  `diag = diagnose_welded_polled` (`:542–550`); `sig` (`:554–564`, tuple boundary_edges,
  nm_edges, nm_vertices, inconsistent, degenerate, duplicate, triangles, inverted_shells, shells
  — **no self-intersection fields**); `current=Some(mesh)`; `if strict_watertight(&diag) break`
  (`:566–568`) — **current early stop**; `if now>=deadline { stopped_by_time=true; break }`
  (`:569–572`); `if prev_sig==Some(sig) && collapsed==0 break` (`:573–575`); `prev_sig=Some(sig)`.
- `strict_watertight` (`geom/diagnose.rs:88–96`) checks triangles>0, deg0,boundary0,nm_edges0,
  nm_vertices0,inconsistent0,volume>0 — **ignores inverted_shells and self_intersections**.
- Finalisation `:588–598` recomputes `final_diag`; `DeepRepairSummary {rounds, watertight,
  elapsed_s}` (`repair/lib.rs:316–322`); `deep.watertight = strict_post` (`:783`);
  time-budget warnings `:666–670` (`after {rounds} round(s)`) and timeout report warning
  `:808` (`before the first round completed; mesh left unchanged`); status derivation `:718–760`
  counts issue outcomes (`fixed` vs `partial|unfixed`).

Verified current owner behavior (`repro_deep.json` + CLI): default deep rounds=1, elapsed0.799,
watertight=true, 57 pairs, exit1 partial. `--deep --max-rounds 1`: same rounds1, no stopped field,
exit1. `--deep --max-time 0.001`: rounds0, watertight=false, elapsed0.004, warning `Deep repair
stopped at the time budget (0.0 s) before the first round completed; the mesh was left unchanged.`,
status could_not_repair. `--deep --max-time 0.3`: rounds0, elapsed0.481, same before-first-round
warning (despite work ~0.48s; timeout inside round1 repair, `current` none). No `deep.stopped`
exists at pin.

Specification to implement:
1. **Done predicate** per round: `clean = strict_watertight(&diag) && (!diag.self_intersections_checked || diag.self_intersections == 0)`.
   Unchecked (>2M) falls back to strict topology as today.
2. **Signature**: add `(diag.self_intersections_checked, diag.self_intersections)` to the tuple
   (order irrelevant, deterministic). A decrease/increase in pair count counts as progress; equal
   pair count with no topology change is no_progress (only if `collapsed == 0` as today).
3. **Stop order (matches current precedence):**
   - top of round>1: cancel→Err; now≥deadline → stopped_by_time=true, reason=`time_budget`, break.
   - repair timeout → reason=`time_budget` (round not incremented; rounds = completed rounds).
   - collapse timeout → current=mesh, reason=`time_budget`, break (round completed repair so
     rounds includes this round).
   - after diag: if clean → reason=`clean`, break (clean wins over time check as today's order).
   - then if now≥deadline → reason=`time_budget`, break.
   - then if prev_sig==Some(sig)&&collapsed==0 → reason=`no_progress`, break.
   - after loop natural exhaustion (last round not clean/no-progress/time) → reason=`round_budget`.
   - `deep.rounds` increments on every executed round including final no-progress round (current
     `rounds=round` assignment preserves this).
4. **JSON/API**: extend `DeepRepairSummary` with `stopped: DeepStop` enum serialize as
   `"clean" | "no_progress" | "round_budget" | "time_budget"` (additive; update constructors in
   deep.rs/timeout report/tests; keep field order rounds, watertight, stopped, elapsed_s or append
   stopped; document `watertight` = strict topological flag, **not** clean verdict; clean only when
   `stopped=="clean"`). CLI JSON already serializes report.deep; update `--help` line 89 and
   user-guide/CHANGELOG (writer R3). Report issue/verdict remains derived from issues so blocking
   residual stays partial/unfixed.
5. **Honest no-progress sentence**: when `stopped==no_progress` and report has blocking residual
   (final_diag checked pairs>0 or !strict_post or partial/unfixed issues), emit exactly one
   report warning through the shared sentence builder/path used by CLI + dialog + status, e.g.
   `Deep repair stopped after {rounds} round(s) — no further progress: {remaining blocking summary}
   (blocking).` For ship after R1: `Deep repair stopped after 2 round(s) — no further progress:
   25 intersecting triangle pair(s), 6 non-manifold vertex/vertices (blocking) remain.` Do not
   claim "Mesh is watertight." when `post.non_manifold_vertices>0` (after R1 split leaves6, strict
   topology is false; existing `report_result_sentence` will say `Mesh is NOT watertight.`).
   If all 12 bowties were somehow split but 25 pairs remain, `strict_post=true`, sentence builder
   says `Mesh is watertight but not cleanly printable.`; warning still states no_progress/25 remain.
6. **Expected owner run after R1 fixes** (placement ladder-only + D-F14-3; assuming R2 doesn't fix
   pre-existing pairs): round1: split6, diag nm_v=6, pairs25, checked=true → not clean; round2:
   repair tries same unsplit6, no change, collapse0, sig same → **rounds=2, stopped="no_progress",
   deep.watertight=false (6 NM residual), `deep.elapsed_s` ≈ 1.2–1.7 s (2×0.63 s + diagnostics),
   status partially_repaired, issues: nonmanifold_vertices found12 partial separated6 remaining6,
   self_intersections found29 unfixed remaining25, disconnected unchanged, thin_walls unchanged;
   warning with 25 pairs + 6 NM 
   non-manifold vertices.** With R2 local overlap fix absent, deep cannot reach clean; report must
   stay honest.
   `--max-rounds 1`: rounds1, stopped="round_budget", same residual; `--max-time 0.001/0.3`:
   rounds0, stopped="time_budget", existing before-first-round warning; if time expires after
   round1 before round2: rounds1, stopped="time_budget", existing after-rounds warning plus
   residual issues. Clean synthetic/clean mesh: round1 clean → rounds1, stopped="clean";
   `deep.watertight` remains strict flag. If `max_rounds=5` on a mesh whose pair count keeps
   changing: rounds up to5 → stopped="round_budget".

---

## 5. Costed R2 code plan (files/functions/tests/risks/budgets/fixtures)

**R1 (D-F14-3 + D-F14-4, engineer):**
1. `crates/repair/src/deep.rs::deep_repair_with_control`: done predicate (`strict_watertight &&
   (!checked || self_intersections==0)`), signature adds checked/pairs, stopped reason enum
   tracking, `DeepRepairSummary.stopped`, no-progress warning with blocking residual counts via
   shared helper; update timeout/fallback constructors (`:781–785`, timeout path, tests).
   `crates/repair/src/lib.rs:316–322` `DeepRepairSummary` + `DeepStop` serde enum; CLI help line
   89/`--deep` docs; app report JSON serialization unchanged (additive). Tests listed in engineer
   brief: topology-clean+pairs → ≥2 rounds/no_progress/partial/warning/watertight true;
   clean→clean rounds1; time budget; unchecked >2M done predicate; round_budget with max_rounds1.
2. `crates/repair/src/topology.rs::split_nonmanifold_vertices_polled` (`:264–444`): compute all
   fan data once (currently loop per vertex and builds `SplitOffsetIndex` lazily at `:413–415`);
   for each vertex validate ladder candidates (current centroid dir; factors 0.25..8) against pair
   set/local BVH before committing; accept first candidate with no new pair vs pre-split pair
   set; if none leave vertex wholly unsplit (all fans stay on original v), count skipped; return
   split count (or `(split, skipped)`), update `lib.rs:1024–1038` action count and NM issue copy
   `:1587–1650` (existing partial copy says "separated {} fan(s)" — make it vertices and keep
   found/remaining consistent; split action = actual split vertices). Reuse/extend
   `TriangleIndex` (`geom/intersect.rs:293–354`) with an arbitrary-coords `intersecting_faces`
   query or temporary mesh; do not do full-mesh pair scan per candidate (ship full scan 0.17 s×
   candidates = ~12 s; dragon/owlbear 3/6 s each would blow budget). Local build cost measured:
   ship 0.007 s, dragon 0.43 s, owlbear 2.17 s; per-tri query 9 µs. Validation prototype on ship:
   42 candidate checks, pairs29→25, NM12→6, 0 new, export durable. Dragon raw: 5/5 vertices
   accepted at inward f0.25 (offset 0.006529 mm), pairs 1401→1401 (0 new/lost), export NM0,
   validation queries 0.006 s + build 0.536 s (prototype total 17.2 s included repeated analyses/
   export; actual pass should be <1 s overhead). Owlbear raw: 17/23 analyzed vertices accepted
   (1 two-face NM vertex missed by my quick probe finder; diagnose counts 24), 6–7 left unsplit,
   pairs 785→761 (0 new, 24 lost), export NM7, BVH build 1.81 s + queries 0.234 s over 59 checks
   (ignore prototype total 134.8 s — dominated by per-vertex 1.6M fan re-analysis and export scans;
   implement fans once). **Expect fix13 owlbear raw repair baseline numbers to move** because
   validated split may leave NM vertices unsplit / reject some ladder candidates after fill —
   tester must re-baseline targeted fix13 probes per D-F14-5; owner/dragon safe.
   Mixed report semantics: with 6/12 split, NM issue outcome partial; current status derivation
   (`deep.rs:718–760`) computes `fixed_count` as issues with outcome "fixed" → 0 → status could
   become `could_not_repair` even though 6 vertices split and 4 pairs dropped. Recommend status
   treat partial progress as `partially_repaired` when remaining>0 and any action resolved part
   (e.g., count partial issues as progress or base on actions/sub-counts), and keep issue counts
   exact (`found=12, separated=6, remaining=6`; `self_intersections` found29/remaining25).
   Confirm with coordinator/UX (R1 brief notes copy TBD in R2).
3. Tests: synthetic fixtures from `fixtures/` (2-fan clean, 2-fan+wall, 3-fan, 3-fan+wall; expected
   placements/0 pairs/durable roundtrip); owner ship regression (pairs29→25, NM12→6, 0 new);
   dragon/owlbear regression sanity (no new pairs); `--max-rounds/--max-time` stopped values;
   existing topology/repair tests.

**R2 (research-gated 29-pair fix):** Research shows **no safe general pass**; do not implement
tolerance weld, local snap, near-dup face deletion, or fan deletion as default. Recommended R2:
- Keep the 29 (after R1: 25) pre-existing pairs as an honest blocking residual; report with exact
  found/remaining counts (`self_intersection_residual_sentence` already handles remaining<found:
  "25 of 29 intersecting pairs resolved; 25 remain" wording check; note 29-25=4 resolved), status
  partial, deep `no_progress` sentence.
- Optional non-default diagnostics: classify seam overlaps vs sliver crossings in evidence/details
  only if product wants; do not mutate geometry. If a future local remesh is chartered, it must
  target the 4 seam clusters with volume/watertightness gates; not this round.

**Risks:** (a) mixed split outcome status arithmetic (§5.2) and UX copy; (b) fix13 owlbear raw
repair numbers/outcome can shift (validated split leaves residual NM); (c) validation cost on
500k–1.6M if full pair scan per candidate — must use local BVH/active mask; (d) f32 durability
of candidate offsets must use SplitOffsetIndex/f32 key checks; (e) 3-fan vertex candidate must
split all extra fans together or leave entire vertex unsplit (partially splitting a 3-fan leaves
NM vertex); (f) `split_bowtie_vertices` return semantics and issue copy/tests; (g) deterministic
order + cancellation polling.

---

## 6. Answers Q1–Q4

**Q1:** 29 raw pairs = 29/29 shell 0, never shared vertex, 27/29 within 0.6 mm of NM vertices,
23/29 both triangles contain NM vertices of different near-coincident NM vertices in same cluster,
4 one, 2 none; 18/29 near-vertex clearance 2–8.5 µm (14 with ≥2 near-vertex matches, 8 all-three),
11/29 far 0.22–4.42 mm sliver crossings; 27 proper crossings, 2 grazing; 23/29 include a
>5 mm-edge sliver (face3998 7 pairs; 3992/3993/4026 etc); |normal dot| median 0.102 (one parallel
pair p0 at 6–9 µm separation); areas 6e-7–4.6 mm². The 12 NM vertices are near-coincident clusters
(2.8–80 µm) forming meeting/pinch points of the same overlapping-panel/layer seam — bowties are
symptoms of the same defect, not independent.

**Q2:** No general safe pass reaches 0/0/0 with preserved volume. Best tolerance/local-snap
results leave 14–15 pairs (local eps5e-2, deletes 68 tris, vol +0.005) or 25 pairs (global eps2e-2,
deletes 1,436 tris, vol +0.362) or boundary/volume damage at other eps; near-dup face deletion
leaves 46–49 pairs + boundaries; tiny-fan drop leaves 26 pairs; simplify no-op; shell merge N/A
(intra-shell). Honest residual = seam-overlap pairs; report blocking; deep stops no_progress.

**Q3:** Zero offset in-memory adds 9 hidden pairs and re-welds back to NM12/pairs29 after STL
f32 export → not viable. Current centroid ladder picks 0.008705 mm (0.25× base) all 12 → in-mem
58 / export57 (35 new/6 lost; 34 new/5 lost export). Fan-normal outward/inward and half-both
strategies globally produce 47–187 pairs; only per-vertex validated choice works. Greedy ladder-
only validation accepts NM2,3,4,7,9,11 at inward f0.25 → pairs 29→25, 0 new, 4 lost, NM 12→6
residual, export pairs25/NM6; all-dirs adds NM6 via x+ (7 split/5 residual, pairs25). Per-vertex
working-candidate counts 23/37/41/21/22/18/13 for NM2/3/4/6/7/9/11, 0 for NM0/1/5/8/10; placements
listed §3.3. Synthetic 2-fan/3-fan ± thin wall validate ladder-first: clean split at f0.25; wall
rejects f0.25 and accepts f0.5, 0 pairs, durable NM0. Cost: TriangleIndex build 0.007 s ship /
0.43 s dragon / 2.17 s owlbear; ~9 µs/tri query; ship 42 checks.

**Q4:** Done predicate = strict topology && (!checked || pairs==0); signature includes checked &
pairs; break order clean → time → no_progress; end-of-loop = round_budget; stopped values
clean|no_progress|round_budget|time_budget; rounds include final no-progress. Owner after R1:
rounds=2, stopped=no_progress, watertight=false (NM6), pairs25, status partially_repaired, one
warning "Deep repair stopped after 2 round(s) — no further progress: 25 intersecting triangle
pair(s), 6 non-manifold vertex/vertices (blocking) remain."; `--max-rounds 1` → round_budget
rounds1; time budget unchanged before-first-round warning/rounds0. `deep.watertight` remains
strict topology flag (documented, not clean).

---

## 7. Open risks / uncertainties

- Probe `find_nm_vertices` only inspected vertices with ≥3 incident faces; it matched ship12 and
  dragon5 but counted owlbear raw 23 vs diagnose 24 (one 2-face bowtie skipped). Owner/dragon
  results unaffected; owlbear raw validated-split numbers are a quick upper-bound that must be
  re-run with `analyze_vertex_fans` in engine tests.
- Exact pair-identity rule in D-F14-4: my validation compares face-index pair keys against the
  entire pre-split pair set. If engineer uses local neighborhood only, ensure pairs across the
  boundary of the local window are included (fan bbox expanded by max candidate offset + one-ring
  or full TriangleIndex query); otherwise a moved fan could cross a distant sliver not in the
  local subset (watch 16.5 mm face3998).
- Three or more fans: validate all extra fans of a vertex at the same ladder step and commit
  atomically (partial split leaves NM vertex); synthetic 3-fan wall showed f0.25 fails both,
  f0.5 succeeds both; per-fan heterogeneous factors were not needed.
- Mixed bowtie outcome (6 split/6 unsplit) changes status arithmetic/copy; default recommendation
  partially_repaired but UX/coordinator must confirm exact wording; current NM partial branch
  (`lib.rs:1607–1620`) uses `split` and `post.non_manifold_vertices`, needs action count = split
  vertices.
- Fix13 gate expectations on owlbear raw will likely move under D-F14-4 (validated split may leave
  NM vertices and alter pair counts; our raw-level test 785→761 with 6–7 unsplit); D-F14-5 says
  re-baseline targeted probes only where changed.
- Time budgets: report's deep loop 2 rounds on ship ~1.2–1.7 s (well within 5/600); plan's deep
  timeout 0.3 s currently times out inside round1 with rounds0 (verified); after D-F14-3 check
  edge of `max_rounds=1` and first-round clean precedence.
- Pair counts can differ by ±1 between in-memory and STL-exported f32 mesh (ship normal 58→57);
  tests/verification should use exported pair_probe for acceptance and in-memory report post
  counts consistently understand this.

---

## Appendix A — commands / evidence

```
# pinned tree/probe build
git archive 9cfd001 | tar -x -C $S/repo-pin
(cd $S/probe && cargo build --release)   # ship_probe: anatomy, pairs2, nmdetail, tol,
#   repaircases, strategies, pervertex, dropsmall, nearfaces, avgsnap, mkfixtures,
#   indexcost, vsplit
$S/fettle-9cfd001 = copy of target/release/fettle at pin (sha256 dfe213fb…)
$S/fettle-9cfd001 repair ship.stl -o repro_normal.stl --json repro_normal.json
$S/fettle-9cfd001 repair ship.stl -o repro_deep.stl   --json repro_deep.json --deep
tools/verify/pair_probe/target/release/pair_probe ship.stl        # 29 pairs, 12 nm_v
... ship_normal.stl                                                # 57 pairs, 0 nm_v
cat raw_anatomy.txt  raw_pairs2.txt  nmdetail.txt  strategies.txt  pervertex.txt
cat repair_cases.txt tol_sweep.txt avgsnap.txt dropsmall.txt nearfaces.txt
cat fixtures.txt synth_strategies.txt synth_pervertex.txt
VALIDATE_DIRS=current ship_probe vsplit ship.stl
VALIDATE_DIRS=all     ship_probe vsplit ship.stl
VALIDATE_DIRS=current ship_probe vsplit dragon_head_1.stl
VALIDATE_DIRS=current ship_probe vsplit Owlbear_Cub_01_32mm.stl
ship_probe indexcost ship.stl / dragon_head_1.stl / Owlbear_Cub_01_32mm.stl
fettle-9cfd001 repair ship.stl --deep --max-rounds 1 --json q4_...json
fettle-9cfd001 repair ship.stl --deep --max-time 0.001 --json q4_...json
```

Key raw excerpts:
```
[diag:raw] tris=24918 verts=11799 boundary=0 nm_edges=0 nm_verts=12 inc=0 deg=0 dup=0 shells=3 inv=0 self=29 checked=true watertight=true strict=false vol=690938.503316
[shell] id=0 tris=20050 vol=689576.171443; id=1 2432/681.166910; id=2 2436/681.164963
[pairs] count=29 (0.173s); distinct faces 37; pair bbox (99.67,-39.19,21.47)-(129.80,76.45,37.00)
[classes] near-vertex 18, sliver 11; proper cross 27, grazing 2; nearv>=3 8, >=2 14; vd<.01 18; sliver>5mm 23
face3998 appears in 7 pairs; 2424 4; 2422/2396/12220 3
[tol] eps=1e-3 merged=0 pairs29 ...; 2e-3 merged9 bpairs23; 3e-3 merged28 pairs21; 5e-3 merged53 pairs11;
      1e-2 merged648 pairs9 deg1302; 2e-2 merged710 pairs7 deg1432; 5e-2 merged1393 pairs16 deg2797
[locpre/avg] eps5e-2 rep merged24 pre pairs6 → repair post pairs14 strict vol+0.005;
             avg merged24 pre7 → post15 strict vol-0.003
[dropsmall] thr1.0 del52 pre pairs11 → repair post26 strict vol+0.0001
[nearfaces] eps5e-3 pairs17 (15 opp) drop34 → pre pairs12 boundary36 → post49;
            eps1e-2 pairs27 (16 opp) drop51 → pre12 boundary69 → post46
[strat] ship current_ladder: 12 splits offset .008705; inmem pairs58 new35 lost6; export NM0 pairs57 new34 lost5
[strat] inward f0: inmem38/export NM12 pairs29; f0.25 58/57; f0.5 58/58; f1 58/58; f2 50; f4 48; f8 47
[strat] normal_out f0.25..8 71..74; normal_in 128..137; half_both_inward 67..78; half_both_normal± 111..187
[fixtures] syn_2fan 8t/7v NM1 pairs0; syn_3fan 12t/10v NM1 pairs0;
           syn_2fan_wall 14t/12v NM1 pairs0; syn_3fan_wall 18t/15v NM1 pairs0
[vsplit] ship current: accepted 6 (NM2,3,4,7,9,11 inward f0.25 off .008705), failed 6 (0,1,5,6,8,10),
         pairs 25 (raw29) new0 lost4; export NM6 pairs25; verts11805 tris24918 vol690938.509338;
         checks42 bvh_build .010s queries .004s total1.51s
[vsplit] ship all dirs: accepted 7 (+NM6 x+ f0.25), failed 5; pairs25 export NM5; checks295
[vsplit] dragon raw: accepted5/5 inward f0.25 off .006529mm; pairs1401→1401 new0 lost0 export NM0
[vsplit] owlbear raw: 17/23 accepted, 6–7 unsplit (one 2-face vertex missed), pairs785→761 new0 lost24;
         bvh_build1.81s query_total.234s checks59
[indexcost] ship 24918: build .0070s, 100 queries .93ms (9.26µs/q); dragon 500037: .4269s, 9.88µs/q;
            owl 1599871: 2.1659s, 8.73µs/q
q4 max-rounds1: deep {rounds:1,watertight:true,elapsed:.981}; max-time .001: rounds0 watertight false
                warning "Deep repair stopped at the time budget (0.0 s) before the first round completed; ..."
```

## Appendix B — code citations (pin `9cfd001`)

- `crates/repair/src/topology.rs:264–444` `split_nonmanifold_vertices_polled`; first fan unfixed
  `:349–388`; centroid dir `:393–412`; `SplitOffsetIndex::place` call `:413–415`; assignment
  `:421–425`; returns detected `nonmanifold_vertices` `:443`.
- `crates/geom/src/split_offset.rs:1–153` ladder `SPLIT_OFFSET_FACTORS=[0,0.25,0.5,1,2,4,8]`,
  base scale 1e-4, f32/exact collision + `place`; `exact_key`/`f32_key` public.
- `crates/repair/src/deep.rs:427–600` loop; sig `:554–564`; strict break `:566–568`; time `:569–572`;
  no-progress `:573–575`; final diag `:588–598`; wall time warning `:666–670`; status `:718–760`;
  summary `:781–785`; timeout warning `:808`.
- `crates/repair/src/lib.rs:316–322` `DeepRepairSummary`; `:302–314` `DeepRepairOptions` (defaults
  5/600; CLI `main.rs:791–900,955–969`); `:716–737` tolerance pass condition
  (`pre.boundary_edges >0 && tris<=300k`, `weld_rel_tol=1e-6`); `:1024–1038` split action;
  `:1587–1650` NM issue partial/fixed copy; `:1401–1460` self-intersections issue;
  `:502–531` `self_intersection_residual_sentence`; `:485–530` result sentence.
- `crates/geom/src/diagnose.rs:88–96` `strict_watertight`; `:22–37` DiagnoseOptions; `:205–209`
  bounded self-intersection check; `:141–174` shell/pair diagnostics.
- `crates/geom/src/intersect.rs:192–286` `find_intersecting_pairs`; `:293–354` `TriangleIndex`
  (`build`, `count_intersections`, `intersects`; skips shared vertex).
- `crates/repair/src/lib.rs:2133–2150` `patch_geometry_conflicts` (existing TriangleIndex pattern);
  `crates/geom/src/bowtie.rs:1–200` `analyze_vertex_fans` / split reference.
- `docs/phase3-fix14/PLAN.md:13–65` baseline/hash/D-F14-1…6; `docs/phase3-fix13/RESEARCH.md`
  §A/§B/§C for DR9-F2, parity, Branch A context.
- Owner hash: `owner/DnD_-_Ship_2.stl` = `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`.
