# Phase 3.8-fix 9 (phase3-fix16) — Independent verification (DR16-T3): owlbear cub deep repair — true-clean target

> **Status: R1 baseline recorded at `940b7bf`; R2/R3 pending (engineer fix lands after the
> research memo is ruled).** Gate `--stage baseline`: **PASS**, negative self-test **OK**
> (7/7 target-state checks fail as designed, 18 controls pass; fixtures identical to the
> fix15-final reference; corpus 321 identical; hygiene 374 tests / SPDX 111/0 / docs 27/27).
>
> Owner report (verbatim): *"Didn't we have it properly repairing the owlbear cub model?
> It now fails to fully repair it even after a lengthy deep repair."* Owner file:
> `Owlbear_Cub_01_32mm.stl` (1,599,871 tris, 14 shells, 785 intersecting pairs, volume
> 4378.087446 mm³, sha256 `36a599da…13df`).
>
> Objective (PLAN D-F16-1, provisional target D-F16-7): `fettle repair --deep` on the
> owlbear cub reaches a **truly clean** state — exit 0, `repaired`, 0 remaining, strict
> watertight (0 boundary/NM edges/NM vertices/inconsistent/degenerate/duplicate), **0
> intersecting pairs** on the tester's independent `pair_probe`, kernel validate OK, volume
> within 0.1 % of 4378.087446 mm³ (4.378 mm³, to be re-ruled with the memo), deterministic,
> re-repair → `checked` 0 actions, deep rounds ≤ 5; normal repair at least as good as
> baseline (no new blocking class, pairs ≤ 960, honest if still partial). History the
> owner remembers: phase 3.8-fix7 `--deep` exited 0 `repaired` with a skipped pair check;
> its output (`owlbear_repaired.stl`, sha `b4a92c1e…`) measures 1,055 pairs on today's ruler.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Probes | `tools/verify/phase3_fix16_probes.py` | written (R1) |
| Gate (`--stage baseline\|after`) | `tools/verify/phase3_fix16_gate.py` | written; baseline PASS (exit 0) as negative self-test; `--resume`, `--reuse-probes`, `--reuse-fixtures`, `--vol-tol-pct`, `--allowed-deltas` for R3 |
| Baseline evidence | `tools/verify/results/phase3-fix16/baseline/` | DONE at `940b7bf`: gate PASS — negative self-test 7/7, fixtures 0 deltas, corpus identical, checks PASS (374 tests / SPDX 111/0 / docs 27/27) |
| R3 evidence | `tools/verify/results/phase3-fix16/after_r3/` | PENDING (R3) |
| This report | `docs/phase3-fix16/VERIFICATION.md` | baseline filled; R3 pending |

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

## 3. After-fix verification (R3)

PENDING — engineer fix lands after the research memo is ruled.

## 4. Findings

None yet.

## 5. Verdict

**IN PROGRESS — baseline recorded.** At `940b7bf` the gate passes as the designed negative
self-test: `--deep` on the owlbear cub ends exit 1 after 3 rounds `no_progress` with 12 NM
vertices and 975 intersecting pairs (own `pair_probe`) remaining, re-repair is not clean,
and exactly the seven target-state checks fail while every control —
ship unchanged, dragon unchanged, fix7-output ruler recorded (1,055 pairs), fixtures and
corpus identical, hygiene 374 tests — passes. The owlbear true-clean target (D-F16-1/7) is
measured and open; R2 implements the ruled research recipe and R3 re-runs
`phase3_fix16_gate.py --stage after` at the candidate pin (volume tolerance re-ruled with the
memo; `--allowed-deltas` only for ruled fixture changes such as the owlbear raw/deep pairs).
