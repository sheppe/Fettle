# R3 close-out brief — @technical-writer — phase3-fix8 docs

Repo `/home/sheppe/projects/fettle`, code pin `552ec76`, HEAD `2489d29`+ (docs/tests only after the code commits). Phase dir `docs/phase3-fix8/`. Read first: `PLAN.md`, `TEAM_LOG.md` (all rulings D-F8-1…13, answers), `VERIFICATION.md` (§4, §4.8 R2 addendum), `UX_DELTA.md`, `UX_R1_REVIEW.md`, `UX_R2_REVIEW.md`.

## What the phase fixed (owner report 2026-12-26: "The deep repair buttons are gone from the UI, and the normal repair on this file fails in like 2 seconds." — `dragon head 1.stl`)
1. **Repair integrity (DR8-T2, `bbe66b8`):** the hole-fill pass could emit a patch triangle with reversed winding on non-planar holes; the mesh was then edge-watertight but kernel-invalid and the report said `0 remaining` with `Mesh is NOT watertight`. Fill triangles now follow loop order, patches are validated, orientation is restored after topology passes, and any residual flipped normals are counted as a **remaining** issue (category `flipped_normals`, unit faces, counted in remaining, status never `repaired`). Dragon head normal repair now: exit 0, `Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` in ~3.2 s.
2. **Deep offer rule (DR8-T3, `b45440c`, Ruling D-F8-1):** `Try deep repair (slower)` now appears in the Repair report dialog whenever the repair did not reach a clean, watertight, kernel-valid result (issues remaining, not watertight, status partially_repaired/could_not_repair, or kernel rejected) — not only when counted issues remain. Clean results show only `Close`.
3. **Repair errors (D-F8-2):** a repair that fails outright now opens the Repair report dialog (title `Repair report — "{name}"`, no Before/After lines, one plain error sentence, `Result: Could not repair — {sentence}`) with `Try deep repair (slower)` enabled and `Close`; the red status line stays; a cancelled run is unchanged (`Cancelled. Scene unchanged.`, no dialog).
4. **One result sentence (D-F8-11/12, `64be05d`) and thin-wall digits (D-F8-13, `552ec76`):** dialog Result, CLI Result and the status bar all use the same sentence builder and the same short-mm digits (`0.01 mm`, never `0 mm`) — e.g. the thin-wall warning suffix now matches in all three places.
5. **Harness (D-F8-5, tester):** the 7 previously unrunnable harness cases (3 known + 4 more) now generate their fixtures in-process; harness is 70/70, 492/492 checks, 0 skipped.

## Facts for the docs (quote these numbers exactly)
- Code pin `552ec76`; verification: gate PASS 6/6, fix7 gate 7/7, `cargo test --workspace` 273 passed / 0 failed / 0 ignored, harness 70/70 cases 492/492 checks 0 skipped, corpus sweep 200/200 identical histograms (checked 111 / clean 77 / repaired 11 / partially_repaired 1), 0 regressions.
- Dragon: normal `fettle repair` exit 0, clean-host 3.220 s / 3.222 s, byte-identical `b972c440…`, 500,037 → 500,040 tris, volume 352,046.595 mm³, `kernel_valid=true`, `issues_remaining=0`.
- UX R2 real-pointer PASS at `64be05d` (0 open P0/P1; 30 screenshots `docs/phase3-fix8/shots/r2-*.png`); `docs/phase3/ux.md` §16 has checks 73–76. Residual notes only: N2–N4 (P3) — optional line wrap at "thin / walls"; tall dialogs scroll to the Result; status-centre summary reflects the unchanged scene on non-clean repairs.
- Rulings/decisions worth reflecting in docs: D-F8-1…13 (see TEAM_LOG).

## Deliverables
1. **`docs/user-guide.md`** — update the user-facing sections (find them; likely "Repair", "Deep repair", "Repair report", maybe FAQ). Keep the guide's voice and length discipline; add concise lines for: when the `Try deep repair (slower)` button appears (any non-clean result: issues remaining, not watertight, or kernel-rejected); what happens when a repair fails (report dialog with the error sentence and the deep offer, instead of only a status message); that normal repair now also fixes winding left by hole filling (results same honest watertight/kernel status); thin-wall numbers match across dialog, status bar and CLI. Don't add internal codes or keys; do not rename UI strings (`Try deep repair (slower)`, `Repair report — "…"`, `Close`, `Result:`).
2. **`CHANGELOG.md`** — `[Unreleased]` section: Added/Fixed bullets in the existing style, e.g. deep-offer on every non-clean repair report; repair-error dialog with deep offer; winding repair after hole filling + residual flipped-normals counted honestly (never `0 remaining` beside a non-watertight mesh); one result sentence / thin-wall digits across dialog, status bar, CLI. No commit hashes in the changelog.
3. **`docs/phase3-fix8/CLOSEOUT.md`** — short close-out (≤ ~80 lines): owner report → what was wrong (3 bullets: fill winding residue uncounted; deep offer hidden when remaining==0; error path dead end) → what changed (by area) → verification summary (numbers above) → where documented (user guide sections + changelog + ux.md §16 + VERIFICATION) → residual notes (N2–N4, P3) → status (PASS, 0 open P0/P1).
4. Run `python3 tools/verify/phase4/check_docs.py` → **27/27 PASS** (it enforces user-guide/changelog/doc checks; fix anything it reports). Also run markdown sanity on your edits (no broken links/duplicate headings where it matters).

## Rules
- Owned paths: `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix8/CLOSEOUT.md`. Do **not** edit `docs/phase3/ux.md` (ux-designer owns it), code, tests, tools, or PLAN/TEAM_LOG/STATUS.
- Commit with explicit paths: `docs(phase3-fix8): close-out — user guide, changelog, CLOSEOUT`; no push. Other docs commits may interleave; stack yours.
- Every numeric claim must exist in `VERIFICATION.md`/`TEAM_LOG.md` — check before writing. No invented behavior.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <sections changed, check_docs result>
FILES: <commit hash, files, line counts +/->
EVIDENCE: <check_docs output, key diff quotes>
QUESTIONS: <numbered + default>
NEXT: <coordinator close-out items>
```
