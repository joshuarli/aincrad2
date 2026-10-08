import re, glob, os, sys
FIX = '--fix' in sys.argv
ONLY = [a for a in sys.argv[1:] if not a.startswith('--')]  # shape names; none means every shape
def num(v):
    t = ('%.2f' % v).rstrip('0').rstrip('.')
    return '0' if t == '-0' else t
def refit(t, lo, hi):
    """Shrink a drawing that overshoots the margin about its own centre, then slide it inside. Drawn once, at the end of the build."""
    pts = []
    for d in re.findall(r' d="([^"]+)"', t):
        pts += [float(v) for v in re.findall(r'-?\d+\.?\d*', d)]
    xs, ys = pts[0::2], pts[1::2]
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    k = min(1.0, (hi - lo) / (x1 - x0), (hi - lo) / (y1 - y0))
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    dx = max(lo - (cx + (x0 - cx) * k), 0) or min(hi - (cx + (x1 - cx) * k), 0)
    dy = max(lo - (cy + (y0 - cy) * k), 0) or min(hi - (cy + (y1 - cy) * k), 0)
    def one(m):
        vals = [float(v) for v in re.findall(r'-?\d+\.?\d*', m.group(2))]
        out = [num(cx + (v - cx) * k + dx) if i % 2 == 0 else num(cy + (v - cy) * k + dy) for i, v in enumerate(vals)]
        return m.group(1) + ' '.join(out)
    def path(m):
        return ' d="' + re.sub(r'([MLCQ])((?:-?\d+\.?\d*[ ,]*)+)', one, m.group(1)) + '"'
    return re.sub(r' d="([^"]+)"', path, t)
bad = 0
for f in sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'content', 'icons', 'shapes', '*.svg'))):
    if ONLY and os.path.basename(f)[:-4] not in ONLY: continue
    t = open(f).read()
    xs, ys = [], []
    for d in re.findall(r' d="([^"]+)"', t):
        # absolute commands only; pair up numbers (ignore H/V)
        d2 = re.sub(r'[HV]\s*-?[\d.]+', ' ', d)
        nums = [float(v) for v in re.findall(r'-?\d+\.?\d*', d2)]
        xs += nums[0::2]; ys += nums[1::2]
    vb = float(re.search(r'viewBox="0 0 (\d+)', t).group(1)); lo, hi = vb / 12 - 0.01, vb * 11 / 12 + 0.01
    flag = '' if min(xs + ys) >= lo and max(xs + ys) <= hi else '  <-- OUT'
    if flag and FIX:
        open(f, 'w').write(refit(t, lo, hi)); flag = '  (refitted)'
    if flag and not FIX: bad += 1
    print(f'{os.path.basename(f)[:-4]:14s} x {min(xs):5.1f}..{max(xs):5.1f}  y {min(ys):5.1f}..{max(ys):5.1f}{flag}')
print('out of range:', bad)
