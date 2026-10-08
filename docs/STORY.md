# Story: recognising what happened

Status: **S0 and S2 are built and their code gates pass; S3 has its first six
storylets. What is left is measurement and authoring, listed under "Open" below.**

## Where this stands

**Built.**

- Every chronicle kind has an authored schema and `World::record` checks each event
  against it. A ten-seed batch of full-length worlds ran with no event refused and no
  invariant error. The typed domains are one enum, `a2_content::ChronicleDomain`,
  shared by the schema compiler, the recorder, the template reader and the story pack.
- One reading of a chronicle template, `World::event_words`, serves the journal, the
  history and the report. A test tells every event of a real run through it and
  through every person's journal.
- One cause relation, `a2_analysis::history::Causes`, serves `why`, biographies and
  recognition. It is indexed once for a chronicle.
- `a2-story` is the recogniser. Names are resolved when a program is built; a filter is
  decided at the stage where everything it reads is bound; only the lookups a plan
  uses are indexed. Recognising a hundred-day world of two hundred people takes about
  0.2 s, against 15 to 30 s to simulate it.
- The story pack carries a storylet's words and weight. `told` gives the line a match
  puts in the life of a cast member, `history` the line it puts in a chapter of the
  world's history, and `required` says a full-length batch must show it. Nothing in
  `a2-analysis` or `worldlab` names a storylet.
- A storylet enters the pack with a `fixture` (§8): a chronicle written by hand, the
  events it must match at, and for each near miss the clause that must stop it. The
  story compiler runs every fixture, so a pack with a failing one does not build, and a
  storylet of the tree without one is refused.
- Gone from Rust: the six detectors, `observe`, the observe-predicate registry and its
  seven `Predicate` variants, `StoryletKind` and `anchor`, `World.stories` and the
  simulation's `StoryMatch`, the biography's own test for a refusal over a broken
  promise, the report's per-pattern paragraphs, and the emergence constants.
- `worldlab stories <RUN> --story <DIR> [--overlay <FILE>]` reads a finished run again
  with another story pack, which is the authoring loop of §8.

**Measured** on ten full-length worlds of 200 people (seeds 1 to 10, ending on days 97
to 129), matches that are not repeats:

| Storylet | Per world |
|---|---|
| `recurring-party` | 9 to 43, in all ten |
| `information-broker` | 2 to 11, in all ten |
| `specialist-smith` | 0 to 2, in nine |
| `death-caused-career-change` | 0 or 1, in one |
| `hidden-location-three-hops` | none |
| `broken-commitment-refusal` | 152 to 272, in all ten |

**Open.**

1. **`broken-commitment-refusal` was common for a reason in the simulation, now
   fixed, and wants a batch.** On ten worlds it matched 152 to 272 times each, in
   over half of all lives. The cause was inviters who left in the turn they invited
   and were recorded as breaking faith (D71). With that rule, a 40-day run of seed 2
   went from 59 matches in 64 lives to 12 in 18. Full-length worlds have not been run
   since, so the figures in the table above predate the fix.
2. **The behaviour gate of S0 was not run.** There is no batch from before the schema
   work to compare with, because the checkpoint this started from could not run a
   world. Compare against a batch of the last commit before it if the gate matters.
3. **Enrichment's corpus is partly authored.** Six storylets were written after their
   shapes were seen in seed 2 (`rules/story/enrichment.kdl`), and each was checked in
   that one world only; S3's three-worlds-in-ten floor is unmeasured. Tried and not
   found there, so not added: the empty chest sold (no `chest-unopened` fact was sold),
   the feast before the raid, befriending a rescuer, turning away a deserter, and a
   teacher of three. Eviction followed by being taken in matched in over half of all
   lives and was dropped. Not writable until the chronicle records more: the cook
   everyone waits for (`fine-meal` has no cook), the angler's secret (a catch does not
   say its water), the book nobody would sell (a refusal does not say what was asked
   for), drowning grief as nights of drinking (no event for a night out), and every
   epithet (no tracked fact about a person).
4. **The biography keeps three readings of cause in Rust**: a career or trait turn and
   what it followed, and a death or close call after acting on something untrue. They
   are the next to become storylets.
5. **Roles by name in the readers.** `a2-analysis` and `worldlab` still index
   `event.actors` in about 130 places. The frontier's eight storylets wait on the kinds
   that campaign builds.

**Where the limits are now.** The recogniser and the authoring loop are not what holds
the story system back. In order of how much each matters:

1. **The chronicle cannot say half the wanted corpus.** Four of enrichment's eight
   shapes and every epithet are unwritable (item 3 above). That is the ceiling, and
   raising it is work on what the simulation records, not on patterns.
2. **The evidence is thin.** No ten-seed batch of full-length worlds has run since D71.
   The six enrichment storylets were checked in one world. How many lives
   `broken-commitment-refusal` touches at full length is known only as a bound: 32 to
   46 matches a world on seeds 1 to 3 can involve at most 92 of 200 people.
3. **Party formation since D71 is unjudged.** `recurring-party` still shows in all of
   seeds 1 to 3, with about 3,000 invitations kept and 2,000 to 2,700 party hunts a
   world, but there are no full-length figures from before the rule to set them
   against.
4. **A storylet's line is poorer than the biography's own.** (Counted forms now exist:
   `told "x" "line" many="line with {count}, {first-day}, {last-day}, {others}"` tells several
   matches in one life as one line, and a storylet may cast fewer roles than it binds, so that
   only some of those it is about are told it. At sixty-three storylets, written for the
   intrigue, the guilds and the shape of a life, 109 of the 292 chronicle kinds are read.)
   Before them it had no counted form, so
   several matches in one life are several lines; every recognised line has the one
   theme, of which a life is told two at most; and a storylet cannot say how it stands
   against the hand-written lines beyond its weight. At thirty storylets this will
   show.
5. **Cause readings and positional roles remain in Rust** (items 4 and 5 above).
6. **D71 was found by accident.** A storylet was too common, and the reason was a flaw
   in a decision. Nothing looks for the next one. A world still records some 550 other
   broken promises (about 300 meetings, 120 exchanges, and raid sign-ups, commissions
   and outings), none of them examined, and the share of events with a recorded cause
   is reported for no kind, which "what can go wrong" in §10 asks for.

**Follow-up work**, most useful first:

- Run seeds 1 to 10 at full length. Report for each storylet the worlds it matches in
  and the lives it touches, which settles 2 and S3's floor and ceiling together. Have
  `worldlab batch` report lives touched for each storylet, so the ceiling is a metric
  and not a calculation by hand.
- Compare that batch with one built from the commit before D71 for parties formed,
  party hunts and first-clear day. If party formation has fallen too far, the
  alternative in D71 is for an inviter to wait for answers.
- Look at broken meetings and exchanges as the invitations were looked at: who breaks,
  what they did in the minute they promised, and whether the one recorded as breaking
  is the one who failed.
- Report, for each chronicle kind, the share of events with at least one recorded
  cause, and for deaths, refusals and career changes the share whose chain reaches a
  second link.
- Give a told line a counted form and a theme, when the biography shows the lack.
- Record what the unwritable shapes need, each with the campaign that builds it: a
  cook on a meal, the water on a catch, the thing asked for on a refusal, an event for
  a night out, and tracked facts about a person.
- Move the biography's three cause readings into storylets.

Not worth doing until something reads them: forward recognition (§11.1), the `earn`
kind (§6.4), and a syntax of its own.

**To do in this document.**

- Say what the notation owes to earlier story sifters (Sheldon, Felt, Winnow) and where
  it departs: backward binding, cause as a recorded relation with three distinct
  words, and tallies. Only §11.1 cites any of them.
- In §4.3, give the reason for "latest first, one match for each identity": two
  bindings that differ only in which events bound them read as one story.
- In §4.5, lead with when a constraint holds. A filter on a stage is true at that
  stage; a query over a finished run tests the end. The old `specialist-smith`, which
  read the final career, is the worked example.
- Decide whether a storylet should be able to say that a death of one of its people
  ends it, in place of an `unless` in each pattern. Count the storylets that would use
  it first.
- Move §7 and §7.1 to an appendix or cut them to their findings: they audit a recorder
  that has been replaced.
- Remeasure the table above on full-length worlds since D71, or mark it historical.
- Replace §6.5 with the short list of what the chronicle must record for each shape
  that cannot yet be written.
- Make §8 open with how a pattern is written now: the fixture, then
  `worldlab stories <RUN> --story <DIR> --overlay <FILE>` over saved runs.

The sections below are the design. Where a status column or a "remains" note in them
disagrees with this section, this section is current.

> **Scope change.** Observe storylets become authored patterns over typed events.
> When built, that supersedes the observe half of [STORYLETS.md](STORYLETS.md) (the
> detector table of §2, the observe lines of §3 and §4, the last paragraphs of §7),
> the part of D8 that keeps all content logic in named Rust functions, the part of
> D17 that makes observe storylets names of detectors, the third bullet of
> [content-cardinal.md](content-cardinal.md) §9, and "DSL v2" under *Depth
> and scale* in [ROADMAP.md](ROADMAP.md) as far as recognition goes. Offer storylets,
> methods, considerations and selectors are untouched: they stay named Rust functions.
> Nothing is superseded until a milestone lands.

It is a rewrite of a longer draft that proposed a new language for offers and
recognition together. A review kept the draft's semantics and cut its campaign to
about a third. What was cut, and what would bring each piece back, is §11.

## 1. Why now, and what is already here

Enrichment adds dozens of things a person can do, and its last milestone wants eight
story shapes and a set of epithets recognised in them. The frontier wants eight more,
and wants roles and guild histories that say who did what to whom. Historically a
new shape meant a branch in one Rust function. The prototype moves six shapes into
content. Event schemas now cover the world pack; production behavior and the larger
enrichment and frontier story corpus remain to be verified and authored.

| Exists today (and is built on) | Missing (and is this plan) |
|---|---|
| Every current world chronicle declaration has an authored schema; Cardinal rejects incomplete declarations, and `World::record` checks role counts, payload slots, and cause ordering. Fact and second-number slots are typed | Simulation batches must still establish that production writers satisfy every schema and the S0 behavior and size gates |
| `why`, biographies, and the story adapter use one cause walker over event and commitment references; action and goal decision references are recorded | A complete semantic cause audit and saved-run agreement check across all writers (§7) |
| Six legacy detectors remain in `a2_analysis::stories::detect`; six content patterns now run through `a2-story` | Removal of the old detectors and parity/near-miss fixtures for the full saved-run corpus |
| Worldlab stores derived typed matches in `story-log.bin`; the simulation never reads them | Recognition coverage for the planned enrichment and frontier patterns, plus rare-pattern weighting in biography presentation |
| Cardinal compiles schemas and patterns into a fingerprinted story pack; `explain` and `why-not` are available | Reconcile the corpus table below with the implementation and validate actual writer payloads in saved runs |

Three things about the present system that the plan depends on, each checked against
the code:

- **The old kind inventory is obsolete.** Before this schema pass, the world pack
  declared 182 chronicle kinds; twelve kinds with no production writer have since
  been removed and the content ID lock regenerated. Enrichment content includes
  `fine-meal`, `taste-of-home`,
  `first-drunk`, `drunk-promise`, `chest-opened`, `chest-empty`, `book-read`,
  `hidden-water-found`, `room-found`, `room-rested`, `grief`, `forage` and
  `forage-found`. The former 71-of-83 audit is historical. The schema sources now
  compile, but writer behavior and exact corpus payload mappings still need review.
- **Two observer paths remain.** The legacy `detect` and `observe` functions still
  exist for analysis callers. Worldlab saves authored pattern matches in
  `story-log.bin`; its stories command, run summary, rendered report and saved-run
  biographies use the story program. The generic `analysis::metrics::measure`,
  `report::explained`, and `BiographyIndex::new` compatibility paths still call the
  legacy detector. The legacy `observe` wrapper also keeps its anchor check and RNG
  representative selection for casts larger than four. The typed recognizer itself
  uses no randomness, and the simulation never reads either result.
- **`World.stories` is not the story log.** It holds one entry per offer storylet
  used, beside the `storylet-offer` event that says the same, and
  `World.storylet_cooldowns` holds offer cooldowns. Both are in the world hash.
  The cooldowns are read by the simulation and stay. `architecture.md` called
  `World.stories` observe matches; it is corrected with this document.

What it is for. In the historical runs measured in §7.1, the line "Refused Ren's
proposal, citing an earlier broken promise" appeared in about half of all lives and
was true of none of them in the sense a reader takes it. That measurement needs a
fresh run against the current pack. A biography cannot say any of these yet; they
are examples for the later content campaigns:

```
drank at the Tolbana tavern nine nights running after Kaede died · promised, drunk,
to join the raid, and went · held "Kobold Ironwork" for three weeks and turned away
everyone who asked · sold Lind the way to a chest that had been empty since day 9 ·
told Kibaou which way the Regina lunged, and was not believed
```

Each is a few stages over events the simulation already means to record.

## 2. The rules that keep it honest

1. **Patterns follow histories.** A pattern is written after a shape has been seen
   in saved runs, never before. The simulation is not tuned to make a pattern match:
   *simulate causes, not desired outcomes*. A pattern that matches in no world is a
   finding about the pattern, or about a missing cause, never a tuning target.
2. **Three causal words, never aliases.** `after` is chronology. `because` is a
   recorded causal ancestor. `directly-because` is a recorded direct reason. A
   pattern says which it means, and the compiler never weakens one into another.
3. **No present truth in place of past truth.** An event's payload is immutable and
   is all a pattern may read. There is no way to read a person's state "at" an
   event except through the events that changed it, and no way at all to read it as
   it is now (§4.5).
4. **Recognised from the last event.** A completed pattern is found by starting at
   the event that completes it and binding backwards. Following half-finished
   shapes forward is a different job with different costs, and is not built.
5. **Recognition is not ranking.** A match says a shape occurred. Whether it is
   worth a line, to whom, and when, is the reader's decision (significance, the
   biography's editor, one day a director). No pattern carries a pacing rule. The
   reader owes one thing in return: **a match is weighed by how rare its pattern
   is in its world.** A pattern true of most people is not a story about any one
   of them, however heavy its authored weight. Counting matches per pattern per
   world and discounting by it is work for enrichment's final telling pass, which
   is where biographies and the history are edited.
6. **Derived, deterministic, inert.** Matches are a pure function of the pack and
   the chronicle. They can be deleted and rebuilt. Nothing in the simulation can
   read them: the runtime is not among the simulation's dependencies.
7. **Bounded by construction.** Every variable is bound from a field of an event,
   from a lookup keyed by something already bound, or from a relation whose size the
   schema bounds. A pattern with no such plan does not compile. No run ever stops a
   match because it took too long.
8. **A statistic is not a story.** A question about the population ("five who
   stayed in town were more timid than the mean") is an analysis metric.
9. **Tools before patterns.** `explain` and `why-not` ship with the runtime. A
   pattern nobody can debug is not kept.

## 3. Three kinds of recognition, and the one this builds

| Kind | Reads | Its result is | In this campaign |
|---|---|---|---|
| **offer** | one person's view | an act that person could have made anyway | untouched |
| **observe** | the chronicle | a match in a log nothing in the world reads | **partial prototype** |
| **earn** | what one person has themselves lived | that person's own state, which their decisions and the rules read | named, not built |

**Offers stay where they are.** An offer storylet is part of cognition. Its
predicates and selectors share their helpers with methods, considerations and
selectors (`can_announce_raid`, `willing_to_party_view`, the deliberation inputs),
and whether authored logic should reach any of that is one decision, taken for all
of it together, later. When it is taken the rule is already known: an offer runs
with content and the deciding person's view and with nothing else, the compiler
checks that through every helper it calls, and the only thing it can produce is one
act that `apply` validates like any other. This document builds none of it.

**Earned recognition is the third thing, and it is real.** The largest users of
"recognised by rule" around this campaign are not inert. Enrichment's lifestyle
traits are earned by counted acts and change what a person enjoys. The frontier's
relationship roles are earned on an edge and are read by fights and decisions; its
own plan says they may therefore *not* be observe storylets and computes them "from
the holder's own edge by world code". Both have the shape of a keyed count over
events (§6.4). A third kind, `earn`, would be that count run inside the simulation:
fed only events its holder took part in, evaluated in the scheduler's order, its
result part of the hashed world. v1 does not run it and the compiler refuses the
kind. One structural choice keeps it possible: the pattern runtime is a crate of its
own, `a2-story`, that depends on `a2-base` alone. It is fed typed events and a
compiled program and knows neither the world nor the analysis crate, so the
simulation could host it one day without learning anything about story logs. How it
would be hosted is not designed here.

A fighting position (frontier §6.4) is not an event pattern at all. It is a
predicate over a build as it stands, and stays the content rule that plan gives it.

## 4. The model

### 4.1 Events have schemas

Every chronicle kind declares what its parts are (§5.1):

- **Roles** for its actors, in slot order: single roles, at most one optional role,
  and at most one group role last, with its largest size.
- **Fields** for what else it carries: the item, the commitment, a fact, and up to
  two numbers, each with a name and a type (a count, an amount of col, or an id in
  one of the pack's categories).

Every event also has its id, its time and its place.

The physical event keeps its shape and gains two slots, because the corpus needs
them and their absence is why payload hides in reasons today (§7): a **fact** and a
**second number**. Serialised, an unused slot is one byte.

`World::record` checks every event against its kind's schema, in every build
profile, and fails loudly: the wrong number of actors, a slot filled that the kind
does not declare, a declared one left empty. That is the whole of "typed": no
generated constructors, one check where events are born.

Schemas pay outside this campaign. Templates name roles (`{breaker}` for `{p0}`),
the biography and the report stop indexing `actors`, a journal can say who did what
to whom, and the three kinds the journal hides today by a list in Rust
(`wrong-belief-use`, `misinformation-harm`, `misinformation-attribution-unknown`)
are marked in content instead.

### 4.2 Cause is a recorded relation

An event has **direct causes**: the earlier events its reasons name, and, for a
reason that names a commitment, the earlier events that carry that commitment. An
edge to an event that is not strictly earlier in chronicle order (time, then id) is
not a cause. Nothing else is: not a belief, not a consideration, not a memory slot.

- `directly-because "x"`: stage x's event is a direct cause of this one.
- `because "x"`: there is a chain of direct causes from this event to x's, of at
  most eight links. The limit is part of the meaning and is why the walk is bounded.
- `after "x"`: this event is later than x's. Stages are listed in the order they
  happened, so every stage is already after those above it; the word exists to
  carry a minimum gap (`after "x" days=5`). `within "x" days=7` is the maximum.

This one relation serves patterns, `worldlab why` and biographies. What it holds
today, kind by kind, is §7.

### 4.3 A pattern is stages, matched from the last one

A pattern lists **stages** in the order they happened. A stage names one or more
event kinds, binds roles and fields to variables, and filters. A variable that
appears in two stages must have the same value in both: that is the join.

The last stage is the **trigger**. For each event of the trigger's kinds, in
chronicle order, the runtime binds the trigger and then every other stage, each
through one of two access paths chosen when the pack is compiled:

- **causes**, when a later stage says `because` or `directly-because` it: the
  candidates are the direct causes, or the ancestors, of that later event;
- **a keyed lookup**, when one of its roles or fields is bound to a variable that
  already has a value: the candidates are the events of its kinds with that value
  in that place, from an index.

A stage with neither is refused at compile time, naming the stage and the variables
it leaves unbound (rule 7). A stage with no kind matches any event and is reached
only as a cause, or by its own id. The key of a lookup may be a person, an item, a
commitment, a place, a fact's argument: anything but a number.

**Which earlier event binds.** An **instance** is a trigger event together with the
values that identify it: the cast, or under a tally the key and the counted
variable. Candidates are tried latest first, so each instance is built from the most
recent events that give it. One refusal by one person of another is one match
however many broken promises lie behind it; a buyer cheated by two sellers is two.

**A group role** binds one variable to any one member, or several variables to
distinct members in ascending id order. On the trigger each choice of members is
its own instance, so one hunt by four people is four trios. The compiler refuses a
group binding with more than 64 choices at the role's largest size.

**A negative stage** (`unless`) names two stages and matches when no event fits it
between theirs. Every variable it uses must be bound by a positive stage, and one
of its bindings is the key its candidates are looked up by.

### 4.4 A tally counts instances

A pattern may end by counting the instances its stages produce:

- `per` names the key: the variables one count is kept for;
- the measure is the number of instances, or the number of `distinct` values of one
  variable;
- `at-least` is the threshold; `span-days` optionally requires the counted
  instances to lie within that many days of each other.

A tally **latches**. The match is the instance that first brings a key to the
threshold, and that key never matches again. Its evidence is the trigger events
that carried it there: the first to contribute each distinct value, or the first
`at-least` instances. Under a span it is each value's latest contribution that is
counted and cited.

### 4.5 State is read through the events that changed it

A pattern cannot ask what someone's career, home or company was at the time of an
event, or is now. It can ask for the event that made it so and that nothing unmade
it since:

```kdl
stage "trade" { kind "career-change"; bind "who" "p"; where "eq(career, career:smith)" }
stage "offer" { kind "group-joined"; bind "member" "p" }
unless "retrained" { kind "career-change"; bind "who" "p"; between "trade" "offer" }
```

This is the whole of the rule against substituting present truth: there is no
present truth to substitute, and no historical read the chronicle does not carry.
State that no event records cannot be asked about, and the fix is an event. `now`
and `at` are reserved words so that neither can come to mean something quietly.

### 4.6 A match

A match is a storylet, its **cast** (the values of the variables the storylet
lists, in that order), the event that completed it, and its **evidence** (the
stage events in order, or a tally's as above).

- **Identity** is storylet and cast. A cast taken from a group role is already in
  ascending order, so three people are one cast however they stood.
- **Order.** Matches are numbered by completing event (time, then id), then
  storylet, then cast. A rebuild gives the same numbers.
- **Repeats.** A storylet's `cooldown-minutes` marks a match as a repeat when a
  match of the same identity that was not itself a repeat completed less than that
  long before. Repeats are kept and marked. Counts, gates and tools read every
  match; a reader telling a story reads those that are not repeats. This is the one
  concession to pacing, and it deletes nothing.
- **No randomness.** Recognition draws none.

## 5. The notation

Each world chronicle declares its schema alongside its display template in
`content/rules/world/chronicle.kdl`. Cardinal compiles that schema into the world
pack so `World::record` can validate the event without loading the story runtime.
Observer patterns alone live in `content/rules/story/` and compile into the
independent **story pack** against the world's chronicle kinds and ids. A schema
change changes the world fingerprint because it changes the event contract; a
pattern change leaves that fingerprint alone, so the same saved run can be
re-recognised with an edited pattern (§8). The simulation never loads the pattern
program (rule 6).

A kind's template may carry two forms beyond its `{role}` and `{field}` tokens, for
words that depend on a number field (the event's first number is also `value`):

- `{?field, words}`: `, words` is told only when the field is not zero. A sentence need
  not say that nothing happened: `discovered {moment}{?eased, easing {#eased point|points} of strain}.`
- `{#field one|many}`: the number and the noun that agrees with it, "1 fight", "2 fights".

An "a" or "an" before a filled-in noun is settled when the sentence is told, from the
noun's sound, so a template writes `a {trap}` and reads "an alarm wire".

### 5.1 A schema, on its chronicle kind

```kdl
chronicle "commitment-broken" {
    significance 900
    template "{p0} broke faith at {loc}: {reasons}."
    actor "breaker"
    actors "wronged" max=49
    commitment "promise"
    caused
}

chronicle "upgrade" {
    significance 400
    template "{p0} tempered {p1}'s weapon to +{value}."
    actor "smith"
    actor "customer" optional=#true
    item "piece"
    value "plus" type="number"
    caused
}

chronicle "fact-learned" {
    actor "learner"
    actor "teller" optional=#true
    fact "what"
    value "value" type="number"
    second "hops" type="number"
}
```

Roles and fields are schema children of the world's `chronicle` declaration. They
are part of the world pack and are checked by `World::record`; Cardinal also copies
them into the story program so patterns bind the same names and types. `decided-by`
marks the role whose current decision event is a cause.

| Field | Meaning |
|---|---|
| `actor "<role>"` | the next actor slot holds one person. `optional=#true` on the last one only |
| `actors "<role>" max=N` | every remaining slot, as a set of at most N people. At most one, last |
| `item "<name>"`, `commitment "<name>"` | the slot is used. `optional=#true` if not always. An item gives two fields: `<name>` and `<name>-kind`, the kind it was made as |
| `fact "<name>"` | the fact slot is used. It gives three fields: `<name>-kind`, `<name>-first`, `<name>-second` |
| `value "<name>" type="…"`, `second "<name>" type="…"` | what each number is: `number`, or a category of the pack (`career`, `monster`, `goal`, `condition`…) |
| `decided-by "<role>"` | the event is that person's act, and cites the decision they were acting on (§7) |
| `caused` | whoever records it must give its causes |
| neither | the event has no cause on record |

Every event also has the fields `event` (itself), `time` (minutes) and `place`.

A fact's two arguments are typed by its fact kind, which an event schema cannot
know. They are read as `arg` values: a filter may compare one with a variable of
any id type or pass it to a content table. It is the one loose place in the types.
Fact arguments of `FactType::Trap` and `FactType::Room` map to the `trap` and
`hidden-room` story domains.

### 5.2 A storylet

```kdl
storylet "broken-commitment-refusal" {
    kind "observe"
    stage "asked" {
        kind "commitment-proposed" "raid-announced"
        bind "promise" "c"
    }
    stage "broken" {
        kind "commitment-broken"
        bind "breaker" "b"
        bind "wronged" "a"
        bind "promise" "c"
    }
    stage "refusal" {
        kind "commitment-refused"
        bind "refuser" "a"
        bind "proposer" "b"
        directly-because "broken"
    }
    unless "mutual" {
        kind "commitment-broken"
        bind "breaker" "a"
        bind "promise" "c"
        between "asked" "refusal"
    }
    unless "earlier" {
        kind "commitment-refused"
        bind "refuser" "a"
        bind "proposer" "b"
        between "broken" "refusal"
    }
    cast "a" "b"
    weight 800
    told "a" "Refused {b}'s proposal, citing an earlier broken promise."
}
```

It reads: a promise was asked for; b broke it and a, a party to it, did not; a later
turned b away, citing that break, for the first time since it.

| Part | Meaning |
|---|---|
| `stage "<name>" { … }` | a positive stage; stages are in the order they happened and the last is the trigger |
| `unless "<name>" { … between "<a>" "<b>" }` | a negative stage between two positive ones |
| in a stage: `kind` | one or more chronicle kinds; every role and field the stage uses must exist in each with one type |
| `bind "<role or field>" "<var>"…` | the variable takes that value, or must equal it if already bound. Several variables only on a group role. Binding a fact binds `<var>-kind`, `<var>-first` and `<var>-second` |
| `where "<expression>"` | a filter (§5.3); repeated lines all hold |
| `because`, `directly-because`, `after`, `within` | links to an earlier stage (§4.2); the last two take `days=` or `minutes=` |
| `per`, `distinct`, `at-least`, `span-days` | the tally (§4.4) |
| `cast "<var>"…` | the match's cast, in presentation order (`{p0}`, `{p1}`…); several `cast` lines add up. `as="person"` on a line with one variable says what an `arg` variable is. Under a tally the cast is drawn from the key |
| `weight`, `cooldown-minutes` | the salience weight and repeat window |
| `told "<var>"… "<line>"` | the line a match puts in the life of whoever holds one of the named cast variables. Tokens: `{var}` for any variable the match holds, `{others}` for the rest of the cast's people (such a line is told once of each person, of everyone they shared the storylet with), `{first-day}`, `{last-day}`, and `{stage.day}` for a staged match |
| `history "<chapter>" "<line>"` | the line it puts in a chapter of the world's history: `company`, `work`, `consequences` or `reach`. Said of the storylet's match that rests on the most significant events |
| `required` | a full-length batch must show the storylet in fourteen worlds of twenty |

`anchor` and `require` are gone from observe storylets: the trigger is the last
stage and there is no detector to name.

**New nesting.** The world compiler allows a nested block in exactly two places
today (`role { require }` in a storylet, and `teach`). This design adds two, of the
same depth: `stage` and `unless` in a storylet. It adds properties on new child
nodes only (`optional`, `max`, `type`, `days`, `minutes`, `as`). Everything else is
flat fields, so overlays patch a stage by its name as they patch a `step` by its
first argument.

### 5.3 Expressions

A filter is a string in the function-call form the battle doctrines use, read by
the same parser: `ge(plus, 1)`, `and(ne(b, s), hidden(what-first))`.

| Form | Is |
|---|---|
| `12`, `-3` | an integer |
| `career:smith`, `fact:location-exists` | an id, by category and name |
| `s` | a variable |
| `plus` | a field of this stage's event; a name that is both a field and a variable means the field |
| `broken.time` | a field of another stage's event |
| `eq ne lt le ge gt` | comparison; ordering is for numbers only |
| `and or not` | as they read |
| `hidden(x)`, `town-of(x)` | a content table: a set or a map over ids, fixed when the pack is compiled |

There is no arithmetic. A filter that reads a field its event does not have fails.
A constant can name only content with a plain name; things named with spaces
(items, places) are reached through tables such as `hidden`, which also keeps a
pattern from naming one sword or one person.

### 5.4 The existing detectors, written

`broken-commitment-refusal` is §5.2. The other five:

```kdl
storylet "specialist-smith" {
    kind "observe"
    stage "work" {
        kind "upgrade"
        bind "smith" "s"
        bind "customer" "c"
        where "ge(plus, 1)"
    }
    per "s"
    distinct "c"
    at-least 5
    cast "s"
    weight 800
}

storylet "information-broker" {
    kind "observe"
    stage "sale" {
        kind "fact-sold" "guide-sold"
        bind "seller" "s"
        bind "buyer" "b"
        where "ne(b, s)"
    }
    per "s"
    distinct "b"
    at-least 5
    cast "s"
    weight 800
}

storylet "recurring-party" {
    kind "observe"
    stage "hunt" { kind "party-hunt"; bind "members" "x" "y" "z" }
    per "x" "y" "z"
    at-least 5
    cast "x" "y" "z"
    weight 800
}

storylet "death-caused-career-change" {
    kind "observe"
    stage "loss" { kind "death" }
    stage "change" { kind "career-change"; bind "who" "p"; because "loss" }
    cast "p"
    weight 800
    cooldown-minutes 1440
}

storylet "hidden-location-three-hops" {
    kind "observe"
    stage "learned" {
        kind "fact-learned"
        bind "learner" "p"
        where "eq(what-kind, fact:location-exists)"
        where "hidden(what-first)"
        where "ge(value, 1)"
        where "ge(hops, 3)"
    }
    cast "p"
    weight 800
    cooldown-minutes 1440
}
```

What changes in their meaning, all of it intended:

- **Tallies complete when the threshold is crossed.** Today the three counts are
  taken once, at the end of the run, and cite every supporting event. A smith is
  now recognised on the day of the fifth customer, with five events of evidence.
  Who is recognised does not change for `information-broker` and `recurring-party`.
- **`specialist-smith` latches, and loses its test of the present.** Today it
  requires the person's career to be Smith when the run ends. That is a read of
  final state. It is dropped: five different customers served is the recognition.
  A smith who retrained afterwards is still recognised, which today's detector
  misses; so is someone with a smith's custom who never took the career. (The
  stricter reading, "five customers served while a Smith", is the three lines of
  §4.5 added to this pattern; decision 2.)
- **`broken-commitment-refusal` is rare and true.** Today it matches every refusal
  by anyone who remembers a break by the proposer: 153 to 307 times a world, in
  half of all lives. Three clauses change that, each for a reason §7.1 gives: the
  break is a direct reason of the refusal (`directly-because`; the chain was never
  needed); the refuser did not break the same promise (`mutual`: all but a handful
  of breaks are lapses both sides share); and it is the first refusal since that
  break (`earlier`). On the same worlds it matches 0 to 7 times. The wronged party
  is any other party to the promise who kept faith; today it is the break's second
  actor, which is the lowest-numbered other party, or the commitment's proposer or
  recipient, which for a raid sign-up left out most of the people a no-show wronged.
- **`hidden-location-three-hops` reads the event.** The typed event stores the
  propagation count and fact directly (§6.5); its observer does not join the
  propagation ledger.
- **`upgrade-success` is not read.** The detector accepts it beside `upgrade`; the
  simulation has never recorded one.
- **A cause recorded earlier in the same minute is a cause.** The detectors want
  it strictly earlier by the clock; chronicle order is time, then id. And where
  several deaths stand behind one career change the pattern cites the latest; the
  detector cites whichever its walk meets first.

Measured on ten worlds (seeds 1 to 10, to their end): `recurring-party` gives the
detector's trios in every world (746). The refusal written to mean what the
detector means gives its 1,931 refusals and 12 more (7 for a wronged party the
detector does not count, 5 for a break in the same minute); as §5.2 writes it, 23,
in 7 of the 10 worlds. The other four complete in no shipped world, by detector or
pattern, and are compared on a chronicle written by hand.

`low-risk-town-stayers` is not a pattern (rule 8). It becomes a metric in
`a2-analysis::metrics`, computed as now, and stays a required emergence check. Its
storylet entry and template are deleted.

`broken-commitment-refusal` is a required emergence check too: acceptance wants it
in fourteen worlds of twenty. It passed on an artefact. Written truly it is absent
from some worlds, so it moves to the diagnostic checks (decision 3); a required
check that a pattern must be tuned to meet is rule 1 broken.

## 6. The wanted corpus

The language is cut to what these patterns use, and to nothing else. Kinds and
fields that do not exist are written as if they did and collected in §6.5.

### 6.1 Enrichment's eight

```kdl
// Drowning grief: someone grieving a death spends night after night drinking.
storylet "drowning-grief" {
    kind "observe"
    stage "loss" { kind "death"; bind "who" "v" }
    stage "grief" {
        kind "condition-taken"
        bind "who" "p"
        where "eq(condition, condition:grieving)"
        directly-because "loss"
    }
    stage "night" {
        kind "relaxed"
        bind "who" "p"
        where "eq(pastime, pastime:evening-drinking)"
        within "grief" days=10
    }
    per "p" "v"
    at-least 5
    cast "p" "v"
}

// The cook everyone waits for: twelve different people fed well by one cook.
storylet "the-cook-everyone-waits-for" {
    kind "observe"
    stage "meal" {
        kind "fed"
        bind "cook" "k"
        bind "diners" "d"
        where "ge(grade, 3)"
    }
    per "k"
    distinct "d"
    at-least 12
    cast "k"
}

// The angler's secret: found a hidden water, fished it again and again, told nobody.
storylet "the-anglers-secret" {
    kind "observe"
    stage "found" {
        kind "fact-learned"
        bind "learner" "p"
        bind "what" "f"
        where "eq(f-kind, fact:location-exists)"
        where "hidden(f-first)"
        where "eq(hops, 0)"
    }
    stage "cast" { kind "fished"; bind "angler" "p"; bind "place" "f-first" }
    unless "told" { kind "fact-learned"; bind "teller" "p"; bind "what" "f"; between "found" "cast" }
    per "p" "f-first"
    at-least 6
    cast "p"
}

// The feast before the raid: six who ate at one table went through the boss door within a day.
storylet "the-feast-before-the-raid" {
    kind "observe"
    stage "feast" { kind "fed"; bind "diners" "d"; bind "event" "table" }
    stage "attempt" {
        kind "boss-attempt"
        bind "raiders" "d"
        bind "event" "door"
        within "feast" days=1
    }
    per "table" "door"
    distinct "d"
    at-least 6
    cast "table" "door"
}

// The drunk promise kept: agreed to it drunk, and did it.
storylet "the-drunk-promise-kept" {
    kind "observe"
    stage "agreed" {
        kind "drunk-promise"
        bind "promiser" "p"
        bind "promise" "c"
    }
    stage "kept" { kind "commitment-kept"; bind "keeper" "p"; bind "promise" "c" }
    cast "p"
}

// The book nobody would sell: three different people asked for it and were turned away.
storylet "the-book-nobody-would-sell" {
    kind "observe"
    stage "came" { kind "item-transferred"; bind "to" "h"; bind "item" "b"; where "book(item-kind)" }
    stage "refusal" {
        kind "commitment-refused"
        bind "refuser" "h"
        bind "proposer" "q"
        bind "asked" "b"
    }
    unless "parted" { kind "item-transferred"; bind "from" "h"; bind "item" "b"; between "came" "refusal" }
    per "h" "b"
    distinct "q"
    at-least 3
    cast "h" "b"
}

// The empty chest: sold the way to a chest that someone else had already opened.
storylet "the-empty-chest" {
    kind "observe"
    stage "opened" { kind "chest-opened"; bind "opener" "o"; bind "chest" "c" }
    stage "sold" {
        kind "fact-sold"
        bind "seller" "s"
        bind "buyer" "b"
        where "eq(what-kind, fact:chest-unopened)"
        where "eq(what-first, c)"
    }
    stage "empty" { kind "chest-empty"; bind "finder" "b"; bind "chest" "c" }
    cast "b" "s" "o"
}

// The room that fell vacant: a tenant died, and someone took the room within two weeks.
storylet "the-room-that-fell-vacant" {
    kind "observe"
    stage "loss" { kind "death"; bind "who" "v" }
    stage "vacant" {
        kind "tenancy-lapsed"
        bind "tenant" "v"
        bind "dwelling" "r"
        directly-because "loss"
    }
    stage "taken" { kind "tenancy-began"; bind "tenant" "w"; bind "dwelling" "r"; within "vacant" days=14 }
    cast "w" "v" "r"
}
```

### 6.2 Epithets

An epithet is what enough people have come to believe about someone. It is a tally
over `fact-learned`, one storylet per epithet, on a tracked fact kind whose first
argument is the person:

```kdl
storylet "epithet-the-cook" {
    kind "observe"
    stage "heard" {
        kind "fact-learned"
        bind "learner" "l"
        bind "what" "f"
        where "eq(f-kind, fact:cooks-well)"
        where "ge(value, 4)"
        where "ne(l, f-first)"
    }
    per "f-first"
    distinct "l"
    at-least 12
    cast "f-first" as="person"
}
```

The others enrichment names (landed the Old King, never broke a promise, took the
last blow) are the same pattern on another fact kind. An epithet counts people who
*came to hold* the belief, not those who hold it today, and it can be wrong because
the belief can. "Never broke a promise" is a belief people hold; whether it is true
is not the epithet's business.

### 6.3 The frontier's eight

```kdl
// The schism: three members left one company within a week, each citing the same event.
storylet "the-schism" {
    kind "observe"
    stage "grievance" { bind "event" "why" }
    stage "leaving" {
        kind "group-left"
        bind "member" "m"
        bind "group" "g"
        directly-because "grievance"
    }
    per "g" "why"
    distinct "m"
    at-least 3
    span-days 7
    cast "g" "why"
}

// The poached smith: a working smith left one company and joined another within a day.
storylet "the-poached-smith" {
    kind "observe"
    stage "trade" { kind "career-change"; bind "who" "p"; where "eq(career, career:smith)" }
    stage "leaving" { kind "group-left"; bind "member" "p"; bind "group" "g" }
    stage "joining" {
        kind "group-joined"
        bind "member" "p"
        bind "group" "h"
        where "ne(h, g)"
        within "leaving" days=1
    }
    unless "retrained" { kind "career-change"; bind "who" "p"; between "trade" "leaving" }
    cast "p" "g" "h"
}

// The scout nobody believed: told an organiser the truth, and the organiser taught otherwise.
storylet "the-scout-nobody-believed" {
    kind "observe"
    stage "report" { kind "fact-learned"; bind "learner" "o"; bind "teller" "s"; bind "what" "f"; bind "value" "x" }
    stage "wrong" {
        kind "misinformed"
        bind "teller" "o"
        bind "what" "f"
        bind "actual" "x"
        where "eq(f-kind, fact:boss-pattern)"
    }
    cast "s" "o"
}

// The briefing that killed: someone died of a belief the briefing gave them.
storylet "the-briefing-that-killed" {
    kind "observe"
    stage "briefing" { kind "briefed"; bind "organiser" "o" }
    stage "told" { kind "fact-learned"; bind "teller" "o"; bind "what" "f"; directly-because "briefing" }
    stage "misled" { kind "wrong-belief-use"; bind "what" "f" }
    stage "death" { kind "death"; bind "who" "v"; because "misled"; within "briefing" days=2 }
    cast "o" "v"
}

// The partner who would not come alone: turned a company down because of a partner.
storylet "the-partner-who-would-not-come-alone" {
    kind "observe"
    stage "bond" { kind "role-taken"; bind "holder" "p"; bind "toward" "q"; where "eq(role, role:partner)" }
    stage "refusal" {
        kind "commitment-refused"
        bind "refuser" "p"
        bind "proposer" "l"
        where "eq(proposal, proposal:membership)"
        directly-because "bond"
    }
    cast "p" "q" "l"
}

// The town the front left: ten people gave up an address in one town within three weeks of a gate opening.
storylet "the-town-the-front-left" {
    kind "observe"
    stage "gate" { kind "gate-opened"; bind "from" "town"; bind "event" "opening" }
    stage "moving" { kind "moved-out"; bind "tenant" "p"; bind "place" "town"; within "gate" days=21 }
    per "town" "opening"
    distinct "p"
    at-least 10
    cast "town" "opening"
}

// The stale price: acted on a price learned five days before and no longer true.
storylet "the-stale-price" {
    kind "observe"
    stage "learned" { kind "fact-learned"; bind "learner" "p"; bind "what" "f"; where "eq(f-kind, fact:stock-price)" }
    stage "used" { kind "wrong-belief-use"; bind "who" "p"; bind "what" "f"; after "learned" days=5 }
    unless "refreshed" { kind "fact-learned"; bind "learner" "p"; bind "what" "f"; between "learned" "used" }
    cast "p"
}

// The charter that was bought: founded a guild on a charter someone else earned.
storylet "the-charter-that-was-bought" {
    kind "observe"
    stage "earned" { kind "quest-completed"; bind "who" "x"; bind "reward" "c"; where "charter(reward-kind)" }
    stage "founded" { kind "guild-chartered"; bind "founder" "p"; bind "charter" "c"; where "ne(p, x)" }
    cast "p" "x"
}
```

These are authored as the frontier builds what they recognise (S3), and are here to
size the language. `the-briefing-that-killed` is the one pattern in the corpus that
needs `because` to cross more than one link.

### 6.4 Earned: lifestyle traits and roles (not run in v1)

The same notation covers what enrichment and the frontier earn, with four additions
that v1 does not build (§11): a `sum` measure, `level` thresholds in place of one
`at-least`, `lapses-days`, and the size of a group in a filter.

```kdl
// Not accepted by the v1 compiler.
storylet "angler" {
    kind "earn"
    stage "hour" { kind "fished"; bind "angler" "p" }
    per "p"
    sum "minutes"
    level 1200 2400 4800 9600 19200
    lapses-days 30
    grants trait="angler"
}

storylet "partner" {
    kind "earn"
    stage "won" { kind "fight-won"; bind "winners" "p" "q"; where "le(size(winners), 3)" }
    per "p" "q"
    span-days 14
    level 20 60 150
    lapses-days 21
    grants role="partner"
}
```

| Earned | Counted event | Measure and first threshold |
|---|---|---|
| Angler, Sparring hand, Dice regular, Reader, Gardener | `fished`, `relaxed` with that pastime | minutes summed: 1200, 1200, 900, 1200, 1200 |
| Tavern regular, Bath regular, Field napper, Homebody | `relaxed` with that pastime (Homebody keyed by address too) | count: 10, 8, 10, 14 |
| Table companion, Home cook, Restaurant regular | `fed` as a diner by choice; `fed` as the cook in a home kitchen; `relaxed` at a meal out | count: 20, 20, 12 |
| Market regular | `relaxed` browsing on a market day | distinct days: 8 |
| Walker | `travel-arrived` under no errand | kilometres summed: 50 |
| apprentice / mentor | `lesson` between the two | count: 3 |
| partner | `fight-won` beside them, group of three or fewer | count in 14 days: 20, 60, 150 |
| rival | lost to them something a goal named | count: 2 |
| debtor / creditor | a `Pay` obligation between them broken past its first window | count: 1 |
| saved by | `saved` | count: 1 |
| bereaved of | `death` of someone toward whom a role was held | count: 1 |

Two things differ from an observe pattern and are why hosting is a design of its
own: an earned pattern may read only events its holder took part in, and "fond of
them" in the partner role is a read of the holder's present edge, which no observe
pattern may make.

### 6.5 What the corpus asks of the chronicle

Requirements on S0 and on the campaigns that add the kinds. This audit table still
contains pre-migration payload assumptions: it was written against a 182-kind pack,
before twelve unwritten declarations were removed and schemas were added. The
remaining rows are corpus questions to reconcile, not a current inventory of missing
schemas. Re-audit writer payloads and cause semantics before using this table to
judge S0 or S1.

| Kind | Exists | The corpus needs |
|---|---|---|
| `fact-learned` | yes: learner, learned value, fact and hops; teller is not yet written | record the fact and hops in typed slots; add a teller role only when the writer has one |
| `fact-sold` | yes: seller, buyer, fact and price | expose the fact in its typed slot |
| `misinformed` | yes: learner, teller and old confidence; the fact is not a field | put the fact and actual value in typed fields |
| `wrong-belief-use` | yes: actor and actual value; the fact and believed value ride in reasons | put the fact in its slot and believed value in the second number |
| `commitment-refused`, `commitment-proposed` | yes: participants and commitment; proposal kind and requested item are not explicit fields | name the proposal kind and requested item where the corpus needs them |
| `commitment-accepted` | no generic event. `drunk-promise` records the accepted promise only when its promiser is drunk | use `drunk-promise` for that story; add a separate event only if a pattern needs every accepted promise |
| `item-transferred` | yes: new owner followed by previous owner for player-to-player transfers; otherwise the last recorded player owner | expose old and new owners as optional named roles |
| `party-formed` | yes: the roster, sorted by player ID | preserve the roster as a group and record the joiner explicitly |
| `hunt`, `party-hunt` | yes: these are the episode kinds; fight outcomes have their own kinds | use the event kinds and fields that actually record the desired hunt outcome |
| `death` | yes: its number is either a monster or a boss ID, without saying which | split the cause into typed fields or distinct event kinds before a pattern reads it |
| `trait-drift` | yes: the change; the trait is still carried in a reason | put trait and change in typed fields |
| `quest-completed` | yes: actor, quest and reward item are already recorded | name the quest and reward fields in the schema |
| `fine-meal`, `taste-of-home`, `first-drunk`, `drunk-promise`, `grief`, `hidden-water-found`, `book-read`, `room-found`, `room-rested`, `forage`, `forage-found` | each is declared and emitted by a production writer; their roles and payloads are not yet fully described here | assign named roles and typed fields, then check which authored patterns they support |
| `chest-opened`, `chest-empty` | both are emitted; the chest ID is in `value`, and `chest-opened` may carry the found item | type the chest ID and found item for the patterns in §6.1 |
| `condition-taken`, `relaxed`, `fed`, `fished`, `chest-found-empty`, `tenancy-began`, `moved-out`, `tenancy-lapsed` | not declared under these names | map the desired shapes to existing kinds or add the missing event kinds; current home events include `home-taken`, `household-formed`, `household-split` and `evicted` |
| `chest-unopened`, `stock-price` | both fact kinds exist; `chest-unopened` is tracked, while `stock-price` is not | check which fact-learned and wrong-belief-use events each pattern can observe |
| `group-left`, `group-joined`, `briefed`, `role-taken`, `gate-opened`, `guild-chartered` | not declared under these names | map the §6.3 frontier stories to current kinds or add the needed kinds; preserve a town key if `gate-opened` remains |
| content tables `hidden`, `book`, `charter` | `hidden` and `book` compile into the story program; `charter` does not | provide a charter table only if the built corpus needs one |
| `level-milestone`, `commitment-excused`, `upgrade-success`, `upgrade-failure`, `trade`, `lie-detected`, `raid-no-show`, `last-attack-bonus`, `missed-clear`, `inheritance`, `relationship-band`, `boss-clear` | these twelve declarations had no production writer and are now removed | add a kind only with an authored schema and production writer |

### 6.6 The language, as cut

| Construct | First needed by |
|---|---|
| stages in order, role and field binding, equality across stages | the six |
| a stage of several kinds | information-broker, broken-commitment-refusal |
| a group role bound to one member or to several distinct ones | broken-commitment-refusal, recurring-party |
| `where` with comparison, `and`/`or`/`not`, id constants, content tables | the six |
| `because` | death-caused-career-change, the-briefing-that-killed |
| `directly-because` | broken-commitment-refusal, drowning-grief, the-room-that-fell-vacant, the-schism |
| `within` | drowning-grief |
| `after` with a gap | the-stale-price |
| `unless … between` | broken-commitment-refusal, the-anglers-secret, the-book-nobody-would-sell, the-poached-smith |
| a stage with no kind, on the causes path | the-schism |
| the event itself as a bindable field | the-feast-before-the-raid, the-schism |
| a tally: `per`, count, `distinct`, `at-least`, latching | the six |
| `span-days` | the-schism |
| a cast of things that are not people | the-book-nobody-would-sell, the-schism |

What the draft had that no pattern here needs is §11.

## 7. The audit: what `because` means today

`World::record` takes a kind, actors, a place, an item, a commitment and a number.
It fills the event's reasons by **copying the current intention's reasons of the
first actor**, if that person has an intention. An intention's reasons are the
three heaviest terms of the method that chose it and the beliefs it assumes. They
are never events, commitments or memories. So the default gives an event words to
print and **no cause**. Every causal edge in a chronicle comes from one of eight
places that set one by hand.

| Family | Kinds | Reasons as recorded | So `because` means | Verdict |
|---|---|---|---|---|
| **Refusal** | `commitment-refused` | replaced: the terms of the proposal's score as the world works it out again when the reply is applied, whoever the controller is (each broken-promise or betrayal memory the refuser holds of the proposer, greed, the appeal), and for each memory an event reference to what was remembered | the refuser remembered that event while refusing | **too loose** (§7.1). The memory is cited whether or not it turned the answer; in a fifth of refusals the score cited said yes. Taking the event when the refusal is recorded, and not from the ring later, is right and is the model for the rest |
| **Career** | `career-change` | replaced: the chosen career's heaviest terms, and the most recent shock in the review window if there is one (a witnessed death, a broken promise or betrayal remembered, an own near-death or wealth loss) | a shock was recent when the career changed | **too loose.** The shock halves the margin and the reviews needed; it is cited whether or not the change needed that, and only the latest of several is cited |
| **Goals** | `goal-adopted`, `goal-achieved`, `goal-abandoned` | replaced: by the goal's origin (an event, a commitment, the memories of a tie, or the career's reasons), then the current intention's reasons if it serves this goal, cut to the three heaviest | the goal came from that event or commitment | **too tight.** The origin competes with scoring terms for three places and can be cut. A tie's memories are recorded as slots, not events |
| **Decision** | `intention-change` | default (the new intention's own terms) | nothing | **too tight.** A decision does not cite the goal it serves |
| **Drift** | `trait-drift` | replaced: the trait (as payload), and up to two events: the own shock and any memory of the last seven days whose rule moves this trait | something that could have moved this trait happened lately | **too loose.** Reconstructed afterwards from memories, not kept when the drift was incurred |
| **Death and harm** | `death`, `near-death` | default, plus for a death the belief held about the place's danger | nothing | **too tight.** The episode knows the `misinformation-harm` it suffered and does not cite it; the biography looks for exactly that link and can never find it |
| | `misinformation-harm` | replaced: the wrong uses behind it | harm followed acting on those beliefs | sound |
| | `wrong-belief-use` | replaced: the belief (as payload) | nothing | payload in a reason |
| | `boss-surprise` | default, plus the attempt and the belief | it happened in that attempt | sound |
| **In a fight** | `saved`, `abandoned`, `friendly-fire`, `mercy`, `surrender` | default, taken from the person it was done *to*; plus the fight's won-hunt event when there was one | it happened in a fight that was won | **loose and misattributed.** The first actor is the object, so the reasons are the wrong person's |
| | `loot-after-death` | default (the heir's), plus the death | it followed that death | sound |
| **Knowledge** | `fact-learned`, `fact-sold` | default (whatever the learner or seller was doing), plus the fact as a belief reference | nothing | payload in a reason; a telling leaves no trace of the teller, a reading none of the book |
| | `misinformed`, `lie`, `conversation` | default | nothing | **too tight** |
| **Acts** | `buy`, `sell`, `quest-*`, `guide-*`, `repair`, `upgrade`, `npc-upgrade`, `treated`, `prosthetic-made`, `storylet-offer`, `raid-announced`, `party-left`, `raid-left`, `commitment-proposed`, `discovery` | default | nothing | **too tight.** The act does not cite the decision it was done under |
| **Group episodes** | `travel`, `travel-arrived`, `rest`, `hunt`, `party-hunt`, `explore`, `retreated`, `boss-attempt`, `boss-cleared`, `boss-retreat`, `raid-formed`, `party-formed` | default, from the first of the group | nothing | one member's terms stand for all; for `party-formed` it is the lowest id, not the joiner |
| **Settlements and aftermath** | `commitment-kept`, `-broken`, `-withdrawn`, `-void`, `fair-trade`, `friend-added`, `wealth-loss`, `item-transferred`, `convalesced`, `flight`, `lasting-injury`, `prosthetic-lost`, `last-attack`, `clear-missed`, `loot-claim`, `misinformation-attribution-unknown` | default (whatever the first actor happened to intend at that minute); cleared for the last | nothing | the copied terms are unrelated to the event |
| **The end** | `run-ended` | none | nothing | correct |

Six findings follow.

1. **The graph is shallow.** The places that write an event reference are the
   refusal, the career change, a goal's origin, trait drift, the misinformation
   harm, the boss surprise, the fight's social events and the loot after a death.
   Their targets are mostly events with no cause of their own (a death, a broken
   promise, a near-death), so nearly every chain ends after one link. The longest
   the code can write is two or three: a drift from a rescue in a won fight, a goal
   from a commitment whose refusal cited a memory.
2. **Both causal detectors rest on a direct edge, and both edges are loose.**
   `broken-commitment-refusal` reads refusal to remembered break.
   `death-caused-career-change` reads career change to the death that was the
   latest shock. Neither needs the chain it walks, and neither edge says the cause
   decided anything. No other detector reads cause.
3. **Two walkers, two meanings.** `history::causal_chain`, behind `worldlab why`
   and the detectors, follows event references without checking that they point
   backwards, commitment references, and **memory references through the memory
   ring as it stood when the run ended**: a slot overwritten since leads to a
   different event. The biography's walker follows events and commitments, strictly
   backwards, and refuses the ring in so many words. §4.2 is the biography's rule.
4. **Reasons are used as payload** in four kinds (`fact-learned`, `fact-sold`,
   `wrong-belief-use`, `trait-drift`), because the event has nowhere else to put a
   fact or a second number.
5. **The first actor is not always the one who acted.** Reasons, and the right to
   see them in a journal, go to `actors[0]`: the person saved, not the rescuer; the
   lowest id in a party, not whoever joined.
6. **The old shared-lapse measurements are historical.** Since D65, a missed
   meeting is broken only by the participant who was absent when the other came;
   when neither came, both obligations lapse. The same lapse rule now applies to
   an accepted party invitation (§12, decision 4).

### 7.1 A worked example: the refusal everyone makes

These measurements are from the earlier 83-kind content snapshot and are not a
baseline for the current 182-kind pack or its fresh floors. Re-run them before using
them to judge current story frequency. In that earlier run, nearly every rendered
life carried "Refused X's proposal, citing an earlier broken promise." The figures
were measured on three worlds of a hundred people (seeds 1 to 3, cleared on days 31,
24 and 18):

| | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| refusals recorded | 3,875 | 3,709 | 2,388 |
| promises recorded as broken | 1,339 | 1,404 | 1,121 |
| of those, broken by one side only | 5 | 7 | 4 |
| detections of `broken-commitment-refusal` | 307 | 273 | 153 |
| lives whose biography carries the line, as refuser or refused | 61 | 53 | 49 |
| detections in which the memory turned the answer | 189 | 135 | 87 |
| the pattern of §5.2 | 7 | 0 | 2 |

Four causes, all in the code, none of them the detector's test of who refused whom
(it does require that the refusal is of the breaker, by someone party to the break):

- **A lapse is recorded as two betrayals.** A meeting or an accepted party
  invitation holds one presence obligation for each side. In this historical run,
  when neither came, each was recorded as breaking faith with the other. D65 later
  changed meetings so an absent participant breaks only when the other attended;
  both obligations lapse when neither attended. That rule also applies to an
  accepted party invitation after the decision recorded in D68. The old event
  counts do not describe the current behavior.
- **Every memory is cited, decisive or not.** The refusal's reasons are every term
  of the score. A party invitation refused because the refuser is already in a
  party still lists the memory. In a third to a half of detections the answer
  would have been no without it.
- **The score cited is not always the one that refused.** A person answering
  several group invitations in one turn accepts the first that scores well and
  refuses the rest. Each of those refusals records the terms of a score that said
  yes: a fifth of all refusals. The world also works the terms out with the
  heuristic's function when a person at a keyboard refuses.
- **Nothing stops repeats.** `detect` keeps every refusal, and the biography has
  its own copy of the test (a refusal whose causes include a break by the proposer
  to which the refuser was party), not the detector's. The most refused pair of
  seed 1 accounts for 31 detections.

The pattern of §5.2 answers what a pattern can: one side broke it, the other is
the refuser, the break is a direct reason, and it is the first refusal since.
What it cannot answer is whether the memory decided the refusal. That is for the
simulation to record (fix 9 below). Shared attendance lapses are settled by the
simulation's rule in D65 and D68.

### S0 changes and remaining checks

The structural record changes below are implemented in this checkpoint. They change
the chronicle and therefore world hashes and saved runs. They are intended to leave
decisions unchanged, but the ten-seed behavior comparison has not been run.

1. **One walker.** The shared cause walk is implemented in `analysis::history` and
   used by `why`, biographies, and the story adapter. The memory ring is not read to
   explain past events.
2. **Memory causes.** Cause references are recorded with events at selected writer
   sites, including decisive refusal memories. Audit remaining memory-based reason
   paths; do not read the current memory ring to explain the past.
3. **Payload leaves reasons** for typed fact and second-number fields where the
   corpus needs it (§6.5). The source table still needs reconciliation.
4. **Acts cite decisions.** Schemas marked `decided-by` record their actor's current
   `intention-change`; intention changes can cite the adopted goal, and goals retain
   their origin. Decision references for a group must name the member whose act it
   was. The new per-player and per-goal storage is documented in `architecture.md`.
5. **Causes are kept apart from terms.** Scoring terms are capped separately from
   event and commitment references. The writer validates that direct causes are
   declared and strictly earlier, with a bound of eight.
6. **Known semantic edges still need a writer audit.** Check death and near-death
   against `misinformation-harm`, `fact-learned` against its guide or briefing,
   `trait-drift` against the changes it applies, and social fight events against
   their fight.
7. **Career changes cite decisive shocks.** The switch records a shock only when
   removing it would fail the full margin and review-count conditions. Verify the
   `death-caused-career-change` rate as part of the diagnostic gate.
8. **Kinds were cleaned.** Twelve unwritten declarations and the unregistered
   `proposal-refused` name were removed; hunt events were split and party and item
   transfer roles were made explicit.
9. **Refusals cite decisive memories.** A refusal cites a memory only when removing
   its memory terms would change the score from refusal to acceptance. Validate the
   resulting `broken-commitment-refusal` rate after the writer and behavior checks.

## 8. The runtime and its tools

**The crate.** `a2-story` holds the authored program (`ProgramDef`: schemas,
tables and patterns), the compiler checks and backward binding plan
(`Program::build`), typed events, `recognise`, `explain` and `why_not`. Its only
crate dependency is `a2-base`. Cardinal reads KDL and builds a story pack against
the world-pack fingerprint. `a2-analysis` adapts a world's chronicle into typed
events and runs the program. `worldlab` builds and saves the story pack and its
matches for each run, and reads them in `stories`, metrics, reports and biographies.

The adapter, `why`, and biographies use the shared event and commitment cause walk.
Cardinal rejects a world chronicle kind without its authored schema, and the record
path checks each event against that schema. The semantic accuracy of every cause and
payload still needs a production-writer audit and saved-run batch.

**Rebuild only.** v1 recognises over a whole chronicle, finished or in progress:
index events by kind and by the keys the plans use, then for each storylet walk its
trigger's events in order. The semantics are written so that an incremental runtime
would give the same matches (a match depends only on events up to its completing
event; a tally latches), and none is built.

**`explain`** (`a2-cardinal story-explain <tree> <storylet>`) gives the plan: the trigger, each stage's access path and
key, where each variable is first bound, the bound on each choice, and the step at
which each filter, link and negative stage is decided. As it prints:

```
broken-commitment-refusal
  trigger  refusal    every event of its kind, in order  commitment-refused; binds a <- refuser; binds b <- proposer
  then     broken     direct causes of refusal           commitment-broken; b <- breaker; a <- wronged (distinct group members, max 49); c <- promise
  then     asked      events with promise = c            commitment-proposed, raid-announced; c <- promise
  unless   mutual     commitment-broken with breaker = a between asked and refusal
  unless   earlier    commitment-refused with refuser = a between broken and refusal
  cast a, b
```

**`why_not`** (`worldlab stories <RUN> why-not <storylet> --bind a=Haru --bind b=Ren`)
takes a storylet and some bindings and answers for every event that
could have completed it: matched, or the clause that stopped it where the search
got furthest, with the candidate that came nearest.
When the saved chronicle has no event of the trigger kinds, it reports
`no-trigger-events`.

```
#1881 broken: no candidate (direct causes of refusal)
#1902 broken: nearest #711 wronged is not a
#2040 broken: nearest #1975 unless earlier: #1990 happened
```

For a tally it gives how far each key got: `3 of 5 distinct`. Asked of every
refusal of seed 1, it accounts for all 3,875: 3,568 cite no break at all, 139 are
stopped by `mutual`, 161 by `earlier`, 7 match.

**The authoring loop** is rule 1 in practice: run a batch; read biographies, the
chronicle and `why`; write the shape as a storylet in an overlay; run it over the
saved runs (no simulation is repeated, because matches are derived); read what
matched and ask `why-not` about what should have; only then decide whether the
simulation lacks a cause. A pattern enters the pack with a fixture: a few typed
events that match and a few that nearly do.

A fixture is written beside its storylet:

```kdl
fixture "found-a-chest-empty" {
    event "opened" kind="chest-opened" day=1 { opener 1; chest 0 }
    event "late" kind="chest-empty" day=4 { finder 2; chest 0 }
    event "elsewhere" kind="chest-empty" day=5 { finder 2; chest 1 }
    expect "late" 2 1
    miss "elsewhere" at="opened"
}
```

Events are in chronicle order. A field is an id by number or, for what the pack names,
by name; a group is its members; a fact is its kind and then its arguments; `because`
lists direct causes. `expect` names an event the storylet completes at and may give
the cast; any match elsewhere fails the fixture. `miss` names the clause `why-not` must
report for an event that nearly matches.

A story overlay starts with `pack "story"`. World compilation ignores it, so trying
a pattern over saved runs leaves the simulation content fingerprint unchanged.

## 9. Contracts this changes

| Where | Target change | Current status |
|---|---|
| World pack | a chronicle kind gains roles, fields and where its causes come from (S0). Observe storylets leave it (S2). `PACK_FORMAT` bumps twice | Built. `PACK_FORMAT` is 33; schemas use `a2_content::ChronicleDomain` |
| Story pack | new (S2): the authored program (`ProgramDef`) behind a magic, a format and the fingerprint of the world pack it was compiled against. An observe storylet gains stages, a tally and a cast and loses `anchor` and `require`. Changing a pattern changes no world fingerprint | Built. `STORY_FORMAT` is 3 and `RUN_FORMAT` is 9. A storylet also carries `told`, `history` and `required`, and has no `present` |
| World state | `ChronicleEvent` gains a fact slot and a second number; a person keeps the id of their current decision's event and each goal the id of its adoption (S0). `World.stories` and `StoryMatch` leave `a2-sim` (S2). `SAVE_FORMAT` bumps twice | Built. `SAVE_FORMAT` is 35; `World.stories` and the simulation's `StoryMatch` are gone |
| Protocol | none in v1. A journal entry already carries text, participants and reasons; a client that wants roles gets them when the browser game is planned | Unchanged |
| Registry | `OBSERVE_PREDICATES` and the seven observe variants of `Predicate` are deleted (S2). View predicates and selectors are untouched | Built: deleted, with `StoryletKind` and `anchor` |
| Crates | new `a2-story` (`a2-base` only). `a2-cardinal` depends on it for the program, `a2-analysis` and `a2-worldlab` for the runtime. `a2-content` and `a2-sim` do not | Implemented. `a2-sim` has no `a2-story` dependency |
| Run directory | the story pack is saved beside the others; `story-log.bin` holds the new matches; `observations.json` is written from them | Implemented and fingerprint checked on load |
| Commands | `a2-cardinal story-explain`; `worldlab stories <RUN> why-not`; `worldlab stories` prints matches | Built, with `worldlab stories <RUN> --story <DIR> [--overlay <FILE>]` |
| Evaluation | `low-risk-town-stayers` is computed as a metric and gates as before; `broken-commitment-refusal` moves from the required emergence checks to the diagnostic ones; the checks count matches | Built. Required storylets are those the story pack marks `required`; `experiments/acceptance.py` reads them from the batch's evaluation |
| Docs | STORYLETS §§2, 3, 4, 7, 8; content-cardinal §§4, 6, 9; worldlab §§1, 3, 8; architecture (the event, the budget table, the story log); STRUCTURE (crate list and graph); AGENTS (layout, the convention for a new chronicle kind); DECISIONS | STORY, ROADMAP, STRUCTURE, architecture, worldlab, STORYLETS and AGENTS have been updated for the prototype and its current limits |

Invariants that do not move: integers only; ordered iteration; no clock; decisions
see only the view; nothing in the simulation reads a match.

## 10. Plan

The campaign follows enrichment and the frontier's three floors. S0 comes
before the browser game (planned separately), whose journal needs named roles; the
rest comes before the frontier.

| # | Milestone | Builds | Done when | Current status |
|---|---|---|---|---|
| **S0** | **Schemas and causes** | a schema on every chronicle kind; `record` checking each event against it; the fact slot and the second number; the fixes of §7; templates, the report and the biographies reading roles by name; the journal's hidden kinds marked in content | a kind without a schema does not compile and no kind is declared that nothing records; a ten-seed batch runs with no event refused; no template holds `{p0}`, `{p1}` or `{p2}` and nothing in `a2-analysis` or `worldlab` indexes `actors` outside one accessor; no reason carries a fact or a trait; `why` and the biographies give the same chain for every event of a saved run; every behaviour metric of the ten-seed batch equals the batch before; chronicle bytes per player-day stay inside their gate | Structural schema, typed-slot, decision-reference, and shared-walker changes are implemented. Runtime writer checks, semantic cause coverage, saved-run agreement, behavior metrics, and event-size gates remain unverified |
| **S1** | **The corpus and the cut** | §6 of this document | current corpus rows checked against the rebased pack; when S0 lands, §6.5 is re-checked row by row against the kinds that then exist, and every row still missing is moved to the campaign that builds it | Twelve unwritten declarations were removed and schemas were authored. The stale §6.5 table, exact payload mapping, and refreshed corpus measurements remain |
| **S2** | **Patterns** | `a2-story`: program, runtime, `explain`, `why-not`; the KDL front end in Cardinal and the story pack; the six detectors as storylets; the Rust detectors, `observe` and the observe-predicate registry deleted; the town-stayers metric; `World.stories` gone | `a2-story` has `a2-base` as its only crate beneath it and `a2-sim` does not depend on it; on a saved ten-seed batch the six storylets recognise the same casts as the detectors they replace (the same cast and completing event for the three that are not tallies), apart from the changes §5.4 lists; a pattern that breaks the binding rule is refused with the variable named; each of the six has a fixture whose near-miss `why-not` names the clause; removing every observe storylet from the pack changes no event of a run | Runtime, compiler, six patterns and Worldlab integration exist; parity, required fixtures and legacy-code removal are incomplete |
| **S3** | **The corpus, authored** | enrichment's eight and its epithets, then the frontier's eight as that campaign builds what they recognise; biography lines and history chapters reading them | each authored storylet has a fixture; a commit that adds one touches no Rust; each of enrichment's eight matches in at least 3 of 10 worlds or is recorded with the cause that is missing, and none matches in more than a quarter of lives; the hundred-biography review cites a recognised shape in a third of lives | Not started |

What can go wrong, and what watches for it:

- **Patterns become a checklist.** Somebody tunes drink until grief is drowned in
  seven worlds of ten. Rule 1; S3's gate has a ceiling as well as a floor; a
  pattern's count is never a milestone's exit on its own.
- **`because` stays hollow.** After S0 the batch reports, per kind, the share of
  events with at least one cause, and the share of deaths, refusals and career
  changes whose chain reaches a second link.
- **Schemas pin down bad kinds.** S0 deletes and splits before it describes (§7),
  and a kind is cheap to change while packs are rebuilt for every run.
- **The cut is too deep.** A pattern someone wants needs a construct that is not
  there. §11 says which pattern brings each one back; the construct comes with the
  pattern, never ahead of it.
- **Parity pins the old quirks.** S2 compares casts, not story-log bytes, and §5.4
  lists what is meant to differ.
- **Rebuild is slow on a long run.** The frontier's runs are five to eight times
  as long. Recognition time per run is reported by the batch from S2; the
  incremental runtime is built when that number is a problem and not before.
- **Earned recognition arrives by the back door.** A trait or a role computed by
  reading matches would break rule 6. The dependency check of §9 is the guard.
- **KDL strains.** Thirty storylets of nested nodes may read badly. If S3's
  authors say so, that is the evidence a syntax is designed from.

## 11. Not built

Each line says what would bring it back.

- **Offers in the language** (queries over a view, act constructors, the capability
  checker). The decision to move cognition's logic into content, taken for
  methods and considerations together.
- **A syntax and parser of its own.** S3's corpus proving unreadable as KDL.
- **Live threads** (tracking half-finished shapes). A director that needs to know
  what is unresolved. What it would be is §11.1.
- **Story composition** (a match as a stage of another pattern). A wanted pattern
  that cannot be written over events alone.
- **The director boundary, event storylets, visual and example-driven authoring.**
  The campaigns that own them.
- **The incremental runtime**, and the conformance test between it and rebuild.
  Recognition time measured as a problem, or a live observer.
- **Snapshot patterns and `now`.** A wanted recognition that is true only while a
  state holds and cannot be dated by an event.
- **Projections as a construct** (`at` an event, a state). The stage-and-`unless`
  pair of §4.5 written out in three patterns.
- **Byte-exact parity** with the detectors and the story log. Nothing.
- **A quantitative cost model at ten thousand players.** A measured run at that
  size in which the binding rule was not enough.
- **`sum`, `level`, `lapses-days`, the size of a group.** The `earn` kind (§6.4).
- **Arithmetic, optional values, units, named sub-queries, union, ordering,
  `first`/`take`, unordered identity, explicit evidence clauses.** A pattern that
  needs one. None of §6 does.
- **Randomness in recognition.** Nothing.
- **Anything about WebAssembly or a browser runtime.** The browser game's plan.

### 11.1 Live threads, if they are built

Recognition here is retrospective: a match is found from the event that completes it
(rule 4). That is the limit Winnow was designed to remove (Kreminski, Dickinson and
Mateas, *Winnow: A Domain-Specific Language for Incremental Story Sifting*, AIIDE
2021). A sifter that only sees finished shapes cannot say that one is forming, so it
cannot foreshadow, cannot tell a reader which story is half-made, and cannot later
tell an expectation that failed. This section records what the forward form would be,
so that deferring it is a known trade and not an unknown one.

**The patterns already allow it.** Winnow's condition for running a pattern
incrementally is that it be temporally divisible: an ordered kernel of event clauses,
each constraint attached to the clause at which it must hold. A staged storylet is
that. Stages are in the order they happened, a filter belongs to a stage, state is
read only through the events that changed it (§4.5), and `unless … between` is
Winnow's `unless-event … between`. No storylet would be rewritten.

**The model.** A pool of partial matches, each the bindings of a storylet's first *N*
stages. For each new event, in chronicle order, each partial match of a storylet the
event's kind concerns does one of three things:

- **dies**, if the event fits an `unless` whose two stages are the last bound and the
  next;
- **forks and advances**, if the event fits stage *N + 1* under its bindings. The
  parent stays in the pool, because a later event may advance it differently; the
  child holds the new event and bindings, and is a match when it has bound the last
  stage;
- **passes** otherwise.

An event that fits a first stage starts a partial match.

**What does not carry over directly.**

- *Forward and backward bind different things first.* The backward plan finds an
  earlier stage from a later one, by cause or by a keyed lookup. Forward, a later
  stage must be found from an earlier one: a partial match waits on events that have
  one of its bound values in a known field. The binding rule (rule 7) has to be
  checked in that direction too, and a storylet that plans backwards may not plan
  forwards. A stage of no kind reached only as a cause (`the-schism`) is the clear
  case: forwards, every event is a candidate grievance.
- *An `unless` between stages that are not adjacent* (`mutual`, from `asked` to
  `refusal`) stays live across the stages between them, not only at one step.
- *A tally is already incremental.* It latches at the instance that reaches the
  threshold, so its partial state is a count per key, and "3 of 5" is what `why-not`
  prints today.
- *Latest first becomes a choice.* Backwards, an identity is built from the most
  recent events that give it, and the search stops at the first that completes. A
  pool holds every way of reaching the same identity until one completes.

**The cost is the pool.** Winnow removes a partial match only when it completes or
dies, and names unbounded growth as the open problem. That is no small matter here:
`commitment-proposed` alone is recorded some three hundred times a day in a world of
two hundred people, and each would open a partial `broken-commitment-refusal`. A
forward runtime would need, from the first day:

- one partial match for each identity and not for each way of reaching it, once the
  identity (§4.6) is bound: advance in place and stop forking. Winnow suggests the
  same for a match whose non-event variables are all bound, for the reason §4.3
  already gives: two matches that differ only in which events bound them read as one
  story;
- a horizon on every storylet. `within` gives one where it is written; a storylet
  with none would have to state how long a partial match may lie dormant;
- pruning by the world's own facts, the death of a bound person first, without an
  `unless` for it in every storylet.

**The gate.** Over a saved batch, the matches a forward run completes equal the matches
a rebuild gives, storylet and cast and completing event, with only the documented
difference in which earlier events are cited. The largest pool of each run is reported
beside recognition time.

**What would bring it back** is unchanged: a reader that needs to know what is
unresolved. Until there is one, a partial match has no consumer, and rebuilding a
hundred-day chronicle takes a fifth of a second.

## 12. Decisions wanted

1. **May fixing causality change behaviour?** Recommended: no. Every fix in §7 is
   record-only, and S0's gate holds it to that. Fixes 7 and 9 lower the counts of
   `death-caused-career-change` and `broken-commitment-refusal` because the
   recorded cause becomes true; accept that. If a fix turns out to need a rule
   change it comes back as its own decision. Decision 4 is the one already known.
2. **Latching `specialist-smith`.** Recommended: as §5.4, five different customers,
   no test of career. The alternative keeps "while a Smith" with one more stage and
   an `unless`.
3. **The tightened `broken-commitment-refusal`** (§5.2, §7.1): one side broke the
   promise, the other refuses, the break is a direct reason, first refusal since.
   Recommended, with its move from the required emergence checks to the
   diagnostic ones, since it will be absent from some worlds. The alternative
   keeps a line that is in half of all lives.
4. **Shared lapses.** Resolved: when neither side attends a meeting or accepted
   party invitation, both obligations lapse. An absent participant breaks only
   when the other came (D65 and D68).
5. **Where S0 sits.** Resolved by D65: the story campaign follows F0's three
   floors and precedes the rest of the frontier.
6. **Acts cite decisions** (§7, fix 4). Resolved: implemented with bounded
   per-player and per-goal event references and documented in the memory budget.
7. **Two new slots on the event.** Resolved: the fact and second-number fields are
   part of the chronicle and its saved format.
8. **The unwritten kinds.** Resolved: twelve declarations with no production writer
   and the unregistered `proposal-refused` name were removed. Add any future kind
   with an authored schema and a production emitter. `relationship-band` is
   superseded by the frontier's roles.
9. **`World.stories`.** Recommended: delete it in S2. The `storylet-offer` event
   already says who used which offer.
10. **Repeats are marked, not dropped** (§4.6). Recommended, so that a count and a
    story are read from one list.
