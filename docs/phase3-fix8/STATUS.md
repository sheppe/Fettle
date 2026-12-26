# Phase 3.8-fix (phase3-fix8) — STATUS

**Owner report (2026-12-26):** "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl` (25,001,934 B, 500,037 triangles, sha256 `16f71859…f2fcb253`).
**Verdict: PASS — 0 open P0/P1/P2.** Code pin **`552ec76`**; final tree `1453ebf` + coordinator close-out commit (docs only after the code pin).

## Answer to the owner

Both symptoms were one chain, and both are fixed:

1. **"Fails in ~2 s" with no deep button.** Normal repair's hole-fill pass could emit a reversed-winding patch triangle on non-planar holes → the mesh became edge-watertight but **kernel-invalid** (`post.inconsistent_edges = 6`), `status=partially_repaired`, `issues_remaining = 0`, exit 1 in 2.09 s. Because the dialog's deep offer was `meta.remaining > 0` (`crates/app/src/lib.rs:2601`), `remaining == 0` hid `Try deep repair (slower)` — leaving only `Close`.
2. **Repair errors dead-ended.** An `Err` from repair (sync or async) only set a red status line — no report dialog, no deep offer.

**Now:** `fettle repair dragon_head_1.stl` → **exit 0, ~3.2 s, `repaired`, watertight, kernel `NoError`, 4 found / 4 fixed / 0 remaining** (`Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`). Whenever any repair is *not* clean (issues remaining, not watertight, partially repaired/could not repair, or kernel rejected), the report dialog shows an enabled `Try deep repair (slower)` next to `Close`; a repair `Err` opens the same report dialog with the plain error sentence, `Result: Could not repair — …`, no invented `Before:`/`After:` numbers, and the deep offer; deep from the error state re-renders honestly. Residual flipped normals are now counted as a remaining `flipped faces` issue — the app never shows `0 remaining` beside a non-watertight mesh.

## Root cause (researcher memo, `6fec63b`)

`fill.rs::min_area_fill` (and its CDT branch) oriented each patch triangle by **projected 2D signed area**; on a non-planar 4-vertex hole whose projection folds, a correctly ordered triangle had negative projected area and was emitted flipped (2 of 7 patches, 1 triangle each → 6 conflicting edges). Deep round 2 fixed it because round 2's `pre.inconsistent_edges > 0` armed the orientation pass. The repair did not re-orient after its own topology passes, and `flipped_normals` was only reported when **pre** had it.

## What changed (tickets → commits)

| Ticket | Owner | Outcome |
|---|---|---|
| DR8-T1 | @researcher | `RESEARCH.md` root cause + mechanism + accounting/deep-offer proposal (`6fec63b`) |
| DR8-T2 | @software-engineer | `bbe66b8` fill patches follow loop cyclic order + directed validation; `orient_consistent` after topology passes; residual winding → remaining `flipped_normals` (faces, D11, D-F8-7); CLI artifact check + engine status recompute fixed |
| DR8-T3 | @software-engineer | `b45440c` `RepairMeta.kernel_rejected` + shared `deep_offer()`; sync + async dialog-open conditions; `repair_error_dialog()` on both `Err` paths; renderer omits empty `Before:`/`After:`; test suites `crates/app/tests/phase38.rs`, `crates/scene/tests/repair_meta.rs`, `crates/repair/tests/repair_integrity.rs` |
| D-F8-11 | @software-engineer | `64be05d` one result-sentence builder shared by CLI, dialog and status; `RepairMeta.kernel_rejected` shared flag |
| DR8-T4 | @application-tester | `VERIFICATION.md` + `tools/verify/results/phase3-fix8/**` + `ui_harness/src/fix14.rs` + `phase3_fix8_gate.py`: baseline, acceptance cases, corpus sweep, gates (`52054f7`, `a868d2a`, `b47e54f`, `56486b9`, `4441c84`, `1644542`, `4eb4af5`) |
| DR8-T5 | @ux-designer | `UX_DELTA.md`, `UX_R1_REVIEW.md`, `UX_R2_REVIEW.md`, `docs/phase3/ux.md` §16 checks 73–76, 30 `r2-*.png` screenshots (`b0163b4`, `6df7c1d`) |
| D-F8-13 (N1) | @software-engineer | `552ec76` shared `fmt_mm_short` in all three thin-wall status suffixes (status-bar digits match dialog/CLI: `0.01 mm`) + tests |
| DR8-T4 R2 | @application-tester | `2489d29`, `1e8fc2f` N1 harness check, gate/harness re-run at `552ec76`, `VERIFICATION.md` §4.8 addendum |
| DR8-T6 | @technical-writer | `1453ebf` `user-guide.md` (+20/−9), `CHANGELOG.md` (+2), `CLOSEOUT.md`; docs 27/27 |

Rulings: **D-F8-1** deep-offer predicate; **D-F8-2** repair `Err` opens the report dialog with the deep offer; **D-F8-3** honest accounting (never 0 remaining + non-watertight); **D-F8-4** general fix, no file special-casing; **D-F8-5** harness fully runnable (0 skipped); **D-F8-6** fresh-input verification; **D-F8-7** residual winding → remaining `flipped_normals` (faces, `warning` vocabulary, outcome partial/unfixed); **D-F8-8** `kernel_rejected` field, UI keeps `validate_with_kernel:false`; **D-F8-9** count semantics deferred; **D-F8-10** UX copy approved; **D-F8-11** one result-sentence source; **D-F8-12** single source standing rule; **D-F8-13** N1 `fmt_mm_short` convergence.

## Verification at code pin `552ec76`

- **Gates:** `phase3_fix8_gate.py` **PASS 6/6** (negative self-test at baseline fails on the reported bug); `phase3_fix7_gate.py` **PASS 7/7**; `cargo test --workspace` **273 passed / 0 failed / 0 ignored**; fmt, clippy `-D warnings`, layers, SPDX 96/96, docs 27/27.
- **UI harness:** **70/70 cases, 492/492 checks, 0 skipped** — `ui_fix14_repair_dialog_states` 21/21 (clean no-offer, partial-with-offer, zero-remaining residue, sync + async error dialogs), `ui_fix14_dragon_repair` 5/5 (incl. status-bar thin-wall digits), `ui_fix14_recovery_deep` 4/4, `ui_fix13_cancel_repair` 23/23. The 7 harness cases that were fixture-absent in phase 3.8 (3 known F-8 + 4 `complex_*`) now generate fixtures in-process.
- **Dragon head (clean host):** `fettle repair` exit 0, **3.220 s / 3.222 s**, outputs byte-identical (`b972c440…`) and equal to CLI deep output; 500,040 tris, volume 352,046.595 mm³, `kernel_valid=true`, 4/4/0; strict `check_mesh` clean.
- **Corpus sweep** (`corpus/real`, 200 STLs): identical before/after histograms (checked 111 / clean 77 / repaired 11 / partially_repaired 1); 0 status regressions; 0 new errors; 0 zero-remaining-non-watertight; `kernel_valid` 200/200.
- **Owlbear regression:** normal repair unchanged honest partial (exit 1, 1,600,004 tris, 1 remaining open hole); `--deep` strict repaired in 2 rounds (was 3), 1,600,010 tris, volume 4378.05147, repeat byte-identical (`b4a92c1e…`).
- **UX R2 real pointer on `:20`:** PASS at `64be05d` — UX-8-1/2/3 CLOSED, checks 73–76 PASS, 0 open P0/P1 (30 screenshots); N1 P2 closed by tester R2 at `552ec76`.
- **Coordinator final gate** (HEAD `eab3904`, code `552ec76`, `logs/coord-final-gate.log`): fmt=0, clippy=0, test=0, SPDX 96/96, layers OK; docs 27/27 after the writer commit `1453ebf`.

## Residual notes (non-blocking, not fixed this phase)

- **N2 (P3):** the dragon `Result:` line wraps at a word boundary inside "thin / walls" — readable; optional NBSP polish.
- **N3 (P3, pre-existing):** tall reports (owlbear 560×670) put the `Result:` line below the 520 px scroll fold until scrolled; scroll works, footer pinned.
- **N4 (P3, existing semantics):** on non-clean repairs the status-centre `Repair:` summary reflects the unchanged scene, not the report's remaining category.
- **D-F8-9 deferred:** "Found 5 open holes … filled 7" count-form wording polish left for UX/writer follow-up.
- **Carry-over from phase 3.8:** P3 notes F-3/F-5/F-6/F-7/F-8 (fix7); F-8 is now closed; imported-file parse not abortable mid-parse; UI-1 P2s.
- Owner files never committed; scratch copies pruned after 24 h idle (`~/.hermes/cache/scratch/fettle-dragon/`).

## Open items

- None for this phase. Remote: **not pushed yet** — `origin/main` is at `362807b`; `362807b..HEAD` carries the phase (26 commits at time of writing, plus this close-out commit).
