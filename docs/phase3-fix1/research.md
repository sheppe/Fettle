# Phase 3.1 Research Memo — Navigation presets & windowed frame-rate (Verified 2026-12-17)

Basis: vendor documentation (help.autodesk.com, docs.blender.org, help.solidworks.com), local crate sources in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/` (egui-0.37.0, eframe-0.37.0, egui-wgpu-0.37.0, egui-winit-0.37.0, winit-0.30.13, wgpu-types-30.0.2, wgpu-core-30.0.2) and Cargo.lock. `file:line` = registry path. Nothing below is guessed without a marker; UNCONFIRMED = not found in vendor docs.

## Part 1 — Vendor navigation defaults

### Presets table (authoritative; overrides plan §2.1 provisional rows)

| Preset | Orbit | Pan | Drag zoom | Wheel | Fit | Set-pivot | Source |
|---|---|---|---|---|---|---|---|
| **Fusion 360** *(owner scheme, shipped default)* | RMB drag (Z-up constrained turntable about `camera.target`) | Shift + RMB drag (also Shift + MMB drag) | MMB drag (vertical, cursor-anchored) | zoom to cursor | F6 / double-click MMB / F / toolbar | Shift + MMB click | CHARTER D1; plan §0.1 item 3, §2.1 |
| **Fusion 360 (stock)** *(future preset)* | Shift + MMB drag (Constrained orbit default; orbit around point = Shift + Click + MMB at point) | MMB drag | Ctrl + Shift + MMB drag | roll MMB (cursor-centric) | F6; double-click MMB | Shift + Click + MMB | Autodesk Help GUID-F0491540; GS-PREFS-SETTINGS; "Work with Fusion preferences" (GUID-878489CD); Fusion blog 2026 |
| **Blender** *(2.8+ default keymap)* | MMB drag (Turntable; Alt + MMB click = point of interest) | Shift + MMB drag (also Shift + wheel vertical; Ctrl + Numpad 2/4/6/8) | Ctrl + MMB drag (Zoom; Shift + Ctrl + MMB = Dolly) | wheel — **default zooms to view centre** ("Zoom to Mouse Position" pref OFF by default) | Home (Frame All); NumpadPeriod (Frame Selected); Zoom Region Shift + B | Alt + MMB click a point | docs.blender.org manual Navigation + Preferences/Navigation; blender issue #126064 / PR #126130 |
| **SolidWorks** | MMB drag (middle-click vertex/edge/face then middle-drag rotates about it; Alt + MMB drag = roll parallel to viewing plane) | Ctrl + MMB drag (also Ctrl + arrows) | Shift + MMB drag ("zooms in and out about the screen center") | wheel = zoom to pointer (cursor-centric); Shift + wheel accelerated; Z / Shift+Z zoom out/in | F (Zoom to Fit); double-click MMB = Zoom to Fit (secondary source) | Middle-click vertex/edge/face then middle-drag | help.solidworks.com: c_time_saving_keyboard_shortcuts, t_rotate_view, Zoom In/Out, r_Middle_Mouse_Button, t_zoom_to_area; blog 2009; solidworksclub.com |

Notes:
- **Fusion 360 (stock) vs owner preset**: Autodesk's stock-install Fusion mouse setup is Pan = MMB, Orbit = Shift+MMB, Zoom = wheel or Ctrl+Shift+MMB, Zoom to Fit = F6 (also double-click wheel), Orbit around point = Shift+Click+MMB; Preferences ▸ General offers Mouse setup presets `Fusion (default), Alias, Inventor, PowerMill, SOLIDWORKS, Tinkercad` and a `Default Orbit type` (Constrained default / Free) — Constrained keeps the model upright (Autodesk University "11 Fusion 360 Tips & Tricks": out-of-the-box is Constrained Orbit). The shipped `Fusion 360` preset is the product owner's configuration (CHARTER D1: RMB-drag orbit, LMB select/tools, MMB-drag + wheel zoom, Shift+drag pan, Shift+MMB click pivot) — **not** Autodesk stock; the table row above records the vendor binding for the future `Fusion 360 (stock)` preset.
- **Orbit drag direction**: neither Autodesk, Blender nor SolidWorks documents whether drag-right rotates the model right or the camera left; all three are UNCONFIRMED from vendor docs. Keep plan §2.1's sign convention (`yaw -= dx·k`, `pitch -= dy·k` with screen-dy negative upward) pinned by the invariant tests; UX tunes feel.
- **Blender**: LMB select / LMB drag box-select, RMB context menu (2.8+ default keymap; not part of the camera table). RMB cancels zoom/orbit in Blender (manual) — Fettle keeps RMB click = nothing (D7).
- **SolidWorks extras**: Spacebar opens View Selector / Orientation dialog (Ctrl+Spacebar opens View Selector); Zoom to Area = menu/toolbar `View ▸ Modify ▸ Zoom to Area` (no default key in the Selected Keyboard Shortcuts page); Alt + MMB drag rolls parallel to screen; Ctrl+arrow pans; middle-click a face/edge/vertex then middle-drag rotates about it.

### Corrections vs plan §2.1 (explicit)

1. **Fusion 360 (stock) drag zoom** = **Ctrl + Shift + MMB drag** (Fusion Help preset list: "Zoom: Roll the middle mouse button or Ctrl + Shift + middle mouse button") — was missing in plan §2.1.
2. **Fusion 360 (stock) Fit** = F6 **and** double-click MMB (Fusion blog 2026 + quick-tip blog) — plan had F6/double-click for the owner preset only; stock row should list both.
3. **Blender Fit** = Home (Frame All) **and** NumpadPeriod (Frame Selected) — confirms "Home if cheap"; add NumpadPeriod alias. Fettle's universal F6/F/toolbar stays extra (D2).
4. **Blender default wheel zoom is NOT cursor-centric**: the manual says `Zoom to Mouse Position` switches zoom focus from the 2D window centre to the pointer; Blender ships that pref **off** (blender issue #126064: "they're off by default"; PR #126130 to enable was closed). Fettle's universal zoom-to-cursor wheel is a deliberate Fettle behaviour in every preset — document it rather than calling it Blender stock.
5. **Blender set-pivot** vendor binding = **Alt + MMB click** a point (manual: "Clicking a point with Alt-MMB will make it the point of interest"); Fettle's universal Shift+MMB click remains (D2); optionally add Alt+MMB in the Blender preset later.
6. **SolidWorks drag zoom confirmed** = Shift + MMB drag, and the official help says "about the screen center" (not cursor-anchored); SolidWorks **wheel** is "zoom to the position of the pointer" (cursor-centric) — plan's "zoom to cursor" wheel is correct for SolidWorks.
7. **SolidWorks Fit** = **F** confirmed; double-click MMB = Zoom to Fit is a secondary source (solidworksclub.com; not on the official Selected Keyboard Shortcuts page) → mark secondary. **Zoom to Area has no default key** in the official shortcut page (menu/toolbar only).
8. No vendor doc specifies SolidWorks/Blender/Fusion orbit direction; plan's direction note stays as Fettle convention (UNCONFIRMED vendor).

### a) Fusion 360 details

- Stock shortcut reference (help.autodesk.com/view/fusion360/ENU/?guid=GUID-F0491540-0324-470A-B651-2238D0EFAC30): Pan = Hold MMB; Zoom = Roll MMB; Orbit = Hold Shift+MMB; Orbit around point = Hold Shift+Click+MMB; Zoom to Fit = F6.
- Autodesk blog "Understanding Fusion navigation and preferences" (2026-03-16): defaults Pan MMB, Orbit Shift+MMB, Zoom wheel, Zoom to Fit double-click mouse wheel.
- Preferences (help.autodesk.com GUID-878489CD, GS-PREFS-SETTINGS): Mouse setup pan/zoom/orbit presets; Default Orbit type Constrained/Free; Reverse zoom direction; Enable camera pivot. Fusion preset: Zoom roll MMB or Ctrl+Shift+MMB; Pan MMB; Orbit Shift+MMB. SolidWorks preset inside Fusion: Zoom Shift+roll MMB; Pan Ctrl+MMB; Orbit MMB. Tinkercad: Zoom roll MMB or Ctrl+Shift+MMB; Pan MMB; Orbit RMB.
- Zoom is cursor-centric (fusion-guide.vercel.app/docs/01-getting-started/viewcube-and-navigation — third-party guide, secondary).

### b) Blender details (docs.blender.org/manual/en/latest/editors/3dview/navigate/navigation.html, .../editors/preferences/navigation.html)

- Orbit: Shortcut `MMB` — "Rotate the view around the point of interest by clicking and dragging MMB"; Alt-MMB click sets point of interest; Alt-MMB drag axis-aligns; Numpad 4/6/8/2 discrete steps. Orbit Method pref: Turntable (horizon horizontal) / Trackball; Turntable is the documented default (manual lists Turntable first; geturna.com guide "Turntable, the default").
- Pan: `Shift-MMB` drag (also `Shift-WheelUp/Down` vertical; `Ctrl-Numpad2/4/6/8`). Zoom: "rolling the Wheel or dragging with Ctrl-MMB"; Numpad +/- discrete; `Shift-B` Zoom Region (LMB drag); `Shift-Ctrl-MMB` Dolly.
- Frame All = `Home`; Frame Selected = `NumpadPeriod`; View ▸ Frame Last Stroke also NumpadPeriod in paint modes.
- Preferences ▸ Navigation: Orbit Method, Orbit Around Selection (default off — issue #126064), Zoom to Mouse Position (default off — issue #126064 / closed PR #126130), Invert Zoom Direction, Zoom Axis/Vertical/Horizontal. Default wheel zooms to window centre, not cursor.

### c) SolidWorks details (help.solidworks.com/2026/english/... )

- Selected Keyboard Shortcuts (c_time_saving_keyboard_shortcuts.htm): Ctrl + drag MMB = Pan a model; Shift + drag MMB = "Zooms the model in and out about the screen center"; Alt + drag MMB = rotate model parallel to viewing plane; F = Zoom to fit; Shift+Z zoom in / Z zoom out; Ctrl+arrow keys pan; Shift+arrow keys rotate 90°; Spacebar = View Selector + Orientation dialog; Ctrl+Spacebar = View Selector; Alt+click shows hidden body.
- Rotate View (t_rotate_view.htm): middle-button drag rotates; middle-click a vertex/edge/face then middle-drag rotates about it; arrow keys rotate; View ▸ Modify ▸ Rotate with LMB drag is the explicit tool (not default LMB).
- Zoom In/Out (t_zoom_in_out.htm): Shift + drag MMB; mouse wheel zooms to pointer ("keep the pointer on the area where you want to zoom"); Shift + wheel accelerated; Z / Shift+Z keyboard.
- Middle Mouse Button Functions (r_Middle_Mouse_Button.htm): Rotate View = drag MMB; Pan = Ctrl + drag MMB; Zoom In/Out = Shift + drag MMB; wheel = zoom to pointer (or View ▸ Modify ▸ Zoom About Screen Center).
- Zoom to Area (t_zoom_to_area.htm): toolbar/View ▸ Modify ▸ Zoom to Area then drag a box; no default key in official Selected Shortcuts.
- Double-click MMB = Zoom to Fit and double-click MMB context = "normal to" are widely documented but secondary (solidworksclub.com).
- Middle-drag rotate pivots about selection/centroid; if model partly off-screen SolidWorks auto-picks a visible geometry point (SolidWorks blog 2009, secondary).

## Part 2 — Technical memo: eframe 0.37 / egui-wgpu 0.37 / wgpu 30

All paths below relative to `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`. Cargo.lock: winit 0.30.13, eframe 0.37.0, egui-wgpu 0.37.0, wgpu 30.0.2.

### 2.1 Configuring the windowed renderer (`NativeOptions.wgpu_options`)

- `eframe::NativeOptions.wgpu_options: egui_wgpu::WgpuConfiguration` — `eframe-0.37.0/src/epi.rs:378` (also `:537` WebOptions). `NativeOptions` hooks `event_loop_builder` / `window_builder` are `epi.rs:354-363` (creation time only).
- `WgpuConfiguration { surface: SurfaceConfig, wgpu_setup: WgpuSetup, on_surface_status: Arc<dyn Fn(&wgpu::CurrentSurfaceTexture) -> SurfaceErrorAction + Send + Sync> }` — `egui-wgpu-0.37.0/src/lib.rs:326-340`; `with_surface_config()` `:375-379`; `Default` = `SurfaceConfig::HIGH_THROUGHPUT` + `WgpuSetup::without_display_handle()` `:382-386`.
- `SurfaceConfig { present_mode: wgpu::PresentMode, desired_maximum_frame_latency: Option<u32> }` — `egui-wgpu-0.37.0/src/lib.rs:69-81`; `None` → wgpu default (currently 2) `:77-79`. Constants: `LOW_LATENCY = { AutoVsync, Some(1) }` `:85-92`; `HIGH_THROUGHPUT = { AutoVsync, Some(2) }` `:97-100`. **eframe's `NativeOptions::default()` overrides `WgpuConfiguration::default()` with `SurfaceConfig::LOW_LATENCY`** — `eframe-0.37.0/src/epi.rs:490-492` (so an app that leaves `wgpu_options` alone gets AutoVsync + latency 1; confirmed in Phase 3 smoke: `surface_config=Some((AutoVsync, Some(1)))`).
- `WgpuSetup::CreateNew(WgpuSetupCreateNew)` — `egui-wgpu-0.37.0/src/setup.rs:43-58`. `WgpuSetupCreateNew` fields `setup.rs:172-207`: `instance_descriptor: wgpu::InstanceDescriptor`, `display_handle: Option<Box<dyn EguiDisplayHandle>>`, `power_preference: wgpu::PowerPreference`, `native_adapter_selector: Option<NativeAdapterSelectorMethod>`, `device_descriptor: Arc<dyn Fn(&wgpu::Adapter) -> wgpu::DeviceDescriptor<'static> + Send + Sync>`. Defaults (`WgpuSetupCreateNew::without_display_handle()`, `setup.rs:240-265`): `backends = Backends::from_env().unwrap_or(PRIMARY | GL)` `:245-247`; `power_preference = PowerPreference::from_env().unwrap_or(HighPerformance)` `:255-256`; `native_adapter_selector: None` `:258`; env vars also `WGPU_BACKEND`, `WGPU_POWER_PREF` (docs `setup.rs:48-56`). `WgpuSetupExisting { instance, adapter, device, queue }` (`setup.rs:322-333`) is the alternative if you create the instance/adapter yourself.
- **Selector signature** — `setup.rs:154-158`: `pub type NativeAdapterSelectorMethod = Arc<dyn Fn(&[wgpu::Adapter], Option<&wgpu::Surface<'_>>) -> Result<wgpu::Adapter, String> + Send + Sync>`. Called with all adapters enumerated from the configured backends plus the optional compatible surface (`egui-wgpu-0.37.0/src/lib.rs:204-236`); when set, `power_preference` is ignored (`setup.rs:198-203`); the returned adapter must be surface-compatible (use `Adapter::is_surface_supported(&surface) -> bool`, `wgpu-30.0.2/src/api/adapter.rs:154-156`).
- Working selector snippet — **compiled and run** in scratch crate `p3api` (`src/bin/sel.rs`, egui-wgpu 0.37.0 + wgpu 30.0.2): printed `cfg ok: surface=SurfaceConfig { present_mode: AutoVsync, desired_maximum_frame_latency: Some(1) }` and with `gpu_substr="rtx", no_software=true` the selector picked `NVIDIA GeForce RTX 3060 Ti (DiscreteGpu)`:

```rust
use std::sync::Arc;
use egui_wgpu::{SurfaceConfig, WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};

fn build_wgpu_options(
    present_mode: wgpu::PresentMode,
    latency: Option<u32>,
    gpu_substr: Option<String>,
    no_software: bool,
) -> WgpuConfiguration {
    let selector: egui_wgpu::NativeAdapterSelectorMethod = Arc::new(move |adapters, surface| {
        let mut cands: Vec<&wgpu::Adapter> = adapters.iter()
            .filter(|a| {
                let info = a.get_info();
                if no_software && info.device_type == wgpu::DeviceType::Cpu { return false; }
                match &gpu_substr {
                    Some(sub) => info.name.to_lowercase().contains(&sub.to_lowercase()),
                    None => true,
                }
            })
            .filter(|a| surface.map_or(true, |s| a.is_surface_supported(s)))
            .collect();
        cands.sort_by_key(|a| match a.get_info().device_type {
            wgpu::DeviceType::DiscreteGpu => 0,
            wgpu::DeviceType::IntegratedGpu => 1,
            wgpu::DeviceType::VirtualGpu => 2,
            wgpu::DeviceType::Cpu => 4,
            _ => 3,
        });
        cands.first().map(|a| (*a).clone()).ok_or_else(|| "no suitable wgpu adapter".to_owned())
    });
    WgpuConfiguration {
        surface: SurfaceConfig { present_mode, desired_maximum_frame_latency: latency },
        wgpu_setup: WgpuSetup::CreateNew(WgpuSetupCreateNew {
            native_adapter_selector: Some(selector),
            ..WgpuSetupCreateNew::without_display_handle()
        }),
        ..Default::default()
    }
}
// options.wgpu_options = build_wgpu_options(present_mode, latency, gpu, no_software);
```

  `wgpu::DeviceType` variants: `Other, IntegratedGpu, DiscreteGpu, VirtualGpu, Cpu` (`wgpu-types-30.0.2/src/adapter.rs:105-116`); `Adapter::get_info()` returns `name, backend, device_type, driver` (used by eframe `RenderState.adapter`, `egui-wgpu-0.37.0/src/lib.rs:107`). `RenderState.available_adapters: Vec<wgpu::Adapter>` is also exposed (`egui-wgpu-0.37.0/src/lib.rs:110-116`).
- **PresentMode in wgpu 30** (`wgpu-types-30.0.2/src/surface.rs:28-105`):
  - `AutoVsync` (`:35`) = first supported of **FifoRelaxed → Fifo**; supported everywhere. `AutoNoVsync` (`:44`) = first supported of **Immediate → Mailbox → Fifo**.
  - `Fifo` (`:64`, default) — queue ~3 frames, pops at vblank, no tearing, all platforms; `Surface::get_current_texture()` blocks when queue full (`:46-60`).
  - `FifoRelaxed` (`:82`) — adaptive vsync, "Supported on: AMD on Vulkan" (`:78`).
  - `Immediate` (`:91`) — no queue, tearing possible, "Supported on: Most platforms except older DX12 and Wayland" (`:89`).
  - `Mailbox` (`:104`) — single-frame queue, replaces pending frame, "Supported on: DX12 on Windows 10, NVidia on Vulkan and Wayland on Vulkan" (`:102`).
  - Resolution happens in wgpu-core: `if !caps.present_modes.contains(&present_mode)` then AutoVsync → `[FifoRelaxed, Fifo]`, AutoNoVsync → `[Immediate, Mailbox, Fifo]`; an **explicit** `Fifo/Mailbox/Immediate` not in caps returns `UnsupportedPresentMode` error — `wgpu-core-30.0.2/src/device/surface_config.rs:61-102` (log line "Automatically choosing presentation mode by rule …" `:93-96`). So query `surface.get_capabilities(&adapter).present_modes` at runtime; on this machine (NVIDIA Vulkan/Wayland) FIFO + Mailbox are expected (mailbox doc `:102`), Immediate is Wayland-questionable per doc `:89` — treat knob failures as clean errors/fallbacks, not panics.
- **desired_maximum_frame_latency** (`wgpu-types-30.0.2/src/surface.rs:933-967`): `SurfaceConfiguration.desired_maximum_frame_latency: u32`. Vulkan: swapchain frames = `latency + 1`, clamped (`:953-955`); Vulkan/Metal + Mailbox: "If this is set to `2`, limits framerate to `2 * Monitor Hz` fps. `3` or higher is unlimited" (`:962-966`); DX12 + Mailbox limits to `latency * Monitor Hz`; OpenGL ignored (`:959`). Guidance in doc: 1 = lowest latency (single refresh for CPU+GPU), 2 = balance, 3+ = throughput (`:940-950`). **Not a compositor frame-callback control on Wayland** (see 2.2).
- Surface configure path: `egui-wgpu-0.37.0/src/winit.rs:107-154` — builds `wgpu::SurfaceConfiguration` from `surface.get_default_config(...)`, overrides `present_mode` from `SurfaceConfig`, overrides latency only if `Some` (macOS resize forces ≥2); runtime-mutable via `Frame::wgpu_surface_config()`/`set_surface_config` (`winit.rs:95-106`, `eframe-0.37.0/src/native/wgpu_integration.rs:800-801`).

### 2.2 Frame pacing on Linux/Wayland (winit 0.30.13)

- Continuous `ctx.request_repaint()` → eframe asks winit for `request_redraw()`; eframe comment `eframe-0.37.0/src/native/run.rs:224-232`: "Don't switch to ControlFlow::Poll here. `request_redraw` is enough to wake the event loop, and on Wayland the `RedrawRequested` event is only delivered once the compositor sends a frame callback. Polling in the meantime busy-loops a whole CPU core."
- Mechanism: after presenting, egui-wgpu calls `window.pre_present_notify()` (`egui-wgpu-0.37.0/src/winit.rs:787`), which requests a `wl_surface.frame` callback (`winit-0.30.13/src/platform_impl/linux/wayland/window/mod.rs:301-303`); winit's `FrameCallbackState` doc (`.../wayland/window/state.rs:1187-1198`): `Requested` = "the frame callback was requested, but not yet arrived, the redraw events are throttled". The Wayland event loop withholds `RedrawRequested` while the callback is pending (`.../wayland/event_loop/mod.rs:486-495`). Same statement in eframe's glow comment: "On Wayland this makes winit hold back the next `RedrawRequested` until the compositor sends a frame callback. That is our frame pacing there" (`eframe-0.37.0/src/native/glow_integration.rs:944-946`).
- Consequence: **continuous repaint on native Wayland is paced by the compositor's frame callbacks**, normally the refresh rate of the output the window is on. 60 Hz output → ~60 fps ceiling; 200 Hz output → up to ~200 fps if each frame completes within the ~5 ms budget. This explains the Phase 3 observation (600 frames ≈ 10.5 s = 16.7 ms) and the user's "high 50s" ceiling.
- `desired_maximum_frame_latency` only controls the Vulkan swapchain image count (`latency + 1`, wgpu-types `:953-955`); it does not raise the compositor callback rate. With FIFO, `present`/`get_current_texture` blocks when the swapchain is full (`PresentMode::Fifo` doc, `wgpu-types-30.0.2/src/surface.rs:51-53`), which caps at vblank. Lower latency (1) reduces latency, not the Hz ceiling. eframe measures the time spent in `queue.present()` as `vsync_secs` and subtracts it from `cpu_usage` (`egui-wgpu-0.37.0/src/winit.rs:786-792`; `eframe-0.37.0/src/native/wgpu_integration.rs:901`).
- Hidden/occluded caveat: if the compositor withholds frame callbacks (covered/hidden window), eframe's `MISSED_REDRAW_TIMEOUT = 250 ms` only runs `App::logic` without painting (`eframe-0.37.0/src/native/run.rs:29-36`, `:266-283`) — an occluded `--fps-probe` would look like ~4 fps logic-only; keep the probe window visible/foreground.
- KWin / multi-output: frame callbacks are per output (KWin MR 7713, 2025-06: "restrict frame callbacks based on the output rather than geometry" — prevents double callbacks for cloned outputs and zero callbacks off-screen; invent.kde.org/plasma/kwin/-/merge_requests/7713). Historical context: X11/compositing was throttled to the lowest refresh across monitors; Wayland RenderLoop is per-output since Plasma 5.21/5.22 (blog.vladzahorodnii.com/2020/12/10/compositing-scheduling-in-kwin-past-now-and-future/). Therefore: window on the 60 Hz primary → 60 fps cap (healthy); move to the 200 Hz output for up to 200 fps. If a probe shows ~30 fps with ~33 ms intervals while ui/submit are small, suspect missed frame callbacks/occlusion or an explicit present mode like Mailbox+latency interplay, not CPU.
- XWayland vs native Wayland: XWayland has no `wl_surface.frame` callbacks (app uses X11 swap/present path; pacing comes from the compositor's XWayland presentation/vsync). Behaviour on this KWin setup UNVERIFIED in this round — the B2 decision tree compares Wayland vs `WAYLAND_DISPLAY` unset. Native Wayland is what the app uses (`WAYLAND_DISPLAY=wayland-1`).
- Wayland protocol note (quoted in wgpu issue #2375, gfx-rs/wgpu#2375): frame callbacks "very explicitly do not indicate vsync, they are guaranteed to fire at a time that would give the application the most time to render before the next vblank… usually fire at display refresh rate, however they are throttled as the Wayland compositor sees fit."

### 2.3 Monitor refresh rate / scale access in eframe 0.37

- `egui::ViewportInfo` (`egui-0.37.0/src/data/input/viewport_info.rs:28-80`) exposes `native_pixels_per_point: Option<f32>` `:43`, `monitor_size: Option<Vec2>` (in egui points) `:46`, `inner_rect`/`outer_rect` (always `None` on Wayland, doc `:56-66`), `minimized`/`maximized`/`fullscreen`/`focused`. **No refresh rate field.**
- egui-winit fills `monitor_size` from `window.current_monitor().size().to_logical(...)` and `native_pixels_per_point` from `window.scale_factor()` (`egui-winit-0.37.0/src/lib.rs:1485-1498`).
- `winit::monitor::MonitorHandle::refresh_rate_millihertz() -> Option<u32>` exists (`winit-0.30.13/src/monitor.rs:137-139`) and `Window::current_monitor()` (`winit-0.30.13/src/window.rs:1587`), **but eframe does not expose the winit `Window`/`MonitorHandle` to the app**: `CreationContext.window` is `pub(crate)` (`eframe-0.37.0/src/epi.rs:87-89`); `IntegrationInfo` has only `cpu_usage` (`epi.rs:1040-1053`); `NativeOptions::{event_loop_builder, window_builder}` run at creation only (`epi.rs:354-363`).
- Conclusion: refresh rate is **not cleanly readable from inside `App::ui`**. `--stats` should report achieved fps + `monitor_size` (logical points) + `native_pixels_per_point` + present_mode/desired latency + adapter; the display Hz can only be inferred from achieved intervals (or supplied externally, e.g. `kscreen-doctor -o`, UNVERIFIED) — do not claim display Hz in the JSON unless passed as an explicit header field.

### 2.4 Measuring real-window frame intervals in eframe 0.37

- Wrap timers in `FettleApp::ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)` (the 0.37 `App` entry point; see Phase 3 memo). Record `t_now = Instant::now()` first thing; `dt_ms = now - prev_t0` (skip frame 1); at the end of `FettleApp::show`/`ui` compute `ui_ms = now.elapsed()`. Wrap the viewport encode + `queue.submit(...)` inside `viewport.rs` for `submit_ms` (exclude `queue.present`/vsync wait so `submit_ms` is CPU submission cost; egui-wgpu times `queue.present` as `vsync_secs`, `egui-wgpu-0.37.0/src/winit.rs:786-792`).
- `frame.info().cpu_usage: Option<f32>` exists (`eframe-0.37.0/src/epi.rs:1040-1053`): "Seconds of cpu usage (in seconds) on the previous frame. This includes `App::ui` as well as rendering (except for vsync waiting). `None` if this is the first frame." Computed in wgpu integration as `frame_timer.total_time_sec() - vsync_secs` (`eframe-0.37.0/src/native/wgpu_integration.rs:901`; `report_frame_time` `native/epi_integration.rs:437-439`). Use it as a cheap cross-check of `ui_ms + submit_ms + egui tessellation`; note it excludes vsync wait, so it is not the frame interval.
- Continuous repaint for a probe loop: call `ctx.request_repaint()` unconditionally once per frame while probing or while a camera drag is active (eframe sleeps in `ControlFlow::Wait` otherwise — `eframe-0.37.0/src/native/run.rs:288-300`). Do not call `request_repaint_after` for the probe. Exit: after frame N send `ctx.send_viewport_cmd(egui::ViewportCommand::Close)`; on Wayland the Close is processed on the next pass; exit 0 via `run_native` returning `Ok(())`. Keep window visible (see 2.2 occlusion caveat).
- Interpretation for P3.1-B: with continuous repaint on the 60 Hz output expect interval p50 ≈ 16.7 ms, p95 ≈ 17 ms, `ui_ms` p50 well under 1 ms (measured Phase 3: 600 frames ≈ 10.5 s, CPU ~1.4 ms/frame). If interval p50 ≈ 16.7 ms and ui/submit small → healthy vsync cap; if interval p50 ≈ 33 ms → missed callbacks/compositor; if ui_ms p95 > 3 ms → app cost.

## Sources

- Autodesk: https://help.autodesk.com/view/fusion360/ENU/?guid=GUID-F0491540-0324-470A-B651-2238D0EFAC30 (shortcuts); https://help.autodesk.com/view/fusion360/ENU/?guid=GS-PREFS-SETTINGS (preferences reference); https://help.autodesk.com/view/fusion360/ENU/?guid=GUID-878489CD-3A23-4303-8450-C2F4F8E410B1 (mouse setup presets); https://www.autodesk.com/products/fusion-360/blog/understanding-navigation-and-preferences-in-autodesk-fusion/ (2026-03-16, defaults incl. double-click wheel); https://www.autodesk.com/products/fusion-360/blog/quick-tip-pan-zoom-orbit-preferences/ (preset table); https://www.autodesk.com/autodesk-university/article/11-Fusion-360-Tips-Tricks-2019 (Constrained default); https://fusion-guide.vercel.app/docs/01-getting-started/viewcube-and-navigation/ (cursor-centric zoom, secondary).
- Blender: https://docs.blender.org/manual/en/latest/editors/3dview/navigate/navigation.html; https://docs.blender.org/manual/en/latest/editors/preferences/navigation.html; https://projects.blender.org/blender/blender/issues/126064 (Zoom to Mouse/Orbit Around Selection off by default); https://projects.blender.org/blender/blender/pulls/126130 (closed).
- SolidWorks: https://help.solidworks.com/2026/english/solidworks/sldworks/c_time_saving_keyboard_shortcuts.htm; https://help.solidworks.com/2026/English/SolidWorks/Sldworks/t_rotate_view.htm; https://help.solidworks.com/2026/English/SolidWorks/Sldworks/t_zoom_in_out.htm; https://help.solidworks.com/2025/English/Solidworks/sldworks/r_Middle_Mouse_Button.htm; https://help.solidworks.com/2026/english/SolidWorks/sldworks/t_zoom_to_area.htm; https://blogs.solidworks.com/products/solidworks/how-do-i-manipulate-my-model-view-let-me-count-the-ways/ (2009, secondary); https://solidworksclub.com/reference/keyboard-shortcuts/ (secondary).
- Local registry sources as cited (egui-wgpu-0.37.0, eframe-0.37.0, egui-0.37.0, egui-winit-0.37.0, winit-0.30.13, wgpu-types-30.0.2, wgpu-core-30.0.2); https://github.com/gfx-rs/wgpu/issues/2375 (Wayland frame callback quote); https://invent.kde.org/plasma/kwin/-/merge_requests/7713 (KWin per-output frame callbacks); https://blog.vladzahorodnii.com/2020/12/10/compositing-scheduling-in-kwin-past-now-and-future/ (KWin compositing history).
