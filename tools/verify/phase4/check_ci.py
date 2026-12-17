#!/usr/bin/env python3
"""Independent Phase 4 CI workflow checker (P4-B). Stdlib + PyYAML if available.
Checks .github/workflows/ci.yml: 3-OS matrix, fmt/clippy/test/layers/license
steps, bench job (fettle-bench all + check-bench-regression.py), fuzz-smoke
job; release.yml exists with tag v* trigger; action pins reported and
@master/@main/unpinned flagged.
Exit 0 pass / 1 fail. Optional --json <path>.
"""
from __future__ import annotations
import argparse, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
WF = REPO / ".github/workflows"


def load_yaml(path):
    try:
        import yaml
        return yaml.safe_load(path.read_text()), "pyyaml"
    except ImportError:
        # minimal fallback: return raw text marker => structural text checks
        return {"__raw__": path.read_text()}, "text-fallback"
    except Exception:
        return {"__raw__": path.read_text()}, "text-fallback-invalid-yaml"


def flatten_text(obj):
    if isinstance(obj, dict):
        return "\n".join(flatten_text(v) for v in obj.values())
    if isinstance(obj, list):
        return "\n".join(flatten_text(v) for v in obj)
    return "" if obj is None else str(obj)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    args = ap.parse_args()
    checks = []
    def chk(name, ok, detail=None):
        checks.append({"name": name, "ok": bool(ok), "detail": detail})
        print(("PASS" if ok else "FAIL"), name, "" if ok else json.dumps(detail)[:500])

    ci_path = WF / "ci.yml"
    chk("ci_yml_exists", ci_path.is_file())
    ci_text = ci_path.read_text() if ci_path.is_file() else ""
    ci, method = load_yaml(ci_path) if ci_path.is_file() else ({}, "missing")
    chk("ci_yaml_parses", isinstance(ci, dict) and "__raw__" not in ci, {"method": method})
    blob = ci_text if "__raw__" in ci else json.dumps(ci)
    flat = flatten_text(ci)
    jobs = ci.get("jobs", {}) if "__raw__" not in ci else {}

    # 3-OS matrix anywhere in ci.yml
    matrix_os = set(re.findall(r"\b(ubuntu-latest|windows-latest|macos-latest)\b", ci_text))
    chk("ci_matrix_3_os", {"ubuntu-latest", "windows-latest", "macos-latest"} <= matrix_os,
        {"found": sorted(matrix_os)})
    # required step commands (textual search over workflow)
    def has(*pats):
        return any(re.search(p, ci_text, re.I) for p in pats)
    chk("step_fmt_check", has(r"cargo fmt[^\n]*--check", r"\bfmt-check\b"), None)
    chk("step_clippy", has(r"cargo clippy[^\n]*-D warnings", r"\bclippy\b"), None)
    chk("step_cargo_test", has(r"cargo test\b"), None)
    chk("step_xtask_layers", has(r"xtask layers"), None)
    chk("step_license_check", has(r"check-license-headers\.py", r"\bmake license\b"), None)
    chk("ci_bench_job", has(r"fettle-bench all") and has(r"check-bench-regression\.py"),
        {"fettle_bench_all": has(r"fettle-bench all"),
         "regression_script": has(r"check-bench-regression\.py")})
    chk("ci_fuzz_smoke_job", has(r"fuzz-smoke\.sh", r"fuzz_smoke", r"fuzz-smoke"),
        None)
    # if parsed, ensure bench/fuzz are jobs not just comments
    if jobs:
        job_names = list(jobs.keys())
        bench_jobs = [n for n, j in jobs.items() if "fettle-bench all" in flatten_text(j)]
        fuzz_jobs = [n for n, j in jobs.items() if "fuzz-smoke" in flatten_text(j)]
        chk("ci_bench_job_exists", bool(bench_jobs), {"jobs": job_names, "bench_jobs": bench_jobs})
        chk("ci_fuzz_smoke_job_exists", bool(fuzz_jobs), {"fuzz_jobs": fuzz_jobs})
    else:
        chk("ci_jobs_parsed", False, {"method": method})

    rel_path = WF / "release.yml"
    chk("release_yml_exists", rel_path.is_file())
    rel_text = rel_path.read_text() if rel_path.is_file() else ""
    rel, rmethod = load_yaml(rel_path) if rel_path.is_file() else ({}, "missing")
    chk("release_yaml_parses", isinstance(rel, dict) and "__raw__" not in rel, {"method": rmethod})
    tags_ok = bool(re.search(r"tags\s*:\s*(?:\n\s*-\s*['\"]?v\*|\[[^\]]*v\*)", rel_text)) \
        or bool(re.search(r"['\"]v\*['\"]", rel_text))
    if "__raw__" not in rel:
        on = rel.get("on") or rel.get(True) or {}
        if isinstance(on, dict):
            push = on.get("push", {}) if isinstance(on.get("push", {}), dict) else {}
            tags = push.get("tags", [])
            if isinstance(tags, str):
                tags = [tags]
            tags_ok = any(str(t) in ("v*", "v[0-9]*", "v*.*.*") or str(t).startswith("v") for t in tags) or tags_ok
    chk("release_triggers_on_tags_v", tags_ok, {"expect": "on.push.tags contains v*"})

    # action pins
    pins = re.findall(r"uses\s*:\s*([^\s#]+)", ci_text + "\n" + rel_text)
    unpinned = []
    pin_rows = []
    for ref in pins:
        if "@" not in ref:
            unpinned.append(ref); pin_rows.append({"ref": ref, "pin": None}); continue
        action, ver = ref.rsplit("@", 1)
        pin_rows.append({"action": action, "pin": ver})
        if ver.lower() in ("master", "main") or ver == "" or ver.startswith("refs/heads"):
            unpinned.append(ref)
    chk("actions_pinned_not_master_unpinned", not unpinned,
        {"pins": pin_rows, "unpinned": unpinned})

    passed = all(c["ok"] for c in checks)
    out = {"schema": "fettle.verify.phase4_ci/1", "passed": passed,
           "yaml_method": method, "action_pins": pin_rows,
           "checks": checks}
    if args.json:
        p = Path(args.json); p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(out, indent=2) + "\n")
    print(f"CI CHECK: {'PASS' if passed else 'FAIL'} — yaml method: {method}, "
          f"{len(checks)} checks, {len(pins)} action pins")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
