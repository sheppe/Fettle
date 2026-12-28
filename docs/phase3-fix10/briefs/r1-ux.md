# R1 brief — @ux-designer — DR10-T1 Export dialog destination contract + baseline

Repo `/home/sheppe/projects/fettle`, branch `main`, **HEAD `98df73d`** (`git log --oneline -1` to confirm; release binaries at phase3-fix9 pin). Read `docs/phase3-fix10/PLAN.md` + `TEAM_LOG.md` first (rulings **D-F10-1…5**). Deliverables: **`docs/phase3-fix10/UX_DELTA.md`** (the contract — skeleton first, fill in as you measure), **`docs/phase3-fix10/UX_R1_REVIEW.md`** (baseline), `docs/phase3-fix10/shots/r1-*.png`, and updates to `docs/phase3/ux.md` (Export dialog spec + §16 checks starting at **83**).

## Owner feedback (2026-12-26, screenshot `rose-pine-beach.png`)
On the Export dialog, after browsing and choosing a file name, only the file name is shown — not the path it will be saved to. Owner wants the destination path visible **even when the dialog first opens**, because it's confusing where the export will go. The screenshot shows: `File name [Owlbear_Cub_28mm_rb.stl] [Browse…]`, `Format STL/OBJ/3MF`, `Units mm/cm/in`, `Scope Selection/All visible`, `Cancel` / `Export` — no folder anywhere.

## Code facts at `98df73d` (verified by coordinator)
- `ExportDlg` (`crates/app/src/lib.rs:450–457`): `file_name`, `format`, `units`, `scope_all`, `error`, **`browse_dir`** (hidden).
- Dialog body `lib.rs:7917–7941`: only the `File name` row + `Browse…`; `Browse…` → `pick_save("Export", &d.file_name, …)` → `file_name = basename`, `browse_dir = parent` (`7928–7939`). No destination rendered.
- `open_export_dialog` (`2948–2973`): `browse_dir = self.project_dir`; `file_name = model.<ext>`; `project_dir` = process cwd at start (`1858`), updated to parent of last opened/imported/saved file (`2761, 2870, 2938, 3353, 3566`).
- `try_export` (`3450–3520`): written path = absolute `file_name` if so typed, else `(browse_dir || project_dir).join(file_name)`; `display` = absolute name as typed; else cwd-relative when under cwd; **else the bare file name** (post-export status loses the folder). Engine line: `Exported "X" → {display} (N tris).` (`crates/scene/src/engine.rs:2822–2828`).
- Dialog inner width **488 px** (width 520 − 32 margin; `dialog_width` 1543–1556, `7808–7810`); `truncate_middle` helper exists (`1410`, used only for recent files). `File name` is autofocused on open; Enter submits.
- `Repair first` in the watertight-warning state runs repair and returns to the dialog — check whether the destination row survives that refresh (flag for the engineer if the dialog rebuild loses state).
- Test seam: `FileDialog` / `QueueFileDialog` (`252–300`) injectable Browse answers. Native `Save As…`/`Open…` use OS pickers — **out of scope** (D-F10-4).

## R1 tasks
1. **Baseline, real pointer on `:20`:** `. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh` (fresh scratch; Xvnc `:20` 1440×900 alive). Launch `./target/release/fettle-app`; make a scene (Add ▸ Box or import a tiny STL); `File ▸ Export…` → capture the dialog showing only the file name; try `Browse…` if the native dialog is automatable on the bot screen (else mark evidence level harness/code); export to a folder outside the working directory (e.g. `/tmp/…`) and capture the status line if you can — the coordinator expects it to say `Exported "Box 1" → <bare name>.stl (N tris).`. Save `shots/r1-*.png`; record **UX-10-1** (P1: destination invisible on open and after Browse; status loses the folder outside cwd).
2. **Write `UX_DELTA.md` — the contract (normative strings for the engineer):**
   - **Destination row in the Export dialog** — label (e.g. `Save to`), placement (under the `File name` row, above `Format`), read-only text vs editable field, and how the folder path is formatted: full absolute path? `~` for home? What the user sees on **first open** (resolved last/project folder; if `project_dir` is empty/`"."` fallback → show the absolute cwd, never a blank or a dot). **After `Browse…`** the row shows the chosen parent folder. **When the user edits `File name`:** plain base name → folder unchanged; a relative subpath (`sub/name.stl`) → show the effective folder `${folder}/sub` (or state the rule you choose); an **absolute path typed in `File name`** → the row reflects that path's folder (absolute wins, matching `try_export`); an empty/whitespace `browse_dir` → project dir fallback. Keep it simple, predictable, testable.
   - **Long paths at 488 px:** how the row truncates (middle ellipsis with `…`, left-most folder kept readable), exact character budget if you can measure it in the app, **full path reachable** (hover tooltip with the complete path) and accessible name/label rules; confirm no clipping/overflow at 1440×900 in every export state (normal, watertight warning with `Repair first`/`Export anyway`/`Cancel`, empty-scope state). `File name` autofocus + Enter unchanged; keyboard order still sane (tab order: File name → Browse → row non-focusable text).
   - **Post-export status line** (`Exported "X" → {path} (N tris).`): define `{path}` — keep the existing cwd-relative form when the file lands under the working directory, and use the **full absolute path** for any other destination (never the bare name, D-F10-2). Say whether very long paths are elided in status (existing status behavior) or shown fully; measure.
   - **Copy discipline:** plain sentences, the row's label matches the dialog's existing label column (`File name`, `Format`, `Units`, `Scope`), no emoji, sentence case.
   - **What NOT to change:** `File name` keeps its default/behaviour; `Browse…` stays the native OS save picker; `Scope`/`Format`/`Units` untouched.
3. **`docs/phase3/ux.md` updates:** amend the Export dialog spec bullet (~line 60) and the dialog table row (~line 100) to include the destination row + status path rule; add new §16 acceptance checks **83+** (e.g. 83 destination visible on open; 84 after Browse + typed absolute; 85 long-path truncation/tooltip; 86 post-export status full path outside cwd) in the existing format, status `R1 baseline` now.
4. **UX_R1_REVIEW.md:** baseline verdict FAIL at `98df73d`, evidence (a11y/pixels/OCR, extents, shots), finding UX-10-1.

## Constraints & rules
- Owned paths: `docs/phase3/ux.md`, `docs/phase3-fix10/UX_*.md`, `docs/phase3-fix10/shots/**`. Do **not** edit code/tests/PLAN/TEAM_LOG/STATUS.
- Skeleton early, patch in as you measure; if the vision endpoint is flaky rely on a11y text/OCR/pixel probes and say so; never claim what you didn't observe — mark evidence level (pointer / harness / code / CLI).
- `desk.sh` → `DISPLAY=:20`; kill the app only with `pkill -x fettle-app`; no recursive deletes; scratch fixtures under `/home/sheppe/.hermes/cache/scratch/fettle-fix10/`.
- Commit explicit paths, no push, `docs(phase3-fix10): UX delta + baseline review (R1)`; sibling commits will interleave — stack yours.
- Report:
```
STATUS: DONE | PARTIAL | BLOCKED
SUMMARY: <baseline verdict; contract: label, formatting, rules, truncation, status rule>
FILES: <commit, shots, docs>
EVIDENCE: <pointer observations, measurements, a11y tree, extents>
FINDINGS: <UX-10-1…, severity, expected vs actual, repro>
QUESTIONS: <numbered + default>
NEXT: <what R2 must verify>
```
