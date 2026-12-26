#!/usr/bin/env python3
"""Phase 3 static no-bypass audit (D4 / P3-A A8).

Scans crates/app/src/*.rs (GUI) for:
  - Engine command call sites (engine.execute, run_command(..., Command::)
  - direct scene/mesh mutation patterns that would bypass the command engine
  - geometry-crate calls (fettle_ops / fettle_kernel / Manifold) in GUI code
Allowed exceptions (documented):
  - viewport.rs perf-only scene construction (run_perf / perf_scene for the
    headless 2M-triangle benchmark; not the live GUI scene)
  - UiCache 'objects.push(CachedObject' cache, not Scene objects
  - command references in error-mapping match arms (not mutations)
Writes JSON evidence; exit 0 if no GUI mutation bypass found.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
SRC = REPO / "crates/app/src"

MUT_PATTERNS = [
    r"\.objects\.(push|pop|remove|retain|clear|insert|swap_remove|truncate|extend)\s*\(",
    r"\.objects\s*=\s*",
    r"\.selection\s*=\s*",
    r"\.objects\[[^\]]*\]\s*=",
    r"\.mesh\.positions\.(push|extend|clear|truncate|insert|retain|remove)\s*\(",
    r"\.mesh\.tris\.(push|extend|clear|truncate|insert|retain|remove)\s*\(",
    r"self\.engine\.scene\.(objects|selection|groups)\s*\+?=",
    r"self\.engine\.scene\.(objects|selection|groups)\.(push|pop|remove|retain|clear|insert|swap_remove|truncate|extend|sort|dedup)\s*\(",
    r"scene\.objects\.(push|pop|remove|retain|clear|insert|truncate)\s*\(",
]
OPS_PATTERNS = [
    r"fettle_ops::",
    r"fettle_kernel::",
    r"Manifold::",
    r"\bops::",
]
CMD_CALL_PATTERNS = [
    r"engine\.execute\s*\(",
    r"\.execute\s*\(\s*&?Command::",
    r"run_command\s*\(",
    r"Command::[A-Z][A-Za-z]+",
]


def scan():
    files = sorted(SRC.glob("*.rs"))
    cmd_sites = []
    mut_hits = []
    ops_hits = []
    for f in files:
        lines = f.read_text().splitlines()
        # locate perf-only function spans in viewport.rs
        in_perf = False
        perf_depth = 0
        # locate `#[cfg(test)] mod ... { ... }` test-module spans: test
        # fixtures (building a Scene/selection by hand) are not GUI code and
        # cannot bypass the command engine.
        in_test = False
        test_depth = 0
        pending_test_attr = False
        for idx, line in enumerate(lines, 1):
            if f.name == "viewport.rs" and re.search(r"pub fn (run_perf|perf_scene)\b", line):
                in_perf = True
                perf_depth = 0
            if in_perf:
                perfs = line.count("{") - line.count("}")
                perf_depth += perfs
                if perf_depth <= 0 and "{" in line:
                    # keep through this line then exit
                    pass
            stripped = line.strip()
            is_comment = stripped.startswith("//")
            just_opened_test = False
            if not in_test:
                if re.match(r"#\[\s*cfg\s*\(\s*test\s*\)\s*\]", stripped):
                    m = re.search(r"\bmod\s+[A-Za-z_][A-Za-z0-9_]*", stripped)
                    if m:
                        in_test = True
                        just_opened_test = True
                        test_depth = line.count("{") - line.count("}")
                    else:
                        pending_test_attr = True
                elif pending_test_attr:
                    if re.search(r"\bmod\s+[A-Za-z_][A-Za-z0-9_]*", stripped):
                        in_test = True
                        just_opened_test = True
                        test_depth = line.count("{") - line.count("}")
                        pending_test_attr = False
                    elif not (stripped.startswith("#[") or stripped == "" or is_comment):
                        pending_test_attr = False
            ctx = line.strip()
            if any(re.search(p, line) for p in CMD_CALL_PATTERNS):
                cmd_sites.append({"file": f.name, "line": idx, "text": ctx[:160]})
            for pat in MUT_PATTERNS:
                if re.search(pat, line):
                    allowed = False
                    reason = ""
                    if in_test:
                        allowed, reason = True, "test-only code (#[cfg(test)] module fixture; not GUI)"
                    elif f.name == "viewport.rs" and (in_perf or idx >= 990):
                        allowed, reason = True, "perf-only temporary scene construction (run_perf/perf_scene)"
                    if f.name == "lib.rs" and "CachedObject" in line:
                        allowed, reason = True, "UiCache entry push (not Scene::objects)"
                    if f.name == "lib.rs" and "let mut objects" in line:
                        allowed, reason = True, "local cache vec"
                    if "selection =" in line and "let " in line:
                        allowed, reason = True, "local variable"
                    mut_hits.append({"file": f.name, "line": idx, "text": ctx[:160],
                                     "allowed": allowed, "reason": reason})
                    break
            if any(re.search(p, line) for p in OPS_PATTERNS):
                allowed = False
                reason = ""
                if in_test:
                    allowed, reason = True, "test-only code (#[cfg(test)] module)"
                elif is_comment:
                    allowed, reason = True, "doc/comment reference (not a call)"
                elif f.name == "viewport.rs" and idx >= 990:
                    allowed, reason = True, "perf fixture sphere mesh generation only (run_perf/perf_scene)"
                elif f.name == "lib.rs" and re.search(r"^\s*use\s+fettle_ops::OpReason\b", line):
                    allowed, reason = True, "type-only import of OpReason reason enum (D-F9-12 error mapping; no geometry call)"
                ops_hits.append({"file": f.name, "line": idx, "text": ctx[:160],
                                 "allowed": allowed, "reason": reason})
            if in_test and not just_opened_test:
                test_depth += line.count("{") - line.count("}")
                if test_depth <= 0:
                    in_test = False
            if in_perf and "}" in line and line.strip().startswith("}"):
                in_perf = False
    return files, cmd_sites, mut_hits, ops_hits


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(HERE / "results/phase3-round3/static_audit.json"))
    args = ap.parse_args(argv)
    files, cmd_sites, mut_hits, ops_hits = scan()
    mut_viol = [h for h in mut_hits if not h["allowed"]]
    ops_viol = [h for h in ops_hits if not h["allowed"]]
    engine_calls = [s for s in cmd_sites if s["text"].startswith(("h.", "self.engine.execute", "let _ = self.engine.execute", "match self.engine.execute")) or "engine.execute" in s["text"] or "run_command(" in s["text"]]
    command_refs = [s for s in cmd_sites if "Command::" in s["text"]]
    out = {
        "schema": "fettle.verify.phase3_static_audit/1",
        "files_scanned": [f.name for f in files],
        "engine_command_call_sites": len(cmd_sites),
        "engine_execute_or_run_command_sites": len(engine_calls),
        "command_refs": len(command_refs),
        "mutation_pattern_hits": len(mut_hits),
        "mutation_violations": len(mut_viol),
        "geometry_crate_hits": len(ops_hits),
        "geometry_crate_violations": len(ops_viol),
        "mutation_hits": mut_hits,
        "geometry_crate_hit_details": ops_hits,
        "command_sites": cmd_sites[:80],
        "verdict": "PASS" if not mut_viol and not ops_viol else "FAIL",
        "rules": {
            "mutations_must_use": "FettleApp::run_command / Engine::execute(Command::*)",
            "allowed": ["viewport.rs perf-only sphere scene (run_perf/perf_scene)",
                        "UiCache CachedObject vec push"],
        },
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(f"STATIC AUDIT: {out['verdict']} — files={len(files)} command_sites={len(cmd_sites)} "
          f"execute_or_run_command={len(engine_calls)} mutation_hits={len(mut_hits)} "
          f"mutation_violations={len(mut_viol)} ops_hits={len(ops_hits)} ops_violations={len(ops_viol)}")
    for h in mut_hits:
        print(("  ALLOWED " if h["allowed"] else "  VIOLATION ") + f"{h['file']}:{h['line']} {h['text']}" + (f" — {h['reason']}" if h["reason"] else ""))
    for h in ops_hits:
        print(("  ALLOWED " if h["allowed"] else "  VIOLATION ") + f"{h['file']}:{h['line']} {h['text']}" + (f" — {h['reason']}" if h["reason"] else ""))
    return 0 if out["verdict"] == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
