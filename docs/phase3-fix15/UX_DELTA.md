# Phase 3.8-fix 8 (phase3-fix15) — UX contract: clean-ship outcome after local seam-zone rebuild (DR-F14-1)

**Ticket:** R15-T4a · **Author:** @ux-designer · **Status:** R3 verified at `12be96c` (contract written at `400fca3`; see §7) · **Rulings:** D-F15-9/10/11/12 (`RULINGS.md`), D-F15-1…8 (`PLAN.md`), fix13/14 copy rules (`docs/phase3-fix13/UX_DELTA.md`, `docs/phase3-fix14/UX_DELTA.md`, `docs/phase3/ux.md` §3/§16) · **Prior review:** [`docs/phase3-fix14/UX_R2_REVIEW.md`](../phase3-fix14/UX_R2_REVIEW.md) · **Normative destination:** `docs/phase3/ux.md` §3 + §16 check **99**; checks **96/97** historical for the ship at this pin (see §6).

## 0. Scope (D-F15-11)

The gated local seam-zone pass (`remesh_seam_zones`) resolves the owner ship's 29 intersecting pairs + 12 non-manifold vertices in normal repair. New outcome: **`repaired`**, exit 0, 24,858 tris, 3 shells, 0 pairs / 0 NM vertices, strict watertight, volume 690,938.453374 (Δ −0.049942 mm³), thin_walls **360** (was 362; advisory delta accepted), disconnected_pieces 3 unchanged. Copy only: one sentence source (CLI stdout == dialog `Result:` == status), existing vocabulary, no new dialog/command/JSON schema.

## 1. Owner ship normal repair — exact dialog/CLI copy (`400fca3`+fix15 pin)

**Report dialog title:** `Repair report — "working"` (unchanged). **Buttons:** `Close` only (88×32, primary, right-aligned) — **no `Try deep repair (slower)`** (0 blocking remaining → `deep_offer() == false`, fix14 check 98 rule). Status bar during dialog: `Repaired "working" — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; after Close: `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (same `Result:` sentence as dialog/CLI).

**Item block (exact order/lines):**

1. `Before: 24,918 tris, not watertight, volume 690,938.5 mm³`
2. `After: 24,858 tris, watertight, volume 690,938.5 mm³`
3. `Found 29 self-intersections (blocking) — faces pass through each other.`
4. **`Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`**
5. `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).`
6. **`Fixed: resolved 12 non-manifold vertices.`**
7. `Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.`
8. `Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.`
9. `Found 360 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.`
10. **`Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`**

- **Fixed-line templates (seam pass resolved; general, no file special-casing):**
  - self-intersections: `Fixed: resolved {pairs} self-intersection{s} (rebuilt {zones} seam zone{s}).` — `1 self-intersection` / `1 seam zone` singular; ship: 29 / 4.
  - non-manifold vertices: existing all-resolved form `Fixed: resolved {n} non-manifold vert{ex|ices}.` — ship: 12 → `Fixed: resolved 12 non-manifold vertices.` (no second `(rebuilt …)` clause; the seam detail is in the self-intersection line + action message).
  - These two seam-specific Fixed lines apply **only** when the seam pass resolved the issue to 0. If the seam pass rolls back (validation failure) or other mechanisms leave residue, the existing fix13/14 copy applies unchanged (`Could not fix: …`, mixed bowtie sentence, partial/`no_progress` rules).
- **Found lines/warnings unchanged** (self-intersections, bowtie, disconnected, thin-wall strings above; found counts = raw pre 29 / 12 / 3 / 360; `thin_walls` count 360, `thinnest wall 0.01 mm`, threshold `0.80 mm`).
- **`issues_found` counts blocking only** (2: self_intersections + nonmanifold_vertices; `issues_fixed` 2, `issues_remaining` 0); **warnings excluded** from found/fixed/remaining (`warnings` = 2: disconnected_pieces + thin_walls). This is the existing D9/D13/D14 convention; `Result: Repaired — 2 found, 2 fixed, 0 remaining.` is correct and **not** 4 found.
- **Result vocabulary:** status `repaired` (not `checked` — blocking issues were found and fixed), closing `Mesh is watertight.` (no `but not cleanly printable`), then thin-wall suffix `Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (same repaired-with-warnings convention as `dragon_head_1` raw: `Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — …`). No `Note:` of any kind. Exit code 0.

## 2. Action and JSON (additive, no schema break — D-F15-11)

- `actions_taken[]`: `{"code":"remesh_seam_zones","count":4,"message":"Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces."}`
  - `count` = number of seam clusters rebuilt (ship: 4).
  - Message template: `Rebuilt {clusters} seam zone{s} — replaced {removed} face{s} with {new} clean face{s}.` (singular handling for 1 zone/1 face; counts from the pass; ship 155 removed / 95 new). Spaced em dash, sentence case, trailing period, matches existing action-message style (`Separated 12 bowtie vertices into independent surface fans (…)`).
  - Optional additive `detail` on the action if the action struct supports a map: `{"clusters":4,"components":8,"removed_faces":155,"new_faces":95}` — nice-to-have, not required (RULINGS: no new JSON schema fields required; counts live in the message).
- `result`: `status:"repaired"`, `triangles:24858`, `watertight:true`, `volume_mm3:690938.453374`, `issues_found:2`, `issues_fixed:2`, `issues_remaining:0`, `warnings:2`; `verdict:"repaired"`; exit 0.
- `pre/post`: `pre {triangles:24918, shells:3, self_intersections:29, self_intersections_checked:true, non_manifold_vertices:12, watertight:false, volume:690938.503316}`; `post {triangles:24858, shells:3, self_intersections:0, non_manifold_vertices:0, boundary_edges:0, non_manifold_edges:0, inconsistent_edges:0, degenerate_triangles:0, duplicate_faces:0, watertight:true, volume:690938.453374}`; `kernel_valid:true`, `kernel_checked:true`.
- `issues[]` order: `self_intersections` (`severity:"blocking"`, `count:29`, `outcome:"fixed"`, found line above, fixed line above, detail retains `{found_pairs:29, intersecting_pairs:0}`), `nonmanifold_vertices` (`blocking`, `count:12`, `outcome:"fixed"`, found/fixed lines, detail `{remaining:0}` + optional `separated:0`), `disconnected_pieces` (`warning`, `count:3`, `outcome:"unchanged"`), `thin_walls` (`warning`, `count:360`, `outcome:"unchanged"`).
- `actions_taken` contains only `remesh_seam_zones` (count 4) — no `split_bowtie_vertices` (the seam pass pre-empts it). `notes:[]`.
- Optional additive issue detail proposed: on `self_intersections` `{rebuilt_zones:4, components:8, removed_faces:155, new_faces:95}` if available; otherwise the action message is authoritative and no new fields needed.

## 3. Dialog layout expectations (R3 measures exact)

- Shorter than the fix14 mixed report (no 3-line `Could not fix:` lines): 7 item lines + Before/After + Result; **measured at `12be96c`: 562×450 at both 1280×800 and 960×600** (contract prediction was ≈466–478; actual is 16–28 px shorter — no defect; ≤ 576 cap → **no scrollbar**, no clipping; width 562 (border) with 528 body; re-import clean report 562×346).
- Footer: only `Close` (88×32) at right edge `modal.right − 16`, bottom gap 15; no `Try deep repair (slower)`; no `Note:` line.
- `After:` reads `watertight` (strict post is clean); `Before:` reads `not watertight`.

## 4. Deep on the raw ship; clean re-run (`checked` vs `repaired`)

- **`fettle repair ship.stl --deep --json` on raw ship:** round 1 runs the seam pass → clean → deep loop stops clean in round 1: `deep {rounds:1, watertight:true, elapsed_s:≈0.7–1.0, stopped:"clean"}`, exit 0, same `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`, no `Note: deep repair stopped…`, `notes:[]`; dialog same as §1 (buttons `Close` only, no deep offer). Any history/undo title is the existing `Deep repair`; the report dialog title stays `Repair report — "working"` (no new title string; if R3 shows a `Deep repair` dialog title change, contract updated in R3 review).
- **Re-run on the already-clean output (or the spliced prototype `ship_spliced5.stl`; verified `400fca3` CLI):** exit 0, verdict/status **`checked`**, `issues_found 0 / issues_fixed 0 / issues_remaining 0`, `warnings 2`; items only disconnected 3 (`Found/Left unchanged`) + thin walls 360; `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; dialog `Repair report — "…"` opens (warnings > 0), `Close` only; `--deep` on the clean output is a no-op: `deep {rounds:1, watertight:true, stopped:"clean"}`, same `Checked` Result, `notes:[]`. `repaired` (blocking found+fixed) vs `checked` (clean input with advisories) read coherently: same thin-wall suffix, same `Mesh is watertight.`, different status word and found/fixed arithmetic.
- **Clean box control (check 98, unchanged):** `Already clean — 0 issues found. Checked 12 triangles; the model was not changed.`, `deep {rounds:1, watertight:true, stopped:"clean"}`, `notes:[]`, no deep offer.

## 5. Unchanged / boundary

- No changes to checks 81/82/94/95 or fix13/14 generic residual/deep-stop copy; rollback keeps the honest partial report; dragon/owlbear/cube/cavity/corpus reports unchanged (tester-owned); Boolean copy untouched.
- One sentence source: CLI stdout `Result:` == dialog `Result:` == status bar sentence for the same report; status during dialog uses the `Repaired "working" — …` summary form (existing engine rule), after Close the `Result:` line (both shown in §1).
- Dialog chrome fix11 unchanged (footer outside scroll, gap 15, right gap 16, first-frame/resize rules).

## 6. Checks (`docs/phase3/ux.md` §16)

- **New check 99 — Owner ship — seam-zone rebuild reaches clean (D-F15-9/10/11):** exact assertions and R3 checklist in `docs/phase3/ux.md` §16 (verdict `repaired`, exit 0, 0 blocking, exact Found/Fixed lines + `Result:` above, 360 thin walls, `Close` only/no deep offer/no Note, layout inside 576 at 960×600, status == CLI == dialog, action `remesh_seam_zones` message/count, `deep` on raw round 1 clean/no note, re-run output `Checked — 2 warnings…`, rollback path unchanged; real-pointer `:20` at the fix pin + CLI `--json`).
- **Checks 96/97 (fix14):** at the fix15 pin the owner ship no longer produces the mixed/partial outcome; their mixed-outcome assertions are **historical for the fix14 pin (`8ee9867`)** and remain the contract for any mesh that still ends `partially_repaired`/`no_progress`. The active owner-ship check is **99**; check **98** (clean control) unchanged. **81/82/94/95 unchanged**.
- **R3 verification checklist (`:20`, real pointer, at the final fix pin):** import owner ship via `File ▸ Import…` → units → banner → `Repair now`; capture normal dialog at 1280×800 and 960×600: title, exact Found/Fixed/Left unchanged/thin-wall lines, Result, `Close` only (no deep button), measured modal height/width, footer gap 15/right 16, no clipping/scroll; `After: 24,858 tris, watertight…`; close → status `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; CLI `--json` exact match + action/issue details + volume 690,938.453374, 0 pairs, 3 shells, exit 0; `--deep` on raw CLI round 1 clean/no note; re-import/re-run clean output → `Checked — 2 warnings, 0 issues to fix…`; clean Box control (98); rollback fixture/tester reference; `r3-*.png` shots + `UX_R3_REVIEW.md`.

## 7. R3 status (`12be96c`, 2026-12-30) — PASS

**Verdict: PASS at `12be96c`** (`fettle` sha256 `71947c87177325e97d6e39c423b27382752441365d3a265735d824f0d09961ba`, `fettle-app` `bc7e845da9e0bdbf011b933eef3c32df33220a95b301e45a1d07994e7088cf5e`; review HEAD `8d06902`, `git diff 12be96c HEAD -- crates` empty). Real-pointer `:20` + CLI verification ([`UX_R3_REVIEW.md`](UX_R3_REVIEW.md), `shots/r3-*.png`): **check 99 PASS** — dialog `Repair report — "working"` measured **562×450** at (359,175)–(920,624) 1280×800 and (199,75)–(760,524) 960×600; all lines exact (Before 24,918 not watertight 690,938.5 / After 24,858 watertight 690,938.5; Found 29 + `Fixed: resolved 29 self-intersections (rebuilt 4 seam zones).`; Found 12 + `Fixed: resolved 12 non-manifold vertices.`; 3 disconnected Found/Left unchanged; 360 thin-wall warning; `Result: Repaired — 2 found, 2 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`; OCR confirms paint); **`Close` only** (816,577,88×32) inside gap 15 / right gap 16, no deep offer, no `Note:`; status `Repaired "working" — …` while dialog open and `Result: Repaired — …` after Close (a11y/tooltip full); CLI exit 0 2.18 s identical lines + `actions_taken [{"code":"remesh_seam_zones","count":4,"message":"Rebuilt 4 seam zones — replaced 155 faces with 95 clean faces."}]`, issue details `{found_pairs:29,intersecting_pairs:0}` / `{remaining:0,separated:0}`, thin 360 detail min 0.012, output sha256 `492287c0…`; app == CLI numbers. **`--deep` raw** exit 0 2.5 s rounds 1 `stopped:"clean"` no note/`notes:[]`, same Result. **Re-import clean output** (app + CLI): dialog 562×346, `Result: Checked — 2 warnings, 0 issues to fix. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.`, `Close` only, no deep offer; CLI `checked`, 0/0/0, actions `[]`, `--deep` rounds 1 `stopped:"clean"`. **Clean Box control** (98): no dialog, `Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` **Partial regression** `bowtie_thin`: dialog 562×378 `Could not repair — 1 found, 0 fixed, 1 remaining (non-manifold vertices). Mesh is NOT watertight…` + enabled `Try deep repair (slower)`. No open UX-15 items; no new findings. Checks 96/97 historical for the fix14 pin; 98/81/82/94/95 unchanged.
