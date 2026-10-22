# Authoring floor content

Use the floor's book, its stratum page and the [spine](SPINE.md) together. The
[authoring sequence](../content-cardinal.md#a-new-floor-above-the-tenth) owns file
ordering and import commands; [Content](../CONTENT.md#2-how-a-floor-is-made) owns
the floor's voice, ecology and review standard. This guide covers hazards found
while importing floors above the tenth.

## Import and shared data

Build the hand-written foundations before cards, then import before writing files
that refer to the generated creatures, places and items. A garden feature and its
plot must arrive together. Use the lower floor's actual boss-room name for the
stair, including any leading "The".

An import replaces its whole kind of pack. Follow the complete-pack recipe in the
authoring sequence: omitting a pack removes its generated content. Review every
changed path after importing; an import for one floor can rewrite other floors.
Keep corrections in the cards while their outputs retain the import marker. The
[importer](../../crates/cards/src/import.rs) owns replacement and trial-build
behavior; [identity](../content-cardinal.md#5-identity-the-locks) explains why locks
are regenerated rather than merged by hand.

Keep plain-gear recipe models in `workshop.kdl`. When adding books, re-import so
generated recipes gain teaching links. Earlier floor work needed the floor's
generated `making.kdl` removed before a re-import to avoid losing those links;
verify them afterward. The current model selection is `making` in
[import_frontier.rs](../../crates/cards/src/import_frontier.rs); this historical
workaround still needs a regression case before it can be retired.

Game animals also need their stalking bout in the shared
`content/rules/battle/work-stalking.kdl`; named-fish bouts belong beside their
water. Preserve other floors' entries when editing shared stalking lists and
[ingredient judgements](../ingredient-judgement.tsv). Food hazards, preparation
and codex reasons are owned by [Cooking](../COOKING.md#6-ingredients-hazards-and-look-alikes)
and its [judgement checks](../../crates/sim/src/life/larder/hazards.rs).

## Checks

From the repository root, build the content tools and check the floor, for example:

```sh
cargo build --profile iteration -p a2-cards -p a2-cardinal
scripts/floor-check.sh 11
```

The script needs `rg`, `jaq` and `rsync`. It selects the iteration binaries when
available; `A2_BIN` selects another directory. Its full checks and binary selection
live in [floor-check.sh](../../scripts/floor-check.sh). Success is exit status 0.
Floors 93–100 require the whole held tree because floor 93 refers to floor 94's
Seed Ape:

```sh
scripts/floor-check.sh 93 --all-held
```

Use `a2-cards pack-prompt` with the arguments in the authoring sequence for current
counts and bounds. [frontier_scale.rs](../../crates/cards/src/frontier_scale.rs)
owns them; [frontier_check.rs](../../crates/cards/src/frontier_check.rs) owns card
validation, including boss phases and reinforcements. When checking cards directly,
include their shared directories and preceding floor packs: the stair chain names
the lower floors' places. The floor-check script assembles that list.

Prompt examples are checked against the current tree. Earlier examples collided
with already defined statuses; if that recurs, pass an empty examples directory
and record the validation error rather than treating the old example as valid.

## What still needs review

A successful compile does not show that a creature uses its signature moves or
that a boss follows the book's cadence. Review importer notes and follow
[Writing moves a doctrine can use](../battle/AUTHORING.md#writing-moves-a-doctrine-can-use).
Choose moves the doctrine can reach, account for weapon-family moves taking
priority, and derive the cadence from move lengths and cooldowns. Check that a
part's promised effect agrees with the equipment lost when it breaks.

Write each codex entry from the thing's source, appearance and supported use.
Do not invent a recipe or custom the book does not teach, reuse another floor's
sentence shapes, or place a creature's hated plant throughout its own habitat.
The First Company, rimfall and moment constraints remain in
[Whimsy and ecology](../CONTENT.md#whimsy-and-ecology).

Record departures from the book where the book is maintained. Some distinctions
still have no direct field: a water's dry months, two separate daily game windows,
and a find's frost condition. Check the current
[life declarations](../../crates/cardinal/src/life.rs) and
[find declarations](../../crates/cardinal/src/life/whimsy.rs) before approximating
them. State the supported behavior in the codex and preserve the missing behavior
as a limitation; an approximation is not an implemented mechanic.

For review, record the exact commands and outcomes, importer notes, departures from
the book and anything unverified. A floor that builds still needs the fight sweeps
and world evidence described in [Fitting a floor to be climbed](../CONTENT.md#fitting-a-floor-to-be-climbed).
