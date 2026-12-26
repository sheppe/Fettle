# Phase 3.8-fix 2 (phase3-fix9) — UX R2 review: real-pointer verification of checks 77–82 at `3284083`

**Reviewer:** @ux-designer · **Ticket:** DR9-T3 · **Code pin:** `3284083` (`fix(repair): honest inherited-intersection boolean policy and repair disclosure (DR9-T2)`) · **Review HEAD:** `dffc993` (docs/tests/verification only above the code pin; `git diff --stat 3284083..dffc993 -- crates` empty) · **Release:** `fettle-app` sha256 `380fa5866475ad5e69106a7bb7314037a24071471882b8515e5f7ce1c6cd33d1`, `fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31` (same pin as tester) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) + [`RULINGS.md`](RULINGS.md) D-F9-6…19 · **Baseline:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Desktop:** `:20` XFCE 1440×900, Fettle window 1280×800 at screen (6,71), window-only captures, `env -u WAYLAND_DISPLAY`.

## Verdict

**PASS at `3284083`.** Checks **77, 78, 79, 80, 82 PASS** on the real screen with the real pointer (78 partly harness/unit/code for the non-reachable causes — marked below); **81 is N/A** because Branch B shipped (D-F9-14, D-F9-7) and Branch A is queued. **UX-9-1, UX-9-2 and UX-9-3 are CLOSED.** No new findings (`UX-9-4…`: none). **Open P0/P1/P2: 0.** P3/writer notes below (not blockers).

| Item | R2 verdict | Evidence (level) |
|---|---|---|
| **77** Boolean success + inherited-note — D-F9-1 | **PASS** | Real pointer, both owner flows: exact success line in status bar; amber non-modal note banner with `⚠`, exact `Note: the result inherits self-intersections from "{name}".`, `Dismiss` (28×30) + tooltip `Dismiss notification`; Esc / Dismiss / next status change clear it; success line stays; single-line note, no clipping; contrast 11.97:1; banner never appended to result line. |
| **78** Boolean failure copy names cause — D-F9-2 | **PASS** | Real pointer: operand-not-closed exact sentence in red status pill + red error banner, names `"f15_open_sheet"`, generic sentence absent, scene unchanged (2 objects / 14 tris), banner dismisses cleanly. Causes b/c/f: no pointer fixture — app reason-mapping unit test (exact sentences, never generic) + tester `error_copy_cli` / `ui_fix15_boolean_error_copy` (6/6) + code read (marked harness/code/tester evidence). |
| **79** Empty boolean is honest success | **PASS** | Real pointer: two boxes (Box 2 scaled ×2) → `Boolean: Subtract (2 operands) — "Box 1" − "Box 2" → empty — nothing remains.` normal status (no error pill/banner/red/amber), Objects 0, `idle | 0 tris | 0 objects`. |
| **80** Boolean cancel — D-DR-1 | **PASS** | Real pointer: async dragon subtract busy at 0.216 s → click `Cancel operation` → acknowledged 0.281 s, status exactly `Cancelled. Scene unchanged.`, scene 2 objects / 500,052 tris, selection preserved (dragon primary), no note/error banner. |
| **81** Repair honesty Branch A | **N/A** | Branch B shipped (D-F9-14); Branch A queued with the repair-quality bundle (BVH 2.9–3.0 s / 6.2–6.3 s costed in RESEARCH). |
| **82** Repair honesty Branch B — D-F9-4/D-F9-14 | **PASS** | Real pointer: raw `dragon_head_1` Repair → dialog opens 3.37 s, Result (3 lines, 497×48) ends exact `Note: self-intersections were not checked for meshes above 50,000 triangles.` fully visible in the dialog (560×512, no scroll); small Box repair → no dialog, `Result: Already clean …` with no Note. CLI/JSON (`self_intersections_checked=false`, `notes[] code:"self_intersections_unchecked"`) per tester gate `repair_honesty`. |
| **UX-9-1** generic collapsed failure (P1) | **CLOSED** | Both owner flows now succeed; operand error shows the specific sentence in pill + banner; generic sentence appears nowhere in production code (only an app unit-test assertion) and in no observed state. |
| **UX-9-2** inherited defect blocks booleans (P1) | **CLOSED** | Dragon + Box and owlbear + Sphere r4 both succeed (objects created, exact success line, real pointer); inherited residue disclosed via the exact Note in CLI/JSON and app banner; clean results (e.g. `dragon_intersect`) carry no note (tester kernel-validate 14/14). |
| **UX-9-3** repair clean claim with check skipped (P1) | **CLOSED** | Branch B: canonical Result ends the exact Note in CLI and dialog; dialog opens whenever skipped; JSON note + `self_intersections_checked=false`; ≤50k unchanged. |

## Method & fixtures

- **Method:** fresh `env -u WAYLAND_DISPLAY ./target/release/fettle-app --open <fettle>` (blank app for empty/small-repair/error flows); real pointer `xdotool` hover+click (ctrl+click for multi-select); live AccessKit→AT-SPI tree; `import -window`; OCR (`tesseract -l deu`) and PIL pixel probes. No vision call. All a11y extents are window-relative.
- **Fixtures (scratch, never committed; `/home/sheppe/.hermes/cache/scratch/fettle-bool/ux/`):** `dragon_repaired.fettle` (from `dragon_repaired.stl`, 500,040 tris), `owl_sphere.fettle` (owlbear_repaired 1,600,010 tris + `Sphere 1` r4 at (−52.7,−13.8,12); made in R1 via the same engine Add), `open_sheet.fettle` (`f15_open_sheet.stl`, 2 tris), `dragon_head_1.fettle` (raw 500,037 tris). All created with `fettle run` import+save; the Combine/Repair flows themselves were driven with the real pointer.
- **Automation note:** on the 1.6M-tri scene `ctrl+click` needs a ~0.35 s Ctrl hold (frame time); not an app issue. First click attempts on the owlbear row missed until the scene settled; retried cleanly.

## Check 77 — success + inherited note (real pointer, PASS)

**Dragon (500,040 tris) − Box 1.** Open → select the `dragon_repaired` row → Add ▸ Box (20³) → Properties Position X 50 / Y 100 / Z 50 → `origin (50,100,40)`; click dragon row then Ctrl+click `Box 1` → status `Selected 2 objects: "dragon_repaired" (primary), "Box 1". Subtract: "dragon_repaired" − "Box 1".`, primary tag (136,148). Combine ▸ Subtract:
- Busy seen 0.194 s: `Subtracting… 0.7 s` + enabled `Cancel operation` 112×32 (684,92) (`r2-dragon-busy.png`).
- Success **10.84 s**: status (22,778,**643×16**) `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, 499,822 tris).` — exact format, normal text (status band red px 0), measured width 645.6 px ≤ 724 cap → **not truncated**. Objects: 1 object `dragon_repaired` (primary), `idle | 499,822 tris | 1 objects`.
- **Amber note banner** (`r2-dragon-success.png`, `-banner.png`): `⚠` label (263,131,14,18), body `Note: the result inherits self-intersections from "dragon_repaired".` (285,132,**398×16**, one line), `Dismiss` button (852,125,28×30); text ends x=683 well left of Dismiss (852) — no overlap/clipping. Pixels: amber border/icon `(240,178,74)` 1262 px in the banner region; fill `(46,41,33)`; contrast: body text 11.97:1, amber 7.68:1 (readable). Banner is not in the result line.
- **Tooltip:** hover `Dismiss` 1 s → a11y tooltip label `Dismiss notification`; screenshot `r2-dragon-dismiss-tooltip.png`.
- **Esc:** `Escape` → banner + Dismiss gone, status still the success line (`r2-dragon-note-esc.png`).
- **Dismiss:** Undo restores Box 1 (`Undo: Boolean — Subtract.`, 500,052 tris), Subtract again (11.06 s) → banner returns → real click `Dismiss` → banner gone, status stays success (`r2-dragon-success-2.png`, `r2-dragon-note-dismissed.png`).
- **Next status change:** Undo, Subtract again (10.71 s) → banner returns → click Objects row `dragon_repaired` → status `Selected "dragon_repaired".`, banner cleared (`r2-dragon-note-cleared-by-status.png`).

**Owlbear (1,600,010 tris) − Sphere 1 (r4).** Open `owl_sphere.fettle` → select `owlbear_repaired` then Ctrl+click `Sphere 1` → `Selected 2 objects: "owlbear_repaired" (primary), "Sphere 1". Subtract: "owlbear_repaired" − "Sphere 1".`; Combine tooltip `Subtract the other selected objects from the primary object (owlbear_repaired − others).` (`r2-owl-combine-menu.png`):
- Busy seen 0.31 s: `Subtracting… 0.8 s` + `Cancel operation` (`r2-owl-busy.png`).
- Success **30.24 s**: status (22,778,**685×16**) `Boolean: Subtract (2 operands) — "owlbear_repaired" − "Sphere 1" → "owlbear_repaired" (1 object, 1,600,970 tris).` (measured 687.1 ≤ 724 → full, no ellipsis); Objects 1 object `owlbear_repaired`, `idle | 1,600,970 tris | 1 objects`.
- Banner: `⚠` (263,131,14,18), `Note: the result inherits self-intersections from "owlbear_repaired".` (285,132,**404×16**, one line), `Dismiss` (852,125,28,30); amber 1262 px, same palette; no overlap (`r2-owl-success.png`, `-banner.png`).
- No truncation/clipping at 1440×900: both banners single-line 398/404 px inside the 557 px message area; both status lines ≤ 724 px cap; dialog-free layout.

## Check 78 — failure copy names the cause (PASS; operand real pointer, rest harness/code/unit)

**Operand not closed (real pointer).** Open `open_sheet.fettle` (`f15_open_sheet`, 2 tris) → Add ▸ Box (`Box 1`) → select sheet primary then Ctrl+click Box → `Selected 2 objects: "f15_open_sheet" (primary), "Box 1". Subtract: "f15_open_sheet" − "Box 1".` → Combine ▸ Subtract (sync, 0.161 s):
- Status error pill (29,778,**412×16**): **`"f15_open_sheet" is not a closed solid — repair it before subtracting.`** — names the operand; measured 408.4 px ≤ 696 error-pill cap; error pill fill `(60,42,45)`, border `(130,65,61)`, dot/text palette, red pixels 1518 (`r2-error-operand.png`, `-crop.png`).
- Viewport error banner (label 275,132,412×16; `!` icon 263,131,4,18; `Dismiss` 852,125,28,30) shows the same sentence.
- **Generic sentence absent** (whole-tree search `the boolean could not produce a valid solid` → 0; `Generic present? False`).
- **Scene unchanged:** Objects `(2)` `f15_open_sheet` (primary tag 133,148) + `Box 1`; `Selected: 2 objects`; Properties `Primary: f15_open_sheet`; `idle | 14 tris | 2 objects`.
- **Clean dismiss:** real click `Dismiss` → banner label/icon/Dismiss gone; status pill keeps the error sentence (`r2-error-dismissed.png`, `-crop.png`); scene still 2 objects / 14 tris.

**Result-would-self-intersect, kernel, fallback (harness/unit/code only — no pointer fixture):**
- `crates/app/src/lib.rs:2168–2180` maps by `OpReason` (not substring): `SelfIntersectingResult` → `{Op} could not finish: the result would self-intersect. Nothing was changed.`; `KernelRejectedGeometry` → `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`; `Other` → `{Op} could not finish. Nothing was changed.`; `OperandNotClosed` → engine sentence (tested above).
- Unit test `boolean_error_reason_mapping_is_specific_and_never_generic` (`lib.rs:9810`) asserts exactly those sentences and that the generic sentence never appears; async mapping test `async_boolean_error_uses_actual_op_and_reason` (`lib.rs:9909`).
- Tester evidence: gate `error_copy_cli` PASS (CLI stderr exact operand sentence, JSON `result` == sentence, `reason:"operand_not_closed"`); harness `ui_fix15_boolean_error_copy` 6/6 (operand sentence + empty); `ops/tests/boolean_policy.rs` typed reasons.
- Old generic string in repo: 0 production occurrences (only the unit-test assertion) — verified by grep; `docs/user-guide.md` lines 86/280 still quote it (writer close-out, see Notes).

## Check 79 — empty result is honest success (real pointer, PASS)

Blank app → Add ▸ Box (Box 1) → Add ▸ Box (Box 2) → select Box 2, Properties Scale X/Y/Z = 2 (`Scaled "Box 2" (x) — factor 2.00.` etc., bbox label `Box 2 — selected · primary · 40 × 40 × 40 mm`) → select Box 1 primary then Ctrl+click Box 2 → `Selected 2 objects: "Box 1" (primary), "Box 2". Subtract: "Box 1" − "Box 2".` → Subtract (0.153 s):
- Status (22,778,**484×16**): `Boolean: Subtract (2 operands) — "Box 1" − "Box 2" → empty — nothing remains.` — normal status styling (pill fill normal `(28,31,37)`; no red/amber in status band; red px 28 only from an axis glyph at x 945..971; amber 0); **no error banner, no note banner** (`r2-empty-success.png`).
- Objects: `No objects yet.` + `Imported models and primitives appear here.`; `Repair: none selected`; `idle | 0 tris | 0 objects` — operands removed honestly; generic sentence absent.

## Check 80 — Boolean cancel (real pointer, PASS)

Dragon_repaired + Box 1 selected (same steps as check 77) → Subtract → busy `Subtracting… 0.7 s` seen at **0.216 s** (`r2-dragon-cancel-busy.png`) → real click `Cancel operation` (740,108) → **acknowledged 0.281 s** → status exactly `Cancelled. Scene unchanged.` (normal styling); Objects `(2)` `dragon_repaired` (primary tag 136,148) + `Box 1`; `Repair: 2 of 2 selected objects watertight`; `idle | 500,052 tris | 2 objects`; selection preserved (`primary` tag intact); no note/error banner (`r2-dragon-cancel.png`).

## Check 81 — Branch A (N/A)

Branch B shipped per D-F9-14 (`D-F9-7` default); Branch A (indexed >50k check, BVH 2.9–3.0 s @500k / 6.2–6.3 s @1.6M) queued for the next phase. No Branch A requirements verified or claimed.

## Check 82 — Repair Branch B disclosure (real pointer + tester JSON, PASS)

**Large raw mesh (500,037 tris) — `dragon_head_1.fettle` → Repair.**
- Busy `Repairing… 0.8 s` (`r2-repair-dragon-busy.png`); dialog opens **3.37 s** (`Repair report — "dragon_head_1"` 376,163,257×20), outer **560×512** (border 359..920 × 144..655), fits the 1280×800 window with no scroll (`r2-repair-dragon-report.png`, `-crop.png`).
- Before (376,211,358×16): `Before: 500,037 tris, not watertight, volume 352,045.8 mm³`; After (376,233,324×16): `After: 500,040 tris, watertight, volume 352,046.6 mm³`; 4 Found/Fixed pairs + thin-wall warning; buttons: only `Close` (816,607,88,32).
- **Result** (376,525,**497×48**, 3 lines): `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` — **ends with the exact Note**; OCR of the screenshot reads all three lines inside the dialog (`... Note: self-intersections were not checked for | meshes above 50,000 triangles.`), no clipping.
- Close → dialog gone; status (22,778,724×16 a11y) carries the same `Result:` sentence; visually capped at the 724 px status width with hover tooltip full (existing status-bar behaviour; the dialog is the primary full-text display) (`r2-repair-dragon-closed.png`).

**Small ≤50k mesh — Add ▸ Box (12 tris) → Repair.** No dialog opens (`Repair report` absent); status (22,778,537×16) `Result: Already clean — 0 issues found. Checked 12 triangles; the model was not changed.` — **no Note**, Box 1 remains (`r2-repair-small-box.png`). No unnecessary dialog for a checked clean mesh.

**CLI/JSON (tester evidence, `after/gate.json` `repair_honesty`):** dragon raw: verdict `repaired`, `self_intersections_checked=false`, `notes=[{code:"self_intersections_unchecked", level:"info", message:"Note: self-intersections were not checked for meshes above 50,000 triangles."}]`, `result_sentence` ends the exact note (`exact_note_in_sentence=true`, `exact_note_in_notes=true`); owlbear raw: `partially_repaired` 7/6/1 with the same note; small-mesh unit test asserts no note; app unit test `skipped_self_intersection_check_flag_opens_repair_report_condition` proves the dialog opens when the check was skipped even at 0 found/0 warnings.

## Notes (non-blocking, no new findings)

- **Writer (user guide) — stale copy:** `docs/user-guide.md:86` and `:280` still quote the retired sentence `Boolean: the boolean could not produce a valid solid. No output written.` (and the old troubleshooting answer). Update in the writer close-out to the UX_DELTA §1–§2 strings (Note banner, cause sentences, empty success), per D-F9-6/8. Not an app defect and not a UX-9-4.
- **`docs/phase3/ux.md` legacy error catalogue (line 75)** updated by this review to point at the phase3-fix9 §2 failure sentences (old collapsed sentence retired).
- **P3 — status bar after closing the repair dialog:** the full Branch B Result sentence (≈1,138 px) is capped at the 724 px status width (hover tooltip shows full; a11y label full). The dialog shows it wrapped on 3 lines; existing status-bar behaviour, accepted.
- **P3 — `fettle combine` empty handling** stays a combine failure per D-F9-17(b) (not check 79; engine/UI keep honest empty success).
- **No UX-9-4:** observed app copy matches `UX_DELTA.md` §1/§2/§4 verbatim in every state reached (success line, Note sentence, operand-not-closed sentence, empty line, cancel line, Branch B note); no string discrepancy found.

## Captures (`docs/phase3-fix9/shots/`)

| File | State |
|---|---|
| `r2-dragon-busy.png`, `r2-dragon-success.png`, `r2-dragon-success-banner.png`, `r2-dragon-dismiss-tooltip.png`, `r2-dragon-note-esc.png`, `r2-dragon-success-2.png`, `r2-dragon-note-dismissed.png`, `r2-dragon-note-cleared-by-status.png` | Check 77 dragon: busy, success + amber note banner, hover tooltip, after Esc, after Dismiss, after next status change |
| `r2-owl-two-selected.png`, `r2-owl-combine-menu.png`, `r2-owl-busy.png`, `r2-owl-success.png`, `r2-owl-success-banner.png` | Check 77 owlbear: 2 selected (owlbear primary), Combine tooltip, busy, success + amber note banner |
| `r2-error-selected.png`, `r2-error-operand.png`, `r2-error-operand-crop.png`, `r2-error-dismissed.png`, `r2-error-dismissed-crop.png` | Check 78 operand-not-closed: selection, red pill + banner + sentence, after clean Dismiss (pill remains) |
| `r2-empty-selected.png`, `r2-empty-success.png` | Check 79: Box 1 primary − Box 2 (×2) selected; empty success line, no error/banner |
| `r2-dragon-cancel-busy.png`, `r2-dragon-cancel.png` | Check 80: busy card before Cancel; `Cancelled. Scene unchanged.` with scene/selection intact |
| `r2-repair-dragon-busy.png`, `r2-repair-dragon-report.png`, `r2-repair-dragon-report-crop.png`, `r2-repair-dragon-closed.png`, `r2-repair-small-box.png` | Check 82: raw dragon repair busy; dialog with 3-line Result ending Note; result crop; status after Close; small Box repair without dialog/note |

**Recommendation:** accept DR9-T3 R2 PASS at `3284083`; close UX-9-1/2/3; writer updates `docs/user-guide.md` §86/§280 in close-out; Branch A remains queued per D-F9-14.
