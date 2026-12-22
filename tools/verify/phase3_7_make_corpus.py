#!/usr/bin/env python3
"""Phase 3.7 P0-A complex-corpus fixture generator (Python stdlib only).

Generates deterministic, valid, watertight STL fixtures. Does not touch the
owner's USB files or repo corpus; outputs go to the -o directory. Recipes are
also embedded in tools/verify/results/phase3-kernel/corpus.json.

  bumpy_noisy_3_888.stl  welded grid_cube(18, 18.0) + radial perturbation
                         amp 0.05, seed 3 (LCG: state=(1103515245*s+12345)%2^31,
                         u=(s>>8)/2^23, factor=1+0.05*(2u-1) about centre (9,9,9))
  high_genus_100k.stl    plate 161.5 x 161.5 x 4 mm with 80x80 = 6,400 square
                         through-holes (genus 6400, 0.5 mm walls), welded boundary (~130k tris)
  multi_shell_80k.stl    4 disjoint icospheres radius 10, subdivision 5
                         (4 x 20,480 = 81,920 tris)
  thin_wall_40k.stl      closed slab 60 x 60 x 0.4 mm (0.4 mm wall) with
                         subdivided top/bottom n=99 (39,996 tris)
"""
import argparse
import math
import os
import struct


def write_stl(path, verts, tris):
    """Binary STL; verts list of (x,y,z), tris list of 3 vertex indices."""
    with open(path, 'wb') as f:
        f.write(b'Fettle Phase 3.7 complex corpus fixture'.ljust(80, b' '))
        f.write(struct.pack('<I', len(tris)))
        for a, b, c in tris:
            pa, pb, pc = verts[a], verts[b], verts[c]
            ux, uy, uz = pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]
            vx, vy, vz = pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]
            nx, ny, nz = uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx
            l = math.sqrt(nx * nx + ny * ny + nz * nz) or 1.0
            nx, ny, nz = nx / l, ny / l, nz / l
            f.write(struct.pack('<12fH', nx, ny, nz, *pa, *pb, *pc, 0))


class Welder:
    def __init__(self):
        self.map = {}
        self.verts = []
        self.tris = []

    def vid(self, p):
        k = (round(p[0], 6), round(p[1], 6), round(p[2], 6))
        i = self.map.get(k)
        if i is None:
            i = len(self.verts)
            self.verts.append((float(k[0]), float(k[1]), float(k[2])))
            self.map[k] = i
        return i

    def tri(self, a, b, c, want_normal):
        pa, pb, pc = (self.verts[a], self.verts[b], self.verts[c]) if isinstance(a, int) else (a, b, c)
        ux, uy, uz = pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]
        vx, vy, vz = pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]
        nx, ny, nz = uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx
        if nx * want_normal[0] + ny * want_normal[1] + nz * want_normal[2] < 0:
            ia, ib, ic = self.vid(pa), self.vid(pc), self.vid(pb)
        else:
            ia, ib, ic = self.vid(pa), self.vid(pb), self.vid(pc)
        if ia != ib and ib != ic and ic != ia:
            self.tris.append((ia, ib, ic))

    def quad(self, p0, p1, p2, p3, want_normal):
        self.tri(p0, p1, p2, want_normal)
        self.tri(p0, p2, p3, want_normal)


def grid_cube(n, size):
    """Exact replica of fettle_geom::shapes::grid_cube(n, size) before weld."""
    s = float(size)
    faces = [
        ((s, 0, 0), (0, s, 0), (0, 0, s)),
        ((0, 0, 0), (0, 0, s), (0, s, 0)),
        ((0, s, 0), (0, 0, s), (s, 0, 0)),
        ((0, 0, 0), (s, 0, 0), (0, 0, s)),
        ((0, 0, s), (s, 0, 0), (0, s, 0)),
        ((0, 0, 0), (0, s, 0), (s, 0, 0)),
    ]
    pos = []
    tris = []
    inv = 1.0 / n
    for o, u, v in faces:
        base = len(pos)
        for j in range(n + 1):
            for i in range(n + 1):
                fu, fv = i * inv, j * inv
                pos.append(tuple(o[k] + u[k] * fu + v[k] * fv for k in range(3)))
        def idx(i, j):
            return base + j * (n + 1) + i
        for j in range(n):
            for i in range(n):
                p00, p10 = idx(i, j), idx(i + 1, j)
                p11, p01 = idx(i + 1, j + 1), idx(i, j + 1)
                tris.append((p00, p10, p11))
                tris.append((p00, p11, p01))
    return pos, tris


def gen_bumpy(path):
    pos, tris = grid_cube(18, 18.0)
    # weld exact face seams, keeping the first occurrence order
    key_to_new = {}
    remap = []
    wpos = []
    for p in pos:
        k = tuple(round(c, 9) for c in p)
        if k not in key_to_new:
            key_to_new[k] = len(wpos)
            wpos.append(p)
        remap.append(key_to_new[k])
    wtris = [(remap[a], remap[b], remap[c]) for a, b, c in tris]
    # deterministic radial perturbation: amp 0.05, seed 3
    s = 3
    out = []
    c = (9.0, 9.0, 9.0)
    for p in wpos:
        s = (1103515245 * s + 12345) % (1 << 31)
        u = (s >> 8) / float(1 << 23)
        f = 1.0 + 0.05 * (2.0 * u - 1.0)
        out.append(tuple(c[k] + (p[k] - c[k]) * f for k in range(3)))
    write_stl(path, out, wtris)
    return len(out), len(wtris)


def gen_high_genus(path):
    nx = ny = 80
    w, t, m = 1.5, 0.5, 1.0
    X = 2 * m + nx * w + (nx - 1) * t
    Y = 2 * m + ny * w + (ny - 1) * t
    T = 4.0
    W = Welder()
    # top/bottom rectangle decomposition: horizontal bands + walls between holes
    # x intervals aligned to hole columns and walls so horizontal bands share
    # every hole-corner vertex (no T-junctions on the top/bottom surfaces).
    xints = [(0.0, m)]
    for i in range(nx):
        x0 = m + i * (w + t)
        xints.append((x0, x0 + w))
        if i < nx - 1:
            xints.append((x0 + w, x0 + w + t))
    xints.append((X - m, X))
    # horizontal bands: margins + walls between hole rows
    hbands = [(0.0, m), (Y - m, Y)]
    for j in range(ny - 1):
        y1 = m + j * (w + t) + w
        hbands.append((y1, y1 + t))
    rects = [(x0, x1, y0, y1) for (y0, y1) in hbands for (x0, x1) in xints]
    # hole rows: walls between holes + left/right margins
    for j in range(ny):
        hy0 = m + j * (w + t)
        hy1 = hy0 + w
        rects.append((0.0, m, hy0, hy1))
        for i in range(nx - 1):
            x1 = m + i * (w + t) + w
            rects.append((x1, x1 + t, hy0, hy1))
        rects.append((X - m, X, hy0, hy1))
    for x0, x1, y0, y1 in rects:
        W.quad((x0, y0, T), (x1, y0, T), (x1, y1, T), (x0, y1, T), (0, 0, 1))
        W.quad((x0, y0, 0), (x1, y0, 0), (x1, y1, 0), (x0, y1, 0), (0, 0, -1))
    # y intervals aligned to hole rows and walls (outer walls must share
    # every segment with the top/bottom surface edges: no T-junctions).
    yints = [(0.0, m)]
    for j in range(ny):
        y0 = m + j * (w + t)
        yints.append((y0, y0 + w))
        if j < ny - 1:
            yints.append((y0 + w, y0 + w + t))
    yints.append((Y - m, Y))
    # outer side walls, segmented to match the surface edges
    for (xa, xb) in xints:
        W.quad((xa, 0, 0), (xb, 0, 0), (xb, 0, T), (xa, 0, T), (0, -1, 0))
        W.quad((xa, Y, 0), (xb, Y, 0), (xb, Y, T), (xa, Y, T), (0, 1, 0))
    for (ya, yb) in yints:
        W.quad((0, ya, 0), (0, yb, 0), (0, yb, T), (0, ya, T), (-1, 0, 0))
        W.quad((X, ya, 0), (X, yb, 0), (X, yb, T), (X, ya, T), (1, 0, 0))
    # hole inner walls (solid normals point into hole cavity)
    for j in range(ny):
        hy0 = m + j * (w + t)
        hy1 = hy0 + w
        for i in range(nx):
            hx0 = m + i * (w + t)
            hx1 = hx0 + w
            W.quad((hx0, hy0, 0), (hx0, hy1, 0), (hx0, hy1, T), (hx0, hy0, T), (1, 0, 0))
            W.quad((hx1, hy0, 0), (hx1, hy1, 0), (hx1, hy1, T), (hx1, hy0, T), (-1, 0, 0))
            W.quad((hx0, hy0, 0), (hx1, hy0, 0), (hx1, hy0, T), (hx0, hy0, T), (0, 1, 0))
            W.quad((hx0, hy1, 0), (hx1, hy1, 0), (hx1, hy1, T), (hx0, hy1, T), (0, -1, 0))
    write_stl(path, W.verts, W.tris)
    return len(W.verts), len(W.tris), nx * ny


def icosphere(subdiv, radius, center):
    t = (1.0 + math.sqrt(5.0)) / 2.0
    vs = [(-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0),
          (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
          (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1)]
    vs = [tuple(c / math.sqrt(sum(x * x for x in v)) for c in v) for v in vs]
    fs = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11),
          (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
          (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9),
          (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    for _ in range(subdiv):
        cache = {}
        nf = []
        def mid(a, b):
            key = (a, b) if a < b else (b, a)
            if key not in cache:
                p = tuple((vs[a][k] + vs[b][k]) * 0.5 for k in range(3))
                l = math.sqrt(sum(x * x for x in p))
                cache[key] = len(vs)
                vs.append(tuple(x / l for x in p))
            return cache[key]
        for a, b, c in fs:
            ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
            nf += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
        fs = nf
    out = [tuple(center[k] + v[k] * radius for k in range(3)) for v in vs]
    return out, fs


def gen_multi_shell(path):
    verts = []
    tris = []
    centers = [(0, 0, 0), (50, 0, 0), (0, 50, 0), (50, 50, 0)]
    for c in centers:
        v, f = icosphere(5, 10.0, c)
        base = len(verts)
        verts.extend(v)
        tris.extend((base + a, base + b, base + cc) for a, b, cc in f)
    write_stl(path, verts, tris)
    return len(verts), len(tris)


def gen_thin_wall(path):
    n = 99
    X = Y = 60.0
    T = 0.4
    W = Welder()
    inv = 1.0 / n
    def p(x, y, z):
        return (x * X * inv, y * Y * inv, z)
    for j in range(n):
        for i in range(n):
            W.quad(p(i, j, T), p(i + 1, j, T), p(i + 1, j + 1, T), p(i, j + 1, T), (0, 0, 1))
            W.quad(p(i, j, 0), p(i + 1, j, 0), p(i + 1, j + 1, 0), p(i, j + 1, 0), (0, 0, -1))
    for i in range(n):
        W.quad(p(i, 0, 0), p(i + 1, 0, 0), p(i + 1, 0, T), p(i, 0, T), (0, -1, 0))
        W.quad(p(i, n, 0), p(i + 1, n, 0), p(i + 1, n, T), p(i, n, T), (0, 1, 0))
        W.quad(p(0, i, 0), p(0, i + 1, 0), p(0, i + 1, T), p(0, i, T), (-1, 0, 0))
        W.quad(p(n, i, 0), p(n, i + 1, 0), p(n, i + 1, T), p(n, i, T), (1, 0, 0))
    write_stl(path, W.verts, W.tris)
    return len(W.verts), len(W.tris)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('-o', '--out', required=True)
    ap.add_argument('--all', action='store_true')
    args = ap.parse_args()
    os.makedirs(args.out, exist_ok=True)
    jobs = {
        'bumpy_noisy_3_888.stl': lambda p: gen_bumpy(p),
        'high_genus_100k.stl': lambda p: gen_high_genus(p)[:2],
        'multi_shell_80k.stl': lambda p: gen_multi_shell(p),
        'thin_wall_40k.stl': lambda p: gen_thin_wall(p),
    }
    for name, fn in jobs.items():
        path = os.path.join(args.out, name)
        res = fn(path)
        print(name, 'verts/tris', res, 'bytes', os.path.getsize(path))


if __name__ == '__main__':
    main()
