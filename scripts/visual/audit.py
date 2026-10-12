#!/usr/bin/env python3
"""Counts the distinct visual values a surface of the history page actually uses.

    scripts/visual/audit.py HISTORY_HTML ADDRESS...        (ADDRESS is e.g. '#world' or '#world/p0')

Prints, for each surface, how many distinct font sizes, weights, text colors, backgrounds,
radii, shadows and spacings its visible elements compute to, with the commonest values. A
design system has a short list for each; the counts here are how far the page is from one.
"""
import json, re, subprocess, sys
from pathlib import Path

CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
PROBE = """<script>addEventListener('load', () => setTimeout(() => {
  const tally = {};
  const add = (name, value) => { const t = tally[name] ??= {}; t[value] = (t[value] || 0) + 1; };
  const root = document.querySelector('.modal-layer:not([hidden]) .modal') || document.body;
  const seen = [root, ...root.querySelectorAll('*')];
  for (const el of seen) {
    const box = el.getBoundingClientRect();
    if (box.width === 0 || box.height === 0) continue;
    const s = getComputedStyle(el);
    if (s.visibility === 'hidden') continue;
    const text = Array.from(el.childNodes).some(n => n.nodeType === 3 && n.textContent.trim());
    if (text) {
      add('font-size', s.fontSize); add('font-weight', s.fontWeight); add('color', s.color);
      add('font-family', s.fontFamily.split(',')[0].replace(/"/g, ''));
      add('letter-spacing', s.letterSpacing); add('text-transform', s.textTransform); add('font-style', s.fontStyle);
    }
    if (s.backgroundColor !== 'rgba(0, 0, 0, 0)') add('background', s.backgroundColor);
    if (s.borderRadius !== '0px') add('radius', s.borderRadius);
    if (s.boxShadow !== 'none') add('shadow', s.boxShadow);
    for (const side of ['Top', 'Right', 'Bottom', 'Left']) {
      if (parseFloat(s['border' + side + 'Width']) > 0) add('border', s['border' + side + 'Width'] + ' ' + s['border' + side + 'Style'] + ' ' + s['border' + side + 'Color']);
      for (const p of ['padding', 'margin']) { const v = parseFloat(s[p + side]); if (v > 0) add('space', Math.round(v * 2) / 2 + 'px'); }
    }
    for (const p of ['rowGap', 'columnGap']) { const v = parseFloat(s[p]); if (v > 0) add('space', Math.round(v * 2) / 2 + 'px'); }
  }
  document.documentElement.dataset.audit = JSON.stringify({ elements: seen.length, tally });
}, 1500));</script>"""

def main():
    page = Path(sys.argv[1]).resolve()
    html = page.read_text(encoding="utf8")
    end = html.rindex("</body>")
    probe = page.with_name(page.stem + ".audit.html")
    probe.write_text(html[:end] + PROBE + html[end:], encoding="utf8")
    try:
        results = {}
        for address in sys.argv[2:]:
            out = subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--window-size=1440,1000", "--virtual-time-budget=8000", "--dump-dom", f"{probe.as_uri()}{address}"],
                                 check=True, capture_output=True, text=True).stdout
            raw = re.search(r"data-audit='?\"?(.*?)\"?'? ?(?:data-|>)", out, re.S)
            blob = re.search(r' data-audit="([^"]*)"', out)
            data = json.loads(blob.group(1).replace("&quot;", '"').replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">"))
            results[address] = data
            print(f"\n== {address}: {data['elements']} elements")
            for name, values in data["tally"].items():
                top = sorted(values.items(), key=lambda kv: -kv[1])[:6]
                print(f"  {name:15} {len(values):3} distinct  " + "; ".join(f"{k} x{v}" for k, v in top))
        return results
    finally:
        probe.unlink()

main()
