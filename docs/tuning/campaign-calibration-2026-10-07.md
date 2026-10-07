# Canonical campaign calibration, 2026-10-07

The measurements below describe the earlier 200-player calibration and retain
that population. They do not judge the revised canonical 1,000-player campaign.
The current targets are approximately 90% Floor 3 completion by day 180, a sound
Floor 1 clear within the first week, about 2% of the initial 1,000 (roughly 20
distinct living players) at rank II or above at that clear, and effectively
absent early rank V. Performance work at 1,000 players over 30 then 90 days comes
before further balance tuning; [the sequence](../perf/PERFORMANCE-SEQUENCE.md)
records the current order.

## First mechanics probe

Nine native runs used seeds 1, 2 and 42, 200 players, three floors and a
60-day diagnostic horizon. Four workers evaluated frozen packs. The executable
identity was `646745fa09a725870d38d1a803462f385f7e86b4fca2ab1c86b64f12336473bd`;
the matrix and full saved evidence are in
`batches/tuning-mechanics-20261007`. The matching executable is archived under
`runs/programs/` and each run has a `program.txt` pointer. This probe precedes
the revised raid fact schema and the repair of poor sleep recovery.

The mechanics fixes included rejecting exhausted exploration targets, telling
local recruits in the announcing turn, recording refusals to raid applicants,
checking cumulative purchase capacity and invalidating blocked purchase plans,
repairing an owned broken blade before buying another, and selecting legal
responses to collapse and wandering. Overlapping collapse now takes precedence
until it expires; wandering resumes afterward.

| Variant | Seed | Floor 1 clear day | Living II+ at clear | Living V at clear | Deaths by horizon |
|---|---:|---:|---:|---:|---:|
| Repaired mechanics, current gains | 1 | No clear | Unavailable | Unavailable | 29 |
| Repaired mechanics, current gains | 2 | 49 | 20 | 4 | 33 |
| Repaired mechanics, current gains | 42 | 53 | 22 | 6 | 34 |
| Fishing gain 1, first aid gain 1 | 1 | 59 | 3 | 0 | 28 |
| Fishing gain 1, first aid gain 1 | 2 | No clear | Unavailable | Unavailable | 24 |
| Fishing gain 1, first aid gain 1 | 42 | 54 | 8 | 0 | 28 |
| Fishing gain 1, first aid gain 3 | 1 | 59 | 4 | 0 | 28 |
| Fishing gain 1, first aid gain 3 | 2 | No clear | Unavailable | Unavailable | 24 |
| Fishing gain 1, first aid gain 3 | 42 | 54 | 9 | 0 | 28 |

No run cleared Floor 2 or 3. All nine requested runs and passive traces were
valid, with no detected mechanical failures. The slower learning variants
removed early mastery in the observed clears, but neither pacing nor campaign
completion is acceptable. These three seeds and the short horizon do not
estimate the 180-day completion target. No content tuning is adopted from this
probe.

## Causes established from saved histories

Two truthful concurrent raid announcements competed for one meeting fact key.
Callers 10 and 184 proposed different future meetings at Tolbana in the earlier
baseline. Their messages lowered peers 91 and 112’s confidence below the
planning threshold. The revised schema keys both the time and the location by
boss and organizer, so different organizers can be believed independently.
Successive calls by the same organizer still require temporal interpretation;
this is not a permanent call identity.

In the repaired seed 2 probe, Floor 2 had six players at the required level but
no usable field-boss route at the horizon. Scout 140 spent twelve consecutive
six-hour episodes resting between minutes 82355 and 86400. HP remained
186/760 and fatigue remained 690. A Bad dreams course ending on day 61 set both
rest recovery rates to zero throughout the week. The same early emergency
return bypassed passing upkeep, leaving three available meals untouched.
Poor sleep recovery and the meal omission were repaired before the next
campaign comparison. Bad Night now blocks only one authored night, while Dreams
keeps the existing poor-sleep penalties without disabling all recovery. The owner
timer requires protocol 22 and save format 40; the revised raid facts require
pack format 37. The timer fits existing native padding.

## Full-horizon recovery probe

The next nine runs used the same population, floor scope and seeds at a
180-day horizon, with ordinary stall detection. The executable identity was
`9829f5dbf675cd37ee483ab9d843d5144b465c91b9048dbf6be0bffc0527e2b7`;
artifacts are in `batches/tuning-recovery-20261007`. This includes keyed raid
facts and repaired sleep recovery, before the later scouting-resumption and
scheduler retry fixes.

| Variant | Seed | Floor 1 clear day | Living II+ at clear | Living V at clear | Deaths by actual endpoint |
|---|---:|---:|---:|---:|---:|
| Repaired mechanics, current gains | 1 | 42 | 23 | 2 | 71 |
| Repaired mechanics, current gains | 2 | No clear | Unavailable | Unavailable | 38 |
| Repaired mechanics, current gains | 42 | 40 | 20 | 4 | 55 |
| Fishing gain 1, first aid gain 1 | 1 | No clear | Unavailable | Unavailable | 28 |
| Fishing gain 1, first aid gain 1 | 2 | 44 | 5 | 0 | 66 |
| Fishing gain 1, first aid gain 1 | 42 | 36 | 7 | 0 | 77 |
| Fishing gain 1, first aid gain 3 | 1 | No clear | Unavailable | Unavailable | 27 |
| Fishing gain 1, first aid gain 3 | 2 | 35 | 6 | 0 | 76 |
| Fishing gain 1, first aid gain 3 | 42 | 32 | 6 | 0 | 78 |

No run cleared Floor 2 or 3. The gain-3 variant moved the two successful first
clears into the timing band, with six skilled living players and no mastery;
one seed still failed to clear. This remains a failed campaign, and no learning
or combat tuning has been adopted.

The saved histories established two further mechanical defects. Interrupted
scouting resumed `Explore` at the recovery town instead of returning to its
planned field. Repeated refusals then exhausted the caller's clearing goal.
Field work now returns to its bound destination, as hunting already did.

Actor 78 stopped receiving decisions at minute 60795 despite being alive and
later receiving invitations. Its fallback Wait was forbidden by an active
wandering course, leaving neither an episode nor a future Wake. The scheduler
now retains a retry Wake when that fallback itself fails. The original rejected
turn's diagnostics are retained. The initial health detector did not check this
liveness condition; zero detected mechanical failures was not evidence that
all ready actors could make progress.

Headless matrix and batch commands do not generate HTML. They currently do
replay retained fights for narration metrics, save checkpoints, and perform
analysis and verification separately from the recorded simulation time. The
nine simulation durations were 58–86 seconds each under four-worker contention;
this does not measure a lone-run performance budget or total command wall time.
Performance profiling and earlier milestone output are the next investigation.

## Remaining acceptance

Re-run the canonical 180-day campaign after these causes are repaired, examine
discovery, attendance, preparation losses and actual boss fights, then freeze a
candidate for a ten-seed screen and a larger independent confirmation. Keep
failed clears and uncertainty visible. Verify deterministic replay, the test
and battle gates, the performance budget and sampled biographies before marking
the targets achieved.
