# Phase 4 Research Memo — Packaging & release tooling (Verified 2026-12-17)

Basis: live crates.io/GitHub APIs, cargo-dist v0.34.0 docs (book at tag v0.34.0) + **downloaded v0.34.0 binary run against a synthetic 4-bin workspace**, downloaded appimagetool 1.9.1 run on this box, Flatpak docs + local `flatpak`/`flatpak-builder`/`appstreamcli`, runner-images README, registry sources. UNVERIFIED = cannot run on this Linux box (Windows/macOS/GitHub runners).

## 1. cargo-dist 0.34.0

- Current version: **0.34.0** (crates.io; repo axodotdev/cargo-dist; MSRV 1.74). Not installed here; v0.34.0 linux binary downloaded from the release (`cargo-dist-x86_64-unknown-linux-gnu.tar.xz`) and run in scratch.
- **Config format**: current = `dist-workspace.toml` at repo root. It **must** start with `[workspace]` (verified: `dist-workspace.toml must have one of [workspace] or [package]`); cargo-dist's own file is `[workspace] members = ["cargo:."]` then `[dist]`. Legacy `[workspace.metadata.dist]` / `[package.metadata.dist]` in Cargo.toml still read (config.md: "may also refer to [workspace.metadata.dist] or [package.metadata.dist]"). Per-package settings remain in `[package.metadata.dist]` in that package's Cargo.toml.
- **`[profile.dist]` is mandatory**: dist uses its existence to detect initialisation and refuses otherwise; recommended `inherits = "release"`, `lto = "thin"` (book workspaces/simple-guide). Add `strip = "symbols"` here if desired — current `target/release/fettle-app` is 226,772,936 B because `[profile.release] debug = 1`.
- **Which binaries ship**: every package that defines a `[[bin]]` is an "App" and gets its own archives/installers; non-bin packages are ignored; opt out per package with `[package.metadata.dist] dist = false` (or `publish = false`) — book workspaces/workspace-guide. `packages = [...]` is documented in config.md (since 0.29) but **the 0.34.0 binary ignores it**: synthetic test with `packages = ["fettle-app","fettle"]` still planned all 4 packages; adding `[package.metadata.dist] dist = false` to the other two dropped them (plan then listed only `fettle` + `fettle-app`; verified). The `[dist.binaries]` key only overrides binaries per platform inside archives/installers, it does not select packages. Real workspace: `xtask` has no `[[bin]]`; 4 bins are `fettle-app`, `fettle`, `fettle-bench`, `fettle-corpusgen` (4 separate packages).
- **Installers** (installers/index.md, config.md): `shell` (curl|sh, fetching), `powershell` (irm|iex, fetching), `npm` (fetching), `homebrew` (fetching), `msi` (bundling, Windows-only build). No dmg/appimage/flatpak (future issues #24/#25). `installers = ["shell", "powershell"]` is enough for dist; AppImage/DMG/Flatpak/MSI are built by our own `release.yml` steps.
- **msi installer** (installers/msi.md): built with the **WiX v3 toolchain** (cargo-wix included as a library; "WiX v4 isn't yet supported"); requires `authors` in Cargo.toml (manufacturer); `[package.metadata.wix]` + generated `wix/main.wxs` (`dist generate --mode msi` or `dist init`); `dist plan` errors if `main.wxs` is out of sync unless `allow-dirty = ["msi"]`; producing the MSI requires Windows + WiX v3 (preinstalled on GitHub Windows runners; Windows 2025 image ships **WiX Toolset 3.14.1.8722**, runner-images `images/windows/Windows2025-Readme.md:90`); one MSI per dist package → two MSIs for fettle + fettle-app.
- **Checksums**: per-archive `.sha256` + unified `sha256.sum` (`sha256sum -c` compatible) (artifacts/checksums.md; default checksum = sha256, configurable via `checksum`).
- **`dist plan`**: alias for `dist manifest --artifacts=all --no-local-paths`; runs on Linux without auth. **Requirements found by test**: a `repository` URL in `[workspace.package]` (dist panicked `couldn't find the release!?` in `add_shell_installer` without it — hosts are inferred from repository) and either a git tag or `--tag v0.1.0` (no tags → same panic). With both: `dist plan --tag v0.1.0` exit 0, human + `-o json` output listing per-app tarballs/zips, `.sha256`, `sha256.sum`, `source.tar.gz`, `<app>-installer.sh/.ps1`.
- **`dist generate`**: `dist generate --mode ci` writes `.github/workflows/release.yml`; `--check` reports drift; it refuses when `ci` is in `allow-dirty` (`'ci' is marked as allow-dirty in your dist config, refusing to run` — verified). Generated release.yml (template `cargo-dist/templates/ci/github/release.yml.j2`): triggers on `push.tags: ['**[0-9]+.[0-9]+.[0-9]+*']` (i.e. `v*`), jobs plan → build-local-artifacts → build-global-artifacts → host → publish → announce, uploads artifacts to a GitHub Release; jobs get `contents: write` where needed via root/custom permissions; generated actions are SHA-pinned (template + cargo-dist's own `dist-workspace.toml` show `actions/checkout` v7.0.1, `actions/upload-artifact` v7.0.2, `actions/download-artifact` v8.0.1). Since our `release.yml` is hand-written (Linux AppImage/Flatpak, macOS DMG, Windows MSI), set **`allow-dirty = ["ci"]`** so dist does not fight it; keep `dist-workspace.toml` validated with `dist plan`.
- Recommended `dist-workspace.toml` for Fettle (parsed + planned successfully by v0.34.0 binary in synthetic workspace):
```toml
[workspace]
members = ["cargo:."]

[dist]
cargo-dist-version = "0.34.0"
ci = "github"                       # string accepted; "github" is the only CI backend
installers = ["shell", "powershell"]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "x86_64-apple-darwin", "aarch64-apple-darwin"]
allow-dirty = ["ci"]                # release.yml is hand-maintained (AppImage/DMG/Flatpak/MSI jobs)
```
plus `[profile.dist] inherits = "release"; lto = "thin"` and `repository = "https://github.com/<org>/fettle"` in `[workspace.package]`; and in `crates/bench/Cargo.toml` + `crates/corpusgen/Cargo.toml` add `[package.metadata.dist] dist = false` (do NOT rely on `packages`).
- Validate: `cargo install cargo-dist --locked --version 0.34.0` (or download the release tarball as done here) then `dist plan --tag v0.1.0` (exit 0, no auth/network needed beyond the binary). NOT verified: `dist build`, full `dist init`, `dist generate --mode ci` output on the real repo, MSI generation (Windows).

## 2. Windows MSI + portable zip

- Options: (a) **cargo-wix 0.3.9** — standalone CLI, Windows-only (needs WiX v3 toolset; cargo-wix is the generator library inside cargo-dist msi); legacy, not recommended standalone. (b) **cargo-dist `msi`** — auto-generates `wix/main.wxs`, builds with Windows runners' preinstalled WiX 3.14.1; one MSI per binary package (fettle, fettle-app); no control over extra shortcuts/desktop file without `allow-dirty = ["msi"]` + hand-editing generated wxs. (c) **manual WiX `.wxs`** built in the `windows-latest` job with the WiX .NET tool — one MSI that installs both exes + Start Menu shortcut; full control over Name/Manufacturer/UpgradeCode. (d) NSIS (NSIS 3.10 listed on the Windows 2022 runner readme; not in the Windows 2025 readme grep → UNVERIFIED there); makensis not installed here.
- WiX versions (github.com/wixtoolset/wix releases): latest **v7.0.1 (2026-10-26)**, v7.0.0 (2026-04-06). `wix.exe` is a .NET tool requiring .NET SDK ≥ 6 (`docs.firegiant.com/wix/using-wix/`): `dotnet tool install --global wix --version 7.0.1`; on Windows: `wix build -arch x64 -acceptEula wix7 -d Version=0.1.0 -d BinDir=target\release -o Fettle-0.1.0-windows-x64.msi packaging\windows\fettle.wxs` (`wix build -arch|-d|-o` per docs.firegiant.com/wix/tools/wixexe/). **WiX v7 requires explicit EULA acceptance** (`-acceptEula wix7` or `wix eula accept wix7`); v6 introduced the OSMF fee; v7 OSMF EULA v1.1: fee only if annual gross revenue ≥ US$10,000 from projects using WiX, plus EULA acceptance even when exempt (docs.firegiant.com/wix/osmf/; docs.firegiant.com/wix/whatsnew/). v5 (2024) predates OSMF but is older; Windows runners also have .NET SDK (Visual Studio 2022 image lists .NET tooling), and this Linux box has only the .NET 10 runtime, no SDK → **`dotnet tool install` / `wix build` UNVERIFIED here**.
- **Recommendation**: manual single WiX v7.0.1 `.wxs` in `packaging/windows/` built in the `windows-latest` release job (one Fettle MSI with both exes + shortcut; pinned; EULA accepted explicitly in the command; document the OSMF note). Keep cargo-dist `installers = ["shell","powershell"]` only (skip dist msi) to avoid two per-package MSIs and the cargo-wix generated-wxs coupling. Portable zip via `Compress-Archive target/release/fettle-app.exe,target/release/fettle.exe,LICENSE,README.md → Fettle-0.1.0-windows-x64.zip`; SHA256 via `Get-FileHash`/`sha256sum`.
- `packaging/windows/fettle.wxs` sketch (WiX v4+ schema; **sketch, NOT compiled — needs Windows CI runtime test**):
```xml
<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">
  <Package Name="Fettle" Manufacturer="Fettle contributors" Version="$(var.Version)"
           UpgradeCode="{8E2E7B1A-4C1D-4C55-9D0A-2F6B5D6E7A01}">
    <MajorUpgrade DowngradeErrorMessage="A newer version of Fettle is already installed." />
    <MediaTemplate EmbedCab="yes" />
    <StandardDirectory Id="ProgramFiles6432Folder"><Directory Id="INSTALLFOLDER" Name="Fettle" /></StandardDirectory>
    <StandardDirectory Id="ProgramMenuFolder"><Directory Id="AppMenuFolder" Name="Fettle" /></StandardDirectory>
    <Feature Id="Main" Title="Fettle"><ComponentGroupRef Id="AppFiles" /><ComponentGroupRef Id="AppShortcuts" /></Feature>
  </Package>
  <Fragment>
    <ComponentGroup Id="AppFiles" Directory="INSTALLFOLDER">
      <Component><File Source="$(var.BinDir)\fettle-app.exe" /></Component>
      <Component><File Source="$(var.BinDir)\fettle.exe" /></Component>
    </ComponentGroup>
    <ComponentGroup Id="AppShortcuts" Directory="AppMenuFolder">
      <Component Id="StartMenuShortcut">
        <Shortcut Id="FettleStartMenu" Name="Fettle" Target="[INSTALLFOLDER]fettle-app.exe" WorkingDirectory="INSTALLFOLDER" />
        <RegistryValue Root="HKCU" Key="Software\Fettle" Name="installed" Type="integer" Value="1" KeyPath="yes" />
      </Component>
    </ComponentGroup>
  </Fragment>
</Wix>
```
- CI step sketch (windows job): `dotnet tool install --global wix --version 7.0.1` → `wix build -arch x64 -acceptEula wix7 -d Version=$env:VERSION -d BinDir=target\release -o dist\Fettle-$env:VERSION-windows-x64.msi packaging\windows\fettle.wxs` → `Compress-Archive` zip → `actions/upload-artifact@v7`. All Windows-side steps = **UNVERIFIED residual** (charter D4).

## 3. macOS unsigned DMG (macOS runner only; UNVERIFIED on Linux)

`.app` layout: `Fettle.app/Contents/Info.plist`, `Contents/MacOS/fettle-app`, `Contents/Resources/AppIcon.icns`. Minimum Info.plist keys: `CFBundleIdentifier=org.fettle.Fettle`, `CFBundleName=Fettle`, `CFBundleDisplayName=Fettle`, `CFBundleExecutable=fettle-app`, `CFBundlePackageType=APPL`, `CFBundleShortVersionString=0.1.0`, `CFBundleVersion=0.1.0`, `CFBundleIconFile=AppIcon`, `LSMinimumSystemVersion=11.0`, `NSHighResolutionCapable=true`. Put full plist in `packaging/macos/Info.plist`.
Build script (`packaging/macos/dmg.sh`, run on macos-latest; standard macOS tools):
```sh
set -e
VERSION=0.1.0
APP="dist/Fettle.app"; rm -rf "$APP" dist/AppIcon.iconset; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/AppIcon.iconset
cp target/release/fettle-app "$APP/Contents/MacOS/fettle-app"
cp packaging/macos/Info.plist "$APP/Contents/Info.plist"
# 1024px source -> iconset -> icns
S=assets/icon-1024.png; I=dist/AppIcon.iconset
sips -z 16 16 "$S" --out "$I/icon_16x16.png" >/dev/null;     sips -z 32 32 "$S" --out "$I/icon_16x16@2x.png" >/dev/null
sips -z 32 32 "$S" --out "$I/icon_32x32.png" >/dev/null;     sips -z 64 64 "$S" --out "$I/icon_32x32@2x.png" >/dev/null
sips -z 128 128 "$S" --out "$I/icon_128x128.png" >/dev/null; sips -z 256 256 "$S" --out "$I/icon_128x128@2x.png" >/dev/null
sips -z 256 256 "$S" --out "$I/icon_256x256.png" >/dev/null; sips -z 512 512 "$S" --out "$I/icon_256x256@2x.png" >/dev/null
sips -z 512 512 "$S" --out "$I/icon_512x512.png" >/dev/null; cp "$S" "$I/icon_512x512@2x.png"
iconutil -c icns "$I" -o "$APP/Contents/Resources/AppIcon.icns"
mkdir -p dist/dmg && cp -R "$APP" dist/dmg/
hdiutil create -volname Fettle -srcfolder dist/dmg -ov -format UDZO "dist/Fettle-${VERSION}-macos-$(uname -m).dmg"
```
(Commands are the standard `sips`/`iconutil`/`hdiutil` usage; cannot be executed on Linux → UNVERIFIED.) Optional ad-hoc sign `codesign --force --deep --sign - "$APP"` does not remove Gatekeeper quarantine for downloaded DMGs. User note for unsigned builds: right-click ▸ Open, or `xattr -dr com.apple.quarantine /Applications/Fettle.app`. App is a single Mach-O `fettle-app` (winit/wgpu static via Rust; system frameworks only).

## 4. Linux AppImage (VERIFIED end-to-end on this box)

- Tool: **appimagetool 1.9.1** (2025-11-18; earlier 1.9.0 2024-08-08; plus a rolling `continuous` tag). Pinned URL: `https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage` (HEAD → 302 → 200; downloaded 15,092,216 B). Note: the 1.9.1 asset reports itself as "appimagetool, continuous build (git version 8c8c91f), build 296 built on 2025-12-04" and **downloads the latest type-2 runtime from AppImage/type2-runtime releases at build time** (README Changelog) — pin with `--runtime-file`/`APPIMAGETOOL_RUNTIME_FILE` if offline reproducibility matters.
- Runs here directly (`libfuse2` present: `/usr/lib/libfuse.so.2`) and with `--appimage-extract-and-run` (both printed the version ✓). On distros without libfuse2 the type-2 AppImage needs `--appimage-extract-and-run` / `APPIMAGE_EXTRACT_AND_RUN=1` to run at all — same for the app's own AppImage on such hosts; document it.
- `ARCH=x86_64` required when binaries/AppRun don't let appimagetool infer arch; `VERSION=0.1.0` is inserted into the root desktop file/by appimagetool when no destination is passed; `-n/--no-appstream` skips AppStream checks (README + `--help`).
- AppDir layout (tested): `AppDir/AppRun` (executable), `AppDir/org.fettle.Fettle.desktop`, `AppDir/org.fettle.Fettle.png` (+ symlink/copy `.DirIcon`), `AppDir/usr/bin/fettle-app`, optional `AppDir/usr/bin/fettle`. AppRun:
```sh
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
exec fettle-app "$@"
```
  Desktop file: `[Desktop Entry] Type=Application Name=Fettle Comment=Repair, reshape and combine 3D-printable models Exec=fettle-app Icon=org.fettle.Fettle Categories=Graphics;3DGraphics; Terminal=false StartupWMClass=org.fettle.Fettle` (Exec must be `fettle-app`, not `%F` — see §8).
- Build + smoke (verified with a stub binary): `VERSION=0.1.0 ARCH=x86_64 ./appimagetool-x86_64.AppImage AppDir Fettle-0.1.0-x86_64.AppImage` → "Success", 948,728 B output; `./Fettle-test-x86_64.AppImage --version` → `fettle-app 0.1.0` exit 0; `--appimage-extract-and-run --version` same. Real app: `./Fettle-0.1.0-x86_64.AppImage --smoke-frames 60 --screenshot shot.png` is the smoke candidate (Stage 2/needs runtime test on this box).
- KDE Wayland: AppImage is an unsandboxed process inheriting `WAYLAND_DISPLAY`; winit picks Wayland; Vulkan loader `libvulkan.so.1` and NVIDIA/ Mesa userspace come from the host (see §8) — no special AppImage flag. Do not bundle graphics drivers.

## 5. Flatpak (runtimes verified installed here; build script is engineer's to run)

- Local state: `flatpak list --runtime` shows **`org.freedesktop.Platform` 24.08 (freedesktop-sdk-24.08.37)** and **`org.freedesktop.Sdk` 24.08** installed (also 20.08/25.08/26.08 platform), `org.freedesktop.Platform.GL.nvidia-620-85-02` (matches host driver 620.85.02), `flathub` remote configured, `flatpak-builder` 1.4.12 (pacman `flatpak-builder 1.4.12-1.1`), `appstreamcli` 1.2.3, no `appstream-compose` binary. Flags verified in `flatpak-builder --help`: `--user --install --force-clean --default-branch=BRANCH --install-deps-from=REMOTE`. (Charter said flatpak-builder 1.18.6 — actual `flatpak-builder --version` prints `flatpak-builder-1.4.12`.)
- Manifest `packaging/flatpak/org.fettle.Fettle.yml` (per docs.flatpak.org/en/latest/manifests.html: id/runtime/runtime-version/sdk/command; exported files must be prefixed with the app id; finish-args example):
```yaml
app-id: org.fettle.Fettle
runtime: org.freedesktop.Platform
runtime-version: '24.08'
sdk: org.freedesktop.Sdk
command: fettle-app
finish-args:
  - --socket=wayland
  - --socket=fallback-x11
  - --share=ipc
  - --device=dri
modules:
  - name: fettle
    buildsystem: simple
    build-commands:
      - install -Dm755 fettle-app /app/bin/fettle-app
      - install -Dm755 fettle /app/bin/fettle
      - install -Dm644 packaging/linux/org.fettle.Fettle.desktop /app/share/applications/org.fettle.Fettle.desktop
      - install -Dm644 assets/icon-512.png /app/share/icons/hicolor/512x512/apps/org.fettle.Fettle.png
      - install -Dm644 packaging/flatpak/org.fettle.Fettle.metainfo.xml /app/share/metainfo/org.fettle.Fettle.metainfo.xml
    sources:
      - type: dir
        path: ../..
```
  `path: ../..` is relative to the manifest file (`packaging/flatpak/` → repo root); flatpak-builder copies the tree — avoid shipping `target/`/`corpus/` inside the source dir (stage the two release binaries into a small dir before building, or exclude; exact `skip:` support in `type: dir` sources not verified here). `command: fettle-app` resolves in `/app/bin`.
- finish-args rationale (docs.flatpak.org/en/latest/sandbox-permissions.html): `--device=dri` for GPU/Vulkan; `--socket=wayland` + `--socket=fallback-x11` + `--share=ipc` are the documented GUI defaults. **Portals need no extra permissions**: default D-Bus policy allows talking to `org.freedesktop.portal.*` (quote: "only allowed to talk to names matching those patterns, the bus itself org.freedesktop.DBus and portal APIs of the form org.freedesktop.portal.*"), and a file chosen in the file chooser is implicitly granted to the app — so rfd's xdg-portal dialogs work with **no `--talk-name`, no `--filesystem=home`** (avoid blanket home). No network permission (no telemetry/network code).
- AppStream metainfo `packaging/flatpak/org.fettle.Fettle.metainfo.xml`: fields `type="desktop-application"`, `<id>org.fettle.Fettle</id>`, `<name>Fettle</name>`, `<summary>`, `<metadata_license>CC0-1.0</metadata_license>`, `<project_license>MIT</project_license>`, `<description><p>…</p></description>`, `<launchable type="desktop-id">org.fettle.Fettle.desktop</launchable>`, `<developer id="org.fettle"><name>Fettle contributors</name></developer>` (or legacy `<developer_name>`), `<url type="homepage">`, `<content_rating type="oars-1.1"/>` (optional), `<releases><release version="0.1.0" date="2026-12-17">…</release></releases>`. A sample with these fields validated locally: `appstreamcli validate --no-net sample.xml` → `✔ Validation was successful: pedantic: 1`, exit 0.
- Build + test: `flatpak-builder --user --install --force-clean --default-branch=stable target/flatpak-build packaging/flatpak/org.fettle.Fettle.yml` then `flatpak run org.fettle.Fettle --version` (must print `fettle-app 0.1.0`, exit 0). SDK 24.08 is already installed; on a fresh machine use `flatpak-builder --install-deps-from=flathub …` or `flatpak install --user flathub org.freedesktop.Sdk//24.08 org.freedesktop.Platform//24.08`. Running the GUI under the host KDE Wayland session via `flatpak run org.fettle.Fettle` is expected to work with `--socket=wayland` + `--device=dri` (+ the installed NVIDIA GL extension); UNVERIFIED here (only `--version` is in D4; don't claim GUI until run).

## 6. GitHub Actions (2026 versions)

- Current majors (GitHub releases API, 2026-12-17): `actions/checkout` **v7.0.1**; `actions/upload-artifact` **v7.0.2**; `actions/download-artifact` **v8.0.2**; `Swatinem/rust-cache` v2 (latest tag v2.9.3); `actions-rust-lang/setup-rust-toolchain` v2.0.2; `dtolnay/rust-toolchain` has no release tags — it is referenced by toolchain refs `@stable`, `@nightly` (existing `.github/workflows/ci.yml` already uses `dtolnay/rust-toolchain@stable` with `components: rustfmt, clippy`, `Swatinem/rust-cache@v2`, `actions/checkout@v4`, `actions/upload-artifact@v4`). Update `checkout` → v7 and `upload-artifact` → v7 in the phase-4 workflow edit; cargo-dist's own v0.34.0 config pins the same versions by SHA, corroborating them.
- Rust toolchain: repo has **no `rust-toolchain.toml`**; workspace `edition = "2024"`; egui 0.37/eframe 0.37 require **Rust 1.95** (registry `rust-version`), box has 1.100.1. Use `dtolnay/rust-toolchain@stable` for the 3-OS matrix (stable ⇒ ≥1.95) or pin `toolchain: 1.95.0` if reproducibility beats currency; README currently states no MSRV — add "Rust 1.95+" there (charter docs QA).
- Recommended CI shape (extend existing `ci.yml`): matrix `os: [ubuntu-latest, windows-latest, macos-latest]` running checkout@v7 → dtolnay/rust-toolchain@stable (components rustfmt, clippy) → Swatinem/rust-cache@v2 → `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask layers`, `python3 scripts/check-license-headers.py`; keep the ubuntu `bench` job + `mutation_smoke`; add a `fuzz-smoke` job.
- Fuzz-smoke job: `runs-on: ubuntu-latest`; `dtolnay/rust-toolchain@nightly`; cache with `Swatinem/rust-cache@v2` and `workspaces: |\n  . -> target\n  fuzz -> fuzz/target` (README: newline-separated `$workspace -> $target`, default `. -> target`); `cargo install cargo-fuzz --locked --version 0.13.2` (crates.io latest 0.13.2; installed here); `FUZZ_RUNS=20000 scripts/fuzz-smoke.sh` (script checks `cargo-fuzz` + `rustup toolchain list | grep nightly`, builds a seed via `target/release/fettle`, runs `cargo +nightly fuzz run <target> -- -runs=$RUNS -max_total_time=$MAX_TIME`; currently loops `fuzz_stl fuzz_obj fuzz_ply fuzz_3mf fuzz_fettle` — engineer must add `fuzz_repair` to the loop per D3). `fuzz/` is `exclude`d from the workspace but has its own `Cargo.toml`; `cargo fuzz` builds it independently (works with `exclude`).
- Release workflow (`release.yml`): `on: push: tags: ['v*']` + `workflow_dispatch`; `permissions: contents: write`; job `build` per OS produces artifacts, `actions/upload-artifact@v7`; job `release` (ubuntu) `actions/download-artifact@v8` + `gh release create/upload` or `softprops/action-gh-release@v2` with `GITHUB_TOKEN`. All GitHub-runner execution is **UNVERIFIED here** (no remote configured: `git remote -v` is empty).
- YAML lint locally: **PyYAML 6.0.3** is available (`python3 -c "import yaml; yaml.safe_load(open('f.yml'))"`); `ruby` and `actionlint` are not installed (install actionlint only if wanted; not required).

## 7. SPDX headers

- D6's approach is right: `scripts/check-license-headers.py` (~30 lines) scanning every `.rs` under `crates/`, `xtask/`, `fuzz/` (exclude `tools/verify/**`, `target`, generated dirs) for **first line exactly `// SPDX-License-Identifier: MIT`** (allow optional UTF-8 BOM / `#!` shebang only for scripts; Rust files: line 1), plus asserting `license = "MIT"` in workspace Cargo.toml/all crate Cargo.tomls and a `LICENSE` file exists; exit non-zero listing offenders. Header text: `// SPDX-License-Identifier: MIT` on its own line at the very top (before `//!` docs/`#![...]`).
- Standard tools checked: `reuse` 6.3.0 (PyPI; license expression `Apache-2.0 AND CC0-1.0 AND CC-BY-SA-4.0 AND GPL-3.0-or-later` — heavyweight, needs `REUSE.toml`/`.reuse/dep5` or per-file headers; `reuse lint` is nice but overkill for one license); `cargo-about` 0.9.3 (generates third-party dependency license reports, not source headers). Neither is needed; keep the in-repo Python checker (zero deps) — optionally mention `reuse lint` in CONTRIBUTING as an external check.

## 8. App-specific facts (CLI, desktop file, runtime)

- CLI (`crates/app/src/main.rs`): flags `--open <file>`, `--dialog-paths`, `--font-dir`, `--smoke-frames`, `--screenshot`, `--perf/--tris/--frames/--adapter/--json`, `--fps-probe`, `--stats`, `--present-mode`, `--frame-latency`, `--gpu`, `--no-software`, `--help/-h`, `--version`. **No positional file argument**: unknown args hit `other => err_exit("unknown argument '{other}'…", 2)`. `--version` → `fettle-app 0.1.0` (exit 0); `crates/cli` `fettle --version` → `fettle 0.1.0` (both verified in `target/release`). Window title `const TITLE = "Fettle — Repair. Reshape. Print."` (main.rs:11).
- **Desktop entry Exec**: because `%F`/`%U` would be passed as positional args and rejected with exit 2, use `Exec=fettle-app` (no field codes) for the menu launcher; file-manager open only works if the engineer adds positional file handling (then `Exec=fettle-app %F` and `MimeType=application/x-fettle-project;`), or register a separate `Exec=fettle-app --open %f` action (but plain `%f` expands to nothing on menu launch → missing value error, so separate action/different entry only). Ship `packaging/linux/org.fettle.Fettle.desktop`: `[Desktop Entry] Type=Application Name=Fettle Comment=Repair, reshape and combine 3D-printable models Exec=fettle-app Icon=org.fettle.Fettle Categories=Graphics;3DGraphics; Terminal=false StartupWMClass=org.fettle.Fettle`.
- **app_id / StartupWMClass**: `crates/app` builds `ViewportBuilder::default().with_title(TITLE).with_inner_size([1280,800]).with_min_inner_size([960,600])` — **no `with_app_id`** (grep main.rs:208-211). egui-winit sets the Wayland app_id only when `ViewportBuilder.app_id` is `Some` (`egui-winit-0.37.0/src/lib.rs:2378-2381`, `with_name(app_id, "")`); X11 gets no WM_CLASS from app_id (only x11 window-type attrs, `lib.rs:2416+`). **Recommendation**: engineer adds `.with_app_id("org.fettle.Fettle")` (matches D1 + Flatpak id + desktop basename); then `StartupWMClass=org.fettle.Fettle` is right on KDE Wayland; without it, KWin falls back to the binary name (`fettle-app`?) — UNVERIFIED; on X11/XWayland WM_CLASS matching is UNVERIFIED (use `fettle-app` fallback if needed).
- **Runtime libs**: `ldd target/release/fettle-app` → only `linux-vdso`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2` (same for `fettle`); winit/wgpu load Wayland/X11/xkbcommon/Vulkan at runtime. So Linux packages need **no bundled shared libs**; host must provide a Vulkan loader `libvulkan.so.1` + GPU userspace driver (AppImage), or the Flatpak runtime's Vulkan loader + `org.freedesktop.Platform.GL.*` extension (`--device=dri`). rfd on Linux 0.18 uses the xdg-desktop-portal over D-Bus (default features `xdg-portal, wayland`; verified Phase 3: `org.freedesktop.portal.Desktop` FileChooser v4 running, KDE backend active) — no GTK libs; in Flatpak portals are allowed by default (no finish-arg), on host the portal service must be running.
- Binary size note: `target/release/fettle-app` = 226,772,936 B (release profile keeps `debug = 1`); set `strip = "symbols"`/`strip = true` in `[profile.dist]` (or strip in packaging) to keep tarballs/AppImage/Flatpak sane.

## Sources

- cargo-dist v0.34.0: crates.io `cargo-dist 0.34.0`; book (tag v0.34.0) `book/src/reference/config.md`, `installers/{index,msi,other}.md`, `artifacts/checksums.md`, `workspaces/{simple-guide,workspace-guide}.md`, `ci/index.md`; template `cargo-dist/templates/ci/github/release.yml.j2`; repo `dist-workspace.toml`; binary test: `dist plan --tag v0.1.0` on synthetic workspace (scratch `p3/p4/dw`).
- Windows: `docs.firegiant.com/wix/using-wix/` (wix.exe .NET tool, `dotnet tool install --global wix`), `docs.firegiant.com/wix/tools/wixexe/` (`wix build -arch -d -o`), `docs.firegiant.com/wix/osmf/` + `whatsnew/` (OSMF fee ≥$10k, `-acceptEula wix7`, v6 introduced fee), GitHub releases wixtoolset/wix v7.0.1 (2026-10-26); `actions/runner-images` `images/windows/Windows2025-Readme.md` (WiX 3.14.1.8722 line 90, InnoSetup 6.7.1) and `Windows2022-Readme.md` (NSIS 3.10 line 80, WiX 3.14 line 92); crates.io `cargo-wix 0.3.9`.
- macOS: standard `sips`/`iconutil`/`hdiutil` usage (macOS-only, UNVERIFIED here); Info.plist keys per Apple Core Foundation bundle keys.
- AppImage: github.com/AppImage/appimagetool (README usage/env vars/changelog) + release 1.9.1 asset downloaded and executed here; `docs.appimage.org` troubleshooting (FUSE2 note).
- Flatpak: `docs.flatpak.org/en/latest/sandbox-permissions.html` (portals default allow `org.freedesktop.portal.*`; finish-args example; --device=dri, --share=ipc, --socket=wayland/fallback-x11), `docs.flatpak.org/en/latest/manifests.html` (id/runtime/runtime-version/sdk/command, app-id-prefixed exports); local `flatpak list --runtime`, `flatpak-builder --help/--version` (1.4.12), `appstreamcli validate --no-net` (AppStream 1.2.3).
- Actions versions: GitHub releases API for actions/checkout v7.0.1, actions/upload-artifact v7.0.2, actions/download-artifact v8.0.2, Swatinem/rust-cache v2.9.3, actions-rust-lang/setup-rust-toolchain v2.0.2; Swatinem/rust-cache README (`workspaces` format); crates.io cargo-fuzz 0.13.2; local `python3 -c "import yaml"` PyYAML 6.0.3.
- SPDX: crates.io cargo-about 0.9.3; PyPI reuse 6.3.0; repo `crates/app/src/main.rs`, `egui-winit-0.37.0/src/lib.rs:2378-2381`, `ldd` outputs, `.github/workflows/ci.yml`, `scripts/fuzz-smoke.sh`, `fuzz/Cargo.toml`.
