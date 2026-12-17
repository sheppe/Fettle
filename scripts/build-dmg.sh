#!/usr/bin/env bash
# Convenience wrapper: see packaging/macos/dmg.sh (macOS only).
set -euo pipefail
exec "$(dirname "${BASH_SOURCE[0]}")/../packaging/macos/dmg.sh" "$@"
