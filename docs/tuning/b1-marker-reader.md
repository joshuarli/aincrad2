# Population, front, cost and learning readers

`crates/worldlab/src/stage_health.rs` supplies rows to the shared balance marker
registry. It reads the verified worlds in `balance_markers::Context`, retained
chronicle and winning fight records, and the caller's already verified passive
trace. It performs no replay, writes no simulation state and reads no wall clock.

The reader covers the **Who is doing what**, **The front**, **What it costs** and
**Levels and learning** tables in [Balance markers](../BALANCE-MARKERS.md). Bands,
gate/watch labels and seed aggregation belong to the common registry. A missing
reading has `status: unobserved`, a reason and a null value. It is never silently
replaced by zero. Actual read minutes and an early completion flag accompany rows.

## Cohorts and windows

- Day fronts are fixed at level 8, 13 and 17 for days 7, 14 and 30. Bosses already
  fallen do not change these cohorts. Floor-clear fronts use the cleared boss's
  authored level ask.
- Day shares count people living at the read minute. The first-fit census places
  people in front, then field, then support, then sheltering. Field uses fights or
  exploration outside a safe location in the inclusive trailing three-day window.
- Retained fights are selected for significance and can omit fights. Full encounter
  traces establish complete participation; retained fights alone establish a lower
  bound. Day 3 participation uses people living at minute 4320, including people
  who subsequently died in a longer run.
- Weekly labor and waiting use the seven days ending at the actual read minute
  and the people living then. Episode time is clipped to the window. No whole-run
  counters are substituted for a weekly rate.
- An early completed campaign can contribute its final world to later day columns.
  A stalled or truncated world cannot substitute for an unseen day.

## Fitness and distributions

A fit qualifier has strictly more than 80% of maximum HP, no permanent wound and
no wound of severity 2 or greater, an effective nerve level below its two worst
authored levels, and an equipped item it owns with positive durability. Treatment
and prostheses do not exempt a serious or permanent wound. Nerve uses the existing
pure personal steadiness calculation. A pack with fewer than two nerve thresholds
has no fitness reading.

Medians average the two middle values for an even cohort and retain half levels.
The lowest and highest tenth are the nearest-rank 10th and 90th percentiles. The
front's median advantage subtracts the whole living population's median. Rank
readers use authored proficiency thresholds and count each living person once by
their highest skill. Rank V is a person count, including zero, rather than a share.

The XP reader divides challenging fight XP by all XP earned by the people living
at the read minute. It compares the monster's authored level with the participant's
starting level and requires a complete trace from the initial minute. Slot loss
counts distinct living people with positive proficiency reset by a slot change in
the preceding week.

## Recipient use and passive capture

`SupportUsed` records prove that another person actually used an output or service.
Both the provider action and recipient use must fall within the three-day window.
Production, a sale, or telling someone a fact is insufficient by itself. Completed
treatment and consumption of a known made lot also establish conservative bounds
for older saves. Missing provenance keeps complete support and sheltering unread.

The passive trace format records whether the service, sleep and waiting capture
contract is available. New traces also provide initial `WaitingState` and
`SleepingState` records for every person. A complete census requires both the
format contract and that initial coverage, plus encounter coverage for its window.

Sleep-location rows use the most recent `Slept` record in the preceding 24 hours.
Their denominator includes every living person, including people who did not finish
a night's sleep. A home address, an inn payment and the morning's current location
are not substitutes for the completed sleep location.

Waiting integrates the state transitions in trace order. Its numerator is time in
`Wait` with no bindable plan step, outside recorded rest episodes; its denominator
is time outside recorded rest episodes. `SleepingState` currently treats `Rest`
and `RestToHeal` as resting throughout the episode; this operational definition is
printed with the result.

Main work is the skill domain with the largest timed labor total in the preceding
week, ties ending in ascending skill ID. Combat, scouting, smithing and first aid
compete with fishing, foraging, cooking, mixing, tailoring and carpentry. A person
with no timed labor has no main work. Instantaneous buying and selling add no
working duration. The report retains the distribution and this definition.

## Clear and mortality readings

Winning boss fights are protected from fight-record eviction. Their participant
IDs and clear snapshot establish the winning raid's death share. Floor 2 and 3
follow-up reads use the previous floor's raid survivors and the current floor's
level ask. Attainment within five days counts even if the person subsequently dies.
An early completed campaign is read through its final minute and reports both the
requested and observed endpoints; no gain beyond the observed endpoint is credited.
Stalled and truncated follow-up windows remain unobserved.
Qualifier turnover counts distinct level-ask crossings in the pre-clear week
against deaths of people at or above that ask. Zero denominator remains unobserved.

Death danger compares the death receipt's location minimum level with the retained
victim level. Permanent injury counts people, regardless of wound count. The weekly
death comparison uses death timestamps, not current cumulative death counters.

## Remaining watch gaps

The seven core careers are frontliner, hunter, scout, smith, broker, merchant and
townie. The row reports their smallest share and retains every roster count; all
thirteen authored career shares are also reported. Historical field/front recovery
time needs daily tier membership and a definition of waking recovery time. Skill
gains from useful work need links between each gain, its result and recipient use.
These watch readings retain explicit reasons for absence.
