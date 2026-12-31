# R1 — software-engineer: phase3-fix17 (windows-latest CI test portability)

Repo: `/home/sheppe/projects/fettle`, branch `main`. Read `docs/phase3-fix17/PLAN.md` first — it is authoritative for rulings (D-F17-1…10) and the definition of done. You own the implementation and `docs/phase3-fix17/ENGINEER_REPORT.md`. Commit with explicit paths; do **not** push.

## Standing orders — code

**Produce well-written, robust, and SECURE code.**
- *Well-written*: idiomatic, consistent with the repo's style; names say what things are; small cohesive units; no dead code; comments explain why.
- *Robust*: validate every input; handle errors, edge cases and partial failure; no silent failures; clean up resources; include a test that would fail if the change regressed.
- *SECURE*: treat all input as hostile; never string-build SQL/shell/HTML; no secrets in code, logs or commits; least privilege; safe defaults; minimal, vetted dependencies.

**Iterate on the code to produce the best possible result.** The first working version is a draft: review your own diff as a hostile reviewer, fix every weakness, re-run the tests, repeat until a full pass finds nothing material left. Report what each pass changed.

## Problem (coordinator evidence)

The `windows-latest` CI job (`fmt, clippy, test, layers, license`) fails in `fettle-app` tests — CI run 52871834168 on `8debf7c`, exit 101. **10 tests fail** (annotations list them; no panic text is public, so confirm via your analysis and the CI re-run after the coordinator pushes):

- unit (`crates/app/src/lib.rs`, `mod export_destination_tests`, lines ~10621-10765): `under_cwd_destination_uses_cwd_relative_status`, `outside_cwd_destination_uses_full_absolute_status`, `absolute_file_name_wins_over_browse_dir`, `relative_subpath_updates_effective_folder_and_dest`, `empty_and_whitespace_browse_dir_fall_back_to_project_dir`, `dot_or_relative_project_dir_shows_resolved_absolute_folder`, `tilde_is_not_expanded_and_parent_components_are_lexical`
- integration (`crates/app/tests/ui_fix16_export_destination.rs`): `export_row_follows_file_name_edits_and_absolute_path_wins`, `export_dialog_shows_destination_on_open_and_after_browse`, `export_row_survives_warning_repair_first_and_empty_scope_states`

Linux is green at `8debf7c`: unit module 9 passed; integration 5 passed. The other CI jobs are green.

## Cause the coordinator sees (confirm; sweep for more)

1. The unit tests pass POSIX-looking strings (`/work`, `/work/proj`, `/work/base/sub/deep`, `/tmp/export`, `/out`, `/work/../out`, …) into `resolve_export_destination` and compare `PathBuf`/`String` against `/`-separated literals. On Windows `Path::new("/work/proj")` has `RootDir` but no `Prefix` → `is_absolute()` is false → `lexical_absolute` (`crates/app/src/lib.rs:563`) prepends cwd; joins/`to_string_lossy` emit `\`; equality fails.
2. The integration suite's `tmpdir()` (lines ~15-21) roots at `PathBuf::from("/tmp")`; on Windows `project_dir`/browse paths are rooted but not absolute → the resolver displays a cwd-joined folder, so `query_by_label(&project_s)` cannot match and status assertions expect `/`.
3. Sweep both files for every remaining POSIX assumption — e.g. `t.starts_with("/")` in the truncation test, `/`-joined expected strings, row-label assumptions when the path exceeds the row budget (see `truncate_export_folder` in `crates/app/src/lib.rs`: ≤56 chars / ≤420 px middle truncation). The 4 tests that pass on Windows today must stay passing on both OSes.

## Deliver (CI-WIN-T1 + CI-WIN-T2)

- **Make both suites OS-agnostic with the same semantic coverage** (D-F17-2/3): platform-native roots (`/work…` on Unix, `C:\work…` on Windows via `PathBuf`/`Path` construction), expectations built with `Path::join`/component checks/`MAIN_SEPARATOR`, relative status asserted in native form; keep the 10 test names (they are the coverage map) and every semantic assertion (absolute-wins precedence, cwd-relative inside cwd, full absolute outside, `~` not expanded, lexical `.`/`..` cleanup, sub-path in file name, empty/whitespace browse fallback, dot/blank/relative project dir, unnamed/blank name cases, no trailing `→` glitches).
- **Integration `tmpdir`:** platform-safe temp root (e.g. `std::env::temp_dir()` or a short per-platform root) that keeps the test's intent on both OSes. For the destination-row label, do not assume the painted label equals the raw absolute path when the path exceeds the row budget: either use a root short enough on both OSes or compute the expected visible label with an independent test helper implementing the documented truncation rule (do not call the production truncation function to compute an expectation). Status assertions use the resolved path's native form. Do not weaken "full path shown / read-only row" semantics.
- **Windows-shape audit (D-F17-5):** read `resolve_export_destination`, `lexical_absolute`, `clean_relative_path` (`crates/app/src/lib.rs:500-610`) against Windows semantics: drive-letter absolute `C:\work\proj\model.stl`, UNC `\\server\share\…`, `C:/work/…`, root-level `C:\file.stl` (parent `C:\`), mixed separators, `..` at the drive root, blank/unnamed. Add `#[cfg(windows)]` unit tests in the same module pinning the correct results. If (and only if) you find a genuine defect on native Windows shapes, fix it minimally with a test and state it in the report (D-F17-1/10). No Linux-observable behaviour change.
- **No new dependencies; no edits outside the ruled surface** (`crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`, maybe `tests/common/`). Don't touch `tools/verify/**`, README/CHANGELOG/docs other than your report.

## Local acceptance (Linux only — you cannot run Windows here)

- `cargo test -p fettle-app --lib export_destination_tests` and `cargo test -p fettle-app --test ui_fix16_export_destination` pass (record counts; baseline unit 9, integration 5 — new `#[cfg(windows)]` tests don't run on Linux).
- `cargo test -p fettle-app` and `cargo test --workspace` pass; `cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `python3 scripts/check-license-headers.py`; `python3 tools/verify/phase4/check_docs.py`.
- Windows confirmation happens in CI after the coordinator pushes (D-F17-8). Do not add `#[cfg(unix)]` skips to "fix" the failures; do not add `ignore`.
- Write `docs/phase3-fix17/ENGINEER_REPORT.md` first as a skeleton, fill it as you go, then finish: `STATUS: DONE|PARTIAL|BLOCKED`, `SUMMARY`, `FILES`, `EVIDENCE` (commands + key output), `WINDOWS AUDIT` (shapes audited → behaviour + tests added), `CHANGES THE TESTER MUST RE-BASELINE` (expected: none on Linux; list any), `QUESTIONS`, `NEXT`.
- Commit with explicit paths, e.g. `git add crates/app/src/lib.rs crates/app/tests/ui_fix16_export_destination.rs docs/phase3-fix17/ENGINEER_REPORT.md && git commit -m "fix(app): make export-destination tests portable to Windows (CI-WIN-T1/T2)"`. No `git add -A`, no push, leave unrelated files untouched.
