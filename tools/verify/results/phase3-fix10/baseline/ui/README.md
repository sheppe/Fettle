# phase3-fix10 baseline UI evidence — Export dialog destination visibility (98df73d)

Method: real pointer on Xvnc `:20` (1440x900) with the pinned baseline app build.

- Binary: `/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/pin/fettle-app-baseline-98df73d`
  (sha256 `a5bb04d26c70a356525714ea75a34cd39bf91a04cd786ad0c457253f8a92ddd4`, built at `98df73d`,
  copy of the pinned build; `fettle-cli` sha `4dcdd7e0…`).
- Launched: `env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET <app> --open <tester>/baseline/scene.fettle`
  from cwd `/home/sheppe/projects/fettle` (the session env has `WAYLAND_DISPLAY=wayland-1`; without
  unsetting it winit opens on the Wayland session, not on `:20`). Window 1280x800 at (6,71).
- Scene: `tester/baseline/scene.fettle` created with `fettle run` (`add box 20×20×20` + `save`),
  one object `Box 1`, 12 tris. Project dir = `<scratch>/fettle-fix10/tester/baseline` (outside cwd).
- Opened the Export dialog by clicking the toolbar `↑ Export` button at window-relative (203,66)
  with `xdotool mousemove … click 1` (Ctrl+E did not reach the window; the click does).
- Submitted the export with Enter in the autofocused `File name` field.
- Script: `ui_baseline_capture.sh` (copy kept here).

Evidence (OCR via `tesseract -l deu`, the only traineddata installed; vision-checked crops):

| File | What it shows |
|---|---|
| `00_scene_open.png` | app window with Box 1 open (`Opened scene.fettle — 1 object, format version 1.`) |
| `01_export_dialog_open.png` | Export dialog open — **no folder/path row** |
| `crop_dialog_baseline.png` | dialog crop: `Export`; `File name [model.stl] [Browse…]`; `Format STL/OBJ/3MF`; `Units mm/cm/in`; `Scope Selection/All visible`; `Cancel` / `Export`. **No destination row** |
| `02_after_export.png`, `02b_after_export_no_hover.png` | after Enter: dialog closed; status line **`Exported "Box 1" → model.stl (12 tris).`** (bare file name) |
| `ocr_01_export_dialog_open.txt`, `ocr_02_after_export.txt` | OCR text dumps |
| `a11y_attempt.txt` | AT-SPI dump attempt: `org.a11y.atspi.Registry: unit failed` on the bot desktop DBus (no registry) -> real-app a11y tree unavailable here; widget-level a11y text is covered by the harness AccessKit tree (`ui_fix16_*`) |

Side effects: `model.stl` (684 B, 12 tris) written to
`/home/sheppe/.hermes/cache/scratch/fettle-fix10/tester/baseline/model.stl` (the app's real
project-folder export target — outside the repo cwd). `pkill -x fettle-app` closed the app.

Baseline verdict: **FAIL** (owner complaint reproduced): Export dialog shows only `File name`
and `Browse…`; no folder on first open; post-export status drops the folder
(`→ model.stl` instead of the full path) for a destination outside cwd.
