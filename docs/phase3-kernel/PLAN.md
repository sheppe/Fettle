# Phase 3.7 — Kernel & Operations Robustness for Complex Models: Implementation Plan

> **For Hermes:** Use the Fettle team-roster protocol (coordinator + @software-engineer / @ux-designer / @application-tester / @researcher) to execute this plan phase-by-phase. Gate evidence = independent verification only. **Plan-only until the owner's go-ahead — no implementation before then.**

**Goal:** Make **every operation** (Simplify, Hollow, Cut, Emboss, Lithophane, Settle, Merge/Subtract/Intersect, Repair) succeed on **complex real-world models** (the 1.68M-tri owlbear and similar), producing watertight output within bounded time, with live progress, working cancellation where feasible, and honest failures reserved for genuinely invalid input.

**Architecture:** Keep manifold-rust as the geometric kernel. Replace the tolerance-based decimation path (the known failure: `Manifold::simplify(tolerance)` breaks watertightness on organic meshes) with a topology-preserving triangle-mesh decimator + re-weld + the existing strict-watertight gate; drive long operations in chunks so they gain real progress reporting and cancellation tokens. Fix per-operation robustness gaps discovered by a baseline matrix run against a complex-model corpus.

**Tech Stack:** Rust, manifold-rust 0.19.8 (pinned), candidate decimator: `meshopt` (MIT, vertex-locked simplify with target index count) — to be verified in Phase 0, not assumed; egui/eframe 0.37 UI; existing async worker + BusyKind infra.

**Owner answers (recorded 2026-12-21):** time budget — ≤60 s target for the owlbear 50% simplify, longer acceptable **if** live visual feedback is shown; **percent indicators preferred over elapsed timers in general** (use percent wherever it can be measured honestly); `meshopt` dependency approved if the probe passes; invalid-input carve-out confirmed. **Scope (owner question):** all work lands inside the Fettle repo — `crates/kernel` (wraps manifold-rust 0.19.8), `crates/repair`, `crates/app`; no upstream manifold-rust changes are required.

---

## Why this plan exists (verified facts, 2026-12-21)

- Owner: "I want all of these operations to work on all models, including complex models." Simplify on the owlbear currently ends in an honest failure after ~250 s.
- `crates/kernel/src/lib.rs:161-165`: `simplify(mesh, tolerance)` wraps manifold-rust 0.19.8 `Manifold::simplify(tolerance)` — a tolerance-based clustering decimation with **no topology guarantee** on organic/high-frequency meshes.
- `crates/repair/src/simplify.rs` (233 lines): `simplify_to_target` bisects the tolerance to hit a triangle target; guards volume ≤1% and (Phase 3.6) strict watertightness with one bounded `cleanup_boolean_output` pass; else honest failure `Could not simplify: the simplified mesh was not watertight — the original mesh is unchanged.`
- Tester evidence (round 3): repaired owlbear 1,680,604 tris @ 50% → decimation + cleanup cannot reach strict watertightness → honest error; UI stayed responsive (95,754 steps, max 17.9 ms) throughout.
- Kernel ops are monolithic with no interruption hooks → `Cancel unavailable`; no progress callback → elapsed-only busy text (D9, Phase 3.6).
- Booleans (merge owlbear + base) and deep repair already succeed at this scale (Phase 3.2 evidence). What *else* fails on complex models is not yet measured — that is what Phase 0-B establishes.

## Assumptions to gate (Phase 0 is blocking; no estimates are scheduled against these)

| # | Assumption | Gate |
|---|---|---|
| A1 | `meshopt::simplify` (MIT, vertex locks, topology-preserving on watertight welded input) decimates the owlbear 50% to a mesh that re-welds **strict-watertight** with volume error ≤1% | P0-C |
| A2 | Chunked locked decimation yields bounded work units (≤ ~2 s) suitable for progress + cancellation without violating the ≤1% volume / watertight quality bar | P0-D |
| A3 | Hollow / Cut / Emboss / Settle have real success gaps on complex meshes (scope unknown) | P0-B |
| A4 | `meshopt` current release is MIT-licensed, maintained, and integrates without license conflicts | P0-A/P0-C |

---

## Phase 0 — BLOCKING: corpus, baseline matrix, decimation feasibility (no build work)

**Verdict-based, not activity-based. If P0-C fails, the plan proceeds with the named fallback; if all fallbacks fail, Phase 3.7 descopes to per-op robustness only and the owner is told what Simplify loses.**

### P0-A · Corpus assembly (@coordinator + @researcher)

- Files: `corpus/real/` already holds owner-real fixtures (owlbear copy, `large_creature.stl`); add scratch copies only, never write `/run/media`.
- Repo `corpus/` is bench-grade; for Phase 3.7 create `tools/verify/corpus/complex/` with: `owlbear_repaired.stl` (deep-repair of the owner file, sha256 `ce6ab958…` exists at `~/.hermes/cache/scratch/fettle-p36/Owlbear_fixed.stl`), `bumpy_noisy_50k.stl` (the Phase 3.6 guard fixture, ratio-0.4-breaks case), `high_genus_100k.stl`, `multi_shell_80k.stl`, `thin_wall_40k.stl`, `large_creature.stl`. Every fixture gets a `check_mesh.py --json` fact sheet (watertight, boundary, volume). Note: `gitignore` protects generated STL outputs; corpus STLs are small enough to commit or reference by path — decide and record.

### P0-B · Baseline matrix: every op × complex corpus (@application-tester)

- For each op in {Simplify 50%, Hollow 1mm, Cut Z-midplane, Emboss "F" 1mm, Lithophane default, Settle Auto, Merge with base, Repair, Deep Repair} × each corpus mesh: run the app/CLI path at HEAD `e052bd7`, record **success / honest-fail + wall time + output watertight + volume change** into `tools/verify/results/phase3-kernel/baseline.json`.
- Commands: `fettle repair --deep <fixture> --json out.json`; `fettle run <script>` for the rest (script path per op), plus harness cases where UI wiring matters (the async worker). This matrix **defines Phase 3's work list** — every honest-fail cell becomes a ticket.
- PASS criterion: matrix captured with every cell classified; not "all green" (they will not be).

### P0-C · Decimation feasibility probe (@researcher, prototype in scratch — not committed)

- Verify A4 first: `cargo search meshopt`, crates.io metadata, license file; note latest version + MSRV.
- Prototype (scratch crate under `~/.hermes/cache/scratch/fettle-p37-probe/`): load `owlbear_repaired.stl` (1.68M tris), run `meshopt::simplify(indices, vertices, target_index_count = 840_000, target_error = 1e-3)` **and** a vertex-locked chunked variant; weld; `strict_watertight(&diagnose(&out))`; volume change vs 40,210.7767 mm³.
- **PASS:** watertight true AND |volume change| ≤ 1% on the owlbear at 50%, AND the bumpy fixture at ratio 0.4 either stays watertight or fails the same honest guard (never a false success). **Control case:** `meshopt::simplify_sloppy` on the owlbear must FAIL strict watertightness — proves the probe detects breakage. **Negative control:** a deliberately wrong parameter convention (e.g. swapping target_index_count/target_error units) must produce an obviously wrong result — proves the probe isn't vacuously green.
- **FAIL:** try fallback 1 — `fast_qec` (MIT quadric edge-collapse with link-condition checks, decimate + re-weld + same guard), then fallback 2 — decimate then **deep-repair** the decimated soup (bounded rounds) + guard. Each fallback gets the same PASS/control protocol. Verdict + exact chosen crate/API + measured numbers go into `docs/phase3-kernel/RESEARCH.md`.

### P0-D · Chunking/cancellation feasibility (@software-engineer, scratch prototype)

- Using the P0-C winner: measure per-chunk cost of locked decimation on the owlbear (chunks sized so no single unit exceeds ~2 s wall). Verify an `AtomicBool` check between chunks gives **sub-2 s cancellation latency** and that chunked output's volume/watertight quality meets the bar (A2).
- PASS = measured chunk ceiling + cancel latency + quality on owlbear. FAIL = fall back to "cancel at next chunk boundary only, label honestly" (never a fake cancel).

**Phase 0 exit:** all four gates have written verdicts in `docs/phase3-kernel/`; the P0-B matrix becomes the Phase 3 ticket list; the owner is shown the results before any build work starts.

---

## Phase 1 — Decimation engine (replace the tolerance path)

1. **T1.1** New module `crates/kernel/src/decimate.rs`: wrap the P0-C winner behind a narrow trait (`Decimator { decimate(&Mesh, target_tris, progress: &dyn Fn(f64), cancel: &AtomicBool) -> Result<Mesh, KernelError> }`); keep `simplify(mesh, tolerance)` intact for the ≤50k sync path and CLI compatibility.
2. **T1.2** TDD: unit tests — owlbear-scale synthetic + the bumpy guard fixture; assert watertight + volume + target-tris proximity; assert cancel mid-run returns clean `KernelError::Cancelled` with no partial state.
3. **T1.3** `crates/repair/src/simplify.rs`: `simplify_to_target` uses the new decimator (bisection on target count preserved, or direct target mode if the decimator accepts one); keep both existing guards (volume ≤1%, strict watertight + bounded cleanup) and the exact failure copy; progress + token threaded through.
4. **T1.4** Engine + CLI paths: `exec_simplify`, `fettle repair --simplify`, `fettle run` scripts all call the shared function (no divergent copies); add a `--simplify-algorithm` escape hatch (default = new) for honest fallback.
5. **T1.5** Bench: `fettle-bench repair` records simplify numbers on the corpus (new vs old on small meshes — no regressions).

## Phase 2 — Cancellation + progress plumbing

1. **T2.1** Extend the async Worker (`crates/app/src/lib.rs`) so kernel ops that are now interruptible receive the `cancel: Arc<AtomicBool>`; `WorkerMsg::Cancelled` handled as clean no-op (scene unchanged, no undo entry, status `Cancelled. Scene unchanged.` — match existing boolean wording).
2. **T2.2** Busy text: `BusyKind::Simplify` gains **percent** (`Simplifying… 34% · 12.3 s`) driven by the chunked progress callback. Owner preference (2026-12-21): **percent indicators in general over elapsed timers** — every op that can honestly measure progress shows percent first, timer secondary (Import already percent; Simplify via chunks; Hollow/Cut/Emboss/Settle gain percent in Phase 3 where their tickets make them chunked/progress-capable); ops whose kernel remains monolithic keep elapsed-only (never fake).
3. **T2.3** Replace `Cancel unavailable` with a working `Cancel operation` for Simplify (and any other op that became interruptible); UX §13 updated by @ux-designer (checks for cancel-cleanup, percent format, tooltips).
4. **T2.4** Harness cases: cancel mid-simplify (scene/digest/undo unchanged), percent monotonic non-decreasing, cancel latency under the P0-D ceiling.

## Phase 3 — Per-op robustness on complex models (ticket-driven from P0-B)

Each honest-fail cell in the baseline matrix becomes a ticket. Expected families (final list comes from P0-B):

1. **T3.x Hollow:** inward-offset tolerance / SDF resolution strategy for high-tri organic surfaces; verify success on owlbear-scale input at sane wall thicknesses; keep honest "too thick for this part" bounds.
2. **T3.y Cut:** plane-boolean robustness on complex meshes (intersection edge cases); reuse `cleanup_boolean_output` + strict-watertight checks already shared with booleans.
3. **T3.z Emboss:** glyph-extrusion boolean on high-tri targets; perf + robustness.
4. **T3.w Settle:** BVH reuse/perf at scale (already async); correctness on multi-shell input (per-shell grounding semantics confirmed).
5. **T3.v Lithophane:** unaffected by target complexity but audit output-size clamp behaviour; document.
6. **T3.u Booleans/Repair:** re-verify at owlbear scale against the new corpus (already passing — regression coverage, not new work).
7. Every fix: TDD, honest failure boundaries preserved for genuinely invalid input (degenerate, open, self-intersecting beyond repair), no new `unsafe`, clippy `-D warnings`, SPDX.

## Phase 4 — Verification, docs, release

1. **T4.1** `tools/verify/ui_harness/src/fix7.rs`: full harness cases — simplify (progress % + cancel + result) on corpus meshes incl. the real owlbear; hollow/cut/emboss/settle success paths on complex fixtures; UI-responsiveness invariant (steps during op) re-checked; undo/redo per op.
2. **T4.2** Gates (all independent evidence, quoted numbers): **G1** owlbear simplify 50% succeeds watertight + ≤1% volume within the owner-approved time budget (target ≤ 60 s; longer acceptable **if** live visual feedback is shown — owner 2026-12-21); **G2** cancellation works on every interruptible op with zero side effects; **G3** P0-B matrix re-run shows every op succeeds on every valid corpus mesh (invalid-input cells still fail honestly); **G4** full regression green (workspace + harness + bench).
3. **T4.3** Docs: `docs/phase3-kernel/PHASE3_7_REPORT.md`, ux.md §14, user-guide (simplify now works on complex models; cancellation notes), CHANGELOG, README release notes; check_docs PASS.
4. **T4.4** Owner sign-off; push; tag when owner is ready.

---

## Files likely to change

- `crates/kernel/src/{lib.rs, decimate.rs}` (new module + dependency), `crates/kernel/Cargo.toml` (P0-C winner crate)
- `crates/repair/src/simplify.rs` (new decimator wiring, progress/token threading)
- `crates/scene/src/engine.rs` (cancel token plumbing to kernel calls)
- `crates/app/src/lib.rs` (BusyKind percent, Cancel operation wiring, busy text)
- `crates/app/tests/phase37.rs`, `crates/kernel/tests/*`, `crates/repair/tests/*`
- `tools/verify/ui_harness/src/fix7.rs`, `tools/verify/results/phase3-kernel/**`
- `docs/phase3-kernel/{PLAN.md, STATUS.md, TEAM_LOG.md, CHARTER.md, RESEARCH.md, PHASE3_7_REPORT.md}`, `docs/phase3/ux.md`, `docs/user-guide.md`, `CHANGELOG.md`

## Risks & tradeoffs

- **R1 — meshopt topology claim is unverified on organic meshes:** mitigated by P0-C gates + control cases; fallback chain defined (fast_qec → decimate+deep-repair → descope).
- **R2 — chunked locked decimation degrades quality vs single-shot:** P0-D must show volume/watertight parity on the owlbear; if chunking costs quality, prefer single-shot with coarser-grained cancellation (chunk = whole decimation) and say so in the UI.
- **R3 — new dependency:** supply-chain + license verification in P0-A/P0-C; pinned exact version; owner informed at go-ahead.
- **R4 — "all operations on all models" is unbounded:** the plan carves out genuinely invalid input (degenerate/open/self-intersecting after honest repair attempts) — those stay honest failures; the success bar is "valid-but-complex" meshes like the owlbear.
- **R5 — perf on ~2M-tris worst case:** time budgets set from P0-D measurements, not guesses; UI-responsiveness invariant is a gate in every phase.

## Owner answers (recorded 2026-12-21) — nothing open except the go-ahead

1. **Time budget:** ≤60 s would be great; more is OK as long as there's visual feedback → G1 accepts longer runs when feedback is live; P0-D sets the achievable number.
2. **Percent progress:** acceptable — and **preferred over timers in general** → T2.2 upgraded (percent wherever honestly measurable).
3. **New dependency:** `meshopt` approved if the probe passes (A4).
4. **Invalid-input carve-out:** agreed — honest failures remain for genuinely degenerate input.
5. **"Kernel work" scope (owner question):** yes — **Fettle only**: `crates/kernel` (wraps manifold-rust 0.19.8) + `crates/repair`; no upstream manifold-rust project changes.
