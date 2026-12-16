# Phase 0 benchmark — run 2 (current; supersedes run 1)

**Date:** 2026-12-16 (UTC)
**Machine:** CachyOS Linux 7.3.8-1-cachyos, x86_64, Intel Core i7-8700K @ 3.70 GHz
(6 cores / 12 threads), 15.33 GiB RAM, rustc 1.100.1
**JSON:** `docs/benchmarks/phase0-run2.json` (schema `fettle.bench-report/1`)
**Verdict:** PASS — all four Phase 0 gate criteria pass.
**Supersedes:** `docs/benchmarks/phase0-run1.md` / `.json` (see that file's header
for the known run-1 defects this run fixes).

## Exact command run

```sh
cargo build --release --workspace
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 \
    --json docs/benchmarks/phase0-run2.json
```

The command ran in ~87 s wall clock (dominated by the ~5M perf bucket: 1
warm-up + 5 timed end-to-end STL read+repair+write repetitions). Human output
went to stdout; `[perf] ...` progress went to stderr; exit code 0.

Before the benchmark, the Round 3 verification gates were run:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo xtask layers
```

All green (details in EVIDENCE of the reply).

## Scoring rules applied (coordinator rulings)

- **D3 denominator:** Gate 1 is computed on the **310 generated defect cases
  only**. The 200 real Thingi10K models are reported separately as an INFO line
  and never enter the G1 ratio. Pair inputs are only scored in G3.
- **D5 exported artifact:** every repaired mesh is written to binary STL,
  re-read, and scored with the strict watertight definition: 0 boundary edges,
  0 non-manifold edges, 0 non-manifold vertices, 0 orientation-inconsistent
  edges, 0 degenerate triangles, positive signed volume, and volume error ≤1%
  versus manifest ground truth. (A repaired file is watertight only if this
  holds for the exported artifact.)
- **D6 bowtie durability:** each extra bowtie fan is separated by a small
  inward geometric offset (`1e-4 × bbox diagonal`, above the weld tolerance)
  so STL re-welding cannot re-merge the fans. The repair report and the bench
  score are reconciled against the re-read artifact: no "Repaired" claim while
  the exported STL still has a defect. Regression tests cover inner-memory strict
  watertightness and the repair → write STL → read → strict-check round trip.
- **D7 perf protocol:** end-to-end STL read + repair + STL write, external
  wall-clock timing, single-threaded (`jobs=1`), 1 warm-up + 5 timed reps,
  median reported, ~1M mesh within 900k–1.1M triangles (1,002,252) and ~5M
  (4,992,300) on deterministic subdivided grid cubes. Hardware recorded in
  JSON.

## Corpus composition

| Component | Count | Notes |
|---|---:|---|
| Generated defect cases | 310 | 14 classes + 10 mixed multi-defect cases; deterministic seed `0x0F3E77D12026C0DE`; analytic ground-truth volumes |
| Generated clean controls | 30 | binary/ASCII STL + OBJ |
| Real Thingi10K models | 200 | query `is solid`, 24–60,000 faces, 145.9 MB, 1,296,866 faces, all 200 with provenance + license |
| Multi-model pairs | 30 | 20 pre-broken, 10 clean; analytic merge/subtract volumes |
| Total repair-bench files | 540 | 310 + 30 + 200 |

## Gate results

| Gate | Measured | Threshold | Result |
|---|---|---|---|
| **G1 Repair** — generated defect cases (strict exported artifact) | **310/310 (100.0%)** | ≥90% | **PASS** |
| G1 — volume error ≤1% vs ground truth | 310/310 (100.0%) | ≥90% of GT cases | **PASS** |
| G1 — real Thingi10K models (INFO only, not in G1) | 199/200 (99.5%) | informational | INFO |
| **G2 Perf** — end-to-end median @ ~1M tris | **1644.0 ms** (1,002,252 tris; 5 reps + 1 warm-up) | ≤5000 ms | **PASS** |
| **G2 Perf** — end-to-end median @ ~5M tris | **8989.5 ms** (4,992,300 tris; 5 reps + 1 warm-up) | ≤30000 ms | **PASS** |
| G2 — ~100k tris | 131.9 ms (99,372 tris) | ≤5000 ms (PLAN 100k bucket) | PASS |
| **G3 Booleans** — Merge (union) | **30/30 (100.0%)** | ≥80% | **PASS** |
| **G3 Booleans** — Subtract | **30/30 (100.0%)** | ≥80% | **PASS** |
| G3 — both operations valid on the same pair | 30/30 (100.0%) | — | |
| **G4 Honesty** — controls unchanged | **30/30 (100.0%)** | 100% | **PASS** |
| **G4 Honesty** — injected defects detected pre-repair | **310/310 (100.0%)** | ≥95% | **PASS** |
| **G4 Honesty** — wrong-unit-scale negative controls flagged (not rescaled) | **5/5 (100.0%)** | 100% | **PASS** |

Gate 4 controls are checked on the exported artifact: no geometry-changing
actions, same triangle count, strict watertight, kernel-valid, volume within
1e-4 relative of input.

## Per-defect-class success (generated, primary class; exported artifact)

| Class | Files | Pass (watertight + vol ≤1%) | p50 ms |
|---|---:|---:|---:|
| deleted_faces | 44 | 44/44 (100.0%) | 0.39 |
| zero_area | 20 | 20/20 (100.0%) | 0.27 |
| duplicate_shell | 27 | 27/27 (100.0%) | 0.06 |
| flipped_face | 27 | 27/27 (100.0%) | 0.04 |
| flipped_shell | 25 | 25/25 (100.0%) | 0.24 |
| self_intersecting | 25 | 25/25 (100.0%) | 0.29 |
| non_manifold_edge | 25 | 25/25 (100.0%) | 0.29 |
| bowtie_vertex | 20 | 20/20 (100.0%) | 0.09 |
| extreme_scale | 20 | 20/20 (100.0%) | 0.03 |
| wrong_winding | 22 | 22/22 (100.0%) | 0.04 |
| disconnected_components | 20 | 20/20 (100.0%) | 0.83 |
| loose_vertices (OBJ) | 15 | 15/15 (100.0%) | 0.68 |
| ascii_precision | 15 | 15/15 (100.0%) | 2.27 |
| wrong_unit_scale | 5 | 5/5 (100.0%) | 0.02 |

Pre-repair detection is 100.0% for every class (see
`repair.detection_by_class` in `phase0-run2.json`).

**Bowtie fix evidence:** the 20 generated `bowtie_vertex_*` cases now pass the
strict exported-artifact check (max volume error 0.0104% from the small
separating offset, well under 1%). Spot-checked with the independent checker
`tools/verify/check_mesh.py` on `repairedump` outputs: `bowtie_vertex_001`,
`real/39925`, and `real/40892` all report `watertight: true,
non_manifold_vertices: 0` after STL round-trip (before this fix, 39925 had 4
and 40892 had 1 non-manifold vertex). Full independent re-verification is the
tester's Round 4 task.

Corpus repair latency (all 540 files, per-file repair call): p50 1.22 ms,
p95 144.37 ms.

## Performance details (G2, D7)

Measured by `fettle-bench perf` inside the `all` run: deterministic subdivided
grid cubes (10 mm cube, 6 faces × N×N quads), written to a binary STL once,
then for each rep: wall-clock `Instant` around (read STL from disk → repair →
write repaired binary STL to disk). Single-threaded; 1 warm-up excluded from
stats; 5 timed reps; p50 = median, p95 = nearest-rank over the 5 timed reps.

| Bucket | Triangles | Input STL | Warm-up ms | Median ms | p95 ms | Min/Max ms | Threshold | Pass |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| ~100k | 99,372 | 5.0 MB | 122.0 | 131.9 | 147.8 | 128.6 / 147.8 | 5,000 | PASS |
| ~1M | 1,002,252 | 50.1 MB | 1652.1 | 1644.0 | 1686.5 | 1587.6 / 1686.5 | 5,000 | PASS |
| ~5M | 4,992,300 | 249.6 MB | 9008.6 | 8989.5 | 9157.2 | 8716.8 / 9157.2 | 30,000 | PASS |

Last-rep breakdown (read / repair / write): 1M 49.6 / 1533.7 / 60.7 ms; 5M
369.4 / 8204.5 / 306.8 ms. All outputs were strictly watertight after the STL
round-trip (`strict_watertight_after: true`), kernel-valid, with 0.0% volume
error vs the 1000 mm³ source cube. Repair time includes pre/post diagnostics
and manifold-rust validation.

Note: while validating the D7 protocol we found a hash-clustering pathology in
the vertex welder on f32-rounded STL coordinates (22.7 s vs 0.6 s at 5M
triangles). It is fixed by adding a SplitMix64 finalizer to the coordinate
hasher; that fix is part of this run.

## Booleans (G3)

30 axis-aligned box pairs (20 pre-broken with deleted faces, flipped faces or
shells, duplicate shells, non-manifold fins, wrong winding; 10 clean). Both
meshes are repaired, then Merge (union) and Subtract are executed through
`fettle-kernel`. Each boolean output is exported to binary STL, re-read, and
checked with the strict watertight definition plus kernel re-import and
analytic expected volume (±1%).

- Merge: 30/30 (100.0%)
- Subtract: 30/30 (100.0%)
- Both valid on the same pair: 30/30 (100.0%)

## Failing files

1. `corpus/real/37825.stl` (Thingi10K file 37825, "Minecraft Creeper" by
   kyle170, CC-BY-SA, 162 faces): exported STL still has 1 non-manifold edge
   after fin removal + hole fill. The repaired mesh is kernel-importable but
   fails the strict watertight definition; the report honestly says
   `Could not repair — 1 found, 0 fixed, 1 remaining. Mesh is NOT watertight.`
   This is the only failing file in the 540-file run.

No generated defect case, control, or pair failed.

## Repair-report / CLI changes validated this round

- `fettle-bench report <file>`: human `Found` / `Fixed` / `Could not fix` /
  `Left unchanged` / `Flagged` + single `Result` line; `--json` outputs
  `fettle.repair-report/1` (`schema`, `input`, `result`, `issues` with
  `category`, `severity`, `count`, `outcome`, `found`, `fixed`, `detail`,
  `issues_found`/`issues_fixed`/`issues_remaining`). Verified: bowtie case →
  `Repaired`; clean control → `Already clean — 0 issues found`; wrong-unit →
  `Flagged` (no rescale); real 37825 → `Could not repair`; trailing-bytes STL
  → accepted with `Warning: binary STL has N trailing byte(s)...`; zero-triangle
  input → clear error (exit 2).
- `--help`/`-h` works for the binary and each subcommand (exit 0); no args
  prints usage to stderr (exit 2); unknown subcommand/args print usage (exit 2).
- Human output: failing files grouped worst-category-first with `[category]`,
  plain-language reason, specific next action and `(K shown of M)` counts;
  latency table has per-bucket p50/p95 for 100k/1M/5M plus corpus row; empty
  denominators render `N/A`; single title for `repair`; G2 lines state rep
  count and warm-up.
- Diagnostics vocabulary aligned with the independent checker: `shells` and
  `inverted_shells` now use vertex-connected components (bowtie-touching
  shells count as 1).

## Known gaps / notes

- `corpus/real/37825.stl` non-manifold edge resolution remains unfixed (1 of
  200 real models; honest failure).
- Bowtie repair deforms one fan corner by ~1e-4 × bbox diagonal; the volume
  change is small (≤0.011% on the corpus) and keeps the split durable through
  STL export.
- Hole filling is planar constrained Delaunay (spade) without Liepa interior
  refinement; self-intersection diagnostics are skipped above 50k triangles;
  overlapping-shell union merge is bounded to 500k triangles.
- 3MF/PLY remain Phase 1 scope; no parser fuzzing yet.
- Thingi10K real corpus is gitignored; the mirror had 54 unavailable files
  among 280 candidates, so the exact retained set depends on mirror
  availability (hash recorded in `corpus/real/manifest.json`).
- The committed JSON's `commit` field is `1e4af52` (the last commit before
  these Round 3 fixes were committed); the code is in the commits that add this
  file.
