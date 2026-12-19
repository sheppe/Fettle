# Changelog

All notable changes to Fettle are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses semantic versioning once v1.0 ships.

## [Unreleased] — v1.0.0 (draft, unreleased)

The v1.0.0 tag is intentionally held until the human beta field trial closes (50 users; ≥95% crash-free sessions; ≥85% measured repair success; 0 P0 data-loss bugs). Until then the workspace version remains `0.1.0`. See `docs/releases/v1.0.0.md` for the release-notes draft and `docs/phase4/PHASE4_REPORT.md` for what is verified vs. human-owned.

### Added

- **Repair, combine & modeling core:** plain-language repair pipeline (welding, hole filling, orientation, non-manifold cleanup, bowtie split, overlapping-shell merge) with honest `Found`/`Fixed`/`Could not fix`/`Result` reports; advisory wall-thickness check; n-ary Merge/Subtract/Intersect; six primitives; transforms and snapping; Cut; Hollow (offset + SDF fallback); Simplify with a 1% volume guard; Emboss (raised/engraved); Settle; Image to Lithophane; colours; the deterministic `.fettle` project container.
- **File formats:** STL (binary/ASCII), OBJ, PLY (ASCII/binary, colours), and 3MF (multi-item, colours, production-extension paths) with hostile-input guards; format conversion preserving colours for 3MF/PLY targets.
- **Desktop app:** eframe 0.37 + wgpu 30 UI on a thin command-engine seam — panels, viewport with picking and gizmos, async booleans with progress/cancel, undo/redo, all dialogs with exact plain-language copy, exact diagnostics, first-exposure 11-interaction workflow.
- **Navigation presets & Preferences:** `Fusion 360` default (owner scheme: RMB orbit, MMB/wheel zoom, LMB never moves the camera with rubber-band box select, Shift+drag pan, Shift+MMB click pivot, F6/F/double-click MMB/toolbar fit); `Blender` and `SolidWorks` presets; `Edit ▸ Preferences…` dialog with immediate apply, exact per-preset hints, and persistence to `~/.config/fettle/settings.json` (missing/corrupt falls back to Fusion 360).
- **Windowed frame-rate instrumentation:** `fettle-app --fps-probe <N> --stats <path.json>` producing `fettle.framestats/1`, render knobs (`--present-mode`, `--frame-latency`, `--gpu`, `--no-software`), and corrected Diagnostics readout (`idle | …` vs `{fps} fps · {ms} ms | …`, `Renderer: {adapter} ({backend})` tooltip).
- **Headless CLI:** `fettle repair`, `combine`, `convert`, and scripted `fettle run` with strict preflight, transactional execution, `--json` reports (`fettle.repair-report/1`, `fettle.convert-report/1`, `fettle.run-report/1`), exit codes 0/1/2.
- **UI feedback round 2:** `Preferences` checkbox `Invert pan (up-down)` (default on, persisted as `invert_pan`, applies to all presets); plain **M/R/S** Move/Rotate/Scale shortcuts with toolbar tooltips `Move — M` / `Rotate — R` / `Scale — S` and status lines `Move mode.` / `Rotate mode.` / `Scale mode.`; live gizmo transform preview committing one undo step on release (Esc mid-drag cancels the gesture, restores the pose, leaves selection/undo unchanged, and shows `Drag cancelled.`); iterative deep repair offered as `Try deep repair (slower)` in the repair report (dialog re-renders in place; CLI `fettle repair --deep [--max-rounds N] [--max-time S]`; report gains `deep: {rounds, watertight, elapsed_s}`); status-bar spinner + phase progress (`Importing… 42%`, `Repairing… 60%`, `Deep repairing… 1/5 rounds · 12.4 s`); scale locking (per-axis `Lock X`/`Lock Y`/`Lock Z` in Phase 3.2, replaced by the proportional `Lock proportions` link in Phase 3.3) and invalid-input error `Scale factors must be positive numbers.`; `combine` auto-deep-repair note `Deep repair was used for {input name}.` and (when shipped) voxel fallback note `Exact boolean failed — used voxel fallback (grid 0.1 mm; some detail loss).`
- **Phase 3.3 — drag performance & proportional scale link:** object transforms (move/rotate/scale) now apply on the GPU with cached mesh buffers, so live gizmo drags stay responsive on large meshes while the rendered result, selection, colours and normals are unchanged; `Lock proportions` checkbox replaces the per-axis `Lock X`/`Lock Y`/`Lock Z` locks — when on, editing any scale axis multiplies all three by the same factor (ratios preserved, e.g. `(2.0, 1.0, 1.0)` X 2.0→4.0 gives `(4.0, 2.0, 2.0)`), the scale gizmo shows only the centre uniform handle (clicking where a hidden per-axis handle used to be hints `Lock proportions is on — use the centre handle.`), and status reads `Scaled "{name}" (uniform) — factor {factor:.2}.`; default off, session-scoped, unlocked per-axis scaling and `Scaled "{name}" ({axes}) — factor {factor:.2}.` unchanged.
- **Phase 3.4 — drag-and-drop import:** dropping files from the file manager onto the real app window now works — while files hover over the window an overlay shows `Drop to import` / `Drop {n} files to import` (suppressed while a modal dialog is open); dropped `.stl`/`.obj`/`.ply`/`.3mf` files add to the existing scene and import directly at millimetres with no units dialog (`Imported "{name}" — {n} tris ({ext}).`); dropped `.fettle` projects open via the existing dirty-guard flow (`Project opened — {n} dropped model files skipped.` for mixed drops); unsupported files are skipped with `Unsupported file: {name} (supported: .stl, .obj, .ply, .3mf, .fettle).`; drops are capped at 32 files (`{n} more files ignored (32-file drop limit).`); drops are ignored while a modal dialog is open.
- **Hardening & release tooling:** cargo-fuzz targets for every parser/loader plus `fuzz_repair` and the multi-target campaign runner (`scripts/fuzz-campaign.sh`); bounded campaign run of **360,000 executions across all six targets with 0 crashes** after fixing a real conflicting-loop CDT panic found by `fuzz_repair` (regression test `crates/repair/tests/fuzz_regression.rs`); SPDX headers and checker; 3-OS CI matrix, bench-regression and fuzz-smoke jobs; cargo-dist configuration and platform packaging (Linux tarball/AppImage/Flatpak, Windows MSI/zip, macOS DMG); community files and issue/PR templates; user guide, development reference, this changelog, release notes.

### Changed

- Replaced the initial LMB-orbit navigation with the Fusion-360-style default preset (LMB never moves the camera); fixed the Z-up turntable orbit/pitch math and added visible per-preset hover hints.
- README is now user-first; the deep technical reference moved to `docs/development.md`; a full `docs/user-guide.md` covers every dialog, shortcut, preset and CLI command.
- Diagnostics no longer averages idle gaps into the frame-rate readout.
- Gizmo drags preview the actual model live every frame and commit one undo step on release; M/R/S switch Move/Rotate/Scale mode; `Lock proportions` links scale axes proportionally (centre-handle-only scale gizmo while linked; unlocked per-axis scaling unchanged) and invalid scale factors show `Scale factors must be positive numbers.`; `combine` auto-runs deep repair when the normal repair pass leaves blocking issues.

### Fixed

- Drag-and-drop now runs in the real eframe window (previously only the test/smoke entry handled dropped files), and the drop overlay appears while files are hovered rather than flashing after the drop.
- Panning up/down now follows the owner-requested default direction (`Invert pan (up-down)` on, applied to every preset) and can be restored to the previous direction in Preferences; the choice persists in `settings.json`.
- Large broken meshes that the single repair pass leaves with blocking issues are retried by deep repair instead of failing at the repair gate in `combine`; non-converging cases still report remaining issues honestly.
- Scale locks prevent accidental scaling on one or two axes from both Properties fields and the gizmo; gizmo drag previews update before release while keeping a single undo step.
- Cross-platform tests: DejaVu Sans is bundled at `assets/fonts/DejaVuSans.ttf` (DejaVu Fonts license) so the emboss, golden and UI/CLI workflow tests run on Linux, macOS and Windows instead of panicking or skipping when `usr/share/fonts` is absent; CI now runs `cargo test --workspace --no-fail-fast` and annotates each failing test on the run summary.
- Vertical camera orbit no longer swings sideways (pitch now applies in the Z-up turntable frame; eye elevation equals pitch; ±89° clamp).
- Advisory-only repairs use the D9 wording `Result: Checked — 1 warning, 0 issues to fix.` on the status line and in the repair report (never `Already clean` when a warning exists).
- Corrupt STL reads report the exact plain-language sentence with no parser-internal detail: `the file is not a valid STL (truncated or corrupt).`
- Async progress labels read `Subtracting… {elapsed:.1} s` / `Merging…` / `Intersecting…`; the async frame-cost UI cache keeps interaction smooth while large booleans run.
- Empty-stack undo/redo are clean no-ops; IO errors use plain copy with a fix hint; `.fettle` newer/corrupt projects report actionable messages.
- **Cross-platform golden digests:** the golden-mesh hash quantises vertex coordinates to 0.001 mm before hashing, so libm ULP differences in curved primitives (e.g. `cylinder_32`) no longer produce different digests on Linux, macOS and Windows; golden records regenerated.
- **Fonts on every OS:** the UI glyph fallback (DejaVu Sans for `▸ ▾ × → − mm³`) is now embedded in the binary instead of being read from Linux-only `/usr/share/fonts` paths, so macOS and Windows render the same symbols; the Emboss dialog defaults to a font that exists on the platform (system font, else the bundled DejaVu Sans written to a temp folder) instead of a hard-coded Linux path.

## [0.1.0] - 2026-12-17

Preview release (beta) of the completed Phase 0–3.1 milestones:

- **Phase 0 — feasibility:** repair pipeline and benchmark corpus — 310/310 synthetic defect cases repaired to strict watertight within 1% volume error, plus 200 real Thingi10K models; decision to build.
- **Phase 1 — core foundation:** STL/OBJ/PLY/3MF IO with hostile guards; headless `fettle` CLI (`repair`, `combine`, `convert`) with plain-language reports and `--json`; wall-thickness advice; simplify guard; cargo-fuzz targets; CI benchmark regression gate.
- **Phase 2 — modeling core:** scene graph and transactional command engine; primitives, transforms, snapping, groups; n-ary booleans; cut, hollow (offset + SDF fallback), simplify, emboss, settle, lithophane, colour; `.fettle` project format v1; scripted `fettle run` with 25+ commands and `fettle.run-report/1`.
- **Phase 3 — desktop UI:** egui/eframe 0.37 + wgpu 30 app with viewport, picking, gizmos, dialogs, async booleans, export warning flow, undo/redo, 69-check end-to-end UI workflow, stress/memory/perf verification.
- **Phase 3.1 — navigation & frame rate:** Fusion 360 (default), Blender, SolidWorks presets with Preferences persistence; Z-up orbit fix; box select; cursor-anchored zoom/pan; `--fps-probe`/`--stats`; Diagnostics readout fix and async UI cache.
- **License:** MIT.

[Unreleased]: #unreleased--v100-draft-unreleased
[0.1.0]: #010---2026-12-17
