#!/usr/bin/env python3
"""Phase 3.8-fix 6 (phase3-fix13) — repair-quality probe runner (tester-owned).

Independent verification of the repair-quality bundle (docs/phase3-fix13/PLAN.md,
D-F13-1..4; docs/phase3-fix9/UX_DELTA.md §4 Branch A):

  * Branch A — repair checks self-intersections up to 2,000,000 triangles:
    `fettle repair --json` on the pinned owner fixtures (dragon 500k, owlbear
    1.6M) and a generated >50,000-tri intersecting mesh; pair counts come from
    the independent `pair_probe` helper (ungated `find_intersecting_pairs`).
  * DR9-F1 — nested cavity shells: `owl_sub5_out.stl` (rebuilt from the fix9
    owl_sub5 probe) and a small synthetic sphere-with-cavity; volume, shell
    counts, inverted_shells, per-shell signed volumes before/after repair.
  * Controls — a truly inverted sphere must still be fixed; plain files keep
    strictness.

Probes run `fettle repair <in> -o <out> --json <report>` on scratch copies and
record exit code, wall time, the exact `Result:` line, the JSON report, the
ungated pair count of input and output (`pair_probe`), and an independent
`check_mesh.py` verdict (welded containment parity, volumes, strictness).

Generated fixtures (binary STL / `fettle run` scripts) live under --work;
owner fixture copies are read from --fixtures (never modified, never committed).

Usage:
  python3 tools/verify/phase3_fix13_probes.py --fettle-bin FILE --pair-probe FILE \
      --fixtures DIR --out DIR --work DIR [--only NAME ...] [--timeout 600]
"""
import argparse
import hashlib
import json
import math
import struct
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECK_MESH = ROOT / "tools" / "verify" / "check_mesh.py"

OWNER_FIXTURES = {
    "dragon_head_1": ("dragon_head_1.stl",
                      "16f71859270dcfb87d82ef3e49bfe604fd0b1e639f0263f55801a115f2fcb253"),
    "dragon_repaired": ("dragon_repaired.stl",
                        "b972c440c25065b5b0e9883454afc664bda6da28f638bbfcb064694b85c3e3d0"),
    "owlbear_raw": ("Owlbear_Cub_01_32mm.stl",
                    "36a599da041ba50e17a4dbb0b8011d3f6b59f74f7096fea948cf431ca80c13df"),
    "owlbear_repaired": ("owlbear_repaired.stl",
                         "b4a92c1e0b8eba902abc278f89b492e0a0d1f90aef67340ee57aa33bdfbb5baf"),
}

# name -> probe spec.  fixture: owner fixture key or generated fixture name.
PROBES = {
    # --- Branch A: large meshes with residual intra-shell intersections -------
    "dragon_raw": {"group": "branch_a", "fixture": "dragon_head_1"},
    "dragon_repaired": {"group": "branch_a", "fixture": "dragon_repaired"},
    "owlbear_raw": {"group": "branch_a", "fixture": "owlbear_raw"},
    "owlbear_repaired": {"group": "branch_a", "fixture": "owlbear_repaired"},
    "cube_spike_120k": {"group": "branch_a", "fixture": "cube_spike_120k"},
    # deep repair (DR9-F2 / D-F13-7: deep owlbear 785 -> ~1,035; dragon deep unchanged at 1,401)
    "owlbear_raw_deep": {"group": "branch_a", "fixture": "owlbear_raw", "deep": True},
    "dragon_raw_deep": {"group": "branch_a", "fixture": "dragon_head_1", "deep": True},
    # --- DR9-F1: nested cavities are legitimate --------------------------------
    "cavity_sphere": {"group": "cavity", "fixture": "sphere_cavity"},
    "cavity_owl_sub5": {"group": "cavity", "fixture": "owl_sub5_out"},
    # --- controls --------------------------------------------------------------
    "inverted_sphere": {"group": "control", "fixture": "sphere_inverted"},
    "clean_cube": {"group": "control", "fixture": "cube_clean"},
}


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


def run_cmd(args, timeout, cwd=None):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd) if cwd else None,
                           capture_output=True, text=True, timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr,
                "wall_s": round(time.monotonic() - t0, 3), "timeout": False}
    except subprocess.TimeoutExpired as e:
        def dec(x):
            return x.decode(errors="replace") if isinstance(x, bytes) else (x or "")
        return {"exit": None, "stdout": dec(e.stdout), "stderr": dec(e.stderr),
                "wall_s": round(time.monotonic() - t0, 3), "timeout": True}


# ----------------------------------------------------------------- fixtures
def write_binary_stl(path, tris):
    """tris: iterable of ((ax,ay,az),(bx,by,bz),(cx,cy,cz))."""
    tris = list(tris)
    with open(path, "wb") as f:
        f.write(b"phase3-fix13 tester fixture".ljust(80, b"\0"))
        f.write(struct.pack("<I", len(tris)))
        for a, b, c in tris:
            f.write(struct.pack("<3f", 0.0, 0.0, 0.0))
            for p in (a, b, c):
                f.write(struct.pack("<3f", float(p[0]), float(p[1]), float(p[2])))
            f.write(struct.pack("<H", 0))
    return len(tris)


def read_binary_stl(path):
    data = Path(path).read_bytes()
    if len(data) < 84:
        raise ValueError("not a binary STL")
    (n,) = struct.unpack("<I", data[80:84])
    tris = []
    off = 84
    for _ in range(n):
        vals = struct.unpack("<12f", data[off:off + 48])
        tris.append(((vals[3], vals[4], vals[5]), (vals[6], vals[7], vals[8]),
                     (vals[9], vals[10], vals[11])))
        off += 50
    return tris


def make_cube_grid_tris(n, size, apex_uv=None, apex_pos=None):
    """Outward-wound `n`x`n`-cell grid cube [0,size]^3 (12*n*n triangles).

    Optional apex_uv=(u_idx, v_idx) on the +z face replaces that grid vertex
    with apex_pos=(x, y, z) (used to build a closed single-shell mesh whose
    top fan pierces the bottom face -> intra-shell self-intersections; the xy
    offset keeps the crossings off the grid diagonals so they are strict
    interior crossings).
    """
    step = size / n

    def c(i):
        return size if i == n else i * step

    tris = []
    # (origin corner fn, u-axis, v-axis) with u x v = outward normal
    faces = [
        lambda u, v: (c(u), c(v), size),      # +z
        lambda u, v: (c(v), c(u), 0.0),       # -z
        lambda u, v: (size, c(u), c(v)),      # +x
        lambda u, v: (0.0, c(v), c(u)),       # -x
        lambda u, v: (c(v), size, c(u)),      # +y
        lambda u, v: (c(u), 0.0, c(v)),       # -y
    ]
    for fi, pt in enumerate(faces):
        for u in range(n):
            for v in range(n):
                def p(uu, vv):
                    if fi == 0 and apex_uv is not None and (uu, vv) == apex_uv:
                        return apex_pos
                    return pt(uu, vv)
                p00, p10, p11, p01 = p(u, v), p(u + 1, v), p(u + 1, v + 1), p(u, v + 1)
                tris.append((p00, p10, p11))
                tris.append((p00, p11, p01))
    return tris


def gen_cube_fixtures(work):
    cube_clean = work / "cube_clean.stl"
    n = write_binary_stl(cube_clean, make_cube_grid_tris(100, 10.0))
    # 120,000 triangles, one closed shell; one top vertex pulled to z = -2 so
    # the top fan passes through the bottom face (intra-shell intersections).
    spike = work / "cube_spike_120k.stl"
    n2 = write_binary_stl(spike, make_cube_grid_tris(100, 10.0, apex_uv=(50, 50), apex_pos=(5.03, 5.07, -2.0)))
    return {"cube_clean": (cube_clean, n), "cube_spike_120k": (spike, n2)}


def run_script(fettle, script, out_dir, json_path, timeout):
    script_path = Path(str(json_path) + ".script.json")
    script_path.write_text(json.dumps(script, indent=1))
    out_dir.mkdir(parents=True, exist_ok=True)
    r = run_cmd([fettle, "run", script_path, "-o", out_dir, "--json", json_path],
                timeout, cwd=ROOT)
    r["script"] = str(script_path)
    return r


def gen_sphere_fixtures(fettle, work, timeout):
    """sphere_cavity.stl (r20 - r8 concentric exact subtract -> 2 shells, 1
    cavity) and sphere_inverted.stl (r20 sphere with every triangle flipped)."""
    res = {}
    out1 = work / "sphere_cavity.stl"
    js1 = work / "sphere_cavity.run.json"
    script1 = {
        "version": 1, "unit": "mm",
        "commands": [
            {"cmd": "add", "kind": "sphere", "radius": 20.0, "segments": 64, "rings": 32, "name": "Outer"},
            {"cmd": "add", "kind": "sphere", "radius": 8.0, "segments": 48, "rings": 24, "name": "Inner"},
            {"cmd": "boolean", "op": "subtract", "targets": ["Outer", "Inner"]},
            {"cmd": "export", "path": "sphere_cavity.stl"},
        ],
    }
    r1 = run_script(fettle, script1, work, js1, timeout)
    res["sphere_cavity"] = {"run": r1, "path": out1, "run_json": js1}

    out2 = work / "sphere_plain.stl"
    js2 = work / "sphere_plain.run.json"
    script2 = {
        "version": 1, "unit": "mm",
        "commands": [
            {"cmd": "add", "kind": "sphere", "radius": 20.0, "segments": 64, "rings": 32, "name": "S"},
            {"cmd": "export", "path": "sphere_plain.stl"},
        ],
    }
    r2 = run_script(fettle, script2, work, js2, timeout)
    inv = work / "sphere_inverted.stl"
    if out2.is_file():
        tris = read_binary_stl(out2)
        # flip every triangle: swap b and c -> inward normals, negative volume
        write_binary_stl(inv, [(a, cc, b) for a, b, cc in tris])
    res["sphere_plain"] = {"run": r2, "path": out2, "run_json": js2}
    res["sphere_inverted"] = {"path": inv}
    return res


def gen_owl_sub5(fettle, fixtures_dir, work, timeout):
    """Rebuild the fix9 owl_sub5 probe result: owlbear_repaired - sphere r4 @
    (-52.7,-13.8,12) (D-F9-15 fixture: 1,600,970 tris, 5 shells, 1 cavity,
    volume 4,110.054 mm^3)."""
    primary = fixtures_dir / "owlbear_repaired.stl"
    out = work / "owl_sub5_out.stl"
    js = work / "owl_sub5.run.json"
    script = {
        "version": 1, "unit": "mm",
        "commands": [
            {"cmd": "import", "path": str(primary)},
            {"cmd": "add", "kind": "sphere", "radius": 4.0, "at": [-52.7, -13.8, 12.0]},
            {"cmd": "boolean", "op": "subtract", "targets": ["owlbear_repaired", "Sphere 1"]},
            {"cmd": "export", "path": "owl_sub5_out.stl"},
        ],
    }
    r = run_script(fettle, script, work, js, timeout)
    return {"run": r, "path": out, "run_json": js}


# ----------------------------------------------------------------- probes
def pair_probe(pair_bin, stl, timeout, cap=200000):
    r = run_cmd([pair_bin, stl, "--cap", str(cap)], timeout)
    out = None
    try:
        out = json.loads(r["stdout"].strip().splitlines()[-1]) if r["stdout"].strip() else None
    except Exception:
        out = None
    return {"exit": r["exit"], "wall_s": r["wall_s"], "timeout": r["timeout"],
            "stderr_tail": r["stderr"][-400:], "data": out}


def check_mesh(stl, timeout):
    r = run_cmd(["python3", CHECK_MESH, stl, "--json"], timeout)
    try:
        full = json.loads(r["stdout"])
    except Exception:
        return {"exit": r["exit"], "wall_s": r["wall_s"], "error": "check_mesh output not JSON",
                "stderr_tail": r["stderr"][-400:]}
    keys = ["triangles", "watertight", "signed_volume", "connected_components",
            "inverted_shells", "cavity_shells", "boundary_edges", "non_manifold_edges",
            "non_manifold_vertices", "orientation_inconsistent_edges", "duplicate_faces",
            "degenerate_triangles", "loose_vertices", "self_intersections"]
    out = {k: full.get(k) for k in keys if k in full}
    zero = ["boundary_edges", "non_manifold_edges", "non_manifold_vertices",
            "orientation_inconsistent_edges", "duplicate_faces", "degenerate_triangles",
            "inverted_shells", "loose_vertices"]
    vol = full.get("signed_volume")
    out["strict"] = bool(full.get("watertight") is True and full.get("triangles", 0) > 0
                         and isinstance(vol, (int, float)) and vol > 0
                         and all(full.get(k) == 0 for k in zero))
    out["cavity_shells"] = full.get("cavity_shells")
    out["_wall_s"] = r["wall_s"]
    out["_exit"] = r["exit"]
    return out


def repair_probe(fettle, name, in_path, work, out_dir, timeout, deep=False):
    out_stl = out_dir / f"{name}.repaired.stl"
    rep = out_dir / f"{name}.repair.json"
    if out_stl.exists():
        out_stl.unlink()
    if rep.exists():
        rep.unlink()
    cmd = [fettle, "repair", in_path, "-o", out_stl, "--json", rep] + (["--deep"] if deep else [])
    r = run_cmd(cmd, timeout, cwd=ROOT)
    report = load_json(rep)
    lines = r["stdout"].splitlines()
    result_line = next((ln for ln in lines if ln.startswith("Result:")), None)
    return {
        "command": cmd, "exit": r["exit"], "wall_s": r["wall_s"], "timeout": r["timeout"],
        "stdout": r["stdout"], "stderr": r["stderr"][-2000:],
        "stdout_lines": lines, "result_line": result_line,
        "report_file": str(rep), "report": report,
        "output_exists": out_stl.is_file(),
        "output_sha256": sha256_file(out_stl) if out_stl.is_file() else None,
        "output": str(out_stl),
    }


def probe_summary_data(name, spec, in_path, in_sha, rp, pair_bin, timeout):
    rec = {
        "name": name, "group": spec["group"], "fixture": spec["fixture"], "deep": bool(spec.get("deep")),
        "input": str(in_path), "input_sha256": in_sha,
        "exit": rp["exit"], "wall_s": rp["wall_s"], "timeout": rp["timeout"],
        "output": rp["output"], "output_exists": rp["output_exists"],
        "output_sha256": rp["output_sha256"],
        "result_line": rp["result_line"], "stdout": rp["stdout"],
        "stderr_tail": rp["stderr"],
        "report_file": rp["report_file"],
    }
    rep = rp["report"] or {}
    rec["report"] = {
        "verdict": rep.get("verdict"),
        "actions_taken": rep.get("actions_taken"),
        "result": rep.get("result"),
        "issues": rep.get("issues"),
        "notes": rep.get("notes"),
        "warnings": rep.get("warnings"),
        "geometry_changed": rep.get("geometry_changed"),
        "kernel_valid": rep.get("kernel_valid"),
        "kernel_status": rep.get("kernel_status"),
        "triangles_before": rep.get("triangles_before"),
        "triangles_after": rep.get("triangles_after"),
        "volume_before": rep.get("volume_before"),
        "volume_after": rep.get("volume_after"),
        "pre": rep.get("pre"),
        "post": rep.get("post"),
        "deep": rep.get("deep"),
        "issues_found_legacy": rep.get("issues_found"),
    } if rep else None
    rec["pair_input"] = pair_probe(pair_bin, in_path, timeout)
    if rp["output_exists"]:
        rec["pair_output"] = pair_probe(pair_bin, rp["output"], timeout)
        rec["check_mesh_input"] = check_mesh(in_path, timeout)
        rec["check_mesh_output"] = check_mesh(rp["output"], timeout)
    else:
        rec["pair_output"] = None
        rec["check_mesh_input"] = None
        rec["check_mesh_output"] = None
    return rec


def main(argv=None):
    ap = argparse.ArgumentParser(description="phase3-fix13 repair-quality probes")
    ap.add_argument("--fettle-bin", required=True)
    ap.add_argument("--pair-probe", required=True)
    ap.add_argument("--fixtures", required=True, help="dir with pinned owner STL copies")
    ap.add_argument("--out", required=True)
    ap.add_argument("--work", required=True, help="scratch dir for generated fixtures/outputs")
    ap.add_argument("--only", nargs="*", default=None)
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--reuse", action="store_true",
                    help="reuse pinned owner fixtures from --fixtures even if sha differs "
                         "(records the mismatch; default: require the pinned sha)")
    args = ap.parse_args(argv)

    out = Path(args.out)
    work = Path(args.work)
    fixtures = Path(args.fixtures)
    out.mkdir(parents=True, exist_ok=True)
    work.mkdir(parents=True, exist_ok=True)
    gen_dir = work / "generated"
    rep_out = work / "repaired"
    gen_dir.mkdir(parents=True, exist_ok=True)
    rep_out.mkdir(parents=True, exist_ok=True)

    fettle = args.fettle_bin
    pair_bin = args.pair_probe
    t_start = time.monotonic()
    summary = {
        "schema": "fettle.verify.phase3_fix13_probes/1",
        "fettle_bin": fettle, "fettle_sha256": sha256_file(fettle),
        "pair_probe": pair_bin, "pair_probe_sha256": sha256_file(pair_bin),
        "fixtures_dir": str(fixtures),
        "owner_fixtures": {}, "generated_fixtures": {}, "generation": {},
        "probes": {},
        "errors": [],
    }

    # --- pin owner fixtures (sha check; never modify) -----------------------
    fx_paths = {}
    for key, (fname, want) in OWNER_FIXTURES.items():
        p = fixtures / fname
        if not p.is_file():
            summary["errors"].append(f"missing owner fixture {p}")
            continue
        got = sha256_file(p)
        summary["owner_fixtures"][key] = {"path": str(p), "sha256": got,
                                          "expected_sha256": want, "sha_match": got == want}
        if got != want and not args.reuse:
            summary["errors"].append(f"owner fixture sha mismatch {fname}: {got} != {want}")
            continue
        fx_paths[key] = p
    if summary["errors"]:
        (out / "summary.json").write_text(json.dumps(summary, indent=1))
        print(json.dumps({"ok": False, "errors": summary["errors"]}, indent=1))
        return 2

    # --- generated fixtures (cached by pinned sha; only what is needed) -----
    names = args.only or list(PROBES)
    needed = {PROBES[n]["fixture"] for n in names}

    def cached(name, path, expect_sha, note):
        got = sha256_file(path) if path.is_file() else None
        summary["generated_fixtures"][name] = {"path": str(path), "sha256": got,
                                               "expected_sha256": expect_sha,
                                               "sha_match": got == expect_sha, "note": note}
        if got != expect_sha:
            summary["errors"].append(f"generated fixture {name} sha {got} != {expect_sha}")
        return got == expect_sha

    pin_file = gen_dir / "pins.json"
    pins = load_json(pin_file) or {}

    def save_pins():
        pin_file.write_text(json.dumps(pins, indent=1))

    # cube fixtures (deterministic binary STL written here; sha pinned)
    if {"cube_clean", "cube_spike_120k"} & needed:
        if not (gen_dir / "cube_clean.stl").is_file() or not (gen_dir / "cube_spike_120k.stl").is_file() \
                or "cube_clean" not in pins or "cube_spike_120k" not in pins:
            g = gen_cube_fixtures(gen_dir)
            pins["cube_clean"] = sha256_file(g["cube_clean"][0])
            pins["cube_spike_120k"] = sha256_file(g["cube_spike_120k"][0])
            pins["cube_clean_tris"] = g["cube_clean"][1]
            pins["cube_spike_120k_tris"] = g["cube_spike_120k"][1]
            save_pins()
        for key in ("cube_clean", "cube_spike_120k"):
            if key in needed:
                cached(key, gen_dir / f"{key}.stl", pins[key],
                       f'{pins.get(key + "_tris")} tris cube grid' + (", top vertex at (5.03,5.07,-2)" if key == "cube_spike_120k" else ""))
                fx_paths[key] = gen_dir / f"{key}.stl"

    # sphere fixtures via `fettle run` (exact kernel output; sha pinned)
    if {"sphere_cavity", "sphere_inverted"} & needed:
        if any(not (gen_dir / f"{n}.stl").is_file() for n in ("sphere_cavity.stl", "sphere_plain.stl", "sphere_inverted.stl")) \
                or "sphere_cavity" not in pins or "sphere_inverted" not in pins:
            gs = gen_sphere_fixtures(fettle, gen_dir, args.timeout)
            summary["generation"]["spheres"] = {
                k: {"run": {kk: vv for kk, vv in v["run"].items() if kk != "stdout"} if "run" in v else None,
                    "path": str(v["path"])} for k, v in gs.items()}
            if (gen_dir / "sphere_cavity.stl").is_file():
                pins["sphere_cavity"] = sha256_file(gen_dir / "sphere_cavity.stl")
            if (gen_dir / "sphere_inverted.stl").is_file():
                pins["sphere_inverted"] = sha256_file(gen_dir / "sphere_inverted.stl")
            save_pins()
        for nm, note in (("sphere_cavity", "`fettle run`: sphere r20 - sphere r8 concentric (exact subtract)"),
                         ("sphere_inverted", "`fettle run` sphere r20 with every triangle flipped")):
            if nm in needed and nm in pins:
                cached(nm, gen_dir / f"{nm}.stl", pins[nm], note)
                fx_paths[nm] = gen_dir / f"{nm}.stl"

    # owl_sub5_out rebuilt via `fettle run` from owlbear_repaired.stl (fix9 probe)
    if "owl_sub5_out" in needed:
        if "owl_sub5_out" not in pins or not (gen_dir / "owl_sub5_out.stl").is_file():
            rs = gen_owl_sub5(fettle, fixtures, gen_dir, args.timeout)
            summary["generation"]["owl_sub5"] = {
                "run": {kk: vv for kk, vv in rs["run"].items() if kk != "stdout"}, "path": str(rs["path"])}
            if rs["path"].is_file():
                pins["owl_sub5_out"] = sha256_file(rs["path"])
                save_pins()
        if "owl_sub5_out" in pins:
            cached("owl_sub5_out", gen_dir / "owl_sub5_out.stl", pins["owl_sub5_out"],
                   "fix9 owl_sub5 rebuild: owlbear_repaired - sphere r4 @ (-52.7,-13.8,12)")
            fx_paths["owl_sub5_out"] = gen_dir / "owl_sub5_out.stl"

    # --- run probes ---------------------------------------------------------
    for name in names:
        spec = PROBES[name]
        in_path = fx_paths.get(spec["fixture"])
        if in_path is None or not in_path.is_file():
            summary["probes"][name] = {"name": name, "group": spec["group"], "error": f"fixture missing: {spec['fixture']}"}
            continue
        in_sha = sha256_file(in_path)
        rp = repair_probe(fettle, name, in_path, gen_dir, rep_out, args.timeout, deep=bool(spec.get("deep")))
        rec = probe_summary_data(name, spec, in_path, in_sha, rp, pair_bin, args.timeout)
        summary["probes"][name] = rec
        (out / f"{name}.json").write_text(json.dumps(rec, indent=1))
        (out / "summary.json").write_text(json.dumps(summary, indent=1))
        print(f"[{name}] exit={rec['exit']} wall={rec['wall_s']}s verdict={(rec.get('report') or {}).get('verdict')} "
              f"result={rec.get('result_line')!r}")

    # --- STL round-trip durability (DR9-F2): repair the exported deep-repaired owlbear again;
    # the offsets must survive the STL round-trip (no re-growth, no new pairs, same tri count).
    summary["reruns"] = {}
    deep_rec = summary["probes"].get("owlbear_raw_deep")
    if deep_rec and deep_rec.get("output_exists"):
        rr = repair_probe(fettle, "owlbear_raw_deep_rerun", deep_rec["output"], gen_dir, rep_out,
                          args.timeout)
        rrec = {
            "input": deep_rec["output"], "exit": rr["exit"], "wall_s": rr["wall_s"],
            "timeout": rr["timeout"], "result_line": rr["result_line"],
            "report": {k: (rr["report"] or {}).get(k) for k in
                       ("verdict", "result", "issues", "notes", "warnings", "geometry_changed",
                        "triangles_before", "triangles_after", "volume_before", "volume_after",
                        "pre", "post", "deep")} if rr["report"] else None,
            "output": rr["output"], "output_exists": rr["output_exists"],
            "output_sha256": rr["output_sha256"],
            "pair_input": pair_probe(pair_bin, deep_rec["output"], args.timeout),
            "pair_output": pair_probe(pair_bin, rr["output"], args.timeout) if rr["output_exists"] else None,
        }
        summary["reruns"]["owlbear_raw_deep"] = rrec
        (out / "rerun_owlbear_raw_deep.json").write_text(json.dumps(rrec, indent=1))
        print(f"[owlbear_raw_deep_rerun] exit={rrec['exit']} wall={rrec['wall_s']}s "
              f"verdict={(rrec.get('report') or {}).get('verdict')} "
              f"pairs={((rrec.get('pair_input') or {}).get('data') or {}).get('pairs', {}).get('count')}"
              f"->{((rrec.get('pair_output') or {}).get('data') or {}).get('pairs', {}).get('count')} "
              f"result={rrec.get('result_line')!r}")

    summary["total_wall_s"] = round(time.monotonic() - t_start, 1)
    summary["ok"] = not summary["errors"]
    (out / "summary.json").write_text(json.dumps(summary, indent=1))
    print(json.dumps({"ok": summary["ok"], "probes": {k: {"exit": v.get("exit"), "wall_s": v.get("wall_s"),
                                                           "verdict": (v.get("report") or {}).get("verdict"),
                                                           "result_line": v.get("result_line")}
                                                      for k, v in summary["probes"].items()},
                      "total_wall_s": summary["total_wall_s"]}, indent=1))
    return 0 if summary["ok"] else 2


if __name__ == "__main__":
    sys.exit(main())
