# Card pack 01: shared arsenal and floors 1 to 10

Received 2026-10-05 in two pieces: `shared.json` (pasted) and `floor-01.json` to
`floor-10.json` (`aincrad-floors-01-10.zip`, with its `COUNTS.txt`). The files here
are as received.

761 cards: 16 weapon types (10 held, 6 that creatures are born with), 193 moves,
10 statuses, 10 body plans, 9 floors with 90 zones, 113 monsters, 9 bosses, 79
weapons, 49 armor pieces, 116 items, 30 quests and 37 vendors, and additions to
floor 1 (5 monsters, 7 weapons, 4 armor pieces, 8 items, 3 quests, 1 vendor).

## Where it went

The original `a2-cards import-cards content/cards/pack-01 --into content` import
wrote 162 ordinary source files carrying `// Imported from content cards.`:

- `content/arsenal/<type>.kdl` and `content/arsenal/natural/<type>.kdl`: one per
  weapon type, with its techniques, tells, a plain weapon of the kind and its words.
  These are built into the packs now.
- `content/rules/statuses.kdl`, `content/rules/battle/body-plans.kdl`: built now.
- `content/floors/2/` to `content/floors/10/`: `world.kdl`, `items.kdl`, `quests.kdl`,
  `boss.kdl` and `bestiary/<creature>.kdl`. All ten floors are now listed in
  `content/pack.kdl`. Mechanically reviewed body, status and weapon files have
  transferred to manual ownership, so reimport preserves their authored changes.

Importing again replaces a file only while it still carries the mark; remove the
mark from a file to keep it as yours. `IMPORT-NOTES.txt` lists everything the import
left out or changed and why.

## What was not imported

- **Floor 1's additions** (`floor-01.json`). Floor 1 is tuned by hand and built into
  the MVP; new creatures, shop weapons and quests there change a calibrated world and
  are to be added deliberately. Two of its armor pieces also name sources the pack
  never defines (`moss-turtle`, `kobold-slinger`).
- 18 quests that ask for something other than one item for one item, which is all a
  world quest can say.
- What each creature resists or is weak to, and what breaking a part of an ordinary
  creature yields: the engine has no place for either yet.

## What the import changed

- A status applied "at 450‰ for 70 ticks" is applied every time for 31: the engine
  has no chance to apply a status.
- A creature's heavy or area technique with no cooldown is given one (300 or 400
  ticks), or it would be the only thing the creature did.
- A parting blow has no wind-up, so its tells are dropped.
- Consumables that do not heal are carried as materials.
- Boss pattern names repeat across floors, so all but the first are told apart by the
  boss's name.

## State at the original import

The following observations describe the original imported pack, not the current
production content (re-measure with `battlelab sweep` and `worldlab batch`):

- **Not calibrated.** Three level-10 adventurers kill two level-10 Trembling Oxen in
  200 of 200 fights without a death. Creature numbers are derived by rule from the
  cards (see `crates/cards/src/import_floors.rs`); each floor needs `battlelab
  sweep` scenarios and tuning before `pack.kdl` lists it.
- **Templated writing.** 108 of the 122 creatures share one sentence of lore and one
  tell with only names changed, 108 share the verbs "struck, battered, cut", and all
  nine bosses name their phases "Opening Measure", "Broken Rhythm" and "Last Gate".
  The structure is sound; the words are placeholders.
- **A boss's briefing teaches nothing yet.** Patterns are named, but the techniques of
  each phase do not carry the pattern's tag.
- Armed humanoids are written as creatures with a "natural" sword; the import gives
  them a held weapon of that type.
- The world simulation ends when the first floor's boss dies. Nothing yet carries
  players up a floor, so floors beyond the first are reachable only in `battlelab`.

## Mechanical wording review

The received JSON remains archival. The importer reports exact named wording
corrections for six move labels and four cues which asserted two-hand allocation
without a technique grip requirement. Each correction replaces that specific
received label/cue with the corresponding hewing, placed, overhead or giving-ground
wording; it changes no timing, power or effect. Unknown functional claims still
reach Cardinal and must prove their own contract. Two-hand weapon-type and equipment
terms emit a typed claim backed by the card's actual hand demand. The concrete
conversion table is in `crates/cards/src/import.rs`, and emitted corrections are
recorded in the import notes.
