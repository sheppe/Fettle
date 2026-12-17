# Phase 3.2 Research Memo — Deep repair practice & voxel/SDF CSG fallback (Verified 2026-12-17)

Hands-on basis: read `crates/repair/src/{lib.rs,fill.rs}`, `crates/geom/src/bowtie.rs`, `crates/ops/src/hollow.rs`, `crates/kernel/src` (`sdf_level_set`), `manifold-rust-0.19.8/src/sdf.rs`; streamed the real owlbear STL to measure bbox/area; queried crates.io and unpacked the relevant crates. Facts vs recommendations are labelled. UNVERIFIED = not executed here.

## 1. Iterative mesh-repair practice

**What the literature/pipelines do (established):**
- *Attene, "A lightweight approach to repairing digitized polygon meshes" (The Visual Computer 2010; DOI 10.1007/s00371-010-0416-3)*: iterative local pipeline — make the mesh a combinatorial manifold without degeneracies (weld/remove duplicate & degenerate faces, split singular edges/vertices), then locate self-intersecting triangles and **delete + re-fill** their neighbourhood; repeat until clean. The paper itself notes iteration can fail when hole-filling re-creates defects ("the filling algorithm produce self-intersections at all the iterations", Fig. 10) → always cap iterations and report honestly. `pymeshfix` exposes `clean(max_iters=10, inner_loops=3)` (pymeshfix.pyvista.org) — i.e. ~10 rounds/3 inner loops is the reference budget.
- *Campen, Attene, Kobbelt, "A Practical Guide to Polygon Mesh Repairing" (EG 2012 tutorial, graphics.rwth-aachen.de PDF)*: explicitly says a method "may newly introduce other flaws that again need to be fixed by subsequently applied methods", and that rapid-prototyping requires closed, intersection-free, unambiguously volumetric meshes. Local defect-by-defect fixes are the recommended approach when defects are sparse (vs global remeshing).
- **Canonical order** (MeshLab/PMP/trimesh recipes, all consistent): (1) drop loose/isolated elements → (2) weld/merge duplicate vertices (bbox-relative tolerance) → (3) remove duplicate faces → (4) remove degenerate / zero-area faces → (5) non-manifold edge repair (remove fins/excess faces or split) → (6) consistent face orientation → (7) split non-manifold (bowtie) vertices → (8) fill holes (smallest loops first; CDT/min-area or Liepa-style refinement, fan only as small-loop fallback) → (9) handle self-intersections (remove intersecting faces + re-fill, or volumetric/exact-boolean repair) → re-diagnose and repeat. trimesh API: `repair.fix_winding/fix_normals/fill_holes(use_fan=False)/stitch`; `trimesh.repair.fill_holes` docs warn fans "may result in bad answers if the holes are non convex".
- **Pinched / self-intersecting boundary loops**: a pinched loop (figure-8) repeats a vertex; filling it as one loop either creates non-manifold edges or a degenerate triangle. Standard handling: split the loop at repeated vertices into simple sub-loops, fill each; never reuse an existing interior chord (already implemented in `fill.rs::forbidden_loop_diagonals`, fill.rs:28-47); fan fallback is only acceptable for small convex loops. If a fill triangle intersects existing geometry, the loop needs a non-planar (refined) fill or the intersecting neighbourhood must be deleted and re-filled (Attene).
- **Weld tolerance**: practice uses bbox-relative eps in the **1e-6 … 1e-4 × bbox-diagonal** range (meshfix-wasm repair default `weldEpsilon 1e-6`; trimesh `merge_vertices` uses decimal `digits`). Risk of over-welding: merging distinct surfaces across a gap/thin wall. For a 32 mm mini the finest features (claws, fur edges, weapon fillets) are ~0.2–0.5 mm; 1e-4 × 91 mm = 9 µm is still safe, 1e-3 × diag = 91 µm starts erasing 0.05–0.1 mm details. **f32 STL precision**: at |x|≈43 mm an f32 ulp is 43·2⁻²³ ≈ 5.1e-6 mm, so anything below ~2e-5 mm is pure noise.

**Why residuals survive a single pass in this code base (facts from source):**
- `RepairOptions::default()`: `weld_rel_tol = 1e-6` (× diag), `degenerate_rel_area = 1e-12` (× diag²) — repair/lib.rs:185-199.
- **Tolerance weld is skipped for meshes > 300,000 tris** (`if pre.boundary_edges > 0 && mesh.tris.len() <= 300_000`, lib.rs:289-307). The owlbear has 1,680,604 tris → it never gets near-duplicate vertex welding in single-pass repair. That is a direct candidate for the 19 boundary edges / 4 non-manifold edges.
- Stage order today: weld → tol-weld → degenerate+dup → fins (`remove_non_manifold_faces`) → orientation → **hole fill (CDT else fan, all loops from one snapshot)** → **bowtie split** → shell orientation → kernel union of overlapping shells → validate (lib.rs:275-520). Filling before splitting means a fan/CDT patch can create new bowtie or non-manifold vertices that only the next round can see.
- Bowtie split (`crates/geom/src/bowtie.rs:160-180`) duplicates the vertex and pushes the extra fan **inward by `diag * 1e-4` (factor 1+0.25·n)** ≈ 9.1 µm on the owlbear, "so the split survives STL export" (must exceed the 1e-6·diag weld eps). In thin fans this creates near-degenerate slivers; next round's degenerate removal can delete them, re-opening boundary edges → oscillation between fill and degenerate removal is the expected failure mode. `fill.rs` also caps CDT loops at 3..=256 vertices and falls back to `fan_fill` for failures (fill.rs:47-50).
- Convergence metric should be a strict lexicographic/scalar **defect score** (e.g. 4·(boundary_edges + non_manifold_edges) + 2·bowtie_vertices + degenerate + duplicate). Stop when watertight, or when a round applies zero fixes, or when the score fails to improve for 2 consecutive rounds (guards oscillation), or on caps. Never report success unless `diagnose_welded` + strict watertight says so.

**Suggested deep_repair loop (recommendation; matches W4 signature):**

```
round = 0; history = []
loop {
    if strict_watertight(diag) { return Repaired(rounds) }
    if round == max_rounds || elapsed() > max_time { return NotRepaired }
    score0 = defect_score(diag)
    summary = repair_round(mesh, &mut opts_for_round(round))   // stages 1-8 above
    diag = diagnose_welded(mesh)
    score1 = defect_score(diag)
    history.push(score1)
    if summary.fixes_applied == 0 { return NotRepaired("no progress") }
    if round >= 2 && score1 >= history[history.len()-2] { return NotRepaired("oscillating") }
    report_progress("Repair", round + 1, max_rounds)
    round += 1
}
// repair_round returns FixSummary { fixes_applied, loops_filled, bowties_split, ... }
// opts_for_round escalates only: weld 1e-6 -> 1e-5 * diag, degenerate 1e-12 -> 1e-10
// (never escalates the bowtie inward offset beyond 4 * weld_eps; re-split as needed)
```

Per-round cost on the owlbear: diagnose/weld/edge-graph passes are O(V+F) (~2.5 M indexed vertices) → each round should be seconds, not minutes; time the first round and abort early if a single round exceeds ~max_time/3 (honest report; this protects the 10-minute box).

## 2. Voxel / SDF CSG fallback (D7 / G0.2)

**Measured inputs (real file, streamed here):** owlbear binary STL, 84,030,284 B, 1,680,604 tris, **bbox 43.06 × 64.57 × 48.00 mm** (min −21.53,−32.29,0; max 21.53,32.29,48.00), diagonal **91.26 mm**, surface area **11,021 mm²** (not the ~80×70×110 guess in PLAN G0.2). Machine: 15 GiB RAM, **5.4 GiB available** at measurement time.

**Dense grid arithmetic (exact, computed):**

| res (mm) | grid (x×y×z) | cells | f32 grid | f32 + sign bit | note |
|---|---|---|---|---|---|
| 0.05 | 862×1292×961 | 1070.3 M | 4281 MB | 5351 MB | too big |
| 0.10 | 431×646×481 | **133.9 M** | **536 MB** | 670 MB | **D7 default, fits** |
| 0.15 | 288×431×321 | 39.8 M | 159 MB | 199 MB | low-mem preset |
| 0.20 | 216×323×241 | 16.8 M | 67 MB | 84 MB | detail loss visible |
| 0.25 | 173×259×193 | 8.6 M | 35 MB | 43 MB | coarse |
| 0.50 | 87×130×97 | 1.1 M | 4 MB | 5 MB | preview only |

Narrow band: surface voxels = area/res² ≈ **1.10 M** at 0.1 mm; a 3-voxel band ≈ **3.3 M cells** (vs 133.9 M dense) — only ~2.5 % of cells need BVH distance queries.

**Crate survey (crates.io, 2026-12-17; all pure Rust unless noted):**
- `fast-surface-nets 0.2.1` (2025-01-03, MIT OR Apache-2.0, deps `glam 0.29`, `ndshape 0.3`): Naive Surface Nets on a regular `&[T]` grid with `SurfaceNetsBuffer`, chunk-friendly, README claims ~20 M tris/s single core. **Recommended extractor.**
- `marching-cubes 0.1.2` (2023-01-30): old, unmaintained; MC has ambiguous-face/duplicate-vertex issues — avoid for new work. `isomesh 0.0.15` (2026-11): README warns "**Vibe Coded** … Read the code before you rely on it" — avoid for a release gate. `brodo 3.0.0` (2026-12-16): pure-Rust VDB-style sparse tree (8³ leaves, rayon), brand-new, no level-set/CSG ops shown yet — interesting later, too new now. `vdb-rs 0.6.0` is a **VDB file-format I/O** crate, not a CSG/level-set library. `openvdb` / `openvdb-sys` are 0.1.0/0.0.1 placeholders from 2020 requiring system OpenVDB C++ — avoid. `mesh_to_sdf 0.4.0` (2024-09): `generate_grid_sdf(vertices, Topology::TriangleList(Some(&indices)), &grid, SignMethod::Raycast, AccelerationMethod::RtreeBvh)` — correct API but brings `nalgebra 0.33`, `bvh 0.10`, `rstar 0.12`, `rayon`, `parking_lot`… (5+ new deps); usable as a prototype, heavier than needed.
- **Existing in-tree option**: `manifold_rust::sdf::level_set` (`level_set_simple` wrapped by `fettle_kernel::sdf_level_set`, kernel/src:186-212; `hollow_sdf` uses it but only for meshes ≤ 6,000 tris at edge ≈ max_ext/26 ≈ 1.85 mm, and `signed_distance_inside` is a brute-force solid-angle sum over all tris — unusable at 1.68 M tris). Fact check of `manifold-rust-0.19.8/src/sdf.rs:567-720`: it is a dense `Vec<f64>` of `grid_size` rounded up per axis to `2^ceil_log2(n+3)` → for 431×646×481 that is **512×1024×512 = 268 M f64 = 2.15 GB**; `bounded_sdf` still calls the closure for all ~134 M in-bounds grid points; and manifold-rust's `parallel` feature is **not enabled** by `fettle-kernel` (Cargo.toml `manifold-rust = "0.19.8"`, no features) → sequential 134 M closure calls. Not viable as-is at 0.1 mm. Note convention: manifold level_set is **positive = inside**, level 0.

**Recommendation for G0.2 (clear):** dense uniform grid at **0.1 mm** (431×646×481, 536 MB f32, or hash/narrow-band ~40 MB + 17 MB bitmask), **narrow-band SDF filled from parry3d-f64 BVH queries** (`parry3d-f64 0.31.1` is already in `Cargo.lock` via `fettle-repair`; add it to `fettle-ops`), extracted with `fast-surface-nets 0.2.1` (or a ~120-line in-house surface nets if adding glam/ndshape is unwanted).
- Algorithm: (1) rasterize both operands' triangles into the grid → surface-seed cells + inside mask; (2) sign: **generalized winding number** thresholded at 0.5 (Jacobson et al., SIGGRAPH 2013; robust to small cracks) or 3-axis majority ray parity on the parry `TriMesh` (requires watertight operands — after deep repair it should be); (3) signed distance only for the ~3.3 M band cells via `PointQuery::project_local_point` on parry `TriMesh` (BVH built automatically by `TriMesh::new`); (4) union SDF f = min(sdf_a, sdf_b) (or max for intersection; difference = max(a, −b)); (5) surface nets at iso 0 → map grid index to mm via bbox min + i·res; (6) orient by signed volume, validate with `diagnose`/`strict_watertight` (surface nets can emit non-manifold vertices → run one standard repair pass on the output).
- **Time estimate** (estimate, needs runtime test): BVH build ~1–3 s per operand (1.68 M tris), 3.3 M distance queries + sign on 12 cores via rayon ≈ seconds–tens of seconds, surface-nets scan of 134 M cells ≈ seconds. Total well under 1 min vs the 5 min gate; memory peak ≈ 536 MB grid + output mesh (~2.2 M tris at 0.1 mm) ≈ <1 GB. Plan B if pointer-chasing is fiddly: binary occupancy + parity flood-fill + surface nets on ±0.5 (no distance queries at all; accuracy ≈ 0.5 voxel, no sub-voxel smoothing).
- **Accuracy expectation** (estimate, G0.2 must measure): nearest-cell/midpoint surface from a 0.1 mm grid has ≤ ~0.5 voxel ≈ 0.05 mm local error; on flat regions bias ~0; sharp edges and features < 0.3 mm (claw tips, fur ridges) are rounded by ~1 voxel. Volume error on a closed 32 mm mini is expected to be well under 1–2 % (error scales with surface/volume × res); measure against exact union volume (or sum-of-parts volume) before shipping. For comparison, a 0.2 mm grid doubles the feature rounding — use 0.1 mm as D7 says.

**G0.2 prototype skeleton (recommendation, ~250 lines in `fettle_ops`):**

```
let (amin, amax) = a.bbox(); let (bmin, bmax) = b.bbox();       // both operands
let (min, max) = union_bbox(amin..amax, bmin..bmax) + margin(2*res)
let (nx, ny, nz) = ceil((max-min)/res);                          // 431x646x481 @0.1
let mut sdf_a = vec![ f32::NAN; nx*ny*nz ];                      // 536 MB each -> compute one at a time,
let mut sdf_b = ...;                                             // keep only f=min(a,b) target grid (536 MB peak)
for each operand: rasterize tris into seed cells; determine sign per seed (winding # / 3-ray parity);
                  for band cells (seeds +/- 2 voxels) sdf[cell] = signed_distance_bvh(p);
                  fill remaining cells with +/- band_clamp (never queried);
combined[i] = sdf_a[i].min(sdf_b[i])  /* union; max for diff, .max(-b) for difference */
surface_nets(&combined, &shape, [0,0,0], [nx-1,ny-1,nz-1], &mut buffer) // fast-surface-nets 0.2.1
map indices -> world: min + [i,j,k]*spacing; orient by signed volume; diagnose + one repair pass
```

- **What G0.2 must record**: wall time and peak RSS for the 0.1 mm grid; output triangle count and `diagnose` strict watertightness; volume vs. sum-of-parts volume (and vs. exact boolean if it runs at another grid/resolution); the reported fallback note text. Measure time on the user's owlbear+base pair (base is only 5,424 tris / 271 KB). If 0.1 mm with narrow band runs ≤ ~1–2 min and volume error ≤ 2 %, PASS; if memory is tight, drop to 0.15 mm (159 MB, 40 M cells) only with the coordinator's sign-off, because D7 names 0.1 mm.

## 3. Defaults to recommend (recommendations, not vendor facts)

- **max_rounds = 5 default, allow `--max-rounds N` up to 8**; **max_time = 600 s**, check the clock between phases (not only between rounds) so a single slow pass can't overrun. Stop early on watertight, zero-fix round, or 2 consecutive rounds with non-decreasing defect score (and log the stop reason + final score in the report).
- **Round composition**: (1) re-weld exact; tolerance weld **only when boundary/non-manifold defects remain and only on the defect neighbourhood** (do not lift the 300 k cap blindly to a whole-56 M-vertex spatial hash — bucket around boundary/non-manifold vertices); (2) degenerate/duplicate removal; (3) fin removal; (4) consistent orientation; (5) hole fill — **split pinched loops at repeated vertices first**, sort loops by edge count ascending, try min-area CDT then (only loops ≤ 16 edges) fan; keep the 256-vertex CDT cap; optionally raise effective "attempts" by retrying a failed loop after the bowtie split of the same round (i.e. fill → split → re-fill only the loops that remain); (6) bowtie split with offset **4× weld eps** (e.g. 4e-6·diag ≈ 0.36 µm) and fan-dependent direction, so it survives re-weld without making slivers; (7) shell orientation + kernel union of overlapping shells; (8) diagnose. Escalate `degenerate_rel_area` per round 1e-12 → 1e-11 → 1e-10 only when no progress.
- **Weld epsilon**: keep default **1e-6 × bbox diagonal** (0.091 µm on the owlbear); if no progress, escalate one step to **1e-5 × diag** (0.91 µm) — still ~180× the f32 ulp at 43 mm and far below 0.2 mm mini detail. Do **not** exceed 1e-4 × diag (9.1 µm) on mm minis, and never weld across the whole mesh with a tolerance larger than ~1 µm without a locality check (thin claws/walls risk collapse).
- **Hole-fill attempts per loop**: realistic cheap gains are split pinched loops + fill smallest-first + re-fill remaining loops after bowtie split; a blind increase in CDT attempts per loop has low value. Fan fallback only for loops ≤ 16 edges (triangles fan from a centroid or best vertex; skip self-intersection-prone big loops and report them).

| Knob | Default | Escalation ladder / cap | Rationale |
|---|---|---|---|
| `max_rounds` | 5 (CLI `--max-rounds`) | allow up to 8 | matches MeshFix's ~10 outer iterations; 5 is the charter default |
| `max_time` | 600 s | hard cap; check between phases | D4/CHARTER time box; first round timing gives warning |
| `weld_rel_tol` | 1e-6 × diag (0.091 µm here) | 1e-6 → 1e-5 × diag | f32 ulp at 43 mm ≈ 5.1e-6 mm; details ≥0.2 mm |
| `degenerate_rel_area` | 1e-12 × diag² | 1e-12 → 1e-11 → 1e-10 | only when a round makes no progress |
| bowtie inward offset | 4 × weld eps (0.36 µm) | fixed | must survive re-weld (1e-6·diag) without slivers |
| CDT fill cap | 3..=256 loop verts | keep | existing fill.rs contract |
| fan fallback | loops ≤ 16 edges | keep small | trimesh/Attene warn fans fail on non-convex holes |
| defect score stop | 2 rounds no improvement | — | oscillation guard (fill↔degenerate removal) |

## 4. Shortcut & pan conventions (4–8 lines)

- **M/R/S conflicts (established):** Blender uses G/R/S for grab/rotate/scale and **M = Move to Collection** menu (Blender 5.2 manual / shortcut sheet); Maya uses W/E/R for move/rotate/scale and **S = Set Key** (help.autodesk.com MAYAUL hotkeys); Fusion 360 has **M = Move**, **R = 2-point Rectangle**, **S = Model Toolbox** (Fusion shortcut reference GUID-F0491540); SketchUp has **M = Move, S = Scale**, R = Rectangle, G = Make Component (help.sketchup.com default shortcuts). M/R/S as plain mode keys matches SketchUp/Fusion-M partially; conflicts are with tools Fettle doesn't have (animation keys, collection menu, toolbox), so risk is low — the `!ctx.wants_keyboard_input()` guard is what prevents typing mishaps.
- **Pan inversion (established):** vertical-pan inversion is a recognised preference, not a default: Unreal Editor has "Invert Middle Mouse Pan" (Maya-style navigation guide assumes it on); O3DE has "Invert Pan" and "Invert Y Axis"; Blender exposes per-axis "Invert Pan" only for 3D-mouse (NDOF) input plus "Invert Zoom"/"Invert Wheel Zoom" for the mouse; Fusion has "Reverse zoom direction" (GS-PREFS-SETTINGS). No mainstream app found that inverts wheel/drag vertical pan by default — the owner's request is a legitimate preference; the D1 checkbox is the right shape.

## 5. Progress feedback prior art (3–5 lines)

- Binary STL is fixed 50-byte records with a uint32 triangle count at byte offset 80 → **exact** progress fraction `read_tris / n` is free (verified: file size 84 + 50·1,680,604 = 84,030,284 B). ASCII STL has no count: count `facet` tokens up front (cheap scan) or estimate by bytes consumed of file size.
- Streaming/chunked reads (e.g. 64 KB–4 MB chunks into a reusable buffer, or mmap) avoid per-triangle allocation and make periodic progress callbacks cheap; prior art for callback protocols: Assimp's `ProgressHandler::Update(float pStep)` (0–100 %, supports cancellation), and MeshLab's per-filter progress callbacks. Report phase + elapsed even when % is unknown (diagnose/repair loop: rounds and current stage); cancel checkpoints between phases are cheap and safe.

## Sources

- Attene 2010 paper preview: saturno.ge.imati.cnr.it/ima/personal/attene/PersonalPage/pdf/TVC2010_preprint.pdf; pymeshfix docs pymeshfix.pyvista.org (`clean(max_iters=10, inner_loops=3)`); Campen/Attene/Kobbelt EG 2012 tutorial graphics.rwth-aachen.de/media/papers/eg2012_tutorial_meshrepair_021.pdf; trimesh.repair docs trimesh.org/trimesh.repair.html; meshfix-wasm README (weldEpsilon 1e-6, removal order).
- Code facts: `crates/repair/src/lib.rs:185-199,275-520`, `crates/repair/src/fill.rs:1-50`, `crates/geom/src/bowtie.rs:160-180`, `crates/ops/src/hollow.rs:191-228`, `crates/kernel/src/lib.rs:186-212`; `manifold-rust-0.19.8/src/sdf.rs:293-317,567-720,946`; `crates/repair/Cargo.toml`, `crates/kernel/Cargo.toml`.
- Measurements: streamed `/run/media/.../Owlbear_01_32mm.stl` (bbox, area, size/count check); `free -h` (15 GiB total, 5.4 GiB available).
- Crates: crates.io API + downloaded sources for `fast-surface-nets 0.2.1`, `isomesh 0.0.15`, `brodo 3.0.0`, `vdb-rs 0.6.0`, `mesh_to_sdf 0.4.0`, `marching-cubes 0.1.2`; parry3d-f64 0.31.1 registry (`query/point/point_query.rs:168` `PointQuery`, `shape/trimesh.rs`).
- Winding numbers: Jacobson, Kavan, Sorkine-Hornung, "Robust Inside-Outside Segmentation using Generalized Winding Numbers" (SIGGRAPH 2013); Barill et al., "Fast Winding Numbers for Soups" (SIGGRAPH 2018) — standard sign method for imperfect meshes.
- Shortcuts/pan: help.autodesk.com Fusion shortcut reference (GUID-F0491540) + preferences (GUID-878489CD); help.autodesk.com MAYAUL 2027 "All Maya Hotkeys" (GUID-30CACC9D-8FBE-4B85-8A8F-C5ADF32DDD4E); docs.blender.org manual + Blender 5.2 shortcut sheet; help.sketchup.com/en/default-keyboard-shortcuts; docs.o3de.org editor preferences; Unreal forum "Maya Navigation" thread; docs.blender.org/api PreferencesInput (`ndof_panx_invert_axis`, `invert_zoom_wheel`).
