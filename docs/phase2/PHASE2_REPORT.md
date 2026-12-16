# Phase 2 — Modeling Core Report

**Date:** 2026-12-16
**Code commit:** `374a367` (Round 3 fixes; code `b6eced4`; feature commits `8830d9b`, `0bd4d31`, `dfd6f0a`, `e5fa543`, `9d62a0b`)
**Verdict source:** independent verification (`tools/verify/phase2_gate_runner.py`, `docs/phase2/findings.md` Round 3 re-verification); the engineer's test suite and `docs/benchmarks/phase2-round1-checks.md` are corroborating evidence.

## Verdict

**PASS — all six Phase 2 gate criteria pass on independent verification. No gate claim is UNVERIFIED; 0 gate-affecting discrepancies; residual notes are non-gate. UX acceptance: 18/18.**

| Gate | Independent measurement | Result |
|---|---|---|
| **P2-A** Primitives and transforms | 6 primitives strict watertight, χ/genus correct, analytic volumes within 1% with error shrinking in segments (cyl 0.051→0.013→0.003% at 16→32→64), golden tri counts exact, 24 transform/snap/unit commands | **PASS** |
| **P2-B** Scene, groups, commands, undo/redo | 42-command traversal → **11/11 SHA-256 artifact pairs equal** forward/undo/redo; empty-stack no-ops; redo cleared; nested groups; 10/10 negative scripts transactional | **PASS** |
| **P2-C** n-ary booleans | 7/7 analytic booleans exact ≤1e-6 rel (merge/subtract/intersect binary + 3-operand; disjoint; empty honest) | **PASS** |
| **P2-D** Modeling ops | cut 4,000 all modes; hollow offset 3,904.0; sdf fallback at t=9.9 strict 7,995.355; **D8 boundary t=10/12/15/25 exit 1 exact copy**; emboss 4,053.236 / 3,935.506 strict; settle grounded 6,000; lithophane 40×40 strict 2,240.0; simplify sphere −51.1% / grid32 12,288→12; colour #C0392B round-trips | **PASS** |
| **P2-E** `.fettle` project format | save 20-command scene; save_a == save_b byte-identical; pre/post export hashes equal; container parsed independently (FETTLEP1, json 1125, payload 4704, v1, 4 objects, 2 groups, colours, selection); 14/14 hostile exit 2 clean; fuzz ×20k zero crashes | **PASS** |
| **P2-F** Scripted workflow, tests, regression | 13/13 positive scripts **289/289 checks**, 10/10 negatives; full 3D Builder workflow headless exit 0 strict STL+3MF+`.fettle`; 13/13 scripts double-run byte-identical; 73 workspace tests, golden 22/22, fmt/clippy/layers; bench gates + regression PASS; round-trip 600/600 + 10/10; Phase 1 e2e 310/310 | **PASS** |

## What was built

- **`crates/ops`** — six primitives (box, cylinder, sphere, cone, torus, wedge — watertight by construction, segment counts, `4n−4` / `2n−2` / `2m(n−1)` / `2mn` tri counts), transforms + snapping (grid / vertex / centre), n-ary booleans (merge / subtract / intersect), plane cut (top / bottom / both), hollow (inward vertex offset + SDF `Manifold::level_set` fallback), text emboss (ttf-parser → clipper2-rust contour union → lyon tessellation → extrude → boolean), settle (largest planar face → grounded on z=0), lithophane/relief (grayscale PNG heightfield), simplify wrapper.
- **`crates/scene`** — scene model (stable ids, names, transforms, colour, visibility), non-destructive nested groups, ordered selection with primary, deterministic state digest, **command engine** (every mutation is a serialisable command; transactional; undo/redo stack with checkpoint digests), `.fettle` project container, script parser + preflight, run report `fettle.run-report/1`.
- **`crates/cli`** — `fettle run <script.json> [-o <dir>] [--json <path>] [--font-dir <dir>]` with the 25-command schema, Phase 1 house typography, exit codes 0/1/2, relative display paths.
- **Tests** — 73 workspace tests (from 49), 6 proptest properties (transform inverse/volume scaling, snapping idempotence, random command-sequence undo/redo invariants, transactional failures), 22 golden-mesh cases, full-workflow CLI integration test, `.fettle` fuzz target (5 targets × 20k execs, 0 crashes).
- **Deps added:** serde, serde_json, ttf-parser 0.25.1, lyon_tessellation 1.0.23, clipper2-rust, image 0.25.10 (png only), proptest 1.12.0. Core stays UI-agnostic (10 crates checked by `xtask layers`).

## Verification detail (independent)

**P2-A.** 14/14 primitive exports strict watertight, 0 self-intersections, correct Euler characteristic (torus χ 0 genus 1; others χ 2). Analytic volume errors: cylinder 0.051 → 0.013 → 0.003%; sphere 0.125 → 0.032 → 0.008%; cone same; torus 0.245 → 0.064 → 0.016% as segments go 16 → 32 → 64. Engineer golden parameter set 7/7 exact: box 12 tris / 8 verts / 8,000 mm³; wedge 8 / 6 / 2,000; cylinder_32 124 / 64 / 785.297; cone_32 62 / 33 / 261.766; sphere_32×16 960 / 482 / 523.432; torus_32×16 1024 / 512 / 1,775.401; settle box 12 / 6,000. Transforms: scale 8000 → 3000 mm³, grid snap idempotent (`(unchanged)`), vertex/centre snap bbox exact, `unit: "in"` box → 25.4 × 50.8 × 25.4 mm = 32,774.125 mm³.

**P2-B.** `undo_redo.json` 42 commands with 11 artifact checkpoint pairs (forward / undo / redo, incl. 3MF colour): all SHA-256 equal. Empty undo/redo are successful no-ops; new command after undo clears redo; nested groups (`g1` → `g_top`); 10/10 negative scripts stop cleanly with the scene unchanged. Proptest: random command sequences undo-all → initial digest, redo-all → final digest, partial undo → checkpoint digest.

**P2-C.** 7/7 analytic booleans exact within 1e-6 rel: merge 12,000 · subtract 4,000 · intersect 4,000 · 3-operand merge 16,000 · subtract 2,000 · intersect 2,000 · disjoint merge 2,000 (2 shells) · empty intersect honest (exit 0, no object). All strict watertight, 0 self-intersections. `Duplicated 2 objects: "A" → "A copy", "B" → "B copy".` verified.

**P2-D.** Cut: top / bottom / both / arbitrary normal all 4,000.0 for the cube-20 mid cut; both parts strict, volume sum = original. Hollow: box20 t=2 → offset 3,904.0 mm³ (24 tris, 2 shells); t=9.4 → offset; t=9.9 → `sdf_fallback` 15,400 tris 7,995.355 strict; t=10/12/15/25 → exit 1, `error: command 2 (hollow): wall thickness 12 mm leaves no cavity in "Box 1". Use a thinner wall.`, report `operation_failed`, scene intact, no stray outputs. Emboss: raised A8O 4,053.236 mm³, engraved Fettle 3,935.506 mm³, strict, 0 self-intersections, match the independent em-size ink-area estimate at 0.00% (D9). Settle: 12 tris, vol 6,000, bbox min z 0; axis-aligned `face:"left"` → face 5 height 20; rotated named face → clean error; default on rotated passes. Lithophane 40×40 mm, 64×64 grid, 16,380 tris, 2,240.0 mm³ strict, quadrant thickness ordering pass. Simplify: sphere64×32 3,968 → 1,940 tris (−51.1%, volume change 0.6%, strict); grid32 12,288 → 12 tris (−99.9%, 0.0%) after the import-weld fix. Colour `#C0392B` reads back from 3MF.

**P2-E.** `save_load.json` 20 commands; two saves byte-identical; exports before/after save/open hash-equal; container parsed independently: magic `FETTLEP1`, json_len 1,125, payload 4,704 bytes, format/version 1, 4 objects, 2 groups, colours `#FF0000`/`#00AAFF`, selection preserved. 14/14 real-container hostile corruptions → exit 2, clean UX copy, no panic/hang/OOM. `fuzz_fettle` + 4 parser targets × 20,000 execs, 0 crashes.

**P2-F.** 13/13 positive scripts, **289/289 checks**, 10/10 negative scripts. Full workflow (import two broken corpus models → repair → merge → subtract cylinder → emboss → cut → colour → export STL/3MF + save `.fettle`): exit 0, strict watertight outputs, strict-OPC 3MF, double-run identical hashes, undo-all/redo-all hash equality. Tests: 73 (`cargo test --workspace`), golden 22/22, fmt / clippy `-D warnings` / `cargo xtask layers` (10 core crates) exit 0. Regression at 374a367: bench VERDICT PASS + `check-bench-regression.py` PASS (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310, 1M 1900.8 / 2M 4102.9 / 5M 10770.8 ms), roundtrip 600/600 + 10/10 samples, p1a 10/10 real 3MF + 140/140 pairs, independent Phase 1 e2e 310/310.

## Rounds and failure analysis

| Round | Event | Resolution |
|---|---|---|
| 1 | Researcher memo (3D Builder semantics, manifold-rust API, ttf-parser+lyon, fonts), UX script contract (211 lines), tester plan + independent tools, engineer built core in one long session | Engineer hit the iteration cap with the core uncommitted → resume: committed `8830d9b` first, then fixed the **emboss `t` blocker** (DejaVu `t` contours self-touch → clipper2-rust union + NonZero + re-tessellation → `0bd4d31`), D2 typography (`dfd6f0a`), tests/goldens/fuzz (`e5fa543`), docs (`9d62a0b`) |
| 2 | Independent verification at `9d62a0b`: **P2-A…F all PASS**, 8 non-blocking residuals; UX **17/18** — check 10 FAIL: hollow with wall ≥ half extent returned a near-solid via `sdf_fallback` instead of failing | Rulings **D8–D13**: hollow no-cavity rejection + exact copy; emboss `size` = em size; input path resolution script-dir → `-o`; relative display paths; world-axis named faces; multi-target duplicate line; P2 copy list |
| 3 | Engineer fixes (`b6eced4`, `374a367`): D8 guard (`2t < min bbox extent` and ≥1e-4 volume reduction), D10/D11 paths and display, **simplify root cause** — STL import stored unindexed soup so manifold rejected dense grids; import now welds exact duplicates (grid32 12,288 → 12 tris, 0.0% volume change), invalid-font copy, pluralization, bbox rounding, help indent, README. UX synced `ux.md` (217 lines) to D8–D13 | — |
| 4 | Re-verification at `374a367`: tester **P2-A…F PASS**, 13 scripts 289/289 checks, 13/13 deterministic, 14/14 hostile, regression all PASS; UX **18/18**, CLI accepted | **Phase 2 PASS** |

## Residual notes (non-gate)

- Engineer golden-test fixtures (merge3 / subtract3 / intersect3, `hollow_sdf` t=2, relief 8×8, simplify icosphere) live in the Rust tests and are not CLI-identical; covered by 73 passing tests and independent CLI equivalents.
- CLI hollow reaches `sdf_fallback` only when offset validation fails (e.g. t=9.9); the golden SDF test uses the direct `hollow_sdf_only` path.
- Cosmetic: when `-o out` is given and the script path is `out/final.stl`, display lines can read `out/out/final.stl`; relative-path display is otherwise per D11.
- Simplify on a flat coplanar grid collapses to 12 tris (strict, 0.0% volume change) — expected for the kernel decimator; the 1% volume guard still applies.
- A third simplify failure copy variant (`volume change 2.36% exceeds the 1% limit.`) exists in the engine and should be documented in ux.md.
- `.fettle` open failures mid-script exit 2 with the header + stopping line (recorded spec reading).
- Named-face settle on rotated geometry requires a world-axis-aligned planar face (clean error otherwise) — D12, as designed.

## Deviations and threats to validity

- **Reference-product divergence (D1):** 3D Builder's interactive Subtract gesture is "selected object = cutter, unselected overlapping solids are targets" (researcher-verified); Fettle's script form is explicit ordered ids — `subtract([A,B,C]) = A − (B∪C)` with primary = first. The UI phase must map the 3D Builder gesture onto this command.
- **Emboss convention (D9):** `size` is the font em size in mm; glyphs scale proportionally. Tests use the system font `/usr/share/fonts/TTF/DejaVuSans.ttf` — CI/portability needs the font present or a clear skip/error.
- **Hollow** is a vertex-offset approximation with an SDF `level_set` fallback; the D8 guard is a bbox/volume heuristic, not a general wall-thickness proof. SDF shell meshes are dense (grid-based, 15,400 tris for the box20 t=9.9 shell).
- **3MF** stays geometry + colours per BRIEF; production metadata ignored. All work on one machine (i7-8700K, 15 GiB, CachyOS Linux, rustc 1.100.1); Phase 2 ops are small-mesh, no perf gate.
- **Settle/lithophane tests** are analytic/geometric, not perceptual; a full UI quality review comes in Phase 3.

## Decision

**PASS — proceed to Phase 3 (UI) per `PLAN.md`.**

Carry into Phase 3: document the simplify volume-guard copy variant and normalise `out/out/…` display; bundle/point to a default emboss font; UI maps 3D Builder's cutter-selection Subtract gesture to the ordered-ids command; then Phase 3 scope — `crates/app` (eframe 0.37 + wgpu), viewport (2M tris @ 60 fps integrated), panels, gizmos, dialogs, repair report dialog, undo/redo (Ctrl+Z/Y), export dialog, and the scripted Phase 2 workflow run through the real UI.
