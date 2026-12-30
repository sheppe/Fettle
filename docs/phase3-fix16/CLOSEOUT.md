# Phase 3.8-fix 9 (phase3-fix16) — close-out: owlbear cub deep repair — honest topology-completed partial; true clean NO-GO recorded

**Owner report (verbatim, 2026-12-30):** *"Didn't we have it properly repairing the owlbear cub model? It now fails to fully repair it even after a lengthy deep repair."* — file `Owlbear_Cub_01_32mm.stl` (79,993,634 B, 1,599,871 tris, sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df`; scratch only, never committed). **Final code pin:** `0253c38` (R2/R3 code pin `d86e85e`; R3 UX-16-1 app fix `0253c38`). **Baseline:** `940b7bf` (= fix15 code `12be96c`). **Review HEAD:** `f694a2c` (docs/tools only above the pin). **Status:** PASS at `0253c38` — **0 open P0/P1/P2**; true clean on this dense-pair model is a recorded research **NO-GO**.

## What the owner saw — and the audit gap

- **History (fix7, Dec 24):** deep repair on this file then exited **0 `repaired`**, 3 rounds, 28.4 s, 1,600,010 tris, 4 shells, topologically clean — but the self-intersection check was skipped above 50k tris then. The surviving fix7 output (`owlbear_repaired.stl`, sha `b4a92c1e…5baf`) measures today: 0 boundary/NM, 4 shells, volume 4,378.051474 — and **1,055 intersecting pairs**. It was never pair-clean.
- **After fix13/fix14:** pair checks run up to 2,000,000 tris and residual pairs are blocking; pair-validated bowtie split (D-F14-4) refuses fan moves that add pairs, so on this dense-pair mesh the last 12 bowties stayed unsplit → deep ended at 3 rounds `no_progress` with **975 pairs + 12 NM vertices**, exit 1 `partially_repaired`. Neither old nor current state was clean; the old verdict was blind, and the recent safety rules lost the topologically closed state without fixing the pairs.
- **Audit gap recorded (TEAM_LOG):** fix13/14 re-baselined the owlbear as "fixture numbers unchanged" without flagging that the owner file lost its shipped fix7 `repaired` state; missing check = "every owner-reported model keeps its best-ever verified outcome, or the loss is ruled".

## Baseline at `940b7bf`

- **Raw:** 1,599,871 tris, 14 shells, 430 boundary edges, 13 NM edges, 24 NM verts, 4 dup, 1 deg, 8 inconsistent, **785 intersecting pairs** (726 faces, whole-model bbox), volume 4,378.087446 mm³.
- **Normal repair:** exit 1, 31.76 s, `partially_repaired`, 8 found / 5 fixed / 3 remaining; 3 shells, 8 boundary edges remain, NM 12, **960 pairs**, kernel rejected, thin suppressed.
- **Deep repair:** exit 1, wall 101.49 s (`deep.elapsed_s` 81.1), 3 rounds `stopped "no_progress"`; 1,600,010 tris, 3 shells (diag), 0 boundary/NM edges/inconsistent/deg/dup, **12 NM vertices + 975 pairs remain**, 223 thin-wall areas (min 0.008), kernel valid, deterministic sha `d2c77568…`; `Result: Partially repaired — 8 found, 6 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 975 self-intersections (blocking) and non-manifold vertices remain.` Re-repair: exit 1 `could_not_repair` (not idempotent).
- **Negative self-test:** gate `--stage baseline` PASS — **7/7 target-state checks fail** (exit0, repaired, counts, pairs0, strict, stopped-clean, idempotent), **18 controls pass**.

## Research verdict (RESEARCH.md, `e98a61d`)

- **NO-GO for true clean this phase (D-F16-9).** The defect is **785 → 975 dense intra-main-shell micro-fold intersections** in **57–59 whole-model clusters** (median pair clearance 20.5 µm; 633/785 shallow fold-overs/crossing walls; 924/975 intra main shell, ≤ 51 inter-shell) — not a ship-style localized seam. **No general route emitted a clean binary STL:** tolerance weld best 263 pairs + 6,434 degenerate faces; kernel `rebuild_solid(Positive)` gives an **in-memory** clean solid (pairs 0, 99.934 % of deep faces bit-identical, 13–20.5 s, 1.67 GB RSS) but its **f32 export** has 40 pairs / 238 boundary / 160 degenerate / 44 shells; cleanup chains reach in-memory clean (1,601,856 tris) yet every f32 STL leaves ≥ 4 pairs + 2 NM (or 11 pairs / 5 deg), cost > 220 s added, cycles non-monotone; local simplify/box variants and inter-shell union fail to cover the 924 intra pairs. A clean in-memory reference exists → future R&D is an f32-stable quantization/arrangement solver.
- **GO for the honest topology-completion fallback (D-F16-10):** the best achievable state this phase is a **topologically closed** mesh (0 boundary/NM edges, 0 NM vertices, strict watertight true) with the residual intersections re-counted honestly (975 → **1,029** blocking).

## What shipped (`d86e85e` + `0253c38`)

- **Deep finalization bowtie completion (D-F16-10):** after the deep round loop and final diagnosis, if gate holds — `boundary_edges == 0`, `non_manifold_edges == 0`, inconsistent 0, degenerate 0, duplicate 0, pairs checked > 0, non-manifold vertices > 0 — deep repair calls the existing `split_nonmanifold_vertices` (all fans, deterministic local offsets), re-diagnoses with the repair budget and **accepts only** if non-manifold vertices == 0 and all topology counters stay 0 and strict topology is true; otherwise it **rolls back** exactly. No kernel call; polled/cancellable; deep path only (normal repair, zero-round time-budget path untouched). New action appended last: `complete_bowtie_splits` ×12, `Split 12 remaining bowtie vertices to close topology; intersecting pairs remain blocking.`
- **Owner `--deep` result (D-F16-11, UX contract §1):** **exit 1, `partially_repaired`, 8 found / 7 fixed / 1 remaining (self-intersections)**, warnings 1; 1,600,010 tris / 4 shells (1,599,948 + 38 + 14 + 10), **NM vertices 24 → 0**, strict topology true, **1,029 intersecting pairs remain blocking** (785 found; detail `{found_pairs: 785, intersecting_pairs: 1029}`), volume 4,378.051471398857 mm³ (Δ −0.035975 mm³ = −8.22 ppm vs raw), thin walls 223 (min 0.008), kernel valid, deterministic sha `d52afb4d…`, wall ~100–106 s (deep ~73–80 s), peak RSS 793 MB; copy: `Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).`, `Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`, `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`, `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.`; dialog 562×776 @1280×800 / 562×576 @960×600 (body scrolls, fixed footer `Try deep repair (slower)` + `Close`); `deep {rounds: 3, watertight: true, elapsed_s: 74.7, stopped: "no_progress"}`; never `repaired`/exit 0; `notes[]` exactly the self-intersections-only deep note.
- **Re-import of the output:** `Found 1029 self-intersections (blocking) …` + `Could not fix: 1029 self-intersections (blocking) — repair left all 1029 intersecting triangle pairs unchanged. …` + 4 disconnected + 223 thin + `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (exit 1, `could_not_repair`, footer `Close` + `Try deep repair (slower)`). Re-deep on the output: gate false (NM 0), no geometry change, actions `[]`.
- **Honest selection summary (UX-16-1, `0253c38`):** per-object `RepairSummaryState` tied to the object id + exact `mesh_digest` (stale pruned/ignored; recorded from sync repair, async completion and `run_command`) — when the current report has blocking issues remaining, the centre summary reads `Repair: "{name}" — 1 issue remaining (self-intersection)` (count-aware; e.g. `1 issue remaining (non-manifold vertex)` for a partial normal repair) instead of `watertight`; multi-select excludes it from the `N of M selected objects watertight` count; clean objects keep `watertight`; no report/stale → prior behaviour; CLI/JSON/dialog copy unchanged.
- **Unchanged / controls (D-F16-13):** normal repair on owlbear exactly as baseline (exit 1, 8/5/3, 960 pairs, 8 boundary edges, 12 NM); ship clean (exit 0 `repaired`, 24,858 tris, 0 pairs, 2.1 s, thin 360); dragon 1,401; `owlbear_repaired.stl` 1,055; clean box; cavity results; corpus 321 identical.

## Honest trade-off stated plainly

Reported pairs on the deep output rise **975 → 1,029** (+54) in exchange for closing the topology (NM 12 → 0, strict watertight true) — still **26 fewer pairs** than fix7's old blind 1,055-pair output. The remaining intersections are still **blocking**, the file is still **not cleanly printable**, and deep repair on this file never exits 0 or says `repaired`.

## Numbers (baseline `940b7bf` → final `0253c38`)

| | Baseline `940b7bf` | Final `0253c38` |
|---|---|---|
| Deep exit / verdict / wall | exit 1 `partially_repaired`, 101.5 s (deep 81.1) | exit 1 `partially_repaired`, 100.4–106.4 s (deep 74.1–80.0) |
| Issues | 8 found / 6 fixed / 2 remaining (self-intersections, non-manifold vertices) | **8 found / 7 fixed / 1 remaining (self-intersections)** |
| Triangles / shells | 1,600,010 / 3 (diag) | 1,600,010 / **4** (1,599,948 + 38 + 14 + 10) |
| NM vertices | 12 remain | **0** (24 → 0: 8 in round 1 + 12 at completion) |
| Intersecting pairs (own `pair_probe`) | 975 blocking | **1,029 blocking** (strict true; 785 found) |
| Boundary / NM edges / inconsistent / deg / dup | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 (strict watertight true) |
| Volume mm³ | 4,378.051471398857 (Δ −0.035975 vs raw) | 4,378.051471398857 (identical) |
| Thin walls | 223 (min 0.008) | 223 (min 0.008) |
| Kernel / determinism | valid / sha `d2c77568…` | valid / sha `d52afb4d…` twice |
| Re-run on output | `could_not_repair` (not idempotent) | re-deep no-op (gate false, actions `[]`) |

## Verification summary

- **R3 gate `--stage after` → PASS (exit 0) at `d86e85e`:** probes **37/37**; own `pair_probe` 1,029 strict true (823 faces, uncapped); 4 shells, NM 24 → 0, topology zeros, strict true, volume/ΔV, thin 223, kernel valid; determinism sha `d52afb4d…` both runs + core JSON equal; re-deep no-op; re-import copy; copy byte-exact vs UX_DELTA; 14 actions (last `complete_bowtie_splits` ×12); notes exact; controls byte-identical (ship/dragon/fix7 1,055/clean box); fixtures **1 ruled delta** (`owlbear_raw_deep` pairs 975 → 1,029), rest 0; corpus **321 identical**; checks PASS — workspace **378 passed / 0 failed / 0 ignored** (+4 completion tests), SPDX 111/0, docs 27/27, fmt/clippy/layers/license; RSS 793 MB; baseline gap/symmetry checks OK.
- **R4 delta at `0253c38` (app-only diff `crates/app/src/lib.rs` +311/−12):** one owner `--deep` unchanged vs R3 (exit 1, wall 100.87 s, `deep {rounds 3, watertight true, no_progress, elapsed 74.09}`, 8/7/1, 1,029 pairs strict true, 0 NM, 4 shells, volume, thin 223, kernel valid, copy byte-exact, **output sha `d52afb4d…` identical**); `R4_DELTA OK` 16/16; checks PASS — **383 tests** (+5 `phase38_summary_tests`), SPDX 111/0, docs 27/27, fmt/clippy/layers/license/release/static audit; `fettle-app --help` exit 0.
- **UX R3 (`5859684`):** check 100 core PASS at `d86e85e` (dialog 562×776 / 562×576, all 18 lines exact incl. Result + Note, footer fixed, status == dialog Result == CLI, JSON, re-import copy) with **UX-16-1 (P2) OPEN** — right-zone summary read `watertight` on re-import.
- **UX R4 (`679b89f`):** **UX-16-1 RESOLVED at `0253c38`**, check 100 final PASS on real pointer `:20` — re-import summary `Repair: "owlbear_deep" — 1 issue remaining (self-intersection)` during dialog and after Close; controls: ship clean `watertight`, clean box, normal raw owlbear `1 issue remaining (non-manifold vertex)`, multi-select `1 of 2 selected objects watertight`; 0 open UX findings.

## Findings & rulings

- **No open findings at `0253c38`; 0 open P0/P1/P2.** UX-16-1 (P2) raised at R3 → **RESOLVED** at `0253c38`. No tester finding raised (engineer state matched the ruling). History: fix7 blind `repaired`, fix13/14 re-baseline audit gap recorded in TEAM_LOG; true-clean NO-GO is a documented limitation, not a finding.
- **D-F16-1:** Objective — make `--deep` on the owlbear cub truly clean, or restore topology-closed without hiding pairs, or rule the best honest state with evidence.
- **D-F16-2:** Research-gated phase — R1 researcher memo + tester baseline/gate; no engineer until ruled.
- **D-F16-3:** Honesty invariants — `repaired`/exit 0 only when actually clean on every check incl. independent `pair_probe`; no hidden residuals; no file tuning; no relaxing the pair check for large meshes.
- **D-F16-4:** Whole-model methods allowed on measured merits (for this dense-pair class only), quantified — supersedes fix15's local-splice preference for this class.
- **D-F16-5:** Budgets — default deep 5 rounds / 600 s; added runtime ≤ ~120 s; peak RSS measured; deterministic; cancellable.
- **D-F16-6:** Regression/controls — ship clean, dragon 1,401, `owlbear_repaired.stl` baseline recorded, corpus 321; any delta ruled old → new.
- **D-F16-7:** Verification — baseline negative self-test + after-gate at the final pin; owner target: exit 0 `repaired` 0 remaining strict 0 pairs kernel-valid, volume within 0.1 %, deterministic, re-repair `checked`.
- **D-F16-8:** Owner-file handling — scratch only (sha `36a599da…13df`); no STLs committed.
- **D-F16-9:** **NO-GO true clean this phase** — measured evidence accepted; documented limitation + future R&D (f32-stable quantization/arrangement solver; clean in-memory reference exists); not an open finding.
- **D-F16-10:** **GO** honest forced bowtie completion at deep finalization — gate (topology zeros + pairs checked > 0 + NM verts > 0), `split_nonmanifold_vertices`, accept only NM 0 + topology zeros + strict else rollback, pair count re-measured honestly (975 → 1,029), explicit trade-off accepted (+54 pairs, still 26 below fix7's 1,055), never exit 0/`repaired`.
- **D-F16-11:** Report/copy — UX contract §1 exact strings, issue outcomes (8/7/1; NM fixed 24; self-intersections blocking 1,029 `{found_pairs:785, intersecting_pairs:1029}`; disconnected fixed 10 `{shells_before:14, shells_after:4}`; thin 223), action `complete_bowtie_splits` ×12, `deep {rounds 3, watertight true, stopped no_progress}`, re-import copy, dialog footer.
- **D-F16-12:** Verification scope — R3 gate asserts the fallback state (true-clean rows documented NO-GO), own pair_probe, determinism, re-deep, re-import, controls, fixtures/corpus, tests; UX check 100 + R3/R4 real-pointer.
- **D-F16-13:** Regression protection — ship/dragon/owlbear_repaired/clean box unchanged, fixtures 1 ruled delta only, corpus 321 identical; baseline `940b7bf` evidence.

## Files touched

- **Code:** `d86e85e` — `crates/repair/src/deep.rs` (+400, incl. `completion_gate`, `complete_residual_bowties_if_topology_closed` and 4 unit tests; no kernel/CLI/schema changes) + `docs/phase3-fix16/ENGINEER_R2_REPORT.md` (+176); `0253c38` — `crates/app/src/lib.rs` (+311/−12, `RepairSummaryState` + 5 `phase38_summary_tests`).
- **Verification tooling:** `tools/verify/phase3_fix16_{probes,gate}.py` (owlbear normal/deep/re-deep/re-import, fix7 output, controls, corpus, peak-RSS wrapper, face-hash diff); `tools/verify/pair_probe` unchanged; evidence `tools/verify/results/phase3-fix16/{baseline,after_r3,after_r4}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (watertight-vs-cleanly-printable meaning, deep bowtie completion + owlbear deep result, selection summary, CLI/JSON deep output, Known limitations incl. owlbear NO-GO, FAQ), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Changed + Fixed entries, this `CLOSEOUT.md`; `docs/phase3/ux.md` §3 + §16 **check 100** (+ 99/98 untouched, 96/97 historical); [`UX_DELTA.md`](UX_DELTA.md), [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md), [`RULINGS.md`](RULINGS.md), [`RESEARCH.md`](RESEARCH.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix16/shots/` (18 `r3-*.png` + 9 `r4-*.png`).

## Where things live / evidence

- Feasibility & route table: [`RESEARCH.md`](RESEARCH.md) §3 (defect anatomy, measured routes), §5.2 (completion recipe), §7 (conclusion).
- Contract: [`UX_DELTA.md`](UX_DELTA.md) §1–§5 (exact report/JSON/re-import/check 100); [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md) (R3 + R4 delta; UX-16-1 resolved).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) §2 baseline, §3 R3 gate PASS, §4 R4 delta, §5 findings/verdict.
- Plan/log/rulings: [`PLAN.md`](PLAN.md) (D-F16-1…8), [`RULINGS.md`](RULINGS.md) (D-F16-9…13), [`TEAM_LOG.md`](TEAM_LOG.md).
- Evidence: `tools/verify/results/phase3-fix16/{baseline,after_r3,after_r4}/`, screenshots `docs/phase3-fix16/shots/{r3,r4}-*.png`, gate `tools/verify/phase3_fix16_gate.py`.

## Follow-ups / residuals

- **True clean for dense-pair meshes (D-F16-9):** remains future R&D — an f32-stable quantization/arrangement solver; a clean in-memory reference exists. Recorded as a known limitation in the guide; the owlbear cub's 1,029 remaining pairs are reported honestly as blocking.
- **DR9-F2 / DR-F13-1** history unchanged in spirit — dense owlbear pairs stay blocking, honestly reported; DR-F14-1 (ship seam rebuild) was resolved in phase3-fix15.
- No new known limitations beyond the documented owlbear true-clean gap; rollback path, determinism and controls verified at the final pin.

## Status

**PASS** — phase3-fix16 verified (R3 + R4 delta) and UX-reviewed (R3 + R4) at final code pin `0253c38`, **0 open P0/P1/P2**; the owner report is resolved honestly: deep repair on the owlbear cub now closes the topology (NM 24 → 0, strict watertight, 4 shells) in 3 rounds and reports the residual 1,029 intersecting pairs as blocking — `Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.` — never claiming it repaired clean; true clean is a recorded NO-GO with measured evidence. Coordinator final gate and `docs/phase3-fix16/STATUS.md` remain.
