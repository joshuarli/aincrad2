# Icon authoring tools

Design-time tools for `content/icons/` (see `docs/ICONS.md`). Nothing here runs in the
simulation; the committed artefacts are the SVG shapes and `palette.kdl`. The scripts are
how the shapes were drawn, so a shape can be redrawn or retuned instead of edited by hand.

```
./build.sh                       regenerate palette.kdl and every shape
python3 sheet.py out.html ...    contact sheet (see below); render with `node shot.js out.html out.png 1100 light`
python3 bounds.py                every shape must keep the margin
```

* `author.py`, `sp.py`: writing a shape (`raw`), splines, polygons, hatching, stitching, ribbons.
  Shapes are authored in a 24-unit design grid and written on a 240-unit grid (`SCALE`).
* `engrave.py`, `engrave2.py`: form-driven engraving. A height field of ellipsoids gives the
  light; strokes follow the form (`streamlines`, `furstrokes`).
* one script per family: `weapons3`, `worn`, `waters`, `c_*` (creatures), `f_*` (larder, table,
  kit, household), `d_eight*` (the style-setting eight), `wolf_head` (the engraved portrait).
* `materials.py`, `mkpalette.py`: the materials, three tones each, derived from a base colour.
* `sheet.py`: `--mode recipes --recipes file.json` renders recipes; `--mode context` mocks the
  report's own line of text in either theme (`--theme dark`).
