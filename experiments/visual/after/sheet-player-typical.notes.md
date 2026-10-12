# Mio Hashimoto: player sheet, typical (round 4; 2,484 px before, 1,599 px after)

## Round 4: serif everywhere, form follows data, the dead told by their name

- **Serif everywhere.** Every label, link, tag, tooltip, gauge number, chart label and tick is the
  serif (design.css supplies tabular figures); the sheet's own css has no sans-serif left.
- **Forms that did not fit their data, and what they became:**
  - Karma was a filling bar; it is signed (+1000 of ±1000), so it is now design.css's `.scale` with
    a needle, with its signed figure.
  - Purse, fame and level are unbounded: they are figures (facts strip, Purse row) and lanes on
    the life chart, never gauges. The purse lane now takes the money color (`--col`).
  - A rank is text: the kind label reads "#63 of 100" (was "#63"); fame reads "#64 of 100".
  - Health, fatigue and stress stay `.meter` (bounded fills: 1120 of 1120, 0 of 1000, 0 of 100);
    the gauge tooltip now sits on the meter itself.
  - The pack's "10 of 12 places" stays text: only the listed quantities get a meter.
- **Alive and dead.** The "alive" tag is gone and the tooltips no longer say Alive ("#85 · level 3
  · angler"); no one on this sheet has died, so no name is marked `data-gone`.
- **Real tooltips again.** design.css now breaks tooltip lines, so item tooltips show their stats
  one per line (the mock no longer joins them with "·").
- **Padded icons.** No icon on this sheet is a 512 px square.


The same pattern as Agil's sheet on a lighter life; it holds without padding. Every word, number,
path, icon and tooltip is from the run (p66 and the sheets of the items Mio carries).

## Cut as duplicate

- **"In hale health and calm nerve; knows 33 people"** (the gauges say it; the scale words are in
  the gauge labels' tooltips).
- **The lede's "a hunter, level 3"** (facts strip) and **"Became a hunter" (Day 23)**: the strip
  owns the trade; the life line carried no other fact.
- **The Day 20 life line "Became friends with Ducker"**: the Closest row now owns it, "friend
  since day 20".
- **Headings that restate their rows** (chart, carried things, traits, body, work) and the chart
  caption and lane values that repeated the facts strip and gauges: Level, Fame ("34,420" is the
  facts strip), Karma "+1000" and Stress. Lanes show the peaks only (purse 1,664 col, stress 24).
- **Item stats beside item names** (the vest's "90 / 90 · defense 12" is its tooltip's), the
  "Knows best" rows (Kunimittz, Emiko Mori are labelled names in the diagram; Saburo Inoue's row
  says "knows best"), and the "All 33 people they know" link ("and 30 others" is that link).
- **The Searching, Selling knowledge, Keeping a home and Company rows** and per-activity ranks
  (round 2); **"the second promise they broke"** (the run does not say which was second): the line
  says "twice" and names both people.

## Merged

(As round 2.) The Woodcutters' Bunkhouse, The Moss Loft and The Watch Stair Room are one Home row.

## Colors, and what each carries

- **Names**: players blue with tier dots (Saburo Inoue and Emiko Mori differ in tier: green and
  blue dots); places green (Horunka, Town of Beginnings); items by rarity: the knife gray (poor),
  the Kobold Hide Vest and Straight Seams green (uncommon), the book On the Curing of Hides blue
  (rare), the draughts and bandages common.
- **Tooltips**: item edges by rarity. The open one is the rare book's, with a blue edge.
- **Gauges**: health green (full), fatigue amber-brown (7 of 1000: a sliver), stress violet (empty),
  karma a needle at the end of the signed scale (+1000 of ±1000), not a bar.
- **Life chart**: level violet (experience), karma green, stress violet, fame in the person's tier
  color, purse in the money color; the one rust accent is the day-9 rule and the Day 9 life line.
- **Ties diagram**: as Agil's; the spokes the run marks as harm are red (faith broken).

## Now only a link

Everything they knew (94 facts) · Work and rankings · and 30 others they knew by sight.

## Data corrected

The kind label shows the player number (#63); fame and its rank are in the facts strip as the run
states them. The Fame lane's peak is not repeated: it equals the fame figure.
