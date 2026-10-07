"""Automatic engraving. Each slot of a shape is tagged with what it is made of (kinds.py). The slot's outline is
inflated into a lit form (distance-to-edge dome, light from the upper left) and strokes are cut that follow it:
bevel lines on metal, grain on wood, pebbling on leather, folds on cloth, fur, scales, stipple on plants and food."""
import math, random, re
import numpy as np
from sp import q
import os
# Bold woodcut by default: fewer, heavier strokes, hatch only where the shadow falls, no highlight strokes.
# ICON_STYLE=fine gives the earlier fine-engraving density.
STYLE = {'space': 2.0, 'lights': False}
if os.environ.get('ICON_STYLE') == 'fine': STYLE = {'space': 1.0, 'lights': True}

# ---- path flattening -------------------------------------------------------------------------------------------
def flatten(d, n=10):
    toks = re.findall(r'[MLHVCQZ]|-?\d+\.?\d*', d); i = 0; polys = []; cur = []; x = y = 0.0; cmd = None
    def num():
        nonlocal i; v = float(toks[i]); i += 1; return v
    while i < len(toks):
        t = toks[i]
        if t in 'MLHVCQZ': cmd = t; i += 1
        if cmd == 'M':
            if len(cur) > 2: polys.append(cur)
            x, y = num(), num(); cur = [(x, y)]; cmd = 'L'
        elif cmd == 'L': x, y = num(), num(); cur.append((x, y))
        elif cmd == 'H': x = num(); cur.append((x, y))
        elif cmd == 'V': y = num(); cur.append((x, y))
        elif cmd == 'Q':
            cx, cy, ex, ey = num(), num(), num(), num()
            for k in range(1, n + 1):
                s = k / n; cur.append(((1 - s) ** 2 * x + 2 * (1 - s) * s * cx + s * s * ex, (1 - s) ** 2 * y + 2 * (1 - s) * s * cy + s * s * ey))
            x, y = ex, ey
        elif cmd == 'C':
            c1x, c1y, c2x, c2y, ex, ey = num(), num(), num(), num(), num(), num()
            for k in range(1, n + 1):
                s = k / n; u = 1 - s
                cur.append((u ** 3 * x + 3 * u * u * s * c1x + 3 * u * s * s * c2x + s ** 3 * ex, u ** 3 * y + 3 * u * u * s * c1y + 3 * u * s * s * c2y + s ** 3 * ey))
            x, y = ex, ey
        elif cmd == 'Z':
            if len(cur) > 2: polys.append(cur)
            cur = []; cmd = None
            if i < len(toks) and toks[i] not in 'MLHVCQZ': cmd = 'L'
    if len(cur) > 2: polys.append(cur)
    return polys

def inside_poly(polys, X, Y):
    """even-odd union over separate subpaths (any)."""
    res = np.zeros(X.shape, bool)
    for p in polys:
        ins = np.zeros(X.shape, bool); n = len(p)
        for k in range(n):
            x1, y1 = p[k]; x2, y2 = p[(k + 1) % n]
            if y1 == y2: continue
            m = ((y1 > Y) != (y2 > Y)) & (X < (x2 - x1) * (Y - y1) / (y2 - y1) + x1)
            ins ^= m
        res |= ins
    return res

# ---- the lit form ----------------------------------------------------------------------------------------------
class Dome:
    def __init__(self, polys, res=0.1, light=(-0.55, -0.6, 0.58), height=0.9, prims=None):
        self.polys = polys; allp = [p for poly in polys for p in poly]
        self.x0 = min(p[0] for p in allp) - 0.3; self.y0 = min(p[1] for p in allp) - 0.3
        x1 = max(p[0] for p in allp) + 0.3; y1 = max(p[1] for p in allp) + 0.3
        self.res = res; self.W = int((x1 - self.x0) / res) + 1; self.H = int((y1 - self.y0) / res) + 1
        gx = self.x0 + np.arange(self.W) * res; gy = self.y0 + np.arange(self.H) * res
        X, Y = np.meshgrid(gx, gy)
        self.inside = inside_poly(polys, X, Y)
        idx = np.nonzero(self.inside); px, py = X[idx], Y[idx]
        dist = np.full(px.shape, 1e9)
        for p in polys:
            n = len(p)
            for k in range(n):
                ax, ay = p[k]; bx, by = p[(k + 1) % n]
                dx, dy = bx - ax, by - ay; L2 = dx * dx + dy * dy or 1e-9
                t = np.clip(((px - ax) * dx + (py - ay) * dy) / L2, 0, 1)
                dd = np.hypot(px - (ax + t * dx), py - (ay + t * dy)); dist = np.minimum(dist, dd)
        D = np.zeros(X.shape); D[idx] = dist
        R = max(0.45, float(dist.max()) * 0.85) if dist.size else 1.0
        if prims:
            h = np.zeros(X.shape)
            for cx, cy, rx, ry, hh in prims:
                dd = 1 - ((X - cx) / rx) ** 2 - ((Y - cy) / ry) ** 2
                h += hh * np.sqrt(np.clip(dd, 0, None))
            # a little of the edge falloff keeps silhouettes turning away from the viewer
            h += 0.25 * np.clip(D / 0.8, 0, 1)
        else:
            t = np.clip(D / R, 0, 1); h = height * R * (1 - (1 - t) ** 2)
        h[~self.inside] = 0
        self.h = h; self.R = R
        hy, hx = np.gradient(h, res)
        n = np.sqrt(hx * hx + hy * hy + 1); Ln = math.sqrt(sum(c * c for c in light)); Lx, Ly, Lz = (c / Ln for c in light)
        s = (-hx * Lx - hy * Ly + Lz) / n
        self.tone_g = np.clip(0.5 - (s - Lz) * 1.9, 0, 1); self.hx = hx; self.hy = hy
    def _ij(self, x, y): return int(round((y - self.y0) / self.res)), int(round((x - self.x0) / self.res))
    def inside_at(self, x, y):
        i, j = self._ij(x, y); return 0 <= i < self.H and 0 <= j < self.W and bool(self.inside[i, j])
    def tone(self, x, y):
        i, j = self._ij(x, y)
        if 0 <= i < self.H and 0 <= j < self.W: return float(self.tone_g[i, j])
        return 0.5
    def grad(self, x, y):
        i, j = self._ij(x, y)
        if 0 <= i < self.H and 0 <= j < self.W: return float(self.hx[i, j]), float(self.hy[i, j])
        return 0.0, 0.0

def in_any(polys, x, y):
    for p in polys:
        ins = False; n = len(p)
        for k in range(n):
            x1, y1 = p[k]; x2, y2 = p[(k + 1) % n]
            if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1: ins = not ins
        if ins: return True
    return False

class Ctx:
    def __init__(self, dome, holes, seed):
        self.dome = dome; self.holes = holes; self.rnd = random.Random(seed)
        self.hh = {}
    def ok(self, x, y, lo=0.0, hi=1.01):
        if not self.dome.inside_at(x, y): return False
        t = self.dome.tone(x, y)
        if not (lo <= t < hi): return False
        if self.holes and in_any(self.holes, x, y): return False
        return True

def _pl(pts, every=2):
    if len(pts) < 2: return ''
    pp = pts[::every]
    if pp[-1] != pts[-1]: pp.append(pts[-1])
    return 'M' + 'L'.join(f'{q(a)} {q(b)}' for a, b in pp)

def contour(c, lo, hi=1.01, spacing=0.3, length=3.0, step=0.1, along=False, minlen=0.35):
    spacing *= STYLE['space']
    """evenly spaced contour (or gradient) streamlines where lo <= tone < hi."""
    d = c.dome; rnd = c.rnd; cell = spacing * 0.8; occ = {}; out = ''
    def key(x, y): return (int(x / cell), int(y / cell))
    def dirat(x, y):
        gx, gy = d.grad(x, y); m = math.hypot(gx, gy)
        if m < 1e-4: return None
        return (gx / m, gy / m) if along else (-gy / m, gx / m)
    y = d.y0
    ymax = d.y0 + d.H * d.res; xmax = d.x0 + d.W * d.res
    while y < ymax:
        x = d.x0 + rnd.random() * spacing
        while x < xmax:
            px, py = x + (rnd.random() - 0.5) * spacing * 0.6, y + (rnd.random() - 0.5) * spacing * 0.6
            if c.ok(px, py, lo, hi) and key(px, py) not in occ:
                pts = [(px, py)]
                for sgn in (1, -1):
                    cx, cy = px, py; prev = None; run = []
                    for _ in range(int(length / step)):
                        dv = dirat(cx, cy)
                        if dv is None: break
                        dx, dy = dv[0] * sgn, dv[1] * sgn
                        if prev and dx * prev[0] + dy * prev[1] < 0: dx, dy = -dx, -dy
                        prev = (dx, dy); cx += dx * step; cy += dy * step
                        if not c.ok(cx, cy, lo, hi) or occ.get(key(cx, cy), 0) > 1: break
                        run.append((cx, cy))
                    pts = pts + run if sgn == 1 else run[::-1] + pts
                if len(pts) * step >= minlen:
                    for a, b in pts: occ[key(a, b)] = occ.get(key(a, b), 0) + 1
                    out += _pl(pts)
            x += spacing
        y += spacing * 0.85
    return out

def fur(c, flow, spacing=0.3, length=(0.6, 1.5), lo=0.0, hi=1.01, density=lambda t: 1.0, curve=0.3):
    spacing *= STYLE['space']
    d = c.dome; rnd = c.rnd; out = ''
    y = d.y0; ymax = d.y0 + d.H * d.res; xmax = d.x0 + d.W * d.res
    while y < ymax:
        x = d.x0 + rnd.random() * spacing
        while x < xmax:
            px, py = x + (rnd.random() - 0.5) * spacing * 0.9, y + (rnd.random() - 0.5) * spacing * 0.9
            if c.ok(px, py, lo, hi) and rnd.random() < density(d.tone(px, py)):
                a = flow(px, py) + (rnd.random() - 0.5) * 0.4; L = length[0] + rnd.random() * (length[1] - length[0])
                ex, ey = px + math.cos(a) * L, py + math.sin(a) * L
                mx, my = (px + ex) / 2 - math.sin(a) * L * curve * (rnd.random() - 0.3), (py + ey) / 2 + math.cos(a) * L * curve * (rnd.random() - 0.3)
                if c.ok(ex, ey, 0.0, 1.01) and c.ok(mx, my, 0.0, 1.01):
                    out += f'M{q(px)} {q(py)}Q{q(mx)} {q(my)} {q(ex)} {q(ey)}'
            x += spacing
        y += spacing * 0.85
    return out

def stipple(c, per_unit=7.0, lo=0.0, hi=1.01, power=1.5, size=0.025):
    per_unit /= STYLE['space'] ** 2
    d = c.dome; rnd = c.rnd; out = ''; ymax = d.y0 + d.H * d.res; xmax = d.x0 + d.W * d.res
    area = float(d.inside.sum()) * d.res * d.res; n = int(area * per_unit)
    for _ in range(n):
        x = d.x0 + rnd.random() * (xmax - d.x0); y = d.y0 + rnd.random() * (ymax - d.y0)
        if c.ok(x, y, lo, hi) and rnd.random() < d.tone(x, y) ** power:
            out += f'M{q(x)} {q(y)}L{q(x + size)} {q(y)}'
    return out

def axis_of(polys):
    pts = np.array([p for poly in polys for p in poly]); pts = pts - pts.mean(0)
    w, v = np.linalg.eigh(np.cov(pts.T)); a = v[:, 1]; return math.atan2(a[1], a[0])

def grain(c, axis, spacing=0.3, seglen=(0.8, 3.2), wob=0.12, lo=0.0, hi=1.01, density=lambda t: 1.0):
    spacing *= STYLE['space']
    """long broken lines along the axis, as wood grain / cloth threads."""
    d = c.dome; rnd = c.rnd; out = ''; ca, sa = math.cos(axis), math.sin(axis)
    cx, cy = d.x0 + d.W * d.res / 2, d.y0 + d.H * d.res / 2; ext = max(d.W, d.H) * d.res
    off = -ext / 2
    while off < ext / 2:
        s = -ext / 2
        while s < ext / 2:
            L = seglen[0] + rnd.random() * (seglen[1] - seglen[0]); ph = rnd.random() * 6
            pts = []
            for k in range(int(L / 0.2) + 1):
                u = s + k * 0.2; w = off + math.sin(u * 1.3 + ph) * wob
                pts.append((cx + ca * u - sa * w, cy + sa * u + ca * w))
            good = [c.ok(a, b, lo, hi) and rnd.random() < 1.0 for a, b in pts]
            if all(good) and rnd.random() < density(d.tone(*pts[len(pts) // 2])): out += _pl(pts, 2)
            s += L + rnd.random() * 1.2
        off += spacing
    return out

def scales(c, size=0.7, lo=0.0, hi=1.01, density=lambda t: 1.0, angle=0.0):
    d = c.dome; out = ''; rnd = c.rnd; ymax = d.y0 + d.H * d.res; xmax = d.x0 + d.W * d.res
    row = 0; y = d.y0
    while y < ymax:
        x = d.x0 + (size / 2 if row % 2 else 0)
        while x < xmax:
            if c.ok(x, y, lo, hi) and rnd.random() < density(d.tone(x, y)):
                r = size * 0.5
                pts = [(x - r + 0.06, y - r * 0.55), (x, y + r * 0.35), (x + r - 0.06, y - r * 0.55)]
                if all(c.ok(a, b, 0, 1.01) for a, b in pts): out += f'M{q(pts[0][0])} {q(pts[0][1])}Q{q(x)} {q(y + r * 0.9)} {q(pts[2][0])} {q(pts[2][1])}'
            x += size
        y += size * 0.6; row += 1
    return out

# ---- the recipes -----------------------------------------------------------------------------------------------
FLOWS = {
    'head': lambda c: (lambda x, y: (math.pi - 0.22) if (x < c.dome.x0 + 0.38 * c.dome.W * c.dome.res and y < c.dome.y0 + 0.62 * c.dome.H * c.dome.res)
                       else (1.35 if y > c.dome.y0 + 0.7 * c.dome.H * c.dome.res and x < c.dome.x0 + 0.6 * c.dome.W * c.dome.res else 0.62 + (x - c.dome.x0) * 0.02)),
    'down': lambda c: (lambda x, y: 1.25),
    'back': lambda c: (lambda x, y: 0.35),
}

def recipe(kind, c, polys, opts):
    h = ''; l = ''; e = ''

    f = opts.get('flow', 'down')
    clamp = lambda v: max(0.0, min(1.0, v))
    if kind == 'metal':
        ax = opts.get('axis', axis_of(polys))
        h = grain(c, ax, 0.11, (2.5, 9.0), wob=0.02, density=lambda t: clamp((t - 0.3) * 2.8)) + contour(c, 0.72, spacing=0.2, length=3.5)
        l = grain(c, ax, 0.17, (2.0, 6.0), wob=0.02, hi=0.55, density=lambda t: clamp((0.5 - t) * 3.2))
    elif kind == 'bone':
        ax = opts.get('axis', axis_of(polys))
        h = grain(c, ax, 0.2, (1.5, 5.0), wob=0.05, density=lambda t: clamp((t - 0.4) * 2.0)) + contour(c, 0.7, spacing=0.26, length=2.5)
        l = grain(c, ax, 0.3, (1.5, 4.0), wob=0.05, hi=0.5, density=lambda t: clamp((0.46 - t) * 2.5))
    elif kind == 'wood':
        ax = opts.get('axis', axis_of(polys))
        h = grain(c, ax, 0.12, (0.8, 3.6), wob=0.1, density=lambda t: 0.4 + 0.6 * clamp((t - 0.3) * 2.0)) + contour(c, 0.72, spacing=0.22, length=1.8)
        l = grain(c, ax, 0.2, (0.6, 2.4), wob=0.1, hi=0.6, density=lambda t: clamp((0.66 - t) * 2.4))
    elif kind == 'leather':
        h = stipple(c, 9.0, power=1.2) + contour(c, 0.66, spacing=0.3, length=2.6); l = stipple(c, 5.0, hi=0.45, power=1.0, size=0.03)
        l += contour(c, 0.0, 0.3, spacing=0.4, length=1.6)
    elif kind == 'cloth':
        ax = opts.get('axis', math.pi / 2); h = grain(c, ax, 0.32, (1.2, 4.5), wob=0.2, density=lambda t: 0.15 + 0.85 * t) + contour(c, 0.7, spacing=0.3, length=2.4)
        l = grain(c, ax, 0.45, (1.0, 3.0), wob=0.2, hi=0.45, density=lambda t: 0.9 - t)
    elif kind == 'fur':
        fl = FLOWS[f](c) if isinstance(f, str) else f
        h = fur(c, fl, 0.32, (0.6, 1.6), lo=0.36, density=lambda t: 0.1 + 0.75 * t) + contour(c, 0.66, spacing=0.34, length=2.4)
        l = fur(c, fl, 0.3, (0.5, 1.4), hi=0.5, density=lambda t: 0.9 - t)
    elif kind == 'scale':
        h = scales(c, 0.62, lo=0.3, density=lambda t: 0.5 + 0.5 * t) ; l = scales(c, 0.62, hi=0.4, density=lambda t: 0.8 - t)
        h += contour(c, 0.72, spacing=0.3, length=2.5)
    elif kind == 'plant':
        h = stipple(c, 7.0, lo=0.4, power=1.0) + contour(c, 0.7, spacing=0.3, length=2.0); l = contour(c, 0.0, 0.28, spacing=0.35, length=2.2)
    elif kind == 'food':
        h = stipple(c, 10.0, power=1.1) + contour(c, 0.72, spacing=0.3, length=2.2); l = stipple(c, 6.0, hi=0.4, power=0.8, size=0.03) + contour(c, 0.0, 0.26, spacing=0.4, length=2.0)
    elif kind == 'stone':
        h = stipple(c, 14.0, power=0.9) + contour(c, 0.68, spacing=0.26, length=2.4); l = stipple(c, 6.0, hi=0.4, power=0.8, size=0.03)
    elif kind == 'glass':
        l = contour(c, 0.0, 0.3, spacing=0.4, length=3.0); h = contour(c, 0.8, spacing=0.3, length=3.0)
    elif kind == 'smooth':
        h = contour(c, 0.74, spacing=0.3, length=2.4); l = contour(c, 0.0, 0.28, spacing=0.42, length=2.4)
    return h, l, e

def engrave_items(name, items, kinds, seed=1):
    """items: [(class, d, inner)] in paint order. Returns (hair list, lights dict slot->d)."""
    slot_items = [(i, it) for i, it in enumerate(items) if it[0] in ('a', 'b', 'c')]
    hair = []; lights = {}
    for n, (i, it) in enumerate(slot_items):
        slot = it[0]; spec = kinds.get(slot)
        if not spec: continue
        kind, opts = (spec, {}) if isinstance(spec, str) else spec
        polys = flatten(it[1]);
        if not polys: continue
        holes = [p for (j, jt) in slot_items if j > i for p in flatten(jt[1])]
        dome = Dome(polys, prims=opts.get('prims'))
        c = Ctx(dome, holes, seed * 1000 + n * 17 + sum(map(ord, name)))
        h, l, _ = recipe(kind, c, polys, opts)
        if h: hair.append(h)
        if l and STYLE['lights']: lights[slot] = lights.get(slot, '') + l
    return hair, lights
