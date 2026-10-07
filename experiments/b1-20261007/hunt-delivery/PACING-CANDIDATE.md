# Integrated finite Floor 1 pacing candidate

Reviewable production content is prepared in `content/floors/1/world.kdl` and `content/rules/world/tuning.kdl`. This is one component of the root's integrated candidate, **not accepted balance**. No further isolated simulation, compiler, test, formatter or dependency was run by this lane. Root will freeze the complete candidate and coordinate focused compilation, the paired eight-seed screen and the twenty-seed stage gate.

## Measured cause and purpose

Controls had about400 people investing10–12 thousand Hunt actor-hours, with almost all completed Hunts empty. First completions consumed the whole West bucket before later actors resolved their work. Fivefold buckets increased fighting but did not broadly deliver level progress. Abundant West stock eliminated completed empty West Hunts and raised the median to4; the failure moved to Forest. Abundant West+Forest supplied169/131/167 level8+ people, but only30/8/19 were fit.137/122/144 retained serious wounds. Full supplies also overshot skill II and produced first-aid Masters while leaving starters, poverty and boss-route knowledge unresolved.

The integrated purpose is finite useful access, fewer victories needed for level progress and more frequent decisions between fights. It works with the root's subjective empty-work/scouting, equipment/economy and earned-care/recovery changes. It does not manufacture a raid, allocate named-player privileges or read true pool stock into decisions.

## Authored capacity and daily resupply

The existing DayStart-only replenishment contract remains. Initial and sustained daily capacity is830 groups across eight dangerous locations. Public respawn/hour fields are integer rates used by the daily reader; each rate is ceil(capacity/24), sufficient to refill an emptied bucket after a full day. No hourly/on-demand replenishment feature was introduced.

| Zone | Previous stock | Candidate stock | Previous respawn/hour | Candidate respawn/hour |
|---|---:|---:|---:|---:|
| West Field | 10 | 250 | 15 | 11 |
| Horunka Forest | 6 | 180 | 10 | 8 |
| Hidden Hollow | 2 | 60 | 1 | 3 |
| East Hills | 5 | 120 | 8 | 5 |
| Town Watch Beat | 4 | 70 | 6 | 3 |
| Kobold Warrens | 4 | 60 | 6 | 3 |
| Sunken Spider Den | 4 | 50 | 6 | 3 |
| Burrow Depths | 4 | 40 | 6 | 2 |
| Total | 39 | **830** | 58 | **38** |

These are explicit finite stocks for the canonical1,000-person content, not automatic population scaling or the8192 ceilings. At200 the same authored supply would be much larger per person; smaller populations are outside this calibration target. Rates restore stock, not guaranteed personal opportunities. Exploration, travel and encounter-bearing forage still compete for the same buckets, and parties can share a delivered fight.

The first scheduled refill is only six hours after initialization (minute360): it supplies228 groups if all buckets were emptied. Later24-hour refills restore the full830. Generous all-zones-accessible bounds are therefore830+228+2×830=2718 groups by day3 and830+228+6×830=6038 by day7. Actual topology, episode timing, survival and unused stock reduce this. Initial capacities matter for the synchronized early completion cohort; they do not guarantee every person gets a fight.

All new stocks/rates fit existing u16 fields. Refill multiplication/addition uses checked wide integers before its capacity clamp. There are no new content declarations, persistent fields, RNG tags, IDs, locks or format changes in this lane; numerical pack fingerprints intentionally change.

## Level reward without faster skill practice

`party-xp` changes from1000/750/600/500/450/400 to**2000/1500/1200/1000/900/800**, in party-size order1..6. The table is `Vec<u16>`; Cardinal requires six valid integer entries and does not clamp them through `Permille`, so2000 is valid. Values are per-participant multipliers in permille, where2000 means twice the challenge reward.

This existing factor changes level XP only. XP cost remains1000 per level, danger XP remains0/250/600/1000/1500/2250/3250, combat practice remains6 and searching4, and exploration's practice is unchanged. No skill threshold or first-aid node was touched. Lowering xp-per-level would have scaled both encounter reward and cost and would not have supplied the intended effect.

For the same won challenge and party, level reward doubles while proficiency gain is unchanged. Nominal level1→8 at equal danger and no discovery/personal modifiers now needs four solo victories, six three-person victories or nine six-person victories, instead of seven/twelve/eighteen. This arithmetic describes reward quantity; access, risks, injuries and personal modifiers determine actual outcomes. Weak encounters still stop providing XP and useful combat practice as their challenge drops.

**Scope:** this authored table is global. Floors2/3 also receive doubled encounter XP and need their own later-stage recheck. Boss XP definitions remain unchanged. This is classified as **world PacingContent level reward**, not a change to reference battle setups, monster damage/HP, gear attributes, level-based HP scaling or boss roster/level asks.

## Hourly adaptation and preserved forage risk

The root assigned the existing authored Hunt verb maximum to the native/core owner: cap60 minutes. Native `hunt_hours` already respects that verb bound. At the preserved Floor1 frequency **2 encounters/hour**, native Hunts therefore return for a new decision after at most two normal encounters, versus the old three-hour fatigue-budget episode's six. The global episode budget and other verbs are unchanged by this lane.

A proposed Floor1 frequency1/hour was rejected after source inspection: `complete_forage` floors location rate×forage permille before calling the encounter resolver, so the existing forage500 would become zero risk at1/hour. Keeping2 preserves the existing1/hour forage opportunity. No speculative fractional-sampling mechanic or compensating global forage-risk knob was added.

Consequently encounter XP/hour **doubles** at the same challenge and participation; it does not stay steady. The intended benefit is fewer successful fights needed to reach the next challenge, with opportunities to replan, return, upgrade and recover between small batches. It is not an invitation to farm twice as fast. How much native behavior actually uses that benefit is measured in the integrated batch; no response is inferred from the numbers alone.

## Ownership and verification handoff

This lane changed only random-stock/rate numbers in Floor1 world content and the global per-participant XP table/comment in tuning. Vendor prices and all economic declarations remain with the economy owner; the Hunt verb cap, subjective knowledge and controller behavior belong to the native/core lane; first-aid and recovery belong to the medical lane. Authored battle definitions, encounter tables/weights and danger/skill curves were not edited.

Root should update `docs/BALANCE.md`'s old daily one-sixth pool description in the integrated change, marking the historical calibration and this unaccepted finite candidate accurately. Required focused verification is world-content compilation with the existing numeric types, lock consistency and bridge compilation, plus the owners' focused behavioral regressions. No full gate or stage success is claimed here. Compiler and batch artifacts belong under gitignored `.work/`; historical external archives are preserved.

Paired evaluation must retain front/field/support/sheltering and rank bands, serious-wound fitness, gear on qualifiers, poverty and delivery, route discovery/transmission, calls/musters/attempts, XP per decisive fight, empty work and recovery. Higher participation or faster levels alone would repeat the failed ceilings. The component is ready for integrated review and the root's coordinated checks; further isolated probes are stopped.
