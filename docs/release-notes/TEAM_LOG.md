# TEAM_LOG — release-notes & docs refresh (v1.0.0 draft)

## 2026-12-31 — Scoped (awaiting owner go)

- Owner: *"Yes, scope both."* — this docs-only phase runs alongside `docs/phase3-fix17/` (Windows CI test portability; disjoint paths).
- Coordinator audit at `8debf7c`: `docs/releases/v1.0.0.md` (Phase-4-era draft) is stale (e.g. "dialog bodies are not scrollable" — false since phase3-fix11; missing fix13–fix16 + website; "owlbear-class" naming; "Complex models, all operations" overclaim). `CHANGELOG.md` [Unreleased] carries superseded interim numbers (fix13/fix14 pair counts vs fix16 final 1,029 blocking pairs) and specific names (21 owlbear, 3 DnD_-_Ship, 4 dragon head, 1 ship model). `docs/user-guide.md` names models (22 owlbear, 4 DnD, 5 dragon head, 4 Owlbear). `README.md` already generic (0 names).
- Checkers at baseline: `check_docs.py` 27/27 PASS, `website_check.py` 86/86 PASS, licence headers 111/111.
- Rulings D-RN-1…9 recorded in `PLAN.md` (docs only; draft stays draft; generic naming in public docs; accuracy over polish; checker contract; limits parity; structure; out of scope; independent verification ≥12 claim checks).
- Scope written: `PLAN.md`, briefs `r1-writer.md`, `r2-tester.md`.
- **Next:** owner "go" → dispatch R1 technical-writer; then R2 application-tester verification; coordinator gate; `STATUS.md`.

## 2026-12-31 — R1 technical-writer: DONE at `4300342`; rulings; R1b addendum dispatched

- Writer commit `4300342` (docs-only, 5 files +132/−49): `docs/releases/v1.0.0.md` refreshed (stale "dialog bodies are not scrollable" removed; highlights + "What's fixed since 0.1.0" through fix16 + website; limits parity; generic names; DRAFT/0.2.0 kept), `CHANGELOG.md` `[Unreleased]` reconciled (superseded interim numbers marked/corrected; generic descriptors across the public file; website bullet + `[0.1.0]` kept), `docs/user-guide.md` genericised (+2 stale examples +1 stale label fixed), `README.md` limits parity, `docs/release-notes/WRITER_REPORT.md` (35 correction entries with evidence).
- Coordinator pre-check: in a detached worktree at `4300342` with `corpus/3mf-samples/MANIFEST.md` copied in → `check_docs.py` **27/27 PASS**, `website_check.py` **86/86 PASS**, licence **111/111**. (In-place run shows 85/86 only because `G.crates_tree_clean` sees the sibling phase3-fix17 WIP under `crates/`.)
- Rulings on writer QUESTIONS: Q1 no action (clean-worktree verification); Q2 **GO** — scope amendment D-RN-1a extends the surface to `docs/development.md` for the one stale `--deep` bullet (missing `deep.stopped` semantics + 2,000,000-triangle bound); Q3 **ACCEPTED** — Highlights bullet retitled "Complex models, measured operations — with honest boundaries." inside the retained section.
- R1b addendum brief (`briefs/r1b-writer.md`) dispatched to the same writer session; tester R2 brief goes after the addendum commit pins the final docs SHA.
