# Content request: the words of a world worth wandering in

> Sized to be answered in one go: under 800 lines and 322 cards (the limits are about 800
> and 350). Leave this note out when sending.

You are writing game content for a fantasy simulation. Your output is data, not prose:
**322 JSON "content cards" in six parts**, in exactly the shapes of §3, returned as one
JSON document (§7). A program reads and checks them. A card that does not match its shape,
breaks a bound of §4, uses a word no closed list of §5 has or names an id that does not
exist is rejected. Read all of this first.

## 1. The game, and what you are for

A few thousand people are trapped in a sword-fighting world: a floating castle of a hundred
floors, each a land of its own about ten kilometres across. Dying in the game is dying. The
simulation follows two hundred of them as individuals, for some twenty weeks and across the
first three floors: each has a temperament, a trade, friends, beliefs that can be wrong and
a room somewhere. What happens to a person is written into a chronicle as it happens, and
at the end into the story of that life.

The three floors exist: towns, wild zones, creatures, waters, food, fights (§5). The fights
are worth reading and the economy runs. What the world lacks is anything that is simply
lovely. This request is for **the words of the small good things of a life**: a flower
found on a walk, a pear that makes people sleepy, a stew that took nerve to get right. You
write names, descriptions, what is seen and what is said. You write no rules: where a card
needs one you choose it from a closed list and give a number within bounds.

What you need to know of how it works:

**A moment** is a small discovery a person comes on while unhurried: walking, foraging,
fishing, sitting at a view at its hour, an evening out, a meal. It has a place, and often a
weather, an hour or a morning after rain. A person with a good eye or the right
temperament notices it; others walk past. The first time is the strong one and the same
moment again is a faint echo, so the way to stay inspired is to go and see something new.
A moment is a **fact**: where the gentians bloom after rain can be told to a friend, sold
or kept, and an outing that ends at one is told in both lives. Whoever finds one first in
a world may **name** it, and the page says whose bluebells they are. Some moments leave a
**keepsake**: a pressed flower, a smooth stone. It sits in a pack or on a shelf, comforts a
little on a bad day and can be given away.

**Inspired.** A moment leaves its finder Inspired in one of six flavours, one at a time:
`wonder` (learns faster), `stillness` (stress falls away, sleeps well), `delight` (company
warms faster, persuades better), `appetite` (cooks and tastes above their skill), `resolve`
(nerve holds in the next fight) and `craft` (a better chance of a fine grade). **Only
`resolve` touches a fight, and only the next one.** Nothing else in this request helps
anyone fight.

**The journal** is each person's list of firsts: moments seen, dishes tasted, fish landed,
plants known, views sat at, songs heard. Five **ways of life** grow from it, each with five
levels that fade when the person stops: *Cultured* (breadth across all of it), *Naturalist*
(plants, creatures, weather), *Gourmand* (dishes tasted), *Rambler* (views and places) and
*Collector* (keepsakes). Breadth counts and repetition does not.

**A named thing does one small thing.** The larder and the countryside get things in the
spirit of a Big Apple (fills twice what an apple does and takes two places in a pack) or a
Peeled Chestnut (needs no kitchen). Each has one rule from §5, a place and a time it is
found, and sometimes a **look-alike**: the Gloom Cap grows beside the Giggle Cap, looks the
same to anyone untrained, and does a table harm. Dishes, drinks and remedies feature them.

**Creatures have tastes, and nothing is kept.** A boar will leave a fight for a Big Apple.
A treat thrown is a field tool: a creature takes it and goes, stops to eat, is driven off,
or is enraged. No creature is tamed, fed daily, called, stroked or brought along.

**A bout** is everyday work run as a fight is run: the dish, the fish, the plant or the
table is the other side. It goes through **phases** (the sear, the simmer, the rest). Each
phase shows **signs** that it is turning, which a practised person reads sooner and more
surely, exactly as a fighter reads a wind-up: a sign has a `specificity` of 1 (anyone sees
it and it could be several things), 2 (it narrows) or 3 (a trained eye is sure). The person
answers with **techniques** (fold, baste, give line, name a price), done well, late or
botched. A mistimed hand leaves a **mishap** that stays (scorched, split, flat, line
fouled, bruised stem). The grade is how the bout came out, and it is told like a fight: who
let the onions go a breath too long and caught it. A bout is run only for what matters (a
first try at a recipe, a feast dish, a named fish), and such a bout is *kept*: its telling
can be read afterwards as a fight's can.

**Rituals and gifts.** A picnic is food carried to a view at its hour, and the richest
moment there is. Stargazing, pressing flowers, naming a sword. A gift is the right thing to
the right person by what they are known to like; the wrong thing is its own small story.

Two rules hold throughout. A thing is charming because it does **one** memorable thing.
And nothing is only a bonus: what delights can be known or not known, shared or kept,
mistaken for something else, given to the right person or the wrong one.

## 2. The voice

- Plain fantasy in the manner of Sword Art Online: swords, inns, farms, mills. No magic, no
  machines, nothing modern. A berry may glow as a firefly does; nothing is enchanted, and
  nothing grants a wish. The people are players from present-day Japan and miss its food.
- Whimsy here is **small and concrete**, never twee. Say what is seen, heard and smelled:
  "every crack along the inner wall of the shelf had a blue gentian open in it", not "a
  breathtaking carpet of magical blooms". No "enchanting", "whimsical", "mystical".
- **Names are a size, a state or a mood and a common noun**: Big Apple, Peeled Chestnut,
  Sleepy Pear, Grumble Radish, Lantern Berry, Thunder Plum, Giggle Cap, Moon Milk. No
  invented words ("Glimmerbloom"), no puns that need explaining, no pop culture. A moment,
  a song and a keepsake are named as plainly: "The Gentians After Rain", "Pressed Gentian".
- **A description is true of one card.** If a sentence would still be true with another
  card's name in it, it is not a description. Every text field is compared with every
  other and near-copies are refused.
- What is **said** (`told`, `invite`, `thanks`, `polite`) is an ordinary person talking: one
  or two sentences, first person, no archaism, no exclamation marks.
- What is **seen** is past tense with no person in it: what was there. What is **told
  afterwards** is past tense and never says what anyone felt in the abstract: show the
  person stopping, not "a sense of awe".
- A `looks_like` is a noun phrase that could follow "saw": "the fat in the pot beginning
  to shimmer". A mishap's `term` could follow "was": "scorched at the bottom".
- Nothing declares an outcome, and a floor is itself: the mesa's wind, dust and cattle; the
  forest's fog, roots and web. Nothing of one floor turns up on another.

## 3. The shapes

Types are for precision; your output is JSON. `T | null` may be null, `T[]` is a list.
**Every field is required**: write `null` or `[]` where a shape allows it. Comments are
notes to you. **Each example is one of the 322 cards: put it in your answer exactly as it
stands**, in the part §6 gives it. Two types are shared:

```ts
type When = { weather: string | null /* a weather of the card's floor, §5 */, after: string | null /* §5: what the day before was */,
              hours: [number, number] | null /* whole hours 0-23, from and to; [22, 3] passes midnight */, run: string | null /* §5 */ };
type Rule = { kind: string /* rule kind, §5 */, amount: number | null /* as §5 says for the kind */ };
```

### `inspiration`: one flavour of being inspired

```ts
type Inspiration = { card: "inspiration", flavour: string /* §5 */, name: string /* how a page names the state */, describe: string /* what it is like to be in it */,
                     lifts: string /* a clause: what it lifts, as §1 says */, in_a_fight: string | null /* null for every flavour but resolve */, fades: string /* when it wears off */ };
```

```json
{"card": "inspiration", "flavour": "resolve", "name": "Resolved", "describe": "Something seen on the way has settled an argument the person had been having with themself, and the road ahead looks shorter for it.",
 "lifts": "nerve holds in the next fight", "in_a_fight": "For the next fight only, the first hurt does not make the hands hesitate.", "fades": "The certainty went the way it came, somewhere between one meal and the next."}
```

### `way-of-life`: what a journal makes of a person

```ts
type WayOfLife = { card: "way-of-life", id: string /* §6 */, name: string, levels: string[] /* exactly five words or short phrases, rising */, describe: string,
                   reached: string /* a life-story line; {trait} is the level's word */, faded: string /* likewise, when a level is lost by neglect */ };
```

```json
{"card": "way-of-life", "id": "naturalist", "name": "Naturalist", "levels": ["Hedge-Looker", "Track-Reader", "Naturalist", "Woodwise", "Living Almanac"],
 "describe": "Knows what grows where and when, which wolf is limping and what tomorrow's sky will do, from having looked at each of them once and remembered.",
 "reached": "Had looked at enough of what grows and creeps in {location} to be called {trait}.", "faded": "Stopped looking into hedges, and was {trait} no longer."}
```

### `ritual` and `gift`: what people do with a free hour and with each other

```ts
type Ritual = { card: "ritual", id: string /* §6 */, name: string, describe: string, invite: string /* said aloud by whoever proposes it; may use {loc} */,
                lines: string[] /* exactly three: one going well, as the chronicle tells it */, spoiled: string /* one going wrong */,
                names: string[] /* [] for all but `naming`, which has six name patterns */ };
type Gift   = { card: "gift", axis: string /* a temperament axis, §5 */, end: "low" | "high", welcomes: string[] /* one or two: rule kinds, or "keepsake" */,
                slights: string[] /* one or two, none of them in `welcomes` */, right: string /* told when the gift is welcome */, thanks: string /* said aloud */,
                wrong: string /* told when it is not */, polite: string /* said aloud */ };
```

```json
[{"card": "ritual", "id": "picnic", "name": "A picnic", "describe": "Food carried to a view and eaten there at the view's own hour, by two people with nowhere else to be.",
  "invite": "I have bread, a cloth and something better than bread. Come up to {loc} with me while the light is right.",
  "lines": ["{p0} and {p1} carried {thing} up to {loc} and ate it sitting on the ground, in no hurry.",
            "At {loc} {p0} spread a cloth, {p1} unpacked {thing}, and for an hour neither of them mentioned the labyrinth.",
            "{p0} and {p1} ate {thing} at {loc} while the light did what they had come for."],
  "spoiled": "{p0} and {p1} carried {thing} all the way to {loc}, and the weather turned before the cloth was down.", "names": []},
 {"card": "gift", "axis": "boldness", "end": "low", "welcomes": ["gives-light", "steadies-nerve"], "slights": ["loosens-tongue"],
  "right": "{p0} gave {p1} {thing}, and {p1} put it in the pocket that is reached first.", "thanks": "You thought about where I have to walk. Thank you.",
  "wrong": "{p0} gave {p1} {thing}; {p1} thanked {p0} twice and left it on the table.", "polite": "That is kind. I will keep it for a day I feel braver."}]
```

### `keepsake`, `find` and `fare`: small things, named things, and what is made of them

```ts
type Keepsake = { card: "keepsake", id: string, name: string, floor: number, describe: string /* what it is and where it is from */,
                  comfort: string /* what it does for its keeper on a bad day */, given: string /* told when {p0} gives it to {p1} */ };
type Find = { card: "find", id: string, name: string, floor: number, group: string /* food group, §5 */, zones: string[] /* one or two zones of the floor */, when: When,
              rarity: "common" | "uncommon" | "rare", rule: Rule, describe: string /* two sentences: what it is and where it grows, then the one thing it does */,
              lookalike: { id: string, name: string, harm: string /* §5 */, difficulty: number /* how hard to tell apart */, untrained: string /* what anyone sees */,
                           trained: string /* what tells the two apart */, describe: string /* what it is, and what it does to whoever trusts it */ } | null };
type Mix  = { id: string | null /* an existing ingredient: a staple, or one of the card's floor */, group: string | null /* or any of a food group; exactly one of the two is not null */, qty: number };
type Fare = { card: "fare", id: string, name: string, floor: number, form: "dish" | "drink" | "remedy", family: string /* §5 */, station: string /* §5 */,
              savour: string | null /* §5; a dish only */, features: string /* a find of the same part */, with: Mix[] /* one to three */,
              rule: Rule /* its find's kind, with an amount no smaller */, describe: string /* two sentences: what it is, and what it does to those who share it */ };
```

```json
[{"card": "keepsake", "id": "pressed-gentian", "name": "Pressed Gentian", "floor": 2,
  "describe": "A gentian from the Windcut Shelf pressed flat between two pages, its blue gone to the colour of old ink and its shape kept to the last petal.",
  "comfort": "Taken out on a bad evening, it is proof that the shelf was blue once and will be again after rain.",
  "given": "{p0} unfolded a paper and gave {p1} the gentian that was in it, and did not say which morning it was from."},
 {"card": "find", "id": "giggle-cap", "name": "Giggle Cap", "floor": 3, "group": "mushroom", "zones": ["rootway"],
  "when": {"weather": null, "after": "rain", "hours": null, "run": null}, "rarity": "uncommon", "rule": {"kind": "lifts-table", "amount": null},
  "describe": "A small tan mushroom with a dimple in the middle of its cap, up on the undersides of the Rootway's roots the morning after rain. One in a pot, and the whole table is in good spirits before the bowls are empty.",
  "lookalike": {"id": "gloom-cap", "name": "Gloom Cap", "harm": "sours-table", "difficulty": 520,
                "untrained": "A small tan mushroom with a dimple in its cap, growing on the same roots.",
                "trained": "The Gloom Cap's stem is grey where it meets the root and its dimple still holds water at noon; a Giggle Cap's is dry by mid-morning.",
                "describe": "The Giggle Cap's double, a day older in the same hollows. A table that eats it finishes the meal in silence, each of them sure the others are tired of them."}},
 {"card": "fare", "id": "giggle-cap-fritters", "name": "Giggle Cap Fritters", "floor": 3, "form": "dish", "family": "fry", "station": "kitchen", "savour": "grain",
  "features": "giggle-cap", "with": [{"id": "flour", "group": null, "qty": 2}, {"id": "eggs", "group": null, "qty": 1}, {"id": "cooking-oil", "group": null, "qty": 1}],
  "rule": {"kind": "lifts-table", "amount": null},
  "describe": "Giggle Caps dipped whole in batter and fried until the dimple fills with crisp. They are made by the plateful because nobody stops at one, and by the second plate nobody remembers what the quarrel was."}]
```

### `taste` and `song`: what a creature will leave a fight for, and what a tavern sings

```ts
type Offer = { thing: string /* a find, a look-alike or a fare of this part, or an existing ingredient of this floor */, does: string /* §5 */, line: string /* told when it happens: {p0}, {creature}, {thing} */ };
type Taste = { card: "taste", creature: string /* §5 */, loves: Offer, hates: Offer, note: string /* the one sentence a naturalist would give a newcomer */ };
type Song  = { card: "song", id: string, name: string, floor: number, town: string /* a town or village */, mood: string /* §5 */,
               describe: string /* what it is about, and how a room takes it */, refrain: string /* the one line everyone joins in */ };
```

```json
[{"card": "taste", "creature": "frenzy-boar",
  "loves": {"thing": "big-apple", "does": "leaves-fight", "line": "{creature} stopped dead at the smell of {thing}, took it up in its jaws and trotted off with it, the fight forgotten."},
  "hates": {"thing": "grumble-radish", "does": "driven-off", "line": "{p0} held out {thing}, and {creature} swung wide of the smell of it and kept going."},
  "note": "A boar will leave anything for a Big Apple and will not come within a spear's length of a cut radish: throw the one ahead of it and keep the other in your hand."},
 {"card": "song", "id": "one-more-stair", "name": "One More Stair", "floor": 1, "town": "tolbana", "mood": "rousing",
  "describe": "A marching song with a verse for every floor anyone has stood on and room left for the ones nobody has. The Bell sings it the night before a raid without being asked.",
  "refrain": "One more stair, one more stair, and the sky on the other side."}]
```

### `moment`: a small discovery

```ts
type Moment = { card: "moment", id: string, name: string, floor: number, zones: string[] /* one or two */, during: string[] /* one to three activities, §5 */, when: When,
                notice: number /* how hard it is to notice */, rarity: "common" | "uncommon" | "rare", apt: { axis: string, end: "low" | "high" } | null /* who is apt to notice */,
                flavour: string, seen: string /* the sentence shown when it is found: what was there, with no person in it */, again: string /* seeing it a second time */,
                told: string /* said aloud to a friend: where and when, truthfully */, name_pattern: string | null /* if its first finder may name it: uses {finder} or {place} */,
                keepsake: string | null /* a keepsake of the same part */ };
```

```json
{"card": "moment", "id": "the-gentians-after-rain", "name": "The Gentians After Rain", "floor": 2, "zones": ["windcut-shelf"], "during": ["walk", "forage"],
 "when": {"weather": null, "after": "rain", "hours": [5, 10], "run": null}, "notice": 350, "rarity": "rare", "apt": {"axis": "curiosity", "end": "high"}, "flavour": "wonder",
 "seen": "The morning after rain, every crack along the inner wall of the shelf had a blue gentian open in it, and the dust that hides them the rest of the year lay wet on the path.",
 "again": "The gentians were out along the wall again, as blue as before and no longer a surprise.",
 "told": "Go up the Windcut Shelf the morning after it rains, early, and look at the wall and not the drop. The whole of it is blue.",
 "name_pattern": "{finder}'s Gentians", "keepsake": "pressed-gentian"}
```

### `technique`, `mishap` and `bout`: everyday work told as a fight is told

```ts
type Told = { verbs: string[] /* exactly two, third person past, taking the thing as their object: "lifted" */, line: string /* a sentence with {actor} and {thing} */ };
type Technique = { card: "technique", id: string, kind: string /* bout kind, §5 */, name: string /* what an onlooker would call it, lower case */,
                   known_as: string | null /* the word those who do it use; null if it has none */, answers: string[] /* one or two asks of its kind, §5 */,
                   spends: string /* a gauge of its kind, §5 */, describe: string, well: Told, late: Told, botched: Told };
type Mishap = { card: "mishap", id: string, kind: string, name: string /* the word: "scorched" */, term: string /* could follow "was" */, grades_lost: number,
                caught_by: string | null /* a technique of the same kind that undoes it if done at once */,
                lines: string[] /* exactly three: it coming on, as what was seen or smelled */, carried: string /* a clause the finished thing's own story keeps */ };
type Sign  = { cue: string /* an id; begins with the bout's `of` */, looks_like: string /* a noun phrase */, specificity: number /* 1, 2 or 3 */ };
type Phase = { name: string /* "the sear" */, signs: Sign[] /* exactly three, of specificity 1, 2 and 3 in that order: the phase turning */,
               asks: string /* what it wants of the person until then; an ask of the bout's kind */, strains: string /* a gauge of the kind */, mishap: string /* what mistiming it leaves */ };
type Bout  = { card: "bout", kind: string, of: string /* §5 */, name: string /* "a stew" */, describe: string /* what the contest is */, phases: Phase[] /* exactly three, in order */,
               false_sign: { phase: number /* 1-3: the phase whose first sign this is mistaken for */, gives_away: string /* a noun phrase: what a trained eye sees */,
                             is: string /* what is really happening */, asks: string /* the right answer; not that phase's */ },
               turn: string[] /* exactly two: the bout swinging back */, ends: string[] /* exactly five: how it ended at grades 1 to 5, §4 */ };
```

```json
[{"card": "technique", "id": "lift-off-the-heat", "kind": "cooking", "name": "lifting the pan off the heat", "known_as": "Lift Off", "answers": ["less-heat", "take-off"], "spends": "patience",
  "describe": "The pan comes a hand's height off the fire and waits there until what is in it stops shouting.",
  "well": {"verbs": ["lifted", "eased"], "line": "{actor} had {thing} off the heat a breath before it caught, and set it back when the hiss had dropped."},
  "late": {"verbs": ["snatched", "dragged"], "line": "{actor} got {thing} off the heat with the bottom already catching, and saved what was above it."},
  "botched": {"verbs": ["abandoned", "chilled"], "line": "{actor} pulled {thing} off the heat far too soon and stood holding it while it went cold."}},
 {"card": "mishap", "id": "scorched", "kind": "cooking", "name": "scorched", "term": "scorched at the bottom", "grades_lost": 1, "caught_by": "lift-off-the-heat",
  "lines": ["A bitter smell came up from under {thing}, and {actor} knew before looking.", "{thing} had caught on the bottom while {actor} was watching something else.",
            "{actor.their} spoon met something at the bottom of {thing} that did not move."],
  "carried": "scorched at the bottom and served from the top"},
 {"card": "bout", "kind": "cooking", "of": "stew", "name": "a stew",
  "describe": "Meat browned hard, then left for hours in liquid that barely moves, then left alone once more off the fire: three chances to lose patience.",
  "phases": [
   {"name": "the sear", "asks": "leave-alone", "strains": "patience", "mishap": "scorched",
    "signs": [{"cue": "stew-fat-shimmering", "looks_like": "the fat in the pot beginning to shimmer", "specificity": 1},
              {"cue": "stew-meat-releasing", "looks_like": "the first piece of meat coming away from the iron by itself", "specificity": 2},
              {"cue": "stew-crust-nut-brown", "looks_like": "a nut-brown crust and a smell like toasted bread", "specificity": 3}]},
   {"name": "the simmer", "asks": "less-heat", "strains": "heat", "mishap": "split",
    "signs": [{"cue": "stew-surface-trembling", "looks_like": "the surface of the pot trembling", "specificity": 1},
              {"cue": "stew-edge-bubble", "looks_like": "one bubble breaking at the edge every breath or two", "specificity": 2},
              {"cue": "stew-fat-in-beads", "looks_like": "the fat standing in clear beads on a broth that has not clouded", "specificity": 3}]},
   {"name": "the rest", "asks": "take-off", "strains": "moisture", "mishap": "flat",
    "signs": [{"cue": "stew-steam-thinning", "looks_like": "the steam over the pot thinning", "specificity": 1},
              {"cue": "stew-spoon-coated", "looks_like": "the broth coating the back of a spoon", "specificity": 2},
              {"cue": "stew-meat-parting", "looks_like": "the meat parting under the spoon's own weight", "specificity": 3}]}],
  "false_sign": {"phase": 2, "gives_away": "bubbles rising from one spot only, over the hottest part of the fire",
                 "is": "One corner of the pot is boiling hard while the rest is cold: it wants moving, not less fire.", "asks": "stir"},
  "turn": ["{actor} had let {thing} get away, and brought it back with the next thing {actor.they} did.", "For a moment {thing} could have gone either way, and {actor} chose right."],
  "ends": ["{thing} came off the fire grey and tired, and was eaten because it was there.", "{thing} was a stew: hot, brown and nothing to remember.",
           "{thing} came out good, the meat giving way and the broth worth the bread.", "{thing} came out better than {actor} had any right to expect, and the pot was scraped.",
           "{actor} set down {thing} and the table went quiet over it: a stew people would describe to strangers."]}]
```

### `line`: how the chronicle and a life story tell it

```ts
type Line = { card: "line", id: string /* §6 */, significance: number, chronicle: string /* one sentence, as it happened: names its people as {p0} and {p1} */,
              life: string /* the same thing in one life's story: no subject, it is always that person */, many: string | null /* several in one life, told as one line */ };
```

```json
{"card": "line", "id": "moment-found", "significance": 150, "chronicle": "{p0} stopped at {loc} for {thing}, and stood there longer than the errand allowed.",
 "life": "Came on {thing} in {location}.", "many": "Came on {count} things worth stopping for, in {location}: {thing}."}
```

## 4. The bounds

All are checked. No text field is longer than 45 words. A field its shape calls a sentence,
a line or a clause is exactly one; a `describe` is one or two; what is said aloud is one or
two.

| Field | Bound |
|---|---|
| `when` | at most three of its four fields are set. `weather` and `after` are never both set. `after` `storm` is a handful of mornings in a run |
| `zones` (a moment's, a find's) | one or two towns, villages or wild zones of the card's floor (§5); never a labyrinth level or a boss room |
| `during` | `fish` only in a zone with a water; `view` only in a zone with a vista; a moment in a town or village is `during` `meal`, `outing`, `rest` or `work` and nothing else |
| `notice` | 100–900: 100–300 anyone who looks up; 400–600 takes an eye; 700–900 a naturalist's. A `rare` moment is not also above 700 |
| `rarity` | `common`: there most days its `when` holds. `uncommon`: about one such day in three. `rare`: a handful of days in a run |
| `name_pattern` | two to four words, with `{finder}` or `{place}` and one plain noun: "{finder}'s Gentians", "The {place} Fireflies" |
| a rule's `amount` | as its row in §5; `null` exactly where the row says none |
| `lookalike.difficulty` | 300–800: 300 a careful beginner tells them apart, 800 only a master does |
| a fare's `with` | one to three entries, `qty` 1–4, no ingredient twice; `savour` null unless `form` is `dish` |
| `grades_lost` | 1, or 2 for the one mishap of each kind that ruins the work |
| `levels` | five, none an existing lifestyle's name (§5), the third the way's own name |
| `significance` | 100–600 in steps of 50. A first in the world 500–600; a first in one life 150–300; a kept ritual 150; a look-alike served 400. For scale, lines that exist: a fine meal 150, a view found 300, a first of a fish 300, a way of living earned 400, a hidden water found 500, a named fish landed 800 |

A bout's five `ends` are its grades, and mean:

| Kind | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| `cooking` | poor | plain | good | excellent | superb |
| `line` | the line parted | lost after a long fight | landed, at a cost in tackle or hours | landed clean | landed as if it had been agreed |
| `plant` | spoiled, or the wrong thing taken | taken bruised | taken sound | taken prime | taken perfect, and the plant left to bear again |
| `table` | laughed at or shown the door | worse off than before | fair | well done | talked of afterwards |

## 5. What already exists

Refer to all of it by id and define none of it again. An id is the thing's name in lower
case with every run of other characters one hyphen (`illfang-s-chamber` for Illfang's
Chamber), and a name is its id with spaces and capitals unless given. Your new ids are
made the same way from their names and must be none of the ids below.

### Closed lists

| List | Values |
|---|---|
| flavour | `wonder` `stillness` `delight` `appetite` `resolve` `craft` |
| activity (`during`) | `walk` (on the road, or the pastime `walk-to-view`), `forage`, `fish`, `outing` (two people who agreed to meet), `meal` (`meal-out`, `eating-together`, `cooking-at-home`), `view` (sitting at a vista at its hour), `rest` (`nap-in-grass`, `bath`, `evening-in`, `reading`), `work` (a craft at its station, `tending-plot`, `market-browsing`) |
| weather | `clear` `overcast` `rain` `fog` `snow` `wind` `heat`; a floor has only those its section gives |
| `after` (the day before) | `rain` `fog` `snow` `heat` `storm` (rain on the heels of wind or of more rain) |
| `run` | `first-month` (the first thirty days of a world), `after-first-month`, `floor-cleared` (once the floor's boss has fallen), `odd-weeks`, `even-weeks` (for what moves from week to week) |
| look-alike `harm` | `sours-table` (everyone who shared it leaves `worn-down`), `sickens` (`food-poisoned`), `sleepless`, `jitters` (`jittery`), `hangover` (`hungover` with no drink taken), `dulls-notice` (walks past everything for a day), `nothing` (it does nothing at all, and was paid or walked for) |
| a creature's `does` | for what it loves: `leaves-fight` (takes it and goes), `stops-to-eat` (stands eating while the party leaves or closes). For what it hates: `driven-off` (will not come near it), `enraged` (goes for whoever holds it) |
| song `mood` | `rousing` `tender` `comic` `mournful` |
| ground (what a zone is underfoot and overhead; what you write of a zone agrees with it) | `open` `wooded` `narrow` `overlooked` `loose-footing` `dark` `deep-water` `heights` |
| food group | `greens` `mushroom` `fruit` `spice` `grain` `dairy` `sweet` `red-meat` `fowl` `fish` |
| savour | `fish` `red-meat` `greens` `sweet` `grain` `dairy` |
| fare `family` / `station` | a dish: `stew` `roast` `bake` `fry` `preserve`, at a `kitchen` or a `campfire`. A drink: `brew`, at a `kitchen`, a `still` or a `cellar`; every drink here is soft. A remedy: `brew` or `preserve`, at a `still` or a `kitchen` |
| bout kind, and its `of` | `cooking`: `stew` `roast` `bake` `fry` `brew` `preserve`. `line`: a named fish (below). `plant`: `ripeness` (ripe, or a day early), `look-alike` (the true cap or its double), `hazard` (what stings, cuts or poisons the hand that takes it). `table`: `haggle` `song` `toast` |
| gauge, by bout kind | `cooking`: `heat` `moisture` `patience`. `line`: `line` `strain` `nerve`. `plant`: `care` `daylight` `nerve`. `table`: `goodwill` `standing` `nerve` |
| ask, by bout kind | `cooking`: `more-heat` `less-heat` `stir` `leave-alone` `add` `take-off`. `line`: `give-line` `hold` `turn` `strike`. `plant`: `wait` `take-now` `leave-it` `handle-gently`. `table`: `press` `give-way` `hold-ground` `change-tack` |

**Rule kinds.** One rule a thing, and none of them helps in a fight.

| Kind | What it does | `amount` |
|---|---|---|
| `fills-more` | fills as that many meals, and takes that many places in a pack | 2–3 |
| `no-kitchen` | eaten as it is, anywhere, as good as cooked; welcome as a gift to anyone | none |
| `sound-sleep` | whoever takes it sleeps soundly wherever they lie down, a hard floor included | none |
| `ends-hangover` | ends `hungover` at once; nobody enjoys it | none |
| `gives-light` | a handful lights a `dark` place for that many minutes | 30–120 |
| `steadies-nerve` | stress falls away and stays down for that many minutes | 120–480 |
| `lifts-table` | everyone who shares it leaves `in-good-spirits` | none |
| `grade-gentler` | what is cooked with it comes out one grade better than the cook earned | none |
| `warms` | leaves `warmed-through`, and cold and wet do not wear on the eater, for that many minutes | 120–360 |
| `wakes` | alert as from coffee for that many minutes, with no unsteady second cup | 120–240 |
| `eases-homesick` | ends `homesick` for whoever eats it | none |
| `settles-stomach` | ends `food-poisoned` | none |
| `sharpens-notice` | the eater notices more (moments, finds, look-alikes) for that many minutes | 120–360 |
| `loosens-tongue` | whoever eats it says one thing they meant to keep, as the drunk do, with no bad morning | none |
| `keeps-walking` | tiredness holds off on the road for that many minutes | 120–360 |

**Placeholders.** A text field uses only its own row's, in braces.

| Fields | May use |
|---|---|
| a line's `chronicle`; a ritual's `lines` and `spoiled` | `{p0}` who did it, `{p1}` the other person, `{loc}` the place, `{thing}` (as §6 says for the line), `{creature}`, `{value}` col, `{trait}` |
| a line's `life` and `many`; a way's `reached` and `faded` | `{location}`, `{other}`, `{thing}`, `{creature}`, `{value}`, `{trait}`; in `many` also `{count}` (how many) and `{times}` ("twice", "four times"), where `{thing}` and `{other}` stand for all of them as a row |
| a gift's `right` and `wrong`; a keepsake's `given` | `{p0}` the giver, `{p1}` the receiver, and for a gift `{thing}` |
| an offer's `line` | `{p0}`, `{creature}`, `{thing}` |
| everything in a technique, a mishap and a bout | `{actor}` with `{actor.they}` `{actor.them}` `{actor.their}` `{actor.themself}`, `{thing}` ("the stew", "the Old King", "the cap"), and in a `table` bout `{other}` (a trader, or "the room") |
| `name_pattern` / a ritual's `names` / `invite` | `{finder}` `{place}` / `{owner}` `{place}` / `{loc}` |
| every other field | none |

**Temperament.** Seven axes, each with five words toward its low end and five toward its
high: `boldness` (Wary, Cautious, Timid, Fearful, Craven / Bold, Brave, Daring, Fearless,
Audacious); `ambition` (Content, Easygoing, Unhurried, Unambitious, Complacent / Purposeful,
Ambitious, Driven, Relentless, Consumed); `curiosity` (Settled, Conventional, Uninquiring,
Habit-bound, Incurious / Interested, Inquisitive, Curious, Exploring, Restless);
`sociability` (Reserved, Private, Solitary, Withdrawn, Reclusive / Companionable, Sociable,
Gregarious, Outgoing, Crowd-seeking); `loyalty` (Changeable, Fickle, Flighty, Unreliable,
Mercurial / Reliable, Steady, Steadfast, Loyal, Unyielding); `greed` (Generous, Open-handed,
Free-giving, Selfless, Prodigal / Careful, Possessive, Grasping, Avaricious, Miserly);
`longing`, for the life left in Japan (Present, Settled, At Home Here, Rooted, Reconciled /
Nostalgic, Homesick, Longing, Yearning, Haunted).

**Ways of living that exist**, each earned by time at one pastime, whose names your level
words must not repeat: Angler, Tavern regular, Bath regular, Field napper, Sparring hand,
Dice regular, Walker, Reader, Table companion, Homebody, Gardener, Home cook, Market
regular, Restaurant regular. **Pastimes**: `fishing` `meal-out` `evening-drinking` `bath`
`nap-in-grass` `sparring` `dice` `walk-to-view` `reading` `eating-together` `evening-in`
`tending-plot` `cooking-at-home` `market-browsing`.

**Conditions**, with the slot each fills (a new one in a slot replaces the old); Inspired
will fill `mood`. `meal`: `well-fed` `peckish` `hungry` `food-poisoned`. `drink`: `tipsy`
`drunk` `hungover`. `stimulant`: `alert` `jittery` `caffeine-withdrawal`. `mood`:
`in-good-spirits` `worn-down` `homesick` `grieving` `craving` `dice-craving` `broken-nerve`
`clean-and-rested` `warmed-through`. `sleep`: `slept-well` `slept-badly` `slept-rough`
`refreshed` `dosed` `sleepless`. No slot: the six savours (`fish-savour` and so on),
`steadied`, `salved`, `dressed`, `draught-sick`, `afraid`. A wound's own: `bleeding-out`,
`inflamed`, `fevered`, `septic`.

**Grades of food and drink**: poor, plain, good, excellent, superb.

**The shared larder**, on every floor. Staple ingredients: `flour` `rice` `barley`
`dried-red-beans` (grain), `salt` `cooking-oil` `vinegar` `coffee-beans` `tea-leaf` `hops`
`leaven` `black-pepper` (spice), `butter` `milk` `cream` (dairy), `eggs` (fowl), `sugar`
(sweet). Dishes: `black-bread` `barley-porridge` `boiled-eggs` `plain-stew`
`fish-on-a-stick` `butter-and-sugar-toast` `rice-balls` `tea-over-rice` `sweet-bean-buns`
`egg-fried-rice` `midwinter-cream-cake` `rice-cake-soup` `three-colour-dumplings`
`red-bean-rice`. Drinks: `warm-milk` `pressed-fruit-juice` `green-tea` `strong-black-tea`
`coffee` `milk-coffee` `chilled-barley-tea` `small-beer` `barley-ale` `rough-cider`
`table-wine`. Remedies and field tools: `herbal-draught` `strong-draught` `steeped-draught`
`linen-bandage` `field-medkit` `antidote` `quickening-tonic` `nerve-draught` `healing-salve`
`bone-knit-poultice` `sleeping-draught` `amber-cordial` `ovule-cordial` `smoke-pot`
`weighted-net` `fire-flask` `venom-phial` `queen-s-venom`.

**Named fish**, the six a `line` bout is `of`:

| Fish | Water, zone | What anglers know |
|---|---|---|
| `the-old-king-of-the-mere` | `the-mere`, `west-field` | A carp the size of a hall door with a notch out of its tail, in the deep middle; comes into the shallows on fog mornings. Has taken the line off every pole on that bank, and comes up afterwards to look at whoever lost him |
| `the-millrace-widow` | `the-millrace`, `tolbana` | A black-backed hen pike in the pool below the old mill's wheel, moving in the last dark before dawn. Every line that hooked her came back cut on the stones under the wheel |
| `broadback` | `the-wind-tarn`, `south-pasture` | An enormous pasture carp with a pale saddle where net cord once rubbed. Said to follow the first cattle shadow across the tarn; clear mornings |
| `copper-bell` | `bullbous-stone-basin`, `bullbous-den` | A deep bronze burbot with an almost white lower jaw, under the overhang of a basin roofed by the mesa; windy nights. A stone knocked in brings one hollow splash |
| `rootfather` | `fallen-beech-reach`, `south-mistwood` | A vast barbel with a branch fork wedged for good behind its head, in the lane under a fallen beech; fog before dawn |
| `needle-rain` | `moonroot-black-pool`, `moonroot-grove` | A narrow silver fish whose long dorsal rays touch the surface before its back does, leaving a row of rings with no drops falling; rain at dawn |

### Floor 1: grassland, woods and kobold ruins

Mild and green, with soft rain off the hills, river fog on still mornings and a few days of
thin snow at midwinter. Weather, in days of a thousand: `clear` 380, `overcast` 260, `rain`
210, `fog` 90, `wind` 40, `snow` 20. This floor's zones have no ground recorded.

| Zone | Kind | What is there |
|---|---|---|
| `town-of-beginnings` | town | Where everyone starts and many never leave the walls. A fountain square; the tavern The Silver Shoal, long, low and loud at noon; a bathhouse |
| `west-field` | field | Open grass to the edge of the floor. The water `the-mere`, a wide reedy lake where boars come to drink. The vista `the-rim`, best at dusk: a low wall and past it only sky, with the cloud tops far below. Watercress at the margin, hares along the hedges |
| `horunka` | village | A forest village: six tables, a stew pot that never comes off the fire, a cider cask. The water `horunka-pond`, green at the edges, fished by children with bent pins |
| `horunka-forest` | field | Oak wood. Brown caps in the leaf litter, bee trees, crab apples where the wood meets the village fields |
| `hidden-hollow` | field, hidden | Found only by searching. The water `the-amber-pool` under a root wall, spring-fed, clear to the bottom and cold in any season |
| `east-hills` | field | Grass hills with stones, on the road to Tolbana. Hill thyme between the stones. The vista `the-beacon-stone`, best in fog: a leaning grey stone above valleys filled white |
| `tolbana` | town | The labyrinth town. The inn The Bell, three floors under a bell turret, where raids are argued out; the water `the-millrace`, fished from inside the walls; dairy farms at the edge |

- **Creatures with tastes to write**: `frenzy-boar` (beast; `west-field`), `dire-wolf`
  (beast; `west-field`, `horunka-forest`), `hill-wolf` (beast; `east-hills`),
  `little-nepent` and `flowering-nepent` (plant; `horunka-forest`),
  `thornback-wasp` (insect; `east-hills`), `warren-burrower` (beast; `hidden-hollow`).
- **Ingredients**: `boar-loin` `wolf-haunch` `field-hare` `mutton` (red-meat),
  `nepent-shoots` `hill-thyme` `watercress` (greens), `brown-cap-mushroom` (mushroom),
  `wild-honey` (sweet), `crab-apples` (fruit).
- **Dishes**: `hunter-s-stew` `mutton-pie` `sardines-on-toast` `black-bread-with-cream`
  `boar-skewers` `grilled-rainbow-trout-with-herb-butter` `eel-over-rice`
  `fisherman-s-chowder` `mushroom-soup` `honey-cakes` `salt-baked-koi`
  `salt-salmon-and-rice` `poached-glass-pike-with-cress` `the-old-king-served-whole`.
  **Drinks**: `horunka-cider` `tolbana-black-ale` `honey-milk` `hill-tea` `forest-mead`
  `old-mill-clear`.

### Floor 2, The Table Mountains: table mountains and highland pasture

Dry, windy, warm by day: the mesa tops bake in the afternoon while a steady crosswind takes
the warmth from anyone who stops walking. Cattle everywhere, so milk, cream and beef are
plentiful. Weather: `clear` 470, `wind` 320, `overcast` 140, `rain` 50, `heat` 20.

| Zone | Kind | Ground | What is there |
|---|---|---|---|
| `urbus` | town | | A town hollowed into the crown of a broad mesa. The tavern The Tremble Table, where shortcake is carried down one plate at a time; a bathhouse |
| `taran` | village | | A stockaded herding village. The Leek Hearth, long benches after the count |
| `south-pasture` | field | `open` | Knee-high yellow grass to a shallow tarn, `the-wind-tarn`, with no tree to break the wind. Wild leek and rye. The vista `the-herd-shadow`, best in late afternoon: cattle shadows reaching farther than the animals |
| `windcut-shelf` | field | `narrow` `heights` | A ledge two carts wide, the mesa wall on one side and four hundred feet of air on the other; dust blows straight across. Juniper flat to the rock. The vista `the-cut-shelf`, best when clear: one striped mesa behind another |
| `redstone-gully` | field | `narrow` `loose-footing` | A dry cut floored with loose red stone, walls that throw back heat. The water `redstone-spring-pool` at its narrow end; rock cress in the damp |
| `north-table` | field | `open` `overlooked` | Broad grazing under the labyrinth mesa, a long drop at its rim. Clover; puffballs after rain |
| `hornet-cave` | field, a cave | `dark` `narrow` | A shallow limestone hollow papered with hornet nests that warm the air; the hum is heard before the mouth is seen |
| `bullbous-den` | field, hidden | `open` `loose-footing` | A trampled hollow behind a split boulder. The water `bullbous-stone-basin`, reached by a crawl under a tipped slab |

- **Creatures with tastes to write**: `rocky-cow` (beast, ox; `south-pasture`),
  `trembling-ox` (beast, ox; `south-pasture`, `windcut-shelf`, `bullbous-den`), `mesa-goat`
  (beast; `windcut-shelf`, `bullbous-den`), `windwasp` (insect; `south-pasture`,
  `windcut-shelf`), `jagged-worm` (serpent; `redstone-gully`), `redstone-burrower` (beast;
  `redstone-gully`), `storm-hornet` (insect; `north-table`, `hornet-cave`), `crag-bull`
  (beast, ox; `north-table`, `bullbous-den`), `lapis-winder` (serpent; the labyrinth only).
- **Ingredients**: `ox-shin` `mesa-goat-flank` `redstone-belly-strip` (red-meat),
  `highland-leek` `rock-cress` `white-clover-tips` (greens), `mesa-juniper-berry` (spice),
  `puffball-buttons` (mushroom), `wild-rye-heads` (grain), `tremble-cream` (dairy).
- **Dishes**: `herder-s-milk-stew` `cress-rubbed-goat` `red-belly-and-rye`
  `tarn-fish-griddle` `gully-fish-dumplings` `tarn-and-spring-chowder`
  `hookjaw-and-slate-roast` `the-herdsmen-s-long-table` `clover-and-puffball-broth`
  `tremble-shortcake` `mesa-beef-bowl` `salted-curd-and-grubs` `taran-leek-pie`
  `windcut-rye-cakes`. **Drinks**: `urbus-cream-tea` `taran-clover-milk`
  `juniper-small-beer` `pasture-mead` `rye-water`. **Remedies and field tools**:
  `highland-draught` `cress-draught` `strong-cress-draught` `sting-salve` `wind-tonic`
  `rye-field-bind` `mesa-slow-draught` `hornet-smoke` `windwasp-snare`.

### Floor 3, The Wavering Mists: a great misty forest

Cool, wet and still: mist collects beneath the great branches and drips long after the rain
above them has stopped. Forest elves and dark elves patrol the same paths. Weather: `fog`
380, `rain` 300, `overcast` 240, `clear` 60, `wind` 20.

| Zone | Kind | Ground | What is there |
|---|---|---|---|
| `zumfut` | town | | A walled town built through three enormous hollow trees. The tavern The Beech Pot, wet cloaks hung round the chestnut pot; a bathhouse |
| `dessel` | village | | A damp logging village at the edge of the northern roots. The Rowan Window. The water `dessel-root-run`, threading living roots into a washing basin |
| `south-mistwood` | field | `wooded` `dark` | Pale trunks that vanish after twenty paces in standing fog; beech mast slick underfoot. The water `fallen-beech-reach`. Chestnuts. The vista `the-pale-trunk-clearing`, best in fog: white trunks like a row of unfinished pillars |
| `rootway` | field | `wooded` `loose-footing` | Roots thick as walls that bridge black hollows of fern; velvet mushrooms pale the undersides where light never falls straight |
| `elf-frontier` | field | `wooded` `narrow` | Notched trunks and cold camp rings where the two patrols cross. Rowan. The vista `the-frontier-rain-gap`, best in rain: one bright shaft of rain through the only gap in the canopy |
| `spider-glade` | field | `dark` `narrow` | A clearing roofed in old grey web that deadens every step; nettles at the edges, and no bird calls |
| `queen-spider-cave` | field, a cave | `dark` `narrow` | Low passages divided by hanging web sheets, each chamber warmer than the last |
| `moonroot-grove` | field, hidden | `wooded` `dark` | Silver-barked trees ringing a black pool, `moonroot-black-pool`, behind a false wall of roots, where the fog thins. Beech nuts lie untouched in the moss |

- **Creatures with tastes to write**: `fog-bat` (bat; `south-mistwood`), `mist-wolf` (beast;
  `south-mistwood`, `rootway`), `greyback-wolf` (beast; `rootway`, `elf-frontier`),
  `walking-sapling` (plant; `rootway`), `glassweb-spider` and `brood-spider` (spider;
  `spider-glade`, `queen-spider-cave`), `ironbark-treant` (plant; `spider-glade`,
  `moonroot-grove`), `hollow-warden` (plant; `moonroot-grove`), `mist-moth` (insect; the
  labyrinth only).
- **Ingredients**: `mist-wolf-rib` (red-meat), `fog-bat-breast` (fowl),
  `brood-spider-leg-meat` (fish), `forest-chestnut` `beech-nut` `dessel-acorn-meal` (grain),
  `velvet-mushroom` (mushroom), `rowan-fruit` (fruit), `fern-crozier` `rain-nettle` (greens).
- **Dishes**: `wolf-ribs-with-chestnuts` `bat-breast-with-rowan` `spider-leg-cream-pan`
  `beech-reach-fish-loaf` `root-run-fry` `forest-three-fish-pot`
  `char-and-barbel-under-leaves` `the-beech-feast` `nettle-root-broth` `rowan-nut-tart`
  `dessel-mushroom-noodles` `forest-dumpling-skewers` `zumfut-chestnut-supper`
  `dessel-rowan-milk-cakes`. **Drinks**: `zumfut-nut-ale` `dessel-rowan-cup`
  `beech-milk-tea` `rowan-cellar-wine` `warm-chestnut-milk`. **Remedies and field tools**:
  `mist-draught` `rain-nettle-draught` `strong-rain-nettle-draught` `antivenom-paste`
  `clear-sight-tonic` `mistwood-draught` `spiderweb-dressing` `mist-snare-net`
  `fog-veil-pot`.

Kobolds, bull-men, elves and the five bosses have no tastes: nobody buys off a sentry with
fruit.

## 6. What to write

Six parts, in this order, so that a later part names only ids of §5 and of the parts before
it. Inside a part, write the kinds in the order of its table. The counts are exact, and
each includes the example of §3 where one is named.

### `whimsy-life`: 29 cards

| Card | How many | Notes |
|---|---|---|
| `inspiration` | 6 | One for each flavour; `resolve` is the example. `lifts` says what §1 says the flavour lifts |
| `way-of-life` | 5 | `cultured` (grows from breadth across the whole journal), `naturalist` (the example: plants known, creatures' tastes learned, moments of weather), `gourmand` (dishes and drinks tasted), `rambler` (views sat at and moments by place), `collector` (keepsakes held) |
| `ritual` | 4 | `picnic` (the example), `stargazing` (a clear night, out of town), `pressing-flowers` (it makes a keepsake of a walk), `naming`. A naming's six `names` are two for a weapon, two for a fishing rod and two for a home: "{owner}'s Long Wait", "The {place} Answer". Nobody names an animal |
| `gift` | 14 | One for each end of the seven axes; `boldness` `low` is the example. Every rule kind is in some card's `welcomes`; `keepsake` is in at least two and in at least one card's `slights` |

### `whimsy-floor-01`: 64 cards

| Card | How many | Notes |
|---|---|---|
| `keepsake` | 8 | Each is the `keepsake` of exactly one moment of this part |
| `find` | 12 | 5 `common`, 5 `uncommon`, 2 `rare`. Four have a look-alike. At least four food groups, and no rule kind more than twice. Among them, as the plan names them: `big-apple` (`fills-more`, 2), `grumble-radish` (`ends-hangover`), `sleepy-pear` (`sound-sleep`), `thunder-plum` (`steadies-nerve`; `after` `storm`, in the morning) |
| `fare` | 10 | 5 dishes of at least four families, 3 drinks, 2 remedies. Between them they feature at least eight different finds, and each uses an ingredient of this floor or a staple |
| `taste` | 7 | One for each creature §5 lists for the floor; `frenzy-boar` is the example. At least five `loves` name a find of this part; no thing is loved by more than two creatures; at least two `stops-to-eat` and at least one `enraged` |
| `song` | 3 | One for each town and village (`one-more-stair`, the example, is Tolbana's), of three different moods |
| `moment` | 24 | As below |

**A floor's 24 moments.** A world runs some twenty weeks and a person who wanders should
come on about three new moments a week: sixty firsts in a life. A floor has six to eight
places a walk can end and four weathers that come often, so 24 a floor (72 in all) gives
each place three or four that differ by weather and hour, and nobody runs out. Each floor's
24 are, exactly: 10 `common`, 9 `uncommon`, 5 `rare`; six to eight with a `name_pattern`;
eight with a `keepsake`. And at least:

- three in each wild zone that is neither hidden nor a cave; one or two in each hidden zone;
  at most one in a cave; four to six in towns and villages, at least one in each;
- two for each weather the floor has on fifty days of a thousand or more, one for its
  rarest weather, and six whose `when` is four nulls;
- four at night (`hours` wholly between 20 and 4), two `after` `rain`, and no more than one
  `after` `storm`;
- three of each flavour and no more than six of any; two of each activity; one `during`
  `view` in each zone that has a vista, and two `during` `fish`;
- twelve with an `apt`, every axis at least once on the floor.

One moment a floor is a place nobody has found, in its hidden zone: on floor 2, a hot
spring. Somewhere among the 72 are fireflies on a warm clear night, mushrooms the morning
after rain, and a bloom that moves from week to week.

### `whimsy-floor-02`: 66 cards

As `whimsy-floor-01`, with 9 `taste`: 8 `keepsake` (`pressed-gentian` is the example), 12
`find`, 10 `fare`, 9 `taste`, 3 `song`, 24 `moment` (`the-gentians-after-rain` is the
example). Among the finds: `moon-milk` (`grade-gentler`; group `dairy`; drawn from the herd
on `south-pasture` at night, the one find a pasture's cattle give). Two songs are Urbus's
and one Taran's. `lapis-winder` is met only in the labyrinth, so what it loves is carried
there.

### `whimsy-floor-03`: 66 cards

As `whimsy-floor-02`. Among the finds: `giggle-cap` with its `gloom-cap` (the example),
`peeled-chestnut` (`no-kitchen`) and `lantern-berry` (`gives-light`, 60).
`giggle-cap-fritters` is one of the five dishes. Two songs are Zumfut's and one Dessel's.
Across the three floors every rule kind and every look-alike `harm` is used at least once.

### `whimsy-bouts`: 57 cards

| Card | How many | Notes |
|---|---|---|
| `technique` | 24 | `cooking` 8: `lift-off-the-heat` (the example) and seven more, four of them known as "Fold", "Baste", "Rest" and "Season to Taste". `line` 5, among them giving line, the strike and turning the fish. `plant` 4. `table` 7: two a haggler uses, two a singer, two whoever gives a toast, and one any of them might. Every ask of a kind is in the `answers` of at least one technique of that kind |
| `mishap` | 15 | `cooking` 6: `scorched` (the example), `split`, `flat` and three more. `line` 3, one of them `line-fouled`. `plant` 3, one of them `bruised-stem`. `table` 3. One of each kind has `grades_lost` 2. Every mishap is some phase's `mishap` |
| `bout` | 18 | `cooking` 6, one for each family (`stew` is the example). `line` 6, one for each named fish of §5. `plant` 3 and `table` 3, one for each `of` |

A bout's three phases ask three different things, strain at least two gauges and are named
as those who do the work name them: "the sear", "the first run", "the long middle". A
named fish's phases are what that fish does (a run, a dive, a sulk under a log) in its own
water, by what §5 says anglers know of it. A sign's `cue` is unique in the document. No two
bouts share a phase name, and no two signs a `looks_like`.

### `whimsy-lines`: 40 cards

One `line` for each id below, under exactly that id. `{thing}` is what the last column
says. `{p1}` is in a line only where the middle column names a second person, and
`{creature}` only in the four lines about one. `many` is null for `moment-named`,
`way-reached`, `way-faded` and `thing-named`, and written for every other. A named fish
landed or lost already has its lines: write none.

| Id | What happened | `{thing}` |
|---|---|---|
| `moment-found` | someone came on a moment for the first time in their life (the example) | the moment |
| `moment-first` | someone was the first in the world to find it | the moment |
| `moment-named` | its first finder named it | the name given |
| `moment-told` | `{p0}` told `{p1}` where and when | the moment |
| `moment-sold` | `{p0}` sold `{p1}` the where and when for `{value}` col | the moment |
| `moment-shared` | an outing of `{p0}` and `{p1}` ended at one | the moment |
| `keepsake-kept` | a moment left its finder a keepsake | the keepsake |
| `keepsake-given` | `{p0}` gave `{p1}` a keepsake | the keepsake |
| `keepsake-comfort` | on a bad day someone took a keepsake down from the shelf | the keepsake |
| `first-taste` | a dish or drink of this request tasted for the first time | the fare |
| `first-song` | a song heard for the first time | the song |
| `way-reached` | a level of a way of life reached; `{trait}` is its word | not used |
| `way-faded` | a level lost by neglect; `{trait}` is its word | not used |
| `find-first` | someone was the first in the world to gather a find | the find |
| `find-known` | someone learned to know a find on sight | the find |
| `look-alike-taken` | someone gathered or ate the look-alike for the true thing | the look-alike |
| `look-alike-served` | `{p0}` cooked it and served it to `{p1}` | the look-alike |
| `look-alike-spotted` | someone told the two apart and left it where it grew | the look-alike |
| `treat-taken` | a `{creature}` took what `{p0}` threw, and the fight ended or paused | the treat |
| `treat-wasted` | `{p0}` threw a `{creature}` something it does not care for | the treat |
| `creature-driven-off` | a `{creature}` would not come near what `{p0}` held | what was held |
| `creature-enraged` | a `{creature}` went for `{p0}`, who held what it cannot stand | what was held |
| `dish-bout-fine` | a kept cooking bout ended excellent or superb | the dish |
| `dish-bout-saved` | a mishap in a kept cooking bout was caught in time | the dish |
| `dish-bout-ruined` | a kept cooking bout ended poor | the dish |
| `plant-read-true` | a delicate or dangerous thing was gathered clean | the find |
| `plant-misread` | it was taken a day early or bruised, or it hurt its gatherer | the find |
| `haggle-won` | `{p0}` got `{value}` col the better of `{p1}` | the goods |
| `haggle-lost` | `{p0}` came `{value}` col the worse out of it with `{p1}` | the goods |
| `song-held-room` | `{p0}` sang at a tavern and the room stayed with it | the song |
| `song-lost-room` | `{p0}` sang at a tavern and lost the room | the song |
| `toast-landed` | `{p0}` gave a toast at a feast | the feast day |
| `toast-fell-flat` | `{p0}` gave a toast at a feast, and it was not the one wanted | the feast day |
| `picnic` | `{p0}` and `{p1}` kept a picnic | the dish carried |
| `picnic-spoiled` | `{p0}` and `{p1}` had one go wrong | the dish carried |
| `stargazing` | `{p0}` spent a clear night looking up | not used |
| `flowers-pressed` | someone pressed what a walk gave them | the keepsake made |
| `thing-named` | `{p0}` gave a weapon, a rod or a home a name | the name given |
| `gift-welcome` | `{p0}` gave `{p1}` the right thing | the gift |
| `gift-unwelcome` | `{p0}` gave `{p1}` the wrong thing | the gift |

### What makes these cards good

- **A moment is one place at one time.** Its `seen` could be nowhere else on the floor, and
  its `told` is directions a friend could follow. The rare ones are rare by weather and
  hour, not by being stranger.
- **A thing's name is its rule.** Hearing "Sleepy Pear", a child knows what it does. The
  describe says where it grows and the one thing, and nothing else.
- **A look-alike is honest.** Both grow where the card says, the untrained eye is given
  nothing to go on, and the trained eye is given one checkable thing.
- **A taste fits the animal.** What it loves is something of its own floor that such a
  creature would want, and its `note` is advice someone could act on in a field.
- **A sign is something a cook, an angler or a singer would recognise**: the first could be
  several things, the second narrows it, the third is certain. The false sign is a mistake
  an honest beginner makes.
- **A line in a life story is short.** It will sit among forty others: no adjectives it
  can do without, and its `many` reads as naturally as its `life`.

## 7. The answer

- **One JSON document**, as a file named `whimsy.json`, and nothing else in it:
  `{"parts": [{"part": "whimsy-life", "cards": [ ... ]}, ... ]}`, with the six parts in the
  order of §6.
- Every card is an object with `"card": "<kind>"` and exactly the fields of its shape. No
  comments, no trailing commas, no extra fields, no `...`.
- A part holds only the kinds §6 lists for it.
- Beside the file, reply with one line for each part counting its cards by kind, and
  nothing more: no commentary, no design notes.

## 8. Before you answer, check

- The document parses, has six parts in order, and each part's count by kind is §6's: 29,
  64, 66, 66, 57, 40, which is 322. The fourteen examples of §3 are in it unchanged.
- Every id is lower-case words joined by hyphens, and a keepsake's, a find's, a
  look-alike's, a fare's, a song's, a moment's and a mishap's is its name spelled that way.
  Every new id, look-alikes and sign cues included, is unique in the document and is none
  of §5's.
- Every id a card refers to is in §5 or is defined in the same part or an earlier one, and
  is of the right kind: a moment's `keepsake`, a fare's `features`, an offer's `thing`, a
  mishap's `caught_by`, a phase's `mishap`, a bout's `of`.
- Every word from a closed list is spelled as §5 spells it, every number is within §4, and
  every rule's `amount` is as its row says. No weather is asked of a floor that lacks it.
- Every placeholder in a text field is one its row in §5 allows, and no text field is over
  45 words.
- Each floor's finds are 5, 5 and 2 by rarity with four look-alikes; its fares are 5, 3 and
  2 by form; its moments are 10, 9 and 5 by rarity and meet every "at least" of §6.
- Every keepsake is left by exactly one moment. Every listed creature has one `taste`, and
  no card gives a kobold, a bull-man, an elf or a boss one.
- Every `in_a_fight` but `resolve`'s is null, and no rule, moment or fare is said to help in
  a fight.
- Every bout has three phases whose signs are of specificity 1, 2 and 3 in that order, three
  different asks, mishaps of its own kind, a false sign whose ask differs from its phase's,
  two turns and five ends. Every ask has a technique that answers it and every mishap a
  phase that leaves it.
- The forty line ids are §6's, each once, with `many` null for exactly the four it names.
- No name is an invented word or a pun, and no creature anywhere is kept, tamed, named,
  fed by hand from day to day or brought along.
- No two descriptions could be swapped between their cards.
