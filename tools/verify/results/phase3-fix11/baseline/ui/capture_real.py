#!/usr/bin/env python3
"""phase3-fix11 real-pointer baseline capture on :20 (pinned 40e4a01 app).

Opens every reachable dialog at 1280x800 and 960x600 via xdotool menus,
captures full-root screenshots, and measures the modal frame + action-button
pixel boxes (no AT-SPI on the bot desktop: the dialog frame is the only
PANEL_BG+BORDER rect, primary buttons are ACCENT-filled, secondary buttons
RAISED-filled, Discard DANGER-filled).
"""
import json
import os
import re
import subprocess
import sys
import time
from collections import deque
from pathlib import Path

from PIL import Image

S = Path('/home/sheppe/.hermes/cache/scratch/fettle-fix11')
T = S / 'tester'
APP = T / 'pin/bin/fettle-app'
BOX_SCENE = T / 'real/box/scene.fettle'
WARN_SCENE = T / 'real/warn/warn_scene.fettle'
CUBE = T / 'real/box/cube.stl'
HOLey = T / 'real/holey.stl'
SHOTS = T / 'ui_shots'
LOG = []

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


def log(*a):
    msg = ' '.join(str(x) for x in a)
    LOG.append(msg)
    print(msg, flush=True)


def run(cmd, timeout=30):
    return subprocess.run([str(c) for c in cmd], env=ENV, capture_output=True, text=True, timeout=timeout)


def xdo(*args):
    return run(['xdotool', *args])


def shot(name):
    SHOTS.mkdir(parents=True, exist_ok=True)
    p = SHOTS / (name + '.png')
    run(['import', '-display', ':20', '-window', 'root', str(p)])
    return p


def ocr_rows(path):
    p = run(['tesseract', str(path), 'stdout', '-l', 'deu', 'tsv'])
    rows = []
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
        rows.append(dict(text=txt, norm=re.sub(r'[^a-z0-9]', '', txt.lower()),
                         x=int(f[6]), y=int(f[7]), w=int(f[8]), h=int(f[9]), conf=conf))
    return rows


def ocr_rows_scaled(path, region, scale=2):
    """OCR a crop of the screenshot upscaled (small menu text reads reliably at 2x)."""
    x0, y0, x1, y1 = [int(v) for v in region]
    im = Image.open(path).convert('RGB')
    W, H = im.size
    x0, y0 = max(0, x0), max(0, y0)
    x1, y1 = min(W, x1), min(H, y1)
    crop = im.crop((x0, y0, x1, y1))
    crop = crop.resize((crop.width * scale, crop.height * scale), Image.LANCZOS)
    tmp = SHOTS / '_occ.png'
    crop.save(tmp)
    p = run(['tesseract', str(tmp), 'stdout', '-l', 'deu', 'tsv'])
    rows = []
    for line in p.stdout.splitlines()[1:]:
        f = line.split('	')
        if len(f) < 12:
            continue
        txt = f[11].strip()
        if not txt:
            continue
        try:
            conf = float(f[10])
        except ValueError:
            conf = -1.0
        rows.append(dict(text=txt, norm=re.sub(r'[^a-z0-9]', '', txt.lower()),
                         x=x0 + int(f[6]) // scale, y=y0 + int(f[7]) // scale,
                         w=int(f[8]) // scale, h=int(f[9]) // scale, conf=conf))
    return rows


def find_token(rows, prefixes, region=None, min_conf=20):
    x0, y0, x1, y1 = region if region else (0, 0, 99999, 99999)
    best = None
    for r in rows:
        if r['conf'] < min_conf:
            continue
        cx, cy = r['x'] + r['w'] / 2, r['y'] + r['h'] / 2
        if not (x0 <= cx <= x1 and y0 <= cy <= y1):
            continue
        for pre in prefixes:
            if r['norm'].startswith(pre) and len(r['norm']) >= max(2, len(pre) - 1):
                score = len(pre)
                if best is None or score > best[0]:
                    best = (score, r)
    return best[1] if best else None


class App:
    def __init__(self, size, tag):
        self.size = size
        self.tag = tag
        self.proc = None
        self.wid = None
        self.geom = None

    def launch(self, open_path=None, dialog_paths=None):
        run(['pkill', '-x', 'fettle-app'])
        time.sleep(0.8)
        args = [str(APP)]
        if open_path:
            args += ['--open', str(open_path)]
        for d in (dialog_paths or []):
            args += ['--dialog-path', str(d)]
        self.proc = subprocess.Popen(args, env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        wid = None
        for _ in range(50):
            r = xdo('search', '--pid', self.proc.pid)
            ids = [x for x in r.stdout.split() if x.strip()]
            if ids:
                wid = ids[0]
                break
            time.sleep(0.3)
        if not wid:
            raise RuntimeError('no window')
        self.wid = wid
        time.sleep(2.8)
        self.refresh_geom()
        xdo('windowactivate', '--sync', wid)
        time.sleep(0.3)
        self.xdo_move(1200, 760)
        if self.size != (1280, 800):
            xdo('windowsize', wid, *self.size)
            time.sleep(0.7)
            self.refresh_geom()
            xdo('windowactivate', '--sync', wid)
            time.sleep(0.3)

    def refresh_geom(self):
        r = xdo('getwindowgeometry', '--shell', self.wid)
        g = {}
        for line in r.stdout.splitlines():
            if '=' in line:
                k, v = line.split('=', 1)
                try:
                    g[k] = int(v.strip())
                except ValueError:
                    pass
        self.geom = g

    def xdo_move(self, rx, ry):
        g = self.geom
        xdo('mousemove', g['X'] + rx, g['Y'] + ry)

    def close(self):
        run(['pkill', '-x', 'fettle-app'])
        time.sleep(0.7)

    def ctrl_a(self):
        xdo('key', '--clearmodifiers', 'ctrl+a')
        time.sleep(0.3)

    def select_first(self, names=('box', 'holey')):
        """Click the first Objects-panel row whose OCR token matches a name."""
        g = self.geom
        img = shot('_tmp_sel')
        rows = ocr_rows(img)
        it = find_token(rows, list(names), region=(g['X'], g['Y'] + 120, g['X'] + 236, g['Y'] + 380), min_conf=0)
        if not it:
            log('!! no object row found for', names)
            return False
        xdo('mousemove', it['x'] + it['w'] // 2, it['y'] + it['h'] // 2, 'click', '1')
        time.sleep(0.4)
        return True

    def esc(self):
        xdo('key', '--clearmodifiers', 'Escape')
        time.sleep(0.5)

    def menu_click(self, menu, item_prefixes, name):
        g = self.geom
        for attempt in range(3):
            img = shot('_tmp_before_menu')
            rows = ocr_rows(img)
            mt = find_token(rows, [menu.lower()], region=(g['X'], g['Y'] + 2, g['X'] + 420, g['Y'] + 42), min_conf=0)
            if not mt:
                time.sleep(0.4)
                continue
            mx, my = mt['x'] + mt['w'] // 2, mt['y'] + mt['h'] // 2
            xdo('mousemove', mx, my, 'click', '1')
            time.sleep(0.7)
            img2 = shot('_tmp_menu_open')
            rows2 = ocr_rows_scaled(img2, (mx - 70, my + 12, mx + 340, my + 470), 2)
            it = find_token(rows2, item_prefixes, region=(mx - 60, my + 10, mx + 330, my + 520), min_conf=0)
            if it:
                ix = it['x'] + min(it['w'], 80) // 2
                iy = it['y'] + min(it['h'], 14) // 2
                xdo('mousemove', ix, iy, 'click', '1')
                time.sleep(0.9)
                return True
            # Positional fallback for the OCR-blind `Cut…` row (Modify menu):
            # the row sits between `Repair` (above) and `Hollow…` (below).
            if any(p == 'cut' for p in item_prefixes):
                rep = find_token(rows2, ['repair'], region=(mx - 70, my + 10, mx + 330, my + 520), min_conf=0)
                hol = find_token(rows2, ['hollow'], region=(mx - 70, my + 10, mx + 330, my + 520), min_conf=0)
                if rep and hol:
                    ix = rep['x'] + min(rep['w'], 80) // 2
                    iy = (rep['y'] + rep['h'] + hol['y']) // 2
                    xdo('mousemove', ix, iy, 'click', '1')
                    time.sleep(0.9)
                    return True
            self.esc()
            time.sleep(0.3)
        log(f'!! {name}: menu {menu} item {item_prefixes} not found after retries')
        return False

    def click_primary(self, name):
        """Click the centre of the accent (primary) button in the modal."""
        img = shot('_tmp_primary')
        im = Image.open(img).convert('RGB')
        m = detect_modal(im)
        if not m:
            log(f'!! {name}: no modal for primary click')
            return False
        reg = (m['l'] + 2, m['t'] + 2, m['r'] - 2, m['b'] - 2)
        acc = color_components(im, ACCENT, 16, reg)
        if not acc:
            log(f'!! {name}: no accent button in modal')
            return False
        c = max(acc, key=lambda x: x['w'] * x['h'])
        xdo('mousemove', (c['l'] + c['r']) // 2, (c['t'] + c['b']) // 2, 'click', '1')
        time.sleep(0.5)
        return True

    def click_text(self, prefixes, name, region=None, dx=0, dy=0, min_conf=0):
        img = shot('_tmp_click')
        rows = ocr_rows(img)
        it = find_token(rows, prefixes, region=region, min_conf=min_conf)
        if not it:
            log(f'!! {name}: text {prefixes} not found')
            return False
        cx = it['x'] + min(it['w'], 120) // 2 + dx
        cy = it['y'] + min(it['h'], 14) // 2 + dy
        xdo('mousemove', cx, cy, 'click', '1')
        time.sleep(0.4)
        return True

    def type_text(self, txt, delay=6):
        xdo('type', '--delay', delay, txt)
        time.sleep(0.3)


# ---------------- pixel analysis ----------------
def near(c, t, tol):
    return abs(c[0] - t[0]) <= tol and abs(c[1] - t[1]) <= tol and abs(c[2] - t[2]) <= tol


def detect_modal(im):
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


def color_components(im, target, tol, region, min_w=40, max_w=340, min_h=20, max_h=44):
    x0, y0, x1, y1 = region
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
                if a < minx: minx = a
                if a > maxx: maxx = a
                if b < miny: miny = b
                if b > maxy: maxy = b
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    na, nb = a + dx, b + dy
                    if na < x0 or na > x1 or nb < y0 or nb > y1 or (na, nb) in seen:
                        continue
                    if near(px[na, nb], target, tol):
                        seen.add((na, nb))
                        q.append((na, nb))
            w = maxx - minx + 1
            h = maxy - miny + 1
            if min_w <= w <= max_w and min_h <= h <= max_h and n >= 0.55 * w * h:
                out.append(dict(l=minx, t=miny, r=maxx, b=maxy, w=w, h=h))
    return out


def analyze(path, expect_accent=0, expect_raised=0, expect_danger=0):
    im = Image.open(path).convert('RGB')
    modal = detect_modal(im)
    res = dict(file=path.name, modal=modal, buttons=[], flags={})
    if not modal:
        res['flags'] = dict(modal_found=False, ok=False)
        return res
    reg = (modal['l'] + 2, modal['t'] + 2, modal['r'] - 2, modal['b'] - 2)
    acc = color_components(im, ACCENT, 16, reg)
    rai = color_components(im, RAISED, 3, reg)
    dan = color_components(im, DANGER, 14, reg)
    for c in acc:
        res['buttons'].append(dict(kind='primary', **c))
    for c in rai:
        res['buttons'].append(dict(kind='secondary', **c))
    for c in dan:
        res['buttons'].append(dict(kind='danger', **c))
    # inside flags: use nominal 32 px button height from the detected top edge
    all_inside = True
    for b in res['buttons']:
        bb = b['b']
        nb = max(bb, b['t'] + 31)
        b['inside_modal'] = (b['l'] >= modal['l'] and b['r'] <= modal['r']
                             and b['t'] >= modal['t'] and nb <= modal['b'])
        all_inside &= b['inside_modal']
    # Painted fill height: a full 32 px button paints >= 31 rows of its fill
    # colour; a button clipped by the body ScrollArea viewport paints 23-29
    # rows (UX R1 baseline); TextEdit backgrounds are RAISED too but only 30
    # px tall (74-75 px wide) and are excluded by the h >= 31 rule.
    def btn_like(comps):
        return [c for c in comps if c['h'] >= 31]
    acc_b, rai_b, dan_b = btn_like(acc), btn_like(rai), btn_like(dan)
    counts_ok = (len(acc_b) >= expect_accent and len(rai_b) >= expect_raised
                 and len(dan_b) >= expect_danger)
    clipped = not counts_ok
    # inside flags for fully-painted buttons
    for c in acc_b + rai_b + dan_b:
        c['inside_modal'] = (c['l'] >= modal['l'] and c['r'] <= modal['r']
                             and c['t'] >= modal['t'] and c['b'] <= modal['b'])
        all_inside &= c['inside_modal']
    res['flags'] = dict(modal_found=True, all_buttons_inside=all_inside, counts_ok=counts_ok,
                        accent=len(acc_b), raised=len(rai_b), danger=len(dan_b),
                        accent_all=[c['h'] for c in acc], raised_all=[c['h'] for c in rai],
                        clipped=clipped, ok=all_inside and counts_ok)
    return res


def capture_size(size, results):
    W, H = size
    stag = f'{W}x{H}'

    def sh(name, expect=(), **kw):
        p = shot(f'{stag}_{name}')
        an = analyze(p, **kw)
        an['shot'] = f'{stag}_{name}.png'
        results.append(an)
        log(f'   shot {stag}_{name}: modal={an.get("modal")} flags={an.get("flags")}')
        return an

    # --- (1) box scene: most dialogs ---
    log(f'== {stag}: box scene')
    app = App(size, 'box')
    app.launch(BOX_SCENE)
    app.xdo_move(640, 400)
    app.select_first()
    app.menu_click('File', ['export'], 'export')
    sh('export', expect_accent=1, expect_raised=1)
    app.esc()
    app.select_first()
    def do_dialog(menu, prefixes, name):
        for _attempt in range(3):
            if not app.menu_click(menu, prefixes, name):
                app.esc()
                app.select_first()
                continue
            time.sleep(0.5)
            pr = shot('_tmp_probe')
            if detect_modal(Image.open(pr).convert('RGB')):
                return True
            app.esc()
            app.select_first()
        return False

    for name, menu, item, prefixes in [
        ('cut', 'Modify', 'Cut…', ['cut']),
        ('hollow', 'Modify', 'Hollow…', ['hollow']),
        ('simplify', 'Modify', 'Simplify…', ['simplify']),
        ('emboss', 'Modify', 'Emboss…', ['emboss']),
        ('lithophane', 'Modify', 'Image to Lithophane…', ['image']),
    ]:
        if do_dialog(menu, prefixes, name):
            if name == 'cut':
                sh('cut', expect_accent=1, expect_raised=1)
                app.click_text(['custom'], 'cut-custom', min_conf=10)
                time.sleep(0.4)
                sh('cut_custom', expect_accent=1, expect_raised=1)
            elif name == 'emboss':
                sh('emboss', expect_accent=1, expect_raised=1)
                # error state: Text field is auto-focused (focus_first) -> type
                # HELLO; Tab -> Font file field -> select all -> long bad path;
                # click the primary (accent) button -> inline error appears.
                app.type_text('HELLO')
                xdo('key', '--clearmodifiers', 'Tab')
                time.sleep(0.3)
                xdo('key', '--clearmodifiers', 'ctrl+a')
                time.sleep(0.2)
                app.type_text('/nonexistent/' + 'x' * 500 + '/font.ttf')
                app.click_primary('emboss-apply')
                time.sleep(0.9)
                sh('emboss_error', expect_accent=1, expect_raised=1)
            else:
                sh(name, expect_accent=1, expect_raised=1)
            app.esc()
            app.select_first()
        time.sleep(0.2)
    app.menu_click('Edit', ['preferences'], 'preferences')
    sh('preferences', expect_accent=1, expect_raised=1)
    app.esc()
    app.select_first()
    app.menu_click('Help', ['about'], 'about')
    sh('about', expect_accent=1)
    app.esc()
    app.select_first()
    app.menu_click('Help', ['keyboard'], 'kbdshortcuts')
    sh('kbdshortcuts', expect_accent=1)
    app.esc()
    # Save changes: Add Box (dirty) -> File New
    app.menu_click('Add', ['box'], 'add-box')
    time.sleep(0.6)
    app.menu_click('File', ['new'], 'file-new')
    sh('savechanges', expect_accent=1, expect_raised=1, expect_danger=1)
    app.esc()
    app.close()

    # --- (2) warning scene: export warning + repair report ---
    log(f'== {stag}: warn scene')
    app = App(size, 'warn')
    app.launch(WARN_SCENE)
    app.xdo_move(640, 400)
    app.select_first()
    if app.menu_click('File', ['export'], 'exportwarn'):
        sh('exportwarn', expect_accent=1, expect_raised=2)
        app.esc()
    if app.menu_click('Modify', ['repair'], 'repair'):
        time.sleep(2.2)
        sh('repairreport', expect_accent=1)
        app.esc()
    app.close()

    # --- (3) import STL dialog: toolbar Import -> native GTK open dialog
    # (rfd) driven by keyboard (Ctrl+L, path, Enter) -> Import STL — units ---
    log(f'== {stag}: import dialog')
    app = App(size, 'import')
    app.launch(BOX_SCENE)
    g = app.geom
    clicked = app.click_text(['import'], 'toolbar-import', region=(g['X'], g['Y'] + 40, g['X'] + 400, g['Y'] + 80))
    if not clicked:
        log('!! toolbar import not found')
    time.sleep(2.2)
    xdo('key', '--clearmodifiers', 'ctrl+l')
    time.sleep(0.5)
    xdo('type', '--delay', '6', str(CUBE))
    time.sleep(0.5)
    xdo('key', '--clearmodifiers', 'Return')
    time.sleep(2.5)
    sh('importstl', expect_accent=1, expect_raised=1)
    app.esc()
    app.close()


def main():
    sizes = [(1280, 800), (960, 600)]
    results = []
    for sz in sizes:
        capture_size(sz, results)
    out = dict(app_sha=run(['sha256sum', APP]).stdout.split()[0], sizes=sizes, results=results)
    (T / 'ui_shots' / 'ui_table.json').write_text(json.dumps(out, indent=1))
    (T / 'ui_shots' / 'capture.log').write_text('\n'.join(LOG) + '\n')
    log('DONE')


if __name__ == '__main__':
    try:
        main()
    finally:
        run(['pkill', '-x', 'fettle-app'])
