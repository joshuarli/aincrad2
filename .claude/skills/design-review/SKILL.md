---
name: design-review
description: "Revise the look of the generated history page by reviewing images: capture the current surfaces, mock a before-to-after per surface against the design system, and review it as a PDF before any real CSS or template changes. Use when the owner wants to redesign, declutter or restyle the history page or any of its tabs and sheets. Skip changes to report data or logic."
---

# Design review

The history page (`worldlab history`, written by `make run`) is judged by looking at it. Change nothing
in `crates/worldlab/src/report/` (CSS, templates, Rust) until the owner has approved images of the
result. The loop is: capture, diagnose, mock, review, revise, then build for real.

The contract is `docs/DESIGN-SYSTEM.md`; its stylesheet is `experiments/visual/design.css`. Mocks may
use only what that stylesheet defines. A need it does not meet changes the doc and the stylesheet first.
`experiments/visual/after/` holds the last approved mocks, with a `.notes.md` beside each (what was
cut, merged, restored, and which colors carry which meaning).

## The loop

1. **Reference run.** `make run PLAYERS=100 FLOORS=5 DAYS=90` (seed 1). It must have deaths, cleared
   floors and boss kills, or the dead and the late game go unreviewed. Note the run directory.
2. **Capture the before.** `scripts/visual/capture.py RUN/history.html runs/visual/before` writes
   `<surface>.png` and `manifest.json`: both tabs full height, and for each sheet kind the busiest and a
   median sheet, cut to content height at 1440 px. Needs Google Chrome (`CHROME=` overrides the path); no
   Playwright. `ONLY=name,name` limits the sheets. Sheets are opened by hash address (`#world/KEY`) on a
   copy of the page that lays the open dialog out as an ordinary block; the original is not modified.
3. **Measure the clutter.** `scripts/visual/audit.py RUN/history.html '#world' '#world/KEY'` counts the
   distinct font sizes, colors, radii, borders and spacings a surface actually uses. A design system
   has short lists; the counts show how far the page is from one.
4. **Mock the after.** One static HTML file per surface in `experiments/visual/after/` (`../design.css`,
   no scripts, real names and numbers from the run, never invented), a PNG from
   `scripts/visual/shoot.py FILE.html OUT.png`, and `<name>.notes.md`. Give each designer lane distinct
   file ownership (tabs; people sheets; world sheets) so they can run in parallel in the working tree,
   and brief them with the doc, the stylesheet, the before PNGs (cropped slices of tall ones) and the
   run page, which holds every sheet as `<template data-sheet="KEY">`. Make a lane write what it
   proposes for `design.css` rather than edit it; the integrator merges proposals.
5. **Review as a PDF.** `scripts/visual/review-pdf.py runs/visual/before experiments/visual/after
   runs/visual/review-N.pdf`: a page per surface with before, after and the notes. The owner reacts to
   the PDF; their reactions become the next round's brief, and durable ones go into the doc.
6. **Harvest bugs.** Mocks built from real data expose report bugs (a figure that disagrees with
   another, a name that does not draw). Collect each lane's inconsistencies list and send the real
   ones to a bug-fixing lane with a failing test first; these are separate from the redesign.
7. **Build for real** only after approval, surface by surface, from the approved mock and notes. Keep
   the report's own rules (no disclosure widgets except a fight move's calculation; desktop only;
   no external assets), render with `worldlab history RUN --assets crates/worldlab/src/report`
   (no rebuild), and re-capture to compare against the approved after.

## What the owner has settled (keep unless they change it)

- Radical cuts of information and layout; fewer words and rows, not fewer pictures.
- Serif everywhere, links included; no sans-serif.
- Rich and two-column for the world's people and battles; lean for engine mechanics.
- Icons and hover tooltips stay; names and tooltips are colored by meaning (rarity, tier dot, kind).
- Gauges are RPG colors; a visual form must fit its data (karma is a scale, not a bar).
- The dead are told by the name itself (muted, hollow dot, dagger); nothing else repeats it.
- Hunt duplication: nothing a bar, chart, tag or name already says is said again.
- Battle sheets keep the full move-by-move log, one move per line, damage colored, one calculation
  open; improve the wording, do not digest it away.

## Gotchas

- A screenshot of a hidden-by-CSS dialog is blank: the capture copy must keep `#modals` visible.
- Inject capture CSS and scripts at the last `</body>` only; the page embeds `</body>` text elsewhere.
- Headless Chrome's viewport is about 87 px shorter than `--window-size`; measure the document
  height in the page and shoot at that height.
- The dagger on a dead name and a tooltip both draw on `::after`; the stylesheet gives the tooltip
  precedence while it is open.
- Worktree isolation for lanes can fail (`git worktree add` by hand works); lanes that only add
  new files under `experiments/visual/after/` need no isolation.
