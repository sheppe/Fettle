#!/usr/bin/env python3
"""Independent Phase 4 packaging checker (P4-B). Stdlib + PIL/PNG header parse.
Checks dist-workspace.toml targets, Linux desktop file + Exec, Flatpak manifest,
metainfo XML, assets icons, Windows files, macOS Info.plist, shell syntax.
Exit 0 pass / 1 fail. Optional --json <path>.
"""
from __future__ import annotations
import argparse, configparser, json, plistlib, re, struct, subprocess, sys, tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]


def load_yaml(path):
    try:
        import yaml
        return yaml.safe_load(path.read_text())
    except ImportError:
        return None
    except Exception as e:
        raise ValueError(f"invalid YAML: {e}")


def png_size(path):
    b = path.read_bytes()
    if len(b) < 24 or b[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    w, h = struct.unpack(">II", b[16:24])
    return w, h


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    args = ap.parse_args()
    checks = []
    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(("PASS" if ok else "FAIL"), name, "" if ok else json.dumps(detail, default=str)[:500])

    # --- cargo-dist config
    dw = REPO / "dist-workspace.toml"
    chk("dist_workspace_toml_exists", dw.is_file())
    targets_blob = ""
    if dw.is_file():
        try:
            d = tomllib.loads(dw.read_text())
            chk("dist_workspace_toml_parses", True)
            flat = json.dumps(d)
            targets_blob = flat.lower()
            # collect any strings that look like target triples
            def collect(o):
                if isinstance(o, dict):
                    for v in o.values(): collect(v)
                elif isinstance(o, list):
                    for v in o: collect(v)
                elif isinstance(o, str):
                    triples.append(o.lower())
            triples = []
            collect(d)
        except Exception as e:
            chk("dist_workspace_toml_parses", False, str(e))
            triples = []
    else:
        chk("dist_workspace_toml_parses", False, "missing")
        triples = []
    tris = set(triples)
    linux_ok = any(t.startswith("x86_64-unknown-linux") for t in tris)
    win_ok = any(t.startswith("x86_64-pc-windows") for t in tris)
    mac_ok = any(t.startswith("x86_64-apple-darwin") or t.startswith("aarch64-apple-darwin")
                 for t in tris)
    chk("dist_targets_linux_x86_64", linux_ok, {"targets": sorted(tris)})
    chk("dist_targets_windows_x86_64", win_ok, {"targets": sorted(tris)})
    chk("dist_targets_macos_x86_64_or_aarch64", mac_ok, {"targets": sorted(tris)})

    # --- Linux desktop file
    linux_dir = REPO / "packaging/linux"
    desktop_files = sorted(linux_dir.glob("*.desktop")) if linux_dir.is_dir() else []
    chk("linux_desktop_file_exists", bool(desktop_files),
        {"files": [str(p.relative_to(REPO)) for p in desktop_files]})
    if desktop_files:
        dp = desktop_files[0]
        txt = dp.read_text()
        kv = {}
        for line in txt.splitlines():
            line = line.strip()
            if "=" in line and not line.startswith("#") and not line.startswith("["):
                k, v = line.split("=", 1)
                kv[k.strip()] = v.strip()
        req = ["Type", "Name", "Exec", "Icon", "Categories", "Terminal"]
        missing = [k for k in req if k not in kv]
        chk("desktop_required_keys", not missing, {"missing": missing, "keys": sorted(kv)})
        chk("desktop_type_application", kv.get("Type") == "Application", kv.get("Type"))
        chk("desktop_terminal_false", kv.get("Terminal", "").lower() == "false", kv.get("Terminal"))
        exec_val = kv.get("Exec", "")
        # app accepts flags only; %F/%U/%f/%u would pass a positional path
        bad_codes = [c for c in ("%F", "%U", "%f", "%u") if c in exec_val]
        plausible = bool(exec_val) and ("fettle-app" in exec_val or "fettle" in exec_val) and not bad_codes
        chk("desktop_exec_plausible_no_path_field_codes", plausible,
            {"Exec": exec_val, "forbidden_field_codes": bad_codes})
        chk("desktop_icon_org_fettle_Fettle", "org.fettle.Fettle" in kv.get("Icon", ""),
            kv.get("Icon"))

    # --- Flatpak manifest + metainfo
    fp_dir = REPO / "packaging/flatpak"
    fp_yml = sorted(fp_dir.glob("*.yml")) + sorted(fp_dir.glob("*.yaml")) if fp_dir.is_dir() else []
    chk("flatpak_manifest_exists", bool(fp_yml),
        {"files": [str(p.relative_to(REPO)) for p in fp_yml]})
    if fp_yml:
        fp_path = fp_yml[0]
        try:
            m = load_yaml(fp_path)
            chk("flatpak_manifest_yaml_parses", isinstance(m, dict))
        except Exception as e:
            m = None
            chk("flatpak_manifest_yaml_parses", False, str(e))
        if isinstance(m, dict):
            fid = m.get("id") or m.get("app-id")
            chk("flatpak_id_org_fettle_Fettle", fid == "org.fettle.Fettle", fid)
            chk("flatpak_runtime_sdk_present", bool(m.get("runtime")) and bool(m.get("sdk")),
                {"runtime": m.get("runtime"), "sdk": m.get("sdk")})
            fa = m.get("finish-args", []) or []
            fa_str = " ".join(str(x) for x in fa)
            chk("flatpak_finish_args_wayland_socket", "--socket=wayland" in fa_str, fa)
            chk("flatpak_finish_args_dri_device", "--device=dri" in fa_str, fa)
            mtext = json.dumps(m, default=str)
            chk("flatpak_module_installs_fettle_app",
                bool(re.search(r"fettle-app", mtext)) and
                bool(re.search(r"(install|cp |mv |/app/bin|bin)", mtext, re.I)),
                {"note": "manifest mentions fettle-app install step"})
    metainfo_candidates = []
    if (REPO / "packaging").is_dir():
        metainfo_candidates = sorted((REPO / "packaging").rglob("*.metainfo.xml")) + \
            sorted((REPO / "packaging").rglob("*.appdata.xml"))
    if not metainfo_candidates and (REPO / "packaging").is_dir():
        metainfo_candidates = sorted((REPO / "packaging").rglob("*.xml"))
    if metainfo_candidates:
        mp = metainfo_candidates[0]
        try:
            tree = ET.fromstring(mp.read_text())
            chk("metainfo_xml_well_formed", True, str(mp.relative_to(REPO)))
        except Exception as e:
            tree = None
            chk("metainfo_xml_well_formed", False, str(e))
        if tree is not None:
            def local(tag): return tag.split("}")[-1]
            elems = list(tree.iter())
            ids = [e.text.strip() for e in elems if local(e.tag) == "id" and e.text]
            names = [e.text.strip() for e in elems if local(e.tag) == "name" and e.text]
            summaries = [e.text.strip() for e in elems if local(e.tag) == "summary" and e.text]
            launches = [(e.get("type"), e.text.strip() if e.text else "")
                        for e in elems if local(e.tag) == "launchable"]
            chk("metainfo_id_org_fettle_Fettle", "org.fettle.Fettle" in ids, ids)
            chk("metainfo_name_summary_present", bool(names) and bool(summaries),
                {"name": names[:2], "summary": summaries[:2]})
            chk("metainfo_launchable_desktop_id",
                any(t == "desktop-id" and "org.fettle.Fettle.desktop" in v for t, v in launches),
                launches)
    else:
        for n in ("metainfo_xml_well_formed", "metainfo_id_org_fettle_Fettle",
                  "metainfo_name_summary_present", "metainfo_launchable_desktop_id"):
            chk(n, False, "no metainfo xml under packaging/")

    # --- icons / assets
    assets = REPO / "assets"
    chk("assets_icon_svg_exists", (assets / "icon.svg").is_file() and
        (assets / "icon.svg").stat().st_size > 0,
        {"bytes": (assets / "icon.svg").stat().st_size if (assets / "icon.svg").is_file() else 0})
    for sz in (256, 512, 1024):
        p = assets / f"icon-{sz}.png"
        ok = False; detail = {"path": str(p.relative_to(REPO))}
        if p.is_file():
            wh = png_size(p)
            detail["size"] = wh
            ok = wh is not None and wh[0] == wh[1] and wh[0] >= sz
        chk(f"assets_icon_png_{sz}_square_ge_{sz}", ok, detail)

    # --- Windows files
    win_dir = REPO / "packaging/windows"
    win_files = [p for p in win_dir.rglob("*") if p.is_file()] if win_dir.is_dir() else []
    chk("windows_packaging_files_exist", bool(win_files),
        {"files": [str(p.relative_to(REPO)) for p in win_files[:20]]})

    # --- macOS Info.plist
    mac_dir = REPO / "packaging/macos"
    plists = sorted(mac_dir.rglob("Info.plist")) if mac_dir.is_dir() else []
    chk("macos_info_plist_exists", bool(plists),
        {"files": [str(p.relative_to(REPO)) for p in plists]})
    if plists:
        try:
            pl = plistlib.loads(plists[0].read_bytes())
            chk("macos_info_plist_parses", isinstance(pl, dict))
            chk("macos_bundle_identifier", pl.get("CFBundleIdentifier") == "org.fettle.Fettle",
                pl.get("CFBundleIdentifier"))
            chk("macos_bundle_executable_present", bool(pl.get("CFBundleExecutable")),
                pl.get("CFBundleExecutable"))
        except Exception as e:
            chk("macos_info_plist_parses", False, str(e))
            chk("macos_bundle_identifier", False, "plist unreadable")
            chk("macos_bundle_executable_present", False, "plist unreadable")

    # --- shell syntax
    sh_files = sorted((REPO / "scripts").glob("*.sh")) if (REPO / "scripts").is_dir() else []
    if (REPO / "packaging").is_dir():
        sh_files += sorted((REPO / "packaging").rglob("*.sh"))
    bad_sh = []
    for s in sh_files:
        r = subprocess.run(["bash", "-n", str(s)], capture_output=True, text=True)
        if r.returncode != 0:
            bad_sh.append({"file": str(s.relative_to(REPO)), "stderr": r.stderr.strip()})
    chk("shell_syntax_bash_n", not bad_sh,
        {"files_checked": len(sh_files), "errors": bad_sh})

    passed = all(c["ok"] for c in checks)
    out = {"schema": "fettle.verify.phase4_packaging/1", "passed": passed,
           "checks": checks}
    if args.json:
        p = Path(args.json); p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(out, indent=2, default=str) + "\n")
    print(f"PACKAGING CHECK: {'PASS' if passed else 'FAIL'} — {len(checks)} checks")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
