# Balance: current settings and why

This document records why the shipped settings are what they are, so a tuner knows what a
change trades away. Values live in code and content, not here: `CALIBRATION` in
`crates/base/src/calibration.rs`, `content/rules/world/{tuning,crafting,nerve}.kdl`,
`content/rules/battle/{bridge,rules}.kdl` and each floor's `world.kdl` and `boss.kdl`. How
to change and judge a setting is in [TUNING.md](TUNING.md). No setting has passed a
population qualification yet.

## Calibration in force

Every multiplier in `CALIBRATION` is neutral except these:

- **Encounter frequency is halved** and **ordinary drop quantities doubled**
  (`supplies.encounter_frequency`, `supplies.drop_quantity`): fewer fights per hour make
  each decision between fights count, and the doubled quantities offset the lost drops. Drop
  chances, XP and col per fight, boss rewards and combat difficulty are unchanged.
- **Raid notice is doubled** (`pacing.raid_notice`), so companies have a day to gather;
  storylet announcements keep their authored start window.
- **Guild coordination weights are doubled** (`guilds.coordination_weights`): held aim
  priority and membership and standing benefit, cost and grievance weights.
- **Raid grace** is three hours and **gossip** two facts (`tuning.raid_grace_minutes`,
  `tuning.gossip_facts`; the latter pins the authored value).

## Character progression

Character level grows logarithmically in lifetime XP: each advance costs a fixed multiple of
the last (`xp-first-level`, `xp-growth`), with no floor cap and no level teleport.

Encounter XP is `encounter-xp` times the `xp-danger` share for the effective level
difference (nothing from weaker enemies) times the `party-xp` multiplier. The party table
is steep (a solo win pays double) so a challenging win is consequential and fewer victories
are needed per level; skill practice follows danger, not the party table.
Floor boss XP is in each `boss.kdl`; quests reward items and knowledge, not XP. A world
level adds four points of combat experience in the battle bridge (`bridge.kdl`).

Skill gains per practice (`*-skill-gain` in `tuning.kdl`) are scaled by remaining headroom;
larger encounter XP buys levels, not faster mastery. Craft practice is scaled by the work's
tier (`craft-practice-by-tier`), and work stops teaching above its tier's ceiling
(`craft-training-ceiling-by-tier`); proficiency above a ceiling is kept. Repair, tempering,
disassembly and ordinary making share the policy, so cheap repeated work reaches adequacy,
not mastery. Only rare-or-better output at quality V is a masterwork.

## Encounters and supply

A hunting ground starts with its `spawn-pool` of encounter groups; each `DayStart` event
(`crates/sim/src/world.rs`) it gains `respawn-per-hour` times the minutes elapsed, capped by
its pool. Replenishment is daily, not hourly; changing that cadence is a pacing contract
change. A hunt is a one-hour episode (`hunt` in `verbs.kdl`), so a person decides between
fights instead of grinding a long block. The pool is a real cap on a crowd: a population
that outgrows the authored groups waits for refills.

## Travel, exploration and dungeons

Boss rooms are near their towns, so what holds a floor back is gathering and coordinating a
company rather than walking.

- Labyrinths have two tiers on Floor 1 and three on Floors 2 to 10, each tier unavoidable on
  the boss approach.
- On Floors 2 to 10 the field boss bars the labyrinth entrance (its fall opens the way in).
  Main labyrinth passages are not hidden: people learn them by ordinary perception at
  adjacent locations.
- Each floor has its own compact graph (`edge` declarations in
  `content/floors/<n>/world.kdl`); on Floors 4 to 10 every edge is five minutes.
- Exploration takes `explore-minutes` in the field and `dungeon-explore-minutes` in a
  labyrinth; exposure, fatigue and practice follow the time actually spent.

## Bosses

Guild and company cooperation is meant to be the main source of strength against a floor
boss; a solo clear does not count toward that goal.

- All ten floor bosses ask for three raiders at one level above their floor. Phase HP,
  vitality and blood scales and recommended power are sized so a prepared company of three
  at the ask usually wins at a real cost and a lone fighter loses. Floors 4 to 10 carry
  shock and poise scales about twice Floor 3's, without which a boss could be interrupted
  again and again after one miss.
- The prepared reference parties are in
  [boss-party-budget.kdl](../tests/battle/scenarios/boss-party-budget.kdl) (`battlelab sweep
  boss-floor1-prepared`): ask level, local gear, two draughts each, a true, stale or absent
  briefing, a company of one to four. When the budget was set, three people with a true
  briefing won 79 to 100 of 100 seeds per floor (Floor 5 lowest), four at least 98, and solo
  attempts always lost; those counts have not been re-measured against current content.
- Field bosses on Floors 2 to 10 admit one person at their level ask and are stronger entry
  encounters that a prepared fighter can still clear alone.
- Asterius's axe is power 10: at its original power 15, three-person companies lost 14
  members in 20 fights against 2.
- On Floors 2 and 3 a true briefing beats a stale one by no meaningful margin.

## Nerve and the named cast

- Positive world and battle strain gains are halved after personal modifiers (`gain-share`
  in `nerve.kdl`); relief, daily fade, thresholds and medical rules are unchanged.
- Kirito and Asuna carry `combat-multiplier 5` and reciprocal +800 affinity
  (`content/cast/`), an intentional difficulty choice for the leads.

## Combat

The blunt sever threshold sits well above the edged ones (`channel` rows in
`content/rules/battle/rules.kdl`) so blunt and edged injury profiles stay distinct.

## Open

- No candidate has passed the population qualification stages in [ROADMAP.md](ROADMAP.md). The raid
  board of [D199](DECISIONS.md#d199--post-a-raid-call-at-its-meeting-place) is the furthest: on twenty
  fresh seeds (201 to 220) with 200 people it cleared all three floors in 60 days in 18 (interval 70
  to 97 percent), where the unchanged tree cleared one of eight screen seeds. With 500 people and
  five floors it cleared floor 5 in 60 days in 2 of 20 (interval 3 to 30 percent) against the 18
  asked; the 1,000-person stage was not run. Every seed that fell short had cleared floors 1 to 4
  and run out of days or sign-ups on floor 5. Floor 2 takes about 18 days where later floors take
  about 11, and few people know a route to its boss room early (none at day 12, a third at day 20).
  That is not the cause: posting the way to a boss room in every town once anyone had stood in it
  left floor 2 at day 24.5 against 25.5 on sixteen seeds and was dropped. Shorter raid notice and
  longer dungeon episodes were also tried on sixteen seeds and did not help; a notice of 360
  minutes also fails the wait invariant (`living player activity Wait ended before`), which is
  open. What does bind floor 2 and the later floors is not yet found; closing the gap needs that
  diagnosis first, then a pacing decision, and is not a tuning pass.
- The level-based marker bands in [BALANCE-MARKERS.md](BALANCE-MARKERS.md) predate the
  logarithmic scale and the current boss asks.
- The battle gate's reference-company bands have not been re-measured against current
  content.
