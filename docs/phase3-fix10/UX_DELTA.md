# Phase 3.8-fix 3 (phase3-fix10) — UX contract delta: Export dialog destination row + post-export path

**Ticket:** DR10-T1 · **Author:** @ux-designer · **Status:** R1 contract (baseline `98df73d`; DR10-T2 engineer + DR10-T3 tester in parallel; R2 real-pointer review after fix) · **Rulings:** D-F10-1…5 (`PLAN.md`) · **Baseline review:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Shots:** `docs/phase3-fix10/shots/r1-*.png` · **Normative destination:** `docs/phase3/ux.md` §3 Export dialog + §16 checks 83–86.

## 0. Scope (D-F10-4)

App Export dialog only: add a read-only **destination row** and fix the post-export **status path rule**. `File name` default/edit behaviour (a typed absolute path still wins), `Browse…` native picker, `Format`/`Units`/`Scope`, `Save`/`Save As…`/`Open…` native pickers, CLI/engine output formats unchanged. One resolver computes both the displayed folder and the written path (displayed == written, D-F10-1).

## 1. Destination row — placement, label, look

- **Label:** `Save to` (sentence case, same label column as `File name`, `Format`, `Units`, `Scope`; no emoji, no colon).
- **Placement:** new row immediately **below** the `File name` row (`File name [model.stl] [Browse…]`) and **above** the `Format` row. Same left edge as the other labels (dialog inner left; 488 px inner width, outer 520).
- **Control:** **read-only text** (a `Label`, not an editable field, no focus stop, not selectable). It shows the **resolved destination folder**; the file name stays in `File name` directly above — together they are the full destination. Row is one line (16 px text height), never wraps.
- **Live update:** recomputed every frame from the resolver (§2), so it updates as `File name` is edited and immediately when `Browse…` returns.
- **Presence in every export state:** the row is visible in the normal state (`Export`/`Cancel`), the watertight-warning state (banner + `Repair first`/`Export anyway`/`Cancel`) and the empty-scope state (`Nothing to export — the scene is empty.`, disabled `Export`/`Cancel`). It sits above the separator/banner in all three; `Repair first` must keep `file_name`, `browse_dir` and the row intact when the dialog refreshes (the dialog state is not rebuilt).
- **Keyboard:** unchanged — `File name` stays autofocused, Enter still submits, Tab order is `File name` → `Browse…` → `Format`/`Units`/`Scope` → buttons; the destination row adds no focus stop and no shortcut.

## 2. Resolver rules (single source: row folder == parent of written path)

Inputs: `file_name` (exact field text), `browse_dir`, `project_dir`, process `cwd` (absolute). All arithmetic is **lexical** (no filesystem access, no symlink canonicalisation, no `~` expansion): collapse duplicate `/`, drop `.` segments, resolve `..` lexically, strip trailing `/` except root `/`.

1. **Base folder** (used when `file_name` is relative): first non-blank of `browse_dir.trim()`, else `project_dir`, else `cwd`. If that value is relative or `"."` (or blank), join it onto `cwd`; the result is always an **absolute** folder. Never blank, never `"."`.
2. **Relative `file_name`** (`model.stl`, `sub/part.stl`, `../out/part.stl`, `./part.stl`): split at the last `/`; `folder = lexical_clean(base_folder / subpath)`; `dest = folder / basename`. A plain base name leaves the folder unchanged; `sub/part.stl` appends `sub` to the folder; `.`/`..` are cleaned.
3. **Absolute `file_name`** (`/tmp/out/part.stl`): absolute wins over `browse_dir`/`project_dir`; `dest = lexical_clean(file_name)`; `folder = lexical parent of dest` (`/foo.stl` → `/`). The `File name` field text is **not rewritten** (only the existing `Format` radio extension rewrite applies).
4. `folder` is what the `Save to` row displays; `dest` is what `try_export` writes. They must be produced by the same helper call so they cannot drift.

| Situation | `Save to` row | Written path |
|---|---|---|
| First open, `project_dir` = `/p/q` | `/p/q` | `/p/q/model.stl` |
| After `Browse…` to `/x/y/model.stl` | `/x/y` | `/x/y/model.stl` |
| `File name` = `sub/part.stl` | `/p/q/sub` | `/p/q/sub/part.stl` |
| `File name` = `/tmp/out/part.stl` (absolute) | `/tmp/out` | `/tmp/out/part.stl` |
| `File name` = `../out/part.stl` | lexical parent (`…/out`) | `…/out/part.stl` |
| `browse_dir` = `out` (relative) | `{cwd}/out` | `{cwd}/out/model.stl` |
| `browse_dir` blank/whitespace/`"."` | `project_dir`, else absolute `cwd` | same folder + name |
| `File name` empty/whitespace | base folder | no write — existing `Choose a file name ending in …` validation |

**First open:** existing `browse_dir = project_dir` behaviour is kept, so the row shows the project/last folder as an absolute path from the first frame — fresh launch from `/home/sheppe/projects/fettle` shows `/home/sheppe/projects/fettle`; after opening a project `/x/y/a.fettle` it shows `/x/y`. **After `Browse…`:** row shows the chosen parent folder immediately; `File name` keeps only the base name returned by the picker (existing behaviour).

## 3. Long paths at 488 px — truncation, tooltip, accessibility (D-F10-3)

- Dialog inner width is **488 px** (outer 520). `Save to` label measures **44.8 px** + 8 px gap → **~435 px** available for the value; the visible value is capped at **420 px** (15 px right margin so it never touches the right inner edge/scroll area).
- **Visible text:** the resolved absolute folder; if it is longer than **56 characters** or renders wider than **420 px**, apply `truncate_middle(folder, 56)` — keep the leading prefix (always starts with `/`), insert `…` (U+2026), keep the trailing folder-name tail; if the result still renders > 420 px, shorten further with the same middle-ellipsis rule until ≤ 420 px. Never wrap to a second line, never clip silently.
- **Measured budgets (DejaVuSans 13.5 px, 0.913 × PIL 13):** 56-char middle-truncated paths on real samples are 360.7–372.4 px (`/home/sheppe/.hermes/cache/…another/nested/output-folder`); 60 chars would be 385–393 px but leaves too little margin for wide glyphs, hence 56. Worst-case wide glyph strings are caught by the 420 px rule.
- **Full path reachable:** the value label's **accessible name** is the **full resolved folder path** (untruncated), and hovering the row shows the same **full resolved folder path** as tooltip (`on_hover_text`). `Save to` label and value are separate nodes (`Save to` visible text; value node name = full folder; `labelled_by` relation to `Save to` where the toolkit supports it). Short folders (≤ 56 chars and ≤ 420 px) display untruncated, equal to the accessible name and tooltip.
- **No overflow/clipping** at 1280×800 window on the 1440×900 screen in all three dialog states (§1): value ext width ≤ 420 px, height 16 px, right edge < dialog inner right.

## 4. Post-export status line path rule (D-F10-2)

Engine format unchanged: `Exported "{name}" → {path} ({n} tris).` / `Exported {k} objects → {path} ({n} tris).` / warning variant `… — warning: not watertight.` The app resolves `{path}` from `dest` (§2):

- **Destination inside the process working directory** (lexical prefix after cleaning): keep the existing **cwd-relative** form with `/` separators and no leading `./` — e.g. `model.stl`, `out/model.stl`.
- **Any other destination:** the **full absolute path** as resolved — e.g. `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/model.stl`. **Never the bare file name.**
- Applies to absolute paths typed in `File name` too: under cwd → cwd-relative (this supersedes the old "absolute as typed" branch); outside cwd → full absolute (unchanged from today).
- **Elision:** do **not** middle-elide the path in the status string — `{path}` carries the complete path. The existing status bar (single left label, ~724 px message area at 1280 window, `Label::truncate()` + hover tooltip full, a11y name full) handles overflow visually. Measured (13.5 px): `Exported "Box 1" → /home/sheppe/.hermes/cache/scratch/fettle-fix10/out/model.stl (12 tris).` = **549.3 px** (fits one line, no truncation); a long outside-cwd path line = **947.0 px** → visually end-truncated with the full string in the hover tooltip and accessible name; inside-cwd `… → out/model.stl (12 tris).` = **252.1 px**.
- **D-F10-7 amendment (R1 ruling):** Export **result** lines are exempt from the status-bar display-name fold (UI-T4) — the painted visible text is the resolved path above (cwd-relative inside, full absolute outside; never the bare name), while hover tooltip and accessible name keep the full message. All other status lines keep UI-T4 folding unchanged (e.g. `Opened /…/scene.fettle …` paints `Opened scene.fettle — …`, full path in tooltip/a11y). Implemented with an explicit flag set only by the export success status, reset by every other `set_status`; no prefix sniffing.

## 5. What NOT to change

`File name` default (`model.<ext>`), autofocus, Enter submits, typed absolute path wins, `Browse…` stays the native OS save picker (no new dialogs), `Format`/`Units`/`Scope` radios and their behaviours, dialog width 520, `Cancel` writes nothing, `Repair first` flow, `Save As…`/`Open…` native pickers, CLI/engine line formats. No new dependencies. No file-name special-casing (D-F10-4).

## 6. Acceptance checks (added to `docs/phase3/ux.md` §16; next free numbers 83+)

- **83. Destination visible on open (D-F10-1/D-F10-3):** fresh app on `:20` → `File ▸ Export…` → dialog first frame shows `Save to` row directly under `File name`, above `Format`, value = absolute project/last folder (fresh launch from repo shows `/home/sheppe/projects/fettle`, never blank/`"."`; after opening a project `/x/y/a.fettle` shows `/x/y`); value is read-only, no focus stop, `File name` still autofocused and Enter submits; visible value = full resolved folder (short path), accessible name = full folder, hover tooltip = full folder; dialog 520 outer / 488 inner, no overflow/clipping at 1440×900 in normal, watertight-warning (`Repair first`/`Export anyway`/`Cancel`) and empty-scope (`Nothing to export — the scene is empty.`, disabled `Export`) states; row survives `Repair first`. Verify: real pointer + a11y extents/labels + OCR + tooltip; harness state check for all three states.
- **84. Destination tracks Browse and File name edits (displayed == written):** after `Browse…` to another folder the row shows the chosen parent immediately (`File name` = base name only); plain base-name edit leaves the row unchanged; relative subpath `sub/part.stl` shows `<folder>/sub`; typed absolute `/tmp/out/part.stl` shows `/tmp/out` (absolute wins over `browse_dir`; field text not rewritten); blank/whitespace/`"."` `browse_dir` falls back to `project_dir`, else absolute `cwd`; relative `browse_dir` resolves under `cwd`; the folder shown equals the parent of the file actually written (resolver unit tests + real export + `QueueFileDialog` injection). Verify: resolver tests, injected-Browse harness, real-pointer export + file location, a11y label text.
- **85. Long path truncation + full path access (D-F10-3):** folder > 56 chars or > 420 px → row shows middle ellipsis `…` with `/`-prefix and folder-name tail kept, visible value ext width ≤ 420 px and height 16 px (single line, no wrap/clip, right edge inside dialog); accessible name and hover tooltip are the full untruncated path; short folder (≤ 56 chars and ≤ 420 px) displays untruncated; dialog layout unchanged otherwise (no extra scroll/height shift beyond a single row). Verify: a11y name/extents + tooltip label + OCR/screenshot on a long-path fixture.
- **86. Post-export status path rule (D-F10-2):** export inside cwd → `Exported "{name}" → rel/path.stl ({n} tris).` (cwd-relative, no leading `./`); export outside cwd (via Browse or typed absolute) → `Exported "{name}" → /full/abs/path.stl ({n} tris).` — full absolute path, never the bare file name; the status path's folder equals the row folder at export time and the file's actual location; multi-object export uses the same `{path}`; warning suffix ` — warning: not watertight.` preserved; absolute-typed path under cwd shows cwd-relative; status string carries the full path (no manual elision) with the existing status-bar visual truncation + full hover tooltip/accessible name when wider than ~724 px. Verify: real pointer export to a scratch folder outside cwd and inside cwd, a11y status label + OCR + file existence, long-path truncation tooltip.
- **R1 status (`98df73d`, 2026-12-28):** FAIL — UX-10-1 OPEN on `:20` (Export dialog shows only `File name` + `Browse…`, no folder/path on open or after Browse; export outside cwd prints `Exported "Box 1" → model.stl (12 tris).` with the folder dropped). Contract + checks 83–86 added; R2 verifies.
