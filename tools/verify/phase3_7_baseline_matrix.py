#!/usr/bin/env python3
"""Phase 3.7 P0-B baseline matrix runner (Python stdlib + tools/verify/check_mesh.py).

Runs every op x complex corpus cell through the release CLI (`fettle run`
scripts, `fettle repair`), verifies exported meshes independently with
check_mesh.py, and writes tools/verify/results/phase3-kernel/baseline.json
incrementally after every cell. Big outputs stay in scratch.
"""
import argparse
import json
import os
import subprocess
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RES = os.path.join(ROOT, 'tools/verify/results/phase3-kernel/baseline.json')
CORPUS = os.path.join(ROOT, 'tools/verify/results/phase3-kernel/corpus.json')
SCRATCH = os.path.expanduser('~/.hermes/cache/scratch/fettle-p37-matrix')
FONT = '/usr/share/fonts/TTF/DejaVuSans.ttf'
FIXTURES = ['large_creature', 'bumpy_noisy_3_888', 'thin_wall_40k',
            'high_genus_100k', 'multi_shell_80k', 'owlbear_repaired']
OPS = ['simplify', 'hollow', 'cut', 'emboss', 'lithophane', 'settle',
       'repair', 'deep_repair']
TIMEOUTS = {
    ('owlbear_repaired', 'simplify'): 420,
    ('owlbear_repaired', 'hollow'): 300,
    ('owlbear_repaired', 'cut'): 240,
    ('owlbear_repaired', 'settle'): 240,
    ('owlbear_repaired', 'repair'): 180,
    ('owlbear_repaired', 'deep_repair'): 240,
    ('owlbear_repaired', 'emboss'): 120,
    ('high_genus_100k', 'simplify'): 300,
    ('high_genus_100k', 'hollow'): 240,
    ('multi_shell_80k', 'hollow'): 240,
}


def load_corpus():
    d = json.load(open(CORPUS))
    return {f['name']: f for f in d['fixtures']}


def run_cmd(args, cwd, timeout):
    t0 = time.monotonic()
    try:
        p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, timeout=timeout)
        return {'exit': p.returncode, 'stdout': p.stdout, 'stderr': p.stderr,
                'wall_s': round(time.monotonic() - t0, 3), 'timeout': False}
    except subprocess.TimeoutExpired as e:
        def s(x):
            if x is None:
                return ''
            return x.decode() if isinstance(x, bytes) else x
        return {'exit': None, 'stdout': s(e.stdout), 'stderr': s(e.stderr),
                'wall_s': round(time.monotonic() - t0, 3), 'timeout': True}


def check_output(path):
    if not path or not os.path.isfile(path) or os.path.getsize(path) == 0:
        return None
    try:
        out = subprocess.check_output(['python3', os.path.join(ROOT, 'tools/verify/check_mesh.py'),
                                       path, '--json'], text=True, timeout=180)
        j = json.loads(out)
        return {
            'path': path, 'bytes': os.path.getsize(path),
            'triangles': j.get('triangles'), 'watertight': j.get('watertight'),
            'closed_manifold': j.get('closed_manifold'),
            'orientation_consistent': j.get('orientation_consistent'),
            'boundary_edges': j.get('boundary_edges'),
            'non_manifold_edges': j.get('non_manifold_edges'),
            'non_manifold_vertices': j.get('non_manifold_vertices'),
            'orientation_inconsistent_edges': j.get('orientation_inconsistent_edges'),
            'degenerate_triangles': j.get('degenerate_triangles'),
            'connected_components': j.get('connected_components'),
            'signed_volume': j.get('signed_volume'),
            'surface_area': j.get('surface_area'),
        }
    except Exception as e:
        return {'path': path, 'error': str(e)}


def classify_run(cell, res, report, out_info, input_info, out_path):
    rec = cell
    rec['exit_code'] = res['exit']
    rec['wall_s'] = res['wall_s']
    rec['timeout_s'] = cell.get('timeout_s')
    rec['stdout_tail'] = res['stdout'][-1600:]
    rec['stderr_tail'] = res['stderr'][-1600:]
    rec['report'] = None
    rec['output'] = out_info
    rec['output_file'] = out_path
    if res['timeout']:
        rec['classification'] = 'timeout'
        rec['reason'] = f"timeout after {cell.get('timeout_s')} s"
        return rec
    if report is not None:
        rec['report'] = {k: report.get(k) for k in
                         ('status', 'commands_total', 'commands_run', 'errors', 'failed_command', 'error')}
        if report.get('commands'):
            rec['report']['failed'] = next((c for c in report['commands']
                                             if c.get('status') != 'ok'), None)
    if res['exit'] == 0:
        rec['classification'] = 'success'
        rec['reason'] = None
    elif res['exit'] == 1:
        rec['classification'] = 'honest_fail'
        reason = None
        if report and isinstance(report.get('commands'), list):
            for c in report['commands']:
                if c.get('status') != 'ok':
                    reason = c.get('result') or c.get('error')
                    break
        if not reason:
            err = [l for l in res['stderr'].splitlines() if l.startswith('error:')]
            reason = err[-1] if err else (res['stdout'].strip().splitlines()[-1] if res['stdout'].strip() else 'exit 1')
        rec['reason'] = reason
    else:
        rec['classification'] = 'error'
        rec['reason'] = (res['stderr'].strip() or res['stdout'].strip() or f"exit {res['exit']}")[-1200:]
    inp_tris = input_info['check_mesh'].get('triangles')
    inp_vol = input_info['check_mesh'].get('signed_volume')
    rec['input_tris'] = inp_tris
    rec['input_volume'] = inp_vol
    if out_info and out_info.get('signed_volume') is not None and inp_vol:
        rec['volume_change_pct'] = round((out_info['signed_volume'] - inp_vol) / inp_vol * 100.0, 4)
    else:
        rec['volume_change_pct'] = None
    return rec


def script_for(op, fixture, info, outdir, extra=None):
    p = info['path']
    cmds = [{'cmd': 'import', 'path': p}]
    if op == 'simplify':
        cmds.append({'cmd': 'simplify', 'ratio': 0.5})
    elif op == 'hollow':
        cmds.append({'cmd': 'hollow', 'thickness': 1.0})
    elif op == 'cut':
        bm = info['check_mesh']['bbox_min']
        bM = info['check_mesh']['bbox_max']
        mid = (bm[2] + bM[2]) / 2.0
        cmds.append({'cmd': 'cut', 'plane': {'axis': 'z', 'offset': round(mid, 6)}, 'keep': 'top'})
    elif op == 'emboss':
        cmds.append({'cmd': 'emboss', 'text': 'F', 'font': FONT, 'size': 6.0,
                     'depth': 1.0, 'mode': 'raised', 'placement': {'face': 'top'}})
    elif op == 'settle':
        cmds.append({'cmd': 'settle'})
    cmds.append({'cmd': 'export', 'path': 'out.stl'})
    return {'version': 1, 'unit': 'mm', 'commands': cmds}


def run_run_cell(fixture, op, info):
    cell_dir = os.path.join(SCRATCH, f'{fixture}__{op}')
    os.makedirs(cell_dir, exist_ok=True)
    script = script_for(op, fixture, info, cell_dir)
    sp = os.path.join(cell_dir, 'script.json')
    json.dump(script, open(sp, 'w'), indent=1)
    rp = os.path.join(cell_dir, 'report.json')
    outp = os.path.join(cell_dir, 'out.stl')
    for f in (rp, outp):
        if os.path.exists(f):
            os.remove(f)
    timeout = TIMEOUTS.get((fixture, op), 120)
    cmd = [os.path.join(ROOT, 'target/release/fettle'), 'run', sp, '-o', cell_dir, '--json', rp]
    res = run_cmd(cmd, ROOT, timeout)
    report = None
    if os.path.exists(rp):
        try:
            report = json.load(open(rp))
        except Exception:
            report = None
    out_info = check_output(outp)
    rec = {'cell_id': f'{fixture}|{op}', 'fixture': fixture, 'op': op, 'kind': 'run_script',
           'timeout_s': timeout, 'command': cmd, 'script': script, 'working_dir': cell_dir,
           'input': {'path': info['path'], 'decision': info['decision'], 'sha256': info['sha256']}}
    return classify_run(rec, res, report, out_info, info, outp)


def run_repair_cell(fixture, op, info):
    cell_dir = os.path.join(SCRATCH, f'{fixture}__{op}')
    os.makedirs(cell_dir, exist_ok=True)
    rp = os.path.join(cell_dir, 'repair.json')
    outp = os.path.join(cell_dir, 'out.stl')
    for f in (rp, outp):
        if os.path.exists(f):
            os.remove(f)
    timeout = TIMEOUTS.get((fixture, op), 120)
    cmd = [os.path.join(ROOT, 'target/release/fettle'), 'repair', info['path']]
    if op == 'deep_repair':
        cmd.append('--deep')
    cmd += ['-o', outp, '--json', rp]
    res = run_cmd(cmd, ROOT, timeout)
    report = None
    if os.path.exists(rp):
        try:
            report = json.load(open(rp))
        except Exception:
            report = None
    out_info = check_output(outp)
    rec = {'cell_id': f'{fixture}|{op}', 'fixture': fixture, 'op': op, 'kind': 'repair_cli',
           'timeout_s': timeout, 'command': cmd, 'working_dir': cell_dir,
           'input': {'path': info['path'], 'decision': info['decision'], 'sha256': info['sha256']}}
    rec = classify_run(rec, res, report, out_info, info, outp)
    if report is not None:
        rec['repair_report'] = {k: report.get(k) for k in
                                ('status', 'watertight', 'issues_found', 'issues_fixed',
                                 'issues_remaining', 'triangles', 'volume_mm3', 'deep', 'notes')}
        if rec['classification'] == 'honest_fail' and not rec.get('reason'):
            rec['reason'] = report.get('status')
    return rec


def make_merge_cells():
    return [
        {'cell_id': 'merge_owlbear_base', 'op': 'merge', 'kind': 'merge',
         'fixture': 'owlbear_repaired+large_creature',
         'commands': [
             {'cmd': 'import', 'path': '@owlbear_repaired'},
             {'cmd': 'import', 'path': '@large_creature'},
             {'cmd': 'boolean', 'op': 'merge', 'targets': ['owlbear_repaired', 'large_creature']},
             {'cmd': 'export', 'path': 'out.stl'}]},
        # "large_creature+base" (Round 2 wording): merge the large_creature
        # fixture with a synthetic cylindrical base (D64 x 2 mm) overlapping
        # its underside (base spans z -1..1; disk spans z 0..2.21).
        {'cell_id': 'merge_large_creature_base', 'op': 'merge', 'kind': 'merge',
         'fixture': 'large_creature+cylinder(base)',
         'commands': [
             {'cmd': 'import', 'path': '@large_creature', 'name': 'large_creature'},
             {'cmd': 'add', 'kind': 'cylinder', 'radius': 32.0, 'height': 2.0,
              'segments': 48, 'at': [59.2, 18.8, -1.0], 'name': 'base'},
             {'cmd': 'boolean', 'op': 'merge', 'targets': ['large_creature', 'base']},
             {'cmd': 'export', 'path': 'out.stl'}]},
    ]


def run_merge_cell(cell, corpus):
    cell_dir = os.path.join(SCRATCH, cell['cell_id'])
    os.makedirs(cell_dir, exist_ok=True)
    cmds = []
    for c in cell['commands']:
        c = dict(c)
        if c['cmd'] == 'import' and c['path'].startswith('@'):
            name = c['path'][1:]
            c['path'] = corpus[name]['path']
            c['name'] = name
        if c['cmd'] == 'boolean':
            c['targets'] = [t if t in ('owlbear_repaired', 'large_creature') else t for t in c['targets']]
        cmds.append(c)
    sp = os.path.join(cell_dir, 'script.json')
    json.dump({'version': 1, 'unit': 'mm', 'commands': cmds}, open(sp, 'w'), indent=1)
    rp = os.path.join(cell_dir, 'report.json')
    outp = os.path.join(cell_dir, 'out.stl')
    for f in (rp, outp):
        if os.path.exists(f):
            os.remove(f)
    timeout = 300
    rcmd = [os.path.join(ROOT, 'target/release/fettle'), 'run', sp, '-o', cell_dir, '--json', rp]
    res = run_cmd(rcmd, ROOT, timeout)
    report = None
    if os.path.exists(rp):
        try:
            report = json.load(open(rp))
        except Exception:
            report = None
    out_info = check_output(outp)
    # input volume = sum of fixture volumes (owlbear+base) or base+cylinder
    if cell['cell_id'] == 'merge_owlbear_base':
        vols = [corpus['owlbear_repaired']['check_mesh']['signed_volume'],
                corpus['large_creature']['check_mesh']['signed_volume']]
        tris = corpus['owlbear_repaired']['check_mesh']['triangles'] + corpus['large_creature']['check_mesh']['triangles']
    else:
        vols = [corpus['large_creature']['check_mesh']['signed_volume'], 3.141592653589793 * 32.0 * 32.0 * 2.0]
        tris = corpus['large_creature']['check_mesh']['triangles'] + 48 * 4
    info = {'path': 'merge', 'decision': 'derived', 'sha256': None,
            'check_mesh': {'triangles': tris, 'signed_volume': sum(vols)}}
    rec = {'cell_id': cell['cell_id'], 'fixture': cell['fixture'], 'op': 'merge',
           'kind': 'merge_script', 'timeout_s': timeout, 'command': rcmd, 'script': cmds, 'working_dir': cell_dir,
           'input': {'paths': cmds[0]['path'], 'volume_sum': sum(vols)}}
    return classify_run(rec, res, report, out_info, info, outp)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only', action='append', default=[])
    ap.add_argument('--skip', action='append', default=[],
                    help='skip a cell_id (e.g. owlbear_repaired) or an op name')
    ap.add_argument('--skip-merge', action='store_true')
    ap.add_argument('--out', default=RES,
                    help='baseline JSON path (default: the committed Phase 3.7 baseline)')
    ap.add_argument('--list', action='store_true')
    args = ap.parse_args()
    res_path = args.out
    os.makedirs(os.path.dirname(os.path.abspath(res_path)), exist_ok=True)
    corpus = load_corpus()
    baseline = {'phase': '3.7 P0-B', 'head_baseline': 'e052bd7', 'head_observed': None,
                'binary': os.path.join(ROOT, 'target/release/fettle'), 'cells': []}
    if os.path.exists(res_path):
        try:
            baseline = json.load(open(res_path))
        except Exception:
            pass
    baseline['head_observed'] = subprocess.check_output(['git', '-C', ROOT, 'rev-parse', '--short', 'HEAD'], text=True).strip()
    done = {c['cell_id'] for c in baseline.get('cells', [])}
    cells = []
    for f in FIXTURES:
        for op in OPS:
            cells.append((f, op))
    def want(cid):
        if any(cid == s or cid.startswith(s + '|') or cid.split('|')[-1] == s for s in args.skip):
            return False
        return (not args.only) or any(cid == o or cid.startswith(o + '|') or cid.split('|')[-1] == o for o in args.only)
    if args.list:
        for f in FIXTURES:
            for op in OPS:
                print(f'{f}|{op}')
        for m in make_merge_cells():
            print(m['cell_id'])
        return
    def save():
        tmp = res_path + '.tmp'
        json.dump(baseline, open(tmp, 'w'), indent=2)
        os.replace(tmp, res_path)
    for f, op in cells:
        cid = f'{f}|{op}'
        if not want(cid) or cid in done:
            continue
        info = corpus[f]
        if op == 'lithophane':
            rec = {'cell_id': cid, 'fixture': f, 'op': op, 'kind': 'n_a',
                   'classification': 'n_a',
                   'reason': 'lithophane consumes an image, not an input mesh (N/A for every input fixture)',
                   'wall_s': 0.0, 'output': None, 'volume_change_pct': None,
                   'input': {'path': info['path'], 'sha256': info['sha256']}}
        elif op in ('repair', 'deep_repair'):
            rec = run_repair_cell(f, op, info)
        else:
            rec = run_run_cell(f, op, info)
        baseline['cells'].append(rec)
        save()
        print(f"{cid}: {rec['classification']} {rec['wall_s']}s {rec.get('reason') or ''}"[:220], flush=True)
    if not args.skip_merge:
        for cell in make_merge_cells():
            cid = cell['cell_id']
            if not want(cid) or cid in done:
                continue
            rec = run_merge_cell(cell, corpus)
            baseline['cells'].append(rec)
            save()
            print(f"{cid}: {rec['classification']} {rec['wall_s']}s {rec.get('reason') or ''}"[:220], flush=True)
    baseline['cells'].sort(key=lambda c: (c.get('fixture', ''), c.get('op', '')))
    baseline['summary'] = {}
    for c in baseline['cells']:
        k = c['classification']
        baseline['summary'][k] = baseline['summary'].get(k, 0) + 1
    save()
    print('SUMMARY', baseline.get('summary'), 'cells', len(baseline['cells']))


if __name__ == '__main__':
    main()
