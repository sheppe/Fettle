# Phase 3.8 (phase3-fix7) — UX R1 baseline review: deep-repair busy card + cancel affordance

**Reviewer:** @ux-designer · **Ticket:** DR-T4 · **Baseline code:** `50f53db` (HEAD at capture `9b81392`, docs only) · **Owner fixture:** `/home/sheppe/.hermes/cache/scratch/fettle-deep-repair/owlbear_cub.stl` (1,599,871 tris, 77 MB, never committed) · **Desktop:** virtual display `:20` via `fettle-deep-repair/desk.sh`; window-only captures; black bottom-centre patch at 1280×800 is the known capture artefact.

**Contract delta:** [`UX_DELTA.md`](UX_DELTA.md) and `docs/phase3/ux.md` §16 (new contract + checks 67–71; no pinned string changed).

---

## 1. What this baseline review covers

- Deep repair on the owner file at `50f53db`: the busy card during `Deep repairing… {round}/{max} rounds · {elapsed:.1} s` (defect: **no cancel control at all** — neither `Cancel operation` nor `Cancel unavailable`), and the report dialog after the failing deep repair (`partially_repaired`, remaining issues, `Try deep repair (slower)` still offered).
- Existing contrast states: `Cancel operation` during an async Boolean/Simplify on a >50k-tri mesh; `Cancel unavailable` + tooltip `This operation cannot be cancelled.` during Hollow on the same mesh.

Screenshots saved under `docs/phase3-fix7/shots/r1-*.png` (list and captions appended below as captures complete).

## 2. What the fixed state should look like (acceptance sketch)

- During Repair and Deep repair: top-centre viewport progress card with spinner + pinned busy text + determinate/indeterminate bar + working 32 px accent-bordered **`Cancel operation`** on the right of row 1 (no tooltip), matching Boolean/Simplify; never blank, never `Cancel unavailable`.
- Deep repair bar = completed rounds / max rounds only; text remains exactly `Deep repairing… {round}/{max} rounds · {elapsed:.1} s`; no fake `%` and never 100 % while running.
- Clicking `Cancel operation` → optional transient `Cancelling…` if acknowledgement is not immediate → card gone, status `Cancelled. Scene unchanged.`, scene/digest/selection/undo unchanged, stale result discarded; report retry `Try deep repair (slower)` unchanged.
- If deep repair still fails: existing honest report wording (`Partially repaired`, remaining counts) stands; `Try deep repair (slower)` remains offered; no new "failed" copy.
- State table + checks 67–71 in [`UX_DELTA.md`](UX_DELTA.md) §4–§5.

## 3. Captures and findings (pending capture/append)

- Pending: `r1-deep-busy.png` (baseline defect), `r1-deep-report.png` (post-failure report), `r1-cancel-boolean-or-simplify.png` (`Cancel operation` contrast), `r1-cancel-unavailable.png` (Hollow `Cancel unavailable` contrast).
- Verdict line will be appended with the captured evidence: baseline **FAIL** (owner-reported gap confirmed), fixed-state target **PASS** criteria as above.
