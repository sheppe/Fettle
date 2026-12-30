# phase3-fix14 after-R2 — real-pointer capture of the owner ship repair (normal + deep) on `:20`

**App:** `tester/after_r2_pin/fettle-app` sha256 `609c59cf147737b4077af4035dc899d28e542a4e0c092e46a7100cf5b0fd0ad7`
(release build from clean `git archive 8ee9867`, the final code pin).
**Fixture:** owner `DnD_-_Ship_2.stl` sha256 `8caa4f02…e670`, via `.fettle` wrapper `tester/ui/r1/ship.fettle`
(582,560 B, 24,918 tris). **Method:** Xvfb `:20` 1440×900, app window 1280×800 at (6,71), real pointer
xdotool, `import -window root`, tesseract `-l deu` (3× crops for dense lines). CLI/JSON parity evidence:
`../probes/owner_normal.json`, `../probes/owner_deep.json` (same binary).

| Shot | Action | Observed (OCR; tesseract artefacts like `Ehin`/`Fragile` are OCR noise) |
|---|---|---|
| `01_open.png` | app `--open ship.fettle` | object `DnD_-_Ship_2`, 24,918 tris |
| `04_dialog.png` | select row (70, 226) → `Modify` (205, 86) → `Repair` (220, 117); synchronous | dialog `Repair report — "DnD_-_Ship_2"` · `Before/After: 24,918 tris, not watertight, volume 690,938.5 mm³` · `Found 29 self-intersections (blocking) …` · `Could not fix: 25 self-intersections (blocking) — 4 of 29 intersecting triangle pairs …` · `Found 12 non-manifold vertices (blocking) …` / mixed `Could not fix: 12 non-manifold vertices (blocking) — separated 6 of 12; 6 still have …` · `Found 3 disconnected pieces (warning) …` · **`Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.`** · **`Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`** |
| `05_dialog_bottom.png`, `crop_bottom.png` | scroll to bottom (30 notches) — dialog grew taller with the thin-wall lines; footer at y ≈ 697–710 | full Result incl. `mm < 0.8 mm.` · `Try deep repair (slower)` + `Close` |
| `06_deep_busy.png` | click `Try deep repair (slower)` (735, 704) | busy `Deep repairing… 2/5 rounds · 0.8 s` |
| `07_deep_dialog.png` | dialog re-rendered ~2.4 s | deep report |
| `08_deep_bottom.png`, `crop_deep_bottom.png` | scroll to bottom (40 notches) | deep Result: `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.` — **order: verdict → NOT watertight → thin-wall suffix → deep Note** · `Try deep repair (slower)` still offered |
| `09_after_close.png`, `09_status_strip.png` | click `Close` (853, 712) | dialog closed · status bar left: `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh …` (visually truncated per UI-T4) · right `Repair: "DnD_-_Ship_2" — 1 issue r…` · scene stays 24,918 tris |

Notes:
- **F14-2 closed in the UI**: the `Found 362 thin-wall areas (warning) …` item and the
  `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` Result suffix are back (they were absent in the
  R1 capture `../after_r1/ui/`).
- CLI == dialog == status for the Result sentence (CLI stdout in `owner_deep.json` ends with the same
  string); app and CLI numbers equal (29 → 25 pairs, 12 → 6 NM, 362 thin areas).
- Dialog height grew (fewer visible lines at rest; the Result wraps 4 lines + Note) — UX R2 owns the
  layout judgement at 1280×800 / 960×600; footer buttons remained reachable at y ≈ 697–712 in the
  1280×800 run.
