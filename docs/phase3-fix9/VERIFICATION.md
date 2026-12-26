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
| Post-fix verification (probes, UI, harness, corpus boolean sample, regression, prior gates) | `tools/verify/results/phase3-fix9/after/` + §4 of this file | in progress |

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

## 4. Post-fix verification

in progress

---

## 5. Traceability (PLAN DoD → verification)

in progress

---

## 6. Findings

in progress

---

## 7. Evidence index

in progress
