# Phase 3.7 — TEAM LOG

## Kickoff — 2026-12-21

- Owner approved implementation of `docs/phase3-kernel/PLAN.md` with explicit quality bar: "robust, well-written, SECURE code… I expect the coding team to iterate on the code in order to produce the best possible implementation."
- Owner answered all four open questions (D10): ≤60 s target (longer OK with live feedback); percent indicators preferred over timers in general; `meshopt` approved pending probe; invalid-input carve-out agreed.
- Owner question answered: "kernel work" = Fettle repo only (`crates/kernel` wraps manifold-rust 0.19.8; `crates/repair` decimation); no upstream manifold-rust changes.
- Phase 0 dispatched: researcher (P0-C/A4 probe + A2 chunk measurements → `RESEARCH.md`), tester (P0-A corpus + P0-B baseline matrix), engineer (Phase 1 groundwork: `Decimator` trait extraction, zero behaviour change — the probe's winner drops in without rework).
- Coordinator note: plan's Phase 0 exit said "owner shown results before build work"; owner pre-approved implementation with iteration, so groundwork proceeds in parallel with the gates; all verdicts still reported here and in STATUS.

## Round 1 — @researcher → DONE (P0-C/A4 + A2) — commit `4ac6fc3`
- **A4 PASS:** `meshopt` 0.7.0 (MIT OR Apache-2.0, MSRV 1.87, maintained; FFI-over-C++ caveat — our code stays unsafe-free; pin `=0.7.0`). API conventions verified empirically (target_count = tris×3 indices; target_error relative to extents).
- **A1 FAIL (single-shot):** owlbear 50% in 1.5–3 s (vs ~250 s), volume 0.056% — but 387 nm edges / 12 nm verts / 321 dup faces; upstream meshoptimizer #699 ("output of simplification is not guaranteed manifold"). cleanup + deep repair leave 11 nm edges. All SimplifyOptions variants + multipass same class. fast_qec not on crates.io.
- **A2 PASS (timing/design):** chunked locked slabs K=12: per-chunk 57–162 ms, cancel latency ≤0.16 s, total 1.04×, quality parity — ready once quality gate passes.
- **Salvage identified:** post-surgical-dedupe defects are 6 boundary + 46 degree-4 balanced pinch edges + 16 nm verts (~0.006%) → targeted pinch repair probe dispatched to engineer (R2).

## Round 1 — @software-engineer → DONE (groundwork) — commit `60e223a`
- `Decimator` trait + `ToleranceDecimator` (bisection moved into kernel, legacy errors preserved), `KernelError::Cancelled`, hostile-input tests (170 workspace tests; coordinator re-ran kernel+repair suites 32/32 green).

## Round 1 — @application-tester → PARTIAL (P0-A/P0-B) — commit `ca5386e`
- P0-A complete (6 fixtures, fact sheets). P0-B 40/50 cells: success 29 / honest_fail 6 / n_a 5 / not_run 10 (owlbear ×8 + merges at budget cutoff; no fabricated results).
- **New Phase 3 tickets:** hollow fails on large_creature + high_genus (valid models); simplify destroys 94.5% volume on high_genus (thin walls); thin_wall hollow / bumpy emboss+settle are correct honest errors.
- Owlbear simplify cell = the salvage work in flight; remaining cells + merges to run at the committed HEAD in the next round.

## Coordinator decisions
- Descope NOT accepted yet — owner goal is success on valid models; salvage probe (bounded, gated) is the iteration path. If salvage fails its gates, descope recommendation goes to the owner.
- Baseline json schema note: cell statuses land in `baseline.json` as captured; matrix re-run (G3) after implementation lands.
