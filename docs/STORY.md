# Story: recognising and telling what happened

The chronicle records what happened ([worldlab.md](worldlab.md)). This document is about reading it back as
story: recognising shapes in it, choosing what is worth telling, and saying it in words. Three parts, none of
which the simulation reads:

- **Recognition.** Authored observer patterns (storylets) over typed chronicle events. The runtime is `a2-story`
  (`crates/story`), the patterns are the story pack (`content/rules/story/`), and `a2_analysis::stories` adapts a
  world's chronicle to it.
- **Notability.** One reckoning, `a2_analysis::notability`, of how much each event is worth telling.
- **Telling.** The words: the telling pack (`content/rules/telling/`, `a2_content::telling`) and the tellers in
  `a2-analysis` that use it for lives, ties, outings, threads, cards and deaths.

Offer storylets, which are part of a person's decisions, are in [STORYLETS.md](STORYLETS.md). The commands that
read a run and the report's pages are in [worldlab.md](worldlab.md); the reading standard for the words is
[STORY-STYLE.md](STORY-STYLE.md).

## 1. Rules

1. **Patterns follow histories.** A pattern is written after its shape has been seen in saved runs, never before.
   The simulation is not tuned to make a pattern match: *simulate causes, not desired outcomes*. A pattern that
   matches in no world is a finding about the pattern, or about a missing cause, never a tuning target.
2. **Three causal words, never aliases.** `after` is chronology, `because` a recorded causal ancestor,
   `directly-because` a recorded direct reason. The compiler never weakens one into another.
3. **No present truth in place of past truth.** An event's payload is immutable and is all a pattern may read. A
   person's state "at" an event is read only through the events that changed it (§3.5).
4. **Recognised from the last event.** A completed pattern is found by starting at the event that completes it and
   binding backwards. Following half-finished shapes forward is not built (§8). A stage that may come after the
   core is not one: it is a keyed read of the events after the core, limited by a horizon, made when a card is
   told (§4.5).
5. **Recognition is not ranking.** A match says a shape occurred. Whether it is worth a line, to whom and when is
   the reader's decision; no pattern carries a pacing rule. A match is weighed by how common it is in its world: a
   line most lives could be told is a story about none of them, however heavy its authored weight (§6.3).
6. **Derived, deterministic, inert.** Matches are a pure function of the story pack and the chronicle, draw no
   randomness, and can be deleted and rebuilt. `a2-sim` does not depend on `a2-story`, so nothing in the
   simulation can read them.
7. **Bounded by construction.** Every variable is bound from a field of an event, from a lookup keyed by something
   already bound, or from a relation whose size the schema bounds. A pattern with no such plan does not compile.
   No run ever stops a match because it took too long.
8. **A statistic is not a story.** A question about the population ("five who stayed in town were more timid than
   the mean") is an analysis metric (`town_stayers`).
9. **Tools before patterns.** `explain` and `why-not` ship with the runtime. A pattern nobody can debug is not
   kept.

## 2. Three kinds of recognition

| Kind | Reads | Its result is | Built |
|---|---|---|---|
| **offer** | one person's view | an act that person could have made anyway | yes, world-pack storylets ([STORYLETS.md](STORYLETS.md)) |
| **observe** | the chronicle | a match in a log nothing in the world reads | yes, this document |
| **earn** | what one person has themselves lived | that person's own state, which decisions and rules read | for people, as impressions (below); traits and roles no (§8) |

Whether an offer's logic (predicates, selectors, act builders) should be authored in the pattern language is one
decision, to be taken for methods and considerations together; until then it stays named Rust functions. Earned
recognition (lifestyle traits earned by counted acts, relationship roles such as partner or rival) has the shape of
a keyed count over events, but because the simulation reads its results it may not be an observe pattern, and
relationship roles are not built. `a2-story` depends on no workspace crate but `a2-base`, so an `earn` runtime
could one day live in the simulation without it learning about story logs.

**`earn` is built, for people, as impressions.** An impression is a keyed count over one person's own incidents
of another ([knowledge-and-social.md](knowledge-and-social.md#impressions)): a world-pack family with a bounded
evaluator of its own in `a2-model`, not an observe pattern and not this crate's kernel, which indexes a whole
chronicle. Its results are that person's state, and decisions read them at three places
([agents.md §10 and §11](agents.md#10-social-policy-opportunistic-acts)). Lifestyle traits and relationship roles
earned by counted acts are still not built.

It is not a story recognition: it reads no chronicle and matches nothing in a log, it writes no chronicle event
of its own, and holding one sets no trust, affinity, goal or membership. What it changes is a choice, at those three
places, and the choice records it as a reason term (`ReasonRef::Impression`), never as a cause.

## 3. The model

### 3.1 Events have schemas

Every chronicle kind declares its parts (§4.1): **roles** for its actors, in slot order (single roles, at most one
optional role, at most one group role last, with its largest size), and **fields** for what else it carries (the
item, the commitment, a fact, up to two numbers), each with a name and a type (a count, or an id in one of the
domains of `a2_content::ChronicleDomain`). Every event also has its id, time and place.

The simulation's writers record typed `Receipt` values (`sim::receipt`), generated with the pack's expected
schemas from one list in `a2_content::native_chronicles`. Pack compilation and loading refuse an authored schema
that differs from the native contract, and `World::record` checks every event against its schema in every build
profile and fails loudly: the wrong number of actors, an undeclared or missing slot, an id outside its domain,
causes on a kind that does not declare `caused`, or more than eight direct causes.

### 3.2 Cause is a recorded relation

An event has **direct causes**: the earlier events its reasons name and, for a reason that names a commitment, the
earlier events that carry that commitment. An edge to an event that is not strictly earlier in chronicle order
(time, then id) is not a cause. Nothing else is: not a belief, not a consideration, not a memory slot, because
what a memory slot holds now is not what it held then. What a belief or a memory was *of* is a cause, and is
recorded as an event when the act is (below). `a2_analysis::history::Causes` indexes the relation once per
chronicle and serves `worldlab why`, biographies, notability and recognition.

`Causes` reads the relation both ways and within bounds. `direct` and `effects` give an event's direct causes and
what it is a direct cause of. `walk` follows either from an event under a limit of links and a limit of events,
and returns what it reached with whether that was all there was: a walk that stopped at a limit says so
(`truncated at N`), and one that says `complete` left nothing out. `chain` remains the whole closure for whoever
needs it; recognition keeps its own limit of eight links.

An edge has a **role**, which is not stored: it is read from the kinds of the two events and from how the later
names the earlier (`Content::cause_role`).

| Role | When |
|---|---|
| `plan` | the cause is an `intention-change` and the effect's kind is `decided-by`: the plan its decider was carrying out |
| `promise` | the effect names a promise and the cause is an earlier event that carries it |
| `learned` | the cause is a `fact-learned` or an `incident-learned` |
| `recorded` | anything else the resolver named |

A cause the effect names outright is read by its kind even when a promise it names also carries that event. A
new kind of learning joins `learned` by being added to the one list the rule reads.

Where the resolver knows what an event follows, it records the edge and nothing reconstructs it (a `death` cites
the fight or trap it fell in and the decision that sent the fighter in; `grief` and `wake-kept` cite the death;
`commitment-kept` and `commitment-broken` cite their promise). A schema marked `decided-by` records its actor's
current decision event as a cause.

What a person learned is tied to what taught it the same way. A belief keeps the event it was learned at
([knowledge-and-social.md §3](knowledge-and-social.md#3-beliefs)): a `fact-learned` cites the telling, session,
reading or deed that delivered it, and a `conversation` cites each `lie` told in it. Whatever a hearer's own
records cite of something heard in a Tell is the conversation, which they know of, and never the lie, which only
its teller does. An `intention-change` that adopts a plan cites, beside the goal's adoption, where each belief
the plan assumes was learned (at most four, [agents.md §8](agents.md#8-intentions)); the plan's steps cite the
adoption, so they reach those learnings through it and do not repeat them.

An act records what weighed on it, and where one of those reasons is a memory of someone (`Memory {about, slot}`)
on a kind that keeps causes, the record also cites the event that memory is of, read from the slot at the moment
of recording. A theft cites the grudge it fell on, a bribe's answer what is remembered of the briber, a breach of
a marriage what is remembered of the lover and the spouse, a goal's change what is remembered of whom it concerns,
and a refusal every memory of the asker it weighed, whether or not the memory decided the answer. The slot may
hold another memory an hour later; the cause does not move.

A refusal (`commitment-refused`) also cites where it learned what it believed of the asker. Its edge set is
defined, not sampled: of the beliefs about the asker among its terms, **the three heaviest** by the magnitude of
their weight, ties to the lower fact (kind, then arguments), each contributing the event it was learned at if it
has one. A lighter belief is still a reason on the record and is not a cause; a heavier one with no recorded
learning contributes nothing and is not replaced by the fourth. Three is what fits: a refusal can weigh four
memories of the asker and follows from the refuser's own plan, and a record keeps at most eight direct causes.
The incidents behind an impression of the asker that weighed stand in the same reckoning and share the same
three: each counts at its impression's weight, a belief comes before an incident of equal weight, then the lower
impression and its newer incident, and each contributes the event its holder learned it at. A proposal or an
offer that names an impression (`ReasonRef::Impression`, a term and never a cause) cites up to three of the
incidents behind it by the same order, as far as the causes its plan already names leave room within eight.

A `wrong-belief-use` (a decision that rested on a belief that was not so) cites where that belief was learned,
while its user still holds it as they used it. With the `misinformation-harm` that cites the use, a lie, its
hearing, the plan made on it, its use and the harm are one chain: `lie` ← `conversation` ← (`fact-learned` ←)
`intention-change` and `wrong-belief-use` ← `misinformation-harm`. The two diagnostic kinds stay out of every
journal and outcome; only the observer reads them.

- `directly-because "x"`: stage x's event is a direct cause of this one.
- `because "x"`: a chain of direct causes of at most eight links leads from this event to x's. The limit is part of
  the meaning and is why the walk is bounded.
- `after "x"`: this event is later than x's. Stages are listed in the order they happened, so the word exists to
  carry a minimum gap (`after "x" days=5`); `within "x" days=7` is the maximum.

### 3.3 A pattern is stages, matched from the last one

A pattern lists **stages** in the order they happened. A stage names one or more event kinds, binds roles and
fields to variables, and filters. A variable that appears in two stages must have the same value in both: that is
the join. The last stage is the **trigger**. For each event of the trigger's kinds, in chronicle order, the
runtime binds the trigger and then every other stage, each through one of two access paths chosen when the pack is
compiled:

- **causes**, when a later stage says `because` or `directly-because` it: the candidates are the direct causes, or
  the ancestors, of that later event;
- **a keyed lookup**, when one of its roles or fields is bound to a variable that already has a value: the
  candidates are the events of its kinds with that value in that place, from an index. The key may be a person, an
  item, a commitment, a place, a fact's argument: anything but a number.

A stage with neither is refused at compile time, naming the stage and the variables it leaves unbound (rule 7). A
stage with no kind matches any event and is reached only as a cause, or by its own id.

**Which earlier event binds.** An **instance** is a trigger event with the values that identify it: the cast, or
under a tally the key and the counted variable. Candidates are tried latest first, so two bindings that differ only
in which events bound them read as one story. One refusal by one person of another is one match however many
broken promises lie behind it; a buyer cheated by two sellers is two.

**A group role** binds one variable to any one member, or several variables to distinct members in ascending id
order. On the trigger each choice of members is its own instance, so one hunt by four people is four trios. The
compiler refuses a group binding with more than 64 choices at the role's largest size.

**A negative stage** (`unless`) names two stages and matches when no event fits it between theirs. Every variable
it uses must be bound by a positive stage, and one of its bindings is the key its candidates are looked up by.

**An optional stage** (`optional`) is found backwards by the same two paths, and a match without it is the same
match. Nothing else may depend on what it alone binds: a later stage cannot be looked up by it, a filter of
another stage cannot read it, a negative stage cannot lie between it, and a stage that is a cause of an optional
stage must be optional itself. The compiler refuses each, naming the stage.

**A folded stage** (`many`) takes every event that fits instead of the latest one, so a thief's earlier takings are
one count and not a pile of matches. A fold constrains nothing after it: it binds at most one variable nothing else
binds, the values that variable took are the fold's roster (§3.6), and no other stage may cite it as a cause or
read it. A folded last stage is how an episode grows (§3.6). A fold may also be optional.

**A stage after the core** (`horizon days=N`, listed after the core) is read forward when a card is told (§4.5),
never during recognition: a keyed read of the events of its kinds that came after the core event, no later than
its horizon after it, among those recorded by the moment told. It is always optional. Variables the core bound are
joined; variables only it binds belong to optional roles or to a roster; a link may hold it to the core or to an
earlier stage after the core. A card with such stages ends in one of three ways at the moment told: by the stage
that came (`outcome "<stage>"`), still open if the horizon has not passed (`open`), or lapsed (`lapsed`).

**An unordered stage** (`unordered`) is an optional stage held to the others by time alone: the injury, the strain
and the last blow of one fight come in no order the stage list could state. It is bounded by the core, bounds
nothing before it, and is found by its key.

**A symmetric pair** (`bind-pair "<field>" "<field>" "<x>" "<y>"`) binds two fields of one event that name the
same two things whichever way round, as a wedding names its spouses: the stage fits when the pair of values is the
pair of variables in either order, found through either field. Where neither variable is bound, the pair is taken
lower id first, so one pair is one instance. **A group-valued variable** (`bind-group "<field>" "<x>"`) holds the
whole group, so two stages can agree on it, and `member(who, group)` asks whether a person is among it.

### 3.4 A tally counts instances

A pattern may end by counting the instances its stages produce: `per` names the key (the variables one count is
kept for); the measure is the number of instances, or of `distinct` values of one variable; `at-least` is the
threshold; `span-days` optionally requires the counted instances to lie within that many days of each other.

A tally **latches**. The match is the instance that first brings a key to the threshold, and that key never matches
again. Its evidence is the trigger events that carried it there: the first to contribute each distinct value, or
the first `at-least` instances; under a span, each value's latest contribution.

### 3.5 State is read through the events that changed it

A pattern cannot ask what someone's career, home or company was at the time of an event, or is now. It can ask for
the event that made it so and that nothing unmade it since:

```kdl
stage "trade" { kind "career-change"; bind "who" "p"; where "eq(career, career:smith)" }
stage "offer" { kind "group-joined"; bind "member" "p" }
unless "retrained" { kind "career-change"; bind "who" "p"; between "trade" "offer" }
```

State that no event records cannot be asked about, and the fix is an event. A constraint holds at the stage it is
written on. `specialist-smith` counts five different customers tempered for; it does not test that the smith's
career is Smith at the end of the run, which would read final state, so a smith who retrained afterwards is still
recognised.

### 3.6 A match

A match (`a2_story::StoryMatch`) is a storylet, its **cast** (the values of the variables the storylet lists, in
that order), the event that completed it, and its **evidence** (the stage events in order, or a tally's).

- **Identity** is storylet and cast. A cast taken from a group role is already in ascending order, so three people
  are one cast however they stood. A storylet that names its parts with `role` has as its cast the roles every
  match has, or the variables of its `identity` clause.
- **Order.** Matches are numbered by completing event (time, then id), then storylet, then cast. A rebuild gives
  the same numbers.
- **Repeats.** A storylet's `cooldown-minutes` marks a match as a repeat when a match of the same identity that
  was not itself a repeat completed less than that long before. Repeats are kept and marked: counts, gates and
  tools read every match; a reader telling a story reads those that are not repeats.
- **Episodes.** A storylet with an `episode-gap` and a folded last stage does not repeat: matches of one identity,
  each within the gap of the one before, are one match that began at the first and folds the last stage's later
  events into it, so one thief or one marriage is one match however many witnesses and repeats. A match also keeps
  the event of each stage (`stage_events`, none for an absent optional stage) and the events of each folded stage
  with the value its roster variable took there (`folds`); a roster is the distinct values of a fold, ascending,
  the first few named and the rest counted. A non-roster role takes the value it had in the instance that began
  the episode. The match depends only on events up to its completing event, plus the later events its own last
  stage folds in, which carry their own times so that a card told at an earlier moment leaves them out.

## 4. The notation

Each world chronicle kind declares its schema in the world pack (`content/rules/world/chronicle*.kdl` and beside
the rules that record it); its sentence is in the telling pack (§6.1). Observer patterns live in
`content/rules/story/` and compile into the separate **story pack** against the world's chronicle kinds and ids. A
schema change changes the world fingerprint because it changes the event contract; a pattern or a sentence change
leaves it alone, so a saved run can be recognised and told again with edited patterns and words.

### 4.1 A schema, on its chronicle kind

```kdl
chronicle "commitment-broken" {
    significance 900
    actor "breaker"
    actors "wronged" max=49
    commitment "promise"
    deed "breaker" "broken-word"
    karma "breaker" -40
}

chronicle "fact-learned" {
    significance 100
    actor "learner"
    fact "what"
    value "value" type="number"
    second "hops" type="number"
    caused
}
```

| Field | Meaning |
|---|---|
| `actor "<role>"` | the next actor slot holds one person. `optional=#true` on the last one only |
| `actors "<role>" max=N` | every remaining slot, as a set of at most N people. At most one, last |
| `item "<name>"`, `commitment "<name>"` | the slot is used. `optional=#true` if not always. An item gives two fields: `<name>` and `<name>-kind`, the kind it was made as |
| `fact "<name>"` | the fact slot is used. It gives three fields: `<name>-kind`, `<name>-first`, `<name>-second` |
| `value "<name>" type="…"`, `second "<name>" type="…"` | what each number is: `number`, or a domain (`career`, `monster`, `location`, `item-kind`, `fact`…); `optional=#true` on `second` |
| `decided-by "<role>"` | the event is that person's act, and cites the decision they were acting on |
| `caused` | the event may carry direct causes; a kind without it records none |

Every event also has the fields `event` (itself), `time` (minutes) and `place`. The other children of a
`chronicle` declaration (`significance`, `magnitude-curve`, `strain`, `deed`, `karma`, `luck`) are its weight and
its consequences in the world, not part of its schema. A fact's two arguments are typed by its fact kind, which a
schema cannot know; they are read as `arg` values that a filter may compare with a variable of any id type or pass
to a content table. It is the one loose place in the types.

### 4.2 A storylet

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
    cooldown-minutes 1440
    told "a" "Refused a proposal from {b}, who had broken their word to them on day {broken.day}." many="Turned down proposals from {others}, every one of whom had broken their word to them first."
    history "consequences" "On day {refusal.day}, {a} refused a proposal from {b}. The refusal cites a promise {b} broke on day {broken.day}."
}
```

A promise was asked for; b broke it and a, a party to it, did not; a later turned b away, citing that break, for
the first time since it. A refusal may cite every remembered break whether or not it decided the answer, so the
break must be a direct reason of this refusal; nearly all broken promises are lapses both sides share, which
`mutual` excludes; only the first refusal since the break is the story (`earlier`).

| Part | Meaning |
|---|---|
| `stage "<name>" { … }` | a positive stage; the last is the trigger |
| `unless "<name>" { … between "<a>" "<b>" }` | a negative stage between two positive ones |
| in a stage: `kind` | one or more chronicle kinds; every role and field the stage uses must exist in each with one type |
| `bind "<role or field>" "<var>"…` | the variable takes that value, or must equal it if already bound. Several variables only on a group role. Binding a fact binds `<var>-kind`, `<var>-first` and `<var>-second` |
| `where "<expression>"` | a filter (§4.3); repeated lines all hold |
| `because`, `directly-because`, `after`, `within` | links to an earlier stage (§3.2); the last two take `days=` or `minutes=` |
| `per`, `distinct`, `at-least`, `span-days` | the tally (§3.4) |
| `cast "<var>"…` | the match's cast, in presentation order; several lines add up. `as="person"` on a line with one variable says what an `arg` variable is. Under a tally the cast is drawn from the key |
| `weight`, `cooldown-minutes` | the salience weight (at most 1000) and the repeat window |
| `told "<var>"… "<line>" [many="<line>"]` | the line a match puts in the life of whoever holds one of the named cast variables. Tokens: `{var}`, `{others}` (the rest of the cast's people; such a line is told once of each person), `{first-day}`, `{last-day}`, `{stage.day}`. `many` is the counted form, for several matches in one life, with `{count}`, `{first-day}`, `{last-day}` and `{others}` |
| `history "<chapter>" "<line>"` | the line it puts in the world's history: `company`, `work`, `consequences`, `reach` or `nerve`. Said of the match that rests on the most notable events, and placed in the history's threads (§6.4) |
| `required` | a full-length batch must show the storylet |
| `form`, `family`, `stakes` | `episode`, `habit` or `moment` (inferred: a tally is a habit, one stage a moment, anything else an episode; a habit has no card); the family for the limit on how many of one a surface tells (the storylet's own name if none); what it puts at risk, in the points of a telling sentence's `stakes=` |
| `role "<name>" "<var>" [optional=#true] [many=N]` | names a part of the shape and replaces `cast`. `optional` is for a variable only an optional stage binds. `many=N` is a roster: bound by one folded stage and nothing else, at most N of its values named |
| `identity "<var>"…`, `episode-gap days=N` | the variables that make two matches one, and how long a quiet stretch ends an episode; a folded last stage, the gap and (by default) the roles every match has go together |
| in a stage: `horizon days=N`, `unordered`, `bind-pair`, `bind-group` | see §3.3 |
| in a stage: `phase`, `optional`, `many` | the part the stage plays in the telling (`setup`, `act`, `complication`, `turn`, `resolution`, `aftermath`, `feeling`); that it may be absent; that it takes every event that fits (§3.3) |
| `title`, `lead`, `dek`, `beat`, `feel`, `why`, `why-gap`, `outcome` | the words of a card (§4.5) |

A cast may hold fewer variables than the stages bind. A line is told of any role that is not a roster. A storylet
carries no `anchor` and no `require`: the trigger is the last stage. The pack holds only `kind "observe"`.

### 4.3 Expressions

A filter is a string in the function-call form the battle doctrines use, read by the same parser: `ge(plus, 1)`,
`and(ne(b, s), hidden(what-first))`.

| Form | Is |
|---|---|
| `12`, `-3` | an integer |
| `career:smith`, `fact:location-exists` | an id, by domain and name |
| `s` | a variable |
| `plus` | a field of this stage's event; a name that is both a field and a variable means the field |
| `broken.time` | a field of another stage's event |
| `eq ne lt le ge gt` | comparison; ordering is for numbers only |
| `and or not` | as they read |
| `member(who, group)` | whether a person is among the members of a group variable |
| `hidden(x)`, `book(x)`, `boss-door(x)`, `below(x)`, `ran(x)`, `drinking(x)`, `never-dungeon(x)` | membership in a content table, a set of ids fixed when the pack is compiled |

There is no arithmetic. A filter that reads a field its event does not have fails. A constant can name only content
with a plain name; things named with spaces (items, places) are reached through tables such as `hidden`, which also
keeps a pattern from naming one sword or one person.

### 4.4 Fixtures

A storylet enters the pack with a fixture: a chronicle written by hand, the events it must match at, and for each
near miss the clause that must stop it. The story compiler runs every fixture, so a pack with a failing one does
not build, and a storylet without a fixture that expects a match and one that names a near miss is refused.

```kdl
fixture "found-a-chest-empty" {
    event "opened" kind="chest-opened" day=1 { opener 1; chest 0 }
    event "late" kind="chest-empty" day=4 { finder 2; chest 0 }
    event "elsewhere" kind="chest-empty" day=5 { finder 2; chest 1 }
    expect "late" 2 1
    miss "elsewhere" at="opened"
}
```

Events are in chronicle order (`day=`, optionally `minute=`). A field is an id by number or, for what the pack
names, by name; a group is its members; a fact is its kind and then its arguments; `because` lists direct causes by
event name; people are `p<id>`. `expect` names an event the storylet completes at and may give the cast; any match
elsewhere fails the fixture. `miss` names the clause `why-not` must report for an event that nearly matches (a
stage's name, `unless <name>`, `tally`, or `episode` for an event an earlier episode folded in).

An episode's fixture also holds its words, which the compiler tells and compares:

```kdl
    expect-lead "seen" "p1 took 20 col from p2 at Town of Beginnings on day 3, and p3 and p4 saw it."
    expect-why "seen" "It was not the first time: one theft by p1 before it, the first on day 1."
    miss-why "seen-much-later" from="habit"
    expect-outcome "seen" day=40 standing="open" "No answer from p2 has been recorded yet."
```

- `expect-lead` is required of every episode, so its words are in the diff.
- `expect-outcome "<event>" day=N standing="settled"|"open"|"lapsed" "<words>"` tells the card at that event as of
  the end of day N (later events had not happened) and compares the ending and how the card stood. An episode with
  an `outcome "lapsed"` must prove all three standings.
- `miss-why` is required of an episode that gives a precedent or a circumstance: it names a correct match where the
  reason from that stage must not be told, because what it would have rested on is another person's or another
  boss's.

### 4.5 Episodes and cards

A storylet with a `lead` is told as a card. A match says what was recognised; the card is that match with
everything attached as of the moment it is told, computed again whenever it is told (`a2_analysis::cards`), never
saved and never part of a match's identity. A tab told at an earlier moment therefore gets the card as it stood
then: a sighting that had not happened is not counted.

```kdl
storylet "theft-exposed" {
    kind "observe"; form "episode"; family "crime"; stakes 400
    identity "t"; episode-gap days=14
    role "thief" "t"; role "victim" "v"; role "witness" "w" many=6
    stage "habit"  { phase "setup"; optional; many; kind "stole" "robbed"; bind "thief" "t"; }
    stage "taking" { phase "act"; kind "stole" "robbed"; bind "thief" "t"; bind "victim" "v"; within "habit" days=14; }
    stage "seen"   { phase "complication"; many; kind "caught-stealing"; bind "thief" "t"; bind "witness" "w"; directly-because "taking"; }
    title "{thief} and the goods taken from {victim}"
    lead  "{thief} took{?taking.amount| {taking.amount} col} from {victim} at {taking.place} on day {taking.day}, and {seen.people} saw it."
    why "precedent" from="habit" "It was not the first time: {#habit.count theft|thefts} by {thief} before it, the first on day {habit.first-day}."
    why "motive" from="taking" "{taking.reasons}"
    why-gap "Nothing recorded says what drove the theft."
}
```

| Slot | Is |
|---|---|
| `title` | a noun phrase naming at least one part |
| `lead` | the headline: one sentence with the who, what, where and when |
| `dek` | one sentence on why it matters; may end in `{outcome}` |
| `beat "<stage>" "<line>"` | a stage told as a stage, when it was found |
| `feel "<stage>" "<line>"` | the cost, told from a stage in the `feeling` phase |
| `why "motive"`, `"precedent"`, `"circumstance"` `[from="<stage>"]` | up to three reasons. A motive is the recorded reasons of the stage's event (the core's if no `from`), told only of a kind that records its own (it declares `decided-by`, or its frame is `chose`, `answered` or `acted`) and only if the digest has something to say. A precedent is an earlier event between the same people, a circumstance a state read through the events that made it; each is told when its `from` stage was found, and only as chronology |
| `why-gap "<words>"` | what the record lacks. Required unless a precedent or circumstance is read from a stage every match has; then forbidden |
| `outcome "<stage>" "<line>"` | how it ended, by the latest stage found that has one. `outcome "open"` and `outcome "lapsed"` are required beside the outcome of any stage after the core, so the card has an ending in a world where nothing came |

Tokens: `{role}` or `{var}`; `{stage.place}`, `{stage.sentence}` (the stage's event as the chronicle tells it),
`{stage.time-of-day}`, `{stage.day}`, `{stage.<field>}`, `{stage.reasons}` (of a motive only); for a folded stage
`{stage.count}`, `{stage.first-day}`, `{stage.last-day}`, `{stage.span}` ("four days") and `{stage.people}` (its
roster); `{#stage.count one|many}` ("one theft", "three thefts"); `{a.gap b}` ("two days") and `{a.since b}` ("the
next day", "three days later"); `{as-of.day}`; `{outcome}` in the dek. A span `{?name|words}` is told only when
something was found: a role, a stage, a field that is not zero (`{?taking.amount|…}`) or a folded stage that found
more than one event (`{?seen.again|…}`). Anything that may be missing must be read inside such a span, and the
compiler refuses it outside; a role or variable that only a stage bound may be told inside that stage's own beat,
outcome or reason without one. How a gap is said, how a roster runs over (`A, B and 3 more`), how the day is
divided and the heading of the lines of what else was said (`also-this-stretch`) are the pack's `words { }`
declaration (`content/rules/story/words.kdl`).

Cardinal refuses an episode that is flat, before any fixture runs (`crates/story/src/lint.rs`,
`crates/cardinal/src/story.rs`):

- *the lead is concrete*: outside optional spans it names at least two of the story's parts, at least one noun that
  is no person (a place, an item, an amount, a boss, a count), and at least three distinct tokens; it is not the
  chronicle's sentence for any one stage's kind once names are taken out;
- *every role is told* in the lead, the dek, a reason, a beat or an ending (a required role outside every span),
  and the title names a part;
- *a reason or a gap*, and a motive only where the kind records one;
- *causal words* ("because", "led to" and their kin) only where a stage cites a cause with `because` or
  `directly-because` (rule 2), and never in a precedent or a circumstance;
- *the ending is complete*: a dek that tells `{outcome}` has an ending for a stage every match has, or both `open`
  and `lapsed`;
- *good with only the core*: the checks read only what is outside optional spans, so a card is as good in a world
  that has none of its optional stages as in one that has all of them;
- *golden words*: the fixture states the lead, and a reason from an optional stage has a fixture where it is not
  told.

**The one ranked list.** `a2_analysis::cards::rank` tells every card-bearing episode of a world as it stands and
ranks them once, in integers: the worth of the events it rests on (the core twice, the best twelve), plus the
storylet's weight and stakes kept as far as its episodes are rare in this world (the formula of notability, §6.2,
with the number of episodes of the storylet as `times`), all raised by a tenth for each of the turn, resolution,
aftermath and feeling phases found and a tenth for being explained. Ties end in the ascending id of the core event.
Episodes of one storylet and identity merge into the best. The rest take the places of the chapters (the first
three, tier A, lead the front page; the next five, tier B, have a chapter) and then of the lines of what else was
said (twelve, tier C), each surface telling at most two of one family and sending the others down to the next.
What no surface took is tier D, told only in lives and the people index, and says whether the family limit or the
want of room kept it out. The counts are `storytelling` in `crates/base/src/calibration.rs`.

## 5. The runtime and its tools

`a2-story` holds the authored program (`ProgramDef`: domains, constants, schemas, tables and patterns), the
compiler checks and backward binding plan (`Program::build`), typed events, `recognise`, `explain` and `why_not`.
Cardinal reads the KDL (`a2-cardinal build-story`) and builds a story pack (`StoryPack`, magic `A2ST`,
`STORY_FORMAT` 9) bound to the world pack's fingerprint. `a2_analysis::stories` adapts a world's chronicle into
typed events and tells matches in their storylets' words (`Recognised`: matches, lines and per-storylet counts of
non-repeats). Nothing in `a2-analysis` or `worldlab` names a storylet: which storylets a batch requires is the
pack's `required` flag.

**Rebuild only.** Recognition runs over a whole chronicle, finished or in progress: index events by kind and by the
keys the plans use, then for each storylet walk its trigger's events in order. `worldlab batch` records the time it
took (`story.recognition_micros`). The semantics are written so that an incremental runtime would give the same
matches (a match depends only on events up to its completing event; a tally latches), and none is built.

A run keeps its story pack as `release/story.pack` and the derived matches as `story-log.bin`
([architecture.md](architecture.md), [RELEASE-FORMAT.md](RELEASE-FORMAT.md)); loading checks the pack's world
fingerprint. A story overlay starts with `pack "story"`; world compilation ignores it, so trying a pattern leaves
the world fingerprint unchanged.

**Commands** (the others are in [worldlab.md](worldlab.md)):

- `worldlab stories <RUN> [--storylet S] [--actor P]` prints the saved matches, one JSON object each. `--story
  <DIR> [--overlay <FILE>]...` recognises the run again with another tree's patterns; `worldlab
  history|bio|sample|prose|episodes <RUN> --story <DIR>` tells a saved run with them.
- `--cards` prints each card as it reads, with its tier and score. `--cut` counts the matches and told lines that
  reach some surface (the page, a life story) and, for those that do not, says why (budget, family cap, merged into
  another card, tier D, outweighed by the storylet's best match); it also counts the cards that await something
  after their core by how they stand (open, lapsed, settled). Its page model is the one the report is wired to.
- `worldlab stories <RUN> why-not <storylet> [--bind VAR=PLAYER]...` answers, for every event that could have
  completed the storylet: matched, or the clause that stopped it where the search got furthest, with the candidate
  that came nearest. For a tally it gives how far the key got (`3 of 5 distinct`); with no event of the trigger
  kinds it reports `no-trigger-events`.
- `a2-cardinal story-explain <tree> <storylet>` prints the plan: the trigger, each stage's access path and key,
  where each variable is first bound, and the step at which each filter, link and negative stage is decided.

**The authoring loop** is rule 1 in practice: run a batch; read biographies, the chronicle and `why`; write the
shape as a storylet in an overlay; run it over the saved runs with `worldlab stories <RUN> --story <DIR> --overlay
<FILE>` (no simulation is repeated, because matches are derived); read what matched and ask `why-not` about what
should have; only then decide whether the simulation lacks a cause. The storylet enters the tree with its fixture.

### 5.1 The corpus

`content/rules/story/` holds 80 storylets in nine files, and `words.kdl` (not storylets: the words cards are glued
with, §4.5). Each file's header says what it is for; in short:

- `observers.kdl`: the original six (`specialist-smith`, `information-broker`, `broken-commitment-refusal`,
  `recurring-party`, `death-caused-career-change`, `hidden-location-three-hops`). `recurring-party` is the one
  `required` storylet, a tally that latches on the day the same three people hunt together for the eighth time.
- `enrichment.kdl`: everyday life (a drunk promise kept, grief drunk away, three mourned, a chest found empty).
- `lives.kdl`: the shape of a life (heirs, homes and rent, books, errands, raids left, deaths in the boss's room,
  comebacks, vows and confessions).
- `intrigue.kdl`: `theft-exposed` (one episode per thief), friends who broke faith, rivals, guild aims, offices,
  pacts, plots and halls. Guild meetings, votes and standing reviews are no storylet: a count of routine acts is a
  statistic (rule 8).
- `nerve-tempo.kdl`: nerve and leadership in the boss's room.
- `relationships.kdl`: courtship, marriage and the breach of its vow (the wedding's pair matched either way
  round), care, affairs and false accusations, reconciliation, widowhood.
- `accusations.kdl`: an accusation to the face with its reply; an accusation and the death of the one accused
  within the week, with what the death left read forward.
- `trades.kdl`: work done for other people's tables (counters, stalls, apprentices, crops, casks). Written from the
  chronicle kinds the counters, apprenticeships, gardens and breweries record, before saved runs were read for
  them: each is to be confirmed or dropped against a full-length batch (rule 1).
- `cooks.kdl`: `the-cook-everyone-waits-for`.

`low-risk-town-stayers` is not a pattern (rule 8) but the `town_stayers` metric, which a full-length batch also
requires.

## 6. Telling

### 6.1 The telling pack

Every sentence a reader sees that is not a name or a number comes from the telling pack: the sentence of each
chronicle kind, the named templates life stories, ties, outings, threads and deaths are built from, the phrase for
each reason, and how an offer describes itself. `pack "telling"` files under `content/rules/telling/` declare
them; `a2-cardinal build-telling` compiles them into a `TellingPack` (`a2_content::telling`, magic `A2TL`,
`TELLING_FORMAT` 5) bound to the world pack by its fingerprint.

The simulation may say these words (a journal entry through `World::event_words`, an offer's description) but
nothing decides on them and nothing hashes them. A world holds the pack beside its content (`World::telling`, set
with `told_in` or `set_telling`), outside the snapshot and the hash; a world with no pack tells an event as its
kind's name. So rewording never changes a world's fingerprint or its hash, which
`the_words_a_world_is_told_in_never_reach_what_happens_in_it` checks. A run keeps `release/telling.pack`, and
`--telling <DIR>` on `history`, `prose`, `bio`, `sample`, `episodes` and `chronicle` tells a saved run in the words
a tree holds now, without simulating. What stays in the world pack: names of people, places, items and creatures,
scale rung names, and anything a rule matches on.

- **`sentence "<kind>" "<words>"`**: one for every chronicle kind. Its `{tokens}` are the kind's roles and fields,
  the counted and optional forms of its numbers, and the few words every event can say (`{loc}`, `{reasons}`,
  `{value}`). `{?field, words}` tells `, words` only when the field is not zero; `{#field one|many}` gives the
  number and the noun that agrees with it ("1 fight", "2 fights"). An "a" or "an" before a filled-in noun is
  settled when the sentence is told (`a2_base::prose`).
- **`frame=`** on a sentence, required for every kind: how a reader meets the event's reasons (`chose`, `acted`,
  `answered`, `reacted`, `befell`, `settled`; see [agents.md](agents.md)).
- **Other wordings**: `sentence "death-2"` and on are further wordings of `death`; the event's id chooses among
  them, so the same run reads the same every time.
- **`stakes=`** on a sentence: how much the kind puts at risk when it happens to someone (a life, a limb, a tie that
  turned), read by notability (§6.2). **`family=`**: kinds of one family are the same story told again, and a front
  page tells at most two of one.
- **`template "<name>" { text "…"; many "…" }`**: a named line a teller asks for, with an optional counted form.
  `<name>-2`, `<name>-3` are other wordings, chosen by a key from the thing told (an event id, an outing), never by
  a random draw.

Cardinal refuses: a kind with no sentence; a sentence for a kind the world lacks, or naming a token its kind does
not record; a kind with two sentences; a template declared twice or empty; a consideration without both its
`reason-<name>` and `reason-<name>-against` phrases; a template a teller asks for by name
(`telling::REQUIRED_TEMPLATES`) that is missing; an offer storylet whose `present` template is missing.

### 6.2 Notability

`a2_analysis::notability::Reckoning` weighs every event once, in integers, and keeps the parts so a sheet can say
why a line was kept:

| Part | How it is reckoned |
|---|---|
| rarity | the kind's authored significance plus its magnitude curve, kept as far as the kind is rare: `weight × (limit + 1) / (limit + times)`, where `times` is how often the kind happened in this world and `limit` is one for every ten people |
| consequence | what followed: each event counts for its direct causes by a quarter of its own rarity part, and what followed that by half again, capped at twice the event's own weight |
| stakes | the kind's authored `stakes=`, kept by rarity the same way; how well known the people in it are, the first time each is in the record (capped); and a reversal bonus when a reason turns against a memory of the other |
| novelty | the first event of its kind, and half that for the last |
| closure | a promise kept, broken, refused, withdrawn or voided completes what its proposal opened |

The life editor, the history's threads, front page, people and gazette, the why view, `worldlab prose` and
`worldlab notable` read the same reckoning; `notable --explain <EVENT>` prints one event's parts. Notable works
(`a2_analysis::works`) and notable expeditions keep rarity scores of their own, and the Monument lists every death
in order.

### 6.3 Rules of telling

1. **Recognise, never manufacture.** Every sentence is a pure function of the chronicle, the packs and the saved
   fight records. Nothing here is read by the simulation, and no model writes the history.
2. **Judge against something.** A verdict on an outing or an arc of a tie compares what happened with what its
   people wanted, risked and what is ordinary in this world, in integers, and names the events that decided it.
3. **A figure is the point or it is behind the line.** Prose carries a count only where the count is what matters
   (a record, a first, a last); the figures live on the sheet.
4. **One thing, one teller.** A life, a tie and an outing are each said by one function and one set of templates,
   whether `bio`, `sample` or the history page asks. Mirrored and repeated events are told once by that teller,
   from the reader's side.
5. **Words are content.** A reader-facing sentence is a telling template, checked by the compiler; variety is
   authored wordings chosen by a key, so the same run gives the same page byte for byte. The history's records
   chapter is the exception still in Rust (§8).
6. **A line most lives could be told is told of none of them**, unless it is the only thing true of a life. The
   life editor ranks a line by how many lives hold its kind before its notability.
7. **Silence is allowed.** A sparse life gets a short honest sheet; nothing is padded.
8. **Every sentence has evidence.** A told line carries the events it rests on. A line told from a person's own
   running totals (`BiographyLine.tally`) and a paragraph that is a count over the run are marked as such and need
   none. `worldlab prose` holds the page to this ([worldlab.md](worldlab.md)).
9. **Derive before recording.** If the chronicle, the commitments or the outing record already hold a fact, the
   teller reads it there; a schema grows only for what cannot be derived or what a storylet must read as a typed
   field.

### 6.4 The tellers

The report's pages and their order are in [worldlab.md](worldlab.md); this is what each teller says.

- **Lives** (`a2_analysis::biography`): an opening on who the person was; a bounded number of lines, chosen as
  `bio` describes in worldlab.md, a line that rests on the one before it joined to it with its "because"; the
  lines cut into chapters at the life's turns (a change of career, a book read, a break or mending of nerve, a
  grief); and, for the living, a closing on where they stand. Recognised storylet lines join the candidates.
- **Outings** (`a2_analysis::outings`, `verdicts`): each ended outing gets one verdict (`triumph`, `good-day`,
  `paid-for`, `narrow`, `rout`, `disaster`, `wasted`, `uneventful`) reckoned from its tally against the party's and
  the world's ordinary, its defining beat, and its purpose from the leader's last intention before setting out.
- **Ties** (`a2_analysis::tie_tales`): a sentence about two people with an arc (`steadfast`, `soured`, `mended`,
  `owed`, `one-sided`, `rivals`, `estranged`, `bereaved`, `brief`), how they met, the act it turned on and where it
  stands.
- **Scenes and threads** (`a2_analysis::episodes`): the history is grouped once, from the final world, by a pure
  core over a small event type and a per-kind rules table (`episodes/world.rs` fills them in). A *scene* joins
  events only on tight edges, in two passes: the recorded edges first (one outing at one place, a cause at the same
  place, one promise within a day), then the two that bridge gaps in the record (one person, place and minute; the
  aftermath of a death within `AFTERMATH_DAYS`). Inside a scene a *fold* runs before any ranking or truncation: a
  crowd, a repeat, a mirror (two sides of one record), a series and a story beat (a recognised story that replaces
  the lines it rests on). Kinds with no stakes that nothing followed are bookkeeping and appear only in the count
  of what else a scene holds. Beats are ordered by phase (why, how, event, cost, grief, change), then time. A
  *thread* joins the scenes of one subject (a person, a pair, a place or a band) within a window; a death is its
  own thread. `worldlab episodes` prints how often each edge was needed and each kind's cause coverage. These
  scenes are the history's grouping; the storylet "episode" of §4.5 is a recognised story.
- **Deaths** (`a2_analysis::aftermath`): an obituary, what followed (who mourned, who inherited, who took the room,
  who changed course) and the Monument, every death in order. A death is one card (headline once with clock and
  place, why, how, cost, grief as one crowd beat, change) that the chapter, the Monument row, the Records line and
  the death sheet all say, so a mourner count never differs.
- **Told once** (`report/told.rs`, `deaths.rs`, `threads.rs` in `worldlab`): the grouping and the death cards are
  built once per run and held by every tab, which only slices them by its stretch. A told-once ledger passes
  through the surfaces in order (deaths, cards, front page, people, meanwhile, gazette, records, the notable
  lists): what an earlier surface told, a later one links and does not retell.
- **Story cards** (`a2_analysis::cards`, `report/story_cards.rs`, wired in `report/threads.rs`): a recognised
  episode told as of the tab's moment (§4.5). A card of tier A leads the front page in its own words with a link to
  its chapter; a card of tier A or B is a chapter, and the chapter is the card (place, days and people, lead, dek,
  dated beats, reasons or what the record lacks, cost, ending), resting on the events the card rests on and no
  others. A thread of the scene grouping whose turning point such a card tells is that card's and has no chapter of
  its own; a death keeps its own card, which a story's chapter links to. A card of tier C is a line (lead and dek)
  among what else was said, under the pack's `also-this-stretch` heading ("Meanwhile" where a pack says none); a
  card of tier D is told only in lives, by the storylet's `told` lines. Every event a chapter or lead rests on is
  claimed, so the gazette and the lines that follow do not tell it again.

## 7. What can go wrong

- **Patterns become a checklist.** Somebody tunes drink until grief is drowned in seven worlds of ten. Rule 1; a
  pattern's count is never a target on its own.
- **`because` stays hollow.** `worldlab health` reports, per kind, the share of events with a recorded cause and the
  share whose chain reaches a second link.
- **A storylet is noise.** A storylet told in more than a tenth of lives is rewritten, given a counted form or
  dropped; `worldlab prose` counts them.
- **A verdict says more than the record.** Each verdict and arc has table tests with near misses, as storylets have
  fixtures.
- **Earned recognition arrives by the back door.** A trait or role computed by reading matches would break rule 6.
- **KDL strains.** Many storylets of nested nodes may read badly; if their authors say so, that is the evidence a
  syntax is designed from.

## 8. Open

- **Earned recognition beyond impressions.** Impressions are the `earn` kind for what one person makes of another.
  Traits earned by counted acts and relationship roles have the same shape and are not built; nor is an impression
  of anything but a person.

- **Shapes the chronicle cannot say.** The angler's secret (a catch does not say its water), a vintage sold far from
  its cellar (a sale names its lot as a number, which a pattern cannot join to the laying down), a field hunted
  out, the book nobody would sell (a refusal names its commitment, not what was asked for as a typed field),
  drowning grief as nights of drinking, a secret that got out (the slip records the fact's kind alone): each waits
  for something to be recorded. Looked for in saved runs and not seen, so not written: the empty chest sold, the
  feast before the raid, befriending a rescuer, turning away a deserter, a teacher of three. Eviction followed by
  being taken in matched in over half of all lives and was dropped. Epithets are Renown's names, reckoned from
  deed beliefs ([RENOWN.md](RENOWN.md)), not storylets.
- **Still in Rust.** The biography reads three causes itself (a career or trait turn and what it followed, a death
  or close call after acting on something untrue); they are the next to become storylets. The records chapter of
  the history (`report.rs`) is composed in Rust strings. `a2-analysis` and `worldlab` still index `event.actors`
  by position in many places where a role name would do. The raid sheet's "calls that mustered nobody" is
  reckoned in Rust.
- **Telling not built, or partly:** a codex clause is said only the first time a thread is set in a place, never in
  a life; time of day is said only on a thread's stages; reported speech exists only as quoted wordings of
  accusations, denials, confessions, refusals, mercy and surrender; by-lines appear only on the front page; kept
  fights are titled by their sides, not by their defining beat; the cut report exists for cards only (`stories
  --cut`; `notable` has none); mirrored events are told once by each teller, not collapsed in one pass; the threads
  keep their own bound rather than sharing the cards' one ranked list.
- **Episodes, what is left.** The marches that came apart before reaching the door, and the death in the boss's
  room, are not part of the card of the march that took it: a card's core is the event that completes it, and a
  march that turned back is a core of its own that no card tells. A raid's call records no boss, so a storylet can
  count the calls a leader sounded but not the calls on one boss. The people index lists tier D cards by `told`
  lines only.
- **Measurement.** No ten-seed batch at full length reports, for each storylet, the worlds it matches in and the
  lives it touches; `worldlab batch` could report lives touched so a storylet's ceiling is a metric.
- **Not built, and what would bring each back:** `earn` patterns (`sum` and `level` measures, `lapses-days`, the
  size of a group in a filter), which need an earned pattern to read only events its holder took part in; forward
  recognition of live threads, for a reader such as a director that needs to know what is unresolved (below); the
  incremental runtime and a conformance test between it and rebuild, if recognition time becomes a problem or a
  live observer is wanted; story composition (a match as a stage of another pattern); snapshot patterns (`at` an
  event, a state) for a recognition true only while a state holds and not dated by an event; arithmetic, optional
  values, units, named sub-queries, union, ordering, `first`/`take`, explicit evidence clauses and a syntax of its
  own, when a pattern needs one.

### Forward recognition, if it is built

Recognition is retrospective, the limit Winnow was designed to remove (Kreminski, Dickinson and Mateas, *Winnow: A
Domain-Specific Language for Incremental Story Sifting*, AIIDE 2021): a sifter that sees only finished shapes
cannot say one is forming. Stages after the core (§3.3) answer this for a card told after the fact; nothing watches
a shape form while the world runs. A staged storylet is already temporally divisible in Winnow's sense, and
`unless … between` is its `unless-event … between`. A forward runtime would keep a pool of partial matches, each
the bindings of a storylet's first *N* stages, killing one an `unless` fits and advancing one whose next stage an
event fits. The binding rule would have to be checked in that direction too, and "latest first" becomes a choice.
The cost is the pool: `commitment-proposed` alone is recorded some hundreds of times a day in a world of two
hundred people, each opening a partial `broken-commitment-refusal`. It would need one partial match per identity
once the cast is bound, a horizon on every storylet, and pruning by the world's own facts (the death of a bound
person first). Its gate: over a saved batch, a forward run completes the same matches as a rebuild, and reports
its largest pool beside recognition time.
