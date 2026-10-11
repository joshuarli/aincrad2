#!/usr/bin/env python3
"""Refreshes content/icons from an icon atlas checkout.

usage: scripts/refresh-icons.py ATLAS_DIR [CONTENT_ICONS_DIR]

Converts the PNG cutout of every manifest row whose qc column is true to
`<slug>.webp` with cwebp (quality 85, alpha kept, all metadata dropped), checks that
the pixel size is unchanged, and removes pictures whose row is no longer
qc-approved. Rows that are not approved are skipped, whatever files exist for
them. When a name appears on several approved rows, the row with the lowest
number wins. The manifest's other columns are not kept. Needs `cwebp` on the path.
"""
import csv, os, struct, subprocess, sys


def png_size(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        sys.exit("not a PNG")
    return struct.unpack(">II", data[16:24])


def webp_size(data):
    if data[:4] != b"RIFF" or data[8:12] != b"WEBP":
        sys.exit("not a WebP")
    kind = data[12:16]
    if kind == b"VP8X":
        return int.from_bytes(data[24:27], "little") + 1, int.from_bytes(data[27:30], "little") + 1
    if kind == b"VP8L":
        bits = int.from_bytes(data[21:25], "little")
        return (bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1
    if kind == b"VP8 ":
        width, height = struct.unpack("<HH", data[26:30])
        return width & 0x3FFF, height & 0x3FFF
    sys.exit(f"unknown WebP chunk {kind!r}")


atlas = sys.argv[1]
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "content", "icons")
chosen = {}
with open(os.path.join(atlas, "manifest.csv"), newline="", encoding="utf-8") as manifest:
    for row in csv.DictReader(manifest):
        if row["qc"] != "true":
            continue
        slug = row["slug"]
        if not slug or any(not (c.isascii() and (c.islower() or c.isdigit() or c == "-")) for c in slug):
            sys.exit(f"row {row['number']}: slug {slug!r} is not lowercase alphanumeric words joined by hyphens")
        if slug not in chosen or row["number"] < chosen[slug]["number"]:
            chosen[slug] = row
os.makedirs(out, exist_ok=True)
for name in os.listdir(out):
    if name.endswith((".webp", ".png")) and name.rsplit(".", 1)[0] not in chosen:
        os.remove(os.path.join(out, name))
before = after = 0
for slug, row in sorted(chosen.items()):
    source = os.path.join(atlas, row["image"])
    if not os.path.isfile(source):
        sys.exit(f"row {row['number']}: {source} is missing")
    target = os.path.join(out, slug + ".webp")
    subprocess.run(["cwebp", "-quiet", "-q", "85", "-alpha_q", "85", "-metadata", "none", source, "-o", target], check=True)
    with open(source, "rb") as file:
        original = file.read()
    with open(target, "rb") as file:
        converted = file.read()
    if png_size(original) != webp_size(converted):
        sys.exit(f"row {row['number']}: {slug} changed size in conversion")
    before += len(original)
    after += len(converted)
print(f"{len(chosen)} icons in {out}: {before} bytes of PNG became {after} bytes of WebP")
