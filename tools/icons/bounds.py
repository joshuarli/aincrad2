import re, glob, os, sys
bad = 0
for f in sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'content', 'icons', 'shapes', '*.svg'))):
    t = open(f).read()
    xs, ys = [], []
    for d in re.findall(r' d="([^"]+)"', t):
        # absolute commands only; pair up numbers (ignore H/V)
        d2 = re.sub(r'[HV]\s*-?[\d.]+', ' ', d)
        nums = [float(v) for v in re.findall(r'-?\d+\.?\d*', d2)]
        xs += nums[0::2]; ys += nums[1::2]
    vb = float(re.search(r'viewBox="0 0 (\d+)', t).group(1)); lo, hi = vb / 12 - 0.01, vb * 11 / 12 + 0.01
    flag = '' if min(xs + ys) >= lo and max(xs + ys) <= hi else '  <-- OUT'
    if flag: bad += 1
    print(f'{os.path.basename(f)[:-4]:14s} x {min(xs):5.1f}..{max(xs):5.1f}  y {min(ys):5.1f}..{max(ys):5.1f}{flag}')
print('out of range:', bad)
