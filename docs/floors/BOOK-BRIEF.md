# Floor book lane brief

What a lane that writes a floor's book (`docs/floors/NN-name.md`) is told once, here, so a lane's own
brief only names the floor. The recipe is [CONTENT.md §2](../CONTENT.md#2-how-a-floor-is-made); the
interfaces are [SPINE.md](SPINE.md); the roster and fighting ideas are the stratum sketch.

## Read first

`AGENTS.md`, `docs/CAMPAIGN-ASCENT-CONTENT.md`, `docs/CASTLE.md`, `docs/CONTENT.md` (§2 and §3),
`docs/WHIMSY.md`, the floor's rows in `SPINE.md`, its section of the stratum sketch, two finished books of
an earlier stratum as the measure (`11-taft.md`, `15-ansell-heath.md`) and the Lowlands' best
(`05-karluin.md`, `08-frieven.md`, `10-sazanka.md`). Books of neighbouring floors being written at the same
time are in other worktrees under `.work/wt/book-NN/docs/floors/`: read them to keep interfaces and avoid
repeated names.

## Standard

The best of floors 1 to 10 is the floor, not the ceiling. The fortieth thing is described as well as the
fourth. No filler, no sentence that could move to another floor and stay true, nothing generic, nothing that
contradicts the spine, CASTLE or the sketch.

## Rules learned in the pilot

1. In "who eats whom" name every creature, fish, game animal, plant, look-alike and fodder animal at least
   once, before the entries; later sections point back.
2. Item names collide with floors 1 to 10 and with sibling floors (Wild Thyme, Watercress, Juniper,
   Foxglove, Hemlock, Puffball, a water-dropwort look-alike). Grep `content/`, `docs/ingredient-judgement.tsv`,
   `content/ids.lock`, `docs/` and the sibling worktrees for every name; prefix with the floor's own grain; a
   poisonous double is never an umbellifer already used; grep every personal surname and list each one used.
3. "No numbers" means no stats and no levels; narrative counts are fine.
4. The labyrinth has one small tell per level, and the book states them.
5. Aim for about 400 lines. Books have run 430 to 580; over 450 means the tower and places are not being cut.
6. Say where the floor buys and sells what it must, from named floors (law 5).
7. Record what the book commits the KDL to: game entries, scarce wood, the three waters, and the ingredient and
   fish rows for `docs/ingredient-judgement.tsv`.

## Deliver

The book, complete per CONTENT.md §2 step 2 and CASTLE §3 and §9; then read it once as a stranger and answer
CONTENT.md §2's five questions honestly, fixing the book where it fails. Voice: plain, concrete, a little austere,
warm in small things; no jokes, no "long ago", no foretelling, no outcomes declared; a description true of one
thing. Check with `mdtool check --untracked`. A lane owns its book file only, runs no cargo, and commits as
`docs(floors): …` on its own branch, never pushing. Report the commit, every change to the sketch's roster or
interfaces, the surnames and invented item names used, the stranger-read answers and anything unsettled.
