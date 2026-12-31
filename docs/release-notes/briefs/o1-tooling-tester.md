# O-1 disposition — application-tester: re-baseline the website_check crates scope

Your release-notes verification PASS at `0e50e12` is accepted (0 defects, 18 claim spot-checks). Coordinator ruling on **O-1**: **GO** — fix the stale scope baseline in the checker so the repo's gates are green at HEAD now that a code phase has landed after the website phase.

## Task

1. `tools/verify/website_check.py` line ~51: `SCOPE_BASE = "e74d2ea"` predates phase3-fix17; `G.no_crates_change` does `git diff SCOPE_BASE..HEAD --stat -- crates` and now reports the fix17 test-only change (`d2a14d5`) as a failure at any newer pin. Re-baseline `SCOPE_BASE` to **`d2a14d5`** (the fix17 code pin; add a short comment saying the scope is re-baselined per fix17/CI-WIN-1 and names the new pin). Keep the check's meaning ("no crates changes since the latest code pin"); do not weaken or remove it.
2. Verify at the current live tree (should be clean; HEAD = your `a918d64`):
   - `python3 tools/verify/website_check.py` → **86/86 PASS** (restore `tools/verify/results/website/r2/website_check.json` if it writes the file and you don't commit it)
   - `python3 tools/verify/website_check.py --selftest` → **10/10**
   - `python3 tools/verify/phase4/check_docs.py` → 27/27; `python3 scripts/check-license-headers.py` → 111/111
3. Append a short **O-1 resolution** note to `docs/release-notes/VERIFICATION.md` (what changed, new `SCOPE_BASE`, results, commit SHA).
4. Commit explicit paths only: `git add tools/verify/website_check.py docs/release-notes/VERIFICATION.md && git commit -m "test(verify): re-baseline website_check crates scope to fix17 code pin d2a14d5 (O-1)"`. Do not push; do not touch other files.

Report: `STATUS`, `SUMMARY`, `FILES`, `EVIDENCE`, `QUESTIONS`, `NEXT`.
