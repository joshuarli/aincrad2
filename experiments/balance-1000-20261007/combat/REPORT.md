# Combat and physical readiness study, 2026-10-07

No combat content candidate is proposed or adopted. No difficulty budget was spent. All three canonical baseline seeds failed before a boss attempt. Their first-week failure is discovery and assembly, while the front remains too small for the new depth marker. This report follows the owner's revised B1 day-cap7 stage; its day30 observations are archived context, not a stage judgment.

## Frozen reference

`inventory.json` identifies the frozen mimalloc Worldlab executable, every frozen content file, and compiled identities of seeds1,2,42. `reference/floor1.kdl`, `reference/boss.kdl` and `reference/bounds.rs` preserve the authored encounter scenarios, boss scenarios and bounds exactly. Tree inventory SHA256 is explicitly distinct from compiled pack fingerprints.

Illfang asks for at least three raiders at level8, recommended-power1200. The `boss-floor1` reference has three level8 adventurers, sword proficiency500, Tolbana Iron Sword, Traveling Cloak, one Herbal Draught each, retreat300 and potion400 permille. Truthful briefing should win350–750 permille; stale briefing costs at least200 permille; a solo winner rate must stay below50 permille. These are frozen authored bounds, **not newly measured sweep results**. Encounter `floor1-*` scenarios remain as authored; their presence of win/death metrics does not define an acceptance band for every scenario.

The available iteration battlelab executable cannot compile the frozen content: `unknown field tempo-company-deed-share`. The attempted small boar sweep produced no results. No build, substituted rules, full tests or simulation launch followed. A matching battlelab can measure the frozen references later if a prepared raid actually arrives and fails.

Reference hunters wear a cloak; new world players start without armor. The cloak is therefore a purchase/preparation assumption in those scenarios. World weapon-family proficiency combines weapon practice and combat skill, so reference sword500 does not mean rankII in the general combat skill.

## First-week observations

Read from saved elapsed-day7 snapshots at minute10080. The current authored minimum is level8, roster3.

| Seed | Living | Level8+ | Clear-goal holders | Usable boss routes | Eligible hurt or below full HP | Living II+ | Living V |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 998 | 17 | 2 | 0 | 16 | 13 | 0 |
| 2 | 993 | 15 | 0 | 0 | 15 | 25 | 0 |
| 42 | 996 | 15 | 2 | 0 | 14 | 29 | 0 |

All three have zero calls, musters, boss-room participants and attempts at this snapshot. Call evaluations15784/16216/13246 all refuse `unknown-room`. These tallies count evaluations, not distinct actors. No route is known by a current qualifier. Seed2 also has no eligible clear-goal holder. The new front depth marker of at least60 qualifiers and first usable route by day4 are missed; the minimum roster alone is much weaker than that marker.

II+ counts are reconstructed from distinct attainment history, excluding death receipts through minute10080, starting from zero proficiency. They are fixed-day evidence, not clear-time ranks. Sources are fishing12/24/27, treatment1 in each seed, plus remedy1 in seed42. No clear means the roughly20 living qualifiers at the clear and absent mastery at the clear remain unobserved.

Deaths by this snapshot are2/7/4, below the revised20–60 day7 mortality marker. Damage easing would move that marker in the wrong direction. Eligible actors with any injury or partial HP are16/15/14, but that broad flag is **not** the specified fitness condition (>80%HP, no serious wound, nerve below its two worst levels, working weapon). That fitness reader remains required. No mustered raid exists, so actual raid team strength is unavailable.

## Archived day30 context

| Seed | Distinct fights | Classified player participations | Participant wins | Total deaths | Permanent injuries carried out | Living II+ | Living V |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1033 | 1138 | 1120 | 6 | 22 | 64 | 1 |
| 2 | 1046 | 1132 | 1098 | 8 | 23 | 78 | 0 |
| 42 | 1074 | 1129 | 1104 | 10 | 24 | 75 | 1 |

Participant win shares are98.4%,97.0%,97.8%. The distinct-fight denominator includes fights outside the classified doctrine participant counters; they are different metrics. Casualties and departures retain their own counts in `baseline-evidence.json`. These high survival outcomes provide no cause to lower ordinary weapon damage. At day30 there are46/47/52 eligible players and1/7/9 route-ready qualifiers. Seed42 retains one call with one signer, no attendance, no muster and no attempt. No seed clears Floor1. Terminal ranks are not substituted for ranks at an absent clear.

## Authored feasibility and scarcity

`feasibility.json` records the location table and assumptions. Floor1 pools total39 groups: West Field10, Horunka Forest6, Hidden Hollow2, East Hills5, and four labyrinth locations4 each. The runtime replenishes only at DayStart, minute360+1440n, and caps each pool at its spawn-pool. The hourly respawn values therefore refill a daily bucket; they are not an hourly flow of fights. Travel, hunting, exploration and encounter-bearing foraging share these buckets.

There are at most156 random groups by day3 and312 by day7, assuming every location is reachable, every bucket is drained before its next reset and no fight is lost. The fixed guardroom lair gives one successful extra victory; failed retries are separate and incur risk. Boss fights and nonlethal sparring are outside this random-pool bound. Scarcity is39 groups/day,0.039 groups per initial player, one fifth the per-head capacity of the same content at200 people.

Getting750 people their first outside fight by day3 would require at least4.81 **previously unexposed** players per random group even under the generous all-locations bound, with no repeated people. Including the one victorious six-person lair makes the necessary mean about4.77. Parties cap at six. Repeated hunts and smaller groups rapidly consume this margin. This is a strong allocation/coordination bottleneck, not a proof of impossibility: lair retries, deaths and actual early topology change the feasible paths. Field-only buckets total23; by day3 those92 groups can expose at most552 people in six-person groups, so reaching the750 marker through random encounters requires substantial early labyrinth participation.

A person needs7000 nominal cumulative XP from level1 to8; sixty qualifiers require420000. Each equal-danger victory gives1000/750/600/500/450/400 XP per actor for party sizes1…6. Without discovery XP or personal modifiers, sixty independent equal-danger paths need420/300/240/210/192/180 successful groups respectively, rounding each actor's seven-level path up separately. A three-person party needs twelve such wins per person; twenty such parties need240 groups, within the optimistic312 bound. At danger+3, a three-person party receives1950 XP per actor, requiring four wins per party, eighty groups for sixty qualifiers. These paths are arithmetic capacity checks, not claims that unprepared actors can survive or reach those enemies.

XP depends on the highest party level, effective danger and party size. Killing the second monster in a two-creature encounter increases coins and drops but does not multiply the group XP. Enemies three levels below the highest give zero. Discovery gives200 once per rewarded location. Normal personal XP rates are assumed; authored sheet effects can change them. Thus raw capacity can field a minimum raid by day7, but sixty healthy and geared qualifiers demand effective distribution of scarce progression fights.

Combat learning uses a base6 times danger share, followed by remaining-proficiency scaling. Equal-danger wins give a maximum6 points each before diminishing gains; twelve wins do not yield reference proficiency500 by general combat skill alone. Weapon-family practice, at bridge use-gain2 with its own diminishing returns, is an additional source. Learning and reference preparation must be measured together without raising gains solely to make the boss scenario fit.

A new sword raider already has a practice weapon,300 Col and two draughts, but no armor. Reference purchases cost900 for iron sword plus150 for cloak; one replacement draught adds50. Three reference raiders therefore need3150 Col of gear, or3300 with replacement draughts, before repairs, meals, lodging and travel. Initial wallets cover900 of that. For sixty reference people gear costs63000 versus18000 held initially by those people; transfers can draw on the full starting world's300000 Col, so this is a liquidity/distribution requirement rather than an absolute coin shortage.

The B1 median+1 marker additionally needs fuel and a successful tempering attempt. NPC temper1 costs300 Col plus four hide stock; buying hide at Tolbana costs96 at the authored base price. Success is900*600/1000=540 permille. A lucky successful first attempt costs396 beyond the gear. Repeating until success costs an expected556 Col in fees and7.41 hide units, before price changes, haggle and other expenses. Player smiths can change this cost and success probability; their contribution should be measured against the NPC alternative.

If all eight daily buckets are drained, nominal monster coin averages53120 through day7 using the authored base group weights and uniform coin ranges; the raw maximum is114400. These exclude drops, caches, trade and other income, and assume no personal Luck or selection effects. The average can cover45000 aggregate front gear shortfall only if most of that scarce fight income reaches the sixty prospective frontliners and other needs are funded elsewhere. Gear, remedies, food, beds, crafting and sales therefore belong in the same feasibility audit. Turning down damage cannot repair that distribution.

## Follow-up

Continue B1 with three seed smoke, eight paired screen and twenty seed gate evidence as the revised roadmap requires. Freeze the difficulty references above. Build/read actual fitness and gear on the front, count first-fight exposure and pool exhaustion per location, and repair the earliest route/coordination failure. Record pool or XP changes as pacing content; weapon, armor, monster, boss or encounter-strength changes that move reference bands are difficulty changes and require their own evidence. No arbitrary boss easing, scripted elites, forced success or protagonist exception was used here. No stage, full gate, campaign reliability or subsystem-ablation gate is claimed passed.
