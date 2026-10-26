# Design system for the history page

**Frozen** by [D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) until 10,000 players over 100 floors are worked out: change it only to keep the
build and its existing tests passing.

The history page is read, not operated. It tells one simulated world to someone who wants to
understand what happened and to whom. This is the contract every surface (a tab's front page,
a destination, a sheet) is drawn from.

The shipped stylesheet joins the partials listed by `STYLE_PARTS` in
[report/assets.rs](../crates/worldlab/src/report/assets.rs) (see [worldlab.md](worldlab.md) §9).
A surface may use only the tokens `tokens.css` defines; a need they do not meet changes this file
and `tokens.css` first. The mocks in `experiments/visual/after` link `experiments/visual/design.css`;
the page is compared to them in a browser (`scripts/visual/vis`).

The page is light and serif, and nothing else: there is no dark scheme and no sans-serif.

## Principles

0. **Cut redundancy, not richness.** The reader can only read so much, so nothing is said twice
   (no subtitle that repeats the title, no caption that repeats the chart). But the world's
   people and what they did are the point of the page: player and battle sheets are rich, in two
   columns, with their icons and tooltips. The lean surfaces are the ones that report the
   engine's mechanics (creature body parts, action tables, tick timings).
1. **One claim per surface.** A surface opens with the one sentence it exists to say, then at
   most four facts that support it. If the claim cannot be stated, the surface is two surfaces
   or none.
2. **Show what happened and who it happened to; cut how the engine computed it.** Mechanics
   (hit chances, integrity, specificity, attribute values, per-part tables, timing ticks) are
   not shown unless they explain an outcome the reader is looking at, and then as a clause in a
   sentence, not a table.
3. **Length is a budget.** A sheet fits one screen (about 900 px at 1440 wide) and a rich one
   (player, battle) at most two. A front page fits two. A list shows five rows and then "and 37
   more", which opens the directory or search. Nothing that overflows is folded away; it is cut
   or it is linked.
4. **Say it once.** A fact appears in the one place that owns it and is linked from
   everywhere else. No surface repeats its own title, lede, chart caption and table.
5. **Links, not dropdowns.** Depth is a link to another sheet. The one disclosure left is a
   fight move's calculation.
6. **Color carries meaning, and only meaning.** Text and rules are ink. Color appears where it
   says something the reader would otherwise have to read: the rarity of an item, the tier of
   a person (their experience against the run's leader, in fifths, measured once as of the end of the run and the same on every surface of every tab; the dead keep the tier of the experience they died with), the kind of a place or boss, the state of a gauge, the outcome of an act. Names
   and their tooltips take those colors; gauges are RPG colors (health green to yellow to red
   as it falls, stamina amber, nerve blue, stress violet, karma green, experience violet). One
   rust accent marks the single most important moment on a surface.
7. **Hunt duplication hard.** What the name already says is not said again: a dead person's name
   is muted with a hollow dot and a dagger (`data-gone`), so no tooltip, tag or fact repeats
   "alive" or "dead" (a dead person's tooltip gives the day they fell). Likewise rarity and kind
   live in the name's color. If a gauge or chart shows it, no sentence states it ("in hale
   health and calm nerve" beside the bars). If a heading restates its list, drop the heading.

## Tokens

All are custom properties on `:root` in `style/tokens.css`.

| Token | Values |
|---|---|
| Type sizes | `--t-display` 28 · `--t-title` 20 · `--t-body` 15 · `--t-small` 12 (px; nothing else) |
| Weights | 400 and 600 |
| Family | `--serif` for everything: prose, names, links, navigation, labels and numbers (tabular figures) |
| Ink | `--ink` text · `--muted` secondary · `--rule` hairlines · `--surface` a sheet's card · `--ground` the page · `--sunken` a gauge's empty track and any other quiet fill |
| Accent | `--accent` (rust), one per surface; `--good` and `--bad` for outcomes; `--col` for money |
| Meaning colors | rarity `--rarity-poor` to `--rarity-legendary`; tier `--tier-0` to `--tier-4`; kind `--c-player`, `--c-place`, `--c-boss`, `--c-battle`, `--c-creature`, `--lore`; gauges `--hp-high`/`-mid`/`-low`, `--stamina`, `--nerve`, `--fatigue`, `--stress`, `--karma`, `--xp` |
| Space | `--s1` 4 · `--s2` 8 · `--s3` 16 · `--s4` 24 · `--s5` 40 (px; nothing else) |
| Radius | `--radius` 4 px; `--radius-pill` 999 px for a tag or a gauge; 50% for a dot |
| Border | 1 px `--rule`; no other widths or colors, except a tooltip card's left edge: `--edge-width` (3 px) in the color of the kind or rarity it is about |
| Shadow | `--shadow`, one, on whatever floats (a dialog); the mocks draw a tooltip's a little tighter and darker (`0 8px 24px` at .2), which the page does not yet |
| Width | prose at most `--measure` (72 ch); every sheet `--modal-width` (880 px); two columns only when each holds a list of equal weight |
| Motion and focus | `--ease`, `--duration-1` (120 ms) and `--duration-2` (260 ms); `--scrim` behind a dialog; `--focus` for the keyboard ring |

`experiments/visual/design.css`, which the mocks link, carries the colors, type sizes and spacing as
custom properties and writes the radius, shadow, measure and dialog width as literals (4 px, 999 px,
`0 8px 32px rgb(31 36 32 / .12)`, 72ch, 880 px); `tokens.css` names them. The values are the same.

`tokens.css` also keeps a block of legacy names (`--text-sm`, `--space-3`, `--font-sans`, `--bg`
and the rest), each an alias of a token above or a value of the older design that has no token.
A rule not yet rebuilt reads them; a new rule never does, and the block shrinks as rules are
rebuilt. `experiments/visual/tokens.json` is the machine-readable form the conformance gate
checks computed styles against.

## Components

Each is a class in `style/components.css` unless noted; the ones with a macro in
`templates/ui.html` are `facts`, `row`, `dated_row`, `more`, `tag`, `figure`, `meter` and `scale`.

- **Sheet shell.** `.kind` (small, muted), `.title`, `.lede` (body, the one claim, at most 72
  ch), `.facts` (the strip of at most four label and value pairs between two rules; `dt`/`dd`),
  then `.section`s. A front page uses `.display` for its title. Inside a dialog the card is the
  dialog's.
- **Section.** `section.section` holds an `h2` (small, 600, muted, on a rule) and at most five
  `.row`s. A row is one line: a name (a link), an optional `.detail` (muted), an optional
  right-aligned `.value`. `.row.dated` leads with a `.when` (`.accent` for the one moment the
  sheet turns on) and its sentence wraps.
- **More.** `a.more` (the `more` macro) is "and 37 more" and opens the entry that holds the
  rest; where nothing opens it the count is `span.detail.caption.count-more`, in words.
- **Tag.** `.tag` (`.good`, `.bad`): a small pill for a status. At most three per surface.
- **Figure.** `.figure` with a `.caption`: one chart per surface, one stroke weight, ink with
  the accent (`.point`) on the point that matters, a one-line caption saying what it shows.
- **Columns.** `.cols` holding two `.col`s, written by `skeleton.html` for the sections a sheet sets in two.
- **Gauge.** `.meter` (bounded, fills to `--share`; `.hp` shifts green, yellow, red by
  `data-state`, `.stamina`, `.nerve`, `.fatigue`, `.stress`, `.xp`) and `.scale` with a needle
  at `--at` (signed, with a neutral middle: karma).
- **Phases.** `.phases` of `.phase`s: a run in states, each as wide as its share.
- **Mention.** `.ref`: a link that opens its sheet, in its meaning color; hover previews it.
  `data-gone` marks the dead; `.ref.quiet` is a repeat that opens nothing.
- **Tooltip.** `#tips` `.tip`: one dark card, one level deep, lean: no icon, its words one line each
  (a person: `#33 in fighting · level 5 · smith`, the fallen `fell day 18` in place of the level; an
  item: its grade above its price). 320 px at most, a 3 px edge in the color of what it is about.
- **Dialog.** `.modal` over `.modal-layer`, 880 px; stacked ones step down and right
  (`--modal-step`).
- **Search.** `#report-search`, a dialog of its own: 640 px, 80 px from the top, tall as about six hits
  with the rest scrolling. A field with Esc at its right (`.search-query`), the kinds as pills with
  counts (`.search-kind.tag`), "Top 20 results of N" (`.search-count`), then one line per hit: a
  picture, the name as its mention is colored, and at the right its kind and one figure
  (`.search-what`). The sentence a tooltip tells is not repeated.
- **Link.** Underlined ink in the rule color; hover darkens the underline, never changes the hue.
- **Helpers.** `.accent`, `.good`, `.bad`, `.nowrap`.
- **Remarks and figures.** `.detail` (muted, small), `.col-n` and `.xp-n` (money and experience as
  figures), `.remark` (a note under a list or a figure), `.cluster-title` (names a run of rows inside
  one section), `.tagline` (tags under a sheet's head), `.onward` (where the rest of a sheet is
  told), `.unit` (a count at a section heading's right), `.section.bare` (a list with no heading),
  `.memorial` (rows with no rules between them).
- **The run's days.** Whatever is drawn on the days takes `--max` (the last day, 30 unless a surface
  says otherwise); a mark sits at its day `--d`, a span runs from `--a` to `--b`. `.dstrip` with
  `.dtick` (marks, then the day numbers); `.lanes` of `.daylane`s (a bar of days each, and
  `.lanes.dates` for the day numbers); `.strip` of `.event` lanes (a ring is mustered, a diamond
  went in, a dot happened, `.fell` the day that mattered); `.daybars` with `.dayaxis` (a count for
  each day); `.trail` of `.stop`s (the way through places, reached ones filled and the ones ahead
  hollow; `.clocked` tells each stop); `.mini` (a 56 px strip in a dated row); `.spark` (a row's own
  days in the color of what it is).
- **Small quantities.** `.pips` (n filled of m), `.rank` in `.rankrows` (where one stood in a
  field), `.qbar` and `.qrows` (a quiet bar for an unbounded count), `.ticks` (startup and recovery
  on the clock), `.amounts` (a label, a bar, a figure), `.hist` (people as dots, a row to a count).
- **Lists.** `.steps` (the stages of an outing), `.index` (names as flowing lines), `.names` (a run
  of people), `.rail` (a day in the margin, its lines to the right), `.labelled` (a label in the
  margin), `.gent` (a glossary entry: `.gh` its name and gist, `.gf` its facts), `.finder` (a
  guide's search field), `.ladder` (a column to a rung), `.matrix` (levels by kinds), `.rules`
  (numbered), `.tech` (a technique to a line).
- **Grounds and creatures.** `i.haven`, `i.field`, `i.lab` and `i.boss` are the ground a stay was
  on: pale, mid, gray, red. `.maneuver` draws a creature's move, windup and recovery on one scale,
  and `.facts.attrs` sets six cells.
- **Figure marks.** In a `.figure`: `.hair`, `.fell` (the day that mattered, dotted) with
  `.fell-day`, `.lab` (`.muted`), `.purse` and `.purse-end` (col over the days).

All of these are in `design.css`, where a mock uses them, and in `components.css`, except what would
restyle the live page and is moved by the surface that rebuilds it: a fight's sheet (`.stacks`,
`.stack`, `.card`, `.mrow`, `.gear`, `.told`, `.round`, `.log`, `.calc`, `.dmg` and their kin, which
`battle.css` already has under the same names), the row columns `.row .when`, `.what` and `.name`
(scoped to `.front` in `tabs.css`), the side navigation `nav.side` (the page's is `.world-sidebar`),
the floor map and `.legend` (in `expedition-places.css`), `.figure svg`'s visible overflow, and
`.hovertarget`, which only shows a tooltip in a still mock. A few small rules are drawn in some mocks
and not in others, so each lane sheet keeps its own: a remark's step off the name in a row, the facts
cell's 120 px, `.cols` sections flush at the top, and a `.more` a full step under the lede.

## Surface families

A surface's own rules live in the partial for its family and use components first.

| Partial | Surfaces |
|---|---|
| `tabs.css` | the page and its guide, the front page (`.front`, `.lead`), destinations, the economy, the timeline, bands and guilds, the records ledger and its kitchen, fame and the crime ledger |
| `person.css` | a person's sheet (two columns) and a group's: life, ties, gauges, karma, items |
| `battle.css` | a fight's sheet: fighter `.card`s in `.stacks`, the `.log` in `.round`s one move to a line, the one open `.calc`; nerve readings |
| `expedition-places.css` | an outing's sheet, a place's sheet and floor map (`.mapfig`), the way through a place |
| `world-sheets.css` | the Floor guide, creature, boss, gear and thing sheets, rules sheets |
| `records.css` | why, death, fact, work and craft sheets |
| `preferences.css` | reduced motion and print, last so they override every family |

## Information diet by surface kind

- **Front page.** The claim as the title, up to four facts, the map or the days drawn once, the
  lead story, then in two columns up to five finds, and up to two others as one-line headings with
  up to five losses (names alone), each dated row on a strip of the tab's days.
  Ledgers, records, fame, the gazette and the rest are destinations opened from the guide, not
  one scroll.
- **Player.** Lede, four facts, the life in at most five dated lines, closest ties, and the
  possessions as one line. Stat sheets, per-activity rankings, belief lists and the fact ledger
  are cut.
- **Battle.** The sentence of what happened, who fell, and the turning point; the full log,
  one move to a line, damage colored, one calculation open.
- **Creature, boss, item, gear.** A short description, where it is met, what it drops or is
  made of, and one line on how dangerous or valuable. Body-part and action tables are cut.
  An item kind with positive inventory, a lot, an equipped item, a fight reward, a recorded
  cooking or fishing bout, or a recorded first dish, fish, or plant has a sheet. Other item-kind
  mentions are plain text. Unchanged gear without its own story opens its kind's shared sheet when
  that sheet is present; otherwise it is plain text. An upgraded, graded, damaged, or storied
  instance keeps its own sheet.
- **Group, expedition, location.** Who, when, what they did and how it ended; a location is
  who is there and what happened there.

## Icons and graphs

Icons (items, creatures, equipment; cut to what they draw) and hover tooltips stay on every
surface that has them, and so do the graphs, drawn compactly: the timeline of the period, the
floor map and the economy charts. Cutting means fewer words and rows, not fewer pictures.

## Form follows the kind of data

A visual form must fit what it shows, or it misleads:

| Data | Form |
|---|---|
| A bounded quantity that fills (health, stamina, nerve, fatigue, stress, experience to the next level) | `.meter`, in its gauge color |
| A signed quantity with a neutral middle (karma) | `.scale` with a needle, or a signed figure; never a filling bar |
| An unbounded quantity (purse, fame, level) | a figure, and a small chart over time when its path matters |
| A rank | "#7 of 100" as text |
| A category (rarity, tier, kind) | the color of the name, a dot or a tag |
| A time series | one line, one axis |

A bar or gauge beside a sentence that says the same thing is duplication; keep the gauge.
