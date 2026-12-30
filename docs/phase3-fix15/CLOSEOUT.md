# Phase 3.8-fix 8 (phase3-fix15) — close-out: DR-F14-1 seam-zone rebuild — the ship model now repairs fully clean

**Owner ask (verbatim, 2026-12-30):** "Let's tackle DR-F14-1 next. Use the coding group and /goal-coding-team". DR-F14-1 was the fix14 follow-up: resolve the residual pre-existing seam-overlap self-intersections on `DnD_-_Ship_2.stl` with a general **local** seam repair. **Final code pin:** `12be96c` (`fix(repair): seam-zone splice clean reference + guarded zone remesh (DR15-T2)`). **Baseline:** `400fca3` (= fix14 code `8ee9867`). **Review HEAD:** `0fa6f0c` (docs/tools only above the pin). **Status:** PASS — **DR-F14-1 RESOLVED**, 0 open P0/P1/P2.

## Baseline at `400fca3` (fix14 state)

- Owner file `DnD_-_Ship_2.stl` (1,245,984 B, sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`, 24,918 tris, 3 shells, 12 NM "bowtie" vertices, 29 intersecting pairs at 4 seam clusters, vol 690,938.503316 mm³, thin 362; scratch only, never committed).
- Normal repair: exit 1 `partially_repaired` 0.76 s — `split_bowtie_vertices ×6`, pairs **29 → 25**, NM **12 → 6**, thin 362, `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- Deep repair: exit 1, **2 rounds `stopped: "no_progress"`**, identical post state (25 pairs, 6 NM) with the honest `Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.`
- Baseline negative self-test: gate `--stage baseline` **10/10 clean-state acceptance checks fail, 15 controls pass**.

## Research verdict (RESEARCH.md) — GO

- **Mechanism (accepted, D-F15-9):** a gated **clean-reference + local splice**. The kernel builds a clean reference solid (`rebuild_solid(WindingRule::Positive)` + `simplify(diag·4.3e-6)`, f32 quantise + zero-area filter — 0.48 s + 0.03 s on the ship); the pass splices **only** the raw-face components containing intersecting-pair faces or bowtie-vertex faces (**8 components / 155 raw faces = 0.62 %**, in 4 seam clusters) against reference faces matched 1:1 by boundary loops (**238/238 loops, 509/509 edges**); every other raw face is restored **bit-identically**. Validated, else rolled back.
- **Rejected alternatives (all measured):** surgical deletion+fill stalls at 11–22 pairs; local SDF would need ≤2–5 µm voxels (850–13,300 s per cluster); global simplify leaves 1 pair and changes 1,305 verts; self-boolean 23–81 pairs; box-cut local rebuild leaves topology defects and alters 156–914 outside faces.
- **Shipped guards (D-F15-10):** closed, edge-manifold, consistently wound, duplicate-/degenerate-free input; checked pairs 1–100; ≤150,000 triangles; 1–8 pair clusters (gap 0.005·diag), each cluster bbox ≤ 25 % of the mesh diagonal; tolerance ladder `[1×, 0.5×, 2×, 0.25×, 4×]·diag·4.3e-6` (ship accepted at 1×); outside-zone faces emitted bit-exact; final validation (strict watertight, 0 pairs, 0 boundary/NM edges, 0 bowtie vertices, shell count, per-shell drift ≤ 0.01 mm³, |ΔV| ≤ 0.01 %, kernel validate + inspect); rollback on any mismatch; cancellable. Trigger skips dragon (1,401 pairs / 500k tris), owlbear (785–1,055 / 1.6M), cube_spike (cluster 65 % diag), cavities and box.

## What changed for users

- **Repair now rebuilds small localized overlapping-seam zones (D-F15-9/10/11).** On a closed mesh in the gate, the only action is `remesh_seam_zones` (count = seam zones rebuilt; message `Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces.`), with `Fixed: resolved {pairs} self-intersection(s) (rebuilt {zones} seam zone(s)).` — ship: `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).` — plus the existing `Fixed: resolved 12 non-manifold vertices.` for bowties it also removes. Every face outside the seam zones is unchanged bit-for-bit.
- **The owner ship now repairs fully clean.** Normal repair: **exit 0, `Repaired`** — 2.11 s, 24,858 tris / 11,781 verts, 3 shells (19,990 + 2,436 + 2,432; small shells 681.164963 / 681.166910 unchanged — Δ 0.0), volume **690,938.453374 mm³** (Δ **−0.049942 mm³ = −0.072 ppm**, tolerance 69.09 mm³), pairs **29 → 0** (independent `pair_probe`, strict true), bowties **12 → 0**, boundary/NM edges/inconsistent/degenerate/duplicate/loose 0, kernel `NoError`, thin walls **360** areas (was 362 — the rebuilt zone faces are re-measured; advisory only, detail min 0.012 mm displayed 0.01), 3 disconnected pieces unchanged; `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (CLI == dialog == status; `Close` only — no deep offer, no `Note:`; dialog 562×450 at 1280×800 and 960×600).
- **Idempotent and durable.** Output deterministic (sha256 `492287c0518e7eb751166155490984c882a010ee3d2b529c415696e547dad1b0` twice); own STL face-key analysis: **24,763 raw faces bit-identical, 155 removed, 95 added** in 8 components all anchored on raw pair faces (37) or bowtie-vertex faces (105), 0 unanchored; saved-STL re-read clean; re-running repair on the clean output gives `checked`, actions `[]`, byte-identical output; re-import reads `Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- **Deep repair on the raw ship finishes in round 1:** exit 0, 2.41–2.50 s, `deep {rounds: 1, watertight: true, elapsed_s: 2.051, stopped: "clean"}`, `actions [remesh_seam_zones ×4]`, same `Repaired` Result, no `Note:`, `notes[] []`; deep on the output is a clean no-op (`stopped: "clean"`, `checked`).
- **Rollback keeps the honest partial path.** A mesh that passes the trigger but fails validation (fixture `wavy_dent_rollback`) is left untouched: exit 1 `could_not_repair`, no remesh action, pairs 12 → 12, geometry unchanged, existing honest copy. Outside-gate meshes (dragon 1,401; owlbear 960 normal / 975 deep) are unchanged and stay honestly partial.

## Numbers (baseline `400fca3` → final `12be96c`)

| | Baseline `400fca3` | Final `12be96c` |
|---|---|---|
| Normal exit / verdict / wall | exit 1 `partially_repaired` 0.76 s | **exit 0 `repaired` 2.11 s** |
| Triangles / shells | 24,918 / 3 | 24,858 / 3 (small shells 681.164963 / 681.166910 unchanged) |
| Intersecting pairs | 29 → 25 | **29 → 0** (strict true) |
| Non-manifold vertices | 12 → 6 | **12 → 0** |
| Volume | 690,938.509336 (Δ +0.0060) | 690,938.453374 (Δ −0.049942 mm³ = −0.072 ppm) |
| Thin walls | 362 | 360 (advisory, min 0.012 mm) |
| Remaining / fixed | 2 found, 0 fixed, 2 remaining | **2 found, 2 fixed, 0 remaining** (warnings 2, notes `[]`) |
| Action | `split_bowtie_vertices ×6` | `remesh_seam_zones ×4` |
| Deep on raw ship | exit 1, 2 rounds `no_progress` (25 pairs) | **exit 0, 1 round `clean`**, same Repaired Result |
| Re-run on output | not idempotent | `checked`, 0 actions, byte-identical |

## Verification summary

- **R3 gate `--stage after` → PASS (exit 0) at `12be96c`:** probes **41/41** (69.8 s) covering owner normal/deep, exact UX copy, JSON fields/details, determinism, idempotence, round-trip, budget checks; controls byte-identical to baseline (`clean_box`, `bowtie_thin`, `closed_pin_thin`, `cross_bowtie`, `cube_spike_120k`); **rollback E2E** `wavy_dent_rollback`; regression fixtures **0 deltas** (dragon 1,401/1,401; owlbear raw 960 normal / 975 deep; owlbear_repaired 1,055; cube 6; cavities 4,110.054449 / 31,363.279 unaffected); generated corpus **321 histogram identical** (clean 26 · checked 20 · repaired 250 · flagged 25, 0 deltas); checks PASS — workspace **374 passed / 0 failed / 0 ignored** (+10: kernel 2, seam unit 5, integration 3), SPDX **111/111**, docs **27/27**, fmt/clippy/layers/license/release/static audit.
- **Baseline negative self-test (`400fca3`):** 10/10 clean-state checks fail, 15 controls pass; corpus 321 identical to fix14.
- **UX R3 real-pointer `:20` (`823b34e`):** **check 99 PASS** at `12be96c` — dialog 562×450 at both sizes, exact lines painted (`Found 29 …` + `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`, `Found 12 …` + `Fixed: resolved 12 non-manifold vertices.`, 3 disconnected, 360 thin-wall warning, `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`), `Close` only (gap 15 / right 16, no scrollbar, no deep offer, no Note), app == CLI exact (24,858 tris / 0 / 0 / vol 690,938.453374 / 360), re-import `Checked`, clean control (98) PASS, partial regression (`bowtie_thin`) unchanged; **no UX-15 findings**, 0 open P0/P1/P2.

## Findings

- No open findings at `12be96c`; **no UX-15 items** (UX-15-1… none). Baseline history (fixed in fix14): UX-14-1/2/3 closed, check 96/97 remain historical for the fix14 pin (`8ee9867`) and stay the contract for meshes that still end partial/`no_progress`; active owner-ship check is **99**, clean control **98**; 81/82/94/95 untouched.
- Observation only (UX R3, pre-existing/outside check 99): the untouched generic partial copy still says `1 non-manifold vertices` / `(1 remain)` for a single-vertex unfixed residue (`bowtie_thin` report); no change ruled.

## Rulings D-F15-1…12 (full text in `PLAN.md` + `RULINGS.md`)

- **D-F15-1:** Research-first round shape — R1 researcher feasibility/prototype memo + tester baseline/gate; R2 engineer implements the ruled recipe; R3 tester verification + UX real-pointer review (new check 99); R4 writer close-out.
- **D-F15-2:** Honesty and safety invariants — never make a mesh worse, never create a pair, never break strict watertightness, never delete a non-zone shell/region, never fabricate a clean verdict; any failed validation rolls the zone back to the pre-pass mesh and keeps the honest partial report; existing verdict/copy rules stand.
- **D-F15-3:** Algorithm family — local surgery on bounded seam zones (isolate defect zone, rebuild cleanly, re-stitch to untouched boundary loop, validate); parameters from mesh scale/geometry, no per-file constants, deterministic.
- **D-F15-4:** Volume and geometry tolerance — total |ΔV| ≤ 0.01 % of input volume (≈ 69.09 mm³ on the ship) AND non-zone shells unchanged to ≤ 0.01 mm³; non-zone changed-triangle count = 0; report exact ΔV; strict watertightness and 0 pairs hard requirements.
- **D-F15-5:** Runtime budget — normal repair on the ship ~≤10 s wall; no material regression on larger fixtures if the pass triggers; research reports measured costs.
- **D-F15-6:** Negative-result protocol — if no safe general mechanism exists, record the negative result with evidence and ship no code; do not widen scope to global tolerance/snap heuristics.
- **D-F15-7:** Right-sized verification — phase probes + touched tests + owner fixtures (ship, dragon, owlbear, cube, cavities) + generated corpus 321 + cheap hygiene; no earlier fix gates; deliberate re-baselines recorded old → new.
- **D-F15-8:** Owner file handling — scratch only (`fettle-fix15/owner/`, sha256 pinned); never commit STL/owner files.
- **D-F15-9:** GO — global kernel `rebuild_solid` allowed as an **internal clean-reference oracle**; shipped mesh changes only the seam zones (outside-zone faces bit-identical, 0.62 % of faces), tolerance ladder `[1×, 0.5×, 2×, 0.25×, 4×]·diag·4.3e-6`, placement after weld + pre diagnostics before the repair stages, action `remesh_seam_zones` (count = clusters), no deep/predicate changes; validate + rollback.
- **D-F15-10:** Trigger thresholds adopted as general scale-derived cost/scope guards (closed/edge-manifold/consistent/dup-free/deg-free; checked pairs 1–100; ≤150k tris; 1–8 clusters, each ≤ 25 % diag; positive volume, no scale warning); other fixtures byte-identical; corpus sweep rules any delta.
- **D-F15-11:** Expected owner clean outcome + copy — 24,858 tris, 3 shells, 0 pairs, strict, vol 690,938.453374, thin 360 (was 362; advisory delta accepted), 2 found / 2 fixed / 0 remaining, `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`, `result: repaired` exit 0, `Close` only, `actions_taken` only `remesh_seam_zones`, re-run `checked`, deep round 1 clean.
- **D-F15-12:** Verification scope — probes (owner clean state, invariants, regression fixtures, corpus 321, rollback, determinism/idempotence), gate `--stage after` exit 0, fresh VERIFICATION R3 section, UX real-pointer at final pin, writer close-out, coordinator final gate; no earlier fix gates.

## Files touched

- **Code (`12be96c`, 7 files +1,584/−37 incl. `ENGINEER_R2_REPORT.md`):** `crates/kernel/src/lib.rs` (`rebuild_solid_positive_simplified`), new `crates/repair/src/seam.rs` (trigger, clustering, ladder, splice, validation, rollback), `crates/repair/src/{lib,deep,topology}.rs`, `crates/repair/tests/seam_splice.rs` (3 integration tests, plus kernel 2 + seam unit 5).
- **Verification tooling:** `tools/verify/phase3_fix15_{probes,gate}.py` (owner/deep/re-run/rollback/controls/corpus probes), `tools/verify/pair_probe` (`--pairs-out`), fixture builders (`wavy_dent_rollback`, controls, corpus 321); evidence `tools/verify/results/phase3-fix15/{baseline,after_r3}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (Seam-zone rebuild bullet, Reading the Repair report, Deep repair, Repair scope, Large models, CLI `fettle repair`, JSON reports, Known limitations, FAQ), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Added/Changed/Fixed entries, this `CLOSEOUT.md`; `docs/phase3/ux.md` §3 + §16 **check 99** (+ 96/97 marked historical); [`UX_DELTA.md`](UX_DELTA.md), [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md), [`VERIFICATION.md`](VERIFICATION.md), [`RULINGS.md`](RULINGS.md), [`RESEARCH.md`](RESEARCH.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix15/shots/` (12 `r3-*.png`).

## Where things live / evidence

- Feasibility & design: [`RESEARCH.md`](RESEARCH.md) (seam anatomy, candidate table, parity/splice design, trigger costs, R2 recipe).
- Contract: [`UX_DELTA.md`](UX_DELTA.md) §0–§7 (exact ship copy, JSON, layout, deep/re-run, history); normative `docs/phase3/ux.md` §3 + §16 **check 99**; after [`UX_R3_REVIEW.md`](UX_R3_REVIEW.md) (PASS at `12be96c`).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) §2 baseline, §4 R3 gate PASS (owner numbers, outside-zone invariance, rollback, deep, corpus, checks), §5 findings/verdict.
- Plan/log/rulings: [`PLAN.md`](PLAN.md) (D-F15-1…8), [`RULINGS.md`](RULINGS.md) (D-F15-9…12), [`TEAM_LOG.md`](TEAM_LOG.md).
- Evidence: `tools/verify/results/phase3-fix15/{baseline,after_r3}/`, screenshots `docs/phase3-fix15/shots/r3-*.png`, gate `tools/verify/phase3_fix15_gate.py`.

## Follow-ups / residuals

- **DR-F14-1 RESOLVED** — the ship model's pre-existing 29 seam-overlap pairs (and 12 bowtie vertices) now repair clean (29 → 0, 12 → 0, 0 remaining, volume preserved within −0.072 ppm, outside-zone 24,763 faces bit-identical).
- **Remaining queued (unchanged):** DR-F13-1 (owlbear fill-cluster residual pairs) and far-future DR9-F2 full elimination; dense/diffuse self-intersection models outside the seam-zone gate — the 500k-triangle dragon head (1,401 pairs) and the 1.6M-triangle owlbear (960 normal / 975 deep) — remain honestly partial by design.
- No new known limitations; rollback path verified (`wavy_dent_rollback` → honest `could_not_repair`, geometry unchanged).

## Status

**PASS** — phase3-fix15 verified and UX-reviewed at final code pin `12be96c`, **0 open P0/P1/P2**; **DR-F14-1 resolved** — the owner's ship model now finishes `Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight.` with 0 intersecting pairs, 0 non-manifold vertices and preserved volume. Coordinator final gate and `docs/phase3-fix15/STATUS.md` remain.
