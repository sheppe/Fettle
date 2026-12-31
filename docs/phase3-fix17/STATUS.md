# STATUS — phase3-fix17 (Windows CI: export-destination tests, CI-WIN-1)

**Verdict: PASS at code pin `d2a14d5`** (test-only change) — 0 open P0/P1/P2 in the fix; one out-of-scope CI job flake recorded (F17-1).

## Result

- **Code pin `d2a14d5`** — `fix(app): make export-destination tests portable to Windows (CI-WIN-T1/T2)`; pushed as part of `34a3ec8`.
- **Change surface:** `crates/app/src/lib.rs` — one hunk inside `#[cfg(test)] mod export_destination_tests` (no production lines); `crates/app/tests/ui_fix16_export_destination.rs` (platform-native temp root, native expectations, independent truncation-label helper); `docs/phase3-fix17/ENGINEER_REPORT.md`. No new dependencies, no engine/CLI/resolver change.
- **CI run 53009735333 on `34a3ec8` (re-confirmed on `3c74ac1`, run 53011905373: ubuntu/windows/macos/fuzz all ✅, bench ❌ F17-1):**
  - `fmt, clippy, test, layers, license (ubuntu-latest)` ✅
  - **`fmt, clippy, test, layers, license (windows-latest)` ✅** — `export_destination_tests` **11 passed** (9 + 2 new `#[cfg(windows)]`), `ui_fix16_export_destination` **5 passed**, workspace **385 passed, 0 failed**
  - `fmt, clippy, test, layers, license (macos-latest)` ✅
  - `fuzz smoke (6 targets, bounded)` ✅
  - `offline synthetic bench regression gate` ❌ at step 7 (`fettle-bench all … --e2e` exit 1; logs admin-only) — **F17-1 (P2, out-of-scope infra flake)**: the diff is `cfg(test)`-only so release binaries are unchanged, and the job was green on `8debf7c`; to be confirmed on the next CI run (re-run on the pushed final head).
- **Independent verification (`docs/phase3-fix17/VERIFICATION.md`, commit `2586834`) — PASS at `d2a14d5`:**
  - Linux baselines unchanged: unit 9, integration 5, app 159 passed; fmt/clippy clean; SPDX 111/111; `check_docs` 27/27.
  - Coverage audit: all 10 previously failing tests exist under the same names, assertion counts 1:1 (row check strengthened via independent truncation candidates), no `cfg(unix)`/`ignore`, no deleted assertions; 2 `#[cfg(windows)]` path-shape tests added (drive-letter, UNC, forward-slash input, root parent, mixed separators, `..` at root, blank/unnamed).
  - Windows verdict from CI: 385 total passed, 0 failed.
  - 0 defects in the fix.
- **Rulings honoured:** D-F17-1 test-portability fix only (no product defect found on native Windows path shapes — resolver unchanged); D-F17-2 no skips; D-F17-3 native path expectations; D-F17-4 native separators; D-F17-5 shapes audited, drive-relative `C:foo` and case-different `strip_prefix` documented out of scope; D-F17-6 change surface respected; D-F17-7 right-sized verification; D-F17-8 push (owner-approved); D-F17-9 boundary; D-F17-10 no product bug found.

## Files

- Code: `crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`.
- Phase docs: `PLAN.md`, `TEAM_LOG.md`, `STATUS.md`, `ENGINEER_REPORT.md`, `VERIFICATION.md`, `briefs/r1-engineer.md`, `briefs/r1-tester.md`.
- Coordinator commits: `b4ca813` (scope), `bf808bd` (tester addendum), `61dcb90` (TEAM_LOG), `7139692` (O-1 ruling brief — docs phase), this STATUS.

## Residual / follow-ups

- **F17-1 (P2, pre-existing CI flake, out of scope):** the `offline synthetic bench regression gate` job fails at step 7 (`fettle-bench all … --e2e`) intermittently on the hosted runner — it failed on 6 of the last 7 CI runs (incl. docs-only and pre-phase commits: `e74d2ea`, `62d8708`, `1489799`, `550abcd`, `dfa2e1f`, `752725c`, `34a3ec8`, `3c74ac1`) and passed on `8debf7c`. It is not caused by this diff (`cfg(test)`-only; release binaries unchanged) and is recorded as a separate follow-up (local reproduction / tighter gate or job quarantine).
- **Windows runtime field test remains the recorded beta residual** (D-F17-9): a green CI job proves the tests compile and pass on Windows; it does not replace the beta's real-Windows runtime check.
- `website_check.py`'s G-group crates-scope baseline was re-baselined to `d2a14d5` under the docs phase's O-1 (`024a7d4`) so the checker stays green at HEAD.
