# DR9-T1 — Root-cause memo: booleans on repaired models

Researcher: @researcher. Baseline: `f8c042b` (crate code identical to `37e219b` and phase3-fix8
`552ec76`). All line citations below are against `git show HEAD:<path>` (the working tree later
carried the engineer's in-progress edits). Deliverable: `docs/phase3-fix9/RESEARCH.md`.

Method: read the code paths, then two throwaway probe crates under
`/home/sheppe/.hermes/cache/scratch/fettle-bool/researcher/` (`probe/`, `pipeline/`; path-deps on
the repo crates, never committed) plus the release CLI. Evidence commands and raw excerpts are in
Appendix A. Input hashes verified against the brief:
`dragon_head_1.stl` sha256 `16f71859…f2fcb253` / 25,001,934 B;
`dragon_repaired.stl` sha256 `b972c440…e3d0` / 500,040 tris;
`Owlbear_Cub_01_32mm.stl` sha256 `36a599da…13df` / 1,599,871 tris;
`owlbear_repaired.stl` sha256 `b4a92c1e…5baf` / 1,600,010 tris.

---

## 0. Bottom line

**Both owner cases are inherited-self-intersection rejections, not clean inputs whose boolean went
wrong. The kernel's self-intersection flag is a true positive on both inputs. The two failures
happen for different control-flow reasons:**

1. **Dragon:** the **raw** `dragon_head_1.stl` already contains **1,401 intersecting triangle
   pairs** (`fettle_geom::find_intersecting_pairs`, lifted limits). Plain repair, deep repair and
   every repair pass in between keep the same 1,401 pairs (raw = plain = deep; face ids shift by
   +10 in the repaired copy only because 3 duplicate + 7 fin triangles were removed; pair
   geometry matches 1,401/1,401 exactly). The picture is genuine: 1,315 distinct faces in **12
   spatial clusters**, 1,390 of the pairs in the upper-middle region (x 43–68, y 89–126, z 90–126
   mm on a 102.6 × 200 × 132.95 mm model), average pair-centroid distance 0.234 mm (max 1.231 mm),
   normals almost perpendicular on average (dot 0.008; only 8/1401 near-parallel) — these are
   ordinary small-triangle crossings, not near-coplanar "touching" pairs and **not** produced by
   the bowtie inward offset, fill patches or thin walls. kernel `has_self_intersections()` = true
   is a **true positive**. All dragon booleans (including disjoint merge/subtract) compute a
   strict-watertight kernel result that still contains exactly the 1,401 inherited pairs, then
   `booleans::finish` rejects it at `crates/ops/src/booleans.rs:74–78` because no operand-clean
   path applies.
2. **Owlbear:** the repaired owlbear is **not clean** either. Raw owlbear: 785 pairs. The repair
   pipeline changes the count: dedupe 784, dangling 734, **fill 968 (+234)**, **bowtie
   split 1,022 (+54)**, **pinch split 1,037 (+15)**, normalize/merge 1,037; the `--deep` copy
   has **1,055 pairs** (1,600,010 tris vs 1,600,004 for one normal pass). `owl_sub5`'s result has
   **exactly the same 1,055 pairs** as its input (pair-key compare: 1,055/1,055 matched, 0 new).
   The exact kernel introduces **zero** new pairs here. The reason `owl_sub5` fails while box/
   cylinder/box-flush probes succeed is the accidental `cleaned_applied` bypass in `finish`:
   cleanup runs **only** when the kernel output is not strict watertight (`booleans.rs:57–66`).
   For `owl_sub2`, the raw kernel result had 12 boundary edges + 12 non-manifold vertices + 4
   degenerate tris, so cleanup ran (`cleaned_applied=true`) and the inherited flag was ignored at
   line 74; for `owl_sub5`, the raw kernel result was already strict watertight, cleanup was
   skipped, and the same inherited flag rejected it. All successful owlbear outputs tested still
   report `has_self_intersections=true` (e.g. `owl_sub2_out.stl` strict=true, 312 pairs — all 312 a
   subset of the input's 1,055).
3. **The engine that ran was `Exact`, not `Auto`.** `BooleanConfig::default_engine()` returns
   `Exact` (`manifold-rust-0.19.10/src/types.rs:249–254`, default static 0 at `:231–235`);
   `Manifold::boolean` calls `boolean_with_engine(..., BooleanConfig::default_engine())`
   (`manifold_boolean.rs:97–106`); `fettle_kernel` never calls `set_default_engine` (no
   `BooleanConfig`/`BooleanEngine` reference in `crates/` at HEAD). The probe prints
   `BooleanConfig::default_engine() = Exact`. The `Auto` dispatch in
   `manifold-rust-0.19.10/src/boolean3.rs:603–654` exists but was never on this path. `Exact`
   ignores self-intersections; `Robust` (which `Auto` would pick when an operand is flagged) must
   be requested explicitly.
4. **Remedies measured:** `cleanup_boolean_output` does **not** remove inherited intersections
   (dragon 0.98 s → still 1,401 pairs; `owl_sub5` 3.81 s → still 1,055 pairs) and, worse, on the
   `owl_sub5` result it flips the legitimate negative-volume sphere-cavity shell, changing volume
   from 4,110.054 to 4,646.048 mm³ (exactly +2 × sphere volume 267.997 mm³). `simplify(tol)` up
   to 0.2 mm never clears the dragon pairs and destroys geometry; on `owl_sub5` up to 0.05 mm
   leaves 1,347 pairs. Explicit `Robust` + `cleanup` **fixes dragon** (0 pairs, kernel flag
   false, strict watertight; ~8–12 s total; volume −5.42 mm³; 17–18 shells) but **cannot be made
   to work for owlbear as-is**: Robust alone removes all 1,055 pairs and preserves the correct
   volume 4,110.054 but leaves boundary=319/degenerate=179 (not strict); cleanup makes it strict
   but flips the cavity (4,110→4,646) and re-introduces ≥100 intersecting pairs (kernel flag
   true). `from_mesh_gl_robust` cannot import the raw files (`status=NotClosed`; both have open
   boundaries) and behaves like strict import on the repaired manifold files.
5. **Recommendation (details §6):**
   - **D-F9-1:** accept results whose only self-intersections are inherited from the operands,
     return them with the UX-contract `Note: the result inherits self-intersections from
     "{name}".` (separate line / `extra_lines` / combine `notes[]` code
     `inherited_self_intersections`), keep `Exact` default, and **do not** run
     `cleanup_boolean_output` solely because a strict result has self-intersections. Detect new
     pairs conservatively with the existing BVH pair check and reject any output pair not matched
     to an operand pair (`self_intersecting_result`). Remove the `cleaned_applied` bypass.
   - **D-F9-2:** replace substring-collapsed errors with typed `OpError` reason codes
     (`operand_not_closed`, `self_intersecting_result`, `kernel_rejected_geometry`,
     `boolean_failed`) mapped to the exact UX_DELTA sentences in app, CLI run and CLI combine
     (and `cut` via the shared `finish`); no new code path may return the generic sentence.
   - **D-F9-4:** **Branch A is affordable and recommended.** The existing BVH in
     `crates/geom/src/intersect.rs:192–286` already finds all pairs: 2.9–3.0 s on dragon (500k) and
     6.2–6.3 s on owlbear (1.6M); no new spatial index is needed. Budget impact: one new pair scan
     per `diagnose_welded` call (~+3 s dragon / ~+6 s owlbear per call; deep repair calls
     diagnostics ~5× → owlbear deep ~23 s → ~50–55 s, still far below budgets). Gate the expensive
     check behind a repair/diagnostic option so `booleans::check_solid`/`finish` do not
     accidentally pay two 6 s scans per operand. Fix `deep.rs:565` (thin walls currently skipped
     when `self_intersections > 0`) and the misleading "overlapping shells were not merged" copy;
     report the found-vs-remaining growth honestly (owlbear 785 pre → 1,055 post after repair adds
     intersections in fill/bowtie/pinch). If Branch A is not landed safely in the round, ship
     Branch B's exact disclosure sentence (`docs/phase3-fix9/UX_DELTA.md` §4, `docs/phase3/ux.md`
     check 82) — never `Repaired … watertight` alone.

---

## 1. Dragon: does `dragon_repaired.stl` contain intersecting pairs? Where from?

### 1.1 Counts and raw-vs-repaired comparison

| mesh | tris | lifted geom pairs | kernel import/flag |
|---|---:|---:|---|
| raw `dragon_head_1.stl` (welded) | 500,037 | **1,401** (2.91 s) | strict import `NotManifold` (boundary 19/nm 7) |
| plain `dragon_repaired.stl` | 500,040 | **1,401** (2.98 s) | `NoError`, `has_self_intersections=true` (first 0.051 s, cached 0.000 s) |
| deep `fettle repair --deep` (`dragon_deep.stl`, identical bytes) | 500,040 | **1,401** (2.88 s) | `NoError`, `has_self_intersections=true` (0.048 s) |

- `dragon_repaired.stl` and our fresh `--deep` output are byte-identical:
  sha256 `b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0`. Plain repair and
  deep repair are the same result (deep rounds=1).
- **Raw already has the same 1,401 pairs**: pair centres bbox identical
  `(22.40,0.05,22.06)-(72.88,138.57,125.68)`, and the first pairs correspond one-to-one with
  face/vertex ids shifted by the removed duplicate/fin triangles (e.g. raw `(438327,448897)` ↔
  repaired `(438317,448887)`, same centroids `(63.432,113.145,118.191)` and
  `(63.303,113.209,118.096)`).
- **Pass bisection** (scratch copy of `crates/repair/src` with env-gated pair counts; never
  committed): `after_weld 1401 → after_dedupe 1401 → after_nonmanifold 1401 → after_orient 1401
  → after_dangling 1401 → after_fill 1401 → after_bowtie 1401 → after_pinch 1401 → after_normalize
  1401 → after_merge 1401`. Repair neither adds nor removes a single pair on dragon. Pair face
  ids are max 499,298 — entirely below the fill-patch ids (500,027–500,039), and all pair
  geometry matches raw, so the bowtie offset (`diag*1e-4 ≈ 0.026 mm`), fill patches and thin
  walls are ruled out as the source.

### 1.2 Location and nature (true positive)

`find_intersecting_pairs` (`crates/geom/src/intersect.rs:192–282`) uses a median-split BVH; the
narrow phase `tri_tri_intersect` (`intersect.rs:178–190`) requires strict segment-vs-triangle
interior crossings (non-coplanar), skipping triangles that share a vertex. It reports 1,401 pairs
on `dragon_repaired.stl`; the kernel's exact `has_self_intersections` (`manifold-rust
robust/soup.rs:223–245`, exact rational narrow phase) agrees true. **Not a false positive.**

Clusters (3 mm link, pair-centre distance; probe `cluster`):

| cluster | pairs | bbox (mm) |
|---|---:|---|
| 0 | 478 | (43.1,113.6,92.2)-(48.4,116.4,101.5) |
| 1 | 330 | (46.3,111.7,104.4)-(54.6,115.6,117.3) |
| 2 | 250 | (53.8,108.9,123.0)-(56.4,111.6,125.1) |
| 3 | 136 | (61.5,108.9,117.9)-(65.1,113.2,125.7) |
| 4 | 98 | (64.1,114.0,108.3)-(67.8,116.2,113.0) |
| 5 | 68 | (65.0,114.7,95.0)-(67.6,115.8,97.2) |
| 6 | 30 | (64.3,115.8,90.3)-(66.6,117.0,91.7) |
| 7–11 | 11 | isolated spots e.g. (63.2,97.0,107.3), (22.6,0.5,22.2), (72.9,138.5,50.4), (24.6,99.4,35.5) |

12 clusters total; 1,390/1,401 pairs sit in clusters 0–6 in the upper-middle body (x 43–68, y
89–126, z 90–126; model bbox max is 102.58 × 200 × 132.95). Stats: avg pair centroid distance
0.234 mm, max 1.231 mm; triangle areas ~0.03–0.20 mm², edges ~0.2–1.6 mm; normal dot avg 0.008,
only 8/1,401 have |dot| > 0.95. Representative pairs (probe `diag`, face ids, centroids, areas):

```
(438317,448887) c=(63.432,113.145,118.191) a=0.05429 || c=(63.303,113.209,118.096) a=0.03820
(41161,366813)  c=(48.661,112.962,108.470) a=0.17448 || c=(48.478,113.274,108.241) a=0.08738
(104864,453581) c=(64.421,117.010,90.211)  a=0.12816 || c=(64.526,116.853,90.444)  a=0.04192
```

These are genuine crossings of distinct small triangles, pre-existing in the raw STL (the raw
model also carries 19 boundary edges, 7 non-manifold edges, 5 bowtie vertices, 3 duplicate
faces — repair fixes those but cannot repair intra-shell crossings; see §3/§5).

### 1.3 Kernel import / diagnostics agreement

- `fettle_kernel::inspect` (`crates/kernel/src/lib.rs:181–189`) imports via
  `Manifold::from_mesh_gl64` and returns `m.has_self_intersections()`; `inspect` on repaired
  dragon: `NoError`, self_intersecting=true, volume 352046.595020 (import ~0.5–1.5 s, scan
  0.048–0.051 s, cached second call 0.000000 s).
- `diagnose_welded` (`crates/geom/src/diagnose.rs:177–181`) returns `self_intersections_checked =
  false, self_intersections = 0` for dragon because 500,040 > 50,000. With lifted limits the
  geometry count is 1,401 and agrees with the kernel flag.
- Raw dragon cannot be kernel-imported: strict `from_mesh_gl64` gives `status=NotManifold`
  (open + fins); `from_mesh_gl64_robust` gives `status=NotClosed` (boundary 19) after 1.96 s. So
  raw-intersection detection has to use the geom checker; repaired input is kernel-importable.

---

## 2. Owlbear: input not clean; `owl_sub5` result intersections are inherited

### 2.1 Input is not clean, and repair increases the count

| mesh | tris | geom pairs | kernel flag |
|---|---:|---:|---|
| raw `Owlbear_Cub_01_32mm.stl` (welded) | 1,599,871 | **785** (6.23 s) | strict import `NotManifold`; robust import `NotClosed` (boundary 430) |
| one normal repair pass (scratch pipeline) | 1,600,004 | **1,037** | — (strict post; status partially_repaired) |
| `owlbear_repaired.stl` (`--deep` copy) | 1,600,010 | **1,055** (6.33 s) | `NoError`, `has_self_intersections=true` (0.57–0.94 s) |

Pass bisection on raw owlbear (same probe, 100k pair cap never reached):

```
after_weld 785 → after_dedupe 784 → after_nonmanifold 784 → after_orient 784
→ after_dangling 734 → after_fill 968 (+234) → after_bowtie 1022 (+54)
→ after_pinch 1037 (+15) → after_normalize 1037 → after_merge 1037
```

So repair introduces 270 net new pairs on owlbear (`--deep` adds 6 more triangles and reaches
1,055 vs 1,037 for one pass). The fill holes and bowtie/pinch vertex splits are the contributors
(`crates/repair/src/lib.rs:822–966`; bowtie split moves copies inward at `topology.rs:429`).
Localization (`cluster`): 24 clusters; 1,055 pairs over 839 faces, 1,005 pairs within the main
shell (1,599,948 tris) and 50 cross-shell pairs (main shell ↔ 10-tri component). Top clusters:
237 pairs at (-50.3,-7.2,6.8)-(-49.1,-6.7,7.6), 225 at (-57.7,-14.6,3.3)-(-55.9,-9.5,6.2), 152
at (-49.1,-20.2,10.5)-(-48.3,-19.7,14.1), 91 at (-64.2,-19.9,17.1)-(-62.7,-18.4,20.1), 79 at
(-59.5,-24.6,0.3)-(-56.1,-21.1,2.6). These are tiny-triangle micro-crossings: avg pair-centroid
distance 0.022 mm (max 0.096 mm), triangle areas 1e-5–1e-3 mm², edges 0.003–0.12 mm; 260/1,055
have |normal dot| > 0.95. They are still strict crossings by `tri_tri_intersect` and counted by
the kernel detector — true positive under both definitions, although visually a dense-mesh
sliver/fold issue rather than a gross surface crossing. (Raw owlbear: 726 distinct faces, similar
bbox (-64.21,-24.58,0.00)-(-41.25,-6.34,22.63).)

### 2.2 `owl_sub5` result: exact kernel, inherited only

Probe (same production sphere construction copied from `crates/ops/src/primitives.rs:239–281`,
including the 2% volume residual correction; `sphere r4 @ (-52.7,-13.8,12)`), exact kernel:

```
primary diag: strict=true tris=1,600,010 shells=4 inverted=0
cutter diag:  strict=true tris=960
bool exact: status=NoError wall=5.153 s tris=1,600,970 verts=800,365 volume=4110.054467
result diag: boundary=0 nm_edges=0 nm_verts=0 inconsistent=0 degenerate=0 dup=0
             shells=5 inverted=1 strict=true watertight=true
result kernel: status=NoError self_intersecting=true inspect_time=2.452 s
result geom:   lifted pairs = 1,055 (5.477 s)
compare input vs saved result geometry: A pairs=1055, B pairs=1055, matched_pair_keys=1055,
                         only_A=0, only_B=0   (saved file is post-cleanup; same tris/verts/positions,
                         only the cavity shell winding differs; pre-cleanup count is also 1,055)
```

- The sphere is entirely inside the solid, so Exact subtract returns the unchanged 1,600,010
  input triangles + the 960 reversed sphere-cavity triangles (`1,600,010 + 960 = 1,600,970`).
  All 1,055 result pairs are the input's pairs, unchanged. The 5th shell with negative volume is
  the legitimate sphere cavity (volume −267.997 mm³; net 4378.051 − 267.997 = 4110.054).
- **Engine question:** `BooleanConfig::default_engine() == Exact` (probe output; no
  `BooleanConfig`/`BooleanEngine` call in `crates/` at HEAD). Manifold's `Auto` dispatch
  (`boolean3.rs:603–654`) would scan both operands (`has_self_intersections_with_token`,
  smaller operand first) and route either soup or self-intersecting operand to `Robust`
  (`boolean3.rs:620–641`), and `BooleanEngine::Robust` is the only engine that takes a
  `WindingRule`; none of that ran. `from_mesh_gl64_robust` (`manifold_meshgl.rs:79–82`) is only
  relevant to non-manifold closed soup, not strict manifold inputs like the repaired files.
- Does `fettle_geom::diagnose` agree? At baseline `diagnose` does **not** run on the 1.6M result
  (50k limit), so it reports `self_intersections_checked=false, self_intersections=0`. The
  lifted-limit geometry check runs and finds 1,055 — agrees with the manifold flag. The
  disagreement is only the skipped check, not the detector.

### 2.3 Why `owl_sub5` fails while `owl_sub1/2/3/4/merge` succeed

`finish` (`crates/ops/src/booleans.rs:49–80`) only calls `cleanup_boolean_output` when
`!strict_watertight(&d)` (line 57). After cleanup returns watertight it sets
`cleaned_applied = true` (line 64), and then `if inspect.self_intersecting && !cleaned_applied`
(line 74) skips the self-intersection rejection.

- **`owl_sub2` (box 20³):** raw kernel output `tris=675,366`, `boundary=12`, `nm_verts=12`,
  `degenerate=4` → `strict=false` → cleanup ran and returned watertight 675,358 (`cleaned_applied
  = true`) → the inherited kernel flag was ignored; saved `owl_sub2_out.stl` is strict=true,
  kernel self_intersecting=true, 312 pairs — `compare` against input: matched 312/1055,
  `only_B=0` (all inherited; box removed 743 pairs).
- **`owl_sub5`:** raw kernel output `boundary=0`, `nm_verts=0`, `degenerate=0` → `strict=true`
  → cleanup skipped, `cleaned_applied=false` → same inherited flag rejects with
  `boolean subtract produced a self-intersecting result`.
- Saved successful outputs `owl_sub_out.stl` (1,570,992 tris) and `owl_sub2_out.stl` both diagnose
  strict=true and kernel `has_self_intersections=true` (lifted geom ≥200 pairs capped on
  `owl_sub_out`). So the success/failure split is determined by whether the kernel happened to
  leave residual topology slivers (which trigger cleanup), not by clean vs dirty geometry.
- **Important cleanup hazard:** running `cleanup_boolean_output` on the strict `owl_sub5` result
  (`cleanup` probe: 1 round, 3.288 s elapsed / 3.811 s wall) returns `watertight=true` but
  changes volume **4,110.054 → 4,646.048 mm³** (+535.994 = 2 × 267.997): repair's shell
  normalization flips the legitimate negative-volume cavity shell to positive
  (`crates/geom/src/orient.rs` normalize via `crates/repair/src/lib.rs:971–993`). Self-intersections
  remain 1,055, kernel still true. Do not call cleanup merely to "fix" self-intersections.

---

## 3. Remedies measured (wall times unless noted)

### 3.1 (a) `fettle_repair::cleanup_boolean_output` (deep repair, default options)

| target | rounds | wall | result |
|---|---:|---:|---|
| `dragon_repaired.stl` | 1 | 0.983 s (elapsed 0.751) | still strict, kernel true, 1,401 pairs (unchanged) |
| dragon exact `merge_far` result (implicit same geometry) | — | — | same inherited 1,401 pairs; no benefit |
| `owl_sub5` exact result | 1 | 3.811 s (elapsed 3.288) | watertight true, kernel true, 1,055 pairs unchanged; **volume 4110.054→4646.048 (cavity flipped)** |
| dragon Robust `merge_far` result | 1 | 2.256 s (elapsed 2.091) | watertight true, kernel **false**, **0 pairs**, volume 353041.177, 17 shells |
| dragon Robust `sub box30` result | 1 | 4.142 s (elapsed 3.981) | watertight true, kernel **false**, **0 pairs**, volume 332677.239, 18 shells |
| `owl_sub5` Robust result | 3 | 16.896 s (elapsed 16.467) | watertight true, **volume 4110.054→4646.048**, kernel **true**, ≥100 pairs (capped) |

Cleanup is effective only as a *sliver remover* after Robust on dragon; on exact results it is a
no-op for intersections, and on cavity-bearing results it is destructive.

### 3.2 (b) `fettle_kernel::simplify(tol)`

- **Dragon input:** tol 0.001 (0.48 s) → 1,393 pairs, vol 352046.585; 0.01 (0.53 s) → 1,385
  pairs, vol 352044.829; 0.05 (0.56 s) → 1,248 pairs, 306,002 tris, vol 351871.526; 0.2 (0.53 s)
  → **733 pairs**, 79,844 tris, vol 350401.133. Kernel flag stays true at every tolerance.
- **`owl_sub5` geometry** (saved post-cleanup result; same triangles/positions, only shell winding
  differs): 0.001 (2.19 s) → 758 pairs, 1,599,294 tris; 0.01 (2.46 s) → 452 pairs, 542,978 tris;
  0.05 (2.53 s) → 1,347 pairs, 148,774 tris; kernel flag remains true.
- Simplification is not a remedy: small tolerances barely move the count; large tolerances lose
  significant volume/detail and can still leave hundreds of pairs.

### 3.3 (c) Explicit engine / winding rule / robust soup import

| test | wall | result |
|---|---:|---|
| dragon `merge_far`, `Exact` | 2.198 s | strict, 1,401 pairs (exact inherited), kernel true |
| dragon `merge_far`, `Robust` + Positive | 7.6–8.9 s | self_int **false**, **0 pairs**, but strict=false (boundary 11, nmv 11, deg 5, shells 17, inverted 15); volume 353040.311; **+ cleanup → strict, 0 pairs, vol 353041.177** |
| dragon `merge_far`, `Robust` + Nonzero | 6.24 s | self_int false, 0 pairs, boundary 11, shells 20, vol 353040.312 (no advantage over Positive) |
| dragon `subtract box30`, `Robust` + cleanup | 7.18 s + 4.14 s | strict, 0 pairs, self_int false, vol 332677.239 (exact result 332682.657; −5.42 mm³), shells 18 |
| `owl_sub5`, `Robust` | 17.7–23.3 s | self_int **false**, **0 pairs**, volume 4110.054141 (correct), but strict=false (boundary 319, nmv 311, deg 179, shells 6, inverted 2) |
| `owl_sub5`, `Robust` + cleanup | +16.9 s | strict true, **volume 4110.054→4646.048**, kernel **true**, ≥100 pairs capped |
| `from_mesh_gl64_robust` on raw dragon / raw owlbear | 1.96 s / 6.83 s | `status=NotClosed` (open boundaries 19 / 430) |
| `from_mesh_gl64_robust` on repaired inputs | — | inputs are strict manifold, so identical to strict import (no soup path) |

Robust resolves intersections (splitting dragon's overlapping arrangement into 17–18 small
shells/fragments) at 2–4× Exact time;
it cleans dragon acceptably (strict/kernel valid/0 pairs, but volume −5.42 mm³ and 17–18 shells),
and cannot be a blanket fix for owlbear because cleanup corrupts the cavity and reintroduces
intersections. `Auto` would route to Robust when an operand is self-intersecting and pay the same
costs (`boolean3.rs:603–654`); it is not the default and not used by Fettle.

### 3.4 (d) Inherited-vs-new rule as in `hollow.rs`/`emboss.rs`

Precedent: `hollow.rs:125–126, 244–245, 250–254, 290–292` and `emboss.rs:730–732, 780–787` call
`fettle_kernel::inspect(input)` and tolerate `inspect.self_intersecting` on the result when the
input was already flagged; they do not compare pair sets. Applied to boolean finish, using
`inherited = any operand inspect.self_intersecting`:

- **Dragon:** every Exact boolean passes (no rejection, no cleanup) and returns the strict,
  kernel-valid result with the 1,401 inherited pairs; disjoint merge now works. Result line stays
  the normal success line + explicit inherited note. Accuracy check: `compare` of input vs
  `dragon_merge_far_result` and `dragon_sub30_result` = **1,401/1,401 matched, only_A=0,
  only_B=0** in both cases.
- **Owlbear:** all probes succeed, including `owl_sub5` (strict, kernel NoError, volume
  4110.054, 1,055 inherited pairs) with note; `owl_sub2` has 312 inherited pairs (subset, 0 new).
- **Can inherited vs new be told reliably?**
  - *Per-input kernel flag* (as hollow/emboss): cheap after import (dragon 0.05 s scan, owlbear
    0.57–0.94 s; but note `fettle_kernel::inspect` re-imports the mesh: dragon ~0.5–1.5 s, owlbear
    ~4.6–7.4 s). It cannot detect *new* pairs when an operand is already dirty — a boolean can in
    principle introduce new intersections on dirty geometry, and the bool flag would hide them.
  - *Count-based only:* unreliable — a cut can remove some inherited pairs while a new defect
    offsets the count. Our measured cases happened to be exact/subset (`owl_sub2` 1,055→312,
    dragon unchanged 1,401), but that is not a proof.
  - *Pair-set comparison:* feasible and exact for these kernels — our `compare` command matched
    pair keys (triangle centroids quantized 1e-6) in 6.2 s total for dragon and ~16.5 s for
    owlbear (includes loading/welding both meshes twice). Output pairs outside the cut that share
    input triangles match exactly; any unmatched result pair is a candidate new intersection
    (conservatively reject). If budget is tight, restrict this audit to dirty operands; at
    minimum reject when the result pair count exceeds the sum of operand pair counts.
  - *Robust first:* resolves pairs, but as §3.3 shows it is not a drop-in for the 1.6M owlbear
    case (cleanup breaks cavity and creates slivers), so it cannot replace the inherited-note path.
- **What happens to the two owner flows if finish applies the inherited rule:** dragon and
  all owlbear probes succeed with correct volumes and inherited pairs, with the note; the generic
  error disappears for inherited cases; new intersections on clean operands still reject (line
  74's condition must become `inspect.self_intersecting && !inherited && !has_new_pairs` rather
  than `!cleaned_applied`).

### 3.5 (e) Can the dragon's own intersections be fixed, and at what cost?

- Repair (`cleanup_boolean_output`, deep repair) does nothing: 0.98 s, 1,401 pairs unchanged.
  `merge_overlapping_shells` cannot help (1 shell; and its `overlap_merge_max_tris = 500_000`
  bound at `crates/repair/src/lib.rs:257,270,2224` skips 500,040 anyway).
- Simplify never clears them (1,248 pairs at 0.05 mm, 733 at 0.2 mm with heavy loss).
- Robust boolean + cleanup does clear them, at ~8–12 s on 500k tris (merge_far 2.5+2.2 s +
  imports/cleanup; subtract box30 7.2+4.1 s), with volume −5.42 mm³ (−0.0015%) and 17–18 shells
  instead of 1 (Robust cuts the overlapping arrangement into separate components). At 1.6M tri
  Robust is 18–23 s and fails cleanup safety, so a dedicated intra-shell repair at 1.6M is
  not available today. For the owner flow, accepting inherited pairs with the note is the
  low-risk path; Robust is a reasonable opt-in "resolve dragon intersections" path later.

---

## 4. Costs

| measurement | dragon (500k) | owlbear (1.6M) |
|---|---:|---:|
| `BooleanConfig::default_engine()` | Exact | Exact |
| `has_self_intersections` scan first / cached | 0.048–0.051 s / 0.000000 s | 0.571–0.942 s / 0.000000 s |
| kernel strict import (`from_mesh_gl64`) | 0.5–1.5 s | 4.6–7.4 s |
| `fettle_kernel::inspect` total (import+scan) | ~0.5–2.0 s per call | ~2.5–8 s per call |
| `diagnose_welded` baseline (>50k skip) | 0.49 s (`checked=false`) | 1.76 s (`checked=false`) |
| lifted geom count (BVH `find_intersecting_pairs`) | **2.91–2.98 s** (1,401 pairs) | **6.23–6.33 s** (785/1,055 pairs) |
| cleanup (Exact/result) | 0.98 s (no-op) | 3.81 s (cavity-flipping hazard) |
| cleanup after Robust | 2.1–4.1 s | 16.5 s (destructive) |
| `simplify` | 0.48–0.56 s | 2.2–2.5 s |
| boolean Exact engine time (probe; excludes CLI IO) | 1.6–2.2 s (merge/sub box); CLI probes 4.2–4.7 s total | 5.2–7.2 s (`owl_sub5`); CLI probes 12.8–24.7 s total |
| boolean Robust engine time | 6.2–8.9 s | 17.7–23.3 s |

No probe approached 300 s (longest was Robust owlbear + cleanup ~54.7 s wall including load and
both scans). The existing BVH in `crates/geom/src/intersect.rs:192–286` **is** the affordable
spatial index: no new index prototype is required; the only cost is running it on >50k meshes.
For Branch A, each `diagnose_welded` adds ~3 s (dragon) / ~6 s (owlbear); normal repair diagnoses
pre+post (2 calls), deep repair does ~5 calls including final, so estimate dragon repair
3.5 s→~9 s, owl deep 23.4 s→~50–55 s. If this is too much for the round, keep Branch B wording
(disclosure) — but Branch A is technically feasible.

---

## 5. Surface map (entry points, reports, failure paths)

- **UI Combine:** `act_combine` (`crates/app/src/lib.rs:2935–2964`) gets targets via
  `selected_solid_names` (`2028–2035`, selection order = primary first) and dispatches
  `Command::Boolean`; >20,000 combined tris goes async (`2954–2960`, `start_async_boolean`
  `2966–2968`, worker `start_async_command` `2976+`), ≤20k runs `run_command` (`2051+`).
  Worker path ends in `Engine::exec_boolean` (`crates/scene/src/engine.rs:2001–2160`): it
  auto-repairs any operand that is not strict watertight (`2028–2064`, normal then deep), calls
  `booleans::nary_boolean` (`2066`), and builds the result object; empty result removes operands
  and returns `empty: true` (`2088–2110`); failure strings bubble as `ExecError::op`.
- **`fettle run` (CLI scripts):** `cmd_run` (`crates/cli/src/main.rs:1572–1652`) delegates to
  `fettle_scene::script::run_script`; the same `Engine::exec_boolean`/`booleans::nary_boolean`
  path. Script JSON (`crates/scene/src/script.rs:1536–1598`) puts success `result` and
  `extra_lines` on the command record (`1547,1557–1558`), error `result` only (`1577–1578`, no
  `reason` field at baseline), plus `commands_run/failed_command/errors` and scene summary.
  Exact inherited note belongs in `extra_lines` per UX contract.
- **`fettle combine` (CLI 2-file path):** `cmd_combine` (`crates/cli/src/main.rs:1070–1356`)
  **does not call `booleans::finish`**. It repairs both inputs (`1137–1190`), blocks on input
  repair `issues_remaining>0 || !watertight` (`1197–1237`), calls
  `fettle_kernel::boolean_with_volume` directly (`1258`), cleanup only if `!artifact.strict`
  (`1274–1291`), re-reads the written file and checks strict (`1292–1307`), then prints
  `Result: Combined — …; watertight.` (`1326–1328`) and writes `combine.result`
  (`write_combine_json` `1359–1425`). Measured on `dragon_repaired.stl` + far box:
  `Combine: merge … 500,052 triangles; volume 353,046.6 mm³; watertight.`, `notes: []`, exit 0 —
  while the output is strict watertight with kernel `has_self_intersections=true` and 1,401
  inherited pairs (probe diag + compare). Any kernel error is collapsed by `Err(_) =>
  combine_failed` (`1259–1272`) to one generic sentence. D-F9-10 needs this path to share the
  reason mapping and inherited note (UX requires note in `notes[]` with code
  `inherited_self_intersections`).
- **`cut.rs`:** `intersect_half` (`crates/ops/src/cut.rs:50–68`) shares `booleans::finish`
  (`line 61`); only rewrites "not strict watertight" to "plane cut produced a non-watertight
  part"; a self-intersection error propagates as `plane cut produced a self-intersecting result`
  and falls through app `map_engine_error` default (`_` branch, `app/src/lib.rs:2168–2174`).
  `cut` should map through the same typed reasons.
- **Precedents:** `hollow.rs:125–126, 244–245, 250–254, 290–292`; `emboss.rs:730–732, 780–787`.
  Both use the kernel flag from the input as "inherited"; neither compares pair sets nor emits
  a note. `hollow` returns `None`/rejects only when `!inherited`.
- **Repair self-intersection handling:** `crates/repair/src/lib.rs:1278–1340` only creates the
  `self_intersections` blocking issue when `pre.self_intersections > 0` (and its copy talks
  about "overlapping shells were not merged" — wrong for intra-shell dragon/owlbear);
  `merge_overlapping_shells` (`2218–2321`) early-returns above `overlap_merge_max_tris = 500_000`
  (`257,270,2224`) and only merges differing face components. `cleanup_boolean_output`
  (`327–340`) = `deep_repair_with_options` with `validate_with_kernel:false`.
- **Repair skips:** `crates/geom/src/diagnose.rs:14–15` constants and `177–181` check gate;
  `crates/repair/src/topology.rs:133–139` polled duplicate. >50k → `self_intersections_checked =
  false, self_intersections = 0`; dragon/owlbear repair JSON shows this. Deep repair's thin-wall
  advisory also requires `final_diag.self_intersections == 0` (`crates/repair/src/deep.rs:562–566`),
  so Branch A would hide thin_walls unless fixed. Deep loop stops on `strict_watertight` only
  (`deep.rs:518–520`), not on residual self-intersections (so it will report them, not loop).
- **Kernel wrapper (`crates/kernel/src/lib.rs`):** `import` via strict `from_mesh_gl64`
  (`87–98`), `boolean`/`boolean_with_volume` (`122–141`), `union_all` (`151–166`), `simplify`
  (`170–178`), `inspect` (`181–189`; `KernelInspect` `257–263`). No API exposes `BooleanEngine`,
  `WindingRule`, `from_mesh_gl64_robust`, or operand/result flags from imported `Manifold`s; if
  the engineer wants robust/inherited flags without re-importing, add e.g. `boolean_with_report`
  returning operand flags and result flag from the existing `ma`/`mb`/`r` (saves ~0.5–7 s import
  loops).
- **Error mapping / copy:** `app/src/lib.rs:2137–2145` collapses any Boolean error containing
  `empty|solid|boolean|closed|manifold` into `"Boolean: the boolean could not produce a valid
  solid. No output written."`. `fettle run` prints `error: command k (boolean): {emsg}` from the
  ExecError message (`script.rs:1562–1580`); `fettle combine` prints its own generic sentence
  (`cli main.rs:1261`); JSON records currently have no `reason` field (UX RULINGS D-F9-9 wants
  `reason` with codes `operand_not_closed`, `self_intersecting_result`, `kernel_rejected_geometry`,
  `boolean_failed`; exact sentences in `docs/phase3-fix9/UX_DELTA.md` §2 / `docs/phase3/ux.md`
  checks 77–78, and inherited note format in check 77 / RULINGS D-F9-6).
- **JSON/report slots for an inherited note:** `Outcome.extra_lines` (`crates/scene/src/engine.rs:157–166`;
  set e.g. `exec_boolean` line 2156) already flows to `fettle run` stdout + JSON `extra_lines`
  (`script.rs:1538–1558`); `RepairReport.notes: Vec<ReportNote>` (`crates/repair/src/lib.rs:150–166`,
  `ReportNote{code,level,message}`) is the combine-match slot; `write_combine_json` currently
  builds `notes` only from input repair notes (`cli main.rs:1421`) — add inherited note there.
  `ReportIssue.detail` (`crates/repair/src/lib.rs:112–126`) already carries
  `intersecting_pairs`; `Diagnostics.self_intersections`/`self_intersections_checked`
  (`crates/geom/src/diagnose.rs:36–37`) carry repair counts; `RepairReport.kernel_valid/checked/
  status` (`lib.rs:181–183`) carry kernel state.

---

## 6. Recommendation — exact policy and code shape

### 6.1 D-F9-1 — inherited self-intersections (dragon = inherited-only; owlbear = inherited-only)

**Policy**
- Keep `Exact` as the default engine (do not set global `Robust`/`Auto`: 1.6M Robust is 18–23 s
  and its cleanup path is unsafe).
- Compute per-operand `inherited` flags (via `fettle_kernel::inspect`/the kernel import already
  done; names are required for the UX sentence). Add names to the booleans API or have the
  engine pass labels (`nary_boolean` currently labels only `"operand {i+1}"`,
  `booleans.rs:87–88`).
- After the kernel result:
  1. **Strict/kernel checks stay as today**, except cleanup is called only to repair topology
     (`!strict_watertight`), **never** solely because a strict result has
     `inspect.self_intersecting` — cleanup destroys owl's sphere cavity and does not remove
     pairs.
  2. If `!inspect.self_intersecting` → normal success, no note.
  3. If `inspect.self_intersecting` and **no operand** was self-intersecting → reject with typed
     `self_intersecting_result` (remove the `cleaned_applied` exemption at `booleans.rs:74`; a
     clean operand set whose result crosses itself is new).
  4. If `inspect.self_intersecting` and at least one operand was self-intersecting: verify the
     output pairs are inherited. Recommended: run the existing BVH pair check
     (`fettle_geom::find_intersecting_pairs` with active mask; cap 100k) on the result and on
     the flagged operand(s), and match pair keys (triangle centroid keys / geometry) — reject any
     result pair with no matching operand pair as new (`self_intersecting_result`). On dragon
     this matches 1,401/1,401 (merge_far and sub30) in ~6 s both meshes; owl matches 1,055/1,055
     (owl_sub5) / 312 subset (owl_sub2) in ~16 s both scans. If the pair cap is hit, report
     `≥100,000` honestly (or reject as unverified). A cheaper but weaker fallback is
     `result_pairs <= sum(operand_pairs)` (all measured cases pass); document it as a heuristic.
  5. On inherited residue, return the result with the exact UX note:
     `Note: the result inherits self-intersections from "{name}".` (one operand; `A and B` /
     `A, B and C` for more, target order). Never append it to the result line. Put it in
     `Outcome.extra_lines` (CLI `fettle run` stdout + JSON `extra_lines`), `fettle combine`
     `notes[]` with `code:"inherited_self_intersections", level:"info", message:<sentence>`, and
     app non-modal amber note banner (UX check 77 / `UX_DELTA.md` §1 / RULINGS D-F9-6). Clean
     results emit no note.
  6. If the operands were dirty and the user wants actually clean output, Robust+cleanup works
     for dragon (0 pairs, strict, volume −5.42 mm³, 17 shells) but not for owlbear; keep it as an
     optional follow-up/opt-in, not the default policy.
- **What happens to owner cases:** dragon all booleans succeed (strict, kernel NoError, volume
  353046.595 for far merge; 1,401 inherited pairs, note); owlbear `owl_sub5` succeeds (strict,
  kernel NoError, volume 4110.054, 1,055 inherited pairs, note) and other owl probes keep
  succeeding with the note (their residual pairs are inherited). `fettle combine` must route the
  kernel output through the same policy and emit the same note in `notes[]` (currently it would
  return the dragon result silently "watertight" — fix under D-F9-1/D-F9-10).

### 6.2 D-F9-2 — stable reasons and specific copy

- Replace `OpError(pub String)` (`crates/ops/src/lib.rs:18–33`) with a typed error carrying a
  stable reason enum/code + message (or add a `reason()` field while preserving Display). Map
  at the point of failure:
  - operand fails `check_solid` (`booleans.rs:32–43`) → `operand_not_closed` with the operand's
    **object name**; needs `(name, Mesh)` input to `nary_boolean`/`check_solid`.
  - result self-intersection when operands clean/unknown new → `self_intersecting_result`
    (`booleans.rs:74–78`).
  - `KernelError` from importing/booleans/kernel status → `kernel_rejected_geometry`; other
    bool failures → `boolean_failed`.
  - empty result stays success (`None` / `empty: true`), not an error.
- Exact sentences from `docs/phase3-fix9/UX_DELTA.md` §2 / `docs/phase3/ux.md` check 78:
  `"{name}" is not a closed solid — repair it before {subtracting|merging|intersecting}.` ·
  `{Op} could not finish: the result would self-intersect. Nothing was changed.` ·
  `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.` ·
  `{Op} could not finish. Nothing was changed.`
- App: replace the substring collapse in `map_engine_error` (`app/src/lib.rs:2137–2145`) with
  matching on the structured reason (carry `reason` on `ExecError`/command result), preserving
  error pill + banner; never show raw engine text.
- CLI `fettle run`: `script.rs` error record adds `reason` (`script.rs:1574–1579`); stderr keeps
  `error: command k (boolean): {sentence}`. CLI `fettle combine`: route through the same
  `booleans::finish`/reason mapping (or a shared validation helper), replace `Err(_)` collapse
  (`cli main.rs:1259–1272`), put inherited note in `notes[]`; `D-F9-10` says do it this round if
  cheap — the shared helper makes it cheap. `cut.rs:61–66` maps finish reasons to cut copy.
- Empty/cancel semantics unchanged (empty is success; cancel normal status).

### 6.3 D-F9-4 — repair honesty above 50k: recommend Branch A

- **Evidence it is affordable:** existing BVH pair check 2.91–2.98 s at 500k / 6.23–6.33 s at
  1.6M; no new spatial index needed. This is a small fraction of the 23.4 s deep owlbear repair
  even multiplied across rounds (~50–55 s projected worst case), far below 300 s guidance /
  600 s budget.
- **Code shape:** add a diagnostics option (e.g. `DiagnosticsOptions { check_self_intersections:
  bool, max_tris, max_pairs }`) or a repair-specific `diagnose_welded_full` that calls
  `count_self_intersections`/`find_intersecting_pairs` up to a raised triangle bound (e.g.
  2,000,000 for owner range; keep 100k pair cap; above bound keep Branch B disclosure). Do not
  simply raise the global const without gating: `booleans::check_solid` (`booleans.rs:33`) and
  `finish` (`:55`) call `diagnose` and would each pay a pair scan per operand/result (6 s owl ×
  multiple calls). Wire repair's pre/post/deep-final diagnostics to the full check.
- **Semantics to fix with Branch A:**
  - `self_intersections` issue exists at `lib.rs:1278–1340`; it will fire on dragon (1,401
    pre = post) and owlbear (785 pre → 1,055 post because repair's fill/bowtie/pinch add
    intersections; `merge_overlapping_shells` is skipped >500k and only merges across shells
    anyway). Outcome must be `unfixed`/blocking; status `partially_repaired`/`could_not_repair`;
    never `Repaired … watertight` while residue remains (UX Branch A check 81). Replace the
    misleading "overlapping shells were not merged" copy for intra-shell residue; report both
    found and final counts (e.g. `Found 785 self-intersections (blocking) — …; 1,055 remain after
    repair.`) so D9/D11 arithmetic and text agree.
  - Fix `deep.rs:562–566` thin-wall gate (`final_diag.self_intersections == 0`) so thin_walls is
    still computed when the mesh has residual intersections; otherwise dragon/owlbear would
    silently lose the 19/223 thin-wall warnings.
  - `diagnose` and polled `topology` duplicate constants (`geom/diagnose.rs:14–15`,
    `repair/topology.rs:133–139`) both need the configured path; deep loop break at
    `deep.rs:518–520` is on `strict_watertight` (which ignores self-intersections) so Branch A
    will not loop forever; it reports residual honestly.
  - Optional improvement (not required): `merge_overlapping_shells` is already capped at 500k;
    on owlbear only 50/1,055 pairs are cross-shell, so raising the cap would not fix it and
    would risk expensive kernel unions — leave capped.
- If Branch A cannot be landed/tested safely in this round, **ship Branch B** exactly as
  `UX_DELTA.md` §4 / `docs/phase3/ux.md` check 82 (`Note: self-intersections were not checked for
  meshes above 50,000 triangles.` in the canonical Result sentence, JSON notes code
  `self_intersections_unchecked`, dialog opens whenever skipped). Given the measured cost above,
  Branch A is recommended and is the only branch that stops owner files from being labelled
  `Repaired — watertight` while they carry 1,401/1,055 intersections.

### 6.4 Ranked options

| rank | option | effort / risk | outcome |
|---:|---|---|---|
| 1 | D-F9-1 inherited flags + pair-containment check + UX note; no cleanup for self-int only; D-F9-2 typed reasons/mapping | medium / low | Fixes all owner probes honestly: dragon exact booleans succeed with inherited note; owl_sub5 succeeds with note; new defects on clean inputs still rejected; no cavity corruption; must still fix CLI combine path |
| 2 | D-F9-4 Branch A indexed repair check via options (fix thin-wall gate + copy counts) | medium / low-medium (~3/6 s per diag; deep owlbear ~50–55 s) | Honest repair: dragon/owlbear reports 1,401/1,055 blocking residual, status partial; no silent "repaired watertight"; owner sees why booleans are dirty |
| 3 | Robust engine path for dragon (explicit option or auto when dirty) | medium / medium (8–12 s, volume −5.42 mm³, 17 shells; owl cleanup unsafe) | Can return truly clean dragon result; not general; defer unless product wants resolved rather than noted |
| 4 | Fix repair fill/bowtie/pinch introducing 270 pairs on owlbear + cleanup cavity flip | high / medium | Reduces owlbear to raw 785 pairs and prevents cleanup volume corruption; does not eliminate inherited intersections |
| 5 | True intra-shell self-intersection remesh/repair at 500k–1.6M | high / high | Not needed for D-F9 owner flows; Robust handles dragon only; note is the honest interim |

**What must still fail, and how it reads**
- Clean operands whose result becomes self-intersecting: reject, exit 1, no output/scene change,
  sentence `{Op} could not finish: the result would self-intersect. Nothing was changed.`,
  reason `self_intersecting_result`.
- Operand not closed: named sentence, reason `operand_not_closed`; kernel failure:
  `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`,
  reason `kernel_rejected_geometry`; other: `{Op} could not finish. Nothing was changed.`,
  reason `boolean_failed`.
- Empty result: success line `Boolean: {Op} ({n} operands) — {formula} → empty — nothing
  remains.`, exit 0, `empty:true`.
- Inherited residue: success + `Note: the result inherits self-intersections from "{name}".`
  (separate message slots as above), never presented as clean; repair reports residual
  self-intersections as blocking under Branch A (or explicit unchecked note under Branch B).

---

## Appendix A — Evidence commands and output

### A.1 Probe crates (scratch, never committed)
- `researcher/probe/` — `fettle-geom/kernel/repair/io` path-deps + `manifold-rust 0.19.8`
  (resolves 0.19.10). Commands: `diag <stl> [--cap N --show N --robust]`, `boolean <stl> <op>
  <shape> [--engine exact|robust|auto] [--rule positive|nonzero] [--cleanup] [--simplify tol]
  [--save stl]`, `cleanup <stl>`, `simplify <stl> <tol>`, `robust <stl>`, `compare <a> <b>`,
  `cluster <stl> [--link mm]`, `shellpairs <stl>`. Shapes copied from `crates/ops/src/primitives.rs`
  (box/sphere/cylinder, including `VOLUME_RESIDUAL=0.02` correction) so `owl_sub5` matches the
  CLI probe exactly.
- `researcher/pipeline/` — copy of `crates/repair/src/*.rs` with env-gated `PROBE_PASSES=1`
  pair counts after each pass; main reads an STL, welds, runs `repair_with_options` (or `--deep`).

### A.2 Release CLI reproduction (`f8c042b` binaries; our timings)
```
$ ./target/release/fettle repair .../dragon_head_1.stl --deep -o .../dragon_deep.stl --json ...
status=repaired triangles=500040 watertight=true volume=352046.59502020566
deep={rounds:1, watertight:true, elapsed_s:2.522}  (wall 5.127 s)
result.post.inconsistent... self_intersections_checked=false
sha256 dragon_repaired.stl == dragon_deep.stl == b972c440…e3d0
```
`fettle combine` (our run; output written and claimed watertight):
```
$ ./target/release/fettle combine dragon_repaired.stl box10.stl --op merge -o .../combine_dragon_out.stl --json ...
  a: dragon_repaired.stl — Already clean — 0 issues found.
  b: box10.stl — Already clean — 0 issues found.
Result: Combined — merge; 500,052 triangles; volume 353,046.6 mm³; watertight.
json result: status=combined, watertight=true, notes=[]
probe diag output: strict=true, shells=2, kernel self_intersecting=true, geom pairs capped 10 (inherited 1401 by merge-far compare)
```

### A.3 Dragon probe excerpts
```
diag dragon_repaired.stl: tris=500040 verts=250006 ... self_int=0 checked=false
  geom edges: boundary=0 nm_edges=0 inconsistent=0 (0.100s)
  find_intersecting_pairs cap=10000 => 1401 pairs in 2.979s
  pair-center bbox (22.40,0.05,22.06)-(72.88,138.57,125.68); face ids min=7 max=499298 distinct_faces=1315
  kernel import=strict status=NoError import_time=1.528s
  kernel has_self_intersections=true first=0.051s cached=true second=0.000000s
diag dragon_head_1.stl (raw): welded 500037 tris 250000 verts ... boundary=19 nm_edges=7 dup=3
  find_intersecting_pairs cap=10000 => 1401 pairs in 2.913s
  pair-center bbox identical (...)
  kernel import=strict status=NotManifold; robust status=NotClosed (1.955s)
diag dragon_deep.stl: 1401 pairs in 2.876s; kernel true 0.048s; bytes identical to repaired
cluster dragon_repaired: clusters=12 largest=478 ... avg=0.234mm max=1.231mm shallow=8/1401
shellpairs dragon_repaired: components=1 sizes=[500040] pairs=1401 cross_shell=0
pipeline PROBE_PASSES dragon raw:
  after_weld 1401 / after_dedupe 1401 / after_nonmanifold 1401 / after_orient 1401 /
  after_dangling 1401 / after_fill 1401 / after_bowtie 1401 / after_pinch 1401 /
  after_normalize 1401 / after_merge 1401
boolean Exact dragon merge box10@400,400,0: wall=2.198s tris=500052 strict=true
  kernel self_intersecting=true; geom pairs=1401
boolean Exact dragon subtract box30@50,100,50: wall=1.562s tris=488466 strict=true
  kernel self_intersecting=true; geom pairs=1401
compare dragon_repaired vs merge_far_result: A=1401 B=1401 matched=1401 only_A=0 only_B=0
compare dragon_repaired vs sub30_result:    A=1401 B=1401 matched=1401 only_A=0 only_B=0
```

### A.4 Owlbear probe excerpts
```
diag owlbear_repaired: tris=1600010 verts=799883 ... self_int=0 checked=false
  find_intersecting_pairs cap=100000 => 1055 pairs in 6.331s
  face ids min=3 max=1600009 distinct_faces=839
  kernel import=strict status=NoError import_time=4.624s (7.361s another run)
  kernel has_self_intersections=true first=0.571s (0.942s) cached second=0.000000s
diag raw Owlbear_Cub_01_32mm: tris=1599871 verts=799901 boundary=430 nm_edges=13 dup=4
  find_intersecting_pairs cap=100000 => 785 pairs in 6.225s
  kernel strict NotManifold (1.291s); robust NotClosed (6.833s)
cluster owlbear_repaired: clusters=24 largest=237 ... avg=0.022mm max=0.096mm shallow=260/1055
shellpairs owlbear_repaired: components=4 sizes=[1599948,38,14,10] pairs=1055 cross_shell=50 same=1005
pipeline PROBE_PASSES owlbear raw:
  after_weld 785 / after_dedupe 784 / after_nonmanifold 784 / after_orient 784 /
  after_dangling 734 / after_fill 968 / after_bowtie 1022 / after_pinch 1037 /
  after_normalize 1037 / after_merge 1037; final status partially_repaired tris=1600004
boolean Exact owl_sub5 (sphere r4 @ -52.7,-13.8,12):
  wall=5.153s/7.218s tris=1600970 verts=800365 volume=4110.054467
  result strict=true boundary=0 nm=0 deg=0 shells=5 inverted=1
  kernel self_intersecting=true inspect_time=2.452s
  geom pairs=1055 (5.477s)
  compare owlbear_repaired vs result: 1055/1055 matched, only_A=0, only_B=0
boolean Exact owl_sub2 (box20 @ -52.7,-13.8,5):
  raw kernel: wall=4.513s tris=675366 boundary=12 nm_verts=12 deg=4 strict=false;
              kernel self_int=true; geom pairs ≥20 (capped)
  saved output owl_sub2_out.stl: tris=675358 strict=true, kernel true, 312 pairs
  compare input vs owl_sub2_out: matched=312, only_A=743, only_B=0
saved owl_sub_out.stl: tris=1570992 strict=true shells=6, kernel true, geom ≥200 pairs capped
cleanup owl_sub5 exact: rounds=1 elapsed=3.288s wall=3.811s watertight=true tris=1600970
  volume 4110.054481 -> 4646.048481 (+535.994 = 2*267.997); kernel self_int=true; pairs 1055
cleanup dragon_repaired: rounds=1 elapsed=0.751s wall=0.983s; pairs 1401; kernel true
cleanup owl_sub5 robust: rounds=3 elapsed=16.467s wall=16.896s; volume -> 4646.048
  kernel self_int=true; geom pairs capped 100
```
Robust:
```
dragon merge_far Robust+Positive: wall 7.6–8.9s tris=500130 vol=353040.311272
  result boundary=11 nmv=11 deg=5 shells=17 inverted=15 strict=false; kernel self_int=false; 0 pairs
  + cleanup 2.256s: tris=500122 boundary=0 deg=0 shells=17 inverted=7 strict=true vol=353041.176708; 0 pairs
dragon subt box30 Robust: wall 7.181s tris=488544 boundary=4 deg=2 shells=18 vol=332676.373080
  + cleanup 4.142s: tris=488542 boundary=0 shells=18 inverted=4 strict=true vol=332677.239154; 0 pairs
dragon merge_far Robust+Nonzero: wall 6.243s tris=500148 boundary=11 shells=20 vol=353040.312160; 0 pairs
owl_sub5 Robust: wall 17.734–23.291s tris=1603300 vol=4110.054141; boundary=319 nmv=311 deg=179
  shells=6 inverted=2 strict=false; kernel self_int=false; 0 pairs
owl_sub5 Robust+cleanup: cleanup 16.9s -> strict but volume 4646.048133, kernel self_int=true, ≥100 pairs
```
Simplify:
```
dragon 0.001: 0.480s tris=500038 pairs=1393 vol=352046.584808
dragon 0.01 : 0.532s tris=499234 pairs=1385 vol=352044.828663
dragon 0.05 : 0.558s tris=306002 pairs=1248 vol=351871.526475
dragon 0.2  : 0.525s tris=79844  pairs=733  vol=350401.132909
owl_sub5 0.001: 2.194s tris=1599294 pairs=758
owl_sub5 0.01 : 2.463s tris=542978  pairs=452
owl_sub5 0.05 : 2.530s tris=148774  pairs=1347
(all kernel has_self_intersections=true)
```

### A.5 Seed/core commands
```
sha256sum dragon_repaired.stl -> b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0
sha256sum owlbear_repaired.stl -> b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf
sha256sum dragon_head_1.stl -> 16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253
sha256sum Owlbear_Cub_01_32mm.stl -> 36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df
```

---

## Appendix B — Key code citations (baseline `f8c042b`)

- `crates/ops/src/booleans.rs:32–43` check_solid; `:49–80` finish; `:57–66` cleanup-only-when-
  not-strict; `:72–78` inspect/self-intersect rejection + `cleaned_applied` bypass; `:83–127`
  nary_boolean; `:126` finish call.
- `crates/ops/src/cut.rs:50–68` (`:61` finish).
- `crates/ops/src/hollow.rs:125–126, 244–245, 250–254, 290–292`; `crates/ops/src/emboss.rs:730–732,
  780–787` (inherited-flag precedent).
- `crates/kernel/src/lib.rs:87–98` import; `:122–141` boolean/boolean_with_volume; `:151–166`
  union_all; `:170–178` simplify; `:181–189` inspect; `:257–263` KernelInspect.
- `crates/geom/src/diagnose.rs:14–15` limits; `:36–37` self-intersection fields; `:63–71`
  strict_watertight; `:177–181` skip gate; `:183` diagnostic watertight.
- `crates/geom/src/intersect.rs:178–190` tri_tri_intersect; `:192–282` find_intersecting_pairs
  (BVH); `:284–286` count_self_intersections.
- `crates/repair/src/lib.rs:112–126` ReportIssue; `:134–149` ReportResult; `:150–189`
  ReportNote/RepairReport; `:257,270,2224` overlap_merge_max_tris; `:322–340`
  cleanup_boolean_output; `:998–1008` overlap_relevant; `:1278–1340` self-intersections issue;
  `:2218–2321` merge_overlapping_shells; `:467–...` report_result_sentence (kernel rejected/zero
  residue logic); `crates/repair/src/topology.rs:133–139` polled skip; `crates/repair/src/deep.rs:131–148,
  518–520, 562–566, 605–645` residual/patch/thin-wall/deep loop/kernel.
- `crates/scene/src/engine.rs:157–166` Outcome/extra_lines; `:183–202` ExecError; `:2001–2160`
  exec_boolean (`:2028–2064` auto repair, `:2066` nary_boolean, `:2146–2156` success/extra_lines).
- `crates/app/src/lib.rs:2028–2035` selected_solid_names; `:2051+` run_command; `:2078–2165`
  map_engine_error (`:2137–2145` Boolean collapse); `:2935–2964` act_combine; `:2954–2960`
  >20k async; `:2966–2968` start_async_boolean; `:2976+` worker; error mapping via
  `map_engine_error`.
- `crates/cli/src/main.rs:1070–1356` cmd_combine (repair inputs `1137–1190`, block `1197–1237`,
  direct kernel `1258`, generic fail `1259–1272`, cleanup `1274–1291`, strict reread `1292–1307`,
  success line `1326–1328`, JSON `1359–1425`); `:1572–1652` cmd_run; `crates/scene/src/script.rs:1536–1598`
  run report (`extra_lines` `1557–1558`; error record `1577–1578`).
- Manifold-rust 0.19.10: `src/types.rs:207–254` engines/default Exact; `src/manifold_boolean.rs:97–106`
  boolean→default engine; `src/boolean3.rs:603–654` Auto dispatch → Robust; `src/manifold_meshgl.rs:79–82`
  from_mesh_gl_robust; `src/manifold_robust.rs:39–42` has_self_intersections; `src/robust/soup.rs:223–245`
  scan; `src/manifold.rs:196–224` simplify.
- UX contract: `docs/phase3-fix9/UX_DELTA.md` §1 (note), §2 (failure table), §4 (D-F9-4 branches),
  §7 checks 77–82; `docs/phase3/ux.md:602–607`; `docs/phase3-fix9/RULINGS.md` D-F9-6…10.
