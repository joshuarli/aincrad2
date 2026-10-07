"""Procedural engraving (scratch): flow-following strokes clipped to regions, tufted edges, density by tone."""
import math, random
from sp import q, poly

def pip(p, pts):
    x, y = p; inside = False; n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]; x2, y2 = pts[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1: inside = not inside
    return inside

def bbox(pts):
    xs = [p[0] for p in pts]; ys = [p[1] for p in pts]; return min(xs), min(ys), max(xs), max(ys)

def flow_strokes(region, flow, spacing=0.5, length=(0.8, 1.6), seed=1, curve=0.25, margin=0.12, keep=None, hole=None):
    """Short strokes along flow(x,y)->angle(rad); both ends must lie inside region (and outside hole)."""
    rnd = random.Random(seed); x0, y0, x1, y1 = bbox(region); d = ''
    y = y0
    while y < y1:
        x = x0 + rnd.random() * spacing * 0.5
        while x < x1:
            px, py = x + (rnd.random() - 0.5) * spacing * 0.8, y + (rnd.random() - 0.5) * spacing * 0.8
            if keep is None or keep(px, py):
                a = flow(px, py) + (rnd.random() - 0.5) * 0.35; L = length[0] + rnd.random() * (length[1] - length[0])
                ex, ey = px + math.cos(a) * L, py + math.sin(a) * L
                mx, my = (px + ex) / 2 - math.sin(a) * L * curve * (rnd.random() - 0.3), (py + ey) / 2 + math.cos(a) * L * curve * (rnd.random() - 0.3)
                if pip((px, py), region) and pip((ex, ey), region) and pip((mx, my), region) and (hole is None or not (pip((px, py), hole) or pip((ex, ey), hole))):
                    d += f'M{q(px)} {q(py)}Q{q(mx)} {q(my)} {q(ex)} {q(ey)}'
            x += spacing
        y += spacing * 0.8
    return d

def tufts(pts, amp=0.5, step=0.9, seed=3, skip=()):
    """Replace each edge with a run of small points (fur tufts) leaning along the edge direction; edges index in skip stay straight."""
    rnd = random.Random(seed); out = []
    n = len(pts)
    for i in range(n):
        a, b = pts[i], pts[(i + 1) % n]
        out.append(a)
        if i in skip: continue
        L = math.hypot(b[0] - a[0], b[1] - a[1]); k = int(L / step)
        if k < 1: continue
        dx, dy = (b[0] - a[0]) / L, (b[1] - a[1]) / L; nx, ny = dy, -dx
        for j in range(1, k + 1):
            t = (j - 0.5) / (k + 0.0) * 1.0
            t = min(t, 0.97)
            base = (a[0] + dx * L * t, a[1] + dy * L * t)
            tip = (base[0] + nx * amp * (0.5 + rnd.random()) + dx * amp * 0.9, base[1] + ny * amp * (0.5 + rnd.random()) + dy * amp * 0.9)
            valley = (base[0] + dx * step * 0.45 - nx * amp * 0.15, base[1] + dy * step * 0.45 - ny * amp * 0.15)
            out.append(tip); out.append(valley)
    return out
