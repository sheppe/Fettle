#!/usr/bin/env bash
# Build an unsigned macOS DMG for Fettle (macOS runners only; uses sips,
# iconutil, hdiutil). Outputs dist/Fettle-<version>-macos-<arch>.dmg + .sha256.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
for tool in sips iconutil hdiutil; do command -v "$tool" >/dev/null 2>&1 || { echo "dmg: $tool not found (macOS only)" >&2; exit 2; }; done
VERSION="0.2.0"
ARCH="$(uname -m)"
if [ "${SKIP_BUILD:-0}" != "1" ]; then cargo build --release -p fettle-app -p fettle-cli; fi
APP="dist/dmg/Fettle.app"
rm -rf dist/dmg dist/AppIcon.iconset
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/AppIcon.iconset dist
cp target/release/fettle-app "$APP/Contents/MacOS/fettle-app"
cp target/release/fettle "$APP/Contents/MacOS/fettle"
cp packaging/macos/Info.plist "$APP/Contents/Info.plist"
S=assets/icon-1024.png; I=dist/AppIcon.iconset
sips -z 16 16 "$S" --out "$I/icon_16x16.png" >/dev/null
sips -z 32 32 "$S" --out "$I/icon_16x16@2x.png" >/dev/null
sips -z 32 32 "$S" --out "$I/icon_32x32.png" >/dev/null
sips -z 64 64 "$S" --out "$I/icon_32x32@2x.png" >/dev/null
sips -z 128 128 "$S" --out "$I/icon_128x128.png" >/dev/null
sips -z 256 256 "$S" --out "$I/icon_128x128@2x.png" >/dev/null
sips -z 256 256 "$S" --out "$I/icon_256x256.png" >/dev/null
sips -z 512 512 "$S" --out "$I/icon_256x256@2x.png" >/dev/null
sips -z 512 512 "$S" --out "$I/icon_512x512.png" >/dev/null
cp "$S" "$I/icon_512x512@2x.png"
iconutil -c icns "$I" -o "$APP/Contents/Resources/AppIcon.icns"
OUT="dist/Fettle-${VERSION}-macos-${ARCH}.dmg"
hdiutil create -volname Fettle -srcfolder dist/dmg -ov -format UDZO "$OUT"
( cd dist && shasum -a 256 "$(basename "$OUT")" > "$(basename "$OUT").sha256" )
echo "wrote $OUT and $OUT.sha256"
