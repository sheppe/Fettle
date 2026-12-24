# Phase 3.8 (phase3-fix7) — R3 independent re-verification findings

**Owner:** @application-tester (DR-T5) · **Round:** R3 (re-verify the R2-F1/F-0 fix) · **Date:** 2026-12-24
**Tree verified:** HEAD `2bf3ad54c9b53b7e1a21c18e9f8989bd34ddb181` (docs-only `docs/phase3-fix7/TEAM_LOG.md` after the fix commit; `git diff c0cdb1f..HEAD` = TEAM_LOG only)
**Fix under test:** `c0cdb1fdd13b8851a310badfac3e1979d5020e69` — `fix(app): keep busy card layer above the report modal every frame (R2-F1/F-0)`; `git diff --stat cc56fdd..HEAD -- crates/` = `crates/app/src/lib.rs | 89 +++++++++ 1 deletion` (only `show_busy_card_layer` + one new unit test). No `crates/repair`, `crates/scene`, `crates/cli` changes since `cc56fdd` (R2's code).
**Binaries (release, rebuilt/verified at this tree):** `target/release/fettle` sha256 `60abee58e63f473d54e3bb1b43c31bcdd854febeeff28695aaa38a128208a91a` (unchanged from R2 — `crates/cli` untouched) · `target/release/fettle-app` sha256 `efaf3bb7930a678f5994dcdb2d642c21a67106571538fd2f191012aa12e575a4` (rebuilt with the fix; was `6a25fa58…`) · `tools/verify/ui_harness/target/release/fettle-ui-harness` sha256 `792ad7f6fbf0a5d46f50ec43064f1f02843f31b2553772ca38c1c408842ccbe1` (recompiled `fettle-app` + harness from source, `logs/harness_build.log`; hash is not rebuild-stable as noted in R2)
**Owner file (scratch copy, never committed):** `~/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df` (unchanged)
**Evidence root:** `tools/verify/results/phase3-fix7/round3/` (`gate.json`, `deep.json`, `deep2.json`, `rediagnose.json`, `deep_max_time_1.json`, `matrix.json`, `manifest.json`, `logs/`, `harness/summary.json` + `harness/cases/*.json`, `logs/quick_*.json` = standalone confirmation run)

**VERDICT: PASS — F-0 / R2-F1 is CLOSED. 0 open P0/P1.**
The canonical owner flow now cancels: the busy card is raised above the report modal every frame while busy (`ctx.move_to_top` on the card layer in `show_busy_card_layer`), and the R2 reproduction — `f13_canonical_busy_card_above_dialog_cancel_clickable`, press+release of `Try deep repair (slower)` in one frame, pointer click at `Cancel operation` — now **PASSES**: click latency **1.71 ms**, worker stop **0.02 ms**, status exact `Cancelled. Scene unchanged.`, report dialog unchanged with retry re-enabled, 1.53 s stale window inert. Gate: **PASS 7/7**. Harness: **64/67 cases, 450/453 checks** (`ui_fix13_cancel_repair` **23/23**; the only 3 failing cases are the pre-existing fixture-absent F-8 cases, unchanged). All other R2 verdicts (V-T2.1–V-T2.8, V-T3.1–V-T3.11, V-R1–V-R8, findings F-1–F-8) stand unchanged.

---

## 1. Tree, build and binaries

| Item | Value |
|---|---|
| `git rev-parse HEAD` | `2bf3ad54c9b53b7e1a21c18e9f8989bd34ddb181` (`logs/head.txt`, `logs/log_at_start.txt`) |
| Code under test | `c0cdb1f` (only `crates/app/src/lib.rs`, +88/−1) on top of R2's `cc56fdd`; `git diff --stat cc56fdd..HEAD -- crates/` = `crates/app/src/lib.rs | 89 +-` (`logs/crates_diff_vs_r2.txt`) |
| `git status --short` at start (15:44) | `?? app-r3-ux.log` (201 B MESA-EGL warning log from the UX reviewer's real-window run on `:20`, mtime 15:46, **not** mine and not committed) + `?? tools/verify/results/phase3-fix7/round3/` (`logs/git_status_at_start.txt`) |
| Release build | `cargo build --release -p fettle-cli -p fettle-app` → exit 0, up to date at HEAD (0.26 s; `fettle-app` sha changed from R2 → binary contains the fix) (`logs/release_build.log`) |
| Harness build | `cargo build --release --manifest-path tools/verify/ui_harness/Cargo.toml` → exit 0, 13.58 s; log shows `Compiling fettle-app v0.2.0 (…/crates/app)` then `Compiling fettle-ui-harness` (rebuilt against the fixed app) (`logs/harness_build.log`) |
| Binary sha256 | `logs/binaries.sha256` (values in header) |
| Owner sha256 | `36a599da…`, 79,993,634 B, unchanged (`logs/owner.sha256`) |

---

## 2. The R3 change — hostile code review of `c0cdb1f`

`git show c0cdb1f -- crates/app/src/lib.rs`:

1. `show_busy_card_layer` (`crates/app/src/lib.rs:6475–6487`): `let card_id = egui::Id::unique("fettle_busy_progress_card"); egui::Area::new(card_id).order(Foreground)…show(ctx, …); ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, card_id));` — called after the `Area::show` on **every frame while busy** (the function is only entered from the busy-card render path, which runs for every busy state — Repair, DeepRepair, Import, and the non-cancellable ops that show `Cancel unavailable`).
2. New unit test `phase38_cancel_tests::busy_card_layer_is_above_modal_in_every_creation_order`: builds a busy app (fake worker) + `Dialog::About` in **both** creation orders (card-first: busy frame → dialog → 3 frames; dialog-first: dialog → busy → 3 frames), then asserts `card_layer` index > `modal_layer` index in `ctx.memory(|m| m.layer_ids())`. Passes in `cargo test --workspace` (line `test phase38_cancel_tests::busy_card_layer_is_above_modal_in_every_creation_order ... ok`, `logs/test.log`). Without the `move_to_top` call the card-first ordering must put the modal after the card, so the test is a real regression guard for F-0.
3. Hostile scan of the 88 added lines (`git show c0cdb1f | grep '^+'`): no `owlbear`, `1599871`, `sha256`, `file_name`/`filename`, `env::var`, `include_bytes`/`include_str`, `unsafe`, `rand::`, path or `.stl` reference — no special-casing, no new dependency, no behaviour change outside layer ordering. No `crates/repair|scene|cli` changes.
4. Interaction check: the card remains `Order::Foreground` with `interactable(true)`; the modal backdrop still handles clicks elsewhere on the modal (dialog checks `ui_fix_t8_dialogs` 6/6, `ui_fix_dialog_shell` 3/3 keep passing); the only layers affected are the busy card vs. any modal open while a busy op runs — which is the accepted D-DR-1/2 requirement (card visible and clickable above the report modal).

No new defects introduced by the fix found in review; no test-suite regressions (see §4 V-R7: 258 passed, +1 over R2's 257 = the new unit test).

---

## 3. F-0 closure — the canonical-ordering check, before vs after

Check: `f13_canonical_busy_card_above_dialog_cancel_clickable` in `ui_fix13_cancel_repair` (`f13_canonical_ordering` stage; `tools/verify/ui_harness/src/fix13.rs`, unchanged since R2). Flow: fresh harness opened from a generated `.fettle` project (no Import dialog at startup) → `Modify ▸ Repair` to completion (card layer first shown) → report dialog opens afterwards → `Try deep repair (slower)` clicked with press+release **in one frame** → pointer click at `Cancel operation`'s rect.

| Measure | R2 @ `cc56fdd` (`79c9e6c`) | R3 @ `c0cdb1f` (`2bf3ad5`) full harness | R3 standalone confirm run |
|---|---|---|---|
| Check | **FAIL** | **PASS** | **PASS** |
| First busy label | `Deep repairing… 1/5 rounds · 0.0 s` | `Deep repairing… 1/5 rounds · 0.0 s` | `Deep repairing… 1/5 rounds · 0.0 s` |
| Card in AccessKit (`card_label_seen`) | true | true | true |
| `Cancel operation` | Button 112 × 32, rect `[684.5, 92.0, 796.5, 124.0]`, enabled | same (Button 112 × 32, enabled) | same |
| `Cancel unavailable` seen | false | false | false |
| Retry `Try deep repair (slower)` during run | disabled | disabled | disabled |
| `cancelled_within_1s` | **false** | **true** | **true** |
| Click → busy cleared latency | — (no cancel) | **1.71 ms** | 2.76 ms |
| Worker stop (`/proc/self/task` → 1) | — | **0.02 ms** | 61.07 ms |
| Status after click | unchanged (run continued 23.9 s → completed) | **`Cancelled. Scene unchanged.`** | `Cancelled. Scene unchanged.` |
| `busy_after` / `cancel_button_gone` | true / false | **false / true** | false / true |
| Dialog after | — (ran to completion) | `RepairReport` unchanged; retry re-enabled | same |
| Digest / tris / undo unchanged | — | true / true / true | true / true / true |
| Stale window | — | 36 steps, 1.53 s inert | 35 steps, 1.52 s inert |

Evidence: `harness/cases/ui_fix13_cancel_repair.json` (R3) vs `../round2/harness/cases/ui_fix13_cancel_repair.json` (R2); `logs/quick_ui_fix13_cancel_repair.json`, `logs/quick_summary.json` (first-pass standalone run, `--only ui_fix13_cancel_repair`, 23/23 in 144.77 s, completed 15:48 before the gate started); `manifest.json: harness.ui_fix13_cancel_repair.canonical_ordering_check`.

V-T3.7 and V-T3.8 are now **PASS in the canonical owner flow** (as well as in the dialog-first flow); V-T3.9 (Close-then-cancel) still PASS (`close_cycle`: dialog closed, card visible, still busy → cancel works); V-T2.8 still PASS.

---

## 4. Gate — `GATE PASS` 7/7 (`logs/gate_run.log`, `gate.json`)

Command: `python3 tools/verify/phase3_fix7_gate.py --out tools/verify/results/phase3-fix7/round3` (15:49:20 → 16:05:27, 16 min 7 s; recorded `head 2bf3ad5`, `fettle_sha256 60abee58…`, `passed: true`).

| Step | Result | Wall | Measured (R3) | vs R2 |
|---|---|---|---|---|
| `deep_owner` | PASS | 87.8 s step (cmd wall **31.266 s**) | exit 0, `deep = {rounds 3, watertight true, elapsed_s 22.942}`, verdict `repaired`, issues_remaining 0, 1,600,010 tris, volume 4378.0515; stdout `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`; STL sha256 `80fcf813e61d8d48dd7029ea1a20b784df254ec9adcc225402a7b5e1e4fa5598`; check_mesh: watertight, boundary/nm edges/nm verts/degenerate/orientation/duplicate/inverted/loose all **0**, 4 components; re-diagnose `checked`, watertight, issues_remaining 0, kernel_valid true | **byte-identical STL sha**; 3 rounds both; faster (host load) |
| `deep_owner_repeat` | PASS | 75.61 s (cmd wall 28.693 s) | byte-identical output (`80fcf813…` both), same report digest, same check_mesh fields | unchanged |
| `deep_max_time_1` | PASS (target missed, F-5) | 48.83 s (cmd wall **4.069 s** ≤ 5.0; target ≤ 2.0 missed) | exit 1, `deep = {rounds 0, watertight false, elapsed_s 1.003}` for a 1.0 s budget (+0.3 %), verdict `could_not_repair`, honest 0-round report, budget named in stdout (`zero_round_report_honest`, `budget_stop_named`, `honesty_reported_eq_independent`, `not_timeout` all true) | unchanged (wall 4.948 → 4.069; F-5 stands) |
| `sigint_cancel` | PASS (shape B) | 2.01 s | returncode −2 (shell exit 130), `post_signal_s 0.006`, no JSON, no output STL | unchanged (F-7) |
| `matrix` | PASS | 91.19 s | 41 cells: **32 success / 4 honest_fail / 5 n_a**; `diffs []`; honest_fail set identical to reference; 9 skipped as expected; no timeout/error | unchanged |
| `owner_ops` | PASS | 453.77 s | all 7 ops exit 0: simplify 799,244 tris (`inverted_shells 3`, F-3), hollow 3,200,020 (`inverted_shells 1` = cavity, F-4), settle 1,600,010 strict, cut 613,558 strict, emboss "F" face `bottom` 1,600,204 strict, repair `checked` issues_remaining 0, deep_repair `checked` issues_remaining 0 (`deep = {rounds 1, watertight true, elapsed_s 3.316}`) | unchanged (same two recorded non-strict exceptions) |
| `checks` | PASS | 207.75 s | fmt ✓ · clippy `-D warnings` ✓ · layers ✓ · license ✓ · SPDX **93 files, 0 missing** · docs **27/27** · `cargo test --workspace` **258 passed, 0 failed, 0 ignored** (R2: 257; +1 = new `busy_card_layer_is_above_modal_in_every_creation_order`) · static audit PASS (12 mutation hits / 3 geometry hits all ALLOWED, **0 violations**) | all green; tests 257 → 258 |

Verdicts: V-R1–V-R8 PASS, V-T2.1–V-T2.8 PASS, V-T3.1/V-T3.2 PASS (shape B; F-5/F-7 notes stand).

---

## 5. Harness — 64/67 cases, 450/453 checks (`harness/summary.json`, `logs/harness_run.log`)

Command: `source …/fettle-deep-repair/desk.sh && python3 tools/verify/phase3_fix7_harness_run.py --out tools/verify/results/phase3-fix7/round3/harness` (started 16:05:40; 267.5 s case wall total; `harness_exit=1` because of the 3 fixture-absent cases).

- **`ui_fix13_cancel_repair`: 23/23 PASS, 149.99 s** (R2: 22/23, 233.78 s — the 1 failing check was `f13_canonical_busy_card_above_dialog_cancel_clickable`). All 23 checks green, including both canonical-ordering checks; §3 has the canonical numbers.
- Other 63 runnable cases: **all PASS** — incl. `render_correctness_regression` 6/6, `render_baseline` 5/5, `stress` 11/11, `async_boolean` 14/14, `async_simplify` 8/8, `simplify_cancel` 5/5, `deep_repair_offer` 3/3, `ui_fix_t8_dialogs` 6/6, `ui_fix_busy_card` 3/3, `ui_fix_r5_2_shortcuts` 4/4, `ui_fix_p2_polish` 4/4, `ui_fix_dialog_shell` 3/3 (pinned copy and `Cancel unavailable` cases unchanged).
- 3 failures = the pre-existing **F-8** fixture-absent cases, unchanged: `owlbear_drag_smoke` (`f3_owlbear_fixture_present`), `owlbear_simplify_async` (`f6_owl_fixture_present`), `simplify_guard_checks` (`f6_guard_raw_owl_present`) — each fails its file-existence precheck before any app code runs; not a code failure, not new.

`ui_fix13_cancel_repair` measurement roll-up (full run, all green — R2 values in parentheses where useful):

| Check group | Measured R3 |
|---|---|
| Import cancel (a) | latency 1.36 ms, worker stop 210.29 ms, status `Cancelled. Scene unchanged.`, 1.50 s / 277 steps inert, 0 objects, digest/tris/undo unchanged, re-import to completion OK |
| Repair busy card | `Repairing… 0.0–0.3 s`, `Cancel operation` Button 112 × 32 enabled, rect `[684.5, 146.0, 796.5, 178.0]`, `cancel_unavailable_seen false`, threads idle 1 / busy max 2 |
| Repair cancel | latency 1.12 ms, worker stop 124.94 ms, 6.05 s / 54 steps inert, dialog None |
| Repair→report bridge + repeat | report dialog `After: 1,600,004 tris, not watertight, volume 4,378.1 mm³`, `Result: Could not repair — 7 found, 6 fixed, 1 remaining. Mesh is NOT watertight.`, deep offer present; repeat start healthy |
| Deep busy card | `Deep repairing… 1/5 rounds · 0.0–0.4 s`, no `%`, bar fill 0.0 = (round−1)/5 for all 124 samples, retry disabled, card label in tree |
| Deep cancel | latency 2.20 ms, worker stop 0.02 ms, 6.03 s / 141 steps inert, dialog `RepairReport` unaffected, retry re-enabled, deep_offer true |
| Close-then-cancel + repair again | dialog closes only, card stays, cancel works, `Modify ▸ Repair` re-offers deep |
| Final in-app deep repair | 30.68 s wall → `After: 1,600,010 tris, watertight, volume 4,378.1 mm³`, `Result: Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`, `deep_offer false`, undo +1, digest changed; saved STL strict (check_mesh: watertight, all zero counts, volume 4378.0515, 4 shells, 1,600,010 tris) |
| Canonical ordering (F-0 repro) | PASS — §3 |

---

## 6. R2 findings status — open P0/P1 count: **0**

| Finding | Sev | R2 status | R3 status |
|---|---|---|---|
| **F-0 / R2-F1** busy card under report dialog in canonical flow (V-T3.7/V-T3.8 FAIL) | P1 | OPEN | **CLOSED** — fixed at `c0cdb1f`, verified §3 (canonical check PASS; `ui_fix13_cancel_repair` 23/23) |
| F-1 gate max-time target/rounds alignment | P3 | fixed (tester tooling) | closed; gate PASS with target recorded (`4.069 s` vs target 2.0, limit 5.0) |
| F-2 static-audit `#[cfg(test)]`/comment false positives | P3 | fixed (tester tooling) | closed; audit PASS (0 violations) on current tree |
| F-3 simplify leaves 3 micro-shells inside-out | P3 | open (pre-existing, out of scope) | unchanged (owner_ops simplify `inverted_shells 3`; baseline-identical) |
| F-4 hollow inverted shell = cavity | P3 | recorded (amendment §3) | unchanged (`inverted_shells 1`, cavity exception) |
| F-5 `--max-time 1` wall I/O-dominated | P3 | open (note) | unchanged (wall 4.069 s; `deep.elapsed_s 1.003`) |
| F-6 `deep.stopped` not in JSON | P3 | open (note) | unchanged |
| F-7 CLI SIGINT shape B | P3 | accepted (shape B) | unchanged (shape B, 0.006 s) |
| F-8 3 harness cases fixture-absent | P3 | open (test infra, pre-existing) | unchanged (same 3, same check names) |

No new findings. No new P2/P3 observations in R3.

---

## 7. Notes

- **Clean tree for the code under test:** `git status` at start showed only the round3 output dir plus `app-r3-ux.log` — a 201-byte MESA-EGL warning file written at 15:46 by the UX reviewer's real-window run on `:20`. It is not part of the code under test and was left untracked/uncommitted; this commit adds only `tools/verify/results/phase3-fix7/round3/**`, `tools/verify/results/phase3-fix7/round2/FINDINGS.md` (addendum) and `docs/phase3-fix7/VERIFICATION.md`.
- **Harness binary hash is not rebuild-stable** (`792ad7f6…` now vs `a92a916c…` in R2 for the old source; R2 already documented a rebuild of identical source producing a different hash). Provenance for this round: `logs/harness_build.log` shows `Compiling fettle-app` (path dep at `c0cdb1f`) immediately before `Compiling fettle-ui-harness`; the canonical check that failed at `cc56fdd` passes with this binary; the standalone confirm run and the full-suite run agree (23/23 both).
- **Host load:** deep_owner wall 31.27 s (R2 35.97 s), deep step 22.94 s (R2 26.30 s), harness total 267.5 s (R2 377.9 s), max_time_1 wall 4.069 s (R2 4.948 s) — host quieter; all deterministic outputs (STL sha256, report digest, check_mesh fields, matrix classification) unchanged.
- Docs `check_docs` re-run after this file + the VERIFICATION §11 update: **PASS 27/27** (`logs/check_docs_post_edit.json`; the gate's own run is `logs/check_docs.json`).

---

## 8. Evidence index

| Path | Contents |
|---|---|
| `round3/gate.json` + `logs/gate_run.log` | full gate run at `2bf3ad5`: head, fettle sha, owner sha, git status at start, 7 steps, `passed: true` |
| `round3/manifest.json` | machine-readable R3 summary: HEAD, fix commit, binaries sha256, owner sha, gate/harness numbers, canonical check detail, quick first run |
| `round3/deep.json`, `deep2.json`, `rediagnose.json`, `deep_max_time_1.json`, `matrix.json` | per-step gate reports |
| `round3/logs/` | `head.txt`, `git_status_at_start.txt`, `log_at_start.txt`, `crates_diff_vs_r2.txt`, `docs_diff_after_fix.txt`, `owner.sha256`, `release_build.log`, `harness_build.log`, `binaries.sha256`, `fmt/clippy/layers/license/spdx/docs/test/static_audit` logs, `check_docs.json`, `check_spdx.json`, `static_audit.json`, `matrix_corpus.log`, `gate_run.log`, `harness_run.log`, `quick_ui_fix13_cancel_repair.json`, `quick_summary.json` |
| `round3/harness/summary.json`, `harness/cases/*.json` | all 67 cases (64 pass; 3 fixture-absent F-8; `ui_fix13_cancel_repair` 23/23 with canonical check PASS + `data`) |
| `../round2/harness/cases/ui_fix13_cancel_repair.json` | R2 failing canonical check (before), 22/23 |
| `~/.hermes/cache/scratch/fettle-deep-repair/r3_quick/` | standalone early run of `ui_fix13_cancel_repair` (scratch; committed copy in `round3/logs/quick_*`) |
| `~/.hermes/cache/scratch/fettle-p38-gate/`, `~/.hermes/cache/scratch/fettle-p38-harness/` | large gate/harness outputs (STLs, projects) — scratch only, never committed |

Not performed: another real-window walk-through on `DISPLAY=:20` (UX re-review owns checks 67/68/71/72 there; my evidence is the widget-level harness).
