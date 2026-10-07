"""Form-driven engraving (scratch). A height field of ellipsoids gives light and contour; strokes follow the form."""
import math, random
from sp import q
from engrave import pip, bbox

class Field:
    def __init__(self, prims, light=(-0.55, -0.6, 0.58)):
        self.prims = prims  # (cx, cy, rx, ry, h)
        n = math.sqrt(sum(c * c for c in light)); self.L = tuple(c / n for c in light)
    def h(self, x, y):
        t = 0.0
        for cx, cy, rx, ry, h in self.prims:
            d = 1 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2
            if d > 0: t += h * math.sqrt(d)
        return t
    def grad(self, x, y, e=0.06):
        return ((self.h(x + e, y) - self.h(x - e, y)) / (2 * e), (self.h(x, y + e) - self.h(x, y - e)) / (2 * e))
    def tone(self, x, y):
        """0 (lit) .. 1 (dark)"""
        gx, gy = self.grad(x, y); n = math.sqrt(gx * gx + gy * gy + 1)
        s = (-gx * self.L[0] - gy * self.L[1] + self.L[2]) / n  # dot with (−gx,−gy,1)
        base = 0.62
        return max(0.0, min(1.0, 1.0 - s / base * 0.62 + (0.08 if self.h(x, y) < 0.05 else 0)))

def streamlines(region, field, thr, spacing=0.34, length=2.6, step=0.1, seed=1, hi=1.0, along=False, hole=None, minlen=0.35):
    """Contour-following (or gradient-following if along) polylines where thr <= tone < hi. One path d."""
    rnd = random.Random(seed); x0, y0, x1, y1 = bbox(region); occ = {}; cell = spacing * 0.8; d = ''
    def key(x, y): return (int(x / cell), int(y / cell))
    def ok(x, y):
        if not pip((x, y), region): return False
        if hole is not None and pip((x, y), hole): return False
        t = field.tone(x, y); return thr <= t < hi
    def dirat(x, y):
        gx, gy = field.grad(x, y); m = math.hypot(gx, gy)
        if m < 1e-4: return None
        return (gx / m, gy / m) if along else (-gy / m, gx / m)
    y = y0
    while y < y1:
        x = x0 + rnd.random() * spacing
        while x < x1:
            px, py = x + (rnd.random() - 0.5) * spacing * 0.6, y + (rnd.random() - 0.5) * spacing * 0.6
            if ok(px, py) and key(px, py) not in occ:
                pts = [(px, py)]
                for sgn in (1, -1):
                    cx, cy = px, py; prev = None; run = []
                    for i in range(int(length / step)):
                        dv = dirat(cx, cy)
                        if dv is None: break
                        dx, dy = dv[0] * sgn, dv[1] * sgn
                        if prev and dx * prev[0] + dy * prev[1] < 0: dx, dy = -dx, -dy
                        prev = (dx, dy); cx += dx * step; cy += dy * step
                        if not ok(cx, cy) or occ.get(key(cx, cy), 0) > 1: break
                        run.append((cx, cy))
                    if sgn == 1: pts = pts + run
                    else: pts = run[::-1] + pts
                if len(pts) * step >= minlen:
                    for (a, b) in pts: occ[key(a, b)] = occ.get(key(a, b), 0) + 1
                    d += 'M' + 'L'.join(f'{q(a)} {q(b)}' for a, b in pts[::2] + ([pts[-1]] if len(pts) % 2 == 0 else []))
            x += spacing
        y += spacing * 0.85
    return d

def furstrokes(region, field, flow, spacing=0.34, length=(0.7, 1.5), seed=2, tone_lo=0.0, tone_hi=1.0, density=None, curve=0.3, hole=None):
    rnd = random.Random(seed); x0, y0, x1, y1 = bbox(region); d = ''
    y = y0
    while y < y1:
        x = x0 + rnd.random() * spacing
        while x < x1:
            px, py = x + (rnd.random() - 0.5) * spacing * 0.9, y + (rnd.random() - 0.5) * spacing * 0.9
            t = field.tone(px, py)
            keepp = tone_lo <= t <= tone_hi and (density is None or rnd.random() < density(t))
            if keepp and pip((px, py), region) and (hole is None or not pip((px, py), hole)):
                a = flow(px, py) + (rnd.random() - 0.5) * 0.4; L = length[0] + rnd.random() * (length[1] - length[0])
                ex, ey = px + math.cos(a) * L, py + math.sin(a) * L
                mx, my = (px + ex) / 2 - math.sin(a) * L * curve * (rnd.random() - 0.3), (py + ey) / 2 + math.cos(a) * L * curve * (rnd.random() - 0.3)
                if pip((ex, ey), region) and pip((mx, my), region) and (hole is None or not pip((ex, ey), hole)):
                    d += f'M{q(px)} {q(py)}Q{q(mx)} {q(my)} {q(ex)} {q(ey)}'
            x += spacing
        y += spacing * 0.85
    return d
