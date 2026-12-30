# Phase 3.8-fix 8 (phase3-fix15) — UX R3 review: real-pointer verification of check 99 at `12be96c`

**Reviewer:** @ux-designer · **Ticket:** R15-T4b · **Code pin:** `12be96c` (`fix(repair): seam-zone splice clean reference + guarded zone remesh (DR15-T2)`; parent `aad75c8`) · **Review HEAD:** `8d06902` (`git diff 12be96c HEAD -- crates` empty) · **Binaries:** `fettle` sha256 `71947c87177325e97d6e39c423b27382752441365d3a265735d824f0d09961ba`, `fettle-app` sha256 `bc7e845da9e0bdbf011b933eef3c32df33220a95b301e45a1d07994e7088cf5e` (built 2026-12-30 11:58–11:59 at the pin) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Owner file:** `DnD_-_Ship_2.stl` sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670` (scratch `ux/working.stl` only) · **Desktop:** `:20` 1440×900; real pointer (File ▸ Import… → native picker → units → `Not watertight — repair it now?` → `Repair now`); AccessKit→AT-SPI + OCR + pixel probes; CLI `--json`; no vision call.

## Verdict

**PASS at `12be96c`.** **Check 99 PASS** — the owner ship's normal repair now reaches the clean state through the seam-zone rebuild with the exact contracted copy, dialog, footer, status and JSON; app numbers equal CLI exactly (24,858 tris, 0 pairs, 0 NM, volume 690,938.453374, 360 thin-wall areas). Re-import of the cleaned output reads `Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; clean Box control unchanged (check 98 PASS re-confirmed); partial-mesh regression (`bowtie_thin`) still shows the existing partial report + enabled `Try deep repair (slower)`. **No open UX-15 items; no new findings** (`UX-15-1…`: none). Checks 96/97 remain historical for the fix14 pin; 81/82/94/95 untouched.

| Check | R3 verdict | One-line evidence |
|---|---|---|
| **99** owner ship — seam rebuild reaches clean | **PASS** | App `:20` dialog 562×450 at (359,175)–(920,624) 1280×800 and (199,75)–(760,524) 960×600: exact Before/After, `Found 29 self-intersections…` + `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`, `Found 12 non-manifold vertices…` + `Fixed: resolved 12 non-manifold vertices.`, disconnected 3 warning, thin walls 360 warning, `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; **`Close` only** (816,577,88×32), no deep offer, no Note, no scrollbar/clipping; status `Repaired "working" — …` then after Close `Result: Repaired — …`; CLI exit 0 2.18 s identical lines + action `remesh_seam_zones` ×4 message exact; app == CLI numbers. |
| **98** clean control (re-confirmed) | **PASS** | Start-card `Box` → Repair: no dialog, no deep offer, status `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` |
| **96/97** fix14 mixed outcome | historical | No longer reachable on the owner ship at this pin; generic partial + deep-stop rules unchanged and observed on `bowtie_thin` (partial + deep offer) and CLI (`bowtie_thin` could_not_repair copy). |
| **UX-15-1…** | none | No copy/layout/button/status/app-CLI mismatch observed. |

## Check 99 — real-pointer dialog (PASS)

**Flow:** blank app → `File ▸ Import…` → native picker `…/ux/working.stl` → `Import STL — units` → `Import` → status `Imported "working" — 24,918 tris (stl). Not watertight (run repair).` + banner `Not watertight — repair it now?` (`Repair now` / `Skip`) → `Repair now` → report dialog.

**Dialog 1280×800:** border `(359,175)–(920,624)` = **562×450** (not 466–478 predicted; shorter by 16–28 px — no defect, prediction was approximate; well under 576 cap, **no dialog scrollbar**). Labels (a11y extents; all inside 528 px body):

- `Repair report — "working"` (376,193,200,20)
- `Before: 24,918 tris, not watertight, volume 690,938.5 mm³` (376,241,351,16)
- `After: 24,858 tris, watertight, volume 690,938.5 mm³` (376,263,317,16)
- `Found 29 self-intersections (blocking) — faces pass through each other.` (376,297,427,16)
- `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).` (376,319,351,16)
- `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` (376,341,508×32)
- `Fixed: resolved 12 non-manifold vertices.` (376,379,244,16)
- `Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.` (376,401,525,16)
- `Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.` (376,423,485×32)
- `Found 360 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (376,461,492×32)
- `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (376,511,497×32; OCR confirms painted text)

**Buttons:** **`Close` only** — (816,577,88×32), enabled, inside modal, bottom gap **15**, right gap **16**; **no `Try deep repair (slower)`** anywhere in the tree; **no `Note:` line**. Status bar during dialog: `Repaired "working" — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (22,778,719×16); after Close: `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (22,778,715×16; a11y full; tooltip full).

**Dialog 960×600:** border `(199,75)–(760,524)` = **562×450**; `Close` (656,477,88×32) inside, bottom gap 15, right gap 16; no dialog scrollbar, no clipping; labels wrap identically inside 528 px.

## Check 99 — CLI `--json` + deep/re-run (PASS, app == CLI)

- **Normal** `fettle repair working.stl -o ship_clean.stl --json`: **exit 0, 2.176 s**; stdout item block byte-equal to the dialog (Found/Fixed/Left unchanged/thin-wall/Result lines); output STL sha256 `492287c0…` (matches engineer's deterministic hash). JSON: `verdict/status "repaired"`, `triangles 24858`, `watertight true`, `issues_found 2 / issues_fixed 2 / issues_remaining 0`, `warnings 2`, `volume_mm3 690938.4533740776` (Δ −0.049942 from 690,938.503316), `pre {24,918 tris, 3 shells, 29 pairs, 12 NM, not watertight}`, `post {24,858 tris, 3 shells, 0 pairs, 0 boundary/NM edges, 0 NM, 0 inconsistent, 0 degenerate, 0 duplicate, watertight}`; `kernel_valid true / NoError (volume 690938.453370)`; `actions_taken [{code:"remesh_seam_zones", count:4, message:"Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces."}]` (no `split_bowtie_vertices`); `issues[]`: self_intersections blocking **fixed** count 29 detail `{found_pairs:29, intersecting_pairs:0}`, nonmanifold_vertices blocking **fixed** count 12 detail `{remaining:0, separated:0}`, disconnected_pieces warning 3 unchanged, thin_walls warning 360 unchanged detail `{areas:360, min_thickness_mm:0.012, threshold_mm:0.8}`; `notes[] []`.
- **`--deep` on raw ship:** exit 0, 2.500 s, `deep {rounds:1, watertight:true, elapsed_s:2.108, stopped:"clean"}`, `actions [remesh_seam_zones ×4]`, same Repaired Result, `notes[] []` — no `Note: deep repair stopped…`; deep is not reachable from the dialog (no blocking remains → no deep offer).
- **Re-run on clean output (CLI + app):** exit 0, `checked`, `issues_found 0/0/0`, `warnings 2`, `actions []`, `notes []`; `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; `--deep` on clean output: `deep {rounds:1, watertight:true, elapsed_s:0.705, stopped:"clean"}`, same Checked Result, no note.

## Re-import of the repaired output (PASS)

Fresh app → `File ▸ Import…` `ux/ship_clean.stl` (CLI-repaired output) → `Imported "ship_clean" — 24,858 tris (stl).` (no banner) → select row → `Repair`: dialog `Repair report — "ship_clean"` border (359,227)–(920,572) = **562×346**; `Before/After: 24,858 tris, watertight, volume 690,938.5 mm³`; disconnected 3 warning (Found + Left unchanged); thin walls 360 warning; `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (376,459,525×32); `Close` only (816,525,88×32) inside gap 15; no deep offer, no Note, no scrollbar. Status during dialog `Checked "ship_clean" — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; after Close `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (`r3-reimport-checked-1280.png`, `r3-reimport-status-after-1280.png`). Coherent with the post-pass `Repaired` state (same thin-wall suffix/watertight clause; different status word and found/fixed arithmetic).

## Regression — clean control + partial mesh (PASS)

- **Clean Box (check 98):** start-card `Box` chip → Repair: no dialog, no deep offer, status `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` (`r3-clean-control-1280.png`).
- **Partial mesh (`engineer/controls/bowtie_thin.stl`):** app import → banner → Repair → dialog `Repair report — "bowtie_thin"` 562×378 at (359,211)–(920,588): `Before/After: 56 tris, not watertight, volume 2,000.0 mm³`; `Found 1 non-manifold vertex (blocking) — two surface sheets touch at one vertex (bowtie).`; `Could not fix: 1 non-manifold vertices (blocking) — fans were not separated (1 remain). Still the exported mesh is not watertight. Try: inspect bowtie vertex fans and re-run repair.`; `Found 2 thin-wall areas (warning) — thinnest wall 0.40 mm…`; `Result: Could not repair — 1 found, 0 fixed, 1 remaining (non-manifold vertices). Mesh is NOT watertight. Warning: thin walls — thinnest 0.4 mm < 0.8 mm.`; buttons **`Close` + `Try deep repair (slower)` (652,541,155×32)** inside gap 15. Existing fix14 partial copy/branch unchanged. (Observation only, pre-existing and outside check 99: the untouched generic copy still says `1 non-manifold vertices` / `(1 remain)` for a single-vertex unfixed residue; no change ruled.)

## Findings

- **No open UX-15 items; no new findings (`UX-15-1…` none).** UX-14-1/2/3 remain closed. Check 99 PASS; check 98 PASS re-confirmed; checks 96/97 historical for the fix14 pin; 81/82/94/95 unchanged.

## Captures (`docs/phase3-fix15/shots/`)

| File | State |
|---|---|
| `r3-imported-banner-1280.png` | Imported `working` 24,918 tris + `Not watertight — repair it now?` banner |
| `r3-normal-dialog-1280.png`, `r3-normal-dialog-crop.png`, `r3-normal-dialog-footer-crop.png` | Clean-ship Repaired dialog 562×450: exact Found/Fixed/Result, `Close` only, gap 15 |
| `r3-normal-dialog-960.png` | Same dialog 562×450 at 960×600 (no scrollbar, `Close` inside gap 15) |
| `r3-status-after-close-1280.png`, `r3-status-after-close-1280-tooltip.png` | Status after Close `Result: Repaired — 2 found, 2 fixed, 0 remaining…`; full tooltip |
| `r3-reimport-checked-1280.png`, `r3-reimport-checked-crop.png`, `r3-reimport-status-after-1280.png` | Re-import clean output → `Checked — 2 warnings, 0 issues to fix…`, `Close` only |
| `r3-clean-control-1280.png` | Clean Box → `Already clean — 0 issues found…`, no dialog/deep offer |
| `r3-partial-regression-1280.png` | `bowtie_thin` partial report unchanged: `Could not repair` + `Try deep repair (slower)` |

**Recommendation:** accept R15-T3/T4 R3 PASS at `12be96c`; close check 99, no open UX items; writer close-out next.
