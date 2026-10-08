"""Helpers for the creatures-a scripts (not a shape script)."""
from author import *
from sp import *
from c_heads import strokes, sq

def limb(pts, w0=0.5, w1=0.3, n=6):
    c = path_through(pts, n)
    m = len(c); ws = [w0 + (w1 - w0) * i / max(1, m - 1) for i in range(m)]
    L, R = ribbon(c, ws)
    return poly(L + R[::-1])

def mir(pts): return mirror(pts)

def both(pts):
    """polygon string for a polygon and its mirror image"""
    return poly(pts) + poly(mirror(pts))

def sm(pts, closed=True): return smooth(pts, closed)

def wr(s):
    """a polygon list -> one path of several subpaths"""
    return ''.join(s)
