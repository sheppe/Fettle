# Phase 3.7 — Round 2 Findings: new simplify pipeline (G1/G2), matrix completion, harness updates

**Verified HEAD:** `e28d8b6` (engineer `0c129a5`, `6e9d2ae`, `5111367`); UX §14 landed concurrently (`ee2a3b1`, `c4f8292`). Release workspace + release harness built from HEAD. Matrix binary fresh release at HEAD. **Status: PARTIAL** — G1/G2 verified (with two defects found), matrix **47/50 cells** classified; 3 cells (`owlbear_repaired|repair`, `owlbear_repaired|deep_repair`, `merge_owlbear_base`) `not_run` at the tester run-time-budget cutoff (no invented results).

## G1 — new simplify pipeline: PASS on functional gates, 2 quality defects below

### Real owlbear 50% Simplify (release CLI + harness UI path)

- **Release CLI** `fettle repair ~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl --simplify 0.5 -o <scratch>/fettle-p37-owl_simplify.stl --json` → **exit 0, wall 20.347 s** (engineer claim 20.36 s confirmed; release smoke simplify-only claim 9.259 s vs harness UI op wall 10.7977 s).
  - Triangles **1,680,604 → 839,630** (−50.04%); report `simplify: {applied:true, before:1680604, after:839630, reduction_pct:50.0, volume_change_pct:0.06}`.
  - stdout result: `Result: Checked — 1 warning, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Reduced: 1,680,604 → 839,630 triangles (−50.0%) — volume change 0.1%.`
  - Independent `check_mesh.py --json` on saved output: **watertight True, closed_manifold True, orientation_consistent True, triangles 839,630, boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, orientation_inconsistent_edges 0, degenerate_triangles 0, duplicate_faces 0, non_finite 0, signed_volume 40,188.375346 mm³** vs input 40,210.776696 mm³ → **volume change 0.0557% ≤1%**. **BUT connected_components = 27** (input 1): component_triangles `[4×13, 6×2, 8×3, 10, 14, 20×2, 24, 26, 142, 1450, 837836]` — defect 2.
- **Harness UI path** (`owlbear_simplify_async`, 3/3 passed, 19,777 ms total, import 5.386 s): dispatch click **14.22 ms**, dialog closes; busy **122 samples**, first `Simplifying… 0.0 s` (allowed transient fallback before first progress tick per UX §14), last `Simplifying… 100% · 10.4 s`; `Cancel operation` shown, `Cancel unavailable` absent; **op wall 10.7977 s**, **3,634 steps during op**, max step **414.83 ms** (<500 ms); final status **`Simplified "Owlbear_fixed" — 1,680,604 → 839,630 tris (−50.0%), volume change 0.1%.`**; tris ratio 0.499600; **strict_watertight_after true**, independent volume change **0.05571%**; diagnose **shells_after = 27**; undo 1→2 and one Ctrl+Z restores 1,680,604 tris/digest.

### Synthetic large `async_simplify` (updated fix6 case, 8/8 passed, 2,610 ms)

- Runtime 120,000-tri bumpy grid (n=100) → **59,994 tris** (ratio 0.49995); status **`Simplified "bumpy100" — 120,000 → 59,994 tris (−50.0%), volume change 0.0%.`**
- **Saved output STL** (`cases/out_async_simplify/async_simplify/result.stl`) independently checked with `check_mesh.py --json`: **watertight True, boundary_edges 0, non_manifold_edges 0, non_manifold_vertices 0, orientation_inconsistent_edges 0, degenerate_triangles 0, duplicate_faces 0, connected_components 1, triangles 59,994** (matches in-memory count).
- Busy samples: `Simplifying… 0.0 s` then `Simplifying… 0% · 0.0 s` … `100% · 0.3 s`; percent list `[0,6,12,19,25,31,38,38,44,50,56,62,69,75,75,95,95,100]` — **monotonic non-decreasing true**; every percent-bearing sample matches `^Simplifying… \d+% · \d+\.\d s$`; `Cancel operation` seen, `Cancel unavailable` absent; dispatch click 1.91 ms, 98 steps, max step 31.93 ms, wall 0.322 s; one Ctrl+Z restores 120,000/digest.

### ≤50k sync path unchanged

- `simplify_guard_checks::f6_guard_small_sync_simplify_watertight_undo`: runtime icosphere 5,120 tris → **2,528 tris**, `busy_after_sync=false`, dialog closed synchronously, click step 235.16 ms; status **`Simplified "small_ico" — 5,120 → 2,528 tris (−50.6%), volume change 0.4%.`**; strict watertight true, volume 4,179.739→4,163.440 mm³ (0.390%); undo restores 5,120/digest. Same tolerance/sync result copy as Round 3.

### CLI algorithm selection

- 5,120-tri fixture `small_ico.stl` at ratio 0.5: `--simplify-algorithm auto` exit 0, **2,528 tris** (50.6%, vol 0.39%) — identical to `tolerance` (2,528 / 50.6% / 0.39%); `meshopt` exit 0, **2,560 tris** (50.0%, vol 0.52%); all three outputs independently watertight True with boundary/nm/degenerate/duplicate **0/0/0/0**. `auto` correctly selects tolerance ≤50k.
- Invalid value: `--simplify-algorithm bogus` → **exit 2**, stderr exactly `error: invalid --simplify-algorithm value 'bogus'. Use auto, tolerance, or meshopt. Run 'fettle --help' for usage.`

## G2 — Cancel mid-Simplify: PASS (`simplify_cancel` fix7 case, 5/5 passed, 9,144 ms)

- 750,000-tri runtime bumpy fixture imported in 870.5 ms; Simplify ratio 50% dispatch click 3.27 ms, dialog closed, busy first `Simplifying… 0.0 s`; stepped to progress **`Simplifying… 6% · 0.1 s`** (op busy) and `Cancel operation` present (`Cancel unavailable` never seen); clicked `Cancel operation`.
- **Cancel latency 2.00 ms** (click → busy false, one cancel step; max step 0.0 ms), cancel button gone after settle frame; status exactly **`Cancelled. Scene unchanged.`**; tris **750,000 → 750,000**, digest unchanged, **undo 1 → 1** (no entry).
- Stale-result window **8.006 s / 346 steps** (longer than normal op window): scene/tris/digest/undo/status/busy stayed unchanged; stale result **never applied**; max stale step 1.33 ms.

## Harness updates (fix6/fix7)

- `fix6.rs::f6_busy_matches`: Simplify now requires §14 percent+timer regex (`Simplifying… {pct}% · {t:.1} s`), while other labels keep elapsed-only no-`%` regex. Added `f6_simplify_busy_matches` / `f6_plain_busy_matches`; `f6_busy_matches("Simplifying", …)` routes to §14.
- `async_simplify` check 58 renamed/changed: `f6_simplify_busy_text_exact_regex_no_percent` → **`f6_simplify_busy_text_exact_regex_percent_timer`** — accepts transient elapsed-only fallback before the first progress tick (landed UX §14 line 344/405/385 allows it) then requires every sample match percent regex + monotonic non-decreasing percents; result check now also saves output STL and asserts independent `check_mesh.py --json` watertight/zero counts/tris match.
- `async_simplify` check 61 changed: `f6_simplify_cancel_unavailable_honest_no_cancel_button` → **`f6_simplify_cancel_operation_wired_no_unavailable`** — expects `Cancel operation` present and `Cancel unavailable` absent for Simplify. Other fix6 cases (Hollow/Cut/Emboss/Lithophane/Settle) keep `Cancel unavailable` and passed: async_modify_ops 2/2, async_emboss 2/2, async_lithophane 2/2, async_settle 2/2, busy_indicator 4/4, async_boolean 14/14.
- `simplify_guard_checks` raw-owlbear check updated to expect wired `Cancel operation` (not `Cancel unavailable`) while busy — **now FAILS for the defect below (raw owl accepted)**; small-sync checks 2/2 PASS.
- Added `tools/verify/ui_harness/src/fix7.rs` (`simplify_cancel`) registered in `lib.rs`/`scenarios.rs::CASES` and dispatch. `owlbear_simplify_async` updated matcher passes 3/3.
- Regression harness group at HEAD: workflow 69/69, camera_nav 26/26, nav_presets 19/19, picking 6/6, undo_redo 8/8, gizmo_drag 2/2, gizmo_numeric 7/7, fix2_robustness 4/4, large_mesh_drag_perf 5/5, drag_drop_import 3/3, drag_drop_overlay 5/5, drag_drop_project_open 6/6, drag_drop_unsupported 4/4, drag_drop_probes 3/3.

## Matrix completion at HEAD `e28d8b6` (`baseline.json`)

50 planned cells: **47 classified** — **success 32, honest_fail 9, n_a 6, not_run 3**; **3 not_run**: `owlbear_repaired|repair`, `owlbear_repaired|deep_repair`, `merge_owlbear_base` (run-time budget cutoff while owlbear repair was in flight). Earlier 40 non-owlbear cells retained from Round 1 (same fixtures; matrix reader verified high_genus/others unchanged). New Round-2 cells:
- `owlbear_repaired|simplify`: **success 14.329 s**, 839,630 tris, watertight True, boundary 0/nm 0, volume change **−0.0557%**, **components 27**.
- `owlbear_repaired|hollow`: **honest_fail 11.291 s** — `hollow failed: the wall thickness may be too thick for this part, or the mesh could not be offset.`
- `owlbear_repaired|cut`: **honest_fail 9.592 s** — `plane cut produced a non-watertight part.`
- `owlbear_repaired|emboss`: **honest_fail 16.183 s** — `emboss result is self-intersecting.`
- `owlbear_repaired|lithophane`: N/A (image op).
- `owlbear_repaired|settle`: **success 12.794 s**, 1,680,604 tris, watertight True, boundary 0/nm 0, components 1, volume change 0.0%.
- `merge_large_creature_base`: **success 0.194 s**, 3,294 tris, watertight True, boundary 0/nm 0, components 1; volume change −18.44% vs simple sum of volumes (overlap between Ø64×2 mm base cylinder and large_creature disk; expected union < sum).
- `merge_owlbear_base`: not_run (Phase 3.2 evidence known 1,686,012 tris, watertight, volume 44,634.76 mm³; not re-measured this round).

## Defects

1. **[P1 — raw non-watertight input no longer rejected up front; guard bypass]** `simplify_guard_checks::f6_guard_raw_owlbear_rejected_up_front` FAIL: raw USB copy (`~/.hermes/cache/scratch/fettle-p36/Owlbear_01_32mm.stl`, 1,680,604 tris, strict_watertight=false) simplified directly at 50% → status **`Simplified "Owlbear_01_32mm" — 1,680,604 → 839,626 tris (−50.0%), volume change 0.1%.`** in **11.354 s**, undo 1→2, digest changed (839,626 tris), exit success; expected `Could not simplify: mesh is not watertight — run repair first.` The meshopt branch in `crates/repair/src/simplify.rs:109-132` never checks strict-watertightness of the **input** (the old tolerance kernel returned `NotClosed`, mapped at `crates/scene/src/engine.rs:2318-2324`); pinch repair repairs the decimated raw mesh and returns success. Repro: `cargo build --release --manifest-path tools/verify/ui_harness/Cargo.toml && fettle-ui-harness simplify_guard_checks …` or CLI `fettle repair Owlbear_01_32mm.stl --simplify 0.5 --simplify-algorithm meshopt` (CLI `repair` currently still fails earlier at normal repair; app direct Simplify succeeds). Requirement for Round 2 was: raw non-watertight owlbear must still be rejected up front.
2. **[P2 — owlbear simplified output fragmented into 27 shells/components]** CLI post-check `connected_components: 27` (input 1); harness diagnose `shells_after = 27`; largest shell 837,836 tris, then 1,450 and 142 tris, plus 24 tiny closed shells of 4–26 tris (13×4-tri, 6-tri×2, 8-tri×3, 10, 14, 20×2, 24, 26). All strict diagnostics are 0 and watertight=true, volume change 0.0557%, so the formal G1 guard passes, but the delivered mesh contains 26 detached fragments (likely pinch-repair fill/splits or decimator separating components). Repro: `target/release/fettle repair ~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl --simplify 0.5 -o <out>.stl --json <r>.json && python3 tools/verify/check_mesh.py <out>.stl --json` → `connected_components: 27`, `component_triangles` above. Relevant code: `crates/repair/src/simplify.rs:117-132` (meshopt → dedupe → `repair_pinches_with_control`), `crates/repair/src/pinch.rs`.
3. **Not a defect (UX §14):** first busy frame elapsed-only `Simplifying… 0.0 s` before first progress tick is explicitly permitted transiently by landed UX §14 (`docs/phase3/ux.md:344,405`, check 63); all percent-bearing samples conform and percents are monotonic. Harness check updated accordingly.

## G4 — regression

At HEAD `c4f8292` (UX §14 docs landed mid-round; code at `e28d8b6`): `cargo test --workspace` **189 passed / 0 failed / 0 ignored**; `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; license **82/82**; SPDX **82/82**; `check_docs` **27/27**. Harness: async_simplify 8/8, simplify_cancel 5/5, owlbear_simplify_async 3/3, simplify_guard_checks 2/3 (raw owl defect), async_modify_ops 2/2, async_emboss 2/2, async_lithophane 2/2, async_settle 2/2, busy_indicator 4/4, async_boolean 14/14, workflow 69/69, camera_nav 26/26, nav_presets 19/19, picking 6/6, undo_redo 8/8, gizmo_drag 2/2, gizmo_numeric 7/7, fix2_robustness 4/4, large_mesh_drag_perf 5/5, drag_drop_* 3/3, 5/5, 6/6, 4/4, 3/3.

## Remaining matrix/tickets

- Complete 3 not_run cells (`owlbear_repaired|repair`, `owlbear_repaired|deep_repair`, `merge_owlbear_base`) next round.
- New tickets from owlbear baseline: cut fails `plane cut produced a non-watertight part.`; emboss fails `emboss result is self-intersecting.`; hollow fails `wall thickness may be too thick...`; plus raw-input guard bypass (D1) and 27-component fragmentation (D2).

## Artifacts

- `tools/verify/results/phase3-kernel/baseline.json` (47 classified + 3 not_run), `round2/FINDINGS.md`, `round2/{owlbear_cli_simplify.json,owlbear_cli_simplify.stdout,stderr,owlbear_cli_simplify_check_mesh.json,cli_alg_{auto,tolerance,meshopt,bogus}.{json,stdout,stderr},cli_alg_{auto,tolerance,meshopt}.stl,cases/{async_simplify,simplify_cancel,simplify_guard_checks}.{json,stdout},group/*.json,group/summary.txt,workspace_tests.log,fmt.log,clippy.log,license.log,check_{spdx,docs}.{json,log},build_release.log,harness_build.log}`
- Source: `tools/verify/ui_harness/src/{fix6.rs,fix7.rs,lib.rs,scenarios.rs}`, `tools/verify/phase3_7_baseline_matrix.py`
- Scratch outputs/STLs: `~/.hermes/cache/scratch/fettle-p37-r2-out/`, `~/.hermes/cache/scratch/fettle-p37-matrix/`, `~/.hermes/cache/scratch/fettle-p37-owl_simplify.stl`.
