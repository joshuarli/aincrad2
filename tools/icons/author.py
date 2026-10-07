"""Scratch authoring helpers. The committed artefacts are the SVG files; this only saves arithmetic."""
import os
import pathlib
REPO = pathlib.Path(__file__).resolve().parents[2]
SHAPES = os.environ.get('ICON_OUT') or str(REPO / 'content' / 'icons' / 'shapes')

def n(v):
    s = ('%.2f' % v).rstrip('0').rstrip('.')
    return s if s != '-0' else '0'

def path(pts, close=True):
    d = 'M' + ' '.join(f'{n(x)} {n(y)}' for x, y in pts[:1])
    d += ''.join(f'L{n(x)} {n(y)}' for x, y in pts[1:])
    return d + ('Z' if close else '')

class Diag:
    """45-degree frame. s runs along the diagonal to the upper right, t across toward the upper left;
    one step is half a unit on each axis so every point lands on a half unit."""
    def __init__(self): self.items = []
    def P(self, s, t): return ((s - t) / 2, -(s + t) / 2)
    def fill(self, cls, pts, ink=None):
        self.items.append((cls, [self.P(s, t) for s, t in pts], ink if ink is not None else cls in 'abc'))
    def line(self, pts):
        self.items.append(('ink', [self.P(s, t) for s, t in pts], 'line'))
    def write(self, name, slots, center=(12, 12)):
        xs = [x for _, p, _ in self.items for x, _ in p]; ys = [y for _, p, _ in self.items for _, y in p]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        dx = round((center[0] - cx) * 2) / 2; dy = round((center[1] - cy) * 2) / 2
        items = [(c, [(x + dx, y + dy) for x, y in p], k) for c, p, k in self.items]
        write_svg(name, slots, items)


def write_svg(name, slots, items):
    xs = [x for _, p, _ in items for x, _ in p]; ys = [y for _, p, _ in items for _, y in p]
    assert min(xs) >= 2 and max(xs) <= 22 and min(ys) >= 2 and max(ys) <= 22, (name, min(xs), max(xs), min(ys), max(ys))
    out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">', f'<!-- {slots} -->']
    for c, p, k in items:
        if k == 'line': continue
        out.append(f'<path class="{c}{" in" if (k is False and c in ("a","b","c")) else ""}" d="{path(p)}"/>')
    for c, p, k in items:
        if k == 'line': out.append(f'<path class="ink" d="{path(p, close=False)}"/>')
    out.append('</svg>')
    open(os.path.join(SHAPES, name + '.svg'), 'w').write('\n'.join(out) + '\n')

import re
from sp import scale_d
SCALE = 10
ENGRAVE = True
from kinds import KINDS
SHAPES_DIR = None
def raw(name, slots, items, lines=(), hair=(), check=True, fills=(), lights=None):
    """Design units are 0..24 (a third of a drawing unit); the file is written on a 72 grid.
    items: (class, d[, inner]) in paint order; a/b/c are outlined unless inner. lines: detail strokes (class ink).
    hair: hatching strokes (class h). fills: ink-filled forms (class k)."""
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {24*SCALE} {24*SCALE}">', f'<!-- {slots} -->']
    if ENGRAVE and name in KINDS:
        from autoeng import engrave_items
        auto_hair, auto_lights = engrave_items(name, [(it[0], it[1]) for it in items], KINDS[name])
        hair = list(auto_hair); lights = dict(lights or {})
        for k_, d_ in auto_lights.items(): lights[k_] = lights.get(k_, '') + d_
    for it in items:
        c, d = it[0], it[1]
        if not d.strip(): continue
        cls = c + (' in' if len(it) > 2 and it[2] and c in ('a', 'b', 'c') else '')
        out.append(f'<path class="{cls}" d="{scale_d(d, SCALE)}"/>')
    hair = [d for d in hair if d.strip()]; lines = [d for d in lines if d.strip()]
    for k_, d in (lights or {}).items():
        if d.strip(): out.append(f'<path class="l{k_}" d="{scale_d(d, SCALE)}"/>')
    for d in hair: out.append(f'<path class="h" d="{scale_d(d, SCALE)}"/>')
    for d in lines: out.append(f'<path class="ink" d="{scale_d(d, SCALE)}"/>')
    from sp import poly as _poly
    for d in fills:
        d = d if isinstance(d, str) else _poly(d)
        out.append(f'<path class="k" d="{scale_d(d, SCALE)}"/>')
    out.append('</svg>')
    used = set(re.findall(r'class="l?([abc])[ "-]', '\n'.join(out)))
    desc = '  '.join(part.strip() for part in re.split(r'\s{2,}', slots) if part.strip()[:1] in used)
    out[1] = f'<!-- {desc} -->'
    open(os.path.join(SHAPES, name + '.svg'), 'w').write('\n'.join(out) + '\n')
