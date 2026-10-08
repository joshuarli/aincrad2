import os
import sys
INK = (0x3a, 0x2e, 0x26); PLATE = (0xef, 0xe6, 0xd2)
def hx(c): return '#%02x%02x%02x' % tuple(max(0, min(255, round(v))) for v in c)
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def mix(a, b, t): return tuple(a[i] * (1 - t) + b[i] * t for i in range(3))
M = {}
def mat(name, base, shade_t=0.24, light_t=0.28, shade=None, light=None):
    b = rgb(base)
    M[name] = (base, shade or hx(mix(b, INK, shade_t)), light or hx(mix(b, PLATE, light_t)))
for _f in ['materials.py'] + sorted(f for f in os.listdir(os.path.dirname(os.path.abspath(__file__))) if f.startswith('materials_') and f.endswith('.py')):
    exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), _f)).read())
lines = ['pack "codex"', '', '// The ink, the plate and every material. Tones: base, a shade, a light.', f'ink "{hx(INK)}"', f'plate "{hx(PLATE)}"', '']
for k, (b, s, l) in M.items(): lines.append(f'material "{k}" base="{b}" shade="{s}" light="{l}"')
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'content', 'icons', 'palette.kdl'), 'w').write('\n'.join(lines) + '\n')
