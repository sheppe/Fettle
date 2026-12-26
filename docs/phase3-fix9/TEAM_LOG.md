# Phase 3.8-fix 2 (phase3-fix9) — TEAM_LOG

## 2026-12-26 — Scope (owner report)

- **Owner report:** adding primitive shapes to repaired models and doing **Combine ▸ Subtract** (main model primary, primitive not) always shows `Boolean could not produce a valid solid. No output written.` Models: **dragon head** and **owlbear** (owner wrote "own bear"), after repairing them. Owner asked for a plan first ("then we'll have the coding group look at it").
- **Coordinator reproduction at `37e219b`** (release CLI; scratch `/home/sheppe/.hermes/cache/scratch/fettle-bool/`): repaired copies `dragon_repaired.stl` (500,040 tris, 3.49 s) and `owlbear_repaired.stl` (1,600,010 tris, `--deep` 23.39 s); `fettle run` probes:
  - **Dragon:** every boolean fails exit 1 in ~4–5 s with `boolean {subtract|merge} produced a self-intersecting result.` — including a **disjoint merge** (Box 10³ at (400,400,0)) → the flag belongs to the repaired dragon itself.
  - **Owlbear:** subtract/merge succeed for box 10/20, cylinder r4, box flush at z=0 (12.8–24.7 s, results 675k–1.57M tris); **sphere r4 @ (−52.7,−13.8,12) fails** with `boolean subtract produced a self-intersecting result.` (18.5 s) — a clean input with a kernel-output intersection case.
  - **UI collapse:** `crates/app/src/lib.rs:2137–2145` maps every Boolean error containing empty/solid/boolean/closed/manifold to the single generic sentence the owner sees.
- **Code located:** `crates/ops/src/booleans.rs::finish` rejects `inspect.self_intersecting && !cleaned_applied` (cleanup only when `!strict_watertight`; `cut.rs:61` shares `finish`); `hollow.rs`/`emboss.rs` tolerate inherited self-intersections (`input_self_intersecting`) — no such rule in booleans; `geom/diagnose.rs` skips self-intersection checks above 50k tris (`SELF_INTERSECTION_MAX_TRIS`), so repair reports `self_intersections_checked=false` on both owner models; manifold-rust `Auto` dispatch routes self-intersecting operands to its Robust engine; `act_combine` uses `selected_solid_names()` with the primary first.
- **Hypotheses recorded in PLAN.md** (H1 dragon input truly self-intersecting / inherited; H2 owlbear kernel-output intersections never cleaned; H3 repair silently skips the check on big meshes; H4 generic error copy) — for DR9-T1.
- **Rulings (provisional):** D-F9-1 never block a boolean on an inherited defect / never hide a new one; D-F9-2 errors name the cause (stable reason, UX copy); D-F9-3 general fix, no file special-casing; D-F9-4 honest repair claim about unchecked self-intersections (>50k); D-F9-5 fresh-input verification on both models via CLI + real UI.
- **Status:** PLAN.md + TEAM_LOG.md committed; plan presented to owner (policy D-F9-1 flagged).

## 2026-12-26 — R1 dispatched (owner go; `goal-coding-team`)

- Owner: "go ahead and dispatch the coding group using /goal-coding-team to guide them" + reminder to use the **virtual screen** (`:20`) for testing — `desk.sh` lives in the scratch dir, tester/UX briefs carry it.
- **Briefs committed** (`a5896e4`, `docs/phase3-fix9/briefs/`): `r1-researcher.md` (DR9-T1), `r1-engineer.md` (DR9-T2), `r1-tester.md` (DR9-T4), `r1-ux.md` (DR9-T3). Sessions resumed (same profiles/models/launch flags): researcher `local-6f248e3e…`, software-engineer `local-f8c50a50…`, application-tester `local-3ea125d3…`, ux-designer `local-1d5cc614…`.
- Scratch `fettle-bool/`: fixtures + 12 probe scripts + `logs/r1-*.log`; all four started clean (logs growing, no credential errors).

## 2026-12-26 — UX R1 collected (`ee41b87`) + rulings D-F9-6…10

- **@ux-designer R1 DONE** — `ee41b87` `docs(phase3-fix9): UX delta + baseline review (R1)`: `UX_DELTA.md` (contract: success line unchanged; inherited note `Note: the result inherits self-intersections from "{name}".` as separate CLI line / JSON `extra_lines`+`notes[]` / amber non-modal app note banner; failure table a/b/c/d/e/f with sentence + stable reason codes; D-F9-4 Branch A/B; measurements), `UX_R1_REVIEW.md`, 15 `shots/r1-*.png`, `docs/phase3/ux.md` §16 checks **77–82**; `check_docs` 27/27.
- **Baseline verdict FAIL at `f8c042b`** (real pointer, `:20`, both owner models): **UX-9-1** (P1) generic collapsed sentence is a dead end; **UX-9-2** (P1) inherited defect rejects every dragon boolean incl. disjoint merge; **UX-9-3** (P1) repair says watertight while `self_intersections_checked=false` on both models. Passes: Combine entry clarity (primary tag/tooltip/status), busy card + `Cancel operation`, error pill + banner rendering.
- **Rulings D-F9-6…10 recorded in `RULINGS.md`** (coordinator): D-F9-6 note placement approved as contracted (banner; fallback only if materially invasive, engineer flags); D-F9-7 D-F9-4 default **Branch B** unless RESEARCH proves affordable indexed check; D-F9-8 failure copy approved incl. shortened `… the kernel could not handle this geometry. Nothing was changed.`; D-F9-9 reason codes `operand_not_closed` / `self_intersecting_result` / `kernel_rejected_geometry` / `boolean_failed`; D-F9-10 `fettle combine` CLI joins the reason mapping + notes this round if cheap.
- **Still running:** @researcher (DR9-T1; `RESEARCH.md` skeleton only so far), @software-engineer (DR9-T2; `crates/kernel` touched, `crates/cli/examples/` new), @application-tester (DR9-T4; harness/gate scripts in progress, `VERIFICATION.md` started).

## 2026-12-26 — Researcher R1 collected (`ff22e16`) — both owner cases are inherited self-intersections

- **@researcher DONE** — `ff22e16` `docs(phase3-fix9): researcher root-cause memo (DR9-T1)`, `RESEARCH.md` 56 KB:
  - **Dragon:** raw `dragon_head_1.stl` already contains **1,401 intersecting triangle pairs** (12 clusters, 1,390 in the upper-middle region; ordinary crossings, not touching/near-parallel); plain, deep and every intermediate pass keep exactly 1,401; every dragon boolean result carries exactly those 1,401 (match 1401/1401). `has_self_intersections=true` is a **true positive**.
  - **Owlbear:** raw **785** pairs; repair **adds** more (fill +234, bowtie +54, pinch +15 → normal 1,037, deep 1,055); `owl_sub5` result has exactly the 1,055, 0 new. It fails while other owl probes pass only because `finish` runs cleanup (and so sets `cleaned_applied`, bypassing the rejection) only for non-strict outputs — `owl_sub5`'s output is already strict.
  - **Engine:** Fettle uses `BooleanConfig::default_engine()` = **Exact** (never Auto/Robust).
  - **Remedies:** cleanup removes nothing (dragon 0.98 s unchanged; owl flips the sphere cavity shell → volume 4,110.054→4,646.048, +2×sphere); simplify never clears; explicit **Robust**+cleanup fixes dragon (0 pairs, strict, volume −5.42 mm³, 17–18 shells, 8–12 s) but breaks owlbear (boundary 319/degenerate 179; cleanup → wrong volume, ≥100 pairs).
  - **Costs:** BVH self-intersection check 2.91–2.98 s at 500k, 6.23–6.33 s at 1.6M; kernel `has_self_intersections` 0.05 s (dragon) / 0.57–0.94 s (owl).
  - **Also found:** `fettle combine` on dragon+box writes the output and prints watertight/`notes: []` while the result carries the 1,401 inherited pairs (D-F9-10 surface gap).
  - **Recommendations:** D-F9-1 §6.1 (inherited flags + pair-containment check + UX note; no cleanup for strict self-intersecting; keep Exact); D-F9-2 §6.2 typed reasons; D-F9-4 §6.3 **Branch A** (gate raised bound behind a diagnostics option; fix `deep.rs:562–566` thin-wall gate; report residual honestly; never `Repaired` with residue). Ranked options table §6.4.
- **Rulings D-F9-11…13 recorded** (adopt §6.1/§6.2 mechanics; follow-up finding for repair-introduced pairs); D-F9-4 branch pending owner confirmation (Branch A changes owner-visible repair verdicts on both models).
- Still running: @software-engineer (diff in progress: kernel, ops/booleans, app, scene, repair incl. cavity-preserving cleanup), @application-tester (harness/gate/corpus scripts + VERIFICATION.md).

- **D-F9-4 branch:** coordinator asked the owner (Branch A honest-check vs Branch B disclosure) — **no reply in 10 min** → standing default **D-F9-14: Branch B this phase**, matching the engineer's in-progress implementation; Branch A + repair quality queued as the next phase candidate (recorded in RULINGS.md).

