# winit Upgrade Plan — Wayland Drag-and-Drop Support (Stable Target)

**Goal:** Upgrade winit from 0.30.13 to a stable version that supports external file drag-and-drop on native Wayland, enabling Fettle's drag-and-drop feature on Wayland sessions without requiring XWayland.

## Current State

- **winit version:** 0.30.13 (Cargo.lock, fixed; part of egui 0.37 / eframe 0.37.0)
- **Wayland DnD status:** No external drag-and-drop events on native Wayland — the winit `platform_impl/linux/wayland/` backend contains zero `DroppedFile`/`HoveredFile`/`wl_data_device` code. Events exist only on Windows, macOS, and X11.
- **Upstream status:** PR #4729 (backport of Wayland DnD to 0.30.x) is **open and unmerged**; the new API landed in winit 0.31.0-beta.5 (merged PR #4571) via the `winit-wayland` crate, but egui 0.37 pins winit 0.30 and cannot consume the new API. The stable 0.31.0 release timeline is uncertain but is the target.
- **KDE reality:** On KDE Plasma Wayland, drags from Dolphin reach Fettle only through the XWayland bridge (`env -u WAYLAND_DISPLAY fettle-app`), not via the native Wayland backend.

## Target Version

- **winit 0.31.0 (stable)** — once the 0.31.0 stable release is available, targeting this version for native Wayland DnD support.
  - The beta 0.31.0-beta.5 (Dec 2026) introduced the API via PR #4571, but the stable release is the appropriate target for production code.
  - If 0.31.0 is not yet available at the time of planning, the plan should target the first stable `0.x` release that includes the Wayland DnD API (currently expected to be 0.31.0, with the backport PR #4729 potentially providing a 0.30.x alternative if merged).
- **egui/eframe impact:** egui 0.37 pins winit 0.30, so an egui/eframe version bump may also be required, or pinning to a 0.31-compatible egui fork. The memo confirms egui 0.37 does not yet consume the new winit-wayland API. If the stable winit 0.31.0 is not yet compatible with the current egui, the plan should note the compatibility blocker and propose a coordinated upgrade timeline.
- **KDE reality:** On KDE Plasma Wayland, drags from Dolphin reach Fettle only through the XWayland bridge (`env -u WAYLAND_DISPLAY fettle-app`), not via the native Wayland backend. This remains the interim solution until native Wayland DnD is stable.

## Code Changes Required

### 1. Cargo.lock / Cargo.toml

- Update `winit` version requirement from `=0.30.13` to `=0.31.0` (or the stable `0.x` version that includes the Wayland DnD API; pin to the exact semver matching the stable release).
- Add `winit-wayland` crate if not already a transitive dependency (it's brought in by the winit build configuration for Wayland support).
- Ensure `backends` configuration still includes Vulkan/Metal/DX12/GL as before.

### 2. Drag-and-drop event handling

- Replace the current `RawInput::dropped_files` / `hovered_files` handling (which on winit 0.30 only works on X11/Windows/macOS) with the new winit 0.31 API:
  - `WindowEvent::DroppedFile` / `HoveredFile` events emitted from the winit 0.31 backend (both X11 and Wayland backends).
  - Map these to egui's `RawInput::{dropped_files, hovered_files}` as before — the trait handle pattern (`DroppedFile` impl) remains the same, but the source events now arrive on Wayland naturally.
- No changes needed to the app's drop classification/semantics (already abstracted via `classify_dropped_paths`).

### 2.5 egui / eframe compatibility

- Verify that the installed egui/eframe versions (0.37.x) can consume the new winit 0.31 events.
- If egui 0.37 does not forward the new events, consider upgrading egui/eframe to versions that pin winit 0.31 (e.g., egui 0.38+ or a patched 0.37), or plan the upgrade as a coordinated effort.
- If the stable winit 0.31.0 is not yet compatible with the current egui, the plan should note the compatibility blocker and propose a coordinated upgrade timeline.

### 3. Testing

- Add harness cases that simulate `WindowEvent::DroppedFile` / `HoveredFile` via the new API and verify the app processes them through the real `show()` path (same as the existing `drag_drop_*` test suite).
- On a native Wayland session (or XWayland via `env -u WAYLAND_DISPLAY`), verify drops from the file manager register and import correctly.
- Regression: ensure existing X11/Windows/macOS drop behaviour is unchanged.

## Risks & Mitigations

- **Risk:** winit 0.31.0 stable may not be available when needed; the beta 0.31.0-beta.5 may remain the only version with the API for an extended period.
  - **Mitigation:** Monitor the winit repo for the stable release; if the beta must be used, add a feature flag to toggle between the beta API and the old X11-only path, with a clear deprecation path to the stable release.
- **Risk:** egui 0.37 may not forward the new events.
  - **Mitigation:** Plan an egui upgrade alongside, or add a feature flag to fall back to the X11-only path until the upgrade is ready.
- **Risk:** KDE Wayland XWayland bridge behaviour may differ from upstream.
  - **Mitigation:** Test on the target hardware (KDE Plasma 6.8+ with winit 0.31); the memo already confirmed the KWin xwl bridge works for X11 DnD.

## Timeline

- **Q1 2025 (or when winit 0.31.0 stable releases):** Upgrade winit to the stable 0.31.0 version and upgrade egui/eframe if needed.
- **Q1 2025:** Add harness cases and integrate the new DnD path.
- **Q2 2025:** Test on native Wayland hardware; verify X11/Windows/macOS regression.
- **Post-release:** Monitor CI and user feedback; once winit 0.31.0 stabilises, the native Wayland DnD will "just work" and the XWayland guidance can be deprecated.

## Owner Decision

- **Phase 3.4 release is not blocked** on this upgrade — the XWayland workaround (`env -u WAYLAND_DISPLAY fettle-app`) is already documented and works today.
- **Schedule the winit upgrade** as a tracked item for Phase 4 or later, with the above plan. The current feature set (X11/Windows/macOS drops + native-Wayland fallback guidance) is considered complete for Phase 3.4.

## Risks & Open Questions

- **winit 0.31.0 stable availability:** If the stable release is delayed significantly, the plan should fallback to using the beta 0.31.0-beta.5 with a prominent caveat, or remain on 0.30.13 with the XWayland guidance indefinitely.
- **egui compatibility:** The exact egine version needed to forward winit 0.31 events is uncertain; this should be verified when the upgrade is attempted.
- **KDE-specific behaviour:** The KWin xwl bridge may have quirks that differ from upstream; testing on actual KDE hardware is essential.

## Decision

- **Phase 3.4 is complete** with the XWayland guidance and all G1–G4 PASS; no winit upgrade is required for the current release.
- **The winit upgrade plan is a future item** (Phase 4+) to be triggered when the stable winit 0.31.0 release is available and verified, or when the team decides the XWayland guidance is no longer acceptable for the user base.
