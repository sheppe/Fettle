# R1 brief — @researcher — DR8-T1 root-cause memo

Repo: `/home/sheppe/projects/fettle` (branch `main`, HEAD `362807b`, code identical to `c0cdb1f`). Phase dir: `docs/phase3-fix8/` — read `PLAN.md` first. Your deliverable: **`docs/phase3-fix8/RESEARCH.md`** (write it early as a skeleton, then fill it in as you verify; coordinator-owned path is only for PLAN/TEAM_LOG/STATUS).

## Context / owner report
"The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." File: `dragon_head_1.stl` — scratch copy `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (25,001,934 B, 500,037 tris, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`). Scratch is pruned after 24 h idle; never commit the STL, never write to `/run/media/...` or `~/.hermes/attachments/`.

## Coordinator reproduction at `362807b` (release CLI, current binaries)
- `fettle repair dragon_head_1.stl --json` → exit 1, 2.09 s. `result.status=partially_repaired`, `issues_found=4, issues_fixed=4, issues_remaining=0`, `result.watertight=false`, `kernel_valid=false`, `kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"`. `post`: boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, duplicate_faces 0, **inconsistent_edges 6**, inverted_shells 0, `post.watertight=true` (diagnostic flag) — `pre.inconsistent_edges=0`. `warnings` top-level = ["Kernel rejected repaired mesh: mesh is not closed and manifold"]. Issues list = open_holes (fixed), duplicate_shells (fixed), nonmanifold_edges (fixed), nonmanifold_vertices (fixed) — nothing for the inconsistent edges.
- `fettle repair dragon_head_1.stl --deep --json` → exit 0, 5.51 s, `deep={rounds: 2, watertight: true, elapsed_s: 3.465}`, `status=repaired`, `kernel_status="NoError (volume 352046.595020)"`, `post.inconsistent_edges=0`, thin-wall warning (19 areas, thinnest 0.01 mm).

## Questions to answer (dense memo, cite `path:line`, bottom line first, uncertainty labelled)
1. **Which repair pass(es) introduce the 6 inconsistent edges on this file, and by what mechanism?** Pre is 0; post is 6. Fixes applied: 7 hole fills (13 tris), 3 dup removed, 7 non-manifold edges (removed 7 fins + filled 7 holes), 7 bowtie vertices separated with "small inward offset so the split survives STL export". Suspects: the bowtie split offset (duplicated vertex copies displaced / faces re-indexed), fill patch winding on the holes created by fin removal, or dup-shell removal. Prove by bisecting the pass pipeline (e.g. run passes stepwise or diff the mesh after each pass in a small probe) — say exactly where the 6 edges are (which faces/edges, adjacent to which pass's output).
2. **Why does deep round 2 fix them?** Check the deep loop: after round 1 `pre.inconsistent_edges=6 > 0`, so the orientation pass runs (`crates/repair/src/lib.rs:602, 941`). Confirm round 2 is literally the normal repair with the orientation repair now armed, and what it does.
3. **The general fix for DR8-T2** (memo is authoritative for the engineer): after any topology-changing pass, restore winding consistency for the whole mesh (or the affected patches) — describe the algorithm (connected-component propagation of face orientation across shared edges; flip whole components / conflicting faces; handling non-orientable links; where it must run; ordering vs fill so that a fill patch never re-introduces a conflict). Note that the fill code has orientation logic already — read `crates/repair/src/fill.rs`, `pinch.rs`, `topology.rs`, `deep.rs`. Also: should a fill/split patch be validated so its boundary edge winding is opposite the mesh edge it closes?
4. **Honest accounting (D-F8-3).** After the fix, if `post.inconsistent_edges > 0 || post.inverted_shells > 0` still occurs from any path, how must the report count it? Existing `flipped_normals` issue block (`crates/repair/src/lib.rs:941–1000`) is created only when `pre` has it. Recommend: (a) create the `flipped_normals` issue (severity **blocking**, outcome `partial`/`unfixed`) whenever `post` has inconsistent_edges/inverted_shells, even if `pre` was clean — check the D9 arithmetic (`issues_found = fixed + partial + unfixed + flagged`; warnings excluded), the copy strings in the vocabulary (`docs/phase1/ux.md`/`docs/phase3/ux.md`), status computation (`lib.rs:1460–1490`), and the duplicate `status` recompute in `crates/scene/src/engine.rs:320–340` that can set `repaired` whenever `remaining==0`.
5. **`deep_offer` predicate (D-F8-1).** What fields are available to `report_dialog()` (`crates/app/src/lib.rs:2575–2602`) and `RepairMeta` (`crates/scene/src/engine.rs:87–102`)? Propose the exact predicate (e.g. `remaining > 0 || !after_watertight || status in {partially_repaired, could_not_repair} || !kernel_ok`) and whether `RepairMeta` needs a `kernel_ok`/`strict_watertight` field (the `report.warnings` includes the kernel warning; `RepairMeta.warnings` currently counts unchanged issues only). List every place that must change (sync `act_repair` dialog creation, async `open_report` condition at `lib.rs:3246–3260`, `report_dialog`).
6. **Error-path dialog (D-F8-2).** `Err` from `repair_for_ui…` on sync (`lib.rs:2558`) and async (`lib.rs:3342–3355`) paths — propose the exact `RepairReportDlg` construction for the error state (what goes in `before`/`after`/`items`/`result`/`title`; note `RepairReportDlg` fields in `lib.rs` ~ line 420–440 and its renderer ~8875). Must be honest when before/after metrics are unknown.
7. **Any other latent issues visible in this data**: `post.watertight=true` vs `result.watertight=false` strict flag; `issues_found=4` vs 5 open holes "Found 5 open holes … filled 7" (count semantics); `kernel_valid=false` but `warnings=0` in `result` (kernel warning is only in top-level `warnings`).

## Screen (if you want to reproduce the UI)
`. /home/sheppe/.hermes/cache/scratch/fettle-dragon/desk.sh` → `DISPLAY=:20` (1440×900 XFCE, bot desktop). `./target/release/fettle-app --open <file>` opens file (check `--help`). Kill only by exact name: `pkill -x fettle-app` (never `pkill -f`).

## Rules
- Read-only for code: you own only `docs/phase3-fix8/RESEARCH.md`. Do not edit crates/tools. Small throwaway probes go under `/home/sheppe/.hermes/cache/scratch/fettle-dragon/researcher/` (never commit them).
- Commit: `git add docs/phase3-fix8/RESEARCH.md && git commit -m "docs(phase3-fix8): researcher root-cause memo (DR8-T1)"` — explicit path, no push. An intervening coordinator commit is expected; just stack yours.
- Every numeric claim must come from a command you ran or a cited line.
- End with the report:

```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <bottom line: mechanism, fix, accounting recommendation>
FILES: docs/phase3-fix8/RESEARCH.md
EVIDENCE: <commands run + quoted key output>
QUESTIONS: <numbered, with your recommended default>
NEXT: <what the engineer should implement, in 3 lines>
```
