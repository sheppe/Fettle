# Fettle — Development Plan

> **Status:** planning artifact. Scope and decisions live in `BRIEF.md` (repo root, source of truth); this plan covers the entire path to v1.0 and beyond.
>
> **Goal:** Ship Fettle v1.0 — a cross-platform, MIT-licensed Rust app that lets a 3D-printing hobbyist import broken or multiple models, repair them with an honest report, combine them with 3D Builder's Merge/Subtract/Intersect set, make simple edits, and export STL/OBJ/3MF.
>
> **Architecture:** Rust workspace with a UI-agnostic core (`geom` / `kernel` / `repair` / `io`), a build-enforced layering check, an egui + wgpu shell, and `manifold-rust` as the boolean kernel with an in-house repair pipeline.
>
> **Tech stack:** Rust (edition 2024), manifold-rust, egui 0.37 + eframe + wgpu, parry3d, spade, lyon, ttf-parser + fontdue, image, zip + quick-xml (3MF), rfd, rayon, cargo-dist, cargo-fuzz, proptest.
>
> **Locked decisions:** MIT license · egui/eframe + wgpu · 3MF geometry + colours only · name Fettle · no cloud/accounts/telemetry · no browser version in v1 · UI-agnostic core.

---

## Phase and gate overview

| Phase | Content | Exit gate | Estimate |
|---|---|---|---|
| **0. Feasibility** (blocking) | Repair corpus, benchmark harness, first repair pass | Repair gate PASS (below) | 2 weeks |
| **1. Core foundation** | Workspace, geom, io, kernel wrapper, repair v1 | Headless pipeline: import → repair → boolean → export | 4 weeks |
| **2. Modeling core** | CSG tree, commands/undo, primitives, cut/hollow/text/settle | All modeling ops pass headless integration tests | 4 weeks |
| **3. UI** | eframe app, wgpu viewport, panels, gizmos, dialogs | Usability + performance gates | 6 weeks |
| **4. Hardening + release** | Fuzzing, packaging, docs, beta | Beta gates → v1.0 tag | 4 weeks |
| **5. Post-v1** | Optional parity and ecosystem items | Per-item | Open |

Total to v1.0: **~20 weeks solo** (ranges below assume one developer with AI assistance; Phase 3 is the widest variance).

---

## Phase 0 — Feasibility: corpus and benchmark (blocking, weeks 1–2)

**Purpose:** convert the riskiest assumption — "a manifold-rust-based repair pipeline can hit the quality bar" — into an observed fact, before any UI or modeling work. This phase is a gate, not a sprint: no work after it is scheduled against an unproven assumption.

### Deliverables

- Workspace scaffold: `cargo` workspace at `~/projects/fettle` with crates `crates/geom`, `crates/kernel`, `crates/repair`, `crates/io`, `crates/bench`, plus `xtask/` (empty at first) and `.github/workflows/ci.yml`.
- **Corpus** (reproducible, not committed): `corpus/` gitignored; `scripts/fetch-corpus.sh` downloads a Thingi10K sample (~200 real, licensed models) and records provenance in `corpus/MANIFEST.md`; `scripts/gen-defects.sh` generates 300+ defect cases into `corpus/generated/` from clean inputs:
  - deleted faces / open boundaries
  - duplicate overlapping shells
  - flipped normals (per-face and whole-shell)
  - self-intersecting shells
  - degenerate triangles (zero-area, collinear)
  - non-manifold edges (3+ faces per edge), bowtie vertices
  - non-uniform scale (e.g. 1000×/0.001×) and near-zero scale
  - wrong winding, disconnected components, stray points
  - ASCII-STL precision loss (common real-world corruption)
  - Multi-model pairs: two broken meshes that must repair → merge/subtract successfully (the 3D Builder core workflow)
- **Benchmark harness** — `crates/bench`: `fettle-bench repair --corpus corpus/ --jobs N` scoring per file: pre-repair diagnostics (what defects were detected), post-repair watertightness, non-manifold edges remaining, volume error vs ground truth (where known), wall-clock time; aggregate pass rate + latency percentiles at 100k / 1M / 5M triangles. Output: machine-readable JSON + a summary table, both committed nowhere (scores tracked in `docs/benchmarks/`).
- **Repair v1 prototype** in `crates/repair`: weld (spatial hash), orientation (signed volume / union-find), Liepa-style hole fill (constrained Delaunay via `spade`), shell merge, degenerate removal, feeding `manifold-rust` robust import. This is the minimum pipeline needed to measure the gate.

### Gate — PASS requires ALL of:

1. **Repair:** ≥90% of the common-defect corpus files are watertight after repair, with volume error ≤1% vs ground truth where ground truth exists.
2. **Perf:** median repair ≤5 s at ~1M triangles; ≤30 s at 5M triangles.
3. **Booleans:** on repaired multi-model pairs, Merge and Subtract produce closed, valid output on ≥80% of the pair corpus.
4. **Honesty controls:** 100% of watertight controls pass through unchanged (within tolerance) — the "do no harm" case — and the harness must *detect* (not silently mask) ≥95% of injected defects pre-repair. A negative control: a file with the wrong unit scale convention must be flagged, not accepted.

**PASS →** proceed to Phase 1 as planned.

**FAIL →** named narrowing, not silent drift: ship a **repair-only CLI/desktop tool** (repair + convert + report; drop modeling/combine ambitions), or stop. What is lost: the modeling UI, booleans, and the "3D Builder replacement" positioning — explicitly.

---

## Phase 1 — Core foundation (weeks 3–6)

Build the real core the UI will sit on, with the benchmark scoreboard as its regression suite.

### Tasks

- **Workspace hygiene:** `unsafe_code = "forbid"` across workspace crates; `rust-version` pinned; `cargo xtask layers` build check that fails if any core crate depends on egui/wgpu/any UI crate (SolidCraft pattern — mechanical, not a convention).
- **`crates/geom`:** mesh types (indexed soup + half-edge), `Vec3`/matrices in f64, millimetre units, AABB/BVH, vertex welding helpers, watertightness/connected-component analysis, mesh → triangle soup for manifold.
- **`crates/io`:** binary+ASCII STL, OBJ, PLY readers/writers; 3MF via zip + quick-xml with namespace-tolerant parsing, geometry + colours, multiple build items; hostile-input handling (zip bombs, path traversal, oversized allocations) with unit tests; `cargo-fuzz` targets for every parser. Round-trip tests: write → read → identical mesh.
- **`crates/kernel`:** thin wrapper over manifold-rust — mesh ↔ Manifold conversion, boolean ops, export to `geom` types. The wrapper is the only crate that names manifold-rust: if its API churns, the blast radius is one crate.
- **`crates/repair`:** production-grade versions of the Phase 0 prototype plus: wall-thickness check (parry3d BVH raycasts), decimation/simplify, and the **repair report** data structure — a plain-language list of found/fixed items (the honesty requirement: never a silent "success").
- **Verification:** corpus benchmark wired into CI as a regression gate (scores may not regress vs the Phase 0 baseline); 10 real Bambu/Prusa 3MF files from the corpus open without crash or data loss.

**Exit gate:** headless pipeline works end-to-end — `import (broken STL) → repair (report) → boolean (merge/subtract) → export (STL/3MF)` — for 90%+ of the corpus; 2M-triangle import + repair under the perf budget.

---

## Phase 2 — Modeling core (weeks 7–10)

Everything 3D Builder can do, headless, before any pixels.

### Tasks

- **Scene model:** object list, groups (Group/Ungroup), transforms, units, snapping logic (grid + vertex + centre), selection model.
- **Command system:** every user action is a command object (SolidCraft's everything-is-a-command pattern) — enables undo/redo, scripting later, and keeps the UI thin. Commands: add primitive, import, duplicate, delete, move/rotate/scale, group/ungroup, boolean, cut, hollow, simplify, emboss, settle, material/colour.
- **Primitives:** box, cylinder, sphere, cone, torus, wedge with segment counts — generated watertight by construction.
- **Operations:** boolean merge/subtract/intersect (n-ary selection semantics matching 3D Builder: 2+ solids selected, Edit menu order); plane cut/split (keep top / keep bottom / keep both); hollow (inward offset then subtract; SDF fallback if offset fails); text emboss (ttf-parser + fontdue glyphs → lyon tessellation → extrude → boolean); settle on plane (stable-face detection + rotation); image → lithophane/relief.
- **Project format:** `.fettle` save/load — JSON scene graph + meshes (lossless binary payload), versioned format tag with upgrade path (SolidCraft's `format` crate pattern).
- **Testing:** unit tests per op (TDD), property tests with proptest for transform/snapping, integration tests running scripted command sequences headless; golden-mesh tests for every op with tolerance comparison.

**Exit gate:** a scripted session (`fettle-cli run script.json` if a CLI exists by then, otherwise a test binary) performs the full 3D Builder workflow — import two broken models, repair, combine, subtract a hole, emboss text, cut, export — without a window, and every command undoes/redoes cleanly.

---

## Phase 3 — UI (weeks 11–16)

### Tasks

- **App shell (`crates/app`):** eframe 0.37 (pinned), window/state management, panel layout (toolbar, object list, properties, status), in-app menus, `rfd` file dialogs, recent files, drag-and-drop import.
- **Viewport:** wgpu via egui-wgpu paint callback (one device, one render pass); camera (orbit/pan/zoom, fit-view), grid + print-bed ground plane, mesh rendering (instancing, flat + smooth shading), selection highlighting, depth-based picking, gizmos for move/rotate/scale with snapping, overlay text (dimensions in mm), view cube. Target: 2M triangles at 60 fps on integrated graphics.
- **Workflows:** import dialog (units detection, repair-offer flow), the repair report dialog (plain language, per-item, before/after), boolean toolbar (Merge/Subtract/Intersect appearing when 2+ solids selected, per 3D Builder), primitive insertion, cut/hollow/simplify panels, text dialog, undo/redo (Ctrl+Z/Y), export dialog (format, units, repair-check-before-export warning).
- **egui reality:** pin 0.37; vendor with local patches only if blocked (SolidCraft precedent — Wayland gestures, MSAA sample-count issues). Accept that IME/accessibility are egui's weak spots and design around them (viewport-first interactions, no text-heavy workflows).

### Gates

- **Usability:** 10 non-technical testers complete import → repair → edit → export unaided in under 5 minutes (per BRIEF.md), on first exposure.
- **Performance:** 2M triangles at 60 fps on integrated graphics; <50 ms interaction latency on 1M-triangle booleans where possible (async with progress where not).
- **Stability:** no crash in the scripted Phase 2 workflow run through the real UI.

---

## Phase 4 — Hardening and release (weeks 17–20)

### Tasks

- **Fuzzing:** multi-hour campaigns on STL/OBJ/3MF/PLY parsers and the repair pipeline; every crash → regression test.
- **Docs/community:** README (what it is, screenshots, build), user guide, CONTRIBUTING.md, code of conduct, MIT LICENSE headers, `docs/benchmarks/` history, issue templates.
- **Packaging:** cargo-dist — Windows (MSI + portable zip), macOS (unsigned DMG; notarization later), Linux (AppImage + Flatpak). CI builds + artifacts on GitHub Releases; checksums.
- **CI:** fmt, clippy `-D warnings`, full test suite, corpus benchmark regression gate, xtask layers check, fuzz smoke (short runs) — GitHub Actions matrix across the three OSes.
- **Beta:** 50 users from 3D-printing communities. Exit criteria: ≥95% crash-free sessions; repair success rate on real user files reported via issues/bench harness ≥85% (measured, not vibes); no P0 data-loss bugs. Then v1.0 tag + release notes.

**Exit gate:** beta criteria met → **v1.0**.

---

## Phase 5 — Post-v1 (optional, uncommitted)

Candidates, in rough value order: mirror + duplicate + smooth (3D Builder parity leftovers) · wall-thickness visualization overlay · 3MF production-extension read-through · `.fettle` ↔ CLI scripting · MCP server (3D Modeler/SolidCraft precedent; enables AI-assisted workflows) · WASM web build · translations. Each gets its own small plan and gate; none may enter v1.

---

## Test matrix

| Area | Unit | Property (proptest) | Corpus/bench | Fuzz | Manual |
|---|---|---|---|---|---|
| Weld / orientation | ✓ | ✓ | ✓ | | |
| Hole fill | ✓ | | ✓ | | |
| Self-intersection / shell merge | ✓ | | ✓ | ✓ | |
| Wall thickness | ✓ | | ✓ | | |
| Booleans (merge/subtract/intersect) | ✓ | | ✓ (pairs) | | |
| STL/OBJ/PLY/3MF parsers | ✓ | | ✓ (real slicer files) | ✓ | |
| Units / snapping / transforms | ✓ | ✓ | | | |
| Commands / undo-redo | ✓ | | ✓ (scripted) | | |
| Performance (import/repair/viewport) | | | ✓ (CI regression) | | ✓ |
| Usability (5-minute workflow) | | | | | ✓ (Phase 3 gate) |
| Repair honesty (detects defects, no silent success) | | | ✓ (controls) | | ✓ |

## Risk register

| Risk | Impact | Mitigation |
|---|---|---|
| Repair quality below bar (the big one) | Project-defining | Phase 0 gate is the verdict. Fallback ladder: SDF/voxel remesh (detail loss), then repair-only product, then stop. |
| manifold-rust API churn or kernel bugs | Booleans break | Kernel wrapper crate isolates it; pin version; corpus boolean tests as regression net; upstream issue reports. |
| Real-world 3MF hostile (Bambu/Prusa namespaces, production ext) | Import failures on common files | Tolerant namespace parsing from day one; real slicer files in the corpus; fuzz; degrade gracefully to "geometry imported, metadata ignored". |
| egui 0.x churn / IME / accessibility gaps | UI debt | Pin + vendor patches (SolidCraft precedent); viewport-first UX; revisit only if real users hit walls. |
| Hollowing/offset robustness failures | Feature instability | SDF fallback; ship hollow behind a warning; cut feature if unreliable (named narrowing). |
| Big-mesh performance (5M+ tris) | Perceived quality | BVH, instancing, LOD, async repair with progress; perf gates in CI. |
| Scope creep toward parametric CAD (SolidCraft/3DFastCraft gravity) | Loss of focus | Non-goals in BRIEF.md are explicit; feature requests land in Phase 5 or die. |
| Cross-platform drag (webview-free but GPU/driver variance, signing) | Slow releases | Windows + Linux dev-tested; macOS best-effort unsigned; cargo-dist CI matrix from Phase 4. |

## Execution conventions

- TDD for `geom`/`repair`/`kernel`; integration tests for command sequences; conventional commits; PR-free solo workflow with CI as the reviewer.
- The Phase 0 benchmark scoreboard is the permanent regression suite — every repair change must not regress it.
- `BRIEF.md` is scope law; changing scope means changing the brief first, then this plan.
- No building without explicit go-ahead from the user; artifact-first workflow (brief → plan → gated build).
