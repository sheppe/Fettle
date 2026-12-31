# R2 — application-tester: verify the v1.0 release-notes & docs refresh

Repo: `/home/sheppe/projects/fettle`. Verify the writer's docs refresh independently at the pinned doc commit(s) (record the exact SHA(s); do not edit docs). Read `docs/release-notes/PLAN.md` and `docs/release-notes/WRITER_REPORT.md` first. The coordinator will name the writer's commit(s).

## What was claimed

Docs-only refresh of `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md` (rulings D-RN-1…9): stale release-note claims fixed, `[Unreleased]` changelog numbers reconciled to the final verified state, specific model names replaced with generic descriptors, limits parity across docs, draft status kept (no dated `[1.0.0]`, version still 0.2.0), checkers green without weakening.

## Verify (right-sized, D-RN-9)

1. **Checkers at the pin:** `python3 tools/verify/phase4/check_docs.py` (expect PASS 27/27), `python3 tools/verify/website_check.py` (expect PASS 86/86), `python3 scripts/check-license-headers.py` (expect 111/111). Quote the summary lines. `git restore tools/verify/results/website/r2/website_check.json` afterwards if you run the site checker and don't mean to commit it.
2. **Docs-only diff proof:** `git show --stat` on the writer's commit(s): only `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md`, `docs/release-notes/**`; no `crates/`, `Cargo.toml`, `Cargo.lock`, `packaging/`, `.github/`, `site/`, `tools/verify/*.py`.
3. **Naming proof:** `grep -rniE 'owlbear|ship model|DnD_-_Ship|dragon head|dragon_head|Owlbear_Cub' README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md` → no output (run it yourself, quote it).
4. **Structural proof:** `grep -n '^## \[' CHANGELOG.md` shows `[Unreleased]` (draft) and `[0.1.0]`, no dated `[1.0.0]`; release notes still say DRAFT / beta gate; version statements still 0.2.0; no "not scrollable" in the four docs; the README checker tokens listed in PLAN still present (checker already asserts most — confirm README reads sensibly).
5. **Relative-link audit** over the four files: run or write a small link-resolution pass (e.g. python one-liner in `tools/verify/results/release-notes/` or scratch), list any broken target/anchor; every path must resolve (image links, docs links, anchors like `#install`, `#support`).
6. **Independent claim spot-checks — at least 12, spread across the four docs, each with command/source + observed result.** Suggested set (pick/adapt):
   - version 0.2.0 (`Cargo.toml` `[workspace.package] version`, `fettle --version` if a built binary exists);
   - release notes' dialog claim vs the dialog shell in code/tests (e.g. dialog body scrolls, footer fixed — `docs/phase3-fix11/CLOSEOUT.md`, `crates/app/src/lib.rs`/`tests/ui_fix17_dialog_footers.rs`);
   - navigation presets + shortcuts (`crates/app/src/nav.rs`, user-guide table);
   - CLI commands/flags (`fettle --help`, `fettle repair --help` etc. — commands, exit codes 0/1/2, `--deep`, `--json`, `--simplify`, `--open` .fettle-only);
   - export destination row behaviour/status (`crates/app/src/lib.rs` resolve_export_destination, tests);
   - dense-pair outcome numbers (1,029 blocking pairs, 1,600,010 tris, 4 shells, exit 1 partially_repaired — `docs/phase3-fix16/STATUS.md`/VERIFICATION);
   - seam rebuild outcome (24,858 tris, 0 pairs, `Repaired` — `docs/phase3-fix15/STATUS.md`);
   - limits list parity: README vs release notes vs user guide (diff the claims);
   - website URL live (`curl -s -o /dev/null -w '%{http_code}' https://sheppe.github.io/Fettle/` → 200; optional);
   - install/packaging statements vs packaging configs/README;
   - shortcuts (`M`/`R`/`S`, `Lock proportions`, invert toggle label) vs code/tests;
   - repair report vocabulary (`Repaired`, `Partially repaired`, `Checked — …`, `Could not repair`) vs source.
   Record a claim → source/command → result table; flag any mismatch as a numbered finding (P0/P1/P2).
7. **Deliverable:** `docs/release-notes/VERIFICATION.md` — skeleton first, patch as each check completes. Include: pin SHA(s), commands + quoted results, diff/naming/structure proofs, link audit, ≥12-row claim table, findings (numbered, or "no defects found"), residual notes (e.g. live site was verified in the website phase; re-check if done), verdict. Commit explicit paths: `git add docs/release-notes/VERIFICATION.md && git commit -m "test(verify): release-notes/docs refresh verification"`.

**Limits:** ≤ 35 tool calls; write early and refine; no edits to the four public docs or code; no push; don't run the workspace test suite (no code changed) — `check_docs`, `website_check`, licence check and targeted greps/`--help` are enough. Report format: `STATUS` / `SUMMARY` / `EVIDENCE` / `DEFECTS` / `NEXT`.
