# Phase 3.8-fix 3 (phase3-fix10) — UX R1 baseline review: Export dialog hides the destination

**Reviewer:** @ux-designer · **Ticket:** DR10-T1 · **Baseline code:** `98df73d` (docs HEAD `e0d4a1e` at capture) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Desktop:** `:20` Xvnc 1440×900, Fettle 1280×800 at (6,71), window-only captures (`import -window`), `env -u WAYLAND_DISPLAY`.

## Verdict

**FAIL at `98df73d`.** Reproduced the owner's complaint with the real pointer on `:20`: the Export dialog shows `File name [model.stl]` + `Browse…` and no folder anywhere — neither on first open nor after `Browse…`; after exporting to a folder outside the working directory the status line is `Exported "Box 1" → model.stl.stl (12 tris).` — the destination folder is silently dropped. Finding **UX-10-1 (P1)**.

| ID | Sev | Expected | Actual | Status |
|---|---|---|---|---|
| **UX-10-1** | P1 (owner-reported) | Export dialog shows the destination folder from first open and after `Browse…`; failed/outside-cwd export status names the real destination (full path outside cwd) | No folder/path is rendered anywhere in the dialog on open or after Browse (hidden `browse_dir`); export outside cwd prints the bare file name `Exported "Box 1" → model.stl.stl (12 tris).` while the file lands in `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/` | **OPEN at `98df73d`** |

## Method & baseline pin notes

- **Pointer run:** `. /home/sheppe/.hermes/cache/scratch/fettle-fix10/desk.sh`; launched `./target/release/fettle-app` from the repo root (fresh app, cwd `/home/sheppe/projects/fettle`, `project_dir` = cwd); real `xdotool` hover+click (Add ▸ Box, File ▸ Export…, Browse…, Export); AT-SPI live tree (`IsEnabled=true` + `/usr/lib/at-spi2-registryd` on the bot session bus); window-only screenshots; OCR (`tesseract -l deu`) + PIL pixel scans. No vision call.
- **Concurrent-engineer note:** the baseline capture ran at 14:03–14:05 on the release app present at launch (`fettle-app` sha256 prefix `13e23303…`; CLI `4dcdd7e0…`). DR10-T2 edits to `crates/app/src/lib.rs` appeared in the working tree at 14:05:23 (dirty tree while R1 ran; the binary was rebuilt after this capture). The observed UI matches the `98df73d` source read below (no destination row, bare-name status); the R2 pin is the committed DR10-T2 code commit (reported by the coordinator).

## UX-10-1 — destination invisible on open and after Browse; status loses the folder (P1)

### 1. First open — only the file name

Fresh app → `Add ▸ Box` (`Added Box "Box 1" — 20 × 20 × 20 mm.`, Objects `Box 1`, 12 tris) → `File ▸ Export…` → dialog opens (`r1-export-dialog.png`). A11y tree (window-relative extents, dialog inner left x=396, right x=884 = **488 px inner**, outer border x 379..900 = **520 px**):

| Node | Role | Extent |
|---|---|---|
| `Export` (title) | label | (396, 271, 50, 20) |
| `File name` | label | (396, 326, 57, 16) |
| `File name` | entry (text `model.stl`) | (461, 319, 220, 30) |
| `Browse…` | button | (689, 319, 74, 30) |
| `Format` | label | (396, 362, 43, 16) |
| `STL`/`OBJ`/`3MF` | radio buttons | y 355 |
| `Units` / `mm cm in` | label / radios | y 398 / 391 |
| `Scope` / `Selection All visible` | label / radios | y 434 / 427 |
| `Export` / `Cancel` | buttons | (796, 503, 88, 32) / (700, 503, 88, 32) |

- OCR of the dialog area: `Export | File name | model.stl Browse... | Format * STL OBJ 3MF | Units * mm cm in | Scope * Selection All visible` — **no folder/path line**.
- Whole-tree search for nodes containing `/home`, `projects`, `fettle-fix10`, `Save to`, `out` → **0 hits**.
- Where an export would go: `project_dir` = process cwd `/home/sheppe/projects/fettle` (`open_export_dialog` sets `browse_dir = project_dir` silently; `ExportDlg` fields `file_name, format, units, scope_all, error, browse_dir`), i.e. `/home/sheppe/projects/fettle/model.stl` — invisible to the user.

### 2. After `Browse…` — still only the file name

- Click `Browse…` → native GTK save dialog opens as a separate window (id 12582919, title `Export`, 1096×843 at (172,71), showing `Name: model.stl`; `r1-browse-native.png` — native OS picker, out of scope per D-F10-4). The egui Export dialog stays open behind it.
- Real keyboard path in the native picker: `Ctrl+L` → typed `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/model.stl` → Enter → picker closes, active window returns to Fettle.
  - Automation note: the GTK picker returned `model.stl.stl` (it appended `.stl` when the full path was typed via the location bar) — native-picker behaviour, not an app defect; the exported file is 684 B at `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/model.stl.stl`.
- Back in the Export dialog (`r1-export-after-browse.png`): `File name` now shows `model.stl.stl` (OCR: `Filename model.stl.stl`); a11y nodes identical to §1 (still `Export`, `File name`, `Browse…`, `Format`, `Units`, `Scope`, buttons) — whole-tree path search again **0 hits**. The chosen folder `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out` is stored invisibly in `browse_dir`; nothing tells the user where the file will land.

### 3. Export outside cwd — status drops the folder

- Click `Export` → dialog closes; file written at `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/model.stl.stl` (exists, 684 bytes; no `model.stl*` in the repo root).
- Status bar (`r1-export-status.png`): **`Exported "Box 1" → model.stl.stl (12 tris).`** — a11y label (22, 778, 246, 16); OCR `Exported "Box 1" — model.stl.stl (12 tris).` Normal styling. The folder is gone: the user cannot tell where the file went.
- Code at `98df73d` (`crates/app/src/lib.rs`): `try_export` builds `path` from `browse_dir`/`project_dir` + `file_name`, but `display` ends in `Err(_) => dlg.file_name.clone()` when the destination is not under cwd (`strip_prefix(current_dir)` fails) — the bare-name behaviour observed. Engine line format `Exported "{name}" → {display_path} ({n} tris).` unchanged.

### Why it matters (UX)

The owner's flow — browse to a folder, accept, export — never confirms the destination before writing or after; the only place the folder appears is the OS picker while it is open. If the user opens the dialog later or reuses it, the hidden `browse_dir`/`project_dir` can point anywhere (cwd, last opened project, last Browse) with no on-screen trace, and a successful export outside the working folder reports only a bare file name, so the user has to go hunting for the file. Contract: `UX_DELTA.md` §1–§4; checks 83–86.

## Captures (`docs/phase3-fix10/shots/`)

| File | State |
|---|---|
| `r1-export-dialog.png` | First open of `File ▸ Export…` (Box 1 scene): `File name [model.stl] [Browse…]`, `Format`, `Units`, `Scope`, `Export`/`Cancel` — no folder/path |
| `r1-browse-native.png` | Native GTK save picker opened by `Browse…` (out of scope per D-F10-4) |
| `r1-export-after-browse.png` | Back in the Export dialog after choosing a folder in the native picker: `File name` shows `model.stl.stl`, still no destination row/path |
| `r1-export-status.png` | Post-export status: `Exported "Box 1" → model.stl.stl (12 tris).` — bare name, folder dropped (file actually in `/home/sheppe/.hermes/cache/scratch/fettle-fix10/out/`) |

**Next:** R2 real-pointer review after DR10-T2 — checks 83–86 (destination row on open/Browse/typed paths, truncation+tooltip at 488 px, all dialog states, post-export status inside/outside cwd), UX-10-1 closure, `r2-*.png`.
