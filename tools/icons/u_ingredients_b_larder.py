"""Shapes for the coast, swamp, highland and bamboo larder (floors 7-10): coconut, shoot, bracket, tuft, fiddlehead, raceme."""
from author import *
from sp import *
from c_heads import strokes, sq

def circ(cx, cy, r, n=14, sx=1.0, sy=1.0, rot=0.0):
    return [(cx + sx * r * math.cos(2 * math.pi * i / n + rot), cy + sy * r * math.sin(2 * math.pi * i / n + rot)) for i in range(n)]

def leafshape(x0, y0, x1, y1, w):
    mx, my = (x0 + x1) / 2, (y0 + y1) / 2; dx, dy = x1 - x0, y1 - y0; L = math.hypot(dx, dy); nx, ny = -dy / L * w, dx / L * w
    return [(x0, y0, 'k'), (x0 + dx * 0.3 + nx * 0.8, y0 + dy * 0.3 + ny * 0.8), (mx + nx, my + ny), (x0 + dx * 0.75 + nx * 0.7, y0 + dy * 0.75 + ny * 0.7), (x1, y1, 'k'),
            (x0 + dx * 0.75 - nx * 0.7, y0 + dy * 0.75 - ny * 0.7), (mx - nx, my - ny), (x0 + dx * 0.3 - nx * 0.8, y0 + dy * 0.3 - ny * 0.8)]

def coconut():
    body = smooth([(12.0,3.8),(16.5,4.6),(20.0,8.5),(20.3,13.5),(17.5,18.5),(12.5,20.5),(7.0,19.0),(3.8,14.5),(4.2,9.0),(7.5,5.2)], True)
    sh = [(16.5,4.8),(20.0,8.5),(20.3,13.5),(17.5,18.5),(12.5,20.5),(15.0,15.0),(16.5,9.5)]
    raw('coconut', 'a: husk  b: flesh', [
        ('a', body),
        ('a-light', smooth([(6.0,9.5),(7.8,6.0),(11.5,4.6),(9.5,7.5),(7.2,12.0)], True)),
        ('a-shade', smooth(sh, True)),
        ('b', smooth([(12.5,12.0,'k'),(16.0,10.5),(20.2,11.8,'k'),(20.0,15.5),(17.0,19.0),(13.5,19.5,'k'),(12.3,16.5)], True)),
        ('b-shade', smooth([(17.0,14.5),(20.0,13.2),(20.0,15.5),(17.0,19.0),(14.5,19.2)], True)),
    ], hair=[hatch(sh, 60, 0.7), hatch([(5.0,12.0),(8.0,16.5),(11.5,19.8),(7.0,19.0),(4.5,14.5)], 40, 0.7)],
       lines=['M12 4.5L11.0 11.0M8.5 6L9.5 12M15.0 5.2L13.8 10.5M6 9L10.5 14M5.0 13L11.0 17M13.0 12.2L19.5 12.6'],
       fills=[circ(8.2,9.8,0.7,8), circ(10.5,8.5,0.6,8), circ(9.8,11.2,0.6,8)], check=False)

def shoot():
    cone = smooth([(11.5,2.5,'k'),(14.0,7.0),(17.0,13.5),(19.0,19.0,'k'),(12.0,20.8),(5.0,19.0,'k'),(6.5,13.5),(9.0,7.0)], True)
    shade = [(13.0,5.5),(17.0,13.5),(19.0,19.0),(15.0,20.2),(15.5,13.0)]
    raw('shoot', 'a: sheath  b: flesh', [
        ('b', smooth([(5.5,18.5,'k'),(12.0,17.2),(18.5,18.5,'k'),(18.0,21.0),(12.0,22.0),(6.0,21.0)], True)),
        ('a', cone),
        ('a-light', smooth([(11.5,3.5,'k'),(9.5,7.5),(7.3,13.0),(6.0,18.0),(8.0,13.0),(10.5,7.0)], True)),
        ('a-shade', smooth(shade, True)),
        ('b', smooth(leafshape(12.0,2.8,13.0,8.0,1.6), True)),
        ('a', poly([(6.5,13.0),(12.0,15.5),(17.5,13.0),(18.6,17.5),(12.0,19.6),(5.5,17.5)])),
    ], hair=[hatch(shade, 60, 0.7)],
       lines=['M7.2 10.5Q12 13.2 16.4 10.5', 'M8.6 7Q12 9 14.0 7M6.5 13.5Q12 16 17.5 13.5', 'M12 3L12.6 20', 'M9.5 9L9.0 13M14.5 9.5L15.0 13M8 15.5L7.5 19M16 15.5L16.8 19.2'], check=False)

def bracket():
    def shelf(y, w, h):
        # fan-shaped bracket: rounded top edge, flatter gill edge below, fixed on the trunk at x=8
        top = smooth([(8.0,y,'k'),(8.0 + w * 0.3,y - h * 0.95),(8.0 + w * 0.78,y - h * 0.6),(8.0 + w,y + h * 0.2,'k'),(8.0 + w * 0.6,y + h * 0.55),(8.0 + w * 0.2,y + h * 0.45)], True)
        gill = poly([(8.0 + w * 0.2,y + h * 0.45),(8.0 + w * 0.6,y + h * 0.55),(8.0 + w,y + h * 0.2),(8.0 + w * 0.97,y + h * 0.55),(8.0 + w * 0.6,y + h * 0.95),(8.0 + w * 0.2,y + h * 0.8)])
        return top, gill
    sh = [shelf(5.5, 14.0, 3.6), shelf(11.5, 12.5, 3.4), shelf(17.5, 13.0, 3.2)]
    items = [('b', smooth([(3.0,3.5,'k'),(8.5,3.0,'k'),(9.0,12.0),(8.5,21.0,'k'),(3.0,21.0,'k'),(4.0,12.0)], True)),
             ('b-shade', poly([(7.0,3.0),(8.5,3.0),(9.0,12.0),(8.5,21.0),(6.8,21.0),(7.4,12.0)]))]
    hair = [hatch([(3.0,4.0),(5.0,4.0),(5.5,20.5),(3.2,20.5)], 80, 0.7)]; lines = []
    for i, (top, gl) in enumerate(sh[::-1]):
        items += [('b', gl), ('a', top)]
    y0s = [(5.5, 14.0, 3.6), (11.5, 12.5, 3.4), (17.5, 13.0, 3.2)]
    for y, w, h in y0s:
        items.append(('a-light', smooth([(9.0,y - 0.6),(8.0 + w * 0.3,y - h * 0.75),(8.0 + w * 0.6,y - h * 0.55),(8.0 + w * 0.35,y - h * 0.1)], True)))
        lines.append(f'M{q(9.5)} {q(y)}Q{q(8.0 + w * 0.5)} {q(y - h * 0.6)} {q(8.0 + w * 0.9)} {q(y + h * 0.1)}')
        lines.append(f'M{q(8.0 + w * 0.2)} {q(y + h * 0.45)}Q{q(8.0 + w * 0.6)} {q(y + h * 0.58)} {q(8.0 + w)} {q(y + h * 0.2)}')
        hair.append(hatch([(8.0 + w * 0.7,y - h * 0.4),(8.0 + w * 0.95,y + h * 0.1),(8.0 + w * 0.6,y + h * 0.5),(8.0 + w * 0.5,y + h * 0.2)], 60, 0.5))
    raw('bracket', 'a: shelves  b: trunk and gills', items, hair=hair, lines=lines, check=False)

def tuft():
    rock = smooth([(4.5,18.8,'k'),(6.5,17.0),(12.0,16.4),(18.0,17.0),(20.0,18.9,'k'),(16.5,21.0),(7.5,21.0)], True)
    moss = smooth([(3.0,18.0,'k'),(2.6,13.5),(4.6,10.5),(4.8,7.0),(8.0,5.6),(9.5,2.8),(12.5,4.4),(15.5,2.6),(17.5,5.8),(20.0,6.8),(20.2,10.5),(21.6,13.5),(21.0,18.0,'k'),(12.0,19.0)], True)
    sh = [(15.5,4.0),(17.5,5.8),(20.0,6.8),(20.2,10.5),(21.6,13.5),(21.0,18.0),(14.0,18.8),(15.5,11.5)]
    raw('tuft', 'a: lichen  b: stone', [
        ('b', rock), ('b-shade', poly([(13.0,17.0),(18.0,17.0),(20.0,18.9),(16.5,21.0),(12.0,21.0)])),
        ('a', moss),
        ('a-light', smooth([(5.5,13.0),(6.8,9.0),(9.0,7.0),(10.5,5.2),(9.5,9.5),(7.5,14.5)], True)),
        ('a-shade', smooth(sh, True)),
    ], hair=[hatch(sh, 55, 0.6), hatch([(14.0,15.2),(19.0,15.0),(21.3,18.2),(17.0,20.8),(12.0,20.8)], 40, 0.8)],
       lines=['M5 12Q6.5 10 8.2 11.6M9 9Q11 7 13 9.2M14.5 8.5Q16.5 7 18 9M7 15.5Q9 13.5 11 15.5M13 14.5Q15 12.5 17.5 14.8M17.5 11.5Q19.4 10.4 20.4 12'], check=False)

def fiddlehead():
    stem = path_through([(10.0,21.0),(10.8,16.5),(11.5,12.0),(13.5,8.5),(16.5,7.0)], 8)
    ctr = [(16.5,7.0),(18.8,8.0),(19.6,10.5),(18.2,12.8),(15.8,13.0),(14.4,11.2),(15.0,9.6),(16.6,9.4),(17.2,10.4)]
    spiral = path_through([(13.5,8.5)] + ctr, 6)
    n1 = len(stem); w1 = [0.75 - 0.18 * i / (n1 - 1) for i in range(n1)]
    n2 = len(spiral); w2 = [1.0 - 0.75 * (i / (n2 - 1)) ** 0.8 for i in range(n2)]
    L1, R1 = ribbon(stem, w1); L2, R2 = ribbon(spiral, w2)
    c2 = [(p[0], p[1]) for p in spiral]
    raw('fiddlehead', 'a: frond  b: stem', [
        ('b', poly(L1 + R1[::-1])),
        ('a', poly(L2 + R2[::-1])),
        ('a-shade', poly(c2 + R2[::-1])),
        ('a-light', poly(L2[:n2 * 2 // 3] + c2[:n2 * 2 // 3][::-1])),
        ('b', smooth(leafshape(10.8,16.5,5.0,13.0,1.4), True)),
        ('b', smooth(leafshape(10.6,18.5,16.5,15.5,1.3), True)),
    ], hair=[hatch(c2 + R2[::-1], 60, 0.5)],
       lines=['M10.8 16.5L6 13.7M10.6 18.5L15.6 16.2', 'M10.1 20.8L11.3 12.5'], check=False)

def raceme():
    stem = poly([(11.3,2.6),(12.7,2.6),(12.4,8.0),(11.6,8.0)])
    rows = [(8.0,[(9.4,0),(12.0,0),(14.6,0)]), (10.4,[(8.3,0),(10.7,0),(13.3,0),(15.7,0)]), (12.9,[(9.0,0),(11.4,0),(13.8,0)]), (15.2,[(10.0,0),(12.8,0)]), (17.4,[(11.4,0)]), (19.4,[(12.0,0)])]
    pods = [(x, y) for y, r in rows for x, _ in r]
    raw('raceme', 'a: flowers  b: stalk and leaf', [
        ('b', poly([(11.4,2.4),(12.6,2.4),(13.0,8.6),(11.0,8.6)])),
        ('b', smooth(leafshape(12.6,3.5,19.0,2.6,1.4), True) + smooth(leafshape(11.4,3.5,5.5,2.8,1.4), True)),
        ('a', ''.join(smooth(leafshape(x, y - 1.7, x + 0.4, y + 2.1, 1.35), True) for x, y in pods)),
        ('a-light', ''.join(poly(circ(x - 0.5, y - 0.4, 0.55, 6)) for x, y in pods if x < 12.5)),
        ('a-shade', ''.join(smooth(leafshape(x + 0.3, y - 0.2, x + 0.4, y + 2.1, 0.9), True) for x, y in pods if x >= 12.0)),
    ], hair=[], lines=['M12 8.6L12 19', ''.join(seg((x, y - 1.2), (x + 0.2, y + 1.2)) for x, y in pods[::2])],
       fills=[], check=False)

for f in (coconut, shoot, bracket, tuft, fiddlehead, raceme): f()
