#!/usr/bin/env python3
"""Builds a before -> after review PDF from captured surfaces and their design notes.

    scripts/visual/review-pdf.py BEFORE_DIR AFTER_DIR OUT.pdf

A page for each surface that has a PNG in both directories: the before (cut to its first
screens when it is taller, with its full height named), the after, and the after's notes
(AFTER_DIR/<surface>.notes.md) beneath. Surfaces are ordered as in BEFORE_DIR/manifest.json.
"""
import html, json, subprocess, sys
from pathlib import Path

CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
BEFORE_CAP = 1250  # px of the before shown; the page says how tall the whole was

def size(path):
    import struct
    with open(path, "rb") as f:
        head = f.read(32)
    return struct.unpack(">II", head[16:24])

def notes_html(path):
    if not path.exists():
        return ""
    out, in_list = [], False
    for line in path.read_text(encoding="utf8").splitlines():
        text = html.escape(line.strip().replace("**", "").replace("`", ""))
        if line.startswith(("- ", "* ")):
            if not in_list:
                out.append("<ul>"); in_list = True
            out.append(f"<li>{text[2:]}</li>")
            continue
        if in_list:
            out.append("</ul>"); in_list = False
        if not text:
            continue
        if line.startswith("#"):
            out.append(f"<h3>{text.lstrip('# ')}</h3>")
        else:
            out.append(f"<p>{text}</p>")
    if in_list:
        out.append("</ul>")
    return "\n".join(out)

def main():
    before, after, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    manifest = json.loads((before / "manifest.json").read_text())
    pages = []
    for surface in manifest:
        name = surface["name"]
        b, a = before / f"{name}.png", after / f"{name}.png"
        if not (b.exists() and a.exists()):
            continue
        bw, bh = size(b); aw, ah = size(a)
        shown = min(bh, BEFORE_CAP)
        note = f"first {shown} px of {bh}" if bh > BEFORE_CAP else f"{bh} px"
        pages.append(f"""<section class="pair">
<h2>{html.escape(name)} <span>{html.escape(surface['title'])}</span></h2>
<div class="shots">
<figure><figcaption>Before · {note}</figcaption><div class="frame" style="height:{round(shown * 840 / bw)}px"><img src="{b.resolve().as_uri()}" style="width:840px"></div></figure>
<figure><figcaption>After · {ah} px</figcaption><div class="frame" style="height:{round(min(ah, BEFORE_CAP) * 840 / aw)}px"><img src="{a.resolve().as_uri()}" style="width:840px"></div></figure>
</div>
<div class="notes">{notes_html(after / f'{name}.notes.md')}</div></section>""")
    doc = f"""<!doctype html><meta charset="utf-8"><style>
@page {{ size: 1800px 1500px; margin: 0 }}
body {{ margin: 0; font: 15px/1.5 -apple-system, "Helvetica Neue", sans-serif; color: #222 }}
.pair {{ width: 1800px; height: 1500px; box-sizing: border-box; padding: 32px 40px; page-break-after: always; overflow: hidden }}
h2 {{ margin: 0 0 16px; font-size: 20px }} h2 span {{ color: #777; font-weight: 400; margin-left: 12px }}
.shots {{ display: flex; gap: 40px }} figure {{ margin: 0 }} figcaption {{ font-size: 13px; color: #777; margin-bottom: 6px }}
.frame {{ overflow: hidden; border: 1px solid #ccc }} .frame img {{ display: block }}
.notes {{ margin-top: 16px; columns: 2; column-gap: 40px; font-size: 13px }} .notes h3 {{ margin: 8px 0 2px; font-size: 13px }} .notes p, .notes ul {{ margin: 2px 0 }}
</style><body>{''.join(pages)}</body>"""
    tmp = out.with_suffix(".html")
    tmp.write_text(doc, encoding="utf8")
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--no-pdf-header-footer", f"--print-to-pdf={out.resolve()}", tmp.resolve().as_uri()],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    tmp.unlink()
    print(f"{len(pages)} pages -> {out}")

main()
