#!/usr/bin/env python3
"""phase3-fix11 after-fix real-pointer extras at code pin 2e6eb44:
(a) 1280x800 Cut Custom (recapture: previous OCR click missed Custom),
(b) tall Emboss error at 960x600: scroll body (wheel) -> footer fixed, body moves,
(c) resize 1280x800 -> 960x600 with Emboss open -> footer visible at both."""
import json, sys, time
from pathlib import Path
from PIL import Image
import capture_real as cr
OUT = Path('/home/sheppe/.hermes/cache/scratch/fettle-fix11/tester/ui_shots_after')
OUT.mkdir(parents=True, exist_ok=True)
res = {}

def analyze_file(p, a, r, d=0):
    return cr.analyze(p, expect_accent=a, expect_raised=r, expect_danger=d)

# (a) Cut Custom at 1280
app = cr.App((1280, 800), 'cu')
app.launch(cr.BOX_SCENE)
app.select_first()
ok = app.menu_click('Modify', ['cut'], 'cut')
time.sleep(0.5)
img = cr.shot('_cu_menu_ready')
# click the `Custom` radio with upscaled OCR inside the modal
im = Image.open(img).convert('RGB'); m = cr.detect_modal(im)
toks = cr.ocr_rows_scaled(img, (m['l'], m['t'], m['r'], m['b']), 2)
it = cr.find_token(toks, ['custom'], min_conf=0)
clicked = False
if it:
    cr.xdo('mousemove', it['x'] + min(it['w'], 80) // 2, it['y'] + min(it['h'], 14) // 2, 'click', '1')
    time.sleep(0.6); clicked = True
p = cr.shot('1280x800_cut_custom')
an = analyze_file(p, 1, 1); an['shot'] = p.name; an['custom_clicked'] = clicked
res['cut_custom_1280'] = an
app.close()

# (b) tall emboss error 960: scroll proof
app = cr.App((960, 600), 'sc')
app.launch(cr.BOX_SCENE)
app.select_first()
app.menu_click('Modify', ['emboss'], 'emboss'); time.sleep(0.5)
app.type_text('HELLO')
cr.xdo('key', '--clearmodifiers', 'Tab'); time.sleep(0.3)
cr.xdo('key', '--clearmodifiers', 'ctrl+a'); time.sleep(0.2)
app.type_text('/nonexistent/' + 'x' * 1200 + '/font.ttf')
app.click_primary('apply'); time.sleep(0.9)
p0 = cr.shot('960x600_tall_error_before_scroll')
im = Image.open(p0).convert('RGB'); m = cr.detect_modal(im)
before = analyze_file(p0, 1, 1); before['shot'] = p0.name
rows0 = cr.ocr_rows(p0)
# pointer into body centre, wheel down
cx, cy = m['l'] + m['w'] // 2, m['t'] + 150
cr.xdo('mousemove', cx, cy)
for _ in range(6):
    cr.xdo('click', '5'); time.sleep(0.08)
time.sleep(0.6)
p1 = cr.shot('960x600_tall_error_after_scroll')
after = analyze_file(p1, 1, 1); after['shot'] = p1.name
rows1 = cr.ocr_rows(p1)
def err_y(rows):
    ys = [r['y'] for r in rows if 'cannot' in r['norm'] or 'read' in r['norm'] and 30 < r['y'] < 600]
    return min(ys) if ys else None
res['tall_scroll'] = dict(before=before, after=after,
                          error_y_before=err_y(rows0), error_y_after=err_y(rows1),
                          modal_before=before['modal'], modal_after=after['modal'])
app.close()

# (c) resize with Emboss open: 1280x800 -> 960x600
app = cr.App((1280, 800), 'rs')
app.launch(cr.BOX_SCENE)
app.select_first()
app.menu_click('Modify', ['emboss'], 'emboss'); time.sleep(0.5)
p0 = cr.shot('1280x800_resize_before')
a0 = analyze_file(p0, 1, 1); a0['shot'] = p0.name
cr.xdo('windowsize', app.wid, 960, 600); time.sleep(1.0)
app.refresh_geom()
p1 = cr.shot('960x600_resize_after')
a1 = analyze_file(p1, 1, 1); a1['shot'] = p1.name
res['resize'] = dict(before=a0, after=a1)
app.close()

(OUT / 'extras.json').write_text(json.dumps(res, indent=1))
for k, v in res.items():
    if k == 'tall_scroll':
        print('tall_scroll: before ok', v['before']['flags'].get('ok'), 'after ok', v['after']['flags'].get('ok'),
              'modal_h', v['modal_before']['h'], v['modal_after']['h'],
              'error_y', v['error_y_before'], '->', v['error_y_after'])
    elif k == 'resize':
        print('resize: 1280 ok', v['before']['flags'].get('ok'), 'modal', v['before']['modal']['w'], v['before']['modal']['h'],
              '| 960 ok', v['after']['flags'].get('ok'), 'modal', v['after']['modal']['w'], v['after']['modal']['h'])
    else:
        print('cut_custom_1280: ok', v['flags'].get('ok'), 'modal_h', v['modal']['h'], 'acc', v['flags'].get('accent_all'), 'clicked', v.get('custom_clicked'))
