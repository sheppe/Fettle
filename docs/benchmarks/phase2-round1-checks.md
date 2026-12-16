# Phase 2 — Round 1 engineering checks

**Date:** 2026-12-16 (UTC)
**Base:** Phase 1 PASS at `c559adf` / snapshot `83ea4c8`
**Phase 2 commits (engineer):** `8830d9b` core (WIP emboss), `0bd4d31`
emboss contour normalisation, `dfd6f0a` D2 typography, `e5fa543` tests/golden/
fuzz, plus the final Round 1 checks/docs commit.

## Build, format, lint, layers, tests

| Check | Result |
|---|---|
| `cargo fmt --all --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (0 warnings) |
| `cargo test --workspace` | PASS — 66 tests, 0 failed |
| `cargo xtask layers` | PASS — 10 core crates checked, no UI dependencies (`fettle-bench, fettle-cli, fettle-corpusgen, fettle-geom, fettle-io, fettle-kernel, fettle-ops, fettle-repair, fettle-scene, xtask`) |

Test breakdown: cli 13 (pipeline 11, corpus_scan 1, phase2_workflow 1),
geom 4, io 14 (lib 13, mutation smoke 1), kernel 3, ops 10 (ops_basic 5,
golden 1 covering 22 cases, proptest 4), repair 13, scene 6 (project 4,
proptest 2), xtask 3.

## Emboss (P2-D) — fixed glyph contour normalisation

DejaVuSans glyph `t` (and therefore `Fettle`) decomposes into touching contour
components; the original fill tessellation produced T-junction/pinch geometry
that made the embossed boolean self-intersect. Fix: lyon fill → clipper2
`union_subjects_d` (NonZero, 5-decimal precision) yielding clean non-overlapping
polygons with holes preserved → re-tessellation with tiny deterministic vertex
jitter to break collinear sweep degeneracies → pinch fan splitting → extrusion
→ kernel boolean. Both raised and engraved now pass on a 40 × 20 × 5 mm plate
(DejaVuSans, size 10 mm, depth 1 mm), strict watertight, 0 self-intersections:

| Case | Exported volume | Testplan expected | Delta |
|---|---:|---:|---:|
| raised `A8O` | 4,053.236 mm³ | 4,053.28 mm³ | −0.001% |
| engraved `Fettle` | 3,935.506 mm³ | 3,935.50 mm³ | +0.0002% |

`check_mesh.py`: watertight True, 0 non-manifold vertices for both.

## Golden-mesh cases (`crates/ops/tests/golden/`, 22 files)

Each JSON stores triangles, vertices, volume, bbox and a deterministic FNV-1a
mesh hash; the tolerance test compares counts exactly, digest equal, volume
within 1e-4 relative and bbox within 1e-3 mm.

| Case | Tris | Verts | Volume mm³ |
|---|---:|---:|---:|
| `box_20` | 12 | 8 | 8,000.0 |
| `wedge_20` | 8 | 6 | 2,000.0 |
| `cylinder_32` | 124 | 64 | 785.297 |
| `cone_32` | 62 | 33 | 261.766 |
| `sphere_32x16` | 960 | 482 | 523.432 |
| `torus_32x16` | 1,024 | 512 | 1,775.401 |
| `transform_move` / `transform_rotate` | 12 | 8 | 8,000.0 |
| `transform_scale` (2,3,0.5) | 12 | 8 | 24,000.0 |
| `boolean_merge3` | 28 | 16 | 8,036.0 |
| `boolean_subtract3` | 48 | 26 | 6,895.0 |
| `boolean_intersect3` | 12 | 8 | 75.0 |
| `cut_top` / `cut_bottom` | 12 | 8 | 4,000.0 |
| `cut_oblique_top` | 16 | 10 | 4,000.0 |
| `hollow_offset_box20` (method offset) | 24 | 16 | 3,904.0 |
| `hollow_sdf_box20` (method sdf_fallback) | 25,320 | 12,664 | 3,905.574 |
| `emboss_raised_a8o` | 1,232 | 618 | 4,053.236 |
| `emboss_engraved_fettle` | 1,128 | 566 | 3,935.506 |
| `settle_rotated_box` | 12 | 8 | 6,000.0 |
| `relief_quad_8x8` | 252 | 128 | 978.503 |
| `simplify_icosphere` (5,120 → 2,240 tris) | 2,240 | 1,122 | 4,161.467 |

`cargo test -p fettle-ops --test golden` → `golden: checked 22/22 cases`.

## Full workflow integration test (P2-F)

`crates/cli/tests/phase2_workflow.rs` (`cargo test -p fettle-cli --test
phase2_workflow`): two broken boxes → import → repair both (`Repaired "body" —
1 found, 1 fixed, 0 remaining`, `Repaired "cap"`) → boolean merge → add
cylinder + boolean subtract → emboss `A8O` raised → cut top at z = 10 →
set colour `#C0392B` → export STL + 3MF + save `.fettle`. Result line excerpt:
`Cut: keep top at z = 10 mm — "body" → "body top" (1,086 tris, 3,887.7 mm³).`
Exported STL/3MF are strict watertight (1,086 tris, volume 3,887.7 mm³; 3MF
carries `#C0392B`). Running the script twice with different `-o` folders
produced byte-identical `final.stl`, `final.3mf` and `model.fettle`. A rollback
script undoes all 10 undoable commands (`Undo: Set colour.` … `Undo: Import.`),
saves an empty 0-object `.fettle`, redoes all 10 (`Redo: Import.` … `Redo: Set
colour.`) and re-exports `final_redo.stl` byte-identical to `final.stl`.

## Properties (`proptest`) and project tests

- `crates/ops/tests/proptest_ops.rs` (4 props, 48 cases each): transform
  compose/inverse round-trip (`p`, identity, det = sx·sy·sz), volume scale =
  |det S|, grid snap idempotence/exact landing/monotone delta, vertex + centre
  snap landing exactly and idempotent.
- `crates/scene/tests/proptest_scene.rs` (2 props, 36 cases): random command
  sequences — undo-all returns to the initial scene digest, redo-all equals the
  final digest, partial undo k equals the checkpoint after N−k successful
  commands, empty undo/redo are no-ops, a new command after undo clears redo;
  failing commands leave scene + undo stack unchanged.
- `crates/scene/tests/project.rs` (4 tests): digest/bit-identical round-trip of
  a 3-object nested-group scene with colours/transforms/selection/counters,
  byte-identical save twice, save/load file round-trip, newer (v2) / older (v0)
  exact messages, hostile inputs (empty, bad magic, truncated JSON, non-UTF8,
  missing payload, absurd declared length, trailing bytes, absurd vertex
  count) all clean errors.

## `.fettle` fuzz target

`fuzz/fuzz_targets/fuzz_fettle.rs` calls `decode_scene` on arbitrary bytes.
`cargo +nightly fuzz run fuzz_fettle -- -runs=20000 -max_total_time=60` →
`Done 20000 runs`, `number_of_executed_units: 20000`, 0 crashes (log:
`docs/benchmarks/phase2-fuzz-fettle-run1.txt`). `scripts/fuzz-smoke.sh` now
includes `fuzz_fettle` with a minimal valid `.fettle` seed.

## Phase 1 regression at Phase 2 working tree

Fresh offline run (`scripts/gen-defects.sh`; `cargo build --release
--workspace`; `fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e --json
/tmp/ci-bench-p2.json`; commit field `e5fa543`):

| Gate | Measured | Threshold | Result |
|---|---|---|---|
| G1 repair strict (generated) | 310/310 (100.0%) | ≥90% | PASS |
| G1 volume ≤1% | 310/310 (100.0%) | ≥90% | PASS |
| G1 real Thingi10K (INFO) | 200/200 (100.0%) | informational | INFO |
| G2 p50 1M / 2M / 5M | 1,938.2 ms / 3,935.9 ms / 10,795.8 ms | ≤5,000 / ≤10,000 / ≤30,000 ms | PASS |
| G3 merge / subtract | 30/30 / 30/30 | ≥80% | PASS |
| G4 controls / detection / wrong unit | 30/30 / 310/310 / 5/5 | 100% / ≥95% / 100% | PASS |
| P1-B end-to-end CLI pipeline | 310/310 (100.0%) | ≥90% | PASS |
| `check-bench-regression.py` vs `phase0-run2.json` | `RESULT: PASS` | — | PASS |
| `fettle-bench roundtrip` | 600/600 corpus + 10/10 3MF samples | 100% | PASS |

Quick 3MF round-trip spot check is covered by the roundtrip run (all 10 real
samples: triangles equal, volume ≤1e-4, colours preserved).

## Notes / known limits

- D2 typography applied to `fettle run` result lines, framing and help
  (`—`, `×`, `→`, `−`, `mm³`, `–` ranges).
- `fettle repair/combine/convert` Phase 1 output unchanged.
- Emboss contour normalisation adds a clipper2-rust 2.0.2 dependency to
  `fettle-ops` (already in the lock file as a lyon transitive dependency).
- SDF hollow fallback is intentionally limited to meshes ≤ 6,000 triangles and
  uses a resolution scaled to the bounding box; the golden test takes ~16 s in
  debug.
- The full workflow test synthesises its two broken STL models (self-contained
  in CI); the tester's corpus-based workflow fixtures run against the same
  `fettle run` schema.


## Round 3 fix round (D8–D13, UX check 10 + P2 nits)

Changes:

- **D8 — hollow rejects "no cavity"** (`crates/ops/src/hollow.rs`,
  `crates/scene/src/engine.rs`): `hollow_mesh` now rejects a wall thickness
  that cannot leave an inner cavity (an inscribed ball of radius `t` needs
  `2t < min bbox extent`) and requires positive volume reduction from the
  offset/SDF inner shell (`>= 1e-4` relative). `exec_hollow` emits the
  canonical runtime error and leaves the scene unchanged:
  `error: command 2 (hollow): wall thickness 12 mm leaves no cavity in "Box 1". Use a thinner wall.`
  Verified on box 20 mm: `t=2` → offset, 3,904.0 mm³; `t=9.9` → `sdf_fallback`
  (0.2 mm cavity), strict watertight; `t=10/12/15/25` → exit 1, scene unchanged.
- **D9** — emboss `size` remains font em size (README wording aligned; values
  unchanged: raised A8O 4,053.236 mm³, engraved Fettle 3,935.506 mm³).
- **D10 — input path resolution** (`crates/scene/src/script.rs`): relative
  inputs (`import`, `open`, `image`, `font`) resolve script dir first, then
  `-o` dir when given; `save out/scene.fettle` + `open out/scene.fettle` with
  `-o work` now works in one run. Save/export stay under `-o`; `--font-dir` is
  searched after script/`-o` for bare names.
- **D11 — relative paths in result lines**: `Saved scene: 1 object →
  work/out/scene.fettle.`, `Exported "Box 1" → work/out/final.stl (12 tris).`;
  absolute paths are printed only when the script itself used an absolute
  path. JSON `outputs` carries the same relative display paths.
- **Simplify grid32 (residual 2) root cause**: STL readers return triangle
  soup (one vertex per triangle corner), so a fresh `import` stored an
  unindexed mesh that manifold-rust rejected. `exec_import` now runs
  `weld_exact` before storing the scene mesh. The 12,288-triangle 32×32 grid
  cube imports and simplifies (`Simplified "grid" — 12,288 → 12 tris
  (−99.9%), volume change 0.0%.`, strict, volume preserved); regression tests
  in `crates/repair/src/simplify.rs` and `crates/cli/tests/phase2_round3.rs`.
  Simplify failures are also mapped to honest copy (`mesh is not watertight —
  run repair first.` / `the mesh could not be simplified (kernel rejected it).`).
- **Invalid font copy**: `error: command 2 (emboss): cannot read font
  "bad.ttf": not a valid TrueType/OpenType font.` (no parser enum leak).
- **Pluralization**: `1 command` in the header/stopping/done lines (e.g.
  `Script stopped at command 2 of 2 — 1 command run, 1 error.`), `1 object`
  in Open/Saved lines, `1 glyph` in emboss output.
- **JSON `bbox_mm`** rounded to 3 decimals (`38.1`, not
  `38.099999999999994`); transforms stay full precision.
- **Help** aligned to the unindented required block in `docs/phase2/ux.md`;
  `fettle run --help` describes the D10/D11 path rules.

Round 3 verification (HEAD with these changes):

| Check | Result |
|---|---|
| `cargo fmt --all --check` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS (0 warnings) |
| `cargo test --workspace` | PASS — 73 tests, 0 failed (cli 18 incl. round3 5 + workflow 1; geom 4; io 14; kernel 3; ops 11 incl. golden 22 cases + hollow no-cavity; repair 14; scene 6; xtask 3) |
| Golden tests | `golden: checked 22/22 cases` |
| Full workflow CLI test | `phase2_workflow` 1 passed; `phase2_round3` 5 passed |
| `cargo xtask layers` | PASS — 10 core crates, no UI dependencies |
| Fresh offline bench (`fettle-bench all --corpus corpus --jobs 1 --reps 3 --e2e`) | VERDICT PASS: G1 310/310, G2 p50 1M 1,970.2 ms / 2M 3,895.7 ms / 5M 10,473.1 ms, G3 30/30 + 30/30, G4 30/30 + 310/310 + 5/5, P1-B e2e 310/310 |
| `check-bench-regression.py` vs `phase0-run2.json` | `RESULT: PASS` |
| `fettle-bench roundtrip` | 600/600 corpus + 10/10 3MF samples PASS |
