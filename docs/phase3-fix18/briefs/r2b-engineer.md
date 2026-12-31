# R2b — software-engineer: fix tester finding F18-1 (selftest leaks a public `::notice::` annotation)

Repo: `/home/sheppe/projects/fettle`, clean tree at `9bade11` (pushed head `0dc0f79`; your R2 commits `69c9661`/`0f44e4c`/`0dc0f79`). Tester verification is **PASS** with **one open P2: F18-1** (see `docs/phase3-fix18/VERIFICATION.md` §6–7).

## Finding (verbatim summary)

`scripts/bench-ci-summary.py --selftest` prints its synthesized sample `::notice title=fettle-bench::…` line to **stdout**; the CI workflow's `Self-test bench summary helper` step therefore makes GitHub publish a **public check annotation** with fixture numbers (1M 3354.3 / 2M 6794.5 / 5M 7589.4 ms — the R1 prototype numbers) next to the real gate-summary annotation (1M 3612.5 / 7239.3 / 7804.2 ms). Gates/exit codes unaffected; confusing duplicate annotation on every CI run.

## Fix (small, scoped)

1. In `scripts/bench-ci-summary.py`, make `selftest()` (and any `--selftest` path) **never emit raw workflow-command lines** to stdout (`::notice`, `::error`, `::warning`, `::debug`, or `%`-escaped equivalents at line start). Either capture the synthesized annotation strings internally and print them in an escaped/prefixed diagnostic form (e.g. `selftest: notice would be: …` with `::` neutralised), or add a suppression mode used only by selftest. Only the real log-driven run may print the annotation commands.
2. Add a selftest assertion that the captured `--selftest` stdout contains **no line starting with `::`** (and no raw workflow command), so this can't regress; keep all existing selftest cases (report the new total, e.g. 10→11).
3. Confirm real-path behaviour is otherwise unchanged: run the helper on the real passing log `/home/sheppe/.hermes/cache/scratch/fettle-fix18/logs/coord_bench.stdout` (rc 0) → exactly one `::notice title=fettle-bench::…` line with VERDICT + gate lines + G2 medians; on a synthetic failing log (rc 1) → `::error` lines per failed gate as before.
4. Add a one-line note under `RISKS`/`F18-1` in `docs/phase3-fix18/ENGINEER_R2_REPORT.md` (or a short `R2b` section: what changed, selftest count, confirmation that selftest stdout has no `::` line, helper real-log output unchanged).
5. Commit explicit paths: `git add scripts/bench-ci-summary.py docs/phase3-fix18/ENGINEER_R2_REPORT.md && git commit -m "fix(bench): keep selftest fixture annotations out of CI log (F18-1)"` — no push. Report `STATUS`, diff summary, selftest count, before/after captured selftest first lines, real-log notice/error sample, `QUESTIONS`/`NEXT`.
