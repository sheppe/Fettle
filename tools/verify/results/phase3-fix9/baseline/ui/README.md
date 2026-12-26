# phase3-fix9 — baseline UI capture on `:20` (`f8c042b`)

**Binary:** `target/release/fettle-app` sha256 `e81d201b116f0fc3eb8dabed07873bc1a0a45361099482f119fc3fea33f0d252` (release build of the clean `f8c042b` tree, `cargo build --release -p fettle-cli -p fettle-app` at 11:56).
**CLI:** `target/release/fettle` sha256 `8af571e0bf9114bbb5c1743233d03fc4bb3ff043ea9d9b64eac08ef85a4895e0`.
**Display:** `. /home/sheppe/.hermes/cache/scratch/fettle-bool/desk.sh` → `DISPLAY=:20`, 1440×900; Fettle window 1280×800 at screen origin (6, 71). `pkill -x fettle-app` used between runs.

## Fixture (scratch only)

`dragon_repaired.fettle` — the repaired dragon head (500,040 tris, sha `b972c440…e3d0`) wrapped
into a `.fettle` project by `fettle run`: `{"cmd":"import", path=…/dragon_repaired.stl}` then
`{"cmd":"save","path":"dragon_repaired.fettle"}` (output `Saved scene: 1 object → dragon_repaired.fettle`).
`--open` only opens `.fettle` projects in this build (`--open …dragon_repaired.stl` shows
`Cannot open …: the project file is corrupt or truncated (invalid scene data)`), so the wrapper is required.

## Repeatable flow (real pointer, xdotool + `import -window root` + tesseract TSV)

Launch: `./target/release/fettle-app --open <scratch>/ux-projects/dragon_repaired.fettle` (wait ~9 s).
Screen coordinates are from the 1440×900 root capture; window-relative = screen − (6, 71).

1. Click `+ Add ▾` (screen `720,118`) → palette opens → click `Add Box` (`775,170`).
   Box 1 appears at default: status `Box 1 — selected - primary - 20 × 20 × 20 mm`, properties Position (0, 0, 10).
   (A first attempt clicked the axis badges at x=1040 instead of the value fields and hit Backspace,
   deleting Box 1; the object counter then named the replacement **Box 2** — this capture uses Box 2.)
2. Position the primitive through the Properties numeric fields (Transform ▸ Position; fields sit at
   screen `1070,462` / `1160,462` / `1248,462`): click field, Ctrl+A, type `50`, `100`, `50`, Enter each.
   Properties then read X=50, Y=100, Z=50; status `Moved "Box 2" by (0, 0, 40) mm — origin (50, 100, 40) mm.`
3. Select the dragon first, then Ctrl+click the box: click the `dragon_repaired` row in Objects
   (`75,226`), then Ctrl+click the `Box 2` row (`55,259`).
   Status: `Selected 2 objects: "dragon_repaired" (primary), "Box 2". Subtract: "dragon_repaired" − "Box 2".`
   Viewport strip: `2 selected - primary: dragon_repaired - 102.6 x 200 x 133 mm`.
4. Click `Combine` (`148,84`) → click `Subtract` in the menu (`158,140`).
5. Busy at ~1.2 s: `Subtracting... 1.2 s` (status strip; async path, 500,040 + 12 tris > 20k).
6. After ~8 s: the red error state — status error pill and viewport error banner both read
   `Boolean: the boolean could not produce a valid solid. No output written.`
   Scene unchanged: Objects list still `dragon_repaired` + `Box 2` (2 objects, 500,052 tris),
   selection unchanged.

## Evidence files

| File | What it shows |
|---|---|
| `01_project_opened.png` | app opened with `dragon_repaired.fettle`, 1 object |
| `03_box_added.png` | Box added (`Box 1 — selected - primary - 20 × 20 × 20 mm`) |
| `06_two_selected.png` | two selected, primary = dragon, `Subtract: "dragon_repaired" − "Box 2"` |
| `08_subtract_busy.png` | busy card/status `Subtracting... 1.2 s` |
| `09_result_error.png` | final state: error pill + banner with the generic sentence, scene unchanged |
| `09_banner_crop.png` | 2× crop of the viewport error banner; red text RGB (255, 107, 90) = `0xff6b5a`, bbox x 258..987 y 187..234 |
| `09_status_crop.png` | 2× crop of the status error pill; red dot RGB (255, 107, 90), text `Boolean: the boolean could not produce a valid solid. No output written.` |
| `ocr.txt` | full OCR of the final screenshot + banner/status crops |

Observed text (OCR, confirmed against the harness case at baseline):
`Boolean: the boolean could not produce a valid solid. No output written.` — the owner's sentence,
shown in the error pill and the viewport error banner after an async Subtract of Box 2 (20×20×20 at
(50,100,50)) from `dragon_repaired` with the dragon selected first. No result object was created.
