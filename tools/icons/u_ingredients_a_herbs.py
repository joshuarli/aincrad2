"""Ingredients (a): herbs, greens, pods and seeds: clover, mint, thyme, umbel, fern, greens, grass, moss, poppy, pod, seeds, chili."""
from ia_lib import *

def clover():
    def tri(cx, cy, s, rot):
        out = []
        for k in range(3):
            a = rot + k * 2 * math.pi / 3 - math.pi / 2
            out.append(smooth(ell(cx + math.cos(a) * 2.4 * s, cy + math.sin(a) * 2.4 * s, 2.5 * s, 2.0 * s, a, 10), True))
        return out
    t1 = tri(12.0, 7.0, 1.0, 0.0); t2 = tri(6.4, 13.6, 0.8, 0.5); t3 = tri(17.6, 14.0, 0.8, -0.5)
    raw('clover', 'a: leaves  b: stem', [
        ('b', stem(12.0,21.0,12.0,8.0,0.4) + stem(12.2,19.0,6.6,14.0,0.3) + stem(12.2,19.0,17.6,14.6,0.3)),
        ('a', ''.join(t1 + t2 + t3)),
        ('a-shade', ''.join(smooth(ell(12.0 + math.cos(a) * 3.0, 7.0 + math.sin(a) * 3.0, 1.2, 0.9, a, 8), True) for a in (0.5 - math.pi / 2 + 2.1, 0.0 - math.pi / 2 + 4.2))),
    ], lines=['M10 8.6Q12 7.4 14 8.6', 'M12 8.4L12 5', 'M5 14.4Q6.4 13.4 7.8 14.4', 'M16.4 14.8Q17.6 13.6 19 14.6'], check=False)

def mint():
    parts = []; shade = []
    for i, (y, L, w) in enumerate([(17.4,6.2,2.9),(12.0,5.4,2.6),(7.2,4.2,2.2)]):
        parts.append(lf(12.2, y, 12.2 - L, y - 3.0, w)); parts.append(lf(12.2, y, 12.2 + L, y - 3.0, w)); shade.append(half(12.2, y, 12.2 + L, y - 3.0, w))
    parts.append(lf(12.4, 4.6, 12.6, 1.8, 1.1))
    raw('mint', 'a: leaves  b: stem', [
        ('b', stem(12.0,21.0,12.5,3.4,0.4)), ('a', ''.join(parts)), ('a-shade', ''.join(shade)),
    ], lines=['M12.2 17.4L6 14.4M12.2 12L6.8 9M12.2 7.2L8 4.2M12.2 17.4L18.4 14.4M12.2 12L17.6 9M12.2 7.2L16.4 4.2', 'M7.2 14.6L7.0 15.6M9.0 15.2L8.8 16.2M17.0 14.8L17.4 15.8M15.2 15.4L15.6 16.4'], check=False)

def thyme():
    out = []; tw = ''
    def twig(x0, y0, x1, y1, n):
        nonlocal tw
        tw += stem(x0, y0, x1, y1, 0.32)
        for k in range(n):
            t = (k + 1) / (n + 1); x = x0 + (x1 - x0) * t; y = y0 + (y1 - y0) * t
            out.append(lf(x, y, x - 1.9, y - 0.5 - 0.6, 0.65)); out.append(lf(x, y, x + 1.9, y - 0.5 + 0.6, 0.65))
        out.append(lf(x1, y1, x1, y1 - 2.0, 0.6))
    twig(11.0, 21.0, 11.6, 4.0, 6); twig(11.2, 15.0, 5.8, 8.6, 3); twig(11.4, 12.4, 17.8, 7.2, 3)
    raw('thyme', 'a: leaves  b: twig', [('b', tw), ('a', ''.join(out))], check=False)

def umbel():
    dots = []; sp = ''; st = ''
    for (cx, cy, r, bx) in [(12.0,5.4,4.4,12.0),(5.0,10.4,3.0,8.8),(19.0,10.2,3.0,15.4)]:
        st += stem(bx, 20.0, cx, cy + 1.0, 0.28)
        for k in range(-3, 4):
            a = -math.pi / 2 + k * 0.42; ex, ey = cx + r * math.sin(a + math.pi / 2 - math.pi / 2) * 1.0, cy - r * 0.8 * math.cos(k * 0.42) + 1.0
            ex = cx + k * r / 3.0; ey = cy - 0.9 * (r / 3.0) * (3 - abs(k) * 0.55) + 1.2
            sp += seg((cx, cy + 1.2), (ex, ey)); dots.append(poly(ell(ex, ey - 0.2, 0.75, 0.75, 0, 8)))
    fro = ''.join(smooth(leafshape(12.0, 21.0, 12.0 + dx, 21.0 - dy, 0.45), True) for dx, dy in [(-5.5,3.4),(5.6,3.6),(-3.2,5.8),(3.4,6.0)])
    raw('umbel', 'a: umbels  b: stems and fronds', [('b', st), ('b', fro), ('a', ''.join(dots))], lines=[sp], check=False)

def fern():
    cl = [(4.0,21.0),(5.8,13.4),(10.0,7.0),(17.6,3.6),(20.6,6.0)]
    rib, c = curve_stem(cl, 0.45, 0.2)
    items = []; shade = []
    n = len(c)
    for i in range(2, n - 1, 2):
        x, y = c[i]; a, b = c[i - 1], c[min(i + 1, n - 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; d = math.hypot(dx, dy) or 1; nx, ny = -dy / d, dx / d
        L = 4.2 * (1 - i / n * 0.75) + 0.5
        items.append(lf(x, y, x + nx * L + dx / d * 1.0, y + ny * L + dy / d * 1.0, 0.55)); items.append(lf(x, y, x - nx * L + dx / d * 1.0, y - ny * L + dy / d * 1.0, 0.55))
        shade.append(half(x, y, x - nx * L + dx / d * 1.0, y - ny * L + dy / d * 1.0, 0.55))
    raw('fern', 'a: fronds  b: stem', [('b', rib), ('a', ''.join(items)), ('a-shade', ''.join(shade))], check=False)

def greens():
    lv = [(12.0,16.0,4.4,4.0,2.8),(12.0,16.0,12.0,3.0,3.1),(12.0,16.0,19.8,4.2,2.8),(12.0,16.0,2.8,11.0,2.3),(12.0,16.0,21.4,11.2,2.3)]
    raw('greens', 'a: leaves  b: stems and tie', [
        ('b', stem(10.6,21.0,11.6,15.0,0.5) + stem(12.0,21.0,12.0,15.0,0.5) + stem(13.4,21.0,12.4,15.0,0.5)),
        ('a', ''.join(lf(*l) for l in lv)), ('a-shade', ''.join(half(*l) for l in lv)),
        ('b', poly([(9.8,17.6),(14.2,17.6),(14.4,19.2),(9.6,19.2)])),
    ], lines=['M12 15.6L5 5M12 15.6L12 4M12 15.6L19 5.4M12 16L4 11.6M12 16L20 11.8'], check=False)

def grass():
    blades = [(12.0,20.6,4.2,4.2,1.1),(12.0,20.6,8.6,2.8,1.0),(12.0,20.6,12.4,1.8,1.0),(12.0,20.6,16.4,2.8,1.0),(12.0,20.6,20.2,4.4,1.1),(11.0,20.6,6.0,9.6,0.9)]
    raw('grass', 'a: blades  b: base', [
        ('a', ''.join(lf(*b) for b in blades)), ('a-shade', ''.join(half(*b) for b in blades)),
        ('b', smooth([(9.2,20.2),(12.0,19.0),(14.8,20.2),(14.2,21.4),(9.8,21.4)], True)),
    ], lines=['M12 20L4.8 5M12 20L8.8 3.2M12 20L12.4 2.2M12 20L16.2 3.2M12 20L19.8 5'], check=False)

def moss():
    out = smooth([(2.6,18.0,'k'),(2.8,14.0),(5.0,12.0),(5.4,9.6),(8.0,8.2),(10.4,9.0),(12.4,6.6),(15.0,7.6),(16.6,9.8),(19.2,10.6),(20.6,13.6),(21.4,18.0,'k'),(12.0,19.4)], True)
    raw('moss', 'a: moss  b: stone', [
        ('b', smooth([(2.2,18.6),(4.0,17.6),(12.0,17.0),(20.0,17.6),(21.8,18.6),(20.0,20.4),(12.0,21.0),(4.0,20.4)], True)),
        ('a', out),
        ('a-light', smooth([(4.2,13.6),(5.6,10.8),(8.0,9.0),(10.0,9.8),(7.0,12.0),(4.6,16.0)], True)),
        ('a-shade', smooth([(14.0,9.0),(17.0,10.4),(19.6,11.2),(20.8,14.4),(21.0,18.0),(16.0,18.8),(17.6,13.8)], True)),
    ], lines=['M6.0 14.2Q7.6 12.6 9.4 13.4M12.0 11.6Q13.8 10.6 15.6 12M9.0 16.4Q11 15 13 16.2M16.0 15Q18 14 19.6 15.4'], check=False)

def poppy():
    cap = smooth([(8.2,9.0),(9.0,6.0),(12.0,5.0),(15.0,6.0),(15.8,9.0),(15.2,12.6),(12.0,14.0),(8.8,12.6)], True)
    crown = smooth([(7.4,6.4,'k'),(9.6,4.4),(12.0,3.8),(14.4,4.4),(16.6,6.4,'k'),(12.0,6.0)], True)
    raw('poppy', 'a: capsule  b: stalk and leaves', [
        ('b', curve_stem([(12.0,21.0),(12.4,18),(11.8,14.0)], 0.5, 0.4)[0]),
        ('b', lf(12.0,19.0,5.0,14.4,1.7)), ('b', lf(12.2,17.4,19.0,13.4,1.6)),
        ('b-shade', half(12.2,17.4,19.0,13.4,1.6)),
        ('a', cap), ('a-light', smooth([(8.8,9.0),(9.4,6.8),(11.0,5.8),(10.2,9.4),(10.2,12.0)], True)),
        ('a-shade', smooth([(14.0,7.0),(15.4,9.0),(15.0,12.2),(12.4,13.8),(13.8,10.0)], True)),
        ('a', crown), ('a-shade', smooth([(13.4,4.4),(16.2,6.2),(12.4,6.0)], True)),
    ], lines=['M11.0 14L11.2 8M13.0 14L13.2 8', 'M9.4 5.6L14.6 5.6'], check=False)

def pod():
    outer = smooth([(3.6,19.6,'k'),(5.4,14.6),(9.0,10.0),(13.6,6.4),(18.8,4.6,'k'),(19.0,6.8),(16.6,12.0),(12.6,16.4),(8.0,19.6),(5.6,20.6)], True)
    seeds = [(8.2,16.0),(11.4,13.2),(14.6,10.0),(17.4,7.2)]
    raw('pod', 'a: pod  b: seeds', [
        ('a', outer), ('a-shade', smooth([(5.4,20.2),(9.6,18.0),(14.0,14.0),(18.6,8.0),(19.0,6.8),(16.4,12.4),(12.2,16.6),(8.0,19.6)], True)),
        ('a-light', smooth([(4.0,19.0),(5.8,14.8),(9.4,10.4),(13.4,7.0),(10.6,10.4),(7.0,14.6)], True)),
        ('b', ''.join(smooth(ell(x, y, 1.9, 1.9, 0, 10), True) for x, y in seeds)),
        ('b-shade', ''.join(smooth([(x + 0.3, y - 1.4), (x + 1.6, y + 0.2), (x + 0.2, y + 1.6), (x + 0.8, y)], True) for x, y in seeds)),
    ], lines=['M3.8 19.8Q10 12 18.6 4.8'], check=False)

def seeds():
    pos = [(8.0,16.0,-0.6),(13.0,17.0,0.2),(10.0,11.4,0.6),(15.4,12.0,-0.3),(12.0,6.8,0.1),(6.4,8.6,-0.4),(17.6,17.4,0.8)]
    raw('seeds', 'a: seeds  b: husk', [
        ('b', smooth([(14.0,6.6),(17.4,5.0),(19.6,7.6),(17.8,9.4)], True)),
        ('a', ''.join(smooth(ell(x, y, 2.0, 1.2, r, 10), True) for x, y, r in pos)),
        ('a-light', ''.join(smooth(ell(x - 0.5, y - 0.3, 0.7, 0.35, r, 8), True) for x, y, r in pos)),
    ], lines=[''.join(seg((x - math.cos(r) * 1.4, y - math.sin(r) * 1.4), (x + math.cos(r) * 1.4, y + math.sin(r) * 1.4)) for x, y, r in pos)], check=False)

def chili():
    p1, c1 = curve_stem([(17.0,5.6),(15.4,11.0),(11.0,16.6),(5.0,20.6)], 2.0, 0.2)
    p2, c2 = curve_stem([(10.0,5.0),(10.6,11.0),(13.6,16.4),(19.0,20.0)], 1.8, 0.2)
    raw('chili', 'a: pods  b: caps and stems', [
        ('a', p2), ('a', p1),
        ('b', smooth([(14.6,4.8),(17.0,4.0),(19.2,5.2),(18.6,7.2),(16.0,7.6),(14.8,6.6)], True)), ('b', smooth([(7.8,4.2),(10.0,3.4),(12.4,4.4),(12.0,6.4),(9.4,6.8),(8.0,5.8)], True)),
        ('b', stem(17.2,4.4,20.0,2.2,0.4)), ('b', stem(10.2,3.8,8.0,1.8,0.4)),
    ], lines=['M16.2 8.6Q14.8 13 10.8 17.4'], check=False)

for f in (clover, mint, thyme, umbel, fern, greens, grass, moss, poppy, pod, seeds, chili): f()
