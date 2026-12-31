# R1b — technical-writer: release-notes addendum (rulings on QUESTIONS + one out-of-scope doc fix)

You reported DONE at `4300342` (`docs/release-notes/WRITER_REPORT.md`). Coordinator rulings on your QUESTIONS, then one small follow-up commit:

## Rulings

- **Q3 — ACCEPTED (keep):** `docs/releases/v1.0.0.md` Highlights bullet "Complex models, measured operations — with honest boundaries." stays as written; section structure intact (D-RN-7).
- **Q1 — resolved by the coordinator; no action for you:** the in-place `website_check.py` 85/86 was the clean-tree check reacting to the parallel phase3-fix17 WIP. Coordinator reproduced `check_docs.py` 27/27 and `website_check.py` 86/86 in a detached worktree at `4300342` with `corpus/3mf-samples/MANIFEST.md` copied in (the rest of `corpus/` is untracked by design). The tester will verify at your final commit the same way.
- **Q2 — GO (scope amendment D-RN-1a):** extend the editable surface for this phase to `docs/development.md` for the stale `--deep` description at line ~86 ("until watertight, no progress, or the budget runs out") — it lacks the current `deep.stopped` semantics and the 2,000,000-triangle check bound. Fix that bullet accurately against the current source/CLI (`crates/cli` help text + repair pipeline/DTO: `deep: {rounds, watertight, elapsed_s, stopped}` values, the `--max-rounds` / `--max-time` defaults, the 2,000,000-triangle self-intersection check bound and its honest `Note:`), and any directly contradicting statement in the same bullet. **Do not rewrite unrelated sections of `docs/development.md`**; if you spot other staleness there, list it in your report instead of editing.

## Deliverable

1. Edit `docs/development.md` (the `--deep` bullet only) — accuracy checked against source; quote the source lines/`--help` output as evidence.
2. Update `docs/release-notes/WRITER_REPORT.md`: append an `ADDENDUM` section with the correction entry (file:line, old → new, evidence), the new commit SHA, the checker results from a clean detached worktree at the new commit (same recipe as before: `git worktree add --detach <scratch>/verify-<sha> <sha>`, copy `corpus/3mf-samples/MANIFEST.md` in, run `check_docs.py` 27/27, `website_check.py` 86/86, licence 111/111, then `git restore tools/verify/results/website/r2/website_check.json` before leaving the worktree).
3. Commit explicit paths only:
   `git add docs/development.md docs/release-notes/WRITER_REPORT.md && git commit -m "docs(development): correct stale --deep description; release-notes addendum"`
   (never `git add -A`; leave the sibling phase3-fix17 WIP alone; do not push).

Report: `STATUS: DONE|PARTIAL|BLOCKED`, `SUMMARY`, `FILES`, `EVIDENCE`, `QUESTIONS`, `NEXT`.
