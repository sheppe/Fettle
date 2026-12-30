# Phase 3.8-fix 9 (phase3-fix16) — Owlbear cub deep repair: a truly clean result (DR-F16-1)

> **Owner report (2026-12-30):** *"Didn't we have it properly repairing the owlbear cub model? It now fails to fully repair it even after a lengthy deep repair."*
> **Owner file:** `Owlbear_Cub_01_32mm.stl` — 79,993,634 B, 1,599,871 tris, sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df`; source `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`; scratch copy `~/.hermes/cache/scratch/fettle-fix16/owner/` (never commit).
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; researcher diagnoses/prototypes; software-engineer implements; application-tester verifies independently; ux-designer owns any UI/copy contract; technical-writer owns close-out docs.

## Coordinator reproduction (HEAD `940b7bf`; release `fettle` sha256 `71947c87…`, built from `12be96c`)

| Run | Result |
|---|---|
| raw, own `pair_probe` | **785 intersecting pairs** (726 distinct faces), pair-face bbox (−64.23,−24.60,0.00)–(−41.24,−6.33,22.65) → spans most of the 24.62 × 22.81 × 22.86 mm model; 14 shells; 430 boundary edges; 13 NM edges; 24 NM vertices; 4 duplicate; 1 degenerate; 8 inconsistent; volume 4378.087446 mm³ |
| `fettle repair` (normal) | **exit 1**, 27.2 s; `partially_repaired`; 8 found / 5 fixed / 3 remaining: open holes (116 filled, **8 boundary edges remain**), self-intersections **785 → 960**, NM vertices 24 → 12 (8 separated), 13 NM edges fixed, 3 shells; thin walls suppressed (boundary remains); kernel rejected |
| `fettle repair --deep` | **exit 1**, 93.2 s wall (`deep.elapsed_s` 74.8), 3 rounds, `stopped "no_progress"`; post: 0 boundary, 0 NM edges, 0 inconsistent/dup/degenerate, **12 NM vertices remain, 975 intersecting pairs**, 3 shells, 223 thin-wall areas (min 0.008); `Result: Partially repaired — 8 found, 6 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 975 self-intersections (blocking) and non-manifold vertices remain.` |

**History the owner remembers (phase 3.8-fix7, Dec 24):** `--deep` on this file exited **0**, `repaired`, 3 rounds, 28.4 s, 1,600,010 tris, 4 shells, topologically clean (0 boundary / NM edges / NM vertices). **But** the self-intersection check was skipped above 50k tris then; the surviving fix7 output (`fettle-bool/owlbear_repaired.stl`, sha `b4a92c1e…`) measures today: **0 boundary/NM, 4 shells, volume 4378.051474 — and 1,055 intersecting pairs** (839 faces). So it was never pair-clean: fix13 raised the self-intersection check budget (repair: 2M tris) and made residual pairs blocking; fix14's pair-validated bowtie split (D-F14-4) refuses splits that add pairs, so on this dense-pair mesh 16 of 24 bowties stay → deep now ends with 12 NM vertices (topology worse than fix7) and 975 pairs. Neither old nor current state is clean; the old verdict was blind, and recent safety rules cost the topologically closed state without fixing the pairs.

**Recorded audit (verification gap):** fix13/14 re-baselined the owlbear as "fixture numbers unchanged" (785 → 1,020/960 normal, 1,035/975 deep) and never flagged that the owner file had lost its shipped fix7 `repaired` state; the missing check was "every owner-reported model keeps its best-ever verified outcome, or the loss is ruled". Recorded in TEAM_LOG; skill updated after close.

## Objective (D-F16-1)

Make `fettle repair --deep` on the owlbear cub reach a **truly clean** state — **exit 0, `repaired`, 0 remaining, strict watertight (0 boundary/NM edges/NM vertices/inconsistent/degenerate/duplicate), 0 intersecting pairs on an independent ruler, kernel validate OK** — via general methods (no file special-casing), or, if research proves that impossible, rule the best achievable honest state with the evidence. Restore at minimum what fix7 gave (topology closed) *without* hiding pairs.

## Rulings

- **D-F16-1** Objective above.
- **D-F16-2 Research-gated phase:** R1 = **researcher** (root cause + feasibility + prototype + costed recipe in `RESEARCH.md`) and **tester** (baseline + acceptance gate with negative self-test). No engineer until the memo is ruled (engineer R2 = ruled memo + D-rulings).
- **D-F16-3 Honesty invariants:** `repaired`/exit 0 only on a result that is actually clean on every check including pairs (independent `pair_probe`, not only the in-pipeline count); no hidden residuals, no tuning for this file's vertex coordinates, no relaxing the pair check for large meshes.
- **D-F16-4 Whole-model methods allowed on measured merits:** a validated global rebuild/union/remesh may be acceptable as the shipped change if research shows quality and cost (quantify: volume, triangle count, shell structure, unchanged-geometry footprint, thin-wall areas, determinism, runtime, peak memory). This supersedes fix15's local-splice preference *only for this class* (mesh-wide dense pairs) — R2 and the policy get a numbered ruling after the memo.
- **D-F16-5 Budgets (provisional, memo may move):** default deep 5 rounds / 600 s; added runtime ≤ ~120 s and peak RSS measured on the host; deterministic output; no unrecoverable behaviour on interruption (cancellation honoured).
- **D-F16-6 Regression/controls:** owner ship (`DnD_-_Ship_2.stl`) normal/deep clean unchanged (exit 0 `repaired`, 0 pairs, 24,858 tris, vol 690,938.453374, 2.1 s); dragon raw/repaired unchanged (1,401 pairs baseline); `owlbear_repaired.stl` baseline recorded and expected to change only deliberately; generated corpus 321 + fixtures baselines recorded; any delta is ruled by the coordinator (old → new + cause).
- **D-F16-7 Verification (right-sized):** tester R1 builds `tools/verify/phase3_fix16_probes.py` + `phase3_fix16_gate.py`; `--stage baseline` at `940b7bf` must show **target-state checks FAIL (negative self-test) and controls PASS**; R3 `--stage after` at the final code pin must exit 0 with probes, controls, corpus sweep, tests/SPDX/docs/fmt/clippy/layers. Provisional acceptance target for the owner file: `fettle repair --deep` exit 0, `repaired`, 0 remaining, strict watertight, 0 pairs (own `pair_probe`), kernel validate OK, volume within 0.1 % of 4378.087446 mm³ (to be re-ruled with the memo), deterministic across runs, re-repair → `checked` 0 actions; normal repair outcome reported honestly (target also clean if the memory allows — memo decides).
- **D-F16-8** Owner-file handling: scratch only (sha `36a599da…13df`); no STLs committed; heavy scratch in `fettle-fix16/`; never write to `~/.hermes/attachments`.

## Work split / tickets

| Ticket | Owner | Deliverable |
|---|---|---|
| DR16-T1 | researcher | `docs/phase3-fix16/RESEARCH.md`: structure of the owlbear pairs; why deep ends at 975 pairs / 12 NM vertices (vs fix7's 0 NM / 1,055 pairs); prototype the candidate general routes (clean-reference via kernel rebuild/union; structural pair fixes if the overlaps are e.g. near-coincident layers; bowtie completeness trade-off), measured on the real file; GO/NO-GO + costed R2 recipe; failed routes recorded |
| DR16-T3a | application-tester | baseline at `940b7bf` + probes/gate negative self-test + `docs/phase3-fix16/VERIFICATION.md` baseline section |
| DR16-T2 | software-engineer (R2+) | implement the ruled recipe; tests; numbers |
| DR16-T4 | ux-designer (if copy/UI changes) | copy contract + real-pointer check on `:20` |
| DR16-T5 | technical-writer | close-out: CHANGELOG, user guide, `CLOSEOUT.md` |

## Definition of done

Tester gate `--stage after` exit 0 at the final code pin with owner-file target checks PASS (true clean on the independent ruler); controls/regression accounted; no open P0/P1/P2; UX check if copy changed; docs close-out; STATUS; push on the owner's word.
