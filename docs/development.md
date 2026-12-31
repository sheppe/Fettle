# Fettle Development Reference

Deep technical reference for contributors and maintainers: architecture, build/test commands, benchmarks, corpus and fuzz tooling, CI, the full `fettle` CLI / `fettle run` reference, golden triangle counts, and the `.fettle` container format. For end-user instructions see the [user guide](user-guide.md).

## Phase status & scope

- Scope and non-goals: `BRIEF.md`. Plan: `PLAN.md`. Feature truth for users: [user guide](user-guide.md).
- Completed phases: [Phase 0 (feasibility)](phase0/PHASE0_REPORT.md) · [Phase 1 (core foundation/CLI)](phase1/PHASE1_REPORT.md) · [Phase 2 (modeling core)](phase2/PHASE2_REPORT.md) · [Phase 3 (desktop UI)](phase3/PHASE3_REPORT.md) · [Phase 3.1 (navigation presets & frame rate)](phase3-fix1/PHASE3_FIX1_REPORT.md).
- Phase 4 (hardening & release) is complete and independently verified (agent-verified; the human beta field gate is open): see [report](phase4/PHASE4_REPORT.md), [findings](phase4/findings.md), [research](phase4/research.md), [beta plan](phase4/BETA_PLAN.md). Version stays `0.2.0` until the beta gate passes.
- Quality bar: honest repair reports (no silent success), strict-watertight export checks, transactional commands/undo-redo, no network code, no telemetry.

## Architecture & workspace crates

The UI is thin: every scene mutation goes through `fettle_scene::Engine` commands; no geometry logic lives in UI code (`cargo xtask layers` enforces that core crates stay UI-free). `crates/app` is the only crate depending on egui/eframe/wgpu; `crates/kernel` is the only crate depending on `manifold-rust`.

- `crates/geom` — vectors/matrices, indexed mesh, AABB, welding, topology and defect diagnostics (boundary/non-manifold edges, vertex-connected shells, bowtie vertices, self-intersections), strict-watertight helper.
- `crates/io` — STL (binary + ASCII), OBJ, **PLY** (ASCII + binary LE/BE, RGB colours, polygons), and **3MF** (OPC zip + XML; namespace-tolerant geometry and colours via basematerials/colorgroup; multiple build items with 12-value transforms; components; model units; production-extension `p:path` external model parts; ignores metadata/thumbnails; never extracts to disk). Hostile guards: zip entry count, per-entry/total uncompressed size (declared + actual via bounded reads), XML size, vertex/triangle counts, component depth/cycles, path-traversal rejection. Binary STL trailing bytes accepted with a warning.
- `crates/kernel` — the only crate that depends on `manifold-rust`; mesh ↔ `Manifold` conversion, union/difference/intersection, simplify, validity, genus, and SDF level-set meshing for the hollow fallback.
- `crates/repair` — repair pipeline (weld, degenerate/duplicate removal, non-manifold fin removal + diagonal-safe hole fill, orientation, spade CDT hole fill, durable bowtie split, overlapping-shell merge), plain-language `fettle.repair-report/1` report, advisory **wall-thickness** check (parry3d-f64 BVH raycasts, default 0.8 mm, never blocking), and **simplify** (manifold collapse with ≤1% volume guard).
- `crates/ops` — modeling operations: primitives (box/cylinder/sphere/cone/torus/wedge), transforms/snapping helpers, n-ary booleans, plane cut, hollow (vertex-plane inward offset, SDF level-set fallback), text emboss (ttf-parser → clipper2 contour normalisation → lyon tessellation → extrusion → kernel boolean), settle on plane, image → lithophane, simplify wrapper.
- `crates/scene` — scene graph (objects, stable ids, transforms, colours, visibility, non-destructive nested groups, ordered selection, FNV state digest), serialisable command engine with transactional undo/redo, `.fettle` project container, strict script preflight and the `fettle run` executor / `fettle.run-report/1` report.
- `crates/cli` — the headless **`fettle`** binary (`repair`, `combine`, `convert`, `run`); human output per [phase 0](phase0/ux.md), [phase 1](phase1/ux.md), and [phase 2](phase2/ux.md) UX specs; `--json` reports, `--help`/`-h`/`--version`, exit codes 0/1/2.
- `crates/bench` — `fettle-bench`: repair benchmark scored on exported STL artifacts, pair booleans, end-to-end 100k/1M/2M/5M perf, `report`, `roundtrip`, and `e2e` (P1-B CLI pipeline).
- `crates/corpusgen` — deterministic synthetic defect corpus generator (`fettle-corpusgen`, wrapped by `scripts/gen-defects.sh`).
- `crates/app` — eframe 0.37 / wgpu 30 desktop UI: viewport, picking, gizmos, dialogs, async booleans, navigation presets, instrumentation (`--fps-probe`/`--stats`).
- `xtask` — `cargo xtask layers` architecture check.
- `fuzz/` — cargo-fuzz targets for STL, OBJ, PLY, 3MF, `.fettle` loader, and (Phase 4) `fuzz_repair` (STL → repair → export in memory).

## Build, test, and Make targets

Requires a Rust toolchain (edition 2024, stable). `make help` prints every target and its variables.

```sh
cargo build --release --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo xtask layers
```

Common `Makefile` targets (run `make help` for the complete annotated list):

| Target | Purpose |
|---|---|
| `build` / `build-app` / `build-cli` / `build-debug` | Release-build the workspace (or app/CLI only) / debug build |
| `run` (`APP_ARGS`) / `cli` (`ARGS`) | Launch the app or run the CLI (`make cli ARGS="--help"`) |
| `smoke` / `perf` / `perf-check` / `fps-probe` | Real-window smoke PNG; 2M-tri offscreen bench; bench + gate; `--fps-probe` → `target/fps.json` |
| `test`, `fmt`, `fmt-check`, `lint`, `layers`, `doc` | `cargo test` / fmt / clippy `-D warnings` / `xtask layers` / docs |
| `check` | `fmt-check + lint + layers + test` |
| `ci` | `check + bench-check + scan + mutation-smoke + static-audit` (local CI equivalent) |
| `corpus`, `corpus-real`, `corpus-3mf` | Generate synthetic corpus; fetch real Thingi10K / 3MF samples (network; gitignored) |
| `bench`, `bench-check`, `roundtrip`, `report` (`FILE=`) | Benchmarks, regression gate vs baseline, IO round-trip, single-file repair report |
| `scan`, `mutation-smoke`, `fuzz` | CLI report scan; deterministic parser mutation test; libFuzzer smoke (or mutation fallback) |
| `ui-cases`, `ui-harness` (`CASE=`), `ui-workflow`, `static-audit`, `verify-selftest` | Independent `egui_kittest` harness cases; 69-check workflow; no-bypass audit |
| `dist`, `install`, `clean`, `distclean` | Stage/tar binaries; install to `$PREFIX/bin`; clean builds |
| `build TARGET=<triple>`, `build-linux-x64`, `build-linux-arm64`, `build-windows-x64`, `build-macos-x64`, `build-macos-arm64`, `build-macos-universal`, `target-add`, `platforms` | Cross-target builds and toolchain helpers |
| `license` | `scripts/check-license-headers.py` — SPDX MIT headers + `Cargo.toml` license + `LICENSE` (wired into `check`/`ci`) |
| `fuzz-campaign` (`FUZZ_MINUTES=60`, `FUZZ_OUT=`) | `scripts/fuzz-campaign.sh --minutes N` over all six fuzz targets in parallel; per-target logs, summary JSON, non-zero exit on crash artifacts |
| `package-appimage` | `scripts/build-appimage.sh` → `dist/Fettle-<ver>-x86_64.AppImage` (+ `.sha256`) |
| `package-flatpak` | Build + install `org.fettle.Fettle` Flatpak (flatpak-builder, user; manifest `packaging/flatpak/org.fettle.Fettle.yml`; runtime `org.freedesktop.Platform` 26.08; requires `org.freedesktop.Sdk//26.08` installed locally) |
| `release-check` | `fmt-check + lint + layers + license + test` — automatable pre-tag checks (see `docs/RELEASE_CHECKLIST.md`) |

Packaging assets live under `packaging/` (Linux desktop entry `packaging/linux/org.fettle.Fettle.desktop`, Flatpak manifest + metainfo, Windows MSI config `packaging/windows/fettle.wxs`, macOS `Info.plist`/`dmg.sh`), release workflow under `.github/workflows/`, app id `org.fettle.Fettle`, icons under `assets/` (`icon.svg`, `icon-256/512/1024.png`). Windows/macOS packages are built by CI on GitHub Releases; local Linux artifacts are produced by `make dist` (tarball + SHA-256), `make package-appimage` and `make package-flatpak` (Flatpak against `org.freedesktop.Platform` 26.08, verified with `--version` + GUI smoke; local build needs `org.freedesktop.Sdk//26.08`). Packaging design notes: [Phase 4 research](phase4/research.md). Beta and release process: [beta plan](phase4/BETA_PLAN.md), [release checklist](RELEASE_CHECKLIST.md), [v1.0.0 release notes draft](releases/v1.0.0.md).

## `fettle` CLI reference

```sh
fettle repair <in> [-o <out>] [--json <path>] [--thickness <mm>] [--simplify <ratio|target>] [--deep] [--max-rounds N] [--max-time S]
fettle combine <a> <b> --op merge|subtract|intersect -o <out> [--json <path>]
fettle convert <in> -o <out> [--json <path>]
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
fettle --help | -h | --version
```

### `fettle repair`

```sh
# Repair and report; without -o prints the report only and writes nothing
./target/release/fettle repair broken.stl -o fixed.stl --json report.json
./target/release/fettle repair part.3mf -o out.3mf --thickness 1.2 --simplify 0.4
```

- Formats come from the extension (case-insensitive): `.stl`, `.obj`, `.ply`, `.3mf`; unknown extension is a clear exit-2 error naming the file and the supported formats.
- Human report uses `Found` / `Fixed` / `Could not fix` / `Left unchanged` / `Flagged` + one `Result` line; `thin_walls` is advisory (`warning`, `unchanged`, not counted in `issues_remaining`). `--simplify` accepts a decimal in (0,1) (keep fraction) or an integer ≥1 (target triangles); a result that fails strict watertight or ≤1% volume change is discarded and the repaired mesh kept (exit 1).
- `--json` writes `fettle.repair-report/1` (repair/combine; includes `command`, `combine`, `simplify` and `notes` fields) or `fettle.convert-report/1` (convert). `combine` refuses inputs with remaining issues (`Combine blocked`) and failed booleans (`Combine failed`) without writing output, exit 1.
- `--deep` runs iterative deep repair (diagnose → fix → re-diagnose until the mesh is clean — strictly watertight **and** the checked self-intersection state clean — no progress, or the budget runs out; defaults `--max-rounds 5`, `--max-time 600` s; `--max-time` is honoured inside a round as well as between rounds). The JSON report gains a top-level `deep: {rounds, watertight, elapsed_s, stopped}` object when `--deep` is used: `stopped` is one of `clean`, `no_progress`, `round_budget`, `time_budget`; `rounds` counts every executed round including the final no-progress round; `deep.watertight` is the strict topology flag, not a clean verdict (`result.status` / `issues_remaining` decide completeness). A `no_progress` stop with a blocking residual appends `Note: deep repair stopped after {rounds} rounds — no further progress: {residual}` to the canonical `Result:` line and adds a `notes[]` entry with `code: "deep_repair_no_progress"` (`level: "info"`). Repair checks self-intersections for meshes up to **2,000,000 triangles** (`REPAIR_SELF_INTERSECTION_MAX_TRIS`) and reports remaining intersecting pairs as blocking; above that bound the check is skipped, the `Result:` sentence ends with `Note: self-intersections were not checked for meshes above 2,000,000 triangles.`, and JSON carries `notes[]` `code: "self_intersections_unchecked"` with `pre`/`post.self_intersections_checked: false`. A non-converging deep repair exits 1 honestly with remaining issues. `fettle combine` automatically runs deep repair on an input when the normal repair pass leaves blocking issues and records the note `Deep repair was used for {input name}.` in stdout notes/`notes` JSON. See [Phase 3.2 UX spec](phase3/ux.md) §9 for all exact strings.
- Exit codes: `0` clean/fully repaired/checked or combine/convert succeeded; `1` remaining issues, combine blocked/failed, or simplify rejected; `2` usage/IO/parse error (nothing written).
- Streams: human reports, `Note: ...` lines (3MF build items merged, colours imported, production metadata ignored, incomplete package tolerated) and `Result:` lines go to **stdout**; progress (`[repair] ...`, `[combine] ...`, `[convert] ...`) and warnings (`warning: ...`, e.g. binary STL trailing bytes or colours dropped) go to **stderr**.
- `--json` works with or without `-o`, and is still written on failure paths (remaining issues, simplify rejected, combine blocked/failed) so scripts can inspect the report; `fettle.repair-report/1` includes `result.warnings` (D9: advisory `unchanged` entries such as `thin_walls` and disconnected pieces are counted as warnings, excluded from `issues_found`/`issues_fixed`/`issues_remaining`; `issues_found = fixed + partial + unfixed + flagged`).
- Outcomes: `clean` (already clean), `repaired`, `checked` (advisory-only warnings, e.g. thin walls or disconnected pieces — `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.`), `flagged` (wrong unit scale), `partially_repaired`, `could_not_repair`. A file with remaining issues prints `Mesh is watertight but not cleanly printable.` when the exported artifact is strict-watertight (e.g. residual self-intersection) and `Mesh is NOT watertight.` only when it is not.
- `fettle repair -o` writes geometry only and does **not** carry 3MF/PLY colours through repair (geometry is re-indexed); only `fettle convert` preserves colours (3MF/PLY targets; STL/OBJ drop them with a warning).
- Human volume-change in `Reduced:` / `Result:` lines is rounded to 1 decimal place; JSON `volume_change_pct` has 2 decimals.
- Example report (`fettle repair part.stl`, no `-o`):

  ```text
  Found 1 open hole (blocking) — the mesh is not closed; it cannot be sliced as one solid.
  Fixed: filled 1 open hole (2 triangles).
  Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.
  Output: not written (pass -o <out> to save the repaired mesh).
  ```

### `fettle combine` and `fettle convert`

`combine` repairs both inputs then applies `--op merge|subtract|intersect`; `subtract` computes `a − b` (the second input is cut out of the first). `-o` is required. `convert` converts without repairing; colours are preserved for 3MF/PLY targets when present.

## `fettle run` command reference

```sh
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
```

### Path handling, streams, exit codes

- `-o <dir>` is the base folder for relative `save`/`export` outputs (default: the script's folder; created if missing). **Input paths (D10):** absolute paths are used as-is; relative inputs (`import`, `open`, `image`, `font`) resolve against the script file's folder first, then against `-o <dir>` when given, so `save out/scene.fettle` with `-o work` followed by `open out/scene.fettle` in the same run finds `work/out/scene.fettle`. `--json` is cwd-relative.
- **Path display (D11):** result lines print relative paths as given or resolved-relative (e.g. `Saved scene: 1 object → work/out/scene.fettle.`), never absolute unless the script itself gave an absolute path.
- `--font-dir <dir>` is searched for bare `emboss` font names after the script-relative and `-o` lookups. Tests use the bundled `assets/fonts/DejaVuSans.ttf` (DejaVu Fonts license in `assets/fonts/LICENSE-DejaVu.txt`) with Linux system paths only as fallback, so emboss/golden/UI-workflow tests run identically on Linux, macOS and Windows; invalid font content is an exit-1 runtime error `cannot read font "<given>": not a valid TrueType/OpenType font.`
- Exit codes: `0` all commands succeeded; `1` a command failed at runtime (transactional: scene unchanged, earlier outputs stay; stdout ends `Script stopped at command k of n — k-1 commands run, 1 error.` with singular `1 command run` when k-1 is 1); `2` usage/script validation/IO/parse error (preflight runs before any command, stdout empty, one `error: ...` line on stderr).
- Framing: `fettle run — script.json (unit mm, N commands).` header (singular `1 command`), one result line per command (3MF notes indented two spaces after the import line), and `Script finished — N commands, 0 errors.` on success. Typography follows Phase 1 (D2): `—`, `×`, `→`, `−`, `mm³`, `—` ranges.
- Imported STL triangle soups are welded on import into an indexed manifold mesh (so `import` then `simplify` works on dense subdivided meshes such as a 32×32-per-face grid cube; no repair pass is implied and broken meshes still report `Not watertight (run repair).`). `simplify` failures are reported as `mesh is not watertight — run repair first.` or `the mesh could not be simplified (kernel rejected it).`
- `--json <path>` writes `fettle.run-report/1` (`schema`, `script`, `unit`, `unit_scale_to_mm`, `status`, `commands_total/run`, `errors`, `failed_command`, per-command `{index,cmd,status,result,object_ids}` plus `inputs`/`empty` for booleans, final `scene` objects with column-major `transform` and world `bbox_mm` rounded to 3 decimals, `undo_depth`, `redo_depth`, `outputs` as relative display paths).

### Script JSON schema

`{"version":1,"unit":"mm"|"cm"|"in","commands":[...]}`; every length is converted to mm; commands use `"cmd"` plus params and are strictly validated (unknown keys/commands, bad enums/hex/ranges and missing input files fail preflight with `command k: ...`). See [docs/phase2/ux.md](phase2/ux.md) for the full per-command schema. Supported commands:

| Command | Notes |
|---|---|
| `import` | `path`, optional `name`; welded indexed mesh; 3MF notes on stdout |
| `add` | `kind`: `box`, `cylinder`, `sphere`, `cone`, `torus`, `wedge` with params/segments; defaults 32 segments, sphere rings 16, torus tube segments 16 |
| `repair` | target object; runs the repair pipeline + wall-thickness check |
| `duplicate`, `delete` | target(s)/selection; duplicate uses `Name copy` naming |
| `select` | by id, name, `last`, or list; order matters — primary = first listed |
| `move`, `rotate` (axis+degrees or Euler), `scale` (uniform or per-axis) | mm / degrees; transactional |
| `snap` | grid / vertex to vertex / centre to centre |
| `group`, `ungroup` | nested groups |
| `boolean` | `op`: `merge`/`subtract`/`intersect`; operands = selection or explicit ids; n-ary: primary = first, subtract = primary − union(rest); empty result removes operands honestly |
| `cut` | plane axis+offset or point+normal; `keep`: `top`/`bottom`/`both` |
| `hollow` | `thickness`; offset or honest `sdf_fallback`; a wall that leaves no cavity (inner empty or `< 1e-4` relative volume reduction) fails at runtime with `wall thickness T mm leaves no cavity in "Name". Use a thinner wall.` (box20 t=2 passes as offset, t=9.9 passes as sdf_fallback, t≥10 fails) |
| `simplify` | `ratio` or `target`; ≤1% volume guard; rejected results exit 1 |
| `emboss` | text, font path, size (font em size in mm, D9), depth, raised/engraved, target object/face/plane/origin; named faces are world-axis per D12: top +z, bottom −z, left −x, right +x, front +y, back −y |
| `settle` | optional face; default = largest planar face (ties → lowest face index) |
| `lithophane` (alias `relief`) | image path, width, height, min/max thickness, resolution; lighter pixels print thinner |
| `set-color` | hex `#RRGGBB` |
| `undo`, `redo` | empty-stack is a successful no-op: `Nothing to undo.` / `Nothing to redo.` |
| `save`, `open` | `.fettle` projects; version/support errors are plain-language (exit 1/2 as applicable) |
| `export` | path, format from extension; exports selected object or whole scene as one mesh |

References are names, `#id`, or `last`; selection is ordered with primary = first. Every mutating command is undoable and transactional.

### Primitive construction and golden triangle counts

Default `segments = 32`; sphere `rings = 16`, torus `tube_segments = 16`. Curved primitives apply a tiny analytic volume correction (2% residual error) so default builds are within 1% of analytic volume while the error still shrinks as segments grow; triangle counts follow the standard constructions and are pinned by `crates/ops/tests/golden/`:

| Primitive | Triangles | Vertices | Golden (`crates/ops/tests/golden/`) |
|---|---|---|---|
| box `[w,d,h]` | 12 | 8 | `box_20`: 12 tris, 8 verts, 8,000.0 mm³ |
| wedge `[w,d,h]` | 8 | 6 | `wedge_20`: 8 tris, 6 verts, 2,000.0 mm³ |
| cylinder, `n` segments | 4n − 4 (32 → 124) | 2n | `cylinder_32`: 124 tris, 64 verts |
| cone (top_radius 0), `n` segments | 2n − 2 (32 → 62) | n + 1 | `cone_32`: 62 tris, 33 verts |
| cone frustum (top_radius > 0), `n` | 4n − 4 | 2n | — |
| sphere, `m` segments × `n` rings | 2m(n − 1) (32×16 → 960) | 2 + (n−1)m | `sphere_32x16`: 960 tris, 482 verts |
| torus, `m` segments × `n` tube | 2mn (32×16 → 1024) | mn | `torus_32x16`: 1024 tris, 512 verts |

Golden files cover every op (22 cases): transforms, booleans, cut top/bottom/oblique, hollow offset + SDF fallback, emboss raised/engraved (using the bundled test font; skipped only if none is found), settle, relief, simplify; run `UPDATE_GOLDEN=1 cargo test -p fettle-ops --test golden` to regenerate.

## `.fettle` project container (version 1)

`.fettle` is a deterministic binary container holding a JSON scene graph and a lossless little-endian mesh payload:

| Offset | Field |
|---|---|
| 0 | 8-byte magic `FETTLEP1` |
| 8 | `u64` LE `json_len` |
| 16 | `u64` LE `payload_len` |
| 24 | UTF-8 JSON scene graph (`json_len` bytes) |
| 24 + `json_len` | binary mesh payload (`payload_len` bytes) |

The JSON object starts `{"format":"fettle-project","version":1,"scene":{...}}` and stores, in scene order: objects (`id`, `name`, `kind`, `parent`, `visible`, `colour` as `#RRGGBB` or null, row-major 4×4 `transform`, `mesh` vertex/triangle counts), groups (`id`, `name`, `parent`, `visible`, ordered `children`), `selection`, `next_id` and name `counters`. The payload concatenates, per object in the same order: `vertex_count × 3 × f64` LE (x, y, z bits, exact) then `triangle_count × 3 × u32` LE indices. Writer emits version 1 only; save twice is byte-identical; JSON serialisation uses exact float round-trip so save → load → digest is identical. Loading rejects newer versions with the plain `format version N ... this build supports up to 1` message, older/unknown versions through the migration hook (`version 0` unsupported), corrupt/truncated JSON, missing/truncated payload, trailing bytes, and absurd declared lengths/counts (limits: 64 MB JSON, 512 MB payload, 100k objects, 50M vertices, 100M triangles). The `fuzz_fettle` cargo-fuzz target exercises the loader.

## Corpus

`corpus/` is gitignored and reproducible from scripts:

```sh
scripts/fetch-corpus.sh        # ~200 Thingi10K models + provenance (network, ~2 min)
scripts/gen-defects.sh         # 340 cases (310 defects + 30 controls) + 30 pairs, fixed seed
scripts/fetch-3mf-samples.sh   # 10 real Bambu/Prusa/Orca 3MF samples (URLs from docs/phase1/3mf-samples.json)
```

Real 3MF samples are AGPL-3.0 from the slicer repositories and stay in the gitignored corpus only (provenance in `corpus/3mf-samples/MANIFEST.md`).

## Benchmarks & baselines

```sh
cargo build --release --workspace
# Phase 1 full bench: repair + pairs + 100k/1M/2M/5M perf + P1-B e2e (~100 s)
./target/release/fettle-bench all --corpus corpus --jobs 1 --reps 5 --e2e \
    --json docs/benchmarks/phase1-run2.json
# IO round-trip over 600 files (540 corpus + 60 pair inputs) + 10 3MF samples
./target/release/fettle-bench roundtrip --corpus corpus --samples corpus/3mf-samples \
    --json docs/benchmarks/phase1-roundtrip-run2.json
```

Other subcommands: `repair --corpus corpus [--jobs N]`, `pairs --manifest ...`, `perf --reps N`, `report <file> --json <path>`, `e2e --corpus corpus` (P1-B pipeline), all with `--help`. Human output goes to stdout; JSON only to `--json`; `[perf]`/`[e2e]` progress goes to stderr.

- **Scoring (D3/D5):** repaired files are scored on the exported binary-STL artifact re-read with the strict watertight definition (0 boundary edges, 0 non-manifold edges, 0 non-manifold vertices, 0 orientation-inconsistent edges, 0 degenerate triangles, positive signed volume) plus volume error ≤1% vs ground truth. Gate 1 denominator = generated defect cases only (310); real Thingi10K models are a separate INFO line.
- **Perf (D7):** end-to-end STL read + repair + write, external wall-clock, single-threaded (`--jobs 1`), 1 warm-up + N timed reps (median), deterministic subdivided grid cubes at ~100k / ~1M (1,002,252) / ~2M (1,997,568) / ~5M (4,992,300) triangles. `fettle-bench perf` times the library repair path (no CLI thin-wall/report work); an external `fettle repair` CLI timing is ~50% slower because it also runs the default wall-thickness check and full report (independent 2M 5346.7 ms vs bench 3549.7 ms on run 1) — both pass the gate thresholds.
- **Round-trip denominator:** `fettle-bench roundtrip` rewrites and re-reads every generated + control + real corpus file plus both inputs of all 30 pairs = **600 files** (540 corpus + 60 pair inputs), checking triangle-count equality and volume delta ≤1e-4 relative; it also round-trips all 10 real 3MF samples (triangle count, volume, colours preserved).
- **Reports:** `report <file>` prints the human repair report (`--json` writes `fettle.repair-report/1`). A file with remaining issues never prints "Repaired"/"watertight" as success; the report is reconciled against the exported artifact, including a self-intersection re-check.
- **Baselines & history:** [Phase 0 run 2](benchmarks/phase0-run2.md) (regression reference, `phase0-run2.json`), [Phase 1 run 2](benchmarks/phase1-run2.md) (supersedes run 1), `phase1-roundtrip-run2.json`, `phase1-fuzz-run1.txt`, [Phase 2 round-1 checks](benchmarks/phase2-round1-checks.md), [Phase 3 perf](benchmarks/phase3-perf-run1.md) (`phase3-perf-run1.json`, llvmpipe baseline `phase3-perf-llvmpipe-run1.json`), [Phase 3 round-3 checks](benchmarks/phase3-round3-checks.md).

## Desktop app internals (`crates/app`)

`crates/app` is the egui/eframe 0.37 + wgpu 30 desktop UI on top of the Phase 2 command engine. UI code calls engine commands only (add, repair, move/rotate/scale, snap, group, boolean, cut, hollow, simplify, emboss, settle, lithophane, colour, rename, visibility, duplicate/delete, undo/redo, save/open/export); no geometry logic lives in UI code.

```sh
cargo run --release -p fettle-app                 # real window (1280×800)
cargo run --release -p fettle-app -- --open model.fettle
cargo run --release -p fettle-app -- --smoke-frames 60 --screenshot /tmp/fettle.png
cargo run --release -p fettle-app -- --perf --tris 2000000 --frames 600 --json perf.json
cargo run --release -p fettle-app -- --perf --frames 30 --adapter llvmpipe --json llvmpipe.json
```

- **Layout:** menu bar (`File` `Edit` `Add` `Combine` `Modify` `Help`); toolbar; left `Objects` panel; right `Properties` panel; bottom status bar (`Status`, `Repair summary`, `Diagnostics`); central wgpu viewport. Exact copy lives in [docs/phase3/ux.md](phase3/ux.md) and the [user guide](user-guide.md).
- **Viewport:** offscreen wgpu render into an RGBA texture presented in egui (shares eframe's `RenderState`); world-space batched scene geometry with smooth normals, flat shading via screen-space derivatives, per-object colours, selection highlight, grid + 100 mm print-bed plane, origin axes; `+X/+Y/+Z` axis buttons; dimension overlay; CPU ray/triangle picking with correct occlusion; translate/rotate/scale gizmo overlay with grid/vertex/centre snapping and numeric transform fields.
- **Navigation (Phase 3.1):** default preset `Fusion 360` (product-owner scheme): LMB never moves the camera (select/gizmo/rubber-band box select L→R enclosed, R→L crossing, Shift/Ctrl adds); RMB drag orbits a constrained Z-up turntable about `camera.target` (yaw horizontal, pitch vertical, ±89° clamp, elevation == pitch); MMB drag zooms cursor-anchored; wheel zooms to cursor; Shift+RMB / Shift+MMB drag pans; Shift+MMB click sets the pivot (surface hit else ground plane); F6 / double-click MMB / F / toolbar `Fit view` fit all visible objects. Presets selectable in `Edit ▸ Preferences…`: `Fusion 360`, `Blender` (MMB orbit, Shift+MMB pan, Ctrl+MMB zoom), `SolidWorks` (MMB orbit, Ctrl+MMB pan, Shift+MMB zoom); wheel zoom, pivot click, LMB rules and fit are shared. Persistence: `~/.config/fettle/settings.json` (`navigation_preset`: `fusion|blender|solidworks`); missing/corrupt falls back to Fusion 360. Vendor research: [phase 3.1 research](phase3-fix1/research.md).
- **Dialogs & automation:** all dialogs are modal (background disabled), Esc cancels, Enter triggers the primary button; exact copy/validation in [docs/phase3/ux.md](phase3/ux.md). `FileDialog` trait (native `rfd` in the real app; `QueueFileDialog` for tests). CLI automation: `--dialog-paths "p1;p2;..."` (or `FETTLE_DIALOG_PATHS`, repeatable `--dialog-path`), `--open <file>` (`.fettle` projects), `--smoke-frames N --screenshot <png>` (bounded self-closing real window, exits 0 after saving the PNG).
- **Async booleans:** operations over >20,000 selected triangles run on a worker thread (cloned engine + command execution); the status bar shows `Subtracting… {elapsed:.1} s` (`Merging…` / `Intersecting…` for the other ops) with `Cancel operation` while frames keep rendering, then the result command state is applied (or discarded on cancel). `async_progress()` returns the same formatted text, and `last_boolean_ms` records both sync and async completion times. Per-frame display values come from a per-change UI cache rebuilt only after a scene/selection command (selected 1M-triangle object costs O(1) per frame while an async op runs; independent harness p95 UI step 0.45 ms during a 995,328-tri Subtract).
- **Public lib surface for headless harnesses (`egui_kittest`):** `FettleApp::new()` / `new_for_test()` / `Default`; `impl eframe::App`; `FettleApp::ui(&mut self, &egui::Context)` and `show(&mut self, &mut egui::Ui)`; `scene(&self)`, `engine(&self)`, `digest()`, `scene_digest()`, `queue_dialog_path()`, `frame_counter()`, `async_progress()`, `pick_at(x, y)`, `is_busy()`, `navigation_preset()`, `set_navigation_preset(NavPreset)`, `NavPreset::{Fusion360,Blender,SolidWorks}`, `resolve_nav(...)`, camera math (`Camera::eye/orbit/zoom_at/pan/fit`, `pick_point`, `ground_plane_hit`).
- **File dialog seam & automation:** recent files persist to `~/.config/fettle/recent.json` (max 8); preferences to `~/.config/fettle/settings.json`.

### Frame-rate instrumentation (`--fps-probe` / `--stats`)

`fettle-app --fps-probe <N> --stats <path.json>` runs the real window with continuous `request_repaint` for N frames and exits 0. `--stats <path>` writes `fettle.framestats/1` JSON (header: adapter, backend, device type/driver, present mode, desired latency, window size/scale, scene tris, objects, version, timestamp; summary: frames, elapsed, fps mean, interval p50/p95/p99/max, ui/submit p50/p95/max, over-budget %) and prints a `framestats:` line on stderr; it also works with `--smoke-frames` and interactive runs (written on exit). Render knobs: `--present-mode auto|fifo|mailbox|immediate` (default auto = AutoVsync), `--frame-latency 1|2` (default 1), `--gpu <substr>`, `--no-software` (exclude CPU/llvmpipe adapters). `make fps-probe` wraps this (`APP_ARGS`, `PROBE_FRAMES`, `FPS_JSON`, default `target/fps.json`).

- **Diagnostics readout fix:** fps = `1 / mean(last ≤30 frame intervals)` counting only frames with `dt ≤ 250 ms`; no frame in the last 500 ms shows `idle`; active format `{fps} fps · {ms:.1} ms | {tris} tris | {n} objects`; idle format `idle | {tris} tris | {n} objects`; tooltip `Renderer: {adapter} ({backend})`. The old rolling average of raw frame intervals (including idle gaps) produced the misleading "50 fps or less" readings.
- **Measured reference (RTX 3060 Ti, Vulkan, box+cylinder fixture):** two 600-frame probes on the 200 Hz output path: **199.4 fps**, interval p50 5.0 ms / p95 5.1 ms, UI p50 0.18 ms, submit p50 0.07 ms; on the 60 Hz output path: **60.1 fps**, interval p50 16.7 ms / p95 16.9 ms, UI p50 0.23 ms — both pass `check_framestats.py --gate` (fps ≥57, interval p95 ≤20 ms, over-budget ≤5%, UI p50 ≤1 ms / p95 ≤3 ms). Offscreen 2M-tri viewport benchmark: mean 0.6155 ms / p95 0.7517 ms (Phase 3.1 report; earlier Phase 3 run mean 0.74–0.78 ms / p95 1.83–1.90 ms). llvmpipe CPU baseline (30 frames): mean 259.5 ms, p95 278.6 ms — not gated.
- **Known limits (Phase 3 / 3.1 — later changes noted):** the human 10-tester study is deferred to the Phase 4 beta (UX proxy checklist was the Phase 3 gate); the integrated-graphics 60 fps clause (no iGPU Vulkan device on the reference machine) and the user's own display field probe remain UNVERIFIED; gizmo drag uses screen-space axis projection with 15° rotation steps; dialog bodies were not scrollable at Phase 3 / 3.1 (kittest pointer-hit issue with ScrollArea inside Modal) — **fixed in phase3-fix11:** every dialog now renders a header, a scrollable body and a fixed footer so its action buttons are never clipped; STL units apply a separate Scale command after import; per-object "instancing" is one batched world-space vertex/index buffer rebuilt on scene-version/shading changes; `--open` opens `.fettle` projects only; vendor extras (Blender Home/NumpadPeriod fit/Alt+MMB pivot, SolidWorks Spacebar View Selector, Fusion stock mapping) are not shipped; `Fusion 360` follows the product-owner scheme (RMB orbit, MMB/wheel zoom), not Autodesk's stock defaults.

## Fuzzing & stability

```sh
# Smoke: 20,000 libFuzzer execs per target (needs nightly + cargo-fuzz;
# falls back to the deterministic mutation smoke test otherwise)
scripts/fuzz-smoke.sh
cargo test -p fettle-io --test mutation_smoke   # fast deterministic mutation test
```

Existing targets: `fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf`, `fuzz_fettle` (loader), plus `fuzz_repair` (arbitrary bytes → STL parse → repair pipeline → in-memory STL + 3MF export). `scripts/fuzz-campaign.sh` is the parallel multi-target runner (`--minutes <m>` or `--execs <n>` per target, `--targets`, `--out`): per-target logs, summary file, non-zero exit on crash artifacts; `make fuzz-campaign FUZZ_MINUTES=60` wraps it. `scripts/fuzz-smoke.sh` (libFuzzer smoke, mutation fallback) and `cargo test -p fettle-io --test mutation_smoke` remain the fast checks.

### Campaign record (run 1)

- **Bounded campaign result:** `scripts/fuzz-campaign.sh --execs 60000 --out target/fuzz-campaign-run1` across all six targets (`fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf`, `fuzz_fettle`, `fuzz_repair`) → **360,000 total executions, 0 crashes, 0 errors, 0 artifacts**, status OK (~68 s wall, dominated by `fuzz_repair` at 68 s for its 60,000 execs). Record: [docs/benchmarks/phase4-fuzz-campaign-run1.md](benchmarks/phase4-fuzz-campaign-run1.md) + `.json` (`docs/benchmarks/phase4-fuzz-campaign-run1.json`).
- **Honest note — a real crash was found first:** the *first* campaign run's `fuzz_repair` found a 684-byte STL artifact (`fuzz_repair_crash-0b66593f1bbc332577610153b66df0eabcf9078a`) that panicked in `spade::delaunay_core::bulk_load` via `crates/repair/src/fill.rs::fill_loop` — a projected boundary loop with intersecting constraint edges made `ConstrainedDelaunayTriangulation::bulk_load_cdt` panic (`Conflicting edge encountered`). The campaign script correctly exited non-zero (1) and recorded `CRASH` with the artifact. **Fix:** `fill_loop` now calls `try_bulk_load_cdt` with a conflict flag, rejects conflicting constraints or duplicate-projected-point collapse (`cdt.num_vertices() != n`), and returns `None` so callers fall back to `fan_fill` (no panic; hole left for the normal fallback path). **Regression test:** `crates/repair/tests/fuzz_regression.rs::fuzz_repair_crash_regression_no_panic` embeds the 684-byte STL and asserts `repair_with_options` completes without panicking (`cargo test -p fettle-repair --test fuzz_regression`). The clean 360k run above is the post-fix re-run; `--minutes 1 --targets fuzz_repair` was also verified (46,559 executions in 61 s, exit 0), and crash-artifact detection was self-tested to exit 1 on a seeded artifact. Every parser/repair crash gets a regression test.
- Campaign budget and gate context: [Phase 4 report](phase4/PHASE4_REPORT.md) (≥300,000 total executions across 6 targets, 0 crashes or fixed + regression test); verification results: [phase4/findings.md](phase4/findings.md).

## CI & packaging

- `.github/workflows/ci.yml` — CI matrix across Ubuntu, Windows, and macOS: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask layers`, license-header check (Phase 4, `scripts/check-license-headers.py`: `// SPDX-License-Identifier: MIT` on every `.rs` under `crates/`, `xtask/`, `fuzz/`), fuzz-smoke job, and on Ubuntu the offline synthetic corpus + `fettle-bench all --jobs 1 --reps 3 --e2e` with regression gate vs `docs/benchmarks/phase0-run2.json` (`scripts/check-bench-regression.py`: quality counts must not drop; perf tolerance 2× baseline median or the absolute gate threshold, whichever is more permissive) plus the CLI report scan (`cargo test -p fettle-cli --test corpus_scan`).
- `.github/workflows/release.yml` + `dist-workspace.toml` + `packaging/` — cargo-dist configuration and platform packaging (Linux tarball/AppImage/Flatpak, Windows MSI/zip, macOS DMG). Windows/macOS packages and GitHub Actions runs are verified on CI when released; locally verified Linux artifacts are recorded in the Phase 4 report. See `packaging/` and `docs/phase4/` for the authoritative configs.
- Local checks: `make check` (`fmt-check + lint + layers + license + test`), `make ci` (`check + bench-check + scan + mutation-smoke + static-audit`), `make license` (`scripts/check-license-headers.py`), `make fuzz-campaign`, `make release-check` (automatable pre-tag checks — see `docs/RELEASE_CHECKLIST.md`). `make package-appimage` / `make package-flatpak` build the Linux packages (Flatpak verified against `org.freedesktop.Platform` 26.08; local builds need `org.freedesktop.Sdk//26.08`).

## Phase reports & documentation index

| Document | Contents |
|---|---|
| [Phase 0 report](phase0/PHASE0_REPORT.md) | Feasibility: repair benchmark 310/310 synthetic + real corpus, decision to build |
| [Phase 1 report](phase1/PHASE1_REPORT.md) | Core foundation: 4 formats, `fettle` CLI, wall thickness, simplify, fuzz, CI bench gate |
| [Phase 2 report](phase2/PHASE2_REPORT.md) | Modeling core: scene/engine, primitives, booleans, cut/hollow/emboss/settle/lithophane, `.fettle`, `fettle run` |
| [Phase 3 report](phase3/PHASE3_REPORT.md) | Desktop UI: shell/panels, viewport, picking, gizmos, dialogs, async booleans, workflow, perf/stress |
| [Phase 3.1 report](phase3-fix1/PHASE3_FIX1_REPORT.md) | Navigation presets + Preferences, Z-up orbit fix, box select, windowed fps probe/Diagnostics fix |
| [Phase 4 report](phase4/PHASE4_REPORT.md) / [findings](phase4/findings.md) / [research](phase4/research.md) | Hardening, packaging, CI, beta/release kit |
| [Beta plan](phase4/BETA_PLAN.md) / [release checklist](RELEASE_CHECKLIST.md) | Human v1.0 gate: recruitment, no-telemetry metrics, triage, timeline; pre-tag checklist |
| [Fuzz campaign run 1](benchmarks/phase4-fuzz-campaign-run1.md) | 360,000 executions / 0 crashes across 6 targets; first-run `fill_loop` crash, fix, regression test |
| [UX specs](phase3/ux.md) | Authoritative UI copy, dialogs, navigation, acceptance checks |
| [Benchmarks](benchmarks/phase1-run2.md) | Historical run records and JSON artifacts |

## License & headers

MIT — see `LICENSE`. Every Rust source file under `crates/`, `xtask/`, and `fuzz/` starts with `// SPDX-License-Identifier: MIT`; `scripts/check-license-headers.py` verifies headers plus `Cargo.toml` `license = "MIT"` and `LICENSE` (wired into `make check` / CI; `tools/verify/**` is excluded).
