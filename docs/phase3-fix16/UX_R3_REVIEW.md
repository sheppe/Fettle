# Phase 3.8-fix 9 (phase3-fix16) — UX R3 review: real-pointer verification of check 100 at `d86e85e`

**Reviewer:** @ux-designer · **Ticket:** R16-T4b · **Code pin:** `d86e85e` (`fix(repair): complete residual bowties at deep finalization (DR16-T2)`) · **R4 update:** UX-16-1 **RESOLVED at `0253c38`** (see “R4 delta” at the end; check 100 final PASS) · **Review HEAD:** `5cd6158` (`git diff d86e85e HEAD -- crates` empty) · **Binaries:** `fettle` sha256 `0735a750a31f6f679b333416ceee42baa4be788ee5e7cc0c453f2708c290d38b`, `fettle-app` sha256 `ba8720afb34b3f3cb2726d203f9744d4b06411efdda678a17615eee97503ad0f` (built 2026-12-30 14:31 at the pin) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Owner fixture:** `Owlbear_Cub_01_32mm.stl` sha256 `36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df` (scratch `ux/working.stl` only) · **Desktop:** `:20` 1440×900; real pointer (File ▸ Import… → units → `Not watertight — repair it now?` → `Repair now` → `Try deep repair (slower)`, and `fettle-app --open owlbear_raw.fettle` for the scroll pass); AccessKit→AT-SPI + OCR + pixel probes; CLI `--json`; no vision call in deliverables.

## Verdict

**Check 100 core outcome PASS at `d86e85e`; one P2 finding UX-16-1 OPEN** (re-import centre status hint). Deep repair on the owlbear now ends exactly as ruled: topology closed (`complete_bowtie_splits` ×12, NM 24→0, strict watertight true), **1029 intersecting pairs remain blocking and are disclosed** (785 found; 975 baseline → 1029), `partially_repaired`, exit 1, `Mesh is watertight but not cleanly printable.`, all contracted item lines/Result/Note/action/JSON exact; app == CLI numbers. One mismatch: after re-import of the topology-closed output, the dialogue and left status honestly say `Could not repair — … not cleanly printable.`, but the right-zone summary reads **`Repair: "owlbear_deep" — watertight`** instead of the brief-expected `1 issue remaining (self-intersection)` (UX-16-1, P2). Dialog height also exceeded the contract prediction (capped at max with body scroll at both sizes — allowed by fix11, no defect; contract updated).

| Check / item | R3 result | Evidence |
|---|---|---|
| **100** owlbear deep copy/state | **PASS** (dialog/CLI/JSON/status) | Deep dialog 562×776 at 1280×800, 562×576 at 960×600 (both capped max, body scrollbar, footer fixed inside gap 15); exact 18 item lines + Result/Note; `Close` + `Try deep repair (slower)` enabled; OCR confirms painted Result/Note (scrolled); CLI exit 1, `partially_repaired`, 8/7/1, warnings 1, 1,600,010 tris, 4 shells, 0 NM, 1029 pairs, volume 4,378.051471, thin 223; action `complete_bowtie_splits` 12 exact message; note exact; app == CLI. |
| **100** re-import state (copy) | **PASS** | Dialog 562×422 `Repair report — "owlbear_deep"`: `Found 1029 self-intersections…` + `Could not fix: 1029 self-intersections (blocking) — repair left all 1029…` + 4 disconnected Found/Left unchanged + 223 thin + `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; `Close` + `Try deep repair (slower)`; no scrollbar. |
| **100** re-import right-zone summary | **RESOLVED at `0253c38` (R4)** — R3: FAIL → UX-16-1 (P2) OPEN; now reads `Repair: "owlbear_deep" — 1 issue remaining (self-intersection)` | R3 evidence kept below; R4 retest in “R4 delta”. |
| **Controls** | **PASS** | Normal owlbear report unchanged (partial 8/5/3, 960 pairs, 8 boundary, `Try deep repair (slower)` + scroll); clean Box → no dialog, `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`; deep dialog summary right zone quotes the unchanged raw scene (`Repair: "working" — 1 issue remaining (non-manifold vertex)`). |

## Deep dialog — real pointer (`:20`)

**Flow 1 (Import):** blank app → `File ▸ Import…` → native picker `ux/working.stl` → `Import STL — units` → `Import` → status `Imported "working" — 1,599,871 tris (stl). Not watertight (run repair).` + banner `Not watertight — repair it now?` (`r3-imported-banner-1280.png`) → `Repair now` → normal report in 26.3 s → click `Try deep repair (slower)` → busy `Deep repairing… 1/5 rounds · 4.3 s` (`r3-deep-busy-1280.png`), `2/5 rounds · 49.6 s` (`r3-deep-busy-2-1280.png`), `Cancel operation` present → deep dialog after **106.4 s** (Flow 2 via `--open owlbear_raw.fettle`: 126.3 s; CLI deep wall **148.4 s** with `deep.elapsed_s 114.3` under concurrent sibling load — all completed; busy card kept live rounds/timer).

**Deep dialog 1280×800:** border `(359,12)–(920,787)` = **562×776** (= viewport 800 − 24 cap; contract predicted ≈640–700 → actual capped, **body scrolls**, scrollbar `(896,78,8,628)` inside modal; footer fixed, **no clipping bug**). Labels (a11y extents, body layout coords):

- `Before: 1,599,871 tris, not watertight, volume 4,378.1 mm³` (376,78,354,16)
- `After: 1,600,010 tris, watertight, volume 4,378.1 mm³` (376,100,320,16)
- `Found 115 open holes (blocking) …` (376,134,507,32) · `Fixed: closed 115 open holes during deep repair.` (376,172)
- `Found 64 flipped faces (warning) …` (376,194,514,32) · `Fixed: reoriented 64 faces.` (376,232)
- `Found 4 duplicate faces (warning) …` (376,254,475,16) · `Fixed: removed 4 duplicate faces.` (376,276)
- `Found 785 self-intersections (blocking) — faces pass through each other.` (376,298,434,16) · `Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (376,320,**511×48**)
- `Found 1 degenerate triangle (info) …` (376,374) · `Fixed: removed 1 degenerate triangle.` (376,396)
- `Found 13 non-manifold edges (blocking) …` (376,418,495,32) · `Fixed: resolved 13 non-manifold edges (removed 19 fin/excess triangles, filled 116 holes).` (376,456,494,32)
- `Found 24 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` (376,494,508,32) · **`Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).`** (376,532,494,16)
- `Found 14 overlapping/disconnected pieces (warning) — separate shells in one file; may be intentional.` (376,554,522,32) · **`Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.`** (376,592,505,32)
- `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (376,630,492,32)
- `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.` (376,680,**525×64**; OCR after scrolling confirms full painted sentence incl. final `self-intersections (blocking) remain.`)

**Footer:** `Try deep repair (slower)` (652,740,155×32) + `Close` (816,740,88×32), enabled, inside modal (bottom 787 − 772 = **15**, right 920 − 904 = **16**); footer stays fixed while body scrolls (wheel-scroll pass `r3-deep-dialog-1280-bottom.png`: same button rects, Result/Note painted fully after scroll).

**Deep dialog 960×600:** border `(199,12)–(760,587)` = **562×576** (= 600 − 24 cap) — body scrollbar `(736,78,8,428)` (plus unrelated Properties bar at 941), footer fixed `Try deep repair (slower)` (492,540,155×32) + `Close` (656,540,88×32) inside bottom gap 15 / right gap 16; scroll to bottom shows full Result/Note painted (`r3-deep-dialog-960-bottom.png`, OCR exact).

**Status:** during dialog and after Close both show the canonical sentence `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.` (22,778,725×16; a11y full; hover tooltip full incl. Note; right-zone summary during the deep dialog is raw-scene `Repair: "working" — 1 issue remaining (non-manifold vertex)` — scene mesh unchanged after partial deep, existing rule).

## CLI / JSON (matches app exactly)

`fettle repair ux/working.stl --deep -o owlbear_deep.stl --json r3_deep.json`: exit **1**, `verdict partially_repaired`, `result {status partially_repaired, triangles 1600010, watertight true, volume_mm3 4378.051471398857, issues_found 8, issues_fixed 7, issues_remaining 1, warnings 1}`; `pre 1,599,871 tris / 14 shells / 785 pairs / 24 NM / 430 boundary` → `post 1,600,010 / 4 shells / 1029 pairs / 0 NM / boundary·NM-edges·inconsistent·degenerate·duplicate 0 / watertight true`; `deep {rounds:3, watertight:true, elapsed_s:114.301, stopped:"no_progress"}`; `kernel_valid true / NoError (volume 4378.051471)`; 14 actions ending `{"code":"complete_bowtie_splits","count":12,"message":"Split 12 remaining bowtie vertices to close topology; intersecting pairs remain blocking."}` (round-1 `split_bowtie_vertices` 8 retained); issues: self `unfixed count 1029 detail {found_pairs:785, intersecting_pairs:1029}`, NM `fixed count 24 detail {remaining:0, separated:8}`, disconnected `fixed count 10 {shells_before:14, shells_after:4}`, thin_walls warning 223 `{areas:223, min_thickness_mm:0.008}`; `notes[]` exactly `deep_repair_no_progress` with the Result Note; stdout lines equal dialog item block + Result; output STL sha256 `d52afb4d2556a6a0faaab52c1f7753d1da95998d6a7f21a422cb10abfc1d9dd2` (matches engineer report; deterministic); app == CLI numbers (1029/0/4/223/4,378.1).

## Re-import of the output STL (app, real pointer)

`ux/owlbear_deep.stl` imported (`Imported "owlbear_deep" — 1,600,010 tris (stl).`, no banner) → select → `Repair` (19.8 s) → dialog `Repair report — "owlbear_deep"` border `(359,189)–(920,610)` = **562×422**, no scrollbar:

- `Before: 1,600,010 tris, watertight, volume 4,378.1 mm³` / `After: 1,600,010 tris, watertight, volume 4,378.1 mm³`
- `Found 1029 self-intersections (blocking) — faces pass through each other.` (376,311,442,16)
- `Could not fix: 1029 self-intersections (blocking) — repair left all 1029 intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (376,333,495,48)
- `Found 4 disconnected pieces (warning) — separate shells in one file; may be intentional.` / `Left unchanged: 4 disconnected pieces (warning) — removing them could delete intended parts.` (376,387 / 409)
- `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (376,447,492,32)
- `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (376,497,521×32; OCR confirms painted)
- Footer `Try deep repair (slower)` (652,563,155×32) + `Close` (816,563,88×32) inside gap 15 / right 16. Status during/after Close = same Result sentence (22,778,720×16). **Right-zone summary = `Repair: "owlbear_deep" — watertight` (782,779,201,14) — UX-16-1.**

## Controls (PASS)

- **Normal owlbear report unchanged:** dialog 562×776 capped at 1280×800 with body scrollbar; items/Fixed/Could-not-fix baseline values (`Found 14 overlapping/disconnected pieces…; Fixed: …; 3 shells remain.`, self 960 remain, NM `Could not fix: 24 … separated 8 of 24; 12 still…`, Result `Partially repaired — 8 found, 5 fixed, 3 remaining (open holes, self-intersections, non-manifold vertices). Mesh is NOT watertight.`), `Try deep repair (slower)` + `Close` present inside gap 15 (`r3-normal-owlbear-dialog-1280.png`).
- **Clean Box (check 98):** start-card `Box` → Repair: no dialog, no deep offer, status `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` (`r3-clean-control-1280.png`).
- **Ship/dragon/other fixtures** are covered by tester gate/probes; no UX copy change in this phase for them (D-F16-13).

## Findings

- **UX-16-1 — P2 — RESOLVED at `0253c38` (R4, 2026-12-30; originally OPEN at `d86e85e`): re-import centre summary hides residual intersections.** After re-importing the topology-closed output (or the deep mesh generally), the right-zone hint reads **`Repair: "owlbear_deep" — watertight`** while the left status says `Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable.` Brief/contract expected `Repair: "owlbear_deep" — 1 issue remaining (self-intersection)` (existing `repair_summary` path: `strict_watertight(&diagnose(&mesh))` / `diagnose` at default 50k skips self-intersections above 50k, so the residual 1029 pairs are invisible to the hint). Impact: contradiction next to an honest partial verdict; user may read "watertight" as clean. Evidence: `r3-reimport-status-after-1280.png`, a11y `label name='Repair: "owlbear_deep" — watertight' ext=(782,779,201,14)`; same screenshot shows left status. Suggested fix (engineer/coordinator): derive the centre hint from the last repair report/RepairMeta when available, or include the pair residual in the summary for >50k meshes (do not run the full Branch-A check every frame); at minimum fall back to `1 issue remaining` when the repair report/left status says so. Deep/re-import dialog copy itself is correct and not blocked.
- No other mismatch: deep dialog strings/actions/Result/Note, scroll/footer, status left, CLI/JSON, re-import dialog all match the contract. No copy claiming `Repaired`/cleanly printable; no `Note:` truncation.

## Contract corrections observed

- Deep dialog height: actual **562×776** at 1280×800 (capped 800−24; body scrollbar), **562×576** at 960×600 (capped 600−24; body scrollbar) — contract's 640–700 px / "no scroll at 1280" prediction was low; fix11 body scroll — no defect. Re-import dialog 562×422. Both footer button pairs fixed inside gap 15 / right gap 16.
- Summary hint expectation moved to UX-16-1.

## Captures (`docs/phase3-fix16/shots/`)

`r3-imported-banner-1280.png` · `r3-normal-owlbear-dialog-1280.png` · `r3-deep-busy-1280.png` · `r3-deep-busy-2-1280.png` · `r3-deep-dialog-1280.png` (+ `-top`, `-bottom`, `-crop`, `-footer-crop`) · `r3-deep-dialog-960.png` (+ `-bottom`) · `r3-deep-dialog-status-1280.png` · `r3-deep-status-after-close-1280.png` (+ `-tooltip`) · `r3-reimport-imported-1280.png` · `r3-reimport-dialog-1280.png` · `r3-reimport-status-after-1280.png` · `r3-clean-control-1280.png`

**Recommendation:** core check 100 PASS at `d86e85e`; fix or rule **UX-16-1 (P2)** before final close-out (one-line summary source; no dialog/copy changes needed). Writer close-out should document the completed-topology honest fallback, `complete_bowtie_splits`, 1029 residual, `deep.watertight` caveat, and scrollable deep report at both sizes.

## R3 status block (for `UX_DELTA.md` §7)

**PASS on core check 100 at `d86e85e`; UX-16-1 (P2) OPEN.** Binaries `fettle` `0735a750…c290d38b`, `fettle-app` `ba8720af…03ad0f`; dialog 562×776 (1280×800) / 562×576 (960×600), both capped with body scroll and fixed footer; copy/action/JSON/status exact; app == CLI (1029/0/4 shells/223 thin/4,378.1); re-import dialog 562×422 exact; centre hint `Repair: "owlbear_deep" — watertight` is UX-16-1.

## R4 delta — UX-16-1 RESOLVED at `0253c38` (R16-T4b follow-up)

**Pin:** `0253c38` (`fix(app): honest repair summary when blocking intersections remain (UX-16-1) (DR16-T2b)`), review HEAD `0769bb4`; `fettle-app` sha256 `ceaa794aca9152520cf053b7e2e41e30bd18a04f182c024ec4663294b0d527ff`; scratch `ux/owlbear_deep.fettle` (same output STL `d52afb4d…`, 1,600,010 tris) opened via `fettle-app --open`; no deep re-run needed.

**Retest (1) — UX-16-1 exactly fixed:** `Repair report — "owlbear_deep"` (normal repair 20.1 s, dialog unchanged: 562×422, exact §3 lines, `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`). Right-zone centre summary during dialog **and** after Close = **`Repair: "owlbear_deep" — 1 issue remaining (self-intersection)`** (774,779,205×14; was `Repair: "owlbear_deep" — watertight` at `d86e85e`); left status = Result sentence (22,778,720×16); hover tooltip full (`not cleanly printable`); no other text changed. Shots `r4-reimport-summary-1280.png`, `r4-reimport-summary-after-close-1280.png`, `r4-reimport-summary-tooltip-1280.png`.

**Controls (2):**
- **(a) Ship clean**: opened `ship_clean.fettle` (fix15 output, 24,858 tris) → selection summary `Repair: "ship_clean" — watertight` (782,779,186×14); Repair → dialog `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; summary stays `Repair: "ship_clean" — watertight` during/after. Shots `r4-ship-control-1280.png`, `r4-ship-dialog-1280.png`.
- **(b) Clean Box**: start-card `Box` → `Repair`: no dialog; `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`; summary `Repair: "Box 1" — watertight` (782,779,160×14). Shot `r4-clean-box-1280.png`.
- **(c) Normal (non-deep) owlbear**: opened raw `.fettle`, `Repair` 27.4 s → baseline partial dialog 562×776 capped + scroll (`Result: Partially repaired — 8 found, 5 fixed, 3 remaining (open holes, self-intersections, non-manifold vertices). Mesh is NOT watertight.`); right-zone summary during dialog and after Close = **`Repair: "working" — 1 issue remaining (non-manifold vertex)`** (774,779,209×14; pre-fix fast-diagnose value, same as R3; not the report's 3 issues, so no spurious claim for the raw scene — report digest tied to candidate does not override raw). Shots `r4-owlbear-normal-1280.png`, `r4-owlbear-normal-after-close-1280.png`.
- **(d) Multi-select**: with `owlbear_deep` (after repair report recorded) + `Box 1` (clean) selected (Ctrl-click; `Selected: 2 objects`) → **`Repair: 1 of 2 selected objects watertight`** (782,779,201×14) — matches engineer rule (blocked object excluded, Box counts watertight). Shot `r4-multiselect-1280.png`.

**Result:** **UX-16-1 RESOLVED** at `0253c38`; check 100 **PASS** (all rows, including re-import summary). No new findings. CLI/core unchanged per engineer (`d52afb4d…` output sha identical); no code edits by UX.
