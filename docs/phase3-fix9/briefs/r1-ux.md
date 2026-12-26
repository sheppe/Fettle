# R1 brief — @ux-designer — DR9-T3 boolean outcome/error contract + baseline

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `f8c042b`** (code identical to `552ec76`). Read `docs/phase3-fix9/PLAN.md` + `TEAM_LOG.md` first (rulings **D-F9-1…5**). Your R1 deliverables: **`docs/phase3-fix9/UX_DELTA.md`** (the contract — write the skeleton first, fill in as you measure), **`docs/phase3-fix9/UX_R1_REVIEW.md`** (baseline review), screenshots under `docs/phase3-fix9/shots/`; check additions to `docs/phase3/ux.md` §16 (next free numbers after 76 — this phase starts at **77**).

## Owner report (2026-12-26)
"Whenever I do the combine and subtract option, leaving the main model as the primary and the primitive not, I always get the message `Boolean could not produce a valid solid no output written`" — dragon head and owlbear, after repairing.

## Coordinator baseline at `f8c042b` (release CLI)
- `dragon_repaired.stl` (500,040 tris; bbox 0..102.58 × 0..200 × 0..132.95): **every** boolean fails in ~4.6 s — `boolean {subtract|merge} produced a self-intersecting result` — including a disjoint merge with a box 400 mm away (the repaired dragon mesh itself is flagged self-intersecting; `crates/ops/src/booleans.rs::finish` rejects `inspect.self_intersecting && !cleaned_applied`, cleanup only runs when `!strict_watertight`).
- `owlbear_repaired.stl` (1,600,010 tris; bbox x −65.03..−40.41, y −25.25..−2.44, z 0..22.86): box/cylinder/merge subtracts succeed; **sphere r4 at (−52.7,−13.8,12) fails** the same way (clean input, kernel output flagged).
- **The UI collapses all of it**: `crates/app/src/lib.rs:2137–2145` maps every Boolean error whose text contains `empty|solid|boolean|closed|manifold` to `Boolean: the boolean could not produce a valid solid. No output written.` — the owner's exact sentence; `docs/user-guide.md:86` documents that sentence.
- Scratch: `/home/sheppe/.hermes/cache/scratch/fettle-bool/` (fixtures `dragon_repaired.stl`, `owlbear_repaired.stl`, `dragon_head_1.stl`, probe scripts; pruned after ~24 h idle; source re-copy `/run/media/sheppe/Sheppe Storage/3D Objects/dragon head 1.stl`, `~/.hermes/attachments/Owlbear_Cub_01_32mm.stl`).
- Screen: `. /home/sheppe/.hermes/cache/scratch/fettle-bool/desk.sh` → `DISPLAY=:20` 1440×900 (bot screen; use it like in phase3-fix8). App: `./target/release/fettle-app --open <file>`; kill only `pkill -x fettle-app` (exact name, never a pattern kill).

## What to do this round (R1)
1. **Baseline on `:20` with the real pointer (owner's exact flow):** open `dragon_repaired.stl`, add a primitive (Add menu — Box), position it so it overlaps the model (dragon bbox above; numeric move dialog or drag as you did in earlier rounds), select the dragon **first** then the box (primary = dragon; check the selection summary/tooltip says so), `Combine ▸ Subtract` (async, 500k tris) → capture the busy state and the **generic red status message**; verify a11y text + pixels; confirm the scene is unchanged (dragon still the only object? box still there? mesh unchanged?). Save `shots/r1-baseline-*.png` and record in `UX_R1_REVIEW.md` (verdict FAIL at `f8c042b`, finding IDs **UX-9-1…** — e.g. generic message gives no cause / no clue whether the model or the primitive is the problem / whether re-running is safe). If you can also reproduce the owlbear sphere case in the UI (Sphere r4 at the given coordinates) do so; otherwise note it as CLI-evidenced.
2. **Write `UX_DELTA.md` — the contract (normative strings for the engineer):**
   - **Success:** current result line format (`Boolean: Subtract (2 operands) — "A" − "B" → "A" (1 object, N tris).`) stays. **D-F9-1 inherited-intersections note** — exact sentence when the result still carries self-intersections inherited from an operand (candidate: `Note: the result inherits self-intersections from "A".`), where it appears (appended to the result line? separate `Note:` line? JSON `notes[]` too?), and fit: measure against the status bar width in the app (does it wrap/truncate? alignment with existing `Note:` lines — see how 3MF/other notes are rendered in the status/console). State clearly what the user should understand: the operation succeeded, the mesh may still contain overlapping faces from the input, a slicer may or may not care, and repair won't fix it (if that's true per research — check `RESEARCH.md` when it lands: maybe repair CAN fix it; keep the wording aligned with what the team ships).
   - **Failure state table** (state → exact string → where shown → scene unchanged claim): 
     a. operand not a closed solid, named: e.g. `"Box 1" is not a closed solid — repair it before subtracting.` (verb by op, name the offending object);
     b. result would self-intersect: e.g. `Subtract could not finish: the result would self-intersect. Nothing was changed.`;
     c. kernel could not handle the geometry: e.g. `Subtract could not finish: the shape kernel could not handle this geometry. Nothing was changed.`;
     d. **empty result is not an error** — current line `Boolean: Subtract (2 operands) — "A" − "B" → empty — nothing remains.` stays (check how the app shows it);
     e. cancelled → `Cancelled. Scene unchanged.` (existing rule; the Boolean worker's cancel state is `Cancel unavailable`? check what the busy card shows for Boolean — if unchanged, note it).
     f. fallback for unknown engineering errors (honest, no raw Rust text): e.g. `Subtract could not finish. Nothing was changed.`
     Keep the house style: plain sentences, spaced em dash, sentence case, straight quotes, no `Error:`, no codes. Measure the strings in the status bar; flag any that truncate (propose shorter variants).
   - **D-F9-4 repair honesty (conditional):** repair skips the self-intersection check above 50,000 tris (`SELF_INTERSECTION_MAX_TRIS`); both repaired owner models report watertight while `self_intersections_checked=false`. Write BOTH branches: **(A)** if the engineer adds an affordable check (per RESEARCH.md): what the repair report shows when intersections are found/fixed (follow existing `Found N self-intersections (blocking)` vocabulary); **(B)** if the check stays skipped: where/how the app/CLI says so honestly (e.g. a short note in the repair report dialog or result line such as `Note: self-intersections were not checked for meshes above 50,000 triangles.`, plus JSON `self_intersections_checked:false`). Mark which branch applies once RESEARCH.md lands or the engineer reports; state your recommended default.
   - **Combine entry copy:** confirm the menu tooltip (`Subtract the other selected objects from the primary object ({name} − others).`) and how the user knows which is primary (selection order) — if a one-line clarification is warranted in the user guide only, note it for the writer; no new dialogs unless clearly needed.
   - **Acceptance checks for `docs/phase3/ux.md` §16:** add 77+ (boolean success + note state; specific error states; empty; repair unchecked disclosure if branch B). One line each, measurable (a11y label regex + colour/role), matching the existing 73–76 format.
3. Write `UX_R1_REVIEW.md` (baseline verdict, evidence with extents/a11y/pixels, shots list). Add checks 77+ to `docs/phase3/ux.md` §16 now if you are confident, or in R2 — say which.

## Constraints
- Owned paths: `docs/phase3/ux.md`, `docs/phase3-fix9/UX_*.md`, `docs/phase3-fix9/shots/**`. Do not edit code/tests/PLAN/TEAM_LOG/STATUS.
- Write the deliverables early (skeleton), patch results in as you go. If the vision endpoint is flaky, rely on a11y text and pixel probes and say so. Never claim what you did not observe (mark evidence level: pointer / harness / code / CLI).
- Commits: explicit paths, no push (`docs(phase3-fix9): UX delta + baseline review (R1)`); sibling commits will interleave; stack yours.
- The engineer is implementing in parallel; the R2 real-pointer review happens after its commits (`UX-9-*` closure + checks 77+, screenshots `r2-*.png`) — do not wait for it this round.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline verdict; contract: note string, error table, D-F9-4 branch recommendation>
FILES: <commits, shots>
EVIDENCE: <how you reproduced; a11y/pixels; string width measurements>
QUESTIONS: <numbered + default; mark any needing a coordinator ruling>
NEXT: <what R2 must verify>
```
