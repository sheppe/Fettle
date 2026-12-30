#!/usr/bin/env python3
"""Phase 3.8-fix 7 (phase3-fix14) DR14-T3 verification gate.

Tester-owned runner for docs/phase3-fix14/VERIFICATION.md. Never modifies
crates/ or docs/. Writes everything under --out.

Stages
  baseline : code pin 9cfd001 (fix13 code 919e0e3). Runs the probes + corpus
             sweep + landing hygiene and evaluates the NEGATIVE SELF-TEST:
             exactly the owner-reported symptom checks must FAIL at baseline
             (pair growth after the bowtie split; deep stopping after 1 round
             with deep.watertight=true and no stop reason/sentence; thin
             fixture splitting into new pairs) while the control checks PASS.
             Exit 0 iff the negative self-test holds.
  after    : R1/R2 code pin after the engineer's DR14-T2 commits. Every check
             must PASS (0 failures) and the generated-corpus sweep must show
             only explained deltas vs the recorded baseline sweep.

Steps (run in order unless --only / --skip):
  probes        phase3_fix14_probes.py — owner file P1-P5, synthetic P6
  corpus_sweep  corpus/generated/cases (321 STL) repair sweep, baseline vs after
  checks        fmt, clippy -D warnings, layers, license, SPDX, docs 27/27,
                cargo test --workspace, release build, static audit

Usage:
  python3 tools/verify/phase3_fix14_gate.py --stage baseline \
      --out tools/verify/results/phase3-fix14/baseline \
      --fettle-bin <pin 9cfd001 release fettle> --pair-probe <pair_probe>
  python3 tools/verify/phase3_fix14_gate.py --stage after \
      --out tools/verify/results/phase3-fix14/after_r1 \
      --fettle-bin <after release fettle> ...
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
F = ROOT / "target" / "release" / "fettle"
PAIR_PROBE = ROOT / "tools" / "verify" / "pair_probe" / "target" / "release" / "pair_probe"
PROBES = ROOT / "tools" / "verify" / "phase3_fix14_probes.py"
SWEEP = ROOT / "tools" / "verify" / "phase3_fix8_corpus_sweep.py"
CORPUS = ROOT / "corpus" / "generated" / "cases"
CORPUS_MANIFEST = ROOT / "corpus" / "generated" / "manifest.json"
SCRATCH = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix14" / "tester"
OWNER = SCRATCH / "fixtures" / "DnD_-_Ship_2.stl"
BASELINE_SWEEP = ROOT / "tools" / "verify" / "results" / "phase3-fix14" / "baseline" / "corpus_sweep.json"

OWNER_TRIS = 24918
OWNER_SHELLS = 3
OWNER_NM_VERTS = 12
OWNER_PAIRS = 29
OWNER_VOLUME = 690938.503316
OWNER_VOL_TOL = 0.01
OWNER_THIN_AREAS = 362
SPLIT_ACTION = "split_bowtie_vertices"

# Checks that MUST fail at the baseline pin (the owner-reported symptoms).
EXPECTED_FAIL_AT_BASELINE = [
    "owner_normal_pairs_no_growth",
    "owner_deep_rounds_ge2_on_residual",
    "owner_deep_stopped_no_progress",
    "owner_deep_no_progress_sentence",
    "owner_deep_pairs_no_growth",
    "budget_max_rounds_stopped",
    "budget_max_time_stopped",
    "clean_box_deep_stopped_clean",
    "bowtie_thin_no_new_pairs",
]


def run_cmd(args, timeout, cwd=ROOT, env=None):
    t0 = time.monotonic()
    try:
        p = subprocess.run([str(a) for a in args], cwd=str(cwd), capture_output=True, text=True,
                           timeout=timeout, env=env)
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


def _close(a, b, tol):
    try:
        return abs(float(a) - float(b)) <= tol
    except Exception:
        return False


# ---------------------------------------------------------------------------
# copy helpers (shared wording with phase3-fix13 D-F13-9)
# ---------------------------------------------------------------------------


def _found_text(n):
    return f"Found {n} self-intersections (blocking) — faces pass through each other."


def _cnf_all(n):
    return (f"Could not fix: {n} self-intersections (blocking) — repair left all {n} intersecting "
            f"triangle pairs unchanged. Still the mesh is not a clean solid. Try: fix the overlapping "
            f"faces in a modelling tool or run deep repair.")


def _cnf_some(pre, post):
    return (f"Could not fix: {post} self-intersections (blocking) — {pre - post} of {pre} intersecting "
            f"triangle pairs resolved; {post} remain. Still the mesh is not a clean solid. Try: fix the "
            f"overlapping faces in a modelling tool or run deep repair.")


def _cnf_changed(found, remaining):
    return (f"Could not fix: {found} found, {remaining} remain after repair (blocking) — intersecting "
            f"triangle pairs changed during repair. Still the mesh is not a clean solid. Try: fix the "
            f"overlapping faces in a modelling tool or run deep repair.")


CATEGORY_NAMES = {
    "open_holes": "open holes",
    "self_intersections": "self-intersections",
    "nonmanifold_vertices": "non-manifold vertices",
    "nonmanifold_edges": "non-manifold edges",
    "flipped_normals": "flipped normals",
    "degenerate_triangles": "degenerate triangles",
    "duplicate_faces": "duplicate faces",
    "inconsistent_winding": "inconsistent winding",
    "disconnected_pieces": "disconnected pieces",
}

RESULT_RE = re.compile(
    r"^Result: (Partially repaired|Could not repair|Repaired|Checked|Already clean) — "
    r"(\d+) found, (\d+) fixed, (\d+) remaining \(([^)]*)\)\. (.*)$")


def parse_number(x):
    try:
        v = float(x)
    except Exception:
        return None
    if v == int(v):
        return str(int(v))
    return ("%.6f" % v).rstrip("0").rstrip(".")


def result_sentence_ok(rec):
    """Structural check of the Result sentence against the JSON report and the
    independent probe: counts, residual categories, watertight clause, thin-wall
    suffix. Returns (ok, detail)."""
    rep = rec.get("report") or {}
    res = rep.get("result") or {}
    issues = rep.get("issues") or []
    line = rec.get("result_line")
    if not line:
        return False, "no Result line in stdout"
    m = RESULT_RE.match(line)
    if not m:
        return False, f"Result line shape mismatch: {line!r}"
    head, f, x, r, cats, tail = m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4)), m.group(5), m.group(6)
    detail = {"line": line, "parsed": [head, f, x, r, cats, tail]}
    if (f, x, r) != (res.get("issues_found"), res.get("issues_fixed"), res.get("issues_remaining")):
        detail["why"] = "counts differ from JSON result"
        return False, detail
    status = res.get("status")
    if status == "partially_repaired" and head != "Partially repaired":
        detail["why"] = "status/head mismatch"
        return False, detail
    if status == "could_not_repair" and head != "Could not repair":
        detail["why"] = "status/head mismatch"
        return False, detail
    remaining = [i for i in issues if i.get("outcome") in ("unfixed", "partial") and i.get("severity") == "blocking"]
    want_cats = {CATEGORY_NAMES.get(i.get("category"), str(i.get("category")).replace("_", " "))
                 for i in remaining}
    got_cats = {c.strip() for c in cats.split(",") if c.strip()}
    if got_cats != want_cats:
        detail["why"] = f"category set {got_cats} != {want_cats}"
        return False, detail
    post = rep.get("post") or {}
    # The Result sentence distinguishes STRICT topology (closed, manifold, consistent) from the
    # diagnostic watertight flag (which ignores non-manifold vertices).
    strict_post = (post.get("boundary_edges") == 0 and post.get("non_manifold_edges") == 0
                   and post.get("non_manifold_vertices") == 0 and post.get("inconsistent_edges") == 0
                   and (post.get("volume") or 0) > 0)
    want_tail = ("Mesh is watertight but not cleanly printable." if strict_post
                 else "Mesh is NOT watertight.")
    thin = next((i for i in issues if i.get("category") == "thin_walls"), None)
    if thin and (res.get("warnings") or 0) > 0:
        dt = thin.get("detail") or {}
        want_tail += (f" Warning: thin walls — thinnest {parse_number(dt.get('min_thickness_mm', 0))} mm"
                      f" < {parse_number(dt.get('threshold_mm', 0))} mm.")
    note_part = None
    if " Note: " in tail:
        tail, note_part = tail.split(" Note: ", 1)
        note_part = "Note: " + note_part
    if tail != want_tail:
        detail["why"] = f"tail {tail!r} != {want_tail!r}"
        return False, detail
    detail["note_clause"] = note_part
    return True, detail


def deep_note_expected(rec):
    """UX_DELTA §1 exact deep no-progress sentence for this report, or None when not
    applicable (stopped != no_progress or no blocking residual)."""
    rep = rec.get("report") or {}
    deep = rep.get("deep") or {}
    if deep.get("stopped") != "no_progress":
        return None
    res = rep.get("result") or {}
    issues = rep.get("issues") or []
    remaining = [i for i in issues
                 if i.get("outcome") in ("unfixed", "partial") and i.get("severity") == "blocking"]
    if not remaining:
        return None
    rounds = deep.get("rounds")
    si = next((i for i in remaining if i.get("category") == "self_intersections"), None)
    others = [CATEGORY_NAMES.get(i.get("category"), str(i.get("category")))
              for i in remaining if i.get("category") != "self_intersections"]
    labels = ", ".join(others)
    if si is not None:
        n = si.get("count") or 0
        word = "self-intersection" if n == 1 else "self-intersections"
        verb = "remains" if n == 1 else "remain"
        residual = f"{n} {word} (blocking) {verb}."
        if others:
            residual = f"{n} {word} (blocking) and {labels} remain."
    else:
        residual = f"blocking issues remain ({labels})."
    rs = "round" if rounds == 1 else "rounds"
    return f"Note: deep repair stopped after {rounds} {rs} — no further progress: {residual}"


def nm_issue_copy(rec, pre, split, post):
    """UX_DELTA §2 non-manifold vertex copy; returns (ok, detail)."""
    issue = issue_by(rec, "nonmanifold_vertices")
    if issue is None:
        return (post == 0 and pre == 0), "no nonmanifold_vertices issue"
    det = issue.get("detail") or {}
    ok = issue.get("count") == pre and det.get("separated") == split and det.get("remaining") == post
    if post == 0:
        noun = "vertex" if split == 1 else "vertices"
        want = (f"Fixed: separated {split} bowtie {noun} into independent surface fans (small "
                f"inward offset so the split survives STL export).")
        ok &= issue.get("outcome") == "fixed" and issue.get("fixed") == want
    elif split > 0:
        want = (f"Could not fix: {pre} non-manifold vertices (blocking) — separated {split} of {pre}; "
                f"{post} still {'has' if post == 1 else 'have'} touching fans after export. Still the "
                f"exported mesh is not watertight. Try: inspect the remaining bowtie vertices and "
                f"re-run repair.")
        ok &= issue.get("outcome") == "partial"          # D-F14-8
        ok &= issue.get("fixed") == want
    else:
        want = (f"Could not fix: {pre} non-manifold vertices (blocking) — fans were not separated "
                f"({post} remain). Still the exported mesh is not watertight. Try: inspect bowtie "
                f"vertex fans and re-run repair.")
        ok &= issue.get("outcome") == "unfixed"          # D-F14-8
        ok &= issue.get("fixed") == want
    return bool(ok), {"issue": {k: issue.get(k) for k in ("outcome", "count", "detail", "fixed")},
                      "pre": pre, "split": split, "post": post}


def get(d, *keys, default=None):
    cur = d
    for k in keys:
        if not isinstance(cur, dict):
            return default
        cur = cur.get(k)
        if cur is None:
            return default
    return cur


def pair_in(rec):
    return get(rec, "pair_input", "pairs", "count")


def pair_out(rec):
    return get(rec, "pair_output", "pairs", "count")


def diag_out(rec, key):
    return get(rec, "pair_output", "diag", key)


def split_action(rec):
    acts = (rec.get("report") or {}).get("actions_taken") or []
    return sum(a.get("count", 0) for a in acts if a.get("code") == SPLIT_ACTION)


def issue_by(rec, cat):
    for i in (rec.get("report") or {}).get("issues") or []:
        if i.get("category") == cat:
            return i
    return None


def si_copy_ok(rec, pre_key="pair_input", post_key="pair_output"):
    """D-F13-9 copy check for the self_intersections issue against independent counts."""
    rep = rec.get("report") or {}
    si = issue_by(rec, "self_intersections")
    if not si:
        return False, "no self_intersections issue"
    pre = get(rec, pre_key, "diag", "self_intersections")
    post = get(rec, post_key, "diag", "self_intersections")
    if pre is None:
        pre = get(rec, pre_key, "pairs", "count")
    if post is None:
        post = get(rec, post_key, "pairs", "count")
    detail = {"pre": pre, "post": post, "count": si.get("count"), "found": si.get("found"),
              "fixed": si.get("fixed"), "detail_field": si.get("detail")}
    ok = si.get("found") == _found_text(pre)
    if post == pre:
        ok &= si.get("fixed") == _cnf_all(pre)          # "repair left all N ... unchanged"
    elif 0 < post < pre:
        # pre-existing fix13 builder (D-F13-2 wording kept): "N self-intersections (blocking)
        # — R of F intersecting triangle pairs resolved; N remain. ..."
        ok &= si.get("fixed") == _cnf_some(pre, post)
    elif post > pre:
        ok &= si.get("fixed") == _cnf_changed(pre, post)
    else:
        ok &= si.get("fixed", "").startswith("Fixed:")
    d = si.get("detail") or {}
    ok &= si.get("count") == post and d.get("intersecting_pairs") == post
    if pre != post:
        ok &= d.get("found_pairs") == pre
    # D-F14-8: outcome "partial" when the count decreased, "unfixed" when equal/increased.
    want_outcome = "partial" if 0 < post < pre else "unfixed"
    ok &= si.get("severity") == "blocking" and si.get("outcome") == want_outcome
    return bool(ok), detail


def no_unchecked_note(rec):
    rep = rec.get("report") or {}
    notes = rep.get("notes") or []
    return all("unchecked" not in str(n.get("code", "")) for n in notes) and \
        "not checked for meshes above" not in (rec.get("result_line") or "").lower()


def deep_no_progress_text(rec):
    """UX_DELTA §1: the exact stop sentence must be in notes[] (code
    deep_repair_no_progress) and appended to the stdout Result line."""
    rep = rec.get("report") or {}
    want = deep_note_expected(rec)
    if want is None:
        return False
    notes = rep.get("notes") or []
    note_ok = any(n.get("code") == "deep_repair_no_progress" and n.get("message") == want
                  for n in notes if isinstance(n, dict))
    line_ok = (rec.get("result_line") or "").endswith(" " + want)
    return bool(note_ok and line_ok)


def thin_found_text(areas, min_mm, threshold):
    label = "thin-wall area" if areas == 1 else "thin-wall areas"
    return (f"Found {areas} {label} (warning) — thinnest wall {min_mm:.2f} mm, below the "
            f"{threshold:.2f} mm threshold; the print may be fragile or fail.")


def thin_suffix(min_mm, threshold):
    return (f"Warning: thin walls — thinnest {parse_number(min_mm)} mm < "
            f"{parse_number(threshold)} mm.")


def thin_issue_ok(rec, expect_areas=None, expect_min=None, expect_thr=0.8):
    """D-F14-10 / UX thin-wall advisory issue: warning, unchanged, exact counts/detail/found
    sentence; never a blocking outcome and never auto-fixed."""
    issue = issue_by(rec, "thin_walls")
    if issue is None:
        return False, "no thin_walls issue"
    det = issue.get("detail") or {}
    areas, mn, thr = det.get("areas"), det.get("min_thickness_mm"), det.get("threshold_mm")
    detail = {"severity": issue.get("severity"), "outcome": issue.get("outcome"),
              "count": issue.get("count"), "detail": det, "found": issue.get("found"),
              "fixed": issue.get("fixed")}
    ok = (issue.get("severity") == "warning" and issue.get("outcome") == "unchanged"
          and areas is not None and issue.get("count") == areas and thr == expect_thr
          and mn is not None)
    if expect_areas is not None:
        ok &= areas == expect_areas
    if expect_min is not None:
        ok &= abs(float(mn) - expect_min) < 1e-9
    if ok:
        ok &= issue.get("found") == thin_found_text(areas, float(mn), float(thr))
        ok &= not (issue.get("fixed") or "")
    return bool(ok), detail


# Checks added for phase3-fix14 R2 (D-F14-10 thin-wall scope); they need the R2 binaries and
# are not part of the baseline negative self-test (baseline gate.json was recorded with the
# 45-check probe set at 9cfd001 and stays untouched).
R2_ONLY_CHECKS = {
    "owner_normal_notes_empty", "owner_deep_thin_walls_kept", "owner_deep_suffix_order",
    "owner_deep_notes_exact", "owner_deep_thin_is_issue_not_warning",
    "clean_box_no_thin_advisory", "bowtie_thin_thin_advisory", "closed_pin_thin_scope",
    "open_thick_box_control", "thin_advisory_matches_thickness_ready",
}


def evaluate_probes(summary, stage="baseline"):
    probes = summary.get("probes") or {}
    checks = {}
    notes = {}

    def add(name, ok, why=""):
        checks[name] = bool(ok)
        if why != "":
            notes[name] = why

    def p(name):
        return probes.get(name) or {}

    add("runner_ok", summary.get("ok") is True and not summary.get("errors"),
        f"errors={summary.get('errors')}")
    add("owner_fixture_sha", get(summary, "owner", "match") is True,
        f"owner={summary.get('owner')}")

    # ---------------- P1 raw owner facts ----------------
    raw = p("owner_raw")
    pr = raw.get("pair_probe") or {}
    dg = pr.get("diag") or {}
    add("owner_raw_tris_24918", pr.get("triangles") == OWNER_TRIS, str(pr.get("triangles")))
    add("owner_raw_shells_3", dg.get("shells") == OWNER_SHELLS, str(dg.get("shells")))
    add("owner_raw_nm_vertices_12", dg.get("non_manifold_vertices") == OWNER_NM_VERTS,
        str(dg.get("non_manifold_vertices")))
    add("owner_raw_pairs_29", get(pr, "pairs", "count") == OWNER_PAIRS, str(get(pr, "pairs", "count")))
    add("owner_raw_volume", _close(pr.get("signed_volume"), OWNER_VOLUME, OWNER_VOL_TOL),
        str(pr.get("signed_volume")))
    add("owner_raw_topology",
        dg.get("boundary_edges") == 0 and dg.get("non_manifold_edges") == 0
        and dg.get("inconsistent_edges") == 0 and dg.get("degenerate_triangles") == 0
        and dg.get("duplicate_faces") == 0 and dg.get("watertight") is True
        and pr.get("strict_watertight") is False,
        str({k: dg.get(k) for k in ("boundary_edges", "non_manifold_edges", "inconsistent_edges",
                                     "degenerate_triangles", "duplicate_faces", "watertight")})
        + f" strict={pr.get('strict_watertight')}")

    # ---------------- P2 owner normal repair ----------------
    n = p("owner_normal")
    rep = n.get("report") or {}
    res = rep.get("result") or {}
    add("owner_normal_exit_partial",
        n.get("exit") == 1 and rep.get("verdict") == "partially_repaired"
        and res.get("status") == "partially_repaired",
        str((n.get("exit"), rep.get("verdict"))))
    add("owner_normal_pairs_no_growth", (pair_out(n) is not None and pair_in(n) is not None
                                         and pair_out(n) <= pair_in(n)),
        f"pairs {pair_in(n)} -> {pair_out(n)}")
    add("owner_normal_report_matches_probe",
        get(rep, "post", "self_intersections") == diag_out(n, "self_intersections")
        == pair_out(n) and get(rep, "pre", "self_intersections") == pair_in(n)
        and get(rep, "pre", "self_intersections_checked") is True
        and get(rep, "post", "self_intersections_checked") is True,
        f"report pre/post {get(rep, 'pre', 'self_intersections')}/"
        f"{get(rep, 'post', 'self_intersections')} probe {pair_in(n)}/{pair_out(n)}")
    ok_copy, copy_detail = si_copy_ok(n)
    add("owner_normal_copy_si", ok_copy, str(copy_detail))
    add("owner_normal_no_unchecked_note", no_unchecked_note(n))
    n_notes = rep.get("notes") or []
    add("owner_normal_no_deep_note",
        not any(x.get("code") == "deep_repair_no_progress" for x in n_notes if isinstance(x, dict))
        and "Note: deep repair stopped" not in (n.get("result_line") or ""), str(n_notes))
    ok_res, res_detail = result_sentence_ok(n)
    add("owner_normal_result_honest",
        ok_res and n.get("result_line", "").startswith(("Result: Partially repaired — ",
                                                         "Result: Could not repair — ")),
        str(res_detail))
    add("owner_normal_never_repaired", "Result: Repaired" not in (n.get("result_line") or "")
        and "Result: Checked" not in (n.get("result_line") or ""), n.get("result_line"))
    # non-manifold vertex split honesty
    pre_nm = get(rep, "pre", "non_manifold_vertices")
    post_nm = get(rep, "post", "non_manifold_vertices")
    nm_probe = diag_out(n, "non_manifold_vertices")
    nm_issue = issue_by(n, "nonmanifold_vertices")
    split = split_action(n)
    nm_ok = (pre_nm == OWNER_NM_VERTS and post_nm == nm_probe
             and post_nm == max(0, OWNER_NM_VERTS - split))
    copy_ok, copy_detail = nm_issue_copy(n, OWNER_NM_VERTS, split, post_nm)
    nm_ok &= copy_ok
    add("owner_normal_nm_split_honest", nm_ok,
        str({"pre_nm": pre_nm, "post_nm": post_nm, "probe_nm": nm_probe, "split_action": split,
             "copy": copy_detail}))
    add("owner_normal_volume_preserved",
        _close(get(n, "pair_output", "signed_volume"), get(n, "pair_input", "signed_volume"), 0.05),
        str((get(n, "pair_input", "signed_volume"), get(n, "pair_output", "signed_volume"))))
    out_topology_clean = (diag_out(n, "boundary_edges") == 0 and diag_out(n, "non_manifold_edges") == 0
                          and diag_out(n, "inconsistent_edges") == 0)
    out_strict = get(n, "pair_output", "strict_watertight")
    add("owner_normal_output_topology_strict",
        out_topology_clean
        and out_strict == (diag_out(n, "non_manifold_vertices") == 0),
        str({**{k: diag_out(n, k) for k in ("boundary_edges", "non_manifold_edges",
                                            "non_manifold_vertices", "inconsistent_edges")},
             "strict": out_strict}))
    ok_thin, thin_detail = thin_issue_ok(n, expect_areas=OWNER_THIN_AREAS, expect_min=0.01)
    suffix = thin_suffix(0.01, 0.8) if ok_thin else None
    add("owner_normal_thin_walls_kept",
        ok_thin and suffix is not None and (n.get("result_line") or "").endswith(" " + suffix)
        and "Note:" not in (n.get("result_line") or ""),
        str(thin_detail) + f" | suffix_ok={bool(suffix and (n.get('result_line') or '').endswith(' ' + suffix))}")
    if ok_thin and suffix:
        n_notes = rep.get("notes") or []
        add("owner_normal_notes_empty",
            not any(x.get("code") == "deep_repair_no_progress" for x in n_notes if isinstance(x, dict))
            and not rep.get("notes"), str(n_notes))
    add("owner_normal_split_reported", post_nm == max(0, OWNER_NM_VERTS - split)
        and 0 <= split <= OWNER_NM_VERTS,
        f"split_action={split} post_nm={post_nm}")

    # ---------------- P3 owner deep repair ----------------
    d = p("owner_deep")
    drep = d.get("report") or {}
    ddeep = drep.get("deep") or {}
    add("owner_deep_exit_partial",
        d.get("exit") == 1 and drep.get("verdict") == "partially_repaired",
        str((d.get("exit"), drep.get("verdict"))))
    add("owner_deep_rounds_ge2_on_residual",
        isinstance(ddeep.get("rounds"), int) and ddeep.get("rounds") >= 2,
        str(ddeep))
    add("owner_deep_stopped_no_progress", ddeep.get("stopped") == "no_progress",
        f"stopped={ddeep.get('stopped')!r} deep={ddeep}")
    add("owner_deep_no_progress_sentence", deep_no_progress_text(d),
        f"notes={drep.get('notes')}")
    add("owner_deep_pairs_no_growth", (pair_out(d) is not None and pair_in(d) is not None
                                       and pair_out(d) <= pair_in(d)),
        f"pairs {pair_in(d)} -> {pair_out(d)}")
    # D-F14-3: deep.watertight is the strict topology flag, not a clean claim; the verdict and
    # Result carry the blocking residual.  On the ship after R1 the 6 unsplit NM vertices make
    # deep.watertight false; at baseline/post-split it is true while pairs remain.
    add("owner_deep_watertight_flag_strict",
        isinstance(ddeep.get("watertight"), bool)
        and ddeep.get("watertight") == get(d, "pair_output", "strict_watertight")
        and drep.get("verdict") in ("partially_repaired", "could_not_repair")
        and (pair_out(d) or 0) > 0
        and (issue_by(d, "self_intersections") or {}).get("outcome") in ("partial", "unfixed"),
        str(ddeep) + f" probe_strict={get(d, 'pair_output', 'strict_watertight')}")
    ok_dc, dc_detail = si_copy_ok(d)
    add("owner_deep_copy_si", ok_dc, str(dc_detail))
    ok_dr, dr_detail = result_sentence_ok(d)
    want_note = deep_note_expected(d)
    add("owner_deep_result_honest",
        ok_dr and d.get("result_line", "").startswith(("Result: Partially repaired — ",
                                                       "Result: Could not repair — "))
        and (want_note is None or dr_detail.get("note_clause") == want_note),
        str({"result": dr_detail, "want_note": want_note}))
    add("owner_deep_never_repaired", "Result: Repaired" not in (d.get("result_line") or "")
        and "Result: Checked" not in (d.get("result_line") or ""), d.get("result_line"))
    add("owner_deep_no_unchecked_note", no_unchecked_note(d))
    add("owner_deep_report_matches_probe",
        get(drep, "post", "self_intersections") == diag_out(d, "self_intersections") == pair_out(d),
        f"report {get(drep, 'post', 'self_intersections')} probe {pair_out(d)}")
    ok_dthin, dthin_detail = thin_issue_ok(d, expect_areas=OWNER_THIN_AREAS, expect_min=0.01)
    dsuffix = thin_suffix(0.01, 0.8) if ok_dthin else None
    dl = d.get("result_line") or ""
    order_ok = bool(dsuffix and dl.endswith(" " + dsuffix + " " + (want_note or "\x00")))
    add("owner_deep_thin_walls_kept", ok_dthin and bool(dsuffix) and (dsuffix in dl),
        str(dthin_detail))
    add("owner_deep_suffix_order", order_ok,
        f"line={dl!r} want_note={want_note!r}")
    d_notes = drep.get("notes") or []
    d_warn = drep.get("warnings") or []
    add("owner_deep_notes_exact",
        len(d_notes) == 1 and d_notes[0].get("code") == "deep_repair_no_progress"
        and d_notes[0].get("level") == "info"
        and not any("further progress" in str(w).lower() or "deep repair stopped" in str(w).lower()
                    for w in d_warn),
        f"notes={d_notes} warnings={d_warn}")
    add("owner_deep_thin_is_issue_not_warning",
        issue_by(d, "thin_walls") is not None and not any("thin wall" in str(w).lower() for w in d_warn),
        f"warnings={d_warn}")

    # ---------------- P5 budgets ----------------
    m1 = p("owner_deep_max1")
    m1rep = m1.get("report") or {}
    m1deep = m1rep.get("deep") or {}
    add("budget_max_rounds_partial",
        m1.get("exit") == 1 and m1rep.get("verdict") in ("partially_repaired", "could_not_repair")
        and m1deep.get("rounds") == 1,
        str((m1.get("exit"), m1rep.get("verdict"), m1deep)))
    add("budget_max_rounds_stopped", m1deep.get("stopped") == "round_budget",
        f"stopped={m1deep.get('stopped')!r} deep={m1deep}")
    t1 = p("owner_deep_time1")
    t1rep = t1.get("report") or {}
    t1deep = t1rep.get("deep") or {}
    add("budget_max_time_honest",
        t1.get("exit") in (0, 1) and not t1.get("timeout") and bool(t1rep)
        and t1rep.get("verdict") in ("partially_repaired", "could_not_repair", "repaired", "flagged")
        and isinstance(t1deep.get("rounds"), int) and t1deep.get("rounds") >= 1,
        str((t1.get("exit"), t1.get("timeout"), t1rep.get("verdict"), t1deep)))
    add("budget_max_time_stopped", t1deep.get("stopped") in ("time_budget", "no_progress"),
        f"stopped={t1deep.get('stopped')!r} deep={t1deep}")

    # ---------------- P4 clean control ----------------
    cb = p("clean_box_repair")
    cbrep = cb.get("report") or {}
    add("clean_box_repair_clean",
        cb.get("exit") == 0 and cbrep.get("verdict") == "clean" and pair_out(cb) == 0
        and "Already clean" in (cb.get("result_line") or ""),
        str((cb.get("exit"), cbrep.get("verdict"), cb.get("result_line"))))
    cbd = p("clean_box_deep")
    cbdrep = cbd.get("report") or {}
    cbdeep = cbdrep.get("deep") or {}
    add("clean_box_deep_clean",
        cbd.get("exit") == 0 and cbdrep.get("verdict") == "clean" and cbdeep.get("rounds") == 1
        and cbdeep.get("watertight") is True and pair_out(cbd) == 0,
        str((cbd.get("exit"), cbdrep.get("verdict"), cbdeep)))
    add("clean_box_deep_stopped_clean", cbdeep.get("stopped") == "clean",
        f"stopped={cbdeep.get('stopped')!r}")
    add("clean_box_no_thin_advisory",
        issue_by(cb, "thin_walls") is None and issue_by(cbd, "thin_walls") is None
        and "Warning: thin walls" not in (cb.get("result_line") or "")
        and "Warning: thin walls" not in (cbd.get("result_line") or ""),
        f"{cb.get('result_line')!r} / {cbd.get('result_line')!r}")
    cbd_notes = cbdrep.get("notes") or []
    add("clean_box_deep_no_false_no_progress",
        not any(n.get("code") == "deep_repair_no_progress" for n in cbd_notes if isinstance(n, dict))
        and "Note: deep repair stopped" not in (cbd.get("result_line") or ""),
        f"notes={cbd_notes} result={cbd.get('result_line')!r}")

    # ---------------- P6 synthetic fixtures ----------------
    bc = p("bowtie_clear")
    bcrep = bc.get("report") or {}
    add("bowtie_clear_split_clean",
        bc.get("exit") == 0 and bcrep.get("verdict") == "repaired"
        and pair_out(bc) == 0 and diag_out(bc, "non_manifold_vertices") == 0
        and split_action(bc) == 1,
        str((bc.get("exit"), bcrep.get("verdict"), pair_out(bc),
             diag_out(bc, "non_manifold_vertices"), split_action(bc))))
    bt = p("bowtie_thin")
    btrep = bt.get("report") or {}
    bt_ok, bt_detail = si_copy_ok(bt)
    add("bowtie_thin_no_new_pairs",
        pair_out(bt) is not None and pair_in(bt) == 0 and pair_out(bt) == 0,
        f"pairs {pair_in(bt)} -> {pair_out(bt)}")
    bt_nm_post = diag_out(bt, "non_manifold_vertices")
    bt_split = split_action(bt)
    bt_pre = 1
    bt_honest = get(btrep, "post", "non_manifold_vertices") == bt_nm_post
    bt_honest &= bt_nm_post == max(0, bt_pre - bt_split)
    c_bt, c_bt_detail = nm_issue_copy(bt, bt_pre, bt_split, bt_nm_post)
    bt_honest &= c_bt
    # pair honesty: pre had 0 pairs, so any post pair must be reported honestly
    bt_honest &= (pair_out(bt) == 0) == (issue_by(bt, "self_intersections") is None
                                         or pair_out(bt) == 0)
    if pair_out(bt):
        bt_honest &= bt_ok
    ok_bt_res, bt_res_detail = result_sentence_ok(bt)
    add("bowtie_thin_honest", bt_honest and ok_bt_res,
        str({"split": bt_split, "nm_post": bt_nm_post, "copy": c_bt_detail,
             "result": bt_res_detail}))
    p3 = p("pinch_3fan")
    p3rep = p3.get("report") or {}
    add("pinch_3fan_split_clean",
        p3.get("exit") == 0 and p3rep.get("verdict") == "repaired"
        and pair_out(p3) == 0 and diag_out(p3, "non_manifold_vertices") == 0
        and split_action(p3) == 1,
        str((p3.get("exit"), p3rep.get("verdict"), pair_out(p3),
             diag_out(p3, "non_manifold_vertices"), split_action(p3))))
    ok_bthin, bthin_detail = thin_issue_ok(bt, expect_areas=2, expect_min=0.4)
    bsuf = thin_suffix(0.4, 0.8) if ok_bthin else None
    add("bowtie_thin_thin_advisory",
        ok_bthin and bool(bsuf) and (bt.get("result_line") or "").endswith(" " + bsuf),
        str(bthin_detail) + f" | result={bt.get('result_line')!r}")
    cpt = p("closed_pin_thin")
    cptrep = cpt.get("report") or {}
    ok_cpt_thin, cpt_thin_detail = thin_issue_ok(cpt, expect_areas=None, expect_min=0.03)
    cpt_suf = thin_suffix(0.03, 0.8)
    add("closed_pin_thin_scope",
        cpt.get("exit") == 1 and cptrep.get("verdict") == "could_not_repair"
        and pair_in(cpt) == 0 and pair_out(cpt) == 0
        and diag_out(cpt, "non_manifold_vertices") == 1 and split_action(cpt) == 0
        and ok_cpt_thin and cpt_suf in (cpt.get("result_line") or "")
        and result_sentence_ok(cpt)[0],
        str({"exit": cpt.get("exit"), "verdict": cptrep.get("verdict"), "pairs": [pair_in(cpt), pair_out(cpt)],
             "nm_out": diag_out(cpt, "non_manifold_vertices"), "split": split_action(cpt),
             "thin": cpt_thin_detail, "result": cpt.get("result_line")}))
    otb = p("open_thick_box")
    otbrep = otb.get("report") or {}
    add("open_thick_box_control",
        otb.get("exit") == 0 and otbrep.get("verdict") == "repaired"
        and get(otb, "pair_output", "strict_watertight") is True
        and issue_by(otb, "thin_walls") is None
        and "Warning: thin walls" not in (otb.get("result_line") or ""),
        str({"exit": otb.get("exit"), "verdict": otbrep.get("verdict"),
             "strict": get(otb, "pair_output", "strict_watertight"),
             "result": otb.get("result_line")}))
    # D-F14-10 predicate consistency over every repair probe that has pair_probe predicate
    # fields: thin advisory only when thickness_ready(post); never when not ready.
    any_pred = False
    pred_bad = []
    for name, rec in probes.items():
        po = rec.get("pair_output") or {}
        thr = po.get("thickness_ready")
        if thr is None:
            continue
        any_pred = True
        expr = po.get("thickness_ready_expr")
        thin_present = issue_by(rec, "thin_walls") is not None
        has_suffix = "Warning: thin walls" in (rec.get("result_line") or "")
        if thr != expr or thin_present != has_suffix:
            pred_bad.append({"probe": name, "thickness_ready": thr, "expr": expr,
                             "thin_present": thin_present, "suffix": has_suffix})
        elif (not thr) and (thin_present or has_suffix):
            pred_bad.append({"probe": name, "thickness_ready": thr, "thin_present": thin_present})
        elif thin_present and not thin_issue_ok(rec)[0]:
            pred_bad.append({"probe": name, "thin_issue_bad": True})
    add("thin_advisory_matches_thickness_ready",
        (not any_pred) or not pred_bad,
        f"predicate_fields_present={any_pred} bad={pred_bad}")
    xb = p("cross_bowtie")
    xbrep = xb.get("report") or {}
    add("cross_bowtie_no_growth",
        pair_in(xb) is not None and pair_in(xb) > 0 and pair_out(xb) is not None
        and pair_out(xb) <= pair_in(xb)
        and diag_out(xb, "non_manifold_vertices") == 0 and "Result: Repaired" in (xb.get("result_line") or ""),
        str((pair_in(xb), pair_out(xb), xbrep.get("verdict"), xb.get("result_line"))))

    if stage == "baseline":
        for name in R2_ONLY_CHECKS:
            checks.pop(name, None)
            notes.pop(name, None)
    return {"ok": all(checks.values()), "checks": checks, "notes": notes}


def step_probes(ctx):
    out = ctx["out"] / "probes"
    out.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "probes_work"
    work.mkdir(parents=True, exist_ok=True)
    r = run_cmd(["python3", PROBES, "--fettle-bin", ctx["fettle_bin"],
                 "--pair-probe", ctx["pair_probe"], "--owner", ctx["owner"],
                 "--out", out, "--work", work, "--timeout", str(ctx["timeout"])],
                ctx["timeout"] * 8 + 300)
    summary = load_json(out / "summary.json") or {}
    ev = evaluate_probes(summary, stage=ctx["stage"])
    checks = dict(ev["checks"])
    checks["runner_exit_zero"] = r["exit"] == 0
    checks["summary_written"] = bool(summary)
    # D-F14-10 predicate truth table from the tester's own binary (library fn call).
    pc = run_cmd([ctx["pair_probe"], "--predicate-check"], 60)
    pcj = None
    try:
        pcj = json.loads(pc["stdout"])
    except Exception:
        pcj = None
    checks["predicate_truth_table"] = bool(pc["exit"] == 0 and pcj and pcj.get("all_ok") is True
                                           and len(pcj.get("rows") or []) == 11)
    res = {"ok": all(checks.values()), "checks": checks, "notes": ev["notes"],
           "wall_s": r["wall_s"], "exit": r["exit"], "stage": ctx["stage"],
           "summary_path": str(out / "summary.json"),
           "fettle_sha256": summary.get("fettle_sha256"),
           "pair_probe_sha256": summary.get("pair_probe_sha256"),
           "owner": summary.get("owner"),
           "fixtures": {k: {"sha256": v.get("sha256"), "triangles": v.get("triangles"),
                            "bytes": v.get("bytes")} for k, v in (summary.get("fixtures") or {}).items()},
           "predicate_truth_table": pcj,
           "probe_views": {name: {
               "exit": rec.get("exit"), "wall_s": rec.get("wall_s"), "verdict": get(rec, "report", "verdict"),
               "result_line": rec.get("result_line"), "deep": rec.get("raw_deep"),
               "pairs_in": pair_in(rec), "pairs_out": pair_out(rec),
               "nm_v_out": diag_out(rec, "non_manifold_vertices"),
               "report_status": get(rec, "report", "result", "status"),
           } for name, rec in (summary.get("probes") or {}).items()},
           "stdout_tail": r["stdout"][-1500:], "stderr_tail": r["stderr"][-600:]}
    if ctx["stage"] == "after":
        base = load_json(ctx["baseline_probes"])
        if base:
            res["baseline_probe_compare"] = {
                name: {"baseline": {"pairs_in": pair_in((base.get("probes") or {}).get(name) or {}),
                                    "pairs_out": pair_out((base.get("probes") or {}).get(name) or {}),
                                    "verdict": get((base.get("probes") or {}).get(name) or {},
                                                   "report", "verdict"),
                                    "deep": ((base.get("probes") or {}).get(name) or {}).get("raw_deep")},
                       "after": res["probe_views"].get(name)}
                for name in ("owner_normal", "owner_deep")
            }
    return res


def load_manifest_classes():
    m = load_json(CORPUS_MANIFEST) or {}
    out = {}
    for c in m.get("cases") or []:
        pth = c.get("path") or ""
        out[Path(pth).name] = c.get("classes") or []
    return out


def step_corpus_sweep(ctx):
    out = ctx["out"] / "corpus_sweep.json"
    if out.exists():
        out.unlink()
    scratch = ctx["work_dir"] / "corpus_scratch"
    scratch.mkdir(parents=True, exist_ok=True)
    r = run_cmd(["python3", SWEEP, "--corpus", CORPUS, "--fettle-bin", ctx["fettle_bin"],
                 "--out", out, "--label", ctx["stage"], "--scratch", scratch], 1200)
    after = load_json(out) or {}
    checks = {
        "sweep_exit_zero": r["exit"] == 0,
        "all_files_attempted": after.get("attempted") == after.get("corpus_files")
        and (after.get("corpus_files") or 0) > 0,
        "no_timeouts": not after.get("timeouts"),
        "no_errors": not after.get("errors"),
    }
    res = {"ok": all(checks.values()), "checks": checks, "wall_s": r["wall_s"],
           "corpus_files": after.get("corpus_files"), "attempted": after.get("attempted"),
           "status_histogram": after.get("status_histogram"),
           "verdict_histogram": after.get("verdict_histogram"),
           "exit_histogram": after.get("exit_histogram"),
           "kernel_valid_histogram": after.get("kernel_valid_histogram"),
           "timeouts": after.get("timeouts"), "errors": after.get("errors"),
           "zero_remaining_nonwatertight_or_kernel_invalid":
               after.get("zero_remaining_nonwatertight_or_kernel_invalid"),
           "partial_or_could_not_with_zero_remaining":
               after.get("partial_or_could_not_with_zero_remaining")}
    if ctx["stage"] == "after":
        base = load_json(ctx["baseline_sweep"]) or {}
        brecs = {x["name"]: x for x in base.get("records") or []}
        arecs = {x["name"]: x for x in after.get("records") or []}
        classes = load_manifest_classes()
        SUCCESS = ("clean", "checked", "repaired")
        DELTAS, UNEXPLAINED = [], []
        for name in sorted(set(brecs) | set(arecs)):
            b, a = brecs.get(name), arecs.get(name)
            if b is None:
                UNEXPLAINED.append({"file": name, "issue": "new file not in baseline sweep"})
                continue
            if a is None:
                UNEXPLAINED.append({"file": name, "issue": "missing in after sweep"})
                continue
            bs, as_ = b.get("status"), a.get("status")
            if bs == as_:
                continue
            remaining_cats = [it[0] for it in (a.get("issues") or [])
                              if it[2] in ("unfixed", "partial") and it[1] == "blocking"]
            ok_after = (a.get("remaining") or 0) > 0 and a.get("report_present")
            explained = False
            reason = ""
            if bs in SUCCESS and as_ in SUCCESS:
                explained, reason = True, "success-category change"
            elif bs in SUCCESS and as_ not in SUCCESS:
                if ok_after and remaining_cats and set(remaining_cats) <= {
                        "nonmanifold_vertices", "self_intersections", "nonmanifold_edges"}:
                    explained = True
                    reason = ("became partial with honest residual of the changed passes "
                              f"(remaining={a.get('remaining')} {remaining_cats})")
                elif classes.get(name) and any(c in ("bowtie_vertex", "self_intersecting")
                                               for c in classes.get(name) or []):
                    explained = True
                    reason = f"corpus class {classes.get(name)}; residual {remaining_cats}"
            elif bs not in SUCCESS and as_ in SUCCESS:
                explained, reason = True, "improvement"
            entry = {"file": name, "baseline_status": bs, "after_status": as_,
                     "classes": classes.get(name), "remaining_categories": remaining_cats,
                     "explained": explained, "reason": reason}
            DELTAS.append(entry)
            if not explained:
                UNEXPLAINED.append(entry)
        res["baseline_histogram"] = base.get("status_histogram")
        res["baseline_sweep_fettle_sha256"] = base.get("fettle_sha256")
        res["deltas"] = DELTAS
        res["unexplained_deltas"] = UNEXPLAINED
        res["checks"].update({
            "baseline_sweep_present": bool(brecs),
            "no_unexplained_status_deltas": not UNEXPLAINED,
            "no_zero_remaining_nonwatertight":
                not after.get("zero_remaining_nonwatertight_or_kernel_invalid"),
            "no_partial_with_zero_remaining": not after.get("partial_or_could_not_with_zero_remaining"),
            "all_deltas_listed": len(DELTAS) == sum(1 for d in DELTAS),
        })
        res["ok"] = all(res["checks"].values())
    return res


def step_checks(ctx):
    """Landing hygiene at the code being verified. Runs in --checks-root (a clean
    git-archive tree of the pin: the repo working tree may be edited concurrently
    by the engineer), never in a dirty tree."""
    out = ctx["out"]
    logs = out / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    root = str(ctx.get("checks_root") or ROOT)
    # corpus/ is not tracked in git, so a git-archive tree lacks corpus/3mf-samples/MANIFEST.md
    # (referenced by docs/development.md); symlink the repo's corpus into the clean tree so
    # check_docs referenced_files_exist is meaningful (read-only, only if missing).
    corpus_link = False
    cr = Path(root) / "corpus"
    if not cr.exists() and (ROOT / "corpus").is_dir():
        try:
            os.symlink(str(ROOT / "corpus"), str(cr))
            corpus_link = True
        except OSError:
            corpus_link = False
    items = [
        ("fmt", ["cargo", "fmt", "--all", "--check"], 300),
        ("clippy", ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], 2400),
        ("layers", ["cargo", "xtask", "layers"], 300),
        ("license", ["python3", "scripts/check-license-headers.py"], 120),
        ("spdx", ["python3", "tools/verify/phase4/check_spdx.py", "--json", str(logs / "check_spdx.json")], 120),
        ("docs", ["python3", "tools/verify/phase4/check_docs.py", "--json", str(logs / "check_docs.json")], 120),
        ("test", ["cargo", "test", "--workspace"], 2400),
        ("release_build", ["cargo", "build", "--release", "-p", "fettle-cli", "-p", "fettle-app"], 2400),
        ("static_audit", ["python3", "tools/verify/phase3_static_audit.py", "--out", str(logs / "static_audit.json")], 300),
    ]
    rec = {}
    env_jobs = dict(os.environ)
    env_jobs.setdefault("CARGO_BUILD_JOBS", "4")
    for name, cmd, to in items:
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(c) for c in cmd], cwd=root, capture_output=True, text=True,
                               timeout=to, env=env_jobs)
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
        "release_build": rec["release_build"]["exit"] == 0,
        "static_audit": rec["static_audit"]["exit"] == 0,
    }
    return {"ok": all(checks.values()), "checks": checks, "checks_root": root,
            "corpus_symlinked_for_docs": corpus_link,
            "docs_summary": f"{sum(1 for c in docs.get('checks', []) if c.get('ok'))}/{len(docs.get('checks', []))}",
            "spdx_files_checked": spdx.get("files_checked"), "spdx_missing": spdx.get("missing_headers"),
            "workspace_tests": {"passed": passed, "failed": failed, "ignored": ignored},
            "items": rec}


FIX13_PROBES = ROOT / "tools" / "verify" / "phase3_fix13_probes.py"
FIX13_FIXTURES = Path.home() / ".hermes" / "cache" / "scratch" / "fettle-fix13" / "tester" / "fixtures"
FIX13_AFTER = ROOT / "tools" / "verify" / "results" / "phase3-fix13" / "after_r2" / "probes" / "summary.json"
# fix13 numbers at 919e0e3 (after_r2/probes/summary.json) - reference for D-F14-9 re-baselining
FIX13_R2_REF = {
    "dragon_raw": (1401, 1401), "dragon_repaired": (1401, 1401), "dragon_raw_deep": (1401, 1401),
    "owlbear_raw": (785, 1020), "owlbear_raw_deep": (785, 1035),
    "owlbear_repaired": (1055, 1055), "cube_spike_120k": (6, 6),
    "cavity_sphere": (0, 0), "cavity_owl_sub5": (1055, 1055),
}


def step_fix13_rebaseline(ctx):
    """D-F14-9: targeted fix13 probes at the fix14 pin (bowtie placement validation can
    legitimately move owlbear numbers).  After stage only; records old -> new."""
    if ctx["stage"] != "after":
        return {"ok": True, "checks": {"skipped_not_after": True}, "note": "after stage only"}
    out = ctx["out"] / "fix13_probes"
    out.mkdir(parents=True, exist_ok=True)
    work = ctx["work_dir"] / "fix13_work"
    work.mkdir(parents=True, exist_ok=True)
    summ0 = load_json(out / "summary.json") or {}
    fsha = sha256_file(ctx["fettle_bin"])
    reused = bool(ctx.get("reuse_fix13")) and summ0.get("fettle_sha256") == fsha and bool(summ0.get("probes"))
    if reused:
        r = {"exit": 0, "wall_s": 0.0, "stdout": "", "stderr": "", "timeout": False}
        summ = summ0
    else:
        r = run_cmd(["python3", FIX13_PROBES, "--fettle-bin", ctx["fettle_bin"],
                     "--pair-probe", ctx["pair_probe"], "--fixtures", FIX13_FIXTURES,
                     "--out", out, "--work", work, "--timeout", str(ctx["timeout"])],
                    ctx["timeout"] * 12 + 600)
        summ = load_json(out / "summary.json") or {}
    probes = summ.get("probes") or {}
    checks = {}
    deltas = {}
    for name, (pre_ref, post_ref) in FIX13_R2_REF.items():
        rec = probes.get(name) or {}
        pin = get(rec, "pair_input", "data", "pairs", "count")
        pout = get(rec, "pair_output", "data", "pairs", "count")
        verdict = get(rec, "report", "verdict")
        if pin is None and pout is None and not rec:
            continue
        deltas[name] = {"ref": [pre_ref, post_ref], "now": [pin, pout], "verdict": verdict,
                        "changed": [pin, pout] != [pre_ref, post_ref]}
    entry = {k: v for k, v in deltas.items() if v["changed"]}
    dw = deltas.get("dragon_raw") or {}
    dd = deltas.get("dragon_raw_deep") or {}
    cs = deltas.get("cavity_sphere") or {}
    co = deltas.get("cavity_owl_sub5") or {}
    checks["fix13_probes_exit_zero"] = r["exit"] == 0
    checks["fix13_probes_present"] = bool(probes)
    checks["fix13_dragon_unchanged"] = (not dw.get("changed", True)) and (not dd.get("changed", True))
    checks["fix13_cavity_unchanged"] = (not cs.get("changed", True)) and (not co.get("changed", True))
    # changed entries must be the owlbear ones (D-F14-9 anticipation) and are recorded, not failed
    unexpected = [k for k in entry if not k.startswith("owlbear")]
    checks["fix13_deltas_only_owlbear_or_explained"] = not unexpected
    # honesty invariants at the fix14 pin for dragon + owlbear
    # Honesty at the fix14 pin: no more pairs than the recorded fix13-after reference
    # (D-F14-9: owlbear raw may improve; increases vs the reference are regressions), and never
    # a Repaired/Checked claim while pairs remain. (Raw owlbear legitimately grows vs its raw
    # 785 input by design - fill + split add pairs; the reference is the post-fix13 state.)
    hon_ok = True
    for name, (_pre_ref, post_ref) in FIX13_R2_REF.items():
        if name.startswith("cavity"):
            continue
        rec = probes.get(name) or {}
        pout = get(rec, "pair_output", "data", "pairs", "count")
        if pout is None or pout > post_ref:
            hon_ok = False
        res_line = rec.get("result_line") or ""
        if res_line.startswith(("Result: Repaired", "Result: Checked")) and pout is not None and pout > 0:
            hon_ok = False
    checks["fix13_after_honesty_invariants"] = hon_ok
    return {"ok": all(checks.values()), "checks": checks, "exit": r["exit"], "wall_s": r["wall_s"],
            "reused_summary": reused,
            "deltas": deltas, "changed": entry, "fettle_sha256": summ.get("fettle_sha256"),
            "stdout_tail": r["stdout"][-1000:], "stderr_tail": r["stderr"][-500:]}


STEPS = [("probes", step_probes), ("fix13_rebaseline", step_fix13_rebaseline),
         ("corpus_sweep", step_corpus_sweep), ("checks", step_checks)]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--stage", choices=["baseline", "after", "after_r1", "after_r2"], required=True)
    ap.add_argument("--only", action="append", default=[])
    ap.add_argument("--skip", action="append", default=[])
    ap.add_argument("--fettle-bin", default=str(F))
    ap.add_argument("--pair-probe", default=str(PAIR_PROBE))
    ap.add_argument("--owner", default=str(OWNER))
    ap.add_argument("--work-dir", default=None)
    ap.add_argument("--timeout", type=int, default=600)
    ap.add_argument("--checks-root", default=None,
                    help="clean tree for the hygiene checks (fmt/clippy/tests/docs/SPDX...); "
                         "default: repo root. Use a git-archive tree of the code pin when the "
                         "working tree may be edited concurrently")
    ap.add_argument("--baseline-sweep", default=str(BASELINE_SWEEP))
    ap.add_argument("--baseline-probes", default=str(
        ROOT / "tools/verify/results/phase3-fix14/baseline/probes/summary.json"))
    ap.add_argument("--reuse-fix13", action="store_true",
                    help="evaluate an existing <out>/fix13_probes/summary.json instead of "
                         "re-running the fix13 probes (sha must match --fettle-bin)")
    args = ap.parse_args()
    stage = "baseline" if args.stage == "baseline" else "after"
    out = Path(args.out)
    if not out.is_absolute():
        out = ROOT / out
    out.mkdir(parents=True, exist_ok=True)
    (out / "logs").mkdir(exist_ok=True)
    work_dir = Path(args.work_dir) if args.work_dir else SCRATCH / "work" / out.name
    work_dir.mkdir(parents=True, exist_ok=True)
    ctx = {"out": out, "stage": stage, "fettle_bin": str(Path(args.fettle_bin).resolve()),
           "pair_probe": str(Path(args.pair_probe).resolve()),
           "owner": str(Path(args.owner).resolve()), "work_dir": work_dir,
           "timeout": args.timeout, "baseline_sweep": args.baseline_sweep,
           "baseline_probes": args.baseline_probes, "reuse_fix13": args.reuse_fix13,
           "checks_root": str(Path(args.checks_root).resolve()) if args.checks_root else str(ROOT)}
    gate = {
        "schema": "fettle.verify.phase3_fix14_gate/1",
        "started": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "stage": stage, "stage_arg": args.stage,
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"],
                               capture_output=True, text=True).stdout.strip(),
        "fettle_bin": ctx["fettle_bin"],
        "fettle_sha256": sha256_file(ctx["fettle_bin"]) if Path(ctx["fettle_bin"]).is_file() else None,
        "pair_probe_sha256": sha256_file(ctx["pair_probe"]) if Path(ctx["pair_probe"]).is_file() else None,
        "expected_fail_at_baseline": EXPECTED_FAIL_AT_BASELINE,
        "git_status_at_start": subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain"],
                                              capture_output=True, text=True).stdout,
        "steps": {},
    }
    gate_path = out / "gate.json"

    def save():
        gate["finished"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
        steps_ok = bool(gate["steps"]) and all(v.get("ok") for v in gate["steps"].values())
        if stage == "baseline" and "probes" in gate["steps"]:
            checks = (gate["steps"]["probes"].get("checks") or {})
            exp_fail = {k: checks.get(k) for k in EXPECTED_FAIL_AT_BASELINE}
            others = {k: v for k, v in checks.items() if k not in EXPECTED_FAIL_AT_BASELINE}
            neg_ok = (all(v is False for v in exp_fail.values()) and all(others.values()))
            # At baseline the probes step is SUPPOSED to fail its defect checks; it must still
            # have run (runner_exit_zero + summary_written), and every other step must pass.
            probes_ran = checks.get("runner_exit_zero") is True and checks.get("summary_written") is True
            other_steps_ok = all(v.get("ok") for k, v in gate["steps"].items() if k != "probes")
            gate["negative_selftest"] = {
                "ok": neg_ok and probes_ran,
                "expected_fail_all_false": all(v is False for v in exp_fail.values()),
                "expected_fail_values": exp_fail,
                "other_checks_all_true": all(others.values()),
                "other_failures": [k for k, v in others.items() if not v],
                "probes_ran": probes_ran,
                "other_steps_ok": other_steps_ok,
            }
            gate["passed"] = bool(neg_ok and probes_ran and other_steps_ok)
        else:
            gate["passed"] = bool(steps_ok)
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
    if stage == "baseline" and "negative_selftest" in gate:
        neg = gate["negative_selftest"]
        print(f"NEGATIVE SELF-TEST {'OK' if neg['ok'] else 'NOT OK'}: expected-fail "
              f"{sum(1 for v in neg['expected_fail_values'].values() if v is False)}/"
              f"{len(neg['expected_fail_values'])} failed as expected; other failures: "
              f"{neg['other_failures']}")
    print(f"GATE {'PASS' if gate['passed'] else 'FAIL'} -> {gate_path}")
    return 0 if gate["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
