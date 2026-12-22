# Phase 3.7 — STATUS

**Baseline:** `e052bd7` · **Plan:** `PLAN.md` · **Charter:** `CHARTER.md` · **Report:** `PHASE3_7_REPORT.md` (pending)

## Gates

| Gate | Status | Evidence |
|---|---|---|
| P0-A corpus + fact sheets | ⏳ dispatched | — |
| P0-B baseline matrix (op × fixture) | ⏳ dispatched | — |
| P0-C decimation probe (A1/A4 + controls) | 🟡 **A1 FAIL single-shot** (meshopt 0.7.0: owlbear 50% in 1.5–3 s, volume 0.056%, but 387 nm edges/12 nm verts/321 dups — upstream #699; cleanup+deep-repair can't close; controls all behaved) — **salvage probe dispatched** (targeted pinch repair: 46 deg-4 pinch edges + 6 boundary + 16 nm verts ≈ 0.006% defects) | `RESEARCH.md` `4ac6fc3` |
| P0-D chunking/cancel measurements (A2) | ✅ timing/cancel design PASS (K=12 slabs: per-chunk 57–162 ms, cancel ≤0.16 s, total 1.04×, quality parity) — reusable once A1-class quality exists | `RESEARCH.md` |
| G1 simplify succeeds on owlbear within budget | ⏳ | — |
| G2 cancellation on interruptible ops | ⏳ | — |
| G3 matrix re-run all valid cells green | ⏳ | — |
| G4 full regression | ⏳ | — |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @researcher | P0-C/A4 probe: meshopt verify + owlbear prototype + controls + fallbacks; chunk measurements (A2); `RESEARCH.md` | dispatched |
| 1 | @application-tester | P0-A corpus + P0-B baseline matrix; `baseline.json` + FINDINGS | dispatched |
| 1 | @software-engineer | Phase 1 groundwork: `Decimator` trait + tolerance impl behind it (zero behaviour change) + hostile-input tests | dispatched |
| 1 | @ux-designer | (Phase 2/4) percent + cancel copy | not yet dispatched |

## Owner rulings

D10 recorded in `CHARTER.md` (time budget, percent preference, meshopt approved, carve-out, Fettle-only scope, SECURE quality bar).
