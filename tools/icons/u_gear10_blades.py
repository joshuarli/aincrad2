"""Katana and nodachi: a long single-edged blade with a slight curve, a round guard and a long wrapped grip."""
from weapons3 import *

def katana(L=34.0, bow=0.006):
    w = W()
    b0 = 11.5; tip = b0 + L
    def c(s): return bow * (s - b0) ** 2 * (1 if L < 40 else 0.8)   # curve of the spine
    half = 1.6 if L < 40 else 1.5
    ss = [b0 + (tip - 3 - b0) * i / 7 for i in range(8)]
    e = lambda s: c(s) - half      # edge side (lower)
    sp = lambda s: c(s) + half     # spine side (upper, lit)
    w.poly('a', [(s, e(s)) for s in ss] + [(tip, c(tip) + 0.1)] + [(s, sp(s)) for s in reversed(ss)])
    w.poly('a-light', [(s, c(s) + 0.2) for s in ss] + [(tip - 1.5, c(tip - 1.5) + 0.35)] + [(s, sp(s)) for s in reversed(ss)])
    sh = [(s, e(s)) for s in ss] + [(tip - 1.2, c(tip - 1.2) - 0.1)] + [(s, c(s) - 0.2) for s in reversed(ss)]
    w.poly('a-shade', sh)
    w.hair(sh, 45, 0.5)
    w.line([(s, c(s) + 0.2) for s in ss[1:] + [tip - 2]])        # hamon line
    w.line([(s, sp(s) - 0.35) for s in ss[:-1]])
    # habaki
    w.poly('c', [(b0 - 1.6, e(b0) - 0.2), (b0 - 1.6, sp(b0) + 0.2), (b0 + 0.9, sp(b0 + 0.9) + 0.2), (b0 + 0.9, e(b0 + 0.9) - 0.2)])
    w.line([(b0 - 0.4, e(b0) - 0.1), (b0 - 0.4, sp(b0) + 0.1)])
    # tsuba: round guard seen at a slant
    g1 = b0 - 1.6
    w.poly('c', octa(g1 - 0.6, 0, 3.9))
    w.poly('c-shade', [(g1 - 0.4, -0.1), (g1 - 1.8, -2.9), (g1 - 0.6, -3.85), (g1 + 1.4, -2.6), (g1 + 2.5, -0.4)])
    w.line([(g1 - 0.9, 3.2), (g1 + 1.2, 1.2)]); w.dot(g1 - 0.6, 0, 0.45)
    # grip: long, diamond wrap
    g0 = 3.0; ge = g1 - 1.6
    w.poly('b', [(g0, 1.15), (g0, -1.15), (ge, -1.15), (ge, 1.15)])
    w.poly('b-shade', [(g0, -0.1), (g0, -1.15), (ge, -1.15), (ge, -0.1)])
    s = g0 + 0.8
    while s < ge - 1.0:
        w.line([(s, -1.15), (s + 1.1, 0), (s, 1.15)]); s += 1.5
    w.poly('c', [(g0 - 1.4, -1.35), (g0 - 1.4, 1.35), (g0 + 0.2, 1.35), (g0 + 0.2, -1.35)])
    w.poly('c-shade', [(g0 - 1.4, -0.1), (g0 - 1.4, -1.35), (g0 + 0.2, -1.35), (g0 + 0.2, -0.1)])
    return w

if __name__ == '__main__':
    katana().save('katana', 'a: blade  b: grip wrap  c: guard and fittings')
    katana(L=44, bow=0.0075).save('nodachi', 'a: blade  b: grip wrap  c: guard and fittings')
