"""Spline helpers (scratch). Points are (x,y) or (x,y,'k') for a corner. Output is absolute cubic paths on a quarter grid."""
def q(v):
    v = round(v * 20) / 20
    s = ('%.2f' % v).rstrip('0').rstrip('.')
    return s if s != '-0' else '0'

def _seg(p0, p1, p2, p3, k=1/6):
    c1 = (p1[0] + (p2[0] - p0[0]) * k, p1[1] + (p2[1] - p0[1]) * k)
    c2 = (p2[0] - (p3[0] - p1[0]) * k, p2[1] - (p3[1] - p1[1]) * k)
    return c1, c2

def smooth(pts, closed=True, k=1/6):
    """Catmull-Rom through pts; corners ('k') break tangents. Returns a path d."""
    P = [(p[0], p[1]) for p in pts]; K = [len(p) > 2 for p in pts]
    n = len(P)
    def at(i):
        return P[i % n] if closed else P[min(max(i, 0), n - 1)]
    def tan_prev(i):  # point before i for tangent at i, honoring corners
        return at(i - 1)
    d = f'M{q(P[0][0])} {q(P[0][1])}'
    last = n if closed else n - 1
    for i in range(last):
        a, b = at(i), at(i + 1)
        pa = at(i - 1) if not K[i % n] else a
        pb = at(i + 2) if not K[(i + 1) % n] else b
        if K[i % n] and K[(i + 1) % n]:
            d += f'L{q(b[0])} {q(b[1])}'; continue
        c1, c2 = _seg(pa, a, b, pb, k)
        d += f'C{q(c1[0])} {q(c1[1])} {q(c2[0])} {q(c2[1])} {q(b[0])} {q(b[1])}'
    return d + ('Z' if closed else '')

def poly(pts, close=True):
    d = 'M' + ' '.join(f'{q(x)} {q(y)}' for x, y in pts[:1]) + ''.join(f'L{q(x)} {q(y)}' for x, y in pts[1:])
    return d + ('Z' if close else '')

def rround(pts, r=1.0):
    """Polygon with rounded corners (quadratic)."""
    n = len(pts); d = ''
    import math
    for i in range(n):
        p0, p1, p2 = pts[i - 1], pts[i], pts[(i + 1) % n]
        def toward(a, b, dist):
            L = math.hypot(b[0] - a[0], b[1] - a[1]); t = min(dist, L / 2) / L
            return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        s, e = toward(p1, p0, r), toward(p1, p2, r)
        d += ('M' if i == 0 else 'L') + f'{q(s[0])} {q(s[1])}' + f'Q{q(p1[0])} {q(p1[1])} {q(e[0])} {q(e[1])}'
    return d + 'Z'

def mirror(pts, cx=12):
    return [(2 * cx - p[0],) + tuple(p[1:]) for p in pts]

import math, re

def hatch(pts, angle=45, gap=0.9, inset=0.0):
    """Parallel lines at `angle` degrees clipped to polygon pts (design units). Returns one path d of open segments."""
    a = math.radians(angle); ca, sa = math.cos(a), math.sin(a)
    R = [(x * ca + y * sa, -x * sa + y * ca) for x, y in pts]
    ys = [p[1] for p in R]; y0, y1 = min(ys), max(ys)
    d = ''
    y = (math.floor(y0 / gap) + 1) * gap
    n = len(R)
    while y < y1:
        xs = []
        for i in range(n):
            (xa, ya), (xb, yb) = R[i], R[(i + 1) % n]
            if (ya <= y < yb) or (yb <= y < ya):
                xs.append(xa + (y - ya) * (xb - xa) / (yb - ya))
        xs.sort()
        for k in range(0, len(xs) - 1, 2):
            xa, xb = xs[k] + inset, xs[k + 1] - inset
            if xb - xa > 0.15:
                p = (xa * ca - y * sa, xa * sa + y * ca); r = (xb * ca - y * sa, xb * sa + y * ca)
                d += f'M{q(p[0])} {q(p[1])}L{q(r[0])} {q(r[1])}'
        y += gap
    return d

def seg(*pts):
    return 'M' + 'L'.join(f'{q(x)} {q(y)}' for x, y in pts)

def scale_d(d, k=3):
    """multiply every coordinate of an absolute path by k (H/V take one number)."""
    def num(m): 
        v = float(m.group(0)) * k
        s = ('%.1f' % v).rstrip('0').rstrip('.')
        return s if s != '-0' else '0'
    return re.sub(r'-?\d+\.?\d*', num, d)

def inset(pts, d):
    """Offset a simple polygon inward by d (mitred)."""
    n = len(pts)
    def unit(a, b):
        L = math.hypot(b[0] - a[0], b[1] - a[1]) or 1
        return ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
    def build(sign):
        out = []
        for i in range(n):
            p0, p1, p2 = pts[i - 1], pts[i], pts[(i + 1) % n]
            e1, e2 = unit(p0, p1), unit(p1, p2)
            n1 = (-e1[1] * sign, e1[0] * sign); n2 = (-e2[1] * sign, e2[0] * sign)
            k = d / (1 + n1[0] * n2[0] + n1[1] * n2[1] + 1e-9)
            out.append((p1[0] + (n1[0] + n2[0]) * k, p1[1] + (n1[1] + n2[1]) * k))
        return out
    def area(p): return abs(sum(p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1] for i in range(n))) / 2
    a, b = build(1), build(-1)
    return a if area(a) < area(b) else b

def stitch(pts, on=0.7, off=0.55, closed=False):
    """Dashes along a polyline."""
    P = list(pts) + ([pts[0]] if closed else [])
    d = ''; carry = 0.0; drawing = True; rem = on
    for i in range(len(P) - 1):
        (x0, y0), (x1, y1) = P[i], P[i + 1]
        L = math.hypot(x1 - x0, y1 - y0)
        if L == 0: continue
        ux, uy = (x1 - x0) / L, (y1 - y0) / L
        pos = 0.0
        while pos < L - 1e-9:
            step = min(rem, L - pos)
            if drawing: d += f'M{q(x0 + ux * pos)} {q(y0 + uy * pos)}L{q(x0 + ux * (pos + step))} {q(y0 + uy * (pos + step))}'
            pos += step; rem -= step
            if rem <= 1e-9:
                drawing = not drawing; rem = on if drawing else off
    return d

def poly_area(pts):
    return abs(sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1] for i in range(len(pts)))) / 2

def ribbon(center, widths):
    """Return (left, right) offset point lists for a centreline with half-widths."""
    n = len(center); L = []; R = []
    for i in range(n):
        a = center[max(i - 1, 0)]; b = center[min(i + 1, n - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]; m = math.hypot(dx, dy) or 1
        nx, ny = -dy / m, dx / m
        w = widths[i]
        L.append((center[i][0] + nx * w, center[i][1] + ny * w)); R.append((center[i][0] - nx * w, center[i][1] - ny * w))
    return L, R

def bez(p0, p1, p2, p3, n=12):
    out = []
    for i in range(n + 1):
        t = i / n; u = 1 - t
        out.append((u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0],
                    u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1]))
    return out

def path_through(pts, n=10):
    """Catmull-Rom sampled polyline through pts."""
    out = []
    P = [pts[0]] + list(pts) + [pts[-1]]
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for k in range(n):
            t = k / n; t2 = t * t; t3 = t2 * t
            out.append((0.5 * ((2 * p1[0]) + (-p0[0] + p2[0]) * t + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2 + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3),
                        0.5 * ((2 * p1[1]) + (-p0[1] + p2[1]) * t + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2 + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3)))
    out.append(pts[-1]); return out
