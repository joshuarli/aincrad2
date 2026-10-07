# Easy ten-floor candidate — 2026-10-07

The owner authorizes a generally easier game and parallel campaign work, targeting
1,000 players over ten floors and 180 days, with Floor 9 cleared in at least 90%
of seeds. This candidate activates the already authored Floors 4–10 together.
It deliberately changes difficulty and pacing; it does not claim that population
qualification has passed.

## Content changes

| Floor | Arrival level | Ordinary creature levels | Boss preparation level | Boss recommended power |
|---|---:|---|---:|---:|
| 4 | 9 | 9–14 | 12 | 2200 |
| 5 | 12 | 12–17 | 15 | 2500 |
| 6 | 15 | 15–20 | 18 | 2800 |
| 7 | 18 | 18–23 | 21 | 3100 |
| 8 | 21 | 21–26 | 24 | 3400 |
| 9 | 24 | 24–29 | 27 | 3700 |
| 10 | 27 | 27–32 | 30 | 4000 |

Every upper-floor boss and field boss admits one participant. Boss world phase HP
and battle vitality, blood, shock and poise scales are quartered; additional phase
spawns are removed. Hostile weapons have power 1–3 and lighter armor. Required
field-boss approaches and all six main stairs are visible, stair difficulty is
zero, and routes take ten minutes with zero travel encounter rate. Location bands
include every creature in their authored encounter tables. The existing towns,
crafts, gear, waters, foods, leases, codex and distinct creature techniques remain
part of the authored floor content.

Only Floors 4–10 and the floor manifest change simulation content in this branch.
The world, battle, narration and test battle-layer ID locks are regenerated. New
reference scenarios cover all 117 ordinary creatures on Floors 2–10 and all 18
field and floor bosses. Boss cells compare one or three adventurers at their
preparation level, with a true briefing, mistaken briefing or no briefing. Each
adventurer carries a practice blade, traveling cloak and one herbal draught,
with sword proficiency 500. These are conservative equipment references, not a
claim about the equipment of an observed population front.

## Focused evidence

Raw artifacts are local in `.work/frontier-proof/` and are not committed. Cardinal
and battlelab were built with the iteration profile from source commit
`7b38481ef3b4432018d26ef3e2947d366841d4de`; Rust source is unchanged by this candidate.
The frozen executable SHA-256 values are:

- Cardinal: `bfcc6ec049e64c9c1baecc827477b4f9245fb733ded17bf8226c1cf1b75b2950`
- battlelab: `fa0e8fc4b61c726b39adaa2d361927d30f72b12738232c23699c3be05e416524`

The world compiles without warnings. Shipped battle, narration, codex, story and
reference scenario packs compile. `check-bridge content content` confirms exactly
one counterpart for every world monster, weapon, armor, remedy and field tool.
The focused Cardinal test
`the_shipped_pack_knows_what_each_of_its_floors_holds` passes unchanged. Structural
checks confirm visible routes to every required boss and all six main stairs on
each upper floor. Existing story fixtures compile; no new story pattern is added.

Before the independent early-floor field-boss correction, seeds 1–20 ran every
reference scenario: 135 scenarios, 459 cells and 9,180 fights, with zero timeouts.
Upper-floor solo unbriefed field and floor bosses won 20/20 for the adventurer,
except the Floor 4 floor boss at level 12, which won 18/20 with two deaths. The only
ordinary creature cell below 90% was the Floor 4 Reed Crab at level 8 (16/20), below
the floor's arrival level. The old Floor 3 field-boss reference lost 20/20; that
finding was sent to the early-floor tuning owner.

A separate frozen content copy then applied only the Floor 2 and Floor 3
field-boss files from `b2dedcc`, using the final reference levels 6 and 9. Across
all three briefings, Floor 2 won 20/20 solo without deaths; Floor 3 won 16/20 solo
with three deaths, and 20/20 with three adventurers without deaths. Those two
corrections are owned by the early-floor branch and are not copied into this
branch's authored content. The committed reference scenarios use levels 6 and 9
for integration with that correction.

A runtime smoke run loaded all ten floors for 30 players, seed 42, day cap 2 and
wrote a history. It used the frozen worldlab binary SHA-256
`43c29a41d462ca629734bb2d9a69952148bf0f1eb594446781b0213c40e180f7`,
whose code source is `323e3cf3cea4a547a19e16962e89b8cf2c487cd3` (the Rust source
is identical at `7b38481`). Its configured world fingerprint is
`aad04e9b90e344952456bcb4a64e4060b9baa001c060b04425573c624cad951e`,
battle fingerprint `baa4e60997ef0c58e74e2d0aef7a9e14295855eb4eb3cbf8cd0ce37c93f35774`
and final hash `fe5e208910ae52c9ed7253baaf563d64c12eb27f2603d4461949bf18f831ba55`.
The smoke proves loading and execution, not progression or balance.

## Remaining acceptance

The integrated campaign and early-floor changes must regenerate their combined
locks and pass the 1,000-player, ten-floor, 180-day seed batch. Battle sweeps do not
measure navigation, learning, mustering, economy, biome histories or the Floor 9
population clear rate. No workspace-wide gate, release build or population balance
qualification was run for this isolated content candidate.
