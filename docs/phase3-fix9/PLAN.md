# Phase 3.8-fix 2 (phase3-fix9) — Booleans on repaired models: the self-intersection rejection

> **Owner report (2026-12-26):** adding primitive shapes to models and doing **Combine ▸ Subtract** with the main model as primary and the primitive not — "I always get the message `Boolean could not produce a valid solid no output written`". Models: the **dragon head** and the **owlbear**, after repairing them.
> **Owner files (scratch copies only, never committed):** `/home/sheppe/.hermes/cache/scratch/fettle-bool/dragon_head_1.stl` (500,037 tris, sha256 `16f71859…f2fcb253`) and `…/Owlbear_Cub_01_32mm.stl` (1,599,871 tris, sha256 `36a599da…13df`); repaired derivatives `dragon_repaired.stl` (500,040 tris), `owlbear_repaired.stl` (1,600,010 tris). Source paths: `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`, `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`. Scratch is pruned after 24 h idle — re-copy if gone.
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; researcher explains; software-engineer implements; application-tester verifies independently; ux-designer owns the copy/contract; technical-writer documents.
> **Baseline pin:** `37e219b` (current `main`, release binaries current).

---

## Coordinator reproduction at `37e219b` (release CLI)

**Repaired inputs first:** `fettle repair dragon_head_1.stl -o dragon_repaired.stl` → exit 0, **3.49 s**, 500,040 tris, `repaired`, watertight, `kernel_valid=true`; `fettle repair Owlbear_Cub_01_32mm.stl --deep -o owlbear_repaired.stl` → exit 0, **23.39 s**, 1,600,010 tris, `repaired`, watertight, `kernel_valid=true`.

Boolean probes written as `fettle run` scripts (same engine path as the UI Combine menu: `Command::Boolean` → `exec_boolean` → `booleans::nary_boolean`; targets order = primary first, matching the app's `act_combine` where `selected_solid_names()` puts the primary first):

| Script | Operation on primary | Result |
|---|---|---|
| `dragon_sub` | dragon − Box 30³ @ (50,100,50) | **exit 1, ~4.7 s** — `error: command 3 (boolean): boolean subtract produced a self-intersecting result.` |
| `dragon_sub2` | dragon − Box 15³ @ (40,90,40) | exit 1, 4.7 s — same error |
| `dragon_cyl` | dragon − Cylinder r5 h30 @ (50,100,20) | exit 1, 4.7 s — same error |
| `dragon_merge` | dragon + Box 15³ @ (40,90,40) | exit 1, 4.6 s — `boolean merge produced a self-intersecting result.` |
| **`dragon_merge_far`** | **dragon + Box 10³ @ (400,400,0) — completely disjoint from the model** | **exit 1, 4.6 s — `boolean merge produced a self-intersecting result.`** |
| `dragon_sub_far` | dragon − Box 10³ @ (400,400,0) — disjoint | exit 1, 4.2 s — same |
| owl_sub | owlbear − Box 10³ @ (−52.7,−13.8,5) | exit 0 → 1,570,992 tris |
| owl_sub2 | owlbear − Box 20³ @ (−52.7,−13.8,5) | exit 0, 18.2 s → 675,358 tris |
| owl_sub3 | owlbear − Cylinder r4 h20 @ (−52.7,−13.8,2) | exit 0, 24.1 s → 1,525,270 tris |
| owl_sub4 | owlbear − Box 10³ @ (−52.7,−13.8,0) (flush with the base) | exit 0, 23.4 s → 1,504,840 tris |
| **`owl_sub5`** | **owlbear − Sphere r4 @ (−52.7,−13.8,12)** | **exit 1, 18.5 s — `boolean subtract produced a self-intersecting result.`** |
| owl_merge | owlbear + Box 10³ @ (−52.7,−13.8,5) | exit 0, 24.7 s → 1,570,984 tris |

(The owlbear box 10³ subtract in the first probe run also succeeded: 1,570,992 tris.)

**Two distinct failures, one symptom:**
1. **Dragon:** every boolean fails — including a **disjoint** merge, where nothing can intersect the new box. The result is flagged `self_intersecting` because the **repaired dragon mesh itself** is flagged by the kernel (`manifold_rust … has_self_intersections()`), and the flag carries through.
2. **Owlbear (clean input, booleans usually work):** some primitive placements (sphere r4 at z 8–12) produce a result the kernel reports as self-intersecting → rejected, although cleanup is never attempted.

**Why the owner always sees the same generic sentence:** `crates/app/src/lib.rs:2137–2145` maps every `Command::Boolean` error whose raw text contains `empty` / `solid` / `boolean` / `closed` / `manifold` to **"Boolean: the boolean could not produce a valid solid. No output written."** — the raw strings (`boolean subtract produced a self-intersecting result`, operand errors, kernel `NotClosed`, …) collapse into one message. (`docs/user-guide.md:86` even documents this copy.)

## Relevant code (already located — verify, don't assume)

- **The rejection point:** `crates/ops/src/booleans.rs::finish` — after the kernel result, `if !strict_watertight(&d) { cleanup_boolean_output(...) }`, then `inspect = fettle_kernel::inspect(&mesh)?; if inspect.self_intersecting && !cleaned_applied { return Err("… produced a self-intersecting result") }`. So cleanup is attempted **only** when the mesh is not strict watertight, and a tolerant-cleanup result skips the self-intersection rejection while a clean-topology-but-self-intersecting result is rejected. `crates/ops/src/cut.rs:61` shares `finish`.
- **Precedent in sibling ops:** `crates/ops/src/hollow.rs` (`input_self_intersecting(mesh)`; rejects only `inspect.self_intersecting && !inherited`) and `crates/ops/src/emboss.rs:785` tolerate self-intersections that were **already in the input**; `booleans.rs` has no such rule.
- **Kernel:** `crates/kernel/src/lib.rs` (`import` via `Manifold::from_mesh_gl64`, `boolean*`, `union_all`, `validate` = import-only, `inspect` = `has_self_intersections`). manifold-rust 0.19.10's `boolean()` uses `BooleanConfig::default_engine()` / `Auto` dispatch (`boolean3.rs::boolean_dispatch_full`): `Auto` scans both operands with `has_self_intersections` and routes self-intersecting operands to the **Robust** engine; `Exact` refuses soup. The robust engine takes `WindingRule` and `from_mesh_gl_robust` exists for soup imports.
- **Repair never checks large meshes:** `crates/geom/src/diagnose.rs:14–15` `SELF_INTERSECTION_MAX_TRIS = 50_000`, `SELF_INTERSECTION_MAX_PAIRS = 100_000`; `diagnose.rs:177` / `repair/src/topology.rs:133` skip `count_self_intersections` above 50k tris → both owner repair reports say `self_intersections_checked=false, self_intersections=0`, so the dragon's intersections (if real) are invisible to the user and to the Combine's auto-repair path (`exec_boolean` repairs operands only when `!strict_watertight`, which passes).
- **Repair's existing self-intersection handling** (`crates/repair/src/lib.rs:1278–1340`): merges overlapping shell groups via boolean union and re-diagnoses; only reachable when `diagnose` ran the check (≤50k tris). `cleanup_boolean_output` = `deep_repair_with_options` with default `RepairOptions` (`validate_with_kernel:false`).
- **UI path:** `act_combine` (`crates/app/src/lib.rs:2939`) uses `selected_solid_names()` (primary first), async worker above 20,000 combined tris; Combine menu tooltip: `Subtract the other selected objects from the primary object ({primary} − others).` Error mapping at `lib.rs:2137–2145`.

## Coordinator hypotheses (for the researcher to confirm or refute)

- **H1 (dragon):** `dragon_repaired.stl` genuinely contains intersecting triangle pairs — either pre-existing in the raw file or introduced by repair (fill patches? bowtie split offsets? the 0.01 mm thin walls?) — and `booleans::finish` rejects the result for an inherited defect, even when the boolean itself introduced nothing (disjoint merge). Whether the robust engine's output still carries them must be measured.
- **H2 (owlbear):** clean input, kernel output locally self-intersecting for some primitive placements (sphere r4 at z≈8–12 through thin head geometry); `finish` never tries `cleanup_boolean_output`/re-extraction for a strict-watertight-but-self-intersecting result.
- **H3 (honesty):** repair's 50k-triangle skip means "Repaired — watertight" is silent about unchecked self-intersections on the owner's 500k / 1.6M meshes; either the check becomes affordable with a spatial index, or the report/UI must say so honestly.
- **H4 (copy):** the UI collapses all boolean failures into one generic sentence; distinct honest messages are needed.

---

## Tickets

| Ticket | Owner | What |
|---|---|---|
| **DR9-T1** | @researcher | `docs/phase3-fix9/RESEARCH.md` — answer the questions in the next section; prove mechanisms by probe; recommend the fix per path with numbers (pairs, counts, timings, engine behaviour, cleanup outcomes). |
| **DR9-T2** | @software-engineer | **Booleans on real repaired models** (after research): dragon and owlbear boolean probes (subtract/merge/intersect, box/cylinder/sphere) succeed whenever an honest valid result exists; inherited self-intersections are handled per **D-F9-1** (resolve first, else return with an explicit honest note — never a silent clean claim, never a flat rejection for an inherited defect); *new* self-intersections are still rejected; distinct honest errors (**D-F9-2**); tests for each branch; repair-side detection per **D-F9-4** if research shows it is affordable and safe. |
| **DR9-T3** | @ux-designer | `docs/phase3-fix9/UX_DELTA.md` + reviews: copy contract for boolean outcomes — success with inherited-intersection note (if allowed), specific failure messages (operand not a closed solid (named), result would self-intersect, kernel failure), empty result wording (not an error), repair's "self-intersections not checked (mesh too large)" honesty; `docs/phase3/ux.md` §16 follow-up checks; baseline capture on `:20` of the generic message. |
| **DR9-T4** | @application-tester | `docs/phase3-fix9/VERIFICATION.md` + `tools/verify/results/phase3-fix9/**` + harness cases (`ui_fix15_*`): baseline at `37e219b` (scripts above via CLI; UI Combine Subtract dragon+box → the generic error on `:20`; owlbear sphere case), then after the fix: all owner probes succeed with strict/kernel-valid outputs and honest self-intersection status; genuine-bad results still rejected; specific error copy in UI/CLI/JSON; corpus/regression sweep (booleans on a corpus sample) no new failures; gates; harness 0 skipped; negative self-test (baseline fails the new checks). |
| **DR9-T5** | @technical-writer | Close-out docs after code freeze: `docs/user-guide.md` (Combining / booleans section + FAQ "Combining dirty meshes" + self-intersection notes), `CHANGELOG.md` `[Unreleased]`, `docs/phase3-fix9/CLOSEOUT.md`; `check_docs.py` 27/27. |

## Questions for DR9-T1 (researcher) — answer with evidence

1. **Dragon:** does `dragon_repaired.stl` contain intersecting triangle pairs? How many, where (by component/region), and were they in the **raw** `dragon_head_1.stl` or introduced by **repair** (compare raw, plain-repaired, deep-repaired; bisect repair passes if introduced)? Use `fettle_geom::count_self_intersections` (mind the 50k limit — write a scratch probe), `fettle_kernel::inspect` (`has_self_intersections`), and, if needed, locate the pairs geometrically. Are they genuine crossings or near-degenerate/touching triangle pairs (e.g. from the bowtie `split_pinch_vertices` inward offset, fill patches, or 0.01 mm thin walls)? Is `has_self_intersections` a true or false positive?
2. **Owlbear:** confirm the input is clean; localize the self-intersection(s) in the `owl_sub5` result (sphere r4 @ z=12): how many pairs, where; did the kernel introduce them (which engine ran — `Auto` scan → `Exact` vs `Robust`), and does `geom::diagnose` agree with manifold's flag?
3. **Remedies to measure on the failing cases:**
   - `fettle_repair::cleanup_boolean_output` on the result (deep repair; rounds, wall time, final `inspect`, `diagnose`);
   - `fettle_kernel::simplify` with small tolerance;
   - explicit engine choice (`BooleanEngine::Robust`, `WindingRule`; and `from_mesh_gl_robust` soup import) — does robust dispatch change the dragon outcome?
   - a real self-intersection repair for the dragon (e.g. detect + local remesh, or repair's overlapping-shell union); what would it cost at 500k / 1.6M tris?
   - the **inherited-vs-new** rule as used by `hollow.rs`/`emboss.rs` — what happens if `booleans::finish` applies it (can we tell inherited from new pairs reliably?)?
4. **Costs:** `has_self_intersections` (cached) on dragon/owlbear; `count_self_intersections` at 500k/1.6M with current limits and with a spatial index if you can prototype one; cleanup cost; current boolean times 4–25 s and a sensible wall budget.
5. **Surface map:** `nary_boolean` (UI Combine async >20k, `fettle combine`, `fettle run boolean`), `cut` (shares `finish`), `hollow`/`emboss` (tolerant precedent), repair's skip >50k; `map_engine_error` collapse (`lib.rs:2137–2145`) and CLI error text; JSON report fields.
6. **Recommendation (with numbers):** exact policy + code shape for D-F9-1/D-F9-2/D-F9-4, what still fails and with what message, performance impact on the 500k/1.6M owner flows.

## Rulings (coordinator, provisional — confirm after research)

- **D-F9-1 — Never block a boolean on an inherited defect; never hide a new one.** If an operand already carries self-intersections, the boolean must still run. Prefer resolving them (cleanup / repick engine / repair); if the output still carries *inherited* intersections, return the result with an **explicit honest note** in the result line/JSON/report (never presented as clean). If the operation introduces *new* self-intersections not explained by the operands, keep rejecting — with a specific reason.
- **D-F9-2 — Errors name the cause.** The UI/CLI/JSON must distinguish boolean failure states (operand not a closed solid — named; result would self-intersect; kernel failure; …) instead of one collapsed "could not produce a valid solid" message. Engine errors carry a stable reason code (not substring matching). Exact strings from @ux-designer.
- **D-F9-3 — General fix, no file special-casing.** Owner files never committed; synthetic fixtures for unit tests; scratch copies for verification.
- **D-F9-4 — Honest repair claim.** Repair currently skips self-intersection checking above 50k tris and still reports "watertight". If an indexed check is affordable on 500k–1.6M meshes, check (and fix where possible) in repair; if not, the report/UI must say self-intersections were not checked for this mesh size (UX wording).
- **D-F9-5 — Verification on fresh input.** Both owner models through CLI and the real UI Combine (async >20k) with at least box, cylinder and sphere; all three ops; output strict watertight + kernel valid; self-intersection status honest; no regression on cases that pass today; corpus boolean sample; harness 0 skipped; gates; negative self-test.

## Invariants

- Never return or save a silently invalid mesh; never claim clean when it isn't; never reject an honest operation because of a pre-existing, inherited defect.
- Deterministic; bounded; no partial scene changes on failure; UI mutations only through commands; core crates stay UI-free (`cargo xtask layers`).
- Owner files never committed; tests use synthetic meshes; all existing gates stay green; SPDX headers on new files.

## Definition of done

1. On the repaired dragon and owlbear scratch copies: subtract/merge/intersect with box / cylinder / sphere primitives create a result object (CLI exit 0 / UI result), output strict watertight + kernel valid; self-intersection status reported honestly (zero, or explicit inherited note per D-F9-1).
2. The UI Combine on `:20` no longer shows the generic "could not produce a valid solid" for these flows; failure states show their specific reasons (D-F9-2); a genuine no-result/failure still changes nothing and says so honestly.
3. Repair/report honesty for unchecked large-mesh self-intersections resolved per D-F9-4 (checked or disclosed).
4. No regressions: `cargo fmt --check`, clippy `-D warnings`, `cargo test --workspace`, SPDX, layers, `check_docs.py` 27/27, `phase3_fix9_gate.py` PASS + negative self-test, harness fully runnable/green (0 skipped), corpus boolean sample no new failures.
5. Tester 0 open P0/P1; UX PASS; docs updated; `STATUS.md`.

## Rounds

- **R1** — researcher memo (T1) + engineer implementation (T2) + tester baseline/plan/harness (T4) + ux baseline/delta (T3), in parallel.
- **R2** — independent verification + UX real-pointer review; fix round for findings.
- **R3** — close-out docs (T5) + STATUS + final gate.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/ops/**`, `crates/kernel/**`, `crates/repair/**`, `crates/scene/**`, `crates/app/**`, `crates/cli/**` (tests with code) — not `tools/verify/**`, not `docs/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix9/VERIFICATION.md` |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix9/UX_*.md`, `docs/phase3-fix9/shots/**` |
| @researcher | `docs/phase3-fix9/RESEARCH.md` |
| @technical-writer | `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix9/CLOSEOUT.md` |
| @coordinator | `docs/phase3-fix9/{PLAN,TEAM_LOG,STATUS}.md`, `docs/phase3-fix9/briefs/**`, commits |
