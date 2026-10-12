# tab-floor-1 (round 4): before 16,524 px, round 3 933 px, now 933 px

The title is the claim (nobody has fought the boss); three facts about the boss, the map in the
colors of its ground, the three expeditions that came closest, and where people hunt.

## 1. Cut as duplicate (principles 4 and 7)

Kept from round 3, still cut: the lede, the three muster rows (the world tab's Raids lane owns
them), the timeline strip, the facts a figure or the world tab already shows (people, places,
fights), tags that restated their sentence, the hunts heading, the dashed-way caption, the old
title, the economy charts.

New in round 4: "Alive" is gone from every player tooltip (Kunimittz, Sota Hashimoto and Nanami Ito
now read `#22 · level 3 · frontliner` and so on); a name tells whether its person is dead. No fact or
tag here says alive or dead.

## 2. Form follows data: every figure and bar checked

| Figure | Data | Form | Verdict |
|---|---|---|---|
| Hunts per place | unbounded counts | figures, right-aligned, tabular | right; not bars (a hunt count fills nothing) |
| Map ring size | unbounded head-count | ring radius grows with the square root of the count, and the count is printed inside | right; the number is the data, the size is a glance |
| Ground (safe, field, labyrinth, boss) | category | disc tint, with a legend | right |
| Closed and hidden ways | category | dashed boss-red, dotted | right |
| Outcome of an expedition | category | tag: came home (green), turned back by a trap, driven off (red); three tags, the limit | right |
| Rank | a rank | text: `#13` in a person's hover | right |
| Rarity, kind, tier | categories | the name's color, dot and tooltip edge | right |

No gauges, no signed quantities and no bars on this tab, so there was nothing to change; the
earlier "Fights fought 3,693" figure is gone because the world tab's Kept fights lane owns it.

## 3. Serif everywhere

Nav, facts, map labels, legend, row details and values are `var(--serif)` with tabular figures from
the body rule; no sans in the surface css.

## 4. Which color carries which meaning

| Color | Means | Where |
|---|---|---|
| Red name, red tooltip edge | a boss | Illfang the Kobold Lord (title) |
| Plum name and tooltip edge (`--c-creature`) | a creature | Ruin Kobold Sentinel, Guard and the creatures in the hunts list; the Trooper's hover is open |
| Green name and tooltip edge | a place | Burrow Depths (its map hover is open), East Hills, the hunts list |
| Blue-teal name, tier dot | a person | Kunimittz, Sota Hashimoto, Nanami Ito |
| Violet name and tooltip edge | an epic item | Coat of Midnight (hover open) |
| Map disc: pale, mid, deep green, red | safe ground, field, labyrinth, boss room | the map and its legend |
| Dashed boss-red lines | gates closed until a boss falls | "floor 2" to "floor 5" |
| Green, grey, red tag | an outcome | "Toward the boss" |

## 5. Decisions taken by the owner, applied

The world map stays off the world tab and lives here; tooltips are colored by kind for every name
(three are open: item, place, creature); `--c-creature` comes from design.css; 512 px icons
(Coat of Midnight, Thornback Wasp) use `.ic.pad`.

## 6. Moved to their own destinations

**Places**, **Creatures**, **Expeditions** (all 982 outings; "and 979 more expeditions" opens it) and
**Raids** (the three musters and, later, the boss fight) are the Floor 1 children in the nav.

## Proposed additions to design.css (tab-floor-1.css)

`nav.side .brand`, `.group`, `.sub`; `.row .when`, `.row .what`, `.row .name`; `.section.bare` (a list
with no heading takes the rule a heading would); the map classes (`--tint` by ground, ways, gates),
`.legend`, and `.pin`, `.pin.right` (a hover target over a mark, tooltip right-anchored near the edge).

## Judgement calls to check

- The Thornback Wasp icon is a 512 px square; `.ic.pad` makes it larger than its row's other icons
  and adds about a pixel to that row. That is the stylesheet's own interim fix.
- The Beacon Stone has no icon in `content/icons`.
- A dead person's tooltip will show only a dagger until the design.css rule noted in the world notes
  is fixed; nobody on this tab is dead.
