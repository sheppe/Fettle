# Phase 3.8-fix 8 (phase3-fix15) — Independent verification (R15-T3): DR-F14-1 local seam remesh

> ## R3 verdict — **PASS at `12be96c`** (final code pin; 0 open P0/P1/P2)
>
> Clean `git archive 12be96c` build (`fettle` `3af88907…`, `fettle-app` `0e43fd3f…`) +
> `phase3_fix15_gate.py --stage after` → **exit 0**: probes **41/41**, fixtures **0 deltas**,
> corpus **321 identical (0 deltas)**, checks PASS (**374 tests** (+10), SPDX **111/0**,
> docs 27/27, fmt/clippy `-D warnings`/layers/license/release build/static audit).
>
> **Owner ship normal** (`after_r3/probes/owner_normal.json`): **exit 0**, 2.11 s wall,
> **`repaired`**; 24,858 tris / 11,781 verts; 3 shells (19,990 / 2,436 / 2,432), small shells
> **unchanged** (681.166910 / 681.164963), main shell 689,576.171 → **689,576.121**; volume
> **690,938.453374** (Δ **−0.049942 mm³** = −0.072 ppm of input; tolerance 69.0939 mm³);
> **pairs 29 → 0** (own `pair_probe`), NM vertices **12 → 0**, boundary/NM edges/inconsistent/
> degenerate/duplicate **0**, strict watertight true, kernel `NoError`/valid; **thin_walls
> 360** (detail `min_thickness_mm 0.012`, display `0.01 mm`); disconnected 3 unchanged;
> issues 2 found / 2 fixed / 0 remaining, warnings 2, notes `[]`. Copy exact (UX_DELTA):
> `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`,
> `Fixed: resolved 12 non-manifold vertices.`,
> `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`,
> action `remesh_seam_zones ×4` `Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces.`
> **Outside-zone (own STL face-key analysis, not the report):** 24,763 raw faces identical,
> **155 removed**, **95 added**; the 155 removed faces form **8 components** (sizes 63, 28, 20,
> 18, 10, 7, 5, 4), **all 8 anchored** on a raw pair face (37 faces in 29 pairs) or a face
> incident to one of the 12 raw bowtie vertices (105 faces) — 0 unanchored. Determinism:
> run twice byte-identical sha256 `492287c0518e7eb751166155490984c882a010ee3d2b529c415696e547dad1b0`,
> identical core report. Re-repair → exit 0 `checked` (`Result: Checked — 2 warnings, 0 issues to
> fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`), actions `[]`,
> 0 pairs, **byte-identical output**. STL round-trip: `pair_probe` on the saved file → 0 pairs,
> strict, 0 diagnostics.
>
> **Deep:** `--deep` on the raw ship → exit 0, **rounds 1**, `stopped:"clean"`,
> `{watertight: true, elapsed_s 2.05}`, actions remesh ×4, same Repaired Result, notes `[]`;
> `--deep` on the repaired output → exit 0, `checked`, rounds 1 `clean`, actions `[]`,
> 0 pairs. **Rollback E2E** (`wavy_dent_rollback`, my port of the R2 integration fixture):
> exit 1 `could_not_repair`, **no remesh action**, geometry kept (1,200 tris, pairs 12 → 12),
> honest residual — plus the pin's own integration tests `splice_mismatch_rolls_back…`,
> `trigger_negatives_never_remesh`, `clean_box_repair_is_deterministic…` pass in the
> 374-test run. **Controls byte-identical** to the baseline outputs (clean_box, bowtie_thin,
> closed_pin_thin, cross_bowtie, cube_spike). **Regression fixtures 0 deltas** (dragon
> 1,401; owlbear 960/975; owlbear_repaired 1,055; cube 6; cavities unchanged).
> **Findings: none** (0 open P0/P1/P2). Residuals: none beyond the documented D-F15-11
> advisory delta (thin walls 362 → 360, display unchanged `0.01 mm`).
>
> History: R1 baseline `400fca3` — gate PASS as negative self-test (10/10 clean-state checks
> fail; §2); R1 research GO (D-F15-9…12); R2 engineer `12be96c`; R3 this section (§3).
>
> Scope (PLAN.md, D-F15-1…12): after the local seam-zone pass lands, `fettle repair` on
> `DnD_-_Ship_2.stl` must reach the clean state — normal exit 0, status `repaired` (+ thin-wall
> advisory), 0 blocking, 0 pairs (own `pair_probe`), 0 NM vertices, 0 boundary/NM edges /
> inconsistent / degenerate / duplicate, strict, |ΔV| ≤ 0.01 % (69.0939 mm³), 3 shells with
> the small shells intact (≤ 0.01 mm³), deterministic, STL-roundtrip durable, ≤ 10 s wall
> (D-F15-5), idempotent; `--deep` clean on output and on the original; safety D-F15-2 (never
> worse, rollback on failed validation, never a fabricated clean verdict; D-F15-4 outside-zone
> invariance). Right-sized per D-F15-7/D-F15-12: this phase's probes + touched tests + owner
> fixtures + corpus 321 + hygiene; no earlier fix gates.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Independent probes | `tools/verify/phase3_fix15_probes.py` | R1: 25 checks at `400fca3`; R3: + outside-zone face-key analysis, kernel capture, `wavy_dent_rollback` fixture → 39 checks at `12be96c` |
| Gate (`--stage baseline\|after`) | `tools/verify/phase3_fix15_gate.py` | baseline PASS (negative self-test); R3 `--stage after` PASS exit 0; stage-aware thin expectation (baseline 362/0.01 → after 360/0.012 per D-F15-11); `--resume`, `--reuse-fixtures`, `--allowed-deltas` |
| Baseline evidence | `tools/verify/results/phase3-fix15/baseline/` | DONE at `400fca3`: gate PASS — negative self-test OK (10/10 expected fails), fixtures 0 deltas, corpus identical, checks PASS |
| R3 evidence | `tools/verify/results/phase3-fix15/after_r3/` | DONE at `12be96c`: **gate PASS exit 0** — probes 41/41, fixtures 0 deltas, corpus 0 deltas, checks PASS (374 tests / SPDX 111/0 / docs 27/27) |
| This report | `docs/phase3-fix15/VERIFICATION.md` | FINAL — **PASS at `12be96c`** (0 open P0/P1/P2) |

## 1. Method

- Clean `git archive 400fca3` release build (`fettle`, `fettle-app`; sha256 recorded), own
  pinned fixture copies (`fettle-fix15/tester/fixtures/`, sha256 in `logs/fixtures_sha256.txt`),
  own `pair_probe` build (independent intersecting-pair counter + diagnostics + per-shell).
- Probes measured with the pinned binary and the tester's `pair_probe` only; every number in
  this file comes from `summary.json` / `gate.json` written by the scripts.
- Gate steps: `probes` (phase3_fix15_probes.py), `fixtures` (phase3_fix13_probes.py at the
  pin vs the fix14-final reference), `corpus_sweep` (321 generated cases vs baseline
  histogram), `checks` (fmt, clippy -D warnings, layers, license, SPDX, docs 27/27,
  `cargo test --workspace`, release build, static audit in the clean archive tree).
- Negative self-test at baseline: the clean-state acceptance checks must fail, all
  controls/regression checks must pass (`--stage baseline` exits 0 only when that matches).

## 2. Baseline at `400fca3` — every clean-state check fails, controls pass

### 2.1 Pin, fixtures, build

- Pin `400fca3` = fix14 code `8ee9867` (`git diff 400fca3 6aa07ef -- crates` empty at start;
  `6aa07ef` is the scope-docs commit above it). Clean `git archive 400fca3` release build
  (`fettle-fix15/tester/pin_src`, 3m11s, exit 0):

| Binary | sha256 |
|---|---|
| `tester/pin/fettle` | `374a6f20d4bb834db5222a5eb6315d2e758e50bc6f7ff69fae206f3487233b7f` |
| `tester/pin/fettle-app` | `acca6bd7fb330faacc7bda209859666e8cfe34aa3fa095e5ee4fabae3632f66a` |
| `pair_probe` (unchanged since R2) | `7c26ebfd4d002198d872adc31eabd537b344cfd1a313886b01f3b260f3d3b9bd` |

- (The coordinator's rebuilt `target/release/fettle` sha `15a81dc1…` comes from the repo
  working tree; verification uses the clean-archive pin above.)
- Pinned fixture copies in `tester/fixtures/` (sha256 recorded in `logs/fixtures_sha256.txt`,
  never committed): ship `DnD_-_Ship_2.stl` `8caa4f02…e670`; `dragon_head_1.stl`
  `16f71859270dcfb87d82…`; `dragon_repaired.stl` `b972c440c25065b5b0e9…`;
  `Owlbear_Cub_01_32mm.stl` `36a599da041ba50e17a4…`; `owlbear_repaired.stl`
  `b4a92c1e0b8eba902abc…`.

### 2.2 Owner raw facts (own `pair_probe`, `probes/owner_raw.json`)

24,918 tris / 11,799 verts; 3 shells: 20,050 tris · 689,576.1714 mm³, 2,432 tris ·
681.1669 mm³, 2,436 tris · 681.1650 mm³; **12 non-manifold vertices**; 0 boundary / NM edges /
inconsistent / degenerate / duplicate; volume **690,938.5033161** mm³; **29 intersecting pairs**
(37 distinct faces, not capped); strict watertight false.

### 2.3 Owner normal repair at the pin (`probes/owner_normal.json`)

- exit **1**, 0.762 s wall; verdict/status **`partially_repaired`**; Result:
  `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- issues: `self_intersections` blocking **partial** 25 `{found_pairs: 29, intersecting_pairs: 25}`;
  `nonmanifold_vertices` blocking **partial** 12 `{remaining: 6, separated: 6}`;
  `disconnected_pieces` warning unchanged 3; `thin_walls` warning unchanged **362**
  `{areas: 362, min_thickness_mm: 0.01, threshold_mm: 0.8}`; actions
  `split_bowtie_vertices ×6`; notes `[]`.
- post (own `pair_probe` on the saved STL): pairs **25**, NM vertices **6**, strict false,
  24,918 tris; volume 690,938.5093366 (**Δ +0.0060205 mm³**, +0.0087 ppm — inside D-F15-4);
  per-shell: big 689,576.171→177 (+0.00602), small **681.1669 unchanged**, small
  **681.1650 unchanged** (small shells intact).
- determinism: second run → byte-identical output (`4c074caa…`) and identical core report.
- **idempotence fails**: repair of the repaired output → exit 1 `could_not_repair`, pairs 25,
  NM 6, actions `[]`.
- STL round-trip (saved file re-read by `pair_probe`): 25 pairs / 6 NM / not strict — not clean.

### 2.4 Owner `--deep` at the pin

- `--deep` on the original (`owner_deep_original.json`): exit 1, 1.862 s;
  `deep {rounds: 2, watertight: false, elapsed_s: 1.456, stopped: "no_progress"}`; pairs 29 → 25,
  NM 12 → 6; Result ends `Note: deep repair stopped after 2 rounds — no further progress: 25
  self-intersections (blocking) and non-manifold vertices remain.`
- `--deep` on the repaired output (`owner_deep_repaired.json`): exit 1, 1.878 s,
  `could_not_repair`; `deep {rounds: 2, stopped: "no_progress"}`; pairs 25, NM 6; outcomes
  `unfixed`; notes `deep_repair_no_progress` → not a clean no-op.

### 2.5 Controls (must pass at baseline AND after)

| control | measured at `400fca3` |
|---|---|
| `clean_box` repair / deep | exit 0, `clean`, `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, 0 pairs, no thin issue; deep `{rounds 1, stopped clean}` |
| `bowtie_thin` (refused split) | exit 1 `could_not_repair`, pairs 0 → 0, NM 1 unfixed, `thin_walls` 2 areas min 0.40, Result `… Mesh is NOT watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.` |
| `closed_pin_thin` | exit 1 `could_not_repair`, pairs 0 → 0, NM 1 unfixed, `thin_walls` 1 area min 0.03, suffix `0.03 mm` |
| `cross_bowtie` | exit 0 `repaired` 8 → 0 (`Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight.`); run twice identical (`5a7e3b84…`, report equal); repair of the output → `checked` (`Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight.`, 0 actions, 0 pairs) |
| `cube_spike_120k` | exit 1 `could_not_repair`, pairs 6 → 6, 1.066 s; run twice identical (`ddcb5e04…`, report equal); honest `Mesh is watertight but not cleanly printable.` |
| rollback fixture (P5, crafted failure) | **NOT RUN — design pending**: no local remesh/rollback pass exists at the baseline pin; the fixture is specified with the R2 recipe and verified in R3 (recorded in `summary.json` `rollback_stub`; coordinator-noted) |

Note discovered here: a fully clean watertight mesh **with advisory warnings** reports
`checked` (`Result: Checked — N warnings, 0 issues to fix. Mesh is watertight.`), not `clean`
(deep on it: `{rounds 1, stopped "clean"}`, exit 0). The idempotence checks accept
`clean`/`checked`.

### 2.6 Negative self-test at baseline (`probes/summary.json`, 25 probe checks)

- **Failing (10) — exactly `EXPECTED_FAIL_AT_BASELINE`:** `owner_normal_exit0`,
  `owner_normal_status_repaired`, `owner_normal_counts`, `owner_normal_pairs_zero`,
  `owner_normal_strict_topology`, `owner_normal_result_sentence`, `owner_normal_idempotent`,
  `owner_normal_roundtrip`, `owner_deep_original_clean`, `owner_deep_repaired_noop`.
- **Passing (15):** `owner_raw_facts`; `owner_normal_volume_tolerance`, `_shells_intact`,
  `_thin_advisory`, `_thin_362`, `_no_residue_notes`, `_runtime_budget` (0.76 s ≤ 10 s),
  `_deterministic`; `owner_deep_original_volume_tolerance`; `clean_box_clean`;
  `bowtie_thin_advisory_unchanged`; `closed_pin_thin_advisory_unchanged`;
  `cross_bowtie_repaired`; `cross_bowtie_deterministic_idempotent`;
  `cube_spike_deterministic_honest`.

### 2.7 Gate at baseline (`baseline/gate.json`)

**GATE PASS (exit 0) — NEGATIVE SELF-TEST OK: expected-fail 10/10 failed as expected; other
failures: `[]`.**

| Step | Result | Measured |
|---|---|---|
| `probes` | FAIL as designed (15.2 s) | 25 checks: 10 clean-state checks fail (exactly `EXPECTED_FAIL_AT_BASELINE`), 15 controls/regression checks pass |
| `fixtures` (fix13 probes at the pin, 11 probes) | **PASS** (gate reused the recorded standalone summary, 0.16 s; `baseline_fixtures.log` `total_wall_s 1219.0`, exit 0 — the checks step ran concurrently) | **changed `[]`** — identical to the fix14-final reference: dragon raw/repaired/deep 1,401→1,401 each (thin 19); owlbear raw 785→960 (thin suppressed: boundary 8), owlbear_raw_deep 785→975 (thin 223); owlbear_repaired 1,055 (thin 223); cube_spike 6→6; cavity_sphere 31,363.279 shallow-checked, cavity_owl_sub5 4,110.054 `could_not_repair`, inverted_sphere 33,507.635 repaired, clean_cube 1,000 clean; walls: dragon 18.0/15.1/27.2 s, owlbear_raw 52.3 s, owlbear_raw_deep 125.3 s, owlbear_repaired 38.6 s, cube 1.3 s |
| `corpus_sweep` | **PASS** (1.5 s) | 321/321, histogram `clean 26 · checked 20 · repaired 250 · flagged 25` (identical to the fix14 baseline sweep), 0 timeouts, 0 errors |
| `checks` (clean `pin_src` tree) | **PASS** (467.9 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **109/0** ✓, docs **27/27** ✓, `cargo test --workspace` **364 passed / 0 failed / 0 ignored** ✓, release build ✓, static audit ✓ |

Gate: `passed: true`; `baseline/gate.json`. The baseline run was staged with `--resume`
(probes + corpus, then `checks`, then `--only fixtures --reuse-fixtures` on the recorded
fixture summary: same `fettle` sha `374a6f20…`) — the first combined background attempt was
killed by a SIGTERM after the probes step (environment, not a gate failure); the recorded
steps are the same artifacts.

Baseline reproduces the fix14-final state exactly (no code change at `400fca3`): ship normal
repair is `partially_repaired` with 25 pairs / 6 NM vertices, `--deep` stops `no_progress` at
round 2, `--deep` on the partial output is not a clean no-op, and re-repair is not
idempotent. All ten clean-state acceptance checks fail; every control and every regression
fixture passes. The attacked goal for R2/R3 is therefore measured and open.

## 3. After-fix verification (R3) — code pin `12be96c` — **PASS**

### 3.1 Pin, diff, build

Final code pin **`12be96c`** — `fix(repair): seam-zone splice clean reference + guarded zone
remesh (DR15-T2)` (parent `aad75c8`; above it docs only: `aad75c8`/`4d27e37` UX contract,
`54aadae` research/rulings, `8d06902` engineer R2 collected). `git diff 12be96c HEAD -- crates`
empty at start. Diff of the pin: `crates/kernel/src/lib.rs` (+
`rebuild_solid_positive_simplified` wrapper + 2 unit tests), `crates/repair/src/seam.rs`
(new, trigger/cluster/reference/splice/validation/rollback + 5 unit tests),
`crates/repair/src/topology.rs` (fan-scan extraction), `crates/repair/src/lib.rs` (integration
after weld/pre, later passes guarded, `remesh_seam_zones` action, seam Fixed copy),
`crates/repair/src/deep.rs` (12 lines), `crates/repair/tests/seam_splice.rs` (3 integration
tests), engineer report. Clean `git archive 12be96c` release build (`fettle-fix15/tester/r3_src`,
3m12s, exit 0):

| Binary | sha256 |
|---|---|
| `tester/r3_pin/fettle` | `3af88907d77b8a465c4d28feb006c3f6e1ebc7a09208666ebcdda4cfa472699b` |
| `tester/r3_pin/fettle-app` | `0e43fd3f910024ee434e4a2e252de797dd1e4aa604104c2d643ed8daf30bc211` |
| `pair_probe` (unchanged) | `7c26ebfd4d002198d872adc31eabd537b344cfd1a313886b01f3b260f3d3b9bd` |

Fixture pins identical to R1 (`tester/fixtures/`, ship `8caa4f02…e670`, dragon
`16f71859…`/`b972c440…`, owlbear `36a599da…`/`b4a92c1e…`).

### 3.2 Owner ship normal repair at the pin (`after_r3/probes/owner_normal.json`)

| quantity | measured | claim |
|---|---|---|
| exit / status / verdict | **0** / `repaired` / `repaired` | ✓ |
| wall | **2.106 s** (rerun 2.113 s) ≤ 10 s | ✓ |
| triangles / vertices | 24,858 / 11,781 | ✓ |
| shells | 3: 19,990 · 689,576.121501; 2,436 · 681.164963; 2,432 · 681.166910 | ✓ |
| small-shell ΔV | **0.0 / 0.0 mm³** (≤ 0.01 mm³ rule) | ✓ |
| main-shell ΔV | −0.049942 mm³ | ✓ |
| total volume | 690,938.4533740776 (Δ **−0.0499420336 mm³**, **−0.0723 ppm**; tolerance 69.0939) | ✓ |
| pairs (own `pair_probe`) | **29 → 0** (0 distinct faces, not capped) | ✓ |
| NM vertices | **12 → 0** | ✓ |
| boundary / NM edges / inconsistent / degenerate / duplicate / loose | **0 / 0 / 0 / 0 / 0 / 0** | ✓ |
| strict watertight | **true**; `diag.watertight` true; `self_intersections_checked` true | ✓ |
| kernel | `kernel_checked` true, `kernel_valid` true, `kernel_status` `NoError (volume 690938.453370)` | ✓ |
| thin_walls | warning unchanged **360**, `{areas: 360, min_thickness_mm: 0.012, threshold_mm: 0.8}` (display `0.01 mm`) — D-F15-11 delta 362 → 360 | ✓ |
| disconnected_pieces | warning unchanged 3 | ✓ |
| result | `{status repaired, triangles 24858, watertight true, volume_mm3 690938.4533740776, issues_found 2, issues_fixed 2, issues_remaining 0, warnings 2}` | ✓ |
| actions / notes | `[{code: remesh_seam_zones, count: 4, message: "Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces."}]` only / `[]` | ✓ |
| issue order | self_intersections → nonmanifold_vertices → disconnected_pieces → thin_walls | ✓ |
| si detail | `{found_pairs: 29, intersecting_pairs: 0}`, outcome fixed, count 29 | ✓ |
| NM detail | `{remaining: 0, separated: 0}`, outcome fixed, count 12 | ✓ |

**Copy (byte-exact against UX_DELTA §1/§2; asserted by the gate):**

```
Found 29 self-intersections (blocking) — faces pass through each other.
Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).
Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).
Fixed: resolved 12 non-manifold vertices.
Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.
Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.
Found 360 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.
Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.
```

JSON: `verdict`/`result.status` repaired; `triangles_before/after` 24,918 → 24,858;
`volume_before/after` 690,938.503316 → 690,938.453374; `notes []`; `warnings []` (count 2 —
disconnected + thin); `issues_found 2 = fixed 2 + remaining 0`; exit 0.

### 3.3 Outside-zone invariance — independent STL face-key check (`face_stats`)

Not the report: the probe parses raw and output STL (binary f32), builds canonical face keys
(sorted f32-bit triples, signed-zero canonical), and compares multisets; anchors are computed
from the raw geometry (pair faces from `pair_probe --pairs-out`, bowtie vertices via an
independent edge-fan scan of the raw mesh).

| measurement | value |
|---|---|
| raw triangles / output triangles | 24,918 / 24,858 |
| raw faces present bit-identically in output | **24,763** |
| raw faces removed | **155** |
| new faces added | **95** |
| raw bowtie vertices found independently | 12 (incident faces 105) |
| raw pair faces (29 pairs) | 37 |
| removed faces: connected components (shared-edge) | **8** — sizes 63, 28, 20, 18, 10, 7, 5, 4 |
| components anchored on a pair face or bowtie-incident face | **8 / 8** (0 unanchored); removed faces touching a pair face 36, touching a bowtie-incident face 95 |
| removed faces outside the anchored zone (component with no anchor) | **0** |

All touched geometry is confined to the 8 seam components; every untouched raw face is
bit-identical in the output (positions preserved exactly), matching D-F15-4's "changed faces
outside zone = 0".

### 3.4 Determinism, idempotence, STL round-trip

- **Determinism:** two identical runs → byte-identical output, sha256
  `492287c0518e7eb751166155490984c882a010ee3d2b529c415696e547dad1b0` (both runs; equals the
  engineer's number), identical core report (timing excluded).
- **Idempotence:** repair of the repaired output → exit 0, status **`checked`**,
  `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls —
  thinnest 0.01 mm < 0.8 mm.`, issues_found 0 / remaining 0, warnings 2, actions `[]`,
  0 pairs, strict, **output byte-identical to its input** (`output_equals_input: true`).
- **STL round-trip:** the saved output re-read from disk by `pair_probe` → 0 pairs, strict,
  all diagnostics 0, 3 shells (see 3.2) — the clean state survives the file round-trip.

### 3.5 Deep at the pin

| probe | measured |
|---|---|
| `owner_deep_original` (`--deep` on raw ship) | exit **0**, 2.412 s; verdict `repaired`; same Result sentence as normal; `deep {rounds: 1, watertight: true, elapsed_s: 2.051, stopped: "clean"}`; actions remesh_seam_zones ×4; notes `[]`; pairs 0, strict, 24,858 tris, ΔV −0.049942 |
| `owner_deep_repaired` (`--deep` on the repaired output) | exit **0**, 1.072 s; status `checked`; `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; `deep {rounds: 1, watertight: true, elapsed_s: 0.690, stopped: "clean"}`; actions `[]`; notes `[]`; 0 pairs, strict |

### 3.6 Controls and rollback (P5/P7)

- **Controls byte-identical to the baseline (400fca3) outputs** (gate `controls_byte_identical`):
  `clean_box_repair` `54575b14…`, `clean_box_deep` `54575b14…`, `bowtie_thin` `d7a63153…`
  (pairs 0→0, NM 1, thin 2 areas 0.40), `closed_pin_thin` `83769738…` (NM 1, thin 1 area 0.03),
  `cross_bowtie` `5a7e3b84…` (repaired 8→0, deterministic, re-repair `checked`),
  `cube_spike_120k` `ddcb5e04…` (pairs 6→6, deterministic); same exits/verdicts.
- **Rollback E2E** (`wavy_dent_rollback` — my Python port of
  `crates/repair/tests/seam_splice.rs::wavy_dented_grid_cube(10)`: strict closed 1,200-tri grid
  cube with a wavy dent + top-fan spike; passes the seam scalar/cluster trigger and gets a
  clean kernel reference, then the raw boundary loops do not match): repair → exit **1**,
  `could_not_repair`, actions `[]` (**no** `remesh_seam_zones`), pairs **12 → 12**, tris
  **1,200 → 1,200**, `self_intersections` unfixed 12, `thin_walls` 1 area,
  `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is
  watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
  — the pass rolled back: geometry untouched, honest residual (D-F15-2/D-F15-10).
- **Pin's own seam tests** (executed by the `checks` step at the pin, 374-test run):
  `splice_mismatch_rolls_back_without_remesh_action … ok`,
  `trigger_negatives_never_remesh … ok`,
  `clean_box_repair_is_deterministic_and_deep_clean_noop … ok`,
  5 `seam::tests::*` ok (`trigger_scalar_guards_reject_out_of_scope_inputs`,
  `cluster_guard_rejects_large_cluster_and_accepts_small_clusters`,
  `face_and_edge_keys_are_rotation_and_winding_invariant`,
  `synthetic_face_map_splice_replaces_only_top_patch_deterministically`,
  `splice_rejects_mismatched_reference_without_mutating_raw`),
  2 `kernel rebuild_tests::*` ok.
- `--deep --max-rounds/time` budget controls from fix14 were not re-run (no deep-loop change
  in this phase; D-F15-12 right-sized; the pin's `deep.rs` diff is 12 lines of seam plumbing).

### 3.7 Gate `--stage after` at `12be96c` (`after_r3/gate.json`) — **GATE PASS, exit 0**

| Step | Result | Measured |
|---|---|---|
| `probes` | **PASS** (69.8 s) | **41/41** checks (39 probe checks incl. all clean-state, copy, outside-zone, rollback, controls-identical checks + runner/summary) |
| `fixtures` | **PASS** | **PASS** (gate reused the recorded standalone summary, 0.17 s; standalone run `after_r3_fixtures.log` `total_wall_s 1185.5`, exit 0) — **0 changed**: dragon raw/repaired/deep 1,401→1,401 each (thin 19; 18.0/13.7/26.1 s); owlbear raw 785→960 (thin suppressed, 8 boundary edges; 40.3 s), owlbear_raw_deep 785→975 (thin 223; 128.3 s), owlbear_repaired 1,055 (thin 223; 41.3 s); cube_spike_120k 6→6 (1.5 s); cavity_sphere 31,363.279354 `checked`; cavity_owl_sub5 4,110.054449 `could_not_repair` (27.1 s); inverted_sphere 33,507.634606 repaired; clean_cube 1,000 `clean`; 0 problems, no timeouts — no `remesh_seam_zones` action on any fixture (trigger guards skip) |
| `corpus_sweep` | **PASS** (1.4 s) | 321/321, histogram identical (`checked 20 · clean 26 · flagged 25 · repaired 250`), **0 deltas**, 0 errors/timeouts |
| `checks` (clean `r3_src`) | **PASS** (441.0 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **111 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **374 passed / 0 failed / 0 ignored** (was 364; +10 = 2 kernel + 5 seam unit + 3 seam integration) ✓, release build ✓, static audit ✓ |

Gate: `passed: true`, `GATE15_R3_EXIT=0` (staged: probes+corpus, then `checks`, then
`fixtures` from the recorded standalone run with `--reuse-fixtures`, same fettle sha
`3af88907…`).

## 4. Findings (all phases)

| ID | Severity | Phase | Status |
|---|---|---|---|
| — | — | — | **none** — the baseline at `400fca3` reproduced the known partial state by design (negative self-test), the pin `12be96c` passes every acceptance, invariant and regression check; 0 open P0/P1/P2 |

Non-finding observations recorded while verifying:

- `report.pre.watertight` is `true` on the raw ship while `strict_watertight` is false: the
  Diagnostics `watertight` field is the *edge*-watertight flag (no boundary edges) — pre-existing
  convention; the dialog's `Before: 24,918 tris, not watertight` follows the strict flag.
- Thin-wall detail `min_thickness_mm` is **0.012** (3-decimal detail) while every display
  string formats `{:.2}` → `thinnest wall 0.01 mm` / `thinnest 0.01 mm < 0.8 mm` (UX_DELTA
  wording unchanged); recorded in the gate as `THIN_AFTER = (360, 0.012)`.
- The gate's thin expectation is stage-aware (baseline 362 / 0.01, after 360 / 0.012 per
  D-F15-11); the recorded R1 baseline `gate.json` (check name `owner_normal_thin_362`) stands
  as recorded; the R3 run evaluates the D-F15-11 re-baseline.

## 5. Final verdict

**PASS at `12be96c` (final code pin).** The owner ship's seam-overlap defect class is
resolved cleanly by the gated local seam-zone pass, measured independently: normal repair
exit 0 `repaired`, 29 → 0 intersecting pairs (own `pair_probe`), 12 → 0 non-manifold vertices,
all topology counters 0, strict watertight, volume −0.049942 mm³ (−0.072 ppm) with the two
small shells untouched and 24,763 raw faces bit-identical (155 removed / 95 added in 8
components, all anchored on pair/bowtie faces), thin_walls 360 (D-F15-11 delta), UX copy
byte-exact, deterministic (`492287c0…`), idempotent (`checked` no-op, byte-identical output),
STL-roundtrip clean, `--deep` round 1 `clean` on the raw ship and a clean no-op on the
output; rollback verified E2E (wavy dent fixture: no remesh action, geometry kept, honest
residual) and by the pin's integration tests; controls byte-identical to baseline;
regression fixtures (dragon 1,401 · owlbear 960/975 · owlbear_repaired 1,055 · cube 6 ·
cavities) 0 deltas; corpus 321 identical; gate `--stage after` **exit 0** — probes 41/41,
fixtures 0 deltas, corpus 0 deltas, checks PASS (374 tests, SPDX 111/0, docs 27/27).
Baseline negative self-test (10/10 expected clean-state failures) preserved above.
**0 open P0/P1/P2; no residuals** beyond the ruled D-F15-11 advisory delta. UX real-pointer
check 99 and writer close-out remain with their owners.
