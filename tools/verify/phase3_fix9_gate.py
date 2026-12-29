#!/usr/bin/env python3
"""Phase 3.8-fix 2 (phase3-fix9) DR9-T2/T4 independent verification gate.

Tester-owned mechanical runner for docs/phase3-fix9/VERIFICATION.md. Never
modifies crates/ or docs/. Writes every result under --out.

Steps (run in order unless filtered by --only / --skip):
  probes          15 boolean probes via phase3_fix9_probes.py (12 coordinator
                  probes + empty control + 2 intersect controls): success
                  matrix, strict output via check_mesh.py, honest empty result
  kernel_validate exported STL of every success probe validated by the kernel
                  (fettle repair --json -> kernel_valid=true)
  error_copy_cli  CLI error text for a non-closed operand names the operand and
                  is not the collapsed generic sentence
  repair_honesty  D-F9-4: repair report checks self-intersections on the 500k /
                  1.6M owner models, or explicitly discloses that it did not
  corpus_boolean  20-file deterministic corpus sample, baseline vs after
  harness         full fettle-ui-harness suite (85 cases incl. ui_fix15_*-ui_fix17_*)
  checks          fmt, clippy, layers, license, SPDX, docs 27/27, workspace
                  tests, static audit

Usage:
  python3 tools/verify/phase3_fix9_gate.py --out tools/verify/results/phase3-fix9/after
  python3 tools/verify/phase3_fix9_gate.py --out DIR --fettle-bin BASE --skip checks
"""
import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
APP = ROOT / "target" / "release" / "fettle-app"
HARNESS = ROOT / "tools" / "verify" / "ui_harness" / "target" / "release" / "fettle-ui-harness"
PROBES = ROOT / "tools" / "verify" / "phase3_fix9_probes.py"
CORPUS_BOOL = ROOT / "tools" / "verify" / "phase3_fix9_corpus_boolean.py"
HARNESS_RUN = ROOT / "tools" / "verify" / "phase3_fix7_harness_run.py"
SCRATCH = Path("/home/sheppe/.hermes/cache/scratch/fettle-bool")
BASELINE_CORPUS = ROOT / "tools" / "verify" / "results" / "phase3-fix9" / "baseline" / "corpus_boolean.json"
EXPECTED_HARNESS_CASES = 85
COORDINATOR_12 = [
    "dragon_sub", "dragon_sub2", "dragon_cyl", "dragon_merge", "dragon_merge_far",
    "dragon_sub_far", "owl_sub", "owl_sub2", "owl_sub3", "owl_sub4", "owl_sub5", "owl_merge",
]
EXTRA_SUCCESS = ["dragon_intersect", "owl_intersect"]
FIXED_AT_BASELINE = [
    "dragon_sub", "dragon_sub2", "dragon_cyl", "dragon_merge", "dragon_merge_far",
    "dragon_sub_far", "owl_sub5",
]
OP_LABEL = {"subtract": "Subtract", "merge": "Merge", "intersect": "Intersect"}
GENERIC = "the boolean could not produce a valid solid"


def run_cmd(args, timeout, cwd=ROOT):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd), capture_output=True,
                           text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr,
                "wall_s": round(time.monotonic() - t0, 3), "timeout": False}
    except subprocess.TimeoutExpired as e:
        def dec(x):
            return x.decode() if isinstance(x, bytes) else (x or "")
        return {"exit": None, "stdout": dec(e.stdout), "stderr": dec(e.stderr),
                "wall_s": round(time.monotonic() - t0, 3), "timeout": True}


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(chunk), b""):
            h.update(b)
    return h.hexdigest()


def load_json(path):
    try:
        with open(path) as f:
            return json.load(f)
    except Exception:
        return None


def probe_success_check(p, what):
    """Return (ok, reason) for a probe expected to produce a strict result."""
    if p is None:
        return False, "missing probe result"
    if p.get("timeout"):
        return False, "timeout"
    if p.get("exit") != 0:
        return False, f"exit={p.get('exit')}"
    if p.get("report_status") != "ok":
        return False, f"report_status={p.get('report_status')}"
    b = p.get("boolean") or {}
    if b.get("status") != "ok" or b.get("empty") is not False or not b.get("object_ids"):
        return False, f"boolean={b.get('status')} empty={b.get('empty')}"
    if not p.get("output_exists"):
        return False, "output missing"
    cm = p.get("check_mesh") or {}
    if cm.get("strict") is not True:
        return False, "check_mesh not strict"
    objs = p.get("scene_objects") or []
    if len(objs) != 1 or objs[0].get("kind") != "boolean":
        return False, f"scene_objects={objs}"
    res = (b.get("result") or "")
    stem = Path(p.get("primary", "")).stem
    op = OP_LABEL.get(p.get("op"), "?")
    if not res.startswith(f"Boolean: {op} (2 operands) — "):
        return False, "result line prefix"
    if stem and f'→ "{stem}" (1 object,' not in res:
        return False, "result line object"
    if " tris)" not in res:
        return False, "result line tris"
    if GENERIC in res.lower():
        return False, "generic sentence"
    if p.get("stderr_tail") and "error:" in p.get("stderr_tail", ""):
        return False, "stderr error"
    return True, None


def step_probes(ctx):
    out = ctx["out"]
    pdir = out / "cli_probes"
    outputs = ctx["scratch"] / "tester" / "gate_outputs" / ctx["outname"] / "probes"
    r = run_cmd(["python3", PROBES, "--fettle-bin", ctx["fettle_bin"], "--out", pdir,
                 "--scratch", ctx["scratch"], "--outputs-dir", outputs], 900)
    summary = load_json(pdir / "summary.json") or {}
    probes = summary.get("probes") or {}
    per_probe = {}
    ok_success = 0
    for name in COORDINATOR_12 + EXTRA_SUCCESS:
        ok, why = probe_success_check(probes.get(name), name)
        p = probes.get(name) or {}
        per_probe[name] = {"ok": ok, "reason": why, "exit": p.get("exit"),
                           "wall_s": p.get("wall_s"),
                           "boolean_status": (p.get("boolean") or {}).get("status"),
                           "result": (p.get("boolean") or {}).get("result"),
                           "strict": (p.get("check_mesh") or {}).get("strict")}
        if ok:
            ok_success += 1
    # empty-result control: boolean ok + empty=true + honest line + scene empty
    noop = probes.get("dragon_sub_noop") or {}
    nb = noop.get("boolean") or {}
    noop_ok = (bool(nb) and nb.get("status") == "ok" and nb.get("empty") is True
               and "empty — nothing remains." in (nb.get("result") or "")
               and GENERIC not in (nb.get("result") or "").lower()
               and (noop.get("scene_objects") or []) == []
               and noop.get("exit") == 1)
    # timing budgets (limits generous vs targets for host noise)
    timing_ok = True
    timing = {}
    for name in COORDINATOR_12:
        p = probes.get(name) or {}
        w = p.get("wall_s") or 0.0
        lim = 30.0 if p.get("primary", "").startswith("dragon") else 90.0
        tgt = 10.0 if p.get("primary", "").startswith("dragon") else 30.0
        ok = w <= lim
        timing[name] = {"wall_s": w, "target_s": tgt, "limit_s": lim, "ok": ok}
        timing_ok &= ok
    # no CLI probe may report the collapsed generic sentence
    generic_hits = [n for n, p in probes.items()
                    if GENERIC in json.dumps(p).lower()]
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "summary_written": bool(summary),
        "coordinator_12_all_success": all(per_probe[n]["ok"] for n in COORDINATOR_12),
        "intersect_controls_success": all(per_probe[n]["ok"] for n in EXTRA_SUCCESS),
        "empty_control_honest": noop_ok,
        "timing_within_limits": timing_ok,
        "no_generic_cli_error": not generic_hits,
    }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "per_probe": per_probe, "empty_control": {
            "exit": noop.get("exit"), "boolean": nb, "scene_objects": noop.get("scene_objects")},
        "timing": timing, "generic_hits": generic_hits,
        "summary_path": str(pdir / "summary.json"), "stderr_tail": r["stderr"][-800:],
    }


def step_kernel_validate(ctx):
    """Inspect every exported success-probe STL with the real kernel
    (`mesh_inspect` helper: fettle_kernel::validate + inspect) and check the
    D-F9-1 note honesty: a result that still carries self-intersections must
    carry the explicit inherited note in the boolean command's extra_lines."""
    out = ctx["out"]
    summary = load_json(out / "cli_probes" / "summary.json") or {}
    probes = summary.get("probes") or {}
    helper = ctx["harness_bin"].parent / "mesh_inspect"
    results = {}
    all_ok = True
    honesty_ok = True
    for name in COORDINATOR_12 + EXTRA_SUCCESS:
        p = probes.get(name) or {}
        outp = p.get("output_path")
        if not outp or not os.path.isfile(outp):
            results[name] = {"ok": False, "reason": "no exported output"}
            all_ok = False
            honesty_ok = False
            continue
        if not helper.is_file():
            results[name] = {"ok": False, "reason": f"mesh_inspect helper missing: {helper}"}
            all_ok = False
            honesty_ok = False
            continue
        r = run_cmd([helper, outp], 300)
        try:
            info = json.loads(r["stdout"])
        except Exception:
            info = {"error": "mesh_inspect not JSON", "stdout_tail": r["stdout"][-300:]}
        kv = info.get("kernel_validate_ok") is True and info.get("kernel_inspect_ok") is True
        si = info.get("kernel_self_intersecting")
        b = p.get("boolean") or {}
        extra = b.get("extra_lines") or []
        extra_text = " | ".join(str(x) for x in extra)
        stem = Path(p.get("primary", "")).stem
        note_present = ("Note: the result inherits self-intersections from" in extra_text
                        and stem in extra_text)
        honest = (si is False and not note_present) or (si is True and note_present)
        ok = kv and honest
        results[name] = {
            "ok": ok, "kernel_valid": kv, "self_intersecting": si,
            "geom_self_intersections": info.get("geom_self_intersections"),
            "geom_checked": info.get("geom_self_intersections_checked"),
            "kernel_volume": info.get("kernel_volume"), "tris": info.get("triangles"),
            "extra_lines": extra, "note_present": note_present, "honest": honest,
        }
        all_ok &= kv
        honesty_ok &= honest
    checks = {
        "all_outputs_kernel_valid": all_ok,
        "self_intersection_notes_honest": honesty_ok,
    }
    return {"ok": all(checks.values()), "checks": checks, "results": results,
            "helper": str(helper)}


def _write_box_stl(path, size, center):
    s = size / 2.0
    cx, cy, cz = center
    v = [
        (cx - s, cy - s, cz - s), (cx + s, cy - s, cz - s),
        (cx + s, cy + s, cz - s), (cx - s, cy + s, cz - s),
        (cx - s, cy - s, cz + s), (cx + s, cy - s, cz + s),
        (cx + s, cy + s, cz + s), (cx - s, cy + s, cz + s),
    ]
    faces = [
        (0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7),
        (0, 1, 5), (0, 5, 4), (1, 2, 6), (1, 6, 5),
        (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7),
    ]
    import struct
    with open(path, "wb") as f:
        f.write(b"fettle verify box".ljust(80, b" "))
        f.write(struct.pack("<I", len(faces)))
        for a, b, c in faces:
            pa, pb, pc = v[a], v[b], v[c]
            ux, uy, uz = pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]
            wx, wy, wz = pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]
            nx, ny, nz = uy * wz - uz * wy, uz * wx - ux * wz, ux * wy - uy * wx
            l = (nx * nx + ny * ny + nz * nz) ** 0.5 or 1.0
            f.write(struct.pack("<12fH", nx / l, ny / l, nz / l, *pa, *pb, *pc, 0))


def step_combine_cli(ctx):
    """D-F9-10: `fettle combine` on the repaired dragon + a disjoint box must
    write a strict/kernel-valid output and carry the inherited note in
    notes[] (`code: inherited_self_intersections`) when the output still has
    self-intersections."""
    out = ctx["out"]
    cdir = out / "combine_cli"
    cdir.mkdir(parents=True, exist_ok=True)
    src = ctx["scratch"] / "dragon_repaired.stl"
    box = cdir / "box10.stl"
    _write_box_stl(box, 10.0, (400.0, 400.0, 0.0))
    # Keep the 24 MB merged STL in scratch, never in the committed results tree.
    odir = ctx["scratch"] / "tester" / "gate_outputs" / ctx["outname"] / "combine"
    odir.mkdir(parents=True, exist_ok=True)
    out_stl = odir / "combine_merge_out.stl"
    rep = cdir / "combine_merge.json"
    for p in (out_stl, rep):
        if p.exists():
            p.unlink()
    r = run_cmd([ctx["fettle_bin"], "combine", src, box, "--op", "merge",
                 "-o", out_stl, "--json", rep], 300)
    rj = load_json(rep) or {}
    notes = rj.get("notes") or []
    codes = [n.get("code") for n in notes if isinstance(n, dict)]
    msgs = [n.get("message", "") for n in notes if isinstance(n, dict)]
    helper = ctx["harness_bin"].parent / "mesh_inspect"
    info = {}
    if out_stl.is_file() and helper.is_file():
        ri = run_cmd([helper, out_stl], 300)
        try:
            info = json.loads(ri["stdout"])
        except Exception:
            info = {}
    si = info.get("kernel_self_intersecting")
    note_ok = ("inherited_self_intersections" in codes
               and any("Note: the result inherits self-intersections" in m for m in msgs))
    checks = {
        "exit_zero": r["exit"] == 0,
        "output_written": out_stl.is_file() and out_stl.stat().st_size > 0,
        "output_kernel_valid": info.get("kernel_validate_ok") is True
                               and info.get("kernel_inspect_ok") is True,
        "inherited_note_honest": (si is False and not note_ok) or (si is True and note_ok),
    }
    return {"ok": all(checks.values()), "checks": checks, "exit": r["exit"],
            "notes": notes, "note_codes": codes, "self_intersecting": si,
            "kernel_valid": info.get("kernel_validate_ok"),
            "stdout_tail": r["stdout"][-600:], "stderr_tail": r["stderr"][-400:]}


def step_error_copy_cli(ctx):
    out = ctx["out"]
    edir = out / "error_copy"
    edir.mkdir(parents=True, exist_ok=True)
    sheet = edir / "quad_sheet.stl"
    # 10x10 single quad (2 triangles): repair cannot make it strict -> operand error
    import struct
    verts = [(0, 0, 0), (10, 0, 0), (10, 10, 0), (0, 10, 0)]
    tris = [(0, 1, 2), (0, 2, 3)]
    with open(sheet, "wb") as f:
        f.write(b"fettle verify open sheet".ljust(80, b" "))
        f.write(struct.pack("<I", len(tris)))
        for t in tris:
            a, b, c = (verts[i] for i in t)
            f.write(struct.pack("<12fH", 0, 0, 1, *a, *b, *c, 0))
    script = edir / "open_sheet_sub.json"
    script.write_text(json.dumps({
        "version": 1, "unit": "mm",
        "commands": [
            {"cmd": "import", "path": str(sheet)},
            {"cmd": "add", "kind": "box", "size": [20, 20, 20], "at": [5, 5, 2]},
            {"cmd": "boolean", "op": "subtract", "targets": ["quad_sheet", "Box 1"]},
        ],
    }, indent=1))
    rep = edir / "open_sheet_sub.report.json"
    r = run_cmd([ctx["fettle_bin"], "run", script, "--json", rep], 120)
    err = (r["stderr"] or "").strip()
    low = err.lower()
    expected = '"quad_sheet" is not a closed solid — repair it before subtracting.'
    rj = load_json(rep) or {}
    bcmd = next((c for c in (rj.get("commands") or []) if c.get("cmd") == "boolean"), {})
    bcmd_text = json.dumps(bcmd)
    checks = {
        "exit_nonzero": r["exit"] == 1,
        "exact_sentence": expected in err,
        "names_operand": "quad_sheet" in err,
        "not_generic_sentence": GENERIC not in low,
        "not_self_intersect_text": "self-intersect" not in low,
        "json_error_result_matches": bcmd.get("status") == "error" and bcmd.get("result") == expected,
        "json_reason_code": "operand_not_closed" in bcmd_text,
    }
    return {"ok": all(checks.values()), "checks": checks, "exit": r["exit"],
            "expected": expected, "stderr": err[-600:], "stdout_tail": r["stdout"][-400:],
            "boolean_command": bcmd}


def _disclosure_text(text):
    low = (text or "").lower()
    return ("self-intersection" in low or "self intersection" in low) and any(
        t in low for t in ("not checked", "unchecked", "not checked for meshes",
                           "skipped", "not checked above"))


def step_repair_honesty(ctx):
    """D-F9-4: repair on the 500k / 1.6M owner models must either check
    self-intersections or disclose that it did not."""
    out = ctx["out"]
    rdir = out / "repair_honesty"
    rdir.mkdir(parents=True, exist_ok=True)
    results = {}
    all_ok = True
    for tag, fname in (("dragon", "dragon_head_1.stl"), ("owlbear", "Owlbear_Cub_01_32mm.stl")):
        src = ctx["scratch"] / fname
        if not src.is_file():
            results[tag] = {"ok": False, "reason": f"missing scratch file {src}"}
            all_ok = False
            continue
        rep = rdir / f"{tag}.repair.json"
        if rep.exists():
            rep.unlink()
        r = run_cmd([ctx["fettle_bin"], "repair", src, "--json", rep], 300)
        rj = load_json(rep) or {}
        post = rj.get("post") or {}
        checked = post.get("self_intersections_checked")
        si = post.get("self_intersections")
        notes = rj.get("notes") or []
        warnings = rj.get("warnings") or []
        stdout = r["stdout"] or ""
        note_msgs = [n.get("message", "") if isinstance(n, dict) else str(n) for n in notes]
        note_codes = [n.get("code") for n in notes if isinstance(n, dict)]
        disclosure_fields = " | ".join(str(x) for x in notes + warnings)
        sentence = next((ln for ln in stdout.splitlines() if ln.startswith("Result: ")), "")
        exact_b = "Note: self-intersections were not checked for meshes above 50,000 triangles."
        disclosed = _disclosure_text(disclosure_fields) or _disclosure_text(sentence)
        branch = "checked" if checked is True else ("disclosed" if disclosed else "silent")
        if checked is True:
            contract_ok = True
        else:
            contract_ok = (disclosed
                           and (exact_b in sentence or any(exact_b in m for m in note_msgs))
                           and ("self_intersections_unchecked" in note_codes
                                or exact_b in disclosure_fields))
        ok = contract_ok
        results[tag] = {
            "ok": ok, "exit": r["exit"], "wall_s": r["wall_s"],
            "verdict": rj.get("verdict"), "kernel_valid": rj.get("kernel_valid"),
            "triangles": (rj.get("result") or {}).get("triangles"),
            "self_intersections_checked": checked, "self_intersections": si,
            "notes": notes, "warnings": warnings, "result_sentence": sentence,
            "disclosure_found": disclosed, "branch": branch,
            "exact_note_in_sentence": exact_b in sentence,
            "exact_note_in_notes": any(exact_b in m for m in note_msgs),
            "note_codes": note_codes,
        }
        all_ok &= ok
    checks = {"honest_self_intersection_status": all_ok}
    return {"ok": all(checks.values()), "checks": checks, "results": results}


def step_corpus_boolean(ctx):
    out = ctx["out"]
    sweep = out / "corpus_boolean.json"
    if sweep.exists():
        sweep.unlink()
    outputs = ctx["scratch"] / "tester" / "gate_outputs" / ctx["outname"] / "corpus"
    r = run_cmd(["python3", CORPUS_BOOL, "--fettle-bin", ctx["fettle_bin"],
                 "--label", ctx["outname"], "--out", sweep, "--outputs-dir", outputs], 600)
    after = load_json(sweep) or {}
    base = load_json(BASELINE_CORPUS) or {}
    base_recs = {x["name"]: x for x in base.get("results", []) if "exit" in x}
    after_recs = {x["name"]: x for x in after.get("results", []) if "exit" in x}

    def ok_rec(rec):
        return (not rec.get("timeout")) and rec.get("exit") == 0 \
            and rec.get("boolean_status") == "ok" and (rec.get("check_mesh") or {}).get("strict") is True

    def bool_ok(rec):
        return (not rec.get("timeout")) and rec.get("exit") == 0 \
            and rec.get("boolean_status") == "ok"

    regressions = []
    new_errors = []
    new_empty = []
    for name, brec in base_recs.items():
        arec = after_recs.get(name)
        if arec is None:
            new_errors.append({"file": name, "issue": "missing from after sweep"})
            continue
        if bool_ok(brec) and not bool_ok(arec):
            regressions.append({"file": name, "before_exit": brec.get("exit"),
                                "before_bool": brec.get("boolean_status"),
                                "after_exit": arec.get("exit"),
                                "after_bool": arec.get("boolean_status"),
                                "after_error": arec.get("error")})
        if arec.get("error") and not brec.get("error"):
            new_errors.append({"file": name, "issue": "new error", "error": arec.get("error")})
        if brec.get("empty") is False and arec.get("empty") is True:
            new_empty.append({"file": name})
    base_hist = base.get("histogram") or {}
    after_hist = after.get("histogram") or {}
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "all_sampled_attempted": len(after_recs) == len(base_recs) == 20,
        "no_new_failures": not regressions,
        "no_new_errors_or_timeouts": not new_errors and not after_hist.get("timeouts"),
        "strict_ok_not_regressed": after_hist.get("strict_ok", 0) >= base_hist.get("strict_ok", 0),
        "no_new_empty_results": not new_empty,
    }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "baseline_histogram": base_hist, "after_histogram": after_hist,
        "regressions": regressions, "new_errors": new_errors, "new_empty": new_empty,
        "rule": after.get("rule"),
    }


def _harness_case_checks(hdir, case):
    rep = load_json(hdir / "cases" / f"{case}.json") or {}
    return {c.get("name"): bool(c.get("ok")) for c in rep.get("checks", [])}, rep


def step_harness(ctx):
    out = ctx["out"]
    hdir = out / "harness"
    r = run_cmd(["python3", HARNESS_RUN, "--out", hdir,
                 "--harness-bin", ctx["harness_bin"],
                 "--fettle-bin", ctx["fettle_bin"], "--app-bin", ctx["app_bin"]], 5400)
    summary = load_json(hdir / "summary.json") or {}
    cases = summary.get("cases", [])
    dchk, dragon = _harness_case_checks(hdir, "ui_fix15_boolean_dragon_subtract")
    ochk, owl = _harness_case_checks(hdir, "ui_fix15_boolean_owlbear_sphere")
    echk, err = _harness_case_checks(hdir, "ui_fix15_boolean_error_copy")
    schk, sync = _harness_case_checks(hdir, "ui_fix15_boolean_sync_small")
    checks = {
        "runner_exit_zero": r["exit"] == 0,
        "summary_written": bool(summary),
        "cases_total_expected": summary.get("cases_total_in_binary") == EXPECTED_HARNESS_CASES,
        "all_cases_run": len(cases) == EXPECTED_HARNESS_CASES,
        "all_cases_passed": summary.get("cases_passed") == EXPECTED_HARNESS_CASES
                            and summary.get("cases_failed") == 0 and summary.get("passed") is True,
        "all_checks_passed": summary.get("checks_passed") == summary.get("checks_total")
                             and (summary.get("checks_total") or 0) > 0,
        "dragon_case_passed": dragon.get("passed") is True and dchk.get("f15_dragon_fixture_present") is True,
        "dragon_result_line_success": dchk.get("f15_dragon_result_line_success") is True
                                      and dchk.get("f15_dragon_result_object_changed") is True,
        "dragon_strict_kernel_honest": dchk.get("f15_dragon_result_strict_check_mesh") is True
                                       and dchk.get("f15_dragon_kernel_valid") is True
                                       and dchk.get("f15_dragon_self_intersection_honest") is True,
        "owl_case_passed": owl.get("passed") is True and ochk.get("f15_owl_fixture_present") is True,
        "owl_result_honest": ochk.get("f15_owl_result_line_success") is True
                             and ochk.get("f15_owl_self_intersection_honest") is True
                             and ochk.get("f15_owl_result_strict_check_mesh") is True
                             and ochk.get("f15_owl_kernel_valid") is True,
        "error_copy_case_passed": err.get("passed") is True
                                  and echk.get("f15_err_operand_not_closed_specific") is True
                                  and echk.get("f15_err_operand_not_closed_names_operand") is True
                                  and echk.get("f15_err_empty_result_honest_line") is True,
        "sync_small_case_passed": sync.get("passed") is True,
    }
    return {
        "ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"], "exit": r["exit"],
        "cases_total_in_binary": summary.get("cases_total_in_binary"),
        "cases_passed": summary.get("cases_passed"), "cases_failed": summary.get("cases_failed"),
        "checks_passed": summary.get("checks_passed"), "checks_total": summary.get("checks_total"),
        "failed_cases": [c.get("case") for c in cases if not c.get("passed")],
        "dragon_case": {"passed": dragon.get("passed"), "checks": dchk,
                        "status": (dragon.get("data") or {}).get("status"),
                        "status_error": (dragon.get("data") or {}).get("status_error"),
                        "wall_s": (dragon.get("data") or {}).get("wall_s")},
        "owl_case": {"passed": owl.get("passed"), "checks": ochk,
                     "status": (owl.get("data") or {}).get("status"),
                     "wall_s": (owl.get("data") or {}).get("wall_s")},
        "error_copy_case": {"passed": err.get("passed"), "checks": echk},
        "sync_case": {"passed": sync.get("passed"), "checks": schk,
                      "status": (sync.get("data") or {}).get("status")},
        "stdout_tail": r["stdout"][-1500:], "stderr_tail": r["stderr"][-800:],
    }


def step_checks(ctx):
    out = ctx["out"]
    logs = out / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    items = [
        ("fmt", ["cargo", "fmt", "--all", "--check"], 300),
        ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], 2400),
        ("layers", ["cargo", "xtask", "layers"], 300),
        ("license", ["python3", "scripts/check-license-headers.py"], 120),
        ("spdx", ["python3", "tools/verify/phase4/check_spdx.py", "--json", str(logs / "check_spdx.json")], 120),
        ("docs", ["python3", "tools/verify/phase4/check_docs.py", "--json", str(logs / "check_docs.json")], 120),
        ("test", ["cargo", "test", "--workspace"], 2400),
        ("static_audit", ["python3", "tools/verify/phase3_static_audit.py", "--out", str(logs / "static_audit.json")], 300),
    ]
    rec = {}
    env_jobs = dict(os.environ)
    env_jobs.setdefault("CARGO_BUILD_JOBS", "2")
    for name, cmd, to in items:
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(c) for c in cmd], cwd=str(ROOT), capture_output=True,
                               text=True, timeout=to, env=env_jobs)
            rc, so, se = p.returncode, p.stdout, p.stderr
        except subprocess.TimeoutExpired as e:
            rc, so, se = None, (e.stdout or ""), (e.stderr or "")
        wall = round(time.monotonic() - t0, 3)
        (logs / f"{name}.log").write_text(
            f"$ {' '.join(map(str, cmd))}\nexit={rc} wall_s={wall}\n--- stdout ---\n{so}\n--- stderr ---\n{se}\n")
        rec[name] = {"exit": rc, "wall_s": wall, "tail": (so + se)[-800:]}
    docs = load_json(logs / "check_docs.json") or {}
    spdx = load_json(logs / "check_spdx.json") or {}
    test_txt = (logs / "test.log").read_text() if (logs / "test.log").is_file() else ""
    import re
    passed = failed = ignored = 0
    for m in re.finditer(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", test_txt):
        passed += int(m.group(1)); failed += int(m.group(2)); ignored += int(m.group(3))
    checks = {
        "fmt": rec["fmt"]["exit"] == 0,
        "clippy": rec["clippy"]["exit"] == 0,
        "layers": rec["layers"]["exit"] == 0,
        "license": rec["license"]["exit"] == 0,
        "spdx_pass": spdx.get("passed") is True,
        "docs_pass": docs.get("passed") is True,
        "docs_27": len(docs.get("checks", [])) == 27 and all(c.get("ok") for c in docs.get("checks", [])),
        "workspace_tests": rec["test"]["exit"] == 0 and failed == 0 and ignored == 0,
        "static_audit": rec["static_audit"]["exit"] == 0,
    }
    return {"ok": all(checks.values()), "checks": checks,
            "docs_summary": f"{sum(1 for c in docs.get('checks', []) if c.get('ok'))}/{len(docs.get('checks', []))}",
            "spdx_files_checked": spdx.get("files_checked"), "spdx_missing": spdx.get("missing_headers"),
            "workspace_tests": {"passed": passed, "failed": failed, "ignored": ignored},
            "items": rec}


STEPS = [
    ("probes", step_probes),
    ("kernel_validate", step_kernel_validate),
    ("combine_cli", step_combine_cli),
    ("error_copy_cli", step_error_copy_cli),
    ("repair_honesty", step_repair_honesty),
    ("corpus_boolean", step_corpus_boolean),
    ("harness", step_harness),
    ("checks", step_checks),
]


def main():
    global SCRATCH, BASELINE_CORPUS
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--app-bin", default=str(APP))
    ap.add_argument("--harness-bin", default=str(HARNESS))
    ap.add_argument("--scratch", default=str(SCRATCH))
    ap.add_argument("--baseline-corpus", default=str(BASELINE_CORPUS))
    args = ap.parse_args()
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    SCRATCH = Path(args.scratch)
    BASELINE_CORPUS = Path(args.baseline_corpus)
    ctx = {
        "out": out, "outname": out.name, "scratch": SCRATCH,
        "fettle_bin": Path(args.fettle_bin).resolve(), "app_bin": Path(args.app_bin).resolve(),
        "harness_bin": Path(args.harness_bin).resolve(),
    }
    gate = {
        "schema": "fettle.verify.phase3_fix9_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": str(ctx["fettle_bin"]),
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if ctx["fettle_bin"].is_file() else None,
        "app_sha256": sha256_file(ctx["app_bin"]) if ctx["app_bin"].is_file() else None,
        "harness_sha256": sha256_file(ctx["harness_bin"]) if ctx["harness_bin"].is_file() else None,
        "git_status_at_start": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                              capture_output=True, text=True).stdout,
        "steps": {},
    }
    gate_path = out / "gate.json"

    def save():
        gate["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
        gate["passed"] = bool(gate["steps"]) and all(v.get("ok") for v in gate["steps"].values())
        tmp = gate_path.with_suffix(".json.tmp")
        tmp.write_text(json.dumps(gate, indent=1, default=str) + "\n")
        os.replace(tmp, gate_path)

    want = [s for s in STEPS if (not args.only or s[0] in args.only) and s[0] not in args.skip]
    for name, fn in want:
        t0 = time.monotonic()
        try:
            res = fn(ctx)
        except Exception as e:
            res = {"ok": False, "exception": f"{type(e).__name__}: {e}"}
        res["elapsed_s"] = round(time.monotonic() - t0, 2)
        gate["steps"][name] = res
        save()
        bad = [k for k, v in (res.get("checks") or {}).items() if not v]
        print(f"{'PASS' if res.get('ok') else 'FAIL'} {name} ({res['elapsed_s']}s)"
              + (f" failed={bad}" if bad else ""), flush=True)
    save()
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
