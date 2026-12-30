# Phase 3.8-fix 9 (phase3-fix16) — STATUS

**Verdict: PASS** — final code pin **`0253c38`** (`crates/` unchanged above it), head `4f4ec46` + this STATUS commit, **0 open P0/P1/P2**, working tree clean. **DR-F16-1 (owner report on the owlbear cub) closed as: NO-GO true clean this phase (documented); GO honest topology-completed partial shipped; UX-16-1 fixed and resolved.**

## Owner report → outcome

> *"Didn't we have it properly repairing the owlbear cub model? It now fails to fully repair it even after a lengthy deep repair."*

`Owlbear_Cub_01_32mm.stl` — 1,599,871 tris, sha256 `36a599da…13df` (scratch only).

- **What was true before:** fix7 (Dec 24) deep repair exited 0 `repaired`, 3 rounds, 28.4 s, topologically clean, 4 shells — **but the self-intersection check was skipped above 50k tris then**; its surviving output measures **1,055 intersecting pairs** today. fix13 made pairs blocking (repair budget 2M tris) and fix14's pair-validated bowtie split (D-F14-4) refuses fan moves that add pairs → baseline at `940b7bf`: normal exit 1 (960 pairs, 8 boundary, 12 NM); **deep exit 1, 3 rounds `no_progress`, 975 pairs + 12 NM vertices**, 3 shells (diag), thin 223, 101.5 s. The old "fully repaired" was never pair-clean; the later state was honest but lost fix7's topology-closed result.
- **Audit gap recorded:** fix13/14 re-baselined owlbear numbers as accepted fixture deltas (1,020 → 960, 1,035 → 975) without the rule "owner-reported models keep their best-ever verified outcome, or the loss is ruled." Now recorded in TEAM_LOG + skill.

## Research (`e98a61d`, RESEARCH.md 482 lines) — NO-GO true clean, GO honest fallback

- **Defect:** 785 raw → 960 normal → **975 deep** pairs, 57–59 whole-model micro-clusters (median pair clearance 20.5 µm, 633/785 shallow fold-overs/crossing walls, **924/975 intra main shell**); the 12 deep NM vertices are fill-patch bowties refused by D-F14-4.
- **Every general route measured, none yields a clean binary STL:** tolerance weld best 263 pairs + 6,434 degenerate faces; inter-shell union can't cover 924 intra pairs; kernel `rebuild_solid(Positive)` on the deep mesh → pairs 0 **in-memory**, 99.934 % faces bit-identical, 14–20 s, 1.67 GB — but 157 degenerate slivers → f32 STL pairs 40 / boundary 238 / deg 160 / 44 shells; simplify ladder, pre-simplify, f32 import, cleanup chain (in-memory strict/pairs 0/0 NM but f32 STL ≥ 4 pairs + 2 NM, >220 s, non-monotone) all fail. Details RESEARCH §3/§7.
- **Best honest state:** forced bowtie completion on the deep output → NM 12 → 0, strict topology true, **1,029 pairs reported blocking**, 4 shells, volume unchanged, 223 thin, deterministic, exit 1. (26 pairs fewer than fix7's 1,055.)

## Shipped (`d86e85e` + `0253c38`)

- **Deep finalization bowtie completion** (`crates/repair/src/deep.rs`, D-F16-10): when deep stops after ≥1 executed round with boundary/NM edges/inconsistent/degenerate/duplicate all 0, pairs checked > 0 and NM vertices > 0 → `split_nonmanifold_vertices` (existing, unchanged); accept only if NM vertices → 0 and all topology counters stay 0 and strict topology true; else exact rollback; no kernel; cancellable. New action `complete_bowtie_splits` ×12, message `Split 12 remaining bowtie vertices to close topology; intersecting pairs remain blocking.`
- **Copy** (UX contract, D-F16-11): `Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).`; `Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. …`; `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`; `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.` Deep dialog 562×776 @1280×800, 562×576 @960×600 (scrolls, fixed footer `Try deep repair (slower)` + `Close`). Never `repaired`, never exit 0. Re-import → `Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. …` with `Close` + `Try deep repair (slower)`.
- **App summary fix (UX-16-1, `0253c38`, `crates/app/src/lib.rs`):** per-object `RepairSummaryState` tied to object id + `mesh_digest`; a current report with blocking issues remaining overrides the fast strict-watertight summary → `Repair: "{name}" — 1 issue remaining (self-intersection)`; multi-selection excludes it from the watertight count; stale/clean/no report unchanged. CLI/repair untouched.

## Numbers (baseline `940b7bf` → final `0253c38`, independent tester)

| metric | baseline | final |
|---|---|---|
| raw | 1,599,871 tris, 14 shells, 430 boundary, 13 NM edges, 24 NM, 4 dup, 1 deg, 8 inc, **785 pairs**, vol 4,378.087446 | same |
| normal | exit 1, `partially_repaired`, 8/5/3 — 960 pairs, 8 boundary edges, 12 NM, 3 shells, tri 1,600,004 | **unchanged** (core equal) |
| deep | exit 1, 3 rounds `no_progress` — 975 pairs, **12 NM vertices**, 0 boundary/NM edges, 3 shells, vol 4,378.051471, thin 223, 101.5 s | **exit 1, `partially_repaired`, 8 found / 7 fixed / 1 remaining (self-intersections)**; 3 rounds `no_progress`, `deep.watertight true`; **1,029 pairs** (own `pair_probe`, 823 faces, strict true), **0 NM vertices**, boundary/NM edges/inconsistent/deg/dup 0, **4 shells (1,599,948 + 38 + 14 + 10)**, vol 4,378.051471398857 (Δ −8.22 ppm vs raw), **thin 223**, kernel valid, determinism sha **`d52afb4d…`** twice, wall 100.4–106.4 s (deep 74.7–80.0 s), RSS ~793 MB |
| re-deep on output | not idempotent (975 pairs) | gate false → `could_not_repair`, rounds 2, actions [], faces identical (normals differ) |
| fix7-era output | 1,055 pairs (0 NM) | unchanged 1,055 (EXPECTED: NM 0 → gate false) |
| ship `DnD_-_Ship_2.stl` | `repaired` 24,858 tris, 0 pairs, vol 690,938.453374, thin 360, 2.1 s | **byte-identical output sha `492287c0…`** |
| dragon raw/repaired | 1,401 pairs | unchanged |
| corpus 321 | clean 26 · checked 20 · repaired 250 · flagged 25 | identical |

## Verification at final pin `0253c38`

| Stage | Result |
|---|---|
| Baseline `940b7bf` (tester R1, `cb56adc`/`cc49e4d`) | gate `--stage baseline` PASS as negative self-test: 7/7 target-state checks fail, 18 controls pass; baseline numbers recorded |
| Researcher R1 (`e98a61d`) | NO-GO true clean + GO fallback; routes measured in RESEARCH §3/§7 |
| UX R2 (`4e4284c`) | copy contract + check 100 (plain integer counts; 4-shell fixed line) |
| Engineer R2 (`d86e85e`) | `deep.rs` completion pass + 4 tests; owner numbers as final; copy byte-exact; post-JSON consistency fixed; controls; corpus; 378 tests |
| Tester R3 (`bf7a52f`/`6922ab6`) | **gate `--stage after` exit 0**, VERIFICATION PASS at `d86e85e`: own pair_probe 1,029 / strict true, 4 shells (1,599,948+38+14+10), NM 24→0, volume, thin 223, copy byte-exact, determinism sha ×2, re-deep/re-import, controls byte-identical, fixtures **1 ruled delta** (owlbear_raw_deep 975→1,029), corpus 321 identical, 378 tests, SPDX 111/0, docs 27/27; true-clean rows documented **NO-GO (D-F16-9)**; 0 open P0/P1/P2 |
| UX R3 (`5859684`) | check 100 **core PASS** on `:20` (deep dialog 562×776/562×576, exact lines painted, footer, status; app == CLI; 106–126 s) — **UX-16-1 (P2) open**: re-import summary said `watertight` while 1,029 pairs blocking |
| Engineer R3 (`0253c38`) | UX-16-1 fix: `RepairSummaryState` + 5 `phase38_summary_tests`; CLI/repair output sha unchanged; 383 tests |
| UX R4 (`679b89f`) | **UX-16-1 RESOLVED**, check 100 final PASS: summary `Repair: "owlbear_deep" — 1 issue remaining (self-intersection)`; controls: ship `watertight`, clean Box, normal owlbear `1 issue remaining (non-manifold vertex)`, multi-select `1 of 2 selected objects watertight`; 9 `r4-*.png` |
| Tester R4 (`3f3ffda`/`9237427`/`13998d2`) | **final pin `0253c38` PASS**: app-only diff (+311/−12), clean build, one deep run **unchanged sha `d52afb4d…`** + 16/16 delta comparisons, **383 tests**, SPDX 111/0, docs 27/27, fmt/clippy/layers/license/release/static audit; 0 open P0/P1/P2 |
| Writer R5 (`4f4ec46`) | CHANGELOG + user guide + `CLOSEOUT.md` (96 lines); check_docs 27/27 |
| Findings | UX-16-1 (P2) opened → **fixed at `0253c38` → RESOLVED**; no other findings; 0 open P0/P1/P2. True-clean limitation recorded (D-F16-9), not a finding. |

## Rulings (`RULINGS.md`)

D-F16-1 objective · D-F16-2 research-gated · D-F16-3 honesty invariants (clean = independent pair probe) · D-F16-4 whole-model methods allowed on merits · D-F16-5 budgets · D-F16-6 regression/controls · D-F16-7 verification right-sized + negative self-test · D-F16-8 owner-file handling · **D-F16-9** true clean NO-GO this phase (documented limitation; future R&D = f32-stable quantization/arrangement solver; clean in-memory reference exists) · **D-F16-10** GO honest forced-bowtie-completion at deep finalization (gate, accept/rollback, never exit 0; trade-off 975 → 1,029 pairs accepted) · **D-F16-11** report/copy (UX contract) · **D-F16-12** verification (after-gate asserts fallback state; true-clean rows documented NO-GO) · **D-F16-13** regression protection.

## Key files

- Code: `crates/repair/src/deep.rs` (completion gate + pass + tests), `crates/app/src/lib.rs` (`RepairSummaryState` + summary decision + 5 tests).
- Evidence: `tools/verify/phase3_fix16_{probes,gate,r4_delta}.py`, `tools/verify/results/phase3-fix16/{baseline,after_r3,after_r4}/`; `docs/phase3-fix16/{VERIFICATION,RESEARCH,UX_DELTA,UX_R3_REVIEW,ENGINEER_R2_REPORT,ENGINEER_R3_REPORT (if committed),CLOSEOUT}.md`, `shots/r3-*.png` (18), `shots/r4-*.png` (9), `docs/phase3/ux.md` check 100.
- Pins: baseline `940b7bf`; fallback `d86e85e`; final `0253c38`; binaries (tester clean builds) `d86e85e`: fettle `db18aacd…`, app `fa9e8c94…`; `0253c38`: fettle `fd92306f…` (differs only by build-dir path), app `61082871…`; UX R4 app `ceaa794a…`.
- Owner file scratch only: `~/.hermes/cache/scratch/fettle-fix16/owner/Owlbear_Cub_01_32mm.stl`.

## Follow-ups (not blockers)

- **True clean on dense-pair meshes** (owlbear and similar): needs the f32-stable reconstruction/quantization solver (RESEARCH §5.3) — deliberate future R&D, not scheduled. The clean in-memory reference (`pairs 0`, 99.93 % faces preserved, 1.67 GB) is the starting point.
- Long-standing DR9-F2 / DR-F13-1 items remain recorded; dense pairs on the owlbear stay honestly blocking (1,029 reported).

## Coordinator final gate (settled tree, `git diff 0253c38 HEAD -- crates` empty)

`cargo fmt --all --check` OK · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **383 passed / 0 failed / 0 ignored** (70 suites) · SPDX **111/111** · `cargo xtask layers` OK (10 core crates) · `check_docs.py` **27/27**.
