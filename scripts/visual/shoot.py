#!/usr/bin/env python3
"""Screenshots a static HTML file at 1440 px wide, cut to its content height.

    scripts/visual/shoot.py FILE.html OUT.png
"""
import re, subprocess, sys
from pathlib import Path

CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
MEASURE = "<script>addEventListener('load',()=>{document.documentElement.dataset.h=Math.ceil(document.documentElement.scrollHeight)})</script>"

def main():
    page, out = Path(sys.argv[1]).resolve(), sys.argv[2]
    html = page.read_text(encoding="utf8")
    probe = page.with_name(page.stem + ".probe.html")
    end = html.rindex("</body>")
    probe.write_text(html[:end] + MEASURE + html[end:], encoding="utf8")
    try:
        dom = subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--window-size=1440,1000", "--virtual-time-budget=3000", "--dump-dom", probe.as_uri()],
                             check=True, capture_output=True, text=True).stdout
    finally:
        probe.unlink()
    height = int(re.search(r'data-h="(\d+)"', dom).group(1))
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size=1440,{height}", "--virtual-time-budget=3000", f"--screenshot={out}", page.as_uri()],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(f"{out}: {height}px")

main()
