# Phase 3.8-fix 3 (phase3-fix10) — STATUS

**Verdict: PASS** — code pin **`269d5fd`** (tests/verification/docs stacked above it), head `f21c020`, **0 open P0/P1/P2**, working tree clean.

## Owner outcome (the feedback)

Owner: on the Export dialog, after Browse only the file name showed — no path — and the destination should be visible "even when it first opens". Screenshot `rose-pine-beach.png`: `File name [Owlbear_Cub_28mm_rb.stl] [Browse…]`, no folder anywhere.

- **The Export dialog now shows a `Save to` row**, directly under `File name` and above `Format`: read-only text with the **resolved absolute destination folder**, visible from the first frame — the project/last folder on open (fresh launch = the app's working folder), the chosen folder immediately after `Browse…`, and live as `File name` changes (plain base name keeps the folder; `sub/part.stl` shows `…/sub`; a typed absolute path wins without rewriting the field; blank/relative fallbacks resolve to project dir → working directory; lexical cleaning only). It is shown in every export state (normal, watertight warning + `Repair first`, empty scope) and stays across `Repair first`.
- **Displayed == written:** one resolver (`resolve_export_destination`) feeds both the row and `try_export`, so the folder shown is always the parent of the file written.
- **Long paths:** middle-truncated to ≤56 chars / ≤420 px inside the 488 px dialog with the full path in the hover tooltip and the accessible name; no wrap/clip.
- **Post-export status shows the real destination:** `Exported "X" → {path} (N tris).` where `{path}` is **cwd-relative** inside the working directory (`out/model.stl`, incl. typed absolute paths under cwd) and the **full absolute path** otherwise — never the bare file name. Export result lines are the explicit exception to the status-bar display-name fold (D-F10-7); all other status lines (`Opened …`, `Cannot read …`) keep folding with the full message in tooltip/a11y. Very long statuses truncate visually with the full text in the tooltip.
- **Unchanged:** the file written for any input, JSON schemas, CLI commands/output, error copy, `fettle combine`, `Format`/`Units`/`Scope`, dialog width, keyboard flow (`File name` autofocus, Enter exports, row adds no focus stop), native `Browse…` picker, Save As/Open pickers.

## Verification summary (independent, @application-tester + @ux-designer)

| Stage | Result |
|---|---|
| Baseline `98df73d` | Owner complaint reproduced on `:20`: no folder on open or after Browse; export outside cwd → `Exported "Box 1" → model.stl (12 tris).`; `ui_fix16_*` 0/6 cases; gate negative self-test FAIL |
| Engineer R1 `70e4929` | Dialog fixed (checks 83–85) but visible status folded the path → tester R1 **FAIL**, **F10-1 (P1)** |
| Engineer R2 `269d5fd` | Export result lines exempt from the fold (explicit flag); unit test updated + flag test; other lines keep UI-T4 fold |
| Tester R2 | **PASS** — gate **8/8**: harness **80/80 cases, 591/591 checks, 0 skipped** (`ui_fix16_*` 64/64, incl. 6 painted-status checks that failed before the fix); checks: workspace **300 passed / 0 failed / 0 ignored**, docs 27/27, SPDX 99/0, fmt/clippy/layers/license/static audit; real-pointer `:20` capture of dialog row + outside-cwd full-path status + inside-cwd relative + fold regression; regression gates **fix9 8/8, fix8 6/6, fix7 7/7** at this pin |
| UX R2 (`914a3d8`) | **PASS** — checks **83/84/85/86 PASS** with real pointer on `:20` (fresh app row = working folder; `--open` follows project; native Browse; subpath; typed absolute; 163-char path truncation + tooltip/a11y; warning + Repair first; outside full path / inside relative; `Opened …` still folded); **UX-10-1 CLOSED**; no new findings; 31 `r2-*.png` |
| Findings | **UX-10-1** and **F10-1** CLOSED; tooling notes T-9…T-12 closed; **0 open P0/P1/P2** |

## Rulings index (`RULINGS.md`)

D-F10-1 destination visible on open and after Browse, one resolver (displayed == written) · D-F10-2 post-export status names the real destination (cwd-relative inside, full absolute outside) · D-F10-3 long paths truncate with full path reachable · D-F10-4 Export flow only, no CLI changes · D-F10-5 fresh baseline → after verification · D-F10-6 UX contract approved (folder-only tooltip; unified status rule; 56-char/420-px budget) · D-F10-7 Export result lines exempt from the status-bar display-name fold, other lines keep UI-T4 folding · D-F10-8 fix7/fix8/fix9 gates run at the fix pin.

## Key files

- Code: `crates/app/src/lib.rs` (`resolve_export_destination`, `Save to` row, `truncate_export_folder`, export-status flag), `crates/app/tests/ui_fix16_export_destination.rs` (5 UI tests + resolver unit tests).
- Verification: `tools/verify/phase3_fix10_gate.py`, `tools/verify/ui_harness/src/fix16.rs` (6 cases, 64 checks), `tools/verify/results/phase3-fix10/{baseline,after,after_r2}/`, `docs/phase3-fix10/VERIFICATION.md`.
- UX: `docs/phase3-fix10/{UX_DELTA,UX_R1_REVIEW,UX_R2_REVIEW}.md`, `shots/r1-*.png` + `r2-*.png`, `docs/phase3/ux.md` (Export spec, check 86 wording, §16 checks 83–86).
- Docs: `docs/phase3-fix10/{PLAN,TEAM_LOG,RULINGS,CLOSEOUT,STATUS}.md`, `docs/user-guide.md`, `CHANGELOG.md`.

## Coordinator final gate (settled tree, docs above `269d5fd`)

`cargo fmt --all --check` clean · `cargo clippy --workspace --all-targets -- -D warnings` exit 0 · `cargo test --workspace` **300 passed / 0 failed / 0 ignored** (60 suites) · SPDX **99/99** · `cargo xtask layers` OK (10 core crates) · `check_docs.py` **27/27**. Code pin binaries verified by tester at `269d5fd` (fettle `4dcdd7e0…`, fettle-app `3d207156…`).
