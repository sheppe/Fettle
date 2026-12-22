# Phase 3.7 — STATUS

**Baseline:** `e052bd7` · **Plan:** `PLAN.md` · **Charter:** `CHARTER.md` · **Report:** `PHASE3_7_REPORT.md` — **RESOLVED (AGENT-VERIFIED)**

## Gates

| Gate | Status | Evidence |
|---|---|---|
| P0-A corpus + fact sheets | ✅ PASS — 6 fixtures all strict watertight, sha256 + recipes in `corpus.json`; ≤2 MB committed under `tools/verify/corpus/complex/`, owlbear (84 MB) + high_genus/multi_shell/thin_wall scratch with regeneration recipe | tester `ca5386e` |
| P0-B baseline matrix (op × fixture) | 🟡 40/50 cells (run-budget cutoff): **success 29, honest_fail 6, n/a 5, not_run 10** (owlbear ×8 + 2 merge cells); every success independently watertight. **New tickets:** `hollow` fails on large_creature AND high_genus ("wall thickness too thick" — valid models failing); `simplify` on high_genus destroys 94.5% volume (thin-wall decimation); thin_wall hollow + bumpy emboss/settle are CORRECT honest errors (degenerate-ish input). Owlbear simplify in flight via salvage; remaining cells after engineer lands | tester `ca5386e` + `round1/FINDINGS.md` |
| P0-C decimation probe (A1/A4 + controls) | ✅ **PASS via salvage** — meshopt single-shot FAIL (387 nm edges) → surgical dedupe → pinch repair → owlbear **839,626 tris strict watertight, volume 0.0561%, drift 0.0000%, 4.65–4.72 s**; controls behave (no-repair fails; sloppy rejected); generality: noisy grid/bumpy 100k/60k/torus/multi_shell/large_creature all watertight; disclosed boundary: 0.5 mm-wall fixtures reject honestly | `RESEARCH.md` + engineer R2 |
| P0-D chunking/cancel measurements (A2) | ✅ PASS (K=12 slabs, cancel between chunks, percent progress wired) | `RESEARCH.md` + `5111367` |
| G1 simplify succeeds on owlbear within budget | ✅ **PASS** — final: 1,680,604→**837,836 tris** (−50.1%), **1 component**, watertight all-0, vol 0.0549%, CLI 22.48 s / UI 12.2 s, percent `Simplifying… X% · t s` → `100% · 11.7 s`, undo OK; P1+P2 fixed (`19e9970`,`aab57bd`) and re-verified (`d312de5`) | tester round 3 |
| G2 cancellation on interruptible ops | ✅ **PASS** — `simplify_cancel` 5/5: cancel at `6% · 0.1 s`, latency **2.00 ms**, `Cancelled. Scene unchanged.`, scene/digest/undo unchanged, 8.0 s stale window inert | tester `b46872a` |
| G3 matrix re-run all valid cells green | ✅ **PASS — 50/50: 40 success, 4 honest_fail (carve-outs only: bumpy emboss+settle, thin_wall hollow, high_genus hollow proven impossible), 6 n_a (lithophane)**; tickets verified: cut 867,834 watertight; emboss 1,680,728; hollow 3,361,208 + 9,210; high_genus simplify 128,112 (−1.9%, vol 0.0%) | tester `0dd130a` |
| G4 full regression | ✅ **PASS at `f6068d3`** — 201 tests 0 fail; fmt/clippy/license/SPDX 82/82; check_docs 27/27; harness **48 cases / 355/355 checks** (golden updated to 1,300/34,313.644; 4 new T4.1 complex-op UI cases: cut 0.42 s, emboss 0.48 s, hollow 0.89 s, settle 3.59 s on 81,920-tri multi_shell) | tester `f4194bd` |

## Rounds

| Round | Role | Task | Status |
|---|---|---|---|
| 1 | @researcher | P0-C/A4 probe: meshopt verify + owlbear prototype + controls + fallbacks; chunk measurements (A2); `RESEARCH.md` | ✅ `4ac6fc3` |
| 1 | @application-tester | P0-A corpus + P0-B baseline matrix; `baseline.json` + FINDINGS | ✅ `ca5386e` (40/50) |
| 1 | @software-engineer | Phase 1 groundwork: `Decimator` trait + tolerance impl behind it (zero behaviour change) + hostile-input tests | ✅ `60e223a` |
| 2 | @software-engineer | Task A salvage probe PASS + Task B meshopt/pinch/progress/cancel landed | ✅ `0c129a5`, `6e9d2ae`, `5111367` |
| 2 | @ux-designer | §14 percent/cancel spec, checks 63–66, 58/61 amended | ✅ `ee2a3b1` |
| 2 | @application-tester | G1/G2 verified, matrix 47/50, 2 defects | ✅ `b46872a` |
| 3 | @software-engineer | P1 input guard + P2 orphan fragments | ✅ `19e9970`, `aab57bd` |
| 3 | @application-tester | P1/P2 verified, matrix 50/50, P3 ruling (not a defect) | ✅ `d312de5` |
| 4 | @software-engineer | T3.1–T3.4 tickets (cut/emboss/hollow/simplify) | ✅ `980a00a`,`a0c2692`,`3a02677`,`f0a9e7c` |
| 4 | @application-tester | Tickets re-verified, matrix 40/4/6, golden drift noted | ✅ `0dd130a` |
| 5 | @application-tester | Golden update + T4.1 complex UI cases + final harness | ✅ `f4194bd` |
| 3 | @ux-designer | Docs for ticket fixes (CHANGELOG/user-guide/release notes) | ✅ `85a7d3f` |

## Owner rulings

D10 recorded in `CHARTER.md` (time budget, percent preference, meshopt approved, carve-out, Fettle-only scope, SECURE quality bar).
