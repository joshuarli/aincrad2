"""Helpers shared by the u_ingredients_a_*.py scripts (produce shapes). Does not draw anything itself."""
import math
from author import *
from sp import *
from c_heads import sq

def ell(cx, cy, rx, ry, rot=0.0, n=12, start=0.0):
    c, s = math.cos(rot), math.sin(rot); out = []
    for i in range(n):
        a = start + 2 * math.pi * i / n; x, y = rx * math.cos(a), ry * math.sin(a)
        out.append((cx + x * c - y * s, cy + x * s + y * c))
    return out

def leafshape(x0, y0, x1, y1, w):
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2; dx, dy = x1 - x0, y1 - y0; L = math.hypot(dx, dy); nx, ny = -dy / L * w, dx / L * w
    return [(x0, y0, 'k'), (x0 + dx * 0.3 + nx * 0.8, y0 + dy * 0.3 + ny * 0.8), (mx + nx, my + ny), (x0 + dx * 0.75 + nx * 0.7, y0 + dy * 0.75 + ny * 0.7), (x1, y1, 'k'),
            (x0 + dx * 0.75 - nx * 0.7, y0 + dy * 0.75 - ny * 0.7), (mx - nx, my - ny), (x0 + dx * 0.3 - nx * 0.8, y0 + dy * 0.3 - ny * 0.8)]

def lf(x0, y0, x1, y1, w): return smooth(leafshape(x0, y0, x1, y1, w), True)
def half(x0, y0, x1, y1, w):
    """the shaded half of a leaf (one side of the midrib)."""
    return smooth(leafshape(x0, y0, x1, y1, -abs(w) * 0.5), True)

def stem(x0, y0, x1, y1, w=0.45):
    L = math.hypot(x1 - x0, y1 - y0) or 1; nx, ny = -(y1 - y0) / L * w, (x1 - x0) / L * w
    return poly([(x0 + nx, y0 + ny), (x1 + nx * 0.6, y1 + ny * 0.6), (x1 - nx * 0.6, y1 - ny * 0.6), (x0 - nx, y0 - ny)])

def curve_stem(pts, w0=0.5, w1=0.3):
    """a ribbon along a smooth centreline."""
    from autoeng import flatten
    c = flatten(smooth(pts, False), 8)[0]; n = len(c); L = []; R = []
    for i in range(n):
        a, b = c[max(i - 1, 0)], c[min(i + 1, n - 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; d = math.hypot(dx, dy) or 1
        w = w0 + (w1 - w0) * i / (n - 1); L.append((c[i][0] - dy / d * w, c[i][1] + dx / d * w)); R.append((c[i][0] + dy / d * w, c[i][1] - dx / d * w))
    return poly(L + R[::-1]), c
