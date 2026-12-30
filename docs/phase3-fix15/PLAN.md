# Phase 3.8-fix 8 (phase3-fix15) — DR-F14-1: local remesh/boolean at the ship model's seam-overlap clusters

## Owner ask (verbatim)

> "Let's tackle DR-F14-1 next. Use the coding group and /goal-coding-team"

DR-F14-1 (recorded in `docs/phase3-fix14/RULINGS.md` D-F14-7 / `CLOSEOUT.md`): a future phase to resolve the ship model's residual **pre-existing seam-overlap self-intersections** by a **local remesh/boolean** at the seam clusters, if the product wants the model to come out fully repaired. Phase 3.8-fix 7 (phase3-fix14) closed everything else about the owner's `DnD_-_Ship_2.stl` report: repair no longer adds pairs (29 → 25), deep repair is honest (2 rounds, `no_progress` note), thin-wall advisories restored; the remaining 25 intersecting pairs + 6 unsplit bowtie vertices are a documented honest residual.

## Coordinator reproduction at `400fca3` (= fix14 code `8ee9867`; release rebuilt, `target/release/fettle` sha256 `15a81dc1…`)

Fixture: scratch copy `~/.hermes/cache/scratch/fettle-fix15/owner/DnD_-_Ship_2.stl` (1,245,984 B, sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`; never committed).

| | value |
|---|---|
| raw | 24,918 tris, 3 shells (20,050 + 2,436 + 2,432; 689,576.17 / 681.16 / 681.17 mm³), 12 NM "bowtie" vertices, 0 boundary/NM edges, **29 intersecting pairs**, volume 690,938.503316 mm³, 362 thin-wall areas |
| `fettle repair ship.stl -o out.stl --json r.json` | exit 1, `partially_repaired`; action `split_bowtie_vertices ×6`; **pairs 29 → 25** (found 29 / remaining 25, 0 new / 4 resolved), **NM 12 → 6**, 0 boundary / 0 NM edges / 0 dup / 0 degenerate / 0 inconsistent, 3 shells, volume 690,938.509336, 24,918 tris; thin_walls 362; `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `fettle repair ship.stl --deep …` | exit 1, 2 rounds, `deep {rounds: 2, watertight: false, elapsed_s: 1.397, stopped: "no_progress"}`, identical post state (25 pairs, 6 NM); Result ends `Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.` |

Defect anatomy (fix14 `RESEARCH.md` §1): the 29 raw pairs are one **local seam / overlapped-panel defect** at **4 seam clusters** in shell 0 — **C1** (NM0,1,2 at ~(122.886, 72.19, 31.78), 3 NM vertices within 8.5 µm; 11 near pairs + 1 far; layers 0.6–0.9 µm apart), **C2** (NM3 at (108.574, 75.619, 30.85); 1 near + 1 far 1.21 mm), **C3** (NM4–8 at z=21.470, x113.96–115.76, y71.58–72.04; two sub-clusters 6.3 µm / 37–80 µm; 10 pairs, dominated by huge sliver triangles 3998/3992/3993 of 14.7–16.5 mm crossing the local layer), **C4** (NM9,10,11 at (122.0–122.8, −38.6…−39.3, 30.85–31.88); NM10/11 2.0 µm apart; 5 pairs). 18/29 pairs have 2–8.5 µm near-coincident vertex clearance; 11/29 are far-clearance crossings of sliver triangles. Prior negative experiments (fix14 §2): global tolerance weld best 25 pairs (eps 2e-2, vol +0.36 mm³, 1,436 degenerates removed; smaller eps opens boundary), local snap best 14 pairs (eps 5e-2, vol +0.005, 68 tris removed), near-dup face deletion 46–49 pairs + boundary, dropping small fans 26–42 pairs, simplify skipped while blocking.

## Goal (definition of done)

A **general, safe mechanism inside `fettle repair`** (no file special-casing) that resolves the seam-overlap self-intersection class locally, such that the owner's ship comes out **fully clean**:

- after `fettle repair ship.stl` (normal): **strict watertight** — 0 boundary edges, 0 non-manifold edges, 0 non-manifold vertices, 0 inconsistent edges, 0 degenerate triangles, 0 duplicate faces, **0 intersecting pairs** (independent `pair_probe`), positive volume, **volume preserved** within the ruled tolerance (D-F15-4), the 3 shells and the two small shells intact; status **`repaired`** (or the existing clean-with-warnings verdict when the 362 thin-wall advisories remain), **exit 0**, `issues_remaining == 0`; advisories (thin walls 362) and the 3 disconnected pieces note per existing rules; deterministic (repeated runs byte-identical), STL round-trip durable (re-read output: 0 pairs / 0 topo defects);
- `--deep` on the repaired output is a clean no-op (`stopped: "clean"`, exit 0);
- runtime within the ruled budget (D-F15-5);
- **no regressions**: dragon raw/repaired 1,401 pairs unchanged unless the pass is ruled to apply there; owlbear raw 960 / 975, owlbear_repaired 1,055, cube_spike 6, cavity fixtures 4,110.054449 / 31,363.279, generated corpus 321 status histogram, existing unit tests — all either unchanged or a deliberately ruled improvement with recorded old → new;
- if no safe general mechanism exists (research negative), **do not ship a risky heuristic**: record the evidence and close DR-F14-1 as a documented negative result (D-F15-6).

## Rulings

- **D-F15-1 — research-first round shape.** R1: `@researcher` feasibility + prototype memo (`docs/phase3-fix15/RESEARCH.md`, authoritative for R2) + `@application-tester` baseline/acceptance-probe/gate scaffolding at the current pin (`400fca3`). R2: `@software-engineer` implements the memo's costed recipe (after coordinator ruling); R3: tester verification at the pin + `@ux-designer` real-pointer review of the final ship flow (checks 96–98 status / a new check if the outcome changes); R4: `@technical-writer` close-out. No speculative engineer work in R1 (no certain sub-fix exists yet).
- **D-F15-2 — honesty and safety invariants.** The local pass must never make a mesh worse: never create a new intersecting pair, never break strict watertightness of an input that had it, never delete a non-zone shell or region, never fabricate a clean verdict; if the local result fails validation (residual pairs, boundary edges, NM edges/vertices, inconsistent winding, volume drift over tolerance, non-determinism), **roll the zone back** to the pre-pass mesh and keep the honest residual report (existing partial copy). All existing verdict/copy rules stand (D-F9/D-F13/D-F14); thin walls stay advisory; `issues_found = fixed + partial + unfixed + flagged`; one result sentence (CLI == dialog == status).
- **D-F15-3 — algorithm family (charter):** local surgery on bounded seam zones — isolate the defect zone (intersecting-pair triangles + bowtie vertices + near-coincident/sliver neighbours, grown to a clean boundary loop), rebuild that zone cleanly (e.g. local SDF/voxel remesh, local boolean/union of the overlapping panels, protected deletion + hole fill/re-triangulation, or a hybrid), re-stitch to the untouched boundary loop with existing repair machinery, validate. Parameters must be derived from mesh scale/geometry (no per-file constants); deterministic.
- **D-F15-4 — volume & geometry tolerance (initial; research may propose tighter/looser with numbers, coordinator rules).** Total |ΔV| ≤ 0.01% of input volume (≈ 69 mm³ on the ship) AND non-zone shells unchanged (volume to ≤ 0.01 mm³); the pass must only modify triangles in the zone (measure changed-triangle count outside the zone = 0). Report exact ΔV. Strict watertightness and 0 pairs are hard requirements.
- **D-F15-5 — runtime budget (initial).** Normal repair on the ship stays within ~10 s wall (current 0.7–1.4 s; the local pass may add seconds); if the pass triggers on larger fixtures (dragon 500k, owlbear 1.6M) it must stay within the existing repair budgets and not regress their runtimes materially; research reports measured costs and proposes the trigger/cost guard.
- **D-F15-6 — negative-result protocol.** If the prototype cannot reach the clean state safely, the memo must say so with measured evidence and the phase closes with no product code change (docs only: RESEARCH + CLOSEOUT/STATUS recording the negative result and what was tried). Do not widen scope to global tolerance/snapping/default heuristics (D-F14-7 stands).
- **D-F15-7 — right-sized verification** (carried): the phase's probes + touched tests + owner fixtures (ship, dragon, owlbear, cube, cavities) + generated corpus 321 + cheap hygiene (fmt/clippy/workspace tests/SPDX/layers/docs); no earlier fix gates; deliberate re-baselines recorded old → new in this phase's VERIFICATION; earlier phases keep their records.
- **D-F15-8 — owner file handling:** scratch only (`fettle-fix15/owner/`, sha256 pinned above); never commit STL/owner files; `desk.sh` copied into `fettle-fix15/desk.sh` for app-level capture (`DISPLAY=:20`).

## Tickets (R1)

| Ticket | Owner | Deliverable |
|---|---|---|
| R15-T1 | @researcher | `docs/phase3-fix15/RESEARCH.md` — seam-zone definition; candidate local mechanisms prototyped and measured on the ship (pairs/topology/volume/time/determinism) + on dragon/owlbear/cavity/cube; recommendation + go/no-go; costed R2 recipe (files/fns/tests/budgets/failure handling) |
| R15-T3a | @application-tester | Baseline at `400fca3` (ship 25 pairs / 6 NM / partial / deep 2 rounds; probes + gate skeleton `tools/verify/phase3_fix15_{probes,gate}.py`, `tools/verify/results/phase3-fix15/baseline/`); acceptance probes for the expected clean end state + regression fixtures; negative self-test at baseline (clean-state checks fail, controls pass) |
| R15-T2 (R2) | @software-engineer | Implement the ruled recipe in `crates/repair` (and geom/kernel as needed) + tests; numbers at the pin |
| R15-T3b (R3) | @application-tester | Independent verification at the final pin: ship clean state, invariants, regression fixtures, corpus, gate PASS |
| R15-T4 (R3) | @ux-designer | Real-pointer `:20` review at the final pin: ship Repaired dialog/status (existing clean-repair state) + updated check 96/97 if copy changes; findings UX-15-N |
| R15-T5 (R4) | @technical-writer | Close-out: `CHANGELOG.md`, `docs/user-guide.md` (repair/deep sections), `docs/phase3-fix15/CLOSEOUT.md` (or negative-result close-out) |

## Owned paths

- @researcher: `docs/phase3-fix15/RESEARCH.md`, scratch prototypes (`fettle-fix15/researcher/`). No product code.
- @software-engineer (R2): `crates/repair/**`, `crates/geom/**`, `crates/kernel/**`, `crates/ops/**`, `crates/scene/**`, `crates/cli/**`, `crates/app/**` (only if needed), tests; report `docs/phase3-fix15/ENGINEER_R2_REPORT.md`.
- @application-tester: `tools/verify/phase3_fix15_*.py`, `tools/verify/results/phase3-fix15/**`, `tools/verify/pair_probe/**` (tools), `docs/phase3-fix15/VERIFICATION.md`.
- @ux-designer: `docs/phase3-fix15/UX_*.md`, `docs/phase3-fix15/shots/**`, `docs/phase3/ux.md`.
- @technical-writer: `CHANGELOG.md`, `docs/user-guide.md`, `docs/phase3-fix15/CLOSEOUT.md`.
- Coordinator: `PLAN.md`, `TEAM_LOG.md`, `RULINGS.md`, `STATUS.md`, briefs.

## Verification (final)

`python3 tools/verify/phase3_fix15_gate.py --stage after` exit 0 at the final code pin (or, on a negative result, the RESEARCH/CLOSEOUT evidence reviewed and no code change); `VERIFICATION.md` final verdict PASS with 0 open P0/P1/P2; UX real-pointer PASS; writer close-out; coordinator final gate on the settled tree (fmt/clippy/workspace tests/SPDX/layers/docs).

## Fixtures / tools

- owner: `DnD_-_Ship_2.stl` (sha256 `8caa4f02…e670`, scratch).
- regression fixtures: dragon raw/repaired (500k), owlbear raw/repaired (1.6M) at `~/.hermes/cache/scratch/fettle-bool/` (re-create from owner media if pruned), cube_spike, cavity `owl_sub5_out` (scratch / generator), generated corpus 321.
- `tools/verify/pair_probe` (independent pair count), `tools/verify/check_mesh.py`.
- Code: `crates/repair/src/{lib,deep,topology,pinch,fill}.rs`, `crates/geom/src/{intersect,split_offset,diagnose}.rs`, `crates/kernel` (manifold-rust).
