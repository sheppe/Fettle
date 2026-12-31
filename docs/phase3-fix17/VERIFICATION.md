# Phase 3.8-fix 10 (phase3-fix17) — independent verification: Windows CI export-destination test portability (CI-WIN-1)

**Status: PASS at code pin `d2a14d5` (pushed as `34a3ec8`)** — local Linux green with Linux
baselines unchanged; coverage audit clean (10/10 tests kept, no skips, equal-or-stronger
assertions); **`windows-latest` CI job SUCCESS** on run 53009735333 (unit 11 / integration 5 /
385 total passed, 0 failed). **No defects in the fix** (0 P0/P1/P2). Two boundary notes are
recorded below: the CI run itself was still `in_progress` at report time because the macOS
job had not finished (the Windows job — the phase's target — is complete and green), and a
**separate, out-of-scope job** of the same run (`offline synthetic bench regression gate`)
failed on hosted-runner perf thresholds — unrelated to this diff (finding F17-1, P2, for the
coordinator). Windows runtime field testing remains the recorded beta residual (D-F17-9).

## 0. Pins and scope

| item | value |
|---|---|
| **Code pin** | **`d2a14d5`** — `fix(app): make export-destination tests portable to Windows (CI-WIN-T1/T2)`; parent `4300342` |
| Pushed as | `34a3ec8` (`docs(release-notes): writer R1 landed at 4300342; rulings; R1b addendum brief`) — parent chain `d2a14d5 → 34a3ec8`; CI run head `34a3ec81…` |
| Docs above the pin on local `main` | `253078d` (docs/development stale `--deep` description + release-notes addendum), `bf808bd` (tester R2 dispatch addendum) — docs only |
| Verification HEAD | `bf808bd`; `git diff d2a14d5 --stat -- crates Cargo.toml Cargo.lock` → **empty** (worktree code == pin) |
| Plan / report | `docs/phase3-fix17/PLAN.md` (D-F17-1…10), `docs/phase3-fix17/ENGINEER_REPORT.md` |
| Linux baseline (coordinator, `8debf7c`) | unit 9 passed; integration 5 passed |

## 1. Change surface (diff audit)

`git show --stat d2a14d5`:

| file | change |
|---|---|
| `crates/app/src/lib.rs` | **single hunk** `@@ -10645,129 +10645,302 @@ mod export_destination_tests {` — inside `#[cfg(test)] mod export_destination_tests` (module lines 10620–11020; test-only, not compiled into the library) |
| `crates/app/tests/ui_fix16_export_destination.rs` | integration test file (helpers + 5 tests) |
| `docs/phase3-fix17/ENGINEER_REPORT.md` | engineer report |

No production line changed (`export_destination_tests` is `#[cfg(test)]` at line 10620 in
both the old and the new file); no `Cargo.toml`/`Cargo.lock` change; no new dependencies; no
other `crates/` file; no CLI/engine/repair code (D-F17-6 respected). **No product-behavior
diff to re-verify.**

## 2. Linux test evidence at the pin (own runs, HEAD `bf808bd`, code == `d2a14d5`)

| command | result |
|---|---|
| `cargo test -p fettle-app --lib export_destination_tests` | **9 passed; 0 failed; 0 ignored**; 0 measured; 47 filtered out (`test result: ok. 9 passed; 0 failed; 0 ignored`), 0.00 s — the 7 resolver + 2 layout tests; the 2 `#[cfg(windows)]` tests do not compile on Linux |
| `cargo test -p fettle-app --test ui_fix16_export_destination` | **5 passed; 0 failed; 0 ignored**, 0.90 s |
| `cargo test -p fettle-app` | **159 passed, 0 failed, 0 ignored** |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (`Finished dev profile`) |
| `python3 scripts/check-license-headers.py` | `RESULT: PASS — 111/111 files with SPDX, 0 missing` |
| `python3 tools/verify/phase4/check_docs.py` | `DOCS CHECK: PASS — 27/27 checks` |

Compared with the `8debf7c` baseline: **unit 9 → 9, integration 5 → 5, app 159** — identical;
no renamed tests, no skips, **no re-baseline on Linux** (matches the dispatch addendum).
Workspace total 383 is the engineer's run and was not re-run here (right-sized per the brief:
"don't re-run the whole workspace twice"); it is consistent with the Windows total below
(385 − 2 Windows-only tests = 383).

Raw log: `~/.hermes/cache/scratch/fettle-fix17/tester/probe.log`.

## 3. Coverage audit — the 10 previously failing tests

Every previously failing test still exists with the same name and the same semantic
assertions, now expressed with platform-native paths. Assertion counts below are old
(`4300342`) → new (`d2a14d5`) in the same function body.

| # | test (name unchanged) | assertions kept | runs Unix / Windows |
|---|---|---|---|
| 1 | `export_destination_tests::under_cwd_destination_uses_cwd_relative_status` | 3 → **3** (`assert_eq` ×3): path == `work.join("proj").join("model.stl")`; `folder_display` == project folder; `status_display` == `rel_text(["proj","model.stl"])` (host separator) | ✔ / ✔ |
| 2 | `export_destination_tests::outside_cwd_destination_uses_full_absolute_status` | 5 → **5** (3 eq + 1 `assert!` + 1 ne): table path/folder/full-absolute status; status does not end `→ part.stl`; status != `"part.stl"` | ✔ / ✔ |
| 3 | `export_destination_tests::absolute_file_name_wins_over_browse_dir` | 8 → **8** (eq): absolute name wins over browse; absolute under cwd → cwd-relative; root-level file (`native_root("")`) folder == root, status == full path | ✔ / ✔ |
| 4 | `export_destination_tests::relative_subpath_updates_effective_folder_and_dest` | 8 → **8** (eq): `sub/deep/part.stl` resolved + effective folder + status; `..` → parent; `.` → base | ✔ / ✔ |
| 5 | `export_destination_tests::empty_and_whitespace_browse_dir_fall_back_to_project_dir` | 6 → **6** (eq): `""` == `"   \t "`; fallback path/folder; padded browse trimmed to folder + status | ✔ / ✔ |
| 6 | `export_destination_tests::dot_or_relative_project_dir_shows_resolved_absolute_folder` | 18 → **18** (16 eq + 2 ne): `"."`/`""` project resolves to work dir; relative project; `..` outside; relative browse; blank file name keeps folder | ✔ / ✔ |
| 7 | `export_destination_tests::tilde_is_not_expanded_and_parent_components_are_lexical` | 9 → **9** (eq): `~` literal child; `base/../out` browse; absolute-with-`..` built with `std::path::MAIN_SEPARATOR` cleans lexically | ✔ / ✔ |
| 8 | `tests/ui_fix16_export_destination.rs::export_dialog_shows_destination_on_open_and_after_browse` | row assertions now via `assert_destination_row_shows` (2 asserts each: accessible name == full folder; painted label == full folder or documented truncated candidate) — was 1 `query_by_label` assert per site; dialog-above-card, Browse-folder, old-folder-gone assertions unchanged | ✔ / ✔ |
| 9 | `…::export_row_follows_file_name_edits_and_absolute_path_wins` | 3 row sites via helper; relative subpath typed natively (`PathBuf::from("sub").join("typed.stl")`); typed absolute drives row + exported path; whitespace browse_dir fallback row | ✔ / ✔ |
| 10 | `…::export_row_survives_warning_repair_first_and_empty_scope_states` | 4 row sites via helper; warning state, Repair-first refresh, empty-scope state row assertions unchanged | ✔ / ✔ |

All 10: **no `#[cfg(unix)]` / `#[cfg(not(windows))]` gating, no `#[ignore]`, not deleted,
not renamed** (searched: the unit module's only `cfg` attributes are `#[cfg(windows)]` ×3
and `#[cfg(not(windows))]` ×1 — on the `native_root` helper branches and the two NEW
Windows-only tests; the integration file has **zero** `cfg` attributes and zero `#[ignore]`).

## 4. Static audit — assertions, path building, Windows tests

- **Assertions not loosened.** Unit module: old vs new per-test assert counts are equal for
  all 7 resolver tests and both layout tests (3, 5, 8, 8, 6, 18, 9, 10, 6). Integration file:
  textual `assert` count 53 → 48 because 10 single `query_by_label(...).is_some()` row checks
  were replaced by 10 calls to the new `assert_destination_row_shows` helper, which performs
  **two** assertions per call (accessible name must be the **full** resolved folder; painted
  text must be the full folder or one of the independently computed middle-truncation
  candidates) — row coverage is strengthened (2 checks vs 1), not reduced.
- **Changed assertion (long path) judged semantically preserved/stronger.**
  `long_destination_middle_truncates_with_full_path_tooltip`: old required
  `starts_with("/") && contains('…') && ends_with("ccc")` (POSIX-relative assumption). New
  computes candidates with an independent `middle_truncate_rule` (≤56 chars, middle ellipsis;
  never calls production truncation), requires the painted label to be a candidate,
  `chars ≤ 56`, `!= full`, and **asserts it equals `middle_truncate_rule(long_s, visible_len)`**
  (exact rule match at the painted length); tooltip / read-only / `status_display` checks are
  untouched. No path syntax is encoded in the label expectation any more.
- **Expected paths built with platform APIs (D-F17-3).** Unit module: roots from
  `native_root` (`C:\{name}` under `cfg(windows)`, `/{name}` under `cfg(not(windows))` — the
  **only** `/` literal in the module, inside the Unix-only branch, line 10657); everything
  else from `PathBuf::join`, `rel_text` (`PathBuf::push` → host separator),
  `std::path::MAIN_SEPARATOR` in the absolute-cleanup case, and `path_s` (`to_string_lossy`
  of native paths). Integration file: `tmpdir()` roots at `std::env::temp_dir()` (native
  absolute on both OSes) + tag + pid; relative subpath typed through `PathBuf::join`; zero
  `/`-path literals (old file: `PathBuf::from("/tmp")` + `/` literals — gone).
- **`#[cfg(windows)]` tests (D-F17-5, compile-checked by inspection and executed by windows
  CI):** `windows_drive_letter_forward_slash_and_root_file_shapes` (drive-letter absolute
  wins + cwd-relative `proj\model.stl`; forward-slash file `C:/work/sub/part.stl` →
  native `C:\work\sub\part.stl`; forward-slash browse `C:/work/base`; root-level file
  `C:\file.stl` → folder `C:\`, full status) and
  `windows_unc_mixed_separators_root_clamp_and_blank_name` (UNC `\\server\share\models\…`
  preserved; mixed `C:\work\base/../out\part.stl` → `C:\work\out\part.stl`; `..` at drive
  root clamped `C:\work\..\..\out\part.stl` → `C:\out\part.stl`; blank file name keeps
  `C:\work\proj`, status `proj`). Both use only `PathBuf::from` + raw strings (no Windows-only
  API beyond the `cfg` gate) → compile on Windows MSVC; observed count 11 passed in the
  Windows job (§5). Out of scope per D-F17-5 and recorded: drive-relative `C:foo` inputs;
  case-different drive-letter prefix showing the full path (cosmetic, no syscalls added).
- **Mutation sanity:** skipped per the brief's "optional only if time permits / skip if the
  coverage audit is clear" — the audit is clear (assert counts 1:1, row checks 1→2, exact
  rule equality added) and, more strongly, the natural fail→pass evidence exists at the
  identical test names: the Windows CI run on the pre-fix baseline (`52871834168`, `8debf7c`)
  failed exactly these 10 tests, and the run on the fix (`53009735333`) passes them. Note a
  Linux-side path-literal mutation would be vacuous anyway (a POSIX literal is valid on
  Linux; the portability defect is Windows-only).

## 5. Windows CI evidence — run 53009735333 (head `34a3ec8`, contains `d2a14d5`)

Run: **CI**, run_number 34, event `push`, attempt 1, created 2026-12-31T17:36:54Z
(`https://github.com/sheppe/Fettle/actions/runs/53009735333`). Job conclusions as of
2026-12-31T17:44:34Z (GitHub API `/actions/runs/53009735333/jobs`):

| job | id | status | conclusion |
|---|---|---|---|
| fmt, clippy, test, layers, license (ubuntu-latest) | 164136248763 | completed | **success** (17:41:04Z) |
| **fmt, clippy, test, layers, license (windows-latest)** | **164136249052** | **completed** | **SUCCESS** (17:43:31Z; annotations: 0) |
| fmt, clippy, test, layers, license (macos-latest) | 164136249084 | in_progress | — (not finished at report time) |
| fuzz smoke (6 targets, bounded) | 164136249142 | completed | success (17:40:11Z) |
| offline synthetic bench regression gate | 164136249244 | completed | **failure** — see §6 F17-1 |

Run-level status at report time: `in_progress` (task 4: the macOS job is outstanding; the
coordinator updates STATUS when the run completes — the Windows job, the phase target, is
complete).

**Windows job log** (`/actions/jobs/164136249052/logs`, fetched with the local gh token;
scratch `fettle-fix17/tester/win_job.log`):

- `export_destination_tests` → **11 tests `... ok`**: the 7 resolver tests + the 2 NEW
  `#[cfg(windows)]` tests (`windows_drive_letter_forward_slash_and_root_file_shapes`,
  `windows_unc_mixed_separators_root_clamp_and_blank_name`) + the 2 layout tests — exactly
  the expected 9 + 2 = **11 passed** on Windows.
- `ui_fix16_export_destination` → **5 tests `... ok`** (all five integration tests).
- Whole job: 70 `test result: ok.` lines, **Σ 385 passed, 0 failed** (= Linux workspace 383
  + the 2 Windows-only unit tests; no test lost, none added beyond them).
- Clippy `-D warnings` / fmt / layers / license / SPDX / docs steps all green on
  `windows-latest` (job conclusion success).

Baseline comparison: pre-fix run `52871834168` (`8debf7c`) windows job 163678950298 failed
with the 7+3 tests listed in PLAN.md; fix run passes the same test names → fail-before /
pass-after at unchanged names (D-F17-2).

## 6. Defects

- **Fix defects: none.** 0 open P0/P1/P2 attributable to `d2a14d5`.
- **F17-1 — P2 (out-of-scope CI job, not caused by this fix):** on the same run,
  `offline synthetic bench regression gate` (job 164136249244) failed at step 7: `VERDICT:
  FAIL` — G2 perf p50 thresholds on the hosted runner: ~1M tris **6109.2 ms > 5000 ms**, ~2M
  tris **12177.9 ms > 10000 ms**; quality gates all pass (volume error 310/310, ~100k PASS,
  ~5M ≤ 30 s PASS). Not attributable to the pin: `d2a14d5` changes only a `#[cfg(test)]`
  module and an integration test file (no production code, no dependency change), and
  `git log 8debf7c..34a3ec8` contains only docs commits besides it — no production change
  since the last green run of that job (`52871834168`). Diagnosis: hosted-runner performance
  variance against fixed ms thresholds. Disposition is the coordinator's (re-run the job /
  separate perf-tolerance ruling); it does not affect the Windows test-portability result.

## 7. Residual boundary and verdict

- **Honest boundary (D-F17-9):** a green `windows-latest` job proves the tests compile and
  pass on Windows MSVC CI; it does not replace a real-Windows-machine runtime field test of
  app behaviour (still the beta residual). This host has no Windows toolchain
  (`rustup target list` has only Linux targets) — Windows execution happened only in CI.
- **Run overall:** run 53009735333 was still `in_progress` at report time only because the
  macOS job had not completed; ubuntu + windows + fuzz are green, bench job failed per F17-1.

**Verdict: PASS for the phase3-fix17 fix at code pin `d2a14d5` (pushed as `34a3ec8`).**
Independent Linux evidence at the pin reproduces the baselines exactly (unit 9, integration
5, app 159, fmt/clippy/SPDX 111/27 docs clean); the static audit shows the 10 previously
failing tests kept with identical names, no gating/ignore/deletion, equal-or-stronger
assertions, platform-native path construction (the single `/` literal is in the
`cfg(not(windows))` helper branch), and 2 `#[cfg(windows)]` path-shape unit tests that
compiled and passed on Windows; the pushed fix's `windows-latest` CI job is **SUCCESS** with
11 unit + 5 integration + 385 total passed and 0 failed. No defects in the fix. Outstanding
for the coordinator: macOS job completion of run 53009735333 and disposition of F17-1 (bench
job, infra); writer R1b docs are not part of this verification.
