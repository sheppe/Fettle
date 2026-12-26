# R1 brief — @ux-designer — DR8-T5 UX contract + baseline for repair dead end (deep offer / error state)

Repo: `/home/sheppe/projects/fettle` (branch `main`, HEAD `362807b`, code identical to `c0cdb1f`). Read `docs/phase3-fix8/PLAN.md`, `docs/phase3-fix8/TEAM_LOG.md`, and your own prior work `docs/phase3-fix7/UX_DELTA.md`, `UX_R3_REVIEW.md`, `docs/phase3/ux.md` §16 (house style, copy rules, D-DR-1/2/3 rulings, the report dialog layout you specified). Your deliverables this round: **`docs/phase3-fix8/UX_DELTA.md`** (the contract, write it first as a skeleton then fill in) + **`docs/phase3-fix8/UX_R1_REVIEW.md`** (baseline review) + screenshots under `docs/phase3-fix8/shots/`.

## The owner report (2026-12-26)
"The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." File: `dragon head 1.stl`. **Scratch copy:** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (25,001,934 B, 500,037 tris — >50k so it uses the async repair worker path). Never commit the STL; scratch is pruned after 24 h idle.

**Coordinator baseline (release CLI at `362807b`):** `fettle repair` exits 1 in 2.09 s; report says `Result: Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight.` plus a kernel-rejected warning (6 inconsistent edges introduced by the repair passes, not counted). In the app: report dialog appears with that result and **no `Try deep repair (slower)`** because `deep_offer = meta.remaining > 0` is false (`crates/app/src/lib.rs:2601`). `--deep` repairs it in 5.5 s (2 rounds, repaired, watertight). Additionally a repair `Err` currently only sets a red status line — no dialog, no deep offer (`lib.rs:2558`, `lib.rs:3342–3355`).

## Coordinator rulings the UX contract must respect (from PLAN.md)
- **D-F8-1:** offer `Try deep repair (slower)` whenever the repair did not reach a clean, watertight, kernel-valid result (remaining>0 OR status partially_repaired/could_not_repair OR !after_watertight OR kernel rejected) — not only remaining>0. Never hide the recovery path behind a counter that disagrees with the status.
- **D-F8-2:** a repair `Err` opens the repair report dialog for that object: item line = the plain error sentence, `Result: Could not repair — {sentence}`, deep offer enabled (deep may still fail honestly). No invented numbers: omit `Before:`/`After:` lines when metrics are unknown.
- Prior rulings still hold: D-DR-1 busy card visible+clickable above the modal, retry disabled while busy, Close closes only the dialog; D-DR-2 honest progress bar.

## What to do this round (R1)
1. **Baseline on the real screen** (`DISPLAY=:20`): `. /home/sheppe/.hermes/cache/scratch/fettle-dragon/desk.sh`; launch `./target/release/fettle-app --open /home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (run from repo root; `--open` flag exists — check `--help`). Use the screen like you did in phase3-fix7 (real pointer clicks/screenshots; kill app only with `pkill -x fettle-app`, never `pkill -f`). Click **Repair** (the button opens the repair flow for the selected/only object; if a menu path is needed use it), wait ~2–3 s, capture the report dialog. Confirm and screenshot:
   - the dialog shows the partially-repaired/not-watertight result;
   - there is **no** `Try deep repair (slower)` button anywhere (a11y node list + screenshot);
   - the only exit is `Close` — the user is stuck with a broken mesh and no deep repair entry (the reported defect).
   Save shots as `docs/phase3-fix8/shots/r1-baseline-*.png`, write `UX_R1_REVIEW.md` (verdict: FAIL at `362807b`, defect UX-8-1 …).
2. **Write the contract (`UX_DELTA.md`)** for the report dialog states after the fix:
   - **Clean/repaired** — result copy as today (`Repaired — … Mesh is watertight.` with optional thin-wall warning), no deep offer, `Close` only.
   - **Partial / could-not (blocking, non-watertight or kernel-invalid residue, including `remaining==0`)** — the dialog must show the honest result AND the `Try deep repair (slower)` offer; specify placement/labels/disabled-while-busy behaviour; wording when `issues_remaining == 0` but the mesh is not watertight (the honesty problem: the current sentence "Partially repaired — 4 found, 4 fixed, 0 remaining (issues). Mesh is NOT watertight." reads contradictory — the engineer is also fixing the accounting so this state may vanish for dragon head, but the state can still occur; propose the wording for the general case, e.g. name the residue category and say the mesh is still not watertight, per the D10 rule in `docs/phase3/ux.md`).
   - **Error state (D-F8-2)** — dialog title, item line copy (capitalised plain sentence from the engine, no raw error codes), `Result: Could not repair — {sentence}`, no `Before:`/`After:` lines when metrics are unknown, `Try deep repair (slower)` present, `Close`. Propose exact strings and check they fit the dialog width (measure), align with house style (`—`, `…`, sentence case, no "error:").
   - An explicit small state table (state → result line → offer shown? → buttons → known before/after shown?) so the tester can check each row.
   - Keep it short (≤ ~120 lines), copy ready for the engineer to transcribe.
3. Optional quick check: ux baseline does not need to click deep (there is no button) — if you can, also capture what the busy card looks like during the 2 s (drop it if no time; not the point of this round).

## Constraints
- Owned paths: `docs/phase3/ux.md`, `docs/phase3-fix8/UX_*.md`, `docs/phase3-fix8/shots/**`. Do not edit code, tests, PLAN/TEAM_LOG/STATUS.
- Tool-call discipline: write the deliverable files early, patch results in as you go. If `vision_analyze` times out (the endpoint was flaky), rely on a11y text extraction / pixel probes and record that in the review — never guess.
- Commits with explicit paths (e.g. `docs(phase3-fix8): UX delta + baseline review (R1)`), no push. An intervening coordinator/engineer commit is expected; stack yours.
- The engineer is implementing DR8-T2/T3 in parallel; the after-fix review happens next round (R2) — do not wait for it.

## Report format
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline verdict, the state-table rules, exact strings proposed for the error state>
FILES: <commits, shots>
EVIDENCE: <how you reproduced, what the a11y tree/screenshot showed>
QUESTIONS: <numbered + default; mark anything needing a coordinator ruling>
NEXT: <what R2 must verify>
```
