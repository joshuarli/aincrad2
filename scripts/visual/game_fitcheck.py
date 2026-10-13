#!/usr/bin/env python3
"""The game's fit check, at every window size we support: nothing scrolls, nothing is cut, and the words are the same at every size.

Runs game/test-fit.html in headless Chrome at 1280x720, 1440x900 and 1920x1080 (the inner window; headless adds 87 px of its own chrome to the height), then
  1. lists every FAIL the page reports (a scrollbar, an overflowing region, clipped content, a word cut off, an ellipsis or a line clamp), by route and lane;
  2. diffs the CONTENT DIGESTS: for each route and state the visible words (the stage, the side panels, the strip, an open sheet, card or tutorial card; paged and
     folded content counts) must be the same at the three sizes, and any word missing at one size is listed;
  3. greps the source (game/*.css, game/app/*.js, game/app/views/*.js) for text-overflow, line-clamp, display:none or visibility:hidden inside a height or width
     @media rule, a CSS transition on a layout property, and for strings cut by code (a trailing ellipsis character or '...' after a slice).
The rule (the owner's): the no-scroll rule is met by design, never by cutting content. Exit status 1 if anything is found.   Usage: game_fitcheck.py [--quiet] [chrome path]
(stdlib only)."""
import html
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "game"
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
SIZES = [(1280, 720), (1440, 900), (1920, 1080)]
CHROME_UI = 87  # headless Chrome's own window chrome, in px of height

LANE_OF_ROUTE = {}
for lane, routes in {"self": "you pack shop policy make home", "people": "people messages tavern knowledge mind propose", "world": "map explore realm away waiting end", "battle": "fight"}.items():
    for r in routes.split():
        LANE_OF_ROUTE[r] = lane
LANE_OF_FILE = {"app-self.css": "self", "self.js": "self", "data-self.js": "self", "app-people.css": "people", "people.js": "people", "data-people.js": "people",
                "app-world.css": "world", "world.js": "world", "data-world.js": "world", "app-battle.css": "battle", "fight.js": "battle", "data-battle.js": "battle"}


def lane_of_name(name):
    first = re.split(r"[ ?/(@]", name.strip())[0]
    return LANE_OF_ROUTE.get(first, "core")


def run(size):
    w, h = size
    cmd = [CHROME, "--headless=new", "--disable-gpu", f"--window-size={w},{h + CHROME_UI}", "--virtual-time-budget=150000", "--dump-dom", f"file://{GAME}/test-fit.html"]
    out = subprocess.run(cmd, capture_output=True, text=True, timeout=600).stdout
    m = re.search(r'<pre id="out"[^>]*>(.*?)</pre>', out, re.S)
    if not m:
        return None
    return html.unescape(re.sub(r"<[^>]+>", "", m.group(1)))


def words(text):
    return Counter(re.findall(r"[^\s|]+", text))


def source_offenders():
    found = []
    files = [p for p in sorted(GAME.glob("*.css"))] + [p for p in sorted((GAME / "app").glob("*.js")) if not p.name.startswith(("smoke", "data", "tutorial_"))] + sorted((GAME / "app/views").glob("*.js"))
    for p in files:
        if p.name.startswith("smoke") or p.name.startswith("data"):
            continue
        text = p.read_text(encoding="utf8")
        lane = LANE_OF_FILE.get(p.name, "core")
        for i, line in enumerate(text.split("\n"), 1):
            if re.search(r"text-overflow\s*:\s*ellipsis|-webkit-line-clamp\s*:\s*\d", line) and not line.strip().startswith(("//", "*", "/*")):
                found.append((lane, f"{p.name}:{i}", "ellipsis or line clamp: " + line.strip()[:110]))
            if p.suffix == ".js" and re.search(r"\.slice\(0,\s*\d+\)\s*\}?\s*(…|\.\.\.)|`\$\{[^}]*\.slice\(0,\s*\d+\)\}…`|'…'|\"…\"", line) and not line.strip().startswith(("//", "*")):
                found.append((lane, f"{p.name}:{i}", "a string cut by code: " + line.strip()[:110]))
        if p.suffix == ".css":
            for i, line in enumerate(text.split("\n"), 1):
                if re.search(r"transition\s*:[^;]*\b(all|width|height|min-|max-|margin|padding|gap|grid-template|flex-basis|font-size|top|left|right|bottom|inset)\b", line) and not line.strip().startswith(("/*", "*")):
                    found.append((lane, f"{p.name}:{i}", "a transition on a layout property: " + line.strip()[:110]))
            for m in re.finditer(r"@media[^{]*\((?:max|min)-(?:height|width)[^{]*\{", text):
                i, depth, j = m.end(), 1, m.end()
                while j < len(text) and depth:
                    depth += {"{": 1, "}": -1}.get(text[j], 0)
                    j += 1
                for r in re.finditer(r"([^{}]+)\{[^{}]*(display\s*:\s*none|visibility\s*:\s*hidden)[^{}]*\}", text[i:j]):
                    line = text[:i].count("\n") + 1
                    found.append((lane, f"{p.name}:{line}", f"hidden at a size: {m.group(0).strip()[:34]} {r.group(1).strip()[:70]} {{ {r.group(2)} }}"))
    return found


def main():
    quiet = "--quiet" in sys.argv
    fails, digests, summaries = {}, {}, {}
    for size in SIZES:
        label = f"{size[0]}x{size[1]}"
        text = run(size)
        if text is None:
            print(f"{label}: the test page printed nothing (did it throw?)")
            return 1
        for line in text.split("\n"):
            if line.startswith("FAIL "):
                fails.setdefault(label, []).append(line[5:])
            elif line.startswith("DIGEST "):
                name, _, body = line[7:].partition("\t")
                digests.setdefault(name, {})[label] = body
            elif "FIT SMOKE" in line:
                summaries[label] = line.strip()
    bad = 0
    print("== the page's own failures (scrollbars, overflow, clipped content, cut words, ellipsis, line clamp)")
    by = {}
    for label, items in fails.items():
        for it in items:
            m = re.match(r"(.*?) @\d+x\d+ fits (.*)$", it)
            name, detail = (m.group(1), m.group(2)) if m else (it.split(" [")[0], it)
            by.setdefault((lane_of_name(name), name), {})[label] = detail
    for (lane, name), per in sorted(by.items()):
        bad += 1
        print(f"[{lane}] {name}: " + "; ".join(f"{k}: {v[:260]}" for k, v in sorted(per.items())))
    print("== content parity: the words must be the same at 1280x720, 1440x900 and 1920x1080")
    for name, per in sorted(digests.items()):
        if len(per) < len(SIZES):
            continue
        ws = {k: words(v) for k, v in per.items()}
        union = set().union(*[set(w) for w in ws.values()])
        # A modal of everything repeats its column headers once per column and the column count depends on the size, so only the presence of a word counts there.
        modal = " / " in name
        need = (lambda x, w: 1 if x[w] else 0) if modal else (lambda x, w: x[w])
        missing = {k: sorted(w for w in union if need(ws[k], w) < max(need(x, w) for x in ws.values())) for k in ws}
        if any(missing.values()):
            bad += 1
            print(f"[{lane_of_name(name)}] {name}: " + "; ".join(f"missing at {k}: {' '.join(v[:14])}{' ...' if len(v) > 14 else ''}" for k, v in sorted(missing.items()) if v))
    print("== source: ellipsis, line clamp, content hidden at a size, strings cut by code")
    for lane, where, what in source_offenders():
        bad += 1
        print(f"[{lane}] {where}: {what}")
    for label, line in sorted(summaries.items()):
        print(label, line)
    print(f"{bad} offender(s)" if bad else "clean")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
