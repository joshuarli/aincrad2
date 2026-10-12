# The Lamplighters' Hall: household sheet, busiest (round 4; 2,569 px before, 954 px after)

## Round 4: serif, ranks as text, tooltips

- **Serif everywhere**, including the muted details; tabular figures come from design.css.
- **A rank is text**: each resident row reads "#2 of 100" (was "#2"), the run's server rank.
- **Tooltips** no longer say Alive; nobody here has died, so no name is marked `data-gone`.
- No bar or gauge was ever on this sheet, so no form had to change.


Who lives there, who left, and who named whom. Every name, number and tooltip is from the run
(h12, and the player sheets for roles, ranks and tiers).

## Cut as duplicate

- **The "Beds 28" fact**: the lede says there were never more than 28 at once, and 28 live there.
  The strip keeps Rent and Moved out.
- **The wall of 28 names, the repeated "to have their place ... when they were gone" (twelve times),
  seven of the fifteen move-outs, and single heir namings** (rounds 1 and 2): kept cut.
- **The role and rank in tooltips** is shown once in a row, in muted small type, where a tooltip
  cannot be read at a glance.

## Merged

- Twelve "X named Y" lines became four pairs; "Moved out" and its two returners are one fact,
  "15, of whom 2 came back", with Kenta Yamaguchi's row marked "now back".

## Colors, and what each carries

- **Names**: players blue with their tier dot (Akira Tanaka is tier 4, violet; Dale, Silica, Sho
  Shimizu tier 3, blue); the place (Town of Beginnings) green.
- **Tooltips**: the run's own player tooltip; the open one is Keita's. Players have no rarity, so
  their tooltips have no colored edge.

## Now only a link

The other 20 residents · the other 7 who moved out · the 27 other things that happened here.

## Proposed additions to design.css (in sheet-group.css)

- `.row { align-items: baseline }` (fix); `.cols > .section { margin-top: 0 }`.

## The typical group (band "Long Road of the Mill")

Not mocked; the same pattern covers it: a lede ("Founded by Sota Hashimoto at Horunka on day 3;
still together, with 864 col in the purse"), three facts, five dated lines, and promise bookkeeping
as a link.
