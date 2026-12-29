#!/usr/bin/env python3
"""phase3-fix12 real-pointer capture on :20 — start-a-model card + lithophane entry.

DR12-T3 independent evidence. No AT-SPI on the bot desktop: the card / modal
frames are detected from painted pixel colours (BORDER 44,50,60 stroke;
CARD_SCRIM fill; PANEL_BG modal fill), buttons from their painted fills
(ACCENT primary 47,182,168; RAISED secondary/chip 38,43,52; DANGER 179,58,48),
and text from tesseract TSV (deu pack; 2x upscale for the small card copy).

Phases
  baseline : empty-scene start card at 1280x800 and 960x600 (confirm no
             lithophane entry — finding F12-1); `Modify > Image to Lithophane…`
             dialog at both sizes (defaults reference).
  after    : empty-scene start card with the new entry (shot, OCR rows, row /
             button rects, card rect); hover tooltip; pointer click -> dialog
             (defaults OCR); Cancel -> card back; entry -> typed PNG path ->
             Create -> object in Objects list, card gone; bad image path ->
             inline error, dialog open, footer inside modal; both sizes.

Usage:
  python3 tools/verify/phase3_fix12_real_pointer.py --phase baseline \
      --app $S/pin/fettle-app --out tools/verify/results/phase3-fix12/baseline/ui
  python3 tools/verify/phase3_fix12_real_pointer.py --phase after \
      --app ./target/release/fettle-app --out tools/verify/results/phase3-fix12/after/ui
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from collections import deque
from pathlib import Path

from PIL import Image

PANEL = (28, 31, 37)
BORDER = (44, 50, 60)
ACCENT = (47, 182, 168)
RAISED = (38, 43, 52)
DANGER = (179, 58, 48)

ENV = dict(os.environ)
ENV['DISPLAY'] = ':20'
xa = ENV.get('XAUTHORITY', '')
if not xa or not Path(xa).is_file():
    ENV['XAUTHORITY'] = '/home/sheppe/.hermes/bot-desktop/Xauthority'
ENV.pop('WAYLAND_DISPLAY', None)
ENV.pop('WAYLAND_SOCKET', None)

S = Path('/home/sheppe/.hermes/cache/scratch/fettle-fix12/tester')
PNG = S / 'png' / 'litho_gray8.png'
LOG = []
OUT = None
SHOTS = None
APP = None
WID = None
GEOM = {}


def log(*a):
    msg = ' '.join(str(x) for x in a)
    LOG.append(msg)
    print(msg, flush=True)


def run(cmd, timeout=40):
    return subprocess.run([str(c) for c in cmd], env=ENV, capture_output=True, text=True, timeout=timeout)


def xdo(*args):
    return run(['xdotool', *args])


def shot(name):
    SHOTS.mkdir(parents=True, exist_ok=True)
    p = SHOTS / (name + '.png')
    run(['import', '-display', ':20', '-window', 'root', str(p)])
    return p


def near(c, t, tol):
    return abs(c[0] - t[0]) <= tol and abs(c[1] - t[1]) <= tol and abs(c[2] - t[2]) <= tol


# ---------------------------------------------------------------------------
# OCR
# ---------------------------------------------------------------------------
def ocr_lines(path, region=None, scale=1, min_conf=0):
    """Group tesseract TSV words into lines; coords in ROOT image pixels."""
    x0, y0 = 0, 0
    src = path
    if region or scale != 1:
        im = Image.open(path).convert('RGB')
        W, H = im.size
        if region:
            x0, y0, x1, y1 = [int(v) for v in region]
            x0, y0 = max(0, x0), max(0, y0)
            x1, y1 = min(W, x1), min(H, y1)
        else:
            x0, y0, x1, y1 = 0, 0, W, H
        crop = im.crop((x0, y0, x1, y1))
        if scale != 1:
            crop = crop.resize((crop.width * scale, crop.height * scale), Image.LANCZOS)
        src = SHOTS / '_ocr_tmp.png'
        crop.save(src)
    p = run(['tesseract', str(src), 'stdout', '-l', 'deu', 'tsv'])
    lines = {}
    for line in p.stdout.splitlines()[1:]:
        f = line.split('\t')
        if len(f) < 12:
            continue
        txt = f[11].strip()
        if not txt:
            continue
        try:
            conf = float(f[10])
        except ValueError:
            conf = -1.0
        if conf < min_conf:
            continue
        key = (f[2], f[3], f[4])  # block, par, line
        x = x0 + int(f[6]) / scale
        y = y0 + int(f[7]) / scale
        w = int(f[8]) / scale
        h = int(f[9]) / scale
        d = lines.setdefault(key, dict(words=[], conf=[]))
        d['words'].append((x, y, w, h, txt))
        d['conf'].append(conf)
    out = []
    for d in lines.values():
        ws = sorted(d['words'], key=lambda w: w[0])
        text = ' '.join(w[4] for w in ws)
        l = min(w[0] for w in ws)
        t = min(w[1] for w in ws)
        r = max(w[0] + w[2] for w in ws)
        b = max(w[1] + w[3] for w in ws)
        out.append(dict(text=text, norm=re.sub(r'[^a-z0-9]', '', text.lower()),
                        l=round(l, 1), t=round(t, 1), r=round(r, 1), b=round(b, 1),
                        w=round(r - l, 1), h=round(b - t, 1),
                        conf=round(min(d['conf']), 1), words=[
                            dict(text=w[4], l=round(w[0], 1), t=round(w[1], 1),
                                 r=round(w[0] + w[2], 1), b=round(w[1] + w[3], 1)) for w in ws],
                        cx=round((l + r) / 2, 1), cy=round((t + b) / 2, 1)))
    out.sort(key=lambda r: (r['t'], r['l']))
    return out


def find_token(rows, prefixes, region=None, min_conf=-1):
    """Line-level prefix match (multi-word OCR lines)."""
    x0, y0, x1, y1 = region if region else (0, 0, 99999, 99999)
    best = None
    for r in rows:
        if r['conf'] < min_conf:
            continue
        cx, cy = r['cx'], r['cy']
        if not (x0 <= cx <= x1 and y0 <= cy <= y1):
            continue
        for pre in prefixes:
            if r['norm'].startswith(pre) and len(r['norm']) >= max(2, len(pre) - 1):
                score = len(pre)
                if best is None or score > best[0]:
                    best = (score, r)
    return best[1] if best else None


def find_word(rows, prefixes, region=None, min_conf=-1):
    """Word-level prefix match: a menu-bar OCR line is one line containing
    every top-level menu label (`File Edit Add Combine Modify Help`)."""
    x0, y0, x1, y1 = region if region else (0, 0, 99999, 99999)
    best = None
    for r in rows:
        if r['conf'] < min_conf:
            continue
        for w in r.get('words', []):
            wn = re.sub(r'[^a-z0-9]', '', w['text'].lower())
            cx, cy = (w['l'] + w['r']) / 2, (w['t'] + w['b']) / 2
            if not (x0 <= cx <= x1 and y0 <= cy <= y1):
                continue
            for pre in prefixes:
                if wn.startswith(pre) and len(wn) >= max(2, len(pre) - 1):
                    score = len(pre)
                    if best is None or score > best[0]:
                        best = (score, dict(w, cx=round(cx, 1), cy=round(cy, 1), norm=wn))
    return best[1] if best else None


# ---------------------------------------------------------------------------
# Pixel analysis
# ---------------------------------------------------------------------------
def color_components(im, target, tol, region, min_w=8, max_w=400, min_h=8, max_h=44, fill_ratio=0.55):
    x0, y0, x1, y1 = [int(v) for v in region]
    W, H = im.size
    x0, y0 = max(0, x0), max(0, y0)
    x1, y1 = min(W - 1, x1), min(H - 1, y1)
    px = im.load()
    seen = set()
    out = []
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if (x, y) in seen:
                continue
            if not near(px[x, y], target, tol):
                continue
            q = deque([(x, y)])
            seen.add((x, y))
            minx = maxx = x
            miny = maxy = y
            n = 0
            while q:
                a, b = q.popleft()
                n += 1
                if a < minx:
                    minx = a
                if a > maxx:
                    maxx = a
                if b < miny:
                    miny = b
                if b > maxy:
                    maxy = b
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    na, nb = a + dx, b + dy
                    if na < x0 or na > x1 or nb < y0 or nb > y1 or (na, nb) in seen:
                        continue
                    if near(px[na, nb], target, tol):
                        seen.add((na, nb))
                        q.append((na, nb))
            w = maxx - minx + 1
            h = maxy - miny + 1
            if min_w <= w <= max_w and min_h <= h <= max_h and n >= fill_ratio * w * h:
                out.append(dict(l=minx, t=miny, r=maxx, b=maxy, w=w, h=h, px=n))
    return out


def find_card(im, win_rect):
    """Card frame: BORDER 1 px vertical stroke segments 180..400 px tall, paired
    400..450 px apart with matching top/bottom inside the window."""
    W, H = im.size
    px = im.load()
    cols = []
    wx0, wy0, wx1, wy1 = win_rect
    for x in range(max(1, wx0 + 20), min(W - 1, wx1 - 20)):
        run_len = best = 0
        start = bstart = 0
        for y in range(wy0 + 20, wy1 - 20):
            if near(px[x, y], BORDER, 2):
                if run_len == 0:
                    start = y
                run_len += 1
                if run_len > best:
                    best = run_len
                    bstart = start
            else:
                run_len = 0
        if 170 <= best <= 400:
            cols.append((x, bstart, best))
    pairs = []
    for i, a in enumerate(cols):
        for b in cols[i + 1:]:
            if 400 <= b[0] - a[0] <= 450 and abs(a[1] - b[1]) <= 3 and abs(a[2] - b[2]) <= 3:
                pairs.append((a, b))
    if not pairs:
        return None
    left, right = max(pairs, key=lambda p: p[0][2])
    l, r = left[0], right[0]
    t_v = min(left[1], right[1])
    b_v = max(left[1] + left[2] - 1, right[1] + right[2] - 1)
    # Rounded corners (radius 8) shorten the vertical border runs; the true
    # top/bottom edges are the horizontal BORDER rows between the straight
    # side segments.
    def hrun(y):
        return sum(1 for x in range(l + 16, r - 15) if near(px[x, y], BORDER, 4))
    need = int(0.7 * (r - l - 31))
    top_rows = [y for y in range(t_v - 16, t_v + 4) if hrun(y) >= need]
    bot_rows = [y for y in range(b_v - 3, b_v + 17) if hrun(y) >= need]
    t = min(top_rows) if top_rows else t_v - 8
    b = max(bot_rows) if bot_rows else b_v + 8
    # interior fill (mode of a strip just inside the left border) vs outside
    inner = []
    outer = []
    for yy in range(t + 34, b - 34, 3):
        for xx in range(l + 4, l + 12):
            inner.append(px[xx, yy])
        for xx in range(max(0, l - 14), l - 3):
            outer.append(px[xx, yy])
    def mode(cols_):
        c = {}
        for v in cols_:
            c[v] = c.get(v, 0) + 1
        return max(c.items(), key=lambda kv: kv[1])[0] if c else None
    return dict(l=l, t=t, r=r, b=b, w=r - l + 1, h=b - t + 1,
                inner_fill=mode(inner), outer_fill=mode(outer))


def detect_modal(im):
    """Dialog frame: PANEL_BG fill + BORDER stroke ~480-570 px wide (fix11 method)."""
    W, H = im.size
    px = im.load()
    cols = []
    for x in range(0, W):
        run_len = best = 0
        start = bstart = 0
        for y in range(30, H - 20):
            if near(px[x, y], BORDER, 3):
                if run_len == 0:
                    start = y
                run_len += 1
                if run_len > best:
                    best = run_len
                    bstart = start
            else:
                run_len = 0
        if 90 <= best <= 840:
            cols.append((x, bstart, best))
    pairs = []
    for i, a in enumerate(cols):
        for b in cols[i + 1:]:
            if 450 <= b[0] - a[0] <= 590 and abs(a[1] - b[1]) <= 6 and abs(a[2] - b[2]) <= 10:
                pairs.append((a, b))
    if not pairs:
        return None
    left, right = max(pairs, key=lambda p: p[0][2])
    top = min(left[1], right[1]) - 10
    bot = max(left[1] + left[2], right[1] + right[2]) - 1 + 10
    return dict(l=left[0], t=top, r=right[0], b=bot, w=right[0] - left[0] + 1, h=bot - top + 1)


def modal_buttons(im, modal):
    reg = (modal['l'] + 2, modal['t'] + 2, modal['r'] - 2, modal['b'] - 2)
    acc = [c for c in color_components(im, ACCENT, 16, reg, min_w=40, max_w=340, min_h=20, max_h=44) if c['h'] >= 28]
    rai = [c for c in color_components(im, RAISED, 3, reg, min_w=40, max_w=340, min_h=20, max_h=44) if c['h'] >= 28]
    dan = [c for c in color_components(im, DANGER, 14, reg, min_w=40, max_w=340, min_h=20, max_h=44) if c['h'] >= 28]
    out = []
    for kind, comps in (('primary', acc), ('secondary', rai), ('danger', dan)):
        for c in comps:
            out.append(dict(kind=kind, **c,
                            inside_modal=(c['l'] >= modal['l'] and c['r'] <= modal['r']
                                          and c['t'] >= modal['t'] and c['b'] <= modal['b'])))
    return out


# ---------------------------------------------------------------------------
# App process
# ---------------------------------------------------------------------------
def launch(size, tag, extra_env=None):
    global WID, GEOM
    run(['pkill', '-x', 'fettle-app'])
    time.sleep(0.8)
    cfg = S / 'cfg' / tag
    cfg.mkdir(parents=True, exist_ok=True)
    env = dict(ENV)
    env['XDG_CONFIG_HOME'] = str(cfg / 'config')
    env['XDG_DATA_HOME'] = str(cfg / 'data')
    env['XDG_CACHE_HOME'] = str(cfg / 'cache')
    if extra_env:
        env.update(extra_env)
    proc = subprocess.Popen([str(APP)], env=env, cwd=str(Path(APP).parent),
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    WID = None
    for _ in range(60):
        r = xdo('search', '--pid', proc.pid)
        ids = [x for x in r.stdout.split() if x.strip()]
        if ids:
            WID = ids[0]
            break
        time.sleep(0.3)
    if not WID:
        raise RuntimeError('no window')
    time.sleep(2.8)
    refresh_geom()
    xdo('windowactivate', '--sync', WID)
    time.sleep(0.3)
    xdo('mousemove', GEOM['X'] + 1200 if GEOM['W'] > 1200 else GEOM['X'] + GEOM['W'] - 20,
        GEOM['Y'] + 760 if GEOM['H'] > 760 else GEOM['Y'] + GEOM['H'] - 20)
    if tuple(size) != (GEOM['W'], GEOM['H']):
        xdo('windowsize', WID, int(size[0]), int(size[1]))
        time.sleep(0.9)
        refresh_geom()
        xdo('windowactivate', '--sync', WID)
        time.sleep(0.3)
        xdo('mousemove', GEOM['X'] + GEOM['W'] - 40, GEOM['Y'] + GEOM['H'] - 40)
    time.sleep(0.3)


def refresh_geom():
    global GEOM
    r = xdo('getwindowgeometry', '--shell', WID)
    g = {}
    for line in r.stdout.splitlines():
        if '=' in line:
            k, v = line.split('=', 1)
            try:
                num = int(v.strip())
            except ValueError:
                continue
            g[{'WIDTH': 'W', 'HEIGHT': 'H'}.get(k, k)] = num
    GEOM = g


def close_app():
    run(['pkill', '-x', 'fettle-app'])
    time.sleep(0.8)


def win_rect():
    return (GEOM['X'], GEOM['Y'], GEOM['X'] + GEOM['W'], GEOM['Y'] + GEOM['H'])


def rel(r):
    """Root rect dict -> window-relative dict."""
    return dict(l=round(r['l'] - GEOM['X'], 1), t=round(r['t'] - GEOM['Y'], 1),
                r=round(r['r'] - GEOM['X'], 1), b=round(r['b'] - GEOM['Y'], 1),
                w=r['w'], h=r['h'])


# ---------------------------------------------------------------------------
# Start-card analysis
# ---------------------------------------------------------------------------
def analyze_card(img, extra_ocr_region=None):
    """Card rect, painted buttons, OCR rows (window-relative), layout gaps."""
    im = Image.open(img).convert('RGB')
    wr = win_rect()
    card = find_card(im, wr)
    res = dict(shot=img.name, window=dict(x=GEOM['X'], y=GEOM['Y'], w=GEOM['W'], h=GEOM['H']),
               viewport=dict(w=GEOM['W'], h=GEOM['H']), card=None, buttons=[], rows=[],
               has_lithophane_text=False, has_lithophane_button=False, entry_button=None,
               flags={})
    if not card:
        res['flags'] = dict(card_found=False, ok=False)
        return res
    res['card'] = dict(rel(card), win=rel(card), inner_fill=list(card['inner_fill'] or []),
                       outer_fill=list(card['outer_fill'] or []))
    # OCR the card crop at 2x for reliable small copy.
    region = (card['l'] - 24, card['t'] - 24, card['r'] + 24, card['b'] + 24)
    lines = ocr_lines(img, region=region, scale=2)
    rows = []
    for ln in lines:
        if not (card['l'] - 2 <= ln['cx'] <= card['r'] + 2 and card['t'] - 2 <= ln['cy'] <= card['b'] + 2):
            continue
        rgb = rel(ln)
        rgb['text'] = ln['text']
        rgb['norm'] = ln['norm']
        rgb['conf'] = ln['conf']
        rgb['words'] = [dict(text=w['text'], l=round(w['l'] - GEOM['X'], 1), t=round(w['t'] - GEOM['Y'], 1),
                             r=round(w['r'] - GEOM['X'], 1), b=round(w['b'] - GEOM['Y'], 1)) for w in ln['words']]
        rows.append(rgb)
    rows.sort(key=lambda r: (r['t'], r['l']))
    res['rows'] = rows
    # Painted buttons inside the card.
    creg = (card['l'] + 1, card['t'] + 1, card['r'] - 1, card['b'] - 1)
    acc = color_components(im, ACCENT, 16, creg, min_w=90, max_w=340, min_h=18, max_h=40)
    rai = color_components(im, RAISED, 3, creg, min_w=24, max_w=360, min_h=18, max_h=40)
    buttons = []
    for kind, comps in (('primary', acc), ('secondary', rai)):
        for c in comps:
            if kind == 'primary' and c['h'] < 28:
                continue  # teal logo glyph fragments
            if kind == 'secondary' and c['w'] < 28:
                continue
            buttons.append(dict(kind=kind, **rel(c)))
    buttons.sort(key=lambda b: (b['t'], b['l']))
    res['buttons'] = buttons
    # Which button (if any) carries a lithophane label: OCR token overlapping a button rect.
    entry = None
    for b in buttons:
        for r in rows:
            for w in r['words']:
                if re.sub(r'[^a-z]', '', w['text'].lower()).startswith('lithoph'):
                    cx = (w['l'] + w['r']) / 2
                    cy = (w['t'] + w['b']) / 2
                    if b['l'] - 4 <= cx <= b['r'] + 4 and b['t'] - 4 <= cy <= b['b'] + 4:
                        entry = b
    if entry is None:
        # fallback: a secondary button wider than any chip (> 110 px), single per row
        wide = [b for b in buttons if b['kind'] == 'secondary' and b['w'] > 110]
        if len(wide) == 1:
            entry = wide[0]
    res['entry_button'] = entry
    res['has_lithophane_text'] = any('lithoph' in r['norm'] for r in rows)
    res['has_lithophane_button'] = entry is not None
    # Geometry checks (window-relative).
    cardw = res['card']
    def inside(r, outer, tol=0.0):
        return (r['l'] >= outer['l'] - tol and r['t'] >= outer['t'] - tol
                and r['r'] <= outer['r'] + tol and r['b'] <= outer['b'] + tol)
    rows_inside = all(inside(r, cardw) for r in rows)
    btns_inside = all(inside(b, cardw) for b in buttons)
    card_in_viewport = (cardw['l'] >= 0 and cardw['t'] >= 0 and cardw['r'] <= GEOM['W'] and cardw['b'] <= GEOM['H'])
    overlaps = []
    for i in range(len(rows)):
        for j in range(i + 1, len(rows)):
            a, b = rows[i], rows[j]
            v = min(a['b'], b['b']) - max(a['t'], b['t'])
            hov = min(a['r'], b['r']) - max(a['l'], b['l'])
            if v > 2.0 and hov > 2.0:
                overlaps.append([a['text'], b['text'], round(v, 1)])
    first_t = min((r['t'] for r in rows), default=None)
    last_b = max((r['b'] for r in rows), default=None)
    # UX_DELTA §2 reference card centres on the 1440x900 test display
    # (viewport centre x = 240 + (W - 240 - 280)/2; 46 % vertical anchor).
    exp_cx = {1280: 620.0, 960: 460.0}.get(GEOM['W'])
    exp_cy = {800: 390.5, 600: 298.5}.get(GEOM['H'])
    cx = round((cardw['l'] + cardw['r']) / 2, 1)
    cy = round((cardw['t'] + cardw['b']) / 2, 1)
    res['flags'] = dict(
        card_found=True,
        card_w=cardw['w'], card_h=cardw['h'],
        card_in_viewport=card_in_viewport,
        card_centre_x=cx, expected_centre_x=exp_cx,
        centre_x_err_px=round(abs(cx - exp_cx), 1) if exp_cx is not None else None,
        card_centre_y=cy, expected_centre_y=exp_cy,
        centre_y_err_px=round(abs(cy - exp_cy), 1) if exp_cy is not None else None,
        rows_inside_card=rows_inside, buttons_inside_card=btns_inside,
        rows_overlap=overlaps, top_gap_px=(round(first_t - cardw['t'], 1) if first_t is not None else None),
        bottom_gap_px=(round(cardw['b'] - last_b, 1) if last_b is not None else None),
        accent_buttons=len([b for b in buttons if b['kind'] == 'primary']),
        secondary_buttons=len([b for b in buttons if b['kind'] == 'secondary']),
        has_lithophane_text=res['has_lithophane_text'],
        has_lithophane_button=res['has_lithophane_button'],
        ok=bool(card_in_viewport and rows_inside and btns_inside and not overlaps),
    )
    return res


def analyze_modal_shot(img, expect_accent=1, expect_raised=1):
    im = Image.open(img).convert('RGB')
    m = detect_modal(im)
    res = dict(shot=img.name, window=dict(x=GEOM['X'], y=GEOM['Y'], w=GEOM['W'], h=GEOM['H']),
               modal=rel(m) if m else None, buttons=[], rows=[], flags={})
    if not m:
        res['flags'] = dict(modal_found=False, ok=False)
        return res
    btns = modal_buttons(im, m)
    res['buttons'] = [dict(rel(b), kind=b['kind'], inside_modal=b['inside_modal']) for b in btns]
    lines = ocr_lines(img, region=(m['l'] - 12, m['t'] - 12, m['r'] + 12, m['b'] + 12), scale=2)
    rows = []
    for ln in lines:
        if not (m['l'] - 4 <= ln['cx'] <= m['r'] + 4 and m['t'] - 4 <= ln['cy'] <= m['b'] + 4):
            continue
        rgb = rel(ln)
        rgb['text'] = ln['text']
        rgb['norm'] = ln['norm']
        rgb['conf'] = ln['conf']
        rows.append(rgb)
    rows.sort(key=lambda r: (r['t'], r['l']))
    res['rows'] = rows
    acc = [b for b in res['buttons'] if b['kind'] == 'primary']
    rai = [b for b in res['buttons'] if b['kind'] == 'secondary']
    all_inside = all(b['inside_modal'] for b in res['buttons'])
    res['flags'] = dict(modal_found=True, accent=len(acc), raised=len(rai),
                        all_buttons_inside=all_inside,
                        ok=all_inside and len(acc) >= expect_accent and len(rai) >= expect_raised)
    return res


def modal_text_lines(res):
    return [r['text'] for r in res['rows']]


def row_texts(res):
    return [r['text'] for r in res['rows']]


def click_xy(x, y, settle=0.7):
    xdo('mousemove', int(x), int(y))
    time.sleep(0.15)
    xdo('click', '1')
    time.sleep(settle)


def click_win(b, settle=0.7):
    """Click centre of a window-relative rect."""
    click_xy(GEOM['X'] + (b['l'] + b['r']) / 2, GEOM['Y'] + (b['t'] + b['b']) / 2, settle=settle)


def fill_field_at(rect, text):
    click_win(rect)
    xdo('key', '--clearmodifiers', 'ctrl+a')
    time.sleep(0.2)
    xdo('key', '--clearmodifiers', 'BackSpace')
    time.sleep(0.2)
    xdo('type', '--delay', 4, text)
    time.sleep(0.3)


def find_image_field(im, mroot):
    """The `Image file` TextEdit: egui paints TextEdit backgrounds with
    theme::VIEWPORT_BG (18,21,26); the Image file field is the only wide
    edit (~250 px) in the dialog body (the five numeric fields are 90 px)."""
    comps = color_components(im, (18, 21, 26), 2,
                             (mroot['l'] + 2, mroot['t'] + 2, mroot['r'] - 2, mroot['b'] - 2),
                             min_w=180, max_w=330, min_h=22, max_h=36, fill_ratio=0.8)
    if not comps:
        return None
    return min(comps, key=lambda c: c['t'])


def find_edit_near(im, modal_root, label_root):
    """RAISED text-edit rect (30 px tall, >= 150 px wide) on the label's row."""
    reg = (modal_root['l'] + 2, int(label_root['t']) - 8, modal_root['r'] - 2, int(label_root['b']) + 8)
    comps = color_components(im, RAISED, 3, reg, min_w=120, max_w=420, min_h=22, max_h=34)
    if not comps:
        return None
    c = min(comps, key=lambda c: abs(c['l'] - label_root['r']))
    return c


def ensure_png():
    PNG.parent.mkdir(parents=True, exist_ok=True)
    if not PNG.is_file():
        w = h = 8
        im = Image.new('L', (w, h))
        px = im.load()
        for y in range(h):
            for x in range(w):
                px[x, y] = 40 + x * 25 + y * 3
        im.save(PNG)
    return PNG


# ---------------------------------------------------------------------------
# Menu helper (baseline existing dialog)
# ---------------------------------------------------------------------------
def menu_click(menu, item_prefixes, name):
    g = GEOM
    for _attempt in range(3):
        img = shot('_tmp_before_menu')
        rows = ocr_lines(img, region=(g['X'], g['Y'] + 2, g['X'] + 520, g['Y'] + 44), scale=2)
        mt = find_word(rows, [menu.lower()], min_conf=-1)
        if not mt:
            time.sleep(0.4)
            continue
        mx, my = mt['cx'], mt['cy']
        click_xy(mx, my, 0.7)
        img2 = shot('_tmp_menu_open')
        rows2 = ocr_lines(img2, region=(mx - 80, my + 8, mx + 360, my + 560), scale=2)
        it = find_token(rows2, item_prefixes, min_conf=-1) or find_word(rows2, item_prefixes, min_conf=-1)
        if it:
            ix = it['l'] + min(it['w'], 90) / 2
            iy = it['cy']
            click_xy(ix, iy, 0.9)
            return True
        xdo('key', '--clearmodifiers', 'Escape')
        time.sleep(0.4)
    log(f'!! {name}: menu {menu} item {item_prefixes} not found')
    return False


# ---------------------------------------------------------------------------
# Phases
# ---------------------------------------------------------------------------
LITHO_LABEL_HINT = 'lithoph'


def card_capture(size, name, results, tag):
    launch(size, tag)
    img = shot(f'{name}_start_card')
    an = analyze_card(img)
    results['captures'][f'{name}_start_card'] = an
    log(f'[{name}] start card: card={an["card"]} flags={an["flags"]}')
    log(f'[{name}] rows: ' + ' | '.join(r['text'] for r in an['rows']))
    return an


def phase_baseline(results):
    for size in [(1280, 800), (960, 600)]:
        name = f'{size[0]}x{size[1]}'
        card = card_capture(size, name, results, f'{name}_card')
        # existing Modify > Image to Lithophane… dialog
        launch(size, f'{name}_menu')
        ok = menu_click('Modify', ['image'], 'lithophane-menu')
        time.sleep(0.5)
        img = shot(f'{name}_existing_lithophane_dialog')
        res = analyze_modal_shot(img, expect_accent=1, expect_raised=1)
        results['captures'][f'{name}_existing_lithophane_dialog'] = res
        log(f'[{name}] existing dialog opened={ok} modal={res["modal"]} flags={res["flags"]}')
        log(f'[{name}] dialog text: ' + ' | '.join(modal_text_lines(res)))
        # baseline finding summary: the start card has no lithophane entry
        results['baseline_finding_f12_1'] = dict(
            size=name, card_no_lithophane_entry=(not card['has_lithophane_text'] and not card['has_lithophane_button']),
            accent_buttons=card['flags'].get('accent_buttons'), secondary_buttons=card['flags'].get('secondary_buttons'),
            existing_dialog_reachable=bool(ok and res['flags'].get('modal_found')),
            existing_dialog_buttons_inside=res['flags'].get('all_buttons_inside'))
        close_app()


def phase_after(results):
    png = ensure_png()
    png_s = str(png)
    for size in [(1280, 800), (960, 600)]:
        name = f'{size[0]}x{size[1]}'
        # --- 1. start card with the new entry + tooltip ---
        card = card_capture(size, name, results, f'{name}_card')
        entry = card.get('entry_button')
        if entry:
            # hover -> tooltip: move once and let the pointer rest (egui shows
            # the tooltip after ~0.5 s without pointer movement)
            cx = int(GEOM['X'] + (entry['l'] + entry['r']) / 2)
            cy = int(GEOM['Y'] + (entry['t'] + entry['b']) / 2)
            xdo('mousemove', cx, cy)
            time.sleep(1.4)
            tip_img = shot(f'{name}_entry_tooltip')
            treg = (cx - 280, cy + 10, cx + 280, cy + 110)
            tip_lines = ocr_lines(tip_img, region=treg, scale=2)
            results['captures'][f'{name}_entry_tooltip'] = dict(
                shot=tip_img.name, hover=dict(x=entry['l'], y=entry['t'], w=entry['w'], h=entry['h']),
                ocr_region_root=list(treg),
                ocr_lithophane_or_image=[t['text'] for t in tip_lines if any(k in t['norm'] for k in ('lithoph', 'png', 'image'))],
                all_lines=[t['text'] for t in tip_lines])
            log(f'[{name}] tooltip lines: {results["captures"][f"{name}_entry_tooltip"]["ocr_lithophane_or_image"]}')
            # pointer click entry -> dialog
            click_win(entry, settle=1.0)
        else:
            log(f'[{name}] !! no lithophane entry button found on the start card')
        # --- 2. dialog open ---
        img = shot(f'{name}_from_card_dialog')
        dlg = analyze_modal_shot(img, expect_accent=1, expect_raised=1)
        results['captures'][f'{name}_from_card_dialog'] = dlg
        log(f'[{name}] dialog from card: modal={dlg["modal"]} flags={dlg["flags"]}')
        log(f'[{name}] dialog text: ' + ' | '.join(modal_text_lines(dlg)))
        # --- 3. Cancel -> card back, scene empty ---
        cancel = None
        if dlg['modal']:
            mroot = dict(l=dlg['modal']['l'] + GEOM['X'], t=dlg['modal']['t'] + GEOM['Y'],
                         r=dlg['modal']['r'] + GEOM['X'], b=dlg['modal']['b'] + GEOM['Y'],
                         w=dlg['modal']['w'], h=dlg['modal']['h'])
            im = Image.open(img).convert('RGB')
            # Cancel is the bottom-most secondary fill in the dialog footer
            # (Browse… sits in the body, above it).
            sec = [b for b in modal_buttons(im, mroot)
                   if b['kind'] == 'secondary' and b['w'] <= 120 and b['inside_modal']]
            if sec:
                cancel = rel(max(sec, key=lambda b: b['b']))
        if cancel:
            click_win(cancel, settle=0.9)
        else:
            log(f'[{name}] !! no Cancel button found in dialog')
        img = shot(f'{name}_after_cancel')
        after_cancel = analyze_card(img)
        after_cancel_card = after_cancel['flags'].get('card_found') and after_cancel['has_lithophane_text']
        im = Image.open(img).convert('RGB')
        modal_after_cancel = detect_modal(im)
        results['captures'][f'{name}_after_cancel'] = dict(
            shot=img.name, card_found=after_cancel['flags'].get('card_found'),
            start_model_present=any('startamodel' in r['norm'] for r in after_cancel['rows']),
            lithophane_entry_present=after_cancel['has_lithophane_text'] or after_cancel['has_lithophane_button'],
            modal_absent=(modal_after_cancel is None), flags=after_cancel['flags'])
        log(f'[{name}] after cancel: card_found={after_cancel["flags"].get("card_found")} '
            f'start_model={results["captures"][f"{name}_after_cancel"]["start_model_present"]} '
            f'entry={results["captures"][f"{name}_after_cancel"]["lithophane_entry_present"]} '
            f'modal_absent={modal_after_cancel is None}')
        # --- 4. entry -> dialog -> type PNG -> Create -> object, card gone ---
        entry2 = after_cancel.get('entry_button')
        if entry2:
            click_win(entry2, settle=1.0)
        img = shot(f'{name}_create_dialog')
        dlg2 = analyze_modal_shot(img, expect_accent=1, expect_raised=1)
        results['captures'][f'{name}_create_dialog'] = dlg2
        if dlg2['modal']:
            im = Image.open(img).convert('RGB')
            mroot = dict(l=dlg2['modal']['l'] + GEOM['X'], t=dlg2['modal']['t'] + GEOM['Y'],
                         r=dlg2['modal']['r'] + GEOM['X'], b=dlg2['modal']['b'] + GEOM['Y'],
                         w=dlg2['modal']['w'], h=dlg2['modal']['h'])
            edit = find_image_field(im, mroot)
            if edit:
                fill_field_at(rel(edit), png_s)
            else:
                log(f'[{name}] !! Image file edit field not found')
            prim = [b for b in dlg2['buttons'] if b['kind'] == 'primary']
            if prim:
                click_win(prim[0], settle=0.4)
            else:
                log(f'[{name}] !! no primary button in lithophane dialog')
            # wait for the object (async creation may take a moment)
            done = False
            for _ in range(40):
                time.sleep(0.5)
                probe = shot(f'{name}_after_create')
                im2 = Image.open(probe).convert('RGB')
                if detect_modal(im2) is None:
                    done = True
                    break
            time.sleep(0.8)
            img = shot(f'{name}_after_create')
        else:
            img = shot(f'{name}_after_create')
        im = Image.open(img).convert('RGB')
        card_after = analyze_card(img) if detect_modal(im) is None else dict(rows=[], flags={}, has_lithophane_text=False, has_lithophane_button=False)
        full_rows = ocr_lines(img, region=(GEOM['X'], GEOM['Y'] + 30, GEOM['X'] + 300, GEOM['Y'] + 420), scale=2)
        panel_txt = [r['text'] for r in full_rows]
        status_rows = ocr_lines(img, region=(GEOM['X'], GEOM['Y'] + GEOM['H'] - 60, GEOM['X'] + GEOM['W'], GEOM['Y'] + GEOM['H']), scale=2)
        status_txt = [r['text'] for r in status_rows]
        results['captures'][f'{name}_after_create'] = dict(
            shot=img.name, dialog_closed=(detect_modal(im) is None),
            card_present=bool(card_after['flags'].get('card_found')),
            start_model_present=any('startamodel' in r['norm'] for r in card_after['rows']),
            objects_panel_text=panel_txt,
            lithophane_in_objects=any('lithoph' in re.sub(r'[^a-z]', '', t.lower()) for t in panel_txt),
            status_text=status_txt,
            status_has_lithophane=any('lithoph' in re.sub(r'[^a-z]', '', t.lower()) for t in status_txt))
        log(f'[{name}] after create: dialog_closed={results["captures"][f"{name}_after_create"]["dialog_closed"]} '
            f'card_present={results["captures"][f"{name}_after_create"]["card_present"]} '
            f'objects={panel_txt} status={status_txt}')

        # --- 5. bad image path -> inline error, dialog open, footer inside modal ---
        launch(size, f'{name}_err')
        img0 = shot('_tmp_err_card')
        an0 = analyze_card(img0)
        e0 = an0.get('entry_button')
        if e0:
            click_win(e0, settle=1.0)
        img = shot('_tmp_err_dialog')
        d0 = analyze_modal_shot(img, expect_accent=1, expect_raised=1)
        if d0['modal']:
            im = Image.open(img).convert('RGB')
            mroot = dict(l=d0['modal']['l'] + GEOM['X'], t=d0['modal']['t'] + GEOM['Y'],
                         r=d0['modal']['r'] + GEOM['X'], b=d0['modal']['b'] + GEOM['Y'],
                         w=d0['modal']['w'], h=d0['modal']['h'])
            edit = find_image_field(im, mroot)
            bad = '/nonexistent/missing-lithophane.png'
            if edit:
                fill_field_at(rel(edit), bad)
            prim = [b for b in d0['buttons'] if b['kind'] == 'primary']
            if prim:
                click_win(prim[0], settle=0.9)
        img = shot(f'{name}_error_dialog')
        err = analyze_modal_shot(img, expect_accent=1, expect_raised=1)
        err_lines = modal_text_lines(err)
        err_has = any(('cannotreadimage' in r['norm'] or 'nosuchfile' in r['norm'] or 'readimage' in r['norm']) for r in err['rows'])
        results['captures'][f'{name}_error_dialog'] = dict(
            shot=img.name, modal=err['modal'], flags=err['flags'], rows=err_lines,
            inline_error_present=err_has,
            footer_inside_modal=all(b['inside_modal'] for b in err['buttons']) if err['buttons'] else False,
            buttons=[dict(kind=b['kind'], l=b['l'], t=b['t'], r=b['r'], b=b['b'], w=b['w'], h=b['h'],
                          inside_modal=b['inside_modal']) for b in err['buttons']])
        log(f'[{name}] error dialog: inline_error={err_has} flags={err["flags"]} text={err_lines}')
        close_app()


def main():
    global OUT, SHOTS, APP, S
    ap = argparse.ArgumentParser()
    ap.add_argument('--phase', choices=['baseline', 'after'], required=True)
    ap.add_argument('--app', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--scratch', default=str(S))
    args = ap.parse_args()
    S = Path(args.scratch)
    OUT = Path(args.out)
    if not OUT.is_absolute():
        OUT = Path.cwd() / OUT
    OUT.mkdir(parents=True, exist_ok=True)
    SHOTS = OUT
    APP = str(Path(args.app).resolve())
    results = dict(schema='fettle.verify.fix12_real_pointer/1', phase=args.phase,
                   app=APP, app_sha256=hashlib.sha256(Path(APP).read_bytes()).hexdigest(),
                   method='xdotool real pointer on :20; painted-colour frames/buttons; tesseract OCR (2x crop)',
                   atspi='unavailable on the bot desktop (same as phase3-fix11)',
                   captures={})
    try:
        if args.phase == 'baseline':
            phase_baseline(results)
        else:
            phase_after(results)
    finally:
        close_app()
        (OUT / 'real_pointer.json').write_text(json.dumps(results, indent=1) + '\n')
        (OUT / 'capture.log').write_text('\n'.join(LOG) + '\n')
        log('DONE', OUT / 'real_pointer.json')


if __name__ == '__main__':
    main()
