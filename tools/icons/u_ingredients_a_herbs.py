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
    for i, y in enumerate((17.0, 13.2, 9.6, 6.2)):
        L = 5.2 - i * 0.6; w = 1.9 - i * 0.2
        parts.append(lf(12.2, y, 12.2 - L, y - 2.4, w)); parts.append(lf(12.2, y, 12.2 + L, y - 2.4, w)); shade.append(half(12.2, y, 12.2 + L, y - 2.4, w))
    parts.append(lf(12.4, 5.4, 12.6, 2.2, 1.0))
    raw('mint', 'a: leaves  b: stem', [
        ('b', stem(12.0,21.0,12.5,3.6,0.4)), ('a', ''.join(parts)), ('a-shade', ''.join(shade)),
    ], lines=['M12.2 17L7.4 14.4M12.2 13.2L7.6 10.8M12.2 9.6L8.2 7.4M12.2 17L17 14.6M12.2 13.2L17 10.8M12.2 9.6L16.2 7.4'], check=False)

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
    heads = []; hl = []; st = ''
    for (cx, cy, r, bx) in [(12.0,5.6,4.6,12.0),(5.6,9.4,3.2,8.6),(18.4,9.2,3.2,15.4)]:
        heads.append(smooth([(cx - r, cy + 1.2,'k'),(cx - r * 0.7, cy - 0.6),(cx, cy - 1.8),(cx + r * 0.7, cy - 0.6),(cx + r, cy + 1.2,'k'),(cx, cy + 0.4)], True))
        st += stem(bx, 20.0, cx, cy + 0.6, 0.3)
        for k in range(-3, 4): hl.append(seg((cx, cy + 1.2), (cx + k * r / 3.2, cy - 1.0 - 0.0)))
    fro = ''.join(smooth(leafshape(12.0, 21.0, 12.0 + dx, 21.0 - dy, 0.5), True) for dx, dy in [(-4.5,4.0),(4.6,4.2),(-2.4,5.2),(2.6,5.4)])
    raw('umbel', 'a: umbels  b: stems and fronds', [('b', st), ('b', fro), ('a', ''.join(heads))], lines=[''.join(hl)],
        fills=[sq(12 + k * 1.4, 4.6 - abs(k) * 0.1, 0.26) for k in (-2, -1, 0, 1, 2)], check=False)

def fern():
    cl = [(5.0,21.0),(7.6,14.4),(12.0,8.6),(18.0,4.4)]
    rib, c = curve_stem(cl, 0.45, 0.2)
    items = []; shade = []
    n = len(c)
    for i in range(3, n - 3, 3):
        x, y = c[i]; a, b = c[i - 1], c[min(i + 1, n - 1)]; dx, dy = b[0] - a[0], b[1] - a[1]; d = math.hypot(dx, dy) or 1; nx, ny = -dy / d, dx / d
        L = 3.4 * (1 - i / n * 0.7) + 0.6
        items.append(lf(x, y, x + nx * L + dx / d * 0.8, y + ny * L + dy / d * 0.8, 0.8)); items.append(lf(x, y, x - nx * L + dx / d * 0.8, y - ny * L + dy / d * 0.8, 0.8))
        shade.append(half(x, y, x - nx * L + dx / d * 0.8, y - ny * L + dy / d * 0.8, 0.8))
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
        ('b', ''.join(poly(ell(x, y, 1.9, 1.9, 0, 10)) for x, y in seeds), True),
        ('b-shade', ''.join(smooth([(x + 0.3, y - 1.4), (x + 1.6, y + 0.2), (x + 0.2, y + 1.6), (x + 0.8, y)], True) for x, y in seeds), True),
    ], lines=['M3.8 19.8Q10 12 18.6 4.8'], check=False)

def seeds():
    pos = [(8.0,16.0,-0.6),(13.0,17.0,0.2),(10.0,11.4,0.6),(15.4,12.0,-0.3),(12.0,6.8,0.1),(6.4,8.6,-0.4),(17.6,17.4,0.8)]
    raw('seeds', 'a: seeds  b: husk', [
        ('b', smooth([(14.0,6.6),(17.4,5.0),(19.6,7.6),(17.8,9.4)], True)),
        ('a', ''.join(smooth(ell(x, y, 2.0, 1.2, r, 10), True) for x, y, r in pos)),
        ('a-light', ''.join(smooth(ell(x - 0.5, y - 0.3, 0.7, 0.35, r, 8), True) for x, y, r in pos)),
    ], lines=[''.join(seg((x - math.cos(r) * 1.4, y - math.sin(r) * 1.4), (x + math.cos(r) * 1.4, y + math.sin(r) * 1.4)) for x, y, r in pos)], check=False)

def chili():
    def pep(x0, y0, x1, y1, bend, w):
        pts = [(x0, y0), ((x0 + x1) / 2 + bend, (y0 + y1) / 2 - 1.0), (x1, y1, 'k')]
        mid = ((x0 + x1) / 2 + bend, (y0 + y1) / 2)
        return smooth([(x0 - w, y0 - 0.4), (x0 - w * 0.9 + 0.5, y0 + 2.5), (mid[0] - w * 0.8, mid[1] + 1.0), (x1, y1, 'k'), (mid[0] + w * 0.6, mid[1] - 0.6), (x0 + w, y0 + 2.2), (x0 + w, y0 - 0.4)], True)
    raw('chili', 'a: pods  b: caps and stems', [
        ('a', pep(15.0,6.0,6.0,20.4,-3.0,2.0)), ('a', pep(8.4,5.0,16.6,19.4,3.2,1.8)),
        ('a-shade', smooth([(12.6,9.0),(14.0,10.0),(11.0,15.0),(6.4,20.0),(9.2,14.0)], True)),
        ('b', smooth([(12.6,4.6),(17.4,4.8),(17.6,7.6),(15.0,7.8),(12.6,7.0)], True)), ('b', smooth([(6.2,3.4),(10.8,3.8),(10.6,6.6),(8.2,6.8),(6.2,5.8)], True)),
        ('b', stem(15.0,4.8,17.6,2.6,0.4)), ('b', stem(8.4,3.8,6.4,2.2,0.4)),
    ], lines=[], check=False)

for f in (clover, mint, thyme, umbel, fern, greens, grass, moss, poppy, pod, seeds, chili): f()
