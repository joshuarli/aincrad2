# Why the front stops

Questions about how far a natural world climbs, asked down the [ladder](../../docs/roadmap.md#profiles). Each is written here before the runs that answer it.
Every run's CPU is counted toward S4, those of dropped candidates too.

## 1. Does the front run out of people because they go out alone?

**What was seen first** (looking only, nothing judged). In the 10,000-person world of seed 3 (production, 100 floors) 727 of the living were at the level the next boss
asked on day 20, 201 on day 30, 72 on day 40, 44 on day 50 and 18 of 8,621 on day 60. Between days 40 and 50 more than half of those at level 10 to 12 died, nearly all of them exploring.
In a 1,000-person one nobody dies in the wild of floors 1 to 5 and 5 to 15 percent of those out on floors 6 to 9 are dead a day later. In 36 grown reference worlds of 500 people a
fight at one or two levels above the creatures kills 4 to 7 in a thousand of those who fight alone, about 1 in a thousand of two and next to none of three, and 95 percent of those killed in a fight were alone.
Continued from day 60 (`checkpoints/front`, accelerated) the front clears floor 16 on day 61 and floor 17 only on day 91.

**Selection.** 1,000 people, 100 floors, grown to day 40 and continued to day 80, all accelerated, seeds 701 to 704, beside one long look at `checkpoints/front` from day 60 to 100. Candidates:

- `together`: being alone in a field counts as a level of danger, as it already does in a labyrinth, and people look for company for a field as they do for a labyrinth.
- `meeker`: nobody goes where the creatures are above their level (`risk-levels-by-boldness` 0 at both ends).
- `crowds-hard`: each creature beyond the first counts as a level of danger, up to six.

A candidate goes on when its mean over the four worlds is at least one floor above the unchanged arm's and it is behind in at most one. At most two go on. Budget: 1.5 CPU-hours.

**Confirmation.** The reference profile throughout, worlds grown by it, seeds 711 to 716, same days. The answer is yes for a candidate whose paired difference in floors cleared
over the window has a 95 percent interval above zero. Deaths, levels and money are reported beside it. Budget: 6 CPU-hours.
