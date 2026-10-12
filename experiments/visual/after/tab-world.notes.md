# tab-world (round 4): before 18,970 px, round 3 1,457 px, now 1,429 px

The title claims one thing (nobody died in thirty days). Four numbers no chart shows, one lead
story with its stress gauge, three more stories, five things worth noting with their icons, then
the period drawn once (the timeline strip with the col lane on its axis) and the col flow.

## 1. Cut as duplicate (principles 4 and 7)

Kept from round 3, still cut: the lede, the "Floors cleared" fact, the floor map (the Floor 1 tab
owns it), figure headings and captions, the separate balance chart (now a lane), the balance's end
label, lane counts, the lead story's restated count, denial and stress sentence, the third "Also
told" row's detail, and the sankey's per-category hues.

New in round 4:
- **The Alive lane.** A line at 100 says "nobody died" a second time (the title says it, the Deaths
  lane shows it), and the owner's rule is to tell deaths once, as a number, when it is the story or
  nonzero. The Deaths lane stays (a death will be a dagger mark on its day) and carries no count.
- **"Alive" in every player tooltip.** A person's name now tells whether they are dead (muted, hollow
  dot, dagger); the hover says `#2 · level 4 · scout`. If someone had died, their hover would give
  the day they fell instead. No tooltip, tag or fact on this tab says alive or dead.
- **The rust accent.** Its only use was the Alive line, so this tab has no accent now; the title is
  the focal point and each color left means something (section 4).

## 2. Form follows data: every figure and bar checked

| Figure | Data | Form | Verdict |
|---|---|---|---|
| Dale's stress | bounded, fills (0 to 100) | `.meter.stress`, 9 filled; "9 of 100" is its hover | right; no sentence repeats it |
| Alive line (round 3) | a count that stays 100 | a flat line, no scale | cut (see above) |
| Col in the purses | unbounded, over time | one amber line, gridlines at 0, 100,000, 200,000, no end label | right |
| Col flow | unbounded quantity split by source and use | bands as thick as the col | right |
| Raids, kept fights, events, works | events on a time axis | one mark per event; the vertical offset inside a lane only stops marks overlapping | right |
| Facts strip | unbounded counts | figures | right |
| Rank | a rank | text: `#2` in a person's hover | right |
| Rarity, tier, kind | categories | the name's color or dot | right |
| Karma, fame | signed or unbounded | not on this tab; when shown: `.scale` or a figure, never a `.meter` | n/a |

Changed in this round: the Alive line (cut), the stress gauge (now the new gradient `.meter`, no
`::after`), the col lane (amber is the design token `--col`, not a local one).

## 3. Serif everywhere

Every label, lane name, axis number, flow label and the nav is `var(--serif)`; numbers keep tabular
figures from the body rule; the surface css has no sans left (checked by search).

## 4. Which color carries which meaning

| Color | Means | Where |
|---|---|---|
| Blue-teal name, tier dot (grey, teal-green, green, blue, violet) | a person; their standing | Dale, Klein, Dynamm, Riku Yamazaki, Akira Tanaka (tier 4)... |
| Green name | a place | Town of Beginnings, Tolbana, Hidden Hollow, West Field |
| Name in its rarity color | an item's rarity | Hollow Amber (rare), Mud Minnow (poor), the three common items |
| Tooltip edge | the same: kind (player blue-teal, place green, boss red, creature plum) or rarity | every name; Dale's is open |
| Boss-red rings, muted ticks | the three musters, the calls | Raids lane |
| Green dots | a kept fight, won | Kept fights lane |
| Lore-green diamonds | something found, made or read | Notable events and works |
| Amber (`--col`) | col | the col line, the flow's outgoing bands |
| Green bands in, ink for start and held | direction of the col | the flow |
| Violet bar | stress | Dale's gauge |

## 5. Decisions taken by the owner, applied

Kept fights stay green; the world map stays off this tab; money is amber (`--col`); tooltips are
colored by kind for all names (each name carries its sheet's own hover text, one fact per line);
`--c-creature`, `--lore` and `--col` come from design.css (removed from the surface css). The 512 px
icons use `.ic.pad`.

## 6. Moved to their own destinations

Unchanged: stories, gazette, ledgers, records, fame, bands, kitchen, what was known, small wonders
and the full timeline keep their nav destinations; the floor map is on the Floor 1 tab.

## Proposed additions to design.css (tab-world.css)

`nav.side .brand` and `.group`; `.row .when`, `.row .what`; `.lead` and its `.gauge` line (with a
24 px gap below so an open tooltip does not cover the next heading); figure marks (`.hair`, `.lab`,
`.call`, `.muster`, `.fight`, `.diamond`, `.col`, `.col-end`, `.flow` colors). Marks are 1.5 px,
gridlines 1 px.

## Flag for design.css

`.ref[data-gone]::after` (the dagger) and `[data-tip]:hover::after` (the tooltip) both write
`::after` with equal specificity, and the dagger rule comes later, so a dead person's tooltip shows
only "†" (tested: `data-gone` plus `data-tip` and class `open` renders a dagger in the card). Not
visible here because nobody died; it will show on the longer run. The dagger needs `:not([data-tip])`
or its own pseudo-element.
