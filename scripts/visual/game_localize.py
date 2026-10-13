#!/usr/bin/env python3
"""Makes the static mocks in game/ stand on their own: every mock links game/design.css and game/icons/ instead of reaching out
of the folder, and tells the mock frame (mocks.html) which screen it is. Then reports anything in game/ (mocks and the playable
prototype under app/) that reaches outside the folder or the network. Idempotent; run before game_index.py (stdlib only)."""
import re
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "game"
TELL = "<script>parent !== window && parent.postMessage({ screen: location.pathname.split('/').pop() }, '*')</script>"


def main():
    (GAME / "icons").mkdir(exist_ok=True)
    if (ROOT / "experiments/visual/design.css").exists() and not (GAME / "design.css").exists():
        shutil.copy(ROOT / "experiments/visual/design.css", GAME / "design.css")
    copied = 0
    for path in sorted(GAME.glob("*.html")) + sorted(GAME.glob("*.css")):
        text = original = path.read_text(encoding="utf8")
        text = text.replace("../experiments/visual/design.css", "design.css")
        for icon in set(re.findall(r"\.\./content/icons/([^\"')\s]+)", text)):
            src = ROOT / "content/icons" / icon
            if src.exists():
                shutil.copy(src, GAME / "icons" / icon)
                copied += 1
        text = text.replace("../content/icons/", "icons/")
        if path.suffix == ".html" and path.name[:2].isdigit() and "postMessage" not in text:
            text = text.replace("</body>", TELL + "\n</body>", 1)
        if text != original:
            path.write_text(text, encoding="utf8")
    missing = sorted({m for p in GAME.glob("*.html") for m in re.findall(r'src="icons/([^"]+)"', p.read_text(encoding="utf8")) if not (GAME / "icons" / m).exists()})
    # Nothing in the folder, mocks or the playable prototype (html, css, js), may reach outside it or out to the network.
    reach = re.compile(r"https?://|url\(\s*['\"]?/|\bfetch\(|\bimport\s*\(|\bXMLHttpRequest\b")
    up = re.compile(r"[\"'(]((?:\.\./)+[^\"')\s]*)")

    def leaves(p, text):
        # a relative path that climbs out of game/ (a mock under review/a may climb to game/ itself)
        return any(not (p.parent / ref).resolve().is_relative_to(GAME.resolve()) for ref in up.findall(text))
    outside = sorted({str(p.relative_to(GAME)) for ext in ("*.html", "*.css", "*.js") for p in GAME.rglob(ext)
                      if reach.search(p.read_text(encoding="utf8")) or leaves(p, p.read_text(encoding="utf8"))})
    print(f"icons copied: {copied}; missing: {missing}; still reaching outside: {outside}")


main()
