# Phase 3.5 — Bug Fix: Invert-Pan Toggle — CHARTER

**Date:** 2026-12-21 · **Baseline:** `6abf4c6` (Phase 3.4 PASS, pushed) · **Report:** `docs/phase3-fix5/PHASE3_5_REPORT.md` (pending)

## Owner report: "We added the option to invert the up/down mouse behavior for panning the camera, but whether I have that toggled on or off the behavior remains the same when I'm trying to right mouse button and move the camera up and down. We need to make sure that invert behavior works."

## Owner decision (2026-12-21, after the H2 findings)

- **D8 (new ruling):** the invert preference governs **"whichever is the up/down plane as I move the mouse up and down"** — i.e. the **single existing toggle** flips the vertical direction of **both pan and orbit** (plain RMB orbit included). Zoom (drag/wheel) is not a directional up/down camera motion and stays unaffected.
- The owner confirmed they were dragging **plain RMB** (orbit) — hence the pan-only toggle appeared inert to them.
- Label/copy must reflect the wider scope (UX decides the exact wording; settings key `invert_pan` stays for compatibility). Default stays **on** (inverted).

## Known code facts (coordinator recon)

- Pan call site (`crates/app/src/lib.rs` ~4617-4621, inside the nav-drag handling):
  ```rust
  NavAction::Pan => {
      // D1: vertical pan is inverted by default (preference).
      let dy = if self.invert_pan { -delta.y } else { delta.y };
      self.camera.pan(delta.x, dy, rect.height());
  }
  ```
  This is the **only** `camera.pan(` call site in the app.
- Preferences checkbox (~5555-5558): `let mut invert = self.invert_pan; if ui.checkbox(&mut invert, "Invert pan (up-down)").changed() { self.set_invert_pan(invert); }` — `set_invert_pan` (lib.rs ~960) sets `self.invert_pan` and persists via `save_app_settings()`.
- Preset bindings (`crates/app/src/nav.rs` ~124-163): **Fusion360** — RMB: Shift→Pan, else **Orbit**; MMB: Shift→Pan, else ZoomDrag. **Blender** — MMB only (Shift→Pan, Ctrl→ZoomDrag, else Orbit). **SolidWorks** — MMB only (Ctrl→Pan, Shift→ZoomDrag, else Orbit). **Plain RMB is Orbit in every preset — the invert-pan preference does not (and should not, per D1) affect orbit.**
- Existing harness case `pan_invert_toggle` (9/9 at Phase 3.2/3.3/3.4) verified both Shift+RMB and Shift+MMB moving along −up by default and flipping when the setting is unchecked — **but it flips the setting by editing `settings.json` + reload, NOT by clicking the checkbox live.** The live checkbox→pan path has never been harness-verified.

## Hypotheses to resolve (engineer + tester, empirically)

- **H1 — live-toggle bug:** the checkbox updates a different copy of the state than the pan site reads, or the change doesn't take effect until reload. Test: harness case that opens Preferences through the real dialog UI, **clicks the `Invert pan (up-down)` checkbox widget**, closes the dialog, then Shift+RMB and Shift+MMB pans — assert the vertical direction flips **without reload**.
- **H2 — gesture mismatch (expectation gap):** the owner drags **plain RMB** (Orbit in Fusion), which invert_pan correctly does not affect (D1 is pan-only). If H1 passes and H2 is the explanation, do NOT change behaviour unilaterally — the coordinator brings the product decision to the owner (extend the invert preference to orbit pitch vs. clarify the toggle's scope).
- **H3 — stale binary:** record the exact build the owner runs (ask coordinator); Flatpak/AppImage are pre-3.2 and lack the toggle entirely — if the owner sees the checkbox they are on a source build, but a rebuild after pulling may still be required.

## Gates

- **G1:** live-toggle harness case exists and passes: checkbox click through the real Preferences dialog flips Shift+RMB and Shift+MMB pan direction immediately (no reload), on the Fusion preset; corrupt/missing settings still fall back to inverted default.
- **G2:** root cause identified and quoted (H1/H2/H3) with evidence; if H1 → fix + regression tests; if H2 → findings + recommendation back to the owner (no unapproved behaviour change); if H3 → document.
- **G3:** no regressions — full workspace tests, fmt/clippy, existing harness group green (incl. `pan_invert_toggle`, `camera_nav`, `nav_presets`).

## Ownership & rails (unchanged)

- @software-engineer: `crates/**`; never edit `tools/verify/**`, `docs/**`; no push; no `unsafe`; clippy `-D warnings`; fmt; all tests green.
- @application-tester: `tools/verify/**` only; commit there; no multi-MB binaries.
- @coordinator: charter/status/team log/report; owner decisions; pushes from user-present turns.
- Every quoted number must come from a command actually run (quote it in EVIDENCE); no fabrication; no destructive commands; never write to `/run/media`.
