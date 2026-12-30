# Phase 3.8-fix 7 (phase3-fix14) — UX R2 review: real-pointer verification of checks 96–98 at `8ee9867`

**Reviewer:** @ux-designer · **Ticket:** R14-T4 · **Code pin:** `8ee9867` (`fix(repair): thin-wall advisories on closed meshes with residual bowtie pins (DR14-T2 R2)`; R1 baseline `9cfd001`) · **Review HEAD:** `058659b` (`git diff 8ee9867 HEAD -- crates` empty) · **Binaries:** `fettle` sha256 `15a81dc1564728a71d116655a93c2a95dbe79c21a91b33be38722c0768e2994a`, `fettle-app` sha256 `f32631a8c7b4b8d75c218e56a97caf167c14ec77e58824b4f5e281d9dd08f127` (built 09:50 at the pin) · **Rulings:** D-F14-7…11 (`RULINGS.md`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) §1/§2 amended + §7 · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Owner file:** `DnD_-_Ship_2.stl` sha256 `8caa4f02…e670` (scratch `ux/working.stl` only) · **Desktop:** `:20` 1440×900; real pointer (File ▸ Import… → native picker → units → `Repair now` → dialog → `Try deep repair (slower)`); AccessKit→AT-SPI + OCR + pixel probes; CLI `--json`; no vision call.

## Verdict

**PASS at `8ee9867`.** **Check 96 PASS** (owner ship normal repair, mixed outcome, honest copy, deep offer, layout), **check 97 PASS** (deep stops after 2 rounds with the no-progress Note in dialog `Result:` + status + CLI + JSON), **check 98 PASS** (clean control deep adds nothing extra). **UX-14-1, UX-14-2 and UX-14-3 are CLOSED**; **no new findings** (`UX-14-4…`: none). Thin-wall advisories are back on the mixed outcome per D-F14-10 (362 areas + `Warning: thin walls …` suffix, clause order `Warning:` before `Note:`). CLI and app numbers now match exactly (25 pairs, 6 NM vertices, 2 found / 0 fixed / 2 remaining).

| Check | R2 verdict | One-line evidence |
|---|---|---|
| **96** owner ship normal repair — mixed outcome copy + layout | **PASS** | App `:20` import → banner → `Repair now` → dialog 562×530 at (359,135)–(920,664): `Before: 24,918 tris, not watertight…` / `After: 24,918 tris, not watertight…` (strict false from 6 NM); `Found 29 self-intersections (blocking) — faces pass through each other.`; `Could not fix: 25 self-intersections (blocking) — 4 of 29 intersecting triangle pairs resolved; 25 remain. …`; `Found 12 non-manifold vertices (blocking) …`; `Could not fix: 12 non-manifold vertices (blocking) — separated 6 of 12; 6 still have touching fans after export. …`; `Found/Left unchanged: 3 disconnected pieces (warning)…`; `Found 362 thin-wall areas (warning)…`; `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; `Try deep repair (slower)` (652,617,155×32) + `Close` (816,617,88×32) inside, gap 15; 960×600 dialog 562×530 at (199,35)–(760,564), buttons (492,517)/(656,517) inside gap 15, no scrollbar/clipping; CLI identical. |
| **97** deep-stop honesty on the ship | **PASS** | Busy `Deep repairing… 1/5 rounds · 0.8 s` then `2/5 rounds · 1.5 s` + `Cancel operation` (684,92,112×32); dialog after 1.57 s 562×546 at (359,127)–(920,672), same items + `Result:` 505×64 (4 lines) ending exact `Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.`; 960×600 dialog 562×546 at (199,27)–(760,572), buttons (492,525)/(656,525) inside gap 15, no scrollbar; status after Close same full sentence (a11y full, painted 721×16, tooltip full); CLI `Result:` identical; JSON `deep {rounds:2, watertight:false, elapsed_s:1.417, stopped:"no_progress"}`, `notes[] {code:"deep_repair_no_progress", level:"info", message:<exact>}`, no warnings duplicate. |
| **98** clean control deep | **PASS** | CLI `fettle repair box10.stl --deep --json` exit 0: `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, `deep {rounds:1, watertight:true, elapsed_s:0.0, stopped:"clean"}`, `notes[] []`. App: start-card `Box` chip → Repair → no dialog, no deep offer, status `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, summary `Repair: "Box 1" — watertight`; no stop note anywhere. |
| **UX-14-1** deep silent stop (P1) | **CLOSED** | Fixed: 2 rounds, stop Note in dialog/status/CLI, JSON `deep.stopped` + `notes[]`, busy card shows rounds; no repeated identical silent report. |
| **UX-14-2** bowtie adds pairs (P1) | **CLOSED** | Pairs **29 → 25** (0 new, 4 resolved), NM **12 → 6** (`split_bowtie_vertices` count 6, issue outcome `partial`, detail `{separated:6, remaining:6}`), exact mixed NM copy + `4 of 29 … resolved; 25 remain` self-pair copy; never `Fixed:` for NM (remaining 6); no worse-than-found numbers. |
| **UX-14-3** app vs CLI count (P3) | **CLOSED** | App dialog and CLI report now agree exactly on the same file: 25 pairs, 6 NM, `2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices)`, identical deep Note and counts. |

## Check 96 — owner ship normal repair (PASS, real pointer + CLI)

**Flow:** blank app → `File ▸ Import…` → native picker (`…/ux/working.stl`) → `Import STL — units` → `Import` → non-watertight banner `Not watertight — repair it now?` → `Repair now` → dialog.

- **Modal 1280×800:** border `(359,135)–(920,664)` = **562×530** (≤ 576 cap; no dialog scrollbar). Labels (a11y extent; all wrap inside 528 px body, no clipping):
  - `Repair report — "working"` (376,153,200,20)
  - `Before: 24,918 tris, not watertight, volume 690,938.5 mm³` (376,201,351,16)
  - `After: 24,918 tris, not watertight, volume 690,938.5 mm³` (376,223,341,16) — matches CLI/JSON `result.watertight=false` (strict false: 6 NM vertices remain)
  - `Found 29 self-intersections (blocking) — faces pass through each other.` (376,257,427,16)
  - `Could not fix: 25 self-intersections (blocking) — 4 of 29 intersecting triangle pairs resolved; 25 remain. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (376,279,**523×48** = 3 lines)
  - `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` (376,333,508,32)
  - `Could not fix: 12 non-manifold vertices (blocking) — separated 6 of 12; 6 still have touching fans after export. Still the exported mesh is not watertight. Try: inspect the remaining bowtie vertices and re-run repair.` (376,371,**508×48** = 3 lines)
  - `Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.` (376,425,525,16) · `Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.` (376,447,485,32)
  - `Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (376,485,492,32) — restored per D-F14-10
  - `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (376,535,**505×48** = 3 lines); OCR confirms painted text incl. `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- **Buttons:** **`Try deep repair (slower)` (652,617,155×32)** + **`Close` (816,617,88×32)**, enabled, inside modal, bottom gap **15**, right gap **16**; no unchecked note; status bar under dialog `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (22,778,721,16).
- **960×600:** border `(199,35)–(760,564)` = **562×530**; buttons `Try deep repair (slower)` (492,517,155×32) / `Close` (656,517,88×32) inside, gap 15, right gap 16; **no dialog scrollbar**, all labels/Result painted fully (no clipping); modal inside window.
- **CLI parity:** `fettle repair working.stl --json` (0.767 s, exit 1) prints the exact same found/could-not-fix/Result lines and JSON: `status partially_repaired`, `issues_found 2, issues_fixed 0, issues_remaining 2`, `self_intersections blocking partial 25 detail {found_pairs:29, intersecting_pairs:25}`, `nonmanifold_vertices blocking partial 12 detail {remaining:6, separated:6}`, `thin_walls warning 362`, `disconnected_pieces warning 3`, `actions split_bowtie_vertices 6`, no unchecked note.

## Check 97 — deep stop on the ship (PASS, real pointer + CLI)

- **Busy:** `Deep repairing… 1/5 rounds · 0.8 s` (`r2-deep-busy-1280.png`) → `Deep repairing… 2/5 rounds · 1.5 s` (`r2-deep-busy-2-1280.png`) + `Cancel operation` (684,92,112×32); dialog returned 1.57 s after click.
- **Dialog after deep (1280×800):** border `(359,127)–(920,672)` = **562×546** (≤ 576 cap; no dialog scrollbar). Items identical to check 96; only `Result:` changes to `Result: Partially repaired — 2 found, 0 fixed, 2 remaining (self-intersections, non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.` (376,527,**505×64** = 4 lines; OCR confirms painted incl. `Warning:` before `Note:`). Buttons `Try deep repair (slower)` (652,625,155×32) + `Close` (816,625,88×32) inside, gap 15, right gap 16; deep offer still shown.
- **960×600:** border `(199,27)–(760,572)` = **562×546**; buttons (492,525)/(656,525), inside gap 15; no dialog scrollbar; dialog fully inside window (top 27 / bottom 27 margin); no clipping.
- **Status after Close:** full sentence in the accessible name (painted 721×16, truncated visually; hover tooltip shows the full sentence incl. `Note: deep repair stopped after 2 rounds — …`), identical to dialog/CLI.
- **JSON:** `deep {rounds:2, watertight:false, elapsed_s:1.417, stopped:"no_progress"}`; `notes[] [{"code":"deep_repair_no_progress","level":"info","message":"Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain."}]`; no duplicate in `warnings[]`; `result.watertight=false`; issues/actions as check 96; `thin_walls` still present on deep.
- **CLI:** `fettle repair working.stl --deep --json` (1.792 s, exit 1) stdout `Result:` line byte-identical to the dialog/status; no separate note line outside `Result:`.

## Check 98 — clean control (PASS, CLI + app)

- **CLI** `fettle repair box10.stl --deep --json`: exit 0, `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, `deep {rounds:1, watertight:true, elapsed_s:0.0, stopped:"clean"}`, `notes[] []`, no `Note: deep repair stopped…`.
- **App** (start card `Box` chip → Repair): no report dialog (clean, 0 warnings), no `Try deep repair (slower)` offer, status `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, summary `Repair: "Box 1" — watertight`; no stop note (`r2-clean-control-1280.png`).

## Eyes-on / regression

- fix11 dialog chrome holds with the longer mixed/deep copy at both sizes: modal heights 530 / 546 (≤ 576 at 960×600), body scrolls not needed, Result wraps 3/4 lines inside 505 px, footer fixed outside body with 15 px bottom gap, both buttons full 32 px inside; no clipping/overflow anywhere.
- Clause order verified on paint: `… Mesh is NOT watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped …` (Warning before Note, D-F14-11).
- `After:` reads `not watertight` (not watertight-but-printable) consistent with JSON `watertight=false`; never `Repaired`/`Checked`/`Already clean` for the ship; honest `Fixed:` absent for NM (remaining 6); thin walls 362 restored.
- No other screens changed; boolean/other copy untouched; checks 81/82/94/95 unchanged (fix13 wording authoritative; D-F14-9 downstream numbers are tester re-baselined).

## Findings

- **UX-14-1 (P1): CLOSED. UX-14-2 (P1): CLOSED. UX-14-3 (P3): CLOSED** (app == CLI numbers at the pin).
- **New findings (`UX-14-4…`): none.**

## Captures (`docs/phase3-fix14/shots/`)

| File | State |
|---|---|
| `r2-normal-dialog-1280.png`, `r2-normal-dialog-footer-crop.png` | Normal ship report: mixed outcome copy, 362 thin walls, `Partially repaired — 2 found, 0 fixed, 2 remaining … NOT watertight … Warning: thin walls …`; footer deep offer + Close inside |
| `r2-normal-dialog-960.png` | Same dialog 562×530 at 960×600 (buttons inside gap 15, no scrollbar) |
| `r2-deep-busy-1280.png`, `r2-deep-busy-2-1280.png` | Busy `Deep repairing… 1/5 rounds · 0.8 s` → `2/5 rounds · 1.5 s` + `Cancel operation` |
| `r2-deep-after-1280.png`, `r2-deep-result-crop.png` | Deep report 562×546 with 4-line `Result:` ending `Note: deep repair stopped after 2 rounds — no further progress: 25 self-intersections (blocking) and non-manifold vertices remain.` |
| `r2-deep-after-960.png` | Deep report 562×546 at 960×600 (buttons inside gap 15, no scrollbar) |
| `r2-status-after-1280.png`, `r2-status-after-1280-tooltip.png` | Status after Close keeps the full `Result: … Note: …` sentence; hover tooltip full |
| `r2-clean-control-1280.png` | Clean control: Box 1 repaired → `Already clean — 0 issues found…`, no dialog/deep offer/stop note |

**Recommendation:** accept R14-T3 R2 PASS at `8ee9867`; close UX-14-1/2/3; no further UX round needed for phase3-fix14.
