# Phase 3.7 — STATUS

**Baseline:** `e052bd7` · **Plan:** `PLAN.md` · **Charter:** `CHARTER.md` · **Report:** `PHASE3_7_REPORT.md` (pending)

## Gates

| Gate | Status | Evidence |
|---|---|---|
| P0-A corpus + fact sheets | ✅ PASS — 6 fixtures all strict watertight, sha256 + recipes in `corpus.json`; ≤2 MB committed under `tools/verify/corpus/complex/`, owlbear (84 MB) + high_genus/multi_shell/thin_wall scratch with regeneration recipe | tester `ca5386e` |
| P0-B baseline matrix (op × fixture) | 🟡 40/50 cells (run-budget cutoff): **success 29, honest_fail 6, n/a 5, not_run 10** (owlbear ×8 + 2 merge cells); every success independently watertight. **New tickets:** `hollow` fails on large_creature AND high_genus ("wall thickness too thick" — valid models failing); `simplify` on high_genus destroys 94.5% volume (thin-wall decimation); thin_wall hollow + bumpy emboss/settle are CORRECT honest errors (degenerate-ish input). Owlbear simplify in flight via salvage; remaining cells after engineer lands | tester `ca5386e` + `round1/FINDINGS.md` |
| P0-C decimation probe (A1/A4 + controls) | ✅ **PASS via salvage** — meshopt single-shot FAIL (387 nm edges) → surgical dedupe → pinch repair → owlbear **839,626 tris strict watertight, volume 0.0561%, drift 0.0000%, 4.65–4.72 s**; controls behave (no-repair fails; sloppy rejected); generality: noisy grid/bumpy 100k/60k/torus/multi_shell/large_creature all watertight; disclosed boundary: 0.5 mm-wall fixtures reject honestly | `RESEARCH.md` + engineer R2 |
| P0-D chunking/cancel measurements (A2) | ✅ PASS (K=12 slabs, cancel between chunks, percent progress wired) | `RESEARCH.md` + `5111367` |
| G1 simplify succeeds on owlbear within budget | ✅ PASS (functional, 2 defects found) — CLI 20.35 s / UI op 10.80 s, 1,680,604→839,630 tris, watertight all-0 diagnostics, vol 0.0557%, **percent `Simplifying… X% · t s`**, undo OK; **fixes in flight**: P1 raw-input guard bypass, P2 27-shell fragmentation | tester `b46872a` + engineer R3 |
| G2 cancellation on interruptible ops | ✅ PASS — `simplify_cancel` 5/5: cancel at `6% · 0.1 s`, latency **2.00 ms**, `Cancelled. Scene unchanged.`, scene/digest/undo unchanged, 8.0 s stale window inert | tester `b46872a` |
| G3 matrix re-run all valid cells green | 🟡 47/50 cells (success 32, honest_fail 9, n_a 6, not_run 3): **owlbear new tickets — hollow, cut (non-watertight part), emboss (self-intersecting) fail**; settle + simplify + merge_creature success | tester `b46872a` |
| G4 full regression | 🟡 189 tests, fmt/clippy/SPDX clean at `5111367`; final at round-2 HEAD pending | engineer + tester |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @researcher | P0-C/A4 probe: meshopt verify + owlbear prototype + controls + fallbacks; chunk measurements (A2); `RESEARCH.md` | dispatched |
| 1 | @application-tester | P0-A corpus + P0-B baseline matrix; `baseline.json` + FINDINGS | dispatched |
| 1 | @software-engineer | Phase 1 groundwork: `Decimator` trait + tolerance impl behind it (zero behaviour change) + hostile-input tests | dispatched |
| 1 | @ux-designer | (Phase 2/4) percent + cancel copy | not yet dispatched |

## Owner rulings

D10 recorded in `CHARTER.md` (time budget, percent preference, meshopt approved, carve-out, Fettle-only scope, SECURE quality bar).
