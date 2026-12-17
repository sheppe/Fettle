#!/usr/bin/env python3
"""Compare Phase 3.3 render-correctness screenshots inside the viewport crop.

Reads the baseline JSON (viewport_rect logical coordinates, window size) and compares
the candidate PNG's viewport crop pixel-for-pixel with the baseline crop. Uses Pillow.
Writes a JSON verdict and exits 0 on pixel identity, 1 otherwise.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import sys
from pathlib import Path

try:
    from PIL import Image, ImageChops, ImageStat
except Exception as e:  # pragma: no cover
    print(json.dumps({"error": f"Pillow unavailable: {e}"}))
    sys.exit(2)


def crop_rect(d: dict, size: tuple[int, int]) -> tuple[int, int, int, int]:
    r = d.get("viewport_rect") or d.get("viewport")
    if isinstance(r, dict):
        x, y, w, h = r["x"], r["y"], r["w"], r["h"]
    else:
        x, y, w, h = r
    W, H = size
    x0 = max(0, int(round(x)))
    y0 = max(0, int(round(y)))
    x1 = min(W, int(round(x + w)))
    y1 = min(H, int(round(y + h)))
    return x0, y0, x1, y1


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--baseline", required=True)
    ap.add_argument("--candidate", required=True)
    ap.add_argument("--baseline-json", required=True)
    ap.add_argument("--out")
    args = ap.parse_args()

    bj = json.loads(Path(args.baseline_json).read_text())
    b = Image.open(args.baseline).convert("RGB")
    c = Image.open(args.candidate).convert("RGB")
    out = {
        "baseline": args.baseline,
        "candidate": args.candidate,
        "baseline_size": list(b.size),
        "candidate_size": list(c.size),
        "full_pixel_identical": False,
        "viewport_pixel_identical": False,
        "baseline_crop_sha256": None,
        "candidate_crop_sha256": None,
        "diff_pixels": None,
        "viewport_rect": None,
    }
    if b.size != c.size:
        out["error"] = "size mismatch"
    else:
        rect = crop_rect(bj, b.size)
        out["viewport_rect"] = list(rect)
        x0, y0, x1, y1 = rect
        bc = b.crop(rect)
        cc = c.crop(rect)
        out["crop_size"] = [x1 - x0, y1 - y0]
        out["baseline_crop_sha256"] = hashlib.sha256(bc.tobytes()).hexdigest()
        out["candidate_crop_sha256"] = hashlib.sha256(cc.tobytes()).hexdigest()
        diff = ImageChops.difference(bc, cc)
        bbox = diff.getbbox()
        out["diff_bbox"] = list(bbox) if bbox else None
        if bbox is None:
            out["viewport_pixel_identical"] = True
            out["diff_pixels"] = 0
        else:
            # count changed pixels via grayscale composite of any-channel diff
            g = diff.convert("L").point(lambda v: 255 if v > 0 else 0)
            out["diff_pixels"] = sum(1 for v in g.getdata() if v)
        out["full_pixel_identical"] = hashlib.sha256(b.tobytes()).hexdigest() == hashlib.sha256(c.tobytes()).hexdigest()
        st = ImageStat.Stat(bc)
        out["baseline_crop_mean"] = [round(v, 2) for v in st.mean]
        out["baseline_crop_stddev"] = [round(v, 2) for v in st.stddev]
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps(out))
    return 0 if out["viewport_pixel_identical"] else 1


if __name__ == "__main__":
    sys.exit(main())
