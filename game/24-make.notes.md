# 24 Make: a station

**Decides.** What to cook, if anything, with the evening. Protocol: action `make { recipe }` at a station (`here.life.stations`: forge, bench, loom, curing rack 10 col an hour; kitchen and campfire 2).

**Pattern.** Stations are tabs, the kitchen open. The accent is the constraint that frames the screen: only plain fare is makeable, since skilled work needs a slotted craft and only Combat is slotted. Below, plain-fare rows with the dish, place, minutes, servings, ingredients as icons and the total cost (ingredients at the grocer plus the 2 col station fee). Then what a made thing becomes and what is missing.

**Cut.** Eight more plain fares (listed as "and 8 more"), drinks (mixing), recipes from books (the person knows none), a batch's days, quality chances.

**Data.** Plain fare is a recipe no book teaches, common tier, difficulty 0, at the kitchen or campfire (`crates/content/src/making.rs`). Real runs, one each from the same state: `buy 1 Flour 1`, `buy 1 Butter 1`, `buy 1 Sugar 1`, `make sugar-toast` gave "took 20 minutes, -2 col" and `Butter and Sugar Toast I ×4` in the pantry (393 to 366 col); rice cake 393 to 376 col (45 min, ×3), porridge 393 to 379 (30 min, ×4), boiled eggs 393 to 377 (20 min, ×4).

**Protocol question.** The Observation lists no recipes for a person who knows none (`making.recipes` is empty); the plain-fare menu has to come from content, not from the view. A client needs either the menu in `here` or a `make`-able list.

**Bet.** A station tells you what you cannot do before what you can: the useful list is short and priced to the col.
