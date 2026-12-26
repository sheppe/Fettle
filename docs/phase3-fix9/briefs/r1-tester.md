# R1 brief — @application-tester — DR9-T4 independent verification (booleans on repaired models)

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `f8c042b`** (code identical to `552ec76`). Read `docs/phase3-fix9/PLAN.md` + `TEAM_LOG.md` first (repro table, rulings **D-F9-1…5**, DoD). Your deliverable: **`docs/phase3-fix9/VERIFICATION.md`** (skeleton first, patch each probe in as it finishes — no PENDING cells at the end) + evidence under **`tools/verify/results/phase3-fix9/**`** (you own `tools/verify/**`). The engineer is fixing DR9-T2 in parallel; `docs/phase3-fix9/RESEARCH.md` and `UX_DELTA.md` may land during your run.

## Owner report (2026-12-26)
After repairing models, adding primitives and doing **Combine ▸ Subtract** (main model primary, primitive not) the app always shows `Boolean: the boolean could not produce a valid solid. No output written.` — dragon head and owlbear.

## Coordinator baseline at `f8c042b` (release CLI; your own run should match)
Scratch `/home/sheppe/.hermes/cache/scratch/fettle-bool/` (pruned after ~24 h idle; source re-copy: `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`, `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`): `dragon_repaired.stl` (500,040 tris, sha `b972c440…e3d0`), `owlbear_repaired.stl` (1,600,010 tris, `b4a92c1e…5baf`), raw copies, 12 probe scripts (`dragon_sub`, `dragon_sub2`, `dragon_cyl`, `dragon_merge`, `dragon_merge_far`, `dragon_sub_far`, `owl_sub`, `owl_sub2`, `owl_sub3`, `owl_sub4`, `owl_sub5`, `owl_merge`) + `.report.json`, and `desk.sh` (`. …/desk.sh` → `DISPLAY=:20`, 1440×900 — **use this screen for the UI captures**; launch `./target/release/fettle-app --open <file>`; kill only `pkill -x fettle-app`; `--open` accepts STL directly or a `.fettle` wrapper).
- Dragon: every boolean exit 1, 4.2–4.7 s, `boolean {subtract|merge} produced a self-intersecting result` (incl. disjoint far merge).
- Owlbear: box 10/20, cyl r4, box flush z=0, merge succeed (12.8–24.7 s); `owl_sub5` sphere r4 @ (−52.7,−13.8,12) exit 1, 18.5 s, same error.
- UI collapse: `crates/app/src/lib.rs:2137–2145`.

## What to do
1. **Baseline at `f8c042b`** (pin commit + release binary sha256; rebuild release: `cargo build --release -p fettle-cli -p fettle-app`):
   - run all 12 probes, record exit/wall/result lines/JSON verdicts into `tools/verify/results/phase3-fix9/baseline/cli_probes/`; keep the scripts there too (they are tiny, deterministic; write the run script `tools/verify/phase3_fix9_probes.py` or similar in-repo so it is reproducible without scratch).
   - **UI baseline on `:20`**: dragon_repaired in the app → add a Box (Add menu), position/overlap, select dragon + box with dragon primary, `Combine ▸ Subtract` → capture the red `Boolean: the boolean could not produce a valid solid. No output written.` (screenshot + status/a11y text). Save under `tools/verify/results/phase3-fix9/baseline/ui/`. Note how you placed the primitive (menu/numeric dialog) so the case is repeatable.
   - inventory current harness count (70 cases from phase3-fix8) and confirm it still runs.
2. **Acceptance plan + harness cases** (`tools/verify/ui_harness/src/fix15.rs` + register in `main.rs`, following `fix14.rs`; gate `tools/verify/phase3_fix9_gate.py` modeled on `phase3_fix8_gate.py`). Cases should fail at baseline and pass after the fix (negative self-test — prove it with the pinned baseline binary/source as you did in fix8):
   - `ui_fix15_boolean_dragon_subtract` — async path (>20k): open/load `dragon_repaired` (scratch fixture pinned by sha; missing ⇒ fail with a fixture-present check, not a silent skip), add Box overlapping, select [dragon, Box] (primary first), `Combine ▸ Subtract` → assert a result object exists, tri/volume changed per probe, result line is the Boolean success line (**not** the generic error), no error styling, output mesh strict watertight + kernel valid (`check_mesh` helper), self-intersection status honest (zero, or explicit inherited note per D-F9-1 / UX copy).
   - `ui_fix15_boolean_owlbear_sphere` — async: `owlbear_repaired` + Sphere r4 @ (−52.7,−13.8,12) subtract → succeeds, clean result (strict + kernel valid, no self-intersection).
   - `ui_fix15_boolean_error_copy` — specific error messages: operand-not-closed (e.g. a small open mesh operand) shows the named specific sentence, not the generic one; result-would-self-intersect path (synthetic fixture if you can construct one that still fails honestly; else assert the mapping via unit/engine call and note it); empty result stays the honest non-error line.
   - `ui_fix15_boolean_sync_small` — small clean meshes subtract (sync ≤20k) still works; sync error path same copy rules.
   - SLA/timing sanity noted (dragon subtract ≤ ~10 s clean host; owlbear sphere ≤ ~30 s).
3. **Gate** `tools/verify/phase3_fix9_gate.py`: checks = probes success matrix (the plan's probes incl. `dragon_merge_far` + owlbear regression probes), output validation (strict via `check_mesh.py`; kernel-valid via CLI JSON or equivalent), error specificity (CLI text distinct), repair honesty check per D-F9-4 outcome (research memo), workspace tests, docs 27/27, harness; **negative self-test** against the pinned baseline (`fettle-…`/`baseline-src` as in fix8) records exactly which checks fail on the reported bug. Re-run the fix8 and fix7 gates too.
4. **After the engineer's commits** — watch `git log --oneline f8c042b..HEAD` for `fix(...)` commits (record the code pin; rebuild release at it; docs/test commits above the code pin are fine):
   - run the full harness (**all cases, 0 skipped**), new `ui_fix15_*` cases, your gate, both prior gates; `cargo test --workspace`, fmt/clippy/SPDX/layers/docs (quote outputs);
   - re-run the 12 probes + capture the after UI state on `:20` (dragon subtract result visible, not the generic error) → `after/ui/`;
   - **corpus boolean sample:** pick a deterministic sample of `corpus/real` (e.g. 20 files whose tri count keeps each boolean ≤ ~30 s — record the selection rule; subtract a small cube placed inside the bbox centre), run at baseline binary and after: status/exit histogram, no new failures/timeouts; also a quick regression over the phase3-fix8 dragon/owlbear CLI checks (repair numbers unchanged).
   - **UX notes:** the inherited-intersection note copy and error strings come from `UX_DELTA.md`; verify the shipped strings match what the engineer reports in "CHANGES THE TESTER MUST RE-BASELINE".
5. Update `docs/phase3-fix9/VERIFICATION.md` (baseline, acceptance matrix, after-fix numbers, findings table with IDs/severity/repro, verdict). Commit incrementally with explicit paths (`test(verify): …` / `docs(phase3-fix9): VERIFICATION …`), no push.

## Rules
- Independent verification from the acceptance criteria and the owner's report — not from the implementer's diff wording. A passing harness is only evidence if it fails at baseline; prove that.
- 0 skipped cases; a `NOT RUN` cell is not a pass — close gaps or record a coordinator-checked reason.
- Probe scripts small (≤ ~80 lines each), results patched into VERIFICATION.md as each finishes; scratch probes under `/home/sheppe/.hermes/cache/scratch/fettle-bool/tester/`.
- Standing orders: well-written, robust, SECURE test code; iterate (hostile re-review of your own checks); report `STATUS/SUMMARY/FILES/EVIDENCE/FINDINGS/QUESTIONS/NEXT`.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline vs after; probes matrix; harness counts (total/runnable/skipped); gate; corpus; findings>
FILES: <commits, results dirs>
EVIDENCE: <commands + quoted key output>
FINDINGS: <ID, severity, symptom, repro, status>
QUESTIONS: <numbered + default>
NEXT: <round 2 items>
```
