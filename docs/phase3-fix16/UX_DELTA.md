# Phase 3.8-fix 9 (phase3-fix16) — UX contract: owlbear deep — topology completed, intersections honestly blocking (DR16-T1 fallback)

**Ticket:** R16-T4a · **Author:** @ux-designer · **Status:** R2 contract at pin `940b7bf` / fix15 code `12be96c`; engineer implementing `complete_bowtie_splits` in `deep.rs` in parallel; real-pointer verification in R3 (`UX_R3_REVIEW.md`) · **Rulings:** D-F16-9/10/11/12/13 (`RULINGS.md`), D-F14-3 deep-note convention, fix13/14 copy rules · **Prior:** [`docs/phase3-fix14/UX_DELTA.md`](../phase3-fix14/UX_DELTA.md) §1, [`docs/phase3-fix15/UX_DELTA.md`](../phase3-fix15/UX_DELTA.md) · **Normative destination:** `docs/phase3/ux.md` §3 + §16 check **100**.

## 0. Scope (D-F16-9/10/11)

True clean on `Owlbear_Cub_01_32mm.stl` is **NO-GO** this phase (documented limitation). The accepted fallback: at deep finalization, when topology is closed except bowtie pins and pairs remain blocking, the 12 remaining bowtie vertices are split (`complete_bowtie_splits`, topology becomes strict-closed), pairs are re-counted honestly **975 → 1029** (blocking, deliberately disclosed; still 26 below fix7's 1,055), and the report says **topology watertight, intersections blocking, not cleanly printable**. Normal repair on the owlbear is unchanged; ship/dragon/owlbear_repaired/cube/corpus unchanged. Copy only: one sentence source (CLI stdout == dialog `Result:` == status), existing vocabulary, no new dialog/command/schema.

## 1. Owner owlbear deep report — exact dialog/CLI copy

### 1.1 Item block (order as existing report; all lines inside the 528 px body)

```
Before: 1,599,871 tris, not watertight, volume 4,378.1 mm³
After: 1,600,010 tris, watertight, volume 4,378.1 mm³
Found 115 open holes (blocking) — the mesh is not closed; it cannot be sliced as one solid.
Fixed: closed 115 open holes during deep repair.
Found 64 flipped faces (warning) — faces point inward or have conflicting winding, so inside and outside are wrong.
Fixed: reoriented 64 faces.
Found 4 duplicate faces (warning) — the same surface appears more than once.
Fixed: removed 4 duplicate faces.
Found 785 self-intersections (blocking) — faces pass through each other.
Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.
Found 1 degenerate triangle (info) — zero-area or collapsed faces.
Fixed: removed 1 degenerate triangle.
Found 13 non-manifold edges (blocking) — more than two faces meet at the same edge.
Fixed: resolved 13 non-manifold edges (removed 19 fin/excess triangles, filled 116 holes).
Found 24 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).
Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).
Found 14 overlapping/disconnected pieces (warning) — separate shells in one file; may be intentional.
Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.
Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.
Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.
```

- **`Fixed:` line for non-manifold vertices (24/24 resolved):** `Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).` (template `Fixed: resolved {found} non-manifold vert{ex|ices} ({completion} split at completion to close topology).`; singular `1 non-manifold vertex (1 split …)`). It states topology closed without claiming the mesh is clean/printable; the self-intersections line immediately before stays blocking.
- **Self-intersections unfixed line (`785 found → 1029 remain`):** existing `self_intersection_residual_sentence` increase branch — `Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (unchanged wording; plural `self-intersections`; `Found 785 self-intersections (blocking) — faces pass through each other.` unchanged).
- **Disconnected pieces (4 shells now):** warning **fixed** (as baseline deep) — `Found 14 overlapping/disconnected pieces (warning) — separate shells in one file; may be intentional.` + `Fixed: removed isolated single-triangle flakes and separated pinched sheets; 4 shells remain.` (`count` = 10 = 14 − 4; `detail {shells_before:14, shells_after:4}`; baseline was 14−3=11 / `3 shells remain`).
- **Thin walls:** unchanged warning `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (detail min 0.0081/0.008; painted `0.01`).
- **Number formatting:** counts in repair sentences are plain unformatted integers (`1029`, `785`) matching existing `Found 1401` / `Found 1055` / `Could not fix: 785 found, 1020 remain` copy; prose/user-guide may write `1,029`.
- **Result sentence:** `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.`
  - `Partially repaired` (never `Repaired`/`Checked`/`Already clean`); `1 remaining (self-intersections)` = blocking issue count only (self-intersections; warnings excluded); `Mesh is watertight but not cleanly printable.` (strict-topology family, D-F13; NOT `Mesh is NOT watertight.` since topology is closed, and NOT a clean/printable claim); `Warning:` before `Note:` (D-F14-11); Note = existing `deep_repair_no_progress` sentence, now self-intersections-only with 1029 (3 rounds from `deep.rounds`).
  - Exit code **1**; verdict/status **`partially_repaired`**; `result.watertight` true (strict topology), `issues_found 8, issues_fixed 7, issues_remaining 1, warnings 1`.
- **Dialog:** title `Repair report — "{name}"`; footer existing post-deep partial convention — **`Try deep repair (slower)` (155×32) + `Close` (88×32)** enabled, gap 8–9, right gap 16, bottom gap 15; deep offer stays available per §9 D4 (a repeated deep runs the honest gate again; no promise it fixes pairs). No `Note:` as a separate item — the Note is the trailing clause of the Result label.

### 1.2 Status bar and dialog size

- **Status during dialog and after Close:** the canonical `Result:` sentence above (partial outcome uses the `Result:` form, not the `Partially repaired "{name}" — …` ok-summary form; `Repaired "…"`/`Checked "…"` only appear for ok outcomes). Long sentence truncates visually; accessible name + hover tooltip = full sentence. CLI stdout `Result:` == dialog `Result:` == status sentence byte-for-byte.
- **Predicted dialog size (R3 measures):** item list grows (NM vertices now fixed instead of `Could not fix`; 4-shell fixed line; longer Result ≈ 3–4 lines). At 1280×800 expected dialog height ≈ **640–700 px** (≤ 776 cap, no scrollbar expected; R3 confirms); at 960×600 body exceeds 428 px → modal capped **562×576** with body scrollbar, footer fixed outside scroll (`Try deep repair (slower)` + `Close` inside, gap 15). No clipping.

## 2. JSON / actions / deep object (D-F16-10/11)

- `actions_taken`: prior deep actions unchanged (incl. round-1 `split_bowtie_vertices` count **8**), plus the completion action appended last: `{"code":"complete_bowtie_splits","count":12,"message":"Split 12 remaining bowtie vertices to close topology; intersecting pairs remain blocking."}` (template `Split {n} remaining bowtie vert{ex|ices} to close topology; intersecting pairs remain blocking.`).
- `deep`: `{"rounds":3,"watertight":true,"elapsed_s":≈81–85,"stopped":"no_progress"}` — **`deep.watertight` is the strict-topology flag only** (closed/manifold, 0 NM vertices); pairs remain blocking and the Result/issue lines say so. Never treated as a clean claim by app copy.
- `result`: `status:"partially_repaired"`, `triangles:1600010`, `watertight:true`, `volume_mm3:4378.0514713989` (Δ +0.00000016 vs raw; within D-F16-7 tolerance), `issues_found:8, issues_fixed:7, issues_remaining:1, warnings:1`; `verdict:"partially_repaired"`; exit 1.
- `pre/post`: `pre {triangles:1599871, shells:14, self_intersections:785, self_intersections_checked:true, non_manifold_vertices:24, boundary_edges:430, watertight:false, volume:4378.087446}`; `post {triangles:1600010, shells:4, self_intersections:1029, self_intersections_checked:true, non_manifold_vertices:0, boundary_edges:0, non_manifold_edges:0, inconsistent_edges:0, degenerate_triangles:0, duplicate_faces:0, watertight:true, volume:4378.0514713989}`; `kernel_valid:true`.
- `issues[]`: open_holes fixed 115; flipped_normals fixed 64 (warning); duplicate_shells fixed 4 (warning); **self_intersections blocking unfixed count 1029 detail `{found_pairs:785, intersecting_pairs:1029}`** (found line 785 + Could-not-fix line per §1); degenerate_triangles fixed 1 (info); nonmanifold_edges fixed 13 (blocking); **nonmanifold_vertices blocking fixed count 24 detail `{remaining:0}`** (+ `separated` value per engineer, not asserted); disconnected_pieces warning fixed count 10 detail `{shells_before:14, shells_after:4}`; thin_walls warning unchanged 223 detail `{areas:223, min_thickness_mm:0.008, threshold_mm:0.8}`.
- `notes[]`: exactly `[{"code":"deep_repair_no_progress","level":"info","message":"Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain."}]` (no unchecked note; no duplicate warning).

## 3. Re-import of the output STL (topology-closed, 1029 pairs) — observed CLI probe at `940b7bf` (current release on `deep_splitall.stl`; R3 confirms app)

- Dialog title `Repair report — "{name}"`; items:
  - `Found 1029 self-intersections (blocking) — faces pass through each other.`
  - `Could not fix: 1029 self-intersections (blocking) — repair left all 1029 intersecting triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.`
  - `Found 4 disconnected pieces (warning) — separate shells in one file; may be intentional.` / `Left unchanged: 4 disconnected pieces (warning) — removing them could delete intended parts.`
  - `Found 223 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.`
  - `Result: Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`
- Footer: `Close` + `Try deep repair (slower)` (blocking remains); status/CLI same `Result:` sentence; CLI exit **1**, `could_not_repair`, issues_found 1/fixed 0/remaining 1, warnings 2, `notes:[]`; summary `Repair: "{name}" — 1 issue remaining (self-intersection)`. No deep Note (normal repair, not a deep run).

## 4. Unchanged / boundary (D-F16-13)

- Normal repair on owlbear unchanged (baseline exit 1, 8 found/5 fixed/3 remaining; pairs 960; boundary 8; NM 12; kernel rejected — copied per existing fix13/14 rules, not this contract); owlbear `--deep` only is the new state. `--deep` on the output: gate false (NM 0), no further geometry change/no completion action (report reads the same honest Could-not-fix copy).
- Ship clean (fix15 check 99: 24,858 tris, 0 pairs, 37? no — 360 thin, Repaired), dragon 1,401, owlbear_repaired 1,055, clean box, cavity, corpus unchanged.
- `deep.watertight:true` on this report means strict topology only; no copy anywhere says "clean", "cleanly printable", or `Repaired`.
- Checks 99/98/96/97 untouched (96/97 historical from fix14); check **100** new below.

## 5. Check 100 (`docs/phase3/ux.md` §16)

- **100. Owlbear deep — topology completed, intersections honestly blocking (D-F16-10/11):** at the fix pin, CLI `fettle repair Owlbear_Cub_01_32mm.stl --deep -o out.stl --json r.json` (release; timing ~101 s, R3 records) + app `:20` real-pointer deep dialog (one ~101 s run allowed; 1280×800 and 960×600): exit **1**, verdict/status **`partially_repaired`**, never `repaired`/`checked`/`Already clean`; `issues_found 8 / issues_fixed 7 / issues_remaining 1`, `warnings 1`; `pre/post`: 1,599,871→1,600,010 tris, 14→4 shells, pairs 785→**1029** (checked), NM vertices 24→**0**, boundary/NM edges/inconsistent/deg/dup **0**, strict watertight **true**, volume 4,378.0514713989, kernel valid; `deep {rounds:3, watertight:true, stopped:"no_progress", elapsed_s:…}`; item lines exactly per §1.1 (all 18 lines incl. `Fixed: resolved 24 non-manifold vertices (12 split at completion to close topology).`, `Could not fix: 785 found, 1029 remain after repair (blocking) — intersecting triangle pairs changed during repair. …`, `Fixed: …; 4 shells remain.`, 223 thin walls); `Result: Partially repaired — 8 found, 7 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: deep repair stopped after 3 rounds — no further progress: 1029 self-intersections (blocking) remain.`; dialog footer `Try deep repair (slower)` + `Close` enabled inside modal (gap 15); at 960×600 modal capped ≤ 562×576 with body scroll, footer visible, no clipping; at 1280×800 modal ≈ 640–700 px, no clipping; status during dialog and after Close == dialog Result == CLI stdout byte-for-byte (a11y full; tooltip full if truncated); JSON per §2 (actions include `split_bowtie_vertices` 8 + appended `complete_bowtie_splits` 12/message, self detail `{found_pairs:785, intersecting_pairs:1029}`, NM fixed `remaining:0`, disconnected fixed 10/`{shells_before:14,shells_after:4}`, `notes[]` exact deep_repair_no_progress; no unchecked note); app == CLI numbers (1029/0/4 shells/223 thin/volume 4,378.1); re-import output STL → §3 `Could not repair — 1 found, 0 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` + Close/deep offer, no Note; `--deep` re-run on output no geometry change; determinism/output hash via tester (two CLI runs byte-identical, expected `455fb5e5…fec8`), not asserted via app. Verify: CLI `--json` + real-pointer app dialog/scroll/status + re-import; tester gate.
- **R3 checklist:** one `:20` deep run on owlbear (import → banner → Repair now? normal step is not deep; deep is entered from the normal report's `Try deep repair (slower)` — record timing ~101 s + busy card `Deep repairing… {r}/5 rounds · {t:.1} s`), capture dialog 1280×800 and 960×600 (scroll body if capped; footer fixed; measure modal rect/body scrollbar), Close → status Result; compare CLI stdout/JSON numbers + action message + note; re-import output → §3; record no clean/printable claims; `r3-*.png` + `UX_R3_REVIEW.md`; check 99/98 unaffected (ship/dragon/owlbear_repaired per tester fixtures).
