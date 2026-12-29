# phase3-fix13 after-R2 — real-pointer capture of the Branch A pre≠post dialog + status bar

**App:** `tester/after_r2_pin/fettle-app` sha256 `9b9949cdcca56bac71282fdf608a839d85a12bf9eacd9299ced988f027c56c92`
(release build from clean `git archive 919e0e3`; binary copy because `crates/app/build.rs`
embeds the git SHA).
**Fixture:** raw owner owlbear `Owlbear_Cub_01_32mm.stl` sha256
`36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df`, loaded through a `.fettle`
wrapper made with `fettle run` import + save (`tester/ui/r2/owlbear_raw.fettle`, 38,396,454 B,
scratch). Repair path: normal (not deep) → D-F13-7 numbers 785 → **1,020**.
**Method:** Xvfb `:20` 1440×900 (`desk.sh`), app window 1280×800 at (6,71); real pointer via
`xdotool mousemove … click 1`; screenshots `import -window root`; text via tesseract `-l deu`
(2×/3×  crops for dense rows/buttons). OCR typos below are tesseract artefacts; CLI/JSON strings
in `after_r2/probes/owlbear_raw.json` and `after_r2/f13_4_combine/` are the exact source.

| Shot | Action | Observed |
|---|---|---|
| `01_open.png` | app `--open owlbear_raw.fettle` | object `Owlbear_Cub_01_32mm` loaded (Objects row at ~(31–179, 214–238)); status bar `… | 1,599,871 tris | 1 objects` |
| `02_selected.png` | click Objects row (90, 226) | status `Selected "Owlbear_Cub_01_32mm".`; `Repair: …` summary right |
| `03_modify_menu.png` | click `Modify` (205, 86) | menu open; `Repair` item at ~(203–238, 113–124) |
| `04_busy.png` | click `Repair` (220, 118) | async busy card over the viewport `Repairing… 1.5 s` (1.6M > 50k → async) |
| `05_dialog.png` | dialog appeared ~24–30 s after click (polled) | `Repair report — "Owlbear_Cub_01_32mm"` · `Before: 1,599,871 tris, not watertight, volume 4,378.1 mm³` / `After: 1,600,004 tris, not watertight, volume 4,378.1 mm³` · scrollable item list with `Found 115 open holes …`, `Found 64 flipped faces …`, `Fixed: reoriented 64 faces.`, `Found 4 duplicate faces …`, then **`Found 785 self-intersections (blocking) — faces pass through each other.`** and **`Could not fix: 785 found, 1020 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`** (wraps 3 lines) · `Found 1 degenerate triangle (info) …`, non-manifold edges/vertices, `Found 14 overlapping/disconnected pieces (warning) …` · the `Result:` line starts below the fold (list is taller than the dialog) |
| `06_dialog_bottom.png` | 25 wheel-down notches at (680, 600) inside the dialog | bottom of the list: **`Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, self-intersections). Mesh is NOT watertight.`** |
| `06_buttons_strip.png`, `06_buttons_strip3x.png` | crop y 775–860, 2×/3× | buttons row at y ≈ 812–844: **`Try deep repair (slower)`** at x ≈ 669–801 (deep offer present); `Close` to its right |
| `07_after_close.png`, `07_status_strip.png` | click `Close` (≈854, 828) | dialog closed; status bar left shows the same canonical sentence, visually truncated per UI-T4: **`Result: Partially repaired — 8 found, 6 fixed, 2 remaining (open holes, self-intersections). Mesh is NOT wa…`**; right `Repair: "Owlbear_Cub_01_32mm" …` + `idle | 1,599,871 tris | 1 objects` — the scene keeps the raw 1,599,871-tri mesh because a partial repair is not applied (engine `repair_for_ui` contract; same as the harness `f14_dragon_report_honest_vs_scene` check); the CLI writes the 1,600,004-tri repaired file |

Notes:
- The numbers in the changed-count copy are unformatted integers (`785`, `1020`,
  `1035`) in dialog, CLI and JSON alike (`Could not fix: 785 found, 1020 remain …`), while
  `Before:`/`After:` use thousands separators; the R1 UX copy examples (`1,02x`) were
  placeholders — the shipped wording is the one above (CLI == dialog == status; UX R2 review is
  the copy authority).
- OCR artefacts in the shots: tesseract capitalises `Found`/`Fixed` and turns the `1020` plain
  digits cleanly; the dialog `Result:` was checked character-for-character against the CLI
  `Result:` / JSON of the same fixture (`after_r2/probes/owlbear_raw.json`).
- Not captured here: the deep-owlbear dialog (785 → 1,035; same copy pattern, CLI/JSON verified
  in `after_r2/probes/owlbear_raw_deep.json`) and the cube_spike dialog (R1 capture, unchanged
  copy).
