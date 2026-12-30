# Phase 3.8-fix 7 (phase3-fix14) — Independent verification (DR14-T3)

> **Status: IN PROGRESS — baseline recorded at `9cfd001` (fix13 code `919e0e3`); negative
> self-test OK; R1 fix (DR14-T2) pending.**
>
> Scope (PLAN D-F14-1…6, right-sized verification D-F14-5): the owner ship-model report —
> normal repair of `DnD_-_Ship_2.stl` splits 12 bowtie vertices and **adds 28 intersecting
> pairs (29 → 57)**; `--deep` **stops after 1 round** (`deep: {rounds: 1, watertight: true}`)
> while the blocking pairs remain, with no explanation of why it stopped.
> R1 fixes to verify: **(D-F14-3)** deep-loop honesty — a round is clean only when
> `strict_watertight(diag)` and the checked self-intersection state is clean; no-progress
> signature includes self-intersections; `deep.rounds` counts all executed rounds; additive
> `deep.stopped ∈ {clean, no_progress, round_budget, time_budget}`; `deep.watertight` keeps
> meaning the strict topology flag; one honest sentence on a no-progress stop; verdict stays
> partial. **(D-F14-4)** bowtie split placement rule — candidate placements validated on the
> pair checker before committing; no intersecting pair the pre-split mesh did not already
> have; if no candidate qualifies leave the vertex unsplit with honest `Could not fix` copy;
> never worsen the pair count. R2 (research-gated, not here): the 29 pre-existing pairs.
>
> Independent of the engineer's diff: checks derive from the owner complaint, PLAN rulings
> D-F14-1…6 and the shipped UX copy (read from the same binary's output).

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| Probes | `tools/verify/phase3_fix14_probes.py` | DONE |
| Gate | `tools/verify/phase3_fix14_gate.py` (`--stage baseline\|after`) | DONE |
| Independent pair counter | `tools/verify/pair_probe/` (+ `--pairs-out` raw pair/vertex-bit dump) | DONE (sha `1e74728c…`) |
| Baseline evidence | `tools/verify/results/phase3-fix14/baseline/` | DONE — gate PASS (negative self-test OK, 9/9 symptom checks fail, controls pass; hygiene 350 tests / SPDX 108/0 / docs 27/27) |
| After-R1 evidence | `tools/verify/results/phase3-fix14/after_r1/` | PENDING (engineer DR14-T2 commits) |
| After-R2 evidence | `tools/verify/results/phase3-fix14/after_r2/` | PENDING (R2) |
| This report | `docs/phase3-fix14/VERIFICATION.md` | IN PROGRESS |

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

## 3. R1 expectations (filled after the DR14-T2 commits land)

- normal repair: pairs ≤ 29 (goal 29), NM vertices split or honestly left, honest verdict/copy;
- deep: `rounds ≥ 2` with residual pairs, `stopped == "no_progress"`, honest sentence in the
  report, `deep.watertight` = strict flag, verdict partial, exit 1;
- budgets: `round_budget` on `--max-rounds 1`; honest no-crash on `--max-time 1`;
- clean control: `stopped == "clean"`, rounds 1, exit 0, no warning;
- `bowtie_thin`: 0 new pairs (clean split or honest unsplit), `bowtie_clear` / `pinch_3fan`
  still clean, `cross_bowtie` no growth;
- corpus deltas none or explained; hygiene green; real-pointer dialog/status capture.

## 4. After-R1 verification (DR14-T2 pin) — PENDING

*To be filled when the engineer's DR14-T2 commits land (code pin recorded, clean release
rebuild with sha256s, full gate `--stage after`, findings with severity/evidence, verdict).*

## 5. Findings

| ID | Severity | Status |
|---|---|---|
| — | — | baseline findings are the owner symptoms (to be recorded as F14-N at R1 evaluation: F14-1 bowtie split adds pairs, F14-2 deep stops without honest stop reason) |

## 6. Verdict

**IN PROGRESS** — baseline `9cfd001` reproduces the owner symptoms exactly (negative
self-test OK); R1 verification pending.
