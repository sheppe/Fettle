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
  defect diagnostics (boundary/non-manifold edges, vertex-connected shells,
  bowtie vertices, self-intersections).
- `crates/io` — STL (binary + ASCII) read/write and OBJ read/write. 3MF is
  Phase 1 scope. Binary STL trailing bytes are accepted with a recorded
  warning.
- `crates/kernel` — the only crate that depends on `manifold-rust`; mesh ↔
  `Manifold` conversion, union/difference/intersection, validity checks.
- `crates/repair` — repair pipeline v1 (weld, degenerate/duplicate removal,
  non-manifold fin removal, orientation, Liepa-style hole fill with a spade
  constrained Delaunay triangulation, durable bowtie splitting with a small
  separating offset so it survives STL export, overlapping-shell merge, and a
  `fettle.repair-report/1` plain-language report).
- `crates/bench` — `fettle-bench`: corpus repair benchmark scored on exported
  STL artifacts, pair booleans, end-to-end throughput, and single-file repair
  reports.
- `crates/corpusgen` — deterministic synthetic defect corpus generator
  (`fettle-corpusgen`, wrapped by `scripts/gen-defects.sh`).
- `xtask` — `cargo xtask layers` build check.

## Build and test

Requires a Rust toolchain (edition 2024, stable).

```sh
cargo build --release
cargo test
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask layers
```

## Corpus

`corpus/` is gitignored and reproducible from scripts:

```sh
scripts/fetch-corpus.sh   # ~200 Thingi10K models + provenance in corpus/MANIFEST.md
                          # needs network; takes ~1–2 min; tolerates mirror 404s
                          # (280 candidates attempted -> 200 kept, 54 failed, ~146 MB)
scripts/gen-defects.sh    # 340 cases (310 defects + 30 controls) + 30 pairs, ~1 s
```

## Benchmark

Build once, then run the release binary (the `cargo run` wrapper hides the real
flags):

```sh
cargo build --release
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 \
    --json docs/benchmarks/phase0-run2.json
```

Expect roughly 90 seconds, dominated by the ~5M-triangle perf bucket (1
warm-up + 5 timed reps of end-to-end STL read + repair + write). Human output
goes to stdout; JSON is written only to `--json`. Progress lines
(`[perf] ...`) go to stderr — they are not errors.

Run 2 (the current results for the D3/D5/D6/D7/D8 fixes): see
`docs/benchmarks/phase0-run2.md` and `phase0-run2.json`. Run 1
(`phase0-run1.md`/`.json`) is superseded: it scored in-memory meshes, mixed
real models into the G1 ratio, and its bowtie split did not survive STL export.

What a PASS verdict looks like (from run 2):

```text
fettle-bench all — corpus corpus — 2026-12-16T18:56:35Z — commit 1e4af52
VERDICT: PASS
GATE CRITERIA
  G1 Repair watertight       PASS  310/310 (100.0%)   threshold >=90%  (generated defect cases only)
     volume error <=1%       PASS  310/310 (100.0%)   ground-truth cases
     real Thingi10K models   INFO  199/200 (99.5%)   (report separately; NOT part of G1)
  G2 Perf p50 @ 1M tris     PASS  1644.0 ms (1002252 tris; 5 reps + 1 warm-up, end-to-end STL read+repair+write)  threshold <= 5000 ms
```

### Subcommands and options

```sh
./target/release/fettle-bench --help            # top-level help (exit 0)
./target/release/fettle-bench repair --help
./target/release/fettle-bench repair --corpus corpus --jobs 4 --json repair.json
./target/release/fettle-bench pairs --manifest corpus/generated/pairs.json --json pairs.json
./target/release/fettle-bench perf --reps 5 --json perf.json
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --json run.json
./target/release/fettle-bench report corpus/generated/cases/deleted_faces_001.stl --json report.json
```

- `--corpus <dir>` — corpus root (`generated/manifest.json`, optional `real/`)
- `--manifest <path>` — pairs manifest JSON
- `--jobs N` — parallel corpus workers for `repair`/`all` (default 1; perf is
  always single-threaded, `jobs=1`)
- `--reps N` — timed perf repetitions after 1 warm-up (default 5)
- `--json <path>` — write machine-readable JSON; stdout stays human-readable
- `--skip-perf` — skip the perf section in `all`
- `--help`, `-h` — usage for the binary or a subcommand, exit 0

### Scoring (D3/D5)

- A repaired file is scored on the **exported artifact**: the repaired mesh is
  written to binary STL, re-read, and checked with the strict watertight
  definition (0 boundary edges, 0 non-manifold edges, 0 non-manifold vertices,
  0 orientation-inconsistent edges, 0 degenerate triangles, positive signed
  volume) plus volume error ≤1% vs ground truth.
- Gate 1 denominator is generated defect cases only (310). Real Thingi10K
  models are reported separately as an INFO line and never enter the G1 ratio.
- Gate 2 measures end-to-end STL read + repair + STL write, wall-clock timed,
  single-threaded, 1 warm-up + N timed reps, median reported, on ~1M
  (1,002,252 triangles) and ~5M (4,992,300 triangles) grid cubes.
- Gate 3 repairs both meshes of each pair, runs Merge (union) and Subtract
  through the kernel, and validates each output via STL round-trip + kernel
  re-import against analytic expected volumes.
- Gate 4 checks controls unchanged, pre-repair defect detection, and
  wrong-unit-scale flagging (flagged, never silently rescaled).

### Exit codes (for scripts/CI)

- `0` — all measured gates PASS (or `report` mesh is strictly watertight with
  no remaining issues)
- `1` — at least one measured gate FAILS / report has remaining issues
- `2` — bad arguments, missing corpus/manifest, unreadable file, or zero-triangle
  input (for `report`)

### Repair report

`fettle-bench report <file>` prints the human repair report using the Phase 0
vocabulary: `Found ...`, `Fixed: ...` / `Could not fix: ...` /
`Left unchanged: ...` / `Flagged: ...`, and one final `Result:` line. A clean
file prints `Result: Already clean — 0 issues found. ...`. `--json <path>`
writes the `fettle.repair-report/1` JSON (`input`, `result`, `issues` with
`category`, `severity`, `count`, `outcome`, `found`, `fixed`, `detail`). The
report never claims "Repaired" while issues remain in the exported STL.

## License

MIT — see `LICENSE`.
