#!/usr/bin/env python3
"""Contact sheet for content/icons. usage: sheet.py out.html [shape,shape...] [--recipes file.json] [--theme light|dark] [--ink 1.5]"""
import sys, os, re, json, glob, html
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'content', 'icons')
args = sys.argv[1:]
out = args.pop(0)
opts = {'hair': '0.085', 'detail': '0.14', 'shapes': '', 'vb': '240', 'theme': 'light', 'ink': '0.9', 'recipes': None, 'mode': 'shapes', 'sizes': '16,24,48,96', 'only': None, 'cols': '10'}
rest = []
i = 0
while i < len(args):
    if args[i].startswith('--'):
        opts[args[i][2:]] = args[i+1]; i += 2
    else:
        rest.append(args[i]); i += 1

txt = open(os.path.join(ROOT, 'palette.kdl')).read()
INK = re.search(r'^ink "(#\w+)"', txt, re.M).group(1); PLATE = re.search(r'^plate "(#\w+)"', txt, re.M).group(1)
MAT = {m.group(1): [m.group(2), m.group(3), m.group(4)] for m in re.finditer(r'^material "([^"]+)" base="(#\w+)" shade="(#\w+)" light="(#\w+)"', txt, re.M)}

def shapes():
    d = {}
    for f in sorted(glob.glob(os.path.join(opts['shapes'] or os.path.join(ROOT, 'shapes'), '*.svg'))):
        name = os.path.basename(f)[:-4]
        src = open(f).read()
        inner = re.search(r'<svg[^>]*>(.*)</svg>', src, re.S).group(1)
        inner = re.sub(r'<!--.*?-->', '', inner, flags=re.S).strip()
        slots = re.search(r'<!--\s*(.*?)\s*-->', src, re.S)
        d[name] = (inner, slots.group(1) if slots else '')
    return d

S = shapes()
use = rest[0].split(',') if rest and rest[0] else list(S)
if opts['only']: use = opts['only'].split(',')

def vars_for(slots, neutral=False):
    # slots: dict a/b/c -> material name
    v = ''
    for k, m in slots.items():
        base, shade, light = MAT[m]
        v += f'--{k}:{base};--{k}-shade:{shade};--{k}-light:{light};'
    return v

def icon(shape, slots, size, sil=False, label=None):
    cls = 'icon sil' if sil else 'icon'
    return (f'<svg class="{cls}" width="{size}" height="{size}" viewBox="0 0 {int(opts['vb'])} {int(opts['vb'])}" style="{vars_for(slots)}">'
            f'<rect class="plate" width="{int(opts['vb'])}" height="{int(opts['vb'])}" rx="{int(opts['vb'])*10/72}"/><use href="#s-{shape}" width="{int(opts['vb'])}" height="{int(opts['vb'])}"/></svg>')

NEUTRAL = {'a': 'neutral', 'b': 'neutral2', 'c': 'neutral3'}
if 'neutral' not in MAT:
    MAT['neutral'] = ['#8f8a82', '#6a655e', '#b5b0a6']
    MAT['neutral2'] = ['#a8a196', '#7d766a', '#cbc5b8']
    MAT['neutral3'] = ['#767068', '#55504a', '#9a948a']

dark = opts['theme'] == 'dark'
page_bg = '#1f1b17' if dark else '#f7f3ea'
page_fg = '#e8e0d0' if dark else '#2b2420'
css = f'''
body{{background:{page_bg};color:{page_fg};font:13px/1.35 -apple-system,Segoe UI,Helvetica,sans-serif;margin:16px}}
h2{{font-size:14px;margin:18px 0 6px}}
.icon{{--ink:{INK};display:block;flex:none}}
.icon .plate{{fill:{PLATE};stroke:{opts.get('plate_line','none')};stroke-width:.6}}
.a{{fill:var(--a)}}.a-shade{{fill:var(--a-shade)}}.a-light{{fill:var(--a-light)}}
.b{{fill:var(--b)}}.b-shade{{fill:var(--b-shade)}}.b-light{{fill:var(--b-light)}}
.c{{fill:var(--c)}}.c-shade{{fill:var(--c-shade)}}.c-light{{fill:var(--c-light)}}
.a,.b,.c{{stroke:var(--ink);stroke-width:{(float(opts['ink'])*int(opts['vb'])/72)*2};stroke-linejoin:miter;stroke-miterlimit:3;paint-order:stroke}}
.in{{stroke:none}}
.k{{fill:var(--ink)}}
.la,.lb,.lc{{fill:none;stroke-width:{float(opts['hair'])*int(opts['vb'])/24};stroke-linecap:round}}
.la{{stroke:var(--a-light)}}.lb{{stroke:var(--b-light)}}.lc{{stroke:var(--c-light)}}
.h{{fill:none;stroke:var(--ink);stroke-width:{float(opts['hair'])*int(opts['vb'])/24};stroke-opacity:.8}}
.ink{{fill:none;stroke:var(--ink);stroke-width:{float(opts['detail'])*int(opts['vb'])/24};stroke-linejoin:miter;stroke-linecap:butt}}
.sil .a,.sil .b,.sil .c,.sil .a-shade,.sil .b-shade,.sil .c-shade,.sil .a-light,.sil .b-light,.sil .c-light{{fill:#000;stroke:#000}}
.sil .in{{stroke:#000}}
.sil .k{{fill:#000}}
.sil .la,.sil .lb,.sil .lc{{stroke:#000}}
.sil .h{{stroke:#000}}
.sil .ink{{stroke:#000}}
.sil .plate{{fill:#fff}}
.row{{display:flex;flex-wrap:wrap;gap:10px 14px;align-items:flex-end}}
.cell{{display:flex;flex-direction:column;gap:3px;font-size:11px;opacity:.95}}
.strip{{display:flex;gap:6px;align-items:flex-end}}
.name{{font-size:10px;max-width:140px;overflow:hidden;white-space:nowrap}}
.grp{{display:grid;grid-template-columns:repeat({opts['cols']},auto);gap:8px 12px;justify-content:start}}
'''
sizes = [int(x) for x in opts['sizes'].split(',')]
body = []
syms = ''.join(f'<symbol id="s-{n}" viewBox="0 0 {int(opts['vb'])} {int(opts['vb'])}">{S[n][0]}</symbol>' for n in S)
if opts['mode'] == 'shapes':
    body.append('<h2>shapes: silhouette 16/24 | neutral %s</h2>' % '/'.join(map(str, sizes)))
    body.append('<div class="grp">')
    for n in use:
        if n not in S: continue
        cell = f'<div class="cell"><div class="strip">'
        cell += icon(n, NEUTRAL, 16, sil=True) + icon(n, NEUTRAL, 24, sil=True)
        for sz in sizes: cell += icon(n, NEUTRAL, sz)
        cell += f'</div><div class="name">{n}  <span style="opacity:.6">{html.escape(S[n][1])}</span></div></div>'
        body.append(cell)
    body.append('</div>')
elif opts['mode'] == 'context':
    recipes = json.load(open(opts['recipes']))
    surf = '#1d2122' if dark else '#fffdf8'; txt = '#e7e3d8' if dark else '#29302c'; rule = '#2d3435' if dark else '#ddd5c3'
    css += f'''
body{{background:{'#151819' if dark else '#f6f2e9'};color:{txt}}}
.ctx{{background:{surf};padding:6px 18px;max-width:760px;font:19px/1.55 "Iowan Old Style","Palatino Linotype",Palatino,Georgia,serif}}
.ctx p{{margin:0;padding:9px 0;border-bottom:1px solid {rule};display:flex;align-items:center;gap:.5em}}
.ctx a{{color:{'#8fb9d3' if dark else '#2f5d78'};text-decoration:underline;text-decoration-color:color-mix(in srgb,currentColor 45%,transparent);text-decoration-thickness:.08em;text-underline-offset:.22em}}
.ctx svg.icon{{width:1.3em;height:1.3em;{'filter:brightness(.88)' if dark else ''}}}
.ctx .mut{{color:{'#98a097' if dark else '#6a7068'}}}
'''
    szs = opts.get('rs', '')
    body.append('<div class="ctx">')
    for group, rows in recipes.items():
        for r in rows:
            name, shape, slots = r[0], r[1], r[2]
            body.append(f'<p>{icon(shape, slots, 24)}<span><a>{html.escape(name)}</a> <span class="mut">met on the road to Tolbana.</span></span></p>')
    body.append('</div>')
else:
    recipes = json.load(open(opts['recipes']))
    for group, rows in recipes.items():
        body.append(f'<h2>{html.escape(group)}</h2><div class="row">')
        for r in rows:
            name, shape, slots = r[0], r[1], r[2]
            szs = [int(x) for x in opts.get('rs', '48').split(',')]
            cell = '<div class="cell"><div class="strip">' + ''.join(icon(shape, slots, s) for s in szs) + f'</div><div class="name">{html.escape(name)}</div></div>'
            body.append(cell)
        body.append('</div>')
doc = f'<!doctype html><meta charset="utf-8"><style>{css}</style><svg width="0" height="0" style="position:absolute">{syms}</svg>' + ''.join(body)
open(out, 'w').write(doc)
