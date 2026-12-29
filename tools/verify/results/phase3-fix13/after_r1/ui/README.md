# phase3-fix13 after-R1 — real-pointer capture of the Branch A Repair report dialog

**App:** `tester/after_r1_pin/fettle-app` sha256 `e7186d0cabbe898616bb8e4bb6548509a8af8091bcf7239764402b149528f8cd`
(release build from clean `git archive 3cdf71f`; app binary copied out because `crates/app/build.rs`
embeds the git SHA).
**Fixture:** `cube_spike_120k.stl` sha256 `5eb96ded5044001cf89ccbe2dda2b6c4a657beb9402c9b6a8fd1bd62e1efdfd3`
(120,000-tri single-shell grid cube, top vertex at (5.03, 5.07, −2), 6 intra-shell pairs, 999.88 mm³);
loaded through a `.fettle` wrapper made with `fettle run` import + save
(`tester/ui/branch_a/cube_spike_120k.fettle`, scratch).
**Method:** Xvfb display `:20` (1440×900, `desk.sh`), app window 1280×800 at (6,71) (`xdotool
search --name Fettle`), real pointer via `xdotool mousemove … click 1`, screenshots `import -window
root`, text via tesseract `-l deu` (2× upscale for the dialog crop). OCR typos below are
tesseract artefacts; the canonical strings are the CLI/JSON values in `after_r1/probes/`.

| Shot | Action | Observed |
|---|---|---|
| `01_open.png` | app launched `--open cube_spike_120k.fettle` | object loaded (Objects row `cube_spike_120k` at ~(30–133, 219–233); menu bar `Add` (85–109, 79–90), `Modify` (188–230, 79–93)); status bar right `Repair: "cube_spike_120k" — wat…` |
| `02_selected.png` | click Objects row (80, 226) | status `Selected: "cube_spike_120k".`; selected primary row; `Repair: "cube_spike_120k"` summary in the status bar |
| `03_modify_menu.png` | click `Modify` (205, 86) | menu open; `Repair` item at ~(203–238, 113–124); `Cut`, `Hollow`, … below |
| `04_busy.png` | click `Repair` (220, 118) | busy card over the viewport `Repairing…` (OCR `Repairing... 135`, i.e. elapsed timer; 120k > 50k → async path) |
| `05_dialog.png`, `05_dialog_crop2x.png` | after ~4.7 s | `Repair report — "cube_spike_120k"` dialog: `Before: 120,000 tris, watertight, volume 999.9 mm³` / `After: 120,000 tris, watertight, volume 999.9 mm³` · **`Found 6 self-intersections (blocking) — faces pass through each other.`** · **`Could not fix: 6 self-intersections (blocking) — repair left all 6 intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`** (wraps to 3 lines inside the 528 px body) · **`Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.`** (2 lines) · deep-offer button **`Try deep repair (slower)`** visible at ~(670–801, 595–607) with `Close` to its right (~853, 604) — check 73 deep offer present; no `Note: self-intersections were not checked…` line anywhere |
| `06_after_close.png`, `06_status_strip.png` | click `Close` (853, 604) | dialog closed; status bar left shows the same canonical sentence **`Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cl…`** (visually truncated in the status bar per UI-T4, full text on hover; OCR of the 2× strip) — never `Repaired "cube_spike_120k" …`; right `idle | 120,000 tris | 1 objects` |

OCR artefacts in the shots: tesseract reads `Could not Fix:` / `1 Found` with a capital F and drops
the spaces around the em dash in `repair— 1`; the rendered string was checked against the CLI
`Result:` line and the JSON report of the same fixture (`after_r1/probes/cube_spike_120k.json`),
which carry the exact UX_DELTA §1.2 sentence.

Not captured here: the dialog for `dragon_*` / `owlbear_*` (identical copy verified by the probe
run and the harness-level `ui_fix14_dragon_repair` case) and the cavity repair dialog (no copy
change; UX covers it in the R2 review).
