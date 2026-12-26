# Phase 3.8-fix 2 (phase3-fix9) — UX R1 baseline review: Boolean failure collapses to one generic sentence on repaired dragon/owlbear

**Reviewer:** @ux-designer · **Ticket:** DR9-T3 · **Baseline code:** `f8c042b` (review HEAD `47379cb`, docs/briefs only; `git diff --stat f8c042b..HEAD -- crates` empty) · **Release:** `target/release/fettle-app` sha256 `e81d201b116f0fc3eb8dabed07873bc1a0a45361099482f119fc3fea33f0d252`, `target/release/fettle` sha256 `8af571e0bf9114bbb5c1743233d03fc4bb3ff043ea9d9b64eac08ef85a4895e0` (same baseline pin as tester) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Desktop:** `:20` XFCE 1440×900, Fettle window 1280×800 at screen (6,71), window-only captures, `env -u WAYLAND_DISPLAY`.

## Verdict

**FAIL at `f8c042b`.** Reproduced the owner's exact flow on the real screen with the real pointer on **both** repaired owner models: Combine ▸ Subtract (main model primary, primitive secondary) ends in a dead end with the single collapsed sentence `Boolean: the boolean could not produce a valid solid. No output written.` — no cause, no named operand, no next step. Additionally, the repaired owner meshes were reported as clean while the self-intersection check is skipped for large meshes. Full evidence below; screenshots `docs/phase3-fix9/shots/r1-*.png`.

| ID | Severity | Finding | Status at baseline |
|---|---|---|---|
| **UX-9-1** | P1 (owner-reported dead end) | Every Boolean failure collapses to one generic sentence (`Boolean: the boolean could not produce a valid solid. No output written.`) — cause, offending operand and next step are hidden; same screen for dragon subtract, dragon merge/disjoint and owlbear sphere. | **OPEN** — real pointer, both models |
| **UX-9-2** | P1 (D-F9-1) | No inherited-vs-new distinction: repaired dragon fails **every** boolean, including a disjoint merge where nothing can intersect; inherited self-intersections block an honest operation instead of returning a result with an honest note. | **OPEN** — CLI probes + code; UI shows UX-9-1 |
| **UX-9-3** | P1 (D-F9-4 honesty) | Repair of both owner models (>50k tris) reports `Repaired … Mesh is watertight.` while `self_intersections_checked=false`; no disclosure to the user that the check was skipped. | **OPEN** — JSON + code inspection |
| — | PASS | Combine entry affordances: primary is discoverable (amber `primary` tag, viewport `2 selected · primary: {name}`, Objects row tooltip, status `Selected 2 objects: "A" (primary), "B". Subtract: "A" − "B".`); menu tooltip names the primary (`Subtract the other selected objects from the primary object (A − others).`). Boolean busy card: `Subtracting… {t} s` + enabled 112×32 `Cancel operation`. Error styling (red pill + dismissible banner) renders. | PASS |

## Fixtures & method

- **Fixtures (scratch, never committed):** `/home/sheppe/.hermes/cache/scratch/fettle-bool/dragon_repaired.stl` (500,040 tris, sha256 `b972c440…e3d0`), `owlbear_repaired.stl` (1,600,010 tris, sha256 `b4a92c1e…5baf`); wrapped as `.fettle` in scratch `fettle-bool/ux/` via `fettle run` import+save (`dragon_repaired.fettle`, `owl_sphere.fettle`).
- **Method:** fresh `env -u WAYLAND_DISPLAY ./target/release/fettle-app --open <fettle>`; real pointer (`xdotool` hover+click) for selection/Add/Properties/Combine; live AccessKit→AT-SPI tree; `import -window` screenshots; OCR (`tesseract -l deu`) and PIL pixel probes. No `vision_analyze` call; no claim below comes from an image alone.
- **Owlbear scene note:** because numeric editing in Properties on the 1.6M-tri scene was too sluggish/flaky under the automation pointer (the first attempt mis-scaled/mis-placed the sphere), the start scene `owl_sphere.fettle` (owlbear_repaired + `Sphere 1`, radius 4 at `(−52.7,−13.8,12)`, exactly the `owl_sub5` setup) was generated with the same engine Add command via `fettle run`; the **Combine flow itself (selection, menu, Subtract, busy, error) was real pointer**. Dragon's primitive was added and positioned entirely with the real pointer (Add ▸ Box, Properties Position X/Y/Z, Ctrl+click).
- **Baseline CLI raw errors (scratch probe reports from coordinator run; tester's baseline re-run matches):** `dragon_sub.report.json` / `dragon_merge_far.report.json` / `owl_sub5.report.json` → `boolean {subtract|merge} produced a self-intersecting result.` (raw sentence the UI collapses).

## UX-9-1 — generic collapsed failure, reproduced with the real pointer (P1)

### Dragon: repaired dragon (primary) − Box 1

1. Open `dragon_repaired.fettle` → Objects `(1)` `dragon_repaired` (500,040 tris), `Opened … — 1 object`, `Repair: "dragon_repaired" — watertight`.
2. Add menu → `Box` → `Added Box "Box 1" — 20 × 20 × 20 mm.`; Box 1 selected (primary), total `500,052 tris | 2 objects`. Set Properties `Position X (mm)` 50, `Position Y (mm)` 100, `Position Z (mm)` 50 → status `Moved "Box 1" by (50,0,0) mm — origin (50,0,0) mm.` → `(0,100,0) → (50,100,0)` → `(0,0,40) → origin (50,100,40) mm.` (Box 1 lies inside the dragon bbox 0..102.6 × 0..200 × 0..133; screenshot `r1-dragon-box-placed.png`).
3. Click `dragon_repaired` row (plain) then Ctrl+click `Box 1` row → `Selected 2 objects: "dragon_repaired" (primary), "Box 1". Subtract: "dragon_repaired" − "Box 1".`; Objects amber `primary` tag on dragon row (136,148); Properties `Selected: 2 objects` (`r1-dragon-two-selected.png`).
4. Combine ▸ hover `Subtract`: a11y tooltip label `Subtract the other selected objects from the primary object (dragon_repaired − others).` (`r1-dragon-combine-menu.png` + `-crop`). Click `Subtract`.
5. **Busy (0.55 s):** `Subtracting… 0.9 s` (label ext 464,100,117,16) + enabled **`Cancel operation`** 112×32 at (684,92) (`r1-dragon-subtract-busy.png` + `-crop`; screenshot OCR `Subtracting… 0.6 s`).
6. **Failure at 8.88 s** (`r1-dragon-subtract-error.png` + `-crop`): status-left error pill and viewport error banner both read exactly **`Boolean: the boolean could not produce a valid solid. No output written.`** — a11y status label ext (29,778,432,16), banner label ext (275,132,432,16), `Dismiss` button (852,125,28,30). Pixels: status error dot red at x 8..15, pill fill `(60,42,45)` with light-red text `(255,215,210)`; banner red text `(255,107,90)` 1361 px, fill `(52,34,36)` x 253..889, y 117..162.
7. **Scene unchanged:** Objects still `(2)` — `dragon_repaired` (primary tag 136,148) + `Box 1`; `Selected: 2 objects`; viewport `2 selected · primary: dragon_repaired`; `Repair: 2 of 2 selected objects watertight`; diagnostics `idle | 500,052 tris | 2 objects`. No result object, no operand removed, no dialog.

### Owlbear: repaired owlbear (primary) − Sphere 1 (r4 @ (−52.7,−13.8,12))

1. Open `owl_sphere.fettle` → Objects `(2)` `owlbear_repaired` + `Sphere 1` (`Opened owl_sphere.fettle — 2 objects — Repair: none selected`; `r1-owl-sphere-scene.png`), `1,600,970 tris | 2 objects`.
2. Select owlbear row then Ctrl+click `Sphere 1`; Combine menu hover `Subtract` → tooltip `Subtract the other selected objects from the primary object (owlbear_repaired − others).`; status `Selected 2 objects: "owlbear_repaired" (primary), "Sphere 1". Subtract: "owlbear_repaired" − "Sphere 1".` (`r1-owl-combine-menu.png` + `-crop`).
3. Click `Subtract` → busy seen at **0.181 s**: `Subtracting… 0.7 s` + enabled `Cancel operation` 112×32 (684,92) (`r1-owl-subtract-busy.png` + `-crop`).
4. **Failure at 26.25 s:** identical generic sentence in status pill `(29,778,432,16)` and banner `(275,132,432,16)` (`r1-owl-subtract-error.png` + `-crop`; red pixels 1514, same palette).
5. **Scene unchanged:** Objects `(2)` `owlbear_repaired` (primary tag 142,148) + `Sphere 1`; `Selected: 2 objects`; viewport `2 selected · primary: owlbear_repaired · 24.6 × 22.8 × 22.9 mm`; `Repair: 2 of 2 selected objects watertight`; diagnostics `idle | 1,600,970 tris | 2 objects`. No result object, no dialog.

**Why it is a UX dead end:** the sentence does not say which operand is at fault (the repaired model vs the primitive), whether the operation is unsafe to retry, whether the scene changed (it did not — but the copy does not say so), or that the model was already flagged before the combine (dragon disjoint merge also fails at the CLI: `dragon_merge_far.report.json` → `boolean merge produced a self-intersecting result.`). The user's only recourse is guesswork; the owner stopped here and reported it. Contract: `UX_DELTA.md` §1–§3.

## UX-9-2 — inherited defect rejects honest booleans; no note path (P1, CLI + code; UI sees UX-9-1)

- Baseline CLI probes (coordinator, re-run by tester at `f8c042b`): dragon **every** boolean fails (`dragon_sub`, `dragon_sub2`, `dragon_cyl`, `dragon_merge`, `dragon_merge_far`, `dragon_sub_far`; 6.5–16.2 s) with `boolean {op} produced a self-intersecting result.`; owlbear `owl_sub5` (sphere r4) same, while box/cylinder/flush/merge probes pass (20.7–54.1 s).
- Code: `crates/ops/src/booleans.rs::finish` rejects `inspect.self_intersecting && !cleaned_applied`; the disjoint merge proves the flag is on the repaired input, not newly created. `hollow.rs`/`emboss.rs` already tolerate inherited input intersections; booleans had no inherited-vs-new rule.
- Contract: `UX_DELTA.md` §1 (success line unchanged + separate `Note: the result inherits self-intersections from "{name}".` on CLI/JSON and an amber non-modal note banner in the app; new intersections still fail per §2b).

## UX-9-3 — repair reports clean while the self-intersection check is skipped (P1, JSON + code)

- `dragon_repair.json` (500,037 → 500,040 tris) and `owlbear_repair.json` (1,600,010 tris): `pre.self_intersections_checked=false`, `post.self_intersections_checked=false`, `self_intersections: 0`, while the report/UI says `Repaired … Mesh is watertight.` (dragon result `repaired`, 4 found/4 fixed; warnings thin-wall). No note or UI line mentions that the check was skipped.
- Code: `SELF_INTERSECTION_MAX_TRIS = 50_000` (`crates/geom/src/diagnose.rs:14–15`, `crates/repair/src/topology.rs:133`) — both owner meshes are above it, and `self_intersections=0` is not a measured zero.
- Contract: `UX_DELTA.md` §4 — **Branch A** (indexed check ships, existing `Found n self-intersections (blocking) …` vocabulary, `checked=true`) or **Branch B** (check stays skipped: `Note: self-intersections were not checked for meshes above 50,000 triangles.` appended to the canonical Result sentence, dialog opens even for clean big meshes, JSON `notes[]` code `self_intersections_unchecked`, `self_intersections_checked=false`). Recommended default pending RESEARCH.md: **Branch B** unless an affordable indexed check is proven.

## Passes / existing behaviours confirmed at baseline

- **Combine entry clarity PASS:** tooltip names the primary (`(dragon_repaired − others)` / `(owlbear_repaired − others)`), Objects row `primary` tag, Properties `Selected: 2 objects`, status hint `Selected 2 objects: "A" (primary), "B". Subtract: "A" − "B".`, viewport top `2 selected · primary: {name}`. No new dialog needed; writer: add one user-guide sentence on selection order/primary (§5 of contract).
- **Boolean busy card PASS:** `Subtracting… 0.9 s` (dragon) / `0.7 s` (owlbear) + enabled 112×32 `Cancel operation` at (684,92); card top-centre; no cancelled/scene issue observed (cancel itself not exercised in baseline; existing D-DR-1 checks cover).
- **Error rendering PASS:** red error pill (dot/border over red, light-red text) + viewport error banner with `Dismiss` (28×30 at 852,125); scene preserved on failure; selection preserved.
- **Empty-result copy (CLI control, tester baseline):** `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → empty — nothing remains.` — kept as honest success in contract §3.

## Captures (`docs/phase3-fix9/shots/`)

| File | State |
|---|---|
| `r1-dragon-box-placed.png` | Dragon + `Box 1` placed at origin (50,100,40), Box 1 selected/primary, status `Moved "Box 1" …` |
| `r1-dragon-two-selected.png` | Dragon row + Ctrl-click Box 1: primary tag on dragon, `Selected 2 objects: "dragon_repaired" (primary), "Box 1". Subtract: "dragon_repaired" − "Box 1".` |
| `r1-dragon-combine-menu.png` / `-crop.png` | Combine menu (`Merge`/`Subtract`/`Intersect`) + hover tooltip `Subtract the other selected objects from the primary object (dragon_repaired − others).` |
| `r1-dragon-subtract-busy.png` / `-crop.png` | Busy card `Subtracting… 0.9 s` (OCR 0.6 s) + `Cancel operation` |
| `r1-dragon-subtract-error.png` / `-crop.png` | Red pill + error banner `Boolean: the boolean could not produce a valid solid. No output written.`; Objects (2) unchanged, `500,052 tris` |
| `r1-owl-sphere-scene.png` | `owl_sphere.fettle`: Objects (2) `owlbear_repaired` + `Sphere 1`, `1,600,970 tris` |
| `r1-owl-combine-menu.png` / `-crop.png` | `Selected 2 objects: "owlbear_repaired" (primary), "Sphere 1". …`; Combine tooltip names `owlbear_repaired` |
| `r1-owl-subtract-busy.png` / `-crop.png` | Busy card `Subtracting… 0.7 s` + `Cancel operation` |
| `r1-owl-subtract-error.png` / `-crop.png` | Same generic sentence in red pill + banner; Objects (2) unchanged incl. `Sphere 1`, `1,600,970 tris`, `primary` on owlbear |

**Next:** R2 real-pointer review after DR9-T2 lands — UX-9-1/2/3 closure, checks 77–82 (Branch A or B as shipped), screenshots `r2-*.png`.
