# Phase 3.8-fix 10 (phase3-fix17) — Windows CI red: export-destination tests are POSIX-only (CI-WIN-1)

> **Origin:** v1.0 readiness — `docs/RELEASE_CHECKLIST.md` §1 requires CI green on all three OSes. Coordinator audit of the latest `main` (`8debf7c`) found one red job: `fmt, clippy, test, layers, license (windows-latest)`.
> **Owner instruction (2026-12-31):** *"Yes, scope both."* — this phase plus the release-notes/docs refresh in `docs/release-notes/`.
> **Protocol:** `/goal-coding-team` — coordinator scopes/briefs/verifies; software-engineer implements; application-tester verifies independently; technical-writer only if user-facing docs change (none planned).

## Coordinator reproduction (CI evidence, 2026-12-31)

| Item | Evidence |
|---|---|
| Latest `main` | `8debf7c` (docs-only above `752725c`); CI run **52871834168** on `8debf7c` — conclusion `failure` |
| Green jobs | ubuntu-latest ✅, macos-latest ✅, offline synthetic bench regression gate ✅, fuzz smoke (6 targets) ✅ |
| Red job | **windows-latest** (job id 163678950298) — `fettle-app` test failures, process exit 101 |
| Failing unit tests (7) | `export_destination_tests::{under_cwd_destination_uses_cwd_relative_status, outside_cwd_destination_uses_full_absolute_status, absolute_file_name_wins_over_browse_dir, relative_subpath_updates_effective_folder_and_dest, empty_and_whitespace_browse_dir_fall_back_to_project_dir, dot_or_relative_project_dir_shows_resolved_absolute_folder, tilde_is_not_expanded_and_parent_components_are_lexical}` (`crates/app/src/lib.rs:10621-10765`) |
| Failing integration tests (3) | `ui_fix16_export_destination::{export_row_follows_file_name_edits_and_absolute_path_wins, export_dialog_shows_destination_on_open_and_after_browse, export_row_survives_warning_repair_first_and_empty_scope_states}` (`crates/app/tests/ui_fix16_export_destination.rs`) |
| Not failing (4) | 2 layout unit tests + 2 integration tests (`long_destination_middle_truncates_with_full_path_tooltip`, `export_inside_cwd_status_is_cwd_relative_for_browse_and_typed_absolute`) |
| History | Tests landed with fix10 (DR10-T2, `269d5fd`); the windows job has been red since, masked by the stack of later commits |
| Local Linux baseline (coordinator, `8debf7c`) | `cargo test -p fettle-app --lib export_destination_tests` → **9 passed; 0 failed**; `cargo test -p fettle-app --test ui_fix16_export_destination` → **5 passed; 0 failed** |
| Host limits | Linux host only; rustup targets `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`; no mingw-w64 linker, no Windows std target → Windows tests cannot be executed locally. The Windows proof is the `windows-latest` CI job on the pushed fix commit. |

## Diagnosis (from source; engineer confirms via CI after push)

1. **Unit tests are POSIX-literal.** `export_destination_tests` feeds POSIX-looking strings (`/work`, `/work/proj`, `/work/base/sub/deep`, `/tmp/export`, `/out`, `/work/../out`, …) into `resolve_export_destination` and compares `PathBuf` / `String` to `/`-separated literals. On Windows `Path::new("/work/proj")` has `RootDir` but no `Prefix` → `is_absolute()` is false → `lexical_absolute` (`crates/app/src/lib.rs:563`) prepends cwd; joins and `to_string_lossy` emit `\`; equality fails.
2. **Integration tests root their temp dirs at `/tmp`.** `tmpdir()` (`crates/app/tests/ui_fix16_export_destination.rs:15-21`) hard-codes `PathBuf::from("/tmp")`, so on Windows `project_dir`/browse paths are rooted but not absolute; the resolver then shows the cwd-joined path instead of `project_s`, and status assertions expect `/`.
3. **No product defect is evident for native absolute Windows paths** (`C:\…`, UNC): `resolve_export_destination` (`crates/app/src/lib.rs:500`) relies on `is_absolute`, components, `strip_prefix`, `to_string_lossy`, which follow platform semantics. CI-WIN-T2 audits this on Windows path shapes.

## Objective

Restore `windows-latest` CI to green by making the export-destination suites OS-agnostic with identical semantic coverage on Unix and Windows; audit the resolver against native Windows path shapes; fix (with tests) any genuine Windows defect found.

## Rulings (provisional — the owner may flip any)

- **D-F17-1** Test portability is the fix; product behaviour changes only for a defect proven on native Windows path shapes, and then with a regression test plus a note to the coordinator.
- **D-F17-2** **No skipped or deleted checks.** No `#[cfg(unix)]` / `#[cfg(not(windows))]` around the affected cases, no assertion removal; the same case matrix runs on both OS families. Windows-only path shapes get `#[cfg(windows)]` unit tests that windows CI compiles and runs.
- **D-F17-3** Expectations are built with the platform's own path API (`Path::join`, component checks, `std::path::MAIN_SEPARATOR`), not interpolated `/` literals. Semantic expectations stay explicit.
- **D-F17-4** `status_display` uses OS-native separators for cwd-relative destinations; the out-of-cwd status shows the absolute destination string as computed. Tests assert that, not a forward-slash spelling.
- **D-F17-5** **Windows audit shapes:** drive-letter absolute `C:\…`, UNC `\\server\share\…`, forward-slash Windows input `C:/…`, root-level file `C:\file.stl` (parent `C:\`), mixed separators, `..` at a drive root. Drive-relative `C:foo` is documented out of scope (paths arrive from Browse / typed absolute); a case-different `strip_prefix` (lowercase drive letter vs cwd) showing the full path instead of relative is cosmetic and accepted (recorded, no syscalls added).
- **D-F17-6** **Change surface:** `crates/app/src/lib.rs` (the test module and, only if needed, the pure resolver helpers) + `crates/app/tests/ui_fix16_export_destination.rs` (+ `crates/app/tests/common/` only if a helper belongs there). No engine/CLI/ops/repair code; no new dependencies; no public docs beyond this phase dir (no CHANGELOG entry unless product behaviour changes).
- **D-F17-7** **Right-sized verification:** the tester re-runs the affected suites + `cargo test -p fettle-app` + cheap hygiene at the pinned commit on Linux, audits the diff for lost coverage/skips, checks the `#[cfg(windows)]` cases exist, and records the coordinator-forwarded `windows-latest` result on the pushed fix commit. Until that run is green the status is **LOCAL GREEN — WINDOWS PENDING**.
- **D-F17-8** Pushing is the owner's call; the scope commit stays local. The fix needs one push to `origin/main` so CI can compile and run the tests on Windows (this profile's `command_allowlist` now includes the push rule key); the coordinator pushes and watches the run when the owner says go.
- **D-F17-9** **Honest boundary:** a green windows CI job proves the tests compile and pass on Windows; it does not replace the beta's real-Windows runtime field test (still a recorded residual).
- **D-F17-10** If the engineer finds an actual Windows product bug in the dialog destination/status, report it with a failing `#[cfg(windows)]` test; the coordinator rules fix-here vs follow-up.

## Tickets

| Ticket | Owner | Deliverable |
|---|---|---|
| CI-WIN-T1 | software-engineer | `export_destination_tests`: all 7 failing cases OS-agnostic (same semantics; keep the 2 layout tests); native test roots (`/work…` on Unix, `C:\work…` on Windows) |
| CI-WIN-T2 | software-engineer | `ui_fix16_export_destination.rs`: platform-safe temp root + native expectations (row-label/truncation handling); `resolve_export_destination` Windows-shape audit + `#[cfg(windows)]` unit tests; report findings |
| CI-WIN-T3 | application-tester | independent verification at pin: Linux suites, diff/skip audit, coverage map (10 tests → assertions kept on both OSes), Windows CI evidence → `docs/phase3-fix17/VERIFICATION.md` |
| CI-WIN-T4 | coordinator | push fix commit, watch CI (windows + ubuntu/macos/bench/fuzz), record run id; final gate; `STATUS.md` |

## Definition of done

1. Fix commit pushed to `origin/main`; **the CI run on that SHA has every job green**, including `fmt, clippy, test, layers, license (windows-latest)` with `fettle-app` tests passing (0 failed).
2. Local Linux at the fix commit: `cargo test -p fettle-app` + `cargo test --workspace` green; `cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; license headers 111/111; `check_docs.py` 27/27.
3. Tester audit: no `#[cfg(unix)]` skips or deleted assertions; all 10 previously failing tests exist and assert the same semantics; `#[cfg(windows)]` Windows-shape tests present; no product diff outside the ruled surface (or a documented product fix with a test).
4. `docs/phase3-fix17/VERIFICATION.md` + `STATUS.md` written; 0 open P0/P1/P2.

## Verification commands

```
cd /home/sheppe/projects/fettle
cargo test -p fettle-app --lib export_destination_tests
cargo test -p fettle-app --test ui_fix16_export_destination
cargo test -p fettle-app
cargo test --workspace
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/check-license-headers.py
python3 tools/verify/phase4/check_docs.py
```
CI: `GET https://api.github.com/repos/sheppe/Fettle/actions/runs?per_page=10` → the run for the fix SHA: all jobs `success`.

## Owned paths

- Engineer: `crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`, `crates/app/tests/common/**` (if needed), `docs/phase3-fix17/ENGINEER_REPORT.md`.
- Tester: `docs/phase3-fix17/VERIFICATION.md`, `tools/verify/results/phase3-fix17/**` (optional small audit script `tools/verify/phase3_fix17_check.py`).
- Coordinator: `docs/phase3-fix17/{PLAN,TEAM_LOG,STATUS}.md`, `docs/phase3-fix17/briefs/**`.
- Writer: none in this phase unless product behaviour changes.

## Rounds

- **R1:** software-engineer implements (one round, self-review iterated). The tester is briefed once the fix commit is pinned.
- **R2:** application-tester verifies at the pin (Linux + diff audit); coordinator pushes and monitors the Windows CI result; focused fix round if needed.
- **Close:** coordinator `STATUS.md`; no writer round expected.
