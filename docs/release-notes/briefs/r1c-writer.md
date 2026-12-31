# R1c — technical-writer: second stale claim in `docs/development.md` (D-RN-1a extension)

You flagged it yourself in the R1b addendum: `docs/development.md:238` — the "Known limits (Phase 3 / 3.1)" bullet still says *"dialog bodies are not scrollable (kittest pointer-hit issue with ScrollArea inside Modal)"*, which is false since phase3-fix11 (dialogs are header → scrollable body → fixed footer; see `docs/phase3-fix11/CLOSEOUT.md`, `docs/user-guide.md`). Go-ahead to fix it (D-RN-1a extension covers this bullet too).

## Do

1. Reword the dialog clause in that bullet so it is true and keeps the historical framing (e.g. note it was true at Phase 3 / 3.1 and was fixed in phase3-fix11 — dialogs now have a header, a scrollable body and a fixed footer). Check the rest of that same bullet against the tree (human study deferred, iGPU 60 fps unverified, gizmo 15° steps — keep only what is still true; label historical facts as historical).
2. Do not rewrite other parts of `docs/development.md`; list anything else stale you notice in your report instead.
3. Append a short `ADDENDUM 2` to `docs/release-notes/WRITER_REPORT.md` (correction entry file:line old → new + evidence; new commit SHA).
4. Commit explicit paths only: `git add docs/development.md docs/release-notes/WRITER_REPORT.md && git commit -m "docs(development): mark the dialog-scroll limit as fixed in fix11"` (never `git add -A`; leave sibling WIP alone; do not push).
5. Re-run the clean-worktree checkers at the new commit the same way as before (`check_docs` 27/27, `website_check` 86/86, licence 111/111; copy `corpus/3mf-samples/MANIFEST.md` in; `git restore` the results JSON before leaving the worktree) and quote the output.

Report: `STATUS`, `SUMMARY`, `FILES`, `EVIDENCE`, `QUESTIONS`, `NEXT`.
