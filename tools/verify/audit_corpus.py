#!/usr/bin/env python3
"""Audit a Fettle repair corpus directory against the Phase 0 requirements.

Checks (when the corpus exists):
  * file counts: generated defect cases >= 300, coverage of every defect class
    named in PLAN.md, counts per class;
  * manifest presence/completeness (structured manifest.json preferred; a
    free-text MANIFEST.md is noted but cannot be structurally verified);
  * clean controls are watertight BEFORE repair (using check_mesh.py);
  * each injected defect is actually present pre-repair, via a topology /
    geometry signature per class (some classes are reported UNVERIFIABLE);
  * optional deterministic-generation digest / SHA256SUMS verification.

Degrades gracefully: if the corpus directory does not exist or holds no meshes,
prints "Nothing to audit yet" and exits 0.

Usage: audit_corpus.py [--corpus DIR] [--manifest FILE] [--json]
                       [--max-bytes N] [--digest-only] [--write-digest PATH]
Exit codes: 0 = audit passed or nothing to audit, 1 = failures found.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_mesh  # noqa: E402  (own tool, shared with selftest)

# Canonical defect classes from PLAN.md Phase 0 deliverables.
# Order matters: more specific keywords first.
CANONICAL_CLASSES = [
    ("bowtie_vertices", ["bowtie", "bow_tie"]),
    ("near_zero_scale", ["near_zero", "nearzero", "tiny_scale", "zero_scale", "micro"]),
    ("nonuniform_scale", ["non_uniform", "nonuniform", "scale_1000", "scale_0_001",
                          "anisotropic", "scale"]),
    ("deleted_faces", ["deleted_face", "missing_face", "open_boundar", "hole",
                       "deleted", "boundary"]),
    ("duplicate_shells", ["duplicate", "overlap", "double_shell"]),
    ("flipped_normals", ["flipped", "flip_normal", "normal_flip"]),
    ("wrong_winding", ["winding"]),
    ("self_intersecting", ["self_inter", "selfinter", "intersect"]),
    ("degenerate_triangles", ["degenerate", "zero_area", "collinear"]),
    ("non_manifold_edges", ["non_manifold", "nonmanifold", "nm_edge"]),
    ("disconnected_components", ["disconnected", "component"]),
    ("stray_points", ["stray", "orphan", "loose_point"]),
    ("ascii_precision", ["ascii", "precision"]),
    ("multi_model_pairs", ["pair", "multi_model"]),
]
CLEAN_WORDS = ("control", "clean")


def norm(text):
    return "".join(c if c.isalnum() else "_" for c in str(text).lower())


def classify(text):
    t = norm(text)
    for canon, keywords in CANONICAL_CLASSES:
        if any(k in t for k in keywords):
            return canon
    return None


def is_control_text(text):
    t = norm(text)
    return any(w in t for w in CLEAN_WORDS)


# class -> (predicate(stats) -> bool, human description) or None if not
# independently decidable from geometry alone.
SIGNATURES = {
    "deleted_faces": (lambda s: s["boundary_edges"] > 0, "boundary_edges > 0"),
    "duplicate_shells": (
        lambda s: s["connected_components"] > 1 or s["non_manifold_edges"] > 0,
        "connected_components > 1 or non_manifold_edges > 0",
    ),
    "flipped_normals": (
        lambda s: (s["orientation_inconsistent_edges"] > 0 or s["inverted"]
                   or (s["signed_volume"] is not None and s["signed_volume"] < 0)),
        "orientation_inconsistent_edges > 0 or inverted/negative volume",
    ),
    "degenerate_triangles": (lambda s: s["degenerate_triangles"] > 0,
                             "degenerate_triangles > 0"),
    "non_manifold_edges": (lambda s: s["non_manifold_edges"] > 0,
                           "non_manifold_edges > 0"),
    "bowtie_vertices": (lambda s: s["non_manifold_vertices"] > 0,
                        "non_manifold_vertices > 0"),
    "wrong_winding": (
        lambda s: (s["orientation_inconsistent_edges"] > 0 or s["inverted"]
                   or (s["signed_volume"] is not None and s["signed_volume"] < 0)),
        "orientation_inconsistent_edges > 0 or inverted/negative volume",
    ),
    "disconnected_components": (lambda s: s["connected_components"] > 1,
                                "connected_components > 1"),
    "near_zero_scale": (lambda s: s["bbox_diag"] < 1e-3,
                        "heuristic: bbox_diag < 1e-3"),
    "ascii_precision": (
        lambda s: s["format"] == "ascii_stl" and
        (s["boundary_edges"] > 0 or s["degenerate_triangles"] > 0),
        "heuristic: ascii_stl with boundary_edges or degenerate_triangles > 0",
    ),
    # Not decidable by topology/geometry alone with this tool:
    "self_intersecting": None,
    "nonuniform_scale": None,
    "stray_points": None,
    "multi_model_pairs": None,
}


def load_manifest(path):
    """Returns dict rel_path -> attrs, or None if not a structured manifest."""
    try:
        data = json.loads(path.read_text())
    except Exception:
        return None
    if isinstance(data, dict):
        for key in ("files", "entries", "models", "items", "generated"):
            if isinstance(data.get(key), list):
                data = data[key]
                break
        else:
            # allow {path: attrs} mapping
            out = {}
            for k, v in data.items():
                if isinstance(v, dict):
                    out[str(k)] = v
            return out if out else None
    if isinstance(data, list):
        out = {}
        for e in data:
            if not isinstance(e, dict):
                continue
            p = e.get("path") or e.get("file") or e.get("filename") or e.get("name")
            if p:
                out[str(p)] = e
            # expand pair entries with "files": [..]
            for sub in e.get("files", []) if isinstance(e.get("files"), list) else []:
                if isinstance(sub, str):
                    out[sub] = e
        return out
    return None


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def tree_digest(base: Path, files):
    h = hashlib.sha256()
    for p in sorted(files):
        rel = p.relative_to(base).as_posix()
        h.update(f"{rel}:{file_sha256(p)}\n".encode())
    return h.hexdigest()


def parse_manifest_class(entry):
    if not entry:
        return None
    raw = (entry.get("class") or entry.get("defect") or entry.get("defect_class")
           or entry.get("category") or entry.get("type"))
    return classify(raw) if raw else None


def audit(corpus: Path, manifest_arg=None, max_bytes=25_000_000, parse_all=True):
    report = {
        "status": "nothing_to_audit",
        "corpus": str(corpus),
        "failures": [],
        "warnings": [],
        "unverifiable": [],
        "files_total": 0,
        "counts_by_dir": {},
        "counts_by_class": {},
        "controls": {"checked": 0, "watertight": 0},
        "defect_checks": {"checked": 0, "present": 0, "absent": 0, "unverifiable": 0},
        "manifest": None,
        "digest": None,
    }

    if not corpus.exists():
        report["message"] = f"Nothing to audit yet: corpus directory not found at {corpus}"
        return report

    all_files = sorted(
        p for p in corpus.rglob("*")
        if p.is_file() and p.suffix.lower() in (".stl", ".obj")
    )
    if not all_files:
        report["message"] = f"Nothing to audit yet: no .stl/.obj files under {corpus}"
        return report
    report["status"] = "audited"
    report["files_total"] = len(all_files)

    rel_to_path = {p.relative_to(corpus).as_posix(): p for p in all_files}
    by_dir = {}
    for rel in rel_to_path:
        top = rel.split("/")[0] if "/" in rel else "(root)"
        by_dir[top] = by_dir.get(top, 0) + 1
    report["counts_by_dir"] = by_dir

    # ---- manifest
    manifest_candidates = [manifest_arg] if manifest_arg else [
        corpus / "manifest.json", corpus / "MANIFEST.json",
        corpus / "generated" / "manifest.json",
    ]
    manifest_path = next((Path(c) for c in manifest_candidates if c and Path(c).is_file()), None)
    md_manifest = corpus / "MANIFEST.md"
    entries = {}
    if manifest_path:
        entries = load_manifest(manifest_path) or {}
        report["manifest"] = {
            "path": str(manifest_path), "format": "json", "entries": len(entries),
        }
        if not entries:
            report["failures"].append(f"manifest at {manifest_path} could not be parsed into entries")
    elif md_manifest.is_file():
        report["manifest"] = {"path": str(md_manifest), "format": "markdown-only", "entries": None}
        report["warnings"].append(
            "only free-text MANIFEST.md present; structured manifest.json recommended "
            "for automated completeness/ground-truth checks"
        )
    else:
        report["manifest"] = None
        report["failures"].append("no manifest found (expected corpus/manifest.json or corpus/MANIFEST.md)")

    # Map manifest entries to disk files (exact rel path, else basename match).
    entry_by_rel = {}
    by_basename = {}
    for key, attrs in entries.items():
        k = key.replace("\\", "/").lstrip("./")
        if k.startswith("corpus/"):
            k = k[len("corpus/"):]
        entry_by_rel[k] = attrs
        by_basename.setdefault(Path(k).name, attrs)

    def get_entry(rel):
        return entry_by_rel.get(rel) or by_basename.get(Path(rel).name)

    if entries:
        missing = sorted(k for k in entry_by_rel if k not in rel_to_path
                         and Path(k).name not in {Path(r).name for r in rel_to_path})
        unlisted = sorted(rel for rel in rel_to_path if get_entry(rel) is None)
        for k in missing:
            report["failures"].append(f"manifest lists missing file: {k}")
        for rel in unlisted:
            report["failures"].append(f"file on disk not listed in manifest: {rel}")
        report["manifest"]["missing_files"] = len(missing)
        report["manifest"]["unlisted_files"] = len(unlisted)

    # ---- per-file classification
    file_class = {}
    controls = []
    defects = []
    for rel, path in rel_to_path.items():
        entry = get_entry(rel)
        cls = parse_manifest_class(entry)
        if cls is None:
            cls = classify(rel)
        control = is_control_text(rel)
        if entry and any(k in entry for k in ("control", "clean")):
            control = bool(entry.get("control") or entry.get("clean"))
        if control:
            controls.append(rel)
            file_class[rel] = "control"
        else:
            if cls is None:
                cls = "other"
            file_class[rel] = cls
            if "/" in rel and rel.split("/")[0] in ("perf", "perf_corpus"):
                continue
            if cls not in ("other",):
                defects.append(rel)

    counts_by_class = {}
    for rel in rel_to_path:
        c = file_class[rel]
        counts_by_class[c] = counts_by_class.get(c, 0) + 1
    report["counts_by_class"] = counts_by_class

    # generated count: prefer corpus/generated/, else all defect-classified files
    gen_files = [r for r in rel_to_path if r.startswith("generated/")]
    if gen_files:
        gen_defects = [r for r in gen_files if file_class[r] != "control"]
        if len(gen_defects) < 300:
            report["failures"].append(
                f"generated defect cases = {len(gen_defects)}, PLAN requires 300+")
        report["generated_defect_count"] = len(gen_defects)
    else:
        if len(defects) < 300:
            report["failures"].append(
                f"no generated/ dir and only {len(defects)} defect-classified files "
                "(PLAN requires 300+ generated defect cases)")
        report["warnings"].append("no corpus/generated/ directory; class inferred from filenames")

    # coverage of every PLAIN defect class
    missing_classes = [c for c, _ in CANONICAL_CLASSES
                       if counts_by_class.get(c, 0) == 0]
    report["missing_classes"] = missing_classes
    if missing_classes:
        report["failures"].append(
            "missing defect classes: " + ", ".join(missing_classes))

    # ---- controls must be watertight pre-repair
    for rel in controls:
        path = rel_to_path[rel]
        report["controls"]["checked"] += 1
        stats = check_mesh.check_file(path)
        if stats["watertight"] and not stats["parse_errors"]:
            report["controls"]["watertight"] += 1
        else:
            report["failures"].append(
                f"control not watertight pre-repair: {rel} "
                f"(boundary={stats['boundary_edges']}, nm_edges={stats['non_manifold_edges']}, "
                f"degenerate={stats['degenerate_triangles']}, parse_errors={stats['parse_errors']})"
            )

    # ---- each injected defect present pre-repair
    for rel in defects:
        path = rel_to_path[rel]
        entry = get_entry(rel)
        cls = file_class[rel]
        report["defect_checks"]["checked"] += 1
        base = Path(rel).name

        if path.stat().st_size > max_bytes:
            report["warnings"].append(f"skipped signature check, file too large: {rel}")
            report["defect_checks"]["checked"] -= 1
            continue
        if not parse_all:
            continue
        stats = check_mesh.check_file(path)

        if stats["parse_errors"]:
            expect_parse_err = bool(entry and (entry.get("expect_parse_error")
                                               or entry.get("parse_error")))
            if expect_parse_err:
                report["defect_checks"]["present"] += 1
                continue
            report["defect_checks"]["absent"] += 1
            report["failures"].append(
                f"{base} [{cls}]: parse errors: {stats['parse_errors'][0]}")
            continue

        if entry and isinstance(entry.get("expect"), dict):
            ok = True
            for field, exp in entry["expect"].items():
                got = stats.get(field)
                if isinstance(exp, dict) and "approx" in exp:
                    ok = (isinstance(got, (int, float)) and
                          abs(got - exp["approx"]) <= exp.get("rel", 1e-3) * abs(exp["approx"]))
                else:
                    ok = got == exp
                if not ok:
                    report["failures"].append(
                        f"{base} [{cls}]: manifest expect {field}={got!r} != {exp!r}")
                    break
            if not ok:
                report["defect_checks"]["absent"] += 1
                continue

        sig = SIGNATURES.get(cls)
        if sig is None:
            report["defect_checks"]["unverifiable"] += 1
            report["unverifiable"].append({"file": rel, "class": cls,
                                           "reason": "no independent geometric signature"})
            continue
        pred, desc = sig
        if pred(stats):
            report["defect_checks"]["present"] += 1
        else:
            report["defect_checks"]["absent"] += 1
            report["failures"].append(
                f"{base} [{cls}]: injected defect not detected pre-repair; "
                f"expected {desc}; got boundary={stats['boundary_edges']} "
                f"nm_edges={stats['non_manifold_edges']} "
                f"nm_verts={stats['non_manifold_vertices']} "
                f"orient_bad={stats['orientation_inconsistent_edges']} "
                f"degenerate={stats['degenerate_triangles']} "
                f"components={stats['connected_components']} "
                f"volume={stats['signed_volume']} diag={stats['bbox_diag']:.3g} "
                f"format={stats['format']}"
            )

    # ---- provenance for real corpus files
    real_files = [r for r in rel_to_path if r.startswith("real")]
    if real_files and entries:
        missing_prov = []
        for rel in real_files:
            e = get_entry(rel)
            has_source = e and any(e.get(k) for k in ("source", "url", "origin", "thingi10k_id", "thingiverse_id"))
            has_license = e and any(e.get(k) for k in ("license", "licence"))
            if not (has_source and has_license):
                missing_prov.append(rel)
        if missing_prov:
            report["failures"].append(
                f"{len(missing_prov)} real corpus files lack source/license provenance in manifest")
            report["provenance_missing"] = missing_prov[:10]

    # ---- determinism digest (+ optional SHA256SUMS verification)
    gen_dir = corpus / "generated"
    digest_base = gen_dir if gen_dir.is_dir() else corpus
    digest_files = [p for p in digest_base.rglob("*")
                    if p.is_file() and p.suffix.lower() in (".stl", ".obj")]
    if digest_files:
        report["digest"] = tree_digest(digest_base, digest_files)
        report["digest_base"] = str(digest_base)
        checksum_file = None
        for cand in (gen_dir / "SHA256SUMS", corpus / "SHA256SUMS",
                     corpus / "GENERATED_SHA256", gen_dir / "GENERATED_SHA256"):
            if cand.is_file():
                checksum_file = cand
                break
        if checksum_file:
            text = checksum_file.read_text().strip()
            tokens = text.split()
            if len(tokens) >= 2 and not text.startswith("//"):
                # sha256sum-style listing
                bad = 0
                for line in text.splitlines():
                    parts = line.split(None, 1)
                    if len(parts) != 2:
                        continue
                    want, name = parts[0], parts[1].lstrip("*").strip()
                    target = (checksum_file.parent / name) if not Path(name).is_absolute() else Path(name)
                    if not target.is_file() or file_sha256(target) != want:
                        bad += 1
                if bad:
                    report["failures"].append(f"{bad} entries in {checksum_file.name} do not match")
            elif len(tokens) >= 1 and tokens[0] == report["digest"]:
                report["checksum_file_match"] = True
            else:
                report["failures"].append(f"stored digest in {checksum_file.name} does not match")

    return report


def print_report(report):
    if report["status"] == "nothing_to_audit":
        print(report["message"])
        return
    print(f"Fettle corpus audit — {report['corpus']}")
    print(f"Mesh files: {report['files_total']}  dirs: {report['counts_by_dir']}")
    m = report["manifest"]
    if m:
        print(f"Manifest: {m.get('format')} ({m.get('path')}), entries={m.get('entries')}")
    else:
        print("Manifest: NONE")
    print("Counts by class:")
    for cls, _ in CANONICAL_CLASSES:
        print(f"  {cls:24s} {report['counts_by_class'].get(cls, 0):5d}")
    for other in ("control", "other"):
        if report["counts_by_class"].get(other):
            print(f"  {other:24s} {report['counts_by_class'][other]:5d}")
    extra = [c for c in report["counts_by_class"]
             if c not in dict(CANONICAL_CLASSES) and c not in ("control", "other")]
    for c in extra:
        print(f"  {c:24s} {report['counts_by_class'][c]:5d}")
    c = report["controls"]
    print(f"Controls watertight pre-repair: {c['watertight']}/{c['checked']}")
    d = report["defect_checks"]
    print(f"Defect presence: present={d['present']} absent={d['absent']} "
          f"unverifiable={d['unverifiable']} (checked={d['checked']})")
    for item in report["unverifiable"][:10]:
        print(f"  UNVERIFIABLE {item['file']} [{item['class']}]")
    if len(report["unverifiable"]) > 10:
        print(f"  ... {len(report['unverifiable']) - 10} more unverifiable")
    if report.get("digest"):
        print(f"Digest: {report['digest']} ({report.get('digest_base')})")
    for w in report["warnings"]:
        print(f"WARN: {w}")
    for f in report["failures"]:
        print(f"FAIL: {f}")
    verdict = "PASS" if not report["failures"] else "FAIL"
    print(f"RESULT: {verdict} ({len(report['failures'])} failures, "
          f"{len(report['warnings'])} warnings)")


def main(argv=None):
    repo = Path(__file__).resolve().parents[2]
    ap = argparse.ArgumentParser(description="Fettle Phase 0 corpus auditor")
    ap.add_argument("--corpus", default=str(repo / "corpus"))
    ap.add_argument("--manifest", default=None)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--max-bytes", type=int, default=25_000_000)
    ap.add_argument("--digest-only", action="store_true")
    ap.add_argument("--write-digest", default=None)
    ap.add_argument("--no-parse", action="store_true",
                    help="classify/count only; skip check_mesh signature checks")
    args = ap.parse_args(argv)

    report = audit(Path(args.corpus), manifest_arg=args.manifest,
                   max_bytes=args.max_bytes, parse_all=not args.no_parse)
    if args.write_digest and report.get("digest"):
        Path(args.write_digest).write_text(report["digest"] + "\n")
    if args.digest_only:
        print(report.get("digest") or "nothing to digest")
        return 0
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        print_report(report)
    return 0 if not report["failures"] else 1


if __name__ == "__main__":
    sys.exit(main())
