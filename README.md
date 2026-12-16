# Fettle

**Repair. Reshape. Print.**

Fettle is an open-source, cross-platform tool for fixing, combining, and making
small edits to 3D-printable models. Scope and decisions live in `BRIEF.md`;
the plan lives in `PLAN.md`.

## Phase 0 — feasibility

Phase 0 is the go/no-go gate: a reproducible repair corpus, a CLI benchmark,
and a first repair pipeline built on `manifold-rust` and `spade`.

Workspace crates:

- `crates/geom` — vectors/matrices, indexed mesh, AABB, welding, topology and
  defect diagnostics (boundary/non-manifold edges, orientation, shells,
  bowtie vertices, self-intersections).
- `crates/io` — STL (binary + ASCII) read/write and OBJ read/write. 3MF is
  Phase 1 scope.
- `crates/kernel` — the only crate that depends on `manifold-rust`; mesh ↔
  `Manifold` conversion, union/difference/intersection, validity checks.
- `crates/repair` — repair pipeline v1 (weld, degenerate/duplicate removal,
  non-manifold fin removal, orientation, Liepa-style hole fill with a spade
  constrained Delaunay triangulation, bowtie splitting, overlapping-shell
  merge, plain-language report).
- `crates/bench` — `fettle-bench`: corpus repair benchmark, pair booleans,
  large-mesh throughput.
- `crates/corpusgen` — deterministic synthetic defect corpus generator
  (`fettle-corpusgen`, wrapped by `scripts/gen-defects.sh`).
- `xtask` — `cargo xtask layers` build check.

## Build and test

Requires a Rust toolchain (edition 2024, stable).

```sh
cargo build --release
cargo test
cargo xtask layers
```

## Corpus

`corpus/` is gitignored and reproducible from scripts:

```sh
scripts/fetch-corpus.sh        # ~200 Thingi10K models + provenance in corpus/MANIFEST.md
scripts/gen-defects.sh         # 300+ generated defect cases + controls + pairs
```

## Benchmark

```sh
cargo run --release -p fettle-bench -- all --corpus corpus --json docs/benchmarks/phase0-run1.json
```

Individual subcommands: `repair --corpus corpus [--jobs N] [--json path]`,
`pairs --manifest corpus/generated/pairs.json [--json path]`, and
`perf [--json path]`.

## License

MIT — see `LICENSE`.
