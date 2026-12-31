# TEAM_LOG — phase3-fix17 (Windows CI: export-destination tests)

## 2026-12-31 — Scoped (awaiting owner go)

- Owner: *"Yes, scope both."* after the v1.0 roadmap review; this phase covers the only red CI job blocking `RELEASE_CHECKLIST.md` §1. The docs pass is scoped separately in `docs/release-notes/`.
- Coordinator audit at `8debf7c`: CI run **52871834168** — ubuntu ✅, macos ✅, bench ✅, fuzz smoke ✅; **windows-latest ❌ exit 101**: 7 `export_destination_tests` unit tests + 3 `ui_fix16_export_destination` integration tests fail (annotations captured; names in `PLAN.md`).
- Local Linux baseline at `8debf7c`: unit module **9 passed / 0 failed**; integration file **5 passed / 0 failed**.
- Root cause (source reading): the tests hard-code POSIX paths (`/work…`, `/tmp…`, `/`-separated expectations); on Windows `/work` has no drive prefix so `Path::is_absolute()` is false, `lexical_absolute` prepends cwd, and separators are `\`. No product defect evident for native absolute Windows paths — audited in CI-WIN-T2.
- Scope written: `PLAN.md` (D-F17-1…10), briefs `r1-engineer.md`, `r1-tester.md`.
- **Next:** owner "go" → dispatch R1 software-engineer; after the fix commit, tester R2; owner-approved push → watch windows-latest CI.
