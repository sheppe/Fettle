# Phase 3.8-fix 8 (phase3-fix15) — STATUS

**Verdict: PASS** — code pin **`12be96c`** (`crates/` unchanged above it), head `3d25ff7` + this STATUS commit, **0 open P0/P1/P2**, working tree clean. **DR-F14-1 RESOLVED** — `DnD_-_Ship_2.stl` now repairs fully clean.

## Owner ask → outcome

Owner: *"Let's tackle DR-F14-1 next. Use the coding group and /goal-coding-team"* — resolve the ship model's pre-existing seam-overlap self-intersections by a general local seam repair.

**Baseline at `400fca3`:** normal repair exit 1 `partially_repaired` — `split_bowtie_vertices ×6`, **pairs 29 → 25**, **NM 12 → 6**, volume 690,938.509336, thin 362; `--deep` 2 rounds `stopped: "no_progress"`. Clean-state acceptance probes: 10/10 fail at baseline (negative self-test), 15 controls pass.

**Research (`RESEARCH.md`, GO):** the residual pairs are a local seam/overlapped-panel defect at 4 clusters. No default pass works (fix14). A gated **clean-reference + local splice** does: kernel `rebuild_solid(WindingRule::Positive)` + `simplify(diag·4.3e-6)` gives a clean reference solid; only the removed raw face components containing pair faces or bowtie vertices (8 components / 155 raw faces = 0.62 %) are replaced by reference faces matched 1:1 by boundary loops (238/238 loops, 509/509 edges); all other raw faces are restored bit-exactly; validate, else roll back. Rejected alternatives: deletion+fill stalls 11–22 pairs; local SDF needs ≤2–5 µm voxels (850–13,300 s); global simplify leaves 1 pair + alters 1,305 verts; self-boolean 23–81 pairs; box-cut rebuild leaves topology defects.

**Shipped at `12be96c`:**
- `fettle_kernel::rebuild_solid_positive_simplified(mesh, tol)` (only crate naming manifold-rust).
- `crates/repair/src/seam.rs` — trigger per D-F15-10 (closed/edge-manifold/consistent/dup-free/deg-free; checked **1–100 pairs**; **≤ 150,000 tris**; 1–8 pair clusters at gap 0.005·diag; largest cluster bbox ≤ 25 % of mesh diag; positive volume; no scale warning); reference tolerance ladder `[1×, 0.5×, 2×, 0.25×, 4×]·diag·4.3e-6` (ship accepted at 1×); f32-quantised/welded/debris-filtered reference validation; canonical f32 face-multiset diff; removed-component boundary-loop 1:1 matching; zone guards; outside-zone raw faces emitted bit-exact; final validation (strict watertight, 0 pairs, shells, per-shell drift ≤ 0.01 mm³, |ΔV| ≤ 0.01 %, kernel validate + inspect) with **rollback**; cancellable; deterministic.
- Pipeline: runs after weld + `pre` diagnostics, before the repair stages; on success later stages are no-ops and the only action is `remesh_seam_zones` (count 4, message `Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces.`).
- Copy per UX contract: `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`; `Fixed: resolved 12 non-manifold vertices.`; advisories unchanged (3 disconnected; `Found 360 thin-wall areas (warning) — thinnest wall 0.01 mm…`); `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (CLI == dialog == status; dialog 562×450, Close only, no deep offer, no Note). Re-import → `Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` `--deep` on the raw ship → round 1 `stopped "clean"`.

**Owner-ship result (independent tester, clean-archive build at `12be96c`):**

| metric | baseline `400fca3` | final `12be96c` |
|---|---|---|
| normal repair | exit 1 `partially_repaired` | **exit 0 `repaired`**, 2.11 s |
| triangles / verts | 24,918 / 11,799 | 24,858 / 11,781 |
| shells | 3 (20,050 + 2,436 + 2,432) | 3 (**19,990** + 2,436 + 2,432; small shells 681.164963 / 681.166910 unchanged, Δ 0.0) |
| intersecting pairs (own `pair_probe`) | 29 → **25** | 29 → **0**, strict true |
| NM vertices / boundary / NM edges / inconsistent / degenerate / duplicate | 12 / 0 / 0 / 0 / 0 / 0 | **0 / 0 / 0 / 0 / 0 / 0** |
| volume mm³ | 690,938.509336 | **690,938.453374** (Δ −0.049942 = −0.072 ppm; tolerance 69.09) |
| thin walls (advisory) | 362 | **360** (detail min 0.012 mm, displayed 0.01) |
| outside-zone faces | — | **24,763 raw faces bit-identical; 155 removed; 95 added** (8 components, all anchored on pair faces 37 or bowtie faces 105; 0 unanchored) |
| determinism | — | output sha256 `492287c0…` twice; re-repair → `checked`, 0 actions, byte-identical output; STL re-read clean |
| deep | 2 rounds `no_progress` | raw ship → **round 1 `stopped "clean"`** (exit 0, 2.41 s); output → `checked`, clean no-op |

## Verification at `12be96c` (independent)

| Stage | Result |
|---|---|
| Baseline `400fca3` (tester R1) | gate `--stage baseline` PASS as negative self-test: **10/10 clean-state checks fail, 15 controls pass**; baseline numbers recorded; fixtures/corpus baselines |
| Research R1 (`aadce0d`) | GO memo: prototype reaches clean (via local splice around a global clean reference); rejected alternatives measured |
| Engineer R2 (`12be96c`) | kernel wrapper + `seam.rs` + pipeline integration + tests; engineer numbers match final |
| Tester R3 (`998c841`, `62463c9`) | **GATE PASS exit 0 — probes 41/41**; own face-key analysis (24,763/155/95); copy byte-exact; determinism/idempotence/round-trip; deep both ways; **rollback E2E** `wavy_dent_rollback` → exit 1 `could_not_repair`, no remesh action, geometry unchanged, honest copy; controls byte-identical (clean_box, bowtie_thin, closed_pin_thin, cross_bowtie, cube_spike_120k); fixtures **0 deltas** (dragon 1,401/1,401; owlbear raw 960 normal / 975 deep; owlbear_repaired 1,055; cube 6; cavities 4,110.054449 / 31,363.279 unaffected); corpus **321 cases histogram identical**; checks PASS — **374 tests** (+10: kernel 2, seam 5, integration 3), SPDX **111/111**, docs 27/27, fmt/clippy/layers/license/release/static audit; **VERIFICATION R3 PASS, 0 open P0/P1/P2** |
| UX R3 (`823b34e`) | **PASS** — check **99 PASS** on real pointer `:20`: dialog 562×450 at 1280×800 and 960×600; Before/After lines, Found/Fixed lines, advisories, Result exact (OCR-confirmed); Close only (gap 15/right 16), no deep offer/Note; status bar `Repaired "working" — …` then Result; app == CLI numbers; re-import `Checked — 2 warnings…`; clean control (98) and partial regression intact; checks 96/97 historical for fix14; 81/82/94/95 untouched; **0 UX-15 findings**; 12 `r3-*.png` shots |
| Findings | **None open** (no F15/UX-15 items); DR-F14-1 resolved |
| Scope | **D-F15-12 right-sized** — this phase's probes + touched tests + owner fixtures + corpus 321 + hygiene; no earlier gates |

## Rulings (`RULINGS.md`)

D-F15-1 research-first round · D-F15-2 honesty/safety invariants + rollback · D-F15-3 algorithm family · D-F15-4 volume tolerance 0.01 % · D-F15-5 runtime ≤ ~10 s · D-F15-6 negative-result protocol · D-F15-7 right-sized verification · D-F15-8 owner-file handling · **D-F15-9** GO — global kernel rebuild allowed as internal clean-reference oracle, shipped output changes only seam zones (outside-zone bit-identical), validated + rollback, tolerance ladder, early pipeline placement, action `remesh_seam_zones` · **D-F15-10** trigger thresholds adopted (general cost/scope guards; skips dragon/owlbear/cube/cavities) · **D-F15-11** expected clean outcome + UX copy contract (thin-wall advisory 362→360 accepted) · **D-F15-12** verification scope.

## Key files

- Code: `crates/kernel/src/lib.rs`; `crates/repair/src/{seam.rs (new), topology.rs, lib.rs, deep.rs}`; tests `crates/repair/tests/seam_splice.rs` + kernel unit tests + seam unit tests.
- Verification: `tools/verify/phase3_fix15_{probes,gate}.py`, `tools/verify/results/phase3-fix15/{baseline,after_r3}/`, `docs/phase3-fix15/{VERIFICATION,RESEARCH}.md`.
- UX: `docs/phase3-fix15/{UX_DELTA,UX_R3_REVIEW}.md`, `shots/r3-*.png` (12), `docs/phase3/ux.md` §3 + check 99.
- Docs: `docs/phase3-fix15/{PLAN,TEAM_LOG,RULINGS,RESEARCH,VERIFICATION,CLOSEOUT,STATUS}.md`, `CHANGELOG.md`, `docs/user-guide.md`.
- Binaries at the pin (tester clean-archive build): `fettle` sha256 `3af88907…`, `fettle-app` `0e43fd3f…` (`pair_probe` `7c26ebfd…`).
- Owner file: scratch only (`~/.hermes/cache/scratch/fettle-fix15/owner/DnD_-_Ship_2.stl`); never committed.

## Follow-ups (not blockers)

- **DR-F13-1** — owlbear fill-cluster pairs; far-future **DR9-F2** full elimination — unchanged, out of this trigger (dragon 1,401 pairs / 500k tris and owlbear raw 960/975 / 1.6M stay honest partial: dense/diffuse pairs outside the seam trigger).
- Thin-wall advisory count is geometry-derived and may shift slightly when a seam zone is rebuilt (owner: 362 → 360); advisory only.

## Coordinator final gate (settled tree, `git diff 12be96c HEAD -- crates` empty)

`cargo fmt --all --check` OK · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **374 passed / 0 failed / 0 ignored** (70 suites) · SPDX **111/111** · `cargo xtask layers` OK (10 core crates) · `check_docs.py` **27/27**.
