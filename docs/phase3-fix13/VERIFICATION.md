# Phase 3.8-fix 6 (phase3-fix13) — Independent verification (DR13-T3)

> **Status: PASS at `919e0e3` (R2).** Baseline `33eb9a8` fails all three workstreams; R1
> `3cdf71f` fixed Branch A + DR9-F1 (F13-1/F13-2 closed) and exposed **F13-4** (`fettle combine`
> blocked on residual intersections); R2 `919e0e3` fixes F13-4 (D-F13-10) and lands DR9-F2
> (D-F13-7): owlbear raw normal **785 → 1,020** (target 1,015–1,026), deep **785 → 1,035**
> (target 1,025–1,044), dragon 1,401 unchanged; gate **PASS** (probes 42/42, fix9_targeted
> 5/5 incl. `combine_cli`, combine_gate 18/18, checks 350 tests / SPDX 108 / docs 27/27);
> **0 open P0/P1/P2**; residual fill patches in pre-existing intersection zones accepted and
> attributed (follow-up DR-F13-1).**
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
> pass / 1,055 deep; dragon 1,401 → 1,401) — **amended by ruling D-F13-7** (2026-12-29): watertight
> outcome is the hard constraint; `post ≤ 785` was replaced by zero offset-pass growth + fill
> validation/retry with the remaining fill pairs honestly counted (expected owlbear normal
> ~1,015–1,026, deep ~1,025–1,044; target post ≤ ~1,050 with every addition attributed).
> D-F13-8 (negative-root parity) and D-F13-9 (pre≠post copy: count = remaining, found_pairs
> recorded) are folded into the checks.
>
> Independent of the engineer's diff: checks derive from the owner ask ("Let's tackle the repair
> quality bundle next"), PLAN D-F13-1…4, rulings D-F13-7/8/9, `docs/phase3-fix13/UX_DELTA.md`
> §1–§4 and `docs/phase3/ux.md` §16 check 81.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix13/VERIFICATION.md` | FINAL — PASS at `919e0e3` |
| Probe runner | `tools/verify/phase3_fix13_probes.py` | DONE — baseline run 704.6 s, exit 0 |
| Pair probe helper | `tools/verify/pair_probe/` (`pair_probe <stl>`: ungated `find_intersecting_pairs` + shell stats) | DONE |
| Gate | `tools/verify/phase3_fix13_gate.py` (`probes`, `fix9_targeted`, `checks`; `--stage r1\|r2`) | DONE — negative self-test at baseline: **GATE FAIL** (39 checks: 15 pass / 24 fail) |
| Baseline evidence | `tools/verify/results/phase3-fix13/baseline/` | DONE (`pin.txt`, `probes/`, `gate_negative_selftest/`) |
| After-R1 evidence | `tools/verify/results/phase3-fix13/after_r1/` | DONE at code pin `3cdf71f` (§4): probes 38/38 PASS, checks PASS (334 tests), `fix9_targeted` **FAIL → F13-4**, harness 6/6, UI capture |
| After-R2 evidence | `tools/verify/results/phase3-fix13/after_r2/` | **DONE at `919e0e3` (§5): GATE PASS** — probes 42/42 (incl. deep probes + round-trip rerun), fix9_targeted 5/5, combine_gate 18/18, checks 350 tests / SPDX 108/0 / docs 27/27, harness 5 cases 41/41, real-pointer owlbear dialog + status bar |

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

Gate edits made after that run (documented in `baseline/gate_negative_selftest/final_gate_eval_on_baseline.json`,
a replay of the final `evaluate_probes()` on the recorded baseline probes summary):
(a) `cavity_no_geometry_change` no longer requires exit 0 for `cavity_owl_sub5` (the 1.6M cavity
fixture carries the owlbear's residual pairs and honestly exits 1 while keeping geometry
unchanged) and `cavity_sphere_status_exact` also asserts exit 0; (b) the pre≠post copy branch
(D-F13-9) and stage-r2 rules (D-F13-7) are parameterised by `--stage`. On the baseline summary
the final gate still fails: 36 probe checks, 13 pass / 23 fail (all Branch A + cavity defect
checks fail, controls pass).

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

## 4. After-R1 verification (Branch A + DR9-F1) — code pin `3cdf71f` — **R1 FAIL: F13-4 P1 OPEN**

### 4.1 Pin and build

Code pin **`3cdf71f`** (`fix(repair): adopt negative-root cavity parity and pre/post pair
reporting (DR13-T2)`, following `5008f69`; engineer report `b2dc8e1`). Built from a clean
`git archive 3cdf71f` tree (`after_r1_src/`): release CLI + app 3m27s exit 0, `pair_probe`
10.3 s exit 0, `mesh_inspect` (ui_harness bin) 2m51s exit 0. The full harness binary was not
rebuilt for the suite (D-F13-5); only the targeted `ui_fix14_dragon_repair` case was run from
the repo tree (harness sha `767d6754…`, below).

| Binary | sha256 |
|---|---|
| `after_r1_pin/fettle` | `416ff1aa16c2ca8fc3592bfb1e60816bb26115708b41613c74a191dbdd80e61d` |
| `after_r1_pin/fettle-app` | `e7186d0cabbe898616bb8e4bb6548509a8af8091bcf7239764402b149528f8cd` |
| `after_r1_pin/pair_probe` | `5cc602d65769f95c27364d5416671259fc14cdd0e7b551cc0195bfa48e2399b1` |
| `after_r1_pin/mesh_inspect` | `0da653471ca4b5dca2168ddb32daa8e901004bfb123a1649fa724f87cc760c01` |
| repo-tree `fettle-ui-harness` (targeted case) | `767d6754842d915ec00da19ee310e5ea366524b2ff61cacd94771946d6339f14` |

### 4.2 Gate run at `3cdf71f` (`after_r1/gate.json`, 13:34:28→13:58:0x) → **GATE FAIL**

| Step | Result | Measured |
|---|---|---|
| `probes` (run 1) | FAIL (582.17 s) | 37/38 — sole failure a **tester-side check bug**: `cavity_no_geometry_change` required `exit == 0` for `cavity_owl_sub5`, which honestly exits 1 (residual 1,055 pairs) while keeping geometry unchanged. Gate fixed (exit condition; `cavity_sphere_status_exact` now also asserts exit 0) → **rerun PASS 542.36 s, 38/38** (`after_r1/probes_rerun_gate.json`; probe data identical) |
| `fix9_targeted` | **FAIL** (629.86 s) | probes PASS 528.29 s (15/15 boolean probes: dragon 8.0–8.2 s, owlbear 26.6–39.0 s); kernel_validate PASS 37.51 s; repair_honesty PASS 37.31 s (branch `checked`: dragon partial 1,401; owlbear partial 1,037); corpus_boolean PASS 9.07 s; **combine_cli FAIL 16.83 s → F13-4** |
| `checks` | PASS (187.12 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **103 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **334 passed / 0 failed / 0 ignored** ✓ (64 result lines, incl. `tests/shell_parity.rs`, `tests/branch_a_parity.rs`, `tests/repair_integrity.rs`, `phase35.rs`), `cargo build --release` ✓, static audit ✓ |

### 4.3 After-R1 probe numbers (`after_r1/probes/summary.json`, 582 s; baseline in §2.1)

| Probe | Exit | Wall s (base) | Verdict (base) | issues f/x/r · warn | Pairs in → out (base) | `Result:` line |
|---|---|---|---|---|---|---|
| `dragon_raw` | 1 | 15.77 (2.93) | `partially_repaired` (`repaired`) | 5/4/1 · 1 | 1401 → 1401 (1401 → 1401) | `Result: Partially repaired — 5 found, 4 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `dragon_repaired` | 1 | 13.93 (2.29) | `could_not_repair` (`checked`) | 1/0/1 · 1 | 1401 → 1401 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `owlbear_raw` | 1 | 26.73 (15.17) | `partially_repaired` (`partially_repaired`) | 8/6/2 · 0 | 785 → 1037 (785 → 1037) | `Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, self-intersections). Mesh is NOT watertight.` |
| `owlbear_repaired` | 1 | 26.70 (15.05) | `could_not_repair` (`checked`) | 1/0/1 · 2 | 1055 → 1055 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `cube_spike_120k` | 1 | 1.12 (0.33) | `could_not_repair` (`clean`) | 1/0/1 · 0 | 6 → 6 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.` |
| `cavity_sphere` | 0 | 0.09 (0.12) | `checked` (`repaired`) | 0/0/0 · 1 | 0 → 0 | `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.` |
| `cavity_owl_sub5` | 1 | 24.45 (7.66) | `could_not_repair` (`repaired`) | 1/0/1 · 2 | 1055 → 1055 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `inverted_sphere` | 0 | 0.05 (0.08) | `repaired` | 1/1/0 · 0 | 0 → 0 | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` |
| `clean_cube` | 0 | 0.97 (0.39) | `clean` | 0/0/0 · 0 | 0 → 0 | `Result: Already clean — 0 issues found. Checked 120,000 triangles; the model was not changed.` |

**Branch A (all 5, both `pre` and `post` `self_intersections_checked = true`, no
`self_intersections_unchecked` note anywhere):** reported pair counts equal the independent
ungated `pair_probe` counts; blocking `self_intersections` issue `outcome unfixed`, `count`
= remaining pairs (1,401 / 1,401 / 1,037 / 1,055 / 6), `detail.intersecting_pairs` = remaining
and `detail.found_pairs = 785` for the raw owlbear (pre≠post, D-F13-9); Found lines exactly
`Found {found} self-intersections (blocking) — faces pass through each other.`; Could-not-fix
lines exactly `… repair left all {n} intersecting triangle pairs unchanged. …` for the four
pre==post fixtures and `Could not fix: 785 found, 1037 remain after repair (blocking) —
intersecting triangle pairs changed during repair. …` for raw owlbear; legacy `issues_found[]`
`self_intersection` message = Found line; thin-wall areas kept (dragon 19 both, owlbear_repaired
223; owlbear raw not watertight so no thin-wall pass, as at baseline); no "overlapping shells"
copy; kernel valid on all strict outputs; exit 1. **Timing:** the check adds 2 pair scans —
dragon +11.6–12.8 s (1,401 pairs), owlbear +11.6 s (1.6M tris); all normal repairs stay under
27 s.

**DR9-F1 cavity (D-F13-8 negative-root parity):** `cavity_sphere` volume **31,363.279 →
31,363.279 mm³** (baseline 35,651.990; +4,288.710), `cavity_owl_sub5` **4,110.054 → 4,110.054
mm³** (baseline 4,646.048; +535.994); tri counts unchanged (6,176 / 1,600,970);
`geometry_changed = false`; no `flipped_normals` issue, no `reoriented` / `flipped faces` /
`flip_shells` copy, `actions_taken = []`; `pre/post.inverted_shells = 0/0` (baseline
`cavity_sphere` pre 1); `check_mesh` `cavity_shells = 1` before **and after** (baseline 1 → 0);
shells 2 and 5 preserved, negative-volume shell is the 2,144.355 / −267.997 mm³ cavity; outputs
strict. `cavity_sphere` exact `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.`
`cavity_owl_sub5` is honestly `could_not_repair` (exit 1) because it carries the owlbear's
1,055 inherited pairs — cavity parity itself holds (no flip, volume preserved). Control
`inverted_sphere` still `Repaired`: `flipped_normals 3968 fixed`, −33,507.635 → +33,507.635,
strict. Control `clean_cube` 120k: `clean`, checked true, 0 pairs, exact `Already clean` line,
no note.

**Probe-level verdict:** 38/38 checks pass on the rerun (Branch A 20 checks, cavity 12,
controls 3, fixture/runner 3 → the full list in `after_r1/probes_rerun_gate.json`). The earlier
baseline negative proof stands (§2.3): the same checks fail at `33eb9a8`.

### 4.4 Targeted harness (`after_r1/harness_fix14/`) — `ui_fix14_dragon_repair` 6/6 PASS

`tools/verify/ui_harness/src/fix14.rs` updated deliberately for Branch A (it encoded Branch B on
the raw dragon):
- `f14_dragon_report_honest_vs_scene`: a residual report (`Partially repaired` / `Could not
  repair`) is honest when the report is not `clean`, the **scene is unchanged** (the engine's
  `repair_for_ui` contract applies the repaired mesh only when the repair succeeds, so the raw
  dragon stays 500,037 tris / not strict while the dialog shows `After: 500,040 tris, watertight,
  …` and offers deep repair), and the harness scene measurement agrees with `check_mesh.py`.
- `f14_dragon_status_thin_wall_digits`: status at completion == dialog `Result` == status after
  `Close`, starting `Result: Partially repaired — ` and ending with the exact
  ` Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` suffix; no unchecked-note suffix.

Run against `after_r1_pin/{fettle,fettle-app}`: **PASS 6/6**, 22.79 s. Data: report `Result:
Partially repaired — 5 found, 4 fixed, 1 remaining (self-intersections). Mesh is watertight but
not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; `items` include the
exact Found/Could-not-fix lines and `Found 19 thin-wall areas …`; `deep_offer` true and
`Try deep repair (slower)` present + enabled; `clean=false`; `strict_scene=false` (500,037 tris,
unchanged); completion status == after-close status == dialog Result. Not run: the full 87-case
suite (D-F13-5).

### 4.5 Real-pointer capture on `:20` (`after_r1/ui/` — 8 PNGs + README)

`cube_spike_120k.fettle` (120k-tri synthetic Branch A fixture) opened with `after_r1_pin/fettle-app`;
real pointer: Objects row → `Modify ▸ Repair` → async busy `Repairing…` → report dialog →
`Close`. Captured (OCR 2×): `Repair report — "cube_spike_120k"`; `Before:`/`After:` 120,000
tris watertight; **`Found 6 self-intersections (blocking) — faces pass through each other.`**;
**`Could not fix: 6 self-intersections (blocking) — repair left all 6 intersecting triangle
pairs unchanged. … Try: fix the overlapping faces in a modelling tool or run deep repair.`**;
**`Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is
watertight but not cleanly printable.`**; `Try deep repair (slower)` button visible; no
"not checked" line; after `Close` the status bar shows the same canonical `Result:` sentence
(visually truncated per UI-T4: `… watertight but not cl…`). Details/coordinates in
`after_r1/ui/README.md`; OCR typos noted there (tesseract capitalises `Fix`/`Found`; CLI/JSON
strings in `after_r1/probes/` are the exact source).

### 4.6 OPEN FINDING F13-4 (P1) — `fettle combine` blocked on residual-intersection input

`fix9_targeted` `combine_cli` (fix9 D-F9-1/D-F9-10, UX check 77, carried by PLAN D-F13-5)
fails at `3cdf71f`: `fettle combine dragon_repaired.stl box10.stl --op merge` now exits 1 with
`Combine blocked: input a (…/dragon_repaired.stl) still has 1 issue after repair
(self-intersections). No output written.` and writes no output — baseline `33eb9a8` exits 0,
writes the strict output (25,002,684 B) and prints `Note: the result inherits self-intersections
from "dragon_repaired".` with `notes[]` `inherited_self_intersections`. Under Branch A the
combine repair gate sees the residual `self_intersections` issue and blocks instead of
tolerating *inherited* intersections per D-F9-1 (deep repair does not clear intra-shell pairs;
observed: `deep repair finished: 1 round(s), 7.4 s, watertight=true` then blocked). The
`fettle run` boolean probes (15/15) and `repair_honesty` pass, so the boolean engine path is
fine; only the `combine` CLI gate regressed. Repro + outputs:
`after_r1/findings/F13-4_combine_blocked.md`. **Needs an engineer fix commit; R1 cannot close
while it is open.**

### 4.7 Status after R1

- Branch A (check 81, D-F13-1/2/9): **PASS** on probes (38/38), targeted harness 6/6 and the
  real-pointer dialog; thin-wall gates fixed; copy matches UX_DELTA §1.1/§1.2 + D-F13-9.
- DR9-F1 cavity parity (check 94, D-F13-3/8): **PASS** (volumes preserved 31,363.279 and
  4,110.054, cavity_shells 1→1, inverted 0, no flip copy; truly inverted shell still fixed).
- DR9-F2 (check 95, D-F13-4/7): **pending R2** — raw owlbear 785 → 1,037 one-pass, deep file
  1,055, dragon 1,401 → 1,401; R2 target per D-F13-7 is a reduction vs 1,037 with every
  addition attributed and watertight outcomes preserved.
- **F13-4 (P1, OPEN)** blocks the R1 close.

## 5. After-R2 verification (DR9-F2 + F13-4) — code pin `919e0e3` — **PASS**

### 5.1 Pin and build

Code pin **`919e0e3`** (`fix(repair): DR9-F2 pair-reduction passes and F13-4 inherited combine
gate (DR13-T2 R2)`; parent `d75e981`; engineer report `2e72e6d`; `git diff 919e0e3 HEAD -- crates`
empty). Built from a clean `git archive 919e0e3` tree (`after_r2_src/`): release CLI + app
2m50s, `pair_probe` 8.0 s, `mesh_inspect` 2m41s — all exit 0.

| Binary | sha256 |
|---|---|
| `after_r2_pin/fettle` | `eebf8ef9dd1da18a55e4f47efa40648a019b5b94288c4f3d9189275d0ea31580` |
| `after_r2_pin/fettle-app` | `9b9949cdcca56bac71282fdf608a839d85a12bf9eacd9299ced988f027c56c92` |
| `after_r2_pin/pair_probe` | `506a415a323dfa350fe5c7e15660c3c28dcb19fa165435145ff57d65df87bed7` |
| `after_r2_pin/mesh_inspect` | `7c895deee32bdc49abac06fe5a83881b2077f9ae5855c6c6e665a7e8995af479` |
| repo-tree `fettle-ui-harness` (targeted cases) | `2dffc9f08abcbf6b491d568ab1a5a6d9dc2e8512324a4cda347da3334c0e6d49` |

### 5.2 Gate at `919e0e3` (`after_r2/gate.json`, 15:29:48→15:46:2x) — **GATE PASS, exit 0**

| Step | Result | Measured |
|---|---|---|
| `probes` | **PASS** | 42/42 checks. Evaluated the probe run written to `after_r2/probes/summary.json` (15:16:00→15:28:4x, 766.6 s, exit 0, 11 probes + deep rerun; `--reuse-probes` sha-checked: summary fettle sha == `eebf8ef9…`, pair_probe sha == `506a415a…`). Probe set extended for R2: `owlbear_raw_deep`, `dragon_raw_deep`, plus the STL round-trip rerun of the deep output |
| `fix9_targeted` | **PASS** (650.51 s) | probes 15/15 (536.21 s), kernel_validate 37.11 s, **combine_cli PASS** 29.95 s (exit 0, output written + kernel valid, `inherited_note_honest`), corpus_boolean 9.12 s, repair_honesty 37.43 s (branch `checked` for both dragon 1,401 and owlbear 1,037→…). The R1 `combine_cli` failure is gone |
| `combine_gate` | **PASS** (41.39 s) | 18/18 checks — F13-4 repro + negative control + 4 unit-test suites (§5.4) |
| `checks` | **PASS** (180.97 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **108 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **350 passed / 0 failed / 0 ignored** ✓, release build ✓, static audit ✓ |

### 5.3 DR9-F2 probe numbers (`after_r2/probes/summary.json`, 766.6 s)

| Probe | Exit | Wall s (R1 · base) | Verdict | issues f/x/r · warn | Pairs in → out (R1; base) | `Result:` line |
|---|---|---|---|---|---|---|
| `owlbear_raw` | 1 | 28.34 (26.73 · 15.17) | `partially_repaired` | 8/6/2 · 0 | **785 → 1,020** (R1 1,037 · base 1,037) | `Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, self-intersections). Mesh is NOT watertight.` |
| `owlbear_raw_deep` | 1 | 69.94 (—) | `partially_repaired` | 8/7/1 · 1 | **785 → 1,035** (R1 deep not probed; R1 reference deep file 1,055) | `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `owlbear_repaired` | 1 | 26.81 (26.70 · 15.05) | `could_not_repair` | 1/0/1 · 2 | 1055 → 1055 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls …` |
| `dragon_raw` | 1 | 9.58 (15.77 · 2.93) | `partially_repaired` | 5/4/1 · 1 | 1401 → 1401 | `Result: Partially repaired — 5 found, 4 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls …` |
| `dragon_raw_deep` | 1 | 14.03 (—) | `partially_repaired` | 5/4/1 · 1 | 1401 → 1401 | same as `dragon_raw`; `deep {rounds 1, watertight true, elapsed 8.149}` |
| `dragon_repaired` | 1 | 8.29 (13.93 · 2.29) | `could_not_repair` | 1/0/1 · 1 | 1401 → 1401 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). …` |
| `cube_spike_120k` | 1 | 1.00 (1.12 · 0.33) | `could_not_repair` | 1/0/1 · 0 | 6 → 6 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). …` |
| `cavity_sphere` | 0 | 0.09 (0.09 · 0.12) | `checked` | 0/0/0 · 1 | 0 → 0 | `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.` |
| `cavity_owl_sub5` | 1 | 23.50 (24.45 · 7.66) | `could_not_repair` | 1/0/1 · 2 | 1055 → 1055 | `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). …` |
| `inverted_sphere` | 0 | 0.05 | `repaired` | 1/1/0 · 0 | 0 → 0 | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` |
| `clean_cube` | 0 | 1.01 | `clean` | 0/0/0 · 0 | 0 → 0 | `Result: Already clean — 0 issues found. Checked 120,000 triangles; the model was not changed.` |

**D-F13-7 targets met, every addition attributed:**
- normal owlbear **1,020** ∈ target 1,015–1,026, −17 vs R1/baseline 1,037; deep **1,035** ∈ target
  1,025–1,044, −20 vs R1 1,055; dragon stays 1,401 (normal and deep); `owlbear_repaired`
  1,055 → 1,055 unchanged. Deviations from the engineer's claim: none (1,020 / 1,035 measured).
- **fill attribution** in `actions_taken` (exact messages): normal — `fill_geometry_validation`
  count 66: `Validated fill patches against the mesh and accepted patches: chose 0 clean
  alternative triangulation(s); 66 patch(es) retain 234 intersecting pair(s) to keep the mesh
  watertight.`; deep — the same round-1 action plus round-2 `fill_geometry_validation` count 1:
  `… chose 0 clean alternative triangulation(s); 1 patch(es) retain 15 intersecting pair(s) …`
  (round 2 fills one more hole with 6 triangles). 234 (normal) / 234 + 15 (deep) residual pairs
  in pre-existing intersection zones are accepted per D-F13-7 and honestly reported; follow-up
  **DR-F13-1** (local remesh/boolean) recorded.
- **outcomes preserved:** normal — not watertight, boundary edges 8, tris 1,600,004, kernel
  rejected, `warnings` 0 (identical to R1); deep — strict watertight, boundary 0, tris
  1,600,010, kernel valid, `deep {rounds 2, watertight true, elapsed_s 50.888}`, thin walls 223.
- **copy (D-F13-9 pre≠post)** exact in CLI + JSON: `Found 785 self-intersections (blocking) —
  faces pass through each other.` + `Could not fix: 785 found, 1020 remain after repair
  (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean
  solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (deep: `1035
  remain`); JSON `count` == `detail.intersecting_pairs` == post (1,020 / 1,035),
  `detail.found_pairs` == 785; the four unchanged fixtures keep the R1 exact copy (`repair left
  all {n} … unchanged`); no unchecked note; thin walls kept (dragon 19 normal + deep, owlbear
  deep 223; raw owlbear 0 as not watertight like baseline); never `Repaired`/`Checked`; exit 1.
- **STL round-trip durability:** re-repairing the exported deep output (`rerun_owlbear_raw_deep
  .json`) → exit 1, `could_not_repair`, pairs **1,035 → 1,035**, tris 1,600,010 → 1,600,010,
  strict, `geometry_changed false`, `Result: Could not repair — 1 found, 0 fixed, 1 remaining
  (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls …` —
  no re-growth, offsets survive the write→read round-trip.
- **unit tests** (run in `combine_gate`, all pass): `fettle-repair --test dr9f2` 4 (bowtie split
  adds no pairs + STL round-trip; pinch split same; square-hole fill same; small fold does not
  grow pairs), `fettle-geom --test split_offsets` 2 (bounded minimal f32-durable ladder;
  rejects non-finite/exhausted), `fettle-ops --test operand_gate` 6, `fettle-cli --test
  combine_inherited` 1.

### 5.4 F13-4 CLOSED — combine gate (`after_r2/f13_4_combine/`, 18/18 checks)

Exact R1 repro (`fettle combine dragon_repaired.stl box10.stl --op merge -o out --json rep`)
at `919e0e3`:
- **exit 0**, 28.69 s, output written **25,002,684 B**; stdout:
  `a: …dragon_repaired.stl — Could not repair — 1 found, 0 fixed, 1 remaining.` /
  `b: box10.stl — Already clean — 0 issues found.` /
  `Result: Combined — merge; 500,052 triangles; volume 353,046.6 mm³; watertight.` /
  `Note: the result inherits self-intersections from "dragon_repaired".` /
  `Deep repair was used for dragon_repaired.stl.` — no "blocked" text.
- JSON: `result.status "combined"`, triangles 500,052, volume 353,046.595, watertight true;
  `notes[]` = `deep_repair` + `inherited_self_intersections` (message exact), no
  `self_intersections_unchecked`; `combine.inputs[0]`: verdict `could_not_repair`, pre/post
  self_intersections 1,401/1,401 both `checked: true`; input b `clean`.
- output independently checked: `pair_probe` → 500,052 tris, strict, **1,401 pairs**, volume
  353,046.595, 2 shells; `mesh_inspect` → `kernel_validate_ok true`, `kernel_self_intersecting
  true`, strict — inherited pairs survive the merge and stay counted.
- **negative control:** open-sheet operand (`quad_sheet.stl` + box10) → exit 1, no output file,
  `Combine blocked: input a (…) still has 1 issue after repair (flipped normals). No output
  written.` — non-inherited blocking issues still block.
- unit arms verified: ops `operand_gate` 6/6 (clean proceeds; inherited residual proceeds with
  count; other blocking still blocks; non-watertight blocks; genuinely new self-intersections
  block; unchecked post blocks) and cli `combine_inherited` (proceeds on inherited
  self-intersecting operand). fix9 targeted `combine_cli` PASS.
- the 25 MB merged STL produced by this step is kept in scratch
  (`tester/after_r2_work/combine_out/combine_merge_out.stl`, sha256
  `bbe4fe958cd97596417c7ad8066a4e02a203da17a227aeba6656db5c333a3fac`, recorded in
  `after_r2/f13_4_combine/combine_merge_out.sha256.txt`); the gate was tidied after the run so
  later runs write that artifact under `--work-dir` directly (no check changed).
- baseline → R1 → R2 contrast: baseline `33eb9a8` exit 0 + inherited note but *unchecked*
  (`self_intersections_checked false`, `self_intersections_unchecked` note); R1 `3cdf71f` exit 1
  blocked (F13-4); R2 `919e0e3` exit 0 + inherited note on a **checked/counted** basis (1,401).

### 5.5 Regression sanity at `919e0e3`

- **R1 checks re-confirmed in the R2 probe run:** dragon Branch A (checked, 1,401, exact copy,
  thin walls 19, never Repaired); cavity parity (`cavity_sphere` 31,363.279 preserved, checked,
  cavity_shells 1→1; `cavity_owl_sub5` 4,110.054 preserved, 5 shells, no flip copy, cavity 1→1);
  inverted-sphere control repaired (−33,507.635 → +33,507.635); clean 120k cube `clean` with
  checked=true and no note. Gate check names were consolidated for R1/R2 (`branch_a_issue_
  detail_and_count`); the r1 replay on the baseline summary still fails 13 pass / 23 fail.
- **targeted harness (`after_r2/harness_targeted/`, 5 cases, 41/41 checks, harness sha
  `2dffc9f0…`, run against `after_r2_pin/{fettle,fettle-app}`):** `ui_fix14_dragon_repair` 6/6
  (no expectation change was needed at R2 — the R1 Branch A update holds), `ui_fix15_boolean_
  dragon_subtract` 11/11, `ui_fix15_boolean_owlbear_sphere` 11/11, `ui_fix15_boolean_error_copy`
  6/6, `ui_fix15_boolean_sync_small` 7/7 — boolean app paths show no drift (D-F13-10).
- **real-pointer `:20` capture with the R2 pre≠post copy (`after_r2/ui/`, 10 PNGs + README):**
  raw owlbear opened in the app (1,599,871 tris); Objects row → `Modify ▸ Repair` (async busy
  `Repairing… 1.5 s`) → `Repair report — "Owlbear_Cub_01_32mm"` with `Before: 1,599,871 tris,
  not watertight, volume 4,378.1 mm³` / `After: 1,600,004 tris, not watertight, volume 4,378.1
  mm³`, and in the scrolled list **`Found 785 self-intersections (blocking) — faces pass
  through each other.`** + **`Could not fix: 785 found, 1020 remain after repair (blocking) —
  intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try:
  fix the overlapping faces in a modelling tool or run deep repair.`**; scrolled to the bottom
  (25 notches): **`Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes,
  self-intersections). Mesh is NOT watertight.`**; **`Try deep repair (slower)`** button present;
  `Close` → status bar shows the same canonical sentence truncated per UI-T4 (`… Mesh is NOT
  wa…`), scene keeps the raw 1,599,871 tris (partial repair not applied — engine contract, as
  in the harness case). CLI == dialog == status sentence.

### 5.6 After-R2 status

- F13-4 (D-F13-10): **CLOSED** (`combine_gate` 18/18 + fix9 `combine_cli` PASS; negative
  control blocks).
- DR9-F2 (D-F13-7, check 95): **CLOSED with residual note** — normal 1,020 / deep 1,035
  (targets met; −17 / −20 vs R1; all fill-patch residual pairs attributed in the report;
  watertight outcomes preserved; follow-up DR-F13-1 recorded).
- Branch A (F13-1) and cavity parity (F13-2): closed at R1, re-confirmed at R2.
- Hygiene: workspace **350 passed / 0 failed / 0 ignored**, SPDX 108/0, docs 27/27, fmt, clippy,
  layers, license, release build, static audit.

## 6. Findings

| ID | Severity | Summary | Status |
|---|---|---|---|
| F13-1 | P1 (owner bundle / PLAN §2 DoD 1) | Branch A missing at `33eb9a8`: dragon (1,401 pairs) and owlbear (785→1,037 / 1,055 deep) report `Repaired`/`Checked` + `Note: self-intersections were not checked for meshes above 50,000 triangles.`; synthetic 120k single-shell fold (6 pairs) reports `Already clean`; pair counts never in the report | **CLOSED at `3cdf71f`**, re-confirmed at `919e0e3` — checked=true (normal + deep), exact UX copy incl. D-F13-9 pre≠post wording, residual blocking, no note, thin walls kept, never Repaired; 42/42 probe checks at R2 (baseline 13 pass / 23 fail offline replay), harness 6/6, dialogs captured |
| F13-2 | P1 (PLAN §2 DoD 2, DR9-F1) | Cavity repair flips the nested shell: `owl_sub5_out` 4,110.054 → 4,646.048 mm³ (960 flipped faces "fixed"), synthetic sphere-with-cavity 31,363.279 → 35,651.990 (2,208 flipped faces "fixed"); `inverted_shells` counts the legitimate cavity as inverted | **CLOSED at `3cdf71f`** — negative-root parity: volumes 31,363.279 → 31,363.279 and 4,110.054 → 4,110.054, cavity_shells 1→1, inverted 0/0, no flip copy, tris unchanged; inverted control still fixed |
| F13-3 | P2 (PLAN §2 DoD 3, DR9-F2; D-F13-7) | Repair adds intersecting pairs on the owlbear: raw 785 → 1,037 after one repair pass (deep file 1,055); `owlbear_repaired` kept at 1,055 | **CLOSED at `919e0e3` with residual note** — normal **1,020** (∈ 1,015–1,026, −17 vs R1), deep **1,035** (∈ 1,025–1,044, −20 vs R1 1,055), dragon 1,401, owlbear_repaired 1,055; fill residual 234 / 234+15 pairs attributed in `fill_geometry_validation` actions; outcomes/watertight preserved; follow-up **DR-F13-1** recorded |
| **F13-4** | **P1 (regression of fix9 check 77 / D-F9-1)** | `fettle combine dragon_repaired.stl box10.stl --op merge` at `3cdf71f` exits **1**, writes **no output**: `Combine blocked: input a (…) still has 1 issue after repair (self-intersections). No output written.` Baseline `33eb9a8`: exit 0, output written (25,002,684 B), `Note: the result inherits self-intersections from "dragon_repaired".` Combine blocks on the *inherited* residual pairs that Branch A now reports instead of carrying them through with the inherited note (D-F9-1). Repro: `after_r1/findings/F13-4_combine_blocked.md` | **CLOSED at `919e0e3`** — exit 0 / 28.69 s / 25,002,684 B / 500,052 tris / 353,046.6 mm³ / watertight; inherited note with checked 1,401/1,401; kernel valid; negative control (open sheet) still blocks; ops gate arms unit-tested; fix9 `combine_cli` PASS |

## 7. Verdict

**PASS at `919e0e3` (R2) — 0 open P0/P1/P2 findings.**

- **Baseline `33eb9a8`** failed all three workstreams (F13-1/F13-2/F13-3), proven by the gate
  negative self-test: 39 checks, 15 pass / 24 fail (final-gate replay on the baseline summary:
  13 pass / 23 fail).
- **R1 `3cdf71f`**: Branch A (F13-1) and cavity parity (F13-2) fixed and closed (probes 38/38,
  checks 334 tests, harness `ui_fix14_dragon_repair` 6/6, real-pointer dialog); exposed F13-4
  (`fettle combine` blocked on inherited residual self-intersections — fix9 `combine_cli` FAIL).
- **R2 `919e0e3`**: **F13-4 closed** (combine proceeds on inherited 1,401 pairs with the counted
  inherited note; output strict/kernel-valid; other blocking issues and new self-intersections
  still block; unit arms + negative control verified; fix9 `combine_cli` PASS) and **DR9-F2
  (F13-3) closed with residual note** (owlbear raw normal **785 → 1,020**, deep **785 → 1,035**,
  both inside the D-F13-7 target bands and below R1 1,037/1,055; dragon 1,401; residual fill
  pairs 234 / 234+15 attributed in the report; watertight outcomes preserved; STL round-trip no
  re-growth; follow-up DR-F13-1 recorded). Gate **PASS**: probes 42/42, `fix9_targeted` 5/5,
  `combine_gate` 18/18, `checks` 350 tests / SPDX 108/0 / docs 27/27; targeted harness 5 cases
  41/41; real-pointer owlbear dialog + status bar captured.
- Residual note (not a finding): the accepted fill-patch pairs sit in pre-existing
  self-intersection zones and stay honestly reported in every repair/combine/completion line;
  eliminating them is the recorded follow-up **DR-F13-1** (local remesh/boolean at the fill
  clusters). Copy numbers in the changed-count sentence are unformatted integers (`1020`,
  `1035`) in CLI, JSON and dialog alike; UX R2 review is the copy authority.
