"""Helpers for the creatures-b shapes (floors 7 to 10). Not a shape script: build.sh only runs u_*.py."""
from author import *
from sp import *
from c_heads import strokes, sq

def S(pts, closed=True): return smooth(pts, closed)
def tr(pts, dx=0, dy=0): return [(x + dx, y + dy) for x, y in pts]
def sc(pts, k, cx=12, cy=12): return [(cx + (x - cx) * k, cy + (y - cy) * k) for x, y in pts]
def eye(x, y, r=0.26): return sq(x, y, r)
def pole(x0, y0, x1, y1, w=1.2):
    """a straight shaft from (x0,y0) to (x1,y1), w wide"""
    dx, dy = x1 - x0, y1 - y0; m = math.hypot(dx, dy); nx, ny = -dy / m * w / 2, dx / m * w / 2
    return [(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)]

def rot(lists, deg, cx=12, cy=12):
    """rotate several point lists together (clockwise on screen for positive deg)"""
    a = math.radians(deg); c, s = math.cos(a), math.sin(a)
    return [[(cx + (p[0] - cx) * c - (p[1] - cy) * s, cy + (p[0] - cx) * s + (p[1] - cy) * c) + tuple(p[2:]) for p in pts] for pts in lists]
def fit(items, lo=2.2, hi=21.8):
    """items: list of point lists; scale and slide them all together into the margin box"""
    xs = [p[0] for it in items for p in it]; ys = [p[1] for it in items for p in it]
    k = min((hi - lo) / (max(xs) - min(xs)), (hi - lo) / (max(ys) - min(ys)))
    cx, cy = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2
    return [[(12 + (p[0] - cx) * k, 12 + (p[1] - cy) * k) + tuple(p[2:]) for p in it] for it in items]

def tube(center, w0, w1=None, n=8, taper_head=0.0):
    """a ribbon along a Catmull-Rom path; widths run w0 at the first point to w1 at the last. Returns (polygon points, centre samples, left, right)."""
    w1 = w0 if w1 is None else w1
    c = path_through(center, n); m = len(c)
    ws = [w0 + (w1 - w0) * (i / (m - 1)) for i in range(m)]
    L, R = ribbon(c, ws)
    return L + R[::-1], c, L, R
def cross(L, R, step=4, start=2, end=2, gap=1):
    return ''.join(seg(L[i], R[i]) for i in range(start, len(L) - end, step))
