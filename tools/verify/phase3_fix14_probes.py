#!/usr/bin/env python3
"""Phase 3.8-fix 7 (phase3-fix14) DR14-T3 — independent repair probes.

Owner report to verify (docs/phase3-fix14/PLAN.md):
  normal repair of `DnD_-_Ship_2.stl` splits 12 bowtie vertices and *adds*
  28 intersecting pairs (29 -> 57); `--deep` stops after 1 round saying
  `deep: {rounds: 1, watertight: true}` while blocking pairs remain, with no
  explanation of why it stopped.

This script measures, independently of the repair report:
  P1  owner raw facts          pair_probe on the raw owner STL (tris, shells,
                               non-manifold vertices, pairs, volume, ...)
  P2  owner normal repair      exit/verdict/copy; independent pair count
                               before/after (pair_probe); which post pairs
                               touch vertices that did not exist before;
                               non-manifold-vertex split honesty
  P3  owner deep repair        deep.rounds / deep.stopped / deep.watertight,
                               honest stop sentence, verdict stays partial
  P4  clean control            small clean box: repair + deep stay clean
  P5  budget controls          --deep --max-rounds 1 / --max-time 1
  P6  synthetic bowtie fixtures (generated here, deterministic):
        bowtie_clear   2-fan bowtie with clearance -> split clean, 0 pairs
        bowtie_thin    2-fan bowtie with a tiny plate inside the inward-offset
                       zone of the moved fan -> must add 0 pairs (split clean
                       or left unsplit honestly)
        pinch_3fan     3-fan pinch vertex -> split clean, 0 pairs
        cross_bowtie   overlapping-box crossing pairs + separate bowtie ->
                       repair/split must not increase the pair count
  P7  (done by the gate) corpus/generated repair sweep baseline vs after.

Every number quoted in docs/phase3-fix14/VERIFICATION.md comes from the
summary.json written here. Never touches the repo or owner files (a copy of
the owner STL is read from --owner; SHA-256 pinned).

Usage:
  python3 tools/verify/phase3_fix14_probes.py --fettle-bin F --pair-probe P \
      --owner OWNER.stl --out OUTDIR --work WORKDIR [--only name ...]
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
PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
OWNER_DEFAULT = Path.home() / ".hermes/cache/scratch/fettle-fix14/tester/fixtures/DnD_-_Ship_2.stl"
OWNER_SHA = "8caa4f02769b5708807e181774aaa2dc383f98bc853b67cbb361b274f753e670"

# ----------------------------------------------------------------------------
# small STL helpers (deterministic binary STL; f64 in Python, f32 on disk)
# ----------------------------------------------------------------------------


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def _add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def _scale(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def _norm(a):
    l = math.sqrt(_dot(a, a)) or 1.0
    return (a[0] / l, a[1] / l, a[2] / l)


def _signed_volume(tris):
    v = 0.0
    for a, b, c in tris:
        v += _dot(a, _cross(b, c)) / 6.0
    return v


def orient_outward(tris):
    """Per-face outward orientation for a single convex closed solid (box, tet):
    flip every triangle whose normal points toward the solid's vertex centroid."""
    tris = [tuple(t) for t in tris]
    pts = [p for t in tris for p in t]
    c = (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts),
         sum(p[2] for p in pts) / len(pts))
    out = []
    for a, b, cvert in tris:
        n = _cross(_sub(b, a), _sub(cvert, a))
        if _dot(n, _sub(a, c)) < 0:
            out.append((a, cvert, b))
        else:
            out.append((a, b, cvert))
    return out


def tet(apex, direction, length, radius):
    """Closed tetrahedron: apex + triangular base ring around `direction`."""
    d = _norm(direction)
    helper = (1.0, 0.0, 0.0) if abs(d[0]) < 0.9 else (0.0, 1.0, 0.0)
    u = _norm(_cross(d, helper))
    v = _cross(d, u)
    base = _add(apex, _scale(d, length))
    ring = []
    for k in range(3):
        th = math.radians(120.0 * k)
        ring.append(_add(base, _add(_scale(u, radius * math.cos(th)), _scale(v, radius * math.sin(th)))))
    tris = [(ring[0], ring[1], ring[2]),
            (apex, ring[0], ring[1]), (apex, ring[1], ring[2]), (apex, ring[2], ring[0])]
    return orient_outward(tris)


def box(lo, hi):
    x0, y0, z0 = lo
    x1, y1, z1 = hi
    p = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
         (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
    idx = [(0, 2, 1), (0, 3, 2),            # bottom  (-z)
           (4, 5, 6), (4, 6, 7),            # top     (+z)
           (0, 1, 5), (0, 5, 4),            # front   (-y)
           (2, 3, 7), (2, 7, 6),            # back    (+y)
           (0, 3, 7), (0, 7, 4),            # left    (-x)
           (1, 2, 6), (1, 6, 5)]            # right   (+x)
    return orient_outward([(p[a], p[b], p[c]) for a, b, c in idx])


def write_stl(path, tris):
    out = bytearray()
    out += b"phase3-fix14 synthetic".ljust(80, b"\0")
    out += struct.pack("<I", len(tris))
    for a, b, c in tris:
        n = _norm(_cross(_sub(b, a), _sub(c, a)))
        out += struct.pack("<3f", *n)
        for p in (a, b, c):
            out += struct.pack("<3f", *p)
        out += struct.pack("<H", 0)
    Path(path).write_bytes(bytes(out))


# ----------------------------------------------------------------------------
# synthetic fixtures (P4/P6). Deterministic: same bytes on every run.
# ----------------------------------------------------------------------------


def fx_clean_box():
    return box((0.0, 0.0, 0.0), (10.0, 10.0, 10.0))


def fx_bowtie_clear():
    """Two closed tetrahedra touching only at the origin (2-fan bowtie, clearance)."""
    return tet((0, 0, 0), (1, 0, 0), 10.0, 2.0) + tet((0, 0, 0), (-1, 0, 0), 10.0, 2.0)


def _tri_polygon(poly):
    """Ear-clipping triangulation of a simple CCW polygon (list of (x, z))."""
    pts = list(poly)
    tris = []

    def area2(a, b, c):
        return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])

    def inside(p, a, b, c):
        return area2(a, b, p) >= 0 and area2(b, c, p) >= 0 and area2(c, a, p) >= 0

    guard = 0
    while len(pts) > 3 and guard < 500:
        guard += 1
        n = len(pts)
        found = False
        for i in range(n):
            a, b, c = pts[i - 1], pts[i], pts[(i + 1) % n]
            if area2(a, b, c) <= 0:
                continue
            if any(inside(p, a, b, c) for j, p in enumerate(pts)
                   if j not in (i - 1, i, (i + 1) % n) and p not in (a, b, c)):
                continue
            tris.append((a, b, c))
            pts.pop(i)
            found = True
            break
        if not found:
            break
    if len(pts) == 3:
        tris.append(tuple(pts))
    return tris


def _slot_prism(sign=1.0):
    """Single-shell C-profile prism: 10x10x10 block (x,y,z in [0,10]) with a thin
    slot cut from the x=10 face down to x=0.4, leaving a 0.4 mm wall next to the
    corner (0,0,0).  Slot z-range = [0.4*s0, 1.6*s0] with s0 = the smallest
    bowtie-split ladder offset for the 20 mm bounding box (diag 34.641 ->
    0.25*diag*1e-4 = 0.0008660 mm).  `sign=-1` mirrors through the origin
    (x,y,z -> -x,-y,-z).

    The word in the owner report: the bowtie split's small inward offset moves
    the fan corner into near geometry.  Here, moving the corner (0,0,0) by the
    smallest offset turns the z=0 face into a ramp z ~= s0*(10-x)/(10-s0) ~=
    0.00083 at x=0.4 -- right inside the slot's z-range -- so an unvalidated
    split cuts through the slot walls of its own shell.  At the next ladder step
    (2*s0: ramp ~0.00166) the ramp clears the slot ceiling (1.6*s0 ~ 0.001386).
    """
    # s0: smallest bowtie-split ladder offset for the 20 mm bbox (diag 34.641).
    # At the baseline the moved corner of the mirrored prism travels by
    # s0 * dir with dir.z ~= -0.265 (measured on this fixture), so its dent
    # ramp on the z=0 face sits at |z| ~= 0.96 * 0.265 * s0 ~= 0.00022.
    # Slot spans [0.5, 1.6] * dz0 so the smallest ladder step cuts through the
    # slot walls and the next step (2x, ramp ~0.00044) clears them.
    s0 = 0.25 * math.sqrt(3.0 * 20.0 * 20.0) * 1e-4
    dz0 = 0.265 * s0
    z0, z1 = 0.5 * dz0, 1.6 * dz0
    y0, y1 = 0.0, 10.0
    prof = [(0.0, 0.0), (10.0, 0.0), (10.0, z0), (0.4, z0), (0.4, z1),
            (10.0, z1), (10.0, 10.0), (0.0, 10.0)]
    tris = []
    n = len(prof)
    for i in range(n):
        (ax, az), (bx, bz) = prof[i], prof[(i + 1) % n]
        a0, b0 = (ax, y0, az), (bx, y0, bz)
        a1, b1 = (ax, y1, az), (bx, y1, bz)
        tris += [(a0, a1, b1), (a0, b1, b0)]            # side wall (outward)
    # caps: ear-clipped polygon (CCW in (x,z)); no T-junctions vs the side walls.
    for (p, r, t) in _tri_polygon(prof):
        # cap at y0: CCW 2D -> normal -y (outward); cap at y1: reversed
        tris.append(((p[0], y0, p[1]), (r[0], y0, r[1]), (t[0], y0, t[1])))
        tris.append(((p[0], y1, p[1]), (t[0], y1, t[1]), (r[0], y1, r[1])))
    if sign < 0:
        # point reflection through the origin flips orientation -> reverse winding back
        tris = [(tuple((-x, -y, -z) for (x, y, z) in tri)[::-1]) for tri in tris]
    return tris


def fx_bowtie_thin():
    """Two single-shell C-prisms sharing only the corner (0,0,0) (2-fan bowtie).
    Each prism has a thin slot within the inward-offset zone of the bowtie
    split (see _slot_prism); whichever fan is moved, an unvalidated split cuts
    through the slot walls of its own shell.  No pre-existing intersections."""
    return _slot_prism(+1.0) + _slot_prism(-1.0)


def fx_pinch_3fan():
    """Three closed tetrahedra sharing only the origin (3-fan pinch vertex)."""
    return (tet((0, 0, 0), (1, 0, 0), 10.0, 2.0)
            + tet((0, 0, 0), (0, 1, 0), 10.0, 2.0)
            + tet((0, 0, 0), (0, 0, 1), 10.0, 2.0))


def fx_cross_bowtie():
    """A slab poking through a box (pre-existing crossing pairs, 8 at the
    baseline probe) + a separate 2-fan bowtie far away."""
    tris = box((0.0, 0.0, 0.0), (10.0, 10.0, 10.0)) + box((9.9, 2.0, 2.0), (20.0, 8.0, 8.0))
    tris += tet((30.0, 5.0, 5.0), (1, 0, 0), 8.0, 1.5) + tet((30.0, 5.0, 5.0), (-1, 0, 0), 8.0, 1.5)
    return tris


def fx_closed_pin_thin():
    """Closed mesh whose only defect is a residual vertex-only pinch: two 10 mm cubes
    touching at the corner (10,10,10) (2-fan bowtie) plus a tiny 0.03 mm cube tucked
    inside the second cube next to that corner (blocks every ladder placement, so the
    vertex stays unsplit).  closed + NM vertices + a 0.03 mm wall -> D-F14-10 says the
    thin-wall advisory must be present."""
    return (box((0.0, 0.0, 0.0), (10.0, 10.0, 10.0))
            + box((10.0, 10.0, 10.0), (20.0, 20.0, 20.0))
            + box((10.0001, 10.0001, 10.0001), (10.0301, 10.0301, 10.0301)))


def fx_open_thick_box():
    """Open box (bottom face missing, 8 tris, boundary edges) that is 10 mm thick:
    repair closes it; the closed thick result must carry no thin-wall advisory."""
    return box((0.0, 0.0, 0.0), (10.0, 10.0, 10.0))[4:]


FIXTURES = {
    "clean_box": fx_clean_box,
    "bowtie_clear": fx_bowtie_clear,
    "bowtie_thin": fx_bowtie_thin,
    "pinch_3fan": fx_pinch_3fan,
    "cross_bowtie": fx_cross_bowtie,
    "closed_pin_thin": fx_closed_pin_thin,
    "open_thick_box": fx_open_thick_box,
}


# ----------------------------------------------------------------------------
# runners
# ----------------------------------------------------------------------------


def sha256_file(path, chunk=1 << 20):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(chunk), b""):
            h.update(b)
    return h.hexdigest()


def run_cmd(args, timeout, cwd=ROOT):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd), capture_output=True, text=True,
                           timeout=timeout)
        return {"exit": p.returncode, "stdout": p.stdout, "stderr": p.stderr,
                "wall_s": round(time.monotonic() - t0, 3), "timeout": False}
    except subprocess.TimeoutExpired as e:
        def dec(x):
            return x.decode() if isinstance(x, bytes) else (x or "")
        return {"exit": None, "stdout": dec(e.stdout), "stderr": dec(e.stderr),
                "wall_s": round(time.monotonic() - t0, 3), "timeout": True}


def compact_pair(d):
    """Compact facts from a pair_probe JSON object."""
    if not d:
        return None
    diag = d.get("diag") or {}
    return {
        "triangles": d.get("triangles"), "vertices": d.get("vertices"),
        "strict_watertight": d.get("strict_watertight"), "signed_volume": d.get("signed_volume"),
        "thickness_ready": d.get("thickness_ready"),
        "thickness_ready_expr": d.get("thickness_ready_expr"),
        "diag": {k: diag.get(k) for k in (
            "shells", "inverted_shells", "self_intersections", "self_intersections_checked",
            "watertight", "boundary_edges", "non_manifold_edges", "non_manifold_vertices",
            "inconsistent_edges", "degenerate_triangles", "duplicate_faces", "loose_vertices",
            "volume")},
        "pairs": {k: (d.get("pairs") or {}).get(k) for k in ("count", "distinct_faces", "capped")},
        "shell_stats": {"components": (d.get("shell_stats") or {}).get("components"),
                        "negative_volume_shells": (d.get("shell_stats") or {}).get("negative_volume_shells"),
                        "shells": (d.get("shell_stats") or {}).get("shells")},
    }


def pair_probe(pair_bin, stl, timeout, pairs_out=None):
    args = [pair_bin, stl, "--cap", "200000"]
    if pairs_out:
        args += ["--pairs-out", pairs_out]
    r = run_cmd(args, timeout)
    data = None
    try:
        data = json.loads(r["stdout"]) if r["stdout"].strip() else None
    except Exception:
        data = None
    po = None
    if pairs_out and Path(pairs_out).is_file():
        try:
            po = json.loads(Path(pairs_out).read_text())
        except Exception:
            po = None
    return {"exit": r["exit"], "wall_s": r["wall_s"], "timeout": r["timeout"],
            "data": data, "pairs_out": po, "stderr_tail": r["stderr"][-300:]}


def new_vertex_pair_stats(pre_po, post_po):
    """How many post pairs touch a vertex position (f32 bits) absent from the pre mesh."""
    if not pre_po or not post_po:
        return None
    pre_verts = {tuple(v) for v in (pre_po.get("all_vertex_bits") or [])}
    fb = post_po.get("face_vertex_bits") or {}
    pairs = post_po.get("pairs") or []

    def face_verts(f):
        b = fb.get(str(f)) or []
        return [tuple(b[i:i + 3]) for i in range(0, len(b), 3)]

    touching = 0
    new_positions = set()
    for a, b in pairs:
        vs = face_verts(a) + face_verts(b)
        new = [v for v in vs if v not in pre_verts]
        if new:
            touching += 1
            new_positions.update(new)
    return {"post_pairs": len(pairs), "pairs_touching_new_vertices": touching,
            "distinct_new_vertex_positions_in_pairs": len(new_positions),
            "new_positions_count": len(new_positions)}


def trim_report(rep):
    if not isinstance(rep, dict):
        return None
    return {k: rep.get(k) for k in (
        "verdict", "result", "pre", "post", "issues", "notes", "warnings", "actions_taken",
        "deep", "triangles_before", "triangles_after", "volume_before", "volume_after",
        "geometry_changed", "kernel_valid", "kernel_status", "issues_found", "issues_fixed",
        "issues_remaining")}


def result_line_from_stdout(stdout):
    lines = [l.strip() for l in (stdout or "").splitlines() if l.strip().startswith("Result:")]
    return lines[-1] if lines else None


def repair_run(fettle, in_path, work_dir, tag, timeout, deep=False, max_rounds=None, max_time=None):
    odir = Path(work_dir) / "repaired"
    odir.mkdir(parents=True, exist_ok=True)
    out_stl = odir / f"{tag}.repaired.stl"
    rep = odir / f"{tag}.repair.json"
    for p in (out_stl, rep):
        if p.exists():
            p.unlink()
    cmd = [fettle, "repair", str(in_path), "-o", str(out_stl), "--json", str(rep)]
    if deep:
        cmd.append("--deep")
    if max_rounds is not None:
        cmd += ["--max-rounds", str(max_rounds)]
    if max_time is not None:
        cmd += ["--max-time", str(max_time)]
    r = run_cmd(cmd, timeout)
    report = None
    if rep.is_file():
        try:
            report = json.loads(rep.read_text())
        except Exception:
            report = None
    return {"cmd": " ".join(str(c) for c in cmd), "exit": r["exit"], "wall_s": r["wall_s"],
            "timeout": r["timeout"], "stdout": r["stdout"], "stderr": r["stderr"],
            "result_line": result_line_from_stdout(r["stdout"]), "report": report,
            "out_stl": str(out_stl), "output_exists": out_stl.is_file(),
            "output_sha256": sha256_file(out_stl) if out_stl.is_file() else None,
            "rep_path": str(rep)}


def record_repair_probe(fettle, pair_bin, name, in_path, work_dir, timeout, deep=False,
                        max_rounds=None, max_time=None, with_new_vertex=False):
    po_file = None
    if with_new_vertex:
        po_file = str(Path(work_dir) / "pairs" / f"{name}_in.pairs.json")
        Path(po_file).parent.mkdir(parents=True, exist_ok=True)
    pin = pair_probe(pair_bin, str(in_path), timeout, pairs_out=po_file)
    rr = repair_run(fettle, in_path, work_dir, name, timeout, deep=deep,
                    max_rounds=max_rounds, max_time=max_time)
    rec = {
        "name": name, "input": str(in_path), "input_sha256": sha256_file(in_path),
        "deep_requested": bool(deep), "max_rounds": max_rounds, "max_time": max_time,
        "cmd": rr["cmd"], "exit": rr["exit"], "wall_s": rr["wall_s"], "timeout": rr["timeout"],
        "result_line": rr["result_line"],
        "stdout_tail": rr["stdout"][-2500:], "stderr_tail": rr["stderr"][-800:],
        "report": trim_report(rr["report"]),
        "raw_deep": ((rr["report"] or {}).get("deep") if isinstance(rr["report"], dict) else None),
        "output": rr["out_stl"], "output_exists": rr["output_exists"],
        "output_sha256": rr["output_sha256"],
        "pair_input": compact_pair(pin["data"]),
        "pair_input_wall_s": pin["wall_s"],
        "pairs_out": None, "pair_output": None, "pair_output_wall_s": None,
        "new_vertex_stats": None,
    }
    if rr["output_exists"]:
        po_file2 = None
        if with_new_vertex:
            po_file2 = str(Path(work_dir) / "pairs" / f"{name}_out.pairs.json")
        pout = pair_probe(pair_bin, rr["out_stl"], timeout, pairs_out=po_file2)
        rec["pair_output"] = compact_pair(pout["data"])
        rec["pair_output_wall_s"] = pout["wall_s"]
        rec["pairs_out"] = pout["pairs_out"] if with_new_vertex else None
        if with_new_vertex:
            rec["new_vertex_stats"] = new_vertex_pair_stats(pin["pairs_out"], pout["pairs_out"])
        if po_file:
            # free the bulky detailed pair list from the database (kept in work dir only)
            pass
    return rec


def gen_fixtures(gen_dir, forced=False):
    gen_dir = Path(gen_dir)
    gen_dir.mkdir(parents=True, exist_ok=True)
    out = {}
    for name, fn in FIXTURES.items():
        p = gen_dir / f"{name}.stl"
        tris = fn()
        write_stl(p, tris)
        out[name] = {"path": str(p), "sha256": sha256_file(p), "bytes": p.stat().st_size,
                     "triangles": len(tris)}
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fettle-bin", default=str(ROOT / "target/release/fettle"))
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER_DEFAULT))
    ap.add_argument("--out", required=True)
    ap.add_argument("--work", default=None)
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--only", action="append", default=[])
    args = ap.parse_args()

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    work = Path(args.work) if args.work else out / "work"
    work.mkdir(parents=True, exist_ok=True)
    fettle = str(Path(args.fettle_bin).resolve())
    pair_bin = str(Path(args.pair_probe).resolve())
    owner = Path(args.owner)
    t_start = time.monotonic()

    def want(name):
        return not args.only or name in args.only

    summary = {
        "schema": "fettle.verify.phase3_fix14_probes/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "fettle_bin": fettle,
        "fettle_sha256": sha256_file(fettle) if Path(fettle).is_file() else None,
        "pair_probe_bin": pair_bin,
        "pair_probe_sha256": sha256_file(pair_bin) if Path(pair_bin).is_file() else None,
        "owner": {"path": str(owner), "sha256": sha256_file(owner) if owner.is_file() else None,
                  "expected_sha256": OWNER_SHA,
                  "match": owner.is_file() and sha256_file(owner) == OWNER_SHA},
        "fixtures": {},
        "probes": {},
        "errors": [],
    }
    if not summary["owner"]["match"]:
        summary["errors"].append(f"owner fixture missing or sha mismatch: {owner}")
        print("OWNER FIXTURE PROBLEM:", summary["owner"], flush=True)

    # ---- synthetic fixtures (needed for P4/P6) ----
    if any(want(n) for n in ("clean_box_repair", "clean_box_deep", "bowtie_clear", "bowtie_thin",
                             "pinch_3fan", "cross_bowtie", "closed_pin_thin", "open_thick_box")):
        summary["fixtures"] = gen_fixtures(work / "gen")
        for k, f in summary["fixtures"].items():
            print(f"[fixture {k}] {f['triangles']} tris {f['bytes']} B sha {f['sha256'][:16]}", flush=True)

    probes = {}

    def run(name, fn):
        if not want(name):
            return
        t0 = time.monotonic()
        rec = fn()
        rec["name"] = name
        rec["wall_s"] = round(time.monotonic() - t0, 3)
        probes[name] = rec
        rep = rec.get("report") or {}
        po = rec.get("pair_output") or {}
        print(f"[{name}] exit={rec.get('exit')} wall={rec.get('wall_s')}s "
              f"verdict={rep.get('verdict')} pairs="
              f"{(rec.get('pair_input') or {}).get('pairs', {}).get('count')}->"
              f"{(po.get('pairs') or {}).get('count')} "
              f"deep={rec.get('raw_deep')} result={rec.get('result_line')!r}", flush=True)
        (out / f"{name}.json").write_text(json.dumps(rec, indent=1) + "\n")

    # P1 — owner raw facts
    if want("owner_raw"):
        def _owner_raw():
            one = pair_probe(pair_bin, str(owner), args.timeout)
            return {"input": str(owner), "input_sha256": summary["owner"]["sha256"],
                    "exit": one["exit"], "pair_probe": compact_pair(one["data"]),
                    "pair_probe_wall_s": one["wall_s"]}
        run("owner_raw", _owner_raw)
        if "owner_raw" in probes:
            summary["probes"]["owner_raw"] = probes["owner_raw"]

    if owner.is_file() and summary["owner"]["match"]:
        # P2 — owner normal repair
        run("owner_normal", lambda: record_repair_probe(
            fettle, pair_bin, "owner_normal", owner, work, args.timeout, with_new_vertex=True))
        # P3 — owner deep repair
        run("owner_deep", lambda: record_repair_probe(
            fettle, pair_bin, "owner_deep", owner, work, args.timeout, deep=True, with_new_vertex=True))
        # P5 — budget controls
        run("owner_deep_max1", lambda: record_repair_probe(
            fettle, pair_bin, "owner_deep_max1", owner, work, args.timeout, deep=True, max_rounds=1))
        run("owner_deep_time1", lambda: record_repair_probe(
            fettle, pair_bin, "owner_deep_time1", owner, work, args.timeout, deep=True, max_time=1))

    # P4 — clean box control
    if "clean_box" in summary["fixtures"]:
        cb = Path(summary["fixtures"]["clean_box"]["path"])
        run("clean_box_repair", lambda: record_repair_probe(
            fettle, pair_bin, "clean_box_repair", cb, work, args.timeout))
        run("clean_box_deep", lambda: record_repair_probe(
            fettle, pair_bin, "clean_box_deep", cb, work, args.timeout, deep=True))

    # P6 — synthetic bowtie / pinch / crossing fixtures
    for fx in ("bowtie_clear", "bowtie_thin", "pinch_3fan", "cross_bowtie",
               "closed_pin_thin", "open_thick_box"):
        if fx in summary["fixtures"]:
            path = Path(summary["fixtures"][fx]["path"])
            run(fx, lambda fx=fx, path=path: record_repair_probe(
                fettle, pair_bin, fx, path, work, args.timeout))

    summary["probes"] = probes
    summary["ok"] = not summary["errors"] and all(
        p.get("exit") in (0, 1) and not p.get("timeout") for p in probes.values())
    summary["total_wall_s"] = round(time.monotonic() - t_start, 1)
    (out / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
    print("PROBES_OK" if summary["ok"] else f"PROBES_PROBLEMS errors={summary['errors']}",
          f"wall={summary['total_wall_s']}s", flush=True)
    return 0 if summary["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
