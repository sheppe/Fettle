# Fettle — Project Brief

**Fettle** ("to clean up and finish a part; in fine fettle") — an open-source, cross-platform tool for fixing, combining, and making small edits to 3D-printable models. Built in the spirit of Microsoft 3D Builder: a printable result in minutes, with nothing to learn first.

Tagline: **Repair. Reshape. Print.**

## Thesis

A mesh should get from download to printable in minutes: open it, repair it, combine it with another model or a shape, export it. Fettle refuses to become a CAD program — if a workflow needs sketches, feature history, or a tutorial, it belongs elsewhere. The differentiator is repair quality and honesty, not feature count.

## Target user

3D-printing hobbyists who want to fix a broken download, combine two models, or make a small edit without learning CAD — the audience stranded when Microsoft removed 3D Builder (deprecated July 2024; Paint 3D and 3D Viewer followed). They fall through the cracks today: Tinkercad is free but caps imports at 25 MB / ~300k triangles, Blender is overkill, MeshLab is academic.

## Scope — v1

- Import STL, OBJ, 3MF, PLY — multiple models in one scene; export STL, OBJ, 3MF.
- One-click repair with a plain-language report of what was found and fixed.
- Combine any set of models with 3D Builder's boolean set: **Merge** (union), **Subtract**, **Intersect** — works on imported models and primitives alike.
- Primitives (box, cylinder, sphere, cone, torus, wedge) that participate in the same combine workflow.
- Group/ungroup objects (non-destructive grouping, as in 3D Builder).
- Move/rotate/scale with gizmos, snapping, and millimetre units.
- Plane cut/split, hollow, simplify.
- Text emboss; settle on plane; wall-thickness warning.
- Undo/redo; project save/load.

## Non-goals

No parametric CAD or STEP/B-rep. No sculpting. No slicing or printer drivers — export 3MF and let the slicer own it. No cloud, accounts, telemetry, or uploads. No photoreal rendering or animation. No browser version in v1.

## Quality bar

The gates that define "done":

- **Repair:** ≥90% of common defects in the corpus repaired to watertight; median ≤5 s at 1M triangles.
- **Learning curve:** a non-technical tester completes import → repair → edit → export unaided in under 5 minutes.
- **Performance:** 2M-triangle viewport at 60 fps on integrated graphics.

Repair always reports what it found and fixed — never a silent "success".

## Tech approach

Rust workspace with a UI-agnostic core and a thin shell:

- **core:** `geom` / `kernel` (manifold-rust booleans) / `repair` (in-house: weld, orient, hole-fill, shell merge, thickness) / `io` (STL, OBJ, PLY, 3MF — parsers fuzzed)
- **app:** egui + wgpu viewport (decided; Tauri remains an escape hatch only if UI polish ever becomes the bottleneck)

Repair is the hero feature and roughly half the work; it gets the corpus and scoreboard from day one.

## Platforms

Windows, macOS, and Linux from v1. Windows + Linux are the dev-tested pair; macOS ships unsigned until signing is worth the cost.

## Phase 0 — go/no-go

Before any UI: a repair corpus (300+ broken meshes: real downloads, Thingi10K samples, generated defects) and a CLI benchmark scoring repair success, watertightness, and runtime. PASS = the repair gate above; FAIL = narrow scope or stop.

## Decisions

1. **License** — MIT. Decided.
2. **3MF depth** — geometry + colours only; no slicer production metadata in v1. Decided.
3. **UI shell** — egui/eframe + wgpu. Decided. Core stays UI-agnostic; precedent: SolidCraft ships egui 0.37 + wgpu with a swappable front end (vendored with local patches); 3D Modeler uses eframe 0.37 + wgpu 30.

---

Context verified Dec 2026: 3D Builder removal timeline, Tinkercad import caps, existing Rust clone landscape (3D Modeler, Apache-2.0, eframe + wgpu + manifold stack; SolidCraft, MIT OR Apache-2.0, egui 0.37 + wgpu, layered swappable front end enforced by build checks).
