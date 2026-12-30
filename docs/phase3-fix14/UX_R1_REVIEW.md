# Phase 3.8-fix 7 (phase3-fix14) — UX R1 baseline review: owner ship flow at `9cfd001`

**Reviewer:** @ux-designer · **Ticket:** R14-T4 · **Baseline code:** `9cfd001` (fix13 code `919e0e3`; docs HEAD `94fddd6`) · **Contract:** [`UX_DELTA.md`](UX_DELTA.md) · **Binaries:** `fettle` sha256 `dfe213fbd9dee2575b5c02210335e5fdffd90605ab431881ac8dbe192aad3eba`, `fettle-app` sha256 `65e9708d7ac0fa69b6be6b390049919bb0436a45be66fd8be0b29b529dc60e53` (mtime 2026-12-30 08:08, rebuilt at the pin) · **Owner file:** `owner/DnD_-_Ship_2.stl` 1,245,984 B sha256 `8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670`, working copies only in scratch (`ux/working.stl`); never committed · **Evidence:** real pointer on `:20` (File ▸ Import… → native picker → units dialog → `Repair now` banner → dialog → `Try deep repair (slower)`) + AccessKit→AT-SPI extents + OCR (deu) + CLI `--json` + pixel probes; no vision call.

## Verdict

**FAIL at `9cfd001`** against the owner report / D-F14-3/4. Deep repair runs **1 round in ~0.8 s** and then re-renders a dialog **pixel-identical** to the normal report (only the still-hovered deep button differs) — no stop reason, no round count, no "no further progress" sentence, no JSON `deep.stopped`; the owner's "deep repair stops … and then reports that no further errors were fixed" matches exactly what is painted. The 12-bowtie split also makes the mesh worse: 29 → **57** pairs (CLI) / **58** (app) while printing `Fixed: separated 12 bowtie vertices …`. Normal-report layout hygiene passes; the honest Branch A lines and deep offer are present.

| ID | Sev | Expected | Actual at `9cfd001` | Status |
|---|---|---|---|---|
| **UX-14-1** | P1 | Deep repair that stops without progress on blocking self-intersections says so (D-F14-3): stop sentence with rounds + residual, JSON `deep.stopped`, CLI == dialog == status, never `Repaired` | Deep click → busy `Deep repairing… 1/5 rounds · 0.6 s` (~0.8 s) → dialog identical to normal (same Found 29 / Could not fix / Fixed 12 bowties / Result), no stop sentence/round count/reason; CLI `deep: {rounds:1, watertight:true, elapsed_s:0.788}`, no `stopped` | **OPEN** |
| **UX-14-2** | P1 | Bowtie split never adds pairs (D-F14-4): keep 29 or fewer; if some vertices left unsplit, honest `Could not fix` mixed copy and `Fixed:` only for what was split | Report `Found 29 self-intersections…` / `Could not fix: 29 found, 57 remain after repair (blocking)…` (CLI) or `58 remain` (app) while `Found 12 non-manifold vertices…` + `Fixed: separated 12 bowtie vertices…`; split adds 28/29 pairs | **OPEN** |
| **UX-14-3** | P3 (observation) | Same report sentence source; app vs CLI numeric parity on the same file | App dialog says `29 found, 58 remain`; CLI on the same `working.stl` says `29 found, 57 remain`; Result/other copy identical. Likely placed world-transform float rounding (unverified); confirm at R2 or document | **OPEN observation** |

## Baseline — CLI (`fettle repair ux/working.stl [--deep] --json`)

| | normal | deep (`--deep`) |
|---|---|---|
| exit / wall time | **1** / 0.927 s | **1** / 1.248 s (`deep.elapsed_s` 0.788) |
| verdict / status | `partially_repaired` | `partially_repaired` |
| pairs `pre → post` | **29 → 57** | **29 → 57** |
| non-manifold vertices | 12 → 0 (action `split_bowtie_vertices` 12) | 12 → 0 (same) |
| thin walls / disconnected | 362 (0.01 mm) / 3 unchanged | same |
| issues | `self_intersections blocking unfixed 57` (`detail {found_pairs:29, intersecting_pairs:57}`), `nonmanifold_vertices blocking fixed 12`, warnings disconnected 3 + thin_walls 362 | identical |
| `deep` object | — | `{rounds:1, watertight:true, elapsed_s:0.788}` — **no `stopped`** |
| notes/warnings | `[]` | `[]` |
| `Result:` | `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` | identical line |

Stdout item lines (both runs identical): `Found 29 self-intersections (blocking) — faces pass through each other.` · `Could not fix: 29 found, 57 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` · `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` · `Fixed: separated 12 bowtie vertices into independent surface fans (small inward offset so the split survives STL export).` · `Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.` · `Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.` · `Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` · Result line above.

## Baseline — app real pointer `:20` (`fettle-app`, 1280×800 then 960×600)

**Flow observed:** blank app → `File ▸ Import…` → native picker (Ctrl+L path `…/ux/working.stl`) → `Import STL — units` dialog → `Import` → scene imported (`working`, 24,918 tris) with status `Imported "working" — 24,918 tris (stl). Not watertight (run repair).`, viewport banner `Not watertight — repair it now?` with `Repair now` (447,77,83,30) / `Skip`, Properties `Repair: "working" — 1 issue remaining (self-intersection)` → clicked **`Repair now`** → normal repair → report dialog appeared in 1.15 s.

- **Normal dialog** (`r1-normal-dialog-1280.png`): `Repair report — "working"`, modal border (359,151)–(920,648) = **562×498** (border-run probe; a naïve border-column scan overcounts to 640, corrected by mid-row border runs at x 359/920 and button right gap 16). Labels (a11y extents, all inside the 528 px body, no clipping):
  - `Before: 24,918 tris, not watertight, volume 690,938.5 mm³` (376,217,351,16)
  - `After: 24,918 tris, watertight, volume 690,938.5 mm³` (376,239,317,16)
  - `Found 29 self-intersections (blocking) — faces pass through each other.` (376,273,427,16)
  - `Could not fix: 29 found, 58 remain after repair (blocking) — intersecting triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the overlapping faces in a modelling tool or run deep repair.` (376,295,**527×48** = 3 lines)
  - `Found 12 non-manifold vertices (blocking) — two surface sheets touch at one vertex (bowtie).` (376,349,508,32)
  - `Fixed: separated 12 bowtie vertices into independent surface fans (small inward offset so the split survives STL export).` (376,387,520,32)
  - `Found 3 disconnected pieces (warning) — separate shells in one file; may be intentional.` (376,425,525,16) · `Left unchanged: 3 disconnected pieces (warning) — removing them could delete intended parts.` (376,447,485,32)
  - `Found 362 thin-wall areas (warning) — thinnest wall 0.01 mm, below the 0.80 mm threshold; the print may be fragile or fail.` (376,485,492,32)
  - `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (376,535,**521×32** = 2 lines)
  - Footer: **`Try deep repair (slower)` (652,601,155×32)** + **`Close` (816,601,88×32)**, enabled, inside modal, bottom gap **15**, right gap **16**, both painted 32/32; no unchecked note. Status bar (bottom) `Result: Partially repaired — 2 found, 1 fixed, 1 remaining (self-intersections). Mesh is watertight but not cleanly printable. Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` (22,778,725,16).
- **960×600** (`r1-normal-dialog-960.png`): modal (199,51)–(760,548) = **562×498** (unchanged; under 576 cap, **no dialog scrollbar needed**); buttons `Try deep repair (slower)` (492,501,155×32) / `Close` (656,501,88×32), inside, gap 15. No clipping/overflow; fix11 chrome passes on the tall Blocking copy.
- **Deep click** (`r1-deep-busy-1280.png`, `r1-deep-busy-2-1280.png`): busy card label **`Deep repairing… 1/5 rounds · 0.3 s`** (second frame `… 1/5 rounds · 0.6 s`) + `Cancel operation` (684,92,112×32). Dialog returned **0.63 s** later.
- **After deep** (`r1-deep-after-1280.png`): a11y label list and rects **identical** to the normal dialog (Before not watertight / After watertight / Found 29 / Could not fix 29 found, 58 remain / Found 12 NM vertices / Fixed: separated 12 bowtie vertices / 3 disconnected / 362 thin-wall / same Result); pixel diff inside the modal = 4,648 px **all inside the hovered `Try deep repair (slower)` button rect (652,601)–(807,632)** — nothing else changed. Dialog still offers `Try deep repair (slower)` + `Close`; no stop sentence, no rounds-elapsed text, no explanation of why deep finished. Status after Close (`r1-status-after-close-1280.png`) unchanged `Result: Partially repaired — …`.
- **Owner complaint mapping:** the owner's "normal repair gets one item fixed, but deep repair stops after a few seconds and then reports that no further errors were fixed" = the dialog after `Try deep repair (slower)` being the exact same 12-bowtie-fixed / 29-found-58-remain report with no statement that deep stopped without progress. (There is no literal "no further errors were fixed" string; it is what the unchanged report communicates.) Scene mesh is unchanged after a partial repair (existing `if ok` rule), so deep re-runs from the raw object and prints the same `Found 29`/`Fixed 12` items again — reinforcing the "nothing changed" impression.
- **Honesty audit:** the normal dialog correctly says `Partially repaired`, `not cleanly printable`, `Found 29…`, `Could not fix: 29 found, 58 remain…` and offers deep; it does not claim `Repaired`/`Already clean`. The misleading parts are (a) deep's silent 1-round stop with no reason (UX-14-1) and (b) `Fixed: separated 12 bowtie vertices…` beside a pair count that rose 29→57/58, i.e. the "fix" created 28/29 new blocking pairs (UX-14-2). `After: watertight` is the existing strict-topology wording and stays paired with `but not cleanly printable` in Result.

## Contract summary (exact strings in `UX_DELTA.md`)

- **Deep-stop note (no_progress + blocking residual):** `Note: deep repair stopped after 2 rounds — no further progress: 29 self-intersections (blocking) remain.` appended as the final `Note:` clause of the canonical `Result:` sentence (CLI stdout == dialog `Result:` == status), plus JSON `deep.stopped:"no_progress"`, `deep.rounds:2`, `notes[] {code:"deep_repair_no_progress", level:"info", message:<exact>}`; never for `clean` (no extra sentence); `round_budget`/`time_budget` unchanged (existing time-budget warning stays); `deep.watertight` documented as strict topology only.
- **Bowtie mixed copy:** `Could not fix: {pre} non-manifold vertices (blocking) — separated {split} of {pre}; {post} still {has|have} touching fans after export. Still the exported mesh is not watertight. Try: inspect the remaining bowtie vertices and re-run repair.` (all-split and none-split strings unchanged; `Fixed:` only when post 0; action count = actually split).
- **Checks 96–98** added to `docs/phase3/ux.md` §16 (96 normal ship dialog honest + post ≤ 29 + deep offer; 97 deep stop sentence/JSON/status/busy; 98 clean control no stop note). **81/82/94/95 unchanged** (fix13 authoritative).

## Captures (`docs/phase3-fix14/shots/`)

| File | State |
|---|---|
| `r1-import-units-1280.png` | `Import STL — units` dialog from the real File ▸ Import… flow (ship) |
| `r1-imported-1280.png` | Imported `working` (24,918 tris) with non-watertight status + `Not watertight — repair it now?` banner (`Repair now` / `Skip`) |
| `r1-normal-dialog-1280.png` | `Repair report — "working"`, 562×498: Found 29 / Could not fix 29 found, 58 remain / 12 NM vertices / Fixed 12 bowties / 362 thin walls / Partially repaired + deep offer |
| `r1-normal-dialog-crop.png`, `r1-normal-dialog-footer-crop.png` | Dialog crop + footer crop (`Try deep repair (slower)` + `Close` inside, gap 15) |
| `r1-normal-dialog-960.png` | Same dialog at 960×600 (562×498, buttons inside, no scrollbar) |
| `r1-deep-busy-1280.png`, `r1-deep-busy-2-1280.png` | Busy card `Deep repairing… 1/5 rounds · 0.3/0.6 s` + `Cancel operation` |
| `r1-deep-after-1280.png` | Dialog after deep: identical to normal (pixel-diff only on hovered deep button) — no stop explanation |
| `r1-status-after-close-1280.png` | Status bar after Close: same `Result: Partially repaired — … not cleanly printable. Warning: thin walls …` |

**Next — R2 real-pointer review at the fix pin:** checks 96–98 on `:20` with the owner ship + synthetic fixtures — normal ship dialog with `{post} ≤ 29` pairs, honest bowtie `Fixed:`/mixed `Could not fix:` copy, deep stop sentence `Note: deep repair stopped after 2 rounds — no further progress: {n} self-intersections (blocking) remain.` in dialog `Result:` + status + CLI + JSON `deep.stopped`/`notes[]`, busy card rounds, clean control no stop note, dialog chrome/footer/wrap at 1280×800 and 960×600; CLI/app number parity or documented difference; `r2-*.png`, `UX_R2_REVIEW.md`, §16 R2 status.
