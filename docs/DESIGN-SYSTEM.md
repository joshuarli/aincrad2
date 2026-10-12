# Design system for the history page

The history page is read, not operated. It tells one simulated world to someone who wants to
understand what happened and to whom. This is the contract every surface (a tab, a sheet) is
drawn from. `experiments/visual/design.css` is its stylesheet; a surface may use only what it
defines, and a need it does not meet changes this file and that stylesheet first.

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
   (player, battle) at most two. A tab fits three. A list shows five rows and then "and 37 more", which opens the
   directory or search. Nothing that overflows is folded away; it is cut or it is linked.
4. **Say it once.** A fact appears in the one place that owns it and is linked from
   everywhere else. No surface repeats its own title, lede, chart caption and table.
5. **Links, not dropdowns.** The no-disclosure rule stands. Depth is a link to another sheet.
6. **Color carries meaning, and only meaning.** Text and rules are ink. Color appears where it
   says something the reader would otherwise have to read: the rarity of an item, the tier of
   a person, the kind of a place or boss, the state of a gauge, the outcome of an act. Names
   and their tooltips take those colors (as the old page did); gauges are RPG colors (health
   green to yellow to red as it falls, stamina amber, nerve blue, stress violet, karma green,
   experience violet). One rust accent marks the single most important moment on a surface.
7. **Hunt duplication hard.** What the name already says is not said again: a dead person's name
   is muted with a hollow dot and a dagger (`data-gone`), so no tooltip, tag or fact repeats "alive" or
   "dead" (a dead person's tooltip gives the day they fell). Likewise rarity and kind live in the name's color. If a gauge or chart shows it, no sentence states it ("in hale
   health and calm nerve" beside the bars). If a heading restates its list, drop the heading.

## Tokens

| Token | Values |
|---|---|
| Type sizes | display 28 · title 20 · body 15 · small 12 (px; nothing else) |
| Weights | 400 and 600 |
| Families | serif for everything: prose, names, links, navigation, labels and numbers (tabular figures); no sans-serif anywhere |
| Ink | `--ink` text · `--muted` secondary · `--rule` hairlines · `--surface` · `--ground` |
| Accent | `--accent` (rust), one per surface; `--good` and `--bad` for outcomes |
| Meaning colors | rarity (poor to legendary), tier 0 to 4, kind (player, place, boss, battle), gauges (hp high/mid/low, stamina, nerve, fatigue, stress, karma, xp): the old page's values, in `design.css` |
| Space | 4 · 8 · 16 · 24 · 40 (px; nothing else) |
| Radius | 4 px; 999 px only for a tag |
| Border | 1 px `--rule`; no other widths or colors |
| Shadow | one, on dialogs |
| Width | page content at most 72 ch for prose; sheets 880 px; two columns only when each holds a list of equal weight |

## Components

- **Sheet.** Kind label (small, muted), title (title size), lede (body, the one claim), facts
  strip (at most four label/value pairs), then sections.
- **Section.** A heading (small, 600, muted) and at most five rows. A row is one line: a name
  link, an optional muted detail, an optional right-aligned value.
- **Tag.** A small pill for a status (alive, dead, married). At most three per surface.
- **Figure.** One chart per surface, one stroke weight, ink with the accent on the point that
  matters, a one-line caption stating what it shows.
- **Link.** Underlined ink. Hover states change the underline, never the hue.

## Information diet by surface kind

The first review set cuts as follows; each mock states what it cut and by which principle.

- **Tabs.** The first screen is the front page: the headline story, up to three others as
  one-line headings, and the four numbers that frame the period. Ledgers, records, fame, the
  gazette and the rest become their own destinations, not one scroll.
- **Player.** Lede, four facts (level, where, band, standing), the life in at most five
  dated lines, closest ties (three), and the possessions as one line. Stat sheets, per-activity
  rankings, belief lists and the fact ledger are cut.
- **Battle.** The sentence of what happened, who fell, and the turning point. Per-fighter
  tables of statuses, wounds and equipment are cut; the full log stays one link away.
- **Creature, boss, item, gear.** A short description, where it is met, what it drops or is
  made of, and one line on how dangerous or valuable. Body-part and action tables are cut.
- **Group, expedition, location.** Who, when, what they did and how it ended; a location is
  who is there and what happened there.

## Kept from the old page

Icons (items, creatures, equipment) and hover tooltips stay on every surface that has them.
The world tab keeps its graphs, drawn compactly: the timeline of the period, the floor map and
the economy charts. Cutting means fewer words and rows, not fewer pictures.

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
