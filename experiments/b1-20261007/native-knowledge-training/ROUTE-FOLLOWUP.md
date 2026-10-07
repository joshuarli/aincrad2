# Recovery and route follow-up

The frozen integrated candidate `2dcaf63` produced three valid seven-day
smokes and eight valid screening runs with no floor clear. These are screening
results, not a passed balance stage. No new campaign was run for this follow-up.

## Demonstrated failure

Seed 6, player 178 (Emiko Abe), completed the Depths search at elapsed minute
9000 and acquired the usable boss route. At minute 9570 the player adopted
`organize-raid` with an `AnnounceRaid` instant step. At minute 9930 that step was
still pending while `RestToHeal` ran. Recovery returned before collecting the
already-selected instant prefix. The saved subjective observation proves
level 12, a known route, a safe meeting place, ample cash and no decision
failures; the serious mending wound explains recovery.

Discovery at minute 9000 is elapsed day 6.25. The planned meeting starts at
12450, beyond the seven-day cap at 10080. Repairing the missing announcement
therefore does not establish that this cohort can clear within seven days.

The three original failing seeds completed no Depths search. Seed 1 player
374 began one at 10048, with completion scheduled after the cap; seed 2 player
482 and seed 42 player 444 treated wounds and left the Depths before searching.
These cases place injury/recovery before final route discovery. They do not
prove a universal risk, gear, key or knowledge explanation for every scout.

## Changes

- Recovery collects the current plan's legal instant prefix through the
  existing `next_action` logic, while retaining its selected timed recovery.
  Current assumptions, qualifications, safe meeting place, window, act limit,
  purchase availability, collateral and recovery fee are checked. No future
  timed step is advanced or discarded.
- An own completed hunt with the registered `slipped-past` event is not an
  empty training attempt. It neither records an unproductive source nor
  abandons the retained training intention. Nonexistent `encounter` and
  `encounter-avoided` aliases were removed; registered flight and retreat
  receipts remain exclusions.
- No public schema, content number, battle admission rule, observation field
  or simulation resolver changed. Private callers reuse the economy lane's
  existing exact action and instant-act cost helpers.

## Verification

Both bugs were reproduced by focused failing tests before their fixes. The
recovery regression uses a future valid raid window. Negative checks cover
lost level, route, place, nerve qualification, expired timing and assumptions,
plus purchases sharing the reserved bed fee and the act limit.

Focused results: actions 40, social 41, methods 28, careers 9 and routes 20;
**138 passed**. `git diff --check` passed. No formatter, dependency change,
full CI, campaign or decision replay was added. Cargo was explicitly released
to the economy lane after verification.

Raw evidence, failing-test logs and passing-test logs are under
`.work/navigation-route-followup/`. The saved read-only exports are under
`.work/learning-followup/` and `.work/economy-followup/`.

## Easier candidate follow-up

The frozen easier candidate `92c54b5` also completed three valid seven-day
smokes with no calls or clears. Seed 1 player 815 held a purchase plan while
recovering in Tolbana after completing the Depths search at minute 9540.
The saved final state has level 11 and a legal raid announcement opportunity.
The observation-only scratch reader removed the terminal flag solely to
restore the opportunity list that final observations suppress; it neither
advanced time nor ran a decision. This proves current-state eligibility,
not the exact historical opportunity list at minute 9750.

Recovery previously skipped all opportunistic offers even after the prepared
plan prefix repair. The ordinary offer collector is now shared with recovery,
which considers only raid announcements and keeps utility, qualification,
place, timing, act limit, collateral and recovery fee checks. The held plan
and selected recovery remain intact. A focused test reproduced the omission
before the fix, then passed with qualification and utility refusal checks.
Actions 41 and methods 28 passed; Cargo was released to the parent. Raw
evidence and logs are in `.work/navigation-nextgap/`. No new campaign or
public schema change was made for this repair.

## Remote raid meetings

The public-path smoke reached calls but still had no attempts. Meeting
selection required current contact with the caller before selecting the
destination, preventing a nonfriend from traveling to a trusted known future
meeting. Contact is now checked when binding the actual signup, while travel
selection retains confidence, trust, known death, commitment capacity,
duplicates, subjective route, appointment time and deterministic ties. The
shared resolver and its contact rules are unchanged. The parent added the
missing travel-to-meeting step to the authored join plan.

A minimal failing test reproduced remote waiting, then verified travel with
no remote signup and normal signup after arrival. Routes 21 and methods 28
passed. Cargo was released to the parent; no new campaign was launched. Logs
are in `.work/navigation-remote-meeting/`.

## Caller reply scoring

In the meeting candidate's seed 1, call 8449 was announced by player 682 at
minute 5398 for Tolbana at 8278–8338. Requests from players 815, 351 and 726
resolved successfully, but the caller refused each at 7285, 7645 and 8005.
Only the caller entered the accepted roster, producing `TooFewSigned`.
Player 815 remained in Tolbana during its recovery episode 7268–7628, so the
first refusal is not explained by departure during the inbox delay.

The reply scorer charged the caller its own risk of joining a new raid even
when an applicant requested admission to the caller's already-announced raid.
That duplicated joining risk is now omitted only for an own future live call
and a locally perceived eligible applicant. Level, existing raid, nerve and
known death checks retain conservative admission; trust, memories, appeal and
the authored threshold still affect acceptance. Ordinary scoring remains
when there is no own live call. No shared resolver or protocol changed.

The minimal acceptance regression failed first, then passed with underlevel,
already-raided, distrust and missing-own-call negatives. Social 42 passed and
Cargo was released. An older test expectation was corrected because the
approved remote-meeting contract now gives a reachable known meeting priority
before caller contact. Evidence and logs are in `.work/navigation-muster-gap/`.

## First formed company

The recruit candidate formed one company in seed 1: raid 0, call 8449,
players 351 and 682, leader 682, at Tolbana at minute 8338 (receipt 550584).
The leader selected `scout-boss-room`, while the follower selected
`continue-formed-raid`. They arrived together at locations 7, 8 and 9 at
8368, 8398 and 8428. Player 351 then left the raid (receipt 558099); this
receipt carries its plan reasons, not a nerve-break cause. With only player
682 remaining, the raid dissolved under the authored minimum size of two.
The leader subsequently completed a Spider Den search at minute 8548.

The earliest demonstrated failure is that departure and size-triggered
dissolution. The stored receipts do not identify which individual follower
risk, recovery or competing-plan check caused departure. No source fix or
Cargo run was undertaken from that uncertainty. The parent's next authored
minimum size of one removes this exact dissolution threshold; whether the
remaining caller proceeds to a fight requires the next actual run. This is
not evidence of a passed clear. The one-company receipt chain is saved in
`.work/navigation-muster-gap/formed.json`.

## Floor 2 lost purpose

Seed 1's thirty-day fast-progression run cleared Floor 1 but never attempted
the next required field boss, Bullbous Bow. The saved pack still asked level
11 and three raiders for that boss, despite Asterius asking level 6 and one.
Bullbous bars entry to the Lapis Labyrinth; the parent subsequently corrected
the field-boss difficulty as part of its broader content changes.

The first Bullbous company, raid 3/call 49505, formed at minute 37380 with
players 405, 452 and 576. A verified stored checkpoint at minute 37440 shows
leader 452 at full 2160 HP, fatigue 243, no injuries, a known open route to
the den, and an empty goal list and intention. Its actual compiled career is
frontliner (5), which authors `clear-boss` (7) at priority 1800. Both followers
held `continue-formed-raid` plans while sharing the leader's wait. Player 405
left at 37500, dropping the company below its old minimum and dissolving it.

Successful formation now invalidates each attendee's existing review date
once. The next normal career review can renew authored purposes after that
actual commitment event. It does not directly add a goal, change scores,
override safety, or repeatedly bypass later abandonment. Failed musters keep
the ordinary daily retry cadence. No schema or per-agent storage changed.

The regression exercises shared announcement, request, acceptance and
muster, then checks normal authored goal renewal and native travel. Its
healthy fixture reproduces the missing renewal before the fix. The first
fixture attempt had inherited a zero emergency-fatigue threshold, which was
corrected without changing any production recovery guard. Final verification
uses the wrapper-disabled isolated root target: the regression and three
existing guards passed (accepted present roster, frozen pattern sharing with
equal hashes, and below-minimum dissolution restoring parties). Four focused
tests passed; Cargo and source were released to the parent. No wider checks
or new campaign were run. Evidence and RED/GREEN logs are under
`.work/navigation-floor2-gap/`.
