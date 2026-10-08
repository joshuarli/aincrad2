"""Small hard and soft pieces for floors 8 and 9 keys, materials and keepsakes: strut, wedge, clasp, husk, feather, sheath.
Same method as c_small.py: raw() with hand-made shade polygons, hatching along the form and a few light strokes."""
import math
from author import *
from sp import *


def _along(c, widths):
    L, R = ribbon(c, widths)
    return L, R


def strut():
    c = path_through([(4.5, 19.5), (8.0, 14.5), (13.0, 9.0), (19.5, 4.5)], 8)
    n = len(c)
    w = [1.5 - 1.0 * (i / (n - 1)) ** 1.3 + (0.25 if i < 3 else 0) for i in range(n)]
    L, R = ribbon(c, w)
    body = L + R[::-1]
    shade = c + R[::-1]
    knob = [(3.2, 18.0), (4.6, 17.2), (6.2, 17.8), (6.6, 19.4), (5.6, 20.8), (3.8, 20.8), (2.8, 19.6)]
    split = [c[i] for i in range(4, n - 5)]
    inner = ''.join(seg(c[i], c[i + 1]) for i in range(5, n - 6, 4))
    raw('strut', 'a: bone  b: root knob', [
        ('a', poly(body)),
        ('a-shade', poly(shade)),
        ('b', poly(knob)),
        ('b-shade', poly([(4.8, 20.8), (6.6, 19.4), (6.2, 17.8), (5.4, 19.4)])),
    ], hair=[hatch(shade, 40, 0.65)],
       lights={'a': ''.join(seg(L[i], L[i + 3]) for i in range(5, n - 8, 5)), 'b': 'M3.8 18.8L4.8 17.9'},
       lines=[seg(*[c[i] for i in range(6, n - 6, 2)])], check=False)


def wedge():
    # thin edge lower left, thick butt upper right
    top = [(3.5, 17.0), (17.0, 7.0), (21.5, 9.0), (8.0, 19.0)]
    side = [(8.0, 19.0), (21.5, 9.0), (21.5, 13.0), (8.0, 19.8)]
    butt = [(17.0, 7.0), (21.5, 9.0), (21.5, 13.0), (17.0, 11.0)]
    raw('wedge', 'a: wood  b: end grain', [
        ('a', poly(side)),
        ('a-shade', poly(side)),
        ('a', poly(top)),
        ('a-light', poly([(3.8, 17.0), (17.0, 7.3), (17.8, 7.7), (6.0, 17.0)])),
        ('b', poly(butt)),
        ('b-shade', poly([(19.2, 8.0), (21.5, 9.0), (21.5, 13.0), (19.2, 12.0)])),
    ], hair=[hatch(side, 20, 0.6), hatch([(19.2, 8.0), (21.5, 9.0), (21.5, 13.0), (19.2, 12.0)], 60, 0.5)],
       lights={'a': 'M6.5 16.6L15.0 10.4M9.5 17.9L17.0 12.4'},
       lines=['M17.0 7.0L17.0 11.0', 'M12.5 9.7L13.5 8.6', 'M8.0 19.0L8.0 19.8', 'M17.0 9.0L21.5 11.0M17.8 10.4L21.0 12.0'], check=False)


def clasp():
    # two opposed hooks, each on a small plate with a rivet
    pa = [(2.5, 9.0), (6.0, 9.0), (6.0, 15.0), (2.5, 15.0)]
    pb = [(18.0, 9.0), (21.5, 9.0), (21.5, 15.0), (18.0, 15.0)]
    ca = path_through([(6.0, 10.5), (11.5, 10.5), (14.2, 12.5), (13.5, 15.5), (11.0, 15.8)], 6)
    cb = path_through([(18.0, 13.5), (12.5, 13.5), (9.8, 11.2), (10.5, 8.0), (13.0, 8.0)], 6)
    La, Ra = ribbon(ca, [0.85] * len(ca)); Lb, Rb = ribbon(cb, [0.85] * len(cb))
    raw('clasp', 'a: iron  b: rivets', [
        ('a', poly(La + Ra[::-1])),
        ('a', poly(pa)), ('a-shade', poly([(4.5, 9.0), (6.0, 9.0), (6.0, 15.0), (4.5, 15.0)])),
        ('a', poly(Lb + Rb[::-1])),
        ('a', poly(pb)), ('a-shade', poly([(19.5, 9.0), (21.5, 9.0), (21.5, 15.0), (19.5, 15.0)])),
        ('b', poly([(3.2, 11.0), (4.6, 11.0), (4.6, 12.4), (3.2, 12.4)])),
        ('b', poly([(19.0, 11.4), (20.4, 11.4), (20.4, 12.8), (19.0, 12.8)])),
    ], hair=[hatch(Ra + Rb[::-1][:0], 50, 0.8)] if False else [hatch([(4.5, 9.0), (6.0, 9.0), (6.0, 15.0), (4.5, 15.0)], 60, 0.5), hatch([(19.5, 9.0), (21.5, 9.0), (21.5, 15.0), (19.5, 15.0)], 60, 0.5)],
       lights={'a': 'M6.6 10.0L11.0 10.0M17.4 13.0L13.2 13.0M3.0 9.6L5.0 9.6M18.5 9.6L20.0 9.6'},
       lines=['M3.2 12.4L4.6 12.4', 'M19.0 12.8L20.4 12.8'], check=False)


def husk():
    body = [(12.0, 3.5), (14.2, 4.2), (15.4, 6.2), (15.0, 8.0), (16.0, 10.5), (15.2, 14.0), (14.0, 17.5), (12.0, 20.5), (10.0, 17.5), (8.8, 14.0), (8.0, 10.5), (9.0, 8.0), (8.6, 6.2), (9.8, 4.2)]
    legs = ''
    legs += poly([(15.0, 7.5), (18.5, 5.2), (20.5, 6.2), (18.0, 8.2), (15.6, 9.2)])
    legs += poly([(9.0, 7.5), (5.5, 5.2), (3.5, 6.2), (6.0, 8.2), (8.4, 9.2)])
    legs += poly([(15.8, 11.0), (19.5, 11.2), (21.0, 13.5), (18.8, 13.2), (15.4, 12.8)])
    legs += poly([(8.2, 11.0), (4.5, 11.2), (3.0, 13.5), (5.2, 13.2), (8.6, 12.8)])
    legs += poly([(14.8, 15.0), (18.0, 17.2), (17.0, 19.2), (14.2, 17.2)])
    legs += poly([(9.2, 15.0), (6.0, 17.2), (7.0, 19.2), (9.8, 17.2)])
    raw('husk', 'a: shell  b: split and eyes', [
        ('a', legs),
        ('a', poly(body)),
        ('a-shade', poly([(12.0, 3.8), (14.2, 4.2), (15.4, 6.2), (15.0, 8.0), (16.0, 10.5), (15.2, 14.0), (14.0, 17.5), (12.0, 20.5), (12.6, 14.0), (12.4, 8.0)])),
        ('a-light', poly([(9.8, 4.6), (10.4, 4.6), (9.4, 8.0), (8.8, 8.0)])),
        ('b', poly([(11.6, 8.5), (12.4, 8.5), (12.6, 14.0), (12.0, 16.5), (11.4, 14.0)]), True),
        ('b', poly([(9.8, 5.0), (11.0, 5.0), (11.0, 6.6), (9.8, 6.4)]), True),
        ('b', poly([(13.0, 5.0), (14.2, 5.0), (14.2, 6.4), (13.0, 6.6)]), True),
    ], hair=[hatch([(12.0, 3.8), (14.2, 4.2), (15.4, 6.2), (15.0, 8.0), (16.0, 10.5), (15.2, 14.0), (14.0, 17.5), (12.0, 20.5), (12.6, 14.0), (12.4, 8.0)], 60, 0.6)],
       lights={'a': 'M9.2 9.5L8.8 12.5M10.0 14.5L10.8 17.0M18.2 5.8L19.6 6.4'},
       lines=['M9.2 8.0L11.6 8.4M14.8 8.0L12.4 8.4', 'M9.4 12.5L12.0 12.8M15.0 12.5L12.2 12.8', 'M10.4 15.5L12.0 15.8M13.8 15.5L12.2 15.8', 'M11.4 8.5L12.0 16.5L12.6 8.5'], check=False)


def feather():
    c = path_through([(4.5, 20.0), (9.0, 15.0), (14.0, 9.5), (19.5, 3.8)], 8)
    n = len(c)
    # vane: quill runs 0..n; vane starts a little up the quill
    w = [0.0] * n
    for i in range(n):
        t = i / (n - 1)
        w[i] = 0.18 if t < 0.2 else min(2.6, 0.5 + 6.0 * (t - 0.2)) * (1 - max(0.0, (t - 0.72) / 0.28) ** 1.6) + 0.15
    L, R = ribbon(c, w)
    s = int(n * 0.2)
    vane_l = L[s:]
    vane_r = R[s:]
    vane = vane_l + vane_r[::-1]
    shade = c[s:] + vane_r[::-1]
    quill = [c[i] for i in range(0, s + 2)]
    ql, qr = ribbon(quill, [0.45] * len(quill))
    barbs = ''
    for i in range(s + 3, n - 3, 3):
        barbs += seg(c[i], L[i])
        barbs += seg(c[i], R[i])
    raw('feather', 'a: vane  b: quill', [
        ('a', poly(vane)),
        ('a-shade', poly(shade)),
        ('b', poly(ql + qr[::-1])),
    ], hair=[hatch(shade, 55, 0.6)],
       lights={'a': ''.join(seg(c[i], L[i]) for i in range(s + 5, n - 6, 4)), 'b': seg(ql[1], ql[len(ql) // 2])},
       lines=[seg(*[c[i] for i in range(s, n - 1, 2)]), barbs], check=False)


def sheath():
    # tail skin drawn off whole: open mouth lower left, closed point upper right
    c = path_through([(6.0, 17.5), (10.5, 13.0), (15.5, 8.5), (20.0, 4.5)], 8)
    n = len(c)
    w = [1.9 - 1.5 * (i / (n - 1)) ** 0.9 for i in range(n)]
    L, R = ribbon(c, w)
    body = L + R[::-1]
    shade = c + R[::-1]
    # open mouth: ellipse around the first point
    mx, my = c[0]
    nx, ny = L[0][0] - mx, L[0][1] - my
    mouth = []
    for k in range(10):
        a = 2 * math.pi * k / 10
        ex, ey = math.cos(a), math.sin(a)
        # ellipse with long axis across the tube (nx,ny), short along it
        mouth.append((mx + nx * ex * 1.05 + (c[3][0] - mx) * -0.18 * ey, my + ny * ex * 1.05 + (c[3][1] - my) * -0.18 * ey))
    scales = ''
    for i in range(5, n - 4, 3):
        a, b = L[i], R[i]
        m = (c[i + 1][0], c[i + 1][1])
        scales += seg(a, m, b)
    raw('sheath', 'a: skin  b: inside', [
        ('a', poly(body)),
        ('a-shade', poly(shade)),
        ('b', poly(mouth)),
    ], hair=[hatch(shade, 45, 0.7)],
       lights={'a': ''.join(seg(L[i], L[i + 2]) for i in range(6, n - 6, 4))},
       lines=[scales], check=False)


def bell():
    body = [(7.0, 17.5), (6.5, 14.5), (7.5, 10.5), (9.0, 7.5), (12.0, 6.5), (15.0, 7.5), (16.5, 10.5), (17.5, 14.5), (17.0, 17.5)]
    sh = [(13.5, 7.2), (15.0, 7.5), (16.5, 10.5), (17.5, 14.5), (17.0, 17.5), (13.0, 17.5), (14.0, 12.0)]
    raw('bell', 'a: metal  b: loop and inside', [
        ('b', poly([(10.2, 5.8), (12.0, 3.0), (13.8, 5.8), (12.9, 6.6), (12.0, 4.8), (11.1, 6.6)])),
        ('a', poly(body)),
        ('a-shade', poly(sh)),
        ('a', poly([(5.5, 17.0), (18.5, 17.0), (19.0, 19.0), (5.0, 19.0)])),
        ('a-shade', poly([(12.0, 17.0), (18.5, 17.0), (19.0, 19.0), (12.0, 19.0)])),
        ('b', poly([(8.0, 19.0), (16.0, 19.0), (15.0, 20.2), (9.0, 20.2)])),
    ], hair=[hatch(sh, 70, 0.6)],
       lights={'a': 'M8.6 15.5L8.2 12.0L9.6 9.0M7.0 17.8L10.0 17.8'},
       lines=['M6.8 14.2L17.4 14.2'], check=False)


strut(); wedge(); clasp(); husk(); feather(); sheath(); bell()