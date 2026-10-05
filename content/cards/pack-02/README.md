# Card pack 02: the life of the ten floors

The answer, so far, to `docs/content/ENRICHMENT-PROMPT.md`. These cards describe
things the game does not have yet (the enrichment campaign, `docs/ENRICHMENT.md`).
Nothing reads them: there is no checker for these card kinds and nothing to import
them into until the campaign's milestones build what they describe. They are kept here
as received so that each milestone can import the kinds it implements.

## What is here

One part of thirteen, complete: `shared-rules`, 166 cards in two files as it arrived.

| File | Cards |
|---|---|
| `shared-rules-1.json` | 13 scales, 29 conditions, 3 habits |
| `shared-rules-2.json` | 91 traits (7 temperament axes, 16 gifts, 14 flaws, 5 fears, 23 aptitudes, 8 knacks, 2 appetite, 2 keeping, 14 lifestyle), 16 backgrounds, 14 pastimes |

`shared-rules-1.json` was pasted into a conversation and written out from it; its
whitespace is not the sender's.

## What is not here yet

`shared-larder` (staples, plain dishes and drinks, furnishings, shared recipes, primers,
feast days), `shared-cast` (the cast's sheets), and `floor-01` to `floor-10` (each
floor's materials, keys, fish, waters, ingredients, dishes, drinks, towns, made gear,
tools, recipes, books, chests, dwellings, vistas and errands).

## How it was checked

By hand and by a throwaway script, against what the request promises: every card has
exactly its kind's fields; every stat a modifier names is on the closed list, with its
argument a real skill, weapon type, pastime, food group, stress cause or habit; every
`then`, `without`, `leaves`, `opposite`, `grants` and `liked_by` resolves; weights and
amounts are on their scales; every weapon type and skill has its aptitude; no two
descriptions are near-copies of each other (none above 0.72 similarity). It passes.

The writing is specific. No card's description would be true of another card.

## What to know before using it

- **A savour grows with the grade of the dish, in a fight stat.** `fish-savour` is +1
  perception per grade and `red-meat-savour` +1 endurance per grade, so a superb dish
  is +5. The request capped fight stats at 1 or 2. Cap these on import.
- **The stress scale is on 0 to 1000.** Stress in the game is 0 to 100 with nerve
  shaken at 60. Rescale the rungs, or move stress to permille, when scales are built.
- **Temperament changes nothing by itself.** The seven axes carry no modifiers, which
  is right (the game reads them as numbers), but no pastime is `liked_by` a
  temperament either: liking comes only from lifestyle traits and a few gifts. Who
  enjoys what by nature (the timid a bath, the bold dice) is still to be written.
- **Nobody holds drink differently.** No trait touches `alcohol-tolerance` or
  `habit-gain:alcohol`; only Dice regular touches a habit at all.
- **Bodies barely differ in a fight.** Only Iron will and Weak nerve touch a fight
  attribute (will). Strength, speed and a keen eye in a fight are not here; Strong-
  backed is carrying, Light-footed is pace, Keen-eyed is searching.
- **Lifestyle traits are all regulars of a pastime.** The ones that come from what
  happened to someone (scarred, a survivor, an oath kept or broken) are not here.
- **Knacks all carry the same placeholder modifier.** What a knack does is a battle
  build node, which a card cannot say.
- **Fears differ only by what is feared**, in words. Tying each to zones and creature
  tags is for the importer.
