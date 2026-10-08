"""Shields, small keys and materials of floors 6 and 7: shield-round, shield-square, needle, swivel, quill, shell, block,
angle-pin, ridge, seed-wing, gauge."""
import math
from author import *
from sp import *

def circ(cx, cy, r, n=28, a0=0.0):
    return [(cx + r * math.cos(a0 + 2 * math.pi * i / n), cy + r * math.sin(a0 + 2 * math.pi * i / n)) for i in range(n)]

K = 0.7071
def D(s, t, x0=3.0, y0=21.0):
    """diagonal frame: s along to the upper right, t toward the upper left"""
    return (x0 + (s - t) * K, y0 - (s + t) * K)

def shield_round():
    rim = circ(12, 12, 9.2); face = circ(12, 12, 7.4)
    plates = ''
    for r in (3.4, 5.2, 7.0):
        pts = [(12 + r * math.cos(math.radians(a)), 12 + r * math.sin(math.radians(a))) for a in range(0, 360, 20)]
        plates += poly(pts, close=True)
    raw('shield-round', 'a: face plates  b: board rim  c: boss', [
        ('b', poly(rim)),
        ('a', poly(face)),
        ('a-light', poly([(12 + 7.4 * math.cos(math.radians(a)), 12 + 7.4 * math.sin(math.radians(a))) for a in range(130, 261, 10)] + [(12 + 4.6 * math.cos(math.radians(a)), 12 + 4.6 * math.sin(math.radians(a))) for a in range(260, 129, -10)])),
        ('a-shade', poly([(12 + 7.4 * math.cos(math.radians(a)), 12 + 7.4 * math.sin(math.radians(a))) for a in range(-40, 61, 10)] + [(12 + 4.8 * math.cos(math.radians(a)), 12 + 4.8 * math.sin(math.radians(a))) for a in range(60, -41, -10)])),
        ('c', poly(circ(12, 12, 2.5, 16))),
        ('c-light', poly([(10.6, 11.6), (11.6, 10.4), (12.4, 10.7), (11.3, 12.0)])),
    ], lines=[plates and 'M12 4.6L12 7.6M12 16.4L12 19.4M4.6 12L7.6 12M16.4 12L19.4 12M6.8 6.8L8.6 8.6M17.2 17.2L15.4 15.4M17.2 6.8L15.4 8.6M6.8 17.2L8.6 15.4',
              poly(circ(12, 12, 4.6, 18))], check=False)

def shield_square():
    raw('shield-square', 'a: face  b: frame  c: boss and studs', [
        ('b', rround([(4.5, 3.0), (19.5, 3.0), (19.5, 21.0), (4.5, 21.0)], 0.6)),
        ('a', poly([(6.0, 4.5), (18.0, 4.5), (18.0, 19.5), (6.0, 19.5)])),
        ('a-light', poly([(6.0, 4.5), (9.0, 4.5), (9.0, 19.5), (6.0, 19.5)])),
        ('a-shade', poly([(15.0, 4.5), (18.0, 4.5), (18.0, 19.5), (15.0, 19.5)])),
        ('c', poly(circ(12, 12, 2.4, 14))),
        ('c-light', poly([(10.8, 11.4), (11.6, 10.4), (12.4, 10.8), (11.4, 12.0)])),
        ('c', poly(circ(7.5, 6.0, 0.6, 8))), ('c', poly(circ(16.5, 6.0, 0.6, 8))),
        ('c', poly(circ(7.5, 18.0, 0.6, 8))), ('c', poly(circ(16.5, 18.0, 0.6, 8))),
    ], lines=['M12 4.8L12 9.4M12 14.6L12 19.2M6.2 12L9.6 12M14.4 12L17.8 12'], check=False)

def needle():
    pts = [D(0, 0), D(5, 0.55), D(14, 0.8), D(17.5, 1.5), D(22, 1.5), D(24.5, 1.0), D(25.5, 0), D(24.5, -1.0), D(22, -1.5), D(17.5, -1.5), D(14, -0.8), D(5, -0.55)]
    eye = [D(18.5, 0), D(19.5, 0.55), D(22.5, 0.55), D(23.3, 0), D(22.5, -0.55), D(19.5, -0.55)]
    raw('needle', 'a: bone', [
        ('a', poly(pts)),
        ('a-light', poly([D(5, 0.55), D(14, 0.8), D(17.5, 1.5), D(22, 1.5), D(22, 0.9), D(14, 0.3), D(5, 0.1)])),
        ('a-shade', poly([D(5, -0.55), D(14, -0.8), D(17.5, -1.5), D(22, -1.5), D(24.5, -1.0), D(22, -0.9), D(14, -0.2)])),
    ], fills=[eye], check=False)

def swivel():
    raw('swivel', 'a: eyes and barrel  b: pin', [
        ('a', poly(circ(12, 5.8, 3.4, 18))), ('a', poly(circ(12, 18.4, 3.4, 18))),
        ('a', poly([(10.4, 8.5), (13.6, 8.5), (13.6, 10.0), (14.6, 10.0), (14.6, 14.2), (13.6, 14.2), (13.6, 15.7), (10.4, 15.7), (10.4, 14.2), (9.4, 14.2), (9.4, 10.0), (10.4, 10.0)])),
        ('a-light', poly([(9.4, 10.0), (10.4, 10.0), (10.4, 14.2), (9.4, 14.2)])),
        ('a-shade', poly([(13.6, 10.0), (14.6, 10.0), (14.6, 14.2), (13.6, 14.2)])),
        ('b', poly([(11.4, 11.3), (12.6, 11.3), (12.6, 12.9), (11.4, 12.9)])),
    ], fills=[circ(12, 5.8, 1.35, 12), circ(12, 18.4, 1.35, 12)], check=False)

def quill():
    N = 14
    def hw(s):
        u = (s - 7) / 19.0
        return 3.4 * (math.sin(math.pi * min(max(u, 0), 1)) ** 0.65) if 0 <= u <= 1 else 0
    top = [D(s, hw(s)) for s in [7 + i * 19 / N for i in range(N + 1)]]
    bot = [D(s, -hw(s) * 0.85) for s in [7 + i * 19 / N for i in range(N + 1)]][::-1]
    vane = top + bot
    shaft = [D(0.5, 0.45), D(26, 0.3), D(26.8, 0), D(26, -0.3), D(0.5, -0.45), D(0, 0)]
    lines = ''
    for s in range(9, 25, 2):
        w = hw(s + 1)
        lines += seg(D(s, 0.3), D(s + 2.0, w * 0.95)) + seg(D(s, -0.3), D(s + 2.0, -w * 0.8))
    raw('quill', 'a: vane  b: shaft', [
        ('a', poly(vane)),
        ('a-shade', poly([D(7 + i * 19 / N, -hw(7 + i * 19 / N) * 0.85) for i in range(N + 1)] + [D(26, 0), D(7, 0)])),
        ('b', poly(shaft)),
    ], lines=[lines], check=False)

def shell():
    n = 9; pts = []
    for i in range(n * 2 + 1):
        a = math.radians(205 - i * 230 / (n * 2))
        r = 10.3 if i % 2 == 0 else 9.4
        pts.append((12 + r * math.cos(a), 19.0 - r * math.sin(a) * 1.5))
    outline = pts + [(15.6, 19.4), (12, 21.0), (8.4, 19.4)]
    outline = [(x, min(max(y, 2.2), 21.2)) for x, y in outline]
    ribs = ''
    for i in range(1, n * 2, 2):
        a = math.radians(205 - i * 230 / (n * 2))
        ribs += seg((12 + 1.0 * math.cos(a), 18.8 - 1.0 * math.sin(a)), (12 + 8.4 * math.cos(a), 18.2 - 8.4 * math.sin(a)))
    raw('shell', 'a: shell  b: hinge', [
        ('a', smooth(outline, True, 0.14)),
        ('a-light', poly([(12, 18.5), (6.0, 13.0), (8.2, 7.6), (11.0, 6.0)])),
        ('a-shade', poly([(12, 18.5), (13.5, 6.4), (17.5, 8.4), (19.4, 13.2)])),
        ('b', poly([(8.6, 19.6), (11.0, 17.4), (13.0, 17.4), (15.4, 19.6), (12, 21.0)])),
    ], lines=[ribs], check=False)

def block():
    top = [(12, 3.5), (20, 8), (12, 12.5), (4, 8)]
    left = [(4, 8), (12, 12.5), (12, 21), (4, 16.5)]
    right = [(12, 12.5), (20, 8), (20, 16.5), (12, 21)]
    raw('block', 'a: stone  b: mark', [
        ('a', poly(top)), ('a', poly(left)), ('a', poly(right)),
        ('a-light', poly(top)),
        ('a-shade', poly(right)),
        ('b', poly([(5.4, 11.4), (6.6, 12.1), (7.8, 14.6), (9.4, 13.4), (10.6, 14.1), (7.8, 18.0), (6.8, 17.4), (5.4, 13.6)]), True),
    ], lines=['M4 8L12 12.5L20 8', 'M12 12.5L12 21'], check=False)

def angle_pin():
    raw('angle-pin', 'a: pin  b: head', [
        ('a', poly([(7.2, 5.0), (10.0, 5.0), (10.0, 16.6), (19.4, 16.6), (22.0, 18.0), (19.4, 19.4), (7.2, 19.4)])),
        ('a-light', poly([(7.2, 5.0), (8.4, 5.0), (8.4, 18.2), (19.0, 18.2), (19.4, 19.4), (7.2, 19.4)])),
        ('a-shade', poly([(9.2, 5.0), (10.0, 5.0), (10.0, 16.6), (19.4, 16.6), (19.8, 17.4), (9.2, 17.4)])),
        ('b', rround([(5.2, 2.6), (12.0, 2.6), (12.0, 5.2), (5.2, 5.2)], 0.5)),
    ], lines=['M7.2 16.6L10 16.6'], check=False)

def ridge():
    n = 5; top = []
    for i in range(n):
        s0 = 3.0 + i * 4.4
        for k in range(7):
            ang = math.pi * k / 6
            top.append(D(s0 + 2.2 - 2.0 * math.cos(ang), 1.6 + 2.7 * math.sin(ang) * (0.8 + 0.1 * i)))
    base = [D(3.0, 1.6)]
    pts = [D(1.5, -1.5), D(1.5, 1.6)] + top + [D(25.5, 1.6), D(25.5, -1.5)]
    raw('ridge', 'a: scale ridge  b: root', [
        ('a', smooth(pts, True, 0.1) if False else poly(pts)),
        ('b', poly([D(1.5, -1.5), D(1.5, 0.6), D(25.5, 0.6), D(25.5, -1.5)])),
        ('a-shade', poly([D(2.0, 0.6), D(25.0, 0.6), D(25.0, 1.4), D(2.0, 1.4)])),
    ], check=False)

def seed_wing():
    wing = [(9.0, 14.6), (8.6, 10.5), (10.5, 6.5), (14.0, 3.8), (18.0, 3.2), (20.6, 4.2), (20.4, 7.0), (18.0, 10.5), (14.5, 13.5), (11.5, 15.4)]
    raw('seed-wing', 'a: seed  b: wing', [
        ('b', smooth(wing, True)),
        ('b-light', smooth([(9.2, 13.6), (9.4, 10.2), (11.2, 7.2), (14.2, 5.0), (12.0, 8.5), (10.4, 12.4)], True)),
        ('a', smooth(circ(8.3, 17.2, 3.1, 14), True)),
        ('a-light', smooth([(6.3, 16.4), (7.4, 14.9), (9.0, 15.0), (7.6, 16.3)], True)),
    ], lines=['M10 14L19 4.4', 'M11.5 12.8L18.6 8.0', 'M9.6 11.0L14.6 5.4'], check=False)

def gauge():
    raw('gauge', 'a: plate', [
        ('a', poly([(3.0, 8.2), (20.4, 7.4), (21.4, 8.6), (21.0, 16.8), (3.0, 16.8), (2.6, 15.2), (3.4, 13.0)])),
        ('a-light', poly([(3.0, 8.2), (20.4, 7.4), (20.4, 9.0), (3.2, 9.4)])),
        ('a-shade', poly([(3.0, 15.2), (21.0, 15.2), (21.0, 16.8), (3.0, 16.8)])),
    ], lines=['M7 9.4L7 11.4M9.5 9.4L9.5 12.4M12 9.4L12 11.4M14.5 9.4L14.5 12.4M17 9.4L17 11.4M19.5 9.4L19.5 12.4'],
       fills=[circ(5.8, 12.3, 1.1, 10)], check=False)

for f in (shield_round, shield_square, needle, swivel, quill, shell, block, angle_pin, ridge, seed_wing, gauge): f()
