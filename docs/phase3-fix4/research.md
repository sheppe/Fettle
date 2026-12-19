# Phase 3.4 Research Memo — Drag-and-drop on KDE Wayland: platform verdict (Verified 2026-12-19)

Scope: winit 0.30.13 in `Cargo.lock` (exact), eframe 0.37 / egui-winit 0.37.0, KDE Plasma Wayland (kwin 6.8.4 installed here). The separate app bug (drop handler wired only into the kittest path) is the engineer's W1/D1 and is assumed fixed; this memo answers what the *platform* delivers on top of that.

## 1. Verdict: winit 0.30.13 does NOT support external file drag-and-drop on Wayland

**Plainly: winit 0.30.13 emits `WindowEvent::HoveredFile` / `HoveredFileCancelled` / `DroppedFile` only on Windows, macOS and X11. Its Wayland backend has no drag-and-drop implementation at all, so on a native Wayland session egui/Fettle receives no file events — drops cannot work regardless of app code.** (Facts verified from source, not inference:)

| Session / backend | Drag from Dolphin → Fettle window | Mechanism | Status |
|---|---|---|---|
| Native Wayland (winit Wayland backend) | **No events, no overlay, no import** | KWin offers `wl_data_device`; winit 0.30.13 never binds/reads it | VERIFIED from winit source: no DnD code in `platform_impl/linux/wayland/` |
| X11 session | Works | winit X11 XDND (`X11/event_processor.rs`) → egui `dropped_files`/`hovered_files` | VERIFIED from source |
| Wayland session + `WAYLAND_DISPLAY=` env (XWayland) | Works on KDE | KWin xwl bridge (Wayland source → XDND) + winit X11 XDND | Source + KDE bridge docs; end-to-end drag UNVERIFIED here |
| Windows / macOS | Works (unchanged) | winit native handlers | Not affected by this issue |

- `winit-0.30.13/src/platform_impl/linux/wayland/` contains **no** occurrence of `DroppedFile`, `HoveredFile`, `wl_data_device`, `data_offer`, or `data_source` (grep over the whole directory returns nothing). The only Linux backend that emits the events is `src/platform_impl/linux/x11/event_processor.rs:475-602` (XDND: `XdndEnter`/`XdndPosition`/`XdndDrop`, `text/uri-list`; note comment at :475 "we emit HoveredFile in response … the first time").
- crates.io: **0.30.13 (2026-03-02) is the newest 0.30.x** release; next line is `0.31.0-beta.5` (2026-12-08).

| winit version / item | Date | Wayland external file DnD? | Source |
|---|---|---|---|
| 0.29.0 | 2023 | No (only X11) | source; also removed `WINIT_UNIX_BACKEND` (`changelog/v0.29.md:134`) |
| **0.30.13** (Cargo.lock) | 2026-03-02 | **No** — no data-device/DnD code in `platform_impl/linux/wayland/` | local registry source grep |
| PR #4729 (`[0.30]` Wayland drops backport) | opened 2026-10-03 | Adds `wl_data_device` drops on `v0.30.x`; **still open, unmerged** | GitHub API: state open, merged=false |
| PR #4571 (new DnD API) | merged 2026-07-16 | New `DragEntered/DragMoved/DragDropped/DragLeft`; Wayland impl present in `winit-wayland` crate | GitHub API + `winit-wayland-0.31.0-beta.5/src/data_transfer.rs` |
| 0.31.0-beta.5 | 2026-12-08 | Wayland drops implemented in `winit-wayland` (new API; egui 0.37/eframe 0.37 pins 0.30) | crates.io + source grep (lines 1214, 1226, 1308) |
- Upstream status (GitHub API, 2026-12-19):
  - **rust-windowing/winit#4729 "[0.30] Wayland: report dropped files and offer the clipboard on one data device"** (opened 2026-10-03, base `v0.30.x`) — **OPEN, not merged** (merged=false, last update 2026-10-27). Its description: "Winit binds a `wl_data_device` for each seat and accepts drags that offer `text/uri-list` with the copy action … `HoveredFile` for each local file while the drag is over it, `HoveredFileCancelled` when it leaves, and `DroppedFile` for each file once it is dropped." So a 0.30 fix exists only as an unmerged backport PR.
  - **rust-windowing/winit#4571 "New drag and drop API"** merged to `master` 2026-07-16 (for 0.31): replaces `DroppedFile`/`HoveredFile` with `DragEntered` / `DragMoved` / `DragDropped` / `DragLeft` (one event per file set, with pointer position — `src/changelog/v0.31.md:333-350` in 0.31.0-beta.5). Its Wayland implementation lives in the split crate **`winit-wayland 0.31.0-beta.5`** (`src/data_transfer.rs`, binds `wl_data_device`, offers `text/uri-list`, emits `DragEntered`/`DragDropped`/`DragLeft` — lines 1214, 1226, 1308). So Wayland file drops arrive in **winit 0.31** (beta), with a *new* API that egui 0.37 does not consume yet; eframe 0.37 pins winit 0.30.
  - Older tracking issue rust-windowing/winit#1881 "Support drag and drop on wayland" (2021, closed); issue #4773 "Improve Drag-and-Drop Support on Wayland" (2026-10, closed).
- Partial truth to be precise about: winit 0.30.13's Wayland backend also has **no clipboard/data-device code at all** (grep found none); egui-winit 0.37 gets Wayland copy/paste separately through `smithay-clipboard` (Cargo.toml feature `clipboard`), which is why the #4729 PR moves clipboard and DnD onto one shared `wl_data_device`. That is unrelated to incoming DnD, which nothing in 0.30.13 handles.
- `.github`/upstream context from other apps: multiple 2026 egui app issue reports state the same (winit 0.30.13 = X11-only drops; workarounds: run under XWayland or patch winit with #4729) — e.g. storytold/photocraft#386, storytold/lightcraft#639 (secondary corroboration, not primary).

## 2. egui-winit 0.37 mapping (clean; no additional gaps)

`egui-winit-0.37.0/src/lib.rs:513-545` (verified) maps every winit file event 1:1:
- `WindowEvent::HoveredFile(path)` → pushes `egui::HoveredFile { path: Some(path), ..Default::default() }` into `egui_input.hovered_files` (egui's `HoveredFile` is path/id/mime; egui-winit only fills `path` — fine for Fettle) and requests repaint.
- `WindowEvent::HoveredFileCancelled` → `hovered_files.clear()` + repaint.
- `WindowEvent::DroppedFile(path)` → clears `hovered_files`, then pushes `Arc<NativeFile>` (from path) to `egui_input.dropped_files` + repaint.
- egui-winit passes `ViewportBuilder::drag_and_drop` through to winit only if `Some` (`lib.rs:2272, 2444-2445`); Fettle does not set it (default), and on Linux X11 the winit XDND path is always active (X11 window registers `XdndAware`; atoms list `x11/atoms.rs:82-89`).
- On X11 `HoveredFile` is emitted **once** per drag (on the first `XdndPosition`; the backend comment says XDND has no drop data until then and winit's old API has no position events), not per mouse move — any hover overlay animation must not rely on repeated events.
- Conclusion: no egui-side gap. On X11 the existing `hovered_files`/`dropped_files` pipeline works as designed; on native Wayland winit never sends the events, so both stay empty and neither the D2 overlay nor the D3 import can fire.

## 3. KDE specifics

- **Dolphin (Wayland) → native Wayland winit window:** KWin delivers the drag via `wl_data_device` to clients that bind it; winit 0.30.13 doesn't bind a data device for DnD → no enter/hover/drop events; cursor shows no-drop/no feedback; Fettle sees nothing. KWin is not at fault.
- **Dolphin (Wayland) → Fettle running under XWayland (winit X11 backend):** works. KWin has an XWayland↔Wayland drag-and-drop bridge (KDE Phabricator D15627 "[xwl] Drag and drop between Xwayland and Wayland native clients"; bug 437406; landed around Plasma 5.22) that translates a Wayland drag source (Dolphin) into XDND for XWayland windows — "drags originating from Wayland native drags to Xwayland: KWin will claim the XDND selection as owner and … translate all relevant events to the XDND protocol". winit's X11 backend then emits HoveredFile/DroppedFile. So the X11 fallback is a real workaround on KDE (UNVERIFIED by an actual drag in this round — inference from KWin bridge docs + winit X11 source; KWin 6.8.4 installed).
- **xdg-desktop-portal is irrelevant** to file DnD: drags are the core Wayland `wl_data_device`/`wl_data_offer` protocol, not a portal interface; neither winit nor KWin routes file drags through a portal. (Fact: portal exposes FileChooser, not drag-and-drop; winit has no portal dependency in its Wayland backend.)
- **What the user will see after W1 lands (expectation setting):** native Wayland: no overlay while dragging, no drop result, no error — identical to today (the handler simply never runs because no events arrive). X11/XWayland: overlay appears while hovering (X11 emits `HoveredFile` on first XdndPosition; winit's X11 backend has no drag-position updates so it fires once), and the drop adds/opens per D3. Do not tell Wayland users to "try dragging again" — it cannot work in 0.30.13.
- Known KDE/winit issues beyond missing support: none found specific to KWin dragging *to* winit 0.30 X11 windows in this round (the historical KWin bridge bugs in 437406 were fixed in 2021).

## 4. Practical guidance for Fettle users (for the user guide; G4)

- **X11/XWayland session:** drag-and-drop from the file manager works. **Native Wayland session (the default on modern KDE/GNOME):** drops do nothing in Fettle 0.1.0 because of winit 0.30 (not a Fettle setting); use one of the fallbacks below.
- **Do NOT advertise `WINIT_UNIX_BACKEND=x11` — it is obsolete.** winit's own changelog: "**Breaking:** `WINIT_UNIX_BACKEND` was removed in favor of standard `WAYLAND_DISPLAY` and `DISPLAY` variables" (`winit-0.30.13/src/changelog/v0.29.md:134`; grep of the 0.30.13 source confirms the variable is never read).
- **Verified way to force X11/XWayland:** winit 0.30.13 chooses Wayland only if `WAYLAND_DISPLAY` (or `WAYLAND_SOCKET`) is non-empty, otherwise X11 if `DISPLAY` is set (`platform_impl/linux/mod.rs:735-746`, comment "Wayland first … Empty variables are also treated as not set"). So from a terminal: `env -u WAYLAND_DISPLAY fettle-app` or `WAYLAND_DISPLAY= fettle-app` (KDE Wayland exports `DISPLAY=:0` for XWayland). This works only because Fettle's eframe is built with both `wayland` and `x11` features (`crates/app/Cargo.toml:27`). Trade-off: runs through XWayland (fractional-scaling quality and native Wayland input are lost; Vulkan rendering still works). Flatpak users: the manifest has `--socket=fallback-x11`, so the same env trick applies inside `flatpak run`.
- **Reliable path on Wayland today:** **File ▸ Import…** (xdg-desktop-portal file chooser — rfd uses the portal, which works under KWin Wayland) and **File ▸ Open…** for `.fettle` projects. Drag-and-drop from Dolphin/other file managers is the only broken entry point.
- **Future**: when eframe/egui moves to winit 0.31 (new `DragEntered`/`DragDropped` API) or winit merges #4729 into a 0.30.x release, native Wayland drops can be wired without an XWayland fallback; the platform-agnostic handler required now stays useful.
- Diagnostic for support/builds: on the owner's KDE Wayland session `WAYLAND_DISPLAY` should be non-empty and `DISPLAY` set for XWayland (print them with `echo "WAYLAND_DISPLAY=$WAYLAND_DISPLAY DISPLAY=$DISPLAY"`). To tell which backend a running Fettle picked, `xwininfo -root -tree | grep -i fettle` lists it if it is on X11/XWayland and shows nothing for a native Wayland window (needs runtime test). To try the fallback: `env -u WAYLAND_DISPLAY fettle-app`; drag from Dolphin should then show the hover overlay (D2) because winit's X11 backend emits `HoveredFile` on the first `XdndPosition` (end-to-end KDE drag needs runtime test — UNVERIFIED this round).
- User-guide sentence (recommended): *"On Linux Wayland sessions, dragging files from the file manager is not supported by the window backend this version uses (winit 0.30). Use File ▸ Import…, or run Fettle under XWayland with `env -u WAYLAND_DISPLAY fettle-app`, where drag-and-drop works. Drag-and-drop also works natively on X11 and Windows/macOS."*
- Alternate shorter wording if space is tight: *"Wayland note: drag-and-drop needs X11 in this version — use File ▸ Import…, or launch with `env -u WAYLAND_DISPLAY fettle-app` (works under XWayland)."*

## 5. File associations / "Open With" (3 lines, adjacent)

- `.desktop` (`packaging/linux/org.fettle.Fettle.desktop`) declares `MimeType=model/stl;application/vnd.ms-3mfdocument;` but `Exec=fettle-app` with no field code, and the app **rejects positional arguments** (`crates/app/src/main.rs:189` `unknown argument '…'`, exit 2) — only `--open <file>` exists. So Dolphin's "Open With Fettle" currently fails on every session type. To make it work, either accept a bare positional path (or tolerate missing `--open` value) and use `Exec=fettle-app --open %f` (a bare `Exec=fettle-app %F` will keep failing), or add a desktop Action; engineer decision, not required for D1–D5.

## 6. Testing checklist for the round

- **Headless/CI (what the tester can verify):** the D1–D3 handler/overlay/semantics are independent of OS events — kittest-injected `raw.hovered_files` / `raw.dropped_files` exercise the real `show()` path (G1–G3); this memo's verdict does not change any of those gates.
- **Manual on the owner's KDE session (UNVERIFIED here):** (a) native Wayland launch: drag from Dolphin → expect nothing (no overlay, no error) — documents the platform limit, not a regression; (b) `env -u WAYLAND_DISPLAY fettle-app`: `xwininfo -root -tree | grep -i fettle` should list the window; drag from Dolphin → expect hover overlay (D2) then add/open per D3 (KWin xwl bridge); (c) File ▸ Import… on native Wayland → portal dialog → import works (reliable path).
- **Do not file a Fettle bug** for "drag does nothing on Wayland" unless winit is upgraded (0.31 / merged #4729) — the correct artifact is the user-guide note (G4) and this memo's verdict.

## Sources

- Local registry source (authoritative): `winit-0.30.13/src/platform_impl/linux/{mod.rs:735-760, wayland/ (no data-device/DnD symbols), x11/event_processor.rs:475-602, x11/atoms.rs:82-89}`, `src/changelog/v0.29.md:134`, `src/event.rs:177-192`; `egui-winit-0.37.0/src/lib.rs:513-545,2272,2444-2445`, `egui-winit-0.37.0/Cargo.toml:62-65,137-146`; `crates/app/Cargo.toml:27`, `crates/app/src/main.rs:189,209-213`, `packaging/linux/org.fettle.Fettle.desktop`.
- crates.io API: winit versions (0.30.13 2026-03-02 latest 0.30.x; 0.31.0-beta.5 2026-12-08); downloaded `winit-0.31.0-beta.5` / `winit-wayland-0.31.0-beta.5` crates: `src/changelog/v0.31.md:333-350` (new DnD API), `winit-wayland/src/data_transfer.rs` (wl_data_device, text/uri-list, DragEntered/DragDropped/DragLeft).
- GitHub API: rust-windowing/winit PR #4729 (state open, not merged, base v0.30.x, created 2026-10-03); PR #4571 (merged 2026-07-16, "New drag and drop API"); issues #4773 (closed), #1881 (closed).
- KDE: Phabricator D15627 "[xwl] Drag and drop between Xwayland and Wayland native clients" (phabricator.kde.org/D15627); KDE bug 437406 (bugs.kde.org/show_bug.cgi?id=437406); local `kwin 6.8.4` (`kwin_wayland --version`).
- Corroborating third-party reports: github.com/storytold/photocraft/issues/386, github.com/storytold/lightcraft/issues/639 (secondary; describe winit 0.30.13 X11-only drops and the #4729/`WAYLAND_DISPLAY=` workarounds).
- KDE/CLI facts: `env -u WAYLAND_DISPLAY` behaviour derived from winit `mod.rs:735-746` source (logic read, not executed as a GUI drag here — the end-to-end KDE drag test is UNVERIFIED in this round).
