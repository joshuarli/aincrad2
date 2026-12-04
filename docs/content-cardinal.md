# Content and Cardinal

**Cardinal** is the content compiler (named for the system that runs Aincrad in canon). It
turns human-authored KDL into validated, direct-indexed content packs, each with a
fingerprint. The simulation never parses text at runtime.

Design stance ([D8](DECISIONS.md), [D54](DECISIONS.md)):

- Content is **data**, in a strict subset of KDL v2 read by Cardinal's own reader
  (`crates/cardinal/src/kdl.rs`, see *The reader*). No custom language yet.
- Anything that needs logic (resolvers, consideration inputs, selectors, conditions,
  truth functions) is a **named Rust function**, referenced from content by name and
  validated by the compiler (§4).
- The value is in the compiler: references, dense IDs, validation, fingerprint, overlays.
  Syntax can come later (§9).

## 1. Layout

One tree feeds six packs: **world** (what exists and how people live), **battle** (how
anything fights), **narration** (the words fights are told in), **story** (the patterns
observers recognise, [STORY.md](STORY.md)), **codex** (what is said of things, and their
static icons) and **telling** (the words the world is told in). The tree is organised by what a
thing is and where it belongs, not by which compiler reads it.

```
content/
  pack.kdl                 the packs' name and the floors they are built from
  ids.lock  battle.ids.lock  text.ids.lock
                           generated, committed: dense source-order IDs per pack
  rules/
    world/                 tuning, verbs, goals, methods, careers, considerations, traits,
                           facts, social, skills, chronicle kinds, storylets, population,
                           conditions, crafting, guilds, nerve ...
    battle/  text/         the battle pack's rules; the narration pack's settings, strikes,
                           endings and the terms and verbs of no one thing
    story/  telling/       observer patterns (pack "story"); sentences, templates and
                           biographies (pack "telling")
    codex/                 words for things that belong to no floor (pack "codex")
    statuses.kdl           statuses shared by the packs, kept by hand; statuses/ and
                           battle/body-plans/ hold the ones an import of cards brought
  arsenal/                 one file per weapon type (techniques, tells, the plain weapon,
                           its words); natural/ holds weapons creatures are born with
  apothecary/  larder/  garden/
                           remedies, tools, food and crops that belong to no floor, with
                           their codex
  cast/                    the authored people, one file each
  whimsy/                  conditions and chronicle kinds of the whimsy layer
  icons/                   <slug>.webp, one picture per item or creature
  floors/<n>/              everything of a floor: world.kdl (locations, edges, vendors,
                           encounter tables), boss.kdl, bestiary/<creature>.kdl, items,
                           quests, town (with each town's `cellar`), dwellings, lodgings,
                           workshop, larder, waters, game, gardens, library, dungeon,
                           moments, codex ...; floors 2 and up also have labyrinth.kdl
                           and field-boss.kdl
  cards/                   content-card packs as received (JSON); not compiled
experiments/               overlays for A/B runs and the scripts that judge a batch
```

### Which pack a declaration is for

A file says so in one of two ways.

- A file that is all one pack's starts with `pack "world"`, `pack "battle"` or
  `pack "text"` (everything under `rules/` is written this way). `pack "story"`,
  `pack "codex"` and `pack "telling"` are only ever written this way, in files of their
  own: a file's hash enters every pack it gives a declaration to, so a description beside
  a world declaration would change the world fingerprint each time it was reworded.
- A file about one thing holds each pack's part in a block, so that what the world knows
  of a creature, how it fights and what it is called are read together:

```kdl
// content/floors/1/bestiary/wolves.kdl
world {
    monster "Dire Wolf" {
        level 1
        drop "Wolf Fang" chance=700 quantity=5
    }
}

battle {
    family "wolf-jaws" { ability "bite"; ability "savage" }
    species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { /* ... */ }
}

text {
    term "species" "dire-wolf" "dire wolf" plural="dire wolves"
    verbs "fangs" family="wolf-jaws" { /* ... */ }
}
```

Each compiler reads only its own blocks. In a tree with a manifest every file must say
which pack it is for; a declaration outside a block in a file with no `pack` line is an
error. A directory with no manifest (a test layer, a scenario directory) is all one
pack's and needs neither. `a2_cardinal::export_facet(tree, "battle", dir)` writes one
pack's part of a tree as a plain directory, for tests that change one pack alone.

One thing is one file: a creature goes in `floors/<n>/bestiary/<creature>.kdl` and a
weapon type in `arsenal/<type>.kdl`, never split across directories. Story declarations
keep their own `rules/story/` files because their source must not affect the world pack
fingerprint.

Files are read in path order and declarations in file order; that order is ID order. A
directory named by a number sorts as that number (floor 2 before floor 10). `pack.kdl`:

```kdl
name "aincrad"
floors 1 2 3 4 5 6 7 8 9 10
```

Nothing under `floors/<n>/` is read unless `<n>` is listed. The world, battle and text
packs each have a root lock (`ids.lock`, `battle.ids.lock`, `text.ids.lock`) that Cardinal
regenerates from source order; commit all three. Story pattern indices are part of the
fingerprinted story pack and are saved with it.

The grammar of battle content is in [BATTLE.md](BATTLE.md) (Appendix E) and
[battle/AUTHORING.md](battle/AUTHORING.md).

### The codex pack

What is said of the world's things and what its creatures eat. Nothing in the simulation
reads it; the report shows it on item, place and creature sheets. A floor's is
`floors/<n>/codex.kdl`:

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

`item`, `place` and `creature` name things of the world pack from the same tree; `fodder` is
something eaten that the world pack has no entry for. `eats` names creatures, items or fodder (what
eats a creature is derived); a thing that feeds on nothing says `eats-nothing`. No two things share
a description. A thing's icon is the file `icons/<slug>.webp` for its name; there is no line for it.

The codex is the only place an item is described: the world pack refuses a `describe` on
anything a person can hold. What belongs to no floor is described beside its source
(`larder/`, `apothecary/`, `garden/` `codex.kdl`, `rules/codex/`). A place to live, a
water, a chest, a town and the other things that are not items keep the `describe` their
world declarations have.

### Commands

Every command takes tree roots, never single files; `a2-cardinal --help` lists them, each with a description
and an example (a bare `a2-cardinal` prints it too).

| Command | Does |
|---|---|
| `build DIR -o OUT [--overlay F]...` | compile the world pack (§8) |
| `build-battle DIR -o OUT [--with LAYER]...` | compile the battle pack; each `--with` layers a further directory on top (as the battle tests' rules layer does) |
| `build-battle-text DIR --battle-pack P -o OUT` | the narration pack, against a compiled battle pack |
| `build-scenarios DIR --battle-pack P -o OUT` | the scenario files |
| `check-bridge WORLD BATTLE` | the pairing of world and battle entries (§2) |
| `build-story DIR --world-pack P -o OUT`, `story-explain DIR STORYLET` | the story pack; why a pattern matched or missed |
| `build-codex DIR -o OUT`, `codex-gaps DIR` | the codex pack; every item, place and creature it leaves unsaid, every described creature with no sign, every one outside the food web, and every item and creature with no icon file (once there are any) |
| `build-telling DIR -o OUT`, `telling-gaps DIR` | the telling pack, against the world pack of the same tree; the kinds whose sentences still leave a recorded field unsaid |
| `release ...`, `calibration ...` | frozen release artifacts and calibration profiles ([RELEASE-PRODUCER.md](RELEASE-PRODUCER.md)) |

The separate `a2-cards` binary provides `inventory`, `pack-prompt`,
`check-cards`, `import-cards`, `icon-prompts` and `ost-prompt` (below). `make content` and `make battle-content` run the
builds into `target/content/`. `worldlab` and `battlelab` compile from a tree directly, and
`worldlab` runs the bridge check before it starts a world.

The inventory prints game-animal ids and names so a life-card `game` origin can refer to a
real animal.

### The reader

Accepted, exactly:

- **Nodes** with a name (bare word or quoted string), positional arguments and `key=value`
  properties, optionally followed by `{ }` children. A node ends at a newline or `;`. A
  property given twice is an error.
- **Values**: a one-line double-quoted string (escapes `\"` `\\` `\n` `\t`), a plain decimal
  integer (optional sign, digits only), `#true` or `#false`, or a bare word, which is a
  string. A bare `true`, `false`, `null`, `inf`, `-inf` or `nan` must be written
  `#true`/`#false` or quoted. A bare word ends at whitespace or any of `\ / ( ) { } ; [ ] " # =`.
- **Comments**: `//` to the end of the line.

Refused, with line and column: slashdash, block comments, raw and multi-line strings, type
annotations, floats, hex/octal/binary/underscored numbers, `#null`, line continuations,
unknown escapes and whitespace other than spaces and tabs. There are no floats anywhere in
content: fractions are permille, and costs and rates are integers.

Integers range from `-9223372036854775808` through `18446744073709551615`. Content
arithmetic uses signed 64-bit integers; unsigned upper values are for fields with an
unsigned 64-bit contract (scenario seeds, exercise budgets). A present integer outside a
field's range is an error, including optional fields. Line endings are normalised before a
file is read or hashed, so a checkout's newline convention never changes a fingerprint. A
declaration may hold only the fields and properties its category declares (`unknown field`,
`unknown property`).

### Errors

One line, printed after `error: `: `path:line: message` for a rule a declaration breaks,
`path:line:column: message` for a file that is not readable as KDL. A few whole-pack rules
(exactly one `population` block) name no line.

### Content cards

A large pack written outside the repository arrives as content cards: strict JSON, one
part per file, every number on a documented scale, every reference by id. A field no card
kind has is refused, and so is an unknown card kind. A directory holds one pack, of one of
these kinds:

- An **arsenal pack** says how the floors are fought: weapon types, techniques, statuses, body
  plans, creatures, bosses, items, quests, vendors and zones (`crates/cards/src/cards.rs`;
  [`docs/content/card-format.md`](content/card-format.md) is its field-by-field format, shown in the pack prompt and checked against the card types by a test). Parts: `shared` and `floor-01` to `floor-100`.
- A **life pack** says how they are lived on: scales, conditions, habits, traits, pastimes, the
  larder, materials, gear, recipes, books, chests, towns, dwellings and the cast
  (`crates/cards/src/life.rs`). Parts: `shared-rules`, `shared-larder`, `shared-cast` and
  `floor-01` to `floor-10`. A life card writes every field, `null` where a nullable field has
  nothing to say; chest `loot.items` may be omitted to mean no counted material rewards.
  Ingredient origins compile to `Origin`: `forage` names a compiled field location, `game`
  names an animal in the compiled game inventory, and `garden` has no id because a crop
  declares its yielded item. An arsenal card's forage source may also name a field-kind
  `zone` card in the same pack.
- A **frontier pack** rewrites floors of an arsenal pack and adds what they lack to be climbed
  (`crates/cards/src/frontier.rs`). It is read beside the arsenal pack it rewrites, as one pack in
  two directories, or in one if the arsenal parts are in it. A floor from the second to the tenth
  needs an arsenal part with its `floor` card in that pack, or the check refuses it by name. A floor
  above the tenth needs none: its frontier parts are a pack alone, over the files of its own that the
  tree holds ([A new floor](#a-new-floor-above-the-tenth)). The frontier-only `game-species` card
  records a noncombat species by id, name and floor. It is catalog metadata: import reports it and
  does not create a combat creature or a harvestable game record. The `material-source` card records
  a floor material's shop, trade, forage, game, boss-part or garden source when no combat creature drops it. It is
  validation metadata and does not change the compiled pack. A `utility-tool` card imports an
  ordinary world tool item with its recipe and shop stock, without a battle item or a game action.

| Command | Does |
|---|---|
| `a2-cards pack-prompt --world W --battle B --template docs/content/pack-prompt.template.md --examples docs/content/prompt-example --floors FIRST-LAST` | prints the request for an arsenal pack of floors FIRST to LAST (each 11 to 100) from the template, what the tree defines now (`inventory`), and the levels, money and counts of those floors from the ladder, so it is never stale; the example parts must themselves pass the check |
| `a2-cards check-cards DIR... --world W --battle B` | lists everything wrong with a pack of either kind, one line each as `part / kind id: what`; every directory a pack lies in is read as one pack |
| `a2-cards import-cards DIR... --into TREE [--dry-run] [--deepen FLOOR]...` | writes the pack into the tree as source; `--dry-run` changes nothing; `--deepen` also writes a hand-kept floor's field boss, new creatures and labyrinth levels |
| `a2-cards icon-prompts --world W --stratum S --template docs/content/icon-prompt.template.md --out DIR` | writes `DIR/board-NNN.md`, one prompt per 100 icons asked for the item and creature codex entries of the ten floors of stratum S (1 to 10), in floor then codex order; a name whose slug already has a file in `W/icons` is skipped and two names of one slug are one row; fails on an entry with no description or a floor the tree lacks |
| `a2-cards ost-prompt --template docs/content/ost-prompt.template.md --tracks docs/content/ost --deny docs/content/ost/denied-names.txt --out FILE [--split stratum] [--require-all]` | assembles the album mega-prompt from the track CSVs of [STYLE](content/ost/STYLE.md) §1, numbering the tracks in album order; `--split stratum` writes `FILE-<stratum>.md` for the global set and each stratum; fails with one line per problem on a duplicate or malformed id, a floor that is not its eight roles, a prompt over 900 characters, a bad bpm, length or loop, a non-ASCII byte, a placeholder or `### ` line in a field, or a denied name; `--require-all` also asks for all 100 floors and 48 global tracks |

A frontier pack is held, floor by floor, to the scales in `crates/cards/src/frontier_scale.rs`.
Floors 11 to 100 take their levels and money from `a2_content::ladder` ([LADDER.md](LADDER.md)).
The request and check read the same bounds, so they cannot differ. Floors 1 to 10 keep the six
levels their packs were written to; a floor outside 1 to 100 is refused.

A life pack is checked and imported against the tree with every floor it describes built, whether
or not `pack.kdl` lists it. Any import is tried on a copy twice before the tree is touched: as the
tree builds, and with every floor the tree holds.

The life check (`crates/cards/src/life_check.rs`) covers ids, references, closed lists, scales, the
economy closing, cast budgets and near-copy descriptions. Where a pack leaves the request on
purpose, `ALLOWANCES` holds an allowance for that one problem by its exact words (printed as
`allowed:`, not counted). Where the tree has taken over by hand what a card describes, a check
reports `superseded by what the tree keeps by hand:`.

`import-cards` writes an arsenal pack's weapon types into `arsenal/` (`arsenal/natural/` for what
creatures are born with), each shared status the tree lacks into `rules/statuses/<id>.kdl`, each body
plan the tree lacks into `rules/battle/body-plans/<id>.kdl` and each floor that comes with its
`floor` card, or that a frontier pack alone describes, into `floors/<n>/`; it never touches a floor
the tree already has by hand, nor `rules/statuses.kdl` and `rules/battle/body-plans.kdl`, which are
kept by hand and whose statuses and plans are not written again. Imported floors are not built
until `pack.kdl` lists them (after tuning with `battlelab sweep`). Of a life pack it writes every kind the
world pack has a table for except the cast, which stays with the files kept by hand. An import
writes the whole of its kind of pack, so what the pack leaves out is removed from the tree.
Rescaling is limited to the `stress` rungs (`(at + 50) / 10`) and `belief-age` (`at / 100`); a
modifier on a stat the game cannot hold yet is left out with a `//` comment naming it. Every file
an import writes carries `// Imported from content cards.` in its first lines, and importing again
replaces a file only while that line stands, so removing it keeps a file as hand-written.

### A new floor above the tenth

A floor from the eleventh to the hundredth is written in three kinds of step, each with its
check: the pieces its stratum shares, the files of its own that no card can say, and its cards.
Every step builds against the tree as it stands, so the order is the order below. `W` is `content`.

1. **The request.** `a2-cards pack-prompt --world W --battle W --template docs/content/pack-prompt.template.md --examples docs/content/prompt-example --floors 11-20`
   prints the ladder's levels, money and counts for those floors and everything the tree defines
   now. Its card format is the arsenal's; the kinds a frontier part adds (`level`, `zone-ground`,
   `creature-kinds`, `game-species`, `material-source`, `remedy`, `field-tool`, `utility-tool`, `dwelling`) are in `crates/cards/src/frontier.rs`, and
   `tests/cards/alone/` has a floor of each part.
2. **Shared pieces, by the stratum, before any floor of it.**
   - Cards in a directory of the stratum's own (`content/cards/<stratum>/shared.json`): weapon
     types with their moves and tells, creature weapons, statuses and body plans used across floors.
     A body plan used only by one floor belongs in that floor's bestiary part. Check shared cards with
     `a2-cards check-cards content/cards/<stratum> --world W --battle W`. The import writes a
     weapon type into `arsenal/`, a status into `rules/statuses/<id>.kdl` and a body plan into
     `rules/battle/body-plans/<id>.kdl`, each in a file of its own, and leaves what the tree has.
   - By hand, since no card says them: doctrines in `rules/battle/doctrines.kdl`, and an aptitude
     trait for a new held weapon type in `rules/world/traits.kdl` where the stratum wants one. A doctrine is data, a list of
     `rule do=... target=... when=...` lines over the predicates, quantities and selectors of
     `crates/cardinal/src/battle.rs`; it needs engine code only for a word that list lacks.
   - What a floor's cards then name: a held weapon type is one the tree has a plain weapon or a shelf
     weapon of, or the shared part gives a skill; a natural weapon is any weapon type the tree or the
     part defines; a doctrine is one the tree has; a creature kind is a tag the tree's creatures
     carry or a body plan of the tree or the part; a status goes on a target if it binds, tires, saps or
     hurts and on its user if it does none of these.
3. **The floor's own files, by hand, before its cards.** The import tries what it writes on a copy
   of the tree with the floor held and touches the tree only if that builds, so these files must
   build with none of the floor's cards yet. They name nothing a card makes. Each rule below is a
   build failure the order avoids:
   - `floors/<n>/town.kdl`: the `floor-life` block (weather, `weather-note`, `scarce`) with no
     `tempering-key`; each town or village as a `location` and a `town` block; the stair
     `floor-<n>-stair` from the boss room of the floor below; its vendors, one a smith. The vendors'
     stock is not written here beyond what a town sells by hand: the import puts the cards' weapons,
     armor, remedies, field tools and utility tools on their counters.
     - *A second settlement needs a road of its own.* Write an `edge` from the first town to it
       (floor 11's `floor-11-fold-road`). The cards' zones only exist after the import and join one
       town the tree holds, so without the hand road the build stops at `location graph is
       disconnected from the start`, and so does the import's trial build.
     - *`house-dish` and `house-drink` must name things that exist.* In `items.kdl` the dish is an
       `item` of kind `food` and a `dish` block (`savour`, `price`), the drink an `item` of kind
       `drink` and a `drink` block (`kind`, `strength`). Without the `item` the build stops at
       `unknown item <name>`, without the block at `its house-dish <name> is not a dish`. Their
       recipes belong in `larder.kdl`, which is written after the import.
   - `floors/<n>/items.kdl` and `workshop.kdl`: the materials its creatures leave (`item` with
     `kind "material"`, and a `material` of the same name with its stock and worth) and its other
     items. The item of a key (`kind "key"`) may be written now; its `key` block may not (below).
     The import writes `gear.kdl` for the cards' weapons and armor, so `items.kdl` stays the lane's.
   - `floors/<n>/dwellings.kdl`: its rooms, leases and deeds need only their town, so they may be
     written now. A dwelling with `feature "garden"` and no `plot` stops the build at `dwelling <name>
     has a garden and no plot`, and a `plot` for a dwelling without the feature at `plot <name> is the
     one garden of a dwelling with a garden`, so the feature in `dwellings.kdl` and the plot in
     `gardens.kdl` are written in one change or not at all. A dwelling of a card (`lodgings.kdl`)
     can never have one, since its plot would need a dwelling the import has not yet written; the
     check refuses the feature on a card.
   - The tree must then build with the floor held: `a2-cardinal build` of a copy whose `pack.kdl`
     lists floors 1 to `<n>`, which `scripts/floor-check.sh <n>` does before it reports what the floor
     still lacks. The check and the import read the tree the same way, with every floor it holds a
     directory for built, listed in `pack.kdl` or not. The check of the cards (step 4) reads these
     files too and stops at `the tree holds no floor <n>` without them.
4. **The floor's cards**, in `content/cards/pack-<n>/`: `floor-<n>-bestiary.json`,
   `floor-<n>-country.json` and `floor-<n>-places.json`, in that order.
   - *bestiary*: the floor's ordinary creatures, a floor boss and a field boss (floor 100 has
     no field boss), a `move` card for each move a creature or boss has (2 for a
     creature, 5 for a field boss, 9 for a floor boss), and a field-boss trophy weapon or armor when the book names one.
     The floor boss is the boss fought at the floor boss's level, the field boss the one a level
     below, as `a2_content::ladder` gives both. No creature says what it resists or is weak to
     (`resists` and `weak_to` are `[]`): the battle pack has no place for it, so the import refuses
     the card; the difference is the creature's `hide`. A creature is met in groups of four at most
     (`group_max` 1 to 4), and a part's `disables` is `[]` (the battle pack takes a technique away only with
     the equipment that grants it; see the card format's `breakable`). Key blocks may name a broken-part harvest from an ordinary creature or a boss.
   - *country*: the open and hidden country zones, the zone of the floor boss's room (`kind` `boss-room`, with no way
     written and not counted among the open zones: the stair from the last level reaches it), the
     plain weapons its smith sells and plain armor. Most floors ask for one piece for arms
     and one for legs; book-backed floors may add head, torso or shield pieces. The checker
     accepts head protection one point below the floor's usual minimum. A way to a town the
     tree holds names the
     town's id; two zones of the pack write a way from both ends with the same minutes; one zone
     leads to the first level of the labyrinth.
   - *places*: the three levels of the labyrinth (the first takes the labyrinth's id and is barred by
     the field boss), a `zone-ground` for each country zone except the boss room, one `creature-kinds`
     card, and the remedies, field tools, world-only utility tools and dwellings the book's final inventory specifies. Floors 88 and 96 each have two world-only utility tools. A dwelling has no `garden`: its
     plot is a hand file that needs the dwelling, and the dwelling needs the plot, so take
     `lodgings.kdl` over by hand when a lane adds gardens.
   - Check: `a2-cards check-cards content/cards/<stratum> content/cards/pack-<n> --world W --battle W`.
     The shared directory is read as what the floor is written against; only the floor's parts are
     checked. Every problem is `part / kind id: what`. Floors above the tenth are held to the ladder
     (`crates/cards/src/frontier_scale.rs`), so a count or a price is the ladder's. A floor's bulk
     material comes from one of its creatures or its item card names a forage, game, or garden origin.
     A named recipe ingredient must be an ingredient item from the same floor, a lower floor, or an unplaced staple.
5. **Import every pack together.** `a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected <each shared directory> <each content/cards/pack-<n>> --into W`.
   An import writes the whole of its kind of pack, so a pack left out is removed from the tree: the
   three shipped packs are always listed, then every stratum's shared directory and every floor's. It is tried on a copy first, as the tree builds and with every
   floor the tree holds built, and the tree is touched only if both build. What it writes for a
   floor: `world.kdl` (open zones, the boss room, the ways between them and the groups met), `bestiary/<creature>.kdl`,
   `boss.kdl` and `field-boss.kdl`, `gear.kdl`, `labyrinth.kdl`, `shelf.kdl` (remedies and tools),
   `stock.kdl` (what the tree's vendors sell of them), `making.kdl` and `lodgings.kdl`.
   A boss of a floor above the tenth is paid by the rule floors 5 to 10 follow, which the importer applies
   to the ladder: both bosses give a third of the experience the floor's level costs, to the nearest 50;
   the lord pays floor 10's lord (115,200 Col) in proportion to the top of the floor's kill pay on the
   ladder, to the nearest 10, and the field boss two fifths of that. Each technique a boss writes in its
   own file carries the tag of the pattern of every phase that throws it, which is what a briefing about
   that pattern teaches; a technique shared with another creature is written with that creature and
   cannot, so the import names each pattern no written technique carries. Each phase's reinforcement list
   compiles to species-specific `reinforcement` children; first-phase entries join encounter setup, and
   later entries arrive at their phase threshold.
   A boss is as hard to kill as floors 2 to 10 were tuned to make theirs, which the importer applies to
   the card's hit points on a floor above the tenth: its phases divide half of a floor boss's `hp` and
   five sixteenths of a field boss's, and its `scale "vitality"` is that share at 48 hit points a level
   of its card (4,375 for a floor boss and 1,041 for a field boss of the card's 8.75 and 3.33 times a creature of its
   level that floors 4 to 10 have; `blood` three quarters of it, `shock` and `poise` half). A floor boss
   asks a raid of three and a field boss one person, as on floors 1 to 10.
   The import prints its notes and, of the files it left as they were, only their count (`--verbose` names
   them). Reviewed cue wording that claims an unsupported two-grip action is corrected and reported in the notes.
   A note `comes out second under the doctrine` names a creature's own technique that a move of the
   same kind from its weapon type outranks; a heavy, area or skill signature move comes out only while the
   family's is not ready (`docs/battle/AUTHORING.md`, 'Writing moves a doctrine can use').
   Importing again writes the same files. The check can be run again on the imported tree and says the
   same as before the import: what the import wrote (the plain weapons on the smith's counter, the cues
   of the weapon types it defined) is not counted as what the floor had before the cards.
6. **The rest by hand**, which names what the cards made, so after the import:
   - In `town.kdl`, the `tempering-key` lines of `floor-life`, and each `vista`, which names a place
     of the cards' zones (before the import the build stops at `unknown location <name>`); an
     `errand` needs can name any `kind "material"` item declared in `items.kdl`, even when that item has no bulk-stock `material` mapping; ingredient, fish and key needs are also accepted. In `workshop.kdl`, the `key`
     blocks: each names a creature drop, a boss's direct reward, or a boss body-part harvest
     (`from how="drop" id="<creature>"`, `from how="boss-reward" id="<boss>"`, `from
     how="boss-part" id="<boss>"`), which exist only after the import (`unknown boss <name>`). A
     `tempering-key` before its `key` block stops the build at `its tempering-key <name> is not a
     key`, so the two are written together.
   - Then `dungeon.kdl`, `codex.kdl`, `whimsy-codex.kdl`, `whimsy-larder.kdl`, `moments.kdl`,
     `larder.kdl`, `waters.kdl`, `game.kdl`, `gardens.kdl`, `library.kdl` and `quests.kdl`.
     `scripts/floor-check.sh <n>` lists what is missing and reports `codex-gaps`.

   - A `chest` in `dungeon.kdl` may stand in a labyrinth, an open field or a hidden place. Its
     `item "<name>" <quantity>` lines name distinct materials with positive counts. Use `book`,
     `key` and `gear` for those dedicated reward kinds. `col` names its money reward.
   - A catch's `bait=` value in `waters.kdl` may name an ingredient in the `bait` group or a
     material item. Fishing consumes one held item for each baited attempt.

Floors 1 to 10 keep their arsenal packs and the old rules. `docs/battle/AUTHORING.md` is the guide
to writing the KDL a card cannot say.

**Genuine dishes of home** (`larder/favourites.kdl`) are not in a card pack: each is an epic food
that is some comfort food itself (`dish { home-food "..."; genuine #true }`), with no recipe, price
or shop; a chest may hold one. Every comfort food a background names must have one.

`content/cards/` keeps packs as received; each pack's README says what it was asked for, what was
imported and what was corrected. `whimsy/` holds the whimsy larder's cards, checked by
`python3 content/cards/whimsy/check.py`.

The arsenal and both frontier rewrites are one
import; omitting a rewrite would restore those floors to the arsenal's first draft:

```
a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content
a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --into content
```

## 2. Examples by category

The files are the examples: `content/rules/world/` holds one file per category,
`content/floors/1/` the world's places, items and creatures. What the files do not say:

- A **location** has `kind`, `safe`, `level-min`/`level-max`, `inn-price`,
  `encounters-per-hour`, `spawn-pool`, `respawn-per-hour` and `encounter-table`; `hidden
  #true` with `difficulty` makes it a Searching check; `tavern-session` takes minutes of the
  day; `monument` marks the Monument of Life. An **edge** names `from`, `to`, `minutes`,
  `hidden` and `encounter-rate`, and may carry a `difficulty` and `barred-by` a boss until
  it falls. A **monster** has no XP field: XP comes from danger.
- A frontier `Connection` with `barred_by` writes that boss gate on its world edge. The
  import keeps it separate from the labyrinth entrance and the tower stairs.
- A **labyrinth** (`labyrinth.kdl`) names its `entrance` edge and lists its `level`s in climbing
  order, each a location with the `stair` up from it and that stair's `difficulty`, which may not
  fall as the levels climb; `barred-by` on the first level shuts the entrance until the named field
  boss has fallen. A floor's **hub** is its first safe location in source order. A way between two
  floors that says nothing of what opens it is a stair, shut until the lower floor's boss has
  fallen. When `gate-fee` is above zero, Cardinal adds a 0-minute gate between every pair of hubs
  and refuses an authored route between two hubs (`crates/cardinal/src/lib.rs`, `labyrinth.rs`).
- Every **item** states one `rarity` (`poor`, `common`, `uncommon`, `rare`, `epic`,
  `legendary`), used by presentation only. A **quest** may `teach` facts when it is taken.
- A **fact** names a `truth` function from the registry (§4) unless its truth is `none`.
- **Game** is declared per floor in `floors/<n>/game.kdl` (`game "<name>"` with the fields in
  `GAME` in `crates/cardinal/src/life.rs`: `location` (an unsafe field), `meat` (an
  ingredient of the `game` group whose own `from` is `how="game" id="<a game that gives
  it>"`), `stock`, `regrow`, `wariness`, optional `hide`, `bone`, `from-hour`/`to-hour`,
  `weather`, and repeated `season`; none written is every season). A pack with game must
  have one `stalking "stalking"` rules block (`rules/world/stalking.kdl`). A `tool` of kind
  `game` names in `opens` the meat of the game nothing less than it takes. In the battle
  pack a `work-bout` of `kind="stalk"` lists the game it takes, and `check-bridge` refuses a
  world game in no stalking bout or in two, and a bout naming a game the world lacks.
- Each named fish in a catch table has exactly one line bout. A named fish with no catch row
  remains a world-side legend and does not need a fishing bout.
- Every **method** and **consideration** has `says`, the words a reader meets it by: a method's
  follow "chose to" (`says "hunt and sell the loot"`), a consideration's are a noun phrase (`says
  "the state of their purse"`). Every **scale** says which end is `better`. The simulation reads
  none of these.
- An input may take one typed `argument`, bound in the consideration (`input "can-slot"` with
  `argument "smithing"`). A step's `selector`, a goal's `complete` and `abandon-if`, and a
  step's `until` are registry names (§4) the compiler checks ([agents.md](agents.md)):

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

- A **condition** is a named, timed state on a person; a **habit** is something a person can
  come to depend on; a **scale** is the words for a number. Each takes its name as its one
  argument and its fields as children:

```kdl
condition "well-fed" {
    title "Well fed"
    slot "meal"                 // optional: meal, drink, stimulant, mood, sleep, bleeding or infection
    describe "A proper meal has settled hunger ..."
    lasts-minutes 600
    graded #true                // optional: held at a grade from 1 to 5
    modifier stat="fatigue-rate" kind="scale" amount=-15 per-level=#true
    in-a-fight "..."            // optional: what it does in a fight, as a sentence
    then "peckish"              // optional: what it becomes when it runs out
}
```

  A habit (`content/rules/world/habits.kdl`) has `gain-per-use`, `fade-per-day`, `tolerance-at`,
  `dependence-at` (levels 0 to 1000), `without` (the condition a dependent person gets on a day
  without) and `dry-days-to-clear`. A scale has `quantity`, `below`, `better` (higher, lower or
  neither: which end is to a person's good) and ascending `rung N "word" rank="I"` lines.

  A person holds one condition per `slot` (a new one replaces the old) and up to three that
  have none. A `modifier` changes one **person stat**, a closed set in Rust
  (`a2_content::stats::Stat`), spelled as a bare name (`fatigue-rate`, `xp-gain`, `haggle`,
  ...), as `family:argument` (`stress-gain:<cause>`, `speed:<skill>`, `proficiency-gain:<skill>`,
  `reach:<skill>`, `yield:<skill>`, `habit-gain:<habit>`, `family-gain:<weapon type>`,
  `enjoys:<pastime or food group>`), or as a fight attribute (`might`, `agility`,
  `endurance`, `perception`, `will`). A stress cause is a `stress-cause` the pack declares
  (`rules/world/nerve.kdl`). `kind` is `flat` (points) or `scale` (permille of the stat);
  `per-level=#true` takes the amount once per grade. A stat's value is
  `floor((base + flats) × max(0, 1000 + scales) / 1000)`; one source moves a fight attribute
  by at most the calibration's `fight_attribute_step`. The scales the runtime names
  (`ScaleName` in `crates/content/src/runtime.rs`) must be present.
- An authored `cast` member may carry `combat-multiplier N` (positive integer; omitted means 1),
  which multiplies world maximum HP at birth and level gain and the five battle attributes after
  personal modifiers (the battle pack's caps still apply). `affinity "<cast name>" 800` gives a cast
  member a directed initial affinity (-1000..1000) toward another authored member, each target at
  most once and never themself; it overrides a prior friend's affinity only, or else creates a
  non-friend tie with zero trust, familiarity and respect. Reciprocity is authored separately.
- A `rel-rule` with `memory #true` needs a `memory` declaration of the same name.
- An `incident` is one kind of particular act a person can hold of another
  (`rules/world/incidents.kdl`; [knowledge-and-social.md](knowledge-and-social.md#incidents)):

  ```kdl
  incident "kept-word" { deed "kept-word"; weight 150; cap 12; lie-allowed #false; }
  ```

  `weight` (1 to 1000) is what one of the kind counts for when a full store lets something go;
  `deed` is optional and names the deed kind the act is an instance of; `cap` is optional and
  bounds how many of the kind one person keeps (positive when written); `lie-allowed`
  (false when absent) says whether a teller may name someone else as the doer, which needs a `deed`. Kinds take dense IDs in
  `ids.lock`. A kind is recorded by naming it on a chronicle kind, beside that kind's `deed` line:

  ```kdl
  chronicle "saved" { actor "saved"; actor "rescuer"; deed "rescuer" "saved-life"; incident "saved" doer="rescuer" target="saved"; }
  ```

  `doer` is required and names one required person role, or a group role where `target` is one
  required person (each of the group is then a doer); `target` is optional and names another
  role, which may be optional or a group (each of a group holds what was done to themselves). A
  chronicle kind names an incident kind at most once. Unknown kinds, unknown roles, a doer that
  is optional or a group with no single target, a doer that is also the target, and a second line of the same kind are
  compile errors. `tuning`'s `incident-limit` bounds a person's store; it is not calibrated, so an
  overlay can set it, and `incident-limit 0` switches incidents off. `gossip-incidents`, uncalibrated for
  the same reason, is how many a person passes on in one tavern conversation, each way; zero keeps
  incidents out of tavern talk. A chronicle value may be typed `incident` (the kind an
  `incident-learned` records); the telling pack's word for a kind is the template `incident-<kind>`.
- An `impression` is what a person's own incidents of someone add up to
  (`rules/world/impressions.kdl`; [knowledge-and-social.md](knowledge-and-social.md#impressions)).
  IDs are dense and in `ids.lock`:
  ```kdl
  impression "let-me-down" {
      says "someone who has failed them more than once"
      about "doer"
      count "broke-word" "abandoned" {
          target "self"
          source "took-part" "saw"
          at-least 2
          within-days 14
          min-confidence 500
      }
      unless "kept-word" { target "self"; source "took-part" "saw"; at-least 2; within-days 30; after #true; }
      weighs "reply" -300
      weighs "approach" -200
      fixture {
          expect { incident "broke-word" day=3; incident "abandoned" day=11; }
          miss "at-least" { incident "broke-word" day=3; }
          miss "source" { incident "broke-word" day=3 source="told"; incident "broke-word" day=11 source="told"; }
      }
  }
  ```
  `about` is `"doer"` or `"target"`: the field of an incident the impression's subject is read
  from. Every clause is keyed by that subject, so a clause reads only the holder's incidents of
  one person and no clause can name anyone else. `count` names incident kinds; its block holds
  `target` (`"self"`, `"friend"`, `"any"`; default any), `source` (any of `"took-part"`, `"saw"`,
  `"told"`, `"read"`, `"board"`; default all), `at-least` (required, one or more), `within-days`
  (required, one or more: the age an act may have), `min-confidence` (permille, default 0) and
  `roots` (1 to 4, default 1: how many different people the counted incidents must go back to).
  What a count reads (once each however often told; a withdrawn incident counts for nothing) and how
  an impression is held are in [knowledge-and-social.md](knowledge-and-social.md#impressions). `then` is one more count, over incidents the holder came by after the earliest the
  first counted; `requires "<impression>"` asks that the holder hold that impression of the same
  person; `unless` is a count that stops the impression when met, with `after #true` over
  incidents come by after the latest the first counted. `weighs "<hook>" <weight>` adds a term
  at `"reply"` or `"approach"` ([agents.md](agents.md) §10). An offer storylet's role may also
  `require "impression:<name>"` ([STORYLETS.md](STORYLETS.md) §2); an impression with no `weighs`
  is valid only because a storylet requires it (`borne-out` and `warn-a-friend`).
  A `fixture` gives one `expect` case and at least two `miss` cases, each naming the clause that
  stops it (`at-least`, `source`, `target`, `roots`, `within-days`, `min-confidence`, `then`,
  `requires`, `unless`). A case is `incident "<kind>" day=<n>` lines: an act of the subject's,
  done to the holder unless `target=` says `"friend"`, `"other"` or `"none"`, taken part in or
  seen unless `source="told"`, when `root=<n>` numbers whoever saw it, `backed=<n>` a second
  person who saw it and said so, and `heard=<day>` the day the word came; `confidence=` and
  `withdrawn=#true` set those; `today=<day>` on the case reads it later than its last day.
  Cardinal reads every case with `a2_model::impression::Reading`, the function the simulation
  uses, and requires that `expect` makes the impression, that each `miss` does not, and that each
  `miss` does make it once the clause it names is taken out of the way (in the impression and in
  the one it requires), so a near miss falls short by what it says and nothing else. An
  impression whose counts ask for more than one incident needs a `miss "at-least"`; one that asks
  for `roots` needs a `miss "roots"`, and otherwise one that restricts `source` needs a
  `miss "source"`. The check runs in every compile of the world pack, so a missing or wrong
  fixture does not build (`a2-cardinal` depends on `a2-model` for it).
  Compile errors: no `about`; more than one `count` or one `then`; a missing or zero
  `within-days` or `at-least`; an unknown incident kind, source, target or hook; an impression
  that requires itself, one that requires it back, or one that itself requires another (depth
  two at most), or one of a different `about`; an impression with no `weighs` that no storylet
  requires; a missing fixture, or one that does not read as it says. `tuning`'s
  `impression-limit` bounds how many impressions a person holds; like `incident-limit` it is not
  calibrated, and `impression-limit 0` switches impressions off (none is held, so none weighs and
  `warn-a-friend` is never offered). `experiments/deep-sim/` has an overlay per switch. The other
  deep-simulation fields of `tuning` (`presumed-limit`, `answer-prior`, `approach-floor`,
  `expect-weight`, `withhold-roster`, `pooled-muster-briefing`) are likewise not calibrated.

### The battle pack beside the world pack

How a fight goes is not world content. Bodies, wounds, weapons, abilities, statuses,
doctrines and species are the battle pack's (`a2-cardinal build-battle`; grammar in
[BATTLE.md](BATTLE.md)), and the words fights are told in are the narration pack's. The world
pack names monsters, weapons, armor and draughts; the battle pack says what each is in a
fight by declaring which world entry it mirrors, in the same file:

```kdl
species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { ... }
equipment "anneal-blade" slot="main-hand" integrity=120 mirrors-item="Anneal Blade" { ... }
item "herbal-draught" ability="drink-draught" mirrors-item="Herbal Draught"
status "hungry" tags="carried" mirrors-condition="hungry" { ... }
```

`a2-cardinal check-bridge content content` fails unless every world monster, weapon, armor,
fight-use remedy and field tool has exactly one counterpart; every `mirrors` names something the world
pack defines; no condition is mirrored twice; every condition with an `in-a-fight` line either
modifies a fight attribute or `shaken-at` or has its one mirroring status; every fight attribute
a condition modifies is an attribute of the battle pack; and the battle pack has a `bridge`
block (who a player is in battle terms, how level, skills, fatigue and durability carry over,
and which fights are worth keeping). `worldlab` runs the same check before starting a world.

<a id="3-the-verb-set-mvp"></a>

## 3. Verbs

Each verb is declared once and drives the heuristic planner (as an operator), the human text client
(as a command, with its description), validation in `apply`, the resolver and the chronicle
templates. Core declarations are in `content/rules/world/verbs.kdl`; a subsystem's verbs sit beside
its rules (`bands.kdl`, `guilds.kdl`, `crime.kdl`, `medicine.kdl`, `verbs-relationships.kdl` and
others):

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

`kind "action"` is time-consuming (exactly one per turn); `kind "act"` is instant (any number
per turn; its minutes are normally 0). Durations and fatigue are in each verb's declaration,
not here. `attend` (used in methods) is a step macro over `travel` + `wait`, not a verb. The
text client's command list comes from the verb declarations ([protocol.md](protocol.md)).

### Actions

| Verb | Where | Resolver does |
|---|---|---|
| `travel(to)` | along a known route | moves; an edge with an encounter rate rolls encounters from the destination's table; a gate charges its fare |
| `rest(hours)` | safe place | fatigue/HP recovery; a bed away from home is paid once for the night |
| `hunt` | field, labyrinth | encounters, loot, XP, deaths, observations |
| `explore` | field, labyrinth | encounters + discovery rolls |
| `forage(hours)` | field | what grows there; fewer encounters than a hunt |
| `fish(hours)` | a water of the place | catch |
| `stalk(hours)` | a field with game | each hour each stalker may come on game, takes it in a stalking bout and dresses it: meat at the bout's grade, hide and bone to the bulk stocks; one head fewer for every kill |
| `hang-out(session)` | tavern | gossip session (bulk) |
| `make(recipe)` | a station for its craft | a thing, parts, a meal, a batch, one more plus on a weapon, a limb for someone who lost one; taking a made thing apart to learn it |
| `repair(item)` | safe town, Smithing | durability restore (own or a customer's item in custody) |
| `write-guide(facts)`, `copy-guide(item)` | safe town | creates or duplicates a guide item |
| `fight-boss` | boss room, raid or party | an attempt on the boss |
| `wait(until)` | anywhere | nothing; woken early by a counterparty's arrival, a message or a window opening |
| `rest-to-heal(hours)` | inn | rest, with wounds mending faster |
| `garden(plot, work)` | a garden plot one may work | `sow(seed)` a free plot in season (an allotment's rent paid), `tend` one's crop, `harvest` it when ripe |
| `treat`, `relax`, `picnic`, `confide`, `keep-wake` | safe place, pastime, view, friend | wounds set; a pastime eases; shared food; ease another's nerve |
| `relationship`, `care-for-spouse` | agreed place | an agreed date, wedding or reconciliation; staying with a spouse |
| `keep-counter(hours)` | the counter the actor keeps | serves whoever orders |

### Acts (instant; any number per turn)

| Act | Effect |
|---|---|
| `buy` / `sell(vendor, item, qty)` | system vendor trade (co-located); `buy-stock` / `sell-stock` for bulk |
| `take-quest` / `turn-in(quest)` | system quest giver (co-located) |
| `equip(item)` / `use(kind)` / `read(guide)` / `consume` | equip/read use unique item IDs; use consumes one owned stackable consumable by item-kind ID |
| `set-skill-slot(slot, skill)` | resets the replaced skill's proficiency |
| `set-policy(policy)` | reflex thresholds, tavern behavior and whether fights are by hand ([protocol.md](protocol.md)) |
| `npc-service(vendor, upgrade \| repair, item)` | the shop smith: a fixed fee, no rare work |
| `tell(to, facts)` | send beliefs (friends anywhere, others co-located); may be false |
| `propose(to, proposal)` | exchange, commission, pay, meet, escort, party-invite, friend, raid-sign-up, meal, lesson, apprenticeship and the other proposal kinds |
| `reply(proposal, accept / refuse)`, `withdraw(commitment)` | creates or declines a commitment; early exit from an obligation |
| `end-apprenticeship(with)`, `leave-party`, `announce-raid(boss, at, window)` | an apprentice leaves or a master releases; leave the party; establish an organizer's meeting and sign-up commitment (it spreads as ordinary beliefs) |
| `battle-move(option, instance, target, aim)` | the choice a fight waiting on a person asks for; stands where the action stands in a turn ([BATTLE.md](BATTLE.md#a-fight-played-by-hand)) |
| the rest | acts of subsystems sit beside their rules: home and store, counters and the tavern, bands, guilds ([GUILDS.md](GUILDS.md)), crime, relationships and whimsy (`bands.kdl`, `guilds.kdl`, `crime.kdl`, `violence.kdl`, `verbs-relationships.kdl`, `whimsy.kdl`, `rituals.kdl`, `content/whimsy/`) |

## 4. The Rust function registry

The names content may use for executable functions are listed once, in `a2_content::registry`
(`crates/content/src/registry.rs`):

| List | Used by |
|---|---|
| `INPUTS` | considerations: `view -> i32` |
| `SELECTORS` | method steps: `view -> Option<Binding>` |
| `CONDITIONS` | goal `complete` and `abandon-if`, method `until`: `view -> bool` |
| `METHOD_OPERATORS` and their arguments | method `step` verbs, and the `argument` each accepts |
| `RESOLVERS` | verbs: `world, episode -> Outcome` |
| `TRUTHS` | fact kinds: `world, key -> Option<i32>` |
| `VIEW_SELECTORS`, `VIEW_PREDICATES` | offer storylets: roles and `require`, read from the actor's own view only |
| `MAX_INTENTION_STEPS` | the most steps one intention may hold after sub-methods expand |

The pack stores **names**. The simulation implements every name in the list and Cardinal
refuses a pack that uses any other, so Cardinal needs no simulation code outside its tests and
the two cannot drift. At load the simulation fails fast if a pack names a function it does not
have. Registry order is kept out of the fingerprint. A name is added together with its
implementation.

## 5. Identity: the locks

```kdl
// generated by cardinal; dense IDs follow source order
monster "Frenzy Boar" 0
monster "Little Nepent" 1
verb "travel" 0
```

One lock per pack at the tree's root: `ids.lock` (world), `battle.ids.lock`, `text.ids.lock`,
each written by its pack's build. A directory with no manifest keeps its lock inside itself.

- Every build assigns contiguous IDs from zero per category in deterministic source order:
  files in path order, then declarations in each file, then overlay additions. Value patches
  preserve the target's position.
- A lock is a generated record of the current pack, committed for review. It does not
  constrain assignment, and stale rows disappear on rebuild. It is replaced atomically
  (temporary file and rename).
- Delete unused definitions directly; required references still fail validation. A `retired`
  property is rejected. The earlier append-only assignment survives only in a test path.
- IDs may be renumbered by any addition, deletion or reordering. Snapshots and chronicles
  require the exact content fingerprint; loading an old run against a changed pack is an
  error. Runtime player and item slots stay stable within a run.

### Generated player names

`population` requires one `given-names` and one `family-names` list. Cardinal generates the
Cartesian set (family-major, given-minor), rejects empty or duplicate components and duplicate
complete names, and requires at least as many names as spawned players; full-name declarations are
rejected. At spawn the keyed `Names` stream (`RngTag::Names`) shuffles the candidates and selects
without replacement, so equal seeds reproduce names. The authored cast takes the population's first
places (`cast #true`; the extended cast only from `cast-extended-from` people).

`population` may add `more-given-names` and `more-family-names`. They only append: the pairs of the
first two lists keep their IDs, the cast's handles follow them, and every pair that involves a `more-`
component follows the handles, so a locked name ID never moves when a pool grows. All four lists
together are checked as one pool (no duplicate component, no duplicate complete name) and may make
at most 65,535 names. The shipped pack has 100 given and 105 family names, 10,500 pairs.

## 6. Validation (every error is one line, `path:line: message`)

- Every reference resolves (locations, items, monsters, facts, curves, goals, methods,
  considerations, verbs, chronicle kinds, registry names). Every field and property is one
  its category declares.
- Curves have ascending x and at least two points. When automatic gossip is enabled,
  `gossip-worth-by-price` and `gossip-stake-by-relevance` must be active, start at zero and
  have nonnegative, nondecreasing bonuses.
- Every goal has at least one method; every method's steps reference valid verbs, goals,
  selectors and conditions; subgoal depth is 1; the expanded steps fit `MAX_INTENTION_STEPS`.
- Every verb has a resolver, a `describe` and valid durations, and every chronicle kind it can
  emit has a sentence in the telling pack.
- Fact kinds whose truth is not `none` have a registered truth function.
- An active relationship rule with `memory #true` has an active same-name memory kind.
- The start location is safe; the location graph is connected from it; the boss room is reachable;
  every labyrinth tier is reachable only through the previous one.
- Dangerous locations have an encounter table, a positive hourly rate and finite spawn pool, or
  are explicitly quiet with no encounter table and zero encounter, spawn and respawn values. Encounter
  tables have positive weights; weapons and armor have positive stats; a boss has phases with
  descending thresholds and a reachable room. Population distributions have valid ranges and every
  trait has one.
- A dwelling has at most 64 beds, the capacity of the native `household-formed` receipt (one
  joining tenant and 63 housemates); Cardinal and pack loading both reject larger ones.
- Tuning divisors and episode limits are positive, and a positive hourly hunt-fatigue cost is no
  greater than the smaller of `emergency-fatigue` and `fatigue-penalty-at`.
- A condition lasts 1 to 10080 minutes, names a known slot, and its `then` chain ends. A
  modifier names a known stat, stress cause, skill and habit; a `scale` amount is within
  ±1000 and a `flat` one within ±100; a fight attribute takes flat modifiers only. A habit
  satisfies `0 < tolerance-at < dependence-at <= 1000` and a positive `dry-days-to-clear`. A
  scale has 1 to 8 rungs in strictly ascending order.
- **Where food may come from** (`crates/cardinal/src/origins.rs`). No vendor stocks, creature
  drops, boss, quest or errand gives, and no key, ingredient or book table names as a find, a
  cooked dish or any food-kind item; the single exception is a `genuine` favourite from a
  chest. A boss part in the battle pack that yields a dish fails `check-bridge`.
- **Hazards and recipes.** `raw-risk "<condition>"` (optionally `chance=0..1000`) and `prepare
  "soak"|"boil"|"dress"` on an ingredient or fish; `prepare` needs `raw-risk`, and a food or drink
  recipe that names a prepared ingredient carries the same `step`. A recipe `ingredient` names an
  ingredient, a fish, a key or a drink (a drink only in a recipe that makes a drink at once with no
  cask; such a drink made with the mixing craft at a kitchen is one a bar mixes to order,
  `Content::mixed_to_order`). A look-alike uses `cooked-as` for a poisonous dish counterpart or
  `outcome="poisonous"` when it has no edible cooked form; its ingredient has no food group and
  cannot enter a food or drink recipe. A pack with look-alike doubles has the `ingredient-harm`
  fact.
- **Seasons of an ingredient.** An `ingredient`'s `season` lines name each season once and not
  all four (all year names none); they go to the side table `Content.in_season`.
- A world storylet is an offer (`kind "offer"`): every role is reachable from the deciding person
  through an indexed relation, it references only view-level predicates (never truth), and it
  carries an offer verb. Observe patterns are authored in the story pack ([STORY.md](STORY.md)).

## 7. The compiled pack

`Content` (`crates/content/src/lib.rs`) holds one direct-indexed table per category (locations,
edges, monsters, bosses, items, vendors, quests, recipes, dwellings, cast, skills, facts,
traits, goals, methods, verbs, conditions, scales and the rest), the tuning and population, the
names and the registry names used. A table's index is its ID. None of the words a reader sees
are in it: sentences and templates are the telling pack's (`crates/content/src/telling.rs`),
which carries the world pack's fingerprint and is outside it.

- Serialized with `postcard` behind the magic `A2PK` and `PACK_FORMAT` as a little-endian
  `u32`; **fingerprint = blake3(pack bytes)**. Any other format is rejected before decoding and
  the pack must be rebuilt from KDL.
- One `release-profile` block may set `interactive-scene #true`. In that world canonical scene
  position gates acts for every controller; the MVP overlay `mvp/tolbana.kdl` sets it and the
  balance packs leave it off. The flag is a one-byte trailer after the postcard payload, so a
  pack that leaves it off keeps the exact bytes and fingerprint it had before the flag existed.
- The other packs are framed the same way, each with its own magic and format constant
  ([STRUCTURE.md](STRUCTURE.md#4-the-contracts) owns the table).
- The fingerprint is recorded in every run's `meta.json` and checked on load.
- There are no silent defaults: the typed balance coefficients in `tuning` are all required, and
  a pack that omits one does not compile.

### Telling a chronicle event

A kind's sentence (`content/rules/telling/`) says what its event records. All of this is
enforced by `a2-cardinal build-telling`:

- **Say every field.** Each role and field of a kind's schema is named by its sentence, in a
  `{token}` or a clause about it, or listed in `unsaid="field,..."` beside the sentence with a
  reason a reader would accept, written as a comment above it. `{loc}` and `{reasons}` are
  structural; `{value}`, `{item}` and the pack's other words for a kind's first number or item count
  as naming it. Every wording of a kind (`name-2`, `name-3`) must do so.
- **The pending list.** `rules/telling/pending.kdl` has one `pending "kind"` line for each kind
  not yet held to the rule; it is empty now and stays for the next kind that cannot be finished
  in one change. Cardinal refuses a kind with an unspoken field that is not pending, and a
  pending kind that has none. `telling-gaps` lists the pending kinds.
- **Tokens.** `{role}` and `{field}` say who or what, an id in its pack's words (a place by its
  name, a goal and career by `goal-<name>` and `career-<name>`, a method by its `says`, a promise by
  its terms). `{+field}` is a number without its sign; `{#field one|many}` agrees a noun with a
  number. A clause is kept only when it has something to say: `{?name ...}` when the field is
  there, `{!name ...}` when it is not, `{>name ...}` and `{<name ...}` for a number above and below
  zero. Never write "nobody" or "nothing" for what was simply not there.
- **Words for ids.** `promise-<kind>` for each kind of proposal (the tokens each may name are
  `PROMISE_TERMS` in `crates/content/src/telling.rs`), `fact-<kind>`, `goal-<name>`, `career-<name>`,
  and `<kind>-<field>-<n>` for a number field whose values are codes
  (`rules/telling/chronicle-numbers.kdl`); a few codes are read from the pack instead
  (`World::number_words`). A stress cause is said by `stress-cause-<name>` (else the lives'
  `felt-cause-<name>`), a deed by `deed-<name>` where the pack gives the plain act, what a nerve gave way to by
  `nerve-entry-<name>` (a noun phrase after "it left them with") and what a drunk person let slip by
  `secret-<fact kind>`; Cardinal refuses a pack without the last two for every nerve entry and fact. A pack
  without one of the first four is refused. A reader never meets `name(args)`, a slug or a bare id.
- **Variants chosen by what the record shows.** A chapter title may have variants for a boss that only bars its
  own ground and for one person alone (`thread-title-boss-cleared-field`, `-alone`, `-field-alone`; `-many` for a
  scene with several people in the role); the most specific one the pack has is used. An optional `second` that
  names something (a home, a cause) is there whenever it was recorded, even as the first of its kind (0).
- **Retold events.** Some kinds are worded by what the record knows and the event does not hold
  (`a2_analysis::retelling`): the template is chosen from the record (a grief by what the mourner
  was to the dead, a boss's fall by who struck the last blow, a death by how it came, and so on).
  A retold template is a plain template of the pack that names its own tokens; the kind's sentence
  stays the wording for every other event. Variety is chosen by such features, never by the
  event's number: a numbered `sentence "kind-2"` is refused as naming no kind.
- **Reasons** are the clauses of `reason-*`: a cause that is an earlier event reads as that event's
  sentence, a belief as what it was a belief of, a promise as its terms. A wound that cites nothing
  is told with no cause.
- Rewording a sentence changes the telling pack's fingerprint and never the world pack's.

## 8. Overlays (A/B experiments)

An overlay is a KDL file applied after the base content. It patches a declaration by category
and name:

```kdl
// what if the Hollow held half as many groups, and the West Field more wolves?
patch location "Hidden Hollow" { spawn-pool 6 }
patch encounter-table "West Field" { group "Dire Wolf" count=1 weight=40 }
patch curve "uncertainty-danger-by-travel-minutes" { point 90 5 }
```

- A patch replaces the fields it names and adds those the declaration lacks. A field that
  repeats (`point`, `needs`, `group`, `stock`, `goal`, `consider`, `phase`, `drop`, `step`,
  `xp-danger`, `rung`, `standard`, ...; the list is in `crates/cardinal/src/lib.rs`) is matched by its first
  argument, and a condition's `modifier` by its `stat` and `kind`; a curve point or scale rung
  added between two others is inserted in order. A patch on a missing declaration, or one that
  matches a field ambiguously, is an error. `patch` is allowed only in an overlay. The
  single-block categories (`tuning`, `population`, `fighting`, `fare`, `expeditions`, `bands`, `guilds`)
  are patched without a name.
- An overlay may also declare new entities; it may not delete a declaration. Inside a patch, a
  line of a repeated field is taken out with `remove=#true` (`stock "Black Bread" remove=#true`);
  a line that is not there, or a field that is not repeated, is an error.
- Overlays apply in the order given and are recorded as `overlay/<file>` in the pack's sources,
  so the fingerprint covers base + overlays. IDs are not renumbered by a patch.
- `worldlab batch --overlay experiments/cautious-frontier.kdl --seeds 1..10` against the
  baseline, then `worldlab compare`, is the standard way to test a rule change
  ([TUNING.md](TUNING.md), `experiments/README.md`).

## 9. No custom language yet

Revisit only if methods routinely need logic a list of steps plus selectors cannot express,
if authors need expressions in content often enough that registry functions become trivial
wrappers, or if recognising narrative patterns needs chronicle queries the observe predicates
cannot express. The KDL definitions are then the corpus that says what the language must say.

## 10. Runtime references

Compilation and loading resolve executable names and the simulation's named facts, chronicle
kinds, curves, traits, skills, goals, careers, memory kinds, relationship rules and scales into
typed references. Playable compiled packs must retain every named definition the runtime uses;
an absent one is a compilation or load error. Kernel fixtures can build partial packs and keep
missing references as explicit options.

The reference table is derived state, outside pack serialization and the fingerprint. Code that
edits a pack directly must rebuild it with `Content::resolve_runtime()`; `World::new_shared`
rejects a stale table.
