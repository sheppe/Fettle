# Phase 3.7 — Kernel & Operations Robustness for Complex Models: CHARTER

**Date:** 2026-12-21 · **Baseline:** `e052bd7` (Phase 3.6 RESOLVED, pushed) · **Plan:** `docs/phase3-kernel/PLAN.md` (= `~/.hermes/plans/2026-12-21_152050-kernel-ops-complex-models.md`) · **Report:** `PHASE3_7_REPORT.md` (pending)

**Goal:** every operation (Simplify, Hollow, Cut, Emboss, Lithophane, Settle, Merge/Subtract/Intersect, Repair) succeeds on valid complex models (the 1.68M-tri owlbear and similar): watertight output, bounded time, live progress, working cancellation where feasible, honest failure only for genuinely invalid input.

## Owner rulings (D10, 2026-12-21 — recorded verbatim answers)

1. **Time budget:** "<60s would be great, but more is okay as long as there's visual feedback for the user."
2. **Percent indicators:** acceptable — "in fact I'd prefer percentage indicators in general over the existing timers" → percent wherever honestly measurable, timer secondary; never fake.
3. **Dependency:** "okay to add" `meshopt` (MIT) if the Phase 0 probe passes.
4. **Carve-out:** agreed — honest failures remain for genuinely degenerate input.
5. **Scope:** "kernel work" = **Fettle only** — `crates/kernel` (wraps manifold-rust 0.19.8) + `crates/repair`; no upstream manifold-rust changes.
6. **Quality bar (owner):** "robust, well-written, SECURE code" with iteration — no `unsafe`, no panics on hostile input, pinned deps with license verification, fuzz-tolerant parsing, clippy `-D warnings`.

## Phase 0 — BLOCKING gates (verdict-based)

| Gate | PASS criterion |
|---|---|
| P0-A corpus | every complex fixture (owlbear repaired, large_creature, bumpy guard fixture, high-genus, multi-shell, thin-wall) exists with `check_mesh.py` fact sheets; small fixtures committed, large in scratch with manifest |
| P0-B baseline matrix | every op × fixture cell classified (success/honest-fail/N-A + wall time + output watertight + volume change) in `tools/verify/results/phase3-kernel/baseline.json` + FINDINGS; matrix defines Phase 3 tickets |
| P0-C decimation probe | A1 verdict on the real owlbear (50% → strict watertight + ≤1% volume) **with control case** (`simplify_sloppy` must fail watertight) **and negative control** (wrong parameter convention must produce garbage); fallback chain (fast_qec → decimate+deep-repair → descope) each with the same protocol; A4 license/version verified |
| P0-D chunking/cancel | per-chunk cost ceiling (~≤2 s), cancel latency, chunked-vs-single-shot quality parity measured on the owlbear (folded into the P0-C prototype) |

**Exit:** all four verdicts written to `docs/phase3-kernel/RESEARCH.md` / results; reported to the owner; implementation (Phases 1–4) proceeds — owner pre-approved implementation with iteration ("Have the coding team implement the plan… I expect the coding team to iterate").

## Gates (Phases 1–4, from the plan)

- **G1** owlbear simplify 50% succeeds watertight + ≤1% volume within budget (≤60 s target; longer acceptable if feedback is live).
- **G2** cancellation works on every interruptible op, zero side effects, honest labels elsewhere.
- **G3** P0-B matrix re-run: every op succeeds on every valid corpus mesh; invalid-input cells still fail honestly.
- **G4** full regression green (workspace + harness + bench; docs PASS).

## Ownership & rails (unchanged)

- @software-engineer: `crates/**`; never edit `tools/verify/**`, `docs/**`, `README.md`; no push; no `unsafe`; clippy `-D warnings`; fmt; tests green; SPDX.
- @application-tester: `tools/verify/**` only; commit there; no multi-MB binaries committed; runtime-generate or scratch-copy fixtures; never write `/run/media`.
- @researcher: research + probes in scratch; memos committed under `docs/phase3-kernel/`.
- @ux-designer: copy in Phases 2/4 (percent + cancel UX, §13/§14, user guide, CHANGELOG); check_docs PASS.
- @coordinator: docs/status/team log/report; pushes from user-present turns; every quoted number from a command actually run.
