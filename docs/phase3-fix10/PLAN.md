# Phase 3.8-fix 3 (phase3-fix10) — Export dialog: show where the file is saved

> **Owner feedback (2026-12-26, screenshot attached `rose-pine-beach.png`):** "The first thing is that on the export dialog, when we browse and choose the file name to export to, we only show the actual file name and not the path in that dialog. I think that it would be useful for users to be able to see the path that the file's being saved to, even when it first opens as it's a little bit confusing as to where it's going to export it to. … Have the coding group work together as appropriate to sort this out."
> **Protocol:** `goal-coding-team` — coordinator scopes/briefs/verifies; ux-designer owns the contract; software-engineer implements; application-tester verifies independently; technical-writer documents.
> **Baseline pin:** `98df73d` (current `main`, release binaries at the phase3-fix9 code pin `3284083`).

---

## What the screenshot shows and what the code does (coordinator, `98df73d`)

The Export dialog renders `File name [Owlbear_Cub_28mm_rb.stl] [Browse…]`, `Format`, `Units`, `Scope`, `Cancel` / `Export` — **no folder or path anywhere**, and after `Browse…` the `File name` field keeps only the base name. The destination folder is stored invisibly:

- `ExportDlg` (`crates/app/src/lib.rs:450–457`) has `file_name` + a hidden `browse_dir`; the dialog body (`lib.rs:7917–7941`) renders only `file_name` + `Browse…`; `Browse…` calls `file_dialog.pick_save("Export", …)` and puts `file_name()` into `file_name` and `parent()` into `browse_dir` (`lib.rs:7928–7939`) — nothing shows `browse_dir`.
- On open, `open_export_dialog` (`lib.rs:2948–2973`) sets `browse_dir = self.project_dir` **silently**; `project_dir` starts as the process cwd (`lib.rs:1858`) and follows the parent of the last opened/imported/saved file (`lib.rs:2761, 2870, 2938, 3353, 3566`). `.fettle` Save As / Open use the native OS picker (`pick_save`/`pick_file`) — out of scope.
- `try_export` (`lib.rs:3450–3520`) resolves the written path: absolute `file_name` wins; else `browse_dir` (or `project_dir` if empty) `.join(file_name)` — i.e. **what is displayed today is not shown to the user before writing**. The post-export `display` string: absolute name → itself; else under cwd → cwd-relative; **else → the bare file name** (so saving outside cwd prints `Exported "X" → foo.stl (N tris).` with no folder — same confusion after the fact). Engine message: `crates/scene/src/engine.rs:2822–2828`.
- Dialog width: `dialog_width(Dialog::Export) = 520.0` → inner width **488 px** (`lib.rs:1543–1556, 7808–7810`). Long paths need a defined truncation/wrap + full-path access. `truncate_middle` exists (`lib.rs:1410`) but is used only for recent files.
- Test seam: `FileDialog` trait + `QueueFileDialog` (`lib.rs:252–300`) — tests can inject `pick_save` answers. Existing export/UI tests: `crates/app/tests/ui_t8.rs:101,214,456`, `ui_flow.rs:188–210`, `ui_dialogs.rs`, `ui_t9_t10.rs:449`.

## Tickets

| Ticket | Owner | What |
|---|---|---|
| **DR10-T1** | @ux-designer | Baseline capture on `:20` + `docs/phase3-fix10/UX_DELTA.md`: contract for the **destination row** in the Export dialog (label, placement, formatting on first open / after Browse / when `File name` contains a path, truncation + tooltip, accessible label, empty/relative project_dir fallback), the **post-export status line path rule**, plus updates to `docs/phase3/ux.md` (Export dialog spec §, checks **83+** in §16). Findings `UX-10-1…`. |
| **DR10-T2** | @software-engineer | Implement the contract: destination shown from the first frame and kept in sync with Browse + edits; one shared resolver for the displayed destination and the written path (displayed == written); post-export status shows the real destination (never a bare name when saved outside cwd); tests for the resolver + UI tests (row on open, after injected Browse, typed absolute path, outside-cwd status). |
| **DR10-T3** | @application-tester | Baseline at `98df73d` (real pointer on `:20`: dialog shows no folder; Browse to another folder still no folder; export outside cwd → status bare name), harness cases `ui_fix16_*`, gate `tools/verify/phase3_fix10_gate.py` + negative self-test, full harness 0 skipped, regression gates (fix7/fix8/fix9; update expected harness counts only), `docs/phase3-fix10/VERIFICATION.md`. |
| **DR10-T4** | @technical-writer | Close-out: `docs/user-guide.md` Export section (destination shown, path rule for the status line), `CHANGELOG.md`, `docs/phase3-fix10/CLOSEOUT.md`, `check_docs.py` 27/27. |

## Rulings

- **D-F10-1 — The Export dialog shows the destination on open and after Browse.** The resolved save folder (project/last folder on open; the chosen folder after `Browse…`) is visible without any interaction, labelled per UX. One resolver computes the destination for both the displayed text and `try_export` so what the user reads is what gets written (no drift between row and write path).
- **D-F10-2 — The post-export status names the real destination.** For destinations inside the working directory the existing cwd-relative form stays; for any other destination the status must show the **full path** (never the bare file name). Exact wording/format from UX (`UX_DELTA.md`), including behaviour when a long path overflows the status bar.
- **D-F10-3 — Long paths stay honest and readable.** At 488 px inner width the row must not clip silently or overflow the dialog: a documented truncation (e.g. middle ellipsis) with the full path reachable (tooltip and/or accessible text) — exact design from UX. Labels must be accessible (labelled text / name), keyboard flow unchanged.
- **D-F10-4 — Scope is the Export flow only.** `File name` keeps its meaning (base name editable; a typed absolute path still wins), `Browse…` stays the native OS save picker; no changes to Save As/Open pickers, no new OS dialogs, no CLI changes. General code, no file special-casing.
- **D-F10-5 — Verification on the real screen + harness.** Tester reproduces the owner's complaint at `98df73d` before the fix (dialog and post-export status) and confirms both fixed at the code pin; harness cases must fail at baseline; no regressions.

## Invariants

- Displayed destination == path written by `try_export`; no silent path changes; empty/whitespace `browse_dir` falls back to `project_dir`; absolute `File name` wins; no change to CLI/engine behaviour; app-only change (`crates/app/**`, tests with code).
- Keep the dialog's keyboard behaviour (`File name` autofocus, Enter submits) and existing `dialog_width` budget; core crates stay untouched; no new dependencies; owner files never committed — tests use synthetic meshes and scratch dirs.

## Definition of done

1. Open `File ▸ Export…` on the 1440×900 screen: the destination folder is visible immediately (first open), and after `Browse…` to another folder the row shows that folder; typing an absolute path in `File name` (or a subfolder) shows the effective folder per UX_DELTA.
2. Exporting to a folder outside the working directory prints the full destination in the status line (UX wording); exporting inside keeps the existing relative form; no bare-name fallback.
3. Long path fits the 488 px row per UX contract with the full path accessible; accessible names/labels exist; `File name` autofocus/Enter unchanged.
4. Tests: resolver unit tests + UI tests (row text on open, after injected Browse, absolute path, status outside cwd); workspace green; fmt/clippy/SPDX/layers/docs; `phase3_fix10_gate.py` PASS + negative self-test at `98df73d`; harness all cases 0 skipped; fix7/fix8/fix9 gates re-run PASS.
5. UX real-pointer review PASS (checks 83+); tester 0 open P0/P1/P2; docs updated; `STATUS.md`.

## Rounds

- **R1** — ux baseline + contract (T1), engineer implementation (T2), tester baseline/harness/gate (T3), in parallel.
- **R2** — tester after-fix verification on the code pin; UX real-pointer review; fix round for findings.
- **R3** — writer close-out (T4), coordinator final gate, STATUS, push.

## Owned paths

| Who | Paths |
|---|---|
| @software-engineer | `crates/app/src/**`, `crates/app/tests/**` |
| @application-tester | `tools/verify/**`, `docs/phase3-fix10/VERIFICATION.md` |
| @ux-designer | `docs/phase3/ux.md`, `docs/phase3-fix10/UX_*.md`, `docs/phase3-fix10/shots/**` |
| @technical-writer | `docs/user-guide.md`, `CHANGELOG.md`, `docs/phase3-fix10/CLOSEOUT.md` |
| @coordinator | `docs/phase3-fix10/{PLAN,TEAM_LOG,RULINGS,STATUS}.md`, `docs/phase3-fix10/briefs/**`, commits |

## Scratch & screen

`/home/sheppe/.hermes/cache/scratch/fettle-fix10/` (fresh; `desk.sh` there → `DISPLAY=:20`, Xvnc `:20 1440×900` alive). Owner screen helper: `. …/fettle-fix10/desk.sh`; app: `./target/release/fettle-app`; kill only `pkill -x fettle-app`. The 24 h scratch pruner removed the old `fettle-bool/` folder — tests for this phase use synthetic meshes (Box etc.) in scratch, no owner files needed.
