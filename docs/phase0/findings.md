# Phase 0 — Independent Verification Findings (Round 2)

Author: @application-tester. Repo state verified: `HEAD 1e4af52` (clean tree).
Method: all repair/boolean/honesty numbers below were re-derived by calling the
engineer's public library API (`fettle-repair` / `fettle-kernel`) from a
verification-only dumper (`tools/verify/repairedump/`) to WRITE output meshes,
then validating the exported files with the independent Python checker
`tools/verify/check_mesh.py`. The bench's own claimed metrics were never used as
ground truth; they were compared against independent results.

## Headline verdicts (per gate criterion)

| Criterion | Independent result | Threshold | Verdict |
|---|---|---|---|
| **G1 Repair** (generated, N=310, D1 combined + D2 denominator) | **290/310 = 93.5%** pass (watertight AND volume error ≤1%) | ≥90% | **PASS** (but engineer claim 310/310 is wrong by 20 files) |
| **G1 volume error** (where ground truth exists) | 310/310 ground-truth cases; 290/290 watertight passes within 1% (max rel err 8.19e-8) | ≤1% | **PASS** |
| **G1 real corpus** (reported separately per D2) | 197/200 = 98.5% watertight (claimed 199/200) | informational | reporting discrepancy |
| **G2 Perf** | Committed JSON: 1M median 2662.4 ms (1,310,720 tris), 5M 11237.3 ms (5,242,880 tris), 3 reps | ≤5000 ms / ≤30000 ms | **PASS on committed evidence; independently UNVERIFIED** (not re-timed; methodology caveat) |
| **G3 Booleans** | 30/30 pairs valid; Merge 30/30, Subtract 30/30; volumes match expected (≤3e-16 rel); 60/60 repaired inputs watertight | ≥80% | **PASS** |
| **G4a Controls unchanged** | 30/30 = 100% (max vol delta 3.44e-8, max area delta 2.17e-8, same tri count/components, watertight) | 100% | **PASS** |
| **G4b Defect detection pre-repair** | 310/310 generated defects independently present pre-repair and engineer pre-diagnostics satisfy `expected_signature` on 310/310; report has issue/warning for 310/310 | ≥95% | **PASS** |
| **G4c Wrong-unit-scale flagged** | 5/5 flagged with unit warning; post volumes still tiny and match GT (err ≤5.7e-8) — not silently rescaled | 100% | **PASS** |
| **Corpus integrity** | audit PASS: 600 meshes (310 defect + 30 controls + 60 pair inputs / 30 pairs + 200 real), 14/14 classes covered, 30/30 controls watertight pre-repair, 370/370 defect signatures present, manifests complete 600/600, provenance 200/200, determinism digest identical across two fresh generations | — | **PASS** |
| **Adversarial suite** | 14 cases: 0 panics/timeouts/crashes; malformed/empty/truncated/NaN-Inf rejected cleanly; huge/tiny/degenerate/OBJ variants repaired watertight | 0 crashes | **PASS** (minor notes) |

**Overall Phase 0 gate verdict from independent verification: PASS on the
gate thresholds, with corrections.** Under the strict exported-artifact
definition G1 still passes at 290/310 (93.5% ≥ 90%); G3 and G4 pass cleanly.
G2 is PASS on the committed harness JSON but was not independently re-timed
before the round budget closed — mark that sub-claim UNVERIFIED.

Note: the engineer's headline `509/510 (99.8%)` and "G1 denominator = 310
generated + 200 real = 510" contradict coordinator ruling D2 (`C1 denominator =
generated defect files; real reported separately`). Their markdown does report
generated 310/310 separately, but the headline mixes real models into the gate
ratio; additionally the generated claim 310/310 does not hold for exported
files (see Defect 1).

## Claim vs independent discrepancies (66 field records across 24 files)

- **22 watertight/pass mismatches** (each produces a `watertight_mismatch` and
  `gate1_pass_mismatch` record):
  - **20 generated `bowtie_vertex_*`** — claimed watertight/pass, independent
    FAIL: exported STL has `non_manifold_vertices=1` (0 boundary edges, 0
    non-manifold edges). All 20 fail under the strict watertight definition.
  - **2 real models** — `real_39925` (4 non-manifold vertices) and
    `real_40892` (1 non-manifold vertex): claimed watertight/pass, independent
    FAIL. `real_37825` failure is confirmed by both sides (1 non-manifold edge).
    Independent real pass = 197/200, not 199/200.
- **22 pre-diagnostic definitional mismatches** (single field each, not
  gate-failing):
  - 20 bowtie inputs: engineer `shells=2` vs independent vertex-connected
    components=1 (they count edge-connected shells; the two boxes touch at one
    vertex, so both are defensible — align vocabulary).
  - `wrong_winding_011`, `wrong_winding_017`: pre `inverted_shells` count
    differs by definition.
- No volume mismatches: every claimed `volume_after` agreed with independent
  signed volume within 1e-3 relative (most within float32 round-trip noise).
- All other engineer claims matched independent results (30/30 controls,
  310/310 detection evidence, 5/5 unit flags, 30/30 pairs).

## Ranked defects

1. **Major — Bowtie "split" is not durable in exported STL (20 generated + 2
   real files).** `repair` reports `actions_taken: split_bowtie_vertices` and
   in-memory post diagnostics claim `non_manifold_vertices=0`, but the written
   STL still has two shells touching at a vertex (the split only duplicates
   vertex records with identical coordinates; STL welding re-merges them).
   Evidence: re-importing the repaired STL through the engineer's **own**
   reader reports `non_manifold_vertices=1` (real_39925: 4, real_40892: 1),
   “issues: non_manifold_vertex”, “actions: split_bowtie_vertices” again —
   a repair loop. Files: `corpus/generated/cases/bowtie_vertex_001..020.stl`,
   `corpus/real/39925.stl`, `corpus/real/40892.stl`; repaired outputs in the
   verification scratch dir. Impact: bench overstates exported-artifact
   watertightness (310/310 vs 290/310 generated; 199/200 vs 197/200 real);
   gate still PASS (93.5% ≥ 90%) but honesty/full_valid claims are overstated
   and Section-1 strict supplement's "0 non-manifold vertices" only holds
   in-memory. Suggested fix direction for engineer: define strict watertight
   including non-manifold vertices, score exported/serialized mesh (or
   round-trip), and either offset/split geometry representably or report the
   bowtie as an unfixable remaining defect rather than "fixed".
2. **Moderate — Gate 1 denominator/headline violates ruling D2 in
   `docs/benchmarks/phase0-run1.md` / JSON** (509/510 mixes 200 real into the
   gate ratio; g1_common_* fields). Generated-only claim is also 310/310 vs
   independent 290/310. Fix report wording + verdict logic: gate = generated
   defects (310), real separate.
3. **Moderate — Bench validates in-memory mesh, not the exported artifact.**
   Watertight definition is only `boundary_edges==0 && non_manifold_edges==0`
   (ignores non-manifold vertices, orientation consistency, degenerate tris,
   positive volume). Strict supplement is in-memory and generated-only. This is
   the root cause of defect 1 going unnoticed by the bench.
4. **Moderate — Perf methodology below testplan §4** (and independent rerun not
   completed): in-memory `repair::repair` only (no STL read/export), 3 reps,
   no warm-up, no external wall-clock, JSON records only thread count (no CPU
   model), 1M mesh has 1,310,720 tris (31% above nominal 1M — conservative but
   outside testplan's 900k–1.1M band). Margins are large (2.66 s vs 5 s;
   11.24 s vs 30 s) on i7-8700K / 15 GiB / rustc 1.100.1. Round 3 should run
   the 5-run + warm-up protocol and record full hardware; until then G2 is
   independently UNVERIFIED.
5. **Minor — CLI `fettle-bench --help` exits 2 with
   `error: unknown subcommand '--help'`** (also no-args exits 2 without
   usage). README is the only contract; add top-level help/usage.
6. **Minor parser — binary STL with trailing bytes accepted silently** (no
   warning). Empty, truncated, malformed ASCII, non-finite vertices, garbage
   bytes are all rejected with clean parse errors; zero-triangle binary is
   reported as verdict `failed` with warning (honest, though our library-API
   dumper exits 0; bench CLI contract for error reporting should be clarified).
7. **Minor — Real corpus fetch reproducibility caveat**: 54/280 Thingi10K
   candidates 404'd on the mirror; retained 200 match manifest SHA-256
   200/200 and provenance (source URL + license) 200/200, but exact set can
   shift with mirror availability. Snapshot manifest hash and note in report.
8. **Minor definitional — shell/inverted_shells vocabulary differs** between
   engineer diagnostics and independent checker for bowtie-touching shells
   (2 vs 1) and 2 wrong-winding pre cases; align definitions in `ux.md` /
   report text.

## Corpus audit evidence (independent)

- `audit_corpus.py --corpus corpus`: **PASS**, 0 failures, 0 warnings.
  - Files: 600 meshes (generated 400 = 310 defect cases + 60 pair inputs;
    200 real). 30 pairs in `pairs.json`.
  - Manifests: `generated/manifest.json`, `generated/pairs.json`,
    `real/manifest.json` + `corpus/MANIFEST.md`; 600/600 entries matched disk,
    0 missing, 0 unlisted.
  - Classes (primary counts): deleted_faces 44, duplicate_shell 27,
    flipped_face 27 + flipped_shell 25, self_intersecting 25, zero_area 20,
    non_manifold_edge 25, bowtie_vertex 20, extreme_scale 20 (covers
    1000×/0.001×/mixed sign scales), wrong_winding 22, disconnected 20,
    loose_vertices 15, ascii_precision 15, wrong_unit_scale 5; all 14 PLAN
    categories covered (incl. 30 pairs).
  - Controls: 30/30 watertight pre-repair.
  - Injected defects present pre-repair: 370/370 checked (310 generated
    defects + 60 pair inputs); independent `expected_signature` translation
    using check_mesh fields (boundary edges, nm edges/vertices, inconsistent
    edges, degenerate, duplicate faces, components, loose vertices, inverted
    shells, self-intersection pairs 14 on self-intersecting sample, scale).
  - Provenance: 200/200 real models have source URL + license; 200/200 SHA-256
    and byte sizes match manifest (145.9 MB).
  - Determinism: digest `c0a2c81a860f8be51c2c22e4d3fb24cc57958148ad2f4e84545da1f93b027e73`
    (402 files under `corpus/generated/`) identical for the existing corpus
    and two fresh `scripts/gen-defects.sh --out ...` runs.

## Detail evidence

- **Repair gate (generated + controls + real, 540 cases)**: 310 defect cases
  run through public repair API; outputs written to STL and checked with
  `check_mesh.py`.
  - Defect: watertight 290/310 (93.55%), combined D1 pass 290/310; max volume
    relative error among passes 8.19e-8; only failures are 20 `bowtie_vertex`
    (exported STL `non_manifold_vertices=1`).
  - Controls: 30/30 unchanged (watertight, max volume delta 3.44e-8, max area
    delta 2.17e-8, triangle ratio 1.0, same components).
  - Detection: 310/310 claimed detected; 310/310 independently grounded
    (engineer pre diagnostics satisfy manifest `expected_signature` AND
    independent pre-repair stats satisfy the translated signature AND report
    lists issues/warnings).
  - Wrong unit: 5/5 warnings (“suspicious unit scale ... metres or inches”);
    post volumes 1.125e-5–6.75e-5 mm³ match GT within 5.7e-8 relative (not
    rescaled).
  - Real: 197/200 watertight; failures `37825` (nm edge 1 — claimed fail),
    `39925` (4 nm vertices), `40892` (1 nm vertex).
- **Booleans**: 30/30 pairs `both_valid`; Merge 30/30, Subtract 30/30; 60/60
  repaired inputs watertight with positive volume; output signed volume vs
  expected max rel error 3.1e-16; 0 discrepancies vs bench JSON.
- **Adversarial** (14 cases): empty, truncated binary, ASCII NaN/Inf, malformed
  ASCII, garbage bytes → clean parse error exit 2; zero-triangle binary →
  verdict `failed`, warning, no output; huge 1e9, tiny 1e-6, degenerate,
  OBJ quads/v-vt-vn, OBJ negative indices, non-finite normals with finite
  verts → repaired watertight; wrong-unit → warning + not rescaled. No
  panics/timeouts. Trailing-bytes binary accepted silently (minor note).
  Zero-triangle `verdict failed` honest; our library-call exit code 0 is the
  harness contract, not an engineer CLI regression. 3MF out of scope Phase 0.
- **Perf (inspected committed JSON, not independently re-timed)**:
  `docs/benchmarks/phase0-run1.json` commit `unknown`, env Linux x86_64,
  rustc 1.100.1, cpu_threads 12; 100k 81,920 tris median 138.4 ms;
  1M 1,310,720 tris median 2662.4 ms (min 2604.0 / max 2712.4);
  5M 5,242,880 tris median 11,237.3 ms (min 11,160.8 / max 11,293.7); reps=3;
  all watertight/kernel-valid/vol error 0. Machine: Intel i7-8700K (6C/12T),
  15 GiB RAM, Linux 7.3.8, rustc 1.100.1.

## Evidence files

- `tools/verify/results/round2/selftest.txt` — 14/14 fixtures pass (rerun in Round 2)
- `tools/verify/results/round2/tool_hashes.txt` — SHA-256 of verification tools
- `tools/verify/results/round2/corpus_audit.json` — audit report (600 files)
- `tools/verify/results/round2/repair_gate.json` — 540 case records + summary + discrepancies
- `tools/verify/results/round2/repair_gate_run.log` — run log
- `tools/verify/results/round2/booleans.json` — 30 pairs, 60 boolean outputs + 60 repaired inputs
- `tools/verify/results/round2/adversarial.json` — 14 hostile-input cases
- `docs/benchmarks/phase0-run1.json` / `.md` — engineer's committed claims (reviewed, not trusted)

## Open items for Round 3

1. Engineer to fix/respond to Defect 1 (bowtie durability in STL) and rerun
   bench scoring exported files (strict watertight definition). Independent
   rerun after fix expected to raise generated to 310/310 or report remaining
   bowties honestly.
2. Re-run G2 perf per testplan §4 (release build, `--jobs 1`, 1 warm-up + 5
   timed external runs, hardware recorded; ~1M within 900k–1.1M if possible)
   and save to `tools/verify/results/round3/perf_timing.json`.
3. Fix report denominator/wording to comply with D1/D2 (G1 = generated 310;
   real separate) and CLI `--help`.
4. Decide whether `wrong_unit_scale` belongs in the C1 denominator (currently
   included in 310; it passes volume/watertight so no gate effect).

---

# Round 3 re-verification (HEAD 414ea73, clean tree)

Re-verified after fix commit `d13a57f` (durable bowtie split, strict
exported-artifact scoring, report v1, D7 perf protocol). Round 2 findings above
are preserved unchanged. All Round 3 evidence is under
`tools/verify/results/round3/`; outputs were re-derived with
`check_mesh.py` / `audit_corpus.py` / `run_repair_gate.py` / `check_pairs.py` /
`run_adversarial.py` / `run_perf_check.py` against the rebuilt libraries
(`repairedump` recompiled at 414ea73).

## Verdicts (all criteria independently confirmed)

| Criterion | Independent result | Threshold | Verdict |
|---|---|---|---|
| **G1 Repair** (generated N=310, D5 strict exported artifact + D1 volume) | **310/310 = 100%** strict watertight AND volume ≤1%; max volume rel err 1.0446e-4 (0.0104%, bowtie offset) | ≥90% | **PASS** |
| **G1 volume** | 310/310 within 1% vs ground truth | ≤1% | **PASS** |
| **G1 real** (INFO only, D3) | **199/200** strict watertight; only failure `corpus/real/37825.stl` (1 non-manifold edge, report "Could not repair") | informational | matches claim |
| **G2 Perf** (independent external protocol) | 1M: 1,002,252 tris median **1532.0 ms**; 5M: 4,992,300 tris median **8946.3 ms**; 100k: 99,372 tris median 130.1 ms (1 warm-up + 5 reps, external wall-clock, jobs=1) | ≤5000 ms / ≤30000 ms | **PASS (independently verified)** |
| **G3 Booleans** | 30/30 pairs both valid; Merge 30/30, Subtract 30/30; 60/60 repaired pair inputs strict watertight; max volume rel err 3.1e-16; 0 claim discrepancies | ≥80% | **PASS** |
| **G4a Controls unchanged** | 30/30 = 100%; max vol delta 3.44e-8, max area delta 2.17e-8; same tri count/components | 100% | **PASS** |
| **G4b Detection** | 310/310 injected defects present independently and engineer pre-diagnostics satisfy manifest `expected_signature`; report evidence present | ≥95% | **PASS** |
| **G4c Wrong-unit-scale** | 5/5 flagged with warning; post volumes tiny and match GT (≤5.7e-8 rel) — not rescaled | 100% | **PASS** |
| **Corpus integrity** | audit PASS: 600 meshes, 310 defect / 30 controls / 30 pairs / 200 real, 14/14 classes, 30/30 controls watertight, 370/370 defect signatures present, 600/600 manifest entries, 200/200 provenance, digest **c0a2c81a860f8be51c2c22e4d3fb24cc57958148ad2f4e84545da1f93b027e73** unchanged (402 files) | — | **PASS** |
| **Adversarial** | 14/14 no panics/timeouts; malformed inputs rejected cleanly; huge/tiny/degenerate/OBJ repaired watertight; wrong-unit flagged | 0 crashes | **PASS** |
| **CLI/UX report data check** | 6 report samples + 39160: schema `fettle.repair-report/1`, allowed categories/severities/outcomes, `issues_found == len(issues)`, no success while remaining>0, clean "Already clean — 0 issues found", 37825 "Could not repair — 1 found, 0 fixed, 1 remaining. Mesh is NOT watertight.", wrong-unit "Flagged — 1 wrong unit scale; nothing changed", `--help` exit 0, zero-triangle exit 2, trailing-bytes warning | — | **PASS** (2 cosmetic/residual notes) |

**No claim remains UNVERIFIED.** All run2 claims were re-derived independently.

## Discrepancies vs run2 claims

- **Gate-affecting mismatches: 0.** Compared all 540 run2 repair records against
  independent results: strict watertight, boundary/nm edge/nm vertex/inconsistent/
  degenerate counts, `pass_gate1`, `control_pass`, `detected`, volumes all agree.
  Run2 summary matches exactly: G1 310/310, volume 310/310, controls 30/30,
  detection 310/310, wrong-unit 5/5, real 199/200, pairs 30/30.
- **2 definitional pre-diagnostic field mismatches** (`wrong_winding_011`,
  `wrong_winding_017`): run2 pre `inverted_shells` = 0 vs independent = 1
  (same residual as Round 2; does not affect gate).
- **1 interpretive difference** `real_39160`: run2 `full_valid=false` with
  `remaining_defects=["self_intersections(1)"]` while `pass_gate1=true`;
  independent strict watertight = true. This is consistent with run2's gates
  (G1 uses strict watertight + volume; self-intersection is not a G1 criterion)
  but surfaces a report consistency issue below.
- **Bowtie fix confirmed:** all 20 generated `bowtie_vertex_*` now strict
  watertight on exported STL with `non_manifold_vertices=0` (spot-checked
  001/010/020; volumes offset by ≤0.0104%). `real_39925` now watertight 0 nm
  vertices (was 4); `real_40892` watertight 0 nm vertices (was 1). Engineer's
  own reader no longer re-detects bowties on re-read.
- **G2 comparison:** external medians vs run2 JSON: 100k 130.1 vs 131.9 ms
  (-1.4%); 1M 1532.0 vs 1644.0 ms (-6.8%); 5M 8946.3 vs 8989.5 ms (-0.5%).
  Hardware recorded: Intel i7-8700K (6C/12T), 15.33 GiB RAM, Linux
  7.3.8-1-cachyos x86_64, rustc 1.100.1, HEAD 414ea73. External wall-clock
  around read STL + repair + write STL subprocess, 1 warm-up + 5 timed reps,
  single-threaded; output STLs had matching triangle counts and consistent
  header/size (100k/1M/5M).

## Residual issues (non-blocking, for honor/UX cleanup)

1. **Minor honesty/consistency — `real_39160` residual self-intersection not in
   report result.** run2 JSON artifact reports `remaining_defects:
   ["self_intersections(1)"]` and `full_valid: false`, and re-reading the
   repaired exported STL with the engineer's own diagnostics reports
   `self_intersections=1` (checked, 23,740 tris). Yet `fettle-bench report
   corpus/real/39160.stl` prints `Result: Repaired — 3 found, 3 fixed, 0
   remaining. Mesh is watertight.` and JSON `post.self_intersections=0`.
   G1 is unaffected (strict watertight/volume pass; real is INFO), but the
   report should surface the residual self-intersection (or reconcile `post`
   against the re-read artifact) so "never a silent success" holds for every
   defect category. Sample in `report_samples/real_39160.*`.
2. **Minor UX data/logic — zero-count "Fixed" lines and pluralization**:
   on real_39160 human output says `Found 1 open holes` then `Fixed: filled 0
   open holes (0 triangles added)` and `Found 6 non-manifold vertices` /
   `Fixed: separated 0 bowtie vertices` yet Result says 3 found/3 fixed/0
   remaining (defects fixed indirectly by welding/removal). Also pluralization
   `1 non-manifold vertices`, `1 non-manifold edges`. Cosmetic; consider
   wording "reconciled by weld" / count-aware grammar.
3. **Minor definitional** pre `inverted_shells` mismatch (wrong_winding_011/017)
   as noted; align diagnostics definitions with independent checker.
4. **Unchanged residual from Round 2**: real corpus selection depends on
   Thingi10K mirror availability (200 retained, 200/200 provenance + SHA-256
   match manifest); `wrong_unit_scale` remains in the 310 generated denominator
   (passes both checks; no gate effect).

## Round 3 evidence files

- `tools/verify/results/round3/selftest.txt` — 14/14 fixtures pass
- `tools/verify/results/round3/tool_hashes.txt` — verification tool SHA-256s
- `tools/verify/results/round3/corpus_audit.json` — audit PASS, digest unchanged
- `tools/verify/results/round3/repair_gate.json` — 540 cases; generated 310/310,
  controls 30/30, real 199/200, detection 310/310, wrong-unit 5/5
- `tools/verify/results/round3/claim_comparison.json` — run2 JSON vs independent
- `tools/verify/results/round3/booleans.json` — 30 pairs / 60 boolean outputs
- `tools/verify/results/round3/adversarial.json` — 14 hostile-input cases
- `tools/verify/results/round3/perf_timing.json` — external perf protocol +
  hardware + artifact sanity + run2 deltas
- `tools/verify/results/round3/report_cli_check.json` + `report_samples/` —
  `fettle-bench report` vocabulary/data checks (clean, bowtie, wrong-scale,
  real 37825/39160, trailing-bytes, zero-triangle)
