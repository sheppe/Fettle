#!/usr/bin/env bash
# Build a Linux x86_64 AppImage for Fettle using pinned appimagetool.
# Outputs: dist/Fettle-<version>-<arch>.AppImage + .sha256
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
source "${CARGO_HOME:-$HOME/.cargo}/env" 2>/dev/null || true
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
VERSION="${VERSION:-0.1.0}"
MACHINE="$(uname -m)"
case "$MACHINE" in
  x86_64|amd64) ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *) echo "build-appimage: unsupported architecture $MACHINE" >&2; exit 2 ;;
esac
if [ "$ARCH" != "x86_64" ]; then
  echo "build-appimage: only x86_64 appimagetool is pinned in this script (got $ARCH)" >&2
  exit 2
fi
TOOL_URL="https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage"
TOOL_SHA256="ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0"
TOOL="target/tools/appimagetool-1.9.1.AppImage"
mkdir -p target/tools dist
if [ ! -x "$TOOL" ] || ! printf '%s  %s\n' "$TOOL_SHA256" "$TOOL" | sha256sum -c - >/dev/null 2>&1; then
  echo "build-appimage: downloading pinned appimagetool..."
  curl -fsSL -o "$TOOL.tmp" "$TOOL_URL"
  printf '%s  %s\n' "$TOOL_SHA256" "$TOOL.tmp" | sha256sum -c - >/dev/null
  mv "$TOOL.tmp" "$TOOL"
  chmod +x "$TOOL"
fi
if [ "${SKIP_BUILD:-0}" != "1" ]; then
  cargo build --release -p fettle-app -p fettle-cli
fi
APPDIR="target/appimage/AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/512x512/apps"
cp target/release/fettle-app "$APPDIR/usr/bin/fettle-app"
cp target/release/fettle "$APPDIR/usr/bin/fettle"
cp assets/icon-512.png "$APPDIR/org.fettle.Fettle.png"
cp assets/icon-512.png "$APPDIR/.DirIcon"
cp assets/icon-512.png "$APPDIR/usr/share/icons/hicolor/512x512/apps/org.fettle.Fettle.png"
cp packaging/linux/org.fettle.Fettle.desktop "$APPDIR/org.fettle.Fettle.desktop"
cp packaging/linux/org.fettle.Fettle.desktop "$APPDIR/usr/share/applications/org.fettle.Fettle.desktop"
cat > "$APPDIR/AppRun" <<'APPRUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
exec fettle-app "$@"
APPRUN
chmod +x "$APPDIR/AppRun"
OUT="dist/Fettle-${VERSION}-${ARCH}.AppImage"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$ARCH" VERSION="$VERSION" "$TOOL" --no-appstream "$APPDIR" "$OUT"
chmod +x "$OUT"
( cd dist && sha256sum "$(basename "$OUT")" > "$(basename "$OUT").sha256" )
echo "wrote $OUT and $OUT.sha256"
