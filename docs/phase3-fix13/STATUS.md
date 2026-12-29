# Phase 3.8-fix 6 (phase3-fix13) — STATUS

**Verdict: PASS** — code pin **`919e0e3`** (`crates/` unchanged above it), head `8380718`, **0 open P0/P1/P2**, working tree clean.

## Owner request → outcome

Owner: "Let's tackle the repair quality bundle next." — the three items queued from phase3-fix9.

**1. Branch A — honest repair verdicts on large meshes.**
Repair now runs the self-intersection check up to **2,000,000 triangles** (`DiagnoseOptions`/`diagnose_with`/`diagnose_welded_with`, `RepairOptions::self_intersection_max_tris` default 2,000,000; non-repair callers and cleanup keep 50k/100k; pair cap 100,000). Above the bound the disclosure reads `Note: self-intersections were not checked for meshes above 2,000,000 triangles.` Residual intersections are **blocking**: `Found {n} self-intersection(s) (blocking) — faces pass through each other.`, equal-count `Could not fix: {n} … repair left all {n} intersecting triangle pairs unchanged. …` or changed-count `Could not fix: {found} found, {remaining} remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. …`; status `could_not_repair` / `partially_repaired`, never `Repaired`; thin-wall warnings are computed regardless of self-intersections; no "overlapping shells were not merged" for intra-shell residue; JSON `count`/`detail.intersecting_pairs` = remaining, `detail.found_pairs` = found; one sentence source for CLI, dialog and status. Example at pin: `dragon_repaired` → `Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`

**2. DR9-F1 — cavity parity (negative-root rule).**
Only negative-volume closed shells are examined: negative at odd nesting depth is a legitimate **cavity** (untouched, not counted inverted), negative at even depth is inverted (flipped), positive shells never flipped or flagged. Repairing a cavity mesh preserves it exactly: `owl_sub5_out` volume **4,110.054449** before = after (baseline flipped it to 4,646.048498); synthetic cavity 3,664.930097 preserved; `inverted_shells` 0, shells kept 5/5; truly inverted shells still fixed. Shared helper in `diagnose`, polled topology and `normalize_shell_orientation`; `NormalizeStats.legitimate_cavities`; cleanup/booleans paths consistent.

**3. DR9-F2 — repair adds far fewer intersecting pairs (target amended, D-F13-7).**
Research showed the 270 new owlbear pairs came from fill patches crossing pre-existing intersection zones (rejecting them opens 238–243 boundary edges → not acceptable), the bowtie split's unbounded growth `1 + 0.25×new_vertices`, and the pinch offset. Shipped: a bounded offset ladder `[0×, 0.25×, 0.5×, 1×, 2×, 4×, 8×]` of `diag×1e-4` for bowtie + pinch (zero/same-f32/exact-gradient collisions rejected; binary-STL f32 round-trip durable; geom/repair bit-identical), and fill BVH candidate validation + clean-alternative triangulation retry (loops ≤ 10, chord-free; prefers a clean triangulation, never rejects patches). **Result:** owlbear raw normal **785 → 1,020** (was 1,037), deep **785 → 1,035** (was 1,055); re-repairing the deep output stays 1,035 (no re-growth); owlbear_repaired 1,055 unchanged, dragon 1,401 unchanged; watertight outcomes unchanged (raw normal boundary 8, raw deep strict boundary 0); thin walls 19 / 223 kept. Residual fill-introduced pairs (66 patches/234 pairs normal; 1 patch/15 pairs round 2 — all against pre-existing intersection zones) are reported honestly; **follow-up DR-F13-1** = local remesh/boolean if full elimination is ever wanted.

**4. F13-4 — tester-caught P1 regression, fixed (D-F13-10).**
With Branch A the `fettle combine` gate wrongly blocked inherited residual self-intersections. Fixed with a shared `operand_repair_gate()`: inherited residual pairs pass again (`Note: the result inherits self-intersections from "{name}".`, now checked/counted — 1,401); other blocking issues and newly created self-intersections still block. Repro restored: `fettle combine dragon_repaired.stl box10.stl --op merge` → exit 0, 25,002,684-byte output, 500,052 tris, 353,046.6 mm³, watertight, inherited note.

## Verification at `919e0e3` (independent)

| Stage | Result |
|---|---|
| Baseline `33eb9a8` | probes reproduce 1,401 / 785→1,037 / 1,055 pairs, cavity flips (4,110.054→4,646.048; 31,363.279→35,651.990), `Repaired — watertight` + Branch B note; gate negative self-test 15/39 pass; UX baseline FAIL UX-13-1/2 |
| Tester R1 (`3cdf71f`) | probes 38/38 PASS (Branch A + cavity closed), checks 334 tests/docs/SPDX 103; found **F13-4** (combine blocked on inherited pairs — regression of fix9 check 77) |
| Tester R2 (`919e0e3`) | **GATE PASS** — **probes 42/42** (owlbear raw normal 785→1,020, deep 785→1,035, owlbear_repaired 1,055, dragon 1,401, cube_spike 6→6, copy/JSON exact, fill attribution 66/234 + 1/15, round-trip 1,035→1,035); **fix9_targeted 5/5** (combine_cli PASS 29.95 s, probes 15/15, kernel_validate, repair_honesty checked, corpus_boolean); **combine_gate 18/18** (F13-4 repro + open-sheet negative control blocks + unit suites); **checks PASS** — workspace **350 passed / 0 failed / 0 ignored**, docs 27/27, SPDX **108/108**, fmt/clippy/layers/release; targeted harness 5 cases 41/41 (`ui_fix14_dragon_repair` updated for Branch A); real-pointer `:20` owlbear dialog + status capture. Timings: dragon 9.6/14.0 s normal/deep; owlbear raw 29.0/72.6 s (deep 50.9 s, 2 rounds); owlbear_repaired 26.8/42.1 s |
| UX R2 (`d58ef1c`) | **PASS** — checks **81, 82, 94, 95 PASS** (Branch A dialog 562×362 labels wrap 1/3/2 lines no clipping, deep offer + Close inside modal gap 15, resize 960×600 fine, status bar full sentence truncated with tooltip; >2M sentence verified in code/unit tests; cavity copy + volumes; pre≠post shipped copy accepted: `Found 785 …` + `Could not fix: 785 found, 1020 remain after repair (blocking) — intersecting triangle pairs changed during repair. …`); UX-13-1/2/3 closed; combine note spot-check PASS |
| Findings | F13-1, F13-2, F13-4 closed; F13-3 closed with residual note; UX-13-1/2/3 closed; **0 open P0/P1/P2**. Recorded follow-up DR-F13-1 |
| Scope | **D-F13-5 right-sized** — fix7/8/10/11/12 gates not re-run; fix9 targeted run (probes, kernel, repair_honesty, corpus_boolean, combine_cli); targeted harness fix14 |

## Rulings (`RULINGS.md`)

D-F13-1 Branch A via options (2,000,000/100,000) · D-F13-2 honest verdicts per check 81 · D-F13-3 cavity parity · D-F13-4 repair adds no avoidable pairs (amended) · D-F13-5 right-sized verification · D-F13-6 baseline before fix · **D-F13-7** watertight outcome is the hard constraint; bowtie/pinch bounded minimal offsets, fill validation without rejection; residual accepted + DR-F13-1 · **D-F13-8** negative-root parity rule · **D-F13-9** >2M sentence, found+remaining counts, thin walls independent, merge trigger unchanged · **D-F13-10** inherited residual never blocks combine.

## Key files

- Code: `crates/geom/src/{diagnose,orient,lib,bowtie,intersect,split_offset}.rs`; `crates/repair/src/{lib,deep,topology,fill,pinch}.rs`; `crates/ops/src/booleans.rs`; `crates/scene/src/engine.rs`; `crates/cli/src/main.rs`; tests `geom/tests/{shell_parity,split_offsets}.rs`, `repair/tests/{repair_integrity,branch_a_parity,dr9f2}.rs`, `ops/tests/operand_gate.rs`, `cli/tests/combine_inherited.rs`.
- Verification: `tools/verify/phase3_fix13_{probes,gate}.py`, `tools/verify/pair_probe/`, `tools/verify/ui_harness/src/fix14.rs`, `tools/verify/results/phase3-fix13/{baseline,after_r1,after_r2}/`, `docs/phase3-fix13/{RESEARCH,VERIFICATION,RULINGS}.md`.
- UX: `docs/phase3-fix13/{UX_DELTA,UX_R1_REVIEW,UX_R2_REVIEW}.md`, `shots/r1-*.png` + `r2-*.png`, `docs/phase3/ux.md` checks 81/82/94/95.
- Docs: `docs/phase3-fix13/{PLAN,TEAM_LOG,CLOSEOUT,STATUS}.md`, `CHANGELOG.md`, `docs/user-guide.md`.
- Binaries at pin: fettle `eebf8ef9…`, fettle-app `9b9949cd…`, pair_probe `506a415a…` (release build).

## Coordinator final gate (settled tree, docs above `919e0e3`; `git diff 919e0e3 HEAD -- crates` empty)

`cargo fmt --all --check` OK · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **350 passed / 0 failed / 0 ignored** (68 suites) · SPDX **108/108** · `cargo xtask layers` OK (10 core crates) · `check_docs.py` **27/27**.
