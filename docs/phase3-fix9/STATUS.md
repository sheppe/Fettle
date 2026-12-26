# Phase 3.8-fix 2 (phase3-fix9) — STATUS

**Verdict: PASS** — code pin **`3284083`** (tests/verification/docs stacked above it), 26 commits from `f8c042b`, **0 open P0/P1/P2**, working tree clean.

## Owner outcome (the reported problem)

After repairing, adding a primitive and choosing **Combine ▸ Subtract** with the main model as primary, the owner always got `Boolean could not produce a valid solid no output written.` on the **dragon head** and the **owlbear**.

- **Both flows now work** — real pointer on the virtual screen and CLI, release build at `3284083`:
  - dragon − Box: 8.0–8.4 s → 488,466 tris, strict watertight, kernel valid, `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, 488,466 tris).` + `Note: the result inherits self-intersections from "dragon_repaired".`
  - owlbear − Sphere r4: 23.7–36.4 s → 1,600,970 tris, volume 4,110.054 mm³, strict, kernel valid, `cavity_shells=1` (legitimate enclosed cavity, D-F9-15) + `Note: the result inherits self-intersections from "owlbear_repaired".`
  - Merge / intersect and disjoint-operand controls behave per contract; all 13 self-intersecting outputs carry the exact note; clean outputs (e.g. `dragon_intersect`) carry none.
- **Cause (researched, not guessed):** both repaired models genuinely contain self-intersecting faces — dragon 1,401 pairs already in the raw file (repair preserves them); owlbear 785 raw → 1,037 normal / 1,055 deep (repair's own fill/bowtie/pinch passes add 270). The kernel Exact engine flags them correctly; `booleans::finish` rejected results even when every flagged pair was inherited from an operand, and the app collapsed all Boolean errors into the one generic sentence. Cleanup ran only for non-strict topology, which is why some owlbear probes passed while `owl_sub5` failed.
- **Honest outcomes replace the generic sentence:** inherited self-intersections are returned **with a note** (never silently clean); new/unexplained pairs are still rejected with `self_intersecting_result`; operand errors name the object (`"f15_open_sheet" is not a closed solid — repair it before subtracting.`); empty stays an honest success; cancel unchanged. Reason codes `operand_not_closed` / `self_intersecting_result` / `kernel_rejected_geometry` / `boolean_failed` flow through app, `fettle run`, `fettle combine`, `cut` and JSON (`reason` / `error_reason`).
- **Repair honesty (Branch B, D-F9-14):** repairs above 50,000 triangles append `Note: self-intersections were not checked for meshes above 50,000 triangles.` to the canonical Result sentence (CLI == dialog), open the report dialog whenever the check was skipped, and emit JSON `notes[]` `self_intersections_unchecked` + `self_intersections_checked=false`. `Repaired — watertight` no longer implies a self-intersection check on big meshes. (Branch A — actually checking >50k, costed 2.9–3.0 s @500k / 6.2–6.3 s @1.6M — is queued; owner was asked, no reply within 10 min, default B applied.)

## Verification summary (independent, @application-tester + @ux-designer)

| Check | Result |
|---|---|
| Baseline `f8c042b` | 6/12 owner probes fail (6 dragon + owl_sub5); UI `:20` shows the collapsed sentence; repair claims watertight unchecked; `fettle combine` writes self-intersecting output `notes: []`; harness 71/74; negative gate FAIL (5 steps) |
| `phase3_fix9_gate.py` (after) | **PASS 8/8** — probes 15/15, kernel_validate 14/14, combine_cli, error_copy_cli, repair_honesty, corpus_boolean 20/20, harness, checks |
| Harness | **74/74 cases, 527/527 checks, 0 skipped** (`ui_fix15_*` 4/4) |
| Regression gates | phase3-fix8 gate 6/6 (dragon sha `b972c440…` unchanged), phase3-fix7 gate 7/7 |
| Workspace | **287 passed / 0 failed / 0 ignored**; fmt clean; clippy `-D warnings` clean; SPDX 98/98; layers OK; docs 27/27 |
| UX R2 (real pointer, `:20`, `3284083`) | **PASS** — checks 77/78/79/80/82 PASS, 81 N/A (Branch A queued); UX-9-1/2/3 CLOSED; no new findings; 27 `r2-*.png` |
| Tester findings | F9-1…F9-4 (P1) CLOSED; F9-5/F9-6 (P2) CLOSED; **0 open P0/P1/P2** |

## Findings / deferrals

- **Closed:** F9-1 inherited-defect dragon booleans rejected; F9-2 owlbear sphere case; F9-3 collapsed UI error copy; F9-4 repair watertight claim with skipped check; F9-5 silent inherited intersections in successful owlbear outputs; F9-6 `fettle combine` output with `notes: []`; UX-9-1/2/3.
- **Deferred (recorded; not blockers, queued for next phase):**
  - **DR9-F1 (D-F9-16):** repairing a mesh with a nested cavity flips the cavity shell outward and changes the volume (`fettle repair owl_sub5_out.stl`: 4,110.054 → 4,646.048 mm³) — parity-aware shell orientation (diagnose `inverted_shells` + `normalize_shell_orientation`).
  - **DR9-F2 / D-F9-13:** repair's own passes add 270 intersecting pairs on the owlbear (785 → 1,055; fill +234, bowtie +54, pinch +15).
  - **Branch A:** indexed >50k self-intersection check behind a repairs diagnostics option + honest residual reporting (costed; `deep.rs:562–566` thin-wall gate fix).
  - **Optional Robust-engine "resolve to clean" path** (dragon only; owlbear unsafe — cavity volume corrupts).
  - **`fettle combine` empty result** stays a combine failure (requires `-o`); `fettle run`/UI keep the honest empty success line (P3 note; documented).

## Rulings index (`RULINGS.md`)

D-F9-1 never block on inherited / never hide new · D-F9-2 errors name cause · D-F9-3 general fix, no file special-casing · D-F9-4 honest repair claim · D-F9-5 fresh-input verification · D-F9-6 note placement (banner) · D-F9-7 D-F9-4 default B unless costed A · D-F9-8 failure copy approved (short kernel sentence) · D-F9-9 reason codes · D-F9-10 `fettle combine` joins mapping · D-F9-11 inherited mechanics (containment check, Exact stays default, no cleanup for strict self-intersecting) · D-F9-12 typed plumbing · D-F9-13 repair adds pairs follow-up · D-F9-14 Branch B ships, Branch A queued · D-F9-15 cavity shells legitimate · D-F9-16 DR9-F1 follow-up · D-F9-17 tester builds `mesh_inspect` + full gate, combine-empty deferred · D-F9-18 T-7 gate hang-guard adopted · D-F9-19 deferred items not R2 blockers.

## Key files

- Code: `crates/ops/src/{booleans,cut,lib}.rs`, `crates/ops/tests/boolean_policy.rs`, `crates/repair/src/{deep,lib}.rs`, `crates/repair/tests/repair_integrity.rs`, `crates/scene/src/{engine,script}.rs`, `crates/scene/tests/boolean_policy.rs`, `crates/scene/tests/repair_meta.rs`, `crates/app/src/lib.rs`, `crates/cli/src/main.rs`, `crates/cli/tests/pipeline.rs`.
- Verification: `tools/verify/{phase3_fix9_probes.py,phase3_fix9_corpus_boolean.py,phase3_fix9_gate.py,check_mesh.py}`, `tools/verify/ui_harness/src/{fix15.rs,bin/mesh_inspect.rs}`, `tools/verify/results/phase3-fix9/{baseline,after}/`.
- Docs: `docs/phase3-fix9/{PLAN,TEAM_LOG,RESEARCH,UX_DELTA,UX_R1_REVIEW,UX_R2_REVIEW,RULINGS,VERIFICATION,CLOSEOUT,STATUS}.md`, `docs/phase3-fix9/shots/r1-*.png` + `r2-*.png`, `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3/ux.md` §16 checks 77–82.

## Coordinator final gate (on the settled tree)

`cargo fmt --all --check` clean · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **287 passed / 0 failed / 0 ignored** (59 suites) · SPDX **98/98** · `cargo xtask layers` OK (10 core crates) · `check_docs.py` **27/27**. Release CLI re-check at `3284083`: `dragon_sub` exit 0 8.26 s 488,466 tris + note; `owl_sub5` exit 0 28.21 s 1,600,970 tris + note; `fettle repair dragon_head_1.stl` exit 0 3.28 s with Branch B note + JSON `self_intersections_unchecked`.
