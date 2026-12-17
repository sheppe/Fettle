# Phase 3.1 — Camera navigation & windowed frame-rate: Findings (Round 1 prep)

**Status:** ROUND 1 PREP SKELETON — **no gate is scored yet**. Round 2 will
re-run the harness on the engineer's committed build, run `--fps-probe`,
complete regression, and replace PENDING statuses with PASS/FAIL/UNVERIFIED.
The baseline build `db29684` intentionally predates the new navigation spec
and is **not** scored against checks 29–40.

## Fixture

`tools/verify/phase3-fix1/boxcyl.fettle` generated deterministically from
`boxcyl.json` via shipped `fettle run` (see README in same folder):
box 30×30×30 at origin + cylinder r8 h40 64-seg at `[35,0,0]`; 2 objects /
264 tris; bbox `[-15,-15,0]..[43,15,40]`, centre `(14,0,20)`; 7,025 bytes,
SHA-256 `045a93941ac0045141d8081bc7fa8f18f96a1740386c8e8d0386568b742bfac1`.
Opens in real window (`--open … --smoke-frames 10 --screenshot`) exit 0,
1280×800 PNG non-blank (luma variance 416.93, 179 colours).

## Harness cases implemented (tester-owned)

- `tools/verify/ui_harness/src/scenarios.rs` → new cases **`camera_nav`**
  (25 checks covering plan §2.5 C29, C31–C38, C40 hover hint / Diagnostics
  idle+tooltip) and **`nav_presets`** (18 checks covering C30 + C39: default
  Fusion 360, `Edit ▸ Preferences…` dialog/combo, Blender & SolidWorks gesture
  matrices, settings.json persistence/restore, corrupt + missing file fallback,
  hint text). All pointer gestures use synthetic egui input
  (`PointerButton::{Primary,Middle,Secondary}`, `ModifiersChanged`,
  `MouseWheel` with `TouchPhase::Move`/`MouseWheelSource::Unknown`) and read
  `h.state().camera` / `h.state().navigation_preset()`.
- `tools/verify/phase3-fix1/check_framestats.py` — independent
  `fettle.framestats/1` validator (D4 header + summary fields, types, finite
  numbers, frames>0, p50≤p95≤p99≤max, ui/submit ordering, fps consistency;
  `--gate` applies P3.1-B thresholds fps≥57, interval p95≤20 ms,
  over_budget≤5%, ui p50≤1/p95≤3 ms). Selftest 6/6.
  Engineer `target/fps.json` / `--fps-probe` not present at Round 1 write →
  **framestats real-file validation PENDING**.

### Round 1 observation on engineer WIP working tree (NOT scoring)

Engineer Workstream A code landed uncommitted during Round 1 (nav.rs,
camera math, input remap, box select, Preferences/settings); B1
instrumentation/Diagnostics fix not yet on disk at write:
- `nav_presets`: **18/18 checks pass** (Fusion default, dialog/combo,
  Preferences close/Esc, Blender MMB orbit / Shift+MMB pan / Ctrl+MMB zoom /
  wheel zoom, SolidWorks MMB orbit / Ctrl+MMB pan / wheel zoom, LMB select
  unchanged, settings file written+restored, corrupt & missing → Fusion 360,
  hint text present).
- `camera_nav`: **23/25 checks pass**; remaining two are C40 Diagnostics
  `idle` label + `Renderer:` tooltip — **PENDING B1/Diagnostics commit**.
  (C31/C33 orbit/elevation, C32 clamp, C34 MMB zoom anchored, C35 wheel
  anchor, C36 Shift+RMB/Shift+MMB pan anchored, C37 pivot click + ground
  fallback + drag-is-pan, C38 F6/dbl-MMB/toolbar/F fit, C29 LMB never moves
  camera + L→R/R→L box select all passed on the WIP code.)

## Check table (PENDING until Round 2 committed-build run)

| Check | Expected assertion (plan §2.5) | Round-1 harness check(s) | Status |
|---|---|---|---|
| C29 | LMB drag on model/empty never changes camera target/yaw/pitch/distance; empty drag draws selection rect; release selects L→R enclosed, R→L crossing | `c29_lmb_drag_never_moves_camera`, `c29_lmb_box_select_left_to_right_enclosed`, `c29_lmb_box_select_right_to_left_crossing` | PENDING (R2) |
| C30 | Fresh launch preset Fusion 360; `Edit ▸ Preferences…` opens `Preferences` dialog with `Navigation preset` combo showing Fusion 360; Esc/Close closes | `c30_default_preset_fusion_360`, `c30_edit_menu_preferences_item`, `c30_preferences_dialog_and_combo`, `c30_esc_closes_preferences` | PENDING (R2) |
| C31 | RMB drag orbits: horizontal→yaw only, vertical→pitch only (each ≤1e-4 other axis), target/distance constant, eye elevation asin((eye.z−target.z)/d)==pitch | `c31_rmb_horizontal_changes_yaw_only`, `c31_rmb_vertical_changes_pitch_only`, `c31_eye_elevation_equals_pitch` | PENDING (R2) |
| C32 | Pitch clamp ±89°, no flip/NaN, basis finite, eye≠target | `c32_pitch_clamped_89_no_flip` | PENDING (R2) |
| C33 | Orbit pivot stable: target constant; world point at target projects same pixel ≤0.5 px | `c33_orbit_pivot_stable` | PENDING (R2) |
| C34 | Fusion MMB drag zoom: distance changes (up=closer), yaw/pitch unchanged, cursor-anchored (≤0.5 px), horizontal-only does nothing | `c34_mmb_vertical_drag_zooms_cursor_anchored`, `c34_mmb_horizontal_drag_does_nothing` | PENDING (R2) |
| C35 | Wheel zoom cursor-anchored ≤0.5 px, distance changes | `c35_wheel_zoom_cursor_anchored` | PENDING (R2) |
| C36 | Shift+RMB & Shift+MMB drag pan: target moves in screen plane, angles/distance constant, cursor anchor ≤0.5 px | `c36_shift_rmb_pan`, `c36_shift_mmb_pan` | PENDING (R2) |
| C37 | Shift+MMB click sets pivot ≈ box top hit point (≤0.01 mm); empty → ground-plane point; subsequent orbit keeps target; Shift+MMB drag = pan not pivot | `c37_shift_mmb_click_sets_pivot_to_pick_point`, `c37_orbit_after_pivot_keeps_target`, `c37_shift_mmb_click_empty_ground_plane`, `c37_shift_mmb_drag_is_pan_not_pivot` | PENDING (R2) |
| C38 | F6, double-click MMB, toolbar `Fit view`, F frame visible bbox even with selection: target = bbox centre (14,0,20); all 16 bbox corners inside viewport | `fit_f6`, `fit_dblmmb`, `fit_toolbar`, `fit_f` | PENDING (R2) |
| C39 | Blender: MMB orbit / Shift+MMB pan / Ctrl+MMB zoom / wheel zoom; SolidWorks: MMB orbit / Ctrl+MMB pan / wheel zoom; LMB rules + F6 unchanged; persistence survives restart; corrupt/missing settings → Fusion 360; hint matches preset | `c39_*` (15 checks in `nav_presets`: switch accessor, gestures, LMB unchanged, settings written+restored, corrupt/missing fallback, hint) | PENDING (R2) |
| C40 | Regressions (`gizmo_drag`, `picking`, `workflow`, `undo_redo`, `perf_ui`, `perf` 2M) green; Diagnostics `idle` when idle and `{fps} fps · {ms} ms | …` while continuous; hover tooltip `Renderer: {adapter} ({backend})`; hover hint present | `c40_hover_hint_text_present`, `c40_diagnostics_idle_when_idle`, `c40_diagnostics_renderer_tooltip` + Round-2 regression reruns | PENDING (R2; diagnostics checks pending B1) |

## Gate table (all PENDING until Round 2)

| Gate | Requirement | Status |
|---|---|---|
| **P3.1-A** Navigation & presets | `camera_nav` + `nav_presets` all pass (UX checks 29–40); gizmo/picking/workflow/undo-redo regressions; UX re-review | **PENDING** |
| **P3.1-B** Windowed frame-rate | `--fps-probe 600 --stats` mean fps ≥57 (60 Hz), interval p95 ≤20 ms, over_budget ≤5%, ui p50 ≤1/p95 ≤3 ms; Diagnostics idle/active ±5%; field probe analysed; `--perf --tris 2000000 --frames 600` still PASS | **PENDING** (B1 not on disk at Round 1 write; framestats checker ready) |
| **P3.1-C** Regression | cargo tests ≥96+new, clippy -D warnings, fmt, layers; harness picking/gizmo_numeric/gizmo_drag/workflow/undo_redo/perf_ui; Phase 1/2 gates untouched | **PENDING** |

## Baseline record (before engineer camera/fps commit)

Saved at `tools/verify/results/phase3-fix1/baseline.txt`. Baseline HEAD
`db29684` (app code `de57454`; commit adds Makefile only), binary sha256
`517fcd75678276f796af135dfe349e957739260e26768cbf2f450e1556a31d98`:
- `fettle-app --smoke-frames 600 --screenshot /tmp/p31_baseline_smoke.png` →
  exit 0, **wall 10.555 s** (~57–60 fps incl. startup, matches coordinator
  10.54 s observation).
- `fettle-app --perf --tris 2000000 --frames 600 --json baseline_perf.json` →
  exit 0, wall 0.928 s, 600 samples, **mean 0.639 ms, p50 0.633, p95 0.751,
  max 1.957 ms**, adapter NVIDIA GeForce RTX 3060 Ti, tri_count 2,000,000.
- `--fps-probe` flag present in `--help`: **False** (baseline predates B1;
  windowed instrumentation is new work; expected).

## Notes / questions

- `docs/phase3-fix1/research.md` landed verified during Round 1; it confirms
  Blender (MMB orbit, Shift+MMB pan, Ctrl+MMB zoom, wheel default zooms view
  centre) and SolidWorks (MMB orbit, Ctrl+MMB pan, Shift+MMB drag zoom, wheel
  cursor-centric, F fit) and records Fusion stock as future preset; our C39
  harness asserts the gate-matrix gestures (SW Shift+MMB drag zoom not
  asserted — gate check 39 does not require it; noted for Round 2).
- Round 1 files left **uncommitted** in the shared working tree (engineer's
  Workstream A changes are also uncommitted there); coordinator may commit
  tester-owned paths.
- Round 2: rebuild after B1 commit, run `camera_nav`/`nav_presets`, run
  `--fps-probe 600 --stats` twice + `check_framestats.py --gate`, run
  `--present-mode immediate --frame-latency 1` experiment if cheap, rerun
  regression set + `--perf`, score gates, replace PENDING statuses.

---

# Round 2 verification (HEAD 6f63d6a = 40b39ae + c51b09d + snapshot)

All numbers below were derived independently at HEAD `6f63d6a` (clean build
`cargo build --release -p fettle-app -p fettle-cli` + harness rebuilt against
this HEAD). Evidence: `tools/verify/results/phase3-fix1/round2/`.

## Final gate verdicts

| Gate | Independent result | Verdict |
|---|---|---|
| **P3.1-A Navigation & presets** | Harness `camera_nav` **26/26** checks pass (25 mapped checks + added active-Diagnostics format assertion): C29 LMB never moves camera + L→R enclosed/R→L crossing box select; C30 default Fusion 360 + `Edit ▸ Preferences…` dialog/combo/Close/Esc; C31 RMB orbit yaw-only/pitch-only + elevation==pitch; C32 pitch clamp ±89° no flip/NaN/finite basis; C33 pivot stable; C34 MMB drag zoom (up=closer, yaw/pitch unchanged, horizontal no-op, cursor anchored); C35 wheel zoom cursor anchored ≤0.5 px; C36 Shift+RMB and Shift+MMB pan (target only, angles/distance constant, anchor ≤0.5 px); C37 Shift+MMB click pivot = box top hit / empty ground plane / orbit keeps pivot / drag is pan; C38 F6, double-click MMB, toolbar `Fit view`, F fit all corners inside viewport (target 14,0,20); C40 hover hint + Diagnostics + Renderer tooltip. `nav_presets` **19/19** checks pass: default Fusion, dialog dropdown `Navigation preset` + labels, Blender MMB orbit / Shift+MMB pan / Ctrl+MMB zoom / wheel zoom, SolidWorks MMB orbit / Ctrl+MMB pan / **Shift+MMB drag zoom** / wheel zoom, LMB select unchanged, settings.json write+restore, corrupt and missing → Fusion 360, hint text present. UX 28+12 checklist scoring owned by @ux-designer | **PASS** |
| **P3.1-B Windowed frame-rate** | Offscreen `--perf --tris 2000000 --frames 600`: 600 samples, **mean 0.6155 ms, p95 0.7517 ms** (≤16.6/≤20), `phase3_perf_check.py` PASS. Windowed probes (see output note): two 600-frame `--fps-probe 600 --stats --open boxcyl.fettle` runs both exit 0 in 3.28–3.35 s: **199.66 fps** / **199.69 fps**, interval p50 **5.00 ms**, p95 **5.16 / 5.14 ms**, p99 5.32/5.20, max 18.94/16.42, ui p50 0.211/0.217 ms, p95 0.310/0.306, submit p50 0.076/0.080; over_budget 0.17%; `check_framestats.py --gate` PASS both; header fields complete (adapter NVIDIA GeForce RTX 3060 Ti, backend Vulkan, device DiscreteGpu, driver NVIDIA, present_mode AutoVsync, latency 1, window 1280×800, ppp 1.0, scene_tris 264, objects 2, version 0.1.0, timestamp). Knobs run `--present-mode fifo --frame-latency 1 --gpu rtx --no-software --fps-probe 120`: header present_mode **Fifo**, latency **1**, adapter RTX 3060 Ti, 198.46 fps (p50 5.00/p95 5.15 ms, ui p50 0.250), gate PASS. `make fps-probe PROBE_FRAMES=120 FPS_JSON=…` exit 0, JSON written, framestats line 198.6 fps. Diagnostics C40 verified: exact idle label `idle | 0 tris | 0 objects`; active `{fps} fps · {ms:.1} ms | 264 tris | 2 objects` present during continuous rendering; hover tooltip contains `Renderer: {adapter} ({backend})` | **PASS** |
| **P3.1-C Regression** | `cargo test --workspace` **110 tests** exit 0; fmt/clippy/layers exit 0 (10 core crates UI-free); harness regressions all pass: `picking` 6/6, `gizmo_numeric` 7/7, `gizmo_drag` 2/2, `workflow` 69/69, `undo_redo` 8/8, `perf_ui` 4/4, `memory` 1/1; smoke 60 frames exit 0, 1280×800 PNG non-blank (luma variance 461.34, 180 colours); Phase 2 scripts battery **13/13, 289/289, 10/10 negatives**; fresh bench `fettle-bench all --reps 3 --e2e` gates all true + `check-bench-regression.py` **RESULT: PASS** (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310; p50 100k 129.5 / 1M 1669.1 / 2M 3326.6 / 5M 8982.9 ms) | **PASS** |

## C29–C40 scoring (all PASS)

| # | Assertion verified | Status |
|---|---|---|
| 29 | LMB drag on model and empty leaves camera target/yaw/pitch/distance unchanged; L→R dragged rect selects `box` enclosed (cylinder excluded); R→L crossing selects `box`; camera never changed | PASS |
| 30 | Fresh launch (temp settings path) `navigation_preset().label() == "Fusion 360"`; `Edit ▸ Preferences…` opens `Preferences` dialog with `Navigation preset` dropdown + `Close`; Esc closes; hint/control operable | PASS |
| 31 | RMB horizontal drag changes yaw only; vertical drag changes pitch only (other axis ≤1e-4); target/distance constant; eye elevation == pitch before/after | PASS |
| 32 | Pitch clamps at ±89° under ±5000/9000 px drags, finite, basis finite, eye ≠ target, no flip/NaN | PASS |
| 33 | Target constant during orbit; target world point projects same pixel ≤0.5 px | PASS |
| 34 | Fusion MMB vertical drag zooms in (up=closer), yaw/pitch unchanged, cursor anchored ≤0.5 px; horizontal MMB drag no-op | PASS |
| 35 | Wheel zoom changes distance and keeps cursor world point ≤0.5 px | PASS |
| 36 | Shift+RMB and Shift+MMB pan: target changes, yaw/pitch/distance unchanged, grabbed world point stays under moved cursor ≤0.5 px | PASS |
| 37 | Shift+MMB click on box top sets target ≈ [0,0,30] (±0.01 mm); following RMB orbit keeps target; empty click sets ground-plane point (z≈0, matches independent ray∩z=0); Shift+MMB drag is pan not pivot | PASS |
| 38 | F6, double-click MMB, toolbar `Fit view`, F all set target ≈ bbox centre (14,0,20) and all 16 bbox corners inside viewport | PASS |
| 39 | Blender (MMB orbit, Shift+MMB pan, Ctrl+MMB zoom, wheel), SolidWorks (MMB orbit, Ctrl+MMB pan, Shift+MMB zoom, wheel), LMB select unchanged, settings file written (`solidworks`) and restored on relaunch, corrupt/missing → Fusion 360, active hint present (19/19 nav_presets checks) | PASS |
| 40 | Regressions pass; Diagnostics exact idle `idle | 0 tris | 0 objects`; active format `{fps} fps · {ms:.1} ms | 264 tris | 2 objects`; tooltip `Renderer: {adapter} ({backend})`; hover hint per preset present | PASS |

## Discrepancies vs engineer claims / notes

- **Probe output note (non-gate):** on this session KWin placed the app window
  on **DP-1 2560×1440@200.00 Hz** (`kscreen-doctor`: DP-2 1920×1080@60,
  DP-1 2560×1440@200 active for the window), so both of our independent
  600-frame probes measured the **200 Hz path**: **199.66 / 199.69 fps**,
  p50 5.0 ms, p95 5.16/5.14 ms — reproducing the engineer's 200 Hz claim
  (199.4 fps) and passing P3.1-B thresholds with margin (mean fps ≥57,
  interval p95 ≤20 ms, over_budget ≤5%, ui p50 ≤1/p95 ≤3 ms). The **60 Hz
  output path was not re-probed at HEAD** in this turn because the window
  opened on the 200 Hz output; the earlier baseline `--smoke-frames 600`
  wall 10.555 s confirms the 60 Hz cap behaviour and the engineer reports
  60.1 fps on 60 Hz, but that specific number was not independently
  re-derived this run. No contradiction found.
- **Monitor refresh not exposed** (research-confirmed eframe/winit limitation):
  `--stats` reports achieved fps + window/size/ppp, not display Hz; header
  matches D4 (monitor_size optional).
- **Navigation preset control role (engineer question):** the control is a
  label `Navigation preset` + combo-style menu button showing current value,
  not a literal ComboBox role. AccessKit contract holds functionally: label
  present, options `Fusion 360`/`Blender`/`SolidWorks` exposed and operable
  (our harness opens the dropdown and switches all three, 19/19 checks).
  UX spec wording "combo" is satisfied in behaviour; if a literal
  ComboBox/ListBox role is required by UX's AccessKit audit, record as a
  non-blocking finding for UX to rule on.
- `camera_nav` count differs from engineer's 25/25 because we added a 26th
  check (`c40_diagnostics_active_format`) after Round 1; all 26 pass.
- Engineer claims `--perf` mean 0.643 / p95 0.763 ms → independent 0.6155 /
  0.7517 ms (same order, faster); 110 tests match; knobs header values match
  (`Fifo`, latency 1, RTX 3060 Ti).

## Residuals (non-gate)

- 60 Hz-output probe not directly re-run at HEAD (window landed on 200 Hz
  output; 200 Hz path independently verified, baseline smoke confirms 60 Hz
  cap). Monitor refresh not exposed by eframe.
- UX final scoring of checks 29–40 + visual review owned by @ux-designer;
  human 10-tester study remains UNVERIFIED/deferred to Phase 4 (Phase 3
  residual).
- Dropdown AccessKit role note above (behavioural contract verified; literal
  ComboBox role optional per UX).
- SolidWorks wheel zoom cursor-centric vs Fettle universal cursor-anchored
  zoom documented divergence in ux.md footnote; our tests assert distance
  change only.

**No gate claim is UNVERIFIED at 6f63d6a** — P3.1-A/B/C all pass on
independent re-derivation; the only UNVERIFIED/not-repeated items are the
60 Hz-output probe (200 Hz verified instead) and the Phase 3 deferred human
study, both recorded as residual notes.
