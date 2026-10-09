"""Face portraits (head and a short neck, facing left) for reptiles, serpents, eels, worms and the like.
Each keeps the slot letters of the whole-body drawing it replaced."""
from cb_lib import *
from cra_lib import limb

def ell(cx, cy, rx, ry, k=14, a=0.0):
    ca, sa = math.cos(a), math.sin(a)
    return [(cx + rx * math.cos(2 * math.pi * i / k) * ca - ry * math.sin(2 * math.pi * i / k) * sa,
             cy + rx * math.cos(2 * math.pi * i / k) * sa + ry * math.sin(2 * math.pi * i / k) * ca) for i in range(k)]

def neck_ribbon(pts, w0, w1, n=8):
    c = path_through(pts, n); m = len(c)
    ws = [w0 + (w1 - w0) * (i / (m - 1)) ** 0.8 for i in range(m)]
    L, R = ribbon(c, ws)
    return c, L, R

def bandsof(L, R, lo, hi, step, w=2):
    return ''.join(poly([L[i], L[i + w], R[i + w], R[i]]) for i in range(lo, hi, step))

def serpent():
    head = [(3.0,10.6),(4.0,8.8),(6.0,7.6),(9.0,7.2),(12.0,8.2),(13.4,10.4),(12.4,12.6),(9.0,13.2),(5.4,12.6),(3.4,11.8)]
    neck = [(20.4,21.8),(19.2,17.0),(16.4,13.6),(12.6,11.4)]
    c, L, R = neck_ribbon(neck, 1.2, 2.0)
    n = len(c)
    throat = [(3.4,11.8),(5.4,12.6),(9.0,13.2),(12.4,12.6),(13.0,14.4),(12.0,16.4),(10.6,17.0),(10.2,15.0),(8.0,13.8),(5.0,12.8)]
    bands = bandsof(L, R, 10, n - 3, 5)
    raw('serpent', 'a: body  b: bands  c: eye and throat', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', bands, True),
        ('a', S(head)),
        ('a-light', S([(3.6,10.2),(4.6,8.8),(6.4,8.0),(9.0,7.6),(8.0,9.0),(5.0,10.2)])),
        ('c', poly(throat), True),
        ('c', S(ell(7.0, 9.4, 1.1, 0.9)), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M3.4 11.8Q8 13.0 12.8 11.8', 'M5.6 8.2Q7.0 7.6 8.6 8.2'],
       fills=[sq(7.0,9.4,0.3), sq(4.0,9.8,0.17), [(6.9,8.6),(7.2,8.6),(7.2,10.2),(6.9,10.2)]], check=False)

def viper():
    head = [(3.0,11.0),(4.4,9.2),(7.0,8.0),(10.0,7.2),(13.4,7.6),(15.0,9.8),(14.4,12.4),(11.0,13.4),(7.0,13.0),(3.8,12.2)]
    neck = [(19.6,21.8),(20.0,17.6),(17.8,14.0),(14.0,12.0)]
    c, L, R = neck_ribbon(neck, 1.3, 2.1)
    n = len(c)
    dia = ''
    for i in range(8, n - 4, 6):
        p0, p1 = c[i - 2], c[i + 2]; dx, dy = p1[0] - p0[0], p1[1] - p0[1]; m = math.hypot(dx, dy) or 1; nx, ny = -dy / m, dx / m; w = 1.25
        dia += poly([p0, (c[i][0] + nx * w, c[i][1] + ny * w), p1, (c[i][0] - nx * w, c[i][1] - ny * w)])
    raw('viper', 'a: body  b: pattern  c: throat', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', dia, True),
        ('a', S(head)),
        ('a-light', S([(3.8,10.6),(5.0,9.2),(7.4,8.4),(10.0,7.8),(9.0,9.4),(5.6,10.6)])),
        ('b', poly([(11.0,7.6),(13.2,8.0),(14.0,9.6),(12.4,9.2),(11.0,8.6)]), True),
        ('c', poly([(3.8,12.2),(7.0,13.0),(11.0,13.4),(14.4,12.4),(14.6,14.6),(13.0,16.6),(11.0,15.6),(7.0,13.8)]), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M3.8 12.0Q9 13.2 14.2 12.0', 'M5.6 9.6Q7.2 8.6 9.0 9.2', 'M8.0 7.8L9.4 8.8'],
       fills=[sq(7.6,10.0,0.28), [(7.4,9.2),(7.8,9.2),(7.8,10.8),(7.4,10.8)], sq(4.4,10.2,0.17)], check=False)

def tree_serpent():
    branch = poly([(2.4,19.0),(8.0,18.0),(15.0,18.4),(21.6,17.6),(21.6,19.6),(15.0,20.4),(8.0,20.0),(2.4,20.8)])
    twig = poly([(15.0,18.2),(16.0,14.6),(17.0,14.6),(16.2,18.4)])
    head = [(3.0,8.2),(4.2,6.4),(6.4,5.4),(9.4,5.2),(11.6,6.4),(12.0,8.6),(10.8,10.6),(7.6,11.0),(4.6,10.4)]
    neck = [(7.6,19.4),(13.0,16.2),(16.8,12.4),(15.0,8.8),(11.0,9.0)]
    c, L, R = neck_ribbon(neck, 1.1, 1.7)
    n = len(c)
    bands = bandsof(L, R, 4, n - 8, 5)
    raw('tree-serpent', 'a: body  b: bands  c: branch', [
        ('c', branch), ('c', twig), ('c-shade', poly([(2.4,19.8),(8.0,19.0),(15.0,19.4),(21.6,18.6),(21.6,19.6),(15.0,20.4),(8.0,20.0),(2.4,20.8)])),
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', bands, True),
        ('a', S(head)),
        ('a-light', S([(3.6,7.8),(4.6,6.6),(6.6,5.8),(9.2,5.6),(8.0,7.2),(5.0,8.0)])),
        ('b', S([(4.6,10.4),(7.6,11.0),(10.8,10.6),(10.0,9.4),(7.0,9.6)]), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M3.2 8.8Q7 10.0 11.2 9.0', 'M4.2 19.6L20.6 18.6', 'M4.6 7.6Q6 6.8 7.4 7.4'],
       fills=[sq(6.4,7.6,0.28), sq(3.8,7.8,0.16)], check=False)

def constrictor():
    head = [(2.8,10.8),(3.4,8.4),(5.8,6.6),(9.2,6.0),(12.6,6.8),(14.4,9.2),(14.0,12.4),(10.6,13.8),(6.0,13.4),(3.4,12.2)]
    neck = [(20.0,21.8),(20.6,17.0),(18.4,12.6),(14.4,10.8)]
    c, L, R = neck_ribbon(neck, 1.6, 2.7)
    n = len(c)
    bands = bandsof(L, R, 8, n - 3, 6)
    raw('constrictor', 'a: body  b: bands  c: throat', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', bands, True),
        ('a', S(head)),
        ('a-light', S([(3.4,10.2),(4.0,8.6),(6.2,7.0),(9.2,6.5),(8.4,8.4),(5.4,9.8)])),
        ('b', poly([(9.6,6.4),(12.4,7.0),(13.8,9.2),(11.6,9.0),(9.6,8.0)]), True),
        ('c', poly([(3.4,12.2),(6.0,13.4),(10.6,13.8),(14.0,12.4),(14.2,15.0),(12.6,17.4),(10.2,17.8),(10.0,15.4),(6.0,14.2)]), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M3.2 11.6Q9 13.2 14.0 11.8', 'M5.4 8.8Q7.0 7.8 8.6 8.4'],
       fills=[sq(7.0,9.6,0.32), [(6.8,8.8),(7.2,8.8),(7.2,10.4),(6.8,10.4)], sq(3.9,9.8,0.17)], check=False)

def eel():
    head = [(2.6,12.4),(3.4,10.6),(6.0,9.2),(9.6,8.8),(12.6,9.4),(13.0,12.0),(12.6,14.6),(9.6,15.2),(5.6,14.8),(3.2,13.6)]
    c, L, R = neck_ribbon([(12.0,11.9),(15.6,11.6),(19.0,12.6),(21.0,15.6),(20.6,19.6)], 2.7, 0.5, 8)
    n = len(c)
    # dorsal fin: a tall sail standing off the upper edge from behind the head to the tail bend, tallest mid-back
    i0, i1 = 2, n - 5
    def crest(i):
        nx, ny = R[i][0] - c[i][0], R[i][1] - c[i][1]; m = math.hypot(nx, ny) or 1
        t = (i - i0) / (i1 - 1 - i0); h = 3.0 * math.sin(math.pi * min(1.0, 0.1 + 0.9 * t)) + 0.4
        return (R[i][0] + nx / m * h, R[i][1] + ny / m * h)
    tops = [crest(i) for i in range(i0, i1)]
    fin = [R[i] for i in range(i0, i1)] + tops[::-1]
    rays = ''.join(seg(R[i], crest(i)) for i in range(i0 + 1, i1, 2))
    raw('eel', 'a: back and head  b: belly  c: dorsal fin and gill', [
        ('c', poly(fin)),
        ('c-shade', poly([R[i] for i in range(i0, i1)] + [((R[i][0] + crest(i)[0]) / 2, (R[i][1] + crest(i)[1]) / 2) for i in range(i1 - 1, i0 - 1, -1)])),
        ('a', poly(L + R[::-1])),
        ('a-shade', poly(c + L[::-1])),
        ('a', S(head)),
        ('a-light', S([(4.0,11.2),(6.0,9.8),(9.6,9.4),(11.8,10.0),(8.6,11.0),(5.6,11.8)])),
        ('b', poly([(3.0,13.6),(5.6,14.8),(9.6,15.2),(12.6,14.6),(12.8,13.0),(9.0,13.8),(6.0,13.2)]), True),
        ('c', S([(8.6,12.2),(10.8,12.6),(11.0,14.0),(9.2,13.6)]), True),
    ], hair=[], lines=['M2.8 12.8Q8 13.8 12.6 12.8', 'M11.8 9.6Q12.6 12 11.8 14.4', rays],
       fills=[sq(5.8,11.0,0.3), sq(3.6,12.2,0.17)], check=False)

def worm():
    c, L, R = neck_ribbon([(21.0,20.8),(19.0,16.6),(15.6,13.4),(11.4,11.4)], 1.9, 2.8, 8)
    n = len(c)
    segs = ''.join(seg(L[i], R[i]) for i in range(3, n - 3, 3))
    plates = bandsof(L, R, 5, n - 5, 6)
    cx, cy = 7.4, 10.2
    raw('worm', 'a: back  b: plates', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', plates, True),
        ('a', S(ell(cx + 2.0, cy + 0.6, 3.5, 4.4, 14, -0.1))),
        ('b', poly(ell(cx, cy, 2.9, 4.2, 18, 0.0)), True),
        ('a', poly(ell(cx - 0.2, cy, 2.0, 3.0, 16, 0.0)), True),
    ], hair=[hatch(c + R[::-1], 45, 0.8)], lines=[segs, 'M4.6 10.2L9.0 10.2M5.6 7.4L8.2 9.4M5.6 13.0L8.2 11.0M7.4 6.6L7.4 9.2M7.4 11.2L7.4 13.8'],
       fills=[ell(cx - 0.4, cy, 1.0, 1.7, 12)], check=False)

def leech():
    c, L, R = neck_ribbon([(21.0,19.6),(18.6,14.8),(14.4,12.4),(10.4,11.8)], 1.4, 2.8, 8)
    n = len(c)
    rings = ''.join(seg(L[i], R[i]) for i in range(3, n - 4, 3))
    bands = bandsof(L, R, 6, n - 6, 9)
    raw('leech', 'a: body  b: bands  c: mouth', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])), ('b', bands, True),
        ('a', S(ell(10.6, 11.8, 3.0, 3.6, 14))),
        ('c', S(ell(6.4, 11.8, 2.6, 4.4, 16)), True),
        ('c-shade', S(ell(6.0, 11.8, 1.6, 3.0, 16)), True),
    ], hair=[hatch(c + R[::-1], 50, 0.7)], lines=[rings, 'M3.8 11.8L8.0 11.8M4.8 9.4L7.2 10.6M4.8 14.2L7.2 13.0'],
       fills=[ell(5.9, 11.8, 0.7, 1.4, 10), sq(9.6,8.6,0.3), sq(11.4,8.6,0.25)], check=False)

def lizard():
    head = [(2.4,11.4),(3.6,10.2),(6.4,9.0),(8.4,7.6),(10.6,7.0),(13.2,8.0),(14.4,10.4),(13.4,13.0),(10.0,13.8),(6.0,13.2),(3.2,12.6)]
    c, L, R = neck_ribbon([(13.0,11.4),(16.4,13.2),(19.0,16.4),(21.0,21.2)], 2.6, 2.2, 8)
    n = len(c)
    spikes = ''.join(poly([L[i], (L[i][0] + 0.2, L[i][1] - 1.5), L[i + 2]]) for i in range(1, n - 6, 3))
    raw('lizard', 'a: back  b: ridge and limbs', [
        ('b', spikes),
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])),
        ('b', S([(9.6,13.4),(12.6,13.2),(14.6,14.8),(14.0,18.0),(11.6,17.0)]), True),
        ('a', S(head)),
        ('a-light', S([(3.6,10.8),(6.4,9.6),(8.6,8.2),(10.6,7.6),(9.2,9.4),(5.6,11.2)])),
        ('a-light', S(ell(9.2, 9.4, 1.4, 1.2)), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M2.8 12.2L6.4 12.6L10.0 12.4L13.4 12.0', 'M7.4 8.4L9.2 8.0L11.0 8.8'],
       fills=[sq(9.4,9.4,0.32), sq(3.6,10.8,0.17)], check=False)

def gecko():
    # broad rounded head with a big slit-pupil eye, bold back spots, and a gripping forefoot with round toe pads
    head = [(2.4,11.6),(3.0,9.0),(5.4,7.0),(8.6,6.2),(12.0,6.8),(14.4,9.4),(14.4,12.8),(11.0,14.6),(6.6,14.4),(3.4,13.4)]
    c, L, R = neck_ribbon([(13.0,11.8),(16.4,13.8),(19.0,17.0),(21.0,21.2)], 2.6, 2.2, 8)
    n = len(c)
    spots = ''.join(poly(ell(c[i][0] - 0.2, c[i][1], 0.65, 0.65, 8)) for i in range(2, n - 5, 3))
    headspots = poly(ell(5.8, 8.8, 0.6, 0.5, 8)) + poly(ell(11.8, 8.2, 0.7, 0.6, 8)) + poly(ell(12.6, 11.4, 0.6, 0.6, 8))
    foot = poly([(10.6,14.0),(15.0,14.2),(15.6,17.4),(12.4,18.2),(10.4,17.0)])
    toes = ''
    pads = ''.join(poly(ell(x, y, 1.0, 1.0, 8)) for x, y in [(8.4,19.6),(10.6,21.0),(13.2,21.4),(15.8,20.4)])
    toelimbs = ''.join(limb([(12.6, 17.4), (x * 0.5 + 6.3, (y + 17.4) / 2 + 0.2), (x, y)], 0.8, 0.7) for x, y in [(8.4,19.4),(10.6,20.8),(13.2,21.2),(15.8,20.2)])
    raw('gecko', 'a: back  b: spots and toe pads', [
        ('a', poly(L + R[::-1])), ('a-shade', poly(c + R[::-1])),
        ('b', spots, True),
        ('a', toelimbs), ('a', foot), ('b', pads, True),
        ('a', S(head)),
        ('a-light', S([(3.2,10.8),(5.6,8.2),(8.6,7.2),(11.6,7.6),(8.4,9.0),(5.4,10.6)])),
        ('b', headspots, True),
        ('a-light', S(ell(8.6, 10.2, 2.0, 2.0)), True),
    ], hair=[hatch(c + R[::-1], 50, 0.8)],
       lines=['M2.8 12.4Q8 14.0 13.6 12.6', toes],
       fills=[[(8.4,8.6),(8.8,8.6),(8.8,11.8),(8.4,11.8)], sq(3.6,11.0,0.18), sq(4.6,10.6,0.15)], check=False)

def turtle():
    # an opaque domed shell behind a large, dominant head; scutes are the shell's shade tone with a light rim
    shell = [(9.0,15.6),(9.4,10.4),(12.4,6.4),(16.4,4.4),(20.2,5.8),(22.0,9.6),(22.0,15.6)]
    head = [(1.8,16.6),(2.4,13.6),(4.8,11.4),(8.0,11.0),(10.8,12.6),(13.0,15.0),(15.6,16.4),(17.2,19.0),(14.6,21.6),(9.4,21.8),(5.0,21.0),(2.4,19.4)]
    scute = lambda pts: poly(pts)
    raw('turtle', 'a: shell (shade tone is the plate and seams, base the scutes)  b: head and limbs  c: beak tip', [
        ('a-shade', S(shell)),
        ('a', scute([(13.0,7.8),(16.2,5.8),(19.0,7.0),(18.2,10.6),(14.2,10.8)])),
        ('a', scute([(19.8,7.6),(21.6,10.4),(21.4,14.6),(18.8,14.6),(18.8,11.4)])),
        ('a', scute([(14.0,11.6),(17.8,11.6),(17.8,14.6),(13.6,14.6)])),
        ('a', scute([(9.8,14.6),(9.8,11.2),(12.2,8.8),(13.0,11.8),(12.8,14.6)])),
        ('a-light', S([(14.4,8.4),(16.2,6.8),(17.6,7.6),(15.4,9.6)]), True),
        ('b', S(head)),
        ('b-light', S([(3.0,15.8),(4.8,12.4),(8.0,11.6),(10.2,13.0),(6.6,13.8),(4.2,17.2)])),
        ('b-shade', S([(10.0,19.0),(14.4,18.0),(16.8,19.4),(14.4,21.4),(9.8,21.4)])),
        ('b-shade', poly([(1.8,16.6),(2.4,14.4),(4.8,14.8),(5.6,16.6),(5.0,18.6),(2.4,19.2)]), True),
        ('c', poly([(1.8,16.6),(2.2,15.4),(3.2,15.8),(3.0,17.4)]), True),
        ('b-shade', poly([(5.4,12.6),(9.6,12.2),(9.4,13.2),(5.6,14.0)]), True),
    ], hair=[hatch([(19.8,7.6),(21.6,10.4),(21.4,14.6),(18.8,14.6),(18.8,11.4)], 50, 0.6)],
       lines=['M2.2 18.2L5.6 17.6L8.0 19.0', 'M11.0 17.0Q10.2 18.8 10.8 20.6M13.6 18.0Q13.0 19.4 13.4 20.8', 'M9.0 15.6L22.0 15.6', 'M2.8 15.6L4.2 15.6'],
       fills=[sq(7.0,15.6,0.8), sq(3.2,16.2,0.2), sq(3.2,18.0,0.2), [(6.8,14.2),(7.2,14.2),(7.2,17.0),(6.8,17.0)]], check=False)

def croc(blunt, name):
    if not blunt:
        out = [(2.2,12.6),(2.4,11.2),(4.0,10.6),(7.0,10.2),(8.8,8.4),(10.4,7.2),(12.6,7.4),(13.6,9.2),(16.4,9.6),(19.6,10.6),(21.8,12.6),(21.8,17.4),(18.6,18.2),(14.0,17.4),(9.4,15.8),(5.4,14.6),(2.8,14.0)]
        belly = [(2.8,14.0),(5.4,14.6),(9.4,15.8),(14.0,17.4),(18.6,18.2),(21.8,17.4),(21.8,15.6),(15.0,15.2),(9.0,14.0),(5.0,13.4)]
        mouth = 'M2.6 13.4Q7 13.8 10.0 15.0Q12.4 16.0 14.6 16.4'
        sk = 'a: hide  b: jaw and throat  c: back plates'
        nos = sq(3.4, 11.6, 0.2)
        shade = [(14.0,11.4),(18.6,11.6),(21.8,13.2),(21.8,17.4),(18.6,18.2),(14.0,17.4)]
        eye = (11.4, 8.2)
    else:
        # heavier and blunter than the crocodile: a deep, broad head with a short square snout, swollen nostril
        # knob, heavy brow bosses and a thick lower jaw, with the mud-caked jaw colour on top of the muzzle
        out = [(2.6,11.4),(3.2,9.4),(5.6,8.6),(7.8,8.8),(8.8,6.6),(10.8,5.2),(13.4,5.4),(14.6,7.8),(17.2,8.0),(20.4,9.0),(22.0,11.6),(22.0,19.2),(18.6,20.8),(14.0,20.4),(8.6,19.2),(4.2,17.6),(2.4,15.0)]
        belly = [(4.6,9.4),(7.6,9.0),(9.6,10.6),(11.6,12.2),(12.4,14.4),(9.6,14.2),(6.4,13.2),(3.8,12.2)]
        mouth = 'M2.6 15.0Q7 15.4 10.0 16.6Q12.6 17.6 15.0 18.0'
        sk = 'a: hide  b: mud on the muzzle  c: back plates'
        nos = sq(3.8, 10.8, 0.3)
        shade = [(13.0,11.4),(18.6,11.4),(22.0,13.2),(22.0,19.2),(18.6,20.8),(13.0,19.6)]
        eye = (11.8, 7.0)
    top = 9.6 if not blunt else 8.0
    plates = ''.join(poly([(x, top + (x - 14) * 0.18), (x + 0.9, top - 1.6 + (x - 14) * 0.18), (x + 1.8, top + 0.2 + (x - 14) * 0.18)]) for x in (14.6, 16.8, 19.0))
    items = [('a', poly(out)), ('a-shade', poly(shade)), ('a-light', poly([(3.0,11.0),(4.6,10.6),(7.2,10.4),(8.8,8.8),(10.4,7.8),(9.4,10.0),(5.6,11.4)] if not blunt else [(3.4,10.6),(5.6,9.4),(7.8,9.4),(9.0,7.2),(10.8,6.0),(10.0,8.6),(6.4,10.8)]))]
    if blunt: items += [('c', plates), ('b', poly(belly), True), ('a-shade', poly([(9.6,6.8),(13.6,6.4),(14.2,8.6),(10.0,9.0)]), True)]
    else: items += [('b', poly(belly), True), ('c', plates)]
    items += [('a', S(ell(eye[0], eye[1] + (0.0 if not blunt else 0.2), 1.8 if not blunt else 2.1, 1.5 if not blunt else 1.7, 12)))]
    raw(name, sk, items, lines=[mouth, 'M%.1f %.1fQ%.1f %.1f %.1f %.1f' % (eye[0] - 2, eye[1] + .2, eye[0], eye[1] - 1.4, eye[0] + 1.8, eye[1] + .2)], fills=[ell(eye[0] - .2, eye[1] + .2, 0.4, 0.55, 10), nos], check=False)

def skate():
    # diamond ray: pointed snout on the left, wing tips swept back, a notch behind each wing, tail spine on the right
    disc = [(1.8,12.0,'k'),(5.0,9.6),(8.4,5.4),(12.6,2.4,'k'),(15.6,5.6),(19.4,9.0),(21.4,11.0),(21.4,13.0),(19.4,15.0),(15.6,18.4),(12.6,21.6,'k'),(8.4,18.6),(5.0,14.4)]
    tail = poly([(20.0,11.0),(22.4,12.0),(20.0,13.0)])
    raw('skate', 'a: back  b: eye rings and nostrils  c: tail spine', [
        ('c', tail),
        ('a', S(disc)),
        ('a-light', S([(2.8,11.4),(5.2,9.4),(8.6,6.0),(12.4,3.4),(11.4,7.4),(7.2,10.4)])),
        ('a-shade', S([(11.0,15.0),(16.0,13.8),(20.2,13.4),(17.0,17.0),(12.6,20.8),(11.0,17.8)])),
        ('b', S(ell(7.2, 9.6, 1.9, 1.5, 12, 0.3)), True), ('b', S(ell(7.2, 14.4, 1.9, 1.5, 12, -0.3)), True),
    ], hair=[], lines=['M3.6 12.0Q5.2 13.8 7.4 12.0', 'M12.4 5.2L14.0 8.8M12.4 18.8L14.0 15.2', 'M10.0 12.0L19.0 12.0'],
       fills=[sq(7.4,9.6,0.62), sq(7.4,14.4,0.62), sq(3.8,10.8,0.26), sq(3.8,13.2,0.26)], check=False)

def heron():
    c, L, R = neck_ribbon([(13.4,11.0),(15.2,15.0),(15.0,19.0),(16.6,21.8)], 1.6, 2.5, 8)
    head = [(7.4,9.2),(8.8,6.4),(11.6,5.2),(14.4,6.4),(15.6,9.0),(14.8,11.8),(11.8,12.4),(8.8,11.6)]
    bill = [(2.2,9.8),(7.8,8.0),(9.2,8.6),(9.4,11.0),(8.0,11.4),(4.0,10.6)]
    plume = [(13.0,5.6),(17.0,4.0),(21.6,3.0),(19.0,5.2),(21.8,6.4),(17.4,7.0),(15.0,8.4)]
    raw('heron', 'a: feather  b: bill  c: eye and plume', [
        ('c', poly(plume)),
        ('a', poly(L + R[::-1])),
        ('a-shade', poly(c + R[::-1])),
        ('a', S(head)),
        ('a-light', S([(8.6,8.6),(9.8,6.8),(12.0,6.0),(13.8,6.8),(11.0,8.0),(9.4,10.0)])),
        ('b', poly(bill)),
        ('b-shade', poly([(2.2,9.8),(4.0,10.6),(8.0,11.4),(9.4,11.0),(8.0,10.2),(4.0,10.0)])),
        ('c', S(ell(10.8, 9.4, 1.5, 1.4, 10)), True),
    ], hair=[hatch(c + R[::-1], 55, 0.6)],
       lines=['M2.4 10.0L8.6 10.0', 'M5.0 9.0L5.6 8.8', 'M13.6 12.6L12.4 14.8M14.4 16.2L12.4 18.4M14.0 19.4L16.4 20.4'],
       fills=[sq(10.8,9.4,0.32), [(10.5,8.0),(11.1,8.0),(11.1,9.2),(10.5,9.2)]], check=False)

serpent(); viper(); tree_serpent(); constrictor(); eel(); worm(); leech(); lizard(); gecko(); turtle(); croc(False, 'crocodile'); croc(True, 'mudjaw'); skate(); heron()
