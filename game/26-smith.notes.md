# 26 Smith: the upgrade quote (variant of 22)

**Decides.** Temper the blade to +1? Protocol: `here.vendors[].services`: `upgrade { item, plus, fee, recipe, success }`, act `npc-service`.

**Pattern.** Same shop screen, at Tolbana, day 0 18:34 (travel 1, 2, 6 from the start). The quote: 50 col and 4 hide (the recipe's materials), advertised chance as the pack's word, "even" (540 of 1,000 in the Observation, shown as the word). Mio holds no hide yet, so the button is quiet and muted rather than the primary; the screen says why.

**Cut.** Repair (100 of 100 here), the other four books.

**Data.** `printf 'travel 1\ntravel 2\ntravel 6\nstatus\nquit\n' | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9`: `Vendor tolbana-smith (9)`, `upgrades item 58 to +1 for 50 col and hide 4: even`.

**Protocol question.** What a failed temper costs (fee, hide, or both) is not in the quote; the screen does not say.

**Bet.** The chance is a word on the face and nothing else: the person decides on "even", not on 54%.
