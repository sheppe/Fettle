# Phase 3.8-fix 9 (phase3-fix16) — Independent verification (DR16-T3): owlbear cub deep repair — true-clean target

> ## Final verdict (R4) — **PASS at `0253c38`** (final code pin; 0 open P0/P1/P2)
>
> Final code pin **`0253c38`** = `fix(app): honest repair summary when blocking intersections
> remain (UX-16-1) (DR16-T2b)` (parent `afcea12`), one commit above the R3 pin `d86e85e`.
> **Delta is app-only**: `git diff d86e85e 0253c38 -- crates` touches `crates/app/src/lib.rs`
> only (+311/−12 — per-object repair-summary state); `crates/{repair,geom,kernel,cli,ops,scene,io}`
> untouched, so the R3 CLI/repair evidence above carries over. Clean `git archive 0253c38`
> build (2m44s): `r4_pin/fettle` `fd92306fab366ed08938700a9c0afbba9cc01b2b25e3567911716b63785322ec`
> (differs from R3's `db18aacd…` only by the embedded build-dir path — debuginfo; verified by
> identical behaviour below), `fettle-app` `610828716d10de0e9054ffb84d7ff140a8ac1e8ed379603a0901fbfd436339e5`.
> **Tests 383 / 0 failed / 0 ignored** (+5 `phase38_summary_tests`: `report_with_remaining_overrides_fast_watertight_summary`,
> `no_report_and_clean_report_keep_watertight`, `stale_or_mismatched_report_is_ignored_after_mesh_edit`,
> `multi_selection_excludes_objects_with_blocking_report_issues`, `multiple_remaining_issues_use_count_and_existing_category_vocabulary`),
> SPDX 111/0, docs 27/27, fmt/clippy `-D warnings`/layers/license/release build/static audit.
> **One owner `--deep` at the final pin**: exit 1, wall 100.87 s, deep `{rounds 3, watertight
> true, no_progress, elapsed 74.09}`, 8/7/1, **1,029 pairs** (own `pair_probe`, strict true,
> 0 NM, 4 shells), vol 4378.051471398857 (Δ −0.036), thin 223, kernel valid, copy exact,
> **output sha256 `d52afb4d…` — byte-identical to R3**, core report / result / issues / notes /
> actions / post all equal to the R3 record (`R4_DELTA OK`, 16/16 comparisons). Determinism
> stands from R3 (same code path; R3 ran it twice). App binary sanity: `fettle-app --help`
> exit 0 headless (GUI check is UX R4's). UX R4 on `:20` — see `docs/phase3-fix16/UX_R3_REVIEW.md`
> (“R4 delta”: UX-16-1 RESOLVED at `0253c38`, check 100 PASS) and `TEAM_LOG.md` (UX evidence,
> not claimed here). Details §6. R3 at `d86e85e` below.
>
> ## R3 verdict — **PASS at `d86e85e`** (R3 code pin, carried to final `0253c38`; 0 open P0/P1/P2)
>
> Clean `git archive d86e85e` build (`fettle` `db18aacd…`, `fettle-app` `fa9e8c94…`) +
> `phase3_fix16_gate.py --stage after` → **exit 0**: probes **37/37** (35 probe checks + runner),
> fixtures **0 unruled deltas** (1 ruled: `owlbear_raw_deep:pairs` 975 → 1029 per D-F16-10),
> corpus **321 identical**, checks PASS (**378 tests** (+4), SPDX 111/0, docs 27/27, fmt /
> clippy `-D warnings` / layers / license / release build / static audit).
>
> **True-clean target (D-F16-1/7) is NO-GO** — documented limitation per researcher measurement
> (RESEARCH §3 route table, §5.1, §7; ruling D-F16-9): dense intra-shell micro-fold pairs
> cannot reach 0 on a binary f32 STL by any measured general route (the clean in-memory kernel
> reference leaves ≥ 4 pairs / 2 NM vertices after f32 export, ~220 s over budget). Those rows
> are not asserted; no P-level is raised for a verified-impossible result.
>
> **After-state verified (D-F16-10/11 fallback, UX_DELTA byte-exact)** —
> `owlbear --deep`: exit **1**, wall **100.42 s** (rerun 106.35 s; deep.elapsed 74.71 / 80.02 s),
> **`partially_repaired`**, found 8 / fixed 7 / remaining 1 (self-intersections), warnings 1,
> deep `{rounds 3, watertight true, stopped "no_progress"}`; post 1,600,010 tris, **4 shells**
> (1,599,948 + 38 + 14 + 10), boundary/NM edges/inconsistent/degenerate/duplicate **0**,
> **NM vertices 24 → 0**, **strict watertight true**, **pairs 785 → 1,029** (own `pair_probe`,
> 823 distinct faces, uncapped; in-report `{found_pairs 785, intersecting_pairs 1029}`, checked
> true), volume **4378.051471398857** (Δ −0.03597485 vs raw = −8.22 ppm; tolerance 4.378 mm³),
> thin walls **223** (min 0.008), kernel valid `NoError`; notes exactly the 3-round deep note
> (1029); 14 actions, last `complete_bowtie_splits ×12` "Split 12 remaining bowtie vertices to
> close topology; intersecting pairs remain blocking."; Result / NM-fixed / could-not-fix /
> disconnected lines byte-exact (graceful: `Fixed: resolved 24 non-manifold vertices (12 split
> at completion to close topology).`). **Never `repaired`/exit 0.** Peak RSS **793,464 KB
> (~775 MiB)** (cap ~800 MB; engineer 791–792 MB confirmed). Determinism: two full deep runs
> byte-identical sha256 **`d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2`**
> (recomputed), core JSON identical.
>
> **Re-deep on the output**: exit 1 `could_not_repair` (71.3 s, rounds 2 `no_progress`,
> warnings 2, actions `[]`, no completion action — gate false on NM 0), own face-hash diff
> **1,600,010 identical / 0 removed / 0 added** (bytes differ only in recomputed normals),
> pairs 1,029, NM 0, strict. **Re-import (normal repair of the output)**: exit 1
> `could_not_repair`, 1 found / 0 fixed / 1 remaining, warnings 2, notes `[]`, pairs 1,029,
> NM 0, strict; copy matches UX_DELTA §3 (`Could not fix: 1029 self-intersections (blocking) —
> repair left all 1029 intersecting triangle pairs unchanged…`; `Result: Could not repair — 1
> found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly
> printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`). **Normal repair unchanged**:
> core report equal to baseline (exit 1, 8/5/3, pairs 785 → 960, boundary 8, NM 12,
> 1,600,004 tris, 27.8 s).
>
> **Controls unchanged**: ship normal `repaired` 24,858 tris 0 pairs 690,938.453374 thin 360
> exact copy; ship deep raw round 1 clean; re-repair `checked` actions `[]`; dragon
> raw/repaired 1,401; clean box clean/deep clean; fixtures 0 unruled deltas (owlbear_raw_deep
> 975 → 1029 the one ruled row); corpus 321 identical; checks PASS 378 tests / SPDX 111/0 /
> docs 27/27. **Findings: none open.** History: baseline `940b7bf` recorded negative
> self-test (7/7 target-state fails); researcher NO-GO + GO fallback (RESEARCH, D-F16-9/10);
> engineer R2 `d86e85e`; R3 this section (§3).

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Probes | `tools/verify/phase3_fix16_probes.py` | R3: + `owlbear_deep_on_output` (re-deep) + peak-RSS wrapper + face-hash diff |
| Gate (`--stage baseline\|after`) | `tools/verify/phase3_fix16_gate.py` | R3: `--stage after` asserts the D-F16-10/11 fallback state (UX_DELTA strings) + controls; baseline branch unchanged (negative self-test history); own `step_fixtures` with ruled-delta-aware pairs rule |
| Baseline evidence | `tools/verify/results/phase3-fix16/baseline/` | DONE at `940b7bf`: gate PASS — negative self-test 7/7, fixtures 0 deltas, corpus identical, checks PASS (374 tests / SPDX 111/0 / docs 27/27) |
| R3 evidence | `tools/verify/results/phase3-fix16/after_r3/` | DONE at `d86e85e`: **gate PASS exit 0** — probes 37/37, fixtures 0 unruled deltas, corpus identical, checks PASS (378 tests / SPDX 111/0 / docs 27/27) |
| R4 delta evidence | `tools/verify/results/phase3-fix16/after_r4/` | DONE at `0253c38`: deep rerun identical to R3 (`R4_DELTA OK`, sha `d52afb4d…`), checks PASS (**383 tests** / SPDX 111/0 / docs 27/27) |
| Delta probe | `tools/verify/phase3_fix16_r4_delta.py` | one owner `--deep` at the final pin, 16-field comparison vs the R3 deep record |
| This report | `docs/phase3-fix16/VERIFICATION.md` | FINAL — **PASS at `0253c38`** (final code pin; true-clean NO-GO documented; fallback verified; 0 open P0/P1/P2) |

## 1. Method

- Clean `git archive 940b7bf` release build (`fettle`, `fettle-app`; sha256 recorded); pinned
  fixture copies (`fettle-fix16/tester/fixtures/`: owlbear owner `36a599da…`, ship
  `8caa4f02…`, dragon raw/repaired, fix7 `owlbear_repaired.stl` `b4a92c1e…`); own
  `pair_probe` (`7c26ebfd…`, unchanged).
- Probes (own `pair_probe`, own wall clock): owlbear raw, normal, `--deep` (twice →
  determinism), re-repair of the deep output (idempotence), fix7 output pair count, controls
  (ship normal/deep/re-repair, dragon raw/repaired, clean box). Gate steps: `probes`,
  `fixtures` (fix13 probe matrix at the pin vs the fix15-final reference), `corpus_sweep`
  (321 generated cases), `checks` (fmt, clippy `-D warnings`, layers, license, SPDX, docs
  27/27, `cargo test --workspace`, release build, static audit in the clean archive tree).
- `--stage baseline`: the target-state checks (deep exit 0 / repaired / 0 pairs / strict /
  stopped clean / idempotent) must fail and every control must pass → negative self-test
  (exit 0 only when it matches).

## 2. Baseline at `940b7bf` — every target-state check fails, controls pass

### 2.1 Pin, fixtures, build

- Pin `940b7bf` = fix15 close-out (code `12be96c`; `git diff 12be96c 940b7bf -- crates` empty;
  scope-docs commit `2d50fe1` above it). Clean `git archive 940b7bf` release build
  (`fettle-fix16/tester/pin_src`, 2m46s, exit 0):

| Binary | sha256 |
|---|---|
| `tester/pin/fettle` | `df52322abd055a53a63afb748d2e35414d2a79869842321ed4b96eda0323764d` |
| `tester/pin/fettle-app` | `b6e0682b77baa35bc6c9a51b6ad08a1ca76d60383bc3515c38eb257239d815d9` |
| `pair_probe` (unchanged) | `7c26ebfd4d002198d872adc31eabd537b344cfd1a313886b01f3b260f3d3b9bd` |

- Pinned fixture copies in `tester/fixtures/` (sha256 in `logs/fixtures_sha256.txt`; never
  committed): owlbear owner `Owlbear_Cub_01_32mm.stl` `36a599da…13df` (79,993,634 B); ship
  `8caa4f02…e670`; dragon raw `16f71859…` / dragon_repaired `b972c440…`; fix7 output
  `owlbear_repaired.stl` `b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf`.
- (Coordinator's release `fettle` sha `71947c87…` is the repo working-tree build; this report
  uses the clean-archive pin above.)

### 2.2 Owlbear raw (own `pair_probe`, `probes/owlbear_raw.json`)

1,599,871 tris; **14 shells**; **430 boundary edges**; **13 NM edges**; **24 NM vertices**;
4 duplicate faces; 1 degenerate triangle; 8 inconsistent edges; **785 intersecting pairs**
(726 distinct faces, not capped); volume **4378.087446251624**; strict false. All recorded
facts reproduce (`facts_match_baseline: true`, sha matches pin).

### 2.3 Owlbear normal repair at the pin (`probes/owlbear_normal.json`)

- exit **1**, 31.76 s wall; `partially_repaired`; found 8 / fixed 5 / remaining 3.
- issues: open_holes blocking **partial** 115 (▸ 8 boundary edges remain), flipped_normals
  warning fixed 64, duplicate_shells warning fixed 4, self_intersections blocking **unfixed
  960**, degenerate_triangles info fixed 1, nonmanifold_edges blocking fixed 13,
  nonmanifold_vertices blocking **partial** 24 (8 separated), disconnected_pieces warning
  fixed 11. **No thin_walls issue** (thickness pass suppressed: boundary edges remain).
- post (own `pair_probe` on the saved STL): tris 1,600,004; **3 shells**; **boundary_edges 8**;
  NM edges 0; **NM vertices 12**; **pairs 960** (793 distinct faces); strict false; volume
  4378.051471772 (Δ −0.0359745 mm³, −8.22 ppm); kernel **rejected** (`mesh is not closed and
  manifold`).
- Result: `Result: Partially repaired — 8 found, 5 fixed, 3 remaining (open holes, self-intersections, non-manifold vertices). Mesh is NOT watertight.`

### 2.4 Owlbear `--deep` at the pin (`probes/owlbear_deep.json`)

- exit **1**, **101.49 s** wall; `partially_repaired`; deep `{rounds: 3, watertight: false,
  elapsed_s: 81.131, stopped: "no_progress"}`; found 8 / fixed 6 / remaining 2.
- post (own `pair_probe` on the saved STL): tris 1,600,010; **3 shells**; boundary 0 / NM
  edges 0 / inconsistent 0 / degenerate 0 / duplicate 0; **NM vertices 12**; **pairs 975**
  (799 distinct faces); strict false; volume 4378.051471239 (Δ −0.0359750 mm³, −8.22 ppm).
  `self_intersections` in the in-pipeline diagnostics reads 0 but
  `self_intersections_checked: false` above its size bound — the independent pair ruler is
  what counts here.
- issues: open_holes fixed 115, flipped_normals fixed 64, duplicate_shells fixed 4,
  self_intersections blocking **unfixed 975**, degenerate fixed 1, nonmanifold_edges fixed 13,
  nonmanifold_vertices blocking **partial** 24 (12 remain), disconnected_pieces fixed 11,
  thin_walls warning unchanged **223** `{areas 223, min_thickness_mm 0.008, threshold_mm 0.8}`.
- kernel: `kernel_checked true, kernel_valid true, NoError (volume 4378.051471)` (the kernel
  accepts the mesh; the mesh is still not clean on NM vertices / pairs).
- Result: `Result: Partially repaired — 8 found, 6 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 975 self-intersections (blocking) and non-manifold vertices remain.`
- determinism: second `--deep` run → **byte-identical output** sha256
  `d2c775683eed401abf5ad211e0ed32a578558e50b67e855a0eeb03413f3a3196` (both runs), identical
  core report; rerun wall 97.04 s (`deep.elapsed_s 78.598`).
- **re-repair of the deep output** (`owlbear_deep_idempotent.json`): exit **1**,
  `could_not_repair`, actions `[]`, 975 pairs, strict false,
  `Result: Could not repair — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`

### 2.5 Phase 3.8-fix7 output on today's ruler (`probes/owlbear_fix7.json`)

`owlbear_repaired.stl` (sha `b4a92c1e…5baf`): 1,600,010 tris, **4 shells**, topologically
clean (0 boundary/NM edges/NM vertices/inconsistent/degenerate/duplicate; strict true),
volume 4378.051473729, but **1,055 intersecting pairs** (839 distinct faces) — the old
report's `repaired` came from the pair check being skipped above 50k tris then. The owner
remembers exit 0 `repaired`; today's ruler shows it was never truly clean.

### 2.6 Controls at the pin (all pass)

| control | measured |
|---|---|
| ship normal | exit 0, 1.958 s, `repaired`, 0 pairs, strict, 24,858 tris, vol 690,938.453374, thin 360, length-identical Result `Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; deep raw → exit 0 `repaired` round 1 clean (2.259 s); re-repair → exit 0 `checked` (0.737 s), actions `[]`, 0 pairs, `Checked — 2 warnings, 0 issues to fix. …` |
| dragon raw / dragon_repaired | 1,401 → 1,401 pairs each (`partially_repaired` / `could_not_repair`), 9.8 s / 8.5 s |
| clean box | repair `clean` / deep `{rounds 1, stopped clean}` |

### 2.7 Negative self-test (probes: 25 checks)

- **Failing (7) — exactly `EXPECTED_FAIL_AT_BASELINE`:** `owlbear_deep_exit0`,
  `owlbear_deep_status_repaired`, `owlbear_deep_counts_consistent`, `owlbear_deep_pairs_zero`,
  `owlbear_deep_strict_topology`, `owlbear_deep_stopped_clean`, `owlbear_deep_idempotent`.
- **Passing (18):** `owlbear_raw_facts`; `owlbear_normal_pairs_not_worse` (960 ≤ 960),
  `owlbear_normal_no_new_blocking_class`, `owlbear_normal_honest`; `owlbear_deep_kernel_valid`;
  `owlbear_deep_volume_tolerance` (Δ −0.036 ≤ 4.378 mm³ = 0.1 %); `owlbear_deep_deterministic`;
  `owlbear_deep_rounds_le5` (3); `owlbear_deep_within_budget` (101.5 s ≤ 600 s);
  `owlbear_deep_copy_consistent`; `owlbear_fix7_recorded`; `ship_normal_ok`,
  `ship_normal_thin_360`, `ship_deep_raw_ok`, `ship_rerun_checked`;
  `dragon_raw_pairs_unchanged`, `dragon_repaired_pairs_unchanged`; `clean_box_ok`.

### 2.8 Gate at baseline (`baseline/gate.json`)

- `probes` — FAIL as designed (`reused_summary`, 0.14 s): 25 checks, 7 target-state fails
  (exactly `EXPECTED_FAIL_AT_BASELINE`), 18 controls pass.
- `corpus_sweep` — **PASS** (1.3 s): 321/321, histogram
  `clean 26 · checked 20 · repaired 250 · flagged 25` — identical to the fix15-final sweep,
  0 timeouts, 0 errors.
- `checks` (clean `pin_src` tree) — **PASS** (351.8 s): fmt ✓, clippy `-D warnings` ✓, layers ✓,
  license ✓, SPDX **111 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace`
  **374 passed / 0 failed / 0 ignored** ✓, release build ✓, static audit ✓.
- `fixtures` — **PASS** (gate reused the recorded standalone run, 0.13 s;
  `baseline_fixtures.log` `total_wall_s 907.6`, exit 0): **0 changed** across the 11 probe
  matrix vs the fix15-final reference — dragon raw/repaired/deep 1,401→1,401 each (thin 19;
  16.9/11.4/23.0 s), owlbear raw 785→960 (thin suppressed; 42.8 s), owlbear_raw_deep
  785→975 (thin 223; 96.7 s), owlbear_repaired 1,055 (thin 223; 30.4 s), cube_spike_120k 6→6
  (1.2 s), cavity_sphere 31,363.279354 `checked`, cavity_owl_sub5 4,110.054449
  `could_not_repair`, inverted_sphere 33,507.634606 repaired, clean_cube 1,000 `clean`; no
  problems, no timeouts.
- **Gate: `passed true`, `GATE16_BASE_EXIT=0` — NEGATIVE SELF-TEST OK: expected-fail 7/7
  failed as expected; other failures `[]`** (staged: probes reused + corpus, then `checks`,
  then `fixtures` from the recorded standalone run; same fettle sha `df52322a…`).

Baseline reproduces the fix14/fix15 owlbear state exactly: normal `partially_repaired`
(8 found / 5 fixed / 3 remaining; 8 boundary edges, pairs 785 → 960, NM 24 → 12, kernel
rejected), `--deep` 3 rounds `no_progress` (12 NM vertices + 975 pairs remain, kernel
accepts, thin 223), re-repair not clean. The target-state checks fail as designed; every
control passes. Owlbear `--deep` target remains open for R2/R3.

## 3. After-fix verification (R3) — code pin `d86e85e` — **PASS** (fallback state; true-clean NO-GO)

### 3.1 Pin, build

Code pin **`d86e85e`** — `fix(repair): complete residual bowties at deep finalization (DR16-T2)`
(parent `c009738`; docs above: UX contract `4e4284c` / collected `c009738`, rulings `6f318b1`
(D-F16-9…13), RESEARCH `e98a61d`, engineer report `5cd6158`). `git diff d86e85e HEAD -- crates`
empty at start. Diff of the pin: `crates/repair/src/deep.rs` only (+400/−7: `completion_gate`,
`complete_residual_bowties_if_topology_closed/_with`, `patch_issues`, 4 unit tests in
`deep::completion_tests`) + the engineer report. Clean `git archive d86e85e` release build
(`fettle-fix16/tester/r3_src`, 2m47s, exit 0):

| Binary | sha256 |
|---|---|
| `tester/r3_pin/fettle` | `db18aacd83e091fcdc03ddadf20fa0c88617b05eff2d415ef0a3c420fcbfb97e` |
| `tester/r3_pin/fettle-app` | `fa9e8c945040a9ff7219d1af37d378de7e30a347e1930ea62befd7800a30db58` |
| `pair_probe` (unchanged) | `7c26ebfd4d002198d872adc31eabd537b344cfd1a313886b01f3b260f3d3b9bd` |

### 3.2 Owlbear `--deep` — baseline `940b7bf` → after `d86e85e` (own measurements)

| quantity | baseline `940b7bf` | after `d86e85e` |
|---|---|---|
| exit / verdict / status | 1 / `partially_repaired` | **1 / `partially_repaired`** (never `repaired`/`checked`) |
| found / fixed / remaining | 8 / 6 / 2 | **8 / 7 / 1 (self-intersections)** |
| warnings | 1 | 1 (thin) |
| deep object | rounds 3, watertight **false**, no_progress, elapsed 81.13 s | **rounds 3, watertight true, stopped `no_progress`, elapsed 74.71 s** (rerun 80.02 s) |
| wall | 101.49 s | **100.42 s** (rerun 106.35 s; ≤ 600 s budget) |
| peak RSS | — | **793,464 KB (~775 MiB)** ≤ 800 MB cap |
| triangles | 1,600,010 | **1,600,010** (unchanged) |
| shells | 3 | **4** — 1,599,948 + 38 + 14 + 10 |
| boundary / NM edges / inconsistent / degenerate / duplicate | 0 / 0 / 0 / 0 / 0 | **0 / 0 / 0 / 0 / 0** |
| NM vertices | **12** | **0** (24 → 0) |
| strict watertight (own `pair_probe`) | false | **true** |
| intersecting pairs (own `pair_probe`) | **975** (799 faces) | **1,029** (823 faces, uncapped) |
| report post pairs | checked false (bound) | `self_intersections 1029`, **checked true** |
| volume | 4378.051471239 | **4378.051471398857** (Δ −0.03597485 vs raw = −8.22 ppm) |
| thin walls | 223, min 0.008 | **223, min 0.008** (unchanged) |
| kernel | valid true, `NoError` | **valid true, `NoError (volume 4378.051471)`** |
| notes | deep note (self + NM) | **deep note, self-only, 1029** |
| actions | 13 | **14** — prior 13 kept (`split_bowtie_vertices 8` …) + `complete_bowtie_splits ×12` last |
| output sha256 | `d2c77568…` (deterministic) | **`d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2`** (both runs) |

D-F16-10 explicitly accepts the pairs trade-off: **975 → 1,029 (+54; still 26 below fix7's
1,055)** in exchange for topology closure (strict watertight, 0 NM vertices) — reported as
blocking, never hidden.

**Result sentence (byte-exact, CLI stdout == report):**

```
Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.
```

**Item lines asserted byte-exact** (UX_DELTA §1.1): `Found 115 open holes…` + `Fixed: closed
115 open holes during deep repair.`; `Found 64 flipped faces…` + `Fixed: reoriented 64 faces.`;
`Found 4 duplicate faces…` + `Fixed: removed 4 duplicate faces.`; `Found 785 self-intersections
(blocking) — faces pass through each other.` + `Could not fix: 785 found, 1029 remain after
repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a
clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`; `Found 1
degenerate triangle…` + `Fixed: removed 1 degenerate triangle.`; `Found 13 non-manifold
edges…` + `Fixed: resolved 13 non-manifold edges (removed 19 fin/excess triangles, filled 116
holes).`; `Found 24 non-manifold vertices (blocking)…` + **`Fixed: resolved 24 non-manifold
vertices (12 split at completion to close topology).`**; `Found 14 overlapping/disconnected
pieces (warning)…` + **`Fixed: removed isolated single-triangle flakes and separated pinched
sheets; 4 shells remain.`** (count 10, detail `{shells_before 14, shells_after 4}`);
`Found 223 thin-wall areas (warning)…` unchanged (detail `{areas 223, min_thickness_mm 0.008,
threshold_mm 0.8}`). Details: si `{found_pairs 785, intersecting_pairs 1029}` unfixed 1029;
NM fixed 24 `{remaining 0, separated 8}`; action last
`{"code":"complete_bowtie_splits","count":12,"message":"Split 12 remaining bowtie vertices to close topology; intersecting pairs remain blocking."}`;
`result` object `{status partially_repaired, triangles 1600010, watertight true, volume_mm3
4378.051471398857, issues_found 8, issues_fixed 7, issues_remaining 1, warnings 1}`; notes
exactly `[deep_repair_no_progress: "Note: deep repair stopped after 3 rounds — no further
progress: 1029 self-intersections (blocking) remain."]`.

**Outside invariants** (own checks): triangles unchanged 1,600,010; shells 4 = 1,599,948 +
38 + 14 + 10 (own `pair_probe` shell stats; report post `shells 4`); strict topology true on
the own diag; volume within tolerance (Δ −0.036 mm³ ≤ 4.378); thin walls 223; kernel valid.

**Determinism:** two full runs (100.42 s / 106.35 s; deep 74.71 s / 80.02 s) → byte-identical
output sha256 **`d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2`** (equals the
engineer's claim, recomputed here), core report identical (timing/path aside).

### 3.3 Re-deep / re-import (fallback consistency)

| probe | measured |
|---|---|
| `--deep` on the deep output (`owlbear_deep_on_output.json`) | exit **1**, 71.25 s, **`could_not_repair`**, 1 found / 0 fixed / 1 remaining, warnings 2, deep `{rounds 2, watertight true, stopped "no_progress", elapsed 50.31}`; **actions `[]`** — completion gate false (NM 0), no `complete_bowtie_splits`; notes `[deep_repair_no_progress: "…stopped after 2 rounds… 1029 self-intersections (blocking) remain."]`; pairs 1,029 → **1,029**, NM 0, strict; **own face-hash diff: 1,600,010 identical, 0 removed, 0 added** (bytes differ only by recomputed normals: `bytes_equal false`); Result `Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 2 rounds — no further progress: 1029 self-intersections (blocking) remain.` |
| normal repair of the output (re-import, UX_DELTA §3) | exit **1**, 27.65 s, `could_not_repair`, 1 found / 0 fixed / 1 remaining, warnings 2, notes `[]`; pairs 1,029, NM 0, strict; issues `Found 1029 self-intersections (blocking)…` + `Could not fix: 1029 self-intersections (blocking) — repair left all 1029 intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`; `Found 4 disconnected pieces (warning)…` / `Left unchanged: 4 disconnected pieces (warning) — removing them could delete intended parts.`; thin 223 unchanged; `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| normal repair on the raw owner file | **unchanged**: core report == baseline core (`owlbear_normal_core_unchanged true`); exit 1, 27.82 s, 8/5/3, pairs 785→960, boundary 8, NM 12, 1,600,004 tris |

### 3.4 Controls and regression at the pin

- **Ship**: normal exit 0 `repaired`, 1.96 s, 24,858 tris, 0 pairs, 690,938.453374, thin 360,
  length-identical Result; `--deep` raw → exit 0 `repaired` rounds 1 `clean` (2.26 s); re-repair
  → exit 0 `checked`, actions `[]`, 0 pairs (`Checked — 2 warnings…`).
- **Dragon** raw/repaired 1,401 → 1,401 pairs, verdicts unchanged (9.75 s / 8.37 s).
- **Clean box**: `clean` / deep `{rounds 1, stopped clean}`.
- **fix7 output**: `owlbear_repaired.stl` still 1,600,010 tris, 4 shells, **1,055 pairs**
  (recorded; `owlbear_fix7_recorded true`) — the fallback lands 26 pairs below it.
- **Fixtures** (fix13 probe matrix at the pin, standalone `total_wall_s 882.4`, exit 0):
  **1 changed row — `owlbear_raw_deep` 785 → 1,029** (pairs 975 → 1,029; ruled via
  `after_r3/allowed_deltas.json`, D-F16-10; verdict `partially_repaired`, NM 0, strict, thin
  223, 103.8 s) — the target file's own row. Everything else **0 deltas**: dragon
  raw/repaired/deep 1,401 → 1,401 each (thin 19; 14.1 / 11.0 / 21.5 s), owlbear_raw normal
  785 → 960 (thin suppressed; 32.6 s), owlbear_repaired 1,055 (thin 223; 28.4 s),
  cube_spike_120k 6 → 6 (1.2 s), cavity_sphere 31,363.279354 `checked`, cavity_owl_sub5
  4,110.054449 `could_not_repair`, inverted_sphere 33,507.634606 `repaired`, clean_cube 1,000
  `clean`; fix13 rerun of the deep output → 1,029 pairs unchanged (`could_not_repair`,
  27.8 s); `problems: []`, no timeouts; no `complete_bowtie_splits` on any non-owlbear row.
- **Corpus**: 321/321, histogram identical (`clean 26 · checked 20 · repaired 250 · flagged
  25`), 0 deltas vs the phase3-fix16 baseline sweep, 0 errors/timeouts (1.4 s).
- **Checks** (clean `r3_src`, 330.2 s): **PASS** — fmt ✓, clippy `-D warnings` ✓, layers ✓,
  license ✓, SPDX **111 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace`
  **378 passed / 0 failed / 0 ignored** (+4: `deep::completion_tests::{gate_truth_table,
  accepted_completion_closes_topology_honestly_and_is_deterministic,
  rollback_on_zero_split_and_failed_validation_restores_mesh_and_diag,
  completion_patch_updates_nm_and_disconnected_ux_copy}` all ok), release build ✓, static audit ✓

### 3.5 True-clean NO-GO (documented limitation) — D-F16-9

Recorded not asserted, not a failing row: **true clean (`--deep` exit 0 / `repaired` / 0 pairs)
is NO-GO** for this file class. Researcher measurements (RESEARCH §3 candidate methods,
§5.1 verdict, §7 negative results): 785 → 975 dense intra-main-shell micro-fold pairs across
57–59 whole-model clusters (median pair clearance 20.5 µm); kernel `rebuild_solid(Positive)`
gives an in-memory pairs-0 solid but after f32 STL export 40 pairs / 238 boundary edges /
160 degenerate / 44 shells; best cleanup chain still ≥ 4 pairs + 2 NM vertices on f32 export,
~220 s added (> 120 s budget, 1.67 GB RSS); tolerance weld best 263 pairs with 6,434 degenerate
faces; inter-shell union can't cover 924/975 intra pairs. `pair_probe` on the actual STL is the
ruler (D-F16-3), so an in-memory clean mesh cannot be reported clean. Future R&D: a dedicated
f32-stable quantization/arrangement solver (out of this phase's budget).

### 3.6 Gate `--stage after` at `d86e85e` (`after_r3/gate.json`) — **GATE PASS, exit 0**

| Step | Result | Measured |
|---|---|---|
| `probes` | **PASS** (reused summary, 0.14 s; standalone run 471.4 s) | **37/37** checks — 35 probe checks (raw facts; normal not-worse / no-new-blocking-class / honest / core-unchanged / exact; deep kernel / volume / determinism / rounds≤5 / budget / copy-consistent / exit1-partial / result-obj / topology-closed / shells-4 / post-json / stopped-no-progress / notes-exact / copy-blocking-lines / copy-other-lines / result-sentence / actions / rss / sha-pinned; re-deep no-op; re-import state; fix7; ship ×3; dragon ×2; clean box) + runner/summary |
| `fixtures` | **PASS** (reused standalone summary, 0.2 s; `total_wall_s 882.4`) | 1 changed row ruled (`owlbear_raw_deep:pairs` 975 → 1,029, allowed), **0 problems**, all other 10 rows 0 deltas |
| `corpus_sweep` | **PASS** (1.4 s) | 321/321, histogram identical to the phase3-fix16 baseline sweep (`checked 20 · clean 26 · flagged 25 · repaired 250`), **0 deltas**, 0 errors/timeouts |
| `checks` (clean `r3_src`) | **PASS** (330.2 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **111 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **378 passed / 0 failed / 0 ignored** ✓, release build ✓, static audit ✓ |

Gate: `passed: true`, `GATE16_R3_EXIT=0` (staged: probes reused + corpus, then `checks`, then
`fixtures` from the recorded standalone run; same fettle sha `db18aacd…`; `--allowed-deltas
after_r3/allowed_deltas.json`).

## 4. Findings (all phases)

| ID | Severity | Phase | Status |
|---|---|---|---|
| — | — | — | **none** — 0 open P0/P1/P2. The baseline `940b7bf` reproduced the known state by design (negative self-test 7/7); at `d86e85e` every fallback-state row, copy/JSON contract row, invariant and control passes on my own measurements — no deviation from D-F16-10/11/12/13 |

Observations recorded while verifying (not findings):

- The in-pipeline `post.self_intersections` at the pin is `1029` with `self_intersections_checked:
  true` (repair-budget diagnostics); `pair_probe`'s own default-size diagnostic still prints
  `diag.self_intersections: 0, checked: false` above its size bound — its independent
  `pairs.count` (1,029) is the ruler, matching the report (D-F16-3).
- `deep.watertight: true` is the strict-topology flag only (closed/manifold, 0 NM vertices);
  pairs remain blocking and every copy line/Result says so. Never reported as clean.
- Engineer peak RSS (791–792 MB) reproduced at **793,464 KB** (~775 MiB) on my rerun — within
  the ~800 MB confirmation cap (rollback snapshot + split offset index; no kernel call).
- Output sha differs from the researcher's `455fb5e5…` probe only by STL normal records
  (engineer dissection; face coords/order identical) — my pair-probe, shell, volume, topology
  and face-hash checks all agree with the shipped output.
- Fixture row `owlbear_raw_deep` pairs 975 → 1029 is the one ruled delta
  (`after_r3/allowed_deltas.json`, D-F16-10); everything else is 0 deltas.

## 5. Final verdict

**PASS at `d86e85e` (R3 code pin; carried to the final pin `0253c38` in §6).** The true-clean objective (D-F16-1/7) is ruled NO-GO
with measured evidence (D-F16-9; RESEARCH §3/§5.1/§7) and the accepted honest fallback
(D-F16-10/11) is verified independently: at deep finalization the 12 residual bowtie vertices
are split, topology closes (NM vertices 24 → 0, strict watertight true, boundary/NM edges/
inconsistent/degenerate/duplicate 0, 4 shells), pairs are re-counted honestly 785 → 1,029
blocking (own `pair_probe` 1,029; 26 below fix7's 1,055), exit 1 `partially_repaired`, never
`repaired`; volume 4378.051471398857 (Δ −0.036 mm³, −8.22 ppm), thin walls 223, kernel valid,
1,600,010 tris unchanged; UX_DELTA copy byte-exact across stdout/report (Result, NM-fixed,
could-not-fix, disconnected, action, note); deterministic
`d52afb4d…` (two runs), peak RSS 793 MB ≤ 800 MB, wall 100.4 s; re-deep gate false with
geometry bit-identical by face hash; re-import honest `could_not_repair` per UX §3; normal
repair core-identical to baseline; controls (ship clean state, dragon 1,401, fix7 ruler 1,055,
clean box), corpus 321 identical and the fixture matrix 0 unruled deltas; gate `--stage after`
**exit 0** — probes 37/37, fixtures, corpus, checks PASS (378 tests, SPDX 111/0, docs 27/27).
Baseline negative self-test history (§2) stands. **0 open P0/P1/P2; residuals: none beyond
the ruled NO-GO limitation and the D-F16-10 pairs trade-off.** UX check 100 real-pointer and
writer close-out remain with their owners.

## 6. R4 delta — final code pin `0253c38` — PASS

Final code pin **`0253c38`** — `fix(app): honest repair summary when blocking intersections
remain (UX-16-1) (DR16-T2b)` (parent `afcea12`, above `d86e85e`; UX R3 found UX-16-1 P2 in
the app right-zone summary after re-import: a repair report with blocking issues remaining
was overridden by the fast `strict_watertight` diagnosis). Right-sized delta verification
per the R4 brief — no full gate rerun.

### 6.1 Diff and build

- `git diff d86e85e 0253c38 --stat -- crates`: **`crates/app/src/lib.rs` only** (+311/−12:
  per-object `RepairSummaryState` tied to object id + `mesh_digest`, single-select summary
  override, multi-select exclusion count, stale-report pruning, 5 `phase38_summary_tests`).
  repair / geom / kernel / cli / ops / scene / io untouched → the R3 CLI/repair evidence
  (§3) carries over.
- Clean `git archive 0253c38` release build (`fettle-fix16/tester/r4_src`, 2m44s, exit 0):

| Binary | sha256 |
|---|---|
| `tester/r4_pin/fettle` | `fd92306fab366ed08938700a9c0afbba9cc01b2b25e3567911716b63785322ec` |
| `tester/r4_pin/fettle-app` | `610828716d10de0e9054ffb84d7ff140a8ac1e8ed379603a0901fbfd436339e5` |

The `fettle` CLI sha differs from R3 (`db18aacd…`) while its code is unchanged: each binary
embeds its build-dir path (`…/tester/r3_src` resp. `…/tester/r4_src`, one occurrence each in
the debuginfo); behaviour is proven identical by the delta run below (byte-identical output
and equal core report).

### 6.2 Owner `--deep` at `0253c38` (`after_r4/owner_deep_r4.json`, `phase3_fix16_r4_delta.py`)

| quantity | R3 `d86e85e` | R4 `0253c38` |
|---|---|---|
| exit / status | 1 / `partially_repaired` | **1 / `partially_repaired`** |
| counts | 8 found / 7 fixed / 1 remaining | **8 / 7 / 1** |
| deep | 3 rounds, watertight true, `no_progress`, elapsed 74.71 s | **3 rounds, watertight true, `no_progress`, elapsed 74.09 s** |
| wall | 100.42 s | **100.87 s** |
| pairs (own `pair_probe`) | 1,029 (823 faces) | **1,029**, strict true, 0 NM, 4 shells |
| volume / thin / kernel | 4378.051471398857 / 223 / valid | **identical** |
| output sha256 | `d52afb4d…dd2` | **`d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2`** — same |

`R4_DELTA OK`: 16/16 comparisons against the R3 deep record — output sha, core report,
result object, issues, notes, actions, post, pre, pairs, strict, shell stats, volume Δ,
exit, result sentence — all equal. Determinism stands from R3 (two full deep runs
byte-identical at the same code path; the R4 run reproduces the same sha).

### 6.3 Tests / hygiene at `0253c38` (clean `r4_src`, `after_r4/gate.json` step `checks`, 301.8 s — PASS)

- `cargo test --workspace`: **383 passed / 0 failed / 0 ignored** (378 + 5 new
  `phase38_summary_tests`): `report_with_remaining_overrides_fast_watertight_summary`,
  `no_report_and_clean_report_keep_watertight`,
  `stale_or_mismatched_report_is_ignored_after_mesh_edit`,
  `multi_selection_excludes_objects_with_blocking_report_issues`,
  `multiple_remaining_issues_use_count_and_existing_category_vocabulary` — all ok.
- fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **111 / 0 missing** ✓, docs
  **27/27** ✓, release build ✓, static audit ✓.
- App sanity (non-GUI): `fettle-app --help` exits 0 headless and prints the usage block.
  GUI/real-pointer evidence for UX-16-1 is UX R4's (`docs/phase3-fix16/UX_R3_REVIEW.md`
  “R4 delta” — UX-16-1 RESOLVED at `0253c38`, check 100 PASS; `TEAM_LOG.md`).

### 6.4 Verdict

**PASS at `0253c38` (final code pin).** The only change above the R3-verified pin is the
app-side repair-summary fix (UX-16-1): the CLI/repair pipeline is unchanged and a fresh
owner `--deep` run at the final pin reproduces the R3 result byte-for-byte
(`d52afb4d…`, exit 1 `partially_repaired` 8/7/1, 1,029 pairs blocking, strict topology,
0 NM vertices, 4 shells, volume 4378.051471398857, thin 223, exact copy); workspace tests
grew 378 → 383 with the five new summary tests, SPDX 111/0, docs 27/27. **0 open
P0/P1/P2.** D-F16-9 true-clean NO-GO and D-F16-10 pairs trade-off stand as documented in
§3.5; UX check 100 R4 and writer close-out remain with their owners.
