# DR16-T2 R2 — Engineer report: deep forced bowtie-completion fallback (D-F16-10/11)

STATUS: DONE — implementation, UX_DELTA exact copy, unit tests, owner deep determinism,
re-deep/normal/controls/corpus, and all gates verified; committed.

## Summary
- Added `completion_gate` + `complete_residual_bowties_if_topology_closed` in
  `crates/repair/src/deep.rs` (D-F16-10/RESEARCH §5.2):
  - Gate (general, scale-free): `boundary_edges==0 && non_manifold_edges==0 &&
    inconsistent_edges==0 && degenerate_triangles==0 && duplicate_faces==0 &&
    self_intersections_checked && self_intersections>0 && non_manifold_vertices>0`.
  - Deep finalization only: after the round loop and final repair-budget polled
    diagnosis, before report assembly/patching; applies after any executed deep stop
    (`no_progress`, `round_budget`, `time_budget`). Normal repair untouched; the
    0-round timeout-report path is untouched (no executed round).
  - Calls existing `fettle_geom::split_nonmanifold_vertices(&mut mesh)` (all fans,
    durable deterministic offsets; its semantics unchanged), re-diagnoses with
    `topology::diagnose_welded_polled` + `repair_diagnose_options`, and accepts only
    when NM vertices==0, boundary/NM-edge/inconsistent/degenerate/duplicate all 0,
    self-intersections checked, and `strict_watertight` true. Otherwise restores the
    pre-pass mesh and diagnostics exactly (`None` rollback). Polls `ctl` before/after
    split and diagnosis; no kernel call. Residual pairs are recomputed honestly.
  - Rollback snapshot avoids duplicating the full position table: the split only
    appends fan-copy positions and rewrites triangle slots, so it saves the triangle
    array + position length and restores exactly on rejection.
  - Accepted result: action `complete_bowtie_splits`, count=`split_vertices` (12),
    appended after prior round actions; final diagnostics drive post/issue counts.
- Report/copy aligned to committed `docs/phase3-fix16/UX_DELTA.md`:
  - Action exact: `Split 12 remaining bowtie vertices to close topology; intersecting
    pairs remain blocking.` (single action appended after 13 prior actions).
  - NM fixed exact: `Fixed: resolved 24 non-manifold vertices (12 split at completion
    to close topology).`; count24 outcome fixed detail remaining0 (+ existing
    separated8 retained).
  - Disconnected fixed updated from round report for final 4 shells: count **10**
    (=14-4), detail `{shells_before:14, shells_after:4}`, sentence `...; 4 shells
    remain.` (found line unchanged `Found 14 ...`).
  - Self blocking unfixed count **1029**, detail `{found_pairs:785,
    intersecting_pairs:1029}`, existing plain-integer increase branch (`Could not
    fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs
    changed during repair. ...`).
  - Deep note self-only, exact plain integer: `Note: deep repair stopped after 3
    rounds — no further progress: 1029 self-intersections (blocking) remain.`
  - Result exact: `Result: Partially repaired — 8 found, 7 fixed, 1 remaining
    (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin
    walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no
    further progress: 1029 self-intersections (blocking) remain.`
  - `result`: status/verdict `partially_repaired`, watertight true, volume
    4378.051471398857, found8/fixed7/remaining1/warnings1, exit **1**, never
    repaired/checked; `deep {rounds:3, watertight:true, stopped:"no_progress",
    elapsed_s...}`; notes exactly `[deep_repair_no_progress]`; thin sparse detail
    `{areas:223, min_thickness_mm:0.008, threshold_mm:0.8}`.
- Post-JSON consistency: deep finalization re-diagnoses with the repair-budget
  diagnostic (`self_intersections_checked:true`) and assigns `report.post=final_diag`;
  CLI artifact reconcile uses `repair_diagnose_options` (2M-tri budget) on the written
  STL. JSON `post` in both `-o` runs is
  `{triangles:1600010, shells:4, self_intersections:1029,
  self_intersections_checked:true, non_manifold_vertices:0, boundary_edges:0,
  non_manifold_edges:0, inconsistent_edges:0, degenerate_triangles:0,
  duplicate_faces:0, watertight:true, volume:4378.051471398857}`.
  (`pair_probe`'s own `diag.self_intersections:0, checked:false` is that tool's
  default size-bound diagnostic; its independent `pairs.count` is 1029 and the
  report post is the repair-budget count.)

## Files (commit `fix(repair): complete residual bowties at deep finalization (DR16-T2)`)
- `crates/repair/src/deep.rs` — gate, completion/rollback, action, `patch_issues`
  completion/disconnected copy, 4 unit tests.
- `docs/phase3-fix16/ENGINEER_R2_REPORT.md`

## Tests added (4, workspace 374 -> 378)
- `deep::completion_tests::gate_truth_table` — false for NM0, boundary_edges>0,
  non_manifold_edges>0, inconsistent, degenerate, duplicate, pairs0, unchecked; true
  baseline.
- `accepted_completion_closes_topology_honestly_and_is_deterministic` — closed-edge
  synthetic triple-box bowtie+pairs fixture: gate true, returns split count, final
  NM0/boundary0/NM edges0/inconsistent0/deg0/dup0/strict true/pairs still >0;
  identical mesh+diag on fresh clone; second call gate-false no-op.
- `rollback_on_zero_split_and_failed_validation_restores_mesh_and_diag` — zero
  splitter returns None unchanged; injected corrupting splitter (appends position,
  pops triangle -> boundary) returns None and restores exact positions/tris and
  serialized diagnostics.
- `completion_patch_updates_nm_and_disconnected_ux_copy` — exact UX NM fixed
  sentence/count24/remaining0 and disconnected count10/shells_after4/4-shells line.

## NUMBERS — owner deep (`Owlbear_Cub_01_32mm.stl`, sha 36a599da…13df)
- Run A: exit **1**, wall **100.32 s**, peak RSS 792,452 KB; deep elapsed **73.431 s**,
  rounds **3**, stopped **no_progress**, watertight **true**.
- Run B: exit **1**, wall **103.36 s**, peak RSS 791,084 KB; deep elapsed **74.241 s**,
  rounds3 no_progress watertight true.
- Both output sha256 **`d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2`**
  (byte-identical). Core JSON identical apart from `command` path / `elapsed_s`.
- Diagnostics post: 1,600,010 tris, 799,883 verts, shells **4**, boundary0,
  non_manifold_edges0, non_manifold_vertices **0**, inconsistent0, degenerate0,
  duplicate0, self_intersections **1029** checked true, watertight true, volume
  **4378.051471398857** (Δ +0.000000159 vs pre-completion deep 4378.051471239498; Δ −0.03597485 vs raw 4378.087446251694; within D-F16-7).
- Independent `pair_probe` on output STL: strict_watertight **true**, signed volume
  **4378.0514713987895**, 4 shells (main 1,599,948 tris + 38 + 14 + 10 tris),
  pairs **1029** (823 distinct faces, uncapped), topology all zero.
- Kernel: `kernel_valid true, kernel_checked true, NoError (volume 4378.051471)`.
- Issues: open_holes fixed115; flipped fixed64; duplicate fixed4; self unfixed
  blocking count1029 detail `{found_pairs:785, intersecting_pairs:1029}`; degenerate
  fixed1; NM edges fixed13; NM vertices fixed24 detail `{remaining:0, separated:8}`
  fixed line UX exact; disconnected fixed10 detail `{shells_before:14,
  shells_after:4}`; thin unchanged223 detail min0.008. found8/fixed7/remaining1,
  warnings1, notes deep-only.
- Actions: 13 prior actions unchanged (including `split_bowtie_vertices` count8),
  appended last `complete_bowtie_splits` count12 with exact UX message (14 actions
  total).
- Researcher `deep_splitall.stl` sha `455fb5e5…fec8` vs ours `d52afb4d…`: face
  coordinate/order records are **identical** (all 1,600,010 faces, exact triples and
  order); only 55 STL normal records differ because our writer computes normals from
  the in-memory f64 moved-vertex positions (same f32 coordinates on disk) while the
  researcher's probe wrote normals from imported f32 coordinates. Same geometry,
  volume, shell structure, pair count.
- Re-`--deep` on output: exit1, **could_not_repair** 1 found/0 fixed/1 remaining,
  warnings2, pairs1029→1029, NM0, boundary0, shells4, actions **[]**, rounds2
  `no_progress`; gate false (NM0), no completion action; face coordinates/order
  identical to input (output bytes differ only by normal recomputation on re-read).
- Thickness: 223 areas, min detail 0.008 mm, warning unchanged.
- Runtime/peak: wall 100.3–103.4 s vs baseline pin 101.5 s (within noise/+~2 s);
  no kernel in completion; peak RSS measured 774 MiB (791–792 MB) vs baseline
  researcher runs 618–748 MiB (632,576 / 766,460 KB); added rollback tri-array
  snapshot + split offset index; far below 1.7 GB kernel route.

## Controls / regression (own release runs)
- Normal raw owlbear: exit1, 29.04 s, partially_repaired 8/5/3, pairs785→960,
  NM24→12, boundary8, shells3; core equal baseline `normal.json`.
- Ship normal: exit0 repaired 2/2/0, 1.93 s, pairs29→0, action remesh×4; output sha
  `492287c0…` byte-identical baseline. Ship deep: exit0 round1 clean, 2.55 s, output
  sha byte-identical baseline. Ship re-repair: exit0 checked, actions[].
- Dragon raw: exit1 partially_repaired pairs1401→1401, 9.43 s; core equal baseline
  and output sha `93155ee0…` byte-identical baseline. Dragon repaired: exit1
  could_not_repair 1401→1401, 8.58 s; core equal + output sha `809bef1a…`
  byte-identical.
- Owlbear_repaired.stl: exit1 could_not_repair 1055→1055, NM0, 29.14 s; core equal
  baseline and output sha `3ca03fba…` byte-identical.
- Clean box: normal clean exit0; deep round1 stopped clean exit0, output unchanged.
- Generated corpus sweep 321: identical histogram `clean26 · checked20 · repaired250
  · flagged25`, 0 errors/timeouts, 1.27 s, 0 non-wall record diffs.
- No fixture/control deltas; no completion action on any non-owlbear fixture.

## Gates (final tree, foreground)
- `cargo fmt --all --check` -> FMT_OK
- `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0
- `cargo test --workspace` -> **378 passed / 0 failed / 0 ignored**
- `python3 scripts/check-license-headers.py` -> `RESULT: PASS — 111/111 files with SPDX, 0 missing`
- `cargo xtask layers` -> `xtask layers: OK — 10 core crate(s) checked, no UI dependencies`
- `python3 tools/verify/phase4/check_docs.py` -> `DOCS CHECK: PASS — 27/27 checks`
- `cargo build --release -p fettle-cli -p fettle-app` -> exit 0

## COPY NOTES FOR TESTER & UX
- Implemented committed UX_DELTA §1/§2/§4 exactly: all 18 item lines, action
  message, NM fixed template, disconnected count10/14→4/“4 shells remain.”, self
  1029 plain integers, deep note plain1029, Result `Mesh is watertight but not
  cleanly printable.` + Warning before Note, JSON fields/notes, post diag checked
  true1029 shells4.
- Output sha is deterministic `d52afb4d…`; differs from researcher `455fb5e5…` only
  in 55 recomputed normal records (face coords/order identical) — no geometry diff.
- Re-`--deep` on output gate false/no geometry change/no completion action; report
  `could_not_repair` with self1029 + disconnected4 + thin223 and 2-round Note.
- Normal repair on raw and all controls unchanged; corpus0 deltas.
- Peak RSS measured ~774 MiB (vs baseline run range 618–748 MiB in scratch);
  expected ~650 MB was approximate; no kernel call added. If R3 records RSS, use the
  measured VmHWM figures 792,452 / 791,084 KB (~774 MiB).

## QUESTIONS
1. Peak RSS measured 791–792 MB (774 MiB) due to `split_nonmanifold_vertices`'s
   offset index + rollback tri snapshot, above the ~650 MB estimate and above the
   618 MiB baseline run but comparable to the 748 MiB baseline deep_r3 measurement.
   No 4 GB/1.7 GB kernel memory; confirm this is acceptable for R3 documentation
   (or whether a tighter cap is required).
2. No other open questions; all D-F16-10/11 UX strings implemented verbatim.

## NEXT
- Tester R3: update after-gate to fallback state at commit pin, verify own pair_probe
  1029/strict/4 shells/volume/determinism/controls/corpus + new 378-test count.
- UX R3 check 100 real-pointer dialog/status/re-import at pin; writer close-out.
