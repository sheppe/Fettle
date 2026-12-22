# Phase 3.7 — STATUS

**Baseline:** `e052bd7` · **Plan:** `PLAN.md` · **Charter:** `CHARTER.md` · **Report:** `PHASE3_7_REPORT.md` (pending)

## Gates

| Gate | Status | Evidence |
|---|---|---|
| P0-A corpus + fact sheets | ✅ PASS — 6 fixtures all strict watertight, sha256 + recipes in `corpus.json`; ≤2 MB committed under `tools/verify/corpus/complex/`, owlbear (84 MB) + high_genus/multi_shell/thin_wall scratch with regeneration recipe | tester `ca5386e` |
| P0-B baseline matrix (op × fixture) | 🟡 40/50 cells (run-budget cutoff): **success 29, honest_fail 6, n/a 5, not_run 10** (owlbear ×8 + 2 merge cells); every success independently watertight. **New tickets:** `hollow` fails on large_creature AND high_genus ("wall thickness too thick" — valid models failing); `simplify` on high_genus destroys 94.5% volume (thin-wall decimation); thin_wall hollow + bumpy emboss/settle are CORRECT honest errors (degenerate-ish input). Owlbear simplify in flight via salvage; remaining cells after engineer lands | tester `ca5386e` + `round1/FINDINGS.md` |
| P0-C decimation probe (A1/A4 + controls) | ✅ **PASS via salvage** — meshopt single-shot FAIL (387 nm edges) → surgical dedupe → pinch repair → owlbear **839,626 tris strict watertight, volume 0.0561%, drift 0.0000%, 4.65–4.72 s**; controls behave (no-repair fails; sloppy rejected); generality: noisy grid/bumpy 100k/60k/torus/multi_shell/large_creature all watertight; disclosed boundary: 0.5 mm-wall fixtures reject honestly | `RESEARCH.md` + engineer R2 |
| P0-D chunking/cancel measurements (A2) | ✅ PASS (K=12 slabs, cancel between chunks, percent progress wired) | `RESEARCH.md` + `5111367` |
| G1 simplify succeeds on owlbear within budget | ✅ **PASS** — final: 1,680,604→**837,836 tris** (−50.1%), **1 component**, watertight all-0, vol 0.0549%, CLI 22.48 s / UI 12.2 s, percent `Simplifying… X% · t s` → `100% · 11.7 s`, undo OK; P1+P2 fixed (`19e9970`,`aab57bd`) and re-verified (`d312de5`) | tester round 3 |
| G2 cancellation on interruptible ops | ✅ **PASS** — `simplify_cancel` 5/5: cancel at `6% · 0.1 s`, latency **2.00 ms**, `Cancelled. Scene unchanged.`, scene/digest/undo unchanged, 8.0 s stale window inert | tester `b46872a` |
| G3 matrix re-run all valid cells green | 🟡 **50/50 classified** (success 35, honest_fail 9, n_a 6, not_run 0). **Phase 3 tickets open: cut, emboss, hollow @owlbear; hollow @large_creature+high_genus; simplify vol @high_genus.** Correct honest fails: thin_wall hollow, bumpy emboss/settle | tester `d312de5` |
| G4 full regression | ✅ **PASS** (pre-ticket state) — 196 tests 0 fail, fmt/clippy/SPDX/license 82/82, check_docs 27/27, harness 44 cases 339/339 checks | tester `d312de5` |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @researcher | P0-C/A4 probe: meshopt verify + owlbear prototype + controls + fallbacks; chunk measurements (A2); `RESEARCH.md` | dispatched |
| 1 | @application-tester | P0-A corpus + P0-B baseline matrix; `baseline.json` + FINDINGS | dispatched |
| 1 | @software-engineer | Phase 1 groundwork: `Decimator` trait + tolerance impl behind it (zero behaviour change) + hostile-input tests | dispatched |
| 1 | @ux-designer | (Phase 2/4) percent + cancel copy | not yet dispatched |

## Owner rulings

D10 recorded in `CHARTER.md` (time budget, percent preference, meshopt approved, carve-out, Fettle-only scope, SECURE quality bar).
