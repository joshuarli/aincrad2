# Content roadmap

What the world is made of, how far along each floor is, and what is owed. This is the
one place for content status and plans. [CASTLE.md](CASTLE.md) stays the approved canon
the content may not contradict; [content-cardinal.md](content-cardinal.md) stays the
reference for the KDL compiler. Population qualification and difficulty belong to
[FRONTIER.md](FRONTIER.md), not here.

Status below was measured on 2026-10-08 from the tree, `a2-cardinal check-bridge` and
`a2-cardinal codex-gaps`. Rerun them rather than trusting this table.

## 1. Where the ten floors stand

`content/pack.kdl` builds floors 1 to 10. The bridge check passes: every world monster,
weapon, armor, remedy and field tool has a battle counterpart. Every item, place and
creature of every floor has its words. What is not finished is pictures, tuning and the
raid content listed below.

| | Floors 1–3 | Floors 4–10 |
|---|---|---|
| Ordinary creatures (`monster` declarations), plus field and floor bosses | floor 1: 12; floors 2–3: 13 each | 13 each |
| Labyrinth | floor 1 uses its location graph; floors 2–3 have three levels | three levels each |
| Towns, dwellings, lodgings, shelf, making, larder, waters, library, workshop, quests | yes | yes |
| Traps, hidden rooms and chance events (`dungeon.kdl`) | 11–14 traps, 3–4 rooms, 2–5 chance places | 12 traps, 4 rooms, 6–9 chance places each |
| Moments (`moments.kdl`, 24 each, keepsakes) | yes | yes |
| Whimsy larder (12 finds, 4 look-alikes, 10 fares, tastes) and its words | yes | yes |
| Boss-trophy weapons described; every creature has a sign | yes | yes |
| Icons (`icon` recipe lines) | all but the 30 whimsy things of each floor | none |
| Floor 1 only: briefing, stocks | yes | none |
| Floor book (`docs/floors/NN-*.md`) | yes | yes, plus the stratum sketch `01-10-stratum.md` |
| Calibrated against a population | tuned in the earlier three-floor stages; not rerun | no: built under the easy-candidate override, qualification pending |

The ten floor route graphs now use distinct circuits, hubs and branches with
compact boss approaches. Existing location identities, field gates, dungeon tiers
and discovery rules are preserved. [The measured layout record](tuning/compact-varied-floor-layouts-20261008.md)
contains current maps and before/after route costs; population judgment is pending.

### Measured gaps (`codex-gaps`: 1,242 unsaid)

- **Icons only: 1,151 items and 91 creatures.** Floors 1–3 lack icons for their 30 whimsy things each; floors 4–10
  lack all 114–116 items and all 13 creatures per floor. Icons are recipes over shared
  shapes and materials ([ICONS.md](ICONS.md)), so most of this is data, not drawing.
  The request for another agent is [content/ICON-PROMPT.md](content/ICON-PROMPT.md).
- A compile warning: the Ruin Kobold Trooper is level 2 in a Burrow Depths band of 3..3
  (`content/floors/1/world.kdl:108`). Floor 1 is being tuned, so it is left alone.
- Authored but unseen: the traps, rooms, moments and whimsy numbers of floors 4–10
  (trap difficulties, moment `notice`, hours and `days`) are eyeballed from floors 1–3 and not
  judged by a batch.

## 2. Roadmap

Ordered by what unblocks what. Each step ends with `check-bridge` clean and `codex-gaps`
no worse; behaviour changes are judged with `worldlab batch`, as AGENTS.md says.

**C0, housekeeping.** Done: the 13 boss-trophy weapons are described, the 14 creatures
have a sign, FRONTIER.md and ROADMAP.md no longer call floors 4–10 unbuilt. Open: the Ruin
Kobold band (floor 1 tuning).

**C1, icons.** Write recipes for the 1,242 things above, drawing new shapes only where
nothing existing reads (see [content/ICON-PROMPT.md](content/ICON-PROMPT.md)).

**C2, life on floors 4–10.** Done: 24 moments each, the whimsy larder with look-alikes,
fares, creature tastes and gifts, and their words. The same 24-moment/12-find shape as floors 1–3
means the report and the whimsy checks treat every floor alike.

**C3, the raid content.** Done for traps, hidden rooms and chance events on all ten floors. Open: elite kits and the
briefing and stock files that only floor 1 has; those move to the other floors when FRONTIER.md's
markets and briefings stage asks for them.

**C4, calibration.** Not content work, but it decides which content is wrong: run
`worldlab batch` over the ten floors and `battlelab sweep` on reference scenarios for
floors 2–10 (owed since the second floor). Fix content numbers from that, not from
reading.

**C5, floors 11 and above.** Written top-down from CASTLE.md, one stratum of ten at a
time (§3). Nothing above floor 10 is listed in `pack.kdl` until the floors below it
are calibrated (ROADMAP.md, breadth after depth).

## 3. How a floor is made

Floor book, then cards, then KDL.

1. **Stratum sketch** at `docs/floors/NN-NN-stratum.md`: a paragraph for each of the ten
   floors, settled before any book, because floors lean on neighbours (what falls from
   above, what the tower shows, trade both ways) and the stratum needs its quiet, feared
   and rich floors chosen.
2. **Floor book** at `docs/floors/NN-name.md`: the whole floor in prose, no numbers, no
   KDL. It answers CASTLE.md §3 and §9, and contains:
   - the country (ground and water, light, the one sound, the edge, what falls from
     above, the night, the day of the year, quiet or feared or rich or plain);
   - the places (towns and why each is where it is, open country, hidden places, waters,
     the levels of the tower);
   - who eats whom: the food web from what grows to what nothing hunts, naming every
     creature, fish and plant at least once, written before the entries;
   - what lives here: each creature's place, diet, predators, readable sign, way of
     fighting, lineage and what this country did to it; both bosses with the false story
     told about each; plants and fish, including the floor's one flower. Each creature
     entry closes with plain `Sign:` and `Eats:` lines (a program reads them; `Eats:` is
     names the book or a lower one names elsewhere);
   - what people make of it: materials and their sources, food, remedies, gear, library,
     rooms to live in;
   - a description of every thing a person can hold, the plain sword and the cheap dish
     as much as the trophy, in the standard of the Materials section of
     `docs/floors/01-town-of-beginnings.md`;
   - what the First Company left and what the floor has wrong about them;
   - what is left without a name.
3. **Cards or KDL** from the book. Large packs come as content cards (`content/cards/`,
   checked by `a2-cards check-cards`); the request is printed by `a2-cards pack-prompt`
   from `docs/content/pack-prompt.template.md`. Small passes go straight into KDL.

When writing a book, start from the floor's real country and trade (the "Built on"
column of CASTLE.md §4), take facts into your own notes and write from the notes, and
transpose: nothing keeps its real name. Grep earlier books before naming anything, so
no name is used twice in the castle and a lineage's branch agrees with its cousins. Floors
narrow as they climb (CASTLE.md law 5): a floor in the eighties holds a handful of
creatures and one hamlet.

Read the finished book once as a stranger, and ask:

- Could any sentence move to another floor's book and still be true? Then cut it or make
  it specific.
- Does everything come from somewhere (a hide from a named animal in a named place, a dish
  from what is caught or grown here)?
- Do two creatures fight or read alike? A family shares a body, not a script, and entries
  must not all share one sentence shape.
- Is the fortieth thing described as well as the fourth, and this book as full as the first
  of its stratum?
- Is anything here only because floors usually have one? Is there one thing someone would
  tell a friend about?

### Whimsy and ecology

The whimsy files of a floor (`whimsy-larder.kdl`, `moments.kdl`, `dungeon.kdl`) are read against the floor book:

- **A find must fit the floor's plant list.** A scarce floor (the fifth, the sixth) grows what its book says grows; new
  finds there come up only after rain, in cracks, seeps, graves, drill holes or the dark, and a treeless floor (the ninth) has no tree
  crops. A look-alike grows beside the thing it is mistaken for.
- **A creature's taste follows its diet.** What it loves is something in its `eats` line, or the meat or bait of what it
  hunts, or (for a moth, a gecko, a spider) the light its prey gathers at; a herbivore's loved plant is added to its
  `eats` line. What it hates is a strong smell (pepper, garlic, mint, thyme, horseradish, resin).
- **A floor carries a trace of the First Company and of what falls over its rim** in at least one moment, as its book says
  (the pale arch, the boat with no sail, the ninth figure in the block, the heap of keel offcuts, the eight notches, the
  cairn, the eight posts; chaff, flour, driftwood, spinners, hail, petals, wool).
- Three things a moment may not do: foretell, name a day of the year (`days` only gates when it first appears), or say what a
  floor has wrong about the company (the book says that; the moment shows only the thing).

### Food

A dish that `keeps` (dried, cured, hard-baked; `dish "Hardtack" { keeps #true }`) travels; any other dish is cooked
to be eaten at once and is lost when its sitting ends, so it is never found, dropped, paid or put in a store. No shop
stocks a dish of any kind and no creature, boss, quest or errand gives one; Cardinal refuses a table that does (the
one dish ever found is a `genuine` favourite, in a chest). Plain fare (a dish of the craft's own trade, common tier, difficulty no more than `plain-difficulty`)
asks no slotted craft. `larder/provisions.kdl` holds the plainest dishes and the food for the road; a new one needs
its item, dish, recipe and codex line like any dish.

#### What harms raw

An ingredient or a fish that harms eaten raw says so beside its other fields:
`raw-risk "violent-sickness" chance=400` (the condition it brings on, and the chance for a serving in
per mille; without `chance=` the pack's shared `raw-risk` stands) and, if cooking alone does not take the harm
out, `prepare "soak"`, `"boil"` or `"dress"`. A recipe for a dish or a drink that uses such a thing by name must
carry the same `step "boil"`, and a recipe that takes any ingredient of a group never takes one it does not prepare;
a cook who is not skilled enough fails the step, which spoils the batch and sickens the cook. Medicines and goods
that are not swallowed take no step. The sicknesses are `food-poisoned` (mild, six hours, a meal ends it),
`violent-sickness` (a day) and `poisoning` (two days); the last two have no slot, so a meal does not end them.
`docs/ingredient-judgement.tsv` holds the judgement of every ingredient and fish (safe raw, poisonous, or dangerous unless
prepared, and why); a new ingredient or fish is added to it, and its codex line says the reason if it is not safe.
A look-alike double (`find ... look-alike`) harms certainly, raw or in its dish, with its `harm=` condition; the fact
`ingredient-harm` is how a person comes to know it.

### Voice

Plain, concrete, a little austere, warm in small things. Say what is seen, heard and felt
underfoot ("a ledge two carts wide with the mesa wall on one side and four hundred feet of
air on the other", not "a perilous, breathtaking path").

- Plain fantasy: swords, spears, axes, armor; inns, farms, mills. No magic in people's
  hands, no guns, no machines, nothing modern. A creature may spit venom or breathe fire.
- Names are short and concrete: "Windcut Shelf", "The Dairy Loft", "Sting Salve". No jokes,
  puns, pop-culture references or modern idiom.
- **A description is true of one thing**: with another name in it, it would be false. It
  says where the thing is from.
- **It may remember and may not foretell**: one trace of the time behind it ("The handle
  is the third; the head is the first."), never what will happen.
- **No two creatures fight alike**: vary doctrine, group size, opening, behaviour when
  losing, and the part that matters. A `tell` is the one sentence a veteran would give a
  newcomer.
- Do not give a species an individual's blemish (a white patch on the left ear). Describe
  the kind.
- Nothing declares an outcome. Time is measured by what grew; nobody writes "long ago".
- Strange is allowed above floor 75; unexplained is not.
- Where the source novels establish something about a floor, use it; where silent, choose
  plainly and do not claim canon. Ids and names already in the tree outrank the source.

## 4. Documents

Folded into this file or into `WHIMSY.md`, and removed (git history keeps them):

- `campaign-content.md`: the floor-book brief, now §3.
- `docs/content/FRONTIER-EASY-CANDIDATE.md`: the 2026-10-07 easy-candidate record. Its
  level table is superseded by the exponential ten-floor level rebase (commit 9f79544);
  the current values live in the content and in `crates/base/src/calibration.rs`.
- `docs/content/FLOORS-4-10-PROMPT.md` and `WHIMSY-PROMPT.md`: answered one-shot card
  requests. Their answers are the card packs, which keep their own READMEs. The voice
  rules are in §3.
- `WHIMSY-W1.md` and `WHIMSY-CHECKS.md`: now sections of `WHIMSY.md`.

Kept, with their jobs:

| File | Job |
|---|---|
| `CASTLE.md` | approved canon for all hundred floors |
| `content-cardinal.md` | KDL compiler and pack reference |
| `ICONS.md` | icon design |
| `content/ICON-PROMPT.md` | self-contained request to draw and wire the remaining icons |
| `WHIMSY.md` | whimsy design, implementation and verification |
| `floors/` | one book per written floor, plus stratum sketches |
| `content/pack-prompt.template.md` | live input to `a2-cards pack-prompt` |
