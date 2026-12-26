# R1 brief — @software-engineer — DR9-T2 booleans on repaired real models

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `f8c042b`** (code identical to `552ec76`; release binaries current — rebuild as needed). Read `docs/phase3-fix9/PLAN.md` + `TEAM_LOG.md` first (reproduction table, rulings **D-F9-1…5**). The researcher is writing `docs/phase3-fix9/RESEARCH.md` in parallel — **read it when it exists; it is authoritative for the mechanism and recommendations** (engine behaviour, inherited-vs-new rule, repair-cost question). UX is writing `docs/phase3-fix9/UX_DELTA.md` (copy strings) — follow its strings if it lands before you finish; otherwise use the default strings below and list every string you shipped for UX to confirm.

## Owner report (2026-12-26)
After repairing models, adding primitive shapes and doing **Combine ▸ Subtract** (main model = primary, primitive not) the app always shows `Boolean: the boolean could not produce a valid solid. No output written.` — on the **dragon head** and the **owlbear**.

## Coordinator reproduction at `f8c042b` (release CLI; scratch `/home/sheppe/.hermes/cache/scratch/fettle-bool/`, pruned after ~24 h idle; re-copy sources: `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`, `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`; never write to those, never commit owner files)
- `dragon_repaired.stl` (500,040 tris, sha `b972c440…e3d0`) → every boolean exits 1 in ~4.6 s: `boolean {subtract|merge} produced a self-intersecting result` — **including a disjoint merge** with a box 400 mm away (`dragon_merge_far.json`) → the flag is on the repaired dragon input itself.
- `owlbear_repaired.stl` (1,600,010 tris, `b4a92c1e…5baf`) → subtract box 10/20, cylinder r4, box flush z=0, merge succeed (12.8–24.7 s); **`owl_sub5.json` (sphere r4 at (−52.7,−13.8,12)) → exit 1, 18.5 s, same error** (clean input).
- Probe scripts + reports: `dragon_sub{,_2,_far}.json`, `dragon_cyl.json`, `dragon_merge{,_far}.json`, `owl_sub{,2,3,4,5}.json`, `owl_merge.json` in scratch; `desk.sh` there for the `:20` screen (`./target/release/fettle-app --open <file>`; kill only `pkill -x fettle-app`).

## Located code (verify against RESEARCH.md)
- `crates/ops/src/booleans.rs::finish` — cleanup (`cleanup_boolean_output`) runs only when `!strict_watertight`; then `inspect.self_intersecting && !cleaned_applied` → `Err("{what} produced a self-intersecting result")`. `cut.rs:61` shares `finish`.
- Precedent: `crates/ops/src/hollow.rs` (`input_self_intersecting`) and `emboss.rs:785` tolerate self-intersections inherited from the input; booleans lack that rule.
- `crates/repair/src/lib.rs:1278–1345` self-intersection repair exists but only runs when diagnose computed it; `crates/geom/src/diagnose.rs:14–15` + `repair/src/topology.rs:133` skip above `SELF_INTERSECTION_MAX_TRIS = 50_000` / `SELF_INTERSECTION_MAX_PAIRS = 100_000` (both repaired reports say `self_intersections_checked=false`).
- `crates/kernel/src/lib.rs` (`import`/`from_mesh_gl64`, `boolean*`, `union_all`, `validate`, `inspect`); manifold-rust 0.19.10 `Auto` dispatch -> `Exact` unless soup/self-intersecting operand -> `Robust`.
- UI: `act_combine` (`crates/app/src/lib.rs:2939`) = `selected_solid_names()` primary first, async >20k tris; error bucket `crates/app/src/lib.rs:2137–2145` turns every Boolean error containing `empty|solid|boolean|closed|manifold` into the generic sentence.

## Deliver (DR9-T2) — per rulings, aim for the DoD in PLAN.md
1. **Dragon + primitive booleans work.** For `dragon_repaired.stl` with box / cylinder (and merge, subtract; intersect too if cheap to probe): CLI `fettle run` exits 0, a result object exists and is exported; result is strict watertight and kernel-valid; self-intersection status honest. Per **D-F9-1**: attempt to resolve inherited intersections (e.g. cleanup / engine / repair path per RESEARCH.md); if the result still carries intersections inherited from the operand, return it **with an explicit honest note** (result line and JSON `notes`; default copy: `Note: the result inherits self-intersections from "dragon_repaired".` — UX may adjust); **never reject a clean operation for an inherited defect**; if the op introduces *new* self-intersections not present in the operands, still reject with a specific reason.
2. **Owlbear sphere case works.** `owl_sub5` (sphere r4 @ (−52.7,−13.8,12)) succeeds with a clean result (strict, kernel-valid, no new intersections) — use whatever RESEARCH.md shows works (e.g. cleanup on self-intersecting results, simplify/robust pass); if genuinely impossible, the failure must name the reason.
3. **Specific honest errors (D-F9-2).** Stop collapsing everything into "could not produce a valid solid": make the engine carry a stable reason (enum/code or structured error) and give the UI/CLI/JSON distinct messages, e.g.:
   - operand not a closed solid (named): `"Box 1" is not a closed solid — repair it first.` (keep/extend existing engine text);
   - result would self-intersect: `Subtract could not finish: the result would self-intersect. Nothing was changed.`;
   - kernel failure: `Subtract could not finish: the shape kernel could not handle this geometry. Nothing was changed.`;
   - empty result stays an honest success (`… → empty — nothing remains.`).
   (UX_DELTA.md §strings are normative if present; list the strings you shipped.)
4. **D-F9-4 repair honesty.** If RESEARCH.md shows an indexed self-intersection check is affordable at 500k–1.6M tris, wire it into `diagnose`/repair (and fix what repair can); if not, keep the skip but make the disclosure honest per RESEARCH + UX (e.g. a note when unchecked); do not silently claim a full check. Scope: only what the memo supports; note anything deferred.
5. **Tests** (unit/integration, synthetic meshes in-repo; no owner files): inherited-self-intersection case (tolerated + note, not rejected), new-self-intersection case (still rejected), owlbear-like kernel-output-intersection remediation, error-specificity for UI mapping (`map_engine_error`), note text in result line + JSON. Existing tests stay green.
6. **Gates you run (quote output):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `python3 scripts/check-license-headers.py`, `cargo xtask layers`, `python3 tools/verify/phase4/check_docs.py` (27/27), `cargo build --release -p fettle-cli -p fettle-app`, plus the scratch probes (`dragon_sub`, `dragon_cyl`, `dragon_merge`, `dragon_merge_far`, `owl_sub5` …) and your owlbear regression probes (`owl_sub`, `owl_sub2`, `owl_sub3`, `owl_sub4`, `owl_merge` still succeed).

## Standing orders
**Produce well-written, robust, and SECURE code.** Well-written: idiomatic, consistent with the repo, names say what things are, small cohesive units, no dead code, comments explain why. Robust: validate inputs, handle errors/edge cases/partial failure, no silent failures, clean up, include a test that would fail if the change regressed. SECURE: treat input as hostile, no string-built shell/SQL/HTML, no secrets in code/logs/commits, least privilege, safe defaults, OWASP Top 10, minimal deps.
**Iterate on the code to produce the best possible result.** The first working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run tests, review again — until a full pass finds nothing material. Report what each pass changed.

## Rules
- Owned paths: `crates/ops/**`, `crates/kernel/**`, `crates/repair/**`, `crates/scene/**`, `crates/app/**`, `crates/cli/**` (+ their tests). Do NOT touch `tools/verify/**` or `docs/**`. Commit incrementally, explicit paths, no push (intervening docs/test commits from siblings are expected — stack yours).
- Keep the working tree shippable after each commit (tests green). If a fix is large, split: policy/engine first, UI messages second, repair-check third.
- Scratch probes under `/home/sheppe/.hermes/cache/scratch/fettle-bool/engineer/`. Kill the app only by exact name (`pkill -x fettle-app`); no recursive deletes.
- Report **label/copy/geometry changes the tester must re-baseline** explicitly (all changed strings, JSON fields, new notes).

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <what changed per class: dragon, owlbear, errors, repair check; policy as implemented; note string>
FILES: <commits (hash + subject), files>
EVIDENCE: <probe results before/after with timings/tris/verdicts; gates; new tests>
CHANGES THE TESTER MUST RE-BASELINE: <strings/fields/behaviours>
QUESTIONS: <numbered + default>
NEXT: <what tester/UX should verify>
```
