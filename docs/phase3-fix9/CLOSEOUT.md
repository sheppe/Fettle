# Phase 3.8-fix 2 (phase3-fix9) — close-out: booleans on repaired models, honest failures, self-intersection disclosure

**Owner report (2026-12-26):** "After repairing models, adding primitives and doing Combine ▸ Subtract (main model primary, primitive not) the app always shows `Boolean: the boolean could not produce a valid solid. No output written.`" — dragon head and owlbear. **Code pin:** `3284083` (`fix(repair): honest inherited-intersection boolean policy and repair disclosure (DR9-T2)`); review HEAD `e9ab41c` (docs/tests only above the pin). **Status:** PASS — 0 open P0/P1/P2.

## What changed for users

- **Booleans no longer block on inherited self-intersections.** Both repaired owner models genuinely contain self-intersecting faces (dragon: 1,401 pairs already in the raw file; owlbear: 785 raw, 1,055 after repair). Merge/subtract/intersect now run, return a strict watertight, kernel-valid result, and — when every remaining pair came from an operand — add the exact separate note `Note: the result inherits self-intersections from "{name}".` (`"A" and "B"` / `"A", "B" and "C"` for multi-operand). It is never appended to the result line. Pairs not explained by an operand are still rejected; the Exact kernel engine stays the default; cleanup only repairs topology and never "fixes" a strict self-intersecting result.
- **Where the note appears.** App: amber non-modal note banner at the viewport top-left (`⚠`, exact sentence, `Dismiss`, tooltip `Dismiss notification`; Esc dismisses when no dialog is open; the next status change clears it) while the status bar keeps the success result line. CLI `fettle run`: its own stdout line immediately after the result line, and JSON command `extra_lines`. `fettle combine --json`: `notes[]` with `code: "inherited_self_intersections"`, `level: "info"`, `message` = exact sentence. Meaning: the combine worked; the result still has overlapping faces inherited from the named input — slicers often tolerate them but may warn or reject; repair will not remove them. A result with no note carries no detected self-intersections.
- **Failure messages name the cause.** Stable reasons `operand_not_closed`, `self_intersecting_result`, `kernel_rejected_geometry`, `boolean_failed` map to the UX sentences: `"{name}" is not a closed solid — repair it before subtracting.` (also `merging` / `intersecting`), `{Op} could not finish: the result would self-intersect. Nothing was changed.`, `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`, `{Op} could not finish. Nothing was changed.` The app shows the sentence in the red status pill + dismissible error banner; `fettle run` stderr reads `error: command {k} (boolean): {sentence}` and JSON carries `reason`; `fettle combine` prints `Combine failed: {sentence}` with `combine.error_reason` / `combine.error`. Every failure leaves the scene unchanged. The old collapsed `Boolean: the boolean could not produce a valid solid. No output written.` is retired for these causes. Empty results remain honest success (`… → empty — nothing remains.`); cancel remains `Cancelled. Scene unchanged.`; `fettle combine` treats an empty result as a failure (it requires an output file).
- **Repair discloses the skipped large-mesh check (Branch B, D-F9-14).** Repairs above 50,000 triangles append `Note: self-intersections were not checked for meshes above 50,000 triangles.` as the last sentence of the canonical `Result:` (CLI == dialog), open the repair report dialog whenever the check was skipped (even 0 found / 0 warnings), and add JSON `notes[]` `code: "self_intersections_unchecked"`, `level: "info"` with `pre`/`post.self_intersections_checked=false`. Meshes of 50,000 triangles or fewer are unchanged (checked, no note; residual self-intersections stay blocking remaining issues).
- **Owlbear sphere-subtract cavity case succeeds:** volume 4,110.054 mm³, 1,600,970 tris, strict, kernel valid, 5 shells with 1 legitimate nested cavity (`cavity_shells=1`, D-F9-15). Dragon subtract: 488,466 tris, 8.390 s; dragon probes 7.9–8.4 s; owlbear probes 23.7–36.4 s.
- **`fettle combine` shares the policy:** same typed reasons and sentences, `notes[]` incl. `inherited_self_intersections` + `self_intersections_unchecked`, `combine.error_reason` / `combine.error` on failure.

## Scope

- General fix, no file special-casing (D-F9-3; hostile scan of all added crate lines: 0 hits for owner names/hashes). Owner files were scratch copies only, never committed.
- In scope: boolean inherited-vs-new policy (D-F9-1/D-F9-11), typed reasons + specific copy (D-F9-2/D-F9-12), repair disclosure Branch B (D-F9-4/D-F9-7/D-F9-14), `fettle combine` reasons/notes (D-F9-10), cavity legitimacy in verification (D-F9-15).
- **Out of scope / queued:** repair self-intersection *fixing*, cavity-flip repair (DR9-F1), repair-added pairs (DR9-F2/D-F9-13), Branch A indexed >50k check, optional Robust resolve path (see Known deferred).

## Verification summary (code pin `3284083`)

- **Gates:** `phase3_fix9_gate.py` **PASS 8/8** (probes, kernel_validate, combine_cli, error_copy_cli, repair_honesty, corpus_boolean, harness, checks); `phase3_fix8_gate.py` **PASS 6/6**; `phase3_fix7_gate.py` **PASS 7/7**; negative self-test **FAIL at baseline `f8c042b`** on all reported-bug groups.
- **Probes / kernel:** 15/15 probes per contract (12 coordinator + 2 intersect controls + 1 empty control); `mesh_inspect` kernel validate 14/14 outputs; 13 outputs `kernel_self_intersecting=true` with the exact inherited note, 1 clean (`dragon_intersect`) with none.
- **Tests:** `cargo test --workspace` **287 passed / 0 failed / 0 ignored**; fmt, clippy `-D warnings`, layers, license, SPDX **98/98**, docs **27/27**, static audit — all clean.
- **Harness:** **74/74 cases, 527/527 checks, 0 skipped** (`ui_fix15_*` 4/4: dragon subtract 11/11, owlbear sphere 11/11, error copy 6/6, sync small 7/7).
- **Corpus:** boolean sample **20/20** ok/strict, identical to baseline (same per-file tris, same 2 legitimate cavities), 0 regressions; repair corpus sweep **200/200** identical histograms (checked 111 / clean 77 / repaired 11 / partially_repaired 1).
- **UX R2 (real pointer, `:20`, `e9ab41c`):** **PASS at `3284083`** — checks 77, 78, 79, 80, 82 PASS; 81 N/A (Branch B shipped, Branch A queued); 27 `r2-*.png` screenshots; `docs/phase3/ux.md` §16 checks 77–82 + legacy error catalogue pointer; copy matches `UX_DELTA.md` verbatim; UX-9-1/2/3 CLOSED; no new findings; 0 open P0/P1/P2.
- **Timings (after):** dragon probes 7.9–8.4 s (≤ 10 s target); owlbear probes 23.7–36.4 s (limits 90 s; observation O-6: four owl probes slightly above the ~30 s target); UI dragon subtract 10.84 s, owlbear sphere subtract 30.24 s; UI repair dragon dialog 3.37 s.

## Findings closed

- **F9-1 (P1):** every dragon boolean rejected incl. disjoint merge (1,401 inherited pairs in the raw model) → CLOSED; all dragon probes pass with strict kernel-valid output + exact inherited note; UI 11/11.
- **F9-2 (P1):** `owl_sub5` (sphere r4) rejected via the `cleaned_applied` bypass; other owl probes succeeded only because cleanup suppressed the flag → CLOSED; `owl_sub5` succeeds (1,600,970 tris, vol 4,110.054, strict, cavity) with inherited note.
- **F9-3 (P1):** UI collapsed every Boolean error into the generic sentence → CLOSED; typed reasons + exact UX sentences in pill/banner/CLI/JSON.
- **F9-4 (P1):** repair claimed `Repaired — watertight` on 500k/1.6M meshes while `self_intersections_checked=false` → CLOSED (Branch B): exact `Note:` disclosure in Result + JSON note + dialog-open-on-skipped; Branch A queued.
- **F9-5 (P2):** successful owlbear booleans carried inherited intersections silently (`notes` empty) → CLOSED; exact inherited note on all 13 self-intersecting outputs; clean result has none.
- **F9-6 (P2):** `fettle combine` wrote a strict output carrying 1,401 inherited pairs with `notes: []` → CLOSED; combine `notes[]` carries `inherited_self_intersections` (+ `self_intersections_unchecked`).
- **UX-9-1 / UX-9-2 / UX-9-3 (P1):** generic collapsed failure / inherited defect blocking booleans / repair clean claim with skipped check → all CLOSED in UX R2 at `3284083`.
- Tester tooling notes T-3…T-8 (static-audit allowlist, fix14/fix8 suffix assertions, baseline `corpus/` + `.fettle` wrapper, fix7 gate hang guard, OOM-killed checks rerun) closed; not app defects.

## Rulings D-F9-1…19 (index; full text in [`RULINGS.md`](RULINGS.md) and [`PLAN.md`](PLAN.md))

- **D-F9-1:** Never block a boolean on an inherited defect; never hide a new one — prefer resolving, else return with an explicit honest note; new intersections still rejected with a specific reason.
- **D-F9-2:** Errors name the cause — distinct boolean failure states, stable reason code, exact UX strings, never one collapsed sentence.
- **D-F9-3:** General fix, no file special-casing; owner files never committed; synthetic fixtures.
- **D-F9-4:** Honest repair claim — run the self-intersection check on large meshes if affordable, else disclose that it was not checked for this mesh size.
- **D-F9-5:** Verify on fresh input — both owner models via CLI and real UI Combine (box/cylinder/sphere, all three ops), strict + kernel valid, honest status, no regressions, corpus sample, harness 0 skipped, negative self-test.
- **D-F9-6:** Note placement as contracted (D-F9-6) — never appended to the result line; own CLI line + `extra_lines`, combine `notes[]` `inherited_self_intersections`, app amber non-modal note banner (`⚠`, `Dismiss`, tooltip, Esc).
- **D-F9-7:** D-F9-4 defaults to Branch B unless RESEARCH proves an affordable indexed check; Branch B = exact Note in canonical Result, dialog opens when skipped, JSON note + `checked=false`, ≤50k unchanged.
- **D-F9-8:** Failure copy approved verbatim including the shortened `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`
- **D-F9-9:** Stable reason codes approved: `operand_not_closed`, `self_intersecting_result`, `kernel_rejected_geometry`, `boolean_failed`.
- **D-F9-10:** `fettle combine` CLI joins the same reason mapping and inherited note in this round.
- **D-F9-11:** D-F9-1 mechanics adopted — keep Exact default; per-operand inspect flags; cleanup stops at topology (never for a strict self-intersecting result); result pair containment check vs flagged operands (cap 100k); no operand flagged → reject; Robust resolve path deferred.
- **D-F9-12:** D-F9-2 plumbing adopted — typed reason on op/exec error; app maps by reason not substring; shared by `fettle run`, `fettle combine`, `cut`; JSON `reason`; empty stays success, cancel unchanged.
- **D-F9-13:** Recorded follow-up — repair's own passes add 270 pairs on the owlbear (raw 785 → normal 1,037 / deep 1,055: fill +234, bowtie +54, pinch +15); queued repair quality.
- **D-F9-14:** D-F9-4 ships Branch B this phase (standing default after no owner reply in 10 min); Branch A + repair-quality bundle queued.
- **D-F9-15:** Cavity shells are legitimate — a nested negative-volume shell is an internal void; classify by nesting parity; never flip a cavity; `owl_sub5` acceptance facts (volume 4,110.054 mm³, 1,600,970 tris, strict, kernel valid, inherited note).
- **D-F9-16:** Recorded follow-up DR9-F1 — repairing a nested-cavity mesh flips the cavity and changes the volume (4,110.054 → 4,646.048 mm³); parity-aware shell orientation queued; no code change this phase.
- **D-F9-17:** Tester builds `ui_harness` incl. `mesh_inspect` and runs the full gate (a); `fettle combine` keeps treating an empty result as a combine failure while `fettle run`/engine/UI keep the honest empty success line (b).
- **D-F9-18:** fix7 gate `deep_max_time_1` keeps a 30 s wall hang-guard (`deep_elapsed_le_5s` / zero-round honesty / budget-stop named carry the requirement); earlier failed runs kept as evidence.
- **D-F9-19:** Deferred items (DR9-F1, DR9-F2/D-F9-13, Branch A, repair-quality bundle) are not R2 blockers; owlbear "clean input" premise superseded by RESEARCH (1,055 inherited pairs); R1 PASS verdict accepted.

## Known deferred

- **DR9-F1 (D-F9-16):** repairing a mesh with a nested cavity flips the cavity shell outward and changes the volume — observed at `3284083` on `owl_sub5_out.stl` (960 `flipped_normals` fixed, volume 4,110.054 → 4,646.048 mm³, `inverted_shells` 1→0; +535.994 = 2× sphere).
- **DR9-F2 / D-F9-13:** repair's own fill/bowtie/pinch passes add 270 intersecting pairs on the owlbear (785 → 1,055); repair-quality phase.
- **Branch A:** indexed large-mesh self-intersection check (BVH costed 2.9–3.0 s at 500k, 6.2–6.3 s at 1.6M) — queued; large meshes show the unchecked Note until then.
- **Robust-engine "resolve to clean" path:** optional, not shipped (dragon clean via Robust+cleanup but owlbear unsafe: boundary 319 / degenerate 179; Exact stays default).
- **`fettle combine` empty result:** stays a combine failure (needs an output file), `fettle run`/UI keep honest empty success (P3 note, D-F9-17b).
- **Observation O-6:** four owlbear CLI probes 31.1–36.4 s, slightly above the ~30 s target (90 s limit; UI sphere case 29.8 s meets 30 s).

## Files touched

- **Code (`3284083`, 14 files, +1327/−133):** `crates/ops/{booleans,cut,lib}.rs`, `crates/repair/{lib,deep}.rs`, `crates/scene/{engine,script}.rs`, `crates/cli/src/main.rs`, `crates/app/src/lib.rs`; tests `crates/ops/tests/boolean_policy.rs`, `crates/scene/tests/boolean_policy.rs`, `crates/scene/tests/repair_meta.rs`, `crates/repair/tests/repair_integrity.rs`, `crates/cli/tests/pipeline.rs`.
- **Verification tooling:** `tools/verify/phase3_fix9_gate.py`, `phase3_fix9_probes.py`, `phase3_fix9_corpus_boolean.py`, `check_mesh.py` (parity-aware cavity), `ui_harness/src/fix15.rs` + `bin/mesh_inspect.rs`; evidence `tools/verify/results/phase3-fix9/{baseline,after}/`.
- **Docs:** [`docs/user-guide.md`](../user-guide.md) (Combining, Import & repair, Known limitations, CLI, JSON, FAQ), [`CHANGELOG.md`](../../CHANGELOG.md) `[Unreleased]` Changed + Fixed, this `CLOSEOUT.md`; `docs/phase3/ux.md` §16 checks 77–82 + legacy error catalogue; [`RESEARCH.md`](RESEARCH.md), [`VERIFICATION.md`](VERIFICATION.md), [`UX_DELTA.md`](UX_DELTA.md), [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md), [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md), [`RULINGS.md`](RULINGS.md), [`PLAN.md`](PLAN.md), [`TEAM_LOG.md`](TEAM_LOG.md), `docs/phase3-fix9/shots/`.

## Where things live

- Root-cause memo: [`RESEARCH.md`](RESEARCH.md) (§1 dragon 1,401 pairs, §2 owlbear sphere case + 785/1,055, §6 recommended policy and costs).
- Verification: [`VERIFICATION.md`](VERIFICATION.md) (§2 baseline `f8c042b`, §4 after `3284083`, §6 findings, §7 evidence index).
- Copy contract: [`UX_DELTA.md`](UX_DELTA.md) §1–§4; normative checks `docs/phase3/ux.md` §16 checks **77–82**; UX reviews [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) / [`UX_R2_REVIEW.md`](UX_R2_REVIEW.md); screenshots `docs/phase3-fix9/shots/{r1,r2}-*.png`.
- Rulings: [`RULINGS.md`](RULINGS.md) (D-F9-6…19) + `PLAN.md` (D-F9-1…5).
- Gate/evidence: `tools/verify/phase3_fix9_gate.py`; results under `tools/verify/results/phase3-fix9/`.

## Status

**PASS** — phase3-fix9 verified and UX-reviewed at code pin `3284083`, **0 open P0/P1/P2**; owner report resolved (booleans succeed on both repaired models with the honest inherited note, failures name the cause, repair discloses the skipped >50k check). Coordinator final gate and `docs/phase3-fix9/STATUS.md` remain.
