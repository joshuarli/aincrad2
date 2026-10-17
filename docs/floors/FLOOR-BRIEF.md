# Floor data lane brief

What a lane that builds a floor's data is told once, here. It follows the recipe in
[content-cardinal.md](../content-cardinal.md#a-new-floor-above-the-tenth), written from the pilot (floor 11), and
builds the floor from its book. Two lanes per floor, in order: FLA (hand files that must build first, the cards,
the import) and FLB (words, whimsy, larder, waters, game, gardens, library, quests, dungeon, and the re-import). A
lane owns only `content/floors/<n>/` and `content/cards/pack-<n>/` and, for FLB, the floor's rows of
`docs/ingredient-judgement.tsv`.

## Standard

The best of floors 1 to 10 is the floor, not the ceiling; the fortieth entry as good as the fourth; no filler,
nothing generic, nothing that contradicts the floor's book, `SPINE.md` or its sketch. Words are to the standard of
floor 1's and floor 10's codex: a thing's source, look and use, true of that thing alone.

## Tools

Binaries are prebuilt in `/Users/josh/d/aincrad2/.work/bin-new` (`a2-cards`, `a2-cardinal`); set
`A2_BIN=/Users/josh/d/aincrad2/.work/bin-new` for `scripts/floor-check.sh <n>` from a worktree. A content lane runs no
cargo. Scratch lives under `.work/tmp` in the worktree, never `/tmp`.

## Checking a pack

`a2-cards check-cards` reads every directory given as one pack, and the pack's cards name places in the floors
below it. Pass the stratum's shared directory and each earlier pack whose places the pack names (pack-11 for pack-12):
`a2-cards check-cards content/cards/marches content/cards/pack-11 content/cards/pack-<n> --world content --battle content`.
Checking `pack-12` alone fails with `unknown location Gorley's Counting Room`, a place in `pack-11`.

## What the pilot found (apply it)

1. **Counts are the ladder's.** The checker asks for exact counts: the stratum's volume of ordinary creatures, six
   open zones and the boss-room zone, four remedies of four kinds, two field tools, three tower levels, the dwellings
   with their beds. `a2-cards pack-prompt --floors <n>-<n>` prints them.
2. **Encounter groups are at most four.** The check refuses a creature card whose `group_max` is above 4 (and a
   `group_min` of 0 or above `group_max`); a boss's group is 1. A field boss's `raid-min-size` is 1 and the floor
   boss's 3 (the importer writes both). Crowds are made inside a creature (a swarm body) or by a boss's adds.
3. **Doctrines reach only some moves.** A doctrine names the tags basic, skill, heavy and area; moves of kind
   defensive, mobility or utility never fire under them, and a heavy move is unreachable under bold, skilled, cautious,
   wolf-pack, vanguard or captain. Write every signature move as skill, heavy or area matched to the creature's
   doctrine, with rests so the second move comes out, and read `docs/battle/AUTHORING.md`, 'Writing moves a doctrine
   can use'. Nothing checks this: the card check only requires that the doctrine exists, and the import's only
   related output is the shadowing note of item 11. Match the tag to the doctrine by hand.
4. **No `resists` or `weak_to` on a card.** The battle pack has no field for them; the check refuses them. A weakness
   is a `hide` with nothing against that kind of harm. A breakable part's `disables` is refused when it is not
   empty (item 13).
5. **A new cue is named for the creature** unless the tree or the shared part defines it.
6. **Order.** Hand files first (`town.kdl` with a road between settlements, `items.kdl` with the house dish and drink
   items, `workshop.kdl`), build with the floor held, then cards, then import every pack together, then the files that
   name what the import made (keys, tempering keys, dungeon chests, library, errands that need creatures), then
   re-import so `making.kdl` gains `in-book`. A garden feature and its plot are written together, never on a card's
   dwelling. The import is `a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected
   content/cards/pack-05/corrected <every shared directory> <every content/cards/pack-<n>> --into <tree>`: a pack left
   out is removed from the tree.
7. **Shared stalking lists.** Game animals go into `content/rules/battle/work-stalking.kdl` (the `game` line of the
   bout that takes them) as well as the floor's `game.kdl`; the bridge check fails without them. The integrator
   merges those lines; add yours at the end of the line.
8. **Named fish bouts** go in a `battle { }` block of the floor's `waters.kdl`, not the shared bouts file.
9. **The compiler cannot say** a water's dry months, a game's two hours of day, or a find's frost; use the nearest
   thing it can say and note it in the report.
10. **Judgement rows.** Each new ingredient and fish gets a row in `docs/ingredient-judgement.tsv` (floors column
    included); a double harms certainly, raw or cooked. A thing a book calls safe and hides a harm in must say so in
    its codex line.
11. **A natural weapon's family also grants its own heavy and area moves**, and under a tag rule the lowest ability id
    wins, so a shared family's heavy comes out before a creature's own signature move. Give a creature its own family
    name, or expect the shared heavy first. The import prints a note for each ordinary creature of a ladder floor
    whose own move is outranked this way (item 13). The Marches' shared part already holds plain families of one
    basic move and nothing else (`boar-tusk`, `wing-buffet` and the rest, listed on the stratum page); a creature
    with a signature move takes one of them, or a family of its own added to the shared part.
12. **A boss's cadence is its cooldowns.** A heavy that should come after n light moves needs a cooldown of about the
    heavy's total ticks plus (n - 1) light cycles. Work it out for each boss from the move lengths; the book's 'two
    strokes and the third' must be what the numbers do.
13. **`breakable.disables` must be `[]`** on floors above 10: the check refuses a non-empty list (and an id that is
    not one of the creature's moves). The import grants all of a creature's own moves through its first natural
    weapon, so breaking the part that weapon is mounted on removes every one of them and breaking any other part
    removes none; say in the book and the codex only what that does, or split the weapon. The import also notes
    each ordinary creature (not a boss) whose own move a same-kind move of its weapon family outranks ("comes out
    second under the doctrine"), when the doctrine asks for that tag: read those notes. A note is not a failure;
    the fix is a weapon family of its own or a move of a kind the doctrine does not ask for.
14. **Review lines for the reviewer:** no sentence shared across codex entries (a five-word-gram duplicate scan is
    fast); do not claim a recipe, use or custom a book does not teach; a hide, not `resists`, carries a weakness; a
    creature's hated taste is not something its own floor is carpeted in.
15. **The workshop's plain-gear models belong to FLA.** Write them in `workshop.kdl` with the other hand files that
    must build first; FLB adds the keys, recipes and books the words and quests name.
16. **The sim's judgement test reads the codex.** Each reason an ingredient or fish is not safe must appear verbatim
    in a codex line of the thing, and an ingredient whose `prepare` is `soak` or `boil` needs that step in every
    recipe that uses it.
17. **A dish ingredient cannot be a drink.** A dish that wants wine or cider takes the grape, the apple or the
    vinegar; the drink itself is its own item.
18. **A fish key's `from how=fish id=` takes the water's name,** not the fish's.
19. **The stair chain makes `check-cards` need every pack from 11 up to the floor,** because the stair of each floor
    starts from the boss room of the one below: `content/cards/marches content/cards/pack-11 ... pack-<n>`.
20. **Six open zones is the rule.** A place the book names beyond the six zones and the boss room is a hidden room
    of a zone or a water fished from a nearby town, never a seventh zone; say which in the report.
21. **Shared lines conflict at merge.** The rows of `docs/ingredient-judgement.tsv` and the lines of
    `content/rules/battle/work-stalking.kdl` are edited by every floor: append at the end of the line, keep both
    sides at a conflict, and do not reorder.
22. **Do not edit `.git/info/exclude`.** It is shared by every worktree; scratch lives under `.work/tmp`, which is
    already ignored.
23. **The import lists pack-01, pack-04/corrected, pack-05/corrected, every shared directory (marches, lakes and any
    later stratum's) and every floor pack, never pack-02 or pack-03:** they conflict with pack-01.
    `check-cards` takes the shared directories and the floor packs, never pack-01: it reports 36 spurious problems.
24. **Delete `content/floors/<n>/making.kdl` before a re-import,** or plain gear loses its books.
25. **A re-import also rewrites other floors' generated files.** Revert all but your floor's before committing.
26. **`a2-cards pack-prompt` fails with the examples directory** (a status already exists). Print it with an empty
    examples directory.
27. **The importer writes `shelf`, `world`, `boss`, `field-boss` and `labyrinth`.** They are not on the hand-file
    list; do not write them by hand.
28. **A key taken from an ordinary creature's part lists that part in `breakable`.**
29. **Each boss has exactly one phase with reinforcements.** The check requires it.
30. **A creature's weapon family comes from `content/cards/<stratum>/shared-families-NN.json`.**
31. **A stair's `from` is the lower floor's boss room, spelled exactly,** with the 'The' when the name has one.

## Deliver

FLA: the tree builds with the floor held and `scripts/floor-check.sh <n>` reports only FLB's files. FLB:
`scripts/floor-check.sh <n>` exits 0 (`0 unsaid`). Commit in steps as Conventional Commits (`feat(content): …`) on
your own branch, bodies say why, never pushing. Report the commits, what each check said, defects found in the
recipe or tooling (exact command and output), every departure from the book, what the reviewer should look at
hardest, and what is unverified.
