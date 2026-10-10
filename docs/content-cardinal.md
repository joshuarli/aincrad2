# Content and Cardinal

**Cardinal** is the content compiler (named for the system that runs Aincrad in
canon). It turns human-authored KDL into validated, direct-indexed content packs,
each with a fingerprint. The simulation never parses text at runtime.

Design stance ([D8](DECISIONS.md), [D54](DECISIONS.md)):

- Content is **data**, in KDL v2. No custom language yet. Cardinal reads it with its
  own reader (`crates/cardinal/src/kdl.rs`), which accepts the subset of KDL the
  content uses and refuses the rest, with line and column, rather than misread it
  (§1, *The reader*).
- Anything that needs logic (resolvers, consideration inputs, selectors,
  conditions, truth functions) is a **named Rust function**, referenced from
  content by name and validated by the compiler.
- The value is in the compiler: references, dense IDs, validation, fingerprint,
  overlays. Syntax can come later, once we know what verbs need to say (§9).

## 1. Layout

One tree feeds six packs: the world pack (what exists and how people live), the
battle pack (how anything fights), the narration pack (the words fights are told in),
the story pack (the patterns observers recognise, [STORY.md](STORY.md)), the codex
pack (what is said of things, and their icons) and the telling pack (the words the
world is told in). The tree is organised by what a thing is and where it belongs, not
by which compiler reads it.

```
content/
  pack.kdl                 the packs' name and the floors they are built from
  ids.lock                 generated, committed: the world pack's dense source-order IDs
  battle.ids.lock          the same for the battle pack
  text.ids.lock            the same for the narration pack
  rules/
    world/                 tuning, verbs, goals, methods, careers, considerations, traits,
                           facts, social, skills, chronicle kinds, storylets, population,
                           conditions, habits, scales, crafting, brewing, guilds, nerve ...
    battle/                rules, statuses, bodies, body plans, doctrines, actions, cues,
                           armor, people, stock creatures, the bridge
    text/                  settings, strikes, consequences, endings, states, storylets,
                           and the terms and verbs that belong to no one thing
    story/                 observer patterns (pack "story")
    telling/               sentences, templates and biographies (pack "telling")
    codex/                 words for things that belong to no floor (pack "codex")
    statuses.kdl           statuses shared by the packs
  arsenal/
    sword.kdl ...          one file per weapon type: its techniques and tells, the plain
                           weapon of the kind, and the words for it
    natural/               weapons creatures are born with
  apothecary/  larder/     remedies, tools and food that belong to no floor, with their codex
  garden/                  the crops of shared plants, their seeds and produce, with their codex
  cast/                    the authored people, one file each
  whimsy/                  conditions and chronicle kinds of the whimsy layer
  icons/                   palette.kdl and shapes/*.svg (ICONS.md)
  floors/
    1/ ... 10/
      world.kdl            locations, edges, vendors, encounter tables
      labyrinth.kdl        the labyrinth's levels and the ground of each place (not floor 1)
      field-boss.kdl       the boss that bars the labyrinth (not floor 1)
      boss.kdl             the floor's boss: world, fight, bridge entry and telling
      bestiary/            one file per creature or creature family
      items.kdl  quests.kdl  town.kdl (with each town's `cellar`: what its water,
                           grain and fruit do to a kind of drink laid down there)
      dwellings.kdl  lodgings.kdl  workshop.kdl
      larder.kdl  waters.kdl  library.kdl  making.kdl  shelf.kdl  dungeon.kdl
      moments.kdl  whimsy-larder.kdl
      gardens.kdl          the floor's plots (each garden dwelling's and the towns' allotments),
                           and the crops and seeds of the floor's own plants
      codex.kdl  whimsy-codex.kdl   what is said of the floor's things (pack "codex")
  cards/
    pack-01/ ... pack-05/  content-card packs as received (JSON); not compiled
    whimsy/                the whimsy larder's cards and their Python checker
experiments/
  cautious-frontier.kdl    overlays for A/B runs, and the helpers that judge a batch
```

### Which pack a declaration is for

A file says so in one of two ways.

A file that is all one pack's starts with `pack "world"`, `pack "battle"` or
`pack "text"`. Everything under `rules/` is written this way.

Three packs are only ever written this way, in files of their own: `pack "story"`,
`pack "codex"` and `pack "telling"`. A file's hash enters every pack it gives a declaration to, so a
description beside a world declaration would change the world fingerprint each time
it was reworded.

The codex pack is what is said of the world's things and what its creatures eat.
Nothing in the simulation reads it; the report shows it on item, place and creature
sheets. A floor's is `floors/<n>/codex.kdl`:

```kdl
pack "codex"

item "Boar Hide" "The skin of a frenzy boar from West Field, thick over the shoulder."
place "West Field" "Wheat, pasture and thorn hedge from the town wall to the rim."
fodder "Field Roots" "What is under the turf of West Field and the wood's edge."
creature "Frenzy Boar" {
    says "The wild pig of West Field: bristled, black-brown, high as a man's thigh."
    sign "Turf turned over in strips as though by a bad ploughman."
    eats "Field Roots" "Crab Apples"
}
```

`item`, `place` and `creature` name things of the world pack compiled from the same
tree. `fodder` declares something eaten that the world pack has no entry for. `eats`
names creatures, items or fodder; what eats a creature is derived. A made or dead
thing that feeds on nothing says `eats-nothing`, so that it is not taken for a
creature nobody has written a diet for. A thing is described once and no two things
share a description.

The codex is the only place an item is described. A key, an ingredient, a fish, a
dish, a drink, a remedy, a tool, a furnishing and a book once each carried a
`describe` in the world pack; the world pack now refuses one there. What belongs to
no floor is described beside its source: `larder/codex.kdl`, `apothecary/codex.kdl`
and `rules/codex/`. A place to live, a water, a chest, a town and the other things
that are not items keep the `describe` their world declarations have.

Game is declared per floor in `floors/<n>/game.kdl`, as waters are: `game "<name>"` with
`location` (an unsafe field), `meat` (an ingredient of the `game` group whose own `from`
is `how="game" id="<a game that gives it>"`; several game give one meat), `stock`,
`regrow` (1 to `stock` a day), `wariness`, optional `hide` and `bone` (units of those bulk
stocks a dressed kill gives), `from-hour`/`to-hour` together, `weather`, and repeated
`season` (`winter`, `spring`, `summer`, `autumn`; none written is every season). Game ids
are dense and locked in `ids.lock` under `game`. The `stalking "stalking"` rules block
(`rules/world/stalking.kdl`, keyed by the skill) says what stalking is in numbers, and a
pack with game must have one. A `tool` of kind `game` names in `opens` the meat of the
game nothing less than it takes, as a rod names its fish. In the battle pack a
`work-bout` of `kind="stalk"` lists the game it takes in a `game` line, and
`check-bridge` refuses a world game in no stalking bout or in two, and a bout naming a
game the world lacks.

A file about one thing holds each pack's part in a block, so that what the world
knows of a creature, how it fights and what it is called are read together:

```kdl
// content/floors/1/bestiary/wolves.kdl
world {
    monster "Dire Wolf" {
        level 1
        drop "Wolf Fang" chance=700 quantity=5
        // ...
    }
}

battle {
    cue "haunches-set"
    family "wolf-jaws" { ability "bite"; ability "savage" }
    ability "savage" tags="melee heavy natural" { /* ... */ }
    equipment "dire-wolf-fangs" slot="jaws" natural=#true { /* ... */ }
    species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { /* ... */ }
}

text {
    term "species" "dire-wolf" "dire wolf" plural="dire wolves"
    verbs "fangs" family="wolf-jaws" { /* ... */ }
}
```

Each compiler reads only its own blocks. In a tree with a manifest every file must
say which pack it is for; a declaration outside a block in a file with no `pack` line
is an error. A directory with no manifest (a test layer, a scenario directory, a
fixture) is all one pack's and needs neither.

Files are read in path order and declarations in file order, and that order is ID
order. A directory named by a number sorts as that number, so floor 2 comes before
floor 10. `pack.kdl` names the packs and lists the floors that are built:

```kdl
name "aincrad"
floors 1 2 3 4 5 6 7 8 9 10
```

Floors not listed may sit in the tree: nothing under `floors/<n>/` is read unless
`<n>` is listed. Every compile command takes the tree's root (§1, *Commands*).

`a2_cardinal::export_facet(tree, "battle", dir)` writes one pack's part of the tree
as a plain directory, for tests and tools that want to change one pack alone.

The grammar of battle content is in [BATTLE.md](BATTLE.md) (Appendix E) and
[the authoring guide](battle/AUTHORING.md); the narration pack's part is there too.

### Commands

Every command takes tree roots, never single files; `a2-cardinal --help` lists
them. `build` compiles the world pack (with `--overlay`, §8), `build-battle` the
battle pack (each `--with` layers a further directory on top, as the battle tests'
rules layer does), `build-battle-text` the narration pack against a compiled battle
pack, `build-scenarios` the scenario files, `check-bridge` the pairing of world and
battle entries, `build-story` the story pack (`story-explain` says why a pattern
matched or missed), and `build-telling` the telling pack against the world pack of the
same tree (`telling-gaps` lists the chronicle kinds whose sentences still leave a recorded field unsaid). `build-codex` compiles the codex pack, and `codex-gaps` lists every item,
place and creature it leaves unsaid, every described creature with no sign, every one
outside the food web, and, once there are shapes, every item and creature with no icon.
The separate `a2-cards` binary provides `inventory` (what the packs define, as JSON),
`cards-schema`, `pack-prompt`, `check-cards` and `import-cards` (below). `make content`
and `make battle-content` run the builds into
`target/content/`. `worldlab` and `battlelab` compile from a tree directly, and
`worldlab` runs the bridge check before it starts a world.

### The reader

Plain decimal integer tokens range from `-9223372036854775808` through
`18446744073709551615`. Content arithmetic and the numeric authoring inventory
use signed 64-bit integers; upper unsigned values are supported only by fields
with an unsigned 64-bit contract, such as scenario seeds and native exercise
budgets. A present integer outside a field's range is an error, including optional
fields. Signed day and minute offsets in story fixtures are combined with checked
64-bit arithmetic before checking the unsigned 32-bit simulation minute. A time
property with a noninteger value is an error.

The reader (`crates/cardinal/src/kdl.rs`) accepts exactly this:

- **Nodes** with a name (a bare word or a quoted string), positional arguments and
  `key=value` properties, optionally followed by `{ }` children. A node ends at a
  newline or a `;`. A property name is a word or a quoted string, and a property
  given twice is an error.
- **Values**: a double-quoted string on one line (escapes `\"` `\\` `\n` `\t`), a
  plain decimal integer (an optional sign, digits only), `#true` or `#false`, or a
  bare word, which is a string. A bare `true`, `false`, `null`, `inf`, `-inf` or
  `nan` must be written `#true`/`#false` or quoted.
- **Comments**: `//` to the end of the line.

It refuses, with line and column: slashdash (`/-`), block comments (`/* */`), raw
and multi-line strings, type annotations like `(sel)`, floats, hex, octal, binary
and underscored numbers, `#null`, line continuations (`\`), unknown escapes and
whitespace other than spaces and tabs. A bare word ends at whitespace or any of
`\ / ( ) { } ; [ ] " # =`. There are no floats anywhere in content: fractions are
permille, and costs and rates are integers.

Line endings are normalised before a file is read or hashed, so a checkout's newline
convention never changes a fingerprint. A declaration may hold only the fields and
properties its category declares; any other is an error (`unknown field`,
`unknown property`).

### Errors

An error is one line, `path:line: message` for a rule a declaration breaks and
`path:line:column: message` for a file that is not readable as KDL, printed after
`error: `. A few whole-pack rules (for instance, exactly one `population` block) name
no line.

### Content cards

A large pack written outside the repository arrives as content cards: strict JSON,
one part per file, every number on a documented scale and every reference by id. A
field no card kind has is refused, and so is a card kind nobody knows. The arsenal and
life packs share no kind of card, so the cards in a directory say which it is; a
directory holds one pack, and parts of both kinds together are an error.

- An **arsenal pack** says how the floors are fought: floors, zones, weapon types,
  techniques, statuses, body plans, creatures, bosses, items, quests and vendors
  (`crates/cards/src/cards.rs` is the definition; `a2-cards cards-schema` prints it).
  Its parts are `shared` and `floor-01` to `floor-10`.
- A **life pack** says how they are lived on: scales, conditions, habits, traits,
  backgrounds, pastimes, ingredients, fish, waters, dishes, drinks, feast days,
  materials, keys, gear, tools, furnishings, recipes, books, chests, each floor's
  weather and towns, dwellings, vistas, errands and the cast
  (`crates/cards/src/life.rs`). Its parts are `shared-rules`, `shared-larder`,
  `shared-cast` and `floor-01` to `floor-10`; a part too long for one file continues in
  another with the same part name. A life card must write every field, `null` where
  it has nothing to say.
- The **genuine dishes of home** (`larder/favourites.kdl`, described in
  `larder/favourites-codex.kdl`) are not in a card pack. Each is an epic food that is
  some comfort food itself (`dish { home-food "…"; genuine #true }`), with no recipe,
  no price and no shop: a chest, once opened, also holds one with the odds the fare
  block's `favourite-odds` give, chosen at random. Whoever eats the one that is their
  own comfort food gets `favourite-multiple` times the ease, fullness and savour of a
  meal. Every comfort food a background names must have one.
- A **frontier pack** rewrites floors of an arsenal pack and adds what they lack to be
  climbed: labyrinth levels, the ground of each place, creature kinds, remedies, field
  tools and dwellings beside rewritten creatures, bosses and gear
  (`crates/cards/src/frontier.rs`). Half its kinds of card are the arsenal's own, so
  its parts are told by their names (`floor-02-bestiary`, `-country`, `-places`), and
  it is read beside the arsenal pack it rewrites as one pack in two directories.

`a2-cards pack-prompt` prints the request for an arsenal pack (`--world content
--battle content --template docs/content/pack-prompt.template.md --examples
tests/cards/sample`), `a2-cards check-cards`
lists everything wrong with a pack of either kind one line each, as
`part / kind id: what`, and `a2-cards import-cards` writes a pack into the tree as source.
Both take every directory a pack lies in and read them as one pack. A life pack is
checked and imported against the tree with every floor it describes built, whether or
not `pack.kdl` lists that floor, and any import is tried on a copy twice before the
tree is touched: as the tree builds, and with every floor the tree holds.

The request for an arsenal pack is printed, not kept: it is built from the template
and from what the tree defines at that moment (`inventory`), so it is never stale.
`--examples` is a directory of example parts the prompt shows; they must pass the
check themselves (`tests/cards/sample` does). The requests for the life and frontier
packs are not kept: packs 02 to 05 answered them, and each pack's README says what it
was asked for and what was corrected.

A life pack is checked (`crates/cards/src/life_check.rs`) for: ids well formed, unique
within their kind and not those of things that exist; every reference resolving in
the pack or in the compiled world and battle packs (zones, creatures and their body
plans' parts, vendors, items); every value on its closed list, a person stat's
argument included; every number on its scale, the first floor's scales carried up the
floors as the request says; how many cards of each kind a part holds; the tier rule for
recipes; the economy closing (every key wanted, every recipe in one book, every chest
book in a chest, every ingredient in a dish, every fish in a water and a dish); cast
sheets adding up to their budgets exactly; and no descriptive text being a near-copy
of another (0.72 alike or more, by the longest runs of characters two texts share).
Ids of what exists are spelled as the request listed them, every mark in a name a
hyphen: `illfang-s-chamber`. The world pack does not say which floor a thing belongs
to, so a material, boss part or town of the built tree that no floor part answers is
reported under `floors`.

Where a pack leaves the request on purpose, the checker holds an allowance for that one
problem, by its exact words and with its reason (`ALLOWANCES` in `life_check.rs`). An
allowed problem is printed as `allowed:` and not counted; a card or a count that
changes loses its allowance.

Where the tree has taken over by hand what a card describes, an import leaves the
tree's version as it is, and the card is history. A check that holds such a card to
the tree names a difference as `superseded by what the tree keeps by hand:` and does
not count it. The life check does this for a thing declared in a file a life pack
writes that no longer carries the import's mark (a library kept by hand: its books,
and its chests wherever they now stand); the frontier check for the first floor's
tiers and for where chests stand, against any file without the mark. A rewritten
zone's ways are held to the arsenal pack it rewrites, not to the tree.

`import-cards` writes an arsenal pack's weapon types into `arsenal/` (and
`arsenal/natural/` for what creatures are born with), shared statuses into
`rules/statuses.kdl`, body plans into `rules/battle/body-plans.kdl`, and each floor
that comes with its `floor` card into `floors/<n>/`. It never touches a floor the tree
already has by hand. Imported floors are not built until `pack.kdl` lists them, which
should follow tuning with `battlelab sweep`, not precede it.

Of a life pack it writes every kind the world pack has a table for. The rules of how
people live (scales, conditions, habits, traits, backgrounds and pastimes) each become
one file of `rules/world/`, in the cards' order (`import_life.rs`); the things people
gather, make, eat and live in become the shared files of `larder/` and `rules/world/`
and each floor's `larder.kdl`, `waters.kdl`, `workshop.kdl`, `library.kdl`,
`dwellings.kdl` and `town.kdl` (`import_goods.rs`). The cast is checked and left to the
files kept by hand. An import writes the whole of its kind of pack, so what the pack
leaves out is removed from the tree. Three rules apply, each said in a note:

- the `stress` scale's rungs are written on 0 to 1000 and stress is carried on 0 to
  100, so each rung is written at `(at + 50) / 10`;
- the `belief-age` scale is read in whole days, so each rung is written at `at / 100`;
- a modifier on a stat the game cannot hold yet (the speed of a skill the world pack
  does not define, a habit the pack does not have, a stat the game has no word for) is
  left out, with a `//` comment in its place naming it. Importing again once the game
  has the thing writes the modifier.

Nothing else is rescaled or capped. A modifier that grows with a grade is written as
it is: the game bounds what one source may add to a fight attribute.

Every file an import writes carries the line `// Imported from content cards.` in its
first lines; importing again replaces a file only while that line stands, so removing
the line keeps a file as hand-written. Each kind of pack replaces only its own files:
importing a life pack leaves what an arsenal pack wrote as it is, and the other way
round. An arsenal pack is imported against the tree as people wrote it, so its files
are removed before what exists is read. The world pack does not build without its
scales, so a life pack is imported against the tree with its earlier import still in
place. `import-cards` prints a note for everything it left out or changed, and
`--dry-run` says what would be written and changes nothing.

Packs as received are kept under `content/cards/`:

- `pack-01`: an arsenal pack, the shared arsenal and floors 1 to 10 (761 cards).
  Imported; the notes on what the import left out or changed are in
  `IMPORT-NOTES.txt` beside it. Checking it again now reports its cards as already
  existing, which is expected.
- `pack-02`: a life pack: its shared rules, larder and cast and its first floor
  (469 cards). Imported, but for the cast, whose files are kept by hand.
- `pack-03`: a second answer to the request pack 02 answered, whole (1,695 cards).
  Its floors 2 to 10 are imported, corrected (`corrected/`, 1,243 cards). Its shared
  parts and its floor 1 are another version of pack 02's and are kept as received,
  not imported. `pack-02` and `pack-03/corrected` are one life pack in two
  directories, checked and imported together: it checks clean, with forty-eight
  allowances.
- `pack-04`: the frontier rewrite of floors 1 to 3 (238 cards). Floors 2 and 3
  are imported whole; floor 1 takes its additional lodgings, with its deeper
  labyrinth and field boss kept for an explicit `--deepen 1` import.
- `pack-05`: the frontier rewrite of floors 4 to 10 (716 cards, 21 parts).
  Originals are in `parts/`, accepted corrections in `corrected/`; its README
  records the corrections and matching changes to pack 03.
- `whimsy/`: the whimsy larder's cards for floors 1 to 3 (`w1.json`), checked by
  `python3 content/cards/whimsy/check.py` against the KDL written from them.

The arsenal and both frontier rewrites are one import. Omitting a rewrite would
restore those floors to the arsenal's original draft:

```
a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content
a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --into content
```

The checker accepts a complete set of parts for each represented floor, so the
upper-floor answer can also be checked in separate runs. It checks the tenth
floor's nine new shop weapons, katana use only by tenth-floor creatures, the
floor-specific old remedy kinds, wandering groups of at most four, named boss
phases and a six-bed lease with a kitchen and forge or cellar on every upper floor.

## 2. Examples by category

The files are the examples: `content/rules/world/` holds one file per category
(`facts.kdl`, `careers.kdl`, `methods.kdl`, ...), `content/floors/1/` the world's
places, items and creatures. What the files do not say:

- A **location** has `kind`, `safe`, `level-min`/`level-max`, `inn-price`,
  `encounters-per-hour`, `spawn-pool`, `respawn-per-hour` and `encounter-table`;
  `hidden #true` with `difficulty` makes it a Searching check; `tavern-session`
  takes minutes of the day; `monument` marks the Monument of Life. An **edge** names
  `from`, `to`, `minutes`, `hidden` and `encounter-rate`, and may carry a `difficulty`
  and `barred-by` a boss until it falls. A **monster** has no XP field: XP comes from
  danger ([floor1.md §5](floor1.md#5-combat)).
- A **labyrinth** (`labyrinth.kdl`) names its `entrance` edge and lists its `level`s
  in climbing order, each a location with the `stair` up from it and that stair's
  `difficulty`, which may not fall as the levels climb. `barred-by` on the first level
  shuts the entrance until the named field boss has fallen. A floor's **hub** is its
  first safe location in source order. The edge `floor-<n>-stair` from the boss room
  below to floor *n*'s hub stays shut until the lower floor's boss falls. When
  `gate-fee` is above zero, Cardinal adds a visible, 0-minute gate between every pair
  of hubs, open once both floors are, and refuses an authored route between two hubs
  (`crates/cardinal/src/lib.rs`, `labyrinth.rs`).
- Every **item** states one `rarity` (`poor`, `common`, `uncommon`, `rare`, `epic`,
  `legendary`), used by presentation only; combat and economy use the authored stats
  and prices. A **quest** may `teach` facts when it is taken.
- A **fact** names a `truth` function from the registry (§4) unless its truth is
  `none`.
- Every **method** and every **consideration** has `says`: the words a reader
  meets it by. A method's follow "chose to" (`says "hunt and sell the loot"`); a
  consideration's are a noun phrase that can end "what decided it most was" and
  begin "weighed for it" (`says "the state of their purse"`). Every **scale** says
  which end is `better`. The simulation reads none of the three; the history page
  words decisions with the first two and tints a reading at the good or bad
  third of its scale with the last.
- An input may take one typed `argument`, bound in the consideration
  (`input "can-slot"` with `argument "smithing"`). A step's `selector`, a goal's
  `complete` and `abandon-if`, and a step's `until` are registry names (§4) the
  compiler checks ([agents.md §6](agents.md#6-methods-htn-lite)):

```kdl
method "commission-known-smith" {
    says "have a smith they knew temper their weapon"   // what follows "chose to"
    for "upgrade-weapon"
    min-minutes 60
    consider "weapon-upgrade-possible" gate=#true
    step "travel" selector="best-known-smith-location"
    step "propose" selector="best-known-smith" argument="commission"
    step "attend" selector="pending-commission"
}
```

- A **condition** is a named, timed state on a person; a **habit** is something a
  person can come to depend on; a **scale** is the words for a number. Each takes its
  name as its one argument and its fields as children:

```kdl
condition "well-fed" {
    title "Well fed"
    slot "meal"                 // optional: meal, drink, stimulant, mood, sleep, bleeding or infection
    describe "A proper meal has settled hunger ..."
    lasts-minutes 600           // 1 to 10080
    graded #true                // optional: held at a grade from 1 to 5
    modifier stat="fatigue-rate" kind="scale" amount=-15 per-level=#true
    in-a-fight "..."            // optional: what it does in a fight, as a sentence
    then "peckish"              // optional: what it becomes when it runs out
}

habit "alcohol" {
    title "Alcohol"
    describe "..."
    gain-per-use 24             // levels run 0 to 1000
    fade-per-day 8
    tolerance-at 420
    dependence-at 720
    without "craving"           // the condition a dependent person gets on a day without
    dry-days-to-clear 30
}

scale "skill-proficiency" {
    quantity "skill proficiency"
    describe "..."
    below "Untrained"           // the word for anything under the first rung
    better "neither"            // which end is to a person's good: higher, lower or neither
    rung 1 "Novice" rank="I"    // from this value up to the next rung's; rank optional
    rung 200 "Journeyman" rank="II"
}
```

  A person holds one condition per `slot` (a new one replaces the old) and up to
  three that have no slot. A `modifier` changes one **person stat**, a closed set
  defined in Rust (`a2_content::stats::Stat`), spelled as one string: `fatigue-rate`,
  `rest-rate`, `mending-rate`, `hp-recovery`, `stress-gain`, `stress-fade`,
  `shaken-at`, `steadiness`, `leisure-need`, `warmth-gain`, `trust-gain`,
  `proposal-value`, `duty-weight`, `plain-food`, `persuasion`, `comfort-need`,
  `xp-gain`, `carry`, `belief-capacity`, `haggle`, `alcohol-tolerance`, `notice`;
  the families `stress-gain:<cause>`, `speed:<skill>`, `proficiency-gain:<skill>`,
  `reach:<skill>`, `yield:<skill>`, `habit-gain:<habit>`, `family-gain:<weapon type>`
  and `enjoys:<pastime or food group>`; and the fight attributes `might`, `agility`,
  `endurance`, `perception` and `will`. A stress cause is a `stress-cause` the pack
  declares (`rules/world/nerve.kdl`). `kind` is `flat` (points) or `scale` (permille of
  the stat); `per-level=#true` takes the amount once per grade of the condition. A
  stat's value is `floor((base + flats) × max(0, 1000 + scales) / 1000)`; one source
  moves a fight attribute by at most the calibration's `fight_attribute_step` (2)
  points. Sixteen scales are named by the runtime (§10) and must be present.
- An authored `cast` member may carry `combat-multiplier 5` (a positive integer;
  omitted means 1). This multiplies world maximum HP at birth and level gain,
  and the five battle attributes after ordinary personal modifiers: might, agility,
  endurance, perception and will. Experience, levels, skill ranks, sheet points,
  personality and money keep their ordinary values. Battle statistics derived from
  those attributes still obey the battle pack's authored caps.
- `affinity "<cast name>" 800` gives a cast member a directed initial affinity,
  bounded to -1000..1000. Each target is named at most once and cannot be the
  member themself. The target must be authored but need not appear in a smaller
  population; absent targets create no edge. An affinity can override the affinity
  of a prior friend without changing its other dimensions. Otherwise it creates
  a non-friend tie with zero trust, familiarity and respect. Reciprocity is
  authored separately. These ties evolve normally and imply no courtship or
  relationship agreement. Kirito and Asuna have multiplier 5 and reciprocal
  affinity 800 in the shipped cast.
- A `rel-rule` with `memory #true` needs a `memory` declaration of the same name.
- Optional armor preparation is authored as ordinary Level Up and Clear Boss
  methods: travel through `known-armor-vendor-location`, then the shared buy act
  with an armor argument. `armor-upgrade-available` gates known, affordable,
  strictly better owned-defense choices; `armor-defense-gain` scores the gain. They
  add no verbs or controller-specific equipment path.

### The battle pack beside the world pack

How a fight goes is not world content. Bodies, wounds, weapons, abilities,
statuses, doctrines and species are the battle pack's (compiled by
`a2-cardinal build-battle`; grammar in [BATTLE.md](BATTLE.md)), and the words fights are
told in are the narration pack's. The world pack names monsters, weapons, armor and
draughts; the battle pack says what each of them is in a fight, by declaring which
world entry it mirrors, in the same file:

```kdl
species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { ... }
equipment "anneal-blade" slot="main-hand" integrity=120 mirrors-item="Anneal Blade" { ... }
item "herbal-draught" ability="drink-draught" mirrors-item="Herbal Draught"
```

A status may likewise say which condition a person walks into a fight with it for:

```kdl
status "hungry" tags="carried" mirrors-condition="hungry" { ... }
```

`a2-cardinal check-bridge content content` fails unless every world
monster, weapon, armor, remedy and field tool has exactly one counterpart, every
`mirrors` names something the world pack defines, no condition is mirrored twice,
every condition with an `in-a-fight` line either modifies a fight attribute or
`shaken-at` or has its one mirroring status, every fight attribute a condition
modifies is an attribute of the battle pack, and the battle pack has a
`bridge` block (who a player is in battle terms, how level, skills, fatigue and
durability carry over, and which fights are worth keeping). `worldlab` runs
the same check before starting a world. The words for verbs per weapon, monster and
boss pattern in the battle log are the narration pack's, not a world table.

<a id="3-the-verb-set-mvp"></a>

## 3. Verbs

Each verb is declared once and drives: the heuristic planner (as an operator),
the human text client (as a command, including its
description), validation in `apply`, the resolver, and chronicle templates. The
core declarations are in `content/rules/world/verbs.kdl`; the verbs of a subsystem sit
beside its rules (`bands.kdl`, `guilds.kdl`, `crime.kdl`, `medicine.kdl`,
`verbs-materials.kdl`, `verbs-relationships.kdl` and others):

```kdl
verb "hunt" {
    kind "action"
    resolver "hunt"
    describe "Fight substantial encounters for XP, col and materials. Death here is permanent."
    min-minutes 60
    max-minutes 60               // chosen by the actor within range
    fatigue-per-hour 200
    learns "zone-danger" "zone-material" "location-exists"
    chronicle "hunt" "party-hunt" "death" "saved" "retreated" "loot-after-death"
}
```

`kind "action"` is a time-consuming verb (exactly one per turn); `kind "act"` is
instant (any number per turn; its minutes are normally 0).

### Actions (time-consuming; exactly one per turn)

| Verb | Duration | Where | Resolver does |
|---|---|---|---|
| `travel(to)` | edge minutes | along a known route | moves; an edge with an encounter rate rolls encounters from the destination's table; a gate charges its fare |
| `rest(hours)` | 1–6 h | safe place | fatigue/HP recovery; a bed away from home is paid once for the night ([floor1.md §3](floor1.md#3-daily-rhythm-fatigue-and-rest)) |
| `hunt` | 1 h | field, labyrinth | encounters, loot, XP, deaths, observations |
| `explore` | 2 h in a field, 1 h in a labyrinth | field, labyrinth | encounters + discovery rolls |
| `forage(hours)` | 1–6 h | field | what grows there; fewer encounters than a hunt |
| `fish(hours)` | 1–6 h | a water of the place | catch |
| `stalk(hours)` | 1–6 h | a field with game | a third of a hunt's encounters; each hour each stalker may come on game, takes it in a stalking bout and dresses it: meat at the bout's grade (spoiled under `spoiled-below`), hide and bone to the bulk stocks; one head fewer for every kill |
| `hang-out(session)` | ≤ 4 h, to session end | tavern | gossip session (bulk) |
| `make(recipe)` | the recipe's minutes | a station for its craft | a thing, parts, a meal, a batch, one more plus on a weapon, a limb for someone who lost one; taking a made thing apart to learn it |
| `repair(item)` | 20 min | safe town, Smithing | durability restore (own or a customer's item in custody) |
| `write-guide(facts)` | 60 min | safe town | creates a guide item from own beliefs |
| `copy-guide(item)` | 30 min | safe town | duplicates a guide |
| `fight-boss` | until resolved (≤ 3 h) | boss room, raid or party | an attempt on the boss ([floor1.md §11](floor1.md#11-the-boss)) |
| `wait(until)` | ≤ 6 h; woken early by a counterparty's arrival, a message, or a window opening | anywhere | nothing |
| `treat(patient)` | 45 min | safe place | sets and dresses wounds |
| `rest-to-heal(hours)` | 4–6 h | inn | rest, with wounds mending faster |
| `relax(hours)` | 1–6 h | where the pastime is | a pastime, to ease |
| `garden(plot, work)` | 1 h | a garden plot one may work | `sow(seed)` a free plot in season (an allotment's rent paid), `tend` one's crop, `harvest` it when ripe |
| `picnic` | 1 h | a view at its hour | shared food with a friend |
| `confide`, `keep-wake` | ≤ 1 h | with the friend | ease another's nerve |
| `relationship`, `care-for-spouse` | ≤ 6 h | agreed place | an agreed date, wedding or reconciliation; staying with a spouse |
| `keep-counter(hours)` | 1–6 h | the counter the actor keeps | serves whoever orders, the pack's diners an hour for each hour kept |

### Acts (instant; any number per turn)

| Act | Effect |
|---|---|
| `buy(vendor, item, qty)` / `sell(vendor, item, qty)` | system vendor trade (co-located); `buy-stock` / `sell-stock` for bulk |
| `take-quest(quest)` / `turn-in(quest)` | system quest giver (co-located) |
| `equip(item)` / `use(kind)` / `read(guide)` / `consume` | equip/read use unique item IDs; use consumes one owned stackable consumable by item-kind ID |
| `set-skill-slot(slot, skill)` | resets the replaced skill's proficiency |
| `set-policy(policy)` | reflex thresholds, tavern behavior and whether fights are by hand ([protocol.md §8](protocol.md#8-reflexes-and-policy)) |
| `npc-service(vendor, upgrade \| repair, item)` | the shop smith: fixed fee, 60% of base tempering success, no rare work; repair |
| `tell(to, facts)` | send beliefs (friends anywhere, others co-located); may be false |
| `propose(to, proposal)` | exchange · commission · pay · meet · escort · party-invite · friend · raid-sign-up · meal (a cooked serving at the proposer's table) · lesson · apprenticeship and the other proposal kinds |
| `end-apprenticeship(with)` | ends the actor's apprenticeship with `with`: an apprentice leaves it, a master releases them |
| `announce-raid(boss, at, window)` | establishes an organizer's meeting and sign-up commitment; the announcement spreads as ordinary beliefs |
| `reply(proposal, accept / refuse)` | creates or declines a commitment |
| `withdraw(commitment)` | early exit from an obligation |
| `leave-party` | |
| `battle-move(option, instance, target, aim)` | the choice a fight waiting on a person asks for; stands where the action stands in a turn ([BATTLE.md §9](BATTLE.md#a-fight-played-by-hand)) |
| home and store | `rent`, `move-out`, `furnish`, `stow`, `take`, `collect`, `name-heir`, `belt`, `light` |
| counters | `open-counter(kind, menu)`, `post-menu(menu)`, `close-counter`, and `order(keeper, kind, grade)`, which buys a serving at a counter being kept here and eats or drinks it there (`counters.kdl`) |
| the tavern | `keep-tavern`, `leave-tavern`, `tavern-credit`, `run-tab`, `tavern-guild` (`verbs-tavern.kdl`; [agents.md](agents.md#taverns)) |
| bars | `post-rumours(rumours)`, the facts a bar's keeper sells over its counter and their prices; `buy-rumour(keeper, fact)`, which buys one and is told it; and `make-song(subject, deed)`, a song of a deed the maker holds, sung at the town's tavern sessions (`bar.kdl`) |
| patronage | `review(keeper)`, which posts on the notice board of the town where the actor stands a rating of a counter by the meal they last had at it (`patronage.kdl`) |
| bands and guilds | `found-band`, `leave-group`, `group-policy`, `give-purse`, `pay-from-purse`, `group-stow`, `group-take`, and the guild acts of `guilds.kdl` ([GUILDS.md](GUILDS.md)) |
| crime, relationships, whimsy | the acts of `crime.kdl`, `violence.kdl`, `verbs-relationships.kdl`, `whimsy.kdl`, `rituals.kdl` and `content/whimsy/` |

There are 24 actions and 95 acts, one resolver each (the registry's `RESOLVERS` lists
the same 119). `attend` (used in methods) is a step macro over `travel` + `wait`, not
a verb ([agents.md §6](agents.md#6-methods-htn-lite)). The text client's command list
comes from the verb declarations ([protocol.md](protocol.md)).

## 4. The Rust function registry

The names content may use for executable functions are listed once, in
`a2_content::registry` (`crates/content/src/registry.rs`):

| List | Used by |
|---|---|
| `INPUTS` | considerations: `view -> i32` |
| `SELECTORS` | method steps: `view -> Option<Binding>` |
| `CONDITIONS` | goal `complete` and `abandon-if`, method `until`: `view -> bool` |
| `METHOD_OPERATORS` and their arguments | method `step` verbs, and the `argument` each accepts |
| `RESOLVERS` | verbs: `world, episode -> Outcome` |
| `TRUTHS` | fact kinds: `world, key -> Option<i32>` |
| `VIEW_SELECTORS`, `VIEW_PREDICATES` | offer storylets: roles and `require`, read from the actor's own view only |
| `MAX_INTENTION_STEPS` (8) | the most steps one intention may hold after sub-methods expand |

The pack stores **names**. The simulation implements every name in the list and
Cardinal refuses a pack that uses any other, so Cardinal needs no simulation code
outside its tests and the two cannot drift. At load time the simulation fails fast
if a pack names a function it does not have. Registry order is kept out of the
fingerprint, so code and content evolve independently. A name is added to the list
together with its implementation.

## 5. Identity: the locks

```kdl
// generated by cardinal; dense IDs follow source order
monster "Frenzy Boar" 0
monster "Little Nepent" 1
verb "travel" 0
verb "rest" 1
```

There is one lock per pack, at the root of the tree: `ids.lock` (world),
`battle.ids.lock` and `text.ids.lock`. Each is written by its pack's build. A
directory with no manifest keeps its lock inside itself (the world's beside it).

- Every build assigns contiguous IDs from zero per category in deterministic
  source order: files in path order, then declarations in each file, then
  overlay additions. Value patches preserve the target declaration's position.
- A lock is a generated record of the current pack. It is committed for
  review, but does not constrain assignment; stale rows disappear on rebuild. It is
  replaced through a rename, and only when it changed, so a reader never sees half a
  file.
- Delete unused definitions directly. Required references still fail validation.
  Retirement properties are rejected by normal compilation. The previous
  append-only assignment and retirement enforcement remain in an explicitly
  legacy test path while this requirement is disabled.
- IDs may be renumbered after additions, deletions or source reordering.
  Snapshots and chronicles require the exact matching content fingerprint;
  loading an old run against a changed pack is an error. Runtime player and
  item slots remain stable within a run so recorded history retains its links.

### Generated player names

`population` requires one `given-names` list and one `family-names` list:

```kdl
population {
    // Other required population fields precede these lists.
    given-names "Haruto" "Yui" "Rin"
    family-names "Sato" "Takahashi"
}
```

Cardinal generates the Cartesian set in family-major, given-minor authored
order, stores it in the ordinary name table, and rejects empty or duplicate
components, duplicate complete names and name ID capacity overflow. The set
must contain at least as many names as spawned players. Full-name declarations
are rejected by normal compilation. `rules/world/population.kdl` authors 40 given
names and 25 family names, producing 1,000 candidates. The authored cast takes the
population's first places (`cast #true`; the extended cast only from
`cast-extended-from` people). At spawn, the keyed `Names` random stream shuffles the candidates and
selects without replacement; equal seeds reproduce names, and different seeds
can select different combinations. Naming uses no simulation RNG stream used
for other behavior and adds no per-agent state.

## 6. Validation (every error is one line, `path:line: message`)

- Every reference resolves (locations, items, monsters, facts, curves, goals,
  methods, considerations, verbs, chronicle kinds, registry names).
- Every field and property is one its category declares.
- Curves have ascending x and at least two points.
- When automatic gossip is enabled, shared scoring requires active
  `gossip-worth-by-price` and
  `gossip-stake-by-relevance` curves. Each starts at zero and has nonnegative,
  nondecreasing bonuses; their inputs are col and permille relevance respectively.
- Every goal has ≥ 1 method; every method's steps reference valid verbs, goals,
  selectors and conditions; subgoal depth ≤ 1; the expanded steps fit
  `MAX_INTENTION_STEPS`.
- Every verb has a resolver, a `describe` string and valid durations, and every
  chronicle kind it can emit has a sentence in the telling pack.
- Fact kinds whose truth is not `none` have a registered truth function; a fact
  has at most two arguments, a floor in 0..1000 and a cap in 1..256.
- An active relationship rule with `memory #true` has an active same-name
  memory kind; a missing or retired kind is a validation error.
- The start location is safe; the location graph is connected from it; the boss
  room is reachable; every labyrinth tier is reachable only through the previous one.
- Dangerous locations have encounters and a finite spawn pool; encounter tables
  have positive weights and 1 to 4 monsters per group; level bands are valid.
- Weapons have positive attack, durability and max-plus; armor has positive
  defense; a boss has phases with descending thresholds and a reachable room.
- Population distributions have valid ranges and every trait has one; generated
  distinct names ≥ population size.
- A dwelling has at most 64 beds: the native `household-formed` receipt holds one
  joining tenant and at most 63 housemates. Cardinal and compiled-pack loading
  reject larger capacities, including source-less and legacy retired-slot packs.
  The limit is derived from the native receipt roles rather than a separate tuning value.
- Tuning divisors and episode limits are positive, and a positive hourly
  hunt-fatigue cost is no greater than the smaller of `emergency-fatigue` and
  `fatigue-penalty-at`. This guarantees a fully recovered player can prepare at
  least one hunting hour. Zero cost is valid.
- A condition lasts 1 to 10080 minutes, names a known slot, and its `then` chain
  ends: a chain that returns to a condition already in it is an error. A modifier
  names a known stat, stress cause, skill and habit; a `scale` amount is within
  ±1000 and a `flat` one within ±100; a fight attribute takes flat modifiers only.
  A habit's thresholds satisfy `0 < tolerance-at < dependence-at <= 1000` and its
  `dry-days-to-clear` is positive. A scale has 1 to 8 rungs in strictly ascending
  order. An unknown condition named by `then` or `without` is reported as an
  unknown person condition, apart from the goal conditions of the registry (§4).
- **Where food may come from.** No vendor stocks, no creature drops, no boss, quest or errand gives, and
  no key, ingredient or book table names as a find a cooked dish or any food-kind item; the single exception
  is a `genuine` favourite from a chest. A broken boss part in the battle pack that yields a dish fails
  `check-bridge`. (`crates/cardinal/src/origins.rs`.)
- **Hazards.** `raw-risk "<condition>"` (optionally `chance=0..1000`) and `prepare "soak"|"boil"|"dress"`
  on an ingredient or a fish; `prepare` needs `raw-risk`. A food or drink recipe that names a prepared
  ingredient carries the same `step`; a `step` must prepare something the recipe asks for, and only a
  food or drink recipe has one. A pack with look-alike doubles has the `ingredient-harm` fact.
- **What a recipe is made of.** An `ingredient` names an ingredient, a fish, a key or a drink; a
  drink only in a recipe that makes a drink at once with no cask (a drink mixed from another, as a
  punch is of cider). A drink of the mixing craft made at once at a kitchen with no cask is one a
  bar mixes to order (`Content::mixed_to_order`).
- **Gardens.** One `garden "rules"` block names the four seasons once each by the day of the year
  they begin; a `soil` bears a positive share. A `crop` is named for the ingredient it yields (no
  two crops yield the same one), is sown from an item of kind `seed` that sows nothing else, names
  each season it may be sown in once with a share in 1..1000, and its `stray`, if any, is the
  look-alike double of a countryside find. Every seed sows a crop and every `from how="garden"`
  ingredient is some crop's yield. A `plot` is either a dwelling's garden (`dwelling`; the dwelling
  has the `garden` feature and that one plot, which stands where it does) or a town allotment
  (`location` a town, and a `rent` for one crop); `area` is 1..8 beds. Every dwelling with the
  `garden` feature has its plot. A pack that grows anything has the `garden` verb, the
  `gardening` skill and the `crop-harvested` and `crop-lost` chronicle kinds.
- **Patronage.** At most one `patronage "rules"` block; `want-days` is at least 1, `alms-wait`
  is minutes of one day and `out-of-season` is at least 1000 per mille. A pack whose houses ask
  gatherers for ingredients has the `ingredient-brought` chronicle kind; one with counters has
  `meal-given` and `menu-posted`, and one with guild works `meal-given`. `review-days` is at
  least 1; `pan-stars` and `praise-stars` are stars (1 to 5), a pan below a praise;
  `praise-deed` and `pan-deed` name authored deeds; `critic-curiosity` is a temperament
  (0..1000). A pack with counters has the `review` verb, the `counter-reviewed` chronicle kind
  and both deeds.
- **Seasons of an ingredient.** An `ingredient`'s `season` lines name each season once and not
  all four (an ingredient in season all year names none); they go to the side table
  `Content.in_season`, ascending by item.
- A world storylet is an offer (`kind "offer"`): every role is reachable from the
  deciding person through an indexed relation, it references only view-level
  predicates (never truth), and it carries an offer verb; at most 4 people in all.
  Observe patterns are authored in the story pack ([STORY.md](STORY.md)).

## 7. The compiled pack

`Content` (`crates/content/src/lib.rs`) holds one direct-indexed table per category
(locations, edges, monsters, bosses, items, vendors, quests, recipes, dwellings, cast,
skills, facts, traits, goals, methods, verbs, conditions, scales and the rest), the
tuning and population, the names and the registry names used. A table's index is its
ID. None of the words a
reader sees are in it: sentences and templates are the telling pack's
(`crates/content/src/telling.rs`, compiled by `a2-cardinal build-telling DIR -o OUT`
against the world pack of the same tree), which carries the world pack's fingerprint
and is outside it. Rewording leaves the world's fingerprint as it was.

- Serialized with `postcard` behind the magic `A2PK` and `PACK_FORMAT` as a
  little-endian `u32`; **fingerprint = blake3(pack bytes)**. Any other format is
  rejected before decoding and the pack must be rebuilt from KDL.
- The battle pack (`A2BP`, `BATTLE_PACK_FORMAT`), the narration pack (`A2BN`,
  `NARRATION_FORMAT`) and the scenario pack (`A2BS`, `SCENARIO_FORMAT`) are framed the
  same way. The current values are the constants in each crate;
  [STRUCTURE.md](STRUCTURE.md#4-the-contracts) owns the table of formats and versions.
- Native tools compile in-process from KDL, or load a compiled pack file.
- The fingerprint is recorded in every run's `meta.json` and checked on load. Old
  run artifacts need their original pack.
- There are no silent defaults: the typed balance coefficients in `tuning` are all
  required (the divisors must be positive), and a pack that omits one does not
  compile.

### Telling a chronicle event

A kind's sentence (`content/rules/telling/`) says what its event records. The rules, all enforced by
`a2-cardinal build-telling`:

- **Say every field.** Each role and field of a kind's schema is named by its sentence, in a `{token}`
  or in a clause about it, or listed in `unsaid="field,..."` beside the sentence with a reason a reader
  would accept (a score, a code the words already carry, the same fact said by another field). `{loc}` and
  `{reasons}` are structural and need no allowance; `{value}`, `{item}` and the pack's other words for a
  kind's first number or item count as naming it. An item's `-kind` companion is named by the item.
  Every wording of a kind (`name-2`, `name-3`) must do so, not only the first.
- **The pending list.** `rules/telling/pending.kdl` has one `pending "kind"` line for each kind not yet
  held to the rule; it is empty now that every kind is held to it, and stays for the next kind that cannot
  be finished in one change. Cardinal refuses a kind with an unspoken field that is not pending, and refuses a
  pending kind that has none: fix the sentence, then delete the line. `a2-cardinal telling-gaps DIR` lists
  the pending kinds with the fields each leaves out, and `a2-cardinal build-telling` is the gate. A reason for
  an `unsaid=` is a comment above the sentence (or at the head of the file, when it covers the file).
- **Tokens.** `{role}` and `{field}` say who or what (an id is said in its pack's words: a place by its name,
  a goal and a career by `goal-<name>` and `career-<name>`, a method by its `says`, a promise by its terms, a fact
  by what it is of, an offer by its storylet's own sentence). `{+field}` is a number without its sign.
  `{#field one|many}` agrees a noun with a number. A clause is
  kept when it has something to say: `{?name ...}` when the field is there (a number not zero, an optional
  role, item, promise or fact recorded), `{!name ...}` when it is not, `{>name ...}` and `{<name ...}` for a
  number above and below zero. A clause may hold clauses and its words carry their own leading space or
  comma. Never write a sentence that says "nobody" or "nothing" for what was simply not there.
- **Words for ids, in templates.** `promise-<kind>` for each kind of proposal (the tokens each may name are
  `a2_content::telling::PROMISE_TERMS`; a promise reads after "on": "broke their word on a meeting at
  Tolbana by day 12"), `fact-<kind>` for each kind of fact (`{a}` and `{b}` are its arguments), `goal-<name>`,
  `career-<name>`, and `<kind>-<field>-<n>` for a number field whose values are codes (`run-ended-outcome-3`;
  `rules/telling/chronicle-numbers.kdl`). A few codes are read from the pack instead of worded: a made part's
  body part, and a guild event's work, standard, hall or company by name (`World::number_words`). A stress cause
  and a habit are said in lower case, a stress cause by `stress-cause-<name>` where the pack words it (else by the
  lives' `felt-cause-<name>`, else its lower-case title). A deed is said by `deed-<name>` where the pack gives the plain
  act (`deed-thief`: "stole from someone"), else by the world's description of it. What a nerve gave way to or held with
  is `nerve-entry-<name>`, a noun phrase that follows "it left them with" ("a loss of appetite for a day"), and what a
  drunk person let slip is `secret-<fact kind>` ("where a small wonder may be seen"); Cardinal refuses a pack with
  neither for every nerve entry and every fact. A pack without one of the first four is refused. A reader never meets
  `name(args)`, a slug or a bare id.
- **Variants chosen by what the record shows.** A chapter title may have variants for a boss that only bars its own
  ground and for one person alone (`thread-title-boss-cleared-field`, `-alone`, `-field-alone`; `-many` for a scene
  with several people in the role): the most specific one the pack has is used, and the kind's own where it has none.
  A lord of a floor is never called a field boss, and a field boss is never "the floor's lord". An optional `second`
  that names something (a home, a cause) is there whenever it was recorded, even as the first of its kind (0).
- **Retold events.** Some kinds are worded by what the record knows and the event does not hold
  (`a2_analysis::retelling`): the template is chosen from the record (a grief by what the mourner was to the dead
  and where they stood, a wedding by dates kept and a spouse lost, a widowing by the length of the marriage,
  an accusation by the theft it rests on and whose it was, a reconciliation by the accusation it settled,
  another visit to a small wonder by who found it first, a boss's fall by who struck the last blow, who fell
  and who ran, a trap by what it did to the one it caught, a death by how it came, a refusal and a mercy by
  who it was to, a fortune by its luck, a view by its name, an heir by the home the owner lived in, a broken
  plan by what was planned). A retold template is a plain template of the pack that names its own tokens, and a
  retelling may tell several of them one after the other (a boss's fall, then who did not live to see it); the
  kind's sentence stays the wording for every event the record does not tell more of. Variety is chosen by such
  features, never by the event's number: a numbered `sentence "kind-2"` is not used, and the shipped pack has
  none. A company of more than six people is said as four names and a count.
- **Reasons** are the clauses of `reason-*`; a cause that is an earlier event reads as that event's own
  sentence (`reason-cause`), a belief as what it was a belief of (`reason-belief-told`), a promise as its terms
  (`reason-promise`). A wound cites the fight, duel or trap it came of. The sentence says only whom the wounded
  one was set against, when a clash between people tells it (`wound-clash`); a wound that cites nothing is told
  with no cause, and nothing is read against the nearest fight.
- Rewording a sentence changes the telling pack's fingerprint and never the world pack's.

## 8. Overlays (A/B experiments)

An overlay is a KDL file applied after the base content. It patches a declaration
by category and name:

```kdl
// an overlay: what if the Hollow held half as many groups, and the West Field more wolves?
patch location "Hidden Hollow" { spawn-pool 6 }
patch encounter-table "West Field" { group "Dire Wolf" count=1 weight=40 }
patch curve "uncertainty-danger-by-travel-minutes" { point 90 5 }
```

- A patch replaces the fields it names and adds those the declaration lacks. A
  field that repeats (`point`, `needs`, `group`, `stock`, `goal`, `consider`,
  `phase`, `drop`, `step`, `xp-danger`, `rung`, ...) is matched by its first
  argument, and a condition's `modifier` by its `stat` and `kind`; a curve point or
  scale rung added between two others is inserted in order. A patch on a
  declaration that does not exist, or one that matches a field ambiguously, is an
  error. `patch` is allowed only in an overlay.
- An overlay may also declare new entities; it may not delete a declaration. Inside a
  patch, a line of a repeated field is taken out with `remove=#true`
  (`stock "Black Bread" remove=#true`); a line that is not there, or a field that is not
  repeated, is an error.
- Overlays are applied in the order given and are recorded as `overlay/<file>` in
  the pack's sources, so the fingerprint covers base + overlays and runs are never
  confused. IDs are not renumbered by a patch.
- `worldlab batch --overlay experiments/cautious-frontier.kdl --seeds 1..10` against the
  baseline, then `worldlab compare`, is the standard way to test a rule change
  ([TUNING.md](TUNING.md), `experiments/README.md`).

## 9. When to design a real DSL

Not now. Revisit if any of these become true:

- Methods routinely need logic that a list of steps plus selectors cannot
  express, and the registry grows a function per method.
- Authors need expressions in content (`price * 1.2 if broker`) often enough
  that registry functions become trivial wrappers.
- Recognition of narrative patterns needs queries over the chronicle that the
  observe predicates cannot express.

At that point the KDL definitions are the corpus that tells us what the language
must express.

## 10. Runtime references

Compilation and loading resolve executable names and the simulation's named facts,
chronicle kinds, curves, traits, skills, goals, careers, memory kinds, relationship
rules and scales into typed references. Playable compiled packs must retain every named definition
used by the runtime; an absent definition is a compilation or load error. Kernel
fixtures can construct partial packs and keep missing references as explicit options.

The reference table is derived state, excluded from pack serialization and the content
fingerprint. Code that constructs or edits a pack directly must rebuild it with
`Content::resolve_runtime()` before using it. Sharing a pack through
`World::new_shared` rejects a stale table instead of running against outdated
references. This cache does not change the pack layout version. Card tooling
depends on Cardinal; the compiler and runtime tools do not build the card schema generator.
