# phase3-fix9 — after-fix UI capture on `:20` (code pin `3284083`)

**Binary:** `target/release/fettle-app` sha256 `380fa5866475ad5e69106a7bb7314037a24071471882b8515e5f7ce1c6cd33d1`
(release build of `3284083`, 2026-12-26 13:06; CLI `4dcdd7e0…`).
**Display:** `. /home/sheppe/.hermes/cache/scratch/fettle-bool/desk.sh` → `DISPLAY=:20`, 1440×900
(1280×800 window at 6,71). `WGPU_BACKEND=gl` was set for this launch because the default
(wgpu Vulkan/lavapipe) adapter failed to start during host memory pressure
(`error: the Fettle window could not start: WGPU error: Not enough memory left.` — also on a blank
scene); the GL backend renders the same UI. `pkill -x fettle-app` before/after.

## Flow (identical coordinates to `baseline/ui/README.md`; fresh process → box is `Box 1`)

`./target/release/fettle-app --open <scratch>/tester/ui/projects/dragon_repaired.fettle`
→ `+ Add ▾` (720,118) → `Add Box` (775,170) → Properties Position fields (1070/1160/1248, 462)
set X=50, Y=100, Z=50 → click `dragon_repaired` Objects row (75,226), Ctrl+click `Box 1` row
(55,259) → `Combine` (148,84) → `Subtract` (158,140).

## Observed at `3284083`

- Selection: `Selected 2 objects: "dragon_repaired" (primary), "Box 1". Subtract: "dragon_repaired" − "Box 1".`
  (`06_two_selected.png`).
- Busy ~1.3 s after click: `Subtracting... 1.3 s` (`08_subtract_busy.png`).
- Final state (`09_result_success_note.png`, `10_result_late.png`, `ocr.txt`):
  - status: `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired"
    (1 object, 499,822 tris).` — the Boolean success line, **no** `could not produce a valid solid`.
  - amber non-modal viewport note banner (amber pixels RGB (240,178,74), bbox x 258..896, y 187..234):
    `Note: the result inherits self-intersections from "dragon_repaired".` with a `Dismiss` button
    (`09_note_banner_crop.png`).
  - scene updated: Objects list shows only `dragon_repaired` (1 object, 499,822 tris — box removed);
    Properties `Triangles 499,822`.
- No error pill, no error banner.

This matches the harness case `ui_fix15_boolean_dragon_subtract` (same 499,822 tris / volume
344,096.686 mm³, strict, kernel valid, `inspect.self_intersecting=true` + exact note banner).
