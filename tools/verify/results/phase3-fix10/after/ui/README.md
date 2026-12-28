# phase3-fix10 after-fix real-pointer UI evidence — code pin 70e4929 (DR10-T2)

Method: same real-pointer harness as baseline (`:20`, 1440x900, pinned fixed app build
`target/release/fettle-app` sha256 `2a02a3bd…`, launched from cwd `/home/sheppe/projects/fettle`
with `env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET … --open <scene.fettle>`; window 1280x800 at (6,71);
toolbar `↑ Export` clicked at window-relative (203,66); Enter submits). OCR: `tesseract -l deu`.

## 1. Short project path outside cwd (`short_*`)

Project: `<scratch>/fettle-fix10/t16ui/scene.fettle` (52-char folder, outside cwd; one `Box 1`, 12 tris).

- `short_01_export_dialog_open.png` + `short_ocr_dialog.txt`: the Export dialog **shows
  `Save to /home/sheppe/.hermes/cache/scratch/fettle-fix10/t16ui`** directly under `File name`
  and above `Format` on first open (no Browse) — **D-F10-1 / UX check 83 visible fix confirmed**.
  (The dialog row is untruncated at 52 chars.)
- `short_02_after_export.png` + `short_ocr_after_export.txt` + `short_status_crop2.png`: after Enter
  the dialog closes and `model.stl` (684 B, 12 tris) is written into
  `…/fettle-fix10/t16ui/model.stl` (outside cwd). **The visible status bar reads
  `Exported "Box 1" → model.stl (12 tris).` — the folder is still stripped.**
  **FINDING F10-1 (P1, OPEN)**: `status_bar` renders `status_display_names(&self.status)`
  (`crates/app/src/lib.rs` ~185–218, called ~5860), which rewrites every whitespace token
  containing `/` to its file name. The in-memory status string is the correct full path
  (`status_message()` → `Exported "Box 1" → /home/…/t16ui/model.stl (12 tris).`), but the painted
  status label (and its accessible name) loses the folder — so UX check 86 / D-F10-2 fails on
  screen for outside-cwd AND inside-cwd destinations (the harness painted-text checks fail for
  all four status variants at this pin).

## 2. Long project path (`long_*`)

Project: 183-char nested folder
`<scratch>/fettle-fix10/t16ui-long/f16-long-folder-segment-01-xxxx…/f16-long-folder-segment-02-xxxx…/f16-long-path-tail-MARKER-04`.

- `long_01_export_dialog_open.png` + `long_ocr_dialog.txt`: row shows middle-truncated
  `/home/sheppe/.hermes/cache/…/…-MARKER-04` style value (prefix `/`, `…`, folder tail kept) inside
  the dialog (harness: ≤ 56 chars, ≤ 420 px, 16 px line). **UX check 85 visual fix confirmed.**
- `long_02_row_hover.png` + `long_ocr_hover.txt`: hovering the row pops a tooltip whose wrapped
  lines are the **full resolved path** (OCR reads the full nested path, wrapped) — full path
  reachable ✓.

## Scripts
`ui_after_capture.sh` (short), `ui_after_long.sh` (long) — copies from
`/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/`.

## Summary of after real-pointer results at 70e4929

| Check (UX 83–86) | Result |
|---|---|
| 83 destination row visible on open, correct folder, read-only Label, no focus stop, autofocus/Enter | **PASS** (real pointer + harness) |
| 84 row tracks Browse / relative subpath / typed absolute; displayed == written | **PASS** (harness; native picker via `QueueFileDialog` seam) |
| 85 long path truncation + tooltip full path + fits | **PASS** (real pointer + harness) |
| 86 post-export status shows real destination (full path outside cwd, relative inside) | **FAIL — F10-1 (P1)**: visible status bar collapses every path token to the bare file name via legacy `status_display_names`; state string is correct, painted/accessible status label is not |
