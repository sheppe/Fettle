# Phase 3.8-fix 8 (phase3-fix15) — Independent verification (R15-T3): DR-F14-1 local seam remesh

> **Status: R1 baseline recorded at `400fca3`; R2/R3 pending (engineer fix not yet landed).**
> Gate `--stage baseline`: **PASS**, negative self-test **OK** (10/10 clean-state acceptance
> checks fail as designed, 15 controls/regression checks pass, fixtures identical to the
> fix14-final reference, corpus 321 unchanged, hygiene 364 tests / SPDX 109/0 / docs 27/27).
>
> Scope (PLAN.md, D-F15-1…8): after the local seam remesh lands, `fettle repair` on the
> owner ship `DnD_-_Ship_2.stl` must reach the **clean** state — normal repair exit 0,
> status `repaired` (+ the 362 thin-wall advisory), 0 blocking, 0 intersecting pairs
> (independent `pair_probe`), 0 non-manifold vertices, 0 boundary/non-manifold/inconsistent
> edges, 0 degenerate/duplicate faces, strict watertight, |ΔV| ≤ 0.01% of 690,938.503316
> (69.09385 mm³), 3 shells with the two small shells (681.16 / 681.17 mm³) intact within
> 0.01 mm³, deterministic, STL-roundtrip durable, ≤ 10 s wall (D-F15-5), idempotent;
> `--deep` on the repaired output a clean no-op; `--deep` on the original also clean.
> Safety (D-F15-2): never worse — no new pairs, no broken strictness, no deleted shell,
> never a fabricated clean verdict; a failed zone remesh rolls back. Negative-result
> protocol (D-F15-6): if no safe general mechanism exists the phase closes docs-only.
> Right-sized verification (D-F15-7): this phase's probes + touched tests + owner fixtures
> (ship, dragon, owlbear, cube, cavities) + generated corpus 321 + cheap hygiene; no
> earlier fix gates.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Independent probes | `tools/verify/phase3_fix15_probes.py` | written + run at `400fca3` (25 checks) |
| Gate (`--stage baseline\|after`) | `tools/verify/phase3_fix15_gate.py` | written + run at baseline: PASS (exit 0); `--resume`, `--reuse-fixtures`, `--allowed-deltas` for R3 |
| Baseline evidence | `tools/verify/results/phase3-fix15/baseline/` | DONE at `400fca3`: gate PASS — negative self-test OK (10/10 expected fails), fixtures 0 deltas, corpus identical, checks PASS |
| R3 evidence | `tools/verify/results/phase3-fix15/after_r2/` | PENDING (R3) |
| This report | `docs/phase3-fix15/VERIFICATION.md` | baseline filled; R3 pending |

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

## 3. After-fix verification (R3)

PENDING — engineer fix lands in R2.

## 4. Findings

None yet (R1 baseline).

## 5. Verdict

**IN PROGRESS — baseline recorded.** At `400fca3` the gate passes as the designed negative
self-test: the owner ship is only `partially_repaired` (29 → 25 pairs, 12 → 6 NM vertices,
`--deep` 2 rounds `no_progress`, not idempotent, `--deep` on the partial output not a clean
no-op) and exactly the ten clean-state acceptance checks fail while all controls, regression
fixtures (dragon / owlbear / cube / cavities) and the 321-case corpus are unchanged from the
fix14 final state. R3 will re-run `phase3_fix15_gate.py --stage after` at the engineer's
candidate pin (`--allowed-deltas` for ruled changes only); the final verdict is **PASS**
only when every acceptance check passes (or, per D-F15-6, the phase closes on a documented
negative result with no code change).
