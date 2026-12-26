# Phase 3.8-fix (phase3-fix8) — Independent verification (DR8-T4)

**Owner:** @application-tester · **Ticket:** DR8-T4 · **Round:** R1 baseline + acceptance harness; post-fix run after DR8-T2/T3 land.
**Owner report (2026-12-26):** "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl`.
**Owner file (scratch copy, never committed):** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` — 25,001,934 B, 500,037 tris, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`.
**Related:** [`PLAN.md`](PLAN.md) · [`TEAM_LOG.md`](TEAM_LOG.md) · `docs/phase3-fix7/VERIFICATION.md`

---

## 0. Deliverables and evidence map

| Artefact | Path | Status |
|---|---|---|
| Baseline CLI (dragon head `repair` / `--deep`, JSON + stdout + timings) | `tools/verify/results/phase3-fix8/baseline/` | pending |
| Baseline in-app repro (dragon head on `:20` / harness) | `tools/verify/results/phase3-fix8/baseline/` | pending |
| Baseline harness inventory (total / runnable / 3 fixture-absent) | `tools/verify/results/phase3-fix8/baseline/harness/` | pending |
| Acceptance harness cases `ui_fix14_*` + F-8 fixes | `tools/verify/ui_harness/src/fix14.rs`, `fix3.rs`, `fix6.rs`, `scenarios.rs` | pending |
| Corpus sweep before/after (201 STLs) | `tools/verify/results/phase3-fix8/{baseline,after}/corpus_sweep.json` | pending |
| Post-fix gate | `tools/verify/phase3_fix8_gate.py` → `tools/verify/results/phase3-fix8/after/gate.json` | pending |
| Phase 3.7 gate re-run | `tools/verify/results/phase3-fix8/after/fix7_gate/gate.json` | pending |
| Regression (owner owlbear copy) | `tools/verify/results/phase3-fix8/after/owlbear/` | pending |
| Findings | §6 of this file | pending |

---

## 1. Acceptance plan (derived from PLAN.md DoD + D-F8-1..6, not the implementer diff)

Baseline pin: **`362807b`** (docs HEAD `180f4c5`; code identical). Baseline binaries built from a clean `git archive 362807b` tree; pinned in scratch.

| ID | Case | Driver | PASS threshold (exact) | Rule |
|---|---|---|---|---|
| **V-F8-1** | Dragon-head normal repair | `fettle repair dragon_head_1.stl --json … -o …` | exit **0**; `verdict == repaired`; `result.status == repaired`; `watertight == true`; `kernel_valid == true`; `issues_remaining == 0`; stdout no `NOT watertight`; output STL strict per `check_mesh.py` (boundary/nm edges/nm verts/degenerate/non-finite/orientation/duplicate/inverted/loose all 0, signed volume > 0); wall target ≤ 6 s (recorded), limit ≤ 20 s | DoD #1, D-F8-4 |
| **V-F8-2** | Dragon-head `--deep` no regression | `fettle repair dragon_head_1.stl --deep --json …` | exit 0, repaired, strict output, kernel NoError | DoD #1 |
| **V-F8-3** | Honest accounting | dragon CLI + corpus sweep + owlbear | no report with `issues_remaining == 0` and (`watertight == false` or kernel rejected) | DoD #3, D-F8-3 |
| **V-F8-4** | Dialog state matrix (real widgets) | harness `ui_fix14_repair_dialog_states` | (i) clean/repaired → no `Try deep repair (slower)`; (ii) partial/could-not with residue (watertight or remaining residue, incl. 0-remaining class where reachable) → `Try deep repair (slower)` present, enabled; (iii) error (`Err`) → report dialog opens, error sentence item line, `Result: Could not repair — …`, deep offer present, enabled — sync **and** async; (iv) busy → offer disabled + busy card above modal (existing `ui_fix13_cancel_repair` included) | D-F8-1, D-F8-2, D-F8-3, D-DR-1 |
| **V-F8-5** | Dragon-head in-app flow (async >50k) | harness `ui_fix14_dragon_repair` | open copy → Repair → honest report dialog; if repaired → no offer (record); if partial/could-not → offer present; saved scene agrees with independent `check_mesh.py` | DoD #2, D-F8-6 |
| **V-F8-6** | Recovery path | harness `ui_fix14_recovery_deep` | partial fixture → offer → click `Try deep repair (slower)` → completes to repaired, strict scene + `check_mesh.py`, undo +1 | DoD #2 |
| **V-F8-7** | Sync path (≤50k) matrix | harness `ui_fix14_repair_dialog_states` | clean no offer; partial offer→deep repaired; error dialog + offer | D-F8-1/2 |
| **V-F8-8** | F-8 cases runnable | harness `owlbear_drag_smoke`, `owlbear_simplify_async`, `simplify_guard_checks` | each green from deterministic in-repo generated fixtures; full harness 0 skipped | D-F8-5 |
| **V-F8-9** | Corpus sweep | `tools/verify/phase3_fix8_corpus_sweep.py` over `corpus/real` (201) before/after | 201/201 attempted per run; skipped timeouts recorded; no `repaired → partial/could-not`, no new `Err`/crash/exit 2/timeout | PLAN DR8-T4 |
| **V-F8-10** | Owlbear regression | copy `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl` → scratch, `repair --json`, `--deep --json` | exit 0, repaired, issues_remaining 0, strict watertight; timing recorded | DR8-T2 |
| **V-F8-11** | Gates + repo checks | `phase3_fix8_gate.py`, `phase3_fix7_gate.py`, fmt/clippy/layers/license/spdx/docs 27/27/workspace tests/static audit | all exit 0 / PASS | PLAN DoD #4 |
| **V-F8-12** | General fix / no special-casing | diff review of `crates/` after fix | no filename/`dragon`/`owlbear`/hash special-casing in changed lines | D-F8-4 |

---

## 2. Baseline at `362807b` (measured 2026-12-26; evidence `tools/verify/results/phase3-fix8/baseline/`)

> Host-load caveat: the machine ran at load average ~39 on 12 cores during this capture (concurrent agent builds), so wall times are inflated versus the coordinator's quiet-host numbers (2.09 s / 5.51 s). All deterministic values match. Evidence: `baseline/manifest.json`, `baseline/repair.{json,out,err,time}`, `baseline/deep.{json,out,err,time}`, `baseline/deep_check_mesh.json`, `baseline/corpus_sweep.json`, `baseline/harness/`, `baseline/new_cases/*.json`.

### 2.1 Baseline build pin

The shared working tree carried the engineer's in-progress uncommitted edits (`M crates/repair/src/lib.rs`, `?? crates/repair/tests/trace_dragon.rs`) during this capture, so the baseline was built from a clean `git archive 362807b` tree at `~/.hermes/cache/scratch/fettle-dragon/tester/baseline-src` (never from the dirty tree). `git diff --stat 362807b..180f4c5` = `docs/phase3-fix8/**` only (code identical).

| Binary | sha256 | Notes |
|---|---|---|
| `baseline-src/target/release/fettle` (pinned copy `tester/pin/fettle-362807b`) | `60abee58e63f473d54e3bb1b43c31bcdd854febeeff28695aaa38a128208a91a` | identical to fix7 R3 CLI build (CLI source unchanged) |
| `baseline-src/target/release/fettle-app` (pinned `tester/pin/fettle-app-362807b`) | `47dc9f01fa06b6c0ba392a0153925bd5e68a79139f293c090bb1a83d84973481` | baseline app build |
| 67-case harness binary (pinned `tester/pin/harness-362807b`) | `792ad7f6fbf0a5d46f50ec43064f1f02843f31b2553772ca38c1c408842ccbe1` | old-case suite (67 cases) |
| new-cases harness built against `362807b` archive (`baseline-src/.../fettle-ui-harness`) | `aac29b66995aa5ce7065f79f89529622bdd9a8a113f1fb295e18ef215f0c3ec0` | `fix14` + F-8 fixtures (baseline bug-repro runs) |

Dragon copy sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`, 25,001,934 B (unchanged).

### 2.2 CLI reproduction — dragon head (pinned baseline CLI `60abee58…`)

| Run | Measured |
|---|---|
| `fettle repair dragon_head_1.stl --json baseline/repair.json` | **exit 1, wall 6.263 s** (`baseline/repair.time`). `verdict=partially_repaired`, `result.status=partially_repaired`, `issues_found=4, issues_fixed=4, issues_remaining=0`, `result.watertight=false`, `kernel_valid=false`, `kernel_status="mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"`. `pre.inconsistent_edges=0` → **`post.inconsistent_edges=6`**, boundary 0, non-manifold edges 0, non-manifold vertices 0, duplicate faces 0, inverted shells 0, `post.watertight=true` (non-strict flag), triangles 500,040. Output: `Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.` (`baseline/repair.out`). |
| `fettle repair dragon_head_1.stl --deep --json baseline/deep.json -o …` | **exit 0, wall 12.223 s** (`baseline/deep.time`). `verdict=repaired`, `result.status=repaired`, `issues_remaining=0`, `watertight=true`, `kernel_valid=true`, `kernel_status="NoError (volume 352046.595020)"`, `deep={rounds: 2, watertight: true, elapsed_s: 6.855}`, `post.inconsistent_edges=0`, triangles 500,040. Independent `check_mesh.py` on the output (`baseline/deep_check_mesh.json`): `watertight=true`, boundary 0, non-manifold edges 0, non-manifold vertices 0, orientation inconsistent 0, duplicate faces 0, inverted shells 0, signed_volume 352046.59502, triangles 500,040. |

Both deterministic signatures match the coordinator reproduction; wall times higher only from host load.

### 2.3 In-app baseline reproduction (harness driving the real `FettleApp` widgets on baseline code)

New acceptance case `ui_fix14_dragon_repair` against the `362807b` archive (`baseline/new_cases/ui_fix14_dragon_repair.json`, 3/5 checks PASS — the two failures are the owner-reported bugs):

- Import of the 500,037-tri copy through the real Import dialog succeeded (`fixture_label: dragon_head_1 scratch copy`, sha matches); Modify ▸ Repair ran async (`busy_seen=true`, repair wall 4.14 s).
- Report dialog opened: title `Repair report — "dragon_head_1"`, `After: 500,040 tris, not watertight, volume 352,046.9 mm³`, `Result: Could not repair — 4 found, 4 fixed, 0 remaining. Mesh is NOT watertight.`, **`deep_offer=false`, `Try deep repair (slower)` absent** (present=false, enabled=false). Scene unchanged (500,037 tris, saved scene non-strict) — honest-failure path.
- **FAIL `f14_dragon_no_zero_remaining_nonwatertight`** (0 remaining with NOT watertight — DoD #3) and **FAIL `f14_dragon_deep_offer_rule`** (residue without offer — the owner's "deep repair buttons are gone"). These are the same failures a small sync fixture shows (below).

State-matrix case `ui_fix14_repair_dialog_states` on baseline (`baseline/new_cases/ui_fix14_repair_dialog_states.json`, 6/21 checks PASS — 18-check core + 3 UX-75 checks added after the UX contract landed):

| State fixture | Baseline observed (measured) | Checks |
|---|---|---|
| (i) repaired small (`f14_damaged_cube.stl`, 768→ repaired, strict) | report dialog opens, `Result: Repaired`, after watertight, `deep_offer=false`, no deep button | 3/3 PASS |
| (ii) partial zero-remaining (`f14_open_squares.stl`, 4 tris → 8 tris) | `After: 8 tris, not watertight, volume 0.0 mm³`, `Result: Could not repair — 1 found, 1 fixed, 0 remaining. Mesh is NOT watertight.`, `deep_offer=false`, no button | 1/4 PASS — **FAIL** zero-remaining honesty + **FAIL** show offer |
| (iii-sync) `Err`: import non-watertight `f14_err_small.stl` (46 tris) → banner `Repair now` → delete object (banner stays) → click `Repair now` | `act_repair` → `repair_for_ui` `Err("unknown object \"f14_err_small\"")`; status bar only `Unknown object "f14_err_small".`; **no dialog** (`report=None`), no deep offer | 0/5 PASS |
| (iii-async) two-name banner `Repair all` after deleting the first of two non-watertight objects (remaining `f14_err_large.stl` = 76,798 tris > 50k) | async branch exercised (`busy_seen=true`, large_tris 76,798), worker `Err`; status bar only `Unknown object "f14_err_small".`; **no dialog**, no deep offer; scene unchanged | 0/5 PASS |

Recovery case `ui_fix14_recovery_deep` at baseline: 4/4 PASS (generated partial fixture: normal repair partial with deep offer → click `Try deep repair (slower)` → async deep completes repaired, strict scene + `check_mesh` strict, undo +1) — confirms the existing offer works where `remaining > 0` and fails only on the zero-remaining/Err paths.

### 2.4 Harness inventory at baseline

- Old 67-case harness binary (`792ad7f6…`, full suite, evidence `baseline/harness/summary.json`): **67 total cases, 60 runnable+passing, 7 fixture-absent precheck failures, 0 code regressions among runnable cases**; 434/441 checks. `ui_fix13_cancel_repair` **23/23 PASS** (195.07 s; owner scratch copy restored from the read-only attachment, sha `36a599da…`).
  - The 7 fixture-absent cases (each 0/1, fails its fixture-present check before any app code runs): the 3 documented F-8 cases (`owlbear_drag_smoke` → `f3_owlbear_fixture_present`; `owlbear_simplify_async` → `f6_owl_fixture_present`; `simplify_guard_checks` → `f6_guard_raw_owl_present`) **plus** 4 more whose scratch fixture `/home/sheppe/.hermes/cache/scratch/fettle-p37-corpus/multi_shell_80k.stl` was also pruned (`complex_cut`, `complex_emboss`, `complex_hollow`, `complex_settle` → `f7_complex_*_fixture_present`). In fix7 R3 those 4 passed only because `phase3_fix7_gate.py` had regenerated that scratch corpus immediately before the harness run. All 7 are made self-contained (generated in-process) in §3.
- New cases at baseline (bug-repro run, `baseline/new_cases/`): `ui_fix14_repair_dialog_states` 6/18 FAIL (expected, bug repro), `ui_fix14_recovery_deep` 4/4 PASS, `ui_fix14_dragon_repair` 3/5 FAIL (expected, owner bug repro); F-8 replacements green at baseline: `owlbear_drag_smoke` 3/3 (172,800-tri generated fixture, dx 8.0 exact, undo+1, no rebuild), `owlbear_simplify_async` 4/4 (172,800 → 50 % strict, undo restores), `simplify_guard_checks` 4/4 (76,798-tri raw open rejected up front + small-sync guard), `complex_{cut,emboss,hollow,settle}` 4/4 each (generated 81,920-tri 4-icosphere fixture).

---

## 3. Harness work (acceptance cases + F-8 fixtures)

Files (tester-owned `tools/verify/ui_harness/src/`):
- **`fix14.rs` (new)** — three acceptance cases, registered in `scenarios.rs` + `lib.rs`:
  - `ui_fix14_repair_dialog_states` (21 checks, sync matrix + both Err paths, aligned to UX contract checks 73–75): (i) `f14_damaged_cube.stl` (generated grid-8 cube with deleted/flipped/duplicate faces) → repaired report, strict, no offer; (ii) `f14_open_squares.stl` (generated 2-sheet 4-tri mesh, partial with 0 remaining class) → honest accounting + offer present/enabled (or clean with no offer, honesty checked against scene diagnostics); (iii) sync `Err` via the real UI banner route (import non-watertight `f14_err_small.stl`, banner `Repair now`, delete the object while the banner retains its name, click `Repair now` → `repair_for_ui` returns `Err("unknown object …")`) → dialog opens, `Result: Could not repair — …`, error sentence item (capitalized, visible **inside the modal frame**), deep offer enabled, no invented metrics, no `Before:`/`After:` metrics lines, scene unchanged, and clicking `Try deep repair (slower)` from the error dialog runs and re-renders the error honestly (dialog + enabled offer return); (iii-async) same route with a two-name `Repair all` banner (`f14_err_small.stl` deleted, `f14_err_large.stl` 76,798 tris > 50k stays) so `total_tris > 50k` takes `start_async_repair` → async worker `Err`; checks busy seen + async branch + same dialog/no-metrics assertions.
  - `ui_fix14_recovery_deep` (4 checks): generated `f14_recovery.stl` (grid-20 cube + touching cube at a vertex + every 53rd tri deleted) → normal repair partial with deep offer → click `Try deep repair (slower)` → completes repaired, report clean/no offer, scene strict + `check_mesh.py` strict, undo +1, digest changed.
  - `ui_fix14_dragon_repair` (5 checks): opens the dragon scratch copy (size + sha pinned; generated ~475k-tri fallback if the copy is absent so the case stays runnable), async Repair, honest-result check against independent scene diagnostics + `check_mesh.py` on the saved scene, DoD #3 check (`0 remaining` never with non-watertight), D-F8-1 offer rule (clean → no offer, residue → offer present + enabled). Records `outcome`.
- **`fix3.rs` `owlbear_drag_smoke`** (F-8-1): scratch `Owlbear_01_32mm_round2.stl` replaced by generated 172,800-tri grid cube `large_drag_smoke.stl` (32 mm, 8.6 MB → async import); checks `f3_large_drag_fixture_present`, `f3_large_drag_fixture_imported`, `f3_large_drag_30_steps` (dx 8.0 ± 0.5 at 38.4 px, live change, undo +1, no mesh rebuild, status `Moved "large_drag_smoke" …`).
- **`fix6.rs` `owlbear_simplify_async`** (F-8-2): scratch `Owlbear_fixed.stl` replaced by generated 172,800-tri watertight grid cube `large_simplify.stl`; 50 % async simplify strict + undo restore; checks renamed `f6_large_simplify_*`.
- **`fix6.rs` `simplify_guard_checks`** (F-8-3): raw non-watertight 76,798-tri generated grid cube (`large_open_guard.stl`, last 2 tris dropped); guard must reject up front (`Could not simplify: mesh is not watertight — run repair first.`, busy seen, `Cancel operation`, scene/undo unchanged); small icosphere sync check unchanged; checks `f6_guard_raw_open_fixture_present`, `f6_guard_raw_open_large_rejected_up_front`.
- **`fix7.rs` `complex_op`** (4 extra scratch-dependent cases found at baseline): `multi_shell_80k.stl` generated in-process (4 disjoint `icosphere(10, 5)` copies at (0,0,0), (50,0,0), (0,50,0), (50,50,0) = 81,920 tris) instead of reading pruned scratch; all 4 run green at baseline.
- **`fix13.rs`**: when the scratch owner copy is missing, restore it from the read-only attachment `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl` into scratch (never writes the attachment); `ui_fix13_cancel_repair` ran 23/23 at baseline with this.

Outcome at baseline: 7 old cases made runnable + 3 new cases (2 fail on the reported bugs at baseline as required; 1 passes). Full post-fix harness must be **70/70 cases, 0 skipped, 0 failed**.

---

## 4. Post-fix verification (DR8-T2/T3)

pending

---

## 5. Traceability

pending

---

## 6. Findings

pending

---

## 7. Evidence index

pending
