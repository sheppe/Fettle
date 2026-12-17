# Phase 3.1 — Camera navigation presets & windowed frame-rate: REPORT

**Date:** 2026-12-17
**HEAD:** `6f63d6a` = code `40b39ae` (Workstream A: Fusion-style navigation, vendor presets, Preferences, box select) + `c51b09d` (Workstream B1: `--fps-probe`, `--stats`, render knobs, Diagnostics fix) + docs/harness snapshot
**Trigger:** user field feedback on Phase 3 (2026-12-17) + 4 user answers (presets wanted; Fusion default = RMB orbit / LMB select / MMB or wheel zoom; fit all visible OK; FPS observed high 50s → low 20s while dragging the camera with 2 models)
**Plan of record:** `docs/phase3-fix1/PLAN.md` (copy of `.hermes/plans/2026-12-17_070839-camera-nav-framerate.md`) · **Charter/rulings:** `docs/phase3-fix1/{CHARTER,STATUS}.md` (D1–D8)
**Verdict source:** independent verification only — `docs/phase3-fix1/findings.md` (Round 2), `tools/verify/results/phase3-fix1/round2/`, UX `docs/phase3-fix1/ux-review.md` (12/12). Engineer numbers are corroboration only.

## Verdict

**PASS — P3.1-A, P3.1-B, P3.1-C all pass on independent verification at `6f63d6a`. UX acceptance: 12/12 on checks 29–40. 0 gate-affecting discrepancies. No gate claim is UNVERIFIED.** Residuals are non-gate and listed at the end; the user's field probe on their usual display is the one open follow-up.

| Gate | Independent measurement | Result |
|---|---|---|
| **P3.1-A** Navigation & presets | `camera_nav` **26/26**, `nav_presets` **19/19** (independent harness, real widgets + synthetic pointer/wheel events). LMB never moves the camera (box select L→R enclosed / R→L crossing, Shift/Ctrl additive, camera bit-stable); default `Fusion 360` = RMB-drag orbit (yaw-only horizontal, pitch-only vertical, elevation == pitch, target fixed, ±89° clamp), MMB-drag zoom + wheel zoom cursor-anchored (anchor error 0.000 px), Shift+RMB / Shift+MMB pan anchored, Shift+MMB click pivot (hit 0.0000 mm / ground 0.0000 mm; drag = pan), F6 / double-click MMB / F / toolbar Fit (target (20,0,10), 8/8 corners in view); `Preferences` dialog (`Edit ▸ Preferences…`, combo `Navigation preset`, `Fusion 360`/`Blender`/`SolidWorks`, per-preset hint, `Applies immediately.`, `Close`/Esc); Blender & SolidWorks gesture matrices verified; `settings.json` persistence write→reload, corrupt/missing/unknown → Fusion 360 silent; hover hints. UX review **12/12** with verbatim numbers. | **PASS** |
| **P3.1-B** Windowed frame-rate | `--fps-probe 600 --stats` ×2 (window on 200 Hz DP-1): **199.66 / 199.69 fps**, interval p50 **5.00 ms**, p95 5.16 / 5.14, p99 5.32 / 5.20, max 18.94 / 16.42, `ui_ms` p50 0.211 / 0.217 (p95 0.31), `submit_ms` p50 0.076 / 0.080, over_budget 0.17 % — `check_framestats.py --gate` PASS both; header: RTX 3060 Ti, Vulkan, DiscreteGpu, AutoVsync, latency 1, 1280×800. 60 Hz output: 60.2 fps (coordinator 300-frame probe at HEAD: p50 16.7 / p95 16.9 / max 20.4 ms, ui 0.23 ms) and engineer 600-frame probe 60.1 fps (p95 16.9) — vsync cap, CPU idle. Knobs `--present-mode fifo --frame-latency 1 --gpu rtx --no-software` honored (header `Fifo`/1/RTX, 198.46 fps); `make fps-probe` works. Diagnostics: `idle | 0 tris | 0 objects` → `{fps} fps · {ms:.1} ms | 264 tris | 2 objects`, tooltip `Renderer: {adapter} ({backend})`. `--perf` 2M mean **0.6155 ms** / p95 **0.7517 ms** → PERF CHECK PASS. | **PASS** |
| **P3.1-C** Regression | `cargo test --workspace` **110 passed**, fmt/clippy `-D warnings`/layers exit 0; harness `picking` 6/6, `gizmo_numeric` 7/7, `gizmo_drag` 2/2, `workflow` 69/69, `undo_redo` 8/8, `perf_ui` 4/4, `memory` 1/1; `--smoke-frames 60` exit 0, 1280×800 non-blank PNG (luma var 461.3); Phase 2 scripts 13/13 · 289/289 · 10/10; `fettle-bench all` all gates true + `check-bench-regression.py` **PASS** (G1 310/310, real 200/200, controls 30/30, detection 310/310, wrong-unit 5/5, pairs 30/30, e2e 310/310; 1M 1669.1 / 2M 3326.6 / 5M 8982.9 ms). | **PASS** |

## What was wrong, and what shipped

### 1. Camera (user feedback: LMB shouldn't orbit; awkward vertical pivot; Fusion-style controls; presets)

**Root causes found in recon:**
- `Camera::eye()` (`crates/app/src/viewport.rs:120–127`) applied `pitch` to **world Y** (`target[1] + d·sin(pitch)`) while `look_at`/`basis` use **Z as up** → vertical orbit swung the camera horizontally in azimuth (default view: actual elevation 46.6° vs `pitch` 24°) — the "awkward pivot when moving up and down".
- Input map (`crates/app/src/lib.rs` `viewport_interaction`) had LMB-drag = orbit anywhere outside a gizmo handle, MMB/RMB = pan, wheel = dolly toward target.

**Shipped (D1/D2/D8):**
- Z-up turntable camera: `eye = target + d·(cos p·sin y, −cos p·cos y, sin p)`; orbit yaw-only/pitch-only, clamp ±89°; cursor-anchored exponential `zoom_at`; cursor-anchored pan; `pick_point` + ground-plane fallback; `F6`, double-click MMB, `F`, toolbar `Fit view` = fit all visible (even with a selection).
- `crates/app/src/nav.rs`: `NavPreset { Fusion360 (default), Blender, SolidWorks }` + pure `resolve_nav(preset, button, mods, dragged)` + per-preset hover hint/description; unknown serde values → `Fusion360`.
- **Default `Fusion 360` preset = the product owner's Fusion scheme**: **RMB drag = orbit** (pivot the scene, constrained Z-up turntable), **LMB = select / gizmo / rubber-band box select** (never camera), **MMB drag = zoom**, **wheel = zoom to cursor**, Shift+RMB or Shift+MMB drag = pan, Shift+MMB click = set orbit pivot, RMB click = no-op. (Autodesk's stock mapping — MMB pan, Shift+MMB orbit — is recorded in `research.md` as the future `Fusion 360 (stock)` preset.)
- **`Blender` preset**: MMB orbit, Shift+MMB pan, Ctrl+MMB zoom, wheel. **`SolidWorks` preset**: MMB orbit, Ctrl+MMB pan, Shift+MMB zoom, wheel. (`research.md` confirmed SolidWorks Shift+MMB drag zoom; Blender's stock wheel zoom is view-centre — Fettle applies cursor-anchored zoom in every preset, documented in `ux.md` line 25.)
- **`Edit ▸ Preferences…` → `Preferences` dialog**: `Navigation preset` dropdown (`Fusion 360` / `Blender` / `SolidWorks`), live gesture hint sentence, `Applies immediately.`, `Close` (Esc closes); persisted to `$XDG_CONFIG_HOME/fettle/settings.json` (`{"navigation_preset": "fusion"|"blender"|"solidworks"}`); missing/corrupt → Fusion 360 silently; `FettleApp::navigation_preset()` / `set_navigation_preset()` accessors; `AppOptions.settings_path`.
- LMB **rubber-band box select** (L→R enclosed, R→L crossing, Shift/Ctrl additive; gizmo-handle drag still wins); viewport hover hint reflects the active preset; camera drags call `ctx.request_repaint()`.

### 2. Frame rate (user: ~50 fps or less with a cube + cylinder; observed high 50s → low 20s while dragging)

**What the measurements show:**
- Offscreen GPU render was never the issue: `--perf` 2M tris mean 0.6 ms (baseline 0.639 → HEAD 0.6155 ms).
- Real-window loop is **vsync-locked to the display the window is on**: 60 Hz output → 60.2 fps; **200 Hz output → 199.7 fps** (interval p50 5.00 ms, p95 5.15 ms); CPU per frame ≈ 1.4 ms total (ui 0.21 ms + submit 0.08 ms + event loop). No real shortfall exists on this machine at HEAD.
- The "bottoming out at low 20s" was the **Diagnostics fps readout**: `fps()` was `1 / mean(last 30 frame intervals)` with **no idle filter** over on-demand frames — gaps between pointer events dragged the displayed number into the 20s–50s range while rendering was healthy.
- Fixed readout (D3): rolling mean of ≤30 intervals with `dt ≤ 250 ms`; `idle | {tris} tris | {n} objects` when no frame for 500 ms (with a 500 ms wake-up so it collapses back to `idle`); `{fps} fps · {ms:.1} ms | …` while continuously rendering; hover tooltip `Renderer: {adapter} ({backend})`.

**Instrumentation shipped (D4):** `--fps-probe <N>` (real-window continuous-repaint probe, self-closing, exit 0, honors `--open`), `--stats <path.json>` (`fettle.framestats/1`: header adapter/backend/device_type/driver/present_mode/desired_maximum_frame_latency/window_inner_size/native_pixels_per_point/scene_tris/objects/version/timestamp + summary frames/elapsed_s/fps_mean/interval p50-p95-p99-max/ui p50-p95-max/submit p50-p95-max/over_budget_pct, plus the `framestats:` stderr line), render knobs `--present-mode auto|fifo|mailbox|immediate`, `--frame-latency 1|2`, `--gpu <substr>`, `--no-software` (adapter selector per research.md). `make fps-probe` target (`PROBE_FRAMES`, `FPS_JSON`, `APP_ARGS`). Validator `tools/verify/phase3-fix1/check_framestats.py` (selftest 6/6, `--gate`).

## Rounds

| Round | What happened |
|---|---|
| R1 | Researcher memo `research.md` (154 lines: Fusion stock vs owner scheme, Blender, SolidWorks with citations; eframe/egui-wgpu 0.37 API notes incl. `SurfaceConfig` LOW_LATENCY default override, `native_adapter_selector` snippet compiled in scratch, wgpu 30 PresentMode table, Wayland frame-callback pacing, monitor refresh not exposed). UX patched `ux.md` 147→178 lines: new nav spec, preset table, 3 hover hints, Preferences dialog, Diagnostics copy, **checks 29–40**; R1b sync footnote after research landed. Engineer commits `40b39ae` (A) + `c51b09d` (B1): 110 tests. Tester fixture `boxcyl.fettle`, `check_framestats.py`, harness cases `camera_nav`/`nav_presets`. Coordinator snapshot `6f63d6a`. |
| R2 | Tester at `6f63d6a`: **P3.1-A PASS** (`camera_nav` 26/26, `nav_presets` 19/19), **P3.1-B PASS** (probe 199.66/199.69 fps on 200 Hz output, p50 5.0 ms; knobs, `make fps-probe`, Diagnostics strings), **P3.1-C PASS** (110 tests, harness regressions, Phase 2 scripts 13/13 289/289, bench regression PASS, perf 0.6155 ms). UX: **12/12 PASS** on checks 29–40 (after 2 cap-hits on its own label queries — 30 closed on retry; 40 cross-referenced to tester C40 on the same build). |

## Residuals (non-gate)

- **User field probe pending:** window FPS now reads correctly; ask the user to run `make fps-probe APP_ARGS="--open tools/verify/phase3-fix1/boxcyl.fettle"` (or just use the app and watch Diagnostics) on their usual display. Expected: ≈ display refresh (60 on the 60 Hz output, ≈200 on the 200 Hz output) while rendering, `idle` when still. Any lower number would come with `framestats:` / header evidence to act on.
- Monitor refresh is not exposed by eframe 0.37 (research.md) → `--stats` reports achieved fps + window size + scale; the 60/200 Hz attribution comes from `kscreen-doctor` + measured fps.
- Tester's probes opened on the 200 Hz output (DP-1); the 60 Hz path at HEAD is corroborated by the coordinator's 300-frame probe (60.2 fps) and the engineer's 600-frame probe (60.1 fps), not by an independent 600-frame tester run (baseline pre-fix smoke 600 = 10.555 s confirms the same 60 Hz cap).
- UX: rubber-band rectangle painting not screenshot-captured (selection results verified via camera/selection state); p31rev label-tree limitation for check 40 (PASS-by-cross-reference); AccessKit note — `Navigation preset` is a labelled dropdown menu button (label `Navigation preset` + current-value button + options `Fusion 360`/`Blender`/`SolidWorks`), not a literal ComboBox role; `ux-delta.md` records acceptance.
- Engineer question settled: dropdown role accepted (UX wording note in `ux-delta.md`).
- Carried from Phase 3: human 10-tester usability study (beta), iGPU 60 fps benchmark (no iGPU Vulkan device on this box); future extras listed in `ux.md` line 25 (Fusion stock preset, Blender Home/NumpadPeriod + Alt+MMB pivot, SolidWorks Spacebar / Zoom to Area, RMB context menu, ViewCube/ortho/Look At).

## Decision

**PASS — Phase 3.1 closed at `6f63d6a`.** The two field issues are corrected: navigation is now the user's Fusion 360 scheme by default (LMB reserved for selection/tools; RMB pivot; MMB/wheel zoom; Z-up turntable pivot fixed; Blender & SolidWorks presets in `Edit ▸ Preferences…`), and the frame-rate concern is resolved by evidence (window vsync at display refresh: 60.2 fps @60 Hz, 199.7 fps @200 Hz; GPU 0.62 ms @2M tris; CPU ~1.4 ms/frame) plus a corrected, trustworthy Diagnostics readout and a reusable `--fps-probe`/`--stats` instrument.
