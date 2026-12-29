# Phase 3.8-fix 6 (phase3-fix13) — Independent verification (DR13-T3)

> **Status: IN PROGRESS — baseline recorded at `33eb9a8`; R1 fix pending.**
>
> Scope (PLAN D-F13-1…6, right-sized verification D-F13-5): the repair quality bundle.
> **A — Branch A**: repair diagnostics check self-intersections up to 2,000,000 triangles
> (pair cap 100,000), residual pairs are blocking and the verdict is never `Repaired` while they
> remain; no `self_intersections_unchecked` note when checked; thin-wall warnings stay computed;
> honest found/remaining counts; no misleading "overlapping shells" copy for intra-shell residue.
> **B — DR9-F1**: nested cavity shells (odd nesting depth, negative volume) are legitimate —
> `inverted_shells` counts only sign-vs-depth mismatches, `normalize_shell_orientation` flips only
> mismatches, repairing a cavity mesh preserves volume/geometry; truly inverted shells still fixed.
> **C — DR9-F2 (R2)**: repair adds **0** intersecting pairs (owlbear 785 → 785, was 1,037 one
> pass / 1,055 deep; dragon 1,401 → 1,401).
>
> Independent of the engineer's diff: checks derive from the owner ask ("Let's tackle the repair
> quality bundle next"), PLAN D-F13-1…4, `docs/phase3-fix13/UX_DELTA.md` §1–§4 and
> `docs/phase3/ux.md` §16 check 81.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix13/VERIFICATION.md` | **IN PROGRESS** (baseline recorded) |
| Probe runner | `tools/verify/phase3_fix13_probes.py` | DONE — baseline run 704.6 s, exit 0 |
| Pair probe helper | `tools/verify/pair_probe/` (`pair_probe <stl>`: ungated `find_intersecting_pairs` + shell stats) | DONE |
| Gate | `tools/verify/phase3_fix13_gate.py` (`probes`, `fix9_targeted`, `checks`; `--stage r1\|r2`) | DONE — negative self-test at baseline: **GATE FAIL** (39 checks: 15 pass / 24 fail) |
| Baseline evidence | `tools/verify/results/phase3-fix13/baseline/` | DONE (`pin.txt`, `probes/`, `gate_negative_selftest/`) |
| After-R1 evidence | `tools/verify/results/phase3-fix13/after_r1/` | PENDING (engineer R1 pin) |
| After-R2 evidence | `tools/verify/results/phase3-fix13/after_r2/` | PENDING (DR9-F2, R2) |

## 1. Contract and fixtures

**Rulings (PLAN):** D-F13-1 Branch A on for repair diagnostics ≤ 2,000,000 tris via an explicit
option (non-repair callers keep their behaviour/cost; above the bound the Branch B disclosure
stays). D-F13-2 honest verdicts: `post.self_intersections_checked = true`; `Found {n}
self-intersection(s) (blocking) — faces pass through each other.` + Fixed/Could-not-fix lines;
residual pairs are remaining blocking issues → status `partially_repaired`/`could_not_repair`,
never `Repaired`; counts match the real pair counts; deep offer per check 73; no unchecked note;
no "overlapping shells were not merged" copy for intra-shell residue; thin-wall warnings still
computed; CLI and app/JSON share one sentence source. D-F13-3 cavity parity (odd nesting depth =
cavity, negative volume expected; `inverted_shells` counts only mismatches; repair of a valid
cavity mesh leaves it geometrically unchanged — `owl_sub5_out` volume 4,110.054 mm³ before and
after; fix9 cleanup path stays consistent; open shells are not cavities). D-F13-4 repair adds no
new intersecting pairs (owlbear 785 → ≤ 785; dragon 1,401 → ≤ 1,401; watertight/outcome set
preserved). D-F13-5 right-sized verification. D-F13-6 baseline before fix; negative self-test.

**Normative UX copy (`docs/phase3-fix13/UX_DELTA.md`, landed in the working tree during R1):**
§1.1 item lines (`Found {n} self-intersections (blocking) — faces pass through each other.`;
`Could not fix: {n} self-intersections (blocking) — repair left all {n} intersecting triangle
pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a
modelling tool or run deep repair.`; partial form `… {pre−post} of {pre} intersecting triangle
pairs resolved; {post} remain. …`; never "overlapping shells were not merged" for intra-shell
residue); §1.2 exact `Result:` sentences per fixture (dragon_repaired `Could not repair — 1
found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.
Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; dragon raw `Partially repaired — 5 found, 4
fixed, 1 remaining (self-intersections). …`; owlbear raw `Partially repaired — 8 found, 6
fixed, 2 remaining (open holes, self-intersections). Mesh is NOT watertight.`; thin-wall
`Warning: thin walls …` suffix kept); §2 bound sentence for > 2,000,000 tris (`Note:
self-intersections were not checked for meshes above 2,000,000 triangles.`); §3 cavity repair
(no flipped/reoriented copy, volume/tris unchanged, `Checked — 1 warning, 0 issues to fix. Mesh
is watertight.` for the 2-shell synthetic); §4 DR9-F2 residual-pair honesty (785 → 785).

**Pinned fixtures** (scratch copies, never committed; sha256 checked on every probe run):

| Fixture | sha256 | Notes |
|---|---|---|
| `dragon_head_1.stl` | `16f71859…f2fcb253` | raw, 500,037 tris, 1,401 pairs |
| `dragon_repaired.stl` | `b972c440…853e3d0` | 500,040 tris, strict, 1,401 pairs |
| `Owlbear_Cub_01_32mm.stl` | `36a599da…ca80c13df` | raw, 1,599,871 tris, 785 pairs |
| `owlbear_repaired.stl` | `b4a92c1e…bb5baf` | 1,600,010 tris, strict, 1,055 pairs (deep-repair file) |
| `sphere_cavity.stl` | `0f5d727b…a3eb5c` | `fettle run`: sphere r20 − sphere r8 concentric → 6,176 tris, 2 shells (3,968 + 2,208), volume 31,363.279 mm³ |
| `sphere_inverted.stl` | `fdaa13d4…290bfb` | `fettle run` sphere r20 (3,968 tris), every triangle flipped; −33,507.635 mm³ |
| `cube_spike_120k.stl` | `5eb96ded…efdfd3` | 120,000-tri single-shell grid cube, top vertex at (5.03, 5.07, −2) → **6 pairs** (7 faces), volume 999.88 mm³ |
| `cube_clean.stl` | `f6afb6e5…24e684` | 120,000-tri clean grid cube, 0 pairs, 1,000.0 mm³ |
| `owl_sub5_out.stl` | `7fb8e09a…14ecf98` | fix9 `owl_sub5` rebuild (`owlbear_repaired` − sphere r4 @ (−52.7,−13.8,12)): 1,600,970 tris, 5 shells (1,599,948 / 960 cavity / 38 / 14 / 10), section volumes 4,378.051 + (−267.997) = **4,110.054 mm³**, 1,055 pairs |

**Acceptance checks (gate `probes` step, 37 checks after calibration against the baseline run):**
Branch A — checked true pre+post; reported pair counts equal the independent ungated
`pair_probe` counts pre+post; expected pair counts (dragon 1,401 → 1,401; owlbear raw 785 →
1,037 at R1 / 785 at R2; owlbear_repaired 1,055 → 1,055; cube_spike 6 → 6); verdict
`partially_repaired`/`could_not_repair` (+ exit 1); residual `self_intersections` issue with
severity `blocking`, outcome `unfixed`/`partial`, count == pre, `detail.intersecting_pairs ==
pre`; issue arithmetic per fixture (dragon_repaired 1/0/1, dragon_raw 5/4/1, owlbear_repaired
1/0/1, owlbear_raw 8/6/2, cube_spike 1/0/1); no `self_intersections_unchecked` note or "not
checked" text; exact Found/Could-not-fix lines and Result sentences per `UX_DELTA` §1.1/§1.2
(dragon + cube exact at R1; owlbear raw exact at R2 only — its R1 post > pre is the DR9-F2
defect); legacy `issues_found[]` `self_intersection` message; warnings count (1/1/2/0/0); thin
walls kept (dragon 19 areas both, owlbear 223); no "overlapping shell" copy; kernel valid;
outputs strict (except raw owlbear, not watertight by nature); R2: owlbear raw post == pre ==
785. Cavity — volumes preserved (sphere 31,363.279 ±1e-3; owl_sub5 4,110.054 ±0.01), shells
preserved, `check_mesh` cavity_shells 1 before/after, `inverted_shells == 0` pre+post, no flip
copy ("flipped faces"/"reoriented"/`flip_shells`), `geometry_changed == false`, tri counts
equal, `cavity_sphere` exact `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.`;
`cavity_owl_sub5` status honest (clean/checked, or could_not/partially **only** from residual
self-intersections — it carries the owlbear's 1,055 pairs); one negative-volume shell counted
as cavity before and after. Controls — inverted sphere still `Repaired` with `flipped_normals
3968 fixed`, volume −33,507.635 → +33,507.635, strict; clean 120k cube `clean`, checked true,
0 pairs, no note, exact `Result: Already clean — 0 issues found. Checked 120,000 triangles; the
model was not changed.` `fix9_targeted` — fix9 gate `probes` (15 boolean probes),
`kernel_validate`, `combine_cli`, `corpus_boolean`, `repair_honesty` still pass. `checks` — fmt,
clippy `-D warnings`, layers, license, SPDX, docs 27/27, `cargo test --workspace`, release
build, static audit.

## 2. Baseline at `33eb9a8`

Pin (`baseline/pin.txt`): code `33eb9a8892eaebf31a16f9f47fb49c103e479844` (`33eb9a8`; capture
HEAD `ef24cab` adds only `docs/phase3-fix13/**`; `git diff 33eb9a8..ef24cab -- crates tools`
empty). Release built from a clean `git archive 33eb9a8` tree (`baseline-src/`, 3m49s, exit 0):

| Binary | sha256 |
|---|---|
| `pin/fettle` | `c316087d3bd6c2d61ebc6378aa448005f755c92c4edcc1b447d4713c886f64ed` |
| `pin/fettle-app` | `dd480e5a7eb161312c76e623a0de894c7e82c4a8f1aa323e3436e7441b4ce426` |
| `pin/pair_probe-baseline-33eb9a8` (built against the `33eb9a8` crates) | `fb0bee75bd0b549bd41899799774c670e47d55c07ba9591e1b4d3898741a7fda` |

### 2.1 Baseline probe matrix (`baseline/probes/summary.json`; run 12:24:55→12:36:40, 704.6 s)

`fettle repair <fixture> -o <out> --json <report>` on scratch copies; pair counts from
`pair_probe` (ungated `find_intersecting_pairs`, cap 200,000) on input and output; strictness
from independent `check_mesh.py`.

| Probe | Exit | Wall s | Verdict | `Result:` line (baseline) | Pairs in → out | checked pre/post | Notes |
|---|---|---|---|---|---|---|---|
| `dragon_raw` | 0 | 2.93 | `repaired` | `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` | **1,401 → 1,401** | false / false | note `self_intersections_unchecked`; issues open_holes 5 fixed, duplicate_shells 3 fixed, nonmanifold_edges 7 fixed, nonmanifold_vertices 5 fixed, thin_walls 19 unchanged |
| `dragon_repaired` | 0 | 2.29 | `checked` | `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` | **1,401 → 1,401** | false / false | thin_walls 19 unchanged |
| `owlbear_raw` | 1 | 15.17 | `partially_repaired` | `Result: Partially repaired — 7 found, 6 fixed, 1 remaining (open holes). Mesh is NOT watertight. Note: self-intersections were not checked for meshes above 50,000 triangles.` | **785 → 1,037** | false / false | one-pass repair adds 252 pairs (the 785 → 1,055 deep figure is the `owlbear_repaired.stl` file); kernel rejected (`mesh is not closed and manifold`) |
| `owlbear_repaired` | 0 | 15.05 | `checked` | `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` | **1,055 → 1,055** | false / false | disconnected_pieces 4 unchanged + thin_walls 223 unchanged |
| `cube_spike_120k` (synthetic >50k) | 0 | 0.33 | `clean` | `Result: Already clean — 0 issues found. Checked 120,000 triangles; the model was not changed. Note: self-intersections were not checked for meshes above 50,000 triangles.` | **6 → 6** | false / false | 120k strict single-shell mesh with 6 real intra-shell pairs labelled clean |
| `cavity_sphere` (DR9-F1) | 0 | 0.12 | `repaired` | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` | 0 → 0 | true / true | **flipped_normals 2,208 fixed**; volume **31,363.279 → 35,651.990 mm³** (+4,288.710 = 2× the 2,144.355 mm³ cavity); check_mesh cavity_shells **1 → 0**; pre.inverted_shells 1 → 0 |
| `cavity_owl_sub5` (DR9-F1) | 0 | 7.66 | `repaired` | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` | 1,055 → 1,055 | false / false | **flipped_normals 960 fixed**; volume **4,110.054 → 4,646.048 mm³** (+535.994 = 2× sphere r4); 5 shells; check_mesh cavity_shells **1 → 0**; cached 960-tri shell signed volume −267.997 → +267.997 |
| `inverted_sphere` (control) | 0 | 0.08 | `repaired` | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` | 0 → 0 | true / true | flipped_normals 3,968 fixed legitimately; volume −33,507.635 → +33,507.635; strict |
| `clean_cube` (control) | 0 | 0.39 | `clean` | `Result: Already clean — 0 issues found. Checked 120,000 triangles; the model was not changed. Note: self-intersections were not checked for meshes above 50,000 triangles.` | 0 → 0 | false / false | 120k clean mesh also skips the check at baseline |

Baseline reproduces the fix9 / PLAN numbers: dragon 1,401 pairs unreported with `Repaired` /
`Checked` + unchecked note; owlbear raw 785 → 1,037 (one-pass repair adds pairs); the deep
`owlbear_repaired.stl` fixture 1,055 pairs; cavity repair flips the nested shells and inflates
volume (4,110.054 → 4,646.048; synthetic 31,363.279 → 35,651.990). All three workstreams fail at
baseline (D-F13-6).

### 2.2 What must be updated deliberately at the fix pin

- `tools/verify/ui_harness/src/fix14.rs` (`ui_fix14_dragon_repair`, tester-owned): `f14_clean`
  treats only `Repaired`/`Checked` as clean and `f14_dragon_status_thin_wall_digits` requires
  the status to start with `Repaired "` and allows the Branch B note suffix — it encodes Branch
  B on the 500k dragon. Update to Branch A semantics (`partially_repaired`/`could_not_repair`
  expectations, no note suffix) at the after pin and re-run that one harness case (targeted,
  D-F13-5; no full harness suite).
- `tools/verify/phase3_fix9_gate.py` `repair_honesty` is branch-agnostic (accepts
  `checked=true` as honest; records `branch`) — no change needed; it is re-run in
  `fix9_targeted` and must report `branch: checked`.
- `crates/repair/tests/repair_integrity.rs` (`large_mesh_report_discloses_unchecked_…`) encodes
  Branch B on a large synthetic mesh — engineer-owned, updated in the fix commit (workspace
  tests).
- `fix9` boolean probes/kernel_validate/combine_cli/corpus_boolean are unchanged contract —
  re-run targeted in `fix9_targeted`.

### 2.3 Gate negative self-test at baseline (`baseline/gate_negative_selftest/`)

Run (run 3, final gate code): `phase3_fix13_gate.py --stage r1 --only probes --fettle-bin
$S/pin/fettle --pair-probe $S/pin/pair_probe-baseline-33eb9a8 --fixtures $S/fixtures
--work-dir $S/baseline_work` → **GATE FAIL, exit 1** (`baseline/gate_negative_selftest/gate.json`,
elapsed 480.3 s): `step probes ok=false`, **39 checks: 15 pass / 24 fail**.

- Passing at baseline (fixture / control / measurement checks): `runner_ok`, `all_probes_present`,
  `fixture_pins_match`, `no_probe_timeout`, `branch_a_expected_pair_counts` (the baseline pair
  counts 1,401 / 785→1,037 / 1,055 / 6 are reproduced), `branch_a_warnings_count`,
  `branch_a_no_overlapping_shells_copy`, `branch_a_thin_walls_kept`, `branch_a_kernel_valid`
  (strict-expected probes), `branch_a_outputs_strict`, `cavity_shells_preserved`,
  `inverted_shell_still_fixed`, `all_outputs_strict`, plus the two gate checks
  `runner_exit_zero`, `summary_written`.
- Failing at baseline (the defects): Branch A — `branch_a_checked_true`,
  `branch_a_counts_equal_ungated_probe`, `branch_a_verdicts_not_repaired`,
  `branch_a_residual_blocking_issue`, `branch_a_issue_arithmetic`,
  `branch_a_no_unchecked_note`, `branch_a_found_line_exact`,
  `branch_a_could_not_fix_line_exact`, `branch_a_issue_detail_intersecting_pairs`,
  `branch_a_legacy_issue_found_message`, `branch_a_result_line_exact`,
  `r1_owlbear_raw_result_partial_honest`, `branch_a_result_never_repaired`; DR9-F1 —
  `cavity_sphere_volume_preserved`, `cavity_owl_volume_preserved`,
  `cavity_classified_by_check_mesh`, `cavity_inverted_shells_zero`, `cavity_no_flip_copy`,
  `cavity_no_geometry_change`, `cavity_sphere_status_exact`, `cavity_owl_status_honest`,
  `cavity_no_unchecked_note`, `cavity_negative_shell_is_cavity`; control — `clean_cube_clean_and_checked`.

An earlier identical run of the same gate (before the `branch_a_kernel_valid` check was narrowed
from all Branch A probes to the strict-expected four — owlbear raw is not watertight by nature,
so its kernel-validity is false at baseline and after) recorded 14 pass / 25 fail; its gate JSON
is kept in scratch (`neg_selftest_run1_gate.json`). The committed `gate.json` is the final-gate
run.

## 3. Tooling design

- **`tools/verify/pair_probe/`** (new crate, `[workspace]` detached; deps `fettle-geom`,
  `fettle-io`, `serde_json`): reads an STL, welds, prints one JSON object with
  `diagnose()` facts (incl. the built pin's `self_intersections_checked`/`self_intersections`),
  the **ungated** pair count via `find_intersecting_pairs(mesh, None, cap)` (same BVH query as
  the repair check, no triangle gate — used to measure the true pair count at any size),
  distinct faces and faces bbox, strictness, signed volume, and per-shell stats from
  `face_components` (triangles + signed volume per shell, negative-volume shell count). Built
  in the repo for the current tree and inside `baseline-src/` for the baseline crates.
- **`tools/verify/phase3_fix13_probes.py`**: pins the four owner fixtures by sha256 (scratch
  copies; mismatch aborts unless `--reuse`), generates deterministic fixtures (120k cube grids
  written as binary STL; concentric-sphere cavity and inverted sphere via `fettle run` exact
  operations; `owl_sub5_out` via `fettle run` from `owlbear_repaired.stl`), pins every
  generated sha in `generated/pins.json` and re-checks it on later runs; per probe runs
  `fettle repair -o <out> --json <report>`, records exit/wall/stdout/Result line/report JSON +
  `pair_probe` input/output + `check_mesh.py` input/output into `summary.json` and
  `<probe>.json`. `--only` restricts probes and only generates the fixtures they need.
- **`tools/verify/phase3_fix13_gate.py`**: `probes` (runs the probe runner and evaluates 37
  contract checks from §1, `--stage r1|r2`), `fix9_targeted` (runs the fix9 gate with `--only
  probes kernel_validate combine_cli corpus_boolean repair_honesty` against the same
  `--fettle-bin`), `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs 27/27,
  `cargo test --workspace`, release build, static audit). JSON per run in
  `<out>/gate.json`; supports arbitrary `--fettle-bin`/`--pair-probe` for the negative
  self-test. `pair_probe` cap 200,000 pairs; probe timeout 900 s.

## 4. After-R1 verification (Branch A + DR9-F1)

(pending engineer R1 pin)

## 5. After-R2 verification (DR9-F2)

(pending R2)

## 6. Findings

| ID | Severity | Summary | Status |
|---|---|---|---|
| F13-1 | P1 (owner bundle / PLAN §2 DoD 1) | Branch A missing at `33eb9a8`: dragon (1,401 pairs) and owlbear (785→1,037 / 1,055 deep) report `Repaired`/`Checked` + `Note: self-intersections were not checked for meshes above 50,000 triangles.`; synthetic 120k single-shell fold (6 pairs) reports `Already clean`; pair counts never in the report | OPEN at baseline — R1 fix pending |
| F13-2 | P1 (PLAN §2 DoD 2, DR9-F1) | Cavity repair flips the nested shell: `owl_sub5_out` 4,110.054 → 4,646.048 mm³ (960 flipped faces "fixed"), synthetic sphere-with-cavity 31,363.279 → 35,651.990 (2,208 flipped faces "fixed"); `inverted_shells` counts the legitimate cavity as inverted | OPEN at baseline — R1 fix pending |
| F13-3 | P2 (PLAN §2 DoD 3, DR9-F2) | Repair adds intersecting pairs on the owlbear: raw 785 → 1,037 after one repair pass (deep file 1,055); `owlbear_repaired` kept at 1,055 | OPEN at baseline — R2 fix pending |

## 7. Verdict

IN PROGRESS — baseline recorded (all three workstreams fail at `33eb9a8`).
