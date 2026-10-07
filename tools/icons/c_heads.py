from author import *
from sp import *

def strokes(spec):
    """spec: (x, y, dx, dy) short strokes."""
    return ''.join(f'M{q(x)} {q(y)}L{q(x+dx)} {q(y+dy)}' for x, y, dx, dy in spec)

def sq(x, y, r=0.17): return [(x - r, y - r), (x + r, y - r), (x + r, y + r), (x - r, y + r)]

