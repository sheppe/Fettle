<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-lockup-dark.png">
  <img src="assets/brand/logo-lockup-light.png" alt="Fettle" width="360" height="96">
</picture>

# Fettle

**Repair. Reshape. Print.**

Fettle is an open-source (MIT) desktop tool for fixing, combining, and making small edits to 3D-printable models — an honest mesh-repair and light-modeling workbench in the spirit of Microsoft 3D Builder. It is a native Rust app (egui + wgpu) with a headless CLI for scripts and benchmarks.

> **Status: 0.2.0 preview (beta).** The app, CLI, and modeling core are feature-complete for the 0.2.0 series. **v1.0** follows the human beta field trial (see [docs/releases/v1.0.0.md](docs/releases/v1.0.0.md) and [docs/phase4/PHASE4_REPORT.md](docs/phase4/PHASE4_REPORT.md)). No telemetry: Fettle makes no network calls.

**Homepage:** https://sheppe.github.io/Fettle/
**Support:** https://ko-fi.com/sheppe

![Fettle desktop app with a box and cylinder on the print bed](docs/images/hero.png)

## What it does

- **Import** STL (binary + ASCII), OBJ, PLY (ASCII/binary, colours), and 3MF (multi-item, colours, production-extension paths).
- **Repair** broken meshes with a plain-language report: what was found, what was fixed, and what could not be fixed. No silent successes — a mesh with remaining issues is never called printable.
- **Combine** two or more solids with **Merge**, **Subtract**, and **Intersect** (the primary — first selected — is kept; it shows a `primary` badge).
- **Build and edit**: six primitives, move/rotate/scale gizmo + numeric fields + snapping, Cut, Hollow, Simplify, Emboss text, Settle on a face, Image to Lithophane, colour.
- **Export** STL, OBJ, and 3MF with units and scope, with a watertight repair check before writing.
- **Projects**: save and reopen `.fettle` scenes (objects, groups, transforms, colours, meshes).
- **Headless CLI**: `fettle repair`, `combine`, `convert`, and scripted `fettle run` for repeatable workflows.
- **Comfortable navigation**: three selectable presets (`Fusion 360` default, `Blender`, `SolidWorks`); LMB never moves the camera; cursor-anchored zoom; fit-all-visible.
- **Second feedback round**: preference `Invert vertical camera motion (pan & orbit)` (default on; flips vertical pan and orbit, zoom unaffected), plain **M**/**R**/**S** Move/Rotate/Scale shortcuts, live gizmo preview with one undo step, iterative deep repair (`Try deep repair (slower)` / `--deep`) for hard meshes, spinner + phase progress for imports/repairs, proportional `Lock proportions` scale link (centre-handle-only scale gizmo while linked), GPU-side transforms keeping large-model drags responsive, and auto deep repair in `combine`.
- **Honest diagnostics**: `idle | …` when quiet, `{fps} fps · {ms} ms | …` while rendering, with `--fps-probe`/`--stats` for real measurements.

## Why Fettle

- **Honest by construction.** Repair and export reports never call a mesh fixed while issues remain; warnings (thin walls, disconnected pieces) are labelled as warnings and counted separately.
- **Local and private.** Everything runs on your machine — no accounts, no cloud, no telemetry, no network code in the app. Your models are ordinary files on disk.
- **One command engine, two surfaces.** Every UI action goes through the same transactional command engine as the headless CLI, so what you do interactively can be reproduced in a `fettle run` script or benchmark.
- **Built for 3D-printing reality.** STL is unitless, 3MF files are often messy, and slicers are unforgiving: Fettle asks about STL units, tolerates incomplete 3MF packages, and checks watertightness before export.

## Recent updates

- **Honest self-intersection checks on large meshes** — repair checks intersecting faces on meshes up to 2,000,000 triangles and reports remaining pairs as blocking issues, so a mesh is never called `Repaired` while any remain.
- **Local seam-zone rebuild (`remesh_seam_zones`)** — small, localized overlapping-seam defects on closed meshes are rebuilt from a clean internal reference, validated for watertightness, shell count and volume, and rolled back on any mismatch. A 24,918-triangle model now repairs fully clean: `Repaired — 2 found, 2 fixed, 0 remaining`, 24,858 tris, 0 intersecting pairs, 0 non-manifold vertices, ~2.1 s.
- **Deep repair closes residual topology** — remaining bowtie vertices are split at deep finalization when everything else is topologically closed (`complete_bowtie_splits`). A 1.6M-triangle model now ends topologically watertight (0 non-manifold vertices, 0 boundary/non-manifold edges) with 1,029 intersecting pairs still reported blocking: `Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.` Never called clean — a pair-free result for dense-pair meshes like this one is recorded research R&D.
- **Bowtie splits no longer add intersecting pairs** — each moved fan is validated against the face-pair checker before it is applied; a vertex with no safe placement stays unsplit and is reported honestly. Thin-wall advisories still appear on closed meshes with residual bowties.
- **Deep repair says why it stopped** — a no-progress stop ends with an honest `Note: deep repair stopped after N rounds — no further progress: …`, and the JSON report carries `deep.stopped` (`clean`, `no_progress`, `round_budget`, `time_budget`).
- **Repair cancels cleanly** — `Cancel operation` works for Repair, Deep repair and large Import (not just Simplify and Boolean): `Cancelled. Scene unchanged.`, with the scene, selection and undo untouched. While a deep repair runs from the repair report dialog, the progress card stays visible and clickable above the dialog and the dialog's retry button is disabled.
- **Dialogs never clip their buttons** — every dialog scrolls its body with a fixed action footer, fits the window, and shows inline errors above the buttons; the Export dialog now shows the destination in a live `Save to` row and the status bar.
- **Lithophane from the start screen** — the empty-scene start card now offers `Make a lithophane…` (same defaults and dialog as `Modify ▸ Image to Lithophane…`).
- **Honest selection summary** — after a repair report with blocking issues, the summary reads `Repair: "{name}" — 1 issue remaining (self-intersection)` instead of `watertight`, and multi-select excludes it from the watertight count.

See the [CHANGELOG](CHANGELOG.md) for the full list.

## Install

Prebuilt packages are attached to GitHub Releases when published: Linux tarball, AppImage, and Flatpak (built against `org.freedesktop.Platform` 26.08 and verified with `flatpak run org.fettle.Fettle --version` plus a GUI smoke run — a local `make package-flatpak` needs `org.freedesktop.Sdk//26.08` installed; see [docs/releases/v1.0.0.md](docs/releases/v1.0.0.md) and `packaging/flatpak/`), Windows MSI and portable zip, and macOS unsigned DMG — see [docs/releases/v1.0.0.md](docs/releases/v1.0.0.md) for per-platform notes. Windows and macOS artifacts are built by the release CI workflow; macOS builds are unsigned for now.

### Build from source

Requires a stable Rust toolchain (edition 2024). On Linux you also need the usual desktop/wgpu system libraries and a Vulkan or GL driver.

```sh
make build            # release-build fettle-app, fettle, fettle-bench, fettle-corpusgen
make run              # launch the desktop app (1280×800)
# or directly:
cargo build --release --workspace
./target/release/fettle-app
./target/release/fettle --help
```

`make install` copies `fettle` and `fettle-app` to `~/.local/bin` (override with `PREFIX=`). `make help` lists build, test, benchmark, UI-verification, and packaging targets.

## Quick start

```sh
make build && make run
```

1. Click **Import** and choose an STL/OBJ/PLY/3MF file (STL asks for units — `mm` is the default).
2. If the model is not watertight, click **Repair now** and read the **Repair report** (`Found` / `Fixed` / `Could not fix` / `Result`), then **Close**.
3. Click **Add Cylinder**, then select the imported object row in **Objects**, Ctrl+click `Cylinder 1`, and choose **Combine ▸ Subtract**.
4. Open **File ▸ Export…**, pick a format/units/scope, and click **Export** (Fettle warns if the mesh is not watertight).
5. Optional: open **Edit ▸ Preferences…** to switch the navigation preset (`Fusion 360`, `Blender`, `SolidWorks`).

Full instructions live in the [user guide](docs/user-guide.md).

![Fettle with the result of a repaired and edited model](docs/images/workflow.png)

## Navigation presets

`Edit ▸ Preferences…` → **Navigation preset** (applies immediately, remembered in `~/.config/fettle/settings.json`). All presets share LMB rules (click select, Ctrl/Shift+click add/remove, drag on gizmo handle = transform, drag elsewhere = rubber-band box select — **LMB never moves the camera**), `Shift+MMB click` = set orbit pivot, and `F6` / double-click MMB / `F` / toolbar `Fit view` = fit all visible objects.

| Preset | Orbit | Pan | Drag zoom | Wheel | Hover hint |
|---|---|---|---|---|---|
| **Fusion 360** (default) | RMB drag | Shift + RMB drag (or Shift + MMB drag) | MMB drag | zoom to cursor | `Navigate: RMB orbit · MMB/wheel zoom · Shift+drag pan · F6 fit.` |
| **Blender** | MMB drag | Shift + MMB drag | Ctrl + MMB drag | zoom to cursor | `Navigate: MMB orbit · Shift+MMB pan · Ctrl+MMB zoom · wheel zoom · F6 fit.` |
| **SolidWorks** | MMB drag | Ctrl + MMB drag | Shift + MMB drag | zoom to cursor | `Navigate: MMB orbit · Ctrl+MMB pan · Shift+MMB zoom · wheel zoom · F6 fit.` |

Fettle applies cursor-anchored zoom in every preset (Blender and SolidWorks vendor defaults differ; documented in [docs/phase3-fix1/research.md](docs/phase3-fix1/research.md)). See the [user guide](docs/user-guide.md#navigation) for orbit/pivot/fit details.

## CLI quick examples

```sh
# Repair a mesh and write a plain-language report (no -o = report only)
./target/release/fettle repair broken.stl -o fixed.stl --json report.json

# Boolean operations: subtract cuts b out of a
./target/release/fettle combine body.stl hole.stl --op subtract -o cut.stl
./target/release/fettle combine a.stl b.stl --op merge -o merged.stl

# Convert formats (colours preserved for 3MF/PLY targets)
./target/release/fettle convert model.stl -o model.3mf

# Scripted modeling (import, primitives, booleans, cut, hollow, emboss, export…)
./target/release/fettle run tools/verify/phase2/scripts/full_workflow.json -o out --font-dir /usr/share/fonts/TTF

# Real-window frame-rate probe with JSON stats
./target/release/fettle-app --open model.fettle --fps-probe 600 --stats target/fps.json
```

Exit codes: `0` success, `1` remaining issues or a runtime command failure, `2` usage/IO/parse error. Full command reference: [docs/user-guide.md#headless-cli](docs/user-guide.md#headless-cli) and [docs/development.md](docs/development.md).

## Development quickstart

```sh
make help             # all build / test / benchmark / UI / packaging targets
make test             # cargo test --workspace (unit + widget tests)
make check            # fmt-check + clippy -D warnings + layers + tests
make bench-check      # corpus repair/boolean/perf gates vs the regression baseline
make ui-workflow      # 69-check full modeling workflow through real widgets
make fps-probe        # real-window frame-rate probe → target/fps.json
```

Deep technical reference — architecture, benchmarks, fuzz targets, corpus scripts, CI, the full `fettle run` command/schema reference, golden counts, and the `.fettle` container format — lives in [docs/development.md](docs/development.md).

## Project layout

| Path | What it is |
|---|---|
| `crates/app` | Native desktop UI: egui/eframe 0.37 + wgpu 30 viewport, gizmos, dialogs, navigation presets |
| `crates/cli` | Headless `fettle` binary: `repair`, `combine`, `convert`, `run` |
| `crates/scene` | Scene graph, transactional command engine (undo/redo), `.fettle` container, script runner |
| `crates/geom` | Mesh data structures, welding, topology/defect diagnostics, strict-watertight check |
| `crates/io` | STL, OBJ, PLY, 3MF readers/writers with hostile-input guards |
| `crates/kernel` | `manifold-rust` wrapper: booleans, simplify, SDF meshing |
| `crates/repair` | Repair pipeline, wall-thickness check, plain-language repair report |
| `crates/ops` | Primitives, transforms/snap, cut, hollow, emboss, settle, lithophane |
| `crates/bench` | `fettle-bench`: repair/pair/perf/e2e benchmarks and regression scoring |
| `crates/corpusgen` | Deterministic synthetic defect-corpus generator |
| `xtask` | `cargo xtask layers` architecture check (core crates stay UI-free) |
| `fuzz/` | cargo-fuzz targets for STL/OBJ/PLY/3MF/`.fettle` plus `fuzz_repair` |
| `scripts/` | Corpus fetch/generation, fuzz smoke/campaign, benchmark regression helpers |
| `tools/verify/` | Independent verification harnesses and checkers |
| `docs/` | User guide, development reference, phase reports, benchmarks, release notes |

## Documentation

- [Project homepage](https://sheppe.github.io/Fettle/) — features, screenshots, recent updates, and install links.
- [User guide](docs/user-guide.md) — installing, every dialog and feature, navigation presets, shortcuts, CLI reference, troubleshooting.
- [Development reference](docs/development.md) — architecture, build/test/bench, corpus, fuzzing, CI, full `fettle run` schema and `.fettle` format.
- [CHANGELOG](CHANGELOG.md) — release history and the v1.0.0 draft.
- [v1.0.0 release notes (draft)](docs/releases/v1.0.0.md).
- Phase reports: [Phase 0](docs/phase0/PHASE0_REPORT.md) · [Phase 1](docs/phase1/PHASE1_REPORT.md) · [Phase 2](docs/phase2/PHASE2_REPORT.md) · [Phase 3](docs/phase3/PHASE3_REPORT.md) · [Phase 3.1](docs/phase3-fix1/PHASE3_FIX1_REPORT.md) · [Phase 4](docs/phase4/PHASE4_REPORT.md).
- Benchmarks: [Phase 0 baseline](docs/benchmarks/phase0-run2.md) · [Phase 1](docs/benchmarks/phase1-run2.md) · [Phase 3 perf](docs/benchmarks/phase3-perf-run1.md).
- [Phase 4 report](docs/phase4/PHASE4_REPORT.md) · [Phase 4 findings](docs/phase4/findings.md) · [Phase 4 research](docs/phase4/research.md).

## Status & roadmap

- **Now (0.2.0 preview):** Phase 0–3.8 fixes (fix1–fix16) are complete and independently verified: repair/combine/modeling core, all four formats, the desktop app with navigation presets and Preferences, `--fps-probe`/`--stats`, the headless CLI, and complex-model operations (Simplify, Hollow, Cut, Emboss working on 1.68M-tri meshes). The workspace version stays `0.2.0` until the beta closes.
- **Next (v1.0):** the human beta field trial (crash-free rate, measured repair success, data-loss check), final packaging on GitHub Releases, and the v1.0.0 tag. See [docs/releases/v1.0.0.md](docs/releases/v1.0.0.md).
- **Later (post-v1, not committed):** mirror/duplicate/smooth polish, wall-thickness visualization, 3MF production-extension read-through, `.fettle` ↔ CLI scripting, MCP server, web build, translations.
- **Known limits today:** the human beta field trial is pending (the v1.0 gate); Windows/macOS binaries are produced by CI and not run on the Linux reference machine; the macOS DMG is unsigned; integrated-graphics 60 fps is unverified on the reference machine; the human usability study is deferred; vendor-specific navigation extras are not shipped beyond the three presets; gizmo screen-space rotation uses 15° steps (use numeric fields for exact values); STL units are applied as a separate scale step after import; `--open` opens `.fettle` projects only (import STL/OBJ/PLY/3MF from the app or CLI); dense self-intersection clusters on large meshes (for example a 1.6M-triangle model) cannot yet be fully cleaned — repair reports them honestly as blocking; `--fps-probe`/`--stats` are host-only instrumentation modes; the app has no telemetry and makes no network calls. See the [project homepage](https://sheppe.github.io/Fettle/) and [CHANGELOG](CHANGELOG.md) for the latest verified changes. Run `fettle-app --fps-probe 600 --stats out.json` to check pacing on your own display.

## Beta & feedback

The 0.2.0 preview is the beta build. The **v1.0 gate** is a human field trial — 50 users from 3D-printing communities, ≥95% crash-free sessions, ≥85% measured repair success, and 0 P0 data-loss bugs. Fettle has **no telemetry** and makes no network calls; beta data comes only from voluntary issue-form reports (crash yes/no + repair outcome) and optional attached models or report JSON. See the [beta plan](docs/phase4/BETA_PLAN.md) for recruitment, metric definitions, and triage, and use the [bug report template](.github/ISSUE_TEMPLATE/bug_report.yml) / [feature request template](.github/ISSUE_TEMPLATE/feature_request.yml). The v1.0 tag is published only after the beta gate passes.

## Contributing

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md) for build/test expectations, coding conventions, and the pull-request process. Please read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) and report vulnerabilities per [SECURITY.md](SECURITY.md). Beta feedback is collected through the issue templates (crash yes/no + repair outcome) with no telemetry.

## Support

Fettle is free and open source (MIT), built and maintained in the open. If it saves you time, you can support development on [Ko-fi](https://ko-fi.com/sheppe). Bug reports and feature requests are just as welcome and equally valuable — open an issue with the [issue templates](https://github.com/sheppe/Fettle/issues/new/choose) or see [Contributing](#contributing).

## License

MIT — see [LICENSE](LICENSE).
