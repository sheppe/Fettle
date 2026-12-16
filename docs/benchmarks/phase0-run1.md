# Phase 0 benchmark — run 1 (SUPERSEDED)

> **SUPERSEDED by `docs/benchmarks/phase0-run2.md` (Round 3 fixes).**
> This file is kept as a historical record only. Known defects in run 1:
> (1) repair results were scored on in-memory indexed meshes, not the exported
> STL — the 20 generated bowtie cases and 2 real models (39925, 40892) failed
> strict watertightness after STL re-import; (2) the G1 headline mixed 200 real
> models into the gate ratio (ruling D3: G1 = generated defects only, real
> separate INFO); (3) perf was measured in-memory with 3 reps, no warm-up and
> 1.31M triangles at ~1M (D7 protocol). Read run 2 for the current numbers:
> generated 310/310 (100.0%), real 199/200 (INFO), 1M median 1644.0 ms /
> 5M median 8989.5 ms end-to-end, Merge/Subtract 30/30, controls 30/30,
> detection 310/310, wrong-scale flagged 5/5.


**Date:** 2026-12-16 (UTC)
**Machine:** Linux x86_64, 12 threads, rustc 1.100.1
**JSON:** `docs/benchmarks/phase0-run1.json` (schema `fettle.bench-report/1`)
**Verdict:** PASS — all four Phase 0 gate criteria pass on this corpus.

> The JSON was captured against the working tree just before the initial git
> commit, so its `commit` field is `"unknown"`. The same code is in the commits
> that add this file.

## Exact commands run

```sh
scripts/fetch-corpus.sh        # 200 real Thingi10K models (200 attempted kept of 280 candidates; 54 mirror 404s)
scripts/gen-defects.sh         # 340 cases (310 defect + 30 controls) + 30 pairs, fixed seed 0x0F3E77D12026C0DE
cargo test --workspace
cargo xtask layers

cargo build --release --workspace
./target/release/fettle-bench all --corpus corpus --jobs 4 --reps 3 \
    --json docs/benchmarks/phase0-run1.json
```

The `all` command internally ran `repair` over the full corpus (clean controls,
generated defects, and real Thingi10K models), `pairs` over
`corpus/generated/pairs.json`, and `perf` over deterministic icospheres at
~100k / ~1M / ~5M triangles, 3 repetitions each.

## Corpus composition

| Component | Count | Notes |
|---|---:|---|
| Generated defect cases | 310 | single-model, deterministic seed, analytic ground-truth volume |
| Generated clean controls | 30 | binary/ASCII STL + OBJ, must pass untouched |
| Real Thingi10K models | 200 | Thingi10K API query `is solid`, 24–60,000 faces, 145.9 MB total, 1,296,866 faces, license recorded per model in `corpus/MANIFEST.md` |
| Multi-model pairs | 30 | 20 pre-broken, 10 clean; analytic merge/subtract volumes |
| Total repair-bench files | 540 | 310 + 30 + 200 |

Real corpus provenance: `corpus/real/manifest.json` and `corpus/MANIFEST.md`
(gitignored, reproducible via `scripts/fetch-corpus.sh`). 280 candidate files
were attempted from the Hugging Face Thingi10K mirror; 54 returned HTTP 404;
the first 200 successful downloads in sorted file-id order were kept.
License mix: CC-BY-SA 118, CC-BY 29, CC-BY-NC-SA 19, Public Domain 14,
GPL 10, CC-BY-NC 9, CC0 1.

## Gate results

| Gate | Measured | Threshold | Result |
|---|---|---|---|
| **G1 Repair** — common corpus watertight + volume ≤1% | **509/510 (99.8%)** | ≥90% | **PASS** |
| G1 — generated defects only | 310/310 (100.0%) | — | |
| G1 — real Thingi10K models only | 199/200 (99.5%) | — | |
| G1 — volume error ≤1% vs ground truth | 310/310 (100.0%) | ≥90% of GT cases | **PASS** |
| **G2 Perf** — median repair @ ~1M tris | **2662.4 ms** (1,310,720 tris) | ≤5000 ms | **PASS** |
| **G2 Perf** — median repair @ ~5M tris | **11237.3 ms** (5,242,880 tris) | ≤30000 ms | **PASS** |
| G2 — ~100k tris | 138.4 ms (81,920 tris) | ≤5000 ms (PLAN 100k bucket) | PASS |
| **G3 Booleans** — merge | **30/30 (100.0%)** | ≥80% | **PASS** |
| **G3 Booleans** — subtract | **30/30 (100.0%)** | ≥80% | **PASS** |
| G3 — both merge and subtract valid on the same pair | 30/30 (100.0%) | — | |
| **G4 Honesty** — controls unchanged | **30/30 (100.0%)** | 100% | **PASS** |
| **G4 Honesty** — injected defects detected pre-repair | **310/310 (100.0%)** | ≥95% | **PASS** |
| **G4 Honesty** — wrong-unit-scale negative controls flagged | **5/5 (100.0%)** | 100% | **PASS** |

### Gate definitions used

- **Watertight after repair** = 0 boundary edges AND 0 non-manifold edges in the
  repaired mesh (`fettle_geom::is_watertight` / `Diagnostics`).
- **G1 per-file pass** = watertight after repair AND (where ground truth exists)
  `|volume_after − ground_truth_volume| / ground_truth_volume ≤ 1%`. Real
  Thingi10K models have no ground-truth volume, so they count as passed when
  watertight after repair. The G1 denominator is the common corpus:
  310 generated defect cases + 200 real models = 510.
- **Strict supplement:** all 310 generated defect repairs were also
  kernel-valid (manifold-rust import `NoError`), had 0 non-manifold vertices and
  0 remaining self-intersections, and matched ground-truth volume.
- **Controls unchanged** = no geometry-changing actions taken, same triangle
  count, watertight, kernel-valid, and volume within 1e-4 relative of input.
- **Defect detection** = pre-repair `Diagnostics` satisfied the manifest's
  expected signature for the injected defect class(es) (e.g. boundary edges ≥1
  for deleted faces, non-manifold vertices ≥1 for bowtie, scale warning for
  extreme/wrong scale).
- **Wrong unit scale** = the 5 `wrong_unit_scale` cases (mm models exported as
  metres, sub-0.05 mm bounding box) produced the unit-scale warning; repair
  flags and does not silently rescale.

## Per-defect-class repair success (generated, primary class)

| Class | Files | Watertight after | Gate pass | p50 ms |
|---|---:|---:|---:|---:|
| deleted_faces | 44 | 44/44 (100.0%) | 44/44 (100.0%) | 0.40 |
| zero_area | 20 | 20/20 (100.0%) | 20/20 (100.0%) | 0.27 |
| duplicate_shell | 27 | 27/27 (100.0%) | 27/27 (100.0%) | 0.06 |
| flipped_face | 27 | 27/27 (100.0%) | 27/27 (100.0%) | 0.05 |
| flipped_shell | 25 | 25/25 (100.0%) | 25/25 (100.0%) | 0.23 |
| self_intersecting | 25 | 25/25 (100.0%) | 25/25 (100.0%) | 0.28 |
| non_manifold_edge | 25 | 25/25 (100.0%) | 25/25 (100.0%) | 0.35 |
| bowtie_vertex | 20 | 20/20 (100.0%) | 20/20 (100.0%) | 0.10 |
| extreme_scale | 20 | 20/20 (100.0%) | 20/20 (100.0%) | 0.04 |
| wrong_winding | 22 | 22/22 (100.0%) | 22/22 (100.0%) | 0.04 |
| disconnected_components | 20 | 20/20 (100.0%) | 20/20 (100.0%) | 1.13 |
| loose_vertices (OBJ) | 15 | 15/15 (100.0%) | 15/15 (100.0%) | 1.05 |
| ascii_precision | 15 | 15/15 (100.0%) | 15/15 (100.0%) | 2.42 |
| wrong_unit_scale | 5 | 5/5 (100.0%) | 5/5 (100.0%) | 0.03 |

Pre-repair detection was 100.0% for every class (per-class counts in
`phase0-run1.json` under `repair.detection_by_class`). Mixed multi-defect cases
(e.g. deleted_faces+flipped_shell, duplicate_shell+zero_area) are included in
the primary-class counts above and also all passed.

Corpus repair latency (all 540 files, per-file repair call): p50 1.51 ms,
p95 154.34 ms.

## Performance details (G2)

Measured by `fettle-bench perf` on deterministically generated icospheres
(radius 10, subdivided 6 / 8 / 9), converted to STL-style triangle soup and
repaired in memory (`repair::repair`, which includes welding, pre/post
diagnostics, repair steps and manifold-rust validation). STL file parsing is
excluded; 3 repetitions per size, median reported.

| Size | Triangles | Median ms | Min ms | Max ms | Threshold ms | Pass |
|---|---:|---:|---:|---:|---:|---|
| ~100k | 81,920 | 138.4 | 133.8 | 147.3 | 5,000 | PASS |
| ~1M | 1,310,720 | 2,662.4 | 2,604.0 | 2,712.4 | 5,000 | PASS |
| ~5M | 5,242,880 | 11,237.3 | 11,160.8 | 11,293.7 | 30,000 | PASS |

All perf outputs were watertight after repair and kernel-valid; volume error
against the source icosphere volume was ≤1% (recorded in JSON).

## Booleans (G3)

30 pairs of axis-aligned boxes with analytic overlap volumes; 20 pairs have
pre-repair defects (deleted faces, flipped shells/faces, duplicate shells,
non-manifold fins, wrong winding) and 10 are clean. Both meshes are repaired
with `repair::repair`, then boolean Merge (union) and Subtract are run through
`fettle-kernel`. A result counts as valid when the kernel returns `NoError`,
the output mesh is watertight (0 boundary, 0 non-manifold edges), has 0
non-manifold vertices, is kernel-importable, has positive volume, and matches
the analytic expected volume within 1%.

- Merge: 30/30 (100.0% valid)
- Subtract: 30/30 (100.0% valid)
- Both operations valid on the same pair: 30/30 (100.0%)

## Failing files

1. `corpus/real/37825.stl` (Thingi10K file 37825, "Minecraft Creeper" by
   kyle170, CC-BY-SA, 162 faces): pre-repair has a non-manifold edge; fin
   removal + hole fill ran but 1 non-manifold edge remains (non-manifold edge
   count after repair = 1). The kernel still imports the repaired mesh as a
   valid solid (volume 30322.46), but by the edge-watertight gate definition
   this file fails. It is the only G1 failure. Real-corpus honest failure.

No generated defect case, control, or pair failed.

## Pass-rate trajectory and known gaps

- The failing real model is one edge case in non-manifold edge resolution
  (removal + refill can recreate a 3-face edge); worth a targeted fix in
  Phase 1.
- Hole filling is planar constrained Delaunay (spade) without Liepa interior
  refinement; fine for small/planar holes, expected to lose detail on large
  curved holes.
- Self-intersection diagnostics are skipped above 50k triangles;
  overlapping-shell union merge is limited to 500k triangles (keeps large
  clean meshes fast).
- 3MF/PLY are Phase 1 scope; Phase 0 IO covers STL binary+ASCII and OBJ.
- Real corpus is a Thingi10K "is solid" sample (200 models) and is gitignored;
  `scripts/fetch-corpus.sh` is deterministic in file-id selection but the
  Hugging Face mirror had 54 unavailable files, so the exact retained set
  depends on mirror availability.
- No parser fuzzing yet (Phase 1); hostile inputs are bounded with basic
  length/count checks only.
- Benchmark JSON was generated before the first git commit, so `commit` reads
  `"unknown"`; a future run can stamp a real hash.
