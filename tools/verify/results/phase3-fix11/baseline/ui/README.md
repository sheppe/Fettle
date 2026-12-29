# phase3-fix11 baseline real-pointer capture (pinned 40e4a01 app)

App: `tester/pin/bin/fettle-app` (copy of `fettle-app-baseline-40e4a01`, sha256 `902c9ad6b79a141cef008ed162c74282a9977fec10fa9b35f0e74a77fdaf0992`). Display `:20` 1440x900; window 1280x800 at (6,71) and resized to 960x600 via `xdotool windowsize`; cwd = repo root; `--open` synthetic scene (`Box 1` 20 mm cube) or the 10-tri holey scene for Export-warning/Repair-report; Import STL via toolbar Import -> native GTK dialog (Ctrl+L + path + Enter).

Method: full-root screenshots (`import -window root`) + tesseract OCR to drive menus, PIL pixel analysis for geometry: modal = border-colour (44,50,60) vertical strokes pair (width 450..590), buttons = connected ACCENT (47,182,168) / RAISED (38,43,52) / DANGER (179,58,48) fills; painted fill height = rows of the fill colour (a full 32 px button paints 31-32 rows; clipped by the body ScrollArea viewport -> 21-29 rows or missing). No AT-SPI on this desktop; the AccessKit extents/rects come from the harness (`../harness_fix17/`).

| shot | modal (x,y wxh) | primary fill h | secondary fill h | verdict |
|---|---|---|---|---|
| `1280x800_export.png` | (385,305) 522x332 | [28] | [30, 28] | **CLIPPED** |
| `1280x800_cut.png` | (385,307) 522x328 | [28] | [28] | **CLIPPED** |
| `1280x800_cut_custom.png` | (385,234) 522x473 | [28] | [28] | **CLIPPED** |
| `1280x800_hollow.png` | (405,351) 482x240 | [28] | [28] | **CLIPPED** |
| `1280x800_simplify.png` | (385,333) 522x275 | [30, 21] | [30, 26] | **CLIPPED** |
| `1280x800_emboss.png` | (365,271) 562x400 | [28] | [30, 28] | **CLIPPED** |
| `1280x800_emboss_error.png` | (365,210) 562x523 | [28] | [30, 28] | **CLIPPED** |
| `1280x800_lithophane.png` | (365,264) 562x415 | [28] | [30, 28] | **CLIPPED** |
| `1280x800_preferences.png` | (385,304) 522x335 | [28] | [28] | **CLIPPED** |
| `1280x800_about.png` | (405,321) 482x300 | [28] | [] | **CLIPPED** |
| `1280x800_kbdshortcuts.png` | (385,195) 522x552 | [32] | [] | **PASS** |
| `1280x800_savechanges.png` | (405,388) 482x166 | [28] | [28] | **CLIPPED** |
| `1280x800_exportwarn.png` | (385,294) 522x354 | [28] | [30, 28, 28] | **CLIPPED** |
| `1280x800_repairreport.png` | (365,332) 562x278 | [32] | [] | **PASS** |
| `1280x800_importstl.png` | (405,344) 482x254 | [28] | [28] | **CLIPPED** |
| `960x600_export.png` | (225,205) 522x332 | [28] | [30, 28] | **CLIPPED** |
| `960x600_cut.png` | (225,206) 522x329 | [28] | [28] | **CLIPPED** |
| `960x600_cut_custom.png` | (225,135) 522x472 | [28] | [28] | **CLIPPED** |
| `960x600_hollow.png` | (245,253) 482x236 | [28] | [28] | **CLIPPED** |
| `960x600_simplify.png` | (225,235) 522x273 | [30, 21] | [30, 26] | **CLIPPED** |
| `960x600_emboss.png` | (205,171) 562x400 | [28] | [30, 28] | **CLIPPED** |
| `960x600_emboss_error.png` | (205,120) 562x501 | [] | [30] | **CLIPPED** |
| `960x600_lithophane.png` | (205,164) 562x414 | [28] | [30, 28] | **CLIPPED** |
| `960x600_preferences.png` | (225,203) 522x336 | [28] | [28] | **CLIPPED** |
| `960x600_about.png` | (245,223) 482x297 | [28] | [] | **CLIPPED** |
| `960x600_kbdshortcuts.png` | (225,95) 522x552 | [32] | [] | **PASS** |
| `960x600_savechanges.png` | (245,289) 482x164 | [28] | [28] | **CLIPPED** |
| `960x600_exportwarn.png` | (225,194) 522x354 | [28] | [30, 28, 28] | **CLIPPED** |
| `960x600_repairreport.png` | (205,232) 562x278 | [32] | [] | **PASS** |
| `960x600_importstl.png` | (245,245) 482x251 | [28] | [28] | **CLIPPED** |

Summary: **26 of 30 dialog-size captures CLIPPED** (primary button painted fill 28/32 or less — 4 px cut by the ScrollArea viewport; Simplify 21-30; Export-warning/Emboss/Lithophane similar; `960x600_emboss_error` shows **no accent fill at all** — the Apply/Cancel row is scrolled out of the body viewport and unpainted; modal height 501 px on a 600 px window). **PASS only for Keyboard shortcuts and Repair report** at both sizes (their footers were already outside the scroll at baseline: accent fill 32 px).
