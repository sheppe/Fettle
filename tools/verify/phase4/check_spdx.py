#!/usr/bin/env python3
"""Independent Phase 4 SPDX/license checker (D6). Stdlib only.
Fails if any .rs under crates/, xtask/, fuzz/ (excluding target dirs) lacks
`// SPDX-License-Identifier: MIT` in its first 2 lines, or workspace
Cargo.toml license != MIT, or LICENSE missing / not MIT License.
Exit 0 pass / 1 fail. Optional --json <path>.
"""
from __future__ import annotations
import argparse, json, re, sys, tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
SPDX = "// SPDX-License-Identifier: MIT"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    args = ap.parse_args()
    checks = []
    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(("PASS" if ok else "FAIL"), name, "" if ok else json.dumps(detail)[:500])

    roots = [REPO / "crates", REPO / "xtask", REPO / "fuzz"]
    rs_files = []
    for root in roots:
        if not root.is_dir():
            chk(f"directory_exists:{root.relative_to(REPO)}", False)
            continue
        chk(f"directory_exists:{root.relative_to(REPO)}", True)
        for p in sorted(root.rglob("*.rs")):
            if "target" in p.relative_to(REPO).parts:
                continue
            rs_files.append(p)
    missing = []
    for p in rs_files:
        lines = p.read_text(errors="replace").splitlines()[:2]
        if not any(SPDX in ln for ln in lines):
            missing.append({"file": str(p.relative_to(REPO)),
                            "first_lines": lines[:2]})
    chk("spdx_header_all_rs_first_2_lines", not missing,
        {"files_checked": len(rs_files), "missing_count": len(missing), "missing": missing[:40]})

    cargo = REPO / "Cargo.toml"
    license_ok = False
    detail = None
    if cargo.is_file():
        try:
            d = tomllib.loads(cargo.read_text())
            lic = d.get("workspace", {}).get("package", {}).get("license")
            license_ok = lic == "MIT"
            detail = {"workspace.package.license": lic}
        except Exception as e:
            detail = {"error": str(e)}
    else:
        detail = {"error": "Cargo.toml missing"}
    chk("workspace_package_license_mit", license_ok, detail)

    lic_file = REPO / "LICENSE"
    lic_text = lic_file.read_text(errors="replace") if lic_file.is_file() else ""
    chk("license_file_exists", lic_file.is_file())
    chk("license_contains_MIT_License", "MIT License" in lic_text)
    passed = all(c["ok"] for c in checks)
    out = {"schema": "fettle.verify.phase4_spdx/1", "passed": passed,
           "files_checked": len(rs_files), "missing_headers": len(missing),
           "checks": checks}
    if args.json:
        p = Path(args.json); p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(out, indent=2) + "\n")
    print(f"SPDX CHECK: {'PASS' if passed else 'FAIL'} — {len(rs_files)} rs files, "
          f"{len(missing)} missing headers")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
