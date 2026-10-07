import math
from author import *
from sp import *

class W:
    """45-degree frame; s runs to the tip (upper right), t across (positive = upper left, the lit side)."""
    def __init__(self): self.els = []; self.lines = []; self.hairs = []; self.fills = []
    @staticmethod
    def P(s, t): return ((s - t) / 2, -(s + t) / 2)
    def _m(self, pts): return [self.P(p[0], p[1]) + tuple(p[2:]) for p in pts]
    def poly(self, cls, pts, inner=False): self.els.append((cls, ('poly', self._m(pts)), inner))
    def sm(self, cls, pts, inner=False): self.els.append((cls, ('sm', self._m(pts)), inner))
    def line(self, pts): self.lines.append(('p', self._m(pts)))
    def stitch(self, pts): self.lines.append(('s', self._m(pts)))
    def hair(self, pts, angle=45, gap=0.5): self.hairs.append((self._m(pts), angle, gap))
    def dot(self, s, t, r=0.5): self.fills.append(self._m(octa(s, t, r)))
    def _all(self):
        a = [p for _, (k, pts), _ in self.els for p in pts]
        a += [p for _, l in self.lines for p in l]
        return a
    def save(self, name, slots):
        allp = self._all()
        xs = [p[0] for p in allp]; ys = [p[1] for p in allp]
        k = min(1.0, 19.5 / max(max(xs) - min(xs), max(ys) - min(ys)))
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        ox, oy = 12 - cx, 12 - cy
        def f(pts): return [((p[0] - cx) * k + 12, (p[1] - cy) * k + 12) + tuple(p[2:]) for p in pts]
        items = []
        for cls, (kk, pts), inner in self.els:
            d = smooth(f(pts), True) if kk == 'sm' else poly([(p[0], p[1]) for p in f(pts)])
            items.append((cls, d, inner) if inner else (cls, d))
        lines = []
        for kind, l in self.lines:
            pp = [(p[0], p[1]) for p in f(l)]
            lines.append(poly(pp, close=False) if kind == 'p' else stitch(pp))
        hairs = [hatch([(p[0], p[1]) for p in f(pts)], ang, gap) for pts, ang, gap in self.hairs]
        fills = [[(p[0], p[1]) for p in f(pts)] for pts in self.fills]
        raw(name, slots, items, lines=lines, hair=hairs, fills=fills, check=False)

def octa(s, t, r):
    return [(s + r * math.cos(math.pi / 4 * i + math.pi / 8), t + r * math.sin(math.pi / 4 * i + math.pi / 8)) for i in range(8)]

def haft(w, s0, s1, half=0.95, cls='b', grain=True):
    w.poly(cls, [(s0, half), (s0, -half), (s1, -half), (s1, half)])
    w.poly(cls + '-light', [(s0, 0.35), (s0, half), (s1, half), (s1, 0.35)])
    w.poly(cls + '-shade', [(s0, -0.1), (s0, -half), (s1, -half), (s1, -0.1)])
    if grain:
        s = s0 + 1.5; i = 0
        while s < s1 - 2:
            ln = 2.5 + (i * 7 % 4) * 0.8; t = (-0.35, 0.3, -0.05, 0.5)[i % 4] * half
            w.line([(s, t), (min(s + ln, s1 - 1), t)]); s += 3.2 + (i * 5 % 3) * 0.7; i += 1

def band(w, s0, s1, half=1.4, cls='c'):
    w.poly(cls, [(s0, half), (s0, -half), (s1, -half), (s1, half)])
    w.poly(cls + '-shade', [(s0, -0.05), (s0, -half), (s1, -half), (s1, -0.05)])
    w.line([(s0 + 0.55, half - 0.1), (s0 + 0.55, -half + 0.1)])
    if s1 - s0 > 1.6: w.line([(s1 - 0.55, half - 0.1), (s1 - 0.55, -half + 0.1)])

def wrap(w, g0, g1, half, step=1.25):
    s = g0 + 0.9
    while s < g1 - 0.9:
        w.line([(s, -half), (s + 1.0, half)]); s += step

def blade_marks(w, b0, edge_end, tip, blade):
    w.line([(b0 + 1.5, 0), (tip - 3.2, 0)])
    w.line([(b0 + 0.5, blade - 0.75), (edge_end, blade - 0.75), (tip - 4.2, blade * 0.5 - 0.4)])

def sword(L=33, blade=2.25, grip=6, guard=4.25, pommel=1.6):
    w = W()
    g0 = 2 * pommel + 0.25; g1 = g0 + grip; b0 = g1 + 2; tip = L
    w.poly('a', [(b0 - 0.5, blade), (tip - 9, blade), (tip - 3.5, blade * 0.5), (tip, 0), (tip - 3.5, -blade * 0.5), (tip - 9, -blade), (b0 - 0.5, -blade)])
    w.poly('a-light', [(b0, blade * 0.12), (b0, blade), (tip - 9, blade), (tip - 3.5, blade * 0.5), (tip - 5.5, blade * 0.12)])
    w.poly('a-shade', [(b0, -blade * 0.12), (b0, -blade), (tip - 9, -blade), (tip - 3.5, -blade * 0.5), (tip - 5.5, -blade * 0.12)])
    w.hair([(b0, -blade * 0.12), (b0, -blade), (tip - 9, -blade), (tip - 3.5, -blade * 0.5), (tip - 5.5, -blade * 0.12)], 45, 0.5)
    blade_marks(w, b0, tip - 9, tip, blade)
    w.line([(b0 + 0.9, blade), (b0 + 0.9, -blade)])
    w.poly('b', [(g0, 1.15), (g0, -1.15), (g1, -1.15), (g1, 1.15)])
    w.poly('b-shade', [(g0, -0.1), (g0, -1.15), (g1, -1.15), (g1, -0.1)])
    wrap(w, g0, g1, 1.15)
    w.poly('c', [(g1, -guard), (g1 + 0.5, -guard - 0.75), (g1 + 1.75, -guard - 0.5), (g1 + 2, -guard + 1), (g1 + 2, guard - 1), (g1 + 1.75, guard + 0.5), (g1 + 0.5, guard + 0.75), (g1, guard)])
    w.poly('c-shade', [(g1, -0.1), (g1, -guard), (g1 + 1.75, -guard - 0.5), (g1 + 2, -guard + 1), (g1 + 1.6, -0.1)])
    w.line([(g1 + 1.0, -guard + 0.2), (g1 + 1.0, guard - 0.2)])
    w.dot(g1 + 1.0, guard - 0.9, 0.35); w.dot(g1 + 1.0, -guard + 0.9, 0.35)
    w.poly('c', octa(pommel, 0, pommel))
    w.poly('c-shade', [(pommel + 0.1, -0.1), (pommel + 0.7, -pommel + 0.3), (pommel * 2 - 0.4, -0.7), (pommel * 2 - 0.1, 0)])
    w.line([(pommel * 2 + 0.0, 0.0), (pommel * 2 + 0.35, 0.0)])
    w.dot(pommel, 0, 0.3)
    return w

def sabre():
    w = W()
    def c(s): return 0.012 * (s - 12.5) ** 2
    e = lambda s: c(s) - 1.9
    sp_ = lambda s: c(s) + 1.7
    w.poly('a', [(13, e(13)), (17, e(17)), (21, e(21)), (25, e(25)), (28.5, e(28.5)), (32, c(32.5) + 0.3), (28.5, sp_(28.5)), (25, sp_(25)), (21, sp_(21)), (17, sp_(17)), (13, sp_(13))])
    w.poly('a-light', [(13.5, c(13.5) + 0.35), (13.5, sp_(13.5)), (17, sp_(17)), (21, sp_(21)), (25, sp_(25)), (28.5, sp_(28.5) - 0.2), (30, c(30) + 0.8), (25, c(25) + 0.35), (17, c(17) + 0.35)])
    w.poly('a-shade', [(13.5, c(13.5) - 0.3), (13.5, e(13.5)), (17, e(17)), (21, e(21)), (25, e(25)), (28.5, e(28.5)), (30.5, c(30.5) - 0.2), (25, c(25) - 0.3), (17, c(17) - 0.3)])
    w.hair([(13.5, c(13.5) - 0.3), (13.5, e(13.5)), (17, e(17)), (21, e(21)), (25, e(25)), (28.5, e(28.5)), (30.5, c(30.5) - 0.2), (25, c(25) - 0.3), (17, c(17) - 0.3)], 45, 0.5)
    w.line([(s_, c(s_) + 0.35) for s_ in (14, 18, 22, 26, 29.5)])
    w.line([(s_, e(s_) + 0.6) for s_ in (14, 18, 22, 26, 28.5)])
    w.poly('b', [(2.5, 1.2), (2.5, -1.2), (10.5, -1.2), (10.5, 1.2)])
    w.poly('b-shade', [(2.5, -0.1), (2.5, -1.2), (10.5, -1.2), (10.5, -0.1)])
    wrap(w, 2.5, 10.5, 1.2)
    w.poly('c', [(10.5, -3.5), (11, -4), (12, -3.5), (12.5, 2.75), (11.5, 3.25), (10.5, 2.75)])
    w.poly('c-shade', [(10.6, -3.4), (11, -3.9), (12, -3.4), (12.1, -0.2), (10.6, -0.2)])
    w.poly('c', octa(1.5, 0, 1.5))
    w.dot(1.5, 0, 0.3)
    # knuckle bow: a thin strap
    w.poly('c', [(11.0, -3.0), (8.0, -4.3), (4.5, -3.9), (1.9, -2.2), (1.4, -1.5), (2.4, -1.9), (4.8, -3.0), (8.0, -3.4), (10.6, -2.4)])
    w.line([(10.0, -3.0), (8.0, -3.8), (4.8, -3.45)])
    return w

def rapier():
    w = W()
    w.poly('a', [(15, 0.9), (33, 0.5), (36.5, 0), (33, -0.5), (15, -0.9)])
    w.poly('a-light', [(15, 0.1), (15, 0.9), (33, 0.5), (35, 0.1)])
    w.poly('a-shade', [(15, -0.1), (15, -0.9), (33, -0.5), (35, -0.1)])
    w.line([(15.5, 0), (35, 0)])
    w.poly('b', [(4.5, 1.0), (4.5, -1.0), (10.5, -1.0), (10.5, 1.0)])
    w.poly('b-shade', [(4.5, -0.1), (4.5, -1.0), (10.5, -1.0), (10.5, -0.1)])
    wrap(w, 4.5, 10.5, 1.0, 1.1)
    # cup guard
    w.poly('c', [(10.5, -3.5), (11.5, -4.25), (13.5, -3.6), (14.7, -1.7), (15.2, 0), (14.7, 1.7), (13.5, 3.6), (11.5, 4.25), (10.5, 3.5), (11.25, 0)])
    w.poly('c-shade', [(11, -0.1), (10.7, -3.5), (11.5, -4.1), (13.4, -3.5), (14.5, -1.6), (15, -0.1)])
    w.line([(11.6, 3.5), (12.6, 2.5), (13.2, 1.0)]); w.line([(11.6, -3.5), (12.6, -2.5), (13.2, -1.0)])
    w.poly('c', octa(2.5, 0, 1.5)); w.dot(2.5, 0, 0.3)
    w.line([(10.5, 0.0), (10.5, 0.0)])
    return w

def spear():
    w = W()
    haft(w, 0, 31, 0.9)
    w.poly('a', [(29.5, 1.0), (31.5, 2.0), (34.5, 3.0), (37, 1.5), (40.5, 0), (37, -1.5), (34.5, -3.0), (31.5, -2.0), (29.5, -1.0)])
    w.poly('a-light', [(31.5, 0.2), (32, 1.8), (34.5, 2.6), (37, 1.2), (38.5, 0.5), (36, 0.2)])
    w.poly('a-shade', [(31.5, -0.2), (32, -1.8), (34.5, -2.6), (37, -1.2), (38.5, -0.5), (36, -0.2)])
    w.hair([(31.5, -0.2), (32, -1.8), (34.5, -2.6), (37, -1.2), (38.5, -0.5), (36, -0.2)], 45, 0.5)
    w.line([(31.5, 0), (39.5, 0)])
    band(w, 27.5, 30.5, 1.4)
    band(w, -0.5, 2.0, 1.2)
    w.stitch([(5, 0.25), (12, 0.25)])
    return w

def mace():
    w = W()
    haft(w, 0, 22)
    star = []
    for i in range(12):
        r = 4.4 if i % 2 == 0 else 3.0
        a = math.pi / 6 * i
        star.append((26.5 + r * math.cos(a), r * math.sin(a)))
    w.poly('a', star)
    w.poly('a-light', [(24.5, 0.3), (24.5, 2.6), (26.5, 3.2), (28, 2.4), (26.5, 0.3)])
    w.poly('a-shade', [(24.5, -0.3), (24.5, -2.6), (26.5, -3.2), (28, -2.4), (26.5, -0.3)])
    w.hair([(24.5, -0.3), (24.5, -2.6), (26.5, -3.2), (28, -2.4), (26.5, -0.3)], 45, 0.5)
    w.line([(23.5, 0), (29.5, 0)])
    w.line([(26.5, -3.0), (26.5, 3.0)])
    w.poly('c', [(21.0, -1.6), (21.0, 1.6), (23, 1.6), (23, -1.6)])
    w.poly('c', [(-0.5, -1.4), (-0.5, 1.4), (1.5, 1.4), (1.5, -1.4)])
    return w

def hammer():
    w = W(); haft(w, 0, 23); band(w, 21, 23.5, 1.6)
    w.poly('a', [(23.5, 3.0), (23.5, -3.0), (24.0, -4.75), (28.5, -4.75), (29.0, -3.0), (29.0, 3.0), (28.5, 4.75), (24.0, 4.75)])
    w.poly('a-light', [(24.5, 1.0), (24.5, 4.25), (28.0, 4.25), (28.0, 1.0)])
    w.poly('a-shade', [(24.5, -1.0), (24.5, -4.25), (28.0, -4.25), (28.0, -1.0)])
    w.hair([(24.5, -1.0), (24.5, -4.25), (28.0, -4.25), (28.0, -1.0)], 45, 0.5)
    w.line([(24.2, 0), (28.8, 0)]); w.line([(25.0, 4.4), (28.0, 4.4)]); w.line([(25.0, -4.4), (28.0, -4.4)])
    w.dot(26.2, 3.6, 0.35); w.dot(26.2, -3.6, 0.35)
    band(w, -0.5, 1.5, 1.4)
    return w

def hatchet():
    w = W(); haft(w, 0, 19.5); band(w, 17.0, 19.5, 1.5)
    w.poly('a', [(19.5, 1.3), (19.5, -1.3), (20.5, -2.5), (23.5, -2.5), (24.0, 1.0), (25.5, 5.25), (22.5, 7.0), (19.5, 6.75), (16.5, 5.25), (18.0, 2.5)])
    w.poly('a-light', [(21, 2.5), (24.2, 2.5), (25, 4.6), (22.6, 6.0), (20, 5.9)])
    w.poly('a-shade', [(19.8, -0.9), (19.8, -1.2), (20.8, -2.1), (23.3, -2.1), (23.7, 0.5), (20.5, 1.2)])
    w.hair([(19.8, -0.9), (19.8, -1.2), (20.8, -2.1), (23.3, -2.1), (23.7, 0.5), (20.5, 1.2)], 45, 0.45)
    w.line([(17.4, 5.0), (19.8, 6.0), (22.5, 6.2), (25.0, 5.0)])
    w.line([(20.0, 2.6), (22.5, 2.4)])
    w.dot(20.2, 0, 0.35)
    return w

def greataxe():
    w = W(); haft(w, 0, 33, 1.0); band(w, 29.5, 33.5, 1.6); band(w, -0.5, 2.0, 1.5)
    w.poly('a', [(33.5, 1.6), (33.5, -1.6), (35, -2.4), (38.5, -2.4), (39.5, 1.0), (41.0, 7.0), (37.5, 11.0), (32.5, 11.5), (27.5, 9.5), (30.5, 5.5), (32.5, 2.5)])
    w.poly('a-light', [(33.5, 3.0), (39.2, 3.0), (40.2, 6.6), (37.0, 9.6), (33.0, 10.0), (30.0, 7.6)])
    w.poly('a-shade', [(34.2, -0.9), (34.2, -1.9), (38.2, -1.9), (38.8, 0.6), (35.5, 1.0)])
    w.hair([(34.2, -0.9), (34.2, -1.9), (38.2, -1.9), (38.8, 0.6), (35.5, 1.0)], 45, 0.45)
    w.line([(28.5, 9.2), (32.5, 10.7), (37.3, 10.2), (40.6, 6.8)])
    w.line([(33.5, 3.4), (38.0, 3.2)]); w.line([(31.5, 6.0), (37.5, 6.0)])
    w.dot(34.5, 0.2, 0.4); w.dot(37.0, 0.5, 0.4)
    return w

def staff():
    w = W(); haft(w, 0, 44, 1.05, 'a'); band(w, -0.5, 2.0, 1.45, 'b'); band(w, 42.0, 44.5, 1.45, 'b'); band(w, 21.0, 23.0, 1.4, 'b')
    return w

def halberd():
    w = W(); haft(w, 0, 36); band(w, 29.0, 32.5, 1.5, 'c'); band(w, -0.5, 1.5, 1.4, 'c')
    w.poly('a', [(31.5, -1.2), (30.0, -3.5), (29.0, -6.0), (32.0, -4.5), (35.0, -1.2)])
    w.poly('a', [(32.5, 1.2), (31.0, 3.5), (30.0, 6.5), (33.5, 7.75), (37.0, 6.5), (37.5, 3.5), (36.5, 1.2)])
    w.poly('a-light', [(32.5, 2.6), (36.5, 2.6), (36.5, 4.6), (33.5, 6.4), (31.0, 5.2)])
    w.hair([(31.5, -1.2), (30.0, -3.5), (29.0, -6.0), (32.0, -4.5), (35.0, -1.2)], 45, 0.45)
    w.poly('a', [(34.0, 1.3), (34.0, -1.3), (40.0, -1.0), (46.0, 0.0), (40.0, 1.0)])
    w.poly('a-shade', [(34.5, -0.1), (34.5, -1.0), (40.0, -0.8), (43.5, -0.2)])
    w.line([(34.5, 0), (45, 0)]); w.line([(30.5, 6.0), (33.5, 7.2), (36.5, 6.0)])
    w.dot(33.5, 3.5, 0.4)
    return w

def pick():
    w = W(); haft(w, 0, 23); band(w, -0.5, 1.5, 1.4); band(w, 21.0, 24.0, 1.6)
    w.poly('a', [(24.0, 1.3), (24.0, -2.8), (27.5, -2.8), (27.5, 1.3), (29.0, 4.5), (29.0, 8.0), (27.5, 11.0), (25.5, 7.5), (24.0, 4.0)])
    w.poly('a-light', [(24.5, 1.8), (27.0, 1.8), (28.2, 4.5), (28.2, 7.5), (27.4, 9.5), (26, 7.2), (24.5, 4.2)])
    w.poly('a-shade', [(24.5, -0.8), (24.5, -2.4), (27.2, -2.4), (27.2, -0.8)])
    w.hair([(24.5, -0.8), (24.5, -2.4), (27.2, -2.4), (27.2, -0.8)], 45, 0.45)
    w.line([(24.8, 1.0), (27.8, 4.6), (27.9, 8.0)]); w.line([(24.3, -0.9), (27.4, -0.9)])
    w.dot(25.7, -1.9, 0.35)
    return w

def rod():
    w = W()
    w.poly('b', [(1.5, 1.1), (1.5, -1.1), (11.5, -1.1), (11.5, 1.1)])
    w.poly('b-shade', [(1.5, -0.05), (1.5, -1.1), (11.5, -1.1), (11.5, -0.05)])
    w.line([(3, 0.6), (4.2, 0.6)]); w.line([(5.5, -0.3), (7, -0.3)]); w.line([(8, 0.5), (9.5, 0.5)])
    w.poly('c', [(-0.5, -1.2), (-0.5, 1.2), (1.5, 1.2), (1.5, -1.2)])
    w.poly('a', [(11.5, 0.8), (46.5, 0.3), (46.5, -0.3), (11.5, -0.8)])
    w.poly('a-light', [(11.5, 0.2), (11.5, 0.8), (46.5, 0.3), (46.5, 0.1)])
    w.poly('c', octa(5.5, -2.9, 1.9)); w.dot(5.5, -2.9, 0.4); w.line([(5.5, -1.1), (5.5, -2.0)])
    for s in (20, 29, 38): w.line([(s, 0.5), (s, 1.8), (s + 1.2, 1.8), (s + 1.2, 0.5)])
    for s in (12.5, 19.5, 28.5, 37.5): band(w, s, s + 0.9, 0.95, 'c')
    return w

def knife():
    w = W()
    w.poly('b', [(2.5, 1.4), (2.5, -1.4), (9.5, -1.4), (9.5, 1.4)])
    w.poly('b-shade', [(2.5, -0.05), (2.5, -1.4), (9.5, -1.4), (9.5, -0.05)])
    wrap(w, 2.5, 9.5, 1.4, 1.25)
    w.poly('c', [(9.5, 3.0), (9.5, -3.0), (11.0, -3.0), (11.0, 3.0)]); w.line([(10.25, 2.7), (10.25, -2.7)])
    w.poly('c', octa(1.5, 0, 1.5)); w.dot(1.5, 0, 0.3)
    w.poly('a', [(11.0, 1.75), (11.0, -2.25), (15.0, -2.4), (20.0, -1.9), (24.0, -0.8), (27.0, 0.6), (22.0, 1.4), (16.0, 1.75)])
    w.poly('a-light', [(11.5, 0.5), (11.5, 1.6), (16.0, 1.6), (22.0, 1.2), (24.5, 0.7), (18, 0.5)])
    w.poly('a-shade', [(11.5, -0.5), (11.5, -2.0), (15.0, -2.2), (20.0, -1.7), (23.5, -0.7), (18, -0.5)])
    w.hair([(11.5, -0.5), (11.5, -2.0), (15.0, -2.2), (20.0, -1.7), (23.5, -0.7), (18, -0.5)], 45, 0.45)
    w.line([(12, 0.3), (24.5, 0.1)]); w.line([(12, -1.9), (16, -2.0), (21, -1.55), (24, -0.6)])
    return w

def greatsword(): return sword(L=44, blade=2.75, grip=10, guard=5.25)

def build_all():
    for name, w, slots in [
        ('sword', sword(), 'a: blade  b: grip  c: guard and pommel'),
        ('greatsword', greatsword(), 'a: blade  b: grip  c: guard and pommel'),
        ('sabre', sabre(), 'a: blade  b: grip  c: guard, bow and pommel'),
        ('rapier', rapier(), 'a: blade  b: grip  c: cup and pommel'),
        ('spear', spear(), 'a: head  b: shaft  c: socket and butt'),
        ('mace', mace(), 'a: head  b: haft  c: fittings'),
        ('hammer', hammer(), 'a: head  b: haft  c: fittings'),
        ('hatchet', hatchet(), 'a: head  b: haft  c: binding'),
        ('greataxe', greataxe(), 'a: head  b: haft  c: bindings'),
        ('staff', staff(), 'a: pole  b: fittings'),
        ('halberd', halberd(), 'a: head  b: shaft  c: collar and butt'),
        ('pick', pick(), 'a: head  b: haft  c: fittings'),
        ('rod', rod(), 'a: rod  b: grip  c: butt and reel'),
        ('knife', knife(), 'a: blade  b: grip  c: guard and pommel')]:
        w.save(name, slots)
if __name__ == '__main__': build_all()
