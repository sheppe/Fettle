# Phase 3.8-fix 5 (phase3-fix12) — Independent verification (DR12-T3)

> **Status: IN PROGRESS — skeleton.** Baseline at `04166f8` in progress; after-fix section
> pending the engineer's DR12-T2 commit(s). No section below is final until the status
> line says DONE.
>
> Scope (PLAN D-F12-1…5, D-F12-3 right-sized): the empty-scene **Start a model** card gains
> a lithophane entry that opens the existing `Dialog::Lithophane` with its current defaults;
> the card re-lays out to fit it; `Cancel` returns to the card with the scene unchanged;
> `Create` with a valid PNG adds the object and the card disappears. **No** unrelated
> feature regression sweep, no fix7/8/9/10/11 gates (hygiene checks only).
>
> Evidence owner: `tools/verify/**`, this file. Independent of the engineer's diff:
> checks below derive from the owner request + PLAN D-F12-1…5 + `UX_DELTA.md`.

## 0. Deliverables

| Deliverable | Path | Status |
|---|---|---|
| This report | `docs/phase3-fix12/VERIFICATION.md` | PENDING (skeleton) |
| Baseline evidence | `tools/verify/results/phase3-fix12/baseline/` | PENDING |
| Harness cases `ui_fix18_*` | `tools/verify/ui_harness/src/fix18.rs` (+ `scenarios.rs`, `lib.rs`) | PENDING |
| Gate `tools/verify/phase3_fix12_gate.py` | `tools/verify/phase3_fix12_gate.py` (87-case expectation; fix8/9/10/11 counts 85→87) | PENDING |
| After-fix evidence | `tools/verify/results/phase3-fix12/after/` | PENDING |

## 1. Contract

TBD — owner request + D-F12-1…5 + `UX_DELTA.md` numbers (label, tooltip, card height,
row rects) + UX checks 91–93.

## 2. Baseline at `04166f8`

PENDING.

## 3. Harness cases `ui_fix18_*`

PENDING.

## 4. Gate `tools/verify/phase3_fix12_gate.py`

PENDING.

## 5. After-fix verification

PENDING.

## 6. Findings

| ID | Severity | Summary | Status |
|---|---|---|---|
| F12-1 | P2 (owner request) | Empty-scene **Start a model** card has no lithophane entry (only `Import a model…`, `Add primitive` chips, formats line); the feature is reachable only via `Modify ▸ Image to Lithophane…`. | OPEN at baseline `04166f8` — TBD after-fix |

## 7. Verdict

PENDING.
