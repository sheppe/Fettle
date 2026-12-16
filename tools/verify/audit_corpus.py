#!/usr/bin/env python3
"""Audit a Fettle repair corpus directory against the Phase 0 requirements.

Supports the engineer's actual corpus layout:
  corpus/generated/manifest.json  (dict with 'cases')
  corpus/generated/pairs.json     (dict with 'pairs')
  corpus/real/manifest.json       (dict with 'models')
plus generic manifest fallbacks. See docs/phase0/testplan.md §2.

Checks:
  * file counts: generated defect cases >= 300, defect class coverage, counts;
  * manifest completeness (every mesh listed, every entry present);
  * clean controls watertight BEFORE repair (independent check_mesh.py);
  * each injected defect actually present pre-repair, by translating the
    manifest's expected_signature into independent check_mesh fields;
  * real-corpus provenance (license + source);
  * deterministic-generation digest (SHA-256 over sorted relpath:sha256).

Degrades gracefully: if the corpus directory is missing or holds no meshes,
prints "Nothing to audit yet" and exits 0.

Exit codes: 0 = audit passed or nothing to audit, 1 = failures found.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_mesh  # noqa: E402

CANONICAL_CLASSES = [
    "deleted_faces",
    "duplicate_shells",
    "flipped_normals",
    "self_intersecting",
    "degenerate_triangles",
    "non_manifold_edges",
    "bowtie_vertices",
    "nonuniform_scale",
    "wrong_winding",
    "disconnected_components",
    "stray_points",
    "ascii_precision",
    "wrong_unit_scale",
    "multi_model_pairs",
]

ALIASES = {
    "deleted_faces": "deleted_faces",
    "duplicate_shell": "duplicate_shells",
    "duplicate_shells": "duplicate_shells",
    "flipped_face": "flipped_normals",
    "flipped_shell": "flipped_normals",
    "flipped_normals": "flipped_normals",
    "self_intersecting": "self_intersecting",
    "non_manifold_edge": "non_manifold_edges",
    "non_manifold_edges": "non_manifold_edges",
    "zero_area": "degenerate_triangles",
    "degenerate_triangles": "degenerate_triangles",
    "bowtie_vertex": "bowtie_vertices",
    "bowtie_vertices": "bowtie_vertices",
    "extreme_scale": "nonuniform_scale",
    "nonuniform_scale": "nonuniform_scale",
    "near_zero_scale": "nonuniform_scale",
    "wrong_winding": "wrong_winding",
    "disconnected_components": "disconnected_components",
    "loose_vertices": "stray_points",
    "stray_points": "stray_points",
    "ascii_precision": "ascii_precision",
    "wrong_unit_scale": "wrong_unit_scale",
    "multi_model_pairs": "multi_model_pairs",
    "clean": "control",
    "control": "control",
    "real": "real",
}
KEYWORD_ORDER = [
    ("bowtie", "bowtie_vertices"),
    ("near_zero", "nonuniform_scale"),
    ("non_uniform", "nonuniform_scale"),
    ("nonuniform", "nonuniform_scale"),
    ("scale", "nonuniform_scale"),
    ("deleted", "deleted_faces"),
    ("boundary", "deleted_faces"),
    ("hole", "deleted_faces"),
    ("duplicate", "duplicate_shells"),
    ("overlap", "duplicate_shells"),
    ("flipped", "flipped_normals"),
    ("winding", "wrong_winding"),
    ("self_inter", "self_intersecting"),
    ("intersect", "self_intersecting"),
    ("degenerate", "degenerate_triangles"),
    ("zero_area", "degenerate_triangles"),
    ("non_manifold", "non_manifold_edges"),
    ("component", "disconnected_components"),
    ("disconnected", "disconnected_components"),
    ("loose", "stray_points"),
    ("stray", "stray_points"),
    ("ascii", "ascii_precision"),
    ("pair", "multi_model_pairs"),
]


def norm(text):
    return "".join(c if c.isalnum() else "_" for c in str(text).lower())


def canonical_class(raw):
    if raw is None:
        return None
    t = norm(raw)
    if t in ALIASES:
        return ALIASES[t]
    for kw, canon in KEYWORD_ORDER:
        if kw in t:
            return canon
    return None


def file_sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def tree_digest(base: Path):
    files = sorted(p for p in base.rglob("*") if p.is_file())
    h = hashlib.sha256()
    for p in files:
        rel = p.relative_to(base).as_posix()
        h.update(f"{rel}:{file_sha256(p)}\n".encode())
    return h.hexdigest(), len(files)


def _clean_rel(path_str: str) -> str:
    k = str(path_str).replace("\\", "/")
    while k.startswith("./"):
        k = k[2:]
    return k


def build_entries(corpus: Path):
    """Returns (entries_by_corpus_rel, pairs, meta)."""
    entries = {}
    pairs = []
    meta = {"manifests": [], "warnings": []}

    gen_dir = corpus / "generated"
    gen_manifest = gen_dir / "manifest.json"
    if gen_manifest.is_file():
        data = json.loads(gen_manifest.read_text())
        cases = data.get("cases") if isinstance(data, dict) else data
        meta["manifests"].append(str(gen_manifest))
        for c in cases or []:
            rel = _clean_rel("generated/" + _clean_rel(c.get("path", "")))
            raw_classes = [str(x) for x in (c.get("classes") or [])]
            if c.get("is_control"):
                canon = "control"
                kind = "control"
            elif c.get("unit_negative_control"):
                canon = "wrong_unit_scale"
                kind = "generated_defect"
            else:
                canon = canonical_class(raw_classes[0]) if raw_classes else "other"
                kind = "generated_defect"
            entries[rel] = {
                "kind": kind,
                "class": canon,
                "raw_classes": raw_classes,
                "control": bool(c.get("is_control")),
                "unit_negative_control": bool(c.get("unit_negative_control")),
                "expected_signature": c.get("expected_signature") or {},
                "ground_truth_volume": c.get("ground_truth_volume"),
                "pair_id": c.get("pair_id"),
                "entry": c,
                "manifest": "generated/manifest.json",
                "provenance": None,
            }
        meta["generator"] = {
            "generator": data.get("generator") if isinstance(data, dict) else None,
            "seed": data.get("seed") if isinstance(data, dict) else None,
            "version": data.get("version") if isinstance(data, dict) else None,
        }

    pairs_manifest = gen_dir / "pairs.json"
    if pairs_manifest.is_file():
        data = json.loads(pairs_manifest.read_text())
        plist = data.get("pairs") if isinstance(data, dict) else data
        meta["manifests"].append(str(pairs_manifest))
        for p in plist or []:
            pairs.append(p)
            for side in ("a", "b"):
                side_obj = p.get(side) or {}
                rel = _clean_rel("generated/" + _clean_rel(side_obj.get("path", "")))
                raw_defects = [str(x) for x in (side_obj.get("defects") or [])]
                entries[rel] = {
                    "kind": "pair",
                    "class": "multi_model_pairs",
                    "raw_classes": raw_defects,
                    "control": False,
                    "unit_negative_control": False,
                    "expected_signature": {},
                    "ground_truth_volume": side_obj.get("ground_truth_volume"),
                    "pair_id": p.get("id"),
                    "entry": side_obj,
                    "manifest": "generated/pairs.json",
                    "provenance": None,
                }

    real_manifest = corpus / "real" / "manifest.json"
    if real_manifest.is_file():
        data = json.loads(real_manifest.read_text())
        models = data.get("models") if isinstance(data, dict) else data
        meta["manifests"].append(str(real_manifest))
        for m in models or []:
            rel = _clean_rel(m.get("path", ""))
            if not rel.startswith("real/"):
                rel = "real/" + rel
            entries[rel] = {
                "kind": "real",
                "class": "real",
                "raw_classes": [],
                "control": False,
                "unit_negative_control": False,
                "expected_signature": {},
                "ground_truth_volume": None,
                "pair_id": None,
                "entry": m,
                "manifest": "real/manifest.json",
                "provenance": m,
            }

    root_manifest = corpus / "manifest.json"
    if root_manifest.is_file() and not entries:
        data = json.loads(root_manifest.read_text())
        items = data.get("cases") or data.get("files") if isinstance(data, dict) else data
        meta["manifests"].append(str(root_manifest))
        for c in items or []:
            rel = _clean_rel(c.get("path", ""))
            raw_classes = [str(x) for x in (c.get("classes") or c.get("class") or [])]
            canon = canonical_class(raw_classes[0]) if raw_classes else "other"
            entries[rel] = {
                "kind": "control" if c.get("is_control") or c.get("control") else "generated_defect",
                "class": "control" if c.get("is_control") or c.get("control") else canon,
                "raw_classes": raw_classes,
                "control": bool(c.get("is_control") or c.get("control")),
                "unit_negative_control": bool(c.get("unit_negative_control")),
                "expected_signature": c.get("expected_signature") or {},
                "ground_truth_volume": c.get("ground_truth_volume"),
                "pair_id": c.get("pair_id"),
                "entry": c,
                "manifest": "manifest.json",
                "provenance": None,
            }
    return entries, pairs, meta


# expected_signature key (engineer Diagnostics vocabulary) -> independent check.
SIG_FIELDS = {
    "boundary_edges_min": ("boundary_edges", "ge"),
    "degenerate_triangles_min": ("degenerate_triangles", "ge"),
    "inconsistent_edges_min": ("orientation_inconsistent_edges", "ge"),
    "non_manifold_edges_min": ("non_manifold_edges", "ge"),
    "non_manifold_vertices_min": ("non_manifold_vertices", "ge"),
    "duplicate_faces_min": ("duplicate_faces", "ge"),
    "shells_min": ("connected_components", "ge"),
    "loose_vertices_min": ("loose_vertices", "ge"),
    "inverted_shells_min": ("inverted_shells", "ge"),
    "self_intersections_min": ("self_intersection_pairs", "ge"),
    "scale_warning_min": ("scale_anomaly", "ge"),
}


def scale_anomaly(stats):
    dims = [stats["bbox_max"][i] - stats["bbox_min"][i] for i in range(3)]
    diag = stats["bbox_diag"]
    return int(1 if (diag < 0.5 or diag > 5000.0 or max(dims) > 5000.0) else 0)


def check_expected_signature(stats, signature):
    """Returns (status, detail) where status in present/absent/unverifiable."""
    if not signature:
        return "unverifiable", "empty expected_signature"
    missing_keys = [k for k in signature if k not in SIG_FIELDS]
    if missing_keys:
        return "unverifiable", "unmapped signature keys: " + ", ".join(missing_keys)
    for key, minimum in signature.items():
        field, _mode = SIG_FIELDS[key]
        if field == "scale_anomaly":
            got = scale_anomaly(stats)
        else:
            got = stats.get(field)
        if got is None:
            return "unverifiable", f"{field} not computed for this mesh"
        if got < minimum:
            return "absent", f"expected {field} >= {minimum}, got {got}"
    return "present", ""


def class_signature(stats, canon):
    """Fallback independent signature if expected_signature is absent."""
    if canon == "deleted_faces":
        return stats["boundary_edges"] > 0, "boundary_edges > 0"
    if canon == "duplicate_shells":
        return (stats["duplicate_faces"] > 0 or stats["non_manifold_edges"] > 0
                or stats["connected_components"] > 1), "duplicate_faces/non_manifold_edges/components"
    if canon == "flipped_normals":
        return (stats["orientation_inconsistent_edges"] > 0 or stats["inverted_shells"] > 0
                or (stats["signed_volume"] is not None and stats["signed_volume"] < 0)), \
            "inconsistent edges or inverted shell"
    if canon == "self_intersecting":
        pairs = stats.get("self_intersection_pairs")
        if pairs is None:
            return None, "self-intersection scan skipped (mesh too large)"
        return pairs > 0, "self_intersection_pairs > 0"
    if canon == "degenerate_triangles":
        return stats["degenerate_triangles"] > 0, "degenerate_triangles > 0"
    if canon == "non_manifold_edges":
        return stats["non_manifold_edges"] > 0, "non_manifold_edges > 0"
    if canon == "bowtie_vertices":
        return stats["non_manifold_vertices"] > 0, "non_manifold_vertices > 0"
    if canon == "nonuniform_scale":
        return scale_anomaly(stats) > 0, "bbox scale anomalous (diag <0.5 or >5000 mm)"
    if canon == "wrong_winding":
        return (stats["orientation_inconsistent_edges"] > 0 or stats["inverted_shells"] > 0
                or (stats["signed_volume"] is not None and stats["signed_volume"] < 0)), \
            "inconsistent edges or inverted/negative volume"
    if canon == "disconnected_components":
        return stats["connected_components"] > 1, "connected_components > 1"
    if canon == "stray_points":
        return stats["loose_vertices"] > 0, "loose_vertices > 0"
    if canon == "ascii_precision":
        return (stats["format"] == "ascii_stl" and
                (stats["boundary_edges"] > 0 or stats["degenerate_triangles"] > 0)), \
            "ascii format with boundary/degenerate defects"
    if canon == "wrong_unit_scale":
        return scale_anomaly(stats) > 0, "bbox scale anomalous (sub-mm bbox)"
    return None, "no independent signature for class"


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
        "manifest": {"manifests": []},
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

    entries, pairs, meta = build_entries(corpus)
    report["manifest"] = {
        "manifests": [Path(m).relative_to(corpus).as_posix() for m in meta["manifests"]],
        "entries": len(entries),
        "markdown_manifest": (corpus / "MANIFEST.md").is_file(),
        "generator": meta.get("generator"),
    }
    for w in meta["warnings"]:
        report["warnings"].append(w)
    if not meta["manifests"]:
        report["failures"].append(
            "no structured manifest found (generated/manifest.json, pairs.json, real/manifest.json)")
    if not (corpus / "MANIFEST.md").is_file():
        report["warnings"].append("corpus/MANIFEST.md (provenance narrative) missing")

    disk_names = {Path(r).name for r in rel_to_path}
    missing = sorted(rel for rel in entries if rel not in rel_to_path
                     and Path(rel).name not in disk_names)
    unlisted = sorted(rel for rel in rel_to_path if rel not in entries)
    report["manifest"]["listed"] = len(entries)
    report["manifest"]["missing_files"] = len(missing)
    report["manifest"]["unlisted_files"] = len(unlisted)
    for rel in missing[:20]:
        report["failures"].append(f"manifest lists missing file: {rel}")
    if len(missing) > 20:
        report["failures"].append(f"... {len(missing) - 20} more manifest entries with missing files")
    for rel in unlisted[:20]:
        report["failures"].append(f"file on disk not listed in any manifest: {rel}")
    if len(unlisted) > 20:
        report["failures"].append(f"... {len(unlisted) - 20} more unlisted files")

    controls = [r for r, e in entries.items() if e["kind"] == "control"]
    defects = [r for r, e in entries.items() if e["kind"] == "generated_defect"]
    real_files = [r for r, e in entries.items() if e["kind"] == "real"]
    pair_files = [r for r, e in entries.items() if e["kind"] == "pair"]

    report["counts"] = {
        "generated_defects": len(defects),
        "controls": len(controls),
        "pairs": len(pairs),
        "pair_files": len(pair_files),
        "real": len(real_files),
    }
    if len(defects) < 300:
        report["failures"].append(
            f"generated defect cases = {len(defects)}, PLAN requires 300+")

    counts_by_class = {}
    for rel in rel_to_path:
        e = entries.get(rel)
        key = e["class"] if e else "unlisted"
        counts_by_class[key] = counts_by_class.get(key, 0) + 1
    report["counts_by_class"] = counts_by_class

    coverage = {}
    for rel in defects:
        e = entries[rel]
        classes = e["raw_classes"] or [e["class"]]
        for rc in classes:
            canon = canonical_class(rc) or e["class"]
            coverage[canon] = coverage.get(canon, 0) + 1
    if pairs:
        coverage["multi_model_pairs"] = len(pairs)
    report["class_coverage"] = coverage
    missing_classes = [c for c in CANONICAL_CLASSES
                       if c != "multi_model_pairs" and coverage.get(c, 0) == 0]
    if pairs and coverage.get("multi_model_pairs", 0) == 0:
        missing_classes.append("multi_model_pairs")
    report["missing_classes"] = missing_classes
    if missing_classes:
        report["failures"].append("missing defect classes: " + ", ".join(missing_classes))

    if real_files:
        prov_ok = 0
        prov_missing = []
        for rel in real_files:
            prov = entries[rel].get("provenance") or {}
            has_license = any(prov.get(k) for k in ("license", "licence"))
            has_source = any(prov.get(k) for k in ("source_url", "source", "url", "origin"))
            if has_license and has_source:
                prov_ok += 1
            else:
                prov_missing.append(rel)
        report["real_provenance"] = {"files": len(real_files),
                                     "with_source_and_license": prov_ok}
        if prov_missing:
            report["failures"].append(
                f"{len(prov_missing)} real corpus files lack source/license provenance")
            report["provenance_missing"] = prov_missing[:10]

    for rel in controls:
        report["controls"]["checked"] += 1
        stats = check_mesh.check_file(rel_to_path[rel], self_intersect=False)
        if stats["watertight"] and not stats["parse_errors"]:
            report["controls"]["watertight"] += 1
        else:
            report["failures"].append(
                f"control not watertight pre-repair: {rel} (boundary={stats['boundary_edges']}, "
                f"nm_edges={stats['non_manifold_edges']}, degenerate={stats['degenerate_triangles']}, "
                f"parse_errors={stats['parse_errors']})"
            )

    for rel in defects + pair_files:
        e = entries[rel]
        path = rel_to_path[rel]
        report["defect_checks"]["checked"] += 1
        base = Path(rel).name
        if path.stat().st_size > max_bytes:
            report["warnings"].append(f"skipped signature check, file too large: {rel}")
            report["defect_checks"]["checked"] -= 1
            report["defect_checks"]["unverifiable"] += 1
            report["unverifiable"].append({
                "file": rel, "class": e["class"], "reason": "file too large"})
            continue
        if not parse_all:
            continue
        stats = check_mesh.check_file(path)
        if stats["parse_errors"]:
            report["defect_checks"]["absent"] += 1
            report["failures"].append(
                f"{base} [{e['class']}]: parse errors: {stats['parse_errors'][0]}")
            continue

        if e["expected_signature"]:
            status, detail = check_expected_signature(stats, e["expected_signature"])
        elif e["class"] == "multi_model_pairs":
            status, detail = ("present" if stats["triangles"] > 0 else "absent"), "valid pair input mesh"
        else:
            ok, desc = class_signature(stats, e["class"])
            if ok is None:
                status, detail = "unverifiable", desc
            else:
                status, detail = ("present" if ok else "absent"), ("" if ok else f"expected {desc}")

        if status == "present":
            report["defect_checks"]["present"] += 1
        elif status == "unverifiable":
            report["defect_checks"]["unverifiable"] += 1
            report["unverifiable"].append({"file": rel, "class": e["class"], "reason": detail})
        else:
            report["defect_checks"]["absent"] += 1
            report["failures"].append(
                f"{base} [{e['class']}]: injected defect not detected pre-repair; {detail}; "
                f"got boundary={stats['boundary_edges']} nm_edges={stats['non_manifold_edges']} "
                f"nm_verts={stats['non_manifold_vertices']} orient_bad={stats['orientation_inconsistent_edges']} "
                f"degenerate={stats['degenerate_triangles']} dup_faces={stats['duplicate_faces']} "
                f"components={stats['connected_components']} inverted={stats['inverted_shells']} "
                f"loose={stats['loose_vertices']} si_pairs={stats['self_intersection_pairs']} "
                f"diag={stats['bbox_diag']:.4g}"
            )

    if pairs:
        bad_pairs = 0
        for p in pairs:
            for side in ("a", "b"):
                rel = _clean_rel("generated/" + _clean_rel((p.get(side) or {}).get("path", "")))
                if rel not in rel_to_path:
                    bad_pairs += 1
            if "expected_merge_volume" not in p or "expected_subtract_volume" not in p:
                bad_pairs += 1
        if bad_pairs:
            report["failures"].append(
                f"{bad_pairs} pair manifest entries incomplete or missing files")

    gen_dir = corpus / "generated"
    digest_base = gen_dir if gen_dir.is_dir() else corpus
    digest, n_digest = tree_digest(digest_base)
    report["digest"] = digest
    report["digest_base"] = str(digest_base)
    report["digest_files"] = n_digest

    return report


def print_report(report):
    if report["status"] == "nothing_to_audit":
        print(report["message"])
        return
    print(f"Fettle corpus audit — {report['corpus']}")
    print(f"Mesh files: {report['files_total']}  dirs: {report['counts_by_dir']}")
    m = report["manifest"]
    print(f"Manifests: {m.get('manifests')}  entries={m.get('entries')}  "
          f"missing={m.get('missing_files')}  unlisted={m.get('unlisted_files')}  "
          f"MANIFEST.md={m.get('markdown_manifest')}")
    c = report.get("counts", {})
    print(f"Composition: generated_defects={c.get('generated_defects')} controls={c.get('controls')} "
          f"pairs={c.get('pairs')} real={c.get('real')}")
    print("Counts by class (primary):")
    for cls in CANONICAL_CLASSES:
        print(f"  {cls:24s} {report['counts_by_class'].get(cls, 0):5d}")
    for other, n in report["counts_by_class"].items():
        if other not in CANONICAL_CLASSES:
            print(f"  {other:24s} {n:5d}")
    print("Coverage by class (all multi-class memberships):")
    for cls in CANONICAL_CLASSES:
        print(f"  {cls:24s} {report.get('class_coverage', {}).get(cls, 0):5d}")
    if report.get("real_provenance"):
        rp = report["real_provenance"]
        print(f"Real provenance: {rp['with_source_and_license']}/{rp['files']} have source+license")
    ctrl = report["controls"]
    print(f"Controls watertight pre-repair: {ctrl['watertight']}/{ctrl['checked']}")
    d = report["defect_checks"]
    print(f"Defect presence: present={d['present']} absent={d['absent']} "
          f"unverifiable={d['unverifiable']} (checked={d['checked']})")
    for item in report["unverifiable"][:10]:
        print(f"  UNVERIFIABLE {item['file']} [{item['class']}]: {item['reason']}")
    if len(report["unverifiable"]) > 10:
        print(f"  ... {len(report['unverifiable']) - 10} more unverifiable")
    if report.get("digest"):
        print(f"Digest: {report['digest']} ({report.get('digest_base')}, "
              f"{report.get('digest_files')} files)")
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
    ap.add_argument("--no-parse", action="store_true")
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
