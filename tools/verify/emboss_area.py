#!/usr/bin/env python3
"""Independent text ink-area estimator for Phase 2 P2-D emboss checks.

Rasterises the text string with Pillow (PIL) at high resolution using the same
TTF font and em size, sums antialiased coverage x pixel area to obtain an
expected ink area (mm^2), and multiplies by emboss depth to predict the
raised/engraved volume delta (compare to engine result within +/-15%).

The engine's glyph tessellation is NOT used. Font path/sha256 are recorded so
the estimate is reproducible.

CLI: emboss_area.py --text A8O [--font PATH] [--size-mm 10] [--depth 1]
                    [--px-per-mm 20] [--json]
Default font: /usr/share/fonts/TTF/DejaVuSans.ttf (DejaVu permissive licence).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

DEFAULT_FONT_CANDIDATES = [
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
]


def find_font(explicit=None):
    if explicit:
        return explicit
    for p in DEFAULT_FONT_CANDIDATES:
        if Path(p).is_file():
            return p
    raise FileNotFoundError("no default TTF font found; pass --font")


def _rasterise(text, font_path, px_size):
    from PIL import Image, ImageDraw, ImageFont
    font = ImageFont.truetype(font_path, max(1, int(px_size)))
    probe = Image.new("L", (16, 16), 0)
    d = ImageDraw.Draw(probe)
    bbox = d.textbbox((0, 0), text, font=font)
    ink_w = max(1, bbox[2] - bbox[0])
    ink_h = max(1, bbox[3] - bbox[1])
    pad = max(4, int(px_size) // 10)
    w = ink_w + 2 * pad
    h = ink_h + 2 * pad
    img = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(img)
    draw.text((pad - bbox[0], pad - bbox[1]), text, fill=255, font=font)
    hist = img.histogram()
    coverage_px = sum(i * n for i, n in enumerate(hist)) / 255.0
    return w, h, ink_w, ink_h, coverage_px


def estimate_ink_area(text, font_path=None, size_mm=10.0, depth=1.0,
                      px_per_mm=20.0, size_mode="glyph_height"):
    """Returns dict with ink area (mm^2) and expected volume delta (mm^3).

    D4/ux.md: `size` is the glyph height in mm (default size_mode
    'glyph_height'): the font pixel size is calibrated so the rendered ink
    bounding-box height of the string equals size_mm. size_mode='em' treats
    size as font em size (as in docs/phase2/fonts.json 10 mm/em) for
    comparison/diagnostics.
    """
    font_path = find_font(font_path)
    if size_mode == "glyph_height":
        # calibrate from a high-res reference rendering
        ref_px = 2000.0
        _w, _h, _iw, ih, _cov = _rasterise(text, font_path, ref_px)
        target_h_px = size_mm * px_per_mm
        px_size = max(1, int(round(ref_px * target_h_px / max(ih, 1))))
    elif size_mode == "em":
        px_size = max(1, int(round(size_mm * px_per_mm)))
    else:
        raise ValueError(f"unknown size_mode {size_mode!r}")
    w, h, ink_w, ink_h, coverage_px = _rasterise(text, font_path, px_size)
    px_area_mm2 = 1.0 / (px_per_mm * px_per_mm)
    ink_area_mm2 = coverage_px * px_area_mm2
    sha = hashlib.sha256(Path(font_path).read_bytes()).hexdigest()
    return {
        "schema": "fettle.verify.emboss_area/1",
        "text": text,
        "font_path": str(font_path),
        "font_sha256": sha,
        "size_mm": size_mm,
        "size_mode": size_mode,
        "depth_mm": depth,
        "px_per_mm": px_per_mm,
        "raster_px": [w, h],
        "rendered_ink_height_mm": ink_h / px_per_mm,
        "ink_area_mm2": ink_area_mm2,
        "ink_ratio_of_size2": ink_area_mm2 / (size_mm * size_mm),
        "expected_volume_delta_mm3": ink_area_mm2 * depth,
        "tolerance_rel": 0.15,
        "note": "antialiased coverage rasterisation (PIL ImageFont); independent of engine glyph tessellation; "
                "default calibrates rendered string ink height to size_mm per D4 glyph-height semantics",
    }


def main(argv=None):
    ap = argparse.ArgumentParser(description="Independent emboss ink-area estimator")
    ap.add_argument("--text", required=True)
    ap.add_argument("--font", default=None)
    ap.add_argument("--size-mm", type=float, default=10.0)
    ap.add_argument("--depth", type=float, default=1.0)
    ap.add_argument("--px-per-mm", type=float, default=20.0)
    ap.add_argument("--size-mode", choices=["glyph_height", "em"], default="glyph_height")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)
    try:
        res = estimate_ink_area(args.text, args.font, args.size_mm, args.depth,
                                args.px_per_mm, args.size_mode)
    except Exception as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        print(f"text {res['text']!r} font {res['font_path']} size {res['size_mm']} mm "
              f"({res['size_mode']}, rendered height {res['rendered_ink_height_mm']:.2f} mm) "
              f"depth {res['depth_mm']} mm")
        print(f"ink area {res['ink_area_mm2']:.4f} mm^2  ratio {res['ink_ratio_of_em2']:.4f}")
        print(f"expected volume delta {res['expected_volume_delta_mm3']:.4f} mm^3 (+/-15%)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
