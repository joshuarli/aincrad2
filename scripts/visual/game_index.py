#!/usr/bin/env python3
"""Writes game/screens.html (every static mock as a card: picture, title, what it decides, its bet, grouped by lane) and
game/mocks.html (a frame around the static mocks with a picker and back/next). game/index.html is the playable prototype
(game/app/) and is never written here. Run `python3 scripts/visual/game_index.py` after adding or re-shooting mocks; stdlib only."""
import html
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "game"
GROUPS = [
    (0, 9, "The place and the core loop"),
    (10, 19, "Fights and endings"),
    (20, 29, "You and your goods"),
    (30, 39, "People and mind"),
    (40, 49, "The frame and the realm"),
]


def field(text, label):
    m = re.search(r"^\*\*%s\.?\*\*\.?\s*(.+)$" % re.escape(label), text, re.M)
    return re.sub(r"[`*]", "", m.group(1)).strip() if m else ""


def card(path):
    notes = path.with_suffix(".notes.md")
    text = notes.read_text(encoding="utf8") if notes.exists() else ""
    head = re.match(r"#\s*(.+)", text)
    title = re.sub(r"^\d+\s*", "", head.group(1)) if head else path.stem[3:].replace("-", " ")
    decides, bet = field(text, "Decides"), field(text, "Bet")
    png = path.with_suffix(".png")
    pic = (f'<a class="shot" href="{path.name}"><img src="{png.name}" alt="{html.escape(path.stem)}"></a>'
           if png.exists() else '<div class="shot none">not shot yet</div>')
    links = f'<a href="{path.name}">mock</a>' + (f' · <a href="{png.name}">png</a>' if png.exists() else "") + \
            (f' · <a href="{notes.name}">notes</a>' if notes.exists() else "")
    return (f'<article class="card">{pic}<h3>{html.escape(path.stem[:2])} {html.escape(title)}</h3>'
            f'<p class="decides">{html.escape(decides)}</p>'
            f'{f"<p class=bet>{html.escape(bet)}</p>" if bet else ""}<p class="links">{links}</p></article>')


def shell(mocks):
    """The prototype: the screens in a frame under a thin bar. Each screen tells the frame where it is with a
    postMessage (a file:// page cannot read another's address), so the picker follows the clicks."""
    options = []
    for lo, hi, name in GROUPS:
        group = [p for p in mocks if lo <= int(p.name[:2]) <= hi]
        if group:
            items = "".join(f'<option value="{p.name}">{html.escape(p.stem)}</option>' for p in group)
            options.append(f'<optgroup label="{html.escape(name)}">{items}</optgroup>')
    names = ",".join(f'"{p.name}"' for p in mocks)
    start = "01-here.html" if (GAME / "01-here.html").exists() else mocks[0].name
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Aincrad: static mocks</title>
<link rel="stylesheet" href="design.css">
<style>
html, body {{ height: 100%; }} body {{ padding: 0; display: flex; flex-direction: column; background: var(--ground); }}
.bar {{ display: flex; align-items: center; gap: var(--s3); padding: var(--s2) var(--s3); border-bottom: 1px solid var(--rule); background: var(--surface); font: 400 var(--t-small) / 1 var(--serif); }}
.bar b {{ font: 600 var(--t-body) / 1 var(--serif); }} .bar .sp {{ flex: 1; }}
.bar select, .bar button {{ font: 400 var(--t-small) / 1 var(--serif); color: var(--ink); background: var(--surface); border: 1px solid var(--rule); border-radius: 4px; padding: var(--s1) var(--s2); }}
.bar button {{ cursor: pointer; }} .bar a {{ color: var(--muted); }}
iframe {{ flex: 1; width: 100%; border: 0; }}
</style></head><body>
<div class="bar"><b>Aincrad</b><span class="muted">the static mocks: nothing here is live</span><a href="index.html">play the prototype</a><span class="sp"></span>
<button id="prev" title="previous screen (left arrow)">&larr;</button>
<select id="pick">{"".join(options)}</select>
<button id="next" title="next screen (right arrow)">&rarr;</button>
<a href="screens.html">all screens</a></div>
<iframe id="f" src="{start}" title="screen"></iframe>
<script>
const names = [{names}], f = document.getElementById('f'), pick = document.getElementById('pick');
function show(n) {{ if (names.includes(n)) {{ pick.value = n; history.replaceState(null, '', '#' + n.replace('.html', '')); }} }}
function go(n) {{ f.src = n; show(n); }}
pick.onchange = () => go(pick.value);
document.getElementById('prev').onclick = () => go(names[(names.indexOf(pick.value) + names.length - 1) % names.length]);
document.getElementById('next').onclick = () => go(names[(names.indexOf(pick.value) + 1) % names.length]);
addEventListener('message', e => {{ if (e.data && e.data.screen) show(e.data.screen); }});
addEventListener('keydown', e => {{ if (e.key === 'ArrowLeft') document.getElementById('prev').click(); if (e.key === 'ArrowRight') document.getElementById('next').click(); }});
const first = location.hash.slice(1); if (first && names.includes(first + '.html')) go(first + '.html'); else show(f.getAttribute('src'));
</script></body></html>
"""


def main():
    mocks = sorted(p for p in GAME.glob("[0-9][0-9]-*.html"))
    out = []
    for lo, hi, name in GROUPS:
        group = [p for p in mocks if lo <= int(p.name[:2]) <= hi]
        if group:
            out.append(f'<section class="group"><h2>{name}</h2><div class="grid">{"".join(card(p) for p in group)}</div></section>')
    page = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Aincrad: web client mocks</title>
<link rel="stylesheet" href="design.css">
<style>
.wrap {{ max-width: 1280px; margin: 0 auto; }}
.group {{ margin-top: var(--s5); }}
.group > h2 {{ font: 600 var(--t-small) / 1 var(--serif); color: var(--muted); padding-bottom: var(--s2); border-bottom: 1px solid var(--rule); }}
.grid {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: var(--s4); margin-top: var(--s3); }}
.card h3 {{ font: 600 var(--t-body) / 1.3 var(--serif); margin-top: var(--s2); }}
.card p {{ margin-top: var(--s1); font: 400 var(--t-small) / 1.45 var(--serif); color: var(--muted); }}
.card .bet {{ color: var(--ink); }}
.shot {{ display: block; max-height: 260px; overflow: hidden; border: 1px solid var(--rule); border-radius: 4px; background: var(--surface); }}
.shot img {{ display: block; width: 100%; }}
.shot.none {{ height: 120px; display: flex; align-items: center; justify-content: center; color: var(--muted); font: 400 var(--t-small) / 1 var(--serif); }}
</style></head><body>
<div class="wrap">
<p class="kind">Prototype</p>
<h1 class="display" style="margin-top:var(--s2)">The web client</h1>
<p class="lede">{len(mocks)} screens of the browser client, drawn in the history page's language: the static visual reference for the playable prototype (<a href="index.html">index.html</a>). Each card opens its mock; the notes say what the screen decides, the protocol it maps to and the bet it makes. Browse them in a frame: <a href="mocks.html">mocks.html</a>. See <a href="README.md">README</a>.</p>
{"".join(out)}
</div></body></html>
"""
    (GAME / "screens.html").write_text(page, encoding="utf8")
    (GAME / "mocks.html").write_text(shell(mocks), encoding="utf8")
    print(f"{len(mocks)} mocks -> {GAME / 'screens.html'}, {GAME / 'mocks.html'}")


main()
