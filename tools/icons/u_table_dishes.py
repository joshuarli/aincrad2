"""Table shapes for floors 4 to 10: fritters, flatbread, teacup, tokkuri, fish-dish, stewpot."""
import math
from author import *
from sp import *
from c_heads import sq
from f_larder import circ, leafshape
from f_table import ellipse

def blob(cx, cy, rx, ry, n=12, wob=0.0, rot=0.0):
    return [(cx + rx * (1 + wob * math.sin(3 * i + rot)) * math.cos(2 * math.pi * i / n), cy + ry * (1 + wob * math.sin(3 * i + rot)) * math.sin(2 * math.pi * i / n)) for i in range(n)]

def fritters():
    base = smooth([(2.8,15.0,'k'),(5.0,13.4),(12.0,12.6),(19.0,13.4),(21.2,15.0,'k'),(19.0,18.6),(12.0,20.0),(5.0,18.6)], True)
    def patty(cx, cy, rx, ry):
        top = smooth(blob(cx, cy, rx, ry, 12, 0.07, cx), True)
        side = smooth(blob(cx, cy + 1.0, rx, ry, 12, 0.07, cx), True)
        return side, top
    items = [('c', base), ('c-shade', smooth([(14.0,17.5),(19.0,15.5),(21.0,15.2),(19.0,18.4),(12.0,19.8),(8.0,19.2)], True))]
    hair = []; fl = []; lines = []
    for cx, cy, rx, ry in [(8.2,10.8,4.4,3.0), (15.6,10.4,4.4,3.0), (12.0,15.4,5.2,3.4)]:
        side, top = patty(cx, cy, rx, ry)
        items += [('a-shade', side), ('a', top),
                  ('a-light', smooth([(cx - rx * .75, cy - 0.2), (cx - rx * .35, cy - ry * .7), (cx + rx * .1, cy - ry * .85), (cx - rx * .2, cy - ry * .2)], True))]
        items += [('b', smooth(blob(cx + 1.2, cy + 0.3, 0.9, 0.6, 8), True), True), ('b', smooth(blob(cx - 1.4, cy + 0.9, 0.7, 0.5, 8), True), True)]
        hair.append(hatch(smooth(blob(cx + rx * .35, cy + 0.9, rx * .6, ry * .5, 10), True) and [(cx + rx * .1, cy + 0.6), (cx + rx, cy + 0.2), (cx + rx * .8, cy + ry + 0.9), (cx - rx * .3, cy + ry + 1.0)], 55, 0.55))
        lines.append(f'M{q(cx - rx * .5)} {q(cy + ry + 0.4)}Q{q(cx)} {q(cy + ry + 1.2)} {q(cx + rx * .6)} {q(cy + ry + 0.5)}')
    raw('fritters', 'a: batter  b: filling  c: leaf', items, hair=hair, lines=lines, check=False)

def flatbread():
    def disc(cx, cy, rx, ry, th):
        return smooth(blob(cx, cy + th, rx, ry, 16, 0.025), True), smooth(blob(cx, cy, rx, ry, 16, 0.025), True)
    s1, t1 = disc(11.0, 11.4, 9.0, 4.6, 1.3)
    s2, t2 = disc(13.0, 13.6, 9.0, 4.6, 1.6)
    raw('flatbread', 'a: bread  b: blisters  c: topping', [
        ('a-shade', s1), ('a', t1),
        ('a-shade', s2), ('a', t2),
        ('a-light', smooth([(5.0,13.4),(7.0,11.4),(11.0,10.6),(8.0,12.0),(6.4,14.4)], True)),
        ('b', smooth(blob(10.6,14.0,1.5,0.9,8), True), True), ('b', smooth(blob(15.6,13.0,1.2,0.8,8), True), True),
        ('b', smooth(blob(13.0,16.2,1.2,0.7,8), True), True), ('b', smooth(blob(8.4,16.0,0.9,0.6,8), True), True),
        ('c', smooth(blob(18.4,15.6,0.8,0.5,6), True), True), ('c', smooth(blob(7.0,13.4,0.7,0.45,6), True), True),
    ], hair=[hatch([(15.0,12.0),(20.5,14.0),(19.0,17.6),(13.0,19.2),(16.0,15.2)], 55, 0.55), hatch([(4.5,14.0),(8.0,17.0),(13.0,19.2),(9.0,18.2)], 55, 0.6)],
       lines=['M4.4 15.6Q13 20.0 21.5 14.8', 'M9.0 8.2Q14 7.2 18.0 9.6'], check=False)

def teacup():
    body = smooth([(4.0,9.0,'k'),(4.6,13.4),(7.0,17.4),(10.0,18.6),(14.0,18.6),(17.0,17.4),(19.4,13.4),(20.0,9.0,'k'),(12.0,11.4)], True)
    rim = smooth(ellipse(12.0, 9.0, 8.0, 2.6, 16), True)
    raw('teacup', 'a: cup  b: tea  c: band', [
        ('c', poly([(8.0,18.0),(16.0,18.0),(15.4,20.6),(8.6,20.6)])), ('c-shade', poly([(12.6,18.0),(16.0,18.0),(15.4,20.6),(12.6,20.6)])),
        ('a', body),
        ('a-light', smooth([(5.0,10.4),(5.6,13.4),(7.6,16.6),(9.0,17.6),(7.6,13.6),(6.6,10.8)], True)),
        ('a-shade', smooth([(15.6,16.8),(18.6,13.4),(19.4,10.6),(16.4,13.6),(14.0,17.8)], True)),
        ('a', rim),
        ('b', smooth(ellipse(12.0, 9.1, 6.9, 2.0, 16), True), True),
        ('b-light', smooth([(7.4,8.8),(9.4,7.8),(12.0,7.6),(9.6,8.8)], True)),
        ('c', poly([(4.4,12.2),(19.6,12.2),(19.2,13.4),(4.8,13.4)])),
    ], hair=[hatch([(15.0,13.6),(19.0,13.6),(18.0,15.8),(15.6,17.2),(14.2,17.8)], 55, 0.55), hatch([(14.4,8.4),(18.6,8.8),(16.0,10.4),(13.0,10.6)], 55, 0.5)],
       lines=['M7.0 15.0Q12 17.0 17.0 15.0', 'M9.5 21.0L14.5 21.0', 'M8.8 5.0Q9.6 3.8 8.8 2.8M12.0 5.0Q12.8 3.6 12.0 2.6'], check=False)

def tokkuri():
    body = smooth([(9.4,5.6,'k'),(14.6,5.6,'k'),(14.0,10.0),(14.6,11.6),(18.2,13.6),(19.4,16.8),(17.6,20.0),(14.0,21.2,'k'),(10.0,21.2,'k'),(6.4,20.0),(4.6,16.8),(5.8,13.6),(9.4,11.6),(10.0,10.0)], True)
    raw('tokkuri', 'a: flask  b: liquid  c: band', [
        ('a', body),
        ('a-light', smooth([(6.2,15.0),(7.0,13.8),(9.6,12.4),(7.8,14.6),(7.0,18.0),(6.0,17.4)], True)),
        ('a-shade', smooth([(15.4,13.4),(18.2,14.4),(18.8,17.4),(16.8,19.8),(14.0,20.8),(16.4,17.0)], True)),
        ('a', smooth(ellipse(12.0, 5.6, 3.2, 1.1, 12), True)),
        ('b', smooth(ellipse(12.0, 5.7, 2.2, 0.6, 12), True), True),
        ('c', poly([(9.6,8.4),(14.4,8.4),(14.6,9.6),(9.4,9.6)])), 
        ('c', poly([(5.0,16.2),(19.0,16.2),(18.6,17.8),(5.4,17.8)])),
    ], hair=[hatch([(15.4,13.4),(18.2,14.4),(18.8,17.4),(16.8,19.8),(14.0,20.8),(16.4,17.0)], 55, 0.55), hatch([(13.2,6.4),(14.2,6.4),(14.0,11.0),(13.2,10.2)], 60, 0.4)],
       lines=['M7.0 19.4Q12 21.0 17.0 19.4', 'M10.5 21.6L13.5 21.6'], check=False)

def fish_dish():
    rim = smooth(ellipse(12.0, 15.0, 10.4, 5.0, 18), True)
    well = smooth(ellipse(12.0, 14.6, 8.6, 3.8, 18), True)
    fish = smooth([(3.8,13.0,'k'),(6.0,10.8),(10.0,9.8),(14.0,10.6),(16.6,12.6),(19.6,10.6,'k'),(20.0,13.0),(19.6,16.2,'k'),(16.4,14.6),(13.5,16.4),(9.0,16.8),(5.6,15.6)], True)
    raw('fish-dish', 'a: dish  b: fish  c: garnish', [
        ('a', rim), ('a-shade', poly([(2.2,15.4),(5.0,18.6),(12.0,19.8),(19.0,18.6),(21.8,15.4),(19.0,17.2),(12.0,18.4),(5.0,17.2)])),
        ('a', well, True),
        ('a-shade', poly(ellipse(12.0, 14.8, 8.6, 3.8, 18)[:9] + ellipse(12.0, 14.8, 7.8, 3.0, 18)[8::-1]), True),
        ('b', fish),
        ('b-light', smooth([(5.4,13.0),(7.0,11.6),(10.4,10.6),(13.0,11.0),(9.0,12.0),(6.4,13.8)], True)),
        ('b-shade', smooth([(9.0,16.4),(13.4,15.8),(16.2,14.6),(14.0,16.6),(10.0,17.0)], True)),
        ('c', smooth([(15.0,17.0),(17.6,16.2),(19.0,17.4),(17.0,18.4)], True)),
        ('c', smooth([(4.8,16.6),(6.8,15.8),(8.0,16.8),(6.4,17.6)], True)),
    ], hair=[hatch([(9.0,16.4),(13.4,15.8),(16.2,14.6),(14.0,16.6),(10.0,17.0)], 55, 0.45)],
       fills=[sq(6.6,12.3,0.28)],
       lines=['M8.4 11.0Q9.2 13.2 8.6 16.0', 'M11.0 12.2L14.6 12.6M11.0 13.6L14.4 14.0', 'M17.0 12.8L19.0 11.8M17.2 13.2L19.2 13.2'], check=False)

def stewpot():
    body = smooth([(4.4,8.0,'k'),(4.4,15.0),(5.6,19.0),(8.0,20.6,'k'),(16.0,20.6,'k'),(18.4,19.0),(19.6,15.0),(19.6,8.0,'k'),(12.0,10.4)], True)
    lugl = smooth([(4.6,9.4,'k'),(2.2,9.6),(1.8,11.6),(4.4,12.2,'k'),(3.4,11.4),(3.4,10.4)], True)
    lugr = smooth([(19.4,9.4,'k'),(21.8,9.6),(22.2,11.6),(19.6,12.2,'k'),(20.6,11.4),(20.6,10.4)], True)
    raw('stewpot', 'a: pot  b: stew  c: solids', [
        ('a', lugl), ('a', lugr),
        ('a', body),
        ('a-light', smooth([(5.4,10.5),(5.6,14.8),(6.6,18.0),(7.8,19.4),(7.2,14.4),(6.6,10.8)], True)),
        ('a-shade', smooth([(16.0,12.0),(19.0,11.0),(19.4,15.0),(18.2,18.8),(16.0,20.2),(16.8,15.5)], True)),
        ('a', smooth(ellipse(12.0, 8.0, 7.6, 2.8, 16), True)),
        ('b', smooth(ellipse(12.0, 8.2, 6.4, 2.1, 16), True), True),
        ('b-light', smooth([(7.4,8.0),(9.4,7.0),(12.0,6.8),(9.4,8.2)], True)),
        ('c', smooth(blob(10.0,8.4,1.2,0.7,8), True), True), ('c', smooth(blob(14.4,8.0,1.3,0.7,8), True), True),
        ('c', smooth(blob(12.4,9.0,0.9,0.5,8), True), True),
    ], hair=[hatch([(16.0,12.0),(19.0,11.0),(19.4,15.0),(18.2,18.8),(16.0,20.2),(16.8,15.5)], 55, 0.55), hatch([(14.0,8.8),(18.0,8.4),(16.0,10.0)], 55, 0.45)],
       lines=['M4.6 12.4L19.4 12.4', 'M5.0 16.6Q12 18.0 19.0 16.6', 'M9.0 5.4Q9.8 4.2 9.0 3.2M13.0 5.2Q13.8 4.0 13.0 3.0'], check=False)

for f in (fritters, flatbread, teacup, tokkuri, fish_dish, stewpot): f()
