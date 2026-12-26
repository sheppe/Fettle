# R1 brief — @application-tester — DR8-T2/T3 independent verification (T4)

Repo: `/home/sheppe/projects/fettle` (branch `main`, HEAD `362807b`, code identical to `c0cdb1f`). Read `docs/phase3-fix8/PLAN.md`, `docs/phase3-fix8/TEAM_LOG.md`. Your deliverable: **`docs/phase3-fix8/VERIFICATION.md`** (write the skeleton first, then patch each probe result into it as it finishes — never leave a skeleton of PENDING cells for the end) + evidence under **`tools/verify/results/phase3-fix8/`** (you own `tools/verify/**`).

## The owner report (2026-12-26) and what is already known
"The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." File: `dragon head 1.stl`. **Scratch copy:** `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl` (25,001,934 B, **500,037 tris**, sha256 `16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253`; source `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`). Never commit the STL; scratch is pruned after 24 h idle — don't delete it. The owner gave a virtual screen: `. /home/sheppe/.hermes/cache/scratch/fettle-dragon/desk.sh` → `DISPLAY=:20` (1440×900 XFCE). Kill app only by exact name `pkill -x fettle-app` (never `pkill -f`).

**Coordinator repro at `362807b` (release CLI):** `repair` exit 1, 2.09 s → `partially_repaired`, 4 found/4 fixed/**0 remaining**, `watertight=false`, `kernel_valid=false` ("mesh is not closed and manifold; mesh is edge-watertight but kernel-invalid"), **`post.inconsistent_edges=6`** (pre 0); output warning "Kernel rejected repaired mesh: mesh is not closed and manifold". `--deep` → exit 0, 5.51 s, 2 rounds, `repaired`, kernel `NoError`, `inconsistent_edges=0`. In the app (async path, >50k tris): report dialog shows *Partially repaired … Mesh is NOT watertight.* and **no `Try deep repair (slower)`** (`deep_offer = remaining > 0`, `crates/app/src/lib.rs:2601`) — the owner's "deep repair buttons are gone". A repair `Err` opens no dialog at all (`lib.rs:2558`, `lib.rs:3342–3355`). Engineer is implementing DR8-T2 (repair integrity) + DR8-T3 (deep offer predicate D-F8-1 + error path D-F8-2) now; the researcher's `docs/phase3-fix8/RESEARCH.md` may land during your run.

## What to do
1. **Baseline at `362807b`** (pin the commit and sha256 of the release binaries `target/release/fettle`, `target/release/fettle-app`; rebuild release first: `cargo build --release -p fettle-cli -p fettle-app`):
   - reproduce CLI numbers above into `tools/verify/results/phase3-fix8/baseline/` (repair + deep JSON/output/timings);
   - reproduce the **in-app** flow on `:20` (harness or real pointer): open the dragon head, Repair → report dialog with no deep button — record which check proves it (a11y node list / screenshot / harness output);
   - capture the harness inventory: total cases, how many runnable, the 3 fixture-absent cases from phase3-fix7 (F-8 — see `docs/phase3-fix7/VERIFICATION.md` / `tools/verify/results/phase3-fix7/round3/FINDINGS.md`).
2. **Acceptance plan + harness work** (in `tools/verify/ui_harness`, look at `src/fix13.rs` and `src/main.rs` for the case registry pattern; add `src/fix14.rs` or extend cleanly):
   - **Dialog state matrix** — for each state assert the visible labelled control exists/absent: (i) clean/repaired → no `Try deep repair (slower)`; (ii) partial or could-not with blocking/watertight/kernel residue (even when `issues_remaining == 0`, the dragon-head class) → **offer present**, enabled; (iii) **error (`Err`) → report dialog opens** with the error sentence, `Result: Could not repair — …`, deep offer present; (iv) busy → offer disabled + busy card above the modal (D-DR-1 behaviour from phase3-fix7 must still hold — include the existing `ui_fix13_cancel_repair` case in your run).
   - **Dragon-head UI flow** (async >50k): open copy → Repair → after the fix the dialog must show the honest result; if it is `repaired` there is no offer (that is correct — record it); then verify the recovery path on a fixture that *stays* partial/could-not: offer → click `Try deep repair (slower)` → completes to repaired.
   - **Error path**: find or construct a mesh that makes repair return `Err` (search `corpus/`, `tools/verify/hostile/`, or craft one — e.g. via a degenerate/non-orientable input; check what `Engine::repair_for_ui…` returns `Err` for); drive it through the UI harness (sync and async if possible) and assert the dialog + offer. If no natural `Err` input exists, say so in the report and propose the unit-seam the engineer should add in `crates/scene/tests/` (do not weaken the check).
   - **Sync path (≤50k)** coverage of the same offer/error rules on small fixtures.
   - **Make the 3 skipped cases runnable** (D-F8-5): replace scratch-dependent fixtures with in-repo generated fixtures/small committed fixtures (check size/policy) — the whole harness must run with **0 skipped** when the fix lands.
3. **After the engineer's commits** (find them via `git log --oneline 362807b..HEAD` — subjects `fix(repair): …`, `fix(app): …`; record the pin hash):
   - rebuild release, run the full harness — all cases runnable and pass except findings you file; run your new acceptance cases; re-run the dragon-head CLI + in-app flow; confirm DoD #1–3 of PLAN.md (exit 0 repaired watertight kernel_valid 0 remaining; deep offer present in partial/error states; never 0-remaining + non-watertight).
   - **Corpus sweep:** `corpus/real` (201 STLs) `fettle repair --json` per file (with a sensible per-file timeout; skip nothing silently — record skipped timeouts) at baseline `362807b` and after the fix; status histogram before/after, any status regression (`repaired` → partial/could-not, new `Err`/crash/exit 2) is a finding; save summary JSON/markdown in results, not the raw giant reports.
   - **Gate:** add `tools/verify/phase3_fix8_gate.py` (or extend the fix7 gate) covering your deliverables; run the existing `phase3_fix7_gate.py` too; record outputs.
   - **Regression:** owner owlbear file — copy `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl` to scratch first (never write there), `repair --json` / `--deep --json` status 0 remaining, repaired; note timing.
4. **Coding rules for evidence:** every number in `VERIFICATION.md` from a command you ran (quote it); file findings with IDs and a severity (P0/P1/P2) + repro; incremental commits with explicit paths (e.g. `test(verify): phase3-fix8 baseline + harness cases`), no push. Never add `rm -rf` to shell commands; don't use `pkill -f`. Keep probe scripts small (≤ ~80 lines each). Scratch probes under `/home/sheppe/.hermes/cache/scratch/fettle-dragon/tester/`.

## Standing orders
**Produce well-written, robust, and SECURE test code.** Independent verification: tests derived from the acceptance criteria and the owner's report, not from the implementer's diff wording; assert the user-visible behaviour; a passing harness is evidence only if the case would fail on the reported bug (verify it fails at `362807b` first). **Iterate**: re-run, re-check your own checks as a hostile reviewer, fix weaknesses. Report cannot pass a phase with skipped cases or open P0/P1.

## Report format
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline vs after, harness counts (total/runnable/skipped), findings list with severities>
FILES: <commits, results dirs>
EVIDENCE: <commands + quoted output>
FINDINGS: <ID, severity, symptom, repro, status>
QUESTIONS: <numbered + default>
NEXT: <what remains for round 2>
```
