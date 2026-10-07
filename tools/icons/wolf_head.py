import sys
import author
from author import *
from sp import *
from engrave import tufts, pip, bbox
from engrave2 import Field, streamlines, furstrokes

import os
WOOD = os.environ.get('ICON_STYLE') == 'woodcut'
K = 2.0 if WOOD else 1.0
STRUCT_ONLY = len(sys.argv) > 1 and sys.argv[1] == 'struct'

sil = [(2.3,10.55),(3.0,10.05),(4.6,9.5),(6.2,8.95),(7.3,8.5),(8.2,7.4),(9.1,6.8),(10.4,2.4),(12.8,5.9),(13.6,5.6),(15.2,2.9),(16.3,6.8),(17.4,8.0),
       (18.6,9.4),(19.4,11.6),(19.6,14.0),(19.0,16.4),(17.6,18.4),(15.4,19.8),(13.0,19.2),(11.0,20.0),(9.4,18.6),(8.6,16.8),(7.4,15.2),(6.4,13.8),(5.0,13.1),(3.3,12.6),(2.4,11.9)]
nface = 13
out = tufts(sil, amp=0.5, step=1.15, seed=7, skip=tuple(range(0, nface)) + (len(sil) - 1, len(sil) - 2, len(sil) - 3))

prims = [(10.2,9.8,3.0,3.3,2.6),(4.9,10.6,3.0,1.45,1.6),(10.8,14.4,3.4,2.8,2.2),(15.8,13.2,4.2,6.0,3.0),(11.2,5.0,1.5,2.7,1.1),(15.0,5.6,1.1,1.9,0.8),(7.6,8.4,1.4,0.8,0.9),(3.0,10.9,0.8,0.7,0.7)]
F = Field(prims)

def flow(x, y):
    if x < 8.0 and y < 12.8: return math.pi - 0.22          # muzzle and brow: toward the nose
    if y > 12.6 and x < 12: return 1.35                      # throat ruff: down
    if x < 12: return 0.55                                   # cheek: back and down
    return 1.0 + (x - 12) * 0.03                             # nape and neck: down and back

ear1_in = [(10.5,4.3),(12.2,6.0),(10.1,6.5)]; ear2_in = [(15.2,4.6),(16.0,6.6),(14.8,6.8)]
cheek_pale = [(7.4,12.4),(9.0,11.0),(11.2,11.8),(11.4,13.6),(10.2,15.4),(9.0,16.6),(8.2,15.0),(7.2,13.8)]
muzzle_pale = [(2.5,11.55),(4.6,11.2),(7.2,11.7),(7.6,12.4),(5.0,12.3),(2.9,12.2)]
throat_pale = [(7.6,12.6),(9.0,14.5),(9.4,17.8),(8.4,16.8),(7.4,15.2),(6.4,13.8)]
pale_all = [muzzle_pale, cheek_pale, throat_pale]

planes = [
    ('a', poly(out)),
    ('a-light', poly([(3.2,10.3),(6.2,9.2),(7.6,8.7),(8.4,7.6),(9.3,7.0),(9.8,9.0),(8.0,10.0),(5.0,10.7)])),
    ('a-light', poly([(9.6,7.0),(10.4,3.6),(11.0,6.4)])),
    ('a-shade', poly([(14.0,8.0),(17.6,8.4),(19.2,12.0),(19.0,16.0),(15.6,18.6),(12.8,13.8)])),
    ('a-shade', poly(ear1_in)), ('a-shade', poly(ear2_in)),
    ('b', poly(muzzle_pale), True), ('b', poly(cheek_pale), True), ('b', poly(throat_pale), True),
    ('c', poly([(6.5,9.55),(7.2,9.05),(8.1,9.1),(8.5,9.5),(7.8,9.85),(6.9,9.85)]), True),
]
eye_rim = poly([(6.3,9.7),(7.2,8.9),(8.2,8.95),(8.8,9.55),(7.9,10.0),(6.9,10.0)])
lines = ['M6.0 8.85Q7.4 8.0 8.9 8.6', 'M5.4 9.3Q5.9 9.15 6.3 9.35',
         'M2.4 11.5L4.4 11.45L7.3 12.25L8.0 13.0L8.5 14.2', 'M2.6 11.9L5.0 12.15', 'M6.9 12.1Q7.7 12.5 7.9 13.2',
         'M2.8 10.7Q3.3 10.35 3.6 10.8', 'M4.0 11.0L4.01 11.0M4.5 11.1L4.51 11.1M5.0 11.2L5.01 11.2M4.2 10.6L4.21 10.6M4.7 10.7L4.71 10.7',
         'M3.7 11.3Q2.9 12.3 2.6 13.5M4.5 11.5Q3.7 12.7 3.5 14.0M5.3 11.7Q4.8 13.0 4.8 14.2',
         eye_rim, 'M5.4 10.2Q5.8 9.9 6.2 10.0']
lines = ['M' + l[1:] if False else l for l in lines]
fills = [[(2.3,10.55),(3.3,10.0),(3.8,10.4),(3.8,11.3),(3.2,11.45),(2.45,11.35)], [(7.3,9.1),(7.8,9.0),(7.9,9.5),(7.4,9.6)], [(6.1,9.5),(6.9,9.0),(6.9,9.2),(6.4,9.7)]]
hair = []; lights = {}
if not STRUCT_ONLY:
    fur_dark = furstrokes(out, F, flow, spacing=0.32 * K, length=(0.7, 1.9), seed=24, tone_lo=0.38, density=lambda t: 0.1 + 0.7 * t)
    fur_light = furstrokes(out, F, flow, spacing=0.3 * K, length=(0.5, 1.4), seed=25, tone_hi=0.5, density=lambda t: 0.85 - t)
    hat = streamlines(out, F, 0.6, spacing=0.34 * K, length=2.6, seed=21, hi=0.95)
    ears_h = hatch(ear1_in, 68, 0.15) + hatch(ear2_in, 68, 0.15)
    pale_fur = ''.join(furstrokes(r, F, lambda x, y, r=r: flow(x, y), spacing=0.34 * K, length=(0.35, 0.9), seed=31 + i, density=lambda t: 0.55) for i, r in enumerate(pale_all))
    ear_tufts = ''.join(f'M{q(x)} {q(y)}L{q(x+dx)} {q(y+dy)}' for x, y, dx, dy in [(10.4,6.6,0.15,-0.9),(10.9,6.6,0.3,-1.0),(11.4,6.5,0.45,-0.9),(11.9,6.2,0.5,-0.8),(15.2,6.7,0.1,-0.8),(15.7,6.6,0.3,-0.8),(16.0,6.3,0.3,-0.7)])
    hair = [hat, ears_h, pale_fur, fur_dark]; lights = {} if WOOD else {'a': fur_light}; lines = lines + [ear_tufts]
raw('wolf', 'a: coat  b: pale muzzle, cheek and throat  c: eye', planes, hair=hair, lines=lines, lights=lights, fills=fills, check=False)
