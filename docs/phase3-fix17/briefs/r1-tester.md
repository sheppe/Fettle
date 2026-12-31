# R2 — application-tester: verify phase3-fix17 (Windows CI test portability)

Repo: `/home/sheppe/projects/fettle`. Verify the engineer's fix independently at the pinned fix commit (record the exact short SHA; do not edit code). Read `docs/phase3-fix17/PLAN.md` and `docs/phase3-fix17/ENGINEER_REPORT.md` first.

**Context:** CI job `fmt, clippy, test, layers, license (windows-latest)` failed on `8debf7c` with 10 `fettle-app` tests (7 unit `export_destination_tests::*`, 3 integration `ui_fix16_export_destination::*`); cause: POSIX-literal test paths (`/work…`, `/tmp…`, `/`-separated expectations). This Linux host has no Windows toolchain, so you cannot execute Windows tests — the Windows proof is the `windows-latest` CI run on the pushed fix commit (the coordinator pushes and forwards the run id, job id and conclusions).

## Verify (right-sized, D-F17-7)

1. **Linux at the pin:** `cargo test -p fettle-app --lib export_destination_tests`; `cargo test -p fettle-app --test ui_fix16_export_destination`; `cargo test -p fettle-app`; then cheap hygiene: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `python3 scripts/check-license-headers.py`, `python3 tools/verify/phase4/check_docs.py`. Record counts; compare against the `8debf7c` baseline (unit 9, integration 5).
2. **Coverage audit (static; make it explicit):**
   - Every one of the 10 previously failing test names still exists and asserts the same semantics (make a 10-row table: test → assertions kept → runs on Unix/Windows).
   - No `#[cfg(unix)]` / `#[cfg(not(windows))]` / `#[ignore]` gating on those cases; no deleted or loosened assertions; list any changed assertion and judge whether semantics are preserved.
   - Expected paths are built with platform APIs (`Path::join`, components, `MAIN_SEPARATOR`), not `/` literals; list any remaining `/`-joined path assertion in the two files and judge whether it encodes a path.
   - `#[cfg(windows)]` unit tests covering Windows path shapes exist and compile-check by inspection (drive-letter absolute, UNC, forward-slash input, root-level parent, `..` at root, mixed separators as applicable).
   - Diff surface: `git show --stat` on the engineer's commit(s) touches only `crates/app/src/lib.rs`, `crates/app/tests/ui_fix16_export_destination.rs`, `crates/app/tests/common/**` (if used), `docs/phase3-fix17/ENGINEER_REPORT.md`; flag any product-behavior diff and re-verify it.
3. **Mutation sanity (cheap, optional only if time permits):** in a scratch copy (never the repo), revert one expectation to a POSIX literal or break a path helper and confirm the relevant test fails on Linux — evidence the tests still bite. Skip if the coverage audit already shows it clearly.
4. **Windows CI evidence:** when the coordinator forwards the CI run for the pushed fix SHA, read the `windows-latest` job conclusion and annotations; record the run id + all job conclusions. If the Windows job still fails: list the failing test names and your diagnosis as numbered findings; the engineer gets a focused fix round. Mark **PENDING** if the run is not yet available — do not claim the phase closed.
5. **Deliverable:** `docs/phase3-fix17/VERIFICATION.md` — write the skeleton early and patch each section as probes finish. Include: pin SHAs (code commit, docs commit), commands + quoted results, 10-row coverage map, static audit results, Linux evidence, Windows CI evidence (run/job ids, per-job status, annotations), defects numbered P0/P1/P2 or "no defects found", residual boundary (Windows runtime not exercised — only CI tests), verdict. Commit explicit paths: `git add docs/phase3-fix17/VERIFICATION.md && git commit -m "test(verify): phase3-fix17 — Windows CI export-destination test portability"`.

**Limits:** ≤ 30 tool calls; write findings after the first read-through then refine; no code edits; no push; don't re-run the whole workspace twice. Report format: `STATUS` / `SUMMARY` / `EVIDENCE` / `DEFECTS` / `NEXT`.
