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
