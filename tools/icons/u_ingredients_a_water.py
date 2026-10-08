"""Ingredients (a): marsh, water and fungus things; shellfish and fowl meat: rush, shoot, weed, ear-fungus, flakes."""
from ia_lib import *

def rush():
    s1, c1 = curve_stem([(7.0,20.0),(6.6,12.0),(8.0,3.6)], 1.2, 0.2); s2, c2 = curve_stem([(12.0,20.4),(12.2,11.0),(11.2,2.4)], 1.4, 0.2); s3, c3 = curve_stem([(17.0,20.0),(17.6,12.0),(15.4,4.2)], 1.2, 0.2)
    raw('rush', 'a: stems  b: pith', [
        ('a', s1), ('a', s3), ('a', s2),
        ('a-shade', smooth([(12.8,20.0),(13.2,12.0),(12.4,4.0),(12.2,12.0)], True)),
        ('b', smooth(ell(7.0,20.2,1.3,0.7,0,8), True)), ('b', smooth(ell(12.0,20.6,1.5,0.8,0,8), True)), ('b', smooth(ell(17.0,20.2,1.3,0.7,0,8), True)),
    ], lines=['M10.8 16L13.2 15.6M10.8 10L13.2 9.6', 'M5.8 15L8.2 14.6', 'M16.4 15L18.8 14.6'], check=False)

def shoot():
    def sh(x0, y0, x1, y1, w):
        L = math.hypot(x1 - x0, y1 - y0); nx, ny = -(y1 - y0) / L * w, (x1 - x0) / L * w
        return smooth([(x0 - nx, y0 - ny, 'k'), (x0 + nx, y0 + ny, 'k'), (x1 + nx * 0.9, y1 + ny * 0.9), (x1, y1, 'k'), (x1 - nx * 0.9, y1 - ny * 0.9)], True)
    shs = [(6.6,20.4,8.8,5.0,1.5),(12.0,20.8,12.2,3.6,1.7),(17.4,20.4,15.8,5.4,1.5)]
    raw('shoot', 'a: white stem  b: green tip', [
        ('a', ''.join(sh(*s) for s in shs)),
        ('a-shade', ''.join(smooth([(x0 + 0.4, y0), (x0 + w, y0 - 0.4), (x1 + 0.4, y1 + 3.0), (x1 + 0.2, y1 + 3.0)], True) for x0, y0, x1, y1, w in shs)),
        ('b', lf(8.8,8.4,5.0,2.0,1.1) + lf(8.8,8.4,10.0,1.6,1.0) + lf(12.2,7.0,9.0,1.4,1.1) + lf(12.2,7.0,15.0,1.6,1.1) + lf(15.8,8.6,14.6,2.0,1.0) + lf(15.8,8.6,19.4,3.0,1.1)),
    ], lines=['M6.6 11L10 10.6M6.4 15.6L9.6 15.2M10.4 12.6L13.8 12.2M10.4 17.2L13.6 16.8M15.6 13L18.6 12.6'], check=False)

def weed():
    fr = []; lv = []
    for x0, pts in [(6.0,[(6.0,21.0),(8.6,16.0),(5.4,10.0),(7.8,3.6)]),(12.0,[(12.0,21.0),(10.0,15.0),(14.0,9.0),(11.4,2.8)]),(18.0,[(18.0,21.0),(15.4,15.4),(19.0,9.6),(16.4,4.4)])]:
        r, c = curve_stem(pts, 0.45, 0.15); fr.append(r)
        for i in range(2, len(c) - 1, 3):
            x, y = c[i]; s = 1 if (i // 3) % 2 else -1
            lv.append(lf(x, y, x + s * 2.6, y - 1.2, 0.6))
    raw('weed', 'a: fronds  b: leaflets', [('a', ''.join(fr)), ('b', ''.join(lv))], check=False)

def ear_fungus():
    pts = []
    for k in range(28):
        a = 2 * math.pi * k / 28; r = 1 + 0.2 * math.sin(7 * a + 0.6)
        x, y = 6.8 * r * math.cos(a), 7.6 * r * math.sin(a); c, s = math.cos(0.35), math.sin(0.35)
        pts.append((13.2 + x * c - y * s, 11.2 + x * s + y * c))
    inner = []
    for k in range(12):
        a = 2 * math.pi * k / 12; x, y = 3.6 * math.cos(a), 4.6 * math.sin(a); c, s = math.cos(0.35), math.sin(0.35)
        inner.append((12.0 + x * c - y * s, 11.6 + x * s + y * c))
    raw('ear-fungus', 'a: ear  b: wood', [
        ('b', smooth([(3.0,19.4),(3.4,17.6),(8.0,17.4),(14.0,19.0),(21.0,20.2),(21.0,21.6),(12.0,21.4),(3.4,21.2)], True)),
        ('a', smooth(pts, True)),
        ('a-light', smooth([(8.0,7.4),(11.0,5.4),(14.6,4.8),(10.6,7.6),(7.4,11.0)], True)),
        ('a-shade', smooth(inner, True)),
        ('a-shade', smooth([(17.6,8.4),(20.0,11.4),(18.4,16.0),(14.6,18.0),(17.0,13.0)], True)),
    ], lines=['M10 12Q12 9.6 15 10M9.6 14.4Q12 12.6 14.4 12.6'], check=False)

def flakes():
    pos = [(7.0,18.0,3.0,2.2,0.3),(12.2,18.6,3.2,2.2,-0.2),(17.2,17.6,3.0,2.2,0.4),(9.6,13.6,2.8,2.1,-0.4),(14.8,13.4,2.9,2.2,0.3),(12.2,8.6,2.8,2.2,0.1)]
    raw('flakes', 'a: meat  b: shell', [
        ('b', smooth([(2.6,19.6),(5.0,16.6),(7.0,19.8),(5.4,21.4)], True)), ('b', smooth([(17.6,20.8),(20.0,17.4),(21.8,19.6),(20.6,21.6)], True)),
        ('a', ''.join(smooth(ell(x, y, rx, ry, r, 10), True) for x, y, rx, ry, r in pos[:3])),
        ('a', ''.join(smooth(ell(x, y, rx, ry, r, 10), True) for x, y, rx, ry, r in pos[3:])),
        ('a-light', ''.join(smooth(ell(x - 0.7, y - 0.5, rx * 0.45, ry * 0.3, r, 8), True) for x, y, rx, ry, r in pos)),
        ('a-shade', ''.join(smooth(ell(x + 1.0, y + 0.8, rx * 0.4, ry * 0.3, r, 8), True) for x, y, rx, ry, r in pos)),
    ], lines=[''.join(seg((x - 1.4, y + 0.2), (x + 0.2, y - 0.6)) for x, y, rx, ry, r in pos)], check=False)

for f in (rush, shoot, weed, ear_fungus, flakes): f()
