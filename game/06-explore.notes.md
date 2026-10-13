# 06 Explore: toward the unknown

**Decides.** Whether to go looking for hidden ways. Protocol: `explore` (no parameters).

**Shows.** The ask and one ink button, then what is known (danger 1, two ways out, two places stood in) and what is not (a hidden way; the cost in wounds).

**Cut.** Hours (the verb has none), a promise of a find, the result.

**Data.** At West Field 18:10; the verb's text is "Search nearby routes and hidden places, facing fewer encounters". A run of it took 2 hours, 2 encounters won, 20 damage, +37 col, +800 XP, loot Boar Hide x10 and a "vista" belief. Reproduce: `printf "travel 1\\nhunt 1\\nquit\\n" | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (add `--json` for the Observation; ids are looked up in content/). Locations take ids (`travel 1`), not names. then `explore`.

**Bet.** Exploring is the one verb whose price is honest ignorance, so the screen is mostly the blank column.

**Protocol question.** The Observation does not say how long an explore takes before it is taken.
