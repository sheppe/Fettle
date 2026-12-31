# TEAM_LOG — phase3-fix17 (Windows CI: export-destination tests)

## 2026-12-31 — Scoped (awaiting owner go)

- Owner: *"Yes, scope both."* after the v1.0 roadmap review; this phase covers the only red CI job blocking `RELEASE_CHECKLIST.md` §1. The docs pass is scoped separately in `docs/release-notes/`.
- Coordinator audit at `8debf7c`: CI run **52871834168** — ubuntu ✅, macos ✅, bench ✅, fuzz smoke ✅; **windows-latest ❌ exit 101**: 7 `export_destination_tests` unit tests + 3 `ui_fix16_export_destination` integration tests fail (annotations captured; names in `PLAN.md`).
- Local Linux baseline at `8debf7c`: unit module **9 passed / 0 failed**; integration file **5 passed / 0 failed**.
- Root cause (source reading): the tests hard-code POSIX paths (`/work…`, `/tmp…`, `/`-separated expectations); on Windows `/work` has no drive prefix so `Path::is_absolute()` is false, `lexical_absolute` prepends cwd, and separators are `\`. No product defect evident for native absolute Windows paths — audited in CI-WIN-T2.
- Scope written: `PLAN.md` (D-F17-1…10), briefs `r1-engineer.md`, `r1-tester.md`.
- **Next:** owner "go" → dispatch R1 software-engineer; after the fix commit, tester R2; owner-approved push → watch windows-latest CI.

## 2026-12-31 — R1 engineer `d2a14d5`; R2 tester PASS; windows-latest green; bench flake → re-run on next push

- Engineer R1 commit `d2a14d5` (`fix(app): make export-destination tests portable to Windows (CI-WIN-T1/T2)`): test-only diff — one hunk inside `#[cfg(test)] mod export_destination_tests` (`crates/app/src/lib.rs`) + `crates/app/tests/ui_fix16_export_destination.rs` + `docs/phase3-fix17/ENGINEER_REPORT.md`. Coordinator pre-check: single hunk at 10645+, unit 9 passed, integration 5 passed. No production lines changed; resolver unchanged; no product defect found on Windows path shapes.
- Pushed `8debf7c..34a3ec8` (includes `d2a14d5`) → **CI run 53009735333**: **windows-latest job 164136249052 SUCCESS** — `export_destination_tests` **11 passed** (9 + 2 `#[cfg(windows)]`), `ui_fix16_export_destination` **5 passed**, workspace **385 passed, 0 failed**; ubuntu ✅, fuzz-smoke ✅, macOS in progress at report time; **`offline synthetic bench regression gate` ❌ at step 7** (`fettle-bench all … --e2e` exit 1; logs admin-only) — unrelated to a cfg(test)-only diff on a job that was green on 8debf7c; recorded as **F17-1 (P2, out-of-scope infra flake)**; resolve by the next CI run on the pushed head.
- Tester R2 (`2586834` `docs/phase3-fix17/VERIFICATION.md`): **PASS at code pin `d2a14d5`** — Linux baselines unchanged (unit 9, integration 5, app 159; fmt/clippy/SPDX 111/27 docs), coverage audit 10/10 test names kept with 1:1 assertion counts, no `cfg(unix)`/ignore, row check strengthened to independent truncation candidates, 2 new `#[cfg(windows)]` tests; windows-latest verdict from CI; 0 defects in the fix; residual: Windows runtime not exercised (beta residual per D-F17-9).
- Open: re-run CI on the pushed head to get an all-green run (bench job moment) before `STATUS.md`.

## 2026-12-31 — CLOSE: PASS at d2a14d5; STATUS written; final CI watched

- Tester R2 independent verification `2586834`: PASS at code pin `d2a14d5` (0 defects; Linux baselines unchanged; coverage audit 10/10; windows-latest job 164136249052 success: 11 unit / 5 integration / 385 total passed).
- Coordinator gate at HEAD `9830a34` (clean worktree with corpus manifest): `check_docs` 27/27, `website_check` 86/86 (after docs-phase O-1 re-baseline of `SCOPE_BASE` to `d2a14d5`), website selftest 10/10, SPDX 111/111, naming grep 0; `git diff 8debf7c..HEAD --stat`: crates touched only by `d2a14d5` (test-only).
- `STATUS.md` written — **PASS**; F17-1 bench-job flake noted for confirmation on the next CI run; Windows runtime field test remains the beta residual.

- **Final CI confirmation on pushed head `3c74ac1` (run `53011905373`):** ubuntu ✅, **windows ✅**, macos ✅, fuzz ✅; only `offline synthetic bench regression gate` ❌ (same step 7). History check: the bench job failed on 6 of the last 7 CI runs across docs-only and earlier commits (passed on `8debf7c`) → **F17-1 is a pre-existing hosted-runner bench-gate flake, not caused by this phase's test-only diff**; left as a recorded follow-up. Phase stays PASS at `d2a14d5`; STATUS updated.
