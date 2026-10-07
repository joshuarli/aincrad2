import math
from author import *
from sp import *

class W:
    """45-degree frame; s runs to the tip (upper right), t across (positive = upper left, the lit side)."""
    def __init__(self): self.els = []; self.lines = []
    @staticmethod
    def P(s, t): return ((s - t) / 2, -(s + t) / 2)
    def _m(self, pts): return [self.P(p[0], p[1]) + tuple(p[2:]) for p in pts]
    def poly(self, cls, pts, inner=False): self.els.append((cls, ('poly', self._m(pts)), inner))
    def sm(self, cls, pts, inner=False): self.els.append((cls, ('sm', self._m(pts)), inner))
    def line(self, pts): self.lines.append(self._m(pts))
    def save(self, name, slots, dx=0, dy=0, center=True):
        allp = [p for _, (k, pts), _ in self.els for p in pts] + [p for l in self.lines for p in l]
        xs = [p[0] for p in allp]; ys = [p[1] for p in allp]
        k = min(1.0, 19.5 / max(max(xs) - min(xs), max(ys) - min(ys)))
        if k < 1.0:
            cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
            f = lambda pts: [(cx + (p[0] - cx) * k, cy + (p[1] - cy) * k) + tuple(p[2:]) for p in pts]
            self.els = [(c, (kk, f(pts)), i) for c, (kk, pts), i in self.els]
            self.lines = [f(l) for l in self.lines]
            allp = [p for _, (kk, pts), _ in self.els for p in pts] + [p for l in self.lines for p in l]
            xs = [p[0] for p in allp]; ys = [p[1] for p in allp]
        ox = round((12 - (min(xs) + max(xs)) / 2) * 4) / 4 if center else dx
        oy = round((12 - (min(ys) + max(ys)) / 2) * 4) / 4 if center else dy
        sh = lambda pts: [(p[0] + ox, p[1] + oy) + tuple(p[2:]) for p in pts]
        items = []
        for cls, (k, pts), inner in self.els:
            d = smooth(sh(pts), True) if k == 'sm' else poly([(p[0], p[1]) for p in sh(pts)])
            items.append((cls, d, inner) if inner else (cls, d))
        lines = [poly([(p[0], p[1]) for p in sh(l)], close=False) for l in self.lines]
        raw(name, slots, items, lines=lines, check=False)
        return (min(xs) + ox, max(xs) + ox, min(ys) + oy, max(ys) + oy)

def disc(s0, r, n=8, ts=1.0):
    return [(s0 + r * math.cos(2 * math.pi * i / n), ts * r * math.sin(2 * math.pi * i / n)) for i in range(n)]

def bands(w, cls, s0, s1, t0, t1, tip=None):
    """a light band on the +t side, shade band on the -t side, over a blade of half width t1."""

def sword(name, L=32, blade=2.25, grip=6, guard=4.25, pommel=1.6, ricasso=0):
    w = W()
    g0 = 2 * pommel + 0.25
    g1 = g0 + grip
    b0 = g1 + 2
    tip = L
    w.poly('a', [(b0 - 0.5, blade), (tip - 9, blade), (tip - 3.5, blade * 0.5), (tip, 0), (tip - 3.5, -blade * 0.5), (tip - 9, -blade), (b0 - 0.5, -blade)])
    w.poly('a-light', [(b0, blade * 0.15), (b0, blade), (tip - 9, blade), (tip - 3.5, blade * 0.5), (tip - 5.5, blade * 0.15)])
    w.poly('a-shade', [(b0, -blade * 0.15), (b0, -blade), (tip - 9, -blade), (tip - 3.5, -blade * 0.5), (tip - 5.5, -blade * 0.15)])
    w.sm('b', [(g0, 1.15, 'k'), (g0, -1.15, 'k'), (g1, -1.15, 'k'), (g1, 1.15, 'k')])
    w.poly('b-shade', [(g0, -0.1), (g0, -1.15), (g1, -1.15), (g1, -0.1)])
    for s_ in range(int(g0) + 1, int(g1) - 1, 2): w.line([(s_, -1.15), (s_ + 1, 1.15)])
    w.sm('c', [(g1, -guard, 'k'), (g1 + 0.5, -guard - 0.75), (g1 + 1.75, -guard - 0.5, 'k'), (g1 + 2, -guard + 1), (g1 + 2, guard - 1), (g1 + 1.75, guard + 0.5, 'k'), (g1 + 0.5, guard + 0.75), (g1, guard, 'k')])
    w.poly('c-shade', [(g1, -0.1), (g1, -guard + 0.2), (g1 + 1.5, -guard + 0.2), (g1 + 1.6, -0.1)])
    w.sm('c', [(p[0], p[1]) for p in disc(pommel, pommel, 8, 1.0)])
    return w

def sabre(name):
    w = W()
    # curved blade: centreline t = 0.0042*(s-13)^2 bending toward +t; edge on the -t side
    s0, s1 = 12.5, 31
    def c(s): return 0.012 * (s - s0) ** 2
    pts_edge = [(s, c(s) - 2.0 + (0.04 * (s - 24) ** 2 * 0 )) for s in (13, 17, 21, 25, 28.5)]
    spine = [(s, c(s) + 1.6) for s in (28.5, 25, 21, 17, 13)]
    tip = (32, c(31.5) + 0.2, 'k')
    w.sm('a', [(13, c(13) - 2.0, 'k')] + [(s, c(s) - 2.0) for s in (17, 21, 25, 28.5)] + [tip] + [(s, c(s) + 1.6) for s in (28.5, 25, 21, 17)] + [(13, c(13) + 1.6, 'k')])
    w.poly('a-light', [(13.5, c(13.5) + 0.3), (13.5, c(13.5) + 1.5)] + [(s, c(s) + 1.5) for s in (17, 21, 25, 28)] + [(29.5, c(29.5) + 0.8)] + [(s, c(s) + 0.3) for s in (25, 21, 17)])
    w.poly('a-shade', [(13.5, c(13.5) - 0.5), (13.5, c(13.5) - 1.9)] + [(s, c(s) - 1.9) for s in (17, 21, 25)] + [(28, c(28) - 1.3)] + [(s, c(s) - 0.5) for s in (25, 21, 17)])
    w.sm('b', [(2.5, 1.25, 'k'), (2.5, -1.25, 'k'), (10.5, -1.25, 'k'), (10.5, 1.25, 'k')])
    w.poly('b-shade', [(2.5, -0.1), (2.5, -1.25), (10.5, -1.25), (10.5, -0.1)])
    for s in (4.5, 6.5, 8.5): w.line([(s, -1.25), (s + 1, 1.25)])
    w.sm('c', [(10.5, -3.5, 'k'), (11.0, -4.0), (12.0, -3.5, 'k'), (12.5, 2.75, 'k'), (11.5, 3.25), (10.5, 2.75, 'k')])
    w.sm('c', disc(1.5, 1.5, 8))
    # knuckle bow on the -t side
    w.sm('c', [(11.0, -3.2, 'k'), (8.0, -4.2), (4.0, -3.6), (1.5, -2.6, 'k'), (1.5, -1.6, 'k'), (4.0, -2.4), (8.0, -3.1), (10.8, -2.6, 'k')])
    return w

def rapier():
    w = W()
    w.poly('a', [(15, 0.9), (33, 0.5), (36, 0), (33, -0.5), (15, -0.9)])
    w.poly('a-light', [(15, 0.1), (15, 0.9), (33, 0.5), (34.5, 0.1)])
    w.sm('b', [(4.5, 1.0, 'k'), (4.5, -1.0, 'k'), (10.5, -1.0, 'k'), (10.5, 1.0, 'k')])
    w.poly('b-shade', [(4.5, -0.1), (4.5, -1.0), (10.5, -1.0), (10.5, -0.1)])
    for s in (6, 8): w.line([(s, -1.0), (s + 1, 1.0)])
    # cup guard
    w.sm('c', [(10.5, -3.5, 'k'), (11.5, -4.25), (13.5, -3.5), (14.5, -1.5), (15, 0), (14.5, 1.5), (13.5, 3.5), (11.5, 4.25), (10.5, 3.5, 'k'), (11.25, 0)])
    w.poly('c-shade', [(11, -0.1), (11.2, -3.6), (13.5, -3.3), (14.4, -1.3), (14.8, -0.1)])
    w.sm('c', disc(2.5, 1.5, 8))
    return w

def spear():
    w = W()
    w.sm('b', [(0, 0.9, 'k'), (0, -0.9, 'k'), (31, -0.9, 'k'), (31, 0.9, 'k')])
    w.poly('b-shade', [(0, -0.1), (0, -0.9), (31, -0.9), (31, -0.1)])
    w.sm('c', [(-0.0, 1.2, 'k'), (-0.0, -1.2, 'k'), (2, -1.2, 'k'), (2, 1.2, 'k')]) if False else None
    w.sm('a', [(29.5, 1.0, 'k'), (31.5, 2.0), (34.5, 3.0), (37, 1.5), (40, 0, 'k'), (37, -1.5), (34.5, -3.0), (31.5, -2.0), (29.5, -1.0, 'k')])
    w.poly('a-light', [(31.5, 0.2), (32, 1.8), (34.5, 2.6), (37, 1.2), (38, 0.5), (36, 0.2)])
    w.poly('a-shade', [(31.5, -0.2), (32, -1.8), (34.5, -2.6), (37, -1.2), (38, -0.5), (36, -0.2)])
    w.sm('c', [(27.5, -1.4, 'k'), (27.5, 1.4, 'k'), (30.5, 1.4, 'k'), (30.5, -1.4, 'k')])
    w.poly('c-shade', [(27.5, -0.1), (27.5, -1.4), (30.5, -1.4), (30.5, -0.1)])
    w.sm('c', [(-0.5, -1.2, 'k'), (-0.5, 1.2, 'k'), (2, 1.2, 'k'), (2, -1.2, 'k')])
    return w

def mace():
    w = W()
    w.sm('b', [(0, 1.0, 'k'), (0, -1.0, 'k'), (22, -1.0, 'k'), (22, 1.0, 'k')])
    w.poly('b-shade', [(0, -0.1), (0, -1.0), (22, -1.0), (22, -0.1)])
    star = []
    for i in range(12):
        r = 4.4 if i % 2 == 0 else 2.9
        a = math.pi / 6 * i
        star.append((26.5 + r * math.cos(a), r * math.sin(a), 'k' if i % 2 == 0 else ''))
    star = [p[:2] + (('k',) if p[2] else ()) for p in star]
    w.sm('a', star)
    w.poly('a-light', [(24.5, 0.3), (24.5, 2.6), (26.5, 3.2), (28, 2.4), (26.5, 0.3)])
    w.poly('a-shade', [(24.5, -0.3), (24.5, -2.6), (26.5, -3.2), (28, -2.4), (26.5, -0.3)])
    w.sm('c', [(21.0, -1.6, 'k'), (21.0, 1.6, 'k'), (23, 1.6, 'k'), (23, -1.6, 'k')])
    w.sm('c', [(-0.5, -1.4, 'k'), (-0.5, 1.4, 'k'), (1.5, 1.4, 'k'), (1.5, -1.4, 'k')])
    return w

def build_all():
    sword('sword', L=33, blade=2.25, grip=6, guard=4.25).save('sword', 'a: blade  b: grip  c: guard and pommel')
    sword('greatsword', L=44, blade=2.75, grip=10, guard=5.25).save('greatsword', 'a: blade  b: grip  c: guard and pommel')
    sabre('sabre').save('sabre', 'a: blade  b: grip  c: guard, bow and pommel')
    rapier().save('rapier', 'a: blade  b: grip  c: cup and pommel')
    spear().save('spear', 'a: head  b: shaft  c: socket and butt')
    mace().save('mace', 'a: head  b: haft  c: fittings')
if __name__ == '__main__': build_all()
