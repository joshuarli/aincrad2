#!/usr/bin/env python3
"""Screenshots a fixed set of surfaces of a rendered history page with headless Chrome.

    scripts/visual/capture.py HISTORY_HTML OUT_DIR

Writes OUT_DIR/<surface>.png and OUT_DIR/manifest.json. Tabs are captured full height;
sheets (the dialogs a name opens) at the viewport. Sheets are chosen by kind: the one with
the most markup, which shows the page at its busiest, and the median one, which shows it
as a reader usually meets it. The same run and the same page always choose the same keys.
"""
import json, os, re, subprocess, sys
from pathlib import Path

CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
WIDTH = 1440
# A sheet opens as a dialog that scrolls inside the window. The capture copy of the page lays
# the open sheet out as an ordinary block so its whole length is on the screen, and records
# the page's height so each shot is cut to its content.
CAPTURE_STYLE = """<style>
html[data-modal] { overflow: visible !important; }
body > :not(#modals):not(script):not(style) { display: none !important; }
.modal-layer[hidden] { display: none !important; }
.modal-layer:not([hidden]) { position: static !important; display: block !important; background: none !important; padding: 16px 0 !important; }
.modal { height: auto !important; max-height: none !important; margin: 0 auto !important; translate: none !important; animation: none !important; }
.modal-body { overflow: visible !important; }
</style>"""
MEASURE = """<script>addEventListener('load', () => setTimeout(() => {
  document.documentElement.dataset.captureHeight = Math.ceil(document.documentElement.scrollHeight);
}, 1500));</script>"""
# Kinds a reader opens most, in the order they are shown.
KINDS = ["player", "battle", "group", "work", "why", "expedition", "location", "monster", "boss", "gear", "item", "record", "fact", "glossary", "directory"]

def sheets(html):
    chosen = []
    by_kind = {}
    for match in re.finditer(r'<template data-sheet="([^"]+)"([^>]*)>(.*?)</template>', html, re.S):
        key, attrs, body = match.groups()
        kind = re.search(r'data-kind="([^"]*)"', attrs)
        title = re.search(r'data-title="([^"]*)"', attrs)
        by_kind.setdefault(kind.group(1) if kind else "-", []).append((len(body), key, title.group(1) if title else key))
    for kind in KINDS:
        rows = sorted(by_kind.get(kind, []))
        if not rows:
            continue
        busiest, median = rows[-1], rows[len(rows) // 2]
        chosen.append((f"sheet-{kind}-busiest", kind, busiest))
        if median[1] != busiest[1]:
            chosen.append((f"sheet-{kind}-typical", kind, median))
    return chosen

def measure(url):
    out = subprocess.run([CHROME, "--headless=new", "--disable-gpu", f"--window-size={WIDTH},1000", "--virtual-time-budget=8000", "--dump-dom", url],
                         check=True, capture_output=True, text=True).stdout
    return int(re.search(r'data-capture-height="(\d+)"', out).group(1))

def shoot(url, path, height):
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={WIDTH},{height}",
                    "--virtual-time-budget=8000", f"--screenshot={path}", url],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

def main():
    page, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    html = page.read_text(encoding="utf8")
    tabs = sorted(set(re.findall(r'data-floor="((?:world|floor-\d+))"', html)))
    # Tabs are shot from the page as it is; sheets from the capture copy beside it.
    capture = page.with_name(page.stem + ".capture.html")
    end = html.rindex("</body>")
    capture.write_text(html[:end] + CAPTURE_STYLE + MEASURE + html[end:], encoding="utf8")
    # Tabs need only their height measured; the shot itself is of the page as it is.
    probe = page.with_name(page.stem + ".probe.html")
    probe.write_text(html[:end] + MEASURE + html[end:], encoding="utf8")
    base, sheet_base, probe_base = page.as_uri(), capture.as_uri(), probe.as_uri()
    manifest = []
    for tab in tabs:
        name = f"tab-{tab}"
        shoot(f"{base}#{tab}", out / f"{name}.png", measure(f"{probe_base}#{tab}"))
        manifest.append({"name": name, "kind": "tab", "title": tab, "address": f"#{tab}"})
    home = "world" if "world" in tabs else tabs[0]
    only = set(filter(None, os.environ.get("ONLY", "").split(",")))
    for name, kind, (size, key, title) in sheets(html):
        if only and name not in only:
            continue
        url = f"{sheet_base}#{home}/{key}"
        shoot(url, out / f"{name}.png", measure(url))
        manifest.append({"name": name, "kind": kind, "title": title, "address": f"#{home}/{key}", "markup_bytes": size})
    capture.unlink()
    probe.unlink()
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2))
    print(f"{len(manifest)} surfaces in {out}")

main()
