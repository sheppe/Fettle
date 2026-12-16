# Phase 2 — Independent Verification Findings (Round 2)

Author: @application-tester. Verified at **HEAD 9d62a0b** (working tree includes
our Phase 2 tools/docs). All scoring below comes from our own tools on exported
artifacts (`check_model.py` / `check_mesh.py` / `check_3mf.py` /
`emboss_area.py`) and the documented `fettle run` CLI. Evidence:
`tools/verify/results/phase2-round2/`.

## Verdicts per gate

| Gate | Independent result | Verdict |
|---|---|---|
| **P2-A Primitives/transforms** | 14/14 primitive exports (box/wedge/cylinder/sphere/cone/torus at default + 2 segment counts) strict watertight, 0 self-intersections (small meshes), genus/Euler correct (torus χ0 genus1; others χ2 genus0), analytic volumes pass (§ errors below); engineer golden param set **7/7 exact** (box 12 tris/8 verts 8000; wedge 8/6 2000; cylinder_32 124/64 785.297; cone_32 62/33 261.766; sphere_32x16 960/482 523.432; torus_32x16 1024/512 1775.401; settle box 12/6000); transforms/snap/units 21+3 commands all pass (scale vol 8000/3000, rotate bbox 10×20×10, grid snap `(unchanged)`, vertex/centre bbox targets, inch box 25.4×50.8×25.4, vol 32774.125) | **PASS** |
| **P2-B Scene/groups/commands/undo** | `undo_redo.json` 42 commands: 11/11 artifact SHA-256 equality pairs (forward f01–f06 vs undo u01–u05 vs redo r01–r06 incl. 3MF colour) pass; empty undo/redo no-ops; redo cleared by new command; `save_load.json` nested groups `g1`/`g_top`, selection/names preserved; 10/10 negative scripts clean transactional stops (exit 2 preflight empty stdout, exit 1 runtime `Script stopped…`); 6 proptest scene/ops props in 66 tests | **PASS** |
| **P2-C n-ary booleans** | 7/7 analytic boolean artifacts exact within 1e-6 rel: binary merge 12000, subtract 4000, intersect 4000; 3-op merge 16000, subtract 2000, intersect 2000; disjoint merge 2000 with 2 shells; disjoint intersect `→ empty — nothing remains.` exit 0, no object; all strict watertight, 0 self-intersections; result-lines verified; merge 3-op line format verified | **PASS** |
| **P2-D Modeling ops** | Cut: top/bottom/both parts 4000 each (≤1e-6), arbitrary plane 4000 (≤1e-4), all strict 12/16 tris; hollow offset box20=3904.0 mm³ (24 tris, 2 shells), method `offset`; SDF fallback CLI-reachable via box20 thickness 9.9 → `method: sdf_fallback`, 15,400 tris, vol 7995.355, strict watertight; emboss raised A8O 4053.236 / engraved Fettle 3935.506 (strict, 0 self-intersections, within ±15% of both estimator modes: glyph-height 4093.75/3892.54 Δ0.99%/1.10%, em-mode 4053.283/3935.503 Δ0.00%/0.00%); settle box 12 tris vol 6000, bbox min z 0 (≤1e-6); lithophane 40×40, 64×64 grid, 16,380 tris, strict, vol 2240.0, thickness range/quadrant ordering pass; simplify sphere64x32 3,968→1,940 tris (−51.1%), volume 4161.643 within 1% analytic, strict; colour `#C0392B` 3MF strict-OPC + read-back pass | **PASS** |
| **P2-E .fettle** | `save_load.json` 20 commands: save_a == save_b byte-identical; pre/post-open exports (STL + 3MF #00AAFF) hash-equal; container parsed independently: magic `FETTLEP1`, u64 json/payload lengths (1125/4704, file 5853), JSON format/version 1, 4 objects, 2 groups, colours `#FF0000/#00AAFF`, selection; round-trip save/open/save valid; hostile real-container suite **14/14** exit 2, clean ux messages (newer/older version, corrupt, incomplete, impossible lengths/counts, trailing bytes, non-UTF8, bad magic/JSON, empty), no panic/hang/timeout; `fuzz_fettle` 20,000 execs 0 crashes | **PASS** |
| **P2-F Workflow/tests/regression** | `full_workflow.json` 12 commands exit 0: import/repair two broken corpus models → merge → cylinder subtract → emboss → cut → export STL+3MF+save; outputs strict watertight / 3MF strict-OPC; result lines + run-report validated; double-run determinism **12/12 scripts** all output files byte-identical (incl. full workflow STL/3MF/.fettle); 12/12 positive scripts 275/275 checks, 10/10 negatives; `cargo test --workspace` 66 tests green; fmt/clippy/layers exit 0; bench all gates pass, check-bench-regression PASS (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310, perf 1M 2043.8 / 2M 4467.2 / 5M 11618.6 ms); roundtrip 600/600 + 10/10 3MF samples; p1a independent 10/10 real 3MF + 140/140 pairs; our phase1 e2e 310/310 | **PASS** |

**All six gates PASS on independent re-derivation.** No gate verdict is
UNVERIFIED; specific engineer-golden numbers not reachable through the CLI are
called out below.

## Claim vs independent discrepancies (gate-affecting: 0; residuals below)

1. **Engineer golden claims not CLI-reproducible (test-only fixtures):**
   boolean goldens `merge3` 8036 / `subtract3` 6895 / `intersect3` 75 (operand
   definitions live only in `crates/ops/tests/golden.rs`; our CLI analytic
   booleans independently cover merge/subtract/intersect/n-ary/fold/disjoint/
   empty), `hollow_sdf_box20` 25,320/3905.574 (CLI `hollow` at 2 mm chooses
   `offset`; `hollow_sdf_only` is exercised only by the golden test — CLI
   fallback is reachable at t=9.9 as verified above), `relief_quad_8x8`
   978.503 (we verified our own 64×64 quadrant image: dims/thickness/ordering/
   strict watertight/volume 2240.0), `simplify_icosphere` 2,240/4161.467 (we
   verified sphere64x32 → 1,940 tris/4161.643, −51.1%, 0.6% volume change).
   All are covered by the 66 passing workspace tests; gate criteria are
   independently verified with our own equivalent cases.
2. **Simplify rejects a valid watertight grid mesh (engine defect/limit,
   non-blocking for gate):** `add box`-derived subdivided grid cube
   `grid32.stl` (12,288 tris, independently strict watertight, vol 1000) →
   `simplify ratio 0.5` fails: `kernel could not simplify the mesh: mesh is not
   closed and manifold.` Sphere/simplify gate test passes; note as residual.
   (`crates/ops` simplify path appears to reject dense coplanar grid input.)
3. **Emboss size convention (D4 vs fonts.json):** observed raised 4053.236 /
   engraved 3935.506 match em-mode estimate (4053.283/3935.503, 0.00%) almost
   exactly, not the glyph-height estimate (4093.754/3892.538, 0.99%/1.10%).
   Both are well inside the ±15% gate band; D4 states "size = glyph height"
   while `docs/phase2/fonts.json` uses 10 mm per em. Clarify convention.
4. **`-o` vs `open` path ambiguity:** ux.md says `-o` prefixes `save`/`export`
   outputs while `open` resolves relative to the script folder. Running
   `save out/scene_a.fettle` with `-o work` then `open out/scene_a.fettle`
   fails (`no such file`). Our `save_load.json` verification uses the reading
   that script folder == `-o` dir (runner copies the script into its outdir);
   coordinator ruling needed on whether `open` should also resolve `-o` saves.
5. **Absolute output paths in result lines:** `Exported "U" → /abs/.../out/...`
   and `Saved scene: … → /abs/...` print absolute resolved paths, while ux.md
   §1 says paths are printed as given/resolved relative form, never absolute
   unless script gave an absolute path. Cosmetic UX contract mismatch (our
   normalizer/expectations accept both).
6. **Settle explicit named face on rotated geometry:** `settle face:"left"` on
   a box rotated 23° about Z fails with `no planar left face was found to
   settle on.` Default settle (largest planar face, D5) passes; named-face
   semantics appear world-axis-aligned after rotation. Clarify/add face-index
   or pre-rotation selector semantics; default gate check unaffected.
7. **Truncated `.fettle` message classification:** cutting a valid file in
   half reports `incomplete (mesh data is missing or truncated)` rather than
   `corrupt or truncated`; both are documented clean messages in ux.md §4.
8. **SDF fallback trigger geometry:** CLI `hollow` reaches `sdf_fallback` only
   when offset validation fails (e.g. box20 thickness 9.9/10.5); engineer's
   golden SDF shape (box20 t2) uses the direct `hollow_sdf_only` API path, not
   the `hollow` command selection. Method line/watertight verified on the
   reachable fallback.

## Verified primitive analytic errors (segment monotonicity)

Box 12 tris 8 verts vol 8000 exact; wedge 8/6 2000 exact. Curved errors
decrease with segments (16 → default 32 → 64): cylinder 0.051% → 0.013% →
0.003%; sphere (16×8 → 32×16 → 64×32) 0.125% → 0.032% → 0.008%; cone same as
cylinder; torus 0.245% → 0.064% → 0.016%; all <1% at default, genus/χ correct,
0 self-intersections (≤4000-tri scans), strict watertight.

## Reading notes used (per coordinator request)

* **D2 typography:** runner normalizes `—/-`, `×/x`, `→/->`, `−/-`, `–/-`,
  `mm³/mm^3` before result-line matching; actual output uses house style
  (`fettle run — …`, `Script finished — N commands, 0 errors.`).
* **`-o`/`open`:** see residual 4 — verified with script copied into its `-o`
  workdir so script folder == `-o` folder.
* **Emboss ±15%:** both glyph-height and em conventions pass; readings above.
* **Settle named face:** default rule D5 verified; explicit named face requires
  world-axis-aligned face (residual 6).

## Evidence files (`tools/verify/results/phase2-round2/`)

- `scripts.json` — 12/12 scripts OK, 275/275 checks, 10/10 negatives
- `artifact_metrics.json` — independent check_model metrics for all exports
- `determinism.json` — 12/12 scripts double-run byte-identical
- `fettle_hostile.json` + `hostile_fettle/` — 14/14 real-container corruptions
- `fuzz_smoke.txt` — fuzz_stl/obj/ply/3mf/fettle × 20,000 execs, 0 crashes
- `ci_checks.json` — fmt/layers/test(66 tests)/clippy all exit 0
- `bench.json` + `bench_regression.txt` — all gates pass, regression PASS
- `roundtrip.json` — 600/600 corpus + 10/10 samples
- `p1a.json` — 10/10 real 3MF + 140/140 independent round-trip pairs
- `phase1_e2e.json/.log` — independent Phase 1 e2e 310/310
- `selftest.txt`, `tool_hashes.txt` — Phase 2 tool selftests 22/22 + 10/10

## Open questions for coordinator / engineer

1. Rule on `-o` + `open` path semantics (our save_load fixture workaround).
2. Clarify emboss `size` (glyph height vs em; fonts.json mm/em) — currently both
   pass ±15%, but exact convention should be documented/one estimator used.
3. Should simplify accept valid watertight dense grid meshes (grid32 failure)?
4. Clarify named settle face semantics on rotated objects / add face-index test.
5. Relative vs absolute paths in `run` result lines (ux §1 vs actual).

---

# Round 3 re-verification (HEAD 374a367)

Re-verification at HEAD `374a367` (`b6eced4` fixes + docs). Binary SHA-256 in
`tools/verify/results/phase2-round3/binary_sha256.txt`; evidence under
`tools/verify/results/phase2-round3/`. Fixtures updated to the new rules:
`save_load.json` no longer copies the script into its `-o` dir (D10 verified
directly), pluralized save/open line expectations, added `simplify_grid.json`
(grid32 12,288→12 tris), `phase2_fettle_hostile.py` resolves its output dir.

## Final verdicts at 374a367

| Gate | Independent result | Verdict |
|---|---|---|
| **P2-A** | 13/13 positive scripts, 289/289 expectation checks, 10/10 negatives; primitives/golden claims/transforms/snap/units unchanged and strict; grid32 STL import now welds exact duplicates (import line 12,288 tris) | **PASS** |
| **P2-B** | undo_redo 42 cmds, 11/11 hash-equality pairs; save_load 20 cmds passes with direct save→open in one run under `-o` (no copy workaround); nested groups/colours/selection preserved; negatives 10/10 transactional | **PASS** |
| **P2-C** | 7/7 analytic booleans exact (binary/n-ary/disjoint/empty) strict, 0 self-intersections, empty honest exit 0 | **PASS** |
| **P2-D** | D8 hollow sweep: t=2 → offset 3,904.0 strict; t=9.4 → offset; t=9.9 → `sdf_fallback` 15,400 tris vol 7995.355 strict; t=10/12/15/25 → exit 1, exact stderr `error: command 3 (hollow): wall thickness 12 mm leaves no cavity in "Box 1". Use a thinner wall.`, report status `operation_failed`, scene object intact (`box`), only pre-existing outputs/steps remain (no stray outputs). Cut/emboss (raised 4053.236 / engraved 3935.506 strict 0 SI, D9 em-size estimator 0.00% delta)/settle/lithophane/colour pass; simplify grid32 now 12,288→12 tris (−99.9%), vol change 0.0%, strict watertight vol 1000.0; sphere64×32 simplify 3,968→1,940 tris (−51.1%), vol 4161.643 strict still passes; D12 named face axis-aligned `left` settles `face 5` height 20; rotated `left` clean exit 1 `no planar left face was found to settle on.`; default settle rotated passes (12 tris, vol 6000, bbox min z 0) | **PASS** |
| **P2-E** | hostile real-container suite 14/14 exit 2 clean messages, no panic/hang; fuzz_fettle 20,000 execs 0 crashes (5 fuzz targets total 0 crashes); save/load determinism and container round-trip intact | **PASS** |
| **P2-F** | 13/13 scripts deterministic double-run (all output files byte-identical incl. full workflow STL+3MF+.fettle); full workflow 12 commands pass; 73 workspace tests, fmt/clippy/layers exit 0; bench all gates pass + regression PASS (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310, perf 1M 1900.8 / 2M 4102.9 / 5M 10770.8 ms); roundtrip 600/600 + 10/10 samples; p1a 10/10 real 3MF + 140/140 pairs; independent phase1 e2e 310/310; selftest 22/22 + 10/10 | **PASS** |

## Fixes closed

- **D8 hollow no-cavity:** boundary sweep exact (t=2/9.4/9.9 exit 0 with honest
  methods; t=10/12/15/25 exit 1 with exact copy, transactional scene/no stray
  outputs). Closed.
- **D10/D11 paths:** save→open in one run with `-o` works without workaround;
  result lines and JSON print relative display paths (`out/out/final.stl`,
  `full_workflow/out/full_workflow.fettle`), never absolute unless the script
  gave an absolute path. Closed.
- **simplify grid32:** exact-vertex STL import weld fixes storage soup;
  12,288→12 tris (−99.9%), 0.0% volume change, strict watertight; sphere
  simplify still passes; both honest copy strings present. Closed.
- **Copy nits:** invalid font → exit 1, scene unchanged,
  `error: command 2 (emboss): cannot read font "bad.ttf": not a valid TrueType/OpenType font.`;
  `1 command`/`1 object`/`1 error` pluralization in header/stopping/done;
  JSON `bbox_mm` rounded to 3 decimals (`[-0.617, -1.173, 0.0, 0.617, 1.173, 3.457]`);
  D13 multi-target duplicate line
  `Duplicated 2 objects: "A" → "A copy", "B" → "B copy".`; `fettle run --help`
  unindented block exits 0. Closed.
- **D9 emboss size:** ruled em-size; observe outputs match em-mode ink estimator
  to 0.00%/0.00% (within ±15% gate band). Closed (definitional ambiguity removed).
- **D12 named faces:** world-axis semantics verified (`left` = −x: axis-aligned
  box settles on face 5 height 20; rotated box cleanly rejects `left` with
  documented exit 1 copy; default settle unaffected). Closed.

## Remaining residuals (non-gate)

1. Engineer-golden test-only numbers (boolean merge3/sub3/int3 8036/6895/75,
   hollow_sdf_box20 t2 25,320/3905.574, relief_quad_8x8 978.503,
   simplify_icosphere 2,240/4161.467) live only in internal golden fixtures and
   are not CLI-identical; the 73 workspace tests (incl. golden 22/22) pass and
   our independent equivalents cover every gate criterion.
2. CLI `hollow` selects `sdf_fallback` only when offset validation fails
   (box20 t=9.9); engineer's golden SDF t=2 uses direct `hollow_sdf_only` API
   (test-only). Honest method line/watertight verified on CLI-reachable case.
3. Relative display prefix with `-o out` and script path `out/...` renders
   `out/out/final.stl` (resolved-relative, not absolute; cosmetic only).
4. `simplify ratio 0.5` on the flat grid cube also collapses to 12 triangles
   (still strict + 0.0% volume change, ≥50% reduction); acceptable per gate,
   noted for expectations.

**No gate claim is UNVERIFIED:** all P2-A…F criteria were re-derived
independently on exported artifacts at 374a367; the only items not reproduced
from the CLI are the internal golden-test fixture numbers listed above, which
are covered by passing workspace tests and independent equivalent cases.
