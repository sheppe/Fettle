# Phase 3.8 (phase3-fix7) — STATUS (close-out)

**Owner report (2026-12-24):** "The deep repair option fails on the attached file. Is it due to an arbitrary timeout on deep repairs? I want this application to be able to repair anything, but definitely make the cancel option available and clear for the user (which it currently isn't)."
**Owner file:** `Owlbear_Cub_01_32mm.stl` — 79,993,634 B, 1,599,871 tris, sha256 `36a599da…13df` (scratch copy `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl`, never committed).
**Verdict:** **PASS — 0 open P0/P1.** Tester R3 (`7eaa947`) + UX R3 (`14a4580`) both PASS on code `c0cdb1f`.

## Answer to the owner's question

**No — it was not a timeout.** At `50f53db` deep repair used 4 of 5 rounds and 80 s of the 600 s budget and stopped on the *no-progress* condition at an exact fixed point of the pass set:
- 15 duplicate faces = 15 opposite-winding 2-face zero-volume shells: dedupe kept one face and hole fill recreated the opposite-winding twin every round (2-cycle);
- 3 non-manifold edges = degree-4 winding-balanced pinched edges: the face-pair deletion + hole fill restored them every round (the proper fan-split already existed in `pinch.rs`, used only by simplify);
- 5 inside-out shells = the same 15 micro-shells (signed volume ±1e-17 mm³).
The cancel gap was real: `BusyKind::Repair`/`DeepRepair` were in neither `cancellable()` nor `shows_cancel_unavailable()` (no control at all), and the repair/deep loop had no cancel token; the time budget was only checked between rounds.

## Outcome

| Ticket | Owner | Verdict | Commit / evidence |
|---|---|---|---|
| DR-T1 root cause + fix/cancel design | @researcher | DONE | `6e9bdb0` `RESEARCH.md` |
| DR-T2 repair completeness | @software-engineer | **PASS** (all DR-T2 checks) | `d3426c6`; tester `7eaa947` §2 |
| DR-T3 cancellation (engine + app) | @software-engineer | **PASS** after R3 fix | `cc56fdd`, `c0cdb1f`; tester R3, UX R3 |
| DR-T4 UX contract + reviews | @ux-designer | **PASS** at R3 | `4d8b999`, `7969f23`, `14a4580`; `ux.md` §16 |
| DR-T5 independent verification | @application-tester | **PASS** at R3 | `db22833`…`7eaa947`; `round3/FINDINGS.md`, `VERIFICATION.md` §11 |
| Close-out docs | @technical-writer | see TEAM_LOG R3 | `docs/user-guide.md`, `CHANGELOG.md` |

## Numbers (before → after, owner file)

| Measure | `50f53db` | `c0cdb1f` (HEAD) |
|---|---|---|
| `fettle repair --deep` | exit 1, 4 rounds, 79.99 s (`deep.elapsed_s` 147.4 s under load), watertight false: **3 NM edges, 15 dup faces, 5 inverted shells** | **exit 0, 3 rounds, ~20–26 s, `Repaired — 7 found, 7 fixed, 0 remaining. Mesh is watertight.`**, 1,600,010 tris, strict all-zero counts, vol 4378.0515; byte-identical repeat sha `80fcf813…fa5598` |
| `--deep --max-time 1` | budget overshoot 55.2 s (1 round) | `deep.elapsed_s` 1.004 s (+0.4 %), honest 0-round report, exit 1, mesh unchanged |
| Calibration matrix (41 cells) | 32 success / 4 honest fail / 5 n/a | unchanged, 0 drift |
| Repair / DeepRepair busy card | no control at all | `Cancel operation` 112×32; UI ack 1–3 ms, worker stop 0.02–125 ms (deep 1.7 ms / 0.02 ms) |
| Deep repair from the report dialog | card hidden under/behind modal (no card at all before R1) | card visible **above** the dialog, clickable; retry disabled while busy; Close keeps the job + card |
| Deep bar | `round/max` | `(round−1)/max` (completed rounds; 0 % at round 1, 19.9 % round 2, 39.5 % round 3) |
| Import busy card | blank | `Cancel operation` (worker stop 210 ms) |
| Harness | 66 cases | 67 cases: **64/67 cases, 450/453 checks**, `ui_fix13_cancel_repair` 23/23 (3 red = old scratch-pruned fixtures F-8) |
| Gates | — | fmt, clippy `-D warnings`, `cargo test --workspace`, SPDX 93/93, `xtask layers`, check_docs 27/27 |

## Round history

1. **R1** — plan (`0276b04`), researcher memo, UX contract + baseline, tester plan/baseline, engineer implementation (`d3426c6`, `cc56fdd`). First dispatch hit DeepSeek 402 because the old sessions were pinned to the old route; re-dispatched on fresh sessions using the profile config (`deepseek-v4.1-flash` / `opencode-go`). Rulings D-DR-1 (busy card above the dialog, retry disabled, Close keeps the job), D-DR-2 (bar `(round−1)/max`), D-DR-3 (Import minimum).
2. **R2** — tester `dc463b1`: DR-T2 8/8 PASS, gate PASS 7/7, harness 63/67, **FAIL — F-0 (P1)**; UX `7969f23`: checks 67/68/71/72 FAIL (same bug), 69/70 PASS. Root cause: same-`Order::Foreground` areas ordered by first-show index → card behind the report dialog in the canonical order, modal blocks clicks.
3. **R3** — fix `c0cdb1f` (`ctx.move_to_top` card layer every frame while busy + unit test), tester re-verify `7eaa947` **PASS** (64/67; f13 23/23; F-0 closed), UX re-review `14a4580` **PASS** (real-pointer owner flow on `:20`).

## Findings disposition

| Finding | Severity | Status |
|---|---|---|
| R2-F1 / F-0 busy card behind the report dialog | P1 | **CLOSED** in `c0cdb1f` |
| R2-F2 docs named a `Repair now` button in the report dialog | P2 | FIXED in `ux.md` §16 / `UX_DELTA.md` (only post-import banner has `Repair now`) |
| R2-F3 Import percent reaches 100 % while still busy | P3 | observation, not changed (parse-progress semantics) |
| F-3 simplify on deep_out leaves micro-shells inside-out | P3 | pre-existing (baseline byte-identical), follow-up |
| F-4 hollow's inverted shell is its cavity | P3 | clarified in VERIFICATION (§3 V-T2.7 amendment) |
| F-5 `--max-time 1` wall is I/O-dominated | P3 | `deep.elapsed_s` governs; optional follow-up (skip rewriting unchanged output) |
| F-6 no `deep.stopped` field in JSON | P3 | follow-up (stderr/warning names the budget stop) |
| F-7 CLI SIGINT default disposition (shape B) | P3 | acceptable per V-T3.2 |
| F-8 3 harness cases' scratch fixtures pruned | P3 | pre-existing; gate on fixture availability |
| F-1/F-2 tester tool strictness / static audit exemptions | P3 | fixed by tester during R2 |

## Deferred follow-ups (not this phase)

- Simplify/pinch micro-shell orientation (F-3), CLI budget stop output rewrite (F-5), `deep.stopped` (F-6), optional CLI Ctrl-C handler (F7), harness fixture availability (F-8), Import %-while-busy semantics (R2-F3).
- Human-owned: v1.0.0 tag / beta field trial, public CI status, real-iGPU 60 fps, manual XWayland DnD.

## Changed code (this phase)

- `crates/repair/src/{lib,deep,fill,pinch,thickness,topology}.rs`, `crates/repair/tests/deep_repair.rs`
- `crates/scene/src/engine.rs`, `crates/scene/tests/repair_cancel.rs`
- `crates/app/src/lib.rs` (+ tests inside)
- Public API additions only: `repair_with_control`, `deep_repair_with_control`, `split_pinch_vertices`, `RepairUiOutcome`, `repair_for_ui_with_cancel`, `execute_import_with_progress_cancel`
- Docs/tools: `docs/phase3-fix7/**` (PLAN, TEAM_LOG, RESEARCH, UX_DELTA, UX_R1/R2/R3_REVIEW, VERIFICATION, STATUS, shots), `docs/phase3/ux.md` §16, `docs/user-guide.md`, `CHANGELOG.md`, `tools/verify/phase3_fix7_{gate,harness_run}.py`, `tools/verify/ui_harness/src/fix13.rs`, `tools/verify/results/phase3-fix7/**`, `tools/verify/{phase3_static_audit,phase3_7_baseline_matrix}.py`

## Re-verify

- CLI: `./target/release/fettle repair <owlbear_cub.stl> --deep --json r.json -o out.stl` → exit 0, watertight, 0 remaining; `python3 tools/verify/check_mesh.py out.stl`.
- Tester gate: `python3 tools/verify/phase3_fix7_gate.py --out <dir>`; harness (DISPLAY=:20): `python3 tools/verify/phase3_fix7_harness_run.py --out <dir>`.
- Evidence: `tools/verify/results/phase3-fix7/{baseline,round2,round3}/`, `docs/phase3-fix7/UX_R3_REVIEW.md`, `shots/r3-*.png`.
