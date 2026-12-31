# STATUS — v1.0 release-notes & docs refresh (docs-only phase)

**Verdict: PASS at final docs pin `0e50e12`** — 0 open P0/P1/P2; independent verification at `a918d64`; observation O-1 resolved (`024a7d4` / `9830a34`).

## Result

- **Writer commits:** `4300342` (main refresh), `253078d` (R1b: `docs/development.md` stale `--deep` bullet), `0e50e12` (R1c: Phase-3 dialog-scroll limit marked fixed in phase3-fix11). `WRITER_REPORT.md` records **37 corrections** with evidence.
- **What changed:**
  - `docs/releases/v1.0.0.md` — stale "dialog bodies are not scrollable" removed; highlights + "What's fixed since 0.1.0" refreshed through fix16 + website; limits aligned with README; DRAFT/`0.2.0` status kept; generic model descriptors.
  - `CHANGELOG.md` — `[Unreleased]` reconciled to the final verified state (dense model: normal 960 pairs, deep **1,029 blocking pairs**; earlier 1,020/1,035/975/1,055 marked superseded; fix7 result explained as pre-check); generic descriptors across the public file (naming-only in older sections); website bullet + `[0.1.0]` kept; no dated `[1.0.0]`.
  - `docs/user-guide.md` — model/file names genericised; stale examples and one old "Phase 3" label fixed.
  - `README.md` — Known-limits parity only; all website-checker tokens intact.
  - `docs/development.md` — two stale claims fixed under D-RN-1a: `--deep` clean predicate/`deep.stopped`/2,000,000-triangle bound; the old dialog-scroll limit marked historical/fixed.
- **Independent verification (`docs/release-notes/VERIFICATION.md`, commit `a918d64`) — PASS at `0e50e12`, 0 defects:**
  - docs-only diff proofs for the writer commits; naming grep empty; structure proof (draft/version intact); link audit **113 links / 0 broken**; **18 claim spot-checks** against code/tests/`--help`/phase status (all match).
  - Checkers in clean worktrees: `check_docs` 27/27, SPDX 111/111, `website_check` 86/86 at `4300342` (85/86 at `0e50e12` only from O-1).
- **O-1 resolved:** `tools/verify/website_check.py` `SCOPE_BASE` re-baselined `e74d2ea` → `d2a14d5` (fix17 code pin) at `024a7d4`, note at `9830a34`. Coordinator gate in a clean worktree at `9830a34`: `check_docs` **27/27**, `website_check` **86/86**, `--selftest` **10/10**, SPDX **111/111**, naming grep **0**.
- **Rulings honoured:** D-RN-1/1a docs-only surface; D-RN-2 draft stays draft (no dated `[1.0.0]`, version 0.2.0 untouched); D-RN-3 public naming policy; D-RN-4 accuracy over polish (all superseded numbers reconciled and cited); D-RN-5 checkers stayed green without weakening; D-RN-6 limits parity; D-RN-7 sections/links intact; D-RN-8 out-of-scope untouched; D-RN-9 independent verification.

## Files

- Public docs: `README.md`, `CHANGELOG.md`, `docs/user-guide.md`, `docs/releases/v1.0.0.md`, `docs/development.md`.
- Phase docs: `docs/release-notes/{PLAN,TEAM_LOG,WRITER_REPORT,VERIFICATION,STATUS}.md`, `briefs/**`.
- Tooling: `tools/verify/website_check.py` (O-1), `tools/verify/results/release-notes/{link_audit.py,link_audit.json}`, `tools/verify/results/website/r2/website_check.json`.

## Residual / follow-ups

- **v1.0.0 tag stays gated on the human beta field trial** (unchanged — `docs/phase4/BETA_PLAN.md`); the repo is now release-notes-ready for the tag once the beta closes (version bump + `[Unreleased]` → `[1.0.0]` + checksums happen at release time per `RELEASE_CHECKLIST.md`).
- Other historical notes in `docs/development.md` were not audited beyond the two flagged claims (writer found none further).
- No code/site/packaging changes in this phase; the website stays live at https://sheppe.github.io/Fettle/.
