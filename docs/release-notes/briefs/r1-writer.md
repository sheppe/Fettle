# R1 — technical-writer: v1.0.0 release-notes & public-docs refresh (docs-only)

Repo: `/home/sheppe/projects/fettle`, branch `main`. Read `docs/release-notes/PLAN.md` first — it is authoritative for rulings D-RN-1…9 and the definition of done. You are the sole editor of the four public docs; commit with explicit paths; do **not** push; do not touch code, manifests, packaging, workflows, `site/` or the checker scripts.

## Standing orders — documentation

**Write documentation that is accurate, useful, and verified.**
- *Accurate*: every statement, flag, default, path, version and command matches the current tree — read the code and run the commands; never invent behaviour or leave stale examples.
- *Useful*: written for the named audience (end user, developer, operator); task-oriented, complete enough to act on, concise; say what, why and how; include working examples and failure modes.
- *Consistent*: follow the repo's existing docs structure, terminology and style; update every stale reference to changed technology; keep cross-links valid.
- *SECURE*: no secrets, tokens, internal hostnames or personal data in docs or examples — use placeholders.
- *Iterate*: re-read the draft as a hostile reviewer against the diff and the commands, fix every inaccuracy, re-run the examples, repeat until a full pass finds nothing wrong.

**Verify before writing:** run the doc check / link audit the repo provides, and write the deliverable file first (even a skeleton), then refine in place.

## Scope (four files) and known problems

1. **`docs/releases/v1.0.0.md`** (draft, ~50 lines) — written around Phase 4; refresh it:
   - **Stale claim:** "Known app limits: **dialog bodies are not scrollable**…" — false since phase3-fix11 (dialogs are header → scrollable body → fixed footer; only the body scrolls; see `docs/phase3-fix11/CLOSEOUT.md` and the dialog shell in `crates/app/src/lib.rs`). Remove it from the limits; keep the limits list aligned with README "Known limits today" (D-RN-6): human beta pending; Windows/macOS builds CI-produced, not field-run; macOS DMG unsigned; iGPU 60 fps unvalidated; human usability study deferred; dense-pair models honestly partial; `--open` opens `.fettle` only; gizmo screen-space rotation 15° steps; STL units a separate scale step; vendor navigation extras not shipped; no telemetry.
   - **"What's fixed since 0.1.0"** misses fix13–fix16 and the website, and pre-dates the UI overhaul/export destination row etc. Audit against `CHANGELOG.md` `[Unreleased]` and the phase STATUS/VERIFICATION files; summarise reader-relevant changes accurately (honest-repair contract: large-mesh self-intersection checks, seam-zone rebuild, dense-pair topology-completion honest fallback; boolean inherited-note policy; dialog footers; export destination row; drag-and-drop import; deep repair recovery; website).
   - **"Complex models, all operations"** overclaims past the ruled carve-outs — reword to the measured truth (operations work across the complex-model matrix; geometrically impossible cases stay honest failures, e.g. thin-wall/high-genus hollow).
   - **Naming:** "owlbear-class" and similar → generic descriptors (`a 1.6M-triangle dense model`), keeping numbers.
   - Keep the title, the DRAFT/beta-gate status paragraph, the section structure and the "Full changelog" link; install table stays (verify it against packaging/README; Flatpak/macOS notes unchanged unless inaccurate).
2. **`CHANGELOG.md`**:
   - Keep `## [Unreleased] — v1.0.0 (draft, unreleased)` and its beta-gate paragraph; do **not** create a dated `[1.0.0]` heading; keep the `[0.1.0]` section.
   - **Reconcile superseded interim numbers** in `[Unreleased]` to the final verified state. Canonical example (dense 1.6M-triangle model, `docs/phase3-fix16/STATUS.md`): normal repair → exit 1 `partially_repaired`, 8 found / 5 fixed / 3 remaining, 960 pairs; deep → exit 1 `partially_repaired`, 3 rounds `no_progress`, 8 found / 7 fixed / 1 remaining, **1,029 intersecting pairs still blocking**, NM vertices 24 → 0, strict topology (0 boundary/NM edges, consistent, no degenerate/duplicate), 4 shells, 1,600,010 tris, volume 4,378.051471398857 mm³, 223 thin-wall advisories, output sha `d52afb4d…`, ~100–106 s. Earlier fix13/fix14 entries that still assert 1,020/1,035 or "785 → …" as current must be corrected or marked superseded — the changelog must not contradict itself. Check other numbers the same way (fix15: 24,918 → 24,858 tris, 0 pairs, `Repaired`, ~2.1 s; seam gates 150,000 tris / 1–100 pairs / 1–8 zones).
   - **Generic names throughout the public file** (D-RN-3): replace owlbear / DnD_-_Ship / ship model / dragon head / cub with generic descriptors; numbers and outcomes unchanged; in older sections make naming-only edits (facts untouched).
   - Keep the structure (Added/Changed/Fixed), the website bullet with `site/` + `pages.yml` text (`website_check.py` asserts it), and dedupe repeated phase notes where sensible without losing facts.
3. **`docs/user-guide.md`** — genericise model/file names (example files become neutral names like `model.stl`); fix any stale labels/claims/limits you find against the tree (e.g. any "not scrollable", old nav/limits text); keep links valid.
4. **`README.md`** — consistency pass only: align limits/links/claims with the refreshed release notes, without breaking any `website_check.py` README assertion. **Required tokens to keep:** in the first 40 lines `**Homepage:** https://sheppe.github.io/Fettle/` and `**Support:** https://ko-fi.com/sheppe`; inside "## Recent updates" keep `seam-zone`, `24,858`, `0 intersecting pairs`, `1,029`, `blocking`, `Partially repaired`, `Never called clean`, `2,000,000`, `selection summary`, `issue remaining`; `https://sheppe.github.io/Fettle/` inside "## Documentation"; `## Support` before `## License`; no "not scrollable" phrase anywhere.

## Rules and constraints (from PLAN)

- **D-RN-1:** docs only — only the four public docs + `docs/release-notes/WRITER_REPORT.md` may change.
- **D-RN-2:** draft stays draft; no version bump; no dated `[1.0.0]`; `[0.1.0]` kept.
- **D-RN-3:** public naming policy as above; internal records untouched.
- **D-RN-4:** accuracy over polish; verify every claim against the tree; list every correction in your report (file:line, old → new, evidence/source).
- **D-RN-5:** keep `check_docs.py` 27/27 and `website_check.py` 86/86 green **without editing those scripts**; if an asserted token truly must change, stop and report it to the coordinator with the equivalent fact.
- **D-RN-8:** no edits to `RELEASE_CHECKLIST.md`, `BETA_PLAN.md`, phase reports, screenshots, `site/`; no new files beyond the phase dir.

## Acceptance commands to run before reporting DONE

```
python3 tools/verify/phase4/check_docs.py          # expect PASS — 27/27
python3 tools/verify/website_check.py              # expect PASS — 86/86
python3 scripts/check-license-headers.py           # expect 111/111 (unchanged)
grep -rniE 'owlbear|ship model|DnD_-_Ship|dragon head|dragon_head|Owlbear_Cub' \
  README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md   # expect no output
grep -n '^## \[' CHANGELOG.md                      # [Unreleased] draft + [0.1.0], no dated [1.0.0]
```
plus a relative-link audit over the four files (script/one-liner recorded in your report) and `git show --stat` on your commit to prove docs-only scope. Note: `website_check.py` rewrites `tools/verify/results/website/r2/website_check.json` when run — `git restore` that file if you don't intend to commit it (the tester/coordinator handles it).

## Deliverable and report

- Edit the four docs (skeleton first where a rewrite is large, then refine in place).
- Write `docs/release-notes/WRITER_REPORT.md`: `STATUS: DONE|PARTIAL|BLOCKED`, `SUMMARY`, `FILES`, `CORRECTIONS` (file:line, old → new, evidence — every stale claim fixed, including the dialog-scroll one, superseded numbers, naming), `CLAIMS VERIFIED` (commands run / sources read), `EVIDENCE` (checker output), `QUESTIONS`, `NEXT`.
- Commit with explicit paths (never `git add -A`), e.g.
  `git add README.md CHANGELOG.md docs/user-guide.md docs/releases/v1.0.0.md docs/release-notes/WRITER_REPORT.md && git commit -m "docs(release): refresh v1.0.0 release notes and public docs; generic model names"`.
- Keep the four files' existing tone and formatting; don't rewrite for style — the goal is accuracy, consistency and naming.
