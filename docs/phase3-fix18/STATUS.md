# Phase 3.8-fix 11 (phase3-fix18) — STATUS: COMPLETE (PASS)

**Closed:** 2026-12-31. **Owner instruction:** *"Scope the bench-gate CI flake fix."* → *"go"* (R1) → implementation/verification executed.
**Outcome:** the `offline synthetic bench regression gate` failure was **not** a CI flake. fix13's honest large-mesh self-intersection check (`REPAIR_SELF_INTERSECTION_MAX_TRIS = 2_000_000`) made the 1M/2M perf buckets miss G2 thresholds deterministically (local 5,937.7 / 11,737.3 ms vs ≤5,000 / ≤10,000). **Route A/C1**: repair now reuses the pre diagnostic as post when the welded mesh was not changed (`mesh_dirty`, 13 mutation sites; overrides `input_vertices`/`loose_vertices` applied), otherwise recomputes as before. Honesty untouched (check still ≤2,000,000 tris; same counts/notes/blocking; 5M skips as displayed). No thresholds, baseline, corpus or benchmark changes. Bench CI now publishes a public gate-summary annotation + step summary (`scripts/bench-ci-summary.py`) and `--skip-perf` semantics are coherent (`aggregate_all_gates`, unit-tested); selftest no longer leaks a fixture `::notice::` annotation (F18-1).

| Artifact | Pin |
|---|---|
| Repair reuse | `69c9661` `fix(repair): reuse pre diagnostic on unchanged mesh (CI-BENCH-1)` |
| Bench diagnostics / skip-perf / workflow | `0f44e4c` `ci(bench): gate summary annotations + skip-perf verdict semantics (CI-BENCH-1)` |
| F18-1 selftest fix | `eeb249f` `fix(bench): keep selftest fixture annotations out of CI log (F18-1)` |
| R1 profiling report | `39692af` (`docs/phase3-fix18/ENGINEER_REPORT.md`) |
| R2 report | `0dc0f79` (`docs/phase3-fix18/ENGINEER_R2_REPORT.md`) |
| Tester verification (full) | `9bade11` — PASS at code pin `0f44e4c`, 1 P2 (F18-1) |
| Tester R2c (delta) | `5636d15` — PASS at `eeb249f`; F18-1 CLOSED, 0 open P0/P1/P2 |
| Scope/repro/ruling/r2b docs | `4d60ad5`, `32269ef`, `16d734e`, `9063cc4` |

## Final evidence

- **Coordinator reproduction (`11a5b55`):** full bench exit 1 — G2 1M 5,937.7 FAIL, 2M 11,737.3 FAIL; 100k 474.1 PASS; 5M 8,841.5 PASS; G1/G3/G4/e2e PASS (`REPRO.md`).
- **R1 profiling:** 2 diagnose calls with SI check on 100k/1M/2M (pre + post); SI = 74.5 % / 70.4 % of 1M/2M p50; C1 prototype 1M 3,354.3 / 2M 6,794.5 ms; 5M `checked=false`.
- **Engineer clean-worktree full bench (`0f44e4c`):** exit 0, VERDICT PASS — 1M 3,546.5 (29.1 % under), 2M 7,268.9 (27.3 % under), 100k 296.0, 5M 7,946.2 ms; `check-bench-regression.py` PASS; tests repair 96 / geom 17 / bench 1 / workspace 389.
- **Coordinator re-run (`0f44e4c`):** exit 0 — 1M 3,748.9, 2M 7,161.0, 5M 8,184.5 ms; all gates PASS.
- **Tester independent (`0f44e4c`, `9bade11`):** exit 0, VERDICT PASS 91 s — 1M 3,753.1 (24.9 % under), 2M 7,132.4 (28.7 % under), 5M 7,918.3, 100k 280.2; tests 96/17/1/389, fmt/clippy/SPDX 111/docs 27; honesty: 2M bound + Note untouched, seam model → 24,858 tris / 0 pairs `Repaired`, dense 1.6M deep → exit 1 `partially_repaired` / 1,029 blocking pairs / 1,600,010 tris / 4 shells, reports identical pre/post clean + defective; diagnostics + skip-perf + 5 negative mutations.
- **CI run `53024671780` (`0dc0f79`):** bench job `164186103056` **SUCCESS**, public notice annotation (CI medians 1M 3,612.5 / 2M 7,239.3 / 5M 7,804.2 ms); ubuntu/windows/fuzz success; macOS job cancelled after ~15 min queued (hosted-runner queue, not a test failure).
- **CI run `53026784926` (`5e26af9`):** bench job `164193145947` **SUCCESS**, exactly one `notice title=fettle-bench` annotation (1M 3,890.7 / 2M 7,836.4 / 5M 9,486.7 ms; no fixture numbers); ubuntu/fuzz success; windows/macOS states recorded in `VERIFICATION.md` R2c / final run log.
- **R2c delta (`eeb249f`):** selftest PASS 14 checks, 0 `::` lines; real pass log 1 notice, synthetic fail 3 errors unchanged; CI annotation count = 1.

## Rulings disposition

- D-F18-1 (profile first) — done, `39692af`; D-F18-2 (honesty invariants) — verified; D-F18-3 (Route A preferred) — Route A/C1 taken, Route B not needed; D-F18-4 (gates strict) — unchanged; D-F18-5 (diagnostics + skip-perf) — `0f44e4c` + F18-1 `eeb249f`; D-F18-6 (surface) — `crates/repair/src/lib.rs`, `crates/bench/src/main.rs`, `scripts/bench-ci-summary.py`, `.github/workflows/ci.yml`, `crates/repair/tests/repair_integrity.rs`; D-F18-7 (verification) — PASS; D-F18-8/9/10 — complied.

## Residuals / notes

- Hosted **macOS runner queue** can cancel a queued job after ~15 min (observed on `53024671780`); not a code defect — a re-push/re-run clears it. CI walls are otherwise green.
- The 5M benchmark input (4,992,300 tris) remains > `REPAIR_SELF_INTERSECTION_MAX_TRIS`, so its self-intersection check stays skipped with the honest note (`self_intersections_checked=false`) — by design since fix13; unchanged here.
- `tools/verify/website_check.py` `SCOPE_BASE` re-baselined `d2a14d5` → `eeb249f` (O-2; fix18 code pin; `G.no_crates_change` flagged the repair/bench crate edits; site unchanged) — website_check **86/86**, selftest 10/10.
- No push of code/docs by agents; all pushes by the coordinator with explicit paths.
- Next project-level gate remains the owner-run beta field trial → v1.0 tag (`docs/RELEASE_CHECKLIST.md`).
