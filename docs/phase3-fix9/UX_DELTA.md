# Phase 3.8-fix 2 (phase3-fix9) — UX contract delta: boolean outcomes, honest failures, inherited self-intersections, repair disclosure

**Ticket:** DR9-T3 · **Author:** @ux-designer · **Status:** R1 contract (baseline `f8c042b`; DR9-T2 engineer + DR9-T1 RESEARCH in parallel; R2 real-pointer review after fix) · **Baseline review:** [`UX_R1_REVIEW.md`](UX_R1_REVIEW.md) · **Shots:** `docs/phase3-fix9/shots/r1-*.png` · **Normative destination:** `docs/phase3/ux.md` §16 (checks 77–82).

## 0. Rulings implemented

- **D-F9-1** never block a boolean on an inherited defect; never hide a new one — resolve first; if the result still carries *inherited* intersections, return it with the explicit `Note:` below; new intersections still fail with the specific reason.
- **D-F9-2** failures name the cause (operand not closed — named; result would self-intersect; kernel could not handle geometry; honest fallback); one stable engine reason, never the substring-collapsed generic sentence.
- **D-F9-4** repair honesty above `SELF_INTERSECTION_MAX_TRIS = 50 000` — both branches in §4; **recommended default: Branch B unless RESEARCH shows an affordable indexed check** (RESEARCH.md was a skeleton at contract time; mark the shipped branch in R2).

House style everywhere: plain sentences, spaced em dash ` — `, sentence case, straight quotes, `Note:` / `Warning:` like existing copy, **no** `Error:`, no raw Rust/codes, no `%`.

## 1. Success + D-F9-1 inherited-intersections note

**Result line — unchanged format** (CLI stdout, CLI/dialog `Result:`, engine `out.result`, JSON `result`):
- `Boolean: Subtract (2 operands) — "A" − "B" → "A" (1 object, N tris).`
- `Boolean: Merge (2 operands) — "A" + "B" → "A" (1 object, N tris).`
- `Boolean: Intersect (2 operands) — "A" & "B" → "A" (1 object, N tris).`
- Multi-operand subtract: `Boolean: Subtract (3 operands) — "A" − ("B" + "C") → "A" (1 object, N tris).`
- Empty: see §3. App status: normal left status text (not error/warning pill; no error banner).

**Inherited-intersections note (only when the returned result still carries intersections that came from operand(s), D-F9-1) — exact sentence:**
- `Note: the result inherits self-intersections from "A".` (one operand; use the operand's object name; target order)
- Two operands: `Note: the result inherits self-intersections from "A" and "B".` · three+: `Note: the result inherits self-intersections from "A", "B" and "C".`
- **Never** appended to the result line. **Where it appears:**
  - **CLI `fettle run` stdout:** its own line immediately after the Boolean result line; JSON command entry `extra_lines` contains the exact string (existing run-report field; no spaces prefix).
  - **`fettle combine --json`:** the same sentence in top-level `notes[]` with `code: "inherited_self_intersections"`, `level: "info"`, `message: <exact sentence>`.
  - **App:** a non-modal **note banner** at the viewport top-left — reuse the error-banner frame/position/width (`banner_w = (viewport_w − 124).clamp(260, 680)`, top = viewport top + 48 + busy offset, 10×8 inner margin, 8 px radius), **warning style** (`theme::WARNING` amber border, `theme::WARNING_BG` fill, `⚠` icon), wrapped body text exact sentence at 13.5 px `TEXT_PRIMARY`, `Dismiss` button (accessible name `Dismiss`, tooltip `Dismiss notification`). It is non-modal: does not block viewport/selection/next commands; Esc dismisses when no dialog; dismiss/next status change clears it. The status bar keeps the success result line unchanged (do **not** rely on appending the note there — measured below).
  - **JSON report (combine/combine-json):** `notices`/`notes` as above; never present the result as clean without the note.
- **User meaning (for the writer/user guide):** the combine succeeded and made a real result object; the result still contains overlapping faces that were already in the input `"A"` — the combine did not create them. Some slicers may print/ignore them; others may warn or reject. Do not claim repair will fix them unless the shipped §4 branch actually does.

## 2. Failure state table (D-F9-2)

All failures: **app** shows the exact sentence in the status bar error pill (light-red text `0xffd7d2` on `ERROR_BG`, red `0xff6b5a` dot/border) **and** the viewport error banner (red `0xff6b5a` text + `!` icon + `Dismiss` button); **CLI `fettle run`** prints `error: command {k} (boolean): {sentence}` on stderr; **JSON** command record `status:"error"`, `result:{sentence}`, plus stable `reason` code. No dialog. **Scene unchanged** in every failure row: objects/meshes/selection/undo depth unchanged, no object created/removed, no output file written.

| # | Cause (stable reason code) | Exact sentence (`{Op}` = Subtract / Merge / Intersect; `{op}` = subtracting / merging / intersecting) |
|---|---|---|
| a | operand not a closed solid — `operand_not_closed` (name the offending operand; target order) | `"{name}" is not a closed solid — repair it before {op}.` (e.g. `"Box 1" is not a closed solid — repair it before subtracting.`) |
| b | result would self-intersect (new intersections, not inherited) — `self_intersecting_result` | `{Op} could not finish: the result would self-intersect. Nothing was changed.` |
| c | kernel could not handle the geometry — `kernel_rejected_geometry` | `{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.` |
| d | **empty result is NOT an error** — no reason code | `Boolean: {Op} ({n} operands) — {formula} → empty — nothing remains.` (existing line; exit 0 / status normal; operand objects removed, selection cleared; JSON `empty: true`; undo restores; no error pill/banner) |
| e | cancelled (app async only; D-DR-1 unchanged) | `Cancelled. Scene unchanged.` (normal status; busy card `{Merging|Subtracting|Intersecting}… {elapsed:.1} s` + `Cancel operation`; no error/banner/undo) |
| f | any other boolean failure — `boolean_failed` | `{Op} could not finish. Nothing was changed.` |

- The collapsed sentence `Boolean: the boolean could not produce a valid solid. No output written.` must **disappear** for causes a/b/c/f (mapping by stable reason, not substring). Do not show raw engine text, Rust debug or `error:` prefixes.
- Examples of b/c/f per op: `Subtract could not finish: the result would self-intersect. Nothing was changed.` · `Merge could not finish: the kernel could not handle this geometry. Nothing was changed.` · `Intersect could not finish. Nothing was changed.`
- `fettle combine` CLI keeps its own command framing; where it shares the engine cause it should name the same reason (writer/engineer note; not the owner's UI path).

## 3. Empty result and cancel (existing copy kept)

- Empty: `Boolean: Intersect (2 operands) — "Box 1" & "Cube 2" → empty — nothing remains.` — honest success (not an error); app normal status, no banner; JSON `empty:true`; objects removed by design.
- Cancel (app async Boolean): busy card already shows `Subtracting… {elapsed:.1} s` + enabled `Cancel operation` (baseline observed); cancel → `Cancelled. Scene unchanged.` normal status, scene/selection/undo untouched, stale worker result discarded. CLI/run scripts cannot cancel.

## 4. D-F9-4 — repair honesty above 50 000 triangles (both branches; mark shipped branch in R2)

Repair currently skips the self-intersection check when `tris > 50 000` and still reports `watertight` (`pre/post.self_intersections_checked=false` on dragon/owlbear). Write **one** branch:

**Branch A — indexed check ships (if RESEARCH proves it affordable at 500k–1.6M tris; preferred when feasible):**
- Repair runs the check for all sizes; JSON `post.self_intersections_checked = true`.
- Findings use the existing vocabulary: `Found {n} self-intersection(s) (blocking) — faces pass through each other.` then `Fixed: resolved {n} self-intersections (merged {m} … with boolean union).` / `Fixed: self-intersections resolved.` (deep: `Fixed: resolved {n} self-intersections during deep repair.`) or `Could not fix: {n} self-intersections (blocking) — …`.
- Residual intersections count as remaining blocking issues (status `partially_repaired`/`could_not_repair`, D10 closing clause; deep offer per check 73); never `Repaired` while residue remains. No unchecked note.

**Branch B — check stays skipped (recommended default for R1 if RESEARCH is silent/inconclusive or cost is too high):**
- Exact disclosure sentence, appended as the last sentence of the canonical repair Result sentence (one sentence source, CLI `Result:` == dialog `Result:`, D-F8-11):
  `Note: self-intersections were not checked for meshes above 50,000 triangles.`
  (after base + thin-wall warning, e.g. `Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.`; wraps to 3 lines in the 528 px dialog body — no clipping.)
- Shown in the Repair report dialog (`Result:` line) and CLI `Result:` line; the app opens the repair report dialog whenever the check was skipped (`found > 0 || warnings > 0 || deep_offer() || !self_intersections_checked`) so the disclosure is never only on a truncated status line.
- JSON: top-level `notes[]` gains `{ "code": "self_intersections_unchecked", "level": "info", "message": "Note: self-intersections were not checked for meshes above 50,000 triangles." }`; `pre/post.self_intersections_checked` remain `false`. Meshes ≤ 50 000 tris keep `checked=true` and never show the note. **Never** `Already clean`/`Repaired … watertight` alone for an unchecked large mesh.

## 5. Combine entry copy (confirmed baseline, no new dialog)

- Menu tooltip (baseline verified): `Subtract the other selected objects from the primary object ({primary} − others).`; Merge: `Merge selected objects into one (union).`; Intersect: `Keep only the overlapping volume of the selected objects.`
- Primary = first selected; the UI already shows: Objects amber `primary` tag on the first row + row tooltip `Click to select. Ctrl+click to add/remove. The first selected object is the primary (Subtract cuts from it).`; status after 2-select: `Selected 2 objects: "dragon_repaired" (primary), "Box 1". Subtract: "dragon_repaired" − "Box 1".`; viewport top: `2 selected · primary: dragon_repaired · …`. No new dialog; writer: one sentence in the user guide clarifying selection order/primary for Subtract.

## 6. Measurements (DejaVuSans 13.5 px; factor 0.913 × PIL 13; status region at 1280 window)

- Status bar: normal text max ≈ **724 px** (measured a11y label cap 724; left region 740 px, truncated with hover tooltip showing full text); error pill text max ≈ **696 px** (fits one line).
- Error banner at default 1280×800: frame x 253..889 → **637 px** wide; message label area ≈ **557 px** (a 580.6 px sentence would wrap — see c below); `Dismiss` 28×30 at (852,125); error text label at (275,132). Note banner uses the same frame (warning colours); inherited note 393.2 px fits one line.
- Success result line example (`dragon_repaired` − `Box 1`): **645.6 px** (fits 724 status width).
- Inherited note: `Note: the result inherits self-intersections from "dragon_repaired".` **393.2 px**; `…"A" and "B".` 352.9 px; `"A", "B" and "C".` 379.6 px.
- Failure sentences: (a) `"Box 1" … before subtracting.` **348.0 px**; (a) with `"dragon_repaired"` **412.1 px**; (b) Subtract **469.5 px** / Merge **456.0** / Intersect **471.5**; (c) with "the shape kernel" would be 580.6 px → **wraps the 557 px banner**, so ship **`{Op} could not finish: the kernel could not handle this geometry. Nothing was changed.`** = Subtract **541.0 px**, Merge 527.5, Intersect 543.0 (all ≤ 557 px, single line, ≤ 696 pill); (f) **285.2 px**. Long `{name}` in (a) is allowed to wrap the banner; status pill truncates with full-text hover tooltip.
- Branch B: note sentence **460.6 px**; repaired dragon-class Result with note **1138.1 px** → 3 lines in the 528 px dialog body; already-clean big-mesh Result with note **994.1 px** → 2 lines.

## 7. Acceptance checks (to add to `docs/phase3/ux.md` §16; next free numbers 77+) — also added in R1

- **77. Boolean success + inherited-intersection note (D-F9-1):** on repaired dragon/owlbear, box/cylinder/sphere boolean succeeds (object created, strict watertight, kernel valid) with the result-line format unchanged; if inherited residue remains: separate CLI stdout line + JSON `extra_lines`/`notes[]` with exact `Note: the result inherits self-intersections from "{name}".`, and the app shows the amber non-modal note banner (exact sentence + `Dismiss`, viewport not blocked) while the status bar keeps the success result; clean results show no note; new intersections still fail (check 78).
- **78. Boolean failures name the cause (D-F9-2):** for each cause a/b/c/f the app status error pill + error banner, CLI stderr and JSON carry the exact sentence and stable `reason` code from §2 (never `the boolean could not produce a valid solid`); `Nothing was changed.`/scene-unchanged verified (objects/selection/undo/digest unchanged, no object created); CI: a11y label regex + error-pill/banner pixel colours + CLI/JSON.
- **79. Empty boolean is honest success (D-F9-2):** result line `Boolean: {Op} ({n} operands) — {formula} → empty — nothing remains.`, command ok / exit 0, JSON `empty:true`, operands removed + selection cleared (undo restores), normal status, no error pill/banner; generic error absent.
- **80. Boolean cancel (D-DR-1, app async):** busy card `{Merging|Subtracting|Intersecting}… {elapsed:.1} s` + enabled 112×32 `Cancel operation`; cancel ≤ 1 s → exactly `Cancelled. Scene unchanged.` normal status; scene/selection/undo unchanged; no error/note banner; worker result discarded.
- **81. Repair self-intersection honesty — Branch A (if indexed check ships):** >50k repairs run the check (`post.self_intersections_checked=true`); findings use `Found {n} self-intersection(s) (blocking) — faces pass through each other.` + `Fixed: …` / `Could not fix: …`; residual ones are remaining blocking issues (never `Repaired`; D10 closing clause + deep offer); no unchecked note; JSON `self_intersections_checked=true`.
- **82. Repair self-intersection honesty — Branch B (if check stays skipped; default pending RESEARCH):** >50k repairs' canonical Result sentence ends `Note: self-intersections were not checked for meshes above 50,000 triangles.` identically in CLI and dialog (dialog opens even with 0 found/0 warnings), JSON `notes[]` carries `code:"self_intersections_unchecked"` + the message and `post.self_intersections_checked=false`; ≤50k repairs show no note (`checked=true`).
