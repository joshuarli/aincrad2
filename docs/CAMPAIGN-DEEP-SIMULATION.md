# Deep simulation: incidents, impressions and other minds

Status: **built; closed 2026-10-12 and merged into `main`.** The final report is §15; §13 is the log, §14 the
handoff as it stood at the pause. Written 2026-10-11 against `main` at `919638d8`, from an outside brief
(`deep-simulation.md` at the repository root) checked against the code. Where the two disagreed the code won;
Appendix A lists the disagreements. Every `path:line` below was read at that commit and is a place to start
looking, not a promise that the line has not moved.

The campaign gives people three things they lack and measures a fourth:

1. **Incidents.** A person holds particular acts ("Kibaou failed to turn up for me on day 12"), with who told them,
   and can tell them on. Today a deed belief is a count with no victim, day or place.
2. **Impressions.** A person reads their own incidents ("this one has let me down more than once") and the reading
   weighs on what they do. `STORY.md` §2 calls this `earn` recognition and lists it as not built.
3. **Other minds.** A person keeps what they take someone else to know and how that person has answered them, and
   uses both when choosing whom to tell, sell to, warn and ask.
4. **Society, measured.** Which of the guild, raid, supply and promise links change an outcome when removed, and up
   to three small mechanics where a link is found dead.

## 0. How to use this document

### 0.1 Who decides what

The owner decided the four questions in §3 on 2026-10-11. Everything else is the executor's: resolve an ambiguity
with the smallest reversible assumption, write it in §12 with the reason, and carry on. Stop and report only when a
stop rule in §0.5 fires. Do not wait for an answer to anything; §11 collects what the owner must read afterwards.

### 0.2 Read before you touch anything

`AGENTS.md` (the repository's and `~/.claude/AGENTS.md`), then `docs/VISION.md`, `docs/STRUCTURE.md` §3 and §4,
`docs/knowledge-and-social.md` §1 to §9, `docs/RENOWN.md` §1, §2 and §4, `docs/agents.md` §7 to §11,
`docs/STORY.md` §1, §2 and §3.2, `docs/STORYLETS.md` §1 and §2, `docs/GUILDS.md`, `docs/TUNING.md`,
`docs/PERF.md` (the exercise budget), `docs/architecture.md` §11, `experiments/README.md`, and the decisions D40,
D47, D55, D63, D67, D75, D84, D85 and D86 in `docs/DECISIONS.md`. Then §2 of this document and the code it names.

### 0.3 Version control

- The campaign lives on `main` (owner, during P3), reached through the integration branch `campaign/deep-sim`,
  checked out at `.work/wt/deep-sim`. Each lane works on its own branch in `.work/wt/<lane>` made from the
  integration branch; the integrator rebases and fast-forwards lanes onto it and fast-forwards `main` to it at the
  close. Never push, never rewrite published history.
- A repaired defect that exists on `main` is its own commit, message starting `fix:`, containing nothing else, so
  the owner can cherry-pick it.
- One commit per numbered item or coherent step, when the tree compiles and its tests pass. The message says what
  was delivered and what was measured.
- No formatter. No new dependency. `docs/NUMERIC-ENVELOPE.md` is not edited (it is hashed into the engine identity).
- Code comments state the local reason in domain terms and never cite this document, a phase, a section or an item
  number.

### 0.4 Operating loop

The work runs as waves of parallel lanes (§0.7, §14.1). Inside a lane, for each item: read the code and its tests;
write the failing test where the behaviour is clear; make the change; run the narrowest check (the test by name).
The integrator owns every wider check, and runs them on the merged tree, not in a lane:

1. After each lane merges: the test suites of the crates it touched, by crate (`cargo test --profile
   iteration-test -p <crate>`), and `make lint-floats lint-banned` when it touched a simulation crate.
2. At the end of each wave that changed behaviour: the standard batch, shipped pack against
   `experiments/deep-sim/off.kdl`, then `worldlab compare`; one row in §13. A batch spans the whole wave, so a
   number that moved is attributed by the capability's own switch overlay, run on demand or in P7's matrix.
3. At the close, once: `make ci`, `make exercise` (known to fail at the baseline, §13 P0.1), the §5.6 matrix, and the
   held-out seeds. Reason for the single wide run: every wave changes saved state or a wire type, which focused
   tests do not cover across crates.

**The standard batch** is the exercise profile's world (200 people, three floors, 180 days) on seeds 1, 2 and 42:
`target/iteration/worldlab batch --profile exercise --seeds 1,2,42 [--overlay FILE] -o batches/deep-sim/<name>`
(`docs/worldlab.md`, run options and §6; the output directory must not exist). Confirm the form on first use,
record the exact command in §13, and reuse it verbatim. The batch's five-second gate is judged only on a release
build; report it from P7's release run and nowhere else. Seeds 101, 102 and 142 are held out: they are run once,
in P7, and never before.

Lanes run in parallel when they own disjoint files and are serialized when they do not. Format constants
(`SAVE_FORMAT`, `PACK_FORMAT`, `PROTOCOL_VERSION`) and their pinned tests are the one shared edit every
state-changing lane makes: a lane bumps them by one in its own branch and the integrator renumbers at merge, so
the numbers are settled by merge order and not by the lanes.

### 0.5 Stop rules

Stop the item, revert it, write the finding in §12 and go on to the next item that does not depend on it when:

- a design needs decision code to read `World`, another person's state, the chronicle's payloads or a story match;
- a blindness test (§5.7) fails and the leak is not found within the item;
- an exercise stop line or a batch hard gate is passed and profiling does not bring it back (do not move the line);
- a direct-cause cap would have to be raised, or a cause would have to be dropped silently, to make something fit;
- an impression or a bridge can be made to matter only by tuning boss strength, injury, pacing or a floor's asks.

Stop the campaign and write the final report when two consecutive waves end with their lanes reverted, or when
`make ci` fails for a reason that is not in the P0 list of known failures and one working session does not find
it. A lane that meets a stop rule reports it and stops; the integrator decides whether the item is reverted.

### 0.7 Lane contract

The integrator selects, briefs, reviews, merges and verifies, and writes no feature code while lanes run. A lane
is a `worker` (an `expert` only on evidence the work was harder than briefed), started fresh with a brief that
names its items, the files it owns, the files it must not touch, and what earlier waves learned.

- A lane owns the design of its slice inside its files and settles details itself, logging each call in its
  report. It stops only on a decision this document leaves open, and reports the options.
- A lane writes its own tests and runs only those, by name, with `cargo build --profile iteration -p <crate>` from
  its worktree. It does not run suites, `make` targets, batches, release builds or `worldlab matrix`; those are
  the integrator's, after the merge.
- Shared files are append-only for a lane: add to a registry at the end of its group, put a new unit in its own
  file, and do not reorganise, rename or reformat. `docs/DECISIONS.md` and this document's §12 to §14 are the
  integrator's: a lane reports each contract change with a provisional title and the integrator numbers it.
- A lane never changes what a boss asks, injury, pacing or calibration, never edits `docs/NUMERIC-ENVELOPE.md`,
  adds no dependency, never pushes, and cites no document, phase or item number in a code comment.
- Each lane commits on its branch, one Conventional Commit per coherent step. The final report is at most thirty
  lines: items delivered; files changed; contract changes; what the integrator's checks should exercise; what it
  left unverified; what it needs from another lane or from the owner.
- Known failures (§13 P0.1) are the integrator's. A test that fails for any other reason after a lane's change
  is the lane's.

### 0.6 What done is

Every row of §7 is `met`, `unmet` or `not run`, each with its command and figure; §8 and §9 are complete for what
landed; §11 lists what the owner must read; the final report separates built and measured, built and not measured,
and not built. A row is never `met` on a fixture alone where it asks for a batch, and never on an agent reader
where it asks for the owner.

## 1. Where the idea comes from

Three outside systems were the brief's models. They are precedents for behaviour, not sources of code or notation.

- **Viv** (Ryan; `viv.sifty.studio`) records why an action happened as it happens, lets a character query its own
  memories as well as the world's history, and recognises patterns in either. What this world lacks of that is in
  aims 1 and 2 and the three links of §5.1. Its source is not permissively licensed: do not copy code or syntax.
- **PsychSim** (Pynadath and Marsella, IJCAI 2005) gives agents models of what others believe and how they will
  answer. Aim 3 takes the first level of that and nothing recursive.
- **Neighborly and Minerva** (Johnson-Bey) are the warning that a population can work, trade and rest plausibly and
  produce nothing worth retelling unless its systems press on each other. Aim 4 measures that before building.

Appendix B has the references.

## 2. What the code already does

Do not rebuild any of this. Each row is what an item must extend or leave alone.

| Subject | What exists | Where |
|---|---|---|
| Typed reasons | `Reason {reference, weight}`; `ReasonRef` has eight variants (`Consideration`, `Belief`, `Memory {about, slot}`, `Commitment`, `Event`, `Trait`, `Appeal`, `Condition`). Only `Event` and `Commitment` are causes | `crates/protocol/src/observation.rs:446` |
| Cause rules | At most eight causes after deduplication; the ninth panics; a cause must be strictly earlier; a kind must be `caused` to hold one. 343 chronicle kinds, 130 `caused`, 33 `decided-by` | `crates/sim/src/receipt.rs:137`, `:247`; `crates/content/src/native_chronicles.rs` |
| Why across time | A `decided-by` kind takes its actor's plan reasons and the plan's adoption event without the caller asking. Commitments, goals and careers keep their receipts. A scheduled wake carries a generation and a stale one is dropped | `receipt.rs:178`; `crates/sim/src/mind.rs:9`; `crates/sim/src/world.rs:388`, `:483` |
| Learning as an event | A changed belief of a `track` kind writes `fact-learned` with its causes and a `PropagationRecord` | `crates/sim/src/social.rs:168` |
| Belief provenance | `EvidenceStatus`: root observer, observation time, last delivery, four earlier deliveries, four distinct supporting roots, repetitions. A repeated root does not corroborate | `observation.rs:529`; `social.rs:58` |
| Belief use | `DecisionBeliefUse`: at most four route and zone-danger beliefs behind a travel, hunt or explore; a wrong one writes `wrong-belief-use`, cited by later harm. Native controllers only | `crates/agent/src/agent.rs:53`; `crates/sim/src/attribution.rs:14` |
| Deeds | `deed(person, kind)` beliefs, 34 kinds, a count per holder, taught to direct witnesses by policy (`all-present`, `actors`, `local-audience`), then told like any belief | `content/rules/world/facts.kdl:221`; `crates/sim/src/renown.rs:173` |
| Who knows an event | `event_known`, `event_witness_allowed`; private kinds (theft, lie, affair, accusation) are narrower | `crates/sim/src/relationships.rs:19` |
| Hidden acts | A lift or a store theft is noticed by a draw per bystander; a stolen unique piece worn openly is recognised and the *carrier* is held the thief | `crates/sim/src/crime.rs:63`, `:385` |
| Accusation | `Accuse` at a Registry on a held deed; weight posts the accused; `AnswerPosting` can overturn it and brand the accusers. A bribe can buy false witness | `crime.rs:197`, `:216`, `:295` |
| Lies | `Tell` with a value other than the one held, for a `lie-allowed` kind, on a key the teller holds. The native agent never lies | `crates/sim/src/verbs.rs:233` |
| Written word | A guide carries up to 16 of its author's beliefs, is copied and read (`Source::Book`); Registry boards post names and accusations | `verbs.rs:396`, `:675`; `renown.rs:227` |
| Memories | Four per relationship, 64 relationships: `{kind, event, day, magnitude, commitment}`. Decision code reads the kind's class and the weight, never the event | `crates/model/src/state.rs:23`; `social.rs:363`; `crates/model/src/view.rs:330` |
| An incident store, for affairs | `AffairBelief`: accused, lover, source (participant, observation, disclosure, rumour), confidence, confronted, answered, forgiven; eight a person | `crates/protocol/src/romance.rs:23`; `relationships.rs:184` |
| One view for every controller | `AgentView` borrows, `Observation` owns; the borrow destructures every field, so a field added to one and not the other does not compile; tests require equal decisions over both | `view.rs:30`, `:56`; `crates/sim/src/view.rs:16` |
| Offers | World-pack storylets: view predicates, a cast, an act the person could make anyway; external controllers get them as `opportunities` | `crates/sim/src/storylet.rs:95`; `content/rules/world/storylets.kdl` |
| Answering a proposal | `proposal_score`: worth, trust, affinity, reliability, a term per held deed and per sour memory of the sender; accept at `proposal-threshold`. The answer is a bool | `crates/agent/src/agent/social.rs:297` |
| Choosing whom to ask | Filters and minimum or maximum keys over own trust and affinity; `can_propose` is the one gate every path passes | `social.rs:152`; `crates/agent/src/agent/routes.rs:564` |
| Raids | `AnnounceRaid`, `RaidSignup` proposals, muster at the window; below `raid-min-size` nothing forms. At muster every raider present is told every other's `boss-pattern` beliefs and the surest per phase is frozen as `Raid.prepared` | `social.rs:563`, `:1151`, `:1173` |
| Boss knowledge in the fight | `Raid.prepared` (for a party, the members' pooled beliefs) becomes briefed knowledge of the pattern's telegraphed abilities, and every fighter is given all of it; a wrong plan records `boss-surprise` | `crates/sim/src/boss.rs:31`, `:49`, `:68`, `:178` |
| Guild politics | Two motions (leadership, constitution), backing pledges, standing with legitimacy, dependency and coercion; policy, dues, loot and standards are set by the leader, not voted | `crates/sim/src/guild_politics.rs:87`, `:162`; `crates/sim/src/guild_admin.rs:85` |
| Broken promises | `BreakReason {NoShow, GoodsUnavailable, InsufficientCol, LeftEarly}`; the two cannot-pay reasons carry no betrayal, deed or karma. A hurt person who stays away is a `NoShow` | `crates/sim/src/state.rs:137`; `social.rs:603`; `crates/agent/src/agent/actions.rs:1346` |
| Experiments | `batch` and `compare` (paired median, bootstrap interval), `matrix` plans, `ablate` over seven subsystems, overlays with `patch` | `experiments/README.md`; `crates/worldlab/src/matrix.rs:27` |
| Budgets | Resident state 73,431 B per player against 393,215; `day100_ns_per_decision` 82,519 against a stop of 120,000; chronicle under 2,048 B per player-day | `experiments/exercise-profile.kdl`; `crates/worldlab/src/main.rs:815` |

**What is absent**, and is the campaign's work:

- A record of a particular act between people, with its day, place and source, that its holder can tell.
- Any reading of a person's own history beyond per-kind memory classes; `earn` recognition.
- A link from a belief a decision used to the event at which it was learned; a `Memory {about, slot}` reason names a
  slot that is later overwritten; `Causes::chain` (`crates/analysis/src/history.rs:217`) is unbounded and does not
  say when it is incomplete.
- Belief-use capture for external controllers (`world.rs:582`), which is a controller-parity gap.
- Anything a person holds about what another knows, or expects of another's answer.
- A person's view of how many have signed for a raid; a briefing anyone can miss; injury as a reason for absence.

## 3. Decisions that bind

Owner, 2026-10-11:

1. **Branch.** The campaign lives on `deep-sim`. D84's freeze on `main` stands.
2. **Impressions are a small `earn` family** in the world pack: keyed counts over the holder's own incidents, with
   a purpose-built bounded evaluator in `a2-model`. `a2-story` is not linked into the simulation and its kernel is
   not reused.
3. **Other minds stop at knowledge and answers.** Presumed knowledge and an expected answer, both on the
   relationship. No hypotheses about goals, no beliefs about beliefs.
4. **Society is measured first.** Up to three bridges (§5.5) are pre-authorised and each is built only when its
   written trigger is met.

Set by this document, and open to the owner's objection:

5. **No causal context object.** `Turn` carries no reasons and will not. The new edges are §5.1's and nothing else.
6. **Edge roles are derived when read**, from the kinds of the two events. Nothing is added to `ReasonRef` for
   causes.
7. **Incidents are a new store beside `AffairBelief`**, which is its model and is not migrated. Migration is an open
   item for the owner (§11).
8. **The native agent still never fabricates.** A false incident comes from mistaken identity, from hops, or from
   an external controller's lie, as a false belief does today (D55).
9. **Recognition does not act.** An impression adds scored terms and makes offers available. It never sets trust,
   affinity, a goal or a membership.
10. **No counteroffers, no negotiation rounds.** An answer stays a bool.
11. **The gate is 200 people on three floors.** No 500 or 1,000-person qualification (D84, D85). No difficulty,
    pacing or calibration change to reach a result.
12. **Readers are agents; the owner's read is last and is not waited for.**

## 4. Rules for this campaign

1. **Blind by construction.** Every new thing a decision reads is built by the simulation from what that person
   took part in, perceived (`attended_players`, the witness policies, `event_known`) or was told, and reaches the
   decision through `AgentView`. §5.7's tests are written before the code they guard.
2. **One name per concept.** *Incident*: a particular act as one person holds it. *Impression*: a reading of a
   person from the holder's incidents. *Presumed*: what the holder takes another to know. *Answers*: how another
   has answered the holder. Do not introduce a synonym for any of them.
3. **A claim is not the act.** An incident that was told has no event behind it as far as its holder can see. No
   sentence in the telling pack may say an incident's doer did the thing on the strength of an incident; it says
   who held or said so. The observer's chronicle is the only place an act is a fact.
4. **Copies are one.** Two tellings that go back to the same root are one piece of evidence, as `EvidenceStatus`
   already has it for beliefs.
5. **Off means off.** Each capability has one switch (§5.6) and `experiments/deep-sim/off.kdl` sets them all. Every
   paired comparison is the shipped pack against that overlay on the same executable.
6. **Fixtures prove the mechanism; batches prove it happens.** A capability with a passing fixture and a zero count
   in a batch is reported as unused, not as working.
7. **Shapes follow histories.** An impression that holds for no one in three seeds, or for more than half of the
   people, is rewritten or removed and the finding written down. The simulation is not tuned to make one hold.
8. **Every new chronicle kind** ships with its schema, a telling-pack sentence and a significance weight; every new
   per-person state has a row in `docs/architecture.md` §11 and a size assertion in `crates/sim/src/memory.rs`.
9. **Bounds are content or calibration, never literals.** A cap goes beside `belief-limit` and
   `relationship-limit` in `content/rules/world/tuning.kdl`; a world-wide weight or threshold goes in
   `crates/base/src/calibration.rs` with `calibration/baseline.json` and `parameters.json` regenerated; a weight
   that belongs to one impression is authored on it.

## 5. Design

### 5.1 Three causal links and a bounded reader

**L1. A belief remembers the event that taught it.** `Belief` gains `learned_event: Option<EventId>`, set in
`learn_belief_with_causes` (`social.rs:54`): the `fact-learned` event when the kind is tracked; otherwise the
first of the cause events the learning was given (the telling, the conversation, the reading); `None` for plain
perception, which no event records. The untracked case matters: `route` and `zone-danger` are untracked, and they
are the whole of what `DecisionBeliefUse` captures and most of what a plan assumes. Do not make a kind tracked to
get an edge; that would write an event for every sighting. Like `origin`, the field is the simulation's
bookkeeping and is not projected to a controller.

**L2. A plan cites what its assumptions were learned from.** `intention-change`, which records a plan's adoption,
today cites the goal's adoption and nothing else (`world.rs:509`). It also cites `learned_event` for each of the
plan's assumptions (at most four, `agents.md` §8), which makes five causes at most. Steps already cite the adoption
event, so nothing else changes; do not put these edges in the plan's reasons, which every step would then repeat.

**L3. An answer cites what it weighed.** Where a recorded reason is `Memory {about, slot}` on a `caused` kind, the
record also cites `Event(memory.event)`, taken at record time (the generalisation of what `world.rs:698` does for
goal changes). Where a reply's terms include beliefs about the sender, the reply cites the `learned_event` of the
three heaviest by magnitude, ties by `FactRef` order. "The three heaviest" is the definition of the edge set and
is documented as such in `STORY.md` §3.2.

**L4. A wrong belief used cites its learning.** `wrong-belief-use` becomes `caused` and cites the belief's
`learned_event`, which completes lie, hearing, use, harm as one chain.

**L5. Belief use is captured for every controller.** The capture becomes a function of the view and the turn that
was applied, called for native and external turns alike.

**L6. Reading.** `Causes` gains a bounded walk returning the events and whether the walk was complete, a reverse
index for effects, and a role for each edge derived from the two kinds: `plan` (the cause is the adoption event of
a `decided-by` effect), `promise` (through a commitment), `learned` (the cause is a `fact-learned` or
`incident-learned`), `recorded` (anything else a resolver named). `worldlab why` gains `--roles`, `--effects`,
`--max-hops` and `--max-nodes` and prints `complete` or `truncated at N`. The unbounded walk stays for callers that
need the whole closure; recognition keeps its own limit of eight.

More recorded causes mean more `because` chains for observer patterns. That is intended; the per-storylet match
counts before and after go in §13.

### 5.2 Incidents

**The record** (a protocol type, since a controller sees it):

| Field | Meaning |
|---|---|
| `kind` | an `incident` kind from content (dense ID) |
| `doer`, `target` | who is said to have done it, and to whom if anyone |
| `day`, `place` | when and where it is said to have happened; the place may be unknown |
| `source` | took part; saw; told by a person; read in an item; read on a town's board |
| `evidence` | an `EvidenceStatus`, reused: root, deliveries, supporting roots, repetitions |
| `confidence`, `hops`, `learned` | as on a belief |
| `status` | held, contested or withdrawn (not "standing", which is a guild's and a name's word) |

Simulation-side only, as `origin` is on a belief: the event at which the holder learned it (for L3). For someone
who took part or saw, that is the recorded act itself.

Two records with the same kind, doer, target and day are one incident; a second arrival merges as a belief does (a
new root supports, a repeated root does not). The cap is `incident-limit`, and a kind may carry a cap of its own
as a fact kind does, so that the commonest act cannot fill the store. Eviction takes the lowest of confidence
times the kind's weight times freshness, then the oldest learned, then ascending (kind, doer, target, day); an
incident whose target is the holder or a friend of the holder goes last.

**Kinds** are declared in the world pack and named on a chronicle kind's roles, as a `deed` line is:
`incident "<kind>" doer="<role>" target="<role>"`. An incident kind names the deed kind it is an instance of where
there is one. Start with these eleven and no more, mapped onto existing chronicle kinds: `stole` (a lift, a store
theft and a robbery are one kind), `broke-word` (a promise broken by absence or by leaving early), `kept-word`,
`abandoned`, `saved`, `treated`, `attacked`, `killed`, `misled`, `falsely-accused` (a posting overturned),
`refused-help`. Read `native_chronicles.rs` for the real chronicle names; do not add a chronicle kind to carry an
act that one already records. `kept-word` is by far the commonest: give it a low weight and its own cap.

**Incidents and deeds stay separate.** A deed is how much a person is known for a kind of act, and drives name and
standing (`RENOWN.md` §2). An incident is one act, and drives impressions. Both come from the same recorded event
to the same witnesses and travel separately; storing an incident never writes a deed belief. P3 reports how often
a person holds an incident with no deed of its kind for the doer, as a finding for the owner.

**Who gets one when the event is recorded:** exactly the people who today receive that event's deed belief or
relationship memory, through the same witness computation and the same `event_known` gates. A recogniser of stolen
goods gets an incident naming the carrier, as they get the deed today; that is the native source of a false one.

**Telling.** `Tell` gains incidents beside facts (one verb, one definition). The teller must hold the incident. The
hearer stores it as told, one hop further, with confidence reckoned exactly as `tell_fact_with_cause` reckons a
fact's. For a `lie-allowed` incident kind a teller may name a different doer; that is a lie, recorded as one and
known only to the liar, with the liar as root. Tavern talk passes up to `gossip-incidents` each way per
conversation, ordered by the topic rule facts use; the share policies, secrecy and a bribe for silence withhold an
incident whenever they would withhold its deed.

**Learning by word is recorded.** An incident stored or changed by being told or read writes `incident-learned`
(a `caused` kind) citing the telling or the reading; it is to incidents what `fact-learned` is to tracked facts.
An incident its holder took part in or saw writes nothing further: the act's own event is its record.

**Correction.** The holder's own sight of the same act with another doer replaces the told one and blames the
direct teller through the existing misinformed path. A posting overturned, or a teller admitting a fabrication,
marks as withdrawn the incidents of those present whose root is that accuser. A withdrawn incident is kept (it is
evidence of having been misled) and counts toward no impression.

**Written.** A guide may carry up to `guide-incidents` of its author's incidents beside its facts; reading stores
them as read in that item. Reading a board that posts an accusation stores an incident with the board as source.
This is the last item of the phase and is dropped first if the phase runs long; say so in §13.

**Seen by a controller** as `incidents` on the person's own state, borrowed in place as beliefs are.

### 5.3 Impressions

A world-pack family `impression`, compiled by Cardinal, with dense IDs in `ids.lock`.

```kdl
impression "let-me-down" {
    says "someone who has failed them more than once"
    about "doer"
    count "broke-word" "abandoned" {
        target "self"
        source "took-part" "saw"
    }
    at-least 2
    within-days 30
    min-confidence 500
    unless "kept-word" at-least=2 after=#true
    weighs "reply" -300
    weighs "approach" -200
    fixture {
        expect { incident "broke-word" day=3; incident "broke-word" day=11; }
        miss "at-least" { incident "broke-word" day=3; }
        miss "source" { incident "broke-word" day=3 source="told"; incident "broke-word" day=11 source="told"; }
    }
}
```

The notation above shows the parts; settle its exact spelling against Cardinal's conventions.

- `about` names the incident field the impression's subject is read from. Every clause is keyed by that subject,
  so a clause reads at most the holder's incidents of one person.
- `count` is a set of incident kinds with optional `target` (`self`, `friend`, `any`) and `source` filters;
  `at-least`, `within-days` and `min-confidence` apply to it. It counts distinct incidents: however many times one
  was told, it is one. `roots N` asks besides that the counted incidents go back to at least N different roots,
  which is how an impression built on hearsay asks for independent sources. A withdrawn incident counts for
  nothing.
- `then` is one optional second `count`, all of whose incidents are later than the first clause's earliest.
- `requires "<impression>"` asks that the holder also hold that impression of the same subject. An impression that
  is required may not itself require one: depth two, refused by the compiler beyond that.
- `unless` is a `count` over held incidents that, when met, stops the impression. It says "unless I hold this", so
  not having heard of something never satisfies a negative.
- `weighs "<hook>" <weight>` adds a scored term at a hook (below). An impression with no `weighs` and no storylet
  that requires it is refused: one nothing reads is not shipped.
- A `fixture` gives one `expect` and at least two `miss` cases, each naming the clause that fails. One miss is too
  few incidents. The other is about where they came from: for an impression that admits told incidents, the same
  tellings all from one root; for one that does not, the same incidents held only as told. A pack with an
  impression that has no fixture, or whose fixture fails, does not compile.

Cardinal refuses an impression with no `about`, more than two counting clauses, a zero or missing `within-days`,
an unknown kind, or a `requires` cycle. Nothing in the notation can name a person other than through an incident
the holder holds, so no population join can be written.

**The evaluator** is a pure function in `a2-model` over (the pack's impressions, one person's incidents, today)
that returns, per subject, the impressions held with up to four supporting incidents each. Cardinal runs fixtures
with it, which gives `a2-cardinal` a normal dependency on `a2-model`: record it in `docs/STRUCTURE.md` §3 and as a
decision. If `battlelab check` refuses the edge, keep the evaluator in `a2-model`, have Cardinal require that
fixtures exist, and run them in a Cardinal test over the shipped tree; write down which was done.

**Held, not recomputed per decision.** The simulation re-evaluates a subject's impressions when one of the
holder's incidents of that subject is stored, changed or evicted, and everyone's at the daily review (windows
lapse). The result is saved state, capped by `impression-limit`. An invariant test asserts the saved impressions
equal a fresh evaluation at every checked snapshot.

**Hooks**, a closed list:

| Hook | Where | Effect |
|---|---|---|
| `reply` | `proposal_score` | a term when the sender is the subject, recorded as a reason |
| `approach` | `can_propose`, the `trustworthy` predicate, and the smith and seller keys in `routes.rs` | a term in the proposer's willingness to depend on the subject |
| a storylet `require` | offer storylets | a predicate "the actor holds impression X of the candidate" |

A hook is added elsewhere only with a fixture in which it changes the act chosen. A term is recorded as
`ReasonRef::Impression {impression, about}` (a term, not a cause), and the event also cites the learning events of
up to three of the supporting incidents (L3's rule).

**Shipped set.** Three and one composed, each with a decision it changes:

| Impression | Holds when | Changes |
|---|---|---|
| `let-me-down` | two first-hand failures toward the holder in thirty days | `reply` and `approach` against |
| `stood-by-me` | two first-hand acts of saving, keeping or treating the holder | `reply` and `approach` for |
| `ill-spoken-of` | two told incidents of harm, `roots 2` | a smaller `reply` against |
| `borne-out` | requires `ill-spoken-of`, then one first-hand incident of harm | makes the offer `warn-a-friend` available |

`warn-a-friend` is an offer storylet: the actor tells a friend the supporting incidents, choosing a friend they do
not presume to hold them once §5.4 exists. The numbers above are starting values. Rule 7 of §4 decides what stays.

### 5.4 Other minds

Both parts live on the relationship, so they are bounded by `relationship-limit` and seen through
`RelationshipStatus` by every controller.

**Presumed.** A ring of at most `presumed-limit` entries per relationship: a fact key or an incident's identity,
the value as the holder last knew the other to have it, and when. It is written only when:

- the holder told them (a `Tell`, a tavern conversation, a kept sale of a fact);
- they told the holder;
- both were direct witnesses of the same event *and* the other was among the holder's attended people there;
- both were present at a raid's briefing (§5.5).

The oldest entry is evicted first, ties by key. Nothing is presumed about a person the holder has no relationship
with. The holder may be wrong in every ordinary way: the other did not believe it, has since learned better, or
has forgotten. No rule corrects that except what the holder later sees or hears.

Used by:

- topic choice in a conversation or a `share-useful-discovery`: leave out what the listener is presumed to hold at
  that value (today one list is built for every listener, `storylet.rs:259`);
- selling a fact: skip a buyer presumed to hold it (generalising `storylet.rs:310`);
- `warn-a-friend` and the briefing: choose those not presumed to hold it.

**Answers.** Per relationship and per class of proposal (commercial, time-bound practical, social, information,
command: a closed enum mapped from `Proposal`), saturating counts of accepted, refused and left unanswered, as the
proposer saw them. A reply the proposer never received counts for nothing.

**The expected answer.** With no answer on record from that person in that class there is none: no term, no gate,
and the proposer behaves as today. With `n` answers of which `a` were acceptances it is
`floor((1000 × a + 500 × k) / (n + k))` per mille, `k` being `answer-prior`, through the `a2_base::fixed` helpers.
It enters two places: `can_propose` refuses a target whose expected answer is under `approach-floor`, and the keys
that rank people add `expect-weight` times its distance from 500. It is recorded as a reason term where it
weighed. The existing pause after a remembered refusal (`social.rs:163`) stays as it is; the counts outlast it.

**Forecast and outcome.** `commitment-proposed` gains an optional field holding the proposer's expected answer,
absent when there was none. `a2-analysis` reads forecast against outcome from the chronicle alone and `worldlab
health` reports, per class and per band of two hundred per mille, how many proposals there were and how many were
accepted, in integers.

### 5.5 Society: measure, then bridge

**Measure (no change to behaviour).**

1. Counters where there are none, through the existing `Tallies`: raid calls, sign-ups, musters, attempts and
   their failures by reason; boss surprises; guild meetings, votes, orders given and followed; pool consults;
   quartermaster issues; broken promises by `BreakReason`, and of the no-shows how many obligors were hurt past the
   point at which the agent stays away (`actions.rs:1346`) or in nerve withdrawal.
2. One overlay per link under `experiments/deep-sim/links/`, each a `patch` with its question as a header comment:
   no sharing of boss patterns at muster; no guild knowledge pool; no guild combat orders and standards; no
   quartermaster issue; deed terms out of replies; reliability out of replies; `gossip-facts 0`.
3. A `matrix` plan over the standard batch. For each link the register in §7 gets one of: *changes outcomes*
   (metric, paired median, interval), *no measurable effect*, *not exercised* (the denominator was zero).

Nothing is tuned on these findings. A subsystem whose removal changes nothing is a finding (`ROADMAP.md`).

**Bridges.** Each has a trigger read from the measurement, a switch, and a paired batch of its own.

| Bridge | Build it when | What it is |
|---|---|---|
| **A briefing someone can miss** | removing muster sharing changes a boss outcome (surprises, deaths in the boss's room, attempts before a clear) in the batch, or the battle scenarios with a true, a stale and no briefing differ | Muster no longer tells everyone everything, and `Raid.prepared` goes. `boss_setup` gives each fighter the briefed knowledge of their own `boss-pattern` beliefs, in a raid and in a party alike (today each gets the pooled set). The leader briefs by telling those present, an ordinary `Tell` to each; the native leader does it when they hold a pattern they do not presume some raider to hold, and a raider tells the leader likewise. Whoever arrives afterwards has not heard it. `misleading_briefing` (`boss.rs:135`) reads the fighter's own belief and who told it. |
| **Absence with a cause** | at least one in ten no-shows in the batch is by an obligor who was unfit | `BreakReason::Unfit`, recorded by the resolver when the obligor was unfit at the deadline, with the consequences of cannot-pay (no deed, no karma, no betrayal). The other party's relationship takes the softer rule only if they attended the obligor while the wounds showed, between the injury and the deadline; otherwise it takes the no-show rule and they hold a `broke-word` incident. Seeing the wounds within `excuse-days`, or being told, applies an offsetting rule and marks that incident withdrawn. |
| **The roster as a person sees it** | musters fail for want of numbers while people who met the level ask stayed unsigned | A consideration input: how many signers the person can see for a call they know of, from what their view already shows of that commitment and of who stands with the caller; a curve on `join-raid` and on keeping the sign-up. |

If the first trigger is not met, the finding is "a briefing carries no stakes"; other minds is then proven on
telling and selling alone, and the unmet row in §7 says so. None of the three changes what a boss asks.

### 5.6 Switches and experiments

| Capability | Off when |
|---|---|
| incidents | `incident-limit 0` (none stored, none told, no `incident-learned`) |
| incidents in talk | `gossip-incidents 0` |
| impressions | `impression-limit 0` |
| presumed knowledge | `presumed-limit 0` |
| expected answer | `expect-weight 0` and `approach-floor` at its minimum |
| each bridge | its own flag |

`experiments/deep-sim/off.kdl` sets all of them; one overlay per capability sets only its own. P7 runs the shipped
pack, `off`, and each single-capability-off overlay as one `matrix`. The comparison of `off` with the P0 baseline
is reported too, from the two batches' metrics files (a run saved by the baseline's executable will not load in a
later one): what differs there is the causal links of §5.1 and the repaired defects, and anything else is a leak
in a switch.

### 5.7 Blindness tests

One helper in the simulation's tests: given a world, a mutation of something a named person has no way to know,
and a number of that person's wakes, it runs the original and the mutated world side by side and requires the
person's `Observation` and `Turn` to be equal at every wake, through the borrowed view and through the owned one.

Mutations, each a test:

- who did an unnoticed theft;
- another person's beliefs, incidents, impressions, traits and purse;
- another person's presumed entries and answer counts;
- what the holder told someone and that person then disbelieved;
- a guild backing pledged in private;
- a boss pattern known to someone the holder has no relationship with.

A new store or hook lands with its mutation in this list in the same commit.

## 6. Phases

Each phase ends with §0.4's four steps. Format constants are bumped in the commit that changes the encoding
(`docs/STRUCTURE.md` §4); the pinned `SAVE_FORMAT` test and `tests/conformance` change with them.

### P0. Baseline and defects

1. Create `deep-sim`. Run `make ci`, `make exercise` and the standard batch into `batches/deep-sim/base`; record
   every failure as known, with its test name, and the exercise's six measured values. (The profile's `reference`
   column is an older measurement and is only printed; a measure fails when its measured value passes `stop`.)
2. **Sour memories are never found.** `relation_effect_id` writes a memory's magnitude as a largest absolute value
   (`social.rs:365`), so `memory_reason(…, Sour)` (`crates/sim/src/evidence.rs:36`) matches nothing outside tests
   and a theft never cites the thief's sourest memory. Failing test; then give the magnitude the sign of the delta
   with the largest absolute value (trust, then affinity, then respect on a tie) and check every reader of
   `magnitude` and of `MemoryView.weight`. `fix:` commit; reasons change, so compare by batch.
3. **A nerve check that never binds.** `crates/agent/src/agent/social.rs:313` and `romance.rs:58` require a
   perceived `nerve_band < 4`, and the band is only ever 0, 1 or 2 (`observation.rs:144`: nerve 0 to 2 is band 0, 3
   is band 1, 4 and over is band 2). The sign-up screen and the romance gate therefore pass people whose nerve has
   gone. Failing test; the intended test is nerve under 4, which is band under 2. `fix:` commit; compare by batch.
4. **Doc drift.** `AGENTS.md` and `docs/RELEASE-PRODUCER.md` mention a calibration schema file that does not exist.
   `fix:` commit.
5. The blindness helper of §5.7 with its first mutation (the unnoticed thief), passing on today's code.

Gate: the baseline is recorded and the helper passes.

### P1. Society, measured

§5.5's counters, overlays and matrix. No change to behaviour. Tallies are saved state, so world hashes move and
`SAVE_FORMAT` is bumped; the proof that nothing else moved is `compare` against the baseline showing a paired
difference of zero for every metric that existed before. Gate: that comparison; the links register filled; each
bridge's trigger answered yes or no with its figure.

### P2. Causal links

L1 to L6 of §5.1, in that order. Tests:

- a fixture of a lie told, heard, assumed by a plan, used wrongly and paid for, with the exact edge set and roles;
- an unrelated event at the same place and minute has no edge to any of them;
- a reply that weighed a memory still cites the right event after that memory's slot is reused;
- the bounded walk reports `truncated` on a chain longer than its limit and `complete` otherwise;
- an external controller's turn yields the same belief-use capture as the native one over the same view.

Gate: `worldlab health` cause coverage does not fall for any kind; story fixtures pass; match-count changes listed.

### P3. Incidents

§5.2, in this order: the type, the store, the content family and its kinds; recording to witnesses; the view and
the protocol; telling and tavern talk; `incident-learned`; correction; `worldlab` inspection (an `incident`
reading beside `fact`, and incidents on `player` and `rel`); written incidents last. Tests:

- an unnoticed theft leaves incidents with the thief alone; a noticed one with each who noticed, and no one else;
- a told incident reaches the hearer without an event behind it and with one more hop;
- two tellings from one root are one; from two roots they support each other;
- a lie naming another doer is held by the hearer and traced by `worldlab` to the liar;
- the carrier of stolen goods is held the doer by the recogniser, and the first thief is not revealed;
- a full store evicts in the stated order; incidents done to the holder or to a friend go last; one kind at its
  own cap evicts within the kind;
- an incident its holder saw writes no `incident-learned`; the same incident told to another writes one;
- the blindness mutations for incidents;
- a save restored mid-run continues to the same hash.

Gate: in the standard batch, incidents are held by people in every seed, per-player state and chronicle bytes are
inside their gates, and the before and after figures are in §13.

### P4. Impressions

§5.3: the family and Cardinal's checks; the evaluator and its fixtures; saved impressions and the invariant; the
three hooks and `ReasonRef::Impression`; the shipped set; `warn-a-friend`; `worldlab player` shows a person's
impressions with their support. Tests, for each shipped impression:

- a fixture world in which it changes the act chosen (a refusal that was an acceptance, another smith chosen, a
  warning told) and the same world with `impression-limit 0` in which it does not;
- two people with different exposure to the same events hold different impressions of the same person;
- the reply's reasons name the impression and its causes reach the supporting incidents' learning events;
- told copies of one root do not make `ill-spoken-of`;
- the blindness mutations for impressions.

Gate: rule 7 of §4 applied to the standard batch for each impression, with the share of people holding it and the
count of events whose reasons name it.

### P5. Other minds

§5.4: presumed entries and their four writers; answer counts; the expected answer and its two uses; the forecast
field and the health rows. Tests:

- a teller leaves out for one listener what they told them yesterday and says it to another;
- a seller skips a buyer they told, and still offers to one who learned it elsewhere (the seller cannot know);
- after refusals of one class, the proposer approaches someone else, and with `expect-weight 0` does not;
- a refusal the proposer never received changes nothing;
- with no history, every proposer-side decision equals the one made with the switches off;
- the blindness mutations for presumed entries and answers.

Gate: forecast-against-outcome rows exist for every class with proposals in the batch; the share of proposals
whose target changed against the switch-off overlay is reported.

### P6. Bridges

Only those whose trigger P1 answered yes, each as §5.5 describes, each with its switch, its fixture and a paired
batch. For the briefing: a fixture in which a leader presumes a raider knows a pattern they do not, does not tell
them, the raider goes in without it, a later telling changes what the leader presumes, and the mutated-world test
shows the leader's choice does not move with the raider's real knowledge. The fight's outcome is whatever the
engine makes of it. Gate: floor-clear days and deaths in the boss's room for each seed, bridge on against off,
written in §13 whichever way they moved.

### P7. Evaluation and close

1. The matrix of §5.6 on the standard seeds and, once, on the held-out seeds.
2. Budgets: the exercise's six measures and the batch's three hard gates, before and after.
3. **Reading packets.** From one seed, shipped and `off`, ten items chosen by a fixed rule written down before the
   runs are opened (for instance the ten refusals of highest notability whose reasons name an impression or an
   expected answer, and their counterparts by person and day in the other run). For each item: the events, what
   each person involved held at the time, the reasons recorded, and what followed. Three agent readers with no
   knowledge of the campaign answer, per item: what happened; who believed what, and on whose word; why the person
   acted; what the reader would cut; what they expected and did not find. Also three ordinary lives chosen by ID,
   so the dull case is read too. Reports go under `docs/story-reading/deep-sim/`.
4. The docs of §9, the decisions of §8, the register of §7, and the final report.

## 7. Acceptance register

| # | Behaviour | Proof |
|---|---|---|
| 1 | `make ci` passes apart from P0's known failures; `make determinism` passes | the commands |
| 2 | Every mutation of §5.7 leaves the observer's observation and turn equal, over both views | the tests, by name |
| 3 | The lie-to-harm fixture has exactly its expected edges and roles; the unrelated neighbour has none | P2 tests |
| 4 | A bounded walk says when it is incomplete | P2 test; `worldlab why` output |
| 5 | An incident told is held as told, with its teller and root, and never as the act | P3 tests; a Cardinal test that the sentences for `incident-learned` and for an impression's reason speak the holder or teller and cannot mark them `unsaid` |
| 6 | Copies from one root are one piece of evidence, for incidents and impressions | P3 and P4 tests |
| 7 | Each shipped impression changes a chosen act in a fixture and does not with its switch off | P4 tests |
| 8 | Each shipped impression is held by some and not most in every standard seed, and its reason appears on events | batch figures |
| 9 | Presumed knowledge changes what is told to whom; the expected answer changes whom is approached | P5 tests; batch share |
| 10 | Forecast against outcome is reported per class with its counts | `worldlab health` |
| 11 | With every switch off, the only differences from the baseline are those §5.6 names | `compare` output |
| 12 | Each link of §5.5 is classed, with its figure | the register in §13 |
| 13 | Each bridge was built or not by its trigger, and each built one has a paired batch | §13 |
| 14 | Exercise stop lines and batch hard gates hold | the commands, before and after |
| 15 | A saved run restores and continues to the same hash with every new store populated | test |
| 16 | An external controller sees incidents, impressions, presumed entries and answers, can tell an incident, and is offered `warn-a-friend` | protocol round-trip fixtures; a scripted external turn |
| 17 | Reading packets and three reader reports exist, with the dull lives included | files |
| 18 | The owner has read the packets | pending the owner |

## 8. Contract changes to surface

Each is written into `docs/DECISIONS.md` (from D92) in the commit that makes it, and listed in the final report.

- **State:** `Belief.learned_event`; the incident store; saved impressions; `Relationship` gains presumed entries
  and answer counts (its size assertion and the §11 budget row change); memory magnitude becomes signed in fact.
- **Protocol:** incidents and impressions on the person's own state; presumed and answers on `RelationshipStatus`;
  `Tell` carries incidents; `ReasonRef::Impression`; a reason term for the expected answer. `PROTOCOL_VERSION`.
- **Chronicle:** `incident-learned`; `wrong-belief-use` becomes `caused`; more causes on adoption and reply events;
  a forecast field on the proposal event; `BreakReason::Unfit` if that bridge is built.
- **Content:** the `incident` and `impression` families, their locks, new tunables and calibration entries, the
  `warn-a-friend` storylet, new view predicates and inputs in the registry.
- **Formats:** `SAVE_FORMAT`, `PACK_FORMAT`, `PROTOCOL_VERSION`, and `RUN_FORMAT`, `TELLING_FORMAT` or the
  chronicle codec where their encodings change. Old saves are refused, as now.
- **Structure:** `a2-cardinal` depends on `a2-model`, if that route is taken.
- **Behaviour:** muster no longer pools boss patterns, `Raid.prepared` is removed and each fighter is briefed from
  their own beliefs, if that bridge is built (revises part of D47). The two repaired checks of P0 change who is
  screened out of a raid and what a theft cites.
- **Design docs that change meaning:** `STORY.md` §2 (`earn` is built, for people, as impressions) and §3.2 (what
  a cause now includes).

## 9. Docs to update, in the same change as the code

`docs/knowledge-and-social.md` (incidents beside beliefs; telling; presumed and answers on the relationship),
`docs/agents.md` §7, §10 and §11 (the hooks, the expected answer), `docs/STORY.md` §2, §3.2 and §8,
`docs/STORYLETS.md` (the new offer and predicate), `docs/RENOWN.md` §2 and §4 (an incident beside a deed),
`docs/GUILDS.md` and `docs/knowledge-and-social.md` §10 (briefing, if built), `docs/protocol.md`,
`docs/architecture.md` §11, `docs/content-cardinal.md` (the two families and their fixtures), `docs/worldlab.md`
(the `why` options, the incident reading, the health rows), `docs/STRUCTURE.md` §3 and §4, `docs/ROADMAP.md`
(briefing leaves "Not built" if built), `docs/DECISIONS.md`.

## 10. What this does not do

- Goals inferred from behaviour; beliefs about beliefs; a planner that searches over others' replies.
- Counteroffers, bargaining rounds, role assignment in a raid, votable guild policy, blame after a failed raid.
- Fabrication by the native agent; diaries; an incident kind for anything the chronicle does not already record.
- Moving `AffairBelief` into the incident store.
- Linking `a2-story` into the simulation, or any change to what observer patterns may read.
- Forward recognition, story composition in the story pack, a director, event storylets.
- Qualification at 500 or 1,000 people; any change to boss strength, injury, pacing or calibration made to reach a
  result; a browser or MCP client; an LLM anywhere in a decision.
- Merging to `main`, re-pinning the reference, or pushing.

## 11. For the owner, afterwards

- The reading packets and reader reports (register row 18).
- Whether `AffairBelief` should become an incident kind.
- How often an incident is held with no deed of its kind, and whether the two should be joined.
- The `fix:` commits to cherry-pick to `main`.
- Each finding of "no measurable effect" in the links register: a subsystem to repair, cut or leave.
- When `deep-sim` merges, relative to the port's cutover.

## 12. Decision log

The executor appends: date, the question, what was assumed, why, and what would reverse it.

- **2026-10-12. The phase-end loop is too slow as written.** Measured on the untouched tree: a cold `make ci`
  is 57 minutes (15 of build, 26 of workspace tests, 7 of determinism); a 180-day exercise seed is 85 to 265
  seconds of simulation, not the six the profile's reference implies. The owner asked for the loop to be cut.
  Assumed: a phase ends with the tests of the crates it touched (by crate, not the workspace), `make exercise`
  only where its counters matter, and the paired standard batch; the full `make ci` runs after P3 and at the
  P7 close. Reverse it by running `make ci` at any phase end; nothing else depends on the choice.
- **2026-10-12. The standard batch does not use `--profile exercise`.** That profile runs its seeds one after
  another so their timings compare (16 minutes). The same world is
  `batch --overlay experiments/exercise.kdl --floors 3 --day-cap 180 --seeds 1,2,42 --metrics-only`, which runs
  the seeds side by side (5.5 minutes) and reaches the same clear days. Timing metrics from these batches are
  therefore not comparable with the exercise's and are not reported as such. A run directory is 0.7 GB; they
  are deleted once compared and the metrics files kept.
- **2026-10-12. `main` moved during P0.** `deep-sim` was fast-forwarded from `9c487211` to `af2f83d5`
  (worldlab storage only) after the baseline `make ci` and before the exercise and the batch.
- **2026-10-12. Calibrated numbers cannot be switched by an overlay.** Calibration is applied after overlays
  (`TUNING.md` §1), so `patch tuning { gossip-facts 0; }` compiled to a pack that still said 2 and the
  `no-gossip` run was bit-identical to the baseline. Assumed, against rule 9 of §4: every switch and cap of
  §5.6 (`incident-limit`, `gossip-incidents`, `impression-limit`, `presumed-limit`, `expect-weight`,
  `approach-floor`, `answer-prior`, the bridge flags) is an uncalibrated `tuning` field, as `belief-limit` is,
  so that `experiments/deep-sim/off.kdl` can set it. Reverse it by moving the weights into the calibration
  profile once the experiments are over; the off overlay then becomes a calibration grid.
- **Owner, during P3: the campaign moves to `main`.** `deep-sim` was merged into `main` (which had taken a
  set of performance changes) and work continues there. This replaces decision 1 of §3 and the branch rules
  of §0.3 and §10; still never push. Four files conflicted where the performance work and the campaign
  touched the same lines (`agent.rs`, `observation.rs`, `social.rs`, `topics.rs`); the topic scorer keeps the
  performance work's per-kind worth table and the campaign's incident ranking reads it. Batches made before
  the merge are not comparable with those after it: the P3 phase-end batch is the new reference.
- **An agent's cleanup removed the integrator's scratch directory**, and with it the raw P0 logs. Their
  figures are in §13. Scratch for phase-end runs is now kept apart from the directory agents are told to use.
- **Owner, 2026-10-12, at the resume: the remaining phases run as orchestrated lanes.** This replaces the serial
  phases and the one-agent-at-a-time rule of §0.4 and the original §14: lanes in their own worktrees, the integrator
  verifying after each merge, one wide check at the close (§0.4, §0.7, §14.1). Assumed: the phase-end batch is per
  wave and not per phase, since the capabilities' own switches attribute a movement; `make ci` and `make exercise`
  run once, at the close; a lane may not run suites. What would reverse it: a wave whose batch moves and whose
  switches do not explain it, which sends the lanes back one at a time.

## 13. Campaign log

The executor appends one row per phase end: what landed, the commands run, the figures before and after, what is
unverified.

| Phase | Landed | Commands | Figures | Unverified |
|---|---|---|---|---|
| P0.1 baseline | branch `deep-sim` | `make ci` at `9c487211`; `make exercise` and `target/iteration/worldlab batch --overlay experiments/exercise.kdl --floors 3 --day-cap 180 --seeds 1,2,42 --metrics-only -o batches/deep-sim/base` at `af2f83d5` | **Known failures:** battlelab suites `morale-cascade` (54.7% rout) and `narration-reads-well` (3 unresolved pronouns, `floor1-frenzy-boar`), and so the test `a2-battlelab tests::every_fast_check_suite_passes_on_the_shipped_packs`; `make exercise` fails with "day 100 decision cost was not measured" (seeds 2 and 42 clear floor 3 on days 56 and 88 and the run ends there) and its simulation time is 498 s against a stop of 45 s. Everything else in `make ci` passed, determinism included. Floor 3 cleared on day 119, 56 and 88 (seeds 1, 2, 42) | The exercise's six measures were not printed because the command failed first; the batch's metrics stand in |
| P0.2 to P0.5 defects and the blindness helper | `d54b9497` (sour memories signed), `313ed257` (nerve band check binds), `a91c2fec` (calibration docs), `9a519166` (`crates/sim/src/blindness_tests.rs`: `assert_blind`, `assert_blind_between`; mutations: the unnoticed thief seen by a bystander and by the victim, another's purse) | `cargo test --profile iteration-test -p a2-sim -p a2-agent -p a2-model` passes; the standard batch into `batches/deep-sim/p0` | Floor 3 cleared on day 68, 100 and 82 (was 119, 56, 88): the two fixes change who is screened from a raid and what reasons are recorded, and three seeds do not say which way the world moved. `batches/deep-sim/p0` is the reference for P1's zero-difference proof | Finding: only the owned `Observation` carries `opportunities`, so a decision over the borrowed view never takes a storylet offer; the helper compares each view across the two worlds, not the two views with each other |
| P1 society, measured | `7cb39d82` (counters: `funnel.<stage>` rows `muster-briefing`, `guild-order-carried`, `quartermaster-issue`, `promise-broken`, `no-show-fitness`; `SAVE_FORMAT` 70), `00ab171e` (seven overlays under `experiments/deep-sim/links/`; four `withhold-*` tuning switches, zero as shipped; `pool-capacity 0` allowed; overlays may patch `guilds`; `PACK_FORMAT` 73), `f48d33af` (`experiments/deep-sim/links.json`; a plan-level `overlays` list in the matrix manifest) | `target/iteration/worldlab matrix experiments/deep-sim/links.json` (36 minutes, 24 runs) into `batches/deep-sim/p1-links`; its baseline compared key by key with `batches/deep-sim/p0/metrics.csv` | **Nothing else moved:** of 6,768 metric keys present before, the only ones that differ on any seed are timings and sizes (`elapsed_micros`, `ns_per_decision`, `day100_ns_per_decision`, `decisions_per_second`, `story.recognition_micros`, `instrumentation.state_bytes`, `peak_allocation_bound*`, `snapshot_bytes`). The links register and the triggers are below | Three seeds: every interval below is a pilot. The run directories were deleted (14 GB); metrics, health and `matrix.json` are kept |

**Links register (P1).** Paired median over seeds 1, 2, 42 and the matrix's bootstrap interval; baseline medians are floor 3 cleared on day 82, 25 deaths, 12 boss surprises.

| Link removed | Class | Figures |
|---|---|---|
| Boss patterns shared at muster | no measurable effect in the batch | clear day 0 [-13, 14]; deaths 0 [-4, 5]; surprises +1 [0, 1]. Only 63 of 211 musters passed any pattern on (5 of 22, 58 of 122, 0 of 67), and seed 42 is bit-identical to the baseline |
| Guild knowledge pool | changes the world, direction not established | clear day -26 [-33, 6]; deaths -10 [-11, 3]; surprises -1 [-2, -1]. About 2,000 to 3,200 pool consults a run |
| Guild combat orders and standards | changes outcomes, and for the better when removed | clear day -4 [-29, -4]; deaths -4 [-9, -2]; both exceed the matrix's noise test on three pairs. A finding for the owner: support in a fight costs days and lives here, or three seeds mislead |
| Quartermaster issue | not exercised | 77 attempts in three runs, none issued (the store had no draught or the fighter no room); the variant is bit-identical |
| Deed terms in replies | changes the world, direction not established | clear day +3 [-43, 9]; deaths -11 [-15, 10] |
| Reliability in replies | changes the world, direction not established | clear day -23 [-41, 7]; deaths +1 [-18, 14] |
| Tavern gossip | not measured | the overlay did not take effect (decision log); a working switch is owed |

Other figures the counters gave, for the owner: of 1,919 musters in three runs, 158 formed; 1,613 failed for too few signed and 148 for too few present. Promises broken by absence number 2,079, 3,560 and 2,477 a run.

**Bridge triggers (P1).**

| Bridge | Trigger | Answer |
|---|---|---|
| A briefing someone can miss | removing muster sharing changes a boss outcome in the batch, or the battle scenarios with a true, a stale and no briefing differ | **Yes, on the second clause only.** The batch shows nothing (above). Battlelab's `misinformation` suite on the baseline: first kill in 66 ticks told true against 116 told false |
| Absence with a cause | at least one in ten no-shows is by an unfit obligor | **No.** Hurt or nerve-withdrawn obligors were 86 of 2,079, 38 of 3,560 and 45 of 2,477 no-shows: 4.1%, 1.1% and 1.8%. Not built |
| The roster as a person sees it | musters fail for want of numbers while people who met the level ask stayed unsigned | **First half yes** (84% of musters fail for too few signed). The second half is not yet counted; a counter of eligible unsigned people at a failed muster is owed before P6 |

| Phase | Landed | Commands | Figures | Unverified |
|---|---|---|---|---|
| P2 causal links | `d935f0f1`, `4ef8e334` (a belief keeps its learning event; `SAVE_FORMAT` 71), `4977ffbc` (a plan's adoption cites its assumptions' learning), `8521284f` (weighed memories' events; a refusal's three heaviest beliefs), `264789b7` (`wrong-belief-use` and `conversation` are `caused`), `ede651e0`, `56030cb0` (belief use for every controller), `5b25c70c` (bounded walk, effects, roles, `worldlab why --roles --effects --max-hops --max-nodes`); D92 to D97. Then `149a26bc` (roster counters; `SAVE_FORMAT` 72) and `997ba34d` (`withhold-gossip`; `PACK_FORMAT` 74) | the crate suites of sim, agent, model, analysis, story, protocol, content pass (the worker's run); `target/iteration/worldlab matrix experiments/deep-sim/gossip.json` into `batches/deep-sim/p2-gossip`, its baseline compared key by key with P1's | **The world did not move:** clear days 68, 100, 82 and every event count are as in P1. What moved: `story.broken-commitment-refusal` matches 235, 447, 299 to 452, 756, 556 (refusals now cite the memory they weighed; no other storylet's count changed); encoded chronicle 3,744, 4,182, 3,629 to 3,761, 4,203, 3,648 B per player-day; state 349,224 to 351,784 B per player. **Unused in the batch:** no `lie` and no `wrong-belief-use` event occurred in any seed, so the lie-to-harm chain is proven by fixture only | **Defect, owed a fix:** the belief-use pass re-walks the plan's next step and notes the `ascent-candidate` funnel a second time (attempts up 0.3%). **Known failure, missed at P0:** the encoded chronicle was already 3,744 B per player-day on the baseline against the 2,048 gate; the campaign reports its own increments against that. A Tell is now refused above eight false assertions (D-entry) and Tell records the conversation before its tellings; `make ci` not run (decision log) |

**Tavern gossip, measured with a working switch:** changes outcomes. Clear day -3 [-28, -2] (exceeds the noise test on three pairs), deaths -11 [-16, 7], surprises 0 [-2, 3]: the worlds without gossip cleared sooner. Another link whose removal does not hurt.

**The roster trigger, answered: yes.** At every one of the 1,613 musters that failed for too few signed, enough eligible unsigned people existed for the raid to form: on average 172 living people at the level ask, unsigned and in no raid, of whom 35 stood in the caller's town. The roster bridge is built in P6; the briefing bridge too; absence with a cause is not.

| Phase | Landed | Commands | Figures | Unverified |
|---|---|---|---|---|
| P3 incidents | `df4ce5c7` (record, family of ten kinds, store, recording, both views; `SAVE_FORMAT` 73, `PROTOCOL_VERSION` 39), `54674ada` (metrics, `off.kdl`), `755b1329` (`fix:` the belief-use reading tallies nothing), `ee2c54b5` (`Tell` carries incidents; `PROTOCOL_VERSION` 40), `b7b417a4` (tavern talk, `gossip-incidents`), `b4da3c35` (`incident-learned`), `314c4e29` (correction, withdrawal, `falsely-accused`), `0968168c` (`broke-word` cap 16), `33ed4740` (`worldlab incident`), `2d2714b4`; `PACK_FORMAT` 79; D98 to D107. Then the merge into `main`, `7f8a4107` | on merged `main`: `make ci`; `target/iteration/worldlab batch --overlay experiments/exercise.kdl --floors 3 --day-cap 180 --seeds 1,2,42 --metrics-only -o batches/deep-sim/p3-on`, and the same with `--overlay experiments/deep-sim/off.kdl` into `p3-off` | **`make ci`: only P0's known failures** (`morale-cascade`, `narration-reads-well` and the battlelab test over them); determinism passes. **Incidents are held by everyone in every seed:** 48, 56, 51 at the median and 64 (the cap) at the 99th percentile; by source took part 3,442/3,912/3,871, saw 3,736/2,996/3,668, told 1,303/2,330/1,862, read and board 0. `incident-learned` 4,690, 7,354, 6,388 events. Encoded chronicle 3,761, 4,203, 3,648 (off) to 3,768, 4,211, 3,657 B per player-day. The world is unmoved by incidents, as nothing reads them yet: clear days 68, 100, 82 on and off, and equal to the pre-merge figures, so the owner's performance changes preserved behaviour too. **Incident with no deed of its kind:** 5,125, 4,471, 5,222 of 6,873, 6,091, 6,995, every one in a holder at the `deed` kind's cap of 24 | **Not built:** written incidents (guides and boards), dropped as §5.2 allows. **Unused in the batch, proven by fixture only:** no `lie` and no `posting-fell` in any seed, so correction, withdrawal and `falsely-accused` never happened; `attacked` and `killed` are held by no one, `abandoned` and `saved` by a handful. The text client cannot tell an incident; the protocol can. Correction can blame an honest teller when two people did the same kind of act to the same person on one day (D105). A possible leak through `misinformed` naming its teller in an episode outcome was looked for and not reproduced |

| Phase | Landed | Commands | Figures | Unverified |
|---|---|---|---|---|
| P4 impressions, **stopped part-way at the owner's request** | `45b114a8` (`fix:` `misinformed` is known to the learner only: a teller mid-episode could see it in their episode outcome; D108), `3df2a296` (the `impression` family, Cardinal's checks, the evaluator in `a2-model`, fixtures run at compile time; `a2-cardinal` depends on `a2-model`; D109, D110), `4e4b8a2a` (held impressions, saved-equals-fresh invariant, both views, `ReasonRef::Impression`; D111, D112), `916c68c4` (the `reply`, `approach` and storylet `require` hooks; `let-me-down`, `stood-by-me`, `ill-spoken-of`, `borne-out`; `warn-a-friend`; D113). `SAVE_FORMAT` 74, `PACK_FORMAT` 81, `PROTOCOL_VERSION` 41, chronicle `CODEC_VERSION` 2 | the worker's: a2-sim (1,218 pass), a2-agent (477), the a2-cardinal impression and telling tests by name, `cargo check --workspace --all-features --tests`, both lints | **None from a batch.** Each shipped impression changes a chosen act in a fixture and does not with `impression-limit 0` (register row 7, by fixture) | No batch, no smoke: who holds each impression and how often a reason names one is unknown (register row 8 `not run`). The whole a2-cardinal suite, a2-analysis, a2-runtime and worldlab's tests were not run after `916c68c4`; `battlelab check` has not judged the new crate edge; `make ci` not run since P3 |

| Phase | Landed | Commands | Figures | Unverified |
|---|---|---|---|---|
| P4 finish | `4a916abe` (overlays `off.kdl`/`no-impressions.kdl`, `worldlab player` impressions, `impressions.holders_permille.*` and `impressions.named_by_events.*`), `e3117da7` (`let-me-down` counted over a fortnight: it was held by 519, 448, 480 permille of the living, over half in seed 1) | the standard batch shipped and with `off.kdl` into `batches/deep-sim/p4-on`, `p4-off`; one-seed attempts for the rewrite | After the rewrite: `let-me-down` 301, 365, 314; `stood-by-me` 338, 295, 292; `ill-spoken-of` 37, 37, 50; `borne-out` 16, 21, 22 (permille of the living); `p4-off` equals P3's off batch on every key but five funnel counters, which count the new `warn-a-friend` offer being evaluated and refused | Direction of the clear-day movement (floor 3 on day 75, 67, 71 on; 68, 100, 82 off) is not established by three seeds |
| P5/P6 tranche | roster input (`a1e780c7` and its merge: `raid-roster-seen`, curve `raid-roster-gathered`, `withhold-roster`, funnel row `roster-weighed`), presumed knowledge and answer counts (`lane/minds-state`), its uses in tellings, sales and warnings, the expected answer with its forecast field and health rows, the briefing bridge without `Raid.prepared`, `worldlab packet`; formats `SAVE_FORMAT` 77, `PACK_FORMAT` 85, `PROTOCOL_VERSION` 43; D114 to D121 | the §5.6 matrix (`experiments/deep-sim/matrix.json`, 10 candidates, 30 runs) into `batches/deep-sim/p7-matrix`; held-out seeds 101, 102, 142 shipped and with `off.kdl`, once | See the register below | See §15 |

**Matrix at the close (final tree, standard seeds 1, 2, 42; paired median difference of the variant against the shipped pack, bootstrap interval, `*` where the matrix's noise test is exceeded; clear days are floor 3).**

| Capability removed | Floor 3 clear day | Deaths | Boss surprises | Musters formed | Class |
|---|---|---|---|---|---|
| All of them (`off`) | +16 [-2, 35] | +1 [-5, 6] | 0 [-1, 5] | +31 [-21, 34] | the world's baseline; no single item exceeds noise |
| Incidents (store, telling, everything that reads them) | -2 [-16, 14] | -3 [-5, 13] | 0 [0, 1] | +3 [-16, 35] | floor 1 cleared 12 days sooner without them `*` [-15, -8]; otherwise no measurable effect |
| Incidents in tavern talk | +14 [0, 16] | -1 [-5, 3] | +1 [-1, 2] | +21 [10, 51] `*` | changes how many musters form, no other outcome |
| Impressions | +6 [4, 16] `*` | 0 [-11, 1] | +2 [1, 2] `*` | +23 [1, 29] `*` | changes outcomes: with them fewer sign up (sign-ups +237 [17, 366] `*` without) and floor 3 clears sooner |
| Roster input | -10 [-16, 25] | -4 [-8, 0] | 0 [-1, 1] | -10 [-15, 48] | no measurable effect in three seeds (on the wave-1 tree two seeds cleared about 40 days sooner with it and one 6 days later; on this tree the median is 10 days later with it: the sign moved) |
| Presumed knowledge | +23 [-3, 53] | -7 [-11, -1] `*` | +2 [0, 5] | +46 [7, 69] `*` | changes outcomes, and at a cost: with it fewer musters form and more people die |
| Expected answer | +3 [-9, 17] | -1 [-3, 2] | 0 [-1, 1] | +11 [6, 35] `*` | changes who forms musters, nothing else |
| Briefing by telling (against the pooled muster) | 0 [0, 7] | 0 [-5, 0] | 0 [0, 1] | 0 [0, 4] | no measurable effect: a briefing carries no stakes in the batch; fixtures show it matters when a pattern is missed |

**Held-out seeds 101, 102, 142 (run once, after the standard seeds were closed).** Shipped against `off`: floor 3 on
day 66, 68, 62 against 74, 48, 114; deaths 19, 20, 13 against 21, 18, 21; musters formed 32, 41, 45 against 40,
23, 51; every impression is held by some and by fewer than half (`let-me-down` 287, 244, 278; `stood-by-me` 281,
244, 427; `ill-spoken-of` 60, 11, 53; `borne-out` 16, 11, 21). Where the standard seeds' median moved by 16 days
sooner for the shipped pack, the held-out median moved by 8.

**Register at the close (§7).**

| # | Status | Proof |
|---|---|---|
| 1 | unmet on known failures, plus one new | `make -k ci` on `37ac57af`: determinism passes (five seeds); battle checks fail `morale-cascade` and `narration-reads-well`, and the tests fail `a2-battlelab` `every_fast_check_suite_passes_on_the_shipped_packs`, a2-worldlab `report::tests::karma_replayed_from_the_chronicle_ends_where_the_world_left_it` and `report::tests::a_link_names_its_floor_and_opens_its_entry_as_that_floor_knew_it` (all known or predating the campaign), and a2-worldlab bin `tests::allocation_measurement_preserves_hash_and_excludes_persistence` (new, untriaged: deallocations 2,094,309 against 2,094,306 with equal allocations and bytes); `make exercise` fails as at P0 ("day 100 decision cost was not measured") |
| 2 | met, with one exception | every mutation of §5.7 is a test over both views except "a guild backing pledged in private", which was not written |
| 3, 4 | met | P2 fixtures; `worldlab why --roles --effects --max-hops --max-nodes` |
| 5, 6 | met | P3 and P4 tests |
| 7 | met | each impression changes a chosen act in a fixture and does not with `impression-limit 0` |
| 8 | met on the held-out seeds; unmet on one standard seed | `borne-out` holds for 22, 0, 11 permille (seed 2: nobody) in the standard seeds and 16, 11, 21 on the held-out; its reason appears on 228, 32, 264 events |
| 9 | met | P5 tests; in the standard batch the proposals made to a target expected under 200 per mille fall from 368, 444, 285 (practical), 730, 1608, 955 (social), 1639, 2728, 580 (information) without the gate to about zero with it |
| 10 | met | `worldlab health` forecast rows, `forecast.<class>.<band>.proposals` and `.accepted` in the batch |
| 11 | met | `p4-off` and `w1-off` equal P3's off batch on every key but the `warn-a-friend` offer counters |
| 12 | met | the table above, with the P1 register |
| 13 | met | roster and briefing built by their triggers, absence with a cause not built; each has its paired variant |
| 14 | unmet on the baseline, as before | the encoded chronicle was over its gate before the campaign; `make exercise` fails before it measures (§15) |
| 15 | met | saved-run tests with every store populated |
| 16 | met | protocol round-trip fixtures; scripted external turn; `warn-a-friend` in `opportunities` |
| 17 | met | `docs/story-reading/deep-sim/` |
| 18 | pending the owner | |

**Reading rule (written 2026-10-12, before any final run was opened).** One seed (1), the shipped pack and the same
pack with `experiments/deep-sim/off.kdl`, 200 people, three floors, 180 days, saved with `worldlab world`. Items are
the ten `commitment-refused` events of highest notability whose reasons name an impression (`worldlab packet
--rule refusals-naming-impression --top 10`), ties by ascending event ID, each with its counterpart in the off run by
first person and day; and up to five `warn-a-friend` offers (`--rule warnings-told --top 5`). Lives by ID, fixed now
and not chosen after: 3, 50 and 120. The rule `refusals-naming-answer` is run too and reported as is, and the packets go
to three readers who know nothing of the campaign.

## 14. Handoff (written when the owner paused the campaign in P4)

**Where things stand.** Everything is on `main`, unpushed; the tree is clean. `deep-sim` still exists at the merge's
second parent and is not used. P0 to P3 are done and logged in §13. P4's code is in except its inspection, metrics
and switch overlay, and P4 has never been run in a batch. P5, P6 and P7 are not started.

**Register (§7) as of now.** 1 `met` at P3 (`make ci` with only P0's known failures), `not run` since P4 landed.
2 `met` for every mutation so far (thief, purse, incidents, impressions, a disbelieved telling, the teller
mid-episode); the presumed-entries, answers, private backing and boss-pattern mutations are `not run` (their
stores do not exist yet). 3, 4 `met` by fixture. 5, 6 `met` by test. 7 `met` by fixture. 8 `not run`. 9, 10
`not run` (P5). 11 `met` through P3 (`p3-off` equals the P2 reference outside timings and sizes), `not run` for
P4. 12 `met` (§13). 13 `not run` (two bridges owed). 14 `unmet` on the baseline itself: the encoded chronicle is
3,744 B per player-day against 2,048 and `make exercise` fails before measuring; the campaign has added about
0.7%. 15 `met` by test through impressions. 16 partly `met` (incidents, impressions, telling an incident and
`warn-a-friend` by scripted external turn; presumed and answers `not run`). 17, 18 `not run`.

**Next steps, in order.**

1. **Finish P4.**
   - `experiments/deep-sim/off.kdl` gains `impression-limit 0`; add `experiments/deep-sim/no-impressions.kdl`;
     extend the overlay assertion in `crates/cardinal/src/lib.rs` beside the `off.gossip_incidents` check.
   - `worldlab player` prints a person's impressions with their supporting incidents (model:
     `crates/worldlab/src/incident.rs`). Batch metrics beside the `incidents.*` block in
     `crates/analysis/src/metrics.rs`: per impression the permille of living people holding it and the count of
     events whose reasons name it. Document both in `docs/worldlab.md`.
   - Run the whole a2-cardinal suite, a2-analysis, a2-runtime and a2-worldlab tests.
   - Run the standard batch shipped and with `off.kdl` (commands in the P3 row), then apply rule 7 of §4. The
     worker expects `stood-by-me` to hold for most people because `kept-word` is the commonest first-hand act;
     if so, reauthor its count, not the simulation.
   - Owed docs: `docs/protocol.md` (that `warn-a-friend` arrives in `opportunities`), `docs/content-cardinal.md`.
2. **P5, other minds (§5.4).** Memory is the constraint: per-player state has about 25 KB left under the
   393,215 B stop after incidents (about 11 KB) and impressions (1.4 KB), and presumed entries sit on up to 64
   relationships, so `presumed-limit` must be small (four entries of about 16 B is 4 KB). Every switch is an
   uncalibrated `tuning` field (decision log). The seam for presumed knowledge in `warn-a-friend` is the comment
   in `build()` under `OfferKind::WarnFriend` in `crates/sim/src/storylet.rs`.
3. **P6, bridges.** Build two: *a briefing someone can miss* (trigger met on the battle-scenario clause only;
   it needs P5's presumed knowledge) and *the roster as a person sees it* (trigger met emphatically). Do not
   build *absence with a cause* (1 to 4% of no-shows against a 10% trigger).
4. **P7.** The §5.6 matrix on seeds 1, 2, 42 and once on the held-out seeds 101, 102, 142 (never yet run); the
   budgets; the reading packets; the full `make ci`; the final report.

**How the work was run until the pause.** One agent at a time on the checked-out branch; the integrator reviewed
its report, ran the batch and wrote §13. P3 and P4 each needed splitting: one agent runs out of room after about
six steps, so a lane is sized to about six steps and a larger slice is two lanes run in sequence. A phase-end batch
is about six minutes with the seeds side by side; a matrix of eight variants about forty; a warm `make ci` about
forty-five, of which the workspace tests are twenty-five.

### 14.1 The remaining plan as waves (owner, 2026-10-12: use standard orchestration and finish quickly)

Lanes follow §0.7. The slices are cut by the files they own, so that what shares files is one lane or two lanes in
sequence. Each lane's scratch is `.work/tmp/<lane>`; no lane deletes outside it.

| Wave | Lane | Items | Owns | Needs |
|---|---|---|---|---|
| 1 | `p4-finish` | the overlays, `worldlab player` impressions, the `impressions.*` batch metrics, the owed docs of step 1 | `experiments/deep-sim/`, `crates/worldlab/`, `crates/analysis/src/metrics.rs`, the overlay assertion in `crates/cardinal/src/lib.rs`, `docs/worldlab.md`, `docs/protocol.md`, `docs/content-cardinal.md` | nothing |
| 1 | `minds-state` | P5's stores: presumed entries with their four writers, answer counts by proposal class, both views and the protocol, size assertions and the `architecture.md` §11 row, the blindness mutations for both | `crates/model`, `crates/protocol`, the relationship code in `crates/sim`, the tuning fields, `docs/architecture.md` | nothing |
| 1 | `roster` | the roster bridge (a consideration input from what the view shows of a call's signers), its switch, fixture and counter; the repair of the belief-use pass that notes the `ascent-candidate` funnel twice, as its own `fix:` commit | the raid and sign-up considerations in `crates/agent` and `content/rules/world`, the funnel counters | nothing |
| 2 | `minds-use` | P5's uses: topic choice, selling and `warn-a-friend` skipping those presumed to hold a fact, the expected answer in `can_propose` and the ranking keys, the forecast field on `commitment-proposed`, the `worldlab health` rows | `crates/agent`'s social and route code, `crates/sim/src/storylet.rs`, `crates/analysis` health | `minds-state` merged |
| 2 | `briefing` | the briefing bridge: `Raid.prepared` removed, each fighter briefed from their own beliefs, the leader and raiders tell one another, its switch, fixture and mutation | `crates/sim/src/boss.rs`, the muster in `crates/sim/src/social.rs`, a new file in `crates/agent` for the leader's briefing | `minds-state` merged |
| 3 | `docs` | §9's docs, `STORY.md`, `ROADMAP.md`, `STRUCTURE.md` | `docs/` except the campaign document and `DECISIONS.md` | waves 1 and 2 merged |
| 3 | `packets` | the ten reading items and three ordinary lives (§6, P7 item 3), chosen by the rule written before the runs are opened, then three reader agents | `docs/story-reading/deep-sim/` | wave 2 merged and its batch |

The integrator's own work between waves: after `p4-finish` merges, the standard batch shipped and with `off.kdl`
and rule 7 of §4 (a `stood-by-me` count that holds for most people is reauthored by sending `p4-finish` back, not by
changing the simulation); after wave 2, the batch again and the three-seed read of each bridge against its switch;
at the close, §0.4 step 3, the budgets, the register and the final report. `minds-use` and `briefing` start as soon as
`minds-state` merges, not at the end of wave 1. A lane that finishes is briefed again at once if its workstream has
ready items.

**For the owner, beyond §11.**

- Three `fix:` commits repair defects that predate the campaign: `d54b9497` (sour memories), `313ed257` (the
  nerve band check), `a91c2fec` (calibration docs). `755b1329` and `45b114a8` repair defects the campaign
  introduced.
- Findings from P1 worth a decision: guild combat support and tavern gossip each made worlds clear sooner when
  removed; the quartermaster never issues anything; 84% of musters fail for too few signed while about 170
  eligible people stand unsigned; no native person ever lies, so every lie-driven path (the lie-to-harm chain,
  correction, withdrawal, `falsely-accused`) is proven by fixture and has never happened in a run.
- Contract changes that went past the plan's letter: `Tell` records its conversation before its tellings and is
  refused above eight false assertions; the campaign's switches are uncalibrated tuning fields; four
  `withhold-*` switches and `withhold-gossip` exist only for the links experiments; written incidents (guides,
  boards) were not built; a refusal's impression-backed causes share the three belief-learning slots.
- Only the owned `Observation` carries `opportunities`; a decision over the borrowed view never takes a storylet
  offer.

## 15. Final report (2026-10-12)

**Built and measured.**
- P0: three defects repaired (`d54b9497` sour memories signed, `313ed257` the nerve band check binds, `a91c2fec`
  calibration docs); the blindness helper.
- P1: the society's links measured. Combat orders and standards, tavern gossip and guild knowledge each made the
  world clear sooner when removed; the quartermaster never issued anything.
- P2: causal links L1 to L6 and a bounded `worldlab why`.
- P3: incidents held by everyone in every seed, told in talk, with `incident-learned`.
- P4: four impressions, held by some and by fewer than half of the living, naming events in reasons.
- P5: presumed knowledge and answer counts on the relationship, their uses in tellings, sales and warnings, and the
  expected answer with its forecast field and health rows.
- P6: the roster input and the briefing bridge; absence with a cause was not built (1.1 to 4.1% of no-shows against a
  10% trigger).
- P7: the matrix and the held-out seeds above; ten reading items, five warnings and three lives read by three
  readers (`docs/story-reading/deep-sim/`).

**Built and not measured to a conclusion.**
- The roster input has no outcome that exceeds the matrix's noise test in three seeds. On the wave-1 tree the
  shipped pack cleared floor 3 about 40 days sooner than the roster-off pack in two seeds and 6 days later in
  the third; on the final tree the median is 10 days later with it, interval [-16, 25]. Its sign moved between
  trees, so no direction is claimed.
- Every lie-driven path (lie, correction, withdrawal, `falsely-accused`, `wrong-belief-use`) is proven by fixture
  only: no native person lies and no such event occurred in any run.
- `borne-out` and `warn-a-friend` are rare (0 to 22 permille of the living; the warning is told a handful of
  times a run).
- A briefing carries no stakes in the batch.

**Not built.** Written incidents (guides and boards); absence with a cause; `AffairBelief` as an incident kind;
a text client that can tell an incident; belief-use capture beyond route and zone-danger beliefs. The expected
answer has no decay: a person refused enough in one class is not asked again in it (D118).

**Defects found and repaired on the way.**
- `fix:` commits: sour memories, the nerve band, a belief-use pass that tallied (`755b1329`), a told thing
  found wrong known to its teller (`45b114a8`).
- Two overflow sites in decision code, `keys()` in `materials.rs` and `gather()` in `wants.rs`, where an unknown
  route made `now + u32::MAX` panic (`d5cef9ef`): these would have crashed any run that reached them.
- A report defect: deaths in an outing's log were folded into "(n in the same minute)", naming one of several
  (`37ac57af`).
- A telling-pack gap (the roster reason) and three tests that pinned the earlier window or claimed the stores
  change nothing, all corrected where they were wrong.

**For the owner, beyond §11.**
- **Presumed knowledge costs musters and lives in this world, though floor 3 clears no later:** without it
  deaths fall by 7 [-11, -1] and 46 more musters form. Leaving out what a listener is presumed to hold also keeps raid calls from travelling. This is the
  capability's first honest finding; the simulation was not tuned to hide it (rule 7).
- **Impressions make fewer people sign up** (237 more sign-ups without them) yet floor 3 clears sooner with them.
- **Self-directed promises** exist in the pack for both runs: "Asuna promised Asuna a payment of 567 col". It
  predates this work and is not repaired.
- **The reading packets' pairing is too loose:** the counterpart by person and day is another offer in most
  items. A pairing by the same proposal with one switch off would serve; the tool's rules were corrected for the
  lives window and the selection by sign, not for the pairing.
- **Two a2-worldlab tests are red on `main` for reasons that predate the campaign:** `karma_replayed_from_the_chronicle_ends_where_the_world_left_it`
  (it ends at -300 or -502 where the test says -678: it is sensitive to world behaviour) and
  `a_link_names_its_floor_and_opens_its_entry_as_that_floor_knew_it` (its app.js text assertion names code the
  address change replaced).
- **Contract changes** are D114 to D121; formats `SAVE_FORMAT` 77, `PACK_FORMAT` 85, `PROTOCOL_VERSION` 43.
  Switches are uncalibrated `tuning` fields (D121).
- **The spec text** of §5.2 (written incidents), §5.3 and §9 describes some things that were dropped or built
  differently; the code and the decisions are the record.

## Appendix A. Where the brief and the code disagreed

| The brief assumed | The code |
|---|---|
| Causes are untyped and hand-written, and are lost when an act completes later | Typed by referent, checked against a schema per kind, carried by adoption, commitment and goal receipts (§2) |
| A context object should travel with the turn | `Turn` carries no reasons by design; the simulation derives them from the view |
| The eight-cause limit may truncate silently | The ninth cause panics |
| Subjective episodes must be invented | Deeds, witness policies, hidden theft, accusation, false witness, songs, guides and boards exist; what is missing is the particular act |
| A subjective matcher must be kept apart from `a2-story` as a new idea | `STORY.md` already names `earn` recognition and reserves room for it; the kernel as written indexes a whole chronicle and uses hash maps, so it is not reused |
| An organiser assigns roles and can leave someone unbriefed | No roles; the briefing is automatic at muster |
| Guilds vote on policy | Two motions only; policy is the leader's |
| Offers are bargained | An answer is a bool; targets are filtered, not scored against each other |
| An agent can keep its predictions | Decision code keeps nothing but `MindStatus`; a model is simulation state and a protocol change |
| `DecisionBeliefUse` is a general record of decision inputs | At most four route and danger beliefs, for three kinds of action, native only |
| Qualification at 1,000 people and human reader studies close the work | Qualification is deferred (D84, D85); an unattended run cannot hold a human study |

## Appendix B. References

- Viv: `https://viv.sifty.studio/introduction/`, `/reference/language/20-runtime-model/`, `/reference/language/15-queries/`,
  `/reference/language/16-sifting-patterns/`; J. Ryan, *Curating Simulated Storyworlds* (2018).
- D. Pynadath and S. Marsella, *PsychSim: Modeling Theory of Mind with Decision-Theoretic Agents*, IJCAI 2005.
- S. Johnson-Bey, M. Nelson and M. Mateas, *Neighborly: A Sandbox for Simulation-Based Emergent Narrative*, IEEE CoG
  2022; the Minerva repository's README, for why its author moved on from it.
- M. Kreminski, M. Dickinson and M. Mateas, *Winnow*, AIIDE 2021 (already cited by `STORY.md` for forward
  recognition, which this campaign does not build).
- M. Granovetter, *Threshold Models of Collective Behavior*, AJS 1978 (the roster bridge).
