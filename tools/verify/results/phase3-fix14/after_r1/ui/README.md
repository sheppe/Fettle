# phase3-fix14 after-R1 — real-pointer capture of the owner ship repair (normal + deep) on `:20`

**App:** `tester/after_r1_pin2/fettle-app` sha256 `55426d010a457cda06b0ef72188ac1cefb5772a717813a83f51273ec3385a2a6`
(release build from clean `git archive d08c355` — engineer R1 pin: `d09d076` + `d08c355`).
**Fixture:** owner `DnD_-_Ship_2.stl` sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`,
via `.fettle` wrapper `tester/ui/r1/ship.fettle` (582,560 B; `fettle run` import+save, 24,918 tris).
**Method:** Xvfb `:20` 1440×900, app window 1280×800 at (6,71), real pointer xdotool, `import -window root`,
tesseract `-l deu` (crops for dense rows). Machine-readable evidence: `../probes/owner_normal.json`
and `owner_deep.json` (same binary, CLI + JSON; app + CLI numbers match: 29 → 25 pairs, 6/12 NM).

| Shot | Action | Observed (OCR; tesseract typos like `Fixed`/`repeir` kept as artefacts) |
|---|---|---|
| `01_open.png` | app `--open ship.fettle` | object `DnD_-_Ship_2` (24,918 tris) |
| `04_dialog.png` | select row (70, 226) → `Modify` (205, 86) → `Repair` (220, 117); **sync, dialog immediate** | `Repair report — "DnD_-_Ship_2"` · `Before: 24,918 tris, not watertight, volume 690,938.5 mm³` / `After: 24,918 tris, not watertight, volume 690,938.5 mm³` · `Found 29 self-intersections (blocking) — faces pass through each other.` · `Could not fix: 25 self-intersections (blocking) — 4 of 29 intersecting triangle pairs resolved; 25 remain. …` · `Found 12 non-manifold vertices (blocking) — …` · `Could not fix: 12 non-manifold vertices (blocking) — separated 6 of 12; 6 still have touching fans after export. …` (UX §2 mixed sentence) · `Found 3 disconnected pieces (warning) …` — **no thin-wall line/warning (F14-2)** |
| `05_dialog_bottom.png` | scroll to bottom | **`Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight.`** · `Try deep repair (slower)` + `Close` buttons at y ≈ 670–683 (`05_buttons_strip.png`) |
| `06_deep_busy.png` | click `Try deep repair (slower)` (735, 677) | busy `Deep repairing… 2/5 rounds · 0.8 s` |
| `07_deep_dialog.png` | dialog re-rendered ~2.4 s | deep report |
| `08_deep_bottom.png` | scroll to bottom (30 notches) | deep report: `Could not fix: 12 non-manifold vertices (blocking) — separated 6 of 12; 6 still have touching fans after export. …` (same UX §2 text — the d09d076 "vertex/vertices after deep repair" copy is gone) · **`Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.`** · deep offer still shown |
| `09_after_close.png`, `09_status_strip.png` | click `Close` (853, 677) | dialog closed; status bar left: `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh …` (visually truncated per UI-T4) · right `Repair: "DnD_-_Ship_2" — 1 issue r…` · scene stays 24,918 tris (partial outcome not applied — engine `repair_for_ui` contract) |

Notes:
- CLI (`../probes/owner_normal.json` / `owner_deep.json`) and dialog agree: `Result:` sentence,
  `Found`/`Could not fix` lines, counts (29→25 pairs, NM 12→6), deep note sentence identical.
- F14-2 (open at this pin): no thin-wall warning in dialog/JSON/Result — the repair thickness pass
  runs only on strict topology and the mixed output keeps 6 NM vertices (baseline showed
  `Found 362 thin-wall areas …` + `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`). UX check 96
  expects the line; coordinator/UX ruling pending (engineer report Q2).
- Not re-captured: earlier d09d076 capture is superseded (it showed `Could not repair — …` and the
  deep "6 vertex/vertices … after deep repair" copy; both fixed in `d08c355`).
