# Social and psychological realism: implementation and evidence

This record documents implementation of the [authorized campaign](../SOCIAL-PSYCHOLOGICAL-REALISM-CAMPAIGN.md).
The initial implementation was frozen at `a090318a`. The final production candidate
was frozen at `2fbe7ade`, adding privately recorded owner settings and an optional
metrics-only batch path. Subsequent fixture repairs and read-only karma/prose corrections change no native
actor outcomes. Measured binary identities remain explicit; later report commits
must not be mistaken for a separately tuned candidate. The reference is the clean
`cf7fe2ff5b3f7a807437206c93f6a566ec3d9034` checkout. That checkout differs from the
source-audit revision only by the campaign assignment. The explicit implementation
request activates this campaign despite the earlier general campaign pause.

## Model and rationale

The purpose is causal, inspectable behavior in a fictional death game. The research
references in the assignment motivate boundaries and mechanisms; they do not
supply clinical cutoffs or population prevalence. No adaptation, romance, betrayal,
crime, clear-rate or occupation quota is fitted. Native and external controllers
use the same subjective contracts and shared verbs.

**Entities and state.** People retain directed affection, integrity, familiarity,
respect and four reliability domains: information, craft/trade, care and promises.
Routine kept/broken counts are saturating summaries. Four vivid memories are not
the entire relationship history; live commitments and unresolved disputes retain
anchors. Beliefs carry bounded known provenance and delivery identities separately
from auditor origin. Own losses retain at most eight named people and an anonymous
overflow burden horizon. Stress remains an authored fixed-point activation scale,
with existing fatigue, conditions and performance effects. Response grades retain
onset receipts and optional expiry. Charters, membership, housing, funds, delegated
powers and private backing commitments retain their existing ownership.

**Initialization.** The shipped population is 200. Own romantic preference defaults
to `Any`; this is permission for a consensual modeled relationship, not a measured
orientation distribution. Adults still need mutual interest, availability and
fresh consent. Marriage proposals default to exclusivity but may explicitly agree
otherwise. Support availability starts true and can be changed through the shared
verb. The generated [contract inventory](../../experiments/social-psychology-20261009/contract.json)
records compiled capacities, thresholds, facts, careers, verbs and communication
settings instead of inferring them from authored source text.

**Time, order and stochasticity.** Existing minute scheduling, total event order,
keyed RNG streams and integer arithmetic are retained. Every accepted strain change
uses the existing crossing gateway. Recovery below a band rearms its test;
reprieve prevents immediate repeated exposure. The battle engine reports crossings
and the bridge applies their consequences once. A repeated response can refresh
its review horizon without growing beyond three grades per mark. Low-level
responses expire on daily review; severe authored entries may persist. There is
no mandatory grief-stage progression or assigned lifelong trajectory class.

**Information and decisions.** Actors receive only owned state, perceptions,
accessible beliefs and explicitly delivered evidence. Known same-root reports do
not multiply independent support. Unknown common origins can still mislead; the
private auditor root never deduplicates for an actor. The latest receipt plus four
recent receipt identities makes repeated delivery idempotent within a documented
bounded window. Fresh receipt time does not renew original observation time.
A known caller's official revision supersedes the caller's earlier notice regardless
of midnight. Public vendor boards and zone ratings are classified system interfaces;
unseen encounter content cannot create a specific acquired fear. Temporary
retrieval changes accessible confidence without deleting retained facts.

Appraisal uses existing perceived causes, relevant bonds, promises, information,
resources and available alternatives. Later contradictory observation supplies
accuracy evidence, not proof of a liar's intention. A delivered fabrication
admission supplies a distinct integrity warrant. Physical inability to deliver or
pay can reduce routine/promise reliability while supplying no fraud, betrayal or
negative-karma verdict; debt pressure can still burden the person who cannot pay.
Integrity losses remain possible at maximum loyalty. Care, information and practical
proposal providers consume the corresponding reliability terms. Summary counts
never narrate an invented specific event.

**Interaction.** Gossip freezes speakers' facts and stakes before choosing pairs.
It exchanges two relevant facts per speaker, with at most four partners. Both
initiator and partner priorities use existing keyed jitter and ascending-ID final
ties. Confiding relieves the recipient and records actual provider fatigue; refusal
and provider unavailability are valid. Wakes support one known loss without clearing
other losses or equating work with recovery. Distress no longer removes arbitrary
skills, attacks an arbitrary bystander, expels a group member, cancels an unrelated
plan or changes someone else's consent. Existing temporary performance, sleep,
food, flight, collapse and ordinary substance consequences remain available.

**Institutions and repair.** Elections do not own automatic expulsion. A punitive
response requires delegated charter power, feasibility and an explicit cost-bearing
act; friends of the expelled member may retain a grievance. Procedural legitimacy,
coercion, material dependency and a reachable personally known outside bed are
separate from liking. Known accepted backing pledges can enable participation.
Romantic allegations remain subjective, private and incident-scoped. Resuming
contact, answering, forgiving, separating and rebuilding trust are distinct.
Unilateral forgiveness grants no automatic trust, renewed marriage or consent.

**Deliberate scope decisions.** P09 uses the existing contextual planner, skills,
proficiency, goals and persistent obligations rather than a new personality theory.
S06 uses overlapping party/guild membership, personal ties and shared battle support;
it adds no identity taxonomy or new guild rights. I03 uses charter-scoped powers,
standards, private backing, directed judgments and witnessed reputation rather than
an unused general norm-expectation vector. I04 uses real treasury/dues resources,
known backing and explicit sanctions rather than a new escrow economy. The initial
outside-option model concerns affordable reachable beds, not every job or bargaining
opportunity. These are bounded implemented choices, not claims to have modeled
all identity, norm or economic phenomena.

## Causal surface ownership

| Surface | Writers and resolution | Subjective/observer readers |
|---|---|---|
| Evidence, confidence, validity and receipts | `sim/social.rs`, map learning, guides/books, `guild_admin.rs`, crime and deed witnessing | `model/view.rs`, agent information/proposals, observations, analysis knowledge; auditor origin excluded |
| Reputation and responsibility | `crime.rs`, renown witness units, typed chronicle consequences, physical failure reasons | Own held deed facts, local audiences, quote channels, observer diagnostics |
| Stress, marks and accessibility | `life/leisure.rs`, `life/nerve.rs`, `bridge/nerve.rs`, canonical daily/condition gateways | Model rates/retrieval, planner, fight setup, sheets, biographies and social metrics |
| Loss and support | Delivered death news, `known_loss`, confiding/wake completion and daily review | Own loss projection, contextual native care, event-linked narration |
| Directed trust and reliability | Relationship rule gateway, corrected information, care/trade/promise receipts | Information credibility, medical/care choice, practical proposal scores and relationship pages |
| Privacy | Shared `event_known` / `event_witness_allowed` contract | Journals, action outcomes, deed exports and audience-aware telling |
| Guild standing and sanctions | Charter/role validators, votes, explicit dismissal, grievances and owned known maps | Native politics, shared observation and guild pages; outsider identity never grants power |
| Consent and relationship repair | Shared proposal/withdrawal/preference, specified allegation/answer/forgiveness | Native/external romance, incident evidence, telling/story schemas and historical records |

The breaking contracts are protocol **27**, world pack **52** and snapshot **47**.
Legacy snapshot 46 is explicitly rejected, not guessed into a new subjective
history. Saved runs bind content fingerprints; changed dense IDs require the matching
pack. There is no lossless automatic migration that invents earlier evidence or grief
identities. Run-container format 15 remains unchanged.

## Finding closure register

“Implemented” means the live path and engineering fixture exist. “Scoped” identifies
a proposed extension resolved through existing primitives; it is not empirical
validation of a general social theory. Fixture numbers refer to the exact campaign
manifest below.

| Finding | Resolution | Evidence |
|---|---|---|
| E01 | Implemented bounded known-root/receipt handling; unknown roots remain unknowable | 1–3; interleaved duplicate and guild-pool fixtures |
| E02 | Implemented accuracy versus integrity; fabrication admission is a delivered warrant | 4–5, 11 |
| E03 | Implemented observation age and causal official revisions | 6; stale-age fixture |
| E04 | Classified vendor boards/local zone rating as public interfaces; hidden encounter frequency stays private | 9, 23 |
| E05 | Implemented own observed theft lower bound, not hidden lifetime total | 7 |
| E06 | Implemented shared visibility contract across journals/outcomes/deeds | 8, 37, 40 |
| P01 | Implemented expiring acute and potentially persistent severe responses | 14, 16, 25–26 |
| P02 | Removed universal mark-count coping penalty and fresh-mark preference | 15, 26 |
| P03 | Removed arbitrary proficiency deletion; canonical skill ownership retained | 17–18 |
| P04 | Implemented equal ordinary/stress substance dose | 19 |
| P05 | Implemented named losses, specific wake support and anonymous overflow burden | 13, 20 |
| P06 | Implemented retrieval impairment distinct from retained information | 18 |
| P07 | Removed unowned destructive social effects; contextual care selection | 22 |
| P08 | Implemented differentiated support effects, burden, cooldown and refusal | 21 |
| P09 | Scoped to contextual capabilities, valid plans/goals and existing obligations | 11, 18, 30; retained-plan/quest fixtures |
| P10 | Implemented accessible cue requirement for creature fear | 23 |
| S01 | Implemented four reliability domains with live care/information/practical consumers | 4, 11–12, 21; proposal-domain fixture |
| S02 | Implemented unmodulated negative integrity evidence at maximum loyalty | 10 |
| S03 | Implemented routine summaries and protected live commitment/dispute anchors | 12–13 |
| S04 | Enabled bounded live gossip and explicit gossip-off ablation | 34; paired world experiment |
| S05 | Implemented contextual care/wake priority and jittered gossip initiation | 22, 34; fixed-seed initiator fixture |
| S06 | Scoped to party/guild overlap, personal regard and shared battle support | 35 |
| I01 | Implemented election outcome separate from owned authorized sanction | 27–28 |
| I02 | Implemented legitimacy, coercion and dependency terms separate from affection | 29 |
| I03 | Scoped to current charter/standards/audiences and directed evidence | 28–29, 35; local audience fixtures |
| I04 | Implemented known-pledge participation, physical-failure distinction and costly sanctions using existing resources | 30–32 |
| I05 | Implemented personally known reachable housing alternatives | 33 |
| I06 | Removed NPC quote dependency on seller-only private knowledge | 9 |
| R01 | Implemented own preference and adult mutual consent without gender inequality gate | 36–37 |
| R02 | Implemented specified incident, partial/asymmetric repair and unilateral forgiveness | 13, 38 |
| R03 | Implemented explicitly scoped exclusivity and preserved private breach boundary | 37–38; nonexclusive fixture |
| V01 | Reconciled live specifications and generated effective contract inventory | 39–40; contract.json |
| V02 | Executed engineering/behavior measurements with provenance and explicit limits | Validation and experiment artifacts below |

## Exact regression manifest

The [fixture manifest](../../experiments/social-psychology-20261009/fixtures.json)
maps each of the 40 required semantic cases to independently identifiable test
names. Existing cross-system fixtures are reused where they already assert the
contract. New fixtures add counterfactual privacy, same-root/duplicate delivery,
recurrence, compaction/overflow, support, institutions and consent cases. The
year-long native/owned controller fixture is reported separately from the shorter
module checks; an interrupted execution does not count as a pass.

## Measurement contracts

`social.exposure.levelN.crossings` is the full-cohort number of threshold receipts;
`held` and `broke` are responses selected at that level. Rates use those crossings,
not final living population. Response recovery duration is the sum of recorded
onset-to-recovery minutes divided by `recoveries_with_onset`; responses still active
at the day cap or death are censored, not zero-duration recoveries. It measures
response retention, not every minute of functional disability.

Full-cohort and living snapshots have separate denominators. Named retained,
active and supported losses are different quantities; anonymous overflow is not
reported as a fabricated person. Repetitions count bounded retained same-value
reinforcement history; they are not the number of independent witnesses or all
historical rumor reach. Information corrections are delivered contradictory
observation receipts. Domain divergence compares retained reliability domains to
integrity. Isolation means no retained living friend, not clinical loneliness.
Provider burden sums actual clipped fatigue on confiding receipts.

Institution snapshots count living members with each separately exposed standing
reason and known outside option. Contributions sum full-chronicle dues and purse
receipts; contributor count and largest contribution expose concentration. Broken
dues do not assert intentional free-riding. Dismissal and grievance receipts name
owned institutional actions. Existing world metrics retain deaths, floor/boss
progress, occupations, groups and front viability. No privacy-violation prevalence
is inferred from an absent counter: noninterference is tested explicitly. Weak-tie
reach is demonstrated by the connected/disconnected controlled fixture and live
communication ablation, not a fabricated network-centrality metric. Unobserved
responsibility and approval beliefs remain unmeasured.

Memory measurements are native inline sizes and the repository's sampled whole-state
allocation bound, including collection capacities and shared pack accounting;
it excludes chronicle backing storage, allocator overhead and temporary allocations. They are not RSS or a proof of an unsampled maximum. Decision cost
is elapsed native simulation time divided by decisions and includes world resolution;
it is not an isolated planner microbenchmark. Concurrent screening timing cannot
establish a speed regression. Quiet paired runs use identical pinned toolchain,
profile, linker, worker count and population/floors/day cap.

## Executed gates and experiments

Results, fingerprints, final hashes, seed sets, commands, denominators and timing
are preserved under [experiments/social-psychology-20261009](../../experiments/social-psychology-20261009/).
The [result summary](../../experiments/social-psychology-20261009/results.json) preserves
distributions and paired outcomes. The 30-day horizon
is a bounded current-stage behavioral comparison; it does not qualify a 90/180-day
macro clear target, five floors/500 players or ten floors/1,000 players.


### Paired world outcomes

All batches use 200 players and three floors, with a 30-day cap and no easing overlay.
The eight-seed screen is the initial `a090318a` candidate. The fresh 101–120 batch
uses the production freeze `2fbe7ade`; later changes repair test fixtures and
read-only report paths. No native actor parameters were tuned after inspecting
these outcomes. Floor 3 completion is taken from the final end reason/floor record,
not the `clear_day` metric, which describes the first floor completion.

| Batch | Seeds | Floor 3 clears | Deaths, all runs | Median sampled peak bytes | Maximum sampled peak bytes |
|---|---|---:|---:|---:|---:|
| Reference screen | 1–8 | 6/8 | 142 | 32,228,216 | 35,615,485 |
| Initial candidate screen | 1–8 | 0/8 | 74 | 48,503,713 | 50,786,642 |
| Reference fresh comparison | 101–120 | 13/20 | 279 | 34,256,289 | 39,927,939 |
| Frozen candidate fresh comparison | 101–120 | 0/20 | 229 | 48,119,681 | 52,173,907 |

All candidate fresh runs cleared Floor 1; twelve cleared Floor 2. All twenty ended
stalled at the cap and had no invariant error. This is a progression regression,
not successful macro qualification. Lower mortality does not establish a viable
surviving front. Larger 500/1,000-player qualification remains blocked. The first
three paired screen seeds are a smoke subset, not an independent additional sample.

Across the twenty fresh candidate worlds, 3,908 recorded recoveries accumulated
10,186,934 response-minutes before recovery (about 2,607 minutes per recorded
recovery). This duration is conditional on recorded recovery, not the duration of
unresolved or censored responses. There were 561 known named-loss receipts, 112
confiding episodes and 1,216 units of actual helper fatigue. At the final full-cohort
snapshot, 445 retained losses had received support. Overflow and expiry prevent
using retained supported losses divided by historical loss receipts as a cohort
success rate. Median full-cohort isolation was 119 of 200; median living guild
membership was 168, with 24 procedurally legitimate standings under the model's
owned-rights/grievance criterion and 133.5 known outside options. Across all runs,
recorded guild contributions totalled 2,382,740 Col, explicit expulsions totalled
two and forgiveness receipts totalled seven. These establish live paths, not
population norms or adequate institutional functioning.

### Controlled interventions

Frozen-candidate seeds 1–3, 200 players/three floors, a 10-day cap, two workers:
turning gossip off reduced correction receipts from 256 to 27 and retained
same-value repetitions from 212,605 to 174,916 across the three worlds. Other
communication channels remain active. Deaths were six with gossip and five
without; three short runs cannot establish a survival effect. The weak-tie
fixture proves conditional reach through an available relevant bridge; these
aggregate counts do not identify every report's graph path.

Sweeping helper fatigue through 0, 12 and 24 yielded median actual provider
fatigue of 0, 11 and 22. Deaths remained six across the three worlds at each
point. The total recorded costs were 0, 34 and 69, reflecting individual reception
and integer scaling. This verifies a live cost and a local sensitivity; it does
not establish clinical burden or population-wide care effectiveness. The earlier
`a090318a` intervention records are retained separately as initial measurements.

### Memory and migration

Native inline sizes changed from reference to candidate: Player 3,744→3,784 bytes,
Relationship 64→72, Course 136→168, Nerve 288→320 and MarkGrade 12→28. Candidate
Belief is 180 bytes, including 136-byte EvidenceStatus; the former belief's 32-byte
layout is source-derived. Current loss records are 28 bytes each. Heap capacities
and shared packs are covered by the separately sampled whole-state bound.

The maximum measured fresh-candidate bound was 260,870 bytes per initial player,
below the repository's 393,216-byte sampled threshold. This is not an RSS bound,
an isolated per-player allocation claim, a continuous peak guarantee or a larger-
population qualification. Fresh paired median whole-state growth was about 40.5%.
Snapshot 47, world pack 52 and protocol 27 replace the reference formats; run
container 15 remains unchanged. Legacy snapshot 46 is rejected explicitly rather
than assigning invented evidence, loss or recovery state. Initial-candidate
artifacts must be interpreted with their recorded revision and binary identity.


### Integration results

The pristine all-feature workspace run had 2,119 unique passing test names, 77
failures and one ignored case. The integrated full-workspace execution and
necessary focused repairs/rechecks leave 2,172 unique passing names, 72 failures
and one ignored case; all remaining failures have matching pristine failure names.
Five pristine failures now pass. No campaign fixture is counted from a source
inspection: the generated validation record maps all forty required cases to
executed passing assertions, including the separately executed year-long controller
fixture (1,526.03 seconds wall time under concurrent load).

The integration repairs include explicit enabled/disabled gossip controls in
fixtures, longer bounded death samples, correct floor-snapshot caching in those
samples, comparison of template headings as well as bodies, and faithful replay
of each broken duty's moral consequences. Current-world prose now reads projected
worlds directly instead of requiring discarded historical floor snapshots. These
are test or read-only report corrections, not fresh-seed actor tuning.

The analysis recheck passed 137/137. The obituary/prose/decision-history recheck
passed 5/5. All-feature workspace compilation completed. Float and causal-collection
lints passed. Battle checks retain two failures reproduced independently on the
reference: `boss-clears` reports 100% against its older 35–75% expectation, and
`narration-parties` repeats one sentence three times. Dependency isolation and the
15-crate documentation layout checks pass. Consequently the repository's broad CI
is not green; this report does not relabel pre-existing failures as successes.

Representative commands, with the repository's pinned nightly and mold 3.0.0:

```sh
RUSTFLAGS='-C link-arg=-fuse-ld=mold' A2_WORKERS=1 cargo test --profile iteration-test --workspace --all-features --no-fail-fast -- --skip native_and_owned_controllers_make_the_same_reviews_and_turns
RUSTFLAGS='-C link-arg=-fuse-ld=mold' cargo test --profile iteration-test --workspace --all-features --no-run
RUSTFLAGS='-C link-arg=-fuse-ld=mold' cargo test --profile iteration-test -p a2-analysis --all-features --lib
RUSTFLAGS='-C link-arg=-fuse-ld=mold' cargo test --profile iteration-test --workspace --all-features gossip
target/debug/xtask lint-floats
target/debug/xtask lint-banned
target/release/battlelab check
target/release/battlelab check --docs
```

The year-long fixture and report/recruitment rechecks use the built all-feature
harnesses directly; their full test names, final statuses and raw compressed logs
are retained in the experiment directory. Early superseded compilation/CI runs
and rescheduled incomplete deterministic jobs are not passing gates. Large
saved runs remain in scratch, with optional daily checkpoints compacted only after
completion; initial/final states, inputs, packs, chronicle and floor checkpoints
remain available for replay.


### Determinism and saved-run replay

Two separate native processes reproduced identical outputs for each of seeds
1, 2, 3, 42 and 1337, using repository defaults: 200 players, all ten shipped
floors and a 365-day cap. The battle digest process pairs also reproduced exactly
for all five seeds. The [determinism record](../../experiments/social-psychology-20261009/determinism.json)
contains exact argv, binary SHA-256 values and full outputs. The five concurrent
pair workers affect wall time, not causal mutation order.

Saved-run replay passed after optional daily checkpoint compaction for reference
seed 1 (`fc089377cef77cb525d56e4da9680cb2522abd77f3e71d1cc977cd45113c576d`)
and frozen-candidate fresh seed 101
(`abab60486fae45abc2a7a00479254451366e0d8828c54cacddf071c8cb3f661e`).
The candidate replay used the later read-only report build, preserving actor
behavior. Raw replay logs are retained beside the experiment records.

The [provenance record](../../experiments/social-psychology-20261009/provenance.json)
records hardware, the four-CPU cgroup quota, pinned nightly, mold 3.0.0, compiled
measurement revisions and effective restricted-pack metadata. The full compiled
shipped world fingerprint is
`c8e811d8971696e6099f8b9db414cda319c240e9f48ea3c9118d7ab02359a9ad`;
three-floor experiment fingerprints remain separately recorded rather than
being represented as this full-world identity.


### Quiet runtime cost

Alternating one-worker saved runs for seeds 1–3 used 200 players, three floors
and a 30-day cap, with no concurrent native experiments or builds. The timing
script initially stopped parsing a summary that contained a Rust structure before
its JSON. Its parser was corrected and it resumed the already completed runs
from their original metadata; those native measurements were not repeated.

| Seed | Reference native seconds | Candidate native seconds | Reference ns/decision | Candidate ns/decision |
|---|---:|---:|---:|---:|
| 1 | 22.060 | 63.980 | 314,767 | 811,030 |
| 2 | 16.652 | 44.141 | 315,527 | 600,001 |
| 3 | 24.318 | 66.323 | 339,040 | 857,560 |

The median paired elapsed ratio was 2.73×;
the median paired elapsed-per-decision ratio was
2.53×. This is a measured runtime regression. Native elapsed
includes all simulation resolution and a changed decision mixture; it excludes
persistence and read-only annotation. These three pairs do not isolate the cost
of gossip from the other new mechanisms. The allocation threshold passes only
at this sampled current stage; no speed or larger-scale qualification is claimed.


### Delivery status

All 33 findings have an implemented path or explicit bounded scope decision,
and all forty required cases have executed passing fixtures. Evidence includes
fresh held-out outcomes, ablations, local sensitivity, migration rejection,
controller parity, default determinism and saved-run replay. The implementation
and evidence are delivered on `docs/social-psychological-realism-agent-campaign-20261008`.
The unresolved progression and runtime regressions remain qualification blockers;
this campaign does not authorize changing survival rules or fitting social outcome
quotas to hide them. Larger-scale and longer-horizon qualification is not claimed.


## Completion review after the owner's follow-up

The owner clarified that missing Floor 3 is acceptable for this campaign, while
a society permanently stuck at Floor 1 would indicate an unacceptable social
balance problem. This changes the delivery assessment, not the recorded 30-day
outcomes or the roadmap's wider qualification requirements.

The second pass reviewed subjective evidence and privacy, native consumers of
reliability, response/loss lifecycles, shared preference/support verbs, consent and
incident repair, guild authority and sanction paths, serialization and allocation
accounting against the closure register. No blocking omission was found in these
reviewed paths. Deliberate bounded scope decisions above remain explicit. The
submitted artifact checksums and all forty executed fixture mappings were verified.
A new focused execution passed **82 tests, zero failures**, covering evidence,
nerve, romance and guild politics, using the previously built all-feature harness:

```sh
target/iteration-test/build/a2-sim/310691579f49280c/out/a2_sim-310691579f49280c social::tests::exact_duplicate social::tests::recognized_same social::tests::hidden_auditor life::nerve::tests:: relationships::tests:: guild_politics::tests::
target/iteration/worldlab stuck /workspace/scratch/social-final/heldout-candidate/s101
target/iteration/worldlab stuck /workspace/scratch/social-final/heldout-candidate/s103
A2_WORKERS=3 /workspace/scratch/candidate-worldlab batch --seeds 101..103 --metrics-only --players 200 --floors 3 --day-cap 90 -o /workspace/scratch/social-completion-review-90
```

The frozen production executable was reused; no actor or content tuning was made.
The three diagnostic seeds were already known from the 30-day comparison. They
are not a fresh sample or a new twenty-seed qualification. `Stalled` can be assigned
when the harness reaches its cap as well as by the simulation's authored frontier
timeout. Explicit per-floor saved records distinguish these cases.

| Seed | Floor 1 clear day | Floor 2 clear day | Floor 3 clear day | Living at completion | Living guild members |
|---|---:|---:|---:|---:|---:|
| 101 | 4 | 28 | 36 | 183 | 170 |
| 102 | 4 | 23 | 33 | 190 | 180 |
| 103 | 9 | 35 | 47 | 181 | 166 |

All three ended by clearing Floor 3, with no invariant error. Seed 103 had only
cleared Floor 1 at day 30 but subsequently advanced through both remaining floors.
The earlier twenty-seed batch already cleared Floor 1 in 20/20 runs and Floor 2
in 12/20. Its Floor 1 clears ranged from day 2 to day 27.

Saved diagnostics at day 30 also show live fronts. Seed 103 had 57 people on
Floor 2, 56 at the requested level, 15 holding the clear-boss goal and five recorded
musters; signup and attendance were short. Seed 101 had 42 people on Floor 3,
39 at the requested level and 16 holding the boss goal, but only one knew a usable
route at that instant. Neither was a population trapped on Floor 1. Their later
clears confirm that the observed bottlenecks were surmountable.

The summary now counts clears from explicit numbered floor records rather than
assuming a positional boss ID. This reporting improvement preserves every previous
clear total and adds per-floor counts. The new raw records, provenance and focused
proof logs are retained in the experiment directory and bound by `SHA256SUMS`.

Under the owner's clarified criterion, the campaign implementation is complete;
no Floor 1 stall or blocking campaign omission was found in this pass. This does
not claim a green broad CI, validated human psychology, twenty-seed 90-day
qualification, or a runtime improvement. The previously measured runtime cost
and the pristine CI failures remain separate documented limitations.
