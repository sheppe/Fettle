# Phase 3.8-fix 2 (phase3-fix9) — Independent verification (DR9-T4)

**Owner:** @application-tester · **Ticket:** DR9-T4 · **Round:** R1 baseline + acceptance harness; post-fix run after DR9-T2 lands.
**Owner report (2026-12-26):** "After repairing models, adding primitives and doing Combine ▸ Subtract (main model primary, primitive not) the app always shows `Boolean: the boolean could not produce a valid solid. No output written.`" — dragon head and owlbear.
**Owner files (scratch copies, never committed):** `/home/sheppe/.hermes/cache/scratch/fettle-bool/dragon_repaired.stl` (500,040 tris, sha256 `b972c440…e3d0`), `owlbear_repaired.stl` (1,600,010 tris, `b4a92c1e…5baf`); originals `dragon_head_1.stl` (`16f71859…`), `Owlbear_Cub_01_32mm.stl` (`36a599da…`).
**Related:** [`PLAN.md`](PLAN.md) · [`TEAM_LOG.md`](TEAM_LOG.md) · `docs/phase3-fix9/RESEARCH.md` · `docs/phase3-fix9/UX_DELTA.md` · `docs/phase3-fix8/VERIFICATION.md`

---

## 0. Deliverables and evidence map

| Artefact | Path | Status |
|---|---|---|
| Baseline build pin + release binaries (CLI + app) | `tools/verify/results/phase3-fix9/baseline/` | DONE (§2.1: `fettle` `8af571e0…`, `fettle-app` `e81d201b…`, baseline-src `d60502e7…`/`9ff7164c…`) |
| Baseline CLI probes (12 coordinator probes + 3 controls) + in-repo runner | `tools/verify/phase3_fix9_probes.py`, `tools/verify/results/phase3-fix9/baseline/cli_probes/` | DONE (§2.2: 15 probes; 6 fail at baseline on the self-intersection rejection) |
| Baseline UI capture on `:20` (dragon + Box → Combine ▸ Subtract → generic error) | `tools/verify/results/phase3-fix9/baseline/ui/` | DONE (§2.3: red pill + banner `Boolean: the boolean could not produce a valid solid. No output written.`; scene unchanged) |
| Harness inventory + new `ui_fix15_*` cases (baseline negative proof) | `tools/verify/ui_harness/src/fix15.rs`, `tools/verify/results/phase3-fix9/baseline/harness_new/` | DONE (§2.4: 74 cases; dragon 6/11, owl 6/11, error-copy 3/6 fail; sync-small 7/7 pass) |
| Baseline corpus boolean sample (20 files) + prior baseline | `tools/verify/results/phase3-fix9/baseline/corpus_boolean.json` | DONE (20/20 boolean ok, 20/20 strict with parity-aware `check_mesh`; 2 outputs have a legitimate nested cavity `cavity_shells=1` per D-F9-15) |
| Gate `tools/verify/phase3_fix9_gate.py` + negative self-test | `tools/verify/results/phase3-fix9/baseline/gate_negative_selftest.json` | DONE (§2.5: gate FAIL at baseline on all five reported-bug check groups) |
| Post-fix verification (probes, UI, harness, corpus boolean sample, regression, prior gates) | `tools/verify/results/phase3-fix9/after/` + §4 of this file | DONE — code `3284083`; gate **PASS 8/8**; harness **74/74, 527/527**; probes 15/15; fix8 gate **PASS 6/6**; fix7 gate **PASS 7/7** |

---

## 1. Acceptance plan (derived from PLAN DoD + D-F9-1..5, not the implementer diff)

Baseline pin: **`f8c042b`** (HEAD `47379cb` at capture: docs only; `git diff --stat f8c042b..HEAD -- crates` empty).

| ID | Case | Driver | PASS threshold (exact) | Rule |
|---|---|---|---|---|
| **V-F9-1** | Dragon boolean probes (subtract box 30/15, cylinder r5, merge box 15, disjoint merge/sub box 10 far, intersect box 30) | `fettle run` script via `phase3_fix9_probes.py` | exit 0; boolean command `status=ok`, result object created (non-empty); output STL strict via `check_mesh.py`; kernel valid via CLI/report or harness `fettle_kernel::inspect`; result line honest about self-intersection (clean, or explicit inherited note per D-F9-1) | DoD #1, D-F9-1/5 |
| **V-F9-2** | Owlbear boolean probes (regression: box 10/20, cylinder r4, box flush z=0, merge box 10; new: sphere r4 @ (−52.7,−13.8,12) subtract, intersect box 10) | same | exit 0; object created; strict + kernel valid; sphere case succeeds; D-F9-1 inherited note present when the result still carries inherited intersections (RESEARCH: owlbear input has 1,055 pairs) | DoD #1, D-F9-5, D-F9-11 |
| **V-F9-3** | Empty result is honest, not an error | `dragon_sub_noop` (box covers model) | boolean `status=ok`, `empty=true`, line `… → empty — nothing remains.` (no generic error); scene objects removed | DoD #2, UX copy |
| **V-F9-4** | Specific error copy in UI + CLI + JSON (`D-F9-2`) | harness `ui_fix15_boolean_error_copy`, CLI probes | operand-not-closed names the operand and is not the collapsed generic sentence; result-would-self-intersect has its own distinct sentence; generic sentence gone for these causes | D-F9-2 |
| **V-F9-5** | UI dragon subtract (real widgets, async >20k) | harness `ui_fix15_boolean_dragon_subtract` | result object exists, tri/volume changed, status is Boolean success line (not generic error), `status_error=false`, scene mesh strict + kernel `validate`/`inspect` honest, result matches CLI probe semantics; fails at baseline | DoD #1/2, D-F9-1, D-F9-5 |
| **V-F9-6** | UI owlbear sphere subtract (real widgets, async) | harness `ui_fix15_boolean_owlbear_sphere` | result object exists, strict + kernel valid, honest inherited-note banner when the result carries inherited intersections (D-F9-1), not generic error; fails at baseline | DoD #1, D-F9-5 |
| **V-F9-7** | Sync small boolean + copy rules | harness `ui_fix15_boolean_sync_small` | small clean meshes subtract synchronously; sync error path uses the same specific sentence | D-F9-2 |
| **V-F9-8** | Repair honesty for unchecked self-intersections (`D-F9-4`) | CLI repair report + UI repair report | per RESEARCH/ruling (D-F9-7/D-F9-11..13): Branch A — >50k check runs (`post.self_intersections_checked=true`, residual blocking, never Repaired with residue) OR Branch B — exact disclosure sentence `Note: self-intersections were not checked for meshes above 50,000 triangles.` (CLI Result, dialog Result, JSON notes code `self_intersections_unchecked`) | D-F9-4, D-F9-7 |
| **V-F9-13** | `fettle combine` CLI inherits the same policy (D-F9-10) | gate `combine_cli` step | dragon + box merge: exit 0, strict + kernel valid output; `notes[]` carries `code: inherited_self_intersections` + exact sentence when output still self-intersects (baseline: notes `[]` while output carries inherited pairs) | D-F9-10 |
| **V-F9-9** | No regression | `phase3_fix9_gate.py` + `phase3_fix8_gate.py` + `phase3_fix7_gate.py`, corpus boolean sample | fix8/fix7 gates PASS; repair numbers for dragon/owlbear unchanged (dragon 500,040/repaired/3.21 s, owlbear partial 7/6/1 + deep repaired 1,600,010); corpus boolean sample: no new failures/timeouts vs baseline; harness 0 skipped | DoD #4 |
| **V-F9-10** | Negative self-test | baseline release CLI + baseline-src harness build | gate fails at baseline on exactly the owner-reported checks (dragon self-intersection rejections + owl_sub5 + generic copy) | "A passing harness is only evidence if it fails at baseline" |
| **V-F9-11** | Gates/checks | fmt, clippy `-D warnings`, `cargo test --workspace` (≥273), SPDX 96/0, layers, docs 27/27, static audit, harness | all exit 0 / PASS | DoD #4 |
| **V-F9-12** | General fix / no special-casing (`D-F9-3`) | hostile scan of `crates/` diff | no filename/owner-model/hash special-casing in changed code | D-F9-3 |

---

## 2. Baseline at `f8c042b`

### 2.1 Baseline build pin

`f8c042b78ddb565bb86f4d3f389a93062f4aa7d1` (capture HEAD `47379cb`; `git diff --stat f8c042b..47379cb -- crates` empty). Release rebuilt 2026-12-26 11:56 from the clean tree (`cargo build --release -p fettle-cli -p fettle-app`), pinned copies in scratch `tester/pin/`; a separate clean `git archive f8c042b` tree (`tester/baseline-src`) is built for the harness negative self-test.

| Binary | sha256 |
|---|---|
| `target/release/fettle` (= `tester/pin/fettle-baseline-f8c042b`) | `8af571e0bf9114bbb5c1743233d03fc4bb3ff043ea9d9b64eac08ef85a4895e0` |
| `target/release/fettle-app` (= `tester/pin/fettle-app-baseline-f8c042b`) | `e81d201b116f0fc3eb8dabed07873bc1a0a45361099482f119fc3fea33f0d252` |
| `baseline-src` release CLI (clean `git archive f8c042b` tree, build 4m39s, exit 0) | `d60502e7f6f59810cd05f62371159594f60fb150456d469f41c77776491a16ca` |
| `baseline-src` release app | `9ff7164c60b0a936f0e3c58a27aa49a700bc39bad42974a332611b2ef399f01e` |

Release builds are not byte-reproducible across trees (debug-info paths); behavior was cross-checked: the probe matrix was run with the main-tree pin `8af571e0…` and the baseline-src CLI is reserved for the harness negative self-test.

### 2.2 Baseline CLI probes (`phase3_fix9_probes.py` — runner committed; probes regenerated from templates; `baseline/cli_probes/summary.json`)

Command: `python3 tools/verify/phase3_fix9_probes.py --fettle-bin <tester/pin/fettle-baseline-f8c042b> --out tools/verify/results/phase3-fix9/baseline/cli_probes --outputs-dir <scratch>/tester/probe_outputs/baseline` (run 11:58:00→12:05:34, host load ~6 during the baseline-src build, so wall times are inflated vs the coordinator's quiet-host 4.2–4.7 s / 12.8–24.7 s).

| Probe | Op | Expect | Baseline exit | Wall s | Boolean status | Result / output |
|---|---|---|---|---|---|---|
| `dragon_sub` | subtract Box 30³ @ (50,100,50) | success | **1** | 8.718 | error | `boolean subtract produced a self-intersecting result.` — no output |
| `dragon_sub2` | subtract Box 15³ @ (40,90,40) | success | **1** | 7.130 | error | `boolean subtract produced a self-intersecting result.` |
| `dragon_cyl` | subtract Cylinder r5 h30 @ (50,100,20) | success | **1** | 6.570 | error | `boolean subtract produced a self-intersecting result.` |
| `dragon_merge` | merge Box 15³ @ (40,90,40) | success | **1** | 6.703 | error | `boolean merge produced a self-intersecting result.` |
| `dragon_merge_far` | merge Box 10³ @ (400,400,0) (disjoint) | success | **1** | 7.457 | error | `boolean merge produced a self-intersecting result.` |
| `dragon_sub_far` | subtract Box 10³ @ (400,400,0) (disjoint) | success | **1** | 16.213 | error | `boolean subtract produced a self-intersecting result.` |
| `owl_sub` | subtract Box 10³ @ (−52.7,−13.8,5) | success | 0 | 54.108 | ok | 1,570,992 tris, strict, sha `71d995ba84…` |
| `owl_sub2` | subtract Box 20³ @ (−52.7,−13.8,5) | success | 0 | 27.256 | ok | 675,358 tris, strict |
| `owl_sub3` | subtract Cylinder r4 h20 @ (−52.7,−13.8,2) | success | 0 | 23.066 | ok | 1,525,270 tris, strict |
| `owl_sub4` | subtract Box 10³ @ (−52.7,−13.8,0) | success | 0 | 20.745 | ok | 1,504,840 tris, strict |
| `owl_sub5` | subtract Sphere r4 @ (−52.7,−13.8,12) | success | **1** | 14.838 | error | `boolean subtract produced a self-intersecting result.` |
| `owl_merge` | merge Box 10³ @ (−52.7,−13.8,5) | success | 0 | 22.117 | ok | 1,570,984 tris, strict |
| `dragon_sub_noop` (control) | subtract Box 150×250×150 @ (50,100,−10) | empty | 1 | 5.247 | **ok**, `empty=true` | `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → empty — nothing remains.`; export then fails `nothing to export` (expected; boolean itself is ok) |
| `dragon_intersect` (DoD #1 extra) | intersect Box 30³ @ (50,100,50) | success | 0 | 5.195 | ok | 17,842 tris, strict (the box region does not contain the dragon's intersecting area) |
| `owl_intersect` (DoD #1 extra) | intersect Box 10³ @ (−52.7,−13.8,5) | success | 0 | 19.658 | ok | 46,826 tris, strict |

Baseline reproduces the coordinator table exactly (all dragon subtract/merge probes + `owl_sub5` fail with the self-intersection rejection; owlbear box/cyl/flush/merge succeed; app collapse at `crates/app/src/lib.rs:2137–2145`). 6/15 probes fail at baseline; 9/15 success (incl. controls); `dragon_sub_noop` is the honest empty-result control.

### 2.3 Baseline UI capture on `:20` (real pointer; evidence `baseline/ui/`)

Method: `. /home/sheppe/.hermes/cache/scratch/fettle-bool/desk.sh` → `DISPLAY=:20`, 1440×900; baseline app (sha `e81d201b…`) launched with `--open <scratch>/tester/ui/projects/dragon_repaired.fettle` — a `.fettle` wrapper made from `dragon_repaired.stl` via `fettle run` `import` + `save` (this build's `--open` rejects a raw STL: `Cannot open …: the project file is corrupt or truncated (invalid scene data)`; the wrapper is what UX also used). Real pointer via `xdotool`, screenshots `import -window root`, text via tesseract (`-l deu`) OCR + pixel probes; exact coordinates and flow in `baseline/ui/README.md`.

Repeatable flow: `+ Add ▾` (screen 720,118) → `Add Box` (775,170) → Properties ▸ Transform ▸ Position value fields (1070,462 / 1160,462 / 1248,462) set X=50, Y=100, Z=50 → click the `dragon_repaired` row in Objects (75,226) then Ctrl+click the `Box 2` row (55,259) → `Combine` (148,84) → `Subtract` (158,140).

Observed at `f8c042b`:
- Busy ~1.2 s after click: `Subtracting... 1.2 s` (`08_subtract_busy.png`).
- Selection before the click: `Selected 2 objects: "dragon_repaired" (primary), "Box 2". Subtract: "dragon_repaired" − "Box 2".` (`06_two_selected.png`).
- Final state (`09_result_error.png`, `ocr.txt`): status error pill with red dot RGB (255,107,90) **and** the viewport error banner (red text RGB (255,107,90) = `0xff6b5a`, bbox x 258..987, y 187..234) both read **`Boolean: the boolean could not produce a valid solid. No output written.`** — the owner's exact sentence.
- Scene unchanged: Objects list still `dragon_repaired` + `Box 2`, 2 objects / 500,052 tris; selection unchanged; no result object created.

### 2.4 Harness inventory at baseline

- Tester harness now has **74 cases** (`baseline/harness_new/cases_list.txt`: the 70 phase3-fix8 cases + 4 new `ui_fix15_*`). Baseline-src harness build (clean `f8c042b` crates + tester harness sources incl. `fix15.rs` + `fettle-kernel` dep): **exit 0**, sha256 `1f2b960d180b78658678012ca2831ec3b49e8a3a8f3b3d8dddeec34e7d5186cb`.
- New cases against baseline crates (`baseline/harness_new/cases/*.json`) — the baseline negative proof:
  - `ui_fix15_boolean_dragon_subtract` **6/11 FAIL**: passes fixture/import/box/selection/async/timing; fails `f15_dragon_result_object_changed`, `f15_dragon_result_line_success`, `f15_dragon_result_strict_check_mesh`, `f15_dragon_kernel_valid`, `f15_dragon_self_intersection_honest`. Observed status `Boolean: the boolean could not produce a valid solid. No output written.`, `status_error=true`, scene unchanged (500,040 tris, vol 352,046.595, Box 1 still present), async bus required, repair wall 4.12 s.
  - `ui_fix15_boolean_owlbear_sphere` **6/11 FAIL**: fails `f15_owl_result_object_changed`, `f15_owl_result_line_success`, `f15_owl_result_strict_check_mesh`, `f15_owl_kernel_valid`, `f15_owl_self_intersection_honest`; same generic sentence, `status_error=true`, scene unchanged (1,600,010 tris, vol 4,378.051), wall 14.97 s.
  - `ui_fix15_boolean_error_copy` **3/6 FAIL**: the three operand-not-closed checks fail (collapsed generic sentence; no operand name, no `closed solid` sentence); the two empty-result checks pass at baseline.
  - `ui_fix15_boolean_sync_small` **7/7 PASS** at baseline (small sync Subtract works: `"Box 1" − "Box 2" → "Box 1" (1 object, 12 tris)`, volume 2,000 mm³; regression guard).
- Full 74-case baseline harness run (`baseline/harness/summary.json`, baseline-src harness against baseline-src CLI/app, `corpus/` symlinked because `git archive` excludes it): **71/74 cases, 514/527 checks, 0 skipped**; the only 3 failing cases are the new negative proofs (`ui_fix15_boolean_dragon_subtract` 6/11, `ui_fix15_boolean_owlbear_sphere` 6/11, `ui_fix15_boolean_error_copy` 3/6); all 70 prior phase3-fix8 cases pass (`ui_fix13_cancel_repair` 23/23, 136.18 s; `ui_fix14_dragon_repair` 6/6, 17.11 s; `ui_fix15_boolean_sync_small` 7/7).

### 2.5 Negative self-test — the gate fails on the reported bug (`baseline/gate_negative_selftest/gate.json`)

Command: `python3 tools/verify/phase3_fix9_gate.py --out tools/verify/results/phase3-fix9/baseline/gate_negative_selftest --fettle-bin <tester/pin/fettle-baseline-f8c042b> --app-bin <tester/pin/fettle-app-baseline-f8c042b> --harness-bin <baseline-src harness> --only probes --only kernel_validate --only combine_cli --only error_copy_cli --only repair_honesty` → **GATE FAIL (exit 1)**, every included step failing exactly on the owner-reported behaviour:

| Step | Result | Failing checks at baseline |
|---|---|---|
| `probes` | FAIL (329.91 s) | `coordinator_12_all_success` — 7/12 fail: `dragon_sub`, `dragon_sub2`, `dragon_cyl`, `dragon_merge`, `dragon_merge_far`, `dragon_sub_far`, `owl_sub5` (self-intersection rejection); intersect controls + empty control pass |
| `kernel_validate` (`mesh_inspect` helper) | FAIL (21.72 s) | `all_outputs_kernel_valid` (no output for the 7 failed probes) and `self_intersection_notes_honest`: every successful owlbear output carries `kernel_self_intersecting=true` (owl_sub 5/5 + owl_intersect) with **no** inherited note; `dragon_intersect` is clean/honest |
| `combine_cli` | FAIL (5.4 s) | `inherited_note_honest` — `fettle combine dragon box --op merge` exits 0, writes a strict/kernel-valid output that is `self_intersecting=true` with `notes: []` |
| `error_copy_cli` | FAIL (0.0 s) | `exact_sentence`, `json_error_result_matches`, `json_reason_code` — baseline stderr is `error: command 3 (boolean): "quad_sheet" is not a closed solid (run repair first).`; no UX sentence, no `reason` |
| `repair_honesty` | FAIL (11.74 s) | `honest_self_intersection_status` — dragon `verdict=repaired` / owlbear `partially_repaired`, both `self_intersections_checked=false`, no disclosure sentence/note (branch `silent`) |

The gate therefore detects the reported baseline bug (both owner models) and the honesty/copy gaps; the same gate must PASS at the fix pin.

---

## 3. Harness work (acceptance cases)

Tester-owned files: `tools/verify/ui_harness/src/fix15.rs` (new), registered in `scenarios.rs` (`CASES` + dispatch) and `lib.rs` (`pub mod fix15`); `tools/verify/ui_harness/Cargo.toml` adds `fettle-kernel` (for `validate`/`inspect` on the result mesh). Gate/runner/files: `tools/verify/phase3_fix9_probes.py`, `tools/verify/phase3_fix9_corpus_boolean.py`, `tools/verify/phase3_fix9_gate.py`.

- **`ui_fix15_boolean_dragon_subtract`** (11 checks, async >20k): `f15_dragon_fixture_present` (scratch `dragon_repaired.stl` pinned `b972c440…`, 25,002,084 B; missing/mismatch fails the check, the remaining checks are recorded failed — never a silent skip), import through the real Import dialog (500,040 tris), `Add Box` placed via Properties Position fields at (50,100,50), select dragon then Ctrl+click Box 1 (primary first), `Combine ▸ Subtract`, async busy seen, result object exists (1 object, kind `boolean`, Box gone, tris changed, volume decreased, strict), **exact** success line `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, N tris).` and `!status_error`, saved-scene independent `check_mesh.py` strict, `fettle_kernel::validate` + `inspect` ok, self-intersection honesty (if `inspect.self_intersecting` the UI must show the exact `Note: the result inherits self-intersections from "dragon_repaired".` label; if clean, no note label), wall sanity ≤ 45 s (target 10 s).
- **`ui_fix15_boolean_owlbear_sphere`** (11 checks, async): scratch `owlbear_repaired.stl` pinned `b4a92c1e…`, 80,000,584 B; `Add Sphere` (default r5) scaled 0.8 on X/Y/Z → r4 and positioned (−52.7,−13.8,12) via Properties (asserted by world bbox center/size 8 mm), owlbear primary + Sphere 1, Subtract, exact success line, strict + kernel valid, **honest self-intersection status** (`f15_owl_self_intersection_honest`: if `inspect.self_intersecting` the exact `Note: the result inherits self-intersections from "owlbear_repaired".` label must be visible; if clean, no note), wall sanity ≤ 90 s (target 30 s). (Research refuted the brief's "clean input" premise: the repaired owlbear carries 1,055 inherited pairs, so the contract result is success + inherited note.)
- **`ui_fix15_boolean_error_copy`** (6 checks): (a) generated open quad sheet `f15_open_sheet.stl` + Box, Subtract (sync) → `status_error=true`, status equals the UX §2(a) exact sentence `"f15_open_sheet" is not a closed solid — repair it before subtracting.` (not the collapsed generic sentence, names the operand, scene + digest unchanged, no dialog); (b) two default boxes where Box 2 (scaled ×2) covers Box 1 → Subtract → `Boolean: Subtract (2 operands) — "Box 1" − "Box 2" → empty — nothing remains.`, `status_error=false`, zero objects remain (honest non-error empty result). The result-would-self-intersect mapping has no synthetic fixture (see §4 note; verified by unit test/code inspection in R2).
- **`ui_fix15_boolean_sync_small`** (7 checks): two default boxes (Box 2 at (5,0,10)) → sync Subtract (no busy), exact success line `… → "Box 1" (1 object, 12 tris).`, object kind `boolean`, volume 2,000 ± 1 mm³, strict + kernel valid; regression guard (passes at baseline).

Fixtures are scratch owner copies pinned by sha (never committed) or small deterministic meshes generated in the case dir. Full harness expectation after the fix: **74/74 cases, 527/527 checks, 0 skipped**.

---

## 4. Post-fix verification (DR9-T2 — code pin `3284083`)

**Pin:** code = `32840839adde51c37af6f47f06c0f324fe4302f7` — `fix(repair): honest inherited-intersection boolean policy and repair disclosure (DR9-T2)`, 14 files, +1327/−133 (`crates/ops/{booleans,cut,lib}.rs`, `crates/repair/{lib,deep}.rs`, `crates/scene/{engine,script}.rs`, `crates/cli/main.rs`, `crates/app/lib.rs`, tests `ops/tests/boolean_policy.rs`, `scene/tests/boolean_policy.rs`, `repair/tests/repair_integrity.rs`, `cli/tests/pipeline.rs`). HEAD at the final gate run = `e16cf8f` (tester test commits only; `git diff 3284083..e16cf8f -- crates` empty). Hostile scan of every added `crates/` line for `dragon|owlbear|16f71859|b972c440|b4a92c1e|500037|499822|sha256` → **0 hits** (general fix, D-F9-3).
**Binaries at `3284083`** (`after/logs/build.log`, `after/logs/binaries.sha256`): `target/release/fettle` sha256 `4dcdd7e0e878ee28d81563aeff64f306d3dc9152e6b51aa116101125911e9c31`; `fettle-app` `380fa5866475ad5e69106a7bb7314037a24071471882b8515e5f7ce1c6cd33d1`; `fettle-ui-harness` `48981d59c748c0a21cc57c7e8d80f8e7286398a18bce73bfcc8d55aabb863407` (rebuilt once after the T-4 fix14 assertion update); `mesh_inspect` `59108bbe1f233cad188bdfae26ee756e67b2003c7f410b5ebd86b24d8cc62ae6`.

### 4.1 `phase3_fix9_gate.py --out tools/verify/results/phase3-fix9/after` — **GATE PASS 8/8** (`after/gate.json`, `after/logs/gate_run.log`, 13:54:04→14:12:04)

| Step | Result | Measured |
|---|---|---|
| `probes` | PASS (513.09 s) | all 12 coordinator probes + `dragon_intersect` + `owl_intersect` succeed (exit 0, boolean ok, object created, output strict via `check_mesh.py`); `dragon_sub_noop` honest empty (`empty=true`, `… → empty — nothing remains.`, scene empty, export then fails as expected); no generic sentence anywhere. Dragon 7.918–8.406 s (all ≤ 10 s target); owl 23.749–36.424 s (limit 90 s; 4 probes ≥ 30 s target — see O-6); intersect controls 3.162 s / 19.190 s |
| `kernel_validate` | PASS (34.46 s) | `mesh_inspect` (independent `fettle_kernel::validate` + `inspect` on welded STL): all 14 outputs kernel-valid; 13 outputs `kernel_self_intersecting=true` **and** carry the exact inherited note naming the primary (`extra_lines`); `dragon_intersect` is clean (`self_intersecting=false`, no note) — honesty 14/14 |
| `combine_cli` | PASS (9.83 s) | `fettle combine dragon_repaired.stl box10.stl --op merge`: exit 0, output written, kernel valid, `self_intersecting=true`; JSON `notes[]` = `self_intersections_unchecked` + **`inherited_self_intersections`**: `Note: the result inherits self-intersections from "dragon_repaired".` (D-F9-10 shipped) |
| `error_copy_cli` | PASS (0.0 s) | open-sheet operand: exit 1, stderr `error: command 3 (boolean): "quad_sheet" is not a closed solid — repair it before subtracting.` (exact UX sentence), JSON command `status=error`, `result` == sentence, `reason="operand_not_closed"`; not generic, not self-intersect text |
| `repair_honesty` | PASS (11.24 s) | **Branch B (D-F9-14)**: dragon raw `repair --json` → `Result: Repaired — 4 found, 4 fixed, 0 remaining. Mesh is watertight. Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.` (3.0 s); owlbear raw → `Result: Partially repaired — 7 found, 6 fixed, 1 remaining (open holes). Mesh is NOT watertight. Note: self-intersections were not checked for meshes above 50,000 triangles.` (8.2 s); JSON `notes[]` `code:"self_intersections_unchecked"` + exact message, `post.self_intersections_checked=false` |
| `corpus_boolean` | PASS (9.07 s) | deterministic 20-file sample (`corpus/real` manifest `num_faces<=4000`, sorted, evenly spaced): after **20/20** boolean ok, exit 0, **20/20 strict**, 0 timeouts/errors/empty; identical to baseline (same per-file tris, same 2 legitimate cavities) — 0 regressions |
| `harness` | PASS (352.38 s) | **74/74 cases, 527/527 checks, 0 failed, 0 skipped**; `ui_fix15_*` 4/4 cases pass (details §4.4); render cases pass on the default adapter |
| `checks` | PASS (148.23 s) | fmt ✓, clippy `-D warnings` ✓, layers ✓, license ✓, SPDX **98 files / 0 missing** ✓, docs **27/27** ✓, `cargo test --workspace` ✓ (**287 passed / 0 failed / 0 ignored**), static audit ✓ |

### 4.2 Boolean probe matrix — baseline vs after (`baseline/cli_probes/summary.json` vs `after/cli_probes/summary.json`, kernel verdicts from `after/gate.json` `kernel_validate`)

| Probe | Baseline | After (exit, wall s, result) | Output tris / volume mm³ | Kernel inspect | Inherited note |
|---|---|---|---|---|---|
| `dragon_sub` | exit 1, self-intersection rejection | 0, **8.390 s**, `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, 488,466 tris).` | 488,466 / 332,682.657, strict | valid, self_int=true | exact note `…from "dragon_repaired".` |
| `dragon_sub2` | exit 1 same | 0, **8.406 s**, `… → "dragon_repaired" (1 object, 498,082 tris).` | 498,082 / 349,263.973, strict | valid, true | exact note |
| `dragon_cyl` | exit 1 same | 0, **8.226 s**, `… (1 object, 500,124 tris).` | 500,124 / 349,710.564, strict | valid, true | exact note |
| `dragon_merge` | exit 1 same | 0, **8.152 s**, `Boolean: Merge (2 operands) — "dragon_repaired" + "Box 1" → "dragon_repaired" (1 object, 498,082 tris).` | 498,082 / 352,638.973, strict | valid, true | exact note |
| `dragon_merge_far` (disjoint) | exit 1 same | 0, **8.289 s**, `… → "dragon_repaired" (1 object, 500,052 tris).` | 500,052 / 353,046.595, strict | valid, true | exact note |
| `dragon_sub_far` (disjoint) | exit 1 same | 0, **7.918 s**, `… → "dragon_repaired" (1 object, 500,040 tris).` | 500,040 / 352,046.595, strict | valid, true | exact note |
| `owl_sub` | exit 0, 54.108 s (load) | 0, **36.424 s**, `… (1 object, 1,570,992 tris).` | 1,570,992 / 3,396.121, strict | valid, true | exact note `…from "owlbear_repaired".` |
| `owl_sub2` | exit 0, 27.256 s | 0, **23.749 s**, `… (1 object, 675,358 tris).` | 675,358 / 1,347.289, strict | valid, true | exact note |
| `owl_sub3` | exit 0, 23.066 s | 0, **31.207 s**, `… (1 object, 1,525,270 tris).` | 1,525,270 / 3,561.715, strict | valid, true | exact note |
| `owl_sub4` | exit 0, 20.745 s | 0, **31.149 s**, `… (1 object, 1,504,840 tris).` | 1,504,840 / 3,516.602, strict | valid, true | exact note |
| **`owl_sub5`** (sphere r4) | **exit 1, self-intersection rejection** | 0, **26.888 s**, `… (1 object, 1,600,970 tris).` | 1,600,970 / **4,110.054**, strict, 5 shells, 1 legitimate cavity (`cavity_shells=1`, `inverted_shells=0` per D-F9-15) | valid, true | exact note |
| `owl_merge` | exit 0, 22.117 s | 0, **31.984 s**, `Boolean: Merge … (1 object, 1,570,984 tris).` | 1,570,984 / 4,396.121, strict | valid, true | exact note |
| `dragon_intersect` (control) | exit 0, 5.195 s | 0, 3.162 s, `Boolean: Intersect (2 operands) — "dragon_repaired" & "Box 1" → "dragon_repaired" (1 object, 17,842 tris).` | 17,842 / 19,363.938, strict | valid, **false** | **none** (clean) |
| `owl_intersect` (control) | exit 0, 19.658 s | 0, 19.190 s, `… (1 object, 46,826 tris).` | 46,826 / 981.930, strict | valid, true | exact note |
| `dragon_sub_noop` (control) | exit 1, boolean ok empty | exit 1 (export `nothing to export`), 5.2 s, `… → empty — nothing remains.` | no output; scene empty | — | none |

Baseline: 6/15 fail; after: **15/15 behave per contract** (12 coordinator probes + 2 controls success, 1 empty control honest). Every nonzero-`extra_lines` matches UX_DELTA §1 exactly: `Note: the result inherits self-intersections from "<primary>".` printed on its own CLI stdout line and in JSON `extra_lines`. `result` strings are the unchanged success format.

### 4.3 After-fix UI capture on `:20` (real pointer; evidence `after/ui/`)

Same flow and coordinates as §2.3 on the fixed app (`380fa586…`); fresh process → the box is `Box 1`. (Approaching the capture the default wgpu adapter transiently failed during host memory pressure with `WGPU error: Not enough memory left.`; the capture was taken with `WGPU_BACKEND=gl` — same UI/state; the record and screenshots are in `after/ui/README.md`.)

- Busy ~1.3 s: `Subtracting... 1.3 s` (`08_subtract_busy.png`).
- Final (`09_result_success_note.png`, `ocr.txt`): status **`Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, 499,822 tris).`** (no generic sentence, no error styling), amber non-modal note banner (pixels RGB (240,178,74), bbox x 258..896 y 187..234) with **`Note: the result inherits self-intersections from "dragon_repaired".`** and a `Dismiss` button (`09_note_banner_crop.png`); Objects list updated to `dragon_repaired` only (1 object, 499,822 tris; box removed).
- Identical result to `ui_fix15_boolean_dragon_subtract` (499,822 tris; volume 352,046.595 → 344,096.686 mm³; strict; kernel valid; `inspect.self_intersecting=true`; exact note label in the widget tree).

### 4.4 Harness at `3284083` — **74/74 cases, 527/527 checks, 0 skipped** (`after/harness/summary.json`, `after/harness/cases/*.json`)

- `ui_fix15_boolean_dragon_subtract` **11/11**: import 500,040; Box 1 positioned (50,100,50); dragon primary first; async busy seen; result `Boolean: Subtract (2 operands) — "dragon_repaired" − "Box 1" → "dragon_repaired" (1 object, 499,822 tris).`, `status_error=false`; 1 object kind `boolean`, 500,040 → 499,822 tris, vol 352,046.595 → 344,096.686, strict (scene + saved STL `check_mesh.py`), kernel `validate`+`inspect` ok, `inspect_self_intersecting=true` and the exact note label `Note: the result inherits self-intersections from "dragon_repaired".` present; async wall **7.996 s** (target 10 s).
- `ui_fix15_boolean_owlbear_sphere` **11/11**: Sphere scaled 0.8 → r4 at (−52.7,−13.8,12); async subtract wall **29.768 s** (target ≤ 30 s); result `Boolean: Subtract (2 operands) — "owlbear_repaired" − "Sphere 1" → "owlbear_repaired" (1 object, 1,600,970 tris).`; 1,600,010 → 1,600,970 tris; vol 4,378.051 → 4,110.054; strict; kernel valid; `inspect_self_intersecting=true` with exact note label `Note: the result inherits self-intersections from "owlbear_repaired".` (honest inherited note; RESEARCH showed the input itself carries 1,055 inherited pairs).
- `ui_fix15_boolean_error_copy` **6/6**: open-sheet operand + Box sync Subtract → `status_error=true`, status **exactly** `"f15_open_sheet" is not a closed solid — repair it before subtracting.` (visible twice: error pill + viewport banner), no generic sentence, scene + digest unchanged, no dialog; two overlapping boxes → `Boolean: Subtract (2 operands) — "Box 1" − "Box 2" → empty — nothing remains.` with `status_error=false`, 0 objects remain.
- `ui_fix15_boolean_sync_small` **7/7**: sync Subtract (`busy_seen=false`) → `Boolean: Subtract (2 operands) — "Box 1" − "Box 2" → "Box 1" (1 object, 12 tris).`, volume 2,000 mm³, strict + kernel valid.
- Regression cases: all 70 phase3-fix8 cases pass, including `ui_fix13_cancel_repair` 23/23 and `ui_fix14_dragon_repair` 6/6 (after T-4: its N1 check now accepts the Branch B disclosure sentence after the exact thin-wall sentence), render cases, complex ops, etc.
- The harness failure in the first post-fix run (run 1: 73/74, `ui_fix14_dragon_repair` 5/6 on `f14_dragon_status_thin_wall_digits`) was the **T-4** test-maintenance issue below, not an app defect; after the fix run 2 is 74/74 (run-1 gate kept as `after/gate_run1_n1_assert_fail.json`).

### 4.5 Repair honesty — D-F9-4 Branch B shipped (D-F9-14)

Both owner raw files via `fettle repair --json` (`after/gate.json` `repair_honesty`):
- dragon: exit 0, 2.992 s, verdict `repaired`, 500,040 tris, kernel_valid true; Result sentence ends `… Warning: thin walls — thinnest 0.01 mm < 0.8 mm. Note: self-intersections were not checked for meshes above 50,000 triangles.`; JSON `notes=[{"code":"self_intersections_unchecked","level":"info","message":"Note: self-intersections were not checked for meshes above 50,000 triangles."}]`, `post.self_intersections_checked=false`.
- owlbear: exit 1, 8.247 s, `partially_repaired` 7/6/1, kernel_valid false; same exact note appended to Result sentence + same JSON note, `post.self_intersections_checked=false`.
- ≤ 50k meshes keep the old sentence (no note) — `repair/tests/repair_integrity.rs` asserts the small-mesh sentence lacks the note; the app unit test `skipped_self_intersection_check_flag_opens_repair_report_condition` proves the dialog opens when `self_intersections_checked=false` even for a clean `0 found` report (check 82).
- **DR9-F1 (deferred, D-F9-16):** repairing the `owl_sub5` result at `3284083` still flips the legitimate cavity (`fettle repair owl_sub5_out.stl --json`: verdict repaired, 1 found/1 fixed = `flipped_normals 960`, volume **4,110.054 → 4,646.048** (+535.994 = 2× sphere), `inverted_shells` 1→0, note unchecked). Recorded as known deferred follow-up, not a DR9-T2 regression.

### 4.6 Regression gates at `3284083`

- **`phase3_fix8_gate.py --out tools/verify/results/phase3-fix9/after/fix8_gate` → GATE PASS 6/6** (`after/fix8_gate/gate.json`, `after/logs/fix8_gate_run.log`, 14:24:40→14:37:16; `head fbf896a`): `dragon_repair` PASS (exit 0, 3.048 s ≤ 6 s target, repaired, 500,040 tris, watertight, kernel `NoError (volume 352046.595020)`, 0 remaining, sha `b972c440…` unchanged, Result line now with the Branch B note); `dragon_deep` PASS (3.423 s, rounds 1, same sha); `owlbear` PASS (normal exit 1, 8.639 s, `partially_repaired` 7/6/1 honest partial — same as baseline; deep exit 0, 19.844 s, repaired 7/7/0, 1,600,010 tris, rounds 2, sha `b4a92c1e…`); `corpus_sweep` PASS (200/200, histogram identical to baseline: checked 111 · clean 77 · repaired 11 · partially_repaired 1; 0 regressions/errors); `harness` PASS (74/74, 527/527; N1 digits ` Warning: thin walls — thinnest 0.01 mm < 0.8 mm.` identical on dialog/CLI/status, `df8_11_result_line_exact=true`); `checks` PASS (fmt/clippy/layers/license/SPDX 98/0/docs 27/27/tests/static audit). Note run 1 of this gate failed `n1_thin_wall_digits_status_dialog_cli` due to the same suffix-extraction over-reach as T-4 (kept as `fix8_gate/gate_run1_n1_assert_fail.json`; fixed in T-5).
- **`phase3_fix7_gate.py --out tools/verify/results/phase3-fix9/after/fix7_gate` → GATE PASS 7/7** (`after/fix7_gate/gate.json`, `after/logs/fix7_gate_run.log`, run 4 at 16:00:09→16:20:24, `head 586eaba`): `deep_owner` PASS (exit 0, wall 29.103 s under host load ~4–6, `deep={rounds:2, watertight:true, elapsed_s:19.119}`, 7/7/0, 1,600,010 tris, volume 4378.05147, sha `b4a92c1e…` unchanged); `deep_owner_repeat` PASS (wall 29.604 s, byte-identical output, same report digest); `deep_max_time_1` PASS (wall **6.005 s** ≤ 30 s hang guard; target 2 s missed as known F-5; exit 1, `could_not_repair`, `rounds=0`, `elapsed_s=1.007`, budget stop named, honest zero-round report + Branch B note); `sigint_cancel` PASS (shape B, rc −2, post-signal 0.017 s, no JSON/output); `matrix` PASS (41 cells: 32 success / 4 honest_fail / 5 n_a, no drift); `owner_ops` PASS (all checks true, no strict exceptions); `checks` PASS (fmt, clippy, layers, license, SPDX 98/0, docs 27/27, workspace tests, static audit). Earlier fix7-gate attempts are kept as evidence: run 1 (`gate_run1_wall_5041_flake.json`) and run 2 (`gate_run2_wall_10294_flake.json`) failed only the host-load-sensitive `wall_le_5s` check (5.041 s quiet-ish, 10.294 s under load 16) — fixed as **T-7**; run 3 (`gate_run3_oom_killed_in_checks.json`, `logs/fix7_gate_run3_oom.log`) passed all 6 functional steps then was OOM-killed during `checks` (kernel OOM killed `rust-lld` inside `hermes-worker` scope while WoW used ~2.2 GB) — rerun with `CARGO_BUILD_JOBS=2` passed (T-8).

### 4.7 DoD re-confirm and deviations from the brief's premises

- **DoD #1 PASS**: subtract/merge/intersect with box/cylinder/sphere succeed on both repaired models (12 coordinator probes + 2 intersect controls); outputs strict watertight + kernel valid; self-intersection status honest (13 results carry inherited intersections → exact `Note:` in CLI/JSON/UI banner; the one clean result `dragon_intersect` carries none). `owl_sub5` result: strict topology, kernel valid, volume 4,110.054 mm³, 1,600,970 tris, 5 shells (1 legitimate cavity per D-F9-15), inherited note.
- **DoD #2 PASS**: UI never shows the generic `the boolean could not produce a valid solid` for these causes; success line unchanged; operand-not-closed shows the exact UX §2(a) sentence (pill + banner, scene unchanged); empty is the honest success line; CLI + JSON carry the same sentence + `reason`.
- **DoD #3 PASS (Branch B per D-F9-14)**: repair on >50k meshes discloses `Note: self-intersections were not checked for meshes above 50,000 triangles.` (canonical sentence, JSON note, dialog opens on skipped).
- **DoD #4 PASS**: fmt/clippy/tests (287 passed)/SPDX 98/98/layers/docs 27/27/static audit; fix9 gate PASS 8/8 + negative self-test FAIL at baseline; harness 74/74 0 skipped; corpus boolean sample and repair corpus sweep no regressions; fix8 gate PASS 6/6; fix7 gate PASS 7/7 (§4.6).
- **Premise corrections from RESEARCH (recorded, not app defects):** (a) the repaired owlbear input is **not clean** (1,055 inherited pairs; raw 785, repair adds 270) — the contract result for `owl_sub5` and the other owl probes is therefore *success + inherited note*, not "clean, no self-intersection"; (b) `--open` takes a `.fettle` project (raw STL needs the `fettle run import+save` wrapper used by UX and by this verification); (c) baseline corpus `inverted_shells=1` on 2 files was a legitimate nested cavity, reclassified by parity-aware `check_mesh` (D-F9-15) → baseline and after both 20/20 strict.

---

## 5. Traceability (PLAN DoD → verification)

| PLAN DoD / ruling | Cases | Result |
|---|---|---|
| DoD #1 booleans on dragon/owlbear succeed; strict + kernel valid; honest self-intersection | `gate:probes` 15/15, `gate:kernel_validate` 14/14, `gate:harness` `ui_fix15_boolean_dragon_subtract` 11/11 + `ui_fix15_boolean_owlbear_sphere` 11/11, `gate:combine_cli` | PASS |
| DoD #2 UI specific errors, empty honest, scene unchanged | `ui_fix15_boolean_error_copy` 6/6, `ui_fix15_boolean_sync_small` 7/7, `gate:error_copy_cli` 7/7, UI capture §4.3 | PASS |
| DoD #3/D-F9-4 repair honesty (Branch B, D-F9-14) | `gate:repair_honesty` (dragon + owlbear), `repair/tests/repair_integrity.rs`, app `should_open_repair_report` unit test | PASS (Branch B disclosed; Branch A queued) |
| DoD #4 gates/checks/corpus/harness | `gate:checks` (287 tests, docs 27/27, SPDX 98/0, static audit), `gate:harness` 74/74, `gate:corpus_boolean`, `after/fix8_gate`, `after/fix7_gate` | PASS |
| D-F9-1/D-F9-11 inherited vs new policy, Exact engine, no cleanup-for-SI | RESEARCH §6.1; probes + kernel_validate honesty 14/14; unit tests `ops/tests/boolean_policy.rs` | PASS |
| D-F9-2/D-F9-12 typed reasons + UX copy (app/CLI run/CLI combine/cut) | `error_copy_cli`, `ui_fix15_boolean_error_copy`, `gate:combine_cli` note + reasons; `ops/tests/boolean_policy.rs` | PASS |
| D-F9-3 no special-casing | hostile scan added crates lines 0 hits; synthetic fixtures + 20-file corpus sample + owner scratch copies | PASS |
| D-F9-5 fresh-input verification (CLI + real UI, box/cyl/sphere, all three ops) | probes 12+2, UI dragon/owlbear/error/sync, UI capture | PASS |
| D-F9-10 `fettle combine` shares notes/reasons | `gate:combine_cli` (notes incl. `inherited_self_intersections`), `cli/tests/pipeline.rs` | PASS |
| D-F9-15 cavity shells legitimate | `check_mesh` nesting parity: `owl_sub5` cavity_shells=1 inverted_shells=0 strict; corpus cavities; synthetic parity test | PASS |
| D-F9-16/DR9-F1 cavity-flip follow-up | repro recorded §4.5; deferred | recorded, not fixed |
| Negative self-test | `baseline/gate_negative_selftest/gate.json` FAIL at `f8c042b`; `after/gate.json` PASS at `3284083` | PASS |

---

## 6. Findings

### Findings from the owner report — all closed at `3284083`

| ID | Sev | Symptom (baseline `f8c042b`) | Repro / evidence | Status |
|---|---|---|---|---|
| **F9-1** | P1 | Every dragon boolean rejected (`boolean subtract/merge produced a self-intersecting result`, incl. disjoint merge/sub); the 1,401 inherited pairs are in the raw model | RESEARCH §1; `baseline/cli_probes` 6 dragon probes exit 1; `ui_fix15_boolean_dragon_subtract` 6/11 FAIL | **CLOSED** — all dragon probes pass with strict kernel-valid output + exact inherited note; UI 11/11 |
| **F9-2** | P1 | `owl_sub5` (sphere r4) rejected: strict result with inherited pairs hit the `cleaned_applied` bypass; other owl probes succeeded only because cleanup ran and silently suppressed the flag | RESEARCH §2; baseline `owl_sub5` exit 1; kernel_validate showed owl outputs `self_intersecting=true` with no note | **CLOSED** — `owl_sub5` succeeds (1,600,970 tris, vol 4,110.054, strict, cavity), inherited note honest |
| **F9-3** | P1 | UI collapsed every Boolean error into `Boolean: the boolean could not produce a valid solid. No output written.` | §2.3 baseline capture; baseline harness cases 6/11 / 3/6 fail | **CLOSED** — typed reasons; operand-not-closed exact UX sentence in pill + banner; CLI/JSON `reason` |
| **F9-4** | P1 | Repair says `Repaired — watertight` on 500k/1.6M meshes while `self_intersections_checked=false` | baseline `repair_honesty` FAIL (`branch=silent`) | **CLOSED (Branch B)** — exact `Note:` disclosure in Result + JSON note + dialog-open-on-skipped (D-F9-14); Branch A queued |
| **F9-5** | P2 | Successful owlbear booleans carried inherited intersections silently (`notes` empty) | baseline `kernel_validate`: owl outputs `si=true`, `note_present=false` → dishonest | **CLOSED** — exact inherited note on all 13 self-intersecting outputs; clean `dragon_intersect` has none |
| **F9-6** | P2 | `fettle combine` wrote a strict output carrying 1,401 inherited pairs and claimed watertight with `notes: []` | baseline `combine_cli` `inherited_note_honest` FAIL | **CLOSED** — combine `notes[]` carries `inherited_self_intersections` + exact sentence (and `self_intersections_unchecked`) |

### Deferred / recorded follow-ups

- **DR9-F1 (D-F9-16, open follow-up, not this phase):** repairing a mesh with a nested cavity flips the cavity shell and changes volume (verified at `3284083` on `owl_sub5_out.stl`: 960 `flipped_normals` fixed, volume 4,110.054 → 4,646.048, inverted_shells 1→0). Queued with Branch A/repair quality.
- **DR9-F2 / D-F9-13 (recorded in RESEARCH, follow-up):** repair's own fill/bowtie/pinch passes add 270 pairs on owlbear (785 → 1,055). Not fixed this phase.

### Tester tooling notes (self-found, closed; not app defects)

| ID | Sev | Note | Status |
|---|---|---|---|
| **T-3** | P3 | `phase3_static_audit.py` flagged the legitimate type-only `use fettle_ops::OpReason;` import in `crates/app/src/lib.rs` (D-F9-12 reason mapping). Allowlisted type-only import (no geometry call). | fixed `3472e6f`; static audit PASS |
| **T-4** | P3 | fix8 R2 N1 harness assertion compared the whole tail after ` Warning: thin walls` with the dialog Result; D-F9-4 Branch B appends the disclosure Note to the canonical sentence → `ui_fix14_dragon_repair` 5/6 in the first post-fix run. Now requires the exact thin-wall sentence optionally followed by the exact Branch B note and `status_after_close == dialog result`. | fixed `e16cf8f`; run 2 74/74 (run-1 gate kept) |
| **T-5** | P3 | Same over-reach in `phase3_fix8_gate.py` `thin_suffix` (included the Branch B Note) → first fix8-gate run failed `n1_thin_wall_digits_status_dialog_cli`. Extraction now stops at ` mm.` of the thin-wall sentence. | fixed `fbf896a`; fix8 gate rerun PASS 6/6 |
| **T-6** | P3 | Baseline-src `git archive` lacks `corpus/` (export-ignored) → 3 old harness cases failed until `corpus/` was symlinked; also `--open` rejects raw STL, so UI fixtures are `.fettle` wrappers; default wgpu adapter failed transiently under host memory pressure during one UI launch (`WGPU_BACKEND=gl` used for the after capture). | environment notes; resolved (baseline rerun 71/74, all 70 old cases pass) |
| **T-7** | P3 | `phase3_fix7_gate.py` `deep_max_time_1` check `wall_le_5s` measured the whole CLI wall including loading/welding the 80 MB / 1.6M-tri owlbear STL (~4–5 s quiet, 10.3 s under host load 16 from a concurrent app/shader compile): re-runs failed only that check (run 1 5.041 s; run 2 10.294 s) while the budget checks themselves passed (deep `rounds=0`, `elapsed_s=1.003`, honest zero-round report + note). Wall guard widened to 30 s as a hang guard; budget compliance stays asserted by `deep_elapsed_le_5s` / `zero_round_report_honest` / `budget_stop_named`. Failed runs kept (`fix7_gate/gate_run1_wall_5041_flake.json`, `gate_run2_wall_10294_flake.json`). | fixed `64f7ea6`; run 4 `deep_max_time_1` PASS (wall 6.005 s, `wall_within_hang_guard=true`) |
| **T-8** | P3 | fix7-gate run 3 passed all 6 functional steps then the `checks` step was terminated (`exit 143`): kernel OOM killer killed `rust-lld` (parallel test-binary linking under WoW ~2.2 GB + host load 62), `hermes-worker` scope; `logs/fix7_gate_run3_oom.log`, `fix7_gate/gate_run3_oom_killed_in_checks.json`. Rerun with `CARGO_BUILD_JOBS=2` passed all 7/7. | environment-only; fixed by rerun (`64f7ea6` evidence commit `586eaba`) |

### Open findings

**None (0 P0, 0 P1, 0 P2).** Observations: O-6 — four owlbear CLI probes land slightly above the ~30 s target (owl_sub 36.4, owl_sub3 31.2, owl_sub4 31.1, owl_merge 32.0 s; limit 90 s, default engine + pair containment; the UI sphere case 29.8 s meets the 30 s target; dragon 7.9–8.4 s ≤ 10 s; host load ~2–5 during run). O-7 — `fettle repair` on a cavity mesh flips the cavity (DR9-F1). O-8 — research refuted the brief's "clean owlbear input" premise; contract is inherited note. O-9 — combine-empty stays a combine failure per D-F9-17(b).

---

## 7. Evidence index

| Path | Contents |
|---|---|
| `baseline/` | §2 artifacts: pins, 15-probe baseline, UI capture, harness new cases + full run, corpus sample, negative self-test gate |
| `after/gate.json` + `after/logs/gate_run.log` | final fix9 gate at `3284083` (HEAD `e16cf8f`): **PASS 8/8** |
| `after/gate_run1_n1_assert_fail.json` | run 1 (before T-4): 7/8, harness 73/74 due to old fix14 N1 assertion |
| `after/cli_probes/{summary.json,scripts,reports,logs,check_mesh}` | after probe matrix, generated scripts, run reports, check_mesh summaries |
| `after/combine_cli/combine_merge.{json,stl}` + `box10.stl` | `fettle combine` output + JSON notes |
| `after/corpus_boolean.json` | after 20-file corpus sample (identical to baseline) |
| `after/harness/{summary.json,cases/*}` | after full harness: 74/74 cases, 527/527 checks; `ui_fix15_*` case JSONs |
| `after/ui/` | after-fix `:20` screenshots (busy, success + amber note banner), crops, OCR, README |
| `after/fix8_gate/gate.json` + `after/logs/fix8_gate_run.log` (+ `gate_run1_n1_assert_fail.json`) | fix8 gate re-run PASS 6/6; N1 digits + 74-case harness; run 1 before T-5 |
| `after/fix7_gate/gate.json` + `after/logs/fix7_gate_run.log` | fix7 gate re-run **PASS 7/7** at the same pin (§4.6); earlier attempts kept: `gate_run1_wall_5041_flake.json`, `gate_run2_wall_10294_flake.json`, `gate_run3_oom_killed_in_checks.json` + `logs/fix7_gate_run3_oom.log` |
| `after/logs/{build.log,binaries.sha256,fmt,clippy,layers,license,spdx,docs,test,static_audit,check_docs.json,check_spdx.json}` | after build/check logs (287 tests, docs 27/27, SPDX 98/0) |
| `tools/verify/{phase3_fix9_probes.py,phase3_fix9_corpus_boolean.py,phase3_fix9_gate.py,check_mesh.py,phase3_static_audit.py,phase3_fix8_gate.py}` | tester tooling (committed) |
| `tools/verify/ui_harness/src/{fix15.rs,bin/mesh_inspect.rs,fix14.rs,scenarios.rs,lib.rs}` + `Cargo.toml` | harness code incl. `ui_fix15_*` cases and `mesh_inspect` helper |
| scratch `fettle-bool/tester/` | pinned baseline binaries, baseline-src build, probe outputs, `after_smoke/`, `mesh_inspect` outputs |
