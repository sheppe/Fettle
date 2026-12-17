# Fettle

**Repair. Reshape. Print.**

Fettle is an open-source, cross-platform tool for fixing, combining, and making
small edits to 3D-printable models. Scope and decisions live in `BRIEF.md`;
the plan lives in `PLAN.md`.

## Status

- **Phase 0** (feasibility) — PASS; see `docs/phase0/PHASE0_REPORT.md`.
- **Phase 1** (core foundation) — PASS; 4 formats, headless `fettle` CLI,
  wall-thickness + simplify, fuzz targets, CI bench regression gate; see
  `docs/phase1/PHASE1_REPORT.md` and `docs/benchmarks/phase1-run2.md`.
- **Phase 3** (desktop UI, Round 1) — `crates/app` eframe 0.37/wgpu 30 app:
  shell/panels, viewport, picking, gizmos/numeric transforms, dialogs, async
  booleans, `.fettle`, tests, perf/smoke evidence; see
  `docs/benchmarks/phase3-perf-run1.md`.
- **Phase 2** (modeling core, Round 1) — scene graph, command engine with
  transactional undo/redo, primitives + transforms/snapping, n-ary booleans,
  cut, hollow (offset + SDF fallback), emboss, settle, lithophane, simplify,
  colour, `.fettle` project format and `fettle run` scripts; see
  `docs/benchmarks/phase2-round1-checks.md`.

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
  `Manifold` conversion, union/difference/intersection, simplify, validity,
  genus, and SDF level-set meshing for the hollow fallback.
- `crates/repair` — repair pipeline (weld, degenerate/duplicate removal,
  non-manifold fin removal + diagonal-safe hole fill, orientation, spade CDT
  hole fill, durable bowtie split, overlapping-shell merge), plain-language
  `fettle.repair-report/1` report, advisory **wall-thickness** check
  (parry3d-f64 BVH raycasts, default 0.8 mm, never blocking), and **simplify**
  (manifold collapse with ≤1% volume guard).
- `crates/ops` — modeling operations: primitives (box/cylinder/sphere/cone/
  torus/wedge), transforms/snapping helpers, n-ary booleans, plane cut, hollow
  (vertex-plane inward offset, SDF level-set fallback), text emboss (ttf-parser
  → clipper2 contour normalisation → lyon tessellation → extrusion → kernel
  boolean), settle on plane, image → lithophane, simplify wrapper.
- `crates/scene` — scene graph (objects, stable ids, transforms, colours,
  visibility, non-destructive nested groups, ordered selection, FNV state
  digest), serialisable command engine with transactional undo/redo, `.fettle`
  project container, strict script preflight and the `fettle run` executor /
  `fettle.run-report/1` report.
- `crates/cli` — the headless **`fettle`** binary (`repair`, `combine`,
  `convert`, `run`); human output per `docs/phase0/ux.md`,
  `docs/phase1/ux.md` and `docs/phase2/ux.md`, `--json` reports,
  `--help`/`-h`/`--version`, exit codes 0/1/2.
- `crates/bench` — `fettle-bench`: repair benchmark scored on exported STL
  artifacts, pair booleans, end-to-end 100k/1M/2M/5M perf, `report`,
  `roundtrip`, and `e2e` (P1-B CLI pipeline).
- `crates/corpusgen` — deterministic synthetic defect corpus generator
  (`fettle-corpusgen`, wrapped by `scripts/gen-defects.sh`).
- `xtask` — `cargo xtask layers` build check.
- `fuzz/` — cargo-fuzz targets for STL, OBJ, PLY, 3MF parsers and the
  `.fettle` loader (`fuzz_fettle`).

## Build and test

Requires a Rust toolchain (edition 2024, stable).

```sh
cargo build --release --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo xtask layers
```

Or through the `Makefile`, which wraps these and the rest (`make help` lists
everything): `make build`, `make run`, `make test`, `make check`, `make bench`,
`make perf-check`, `make ui-workflow`, `make dist`, `make install`, and cross
builds such as `make build TARGET=x86_64-pc-windows-gnu` (`make platforms` shows
what is installed; see the `make help` output for the platform aliases).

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

## Phase 2 — modeling core (`fettle run`)

```sh
fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]
```

- `-o <dir>` is the base folder for relative `save`/`export` outputs (default:
  the script's folder; created if missing). **Input paths (D10):** absolute
  paths are used as-is; relative inputs (`import`, `open`, `image`, `font`)
  resolve against the script file's folder first, then against `-o <dir>` when
  given, so `save out/scene.fettle` with `-o work` followed by
  `open out/scene.fettle` in the same run finds `work/out/scene.fettle`.
  `--json` is cwd-relative.
- **Path display (D11):** result lines print relative paths as given or
  resolved-relative (e.g. `Saved scene: 1 object → work/out/scene.fettle.`),
  never absolute unless the script itself gave an absolute path.
- `--font-dir <dir>` is searched for bare `emboss` font names after the
  script-relative and `-o` lookups. Tests use
  `/usr/share/fonts/TTF/DejaVuSans.ttf`; invalid font content is an exit-1
  runtime error `cannot read font "<given>": not a valid TrueType/OpenType font.`
- Exit codes: `0` all commands succeeded; `1` a command failed at runtime
  (transactional: scene unchanged, earlier outputs stay; stdout ends
  `Script stopped at command k of n — k-1 commands run, 1 error.` with singular
  `1 command run` when k-1 is 1); `2` usage/script validation/IO/parse error
  (preflight runs before any command, stdout empty, one `error: ...` line on
  stderr).
- Framing: `fettle run — script.json (unit mm, N commands).` header (singular
  `1 command`), one result line per command (3MF notes indented two spaces after
  the import line), and `Script finished — N commands, 0 errors.` on success.
  Typography follows Phase 1 (D2): `—`, `×`, `→`, `−`, `mm³`, `—` ranges.
- Imported STL triangle soups are welded on import into an indexed manifold
  mesh (so `import` then `simplify` works on dense subdivided meshes such as a
  32×32-per-face grid cube; no repair pass is implied and broken meshes still
  report `Not watertight (run repair).`). `simplify` failures are reported as
  `mesh is not watertight — run repair first.` or `the mesh could not be
  simplified (kernel rejected it).`
- Script JSON: `{"version":1,"unit":"mm"|"cm"|"in","commands":[...]}`; every
  length is converted to mm; commands use `"cmd"` plus params and are strictly
  validated (unknown keys/commands, bad enums/hex/ranges and missing input
  files fail preflight with `command k: ...`). See `docs/phase2/ux.md` for the
  full schema. Supported commands: `import`, `add` (box, cylinder, sphere,
  cone, torus, wedge), `repair`, `duplicate`, `delete`, `select`, `move`,
  `rotate` (axis+degrees or Euler), `scale` (uniform or per-axis), `snap`
  (grid / vertex / centre), `group` / `ungroup` (nested), `boolean`
  (merge/subtract/intersect; ordered operands, primary = first, subtract =
  primary − union(rest); empty result removes operands honestly), `cut`
  (top/bottom/both; axis+offset or point+normal), `hollow` (offset or honest
  `sdf_fallback`; a wall that leaves no cavity — inner empty or `< 1e-4`
  relative volume reduction — fails at runtime with
  `wall thickness T mm leaves no cavity in "Name". Use a thinner wall.`;
  box20 t=2 passes as offset, t=9.9 passes as sdf_fallback, t≥10 fails),
  `simplify`, `emboss` (raised/engraved, face or plane; `size` is the **font em
  size in mm** (D9), glyphs scale proportionally; named faces are world-axis
  per D12: top +z, bottom −z, left −x, right +x, front +y, back −y), `settle`,
  `lithophane` (alias `relief`), `set-color`, `undo`, `redo`, `save`, `open`,
  `export`. References are names, `#id`, or `last`; selection is ordered with
  primary = first. Every mutating command is undoable and transactional.
- `--json <path>` writes `fettle.run-report/1` (`schema`, `script`, `unit`,
  `unit_scale_to_mm`, `status`, `commands_total/run`, `errors`,
  `failed_command`, per-command `{index,cmd,status,result,object_ids}` plus
  `inputs`/`empty` for booleans, final `scene` objects with column-major
  `transform` and world `bbox_mm` rounded to 3 decimals, `undo_depth`,
  `redo_depth`, `outputs` as relative display paths).

### Primitive construction and golden triangle counts

Default `segments = 32`; sphere `rings = 16`, torus `tube_segments = 16`.
Curved primitives apply a tiny analytic volume correction (2% residual error)
so default builds are within 1% of analytic volume while the error still
shrinks as segments grow; triangle counts follow the standard constructions
and are pinned by `crates/ops/tests/golden/`:

| Primitive | Triangles | Vertices | Golden (`crates/ops/tests/golden/`) |
|---|---|---|---|
| box `[w,d,h]` | 12 | 8 | `box_20`: 12 tris, 8 verts, 8,000.0 mm³ |
| wedge `[w,d,h]` | 8 | 6 | `wedge_20`: 8 tris, 6 verts, 2,000.0 mm³ |
| cylinder, `n` segments | 4n − 4 (32 → 124) | 2n | `cylinder_32`: 124 tris, 64 verts |
| cone (top_radius 0), `n` segments | 2n − 2 (32 → 62) | n + 1 | `cone_32`: 62 tris, 33 verts |
| cone frustum (top_radius > 0), `n` | 4n − 4 | 2n | — |
| sphere, `m` segments × `n` rings | 2m(n − 1) (32×16 → 960) | 2 + (n−1)m | `sphere_32x16`: 960 tris, 482 verts |
| torus, `m` segments × `n` tube | 2mn (32×16 → 1024) | mn | `torus_32x16`: 1024 tris, 512 verts |

Golden files cover every op (22 cases): transforms, booleans, cut top/bottom/
oblique, hollow offset + SDF fallback, emboss raised/engraved (skipped cleanly
when the test font is absent), settle, relief, simplify; run
`UPDATE_GOLDEN=1 cargo test -p fettle-ops --test golden` to regenerate.

### `.fettle` project container (version 1)

`.fettle` is a deterministic binary container holding a JSON scene graph and a
lossless little-endian mesh payload:

| Offset | Field |
|---|---|
| 0 | 8-byte magic `FETTLEP1` |
| 8 | `u64` LE `json_len` |
| 16 | `u64` LE `payload_len` |
| 24 | UTF-8 JSON scene graph (`json_len` bytes) |
| 24 + `json_len` | binary mesh payload (`payload_len` bytes) |

The JSON object starts `{"format":"fettle-project","version":1,"scene":{...}}`
and stores, in scene order: objects (`id`, `name`, `kind`, `parent`, `visible`,
`colour` as `#RRGGBB` or null, row-major 4×4 `transform`, `mesh` vertex/triangle
counts), groups (`id`, `name`, `parent`, `visible`, ordered `children`),
`selection`, `next_id` and name `counters`. The payload concatenates, per
object in the same order: `vertex_count × 3 × f64` LE (x, y, z bits, exact) then
`triangle_count × 3 × u32` LE indices. Writer emits version 1 only; save twice
is byte-identical; JSON serialisation uses exact float round-trip so save →
load → digest is identical. Loading rejects newer versions with the plain
`format version N ... this build supports up to 1` message, older/unknown
versions through the migration hook (`version 0` unsupported), corrupt/
truncated JSON, missing/truncated payload, trailing bytes, and absurd declared
lengths/counts (limits: 64 MB JSON, 512 MB payload, 100k objects, 50M vertices,
100M triangles). The `fuzz_fettle` cargo-fuzz target exercises the loader.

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

## Phase 3 — desktop app (`fettle-app`)

`crates/app` is the egui/eframe 0.37 + wgpu 30 desktop UI on top of the Phase 2
command engine. The UI is thin: **every scene mutation goes through
`fettle_scene::Engine` commands** (add, repair, move/rotate/scale, snap, group,
boolean, cut, hollow, simplify, emboss, settle, lithophane, colour, rename,
visibility, duplicate/delete, undo/redo, save/open/export); no geometry logic
lives in UI code.

```sh
cargo run --release -p fettle-app                 # real window (1280×800)
cargo run --release -p fettle-app -- --open model.fettle
cargo run --release -p fettle-app -- --smoke-frames 60 --screenshot /tmp/fettle.png
cargo run --release -p fettle-app -- --perf --tris 2000000 --frames 600 --json perf.json
cargo run --release -p fettle-app -- --perf --frames 30 --adapter llvmpipe --json llvmpipe.json
```

- **Layout:** top menu bar (`File` `Edit` `Add` `Combine` `Modify` `Help`),
  toolbar (`Import`, `Repair`, `Undo`, `Redo`, `Fit view`, `Shading: Flat`/
  `Smooth`, `Add Box/Cylinder/Sphere/Cone/Torus/Wedge`), left `Objects` panel
  (rows, group expand/collapse, `Show {name}` checkboxes, `primary` badge),
  right `Properties` panel (Name/Bounding box/Volume/Triangles, Position/
  Rotation/Scale fields, snapping controls, `Colour swatch` + `Hex colour`),
  bottom status bar (`Status`, `Repair summary`, `Diagnostics`: `idle | {tris}
  tris | {objects} objects` when idle, `{fps} fps · {ms:.1} ms | {tris} tris |
  {objects} objects` while rendering, tooltip `Renderer: {adapter}
  ({backend})`), central wgpu viewport.
- **Viewport:** offscreen wgpu render into an RGBA texture presented in egui
  (shares eframe's `RenderState`); world-space batched scene geometry with
  smooth normals, flat shading via screen-space derivatives, per-object colours,
  selection highlight, grid + 100 mm print-bed plane, origin axes; `+X/+Y/+Z`
  axis buttons; dimension overlay; CPU ray/triangle picking with correct
  occlusion (click selects, empty space deselects, Ctrl/Shift-click adds/removes
  with primary = first selected); translate/rotate/scale gizmo overlay with
  grid/vertex/centre snapping and numeric transform fields.

  **Navigation (Phase 3.1, default preset `Fusion 360` — product-owner scheme):**
  **LMB** never moves the camera: click selects, drag on a gizmo handle
  transforms, drag elsewhere is a rubber-band box select (L→R enclosed, R→L
  crossing, Shift/Ctrl adds). **RMB drag** orbits (constrained Z-up turntable
  about `camera.target`; horizontal = yaw, vertical = pitch, clamped ±89°,
  elevation == pitch); RMB click does nothing. **MMB drag** zooms (vertical
  in/out, cursor-anchored at the press point); **wheel** zooms to the cursor.
  **Shift+RMB** or **Shift+MMB** drag pans (cursor-anchored grab); **Shift+MMB
  click** sets the orbit pivot to the picked point (or ground-plane hit).
  **F6**, **double-click MMB**, **F** and `Fit view` fit all visible objects.
  Presets selectable in `Edit ▸ Preferences…`: `Fusion 360` (default), `Blender`
  (MMB orbit, Shift+MMB pan, Ctrl+MMB zoom), `SolidWorks` (MMB orbit, Ctrl+MMB
  pan, Shift+MMB zoom); wheel zoom, pivot click, LMB rules and fit are shared.
  The choice applies immediately, persists to `~/.config/fettle/settings.json`
  (`navigation_preset`: `fusion|blender|solidworks`), and the viewport hover
  hint reflects the active preset. Camera drags request continuous repaint so
  motion is paced by the display rather than pointer-event arrival.
- **Menus/dialogs (exact copy per `docs/phase3/ux.md`):** Import STL units
  (`mm`/`cm`/`in`, `Repair after import`), inline repair offer banner
  (`Repair now`/`Repair all`/`Skip`), `Repair report — "{name}"` (Before/After,
  per-issue lines, Result sentence, `Close`), `Export` (format/units/scope,
  live watertight warning with `Repair first` / `Export anyway` / `Cancel`),
  `Cut`, `Hollow`, `Simplify`, `Emboss`, `Image to Lithophane`, `Preferences`
  (`Navigation preset` dropdown + active-preset hint + `Applies immediately.`),
  `About`, `Save changes?`; all dialogs are modal (background disabled), `Esc`
  cancels, invalid numbers stay inline and never panic.
- **Async booleans:** operations over >20,000 selected triangles run on a worker
  thread (cloned engine + command execution); the status bar shows
  `Subtracting… {elapsed:.1} s` (`Merging…` / `Intersecting…` for the other
  ops) with `Cancel operation` while frames keep rendering, then the result
  command state is applied (or discarded on cancel). `async_progress()` returns
  the same formatted text, and `last_boolean_ms` records both sync and async
  completion times. Per-frame display values (watertight/repair summary,
  properties bbox/volume/triangles, viewport wireframes, renderer rebuild key)
  come from a per-change UI cache rebuilt only after a scene/selection command,
  so a selected 1M-triangle object costs O(1) per frame while an async op runs
  (independent harness: p95 UI step 0.45 ms during a 995,328-tri Subtract).
  Smaller booleans run synchronously.
- **Shortcuts:** Ctrl+Z undo · Ctrl+Y / Ctrl+Shift+Z redo · Ctrl+N new ·
  Ctrl+O open · Ctrl+S save · Ctrl+Shift+S save as · Ctrl+I import · Ctrl+E
  export · Ctrl+D duplicate · Delete/Backspace delete · Ctrl+A select all ·
  F6 / F fit view · Esc close dialog / clear selection.
- **File-dialog seam & automation:** `FileDialog` trait (native `rfd` in the
  real app; `QueueFileDialog` for tests). CLI: `--dialog-paths "p1;p2;..."`
  (or `FETTLE_DIALOG_PATHS`, repeatable `--dialog-path`), `--open <file>`,
  `--smoke-frames N --screenshot <png>` (bounded self-closing real window;
  exits 0 after saving the PNG), `--perf [--tris N] [--frames N] [--adapter
  substring] [--json path]` (stand-alone offscreen wgpu benchmark),
  `--fps-probe N [--stats path.json]` (continuous-repaint real-window probe for
  N frames, then exit 0) and `make fps-probe` (`APP_ARGS`, `PROBE_FRAMES`,
  `FPS_JSON`).
  `--stats <path>` writes `fettle.framestats/1` JSON (header: adapter, backend,
  device type/driver, present mode, desired latency, window size/scale, scene
  tris, objects, version, timestamp; summary: frames, elapsed, fps mean,
  interval p50/p95/p99/max, ui/submit p50/p95/max, over-budget %) and prints a
  `framestats:` line on stderr (works with `--fps-probe`, `--smoke-frames` and
  interactive runs, writing on exit). Render knobs: `--present-mode
  auto|fifo|mailbox|immediate` (default auto = AutoVsync), `--frame-latency 1|2`
  (default 1), `--gpu <substr>`, `--no-software` (exclude CPU/llvmpipe
  adapters). Recent files persist to `~/.config/fettle/recent.json` (max 8);
  preferences to `~/.config/fettle/settings.json`.
- **Public lib surface for headless harnesses (`egui_kittest`):**
  `FettleApp::new()` / `new_for_test()` / `Default`; `impl eframe::App` (real
  UI, drive with `Harness::builder().build_eframe(...)`); context entry
  `FettleApp::ui(&mut self, &egui::Context)` and `show(&mut self, &mut egui::Ui)`;
  `scene(&self)`, `engine(&self)`, `digest()` (full state digest),
  `scene_digest()` (canonical content digest: objects/groups/transforms/
  colours/meshes, excludes selection/counters/next_id), `queue_dialog_path()`,
  `frame_counter()`, `async_progress()`, `pick_at(x, y)` (viewport-local
  points, same ray/triangle path as clicks), `is_busy()`,
  `navigation_preset()`, `set_navigation_preset(NavPreset)`,
  `NavPreset::{Fusion360,Blender,SolidWorks}`, `resolve_nav(...)`, camera
  math (`Camera::eye/orbit/zoom_at/pan/fit`, `pick_point`, `ground_plane_hit`).
- **Perf (2026-12-16, RTX 3060 Ti, Vulkan, 2,000,000 tris, 1280×800, 600
  frames, offscreen-poll):** mean **0.997 ms**, p50 0.598 ms, p95 **1.898 ms**,
  max 2.937 ms → >1000 fps (gate ≥60 fps: mean ≤16.6 ms, p95 ≤20 ms). Raw
  samples: `docs/benchmarks/phase3-perf-run1.json`; notes:
  `docs/benchmarks/phase3-perf-run1.md`. llvmpipe CPU baseline (30 frames):
  mean 259.5 ms, p95 278.6 ms — `phase3-perf-llvmpipe-run1.json` (not gated).
  The "integrated graphics" clause is UNVERIFIED on this machine (no iGPU
  Vulkan device). Smoke: 3× 60-frame real-window runs exited 0 and wrote
  1280×800 PNGs (`docs/benchmarks/phase3-smoke-empty.png`,
  `phase3-smoke-open.png` with box+cylinder rendered on the grid).
- **Round 3 fixes:** advisory-only thin-wall repair now uses the D9
  `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning:
  thin walls …` line (status `Checked "{name}" — 1 warning, 0 issues to fix …`),
  clean repairs keep `Result: Already clean — 0 issues found. Checked {n}
  triangles; the model was not changed.`; corrupt STL reads report
  `the file is not a valid STL (truncated or corrupt). Try re-downloading it or
  re-exporting it from your modeling tool.` with no parser-internal detail.
- **Windowed frame-rate (Phase 3.1):** the old Diagnostics "fps" was a readout
  artifact — it averaged raw frame intervals including idle gaps. Diagnostics
  now uses 1 / mean of the last ≤30 intervals with dt ≤ 250 ms, shows `idle`
  after a gap (or fresh launch), and schedules a wake-up so it falls back to
  `idle` after 500 ms without frames. `--fps-probe` measures the real windowed
  loop with continuous `request_repaint`; two 600-frame probes on this machine
  (RTX 3060 Ti, Vulkan, box+cylinder fixture) reported:
  on the 200 Hz output path — **199.4 fps**, interval p50 5.0 ms / p95 5.1 ms,
  UI p50 0.18 ms, submit p50 0.07 ms; on the 60 Hz output path — **60.1 fps**,
  interval p50 16.7 ms / p95 16.9 ms (max 30.4 ms), UI p50 0.23 ms, submit p50
  0.10 ms. Both pass `check_framestats.py --gate` (fps ≥57, interval p95
  ≤20 ms, over-budget ≤5%, UI p50 ≤1 ms / p95 ≤3 ms). `target/fps.json` is the
  latest `fettle.framestats/1` artifact.
- **Known limits (Phase 3.1):** the human 10-tester study is deferred to Phase 4
  beta (UX proxy checklist is the Phase 3 gate); the integrated-graphics 60 fps
  clause and the user's own display field probe remain UNVERIFIED here (no iGPU
  Vulkan device; probe output depends on which monitor the window opens on);
  gizmo drag uses screen-space axis projection with 15° rotation steps; dialog
  bodies are not scrollable (a kittest pointer-hit issue with ScrollArea inside
  Modal); STL units apply a separate Scale command after import; per-object
  "instancing" is implemented as one batched world-space vertex/index buffer
  rebuilt when the scene version or shading changes; `--open` currently opens
  `.fettle` projects only; vendor extras (Blender Home/NumpadPeriod fit/Alt+MMB
  pivot, SolidWorks Spacebar View Selector, Fusion stock mapping) are not
  shipped; `Fusion 360` follows the product-owner scheme (RMB orbit, MMB/wheel
  zoom), not Autodesk's stock-install defaults.

## Fuzzing

```sh
# Full smoke: 20,000 libFuzzer execs per target (needs nightly + cargo-fuzz;
# falls back to the deterministic mutation smoke test otherwise)
scripts/fuzz-smoke.sh          # includes fuzz_fettle (loader), 20k execs each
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
