# Fettle

**Repair. Reshape. Print.**

Fettle is an open-source, cross-platform tool for fixing, combining, and making
small edits to 3D-printable models. Scope and decisions live in `BRIEF.md`;
the plan lives in `PLAN.md`.

## Status

- **Phase 0** (feasibility) — PASS; see `docs/phase0/PHASE0_REPORT.md`.
- **Phase 1** (core foundation, in verification) — 4 formats, headless `fettle`
  CLI, wall-thickness + simplify, fuzz targets, CI bench regression gate; see
  `docs/benchmarks/phase1-run1.md`.

## Workspace crates

- `crates/geom` — vectors/matrices, indexed mesh, AABB, welding, topology and
  defect diagnostics (boundary/non-manifold edges, vertex-connected shells,
  bowtie vertices, self-intersections), strict-watertight helper.
- `crates/io` — STL (binary + ASCII), OBJ, **PLY** (ASCII + binary LE/BE, RGB
  colours, polygons), and **3MF** (OPC zip + XML; namespace-tolerant geometry
  and colours via basematerials/colorgroup; multiple build items with 12-value
  transforms; components; model units; production-extension `p:path` external
  model parts; ignores metadata/thumbnails; never extracts to disk). Hostile
  guards: zip entry count, per-entry/total uncompressed size (declared + actual
  via bounded reads), XML size, vertex/triangle counts, component depth/cycles,
  path-traversal rejection. Binary STL trailing bytes accepted with a warning.
- `crates/kernel` — the only crate that depends on `manifold-rust`; mesh ↔
  `Manifold` conversion, union/difference/intersection, simplify, validity.
- `crates/repair` — repair pipeline (weld, degenerate/duplicate removal,
  non-manifold fin removal + diagonal-safe hole fill, orientation, spade CDT
  hole fill, durable bowtie split, overlapping-shell merge), plain-language
  `fettle.repair-report/1` report, advisory **wall-thickness** check
  (parry3d-f64 BVH raycasts, default 0.8 mm, never blocking), and **simplify**
  (manifold collapse with ≤1% volume guard).
- `crates/cli` — the headless **`fettle`** binary (`repair`, `combine`,
  `convert`); human output per `docs/phase0/ux.md` + `docs/phase1/ux.md`,
  `--json` reports, `--help`/`-h`/`--version`, exit codes 0/1/2.
- `crates/bench` — `fettle-bench`: repair benchmark scored on exported STL
  artifacts, pair booleans, end-to-end 100k/1M/2M/5M perf, `report`,
  `roundtrip`, and `e2e` (P1-B CLI pipeline).
- `crates/corpusgen` — deterministic synthetic defect corpus generator
  (`fettle-corpusgen`, wrapped by `scripts/gen-defects.sh`).
- `xtask` — `cargo xtask layers` build check.
- `fuzz/` — cargo-fuzz targets for STL, OBJ, PLY, 3MF parsers.

## Build and test

Requires a Rust toolchain (edition 2024, stable).

```sh
cargo build --release --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo xtask layers
```

## fettle CLI

```sh
# Repair and report; without -o prints the report only and writes nothing
./target/release/fettle repair broken.stl -o fixed.stl --json report.json
./target/release/fettle repair part.3mf -o out.3mf --thickness 1.2 --simplify 0.4
# Boolean: --op subtract computes a − b (b cut out of a)
./target/release/fettle combine body.stl hole.stl --op subtract -o cut.stl
./target/release/fettle combine a.stl b.stl --op merge -o merged.stl --json combine.json
./target/release/fettle combine a.stl b.stl --op intersect -o common.stl
# Format conversion (colours preserved for 3MF/PLY targets)
./target/release/fettle convert model.stl -o model.3mf
./target/release/fettle --version        # fettle 0.1.0
./target/release/fettle repair --help
```

- Formats come from the extension (case-insensitive): `.stl`, `.obj`, `.ply`,
  `.3mf`; unknown extension is a clear exit-2 error naming the file and the
  supported formats.
- Human report uses `Found` / `Fixed` / `Could not fix` / `Left unchanged` /
  `Flagged` + one `Result` line; `thin_walls` is advisory (`warning`,
  `unchanged`, not counted in `issues_remaining`). `--simplify` accepts a
  decimal in (0,1) (keep fraction) or an integer ≥1 (target triangles); a result
  that fails strict watertight or ≤1% volume change is discarded and the
  repaired mesh kept (exit 1).
- `--json` writes `fettle.repair-report/1` (repair/combine; includes `command`,
  `combine`, `simplify` and `notes` fields) or `fettle.convert-report/1`
  (convert). `combine` refuses inputs with remaining issues (`Combine blocked`)
  and failed booleans (`Combine failed`) without writing output, exit 1.
- Exit codes: `0` clean/fully repaired/checked or combine/convert succeeded;
  `1` remaining issues, combine blocked/failed, or simplify rejected; `2`
  usage/IO/parse error (nothing written).
- Streams: human reports, `Note: ...` lines (3MF build items merged, colours
  imported, production metadata ignored, incomplete package tolerated) and
  `Result:` lines go to **stdout**; progress (`[repair] ...`, `[combine] ...`,
  `[convert] ...`) and warnings (`warning: ...`, e.g. binary STL trailing bytes
  or colours dropped) go to **stderr**.
- `--json` works with or without `-o`, and is still written on failure paths
  (remaining issues, simplify rejected, combine blocked/failed) so scripts can
  inspect the report; `fettle.repair-report/1` now includes `result.warnings`
  (D9: advisory `unchanged` entries such as `thin_walls` and disconnected
  pieces are counted as warnings, excluded from `issues_found`/`issues_fixed`/
  `issues_remaining`; `issues_found = fixed + partial + unfixed + flagged`).
- Outcomes: `clean` (already clean), `repaired`, `checked` (advisory-only
  warnings, e.g. thin walls or disconnected pieces — `Result: Checked — 1
  warning, 0 issues to fix. Mesh is watertight.`), `flagged` (wrong unit
  scale), `partially_repaired`, `could_not_repair`. A file with remaining
  issues prints `Mesh is watertight but not cleanly printable.` when the
  exported artifact is strict-watertight (e.g. residual self-intersection) and
  `Mesh is NOT watertight.` only when it is not.
- `fettle repair -o` writes geometry only and does **not** carry 3MF/PLY
  colours through repair (geometry is re-indexed); only `fettle convert`
  preserves colours (3MF/PLY targets; STL/OBJ drop them with a warning).
- Human volume-change in `Reduced:` / `Result:` lines is rounded to 1 decimal
  place; JSON `volume_change_pct` has 2 decimals.
- Example report (`fettle repair part.stl`, no `-o`):

  ```text
  Found 1 open hole (blocking) — the mesh is not closed; it cannot be sliced as one solid.
  Fixed: filled 1 open hole (2 triangles).
  Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.
  Output: not written (pass -o <out> to save the repaired mesh).
  ```

## Corpus

`corpus/` is gitignored and reproducible from scripts:

```sh
scripts/fetch-corpus.sh        # ~200 Thingi10K models + provenance (network, ~2 min)
scripts/gen-defects.sh         # 340 cases (310 defects + 30 controls) + 30 pairs, fixed seed
scripts/fetch-3mf-samples.sh   # 10 real Bambu/Prusa/Orca 3MF samples (URLs from docs/phase1/3mf-samples.json)
```

Real 3MF samples are AGPL-3.0 from the slicer repositories and stay in the
gitignored corpus only (provenance in `corpus/3mf-samples/MANIFEST.md`).

## Benchmarks

```sh
cargo build --release --workspace
# Phase 1 full bench: repair + pairs + 100k/1M/2M/5M perf + P1-B e2e (~100 s)
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e \
    --json docs/benchmarks/phase1-run2.json
# IO round-trip over 600 files (540 corpus + 60 pair inputs) + 10 3MF samples
./target/release/fettle-bench roundtrip --corpus corpus --samples corpus/3mf-samples \
    --json docs/benchmarks/phase1-roundtrip-run2.json
```

Other subcommands: `repair --corpus corpus [--jobs N]`, `pairs --manifest ...`,
`perf --reps N`, `report <file> --json <path>`, `e2e --corpus corpus` (P1-B
pipeline), all with `--help`. Human output goes to stdout; JSON only to
`--json`; `[perf]`/`[e2e]` progress goes to stderr.

- **Scoring (D3/D5):** repaired files are scored on the exported binary-STL
  artifact re-read with the strict watertight definition (0 boundary edges,
  0 non-manifold edges, 0 non-manifold vertices, 0 orientation-inconsistent
  edges, 0 degenerate triangles, positive signed volume) plus volume error ≤1%
  vs ground truth. Gate 1 denominator = generated defect cases only (310); real
  Thingi10K models are a separate INFO line.
- **Perf (D7):** end-to-end STL read + repair + write, external wall-clock,
  single-threaded (`--jobs 1`), 1 warm-up + N timed reps (median), deterministic
  subdivided grid cubes at ~100k / ~1M (1,002,252) / ~2M (1,997,568) / ~5M
  (4,992,300) triangles. `fettle-bench perf` times the library repair path
  (no CLI thin-wall/report work); an external `fettle repair` CLI timing is
  ~50% slower because it also runs the default wall-thickness check and full
  report (independent 2M 5346.7 ms vs bench 3549.7 ms on run 1) — both pass
  the gate thresholds.
- **Round-trip denominator:** `fettle-bench roundtrip` rewrites and re-reads
  every generated + control + real corpus file plus both inputs of all 30
  pairs = **600 files** (540 corpus + 60 pair inputs), checking triangle-count
  equality and volume delta ≤1e-4 relative; it also round-trips all 10 real
  3MF samples (triangle count, volume, colours preserved).
- **Reports:** `report <file>` prints the human repair report (`--json` writes
  `fettle.repair-report/1`). A file with remaining issues never prints
  "Repaired"/"watertight" as success; the report is reconciled against the
  exported artifact, including a self-intersection re-check.
- **Baselines:** `docs/benchmarks/phase0-run2.*` (Phase 0) and
  `docs/benchmarks/phase1-run2.*` (Phase 1; supersedes `phase1-run1.*`
  wording/JSON consistency), `phase1-roundtrip-run2.json`,
  `phase1-fuzz-run1.txt`.

## Fuzzing

```sh
# Full smoke: 20,000 libFuzzer execs per target (needs nightly + cargo-fuzz;
# falls back to the deterministic mutation smoke test otherwise)
scripts/fuzz-smoke.sh
cargo test -p fettle-io --test mutation_smoke   # fast deterministic mutation test
```

## CI

`.github/workflows/ci.yml` runs on Ubuntu + Windows: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
`cargo xtask layers`. On Ubuntu it also builds the offline synthetic corpus
(`scripts/gen-defects.sh`), runs `fettle-bench all --jobs 1 --reps 3 --e2e`, and
fails on any gate failure or regression vs `docs/benchmarks/phase0-run2.json`
via `scripts/check-bench-regression.py` (quality counts must not drop; perf
tolerance 2× baseline median or the absolute gate threshold, whichever is more
permissive), and runs the CLI report scan test
(`cargo test -p fettle-cli --test corpus_scan`) over the synthetic corpus.

## License

MIT — see `LICENSE`.
