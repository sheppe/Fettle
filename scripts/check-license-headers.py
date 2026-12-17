#!/usr/bin/env python3
"""Verify MIT SPDX headers and license metadata (Phase 4 / D6).

Stdlib-only. Checks:
  * every .rs under crates/, xtask/ and fuzz/ (excluding any target/ dir)
    contains `// SPDX-License-Identifier: MIT` in its first two lines;
  * root Cargo.toml [workspace.package] declares license = "MIT";
  * LICENSE exists and contains `MIT License`.

Usage: scripts/check-license-headers.py [--fix]
Exit 0 when clean, 1 when anything is missing. --fix prepends the SPDX line
(as line 1, or line 2 after a `#!` shebang) to Rust files that lack it.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPDX = "// SPDX-License-Identifier: MIT"
SCAN_DIRS = ("crates", "xtask", "fuzz")


def rust_files() -> list[Path]:
    out: list[Path] = []
    for d in SCAN_DIRS:
        base = ROOT / d
        if not base.exists():
            continue
        for p in sorted(base.rglob("*.rs")):
            if "target" in p.parts:
                continue
            out.append(p)
    return out


def has_header(p: Path) -> bool:
    try:
        lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return False
    return any(line.strip() == SPDX for line in lines[:2])


def fix_file(p: Path) -> bool:
    text = p.read_text(encoding="utf-8")
    lines = text.splitlines(keepends=True)
    if any(line.strip() == SPDX for line in lines[:2]):
        return False
    if lines and lines[0].startswith("#!"):
        lines.insert(1, SPDX + "\n")
    else:
        lines.insert(0, SPDX + "\n")
    p.write_text("".join(lines), encoding="utf-8")
    return True


def check_cargo_toml() -> tuple[bool, str]:
    p = ROOT / "Cargo.toml"
    if not p.exists():
        return False, "Cargo.toml missing"
    text = p.read_text(encoding="utf-8")
    m = re.search(r"^\[workspace\.package\]\s*$(.*?)(?=^\[|\Z)", text, re.M | re.S)
    if not m:
        return False, "Cargo.toml has no [workspace.package] section"
    section = m.group(1)
    if re.search(r'^\s*license\s*=\s*"MIT"\s*$', section, re.M):
        return True, 'Cargo.toml [workspace.package] license = "MIT"'
    return False, 'Cargo.toml [workspace.package] missing license = "MIT"'


def check_license_file() -> tuple[bool, str]:
    p = ROOT / "LICENSE"
    if not p.exists():
        return False, "LICENSE file missing"
    text = p.read_text(encoding="utf-8", errors="replace")
    if "MIT License" not in text:
        return False, "LICENSE does not contain 'MIT License'"
    return True, "LICENSE contains 'MIT License'"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--fix", action="store_true", help="prepend missing SPDX headers")
    args = ap.parse_args()

    files = rust_files()
    missing = [p for p in files if not has_header(p)]
    fixed: list[Path] = []
    if args.fix and missing:
        for p in missing:
            if fix_file(p):
                fixed.append(p)
        missing = [p for p in files if not has_header(p)]

    ok_toml, msg_toml = check_cargo_toml()
    ok_lic, msg_lic = check_license_file()
    print(f"license-headers: scanned {len(files)} Rust files under {', '.join(SCAN_DIRS)}/ (target/ excluded)")
    if fixed:
        print(f"license-headers: fixed {len(fixed)} file(s)")
    for p in missing:
        print(f"MISSING {p.relative_to(ROOT)}")
    print(("PASS " if ok_toml else "FAIL ") + msg_toml)
    print(("PASS " if ok_lic else "FAIL ") + msg_lic)
    ok = not missing and ok_toml and ok_lic
    print(
        f"RESULT: {'PASS' if ok else 'FAIL'} — {len(files) - len(missing)}/{len(files)} files with SPDX, "
        f"{len(missing)} missing"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
