# Contributing to Fettle

Thanks for helping make Fettle a reliable open-source tool for fixing and editing 3D-printable models. Contributions are MIT-licensed; by opening a pull request you agree to license your contribution under the repository's MIT license.

## Development setup

- Install a recent Rust **stable** toolchain (edition 2024) with `rustfmt` and `clippy`, plus Python 3 for the repository scripts.
- Optional: `cargo-fuzz` 0.13.2 + a nightly toolchain for fuzzing, `flatpak-builder` for the Flatpak, ImageMagick for Windows icon conversion, and the platform tools for native packaging (WiX on Windows, `sips`/`iconutil`/`hdiutil` on macOS).
- Build and run:

```sh
make help                 # list every helper target
make build                # release-build app, CLI, bench and corpus generator
make run                  # launch the desktop app
make cli ARGS="--help"    # run the CLI
```

`make` wraps the same commands as plain Cargo if you prefer: `cargo build --release`, `cargo test --workspace`, etc.

## Repository map

| Crate / path | Purpose |
|---|---|
| `crates/geom` | Vectors, matrices, meshes, primitives, diagnostics and watertightness predicates |
| `crates/io` | STL/OBJ/PLY/3MF readers and writers, limits, hostile-input handling |
| `crates/kernel` | Boolean kernel wrapper (manifold-rust) and validation helpers |
| `crates/repair` | Repair pipeline and honest repair report (`fettle-repair`) |
| `crates/ops` | Modeling operations: booleans, cut, hollow, simplify, emboss, settle, lithophane |
| `crates/scene` | Scene graph, command engine, undo/redo, project format, script runner |
| `crates/cli` | `fettle` command-line binary: `run`, `repair`, `convert`, `report`, `restore` |
| `crates/bench` | `fettle-bench` benchmark, corpus and round-trip harness |
| `crates/corpusgen` | Offline synthetic defect-corpus generator |
| `crates/app` | egui/eframe + wgpu desktop app (`fettle-app`), navigation, dialogs, viewport |
| `xtask` | Repository tasks (`cargo xtask layers`) |
| `fuzz` | libFuzzer targets (`fuzz_stl`, `fuzz_obj`, `fuzz_ply`, `fuzz_3mf`, `fuzz_fettle`, `fuzz_repair`) |
| `scripts` | Build/check/bench/fuzz/package helper scripts |
| `packaging` | Linux desktop entry + Flatpak manifest/metainfo, Windows WiX, macOS Info.plist |
| `docs` | User guide, development reference, phase charters/reports, benchmark evidence |
| `tools/verify` | Independent verification harnesses and checkers (tester-owned) |

### Layer rule

`cargo xtask layers` enforces that the core crates never depend on UI crates or `egui`/`eframe`/`wgpu`/`winit`. Put geometry/model/IO logic in the core crates, not in `crates/app`; the UI must mutate the scene only through `fettle_scene::Engine` commands.

## Checks, tests and gates

Run these before pushing (CI runs the same on Linux, Windows and macOS):

```sh
make check                # fmt-check + clippy (-D warnings) + layers + license + workspace tests
make bench-check          # synthetic corpus benchmark + regression gate vs phase0 baseline
make ui-workflow          # real-widget UI workflow through the independent harness (69 checks)
make fps-probe            # real-window frame-rate probe -> target/fps.json
make license              # SPDX headers + Cargo.toml license + LICENSE check
make release-check        # automatable pre-tag checks (fmt, lint, layers, license, tests)
```

- `cargo fmt --all` / `cargo clippy --workspace --all-targets -- -D warnings` are required to pass.
- All tests live in the workspace: `cargo test --workspace`. Golden repair, property, hostile-input and CLI end-to-end tests must stay green; every bug fix should add a regression test.
- The Phase 0 benchmark scoreboard is the permanent regression suite: repair or IO changes must not lower the gates measured by `fettle-bench all --e2e` (G1 repair, G2 perf, G3 booleans, G4 honesty, P1-B end-to-end) and `scripts/check-bench-regression.py`.
- UI changes: run `make ui-harness CASE=...` (see `make ui-cases`) and keep the `docs/user-guide.md` strings in sync with `docs/phase3/ux.md`; the UI is driven through `fettle_scene::Engine` commands.
- Every `.rs` file under `crates/`, `xtask/` and `fuzz/` must start with `// SPDX-License-Identifier: MIT` (line 1, or line 2 after a shebang). `scripts/check-license-headers.py --fix` adds missing headers.
- Fuzzing: `make fuzz` runs the short six-target smoke; `make fuzz-campaign FUZZ_MINUTES=60` runs the parallel libFuzzer campaign and writes summaries under `target/fuzz-campaign-<UTC>/`. Any crash artifact is a bug: minimise with `cargo +nightly fuzz tmin <target> <artifact>`, fix it, and add a regression test.

## Commit and pull-request expectations

- Keep commits small and coherent; use conventional-commit-style subjects (`fix(io): …`, `feat(app): …`, `docs: …`, `test: …`) and explain the *why* in the body.
- One logical change per pull request; include tests for behaviour changes and update the user guide/changelog when the user-visible surface changes.
- Never commit build outputs, downloaded binaries, fuzz corpus/artifacts, or user models; scratch output belongs under `target/` or `dist/` (both gitignored).
- Do not edit files owned by another role in a coordinated round (e.g. `tools/verify/**` is tester-owned; README/docs have their own owners during a phase); keep changes inside the paths your task owns.
- Report security issues privately as described in `SECURITY.md`, not in public issues or pull requests.
- By contributing, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
