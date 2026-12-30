# Phase 3.8-fix 7 (phase3-fix14) — Independent verification (DR14-T3)

> ## R2 verdict — **PASS at `8ee9867`** (final code pin; 0 open P0/P1/P2)
>
> Verified at the final pin by clean-archive rebuild (`fettle` `93315871…`, `fettle-app`
> `609c59cf…`) and `phase3_fix14_gate.py --stage after` → **exit 0**: probes **58/58 PASS**,
> fix13 re-baseline PASS (owlbear 960 / 975, dragon 1,401 unchanged), corpus sweep 321 identical
> (0 deltas), checks PASS (364 workspace tests, SPDX 109/0, docs 27/27, fmt/clippy/layers/
> license/release build/static audit). **F14-2 CLOSED**: owner ship normal + deep carry
> `thin_walls` 362 areas (min 0.01, threshold 0.8) and the suffix `Warning: thin walls —
> thinnest 0.01 mm < 0.8 mm.` in the Result sentence — order verdict → `Mesh is NOT watertight.`
> → thin suffix → deep `Note:` clause; `notes[]` holds `deep_repair_no_progress` only (no
> `warnings[]` duplicate). **D-F14-10 scope**: closed mesh with residual NM vertices gets the
> advisory (owner, `bowtie_thin` 2 areas, `closed_pin_thin` 1 area 0.03 mm, owlbear raw deep
> 223); open/edge-manifold shapes do not (`thickness_ready` truth table 11/11 from the tester's
> own `pair_probe --predicate-check`; owlbear raw normal has 8 boundary edges → suppressed);
> clean thick box has none. **No drift vs R1**: pairs 29 → 25, NM 12 → 6, volumes, `deep`
> object, budget stops identical. Residuals (not findings): 25 pre-existing seam pairs and
> 6 unsplit bowtie vertices reported honestly; DR-F14-1 follow-up; owlbear re-baseline
> documented (D-F14-9).
>
> **History**: baseline `9cfd001` — negative self-test OK (9/9 reported-symptom checks fail,
> 36 controls pass). R1 at `d08c355` — **NOT PASS**, 1 open P1 (F14-2; F14-1/F14-3 closed in
> `d08c355`). R2 at `8ee9867` — F14-2 fixed by `thickness_ready(d)` (D-F14-10): **PASS**.
>
> Scope: (PLAN D-F14-1…6, D-F14-7…11, right-sized verification D-F14-5) — the owner ship-model
> report: normal repair split 12 bowtie vertices and added 28 pairs (29 → 57); `--deep` stopped
> after 1 round (`deep: {rounds: 1, watertight: true}`) with blocking pairs remaining and no
> explanation. R1 verified **D-F14-3** (deep-loop honesty: round clean only when strict
> topology AND checked self-intersections == 0; signature includes pairs; `deep.rounds` all
> executed rounds; additive `deep.stopped ∈ {clean, no_progress, round_budget, time_budget}`;
> `deep.watertight` = strict topology flag; one honest `Note:` sentence; verdict stays partial),
> **D-F14-4** (bowtie split validates each candidate against the pair checker; never adds a
> pair; leave unsplit honestly; mixed copy per UX §2) and **D-F14-8** (partial outcomes,
> `partially_repaired` on real progress). R2 verified **D-F14-10** (`thickness_ready` = strict
> minus the NM-vertex term; both thickness gates) and **D-F14-11** (arithmetic unchanged; UX
> check 96/97 amended to the mixed outcome). R1's 25 pre-existing seam pairs stay the honest
> research-gated residual (D-F14-7, DR-F14-1; no geometry fix this phase).
>
> Independent of the engineer's diff: every check derives from the owner complaint, the PLAN
> rulings and the shipped UX copy, measured with the tester's own `pair_probe` and CLI/JSON
> output (never copied from coordinator or engineer tables).

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Probes | `tools/verify/phase3_fix14_probes.py` | DONE |
| Gate | `tools/verify/phase3_fix14_gate.py` (`--stage baseline\|after`) | DONE |
| Independent pair/predicate probe | `tools/verify/pair_probe/` (+ `--pairs-out` raw pair/vertex-bit dump; R2: `thickness_ready` fields + `--predicate-check` truth table) | DONE — `1e74728c…` (baseline/R1); `7c26ebfd…` (R2, pair counting unchanged) |
| Baseline evidence | `tools/verify/results/phase3-fix14/baseline/` | DONE — gate PASS (negative self-test OK, 9/9 symptom checks fail, controls pass; hygiene 350 tests / SPDX 108/0 / docs 27/27) |
| After-R1 evidence | `tools/verify/results/phase3-fix14/after_r1/` | DONE at `d08c355`: gate FAIL (1 check: F14-2) — probes 44/45, fix13_rebaseline PASS, corpus PASS (0 deltas), checks PASS (359 tests / SPDX 108/0 / docs 27/27), UI capture |
| After-R2 evidence | `tools/verify/results/phase3-fix14/after_r2/` | DONE at `8ee9867`: **gate PASS exit 0** — probes 58/58, fix13_rebaseline PASS, corpus PASS (0 deltas), checks PASS (364 tests / SPDX 109/0 / docs 27/27), UI capture |
| This report | `docs/phase3-fix14/VERIFICATION.md` | FINAL — **PASS at `8ee9867`** (F14-2 closed; 0 open P0/P1/P2) |

## 1. Method

- Scratch: `/home/sheppe/.hermes/cache/scratch/fettle-fix14/tester/` (owner copy in
  `fixtures/DnD_-_Ship_2.stl`, sha256 pinned; never committed).
- Independent measurements: `tools/verify/pair_probe <stl> --cap 200000 [--pairs-out F]`
  (own tool, ungated `fettle_geom::find_intersecting_pairs` + `diagnose`; `--pairs-out` dumps
  the raw `[(face_a, face_b)]` list with the f32-bit vertex coordinates of every face, so
  "pair touches a vertex that did not exist before" is computed from geometry, not from the
  report). Every count in this file is from `pair_probe`, an `fettle` stdout line, or the
  JSON report of the same run — never copied from the coordinator or engineer tables.
- `phase3_fix14_probes.py` writes `<probe>.json` per probe and `summary.json`; the gate
  evaluates them (`evaluate_probes`) and at `--stage baseline` asserts the **negative
  self-test**: the 9 reported-symptom checks must FAIL and every other check must PASS.

## 2. Baseline — code pin `9cfd001` (= fix13 code `919e0e3`), clean `git archive` build

### 2.1 Pin and build

`git archive 9cfd001` → `tester/base_src`, `cargo build --release -p fettle-cli`
(1m06s, exit 0) → `tester/base_pin/fettle` sha256
`7489447036c0eefed28ce15ee7492662f3b85b56ce85dcba5cedef1fd2b70220`.
`pair_probe` sha256 `1e74728c…` (same binary used for baseline and after; pair counting is
independent of the repair code under test).

### 2.2 Owner raw facts (P1) — `baseline/probes/owner_raw.json`

`pair_probe` on the raw owner STL (sha256 `8caa4f02…e670` match): **24,918 tris, 11,799 verts,
3 shells** (20,050 + 2,436 + 2,432), **12 non-manifold vertices**, **29 intersecting pairs**
(37 distinct faces, not capped), volume **690,938.503316 mm³**, boundary 0 / NM edges 0 /
inconsistent 0 / degenerate 0 / duplicate 0, `diag.watertight true`, `strict_watertight false`
(the bowtie vertices make it non-strict).

### 2.3 Normal repair at the baseline pin (P2) — `baseline/probes/owner_normal.json`

`fettle repair owner.stl -o out.stl --json rep.json` → **exit 1**, `partially_repaired`,
wall 1.65 s:

- **pairs 29 → 57** (own `pair_probe` on the written STL; report `post.self_intersections 57`,
  detail `{found_pairs: 29, intersecting_pairs: 57}`) — the `split_bowtie_vertices ×12`
  action adds **28 new pairs**.
- non-manifold vertices 12 → 0 (split of 12), actions `[split_bowtie_vertices 12]`, volume
  690,938.503316 → 690,938.509336 (+0.006 mm³), 24,918 tris.
- exact copy: `Found 29 self-intersections (blocking) — faces pass through each other.` ·
  `Could not fix: 29 found, 57 remain after repair (blocking) — intersecting triangle pairs
  changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces
  in a modelling tool or run deep repair.` · `Found 12 non-manifold vertices (blocking) …` ·
  `Fixed: separated 12 bowtie vertices into independent surface fans (small inward offset so
  the split survives STL export).` · `Result: Partially repaired — 2 found, 1 fixed, 1
  remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning:
  thin walls — thinnest 0.01 mm < 0.8 mm.`
- thin walls 362 kept as warning; issues: self_intersections blocking unfixed 57,
  nonmanifold_vertices blocking fixed 12, disconnected_pieces unchanged 3, thin_walls
  unchanged 362.

### 2.4 Deep repair at the baseline pin (P3) — `baseline/probes/owner_deep.json`

`fettle repair owner.stl --deep` → **exit 1**, `partially_repaired`, wall 2.11 s,
`deep: {"rounds": 1, "watertight": true, "elapsed_s": 0.842}` — **one round, no `stopped`
field, no no-progress sentence, pairs 29 → 57**, same `Result:` line as normal repair.
JSON report identical result (`issues_found 2, fixed 1, remaining 1`).

### 2.5 Budget controls at the baseline pin (P5)

- `--deep --max-rounds 1`: exit 1, `partially_repaired`, `deep {rounds 1, watertight true}`,
  no `stopped` field (2.0 s).
- `--deep --max-time 1`: exit 1, `partially_repaired`, `deep {rounds 1, watertight true}`,
  no `stopped` field (2.0 s).

### 2.6 Synthetic fixtures (P4/P6) — generated deterministically by the probes script

| Fixture | tris | sha256 (short) | raw facts (pair_probe) | baseline repair |
|---|---|---|---|---|
| `clean_box` (10 mm cube) | 12 | `e4737ab140bdabe9` | strict, 0 pairs, 1000 mm³ | exit 0 `clean`, `Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`; deep same, `deep {rounds 1, watertight true}` |
| `bowtie_clear` (two tets sharing the origin, clearance) | 8 | `2280c6873ba49c9f` | 1 NM vertex, 0 pairs, wt true | exit 0 `repaired`, split 1, pairs 0→0, NM 0 |
| `bowtie_thin` (two single-shell C-prisms sharing the corner (0,0,0); each has a thin slot spanning the inward-offset zone of the smallest ladder step; see probe docstring) | 56 | `779400c7a408b8a8` | 1 NM vertex, 0 pairs, 1999.95 mm³, wt true | **exit 1 `partially_repaired`, split 1, pairs 0 → 6** (`Found 1 non-manifold vertex …` / `Fixed: separated 1 bowtie vertex …`; self_intersections blocking unfixed 6) |
| `pinch_3fan` (three tets sharing the origin) | 12 | `b0101c0e5ba7ecb8` | 1 NM vertex, 0 pairs, wt true | exit 0 `repaired`, split 1, pairs 0→0, NM 0 |
| `cross_bowtie` (slab through a box = 8 pre-existing pairs + separate bowtie) | 32 | `f2c819ca2c358b4d` | 8 pairs, 1 NM vertex | exit 0 `repaired` — the crossing is merged (overlapping shells union) and the bowtie split: pairs 8→0, NM 0 |

`bowtie_thin` is the minimal reproduction of the owner symptom in a synthetic single-shell
fixture: at the baseline the split's smallest inward offset (0.25 ladder step, measured moved
vertex `(−0.00069763, −0.00045897, −0.00022949)` = `s0·(−0.805,−0.530,−0.265)`) drags the
corner dent into the slot walls of its own shell → +6 pairs. `cross_bowtie`'s crossing is
resolved by the repair's overlapping-shell merge, so it is a weaker control (no growth still
asserted).

### 2.7 Generated-corpus sweep at the baseline pin (P7) — `baseline/corpus_sweep.json`

`python3 tools/verify/phase3_fix8_corpus_sweep.py --corpus corpus/generated/cases --label
baseline` — **321 STL cases** swept (manifest lists 340 entries; 321 `*.stl` files on disk),
5.1 s, exit 0, all exit codes 0, no timeouts/errors:
status histogram **`clean 26 · checked 20 · repaired 250 · flagged 25`**, no
zero-remaining-nonwatertight cases, no partial-with-zero-remaining.

### 2.8 Negative self-test (gate `--stage baseline`) — **OK**

`phase3_fix14_gate.py --stage baseline` → probes step FAIL (expected), corpus sweep PASS,
hygiene checks PASS (§2.9) → `negative_selftest.ok true`: the 9 expected-fail checks:

`owner_normal_pairs_no_growth` (29→57), `owner_deep_rounds_ge2_on_residual` (rounds 1),
`owner_deep_stopped_no_progress` (`stopped` absent), `owner_deep_no_progress_sentence` (no
sentence), `owner_deep_pairs_no_growth` (29→57), `budget_max_rounds_stopped`,
`budget_max_time_stopped`, `clean_box_deep_stopped_clean`, `bowtie_thin_no_new_pairs`
(0→6) — all FAIL; all other probe checks (raw facts, copy, honesty, controls: bowtie_clear,
pinch_3fan, cross_bowtie, clean box, volumes, strictness) PASS. Gate exit 0 iff the
negative self-test holds; `baseline/gate.json` records `expected_fail_at_baseline`.

### 2.9 Baseline hygiene checks — `baseline/gate.json` `steps.checks`

Run in the clean `git archive 9cfd001` tree (`base_src`; the repo working tree had the
engineer's R1 edits in flight, so the gate's `--checks-root` points at the clean tree; the
untracked `corpus/` dir is symlinked in for check_docs' referenced-files check):
**PASS (188.5 s)** — fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **108 files /
0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **350 passed / 0 failed / 0
ignored** ✓, release build ✓, static audit ✓. Baseline gate run: probes step 47 checks,
38 pass / **9 fail = exactly the expected-fail list**; `negative_selftest.ok = true`;
`GATE PASS` (exit 0) = the negative self-test holds.

## 3. R1 expectations (from the rulings, not from the engineer's diff)

- D-F14-3: deep clean only when strict topology **and** checked self-intersections == 0 (unchecked →
  strict topology as before); no-progress signature includes the pair count; `deep.rounds` counts
  all rounds incl. the final no-progress one; additive `deep.stopped ∈ {clean, no_progress,
  round_budget, time_budget}`; `deep.watertight` = strict flag only; on a no-progress stop with
  blocking residual one sentence `Note: deep repair stopped after {rounds} round{s} — no further
  progress: {residual}` through the shared builder (CLI == dialog == status, JSON `notes[]`
  `deep_repair_no_progress`); verdict stays partial.
- D-F14-4: bowtie split validates each candidate offset against the pair checker (face-id pairs,
  no pair the pre-split mesh did not already have); if no candidate qualifies leave the vertex
  unsplit; never increase the pair count; mixed copy per UX_DELTA §2; action count = vertices
  actually split.
- D-F14-8 (after R1-ruling): mixed outcome → NM issue outcome `partial` with
  `{separated, remaining}`; decreased pair count → self_intersections outcome `partial`;
  status `partially_repaired` when blocking remains and any issue is `partial`/`fixed`.
- D-F14-2: honesty invariants unchanged (never Repaired while blocking; one sentence for
  CLI/dialog/status; thin-wall warnings stay advisory); D-F14-7: the pre-existing pairs stay an
  honest blocking residual in R1 (no geometry fix this phase); D-F14-9: fix13 owlbear raw numbers
  may shift (re-baseline), dragon expected unchanged.

## 4. After-R1 verification (DR14-T2) — engineer code pin `d08c355` — **R1 NOT PASS: F14-2 open**

### 4.1 Pin and build

Engineer R1 commits: `d09d076` (`fix(repair): deep no-progress honesty + pair-validated bowtie
split (DR14-T2)`) + `d08c355` (`fix(repair): D-F14-8 partial-progress verdict and self-pair
outcome (DR14-T2)`), collected at `f5e20a2` (pin `d08c355`, `git diff d08c355 HEAD -- crates`
empty at verification; report `docs/phase3-fix14/ENGINEER_R1_REPORT.md`). Built from clean
`git archive d08c355` (`tester/after_r1_src2`, 2m30s, exit 0):

| Binary | sha256 |
|---|---|
| `after_r1_pin2/fettle` | `47766d993f1e5da790a6254dfe137a6a7d5ce45fc897227ce0d1f9e44c3369f6` |
| `after_r1_pin2/fettle-app` | `55426d010a457cda06b0ef72188ac1cefb5772a717813a83f51273ec3385a2a6` |
| `pair_probe` (same as baseline) | `1e74728c…` |

An intermediate pin `d09d076` was also built and probed (fettle `3dceb67…`): it exposed F14-1
(status derivation D-F14-8 not yet implemented) and F14-3 (deep NM copy) — both fixed in
`d08c355` (below). All after-R1 evidence in `after_r1/` is for `d08c355`.

### 4.2 Probes at `d08c355` (`after_r1/probes/summary.json`, 8.2 s)

| Probe | Exit | Wall s (base) | Verdict | Pairs in → out (base) | NM 12→ | `Result:` / deep |
|---|---|---|---|---|---|---|
| `owner_normal` | 1 | 1.36 (1.65) | `partially_repaired` (`partially_repaired`) | **29 → 25** (29 → 57) | 12 → **6** | `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight.` — **no** `Warning: thin walls …` (F14-2) |
| `owner_deep` | 1 | 2.33 (2.11) | `partially_repaired` | 29 → 25 (29 → 57) | 12 → 6 | `deep {rounds: 2, watertight: false, elapsed_s: 1.316, stopped: "no_progress"}` → same Result + ` Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.` |
| `owner_deep_max1` | 1 | 1.71 | `partially_repaired` | 29 → 25 | 12 → 6 | `deep {rounds: 1, watertight: false, stopped: "round_budget"}` (no stop note) |
| `owner_deep_time1` | 1 | 2.02 | `partially_repaired` | 29 → 25 | 12 → 6 | `deep {rounds: 1, watertight: false, stopped: "time_budget"}` |
| `clean_box_repair` | 0 | 0.004 | `clean` | 0 → 0 | — | `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` |
| `clean_box_deep` | 0 | 0.003 | `clean` | 0 → 0 | — | `deep {rounds: 1, watertight: true, stopped: "clean"}`, no note |
| `bowtie_clear` | 0 | 0.003 | `repaired` | 0 → 0 | 1 → 0 | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` |
| `bowtie_thin` | 1 | 0.004 | `could_not_repair` | **0 → 0** (0 → 6) | 1 → 1 | split refused (all ladder candidates cross the slot wall → vertex left unsplit): `Could not fix: 1 non-manifold vertices (blocking) — fans were not separated (1 remain). …`, `Result: Could not repair — 1 found, 0 fixed, 1 remaining (non-manifold vertices). Mesh is NOT watertight.` |
| `pinch_3fan` | 0 | 0.003 | `repaired` | 0 → 0 | 1 → 0 | `Result: Repaired — 1 found, 1 fixed, 0 remaining. Mesh is watertight.` |
| `cross_bowtie` | 0 | 0.004 | `repaired` | 8 → 0 (8 → 0) | 1 → 0 | merge resolves the slab crossing + bowtie split; pairs 0 |

**D-F14-4 / D-F14-8 verified on the owner file:** pairs **29 → 25** (0 new face pairs — the
surviving 25 are pre-existing face pairs, 4 pre-existing pairs resolved; `pair_probe` agrees),
NM **12 → 6** (`split_bowtie_vertices ×6` action; `detail {separated: 6, remaining: 6}`; mixed
UX §2 sentence exact in JSON, CLI, dialog), `self_intersections` issue = `partial` (count 25,
`detail {found_pairs: 29, intersecting_pairs: 25}`, copy `Could not fix: 25 self-intersections
(blocking) — 4 of 29 intersecting triangle pairs resolved; 25 remain. …`), NM issue = `partial`,
`found = fixed + remaining` arithmetic `2 = 0 + 2` (both partial), verdict/status
`partially_repaired`, exit 1, never `Repaired`/`Checked`; volume 690,938.503 → 690,938.509
(+0.006 mm³, 24,918 tris); output not strict (6 NM remain).
**D-F14-3 verified:** deep `rounds 2` (`elapsed_s 1.316`), `stopped "no_progress"`,
`watertight false` == strict topology flag (not a clean claim), `notes[]` =
`deep_repair_no_progress / info` with the exact sentence, appended to the stdout Result line
(`… Mesh is NOT watertight. Note: deep repair stopped after 2 rounds — no further progress: 25
self-intersections (blocking) and non-manifold vertices remain.`), no duplicate warning; no
`deep_repair_no_progress` note for the clean control or the budget stops; `--max-rounds 1` →
`round_budget`, `--max-time 1` → `time_budget` (exit 1, valid JSON, no crash, rounds 1).
**Controls:** clean box clean (repair + deep `stopped clean`); `bowtie_clear`, `pinch_3fan`
split clean; `cross_bowtie` 8 → 0.

**Probe checks: 44 / 45 PASS.** The single failure is `owner_normal_thin_walls_kept` (F14-2):
no `thin_walls` issue in the report (baseline: 362), no `Warning: thin walls — thinnest 0.01 mm
< 0.8 mm.` suffix in the Result sentence (baseline had it) — the repair thickness pass runs
only on strict topology and the mixed output keeps 6 NM vertices.

### 4.3 Gate at `d08c355` (`after_r1/gate.json`) — **GATE FAIL (exit 1): 1 check**

| Step | Result | Measured |
|---|---|---|
| `probes` | **FAIL** (8.2 s) | 45 checks, 44 pass, **1 fail: `owner_normal_thin_walls_kept`** (F14-2) |
| `fix13_rebaseline` | **PASS** | 10/11 probes re-run at the pin (781 s); only owlbear raw moved (see 4.4); dragon unchanged; honesty invariants ok (pairs ≤ recorded fix13-after reference, never Repaired/Checked with pairs); evaluated via `--reuse-fix13` on the same-binary summary (sha-checked) after fixing a tester-side predicate bug (the invariant had compared post pairs to the *raw* input, but owlbear raw legitimately grows vs 785 by design) |
| `corpus_sweep` | **PASS** (1.3 s) | 321/321, **histogram identical to baseline** (`clean 26 · checked 20 · repaired 250 · flagged 25`), **0 deltas**, 0 timeouts/errors, no zero-remaining-nonwatertight, no partial-with-zero-remaining |
| `checks` | **PASS** (301.8 s) | fmt ✓, clippy ✓, layers ✓, license ✓, SPDX **108/0** ✓, docs **27/27** ✓, workspace tests **359 passed / 0 failed / 0 ignored** (+9 new: 5 bowtie-split validation tests, 4 deep-loop tests) ✓, release build ✓, static audit ✓ (clean `git archive d08c355` tree, untracked corpus symlinked for check_docs) |

### 4.4 fix13 re-baseline at the fix14 pin (D-F14-9) — `after_r1/fix13_probes/`

Targeted fix13 probes re-run with the `d08c355` binary (same owner fixtures, same `pair_probe`):

| probe | fix13 after (`919e0e3`) | at `d08c355` | cause |
|---|---|---|---|
| `dragon_raw` / `dragon_repaired` / `dragon_raw_deep` | 1,401 → 1,401 each | **unchanged** (1,401 → 1,401; NM 5 → 0; deep rounds 2 + exact note `…1401 self-intersections (blocking) remain.`) | 5/5 split candidates accepted |
| `owlbear_raw` (normal) | 785 → 1,020; NM 24 → 0; split 20; `Partially repaired — 8 found, 6 fixed, 2 remaining` | **785 → 960; NM 24 → 12; split 8** (pinch 7 unchanged; fill 116); `Partially repaired — 8 found, 5 fixed, 3 remaining (open holes, self-intersections, non-manifold vertices). Mesh is NOT watertight.` | D-F14-4: vertices with no pair-safe ladder candidate stay unsplit (bowtie split validation) |
| `owlbear_raw_deep` | 785 → 1,035; NM 24 → 0; rounds 2 stopped no_progress | **785 → 975; NM 24 → 12; rounds 3**, `stopped "no_progress"`, deep watertight false; Result `… 8 found, 6 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Note: deep repair stopped after 3 rounds — no further progress: 975 self-intersections (blocking) and non-manifold vertices remain.` | same |
| `owlbear_repaired` | 1,055 → 1,055 | unchanged (1,055 → 1,055) | no NM vertices |
| `cube_spike_120k`, cavity probes, inverted, clean cube | 6, 0/4,110.054/31,363.279, 0 | unchanged | — |

### 4.5 Real-pointer capture on `:20` (`after_r1/ui/` — 9 PNGs + README)

Owner `DnD_-_Ship_2.stl` (via `.fettle` wrapper) in the `d08c355` app: `Modify ▸ Repair`
(synchronous) → `Repair report — "DnD_-_Ship_2"`: `Before/After: 24,918 tris, not watertight,
volume 690,938.5 mm³`; `Found 29 self-intersections (blocking) …`; `Could not fix: 25
self-intersections (blocking) — 4 of 29 intersecting triangle pairs resolved; 25 remain. …`;
`Found 12 non-manifold vertices (blocking) …`; `Could not fix: 12 non-manifold vertices
(blocking) — separated 6 of 12; 6 still have touching fans after export. …` (UX §2);
`Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold
vertices). Mesh is NOT watertight.`; `Try deep repair (slower)` + `Close`; busy card
`Deep repairing… 2/5 rounds · 0.8 s`; deep dialog Result ends with the exact
`Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections
(blocking) and non-manifold vertices remain.`; `Close` → status bar shows the same
`Result: Partially repaired — …` sentence (visually truncated per UI-T4). CLI == dialog ==
status sentence; app and CLI numbers equal (Found 29, 25 remain, 12/6 NM — no ±1 difference at
this pin). **No thin-wall line anywhere** (F14-2). README in that directory has coordinates.

### 4.6 Findings at R1

| ID | Severity | Status | Summary / evidence |
|---|---|---|---|
| F14-1 | P1 | **CLOSED at `d08c355`** (was open at `d09d076`) | D-F14-8 not implemented at `d09d076`: ship verdict `could_not_repair`, `self_intersections` outcome `unfixed` although 29 → 25. Fixed in `d08c355` (`progressed = fixed>0 || any partial`): verdict `partially_repaired`, si outcome `partial`; probes + dialog confirm |
| F14-3 | P2 | **CLOSED at `d08c355`** (was open at `d09d076`) | deep report `issues[]` used the old deep fallback copy `Could not fix: 12 non-manifold vertices (blocking) — 6 vertex/vertices still have touching fans after deep repair. …` (dialog showed it). Fixed in `d08c355`: deep NM item uses the UX §2 mixed sentence (probe JSON + `08_deep_bottom.png`) |
| **F14-2** | **P1 OPEN** | **open at `d08c355` — blocks R1 PASS** | **Thin-wall advisory dropped on the mixed owner outcome.** Baseline `9cfd001`: ship report had `thin_walls` (362 areas) + `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` in the Result/JSON/issues/dialog. At `d08c355`: no thin-wall pass (repair thickness pass runs only on strict topology; the mixed output keeps 6 NM vertices) → no `thin_walls` issue, no `Warning: thin walls …` suffix, dialog has no `Found 362 thin-wall areas …` line. UX_DELTA check 96 expects `Found 362 thin-wall areas (warning) …` + the Result suffix at this pin; D-F14-2 says thin-wall warnings stay advisory. Engineer report Q2 asks for a ruling. Repro: `after_r1/probes/owner_normal.json` (`thin_walls` issue absent; Result line without suffix), `after_r1/ui/04_dialog.png`. **Disposition needed:** either repair computes the thin-wall advisory despite remaining NM vertices (then this check passes), or the coordinator/UX rule that the owner thin-wall warning is conditional on full split and amend check 96 — then the test check is relaxed accordingly with the ruling cited |

Residual (not a finding, per D-F14-7): the 25 (was 29) pre-existing pairs at the seam clusters
remain the honest blocking residual (R2 research-gated, DR-F14-1); the 6 unsplit bowtie
vertices are the honest D-F14-4 result; no geometry fix expected in R1.

### 4.7 Status after R1

- D-F14-3 deep-loop honesty (rounds 2, `stopped no_progress`, exact sentence, `watertight` =
  strict flag, budgets, clean control): **PASS**.
- D-F14-4 pair-validated bowtie split (29 → 25, 0 new pairs, NM 12 → 6 mixed, `bowtie_thin`
  refuses cleanly, controls unchanged): **PASS**.
- D-F14-8 mixed status/outcomes: **PASS** at `d08c355`.
- D-F14-9 re-baseline (owlbear 960/975, dragon unchanged) and corpus unchanged: **PASS**.
- **F14-2 thin-wall advisory: OPEN (P1)** → **R1 verdict NOT PASS** pending fix or ruling.

## 5. After-R2 verification (final code pin `8ee9867`) — **PASS**

### 5.1 Pin, diff, build

Final code pin **`8ee9867`** — `fix(repair): thin-wall advisories on closed meshes with residual
bowtie pins (DR14-T2 R2)` (parent `ca3c0c2`); above it only docs (`058659b` engineer R2
collected + R2 briefs, `a4ed30b` UX R2 PASS). `git diff 8ee9867 HEAD -- crates` empty at
verification start. Diff of the pin (read from `git show 8ee9867`): `crates/geom/src/diagnose.rs`
(+`thickness_ready(d)` + `thickness_ready_truth_table` unit test), `crates/geom/src/lib.rs`
(export), `crates/repair/src/lib.rs` (normal thickness gate `&& thickness_ready(&post)`),
`crates/repair/src/deep.rs` (deep gate), `crates/repair/tests/thin_walls_thickness_ready.rs`
(new, 4 tests), `docs/phase3-fix14/ENGINEER_R2_REPORT.md` (0 bytes — empty file, docs nit, see
5.7). Nothing else changed: verdict/status/strict_post/arithmetic/done predicate untouched.

Build from clean `git archive 8ee9867` (`tester/after_r2_src`, `cargo build --release -p
fettle-cli -p fettle-app`, 2m37s, exit 0):

| Binary | sha256 |
|---|---|
| `after_r2_pin/fettle` | `93315871c74d4fa8336890f5e44cc6bc305c9ecc45500daf32213347529d738d` |
| `after_r2_pin/fettle-app` | `609c59cf147737b4077af4035dc899d28e542a4e0c092e46a7100cf5b0fd0ad7` |
| `pair_probe` (extended: `thickness_ready` fields + `--predicate-check`) | `7c26ebfd4d002198d872adc31eabd537b344cfd1a313886b01f3b260f3d3b9bd` |

`pair_probe` extension: every probe JSON now carries `thickness_ready` (library fn) and
`thickness_ready_expr` (tester's inline copy of the predicate — must agree), and
`pair_probe --predicate-check` prints an 11-row truth table over synthetic `Diagnostics`.
Pair counting code untouched (owner raw still 29 pairs, 24,918 tris, 12 NM vertices).

### 5.2 F14-2 CLOSED — owner ship normal + deep carry the thin-wall advisory (`after_r2/probes/`)

| | normal (`owner_normal.json`) | deep (`owner_deep.json`) |
|---|---|---|
| exit / verdict / wall | 1 / `partially_repaired` / 1.37 s | 1 / `partially_repaired` / 2.42 s |
| pairs in → out (own probe) | 29 → **25** (unchanged from R1) | 29 → **25** |
| NM vertices pre → post | 12 → **6** | 12 → **6** |
| volume mm³ | 690,938.509 (Δ +0.006) | 690,938.509 |
| `deep` object | — | `{rounds: 2, watertight: false, elapsed_s: 1.325, stopped: "no_progress"}` |
| `thin_walls` issue | **warning, unchanged, count 362**, detail `{areas: 362, min_thickness_mm: 0.01, threshold_mm: 0.8}`, found `Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` | **same (362 / 0.01 / 0.8)** |
| other issues | self_intersections blocking partial 25 `{found_pairs: 29, intersecting_pairs: 25}`; nonmanifold_vertices blocking partial 12 `{remaining: 6, separated: 6}`; disconnected_pieces warning unchanged 3 | same |
| `result` | found 2 = fixed 0 + remaining 2 (both partial); warnings 2 (disconnected + thin) | same |
| `notes[]` / `warnings[]` | `[]` / `[]` | `[deep_repair_no_progress, level info]` only / `[]` (no duplicate) |

Exact Result sentences (stdout, byte-compared by the gate):

- normal: `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- deep: `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.`

Order verified: verdict sentence → `Mesh is NOT watertight.` → thin suffix → deep `Note:`
clause (`owner_deep_suffix_order`); thin advisory is an `issues[]` warning, never in
`warnings[]`; `issues_found = fixed + partial + unfixed + flagged` = 2 = 0 + 2 holds; exit codes
unchanged (ship 1; clean box 0). Budget stops keep the thin suffix and no stop note:
`--max-rounds 1` → `rounds 1, stopped "round_budget"` (1.75 s); `--max-time 1` → `rounds 1,
stopped "time_budget"` (2.05 s).

### 5.3 D-F14-10 predicate scope — `thickness_ready(d)` verified independently

**Truth table (tester's own binary, `pair_probe --predicate-check`, 11/11 ok; library fn and
inline expression agree on every probe output):**

| case | thickness_ready | strict_watertight |
|---|---|---|
| valid (12 tris, volume 1) | true | true |
| `non_manifold_vertices = 1` | **true** | false |
| NM vertex + 5 self-intersection pairs | true | false |
| self-intersection pairs only | true | true |
| triangles = 0 | false | false |
| boundary_edges = 1 | false | false |
| non_manifold_edges = 1 | false | false |
| inconsistent_edges = 1 | false | false |
| degenerate_triangles = 1 | false | false |
| volume = 0 / −1 | false | false |

**End-to-end (CLI repair at `8ee9867`, new/old synthetic fixtures in `after_r2/probes/`):**

| case | what it shows | measured |
|---|---|---|
| `closed_pin_thin` (new: two 10 mm cubes corner-touching + 0.03 mm cube inside; 36 tris `b51857d9…`) | closed + residual NM vertex → advisory present | exit 1 `could_not_repair`, pairs 0 → 0, NM 1 unfixed (`Could not fix: 1 non-manifold vertices (blocking) — fans were not separated (1 remain). …`), **`thin_walls` 1 area min 0.03**, Result `Could not repair — 1 found, 0 fixed, 1 remaining (non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.03 mm < 0.8 mm.` |
| `bowtie_thin` (56 tris `779400c7…`) | closed + NM 1 (split refused) → advisory present | exit 1 `could_not_repair`, pairs 0 → 0, NM 1, **`thin_walls` 2 areas min 0.40**, Result `… Mesh is NOT watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.` |
| `open_thick_box` (new: 10 mm box, bottom face missing; 8 tris `dd08b20a…`) | open input is closed by repair → thick closed → no advisory | exit 0 `repaired`, `fill_holes` 2, strict true, no `thin_walls` issue, no suffix |
| `clean_box` (12 tris) repair + deep | clean thick control | `clean`, exit 0; no thin issue, no suffix (repair & deep) |
| **`owlbear_raw` normal** (fix13 probe at pin) | **boundary edges suppress at scale** | pairs 785 → 960, NM 24 → 12, post **boundary_edges 8** → `thickness_ready false` → **no thin walls** (fix13's 223 NOT regained), Result `… 3 remaining (open holes, self-intersections, non-manifold vertices). Mesh is NOT watertight.` — D-F14-10 boundary term confirmed end-to-end on 1.6M tris |
| **`owlbear_raw_deep`** (fix13 probe at pin) | **deep path with residual NM vertices regains the advisory** | pairs 785 → 975, NM 24 → 12, post closed (boundary 0, NM edges 0) → `thickness_ready true` → **`thin_walls` 223 areas min 0.008**, Result `… Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 975 self-intersections (blocking) and non-manifold vertices remain.` |

Non-manifold-edge suppression is verified at predicate level (truth table row
`non_manifold_edges` → false; engineer's tests `boundary_edges_suppress_thin_wall_advisory` and
the `thickness_ready_truth_table` unit test pass in the 364-test run): no CLI fixture keeps a
non-manifold edge through repair (a `box + slab` NM-edge probe at the pin is repaired to strict:
`remove_nonmanifold_faces 2`, `fill_holes`, `split_pinch_vertices 2` → thin walls 2 areas as a
strict mesh). Cross-check `thin_advisory_matches_thickness_ready` over every probe output:
0 exceptions (never a thin advisory or suffix when `thickness_ready` is false; every thin issue
has `thickness_ready` true and the exact found sentence / detail / suffix).

### 5.4 No drift vs R1 (D-F14-11) — `after_r2/probes/` + `after_r2/fix13_probes/`

| quantity | R1 `d08c355` | R2 `8ee9867` |
|---|---|---|
| owner normal pairs / NM / volume | 29 → 25 / 12 → 6 / 690,938.509 | identical (no thin issue at R1 → now 362 present) |
| owner deep `deep` object | rounds 2, watertight false, stopped no_progress, elapsed 1.316 | rounds 2, watertight false, stopped no_progress, elapsed 1.325 |
| budgets | round_budget / time_budget, rounds 1 | identical |
| clean control | clean, deep rounds 1 stopped clean | identical (+ no thin) |
| `bowtie_clear` / `pinch_3fan` / `cross_bowtie` | repaired 0→0 / repaired 0→0 / repaired 8→0 | identical (bowtie_thin: 0→0 NM 1 + thin 2 areas 0.40) |
| `dragon_raw`, `dragon_repaired`, `dragon_raw_deep` | 1,401 → 1,401 each; deep rounds 2 | unchanged; thin 19 areas (min 0.014) each; deep Result has thin suffix before note |
| `owlbear_raw` normal | 785 → 960, NM 24 → 12 | same; boundary 8 → thin suppressed |
| `owlbear_raw_deep` | 785 → 975, NM 24 → 12, rounds 3 | same; thin **223** now present (closed mesh) |
| `owlbear_repaired` | 1,055 → 1,055 | unchanged; thin 223 (min 0.008) |
| `cube_spike_120k` / cavities / inverted / clean cube | 6→6 / 0→0, 4,110.054449, 31,363.279 / 0 | unchanged (cavity volumes identical; cube no thin) |
| corpus/generated (321 STL) | histogram identical to baseline | **identical** (`clean 26 · checked 20 · repaired 250 · flagged 25`), **0 deltas**, 0 errors/timeouts |

### 5.5 Gate `--stage after` at `8ee9867` (`after_r2/gate.json`) — **PASS, exit 0**

| Step | Result | Measured |
|---|---|---|
| `probes` | **PASS** (8.1 s) | **58/58 checks** (55 probe checks incl. 10 R2-only D-F14-10 checks + runner/summary + `predicate_truth_table` 11/11) |
| `fix13_rebaseline` | **PASS** (757.6 s, re-run at the pin — not reused) | 6/6 checks; deltas vs the recorded fix13-after reference only `owlbear_raw` 1,020 → 960 and `owlbear_raw_deep` 1,035 → 975 (bowtie split validation, D-F14-9; identical to `d08c355`); dragon/cavity/cube/repaired unchanged; honesty invariants (pairs ≤ fix13-after reference, never Repaired/Checked with pairs) |
| `corpus_sweep` | **PASS** (1.4 s) | 321/321, histogram identical, 0 unexplained deltas, no zero-remaining-nonwatertight, no partial-with-zero-remaining |
| `checks` | **PASS** (323.6 s, clean `after_r2_src` tree, untracked corpus symlinked) | fmt ✓, clippy ✓, layers ✓, license ✓, SPDX **109 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` **364 passed / 0 failed / 0 ignored** (was 359; +1 geom `thickness_ready_truth_table`, +4 `thin_walls_thickness_ready`) ✓, release build ✓, static audit ✓ |

Gate verdict: `passed: true`, `GATE14_R2_EXIT=0`.

### 5.6 Real-pointer capture at `8ee9867` (`after_r2/ui/` — 10 PNGs + README)

`DnD_-_Ship_2` in the `8ee9867` app on `:20`: dialog now shows `Found 362 thin-wall areas
(warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold …` and the Result ends
`… Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; deep dialog Result
is `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections,
non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.
Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections
(blocking) and non-manifold vertices remain.` — exact order and wording; busy
`Deep repairing… 2/5 rounds · 0.8 s`; status bar after Close shows the same Result sentence
(visually truncated); app == CLI numbers (Found 29, 25 remain, 12/6 NM, 362 thin areas). Dialog
grew taller with the thin-wall lines (footer at y ≈ 697–712 at 1280×800, reachable); layout at
960×600 is UX R2's call (UX R2 PASS collected at `a4ed30b`).

### 5.7 Findings after R2 — 0 open P0/P1/P2

- **F14-2 (P1, opened at R1 `d08c355`) — CLOSED at `8ee9867`:** owner normal + deep carry
  `thin_walls` 362 (min 0.01, threshold 0.8) + the exact `Warning: thin walls — thinnest
  0.01 mm < 0.8 mm.` suffix in the right position; deep `Note:` clause after the suffix;
  `notes[]` = `deep_repair_no_progress` only; `issues[]` has the advisory as `warning /
  unchanged` with the exact found sentence; arithmetic and exit codes unchanged; scope per
  D-F14-10 verified (§5.3).
- F14-1 (P1, `d09d076` only) — closed in `d08c355`; F14-3 (P2, `d09d076` only) — closed in
  `d08c355`.
- Docs nit (not a product finding): `docs/phase3-fix14/ENGINEER_R2_REPORT.md` is a 0-byte file
  at `058659b` — writer/coordinator should fill or drop it at close-out.

### 5.8 Residuals at the final pin (expected, per rulings — not findings)

- **25 pre-existing seam pairs** in shell 0 (was 29) remain the honest blocking
  `self_intersections` residual (`partial`, `{found_pairs: 29, intersecting_pairs: 25}`) — D-F14-7
  says no safe general pass exists; follow-up **DR-F14-1** (future local remesh/boolean at the
  seam clusters). 4 pre-existing pairs were resolved by the pair-validated split.
- **6 of 12 bowtie vertices stay unsplit** (both anchor choices have no pair-safe ladder
  candidate) — honest D-F14-4 outcome, mixed UX §2 copy, NM 12 → 6.
- **Owlbear re-baseline (D-F14-9):** raw normal 1,020 → 960 (NM 12, thin suppressed: 8 boundary
  edges), raw deep 1,035 → 975 (NM 12, thin 223 restored), rounds 3; dragon unchanged 1,401
  (thin 19). Not regressions.
- App == CLI numbers at the pin (no ±1 pair difference; UX-14-3 observation closed by the
  pair-validated split's determinism).

## 6. Findings (all phases)

| ID | Severity | Phase | Status |
|---|---|---|---|
| F14-B1 (owner symptom) | P1 | baseline `9cfd001` | **CLOSED at `d08c355`** — bowtie split added 28 pairs (29 → 57); now 29 → 25, 0 new pairs (D-F14-4) |
| F14-B2 (owner symptom) | P1 | baseline `9cfd001` | **CLOSED at `d08c355`** — deep stopped after 1 round with no reason; now rounds 2, `stopped no_progress`, exact UX sentence, `watertight` = strict flag (D-F14-3) |
| F14-1 | P1 | R1 `d09d076` | **CLOSED in `d08c355`** — D-F14-8 verdict/outcome not implemented at `d09d076` |
| F14-3 | P2 | R1 `d09d076` | **CLOSED in `d08c355`** — deep NM item used the old `vertex/vertices … after deep repair` copy |
| F14-2 | P1 | R1 `d08c355` | **CLOSED at `8ee9867`** — thin-wall advisory (362 areas + `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`) restored on the mixed owner outcome, normal + deep, via `thickness_ready(d)` (D-F14-10); predicate scope verified independently |

Open at the final pin: **none (0 P0 / 0 P1 / 0 P2)**.

## 7. Final verdict

**PASS at `8ee9867` (final code pin).** The owner's two complaints are verified fixed and
nothing regressed: normal repair of `DnD_-_Ship_2.stl` no longer adds self-intersection pairs
(29 → 25, 0 new face pairs, 4 pre-existing resolved; NM 12 → 6 with the exact UX §2 mixed copy;
`partially_repaired`; `Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`),
and `--deep` runs 2 rounds to an honest `no_progress` stop with the exact UX §1 `Note:` clause
after the thin-wall suffix (`deep.watertight=false` = strict topology flag; budget stops
`round_budget`/`time_budget`; clean control `clean` in one round). D-F14-10's predicate scope
holds on synthetic fixtures, the owner file and real fixtures alike (closed-with-NM → advisory;
boundary/NM-edge → suppressed; clean thick → none), independently checked with the tester's
`pair_probe` truth table. Gate `--stage after` at `8ee9867`: **exit 0** — probes 58/58,
fix13 re-baseline PASS, corpus 321 identical / 0 deltas, checks PASS (364 tests, SPDX 109/0,
docs 27/27). Residuals are the documented, honest ones: 25 pre-existing seam pairs + 6 unsplit
bowtie vertices (R2 research-gated, DR-F14-1) and the D-F14-9 owlbear re-baseline. Baseline
negative self-test and R1 history are preserved above. **0 open P0/P1/P2.**
