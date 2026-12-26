# Phase 3.8-fix (phase3-fix8) — Independent verification (DR8-T4)

**Owner:** @application-tester · **Ticket:** DR8-T4 · **Round:** R1 baseline + acceptance harness; post-fix run after DR8-T2/T3 land. **R2 re-check** after the N1 fix (D-F8-13) — §4.8.
**Owner report (2026-12-26):** "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl`.
**Owner file (scratch copy, never committed):** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` — 25,001,934 B, 500,037 tris, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`.
**Related:** [`PLAN.md`](PLAN.md) · [`TEAM_LOG.md`](TEAM_LOG.md) · `docs/phase3-fix7/VERIFICATION.md`

---

## 0. Deliverables and evidence map

| Artefact | Path | Status |
|---|---|---|
| Baseline CLI (dragon head `repair` / `--deep`, JSON + stdout + timings) | `tools/verify/results/phase3-fix8/baseline/` | DONE (`repair` exit 1 6.263 s; `--deep` exit 0 12.223 s) |
| Baseline in-app repro (dragon head, real FettleApp widgets via harness) | `tools/verify/results/phase3-fix8/baseline/new_cases/` | DONE (`ui_fix14_dragon_repair` 3/5 — FAIL zero-remaining honesty + offer rule; no `Try deep repair (slower)`) |
| Baseline harness inventory (total / runnable / 7 fixture-absent: 3 F-8 + 4 complex) | `tools/verify/results/phase3-fix8/baseline/harness/` | DONE (67 total, 60 pass, 7 fixture-absent, 434/441 checks) |
| Acceptance harness cases `ui_fix14_*` + F-8 fixes | `tools/verify/ui_harness/src/fix14.rs`, `fix3.rs`, `fix6.rs`, `fix7.rs`, `fix13.rs`, `scenarios.rs` | DONE; 70/70 cases, 491/491 checks, 0 skipped (R2 at `552ec76`: 70/70, **492/492** with `f14_dragon_status_thin_wall_digits`) |
| Corpus sweep before/after (200 STLs in `corpus/real` + manifest.json) | `tools/verify/results/phase3-fix8/{baseline,after}/corpus_sweep.json` | DONE (200/200 attempted both runs; identical histograms; 0 regressions; R2 re-run identical) |
| Post-fix gate | `tools/verify/phase3_fix8_gate.py` → `tools/verify/results/phase3-fix8/after/gate.json` | DONE — **PASS 6/6** (R1 at `64be05d`); R2 at `552ec76`: `r2/gate.json` **PASS 6/6** (§4.8) |
| Phase 3.7 gate re-run | `tools/verify/results/phase3-fix8/after/fix7_gate/gate.json` | DONE — **PASS 7/7** (R1); R2 re-run `r2/fix7_gate/gate.json` **PASS 7/7** (§4.8) |
| R2 re-check after N1 fix (D-F8-13) | `tools/verify/results/phase3-fix8/r2/` + §4.8 of this file | DONE — code `552ec76`; gate **PASS 6/6**; harness **70/70, 492/492**, 0 skipped; status bar = dialog = CLI (`thinnest 0.01 mm < 0.8 mm`); 0 open findings |
| Regression (owner owlbear copy) | `tools/verify/results/phase3-fix8/after/owlbear_{repair,deep}.json` | DONE (normal honest partial = baseline; deep repaired 0 remaining strict 1,600,010 tris) |
| Findings | §6 of this file | DONE — 0 open P0/P1/P2; F8-1..F8-5 closed; T-1/T-2 tooling closed; O-1..O-5 notes |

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

## 4. Post-fix verification (DR8-T2/T3 — commits `bbe66b8`, `b45440c`, `64be05d`; HEAD `56486b9`)

**Pin:** code = `64be05d970320a9378195e1448af56f956696b49` (`fix(app): share repair result sentence and use kernel_rejected flag (D-F8-8/11)`) stacked on `b45440c` (app) and `bbe66b8` (repair); HEAD at the final gate run = `56486b9` (tester/verify test commits only; `git status --porcelain` at gate start showed only `?? tools/verify/results/phase3-fix8/after/`).
**Diff scope:** `git diff --stat 362807b..64be05d -- crates` = 12 files, +1539/−339 (`fill.rs`, `lib.rs`, `deep.rs`, `pinch.rs`, `app/src/lib.rs`, `scene/src/engine.rs`, `cli/src/main.rs` + new tests `repair_integrity.rs`, `phase38.rs`, `repair_meta.rs`, `pipeline.rs`). Hostile scan of all added `crates/` lines for `dragon|owlbear|16f71859|500037|1599871|sha256sum|env::var|include_bytes|include_str|unsafe|rand::|filename` → **0 hits** (only two test comments name the "dragon-head class"). No file special-casing (D-F8-4).
**Binaries rebuilt at `64be05d`** (`after/logs/release_build.log`, `harness_build.log`, `binaries.sha256`): `target/release/fettle` sha256 `d577cdd4c88f46c314c52b6bb6cac03346a74568222d626603c066724b9047ea`; `target/release/fettle-app` `791d2ae8115840be5bed6168c6654feca4b46c99b0c9f2ba35026d4b8fcc1122`; `ui_harness` `69c584f7d22eaece294ae8fe7962d5c6c0659f7f1b868513631a4b58998ef961`.

### 4.1 `phase3_fix8_gate.py --out tools/verify/results/phase3-fix8/after` — **GATE PASS 6/6** (`after/gate.json`, `after/logs/gate_run.log`)

| Step | Result | Measured |
|---|---|---|
| `dragon_repair` | PASS | exit **0**, wall 12.211 s in this gate run (transient leftover load ~44 right after a host-load episode; see clean-host rerun 3.209 s / 3.265 s below), `verdict=repaired`, `status=repaired`, `triangles=500040`, `watertight=true`, `kernel_valid=true` (`NoError (volume 352046.595020)`), `issues_found=4, issues_fixed=4, issues_remaining=0`, `warnings=1` thin-wall; stdout **no** `NOT watertight`, no blocking `Could not fix`; output STL strict via `check_mesh.py` (boundary/nm edges/nm verts/orientation/duplicate/inverted/loose all 0, signed_volume 352046.59502, 1 component); sha256 `b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0`; output `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `dragon_deep` | PASS | exit **0**, wall 15.582 s in this gate run; `deep={rounds: 1, watertight: true, elapsed_s: 8.068}`, `repaired`, `issues_remaining=0`, strict output, same sha256 `b972c440…` |
| `owlbear` | PASS | attachment copied to scratch, sha `36a599da…`; **normal**: exit 1, wall 38.672 s (load-inflated; 14.666 s in the 09:29 run), `partially_repaired`, 7 found / 6 fixed / **1 remaining (open holes)**, 1,600,004 tris, honest (`remaining>0`, `watertight=false`, check_mesh matches) — identical to baseline/fix7 R3, no regression; **deep**: exit 0, wall 74.488 s (32.143 s in the 09:29 run), `repaired`, 7/7/0, `watertight=true`, 1,600,010 tris, volume 4378.05147, `deep={rounds: 2, watertight: true, elapsed_s: 57.265}`, strict output sha256 `b4a92c1e…` |
| `corpus_sweep` | PASS | 200/200 `corpus/real` STLs attempted (real dir has 201 entries: 200 STL + `manifest.json`), 0 timeouts/errors; after == baseline exactly: **checked 111 / clean 77 / repaired 11 / partially_repaired 1**; 0 status regressions, 0 new errors, 0 zero-remaining-non-watertight, `kernel_valid` true for 200/200 |
| `harness` | PASS | **70/70 cases, 491/491 checks, 0 failed, 0 skipped** (262.29 s); fixture-generated cases all green; D-F8-11 CLI vs dialog result line **converged=true** |
| `checks` | PASS | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX 96 files / 0 missing ✓, docs **27/27** ✓, `cargo test --workspace` ✓ (271 passed / 0 failed / 0 ignored across 57 binaries — standalone log `after/logs/workspace_test_j2.log`), static audit ✓ (122.43 s warm) |

Clean-host CLI rerun at `64be05d` (`after/dragon_normal_timing.txt`, `after/dragon_normal_direct.json`, `/tmp`-free): `run1 exit=0 wall=3.209 s`, `run2 exit=0 wall=3.265 s` (≤ 6 s DoD #1 target), outputs **byte-identical** (`b972c440…` both, `cmp` equal), `repaired / watertight true / 0 remaining / kernel_valid true / post.inconsistent_edges 0`.

**Gate negative self-test:** the same gate invoked with the pinned baseline CLI (`tester/pin/fettle-362807b`) and `--skip harness --skip checks` (`baseline/gate_negative_selftest.json`) → **GATE FAIL**: `dragon_repair` FAIL on exactly `exit_zero, verdict_repaired, result_status_repaired, result_watertight, kernel_valid, stdout_no_NOT_watertight, check_mesh_strict, honest_accounting_no_zero_remaining_nonwatertight` (dragon wall 6.263 s baseline); `dragon_deep`, `owlbear`, `corpus_sweep` PASS. The gate therefore detects the reported baseline bug and the DoD #3 violation.

### 4.2 Harness — `70/70` cases, `491/491` checks, `0` skipped (`after/harness/summary.json`, `after/harness/cases/*.json`)

- New acceptance cases: `ui_fix14_repair_dialog_states` **21/21**, `ui_fix14_recovery_deep` **4/4**, `ui_fix14_dragon_repair` **5/5**.
- Busy/cancel regression (D-DR-1): `ui_fix13_cancel_repair` **23/23** (192.81 s in the 09:29 run): canonical card-first ordering `f13_canonical_busy_card_above_dialog_cancel_clickable` PASS — `Cancel operation` rendered/clickable above the report modal while deep busy, click latency **1.69 ms**, worker stop **116.28 ms**, status exactly `Cancelled. Scene unchanged.`, retry disabled during run, dialog unaffected with retry re-enabled; final in-app deep repair 33.15 s → `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`, `deep_offer=false`, strict scene + `check_mesh.py`.
- F-8 cases runnable and green (renamed checks): `owlbear_drag_smoke` **3/3** (`f3_large_drag_fixture_present`, `f3_large_drag_fixture_imported`, `f3_large_drag_30_steps`), `owlbear_simplify_async` **4/4** (`f6_large_simplify_*`), `simplify_guard_checks` **4/4** (`f6_guard_raw_open_*`), `complex_cut/emboss/hollow/settle` **4/4 each** (`f7_complex_*_fixture_imported`).
- All other 56 cases green including `render_correctness_regression` 6/6, `render_baseline` 5/5, `async_boolean` 14/14, `stress` 11/11, `ui_fix_t8_dialogs` 6/6, pinned-copy cases.

### 4.3 Dialog state matrix — observed post-fix (real widgets, `after/harness/cases/ui_fix14_repair_dialog_states.json`)

| State | Observed post-fix (`64be05d`) | Result |
|---|---|---|
| (i) repaired small (`f14_damaged_cube.stl`) | report dialog, `After: 768 tris, watertight, volume 512.0 mm³`, `Result: Repaired — … Mesh is watertight.`, `deep_offer=false`, no `Try deep repair (slower)` in tree | PASS 3/3 |
| (ii) residue small (`f14_open_squares.stl`, volume 0) | `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (flipped faces). Mesh is NOT watertight.` (items name the flipped face + `Could not fix: 1 flipped face (blocking) — the repaired mesh is inside-out or empty.`), `deep_offer=true`, button present + enabled, `clean=false` matches independent strict diagnostics | PASS 4/4 |
| (iii-sync) `Err` (stale banner name after delete → `Repair now`) | `act_repair` → `repair_for_ui` `Err("unknown object \"f14_err_small\"")`; dialog opens: title `Repair report — "f14_err_small"`, items `["Unknown object \"f14_err_small\"."]` (label visible inside modal frame), `before=""`/`after=""` → **no `Before:`/`After:` labels**, `Result: Could not repair — Unknown object "f14_err_small".`, `deep_offer=true`, button present+enabled, no invented numbers, scene unchanged; clicking `Try deep repair (slower)` from the error dialog runs and re-renders the same honest error dialog with the offer enabled again | PASS 7/7 error checks |
| (iii-async) `Err` after `Repair all` with remaining 76,798-tri object | async branch exercised (`busy_seen=true`, `large_tris=76,798`), same dialog / sentence / result / no-metrics / offer / scene-unchanged (1 object, 76,798 tris, digest & undo unchanged) | PASS 7/7 error checks |
| (iv) busy | `ui_fix13_cancel_repair` 23/23 above: card above modal, `Cancel operation` clickable, `Try deep repair (slower)` disabled during run | PASS |

Zero-remaining class (`D-F8-3`): at baseline `f14_open_squares` and dragon were `0 remaining` + NOT watertight; post-fix both are now honestly counted as `1 remaining (flipped faces)` and `repaired` respectively, and the 0-counter-but-non-clean predicate branch is covered by `crates/scene/tests/repair_meta.rs::…` (`meta("partially_repaired", 0, false, false).deep_offer()`, `meta("repaired", 0, true, true).deep_offer()` etc.) passing in `checks`. No report in the matrix, dragon CLI, owlbear, or the 200-file corpus shows `0 remaining` with a non-watertight/kernel-rejected result.

### 4.4 Dragon-head in-app flow + recovery (`after/harness/cases/ui_fix14_dragon_repair.json`, `ui_fix14_recovery_deep.json`)

- **Dragon copy in-app (async >50k, 5/5 checks):** import 500,037 tris through the real Import dialog from the pinned scratch copy (sha `16f71859…`, 25,001,934 B); `Modify ▸ Repair` async (`busy_seen=true`, wall 4.56 s); report dialog: `After: 500,040 tris, watertight, volume 352,046.6 mm³`, `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`, **`deep_offer=false` and `Try deep repair (slower)` absent (correct: repaired, no recovery needed — recorded)**, scene updated to 500,040 tris, strict scene + `check_mesh.py` strict; `checks 5/5 PASS`.
- **D-F8-11 convergence:** `df8_11_dialog_result` == `df8_11_cli_result_line` exactly: `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (`gate.json` `harness.df8_11_result_line_converged=true`).
- **Recovery path (4/4 checks):** generated partial fixture (`f14_recovery.stl`, 4,721 tris): normal repair → `Result: Partially repaired — 3 found, 2 fixed, 1 remaining (open holes). Mesh is NOT watertight.` `After: 4,806 tris`, `deep_offer=true`, `Try deep repair (slower)` present+enabled → click → async deep completes: `After: 4,812 tris, watertight, volume 8,001.0 mm³`, `Result: Repaired — …`, `deep_offer=false`, no deep button, undo depth +1, digest changed, scene strict + `check_mesh.py` strict.
- **Coordinator Q2 note (verified independently):** at `64be05d` the recovery fixture **still requires deep repair** (normal repair leaves 1 remaining open hole with 8 boundary edges; `deep_offer=true`); it did not become a one-pass repair, so no fixture swap was needed and `ui_fix14_recovery_deep` genuinely exercises offer→deep→repaired.

### 4.5 Corpus sweep before/after (`baseline/corpus_sweep.json` vs `after/corpus_sweep.json`)

`python3 tools/verify/phase3_fix8_corpus_sweep.py` over `corpus/real` (200 STL files; the directory also holds `manifest.json`; per-file timeout 60 s, no `-o`, nothing skipped silently):

| Run | CLI sha16 | attempted | timeouts | errors | status histogram | zero-remaining non-watertight | post inconsistent > 0 |
|---|---|---|---|---|---|---|---|
| baseline (`362807b`) | `60abee58…` | 200/200 | 0 | 0 | checked 111 · clean 77 · repaired 11 · partially_repaired 1 | 0 | 0 |
| after (`64be05d`) | `d577cdd4…` | 200/200 | 0 | 0 | checked 111 · clean 77 · repaired 11 · partially_repaired 1 | 0 | 0 |

No status regression, no new `Err`/crash/exit 2/timeout; `kernel_valid=true` for all 200 in both runs; the single `partially_repaired` file is `39160.stl` (unfixed self-intersection, baseline identical).

### 4.6 Owlbear regression + notes

- Normal `fettle repair --json` on the owner cub copy (attachment sha `36a599da…`): exit 1, `partially_repaired`, 7 found / 6 fixed / **1 remaining (open holes: 115 partial)**, 1,600,004 tris, `watertight=false`, `kernel_valid=false`, wall 14.666 s (09:29 run) / 38.672 s (10:15 run under load). **Identical to the pinned baseline** (measured separately in scratch: exit 1, `partially_repaired`, 7/6/1, 1,600,004 tris; the coordinator Q1 ruling confirms the brief's "normal repair repaired" expectation was wrong; fix7 R3 recorded the same partial). Not a regression; honest accounting holds (`remaining>0`).
- `--deep --json`: exit 0, `repaired`, 7/7/0, 1,600,010 tris, volume 4378.05147, `watertight=true`, kernel `NoError`, `deep={rounds: 2, watertight: true, elapsed_s: 20.56}` (09:37 run) / 57.265 s (10:15 load run), wall 32.143 s / 74.488 s; output strict per `check_mesh.py`, sha `b4a92c1e…`. Observations vs fix7 R3: rounds 3 → 2 (the normal-pass orientation fix resolves the 64 flipped faces earlier) and byte sha differs, while tri count, volume (4 decimals), strictness and repaired status are unchanged — consistent with the DR8-T2 mechanism, no regression.
- Dragon normal output (500,040 tris, volume 352,046.595) is byte-identical across two clean runs (`b972c440…`) and matches the CLI deep output; it is not byte-identical to the baseline deep output (`2b541efe…`) because fill-patch orientation/order changed — `check_mesh` fields and volume are identical.

### 4.7 Phase 3.7 gate re-run (existing `phase3_fix7_gate.py`) — **GATE PASS 7/7** (`after/fix7_gate/gate.json`, `after/logs/fix7_gate_run.log`)

Run at the same tree (`head 56486b9`, CLI `d577cdd4…`, owner copy sha `36a599da…`):

| Step | Result | Measured |
|---|---|---|
| `deep_owner` | PASS | exit 0, wall 22.413 s, `deep={rounds: 2, watertight: true, elapsed_s: 14.336}`, `repaired`, 7/7/0, 1,600,010 tris, volume 4378.05147, sha256 `b4a92c1e…`, strict; re-diagnose `checked`, watertight, 0 remaining, `kernel_valid=true` |
| `deep_owner_repeat` | PASS | byte-identical output (`b4a92c1e…` both), same report digest, 2 rounds |
| `deep_max_time_1` | PASS (F-5 target note) | exit 1, wall **4.893 s** (limit ≤5; target 2 s missed as known F-5), `deep={rounds: 0, watertight: false, elapsed_s: 1.005}`, `could_not_repair`, honest 0-round report, budget named |
| `sigint_cancel` | PASS (shape B) | returncode −2, post-signal 0.012 s, no JSON / no output STL |
| `matrix` | PASS | 41 cells: **32 success / 4 honest_fail / 5 n_a**, no classification drift (`diffs []`), honest_fail set unchanged, no timeout/error; 9 expected skips (`owlbear_repaired|*`, `merge_owlbear_base`, retired source) |
| `owner_ops` | PASS | simplify 799,246 tris (`inverted_shells 3` — pre-existing F-3), hollow 3,200,020 (`inverted_shells 1` = cavity, F-4), cut 613,558 strict, settle 1,600,010 strict, emboss "F" 1,600,204 strict, repair & deep_repair clean no-ops (issues_remaining 0); all 7 exit 0 |
| `checks` | PASS | fmt, clippy `-D warnings`, layers, license, SPDX 96/0, docs **27/27**, `cargo test --workspace` ✓, static audit ✓ (123.42 s) |

No regression from the phase3-fix7 baseline: same cell classifications, same F-3/F-4 exceptions, deep output equivalent (2 rounds vs R3's 3 — see O-2).

### 4.8 R2 addendum (N1, D-F8-13) — code pin `552ec76`

**Trigger:** UX R2 at `64be05d` passed with one non-blocking P2 note, **N1** (`docs/phase3-fix8/UX_R2_REVIEW.md`): the status-bar line after dragon repair read `Repaired "dragon_head_1" — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0 mm < 0.8 mm.` while the dialog Result, the dialog item line and the CLI all said `0.01 mm`. Cause: `crates/scene/src/engine.rs` still formatted the thin-wall suffix with `fmt_len` (1 decimal, `0.014 → 0 mm`) instead of the canonical `fmt_mm_short` (`0.014 → 0.01`).

**What changed (`git show --stat 552ec76`):** `crates/repair/src/lib.rs` makes `fmt_mm_short` `pub` (+doc); `crates/scene/src/engine.rs` adds one `thin_wall_suffix(issues, thickness_mm)` helper using `fettle_repair::fmt_mm_short` and routes all three status-sentence thin-wall suffixes through it (lines 68–87, 1144, 1194, 1319), plus `thin_wall_format_tests` (2 new unit tests: `0.014 → "0.01 mm < 0.8 mm"` matches `report_result_sentence`; suffix absent without a thin-wall issue). No geometry/mesh code touched — the repair output STL is unchanged (sha256 `b972c440…`, identical to R1).

**Pin:** code = `552ec76`; HEAD at the R2 gate run = `2489d29` (tester commit adding the N1 harness check + gate convergence on top; `git diff 552ec76..2489d29 -- crates` = empty). Tester changes at `2489d29`: `tools/verify/ui_harness/src/fix14.rs` adds check `f14_dragon_status_thin_wall_digits` to `ui_fix14_dragon_repair` (closes the report dialog via `Close`, records the status bar at completion and after `Close`, requires the exact dialog-Result suffix ` Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` on both, with no `thinnest 0 mm`); `tools/verify/phase3_fix8_gate.py` compares dialog Result vs CLI Result line verbatim (the R1 gate stripped the thin-wall suffix before comparing) and adds explicit N1 checks `df8_11_result_line_exact`, `n1_case_check_present_passed`, `n1_thin_wall_digits_status_dialog_cli`.

**Binaries rebuilt at `552ec76`** (`r2/logs/build.log`, `r2/logs/binaries.sha256`): `target/release/fettle` sha256 `8af571e0bf9114bbb5c1743233d03fc4bb3ff043ea9d9b64eac08ef85a4895e0`; `target/release/fettle-app` `afc556b6d0fc9097d9e2220c93705d9eabf48bb6c55c974077c4b9dcca3784cd`; `ui_harness` `328d9d3fadd4fe6d7d807e889022e2a832031cce70bb4b93de62cadbf5c982d7`. Dragon copy sha `16f71859…` (unchanged).

**R2 gate — `phase3_fix8_gate.py --out tools/verify/results/phase3-fix8/r2` → GATE PASS 6/6** (`r2/gate.json`, `r2/logs/gate_run.log`; `git_status_at_start` = `?? tools/verify/results/phase3-fix8/r2/` only):

| Step | Result | Measured |
|---|---|---|
| `dragon_repair` | PASS | exit **0**, wall **2.949 s** (≤ 6 s target hit), `verdict=repaired`, status `repaired`, 500,040 tris, `watertight=true`, kernel `NoError (volume 352046.595020)`, 4 found / 4 fixed / 0 remaining, `warnings=1`, output STL strict, sha256 `b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0` (same as R1); Result line `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| `dragon_deep` | PASS | exit 0, wall 3.364 s, `deep={rounds: 1, watertight: true, elapsed_s: 1.638}`, `repaired`, 0 remaining, strict, sha256 `b972c440…` |
| `owlbear` | PASS | normal: exit 1, wall 8.047 s, `partially_repaired` 7 found / 6 fixed / **1 remaining**, 1,600,004 tris, honest partial (same as R1/baseline); deep: exit 0, wall 19.110 s, `repaired` 7/7/0, 1,600,010 tris, `watertight=true`, `deep={rounds: 2, elapsed_s: 12.464}`, strict |
| `corpus_sweep` | PASS | 200/200 `corpus/real` STLs attempted, 0 timeouts/errors; histogram identical to baseline: **checked 111 · clean 77 · repaired 11 · partially_repaired 1**; 0 zero-remaining-non-watertight; `kernel_valid=true` 200/200 |
| `harness` | PASS | **70/70 cases, 492/492 checks, 0 failed, 0 skipped** (240.11 s) — the R1 491 checks plus `f14_dragon_status_thin_wall_digits`; `df8_11_result_line_exact=true`, `n1_case_check_present_passed=true`, `n1_thin_wall_digits_status_dialog_cli=true`; all 7 fixture-generated cases green |
| `checks` | PASS | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX 96 files / 0 missing ✓, docs **27/27** ✓, `cargo test --workspace` ✓ (**273 passed / 0 failed / 0 ignored** across 57 binaries, `r2/logs/test.log` — includes both new `engine::thin_wall_format_tests`), static audit ✓ (150.28 s) |

**N1 evidence — identical thin-wall digits on status bar, dialog Result and CLI Result line** (`r2/harness/cases/ui_fix14_dragon_repair.json`, `r2/gate.json`):

| Surface | Observed at `552ec76` |
|---|---|
| Status bar at repair completion (behind the report modal — the line N1 reported; `data.status`) | `Repaired "dragon_head_1" — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (R1 at `64be05d`: `… — thinnest 0 mm < 0.8 mm.`, `after/harness/cases/ui_fix14_dragon_repair.json`) |
| Status bar after closing the report dialog (`Close`) (`data.status_after_close`) | `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| Dialog Result (`data.report.result`) | `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |
| CLI stdout Result line (`gate.steps.dragon_repair.result_line` / `dragon_normal_direct.out`) | `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` |

Extracted suffix on all three surfaces: ` Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (`n1_thin_suffix == n1_cli_thin_suffix == n1_status_thin_suffix`); no `thinnest 0 mm`; complete dialog Result and CLI Result line are byte-identical (`df8_11_result_line_exact=true`); `Close` dismissed the dialog (`dialog_after_close=true`).

**DoD re-confirm on a clean host (load ~2.2; `r2/dragon_normal_timing.txt`):** two direct `target/release/fettle repair dragon_head_1.stl --json … -o …` runs — run1 **exit 0, wall 3.2206 s**, run2 **exit 0, wall 3.2217 s** (≤ 6 s DoD #1 target); outputs byte-identical (`b972c440…`, `cmp` equal, also identical to the R1 output — the fix changes status text only, not geometry); `verdict=repaired`, `status=repaired`, `watertight=true`, `kernel_valid=true` `NoError (volume 352046.595020)`, `issues_found=4 / issues_fixed=4 / issues_remaining=0`, post diagnostics all 0 (boundary / non-manifold edges / non-manifold vertices / inconsistent / duplicate / inverted), stdout Result line quoted above (`r2/dragon_normal_direct.json`, `r2/dragon_normal_direct.out`).

**Phase 3.7 gate re-run — `phase3_fix7_gate.py --out tools/verify/results/phase3-fix8/r2/fix7_gate` → GATE PASS 7/7** (`r2/fix7_gate/gate.json`, `r2/logs/fix7_gate_run.log`): `deep_owner` PASS (exit 0, wall 21.18 s, `deep={rounds: 2, elapsed_s: 13.599}`, 7/7/0, 1,600,010 tris, volume 4378.05147, sha256 `b4a92c1e…` same as R1, re-diagnose `checked` watertight 0 remaining `kernel_valid=true`); `deep_owner_repeat` PASS (exit 0, wall 19.564 s); `deep_max_time_1` PASS (known F-5 target note: wall 4.371 s > 2 s, rounds 0, honest could-not-repair); `sigint_cancel` PASS (rc −2, post-signal 0.002 s, no JSON/output); `matrix` PASS (32 success / 4 honest_fail / 5 n_a, no classification drift); `owner_ops` PASS (same F-3/F-4 notes as R1: simplify `inverted_shells 3`, hollow cavity `inverted_shells 1`); `checks` PASS (fmt, clippy, layers, license, SPDX 96/0, docs 27/27, workspace tests 273 passed, static audit 123.65 s).

**Verdict: PASS (R2).** Tests, gates and harness are green at `552ec76`; status bar, dialog Result and CLI Result line show identical thin-wall digits `0.01 mm < 0.8 mm`; no new finding. **N1 closed**; open findings 0 P0 / 0 P1 / 0 P2.

---

## 5. Traceability (PLAN DoD → verification)

| PLAN DoD / ruling | Cases | Result |
|---|---|---|
| DoD #1 dragon normal repair exit 0, repaired, watertight, kernel_valid, 0 remaining, ≤ 6 s target | V-F8-1 `gate:dragon_repair`; clean rerun timing 3.209/3.265 s | PASS (4.825 s in 09:29 gate run; 12.211 s in 10:04 gate run during transient host load; clean rerun 3.209 s) |
| DoD #2 partial/unrepaired/error dialog with working deep offer, sync + async, error path | V-F8-4 `ui_fix14_repair_dialog_states` 21/21; V-F8-5/6/7 `ui_fix14_dragon_repair` 5/5, `ui_fix14_recovery_deep` 4/4, `ui_fix13_cancel_repair` 23/23 | PASS |
| DoD #3 never `0 remaining` with non-watertight/kernel-rejected | V-F8-3 dragon CLI + matrix (open squares) + owlbear + 200-file corpus sweep | PASS (0 occurrences; predicate unit tests in `crates/scene/tests/repair_meta.rs`) |
| DoD #4 fmt/clippy/tests/license/layers/docs 27/27/gate/harness 0 skipped/corpus no regression | `gate:checks`, `gate:harness` (70/70, 491/491), `gate:corpus_sweep`, `after/fix7_gate` (§4.7) | PASS |
| D-F8-4 general fix, no file special-casing | hostile scan of `git diff 362807b..64be05d -- crates` (0 file/name/hash hits) + `gate:corpus_sweep` | PASS |
| D-F8-5 harness fully runnable 0 skipped | 7 formerly fixture-absent cases generated in-process; 70/70 cases | PASS |
| D-F8-6 fresh input / every gating branch | dragon (fresh) + corpus 200 + state matrix (clean / partial / error sync / error async / busy) | PASS |
| D-F8-8 kernel arm / D-F8-10 UX copy / D-F8-11 one result line | `gate:harness df8_11_result_line_converged=true`; error dialog no Before/After; offer predicate unit tests; error/partial copies match UX_DELTA | PASS |
| No regression: owlbear + corpus | V-F8-10 `gate:owlbear`, `gate:corpus_sweep`, `after/fix7_gate` | PASS (normal owlbear identical honest partial; deep repaired strict; corpus histograms identical) |

---

## 6. Findings

### Baseline findings — all closed by the verified commits

| ID | Sev | Symptom (measured at `362807b`) | Repro / evidence | Status |
|---|---|---|---|---|
| **F8-1** | P1 | Dragon normal repair exit 1, `partially_repaired`, 4/4/**0** remaining, `watertight=false`, kernel rejected, `post.inconsistent_edges=6` (pre 0) | `baseline/repair.json` + `baseline/new_cases/ui_fix14_dragon_repair.json` | **CLOSED** at `bbe66b8`; `gate:dragon_repair` PASS; negative self-test FAILs the same gate on baseline |
| **F8-2** | P1 | D-F8-1: report dialog on partial/0-remaining residue hid `Try deep repair (slower)` (`deep_offer=false`; only `Close`) — the owner's "deep repair buttons are gone" | `baseline/new_cases/ui_fix14_dragon_repair.json` (FAIL `deep_offer_rule`), `ui_fix14_repair_dialog_states` (FAIL partial offer) | **CLOSED** at `b45440c`; matrix 21/21, dragon in-app repaired/no-offer, recovery 4/4 |
| **F8-3** | P1 | D-F8-2: repair `Err` dead-ended on sync and async (`Unknown object "…".` status only, no dialog, no offer) | `baseline/new_cases/ui_fix14_repair_dialog_states.json` (both error blocks FAIL) | **CLOSED** at `b45440c`; sync+async dialog, sentence item, result line, empty Before/After, offer enabled, deep retry re-renders honestly |
| **F8-4** | P1 | D-F8-3: `0 remaining` alongside `NOT watertight` (dragon + `f14_open_squares`) | `baseline/repair.out`, baseline states case | **CLOSED** at `bbe66b8`/`64be05d`; open squares now `1 remaining (flipped faces)`; no zero-remaining non-watertight in dragon/owlbear/corpus |
| **F8-5** | P2 | D-F8-5: 7/67 harness cases fixture-absent at baseline (3 known F-8 + 4 `complex_*` whose scratch corpus was pruned) | `baseline/harness/summary.json` | **CLOSED**; generated in-process fixtures; 70/70 tests, 0 skipped |

### Tester tooling notes (self-found, closed; not app defects)

| ID | Sev | Note | Status |
|---|---|---|---|
| **T-1** | P3 | `phase3_fix8_gate.py` initially looked up `f7_complex_*_fixture_present` (no such check; the case has `_fixture_imported`) → first post-fix gate run failed only that tool check while the harness itself was 70/70, 491/491 | fixed in `56486b9`; gate4 PASS |
| **T-2** | P3 | First post-fix gate `checks` step hit the 1800 s `cargo test` timeout under host load-avg ~160 while 12 parallel rust-lld link jobs thrashed 15 GB swap; orphaned build processes were cleaned and `cargo test --workspace` was pre-warmed with `CARGO_BUILD_JOBS=2` (271 passed / 0 failed / 0 ignored, `after/logs/workspace_test_j2.log`); gate4 `checks` then PASSed in 122.43 s | environment-only; closed |

### Open findings

**None (0 P0, 0 P1, 0 P2).** The one UX R2 P2 note, **N1** (status-bar thin-wall rounding `0 mm` vs dialog/CLI `0.01 mm`; `docs/phase3-fix8/UX_R2_REVIEW.md`), is **CLOSED** at `552ec76` — verified in §4.8 (status bar at completion and after `Close`, dialog Result and CLI Result line all read `thinnest 0.01 mm < 0.8 mm`). Observations (P3/informational, no action required):
- **O-1 (Q2 premise):** at `64be05d` the recovery fixture `f14_recovery.stl` still needs deep repair (normal repair = partial, 1 remaining open hole, offer present); no fixture swap was required.
- **O-2:** owlbear `--deep` now converges in 2 rounds (fix7 R3: 3) and its output sha differs from R3 (`b4a92c1e…` vs `80fcf813…`); tri count (1,600,010), volume (4378.05147), strictness and `repaired` are unchanged — expected consequence of restoring winding earlier.
- **O-3:** dragon normal/deep output sha `b972c440…` differs from the baseline `--deep` output sha `2b541efe…`; `check_mesh` field set and volume are identical (fill patch winding/order changed).
- **O-4:** `corpus/real` has 201 entries = 200 STL + `manifest.json` (the brief's "201 STLs" is 200 STLs + manifest); sweep covered all 200 STLs.
- **O-5:** host load varies wildly (load-avg 1.6 → 160 during this verification); timing-based targets are recorded with the load context (dragon clean rerun 3.209/3.265 s ≤ 6 s; gate4 12.211 s during a transient load tail).

---

## 7. Evidence index

| Path | Contents |
|---|---|
| `baseline/manifest.json` | machine-readable baseline summary (pin, binaries, dragon CLI, corpus sweep, old harness inventory, new-case baseline results) |
| `baseline/repair.{json,out,err,time}`, `baseline/deep.{json,out,err,time}`, `baseline/deep_check_mesh.json` | dragon CLI baseline (`362807b`): exit 1 6.263 s / exit 0 12.223 s, strict deep output |
| `baseline/harness/{summary.json,cases/*}` | 67-case old harness inventory at baseline: 60 pass, 7 fixture-absent, 434/441 checks; `ui_fix13_cancel_repair` 23/23 |
| `baseline/new_cases/*.json` | baseline runs of the new/fixed harness cases (states 6/21 FAIL, recovery 4/4 PASS, dragon 3/5 FAIL, 7 F-8 replacements PASS) |
| `baseline/corpus_sweep.json` + `.log` | 200-file baseline sweep (checked 111/clean 77/repaired 11/partial 1; 0 timeouts/errors) |
| `baseline/gate_negative_selftest.json` | fix8 gate run against baseline CLI: FAIL dragon_repair on the reported bug, other steps PASS |
| `after/gate.json` + `after/logs/gate_run.log` | final full fix8 gate at HEAD `56486b9` (code `64be05d`): **PASS 6/6**, all step checks, timings, CLI/dialog result-line convergence |
| `after/dragon_normal_timing.txt`, `after/dragon_normal_direct.{json,out}`, `after/dragon_{repair,deep}.json`, `after/owlbear_{repair,deep}.json`, `after/corpus_sweep.json` | after-fix CLI outputs (clean-host 3.209/3.265 s byte-identical runs; corpus after sweep) |
| `after/harness/{summary.json,cases/*}` | full 70-case harness after fix: 70/70 cases, 491/491 checks, 0 skipped; includes `ui_fix14_*` and `ui_fix13_cancel_repair` evidence |
| `after/logs/{binaries.sha256,release_build.log,harness_build.log,workspace_test_j2.log,fmt,clippy,layers,license,spdx,docs,test,static_audit}` | binary pins, build logs, repo checks logs |
| `after/fix7_gate/` + `after/logs/fix7_gate_run.log` | existing phase3_fix7_gate.py re-run at the same tree (§4.7) |
| `r2/gate.json` + `r2/logs/gate_run.log` | R2 gate at code `552ec76` (HEAD `2489d29`): **PASS 6/6**, N1 checks |
| `r2/harness/{summary.json,cases/*}` | R2 full 70-case harness: 70/70 cases, 492/492 checks; `ui_fix14_dragon_repair.json` carries `status`, `status_after_close`, dialog Result and the `f14_dragon_status_thin_wall_digits` check |
| `r2/logs/{build.log,binaries.sha256,fmt,clippy,layers,license,spdx,docs,test,static_audit,check_docs.json,check_spdx.json,check_docs_post_edit.json}` | R2 binary pins/build logs and repo checks (test.log: 273 passed / 0 failed / 0 ignored, 57 binaries) |
| `r2/{dragon_repair,dragon_deep,owlbear_repair,owlbear_deep,corpus_sweep}.json`, `r2/dragon_normal_direct.{json,out}`, `r2/dragon_normal_timing.txt` | R2 CLI outputs: dragon 2.949 s / 3.2206 s / 3.2217 s; owlbear normal+deep; corpus sweep 200/200 |
| `r2/fix7_gate/` + `r2/logs/fix7_gate_run.log` | R2 re-run of `phase3_fix7_gate.py` at the same tree (§4.8) |
| `tools/verify/phase3_fix8_gate.py`, `tools/verify/phase3_fix8_corpus_sweep.py` | tester gate + sweep tooling (committed) |
| `tools/verify/ui_harness/src/{fix14,fix13,fix3,fix6,fix7,lib,scenarios}.rs` | acceptance harness code (committed) |
