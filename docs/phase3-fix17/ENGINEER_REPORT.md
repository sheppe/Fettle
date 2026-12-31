# phase3-fix17 — Engineer report: Windows CI export-destination test portability (CI-WIN-T1/T2)

STATUS: DONE (local Linux green; Windows CI confirmation pending push per D-F17-7/8)

## SUMMARY
- Made both affected suites OS-agnostic with the same test names and semantic
  coverage (D-F17-2/3/4):
  - `export_destination_tests` unit module: platform-native roots (`/work` on
    Unix, `C:\work` on Windows) built through `PathBuf`; absolute paths built
    with `Path::join`; relative display expectations built through `PathBuf`
    components/host separator (`rel_text`); status assertions compare native
    `to_string_lossy` values. No `cfg(unix)` skips, no ignores, no assertion
    removals. The two layout tests and all 7 resolver test names/assertions are
    preserved.
  - Integration suite: `tmpdir()` now roots under `std::env::temp_dir()` (native
    absolute on both OSes); relative subpath typed natively (`PathBuf` join);
    all paths/status comparisons use native `PathBuf` strings. Destination-row
    checks use a new test-only `assert_destination_row_shows` helper: accessible
    name must be the full resolved folder, and painted text must be either the
    full folder or one of the independently computed documented middle-truncation
    labels (`middle_truncate_rule`/`visible_label_candidates`; never calls the
    production truncation helper). The long-path test no longer assumes a `/`
    prefix; it searches independent candidates and checks the painted label
    equals the rule result for its visible length. All 5 integration test names
    preserved; `long_destination...` and `export_inside_cwd...` keep their
    truncation/tooltip/read-only/status semantics.
- Windows audit (CI-WIN-T2 / D-F17-5): audited `resolve_export_destination`,
  `lexical_absolute`, `clean_relative_path` against native Windows shapes and
  added two `#[cfg(windows)]` unit tests pinning results (see WINDOWS AUDIT).
  **No genuine product defect found in the ruled shapes; resolver helpers are
  unchanged and no Linux-observable behavior changes.** No Windows syscalls or
  case-insensitive path hacks added.
- No new dependencies; change surface is the two ruled files plus this report.

## FILES (commit `fix(app): make export-destination tests portable to Windows (CI-WIN-T1/T2)`)
- `crates/app/src/lib.rs` — `export_destination_tests` portability rewrite plus
  two `#[cfg(windows)]` Windows-shape unit tests (production resolver unchanged).
- `crates/app/tests/ui_fix16_export_destination.rs` — platform temp root, native
  path/status expectations, independent row-label truncation helpers/tests.
- `docs/phase3-fix17/ENGINEER_REPORT.md`

## EVIDENCE (Linux, own runs)
- `cargo test -p fettle-app --lib export_destination_tests` -> **9 passed; 0
  failed; 0 ignored** (7 resolver + 2 layout; two `#[cfg(windows)]` tests are
  compiled/run only on Windows, giving 11 on windows-latest).
- `cargo test -p fettle-app --test ui_fix16_export_destination` -> **5 passed;
  0 failed; 0 ignored**.
- `cargo test -p fettle-app` -> **159 passed; 0 failed; 0 ignored**.
- `cargo test --workspace` -> **383 passed; 0 failed; 0 ignored**.
- `cargo fmt --all --check` -> clean.
- `cargo clippy --workspace --all-targets -- -D warnings` -> exit 0.
- `python3 scripts/check-license-headers.py` -> PASS — 111/111 files with SPDX,
  0 missing.
- `python3 tools/verify/phase4/check_docs.py` -> DOCS CHECK PASS — 27/27 checks.
- Integration run executed with a long `TMPDIR`
  (`/home/sheppe/.hermes/profiles/software-engineer/cache/scratch`); row-label
  assertions passed through the independent painted-label/truncation path and
  status checks passed with native paths.
- Windows cannot be executed on this host (no Windows target/linker per PLAN);
  proof is the `windows-latest` CI job after push per D-F17-8. Confirmation
  required in CI: unit module 11 passed on Windows, integration 5 passed.

## WINDOWS AUDIT (D-F17-5 shapes → behavior; tests added in `export_destination_tests`)
- Drive-letter absolute `C:\work\proj\model.stl` (browse ignored, cwd
  `C:\work`) → absolute path wins; folder `C:\work\proj`; status cwd-relative
  `proj\model.stl`; pinned in
  `windows_drive_letter_forward_slash_and_root_file_shapes`.
- Forward-slash Windows input `C:/work/sub/part.stl` → normalized native path
  `C:\work\sub\part.stl`, folder `C:\work\sub`, status `sub\part.stl`;
  forward-slash browse `C:/work/base` → `C:\work\base\part.stl`, status
  `base\part.stl`; pinned in the same test.
- Root-level file `C:\file.stl` → path `C:\file.stl`, parent/folder `C:\`,
  status full `C:\file.stl` (cwd-relative strip fails cleanly); pinned in the
  same test.
- UNC `\\server\share\models\part.stl` → path and full status preserve the
  UNC path, folder `\\server\share\models`; pinned in
  `windows_unc_mixed_separators_root_clamp_and_blank_name`.
- Mixed separators `C:\work\base/../out\part.stl` → lexical cleanup to
  `C:\work\out\part.stl`, folder `C:\work\out`, status `out\part.stl`;
  pinned in the same test.
- `..` at the drive root `C:\work\..\..\out\part.stl` → clamped at `C:\`
  (`C:\out\part.stl`), never escapes; full status because outside cwd; pinned
  in the same test.
- Blank/unnamed File name `"   "` with project `C:\work\proj`, cwd
  `C:\work` → path/folder `C:\work\proj`, status `proj`; pinned in the same
  test.
- Documented out of scope/accepted per D-F17-5: drive-relative `C:foo` inputs;
  case-different drive letter showing full path instead of cwd-relative (cosmetic;
  no syscalls/canonicalization added). No product code changed.

## CHANGES THE TESTER MUST RE-BASELINE
- Expected none on Linux: unit module still 9 tests (7 resolver + 2 layout),
  integration still 5; workspace suite still 383 passed; `cargo test -p
  fettle-app` 159 passed. No test names removed/renamed; no skips/ignores.
- Windows CI only: `export_destination_tests` gains 2 `#[cfg(windows)]` tests
  (11 passed expected on windows-latest); integration remains 5.
- Production resolver/CLI/app behavior unchanged on Linux (no product diff
  outside test modules).

## QUESTIONS
- None blocking. Local evidence is complete; Windows compile/run confirmation
  waits on the coordinator push + `windows-latest` job per D-F17-8.

## NEXT
- Tester CI-WIN-T3: independent Linux re-run + diff/skip audit at the fix commit.
- Coordinator CI-WIN-T4: push fix commit, watch all jobs; if windows-latest still
  reports a failure, forward annotations for a focused follow-up (the cfg(windows)
  test bodies could not be executed on this Linux host).
