# Phase 3.7 — Round 5 Findings: workflow golden update, T4.1 complex-op UI harness, final green

**Final HEAD:** `f6068d3` (UX docs commits `85a7d3f`, `f6068d3` landed mid-round; code unchanged since `02f9786`). Harness rebuild + all new cases at HEAD; release binaries built at `02f9786` (code-equivalent). Evidence: `tools/verify/results/phase3-kernel/round5/`.

## GOLDEN — workflow::export_stl_geometry updated

- **Old → new:** `tools/verify/ui_harness/src/scenarios.rs:350` expected **1,268 tris / 34,317.108 mm³**; updated to **1,300 tris / 34,313.644 mm³** (volume tolerance ±1.0 mm³ and `export_stl_strict_watertight` retained).
- **Delta cause — intended fixes, reasoned from the landed changes:**
  - T3.1 cut cleanup (`980a00a`) calls `booleans::finish`, which only invokes `cleanup_boolean_output` when `!strict_watertight` (`crates/ops/src/booleans.rs:57-66`); the workflow cut output was already strict watertight (the prior golden's watertight check passed), so cut cleanup is a no-op for its geometry.
  - T3.2 emboss (`a0c2692`) changed named-face top placement from the bbox centre to the area-weighted centroid of aligned planar triangles on the extreme plane. The workflow fixture is non-symmetric; the 6 “Fettle” glyphs moved onto its actual off-centre planar top patch, and the subsequent z=10 cut intersects the shifted glyph geometry → **+32 triangles, −3.464 mm³** (still strict watertight, same emboss/cut status copy). No other geometry-bearing change touches this path.
- **Re-run:** `workflow` case now **69/69 passed** (previously 68/69 only `export_stl_geometry`).

## T4.1 — complex-op UI harness cases (`fix7.rs`, new cases registered in scenarios.rs)

All four drive the real UI paths on scratch fixture `/home/sheppe/.hermes/cache/scratch/fettle-p37-corpus/multi_shell_80k.stl` (**81,920 tris**; import ~83–87 ms, sync). Each case: open dialog via Modify menu (or Settle submenu), apply with defaults/specified field, step through async op, check busy/copy/responsiveness, save resulting mesh, verify independently with `check_mesh.py --json`, then Ctrl+Z undo restore. **4/4 checks per case passed.**

| case | dispatch / busy / wall | steps, max step | result | independent check_mesh | undo |
|---|---|---|---|---|---|
| `complex_cut` | Cut dialog, Position 0 mm, keep Top; click **2.25 ms**, dialog closed; `Cutting… 0.0 s`; `Cancel unavailable` true, `Cancel operation` false; **wall 0.4246 s** | **126 steps**, max **109.67 ms** | **81,920 → 41,976 tris**; status `Cut: keep top at z = 0 mm — "multi_shell_80k" → "multi_shell_80k top" (41,976 tris, 8,373.0 mm³).` | **watertight True**, boundary/nm/nmv/orientation/degenerate **0**, **components 4**, tris 41,976, vol **8,373.050 mm³** | undo 1→2, Ctrl+Z restores 81,920/digest/undo depth 1 |
| `complex_emboss` | Emboss dialog, Text `F`, raised/top defaults; click **2.64 ms**, dialog closed; `Embossing… 0.0 s`; `Cancel unavailable` true; **wall 0.4775 s** | **179 steps**, max **21.90 ms** | **81,920 → 81,956 tris**; status `Embossed "F" on "multi_shell_80k" — raised 1 mm, 1 glyph.` | **watertight True**, defects **0**, **components 5**, tris 81,956, vol **16,760.186 mm³** | 1→2, restores 81,920/digest |
| `complex_hollow` | Hollow dialog, Wall thickness `1`; click **2.32 ms**, dialog closed; `Hollowing… 0.0 s`; `Cancel unavailable` true; **wall 0.8924 s** | **338 steps**, max **43.24 ms** | **81,920 → 163,840 tris**; status `Hollowed "multi_shell_80k" — 1 mm wall (method: offset).` | **watertight True**, defects **0**, **components 8** (4 outer + 4 cavities), tris 163,840, vol **4,539.178 mm³** (cavity vs 16,746.100) | 1→2, restores 81,920/digest |
| `complex_settle` | Modify ▸ Settle ▸ Auto (no dialog); click **3.99 ms**; `Settling… 0.0 s`; `Cancel unavailable` true; **wall 3.5940 s** | **1,405 steps**, max **24.26 ms** | tris unchanged 81,920; status `Settled "multi_shell_80k" on face 9775 — height 37.8 mm, grounded at z = 0.` | **watertight True**, defects **0**, **components 4**, tris 81,920, vol **16,746.100 mm³** | 1→2, Ctrl+Z restores original digest/tris/undo depth |

All four: `steps_during >= 1`, `max_step_ms < 500 ms`, busy label time-only matching §13, dialog closed immediately at dispatch, `Cancel unavailable`/no `Cancel operation` (non-Simplify ops unchanged), independent saved-output STL watertight with all strict defect counts 0, and one undo restores digest/triangle count.

## HARNESS final group — all green

At final HEAD `f6068d3`: **48 cases, 355/355 checks passed, 0 failures** (`round5/group/summary.txt`; 44 prior cases + 4 new complex-op cases). Previous 338/339 is now resolved: workflow 69/69; all fix6/fix7/async cases green (async_simplify 8/8, simplify_cancel 5/5, simplify_guard_checks 3/3, owlbear_simplify_async 3/3, async_modify_ops 2/2, async_emboss 2/2, async_lithophane 2/2, async_settle 2/2, async_boolean 14/14, busy_indicator 4/4), render/camera/nav/gizmo/picking/undo/drop/stress/memory/perf/repair/combine cases all pass, plus complex_cut/emboss/hollow/settle **4/4 each**.

## G4 — regression confirmation at final HEAD `f6068d3`

- `cargo test --workspace`: **201 passed / 0 failed / 0 ignored**.
- `cargo fmt --all --check` exit **0**; `cargo clippy --workspace --all-targets -- -D warnings` exit **0**.
- License headers **82/82**; SPDX **82/82**; `check_docs` **27/27** (after UX docs commits `85a7d3f`/`f6068d3` landed).
- Release harness rebuilt; golden workflow check updated and passing; no product-code changes in this round beyond test harness.

## Defects

**None.** Workflow golden drift confirmed as intended emboss-placement/cut-cleanup consequence and updated; T4.1 complex-op UI paths pass with watertight outputs and undo.

## Artifacts

- `tools/verify/ui_harness/src/{scenarios.rs,fix6.rs,fix7.rs}` (workflow golden 1,300 / 34,313.644; new `complex_cut`, `complex_emboss`, `complex_hollow`, `complex_settle` cases in fix7.rs, `f6_open_dialog_via_menu` exposed)
- `tools/verify/results/phase3-kernel/round5/FINDINGS.md`, `round5/{harness_build.log,workspace_tests.log,fmt.log,clippy.log,license.log,check_{spdx,docs}.{json,log},cases/{workflow,complex_cut,complex_emboss,complex_hollow,complex_settle}.{json,stdout},group/{summary.txt,raw_summary.txt,*.json,*.stdout}}`
- Generated outputs in `~/.hermes/cache/scratch/fettle-p37-r5-cases/` / `~/.hermes/cache/scratch/fettle-p37-r5-group/`.
- Commit under `tools/verify` (`test(phase3.7): Round 5 — workflow golden updated 1,300/34,313.644; T4.1 complex UI cases; 48-case harness 355/355 green`).
