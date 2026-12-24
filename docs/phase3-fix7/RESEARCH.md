# Phase 3.8 Research Memo — DR-T1: deep-repair residual defects, root cause, fixes, cancellation

**Author:** @researcher · **Date:** 2026-12-24 · **Code baseline:** `fa3ce67` (source identical to `4647d90` / `50f53db` for all cited files; the software-engineer's in-progress working-tree edits are not cited here) · **Owner file (scratch copy):** `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl`

**Evidence artifacts (scratch, not committed):** `deep_out.stl`, `deep.json`, `deep.log`, `base_report.json` (already produced at baseline), `analysis_deep_out.npz`, `analysis_owlbear_cub.npz`, `analysis_baseline_repair_out.npz`, scripts `analyze.py`, `details.py`, `compare.py`, `sim_pinch.py`, `bench.rs`, `bench_fill.rs`, synthetic rebuilt output `fixed_sim.stl` + `fixed_sim_report.json`. All numbers below were measured on this machine; timings were taken while other agents were building/testing, so use them for order of magnitude/probe selection (the algorithmic `fill_loop` cost is structural, not load noise).

---

## Bottom line

1. **The failure is not the timeout.** Deep repair used 4 of 5 rounds and 80–94 s of the 600 s budget and stopped on the no-progress signature (`deep.rs:347`). It reached an **exact fixed point of the current pass set**, not a time or round shortage.
2. **Three independent defects remain, all created/recreated by hole filling after a removal pass**:
   - **15 duplicate faces** = 15 separate **2-triangle, opposite-winding, zero-volume shells** (extents 0.001–0.06 mm, signed volume ~±1e-17…4.6e-16 mm³). The dedupe pass keeps one face of an opposite-winding pair (`lib.rs:424-444`); the lone triangle is then a 3-edge boundary loop that hole filling closes with the opposite-winding copy (`lib.rs:486-530`, `fill.rs`), recreating the pair every round. All **5** in-memory **inside-out shells** (6 on the exported STL) are these same zero-volume shells: `normalize_shell_orientation` skips components with volume > −eps (eps = diag³·1e-12 = 6.70e-8 mm³, `orient.rs:289-302`) while diagnostics count any `vol < 0.0` (`diagnose.rs:138-147`), and their sign is pure f64/f32 roundoff.
   - **3 non-manifold edges** = 3 **degree-4, winding-balanced pinch edges** (2 forward + 2 backward faces, all in the main shell, lengths 0.0025 / 0.0551 / 0.0360 mm). `remove_non_manifold_faces` keeps the largest opposite-winding face pair and deletes the other two faces per edge (`lib.rs:1269-1355`); round 4 removed 6 faces (2×3), and hole fill re-added exactly 6 faces across the same edges (`fill_holes` 21 triangles). The correct surgery for a degree-4 balanced pinch is **vertex fan splitting**, which already exists and is tested in `crates/repair/src/pinch.rs` but is never called by `repair_with_options` / `deep_repair_with_options` — only by simplify.
   - **The 15 duplicate faces + 3 nm edges are a closed 2-cycle**: the last 21 triangles appended in round 4 (`1,600,019..1,600,039`) are *all* residual defects — 15 duplicate partners + 6 faces on the 3 pinch edges. Round 5 would repeat the identical edit.
3. **Bounded, deterministic, general fix (no file special-casing), verified by simulation on `deep_out.stl`**:
   - adopt `pinch::dedupe_duplicate_faces` semantics in the repair pass (drop **both** faces of an opposite-winding pair; keep one of same-winding; drop all of 3+);
   - add a degree-4-balanced pinch split pass modelled on `pinch::repair_pinches_with_control` (fan split at degree-2-only connectivity, 1e-4·diag inward offset, then minimal-area boundary fill);
   - align the orientation eps between normalisation and diagnostics;
   - hoist/maintain the edge table in `fill_loop` (currently `build_edges` is rebuilt **per hole**, 115 loops × ~0.33 s = 36 s on the 1.6 M input).
   Simulated result: **boundary 0, nm edges 0, nm vertices 0, inconsistent 0, degenerate 0, duplicate 0, inverted 0, shells 4, strict watertight, volume 4378.051480 mm³** (Δ −1e-5 mm³ vs deep output, −0.0008% vs input 4378.087446). A normal baseline `fettle repair` run on the resulting STL reports `Checked — 2 warnings, 0 issues to fix. Mesh is watertight.`
4. **Cancellation/time budget are real gaps.** No cancel token exists in `repair_with_options` / `deep_repair_with_options`; `BusyKind::Repair`/`DeepRepair` are in neither `cancellable()` nor `shows_cancel_unavailable()` (`crates/app/src/lib.rs:604-619`) so the busy card shows no control; `max_time_s` is checked only between rounds (`deep.rs:303`, and only when `round > 1`) and never inside a round. Reaching ≤1 s cancel acknowledgement at 1.6 M tris is achievable with polling at pass boundaries **plus**: per-hole-loop in `fill_holes` (0.33 s/loop currently), per internal face-removal round in `remove_non_manifold_faces` (build_edges 0.22 s), per sample chunk in `check_wall_thickness` (1.74 s monolithic), and skip per-round kernel validation in intermediate deep rounds (0.72 s/round; only the final mesh needs it). Kernel validation is monolithic (~0.72 s at 1.6 M; ~2.5–3 s estimated at the 6 M cap) and is the documented residual overshoot case.

---

## 1. Residual defects in `deep_out.stl` (measured)

### 1.1 Counts

`deep.json` reports on the in-memory f64 mesh; my independent Python analyser welds the written binary STL (`deep_out.stl`, 1,600,040 tris, 799,927 welded verts, bbox (−65.0255, −25.2511, 0.0000)…(−40.4056, −2.4390, 22.8630), diag 40.6110 mm, volume 4378.051481 mm³).

| Metric | In-memory post (`deep.json`) | Written STL (analyser) | Note |
|---|---:|---:|---|
| boundary edges | 0 | 0 | fixed |
| non-manifold edges | 3 | 3 | all degree 4, dsum = 0 |
| non-manifold vertices | 0 | 0 | fixed |
| inconsistent edges | 0 | 0 | fixed |
| degenerate triangles | 0 | 0 | fixed |
| duplicate faces | 15 | 15 groups of 2 faces (30 faces involved) | all opposite-winding |
| shells (vertex-components) | 19 | 19 | main + 3 tiny + 15 two-face |
| inverted shells | 5 | **6** | f32 STL round-trip flipped one zero-volume shell's sign |
| volume (mm³) | 4378.051480518 | 4378.051481 | input 4378.087446 |

The 5 vs 6 inverted-shell difference is itself evidence: those shells have volume ~1e-17…1e-16 mm³, and exporting f32 changes the accumulated sign.

### 1.2 The 3 residual non-manifold edges (all degree-4 winding-balanced pinch edges, main shell)

All are `max_incident = 4`, two faces in each edge direction (`dsum = 0`); each endpoint vertex has exactly **2 edge-connected fans when only degree-2 edges are traversed** (the degree-4 edge does not connect the two sheets). This is the exact input shape `pinch.rs` was written to split.

| # | Endpoints (vertex ids) | A → B coords (mm) | Length (mm) | Incident faces (global id, dir, area mm²) |
|---|---|---|---|---:|
| 1 | 170835 – 586660 | (−55.935753, −13.943707, 5.227398) → (−55.936260, −13.946132, 5.227636) | 0.002489 | 1939 dir− a=4.957e-6 `[170835,133413,586660]`; 1941 dir+ a=4.142e-6 `[502287,170835,586660]`; **1600021** dir− a=3.670e-7 `[170835,180220,586660]`; **1600022** dir+ a=4.128e-7 `[170835,586660,783865]` |
| 2 | 232696 – 335072 | (−49.357704, −6.754131, 7.401443) → (−49.304119, −6.753694, 7.388417) | 0.055147 | 1875 dir− a=8.023e-4 `[335072,232696,376624]`; 1599950 dir+ a=4.954e-4 `[560697,232696,335072]`; **1600030** dir+ a=2.628e-4 `[335072,75682,232696]`; **1600031** dir− a=7.335e-4 `[335072,232696,689608]` |
| 3 | 487315 – 549392 | (−53.752548, −22.235973, 1.753345) → (−53.725277, −22.259455, 1.754935) | 0.036023 | 786 dir+ a=2.437e-4 `[487315,549392,481061]`; 952 dir− a=3.095e-4 `[487315,546934,549392]`; **1600026** dir+ a=2.972e-5 `[549392,231229,487315]`; **1600027** dir− a=2.660e-4 `[549392,487315,18476]` |

Bold face ids are hole-fill triangles from the final round (see §2.2); edges 1 and 3 still have two original pre-fill faces, edge 2 has one original face (1875) and three appended fill faces. The endpoints' 2-fan structure (fan face counts): 170835 (5,4), 586660 (4,3), 232696 (6,4), 335072 (7,3), 487315 (6,3), 549392 (4,4). Under the app's `analyze_vertex_fans` (which traverses **all** edge groups including the degree-4 edge) these vertices look like a single fan, which is why `non_manifold_vertices = 0` even though the mesh is pinched.

### 1.3 The 15 duplicate faces = 15 opposite-winding 2-face shells

Every duplicate group is a pair of faces with the **same three vertex ids and opposite winding parity**, forming an isolated 2-triangle shell of zero volume. They are all in separate vertex-components (shells 4–18 below), none in the main shell. All 15 have one "old" low-index face and one round-4 fill face.

| Group | Faces (old, new) | Centroid-ish coords (mm) | Area (mm²) | Winding parity |
|---:|---|---|---:|---|
| 0 | 1832, 1600037 | (−48.975, −20.152, 10.716) | 3.696e-5 | 1 / 0 |
| 1 | 9, 1600019 | (−61.671, −14.425, 10.048) | 2.172e-6 | 1 / 0 |
| 2 | 1828, 1600035 | (−48.932, −20.132, 10.736) | 4.250e-4 | 0 / 1 |
| 3 | 1829, 1600036 | (−48.884, −20.166, 10.776) | 2.721e-7 | 1 / 0 |
| 4 | 1245, 1600029 | (−56.731, −6.663, 4.106) | 4.076e-5 | 1 / 0 |
| 5 | 36, 1600020 | (−61.672, −14.420, 10.051) | 1.426e-5 | 1 / 0 |
| 6 | 1824, 1600034 | (−49.839, −6.964, 7.209) | 8.913e-5 | 0 / 1 |
| 7 | 547, 1600025 | (−63.959, −19.551, 18.366) | 4.586e-5 | 1 / 0 |
| 8 | 453, 1600024 | (−56.729, −6.656, 4.111) | 6.108e-5 | 0 / 1 |
| 9 | 1844, 1600038 | (−49.089, −20.189, 10.608) | 1.047e-4 | 0 / 1 |
| 10 | 1815, 1600032 | (−56.742, −11.033, 3.713) | 1.543e-4 | 0 / 1 |
| 11 | 1892, 1600039 | (−64.153, −18.425, 17.153) | 2.275e-5 | 0 / 1 |
| 12 | 1822, 1600033 | (−64.160, −18.450, 17.155) | 1.253e-4 | 1 / 0 |
| 13 | 432, 1600023 | (−49.873, −6.981, 7.169) | 7.952e-5 | 0 / 1 |
| 14 | 1012, 1600028 | (−60.530, −11.474, 7.435) | 1.202e-6 | 1 / 0 |

Example full coordinates group 1: A (−61.67094, −14.42357, 10.05003), B (−61.67147, −14.42636, 10.04683), C (−61.67071, −14.42635, 10.04597). All 15 pairs are geometrically coincident micro-triangles (extent 0.001–0.06 mm).

### 1.4 The 19 shells (pieces) and 5/6 inside-out shells

| Shell rank | Tri count | Volume (mm³) | Inverted (STL) | What it is |
|---:|---:|---:|---|---|
| 0 | 1,599,948 | 4378.0511 | no | main body (contains all 3 nm edges) |
| 1 | 38 | +1.9725e-4 | no | original input piece (inverted in input, flipped in round 1) |
| 2 | 14 | +1.7001e-4 | no | original input piece (inverted in input, flipped in round 1) |
| 3 | 10 | +6.5136e-6 | no | new small closed fragment around (−49.399, −6.734, 7.371) |
| 4–18 (15 shells) | 2 each | +2.08e-17 … −4.63e-16 (zero within roundoff) | 6 of 15 negative | the 15 opposite-winding duplicate pairs of §1.3 |

- **All 5/6 inverted shells are 2-face duplicate shells**; their "orientation" is signed-volume roundoff noise. In memory 5 are negative; after f32 STL export 6 are (e.g. shell at (−56.731, −6.663, 4.106) etc.).
- **Input had 14 shells** (`deep.json` pre / input analysis): main 1,599,804 tris + two small solids (38, 14 tris, ~0.14–0.17 mm, volumes −1.97e-4 / −1.70e-4 → flipped by round 1) + 3 two-face duplicate shells + 8 single-triangle micro-shells (0.001–0.16 mm). Repair/bowtie-split/fill rearranged them into 19; dropping the 15 opposite pairs leaves **4 shells** (main + the 38, 14, 10-tri solids, total debris volume 3.7e-4 mm³ ≈ 8.5e-8 of total). Multiple shells are a warning only (`disconnected_pieces`, unchanged), not blocking for strict watertightness.
- After the proposed fixes, the advisory thickness check on the strict-watertight result flags 228 thin-wall areas (thinnest 0.01 mm) — these come from the micro shells/micro features and are an allowed advisory warning per PLAN.

---

## 2. Root cause in code

### 2.1 Duplicate faces: dedupe keeps one face, hole fill restores the opposite copy

- `repair_with_options` step 2 (`crates/repair/src/lib.rs:418-444`): hash `seen` keyed by sorted vertex triple; **the first face is always kept, later duplicates dropped**. For an opposite-winding pair (same 3 vertices, reversed winding) this leaves a single lone triangle.
- A lone triangle has **3 boundary edges** forming a 3-vertex boundary loop. Step 5 (`lib.rs:486-530`, `for lp in &loops { fill::fill_loop(&mesh, lp).or_else(fan_fill) }`) closes that loop with a triangle whose winding is opposite the boundary edge directions — i.e. exactly the opposite-winding copy that was just deleted. The pair is back, now as a 2-face zero-volume shell.
- Round 2+ repeats: dedupe deletes one, fill recreates it. This is an exact **2-cycle**; it cannot converge with the current rules. The same mechanism affects the original input's single-triangle micro shells (each filled into a 2-face duplicate shell) and opposite-winding pairs already present in the input.
- Round-4 proof from `deep.json.actions_taken` and face ids: round 4 did `remove_duplicate_faces 15`, `remove_nonmanifold_faces 6`, `fill_holes 18 (21 triangles)`. The final 21 triangles are face ids `1,600,019..1,600,039`; my analysis shows **15 of them are the duplicate partners in the table above and 6 are the nm-edge faces** (`1600021/22`, `1600026/27`, `1600030/31`). Every residual defect is freshly produced by the round's own hole fill.
- Input already has 4 duplicate-face groups (3 two-tri shells + 1 duplicate in main body, `diagnose.rs` counts 1 per group). Baseline single-pass output (`baseline_repair_out.stl`) has 17 duplicate groups; deep reduced it to 15 but cannot clear the last 15.

### 2.2 Non-manifold edges: remove-best-pair + fill duplicates a pinch forever

- `remove_non_manifold_faces` (`lib.rs:1269-1355`): when an edge group has >2 faces and no fin is found (`boundary_count >= 2` fin pass first, `lib.rs:1296-1302`), it sorts incident faces by area descending and **keeps the two largest faces that have opposite direction**, deleting the rest (`lib.rs:1304-1339`).
- For a degree-4 winding-balanced pinch edge, the four faces are two sheets × two faces (one forward, one backward each). The routine keeps the biggest opposite pair and deletes the two smaller faces. In round 4 that deleted 6 faces across 3 edges, confirming all three edges are degree-4 balanced pinches.
- Deleting those faces opens boundary loops adjacent to the kept pair. The subsequent hole-fill stage triangulates those loops across the *same* endpoints; the fill creates triangles whose edges run on the same degree-4 edge, so the edge is non-manifold again (exactly the 6 appended faces above; edges 1 & 3 keep two original faces plus two new fill faces). Round 5 would delete/refill identically.
- `pinch.rs` already implements and tests the right surgery (`repair_pinches_with_control`, `pinch.rs:366-626`; module docs `pinch.rs:1-50`): partition incident faces at a vertex into fans across **degree-2 edges only**, duplicate vertices for extra fans (`pinch.rs:409-538`), offset by `diag·1e-4` inward with deterministic collision scaling, re-weld, and fill remaining boundary loops with a minimal-area DP (≤128 vertices) (`pinch.rs:573-609`). It handles the "folded pinch whose endpoint pairings disagree" case (one of our 3 edges) by producing a small residual boundary loop and closing it. It is wired into simplify (`simplify.rs:163`) but is **not called anywhere in `repair_with_options` or `deep.rs`**. Its `max_defect_edges = 2048` quick reject does not trip here (3 defect edges).
- Does the bowtie `1e-4·diag` offset create the 3 nm edges? **No — not directly.** Bowtie splitting (`bowtie.rs:194-208`, offset `bowtie.rs:170`) only renames/moves vertices and never adds an edge. Each residual pinch edge retains at least two pre-fill faces (edges 1,3) or one (edge 2) from the input's 13 nm edges (input: 9 degree-4 balanced + 4 degree-3; baseline: 13 degree-4 + 12 degree-3; deep: 3 degree-4). Bowtie splitting does indirectly feed the duplicate-face cycle by detaching tiny single-triangle micro fans (30 bowtie vertices split across rounds: 23+6+1), which become isolated single-triangle shells that hole filling closes into duplicate 2-face shells. The offset itself is fine (needed for STL re-weld survival, and survives f32 export: 0.00406 mm vs f32 ulp ~7.6e-6 mm at |x|≈65).

### 2.3 Inside-out shells: incompatible eps thresholds

- `diagnose_welded` accumulates per-vertex-component signed volume and counts **any** `v < 0.0` as inverted (`diagnose.rs:120-147`).
- `normalize_shell_orientation` computes `eps = diag³·1e-12` (= 6.70e-8 mm³ here) and flips only components with `v < -eps` (`orient.rs:265-309`, lines 289, 292, 299). It uses **edge-connected** components (`face_components`, `orient.rs:266`), while diagnostics report **vertex-connected** components (`vertex_components_masked`, `diagnose.rs:120`); with bowties already split these usually coincide, but the threshold mismatch alone makes a tiny negative-volume shell permanently unflippable.
- The 15 duplicate 2-face shells have |volume| ≤ 4.6e-16 mm³ ≪ eps; their negative signs are never corrected, so `flipped_normals` stays partial even after `inconsistent_edges = 0`. The fix for §2.1 removes all 15 shells, so `inverted_shells` becomes 0 anyway; still align the sign test between the two functions as a latent bug (same eps in both, or normalise flips any negative volume and diagnostics uses eps).
- On disk the f32 export produces 6 negatives vs 5 in memory; do not use sign of a zero-volume shell as a meaningful defect signal.

### 2.4 Is the no-progress stop premature? Is the budget hurting?

- Signature (`deep.rs:300,334-342`) = `(boundary_edges, non_manifold_edges, non_manifold_vertices, inconsistent_edges, degenerate_triangles, duplicate_faces, triangles)`. It omits `inverted_shells` and `shells`. Stop condition `deep.rs:347`: `prev_sig == Some(sig) && collapsed == 0`.
- Here it is **not** premature: round 3→4 leaves the same signature because the pass set literally re-creates the same 15 dups + 3 pinch edges every round (proven above). No number of extra rounds will change the result; a *different* pass is required. Keeping the stop is correct for boundedness.
- Latent weakness: because `inverted_shells`/`shells` are absent, a round that only changes orientation/shell structure could be declared "no progress". Recommendation: include `inverted_shells` and `shells` in the signature tuple (cheap, prevents premature stop on orientation-only changes) but keep the fixed-point stop.
- Budget: `deep.rs:303` checks elapsed only when `round > 1` and only before a round; `repair_with_options` has no deadline/token. So `--max-rounds 1 --max-time 0.001` still runs a full 35–58 s round. The deep loop also calls `repair_with_options` each round, which runs **kernel validation per round** (`lib.rs:589-601`, measured 0.72 s at 1.6 M; with `wall_thickness_mm: Some(0.8)` a per-round thickness check runs too when the round is strict). Not the failure cause here, but it inflates round time and is a major uncancellable chunk; deep should validate kernel/thickness only on the final mesh (or once at the end).

### 2.5 Why a single round takes so long (and why cancel needs per-loop polling)

`fill::fill_loop` calls `forbidden_loop_diagonals(mesh, …)` (`fill.rs:191`), which calls **`build_edges(mesh)` over the entire mesh for every hole loop** (`fill.rs:22-42`, line 29). Measured on the 1.6 M input (release, single-threaded):

| Operation (1.6 M tris unless noted) | Time |
|---|---:|
| `read_mesh` | 0.151 s |
| `weld_exact` | 0.416 s |
| `diagnose_welded` | 0.762 s |
| `build_edges` | 0.220 s |
| `face_components` | 0.348 s |
| `vertex_components` | 0.110 s |
| `boundary_loops` (open input) | 0.30–3.80 s (run variance; normally ~0.3 s) |
| `orient_consistent` | 0.384 s |
| `normalize_shell_orientation` | 0.541 s |
| `split_nonmanifold_vertices` | 0.564 s |
| kernel `validate_with_volume` | 0.717 s |
| `check_wall_thickness(0.8)` | 1.740 s |
| `fill_loop` × 115 loops (input boundary loops) | **36.019 s total, ~0.33 s each (max 0.352 s)** |
| whole `repair_with_options` on raw input | 57.756 s (bench; coordinator CLI single pass 35.5 s under different load) |
| deep repair 4 rounds | 79.991 s (coordinator) / 94.254 s (our `deep.json`) |

The input has 115 original boundary loops, all tiny (lengths 3–10 vertices). Repair round 1 fills 131 loops (extra loops opened by face removals): ~43 s of the round is redundant per-loop `build_edges`. Deep round counts: r1 131 fills, r2 26, r3 20, r4 18 → fill dominates ~60 s of the 80–94 s. **Fix**: build/maintain the edge lookup once per repair pass (or incrementally add fill-triangle edges) and query only the loop's vertices — O(1)·degree instead of O(mesh) per hole. This is a pure performance change; preserve `forbidden_loop_diagonals` semantics (see §5).

---

## 3. Fix design (bounded, deterministic, general — no file special-casing)

### 3.1 Duplicate faces: parity-aware dedupe (drop both of an opposite pair)

Replace the `seen` hash in `repair_with_options` step 2 (`lib.rs:424-444`) with the rule already proven in `pinch::dedupe_duplicate_faces` (`pinch.rs:104-138`):
- group faces by sorted vertex triple; determine winding parity (`pinch.rs:98-100`);
- group size 2 & opposite parity → **drop both** (zero-volume flap/pair);
- group size 2 & same parity → drop one;
- group size ≥3 → drop all (or keep one; pinch drops all, matching meshopt fixup);
- compact/keep original face order; count removed faces in the action (adjust `removed_dup` / message; `diagnose` counts one duplicate per extra face, so report `count` semantics should be clarified: input had 4 duplicate groups = 4 duplicate faces; a dropped pair removes 2 faces — say `removed_dup = 2` in the action detail or count pairs; keep `post.duplicate_faces == 0` as the success signal, which is what status uses).
- Why this terminates: dropping both faces of an opposite pair removes the entire 2-face shell (no boundary edges remain because each edge's only two faces were the pair). If an opposite pair is embedded on a main-shell surface (its edges also have neighbour faces), dropping both opens a 3-edge hole; the next hole fill inserts exactly one triangle matching the surface orientation (boundary-loop direction) and the duplicate is gone; no partner remains to regenerate it. This is deterministic and bounded; isolated single-triangle shells are still first filled into a pair, then both dropped the following round (converges in ≤2 rounds), or alternatively delete isolated 1-face shells directly before filling (same effect, one round faster).
- Test on synthetic meshes: (a) box + isolated opposite-winding pair → pair removed, box watertight, 1 shell, volume unchanged; (b) box + opposite-winding copy of a face (existing `pinch.rs` `flap_pair` fixture) → pair dropped then hole refilled, watertight, volume 8000; (c) box + isolated single-triangle shell → deep ends 1 shell/0 dup/watertight.

### 3.2 Residual degree-4 winding-balanced pinch edges: fan split instead of face removal

Two implementation options; both reuse `pinch.rs` logic:

- **Preferred (surgical, cheap at 1.6 M)**: before `remove_non_manifold_faces` deletes anything, classify each non-manifold edge group:
  - `count == 4` and winding-balanced (`2` forward + `2` backward, `dsum == 0`, 4 distinct faces) → **pinch edge**: do not remove its faces; mark endpoints for fan splitting;
  - everything else (3-face fins, unbalanced groups, count ≥5, repeated-face groups) → current removal rule (keep best opposite pair, delete rest), so `removes_nonmanifold_fin` and hostile inputs keep working.
  For marked vertices, split fans using degree-2-only edge connectivity (`pinch.rs:421-538` logic): keep the first fan at the original vertex, clone the vertex for each extra fan moved by `normalize(mean(other fan vertices) − p) · (diag·1e-4)`, deterministic collision bump `1+0.37·attempt+0.013·k`, bound max splits (e.g. 4096) and max defect edges (2048). Re-weld exact. The split leaves zero non-manifold edges; if endpoint fan pairings disagree (folded pinch, as on edge 2), a small boundary loop remains (our edge 2 produced one 4-edge loop `[232676, 335050, 799885, 799884]`) — run the existing hole-fill loop stage (or pinch's DP `triangulate_loop`) to close it (2 triangles for the 4-loop, measured). Must be done inside the same repair pass before the hole-fill step so a following round starts clean; fill new loops after splitting.
- **Simple reuse**: call `repair_pinches_with_control` (`pinch.rs:366`) on the mesh as an extra pass when non-manifold edges remain after `remove_non_manifold_faces`/fill (or before). It already does dedupe (helper above), sliver nudge, fan splitting, DP boundary fill, weld; bounded (`max_passes 8`, `max_splits 4096`, `max_fills 512`, `max_seconds 20`, `max_defect_edges 2048`), deterministic, returns `watertight` honestly. Costs a full edge-table/HashMap pass over 1.6 M (allocate `vfaces Vec<Vec>` etc.; estimated low single-digit seconds; hoisting would help); for the 3-edge case a targeted endpoint-only implementation is cheaper and avoids touching healthy vertices/slivers.
- Simulated on `deep_out.stl` after dedupe: 6 multi-fan vertices (the 6 pinch endpoints), 6 fan splits; split result: nm edges 0, nm vertices 0, boundary 4 at edge 2 → filled with 2 triangles; final strict watertight (see §3.4 numbers). No other vertices were candidates, so the surgical pass touches only the pinch neighbourhood.
- What could go wrong: moving endpoints by 0.00406 mm (1e-4·diag) can alter micro-features (<8 µm) and changes volume by ~1.8e-5 mm³ here (0.0000004%); cap the pass to degree-4 balanced edges, bound splits, and re-check strictness/volume after; if a split creates >cap or leaves non-manifold, fall back to the old removal path and report honestly. A split on a genuinely thin wall could push one sheet through another locally — strict self-intersection check is disabled above 50 k tris (`diagnose.rs:177`), so rely on bounded offset and tests; do not apply to huge defect counts (cap 2048 edges, like pinch).

### 3.3 Orientation threshold alignment

After §3.1 all 15 zero-volume shells disappear, so `inverted_shells` = 0 (simulated: main + 3 positive tiny shells). Separately fix the semantic mismatch: use the same `eps = diag³·1e-12` in `normalize_shell_orientation` (`orient.rs:289-302`) and the diagnostics' inverted-shell tally (`diagnose.rs:140-147`), or make normalise flip every negative-volume component (then diagnose's `v < 0` is meaningful). Note `strict_watertight` only checks total `volume > 0.0` (`diagnose.rs:63-71`), so this is report honesty, not strictness. Also add `inverted_shells` (and `shells`) to the deep signature (`deep.rs:334-342`).

### 3.4 Simulated end-to-end result (proves the classes are closed)

Run on `deep_out.stl` in Python following §3.1 + §3.2 + fill (script `sim_pinch.py`; loaded into baseline release `fettle repair`):

| Stage | tris | boundary | nm edges | nm verts | inconsistent | dup faces | shells | inverted | volume (mm³) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| deep_out (disk) | 1,600,040 | 0 | 3 | 0 | 0 | 15 (30 faces) | 19 | 6 | 4378.051481 |
| after parity dedupe | 1,600,010 | 0 | 3 | 0 | 0 | 0 | 4 | 0 | 4378.051481 |
| after fan split | 1,600,010 | 4 | 0 | 0 | 0 | 0 | 4 | 0 | 4378.051498 |
| after 2-tri loop fill | **1,600,012** | **0** | **0** | **0** | **0** | **0** | **4** | **0** | **4378.051480** |

Strict watertight: yes (0 boundary/nm/nmv/inconsistent/degenerate, volume > 0). Volume change vs input: 4378.087446 → 4378.051480 = **−0.0008%** (deep output itself was 4378.051481, so the new passes change volume by −1e-5 mm³). Shells=4: main + 38/14/10-tri debris, all positive volume. A normal `fettle repair fixed_sim.stl --json` (baseline release binary) reports **`Checked — 2 warnings, 0 issues to fix. Mesh is watertight.`** with 4 disconnected pieces + 228 thin-wall areas (min 0.01 mm) advisories; exit 0. In deep report this becomes `fixed_count>0`, `remaining_count=0`, `strict_post=true` → status `repaired`, exit 0. **No special-casing of the owner file**: the rules apply to any opposite-winding duplicate pair and any degree-4 winding-balanced pinch edge.

### 3.5 Performance fix for hole filling (supports cancel + budget)

`forbidden_loop_diagonals` must query which existing edges connect two non-consecutive loop vertices and have group size ≥ 2 (`fill.rs:22-42`). Instead of `build_edges(mesh)` per loop, build the edge-count map once before the `for lp in &loops` loop and **update it with each fill triangle's edges as they are appended** (or query only loop vertices' adjacency, O(sum degree)); semantics identical to current behaviour because newly created fill edges become visible to later loops in the current code too. 115 loops × 0.33 s → milliseconds; repair round time drops by ~25–40 s. Keep the existing `fill_loop` signature as wrapper if desired.

### 3.6 Tests to add (small synthetic meshes, deterministic)

1. Box + isolated opposite-winding duplicate pair (2 faces, 0 volume) → deep/repair 0 dup, 1 shell, watertight, volume 8000.
2. Box + isolated single-triangle shell → deep ends 0 dup/1 shell/watertight (no perpetual pair).
3. Two tetrahedra sharing an edge (`two_tetra_pinch` fixture, `pinch.rs:705-725`) → `deep_repair` strict watertight, 0 nm edges/verts, volume preserved ±1e-3%, identical on repeat run (determinism).
4. Folded pinch fixture (endpoint fan pairings disagree, e.g. 2 tetra sharing edge with one tetra winding reversed or a small quad around the pinch) → split + 4-edge fill ends strict watertight, 0 boundary.
5. Box + tiny negative-volume shell (volume magnitude below eps) → diagnose/normalise agree (no perpetual inverted shell).
6. Robustness: box + 3-face fin (`removes_nonmanifold_fin`) still removed via old path; >2048 defect edges rejects pinch pass and falls back honestly.
7. Keep `deep_repair_nonconverging_fixture_stays_honest` honest — add the new passes, then verify this fixture still fails (if the new passes legitimately fix it, replace the fixture with a still-unrepairable one; do not delete the honesty assertion).

---

## 4. Cancellation and time-budget design

### 4.1 Current gaps (baseline)

- `repair_with_options` (`lib.rs:327`) and `deep_repair_with_options` (`deep.rs:282-286`) take no cancel token; only `simplify.rs` (`AtomicBool`, `simplify.rs:73-96,302-307`) and `pinch.rs` (`repair_pinches_with_control(..., progress, &AtomicBool) -> Option<…>`, `pinch.rs:366-371`) have control hooks.
- `deep_repair_with_options` progress callback is `FnMut(&str, usize, usize, usize)` (phase, round, done, total) with phases `"repair"`, `"clean"`, `"diagnose"`; no sub-round progress. `max_time_s` checked at `deep.rs:303` only (`round > 1`); invalid values fall back to 600 s (`deep.rs:290-294`).
- App: `start_async_repair` creates `cancel = Arc<AtomicBool>` and only **pre-checks** it before spawning (`lib.rs:3122-3124`); worker calls `engine.repair_for_ui(..., &mut cb)` (`lib.rs:3135-3143`) with no token. `BusyKind::cancellable()` = Boolean | Simplify (`lib.rs:604-608`); `shows_cancel_unavailable()` = Hollow/Cut/Emboss/Lithophane/Settle (`lib.rs:610-619`); Repair/DeepRepair/Import are in neither → busy card renders **no control** (`lib.rs:6491-6515`). `cancel_async` sets token, clears busy, sets `Cancelled. Scene unchanged.` (`lib.rs:3169-3177`); `poll_async` discards results if `w.cancel` or generation mismatch (`lib.rs:3185-3191`). So once the token is threaded, stale results are already safe.
- `crates/scene/src/engine.rs`: `repair_for_ui` (`engine.rs:1201-1224`) takes only progress; mutates scene/undo only at the end on `ok` (~engine.rs:1297-1338). `execute_with_cancel` (`engine.rs:467-500`) already restores scene/undo if cancelled; `exec_repair` (`engine.rs:1055-1066`) ignores cancel; `execute_import_with_progress` (`engine.rs:791`) has progress but no cancel token; `Command::Repair` sync path ignores token.
- CLI: `cmd_repair` deep call at `main.rs:1019`, single pass `main.rs:1026`; exit decided at `main.rs:1124-1130` (exit 1 if remaining or artifact not strict). No signal handler/Ctrl-C crate in `Cargo.lock` (no `ctrlc`/`signal-hook` currently).

### 4.2 Proposed repair API (additive, keeps existing signatures)

In `crates/repair`:
```
pub enum RepairStop { Cancelled, TimeBudget }

pub fn repair_with_control(
    input: &Mesh,
    opts: &RepairOptions,
    progress: &mut dyn FnMut(&str, usize, usize), // phase name, done, total (passes/holes)
    cancel: &AtomicBool,
    deadline: Option<std::time::Instant>,
) -> Result<RepairOutcome, RepairStop>;

// existing wrapper, unchanged behaviour:
pub fn repair_with_options(input, opts) -> RepairOutcome { … }

pub fn deep_repair_with_control(
    input: &Mesh, opts: &RepairOptions, deep: &DeepRepairOptions,
    progress: &mut dyn FnMut(&str, usize, usize, usize),
    cancel: &AtomicBool,
) -> Option<DeepRepairOutcome>; // None iff cancelled

// existing wrapper remains, passing a local never-cancelled AtomicBool:
pub fn deep_repair_with_options(...) -> DeepRepairOutcome { … }
```
(Alternatively `RepairControl` struct holding `cancel/deadline/progress`; the exact shape is engineer's choice. Keep `deep_repair_with_options`/`repair_with_options` ABI/behaviour identical for all existing callers/tests/`cleanup_boolean_output`.)

- Add `#[serde(default, skip_serializing_if = "Option::is_none")] pub stopped: Option<String>` to `DeepRepairSummary` (`lib.rs:233-239`), values `"watertight"`, `"no_progress"`, `"round_budget"`, `"time_budget"`. Existing JSON shape tests (`deep_repair.rs:145-161`) only check presence/types of old fields, additive is safe. Lets CLI/UI distinguish a real timeout from a fixed-point failure (UX §3: never claim timeout unless budget fired).
- `deep_repair_with_control` computes `deadline = start + max_time_s` and passes it to each `repair_with_control`; treats `Err(Cancelled)`/`None` → returns `None` immediately; treats `Err(TimeBudget)` → abandons the in-flight round mesh, keeps `current` (last completed round) and finalizes with `stopped="time_budget"`; if round 1 was aborted before completion (`current` = None), finalize on the original input with a synthesized honest report (pre/post diagnose, no actions, status `clean`/`could_not_repair` as appropriate, `deep.rounds = 0`) and skip optional thickness/kernel validation; do not call `repair_with_options` again during finalization. Between rounds: check `cancel` then deadline then `max_rounds`; record `stopped` for remaining cases. `max_time_s` invalid/NaN keeps existing fallback (deep.rs:290-294).
- Skip per-round kernel validation (and thickness when options supply it) during intermediate deep rounds: add an internal `RepairOptions`/flag or a `validate` bool parameter so `repair_with_control` inside the deep loop runs with validation off; deep's finalization runs it once on final mesh (`deep.rs:400-424`) and retains honest `kernel_status`. Saves 0.72 s/round + removes uncancellable intermediate calls.

### 4.3 Poll points, chunking and achievable latency (measured at 1.6 M)

Check helper: `fn checkpoint(cancel:&AtomicBool, deadline:Option<Instant>) -> Result<(),RepairStop>` — check `cancel.load(Ordering::Relaxed)` first (Cancelled), then deadline; relaxed ordering matches every other token in the codebase. Poll at start, between passes, and inside:

| Pass | Measured at 1.6 M | Poll placement | Max latency contribution |
|---|---:|---|---:|
| `weld_exact` | 0.416 s | before/after (optionally inside every 65 536 tris) | 0.42 s (≤65 k chunk ~20 ms) |
| pre/post `diagnose_welded` | 0.762 s | before/after; optionally chunk edges/shell pass | 0.76 s (chunkable to <50 ms) |
| degenerate filter / duplicate dedupe | <0.3 s + dedupe group pass | per 65 536 tris; fixed map before start | ~50 ms |
| `remove_non_manifold_faces` | up to 16 × ~0.22 s edge builds | top of each internal `for _round in 0..16` and every 65 536 faces | 0.25–0.35 s |
| `orient_consistent` | 0.384 s | between passes (chunk optional) | 0.38 s |
| `boundary_loops` | 0.3–3.8 s (varies; normally ~0.3) | before; inside edge scan optional | ≤0.4 s typical; 3.8 s worst observed (chunk recommended) |
| `fill_holes` per loop | **0.33 s/loop** (115 loops = 36 s) | **each loop iteration** (and inside `fill_loop` before spade CDT for giant loops) | 0.35 s; **~ms after §3.5 hoist** |
| `split_nonmanifold_vertices` | 0.564 s | before/after; chunk vertex loop (8192) if 6 M | 0.56 s / <50 ms chunked |
| `normalize_shell_orientation` | 0.541 s | before/after (chunk optional) | 0.54 s |
| `merge_overlapping_shells` | skipped >500 k (`lib.rs:1384`); for ≤500 k `find_intersecting_pairs` bounded 20 k + kernel union per group | before/after each group; kernel union is monolithic | small meshes; kernel union uncancellable (document; same as kernel ops) |
| `collapse_sliver_triangles` | scans 1.6 M per iteration up to 64 | once per iteration + chunk scan | one scan/chunk (~0.05–0.1 s) |
| final kernel validation | 0.717 s | before/after; can't interrupt manifold-rust | 0.72 s at 1.6 M; ~2.5–3 s estimated at 6 M cap (`kernel_validate_max_tris`) |
| `check_wall_thickness` | 1.740 s (4000 rays stride) | **before + every 64 samples** (add `_with_cancel` / callback); also before TriMesh build | ~0.1 s + TriMesh build; add cancel check after build |

With the bolded polls (fill loop, nm rounds, thickness chunks) plus pass boundaries, **cancel acknowledgement at 1.6 M is ≤ ~0.8 s** in the worst single pass (diagnose 0.76 s, kernel 0.72 s; normally fill-loop/round checks give ≤0.35 s). At the 6 M validation cap, `diagnose_welded`/`orient`/`normalize`/split scale ~4× and kernel ~2.5–3 s; to hold ≤1 s at 6 M add chunk checks inside `diagnose_welded`/`weld_exact`/`split_nonmanifold_vertices` (atomic load per 65 536 items is negligible) and accept or bound the final kernel call (option: cap `kernel_validate_max_tris` for UI or skip kernel validation when cancel arrives before it). Deep finalization checkpoints: before final diagnose, before thickness, before kernel validation, before writing report; `None` on cancel discards everything (no partial mesh/report).

### 4.4 Deep-loop mid-round time-budget semantics

- `deadline` = `start + max_time_s` (the same wall clock as `deep.elapsed_s`), passed down. Check it before round 1 only if already expired/zero; otherwise each pass polls it.
- On `TimeBudget` inside a round: discard the in-progress mesh (never publish partial pass output), keep last completed `current`; set `deep.rounds` = completed rounds, `stopped="time_budget"`, `watertight` = strict(last completed mesh)/false; skip optional final thickness & kernel validation (set `kernel_status = "skipped (time budget reached)"` or run if plenty of grace—simpler skip and honest); final `diagnose_welded` on `current` (~0.76 s grace). This bounds total wall to `max_time_s` + one poll slot (~0.3–0.8 s) + final diagnose (~0.8 s). If 0 rounds completed, result is the unchanged input with `rounds=0` and status `clean` if it already was clean/watertight else `could_not_repair`; CLI exit 1.
- `max_rounds` remains a hard round cap; `stopped="round_budget"` if exhausted while not watertight and no-progress; existing `deep_repair_nonconverging` expectations (`rounds <= 3`, not `"repaired"`) stay satisfied. `deep_repair_respects_round_and_time_budgets` (`max_rounds=1, max_time=600`) completes round 1 normally. Tiny-budget test (`deep_repair.rs:164-191`, `max_time=1e-9`) now returns quickly with `rounds = 0` (assert is `<= 1`; still passes) — verify report construction for zero rounds (no panic, finite elapsed).

### 4.5 CLI behaviour

- **Cancel**: currently no handler; either add a small signal handler (e.g. `ctrlc` crate; not currently in `Cargo.lock`) that stores the same `Arc<AtomicBool>`/`AtomicBool` token passed to `repair_with_control`/`deep_repair_with_control`, or rely on default SIGINT termination. With handler: on `None`/`Err(Cancelled)` print `[repair] cancelled — no output written` to stderr, **do not write `-o` output or `--json`** (output writing is after the repair call at `main.rs:1100-1110`; ensure cleanup if partial file existed), exit **130** (128+SIGINT). Default SIGINT already kills before writes and leaves no artifact (write happens at end); document either way.
- **Time budget exhaust**: `command` finishes normally with the last completed mesh + honest report containing `deep.stopped = "time_budget"`; stderr `[repair] deep repair stopped: time budget reached (N round(s), X s)`; report already carries remaining issues; exit logic unchanged (`main.rs:1124-1130`: exit 1 when not strict/remaining > 0). If time budget hit but last completed mesh happens to be strict watertight & 0 remaining, exit 0 is fine (report says repaired; stopped time_budget only if it stopped before checking watertight — in practice watertight is detected at end of round before next deadline check, so success wins). CLI `--max-time` already exists (`main.rs:919-931`); no new flag needed except signal token.
- `--json` report gets additive `deep.stopped` (optional); human output note only when `time_budget` fired (never claim timeout on fixed-point/no-progress stops; UX §3).

### 4.6 `crates/scene` + app worker changes

- Add `Engine::repair_for_ui_with_control(..., cancel: &AtomicBool, progress: &mut dyn FnMut(&str,usize,usize,usize)) -> Result<Outcome, ExecError>` (existing `repair_for_ui` delegates with a local never-cancelled token so tests/harness unchanged). Inside: call `repair_with_control` (single) / `deep_repair_with_control` (deep); on cancel return `Err(ExecError::op("repair was cancelled"))` **before** any scene mutation/undo push (`engine.rs:1297-1338`); on time-budget outcome build the report from the returned partial result (existing `RepairMeta`/report dialog logic unchanged). `exec_repair` (`engine.rs:1055`) should thread the `execute_with_cancel` token too (via `repair_with_control`; `execute_with_cancel` already rolls back scene on cancel, `engine.rs:482-491`). `execute_import_with_progress` (`engine.rs:791`) needs a cancel variant (`execute_import_with_progress_cancel`) passed to `read_mesh_ex_progress` so Import's async worker can cancel; `start_async_import` currently passes no token (`lib.rs:3051` uses `execute_import_with_progress`), and `cancellable()` must include `Import` for UX check 70.
- App `start_async_repair` (`lib.rs:3097-3145`): pass `&cancel_thread` into `repair_for_ui_with_control`; keep progress cb (`phase=="repair"` updating round/max for deep only; for normal Repair UX keeps elapsed-only text, no percent required). `cancel_async` already flips token, clears busy, sets `Cancelled. Scene unchanged.` (`lib.rs:3169-3177`); poll_async already drops stale results (`lib.rs:3185-3191`) — verify scene/digest/undo remain untouched because worker mutates only its cloned engine and result is discarded. Add `BusyKind::Repair | BusyKind::DeepRepair` (and `Import` once wired) to `cancellable()` (`lib.rs:604-608`); make sure they are **not** in `shows_cancel_unavailable()`; busy card then renders `Cancel operation` (`lib.rs:6491-6505`). UX optional transient `Cancelling…` can be handled in app without engine changes (button click currently calls `cancel_async` and card disappears immediately; UX delta allows immediate).
- `cleanup_boolean_output` (`lib.rs:262-275`) remains wrapper using no-cancel deep; boolean kernel ops that call it stay uncancellable (`Cancel unavailable` for Cut/Emboss/Hollow etc. unchanged). Optionally add `_with_control` later; not required for DR-T3.

---

## 5. Regression risks

- **Phase 3.7 matrix** (`docs/phase3-kernel/PHASE3_7_REPORT.md`): owlbear repair 14.05 s / deep 22.85 s / simplify 837,836 tris / multi_shell etc. Fixes change repair output only for meshes containing opposite-winding duplicate pairs or degree-4 balanced pinch edges; owlbear-class repaired outputs currently have none (they are pre-repair inputs for simplify; simplify uses its own pinch path `simplify.rs:163` unchanged). Re-run the 50/50 matrix (`tools/verify/phase3_7_baseline_matrix.py`; note engineer/tester are touching it) and owlbear cells. Volume drift from pinch offsets is tiny (measured 1.8e-5 mm³ after split, total −1e-5 mm³ vs old deep result); any matrix fixture with such defects could shift volume slightly — check result thresholds.
- **Goldens**: `crates/ops/tests/golden` has 22 cases (`golden.rs` checks triangles/vertices/volume/bbox/mesh hash). Ops paths that call `cleanup_boolean_output` (booleans, hollow, emboss fallback, scene boolean auto-repair `engine.rs:2008-2025`) could change output if a golden input triggers the new passes. Expect no change for clean/valid cases; if a hash changes, determine whether the old output contained a pinch/opposite-flap and coordinate regeneration, not silent UPDATE_GOLDEN.
- **Existing repair tests**: `removes_duplicate_shell` (same-winding duplicate box) stays identical (keep one); `flap_pair_is_deduped` (pinch.rs) matches; `removes_nonmanifold_fin` (3-face unbalanced fin) must still take the removal path; `splits_bowtie_vertex` STL round-trip must stay green (offset survives f32); `deep_repair_converges_where_single_pass_leaves_a_sliver` must converge; `deep_repair_nonconverging_fixture_stays_honest` (long-edge sliver) must still be honestly unrepairable — new passes must not accidentally fix it (or replace fixture, never drop assertion). `fuzz_regression.rs` CDT crash fixture must not panic.
- **Report wording/counters**: parity dedupe dropping 2 faces changes `removed_dup`/action strings for opposite pairs; tests/cli harness assertions on exact counts (`run_report_notes`, `pipeline.rs`, UI harness `scenarios.rs` repair text) may need updating if a fixture has opposite pairs; `disconnected_pieces` issue message still reports original `pre` shell count (14) while final shells drops to 4 — pre-existing `patch_issues` behaviour (`deep.rs:211-248` leaves `unchanged` entries untouched); decide if count should refresh (not blocking). `thin_walls` on owner file becomes 228 areas/min 0.01 mm once strict watertight (advisory allowed; exit 0, `issues_remaining=0`).
- **Determinism**: group maps must not drive face output order; keep original face order when filtering duplicates, sort fan components by lowest face id (as `pinch.rs:513`), iterate vertices by id, deterministic collision scaling (pinch.rs:523-531). No RNG; no HashMap iteration order dependency in any new pass. Repeat-run equality test on fixtures.
- **Performance**: hoisting the edge table in `fill_loop` must preserve forbidden-diagonal behaviour including edges introduced by earlier fill triangles (maintain counts incrementally or query adjacency by loop vertices). Any deviation could fill a hole using an existing edge and create a new non-manifold edge (exact bug class we are fixing). Deep skipping intermediate kernel validation must still set final `kernel_valid/kernel_status` honestly; `deep.json` assertions in tester gate expect final kernel status `NoError` on repaired mesh.
- **Cancel changes**: `deep_repair_with_options`/`repair_with_options` wrappers must remain behaviour-identical for all existing callers (cli combine, cleanup_boolean_output, ops, tests). New `None` return only via new control API. App worker must not push undo / mutate scene on cancel (worker operates on cloned engine; `poll_async` drops result on token/generation — verified lines above); ensure `cancel_async` status remains `Cancelled. Scene unchanged.` and report dialog not opened by stale result.
- **6 M kernel caveat**: final `validate_with_volume` is monolithic; on meshes near `kernel_validate_max_tris` cancel latency can exceed 1 s. Document as known boundary or lower UI cap/skip validation after cancel clicked (must not claim validated).

---

## Sources (all cited to baseline `fa3ce67` = source at `4647d90`/`50f53db`)

- `crates/repair/src/lib.rs:327-1263` (`repair_with_options`); dedupe `418-444`; remove nm call `446-451`; fill `485-530`; bowtie `532-553`; normalize `555-570`; overlap merge `572-579`; kernel validation `581-607`; `remove_non_manifold_faces` `1269-1355`; `merge_overlapping_shells` `1378-1480`.
- `crates/repair/src/deep.rs:282-504` (`deep_repair_with_options`); time check `303`; sliver collapse `22-101,321`; diagnosis/signature `333-342`; no-progress `347-350`; finalize `353-503`.
- `crates/repair/src/fill.rs:22-42` (per-loop `build_edges`), `144-257` (`fill_loop`, forbidden check `191`).
- `crates/repair/src/pinch.rs:1-50` (design), `98-138` (`dedupe_duplicate_faces`), `366-626` (`repair_pinches_with_control`), fan split `409-538`, boundary fill `573-609`, `638-675` (`drop_orphan_components`).
- `crates/repair/src/simplify.rs:73-96,163,302-307` (cancel/progress pattern; pinch wired only there).
- `crates/geom/src/diagnose.rs:63-71` (`strict_watertight`), `120-147` (shells/inverted), `152-169` (duplicate count), `171-194` (bowtie/self-intersection, 50 k cap).
- `crates/geom/src/orient.rs:265-309` (`normalize_shell_orientation`, eps at 289, condition 292/299), `137-173` (`face_components`), `181-233` (`vertex_components_masked`).
- `crates/geom/src/bowtie.rs:29-185` (fan analysis, offset line 170), `194-208` (`split_nonmanifold_vertices`).
- `crates/repair/src/thickness.rs:28-130` (4000 samples loop `45-91`).
- `crates/scene/src/engine.rs:467-500` (`execute_with_cancel`), `791-...` (`execute_import_with_progress`), `1055-1066` (`exec_repair`), `1201-1338` (`repair_for_ui`), `2008-2025` (boolean deep auto-repair).
- `crates/app/src/lib.rs:604-619` (`cancellable`/`shows_cancel_unavailable`), `3097-3145` (`start_async_repair`), `3169-3187` (`cancel_async`/`poll_async` stale gate), `6416-6530` (busy card, cancel button at `6491-6505`).
- `crates/cli/src/main.rs:1013-1028` (deep/single calls), `1100-1130` (write/artifact/exit), `919-931` (`--max-time` parsing).
- `docs/phase3-kernel/PHASE3_7_REPORT.md` (phase 3.7 baseline matrix/guards), `docs/phase3/ux.md`/`docs/phase3-fix7/UX_DELTA.md` (busy-card contract).
