# Balance: current settings and why

What the shipped content and the central calibration settle on, and the measured
reasons a future tuner needs before moving them. How to change and judge a setting is
in [TUNING.md](TUNING.md); the calibration multipliers in force are listed there. None
of these settings has passed a population qualification yet.

## Character progression

Character level grows logarithmically in lifetime XP. The first advance costs
`xp-first-level` (1,000 XP); each later advance multiplies the preceding integer cost by
`xp-growth` (1,150 permille) and rounds down. Costs and cumulative totals share one
implementation; XP stored on a body is the unspent remainder, lifetime totals use wider
accounting, and wire XP fields stay checked 32-bit amounts. There is no floor cap and no
level teleport.

Encounter XP is the fixed `encounter-xp` base (200), times the `xp-danger` share for the
effective level difference (nothing for enemies weaker than the fighter, 1,000 permille
at an even level, up to 3,250 at three levels above), times the `party-xp` multiplier
(2,000, 1,500, 1,200, 1,000, 900 and 800 permille for parties of one to six), then
personal XP modifiers. The party table is set high (a solo win pays double) so a
challenging win is consequential and fewer victories are needed per level; skill
practice follows danger, not the party table. Each location discovery gives `discovery-xp` (80) once per person. Floor bosses
reward 500 XP on Floors 1–4, rising to 1,150 on Floor 10. Quests reward items and
knowledge, not character XP.

Every monster's battle counterpart uses `experience = 1 + 4 × (level − 1)`; a floor lord
uses its raid admission level. Player health is `hp-base + hp-per-level × level`
(160 + 320 × level, 480 at level 1). The third skill slot opens at level 2
(`third-slot-level`). Subjective danger allowances use the same compressed scale.

On this scale, three 1,000-player ten-floor worlds measured a living median level of 2
and a 90th percentile of 4–5 at day 60, with front residents one or two levels ahead and
a few outliers at 6–7. Floor boss asks are one level above their floor (2 on Floor 1,
up to 11 on Floor 10).

Skill proficiency gains per practice are `combat-skill-gain` 6, `searching-skill-gain` 4
and `smithing-skill-gain` 8, scaled by remaining headroom; larger encounter XP buys
levels, not faster mastery. Craft practice (`practice-gain` 8) is scaled by the work's
tier (`craft-practice-by-tier`: poor 125, common 250, uncommon 500, rare and above 1,000
permille), and work stops teaching above its tier's ceiling
(`craft-training-ceiling-by-tier`: 200, 400, 650, then 1,000). Proficiency already above
a ceiling is kept but earns nothing more from that work. Repair, tempering, disassembly
and ordinary making share the policy, so cheap repeated work reaches adequacy, not
mastery. Only actual rare-or-better output at quality V ("superb" for every item) is a
masterwork.

## Encounters and supply

Floor 1's six hunting grounds hold 720 encounter groups (`spawn-pool`) at the start. At
each `DayStart` (minute 360, then every 1,440 minutes) a ground gains
`respawn-per-hour × elapsed minutes / 60` groups, capped by its pool. Replenishment is
daily, not hourly; changing that cadence is a pacing contract change. Grounds author two
encounters an hour, which the calibration halves, and the calibration doubles ordinary
drop quantities. A hunt is a one-hour episode (`hunt` in `verbs.kdl`), so a person
decides between fights instead of grinding a long block.

The pool is a real cap on a crowd: a population that outgrows the authored groups waits
for refills. Lairs, dungeon alarms and parties sharing one fight supply encounters
outside it.

## Travel, exploration and dungeons

The world is meant to flow quickly, with boss rooms near their towns, so that what holds
a floor back is gathering and coordinating a company rather than walking.

- Labyrinths have two tiers on Floor 1 and three on Floors 2–10. Removed tiers were
  folded into their neighbors: each retained tier's encounter table combines both
  originals' groups at their original weights, and traps, rooms, chests and terrain
  move with them. Every tier remains unavoidable on the boss approach.
- On Floors 2–10 the field boss bars the labyrinth entrance (the entrance edge opens
  when that guard falls). Main labyrinth passages are not hidden: people learn them by
  ordinary perception at adjacent locations. Optional hidden places keep their discovery
  rules.
- Route minutes were halved (rounding up), and each floor then received its own compact
  graph: ten distinct topologies, boss approaches 30–74% shorter than before. A town
  reaches its floor boss in about 42 minutes on Floor 1, 44 on Floors 2–3 and 25–30 on
  Floors 4–10, where every edge is five minutes. Floors 1–3 have six-to-eight-minute
  dungeon walks. Each floor's graph is its `edge` declarations in
  `content/floors/<n>/world.kdl`.
- Field exploration takes `explore-minutes` (120); labyrinth exploration takes
  `dungeon-explore-minutes` (60). The worker's Searching speed scales elapsed time, and
  encounter exposure, fatigue and practice follow the time actually spent.

## Bosses

Guild and company cooperation is meant to be the main source of strength against a
floor boss; a solo clear does not count toward that goal.

- All ten floor bosses ask for three raiders at one level above their floor. Their
  world phase HP, battle vitality and blood scales and recommended power are sized so a
  prepared company of three at the ask usually wins at a real cost and a lone fighter
  loses. Floors 4–10 carry shock and poise scales about twice Floor 3's: without them a
  boss could be interrupted again and again after one miss and never hurt a solo fighter.
- Prepared reference parties ([boss-party-budget.kdl](../tests/battle/scenarios/boss-party-budget.kdl):
  ask level, local swords and torso armor, two draughts each, proficiency 600) over
  seeds 1–100: three people with a true briefing win 92 (Floor 1), 97 (Floor 2), 79
  (Floor 5) and 100 on the other floors; Illfang's company loses 57 of 300 participants,
  113 without a briefing. Four people win at least 98. Solo attempts lose every time.
- Field bosses on Floors 2–10 admit one person at their level ask and are stronger entry
  encounters that a prepared fighter can still clear alone (Bullbous Bow 100/100,
  Nephila Regina 97/100 in the solo reference).
- Asterius's axe is power 10. Giants hold carried weapons on their gripping arms; with
  the axe usable at its original power 15, three-person companies lost 14 members in 20
  fights against 2 at power 10.
- Briefing does not help uniformly: on Floors 2 and 3 a true briefing beats a stale one
  by no meaningful margin.

## Nerve, armor and the named cast

- Positive world and battle strain gains are halved after personal modifiers
  (`gain-share 500` in `nerve.kdl`); relief, daily fade, thresholds and medical rules are
  unchanged. Discrete gains round down; continuous dungeon gain keeps its fractions.
  Lit and dark dungeon strain are 1 and 2 per depth-hour, a sprung trap 4.
- Helmets, torso armor, sleeves, leggings and shields are five independent slots. In a
  controlled first-blow comparison the authored Floor 2 loadout roughly halved head,
  hand and leg wounds.
- Kirito and Asuna carry `combat-multiplier 5` (fivefold maximum HP and primary battle
  attributes, ordinary derived caps) and reciprocal +800 affinity (`content/cast/`), an
  intentional difficulty choice for the leads.

## Recovery and services

Resting recovers 450 fatigue an hour and full HP in two hours. Wounds mend over a
fraction of their course set by dressing (`mends` in `medicine.kdl`); a stump or a wound
that will never mend closes after two days and restores nothing lost. A town healer
charges ten col for a visit and ten more to stop a bleed. NPC smiths charge 20 col to
repair and 50 to upgrade.

## Combat

Combat now uses 50% stronger power scaling, with ordinary creature weapon power
raised approximately 15%. Boss weapon definitions retain their previous values.
The blunt sever threshold rises with power so blunt and edged injury profiles
remain distinct. Timings and telegraphs are unchanged.

Initial battle sweeps showed shorter fights and more injuries. The narration
compression regression has been fixed without weakening its coverage assertion.
The wolf casualty bound was updated in its own evidence-bearing commit: on seeds
1..2000 the party won 1,598 then 1,230 fights, lost 895 then 1,821 of 6,000 members,
and used 664,974 then 498,486 ticks, with no timeouts. The win band is unchanged;
the casualty upper bound is now 350 permille. The full battle gate still needs
rerunning, and the wrong-briefing scenario's second-fight timing needs investigation.

## Open

- No candidate has passed the population qualification stages in
  [ROADMAP.md](ROADMAP.md). When last measured, three 200-player, three-floor smoke
  seeds cleared Floor 3 on days 23–35, and one experimental 500-player seed with harder
  later floors cleared Floor 5 on day 71. Neither is a clear rate.
- When the boss budget was set, the `boss-clears` battle suite failed its 35–75%
  reference-company band and its stale-briefing penalty on Floor 1, while admitting no
  solo wins.
- The level-based marker bands in [BALANCE-MARKERS.md](BALANCE-MARKERS.md) predate the
  logarithmic scale and the current boss asks.
