# Phase 3.8-fix 7 (phase3-fix14) — PLAN

## Owner report (verbatim)

> "I've found another model that doesn't get repaired. The normal repair gets one item fixed, but deep repair stops after a few seconds and then reports that no further errors were fixed. Have the coding group look into it and use /goal-coding-team to guide them."

File: `DnD_-_Ship_2.stl`, 1,245,984 B, sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`.
Scratch copies (never commit the owner file): `~/.hermes/cache/scratch/fettle-fix14/owner/DnD_-_Ship_2.stl` (original), `.../repro/ship.stl` (working copy). Re-copy from `/home/sheppe/.hermes/attachments/DnD_-_Ship_2.stl` if scratch is pruned.

## Coordinator reproduction — code pin `9cfd001` (= fix13 code `919e0e3`; release rebuilt 08:08, `target/release/fettle` sha256 `dfe213fb…`)

Commands:
```
fettle repair ship.stl -o ship_normal.stl --json normal.json
fettle repair ship.stl -o ship_deep.stl --json deep.json --deep
tools/verify/pair_probe/target/release/pair_probe <stl>     # independent count
```

| | raw `ship.stl` | normal repair (0.85 s) | deep repair (1.25 s wall) |
|---|---|---|---|
| exit / status | — (diagnose) | **exit 1**, `partially_repaired` | **exit 1**, `partially_repaired` |
| triangles / verts | 24,918 / 11,799 | 24,918 / 11,811 | 24,918 / 11,811 |
| shells | 3 (20,050 + 2,436 + 2,432 tris; volumes 689,576.17 / 681.16 / 681.17 mm³) | 3 | 3 |
| boundary / NM edges / inconsistent / degenerate / duplicate | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 0 |
| **non-manifold vertices** | **12** (all 2-fan "bowtie") | **0** | 0 |
| **self-intersecting pairs** | **29** | **57** | **57** |
| volume mm³ | 690,938.503316 | 690,938.509336 (+0.006) | 690,938.509336 |
| diagnostic watertight flag / strict_watertight | true / false | true / true (pair_probe) | true / true |
| kernel | — | NoError (volume 690,938.509257) | NoError |

Normal repair report (exact lines): `Found 29 self-intersections (blocking) — faces pass through each other.` · `Could not fix: 29 found, 57 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` · `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` · `Fixed: separated 12 bowtie vertices into independent surface fans (small inward offset so the split survives STL export).` · `Found 3 disconnected pieces (warning) … Left unchanged: 3 …` · `Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold …` · `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
Actions taken: `[split_bowtie_vertices ×12]`. Issues: `self_intersections (blocking, unfixed, 57)` with `detail {found_pairs: 29, intersecting_pairs: 57}`; `nonmanifold_vertices (blocking, fixed, 12)`.
Deep: JSON `deep: {rounds: 1, watertight: true, elapsed_s: 0.799}`, same post state (57 pairs), no new actions/items — **one round only, then it stops**; the owner reads that as "deep repair stops after a few seconds and reports that no further errors were fixed".

Independent geometry facts (coordinator probe):
- All 29 raw pairs and all 57 post pairs are **inside shell 0** (the 20,050-tri shell); 0 cross-shell pairs.
- **27 of 29 raw pairs lie within 0.6 mm of one of the 12 non-manifold vertices** (and 55/57 after the split); pair triangles never share a vertex index; their vertex-to-vertex clearance ranges 0.002–4.4 mm, several pairs show ~2–6 µm near-coincident offsets; some pairs pair a large thin triangle with a row of small triangles (e.g. tri 3998 spanning ~9 mm crossing many).
- The 12 NM vertices: 2 fans each (fan sizes 3–12 triangles), at (122.886,72.191,31.79) ×3, (108.574,75.619,30.85), (113.96,72.037,21.47) ×5, (122.016,−39.257,30.85), (122.768,−38.59,31.88) ×2 etc. — two clusters in +y, one in −y, all on the same main shell.
- `control`: the model's problems are local (near the 12 vertices), not scattered.

## Coordinator code read — why

1. **Deep loop treats a topology-clean mesh as finished although blocking intersecting pairs remain.**
   - `crates/repair/src/deep.rs:551–571`: the round signature `sig = (boundary_edges, non_manifold_edges, non_manifold_vertices, inconsistent_edges, degenerate_triangles, duplicate_faces, triangles, inverted_shells, shells)` does **not** include self-intersection fields, and the early break is `if strict_watertight(&diag) { break; }`.
   - `crates/geom/src/diagnose.rs:88–96`: `strict_watertight(d) = triangles>0 && degenerate==0 && boundary==0 && nm_edges==0 && nm_verts==0 && inconsistent==0 && volume>0` — **self-intersections are not part of it**.
   - Since fix13 Branch A makes residual self-intersections blocking, deep considers the mesh "done" after round 1 (only the bowtie split ran) and stops; `deep.rounds = 1`, `deep.watertight = true` (the strict topology flag) while the report correctly says `partially_repaired` with 57 blocking pairs.
2. **The bowtie split adds 28 intersecting pairs (29 → 57).**
   - `crates/repair/src/topology.rs::split_nonmanifold_vertices_polled` (~lines 384–425): for a vertex with several fans, the first visited fan keeps `p_v`; every other fan gets a new vertex at `p_v + offsets.place(p_v, dir, diag)` where `dir = normalize(centroid(fan's other vertices) − p_v)` — i.e. the moved fan is pushed **across the fan / into the solid** by the smallest `SplitOffsetIndex` ladder step (`[0×, 0.25×, 0.5×, 1×, 2×, 4×, 8×] × diag·1e-4` → 0.0087 … 0.279 mm at diag 348.21 mm) that survives f32 STL round-trip.
   - At these 12 locations the moved fans land across/into adjacent geometry (the model is locally 0.01 mm thin in places), creating 28 new pairs. This repeats the DR9-F2 class (repair's own offset passes adding pairs) at a much smaller scale — no pair validation exists on the bowtie split.
3. **Open question — what are the 29 raw pairs?** They cluster at the same 12 pinches, do not share vertices, and several sit 2–6 µm apart: possibly a near-coincident duplicate surface layer meeting the main surface at pinch vertices (a poor boolean/union artifact), or genuine local crossings. If a general repair pass can resolve them (e.g. a tolerance merge at a slightly larger epsilon, near-duplicate patch dedupe, fan re-triangulation, local split direction choice), the model could actually be repaired; if not, the report must stay honest and deep must say why it stopped.

## Goal (definition of done)

1. **Normal repair on the owner file does not make it worse**: the bowtie split must not add self-intersection pairs (goal: 29 → 29 or fewer; at minimum no new ones); honest verdict if a residual remains.
2. **Deep repair behaves honestly**: it does not stop as "watertight/clean" while checked blocking intersections remain; round count, stop reason and the user-facing sentence explain what happened (`no further progress`, or the real residual); the JSON stays consistent (`deep.watertight` documented meaning = strict topology flag; the report verdict/issues carry blocking residual).
3. **If research shows a general, safe repair pass can resolve the local overlaps**, ship it in R2 so the owner's file comes out `repaired` / `repaired_with_warnings` (0 remaining, 0 pairs, 0 NM vertices, volume preserved) — no file special-casing.
4. All existing honesty/copy/exit-code invariants and the fix13 Branch A/DR9-F1/DR9-F2 behaviour hold; verification at the final pin covers the owner file (CLI + app/real pointer) and synthetic fixtures; docs + CHANGELOG close-out; right-sized verification (no unrelated regression gates).

## Rulings

- **D-F14-1 — Wave split (research dependency).** R1: `@researcher` root-cause memo; `@software-engineer` the two certain fixes — (a) **deep-loop honesty** on checked residual self-intersections, (b) **bowtie split never adds pairs** (pair-validated candidate placement); `@application-tester` baseline + independent probes/harness; `@ux-designer` real-pointer baseline + copy contract. R2 (after the memo + coordinator ruling): research-gated fix for the 29 pre-existing pairs (if a general fix exists) + deep-stop copy + `@technical-writer` close-out. Do not attempt the 29-pair fix in R1 (research-gated).
- **D-F14-2 — Honesty invariants unchanged.** Never `Repaired` while blocking issues remain; never silently keep a broken mesh; no file special-casing (general fixes only); one result sentence for CLI == dialog == status; `issues_found = fixed + partial + unfixed + flagged`; thin-wall warnings stay advisory.
- **D-F14-3 — Deep-loop "done" predicate (R1 fix).** A round is clean only when `strict_watertight(diag)` **and** the checked self-intersection state is clean (`!diag.self_intersections_checked || diag.self_intersections == 0`). The no-progress signature includes `self_intersections_checked` and `self_intersections`. `deep.rounds` counts all executed rounds including the final no-progress round. Add an additive `deep.stopped` field with reason `clean | no_progress | round_budget | time_budget` (names may be adjusted to repo conventions; report the final names). `deep.watertight` keeps meaning the strict topological flag (documented); the verdict and `issues` carry the blocking residual. On a no-progress stop with blocking residual, the report includes one honest sentence (UX words it; engineer emits it through the shared sentence builder; JSON keeps `deep.stopped`). Budgets unchanged (5 rounds / 600 s).
- **D-F14-4 — Bowtie split placement rule (R1 fix).** For each non-manifold vertex with >1 fan, candidate placements (position offset per moved fan) are validated against the pair checker on the local neighbourhood **before** committing: accept the smallest deterministic candidate (existing ladder first; further candidate directions only as the R2 research validates them) that produces a manifold split and introduces **no intersecting pair that the pre-split mesh did not already have**. If no candidate qualifies, leave that vertex unsplit, count the `non_manifold_vertices` residual honestly (`Could not fix`), and never worsen the pair count. Deterministic, cancellable, bounded cost (report timing on ship + dragon/owlbear raw; must stay within the existing repair budgets). `split_bowtie_vertices` action count and `Fixed:`/`Could not fix:` copy stay consistent with the number actually split.
- **D-F14-5 — Right-sized verification (carried from D-F12-3 / D-F13-5).** The verification covers the owner file (normal + deep, CLI + real-pointer app), the new probes/fixtures, the touched paths' unit tests, the generated-corpus repair sweep (baseline vs after histograms) and the cheap landing hygiene (fmt/clippy/workspace tests/docs/SPDX/layers). No fix7–fix13 regression gates are re-run; targeted fix13 probes only where the change could move them (e.g. bowtie-split numbers on owner files if reused).
- **D-F14-6 — Owner file handling.** Scratch copies only (never commit STL/owner files); report the sha256 above; the reassembly script for `ship.stl` is unnecessary (plain copy of the attachment).

## Tickets (R1)

| Ticket | Owner | Deliverable |
|---|---|---|
| R14-T1 | @researcher | `docs/phase3-fix14/RESEARCH.md` — characterization of the 12 NM vertices + 29 pairs; test general repair candidates on the owner file + synthetic fixture(s) with numbers; bowtie split placement design; deep-loop semantics Q; costed R2 recipe |
| R14-T2 | @software-engineer | R1 code: deep-loop honesty (D-F14-3) + bowtie split pair validation (D-F14-4); tests; gates |
| R14-T3 | @application-tester | `tools/verify/phase3_fix14_{probes,gate}.py`, baseline at `9cfd001` (must fail as reported), independent verification at R1/R2 pins |
| R14-T4 | @ux-designer | `UX_DELTA.md` + `UX_R1_REVIEW.md` + `shots/r1-*.png` — baseline the owner flow on `:20`, contract for deep-stop copy + bowtie copy; checks 96+ |

## Work split / owned paths

- @researcher: `docs/phase3-fix14/RESEARCH.md`, scratch experiments. No code.
- @software-engineer: `crates/repair/src/**`, `crates/geom/src/**`, `crates/ops/src/**`, `crates/scene/src/**`, `crates/cli/src/**`, `crates/app/src/**` (only if needed), `crates/*/tests/**`. Not `tools/verify/**`, `docs/**`.
- @application-tester: `tools/verify/phase3_fix14_*.py`, `tools/verify/results/phase3-fix14/**`, `docs/phase3-fix14/VERIFICATION.md`. Not product code/docs outside VERIFICATION.
- @ux-designer: `docs/phase3-fix14/UX_*.md`, `docs/phase3-fix14/shots/**`, `docs/phase3/ux.md`. Not code/tests/PLAN/TEAM_LOG/RULINGS/VERIFICATION.
- @technical-writer (R3): `CHANGELOG.md`, `docs/user-guide.md`, `docs/phase3-fix14/CLOSEOUT.md`.
- Coordinator: `PLAN.md`, `TEAM_LOG.md`, `RULINGS.md`, `STATUS.md`, briefs.

## Verification (final)

`python3 tools/verify/phase3_fix14_gate.py` exit 0 at the final code pin; tester VERIFICATION PASS (0 open P0/P1/P2) at that pin; UX R2 PASS on checks; writer close-out; coordinator final gate on the settled tree (`fmt --check`, `clippy -D warnings`, `cargo test --workspace`, SPDX headers, `cargo xtask layers`, `check_docs.py`).

## Files / fixtures

- owner: `DnD_-_Ship_2.stl` (scratch, sha256 `8caa4f02…e670`), outputs `ship_normal.stl`, `ship_deep.stl` (scratch).
- `tools/verify/pair_probe/` (existing independent pair counter; built at `tools/verify/pair_probe/target/release/pair_probe`).
- `crates/repair/src/{deep.rs,topology.rs,pinch.rs,lib.rs}`, `crates/geom/src/{diagnose.rs,intersect.rs,split_offset.rs}`.
- `docs/phase3-fix14/` (this directory), `docs/user-guide.md` §Repair, `CHANGELOG.md`.
