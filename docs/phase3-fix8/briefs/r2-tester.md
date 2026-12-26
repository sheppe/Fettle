# R2 brief — @application-tester — re-verify N1 fix (D-F8-13) at code `552ec76`

Repo `/home/sheppe/projects/fettle`, **code pin `552ec76`** (`fix(scene): use shared short-mm formatter in repair status thin-wall suffix (D-F8-13)` — `crates/repair/src/lib.rs` exports `fmt_mm_short`, `crates/scene/src/engine.rs` uses one `thin_wall_suffix` helper at all three status-sentence sites + new `thin_wall_format_tests`; engineer reports 273 tests pass, gates clean). Your R1 verification is at `docs/phase3-fix8/VERIFICATION.md` (70/70 harness, 491/491 checks, 0 skipped, gate PASS 6/6, code pin was `64be05d`). UX R2 passed at `64be05d` with one P2 note N1 — the only reason for this re-check is that note.

## What to verify at `552ec76`
1. **Rebuild release** (`cargo build --release -p fettle-cli -p fettle-app`), pin binary sha256s in the updated VERIFICATION addendum.
2. **Workspace tests + gates:** `cargo test --workspace` (expect ≥ 273 passed, 0 failed, 0 ignored), `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `check-license-headers.py`, `cargo xtask layers`, `check_docs.py` 27/27; re-run `tools/verify/phase3_fix8_gate.py` (expect GATE PASS 6/6; record the json) and `phase3_fix7_gate.py` if cheap.
3. **Harness:** full `ui_harness` run at `552ec76` (70/70 cases, 491/491 checks, 0 skipped expected — the status line is asserted in some cases so a regression would show). If you add a new check for N1: `status_bar` after closing the dragon report says `thinnest 0.01 mm < 0.8 mm` (not `0 mm`) — a case-level assertion in the existing `ui_fix14_dragon_repair` (or a small new case) is ideal; exact digits must equal the dialog Result and the CLI Result line. Use the dragon copy `/home/sheppe/.hermes/cache/scratch/fettle-dragon/dragon_head_1.stl`.
4. **DoD re-confirm:** dragon CLI `repair --json` → exit 0, `repaired`, watertight, kernel `NoError`, 0 remaining, wall ≤ 6 s clean host; `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
5. **VERIFICATION.md:** add a short **R2 addendum (N1, D-F8-13)** section: code pin `552ec76`, what changed, the re-run numbers, verdict; update the deliverable status table (no pending cells). Commit `docs(phase3-fix8): VERIFICATION — R2 re-check after N1 fix` + any harness/gate change with explicit paths; no push.

## Verdict rules
- This addendum is **PASS** if tests/gates/harness are green at `552ec76`, the status bar, dialog Result and CLI Result show identical thin-wall digits, and no new finding appears.
- Any failure → file it with an ID/severity/repro and report FAIL; do not fix code.

## Report
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <re-run numbers at 552ec76, status-bar digits evidence, verdict>
FILES: <commits>
EVIDENCE: <commands + quoted key lines>
FINDINGS: <ID, severity, symptom, repro>
NEXT: <what remains for close-out>
```
