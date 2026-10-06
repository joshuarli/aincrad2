# Expeditions: a party's run as one record

Status: **built.** The owner asked for dungeon raids in the history page with a summary
and a linked event log, and for dungeon runs with traps, hidden rooms and chance events.
This is the design it was built from; where the build differs it says so. What is
there now is described in [architecture.md §3](architecture.md#expeditions) (the record)
and [worldlab.md §9](worldlab.md#notable-expeditions) (the sheet).

## What is wrong today

A fight knows its episode. A chronicle event knows neither its episode nor its fight. An
episode is one action of one person and is gone when it ends. Nothing spans the actions
of one trip, so what happened on a party's outing can only be pieced together by time
and place. A raid is sign-ups, a muster and one boss fight. Chests and hidden routes
exist; traps and chance events do not.

## The record

One `Expedition` for every group that leaves a safe place together. It closes when every
member is home or dead.

- **Always kept**, about 120 B and 4 B a member for a finished ordinary outing: id, start
  and end, origin, deepest place, leader, company (alone, a party, or a raid against a
  boss), members, the lost, how it ended (home, turned back and why, fled, wiped out, the
  boss fell), and a fixed tally.
  *As built:* 136 B and 4 B a member, and not for every outing. Two hundred people make
  about 25,000 outings in 116 days, most of them walks between towns and an hour in the
  fields; kept whole, their headers alone were 17 KB a player and growing with the days,
  against a budget of 128 KB a player. So an ended outing that weighs nothing is counted
  (`OutingCounts`) and dropped, and of the rest a budget in content (`kept`) keep their
  headers. Its chronicle events still carry its id.
- **Kept while open, and afterwards only for the ones worth telling** (ranked as kept
  fights are, with a budget in content): the path, and an ordered typed log. A fight entry
  carries its `FightId`, what was met and how many, the result, harm, remedies, experience
  and col; every other entry points at its chronicle `EventId`.
- **Pointers into it:** `expedition: Option<ExpeditionId>` on `ChronicleEvent`,
  `FightRecord`, `Activity` and `Player`. On the chronicle that is one to three bytes an
  event, about 40 to 140 B a player a day.

## Where it hooks in

- Begin and end: `start_action` and the `Travel` arm of `complete_episode` in
  `crates/sim/src/verbs.rs`, beside the `departed` and `returned` calls.
- The log: `World::record` in `crates/sim/src/world.rs` stamps the expedition and maps the
  chronicle kind to a typed entry, so most of the log needs no other hook.
- Fights: the end of `engage` in `crates/sim/src/combat.rs`, at `retain_fight`. Deaths:
  `die` in the same file.
- Sizes: the exhaustive destructurings in `crates/sim/src/memory.rs`. `SAVE_FORMAT` bumps.
- The page: a `Ref::Expedition` in `crates/worldlab/src/report/sheets.rs` and a sheet
  modelled on `report/fight.rs`: a summary (who, where to, how deep, how long, how it
  ended, cost and takings, fights by outcome, finds), then the dated log, where a fight
  opens its battle sheet. Fight sheets, chronicle lines and life-story lines link back.
  A raid's sheet adds the announcement, who signed up and who came, the plan and whether
  it was right, the march and the aftermath.

## After the record

*As built:* [architecture.md §3](architecture.md#traps-hidden-rooms-and-chance). No
verb was added. A dungeon is met through `travel` (walk in: traps noticed in passing
or sprung, and what chance brings) and `explore` (search: traps looked for and made
safe, rooms found), and decided on through what a person holds: a trap believed to be
set is found. Four of the five chance events are things that happen to a group and
not offers one person makes another, so they are not storylets; the fifth, two groups
met in the dark, is resolved the same way for both groups at once.


Traps (pit, dart, snare, alarm, gas: what notices each, what disarms it, what it does),
hidden rooms, and a few chance events, from content tables per place, noticed and decided
on from each person's own view; where a trap or a room is, is a fact that can be told or
sold. A labyrinth level is a place (`crates/content/src/labyrinth.rs`).
