---
name: design-review
description: "Revise the look of the generated history page by reviewing images: capture the current surfaces, mock a before-to-after per surface against the design system, and review it as a PDF before any real CSS or template changes. Use when the owner wants to redesign, declutter or restyle the history page or any of its tabs and sheets. Skip changes to report data or logic."
---

# Design review

The history page (`worldlab history`, written by `make run`) is judged by looking at it. Change nothing
in `crates/worldlab/src/report/` (CSS, templates, Rust) until the owner has approved images of the
result. The loop is: capture, diagnose, mock, review, revise, then build for real.

The contract is `docs/DESIGN-SYSTEM.md`; the shipped stylesheet is the report's partials in
`crates/worldlab/src/report/style/` (tokens in `tokens.css`). Mocks link `experiments/visual/design.css`
and may use only the tokens it defines; a need they do not meet changes the doc and the tokens first.
`experiments/visual/after/` holds the last approved mocks, with a `.notes.md` beside each (what was
cut, merged, restored, and which colors carry which meaning). Everything below runs through
`scripts/visual/vis` (its docstring is the usage; Chrome and `odiff` are the only tools it needs).

## The loop

1. **Reference run.** `scripts/visual/vis refs --verify` checks the 30-day and 90-day reference runs under
   `runs/ref/` (seed 1, 100 people, 5 floors; `--regenerate` makes them again). The 90-day run has deaths,
   cleared floors and boss kills, so the dead and the late game are reviewed; iterate on the 30-day one.
2. **Capture the before.** `vis shots --run 30d` renders the run's page with the report files on disk and
   writes `<surface>.png` and `manifest.json` under `.work/vis/shots/<run>/`: every pinned surface (the
   tabs, and the busiest and a typical sheet of each kind, listed in `experiments/visual/spec.json`) cut
   to content height at 1440 px. `vis shots --baseline` does the same with the pristine binary into the
   shared before shots; `--only name,name` limits the surfaces. A sheet is opened by its address
   (`#world/KEY`) on a copy of the page that lays the open dialog out as an ordinary block; the page is
   not modified.
3. **Measure the clutter.** `vis gates --run 30d --conformance` lists, per surface, every computed style
   outside the tokens: font sizes beyond the four, spacing off the scale, stray radii and border colors,
   sans-serif, disclosure widgets. The counts show how far a surface is from the system.
4. **Mock the after.** One static HTML file per surface in `experiments/visual/after/` (link
   `../design.css`, no scripts, real names and numbers from the run, never invented) and a
   `<name>.notes.md`; `vis mocks` shoots every mock with the capture code the real surfaces use and
   compares it with the committed PNG. Give each designer lane distinct file ownership (tabs; people
   sheets; world sheets) so they can run in parallel, and brief them with the doc, the tokens, the
   before PNGs (cropped slices of tall ones) and the run page, which holds every sheet as
   `<template data-sheet="KEY">`. A lane writes what it proposes for the tokens rather than edits them;
   the integrator merges proposals.
5. **Review as one PDF.** `vis pdf --run 30d` writes a single file, `runs/visual/review.pdf`, and nothing
   else: every page is one surface with **Before** (the page as it renders now) on the left and **After**
   (the proposed mock) on the right, the mock's notes beneath, and a capture taller than a page continues on
   the next page. Never hand the owner a second PDF, or a page that shows both a built page and a mock
   beside the before; a proposal is read as before to after. Every surface is numbered in its page
   heading ("3. sheet-battle-busiest"; a continuation page keeps the number) so the owner can answer with
   numbers: accepted, rejected, or changes. `vis pdf --proposals next` reviews proposals drawn in `experiments/visual/next/` (Before is the accepted mock
   of the same name, else the page now; capture a page now for a surface with no accepted mock with
   `vis shots --only - --extra NAME=KEY`). The owner reacts to the PDF; their reactions
   become the next round's brief, and durable ones go into the doc.
6. **Harvest bugs.** Mocks built from real data expose report bugs (a figure that disagrees with
   another, a name that does not draw). Collect each lane's inconsistencies list and send the real
   ones to a bug-fixing lane with a failing test first; these are separate from the redesign. The
   `bug-hunt` skill (`vis lint`) sweeps every stored sheet for the same classes without a browser.
7. **Build for real** only after approval, surface by surface, from the approved mock and notes. Keep
   the report's own rules (no disclosure widgets except a fight move's calculation; desktop only;
   no external assets), render with `worldlab history RUN --assets crates/worldlab/src/report
   --telling content` (no rebuild; `vis page` does this), and judge with `vis gates --spec` (height,
   label parity: the mock's section headings, fact labels, tags and non-entity links must be present
   in the same kinds of element of the real surface, 85% or more; numbers and names, which are
   waived while the mocks are drawn from another world (`mocks_world` in spec.json); and the pixel
   budget per surface; `vis ratchet` lowers a budget that improved; `label_words_waived` and
   `waivers` excuse a word or a gate with a written reason),
   `vis gates --conformance` and `vis gates --contract`. Then look at the capture beside the mock.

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
