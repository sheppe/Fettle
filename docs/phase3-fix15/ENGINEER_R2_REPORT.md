# DR15-T2 R2 — Engineer report: seam-zone splice clean reference (DR-F14-1)

STATUS: DONE — implementation, UX contract copy, tests, owner + controls + corpus +
regression fixtures verified; final gates green; committed.

## Summary
- **Kernel wrapper** (`fettle_kernel::rebuild_solid_positive_simplified`):
  finite input check via `to_mesh_gl`, `Manifold::from_mesh_gl64` status NoError,
  `rebuild_solid(WindingRule::Positive)` status check, `simplify(tol)` status +
  non-empty check, `export`; only crate naming manifold-rust. Unit tests cover a
  clean/overlapping box fixture and open-mesh error.
- **Seam module** (`crates/repair/src/seam.rs`, private `mod seam;`):
  - Trigger (D-F15-10): pre scalar gates exact (checked self intersections 1..=100,
    tris<=150k, boundary/NM-edge/inconsistent/dup/degen=0, volume>0, !scale_warning);
    pair list from `find_intersecting_pairs(mesh,None,101)` must match the pre count;
    pair-face AABB union-find with gap `0.005*diag` gives 1..=8 clusters, each cluster
    bbox diag `<=0.25*diag`; pair-face count `<=max(64,tris/100)`. Owner: 4 clusters
    (14,4,12,7 faces), max 8.9% diag; cube 65% diag skipped; dragon/owl skipped by
    scalar pair/tri guards before pair-list/kernel work.
  - Reference oracle (D-F15-9): tolerance ladder `[1x,0.5x,2x,0.25x,4x] * diag*4.3e-6`,
    first `rebuild_solid_positive_simplified` that quantises positions to f32, welds,
    drops zero-area (`<=diag^2*1e-12`) and duplicate debris, and validates strict
    watertight, duplicate_faces=0, positive finite volume, tris>0, 0 pairs
    (`find_intersecting_pairs` cap1000). Owner accepted on the first 1x attempt
    (23,720 tris reference; 4 zero-area debris dropped).
  - Splice matching: face-coordinate multiset keys are sorted f32-bit vertex triples
    (signed zero canonicalized); removed raw faces absent from the reference; connected
    components by shared coordinate edges; boundary edge sets matched 1:1 against
    reference face components blocking all raw loop edges; ambiguous/missing matches,
    non-empty-boundary unmatched reference components with new faces, or unmatched new
    reference faces → `None`. Unmatched reference regions whose faces are raw-identical
    are ignored (raw copies stay). Zone = removed components containing a pair face or
    a face incident to a vertex with >1 edge-connected fan (fan scan extracted from the
    diagnostics/bowtie path in `topology.rs`, no duplicated traversal). Zone guards:
    components<=16, zone raw faces<=max(2000,5% tris). Owner: 238 removed comps, 8 zone
    comps, 155 removed raw faces, 95 replacement faces.
  - Emission: raw faces outside the zone in original raw order (positions bit-exact);
    zone reference faces collected then sorted by canonical face-coordinate key
    (reference face id tie-break), then emitted in that deterministic order. Vertex
    table built in first-emission order keyed by canonical f64 coordinate bits (raw
    positions preserve exact bits; reference positions are f32-quantised), so shared
    loop vertices merge and untouched raw faces remain byte-identical.
  - Final validation before returning Some: strict watertight, duplicate_faces=0,
    triangles>0, shells==pre.shells, 0 pairs (cap1000), |ΔV|<=0.0001*pre.volume,
    every untouched pre shell volume preserved within 0.01 mm^3 (matched bijectively),
    touched-shell sum within global tolerance, every raw face outside zone present in
    output, `fettle_kernel::validate_with_volume` Ok and `inspect` self_intersecting=false.
    Any failure returns None; the pre-pass mesh is untouched (rollback).
  - Cancellation: `RepairControl::poll` checked around trigger, reference attempts,
    component/emission/validation loops, and before/after kernel calls; integration polls
    immediately after the pass so a deadline/cancel during it stops the pipeline.
- **Integration** (`repair_with_control_impl`): called right after weld + pre diagnostic
  and before dedupe/topology stages. On Some: replace mesh, push `remesh_seam_zones`
  count=`clusters` with UX message; guard all later stages (`!seam_applied`) so no extra
  actions run on the clean result; pre raw counts still drive issue construction.
- **UX contract** (now present, `docs/phase3-fix15/UX_DELTA.md` §1/§2):
  action message exact `Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces.`;
  self-intersections fixed copy exact `Fixed: resolved 29 self-intersections (rebuilt 4
  seam zones).` (general singular-aware template, only when seam resolves self issue to
  0; issue count 29 + detail `{found_pairs:29,intersecting_pairs:0}`); NM all-resolved
  copy `Fixed: resolved 12 non-manifold vertices.`; found/left unchanged/thin lines and
  Result sentence exact UX §1; `notes:[]`; exit0.

## Files (commit `fix(repair): seam-zone splice clean reference + guarded zone remesh (DR15-T2)`)
- `crates/kernel/src/lib.rs` — wrapper + unit tests
- `crates/repair/src/seam.rs` — seam pass + unit tests (5)
- `crates/repair/src/topology.rs` — extracted fan scan / `bowtie_incident_faces_polled`
- `crates/repair/src/lib.rs` — integration, guards, UX action/fixed copy
- `crates/repair/tests/seam_splice.rs` — rollback/trigger-negative/determinism tests (3)
- `docs/phase3-fix15/ENGINEER_R2_REPORT.md`

## Numbers (release, own runs)
### Owner ship (`owner/DnD_-_Ship_2.stl`, sha 8caa4f02…e670)
- Normal: **exit 0**, status/verdict **repaired**, wall **~2.28–2.37 s**; 24,858 tris,
  11,781 verts; 3 shells (19,990 / 2,436 / 2,432); per-shell volume pair_probe
  `689576.121501 / 681.164962822 / 681.166910452`; total 690,938.4533740776
  (Δ −0.049942 mm3 = −0.00000723%); boundary/NM-edges/NM-verts/inconsistent/degen/dup
  all **0**; pairs **29 -> 0** (independent `pair_probe` count0, strict true, signed
  volume 690938.4533740707); changed faces: removed **155**, new **95**, identical
  **24,763**; thin_walls **360** (display thinnest 0.01 mm; detail min 0.012 mm,
  threshold0.8), disconnected_pieces 3 unchanged; issues found2/fixed2/remaining0,
  warnings2, notes[]; actions only `remesh_seam_zones ×4`; kernel validate Ok,
  inspect self_intersecting false.
  - Exact Result: `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
  - Output bytes deterministic across two runs (same sha256 `492287c0…`); report JSON
    differs only in the recorded `command`/output path.
  - Re-run repair on the clean output (idempotence): exit0, **checked**, actions `[]`,
    issues only disconnected+thin (found0/fixed0/remaining0/warnings2), 0 pairs strict.
  - `--deep` on raw ship: exit0, **rounds 1**, `stopped:"clean"`, `watertight:true`,
    actions `remesh_seam_zones ×4`, same Repaired Result, no Note; deep elapsed ~2.29 s.
  - `--deep` on clean output: exit0, rounds1 `stopped:"clean"`, actions `[]`, Checked
    2 warnings Result.
- Tolerance ladder attempts on owner: 1 (1x accepted).
- Changed faces outside zone: **0** (24,763 raw faces identical; 155 removed/95 new).
- Small-shell volumes unchanged to printed exact: 681.1649628 / 681.1669105 mm3.

### Controls / regression fixtures
- `clean_box`: clean exit0, 12 tris, 0 actions (status/action identical; hash compare
  against baseline output not meaningful because baseline did not write output).
- `bowtie_thin`, `closed_pin_thin`, `cross_bowtie`, `cube_spike_120k`: exit/status/pairs
  identical; output sha256 **byte-identical** to baseline for all four; no remesh action.
- Cavities: `cavity_sphere` checked vol31363.279354, `cavity_owl_sub5` could_not_repair
  vol4110.054449 (1055 pairs unchanged), `inverted_sphere` repaired33507.634606,
  `clean_cube` clean1000 — all **byte-identical** to baseline, no remesh.
- Generated corpus sweep 321: identical histogram `clean26 · checked20 · repaired250 ·
  flagged25`, 0 timeouts/errors, 1.52 s, **0 non-wall record diffs** (all 321 unchanged).
- Dragon raw normal: exit1, wall12.39s, partially_repaired, pairs 1401->1401, NM5->0,
  actions `remove_duplicate_faces3, remove_nonmanifold_faces7, fill_holes7,
  split_bowtie_vertices7`; core report equal to baseline fixture record.
- Dragon repaired: exit1, wall10.23s, could_not_repair, pairs1401->1401, NM0->0, actions[];
  core equal baseline.
- Owlbear raw normal: exit1, wall34.90s, partially_repaired, pairs785->960, NM24->12,
  8 found/5 fixed/3 remaining, actions identical baseline (no remesh; thin suppressed by
  boundary_edges8); core equal baseline.
- Owlbear raw deep: exit1, wall115.20s, 3 rounds, pairs785->975, NM24->12, 8 found/6 fixed/
  2 remaining, actions identical baseline (no remesh); core equal baseline.
- Owlbear repaired: exit1, wall30.21s, could_not_repair, pairs1055->1055, NM0->0, actions[];
  core equal baseline.
- No `remesh_seam_zones` action on any fixture; all skip before kernel work.
- Synthetic E2E seam fixture: **not constructible** from the shape generators tested
  (dented grid/icosphere fixtures get clean kernel references but raw boundary loops
  do not match because the reference cuts new intersection vertices / re-triangulates
  planar grids; the wavy dented slab passes trigger+reference but rolls back on loop
  mismatch). Covered instead by unit tests of the trigger guards, cluster guard,
  canonical face/edge keys, a synthetic **face/edge-map splice success** (cube top and
  bottom alternative diagonals: 4 removed/4 new, 2 components, byte-deterministic,
  strict/volume-equal/kernel-valid), and a **rollback mismatch** + an integration
  rollback fixture asserting no remesh action and honest residual report. Owner-ship
  E2E is verified by the tester probe.

## Tests added (5 unit in seam.rs, 1 unit in kernel, 3 integration in seam_splice.rs)
- kernel `rebuild_tests`: clean/overlapping box rebuild valid; open mesh error.
- seam unit: trigger scalar guard table (unchecked/0/>100/>150k/boundary/NM edge/
  inconsistent/dup/degen/volume/scale); cluster guard large reject/small accept;
  face/edge key rotation/winding/signed-zero invariance; successful synthetic face-map
  splice top+bottom; mismatched reference rollback leaves raw untouched.
- integration: wavy dent rollback no remesh action; trigger negatives clean/open/dup/
  flip/overlap never remesh; clean box deterministic + deep clean no-op.
- Workspace tests: 374 passed / 0 failed / 0 ignored (adds kernel 2, seam unit 5,
  seam integration 3; existing 364).

## Gates (final tree, foreground)
- `cargo fmt --all --check` -> FMT_OK
- `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0
- `cargo test --workspace` -> **374 passed / 0 failed / 0 ignored** (was 364; +2 kernel,
  +5 seam unit, +3 seam integration = +10)
- `python3 scripts/check-license-headers.py` -> `RESULT: PASS — 111/111 files with SPDX, 0 missing`
- `cargo xtask layers` -> `xtask layers: OK — 10 core crate(s) checked, no UI dependencies`
- `python3 tools/verify/phase4/check_docs.py` -> `DOCS CHECK: PASS — 27/27 checks`
- `cargo build --release -p fettle-cli -p fettle-app` -> exit 0

## COPY/EXPECTATIONS FOR TESTER & UX
- UX §1/§2 exact owner copy implemented and verified in CLI/JSON: action message,
  Found/Fixed/Left/Result lines, issues order/counts/detail, `notes:[]`, exit0.
- Owner normal/deep raw outcomes now clean (repaired/checked; deep round1 clean; no notes).
- Owner thin_walls is 360 with detail min 0.012 mm (display/Found "0.01 mm"); gate
  THIN_AREAS/THIN_MIN need the D-F15-11 re-baseline (360, actual detail).
- `remesh_seam_zones` action count=4; message includes 155/95 counts. No action detail
  map (report item only has code/count/message); optional detail not emitted.
- Controls and corpus unchanged; dragon/owl expected unchanged (scalar trigger skips).
- Rollback fixture: seam returns None and the existing pipeline/report runs unchanged.

## QUESTIONS
- None blocking; confirm thin-walls detail min 0.012 vs display 0.01 in R3 gate update.

## NEXT
- Finish fixture matrix, final gates, commit explicit paths, update this report with
  commit hash; tester runs `phase3_fix15_gate.py --stage after` at pin; UX/tech writer.
