# TEAM_LOG — release-notes & docs refresh (v1.0.0 draft)

## 2026-12-31 — Scoped (awaiting owner go)

- Owner: *"Yes, scope both."* — this docs-only phase runs alongside `docs/phase3-fix17/` (Windows CI test portability; disjoint paths).
- Coordinator audit at `8debf7c`: `docs/releases/v1.0.0.md` (Phase-4-era draft) is stale (e.g. "dialog bodies are not scrollable" — false since phase3-fix11; missing fix13–fix16 + website; "owlbear-class" naming; "Complex models, all operations" overclaim). `CHANGELOG.md` [Unreleased] carries superseded interim numbers (fix13/fix14 pair counts vs fix16 final 1,029 blocking pairs) and specific names (21 owlbear, 3 DnD_-_Ship, 4 dragon head, 1 ship model). `docs/user-guide.md` names models (22 owlbear, 4 DnD, 5 dragon head, 4 Owlbear). `README.md` already generic (0 names).
- Checkers at baseline: `check_docs.py` 27/27 PASS, `website_check.py` 86/86 PASS, licence headers 111/111.
- Rulings D-RN-1…9 recorded in `PLAN.md` (docs only; draft stays draft; generic naming in public docs; accuracy over polish; checker contract; limits parity; structure; out of scope; independent verification ≥12 claim checks).
- Scope written: `PLAN.md`, briefs `r1-writer.md`, `r2-tester.md`.
- **Next:** owner "go" → dispatch R1 technical-writer; then R2 application-tester verification; coordinator gate; `STATUS.md`.
