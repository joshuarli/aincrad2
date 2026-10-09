# Guild boss aims after held completion news

## Observed defect

The experimental native D run used 500 players, seed 1, Pack 51 and producer CPP
`247a5e844b92cc6799a0b58e9caa16c32c09a2b91a9b8e32ed24fddf8f7183a4`.
Five boss attempts reproduced exact saved Full battle digests, complete ordinary
and stepped Logs/log digests and traces. The run is experimental evidence, not
the original 200-player qualification.

During the actual floor-3 call window, the guild movement policy retained
`Boss(1)` despite its coordinator holding that boss fallen. Boss ID 1 is the
floor-2 boss at Location 21; the current standing boss is ID 3, the floor-3 boss
at Location 33. IDs are scoped to this frozen pack.

| Exact native decision | Held fall | Actual successful order |
|---|---|---|
| G56 Marshal P403, minute 38776 | Boss1, value 1, confidence 1000, learned 38452 | P96 to Location21, window 38776–39136 |
| G1 Marshal P129, minute 38780 | Boss1, value 1, confidence 1000, learned 34260 | P334 to Location21, window 38780–39140 |

Both original native reports have no act failures. Their exact subjective
observations reproduce borrowed/owned review, scoring and Turn and match the
original native scoring and Turn. The bounded replay reaches the complete saved
floor-3 World hash at minute 40244. The observer selects the first original native
attempt per actor/minute; skipped later attempts retain their native rows without
invented input state.

Leaders P5/G1 and P164/G56 also hold Boss1 fallen with confidence 1000 at the
earliest captured minute 38520 while retaining that aim. Weekly guild
administration already resets aims and combat commands: it clears these aims at
minute 39360. P164 selects Boss3 at 39398 and P5 selects Boss3 at 39791. The defect
is therefore obsolete orders between subjective completion news and that weekly
reset, rather than a missing reset.

Durable exact evidence is in
`.work/rebased-qualification-20261008/cooperation-audit/CURVE500-CALL-V5-REVIEW.json`
and `curve500-call-v5-s1-f3.json`, with sealed compilation provenance in
`curve500-call-probe-d-v5.compiled-inputs.json`.

## Component change

`a2-agent` guild work choices use the existing `routes::believes_fallen` helper:
the holder's directed BossFallen claim must be nonzero and meet the authored
assumption-confidence threshold.

- A leader may reconsider an existing Boss aim they hold completed, using the
  existing trait scores, candidates and tie order.
- A marshal or squad captain does not propose a new movement order to a Boss aim
  that holder knows fallen.

The change adds two guards in `guild_works.rs`. It introduces no tuning, state,
type, protocol or resolver change. Works, standards and squad formation keep
their earlier priorities. The existing act budget, proposed commitment windows,
recipient selection, consent and rank permissions remain. Unknown, uncertain,
zero-valued and different-boss claims preserve the original boss behavior;
Chart, Purse and Recruits keep their existing semantics. The holder cannot read
actual World boss state through these decisions.

## Floor-5 limit

The validated floor-5 call demonstrates a different attendance limitation.
Caller P316 belongs to band G48 when announcing at minute 87285 and G123 by the
last captured recruitment decision at 88725. At that later decision, 38 local
people are eligible; the first 32 in ascending ID order receive Tell acts and
there are zero eligible remote company friends. Both relevant Marshals P152/G123
and P364/G108 are among the actual recipients and subsequently hold P316's call
and location with high confidence.

Their aims are current Boss7, the floor-5 boss. At 88780 P152 chooses convalescence
and a signup to P12's other future call; the declined message in that Turn is an
Exchange proposal, not P316's raid. P364 chooses relaxation and a current-boss
GuildOrder at 88772. Neither enters P316's actual six-person boss fight. These
observations support neither forced signup nor artificial authority. The stale
aim component addresses the proven floor-3 defect; it does not establish an
improvement in these floor-5 attendance choices.

The same experimental fights contain direct One Voice stress relief and Scouts'
Eyes opening assistance. Whole-fight counterfactual wound changes remain
confounded by event-indexed wound draws. Neither those effects nor this policy
change establishes historical guild production or population-level victory
causality.

## Verification

Tests were written before the production change. Root ran the focused module
against the old behavior: **6 passed, 3 failed** in
`cooperation-audit/stale-guild-aim-red.log`. The expected failures were leader
reselection, marshal/captain suppression and planned-prefix/budget behavior;
the unknown/uncertain/false/different-boss and other-aim controls passed.

The three regressions and controls remain in the source. The focused module
passes all nine tests. The full agent suite passes 386 unit tests and its one
compile-fail documentation test. Logs are `stale-guild-aim-green.log` and
`stale-guild-aim-green-agent.log` beside the RED log. Post-change behavior runs
and broader qualification remain separate evidence.

The observer's earlier v4 Turn mismatch came from opportunities projected before
ordinary goal review. V5 mirrors the existing native post-review public matcher,
exact cooldown identity and telling projection and passes strict native parity.
This diagnostic correction does not invalidate earlier captures that already
passed their own exact parity checks.
