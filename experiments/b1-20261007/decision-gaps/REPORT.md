# Mechanical repair: orphaned group decisions

The frozen B0 runs prove scheduler starvation. All five day-7 gate actors are
alive, heuristic, inactive and have no queued Wake or decision. The restored
daily/final checkpoint hashes were checked before inspecting their queues.
`saved-queues-before.log`, player JSON and focused traces retain the evidence.

| Seed | Actor | Last decision minute | Day-7 party |
|---|---:|---:|---|
| 1 | 26 | 4500 | None |
| 2 | 23 | 2670 | Active party 291, leader 23; no leader wake |
| 2 | 24 | 2720 | Active party 291, follower of 23 |
| 42 | 39 | 2500 | None |
| 42 | 394 | 7500 | None |

Actors 213 and 249 in seed 1 are also orphaned at day 7: active party 831, leader
213, no activity, Wake or queued decision. Both last decided at minute 8820.
Their gap is only 1260 minutes at minute 10080, so the 1440-minute gate correctly
has not flagged them yet. Seven inspected actors are confirmed orphaned; five
have already crossed the gate's duration. No busy/dead case was excluded to pass.

The final turns are successful follower Wait acknowledgements. Such a Wait
starts no independent activity, but previously an idle follower also received
no future review. A party join or an interrupted company wait could strand it.
Departure from a party or raid cancels the leaver's activity and invalidates its
Wake; when a nerve/day callback does this outside its turn, no new activity is
started afterward. Actor 394's accepted invitation leads to shared Rest, then a
day-start Walked out callback cancels it and leaves no wake.

The fix schedules an idle follower review after the positive smaller of its
requested Wait and the authored maximum episode duration. Generations replace
older timers, and a later shared episode invalidates the review naturally.
Group departure retains reviews for living leavers and idle successors/final
peers. Raid departure applies the same rule after suspended-party refresh.
An idle leader keeps any earlier valid Wake or queued decision; ensuring review
does not postpone it. Dead actors are skipped. Existing episodes keep their
completion time and HangOut remains owned by its tavern session.

This changes the behavioral contract for idle/cancelled group paths: they now
guarantee a bounded later decision without installing a conflicting activity.
It is a mechanical fix, with no content, difficulty, controller observation,
protocol, save schema or persistent-state change. Resolver/transaction order is
preserved. New wake events intentionally change histories/hashes; the parent
will freeze a matching binary and run new controls before judging balance.

Four regressions failed before their corresponding fixes: idle follower join,
shared-wait interruption followed by leader loss, party callback departure, and
raid callback departure without an underlying party. The final focused social
suite passed **80 tests, zero failures**. Six new retained tests also check zero
Wait rejection, generation replacement and preservation of an imminent leader
wake. The follower and imminent-leader tests execute their wakes and verify
actual native decisions. No existing test was weakened.

One new test initially asserted that a native actor remained idle after review.
That was wrong because it can legitimately leave the group and start its own
activity. It now checks that an actor still following a leader holds no conflicting
activity. The native test fixture supplies the four required policy curves;
production gains no fallback or dependency.

Verification: `/home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-sim
social::tests:: -- --nocapture`; output is `social-focused.log`. The temporary
ignored queue-inspection test was run separately against frozen saved data and
removed from final source. No new campaign, formatter, release build, full test
gate, CI, dependency installation or push was performed. Worldlab integration
and the new day-7 paired controls remain with the parent.
