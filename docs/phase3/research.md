# Phase 3 Research Memo (Verified Dec 16, 2026)

Basis: crate sources (egui 0.37.0, eframe 0.37.0, egui-wgpu 0.37.0, egui_kittest 0.37.0, rfd 0.18.0, wgpu 30.0.2), crates.io API, and scratch crate `p3api` compiled and run on this machine. "✓" = executed and observed.

## 1. Pinned version vector (do not take latest)

Latest published is egui/eframe/egui-wgpu/egui_kittest 0.38.1 — PLAN pins 0.37, use **0.37.0** exactly. eframe 0.37.0 requires `wgpu ^30.0` → pin **wgpu 30.0.2** (latest 31.0.1 is incompatible with egui-wgpu 0.37).

| crate | version | notes |
|---|---|---|
| egui | 0.37.0 | MIT/Apache; MSRV 1.95 |
| eframe | 0.37.0 | MSRV 1.95; default = accesskit, clipboard, default_fonts, links, system_fonts, wayland, web_screen_reader, wgpu, winit/default, x11 |
| egui-wgpu | 0.37.0 | pulled by eframe `wgpu`; features default/winit/capture/wayland/x11 |
| wgpu | 30.0.2 | MSRV 1.87; eframe requires ^30 |
| egui_kittest | 0.37.0 | exists and matches; features `eframe`, `wgpu`, `snapshot`, `x11`, `video`; MSRV 1.95 |
| kittest | transitive | latest 0.5.0; pinned by egui_kittest 0.37 in Cargo.lock |
| rfd | 0.18.0 | MIT, MSRV 1.92; default features `["xdg-portal","wayland"]`; `gtk3` optional |
| image | 0.25.10 | MIT/Apache, MSRV 1.88; `default-features=false, features=["png"]` |

Minimal Cargo lines that compiled ✓:
```toml
egui = "=0.37.0"
eframe = { version = "=0.37.0", default-features = false, features = ["wgpu", "default_fonts", "wayland", "x11", "accesskit"] }
egui_kittest = { version = "=0.37.0", features = ["wgpu", "snapshot", "eframe"] }  # dev-dependency
wgpu = "=30.0.2"
image = { version = "=0.25.10", default-features = false, features = ["png"] }
rfd = "=0.18.0"
```
(egui_kittest `eframe` feature enables eframe/accesskit; `snapshot` pulls dify/image/open/tempfile; `wgpu` pulls egui-wgpu/pollster/wgpu.)

## 2. egui / eframe 0.37 API (compiled ✓)

**Breaking vs 0.36 — read first:**
- `eframe::App` is now `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)` (required) plus optional `fn logic(&mut self, ctx: &egui::Context, frame: &mut Frame)`; there is **no `update(ctx, frame)`** in 0.37. `ui` receives a margin-less root `Ui`; use `ui.ctx()` for the Context.
- Panels unified into `egui::Panel`: `egui::Panel::top("toolbar").show(ui, |ui| …)`, `Panel::bottom/left/right(id)`, `egui::CentralPanel::default().show(ui, |ui| …)` — all take `&mut Ui` (not `&Context`). `TopBottomPanel`/`SidePanel` are gone.
- `egui::Window::show(ctx, …)` and `egui::Modal::new(egui::Id::new("id")).show(ctx, |ui| …)` still take `&Context`.
- Screenshot API replaced `UserData`/`Event::Screenshot` with a one-shot callback: `ctx.request_screenshot(move |image: std::sync::Arc<egui::ColorImage>| { … })` (sends `ViewportCommand::Screenshot(ScreenshotCallback)`). Callback does not schedule a repaint — call `ctx.request_repaint()` inside it. `ColorImage { size: [usize;2], pixels: Vec<Color32>, source_size }`; `image.as_raw() -> &[u8]` RGBA; save with `image::RgbaImage::from_raw(w, h, img.as_raw().to_vec()).unwrap().save(path)` ✓ (960×640 PNG saved from real window).
- Drag & drop: `ctx.input(|i| i.raw.dropped_files.clone())` is `Vec<DroppedFileHandle>` where `DroppedFileHandle = Arc<dyn DroppedFile + Send + Sync>` with `.path() -> &Path` and `.bytes() -> Result<Vec<u8>, String>`; `hovered_files: Vec<HoveredFile { path: Option<PathBuf>, mime: String }>`.
- Menus: `egui::MenuBar::new().ui(ui, |ui| { ui.menu_button("File", |ui| { if ui.button("Import…").clicked() { ui.close(); } }); })` ✓ (clicked through in harness). `ui.menu_button` still exists; close menu with `ui.close()`.
- Shortcuts: `egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Z)`; `ui.input_mut(|i| i.consume_shortcut(&sc))` ✓ (COMMAND = Ctrl on non-mac, Cmd on mac; also `Modifiers::CTRL`, `Modifiers::SHIFT`, `Modifiers::COMMAND | Modifiers::SHIFT`).
- `NativeOptions { viewport: egui::ViewportBuilder::default().with_title("Fettle").with_inner_size([1280.0, 800.0]).with_min_inner_size([800.0, 600.0]).with_icon(Arc<IconData>), ..Default::default() }`; `eframe::run_native("fettle", options, Box::new(|cc| Ok(Box::new(App::default()))))` ✓; `CreationContext` has `egui_ctx`, `storage`, `wgpu_render_state: Option<RenderState>`.
- Close: `ctx.send_viewport_cmd(egui::ViewportCommand::Close)` ✓ (app exited cleanly after 63 frames). `Context::request_repaint()` needed for continuous frame loops.

## 3. egui_kittest 0.37.0 — verified headless harness ✓

Built and ran `Harness` in scratch with clicks, typing, Ctrl+Z, menu, PNG render.
- `Harness::builder().with_size(egui::Vec2::new(480., 320.)).build_ui_state(|ui, state: &mut App| state.ui(ui), App::default())`; also `Harness::new_ui`, `new_ui_state`, `builder().build_ui`.
- **Real eframe app**: with feature `eframe`: `Harness::builder().with_size(..).build_eframe(|cc: &mut eframe::CreationContext| State::default())` (or `Harness::new_eframe`) where `State: eframe::App + 'static`. kittest creates `CreationContext::_new_kittest(ctx)` + `Frame::_new_kittest()` internally and each step calls `app.logic(ui, frame)` then `app.ui(ui, frame)`. ✓ Verified: clicks and text typing applied to a real `eframe::App`. **Recommendation: implement `FettleApp` as a normal `eframe::App` with UI in `ui()`; kittest drives it directly — no separate UI trait needed.**
- Interaction: `harness.get_by_label("Repair").click(); harness.run();` (traits `egui_kittest::kittest::Queryable`, `NodeT`; queries `get_by_label`, `query_by_label`, `get_by_role`, `get_all_by_role`). Node methods: `click()`, `click_modifiers(Modifiers::COMMAND)`, `focus()`, `type_text(&str)` (fires `egui::Event::Text`; focus + `run()` first, requery, `type_text`, `run()`), `value() -> Option<String>`, `is_focused()`, `hover()`. Harness: `run() -> u64` (steps until stable, panics if >max_steps), `try_run()`, `run_ok()`, `step()`, `run_steps(n)`, `key_press(Key)`, `key_press_modifiers(Modifiers, Key)`, `key_combination_modifiers(Modifiers, &[Key])`, `event(Event)`, `input()/input_mut()`, `state()/state_mut()`, `fit_contents()`, `set_pixels_per_point`.
- ✓ Observed: click Repair → `clicks=1`; focus `Role::TextInput` + type_text "Fettle" → `text="Fettle"`, `value()==Some("Fettle")`; Apply → `applied=["Fettle"]`; `key_press_modifiers(Modifiers::COMMAND, Key::Z)` → undo handler ran; File → Import… menu clicked → action ran; real eframe app via `build_eframe` → `clicks=1 text="hi"`.
- **Rendering / snapshots** (features `wgpu`,`snapshot`): `harness.render() -> Result<image::RgbaImage, String>` works headless ✓ (480×320 PNG). `harness.try_snapshot("name")` renders and compares against `tests/snapshots/<name>.png` (kittest.toml defaults: `output_path="tests/snapshots"`, `threshold=0.6`, `max_failed_pixels=0`); with no baseline returns `Err(OpenSnapshot … NotFound)` and writes `tests/snapshots/<name>.new.png` ✓. `harness.snapshot("name")` asserts; create baselines with `UPDATE_SNAPSHOTS=true cargo test` (or `force`). `SnapshotOptions`, `SnapshotResults` available. Gitignore `**/tests/snapshots/**/*.diff.png` and `*.new.png`.
- **Accessibility check (important)**: after `run()`/snapshot the harness panics if any input widget has no accessible name (`1 widget(s) lack accessible name`) ✓ observed for an unlabeled TextEdit. Give every input a name: `let l = ui.label("Name:"); ui.add(TextEdit::singleline(&mut s)).labelled_by(l.id);` or `hint_text`/`on_hover_text`; icon-only buttons need tooltip/alt text. That name is also what `get_by_label` finds. Disable with `.with_accessibility_check(false)`.
- `HarnessBuilder`: `with_size`, `with_pixels_per_point`, `with_max_steps`, `with_step_dt`, `with_theme`, `with_wgpu_setup`, `with_options(SnapshotOptions)`, `wgpu()`. `run()` needs the UI to settle; spinner/progress states need `step()`/`run_steps()`.

## 4. rfd 0.18 on KDE Wayland

- `rfd = "0.18.0"` default features `["xdg-portal","wayland"]` work without gtk3 via `org.freedesktop.portal.Desktop` (FileChooser v4: OpenFile/SaveFile/SaveFiles). Verified live: portal bus service running (pid 5743) with `org.freedesktop.impl.portal.desktop.kde` active (pid 5919, and `.gtk` also present); `busctl --user introspect … FileChooser` lists OpenFile/SaveFile/SaveFiles, version 4. Do not enable `gtk3` (needs GTK dev libs).
- Blocking API: `FileDialog::new().add_filter(..).set_directory(..).pick_file() -> Option<PathBuf>`, `pick_files()`, `save_file()` — blocks the calling thread; on the UI thread it freezes egui until the portal returns. Async API: `AsyncFileDialog::new().pick_file().await -> Option<FileHandle>` (`FileHandle::path()`), needs an executor (pollster/tokio) and `ctx.request_repaint()` when done. Recommended seam: `trait FileDialogs { fn pick_files(&self) -> Option<Vec<PathBuf>>; fn save_file(&self, suggested: &str) -> Option<PathBuf>; }` stored in the app; production impl uses rfd (worker thread + channel + `request_repaint`, or async), test/automation impl pops injected paths. **Never call rfd from kittest tests** — a real dialog would appear on the live desktop.

## 5. wgpu in eframe 0.37 + offscreen perf (measured ✓)

- Device access: `frame.wgpu_render_state() -> Option<&egui_wgpu::RenderState>` with public `adapter: wgpu::Adapter`, `device`, `queue`, `target_format: wgpu::TextureFormat`, `renderer: Arc<RwLock<Renderer>>`; `adapter.get_info() -> AdapterInfo { name, backend, device_type, driver, .. }`. ✓ Real-window smoke printed `name="NVIDIA GeForce RTX 3060 Ti" backend=Vulkan type=DiscreteGpu driver="NVIDIA"`, `target_format=Rgba8Unorm` (not sRGB on this surface; pick your own format for offscreen), `wgpu_surface_config() = Some((AutoVsync, Some(1)))`.
- Adapter selection: `NativeOptions.wgpu_options: egui_wgpu::WgpuConfiguration { surface, wgpu_setup: WgpuSetup, on_surface_status }`; `WgpuSetup::CreateNew(WgpuSetupCreateNew { instance_descriptor, display_handle, power_preference, native_adapter_selector: Option<NativeAdapterSelectorMethod>, device_descriptor })`, `NativeAdapterSelectorMethod = Arc<dyn Fn(&[wgpu::Adapter], Option<&wgpu::Surface>) -> Result<wgpu::Adapter, String> + Send + Sync>`. Use `native_adapter_selector` (match `a.get_info().name` contains "llvmpipe") or `PowerPreference::LowPower` for the software baseline. egui-wgpu does not read `WGPU_ADAPTER_NAME`; **wgpu's util helper does**: `wgpu::util::initialize_adapter_from_env_or_default(&instance, None)` reads `WGPU_ADAPTER_NAME` (case-insensitive substring) ✓ — verified `WGPU_ADAPTER_NAME=llvmpipe` selected `llvmpipe (LLVM 23.1.7, 256 bits)`. `RequestAdapterOptions.force_fallback_adapter: true` requests a software adapter.
- wgpu 30 offscreen recipe (compiled + run ✓; exact 30.x names, differs from 0.20-era):
  `Instance::new(InstanceDescriptor::new_without_display_handle_from_env())`; `instance.enumerate_adapters(Backends::all())` via `pollster::block_on`; `adapter.request_device(&DeviceDescriptor{ label: Some(..), ..Default::default() })`; color texture `Rgba8UnormSrgb` + depth `Depth32Float` (usage RENDER_ATTACHMENT); `RenderPipelineDescriptor` with `layout: Some(&PipelineLayoutDescriptor{ label, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 })`, `vertex: VertexState{ module, entry_point: Some("vs_main"), buffers: &[Some(VertexBufferLayout{..})], .. }`, `fragment: Some(FragmentState{..})`, `primitive.cull_mode`, `depth_stencil: Some(DepthStencilState{ depth_write_enabled: Some(true), depth_compare: Some(CompareFunction::Less), .. })`, `multiview_mask: None`; `RenderPipelineDescriptor` has **`multiview_mask`**, not `multiview`; `RenderPassDescriptor` also needs `multiview_mask: None`; color attachment has `depth_slice: None`; per frame: `queue.submit(Some(encoder.finish()))` + `device.poll(wgpu::PollType::wait_indefinitely())`; time `Instant` around encode→submit→poll (vsync-free GPU-complete frame).
- **Measured** (`scratch/p3/p3api/src/bin/wgpu_perf.rs`: 2,000,000-triangle wavy grid, 1,002,001 verts, 1,280×720 RGBA8+depth32f, back-face culling, 1 warm-up frame skipped): 
  - RTX 3060 Ti Vulkan (600 frames): **mean 0.643 ms (1555 fps), p50 0.360 ms, p95 1.644 ms, max 2.327 ms** ✓
  - llvmpipe Vulkan CPU (30 frames, `WGPU_ADAPTER_NAME=llvmpipe`): **mean 54.670 ms (18.3 fps), p50 54.115 ms, p95 63.974 ms, max 64.126 ms** ✓ (honest baseline; not gated).
  - Adapters enumerated: NVIDIA RTX 3060 Ti (Vulkan discrete), llvmpipe Vulkan CPU, NVIDIA RTX 3060 Ti/PCIe/SSE2 (OpenGL). No iGPU Vulkan device (matches charter).
- Recommended P3-B protocol: `fettle-app --perf --frames 600 [--scene 2m]` renders the viewport scene offscreen (same pipelines/mesh path as viewport) 1 warm-up + ≥600 frames with `poll(Wait)` per frame; emit JSON `{ adapter:{name,backend,device_type,driver}, target_format, mode:"offscreen-poll"|"real-window", warmup_frames:1, frames:N, samples_ms:[…raw per-frame…], mean_ms, p50_ms, p95_ms, max_ms, tri_count }`; p95 = sorted[ceil(0.95*n)-1]; gate **mean ≤16.6 ms, p95 ≤20 ms, ≥600 samples**, adapter name recorded and not llvmpipe for the gate; llvmpipe baseline recorded separately; iGPU clause UNVERIFIED on this machine. Tester validates by recomputing mean/p95 from raw samples, checking frames ≥600 and adapter name.

## 6. Real-window smoke on KDE Wayland (verified ✓)

- Env already present in the user session shell: `WAYLAND_DISPLAY=wayland-1`, `XDG_RUNTIME_DIR=/run/user/1000`, `XDG_SESSION_TYPE=wayland`, `XDG_CURRENT_DESKTOP=KDE` (`DISPLAY=:0` XWayland also present). eframe compiled with `wayland`+`x11` picks Wayland; state these vars if launching from a stripped env.
- Verified: `cargo run --bin smoke -- --smoke-frames 60 --screenshot ../smoke.png` → real window opened, rendered on RTX 3060 Ti, saved 960×640 PNG via `ctx.request_screenshot` callback → `image::RgbaImage`, called `ctx.send_viewport_cmd(ViewportCommand::Close)`, exited 0 after 63 frames (~1–2 s visible).
- Safe bounded pattern: `--smoke-frames N --screenshot <png>`; request repaint every frame, count frames, once at N call `ctx.request_screenshot` (callback writes PNG + `request_repaint()`), next frame send `ViewportCommand::Close`; hard safety close at N+120 frames; log adapter/device loss (`frame.wgpu_render_state()`), print "SMOKE closing after X frames". Launch short only — it appears on the live desktop and steals focus briefly.

## 7. 3D Builder UI reference + egui UX pitfalls

- Layout (Microsoft 3D Builder Tutorial transcript; thewindowsclub.com/3d-builder-app-in-windows-10; i.materialise.com tutorial; sculpteo.com tutorial; OER walkthrough; BuildBee/NExT repair docs): centre 3D workspace; **top-left main menu** (new/open, save, print, settings at bottom — units mm/cm/in in Settings); **Insert menu** next to it (primitives, Load object/model, Load image, text); **top menus** Edit / Object / View / Paint (Edit: Simplify, Split, Smooth, Emboss, Extrude down, Boolean Merge/Subtract/Intersect, Hollow; Object: Duplicate, Delete, Settle; View: shading/shadow/colour/wireframe/views). **Right side panel**: selection + Group/Ungroup, item list (objects), material list. Multi-select: click adds, double-click selects only that; selected = blue outline.
- Import + repair flow: Add → Load object → select file → Import model; auto-check after import — invalid model shows **red outline/red base + notification "One or more objects are invalidly defined. Click here to repair."** (3dprinterly.com; support.buildbee.com; ms-kb.msd.unimelb.edu.au); valid = blue ring/base; click notification repairs automatically (can take time; no plain-language report — Fettle's report is the differentiator). Subtract: deselect body, select cutter, Edit → Subtract; Boolean buttons enabled only with 2+ solids selected (Microsoft Q&A). Export: main menu Save / Save As.
- egui pitfalls: (1) **Accessibility names** — kittest panics on unnamed inputs; label every TextEdit/DragValue/Slider (`labelled_by`) and icon buttons (tooltip); that label is the automation key. (2) **Focus in immediate mode** — TextEdit loses focus if its Id changes; stable ids, avoid changing wrapper containers; `request_focus` + one run before typing. (3) **Click vs drag** — use one `Sense::click_and_drag()` response with `drag_started()/dragged()/clicked()` so orbit drags don't select. (4) **Popups/menus** — close with `ui.close()` after actions; `Modal` for blocking dialogs (repair report, export warning). (5) **Repaint scheduling** — egui sleeps without input; call `request_repaint()` on async completion, `request_repaint_after(..)` for progress; FPS gate needs continuous repaint. (6) **HiDPI** — sizes are logical points; `ctx.pixels_per_point()`; screenshots/ColorImage are physical pixels; test at `with_pixels_per_point(1.5)`. (7) **Surface format** — target_format is `Rgba8Unorm` here; don't assume sRGB; set custom pipeline targets to `rs.target_format` or your own offscreen format.

## 8. Ecosystem notes (references/ecosystem.md + SolidCraft/3D Modeler)

- 3D Modeler (Apache-2.0) uses eframe 0.37 + wgpu 30 + manifold stack — exact stack proven; SolidCraft uses egui 0.37 + eframe + egui-wgpu **vendored with local patches** (Wayland pinch-gesture winit patch; egui-wgpu sample-count consistency) → pin exact versions (0.37.0/30.0.2) and expect to vendor a patch if MSAA/Wayland issues appear. SolidCraft renderer tiers hardware → software → CPU and headless screenshots use the same pipelines; built its own ui-kit (ribbon/app bar/theme) since egui gives widgets, not product look. Apply: share the wgpu device via `RenderState` (paint callback or offscreen texture into egui); keep an offscreen path for tests/perf/screenshots; own app-bar styling.

## 9. Needs runtime test

- P3-B protocol on the real viewport (offscreen perf measured here on a standalone pipeline; viewport perf gate still to be measured by engineer/tester).
- Real-window smoke repeated 3× (one run verified) and memory-boundedness cycles.
- kittest snapshot baseline workflow in the workspace (`UPDATE_SNAPSHOTS=true cargo test`); transitive kittest version in Cargo.lock.
- rfd native dialog on KDE Wayland (portal running/verified; not opened to avoid disturbing the live desktop).
