#!/usr/bin/env python3
"""Phase 1 Round 2 P1-A independent verification.

1. 10 real 3MF samples: independent check_3mf expected instanced triangle
   count / transforms / unique colours vs Fettle convert input count + exported
   3MF strict-OPC + geometry + colour preservation.
2. Independent round-trip sample across formats (STL ASCII/binary, OBJ, PLY
   ASCII/binary, 3MF) including all 10 real 3MF round-trips; uses roundtrip_p1.
3. Reports any discrepancies.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
sys.path.insert(0, str(HERE))
import check_3mf  # noqa: E402
import check_mesh  # noqa: E402
import roundtrip_p1  # noqa: E402

SAMPLES = REPO / "corpus/3mf-samples"
EXPECTED = {
    "bambu-flowrate-pass1.3mf": 6920,
    "bambu-flowrate-pass2.3mf": 5596,
    "bambu-pa-line-dual.3mf": 192,
    "bambu-pa-line-single-all.3mf": 816,
    "orca-linearflow-fine.3mf": 27976,
    "orca-badge.3mf": 72586,
    "orca-sliced.3mf": 256568,
    "prusa-fdm-roundtrip1.3mf": 72,
    "prusa-production-ext.3mf": 12,
    "prusa-seam-test-object.3mf": 225154,
}


def run_cli(cli, args, timeout=120):
    proc = subprocess.run([str(cli)] + [str(a) for a in args],
                          capture_output=True, text=True, timeout=timeout)
    return proc


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cli", default=str(REPO / "target/release/fettle"))
    ap.add_argument("--outdir", default="~/.hermes/profiles/application-tester/cache/scratch/phase1_p1a")
    ap.add_argument("--out", default=str(HERE / "results/phase1-round2/p1a.json"))
    ap.add_argument("--skip-corpus-sample", action="store_true")
    args = ap.parse_args()
    cli = Path(args.cli)
    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    report = {"schema": "fettle.verify.p1a/1", "real_3mf": {}, "roundtrip": {},
              "corpus_sample": {}, "failures": []}
    failures = report["failures"]

    # ---------- 1. 10 real 3MF samples
    real_rows = []
    for fn in sorted(EXPECTED):
        src = SAMPLES / fn
        row = {"name": fn, "expected_instanced_triangles": EXPECTED[fn]}
        res_src, tris_src = check_3mf.load_geometry(src, strict_opc=False)
        row["indep_xml_valid"] = res_src["valid"]
        row["indep_xml_triangles"] = len(tris_src)
        row["indep_build_items"] = res_src.get("build_item_count")
        row["indep_aux_parts"] = len(res_src.get("auxiliary_model_parts", []))
        row["indep_unique_colors"] = res_src.get("colors", {}).get("unique_colors", [])
        row["count_matches_expected"] = (len(tris_src) == EXPECTED[fn])
        if not row["count_matches_expected"]:
            failures.append({"stage": "real3mf", "name": fn,
                             "detail": f"independent XML count {len(tris_src)} != expected {EXPECTED[fn]}"})

        out3 = outdir / (src.stem + ".out.3mf")
        conv_json = outdir / (src.stem + ".convert.json")
        p = run_cli(cli, ["convert", src, "-o", out3, "--json", conv_json])
        row["cli_convert_exit"] = p.returncode
        cj = json.loads(conv_json.read_text()) if conv_json.is_file() else {}
        row["fettle_input_triangles"] = (cj.get("input") or {}).get("triangles")
        row["fettle_input_colours"] = (cj.get("input") or {}).get("colours")
        row["fettle_output_colours"] = (cj.get("output") or {}).get("colours")
        row["fettle_output_colours_preserved"] = (cj.get("output") or {}).get("colours_preserved")
        row["fettle_matches_indep"] = (row["fettle_input_triangles"] == len(tris_src))
        if not row["fettle_matches_indep"]:
            failures.append({"stage": "real3mf", "name": fn,
                             "detail": f"Fettle imported {row['fettle_input_triangles']} != independent XML {len(tris_src)}"})
        if p.returncode != 0 or not out3.is_file():
            failures.append({"stage": "real3mf", "name": fn,
                             "detail": f"fettle convert failed exit={p.returncode} stderr={p.stderr[-200:]}"})
            real_rows.append(row)
            continue
        res_out, tris_out = check_3mf.load_geometry(out3, strict_opc=True)
        row["out_strict_opc_valid"] = res_out["valid"]
        row["out_errors"] = res_out["errors"][:3]
        row["out_triangles"] = len(tris_out)
        row["out_unique_colors"] = res_out.get("colors", {}).get("unique_colors", [])
        row["triangles_roundtrip"] = len(tris_out) == len(tris_src)
        # bbox tolerance with transforms applied
        st_src = check_mesh.analyze_triangles(tris_src, self_intersect=False)
        st_out = check_mesh.analyze_triangles(tris_out, self_intersect=False)
        diag = max(st_src["bbox_diag"], st_out["bbox_diag"], 1e-12)
        bbox_diff = max(
            max(abs(st_src["bbox_min"][i] - st_out["bbox_min"][i]) for i in range(3)),
            max(abs(st_src["bbox_max"][i] - st_out["bbox_max"][i]) for i in range(3)))
        row["bbox_max_diff"] = bbox_diff
        row["bbox_tol"] = max(1e-4, 1e-5 * diag)
        row["bbox_ok"] = bbox_diff <= row["bbox_tol"]
        row["colors_ok"] = (set(row["indep_unique_colors"]) == set(row["out_unique_colors"]))
        if not (row["out_strict_opc_valid"] and row["triangles_roundtrip"]
                and row["bbox_ok"] and row["colors_ok"]):
            failures.append({"stage": "real3mf_export", "name": fn,
                             "detail": {k: row[k] for k in ("out_strict_opc_valid", "out_errors",
                                                            "triangles_roundtrip", "bbox_max_diff",
                                                            "bbox_tol", "colors_ok",
                                                            "indep_unique_colors", "out_unique_colors")}})
        real_rows.append(row)
    report["real_3mf"] = {
        "total": len(real_rows),
        "counts_match": sum(1 for r in real_rows if r.get("count_matches_expected")),
        "fettle_matches_indep": sum(1 for r in real_rows if r.get("fettle_matches_indep")),
        "strict_opc_valid": sum(1 for r in real_rows if r.get("out_strict_opc_valid")),
        "bbox_ok": sum(1 for r in real_rows if r.get("bbox_ok")),
        "colors_ok": sum(1 for r in real_rows if r.get("colors_ok")),
        "samples": real_rows,
    }

    # ---------- 2. independent round-trip sample across formats + all 10 3MF
    pairs = []
    # corpus sample: deterministic spread from generated manifest
    manifest = json.loads((REPO / "corpus/generated/manifest.json").read_text())
    cases = manifest["cases"]
    by_fmt = {}
    for c in cases:
        by_fmt.setdefault(c.get("format", ""), []).append(c)
    picks = []
    for fmt in ("stl_binary", "obj", "stl_ascii", "stl_ascii_trunc"):
        picks += by_fmt.get(fmt, [])[:4]
    # add a few defect classes spread
    picks += cases[10:14]
    # dedupe
    seen = set()
    picks = [c for c in picks if not (c["id"] in seen or seen.add(c["id"]))]
    sample_orig = []
    for c in picks:
        sample_orig.append(("generated/" + c["id"], REPO / "corpus/generated" / c["path"]))
    # real corpus sample of 10
    real_manifest = json.loads((REPO / "corpus/real/manifest.json").read_text())
    for m in real_manifest["models"][:10]:
        sample_orig.append(("real/" + m["id"], REPO / "corpus" / m["path"]))

    conv_dir = outdir / "roundtrip"
    conv_dir.mkdir(parents=True, exist_ok=True)
    formats = [("stl", "stl"), ("obj", "obj"), ("ply", "ply"), ("3mf", "3mf")]
    pair_rows = []
    for label, src in sample_orig:
        for ext, _ in formats:
            dst = conv_dir / (label.replace("/", "_") + "." + ext)
            p = run_cli(cli, ["convert", src, "-o", dst], timeout=120)
            if p.returncode != 0 or not dst.is_file():
                failures.append({"stage": "roundtrip_convert", "name": label,
                                 "detail": f"convert to {ext} exit={p.returncode} stderr={p.stderr[-200:]}"})
                continue
            pairs.append({"label": f"{label}->{ext}", "original": str(src), "exported": str(dst)})
            pair_rows.append({"label": f"{label}->{ext}", "format": ext})
    # all 10 real 3MF -> 3MF + STL conversions as roundtrip pairs
    for fn in sorted(EXPECTED):
        src = SAMPLES / fn
        for ext in ("3mf", "stl"):
            dst = conv_dir / (fn.replace(".3mf", "") + ".from3mf." + ext)
            p = run_cli(cli, ["convert", src, "-o", dst], timeout=120)
            if p.returncode != 0 or not dst.is_file():
                failures.append({"stage": "roundtrip_convert", "name": fn,
                                 "detail": f"convert 3mf->{ext} exit={p.returncode} stderr={p.stderr[-200:]}"})
                continue
            pairs.append({"label": f"sample:{fn}->{ext}", "original": str(src), "exported": str(dst)})

    rt = roundtrip_p1.run_pairs(pairs)
    (outdir / "roundtrip_pairs.json").write_text(json.dumps({"pairs": pairs}, indent=2) + "\n")
    report["roundtrip"] = {
        "pairs_total": rt["pairs_total"], "pairs_passed": rt["pairs_passed"],
        "failures": [{"label": p["label"], "errors": p.get("errors"),
                      "reasons": p.get("reasons")}
                     for p in rt["pairs"] if not p["ok"]],
        "formats": sorted({p["exported_format"] for p in rt["pairs"]}),
        "sample_originals": len(sample_orig),
    }
    for p in rt["pairs"]:
        if not p["ok"]:
            failures.append({"stage": "roundtrip", "name": p["label"],
                             "detail": p.get("reasons") or p.get("errors")})
    # ---------- 3. 3MF by extension/format coverage
    report["roundtrip"]["stls"] = sum(1 for p in rt["pairs"] if p["exported_format"] in ("binary_stl", "ascii_stl"))
    report["roundtrip"]["objs"] = sum(1 for p in rt["pairs"] if p["exported_format"] == "obj")
    report["roundtrip"]["plys"] = sum(1 for p in rt["pairs"] if p["exported_format"] == "ply")
    report["roundtrip"]["3mfs"] = sum(1 for p in rt["pairs"] if p["exported_format"] == "3mf")

    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({
        "real_3mf": {k: v for k, v in report["real_3mf"].items() if k != "samples"},
        "roundtrip": report["roundtrip"],
        "failures": len(failures),
    }, indent=1))
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
